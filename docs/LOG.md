# LOG.md — Arsip sesi dan daftar uji lama

Arsip. Posisi terkini ada di `PROGRESS.md`. Entri terbaru di atas.

## Log sesi

### 26 Des 2026 (siang) — Alt+Tab, alur PR, prompt sesi
- Andra melaporkan Mashell masih muncul di Alt+Tab. Penyebab: winit memberi `WS_EX_APPWINDOW` ke jendela tanpa owner dan menulis ulang gaya jendela saat flag berubah. `set_tool_window` kini membuang `APPWINDOW`, launcher menerapkannya tiap tampil (branch `fix/bar-alt-tab`).
- Q9 sampai Q12 disetujui jadi D26 sampai D29. Alur PR + squash merge dicatat sebagai D30. Q13 (default cek update) dan Q14 (gaya logo) terbuka.
- `docs/HANDOFF.md` ternyata belum terhapus di repo, dihapus lewat `_hapus.txt`.
- Semua dokumen: sebutan nama model diganti "agent". Prompt akhir sesi kini spesifik dan tersimpan di PROGRESS.md.

### 26 Des 2026 — Potongan 2 dock, perbaikan wifi, alur serah
- Ikon wifi digambar dengan `Path` Slint. Render headless software di sandbox: pusat ink tepat di tengah sel (x dan y). Path ternyata aktif di renderer software (fitur `path` ikut `std`).
- `windows_watch.rs` + `window_filter.rs` (potongan 2). Probe Linux untuk `windows` crate gagal (crate itu kosong di Linux dan `windows-strings` butuh `std::os::windows`), jadi pencocokan tipe dilakukan manual terhadap sumber crate 0.101.
- Riset (sumber di DECISIONS Q9, Q12): panduan konstruksi ikon Microsoft (ukuran 16/24/32/48/256), embed ikon lewat `winresource`/`embed-resource` (butuh `rc.exe`), dan peringatan Raymond Chen soal menyembunyikan taskbar.
- Aturan baru dari Andra: commit tanpa trailer atribusi dan tanpa menyebut nama model (tulis "agent"). Zip diterapkan lewat `scripts/apply-zip.ps1`.

### 25 Des 2026 — Tahap 3 dimulai
- Potongan 1: `src/config.rs` membaca pin dock dari `%APPDATA%\Mashell\config.toml`, 6 tes unit lulus di Linux, clippy bersih. Parser sendiri, tanpa dependensi baru.
- Sandbox agent tidak bisa memasang target Windows (jaringan dibatasi), jadi modul `win/*` hanya teruji lewat build Andra dan CI.
- Dokumen dirapikan: PROGRESS.md dipangkas, arsip pindah ke LOG.md, HANDOFF.md digabung ke `docs/PANDUAN-ANDRA.md`, AGENTS.md mendapat bagian cara serah hasil dan gaya commit baru.

### 24 Des 2026 — Hasil uji Tahap 2 putaran 1 dan perbaikannya
Lulus: Alt+Space membuka, Esc dan Alt+Tab menutup, pencarian ketik langsung, panah dan Enter, konfirmasi dua klik di tombol power.
Masalah dan perbaikan (menunggu uji ulang):
- Tombol "Apps Menu" tidak membuka launcher. Penyebab: TouchArea ditaruh sebagai anak di dalam HorizontalLayout pil, jadi hanya menutupi sebagian kecil. Perbaikan: Pill punya `clickable`/`clicked` dengan TouchArea di luar layout.
- Teks hitam di panel gelap (Windows light mode): warna dibuat eksplisit di semua teks, `Palette.color-scheme` dipaksa dark.
- Kolom pencarian tak terlihat: dibuat kolom dengan latar, border, ikon kaca pembesar, placeholder "Ketik untuk mencari", border ungu saat berisi.
- Ikon footer redup: tombol diberi latar #2a2a2a, ikon putih 16 px.
- Ikon kosong (Access, Administrative Tools, Benchmark, Calculator, Component Services): ditambah jalur cadangan lewat daftar gambar sistem (`SHGetImageList` 48 px). Gambar yang sepenuhnya hitam/kosong kini dianggap gagal. Nama aplikasi yang tetap gagal dicatat di log: "ikon kosong untuk: ...".
- RAM 40,1 MB: pemindaian ikon dipindah ke proses anak, lihat D20.
Catatan metode: modul Win32 baru lolos type-check hanya lewat probe terpisah, `shortcuts.rs` sempat salah impor dan tertangkap di sana.

