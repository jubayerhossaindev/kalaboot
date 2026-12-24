# NTFS chain + ISO download resume + GUI wiring — রিপোর্ট

**তারিখ:** ২০২৬-১২-২৪
**কাজ:** 100-agent run report-এর P0/P1 — FR-13 NTFS chain, ISO download resume, GUI wiring
**এডিট করা ফাইল (শুধু এই ৪টি):**
- `crates/kalaboot-core/src/ntfs.rs`
- `crates/kalaboot-core/src/iso_mode.rs`
- `crates/kalaboot-core/src/net.rs`
- `crates/kalaboot-windows/src/dialogs_ext.rs`

`app.rs` / `state.rs` / `lib.rs` / `format/mod.rs` ছোঁয়া হয়নি। real-disk write, signing, publish, push — কিছুই করা হয়নি; সব test temp ফাইলে।

---

## ১. FR-13 NTFS chain — সম্পূর্ণ (Windows-এ যাচাই বাকি)

### `uefi-ntfs.img` blob — download/cache পথ + SHA-256 manifest

- Official image: Rufus project-এর `res/uefi/uefi-ntfs.img`
  (`https://raw.githubusercontent.com/pbatard/rufus/master/res/uefi/uefi-ntfs.img`)।
  এই session-এ সরাসরি ডাউনলোড করে যাচাই করা হয়েছে: **১,০৪৮,৫৭৬ বাইট, FAT12 image
  (label `RUFUS_BOOT`, OEM `mkfs.fat`, boot signature `0x55AA`)**।
- **SHA-256 (manifest-এ pin করা):**
  `72683fa1250eeea772d3399277b434d4e55ba8dd0dc926e52d817e701fc2eb9e`
- Blob **embed করা হয়নি** — download/cache পথ নেওয়া হয়েছে:
  `ntfs::ensure_uefi_ntfs_blob(transport, cache_dir, user_agent, progress)` —
  cache-এ verified কপি থাকলে নেটওয়ার্ক ছোঁয় না; না থাকলে resume দিয়ে ডাউনলোড
  করে length + SHA-256 যাচাই করে, corrupt হলে ফাইল মুছে error দেয়।
- যাচাই: `uefi_ntfs_blob_status` / `verify_uefi_ntfs_blob` — Missing / WrongSize /
  WrongSha256 / BadBootSignature। প্রতিটা failure `NotSupported` + সঠিক download
  নির্দেশনা (URL + SHA-256 + cache path) — silent fail নেই।

### Chain — `write_uefi_ntfs_chain` / `write_uefi_ntfs_layout` / `format_uefi_ntfs_data`

Rufus-এর মতো ১:১ — ESP partition-এর **contents-ই `uefi-ntfs.img`** (DD-copy, ১ MiB,
LBA ২০৪৮ থেকে; আলাদা FAT32 ESP-র ভেতরে ফাইল হিসেবে নয়, কারণ image-টাই একটা
bootable FAT volume)। লেখার পর read-back করে byte-for-byte মেলানো হয়।

- `UefiNtfsSplit` flag এখন সত্যিকারের অবস্থা জানায়: `bootloader_present` শুধু
  তখনই `true` যখন ডিস্কের bytes verified blob-এর সাথে মেলে; `data_ntfs_formatted`
  শুধু তখনই `true` যখন Windows OS format path (`format.com`) সফল হয়েছে।
- Data partition format: শুধু Windows-এ, data partition-এর drive letter দিয়ে
  (`format_uefi_ntfs_data`)। Linux-এ letter চাইলে লেখার আগেই বারণ — অর্ধেক লেখা
  stick থাকে না।
- **Two-call contract (GUI-র জন্য):** data partition-এর letter Windows
  partition-এর পরে assign করে, তাই flow হলো — (১) `write_uefi_ntfs_layout`
  (GPT + bootloader), (২) volume rescan করে data partition-এর letter বের করা,
  (৩) `format_uefi_ntfs_data(letter)` অথবা letter দিয়ে `write_uefi_ntfs_chain`
  আবার চালানো (layout identical bytes-এ rewrite হয়)।

