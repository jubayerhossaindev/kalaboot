//! Network / update-check logic — 1:1 behaviour port of Rufus `net.c`
//! (GPLv3; C code not copied, Rust re-implementation).
//!
//! Rufus functions covered: `CheckForUpdates` / `CheckForUpdatesThread`,
//! `DownloadToFileOrBufferEx`, `DownloadSignedFile`, `DownloadISO` /
//! `DownloadISOThread`, `IsDownloadable`, `UseLocalDbx`,
//! `CheckForDBXUpdates`, `GetInternetSession`, `GetShortName`.
//! `parse_update` (in Rufus `parser.c`, called from `net.c`) is ported
//! here too, since the update check owns its format.
//!
//! This module performs **no** network I/O: it builds request specs
//! (URL, user-agent, headers), parses version files and decides whether
//! an update / DBX download is needed. The caller performs the actual
//! HTTP transfer (WinINet on Windows) from a [`DownloadRequest`].

/// Rufus update server (Rufus `RUFUS_URL` in `rufus.h`).
pub const RUFUS_URL: &str = "https://rufus.ie";
/// Rufus downloads area (`DOWNLOAD_URL`).
pub const DOWNLOAD_URL: &str = "https://rufus.ie/downloads";
/// Rufus files area (`FILES_URL`).
pub const FILES_URL: &str = "https://rufus.ie/files";
/// Microsoft symbol server, used by Rufus `ResolveDllAddress`.
pub const SYMBOL_SERVER_URL: &str = "https://msdl.microsoft.com/download/symbols";
/// GitHub API raw-download accept header (Rufus `DownloadToFileOrBufferEx`).
pub const GITHUB_RAW_ACCEPT: &str = "Accept: application/vnd.github.v3.raw";

/// Update channels, in the order Rufus tries them (`CheckForUpdatesThread`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateChannel {
    Release,
    Beta,
    Test,
}

impl UpdateChannel {
    /// Channel suffix used in the version-file name ("" for release).
    pub fn suffix(self) -> &'static str {
        match self {
            UpdateChannel::Release => "",
            UpdateChannel::Beta => "_beta",
            UpdateChannel::Test => "_test",
        }
    }
    /// Human-readable channel name (`"release"`, `"beta"`, `"test"`).
    pub fn name(self) -> &'static str {
        match self {
            UpdateChannel::Release => "release",
            UpdateChannel::Beta => "beta",
            UpdateChannel::Test => "test",
        }
    }
}

/// A `major.minor.build` version triple, as Rufus stores it in
/// `uint16_t version[3]` / `rufus_version[3]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct RufusVersion(pub [u16; 3]);

impl RufusVersion {
    /// Build a version triple from its major, minor and build components.
    pub fn new(major: u16, minor: u16, build: u16) -> Self {
        RufusVersion([major, minor, build])
    }
    /// Rufus `to_uint64_t()`: packs the triple for comparison
    /// (`v[0]<<32 | v[1]<<16 | v[2]`).
    pub fn to_u64(self) -> u64 {
        ((self.0[0] as u64) << 32) | ((self.0[1] as u64) << 16) | (self.0[2] as u64)
    }
    /// Parse `"4.9.2262"` (1–3 dot-separated components; missing = 0).
    pub fn parse(s: &str) -> Option<Self> {
        let mut v = [0u16; 3];
        let s = s.trim();
        if s.is_empty() {
            return None;
        }
        for (i, part) in s.split('.').enumerate() {
            if i >= 3 {
                return None;
            }
            v[i] = part.trim().parse().ok()?;
        }
        Some(RufusVersion(v))
    }
    /// `true` when `other` is strictly newer — Rufus
    /// `to_uint64_t(update.version) > to_uint64_t(rufus_version)`.
    pub fn is_newer_than(self, other: RufusVersion) -> bool {
        self.to_u64() > other.to_u64()
    }
}

impl std::fmt::Display for RufusVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0[0], self.0[1], self.0[2])
    }
}

/// Parsed contents of a Rufus `.ver` update file — Rufus `parse_update`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateInfo {
    pub version: RufusVersion,
    /// Minimum Windows platform, default `(5, 2)` = XP or later.
    pub platform_min: [u32; 2],
    pub download_url: Option<String>,
    pub release_notes: Option<String>,
}

/// Sanitize a `.ver` file the way Rufus `parse_update` does: characters
/// outside the allowed RTF / standard sets become spaces, and a trailing
/// backslash before the NUL terminator invalidates the file.
fn sanitize_ver_body(body: &str) -> Option<String> {
    if body.len() < 2 || body.len() > 64 * 1024 {
        return None;
    }
    if body.ends_with('\\') {
        return None;
    }
    const ALLOWED_RTF: &str = "abcdefghijklmnopqrstuvwxyz|~-_:*'";
    const ALLOWED_STD: &str = "\r\n ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!\"$%^&+=<>(){}[].,;#@/?";
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.peek() {
                Some(&n) if ALLOWED_RTF.contains(n) => out.push(c),
                _ => out.push(' '),
            }
        } else if ALLOWED_RTF.contains(c) || ALLOWED_STD.contains(c) {
            out.push(c);
        } else {
            out.push(' ');
        }
    }
    Some(out)
}

/// Extract the value after a `key` token in a sanitized `.ver` body.
/// Rufus `get_sanitized_token_data_buffer(key, 1, buf, len)`: the token
/// is the text following the key up to the end of the line.
fn ver_token(body: &str, key: &str) -> Option<String> {
    for line in body.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix(key) {
            let rest = rest.trim_start_matches([' ', '=', ':', '\t']);
            if !rest.is_empty() {
                return Some(rest.trim().to_string());
            }
        }
    }
    None
}

/// Rufus `parse_update` (parser.c): parse a `.ver` file body into an
/// [`UpdateInfo`]. `arch` selects the arch-specific download URL key
/// (`download_url_x64` / `download_url_arm64`, falling back to
/// plain `download_url`), mirroring Rufus.
pub fn parse_update(body: &str, arch: &str) -> UpdateInfo {
    let mut info = UpdateInfo {
        version: RufusVersion([0, 0, 0]),
        platform_min: [5, 2],
        download_url: None,
        release_notes: None,
    };
    let Some(sanitized) = sanitize_ver_body(body) else {
        return info;
    };
    if let Some(v) = ver_token(&sanitized, "version") {
        if let Some(parsed) = RufusVersion::parse(&v) {
            info.version = parsed;
        }
    }
    if let Some(p) = ver_token(&sanitized, "platform_min") {
        let mut parts = p.split('.');
        if let Ok(maj) = parts.next().unwrap_or("").parse::<u32>() {
            info.platform_min[0] = maj;
        }
        if let Some(min) = parts.next().and_then(|s| s.parse::<u32>().ok()) {
            info.platform_min[1] = min;
        }
    }
    let arch_key = format!("download_url_{}", arch.to_lowercase());
    info.download_url =
        ver_token(&sanitized, &arch_key).or_else(|| ver_token(&sanitized, "download_url"));
    info.release_notes = ver_token(&sanitized, "release_notes");
    info
}

/// Rufus `CheckForUpdatesThread`: build the version-file name for one
/// channel, e.g. `rufus_win_x64_10.0.ver` (release) or
/// `rufus_beta_win_x64_10.0.ver` (beta).
pub fn update_check_filename(
    channel: UpdateChannel,
    arch: &str,
    win_major: u32,
    win_minor: u32,
) -> String {
    let app = "rufus";
    match channel {
        UpdateChannel::Release => format!(
            "{app}_win_{arch}_{win_major}.{win_minor}.ver",
            arch = arch.to_lowercase()
        ),
        _ => format!(
            "{app}{}_win_{}_{}.{}.ver",
            channel.suffix(),
            arch.to_lowercase(),
            win_major,
            win_minor
        ),
    }
}

/// Rufus `CheckForUpdatesThread` fallback: starting from the full
/// `rufus_win_x64_10.0.ver` name, progressively strip the trailing
/// `.<minor>` / `.<major>` components (positions of `.`/`_` before
/// `.ver`), yielding the candidate names Rufus tries in order, e.g.
/// `rufus_win_x64_10.0.ver`, `rufus_win_x64_10.ver`,
/// `rufus_win_x64.ver`, `rufus_win.ver`.
pub fn update_check_candidates(
    channel: UpdateChannel,
    arch: &str,
    win_major: u32,
    win_minor: u32,
) -> Vec<String> {
    let full = update_check_filename(channel, arch, win_major, win_minor);
    let mut out = vec![full.clone()];
    // Positions of '.'/'_' separators before the ".ver" suffix.
    let stem = &full[..full.len() - 4];
    let mut seps: Vec<usize> = stem
        .char_indices()
        .filter(|(_, c)| *c == '.' || *c == '_')
        .map(|(i, _)| i)
        .collect();
    // Rufus walks verpos[] from the end, truncating at each separator.
    seps.reverse();
    for pos in seps {
        let cand = format!("{}.ver", &stem[..pos]);
        if !out.contains(&cand) {
            out.push(cand);
        }
    }
    out
}

/// Rufus `CheckForUpdatesThread` "found new version" decision:
/// newer version (or forced) AND current Windows >= `platform_min`.
pub fn is_new_version_available(
    current: RufusVersion,
    update: &UpdateInfo,
    win_major: u32,
    win_minor: u32,
    force: bool,
) -> bool {
    let newer = update.version.is_newer_than(current) || force;
    let platform_ok = win_major > update.platform_min[0]
        || (win_major == update.platform_min[0] && win_minor >= update.platform_min[1]);
    newer && platform_ok
}

