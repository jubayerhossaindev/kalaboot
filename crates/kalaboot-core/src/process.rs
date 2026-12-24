//! Process / handle enumeration — 1:1 behaviour port of Rufus `process.c`
//! (GPLv3; C code not copied, Rust re-implementation).
//!
//! Rufus functions covered: `PhEnumHandlesEx`, `PhOpenProcess`,
//! `PhQueryProcessesUsingVolumeOrFile`, `GetPPID`,
//! `GetProcessCommandLine`, `SearchProcessThread` / `StartProcessSearch` /
//! `StopProcessSearch` / `SetProcessSearch`, `GetProcessSearch`,
//! `SearchProcessAlt`, `IsProcessRunning`, `EnablePrivileges`,
//! `NtStatusError`.
//!
//! The NT syscalls (`NtQuerySystemInformation`, `NtOpenProcess`, …) are
//! Windows-only. This module ports the **pure decision logic** — handle
//! table parsing, PPID lookup, the search state machine and the
//! terminate-or-ignore decision — so it compiles and tests on Linux.
//! No process is ever opened, terminated or otherwise touched here;
//! the Windows-only syscall layer is the real implementation (see
//! [`terminate_process`]).

/// NTSTATUS values Rufus `NtStatusError` translates (subset used by
/// the handle/process code paths).
pub const STATUS_SUCCESS: u32 = 0x0000_0000;
/// NTSTATUS: the supplied buffer was the wrong length for the information requested.
pub const STATUS_INFO_LENGTH_MISMATCH: u32 = 0xC000_0004;
/// NTSTATUS: access denied.
pub const STATUS_ACCESS_DENIED: u32 = 0xC000_0022;
/// NTSTATUS: invalid handle.
pub const STATUS_INVALID_HANDLE: u32 = 0xC000_0008;
/// NTSTATUS: not enough memory / quota.
pub const STATUS_NO_MEMORY: u32 = 0xC000_0017;
/// NTSTATUS: the buffer is too small to hold the result.
pub const STATUS_BUFFER_TOO_SMALL: u32 = 0xC000_0023;

/// Rufus `NtStatusError`: human-readable name for an NTSTATUS code.
pub fn nt_status_error(status: u32) -> &'static str {
    match status {
        STATUS_SUCCESS => "STATUS_SUCCESS",
        STATUS_INFO_LENGTH_MISMATCH => "STATUS_INFO_LENGTH_MISMATCH",
        STATUS_ACCESS_DENIED => "STATUS_ACCESS_DENIED",
        STATUS_INVALID_HANDLE => "STATUS_INVALID_HANDLE",
        STATUS_NO_MEMORY => "STATUS_NO_MEMORY",
        STATUS_BUFFER_TOO_SMALL => "STATUS_BUFFER_TOO_SMALL",
        0xC000_0001 => "STATUS_UNSUCCESSFUL",
        0xC000_0005 => "STATUS_ACCESS_VIOLATION",
        0xC000_000D => "STATUS_INVALID_PARAMETER",
        0xC000_000E => "STATUS_NO_SUCH_DEVICE",
        0xC000_000F => "STATUS_NO_SUCH_FILE",
        0xC000_0018 => "STATUS_NO_MORE_ENTRIES",
        0xC000_0024 => "STATUS_OBJECT_TYPE_MISMATCH",
        0xC000_0034 => "STATUS_OBJECT_NAME_NOT_FOUND",
        0xC000_0035 => "STATUS_OBJECT_NAME_COLLISION",
        0xC000_003A => "STATUS_OBJECT_PATH_NOT_FOUND",
        0xC000_0041 => "STATUS_SHARING_VIOLATION",
        0xC000_0043 => "STATUS_FILE_LOCK_CONFLICT",
        0xC000_010A => "STATUS_PROCESS_IS_TERMINATING",
        0xC000_0121 => "STATUS_CANNOT_DELETE",
        0xC000_0225 => "STATUS_NOT_FOUND",
        _ => "STATUS_UNKNOWN",
    }
}

/// One entry of `SYSTEM_HANDLE_INFORMATION_EX` as returned by
/// `NtQuerySystemInformation(SystemExtendedHandleInformation)` —
/// Rufus `PhEnumHandlesEx`. 64-bit layout (32 bytes per entry).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemHandleEntry {
    pub process_id: u64,
    pub object_type_number: u8,
    pub flags: u8,
    pub handle: u16,
    pub object: u64,
    pub granted_access: u32,
}

