//! Threading / concurrency রিগ্রেশন টেস্ট (60-agent run 2, Group 4, agent 7).
//!
//! এখানে যা যাচাই হয় — সবই আসল `kalaboot_core` পাবলিক API + `std::sync`
//! প্রিমিটিভ দিয়ে, temp ফাইল ছাড়া আর কিছু ছোঁয়া হয় না:
//!
//! 1. দ্বৈত-write গার্ড — একসাথে ১৬টি thread দৌড়ালেও ঠিক একজনই write
//!    স্লট পায় (`app.rs` `proceed_after_boot_check`-এর গার্ডের মডেল)।
//! 2. stale-seq বাতিল — পুরোনো generation-এর ফল নতুন ISO-তে প্রয়োগ হয় না
//!    (`app.rs` `iso_analysis_seq` / `IsoAnalysedMsg.seq`-এর মডেল)।
//! 3. poison-tolerant lock — কোনো thread panic করে Mutex poison করলেও
//!    `unwrap_or_else(|e| e.into_inner())` দিয়ে state উদ্ধার হয়
//!    (`app.rs` `app_lock()`-এর মডেল; `lock().unwrap()` হলে অ্যাপ মরত)।
//! 4. cancel propagation — আলাদা thread থেকে তোলা cancel flag `write_dd`
//!    কে থামায় (`KalabootError::Cancelled`)।
//! 5. আগেই তোলা cancel — write শুরুর আগেই cancel থাকলে এক বাইটও লেখা হয় না।

use kalaboot_core::disk::Disk;
use kalaboot_core::error::KalabootError;
use kalaboot_core::write::write_dd;
use std::fs::File;
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::time::Duration;

const CHUNK: usize = 1024 * 1024; // 1 MiB — `write_dd`-এর chunk সাইজ

fn test_disk(path: &std::path::Path) -> Disk {
    Disk {
        index: 99,
        name: path.to_string_lossy().into_owned(), // absolute → test hook
        size_bytes: 0,
        serial: "TEST".to_string(),
        removable: true,
        is_system: false,
        drive_letter: None,
        bus_type: "USB".to_string(),
    }
}

fn write_source(dir: &std::path::Path, name: &str, size: usize) -> std::path::PathBuf {
    let path = dir.join(name);
    let mut f = File::create(&path).unwrap();
    let chunk = vec![0x5Au8; 64 * 1024];
    let mut left = size;
    while left > 0 {
        let n = left.min(chunk.len());
        f.write_all(&chunk[..n]).unwrap();
        left -= n;
    }
    path
}

// ---------------------------------------------------------------------------
// 1. দ্বৈত-write গার্ড: 16 thread-এর দৌড়ে ঠিক একজন জেতে
// ---------------------------------------------------------------------------

/// `proceed_after_boot_check`-এর গার্ডের ছোট মডেল: `writing` flag +
/// live Write worker — দুটোই একই `AtomicBool` compare-exchange দিয়ে
/// দখল করা হয়, তাই একসাথে দুটি write চলতে পারে না।
struct WriteSlot {
    busy: AtomicBool,
}

impl WriteSlot {
    fn new() -> Self {
        Self {
            busy: AtomicBool::new(false),
        }
    }

