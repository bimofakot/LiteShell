# Catatan perubahan

Semua perubahan penting pada Mashell dicatat di sini. Format mengikuti
[Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/) dan penomoran versi mengikuti
[Semantic Versioning](https://semver.org/lang/id/).

## Cara menaikkan versi

Selama versi masih 0.x, kita tidak buru-buru naik. Tidak ada batas angka: `0.1.12` boleh.

| Naik | Kapan |
|---|---|
| PATCH (`0.1.x`) | Perbaikan bug, penyesuaian kecil, tambahan kecil, perubahan dokumen atau CI yang perlu dirilis. Ini kenaikan yang paling sering. |
| MINOR (`0.x.0`) | Hanya bila satu kemampuan besar sudah utuh dan stabil (misalnya dock selesai dan lulus uji), atau ada perubahan yang memutus perilaku/konfigurasi lama. Tidak otomatis per tahap. |
| `1.0.0` | Saat dipakai harian dengan stabil dan format konfigurasi sudah tidak akan berubah sembarangan. |

Langkah merilis: ubah `version` di `Cargo.toml`, jalankan `cargo check` agar `Cargo.lock` ikut berubah,
pindahkan isi `[Belum dirilis]` ke bagian versi baru berikut tanggalnya, lalu commit dan push ke `main`.
Workflow *Release* membuat tag dan GitHub Release otomatis, dengan isi dari bagian versi ini.

## [Belum dirilis]

Rencana: dock (Tahap 3), widget musik dan polesan (Tahap 4), autostart dan rilis (Tahap 5).
Lihat `docs/ROADMAP.md`.

## [0.1.0] - 2026-12-24

Rilis pertama yang bisa dipakai: bar atas dan launcher berjalan. Nama proyek **Mashell** (nama kerja
sebelumnya "LiteShell"; folder data lama `%LOCALAPPDATA%\LiteShell` boleh dihapus). Tag v0.1.0 belum
pernah terbit sebelum nama ini diganti, jadi perubahan nama masuk ke rilis ini. Diuji di Windows 10 Enterprise LTSC
21H2 (build 19044) pada Asus AIO V222UA dengan RAM 8 GB.

### Ditambahkan
- **Bar atas** sebagai appbar di tepi atas layar (`SHAppBarMessage`): jendela lain tidak menutupinya dan
  ruang layar dikembalikan saat keluar maupun saat panic.
- Isi bar: tombol keluar (×), "Apps Menu", CPU%, tanggal dan jam, RAM terpakai/total, ikon pintasan
  (wifi, volume, notifikasi, pengaturan), dan nama user. Pembaruan lewat satu timer 1 detik.
- Bar tidak muncul di taskbar dan tidak merebut fokus saat diklik.
- **Launcher**: panel di tengah layar berisi grid 7 kolom aplikasi dari shortcut Start Menu. Dibuka lewat
  tombol "Apps Menu" atau Alt+Space, ditutup dengan Esc atau saat kehilangan fokus.
- Pencarian ketik langsung, navigasi panah dan Enter, kolom pencarian dengan placeholder.
- Menu power: Kunci, Tidur, Restart, Matikan (Restart dan Matikan butuh klik dua kali).
- Cache daftar aplikasi dan ikon di `%LOCALAPPDATA%\Mashell\apps.cache`. Pemindaian dijalankan proses
  anak (`mashell --build-cache`) agar RAM proses utama tetap kecil. Cache dianggap basi setelah 6 jam.
- Pengambilan ikon dengan jalur cadangan lewat daftar gambar sistem (`SHGetImageList`).
- Hotkey keluar darurat Ctrl+Alt+Q.
- Log ke `%LOCALAPPDATA%\Mashell\mashell.log` (dipotong bila lebih dari 256 KB), baris pertama mencatat versi.
- Infrastruktur proyek: GitHub Actions untuk CI (rustfmt, clippy, build rilis) dan rilis otomatis saat versi
  naik, Dependabot, template issue dan pull request, `CODEOWNERS`, `SECURITY.md`, `CONTRIBUTING.md`,
  `CODE_OF_CONDUCT.md`, lisensi GPL-3.0-only.
- Ringkasan CI dan rilis memuat blok "Salin ke Claude" (konteks + potongan error) bila ada langkah gagal.
- Dokumen untuk melanjutkan pekerjaan antar sesi dan akun: `AGENTS.md`, `docs/HANDOFF.md`, `scripts/handoff.ps1`,
  `docs/PROGRESS.md`, `docs/ROADMAP.md`, `docs/ARCHITECTURE.md`, `docs/DECISIONS.md`, `docs/UI-SPEC.md`,
  `docs/GITHUB-SETUP.md`.
- Skrip pengukuran RAM `scripts/measure.ps1`.

### Berubah
- Renderer Slint dipilih `software`: 3,8 MB private lawan 31,8 MB untuk femtovg pada jendela uji.
- Semua warna launcher ditulis eksplisit dan skema warna dipaksa gelap, supaya tidak ikut Light Mode Windows.
- Profil rilis kecil: `opt-level = "s"`, LTO, `codegen-units = 1`, strip, `panic = "abort"`.

### Diperbaiki
- Tombol "Apps Menu" tidak bereaksi karena area kliknya hanya menutupi sebagian pil.
- Tanda × pada tombol keluar tidak berada di tengah lingkaran.
- Pemindaian ikon di proses utama menaikkan RAM dari 3,4 MB ke 40,1 MB. Dipindah ke proses anak.
- Ikon kosong untuk beberapa aplikasi (Access, Administrative Tools, Benchmark, Calculator, Component Services).
- Hasil kompilasi `.slint` lama yang terpakai setelah berkas diganti: `build.rs` kini memaksa kompilasi ulang
  bila isi folder `ui` berubah.

### Hasil ukur (build rilis)
| Keadaan | Private | Working Set |
|---|---|---|
| Hanya bar | 3,40 MB | 15,20 MB |
| Bar + launcher, launcher belum dibuka | 11,10 MB | 26,60 MB |
| Launcher terbuka | 11,20 MB | 30,70 MB |
| Setelah buka-tutup 10 kali | 11,30 MB | 31,00 MB |

Pembanding: Seelen UI memakai 753,2 MB (627,1 MB di antaranya WebView2) pada mesin yang sama.

### Diketahui, belum diselesaikan
- Klik kedua pada ikon wifi dan notifikasi tidak menutup panelnya. Panel dibuka lewat URI Windows
  dan penutupannya tidak bisa dikendalikan (lihat D19 di `docs/DECISIONS.md`).
- Ikon volume membuka jendela Pengaturan Suara, bukan slider mini.
- Belum ada penanganan aplikasi layar penuh dan perubahan resolusi, dan baru mendukung satu monitor.
- Hanya aplikasi dari shortcut Start Menu (tanpa aplikasi UWP). Tombol "All Apps" belum berfungsi.

## [0.0.1] - 2026-12-24

Tahap perencanaan dan proyek uji. Belum dirilis sebagai biner.

### Ditambahkan
- Dokumen perencanaan, screenshot target tampilan, dan proyek uji Slint (jendela kecil transparan bersudut
  membulat) untuk mengukur renderer.

[Belum dirilis]: https://github.com/bimofakot/Mashell/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/bimofakot/Mashell/releases/tag/v0.1.0
