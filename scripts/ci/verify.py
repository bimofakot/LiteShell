#!/usr/bin/env python3
"""Periksa SHA-256 setiap .exe di sebuah folder terhadap berkas .sha256 pasangannya.

Pemakaian:
    python scripts/ci/verify.py dist
"""
import hashlib
import re
import sys

from _safe import die, inside_cwd

HEX64 = re.compile(r"^[0-9a-f]{64}$")


def main() -> None:
    if len(sys.argv) != 2:
        die("pemakaian: verify.py FOLDER")
    folder = inside_cwd(sys.argv[1], must_exist=True)
    exes = sorted(folder.glob("*.exe"))
    if not exes:
        die("tidak ada .exe untuk diperiksa")
    for exe in exes:
        sha_file = exe.with_name(exe.name + ".sha256")
        if not sha_file.is_file():
            die(f"berkas SHA-256 tidak ada untuk {exe.name}")
        parts = sha_file.read_text(encoding="utf-8").split()
        if not parts or not HEX64.fullmatch(parts[0].lower()):
            die(f"isi {sha_file.name} bukan SHA-256 yang valid")
        expected = parts[0].lower()
        if len(parts) > 1 and parts[1].lstrip("*") != exe.name:
            die(f"{sha_file.name} menyebut berkas lain: {parts[1]!r}")
        actual = hashlib.sha256(exe.read_bytes()).hexdigest()
        if expected != actual:
            die(f"SHA-256 tidak cocok untuk {exe.name}: diharapkan {expected}, didapat {actual}")
        print(f"SHA-256 cocok: {exe.name}")


if __name__ == "__main__":
    main()
