# PROGRESS.md — Posisi terakhir

Perbarui file ini di akhir SETIAP sesi. Entri terbaru di atas.

## Status sekarang

- Tahap 1 (bar atas): LULUS UJI di PC Andra, 24 Des 2026.
- Tahap 2 (launcher): LULUS UJI putaran 2, 24 Des 2026. Versi **0.1.0** (bar + launcher, versi tidak diburu, lihat D21). Sisa kecil: tanda × sudah digeser ke tengah, menunggu konfirmasi visual Andra.
- Infrastruktur repo (CI, rilis otomatis, template, LICENSE, SECURITY, CONTRIBUTING) ditulis 24 Des 2026, belum pernah berjalan di GitHub. Dorongan pertama yang menyentuh `Cargo.toml` akan membuat pre-release v0.1.0. CI bisa gagal di clippy karena kode Windows belum pernah di-lint di Windows.
- 24 Des 2026 siang: CI pertama merah karena 2 error clippy di `src/win/shortcuts.rs` (sudah diperbaiki), proyek diganti nama jadi **Mashell**, ringkasan CI diberi blok "Salin ke Claude", Dependabot dikelompokkan.
- Ganti akun Claude: baca `docs/HANDOFF.md`.
- Berikutnya: Tahap 3 (dock). Pola yang bisa dipakai ulang: jendela Slint tanpa bingkai + `win::window::set_tool_window` + timer pemantau di `launcher.rs`.
- Aturan Andra: kalau ada error di tahap sebelumnya ia lapor dulu dan tidak menjalankan tahap berikutnya. Tahap 0 selesai dan terkonfirmasi (software renderer, transparansi dan sudut membulat benar di Windows 10).
- Kode Tahap 1 sudah ditulis dan lolos check di Linux (UI + logika). Modul `src/win/*` lolos type-check terhadap crate `windows` 0.101 lewat probe terpisah, TAPI belum pernah dijalankan di Windows. Menunggu uji Andra.
- Berikutnya: uji Tahap 1 di PC, perbaiki yang meleset, ukur RAM, lalu Tahap 2.
- Repo GitHub: https://github.com/bimofakot/Mashell (sudah dibuat, tinggal diisi folder proyek ini).
- OS: Windows 10 Enterprise LTSC 2021, 21H2, build 19044.7943.
- Toolchain: Visual Studio Build Tools belum terpasang, `where link.exe` kosong. Rust juga belum dipastikan terpasang. Ini langkah pertama Tahap 0.

## Tahap 2, uji yang harus dilakukan Andra (setelah Tahap 1 lolos)

1. `cargo run --release`. Log mencatat "N aplikasi ditemukan".
2. Klik "Apps Menu" atau tekan Alt+Space: panel launcher muncul di tengah layar dan menerima keyboard.
3. Ikon dan nama aplikasi tampil benar (catat yang ikonnya kosong/salah). Ketik huruf untuk mencari, Backspace menghapus.
4. Panah/Enter memilih dan membuka aplikasi, Esc menutup, klik jendela lain menutup.
5. Tombol power: Kunci dan Tidur langsung jalan, Restart/Matikan butuh klik dua kali. JANGAN langsung klik dua kali Restart/Matikan saat ada pekerjaan belum disimpan.
6. Ukur RAM sebelum dan sesudah launcher dibuka-tutup 10 kali (target total di bawah 50 MB private).

Batasan v1: ikon belum di-cache ke disk, tombol "All Apps" hanya hiasan, tombol layar penuh belum ada, ukuran panel tetap 1036x574, hanya shortcut Start Menu.

## Tahap 1, uji yang harus dilakukan Andra

