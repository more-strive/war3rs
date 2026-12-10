#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""window_stage.py——共享工作树自动窗的认领/暂存/提交工具。

背景（2026-11-11 E-0094 刀实战沉淀）：多窗共享 index 时 add→stat→commit 三步间
他窗可注入；EVIDENCE.md HEAD blob 行尾三态混合（\\r\\n / \\r\\r\\n / \\n 逐行不同），
python 文本往返即毁。本工具把两条铁律固化：

1. 提交一律走 **临时 index + plumbing**（read-tree HEAD → update-index → write-tree →
   commit-tree → update-ref CAS），绝不在真实共享 index 里暂存内容，绝不裸 git commit；
   update-ref 带旧值 CAS，HEAD 竞速时失败退出让窗重建重试。
   CAS 成功后两笔回填（2026-11-11 增补，灭"幽灵暂存/盘面落后"两类复发）：
   a. 真实共享 index read-tree --reset 到新提交——只读回填显示基，不在其中暂存任何东西；
   b. PATH=BLOBFILE 路径的盘面字节对齐到已提交 blob——仅当盘面自基点起未被并发改动，
      已偏离则跳过并警告（不覆盖他窗在途编辑）。
2. 共享行尾混合文件（EVIDENCE.md）的行插入**按字节逐行保留各自 CR 后缀**，
   禁止一切文本模式读改写。
3. 行尾守卫（2026-11-24 定型：24 小时内 39b61e06/dab0939c/96ded665/e6003061 四笔
   行尾修复的根治）。系统级 core.autocrlf=true 下 LF blob 检出即 CRLF，--no-filters
   按盘面路径入库=整文件行尾翻转。commit 对**按工作树路径**入库的条目先过表
   （H=基点 blob、C=盘面字节；含 NUL 视为二进制直接放行；PATH=BLOBFILE 与 -PATH
   不走此表，维持现状）：
     ① H 不存在、C 纯 CRLF      → 转 LF 入库
     ② H 纯 LF、C 纯 CRLF       → 转 LF 入库（盘面为 autocrlf 检出形）
     ③ H 纯 LF、C 混合          → 拒绝，改用 PATH=BLOBFILE（自 git show HEAD:path 出发）
     ④ H 混合                   → 一律拒绝：只差行尾=无可提交内容；否则改用 PATH=BLOBFILE
     ⑤ H 纯 CRLF、C 纯 LF/混合  → 拒绝（整文件行尾翻转）；有意的归一须显式 --allow-eol-flip
     ⑥ 归一后 C 与 H 逐字节相同 → 跳过；全部跳过=无可提交内容
   有拒绝项即整笔不入库。纯 LF=不含 CR；纯 CRLF=CR 与 LF 只以 \\r\\n 成对出现；其余=混合
   （裸 CR、\\r\\r\\n、CRLF/LF 混排都算——「每个 LF 前都有 CR」的从严版，防 \\r\\r\\n 档
   被当成 CRLF 归一而毁字节）。

命令：
  claim     追加认领块到证据详情档（additive，UTF-8 LF，块前保证空行分隔）
  index-row 两种模式（blob 输出供 commit 引用，行尾逐行保留）：
            插入（原行为不变）：--anchor 锚行后插一行；
            单行替换（2026-12-10 新增，封死「后提交方持旧 blob 静默回退他窗行」
            的 6ee57dbe 事故族）：--base <基提交> --match-id <E-ID>
            --old-row-file <期望旧行> --row-file <新行> --blob-out <blob>
            --base-out <基提交文件>——从基提交读文件（不读工作树盘面），E-ID
            与期望旧行唯一匹配后只替换目标行（新行继承旧行行尾），基提交哈希
            落盘；提交时把 --base-out 的哈希传给 commit --base 完成 blob↔基提交
            绑定：生成后 HEAD 前移即 CAS 拒绝，持旧 blob 者必须以新基点重建后
            才能提交（缺省基提交不设防，勿省略 --base）。
  commit    临时 index 提交：位置参数=工作树文件，或 PATH=BLOBFILE（预先构造的字节文件）；
            --allow-eol-flip 放行第 ⑤ 行
  sentinel  共享 index 陈旧化哨兵（write-tree 比对历史提交树；--fix 仅定点复位可证陈旧）
  self-test 在临时 git 仓库全链路自测

