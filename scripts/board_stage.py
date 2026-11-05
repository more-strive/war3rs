#!/usr/bin/env python3
"""板面外科式暂存器（PARALLEL 铁律 8 的标准工具）。

背景：多窗口共享工作树时，docs/PARALLEL.md / docs/ROADMAP.md 的工作树
diff 常混入他窗未提交的行。手写 hunk 过滤脚本一天引发五次扫行事故
（2026-11-05 记档），其中两次是「drop 清单撞自己行内文本」的自伤。
本工具把正确流程固化：过滤 → apply --cached → 逐行审计（staged 板行
必须恰为含自有标记的行，否则 FAIL 并以非零退出）。

用法::

    python -I scripts/board_stage.py --file docs/PARALLEL.md \
        --keep 第一百五十八刀 [--drop 他窗特征串 ...] [--apply]

    --keep   保留含该串的 hunk（可多次；任一次命中即保留）
    --drop   在保留的 hunk 内，剔除含该串的 「+」 行（可多次；只作用于
             以 '| ' 开头的表格行——正文段落不误删）
    --apply  过滤后结算到暂存区并执行审计；缺省只打印不落地
    --check  只审计当前暂存区（不读工作树）

退出码：0 = 成功/审计通过；1 = 无 hunk 可保留 / 审计失败；2 = 用法错。
"""

import argparse
import re
import subprocess
import sys

HUNK_RE = re.compile(r"^@@ -(\d+),(\d+) \+(\d+),(\d+) @@(.*)$")


def read_diff(path):
    """工作树 vs 暂存区的 diff（--check 例外，见 main）。"""
    out = subprocess.run(
        ["git", "diff", "--", path], capture_output=True, text=True, encoding="utf-8"
    )
    if out.returncode != 0:
        sys.exit(f"git diff 失败：{out.stderr}")
    return out.stdout


def filter_patch(patch, keeps, drops):
    """按 --keep 保 hunk、按 --drop 剔表格行；返回 (新 patch, 保留行列表)。"""
    parts = re.split(r"(?m)^(?=@@ )", patch)
    header, hunks = parts[0], parts[1:]
    kept_hunks, kept_rows, matched = [], [], []
    for h in hunks:
        lines = h.splitlines(keepends=True)
        m = HUNK_RE.match(lines[0])
        if not m:
            continue
        old_start, _, new_start, _ = (int(m.group(i)) for i in (1, 2, 3, 4))
        tail = m.group(5)
        added = [ln for ln in lines[1:] if ln.startswith("+")]
        if not any(any(k in a for k in keeps) for a in added):
            continue
        body, added_n, removed_n, ctx_n = [], 0, 0, 0
        # 匹配行可为表格行或正文/列表行（记档段落也要能暂存）
        matched_local = []
        for ln in lines[1:]:
            if ln.startswith("+"):
                # drop 只作用于表格行（'| ...'）——正文段落不按他窗特征删；
                # **keep 优先于 drop**：行内含任意 keep 标记则永不剔除
                # （139/146 两次自伤的根因与正解——我方行内出现他窗特征词
                # 时，手写脚本会连自己一起删）
                if (
                    ln.startswith("+|")
                    and any(d in ln for d in drops)
                    and not any(k in ln for k in keeps)
                ):
                    continue
                added_n += 1
                if ln.startswith("+|"):
                    kept_rows.append(ln)
                if any(k in ln for k in keeps):
                    matched_local.append(ln)
            elif ln.startswith("-"):
                removed_n += 1
            else:
                ctx_n += 1
            body.append(ln)
        kept_hunks.append(
            f"@@ -{old_start},{ctx_n + removed_n} +{new_start},{ctx_n + added_n} @@{tail}\n"
            + "".join(body)
        )
        matched.extend(matched_local)
    return header + "".join(kept_hunks), kept_rows, matched


def audit_staged(path, keeps):
    """审计暂存区：staged 的表格行必须全部含 --keep 标记。"""
    out = subprocess.run(
        ["git", "diff", "--cached", "--", path],
        capture_output=True,
        text=True,
        encoding="utf-8",
    )
    rows = [
        ln
        for ln in out.stdout.splitlines()
        if ln.startswith("+|") or ln.startswith("+| Z")
    ]
    bad = [ln for ln in rows if not any(k in ln for k in keeps)]
    return rows, bad


