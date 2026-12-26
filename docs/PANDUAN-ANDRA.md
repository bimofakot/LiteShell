# PANDUAN-ANDRA.md — Catatan untuk Andra

File ini untuk pemilik proyek, bukan untuk Claude. Isinya semua hal yang perlu dilakukan sendiri:
alur harian, menyiapkan akun Claude, dan pindah akun. Salinan acuan teks Project ada di sini, jadi
akun mana pun bisa disamakan dengan menyalin dari file ini.

## 1. Alur harian

1. Minta Claude mengerjakan tugas. Hasilnya: satu zip `mashell-<topik>.zip` berisi file yang berubah, perintah uji, dan pesan commit.
2. Terapkan zip dengan satu perintah dari folder repo. Skrip mengekstrak ke folder sementara, menyalin ke repo,
   menghapus file yang terdaftar di `_hapus.txt` (lewat `git rm`), lalu menghapus zip dan folder sementara:

   ```powershell
   pwsh scripts/apply-zip.ps1
   ```

   Otomatis memakai `mashell-*.zip` terbaru di folder Downloads. Zip di lokasi lain: `-Zip "C:\path\nama.zip"`.
   Di akhir skrip menampilkan `git status --short`. Pastikan hanya file yang disebut Claude yang berubah.
   Satu kali saja: sebelum skrip ini ada di repo, salin `scripts/apply-zip.ps1` dari zip pertama ke folder `scripts/` secara manual.
3. Uji:

   ```powershell
   cargo fmt --check
   cargo clippy --all-targets
   cargo test
   cargo run --release
   ```

   Lalu lakukan uji manual yang ditulis Claude. Bila ada yang gagal, jangan commit, lapor ke Claude (lihat templat di bagian 4).
4. Commit memakai pesan dari Claude. Cara paling aman untuk pesan multi-baris: simpan pesan ke file di luar repo, lalu

   ```powershell
   git add <file yang disebut Claude>
   git commit -F "$env:TEMP\pesan.txt"
   git push
   ```

   Standar pesan commit ada di `AGENTS.md` bagian 5. Bila Claude memberi lebih dari satu commit, `git add` per commit sesuai daftar file.
5. Tunggu CI hijau di tab Actions. Bila merah, salin blok **Salin ke Claude** dari ringkasan run.

## 2. Menyiapkan akun Claude (sekali per akun)

1. **Buat Project** bernama `Mashell`.
2. **Isi Project instructions** dengan teks ini (acuan tunggal, salin persis). Aturan kerja yang sebenarnya ada di `AGENTS.md`,
   jadi teks ini sengaja pendek dan tidak perlu diubah saat aturan berubah.

   ```text
   Proyek Mashell: pengganti Seelen UI ringan untuk Windows 10 LTSC, Rust + Slint, tanpa webview.
   Bahasa: Indonesia, santai tapi jelas.
   Awal sesi: baca AGENTS.md lalu docs/PROGRESS.md di repo bimofakot/Mashell, ringkas posisi
   3-5 kalimat, lalu lanjutkan tugas berikutnya. Jangan ubah keputusan di docs/DECISIONS.md tanpa bertanya.
   Aturan lengkap, cara menyerahkan hasil (zip file yang berubah + pesan commit), dan gaya commit
   ada di AGENTS.md. Ikuti itu.
   ```

   Catatan: sumber di internet berbeda soal apakah akun gratis boleh mengisi instruksi Project. Bila kolomnya terkunci,
   tempel teks yang sama sebagai pesan pertama di chat.
3. **Sambungkan GitHub**: claude.ai, Settings, Connectors, GitHub, Connect (https://claude.ai/customize/connectors/integration-github).
   Bila repo privat tidak muncul, beri akses lewat GitHub App yang ditawarkan.
4. **Tambahkan repo ke Project**: di kotak project knowledge klik `+`, pilih GitHub, pilih `bimofakot/Mashell`, branch `main`.
   Folder `docs/reference/` (screenshot) boleh dikecualikan lewat "Configure files". Sync ini hanya salinan baca;
   Claude tetap mengedit lewat clone-nya sendiri di sandbox.
5. **Tekan "Sync now"** setiap kali setelah push, supaya salinan di Project tidak basi. Sync tidak otomatis.
6. **Pesan pertama di chat baru** (ganti bagian dalam kurung siku):

   ```text
   Saya melanjutkan proyek Mashell.
   Repo: https://github.com/bimofakot/Mashell
   Baca dulu AGENTS.md dan docs/PROGRESS.md, lalu lanjutkan dari posisi di PROGRESS.md.

   Yang saya mau sekarang: [contoh: lanjut Tahap 3, dock]
   Hasil uji/error terakhir (kalau ada): [tempel di sini]
   ```

   Bila Claude tidak bisa membuka repo, lampirkan `AGENTS.md` dan `docs/PROGRESS.md`. Lampirkan
   `docs/reference/screenshot-target.png` bila pekerjaannya soal tampilan.

## 3. Pindah akun Claude (limit, atau ganti akun)

Project, memori, dan riwayat chat terikat ke akun dan tidak ikut pindah. Yang ikut hanya repo.

Sebelum pindah (sekitar 2 menit):
1. Minta Claude lama: "perbarui docs/PROGRESS.md dan CHANGELOG.md sebelum limit", lalu terapkan, commit, dan push hasilnya.
2. Pastikan hasil uji dan keputusan baru sudah tertulis di `PROGRESS.md` atau `DECISIONS.md`. Yang hanya ada di chat lama akan hilang.
3. Siapkan teks error terakhir atau hasil uji bila ada.

Di akun baru: ulangi bagian 2 (langkah 1 sampai 6). Selesai.

## 4. Templat laporan uji

```text
Versi: 0.1.x (lihat Cargo.toml)
Build: [berhasil / error + teks lengkap]
Yang diuji:
- [x] yang lulus
- [ ] yang gagal: [penjelasan singkat]
RAM (scripts/measure.ps1, kolom Private_MB): [angka]
```

Error dari GitHub Actions: salin blok **Salin ke Claude** dari ringkasan run yang merah.

## 5. Jebakan umum

- Perubahan tidak terasa setelah menimpa file: `cargo clean -p mashell`, lalu `cargo run --release`.
- Sebelum commit, cek `git diff docs/` supaya catatan Andra tidak tertimpa.
- Jangan jalankan tahap berikutnya sebelum tahap sebelumnya lulus.
- Hasil uji yang hanya disebut di chat lama tidak diketahui Claude baru. Pastikan ada di `docs/PROGRESS.md`.
- Pengaturan repo GitHub (proteksi cabang, keamanan, label) ada di `docs/GITHUB-SETUP.md`.
