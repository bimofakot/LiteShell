#!/usr/bin/env python3
"""Periksa SHA-256 setiap zip di sebuah folder terhadap berkas .sha256 pasangannya.

Pemakaian:
    python scripts/ci/verify.py dist
"""
import hashlib
import sys

from _safe import die, inside_cwd


def main() -> None:
    if len(sys.argv) != 2:
        die("pemakaian: verify.py FOLDER")
    folder = inside_cwd(sys.argv[1], must_exist=True)
    zips = sorted(folder.glob("*.zip"))
    if not zips:
        die("tidak ada zip untuk diperiksa")
    for z in zips:
        sha_file = z.with_name(z.name + ".sha256")
        if not sha_file.is_file():
            die(f"berkas SHA-256 tidak ada untuk {z.name}")
        expected = sha_file.read_text(encoding="utf-8").split()[0].lower()
        actual = hashlib.sha256(z.read_bytes()).hexdigest()
        if expected != actual:
            die(f"SHA-256 tidak cocok untuk {z.name}: diharapkan {expected}, didapat {actual}")
        print(f"SHA-256 cocok: {z.name}")


if __name__ == "__main__":
    main()
