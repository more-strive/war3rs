#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0141 零桥探针：观察者未决四体指令级转录。

收口 E-0133 未决①②③+边界沿承（本档认领块 2026-11-11 22:4x）：
  * FUN_6f0566b0（插入收尾——未决①：计数维护反推→逐指）；
  * FUN_6f0567e0（rehash 走查——未决②：重排后节点重分布算法）；
  * FUN_6f056e00（注销原语——未决③：调用形状记录→体级）；
  * FUN_6f055d30（真表构造器——初值未证→定案）。

解码器复用 probe_e0115 的 decode_ext/linear（E-0117 同款导入模式）；
上游已解形态原样透传，本探针零增补（不改共用文件）。

输出：evidence/summaries/e0141-observer-undec.txt（确定性，无时间戳）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
from parse_e0033_imports import Pe as _Pe  # noqa: E402
from probe_e0115_observer_layout import linear, raw_at, read_u32, check, CHECKS  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0141-observer-undec.txt"

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# E-0133 未决四体（认领块转录对象）
FN_INSERT_TAIL = 0x6F0566B0   # 未决①：插入收尾（ecx=真表）
FN_REHASH_WALK = 0x6F0567E0   # 未决②：rehash 走查
FN_UNREGISTER = 0x6F056E00    # 未决③：注销原语（键,值）
FN_TABLE_CTOR = 0x6F055D30    # 边界：真表构造器（初值）
FN_UNREGISTER_CONT = 0x6F056E20  # 未决③续段（FUN_6f056e00 非空路尾跳目标）

LINE = []


def linear2(pe, start, limit=0x180):
    """E-0141 本地解码：probe_e0115.linear + 66 FF 组（inc/dec word r/m16）兜底。

    兜底收在本探针（不改共用文件，E-0098 惯例）。
    """
    import probe_e0115_observer_layout as base
    from parse_e0034_war3load import decode_one, Undecodable

    tv_rva, raddr, rsize = pe.text_span()
    tv = pe.image_base + tv_rva
    blob = pe.data[raddr:raddr + rsize]

    def dec(i, va):
        try:
            return decode_one(blob, i, va)
        except Undecodable:
            pass
        if blob[i] == 0x66 and i + 1 < len(blob) and blob[i + 1] == 0x01 and (blob[i + 2] >> 6) == 1:
            # 66 01 /r（mod1）= ADD word r/m16, r16（FUN_6f0562c0 计数回绕减一形态）
            modrm = blob[i + 2]
            rm = modrm & 7
            reg = (modrm >> 3) & 7
            d = blob[i + 3]
            disp = d - 256 if d >= 0x80 else d
            r16 = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"]
            return 5, "add", "word %s, %s" % (base.mem_rm(rm, disp), r16[reg])
        if blob[i] == 0x66 and i + 1 < len(blob) and blob[i + 1] == 0xFF:
            modrm = blob[i + 2]
            mod = modrm >> 6
            reg = (modrm >> 3) & 7
            rm = modrm & 7
            names = {0: "inc", 1: "dec"}
            if mod == 3:
                r16 = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"]
                return 4, names.get(reg, "??%d" % reg), r16[rm] if reg in names else "word?, %s" % r16[rm]
            if mod == 1 and rm != 4:
                d = blob[i + 3]
                disp = d - 256 if d >= 0x80 else d
                arg = base.mem_rm(rm, disp)
                if reg in names:
                    return 5, names[reg], "word " + arg
                return 5, "??%d" % reg, "word " + arg
            if mod == 2 and rm != 4:
                d = struct.unpack_from("<i", blob, i + 3)[0]
                arg = base.mem_rm(rm, d)
                if reg in names:
                    return 8, names[reg], "word " + arg
                return 8, "??%d" % reg, "word " + arg
        raise Undecodable("opcode %#x（副 %#x）E-0141 兜底未覆盖 @%x"
                          % (blob[i], blob[i + 1] if i + 1 < len(blob) else 0, va))

    out = []
    i0 = start - tv
    i = i0
    while i - i0 < limit:
        va = tv + i
        try:
            ln, mnem, arg = dec(i, va)
        except Undecodable as e:
            out.append((va, 1, "???", str(e)))
            break
        out.append((va, ln, mnem, arg))
        i += ln
        if mnem == "ret" or mnem.startswith("ret"):
            # ret 后随 int3/对齐零则确认边界（base.linear 同规）
            j = i
            while j - i0 < limit and blob[j] == 0xCC:
                j += 1
            break
    return out


def emit(s=""):
    print(s)
    LINE.append(s)


