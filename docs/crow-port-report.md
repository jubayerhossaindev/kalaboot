# কাকের লোগো port রিপোর্ট — Figma outline → GDI `draw_crow`

**কাজ:** Figma-র `#crow-shape` outline-টা app-এর `draw_crow_inner`-এ port করা, যাতে app আর Figma হুবহু same-to-same হয়।
**বদলানো file:** শুধু `crates/kalaboot-windows/src/app.rs` (`draw_crow_inner`, +129/−145 লাইন)। Figma file ছোঁয়া হয়নি। **Commit/push করা হয়নি।**

## ১. Figma outline থেকে কী coordinate নেওয়া হয়েছে

Source: `~/workspace/ts-spaces/kalaboot-figma-ui/index.html`-এর `#crow-shape` def (শুধু পড়া হয়েছে)। viewBox `0 0 56 26`, ডানদিকে মুখ করা বসা কাক।

**Silhouette path** (একটাই বন্ধ Bézier path, box coordinate):

```
M53.6 9.8 C51.8 7 49.6 5.2 47 4.2 45.6 2.4 43.2 1.4 40.8 1.8
38 2.3 35.9 4.3 34.9 6.8 28.4 8.6 21.4 11.2 16 13.6 11 15.4 6 16.8 2 17.9
1.3 19.8 2.2 21.8 4.2 22.9 8.4 21.6 12.8 20.1 16.4 18.8 19.8 21.2 24 22.4
28.8 22.2 34.6 22 39.4 19.8 42.2 16.4 44.2 14.2 45 12.2 44.8 10.8
47.8 10.9 50.9 10.5 53.6 9.8Z
```

**অন্য element-গুলো** (সব box coordinate):

| Element | Figma geometry |
|---|---|
| পা (২টা) | লাইন `(28.5,21.6)→(28.1,24.9)` ও `(34,21.6)→(33.6,24.9)`, stroke 1.5 |
| পা (প্রতি পায়ে ৩টা আঙুল) | `(28.1,24.9)` থেকে `(26.2,25.6)`, `(27.9,25.8)`, `(29.7,25.6)`; `(33.6,24.9)` থেকে `(31.7,25.6)`, `(33.4,25.8)`, `(35.2,25.6)`; stroke 1.1 |
| ডানার seam | পাতলা crescent `M34.8 10 C28.8 12.6 23.2 15.2 19.2 17 C23.8 15.2 29.4 13 34.5 11.2Z`, background রঙে fill |
| লেজের রেখা | `M2.6 20.2 C6 19.6 9.5 19 12.5 18.4`, background রঙ, stroke 0.6 |
| ঠোঁটের রেখা (mouth line) | `M53 9.9 C50.2 10.2 47.8 10.3 46 10.2`, background রঙ, stroke 0.55 |
| চোখ | circle কেন্দ্র `(44.2,5.9)`, r 0.9, background রঙে fill |

## ২. GDI-তে কীভাবে port করা হয়েছে

- **রূপান্তর:** box coordinate → window coordinate: `+12` (x), `+8` (y)। অর্থাৎ কাকের frame window-তে `x 12..68, y 8..34` (আগের মতোই), title `x=78` থেকে — position/size বদলায়নি।
- **Silhouette:** ১১টা cubic Bézier-এর প্রতিটা `t = 0.25/0.5/0.75/1.0`-তে sample করে **৪৫-point polygon** (integer-এ round করা, পরপর একই point বাদ দেওয়া)। GDI `Polygon` দিয়ে আঁকা, logo রঙে।
- **পা:** 2 px pen-এ (SVG stroke 1.5-এর সবচেয়ে কাছের integer) লাইন, logo রঙে। **আঙুল:** 1 px pen-এ ৩টা করে ছোট লাইন।
- **ডানার seam:** উপরের ও নিচের curve sample করে **৯-point polygon**, background রঙে fill (background pen select করে, যাতে logo রঙের outline না পড়ে)।
- **লেজের রেখা ও ঠোঁটের রেখা:** background রঙের 1 px polyline (প্রতিটা ৫ point)।
- **চোখ:** background রঙের ellipse `(55,13)-(57,15)` (2×2 px), যাতে hole-এর মতো দেখায়।
- **GDI cleanup:** আগের code-এ eye brush select করা অবস্থায় `DeleteObject` করা হতো (selected object delete করলে Win32-এ fail করে — brush leak)। নতুন code-এ প্রতিটা object delete করার আগে আগের object select করে নেওয়া হয়েছে।

আগের আকৃতি (18-point teardrop body + fan tail, commit `6cf77c2`) পুরোপুরি সরিয়ে Figma-র outline বসানো হয়েছে — আর কোনো অংশে পুরনো geometry নেই। অন্য কোনো geometry/theme/behavior বদলানো হয়নি, কোনো code মোছা হয়নি, নতুন `#[allow(dead_code)]` নেই।

## ৩. Render যাচাই (PIL, GDI-র মতোই integer coordinate)

নতুন coordinate-গুলো PIL দিয়ে render করে দেখা হয়েছে (silhouette + seam + লাইন + চোখ + পা/আঙুল, দুই theme-এ):

| Scale | ফল |
|---|---|
| 1× (56×26) | ছোট, তবু মাথা/ঠোঁট/লেজ/পা দেখা যায় — পাখি পড়া যায়, মাছ/হাঁস নয় |
| 2× | স্পষ্ট কাক — উঁচু মাথা, ঠোঁট, ঢালু পিঠ, লম্বা wedge লেজ, পা |
| 3× | স্পষ্ট perched crow — চোখ, mouth line, ডানার seam, লেজের রেখা, আঙুল-সহ সব detail |
| 3× float ("ideal", round না-করা) | integer সংস্করণের সঙ্গে প্রায় হুবহু এক — rounding-এ outline বদলায়নি |
| White mode (কালো কাক, সাদা পটভূমি) | 1×-এও পড়া যায়, background রঙের detail-গুলো ঠিকমতো কাজ করে |

## ৪. Test / lint যাচাই

- `cargo fmt --all -- --check` — পাস
- Linux clippy (`kalaboot-windows`) — **0 warning/error**
- Windows MSVC clippy — **1 warning**, পরিচিত `rc.exe failed; application manifest NOT embedded` (আগের থেকেই আছে, এই change-এর নয়)
- `cargo test -p kalaboot-windows --bin kalaboot` — **101 passed, 0 failed**
- `cargo test --workspace` — **745 passed, 0 failed**
- Diff: শুধু `draw_crow_inner`-এর ভেতরে, একটাই hunk

## ৫. বাকি

- আসল Windows-এ screenshot-এ নিশ্চিত করা (header-এ কাক কেমন দেখায়, দুই theme-এ)।
- Commit/push parent করবে — এই change CI-তে গেলে নতুন exe-তে Figma-র outline-এর কাক আসবে।
