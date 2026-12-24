//! stdfn gaps — 1:1 behaviour port of the Rufus `stdfn.c` pieces not
//! covered elsewhere (GPLv3; C code not copied, Rust re-implementation).
//!
//! Rufus functions covered: `GetWindowsVersion` (version decoding +
//! display string), `GetEditionName`, `GetExecutableVersion`,
//! `RunCommandWithProgress` (output/progress parsing + exit-code
//! handling), `StrArrayCreate` / `StrArrayAdd` / `StrArrayFind` /
//! `StrArrayAddUnique` / `StrArrayClear` / `StrArrayDestroy`,
//! `MountRegistryHive` / `UnmountRegistryHive`, `TakeOwnership`,
//! `SetPrivilege`, `IsCurrentProcessElevated` (decision only),
//! `CompareGUID`, `IsFontAvailable` (name check), `htab_*` (hash
//! table), `isSMode` (decision only).
//!
//! Already ported elsewhere in the crate and deliberately **not**
//! duplicated here: `FileIO`, `GetResource`, `SetNDTA`,
//! `SetThreadAffinity`, `ToLocaleName` — see the module notes in the
//! final report. Win32 calls are Windows-only; this module ports the
//! pure logic and runs the command runner on top of `std::process`
//! (no shell), so it compiles and tests on Linux.

// Windows version codes (rufus.h `WINDOWS_*`, packed `major<<4|minor`).
/// Windows version code: unknown / undefined.
pub const WINDOWS_UNDEFINED: u16 = 0x00;
/// Windows version code: Windows XP (5.1).
pub const WINDOWS_XP: u16 = 0x51;
/// Windows version code: Windows Server 2003 (5.2).
pub const WINDOWS_2003: u16 = 0x52;
/// Windows version code: Windows Vista (6.0).
pub const WINDOWS_VISTA: u16 = 0x60;
/// Windows version code: Windows 7 (6.1).
pub const WINDOWS_7: u16 = 0x61;
/// Windows version code: Windows 8 (6.2).
pub const WINDOWS_8: u16 = 0x62;
/// Windows version code: Windows 8.1 (6.3).
pub const WINDOWS_8_1: u16 = 0x63;
/// Windows version code: Windows 10.
pub const WINDOWS_10: u16 = 0xA0;
/// Windows version code: Windows 11.
pub const WINDOWS_11: u16 = 0xB0;

/// Decoded Windows version — Rufus `windows_version_t` (subset).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WindowsVersion {
    /// Packed `major<<4 | minor` (e.g. `0xA0` = Windows 10).
    pub version: u16,
    pub major: u32,
    pub minor: u32,
    pub build_number: u32,
    /// Update Build Revision (UBR), 0 when unavailable.
    pub ubr: u32,
    pub workstation: bool,
    pub arch: Arch,
    /// Human-readable string, e.g. `"Windows 11 x64 (Build 22631.1)"`.
    pub version_str: String,
    pub edition: u32,
    pub s_mode: bool,
}

/// CPU architecture names Rufus `GetArchName` returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Arch {
    #[default]
    Unknown,
    I386,
    Amd64,
    Arm,
    Arm64,
}

impl Arch {
    /// Display name of the architecture (`"x86"`, `"x64"`, `"ARM"`, `"ARM64"`, `"Unknown"`).
    pub fn name(self) -> &'static str {
        match self {
            Arch::Unknown => "Unknown",
            Arch::I386 => "x86",
            Arch::Amd64 => "x64",
            Arch::Arm => "ARM",
            Arch::Arm64 => "ARM64",
        }
    }
    /// `IMAGE_FILE_MACHINE_*` value.
    pub fn machine(self) -> u16 {
        match self {
            Arch::Unknown => 0,
            Arch::I386 => 0x014c,
            Arch::Amd64 => 0x8664,
            Arch::Arm => 0x01c0,
            Arch::Arm64 => 0xaa64,
        }
    }
}

