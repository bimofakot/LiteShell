#!/usr/bin/env python3
"""Cetak versi paket dari Cargo.toml (dipakai workflow CI dan rilis)."""
import pathlib
import sys
import tomllib

root = pathlib.Path(__file__).resolve().parents[2]
data = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
version = data.get("package", {}).get("version")
if not version:
    sys.exit("Cargo.toml tidak punya package.version")
print(version)
