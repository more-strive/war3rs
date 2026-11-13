#!/usr/bin/env python3
"""他机执行包清单生成/校验（K2 标定期，2026-11-13）。

本机生成 manifest.txt 随包分发；他机解包后先 `--check` 校验，确认语料与二进制
未被传输损坏再开录。只读脚本：不改任何被测文件。

用法（在仓库任意目录）：
    python evidence/harness/remote-pkg/manifest.py            # 生成 manifest.txt
    python evidence/harness/remote-pkg/manifest.py --check    # 校验现有 manifest.txt
    python evidence/harness/remote-pkg/manifest.py --root D:/x/war3rs   # 指定仓库根

清单格式（每行四列，空格对齐；按路径字典序，LF 换行）：
    <sha256>  <bytes> B  <相对仓库根路径>

依据：evidence/harness/k2-calibration-plan.md §3 第 1/2 项、§3 第 6 项（逐 bundle
sha256）；对照格式沿用 evidence/harness/captures/k2cal-20261112/MANIFEST.txt。
"""

from __future__ import annotations

import argparse
import hashlib
import os
import subprocess
import sys

SECTIONS = (
    ("recorder", ("target/release/war3-recorder.exe",)),
    ("source", (
        "evidence/harness/k2-calibration-plan.md",
        "evidence/harness/k2-calibration-20261112.md",
        "evidence/harness/k2-20261112.md",
        "evidence/harness/remote-pkg/README.md",
        "evidence/harness/remote-pkg/collect.ps1",
        "evidence/harness/remote-pkg/probes/README.md",
    )),
)

SCENARIO_DIR = "evidence/harness/scenarios"
BASELINE_CAPTURES = "evidence/harness/captures/k2cal-20261112"


def sha256_of(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def entry(root: str, rel: str) -> tuple[str, int, str]:
    p = os.path.join(root, rel.replace("/", os.sep))
    return sha256_of(p), os.path.getsize(p), rel


def collect(root: str) -> list[tuple[str, str, int, str]]:
    """返回 [(section, sha256, bytes, relpath)]，缺失文件以空 sha 占位并告警。"""
    rows: list[tuple[str, str, int, str]] = []
    for name, rels in SECTIONS:
        for rel in rels:
            p = os.path.join(root, rel.replace("/", os.sep))
            if not os.path.isfile(p):
                print(f"[warn] 缺件（{name}）：{rel}", file=sys.stderr)
                rows.append((name, "-" * 64, 0, rel))
                continue
            s, n, r = entry(root, rel)
            rows.append((name, s, n, r))

    scen_dir = os.path.join(root, SCENARIO_DIR.replace("/", os.sep))
    if os.path.isdir(scen_dir):
        for f in sorted(os.listdir(scen_dir)):
            if f.endswith(".json"):
                rel = f"{SCENARIO_DIR}/{f}"
                s, n, r = entry(root, rel)
                rows.append(("scenarios", s, n, r))
    else:
        print(f"[warn] 缺目录：{SCENARIO_DIR}", file=sys.stderr)

    base = os.path.join(root, BASELINE_CAPTURES.replace("/", os.sep))
    if os.path.isdir(base):
        for d in sorted(os.listdir(base)):
            rel = f"{BASELINE_CAPTURES}/{d}/bundle.json"
            p = os.path.join(base, d, "bundle.json")
            if os.path.isfile(p):
                s, n, r = entry(root, rel)
                rows.append(("baseline", s, n, r))
            elif d != "MANIFEST.txt":
                print(f"[warn] 基线捕获缺 bundle.json：{rel}", file=sys.stderr)
    else:
        print(f"[warn] 缺目录：{BASELINE_CAPTURES}", file=sys.stderr)
    return rows


def toolchain() -> list[str]:
    out = []
    for cmd in (["rustc", "-V"], ["cargo", "-V"]):
        try:
            r = subprocess.run(cmd, capture_output=True, text=True, timeout=20)
            out.append(r.stdout.strip() if r.returncode == 0 else "-")
        except Exception:
            out.append("-")
    return out


def render(rows, tc) -> str:
    lines = [
        "# 他机执行包清单（manifest.py 生成，勿手改）",
        "# 校验：python evidence/harness/remote-pkg/manifest.py --check",
        "# 依据：evidence/harness/k2-calibration-plan.md §3 第 1/2/6 项",
        f"# toolchain: rustc={tc[0]}  cargo={tc[1]}",
        "# 列：sha256  字节数  路径",
        "",
    ]
    cur = None
    for sec, sha, n, rel in rows:
        if sec != cur:
            lines.append(f"[{sec}]")
            cur = sec
        lines.append(f"{sha}  {n} B  {rel}")
    return "\n".join(lines) + "\n"


def parse_manifest(text: str) -> dict[str, tuple[str, int]]:
    got: dict[str, tuple[str, int]] = {}
    for line in text.splitlines():
        if not line or line.startswith("#") or line.startswith("["):
            continue
        parts = line.split("  ")
        if len(parts) != 3:
            continue
        sha, size_b, rel = parts
        got[rel.strip()] = (sha, int(size_b.replace(" B", "").strip()))
    return got


def main() -> int:
    ap = argparse.ArgumentParser(add_help=True)
    ap.add_argument("--root", default=None, help="仓库根（默认按脚本位置推断）")
    ap.add_argument("--check", action="store_true", help="校验模式：比对现有 manifest.txt")
    args = ap.parse_args()

    root = args.root or os.path.abspath(
        os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..")
    )
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "manifest.txt")

    rows = collect(root)
    tc = toolchain()

    if not args.check:
        with open(out, "w", encoding="utf-8", newline="\n") as f:
            f.write(render(rows, tc))
        real = sum(1 for r in rows if not r[1].startswith("-"))
        print(f"写出 {out}：{len(rows)} 项（有效 {real}，缺件 {len(rows) - real}）")
        return 0 if real == len(rows) else 1

    if not os.path.isfile(out):
        print(f"缺 manifest.txt：{out}（先无 --check 生成一次）", file=sys.stderr)
        return 2
    with open(out, encoding="utf-8") as f:
        want = parse_manifest(f.read())
    got = {rel: (sha, n) for _, sha, n, rel in rows}

    bad = 0
    for rel, (sha, n) in sorted(got.items()):
        if rel not in want:
            print(f"[新增/未登记] {rel}", file=sys.stderr)
            bad += 1
        elif want[rel] != (sha, n):
            print(f"[不一致] {rel}  期望 {want[rel][0][:12]}… {want[rel][1]} B  "
                  f"实际 {sha[:12]}… {n} B", file=sys.stderr)
            bad += 1
    for rel in sorted(set(want) - set(got)):
        print(f"[缺件] {rel}", file=sys.stderr)
        bad += 1

    if bad:
        print(f"校验失败：{bad} 项不符（传输损坏或语料被改动）", file=sys.stderr)
        return 1
    print(f"校验通过：{len(got)} 项全部一致")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
