#!/usr/bin/env python3
"""Tulis ringkasan job ke $GITHUB_STEP_SUMMARY.

Bila ada langkah yang gagal (dicatat step.sh), ringkasan memuat blok
"Salin ke agent": konteks + potongan error dalam satu kotak kode.

Pemakaian:
    python scripts/ci/report.py --title "Mashell CI" --ok-text "..." \
        --row "Versi=0.1.0" --row "Rust=..." [--note "..."]
"""
import argparse
import os
import pathlib
import re

LOGS = pathlib.Path(".ci-logs")
ANSI = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]")
MAX_CHARS = 7000
MAX_LINES = 150

WHY = {
    "versi": "Versi di Cargo.toml tidak punya bagian `## [versi]` yang terisi di CHANGELOG.md.",
    "fmt": "Format kode tidak sesuai rustfmt. Perbaikan biasanya: jalankan `cargo fmt --all`.",
    "clippy": "Clippy menemukan peringatan, dan di proyek ini peringatan dianggap error (`-D warnings`).",
    "build": "Build rilis (`cargo build --release --locked`) gagal.",
    "bungkus": "Menyiapkan mashell.exe dan berkas SHA-256 untuk rilis gagal.",
    "catatan": "Catatan rilis tidak bisa diambil dari CHANGELOG.md untuk versi ini.",
    "terbit": "Membuat tag dan GitHub Release gagal.",
}


def excerpt(text: str) -> str:
    lines = ANSI.sub("", text).splitlines()
    start = 0
    for i, ln in enumerate(lines):
        if re.match(r"^(error|warning)(\[\w+\])?:", ln) or ln.startswith("Diff in "):
            start = i
            break
    else:
        start = max(0, len(lines) - 80)
    out = lines[start:]
    cut = False
    if len(out) > MAX_LINES:
        out, cut = out[:MAX_LINES], True
    body = "\n".join(out)
    if len(body) > MAX_CHARS:
        body, cut = body[:MAX_CHARS], True
    if cut:
        body += "\n... (dipotong, buka log lengkap di langkah yang merah)"
    return body


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--title", required=True)
    ap.add_argument("--ok-text", default="lulus")
    ap.add_argument("--row", action="append", default=[])
    ap.add_argument("--note", default="")
    a = ap.parse_args()

    env = os.environ.get
    failed_file = LOGS / "FAILED"
    failed = None
    if failed_file.exists():
        parts = failed_file.read_text("utf-8").splitlines()
        if len(parts) >= 3:
            failed = {"step": parts[0], "cmd": parts[1], "code": parts[2]}
    job_ok = env("JOB_STATUS", "success") == "success" and not failed

    repo = env("GITHUB_REPOSITORY", "?")
    sha = (env("GITHUB_SHA") or "?")[:7]
    run_url = f"{env('GITHUB_SERVER_URL', 'https://github.com')}/{repo}/actions/runs/{env('GITHUB_RUN_ID', '')}"
    out = [f"## {a.title}", ""]
    if job_ok:
        out.append(f"**Hasil: {a.ok_text}**")
    else:
        step = failed["step"] if failed else "(tidak dikenal)"
        out.append(f"**Hasil: GAGAL** di langkah `{step}`.")
    out += ["", "| Item | Nilai |", "|---|---|"]
    for r in a.row:
        k, _, v = r.partition("=")
        out.append(f"| {k} | {v} |")
    out.append(f"| Commit | `{sha}` |")
    out.append(f"| Run | {run_url} |")
    if a.note:
        out += ["", a.note]

    if not job_ok:
        out += ["", "### Salin ke agent", "",
                "Salin seluruh kotak di bawah ini (ada tombol salin di pojok kanan atas) ke chat agent.", ""]
        ctx = [
            f"Proyek: {repo} (Rust + Slint, Windows 10). Workflow: {env('GITHUB_WORKFLOW', '?')}.",
            f"Commit: {sha}, cabang: {env('GITHUB_REF_NAME', '?')}, pemicu: {env('GITHUB_EVENT_NAME', '?')}.",
        ]
        if failed:
            ctx.append(f"Langkah gagal: {failed['step']}, perintah: {failed['cmd']} (kode keluar {failed['code']}).")
            ctx.append("Kenapa gagal: " + WHY.get(failed["step"], "lihat error di bawah."))
            log = LOGS / f"{failed['step']}.log"
            err = excerpt(log.read_text("utf-8", errors="replace")) if log.exists() else "(log tidak ada)"
        else:
            ctx.append("Langkah gagal: di luar pembungkus (misalnya checkout, pasang Rust, atau cache).")
            ctx.append("Kenapa gagal: buka langkah yang merah di halaman run ini dan salin pesannya.")
            err = "(tidak ada log tersimpan)"
        ctx += ["", "Error:", err]
        out += ["````text", *ctx, "````"]

    with open(env("GITHUB_STEP_SUMMARY") or os.devnull, "a", encoding="utf-8") as f:
        f.write("\n".join(out) + "\n")
    print("\n".join(out))


if __name__ == "__main__":
    main()