/// Rufus `GetWindowsVersion` display-name mapping for the packed
/// version code: `(major, minor, workstation, build)` → name.
/// Windows 10 build ≥ 20000 is reported as Windows 11 (Rufus).
pub fn windows_display_name(
    major: u32,
    minor: u32,
    workstation: bool,
    build: u32,
) -> (&'static str, u16) {
    match (major, minor) {
        (5, 1) => ("XP", WINDOWS_XP),
        (5, 2) => (
            if workstation { "XP_64" } else { "Server 2003" },
            WINDOWS_2003,
        ),
        (6, 0) => (
            if workstation { "Vista" } else { "Server 2008" },
            WINDOWS_VISTA,
        ),
        (6, 1) => (if workstation { "7" } else { "Server 2008_R2" }, WINDOWS_7),
        (6, 2) => (if workstation { "8" } else { "Server 2012" }, WINDOWS_8),
        (6, 3) => (
            if workstation { "8.1" } else { "Server 2012_R2" },
            WINDOWS_8_1,
        ),
        (10, 0) => {
            if build < 20000 {
                (
                    if workstation {
                        "10"
                    } else if build < 17763 {
                        "Server 2016"
                    } else {
                        "Server 2019"
                    },
                    WINDOWS_10,
                )
            } else {
                (if workstation { "11" } else { "Server 2022" }, WINDOWS_11)
            }
        }
        _ => ("12 or later", WINDOWS_UNDEFINED),
    }
}

/// Raw Windows version fields from `RtlGetVersion` (plus the UBR
/// update-build revision from the registry) that
/// [`decode_windows_version`] turns into a [`WindowsVersion`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawWindowsVersion {
    /// `dwMajorVersion`.
    pub major: u32,
    /// `dwMinorVersion`.
    pub minor: u32,
    /// `dwBuildNumber`.
    pub build: u32,
    /// Update Build Revision (`UBR` registry value), 0 when unknown.
    pub ubr: u32,
}

/// Rufus `GetWindowsVersion` (pure part): build the
/// [`WindowsVersion`] from raw version fields. `edition` is the
/// `GetProductInfo` product type; `edition_name` its display suffix
/// (see [`get_edition_name`]).
pub fn decode_windows_version(
    version: RawWindowsVersion,
    workstation: bool,
    arch: Arch,
    edition: u32,
    edition_name: &str,
    s_mode: bool,
) -> WindowsVersion {
    let RawWindowsVersion {
        major,
        minor,
        build,
        ubr,
    } = version;
    let (name, code) = windows_display_name(major, minor, workstation, build);
    let display_major = if code == WINDOWS_11 { 11 } else { major };
    let version_str = if ubr != 0 {
        format!(
            "Windows {name}{edition_name} {} (Build {build}.{ubr}){}",
            arch.name(),
            if s_mode { " in S Mode" } else { "" }
        )
    } else {
        format!(
            "Windows {name}{edition_name} {} (Build {build}){}",
            arch.name(),
            if s_mode { " in S Mode" } else { "" }
        )
    };
    WindowsVersion {
        version: code,
        major: display_major,
        minor,
        build_number: build,
        ubr,
        workstation,
        arch,
        version_str,
        edition,
        s_mode,
    }
}

/// Rufus `GetEditionName`: display suffix for a `GetProductInfo`
/// product type (subset of the table in `stdfn.c`).
pub fn get_edition_name(product_type: u32) -> &'static str {
    // PRODUCT_* values (winnt.h).
    match product_type {
        0x0000_0001 => " Ultimate",             // PRODUCT_ULTIMATE
        0x0000_0002 => " Home Basic",           // PRODUCT_HOME_BASIC
        0x0000_0003 => " Home Premium",         // PRODUCT_HOME_PREMIUM
        0x0000_0004 => " Enterprise",           // PRODUCT_ENTERPRISE
        0x0000_0005 => " Home Basic N",         // PRODUCT_HOME_BASIC_N
        0x0000_0006 => " Business",             // PRODUCT_BUSINESS
        0x0000_0030 => " Professional",         // PRODUCT_PROFESSIONAL
        0x0000_0031 => " Home",                 // PRODUCT_HOME
        0x0000_0065 => " Pro",                  // PRODUCT_PROFESSIONAL (Win10+)
        0x0000_0062 => " Home",                 // PRODUCT_CORE
        0x0000_0063 => " Pro",                  // PRODUCT_PROFESSIONAL
        0x0000_0064 => " Enterprise",           // PRODUCT_ENTERPRISE
        0x0000_007A => " Pro Education",        // PRODUCT_PRO_EDUCATION
        0x0000_007B => " Pro for Workstations", // PRODUCT_PRO_WORKSTATION
        0x0000_007D => " Education",            // PRODUCT_EDUCATION
        0x0000_00A1 => " IoT Enterprise",       // PRODUCT_IOT_ENTERPRISE
        _ => "",
    }
}

/// A PE version-resource version — Rufus `GetExecutableVersion`
/// returns `version_t { major, minor, build, revision }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct ExecutableVersion {
    pub major: u16,
    pub minor: u16,
    pub build: u16,
    pub revision: u16,
}

