# LiteShell

[![CI](https://github.com/bimofakot/LiteShell/actions/workflows/ci.yml/badge.svg)](https://github.com/bimofakot/LiteShell/actions/workflows/ci.yml)
[![Rilis](https://img.shields.io/github/v/release/bimofakot/LiteShell?include_prereleases&label=rilis)](https://github.com/bimofakot/LiteShell/releases)
[![Lisensi](https://img.shields.io/github/license/bimofakot/LiteShell)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows%2010-0078d4)
![Rust](https://img.shields.io/badge/Rust-tanpa%20webview-dea584)

Bar atas, launcher aplikasi, dan dock bergaya Linux untuk Windows 10 yang **ringan**. Ditulis dengan Rust dan
Slint, **tanpa webview, Electron, atau Chromium**. Dibuat untuk PC dengan RAM kecil yang kewalahan memakai
pengganti shell berbasis webview.

![Target tampilan](docs/reference/screenshot-target.png)

*Target tampilan (gambar referensi, bukan tangkapan layar LiteShell). Bar atas dan launcher sudah berjalan, dock belum.*

## Kenapa LiteShell

Seelen UI memakai **753,2 MB** RAM di PC pengembang (Asus AIO V222UA, RAM 8 GB, Windows 10 LTSC), dan
627,1 MB di antaranya adalah proses WebView2. LiteShell menyingkirkan webview sama sekali.

| | Seelen UI | LiteShell v0.1.0 |
|---|---|---|
| Bar atas | termasuk dalam angka total | 3,4 MB |
| Bar + launcher | 753,2 MB (semua modul) | 11,3 MB (setelah 10 kali buka-tutup) |

Angka diukur sebagai *Private Bytes* proses pada satu mesin dengan `scripts/measure.ps1`. Hasil di PC lain bisa berbeda,
dan perbandingannya belum apel-ke-apel karena Seelen UI punya lebih banyak fitur.

## Status

| Bagian | Status |
|---|---|
| Bar atas (jam, CPU, RAM, nama user, pintasan wifi/volume/notifikasi/pengaturan) | Berjalan |
| Launcher (grid aplikasi, pencarian, menu power) | Berjalan |
| Dock (pin, penanda aplikasi aktif, Recycle Bin) | Rencana berikutnya |
| Kontrol musik di dock | Rencana |
| Autostart dan konfigurasi lewat berkas | Rencana |
| System tray dan notifikasi sendiri | Ditunda |

Rincian dan alasan ada di [`docs/ROADMAP.md`](docs/ROADMAP.md). Riwayat perubahan ada di [`CHANGELOG.md`](CHANGELOG.md).

## Persyaratan

- Windows 10. Diuji di Windows 10 Enterprise LTSC 21H2 (build 19044). Versi Windows lain belum diuji.
- Tidak perlu hak admin, tidak membuat koneksi jaringan.

## Pasang

1. Unduh `liteshell-<versi>-windows-x64.zip` dari halaman [Releases](https://github.com/bimofakot/LiteShell/releases).
2. Cocokkan SHA-256 dengan berkas `.sha256` di halaman yang sama (opsional).
3. Ekstrak, lalu jalankan `liteshell.exe`.
4. Disarankan: atur taskbar Windows ke **sembunyi otomatis** (Pengaturan, Personalisasi, Taskbar) agar tidak tumpang tindih.

Belum ada installer dan belum ada autostart. Agar jalan otomatis, taruh pintasan `liteshell.exe` di folder `shell:startup`.

**Mencopot:** tutup LiteShell, hapus folder aplikasi, lalu hapus `%LOCALAPPDATA%\LiteShell`.

## Pemakaian

| Aksi | Cara |
|---|---|
| Buka/tutup launcher | Klik **Apps Menu** atau tekan **Alt+Space** |
| Cari aplikasi | Langsung ketik saat launcher terbuka |
| Pilih / buka | Panah dan **Enter**, atau klik |
| Tutup launcher | **Esc**, atau klik jendela lain |
| Menu power | Tombol power di pojok kanan bawah launcher (Restart dan Matikan butuh klik dua kali) |
| Keluar dari LiteShell | Tombol **×** di kiri bar, atau **Ctrl+Alt+Q** |

Jika bar atau jendela terasa bermasalah, **Ctrl+Alt+Q** selalu menutup LiteShell dan mengembalikan ruang layar.

## Build dari sumber

Butuh Rust 1.85 atau lebih baru dan Visual Studio Build Tools (workload *Desktop development with C++*).

```powershell
git clone https://github.com/bimofakot/LiteShell.git
cd LiteShell
cargo run --release
```

Memeriksa seperti CI:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

Mengukur RAM: jalankan LiteShell, lalu `pwsh scripts/measure.ps1` dan lihat kolom `Private_MB`.

## Data dan log

| Lokasi | Isi |
|---|---|
| `%LOCALAPPDATA%\LiteShell\liteshell.log` | Log (dipotong otomatis bila lebih dari 256 KB) |
| `%LOCALAPPDATA%\LiteShell\apps.cache` | Cache daftar aplikasi dan ikon, dibuat ulang bila lebih dari 6 jam |

## Dokumentasi

| Berkas | Untuk apa |
|---|---|
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | Tahapan dan syarat selesai |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Rancangan teknis |
| [`docs/DECISIONS.md`](docs/DECISIONS.md) | Keputusan dan alasannya |
| [`docs/UI-SPEC.md`](docs/UI-SPEC.md) | Deskripsi tampilan target |
| [`docs/PROGRESS.md`](docs/PROGRESS.md) | Posisi pekerjaan terakhir dan hasil uji |
| [`docs/HANDOFF.md`](docs/HANDOFF.md) | Cara melanjutkan di sesi/akun Claude yang baru |
| [`docs/GITHUB-SETUP.md`](docs/GITHUB-SETUP.md) | Pengaturan repositori yang harus dilakukan lewat web GitHub |
| [`AGENTS.md`](AGENTS.md) | Aturan kerja untuk AI dan kontributor |

## Struktur

```
src/         kode Rust (win/ berisi semua pemanggilan Win32)
ui/          tampilan Slint (bar, launcher)
scripts/     pengukuran RAM, pembungkus pesan serah terima, skrip CI
docs/        dokumentasi proyek
.github/     workflow CI dan rilis, template issue dan pull request
```

## Berkontribusi

Baca [`CONTRIBUTING.md`](CONTRIBUTING.md) dan [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md). Celah keamanan: lihat [`SECURITY.md`](SECURITY.md).

## Lisensi

[GPL-3.0-only](LICENSE). LiteShell memakai [Slint](https://slint.dev) lewat opsi lisensi GPLv3-nya.
Pustaka lain mengikuti lisensinya masing-masing.

## Terima kasih

[Slint](https://slint.dev), [windows-rs](https://github.com/microsoft/windows-rs), dan proyek yang menginspirasi:
Seelen UI, YASB, GlazeWM, Zebar, komorebi.
