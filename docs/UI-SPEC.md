# UI-SPEC.md — Deskripsi tampilan target

Referensi gambar: `docs/reference/screenshot-target.png` (layar 1920x1080). Ukuran di bawah adalah perkiraan dari screenshot, boleh disesuaikan. Tampilan ini mirip Seelen UI. Kita membuat gaya yang mirip, tapi ikon dan aset memakai milik kita sendiri (font Segoe MDL2 Assets), bukan salinan aset Seelen.

## Gaya umum

- Latar panel gelap hampir hitam (sekitar `#1a1a1a`), sudut membulat, teks putih, font tebal sedang.
- Warna aksen ungu untuk pilihan/fokus.
- Wallpaper statis di belakang, bukan urusan aplikasi.

## Bar atas (tinggi sekitar 32 px)

Semua elemen berupa "pil" gelap kecil dengan sudut membulat penuh, jarak antar pil rapat.

- Kiri: tombol kecil bertanda minus, pil "Apps Menu", pemisah tegak.
- Tengah: pil CPU (ikon chip + "29%"), pil tanggal dan jam ("Thursday 24 Dec, 01:59"), pil RAM (ikon + "5GB / 8GB").
- Kanan: satu pil berisi ikon: status/asisten, wifi, volume, notifikasi, pengaturan cepat. Di sebelahnya pil foto profil kecil + nama user ("andra").

## Launcher (panel tengah, sekitar 1036 x 574 px)

- Panel gelap, sudut membulat, di tengah layar.
- Header: teks redup "Applications" di kiri, tombol "All Apps" di kanan.
- Grid 7 kolom. Tiap sel: kotak ikon gelap membulat (sekitar 78 px) berisi ikon aplikasi, nama aplikasi di bawahnya (maksimal dua baris, rata tengah).
- Sel terpilih: bingkai ungu dengan sudut membulat.
- Footer: foto profil kecil + nama user di kiri, tiga tombol ikon di kanan (pengaturan, power, layar penuh).

Isi contoh di screenshot: OneDrive, Google Chrome, ONLYOFFICE, Spotify, Command Prompt, Windows Terminal, Notepad++, Mister Download Manager, Visual Studio Code, Peace, Antigravity, YouTube, YouTube Music, Gemini Notebook, Gemini.

## Dock (bawah tengah, sekitar 440 x 55 px)

- Pil gelap agak transparan, mengambang sedikit di atas tepi bawah.
- Dari kiri: logo menu/peluncur, File Explorer, Chrome, YouTube Music, Terminal, kartu musik, Recycle Bin.
- Titik kecil di bawah ikon menandai aplikasi yang sedang berjalan.
- Kartu musik (sekitar 135 px): sampul album kecil di kiri, judul lagu terpotong dengan elipsis, tiga tombol mungil (sebelumnya, jeda, berikutnya).

## Catatan perilaku

- Launcher dibuka dari "Apps Menu" dan hotkey, ditutup dengan Esc atau klik di luar.
- Tidak ada animasi yang berjalan terus saat idle.
- Mashell tidak muncul di taskbar maupun Alt+Tab (tool window) dan tidak membuat ikon di system tray.
- Semua ikon di bar harus terpusat di dalam kotaknya (vertikal dan horizontal). Ikon wifi digambar dengan Path (D25).
- Tombol × di kiri bar hanya sementara, dihapus saat sudah stabil (ROADMAP Tahap 5).
