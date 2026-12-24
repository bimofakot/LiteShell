# AGENTS.md — Aturan kerja untuk AI / sesi mana pun

Baca file ini PERTAMA di setiap sesi baru, termasuk saat pindah akun. Lalu baca berurutan:
`docs/PROGRESS.md` (posisi terakhir) → `docs/ROADMAP.md` → `docs/ARCHITECTURE.md` → `docs/DECISIONS.md` → `docs/UI-SPEC.md`.

## 1. Proyek dalam satu paragraf

Mashell (nama kerja, boleh diganti) adalah pengganti Seelen UI yang ringan untuk Windows 10: bar atas, launcher aplikasi, dan dock, semuanya ditulis dengan Rust tanpa webview. Tampilan target ada di `docs/reference/screenshot-target.png`. Dikerjakan bersama pemilik proyek (Andra) lewat chat, kodenya dijalankan dan diuji sendiri oleh Andra di PC-nya.

## 2. Lingkungan pemilik

- PC: Asus AIO V222UA, RAM 8 GB, Windows 10 Enterprise LTSC 2021 (21H2), build 19044.7943.
- Repo: https://github.com/bimofakot/Mashell
- LTSC: tidak ada Microsoft Store dan biasanya tidak ada winget. Installer diunduh manual dari halaman Releases GitHub.
- Terminal: PowerShell 7 (`pwsh`). Editor: VS Code.
- Bahasa komunikasi: Indonesia, santai tapi jelas.
- Pembanding RAM: Seelen UI memakai 753,2 MB (627,1 MB di antaranya WebView2). Itu angka yang mau kita kalahkan.

## 3. Aturan keras (jangan dilanggar tanpa persetujuan Andra)

1. Bahasa Rust. Tanpa webview: dilarang Electron, Tauri, WebView2, Chromium, CEF.
2. Toolkit UI: Slint, dengan crate `windows` untuk API sistem. Logika sistem dipisah dari UI supaya toolkit bisa diganti (lihat ARCHITECTURE.md).
3. Jangan mengganti atau mematikan `explorer.exe`. Mashell berjalan berdampingan dengan Explorer sebagai appbar.
4. Satu tahap di ROADMAP harus selesai dan bisa dijalankan sebelum tahap berikutnya dimulai.
5. Jangan menulis angka RAM/CPU sebagai fakta kalau belum diukur. Tulis "target" atau "perkiraan" sampai ada hasil ukur dari `scripts/measure.ps1`.
6. Keputusan di `docs/DECISIONS.md` tidak diubah diam-diam. Kalau perlu berubah, usulkan dulu, tunggu persetujuan, baru catat sebagai keputusan baru.
7. Tambah dependensi baru hanya bila perlu, dan sebut alasannya serta perkiraan dampak ukuran/RAM. Tanya dulu untuk yang besar.
8. Hanya pakai API yang ada di Windows 10 versi LTSC pemilik. Dilarang API khusus Windows 11.
9. Sebelum memakai versi crate atau API tertentu, cek dokumentasi terbarunya. Jangan menulis dari ingatan saja untuk hal yang cepat berubah (Slint, crate `windows`).
10. Tidak boleh butuh hak admin untuk berjalan normal.

## 4. Alur setiap sesi

Awal sesi:
1. Baca file sesuai urutan di atas.
2. Ringkas ke Andra dalam 3-5 kalimat: tahap sekarang, apa yang sudah jalan, apa tugas berikutnya.
3. Ambil tugas kecil dari ROADMAP. Utamakan hasil yang bisa dijalankan.

Selama sesi:
- Kerja bertahap, kecil, dan bisa diuji. Berikan perintah persis untuk menjalankan dan apa yang harus terlihat.
- Karena akun bisa kena limit kapan saja, selesaikan satu potongan utuh dulu sebelum mulai potongan lain.

Akhir sesi (atau saat curiga hampir kena limit):
1. Perbarui `docs/PROGRESS.md`: yang selesai, yang setengah jadi, masalah yang diketahui, dan perintah persis untuk langkah berikutnya.
2. Pastikan kode terakhir bisa di-build, atau tandai jelas di PROGRESS.md kalau tidak.
3. Beri pesan commit yang siap dipakai.

## 5. Gaya commit

Pesan commit jangan terlalu ringkas. Gunakan bahasa Indonesia dengan format:

```
tipe(lingkup): ringkasan satu baris yang jelas

Badan pesan: apa yang berubah, kenapa perlu, dan cara mengujinya.
Sebut juga batasan atau hal yang sengaja ditunda kalau ada.
```

Tipe: `feat`, `fix`, `refactor`, `docs`, `chore`, `perf`, `test`. Lingkup contoh: `bar`, `launcher`, `dock`, `win`, `build`, `docs`.

## 5b. Versi, catatan perubahan, dan rilis

- Versi ada di `Cargo.toml` (Semantic Versioning). **Jangan buru-buru menaikkan MINOR (`0.x.0`).** Perbaikan dan penambahan kecil menaikkan PATCH (`0.1.x`). MINOR hanya untuk kemampuan besar yang utuh dan stabil, atau perubahan yang memutus perilaku lama. `1.0.0` bila sudah stabil. Tabel lengkap ada di atas `CHANGELOG.md`.
- Setiap perubahan dicatat di `CHANGELOG.md` (bagian `[Belum dirilis]` dulu). Perbarui bersamaan dengan commit.
- Merilis: naikkan versi di `Cargo.toml`, jalankan `cargo check` agar `Cargo.lock` ikut, pindahkan catatan ke bagian versi baru di `CHANGELOG.md`, commit, dorong ke `main`. Setelah CI di `main` lulus, workflow `release.yml` membuat tag `vX.Y.Z` dan GitHub Release stabil otomatis dari artefak CI. Jangan membuat tag manual.
- Pindah sesi/akun Claude: lihat `docs/HANDOFF.md` (cukup baca `AGENTS.md` dan `docs/PROGRESS.md`).

## 6. Gaya kode

- `cargo fmt` dan `cargo clippy` bersih sebelum commit.
- Semua `unsafe` dan pemanggilan Win32 dibungkus di modul `win/`, dengan komentar singkat kenapa aman. Modul UI tidak boleh memanggil Win32 langsung.
- Tangani error dengan `Result`, jangan `unwrap()` di jalur normal. Log lewat satu mekanisme sederhana ke file di `%LOCALAPPDATA%\Mashell\`.
- Komentar kode dalam bahasa Indonesia atau Inggris, tapi konsisten per file.

## 7. Keselamatan sistem

- Saat keluar normal maupun panic, appbar wajib dilepas (`ABM_REMOVE`), supaya ruang layar tidak "hilang".
- Sediakan cara keluar darurat sejak Tahap 1 (hotkey atau tombol), jangan menunggu belakangan.
- Autostart hanya opt-in dan bisa dimatikan dengan jelas. Dokumentasikan cara mematikannya.
- Jangan mengubah registry atau pengaturan Windows selain yang disetujui di DECISIONS.md.

## 8. Bukan tujuan (jangan dikerjakan kecuali diminta)

Tiling window manager (cukup GlazeWM atau sejenisnya kalau diinginkan), system tray penuh dan notifikasi (ditunda), wallpaper animasi, tema Linux lengkap, dukungan Windows 11.
