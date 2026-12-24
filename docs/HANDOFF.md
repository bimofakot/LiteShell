# Pindah sesi atau akun Claude

Claude di sesi atau akun baru tidak ingat percakapan lama. Ingatan proyek ada di repo:
**`AGENTS.md`** (aturan kerja) dan **`docs/PROGRESS.md`** (posisi terakhir). Cukup itu.

## Sebelum pindah (kira-kira 2 menit)

1. Commit dan push semua perubahan.
2. Minta Claude yang lama: "perbarui docs/PROGRESS.md sebelum limit", lalu commit dan push hasilnya.
3. Siapkan teks error terakhir atau hasil uji bila ada.

## Pesan pertama di chat baru

```text
Saya melanjutkan proyek Mashell dari sesi/akun Claude lain.
Repo: https://github.com/bimofakot/Mashell
Baca dulu AGENTS.md dan docs/PROGRESS.md di repo (kalau tidak bisa dibuka, saya lampirkan),
lalu lanjutkan dari posisi di PROGRESS.md.

Yang saya mau sekarang: [contoh: lanjut Tahap 3, dock]
Error/hasil uji terakhir (kalau ada): [tempel di sini]
```

Lampirkan `AGENTS.md` dan `docs/PROGRESS.md` bila Claude baru tidak bisa membuka repo. Lampirkan
`docs/reference/screenshot-target.png` bila pekerjaannya soal tampilan.

## Templat laporan uji

```text
Versi: 0.1.x (lihat Cargo.toml)
Build: [berhasil / error + teks lengkap]
Yang diuji:
- [x] yang lulus
- [ ] yang gagal: [penjelasan singkat]
RAM (scripts/measure.ps1, kolom Private_MB): [angka]
```

Error dari GitHub Actions: salin blok **Salin ke Claude** dari ringkasan run yang merah.

## Jebakan umum

- Perubahan tidak terasa setelah menerapkan zip: `cargo clean -p mashell`, lalu `cargo run --release`.
- Sebelum commit, cek `git diff docs/` agar catatan Anda tidak tertimpa.
- Jangan jalankan tahap berikutnya sebelum tahap sebelumnya lulus.
- Hasil uji yang hanya disebut di chat lama tidak diketahui Claude baru. Pastikan ada di `docs/PROGRESS.md`.