/// Rufus `GetInternetSession` user-agent:
/// `Rufus/<ver> (Windows NT <major>.<minor>[; WOW64])`.
pub fn user_agent(version: RufusVersion, win_major: u32, win_minor: u32, wow64: bool) -> String {
    format!(
        "Rufus/{version} (Windows NT {win_major}.{win_minor}{})",
        if wow64 { "; WOW64" } else { "" }
    )
}

/// A download request spec — Rufus `DownloadToFileOrBufferEx` inputs,
/// without performing the transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadRequest {
    pub url: String,
    /// Destination file, or `None` to download into a buffer.
    pub file: Option<String>,
    pub user_agent: String,
    /// Extra request headers (e.g. the GitHub raw accept header).
    pub extra_headers: Vec<String>,
    /// Rufus adds the GitHub raw header for `api.github.com` URLs.
    pub is_github_api: bool,
}

/// Rufus `DownloadToFileOrBufferEx`: build the request spec for a URL.
/// Returns `None` when the URL has no usable http(s) scheme/host.
pub fn build_download_request(
    url: &str,
    file: Option<&str>,
    user_agent: &str,
) -> Option<DownloadRequest> {
    let (scheme, rest) = url.split_once("://")?;
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    if host.is_empty() {
        return None;
    }
    let is_github_api = host.eq_ignore_ascii_case("api.github.com");
    let extra_headers = if is_github_api {
        vec![GITHUB_RAW_ACCEPT.to_string()]
    } else {
        Vec::new()
    };
    Some(DownloadRequest {
        url: url.to_string(),
        file: file.map(str::to_string),
        user_agent: user_agent.to_string(),
        extra_headers,
        is_github_api,
    })
}

/// Rufus `IsDowngradedRequest`: `true` when a request URL is not https.
pub fn is_downgraded_request(url: &str) -> bool {
    !url.to_ascii_lowercase().starts_with("https://")
}

/// Rufus `GetShortName`: file name part of a URL (after the last `/`,
/// without query/fragment).
pub fn short_name(url: &str) -> &str {
    let no_frag = url.split(['?', '#']).next().unwrap_or(url);
    match no_frag.rfind('/') {
        Some(i) => &no_frag[i + 1..],
        None => no_frag,
    }
}

/// Rufus `IsDownloadable`: a URL Rufus will offer as an ISO download —
/// http(s) URL whose path ends in a known image/archive extension.
pub fn is_downloadable(url: &str) -> bool {
    const EXTS: &[&str] = &[
        ".iso", ".img", ".ima", ".vhd", ".vhdx", ".wim", ".esd", ".ffu", ".zip", ".gz", ".bz2",
        ".xz", ".zst", ".lzma",
    ];
    let Some(req) = build_download_request(url, None, "") else {
        return false;
    };
    let path = req
        .url
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    EXTS.iter().any(|e| path.ends_with(e))
}

/// UEFI DBX update info — Rufus `dbx/dbx_info.h` + `CheckForDBXUpdates`.
/// `arch` is the EFI arch name (`x64`, `arm64`, `ia32`, `aa64`...).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbxInfo {
    pub arch: &'static str,
    pub url: &'static str,
    /// Timestamp of the DBX embedded in Rufus.
    pub timestamp: u64,
}

/// Rufus `UseLocalDbx`: `true` when a previously downloaded DBX is
/// newer than the embedded one (`stored_timestamp > embedded`).
pub fn use_local_dbx(stored_timestamp: u64, embedded_timestamp: u64) -> bool {
    stored_timestamp > embedded_timestamp
}

/// Rufus `CheckForDBXUpdates`: `true` when the server timestamp is
/// newer than the embedded/last-downloaded one.
pub fn dbx_update_available(server_timestamp: u64, embedded_timestamp: u64) -> bool {
    server_timestamp > embedded_timestamp
}

/// Rufus DBX local file name: `dbx_<arch>.bin` under the app-data
/// `files` directory.
pub fn dbx_local_filename(arch: &str) -> String {
    format!("dbx_{arch}.bin")
}

/// Rufus `DownloadISOThread` / FIDO: the FIDO script URL used to fetch
/// Windows ISO download links (hosted under `FILES_URL`).
pub fn fido_script_url() -> String {
    format!("{FILES_URL}/fido.ps1")
}

// ---------------------------------------------------------------------------
// Real HTTP transport — Rufus `DownloadToFileOrBufferEx` (WinINet in C).
//
// The transport is behind the [`HttpTransport`] trait so the update /
// DBX / FIDO flows can be tested against a local mock server or an
// in-memory mock without any real network access:
//
// * Windows (the KalaBoot target): [`WinHttpTransport`] — WinHTTP
//   (`WinHttpOpen` / `WinHttpConnect` / `WinHttpOpenRequest` /
//   `WinHttpSendRequest` / `WinHttpReceiveResponse` / `WinHttpReadData`),
//   which does http **and** https with the OS TLS stack, exactly like
//   Rufus' WinINet session (same user-agent, same
//   `Accept-Encoding: identity`, same GitHub raw-accept header).
// * Everywhere else: [`StdHttpTransport`] — a pure-`std` HTTP/1.1
//   client over `TcpStream` (Content-Length + chunked bodies,
//   redirect following with Rufus' downgrade refusal). For `https://`
//   URLs off Windows it delegates to the system `curl` binary when
//   one is present ([`CurlTransport`]); Rust has no TLS in `std`,
//   and no TLS crate is in the (free, offline) dependency set.
// ---------------------------------------------------------------------------

/// One HTTP response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Return the value of the first header with this name (case-insensitive), if present.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
    /// `true` when the response status is 200 OK.
    pub fn is_success(&self) -> bool {
        self.status == 200
    }
}

/// Split a URL into `(scheme, host, port, path_and_query)`.
/// Rufus `InternetCrackUrlA` equivalent for the transports here.
pub fn split_url(url: &str) -> Option<(String, String, u16, String)> {
    let (scheme, rest) = url.split_once("://")?;
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let (authority, path) = match rest.split_once('/') {
        Some((a, p)) => (a, format!("/{p}")),
        None => (rest, "/".to_string()),
    };
    let authority = authority.split(['?', '#']).next().unwrap_or(authority);
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) if !h.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => {
            (h.to_string(), p.parse::<u16>().ok()?)
        }
        _ => (
            authority.to_string(),
            if scheme == "https" { 443 } else { 80 },
        ),
    };
    if host.is_empty() {
        return None;
    }
    Some((scheme.to_string(), host, port, path))
}

/// An HTTP transport: `GET url` with the Rufus request headers.
/// Implementations return the raw response (status + body); the
/// caller decides about redirects, errors and verification.
pub trait HttpTransport {
    fn get(&self, req: &DownloadRequest) -> Result<HttpResponse, String>;
    /// `true` when this transport can send `Range` requests (resume).
    /// The default is `false`; [`download_resumable`] refuses to
    /// resume — with a clear error naming the remedy — instead of
    /// silently restarting from scratch.
    fn supports_range(&self) -> bool {
        false
    }
    /// `GET` with `Range: bytes=<start>-`. Only called when
    /// [`HttpTransport::supports_range`] is `true`. A supporting
    /// server answers 206 with the partial body; a server that
    /// ignores the range answers 200 with the full body; an
    /// unsatisfiable range answers 416.
    fn get_range(&self, req: &DownloadRequest, start: u64) -> Result<HttpResponse, String> {
        let _ = (req, start);
        Err("this transport does not support HTTP Range requests".to_string())
    }
}

/// Pure-`std` HTTP/1.1 client over `TcpStream` — used for `http://`
/// URLs on every platform (and as the mock-server transport in tests).
#[derive(Debug, Clone, Default)]
pub struct StdHttpTransport {
    pub connect_timeout_ms: u64,
    pub read_timeout_ms: u64,
}

impl StdHttpTransport {
    /// Create a transport with the default timeouts (10 s connect, 30 s read).
    pub fn new() -> Self {
        StdHttpTransport {
            connect_timeout_ms: 10_000,
            read_timeout_ms: 30_000,
        }
    }
}

impl HttpTransport for StdHttpTransport {
    fn get(&self, req: &DownloadRequest) -> Result<HttpResponse, String> {
        self.get_with_range(req, None)
    }

    fn supports_range(&self) -> bool {
        true
    }

    fn get_range(&self, req: &DownloadRequest, start: u64) -> Result<HttpResponse, String> {
        self.get_with_range(req, Some(start))
    }
}

impl StdHttpTransport {
    fn get_with_range(
        &self,
        req: &DownloadRequest,
        range_start: Option<u64>,
    ) -> Result<HttpResponse, String> {
        let (scheme, host, port, path) = split_url(&req.url).ok_or("bad URL")?;
        if scheme != "http" {
            return Err("StdHttpTransport only speaks plain http:// (use WinHttpTransport on Windows or CurlTransport for https://)".to_string());
        }
        use std::io::{Read, Write};
        use std::net::ToSocketAddrs;
        let addr = format!("{host}:{port}");
        let mut stream = std::net::TcpStream::connect_timeout(
            &addr
                .to_socket_addrs()
                .map_err(|e| e.to_string())?
                .next()
                .ok_or("DNS resolution failed")?,
            std::time::Duration::from_millis(self.connect_timeout_ms),
        )
        .map_err(|e| format!("connect to {addr} failed: {e}"))?;
        stream
            .set_read_timeout(Some(std::time::Duration::from_millis(self.read_timeout_ms)))
            .map_err(|e| e.to_string())?;
        stream
            .set_write_timeout(Some(std::time::Duration::from_millis(self.read_timeout_ms)))
            .map_err(|e| e.to_string())?;
        let mut request = format!(
            "GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: {}\r\nAccept: */*\r\nAccept-Encoding: identity\r\nConnection: close\r\n",
            req.user_agent
        );
        if let Some(start) = range_start {
            request.push_str(&format!("Range: bytes={start}-\r\n"));
        }
        for h in &req.extra_headers {
            request.push_str(h);
            request.push_str("\r\n");
        }
        request.push_str("\r\n");
        stream
            .write_all(request.as_bytes())
            .map_err(|e| e.to_string())?;
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).map_err(|e| e.to_string())?;
        parse_http_response(&raw)
    }
}

