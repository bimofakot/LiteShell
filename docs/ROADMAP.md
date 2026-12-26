# ROADMAP.md

Tanda: [x] selesai dan teruji, [~] kode ada tapi belum diuji, [ ] belum dikerjakan.

Aturan: satu tahap harus lolos "Selesai bila" sebelum lanjut. Anggaran RAM di bawah adalah TARGET, belum terukur. Ukur dengan `scripts/measure.ps1` (utamakan kolom Private_MB) dan catat hasil nyata di PROGRESS.md.

Pembanding: Seelen UI = 753,2 MB. Target total Mashell (bar + launcher + dock): di bawah 80 MB.

## Tahap 0 — Fondasi

- [x] Cek `winver` dan catat hasilnya (Q1).
- [x] Pasang Rust (rustup) dan toolchain build (Q2).
- [x] Buat repo GitHub, taruh isi folder proyek ini, commit pertama.
- [x] `cargo new` dengan Slint, jendela "hello" kecil yang tampil dan bisa ditutup.
- [x] Ukur RAM jendela hello dengan renderer `software` dan `femtovg` (Q3). Catat angkanya di PROGRESS.md.
- [x] Atur profil rilis: `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `strip = true`.

Selesai bila: `cargo run --release` menampilkan jendela, angka RAM tercatat, renderer terpilih.

## Tahap 1 — Bar atas

Isi (lihat UI-SPEC.md): tombol "Apps Menu" di kiri, di tengah CPU%, tanggal+jam, RAM terpakai/total, di kanan ikon pintasan (wifi, volume, notifikasi, pengaturan cepat) dan nama user.

- [x] Jendela bar tanpa bingkai, transparan, tidak muncul di taskbar.
- [x] Daftarkan sebagai appbar di tepi atas, jendela lain tidak menutupinya (`SHAppBarMessage`).
- [x] Lepas appbar saat keluar dan saat panic. Hotkey atau tombol keluar darurat.
- [x] Jam, CPU, RAM, nama user, diperbarui lewat timer 1 detik.
- [x] Ikon pintasan membuka panel bawaan Windows (wifi, volume, pusat notifikasi). Cara membukanya diverifikasi dulu di PC Andra.
- [ ] Tangani perubahan resolusi/DPI dan monitor tunggal dulu.
- [x] Tombol "Apps Menu" untuk sementara hanya mencatat log (launcher belum ada).

LULUS UJI 24 Des 2026 (private 3,4 MB). Catatan: klik kedua pada wifi/notifikasi tidak menutup flyout, volume membuka Settings penuh (bukan slider mini). Selesai bila: bar tampil di atas, jendela maksimal tidak menutupnya, keluar dari aplikasi mengembalikan ruang layar, dan pemakaian RAM bar tercatat. Target: di bawah 25 MB.

## Tahap 2 — Launcher

Isi: panel gelap tengah layar, judul "Applications", tombol "All Apps", grid 7 kolom ikon + nama, footer berisi user dan tombol pengaturan, power, layar penuh.

- [x] Pindai shortcut Start Menu (`%ProgramData%` dan `%AppData%`). Versi 1 memakai file `.lnk` apa adanya (dibuka lewat ShellExecute), tanpa `IShellLink`. (lulus uji)
- [x] Ambil ikon lewat `IShellItemImageFactory` + cadangan daftar gambar sistem, dipindai proses anak `--build-cache`, disimpan ke `apps.cache` (format biner sendiri, bukan PNG). Lulus uji putaran 2: 130 aplikasi, tidak ada ikon kosong.
- [x] Grid dengan pilihan memakai keyboard (panah, Enter) dan mouse. Pencarian ketik langsung. (lulus uji)
- [x] Buka lewat hotkey Alt+Space dan tombol "Apps Menu". Tutup dengan Esc atau saat kehilangan fokus. Lulus uji putaran 2.
- [x] Tombol power: kunci, tidur, restart, matikan (restart/matikan minta klik dua kali). (lulus uji)
- [x] Sembunyi vs hancurkan jendela (Q8): memakai hide. Setelah buka-tutup 10 kali Private naik hanya 0,2 MB (11,1 menjadi 11,3 MB), jadi tidak perlu dihancurkan.

Selesai bila: aplikasi bisa dicari dan dibuka dari launcher, ikon muncul benar, buka/tutup terasa cepat. Target total proses: di bawah 50 MB.

LULUS UJI 24 Des 2026 (v0.1.x): Private 11,1 MB idle, 11,2 MB terbuka, 11,3 MB setelah 10 kali buka-tutup.

## Tahap 3 — Dock

Isi: pil gelap di bawah tengah layar, ikon aplikasi yang di-pin, titik penanda aplikasi aktif, Recycle Bin di ujung kanan.

- [x] Daftar pin dari `config.toml` (`src/config.rs`, 6 tes lulus), tampil di dock (potongan 3, menunggu uji Andra).
- [x] (lulus uji `--debug-windows` 26 Des 2026: hook terpasang 4, daftar benar, belum terhubung ke UI) Pantau jendela terbuka lewat `SetWinEventHook` (bukan polling), saring jendela yang pantas tampil (bukan tool window, tidak cloaked).
- [ ] Klik: buka aplikasi kalau belum jalan, pulihkan/aktifkan kalau sudah jalan.
- [ ] Recycle Bin: ikon kosong/isi (`SHQueryRecycleBin`), klik membuka folder.
- [~] Pengelompokan per exe dengan penghitung, urutan ikon tetap, ikon pin dari `pins.cache` (D34): dikerjakan di potongan 3 (`dock.slint`, `dock.rs`, `dock_model.rs`), menunggu uji Andra di Windows. Aplikasi non-pin tampil dengan huruf awal (ikon exe di proses utama dilarang D20).
- [ ] Ketahanan (potongan terpisah): daftarkan ulang appbar saat `TaskbarCreated` (Explorer restart) dan `ABN_POSCHANGED`, sembunyi saat `ABN_FULLSCREENAPP`, naikkan lagi jendela topmost bila tenggelam (aplikasi WinUI 3), cek DPI.
- [ ] Sembunyi otomatis saat ada jendela maksimal (opsional, boleh ditunda).

Selesai bila: dock tampil di atas taskbar Windows yang di-auto-hide, penanda aktif akurat saat aplikasi dibuka/ditutup. Target total proses: di bawah 80 MB.

## Tahap 4 — Musik dan polesan

- [ ] Widget musik di dock: judul, sampul, sebelumnya/jeda/berikutnya, lewat API sesi media Windows (`Windows.Media.Control`).
- [ ] Animasi halus yang murah (jangan ada timer animasi saat idle).
- [ ] Tema warna lewat `config.toml`.

## Tahap 5 — Pemakaian harian

Permintaan Andra, 26 Des 2026, rancangannya disetujui (D26 sampai D29 di DECISIONS.md):

- [ ] Hapus tombol × di bar setelah semuanya stabil. Keluar tetap lewat Ctrl+Alt+Q (D17), dan sebaiknya ada jalur keluar lain yang jelas.
- [ ] Autostart saat PC menyala, bisa dinyalakan dan dimatikan (D27). Tetap opt-in.
- [ ] Sembunyikan taskbar bawaan Windows sepenuhnya (bukan hanya auto-hide), selalu dipulihkan saat Mashell keluar, panic, atau lewat jalur darurat (D26).
- [~] Pembaruan otomatis (D35, menggantikan D28): cek rilis, unduh, cocokkan SHA-256, tukar saat start berikutnya, pil di bar. Ditulis di 0.1.2, menunggu bukti saat versi berikutnya terbit.
- [ ] Logo dan ikon aplikasi (`.ico` multi-ukuran) yang disematkan ke exe (D29).
- [x] Mashell tidak muncul di taskbar maupun Alt+Tab (tool window), dan tidak membuat ikon di system tray. Sudah berlaku sejak Tahap 1. Pertahankan.
- [ ] Build rilis, file `.exe` tunggal, panduan pasang dan hapus di README.
- [ ] Tinjau ulang pemakaian RAM akhir, bandingkan dengan Seelen, catat di PROGRESS.md.

## Ditunda / mungkin nanti

System tray penuh, notifikasi sendiri, multi-monitor, efek blur (akrilik), pengaturan lewat GUI.
