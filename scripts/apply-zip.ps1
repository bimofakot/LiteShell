<#
.SYNOPSIS
  Menerapkan zip hasil kerja agent ke folder repo, lalu membersihkan.

.DESCRIPTION
  1. Mencari zip `mashell-*.zip` terbaru di folder Downloads (atau pakai -Zip).
  2. Mengekstrak ke folder sementara (tidak membuat folder baru di repo).
  3. Menyalin isinya ke akar repo (menimpa file lama), tanpa menyentuh .git.
  4. Bila ada `_hapus.txt` di zip: menghapus file yang terdaftar dengan `git rm`.
  5. Menghapus folder sementara dan zip, lalu menampilkan `git status --short`.

.EXAMPLE
  pwsh scripts/apply-zip.ps1
  pwsh scripts/apply-zip.ps1 -Zip "$env:USERPROFILE\Downloads\mashell-dock.zip"
#>
[CmdletBinding()]
param(
    [string]$Zip
)

$ErrorActionPreference = 'Stop'

$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
if (-not (Test-Path -LiteralPath (Join-Path $repo 'Cargo.toml')) -or
    -not (Test-Path -LiteralPath (Join-Path $repo '.git'))) {
    throw "Bukan akar repo Mashell: $repo"
}

if (-not $Zip) {
    $downloads = Join-Path $env:USERPROFILE 'Downloads'
    $found = Get-ChildItem -LiteralPath $downloads -Filter 'mashell-*.zip' -File |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
    if (-not $found) { throw "Tidak ada mashell-*.zip di $downloads. Pakai -Zip <path>." }
    $Zip = $found.FullName
}
if (-not (Test-Path -LiteralPath $Zip)) { throw "Zip tidak ditemukan: $Zip" }
$Zip = (Resolve-Path -LiteralPath $Zip).Path
Write-Host "Zip: $Zip"

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ('mashell-apply-' + [guid]::NewGuid().ToString('N'))
try {
    Expand-Archive -LiteralPath $Zip -DestinationPath $tmp -Force

    # Keamanan: zip dianggap tidak tepercaya. Tolak bila ada yang keluar dari folder sementara atau menyentuh .git.
    foreach ($item in Get-ChildItem -LiteralPath $tmp -Recurse -Force) {
        if (-not $item.FullName.StartsWith($tmp, [System.StringComparison]::OrdinalIgnoreCase)) {
            throw "Entri di luar folder sementara: $($item.FullName)"
        }
        $rel = $item.FullName.Substring($tmp.Length).TrimStart('\', '/')
        if (($rel -split '[\\/]') -contains '.git') { throw "Zip menyentuh .git: $rel" }
    }

    # Bila zip punya satu folder pembungkus (bukan folder repo), turun satu tingkat.
    $root = $tmp
    $top = @(Get-ChildItem -LiteralPath $tmp -Force)
    $known = @('src', 'docs', 'ui', 'scripts', '.github')
    if ($top.Count -eq 1 -and $top[0].PSIsContainer -and ($known -notcontains $top[0].Name)) {
        $root = $top[0].FullName
    }

    $files = @(Get-ChildItem -LiteralPath $root -Recurse -File -Force)
    foreach ($f in $files) {
        $rel = $f.FullName.Substring($root.Length).TrimStart('\', '/')
        if ($rel -ne '_hapus.txt') { Write-Host "  salin  $rel" }
    }
    foreach ($entry in Get-ChildItem -LiteralPath $root -Force) {
        if ($entry.Name -eq '_hapus.txt') { continue }
        Copy-Item -LiteralPath $entry.FullName -Destination $repo -Recurse -Force
    }

    $deleteList = Join-Path $root '_hapus.txt'
    if (Test-Path -LiteralPath $deleteList) {
        foreach ($line in Get-Content -LiteralPath $deleteList) {
            $path = $line.Trim()
            if ($path -eq '' -or $path.StartsWith('#')) { continue }
            if ([System.IO.Path]::IsPathRooted($path) -or ($path -split '[\\/]') -contains '..') {
                throw "Path hapus tidak aman: $path"
            }
            if (Test-Path -LiteralPath (Join-Path $repo $path)) {
                Write-Host "  hapus  $path"
                & git -C $repo rm -q -f -- $path
                if ($LASTEXITCODE -ne 0) { throw "git rm gagal: $path" }
            }
        }
    }
}
finally {
    if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp -Recurse -Force }
}

Remove-Item -LiteralPath $Zip -Force
Write-Host "Zip dihapus. Status repo:"
& git -C $repo status --short