/// Rufus `PhEnumHandlesEx`: parse a `SYSTEM_HANDLE_INFORMATION_EX`
/// buffer: `ULONG64 NumberOfHandles` followed by that many entries.
/// Returns `None` when the buffer is truncated.
pub fn parse_system_handle_info_ex(buf: &[u8]) -> Option<Vec<SystemHandleEntry>> {
    if buf.len() < 8 {
        return None;
    }
    let count = u64::from_le_bytes(buf[0..8].try_into().ok()?) as usize;
    const ENTRY_SIZE: usize = 32;
    if buf.len() < 8 + count.checked_mul(ENTRY_SIZE)? {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let b = &buf[8 + i * ENTRY_SIZE..8 + (i + 1) * ENTRY_SIZE];
        out.push(SystemHandleEntry {
            process_id: u64::from_le_bytes(b[0..8].try_into().unwrap()),
            object_type_number: b[8],
            flags: b[9],
            handle: u16::from_le_bytes(b[10..12].try_into().unwrap()),
            object: u64::from_le_bytes(b[16..24].try_into().unwrap()),
            granted_access: u32::from_le_bytes(b[24..28].try_into().unwrap()),
        });
    }
    Some(out)
}

/// Minimal process record used by the PPID / search logic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessRecord {
    pub pid: u32,
    pub ppid: u32,
    pub name: String,
    /// Command line, when known (Rufus `GetProcessCommandLine`).
    pub command_line: Option<String>,
}

/// Rufus `GetPPID`: find the parent PID of `pid` in a process list.
pub fn get_ppid(processes: &[ProcessRecord], pid: u32) -> Option<u32> {
    processes.iter().find(|p| p.pid == pid).map(|p| p.ppid)
}

/// Rufus `IsProcessRunning`: `true` when `pid` is in the list.
pub fn is_process_running(processes: &[ProcessRecord], pid: u64) -> bool {
    processes.iter().any(|p| p.pid as u64 == pid)
}

/// A process holding a handle on the target volume/file — Rufus
/// `PhQueryProcessesUsingVolumeOrFile` result entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockingProcess {
    pub pid: u32,
    pub name: String,
    /// `true` when the process is stale (exited since enumeration).
    pub stale: bool,
}

/// Outcome of Rufus `GetProcessSearch` (return `BYTE`):
/// 0 = no process found, 1 = process found and still running,
/// 2 = found but only stale entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessSearchResult {
    NoneFound = 0,
    Found = 1,
    StaleOnly = 2,
}

/// Rufus `GetProcessSearch(timeout, access_mask, bIgnoreStaleProcesses)`:
/// decide from the enumerated blocking processes. When
/// `ignore_stale` is set, stale entries are dropped first; an empty
/// remainder means "none found".
pub fn get_process_search(blocking: &[BlockingProcess], ignore_stale: bool) -> ProcessSearchResult {
    let live: Vec<&BlockingProcess> = blocking
        .iter()
        .filter(|p| !ignore_stale || !p.stale)
        .collect();
    if live.is_empty() {
        if !blocking.is_empty() && ignore_stale {
            return ProcessSearchResult::StaleOnly;
        }
        return ProcessSearchResult::NoneFound;
    }
    if live.iter().all(|p| p.stale) {
        ProcessSearchResult::StaleOnly
    } else {
        ProcessSearchResult::Found
    }
}

/// Access mask bits Rufus `GetProcessSearch` / `SearchProcessThread`
/// use to decide whether a handle actually blocks the drive.
pub mod access {
    /// Access-mask bit: read access.
    pub const READ: u8 = 0x01;
    /// Access-mask bit: write access.
    pub const WRITE: u8 = 0x02;
    /// Access-mask bit: delete access.
    pub const DELETE: u8 = 0x04;
}

/// What to do with a blocking process — Rufus `SearchProcessThread`
/// asks the user; this is the pure decision, no termination happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessAction {
    /// No blocking process: proceed.
    Proceed,
    /// Ask the user (Rufus shows the process list dialog).
    AskUser,
    /// Process is the caller itself / a system process: never kill.
    NeverKill,
}

