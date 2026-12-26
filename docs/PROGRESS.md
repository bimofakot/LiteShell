# PROGRESS.md — Posisi terakhir

Perbarui file ini di akhir SETIAP sesi. Jaga tetap pendek: log sesi dan daftar uji lama ada di `docs/LOG.md`.

## Status sekarang

- Versi **0.1.1**. Bar atas (Tahap 1) dan launcher (Tahap 2) lulus uji di PC Andra. CI dan rilis otomatis berjalan.
- **Rilis `.exe` tanpa zip (D33)** sudah di-merge ke `main` (#7) dan CI hijau. `GITHUB-SETUP.md` sudah selaras. Format baru baru terpakai penuh
  saat versi naik dan rilis terbit.
- **Tahap 3 (dock)**: potongan 1 (`src/config.rs`) dan 2 (`src/win/windows_watch.rs`, `window_filter.rs`) selesai dan lulus uji.
  Potongan 3 (branch `feat/dock-ui`) sudah ditulis: `ui/dock.slint`, `src/dock.rs`, `src/dock_model.rs`, `pins.cache` lewat proses anak.
  `fmt`, `clippy -D warnings`, dan 20 tes lulus di Linux. Kode Win32 baru (`shortcuts::pin_icons`) dan tampilan dock BELUM teruji
  di Windows: menunggu build dan uji Andra. Keterbatasan yang disengaja: aplikasi non-pin tampil dengan huruf awal (ikon exe di
  proses utama dilarang D20), dock belum bisa diklik (potongan 4).
- Temuan log: satu aksi memicu banyak event beruntun (perlu debounce), urutan daftar mengikuti z-order dan berubah tiap fokus pindah,
  dan dua jendela Chrome memakai exe yang sama (perlu pengelompokan per exe). Dasar keputusan D34.
- Ikon wifi di bar terkonfirmasi terpusat. Alt+Tab terkonfirmasi beres.
- Keputusan 26 Des 2026: D31 (docs langsung ke `main`), D32 (judul/deskripsi PR blok teks, commit ringkas), D33 (rilis `.exe` tanpa zip,
  diterapkan lewat PR di atas), D34 (desain dock). Terbuka: Q13, Q14, Q15 (taskbar vs tray), Q16 (pembaruan otomatis).
- Repo: https://github.com/bimofakot/Mashell. OS uji: Windows 10 Enterprise LTSC 21H2 (build 19044.7943).
- Keterbatasan sandbox agent: `src/win/*` tidak bisa dibuild di Linux, jadi kode Win32 baru teruji lewat build Andra dan CI.

## Langkah berikutnya

1. Uji potongan 3 di Windows (PR `feat/dock-ui`), perbaiki temuan, lalu merge. Hal yang dicek: dock tampil bawah tengah dan tidak ada di taskbar/Alt+Tab,
   ikon pin muncul setelah `pins.cache` dibuat, titik dan penghitung mengikuti buka/tutup aplikasi, urutan ikon tetap, `measure.ps1` RAM.
2. Potongan 4: klik buka/aktifkan (`windows_watch::activate`), Recycle Bin.
3. Potongan ketahanan: `TaskbarCreated`, `ABN_POSCHANGED`, `ABN_FULLSCREENAPP`, naikkan lagi topmost, cek DPI (lihat ROADMAP Tahap 3).
4. Tunggu jawaban Andra soal Q16 (pembaruan otomatis) sebelum menyentuh D28.
5. Uji format rilis baru: saat versi naik berikutnya, periksa halaman rilis berisi `mashell.exe` + `mashell.exe.sha256` dan cocokkan hash dengan perintah di README.

## Pengukuran yang sudah ada

| Hal | Hasil | Sumber |
|---|---|---|
| Seelen UI (proses utama + 8 proses WebView2 miliknya) | 753,2 MB total, 627,1 MB dari WebView2, CPU 0% idle | Skrip `top` milik Andra, 24 Des 2026 |
| Mashell Tahap 2 putaran 2 (cache ikon via proses anak): sebelum / terbuka / setelah 10x buka-tutup | Private 11,10 / 11,20 / 11,30 MB, Working Set 26,60 / 30,70 / 31,00 MB, 311 handle | `measure.ps1`, 24 Des 2026 |
| Mashell Tahap 2 putaran 1 (launcher, pindai ikon di proses utama), setelah dibuka | Private 40,10 MB, Working Set 57,30 MB, 425 handle, CPU 10,2 s | `measure.ps1`, 24 Des 2026 |
| Mashell Tahap 1, bar atas berjalan (build rilis) | Private 3,40 MB, Working Set 15,20 MB, 226 handle | `measure.ps1`, 24 Des 2026 |
| Mashell Tahap 0, jendela uji 360x120, renderer software | Private 3,8 MB, Working Set 16,0 MB, 221 handle | `measure.ps1`, 24 Des 2026 |
| Mashell Tahap 0, renderer femtovg (dibuang) | Private 31,8 MB, Working Set 59,2 MB, 357 handle | idem |

## Prompt sesi berikutnya

Perbarui blok ini di akhir SETIAP sesi (dan tampilkan juga di balasan terakhir). Tempel utuh sebagai pesan pertama di chat baru.

```text
Lanjutkan proyek Mashell. Tugas: Tahap 3 dock, potongan 4, satu branch satu PR (feat/dock-click):
klik ikon dock: buka aplikasi bila belum jalan, aktifkan jendelanya bila sudah jalan, klik berulang berganti antar jendela satu exe
(windows_watch::activate, D34), lalu Recycle Bin (SHQueryRecycleBin, klik membuka folder). Slot di src/dock_model.rs perlu membawa daftar hwnd.
Sebelum mulai: tanya Andra apakah PR potongan 3 (feat/dock-ui) sudah di-merge dan CI hijau, dan apa hasil ujinya di Windows
(dock tampil, ikon pin, titik/penghitung, RAM dari measure.ps1). Bila ada temuan, perbaiki dulu di branch terpisah.

Cara kerja: baca dari project knowledge (GitHub sync). Jangan git clone kecuali benar-benar dibutuhkan, minta izin Andra dulu.
Judul dan deskripsi PR berupa blok teks mengikuti template PR, commit singkat (D32). Tanpa trailer atribusi di commit dan PR.
Status: potongan 1 sampai 3 selesai ditulis, 1 dan 2 lulus uji. Cek `git log` di main agar tidak mengulang.
Keputusan terbuka: Q13, Q14, Q15, Q16 (usul pembaruan otomatis, mengubah D28). Jangan ubah DECISIONS.md tanpa bertanya.
File kunci: AGENTS.md, docs/PROGRESS.md, docs/DECISIONS.md (D31 sampai D34), src/dock.rs, src/dock_model.rs, ui/dock.slint, src/win/windows_watch.rs.
```