### ISO mode NTFS — `write_iso_mode_ntfs_with`

- নতুন public entry: `iso_mode::write_iso_mode_ntfs_with(iso, target, options,
  blob, data_drive_letter, progress, cancel)`। `IsoModeOptions`-এর struct
  **বদলানো হয়নি** (app.rs / CLI-র struct literal ভাঙতো বলে — Windows check-এ
  ধরা পড়েছিল, তাই এই design)।
- Flow: blob verify → (Windows) GPT layout + bootloader → OS format → ISO-র
  ফাইলগুলো NTFS volume-এ copy (`copy_iso_files_to_dir`) → WUE inject।
  NTFS-এ ৪ GiB সীমা নেই, তাই FAT32-র big-file refusal এখানে প্রযোজ্য নয়।
- বারণের ক্রম (কিছু লেখার আগেই): blob নেই/ভুল → Windows নয় → (Windows-এ)
  drive letter নেই। প্রতিটায় সঠিক কারণ + পরের ধাপ।

---

## ২. ISO download resume — HTTP Range

`net.rs`-এ `HttpTransport`-এ নতুন method (default impl আছে, পুরনো impl ভাঙে না):

- `supports_range()` / `get_range(req, start)` — StdHttpTransport,
  CurlTransport, WinHttpTransport তিনটাতেই implement করা (WinHTTP-তে
  `Range: bytes=N-` header)।
- `download_resumable(transport, url, dest, user_agent, expected_total,
  expected_sha256, progress)`:
  - partial file থাকলে `Range` request (২০৬) + append; server range ignore
    করলে (২০০) partial মুছে fresh restart; ৪১৬ + complete file হলে finished
    হিসেবে নেওয়া; oversized partial মুছে restart।
  - complete file (size == total) হলে নেটওয়ার্ক ছোঁয় না; SHA-256 দিলে যাচাই
    করে, mismatch হলে error।
  - Range support না থাকা transport + partial file হলে স্পষ্ট error (partial
    মুছে restart করার নির্দেশনাসহ) — চুপচাপ restart নয়।
  - redirect নিয়ম `download_to_file_or_buffer`-এর মতোই (https→http downgrade বারণ)।
- `resume_state(dest, expected_total)` — Fresh / Partial / Complete / Oversized।
- `parse_content_range_total` — `Content-Range` থেকে total।
- সীমা (সৎভাবে): transport পুরো body একবারে memory-তে আনে (আগের architecture-ই
  তাই) — resume-ও tail-টুকু একবারে memory-তে নেয়; multi-GB ISO-র জন্য streaming
  transport আলাদা কাজ (এই task-এর বাইরে)।

---

## ৩. GUI wiring — `dialogs_ext.rs`

### Pure অংশ (Linux-এ test করা)

- নতুন message ID: `WM_APP_DOWNLOAD_PROGRESS` (+২৩), `WM_APP_DOWNLOAD_DONE`
  (+২৪), `WM_APP_FIDO_PROGRESS` (+২৫), `WM_APP_SPEED_TEST_PROGRESS` (+২৬),
  `WM_APP_SPEED_TEST_DONE` (+২৭)। Payload এই module-এর convention অনুযায়ী
  **WPARAM-এ `Box<T>`** (যেমন `take_fido_outcome`)।
- `DownloadProgress` — percent / remaining / ETA / `display_text()`
  (যেমন `1.2 GiB / 4.0 GiB · 30% · 12.3 MiB/s · ETA 03:12`); `format_bytes`,
  `format_eta`; `DownloadOutcome` (Completed/Failed/Cancelled) +
  `taskbar_state_for_download`।
- `FidoPhase` / `FidoProgress` — Checking → DownloadingScript → RunningScript
  → WaitingForIsoChoice / Failed।
- `SpeedTestProgressMsg` / `SpeedTestDoneMsg` / `speed_test_progress_text`
  (core `SpeedTestUiState` ব্যবহার করে — core-এ pin করা wiring-এর GUI দিক)।

