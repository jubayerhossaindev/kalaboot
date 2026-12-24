# Agent 5 — USB Speed Test (ইউএসবি গতি পরীক্ষা)

**তারিখ:** 2026-12-24 · **Group 1** · কোড: `crates/kalaboot-core/src/speed.rs` (নতুন),
`lib.rs`-এ export · টেস্ট: ৫টি, সব পাস

## ১. পদ্ধতি

Rufus লেখার সময় MB/s দেখায় (`write.rs`-এর `Progress.bytes_per_sec`
ইতিমধ্যে সেই কাজ করে)। এই agent **আলাদা, লেখার আগের** speed test
বানিয়েছে — যাতে ব্যবহারকারী আগেই জানতে পারেন স্টিকটি ধীর/নষ্ট কিনা:

1. **Write test:** `measure_write_speed(dir, config)` — নির্দিষ্ট
   ডিরেক্টরিতে `kalaboot-speed-test.tmp` ফাইল লিখে (ডিফল্ট ৬৪ MiB,
   ১ MiB chunk, `0xA5` প্যাটার্ন), `sync_all()` করে, ফাইল মুছে ফেলে।
2. **Read test:** `measure_read_speed(path)` — ফাইলটি ১ MiB chunk-এ
   পড়ে wall-clock সময় মাপে।
3. **Full test:** `run_speed_test(dir, config)` — write + read +
   verdict একসাথে।

**নিরাপত্তা:** কখনো raw ডিভাইসে লেখে না — শুধু caller-এর দেওয়া
ডিরেক্টরিতে (টেস্টে temp dir; Windows-এ ফরম্যাট করা USB ভলিউম)।
Temp ফাইল সবসময় মুছে ফেলা হয় (টেস্টে যাচাই করা হয়েছে)।

## ২. শ্রেণিবিভাগ (threshold, unit test-এ pin করা)

| MiB/s (লেখা) | Verdict | অর্থ |
|---|---|---|
| ≥ 100 | `Fast` | USB 3.x-শ্রেণি, সুস্থ |
| 35–100 | `Normal` | সাধারণ USB 3.0 |
| 5–35 | `Usb2` | USB 2.0-শ্রেণি; বড় ISO-তে ধীর |
| 1–5 | `Slow` | সন্দেহজনক ধীর — bad-block check-এর পরামর্শ |
| < 1 | `Failing` | নষ্ট হওয়ার পথে — স্টিক বদলান |

সীমার যুক্তি: USB 2.0 বাস্তবে ~৩৫ MiB/s-এর উপরে যায় না; ৫ MiB/s-এর
নিচে লেখা মানে ফ্ল্যাশের সমস্যা বা ভুয়া (counterfeit) স্টিকের লক্ষণ।

## ৩. API

```rust
pub struct SpeedSample { pub bytes: u64, pub elapsed: Duration }
impl SpeedSample {
    pub fn bytes_per_sec(&self) -> f64;
    pub fn mib_per_sec(&self) -> f64;   // UI-তে দেখানোর একক
    pub fn mb_per_sec(&self) -> f64;    // Rufus-এর মতো দশমিক MB/s
    pub fn eta_secs(&self, remaining_bytes: u64) -> Option<u64>;
}
pub enum SpeedVerdict { Fast, Normal, Usb2, Slow, Failing }
impl SpeedVerdict { pub fn classify(mib_per_sec: f64) -> Self; pub fn label(self) -> &'static str; }
pub struct SpeedTestConfig { pub size_bytes: u64, pub chunk_bytes: usize } // Default: 64 MiB, 1 MiB
pub struct SpeedResult { pub write: SpeedSample, pub read: SpeedSample, pub verdict: SpeedVerdict }
impl SpeedResult { pub fn summary(&self) -> String; } // "Write 42.3 MiB/s · Read 88.1 MiB/s · normal (USB 3.0)"
pub fn measure_read_speed(path: &Path) -> Result<SpeedSample, KalabootError>;
pub fn measure_write_speed(dir: &Path, config: SpeedTestConfig) -> Result<SpeedSample, KalabootError>;
pub fn run_speed_test(dir: &Path, config: SpeedTestConfig) -> Result<SpeedResult, KalabootError>;
```

`SpeedSample`/`SpeedResult`-এর গণিত (throughput, ETA) pure function —
কোনো I/O ছাড়াই টেস্ট করা হয়েছে।

## ৪. টেস্ট ফলাফল

`speed::tests` — ৫টি, সব পাস (`cargo test -p kalaboot-core --lib speed`):
- `sample_throughput_math` — ১০ MiB / ২ সেকেন্ড = ৫.০ MiB/s; ETA; শূন্য
  ভাগ (0 byte / 0 সময়) → ০.০, panic নয়।
- `verdict_thresholds_are_pinned` — ১০টি সীমানা মান (১০০/৯৯.৯/৩৫/
  ৩৪.৯/৫/৪.৯/১/০.৯/০)।
- `read_speed_on_temp_file` — ৪ MiB ফাইলে read পরিমাপ।
- `read_speed_missing_file_is_error_not_panic` — অনুপস্থিত ফাইল → `Err(Io)`।
- `write_and_full_test_use_temp_dir_only` — write + full test; temp
  ফাইল মুছে ফেলা হয়েছে যাচাই।

## ৫. বাকি

- [ ] GUI-তে speed test বোতাম/ফলাফল দেখানো (`kalaboot-windows` app.rs) —
      core API প্রস্তুত, UI wiring বাকি।
- [ ] লেখার সময়ের live speed ইতিমধ্যে `write.rs Progress`-এ আছে;
      দুটোর একক (MiB/s বনাম MB/s) UI-তে একরকম রাখতে হবে।
- [ ] আসল USB-তে পরিমাপ (Windows VM) — Linux VM-এ temp ফাইলেই
      শুধু যাচাই হয়েছে; আসল স্টিকের সংখ্যা এখনো মাপা হয়নি।