### 24 Des 2026 — Hasil uji Tahap 1 (lulus)
- Bar tampil, jam/CPU/RAM/user update tiap detik, jendela maksimal berhenti di bawah bar, tombol × dan Ctrl+Alt+Q keluar dengan bersih, tidak ada ikon di taskbar, klik di bar tidak merebut fokus.
- Log: appbar terdaftar di (0, 32) pada dua run pertama karena bar Seelen UI masih menempati 32 px teratas, lalu (0, 0) setelah Seelen ditutup. Itu perilaku benar (ABM_QUERYPOS menggeser posisi).
- Catatan perilaku: wifi (`ms-availablenetworks:`) dan notifikasi (`ms-actioncenter:`) terbuka, tapi klik kedua tidak menutup flyout. Volume (`ms-settings:sound`) membuka jendela Settings penuh, bukan slider mini. Pengaturan (`ms-settings:`) membuka Settings.
- Ide lanjutan (belum diputuskan): slider volume sendiri lewat Core Audio, halaman pengaturan Mashell sendiri untuk ikon gear, toggle flyout.

### 24 Des 2026 — Perencanaan
- Alternatif yang ada diteliti: YASB, GlazeWM, komorebi, OpenTaskbar, Zebar. Keputusan: buat sendiri dengan Rust tanpa webview.
- Keputusan D1-D12 dicatat di DECISIONS.md.
- Dokumen panduan dibuat: AGENTS.md, ROADMAP.md, ARCHITECTURE.md, DECISIONS.md, UI-SPEC.md.

## Daftar uji tahap lama (arsip, semuanya sudah lulus)

## Tahap 2, uji yang harus dilakukan Andra (setelah Tahap 1 lolos)

1. `cargo run --release`. Log mencatat "N aplikasi ditemukan".
2. Klik "Apps Menu" atau tekan Alt+Space: panel launcher muncul di tengah layar dan menerima keyboard.
3. Ikon dan nama aplikasi tampil benar (catat yang ikonnya kosong/salah). Ketik huruf untuk mencari, Backspace menghapus.
4. Panah/Enter memilih dan membuka aplikasi, Esc menutup, klik jendela lain menutup.
5. Tombol power: Kunci dan Tidur langsung jalan, Restart/Matikan butuh klik dua kali. JANGAN langsung klik dua kali Restart/Matikan saat ada pekerjaan belum disimpan.
6. Ukur RAM sebelum dan sesudah launcher dibuka-tutup 10 kali (target total di bawah 50 MB private).

Batasan v1: ikon belum di-cache ke disk, tombol "All Apps" hanya hiasan, tombol layar penuh belum ada, ukuran panel tetap 1036x574, hanya shortcut Start Menu.

## Tahap 1, uji yang harus dilakukan Andra

1. `cargo run --release` (log di `%LOCALAPPDATA%\Mashell\mashell.log`, tidak ada jendela konsol di build rilis).
2. Bar tampil di atas layar, jam/CPU/RAM/nama user terisi dan berubah tiap detik.
3. Buka jendela lalu maksimalkan: jendela tidak boleh menutupi bar.
4. Klik ikon wifi, volume, notifikasi, pengaturan: catat mana yang berhasil membuka panel (URI `ms-availablenetworks:`, `ms-settings:sound`, `ms-actioncenter:`, `ms-settings:` belum terverifikasi di LTSC).
5. Keluar lewat tombol × di kiri atau Ctrl+Alt+Q: ruang layar kembali penuh.
6. Ukur RAM (`pwsh scripts/measure.ps1`), target di bawah 25 MB private.
7. Pastikan bar tidak muncul di taskbar dan klik di bar tidak merebut fokus.

Batasan yang diketahui: belum menangani pesan callback appbar (aplikasi fullscreen/perubahan resolusi), hanya monitor utama, taskbar Windows di bawah dibiarkan seperti biasa.

## Tahap 0, kemajuan

- [x] Proyek uji Slint 1.19.1 dibuat dan lolos `cargo check` + `clippy` di Linux. BELUM pernah dibuild di Windows.
- [x] Build dan jalankan di PC Andra: berhasil.
- [x] Ukur RAM renderer: software 3,8 MB private (WS 16,0), femtovg 31,8 MB private (WS 59,2).
- [x] Putuskan renderer (Q3): software, femtovg dibuang dari Cargo.toml (D16).
- [x] Konfirmasi visual: sudut jendela uji transparan dan anti-alias di Windows 10 (dikonfirmasi Andra).

Cara ukur: dua renderer dikompilasi sekaligus. Di PowerShell (buka Developer PowerShell atau PowerShell biasa):

```
cargo build --release
$env:SLINT_BACKEND = "winit-software"; Start-Process .\target\release\mashell.exe
# tunggu 10 detik, lalu: pwsh scripts/measure.ps1   (catat Private_MB), klik jendela untuk menutup
$env:SLINT_BACKEND = "winit-femtovg"; Start-Process .\target\release\mashell.exe
# ulangi pengukuran
Remove-Item Env:SLINT_BACKEND
