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

命令：
  claim     追加认领块到证据详情档（additive，UTF-8 LF，块前保证空行分隔）
  index-row 在 EVIDENCE.md 索引表锚行后插一行（--blob-out 输出 blob 文件供 commit 引用）
  commit    临时 index 提交：位置参数=工作树文件；--blob PATH=FILE=预先构造的字节文件
  sentinel  共享 index 陈旧化哨兵（write-tree 比对历史提交树；--fix 仅定点复位可证陈旧）
  self-test 在临时 git 仓库全链路自测

自动窗提交纪律：commit 输出的 files changed 数必须回读核对（COLLABORATION 规则 4）。
"""
import argparse
import os
import subprocess
import sys
import tempfile
from pathlib import Path


def run(args, cwd=None, check=True, env=None):
    e = dict(os.environ)
    if env:
        e.update(env)
    r = subprocess.run(args, cwd=cwd, capture_output=True, env=e)
    if check and r.returncode != 0:
        raise RuntimeError("%s failed (%d): %s" % (" ".join(args), r.returncode, r.stderr.decode("utf-8", "replace")))
    return r


def git(repo, *args, env=None, check=True):
    return run(["git"] + list(args), cwd=str(repo), check=check, env=env)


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


# ── index-row：EVIDENCE.md 锚行后插行 ──

def cmd_index_row(args):
    f = Path(args.file)
    lines = split_lines_eol(f.read_bytes())
    anchor_b = args.anchor.encode("utf-8")
    anchor_rows = [i for i, (t, _) in enumerate(lines) if t.lstrip().startswith(anchor_b)]
    if len(anchor_rows) != 1:
        print("ANCHOR-FAIL: %r matched %d rows (need exactly 1)" % (args.anchor, len(anchor_rows)))
        return 2
    at = anchor_rows[0]
    row_text = Path(args.row_file).read_bytes().rstrip(b"\r\n")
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


def cmd_commit(args, repo=None):
    repo = Path(repo or ".")
    base = args.base or git(repo, "rev-parse", "HEAD").stdout.decode().strip()
    envd, idx = _tmp_index(repo)
    try:
        git(repo, "read-tree", base, env={"GIT_INDEX_FILE": str(idx)})
        n_files = 0
        blob_entries = []
        for p in args.paths:
            if p.startswith("-"):
                path = p[1:]  # 删除：-PATH
                git(repo, "update-index", "--force-remove", path,
                    env={"GIT_INDEX_FILE": str(idx)})
            else:
                # --no-filters：字节保真铁律——autocrlf 过滤会把盘上 CR 剥掉入库
                # （0dd51e84/8fa08cef 行尾 CR 事故族根因，第三次复发后根治）
                path, _, blobfile = p.partition("=")
                if blobfile:
                    blob_entries.append((path, blobfile))
                    sha = git(repo, "hash-object", "-w", "--no-filters", blobfile).stdout.decode().strip()
                else:
                    sha = git(repo, "hash-object", "-w", "--no-filters", path).stdout.decode().strip()
                git(repo, "update-index", "--add", "--cacheinfo", "100644,%s,%s" % (sha, path),
                    env={"GIT_INDEX_FILE": str(idx)})
            n_files += 1
        if n_files == 0:
            print("COMMIT-REFUSE: no paths given")
            return 2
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

        # ① index-row：锚 B 行后插行，行尾逐行保后缀
        (repo / "row.txt").write_bytes(b"| D | new |")
        rc = cmd_index_row(argparse.Namespace(
            file=str(repo / "table.md"), anchor="| B |", row_file=str(repo / "row.txt"),
            blob_out=str(repo / "blob.bin"), count_from=None, count_to=None,
            count_old=None, count_new=None))
        expect = b"## idx (2)\n| A | x |\r\n| B | y |\r\r\n| D | new |\r\r\n| C | z |\ntail\n"
        got = (repo / "blob.bin").read_bytes()
        (rc == 0 and got == expect) or failures.append("index-row bytes: %r" % got)
        (repo / "table.md").write_bytes(got)  # 链式下一步：把上一步 blob 应用为工作态

        # ② 计数行替换恰一次
        (repo / "row2.txt").write_bytes(b"| E | e |")
        rc = cmd_index_row(argparse.Namespace(
            file=str(repo / "table.md"), anchor="| D |", row_file=str(repo / "row2.txt"),
            blob_out=str(repo / "blob2.bin"), count_from=2, count_to=3,
            count_old="(2)", count_new="(3)"))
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

    if failures:
        print("SELF-TEST FAIL:")
        for f in failures:
            print("  -", f)
        return 1
    print("SELF-TEST OK (13/13)")
    return 0


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)

    p = sub.add_parser("claim", help="追加认领块到详情档")
    p.add_argument("--file", required=True)
    p.add_argument("--text-file", required=True)
    p.set_defaults(fn=cmd_claim)

    p = sub.add_parser("index-row", help="EVIDENCE.md 锚行后插行（保行尾）")
    p.add_argument("--file", default="docs/EVIDENCE.md")
    p.add_argument("--anchor", required=True, help="锚行前缀，如 '| E-0092 |'")
    p.add_argument("--row-file", required=True)
    p.add_argument("--blob-out", required=True)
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
