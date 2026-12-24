# Agent 4 — Settings: GUI Wiring Design + Load Test (Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 5-এর `60-agents-run/group-5/04-settings.md`

## ১. কোডে যা করা হয়েছে (শুধু `settings.rs`)

- **নতুন wiring helper:** `Settings::load_for_exe(exe_dir) -> (Settings, bool)` —
  settings-এর অবস্থান নির্ণয় + load এক কলে। GUI-র startup-এ এটাই একমাত্র
  কল হবে; ফেরত আসা `(settings, portable)` থেকে theme/language প্রয়োগ করতে হবে।
- **নতুন টেস্ট ৩টি** (settings filter-এ মোট ৯টি পাস, ০ ফেল):
  - `load_for_exe_uses_portable_ini_when_present` — portable ini পড়ে
    (`theme=white`, `language=bn`)।
  - `load_for_exe_without_ini_gives_defaults` — ini না থাকলে defaults;
    hermetic করতে `XDG_CONFIG_HOME` temp dir-এ বসানো হয়েছে (একই পদ্ধতি
    `feature_flags`-এর env টেস্টে আছে)।
  - `saved_file_keeps_v1_header` — save করা ফাইলে `# KalaBoot settings v1` হেডার থাকে।
- **Doc:** `ThemeMode::as_str` / `from_str`-এ `///` doc যোগ (Agent 13-এর সঙ্গে)।

## ২. GUI wiring-এর design (কোড এখনো লেখা হয়নি — এই ফাইলই spec)

### সমস্যার সঠিক জায়গা (কোড পড়ে পাওয়া)

`crates/kalaboot-windows/src/app.rs:213,219`-এ:

```rust
let theme = Theme::resolve(ThemeMode::System, os_dark);
theme_mode: ThemeMode::System,
```

GUI-র নিজের `theme::ThemeMode` হার্ডকোড করে `System` বসানো হয় — core-এর
`Settings::load` / `settings_path` GUI-র কোথাও ডাকা হয় না (সারা workspace-এ
grep করে পাওয়া গেছে: core-র বাইরে `Settings` ব্যবহার শূন্য)।

### Wiring ধাপ (ক্রম অনুযায়ী)

1. **Startup (`app.rs`, main window দেখানোর আগে):**
   ```rust
   let exe_dir = std::env::current_exe()?.parent().unwrap().to_path_buf();
   let (settings, _portable) = kalaboot_core::Settings::load_for_exe(&exe_dir);
   let theme_mode = match settings.theme {   // core ThemeMode → GUI theme::ThemeMode
       System => ThemeMode::System, Black => ThemeMode::Black, White => ThemeMode::White,
   };
   let theme = Theme::resolve(theme_mode, os_dark);
   ```
   খেয়াল: core-এর `ThemeMode` আর GUI-র `theme::ThemeMode` আলাদা enum —
   mapping লাগবে, অথবা GUI-কে core-এর enum ব্যবহার করতে হবে (সুপারিশ: mapping,
   GUI-র enum-এ হাত না দিয়ে)।
2. **ভাষা:** `settings.language` খালি না হলে `i18n`-এ প্রয়োগ (en/bn);
   খালি হলে OS ভাষা (বর্তমান আচরণ)।
3. **Settings dialog (গিয়ার ⚙ আইকন):** Group 5-এর spec অনুযায়ী ১১টি field
   (Theme/Language/Tutorial/Update check/Verify ISO/Quick format/Extended
   label/Bad blocks/Passes/Log level/Reset)। Save-এ `Settings::save(path)` +
   audit-এ `settings_changed` (কোন setting বদলেছে, Agent 8)।
4. **Format বিকল্প:** START-এর সময় `quick_format` / `check_bad_blocks` /
   `bad_block_passes` / `verify_iso` — settings থেকে নিতে হবে; এখন GUI-র
   নিজের state থেকে আসে বলে মনে হয় — wiring-এর সময় এক জায়গায় মেলাতে হবে।
5. **Reset to defaults:** `Settings::default()` save + audit লেখা।

## ৩. বাকি

- [ ] উপরের ৫ ধাপের GUI কোড (`app.rs`/`dialogs.rs` — এই agent-এর ফাইল-সীমার বাইরে)।
- [ ] Windows-এ live যাচাই: portable ini বদলে theme বদলায় কি না।
- [ ] `verify_iso = false` করলে সতর্কবার্তা দেখানো (spec আছে, কোড বাকি)।