1. `cargo run --release` (log di `%LOCALAPPDATA%\Mashell\mashell.log`, tidak ada jendela konsol di build rilis).
2. Bar tampil di atas layar, jam/CPU/RAM/nama user terisi dan berubah tiap detik.
3. Buka jendela lalu maksimalkan: jendela tidak boleh menutupi bar.
4. Klik ikon wifi, volume, notifikasi, pengaturan: catat mana yang berhasil membuka panel (URI `ms-availablenetworks:`, `ms-settings:sound`, `ms-actioncenter:`, `ms-settings:` belum terverifikasi di LTSC).
5. Keluar lewat tombol × di kiri atau Ctrl+Alt+Q: ruang layar kembali penuh.
6. Ukur RAM (`pwsh scripts/measure.ps1`), target di bawah 25 MB private.
7. Pastikan bar tidak muncul di taskbar dan klik di bar tidak merebut fokus.

Batasan yang diketahui: belum menangani pesan callback appbar (aplikasi fullscreen/perubahan resolusi), hanya monitor utama, taskbar Windows di bawah dibiarkan seperti biasa.

## Tahap 0, kemajuan

- [x] Toolchain terpasang di PC Andra: rustc/cargo 1.100.1, MSVC Build Tools (link.exe ada di folder VS 18 BuildTools, tidak ada di PATH global, itu normal karena rustc mencarinya sendiri), Windows SDK 10.0.26100.
- [x] Proyek uji Slint 1.19.1 dibuat dan lolos `cargo check` + `clippy` di Linux. BELUM pernah dibuild di Windows.
- [x] Build dan jalankan di PC Andra: berhasil.
- [x] Ukur RAM renderer: software 3,8 MB private (WS 16,0), femtovg 31,8 MB private (WS 59,2).
- [x] Putuskan renderer (Q3): software, femtovg dibuang dari Cargo.toml (D16).
- [x] Konfirmasi visual: sudut jendela uji transparan dan anti-alias di Windows 10 (dikonfirmasi Andra).

Cara ukur: dua renderer dikompilasi sekaligus. Di PowerShell (buka Developer PowerShell atau PowerShell biasa):

```
cargo build --release
$env:SLINT_BACKEND = "winit-software"; Start-Process .\target\release\mashell.exe
# tunggu 10 detik, lalu: pwsh scripts/measure.ps1   (catat Private_MB), klik jendela untuk menutup
$env:SLINT_BACKEND = "winit-femtovg"; Start-Process .\target\release\mashell.exe
# ulangi pengukuran
Remove-Item Env:SLINT_BACKEND
```

## Pengukuran yang sudah ada

| Hal | Hasil | Sumber |
|---|---|---|
| Seelen UI (proses utama + 8 proses WebView2 miliknya) | 753,2 MB total, 627,1 MB dari WebView2, CPU 0% idle | Skrip `top` milik Andra, 24 Des 2026 |
| Mashell Tahap 2 putaran 2 (cache ikon via proses anak): sebelum / terbuka / setelah 10x buka-tutup | Private 11,10 / 11,20 / 11,30 MB, Working Set 26,60 / 30,70 / 31,00 MB, 311 handle | `measure.ps1`, 24 Des 2026 |
| Mashell Tahap 2 putaran 1 (launcher, pindai ikon di proses utama), setelah dibuka | Private 40,10 MB, Working Set 57,30 MB, 425 handle, CPU 10,2 s | `measure.ps1`, 24 Des 2026 |
| Mashell Tahap 1, bar atas berjalan (build rilis) | Private 3,40 MB, Working Set 15,20 MB, 226 handle | `measure.ps1`, 24 Des 2026 |
| Mashell Tahap 0, jendela uji 360x120, renderer software | Private 3,8 MB, Working Set 16,0 MB, 221 handle | `measure.ps1`, 24 Des 2026 |
| Mashell Tahap 0, renderer femtovg (dibuang) | Private 31,8 MB, Working Set 59,2 MB, 357 handle | idem |

Catatan: jendela uji kecil. Jendela bar/launcher yang lebih besar akan menambah buffer layar (sekitar lebar x tinggi x 4 byte per jendela), jadi angka akhir harus diukur ulang tiap tahap.