自动窗提交纪律：commit 输出的 files changed 数必须回读核对（COLLABORATION 规则 4）。
"""
import argparse
import contextlib
import io
import os
import subprocess
import sys
import tempfile
from pathlib import Path


def run(args, cwd=None, check=True, env=None, input=None):
    e = dict(os.environ)
    if env:
        e.update(env)
    r = subprocess.run(args, cwd=cwd, capture_output=True, env=e, input=input)
    if check and r.returncode != 0:
        raise RuntimeError("%s failed (%d): %s" % (" ".join(args), r.returncode, r.stderr.decode("utf-8", "replace")))
    return r


def git(repo, *args, env=None, check=True, input=None):
    return run(["git"] + list(args), cwd=str(repo), check=check, env=env, input=input)


# ── EOL 逐行保后缀（混合行尾文件唯一合法的改法） ──

def split_lines_eol(data: bytes):
    """按 \\n 切行，返回 (不含尾 \\n 的行字节, 该行 CR 后缀 bytes) 列表；末行无 \\n 时后缀 None。"""
    out = []
    pieces = data.split(b"\n")
    for i, piece in enumerate(pieces):
        cr = len(piece) - len(piece.rstrip(b"\r"))
        if i == len(pieces) - 1 and piece == b"":
            continue  # 结尾换行产生的空尾巴
        out.append((piece[: len(piece) - cr], b"\r" * cr))
    return out


def join_lines_eol(lines):
    buf = b""
    for text, cr in lines:
        buf += text + cr + b"\n"
    return buf


def eol_form(data):
    """行尾形三分：'lf' 不含 CR；'crlf' CR 与 LF 只以 \\r\\n 成对出现（autocrlf 检出形）；
    'mixed' 其余（裸 CR、\\r\\r\\n、CRLF/LF 混排、行中 CR）。口径见文件头铁律 3。"""
    if b"\r" not in data:
        return "lf"
    if data.count(b"\r") == data.count(b"\r\n") == data.count(b"\n"):
        return "crlf"
    return "mixed"


# ── claim：追加认领块 ──

def cmd_claim(args):
    f = Path(args.file)
    data = f.read_bytes()
    text = Path(args.text_file).read_bytes().rstrip(b"\r\n")
    block = text + b"\n"
    if data and not data.endswith(b"\n\n"):
        block = (b"\n" if data.endswith(b"\n") else b"\n\n") + block
    f.write_bytes(data + block)
    print("claim appended -> %s (+%d bytes)" % (f, len(block)))
    return 0


# ── index-row：EVIDENCE.md 锚行后插行 / 按 E-ID 单行替换 ──

def _read_row_arg(path, label):
    """读命令行传入的行文本文件；缺失/不可读一律干净拒绝，不让 traceback 漏出。"""
    try:
        return Path(path).read_bytes().rstrip(b"\r\n")
    except OSError as e:
        print("FILE-FAIL: %s %s 读不到：%s" % (label, path, e))
        return None

def cmd_index_row(args, repo=None):
    repo = Path(repo or ".")
    replace_mode = args.match_id is not None
    if replace_mode and args.anchor:
        print("INDEX-ROW-FAIL: --match-id（替换）与 --anchor（插入）互斥")
        return 2
    if not replace_mode and not args.anchor:
        print("INDEX-ROW-FAIL: 插入模式需要 --anchor；单行替换请用 --match-id --base --old-row-file")
        return 2
    stray = [n for n, v in (("--base", args.base), ("--old-row-file", args.old_row_file),
                            ("--base-out", args.base_out)) if v and not replace_mode]
    if stray:
        print("INDEX-ROW-FAIL: %s 仅替换模式可用（需 --match-id）" % ", ".join(stray))
        return 2
    if replace_mode:
        missing = [n for n, v in (("--base", args.base),
                                  ("--old-row-file", args.old_row_file),
                                  ("--base-out", args.base_out)) if not v]
        if missing:
            print("INDEX-ROW-FAIL: 替换模式缺少 %s" % ", ".join(missing))
            return 2
        r = git(repo, "rev-parse", "--verify", "%s^{commit}" % args.base, check=False)
        if r.returncode != 0:
            print("BASE-FAIL: %r 不是可解析的基提交" % args.base)
            return 2
        base = r.stdout.decode().strip()
        rb = git(repo, "cat-file", "blob", "%s:%s" % (base, args.file), check=False)
        if rb.returncode != 0:
            print("BASE-READ-FAIL: %s:%s 读不到（基提交里无此路径？）" % (base[:12], args.file))
            return 2
        data = rb.stdout
    else:
        try:
            data = Path(args.file).read_bytes()
        except OSError as e:
            print("FILE-FAIL: --file %s 读不到：%s" % (args.file, e))
            return 2
    lines = split_lines_eol(data)
    if replace_mode:
        mid = args.match_id.encode("utf-8")
        prefix = b"| " + mid + b" |"
        rows = [i for i, (t, _) in enumerate(lines) if t.lstrip().startswith(prefix)]
        if len(rows) != 1:
            print("ID-FAIL: %r matched %d rows (need exactly 1)" % (args.match_id, len(rows)))
            return 2
        at = rows[0]
        old_text, old_cr = lines[at]
        expected = _read_row_arg(args.old_row_file, "期望旧行文件")
        if expected is None:
            return 2
        if old_text != expected:
            print("ROW-MISMATCH: %s 在 %s:%s 第%d行与期望旧行不符\n  expect: %r\n  actual: %r"
                  % (args.match_id, base[:12], args.file, at + 1, expected, old_text))
            return 2
        new_text = _read_row_arg(args.row_file, "新行文件")
        if new_text is None:
            return 2
        if new_text == old_text:
            print("REPLACE-NOOP: 新行与旧行逐字节相同——无可替换内容")
            return 2
        lines[at] = (new_text, old_cr)  # 新行继承旧行行尾；其余行零接触
    else:
        anchor_b = args.anchor.encode("utf-8")
        anchor_rows = [i for i, (t, _) in enumerate(lines) if t.lstrip().startswith(anchor_b)]
        if len(anchor_rows) != 1:
            print("ANCHOR-FAIL: %r matched %d rows (need exactly 1)" % (args.anchor, len(anchor_rows)))
            return 2
        at = anchor_rows[0]
        row_text = _read_row_arg(args.row_file, "新行文件")
        if row_text is None:
            return 2
        _, anchor_cr = lines[at]
        lines.insert(at + 1, (row_text, anchor_cr))
    if args.count_old is not None and args.count_new is not None:
        co, cn = args.count_old.encode("utf-8"), args.count_new.encode("utf-8")
        hit = 0
        for i, (t, cr) in enumerate(lines):
            if co in t and t.startswith(b"## "):
                lines[i] = (t.replace(co, cn), cr)
                hit += 1
        if hit != 1:
            print("COUNT-FAIL: %r matched %d lines (need exactly 1)" % (args.count_old, hit))
            return 2
    blob = join_lines_eol(lines)
    out = Path(args.blob_out)
    out.write_bytes(blob)
    if replace_mode:
        Path(args.base_out).write_text(base + "\n", encoding="ascii")
        print("index-row ok -> blob %s (%d lines, %s@%d replaced, base %s -> %s)"
              % (out, len(lines), args.match_id, at + 1, base[:12], args.base_out))
    else:
        print("index-row ok -> blob %s (%d lines+1, anchor@%d)" % (out, len(lines), at + 1))
    return 0


# ── commit：临时 index + plumbing + CAS ──

def _tmp_index(repo: Path):
    idx = repo / ".git" / ("wstage-%d.idx" % os.getpid())
    return "GIT_INDEX_FILE=%s" % idx, idx


def _post_commit_sync(repo: Path, args, commit: str, base: str, blob_entries):
    """CAS 成功后的两笔回填（背景见文件头铁律 1 的 a/b）。

    临时 index 提交不回写真实 index：HEAD 每前进一步、真实 index 就多落后一截，
    status 会把累积差渲染成整批"staged 删除/回退"（幽灵暂存）。read-tree --reset
    等价 git reset mixed（不动工作树；index.lock 天然与并发窗串行）。

    BLOBFILE 模式 blob 已入库但盘面未写时，盘上停留旧版（盘面落后）；后续窗口从
    盘面整文件构造提交会把已入库行回退（185a8a9/fa3adf3 事故族）。盘面自基点起
    未被并发改动才对齐，否则跳过——他窗在途编辑优先。
    """
    cur_branch = git(repo, "rev-parse", "--abbrev-ref", "HEAD", check=False).stdout.decode().strip()
    if args.branch == cur_branch:
        s = git(repo, "read-tree", "--reset", commit, check=False)
        if s.returncode != 0:
            print("WARN: real-index read-tree sync failed; run `git reset` manually (ghost staging may show)")
    for path, blobfile in blob_entries:
        bf = Path(blobfile)
        if not bf.is_absolute():
            bf = repo / bf
        want = bf.read_bytes()
        pf = repo / path
        if pf.exists():
            disk_sha = git(repo, "hash-object", "--no-filters", "--", path, check=False).stdout.decode().strip()
            base_sha = git(repo, "rev-parse", "-q", "--verify", "%s:%s" % (base, path), check=False).stdout.decode().strip()
            if not (disk_sha and base_sha and disk_sha == base_sha):
                print("SKIP-WORKTREE-SYNC: %s 盘面已偏离基点（他窗在途？），不覆盖" % path)
                continue
        else:
            pf.parent.mkdir(parents=True, exist_ok=True)
        pf.write_bytes(want)


def _eol_guard(repo, base, paths, allow_flip):
    """commit 的行尾守卫（规则表见文件头铁律 3）。返回 (entries, skipped, refusals)：
    entries 保序，每项 ("del", path, None) / ("blob", path, blobfile) /
    ("wt", path, (入库字节, 提示))；skipped=归一后与 H 逐字节相同的路径；
    refusals 非空=整笔拒绝，任何路径都不入库。
    "wt" 项的入库字节即此处读到的盘面字节，后续按字节入库不再回读盘面——
    杜绝「检查后、入库前」窗口期他窗写入（检查过的字节=入库的字节）。"""
    entries, skipped, refusals = [], [], []
    for p in paths:
        if p.startswith("-"):
            entries.append(("del", p[1:], None))
            continue
        path, _, blobfile = p.partition("=")
        if blobfile:
            entries.append(("blob", path, blobfile))
            continue
        try:
            c = (repo / path).read_bytes()
        except OSError as e:
            refusals.append("%s 读不到盘面字节（已删除的文件请用 -PATH）：%s" % (path, e))
            continue
        r = git(repo, "cat-file", "blob", "%s:%s" % (base, path), check=False)
        h = r.stdout if r.returncode == 0 else None
        if b"\0" in c or (h is not None and b"\0" in h):
            entries.append(("wt", path, (c, None)))  # 二进制：放行
            continue
        hf = None if h is None else eol_form(h)
        cf = eol_form(c)
        data, note = c, None
        if hf is None:  # ① 新文件
            if cf == "crlf":
                data, note = c.replace(b"\r\n", b"\n"), "新文件盘面为纯 CRLF，已转 LF 入库"
        elif hf == "lf":
            if cf == "crlf":  # ②
                data, note = c.replace(b"\r\n", b"\n"), "盘面为 autocrlf 检出形，已按入库形归一"
            elif cf == "mixed":  # ③
                refusals.append("%s HEAD blob 为纯 LF 而盘面为混合行尾；"
                                "请从 git show HEAD:%s 出发构造 blob，改用 PATH=BLOBFILE 提交" % (path, path))
                continue
        elif hf == "crlf":
            if cf != "crlf" and not allow_flip:  # ⑤
                refusals.append("%s HEAD blob 为纯 CRLF，盘面为%s——整文件行尾翻转；"
                                "确属有意的归一请显式加 --allow-eol-flip"
                                % (path, "纯 LF" if cf == "lf" else "混合行尾"))
                continue
        else:  # ④ H 混合：一律拒绝
            if [t for t, _ in split_lines_eol(h)] == [t for t, _ in split_lines_eol(c)]:
                refusals.append("%s HEAD blob 为混合行尾，盘面与之只差行尾——无可提交内容" % path)
            else:
                refusals.append("%s HEAD blob 为混合行尾；请从 git show HEAD:%s 出发逐行保留原行尾"
                                "构造 blob，改用 PATH=BLOBFILE 提交" % (path, path))
            continue
        if data == h:  # ⑥
            skipped.append(path)
            continue
        entries.append(("wt", path, (data, note)))
    return entries, skipped, refusals


def cmd_commit(args, repo=None):
    repo = Path(repo or ".")
    base = args.base or git(repo, "rev-parse", "HEAD").stdout.decode().strip()
    # 行尾守卫先行（铁律 3）：有拒绝项即整笔不入库，对象库零写入
    entries, skipped, refusals = _eol_guard(
        repo, base, args.paths, getattr(args, "allow_eol_flip", False))
    if refusals:
        for m in refusals:
            print("COMMIT-REFUSE: %s" % m)
        print("COMMIT-REFUSE: nothing committed (%d path(s) refused by eol guard)" % len(refusals))
        return 2
    for path in skipped:
        print("EOL-SKIP: %s 归一后与 HEAD blob 逐字节相同，跳过" % path)
    if not entries:
        print("COMMIT-REFUSE: %s" % ("no paths given" if not args.paths else
                                    "nothing to commit (all paths identical to HEAD after normalization)"))
        return 2
    envd, idx = _tmp_index(repo)
    try:
        git(repo, "read-tree", base, env={"GIT_INDEX_FILE": str(idx)})
        n_files = 0
        blob_entries = []
        for kind, path, payload in entries:
            if kind == "del":  # 删除：-PATH
                git(repo, "update-index", "--force-remove", path,
                    env={"GIT_INDEX_FILE": str(idx)})
            else:
                # --no-filters：字节保真铁律——autocrlf 过滤会把盘上 CR 剥掉入库
                # （0dd51e84/8fa08cef 行尾 CR 事故族根因，第三次复发后根治）
                if kind == "blob":
                    blob_entries.append((path, payload))
                    sha = git(repo, "hash-object", "-w", "--no-filters", payload).stdout.decode().strip()
                else:
                    data, note = payload
                    if note:
                        print("EOL-NORMALIZE: %s %s" % (path, note))
                    sha = git(repo, "hash-object", "-w", "--no-filters", "--stdin",
                              input=data).stdout.decode().strip()
                git(repo, "update-index", "--add", "--cacheinfo", "100644,%s,%s" % (sha, path),
                    env={"GIT_INDEX_FILE": str(idx)})
            n_files += 1
        tree = git(repo, "write-tree", env={"GIT_INDEX_FILE": str(idx)}).stdout.decode().strip()
        commit = git(repo, "commit-tree", tree, "-p", base, "-F", args.msg_file).stdout.decode().strip()
        if args.dry_run:
            print("DRY-RUN: base=%s tree=%s commit=%s files=%d" % (base[:12], tree[:12], commit[:12], n_files))
            return 0
        r = git(repo, "update-ref", "refs/heads/%s" % args.branch, commit, base, check=False)
        if r.returncode != 0:
            print("CAS-FAIL: HEAD moved since read (%s); rebuild blob on fresh HEAD and retry." % base[:12])
            return 3
        _post_commit_sync(repo, args, commit, base, blob_entries)
        print("[main %s] committed via temp-index; files changed=%d (read back and verify!)" % (commit[:12], n_files))
        return 0
    finally:
        if idx.exists():
            idx.unlink()


# ── sentinel：共享 index 陈旧化哨兵（2026-11-17 整树回写事故定型） ──

def cmd_sentinel(args, repo=None):
    """判据三态（write-tree 一步定谳）：index 树==HEAD 树=干净；恰等某历史提交树=
    可证陈旧（index 零独有内容，--fix 自动 git reset mixed 零损失、不动工作树）；
    不匹配任何提交树=存在真实暂存意图，只报不动（他窗合法在途优先）。
    手工 plumbing（commit-tree/update-ref 绕 index）提交后必跑 --fix 收口。"""
    repo = Path(repo or ".")
    r = git(repo, "write-tree", check=False)
    if r.returncode != 0:
        print("SENTINEL-FAIL: write-tree failed (%s)"
              % r.stderr.decode("utf-8", "replace").strip()[:120])
        return 2
    t = r.stdout.decode().strip()
    head_tree = git(repo, "rev-parse", "HEAD^{tree}").stdout.decode().strip()
    if t == head_tree:
        print("SENTINEL: clean (index == HEAD tree)")
        return 0
    trees = git(repo, "log", "--format=%T", "--all").stdout.decode().split()
    if t in trees:
        if args.fix:
            r2 = git(repo, "reset", check=False)
            if r2.returncode != 0:
                print("SENTINEL-FIX-FAIL: git reset failed; converge manually.")
                return 3
            print("SENTINEL-FIX: stale index (== a historical commit tree, != HEAD) "
                  "-> reset to HEAD; worktree untouched.")
            return 0
        print("SENTINEL: STALE (index tree %s == a historical commit tree, != HEAD). "
              "Run `sentinel --fix` (git reset, zero-loss)." % t[:12])
        return 1
    print("SENTINEL: index tree %s matches NO commit tree -> real staged intent; "
          "NOT auto-resetting. 核归属后自行 commit 或 unstage。" % t[:12])
    return 1


# ── self-test ──

def cmd_self_test(args):
    failures = []
    with tempfile.TemporaryDirectory() as td:
        repo = Path(td) / "repo"
        repo.mkdir()
        git(repo, "init", "-b", "main")
        git(repo, "config", "user.name", "t")
        git(repo, "config", "user.email", "t@t")
        # 复刻真实仓库行尾环境：autocrlf=true 下 hash-object 必须 --no-filters 才字节保真
        git(repo, "config", "core.autocrlf", "true")
        # 混合行尾基线：CRLF / CRCRLF / LF 三态逐行不同
        mixed = b"## idx (2)\n" + b"| A | x |\r\n" + b"| B | y |\r\r\n" + b"| C | z |\n" + b"tail\n"
        (repo / "table.md").write_bytes(mixed)
        (repo / "m.txt").write_bytes(b"base commit\n")
        git(repo, "add", "table.md", "m.txt")
        git(repo, "commit", "-m", "base")

        def irow_ns(**kw):
            d = dict(file=str(repo / "table.md"), anchor=None, match_id=None,
                     row_file="", blob_out="", old_row_file=None, base=None,
                     base_out=None, count_from=None, count_to=None,
                     count_old=None, count_new=None)
            d.update(kw)
            return argparse.Namespace(**d)

        # ① index-row：锚 B 行后插行，行尾逐行保后缀
        (repo / "row.txt").write_bytes(b"| D | new |")
        rc = cmd_index_row(irow_ns(file=str(repo / "table.md"), anchor="| B |",
                                   row_file=str(repo / "row.txt"), blob_out=str(repo / "blob.bin")))
        expect = b"## idx (2)\n| A | x |\r\n| B | y |\r\r\n| D | new |\r\r\n| C | z |\ntail\n"
        got = (repo / "blob.bin").read_bytes()
        (rc == 0 and got == expect) or failures.append("index-row bytes: %r" % got)
        (repo / "table.md").write_bytes(got)  # 链式下一步：把上一步 blob 应用为工作态

        # ② 计数行替换恰一次
        (repo / "row2.txt").write_bytes(b"| E | e |")
        rc = cmd_index_row(irow_ns(file=str(repo / "table.md"), anchor="| D |",
                                   row_file=str(repo / "row2.txt"), blob_out=str(repo / "blob2.bin"),
                                   count_from=2, count_to=3, count_old="(2)", count_new="(3)"))
        got2 = (repo / "blob2.bin").read_bytes()
        (rc == 0 and b"## idx (3)\n" in got2 and b"## idx (2)\n" not in got2) or failures.append("count fix: %r" % got2[:40])

        # ③ commit：plumbing 落库 + 字节级回读
        msg = repo / "msg.txt"
        msg.write_bytes("测试提交\n".encode("utf-8"))
        base0 = git(repo, "rev-parse", "HEAD").stdout.decode().strip()
        rc = cmd_commit(argparse.Namespace(
            paths=["table.md=%s" % (repo / "blob2.bin"), "m.txt"], msg_file=str(msg),
            branch="main", dry_run=False, base=None), repo=repo)
        head = git(repo, "rev-parse", "HEAD").stdout.decode().strip()
        landed = git(repo, "show", "HEAD:table.md").stdout
        (rc == 0 and landed == got2) or failures.append("commit landed mismatch")

        # ③-syncA：CAS 成功后真实 index 应对齐新提交（幽灵暂存灭失）
        idx_tree = git(repo, "write-tree").stdout.decode().strip()
        head_tree = git(repo, "rev-parse", "%s^{tree}" % head).stdout.decode().strip()
        (idx_tree == head_tree) or failures.append("real-index sync: %s != %s" % (idx_tree[:12], head_tree[:12]))

        # ③b 盘面回填：盘面停在基点版 + BLOBFILE 提交新字节 → 盘面应对齐 blob（盘面落后灭失）
        (repo / "table.md").write_bytes(git(repo, "show", "HEAD:table.md").stdout)
        rc = cmd_commit(argparse.Namespace(
            paths=["table.md=%s" % (repo / "blob.bin")], msg_file=str(msg),
            branch="main", dry_run=False, base=None), repo=repo)
        got3 = (repo / "table.md").read_bytes()
        (rc == 0 and got3 == got) or failures.append("worktree sync: %r" % got3[:40])

        # ③c 并发保护：盘面偏离基点（他窗在途）→ 不覆盖
        (repo / "table.md").write_bytes(b"concurrent edit\n")
        rc = cmd_commit(argparse.Namespace(
            paths=["table.md=%s" % (repo / "row.txt")], msg_file=str(msg),
            branch="main", dry_run=False, base=None), repo=repo)
        got4 = (repo / "table.md").read_bytes()
        (rc == 0 and got4 == b"concurrent edit\n") or failures.append("worktree sync must skip concurrent: %r" % got4[:40])

        # ④ CAS：以旧基显式提交（HEAD 已被他窗推进）必须失败且不动 HEAD
        (repo / "m.txt").write_bytes(b"other window\n")
        git(repo, "add", "m.txt")
        git(repo, "commit", "-m", "race")
        raced_head = git(repo, "rev-parse", "HEAD").stdout.decode().strip()
        rc = cmd_commit(argparse.Namespace(
            paths=["m.txt"], msg_file=str(msg), branch="main", dry_run=False,
            base=base0), repo=repo)  # base0 = 竞速前旧 HEAD
        head_now = git(repo, "rev-parse", "HEAD").stdout.decode().strip()
        (rc == 3 and head_now == raced_head) or failures.append("CAS guard rc=%d head=%s" % (rc, head_now[:12]))

        # ④b 删除：-PATH 从树中移除文件
        rc = cmd_commit(argparse.Namespace(
            paths=["-m.txt"], msg_file=str(msg), branch="main", dry_run=False,
            base=None), repo=repo)
        landed_tree = git(repo, "ls-tree", "--name-only", "HEAD").stdout.decode()
        (rc == 0 and "m.txt" not in landed_tree) or failures.append("delete: rc=%d tree=%r" % (rc, landed_tree))

        # ⑤ claim 追加块
        (repo / "detail.md").write_bytes(b"### E-9 test\n- body line\n")
        (repo / "claim.txt").write_bytes("**认领**：测试块\n".encode("utf-8"))
        rc = cmd_claim(argparse.Namespace(file=str(repo / "detail.md"), text_file=str(repo / "claim.txt")))
        gotc = (repo / "detail.md").read_bytes()
        (rc == 0 and gotc.endswith("- body line\n\n**认领**：测试块\n".encode("utf-8"))) or failures.append("claim: %r" % gotc)

        # ⑥ 字节保真（8fa08cef 复现）：autocrlf=true 下按工作树路径提交混合行尾文件，
        #    CR 必须逐字节入库（缺 --no-filters 时此断言即红）
        (repo / "cr.md").write_bytes(b"## t\n| a | 1 |\r\n| b | 2 |\r\r\nend\n")
        rc = cmd_commit(argparse.Namespace(
            paths=["cr.md"], msg_file=str(msg),
            branch="main", dry_run=False, base=None), repo=repo)
        landed_cr = git(repo, "show", "HEAD:cr.md").stdout
        (rc == 0 and landed_cr == b"## t\n| a | 1 |\r\n| b | 2 |\r\r\nend\n") or \
            failures.append("byte fidelity under autocrlf: %r" % landed_cr[:40])

        # ⑦ sentinel：陈旧 index 侦测+定点修复（2026-11-17 整树回写事故形态）
        git(repo, "read-tree", "HEAD~1")  # 真实 index 骑回旧树=幽灵暂存形态
        rc = cmd_sentinel(argparse.Namespace(fix=False), repo=repo)
        rc == 1 or failures.append("sentinel stale-detect rc=%r" % rc)
        rc = cmd_sentinel(argparse.Namespace(fix=True), repo=repo)
        tree_now = git(repo, "write-tree").stdout.decode().strip()
        (rc == 0 and tree_now == git(repo, "rev-parse", "HEAD^{tree}").stdout.decode().strip()) or \
            failures.append("sentinel fix rc=%r tree=%s" % (rc, tree_now[:12]))
        rc = cmd_sentinel(argparse.Namespace(fix=False), repo=repo)
        rc == 0 or failures.append("sentinel clean rc=%r" % rc)

        # ⑧ 行尾守卫六行（规则表见文件头铁律 3）；⑦ 之后真实 index == HEAD 树
        git(repo, "config", "core.eol", "crlf")  # 检出形显式钉 CRLF：Windows 上与系统级 autocrlf=true 等价，不依赖平台

        def ns(paths, **kw):
            return argparse.Namespace(paths=paths, msg_file=str(msg), branch="main",
                                      dry_run=False, base=None, **kw)

        def head():
            return git(repo, "rev-parse", "HEAD").stdout.decode().strip()

        def landed(path):
            return git(repo, "show", "HEAD:%s" % path).stdout

        # ⑧-1 新文件盘面纯 CRLF → 转 LF 入库；含 NUL 的二进制放行不转
        (repo / "g-new.md").write_bytes(b"alpha\r\nbeta\r\n")
        rc = cmd_commit(ns(["g-new.md"]), repo=repo)
        (rc == 0 and landed("g-new.md") == b"alpha\nbeta\n") or \
            failures.append("row1 new crlf file -> lf: rc=%r %r" % (rc, landed("g-new.md")))
        (repo / "g-bin.dat").write_bytes(b"a\r\n\x00b\r\n")
        rc = cmd_commit(ns(["g-bin.dat"]), repo=repo)
        (rc == 0 and landed("g-bin.dat") == b"a\r\n\x00b\r\n") or \
            failures.append("binary with NUL must pass through untouched: rc=%r" % rc)

        # ⑧-2 autocrlf=true 检出后按盘面路径提交（完整链路）：LF blob 入库 → git checkout
        #      把盘面检出成 CRLF → 沿盘面行尾续写 → 按路径提交 → 入库 blob 仍为 LF
        (repo / "g-lf.md").write_bytes(b"l1\nl2\n")
        rc = cmd_commit(ns(["g-lf.md"]), repo=repo)
        (repo / "g-lf.md").unlink()
        git(repo, "checkout", "--", "g-lf.md")
        smudged = (repo / "g-lf.md").read_bytes()
        (rc == 0 and smudged == b"l1\r\nl2\r\n") or failures.append("row2 premise: checkout gave %r" % smudged)
        (repo / "g-lf.md").write_bytes(smudged + b"l3\r\n")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            rc = cmd_commit(ns(["g-lf.md"]), repo=repo)
        (rc == 0 and landed("g-lf.md") == b"l1\nl2\nl3\n") or \
            failures.append("row2 autocrlf checkout form must land as LF: rc=%r %r" % (rc, landed("g-lf.md")))
        ("盘面为 autocrlf 检出形，已按入库形归一" in out.getvalue()) or failures.append("row2 notice not printed")

        # ⑧-3 H 纯 LF、盘面混合（检出形旧段+LF 追加段）→ 拒绝，HEAD 不动
        (repo / "g-lf.md").write_bytes(b"l1\r\nl2\r\nl3\r\nl4\n")
        h0 = head()
        rc = cmd_commit(ns(["g-lf.md"]), repo=repo)
        (rc == 2 and head() == h0) or failures.append("row3 mixed disk over lf blob must refuse: rc=%r" % rc)

        # ⑧-4 H 混合行尾：只差行尾 / 有内容增量两种都拒绝；提示的 PATH=BLOBFILE 通道照常落库
        h0 = head()
        (repo / "cr.md").write_bytes(b"## t\n| a | 1 |\n| b | 2 |\nend\n")  # 逐行同文，仅 CR 后缀被洗
        rc = cmd_commit(ns(["cr.md"]), repo=repo)
        (rc == 2 and head() == h0) or failures.append("row4 eol-only rewrite of mixed blob must refuse: rc=%r" % rc)
        (repo / "cr.md").write_bytes(b"## t\n| a | 1 |\r\n| b | 2 |\r\r\nend\n+appended\n")
        rc = cmd_commit(ns(["cr.md"]), repo=repo)
        (rc == 2 and head() == h0) or failures.append("row4 real edit over mixed blob must refuse: rc=%r" % rc)
        (repo / "cr.blob").write_bytes(b"## t\n| a | 1 |\r\n| b | 2 |\r\r\nend\n+appended\n")
        rc = cmd_commit(ns(["cr.md=%s" % (repo / "cr.blob")]), repo=repo)
        (rc == 0 and landed("cr.md") == b"## t\n| a | 1 |\r\n| b | 2 |\r\r\nend\n+appended\n") or \
            failures.append("row4 blobfile remedy must land: rc=%r" % rc)

        # ⑧-5 H 纯 CRLF、盘面纯 LF/混合 → 拒绝（整文件行尾翻转）；--allow-eol-flip 显式放行
        (repo / "g-crlf.blob").write_bytes(b"c1\r\nc2\r\n")
        rc = cmd_commit(ns(["g-crlf.md=%s" % (repo / "g-crlf.blob")]), repo=repo)  # BLOBFILE 不过表
        (rc == 0 and landed("g-crlf.md") == b"c1\r\nc2\r\n") or \
            failures.append("row5 setup crlf blob: rc=%r %r" % (rc, landed("g-crlf.md")))
        h0 = head()
        (repo / "g-crlf.md").write_bytes(b"c1\nc2\n")
        rc = cmd_commit(ns(["g-crlf.md"]), repo=repo)
        (rc == 2 and head() == h0) or failures.append("row5 crlf -> lf flip must refuse: rc=%r" % rc)
        (repo / "g-crlf.md").write_bytes(b"c1\r\nc2\n")
        rc = cmd_commit(ns(["g-crlf.md"]), repo=repo)
        (rc == 2 and head() == h0) or failures.append("row5 crlf -> mixed must refuse: rc=%r" % rc)
        (repo / "g-crlf.md").write_bytes(b"c1\nc2\n")
        rc = cmd_commit(ns(["g-crlf.md"], allow_eol_flip=True), repo=repo)
        (rc == 0 and landed("g-crlf.md") == b"c1\nc2\n") or \
            failures.append("row5 --allow-eol-flip must land: rc=%r %r" % (rc, landed("g-crlf.md")))

        # ⑧-6 归一后与 H 逐字节相同 → 跳过该路径（同批其余路径照常入库）；全部跳过 → 无可提交内容
        h0 = head()
        (repo / "g-lf.md").write_bytes(b"l1\r\nl2\r\nl3\r\n")  # 内容未动，仅检出形
        (repo / "g-skip.txt").write_bytes(b"real change\n")
        rc = cmd_commit(ns(["g-lf.md", "g-skip.txt"]), repo=repo)
        tree = git(repo, "ls-tree", "-r", "--name-only", "HEAD").stdout.decode().split()
        (rc == 0 and head() != h0 and landed("g-lf.md") == b"l1\nl2\nl3\n" and "g-skip.txt" in tree) or \
            failures.append("row6 identical path skipped while others land: rc=%r" % rc)
        h0 = head()
        rc = cmd_commit(ns(["g-lf.md"]), repo=repo)
        (rc == 2 and head() == h0) or failures.append("row6 all skipped -> nothing to commit: rc=%r" % rc)

        # ⑨ index-row 单行替换：A/B 竞态复现、显式 --base 覆盖段与安全重建
        #    （6ee57dbe 事故族：后提交方持旧 blob 静默回退他窗行）
        mixed2 = (b"## idx (2)\n| E-0001 | old-a |\r\n| E-0002 | old-b |\r\r\n"
                  b"| E-0003 | keep |\ntail\n")
        (repo / "idx.md").write_bytes(mixed2)
        git(repo, "add", "idx.md")
        git(repo, "commit", "-m", "idx base")
        base0 = head()
        (repo / "olda.txt").write_bytes(b"| E-0001 | old-a |")
        (repo / "newa.txt").write_bytes(b"| E-0001 | new-a |")
        (repo / "oldb.txt").write_bytes(b"| E-0002 | old-b |")
        (repo / "newb.txt").write_bytes(b"| E-0002 | new-b |")
        (repo / "keeprow.txt").write_bytes(b"| E-0003 | keep |")

        # ⑨-1 正常更新：B 从基提交替换 E-0002，行尾继承、其余行零接触，基提交落盘绑定
        rc = cmd_index_row(irow_ns(file="idx.md", base=base0, match_id="E-0002",
                                   old_row_file=str(repo / "oldb.txt"),
                                   row_file=str(repo / "newb.txt"),
                                   blob_out=str(repo / "blobB.bin"),
                                   base_out=str(repo / "blobB.base")), repo=repo)
        blobB_expect = (b"## idx (2)\n| E-0001 | old-a |\r\n| E-0002 | new-b |\r\r\n"
                        b"| E-0003 | keep |\ntail\n")
        (rc == 0 and (repo / "blobB.bin").exists()
         and (repo / "blobB.bin").read_bytes() == blobB_expect) or \
            failures.append("9-1 replace bytes: rc=%r" % rc)
        (rc == 0 and (repo / "blobB.base").read_text().strip() == base0) or \
            failures.append("9-1 base binding: rc=%r" % rc)

        # ⑨-2 A 从同一基点更新 E-0001 并先提交（--base base0）→ HEAD 前移到 C1
        rc = cmd_index_row(irow_ns(file="idx.md", base=base0, match_id="E-0001",
                                   old_row_file=str(repo / "olda.txt"),
                                   row_file=str(repo / "newa.txt"),
                                   blob_out=str(repo / "blobA.bin"),
                                   base_out=str(repo / "blobA.base")), repo=repo)
        (rc == 0 and (repo / "blobA.base").read_text().strip() == base0) or \
            failures.append("9-2 A gen bound: rc=%r" % rc)
        rc = cmd_commit(argparse.Namespace(
            paths=["idx.md=%s" % (repo / "blobA.bin")], msg_file=str(msg),
            branch="main", dry_run=False, base=base0), repo=repo)
        c1 = head()
        (rc == 0 and head() != base0) or failures.append("9-2 A commit: rc=%r" % rc)
        (b"| E-0001 | new-a |" in git(repo, "show", "HEAD:idx.md").stdout) or \
            failures.append("9-2 A row landed")

        # ⑨-3 显式 --base 覆盖段：B 持旧 blobB 以旧基提交 → CAS 拒绝，A 行保住
        rc = cmd_commit(argparse.Namespace(
            paths=["idx.md=%s" % (repo / "blobB.bin")], msg_file=str(msg),
            branch="main", dry_run=False, base=base0), repo=repo)
        (rc == 3 and head() == c1) or \
            failures.append("9-3 CAS guard: rc=%r head=%s" % (rc, head()[:12]))
        (b"| E-0001 | new-a |" in git(repo, "show", "HEAD:idx.md").stdout) or \
            failures.append("9-3 A row preserved after CAS reject")

        # ⑨-4 CAS 拒绝后以新基点重建可提交：逐字节保留 A 行、共享 index 与混合行尾
        (repo / "finb.txt").write_bytes(b"| E-0002 | final-b |")
        rc = cmd_index_row(irow_ns(file="idx.md", base=c1, match_id="E-0002",
                                   old_row_file=str(repo / "oldb.txt"),
                                   row_file=str(repo / "finb.txt"),
                                   blob_out=str(repo / "blobB2.bin"),
                                   base_out=str(repo / "blobB2.base")), repo=repo)
        final_expect = (b"## idx (2)\n| E-0001 | new-a |\r\n| E-0002 | final-b |\r\r\n"
                        b"| E-0003 | keep |\ntail\n")
        (rc == 0 and (repo / "blobB2.base").read_text().strip() == c1) or \
            failures.append("9-4 rebuild bound to c1: rc=%r" % rc)
        (rc == 0 and (repo / "blobB2.bin").exists()
         and (repo / "blobB2.bin").read_bytes() == final_expect) or \
            failures.append("9-4 rebuild bytes: rc=%r" % rc)
        rc = cmd_commit(argparse.Namespace(
            paths=["idx.md=%s" % (repo / "blobB2.bin")], msg_file=str(msg),
            branch="main", dry_run=False, base=c1), repo=repo)
        (rc == 0 and git(repo, "show", "HEAD:idx.md").stdout == final_expect) or \
            failures.append("9-4 rebuild commit landed: rc=%r" % rc)
        c2 = head()
        idx_tree = git(repo, "write-tree").stdout.decode().strip()
        (idx_tree == git(repo, "rev-parse", "HEAD^{tree}").stdout.decode().strip()) or \
            failures.append("9-4 shared index aligned after rebuild")

        # ⑨-5 事故复现：同一旧基点的 blob 缺省基提交（=当前 HEAD）→ rc==0 但他窗行被静默回退
        (repo / "staleb.txt").write_bytes(b"| E-0002 | stale-b |")
        rc = cmd_index_row(irow_ns(file="idx.md", base=base0, match_id="E-0002",
                                   old_row_file=str(repo / "oldb.txt"),
                                   row_file=str(repo / "staleb.txt"),
                                   blob_out=str(repo / "blobBS.bin"),
                                   base_out=str(repo / "blobBS.base")), repo=repo)
        (rc == 0) or failures.append("9-5 stale gen: rc=%r" % rc)
        rc = cmd_commit(argparse.Namespace(
            paths=["idx.md=%s" % (repo / "blobBS.bin")], msg_file=str(msg),
            branch="main", dry_run=False, base=None), repo=repo)
        c3 = head()
        after = git(repo, "show", "HEAD:idx.md").stdout
        (rc == 0 and head() != c2) or failures.append("9-5 stale blob committed: rc=%r" % rc)
        (b"| E-0001 | old-a |" in after and b"| E-0002 | stale-b |" in after
         and b"| E-0002 | final-b |" not in after) or \
            failures.append("9-5 incident reproduced (rows reverted): %r" % after)

        # ⑨-6 ID 重复拒绝（替换目标必须唯一）
        (repo / "dup.md").write_bytes(b"## dup\n| E-0002 | one |\n| E-0002 | two |\n")
        git(repo, "add", "dup.md")
        git(repo, "commit", "-m", "dup base")
        dupbase = head()
        rc = cmd_index_row(irow_ns(file="dup.md", base=dupbase, match_id="E-0002",
                                   old_row_file=str(repo / "oldb.txt"),
                                   row_file=str(repo / "newb.txt"),
                                   blob_out=str(repo / "blobDup.bin"),
                                   base_out=str(repo / "blobDup.base")), repo=repo)
        (rc == 2 and not (repo / "blobDup.bin").exists()) or \
            failures.append("9-6 duplicate id refuse: rc=%r" % rc)

        # ⑨-7 旧行不匹配拒绝
        (repo / "wrongold.txt").write_bytes(b"| E-0003 | wrong |")
        rc = cmd_index_row(irow_ns(file="idx.md", base=head(), match_id="E-0003",
                                   old_row_file=str(repo / "wrongold.txt"),
                                   row_file=str(repo / "newb.txt"),
                                   blob_out=str(repo / "blobMis.bin"),
                                   base_out=str(repo / "blobMis.base")), repo=repo)
        (rc == 2 and not (repo / "blobMis.bin").exists()) or \
            failures.append("9-7 old-row mismatch refuse: rc=%r" % rc)

        # ⑨-8 无变化替换拒绝（新旧行逐字节相同）
        rc = cmd_index_row(irow_ns(file="idx.md", base=head(), match_id="E-0003",
                                   old_row_file=str(repo / "keeprow.txt"),
                                   row_file=str(repo / "keeprow.txt"),
                                   blob_out=str(repo / "blobNoop.bin"),
                                   base_out=str(repo / "blobNoop.base")), repo=repo)
        (rc == 2 and not (repo / "blobNoop.bin").exists()) or \
            failures.append("9-8 noop replace refuse: rc=%r" % rc)

        # ⑨-9 基提交无此路径拒绝
        rc = cmd_index_row(irow_ns(file="no-such.md", base=dupbase, match_id="E-0002",
                                   old_row_file=str(repo / "oldb.txt"),
                                   row_file=str(repo / "newb.txt"),
                                   blob_out=str(repo / "blobNR.bin"),
                                   base_out=str(repo / "blobNR.base")), repo=repo)
        (rc == 2 and not (repo / "blobNR.bin").exists()) or \
            failures.append("9-9 missing path refuse: rc=%r" % rc)

    if failures:
        print("SELF-TEST FAIL:")
        for f in failures:
            print("  -", f)
        return 1
    print("SELF-TEST OK (46/46)")
    return 0


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)

    p = sub.add_parser("claim", help="追加认领块到详情档")
    p.add_argument("--file", required=True)
    p.add_argument("--text-file", required=True)
    p.set_defaults(fn=cmd_claim)

    p = sub.add_parser("index-row", help="锚行后插行（--anchor）或按 E-ID 单行替换（--match-id，保行尾）")
    p.add_argument("--file", default="docs/EVIDENCE.md")
    p.add_argument("--anchor", default=None, help="插入模式：锚行前缀，如 '| E-0092 |'（与 --match-id 互斥）")
    p.add_argument("--match-id", default=None, help="替换模式：E-ID，如 E-0299（与 --anchor 互斥）")
    p.add_argument("--row-file", required=True, help="插入模式=新行；替换模式=替换后整行")
    p.add_argument("--blob-out", required=True)
    p.add_argument("--old-row-file", default=None, help="替换模式：期望旧行文本（唯一匹配校验，不符即拒）")
    p.add_argument("--base", default=None, help="替换模式：基提交（从该提交读文件构造 blob）")
    p.add_argument("--base-out", default=None, help="替换模式：输出基提交哈希文件，传给 commit --base 完成绑定")
    p.add_argument("--count-old", default=None, help="计数旧串，如 '证据索引（96 条）'")
    p.add_argument("--count-new", default=None)
    p.add_argument("--count-from", type=int, default=None, dest="count_from")
    p.add_argument("--count-to", type=int, default=None, dest="count_to")
    p.set_defaults(fn=cmd_index_row)

    p = sub.add_parser("commit", help="临时 index 提交（CAS 防 HEAD 竞速）")
    p.add_argument("paths", nargs="+", help="工作树路径；或 PATH=BLOBFILE 用预构造字节")
    p.add_argument("-F", "--msg-file", required=True)
    p.add_argument("--branch", default="main")
    p.add_argument("--base", default=None, help="显式基提交（缺省取当前 HEAD；自动窗可传认领时核定的基）")
    p.add_argument("--dry-run", action="store_true")
    p.add_argument("--allow-eol-flip", action="store_true",
                   help="放行行尾守卫第 ⑤ 行：HEAD blob 为纯 CRLF 而盘面为纯 LF/混合（有意的整文件归一）")
    p.set_defaults(fn=cmd_commit)

    p = sub.add_parser("sentinel", help="共享 index 陈旧化哨兵（--fix 仅复位可证陈旧）")
    p.add_argument("--fix", action="store_true")
    p.set_defaults(fn=cmd_sentinel)

    p = sub.add_parser("self-test", help="临时仓库全链路自测")
    p.set_defaults(fn=cmd_self_test)

    args = ap.parse_args(argv)
    return args.fn(args)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
