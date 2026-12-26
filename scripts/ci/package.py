#!/usr/bin/env python3
"""Siapkan berkas rilis: mashell.exe dan mashell.exe.sha256 (tanpa zip, D33).

Pemakaian:
    python scripts/ci/package.py 0.1.0 target/release/mashell.exe [--out dist]
"""
import argparse
import hashlib
import shutil

from _safe import check_version, die, inside_cwd


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("version")
    ap.add_argument("exe")
    ap.add_argument("--out", default="dist")
    args = ap.parse_args()

    # Versi tidak lagi masuk nama berkas, tapi tetap divalidasi agar workflow salah isi ketahuan.
    check_version(args.version)
    exe = inside_cwd(args.exe, must_exist=True)
    if not exe.is_file() or exe.name != "mashell.exe":
        die("berkas yang disiapkan harus mashell.exe")
    out = inside_cwd(args.out)
    out.mkdir(parents=True, exist_ok=True)

    target = out / "mashell.exe"
    if exe.resolve() != target.resolve():
        shutil.copyfile(exe, target)

    digest = hashlib.sha256(target.read_bytes()).hexdigest()
    (out / "mashell.exe.sha256").write_text(f"{digest}  mashell.exe\n", encoding="utf-8")
    print(target)
    print(digest)


if __name__ == "__main__":
    main()
