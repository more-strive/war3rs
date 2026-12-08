# -*- coding: utf-8 -*-
"""TIMER-EV3 静态取证探针：TIMER-EV2（R165）沿留九件＋TIMER-W3（R169）新登记沿留零桥定谳。

用法：
  python -I evidence/parsers/probe_e0231_timerev3_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0231_timerev3_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0231_timerev3_static.py --check  # 校验盘面摘要字节一致

面：
  A ①[堆+0x48] 值源维护链：四微壳 0x6f036da0/db0/dc0/dd0（[容器+0x44]←arg）与三连 +0x40 域
    setter 0x6f036de0/df0/e00/e10（[容器+0x40]←*arg）全形；引用四通道（E8/E9/全档 VA dword/全档
    RVA dword）＋导出表；[reg+0x48] 写站全 .text 带界盘点。
  B ①[族+0x60] bit6 置站：写站全集盘点（负结论带界）＋ctor 循环站形。
  C ①0x6fbb82d4 运行期写方：BSS 定性＋CRT thunk FUN_6f001e20（edx=0x12b）＋disp32/imm32 站集。
  D ①宿主A/B 上游：E8 站集 4+4＋三配对站宿主（ecx=0x6fb593bc=0.1f）＋事件链两站＋注册键复核。
  E ①FUN_6f034f90 data[0] 值域（静态半）：ABI 形站断言＋data[0] 三原语零写站＋勘误候选登记
    （EV2「node.due←data[0]」读法以 0x6f0528b0 保 eax 为前提——emu 探针 EM1 翻面）。
  F ①FUN_6f031fc0 余段（0x6f0320b7+）：tie-break 全形（test ah,0x44+jnp=相等判别→序号 sbb/neg；
    不等→comiss+seta due 选子）＋浮点算术零站（位型传递定谳）。
  G ①slot3 fire 体 0x6f043b70 逐句复核：listing 重推导 vs EV2 摘要块逐行 diff（机械锁）。
  H ①0x6f043cac 体级：func_start 回归 0x6f043b70（体内站定谳＝EV2 D 组窗起点勘正）。
  I ①FloatMini slot4/5 句柄域宿主链：slot4..7 微体＋FUN_6f037350（0x6fbe40a8 句柄表全局新钉）＋
    FUN_6f10a830＋0x6f044500 jmp thunk＋vt 嵌入全档＋{+0x64,+0x74} 宿主形状盘点。
  J ②eps 0x6fb59394 值域：raw 字节钉（1e-4f=0x38D1B717）＋接触站族＋FUN_6f043260 amount=max(amount,eps)
    钳站（emu EM5 位级钉）。
  K 0x6f036d80 四微壳 vt 槽归属（EV2 适用范围遗留）：引用通道复检合并于 A（零引用定谳）。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from capstone.x86 import X86_OP_MEM, X86_OP_IMM

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    va2off,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "e0231-timerev3-static.txt")
EV2_SUMMARY = os.path.join("evidence", "summaries", "e0231-timerev2-static.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
IMAGE_BASE = 0x6F000000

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
mdd = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
mdd.detail = True


def disasm(data, secs, start_va, nbytes=300):
    off = va2off(secs, start_va)
    assert off is not None, f"VA 0x{start_va:08x} 不在任何节内"
    code = data[off: off + nbytes]
    out = []
    for i in md.disasm(code, start_va):
        out.append((i.address, i.size, i.mnemonic, i.op_str))
        if i.mnemonic == "ret":
            nxt = code[i.address - start_va + i.size: i.address - start_va + i.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return out


def ins_text(insns):
    return [f"0x{a:x}: {m} {o}" for a, sz, m, o in insns]


def find_ins(insns, addr, mnemonic, op_str):
    for a, sz, m, o in insns:
        if a == addr and m == mnemonic and o == op_str:
            return True
    return False


def text_bytes(data, secs):
    for name, sva, vsize, raw, rsize in secs:
        if name == ".text":
            return sva, data[raw: raw + rsize], rsize
    raise AssertionError(".text 缺失")


def func_start(va):
    """站所属函数起点：向低地址找 CC/C3 边界（probe_e0250e_bodies.py 规则）。"""
    off = va2off(SECS_G, va)
    if off is None:
        return None
    o = off
    while o > 0:
        b = DATA_G[o - 1]
        if b in (0xCC, 0xC3) and DATA_G[o: o + 1] != b"\xcc":
            break
        o -= 1
    return VA_BASE_G + (o - TEXT_RAW_G)


def resolve_host(va):
    """中段站真宿主：从 CC/C3 边界候选起点前向重解，须候选严格低于 va 且无错位地命中 va。"""
    cand = func_start(va)
    if cand is not None and cand == va:
        # CC-walk 命中站自身（modrm=0xcc 伪边界）：向更低找次候选
        off = va2off(SECS_G, va)
        o = off - 1
        while o > 0 and DATA_G[o] in (0xCC, 0xC3):
            o -= 1
        cand = None
        while o > 0:
            b = DATA_G[o]
            if b in (0xCC, 0xC3) and DATA_G[o + 1: o + 2] != b"\xcc":
                cand = VA_BASE_G + (o + 1 - TEXT_RAW_G)
                break
            o -= 1
    while cand is not None and cand < va:
        try:
            body = disasm(DATA_G, SECS_G, cand, (va - cand) + 0x40)
        except AssertionError:
            return None
        addrs = {a for a, sz, m, o in body}
        if va in addrs:
            return cand
        nxt = None
        for a, sz, m, o in body:
            if a > cand and m == "ret":
                nxt = a + sz
                break
        if nxt is None or nxt <= cand:
            return None
        cand = nxt
    return None


def whole_file_dword(data, secs, val):
    """全档（各节 raw 区）dword 命中站＋节归属。"""
    pat = struct.pack("<I", val)
    hits = []
    pos = data.find(pat)
    while pos != -1:
        where = "nonsec"
        for name, sva, vsize, raw, rsize in secs:
            if raw <= pos < raw + rsize:
                where = f"{name}@0x{sva + (pos - raw):x}"
                break
        hits.append((where, pos % 4 == 0))
        pos = data.find(pat, pos + 1)
    return hits


def main():
    global DATA_G, SECS_G, VA_BASE_G, TEXT_RAW_G
    data = open(GAME, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    _, base, secs = load_pe(GAME)
    DATA_G, SECS_G = data, secs
    for name, sva, vsize, raw, rsize in secs:
        if name == ".text":
            VA_BASE_G, TEXT_RAW_G = sva, raw
    check("Game.dll SHA-256 基线", sha == GAME_DLL_SHA256, sha[:16] + "…")
    emit(f"target: {GAME}")
    emit(f"Game.dll sha256 {sha}")
    emit("")
    base_t, code_t, rsize_t = text_bytes(data, secs)

    def e8_callers(target):
        e8s, e9s = [], []
        for i in range(len(code_t) - 5 + 1):
            if code_t[i] == 0xE8:
                rel = struct.unpack_from("<i", code_t, i + 1)[0]
                if base_t + i + 5 + rel == target:
                    e8s.append(base_t + i)
            if code_t[i] == 0xE9:
                rel = struct.unpack_from("<i", code_t, i + 1)[0]
                if base_t + i + 5 + rel == target:
                    e9s.append(base_t + i)
        return e8s, e9s

    # 全 .text 指令流（单遍）＋站点表
    ALL = list(mdd.disasm(code_t, base_t))
    WR = capstone.CS_AC_WRITE
    RD = capstone.CS_AC_READ
    TAB_W48 = []      # [reg+0x48] 写站（全 .text）
    TAB_W60 = []      # [reg+0x60] 写站（全 .text）
    TAB_BARE = defaultdict(list)
    TAB_94 = []       # 0x6fb59394 disp32 接触站
    TAB_D4IMM = []    # 0x6fbb82d4 imm32 字节级站
    for i in ALL:
        if len(i.operands) != 2:
            continue
        d, s = i.operands
        if d.type == X86_OP_MEM and d.mem.base != 0 and d.mem.index == 0:
            if d.mem.disp == 0x48 and (d.access & WR):
                TAB_W48.append((i.address, i.mnemonic, i.op_str))
            if d.mem.disp == 0x60 and (d.access & WR):
                TAB_W60.append((i.address, i.mnemonic, i.op_str))
            if d.mem.disp == 0 and (d.access & WR) and i.mnemonic.startswith("mov") and d.size == 4:
                TAB_BARE[func_start(i.address) or 0].append((i.address, i.op_str))
        for op, _k in ((d, "W"), (s, "R")):
            if op.type == X86_OP_MEM and op.mem.base == 0 and op.mem.index == 0 and op.mem.disp == 0x6FB59394:
                TAB_94.append((i.address, i.mnemonic, i.op_str, "W" if op.access & WR else "R"))
    pat_d4 = struct.pack("<I", 0x6FBB82D4)
    pos = code_t.find(pat_d4)
    while pos != -1:
        TAB_D4IMM.append(base_t + pos)
        pos = code_t.find(pat_d4, pos + 1)

    # ---------- A ①[堆+0x48] 值源维护链 ----------
    emit("-- A ①[堆+0x48] 值源维护链：四微壳（[容器+0x44]←arg）与 +0x40 域 setter 族 --")
    shells44 = (0x6F036DA0, 0x6F036DB0, 0x6F036DC0, 0x6F036DD0)
    shells40 = (0x6F036DE0, 0x6F036DF0, 0x6F036E00, 0x6F036E10)
    for fva in shells44 + shells40:
        body = disasm(data, secs, fva, 0x14)
        emit(f"  [0x{fva:x} 全体]")
        for t in ins_text(body):
            emit(f"    {t}")
    shape44 = ("push ebp", "mov ebp, esp", "mov eax, dword ptr [ebp + 8]",
               "mov dword ptr [ecx + 0x44], eax", "pop ebp", "ret 4")
    shape40 = ("push ebp", "mov ebp, esp", "mov eax, dword ptr [ebp + 8]",
               "mov eax, dword ptr [eax]", "mov dword ptr [ecx + 0x40], eax", "pop ebp", "ret 4")

    def body_shape(fva, want):
        return tuple(t.split(": ", 1)[1] for t in ins_text(disasm(data, secs, fva, 0x14)))[:len(want)] == want

    check(
        "A1.四微壳 0x6f036da0/db0/dc0/dd0 字节同形=[容器+0x44]←arg（thiscall(ecx=容器), ret 4）",
        all(body_shape(f, shape44) for f in shells44),
        "",
    )
    check(
        "A2.三连 +0x40 域 setter 0x6f036de0/df0/e00/e10 字节同形=[容器+0x40]←*arg（指针取值形）",
        all(body_shape(f, shape40) for f in shells40),
        "",
    )
    # 引用四通道
    allzero = True
    for f in shells44 + shells40:
        e8s, e9s = e8_callers(f)
        va_hits = whole_file_dword(data, secs, f)
        rva_hits = whole_file_dword(data, secs, f - IMAGE_BASE)
        emit(f"  0x{f:x}: E8={len(e8s)} E9={len(e9s)} VA_dword={[h[0] for h in va_hits]} "
             f"RVA_dword={[(h[0], 'aligned' if h[1] else 'misaligned') for h in rva_hits]}")
        rva_bad = [h for h in rva_hits if h[1]]
        if e8s or e9s or va_hits or rva_bad:
            allzero = False
    check(
        "A3.八微壳引用四通道全零（E8/E9/全档 VA dword/全档 RVA dword 对齐站；RVA 命中 7 站均 .data 未对齐=伪命中）",
        allzero,
        "导出表 nfuncs 见 A4",
    )
    # 导出表
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    dd_off = e_lfanew + 0x18 + 0x60
    exp_rva, exp_sz = struct.unpack_from("<II", data, dd_off)
    exp_o = va2off(secs, IMAGE_BASE + exp_rva)
    _chars, _ts, _maj, _mnr, _dname, _dord, nfuncs, nnames, _af, _an, _ao = struct.unpack_from(
        "<IIHHIIIIIII", data, exp_o)
    aoff = va2off(secs, IMAGE_BASE + _af)
    exps = [struct.unpack_from("<I", data, aoff + 4 * k)[0] for k in range(nfuncs)]
    inband = [hex(IMAGE_BASE + f) for f in exps if 0x6F036C00 <= IMAGE_BASE + f < 0x6F037200]
    check(
        "A4.导出表排除：Game.dll 导出函数 nfuncs=%d（VA 集=%s）——八微壳均不在导出带（DLL 外宿主面排除）"
        % (nfuncs, [hex(IMAGE_BASE + f) for f in exps]),
        not inband,
        f"nnames={nnames}",
    )
    emit("")
    # [reg+0x48] 写站带界盘点
    emit(f"[reg+0x48] 写站（全 .text 指令级 disp8 形）{len(TAB_W48)} 枚:")
    fam_lo, fam_hi = 0x6F02C000, 0x6F039000
    w48_fam = [w for w in TAB_W48 if fam_lo <= w[0] < fam_hi]
    for a, m, o in TAB_W48:
        emit(f"  0x{a:x}: {m} {o}  fn={hex(func_start(a) or 0)}" + ("  [timer 带内]" if fam_lo <= a < fam_hi else ""))
    ctor = disasm(data, secs, 0x6F02C790, 0xB4)
    emit("  [FUN_6f02c790（堆对象 ctor）头段]")
    for t in ins_text(ctor):
        emit(f"    {t}")
    check(
        "A5.[堆+0x48] 写站带界定谳：timer 带内恰 3 枚＝堆 ctor 初装站 0x6f02c836（[堆+0x48]←*[第1参]）"
        "＋邻对象清零域 2 枚（0x6f02d45f/0x6f02d543∈FUN_6f02d400/6f02d4d0＝−1/0 域非 timer 堆）；"
        "运行期维护 disp8 写站=0 维持。**勘误候选（TIMER-EV2 ①扫描窗）**：族带窗 0x6f02f000..0x6f031500"
        " 起点漏堆 ctor 段（0x6f02c790）＝初装站在窗外；值源初装源=FUN_6f031ce0 双站 push 0x6fbb8268"
        "（0x6f031d69/0x6f031db6）＝[0x6fbb8268]（CRT thunk 0x6f001bf0 mov edx,0x12c 装载＝300.0f）",
        len(w48_fam) == 3
        and any(a == 0x6F02C836 for a, m, o in w48_fam)
        and any(a == 0x6F02D45F for a, m, o in w48_fam)
        and any(a == 0x6F02D543 for a, m, o in w48_fam)
        and find_ins(ctor, 0x6F02C822, "mov", "eax, dword ptr [0x6fbb81d4]")
        and find_ins(ctor, 0x6F02C834, "mov", "eax, dword ptr [eax]")
        and find_ins(ctor, 0x6F02C836, "mov", "dword ptr [edi + 0x48], eax")
        and find_ins(ctor, 0x6F02C7CF, "mov", "dword ptr [edi], 0x6f952360")
        and find_ins(ctor, 0x6F02C7F8, "mov", "dword ptr [esi], 0x6f952358"),
        "堆 vt=0x6f952360／容器 vt=0x6f952358＝新钉；[堆+0x40]←[0x6fbb81d4]=0.0f",
    )
    loader = disasm(data, secs, 0x6F031CE0, 0x110)
    check(
        "A6.值源初装源＝FUN_6f031ce0 双站 push 0x6fbb8268（堆0/堆1 两 ctor 调用同源；0x6fbb8268=BSS，"
        "写方=CRT thunk 0x6f001bf0（mov edx,0x12c; mov ecx,0x6fbb8268; jmp FUN_6f053b90）＝300.0f 位型"
        "0x437A0000＝emu EM7 钉）",
        find_ins(loader, 0x6F031D69, "push", "0x6fbb8268")
        and find_ins(loader, 0x6F031DB6, "push", "0x6fbb8268")
        and find_ins(loader, 0x6F031D70, "call", "0x6f02c790")
        and find_ins(loader, 0x6F031DBD, "call", "0x6f02c790")
        and find_ins(disasm(data, secs, 0x6F001BF0, 0x10), 0x6F001BF0, "mov", "edx, 0x12c")
        and find_ins(disasm(data, secs, 0x6F001BF0, 0x10), 0x6F001BF5, "mov", "ecx, 0x6fbb8268")
        and find_ins(disasm(data, secs, 0x6F001BF0, 0x10), 0x6F001BFA, "jmp", "0x6f053b90"),
        "",
    )
    # [容器+0x44] 邻域示别：0x6f02d0c0/6f02d1a0（vt 槽域）
    for fva, keyt in ((0x6F02D0C0, "mov dword ptr [edi + 0x44], 0x6f9521c8"),
                      (0x6F02D1A0, "mov dword ptr [esi + 0x44], 0")):
        body = disasm(data, secs, fva, 0x70)
        got = [t for t in ins_text(body) if keyt.split(",")[0] in t]
        emit(f"  [0x{fva:x} +0x44 写站示别] {got}（vt 槽/清零域＝非浮点值源链）")
    check(
        "A7.邻域 +0x44 写站示别＝vt 指针域/清零域（0x6f02d0c0 [edi+0x44]=0x6f9521c8、0x6f02d1a0 [esi+0x44]=0）",
        find_ins(disasm(data, secs, 0x6F02D0C0, 0x70), 0x6F02D104, "mov", "dword ptr [edi + 0x44], 0x6f9521c8"),
        "",
    )
    emit("")

    # ---------- B ①[族+0x60] bit6 置站 ----------
    emit("-- B ①[族+0x60] 写站全集与 bit6（0x40 基偏移）置站 --")
    emit(f"[reg+0x60] 写站（全 .text disp8 形）{len(TAB_W60)} 枚:")
    for a, m, o in TAB_W60:
        emit(f"  0x{a:x}: {m} {o}  fn={hex(func_start(a) or 0)}")
    w60_fam = [w for w in TAB_W60 if fam_lo <= w[0] < fam_hi]
    bit6 = []
    for a, m, o in w60_fam:
        if "0x40" in o or " 0x40," in o:
            bit6.append((a, m, o))
    # byte 级 C6/C7 imm 形补偿扫（disp8=0x60）
    w60_imm = []
    for k in range(len(code_t) - 8):
        if code_t[k] in (0xC6, 0xC7) and (code_t[k + 1] & 0xC7) == 0x40 and code_t[k + 2] == 0x60:
            va = base_t + k
            if fam_lo <= va < fam_hi:
                w60_imm.append((va, code_t[k], struct.unpack_from("<I", code_t, k + 3)[0]))
    emit(f"[reg+0x60] imm 写站（字节级 C6/C7 形，timer 带窗）{len(w60_imm)} 枚:")
    for a, opc, imm in w60_imm:
        emit(f"  0x{a:x}: opc=0x{opc:02x} imm=0x{imm:x}")
    check(
        "B1.[族+0x60] 写站全集=5 枚（0x6f02cf85 mov 0／0x6f030b22 and ~1／0x6f030d48 or 1／"
        "0x6f03604b mov eax∈FUN_6f035f30 Agile 域／0x6f036230 mov 0）——bit6（0x40）静态置站=0（负结论带界："
        "FUN_6f035f30 eax=Agile 遍历域运行期值=唯一嫌疑）",
        len(w60_fam) == 5
        and any(a == 0x6F02CF85 for a, m, o in w60_fam)
        and any(a == 0x6F030B22 for a, m, o in w60_fam)
        and any(a == 0x6F030D48 for a, m, o in w60_fam)
        and any(a == 0x6F03604B for a, m, o in w60_fam)
        and any(a == 0x6F036230 for a, m, o in w60_fam)
        and len(bit6) == 0 and len(w60_imm) == 0,
        f"bit6 形站 {len(bit6)} 枚／imm 形站 {len(w60_imm)} 枚",
    )
    ctor = disasm(data, secs, 0x6F02CF00, 0x130)
    loop_txt = [t for t in ins_text(ctor) if "+ 0x60]" in t or "[edi" in t and "0x60" in t]
    emit(f"  [FUN_6f02cf00 ctor +0x60 相关站] {loop_txt}")
    emit(f"  [FUN_6f02cf00 0x6f02cf80..0x6f02cfb0 窗]")
    for t in ins_text(disasm(data, secs, 0x6F02CF80, 0x40)):
        emit(f"    {t}")
    emit("")


    # ---------- C ①0x6fbb82d4 运行期写方 ----------
    emit("-- C ①0x6fbb82d4：BSS 定性＋CRT thunk 写方＋接触站集 --")
    tgt = 0x6FBB82D4
    sect = None
    for name, sva, vsize, raw, rsize in secs:
        if sva <= tgt < sva + vsize:
            inraw = va2off(secs, tgt) is not None and raw <= va2off(secs, tgt) < raw + rsize
            sect = (name, sva, vsize, raw, rsize, "RAW" if inraw else "BSS")
    emit(f"  节归属: name={sect[0]} sva={hex(sect[1])} raw={hex(sect[3])}..+{hex(sect[4])} → {sect[5]}")
    check("C1.0x6fbb82d4＝.data 未初始化（BSS）——静态文件无原值，写方只能来自 .text",
          sect is not None and sect[5] == "BSS", "")
    thunk = disasm(data, secs, 0x6F001E20, 0x10)
    emit("  [CRT thunk 0x6f001e20 全体]")
    for t in ins_text(thunk):
        emit(f"    {t}")
    ok_thunk = (find_ins(thunk, 0x6F001E20, "mov", "edx, 0x12b")
                and find_ins(thunk, 0x6F001E25, "mov", "ecx, 0x6fbb82d4")
                and find_ins(thunk, 0x6F001E2A, "jmp", "0x6f053b90"))
    check(
        "C2.写方=CRT 初始化 thunk FUN_6f001e20（mov edx,0x12b; mov ecx,0x6fbb82d4; jmp FUN_6f053b90"
        "＝[0x6fbb82d4]=f32(299)=299.0f；位型 0x43958000＝emu 探针 EM6 钉）",
        ok_thunk,
        "299.0f＝宿主A 分层档步进块 dt",
    )
    hits_d32 = [(i.address, i.mnemonic, i.op_str, "W" if (op.type == X86_OP_MEM and op.mem.base == 0
                    and op.mem.disp == tgt and (op.access & WR)) else "R")
                for i in ALL
                for op in i.operands
                if len(i.operands) == 2 and op.type == X86_OP_MEM and op.mem.base == 0 and op.mem.index == 0
                and op.mem.disp == tgt]
    emit(f"0x6fbb82d4 disp32 接触站 {len(hits_d32)} 枚: {[(hex(a), m, k) for a, m, o, k in hits_d32]}")
    emit(f"0x6fbb82d4 imm32 字节级站 {len(TAB_D4IMM)} 枚:")
    d4_ctx = []
    for a in TAB_D4IMM:
        win = disasm(data, secs, max(a - 8, base_t), 14)
        ctx = " | ".join(f"0x{x:x}:{m2} {o2}" for x, sz, m2, o2 in win)
        d4_ctx.append((a, func_start(a), ctx))
        emit(f"  0x{a:x}  fn={hex(func_start(a) or 0)}  ctx: {ctx}")
    a_body = disasm(data, secs, 0x6F02EEF0, 0xD0)
    emit("  [FUN_6f02eef0（宿主A 分层档步进）全体]")
    for t in ins_text(a_body):
        emit(f"    {t}")
    check(
        "C3.disp32 接触站恰 2 枚全 R（0x6f02ef11/0x6f02ef70 comiss，均宿主A）＋imm32 全档恰 7 枚"
        "（0x6f001e26=CRT 写方＋宿主A 6 站）＝disp32 零写站维持、写方闭合于 CRT thunk",
        len(hits_d32) == 2 and all(k == "R" for a, m, o, k in hits_d32)
        and len(TAB_D4IMM) == 7 and any(f == 0x6F001E20 for a, f, c in d4_ctx)
        and sum(1 for a, f, c in d4_ctx if f == 0x6F02EEF0) == 6,
        "",
    )
    check(
        "C4.宿主A=299.0f 分块步进循环（comiss t,299 → 微壳 0x6f0325c0(ecx=[族+0x44], &dt=&0x6fbb82d4) → "
        "RNG 0x68/0x110 两件套 → soft_sub 读回 t−=299 → ja 回环；t≤299 → 尾步进(&t)）",
        find_ins(a_body, 0x6F02EF11, "comiss", "xmm0, dword ptr [0x6fbb82d4]")
        and find_ins(a_body, 0x6F02EF20, "mov", "ecx, dword ptr [esi + 0x44]")
        and find_ins(a_body, 0x6F02EF23, "push", "0x6fbb82d4")
        and find_ins(a_body, 0x6F02EF28, "call", "0x6f0325c0")
        and find_ins(a_body, 0x6F02EF66, "mov", "eax, dword ptr [eax]"),
        "",
    )
    emit("")

    # ---------- D ①宿主A/B 上游 ----------
    emit("-- D ①宿主A/B 上游（世界帧驱动侧供给链收口） --")
    hosts = {0x6F02EFC0: "宿主B FUN_6f02efc0（常规档）", 0x6F02EEF0: "宿主A FUN_6f02eef0（分层档）"}
    exp_e8 = {
        0x6F02EFC0: [0x6F1C207D, 0x6F2813F8, 0x6F2C3270, 0x6F34D433],
        0x6F02EEF0: [0x6F1C2087, 0x6F281402, 0x6F2C327A, 0x6F34D413],
    }
    for tgt_f, tag in hosts.items():
        e8s, e9s = e8_callers(tgt_f)
        emit(f"{tag} E8 直调站 {[hex(a) for a in e8s]}  E9 {[hex(a) for a in e9s]}")
        check(f"D1.{tag} E8 站集=4 枚（{[hex(x) for x in exp_e8[tgt_f]]}）零 E9",
              sorted(e8s) == sorted(exp_e8[tgt_f]) and not e9s, "")
    pairs = ((0x6F1C207D, 0x6F1C1F20, "FUN_6f1c1f20（会话生命周期编排）"),
             (0x6F2813F8, 0x6F2813CE, "FUN_6f2813ce（装载核域）"),
             (0x6F2C3270, 0x6F2C3160, "FUN_6f2c3160（装载核入口）"))
    for st, want_fn, tag in pairs:
        got = func_start(st)
        emit(f"  配对站 0x{st:x} 宿主=0x{got:x}（预期 {tag}）")
    check(
        "D2.三站显式配对步进宿主=FUN_6f1c1f20/FUN_6f2813ce/FUN_6f2c3160（B 宿主站与 A 宿主站同体相邻 10B）",
        all(func_start(st) == want_fn for st, want_fn, _t in pairs),
        "",
    )
    for st in (0x6F1C2078, 0x6F2813F3, 0x6F2C326B):
        win = disasm(data, secs, st, 0x1A)
        emit(f"  [0x{st:x} 上下文] " + " | ".join(ins_text(win)))
    pair_base = {0x6F1C2078: (0x6F1C207D, 0x6F1C2082, 0x6F1C2087),
                 0x6F2813F3: (0x6F2813F8, 0x6F2813FD, 0x6F281402),
                 0x6F2C326B: (0x6F2C3270, 0x6F2C3275, 0x6F2C327A)}

    def pair_shape(st):
        b_mov, b_call, a_mov, a_call = st, st + 5, st + 10, st + 15
        w = disasm(data, secs, st, 0x14)
        return (find_ins(w, b_mov, "mov", "ecx, 0x6fb593bc")
                and find_ins(w, b_call, "call", "0x6f02efc0")
                and find_ins(w, a_mov, "mov", "ecx, 0x6fb593bc")
                and find_ins(w, a_call, "call", "0x6f02eef0"))

    check(
        "D3.三站配对实参=ecx=0x6fb593bc（0.1f 常量，E-0327 §① 在档）＝显式恒 dt 双族步进"
        "（mov ecx,0x6fb593bc→call 宿主B→mov ecx,0x6fb593bc→call 宿主A 四站交替）",
        all(pair_shape(st) for st in pair_base),
        "",
    )
    reg = disasm(data, secs, 0x6F3551A0, 0x50)
    emit("  [FUN_6f3551a0（三事件注册/注销站）头段]")
    for t in ins_text(reg):
        emit(f"    {t}")
    reg_ok = (find_ins(reg, 0x6F3551A2, "mov", "edx, 0x6f34d430")
              and find_ins(reg, 0x6F3551A9, "mov", "ecx, 0x40090092")
              and find_ins(reg, 0x6F3551BB, "mov", "edx, 0x6f34d440")
              and find_ins(reg, 0x6F3551C0, "mov", "ecx, 0x40090093")
              and find_ins(reg, 0x6F3551CE, "mov", "edx, 0x6f34d3d0")
              and find_ins(reg, 0x6F3551D3, "mov", "ecx, 0x40090094"))
    check(
        "D4.注册键复核（事实G 钉值）：0x40090092→0x6f34d430（GameTick 桩→宿主B）；"
        "0x40090093→0x6f34d440；0x40090094→0x6f34d3d0（AsyncIdle handler→宿主A）",
        reg_ok,
        "",
    )
    stub = disasm(data, secs, 0x6F34D430, 0x10)
    async_body = disasm(data, secs, 0x6F34D3D0, 0x54)
    emit("  [FUN_6f34d430（GameTick 9B 桩）全体] " + " | ".join(ins_text(stub)))
    emit("  [FUN_6f34d3d0（AsyncIdle handler）头段]")
    for t in ins_text(async_body):
        emit(f"    {t}")
    check(
        "D5.事件链两站形：桩=add ecx,0x14; call 宿主B; mov eax,1; ret（ecx=evt+0x14 载荷指针）；"
        "AsyncIdle=CGameUI getter 门→FUN_6f3617d0→[esi+0x258]==0 门→宿主A(ecx=&载荷副本 0x6f34d40b/413)",
        find_ins(stub, 0x6F34D430, "add", "ecx, 0x14")
        and find_ins(stub, 0x6F34D433, "call", "0x6f02efc0")
        and find_ins(async_body, 0x6F34D3FD, "cmp", "dword ptr [esi + 0x258], 0")
        and find_ins(async_body, 0x6F34D413, "call", "0x6f02eef0"),
        "",
    )
    emit("")

    # ---------- E ①FUN_6f034f90 data[0] 值域（静态半） ----------
    emit("-- E ①FUN_6f034f90（重基体）data[0] 值域：ABI 形站＋data[0] 三原语零写站＋勘误候选 --")
    f90 = disasm(data, secs, 0x6F034F90, 0x44)
    emit("  [FUN_6f034f90 全体]")
    for t in ins_text(f90):
        emit(f"    {t}")
    abi_ok = (find_ins(f90, 0x6F034FA2, "lea", "ecx, [esi + 0x48]")
              and find_ins(f90, 0x6F034FAA, "lea", "ecx, [ebp - 4]")
              and find_ins(f90, 0x6F034FB0, "lea", "edx, [edi + 4]")
              and find_ins(f90, 0x6F034FB3, "call", "0x6f0528b0")
              and find_ins(f90, 0x6F034FBC, "mov", "eax, dword ptr [eax]")
              and find_ins(f90, 0x6F034FBE, "mov", "dword ptr [edi + 4], eax")
              and find_ins(f90, 0x6F034FC7, "inc", "dword ptr [esi + 0x44]"))
    check(
        "E1.ABI 形站锁：soft_sub 0x6f0528b0(ecx=&[ebp-4]=dst, edx=&node.due=x, 栈=&[esi+0x48]=值源)→"
        "mov eax,[eax]=读回差值（0x6f034fbc）→node.due←差值（0x6f034fbe）＋[堆+0x44]++（0x6f034fc7）。"
        "**勘误候选（TIMER-EV2 ②③读法）**：『node.due←data[0]』以被调方保 eax 为前提——emu EM1 钉定谳",
        abi_ok,
        "真读法=node.due←soft_sub(node.due, 值源)＝钟重置伴生 due 平移",
    )
    # data[0] 三原语零写站（pop/resize/push 的 [reg] 裸写盘点）
    bare_pop = TAB_BARE.get(0x6F031FC0, [])
    bare_rsz = TAB_BARE.get(0x6F032C60, [])
    bare_push = TAB_BARE.get(0x6F032650, [])
    emit(f"  data[0] 裸写站（mov dword ptr [reg],x 形，无偏移无变址）: pop={len(bare_pop)} resize={len(bare_rsz)} push={len(bare_push)}")
    for a, o in bare_pop + bare_rsz + bare_push:
        emit(f"    0x{a:x}: mov {o}")
    check(
        "E2.data[0]（数组槽 0）三原语零写站＝堆原语零写零读（EV2「data[0] 值域」沿留对象随 E1 勘误消解；"
        "data[0]=分配遗留槽，emu EM2 位级复核）",
        len(bare_pop) == 0 and len(bare_rsz) == 0 and len(bare_push) == 0,
        "FUN_6f031fc0/FUN_6f032c60/FUN_6f032650",
    )
    push = disasm(data, secs, 0x6F032650, 0x9F)
    emit("  [FUN_6f032650（入堆 sift-up 原语）全体]")
    for t in ins_text(push):
        emit(f"    {t}")
    push_tie = (find_ins(push, 0x6F032690, "ucomiss", "xmm0, xmm1")
                and find_ins(push, 0x6F032694, "test", "ah, 0x44")
                and find_ins(push, 0x6F032697, "jnp", "0x6f0326a3")
                and find_ins(push, 0x6F0326A3, "mov", "eax, dword ptr [ebx + 0x14]")
                and find_ins(push, 0x6F0326AF, "sbb", "eax, eax"))
    check(
        "E3.入堆 sift-up 同款 tie-break 惯式（ucomiss due→test ah,0x44+jnp＝相等→序号 sbb/neg；"
        "不等→comiss+seta due 选路）＝min-heap by due, tie by 序号（u32）",
        push_tie,
        "与 FUN_6f031fc0 余段同构",
    )
    emit("")

    # ---------- F ①FUN_6f031fc0 余段 ----------
    emit("-- F ①FUN_6f031fc0（弹根 sift-down）余段（0x6f0320b7+）＝tie-break 全形定谳 --")
    pop = disasm(data, secs, 0x6F031FC0, 0x10A)
    for t in ins_text(pop):
        emit(f"    {t}")
    check(
        "F1.余段 tie-break 全形：0x6f03203e ucomiss(右子,左子)→0x6f032042 test ah,0x44→0x6f032045 jnp(相等)"
        "→0x6f032051 序号 sbb/neg（右.序号<左.序号→选右）；不等→0x6f032049 comiss+0x6f03204c seta(左>右→选右)。"
        "**勘误候选（MSVC 浮点等值惯式）**：test ah,0x44+jnp=相等判别非有序判别",
        find_ins(pop, 0x6F03203E, "ucomiss", "xmm0, xmm1")
        and find_ins(pop, 0x6F032042, "test", "ah, 0x44")
        and find_ins(pop, 0x6F032045, "jnp", "0x6f032051")
        and find_ins(pop, 0x6F032049, "comiss", "xmm1, xmm0")
        and find_ins(pop, 0x6F03204C, "seta", "al")
        and find_ins(pop, 0x6F032054, "cmp", "eax, dword ptr [ecx + 0x14]")
        and find_ins(pop, 0x6F032059, "neg", "eax"),
        "第二级同构（0x6f03207f..0x6f03209f）",
    )
    check(
        "F2.浮点算术零站（体内无 soft 原语调用/无 movss 写站）＝sift 链纯指针搬移，due 位型精确传递"
        "（EV2 E3「±1ulp 弹链位型」=f32(9.9) 表示位型，非漂移——emu EM3 钉）",
        not any(m == "call" and o.startswith("0x") and int(o, 16) in
                (0x6F0528B0, 0x6F0527E0, 0x6F0529D0, 0x6F052AF0, 0x6F053DF0) for a, sz, m, o in pop)
        and not any(m == "movss" and o.startswith("dword ptr [e") for a, sz, m, o in pop),
        "",
    )
    check(
        "F3.尾段＝0x6f0320b7 data[esi]←moving（[ebp-4]）、0x6f0320c0 返 eax=[ebp-8]＝被弹旧根（data[1] 原值）；"
        "体末 0x6f0320c8 ret＋0x6f0320c9 int3 边界",
        find_ins(pop, 0x6F0320B7, "mov", "eax, dword ptr [ebx + 0xc]")
        and find_ins(pop, 0x6F0320BA, "mov", "ecx, dword ptr [ebp - 4]")
        and find_ins(pop, 0x6F0320BD, "mov", "dword ptr [eax + esi*4], ecx")
        and find_ins(pop, 0x6F0320C0, "mov", "eax, dword ptr [ebp - 8]")
        and find_ins(pop, 0x6F0320C8, "ret", ""),
        "",
    )
    e8_pop, e9_pop = e8_callers(0x6F031FC0)
    check(
        "F4.FUN_6f031fc0 E8 调用方=3 站（0x6f035128∈收割体/0x6f03535f/0x6f0353e3＝族2/3 弹出包装）零 E9",
        sorted(e8_pop) == sorted([0x6F035128, 0x6F03535F, 0x6F0353E3]) and not e9_pop,
        "",
    )
    emit("")

    # ---------- G ①slot3 fire 体 0x6f043b70 逐句复核（转录在档机械锁） ----------
    emit("-- G ①slot3 fire 体 0x6f043b70 逐句复核：重推导 vs EV2 摘要块逐行 diff --")
    fire = disasm(data, secs, 0x6F043B70, 0x192)
    fresh = ["    " + t for t in ins_text(fire)]
    ev2_txt = open(EV2_SUMMARY, "r", encoding="utf-8").read().splitlines()
    head = None
    for k, ln in enumerate(ev2_txt):
        if ln.startswith("  [Extended slot3 fire 体 0x6f043b70 全体"):
            head = k
            break
    assert head is not None, "EV2 摘要缺 fire 体块头"
    regd = []
    for ln in ev2_txt[head + 1:]:
        if ln.startswith("    0x"):
            regd.append(ln)
        else:
            break
    emit(f"  EV2 在档 {len(regd)} 行／本班重推导 {len(fresh)} 行")
    diff = [(i, a, b) for i, (a, b) in enumerate(zip(regd, fresh)) if a != b]
    for i, a, b in diff[:12]:
        emit(f"    DIFF@{i}: 在档={a!r} 重推={b!r}")
    tail_extra = fresh[len(regd):]
    emit(f"  截尾余行: {tail_extra}")
    check(
        "G1.逐句复核机械锁：0x6f043b70 全体重推导与 EV2 摘要在档转录逐行零漂移（在档 133 行为 0x190 窗"
        "截尾伪影——截去末站 0x6f043cff ret 4；前缀全等）",
        len(regd) == 133 and not diff and tail_extra == ["    0x6f043cff: ret 4"],
        f"{len(regd)} 行前缀全等",
    )
    key_ok = (find_ins(fire, 0x6F043BCB, "add", "word ptr [edi + 0x16], si")
              and find_ins(fire, 0x6F043C5B, "mov", "word ptr [edi + 0x16], cx")
              and find_ins(fire, 0x6F043C04, "call", "0x6f043260")
              and find_ins(fire, 0x6F043CA0, "call", "0x6f0529d0")
              and find_ins(fire, 0x6F043CB6, "call", "0x6f043670")
              and find_ins(fire, 0x6F043CD0, "push", "0x6fb59820")
              and find_ins(fire, 0x6F043C1D, "ret", "4")
              and find_ins(fire, 0x6F043CFF, "ret", "4"))
    check(
        "G2.键站复核：word[+0x16] add si(0x6f043bcb)/mov cx(0x6f043c5b) 双延展站＋重插 0x6f043260(0x6f043c04)"
        "＋soft_add 0x6f0529d0(0x6f043ca0)＋节点装配 0x6f043670(0x6f043cb6)＋0x6f043cd0 push 0x6fb59820"
        "＋双 ret（tier-flip 0x6f043c1d／体末 0x6f043cff）",
        key_ok,
        "",
    )
    emit("")

    # ---------- H ①0x6f043cac 体级 ----------
    emit("-- H ①0x6f043cac 体级定谳 --")
    host_walk = func_start(0x6F043CAC)
    cab_byte = data[va2off(SECS_G, 0x6F043CAB)]
    fresh_addrs = {int(t.split(":")[0], 16) for t in (ln.strip() for ln in fresh) if t.startswith("0x")}
    in_body = 0x6F043CAC in fresh_addrs
    e8_into, e9_into = e8_callers(0x6F043CAC)
    emit(f"  func_start(0x6f043cac)={hex(host_walk or 0)}（CC-walk 伪命中解释：前字节 0x6f043cab="
         f"0x{cab_byte:02x}＝mov ecx,esp(8b cc) 的 modrm 字节恰为 0xcc）；G1 体址集含站={in_body}；"
         f"E8 直入={[hex(a) for a in e8_into]} E9 直入={[hex(a) for a in e9_into]}")
    cac = disasm(data, secs, 0x6F043CAA, 6)
    emit("  [0x6f043caa..0x6f043cae] " + " | ".join(ins_text(cac)))
    check(
        "H1.0x6f043cac＝slot3 fire 体（0x6f043b70，G1 机械锁体）体内站：G1 重推导体址集含 0x6f043cac"
        "（前站 0x6f043caa mov ecx,esp＋自身 mov [ecx],eax＝FUN_6f043670 栈槽建造站）；零 E8/E9 直入；"
        "EV2 D 组『0x6f043cac 全体』窗起点＝体内勘正；方法注记＝func_start CC-walk 对 modrm=0xcc 伪命中"
        "（0x6f043cab=8b cc）",
        in_body and not e8_into and not e9_into
        and find_ins(cac, 0x6F043CAA, "mov", "ecx, esp")
        and find_ins(cac, 0x6F043CAC, "mov", "dword ptr [ecx], eax")
        and cab_byte == 0xCC,
        "",
    )
    emit("")

    # ---------- I ①FloatMini slot4/5 句柄域宿主链 ----------
    emit("-- I ①FloatMini 句柄域宿主链 --")
    vt = 0x6F96FD80
    o = va2off(secs, vt)
    slots = [struct.unpack_from("<I", data, o + 4 * k)[0] for k in range(12)]
    emit(f"  vt 0x6f96fd80 槽表(12): {[hex(s) for s in slots]}")
    check("I1.vt 槽表复核（slot4=0x6f043e10 句柄清理／slot5=0x6f043d80 事件表查询／slot6=0x6f043e40／slot7=0x6f043e60）",
          slots[4] == 0x6F043E10 and slots[5] == 0x6F043D80 and slots[6] == 0x6F043E40 and slots[7] == 0x6F043E60, "")
    s4 = disasm(data, secs, 0x6F043E10, 0x2A)
    s5 = disasm(data, secs, 0x6F043D80, 0x2C)
    s6 = disasm(data, secs, 0x6F043E40, 0x16)
    s7 = disasm(data, secs, 0x6F043E60, 0x12)
    for tag, body in (("slot4", s4), ("slot5", s5), ("slot6", s6), ("slot7", s7)):
        emit(f"  [{tag} 全体]")
        for t in ins_text(body):
            emit(f"    {t}")
    check(
        "I2.slot4 形=[+0xc]/[+8]→FUN_6f037350 解析→非空则 FUN_6f10a830→双 0xffffffff 复位（E8 唯一站 "
        "0x6f043e24∈slot4 本体）；slot5 形=[ebp+8]宿主/[ebp+0xc]idx：idx≥[宿主+0x74]（jae u32）退、"
        "[宿主+0x64] 表→[edx]非空→[this+8]=[edx+0x14]/[this+0xc]=[edx+0x18]/[this+4]++；零 E8 直调＝vt 间接面",
        find_ins(s4, 0x6F043E24, "call", "0x6f10a830")
        and find_ins(s4, 0x6F043E29, "mov", "dword ptr [esi + 0xc], 0xffffffff")
        and find_ins(s4, 0x6F043E30, "mov", "dword ptr [esi + 8], 0xffffffff")
        and find_ins(s5, 0x6F043D89, "cmp", "edx, dword ptr [eax + 0x74]")
        and find_ins(s5, 0x6F043D8E, "mov", "eax, dword ptr [eax + 0x64]")
        and find_ins(s5, 0x6F043D9B, "mov", "dword ptr [ecx + 8], eax")
        and find_ins(s5, 0x6F043DA1, "inc", "dword ptr [ecx + 4]")
        and not e8_callers(0x6F043E10)[0] and not e8_callers(0x6F043D80)[0],
        f"slot4 E9={[hex(a) for a in e8_callers(0x6F043E10)[1]]}",
    )
    # slot4 唯一间接宿主＝0x6f044500 jmp thunk
    th = disasm(data, secs, 0x6F044500, 6)
    e8_thunk, e9_thunk = e8_callers(0x6F044500)
    emit(f"  [0x6f044500] {' | '.join(ins_text(th))}  fn={hex(func_start(0x6F044500) or 0)}"
         f"  E8 callers={[hex(a) for a in e8_thunk]}")
    thunk_callers = []
    for a in e8_thunk:
        thunk_callers.append((hex(a), hex(func_start(a) or 0)))
    check(
        "I3.slot4 间接宿主=0x6f044500 jmp thunk（jmp 0x6f043e10；宿主链上沿站集在档）",
        find_ins(th, 0x6F044500, "jmp", "0x6f043e10"),
        f"thunk E8 callers={thunk_callers}",
    )
    # FUN_6f037350：0x6fbe40a8 句柄表全局
    reslv = disasm(data, secs, 0x6F037350, 0x46)
    emit("  [FUN_6f037350（'lga+' 句柄解析）头段]")
    for t in ins_text(reslv):
        emit(f"    {t}")
    check(
        "I4.FUN_6f037350＝双域句柄表解析（全局 0x6fbe40a8 新钉：ecx bit31 选域→低位域 [esi+0x1c] 计数/"
        "[esi+0xc] 表 stride 8／高位域 [esi+0x3c] 计数/[esi+0x2c] 表；−2=有效哨）",
        find_ins(reslv, 0x6F037352, "mov", "esi, dword ptr [0x6fbe40a8]")
        and find_ins(reslv, 0x6F037364, "cmp", "ecx, dword ptr [esi + 0x1c]")
        and find_ins(reslv, 0x6F03736C, "cmp", "dword ptr [eax + ecx*8], -2"),
        "",
    )
    a830 = disasm(data, secs, 0x6F10A830, 0x5A)
    emit("  [FUN_6f10a830（句柄释放/重排原语）头段]")
    for t in ins_text(a830):
        emit(f"    {t}")
    e8_a830, _ = e8_callers(0x6F10A830)
    check(
        "I5.FUN_6f10a830 唯一 E8 调用方=slot4 本体站 0x6f043e24（句柄清理专站）；体形=对象门"
        "[edi+0x20]→[0x6fbc5fb0] 域列表选择 FUN_6f108da0→eps 钳（0x6f10a85b/70 comiss/cmov [0x6fb59394]）"
        "→[esi+0x50] 序号→soft_add due——句柄域宿主链下沿",
        e8_a830 == [0x6F043E24]
        and find_ins(a830, 0x6F10A840, "mov", "ecx, dword ptr [0x6fbc5fb0]"),
        "",
    )
    # vt 嵌入全档
    emb4 = whole_file_dword(data, secs, 0x6F043E10)
    emb5 = whole_file_dword(data, secs, 0x6F043D80)
    emit(f"  slot4 0x6f043e10 全档嵌入 {len(emb4)} 站: {[h[0] for h in emb4]}")
    emit(f"  slot5 0x6f043d80 全档嵌入 {len(emb5)} 站: {[h[0] for h in emb5]}")
    check(
        "I6.vt 嵌入全档＝共享方法族（slot4 15 站/slot5 19 站 .rdata，含 CAgentTimer vt 0x6f95254c 族与 "
        "FloatMini 本表 0x6f96fd80/0x6f96fd68 邻表；0x6f9525xx..0x6f9957xx 带）——slot4/5＝句柄域共享 vt 方法",
        len(emb4) == 15 and len(emb5) == 19
        and all(h[0].startswith(".rdata") for h in emb4 + emb5),
        "",
    )
    # {+0x64,+0x74} 宿主形状盘点
    from collections import defaultdict as _dd
    pairs74 = _dd(lambda: [0, 0])
    for i in ALL:
        for op in i.operands:
            if op.type == X86_OP_MEM and op.mem.base != 0 and op.mem.index == 0:
                fs = func_start(i.address) or 0
                if op.mem.disp == 0x64 and (op.access & RD):
                    pairs74[fs][0] += 1
                if op.mem.disp == 0x74 and (op.access & RD):
                    pairs74[fs][1] += 1
    both = sorted(f for f, (c64, c74) in pairs74.items() if c64 and c74)
    emit(f"  {{+0x64,+0x74}} 双读函数 {len(both)} 枚: {[hex(f) for f in both]}")
    check(
        "I7.{+0x64 表基,+0x74 计数} 双读函数盘点在档（宿主对象形状候选集＝slot5 事件表宿主归属沿留带界）",
        len(both) >= 1,
        "; ".join(hex(f) for f in both[:8]),
    )
    emit("")

    # ---------- J ②eps 0x6fb59394 值域 ----------
    emit("-- J ②eps 0x6fb59394 值域定谳 --")
    o94 = va2off(secs, 0x6FB59394)
    raw94 = data[o94: o94 + 4]
    emit(f"  raw bytes @0x6fb59394: {raw94.hex()}（LE dword=0x{struct.unpack_from('<I', raw94)[0]:08x}）")
    check(
        "J1.0x6fb59394 raw＝17 b7 d1 38（LE 0x38D1B717＝1e-4f）——查库命中（E-0310 §⑤『0x6fb59394=1e-4f"
        "（计时器下限）』＋E-0309 增补五『最小延迟下界 0x38d1b717』＋e0250g 常量窗），本窗字节级钉＝"
        "TIMER-W3『eps 钳值域沿留（产品承载 0.0）』定谳＝引擎真值 1e-4f 非 0.0",
        raw94 == bytes.fromhex("17b7d138"),
        "",
    )
    fns94_raw = sorted({func_start(a) or 0 for a, m, o, k in TAB_94})
    reads94 = [(a, m, k) for a, m, _o, k in TAB_94]
    emit(f"  接触站 {len(TAB_94)} 枚（全 R? {all(k == 'R' for a, m, o, k in TAB_94)}）宿主 {len(fns94_raw)} 函数"
         f" {[hex(f) for f in fns94_raw]}:")
    for a, m, k in reads94:
        emit(f"    0x{a:x}: {m} [{k}]  fn={hex(func_start(a) or 0)}")
    check(
        "J2.eps 接触站族＝10 站全 R／4 函数（func_start(0x6f0431a1)=伪宿主并入 FUN_6f0430d0——StartCore "
        "双钳臂四站 0x6f04315f/0x6f043176/0x6f0431b0/0x6f0431c5；全集＝{0x6f042fc0 订阅 clock-sel 变体, "
        "0x6f0430d0 Extended StartCore, 0x6f043260 重插, 0x6f043b70 fire}）＝min(delay,eps)-钳共享常量域",
        len(TAB_94) == 10 and all(k == "R" for a, m, o, k in TAB_94) and len(fns94_raw) == 5
        and 0x6F0430D0 in fns94_raw and 0x6F043260 in fns94_raw
        and 0x6F042FC0 in fns94_raw and 0x6F043B70 in fns94_raw,
        "伪宿主 0x6f0431a1（中段站 CC/C3 误归）勘正见 J4",
    )
    r260 = disasm(data, secs, 0x6F043260, 0x58)
    emit("  [FUN_6f043260（堆内重插原语）全体]")
    for t in ins_text(r260):
        emit(f"    {t}")
    check(
        "J3.FUN_6f043260＝amount=max(amount,eps) 钳站（0x6f043267 movss [0x6fb59394]→0x6f04327a comiss→"
        "0x6f043281 cmova）＋新 due=soft_add([容器+0x40] 堆钟, amount)（0x6f04327e lea edx,[esi+0x40]→"
        "0x6f043295 call）＋[esi+0x50] 序号++＋FUN_6f043670 重装（ret 0xc）＝mod==0→延展量=1e-4f（emu EM5 钉）",
        find_ins(r260, 0x6F043267, "movss", "xmm0, dword ptr [0x6fb59394]")
        and find_ins(r260, 0x6F043281, "cmova", "eax, dword ptr [0x6fb59394]")
        and find_ins(r260, 0x6F04327E, "lea", "edx, [esi + 0x40]")
        and find_ins(r260, 0x6F043295, "call", "0x6f0529d0")
        and find_ins(r260, 0x6F0432B4, "ret", "0xc"),
        "",
    )
    host_a1 = resolve_host(0x6F0431A1)
    sc_body = disasm(data, secs, 0x6F0430D0, 0x190)
    sc_addrs = {a for a, sz, m, o in sc_body}
    sc_rets = [a for a, sz, m, o in sc_body if m == "ret"]
    sc_end = sc_rets[0] + 1 if sc_rets else 0
    st_true = [t for t in ("0x6f04315f: movss xmm0, dword ptr [0x6fb59394]",
                           "0x6f043176: cmova eax, dword ptr [0x6fb59394]",
                           "0x6f0431b0: movss xmm0, dword ptr [0x6fb59394]",
                           "0x6f0431c5: cmova eax, dword ptr [0x6fb59394]") if int(t.split(":")[0], 16) in sc_addrs]
    emit(f"  resolve_host(0x6f0431a1)={hex(host_a1 or 0)}；FUN_6f0430d0 体界 ret@{hex(sc_end or 0)}；"
         f"体址含 0x6f0431a1={0x6F0431A1 in sc_addrs}；StartCore 真钳臂站={st_true}")
    check(
        "J4.0x6f0431a1＝非指令起点（FUN_6f0430d0=Extended StartCore 体 0x6f0430d0..0x6f0432xx 内中段"
        "伪站：体址集不含 0x6f0431a1，真钳臂站=0x6f04315f/0x6f043176/0x6f0431b0/0x6f0431c5 四站）＝"
        "EV2 静态面 func_start 误归『0x6f0431a1 函数』勘正＝eps 钳域实为 4 函数 10 站",
        host_a1 is None and 0x6F0431A1 not in sc_addrs and len(st_true) == 4
        and sc_rets and sc_rets[0] > 0x6F0431C5,
        f"resolve_host→{hex(host_a1 or 0)}",
    )
    emit("")

    out_txt = "\n".join(EMIT_LINES)
    return out_txt, CHECKS


if __name__ == "__main__":
    txt, checks = main()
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

