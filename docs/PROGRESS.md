# PROGRESS.md — Posisi terakhir

Perbarui file ini di akhir SETIAP sesi. Jaga tetap pendek: log sesi dan daftar uji lama ada di `docs/LOG.md`.

## Status sekarang

- Versi **0.1.1** (24 Des 2026). Bar atas (Tahap 1) dan launcher (Tahap 2) LULUS UJI di PC Andra. Private launcher 11,3 MB setelah 10 kali buka-tutup.
- CI dan rilis otomatis berjalan di GitHub (CI lulus, v0.1.1 terbit sebagai rilis stabil).
- **Tahap 3 (dock) sedang dikerjakan.** Potongan 1 selesai dan sudah di-commit Andra: `src/config.rs` (pin dari `config.toml`). Potongan 2 selesai ditulis, BELUM diuji di Windows: `src/win/windows_watch.rs` (`SetWinEventHook` + `EnumWindows`) dan `src/win/window_filter.rs` (penyaring jendela dan pencocokan pin, 7 tes unit lulus di Linux). Belum terhubung ke UI.
- Tanda × di bar sudah oke menurut Andra. Ikon wifi diperbaiki (26 Des): digambar dengan Path agar terpusat (D25), belum dikonfirmasi visual di Windows.
- Permintaan fitur baru dicatat di ROADMAP Tahap 5 dan disetujui sebagai DECISIONS D26 sampai D29: hapus tombol ×, autostart, sembunyikan taskbar Windows sepenuhnya, cek pembaruan, logo dan ikon. Rancangan disetujui (D26 sampai D29), dikerjakan di Tahap 5.
- Repo: https://github.com/bimofakot/Mashell. OS uji: Windows 10 Enterprise LTSC 21H2 (build 19044.7943). Toolchain terpasang di PC Andra (rustc/cargo 1.100.1, MSVC Build Tools, Windows SDK 10.0.26100).
- Aturan Andra: kalau ada error di tahap sebelumnya ia lapor dulu dan tidak menjalankan tahap berikutnya.
- Keterbatasan sandbox agent: modul `src/win/*` tidak bisa dibuild di Linux (target Windows tidak bisa dipasang, `windows` crate kosong di Linux), jadi kode Win32 baru hanya dicocokkan manual dengan sumber crate `windows` 0.101 dan baru benar-benar teruji lewat build Andra dan CI.

## Langkah berikutnya

1. Andra menguji potongan 2 (lihat di bawah) dan melaporkan hasil log.
2. Potongan 3: `ui/dock.slint` dan `src/dock.rs` (pil dock, ikon pin, titik aktif). Pola yang bisa dipakai ulang: jendela Slint tanpa bingkai + `win::window::set_tool_window` + timer pemantau di `launcher.rs`. Debounce perubahan jendela dengan `slint::Timer` di `dock.rs`.
3. Potongan 4: klik membuka/mengaktifkan aplikasi (`windows_watch::activate`), Recycle Bin (`SHQueryRecycleBin`).

## Perlu dikonfirmasi / diuji Andra

0. Alt+Tab: bar dan launcher (saat terbuka) tidak boleh muncul di daftar Alt+Tab. Perbaikan: `set_tool_window` membuang `WS_EX_APPWINDOW`. Bila masih muncul, kirim baris "gaya jendela" dari `mashell.log`.
1. Bar: ikon wifi kini di tengah, ikon lain (volume, notifikasi, pengaturan) juga terpusat. Lihat langsung dan laporkan bila masih ada yang bergeser.
2. Potongan 2: `cargo run --release -- --debug-windows`. Program memantau 30 detik lalu keluar (tidak ada jendela). Selama itu buka Notepad, tutup, pindah fokus antar jendela, lalu baca `%LOCALAPPDATA%\Mashell\mashell.log`. Yang harus terlihat:
   - `hook terpasang: 4 (diharapkan 4)`.
   - Daftar "awal" berisi jendela aplikasi yang terbuka (judul dan path exe), tanpa "Program Manager", taskbar, bar/launcher Mashell sendiri.
   - Setiap buka/tutup/ganti fokus menambah entri "perubahan #N".
   - Path exe terisi. Kosong hanya untuk program berhak admin, itu wajar.
   Tempel baris log yang relevan ke chat.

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
Lanjutkan proyek Mashell, Tahap 3 (dock), potongan 3: ui/dock.slint dan src/dock.rs (pil dock, ikon pin dari config.toml,
titik penanda aplikasi aktif memakai windows_watch + window_filter, debounce dengan slint::Timer). Satu topik satu branch satu PR.

Cara kerja: baca dari project knowledge (GitHub sync, sudah disinkronkan Andra). Jangan git clone kecuali benar-benar dibutuhkan
(build/uji/zip), dan minta izin Andra dulu sebelum clone. Sumber kebenaran ada di repo, bukan memori.
Status git: PR Alt+Tab (#4) dan docs alur PR (#5) sudah merge dan CI hijau, Alt+Tab terkonfirmasi beres. Cek `git log` di main agar tidak mengulang.
Belum terkonfirmasi: ikon bar terpusat (wifi), log `--debug-windows` (hook terpasang: 4, daftar jendela benar). Tanyakan hasilnya
ke Andra; bila gagal, perbaiki dulu sebelum potongan 3.
Keputusan terbuka: Q13 (default cek pembaruan), Q14 (gaya logo). Jangan ubah keputusan DECISIONS.md tanpa bertanya.
File kunci: AGENTS.md, docs/PROGRESS.md, docs/ARCHITECTURE.md (bagian dock), src/win/windows_watch.rs, src/win/window_filter.rs, src/config.rs.
```
