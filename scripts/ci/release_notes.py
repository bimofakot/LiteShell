#!/usr/bin/env python3
"""Ambil catatan rilis satu versi dari CHANGELOG.md.

Pemakaian:
    python scripts/ci/release_notes.py 0.1.0 [--out notes.md]

Gagal (exit 1) bila bagian `## [versi]` tidak ada atau kosong, supaya versi yang
dinaikkan tanpa catatan perubahan tidak ikut dirilis.
"""
import argparse
import pathlib
import re
import sys

from _safe import check_version, inside_cwd

root = pathlib.Path(__file__).resolve().parents[2]


def extract(version: str, text: str) -> str:
    lines = text.splitlines()
    head = re.compile(r"^## \[" + re.escape(version) + r"\]")
    start = next((i for i, line in enumerate(lines) if head.match(line)), None)
    if start is None:
        raise SystemExit(f"CHANGELOG.md belum punya bagian '## [{version}]'.")
    end = len(lines)
    for j in range(start + 1, len(lines)):
        # bagian berikutnya, atau daftar tautan di dasar berkas
        if lines[j].startswith("## [") or re.match(r"^\[[^\]]+\]:\s*https?://", lines[j]):
            end = j
            break
    body = "\n".join(lines[start + 1 : end]).strip()
    if not body:
        raise SystemExit(f"Bagian '## [{version}]' di CHANGELOG.md kosong.")
    return body


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("version")
    ap.add_argument("--out")
    args = ap.parse_args()
    version = check_version(args.version)
    text = (root / "CHANGELOG.md").read_text(encoding="utf-8")
    body = extract(version, text)
    if args.out:
        out = inside_cwd(args.out)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(body + "\n", encoding="utf-8")
    else:
        sys.stdout.write(body + "\n")


if __name__ == "__main__":
    main()