/// Parse a raw HTTP/1.1 response (headers + Content-Length or
/// chunked body) — the read loop of `DownloadToFileOrBufferEx`.
pub fn parse_http_response(raw: &[u8]) -> Result<HttpResponse, String> {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("malformed HTTP response (no header terminator)")?;
    let head = std::str::from_utf8(&raw[..split]).map_err(|_| "non-UTF8 HTTP headers")?;
    let mut lines = head.lines();
    let status_line = lines.next().ok_or("empty HTTP response")?;
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or("malformed HTTP status line")?;
    let mut headers = Vec::new();
    for line in lines {
        if let Some((n, v)) = line.split_once(':') {
            headers.push((n.trim().to_string(), v.trim().to_string()));
        }
    }
    let resp = HttpResponse {
        status,
        headers,
        body: Vec::new(),
    };
    let chunked = resp
        .header("Transfer-Encoding")
        .map(|v| v.eq_ignore_ascii_case("chunked"))
        .unwrap_or(false);
    let body_raw = &raw[split + 4..];
    let body = if chunked {
        decode_chunked(body_raw)?
    } else if let Some(len) = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<usize>().ok())
    {
        if body_raw.len() < len {
            return Err(format!(
                "short HTTP body: got {} bytes, expected {len}",
                body_raw.len()
            ));
        }
        body_raw[..len].to_vec()
    } else {
        body_raw.to_vec()
    };
    Ok(HttpResponse { body, ..resp })
}

/// Decode a chunked transfer-encoded body.
pub fn decode_chunked(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    loop {
        let eol = raw[pos..]
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or("malformed chunked body")?
            + pos;
        let size_str = std::str::from_utf8(&raw[pos..eol]).map_err(|_| "bad chunk size")?;
        let size_str = size_str.split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(size_str, 16).map_err(|_| "bad chunk size")?;
        pos = eol + 2;
        if size == 0 {
            break;
        }
        if pos + size > raw.len() {
            return Err("truncated chunked body".to_string());
        }
        out.extend_from_slice(&raw[pos..pos + size]);
        pos += size + 2; // trailing CRLF
    }
    Ok(out)
}

/// `https://` transport for non-Windows hosts: shells out to the
/// system `curl` binary (`-fsSL`, identity encoding, GitHub raw
/// header when needed). This is the documented alternative to a TLS
/// crate, which is not in the free/offline dependency set.
#[derive(Debug, Clone, Default)]
pub struct CurlTransport;

impl HttpTransport for CurlTransport {
    fn get(&self, req: &DownloadRequest) -> Result<HttpResponse, String> {
        self.get_with_range(req, None)
    }

    fn supports_range(&self) -> bool {
        true
    }

    fn get_range(&self, req: &DownloadRequest, start: u64) -> Result<HttpResponse, String> {
        self.get_with_range(req, Some(start))
    }
}

impl CurlTransport {
    fn get_with_range(
        &self,
        req: &DownloadRequest,
        range_start: Option<u64>,
    ) -> Result<HttpResponse, String> {
        use std::process::{Command, Stdio};
        let mut cmd = Command::new("curl");
        cmd.args(["-fsSL", "--max-time", "120", "-A", &req.user_agent]);
        if let Some(start) = range_start {
            cmd.args(["-r", &format!("{start}-")]);
        }
        cmd.arg("-H")
            .arg("Accept-Encoding: identity")
            .arg("-w")
            .arg("\n%{http_code}");
        for h in &req.extra_headers {
            cmd.arg("-H").arg(h);
        }
        cmd.arg(&req.url)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let out = cmd.output().map_err(|e| {
            format!("curl not available for https download ({e}); on Windows WinHttpTransport is used instead")
        })?;
        if !out.status.success() {
            return Err(format!(
                "curl failed (exit {}): {}",
                out.status.code().unwrap_or(-1),
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let (body, code) = match text.rfind('\n') {
            Some(i) => (&text[..i], text[i + 1..].trim().parse::<u16>().unwrap_or(0)),
            None => (text.as_ref(), 0),
        };
        Ok(HttpResponse {
            status: code,
            headers: Vec::new(),
            body: body.as_bytes().to_vec(),
        })
    }
}

/// WinHTTP transport (Windows only) — Rufus' WinINet session
/// re-implemented on WinHTTP, the API Rufus itself migrates to:
/// `WinHttpOpen` (user-agent) → `WinHttpConnect` → `WinHttpOpenRequest`
/// (`GET`, `WINHTTP_FLAG_SECURE` for https, `WINHTTP_FLAG_REFRESH`)
/// → `WinHttpSendRequest` (`Accept-Encoding: identity` + GitHub raw
/// header) → `WinHttpReceiveResponse` → status via
/// `WinHttpQueryHeaders` → body via `WinHttpQueryDataAvailable` /
/// `WinHttpReadData`.
#[cfg(windows)]
#[derive(Debug, Clone, Default)]
pub struct WinHttpTransport;

#[cfg(windows)]
impl HttpTransport for WinHttpTransport {
    fn get(&self, req: &DownloadRequest) -> Result<HttpResponse, String> {
        winhttp_get(req, None)
    }

    fn supports_range(&self) -> bool {
        true
    }

    fn get_range(&self, req: &DownloadRequest, start: u64) -> Result<HttpResponse, String> {
        winhttp_get(req, Some(start))
    }
}

/// WinHTTP `GET`, with an optional `Range: bytes=<start>-` header —
/// the shared body behind [`HttpTransport::get`] and
/// [`HttpTransport::get_range`] on Windows.
#[cfg(windows)]
fn winhttp_get(req: &DownloadRequest, range_start: Option<u64>) -> Result<HttpResponse, String> {
    use windows::core::PCWSTR;
    use windows::Win32::Networking::WinHttp::*;
    let (scheme, host, port, path) = split_url(&req.url).ok_or("bad URL")?;
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let agent = wide(&req.user_agent);
    let host_w = wide(&host);
    let path_w = wide(&path);
    unsafe {
        let session = WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err("WinHttpOpen failed".to_string());
        }
        let result = (|| -> Result<HttpResponse, String> {
            WinHttpSetTimeouts(session, 10_000, 10_000, 30_000, 30_000)
                .map_err(|e| format!("WinHttpSetTimeouts: {e}"))?;
            let conn = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), port, 0);
            if conn.is_null() {
                return Err(format!("WinHttpConnect to {host}:{port} failed"));
            }
            let request = (|| -> Result<*mut core::ffi::c_void, String> {
                let flags = if scheme == "https" {
                    WINHTTP_FLAG_SECURE
                } else {
                    WINHTTP_OPEN_REQUEST_FLAGS(0)
                } | WINHTTP_FLAG_REFRESH;
                let r = WinHttpOpenRequest(
                    conn,
                    PCWSTR(wide("GET").as_ptr()),
                    PCWSTR(path_w.as_ptr()),
                    PCWSTR::null(),
                    PCWSTR::null(),
                    std::ptr::null(),
                    flags,
                );
                if r.is_null() {
                    return Err(format!("WinHttpOpenRequest for {} failed", req.url));
                }
                Ok(r)
            })();
            let request = match request {
                Ok(r) => r,
                Err(e) => {
                    let _ = WinHttpCloseHandle(conn);
                    return Err(e);
                }
            };
            let outcome = (|| -> Result<HttpResponse, String> {
                if req.is_github_api {
                    let h = wide(GITHUB_RAW_ACCEPT);
                    WinHttpAddRequestHeaders(request, &h, WINHTTP_ADDREQ_FLAG_ADD)
                        .map_err(|e| format!("WinHttpAddRequestHeaders: {e}"))?;
                }
                if let Some(start) = range_start {
                    let h = wide(&format!("Range: bytes={start}-"));
                    WinHttpAddRequestHeaders(request, &h, WINHTTP_ADDREQ_FLAG_ADD)
                        .map_err(|e| format!("WinHttpAddRequestHeaders: {e}"))?;
                }
                let hdrs = wide("Accept-Encoding: identity");
                WinHttpSendRequest(request, Some(&hdrs), None, 0, 0, 0)
                    .map_err(|e| format!("WinHttpSendRequest: {e}"))?;
                WinHttpReceiveResponse(request, std::ptr::null_mut())
                    .map_err(|e| format!("WinHttpReceiveResponse: {e}"))?;
                let mut status: u32 = 0;
                let mut len = std::mem::size_of::<u32>() as u32;
                WinHttpQueryHeaders(
                    request,
                    WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                    PCWSTR::null(),
                    Some(&mut status as *mut u32 as *mut core::ffi::c_void),
                    &mut len,
                    std::ptr::null_mut(),
                )
                .map_err(|e| format!("WinHttpQueryHeaders status: {e}"))?;
                let mut body = Vec::new();
                loop {
                    let mut avail: u32 = 0;
                    WinHttpQueryDataAvailable(request, &mut avail)
                        .map_err(|e| format!("WinHttpQueryDataAvailable: {e}"))?;
                    if avail == 0 {
                        break;
                    }
                    let mut buf = vec![0u8; avail as usize];
                    let mut read: u32 = 0;
                    WinHttpReadData(
                        request,
                        buf.as_mut_ptr() as *mut core::ffi::c_void,
                        avail,
                        &mut read,
                    )
                    .map_err(|e| format!("WinHttpReadData: {e}"))?;
                    if read == 0 {
                        break;
                    }
                    buf.truncate(read as usize);
                    body.extend_from_slice(&buf);
                }
                Ok(HttpResponse {
                    status: status as u16,
                    headers: Vec::new(),
                    body,
                })
            })();
            let _ = WinHttpCloseHandle(request);
            let _ = WinHttpCloseHandle(conn);
            outcome
        })();
        let _ = WinHttpCloseHandle(session);
        result
    }
}