    /// দখল করতে পারলে `true`, অন্য কেউ লিখছে থাকলে `false`।
    fn try_claim(&self) -> bool {
        self.busy
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    fn release(&self) {
        self.busy.store(false, Ordering::SeqCst);
    }
}

#[test]
fn concurrent_write_guard_allows_exactly_one_writer() {
    let slot = Arc::new(WriteSlot::new());
    let winners = Arc::new(AtomicUsize::new(0));
    let start = Arc::new(Barrier::new(16));

    let mut handles = Vec::new();
    for _ in 0..16 {
        let slot = Arc::clone(&slot);
        let winners = Arc::clone(&winners);
        let start = Arc::clone(&start);
        handles.push(std::thread::spawn(move || {
            // সবাই একসাথে ছোটে — এটাই আসল race।
            start.wait();
            if slot.try_claim() {
                winners.fetch_add(1, Ordering::SeqCst);
                // write চলছে ভান করে একটু ধরে রাখা।
                std::thread::sleep(Duration::from_millis(10));
                slot.release();
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(
        winners.load(Ordering::SeqCst),
        1,
        "16টি thread দৌড়ালেও ঠিক একজনই write স্লট পাবে"
    );

    // ছেড়ে দেওয়ার পর আবার দখল করা যায় (পরের START আটকে থাকে না)।
    assert!(slot.try_claim(), "release-এর পর স্লট আবার দখলযোগ্য");
    slot.release();
}

#[test]
fn write_guard_second_claim_refused_while_busy() {
    let slot = WriteSlot::new();
    assert!(slot.try_claim());
    assert!(!slot.try_claim(), "চলমান write-এর মধ্যে দ্বিতীয় claim ফিরবে");
    assert!(!slot.try_claim(), "তৃতীয়বারও ফিরবে");
    slot.release();
    assert!(slot.try_claim());
}

// ---------------------------------------------------------------------------
// 2. stale-seq বাতিল
// ---------------------------------------------------------------------------

/// `app.rs`-এর `iso_analysis_seq` মডেল: প্রতিটি ISO বাছাইয়ে generation
/// বাড়ে; worker-এর ফল শুধু তখনই প্রয়োগ হয় যখন তার `seq` বর্তমান
/// generation-এর সাথে মেলে।
struct SeqGate {
    current: u64,
}

impl SeqGate {
    fn new() -> Self {
        Self { current: 0 }
    }

    /// নতুন ISO বাছাই হলো — পুরোনো সব in-flight ফল বাতিল।
    fn next_generation(&mut self) -> u64 {
        self.current += 1;
        self.current
    }

    fn accept(&self, seq: u64) -> bool {
        seq == self.current
    }
}

#[test]
fn stale_sequence_results_are_rejected() {
    let mut gate = SeqGate::new();

    // generation 0-এর analyse ফল generation 0-এ গ্রহণযোগ্য।
    assert!(gate.accept(0));

    // ব্যবহারকারী নতুন ISO বাছল — generation 1।
    let seq1 = gate.next_generation();
    assert_eq!(seq1, 1);

    // পুরোনো generation-এর ফল (seq 0) এখন stale — বাতিল।
    assert!(!gate.accept(0), "পুরোনো ISO-র ফল নতুন ISO-তে প্রয়োগ হবে না");
    // বর্তমান generation-এর ফল গ্রহণযোগ্য।
    assert!(gate.accept(1));

    // আরও একবার ISO বদলালে আগের generation-এর ফলও বাতিল।
    gate.next_generation();
    assert!(!gate.accept(1), "আগের generation-এর verify ফলও বাতিল");
    assert!(gate.accept(2));
}

// ---------------------------------------------------------------------------
// 3. poison-tolerant lock
// ---------------------------------------------------------------------------

#[test]
fn poisoned_mutex_state_is_recoverable() {
    let shared = Arc::new(Mutex::new(String::from("state-before-panic")));

    // একটি worker thread lock ধরে panic করে — Mutex poisoned হয়।
    let victim = Arc::clone(&shared);
    let handle = std::thread::spawn(move || {
        let _guard = victim.lock().unwrap();
        panic!("worker thread panicked while holding the lock");
    });
    assert!(handle.join().is_err(), "worker thread-টি panic করবেই");

    // `lock().unwrap()` এখানে panic করত — এটাই run-1-এর P1 ছিল।
    assert!(
        shared.lock().is_err(),
        "panic-এর পর mutex poisoned থাকে — unwrap() ভুল"
    );

    // `app_lock()`-এর প্যাটার্ন: poisoned হলেও ভেতরের state উদ্ধার হয়।
    let recovered = shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    assert_eq!(*recovered, "state-before-panic");
    drop(recovered);

    // উদ্ধারের পর UI আবার স্বাভাবিকভাবে lock করে কাজ চালাতে পারে।
    {
        let mut guard = shared
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.push_str(" + recovered");
    }
    let guard = shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    assert_eq!(*guard, "state-before-panic + recovered");
}

// ---------------------------------------------------------------------------
// 4. cancel propagation — আলাদা thread থেকে cancel, আসল write_dd থামে
// ---------------------------------------------------------------------------

#[test]
fn cancel_flag_propagates_from_another_thread_to_write_dd() {
    let dir = tempfile::tempdir().unwrap();
    // 32 MiB সোর্স — watcher thread-এর cancel তোলার জন্য অনেক chunk আছে।
    let src = write_source(dir.path(), "src.img", 32 * CHUNK);
    let target_path = dir.path().join("target.img");
    // খালি ফাইল থেকে শুরু — লেখা যতটুকু এগোবে ফাইলের দৈর্ঘ্য ততটুকুই হবে,
    // তাই cancel-এর পর দৈর্ঘ্য দেখেই আংশিক লেখা মাপা যায়।
    File::create(&target_path).unwrap();
    let disk = test_disk(&target_path);

    let cancel = Arc::new(AtomicBool::new(false));
    let bytes_done = Arc::new(AtomicU64::new(0));

    // Watcher thread: প্রথম 1 MiB লেখা দেখলেই cancel তোলে
    // (UI thread থেকে Cancel চাপার মডেল)।
    let watcher_cancel = Arc::clone(&cancel);
    let watcher_seen = Arc::clone(&bytes_done);
    let watcher = std::thread::spawn(move || loop {
        if watcher_seen.load(Ordering::SeqCst) >= CHUNK as u64 {
            watcher_cancel.store(true, Ordering::SeqCst);
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    });

    let seen = Arc::clone(&bytes_done);
    let cancel_flag = Arc::clone(&cancel);
    let result = write_dd(
        &src,
        &disk,
        &mut |p| {
            seen.store(p.bytes_done, Ordering::SeqCst);
        },
        &cancel_flag,
    );
    watcher.join().unwrap();

    assert!(
        matches!(result, Err(KalabootError::Cancelled)),
        "আলাদা thread থেকে তোলা cancel-এ write_dd Cancelled ফিরবে, পেল: {result:?}"
    );
    // ডিস্ক আংশিক লেখা — পুরো 32 MiB কখনোই লেখা হয়নি।
    let written = std::fs::metadata(&target_path).unwrap().len();
    assert!(
        written < 32 * CHUNK as u64,
        "cancel-এর পর target আংশিকই থাকবে"
    );
    assert!(written > 0, "প্রথম chunk-টি cancel-এর আগেই লেখা হয়েছে");
    // আর প্রথম chunk-এর পরেই থেমেছে (32 MiB-এর অনেক আগে)।
    assert!(
        bytes_done.load(Ordering::SeqCst) <= 4 * CHUNK as u64,
        "cancel তোলার পর write আর এগোয়নি"
    );
}

// ---------------------------------------------------------------------------
// 5. আগেই তোলা cancel — এক বাইটও লেখা হয় না
// ---------------------------------------------------------------------------

#[test]
fn cancel_before_start_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let src = write_source(dir.path(), "src.img", 4 * CHUNK);
    let target_path = dir.path().join("target.img");
    File::create(&target_path).unwrap();
    let disk = test_disk(&target_path);

    let cancel = AtomicBool::new(true); // শুরুর আগেই cancel তোলা
    let result = write_dd(&src, &disk, &mut |_| {}, &cancel);

    assert!(
        matches!(result, Err(KalabootError::Cancelled)),
        "আগে থেকে cancel থাকলে write_dd Cancelled ফিরবে, পেল: {result:?}"
    );
    assert_eq!(
        std::fs::metadata(&target_path).unwrap().len(),
        0,
        "cancel থাকলে target-এ এক বাইটও লেখা হবে না"
    );
}
