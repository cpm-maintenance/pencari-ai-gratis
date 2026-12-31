# Pencari AI Gratis untuk Windows

**Author: ADHYNFP**

Radar provider AI gratis dengan inject satu klik ke **NFPRouter**:
cari provider dan model gratis, baca limit serta peringatannya, lalu
tambahkan ke NFPRouter tanpa menyalin Base URL dan ID model manual.

> **Status:** persiapan rilis publik. EXE saat ini **belum
> ditandatangani** (code signing); penandatanganan lewat SignPath
> Foundation sedang dipersiapkan dan menunggu persetujuan
> SignPath. Sampai itu aktif, Windows SmartScreen mungkin
> menampilkan peringatan saat pertama dijalankan (lihat di bawah).
> Repo publik: https://github.com/cpm-maintenance/pencari-ai-gratis;
> halaman unduhan: https://github.com/cpm-maintenance/pencari-ai-gratis/releases.

## English summary

Pencari AI Gratis ("Free AI Finder") is a Windows app by ADHYNFP that
browses a public catalog of free AI providers (data from the
MIT-licensed mvalentsev/awesome-free-ai-coding project) and can add a
chosen provider to the companion local router NFPRouter with one
click. The app never asks for, stores, or displays provider API keys:
the key is entered only in NFPRouter's own dashboard after a
confirmation dialog there. Provider data is fetched from the upstream
`index.json`; inject requests go to the local NFPRouter endpoint
(`127.0.0.1:20128`) protected by NFPRouter's local token. See the
Indonesian text below for full details, privacy, and uninstall
instructions.

## Fitur

- Katalog provider AI gratis: pencarian, chip filter, menu Beranda /
  Favorit / Baru, tema Light/Night.
- Detail tiap provider: model gratis, limit, peringatan
  kartu/trial/training, dan tanggal terverifikasi.
- **Tambah ke NFPRouter** satu klik untuk provider yang datanya
  mencantumkan Base URL OpenAI/Anthropic-compatible beserta ID model;
  provider lain tampil nonaktif dengan alasannya — tidak ada
  URL/model karangan.
- Cache offline + snapshot data terbundel di EXE sebagai fallback
  pertama-jalan tanpa internet.
- Tanpa installer: satu EXE portabel (memakai Microsoft Edge
  WebView2 Runtime di sistem pengguna).

## Cara pakai (berpasangan dengan NFPRouter)

1. Jalankan **NFPRouter** dulu. Klik ikon tray-nya untuk membuka
   dashboard, pastikan layanannya aktif di `127.0.0.1:20128`.
2. Jalankan **PencariAIGratis.exe**. Status di kanan atas harus
   menunjukkan **"NFPRouter terhubung"**. Kalau belum, buka menu
   **Pengaturan** di aplikasi ini untuk panduan dan tombol cek lagi.
3. Cari provider, klik kartu untuk melihat detailnya.
4. Pada provider yang bertanda **"Bisa ke NFPRouter"**, pilih model
   lalu tekan **Tambah ke NFPRouter**, periksa ringkasannya, tekan
   **Kirim ke NFPRouter**.
5. Buka dashboard NFPRouter dari ikon tray. Di sana muncul dialog
   konfirmasi berisi nama, Base URL, dan model yang sudah terisi.
   Isi API key provider bila diminta, lalu konfirmasi. Provider baru
   tersimpan sesudah konfirmasi itu — tidak pernah tersimpan otomatis.
6. Di agent kamu (Claude Code, OpenCode, dll yang sudah dihubungkan ke
   NFPRouter), pakai model `auto`.

Tanpa NFPRouter berjalan, pencarian dan detail tetap bisa dipakai;
tombol inject tidak bisa menyelesaikan penambahan provider.

### Peringatan SmartScreen (EXE belum ditandatangani)

EXE ini belum ditandatangani (code signing), jadi Windows SmartScreen
mungkin menampilkan peringatan saat pertama dijalankan. Bila kamu
yakin file ini dari sumber yang benar: klik **More info**, lalu
**Run anyway**.

Aplikasi ini memakai Microsoft Edge WebView2 Runtime yang umumnya
sudah terpasang di Windows 10/11. Kalau jendela gagal dibuka, pasang
WebView2 Runtime dari situs Microsoft lalu coba lagi.

## Data

