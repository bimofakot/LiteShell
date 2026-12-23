# PROGRESS.md — Posisi terakhir

Perbarui file ini di akhir SETIAP sesi. Entri terbaru di atas.

## Status sekarang

- Tahap aktif: perencanaan selesai, belum ada kode.
- Berikutnya: Tahap 0 di ROADMAP.md.
- Repo GitHub: https://github.com/bimofakot/LiteShell (sudah dibuat, tinggal diisi folder proyek ini).
- OS: Windows 10 Enterprise LTSC 2021, 21H2, build 19044.7943.
- Toolchain: Visual Studio Build Tools belum terpasang, `where link.exe` kosong. Rust juga belum dipastikan terpasang. Ini langkah pertama Tahap 0.

## Tahap 0, kemajuan

- [x] Toolchain terpasang di PC Andra: rustc/cargo 1.100.1, MSVC Build Tools (link.exe ada di folder VS 18 BuildTools, tidak ada di PATH global, itu normal karena rustc mencarinya sendiri), Windows SDK 10.0.26100.
- [x] Proyek uji Slint 1.19.1 dibuat dan lolos `cargo check` + `clippy` di Linux. BELUM pernah dibuild di Windows.
- [x] Build dan jalankan di PC Andra: berhasil.
- [x] Ukur RAM renderer: software 3,8 MB private (WS 16,0), femtovg 31,8 MB private (WS 59,2).
- [x] Putuskan renderer (Q3): software, femtovg dibuang dari Cargo.toml (D16).
- [ ] Konfirmasi visual: sudut jendela uji tampak transparan (bukan hitam/kotak) di Windows 10. Kalau tidak, rencana transparansi perlu diubah sebelum Tahap 1.

Cara ukur: dua renderer dikompilasi sekaligus. Di PowerShell (buka Developer PowerShell atau PowerShell biasa):

```
cargo build --release
$env:SLINT_BACKEND = "winit-software"; Start-Process .\target\release\liteshell.exe
# tunggu 10 detik, lalu: pwsh scripts/measure.ps1   (catat Private_MB), klik jendela untuk menutup
$env:SLINT_BACKEND = "winit-femtovg"; Start-Process .\target\release\liteshell.exe
# ulangi pengukuran
Remove-Item Env:SLINT_BACKEND
```

## Pengukuran yang sudah ada

| Hal | Hasil | Sumber |
|---|---|---|
| Seelen UI (proses utama + 8 proses WebView2 miliknya) | 753,2 MB total, 627,1 MB dari WebView2, CPU 0% idle | Skrip `top` milik Andra, 24 Des 2026 |
| LiteShell Tahap 0, jendela uji 360x120, renderer software | Private 3,8 MB, Working Set 16,0 MB, 221 handle | `measure.ps1`, 24 Des 2026 |
| LiteShell Tahap 0, renderer femtovg (dibuang) | Private 31,8 MB, Working Set 59,2 MB, 357 handle | idem |

Catatan: jendela uji kecil. Jendela bar/launcher yang lebih besar akan menambah buffer layar (sekitar lebar x tinggi x 4 byte per jendela), jadi angka akhir harus diukur ulang tiap tahap.

## Log sesi

### 24 Des 2026 — Perencanaan
- Alternatif yang ada diteliti: YASB, GlazeWM, komorebi, OpenTaskbar, Zebar. Keputusan: buat sendiri dengan Rust tanpa webview.
- Keputusan D1-D12 dicatat di DECISIONS.md.
- Dokumen panduan dibuat: AGENTS.md, ROADMAP.md, ARCHITECTURE.md, DECISIONS.md, UI-SPEC.md.
- Belum dikerjakan: seluruh tahap kode.

## Prompt untuk membuka sesi baru (akun baru)

Tempel ini di chat baru, lalu lampirkan isi AGENTS.md dan PROGRESS.md (atau tautan repo kalau bisa diakses):

> Kita melanjutkan proyek LiteShell, pengganti Seelen UI ringan berbasis Rust untuk Windows 10 LTSC. Baca AGENTS.md dulu, lalu PROGRESS.md, ROADMAP.md, ARCHITECTURE.md, DECISIONS.md. Ringkas posisi kita dalam beberapa kalimat, lalu lanjutkan tugas berikutnya. Jangan ubah keputusan di DECISIONS.md tanpa bertanya.
