# probe_e0212_scripts_j.py v1 — E-0212 DotA 第三脚本名位：顶名 vs `scripts\` 回落名（零桥）
#
# 缘起（2026-12-11 game_client 世界入口窗）：在档性矩阵 `e0212-mapfmt.txt` 只探
# 24 个顶名，记 DotA `war3map.j` ○；产品 `game_session` 脚本预读同口径，致
# DotA 默认政策落 ReadScript 失败。本探针增补探查 `scripts\war3map.j`
# （引擎第三脚本读面 FUN_6f1f0910＝先按名直查、后 `scripts\` 前缀回落，E-0211
# 增补J3），并对解出内容做机械计数（UTF-8/行数/CRLF/`constant function` 数/
# 单函数数组赋值密度——game_client 挂死锚）。
#
# 纪律：
#   - 提取产物属游戏资产：落仓外临时目录，不入库不提交；本报告只记 SHA-256 /
#     大小 / 机械计数字段 / 首行摘录。
#   - 机械判读仅限字节序可定的 LE 整数与确定性计数；语义未证处标 UNPROVEN。
#   - 档读取器复用 probe_e0130_mpq_effective.Arch（产品 Archive::read_file 的
#     独立镜像，E-0006/E-0007/E-0043）。
# 用法: python -I probe_e0212_scripts_j.py
# 输出确定性：固定名表+固定采样；连续两次运行同 sha256（stdout 由调用方落 summaries）。

import hashlib
import os
import re
import struct
import sys
import tempfile

sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
CORPUS = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"
DOTA = r"D:\code\GameCode\war3rs\testdata\DotA v6.83d.w3x"
NESTED_MPQ_OFFSET = 0x200

# 24 顶名（与 e0212-mapfmt.txt 在档性矩阵同序）＋增补回落名。
TOP_NAMES = [
    "war3map.w3e", "war3map.w3i", "war3map.w3u", "war3map.w3t", "war3map.w3b",
    "war3map.w3h", "war3map.w3d", "war3map.w3a", "war3map.w3q",
    "war3map.doo", "war3map.wpm", "war3map.shd", "war3map.j",
    "war3map.wtg", "war3map.wct", "war3map.wts", "war3map.imp",
    "war3mapMap.blp", "war3mapMap.tga", "war3mapPreview.blp", "war3mapPreview.tga",
    "war3map.txt", "war3map.doos", "war3mapExtra.txt",
]
FALLBACK_NAMES = ["scripts\\war3map.j", "scripts\\war3map.w3i", "scripts\\war3map.w3e"]

# game_client 挂死锚：该行所在的 map 定义函数（数组元素赋值密度）。
HANG_ANCHOR_LINE = 9884


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


def open_nested(blob, tmp):
    """切出嵌套 MPQ（@0x200）落临时盘后按 Arch 打开（probe_e0212_fmt 同法）。"""
    assert blob[:4] == b"HM3W", "非 HM3W 容器"
    assert blob[NESTED_MPQ_OFFSET:NESTED_MPQ_OFFSET + 4] == b"MPQ\x1a", "嵌套 MPQ 头缺失"
    sliced = os.path.join(tmp, "dota_nested.mpq")
    with open(sliced, "wb") as f:
        f.write(blob[NESTED_MPQ_OFFSET:])
    return Arch("custom-DotA683d", 0, sliced)


