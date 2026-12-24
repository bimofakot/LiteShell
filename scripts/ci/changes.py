#!/usr/bin/env python3
"""Tentukan apakah perubahan menyentuh kode yang perlu di-build (bukan hanya dokumen).

Daftar berkas yang berubah dibaca dari stdin (keluaran `git diff --name-only`).
Pemakaian:
    git diff --name-only BASE HEAD | python3 scripts/ci/changes.py
    python3 scripts/ci/changes.py --all      # tidak tahu pembandingnya: anggap kode berubah

Menulis `code=true|false` ke $GITHUB_OUTPUT.
"""
import os
import sys

CODE_PREFIXES = ("src/", "ui/", ".cargo/", ".github/workflows/", "scripts/ci/")
CODE_FILES = {
    "build.rs", "Cargo.toml", "Cargo.lock", "rust-toolchain", "rust-toolchain.toml",
    "clippy.toml", ".clippy.toml", "rustfmt.toml", ".rustfmt.toml",
}


def is_code(path: str) -> bool:
    return path in CODE_FILES or path.startswith(CODE_PREFIXES)


def main() -> None:
    if "--all" in sys.argv[1:]:
        files, code = [], True
    else:
        files = [line.strip() for line in sys.stdin if line.strip()]
        code = any(is_code(f) for f in files)
    print(f"berkas berubah: {len(files)}; menyentuh kode: {code}")
    for f in files[:30]:
        print("  ", f, "(kode)" if is_code(f) else "")
    with open(os.environ.get("GITHUB_OUTPUT") or os.devnull, "a", encoding="utf-8") as out:
        out.write(f"code={'true' if code else 'false'}\n")


if __name__ == "__main__":
    main()
