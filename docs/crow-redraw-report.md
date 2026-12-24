# কাকের লোগো নতুন করে আঁকা — রিপোর্ট

## সমস্যা

`draw_crow` (`crates/kalaboot-windows/src/app.rs`) আগে আঁকত: সমতল ellipse শরীর +
একটাই triangle লেজ + গোল মাথা। Figma builder-এর audit বলেছে এটা মাছ/হাঁসের মতো
দেখায়, কাকের মতো নয় — ঠিকই বলেছে: সমতল ellipse হলো মাছের শরীর, একটাই triangle
হলো মাছের লেজ। ব্যবহারকারীও বলেছেন "logo poperly hoinai"।

## নতুন আকৃতি (একই frame, একই position)

Frame বদলায়নি: **56×26 px @100%, x 12..68, y 8..34**, title x=78 থেকে আগের
মতোই। রংও আগের মতো: black mode-এ সাদা, white mode-এ কালো (`theme.logo`)।
শুধু silhouette-টা নতুন করে আঁকা হয়েছে — ডানদিকে মুখ করা বসা কাক, profile view।
Approved image (`docs/ui/kalaboot-final-ui-approved.webp`)-এর কাক দেখে আকৃতি
মেলানো হয়েছে।

মাছ/হাঁসের মতো দেখানো বন্ধ করে, এমন ৪টা পাখির চিহ্ন যোগ করা হয়েছে:

1. **শরীর — tapered teardrop polygon (১৮টা point), ellipse নয়।** পিঠ উঁচু,
   বুক মোটা (ডানে), পেট নিচু, লেজের দিকে সরু। সমতল ellipse-এর বদলে এখন
   শরীরটা একদিকে ভারী — পাখির শরীরের মতো।
2. **লেজ — fan, দুইটা feather tip, মাঝে notch, উপরের দিকে বাঁকা।**
   Polygon: base (21,19) → উপরের tip (12,10) → notch (16,16) → নিচের tip
   (12,24) → base (22,26)। একটাই triangle-এর বদলে এখন কাকের wedge লেজ।
3. **ডানা — wing seam।** শরীরের ভেতর দিয়ে background রঙের 1 px লাইন:
   shoulder (47,17) → (36,20) → (28,23), অর্থাৎ ভাঁজ করা ডানার নিচের কিনারা,
   কাঁধ থেকে লেজের দিকে নেমে গেছে। (প্রথমে উল্টো দিকে — বুকের দিকে — এঁকেছিলাম,
   preview-এ দেখে ঠিক করেছি।)
4. **পা — পেটের নিচে দুইটা ছোট পা, পায়ের পাতা-সহ।** Rectangle দিয়ে:
   পা (35,30)-(37,34) ও (42,30)-(44,34), পাতা (34,33)-(38,34) ও
   (41,33)-(45,34)। মাছের পা থাকে না — এটাই সবচেয়ে স্পষ্ট পার্থক্য।

বাকি অংশ আগের মতো, সামান্য বদলে:

- **মাথা:** ellipse (45,8)-(60,23) — পিঠের লাইনের ওপরে উঠে আছে, বুকের সঙ্গে মিশেছে।
- **ঠোঁট:** stout, সামান্য নিচের দিকে বাঁকা — (57,10) → tip (68,16) →
  (58,19)। হাঁসের চ্যাপ্টা ঠোঁট নয়, কাকের মোটা ঠোঁট।
- **চোখ:** আগের মতোই background রঙের ছোট ellipse (50,12)-(54,16), যাতে
  গর্তের মতো দেখায়।

## যাচাই — preview render

কোডের coordinate-গুলোই PIL দিয়ে 8×, 1×, 2×, 3× scale-এ render করে দেখেছি
(preview file `/tmp/crow_preview.png`, `/tmp/crow_sizes.png` — এগুলো শুধু
যাচাইয়ের জন্য, repo-তে নেই)। তিনটা scale-এই পড়া যায়: মাথা + চোখ + ঠোঁট,
fan লেজ, পা-সহ — এখন আর মাছ/হাঁস মনে হয় না, পাখি মনে হয়।

## বদলানো file

- `crates/kalaboot-windows/src/app.rs` — শুধু `draw_crow_inner` (১২৬ লাইন
  যোগ, ১৮ লাইন বাদ)। আর কোনো file ছোঁয়া হয়নি, কোনো geometry/theme/
  behavior বদলায়নি, কোনো code মোছা হয়নি, নতুন `#[allow(dead_code)]` নেই।

## যাচাইয়ের ফল

- `cargo fmt --all -- --check` — পাস (POINT literal-গুলো rustfmt-এর
  multi-line style-এ লেখা হয়েছে)
- Linux clippy (`-p kalaboot-windows --all-targets`) — 0 warning/error
- Windows MSVC clippy (`--target x86_64-pc-windows-msvc`) — clean
- `cargo test -p kalaboot-windows --bin kalaboot` — **101 passed, 0 failed**
- commit/push করা হয়নি (নির্দেশ অনুযায়ী)

## বাকি

- আসল Windows-এ screenshot-এ দেখে নিশ্চিত করা (56×26 frame-এ কাকটা কেমন
  দেখায়, 2.34× display scale-এ)।
- Figma sync: Figma-র crow SVG-টা এই নতুন geometry দিয়ে বদলাতে হবে — সেটা
  parent করবেন, এই agent Figma file ছোঁয়নি।
