# Pengaturan repositori GitHub (dilakukan lewat web)

Berkas di repo sudah menyiapkan sisanya (README, LICENSE, SECURITY, CONTRIBUTING, CODE_OF_CONDUCT, template
issue/PR, CODEOWNERS, Dependabot, workflow CI dan rilis). Yang berikut hanya bisa diatur di pengaturan
GitHub. Centang satu per satu.

## Sebelum dorongan pertama

- [x] Settings, General, **Features**: Issues aktif. Discussions opsional.
- [x] Settings, Actions, General, **Workflow permissions**: "Read repository contents" saja
  (workflow rilis meminta `contents: write` sendiri di berkasnya).

## Halaman depan (kotak About, ikon roda gigi)

- [x] Description: `Bar atas, launcher, dan dock ringan bergaya Linux untuk Windows 10, ditulis dengan Rust dan Slint tanpa webview.`
- [x] Topics: `rust`, `windows`, `windows-10`, `slint`, `desktop-shell`, `launcher`, `dock`, `taskbar`, `lightweight`, `no-webview`
- [x] Centang Releases dan Packages sesuai kebutuhan (Packages boleh dimatikan).
- [ ] Settings, General, Social preview: unggah gambar 1280x640 (opsional).

## Keamanan (Settings, Advanced Security / Code security)

- [x] **Private vulnerability reporting**: aktif (dipakai `SECURITY.md`).
- [x] **Dependency graph** dan **Dependabot alerts**: aktif.
- [x] **Dependabot security updates**: aktif. (Pembaruan versi sudah diatur di `.github/dependabot.yml`.)
- [x] **Secret scanning** dan **push protection**: aktif.

## Perlindungan cabang `main` (Settings, Rules, Rulesets, New branch ruleset)

- [x] Target: default branch.
- [x] Require a pull request before merging (0 persetujuan karena pemelihara tunggal). WAJIB: semua perubahan lewat PR (D30).
- [x] Require status checks: pilih satu saja: **CI OK** (gerbang yang merangkum semua job, tetap melapor walau build dilewati).
- [x] Require linear history.
- [x] Block force pushes dan restrict deletions.
- [x] Bypass list: admin repositori. Dipakai untuk push langsung perubahan dokumen saja (D31). Perubahan kode tetap lewat PR.

Workflow rilis berjalan saat push ke `main` yang menyentuh `Cargo.toml`, jadi setelah squash merge dari PR yang menaikkan versi.

## Pull request (Settings, General, Pull Requests)

- [x] Hanya izinkan **Squash merge**, dengan "Default commit message" = **Pull request title and description** (judul dan isi PR jadi pesan commit di `main`, jadi harus rapi).
- [x] **Automatically delete head branches**: aktif.

## Label yang berguna (Issues, Labels)

`bug`, `enhancement`, `documentation`, `dependencies`, `good first issue`, `help wanted`, `windows-compat`.
Template issue memakai label `bug` dan `enhancement`, dan Dependabot memakai `dependencies`. Buat yang belum ada.

## SonarCloud (sudah terhubung)

- [ ] Ganti kunci proyek agar sesuai nama baru: SonarCloud, proyek, Administration, Update Key (`bimofakot_Mashell`).
- [ ] Temuan "Use full commit SHA" dan path traversal sudah ditangani di kode. Bila ada yang tersisa dan memang
  aman (argumen berasal dari workflow, bukan dari luar), tandai **Safe** atau **Accepted** dengan alasannya.

## Alur CI dan rilis (ringkas)

- Push atau PR ke `main`: CI mendeteksi apakah kode berubah. Hanya dokumen = format, lint, dan build dilewati.
- CI di `main` lulus dan versi di `Cargo.toml` naik, tag belum ada: **Release** mengunduh artefak (`mashell.exe` dan
  `mashell.exe.sha256`, tanpa zip, D33) dari run CI tadi, cek SHA-256, lalu membuat tag dan GitHub Release stabil (Latest).
  Tidak build ulang.
- Versi sudah punya tag: Release dilewati dan alasannya ditulis di ringkasan.
- Rilis lama yang berstatus pra-rilis: buka halaman rilis, Edit, hilangkan centang pre-release, centang Latest bila perlu.

## Setelah dorongan

1. Tab **Actions**: **CI** hijau (job yang dilewati wajar bila hanya dokumen).
2. **Release** menulis ringkasan "Rilis terbit" atau "Rilis dilewati" beserta alasannya.
3. Tab **Security** dan **Insights, Community Standards**: semua butir hijau.
4. Unduh `mashell.exe` dari halaman Releases ke PC, cocokkan hash dengan `mashell.exe.sha256` (perintah di README), lalu jalankan.
   Rilis 0.1.1 dan sebelumnya masih berbentuk zip.