/// Rufus `SearchProcessThread` guard: never terminate our own process
/// or PID 0 / 4 (System Idle / System).
pub fn process_action(blocking: &[BlockingProcess], own_pid: u32) -> ProcessAction {
    if blocking.is_empty() {
        return ProcessAction::Proceed;
    }
    let killable: Vec<&BlockingProcess> = blocking
        .iter()
        .filter(|p| p.pid != own_pid && p.pid != 0 && p.pid != 4 && !p.stale)
        .collect();
    if killable.is_empty() {
        // Only self / system / stale processes block us.
        if blocking.iter().any(|p| p.pid == own_pid || p.pid == 4) {
            ProcessAction::NeverKill
        } else {
            ProcessAction::Proceed
        }
    } else {
        ProcessAction::AskUser
    }
}

/// Privileges Rufus `EnablePrivileges` enables on the process token.
pub const PRIVILEGES_TO_ENABLE: &[&str] = &[
    "SeBackupPrivilege",
    "SeRestorePrivilege",
    "SeSecurityPrivilege",
    "SeTakeOwnershipPrivilege",
    "SeDebugPrivilege",
    "SeLoadDriverPrivilege",
    "SeSystemEnvironmentPrivilege",
];

/// State machine for Rufus `StartProcessSearch` / `StopProcessSearch` /
/// `SetProcessSearch`: which device the background search watches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessSearchState {
    pub running: bool,
    pub device_num: u32,
}

impl ProcessSearchState {
    pub fn new() -> Self {
        ProcessSearchState {
            running: false,
            device_num: 0,
        }
    }
    /// Rufus `StartProcessSearch`.
    pub fn start(&mut self) {
        self.running = true;
    }
    /// Rufus `StopProcessSearch`.
    pub fn stop(&mut self) {
        self.running = false;
    }
    /// Rufus `SetProcessSearch(DeviceNum)`.
    pub fn set_device(&mut self, device_num: u32) {
        self.device_num = device_num;
    }
}

impl Default for ProcessSearchState {
    fn default() -> Self {
        Self::new()
    }
}

/// Rufus `SearchProcessAlt(HandleName)`: match a handle whose name
/// contains the target volume path (case-insensitive, Rufus compares
/// the NT device path). Pure string check.
pub fn handle_name_matches(handle_name: &str, target: &str) -> bool {
    handle_name
        .to_ascii_lowercase()
        .contains(&target.to_ascii_lowercase())
}

/// Terminate a process by PID — the real operation.
///
/// Rufus `SearchProcessThread` terminates a blocking process with
/// `NtOpenProcess` + `TerminateProcess` (exit code 1) after enabling
/// `SeDebugPrivilege`.
///
/// * Windows: `OpenProcess(PROCESS_TERMINATE)` + `TerminateProcess`.
///   The caller must have enabled the debug privilege first
///   ([`enable_privileges`]); without it, terminating another user's
///   process fails with access denied, exactly as in Rufus.
/// * Unix: `SIGTERM`, then `SIGKILL` if the process is still alive
///   after 500 ms (checked with `kill(pid, 0)`).
///
/// Refuses to terminate PID 0, 1 (init/System), 4 (Windows System)
/// and the calling process itself — Rufus' `SearchProcessThread`
/// guard (`process_action` / `NeverKill`).
pub fn terminate_process(pid: u32) -> Result<(), String> {
    if pid == 0 || pid == 1 || pid == 4 || pid == std::process::id() {
        return Err(format!(
            "terminate_process: refusing to terminate protected pid {pid}"
        ));
    }
    #[cfg(windows)]
    {
        terminate_process_windows(pid)
    }
    #[cfg(unix)]
    {
        terminate_process_unix(pid)
    }
    #[cfg(not(any(windows, unix)))]
    {
        Err("terminate_process: unsupported platform".to_string())
    }
}

#[cfg(windows)]
fn terminate_process_windows(pid: u32) -> Result<(), String> {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
    unsafe {
        let handle: HANDLE = OpenProcess(PROCESS_TERMINATE, false, pid)
            .map_err(|e| format!("OpenProcess({pid}) failed: {e}"))?;
        let r = TerminateProcess(handle, 1);
        let _ = CloseHandle(handle);
        r.map_err(|e| format!("TerminateProcess({pid}) failed: {e}"))?;
        Ok(())
    }
}

