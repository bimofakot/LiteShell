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
1. Satu jalur kerja, jangan dobel. Prioritas utama adalah project knowledge (sinkronisasi GitHub di Project). Andra selalu
   menyinkronkannya dulu ("Sync now") di akun yang dipakai. Baca AGENTS.md, PROGRESS.md, dan file lain dari sana lebih dulu.
   Jangan menjalankan `git clone` kecuali benar-benar dibutuhkan (misalnya perlu build, uji, atau membuat zip), dan minta izin
   Andra dulu. Baru setelah disetujui boleh clone. Bila sudah ada clone dari sesi yang sama, pakai itu (`git fetch origin`,
   `git reset --hard origin/main`), jangan clone ulang dan jangan membaca file yang sama dari dua tempat.
   Memori chat tidak penting untuk kelangsungan proyek: semua sumber kebenaran ada di repo.
2. Baca file sesuai urutan di atas. Cek `git log origin/main` dan "Prompt sesi berikutnya" di PROGRESS.md supaya tidak mengulang
   pekerjaan yang sudah selesai atau sudah di-merge.
3. Ringkas ke Andra dalam 3-5 kalimat: tahap sekarang, apa yang sudah jalan, apa tugas berikutnya. Lalu langsung mulai.

Selama sesi:
- Kerja bertahap, kecil, dan bisa diuji. Berikan perintah persis untuk menjalankan dan apa yang harus terlihat.
- Karena akun bisa kena limit kapan saja, selesaikan satu potongan utuh dulu sebelum mulai potongan lain.

Akhir sesi (atau saat curiga hampir kena limit):
1. Perbarui `docs/PROGRESS.md` (status, langkah berikutnya, yang perlu diuji Andra, dan blok "Prompt sesi berikutnya") dan
   `CHANGELOG.md`. Catatan sesi yang panjang masuk ke `docs/LOG.md`, bukan PROGRESS.md.
2. Pastikan kode terakhir bisa di-build, atau tandai jelas di PROGRESS.md kalau tidak.
3. Serahkan hasil sesuai bagian 4a.
4. Tulis "Prompt sesi berikutnya" di akhir balasan terakhir (kotak kode siap salin) dan simpan salinan yang sama di PROGRESS.md.
   Isinya harus spesifik, bukan prompt umum: tugas berikutnya, status branch/PR, hasil uji yang ditunggu, keputusan terbuka,
   dan file kunci. Bila sesi berakhir mendadak, blok di PROGRESS.md yang dipakai, jadi perbarui itu lebih dulu.

### 4a. Cara menyerahkan hasil dan alur git

Agent bekerja di sandbox dan TIDAK push ke GitHub. Andra yang menerapkan, menguji di Windows, push, dan merge.

Satu topik = satu branch = satu PR, di-squash merge ke `main`.

Pengecualian (D31): perubahan yang HANYA menyentuh `.md` atau isi `docs/` boleh langsung di-commit dan di-push ke `main` tanpa branch dan PR
(admin repo ada di bypass list ruleset). Agent memberi zip dan blok PowerShell yang berakhir di `git push origin main`. Perubahan di kode,
`.github/workflows/`, atau `scripts/` tetap lewat PR. Nama branch `tipe/topik-singkat` (mis. `feat/dock-ui`).

Isi serah hasil:
- Zip `mashell-<topik>.zip` (`SendUserFile`) berisi HANYA file yang berubah atau baru, path relatif terhadap akar repo, tanpa
  folder pembungkus, tanpa `target/` dan `.git/`. File yang dihapus ditulis di `_hapus.txt` di akar zip (satu path per baris).
- Blok PowerShell 1 (siap tempel), urutannya: sinkron `main`, buat branch, terapkan zip, cek, `git add`, commit lewat here-string,
  push. Bentuk bakunya:

  ````text
  git switch main; git pull --ff-only
  git switch -c fix/contoh
  pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/apply-zip.ps1
  cargo fmt --check; cargo clippy --all-targets; cargo test
  git add <file satu per satu>
  @"
  fix(bar): ringkasan satu baris

  Badan singkat bila perlu.
  "@ | git commit -F -
  git push -u origin HEAD
  ````

  Tulis uji manual yang harus dilakukan Andra SEBELUM `git push`, sebagai langkah terpisah bila perlu menunggu hasil.
  Sebelum setiap `cargo run --release` di blok PowerShell, jalankan `cargo clean -p mashell` (permintaan Andra, 27 Des 2026).
  Bila zip lebih dari satu, beri nama tiap zip dan tulis `apply-zip.ps1 -Zip "$env:USERPROFILE\Downloads\<nama>.zip"` sesuai urutan eksekusi.
  Kenaikan versi dikerjakan agent sendiri sesuai aturan 5b (Cargo.toml, Cargo.lock lewat `cargo check`, CHANGELOG) di commit terpisah dalam PR.
