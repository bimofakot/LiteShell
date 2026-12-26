# Berkontribusi ke Mashell

Terima kasih sudah tertarik. Mashell sengaja kecil dan ringan, jadi setiap perubahan dinilai dari
manfaatnya dan dampaknya ke RAM, CPU, serta kerumitan.

## Aturan dasar

- Rust, tanpa webview (dilarang Electron, Tauri, WebView2, Chromium, CEF).
- Tampilan dengan Slint (renderer software), sistem dengan crate `windows`.
- Semua pemanggilan Win32 dan `unsafe` tinggal di `src/win/`, dengan komentar alasan keamanan.
- Hanya API yang ada di Windows 10 yang boleh dipakai.
- Jangan menyatakan angka RAM/CPU tanpa mengukurnya (`scripts/measure.ps1`, lihat kolom `Private_MB`).
- Keputusan di [`docs/DECISIONS.md`](docs/DECISIONS.md) tidak diubah diam-diam. Usulkan dulu lewat issue.

Aturan lengkap untuk kontributor (termasuk AI) ada di [`AGENTS.md`](AGENTS.md).

## Menyiapkan lingkungan

1. Pasang Rust (`rustup`) dan Visual Studio Build Tools (*Desktop development with C++*).
2. `git clone https://github.com/bimofakot/Mashell.git`
3. `cargo run --release`

Kode Windows hanya bisa dibuild di Windows. Di Linux/macOS tersedia stub di `src/win/stub.rs`
agar bagian lain bisa dicek dengan `cargo check`.

## Alur kerja

1. Buka issue dulu untuk perubahan besar agar arahnya disepakati.
2. Buat cabang dari `main`: `fix/bar-tombol-keluar`, `feat/dock-pin`, `docs/readme`.
3. Kerjakan dalam langkah kecil yang bisa dijalankan.
4. Pastikan lolos pemeriksaan lokal:
   ```powershell
   cargo fmt --all -- --check
   cargo clippy --all-targets --locked -- -D warnings
   cargo build --release --locked
   ```
5. Perbarui `CHANGELOG.md` dan dokumen di `docs/` yang terdampak.
6. Buka pull request memakai template yang tersedia. CI harus hijau sebelum digabung.

## Pesan commit

Pakai [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) berbahasa Indonesia,
dengan subjek singkat (maks 72 karakter) dan badan 2 sampai 4 baris: apa yang berubah dan kenapa. Rincian panjang dan cara uji masuk ke deskripsi PR.

```
tipe(lingkup): ringkasan satu baris yang jelas

Badan pesan: apa yang berubah, kenapa perlu, dan cara mengujinya.
Sebut juga batasan atau hal yang sengaja ditunda.
```

Tipe: `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore`.
Lingkup contoh: `bar`, `launcher`, `dock`, `win`, `build`, `ci`, `docs`.

## Versi dan rilis

- Versi mengikuti Semantic Versioning. Selama 0.x kita tidak buru-buru naik: perbaikan dan penambahan kecil
  menaikkan PATCH (`0.1.x`), MINOR (`0.x.0`) hanya untuk kemampuan besar yang sudah utuh dan stabil.
  Detailnya di bagian atas [`CHANGELOG.md`](CHANGELOG.md).
- Catat tiap perubahan di bagian `[Belum dirilis]` pada `CHANGELOG.md`.
- Merilis: naikkan `version` di `Cargo.toml`, jalankan `cargo check` (agar `Cargo.lock` ikut), pindahkan catatan ke
  bagian versi baru, lalu gabungkan ke `main`. Workflow **Release** membuat tag `vX.Y.Z` dan GitHub Release
  otomatis dari artefak CI yang lulus sebagai rilis stabil (Latest).

## Melaporkan bug atau mengusulkan fitur

Gunakan template issue. Untuk bug, sertakan versi Mashell, hasil `winver`, dan isi log
(`%LOCALAPPDATA%\Mashell\mashell.log`).

## Perilaku

Lihat [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).
