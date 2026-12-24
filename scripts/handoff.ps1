# Membuat handoff-pack.md: satu berkas yang ditempel/dilampirkan ke chat Claude baru.
# Jalankan dari folder repo:  pwsh scripts/handoff.ps1
# Catatan: skrip ini sengaja hanya berisi karakter ASCII.

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

$out = 'handoff-pack.md'
$sb = New-Object System.Text.StringBuilder

function Add-Line($t) { [void]$sb.AppendLine($t) }
function Add-File($title, $path) {
    Add-Line ''
    Add-Line ('# ===== ' + $title + ' (' + $path + ') =====')
    if (Test-Path $path) { Add-Line (Get-Content $path -Raw -Encoding UTF8) }
    else { Add-Line '(berkas tidak ditemukan)' }
}

Add-Line '# PAKET SERAH TERIMA LITESHELL'
Add-Line ''
Add-Line 'Kamu melanjutkan proyek LiteShell dari sesi/akun Claude sebelumnya. Kamu TIDAK punya ingatan percakapan lama.'
Add-Line 'Semua konteks ada di paket ini. Lakukan:'
Add-Line '1. Baca AGENTS.md, PROGRESS.md, ROADMAP.md, DECISIONS.md, ARCHITECTURE.md di bawah.'
Add-Line '2. Jangan mengubah keputusan di DECISIONS.md tanpa bertanya.'
Add-Line '3. Baca bagian "Pesan saya" di akhir paket, lalu lanjutkan dari posisi di PROGRESS.md.'
Add-Line '4. Jawab dalam bahasa Indonesia. Berikan pesan commit yang rinci (jangan terlalu ringkas) untuk tiap hasil kerja.'
Add-Line '5. Kamu mungkin tidak bisa membuild di Windows. Jangan mengaku sudah menguji sesuatu yang belum diuji.'

Add-Line ''
Add-Line '# ===== STATUS GIT =====' 
Add-Line '```'
Add-Line ((git status -sb) -join "`n")
Add-Line ''
Add-Line ((git log -10 --oneline) -join "`n")
Add-Line '```'

Add-Line ''
Add-Line ('# ===== VERSI: ' + ((Select-String -Path Cargo.toml -Pattern '^version' | Select-Object -First 1).Line) + ' =====')

Add-File 'Aturan kerja' 'AGENTS.md'
Add-File 'Posisi terakhir' 'docs/PROGRESS.md'
Add-File 'Roadmap' 'docs/ROADMAP.md'
Add-File 'Keputusan' 'docs/DECISIONS.md'
Add-File 'Arsitektur' 'docs/ARCHITECTURE.md'

Add-Line ''
Add-Line '# ===== PESAN SAYA ====='
Add-Line '(Tulis di sini: apa yang ingin dilanjutkan, error terakhir, hasil uji. Lihat templat di docs/HANDOFF.md)'

[System.IO.File]::WriteAllText((Join-Path (Get-Location) $out), $sb.ToString(), (New-Object System.Text.UTF8Encoding($false)))
Write-Host ('Selesai: ' + $out + ' (' + [math]::Round((Get-Item $out).Length / 1KB) + ' KB)')
Write-Host 'Lampirkan berkas ini ke chat Claude baru, lalu isi bagian PESAN SAYA di chat.'
