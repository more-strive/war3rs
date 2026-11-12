#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0180 零桥探针：GameMain 静态残项的 Storm 侧与 Game.dll 字符串面。

收口 E-0035/E-0039 未决：
  * Game.dll 串直读：0x6f951e28（Ordinal_503 的 Logs 拼 fmt）/0x6f952d1c
    （*.pre 记录 fmt）/0x6f95193c（FileCache 拼 fmt）/0x6f951d50（单实例事件名复核）
  * Storm.dll 序号体（Storm RVA 空间，image_base 0x15000000，E-0098 同口径）：
    - 585：GameMain 装载段尾 Ordinal_585(buf)——装载/路径面定名
    - 460/469/565/567/568：注册命名段五桩 Storm 侧内部（E-0039 未决①）
    - 474：-datadir 取值包装（Game.dll 0x475b0）——缺省回落接线（E-0039 未决⑥）
    - 476/479/503：选项表遍历/命令行解析/串格式化对照（E-0039 已闭面复读锚）

输出：evidence/summaries/e0180-gamemain-storm.txt（确定性，无时间戳）。
"""

import hashlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
from parse_e0034_war3load import decode_one, Undecodable  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0180-gamemain-storm.txt"

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

LINES: list[str] = []
CHECKS: list[tuple[bool, str]] = []


def check(cond, msg):
    CHECKS.append((bool(cond), msg))


def decode_ext(blob, i, va):
    """decode_one + 本地兜底（同 E-0098 口径：01/29 组）。原样成功即原样返回。"""
    try:
        return decode_one(blob, i, va)
    except Undecodable:
        pass
    op = blob[i]
    if op in (0x01, 0x29):
        import struct

        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        names = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]
        mnem = "add" if op == 0x01 else "sub"
        if mod == 1 and rm != 4:
            d = blob[i + 2] - 256 if blob[i + 2] >= 0x80 else blob[i + 2]
            return 3, mnem, "[?%+#x], %s" % (d, names[reg])
        if mod == 2 and rm != 4:
            d = struct.unpack("<i", blob[i + 2 : i + 6])[0]
            return 6, mnem, "[?%+#x], %s" % (d, names[reg])
    raise Undecodable("opcode %#x 无本地兜底" % op)


def linear(pe, blob, tv, start, end, limit=400):
    out = []
    va = start
    while va < end and len(out) < limit:
        i = va - tv
        try:
            n, m, a = decode_ext(blob, i, va)
        except Undecodable as e:
            out.append((va, "<%s>" % e, blob[i : i + 8].hex(" ")))
            va += 1
            continue
        out.append((va, m, a))
        va += n
    return out


def bytes_at(pe, rva, n):
    off = pe.off(rva)
    return pe.data[off : off + n]


def main() -> None:
    game_dll = CORPUS / "Game.dll"
    storm_dll = CORPUS / "Storm.dll"
    gsha = hashlib.sha256(game_dll.read_bytes()).hexdigest()
    sha = hashlib.sha256(storm_dll.read_bytes()).hexdigest()
    check(gsha == GAME_SHA, "Game.dll sha256")
    check(sha == STORM_SHA, "Storm.dll sha256")
    game = Pe(str(game_dll))
    storm = Pe(str(storm_dll))

    LINES.append("# E-0180 GameMain 残项——Storm 侧与字符串面（零桥）")
    LINES.append(f"- Game.dll sha256 {gsha}")
    LINES.append(
        f"- Storm.dll sha256 {sha}（{storm_dll.stat().st_size}B，image_base 0x{storm.image_base:x}）"
    )

    # ---------- 1. Game.dll 串直读 ----------
    LINES.append("\n## 1. Game.dll 字符串直读（VA→RVA→off）")
    for va, tag in [
        (0x6F951E28, "Ordinal_503 的拼 fmt（GameMain 0x29825）"),
        (0x6F952D1C, "*.pre 枚举回调 fmt（FUN_6f04a9d0）"),
        (0x6F95193C, "FileCache 拼 fmt（FUN_6f04b850）"),
        (0x6F951D50, "单实例具名事件名（E-0039 复核）"),
    ]:
        rva = va - game.image_base
        s = game.cstr(rva)
        LINES.append(f"- 0x{va:x}（{tag}）= {s!r}")
        check(len(s) > 0, f"0x{va:x} 非空")

    # ---------- 2. Storm 序号体 ----------
    stv, sraddr, srsize = storm.text_span()
    sblob = storm.data[sraddr : sraddr + srsize]
    ex = storm.exports()
    iat = {}
    for _dll, funcs in storm.imports():
        for kind, key, slot_va in funcs:
            iat[slot_va] = key if kind == "name" else "Storm!ord%s" % key
    LINES.append(f"\n## 2. Storm 导出序号体（base={ex.get('base')}，非空导出={len(ex['table'])}）")
    LINES.append(f"（IAT 槽名解析覆盖 {len(iat)} 槽）")
    for tag, ordinal in [
        ("GameMain 装载段尾（路径 buf 实参）", 585),
        ("注册命名段：应用名", 567),
        ("注册命名段：构建号串", 565),
        ("注册命名段：构建号 0xcc10", 460),
        ("注册命名段：回调1", 469),
        ("注册命名段：回调2", 568),
        ("-datadir 取值包装（Game.dll 0x475b0）", 474),
        ("选项表遍历（对照）", 476),
        ("命令行解析（对照）", 479),
        ("串格式化（拼 Logs 用，对照）", 503),
    ]:
        ent = ex["table"].get(ordinal)
        if not ent:
            LINES.append(f"\n### Storm!{ordinal}（{tag}）：导出表无此序号")
            check(False, f"Storm!{ordinal} 在导出表")
            continue
        rva = ent[0]
        va = storm.image_base + rva
        LINES.append(f"\n### Storm!{ordinal}（{tag}）RVA=0x{rva:x} VA=0x{va:x}")
        seq = linear(storm, sblob, stv, rva, rva + 0x150, 90)
        stop = False
        for i, (sa, m, a) in enumerate(seq):
            note = ""
            if m == "call" and a.startswith("["):
                try:
                    slot = int(a.strip("[]"), 16)
                    note = "  ;→ " + iat.get(slot, "?")
                except ValueError:
                    pass
            LINES.append(f"  {sa:06x}  {m:8s} {a}{note}")
            if m == "ret":
                stop = True
                if i > 4:
                    break
        check(len(seq) > 0, f"Storm!{ordinal} 解码非空")

    # ---------- 3. Storm!474 长窗解码 + 注册全局引用普查 ----------
    LINES.append("\n## 3. Storm!474 长窗（-datadir 取值链至解析器 0x12010）")
    seq = linear(storm, sblob, stv, 0x11EE0, 0x12010, 200)
    for sa, m, a in seq:
        note = ""
        if m == "call" and a.startswith("["):
            try:
                slot = int(a.strip("[]"), 16)
                note = "  ;→ " + iat.get(slot, "?")
            except ValueError:
                pass
        LINES.append(f"  {sa:06x}  {m:8s} {a}{note}")

    LINES.append("\n## 4. 注册全局引用普查（.text 原始字节扫描 disp32/imm32）")
    for target, name in [
        (0x15055218, "585 路径缓冲"),
        (0x150551FC, "585 CS/返回指"),
        (0x1504BFE0, "565 app-title"),
        (0x1504C16C, "460 build"),
        (0x1504C060, "568 回调槽"),
        (0x15049494, "469 回调链头"),
    ]:
        pat = target.to_bytes(4, "little")
        hits = []
        cur = 0
        blob = storm.data
        while True:
            i = blob.find(pat, cur)
            if i < 0:
                break
            if sraddr <= i < sraddr + srsize:
                hits.append(storm.image_base + i)
            cur = i + 1
        LINES.append(f"- {name} 0x{target:x}: .text 引用 {len(hits)} 处 {['%x' % h for h in hits[:8]]}")
        check(len(hits) > 0, f"{name} 有引用")

    OUT.write_text("\n".join(LINES) + "\n", encoding="utf-8")
    ok = sum(1 for c, _ in CHECKS if c)
    head = "\n".join(LINES[:40])
    print(head)
    print(f"\n断言 {ok}/{len(CHECKS)} 通过；摘要 → {OUT}")


if __name__ == "__main__":
    main()
