## Ringkasan

<!-- Apa yang berubah dan kenapa? Tautkan issue bila ada: "Menutup #123". -->

## Jenis perubahan

- [ ] Perbaikan bug
- [ ] Fitur baru
- [ ] Refaktor / performa
- [ ] Dokumentasi / CI

## Cara menguji

<!-- Langkah yang Anda jalankan di Windows, dan apa yang terlihat. -->

## Daftar periksa

- [ ] `cargo fmt --all -- --check` dan `cargo clippy --all-targets -- -D warnings` bersih
- [ ] Panggilan Win32 hanya di `src/win/`, dengan komentar alasan untuk tiap `unsafe`
- [ ] Pemakaian RAM diukur dengan `scripts/measure.ps1` bila menyentuh UI atau pemindaian
- [ ] `CHANGELOG.md` diperbarui (bagian `[Belum dirilis]`, atau bagian versi baru bila merilis)
- [ ] Bila menaikkan versi: `Cargo.toml` dan `Cargo.lock` ikut berubah
- [ ] Dokumen di `docs/` ikut diperbarui bila keputusan atau cara kerja berubah