- Data diambil live dari
  `https://mvalentsev.github.io/awesome-free-ai-coding/index.json`
  saat aplikasi dibuka dan saat tombol **Refresh data** ditekan.
  Sumber data: proyek
  [mvalentsev/awesome-free-ai-coding](https://github.com/mvalentsev/awesome-free-ai-coding)
  (lisensi MIT; atribusi lengkap di
  [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)). Snapshot salinan
  data itu terbundel di `src/snapshot.json` dan di dalam EXE sebagai
  fallback offline.
- Cache offline, favorit, tema, dan daftar provider yang sudah
  ditambahkan tersimpan di `%APPDATA%\PencariAIGratis\`
  (`cache.json` dan `state.json`).
- Status gratis di data sumber campuran: free tier permanen, trial,
  dan kredit sekali pakai; sebagian masih provisional dan sebagian
  bisa memakai kirimanmu untuk training. Selalu baca limit dan
  peringatan tiap provider sebelum daftar. Menampilkan katalog bukan
  endorsement; limit bisa berubah sewaktu-waktu.

## Keamanan dan privasi

- **Tidak menyimpan API key.** Aplikasi ini tidak pernah meminta,
  menyimpan, atau menampilkan API key provider. API key hanya diisi
  di dashboard NFPRouter.
- **Inject lokal terproteksi token.** Permintaan inject dikirim lokal
  ke `127.0.0.1:20128` dan terproteksi token milik NFPRouter di
  `%APPDATA%\NFPRouter\inject-token.txt`. Jangan bagikan file token
  itu ke siapa pun. Provider tidak pernah tersimpan otomatis: selalu
  ada dialog konfirmasi di NFPRouter.
- **Jaringan yang dipakai hanya:** mengambil `index.json` upstream di
  atas, komunikasi lokal ke NFPRouter, dan membuka halaman provider
  di browser saat kamu mengklik tombolnya. Tidak ada telemetri ke
  server penulis. Tampilan tidak memuat font/script dari internet.

## Uninstall

Tidak ada installer, jadi uninstall cukup:

1. Tutup aplikasi Pencari AI Gratis.
2. Hapus file `PencariAIGratis.exe`.
3. Hapus folder `%APPDATA%\PencariAIGratis\` (cache, favorit, state).

## Build dari source

Prasyarat: Rust stable + MSVC Build Tools di Windows.

Ikon disimpan sebagai base64 teks di `assets/icon.ico.b64` agar
repo bebas binary; decode dulu ke `icon.ico` di root (path yang
dibaca `app.rc`), sama seperti langkah di workflow CI:

```powershell
$b64 = (Get-Content assets/icon.ico.b64 -Raw) -replace '\s', ''
[IO.File]::WriteAllBytes('icon.ico', [Convert]::FromBase64String($b64))
cargo test --locked
cargo build --release --locked
# hasil: target\release\PencariAIGratis.exe
```

Rilis resmi dibangun di GitHub Actions (`windows-latest`,
`.github/workflows/release.yml`) dari source di repo ini.

## Lisensi

MIT — lihat [LICENSE](LICENSE). Ikon Pencari AI Gratis termasuk dalam
lisensi MIT proyek ini. Data katalog dan dependensi pihak ketiga:
lihat [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Disclaimer

Pencari AI Gratis adalah proyek pribadi ADHYNFP dan **tidak
berafiliasi, tidak didukung, dan tidak di-endorse** oleh provider AI,
pembuat agent, atau proyek data upstream mana pun yang disebut di
dokumen ini. Nama produk pihak ketiga disebut hanya untuk menjelaskan
kompatibilitas dan sumber data. Kamu bertanggung jawab atas akun dan
kepatuhanmu pada ketentuan layanan provider yang kamu pakai.

## About

Pencari AI Gratis — Author **ADHYNFP**.

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org)

Catatan status: penandatanganan SignPath untuk proyek ini sedang
dipersiapkan dan belum aktif; teks di atas adalah kebijakan yang
berlaku begitu proyek diterima dan rilis bertanda tangan diterbitkan.

Team roles:

- Authors: [ADHYNFP](https://github.com/cpm-maintenance) <!-- link profil pemilik -->
- Reviewers: [ADHYNFP](https://github.com/cpm-maintenance) <!-- link profil pemilik -->
- Approvers: [ADHYNFP](https://github.com/cpm-maintenance) <!-- link profil pemilik -->

Privacy policy: This program will not transfer any information to
other networked systems unless specifically requested by the user or
the person installing or operating it. (Rinciannya di bagian
"Keamanan dan privasi" di atas: aplikasi mengambil katalog publik
upstream dan berkomunikasi lokal dengan NFPRouter; tidak ada API key
yang diminta atau disimpan.)
