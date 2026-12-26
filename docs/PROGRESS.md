# PROGRESS.md — Posisi terakhir

Perbarui file ini di akhir SETIAP sesi. Jaga tetap pendek: log sesi dan daftar uji lama ada di `docs/LOG.md`.

## Status sekarang

- Versi **0.1.1**. Bar atas (Tahap 1) dan launcher (Tahap 2) lulus uji di PC Andra. CI dan rilis otomatis berjalan.
- **PR rilis `.exe` tanpa zip (D33)** sudah disiapkan (branch `ci/rilis-exe`, menunggu CI hijau dan merge): `package.py`, `verify.py`, `report.py`,
  `ci.yml`, `release.yml`, README, CHANGELOG. Teruji di sandbox: `package.py` dan `verify.py` (jalur sukses, SHA tidak cocok, path keluar
  folder, versi salah), YAML kedua workflow valid. Belum teruji di Actions: format baru baru terpakai penuh saat versi naik dan rilis terbit.
- **Tahap 3 (dock)**: potongan 1 (`src/config.rs`) dan potongan 2 (`src/win/windows_watch.rs`, `window_filter.rs`) selesai. Potongan 2 LULUS UJI
  `--debug-windows` (26 Des 2026): hook terpasang 4, daftar jendela benar, buka/tutup/fokus tercatat. Keduanya belum terhubung ke UI.
- Temuan log: satu aksi memicu banyak event beruntun (perlu debounce), urutan daftar mengikuti z-order dan berubah tiap fokus pindah,
  dan dua jendela Chrome memakai exe yang sama (perlu pengelompokan per exe). Dasar keputusan D34.
- Ikon wifi di bar terkonfirmasi terpusat. Alt+Tab terkonfirmasi beres.
- Keputusan 26 Des 2026: D31 (docs langsung ke `main`), D32 (judul/deskripsi PR blok teks, commit ringkas), D33 (rilis `.exe` tanpa zip,
  diterapkan lewat PR di atas), D34 (desain dock). Terbuka: Q13, Q14, Q15 (taskbar vs tray), Q16 (pembaruan otomatis).
- Repo: https://github.com/bimofakot/Mashell. OS uji: Windows 10 Enterprise LTSC 21H2 (build 19044.7943).
- Keterbatasan sandbox agent: `src/win/*` tidak bisa dibuild di Linux, jadi kode Win32 baru teruji lewat build Andra dan CI.

## Langkah berikutnya

1. Merge PR rilis `.exe` setelah `CI OK` hijau. Setelah merge (docs langsung ke `main`, D31): selaraskan `docs/GITHUB-SETUP.md`
   (bagian "Alur CI dan rilis" masih menyebut zip) dan tandai D33 di ROADMAP bila perlu. Jangan ubah DECISIONS.md tanpa bertanya.
2. Potongan 3 dock: `ui/dock.slint`, `src/dock.rs`, ikon pin lewat proses anak ke `pins.cache` (D34), pengelompokan per exe, debounce `slint::Timer`.
3. Potongan 4: klik buka/aktifkan (`windows_watch::activate`), Recycle Bin.
4. Potongan ketahanan: `TaskbarCreated`, `ABN_POSCHANGED`, `ABN_FULLSCREENAPP`, naikkan lagi topmost, cek DPI (lihat ROADMAP Tahap 3).
5. Tunggu jawaban Andra soal Q16 (pembaruan otomatis) sebelum menyentuh D28.
6. Uji format rilis baru: saat versi naik berikutnya, periksa halaman rilis berisi `mashell.exe` + `mashell.exe.sha256` dan cocokkan hash dengan perintah di README.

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
Lanjutkan proyek Mashell. Tugas: Tahap 3 dock, potongan 3, satu branch satu PR (feat/dock-ui):
ui/dock.slint dan src/dock.rs (pil dock, ikon pin dari config.toml lewat proses anak ke pins.cache, pengelompokan per exe dengan
penghitung, urutan ikon tetap, titik aplikasi aktif dari windows_watch + window_filter, debounce slint::Timer). Lihat D34.
Sebelum mulai: tanya Andra apakah PR rilis .exe tanpa zip (D33, branch ci/rilis-exe) sudah di-merge dan CI hijau. Bila sudah,
sync Project lalu selaraskan docs/GITHUB-SETUP.md (bagian alur rilis masih menyebut zip), langsung ke main (D31).

Cara kerja: baca dari project knowledge (GitHub sync). Jangan git clone kecuali benar-benar dibutuhkan, minta izin Andra dulu.
Judul dan deskripsi PR berupa blok teks mengikuti template PR, commit singkat (D32).
Status: potongan 1 dan 2 selesai, potongan 2 lulus uji --debug-windows. Cek `git log` di main agar tidak mengulang.
Keputusan terbuka: Q13, Q14, Q15, Q16 (usul pembaruan otomatis, mengubah D28). Jangan ubah DECISIONS.md tanpa bertanya.
File kunci: AGENTS.md, docs/PROGRESS.md, docs/DECISIONS.md (D31 sampai D34), src/win/windows_watch.rs, src/win/window_filter.rs, src/config.rs.
```