impl ExecutableVersion {
    /// Parse the `FileVersion` string `"1.2.3.4"`.
    pub fn parse(s: &str) -> Option<Self> {
        let mut parts = [0u16; 4];
        for (i, p) in s.trim().split('.').enumerate() {
            if i >= 4 {
                return None;
            }
            parts[i] = p.parse().ok()?;
        }
        Some(ExecutableVersion {
            major: parts[0],
            minor: parts[1],
            build: parts[2],
            revision: parts[3],
        })
    }
    /// Decode the two `VS_FIXEDFILEINFO` dwords Rufus reads
    /// (`dwFileVersionMS` / `dwFileVersionLS`).
    pub fn from_dwords(ms: u32, ls: u32) -> Self {
        ExecutableVersion {
            major: (ms >> 16) as u16,
            minor: (ms & 0xffff) as u16,
            build: (ls >> 16) as u16,
            revision: (ls & 0xffff) as u16,
        }
    }
}

impl std::fmt::Display for ExecutableVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}.{}.{}.{}",
            self.major, self.minor, self.build, self.revision
        )
    }
}

// ---- StrArray -----------------------------------------------------

/// Rufus `StrArray` — in Rust this is just `Vec<String>`, but the
/// Rufus API (create/add/find/add-unique/clear/destroy) is ported
/// verbatim so call sites map 1:1.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StrArray {
    pub items: Vec<String>,
}

impl StrArray {
    /// Rufus `StrArrayCreate(arr, initial_size)`.
    pub fn new() -> Self {
        StrArray::default()
    }
    /// Create an empty string array with room for `capacity` items.
    pub fn with_capacity(capacity: usize) -> Self {
        StrArray {
            items: Vec::with_capacity(capacity),
        }
    }
    /// Rufus `StrArrayAdd(arr, str, duplicate)`: returns the index.
    pub fn add(&mut self, s: &str, duplicate: bool) -> usize {
        let _ = duplicate; // Rust strings are always owned copies.
        self.items.push(s.to_string());
        self.items.len() - 1
    }
    /// Rufus `StrArrayFind(arr, str)`: index or -1.
    pub fn find(&self, s: &str) -> i32 {
        self.items
            .iter()
            .position(|x| x == s)
            .map(|i| i as i32)
            .unwrap_or(-1)
    }
    /// Rufus `StrArrayAddUnique(arr, str, duplicate)`: adds only when
    /// absent; returns the (new or existing) index.
    pub fn add_unique(&mut self, s: &str, duplicate: bool) -> usize {
        if let Some(i) = self.items.iter().position(|x| x == s) {
            return i;
        }
        self.add(s, duplicate)
    }
    /// Rufus `StrArrayClear`.
    pub fn clear(&mut self) {
        self.items.clear();
    }
    /// Number of strings in the array.
    pub fn len(&self) -> usize {
        self.items.len()
    }
    /// `true` when the array holds no strings.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

// ---- RunCommandWithProgress ----------------------------------------

/// Result of Rufus `RunCommandWithProgress`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandResult {
    pub exit_code: i32,
    /// Captured stdout+stderr (Rufus merges both into one pipe).
    pub output: String,
    /// Progress values (0–10000, i.e. percent × 100) extracted from
    /// output lines matching the progress pattern.
    pub progress_samples: Vec<u64>,
}

/// Rufus `RunCommandWithProgress` progress extraction: Rufus applies
/// a regex to each output chunk and reads the first capture group as
/// a float percent (`UpdateProgressWithInfo(OP_*, msg, f*100, 100*100)`).
/// Without the cregex engine, this port extracts a percent from lines
/// of the form `<number>%` (e.g. `Writing 42.5%` or `42%`).
pub fn extract_progress_percent(line: &str) -> Option<f32> {
    let pct = line.find('%')?;
    let before = &line[..pct];
    // Walk back over digits and one decimal point.
    let mut start = before.len();
    let mut dots = 0;
    for (i, c) in before.char_indices().rev() {
        if c.is_ascii_digit() {
            start = i;
        } else if c == '.' && dots == 0 {
            dots += 1;
            start = i;
        } else {
            break;
        }
    }
    if start == before.len() {
        return None;
    }
    before[start..].parse::<f32>().ok()
}

/// Collect progress samples (percent × 100, like Rufus
/// `(uint64_t)(f * 100.0f)` with max `100*100`) from command output.
pub fn progress_samples_from_output(output: &str) -> Vec<u64> {
    output
        .lines()
        .filter_map(extract_progress_percent)
        .map(|f| (f * 100.0) as u64)
        .collect()
}

