# Mengukur pemakaian RAM dan CPU proses LiteShell.
# Pemakaian: pwsh scripts/measure.ps1 [namaProses]
# Utamakan kolom Private_MB (Working Set bisa menghitung memori bersama).
param([string]$Name = 'liteshell')

$procs = Get-Process -Name $Name -ErrorAction SilentlyContinue
if (-not $procs) {
    Write-Host "Proses '$Name' tidak ditemukan."
    return
}

$procs | Select-Object Id, ProcessName,
    @{n = 'Private_MB'; e = { [math]::Round($_.PrivateMemorySize64 / 1MB, 1) } },
    @{n = 'WorkingSet_MB'; e = { [math]::Round($_.WorkingSet64 / 1MB, 1) } },
    @{n = 'Handles'; e = { $_.HandleCount } },
    @{n = 'CPU_Sec'; e = { [math]::Round($_.CPU, 1) } } |
    Format-Table -AutoSize