def disasm_block(pe, title, va, limit=0x180, dec=None):
    emit("## %s（0x%x） 指令级转录" % (title, va))
    seq = linear2(pe, va, limit) if dec == "e0141" else linear(pe, va, limit)
    check(bool(seq), "%s @%#x 非空转录" % (title, va))
    for (a, ln, mnem, arg) in seq:
        emit("  %08x  %-8s %s" % (a, mnem, arg))
    emit()
    return seq


def main():
    game = Pe(CORPUS / "Game.dll")
    sha = hashlib.sha256(game.data).hexdigest()
    check(sha == GAME_SHA, "Game.dll sha256 基线一致 %s" % sha[:16])
    emit("# E-0141 观察者未决四体零桥转录（Game.dll %s）" % sha[:16])
    emit()

    # ---- ① 插入收尾 FUN_6f0566b0（66 FF 前缀组 → linear2） ----
    tail = disasm_block(game, "FUN_6f0566b0（插入收尾；E-0133 未决①）", FN_INSERT_TAIL, dec="e0141")
    txt = " ".join("%s %s" % (m, a) for (_, _, m, a) in tail)
    # 假设验证：计数维护（word [真表+2] inc 形态）
    check("word [ecx+2]" in txt, "未决①定案：FUN_6f0566b0 = inc word [真表+2]")
    check("0x6f055fd0" in txt, "插入收尾条件跳重排 FUN_6f055fd0 在场")
    check("ret" in " ".join(m for (_, _, m, _) in tail), "插入收尾有 ret（独立体）")

    # ---- ② rehash 走查 FUN_6f0567e0 ----
    rehash = disasm_block(game, "FUN_6f0567e0（rehash 走查；E-0133 未决②）", FN_REHASH_WALK, 0x200)
    rtxt = " ".join("%s %s" % (m, a) for (_, _, m, a) in rehash)
    check("0x6fbb8784" in rtxt, "rehash 消亡路池回收（0x6fbb8784）在场")
    check(len(rehash) >= 8, "rehash 走查体规模 ≥8 指令（可判定性前提）")

    # ---- ③ 注销原语 FUN_6f056e00（前段）+ 续段 0x6f056e20 ----
    unreg = disasm_block(game, "FUN_6f056e00（注销原语前段；E-0133 未决③）", FN_UNREGISTER, 0x20)
    utxt = " ".join("%s %s" % (m, a) for (_, _, m, a) in unreg)
    check("[ecx+0x8]" in utxt, "注销前段：宿主 +8 真表空门在场")
    unreg2 = disasm_block(game, "FUN_6f056e20（注销原语续段；非空路尾跳目标）", FN_UNREGISTER_CONT, 0x200)
    u2txt = " ".join("%s %s" % (m, a) for (_, _, m, a) in unreg2)
    check("6f04d1f0" in u2txt or "0x6fbb8784" in u2txt or "6f04d150" in u2txt,
          "注销续段与节点池族关联（若直接触池）")
    check(len(unreg2) >= 8, "注销续段规模 ≥8 指令")

    # ---- ③b 注销收尾 FUN_6f0562c0（0x6f056f1e 调用点新锚） ----
    decnt = disasm_block(game, "FUN_6f0562c0（注销收尾计数维护；0x6f056f1e 调用）", 0x6F0562C0, 0x80, dec="e0141")
    dtxt = " ".join("%s %s" % (m, a) for (_, _, m, a) in decnt)
    check("word [ecx+2]" in dtxt or "word [edi+2]" in dtxt or "word [esi+2]" in dtxt,
          "注销收尾：真表 +2 计数 dec 写点在场（word 域）")

    # ---- ④ 真表构造器 FUN_6f055d30 ----
    ctor = disasm_block(game, "FUN_6f055d30（真表构造器；初值）", FN_TABLE_CTOR, 0x120)
    ctxt = " ".join("%s %s" % (m, a) for (_, _, m, a) in ctor)
    check("0x400" in ctxt, "构造器初值立即数 0x400（旗标 0/掩码 4/计数 0 打包）在场")
    check("ret" in " ".join(m for (_, _, m, _) in ctor), "构造器有 ret（独立体）")

    emit("## 摘要")
    ok = sum(1 for (o, _) in CHECKS if o)
    emit("断言 %d/%d 通过" % (ok, len(CHECKS)))
    for (o, msg) in CHECKS:
        emit("  [%s] %s" % ("PASS" if o else "FAIL", msg))
    emit()
    OUT.write_text("\n".join(LINE) + "\n", encoding="utf-8")
    print("written:", OUT, "sha256:",
          hashlib.sha256(OUT.read_bytes()).hexdigest()[:16], file=sys.stderr)


if __name__ == "__main__":
    main()
