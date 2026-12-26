# PANDUAN-ANDRA.md — Catatan untuk Andra

File ini untuk pemilik proyek, bukan untuk agent. Isinya semua hal yang perlu dilakukan sendiri: alur harian, menyiapkan akun,
sinkron memori, dan pindah akun. Teks acuan untuk Project ada di sini, jadi akun mana pun bisa disamakan dengan menyalin dari file ini.

## 1. Alur harian (satu topik = satu branch = satu PR)

1. Minta agent mengerjakan tugas. Hasilnya: zip `mashell-<topik>.zip`, blok PowerShell 1 (branch, terapkan zip, cek, commit, push),
   judul dan deskripsi PR (satu blok teks, tinggal salin), blok PowerShell 3 (bersih-bersih setelah merge), dan uji manual yang harus dilihat.
2. Tempel blok 1 ke PowerShell di folder repo. Contoh bentuknya:

   ```powershell
   git switch main; git pull --ff-only
   git switch -c fix/contoh
   pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/apply-zip.ps1
   cargo fmt --check; cargo clippy --all-targets; cargo test
   cargo run --release        # uji manual sesuai catatan agent
   git add <file yang disebut agent>
   @"
   fix(bar): ringkasan satu baris

   Badan singkat bila perlu.
   "@ | git commit -F -
   git push -u origin HEAD
   ```

   Jalankan sampai uji manual, lihat hasilnya. Bila ada yang gagal, jangan commit dan jangan push, lapor ke agent (templat di bagian 5).
   Lanjutkan ke `git add` dan seterusnya hanya bila semua hijau. Bila PowerShell menolak skrip (execution policy), bentuk `-ExecutionPolicy Bypass` di atas sudah menanganinya untuk satu proses saja. Satu kali saja, sebelum `scripts/apply-zip.ps1` ada di repo:
   salin skrip itu dari zip pertama ke folder `scripts/` secara manual.
3. Buka halaman PR (alamatnya dicetak oleh `git push`, atau tab Pull requests di GitHub). Salin blok teks dari agent: baris pertama jadi judul,
   sisanya jadi deskripsi.
4. Tunggu job `CI OK` hijau di PR. Merah: salin blok **Salin ke agent** dari ringkasan run ke chat.
5. Tekan **Squash and merge**. Pastikan judul dan deskripsi yang tampil sudah benar (itu yang jadi commit di `main`).
   Bila isi PR bertambah dari rencana awal, ubah judul dan deskripsinya dulu.
6. Bersihkan dan sinkronkan (blok 3). Cabang di GitHub terhapus otomatis:

   ```powershell
   git switch main; git pull --ff-only
   git branch -D fix/contoh
   git fetch --prune
   ```

Satu hal yang perlu dicek sekali di GitHub (Settings, General, Pull requests): hanya Squash merge aktif, "Default commit message" =
Pull request title and description, dan "Automatically delete head branches" aktif. Daftar lengkap di `docs/GITHUB-SETUP.md`.

## 2. Menyiapkan akun (sekali per akun)

Prinsipnya: satu jalur kerja. Project knowledge (sinkronisasi GitHub) adalah sumber bacaan utama, jadi selalu tekan "Sync now"
sebelum chat baru. Agent tidak boleh `git clone` kecuali benar-benar dibutuhkan (build, uji, membuat zip) dan harus minta izin dulu.
Dengan begitu tidak ada pekerjaan atau bacaan ganda.

1. **Buat Project** bernama `Mashell`.
2. **Isi Project instructions** dengan teks ini (acuan tunggal, salin persis). Aturan kerja sebenarnya ada di `AGENTS.md`,
   jadi teks ini sengaja pendek dan hampir tidak perlu diubah.

   ```text
   Proyek Mashell: pengganti Seelen UI ringan untuk Windows 10 LTSC, Rust + Slint, tanpa webview.
   Bahasa: Indonesia, santai tapi jelas.
   Sumber kebenaran: repo bimofakot/Mashell (AGENTS.md dan docs/PROGRESS.md), bukan ingatan chat.
   Awal sesi: ikuti bagian "Awal sesi" di AGENTS.md, lalu kerjakan "Prompt sesi berikutnya" di docs/PROGRESS.md.
   Prioritas: baca dari project knowledge (GitHub sync). Jangan git clone kecuali benar-benar dibutuhkan, dan minta izin Andra dulu.
   Jangan mengulang pekerjaan yang tercatat selesai di PROGRESS.md. Memori tidak penting: semua ada di repo.
   Aturan lengkap, serah hasil (zip + blok PowerShell), alur PR, dan gaya commit ada di AGENTS.md. Ikuti itu.
   ```

   Bila kolom instruksi Project terkunci di akun gratis (sumber di internet berbeda soal ini), tempel teks yang sama sebagai pesan pertama.
