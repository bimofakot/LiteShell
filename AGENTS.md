# AGENTS.md — Aturan kerja untuk AI / sesi mana pun

Baca file ini PERTAMA di setiap sesi baru, termasuk saat pindah akun. Lalu baca berurutan:
`docs/PROGRESS.md` (posisi terakhir) → `docs/ROADMAP.md` → `docs/ARCHITECTURE.md` → `docs/DECISIONS.md` → `docs/UI-SPEC.md`.
`docs/LOG.md` (arsip sesi lama) dan `docs/PANDUAN-ANDRA.md` (catatan untuk Andra) dibaca hanya bila perlu.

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
1. Perbarui `docs/PROGRESS.md` (status, langkah berikutnya, yang perlu diuji Andra) dan `CHANGELOG.md`.
   Catatan sesi yang panjang masuk ke `docs/LOG.md`, bukan PROGRESS.md.
2. Pastikan kode terakhir bisa di-build, atau tandai jelas di PROGRESS.md kalau tidak.
3. Serahkan hasil sesuai bagian 4a.

### 4a. Cara menyerahkan hasil

Agent bekerja di sandbox dan TIDAK push ke GitHub. Andra yang menerapkan, menguji di Windows, commit, dan push.

- Kirim satu zip bernama `mashell-<topik>.zip` (`SendUserFile`) berisi HANYA file yang berubah atau baru, dengan path
  relatif terhadap akar repo dan tanpa folder pembungkus. Jangan sertakan `target/`, `.git/`, atau file yang tidak berubah.
- File yang dihapus atau dipindah ditulis di `_hapus.txt` di akar zip (satu path relatif per baris). Skrip
  `scripts/apply-zip.ps1` menghapusnya lewat `git rm` dan membuang `_hapus.txt` itu sendiri.
- Andra menerapkan zip dengan satu perintah: `pwsh scripts/apply-zip.ps1` (mengekstrak ke folder sementara, menyalin ke repo,
  lalu menghapus zip dan folder sementara). Jangan menyuruh Andra mengekstrak manual.
- Di chat, tulis: daftar file (baru/diubah/dihapus), perintah uji persis, apa yang harus terlihat, lalu pesan commit
  dalam blok kode yang siap disalin. Bila perubahannya lebih dari satu topik, buat beberapa commit dan sebutkan
  file mana masuk commit mana.
- Hanya sebut hasil `cargo fmt`, `clippy`, dan `test` yang benar-benar dijalankan. Kode `src/win/*` tidak bisa
  dibuild di sandbox Linux (target Windows tidak bisa dipasang karena jaringan dibatasi), jadi nyatakan terus terang
  bahwa bagian itu belum teruji sampai Andra mencobanya.
- "Selesai" berarti: `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` bersih di Linux untuk bagian yang
  bisa dicek, PROGRESS.md dan CHANGELOG.md diperbarui, dan zip serta pesan commit sudah diserahkan.

## 5. Gaya commit

Mengikuti Conventional Commits dan kebiasaan baik GitHub. Bahasa Indonesia.

```
tipe(lingkup): ringkasan imperatif, huruf kecil, tanpa titik, maksimal 72 karakter

Badan (dibungkus di 72 karakter): apa yang berubah dan KENAPA (bukan sekadar daftar file),
pendekatan yang dipilih bila ada alternatif, dan cara mengujinya. Satu paragraf per gagasan.
Sebut batasan atau hal yang sengaja ditunda.

Refs: #123
BREAKING CHANGE: hanya bila format config atau perilaku lama berubah
```

- Tipe: `feat`, `fix`, `refactor`, `docs`, `chore`, `perf`, `test`, `ci`, `build`. Lingkup contoh: `bar`, `launcher`, `dock`, `win`, `config`, `build`, `docs`.
- Satu commit satu maksud. Jangan campur perubahan kode dan dokumen tak terkait. Jangan tulis "update" atau "fix bug" tanpa konteks.
- Badan boleh dilewati hanya untuk perubahan sepele (typo, format). Selain itu badan wajib, tetapi singkat dan padat.
- Subjek dan badan dibaca orang lain di `git log`, jadi tulis tanpa mengandalkan konteks chat.
- DILARANG ada baris `Co-Authored-By`, `Claude-Session`, atau atribusi alat lain di commit dan deskripsi PR. Jangan menyebut
  nama model atau produk AI di pesan commit; bila perlu merujuk, tulis "agent".

## 5b. Versi, catatan perubahan, dan rilis

- Versi ada di `Cargo.toml` (Semantic Versioning). **Jangan buru-buru menaikkan MINOR (`0.x.0`).** Perbaikan dan penambahan kecil menaikkan PATCH (`0.1.x`). MINOR hanya untuk kemampuan besar yang utuh dan stabil, atau perubahan yang memutus perilaku lama. `1.0.0` bila sudah stabil. Tabel lengkap ada di atas `CHANGELOG.md`.
- Setiap perubahan dicatat di `CHANGELOG.md` (bagian `[Belum dirilis]` dulu). Perbarui bersamaan dengan commit.
- Merilis: naikkan versi di `Cargo.toml`, jalankan `cargo check` agar `Cargo.lock` ikut, pindahkan catatan ke bagian versi baru di `CHANGELOG.md`, commit, dorong ke `main`. Setelah CI di `main` lulus, workflow `release.yml` membuat tag `vX.Y.Z` dan GitHub Release stabil otomatis dari artefak CI. Jangan membuat tag manual.
- Pindah sesi/akun Claude: lihat `docs/PANDUAN-ANDRA.md` (Claude baru cukup membaca `AGENTS.md` dan `docs/PROGRESS.md`).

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