### Windows অংশ (`#[cfg(windows)]`, worker thread → main window post)

- `start_iso_download(hwnd, url, dest, user_agent)` — resume-সহ download,
  progress + done post করে।
- `start_speed_test(hwnd, dir, config)` — core
  `run_speed_test_with_progress` চালায়, progress + done post করে।
- `start_fido_download(hwnd, fido_url)` — phase-সহ FIDO download + launch।
  `run_fido_download`-এর `CreateProcessW` অংশ `spawn_fido_script`-এ তুলে
  duplicate সরানো হয়েছে (একই call এখন এক জায়গায়)।
- `take_download_progress` / `take_download_outcome` / `take_fido_progress` /
  `take_speed_test_progress` / `take_speed_test_done`।

### app.rs-র জন্য বাকি (অন্য agent-এর ফাইল — এখানে করা হয়নি)

- উপরের ৫টি `WM_APP_*` message-এর handler যোগ করা (`take_*` দিয়ে box নিয়ে
  progress bar / status text / taskbar আপডেট)।
- NTFS ISO mode-এ: `ensure_uefi_ntfs_blob` (cache dir:
  `download_cache_dir()` = `%LOCALAPPDATA%\KalaBoot\files`) দিয়ে blob এনে
  `write_iso_mode_ntfs_with` ডাকা; layout-এর পর volume rescan করে data
  partition-এর letter বের করা (core-এ per-partition letter lookup নেই)।

---

## ৪. Test ফলাফল

| Suite | ফলাফল |
|---|---|
| `cargo test -p kalaboot-core` | **৩৬৭ lib + ৬৫ integration — সব পাস, ০ fail** |
| `cargo test -p kalaboot-windows` | **৮৪ — সব পাস, ০ fail** |
| `cargo check --target x86_64-pc-windows-gnu` (workspace) | **০ error** |
| নতুন test (এই task-এ) | **২১টি** — net resume ৭, ntfs chain/blob ৮, iso_mode NTFS ৩, dialogs_ext wiring ৩ |

নতুন test-এর মধ্যে আসল blob দিয়ে যাচাই: `/tmp/uefi-ntfs.img` (এই session-এ
ডাউনলোড করা official file) দিয়ে `official_blob_verifies_when_present` ও
`ensure_uefi_ntfs_blob_downloads_and_reuses_cache` — ফাইল না থাকলে skip করে
(conditional test; manifest-এর মান `uefi_ntfs_manifest_values`-এ pin করা)।

Windows check-এ শুধু warning আছে (০ error) — নতুন ৫টি `WM_APP_*` constant
"never used" warning দেয়, কারণ app.rs-এ এখনো handler যোগ হয়নি; এটা
আগের pattern-ই (যেমন `TooltipSpec` এখনো unused)। Handler যোগ হলেই warning
যাবে।

---

## ৫. কী বাকি থাকলো (সৎভাবে)

1. **Windows-এ আসল যাচাই হয়নি** — NTFS chain-এর format + file copy অংশ
   (`write_iso_mode_ntfs_windows`) শুধু `cfg(windows)` compile হয়েছে, real
   Windows-এ চালানো হয়নি। Linux-এ refusal পথগুলোই test করা গেছে।
2. **app.rs wiring বাকি** — ৫টি নতুন `WM_APP_*` handler, NTFS ISO mode-র
   blob + letter flow, data partition-এর letter বের করার rescan।
3. **Resume streaming নয়** — বড় ISO-র tail একবারে memory-তে আসে (আগের
   transport architecture-এর সীমা)।
4. **Real-disk E2E boot test বাকি** — UEFI:NTFS stick আসল firmware-এ boot
   করে কি না (VM + QEMU+OVMF), সেটা এই task-এর বাইরে।
5. `uefi-ntfs.img`-এর SHA-256 manifest-এ pin করা হয়েছে official master
   থেকে (২০২৬-১২-২৪ ডাউনলোড); Rufus master-এ image বদলালে manifest
   আপডেট করতে হবে (blob verify তখন loud error দেবে — silent নয়)।
