# Mashell

[![CI](https://github.com/bimofakot/Mashell/actions/workflows/ci.yml/badge.svg)](https://github.com/bimofakot/Mashell/actions/workflows/ci.yml)
[![Rilis](https://img.shields.io/github/v/release/bimofakot/Mashell?label=rilis)](https://github.com/bimofakot/Mashell/releases/latest)
[![Lisensi](https://img.shields.io/github/license/bimofakot/Mashell)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010-0078d4)](#persyaratan)
[![Rust](https://img.shields.io/badge/Rust-tanpa%20webview-dea584)](https://www.rust-lang.org/)

Bar atas, launcher aplikasi, dan dock bergaya Linux untuk Windows 10 yang **ringan**. Ditulis dengan Rust dan
Slint, **tanpa webview, Electron, atau Chromium**. Dibuat untuk PC dengan RAM kecil yang kewalahan memakai
pengganti shell berbasis webview.

![Target tampilan](docs/reference/screenshot-target.png)

*Target tampilan (gambar referensi, bukan tangkapan layar Mashell). Bar atas dan launcher sudah berjalan, dock belum.*

## Kenapa Mashell

Seelen UI memakai **753,2 MB** RAM di PC pengembang (Asus AIO V222UA, RAM 8 GB, Windows 10 LTSC), dan
627,1 MB di antaranya adalah proses WebView2. Mashell menyingkirkan webview sama sekali.

| | Seelen UI | Mashell v0.1.1 |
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
- Tidak perlu hak admin. Satu-satunya koneksi jaringan adalah cek pembaruan ke github.com (bisa dimatikan, lihat bagian Pembaruan).

## Pasang

Rilis berisi dua berkas: `mashell.exe` dan `mashell.exe.sha256`. Tidak ada installer.

1. Unduh `mashell.exe` (dan `mashell.exe.sha256` bila mau memeriksa) dari rilis terbaru di halaman [Releases](https://github.com/bimofakot/Mashell/releases/latest).
2. Opsional, cocokkan SHA-256 di PowerShell. Hasilnya harus `True`:

   ```powershell
   $hash = (Get-FileHash .\mashell.exe -Algorithm SHA256).Hash
   $hash -eq ((Get-Content .\mashell.exe.sha256).Split(' ')[0]).ToUpper()
   ```

3. Taruh `mashell.exe` di folder sendiri (misalnya `C:\Apps\Mashell`), lalu jalankan.
4. Disarankan: atur taskbar Windows ke **sembunyi otomatis** (Pengaturan, Personalisasi, Taskbar) agar tidak tumpang tindih.

Rilis lama (0.1.1 dan sebelumnya) berbentuk zip: ekstrak dulu, `mashell.exe` ada di dalamnya.

Belum ada autostart. Agar jalan otomatis, taruh pintasan `mashell.exe` di folder `shell:startup`.

## Pembaruan

Mulai 0.1.2 Mashell memeriksa rilis terbaru di GitHub sekitar 15 detik setelah dijalankan, lalu sehari sekali. Bila ada versi stabil yang lebih baru, `mashell.exe` dan `mashell.exe.sha256` diunduh lewat `curl.exe` bawaan Windows (HTTPS saja), SHA-256 dicocokkan, lalu pil **Update X: mulai ulang** muncul di bar. Klik pil itu, atau cukup jalankan Mashell lagi: exe lama diganti nama `mashell.exe.old` dan versi baru berjalan. Hasil cek dicatat di `%LOCALAPPDATA%\Mashell\mashell.log`.

Folder tempat `mashell.exe` berada harus bisa ditulis tanpa admin (jangan di `C:\Program Files`). Rilis 0.1.1 dan sebelumnya belum punya fitur ini, jadi pasang 0.1.2 sekali secara manual.

Untuk mematikan, tambahkan baris ini di bagian paling atas `%APPDATA%\Mashell\config.toml` (sebelum `[[pin]]` pertama):

```toml
check_updates = false
```

**Mencopot:** tutup Mashell, hapus `mashell.exe` (dan pintasannya bila ada), lalu hapus `%LOCALAPPDATA%\Mashell`.

## Pemakaian

| Aksi | Cara |
|---|---|
| Buka/tutup launcher | Klik **Apps Menu** atau tekan **Alt+Space** |
| Cari aplikasi | Langsung ketik saat launcher terbuka |
| Pilih / buka | Panah dan **Enter**, atau klik |
| Tutup launcher | **Esc**, atau klik jendela lain |
| Menu power | Tombol power di pojok kanan bawah launcher (Restart dan Matikan butuh klik dua kali) |
| Keluar dari Mashell | Tombol **×** di kiri bar, atau **Ctrl+Alt+Q** |

Jika bar atau jendela terasa bermasalah, **Ctrl+Alt+Q** selalu menutup Mashell dan mengembalikan ruang layar.

## Build dari sumber

Butuh Rust 1.85 atau lebih baru dan Visual Studio Build Tools (workload *Desktop development with C++*).

```powershell
git clone https://github.com/bimofakot/Mashell.git
cd Mashell
cargo run --release
```

Memeriksa seperti CI:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

Mengukur RAM: jalankan Mashell, lalu `pwsh scripts/measure.ps1` dan lihat kolom `Private_MB`.

## Data dan log

| Lokasi | Isi |
|---|---|
| `%LOCALAPPDATA%\Mashell\mashell.log` | Log (dipotong otomatis bila lebih dari 256 KB) |
| `%LOCALAPPDATA%\Mashell\apps.cache` | Cache daftar aplikasi dan ikon, dibuat ulang bila lebih dari 6 jam |

## Dokumentasi

| Berkas | Untuk apa |
|---|---|
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | Tahapan dan syarat selesai |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Rancangan teknis |
| [`docs/DECISIONS.md`](docs/DECISIONS.md) | Keputusan dan alasannya |
| [`docs/UI-SPEC.md`](docs/UI-SPEC.md) | Deskripsi tampilan target |
| [`docs/PROGRESS.md`](docs/PROGRESS.md) | Posisi pekerjaan terakhir dan pengukuran RAM |
| [`docs/LOG.md`](docs/LOG.md) | Arsip log sesi dan daftar uji tahap lama |
| [`docs/PANDUAN-ANDRA.md`](docs/PANDUAN-ANDRA.md) | Catatan pemilik: alur harian, menyiapkan akun, sinkron memori, pindah akun |
| [`docs/GITHUB-SETUP.md`](docs/GITHUB-SETUP.md) | Pengaturan repositori yang harus dilakukan lewat web GitHub |
| [`AGENTS.md`](AGENTS.md) | Aturan kerja untuk AI dan kontributor |

## Struktur

```
src/         kode Rust (win/ berisi semua pemanggilan Win32)
ui/          tampilan Slint (bar, launcher)
scripts/     pengukuran RAM dan skrip pendukung CI
docs/        dokumentasi proyek
.github/     workflow CI dan rilis, template issue dan pull request
```

## Berkontribusi

Baca [`CONTRIBUTING.md`](CONTRIBUTING.md) dan [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md). Celah keamanan: lihat [`SECURITY.md`](SECURITY.md).

## Lisensi

[GPL-3.0-only](LICENSE). Mashell memakai [Slint](https://slint.dev) lewat opsi lisensi GPLv3-nya.
Pustaka lain mengikuti lisensinya masing-masing.

## Terima kasih

[Slint](https://slint.dev), [windows-rs](https://github.com/microsoft/windows-rs), dan proyek yang menginspirasi:
Seelen UI, YASB, GlazeWM, Zebar, komorebi.