3. **Sambungkan GitHub**: claude.ai, Settings, Connectors, GitHub, Connect (https://claude.ai/customize/connectors/integration-github).
   Bila repo privat tidak muncul, beri akses lewat GitHub App yang ditawarkan.
4. **Tambahkan repo ke Project** (opsional): project knowledge, `+`, GitHub, `bimofakot/Mashell`, branch `main`. Folder `docs/reference/`
   boleh dikecualikan lewat "Configure files". Tekan "Sync now" setelah setiap merge, sinkronnya tidak otomatis.
5. **Pesan pertama di chat baru**, cukup ini (tugas spesifiknya sudah ada di PROGRESS.md):

   ```text
   Lanjutkan proyek Mashell. Ikuti Project instructions dan "Prompt sesi berikutnya" di docs/PROGRESS.md.
   Hasil uji / error terakhir (kalau ada): ...
   ```

   Setiap sesi berakhir dengan "Prompt sesi berikutnya" yang spesifik dari agent. Boleh ditempel utuh sebagai pesan pertama,
   isinya sama dengan blok di PROGRESS.md. Kalau agent tidak bisa membuka repo, lampirkan `AGENTS.md` dan `docs/PROGRESS.md`.

## 3. Pindah akun (limit, atau ganti akun)

Project, memori, dan riwayat chat terikat ke akun dan tidak ikut pindah. Yang ikut hanya repo.

Sebelum pindah (sekitar 2 menit):
1. Minta agent lama: "perbarui docs/PROGRESS.md dan CHANGELOG.md sebelum limit, dan beri prompt sesi berikutnya", lalu jalankan alurnya
   (PR sampai merge) atau minimal commit dan push branch-nya.
2. Pastikan hasil uji dan keputusan baru sudah tertulis di `PROGRESS.md` atau `DECISIONS.md`. Yang hanya ada di chat lama akan hilang.

Di akun baru: ulangi bagian 2, lalu sinkronkan memori (bagian 4), lalu mulai chat dengan "Prompt sesi berikutnya" dari PROGRESS.md.

## 4. Menyamakan memori antar akun

Memori tidak tersinkron otomatis antar akun. Cara paling efektif adalah membuat memori tidak penting untuk kelangsungan proyek:

1. **Repo adalah sumber kebenaran.** Semua aturan kerja ada di `AGENTS.md`, keputusan di `DECISIONS.md`, posisi di `PROGRESS.md`.
   Akun baru tanpa memori apa pun tetap bisa bekerja penuh.
2. **Memori hanya untuk preferensi kecil** (bahasa Indonesia, gaya commit, alur PR). Ini sudah ada juga di AGENTS.md, jadi bila memori
   hilang atau berbeda antar akun tidak ada akibatnya.
3. **Salin manual hanya saat perlu** (setelah preferensi baru yang penting, atau saat membuka akun baru): di akun lama minta
   "tulis semua yang kamu ingat tentang saya apa adanya", atau lihat lewat Settings bagian memori. Di akun baru buka Settings bagian
   memori, pilih impor ("Start import"), tempel teksnya. Fitur impor masih berlabel eksperimental, jadi periksa hasilnya dengan bertanya
   "apa yang kamu ketahui tentang saya?". Nama menu bisa berbeda antar versi tampilan.
4. Memori tiap Project punya pengaturan sendiri (terhubung atau terpisah dari memori akun). Biarkan terhubung bila ingin preferensi akun
   ikut terpakai di Project.

## 5. Templat laporan uji

```text
Versi: 0.1.x (lihat Cargo.toml)
Build: [berhasil / error + teks lengkap]
Yang diuji:
- [x] yang lulus
- [ ] yang gagal: [penjelasan singkat]
RAM (scripts/measure.ps1, kolom Private_MB): [angka]
```

Error dari GitHub Actions: salin blok **Salin ke agent** dari ringkasan run yang merah.

## 6. Perubahan hanya dokumen

Bila agent bilang perubahannya hanya `.md` atau `docs/`, tidak perlu branch dan PR. Agent memberi blok PowerShell yang berakhir di
`git push origin main` (D31). Perubahan kode tetap lewat PR.

## 7. Membaca log

Log ada di `%LOCALAPPDATA%\Mashell\mashell.log`. Contoh:

```powershell
Get-Content "$env:LOCALAPPDATA\Mashell\mashell.log" -Tail 40       # 40 baris terakhir
Remove-Item "$env:LOCALAPPDATA\Mashell\mashell.log"                # kosongkan sebelum uji
cargo run --release -- --debug-windows                              # uji pemantau jendela, otomatis berhenti 30 detik
```

Mode `--debug-windows`: buka dan tutup aplikasi selama 30 detik, lalu baca log. Cari `hook terpasang: 4 (diharapkan 4)`, daftar `awal`,
dan baris `perubahan #N`. Tempel isinya ke chat.

## 8. Jebakan umum

- Perubahan tidak terasa setelah menerapkan zip: `cargo clean -p mashell`, lalu `cargo run --release`.
- Jangan jalankan tahap berikutnya sebelum tahap sebelumnya lulus.
- Hasil uji yang hanya disebut di chat lama tidak diketahui agent baru. Pastikan ada di `docs/PROGRESS.md`.
- Setelah squash merge, `git branch -d` akan menolak (riwayat berbeda), pakai `git branch -D`.
- Pengaturan repo GitHub (proteksi cabang, keamanan, label) ada di `docs/GITHUB-SETUP.md`.
