# Pengaturan repositori GitHub (dilakukan lewat web)

Berkas di repo sudah menyiapkan sisanya (README, LICENSE, SECURITY, CONTRIBUTING, CODE_OF_CONDUCT, template
issue/PR, CODEOWNERS, Dependabot, workflow CI dan rilis). Yang berikut hanya bisa diatur di pengaturan
GitHub. Centang satu per satu.

## Sebelum dorongan pertama

- [ ] Settings, General, **Features**: Issues aktif. Discussions opsional.
- [ ] Settings, Actions, General, **Workflow permissions**: "Read repository contents" saja
  (workflow rilis meminta `contents: write` sendiri di berkasnya).

## Halaman depan (kotak About, ikon roda gigi)

- [ ] Description: `Bar atas, launcher, dan dock ringan bergaya Linux untuk Windows 10, ditulis dengan Rust dan Slint tanpa webview.`
- [ ] Topics: `rust`, `windows`, `windows-10`, `slint`, `desktop-shell`, `launcher`, `dock`, `taskbar`, `lightweight`, `no-webview`
- [ ] Centang Releases dan Packages sesuai kebutuhan (Packages boleh dimatikan).
- [ ] Settings, General, Social preview: unggah gambar 1280x640 (opsional).

## Keamanan (Settings, Advanced Security / Code security)

- [ ] **Private vulnerability reporting**: aktif (dipakai `SECURITY.md`).
- [ ] **Dependency graph** dan **Dependabot alerts**: aktif.
- [ ] **Dependabot security updates**: aktif. (Pembaruan versi sudah diatur di `.github/dependabot.yml`.)
- [ ] **Secret scanning** dan **push protection**: aktif.

## Perlindungan cabang `main` (Settings, Rules, Rulesets, New branch ruleset)

- [ ] Target: default branch.
- [ ] Require a pull request before merging (boleh 0 persetujuan karena pemelihara tunggal).
- [ ] Require status checks: pilih **Build & lint (Windows)** (muncul setelah CI berjalan sekali).
- [ ] Require linear history.
- [ ] Block force pushes dan restrict deletions.

Catatan: jika bekerja sendiri dan ingin langsung push ke `main`, jangan wajibkan pull request, cukup
status check dan blokir force push. Workflow rilis berjalan saat push ke `main` yang menyentuh `Cargo.toml`.

## Pull request (Settings, General, Pull Requests)

- [ ] Hanya izinkan **Squash merge** (judul dari judul PR, isi dari deskripsi PR).
- [ ] **Automatically delete head branches**: aktif.

## Label yang berguna (Issues, Labels)

`bug`, `enhancement`, `documentation`, `dependencies`, `good first issue`, `help wanted`, `windows-compat`.
Template issue memakai label `bug` dan `enhancement`, dan Dependabot memakai `dependencies`. Buat yang belum ada.

## Setelah dorongan pertama

1. Buka tab **Actions**: workflow **CI** harus hijau. Jika merah, kirim teks error ke Claude. Kemungkinan
   terbesar peringatan clippy pada kode Windows yang belum pernah di-lint di Windows.
2. Dorongan pertama yang menyentuh `Cargo.toml` memicu **Release**: tag `v0.1.0` dan GitHub Release
   (pre-release) dibuat otomatis lengkap dengan zip, SHA-256, dan ringkasan.
3. Buka tab **Security** dan **Insights, Community Standards**: semua butir harus hijau.
4. Pasang rilis dari halaman Releases ke PC untuk memastikan zip-nya jalan.