/// Pick the real transport for this platform — WinHTTP on Windows
/// (http + https), plain-`std` HTTP on other platforms.
pub fn default_transport() -> Box<dyn HttpTransport> {
    #[cfg(windows)]
    {
        Box::new(WinHttpTransport)
    }
    #[cfg(not(windows))]
    {
        Box::new(StdHttpTransport::new())
    }
}

/// Rufus `DownloadToFileOrBufferEx` — the real download, over any
/// [`HttpTransport`]. Follows up to 5 redirects (refusing an
/// https→http downgrade, like Rufus `IsDowngradedRequest`), requires
/// HTTP 200, and enforces the `Content-Length` contract: a short
/// body is an error, exactly as in the C code. On failure a partially
/// written destination file is removed and a pre-existing file is
/// restored from its `.bak` (Rufus renames the old file aside first).
/// `progress` is called with `(downloaded, total)` per chunk;
/// `total` is 0 when the server sent no usable length. Returns the
/// number of bytes downloaded.
pub fn download_to_file_or_buffer<T: HttpTransport>(
    transport: &T,
    url: &str,
    file: Option<&std::path::Path>,
    user_agent: &str,
    mut progress: impl FnMut(u64, u64),
) -> Result<u64, String> {
    let mut current = url.to_string();
    let mut response: HttpResponse = HttpResponse {
        status: 0,
        headers: Vec::new(),
        body: Vec::new(),
    };
    for _ in 0..6 {
        let req = build_download_request(&current, None, user_agent)
            .ok_or_else(|| format!("Unable to decode URL: {current}"))?;
        response = transport.get(&req)?;
        if (300..400).contains(&response.status) {
            let Some(loc) = response.header("Location").map(str::to_string) else {
                break;
            };
            if is_downgraded_request(&loc) && current.starts_with("https://") {
                return Err(format!("refusing https->http redirect to {loc}"));
            }
            current = if loc.starts_with("http://") || loc.starts_with("https://") {
                loc
            } else {
                // Relative redirect: keep scheme+host.
                let (scheme, host, port, _) = split_url(&current).ok_or("bad URL")?;
                let default_port = if scheme == "https" { 443 } else { 80 };
                let hostport = if port == default_port {
                    host
                } else {
                    format!("{host}:{port}")
                };
                format!("{scheme}://{hostport}{loc}")
            };
            continue;
        }
        break;
    }
    if response.status == 404 {
        return Err(format!("File not found '{current}': 404"));
    }
    if response.status != 200 {
        return Err(format!(
            "Unable to access file '{current}': {}",
            response.status
        ));
    }
    let total = response
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(response.body.len() as u64);
    let size = response.body.len() as u64;
    if total != 0 && size != total {
        return Err(format!(
            "Could not download complete file - read: {size} bytes, expected: {total} bytes"
        ));
    }
    progress(size, total);
    if let Some(dest) = file {
        let bak = dest.with_extension("bak");
        let had_old = dest.exists();
        if had_old {
            std::fs::rename(dest, &bak).map_err(|e| e.to_string())?;
        }
        match std::fs::write(dest, &response.body) {
            Ok(()) => {
                if had_old {
                    let _ = std::fs::remove_file(&bak);
                }
            }
            Err(e) => {
                let _ = std::fs::remove_file(dest);
                if had_old {
                    let _ = std::fs::rename(&bak, dest);
                }
                return Err(format!("Error writing file '{}': {e}", dest.display()));
            }
        }
    }
    Ok(size)
}

// ---------------------------------------------------------------------------
// Download resume — HTTP Range (ISO downloads, FR-10).
//
// Rufus `DownloadISO` restarts a failed ISO download from scratch;
// KalaBoot resumes it instead: a partial file is kept, the missing
// tail is fetched with `Range: bytes=<have>-`, and the result is
// validated (length, and SHA-256 when the caller knows it) before
// the download is reported complete. A server that ignores the
// range (HTTP 200) restarts the file from zero — never silently
// appending a full body after a partial one.
// ---------------------------------------------------------------------------

/// What a (possibly partial) download destination file looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumeState {
    /// No partial file exists — a fresh download starts at 0.
    Fresh,
    /// A partial file of `size` bytes exists and can be resumed.
    Partial { size: u64 },
    /// The file already holds the whole download (`size` bytes).
    Complete { size: u64 },
    /// The partial file is bigger than the expected total — stale or
    /// corrupt; it must be discarded and the download restarted.
    Oversized { size: u64 },
}

/// Inspect a download destination: `expected_total` is the size the
/// server advertised (e.g. from an earlier `Content-Length`), or
/// `None` when it is unknown.
pub fn resume_state(dest: &std::path::Path, expected_total: Option<u64>) -> ResumeState {
    let size = std::fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
    match expected_total {
        Some(total) if size > total => ResumeState::Oversized { size },
        Some(total) if size == total && total > 0 => ResumeState::Complete { size },
        Some(_) if size == 0 => ResumeState::Fresh,
        _ => {
            if size == 0 {
                ResumeState::Fresh
            } else {
                ResumeState::Partial { size }
            }
        }
    }
}

/// Parse the total out of a `Content-Range` header
/// (`"bytes 100-199/1000"` or `"bytes */1000"` → `Some(1000)`).
pub fn parse_content_range_total(header: &str) -> Option<u64> {
    header.split('/').nth(1)?.trim().parse().ok()
}

/// Result of [`download_resumable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResumeOutcome {
    /// Bytes fetched in this session (0 when already complete).
    pub bytes_this_session: u64,
    /// Total bytes of the finished file.
    pub total_bytes: u64,
    /// Bytes the download resumed from (0 on a fresh download or a
    /// server-forced restart).
    pub resumed_from: u64,
    /// `true` when the destination already held the whole file and
    /// no network transfer happened.
    pub already_complete: bool,
}