- Judul dan deskripsi PR (D32): ditulis di chat dalam satu blok teks (```text), mengikuti `.github/pull_request_template.md`
  (Ringkasan, Jenis perubahan, Cara menguji, Daftar periksa). Baris pertama blok = judul PR, sisanya = deskripsi. Tanpa `Set-Clipboard`.
  Judul PR = baris subjek commit (itu yang jadi subjek hasil squash). Bila PR bertambah isinya (mis. perbaikan setelah CI merah),
  beri blok yang sudah diperbarui, jangan biarkan basi.
- Blok PowerShell 3 (setelah CI hijau dan Andra menekan Squash and merge): bersihkan dan sinkron.

  ````text
  git switch main; git pull --ff-only
  git branch -D fix/contoh
  git fetch --prune
  ````

  Cabang di GitHub terhapus otomatis (pengaturan repo). `-D` dipakai karena squash membuat riwayat berbeda.
- Satu PR boleh berisi beberapa commit yang masing-masing satu maksud (mis. kode, docs, naik versi), karena squash merge menjadikannya satu. Perubahan docs tidak perlu PR terpisah bila ada perubahan kode di topik yang sama. Commit tambahan setelah CI merah memakai pesan satu baris.
- Merge hanya lewat Squash and merge setelah job `CI OK` hijau.
- Hanya sebut hasil `cargo fmt`, `clippy`, dan `test` yang benar-benar dijalankan. Kode `src/win/*` tidak bisa dibuild di sandbox
  Linux (target Windows tidak bisa dipasang karena jaringan dibatasi), jadi nyatakan terus terang bahwa bagian itu belum
  teruji sampai Andra mencobanya.
- "Selesai" berarti: `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` bersih di Linux untuk bagian yang bisa
  dicek, PROGRESS.md dan CHANGELOG.md diperbarui, serta zip, blok PowerShell, dan prompt sesi berikutnya sudah diserahkan.

## 5. Gaya commit

Conventional Commits, bahasa Indonesia, ringkas tapi lengkap. Panjangnya mengikuti besarnya perubahan.

```
tipe(lingkup): ringkasan imperatif, huruf kecil, tanpa titik, maksimal 72 karakter

Badan (dibungkus di 72 karakter), hanya bila perlu: apa yang berubah dan KENAPA, pendekatan
bila ada alternatif, cara menguji, batasan atau hal yang ditunda. Satu paragraf per gagasan.

Refs: #123
BREAKING CHANGE: hanya bila format config atau perilaku lama berubah
```

- Perubahan kecil: subjek saja atau subjek + 1-2 kalimat. Perubahan besar atau berisiko: badan panjang dibolehkan, tapi padat.
- Tipe: `feat`, `fix`, `refactor`, `docs`, `chore`, `perf`, `test`, `ci`, `build`. Lingkup contoh: `bar`, `launcher`, `dock`, `win`, `config`, `build`, `docs`.
- Satu commit satu maksud. Jangan tulis "update" atau "fix bug" tanpa konteks. Tulis tanpa mengandalkan konteks chat.
- Pesan commit (D32): subjek singkat dan standar (maks 72 karakter), badan 2 sampai 4 baris berisi apa yang berubah dan KENAPA, cukup agar
  pembaca riwayat (Andra, senior, tim) paham tanpa membuka diff. Detail panjang taruh di deskripsi PR, bukan di commit.
- DILARANG ada trailer atribusi alat apa pun (`Co-Authored-By`, link sesi, baris "Generated with") di commit dan deskripsi PR.
  Jangan menyebut nama model atau produk AI; bila perlu merujuk, tulis "agent".

## 5b. Versi, catatan perubahan, dan rilis

- Versi ada di `Cargo.toml` (Semantic Versioning). **Jangan buru-buru menaikkan MINOR (`0.x.0`).** Perbaikan dan penambahan kecil menaikkan PATCH (`0.1.x`). MINOR hanya untuk kemampuan besar yang utuh dan stabil, atau perubahan yang memutus perilaku lama. `1.0.0` bila sudah stabil. Tabel lengkap ada di atas `CHANGELOG.md`.
- Setiap perubahan dicatat di `CHANGELOG.md` (bagian `[Belum dirilis]` dulu). Perbarui bersamaan dengan commit.
- Merilis: naikkan versi di `Cargo.toml` (di dalam PR sebelum di-merge), jalankan `cargo check` agar `Cargo.lock` ikut, pindahkan catatan ke bagian versi baru di `CHANGELOG.md`, commit di branch, PR, lalu squash merge ke `main`. Setelah CI di `main` lulus, workflow `release.yml` membuat tag `vX.Y.Z` dan GitHub Release stabil otomatis dari artefak CI. Jangan membuat tag manual.
- Pindah sesi/akun: lihat `docs/PANDUAN-ANDRA.md` (agent baru cukup membaca `AGENTS.md` dan `docs/PROGRESS.md`).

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
