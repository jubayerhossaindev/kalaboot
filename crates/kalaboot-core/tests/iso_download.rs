//! ISO download integration tests — Group 2, agent 1 (60-agent run 2).
//!
//! Covers `kalaboot_core::net::download_resumable` (HTTP Range resume +
//! SHA-256 verification, the ISO download path) with a mocked transport
//! (same pattern as the `MockTransport` in `net.rs` unit tests) and one
//! test against a real local loopback HTTP server + `StdHttpTransport`.
//! No real network and no large ISO is ever downloaded: all bodies are
//! a few bytes long and served from memory / loopback.

use kalaboot_core::net::{
    download_resumable, resume_state, DownloadRequest, HttpResponse, HttpTransport, ResumeOutcome,
    ResumeState, StdHttpTransport,
};
use std::collections::HashMap;

const ISO_URL: &str = "http://127.0.0.1/iso.bin";
const ISO_BODY: &[u8] = b"hello world";
/// sha256("hello world").
const ISO_SHA256: &str = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";

/// How the mock answers a `Range` request.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RangeMode {
    /// Honours the range: 206 + the tail, with a `Content-Range` header.
    Honour,
    /// Ignores the range: 200 + the full body (server without resume).
    Ignore,
    /// Refuses the range: 416 + `Content-Range: bytes */<len>`.
    Refuse416,
}

/// In-memory transport: every URL maps to a fixed response; Range
/// behaviour is switchable so each server personality can be tested.
struct MockIsoTransport {
    routes: HashMap<String, HttpResponse>,
    range_mode: RangeMode,
    range_supported: bool,
}

impl MockIsoTransport {
    fn iso(routes_body: Vec<u8>, range_mode: RangeMode) -> Self {
        let mut routes = HashMap::new();
        routes.insert(
            ISO_URL.to_string(),
            HttpResponse {
                status: 200,
                headers: vec![("Content-Length".to_string(), routes_body.len().to_string())],
                body: routes_body,
            },
        );
        Self {
            routes,
            range_mode,
            range_supported: true,
        }
    }

    fn with_routes(routes: HashMap<String, HttpResponse>) -> Self {
        Self {
            routes,
            range_mode: RangeMode::Honour,
            range_supported: true,
        }
    }

    fn body(&self, url: &str) -> Option<&Vec<u8>> {
        self.routes.get(url).map(|r| &r.body)
    }
}

impl HttpTransport for MockIsoTransport {
    fn get(&self, req: &DownloadRequest) -> Result<HttpResponse, String> {
        match self.routes.get(&req.url) {
            Some(resp) => Ok(resp.clone()),
            None => Ok(HttpResponse {
                status: 404,
                headers: vec![],
                body: Vec::new(),
            }),
        }
    }

    fn supports_range(&self) -> bool {
        self.range_supported
    }

    fn get_range(&self, req: &DownloadRequest, start: u64) -> Result<HttpResponse, String> {
        let Some(resp) = self.routes.get(&req.url) else {
            return Ok(HttpResponse {
                status: 404,
                headers: vec![],
                body: Vec::new(),
            });
        };
        if resp.status != 200 {
            return Ok(resp.clone());
        }
        let body = &resp.body;
        match self.range_mode {
            RangeMode::Ignore => Ok(resp.clone()),
            RangeMode::Refuse416 => Ok(HttpResponse {
                status: 416,
                headers: vec![(
                    "Content-Range".to_string(),
                    format!("bytes */{}", body.len()),
                )],
                body: Vec::new(),
            }),
            RangeMode::Honour => {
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
        }
    }
}

fn no_progress(_: u64, _: u64) {}

#[test]
fn iso_download_fresh_download_verifies_sha256() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("ubuntu.iso");
    let t = MockIsoTransport::iso(ISO_BODY.to_vec(), RangeMode::Honour);
    // The mock serves exactly the body it was constructed with, and
    // nothing for an unrouted URL.
    assert_eq!(t.body(ISO_URL).map(Vec::as_slice), Some(ISO_BODY));
    assert_eq!(t.body("http://127.0.0.1/other.bin"), None);
    let mut seen = Vec::new();
    let out = download_resumable(
        &t,
        ISO_URL,
        &dest,
        "test",
        Some(11),
        Some(ISO_SHA256),
        &mut |d, tot| seen.push((d, tot)),
    )
    .unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), ISO_BODY);
    assert_eq!(
        out,
        ResumeOutcome {
            bytes_this_session: 11,
            total_bytes: 11,
            resumed_from: 0,
            already_complete: false,
        }
    );
    assert!(seen.contains(&(11, 11)), "{seen:?}");
    // Second run: already complete, no network transfer at all.
    let empty = MockIsoTransport::with_routes(HashMap::new());
    let out = download_resumable(
        &empty,
        ISO_URL,
        &dest,
        "test",
        Some(11),
        Some(ISO_SHA256),
        &mut |_, _| {},
    )
    .unwrap();
    assert!(out.already_complete);
    assert_eq!(out.bytes_this_session, 0);
    assert_eq!(
        resume_state(&dest, Some(11)),
        ResumeState::Complete { size: 11 }
    );
}

