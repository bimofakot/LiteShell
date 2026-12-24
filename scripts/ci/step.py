#!/usr/bin/env python3
"""Jalankan satu perintah, simpan keluarannya ke .ci-logs/<nama>.log.

Bila perintah gagal, dicatat di .ci-logs/FAILED.json supaya report.py bisa
menampilkan penyebabnya di ringkasan. Kode keluar perintah diteruskan.

Pemakaian:
    python scripts/ci/step.py NAMA -- perintah argumen...
"""
import json
import pathlib
import subprocess
import sys

LOGS = pathlib.Path(".ci-logs")


def main() -> int:
    if len(sys.argv) < 4 or sys.argv[2] != "--":
        sys.exit("pemakaian: step.py NAMA -- perintah argumen...")
    name, cmd = sys.argv[1], sys.argv[3:]
    LOGS.mkdir(exist_ok=True)
    with open(LOGS / f"{name}.log", "w", encoding="utf-8", errors="replace") as log:
        proc = subprocess.Popen(
            cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            text=True, encoding="utf-8", errors="replace",
        )
        for line in proc.stdout:
            sys.stdout.write(line)
            sys.stdout.flush()
            log.write(line)
        code = proc.wait()
    if code != 0 and not (LOGS / "FAILED.json").exists():
        (LOGS / "FAILED.json").write_text(
            json.dumps({"step": name, "cmd": " ".join(cmd), "code": code}),
            encoding="utf-8",
        )
    return code


if __name__ == "__main__":
    sys.exit(main())