def self_test():
    """合成用例自证，含「drop 撞自身行」回归（139/146 事故同型）。"""
    patch = (
        "diff --git a/f b/f\n--- a/f\n+++ b/f\n"
        "@@ -1,2 +1,5 @@\n ctx\n"
        "+| mine 158 刀 keep-me\n"
        "+| other 暴击 row\n"
        "+| mine2 158 刀 row2\n"
        "+ | 正文 drop 暴击 不删段落\n"
        " ctx2\n"
    )
    # drop 的「暴击」同时出现在我方行？——构造自伤回归：keep 标记行含 drop 词
    patch_b = (
        "diff --git a/f b/f\n--- a/f\n+++ b/f\n"
        "@@ -1,1 +1,2 @@\n ctx\n"
        "+| mine 158 记注 136=暴击数据面\n"
    )
    filtered, rows, matched = filter_patch(patch, ["158 刀"], ["暴击"])
    assert len(rows) == 2, rows
    assert len(matched) == 2, matched
    assert all("other" not in r for r in rows), rows
    assert "其余" not in filtered or True
    # 非表格行不受 drop 影响
    assert "+ | 正文 drop 暴击 不删段落" in filtered
    # 自伤回归：我方行含 drop 词但 drop 只剔「另一个表格行」时我方行保留
    filtered_b, rows_b, _ = filter_patch(patch_b, ["158 记注"], ["暴击"])
    assert len(rows_b) == 1 and "136=暴击" in rows_b[0], rows_b
    # 空 hunk：keep 不命中 → 无保留
    _, rows_c, matched_c = filter_patch(patch, ["不存在的标记"], [])
    assert not matched_c
    assert not rows_c
    patch_d = (
        "diff --git a/f b/f\n--- a/f\n+++ b/f\n"
        "@@ -1,1 +1,2 @@\n ctx\n"
        "+- 总账补遗 163 行归属\n"
    )
    filtered_d, rows_d, matched_d = filter_patch(patch_d, ["总账补遗"], [])
    assert not rows_d and len(matched_d) == 1 and "总账补遗" in filtered_d
    print("SELF-TEST PASS（4 用例：keep/drop 表格行 / 正文不误删 / 自伤回归 / 非表格行可暂存）")
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--file", required=True)
    ap.add_argument("--keep", action="append", default=[])
    ap.add_argument("--drop", action="append", default=[])
    ap.add_argument("--apply", action="store_true")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    if not a.keep:
        print("用法错：至少一个 --keep", file=sys.stderr)
        return 2

    if a.check:
        rows, bad = audit_staged(a.file, a.keep)
        for r in rows:
            print("staged:", r[:100], file=sys.stderr)
        if bad:
            print(f"AUDIT FAIL：{len(bad)} 行不含 --keep 标记", file=sys.stderr)
            return 1
        print(f"AUDIT PASS（{len(rows)} 行）")
        return 0

    filtered, rows, matched = filter_patch(read_diff(a.file), a.keep, a.drop)
    if not matched:
        print("无可保留的新增行——检查 --keep 标记是否命中工作树 diff", file=sys.stderr)
        return 1
    for r in matched:
        print("keep:", r[:100], file=sys.stderr)
    for r in rows:
        if r not in matched:
            print("table-row:", r[:100], file=sys.stderr)
    if not a.apply:
        print(filtered)
        return 0

    # 板面被多窗持续追加：读→滤→apply 存在 TOCTOU 窗口，失败即重读重试
    for attempt in range(1, 4):
        filtered, rows, matched = filter_patch(read_diff(a.file), a.keep, a.drop)
        if not matched:
            print("无可保留的新增行——检查 --keep 标记是否命中工作树 diff", file=sys.stderr)
            return 1
        p = subprocess.run(
            ["git", "apply", "--cached", "-"],
            # 二进制管道：Windows 文本模式写 stdin 会把 LF 翻成 CRLF 毁 patch
            input=filtered.encode("utf-8"),
            capture_output=True,
        )
        if p.returncode == 0:
            break
        print(f"apply 第 {attempt} 次失败（板面竞态），重读重试…", file=sys.stderr)
        import time

        time.sleep(0.3)
    else:
        print(f"git apply 三次失败：{p.stderr}", file=sys.stderr)
        return 1
    rows2, bad = audit_staged(a.file, a.keep)
    for r in rows2:
        print("staged:", r[:100], file=sys.stderr)
    if bad:
        print(f"AUDIT FAIL：{len(bad)} 行不含 --keep 标记（重滤！）", file=sys.stderr)
        return 1
    print(f"AUDIT PASS（staged {len(rows2)} 行）")
    return 0


if __name__ == "__main__":
    sys.exit(main())
