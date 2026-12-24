#!/usr/bin/env python3
"""Tentukan apakah perubahan menyentuh kode yang perlu di-build (bukan hanya dokumen).

Pemakaian:
    python scripts/ci/changes.py BASE_SHA HEAD_SHA

Menulis `code=true|false` ke $GITHUB_OUTPUT. Bila BASE tidak dikenal (cabang baru,
push pertama) hasilnya selalu true agar tidak ada yang terlewat.
"""
import os
import subprocess
import sys

from _safe import SHA_RE, die

CODE_PREFIXES = ("src/", "ui/", ".cargo/", ".github/workflows/", "scripts/ci/")
CODE_FILES = {
    "build.rs", "Cargo.toml", "Cargo.lock", "rust-toolchain", "rust-toolchain.toml",
    "clippy.toml", ".clippy.toml", "rustfmt.toml", ".rustfmt.toml",
}


def is_code(path: str) -> bool:
    return path in CODE_FILES or path.startswith(CODE_PREFIXES)


def main() -> None:
    if len(sys.argv) != 3:
        die("pemakaian: changes.py BASE_SHA HEAD_SHA")
    base, head = sys.argv[1], sys.argv[2]
    if not SHA_RE.fullmatch(head):
        die("HEAD_SHA tidak valid")
    code, files = True, []
    if SHA_RE.fullmatch(base) and set(base) != {"0"}:
        res = subprocess.run(
            ["git", "diff", "--name-only", base, head],
            capture_output=True, text=True, check=False,
        )
        if res.returncode == 0:
            files = [f for f in res.stdout.splitlines() if f]
            code = any(is_code(f) for f in files)
    print(f"berkas berubah: {len(files)}; menyentuh kode: {code}")
    for f in files[:30]:
        print("  ", f, "(kode)" if is_code(f) else "")
    with open(os.environ.get("GITHUB_OUTPUT") or os.devnull, "a", encoding="utf-8") as out:
        out.write(f"code={'true' if code else 'false'}\n")


if __name__ == "__main__":
    main()