#[test]
fn iso_download_resume_appends_tail_from_206() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("debian.iso");
    // Simulate an interrupted download: only the first 5 bytes on disk.
    std::fs::write(&dest, b"hello").unwrap();
    assert_eq!(
        resume_state(&dest, Some(11)),
        ResumeState::Partial { size: 5 }
    );
    let t = MockIsoTransport::iso(ISO_BODY.to_vec(), RangeMode::Honour);
    let out = download_resumable(
        &t,
        ISO_URL,
        &dest,
        "test",
        Some(11),
        Some(ISO_SHA256),
        &mut |_, _| {},
    )
    .unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), ISO_BODY);
    assert_eq!(out.resumed_from, 5);
    assert_eq!(out.bytes_this_session, 6);
    assert_eq!(out.total_bytes, 11);
    assert!(!out.already_complete);
}

#[test]
fn iso_download_sha256_mismatch_is_an_error_not_a_silent_success() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("fedora.iso");
    let t = MockIsoTransport::iso(ISO_BODY.to_vec(), RangeMode::Honour);
    // Correct length, wrong checksum: the download must fail.
    let err = download_resumable(
        &t,
        ISO_URL,
        &dest,
        "test",
        Some(11),
        Some("0000000000000000000000000000000000000000000000000000000000000000"),
        &mut |_, _| {},
    )
    .unwrap_err();
    assert!(err.contains("SHA-256"), "{err}");
    // NOTE (open gap, see docs/60-agents-run-2/group-2/iso-download.md):
    // the mismatched file is left on disk instead of being deleted,
    // so a later run reports it Complete and fails the same check
    // again until the user deletes it by hand.
    assert!(dest.exists(), "mismatched file is currently left on disk");
}

#[test]
fn iso_download_redirect_chain_followed_and_downgrade_refused() {
    // 302 chain: /start -> /final (200). The redirect target carries
    // the ISO body; the start URL itself has no body.
    let mut routes = HashMap::new();
    routes.insert(
        "http://127.0.0.1/start".to_string(),
        HttpResponse {
            status: 302,
            headers: vec![("Location".to_string(), "http://127.0.0.1/final".to_string())],
            body: Vec::new(),
        },
    );
    routes.insert(
        "http://127.0.0.1/final".to_string(),
        HttpResponse {
            status: 200,
            headers: vec![("Content-Length".to_string(), "11".to_string())],
            body: ISO_BODY.to_vec(),
        },
    );
    let t = MockIsoTransport::with_routes(routes);
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("arch.iso");
    let out = download_resumable(
        &t,
        "http://127.0.0.1/start",
        &dest,
        "test",
        Some(11),
        Some(ISO_SHA256),
        &mut |_, _| {},
    )
    .unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), ISO_BODY);
    assert_eq!(out.total_bytes, 11);

    // https -> http downgrade redirect must be refused (Rufus
    // `IsDowngradedRequest` behaviour).
    let mut routes = HashMap::new();
    routes.insert(
        "https://example.com/start".to_string(),
        HttpResponse {
            status: 302,
            headers: vec![(
                "Location".to_string(),
                "http://example.com/evil".to_string(),
            )],
            body: Vec::new(),
        },
    );
    let t = MockIsoTransport::with_routes(routes);
    let dest2 = dir.path().join("evil.iso");
    let err = download_resumable(
        &t,
        "https://example.com/start",
        &dest2,
        "test",
        None,
        None,
        &mut |_, _| {},
    )
    .unwrap_err();
    assert!(err.contains("refusing https->http redirect"), "{err}");
    assert!(!dest2.exists());
}

#[test]
fn iso_download_server_ignoring_range_restarts_from_zero() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("mint.iso");
    std::fs::write(&dest, b"hello").unwrap(); // stale partial file
    let t = MockIsoTransport::iso(ISO_BODY.to_vec(), RangeMode::Ignore);
    let out = download_resumable(
        &t,
        ISO_URL,
        &dest,
        "test",
        Some(11),
        Some(ISO_SHA256),
        &mut |_, _| {},
    )
    .unwrap();
    // Full body, never appended after the partial prefix.
    assert_eq!(std::fs::read(&dest).unwrap(), ISO_BODY);
    assert_eq!(out.resumed_from, 0);
    assert_eq!(out.bytes_this_session, 11);
}

