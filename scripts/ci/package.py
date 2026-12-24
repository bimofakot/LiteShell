#!/usr/bin/env python3
"""Bungkus hasil build rilis menjadi zip + berkas SHA-256.

Pemakaian:
    python scripts/ci/package.py 0.1.0 target/release/liteshell.exe [--out dist]
"""
import argparse
import hashlib
import pathlib
import sys
import zipfile

root = pathlib.Path(__file__).resolve().parents[2]


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("version")
    ap.add_argument("exe")
    ap.add_argument("--out", default="dist")
    args = ap.parse_args()

    exe = pathlib.Path(args.exe)
    if not exe.is_file():
        sys.exit(f"berkas tidak ditemukan: {exe}")
    out = pathlib.Path(args.out)
    out.mkdir(parents=True, exist_ok=True)

    name = f"liteshell-{args.version}-windows-x64"
    zip_path = out / f"{name}.zip"
    extras = ["README.md", "LICENSE", "CHANGELOG.md"]
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as z:
        z.write(exe, f"{name}/liteshell.exe")
        for f in extras:
            p = root / f
            if p.is_file():
                z.write(p, f"{name}/{f}")

    digest = hashlib.sha256(zip_path.read_bytes()).hexdigest()
    (out / f"{name}.zip.sha256").write_text(f"{digest}  {zip_path.name}\n", encoding="utf-8")
    print(zip_path)
    print(digest)


if __name__ == "__main__":
    main()
