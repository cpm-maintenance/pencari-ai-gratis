# Third-Party Notices — Pencari AI Gratis

Pencari AI Gratis sendiri berlisensi MIT (lihat [LICENSE](LICENSE)).
Komponen dan data pihak ketiga berikut dipakai dalam build Windows
dan tetap berlisensi menurut lisensi masing-masing. Versi persis
terkunci di `Cargo.lock`; teks lisensi lengkap tiap crate tersedia di
https://crates.io/crates/<nama> dan di dalam paket crate-nya.

## Data katalog provider (snapshot)

`src/snapshot.json` adalah salinan `index.json` dari proyek
**mvalentsev/awesome-free-ai-coding**
(https://github.com/mvalentsev/awesome-free-ai-coding), yang juga
diambil live oleh aplikasi dari
https://mvalentsev.github.io/awesome-free-ai-coding/index.json.
Snapshot dibundel agar build CI reproducible, test snapshot lulus,
dan aplikasi punya fallback offline pertama-jalan.

Proyek upstream berlisensi **MIT**. Redistribusi snapshot wajib
menyertakan teks lisensi MIT beserta copyright notice upstream.

Teks lisensi upstream persis dari file `LICENSE` repo tersebut
(diverifikasi 2026-12-31):

```
MIT License

Copyright (c) 2026 Mikhail Valentsev

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Dependensi langsung

| Crate | Versi | Lisensi |
| --- | --- | --- |
| serde | 1.0.230 | MIT OR Apache-2.0 |
| serde_json | 1.0.158 | MIT OR Apache-2.0 |
| ureq | 2.12.1 | MIT OR Apache-2.0 |
| tao (Windows) | 0.38.0 | Apache-2.0 |
| wry (Windows) | 0.58.2 | Apache-2.0 OR MIT |
| raw-window-handle (Windows) | 0.6.2 | MIT OR Apache-2.0 OR Zlib |
| windows-sys (Windows) | 0.59.0 | MIT OR Apache-2.0 |
| embed-resource (build) | 3.0.12 | MIT |

## WebView2 (Microsoft)

WebView2LoaderStatic — © Microsoft, didistribusikan melalui crate
`webview2-com-sys` (MIT) dan ter-link statis ke EXE; runtime
Microsoft Edge WebView2 adalah komponen sistem pengguna dan tidak
dibundel dalam paket ini.

## Komponen transitif yang patut disebut

- **ring** — Apache-2.0 AND ISC (termasuk kode turunan BoringSSL).
- **rustls** — Apache-2.0 OR ISC OR MIT.
- **webpki-roots** — CDLA-Permissive-2.0 (data root CA Mozilla).
- **Data ICU/unicode** (crate `icu_*`/`unicode-*`) — Unicode-3.0;
  `unicode-ident` — (MIT OR Apache-2.0) AND Unicode-3.0.
- Dependensi transitif lain yang masuk build Windows berlisensi
  permisif (MIT, Apache-2.0, ISC, Zlib, Unlicense, BSD-3-Clause,
  CC0-1.0 sebagai pilihan). Crate MPL-2.0 jalur Linux GTK/WebKitGTK
  (`cssparser`, `selectors`, dll.) hanya entri `Cargo.lock` untuk
  target non-Windows dan tidak ter-compile ke EXE Windows; bila suatu
  hari build Linux dibuat, crate itu harus masuk notices ini.
