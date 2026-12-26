# DECISIONS.md — Catatan keputusan

Format: keputusan, alasan, status. Perubahan keputusan ditambahkan sebagai entri baru, jangan menghapus yang lama.

## Keputusan yang sudah diambil (24 Des 2026)

| # | Keputusan | Alasan |
|---|---|---|
| D1 | Bahasa: Rust | Ringan, cepat, tanpa runtime besar. |
| D2 | Tanpa webview/Electron/Tauri | Seelen terukur 753,2 MB, 627,1 MB (sekitar 83%) berasal dari WebView2. |
| D3 | UI: Slint + crate `windows`. Logika sistem dipisah dari UI | Lebih cepat dibuat dari Direct2D murni, sudut membulat dan transparan mudah. Pemisahan logika memberi jalan pindah toolkit kalau RAM ternyata terlalu besar. |
| D4 | Urutan: bar atas → launcher → dock | Bar paling mudah dan langsung terasa. Dock paling rewel (memantau jendela). |
| D5 | Tray (ikon aplikasi latar) dan notifikasi ditunda. Kontrol musik di tahap akhir | Tray paling sulit. Wifi/volume/notifikasi cukup jadi tombol yang membuka panel bawaan Windows. |
| D6 | Satu proses dengan tiga jendela (bar, launcher, dock) | Satu runtime berarti RAM lebih kecil daripada tiga proses. |
| D7 | Dikerjakan bersama lewat chat, tanpa Qoder. Andra menjalankan build di PC-nya | Pilihan Andra. |
| D8 | Kontinuitas antar akun lewat repo GitHub + dokumen di folder `docs/` | Akun gratis bisa kena limit. Pindah akun tidak boleh membuat konteks hilang. |
| D9 | (Bagian taskbar digantikan D26.) Explorer tetap berjalan. Taskbar Windows diatur auto-hide oleh Andra, dock kita mengambang di atasnya | Tidak mengganti shell, jauh lebih aman. |
| D10 | Wallpaper bukan urusan aplikasi. Pakai wallpaper statis dari Windows | Wallpaper Andra diam, tidak perlu fitur sendiri. |
| D11 | Ikon bar memakai font Segoe MDL2 Assets bawaan Windows 10 | Nol aset tambahan, hemat ukuran. |
| D12 | Nama proyek: Mashell (lihat D23) | Dipilih Andra. |
| D13 | Target OS: Windows 10 Enterprise LTSC 2021 (21H2), build 19044.7943. API Windows 10 sampai 21H2 aman dipakai, termasuk `Windows.Media.Control` | Hasil `winver` Andra, 24 Des 2026. Menjawab Q1. |
| D14 | Toolchain: Rust target `x86_64-pc-windows-msvc` dengan Visual Studio Build Tools (workload C++ minimal). Target GNU hanya cadangan kalau MSVC bermasalah | Standar Rust di Windows, paling sedikit kejutan dengan Slint dan crate `windows`. Menjawab Q2. Status: Build Tools belum terpasang (`where link.exe` kosong). |
| D16 | Renderer Slint: `software` (CPU). Femtovg/OpenGL dibuang dari Cargo.toml | Hasil ukur Tahap 0, jendela uji 360x120 px, build rilis: software Private 3,8 MB / Working Set 16,0 MB, femtovg Private 31,8 MB / Working Set 59,2 MB. Menjawab Q3. Syarat: transparansi dan sudut membulat harus tampak benar di Windows 10 (dicek Andra). |
| D17 | Tahap 1: tombol "×" kecil di kiri bar = keluar, hotkey darurat Ctrl+Alt+Q (thread sendiri). Callback pesan appbar (fullscreen, perubahan resolusi) ditunda | Menjaga Tahap 1 kecil dan bisa diuji. Tombol kiri di screenshot aslinya belum diketahui fungsinya. |
| D18 | Launcher: hotkey Alt+Space, daftar dari shortcut Start Menu saja (tanpa UWP), ditutup lewat Esc atau saat kehilangan fokus (dipantau timer 250 ms hanya selagi terbuka), jendela di-hide bukan dihancurkan, cache ikon disk ditunda (digantikan D20) | Menjawab Q5, Q6, sebagian Q8. Menjaga Tahap 2 kecil. Dicatat sebelum ada pengukuran RAM, bisa berubah. |
| D19 | Perilaku ikon bar dari hasil uji Tahap 1 diterima apa adanya untuk saat ini. Ide lanjutan di backlog: slider volume sendiri (Core Audio), halaman pengaturan Mashell untuk ikon gear, flyout yang bisa di-toggle | Panel Windows dibuka lewat URI sehingga tidak bisa dikontrol penutupannya. |
| D20 | Pemindaian ikon dipindah ke proses anak (`mashell --build-cache`) yang menulis `%LOCALAPPDATA%\Mashell\apps.cache` lalu keluar. Proses utama hanya membaca cache. Cache dianggap basi setelah 6 jam. Warna launcher ditulis eksplisit dan Palette dipaksa dark | Uji Tahap 2: RAM naik dari 3,4 ke 40,1 MB private, dugaan kuat dari ekstensi shell yang dimuat saat mengambil ikon di proses utama. Light mode Windows membuat teks default hitam. TERBUKTI pada uji putaran 2: Private turun dari 40,1 ke 11,1 MB. |
| D21 | Versi tidak diburu. Mulai 0.1.0 (bar + launcher). PATCH sering, MINOR hanya untuk kemampuan besar yang utuh dan stabil atau perubahan yang memutus perilaku, 1.0.0 saat stabil. Tahap tidak otomatis berarti naik MINOR. `CHANGELOG.md` format Keep a Changelog berbahasa Indonesia | Permintaan Andra, 24 Des 2026 (menggantikan aturan awal "Tahap N = 0.N.x"). |
| D22 | Lisensi repo: GPL-3.0-only (sesuai opsi GPLv3 Slint). Rilis dibuat otomatis oleh `release.yml` setelah CI lulus bila versi di `Cargo.toml` naik dan tagnya belum ada, memakai artefak CI (tidak build ulang), rilis stabil (Latest), pra-rilis hanya untuk versi berakhiran seperti `-rc.1` | Lisensi dipilih agent, boleh diubah Andra. Alur rilis diubah atas permintaan Andra, 24 Des 2026. |
| D23 | Nama proyek: **Mashell**. Paket Cargo, exe, dan folder data memakai `mashell` / `Mashell`. Dependabot mengelompokkan pembaruan minor+patch per ekosistem. Semua Action dipin ke SHA penuh | Dipilih Andra, 24 Des 2026. |
| D24 | CI dipecah per job dengan gerbang `CI OK`, build dilewati untuk perubahan dokumen. Skrip CI memvalidasi argumen. Serah terima antar akun cukup lewat AGENTS.md + PROGRESS.md | Temuan SonarCloud dan permintaan Andra, 24 Des 2026. |
| D25 | Ikon wifi di bar digambar dengan elemen `Path` Slint, ikon lain tetap glyph Segoe MDL2 Assets. Mengubah D11 hanya untuk satu ikon | Glyph wifi tidak simetris di dalam kotaknya sehingga tampak bergeser. Path dihitung agar bounding box-nya tepat di tengah, dan hasil render software di sandbox menunjukkan pusatnya pas. Permintaan Andra, 26 Des 2026. |
| D26 | Sembunyikan taskbar Windows sepenuhnya (menggantikan D9 setelah dikerjakan): simpan status auto-hide awal, set auto-hide lewat `ABM_SETSTATE`, sembunyikan jendela `Shell_TrayWnd` dan `Shell_SecondaryTrayWnd`, pulihkan saat keluar normal, panic, hotkey darurat, argumen `--restore-taskbar`, dan saat pesan `TaskbarCreated` (Explorer dimulai ulang). Perlu diuji di LTSC 21H2 apakah ruang kerja layar ikut kembali | Disetujui Andra, 26 Des 2026. Risiko dari Old New Thing (2012, 2013): auto-hide adalah setelan pengguna, app yang crash sebelum memulihkan meninggalkannya rusak, dan menyembunyikan taskbar dengan `SW_HIDE` bukan cara yang dianjurkan. Tahap 5. |
| D27 | Autostart: nilai `Mashell` di `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` berisi path exe (tanpa admin), diatur lewat `config.toml` (`autostart = true`) dan argumen `--autostart on/off`. Tetap opt-in. Perubahan registry ini adalah satu-satunya yang diizinkan selain D26 | Disetujui Andra, 26 Des 2026. Tahap 5. |
| D28 | Cek pembaruan: `GET https://api.github.com/repos/bimofakot/Mashell/releases/latest` lewat WinHTTP dari crate `windows` (tanpa dependensi baru), sekali saat start lalu sehari sekali, di thread sesaat tanpa timer cepat. Bila ada versi lebih baru, pil kecil di bar menawarkan membuka halaman rilis. TIDAK mengunduh atau menimpa exe otomatis. Pengaturan `check_updates` di config | Disetujui Andra, 26 Des 2026. Nilai bawaan: lihat Q13. Tahap 5. |
| D29 | Logo dan ikon aplikasi buatan sendiri (bukan salinan aset Seelen), satu bentuk sederhana, dibuat sebagai SVG lalu diekspor ke `.ico` berisi 16, 24, 32, 48, dan 256 px, disematkan ke exe lewat `build.rs` dengan crate build-dependency khusus Windows (`winresource`, butuh `rc.exe` dari Windows SDK yang sudah terpasang). Tidak menambah RAM saat berjalan | Disetujui Andra, 26 Des 2026. Gaya logo: lihat Q14. Tahap 5. |
| D30 | Alur git: satu topik satu branch satu PR, di-squash merge ke `main` setelah `CI OK` hijau, judul dan deskripsi PR disesuaikan dengan isi akhir, branch dihapus dan `main` lokal disinkronkan. Agent memberi perintah sebagai blok PowerShell (here-string untuk pesan commit dan PR). Commit tanpa trailer atribusi dan tanpa menyebut nama model. Detail di AGENTS.md bagian 4a dan 5 | Permintaan Andra, 26 Des 2026. |
| D31 | Perubahan yang hanya menyentuh `.md` atau isi `docs/` langsung di-push ke `main` tanpa branch dan PR. Kode, workflow, dan skrip tetap lewat PR (D30) | Permintaan Andra, 26 Des 2026. Admin repo sudah masuk bypass list ruleset `main`. |
| D32 | Serah hasil: judul dan deskripsi PR di satu blok teks di chat mengikuti `pull_request_template.md`, tanpa `Set-Clipboard` (mengubah AGENTS 4a). Pesan commit: subjek maks 72 karakter, badan 2 sampai 4 baris berisi apa dan kenapa | Permintaan Andra, 26 Des 2026. Mudah dibaca Andra, senior, dan tim. |
| D33 | Rilis berisi `mashell.exe` dan satu berkas `.sha256`, tanpa zip. Catatan rilis memuat tautan ke LICENSE dan README. Kode sumber tetap tersedia lewat arsip otomatis GitHub (syarat GPL). Status: disetujui, diterapkan lewat PR workflow (`package.py`, `verify.py`, `ci.yml`, `release.yml`) | Permintaan Andra, 26 Des 2026. Isi zip hanya salinan berkas repo. |
| D34 | Dock: ikon pin dibuat oleh proses anak `--build-cache` ke berkas terpisah (`pins.cache`), proses utama hanya membaca (pin tanpa ikon tampil dengan huruf awal). Jendela dikelompokkan per exe dengan penghitung, klik berulang berganti antar jendela. Urutan ikon tetap: pin sesuai `config.toml`, lalu aplikasi lain. Urutan z-order dari `windows_watch` tidak dipakai langsung | Disetujui Andra, 26 Des 2026. Alasan: konsisten dengan D20 (RAM) dan log `--debug-windows` (urutan berubah tiap fokus pindah, Chrome muncul dua kali). |
| D35 | Pembaruan otomatis (menggantikan D28 yang hanya memberi tahu): cek `releases/latest` di GitHub sekali ~15 detik setelah start lalu sehari sekali, unduh `mashell.exe` dan `mashell.exe.sha256` dari rilis yang sama lewat `curl.exe` bawaan Windows 10 (HTTPS saja, tanpa dependensi baru dan tanpa kode Win32 baru), cocokkan SHA-256, simpan di `%LOCALAPPDATA%\Mashell\update\`. Exe ditukar saat Mashell dimulai berikutnya (exe lama diganti nama `mashell.exe.old`, dikembalikan bila gagal) atau lewat pil "Update X: mulai ulang" di bar. Hanya rilis stabil. `check_updates = false` di bagian atas `config.toml` mematikannya, bawaan aktif (menjawab Q13 dan Q16). SHA-256 melindungi dari unduhan rusak, bukan dari rilis yang dipalsukan di akun GitHub | Disetujui Andra, 27 Des 2026: ingin pembaruan dinyalakan dulu agar rilis berikutnya bisa dibuktikan langsung. Dipilih `curl.exe` karena ada di Windows 10 LTSC dan menghindari FFI WinHTTP yang tidak bisa diuji di sandbox Linux. |
| D15 | Repo: https://github.com/bimofakot/Mashell | Dibuat Andra, 24 Des 2026. |

## Pertanyaan terbuka

| # | Pertanyaan | Kapan diputuskan |
|---|---|---|
| Q1 | TERJAWAB, lihat D13 (LTSC 2021, build 19044.7943) | selesai |
| Q2 | TERJAWAB, lihat D14 (pasang MSVC Build Tools) | selesai |
| Q3 | TERJAWAB, lihat D16 (software) | selesai |
| Q4 | LISENSI TERJAWAB (D22). Repo publik, lisensi GPL-3.0-only | selesai |
| Q5 | TERJAWAB, lihat D18 | selesai |
| Q6 | TERJAWAB untuk v1, lihat D18 | selesai |
| Q7 | Foto profil di launcher dan bar: ambil dari akun Windows atau pakai inisial? | Tahap 1/2 |
| Q8 | TERJAWAB: jendela disembunyikan, bukan dihancurkan (ROADMAP Tahap 2) | selesai |
| Q9 | TERJAWAB, lihat D26 | selesai |
| Q10 | TERJAWAB, lihat D28 | selesai |
| Q11 | TERJAWAB, lihat D27 | selesai |
| Q12 | TERJAWAB, lihat D29 | selesai |
| Q13 | TERJAWAB, lihat D35 (aktif) | selesai |
| Q14 | Gaya logo Mashell (bentuk, warna, kesan). Agent bisa mengajukan 2 sampai 3 usulan SVG | Tahap 5 |
| Q15 | Taskbar disembunyikan sepenuhnya (D26) tetapi system tray ditunda (D5): ikon aplikasi latar jadi tidak terjangkau. Pilihan: tetap auto-hide (D9), atau tray minimal sendiri. Seelen UI menutup celah ini dengan plugin tray | Sebelum Tahap 5 mengerjakan D26 |
| Q16 | TERJAWAB, lihat D35 (unduh dan tukar otomatis) | selesai |