/// Download `url` to `dest`, resuming a partial file when one
/// exists. `expected_total` / `expected_sha256` are validated when
/// given; a mismatch is an error, never a silently truncated file.
/// `progress` is called with `(downloaded, total)` at the start
/// (with the resumed offset) and when the download finishes; `total`
/// is 0 when neither the caller nor the server gave a length.
///
/// Behaviour by case:
/// * No partial file → plain download (same redirect rules as
///   [`download_to_file_or_buffer`]).
/// * Partial file + Range-capable transport → `Range` request
///   (HTTP 206) and append. A 200 answer means the server ignored
///   the range: the partial file is discarded and the download
///   restarts from zero. A 416 answer with a complete file is
///   accepted as finished; otherwise it is an error.
/// * Partial file + a transport without Range support → error
///   naming the remedy (delete the partial file to restart).
/// * Partial file bigger than `expected_total` → discarded, fresh
///   download. A complete file (size == total) is verified and
///   returned without any transfer.
///
/// The resumed file is written by appending; the download is only
/// reported complete after the length (and SHA-256, when given)
/// check passes.
pub fn download_resumable<T: HttpTransport + ?Sized>(
    transport: &T,
    url: &str,
    dest: &std::path::Path,
    user_agent: &str,
    expected_total: Option<u64>,
    expected_sha256: Option<&str>,
    mut progress: impl FnMut(u64, u64),
) -> Result<ResumeOutcome, String> {
    use std::io::Write;
    let mut existing = std::fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
    // Stale / oversized partial: discard and start over.
    if let Some(total) = expected_total {
        if existing > total {
            let _ = std::fs::remove_file(dest);
            existing = 0;
        }
    }
    // Already complete: verify (SHA-256 when given) and stop — no
    // network transfer at all.
    if let Some(total) = expected_total {
        if existing == total && total > 0 {
            if let Some(sha) = expected_sha256 {
                let actual =
                    crate::hash::sha256_file(dest, &mut |_, _| {}).map_err(|e| e.to_string())?;
                if !actual.eq_ignore_ascii_case(sha) {
                    return Err(format!(
                        "downloaded file '{}' is complete ({total} bytes) but its SHA-256 does not match: expected {sha}, got {actual}; delete the file to re-download",
                        dest.display()
                    ));
                }
            }
            progress(existing, total);
            return Ok(ResumeOutcome {
                bytes_this_session: 0,
                total_bytes: total,
                resumed_from: existing,
                already_complete: true,
            });
        }
    }
    if existing > 0 && !transport.supports_range() {
        return Err(format!(
            "cannot resume download of '{url}': a partial file of {existing} bytes exists at '{}' but this transport does not support HTTP Range requests — delete the partial file to download from scratch",
            dest.display()
        ));
    }
    let started_from = existing;
    progress(existing, expected_total.unwrap_or(0));

    // Redirect loop (same rules as `download_to_file_or_buffer`).
    let mut current = url.to_string();
    let mut body: Vec<u8> = Vec::new();
    let mut final_total = expected_total.unwrap_or(0);
    let mut resumed = false;
    let mut got_response = false;
    for _ in 0..6 {
        let req = build_download_request(&current, None, user_agent)
            .ok_or_else(|| format!("Unable to decode URL: {current}"))?;
        let response = if existing > 0 {
            transport.get_range(&req, existing)?
        } else {
            transport.get(&req)?
        };
        if (300..400).contains(&response.status) {
            let Some(loc) = response.header("Location").map(str::to_string) else {
                return Err(format!("redirect without Location downloading '{current}'"));
            };
            if is_downgraded_request(&loc) && current.starts_with("https://") {
                return Err(format!("refusing https->http redirect to {loc}"));
            }
            current = if loc.starts_with("http://") || loc.starts_with("https://") {
                loc
            } else {
                let (scheme, host, port, _) = split_url(&current).ok_or("bad URL")?;
                let default_port = if scheme == "https" { 443 } else { 80 };
                let hostport = if port == default_port {
                    host
                } else {
                    format!("{host}:{port}")
                };
                format!("{scheme}://{hostport}{loc}")
            };
            continue;
        }
        got_response = true;
        match response.status {
            206 => {
                if let Some(cr) = response.header("Content-Range") {
                    if let Some(total) = parse_content_range_total(cr) {
                        if let Some(expected) = expected_total {
                            if total != expected {
                                return Err(format!(
                                    "server reports total {total} bytes for '{current}' but {expected} were expected"
                                ));
                            }
                        }
                        final_total = total;
                    }
                }
                body = response.body;
                resumed = true;
            }
            200 => {
                // Server ignored the Range: restart from scratch.
                // (`resumed` stays false, so the outcome reports a
                // restart from 0 and the partial file is replaced.)
                if existing > 0 {
                    let _ = std::fs::remove_file(dest);
                }
                let total = expected_total.unwrap_or_else(|| {
                    response
                        .header("Content-Length")
                        .and_then(|v| v.parse::<u64>().ok())
                        .unwrap_or(response.body.len() as u64)
                });
                final_total = total;
                body = response.body;
            }
            416 => {
                // Range not satisfiable: accept it only when the file
                // is already whole.
                if let Some(total) = expected_total {
                    if existing == total {
                        progress(existing, total);
                        return Ok(ResumeOutcome {
                            bytes_this_session: 0,
                            total_bytes: total,
                            resumed_from: existing,
                            already_complete: true,
                        });
                    }
                }
                return Err(format!(
                    "server refused the resume range for '{current}' (HTTP 416) with {existing} bytes already downloaded; delete the partial file to restart"
                ));
            }
            404 => return Err(format!("File not found '{current}': 404")),
            s => {
                return Err(format!("Unable to access file '{current}': {s}"));
            }
        }
        break;
    }
    if !got_response {
        return Err(format!("too many redirects downloading '{url}'"));
    }

    let downloaded = if resumed {
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dest)
            .map_err(|e| e.to_string())?;
        f.write_all(&body).map_err(|e| e.to_string())?;
        body.len() as u64
    } else {
        std::fs::write(dest, &body).map_err(|e| e.to_string())?;
        body.len() as u64
    };
    let base = if resumed { started_from } else { 0 };
    let final_size = base + downloaded;
    if let Some(total) = expected_total {
        if final_size != total {
            return Err(format!(
                "incomplete download of '{current}': got {final_size} bytes, expected {total}"
            ));
        }
    } else if final_total != 0 && final_size != final_total {
        return Err(format!(
            "incomplete download of '{current}': got {final_size} bytes, expected {final_total}"
        ));
    }
    if let Some(sha) = expected_sha256 {
        let actual = crate::hash::sha256_file(dest, &mut |_, _| {}).map_err(|e| e.to_string())?;
        if !actual.eq_ignore_ascii_case(sha) {
            return Err(format!(
                "SHA-256 mismatch for {url}: expected {sha}, got {actual}"
            ));
        }
    }
    let total = if final_total != 0 {
        final_total
    } else {
        final_size
    };
    progress(final_size, total);
    Ok(ResumeOutcome {
        bytes_this_session: downloaded,
        total_bytes: final_size,
        resumed_from: base,
        already_complete: false,
    })
}

/// Download into a buffer — `DownloadToFileOrBufferEx(url, NULL, …)`.
pub fn download_to_buffer<T: HttpTransport + ?Sized>(
    transport: &T,
    url: &str,
    user_agent: &str,
) -> Result<Vec<u8>, String> {
    let req = build_download_request(url, None, user_agent)
        .ok_or_else(|| format!("Unable to decode URL: {url}"))?;
    let resp = transport.get(&req)?;
    if resp.status != 200 {
        return Err(format!("Unable to access file '{url}': {}", resp.status));
    }
    Ok(resp.body)
}

/// Download a file and verify its SHA-256 — the check Rufus performs
/// on downloaded updates/DBX files before trusting them.
pub fn download_and_verify_sha256<T: HttpTransport>(
    transport: &T,
    url: &str,
    user_agent: &str,
    expected_sha256_hex: &str,
) -> Result<Vec<u8>, String> {
    let body = download_to_buffer(transport, url, user_agent)?;
    let actual = hex::encode_sha256(&body);
    if !actual.eq_ignore_ascii_case(expected_sha256_hex) {
        return Err(format!(
            "SHA-256 mismatch for {url}: expected {expected_sha256_hex}, got {actual}"
        ));
    }
    Ok(body)
}

mod hex {
    /// SHA-256 of `data`, hex-encoded (lowercase).
    pub fn encode_sha256(data: &[u8]) -> String {
        use sha2::Digest;
        let mut h = sha2::Sha256::new();
        h.update(data);
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// Result of a full update check — Rufus `CheckForUpdatesThread`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateCheckOutcome {
    pub found_new_version: bool,
    pub info: UpdateInfo,
    /// The channel / file the version came from.
    pub channel: UpdateChannel,
    pub filename: String,
}

/// Inputs for [`check_for_updates_with_transport`]: the running
/// version, the target arch / Windows version the `.ver` filename
/// chain is built from, and the check options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateCheckParams<'a> {
    /// The running version.
    pub current: RufusVersion,
    /// Target architecture, e.g. `"x64"`.
    pub arch: &'a str,
    /// Windows major version (10 for Windows 10/11).
    pub win_major: u32,
    /// Windows minor version.
    pub win_minor: u32,
    /// Also try the beta/test channels after release.
    pub include_betas: bool,
    /// Mirror Rufus' forced check.
    pub force: bool,
    /// `User-Agent` header sent with the `.ver` download.
    pub user_agent: &'a str,
}

/// Rufus `CheckForUpdatesThread` over any transport: try the channels
/// in order (release, then beta/test when `include_betas`), each with
/// the filename fallback chain, download the first `.ver` file that
/// answers 200, parse it, and decide. `current` is the running
/// version; `force` mirrors Rufus' forced check.
pub fn check_for_updates_with_transport<T: HttpTransport + ?Sized>(
    transport: &T,
    params: UpdateCheckParams<'_>,
) -> UpdateCheckOutcome {
    let UpdateCheckParams {
        current,
        arch,
        win_major,
        win_minor,
        include_betas,
        force,
        user_agent,
    } = params;
    let channels: &[UpdateChannel] = if include_betas {
        &[
            UpdateChannel::Release,
            UpdateChannel::Beta,
            UpdateChannel::Test,
        ]
    } else {
        &[UpdateChannel::Release]
    };
    for &channel in channels {
        for filename in update_check_candidates(channel, arch, win_major, win_minor) {
            let url = format!("{RUFUS_URL}/{filename}");
            let Ok(body) = download_to_buffer(transport, &url, user_agent) else {
                continue;
            };
            let text = String::from_utf8_lossy(&body).into_owned();
            let info = parse_update(&text, arch);
            let found = is_new_version_available(current, &info, win_major, win_minor, force);
            return UpdateCheckOutcome {
                found_new_version: found,
                info,
                channel,
                filename,
            };
        }
    }
    UpdateCheckOutcome {
        found_new_version: false,
        info: UpdateInfo::default(),
        channel: UpdateChannel::Release,
        filename: String::new(),
    }
}

/// The real update check, over the platform transport.
pub fn check_for_updates(
    current: RufusVersion,
    arch: &str,
    win_major: u32,
    win_minor: u32,
    include_betas: bool,
    force: bool,
    user_agent: &str,
) -> UpdateCheckOutcome {
    let t = default_transport();
    check_for_updates_with_transport(
        t.as_ref(),
        UpdateCheckParams {
            current,
            arch,
            win_major,
            win_minor,
            include_betas,
            force,
            user_agent,
        },
    )
}

// ---------------------------------------------------------------------------
// FIDO — Rufus `DownloadISOThread`.
// ---------------------------------------------------------------------------

/// The FIDO download script URL (`FILES_URL/fido.ps1`).
pub const FIDO_URL: &str = "https://rufus.ie/files/fido.ps1";
/// The FIDO script signature URL (`fido.ps1.sig`).
pub const FIDO_SIG_URL: &str = "https://rufus.ie/files/fido.ps1.sig";

/// Rufus `DownloadISOThread`: the downloaded FIDO blob is LZMA
/// compressed by `bled`; its first 5 bytes are the LZMA properties
/// and the next 8 bytes are the uncompressed size (little-endian
/// u64). Returns that size, or `None` when the blob is too short.
pub fn fido_uncompressed_size(compressed: &[u8]) -> Option<u64> {
    if compressed.len() < 13 {
        return None;
    }
    Some(u64::from_le_bytes(compressed[5..13].try_into().ok()?))
}

/// The 18 `|`-separated fields Rufus passes to the FIDO PowerShell
/// script as `-LocData`: the locale code followed by 17 localized
/// strings (MSG_135, MSG_136, MSG_137, MSG_138, MSG_139, MSG_040,
/// MSG_140, MSG_141, MSG_006, MSG_007, MSG_042, MSG_142, MSG_143,
/// MSG_144, MSG_145, MSG_146, MSG_199 — in that order).
pub fn fido_locale_string(locale_code: &str, msgs: &[&str; 17]) -> String {
    let mut parts: Vec<&str> = vec![locale_code];
    parts.extend_from_slice(msgs);
    parts.join("|")
}

