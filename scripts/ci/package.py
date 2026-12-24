#!/usr/bin/env python3
"""Bungkus hasil build rilis menjadi zip + berkas SHA-256.

Pemakaian:
    python scripts/ci/package.py 0.1.0 target/release/mashell.exe [--out dist]
"""
import argparse
import hashlib
import pathlib
import zipfile

from _safe import check_version, die, inside_cwd

root = pathlib.Path(__file__).resolve().parents[2]


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("version")
    ap.add_argument("exe")
    ap.add_argument("--out", default="dist")
    args = ap.parse_args()

    version = check_version(args.version)
    exe = inside_cwd(args.exe, must_exist=True)
    if not exe.is_file() or exe.name != "mashell.exe":
        die("berkas yang dibungkus harus mashell.exe")
    out = inside_cwd(args.out)
    out.mkdir(parents=True, exist_ok=True)

    name = f"mashell-{version}-windows-x64"
    zip_path = out / f"{name}.zip"
    extras = ["README.md", "LICENSE", "CHANGELOG.md"]
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as z:
        z.write(exe, f"{name}/mashell.exe")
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