#[test]
fn iso_download_range_errors_are_clear_and_actionable() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("partial.iso");
    std::fs::write(&dest, b"hello").unwrap();

    // (a) Transport with no Range support at all: clear error naming
    // the remedy; the partial file is left untouched for a retry.
    let mut no_range = MockIsoTransport::iso(ISO_BODY.to_vec(), RangeMode::Honour);
    no_range.range_supported = false;
    let err = download_resumable(
        &no_range,
        ISO_URL,
        &dest,
        "test",
        Some(11),
        None,
        &mut |_, _| {},
    )
    .unwrap_err();
    assert!(err.contains("Range"), "{err}");
    assert!(err.contains("delete the partial file"), "{err}");
    assert_eq!(std::fs::read(&dest).unwrap(), b"hello");

    // (b) Server answers 416 for a partial file that is not complete.
    let t = MockIsoTransport::iso(ISO_BODY.to_vec(), RangeMode::Refuse416);
    let err =
        download_resumable(&t, ISO_URL, &dest, "test", Some(11), None, &mut |_, _| {}).unwrap_err();
    assert!(err.contains("416"), "{err}");
    assert!(err.contains("delete the partial file"), "{err}");

    // (c) A 404 for a fresh download is a "not found" error.
    let empty = MockIsoTransport::with_routes(HashMap::new());
    let dest2 = dir.path().join("missing.iso");
    let err = download_resumable(&empty, ISO_URL, &dest2, "test", None, None, &mut |_, _| {})
        .unwrap_err();
    assert!(err.contains("404"), "{err}");
    assert!(!dest2.exists());
}

/// Real `StdHttpTransport` against a loopback server that serves a
/// 64-byte fake ISO with proper Range support — the closest thing to
/// a real ISO download without any network or large file.
#[test]
fn iso_download_resume_over_local_std_http_server() {
    use std::io::{Read, Write};

    let body: Vec<u8> = (0..64u8).collect();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server_body = body.clone();
    let handle = std::thread::spawn(move || {
        for _ in 0..2 {
            let Ok((mut s, _)) = listener.accept() else {
                break;
            };
            let _ = s.set_read_timeout(Some(std::time::Duration::from_millis(2000)));
            let mut buf = [0u8; 4096];
            let Ok(n) = s.read(&mut buf) else { continue };
            let req = String::from_utf8_lossy(&buf[..n]).into_owned();
            let range = req
                .lines()
                .find(|l| l.to_ascii_lowercase().starts_with("range:"))
                .and_then(|l| l.split_once(':'))
                .map(|(_, v)| v.trim().to_string());
            let response: Vec<u8> = match range {
                Some(r) if r.starts_with("bytes=") => {
                    let start: usize = r["bytes=".len()..]
                        .trim_end_matches('-')
                        .parse()
                        .unwrap_or(0);
                    let part = &server_body[start..];
                    format!(
                        "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {}-{}/64\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        start,
                        server_body.len() - 1,
                        part.len()
                    )
                    .into_bytes()
                    .into_iter()
                    .chain(part.iter().copied())
                    .collect()
                }
                _ => "HTTP/1.1 200 OK\r\nContent-Length: 64\r\nConnection: close\r\n\r\n"
                    .to_string()
                    .into_bytes()
                    .into_iter()
                    .chain(server_body.iter().copied())
                    .collect(),
            };
            let _ = s.write_all(&response);
        }
    });

    let t = StdHttpTransport::new();
    let url = format!("http://127.0.0.1:{port}/fake.iso");
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("fake.iso");

    // Fresh download, then a resume from a truncated copy.
    let out =
        download_resumable(&t, &url, &dest, "test", Some(64), None, &mut no_progress).unwrap();
    assert_eq!(out.total_bytes, 64);
    assert_eq!(std::fs::read(&dest).unwrap(), body);

    std::fs::write(&dest, &body[..32]).unwrap();
    let out =
        download_resumable(&t, &url, &dest, "test", Some(64), None, &mut no_progress).unwrap();
    assert_eq!(out.resumed_from, 32);
    assert_eq!(out.bytes_this_session, 32);
    assert_eq!(std::fs::read(&dest).unwrap(), body);
    handle.join().unwrap();
}
