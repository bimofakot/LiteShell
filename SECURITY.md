# Kebijakan keamanan

## Versi yang didukung

Hanya rilis terbaru yang menerima perbaikan keamanan. LiteShell masih berversi 0.x.

## Melaporkan celah keamanan

**Jangan membuat issue publik untuk celah keamanan.**

Gunakan laporan privat GitHub: buka tab **Security** repositori ini, pilih **Report a vulnerability**
([tautan langsung](https://github.com/bimofakot/LiteShell/security/advisories/new)).

Sertakan versi LiteShell, versi Windows, langkah untuk mengulang, dan dampaknya. Laporan ditanggapi
dengan upaya terbaik oleh pemelihara tunggal, jadi mohon sabar. Setelah diperbaiki, celah akan dicatat
di `CHANGELOG.md` dan Anda dapat disebut sebagai pelapor bila berkenan.

## Cakupan

LiteShell berjalan lokal sebagai proses biasa:

- tidak memerlukan hak administrator,
- tidak membuat koneksi jaringan,
- tidak mengubah registry, dan tidak mengganti `explorer.exe`,
- menulis hanya ke `%LOCALAPPDATA%\LiteShell` (log dan cache aplikasi).

Hal yang masuk akal dilaporkan: eksekusi kode lewat berkas cache atau shortcut yang dibuat-buat, penyalahgunaan
`ShellExecute` untuk membuka target sembarang, kebocoran data lewat log, atau kerentanan di dependensi yang
terbawa ke biner rilis.