def main():
    out = []
    A = out.append
    A("E-0212 DotA 第三脚本名位探针（probe_e0212_scripts_j.py v1，零桥）")
    A("目标 Game.dll sha256=%s" % GAME_DLL_SHA256)
    A("语料：testdata/DotA v6.83d.w3x（磁盘）；嵌套 MPQ 偏移=0x200（E-0212 事实C）")
    A("提取落点：仓外临时目录（资产不入库）")
    A("")

    blob = open(DOTA, "rb").read()
    A("=== custom-DotA683d ===")
    A("  源 DotA v6.83d.w3x sha256=%s size=%d" % (sha256_bytes(blob), len(blob)))
    tmp = os.path.join(tempfile.gettempdir(), "e0212_scripts_j")
    os.makedirs(tmp, exist_ok=True)
    arc = open_nested(blob, tmp)
    A("  嵌套 MPQ 头: hash_slots=%d block_entries=%d sector=0x%x" % (
        arc.hash_size, arc.block_count, arc.sector))

    # ---- 顶名 24＋回落名：按名读结果（MISSING=hash 未命中） ----
    hits = 0
    decoded = {}
    for name in TOP_NAMES + FALLBACK_NAMES:
        nb = name.encode("ascii")
        hit = arc.find_neutral(nb)
        if hit is None:
            A("  %-22s -> 未命中（hash 表无此名）" % name)
            continue
        slot, _lp, bi = hit
        off, disk, real, fl = arc.blocks[bi]
        data, err = arc.read_file(nb)
        if err is not None:
            A("  %-22s -> hash slot=%d block#%d offset=0x%x disk=%d real=%d flags=0x%08x 读取失败=%s"
              % (name, slot, bi, off, disk, real, fl, err))
            continue
        hits += 1
        decoded[name] = data
        A("  %-22s -> hash slot=%d block#%d offset=0x%x disk=%d real=%d flags=0x%08x sha256=%s"
          % (name, slot, bi, off, disk, real, fl, sha256_bytes(data)))
    A("  按名可读命中=%d/%d（顶名 24＋回落名 %d）" % (
        hits, len(TOP_NAMES) + len(FALLBACK_NAMES), len(FALLBACK_NAMES)))
    A("  顶名 war3map.j 在档=%s；scripts\\war3map.j 在档=%s" % (
        "war3map.j" in decoded, "scripts\\war3map.j" in decoded))
    A("")

    # ---- 解出内容机械计数（仅 scripts\war3map.j） ----
    key = "scripts\\war3map.j"
    if key not in decoded:
        A("scripts\\war3map.j 不可读——后续计数跳过（UNPROVEN）")
    else:
        data = decoded[key]
        A("=== scripts\\war3map.j 内容机械计数 ===")
        A("  字节长=%d sha256=%s" % (len(data), sha256_bytes(data)))
        try:
            text = data.decode("utf-8")
            utf8 = True
        except UnicodeDecodeError as e:
            text = data.decode("utf-8", "replace")
            utf8 = False
            A("  UTF-8 解码失败：%s（后续计数按 replacement 进行，标 UNPROVEN）" % e)
        A("  UTF-8 有效=%s" % utf8)
        A("  非 ASCII 字节数=%d" % sum(1 for b in data if b > 0x7F))
        A("  CRLF 数=%d 裸 LF 数=%d" % (data.count(b"\r\n"), data.count(b"\n") - data.count(b"\r\n")))
        lines = text.split("\n")
        A("  行数（按 LF 切分）=%d" % len(lines))
        A("  首行摘录=%r" % lines[0][:40])
        cfunc = [i + 1 for i, l in enumerate(lines) if re.match(r"\s*constant function\s+\w+\s+takes", l)]
        A("  `constant function` 声明数=%d 首见行=%s" % (len(cfunc), cfunc[0] if cfunc else None))
        vjass = sum(
            len(re.findall(p, text, re.M))
            for p in (r"^\s*library\b", r"^\s*scope\b", r"^\s*struct\b", r"^\s*endlibrary\b",
                      r"^\s*implements\b", r"^\s*method\b")
        )
        A("  vJass 构造命中数（library/scope/struct/method）=%d" % vjass)

        # 挂死锚：HANG_ANCHOR_LINE 所在的函数与其数组元素赋值条数。
        start = None
        for i in range(HANG_ANCHOR_LINE - 1, -1, -1):
            m = re.match(r"\s*(?:constant\s+)?function\s+(\w+)\s+takes", lines[i])
            if m:
                start = (i, m.group(1))
                break
        if start is None:
            A("  挂死锚：第 %d 行所在函数未定位（UNPROVEN）" % HANG_ANCHOR_LINE)
        else:
            i0, fname = start
            i1 = next((j for j in range(i0, len(lines)) if re.match(r"\s*endfunction", lines[j])), None)
            body = lines[i0:i1] if i1 is not None else lines[i0:]
            arr = sum(1 for l in body if re.match(r"\s*set\s+\w+\[.*\]\s*=", l))
            A("  挂死锚：第 %d 行∈函数 %s（行 %d..%d，%d 行）数组元素赋值 `set a[i]=…` 条数=%d"
              % (HANG_ANCHOR_LINE, fname, i0 + 1, (i1 or 0) + 1, len(body), arr))
    A("")

    # 全 map 定义函数数组赋值密度 Top3（确定性排序：条数降序、行号升序）。
    if key in decoded:
        density = []
        cur = None
        for i, l in enumerate(lines):
            m = re.match(r"\s*(?:constant\s+)?function\s+(\w+)\s+takes", l)
            if m:
                cur = [m.group(1), i + 1, 0]
                continue
            if cur is None:
                continue
            if re.match(r"\s*endfunction", l):
                density.append(tuple(cur))
                cur = None
                continue
            if re.match(r"\s*set\s+\w+\[.*\]\s*=", l):
                cur[2] += 1
        density.sort(key=lambda t: (-t[2], t[1]))
        A("=== 全图数组元素赋值密度 Top3（函数名, 起始行, 条数） ===")
        for row in density[:3]:
            A("  %s, %d, %d" % row)

    text = "\n".join(out) + "\n"
    sys.stdout.write(text)
    sys.stdout.write("E-0212 scripts-j 探针完成: 行数=%d sha256=%s\n" % (
        len(out), sha256_bytes(text.encode("utf-8"))))


if __name__ == "__main__":
    main()