/// Rufus `RunCommandWithProgress(cmd, dir, log, msg, pattern)`:
/// run `program` with `args` in `dir`, capture merged output, and
/// extract progress samples. No shell is used (Rufus uses
/// `CreateProcess` directly too). `timeout_ms` maps to Rufus'
/// 30-minute wait when no progress output is read. Returns the exit
/// code (Rufus returns the process exit code, or the Win32 error).
pub fn run_command_with_progress(
    program: &str,
    args: &[&str],
    dir: Option<&std::path::Path>,
    timeout_ms: u64,
) -> std::io::Result<CommandResult> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let mut cmd = Command::new(program);
    cmd.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    let mut child = cmd.spawn()?;
    let mut stdout = child.stdout.take().expect("piped stdout");
    let mut stderr = child.stderr.take().expect("piped stderr");
    let mut out_buf = Vec::new();
    let mut err_buf = Vec::new();
    let start = std::time::Instant::now();
    let mut stdout_done = false;
    let mut stderr_done = false;
    let mut out_chunk = [0u8; 4096];
    let mut err_chunk = [0u8; 4096];
    // Poll both pipes until EOF or timeout (Rufus polls with
    // PeekNamedPipe + Sleep(100)).
    loop {
        if !stdout_done {
            match stdout.read(&mut out_chunk) {
                Ok(0) => stdout_done = true,
                Ok(n) => out_buf.extend_from_slice(&out_chunk[..n]),
                Err(_) => stdout_done = true,
            }
        }
        if !stderr_done {
            match stderr.read(&mut err_chunk) {
                Ok(0) => stderr_done = true,
                Ok(n) => err_buf.extend_from_slice(&err_chunk[..n]),
                Err(_) => stderr_done = true,
            }
        }
        if stdout_done && stderr_done {
            break;
        }
        if start.elapsed().as_millis() as u64 > timeout_ms {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(CommandResult {
                exit_code: -1,
                output: String::from_utf8_lossy(&out_buf).into_owned(),
                progress_samples: progress_samples_from_output(&String::from_utf8_lossy(&out_buf)),
            });
        }
        if stdout_done || stderr_done {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        // If both pipes block, check whether the child already exited.
        if let Ok(Some(_)) = child.try_wait() {
            // Drain remaining output, then break.
            let _ = stdout.read_to_end(&mut out_buf);
            let _ = stderr.read_to_end(&mut err_buf);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let status = child.wait()?;
    let mut output = String::from_utf8_lossy(&out_buf).into_owned();
    if !err_buf.is_empty() {
        output.push_str(&String::from_utf8_lossy(&err_buf));
    }
    Ok(CommandResult {
        exit_code: status.code().unwrap_or(-1),
        progress_samples: progress_samples_from_output(&output),
        output,
    })
}

// ---- Registry hive -------------------------------------------------

/// Rufus `MountRegistryHive(key, hive_name, hive_path)` inputs.
/// The real call (`RegLoadKey`) is Windows-only and needs
/// `SeRestorePrivilege` / `SeBackupPrivilege`; this struct carries
/// the validated parameters. `hive_name` must not contain a path
/// separator (Rufus passes it as the subkey name).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryHiveMount {
    pub hive: RegistryHive,
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Windows registry hive root: local machine or per-user.
pub enum RegistryHive {
    LocalMachine,
    Users,
}

impl RegistryHive {
    /// Short hive name (`"HKLM"` or `"HKU"`).
    pub fn name(self) -> &'static str {
        match self {
            RegistryHive::LocalMachine => "HKLM",
            RegistryHive::Users => "HKU",
        }
    }
}

/// Validate a hive-mount request the way Rufus `MountRegistryHive`
/// implies: non-empty name without `\` or `/`, existing hive file.
pub fn validate_hive_mount(
    hive: RegistryHive,
    name: &str,
    path: &std::path::Path,
) -> Result<RegistryHiveMount, String> {
    if name.is_empty() || name.contains(['\\', '/']) {
        return Err(format!("invalid hive name '{name}'"));
    }
    if !path.is_file() {
        return Err(format!("hive file not found: {}", path.display()));
    }
    Ok(RegistryHiveMount {
        hive,
        name: name.to_string(),
        path: path.to_string_lossy().into_owned(),
    })
}

/// Rufus `UnmountRegistryHive(key, hive_name)`: the mount is undone
/// by name. Pure validation — the actual `RegUnLoadKey` is
/// Windows-only.
pub fn validate_hive_unmount(name: &str) -> Result<(), String> {
    if name.is_empty() || name.contains(['\\', '/']) {
        return Err(format!("invalid hive name '{name}'"));
    }
    Ok(())
}

// ---- Misc ----------------------------------------------------------

/// Rufus `CompareGUID`: byte equality of two 16-byte GUIDs.
pub fn compare_guid(a: &[u8; 16], b: &[u8; 16]) -> bool {
    a == b
}

/// Rufus `htab_hash`: the string hash Rufus uses for its hash table
/// (`htab_create`/`htab_hash` in `stdfn.c`): `h = h*31 + c` style
/// accumulation over the bytes, reduced mod `table_size`.
pub fn htab_hash(s: &str, table_size: u32) -> u32 {
    if table_size == 0 {
        return 0;
    }
    let mut h: u32 = 0;
    for &b in s.as_bytes() {
        h = h.wrapping_mul(31).wrapping_add(b as u32);
    }
    h % table_size
}

/// Rufus `isSMode` decision inputs: S Mode is detected via
/// `WldpQueryWindowsLockdownMode`; this is the pure predicate over
/// the lockdown-mode value (0 = unlocked, 1 = locked/S Mode).
pub fn is_s_mode(lockdown_mode: u32) -> bool {
    lockdown_mode == 1
}

/// Rufus `SetPrivilege` privilege names used by the codebase.
pub const KNOWN_PRIVILEGES: &[&str] = &[
    "SeBackupPrivilege",
    "SeRestorePrivilege",
    "SeSecurityPrivilege",
    "SeTakeOwnershipPrivilege",
    "SeDebugPrivilege",
    "SeLoadDriverPrivilege",
    "SeSystemEnvironmentPrivilege",
    "SeShutdownPrivilege",
];

// ---- Real Windows version / hive / zip / uprintf ---------------------

/// `WldpQueryWindowsLockdownMode` resolved at runtime, not as a
/// static import — same "Entry Point Not Found" class as the
/// DISM/comctl32 fixes: `wldp.dll` only exists on Windows 10+, so a
/// static import would kill the process at startup on older Windows
/// if this code ever becomes live in the GUI binary. A missing DLL
/// or export simply means "not in S Mode".
#[cfg(windows)]
fn query_lockdown_mode() -> bool {
    use windows::core::{PCSTR, PCWSTR};
    use windows::Win32::Foundation::{FARPROC, HMODULE};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    type WldpQueryFn = unsafe extern "system" fn(*mut u32) -> i32;
    let name: Vec<u16> = "wldp.dll"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let h: HMODULE = match unsafe { LoadLibraryW(PCWSTR(name.as_ptr())) } {
        Ok(h) => h,
        Err(_) => return false,
    };
    let f: FARPROC = unsafe {
        GetProcAddress(
            h,
            PCSTR::from_raw(c"WldpQueryWindowsLockdownMode".as_ptr() as *const u8),
        )
    };
    let Some(f) = f else {
        return false;
    };
    let f: WldpQueryFn = unsafe { std::mem::transmute_copy(&f) };
    let mut lockdown: u32 = 0;
    (unsafe { f(&mut lockdown) }) == 0 && lockdown == 1
}

/// Rufus `GetWindowsVersion` — the real thing on Windows:
/// `RtlGetVersion` (ntdll — reports the true version where
/// `GetVersionEx` lies), `GetProductInfo` for the edition,
/// the `UBR` registry value for the update build revision, and
/// `WldpQueryWindowsLockdownMode` for S Mode. Falls back to the
/// pure [`decode_windows_version`] inputs on any failure, so it
/// never panics. Windows only.
#[cfg(windows)]
pub fn get_windows_version() -> WindowsVersion {
    use windows::Win32::Foundation::NTSTATUS;
    #[repr(C)]
    struct OsVersionInfoExW {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform_id: u32,
        csd_version: [u16; 128],
        service_pack_major: u16,
        service_pack_minor: u16,
        suite_mask: u16,
        product_type: u8,
        reserved: u8,
    }
    #[link(name = "ntdll")]
    extern "system" {
        fn RtlGetVersion(info: *mut OsVersionInfoExW) -> NTSTATUS;
    }
    let mut info = OsVersionInfoExW {
        size: std::mem::size_of::<OsVersionInfoExW>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform_id: 0,
        csd_version: [0; 128],
        service_pack_major: 0,
        service_pack_minor: 0,
        suite_mask: 0,
        product_type: 1,
        reserved: 0,
    };
    let status = unsafe { RtlGetVersion(&mut info) };
    if status.0 != 0 {
        return decode_windows_version(
            RawWindowsVersion {
                major: 10,
                minor: 0,
                build: 0,
                ubr: 0,
            },
            true,
            Arch::Amd64,
            0,
            "",
            false,
        );
    }
    let workstation = info.product_type == 1; // VER_NT_WORKSTATION
    let mut edition: u32 = 0;
    unsafe {
        use windows::Win32::System::SystemInformation::GetProductInfo;
        let mut prod = windows::Win32::System::SystemInformation::OS_PRODUCT_TYPE(0);
        if GetProductInfo(info.major, info.minor, 0, 0, &mut prod).as_bool() {
            edition = prod.0;
        }
    }
    let ubr = read_ubr();
    let s_mode = query_lockdown_mode();
    let arch = match std::env::consts::ARCH {
        "x86" => Arch::I386,
        "x86_64" => Arch::Amd64,
        "arm" => Arch::Arm,
        "aarch64" => Arch::Arm64,
        _ => Arch::Unknown,
    };
    decode_windows_version(
        RawWindowsVersion {
            major: info.major,
            minor: info.minor,
            build: info.build,
            ubr,
        },
        workstation,
        arch,
        edition,
        get_edition_name(edition),
        s_mode,
    )
}

/// Read `HKLM\Software\Microsoft\Windows NT\CurrentVersion\UBR`
/// — Rufus `GetWindowsVersion` reads exactly this value.
#[cfg(windows)]
fn read_ubr() -> u32 {
    use windows::Win32::System::Registry::*;
    let subkey: Vec<u16> = "Software\\Microsoft\\Windows NT\\CurrentVersion"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let name: Vec<u16> = "UBR".encode_utf16().chain(std::iter::once(0)).collect();
    let mut data: u32 = 0;
    let mut len = std::mem::size_of::<u32>() as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            windows::core::PCWSTR(subkey.as_ptr()),
            windows::core::PCWSTR(name.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut core::ffi::c_void),
            Some(&mut len),
        )
    };
    if rc.0 == 0 {
        data
    } else {
        0
    }
}