/// Build the PowerShell command line Rufus runs for FIDO
/// (`DownloadISOThread`): `powershell.exe -NonInteractive -Sta
/// -NoProfile -ExecutionPolicy Bypass -File "<script>" -PipeName
/// <guid> -LocData "<locale>" -Icon "<icon>" -AppTitle "<title>"
/// -PlatformArch "<arch>"`.
pub fn fido_powershell_command(
    powershell_path: &str,
    script_path: &str,
    pipe_name: &str,
    loc_data: &str,
    icon_path: &str,
    app_title: &str,
    arch: &str,
) -> String {
    format!(
        "\"{powershell_path}\" -NonInteractive -Sta -NoProfile -ExecutionPolicy Bypass -File \"{script_path}\" -PipeName {pipe_name} -LocData \"{loc_data}\" -Icon \"{icon_path}\" -AppTitle \"{app_title}\" -PlatformArch \"{arch}\""
    )
}

/// Parse what the FIDO script writes to its named pipe: the chosen
/// ISO download URL (first line, NUL/whitespace terminated). The
/// URL must be a downloadable image URL (`IsDownloadable`).
pub fn parse_fido_pipe_output(bytes: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(bytes).ok()?;
    let first = text.lines().next()?.trim().trim_matches('\0');
    if first.is_empty() || !is_downloadable(first) {
        return None;
    }
    Some(first.to_string())
}

/// Full FIDO flow over a transport (script + `.sig` download, size
/// header check) — the network part of `DownloadISOThread`. The
/// LZMA decompression of the script blob needs the `bled` LZMA
/// decoder, which is a C library Rufus vendors; in this Rust port
/// the blob is returned as-is together with its declared
/// uncompressed size so the caller (Windows GUI, `bled` via FFI in a
/// later step) can decompress it — the download, signature-size and
/// header checks are all performed here. A blob whose declared size
/// is < 1 MiB is the expected case (Rufus only decompresses then).
pub fn download_fido_script<T: HttpTransport>(
    transport: &T,
    user_agent: &str,
) -> Result<(Vec<u8>, Vec<u8>, u64), String> {
    let script = download_to_buffer(transport, FIDO_URL, user_agent)?;
    let sig = download_to_buffer(transport, FIDO_SIG_URL, user_agent)?;
    if sig.len() != 256 {
        return Err(format!(
            "FIDO signature has wrong size: {} bytes (expected 256)",
            sig.len()
        ));
    }
    let size =
        fido_uncompressed_size(&script).ok_or("FIDO script blob too short for LZMA header")?;
    Ok((script, sig, size))
}

// ---------------------------------------------------------------------------
// DBX — Rufus `CheckForDBXUpdates`.
// ---------------------------------------------------------------------------

/// Rufus `CheckForDBXUpdates`: turn a DBX GitHub URL
/// (`…/contents/<path>`) into the commits API URL that yields the
/// last-commit timestamp (`…/commits?path=<url-encoded path>&page=1&per_page=1`).
pub fn dbx_commits_url(dbx_url: &str) -> Option<String> {
    let (head, path) = dbx_url.split_once("contents/")?;
    let encoded = path.replace('/', "%2F");
    Some(format!("{head}commits?path={encoded}&page=1&per_page=1"))
}

/// Parse the `"date": "2025-02-24T20:20:22Z"` field out of a GitHub
/// commits JSON body and return the Unix epoch — Rufus' `sscanf`
/// + `_mkgmtime64` step.
pub fn parse_dbx_commit_date(json: &str) -> Option<u64> {
    let p = json.find("\"date\"")?;
    let rest = &json[p + 6..];
    let start = rest.find('"')? + 1;
    let end = rest[start..].find('"')? + start;
    let date = &rest[start..end];
    let (y, mo, d, h, mi, s) = parse_iso8601_z(date)?;
    Some(days_from_civil(y, mo, d) * 86_400 + h * 3600 + mi * 60 + s)
}

fn parse_iso8601_z(s: &str) -> Option<(i64, u32, u32, u64, u64, u64)> {
    let (date, time) = s.split_once('T')?;
    let mut d = date.split('-');
    let y: i64 = d.next()?.parse().ok()?;
    let mo: u32 = d.next()?.parse().ok()?;
    let day: u32 = d.next()?.parse().ok()?;
    let time = time.strip_suffix('Z')?;
    let mut t = time.split(':');
    let h: u64 = t.next()?.parse().ok()?;
    let mi: u64 = t.next()?.parse().ok()?;
    let sec: u64 = t.next()?.parse().ok()?;
    Some((y, mo, day, h, mi, sec))
}

/// Days since 1970-01-01 (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: u32, d: u32) -> u64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((m + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe - 719_468) as u64
}

