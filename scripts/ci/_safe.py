"""Pemeriksaan argumen bersama untuk skrip CI.

Argumen skrip berasal dari workflow (bukan dari pengguna luar), tapi tetap
divalidasi agar tidak bisa dipakai menulis atau membaca di luar folder kerja
dan agar bentuknya sesuai yang diharapkan.
"""
import pathlib
import re
import sys

VERSION_RE = re.compile(r"^\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?$")
SHA_RE = re.compile(r"^[0-9a-f]{7,40}$")


def die(msg: str) -> None:
    sys.exit(f"error: {msg}")


def check_version(value: str) -> str:
    if not VERSION_RE.fullmatch(value):
        die(f"versi tidak valid: {value!r} (contoh yang benar: 0.1.0 atau 0.2.0-rc.1)")
    return value


def inside_cwd(value: str, *, must_exist: bool = False) -> pathlib.Path:
    """Kembalikan path absolut bila berada di dalam folder kerja, selain itu berhenti."""
    base = pathlib.Path.cwd().resolve()
    path = (base / value).resolve()
    if path != base and base not in path.parents:
        die(f"path di luar folder kerja ditolak: {value!r}")
    if must_exist and not path.exists():
        die(f"path tidak ditemukan: {value!r}")
    return path