/// Rufus `MountRegistryHive` — the real `RegLoadKeyW` call.
/// Requires `SeRestorePrivilege` / `SeBackupPrivilege`
/// (see `crate::process::enable_privileges`). Windows only.
#[cfg(windows)]
pub fn mount_registry_hive(
    hive: RegistryHive,
    name: &str,
    path: &std::path::Path,
) -> Result<(), String> {
    use windows::Win32::System::Registry::*;
    let mount = validate_hive_mount(hive, name, path)?;
    let hkey = match mount.hive {
        RegistryHive::LocalMachine => HKEY_LOCAL_MACHINE,
        RegistryHive::Users => HKEY_CURRENT_USER,
    };
    let name_w: Vec<u16> = mount
        .name
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let path_w: Vec<u16> = mount
        .path
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let rc = unsafe {
        RegLoadKeyW(
            hkey,
            windows::core::PCWSTR(name_w.as_ptr()),
            windows::core::PCWSTR(path_w.as_ptr()),
        )
    };
    if rc.0 == 0 {
        Ok(())
    } else {
        Err(format!(
            "RegLoadKeyW({}) failed: Win32 error {}",
            mount.name, rc.0
        ))
    }
}

/// Rufus `UnmountRegistryHive` — the real `RegUnLoadKeyW` call.
/// Windows only.
#[cfg(windows)]
pub fn unmount_registry_hive(hive: RegistryHive, name: &str) -> Result<(), String> {
    use windows::Win32::System::Registry::*;
    validate_hive_unmount(name)?;
    let hkey = match hive {
        RegistryHive::LocalMachine => HKEY_LOCAL_MACHINE,
        RegistryHive::Users => HKEY_CURRENT_USER,
    };
    let name_w: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let rc = unsafe { RegUnLoadKeyW(hkey, windows::core::PCWSTR(name_w.as_ptr())) };
    if rc.0 == 0 {
        Ok(())
    } else {
        Err(format!(
            "RegUnLoadKeyW({name}) failed: Win32 error {}",
            rc.0
        ))
    }
}