## Log sesi

### 24 Des 2026 — Hasil uji Tahap 2 putaran 1 dan perbaikannya
Lulus: Alt+Space membuka, Esc dan Alt+Tab menutup, pencarian ketik langsung, panah dan Enter, konfirmasi dua klik di tombol power.
Masalah dan perbaikan (menunggu uji ulang):
- Tombol "Apps Menu" tidak membuka launcher. Penyebab: TouchArea ditaruh sebagai anak di dalam HorizontalLayout pil, jadi hanya menutupi sebagian kecil. Perbaikan: Pill punya `clickable`/`clicked` dengan TouchArea di luar layout.
- Teks hitam di panel gelap (Windows light mode): warna dibuat eksplisit di semua teks, `Palette.color-scheme` dipaksa dark.
- Kolom pencarian tak terlihat: dibuat kolom dengan latar, border, ikon kaca pembesar, placeholder "Ketik untuk mencari", border ungu saat berisi.
- Ikon footer redup: tombol diberi latar #2a2a2a, ikon putih 16 px.
- Ikon kosong (Access, Administrative Tools, Benchmark, Calculator, Component Services): ditambah jalur cadangan lewat daftar gambar sistem (`SHGetImageList` 48 px). Gambar yang sepenuhnya hitam/kosong kini dianggap gagal. Nama aplikasi yang tetap gagal dicatat di log: "ikon kosong untuk: ...".
- RAM 40,1 MB: pemindaian ikon dipindah ke proses anak, lihat D20.
Catatan metode: modul Win32 baru lolos type-check hanya lewat probe terpisah, `shortcuts.rs` sempat salah impor dan tertangkap di sana.

### 24 Des 2026 — Hasil uji Tahap 1 (lulus)
- Bar tampil, jam/CPU/RAM/user update tiap detik, jendela maksimal berhenti di bawah bar, tombol × dan Ctrl+Alt+Q keluar dengan bersih, tidak ada ikon di taskbar, klik di bar tidak merebut fokus.
- Log: appbar terdaftar di (0, 32) pada dua run pertama karena bar Seelen UI masih menempati 32 px teratas, lalu (0, 0) setelah Seelen ditutup. Itu perilaku benar (ABM_QUERYPOS menggeser posisi).
- Catatan perilaku: wifi (`ms-availablenetworks:`) dan notifikasi (`ms-actioncenter:`) terbuka, tapi klik kedua tidak menutup flyout. Volume (`ms-settings:sound`) membuka jendela Settings penuh, bukan slider mini. Pengaturan (`ms-settings:`) membuka Settings.
- Ide lanjutan (belum diputuskan): slider volume sendiri lewat Core Audio, halaman pengaturan Mashell sendiri untuk ikon gear, toggle flyout.

### 24 Des 2026 — Perencanaan
- Alternatif yang ada diteliti: YASB, GlazeWM, komorebi, OpenTaskbar, Zebar. Keputusan: buat sendiri dengan Rust tanpa webview.
- Keputusan D1-D12 dicatat di DECISIONS.md.
- Dokumen panduan dibuat: AGENTS.md, ROADMAP.md, ARCHITECTURE.md, DECISIONS.md, UI-SPEC.md.
- Belum dikerjakan: seluruh tahap kode.

## Prompt untuk membuka sesi baru (akun baru)

Tempel ini di chat baru, lalu lampirkan isi AGENTS.md dan PROGRESS.md (atau tautan repo kalau bisa diakses):

> Kita melanjutkan proyek Mashell, pengganti Seelen UI ringan berbasis Rust untuk Windows 10 LTSC. Baca AGENTS.md dulu, lalu PROGRESS.md, ROADMAP.md, ARCHITECTURE.md, DECISIONS.md. Ringkas posisi kita dalam beberapa kalimat, lalu lanjutkan tugas berikutnya. Jangan ubah keputusan di DECISIONS.md tanpa bertanya.
