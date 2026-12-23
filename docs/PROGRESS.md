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
- [ ] Build dan jalankan di PC Andra.
- [ ] Ukur RAM renderer `software` vs `femtovg` (lihat cara di bawah), catat di tabel pengukuran.
- [ ] Putuskan renderer (Q3), buang fitur renderer yang tidak dipakai dari Cargo.toml.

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
| LiteShell | belum ada | |

## Log sesi

### 24 Des 2026 — Perencanaan
- Alternatif yang ada diteliti: YASB, GlazeWM, komorebi, OpenTaskbar, Zebar. Keputusan: buat sendiri dengan Rust tanpa webview.
- Keputusan D1-D12 dicatat di DECISIONS.md.
- Dokumen panduan dibuat: AGENTS.md, ROADMAP.md, ARCHITECTURE.md, DECISIONS.md, UI-SPEC.md.
- Belum dikerjakan: seluruh tahap kode.

## Prompt untuk membuka sesi baru (akun baru)

Tempel ini di chat baru, lalu lampirkan isi AGENTS.md dan PROGRESS.md (atau tautan repo kalau bisa diakses):

> Kita melanjutkan proyek LiteShell, pengganti Seelen UI ringan berbasis Rust untuk Windows 10 LTSC. Baca AGENTS.md dulu, lalu PROGRESS.md, ROADMAP.md, ARCHITECTURE.md, DECISIONS.md. Ringkas posisi kita dalam beberapa kalimat, lalu lanjutkan tugas berikutnya. Jangan ubah keputusan di DECISIONS.md tanpa bertanya.