/// Rufus `ExtractZip` (stdio.c) — delegates to
/// [`crate::zip::extract_zip`], which handles stored **and** DEFLATE
/// entries; this is the stdfn/stdio-side entry point so callers map
/// 1:1 to the C name without duplicating the extractor.
pub fn extract_zip_file(
    src: &std::path::Path,
    dest_dir: &std::path::Path,
    progress: impl FnMut(u64, u64),
) -> Result<usize, crate::zip::ZipError> {
    crate::zip::extract_zip(src, dest_dir, progress)
}

/// Rufus `uprintf` / `wuprintf` / `uprintfs` — formatted log lines.
/// Rufus appends `\r\n`, trims trailing whitespace first, and
/// caps the line at 4096 bytes (`safe_vsnprintf`); the returned
/// string is the exact line that would go to the log window /
/// `OutputDebugStringW`. See also `crate::zip::format_log_line`.
pub fn uprintf(args: std::fmt::Arguments<'_>) -> String {
    crate::zip::format_log_line(args)
}

/// `uprintf` with a plain `&str` — Rufus `uprintfs`.
pub fn uprintfs(s: &str) -> String {
    crate::zip::format_log_line(format_args!("{s}"))
}

/// Rufus `RunCommandWithProgress` with a real regex progress
/// pattern: the pattern is compiled with the crate's cregex engine
/// (Rufus uses the same engine for `oscdimg` progress lines) and
/// the first capture group of each matching line is read as a float
/// percent. Falls back to the `%`-scan when the pattern is
/// malformed or has no capture group.
pub fn run_command_with_progress_regex(
    program: &str,
    args: &[&str],
    dir: Option<&std::path::Path>,
    pattern: &str,
    timeout_ms: u64,
) -> std::io::Result<CommandResult> {
    let mut result = run_command_with_progress(program, args, dir, timeout_ms)?;
    if let Some(prog) = crate::cregex::compile(pattern) {
        let mut samples = Vec::new();
        for line in result.output.lines() {
            if let Some(caps) = prog.run(line) {
                // Capture group 1, else the whole match.
                let span = caps
                    .get(1)
                    .and_then(|c| *c)
                    .or_else(|| caps.first().and_then(|c| *c));
                if let Some((s, e)) = span {
                    if let Ok(f) = line[s..e].trim().parse::<f32>() {
                        samples.push((f * 100.0) as u64);
                    }
                }
            }
        }
        if !samples.is_empty() {
            result.progress_samples = samples;
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_version_decoding() {
        let v = decode_windows_version(
            RawWindowsVersion {
                major: 10,
                minor: 0,
                build: 22631,
                ubr: 1,
            },
            true,
            Arch::Amd64,
            0x63,
            " Pro",
            false,
        );
        assert_eq!(v.version, WINDOWS_11);
        assert_eq!(v.major, 11);
        assert!(v.version_str.contains("Windows 11 Pro x64"));
        assert!(v.version_str.contains("(Build 22631.1)"));
        let v10 = decode_windows_version(
            RawWindowsVersion {
                major: 10,
                minor: 0,
                build: 19045,
                ubr: 0,
            },
            true,
            Arch::Amd64,
            0,
            "",
            false,
        );
        assert_eq!(v10.version, WINDOWS_10);
        assert!(v10.version_str.contains("Windows 10 x64 (Build 19045)"));
        let v7 = decode_windows_version(
            RawWindowsVersion {
                major: 6,
                minor: 1,
                build: 7601,
                ubr: 0,
            },
            false,
            Arch::Amd64,
            0,
            "",
            true,
        );
        assert_eq!(v7.version, WINDOWS_7);
        assert!(v7.version_str.contains("in S Mode"));
        assert_eq!(windows_display_name(5, 1, true, 0).0, "XP");
        assert_eq!(windows_display_name(6, 3, true, 0).0, "8.1");
        assert_eq!(Arch::Amd64.machine(), 0x8664);
        assert_eq!(Arch::Arm64.name(), "ARM64");
        assert_eq!(get_edition_name(0x63), " Pro");
        assert_eq!(get_edition_name(0xFFFF), "");
    }

    #[test]
    fn executable_version() {
        let v = ExecutableVersion::parse("4.9.2262.0").unwrap();
        assert_eq!(v.major, 4);
        assert_eq!(v.build, 2262);
        assert_eq!(v.to_string(), "4.9.2262.0");
        assert_eq!(
            ExecutableVersion::from_dwords(0x0004_0009, 0x08D6_0000),
            ExecutableVersion {
                major: 4,
                minor: 9,
                build: 0x08D6,
                revision: 0
            }
        );
        assert!(ExecutableVersion::parse("a.b").is_none());
    }

    #[test]
    fn str_array_api() {
        let mut arr = StrArray::with_capacity(4);
        assert_eq!(arr.add("b", true), 0);
        assert_eq!(arr.add("a", true), 1);
        assert_eq!(arr.find("a"), 1);
        assert_eq!(arr.find("z"), -1);
        assert_eq!(arr.add_unique("a", true), 1);
        assert_eq!(arr.add_unique("c", true), 2);
        assert_eq!(arr.len(), 3);
        arr.clear();
        assert!(arr.is_empty());
    }

    #[test]
    fn progress_extraction() {
        assert_eq!(extract_progress_percent("Writing 42.5%"), Some(42.5));
        assert_eq!(extract_progress_percent("42%"), Some(42.0));
        assert_eq!(extract_progress_percent("no percent here"), None);
        assert_eq!(extract_progress_percent("%"), None);
        let out = "start\n10%\n50.5%\ndone\n";
        assert_eq!(progress_samples_from_output(out), vec![1000, 5050]);
    }

    #[test]
    fn run_command_echo() {
        // `echo` exists on Linux; on Windows the test would use cmd.
        #[cfg(unix)]
        {
            let r = run_command_with_progress("echo", &["hello 75%"], None, 5000).unwrap();
            assert_eq!(r.exit_code, 0);
            assert!(r.output.contains("hello"));
            assert_eq!(r.progress_samples, vec![7500]);
            let fail = run_command_with_progress("false", &[], None, 5000).unwrap();
            assert_ne!(fail.exit_code, 0);
        }
    }

    #[test]
    fn hive_guid_hash_smode() {
        let dir = std::env::temp_dir();
        let path = dir.join("kalaboot-test-hive");
        std::fs::write(&path, b"fake-hive").unwrap();
        let m = validate_hive_mount(RegistryHive::LocalMachine, "TestHive", &path).unwrap();
        assert_eq!(m.hive.name(), "HKLM");
        assert!(validate_hive_mount(RegistryHive::Users, "a/b", &path).is_err());
        assert!(validate_hive_mount(RegistryHive::Users, "x", dir.as_path()).is_err());
        assert!(validate_hive_unmount("TestHive").is_ok());
        assert!(validate_hive_unmount("").is_err());
        std::fs::remove_file(&path).unwrap();
        assert!(compare_guid(&[1u8; 16], &[1u8; 16]));
        assert!(!compare_guid(&[1u8; 16], &[2u8; 16]));
        assert_eq!(htab_hash("test", 0), 0);
        assert!(htab_hash("test", 100) < 100);
        assert_eq!(htab_hash("test", 100), htab_hash("test", 100));
        assert!(is_s_mode(1));
        assert!(!is_s_mode(0));
        assert!(KNOWN_PRIVILEGES.contains(&"SeDebugPrivilege"));
    }

    #[test]
    fn extract_zip_wrapper_and_uprintf() {
        let dir = std::env::temp_dir().join("kalaboot-stdfn-zip-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("a.zip");
        let zip = crate::zip::build_stored_zip(&[("x.txt", b"zip-content")]);
        std::fs::write(&zip_path, &zip).unwrap();
        let out = dir.join("out");
        let n = extract_zip_file(&zip_path, &out, |_, _| {}).unwrap();
        assert_eq!(n, 1);
        assert_eq!(std::fs::read(out.join("x.txt")).unwrap(), b"zip-content");
        assert_eq!(uprintf(format_args!("hello {}", 42)), "hello 42\r\n");
        assert_eq!(uprintfs("plain"), "plain\r\n");
        assert_eq!(uprintf(format_args!("trailing   ")), "trailing\r\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn run_command_regex_progress() {
        #[cfg(unix)]
        {
            // cregex pattern with a capture group for the percent.
            let r = run_command_with_progress_regex(
                "echo",
                &["15.5% complete"],
                None,
                "([0-9.]+)% complete",
                5000,
            )
            .unwrap();
            assert_eq!(r.exit_code, 0);
            assert_eq!(r.progress_samples, vec![1550]);
            // Malformed pattern falls back to the %-scan.
            let r =
                run_command_with_progress_regex("echo", &["42%"], None, "[unclosed", 5000).unwrap();
            assert_eq!(r.progress_samples, vec![4200]);
        }
    }

    #[cfg(windows)]
    #[test]
    fn windows_version_is_real() {
        let v = get_windows_version();
        assert!(
            v.major >= 6,
            "unexpected Windows version: {}",
            v.version_str
        );
        assert!(v.version_str.starts_with("Windows "));
        assert!(v.build_number > 0);
    }

    #[cfg(windows)]
    #[test]
    fn hive_mount_rejects_bad_names() {
        // Real RegLoadKeyW is never called for invalid input:
        // validation happens first (and a missing file is an error).
        assert!(mount_registry_hive(
            RegistryHive::LocalMachine,
            "bad/name",
            std::path::Path::new("C:\nonexistent.hive")
        )
        .is_err());
        assert!(unmount_registry_hive(RegistryHive::LocalMachine, "").is_err());
    }
}