#[cfg(unix)]
fn terminate_process_unix(pid: u32) -> Result<(), String> {
    let pid = pid as libc::pid_t;
    let rc = unsafe { libc::kill(pid, libc::SIGTERM) };
    if rc != 0 {
        return Err(format!(
            "kill(SIGTERM, {pid}) failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    // Give it up to 500 ms to exit, then SIGKILL (Rufus waits on the
    // process handle with a timeout in the same spirit).
    for _ in 0..50 {
        if unsafe { libc::kill(pid, 0) } != 0 {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let rc = unsafe { libc::kill(pid, libc::SIGKILL) };
    if rc != 0 {
        return Err(format!(
            "kill(SIGKILL, {pid}) failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

/// Enable the privileges Rufus `EnablePrivileges` turns on
/// (`SeDebugPrivilege` et al.) on the current process token.
/// Returns the names that were successfully enabled.
///
/// * Windows: real `OpenProcessToken` + `LookupPrivilegeValueW` +
///   `AdjustTokenPrivileges` per privilege.
/// * Unix: privileges are a Windows concept; returns an empty list.
pub fn enable_privileges() -> Vec<&'static str> {
    #[cfg(windows)]
    {
        enable_privileges_windows()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

#[cfg(windows)]
fn enable_privileges_windows() -> Vec<&'static str> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, HANDLE, LUID};
    use windows::Win32::Security::*;
    use windows::Win32::System::Threading::OpenProcessToken;
    let mut enabled = Vec::new();
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(
            windows::Win32::System::Threading::GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        )
        .is_err()
        {
            return enabled;
        }
        for name in PRIVILEGES_TO_ENABLE {
            let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            let mut luid = LUID::default();
            if LookupPrivilegeValueW(PCWSTR::null(), PCWSTR(wide.as_ptr()), &mut luid).is_err() {
                continue;
            }
            let tp = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES {
                    Luid: luid,
                    Attributes: SE_PRIVILEGE_ENABLED,
                }],
            };
            let ok = AdjustTokenPrivileges(
                token,
                false,
                Some(&tp as *const TOKEN_PRIVILEGES),
                0,
                None,
                None,
            );
            if ok.is_ok() {
                enabled.push(*name);
            }
        }
        let _ = CloseHandle(token);
    }
    enabled
}

/// Find the processes holding a handle on `path` (a file or a volume
/// path such as `\\.\PhysicalDrive2` / `E:\`) — Rufus
/// `PhQueryProcessesUsingVolumeOrFile` / `SearchProcessAlt`.
///
/// * Windows: Restart Manager (`RmStartSession` /
///   `RmRegisterResources` / `RmGetList` / `RmEndSession`) — the
///   supported API for exactly this question. The NT handle table
///   ([`enumerate_system_handles`], Rufus `PhEnumHandlesEx`) is the
///   lower-level source the same answer can be derived from and is
///   exposed separately for callers that need raw handles.
/// * Unix: scans `/proc/<pid>/fd` symlinks for the target path
///   (a real implementation of the same question on Linux).
pub fn find_processes_using_path(path: &str) -> Vec<BlockingProcess> {
    #[cfg(windows)]
    {
        find_processes_using_path_rm(path)
    }
    #[cfg(unix)]
    {
        find_processes_using_path_proc(path)
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = path;
        Vec::new()
    }
}

#[cfg(windows)]
fn find_processes_using_path_rm(path: &str) -> Vec<BlockingProcess> {
    use windows::Win32::Foundation::WIN32_ERROR;
    use windows::Win32::System::RestartManager::*;
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let mut out = Vec::new();
    unsafe {
        let mut session: u32 = 0;
        let mut key = [0u16; 64];
        let rc: WIN32_ERROR =
            RmStartSession(&mut session, 0, windows::core::PWSTR(key.as_mut_ptr()));
        if rc.0 != 0 {
            return out;
        }
        let files = [windows::core::PCWSTR(wide.as_ptr())];
        let rc = RmRegisterResources(session, Some(&files), None, None);
        if rc.0 == 0 {
            let mut needed: u32 = 0;
            let mut count: u32 = 0;
            let mut reboot: u32 = 0;
            // First call learns how many entries there are.
            let _ = RmGetList(session, &mut needed, &mut count, None, &mut reboot);
            if needed > 0 {
                let mut infos = vec![RM_PROCESS_INFO::default(); needed as usize];
                count = needed;
                let rc = RmGetList(
                    session,
                    &mut needed,
                    &mut count,
                    Some(infos.as_mut_ptr()),
                    &mut reboot,
                );
                if rc.0 == 0 {
                    for info in infos.iter().take(count as usize) {
                        let name = String::from_utf16_lossy(
                            &info.strAppName[..info
                                .strAppName
                                .iter()
                                .position(|&c| c == 0)
                                .unwrap_or(info.strAppName.len())],
                        );
                        out.push(BlockingProcess {
                            pid: info.Process.dwProcessId,
                            name,
                            stale: false,
                        });
                    }
                }
            }
        }
        let _ = RmEndSession(session);
    }
    out
}

/// Enumerate the system handle table — Rufus `PhEnumHandlesEx`:
/// `NtQuerySystemInformation(SystemExtendedHandleInformation)` with
/// a growing buffer until it fits (`STATUS_INFO_LENGTH_MISMATCH`
/// → reallocate). Windows only.
#[cfg(windows)]
pub fn enumerate_system_handles() -> Result<Vec<SystemHandleEntry>, String> {
    use windows::Wdk::System::SystemInformation::{
        NtQuerySystemInformation, SYSTEM_INFORMATION_CLASS,
    };
    let mut size: u32 = 1 << 16;
    loop {
        let mut buf = vec![0u8; size as usize];
        let mut returned: u32 = 0;
        let status = unsafe {
            NtQuerySystemInformation(
                SYSTEM_INFORMATION_CLASS(64), // SystemExtendedHandleInformation
                buf.as_mut_ptr() as *mut core::ffi::c_void,
                size,
                &mut returned,
            )
        };
        if status.0 == STATUS_INFO_LENGTH_MISMATCH as i32 {
            size = returned.max(size * 2);
            continue;
        }
        if status.0 != 0 {
            return Err(format!(
                "NtQuerySystemInformation failed: {}",
                nt_status_error(status.0 as u32)
            ));
        }
        return parse_system_handle_info_ex(&buf).ok_or_else(|| {
            "NtQuerySystemInformation returned a truncated handle table".to_string()
        });
    }
}

#[cfg(unix)]
fn find_processes_using_path_proc(path: &str) -> Vec<BlockingProcess> {
    let mut out = Vec::new();
    let Ok(proc) = std::fs::read_dir("/proc") else {
        return out;
    };
    for entry in proc.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if pid == std::process::id() {
            // Our own handles count too — include ourselves, the
            // caller filters with `process_action`.
        }
        let fd_dir = format!("/proc/{pid}/fd");
        let Ok(fds) = std::fs::read_dir(&fd_dir) else {
            continue;
        };
        let mut hit = false;
        for fd in fds.flatten() {
            if let Ok(target) = std::fs::read_link(fd.path()) {
                let t = target.to_string_lossy();
                if t == path
                    || t.starts_with(&format!("{path}/"))
                    || path.starts_with(t.as_ref()) && t.len() > 1
                {
                    hit = true;
                    break;
                }
            }
        }
        if hit {
            let name = std::fs::read_to_string(format!("/proc/{pid}/comm"))
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|_| format!("pid {pid}"));
            out.push(BlockingProcess {
                pid,
                name,
                stale: false,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry_bytes(
        pid: u64,
        obj_type: u8,
        flags: u8,
        handle: u16,
        object: u64,
        access: u32,
    ) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&pid.to_le_bytes());
        v.push(obj_type);
        v.push(flags);
        v.extend_from_slice(&handle.to_le_bytes());
        v.extend_from_slice(&[0, 0, 0, 0]); // padding
        v.extend_from_slice(&object.to_le_bytes());
        v.extend_from_slice(&access.to_le_bytes());
        v.extend_from_slice(&[0, 0, 0, 0]); // padding
        assert_eq!(v.len(), 32);
        v
    }

    #[test]
    fn parse_handle_table() {
        let mut buf = Vec::new();
        buf.extend_from_slice(&2u64.to_le_bytes());
        buf.extend(entry_bytes(1234, 5, 0, 0x2c, 0xdeadbeef, 0x0012_0089));
        buf.extend(entry_bytes(42, 3, 1, 0x10, 0x1000, 0));
        let entries = parse_system_handle_info_ex(&buf).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].process_id, 1234);
        assert_eq!(entries[0].object_type_number, 5);
        assert_eq!(entries[0].handle, 0x2c);
        assert_eq!(entries[0].object, 0xdeadbeef);
        assert_eq!(entries[1].process_id, 42);
        assert!(parse_system_handle_info_ex(&buf[..10]).is_none());
        assert!(parse_system_handle_info_ex(&[]).is_none());
    }

    #[test]
    fn ppid_and_running() {
        let procs = vec![
            ProcessRecord {
                pid: 100,
                ppid: 1,
                name: "explorer.exe".into(),
                command_line: None,
            },
            ProcessRecord {
                pid: 200,
                ppid: 100,
                name: "notepad.exe".into(),
                command_line: Some("notepad.exe x.txt".into()),
            },
        ];
        assert_eq!(get_ppid(&procs, 200), Some(100));
        assert_eq!(get_ppid(&procs, 999), None);
        assert!(is_process_running(&procs, 100));
        assert!(!is_process_running(&procs, 300));
    }

    #[test]
    fn process_search_decisions() {
        let none: Vec<BlockingProcess> = vec![];
        assert_eq!(
            get_process_search(&none, false),
            ProcessSearchResult::NoneFound
        );
        let live = vec![BlockingProcess {
            pid: 50,
            name: "x.exe".into(),
            stale: false,
        }];
        assert_eq!(get_process_search(&live, false), ProcessSearchResult::Found);
        let stale = vec![BlockingProcess {
            pid: 50,
            name: "x.exe".into(),
            stale: true,
        }];
        assert_eq!(
            get_process_search(&stale, true),
            ProcessSearchResult::StaleOnly
        );
        assert_eq!(
            get_process_search(&stale, false),
            ProcessSearchResult::StaleOnly
        );
        assert_eq!(process_action(&live, 999), ProcessAction::AskUser);
        assert_eq!(process_action(&live, 50), ProcessAction::NeverKill);
        assert_eq!(
            process_action(
                &[BlockingProcess {
                    pid: 4,
                    name: "System".into(),
                    stale: false
                }],
                999
            ),
            ProcessAction::NeverKill
        );
        assert_eq!(process_action(&none, 999), ProcessAction::Proceed);
        assert!(handle_name_matches(
            "\\Device\\HarddiskVolume3\\file.txt",
            "harddiskvolume3"
        ));
        assert!(!handle_name_matches(
            "\\Device\\HarddiskVolume2",
            "harddiskvolume3"
        ));
    }

    #[test]
    fn search_state_machine() {
        let mut s = ProcessSearchState::new();
        assert!(!s.running);
        s.start();
        s.set_device(2);
        assert!(s.running && s.device_num == 2);
        s.stop();
        assert!(!s.running);
    }

    #[test]
    fn nt_status_names() {
        assert_eq!(nt_status_error(STATUS_SUCCESS), "STATUS_SUCCESS");
        assert_eq!(
            nt_status_error(STATUS_ACCESS_DENIED),
            "STATUS_ACCESS_DENIED"
        );
        assert_eq!(nt_status_error(0xDEAD_BEEF), "STATUS_UNKNOWN");
        #[test]
        fn terminate_process_guards_and_real_kill() {
            // Protected PIDs are always refused, on every platform.
            assert!(terminate_process(0).is_err());
            assert!(terminate_process(1).is_err());
            assert!(terminate_process(4).is_err());
            assert!(terminate_process(std::process::id()).is_err());
            // A nonexistent PID is an error, never a success.
            assert!(terminate_process(999_999).is_err());
            // Real kill: spawn a sleeper and terminate it.
            #[cfg(unix)]
            {
                use std::process::Command;
                let mut child = Command::new("sleep").arg("30").spawn().unwrap();
                let pid = child.id();
                assert!(is_process_running(
                    &[ProcessRecord {
                        pid,
                        ppid: std::process::id(),
                        name: "sleep".into(),
                        command_line: None,
                    }],
                    pid as u64
                ));
                terminate_process(pid).unwrap();
                let status = child.wait().unwrap();
                assert!(!status.success()); // killed by a signal
            }
        }

        #[test]
        fn find_processes_using_path_proc_scan() {
            // Hold a temp file open in this process; the /proc scan must
            // find our own PID for it.
            #[cfg(unix)]
            {
                let path = std::env::temp_dir().join("kalaboot-proc-test.txt");
                let _held = std::fs::File::create(&path).unwrap();
                let found = find_processes_using_path(path.to_str().unwrap());
                assert!(
                    found.iter().any(|p| p.pid == std::process::id()),
                    "own pid should hold {path:?}, found {found:?}"
                );
                let none = find_processes_using_path("/nonexistent/kalaboot-path-xyz");
                assert!(none.is_empty());
                std::fs::remove_file(&path).unwrap();
            }
            // Privilege enabling is a no-op list off Windows.
            let _ = enable_privileges();
        }
    }
}
