# ARCHITECTURE.md

Dokumen ini rancangan awal. Bagian yang bertanda (verifikasi) harus dicek ke dokumentasi terbaru saat diimplementasi.

## Prinsip

1. Satu proses, satu event loop Slint, tiga jendela (bar, launcher, dock). Menghemat RAM dibanding tiga proses.
2. Idle harus nyaris nol CPU: tidak ada polling cepat, tidak ada animasi yang berjalan terus. Hanya satu timer 1 detik untuk bar.
3. Semua panggilan Win32/COM tinggal di modul `win/`. UI hanya menerima data bersih lewat struct Rust.
4. Pemisahan logika dari UI itu asuransi: kalau Slint terlalu boros RAM, hanya folder `ui/` dan `app.rs` yang perlu ditulis ulang.

## Struktur folder

Yang bertanda (rencana) belum ada.

```
mashell/
├─ Cargo.toml / Cargo.lock
├─ build.rs                 # kompilasi file .slint
├─ src/
│  ├─ main.rs               # titik masuk, panic hook, bar, timer statistik, --build-cache
│  ├─ launcher.rs           # kontrol launcher: buat, tampil/sembunyi, cache, pencarian
│  ├─ appcache.rs           # format cache aplikasi (apps.cache, magic LSAC1)
│  ├─ handle.rs             # ambil HWND dari jendela Slint
│  ├─ log.rs                # log sederhana ke file
│  ├─ config.rs             # baca config.toml (daftar pin)
│  └─ win/                  # semua unsafe dan Win32 di sini
│     ├─ appbar.rs          # SHAppBarMessage, ABM_NEW/QUERYPOS/SETPOS/REMOVE
│     ├─ sysinfo.rs         # GetSystemTimes (CPU), GlobalMemoryStatusEx (RAM)
│     ├─ shortcuts.rs       # pindai Start Menu dan ambil ikon
│     ├─ window.rs          # gaya jendela tool-window, fokus
│     ├─ power.rs           # kunci, tidur, restart, matikan
│     ├─ hotkey.rs          # RegisterHotKey di thread sendiri
│     ├─ shell.rs           # buka panel Windows dan aplikasi
│     ├─ stub.rs            # pengganti non-Windows agar bisa cargo check di Linux
│     ├─ windows_watch.rs   # SetWinEventHook, EnumWindows
│     ├─ window_filter.rs   # logika murni: jendela aplikasi, pencocokan pin (dites di Linux)
│     └─ media.rs           # (rencana, Tahap 4) sesi media
├─ ui/
│  ├─ app.slint             # titik masuk, mengekspor Bar dan Launcher
│  ├─ bar.slint
│  ├─ launcher.slint
│  └─ dock.slint            # (rencana, Tahap 3)
├─ docs/
├─ scripts/                 # measure.ps1, ci/*.py (skrip pendukung CI dan rilis)
└─ .github/                 # workflow CI dan rilis, template, dependabot
```

## Aliran data

- `win/sysinfo` dibaca timer 1 detik di UI thread (murah) → `main.rs` → properti Slint bar.
- `win/shortcuts` berjalan di thread latar saat launcher pertama dibuka atau saat startup → hasil dikirim ke UI lewat `slint::invoke_from_event_loop` → `launcher.rs`.
- `win/windows_watch` memasang `SetWinEventHook` (foreground, create/destroy/name-change). Hook jenis out-of-context butuh message loop pada thread pemasangnya, jadi dipasang di UI thread yang sudah memompa pesan (verifikasi). Callback hanya menandai "perlu refresh", pembaruan model dilakukan di luar callback.
- Klik di UI → controller (`launcher.rs`, nanti `dock.rs`) → fungsi `win/*` (buka aplikasi, aktifkan jendela, kontrol media).

## Hal teknis kunci

**Appbar.** Daftarkan HWND bar dengan `ABM_NEW`, minta posisi dengan `ABM_QUERYPOS`, tetapkan dengan `ABM_SETPOS`. Tangani pesan callback (perubahan posisi/layar/fullscreen). Lepas dengan `ABM_REMOVE` saat keluar dan di panic hook. Jendela diberi gaya `WS_EX_TOOLWINDOW` agar tidak muncul di taskbar.

**Mengambil HWND dari Slint.** Lewat backend winit dan `raw-window-handle` (verifikasi cara persisnya di dokumentasi Slint versi yang dipakai).

**Transparan dan sudut membulat.** Jendela Slint dengan latar transparan, bentuk dibuat dari `Rectangle` ber-`border-radius`. Efek blur akrilik memakai API tak terdokumentasi, jadi di luar v1.

**Dock mengambang.** Dock tidak mendaftar sebagai appbar (tidak menyisihkan ruang), hanya jendela topmost tanpa bingkai di tepi bawah. Taskbar Windows diatur auto-hide oleh pengguna (diganti disembunyikan penuh oleh D26 di Tahap 5, lihat Q15).

**Penanda aplikasi aktif.** Jendela dianggap "aplikasi" bila: terlihat, tidak punya owner, bukan `WS_EX_TOOLWINDOW`, tidak cloaked (`DWMWA_CLOAKED`), punya judul. Dipetakan ke exe lewat `GetWindowThreadProcessId` dan `QueryFullProcessImageName`, lalu dicocokkan ke item pin.

**Ikon.** `IShellItemImageFactory::GetImage` memberi bitmap sampai 256 px. Konversi ke RGBA, ubah ukuran sesuai kebutuhan, cache biner di disk (`apps.cache`, format `LSAC1`; ikon pin dock di `pins.cache`, D34) agar start berikutnya cepat dan memori bisa dibebaskan saat launcher tersembunyi.

**Ikon bar.** Font Segoe MDL2 Assets (bawaan Windows 10), tanpa file gambar.

**Kontrol media (Tahap 4).** `GlobalSystemMediaTransportControlsSessionManager` dari `Windows.Media.Control`, tersedia di Windows 10 1809 ke atas (verifikasi sesuai build di Q1).

## Konfigurasi dan data

- `%APPDATA%\Mashell\config.toml`: daftar pin dock, warna tema, hotkey.
- `%LOCALAPPDATA%\Mashell\`: log, cache ikon, indeks aplikasi.

## Anggaran dan pengukuran

Metrik utama: Private Bytes (kolom `Private_MB` di `scripts/measure.ps1`), karena Working Set bisa menghitung memori bersama. Angka target ada di ROADMAP.md dan semuanya masih perkiraan sampai diukur. Ukur dalam kondisi idle dan setelah launcher dibuka-tutup 10 kali untuk mendeteksi kebocoran.

## Risiko yang sudah diketahui

| Risiko | Mitigasi |
|---|---|
| Slint ternyata boros RAM | Ukur di Tahap 0, logika terpisah dari UI, opsi pindah ke Direct2D |
| Crash meninggalkan ruang appbar kosong | Panic hook memanggil `ABM_REMOVE`, hotkey darurat, restart Explorer memulihkan |
| Ikon aplikasi tertentu gagal diambil | Ikon cadangan, jangan crash |
| Compile lama di PC 8 GB | Profil dev ringan, build rilis hanya bila perlu |