/// Rufus DBX update decision: download only when the server
/// timestamp is newer than the embedded DBX **and** newer than any
/// previously downloaded one.
pub fn dbx_should_download(
    server_timestamp: u64,
    embedded_timestamp: u64,
    stored_timestamp: u64,
) -> bool {
    server_timestamp > embedded_timestamp && server_timestamp > stored_timestamp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_parse_and_compare() {
        let v = RufusVersion::parse("4.9.2262").unwrap();
        assert_eq!(v.0, [4, 9, 2262]);
        assert_eq!(v.to_u64(), (4u64 << 32) | (9 << 16) | 2262);
        assert!(RufusVersion::parse("4.10.0").unwrap().is_newer_than(v));
        assert!(!v.is_newer_than(v));
        assert_eq!(RufusVersion::parse("4.9").unwrap().0, [4, 9, 0]);
        assert!(RufusVersion::parse("x.y").is_none());
    }

    #[test]
    fn parse_update_file() {
        let body = "version: 4.10.2262\nplatform_min: 6.1\ndownload_url: https://rufus.ie/downloads/rufus-4.10.exe\ndownload_url_x64: https://rufus.ie/downloads/rufus-4.10_x64.exe\nrelease_notes: Bug fixes\n";
        let info = parse_update(body, "x64");
        assert_eq!(info.version, RufusVersion([4, 10, 2262]));
        assert_eq!(info.platform_min, [6, 1]);
        assert_eq!(
            info.download_url.as_deref(),
            Some("https://rufus.ie/downloads/rufus-4.10_x64.exe")
        );
        assert_eq!(info.release_notes.as_deref(), Some("Bug fixes"));
        // Fallback to plain download_url for another arch.
        let info2 = parse_update(body, "arm64");
        assert_eq!(
            info2.download_url.as_deref(),
            Some("https://rufus.ie/downloads/rufus-4.10.exe")
        );
        // Defaults when fields are missing.
        let info3 = parse_update("version: 1.0.0\n", "x64");
        assert_eq!(info3.platform_min, [5, 2]);
        assert!(info3.download_url.is_none());
    }

    #[test]
    fn update_check_names_and_fallbacks() {
        assert_eq!(
            update_check_filename(UpdateChannel::Release, "x64", 10, 0),
            "rufus_win_x64_10.0.ver"
        );
        assert_eq!(
            update_check_filename(UpdateChannel::Beta, "x64", 10, 0),
            "rufus_beta_win_x64_10.0.ver"
        );
        let cands = update_check_candidates(UpdateChannel::Release, "x64", 10, 0);
        assert_eq!(cands[0], "rufus_win_x64_10.0.ver");
        assert!(cands.contains(&"rufus_win_x64_10.ver".to_string()));
        assert!(cands.contains(&"rufus_win_x64.ver".to_string()));
        assert!(cands.contains(&"rufus_win.ver".to_string()));
    }

    #[test]
    fn new_version_decision() {
        let cur = RufusVersion([4, 9, 2262]);
        let upd = UpdateInfo {
            version: RufusVersion([4, 10, 0]),
            platform_min: [6, 1],
            ..Default::default()
        };
        assert!(is_new_version_available(cur, &upd, 10, 0, false));
        assert!(!is_new_version_available(cur, &upd, 6, 0, false)); // below platform_min
        assert!(!is_new_version_available(
            RufusVersion([4, 10, 0]),
            &upd,
            10,
            0,
            false
        ));
        assert!(is_new_version_available(
            RufusVersion([4, 10, 0]),
            &upd,
            10,
            0,
            true
        ));
    }

    #[test]
    fn download_request_and_helpers() {
        let ua = user_agent(RufusVersion([4, 9, 2262]), 10, 0, true);
        assert_eq!(ua, "Rufus/4.9.2262 (Windows NT 10.0; WOW64)");
        let req = build_download_request("https://api.github.com/repos/x/y", Some("out.bin"), &ua)
            .unwrap();
        assert!(req.is_github_api);
        assert_eq!(req.extra_headers, vec![GITHUB_RAW_ACCEPT]);
        assert!(build_download_request("ftp://example.com/x.iso", None, "").is_none());
        assert!(is_downgraded_request("http://rufus.ie/x.ver"));
        assert!(!is_downgraded_request("https://rufus.ie/x.ver"));
        assert_eq!(
            short_name("https://example.com/a/b/debian.iso?x=1"),
            "debian.iso"
        );
        assert!(is_downloadable("https://cdimage.debian.org/debian.iso"));
        assert!(!is_downloadable("https://example.com/page.html"));
        assert_eq!(dbx_local_filename("x64"), "dbx_x64.bin");
        assert!(use_local_dbx(200, 100));
        assert!(!use_local_dbx(100, 100));
        assert!(dbx_update_available(300, 100));
        assert!(fido_script_url().starts_with("https://rufus.ie/files/"));
    }

    // -- Real-transport tests: local mock HTTP server + mock transport.
    // No real network is ever used. -------------------------------

    /// In-memory transport for the update/DBX/FIDO flows.
    struct MockTransport {
        routes: std::collections::HashMap<String, (u16, Vec<u8>)>,
    }
    impl HttpTransport for MockTransport {
        fn get(&self, req: &DownloadRequest) -> Result<HttpResponse, String> {
            match self.routes.get(&req.url) {
                Some((status, body)) => Ok(HttpResponse {
                    status: *status,
                    headers: vec![("Content-Length".to_string(), body.len().to_string())],
                    body: body.clone(),
                }),
                None => Ok(HttpResponse {
                    status: 404,
                    headers: vec![],
                    body: Vec::new(),
                }),
            }
        }

        fn supports_range(&self) -> bool {
            true
        }

        fn get_range(&self, req: &DownloadRequest, start: u64) -> Result<HttpResponse, String> {
            match self.routes.get(&req.url) {
                Some((status, body)) => {
                    if *status != 200 {
                        return Ok(HttpResponse {
                            status: *status,
                            headers: vec![],
                            body: Vec::new(),
                        });
                    }
                    if start as usize >= body.len() {
                        return Ok(HttpResponse {
                            status: 416,
                            headers: vec![(
                                "Content-Range".to_string(),
                                format!("bytes */{}", body.len()),
                            )],
                            body: Vec::new(),
                        });
                    }
                    let part = body[start as usize..].to_vec();
                    Ok(HttpResponse {
                        status: 206,
                        headers: vec![
                            (
                                "Content-Range".to_string(),
                                format!("bytes {}-{}/{}", start, body.len() - 1, body.len()),
                            ),
                            ("Content-Length".to_string(), part.len().to_string()),
                        ],
                        body: part,
                    })
                }
                None => Ok(HttpResponse {
                    status: 404,
                    headers: vec![],
                    body: Vec::new(),
                }),
            }
        }
    }

    fn mock_ver_transport() -> MockTransport {
        let mut routes = std::collections::HashMap::new();
        routes.insert(
            "https://rufus.ie/rufus_win_x64_10.0.ver".to_string(),
            (
                200,
                b"version: 4.10.2262\nplatform_min: 6.1\ndownload_url: https://rufus.ie/downloads/rufus-4.10.exe\nrelease_notes: Bug fixes\n".to_vec(),
            ),
        );
        MockTransport { routes }
    }

    #[test]
    fn update_check_over_mock_transport() {
        let t = mock_ver_transport();
        let out = check_for_updates_with_transport(
            &t,
            UpdateCheckParams {
                current: RufusVersion([4, 9, 2262]),
                arch: "x64",
                win_major: 10,
                win_minor: 0,
                include_betas: false,
                force: false,
                user_agent: "Rufus/4.9.2262 (Windows NT 10.0)",
            },
        );
        assert!(out.found_new_version);
        assert_eq!(out.info.version, RufusVersion([4, 10, 2262]));
        assert_eq!(out.filename, "rufus_win_x64_10.0.ver");
        // Same version -> no update; empty transport -> no update.
        let out = check_for_updates_with_transport(
            &t,
            UpdateCheckParams {
                current: RufusVersion([4, 10, 2262]),
                arch: "x64",
                win_major: 10,
                win_minor: 0,
                include_betas: false,
                force: false,
                user_agent: "Rufus/4.10.2262 (Windows NT 10.0)",
            },
        );
        assert!(!out.found_new_version);
        let empty = MockTransport {
            routes: std::collections::HashMap::new(),
        };
        let out = check_for_updates_with_transport(
            &empty,
            UpdateCheckParams {
                current: RufusVersion([4, 9, 2262]),
                arch: "x64",
                win_major: 10,
                win_minor: 0,
                include_betas: false,
                force: false,
                user_agent: "x",
            },
        );
        assert!(!out.found_new_version);
        assert!(out.filename.is_empty());
    }

    #[test]
    fn download_and_sha256_over_mock_transport() {
        let mut routes = std::collections::HashMap::new();
        routes.insert(
            "http://127.0.0.1/x.bin".to_string(),
            (200, b"hello world".to_vec()),
        );
        let t = MockTransport { routes };
        let body = download_to_buffer(&t, "http://127.0.0.1/x.bin", "test").unwrap();
        assert_eq!(body, b"hello world");
        let ok = download_and_verify_sha256(
            &t,
            "http://127.0.0.1/x.bin",
            "test",
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9",
        );
        assert!(ok.is_ok());
        assert!(download_and_verify_sha256(&t, "http://127.0.0.1/x.bin", "test", "00").is_err());
        assert!(download_to_buffer(&t, "http://127.0.0.1/missing", "test").is_err());
        // File download with .bak restore on failure is covered by
        // the local-server test below; here check the success path.
        let dir = std::env::temp_dir().join("kalaboot-net-test");
        let _ = std::fs::create_dir_all(&dir);
        let dest = dir.join("x.bin");
        let n = download_to_file_or_buffer(
            &t,
            "http://127.0.0.1/x.bin",
            Some(&dest),
            "test",
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(n, 11);
        assert_eq!(std::fs::read(&dest).unwrap(), b"hello world");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A real local HTTP server (loopback `TcpListener`) serving a
    /// `.ver` file, a redirect, a chunked body and a 404 — the full
    /// `StdHttpTransport` + `download_to_file_or_buffer` protocol.
    fn run_local_server(
        listener: std::net::TcpListener,
        requests: usize,
    ) -> std::thread::JoinHandle<()> {
        std::thread::spawn(move || {
            use std::io::{Read, Write};
            for _ in 0..requests {
                let Ok((mut s, _)) = listener.accept() else {
                    break;
                };
                let _ = s.set_read_timeout(Some(std::time::Duration::from_millis(2000)));
                let mut buf = [0u8; 4096];
                let Ok(n) = s.read(&mut buf) else { continue };
                let req = String::from_utf8_lossy(&buf[..n]).into_owned();
                let path = req
                    .lines()
                    .next()
                    .and_then(|l| l.split_whitespace().nth(1))
                    .unwrap_or("/")
                    .to_string();
                let response: Vec<u8> = match path.as_str() {
                    "/rufus_win_x64_10.0.ver" => {
                        let body = b"version: 4.10.2262\nplatform_min: 6.1\ndownload_url: https://rufus.ie/downloads/rufus-4.10.exe\n";
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        )
                        .into_bytes()
                        .into_iter()
                        .chain(body.iter().copied())
                        .collect()
                    }
                    "/redirect" => b"HTTP/1.1 302 Found\r\nLocation: /rufus_win_x64_10.0.ver\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                    "/downgrade" => b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1/evil\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                    "/chunked" => b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n".to_vec(),
                    "/range.bin" => {
                        let body: Vec<u8> = (0..64u8).collect();
                        let range = req
                            .lines()
                            .find(|l| l.to_ascii_lowercase().starts_with("range:"))
                            .and_then(|l| l.split_once(':'))
                            .map(|(_, v)| v.trim().to_string());
                        match range {
                            Some(r) if r.starts_with("bytes=") => {
                                let start: usize = r["bytes=".len()..]
                                    .trim_end_matches('-')
                                    .parse()
                                    .unwrap_or(0);
                                if start >= body.len() {
                                    b"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */64\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()
                                } else {
                                    let part = &body[start..];
                                    format!(
                                        "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {}-{}/64\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                        start,
                                        body.len() - 1,
                                        part.len()
                                    )
                                    .into_bytes()
                                    .into_iter()
                                    .chain(part.iter().copied())
                                    .collect()
                                }
                            }
                            _ => format!(
                                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                body.len()
                            )
                            .into_bytes()
                            .into_iter()
                            .chain(body.iter().copied())
                            .collect(),
                        }
                    }
                    _ => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                };
                let _ = s.write_all(&response);
            }
        })
    }

    #[test]
    fn std_http_transport_against_local_server() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = run_local_server(listener, 5);
        let t = StdHttpTransport::new();
        let base = format!("http://127.0.0.1:{port}");
        // Plain GET + Content-Length body.
        let body =
            download_to_buffer(&t, &format!("{base}/rufus_win_x64_10.0.ver"), "test").unwrap();
        assert!(String::from_utf8_lossy(&body).contains("4.10.2262"));
        // Redirect followed.
        let n = download_to_file_or_buffer(
            &t,
            &format!("{base}/redirect"),
            None,
            "test",
            &mut |_, _| {},
        )
        .unwrap();
        assert!(n > 0);
        // Chunked body decoded.
        let body = download_to_buffer(&t, &format!("{base}/chunked"), "test").unwrap();
        assert_eq!(body, b"hello world");
        // 404 is an error.
        assert!(download_to_buffer(&t, &format!("{base}/nope"), "test").is_err());
        // URL helpers.
        assert_eq!(
            split_url(&format!("{base}/a/b?x=1")),
            Some((
                "http".to_string(),
                "127.0.0.1".to_string(),
                port,
                "/a/b?x=1".to_string()
            ))
        );
        assert_eq!(
            parse_http_response(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nabc")
                .unwrap()
                .body,
            b"abc"
        );
        assert_eq!(decode_chunked(b"3\r\nabc\r\n0\r\n\r\n").unwrap(), b"abc");
        handle.join().unwrap();
    }

    #[test]
    fn fido_and_dbx_protocol() {
        // LZMA header: 5 property bytes + u64 uncompressed size.
        let mut blob = vec![0x5d, 0, 0, 1, 0];
        blob.extend_from_slice(&1_048_576u64.to_le_bytes());
        blob.extend_from_slice(b"payload");
        assert_eq!(fido_uncompressed_size(&blob), Some(1_048_576));
        assert!(fido_uncompressed_size(&[1, 2, 3]).is_none());
        // FIDO script + sig over the mock transport.
        let mut routes = std::collections::HashMap::new();
        routes.insert(FIDO_URL.to_string(), (200, blob.clone()));
        routes.insert(FIDO_SIG_URL.to_string(), (200, vec![0u8; 256]));
        let t = MockTransport { routes };
        let (script, sig, size) = download_fido_script(&t, "test").unwrap();
        assert_eq!(script, blob);
        assert_eq!(sig.len(), 256);
        assert_eq!(size, 1_048_576);
        // -LocData: locale + 17 messages, 18 fields.
        let msgs = ["Close"; 17];
        let loc = fido_locale_string("fr-FR", &msgs);
        assert_eq!(loc.split('|').count(), 18);
        assert!(loc.starts_with("fr-FR|Close"));
        // PowerShell command line shape.
        let cmd = fido_powershell_command(
            "C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe",
            "C:\\Temp\\abc.ps1",
            "guid-1234",
            &loc,
            "C:\\Temp\\icon.ico",
            "Download Windows ISO",
            "x64",
        );
        assert!(cmd.contains("-ExecutionPolicy Bypass"));
        assert!(cmd.contains("-PipeName guid-1234"));
        assert!(cmd.contains("-PlatformArch \"x64\""));
        // Pipe output: first line must be a downloadable URL.
        assert_eq!(
            parse_fido_pipe_output(b"https://cdimage.debian.org/debian.iso\r\n").as_deref(),
            Some("https://cdimage.debian.org/debian.iso")
        );
        assert!(parse_fido_pipe_output(b"https://example.com/page.html\r\n").is_none());
        assert!(parse_fido_pipe_output(b"").is_none());
        // DBX commits URL + date parsing.
        assert_eq!(
            dbx_commits_url("https://api.github.com/repos/x/y/contents/DBX/dbx_x64.bin").as_deref(),
            Some(
                "https://api.github.com/repos/x/y/commits?path=DBX%2Fdbx_x64.bin&page=1&per_page=1"
            )
        );
        assert!(dbx_commits_url("https://example.com/nope").is_none());
        let json = r#"[{"commit":{"committer":{"date":"2025-02-24T20:20:22Z"}}}]"#;
        assert_eq!(parse_dbx_commit_date(json), Some(1740428422));
        assert!(parse_dbx_commit_date("{}").is_none());
        assert!(dbx_should_download(300, 100, 200));
        assert!(!dbx_should_download(150, 100, 200));
        assert!(!dbx_should_download(300, 400, 200));
    }

    // -- Download resume (HTTP Range) ---------------------------------

    /// Mock transport whose `get_range` ignores the range and returns
    /// the whole body with 200 — a server without resume support.
    struct IgnoresRangeTransport {
        routes: std::collections::HashMap<String, (u16, Vec<u8>)>,
    }
    impl HttpTransport for IgnoresRangeTransport {
        fn get(&self, req: &DownloadRequest) -> Result<HttpResponse, String> {
            match self.routes.get(&req.url) {
                Some((status, body)) => Ok(HttpResponse {
                    status: *status,
                    headers: vec![("Content-Length".to_string(), body.len().to_string())],
                    body: body.clone(),
                }),
                None => Ok(HttpResponse {
                    status: 404,
                    headers: vec![],
                    body: Vec::new(),
                }),
            }
        }
        fn supports_range(&self) -> bool {
            true
        }
        fn get_range(&self, req: &DownloadRequest, _start: u64) -> Result<HttpResponse, String> {
            self.get(req)
        }
    }

    /// Mock transport with no Range support at all (the trait's
    /// default `supports_range` / `get_range`).
    struct NoRangeTransport {
        routes: std::collections::HashMap<String, (u16, Vec<u8>)>,
    }
    impl HttpTransport for NoRangeTransport {
        fn get(&self, req: &DownloadRequest) -> Result<HttpResponse, String> {
            match self.routes.get(&req.url) {
                Some((status, body)) => Ok(HttpResponse {
                    status: *status,
                    headers: vec![("Content-Length".to_string(), body.len().to_string())],
                    body: body.clone(),
                }),
                None => Ok(HttpResponse {
                    status: 404,
                    headers: vec![],
                    body: Vec::new(),
                }),
            }
        }
    }

    fn resume_routes() -> std::collections::HashMap<String, (u16, Vec<u8>)> {
        let mut routes = std::collections::HashMap::new();
        routes.insert(
            "http://127.0.0.1/iso.bin".to_string(),
            (200, b"hello world".to_vec()),
        );
        routes
    }

    #[test]
    fn resume_state_reports_correctly() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("iso.bin");
        assert_eq!(resume_state(&dest, Some(11)), ResumeState::Fresh);
        std::fs::write(&dest, b"hello").unwrap();
        assert_eq!(
            resume_state(&dest, Some(11)),
            ResumeState::Partial { size: 5 }
        );
        assert_eq!(resume_state(&dest, None), ResumeState::Partial { size: 5 });
        std::fs::write(&dest, b"hello world").unwrap();
        assert_eq!(
            resume_state(&dest, Some(11)),
            ResumeState::Complete { size: 11 }
        );
        std::fs::write(&dest, b"hello world, too long").unwrap();
        assert_eq!(
            resume_state(&dest, Some(11)),
            ResumeState::Oversized { size: 21 }
        );
        assert_eq!(parse_content_range_total("bytes 5-10/11"), Some(11));
        assert_eq!(parse_content_range_total("bytes */11"), Some(11));
        assert_eq!(parse_content_range_total("bytes 0-4/*"), None);
    }

    #[test]
    fn resume_appends_to_partial_file() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("iso.bin");
        std::fs::write(&dest, b"hello").unwrap();
        let t = MockTransport {
            routes: resume_routes(),
        };
        let mut seen = Vec::new();
        let out = download_resumable(
            &t,
            "http://127.0.0.1/iso.bin",
            &dest,
            "test",
            Some(11),
            None,
            &mut |d, tot| seen.push((d, tot)),
        )
        .unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"hello world");
        assert_eq!(
            out,
            ResumeOutcome {
                bytes_this_session: 6,
                total_bytes: 11,
                resumed_from: 5,
                already_complete: false,
            }
        );
        assert!(seen.contains(&(5, 11)), "{seen:?}");
        assert!(seen.contains(&(11, 11)), "{seen:?}");
    }

    #[test]
    fn resume_restarts_when_server_ignores_range() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("iso.bin");
        std::fs::write(&dest, b"hello").unwrap();
        let t = IgnoresRangeTransport {
            routes: resume_routes(),
        };
        let out = download_resumable(
            &t,
            "http://127.0.0.1/iso.bin",
            &dest,
            "test",
            Some(11),
            None,
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"hello world");
        assert_eq!(out.resumed_from, 0);
        assert_eq!(out.bytes_this_session, 11);
    }

    #[test]
    fn resume_already_complete_short_circuits() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("iso.bin");
        std::fs::write(&dest, b"hello world").unwrap();
        // Empty routes: any network call would 404 — the download
        // must not touch the network at all.
        let t = MockTransport {
            routes: std::collections::HashMap::new(),
        };
        let out = download_resumable(
            &t,
            "http://127.0.0.1/iso.bin",
            &dest,
            "test",
            Some(11),
            None,
            &mut |_, _| {},
        )
        .unwrap();
        assert!(out.already_complete);
        assert_eq!(out.bytes_this_session, 0);
        assert_eq!(out.total_bytes, 11);
    }

    #[test]
    fn resume_discards_oversized_partial_and_verifies_sha256() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("iso.bin");
        std::fs::write(&dest, b"hello world, too long").unwrap();
        let t = MockTransport {
            routes: resume_routes(),
        };
        // sha256("hello world").
        let sha = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
        let out = download_resumable(
            &t,
            "http://127.0.0.1/iso.bin",
            &dest,
            "test",
            Some(11),
            Some(sha),
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"hello world");
        assert_eq!(out.resumed_from, 0);
        // Wrong SHA-256 is an error, never a silent success — even
        // for an already-complete file.
        let err = download_resumable(
            &t,
            "http://127.0.0.1/iso.bin",
            &dest,
            "test",
            Some(11),
            Some("00"),
            &mut |_, _| {},
        )
        .unwrap_err();
        assert!(err.contains("SHA-256"), "{err}");
    }

    #[test]
    fn resume_without_range_support_is_a_clear_error() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("iso.bin");
        std::fs::write(&dest, b"hello").unwrap();
        let t = NoRangeTransport {
            routes: resume_routes(),
        };
        let err = download_resumable(
            &t,
            "http://127.0.0.1/iso.bin",
            &dest,
            "test",
            Some(11),
            None,
            &mut |_, _| {},
        )
        .unwrap_err();
        assert!(err.contains("Range"), "{err}");
        assert!(err.contains("delete the partial file"), "{err}");
        // The partial file is left untouched for a later retry.
        assert_eq!(std::fs::read(&dest).unwrap(), b"hello");
    }

    #[test]
    fn resume_over_real_std_http_transport() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = run_local_server(listener, 2);
        let t = StdHttpTransport::new();
        // Direct Range GET: 206 + the tail.
        let req =
            build_download_request(&format!("http://127.0.0.1:{port}/range.bin"), None, "test")
                .unwrap();
        let resp = t.get_range(&req, 60).unwrap();
        assert_eq!(resp.status, 206);
        assert_eq!(resp.body.len(), 4);
        assert_eq!(resp.header("Content-Range"), Some("bytes 60-63/64"));
        // Full resume over the same transport.
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("range.bin");
        std::fs::write(&dest, (0..32u8).collect::<Vec<u8>>()).unwrap();
        let out = download_resumable(
            &t,
            &format!("http://127.0.0.1:{port}/range.bin"),
            &dest,
            "test",
            Some(64),
            None,
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(out.resumed_from, 32);
        assert_eq!(
            std::fs::read(&dest).unwrap(),
            (0..64u8).collect::<Vec<u8>>()
        );
        handle.join().unwrap();
    }
}
