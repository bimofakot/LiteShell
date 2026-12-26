# PROGRESS.md — Posisi terakhir

Perbarui file ini di akhir SETIAP sesi. Jaga tetap pendek: log sesi dan daftar uji lama ada di `docs/LOG.md`.

## Status sekarang

- Versi **0.1.2** (dinaikkan di PR `feat/auto-update`, rilis terbit setelah merge). Bar atas (Tahap 1) dan launcher (Tahap 2) lulus uji di PC Andra. CI dan rilis otomatis berjalan.
- **Rilis `.exe` tanpa zip (D33)** sudah di-merge ke `main` (#7) dan CI hijau. `GITHUB-SETUP.md` sudah selaras. Format baru baru terpakai penuh
  saat versi naik dan rilis terbit.
- **Tahap 3 (dock)**: potongan 1 sampai 3 selesai, di-merge, dan lulus uji di Windows (27 Des 2026: dock bawah tengah, ikon pin, titik,
  penghitung, urutan tetap; RAM Private 6,40 MB, Working Set 18,50 MB). Aplikasi non-pin tampil dengan huruf awal (D20). Klik belum ada (potongan 4).
- **Pembaruan otomatis (D35, Q13 dan Q16 terjawab)** ditulis di `src/update.rs`, pil "Update X: mulai ulang" di bar, `check_updates` di config.
  Disetujui Andra 27 Des 2026 sebagai prioritas sebelum potongan 4. Lulus fmt/clippy/27 tes di Linux (SHA-256, versi, penukaran exe).
  BELUM teruji di Windows: unduhan lewat `curl.exe`, penukaran exe saat start, pil di bar. Bukti utamanya menunggu rilis setelah 0.1.2.
- Temuan log: satu aksi memicu banyak event beruntun (perlu debounce), urutan daftar mengikuti z-order dan berubah tiap fokus pindah,
  dan dua jendela Chrome memakai exe yang sama (perlu pengelompokan per exe). Dasar keputusan D34.
- Ikon wifi di bar terkonfirmasi terpusat. Alt+Tab terkonfirmasi beres.
- Keputusan 26 Des 2026: D31 (docs langsung ke `main`), D32 (judul/deskripsi PR blok teks, commit ringkas), D33 (rilis `.exe` tanpa zip,
  diterapkan lewat PR di atas), D34 (desain dock). Terbuka: Q13, Q14, Q15 (taskbar vs tray), Q16 (pembaruan otomatis).
- Repo: https://github.com/bimofakot/Mashell. OS uji: Windows 10 Enterprise LTSC 21H2 (build 19044.7943).
- Keterbatasan sandbox agent: `src/win/*` tidak bisa dibuild di Linux, jadi kode Win32 baru teruji lewat build Andra dan CI.

## Langkah berikutnya

1. Merge PR `feat/auto-update` setelah `CI OK` hijau. Rilis 0.1.2 terbit otomatis (`mashell.exe` + `.sha256`). Pasang 0.1.2 dari halaman rilis
   (cocokkan hash dengan perintah di README), jalankan, dan cek `mashell.log` (baris "cek pembaruan: sudah versi terbaru" setelah ~15 detik).
2. Bukti pembaruan: rilis versi berikutnya (0.1.3, bisa berisi potongan 4) dan biarkan 0.1.2 yang terpasang berjalan. Pil "Update 0.1.3" harus muncul,
   klik atau mulai ulang, lalu versi baru berjalan dan `mashell.exe.old` ada di sebelah exe. Pintasan bila ingin cepat: salin exe hasil build lokal
   dengan `version` di `Cargo.toml` diturunkan sementara ke `0.1.1` ke folder lain, jalankan, dan ia akan menawarkan 0.1.2.
3. Potongan 4: klik buka/aktifkan (`windows_watch::activate`), Recycle Bin.
4. Potongan ketahanan: `TaskbarCreated`, `ABN_POSCHANGED`, `ABN_FULLSCREENAPP`, naikkan lagi topmost, cek DPI (lihat ROADMAP Tahap 3).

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
Naikkan versi sendiri sesuai aturan 5b bila pantas dirilis (rilis ini sekaligus membuktikan pembaruan otomatis dari 0.1.2).
Sebelum mulai: tanya Andra apakah PR pembaruan otomatis (feat/auto-update, 0.1.2) sudah di-merge, CI hijau, rilis 0.1.2 terbit, dan hasil ujinya
(mashell.log menulis hasil cek pembaruan). Bila ada temuan, perbaiki dulu di branch terpisah.

Cara kerja: baca dari project knowledge (GitHub sync). Jangan git clone kecuali benar-benar dibutuhkan, minta izin Andra dulu.
Judul dan deskripsi PR berupa blok teks mengikuti template PR, commit singkat (D32). Tanpa trailer atribusi di commit dan PR.
Blok PowerShell: `cargo clean -p mashell` sebelum `cargo run --release`; beri nama zip bila lebih dari satu. Docs digabung ke PR yang sama.
Status: potongan 1 sampai 3 dan pembaruan otomatis selesai ditulis. Cek `git log` di main agar tidak mengulang.
Keputusan terbuka: Q14, Q15. Jangan ubah DECISIONS.md tanpa bertanya.
File kunci: AGENTS.md, docs/PROGRESS.md, docs/DECISIONS.md (D31 sampai D35), src/dock.rs, src/dock_model.rs, src/update.rs, src/win/windows_watch.rs.
```
