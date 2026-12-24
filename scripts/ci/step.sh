#!/usr/bin/env bash
# Jalankan satu perintah, simpan keluarannya ke .ci-logs/<nama>.log.
# Bila gagal, nama langkah, perintah, dan kode keluar dicatat di .ci-logs/FAILED
# supaya report.py bisa menampilkan penyebabnya di ringkasan job.
#
# Pemakaian: bash scripts/ci/step.sh NAMA -- perintah argumen...
set -o pipefail

name="${1:-}"
shift || true
if [ "${1:-}" = "--" ]; then shift; fi
if ! [[ "$name" =~ ^[a-z0-9][a-z0-9_-]{0,30}$ ]] || [ "$#" -eq 0 ]; then
  echo "pemakaian: step.sh NAMA -- perintah argumen..." >&2
  exit 2
fi

mkdir -p .ci-logs
"$@" 2>&1 | tee ".ci-logs/$name.log"
code="${PIPESTATUS[0]}"
if [ "$code" -ne 0 ] && [ ! -f .ci-logs/FAILED ]; then
  printf '%s\n%s\n%s\n' "$name" "$*" "$code" > .ci-logs/FAILED
fi
exit "$code"
