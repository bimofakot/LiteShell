# Panduan serah terima: ganti akun Claude saat limit habis

Claude di akun baru **tidak ingat** percakapan di akun lama. Semua ingatan proyek ada di repo
(`AGENTS.md`, `docs/`). Tugas Anda hanya memastikan repo mutakhir, lalu memberi Claude baru paket konteks.

## 1. Tanda limit hampir habis

- Muncul peringatan sisa pesan, atau jawaban Claude mulai terpotong.
- Percakapan sudah sangat panjang (puluhan pertukaran pesan dan banyak berkas).

Jangan menunggu sampai benar-benar habis. Lakukan langkah 2 begitu tanda pertama muncul.

## 2. Kebiasaan sehari-hari (supaya serah terima selalu mudah)

- Setelah tiap paket zip dari Claude diterapkan dan diuji: **commit dan push**.
- Pastikan `docs/PROGRESS.md` mencatat posisi terakhir. Minta Claude: "perbarui PROGRESS.md sebelum limit".
- Laporkan hasil uji di chat, supaya Claude menulisnya ke PROGRESS.md.

## 3. Daftar periksa sebelum pindah akun

1. `git status`: tidak ada perubahan yang belum di-commit. Jika ada, commit dulu (atau catat di pesan).
2. `git push`.
3. Dari folder repo jalankan:
   ```powershell
   pwsh scripts/handoff.ps1
   ```
   Ini membuat `handoff-pack.md` (tidak ikut ke Git) berisi aturan kerja, posisi terakhir, roadmap, keputusan,
   arsitektur, status git, dan 10 commit terakhir.
4. Kumpulkan hal yang belum tercatat: error terakhir, isi log
   (`%LOCALAPPDATA%\LiteShell\liteshell.log`), tangkapan layar bila masalahnya visual.

## 4. Yang diberikan ke Claude di akun baru

Buka chat baru lalu lampirkan:

| Lampiran | Wajib? |
|---|---|
| `handoff-pack.md` | Ya |
| `docs/reference/screenshot-target.png` | Ya bila pekerjaan menyangkut tampilan |
| Log atau teks error terakhir | Bila ada masalah |
| Tangkapan layar masalah | Bila visual |
| Tautan repo: https://github.com/bimofakot/LiteShell | Ya, sebutkan di pesan |

Lalu tempel pesan ini dan isi bagian dalam kurung siku:

```text
Saya melanjutkan proyek LiteShell dari akun Claude lain karena limit habis.
Repo: https://github.com/bimofakot/LiteShell
Lampiran handoff-pack.md berisi semua aturan dan konteks. Baca dulu seluruhnya.

Posisi saya: [contoh: Tahap 2 lulus uji, v0.1.0 sudah di-push, saya mau lanjut Tahap 3 dock]
Masalah terakhir: [tempel error/log, atau tulis "tidak ada"]
Yang saya mau sekarang: [contoh: kerjakan Tahap 3 sesuai ROADMAP]

Aturan: jawab bahasa Indonesia, pesan commit rinci, jangan ubah keputusan di DECISIONS.md tanpa bertanya,
dan jangan bilang sudah menguji sesuatu di Windows yang belum saya uji.
```

Jika Claude baru tidak bisa membuka tautan GitHub, `handoff-pack.md` sudah cukup. Jika perlu melihat berkas
kode tertentu, tempel atau lampirkan berkas itu (misalnya `src/launcher.rs`).

## 5. Templat laporan uji (supaya Claude cepat paham)

```text
Versi: 0.1.x (lihat Cargo.toml)
Perintah: cargo run --release
Hasil build: [berhasil / error + teks lengkap]
Yang diuji dan hasilnya:
- [x] contoh yang lulus
- [ ] contoh yang gagal: [penjelasan singkat]
RAM (scripts/measure.ps1, kolom Private_MB): [angka]
Log: [tempel bagian relevan]
```

## 6. Jebakan umum

- **Perubahan tidak terasa setelah menerapkan zip:** jalankan `cargo clean -p liteshell` lalu `cargo run --release`
  (output Slint lama bisa tersangkut).
- **Zip menimpa docs:** sebelum commit, periksa `git diff docs/` agar catatan Anda tidak hilang.
- **Jangan jalankan tahap berikutnya** sebelum tahap sebelumnya lulus. Laporkan error dulu.
- **Claude baru tidak tahu hasil uji** yang hanya Anda sebut di chat lama. Pastikan ada di `docs/PROGRESS.md`
  atau di bagian "Pesan saya".
- **Versi:** jangan menaikkan versi tanpa alasan. Aturan di `CHANGELOG.md`. Menaikkan `version` di
  `Cargo.toml` yang masuk ke `main` memicu rilis otomatis.
