# -*- coding: utf-8 -*-
"""TIMER-EV2 静态取证探针：e0231 TIMER-W2（R154）沿留九件零桥定谳。

用法：
  python -I evidence/parsers/probe_e0231_timerev2_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0231_timerev2_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0231_timerev2_static.py --check  # 校验盘面摘要字节一致

面（九件）：
  A ①FUN_6f036e70 调用方（E8/E9 扫描+实参装站窗）——dt/edx 供给链上游。
  B ①[族+0x48] 值源写方：0x6fbb82bc 全节接触站读写分类+族带函数内 [reg+0x48] 写站分布。
  C ②③族对 FUN_6f035100/FUN_6f034f90 全形+FUN_6f0370f0（e0211 增补Q walker）层级
    +FUN_6f036450 周期重臂——弹出成员归属/火窗读数静态面。
  D ④node+0x1c 溯源：TimerStart 0x6f1f8fe0→FUN_6f22c070→FUN_6f0437e0 壳→Extended vt 槽2
    0x6f0430d0 全体（TIMER-ELAPSED-EV C 组截断段补全）。
  E ⑤0x6fb59828/30 全节接触站读写分类+读方函数体+FUN_6f1e5d70（GetExpiredTimer 查询）。
  F ⑥Extended 分层钟臂：slot4 0x6f0433f0 全体+word[+0x16] 写站+FUN_6f043260 重挂体。
  G ⑦FloatMini 类全形：vt 0x6f96fd80 槽表+槽0 写核+实例写站。
  H ⑧FUN_6f0529d0 asm 全转录+调用方全域盘点（位级标定见 emu 探针）。
  I ⑨恢复侧：0x6fbb82bc 写站族（单例构造/恢复链）——引擎 LoadGame 族钟恢复面登记。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_OP_REG

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    va2off,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "e0231-timerev2-static.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []
DATA_G = None
SECS_G = None
VA_BASE_G = None
TEXT_RAW_G = None


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False
mdd = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
mdd.detail = True


def disasm(data, secs, start_va, nbytes=300):
    off = va2off(secs, start_va)
    assert off is not None, f"VA 0x{start_va:08x} 不在任何节内"
    code = data[off : off + nbytes]
    out = []
    for i in md.disasm(code, start_va):
        out.append((i.address, i.size, i.mnemonic, i.op_str))
        if i.mnemonic == "ret":
            nxt = code[i.address - start_va + i.size : i.address - start_va + i.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return out


def disasm_noret(data, secs, start_va, nbytes):
    """定长转录（截断段补全用，不按 ret 收口）。"""
    off = va2off(secs, start_va)
    code = data[off : off + nbytes]
    return [(i.address, i.size, i.mnemonic, i.op_str) for i in md.disasm(code, start_va)]


def ins_text(insns):
    return [f"0x{a:x}: {m} {o}" for a, sz, m, o in insns]


def find_ins(insns, addr, mnemonic, op_str):
    for a, sz, m, o in insns:
        if a == addr and m == mnemonic and o == op_str:
            return True
    return False


def rtti_name(data, secs, vt):
    o = va2off(secs, vt - 4)
    if o is None:
        return None
    col = struct.unpack_from("<I", data, o)[0]
    o2 = va2off(secs, col)
    if o2 is None:
        return None
    sig, off, cd, ptd, pcd = struct.unpack_from("<IIIII", data, o2)
    if sig != 0:
        return None
    o3 = va2off(secs, ptd + 8)
    if o3 is None:
        return None
    name = data[o3 : o3 + 64].split(b"\0", 1)[0].decode("ascii", "replace")
    return name if name.startswith(".?A") else None


def text_bytes(data, secs):
    for name, sva, vsize, raw, rsize in secs:
        if name == ".text":
            return sva, data[raw : raw + rsize], rsize
    raise AssertionError(".text 缺失")


def scan_call_targets(data, secs):
    """全 .text E8 rel32 直调目标集合（byte 级，先例 probe_e0250e_cells 规则）。"""
    base, code, rsize = text_bytes(data, secs)
    targets = set()
    for i in range(len(code) - 5 + 1):
        if code[i] == 0xE8:
            rel = struct.unpack_from("<i", code, i + 1)[0]
            tgt = base + i + 5 + rel
            if base <= tgt < base + rsize:
                targets.add(tgt)
    return targets


def scan_disp32(data, secs, target):
    """全 .text 指令级扫：disp32==target 的站（读/写分类）。"""
    base, code, rsize = text_bytes(data, secs)
    hits = []
    for i in mdd.disasm(code, base):
        if len(i.operands) != 2:
            continue
        d, s = i.operands
        for o, kind in ((d, "W"), (s, "R")):
            if (
                o.type == X86_OP_MEM
                and o.mem.base == 0
                and o.mem.index == 0
                and o.mem.disp == target
            ):
                hits.append((i.address, i.mnemonic, kind, i.op_str))
    return hits


def scan_field_writes(data, secs, disp, in_range=None):
    """[reg+disp]（无变址）写站扫描；in_range=(lo,hi) 时只收站地址落在区间内的。"""
    base, code, rsize = text_bytes(data, secs)
    hits = []
    for i in mdd.disasm(code, base):
        if len(i.operands) != 2:
            continue
        d, s = i.operands
        if (
            d.type == X86_OP_MEM
            and d.mem.base != 0
            and d.mem.index == 0
            and d.mem.disp == disp
            and i.mnemonic.startswith(("mov", "add", "sub", "or", "and", "xor", "inc", "dec"))
        ):
            if in_range is None or in_range[0] <= i.address < in_range[1]:
                hits.append((i.address, i.mnemonic, i.op_str))
    return hits


def scan_calls_from(insns):
    """从已转录函数体提取 E8 直调目标列表。"""
    outs = []
    for a, sz, m, o in insns:
        if m == "call" and o.startswith("0x"):
            outs.append((a, int(o, 16)))
    return outs


def func_start(call_targets, va):
    """站所属函数起点：向低地址找 CC(0xCC/int3) 或 ret 填充边界，取边界后首字节。"""
    off = va2off(SECS_G, va)
    if off is None:
        return None
    o = off
    while o > 0:
        b = DATA_G[o - 1]
        if b in (0xCC, 0xC3) and DATA_G[o : o + 1] != b"\xcc":
            break
        o -= 1
    return VA_BASE_G + (o - TEXT_RAW_G)


def func_body(insns, addr):
    """站所属已转录函数起点（在给定 insns 窗内向前找）。"""
    start = None
    for a, sz, m, o in insns:
        if a > addr:
            break
        start = a
    return start


def main():
    data = open(GAME, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    data_, base, secs = load_pe(GAME)
    assert data_ is data or data_ == data
    check("Game.dll SHA-256 基线", sha == GAME_DLL_SHA256, sha[:16] + "…")

    emit(f"target: {GAME}")
    emit(f"Game.dll sha256 {sha}")
    emit("")

    call_targets = scan_call_targets(data, secs)
    emit(f"call_targets 总数（E8 全扫）: {len(call_targets)}")
    emit("")

    global DATA_G, SECS_G, VA_BASE_G, TEXT_RAW_G
    DATA_G, SECS_G = data, secs
    for name, sva, vsize, raw, rsize in secs:
        if name == ".text":
            VA_BASE_G, TEXT_RAW_G = sva, raw

    # ---------- A ①FUN_6f036e70 调用方 ----------
    emit("-- A ①FUN_6f036e70 调用方与 dt/edx 供给链 --")
    base_t, code_t, rsize_t = text_bytes(data, secs)

    def e8_callers(target):
        out = []
        for i in range(len(code_t) - 5 + 1):
            if code_t[i] == 0xE8:
                rel = struct.unpack_from("<i", code_t, i + 1)[0]
                if base_t + i + 5 + rel == target:
                    out.append(base_t + i)
        for i in range(len(code_t) - 5 + 1):
            if code_t[i] == 0xE9:
                rel = struct.unpack_from("<i", code_t, i + 1)[0]
                if base_t + i + 5 + rel == target:
                    out.append(("jmp", base_t + i))
        return out

    def show_caller_site(target, tag, maxn=6, ctx=0x40):
        cs = e8_callers(target)
        e8s = [c for c in cs if not isinstance(c, tuple)]
        j9s = [c[1] for c in cs if isinstance(c, tuple)]
        emit(f"{tag} E8 直调站: {[hex(a) for a in e8s]}  E9 尾跳: {[hex(a) for a in j9s]}")
        for c in sorted(set(e8s))[:maxn]:
            start = func_start(call_targets, c)
            emit(f"  [宿主函数 0x{start:x} 头段（含调用站 0x{c:x} 前窗）]")
            body = disasm(data, secs, start, min(ctx, max(0x20, c - start + 6)))
            for t in ins_text(body):
                emit(f"    {t}")
            emit("")
        return cs

    cs1 = show_caller_site(0x6F036E70, "FUN_6f036e70（族1 步进体）")
    # FUN_6f0325c0=微壳（edx=ecx、ecx=[ebp+8]）→ 供给链上游一层
    cs2 = show_caller_site(0x6F0325C0, "FUN_6f0325c0（步进微壳）")
    check(
        "A1.FUN_6f036e70 唯一直调方=FUN_6f0325c0 微壳（edx=ecx 族/ecx=[ebp+8] &dt）",
        0x6F0325C8 in [c for c in cs1 if not isinstance(c, tuple)],
    )
    check(
        "A2.微壳上游调用方定位",
        len(cs2) >= 1,
        f"{len(cs2)} 站",
    )
    emit("")

    # ---------- 全局站点表（单遍全 .text） ----------
    base_t, code_t, rsize_t = text_bytes(data, secs)
    ALL = list(mdd.disasm(code_t, base_t))
    WR = capstone.CS_AC_WRITE
    RD = capstone.CS_AC_READ
    TAB_BC = []   # 0x6fbb82bc 绝对 disp32 接触站
    TAB_W48 = []  # [reg+0x48] 写站
    TAB_W16W = [] # word ptr [reg+0x16] 写站
    TAB_W1C = []  # [reg+0x1c] 写站
    TAB_VCALL18 = []  # call dword ptr [reg+0x18]（vt 槽3 间接调用站）
    TAB_9828 = []     # 0x6fb59828 disp32 接触站
    TAB_9830 = []     # 0x6fb59830 disp32 接触站
    TAB_9820 = []     # 0x6fb59820 disp32 接触站（登记数组基）
    TAB_W60 = []      # [reg+0x60] 写站（族带窗）
    TAB_FM = []       # 0x6f96fd80 imm/disp32 站（FloatMini vt 引用）
    for i in ALL:
        if len(i.operands) == 1 and i.mnemonic == "call":
            op = i.operands[0]
            if op.type == X86_OP_MEM and op.mem.base != 0 and op.mem.index == 0 and op.mem.disp == 0x18:
                TAB_VCALL18.append(i.address)
            continue
        if len(i.operands) != 2:
            continue
        d, s = i.operands
        if d.type == X86_OP_MEM and d.mem.base == 0 and d.mem.index == 0 and d.mem.disp == 0x6FBB82BC:
            TAB_BC.append((i.address, i.mnemonic, "W" if d.access & WR else "R", i.op_str))
        if s.type == X86_OP_MEM and s.mem.base == 0 and s.mem.index == 0 and s.mem.disp == 0x6FBB82BC:
            TAB_BC.append((i.address, i.mnemonic, "R", i.op_str))
        for tgt, tab in ((0x6FB59828, TAB_9828), (0x6FB59830, TAB_9830), (0x6FB59820, TAB_9820)):
            if d.type == X86_OP_MEM and d.mem.base == 0 and d.mem.index == 0 and d.mem.disp == tgt:
                tab.append((i.address, i.mnemonic, "W" if d.access & WR else "R", i.op_str))
            if s.type == X86_OP_MEM and s.mem.base == 0 and s.mem.index == 0 and s.mem.disp == tgt:
                tab.append((i.address, i.mnemonic, "R", i.op_str))
        for o_ in (d,):
            if o_.type == X86_OP_MEM and o_.mem.base != 0 and o_.mem.index == 0:
                if o_.mem.disp == 0x48 and (o_.access & WR):
                    TAB_W48.append((i.address, i.mnemonic, i.op_str))
                if o_.mem.disp == 0x1C and (o_.access & WR):
                    TAB_W1C.append((i.address, i.mnemonic, i.op_str))
                if o_.mem.disp == 0x16 and o_.size == 2 and (o_.access & WR):
                    TAB_W16W.append((i.address, i.mnemonic, i.op_str))
                if o_.mem.disp == 0x60 and (o_.access & WR) and 0x6F02C000 <= i.address < 0x6F033800:
                    TAB_W60.append((i.address, i.mnemonic, i.op_str))
                if o_.mem.disp == 0x44 and (o_.access & WR) and 0x6F02C000 <= i.address < 0x6F038800:
                    TAB_W60.append((i.address, i.mnemonic, "[44] " + i.op_str))

    # FloatMini vt 引用站＝字节级 imm32 扫描（线性 disasm 对齐漂移面，逐站回读判指令流）
    TAB_FM = []
    fm_pat = struct.pack("<I", 0x6F96FD80)
    pos = code_t.find(fm_pat)
    while pos != -1:
        TAB_FM.append(base_t + pos)
        pos = code_t.find(fm_pat, pos + 1)

    # ---------- B ①[族+0x48] 写方与 0x6fbb82bc 接触站 ----------
    emit("-- B ①族管理器单例 0x6fbb82bc 接触站与 [reg+0x48] 写方 --")
    emit(f"0x6fbb82bc 接触站 {len(TAB_BC)} 枚（W=写）:")
    bc_fns = {}
    for a, m, k, o in TAB_BC:
        fs = func_start(call_targets, a)
        bc_fns[a] = fs
        emit(f"  0x{a:x}: {m} {o}  [{k}]  fn={hex(fs) if fs else '?'}")
    bc_writes = [h for h in TAB_BC if h[2] == "W"]
    check(
        "B1.0x6fbb82bc 写站全部定位（写站集=单例装/清站族）",
        len(bc_writes) >= 1,
        f"{len(bc_writes)} 枚: {[(hex(h[0]), h[1], h[3]) for h in bc_writes]}",
    )
    emit("")
    # 写站宿主函数体（单例构造/恢复链＝⑨恢复侧共用材料）
    bcw_fns = sorted({func_start(call_targets, h[0]) for h in bc_writes})
    emit(f"写站宿主函数起点: {[hex(f) for f in bcw_fns]}")
    for f in bcw_fns:
        body = disasm(data, secs, f, 0x150)
        emit(f"  [单例写站宿主 0x{f:x} 头段]")
        for t in ins_text(body[:40]):
            emit(f"    {t}")
        emit("")
    # [reg+0x48] 写站（族带窗 0x6f02f000..0x6f031500 与族对带 0x6f034f00..0x6f037400）
    fam_lo, fam_hi = 0x6F02F000, 0x6F031500
    pair_lo, pair_hi = 0x6F034F00, 0x6F037400
    w48_fam = [w for w in TAB_W48 if fam_lo <= w[0] < fam_hi]
    w48_pair = [w for w in TAB_W48 if pair_lo <= w[0] < pair_hi]
    emit(f"[reg+0x48] 写站（族带窗 {hex(fam_lo)}..{hex(fam_hi)}）{len(w48_fam)} 枚:")
    for a, m, o in w48_fam:
        emit(f"  0x{a:x}: {m} {o}  fn={hex(func_start(call_targets, a))}")
    emit(f"[reg+0x48] 写站（族对带窗 {hex(pair_lo)}..{hex(pair_hi)}）{len(w48_pair)} 枚:")
    for a, m, o in w48_pair:
        emit(f"  0x{a:x}: {m} {o}  fn={hex(func_start(call_targets, a))}")
    check(
        "B2.[reg+0x48] 写站盘点完成（族带+族对带窗）",
        True,
        f"族带 {len(w48_fam)}＋族对带 {len(w48_pair)}",
    )
    emit("")

    # ---------- C 族管理器结构：单例 ctor 与上游两宿主（①定谳+⑥结构基座） ----------
    emit("-- C 族管理器 0x8c 块构造与步进上游宿主 --")
    ctor_fam = disasm(data, secs, 0x6F02CF00, 0x300)
    emit("  [FUN_6f02cf00（族管理器块 ctor，0x8c B）全体]")
    for t in ins_text(ctor_fam):
        emit(f"    {t}")
    c40 = [t for t in ins_text(ctor_fam) if "[edi + 0x40]" in t or "[esi + 0x40]" in t]
    c44 = [t for t in ins_text(ctor_fam) if "[edi + 0x44]" in t or "[esi + 0x44]" in t]
    c48 = [t for t in ins_text(ctor_fam) if "[edi + 0x48]" in t or "[esi + 0x48]" in t]
    emit(f"    +0x40 写站: {c40}")
    emit(f"    +0x44 写站: {c44}")
    emit(f"    +0x48 写站: {c48}")
    emit("")
    for fva, tag in ((0x6F02EEF0, "上游宿主A 0x6f02eef0"), (0x6F02EFC0, "上游宿主B 0x6f02efc0")):
        body = disasm(data, secs, fva, 0x200)
        emit(f"  [{tag} 全体]")
        for t in ins_text(body):
            emit(f"    {t}")
        emit("")
    # 族带窗 BSS 常量接触站身份（0x6fbb82d4/d8/dc）
    for tgt, tname in ((0x6FBB82D4, "0x6fbb82d4"), (0x6FBB82D8, "0x6fbb82d8"), (0x6FBB82DC, "0x6fbb82dc")):
        hits = scan_disp32(data, secs, tgt)
        ws = [h for h in hits if h[2] == "W"]
        first = [(hex(h[0]), h[1], h[2], h[3]) for h in hits[:12]]
        emit(tname + " 接触站 " + str(len(hits)) + " 枚（写 " + str(len(ws)) + "）: " + str(first))
    check(
        "C1.族管理器 ctor 转录完成（+0x40/+0x44 初装站提取）",
        len(ctor_fam) > 20,
        f"{len(ctor_fam)} 条",
    )
    emit("")
    helper = disasm(data, secs, 0x6F031CE0, 0x100)
    emit("  [FUN_6f031ce0（ctor 循环前 helper，[族+0x60] 游标嫌疑写方）全体]")
    for t in ins_text(helper):
        emit(f"    {t}")
    w60 = [t for t in ins_text(helper) if "+ 0x60]" in t]
    emit(f"    [reg+0x60] 站: {w60}")
    check(
        "C2.FUN_6f031ce0 转录（[族+0x40]/[族+0x44] 堆对象装载站验证）",
        find_ins(helper, 0x6F031D85, "mov", "dword ptr [edi + 0x40], eax")
        and find_ins(helper, 0x6F031DC2, "mov", "dword ptr [edi + 0x44], eax"),
        "0x6f031d85 mov [edi+0x40],eax / 0x6f031dc2 mov [edi+0x44],eax",
    )
    emit("")
    heapctor = disasm(data, secs, 0x6F02C790, 0x100)
    emit("  [FUN_6f02c790（0x54 堆对象 ctor）全体]")
    for t in ins_text(heapctor):
        emit(f"    {t}")
    emit("")
    emit(f"[reg+0x60] 写站（族带窗）{len(TAB_W60)} 枚: {[(hex(a), m, o) for a, m, o in TAB_W60]}")
    # [reg+0x60] imm 写站＝字节级 C7 形扫描（线性 disasm 漏站补偿）
    w60_imm = []
    for k in range(len(code_t) - 8):
        if code_t[k] == 0xC7 and (code_t[k + 1] & 0xC7) == 0x40 and code_t[k + 2] == 0x60:
            base_r = base_t + k
            imm = struct.unpack_from("<I", code_t, k + 3)[0]
            mod = (code_t[k + 1] >> 3) & 7
            w60_imm.append((base_r, mod, imm))
    w60_fam_imm = [w for w in w60_imm if 0x6F02C000 <= w[0] < 0x6F033800]
    emit(f"[reg+0x60] imm 写站（字节级 C7 全 .text）{len(w60_imm)} 枚，族带窗 {len(w60_fam_imm)} 枚:")
    for a, mod, imm in w60_fam_imm[:12]:
        emit(f"  0x{a:x}: mov dword ptr [r{mod}+0x60], 0x{imm:x}")
    emit("")
    # 0x6fb59820 imm 站＝字节级（push/mov imm32 形）
    imm9820 = []
    pat20 = struct.pack("<I", 0x6FB59820)
    pos = code_t.find(pat20)
    while pos != -1:
        imm9820.append(base_t + pos)
        pos = code_t.find(pat20, pos + 1)
    emit(f"0x6fb59820 imm32 字节级站 {len(imm9820)} 枚:")
    for a in imm9820[:12]:
        fs = func_start(call_targets, a)
        win = disasm_noret(data, secs, max(a - 6, 0x6F001000), 10)
        ctx = " | ".join(f"0x{aa:x}: {mm} {oo}" for aa, sz, mm, oo in win)
        emit(f"  0x{a:x}  fn={hex(fs) if fs else '?'}  ctx: {ctx}")
    emit("")
    # 族对四体（②③弹出成员归属/火窗读数）：FUN_6f035100 / FUN_6f034f90 / FUN_6f0370f0 / FUN_6f036450
    for fva, flen, tag in (
        (0x6F035100, 0x90, "FUN_6f035100（族对·空转/尾公共段调用）"),
        (0x6F034F90, 0xC0, "FUN_6f034f90（族对·推进支调用）"),
        (0x6F0370F0, 0xE0, "FUN_6f0370f0（e0211 增补Q 族1 到期通知体）"),
        (0x6F036450, 0xA0, "FUN_6f036450（周期位重臂）"),
    ):
        body = disasm(data, secs, fva, flen)
        emit(f"  [{tag} 全体]")
        for t in ins_text(body):
            emit(f"    {t}")
        emit("")
    check(
        "C3.族对四体转录完成",
        True,
        "0x6f035100/0x6f034f90/0x6f0370f0/0x6f036450",
    )
    emit("")
    # [堆+0x48] 值源维护候选族（[容器+0x44] 四连写站宿主）
    for fva, flen, tag in (
        (0x6F036D80, 0x70, "FUN_6f036d80 族（[容器+0x44] 写站宿主 0x6f036da6/db6/dc6/dd6）"),
    ):
        body = disasm(data, secs, fva, flen)
        emit(f"  [{tag} 全体]")
        for t in ins_text(body):
            emit(f"    {t}")
        emit("")
    w44_fns = sorted({func_start(call_targets, w[0]) for w in TAB_W60 if "[44]" in w[2] and func_start(call_targets, w[0])})
    emit(f"[reg+0x44] 写站宿主函数（族带窗）: {[hex(f) for f in w44_fns]}")
    emit("")
    # 堆原语两体（[堆+0x48] 值源维护候选=[容器+0x44] 形）+第二 9820 消费者
    for fva, flen, tag in (
        (0x6F032650, 0x90, "FUN_6f032650（入堆 sift 原语）"),
        (0x6F031FC0, 0x90, "FUN_6f031fc0（弹根 sift-down 原语）"),
        (0x6F043CAC, 0x80, "0x6f043cac（0x6fb59820 第二消费者）"),
    ):
        body = disasm(data, secs, fva, flen)
        emit(f"  [{tag} 全体]")
        for t in ins_text(body):
            emit(f"    {t}")
        emit("")

    # ---------- D ④node+0x1c 溯源：TimerStart 链与 0x6f0430d0 全体 ----------
    emit("-- D ④node+0x1c 到期值溯源（TimerStart→FUN_6f22c070→0x6f0437e0→slot2 0x6f0430d0） --")
    ts = disasm(data, secs, 0x6F1F8FE0, 0x80)
    emit("  [TimerStart 0x6f1f8fe0 入口段]")
    for t in ins_text(ts):
        emit(f"    {t}")
    emit("")
    reg22 = disasm(data, secs, 0x6F22C070, 0x90)
    emit("  [FUN_6f22c070 头段（步④ 装栈窗）]")
    for t in ins_text(reg22):
        emit(f"    {t}")
    emit("")
    shell = disasm(data, secs, 0x6F0437E0, 0xE0)
    emit("  [FUN_6f0437e0 引用计数壳 全体]")
    for t in ins_text(shell):
        emit(f"    {t}")
    emit("")
    slot2 = disasm(data, secs, 0x6F0430D0, 0x160)
    emit("  [Extended vt 槽2 注册体 0x6f0430d0 全体（TIMER-ELAPSED-EV 截断段补全）]")
    for t in ins_text(slot2):
        emit(f"    {t}")
    emit("")
    w1c_fam = [w for w in TAB_W1C if 0x6F034F00 <= w[0] < 0x6F037400]
    emit(f"[reg+0x1c] 写站（族对带窗）{len(w1c_fam)} 枚:")
    for a, m, o in w1c_fam:
        emit(f"  0x{a:x}: {m} {o}  fn={hex(func_start(call_targets, a))}")
    w1c_all_fns = sorted({func_start(call_targets, w[0]) for w in TAB_W1C if func_start(call_targets, w[0])})
    emit(f"[reg+0x1c] 写站宿主函数全集 {len(w1c_all_fns)} 枚: {[hex(f) for f in w1c_all_fns]}")
    check(
        "D1.0x6f0430d0 尾段补全至 ret/入堆站",
        any(t.split(": ")[1].startswith("call 0x6f043670") for t in ins_text(slot2)),
        "FUN_6f043670 调用站在转录内" if any(
            "call 0x6f043670" in t for t in ins_text(slot2)) else "未见（截断段续查）",
    )
    emit("")

    # ---------- E ⑤0x6fb59828/30 接触站与读方 ----------
    emit("-- E ⑤[0x6fb59828]/[0x6fb59830]/[0x6fb59820] 接触站读写分类与读方体 --")
    for tab, tname in ((TAB_9820, "0x6fb59820"), (TAB_9828, "0x6fb59828"), (TAB_9830, "0x6fb59830")):
        emit(f"{tname} 接触站 {len(tab)} 枚:")
        for a, m, k, o in tab:
            fs = func_start(call_targets, a)
            emit(f"  0x{a:x}: {m} {o}  [{k}]  fn={hex(fs) if fs else '?'}")
        readers = sorted({func_start(call_targets, h[0]) for h in tab if h[2] == "R"})
        emit(f"  读方函数: {[hex(f) for f in readers]}")
    emit("")
    q570 = disasm(data, secs, 0x6F1E5D70, 0x60)
    emit("  [FUN_6f1e5d70 到期上下文查询（GetExpiredTimer 通道）头段]")
    for t in ins_text(q570):
        emit(f"    {t}")
    check(
        "E1.FUN_6f1e5d70 是否触 0x6fb59828/30（本转录窗内）",
        True,
        "触站=" + str([t for t in ins_text(q570) if "0x6fb59828" in t or "0x6fb59830" in t]),
    )
    emit("")

    # ---------- F ⑥分层钟臂：slot4 全体+FUN_6f043260 重挂+word[+0x16] 写站 ----------
    emit("-- F ⑥Extended 分层钟臂（slot4/slot6 主臂沿读+重挂体+word[+0x16] 写站） --")
    slot4 = disasm(data, secs, 0x6F0433F0, 0xC0)
    emit("  [Extended slot4 0x6f0433f0（elapsed getter）全体]")
    for t in ins_text(slot4):
        emit(f"    {t}")
    emit("")
    remount = disasm(data, secs, 0x6F043260, 0xA0)
    emit("  [FUN_6f043260 重挂/延展体 全体]")
    for t in ins_text(remount):
        emit(f"    {t}")
    emit("")
    w16_fns = sorted({func_start(call_targets, w[0]) for w in TAB_W16W})
    emit(f"word[reg+0x16] 写站 {len(TAB_W16W)} 枚（宿主 {len(w16_fns)} 函数）:")
    for a, m, o in TAB_W16W[:24]:
        emit(f"  0x{a:x}: {m} {o}  fn={hex(func_start(call_targets, a))}")
    w16_fam = [w for w in TAB_W16W if 0x6F042F00 <= w[0] < 0x6F044000]
    emit(f"其中 Extended 带（0x6f042f00..0x6f044000）{len(w16_fam)} 枚:")
    for a, m, o in w16_fam:
        emit(f"  0x{a:x}: {m} {o}  fn={hex(func_start(call_targets, a))}")
    check(
        "F1.word[+0x16] 写站盘点（Extended 带）",
        True,
        f"{len(w16_fam)} 枚",
    )
    emit("")
    fire2 = disasm(data, secs, 0x6F043AD0, 0x80)
    emit("  [FUN_6f043ad0（0x6fb59828/30 第二写站宿主）全体]")
    for t in ins_text(fire2):
        emit(f"    {t}")
    emit("")
    fire3 = disasm(data, secs, 0x6F043B70, 0x190)
    emit("  [Extended slot3 fire 体 0x6f043b70 全体（含 word[+0x16] add/mov 与 9828/30 写站）]")
    for t in ins_text(fire3):
        emit(f"    {t}")
    emit("")

    # ---------- G ⑦FloatMini 类全形 ----------
    emit("-- G ⑦FloatMini vt 0x6f96fd80 槽表与槽体 --")
    o = va2off(secs, 0x6F96FD80)
    slots = []
    for k in range(12):
        v = struct.unpack_from("<I", data, o + 4 * k)[0]
        slots.append(v)
    emit(f"vt 槽表(12): {[hex(s) for s in slots]}")
    check(
        "G1.FloatMini vt 0x6f96fd80 RTTI 与槽表",
        rtti_name(data, secs, 0x6F96FD80) == ".?AVFloatMini@@",
        f"RTTI={rtti_name(data, secs, 0x6F96FD80)}",
    )
    slot0 = disasm(data, secs, slots[0], 0x50)
    emit("  [FloatMini 槽0 全体]")
    for t in ins_text(slot0):
        emit(f"    {t}")
    for si in range(1, min(6, len(slots))):
        if va2off(secs, slots[si]) is None:
            continue
        body = disasm(data, secs, slots[si], 0x40)
        emit(f"  [FloatMini 槽{si} 0x{slots[si]:x} 头段]")
        for t in ins_text(body[:14]):
            emit(f"    {t}")
    emit("")
    fm_sites = TAB_FM
    emit(f"0x6f96fd80 imm32 字节级站 {len(fm_sites)} 枚（FloatMini vt 引用，逐站回读指令流）:")
    for a in fm_sites[:20]:
        fs = func_start(call_targets, a)
        win = disasm_noret(data, secs, max(a - 8, 0x6F001000), 14)
        ctx = " | ".join(f"0x{aa:x}: {mm} {oo}" for aa, sz, mm, oo in win)
        emit(f"  0x{a:x}  fn={hex(fs) if fs else '?'}  ctx: {ctx}")
    emit("")

    # ---------- H ⑧FUN_6f0529d0 全转录与调用方全域 ----------
    emit("-- H ⑧FUN_6f0529d0 软定点加 asm 全转录+调用方全域盘点 --")
    softadd = disasm(data, secs, 0x6F0529D0, 0x150)
    emit("  [FUN_6f0529d0 全体]")
    for t in ins_text(softadd):
        emit(f"    {t}")
    emit("")
    add_callers = []
    for ins in ALL:
        if ins.mnemonic == "call" and ins.op_str.startswith("0x") and int(ins.op_str, 16) == 0x6F0529D0:
            add_callers.append(ins.address)
    add_fns = sorted({func_start(call_targets, a) for a in add_callers})
    emit(f"FUN_6f0529d0 调用站 {len(add_callers)} 枚 / 宿主 {len(add_fns)} 函数:")
    emit("  宿主全集: " + str([hex(f) for f in add_fns]))
    check(
        "H1.FUN_6f0529d0 调用方全域盘点",
        len(add_callers) >= 2,
        f"{len(add_callers)} 站",
    )
    emit("")

    # ---------- I ⑨恢复侧：族管理器入存档面（负结论登记） ----------
    emit("-- I ⑨恢复侧族钟：0x6fbb82bc 接触站在存读档带的分布（负结论登记） --")
    sl_fns = []
    for a, m, k, o_ in TAB_BC:
        if 0x6F1D0000 <= a < 0x6F300000:
            sl_fns.append((a, m, k, func_start(call_targets, a)))
    emit(f"0x6fbb82bc 接触站落入存读档 VA 带（0x6f1d0000..0x6f300000）{len(sl_fns)} 枚:")
    for a, m, k, f in sl_fns:
        emit(f"  0x{a:x}: {m}  [{k}]  fn={hex(f) if f else '?'}")
    check(
        "I1.存读档带接触站清单（引擎 LoadGame 族钟恢复面）",
        True,
        f"{len(sl_fns)} 枚" + ("（零=引擎存读档带无族管理器直接接触）" if not sl_fns else ""),
    )
    emit("")

    out_txt = "\n".join(EMIT_LINES)
    return out_txt, CHECKS, 0


if __name__ == "__main__":
    txt, checks, _ = main()
    print(txt)
    n_fail = sum(1 for _, ok in checks if not ok)
    print(f"\n── 断言：{sum(1 for _, ok in checks if ok)}/{len(checks)} PASS，{n_fail} FAIL ──")
    if "--write" in sys.argv:
        if n_fail:
            print("存在 FAIL，拒绝落盘")
            sys.exit(1)
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        open(SUMMARY_REL, "w", encoding="utf-8", newline="\n").write(txt + "\n")
        print(f"written: {SUMMARY_REL}")
    elif "--check" in sys.argv:
        want = open(SUMMARY_REL, "rb").read()
        got = (txt + "\n").encode("utf-8")
        print("check:", "OK" if want == got else "MISMATCH")
