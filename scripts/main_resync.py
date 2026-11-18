#!/usr/bin/env python
"""主树盘面安全收口工具（多窗体制结构性时差的收口面）。

背景：各工窗在独立 worktree 内经 CAS（update-ref）落库 main 后，主树（参考检出）
的 index 会被哨兵/管线对齐到新 HEAD，但盘面文件无人写回——于是主树 status
出现「D=当日新文件未写盘、M=盘面停在旧版」的整批假脏。这不是有人没提交，
盘面内容通常是历史某版的纯子集（零独有内容）。

安全不变量：**任何路径存在盘面独有内容（真增量）时拒写、只报告**，由人来处置。
判纯陈旧两板（沿多窗陷阱记忆口径）：
  ① hash-object --no-filters 命中该路径任一历史 blob（含 HEAD）→ 纯旧版；
  ② 未命中时对历史各基跑 diff --ignore-cr-at-eol --numstat，存在零插入基
     （盘面=历史子集，含行尾差假阳性与整文件删除）→ 纯陈旧。
回写：git show HEAD:<path> 原始字节 wb 直写（不经 autocrlf smudge，防 CR 毒化），
逐路径 hash-object 复验 == HEAD blob。

用法：python -I scripts/main_resync.py [--apply]
  缺省=干跑（只判定报告）；--apply 才写盘。未跟踪(??)文件一律不碰、仅报告。
"""
import os
import subprocess
import sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REV_CAP = 200


def git(*args, binary=False):
    if binary:
        return subprocess.run(["git", "-C", REPO, *args], capture_output=True)
    return subprocess.run(
        ["git", "-C", REPO, *args],
        capture_output=True, text=True, encoding="utf-8", errors="replace",
    )


def classify(path):
    """返回 (纯陈旧?, 说明)。path 须为 status 里的 M/D（盘面可缺失）。"""
    disk_hash = git("hash-object", "--no-filters", "--", path).stdout.strip()
    head_blob = git("rev-parse", f"HEAD:{path}").stdout.strip()
    if disk_hash and disk_hash == head_blob:
        return True, "==HEAD"
    revs = git("rev-list", "--all", "--", path).stdout.split()
    if disk_hash:
        for c in revs[:REV_CAP]:
            if git("rev-parse", f"{c}:{path}").stdout.strip() == disk_hash:
                return True, f"old blob of {c[:9]}"
    min_ins = None
    for c in revs[:REV_CAP]:
        out = git("diff", "--ignore-cr-at-eol", "--numstat", c, "--", path).stdout.strip()
        ins = int(out.split("\t")[0]) if out else 0
        if ins == 0:
            return True, f"zero-insertion subset of {c[:9]}"
        if min_ins is None or ins < min_ins:
            min_ins = ins
    if min_ins is None:
        return True, "no historical version (treated as zero-insertion)"
    return False, f"{min_ins} disk-only insertions vs nearest base"


def main():
    apply = "--apply" in sys.argv[1:]
    lines = git("status", "--porcelain").stdout.splitlines()
    targets, untracked, staged = [], [], []
    for line in lines:
        code, path = line[:2], line[3:].strip('"')
        if code == "??":
            untracked.append(path)
        elif code[0] not in (" ", "?"):
            staged.append((code, path))
        elif code[1] in ("M", "D"):
            targets.append(path)

    if staged:
        print("STAGED-IN-INDEX (run first: python -I scripts/window_stage.py sentinel --fix):")
        for code, path in staged:
            print(f"   {code} {path}")
        return 1

    if not targets and not untracked:
        print("main tree clean, nothing to do.")
        return 0

    print(f"dirty worktree paths: {len(targets)}, per-path verdict:")
    stale, unique = [], []
    for path in targets:
        ok, why = classify(path)
        print(f"  {'STALE ' if ok else 'UNIQUE'}  {path}  ({why})")
        (stale if ok else unique).append(path)

    for path in untracked:
        print(f"  UNTRACKED  {path}  (not touched; judge draft/in-flight manually)")

    if unique:
        print(f"\nREFUSED: {len(unique)} path(s) have disk-only content; extract increments manually first.")
        return 1

    if not apply:
        print(f"\nDRY-RUN OK: all {len(stale)} path(s) pure-stale. rerun with --apply to rewrite from HEAD.")
        return 0

    ok = 0
    for path in stale:
        blob = git("show", f"HEAD:{path}", binary=True).stdout
        head_blob = git("rev-parse", f"HEAD:{path}").stdout.strip()
        if not head_blob:
            print(f"  SKIP {path}: not in HEAD")
            continue
        tgt = os.path.join(REPO, path)
        d = os.path.dirname(tgt)
        if d:
            os.makedirs(d, exist_ok=True)
        with open(tgt, "wb") as fh:
            fh.write(blob)
        if git("hash-object", "--no-filters", "--", path).stdout.strip() == head_blob:
            ok += 1
        else:
            print(f"  !! {path}: post-rewrite hash verification FAILED")
            return 1
    print(f"\nRESYNC DONE: {ok}/{len(stale)} path(s) byte-aligned to HEAD, all hash-verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
