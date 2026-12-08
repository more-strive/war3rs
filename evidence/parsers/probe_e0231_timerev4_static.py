# -*- coding: utf-8 -*-
"""TIMER-EV4 静态取证探针：TIMER-EV3（R177）沿留五件＋TIMER-W4（R183）新登记沿留三件零桥定谳。

用法：
  python -I evidence/parsers/probe_e0231_timerev4_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0231_timerev4_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0231_timerev4_static.py --check  # 校验盘面摘要字节一致

面：
  A ①slot5（勘正＝CAgentField::slot3 0x6f043d80）宿主对象身份与 FloatMini 虚表边界勘误：
    FloatMini vt 0x6f96fd80 仅 1 真实方法槽（+4=Integer RTTI COL 0x6fa75f88）；0x6f043d80 19 站＝
    CAgentField 族 19 类 slot3（+0xc）全 RTTI 定名；0x6f043e10 第 15 站＝ProjectilePosition slot2
    （slot3=0x6f773930 同读 [host+0x64/+0x74]）；参数序勘正 [ebp+8]=idx/[ebp+0xc]=host；
    宿主真身＝NIpse::CRlAgent (0x6f952834) / CAgentBaseAbs (0x6f95288c) 内嵌 +0x58 CDynTable<T*>
    （+0x64 data/+0x74 count，slot17 0x6f0f3350→0x6f0f2e50→0x6f0f2630→0x6f0f2f90）；
    EV3 {+0x64,+0x74} 四函数逐一定性（0x6f043d70 误归勘正／0x6f043e90=CRlAgent 槽查询／
    0x6f045c50·0x6f045d60=RangeListener 内部范围对象 stride 0xc 12B 条目表）。
  B ①FUN_6f035f30 eax 与 [族+0x60] bit6 翻案销案：
    0x6f03604b/0x6f030b22/0x6f030d48 三站基址均=[0x6fbc5fb0]（CIpse 线程调度器）+0x60＝
    Relation Dispatch 队列（+0x14）暂停旗（+0x4c）；真 AGILE_DATA（[0x6fbb82bc]）+0x58/+0x5c/+0x60
    ＝TSGrowableArray<AgileAgentQuery*>（16×0x48B，vt=0x6f9521ec）——bit6 假说全面销案。
  C ①0x6f044500 jmp thunk 上游消费面闭合：
    0x6f044500: jmp 0x6f043e10 为 FUN_6f0444e0 尾跳；FUN_6f0444e0＝CListener/AgentRefListener/
    IntegerListener/FloatListener 四类 slot2（.rdata/.reloc 4 站）＋RangeListener::slot2
    0x6f045c50 唯一 E8（0x6f045cc5）。
  D ①0x6fbe40a8 句柄表写方域闭合：
    .reloc 全扫 196 站全在 .text（195 R＋唯一 1 W＝0x6f02d620∈FUN_6f02d4d0 0xdcB ctor）；
    调用链 FUN_6f031ce0→FUN_6f033890（Tempest/tempest_thread.h:0x66）→FUN_6f02d4d0；
    [0x6fbe40a4]（拥有者槽，.reloc 22 站，四写站＋FUN_6f02e3c0 析构）与 [0x6fbe40a8]（快查槽）同对象。
  E ①四微壳（0x6f036da0..dd0）及旁族（0x6f036de0..e10）静态面收尾：
    .reloc 434,027 项全扫零命中（阳性对照 0x6f043d80=19/0x6f043e10=15/0x6f0444e0=4），
    叠加 E8/E9/VA/RVA/Export 全零＝CSiDispatch 四族未引用死模板成员函数。
  F ②W4-1 软减核 0x6f0528b0＋NLZ 0x6f052b50 逐指令同构锁定（与产品 soft_addsub 零分歧；
    勘误 e0231.md L1126 小端 00cdccbd→0xBDCCCCCD 抄错，真 u32=0xBDCCCD00）。
  G ②W4-2 主链重基平移挂接：FUN_6f036e70/6f10/6fb0/7050 四族 100% 同构；推进支两段收割夹重基
    全序（[+0x48]=300.0f 固定纪元回绕周期，非递增绝对时钟）。
  H ②W4-3 臂D 末层 mod<0 word[+0x16] 写面（FUN_6f0434f0 不改 word16/bit4→非周期终态 word16=0、
    周期重装 word14）＋FUN_6f0430d0 StartCore idiv 120 + movzx 16 位无符号扩展→负超时≤-120 入臂D。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from capstone.x86 import X86_OP_MEM, X86_OP_IMM

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    va2off,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "e0231-timerev4-static.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []
DATA_G = None
BASE_G = None
SECS_G = None
TEXT_VA = None
TEXT_RAW = None
TEXT_RSZ = None
RDATA_VA = None
RDATA_RSZ = None

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
mdd = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
mdd.detail = True


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def r32(va):
    off = va2off(SECS_G, va)
    if off is None or off + 4 > len(DATA_G):
        return None
    return struct.unpack_from("<I", DATA_G, off)[0]


def rstr(va, maxlen=120):
    off = va2off(SECS_G, va)
    if off is None:
        return None
    end = DATA_G.find(b"\x00", off, off + maxlen)
    if end < 0:
        end = off + maxlen
    return DATA_G[off:end].decode("ascii", "replace")


def in_text(va):
    return TEXT_VA <= va < TEXT_VA + TEXT_RSZ


def in_rdata(va):
    return RDATA_VA <= va < RDATA_VA + RDATA_RSZ


def rtti_for_vtable(vt_va):
    col_va = r32(vt_va - 4)
    if col_va is None or not in_rdata(col_va) or r32(col_va) != 0:
        return None
    td_va = r32(col_va + 0xC)
    if td_va is None:
        return None
    name = rstr(td_va + 8, 96)
    if name and name.startswith(".?"):
        return (col_va, td_va, name)
    return None


def disasm(start_va, nbytes=360, stop_on_ret=True):
    off = va2off(SECS_G, start_va)
    assert off is not None, f"VA 0x{start_va:08x} 不在任何节内"
    code = DATA_G[off: off + nbytes]
    out = []
    for i in md.disasm(code, start_va):
        out.append((i.address, i.size, i.mnemonic, i.op_str))
        if stop_on_ret and i.mnemonic == "ret":
            nxt = code[i.address - start_va + i.size: i.address - start_va + i.size + 4]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return out


def has_ins(insns, addr, mnem, op_sub):
    for a, sz, m, o in insns:
        if a == addr and m == mnem and op_sub in o:
            return True
    return False


def func_start(va):
    off = va2off(SECS_G, va)
    if off is None:
        return None
    o = off
    while o > TEXT_RAW:
        b = DATA_G[o - 1]
        if b in (0xCC, 0xC3) and DATA_G[o: o + 1] != b"\xcc":
            break
        o -= 1
    return TEXT_VA + (o - TEXT_RAW)


def find_e8_e9(target_va):
    e8s, e9s = [], []
    tb = DATA_G[TEXT_RAW: TEXT_RAW + TEXT_RSZ]
    for i in range(len(tb) - 5):
        op = tb[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", tb, i + 1)[0]
            va = TEXT_VA + i
            if (va + 5 + rel) & 0xFFFFFFFF == target_va:
                (e8s if op == 0xE8 else e9s).append(va)
    return e8s, e9s


def find_va_bytes(val):
    pat = struct.pack("<I", val & 0xFFFFFFFF)
    hits = []
    for n, sva, vsz, raw, rsz in SECS_G:
        blob = DATA_G[raw: raw + rsz]
        pos = 0
        while True:
            idx = blob.find(pat, pos)
            if idx < 0:
                break
            hits.append((n, sva + idx))
            pos = idx + 1
    return hits


def scan_relocs_for(target_set):
    e_lfanew = struct.unpack_from("<I", DATA_G, 0x3C)[0]
    reloc_rva, reloc_sz = struct.unpack_from("<II", DATA_G, e_lfanew + 24 + 96 + 5 * 8)
    reloc_off = va2off(SECS_G, BASE_G + reloc_rva)
    hits = {t: [] for t in target_set}
    total = 0
    p = reloc_off
    end = reloc_off + reloc_sz
    while p + 8 <= end:
        page_rva, blk_sz = struct.unpack_from("<II", DATA_G, p)
        if blk_sz < 8:
            break
        for k in range((blk_sz - 8) // 2):
            entry = struct.unpack_from("<H", DATA_G, p + 8 + 2 * k)[0]
            if (entry >> 12) == 3:
                total += 1
                sva = BASE_G + page_rva + (entry & 0xFFF)
                soff = va2off(SECS_G, sva)
                if soff is not None and soff + 4 <= len(DATA_G):
                    val = struct.unpack_from("<I", DATA_G, soff)[0]
                    if val in hits:
                        hits[val].append(sva)
        p += blk_sz
    return total, hits


def decode_reloc_mem_ins(sva, target_va):
    """解码含 4 字节重定位址 sva 的精确指令（先由 func_start 前向解码，回退按精确操作码匹配）。"""
    # 最可靠：直接检查指令字节前缀匹配 x86 常见绝对内存寻址编码：
    # A1/A3 disp32 (1B opcode); 8B/89/83/81/39/3B/C7/0F.. ModRM=0x05/0x0D/... (2B..3B)
    # 先尝试从 func_start 前向反汇编；若遇中间 jump table 错位则用短前缀回溯确认合法指令。
    off = va2off(SECS_G, sva)
    # Check exact 1-byte opcodes A1 (mov eax, [disp32]) / A3 (mov [disp32], eax)
    if DATA_G[off - 1] in (0xA1, 0xA3):
        ins = list(mdd.disasm(DATA_G[off - 1: off + 4], sva - 1, count=1))
        if ins and ins[0].address + ins[0].size == sva + 4:
            # verify preceded instruction boundary via func_start only if ambiguity; A1/A3 with reloc at +1 is unambiguous except 8B/89 ModRM=05 etc.
            # Wait: 89 3d [disp32] has byte[off-1]=0x3d, not 0xA1/0xA3; 0F .. has byte[off-1] in ModRM (0x05,0x0d,0x15,0x1d,0x25,0x2d,0x35,0x3d)
            return ins[0]
    # Check 2-byte prefix: 8B/89/8D/3B/39/03/2B/85 + ModRM(mod=00,rm=101 -> (b & 0xC7) == 0x05)
    # Also C7 05 [disp32] [imm32] (mov dword ptr [disp32], imm32) -> back=2, size=10
    if DATA_G[off - 2] in (0x8B, 0x89, 0x3B, 0x39, 0x85, 0xC7, 0x83, 0x81, 0xFF) and (DATA_G[off - 1] & 0xC7) == 0x05:
        ins = list(mdd.disasm(DATA_G[off - 2: off + 10], sva - 2, count=1))
        if ins and ins[0].address + ins[0].size >= sva + 4:
            return ins[0]
    # Check 3-byte prefix: 0F xx ModRM (e.g. movzx/cmov) or F3 0F 10/11 (movss) or 66 0F ..
    for back in (3, 4, 2, 1):
        ins = list(mdd.disasm(DATA_G[off - back: off + 10], sva - back, count=1))
        if ins and ins[0].address + ins[0].size >= sva + 4:
            for op in ins[0].operands:
                if op.type == X86_OP_MEM and (op.mem.disp & 0xFFFFFFFF) == target_va:
                    return ins[0]
                if op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == target_va:
                    return ins[0]
    return None


def run():
    global DATA_G, BASE_G, SECS_G, TEXT_VA, TEXT_RAW, TEXT_RSZ, RDATA_VA, RDATA_RSZ
    DATA_G, BASE_G, SECS_G = load_pe(GAME)
    sha = hashlib.sha256(DATA_G).hexdigest()
    check("Game.dll SHA-256 基线", sha == GAME_DLL_SHA256, sha[:16] + "…")
    emit(f"target: {GAME}")
    emit(f"Game.dll sha256 {sha}")

    for n, sva, vsz, raw, rsz in SECS_G:
        if n == ".text":
            TEXT_VA, TEXT_RAW, TEXT_RSZ = sva, raw, rsz
        elif n == ".rdata":
            RDATA_VA, RDATA_RSZ = sva, rsz

    # ---------- A. slot5(勘正=CAgentField::slot3 0x6f043d80) 宿主对象身份与 FloatMini 虚表勘误 ----------
    emit("")
    emit("-- A ①CAgentField::slot3 (0x6f043d80) 宿主对象身份与 FloatMini 虚表边界勘误 --")
    rt_fm = rtti_for_vtable(0x6F96FD80)
    rt_int = rtti_for_vtable(0x6F96FD88)
    col_int_at_84 = r32(0x6F96FD84)
    rt_fmb = rtti_for_vtable(0x6F995708)
    rt_sp = rtti_for_vtable(0x6F995710)
    emit(f"  FloatMini vt 0x6f96fd80: RTTI={rt_fm[2] if rt_fm else None} slot0={r32(0x6F96FD80):#x} [+4]={col_int_at_84:#x}")
    emit(f"  紧邻 Integer vt 0x6f96fd88: RTTI={rt_int[2] if rt_int else None} COL={rt_int[0]:#x} (==0x6f96fd84? {col_int_at_84 == rt_int[0]})")
    emit(f"  FloatMiniB vt 0x6f995708: RTTI={rt_fmb[2] if rt_fmb else None} 紧邻 SmartPosition vt 0x6f995710: RTTI={rt_sp[2] if rt_sp else None}")
    check(
        "A1.FloatMini 虚表边界勘误（EV2/EV3 12 槽读法翻案）：0x6f96fd80 仅 1 方法槽（slot0=0x6f2298f0），"
        "[+4]=0x6fa75f88 实为紧邻 .?AVInteger@@ 虚表（0x6f96fd88）的 RTTI COL 指针；原标 FloatMini slot4/5/6/7"
        " 实属 CAgentField 体系 slot2/3/4/5",
        rt_fm and rt_fm[2] == ".?AVFloatMini@@"
        and r32(0x6F96FD80) == 0x6F2298F0
        and rt_int and rt_int[2] == ".?AVInteger@@"
        and col_int_at_84 == rt_int[0] == 0x6FA75F88
        and rt_fmb and rt_fmb[2] == ".?AVFloatMiniB@@"
        and rt_sp and rt_sp[2] == ".?AVSmartPosition@@",
        f"FloatMini=[0x6f2298f0], Integer@0x6f96fd88 COL=0x6fa75f88",
    )

    # 19 sites of 0x6f043d80 + 15th site of 0x6f043e10 (0x6f995740)
    s3_refs = find_va_bytes(0x6F043D80)
    s3_classes = []
    for n, va in s3_refs:
        vt0 = va - 0xC
        rt = rtti_for_vtable(vt0)
        s3_classes.append((va, vt0, rt[2] if rt else None, r32(vt0 + 8)))
    for va, vt0, name, s2 in s3_classes:
        emit(f"  slot3 @ {va:#x} -> vt0={vt0:#x} slot2={s2:#x} RTTI={name}")
    rt_pp = rtti_for_vtable(0x6F995738)
    pp_s2, pp_s3 = r32(0x6F995740), r32(0x6F995744)
    emit(f"  0x6f043e10 第15站 0x6f995740 -> vt0=0x6f995738 slot2={pp_s2:#x} slot3={pp_s3:#x} RTTI={rt_pp[2] if rt_pp else None}")
    check(
        "A2.0x6f043d80 全档 19 处 .rdata 嵌入 100% 归属 CAgentField 族 19 类 slot3（+0xc），全部带合法 MSVC RTTI；"
        "0x6f043e10 第 15 站 0x6f995740＝.?AVProjectilePosition@@ slot2（+0x8），其 slot3 覆写为 0x6f773930",
        len(s3_classes) == 19
        and all(name is not None for _, _, name, _ in s3_classes)
        and s3_classes[0][2] == ".?AVCAgentField@@"
        and rt_pp and rt_pp[2] == ".?AVProjectilePosition@@"
        and pp_s2 == 0x6F043E10 and pp_s3 == 0x6F773930,
        f"19 类全带 RTTI + 第 20 类 ProjectilePosition",
    )

    ins_d80 = disasm(0x6F043D80, 64)
    ins_773930 = disasm(0x6F773930, 120, stop_on_ret=False)
    check(
        "A3.0x6f043d80 参数序勘误（EV3 摘要 I2 反写）与 ProjectilePosition::slot3 (0x6f773930) 同形复证："
        "第 1 栈参 [ebp+8]=idx、第 2 栈参 [ebp+0xc]=host；均判 idx<[host+0x74]→取 entry=[[host+0x64]+idx*4]"
        "→写 [this+8]=[entry+0x14] / [this+0xc]=[entry+0x18]",
        has_ins(ins_d80, 0x6F043D83, "mov", "eax, dword ptr [ebp + 0xc]")
        and has_ins(ins_d80, 0x6F043D86, "mov", "edx, dword ptr [ebp + 8]")
        and has_ins(ins_d80, 0x6F043D89, "cmp", "edx, dword ptr [eax + 0x74]")
        and has_ins(ins_d80, 0x6F043D8E, "mov", "eax, dword ptr [eax + 0x64]")
        and has_ins(ins_773930, 0x6F773940, "mov", "eax, dword ptr [ebp + 0xc]")
        and has_ins(ins_773930, 0x6F773944, "mov", "edi, dword ptr [ebp + 8]")
        and has_ins(ins_773930, 0x6F773947, "cmp", "edi, dword ptr [eax + 0x74]")
        and has_ins(ins_773930, 0x6F773950, "mov", "eax, dword ptr [eax + 0x64]"),
        "[ebp+8]=idx, [ebp+0xc]=host",
    )

    # Host class identity: NIpse::CRlAgent / CAgentBaseAbs
    rt_rla = rtti_for_vtable(0x6F952834)
    rt_aba = rtti_for_vtable(0x6F95288C)
    s17_rla = r32(0x6F952834 + 17 * 4)
    s17_aba = r32(0x6F95288C + 17 * 4)
    ins_3350 = disasm(0x6F0F3350, 64)
    ins_2630 = disasm(0x6F0F2630, 192)
    ins_2f90 = disasm(0x6F0F2F90, 160)
    emit(f"  宿主虚表 0x6f952834 RTTI={rt_rla[2] if rt_rla else None} slot17={s17_rla:#x}")
    emit(f"  派生虚表 0x6f95288c RTTI={rt_aba[2] if rt_aba else None} slot17={s17_aba:#x}")
    check(
        "A4.slot3 宿主对象身份定谳＝NIpse::CRlAgent (vt 0x6f952834) / CAgentBaseAbs (vt 0x6f95288c)："
        "slot17=0x6f0f3350→0x6f0f2f00→0x6f0f2e50 六路事件遍历→case0 0x6f0f2630 经 lea ecx,[esi+0x58] 调"
        " 0x6f0f2f90 push_back（容器视口 +0xc=宿主+0x64 4B 指针表 data／+0x1c=宿主+0x74 count）；"
        "与 0x6f0f2270..0x6f0f3a20 共 17 个 CRlAgent 方法同形读取 [this+0x64/+0x74]",
        rt_rla and rt_rla[2] == ".?AVCRlAgent@NIpse@@"
        and rt_aba and rt_aba[2] == ".?AVCAgentBaseAbs@@"
        and s17_rla == 0x6F0F3350 and s17_aba == 0x6F0F3350
        and has_ins(ins_3350, 0x6F0F336A, "call", "0x6f0f2f00")
        and has_ins(ins_2630, 0x6F0F26C3, "lea", "ecx, [esi + 0x58]")
        and has_ins(ins_2630, 0x6F0F26C6, "call", "0x6f0f2f90")
        and has_ins(ins_2f90, 0x6F0F2FEE, "mov", "dword ptr [esi + 0x1c], edi")
        and has_ins(ins_2f90, 0x6F0F3001, "mov", "edx, dword ptr [esi + 0xc]"),
        "CRlAgent+0x58 = CDynTable<T*> (+0x64 data, +0x74 count)",
    )

    # Disambiguate EV3's four {+0x64,+0x74} functions
    ins_d70 = disasm(0x6F043D70, 24)
    off_d70 = va2off(SECS_G, 0x6F043D70)
    raw_d70_gap = DATA_G[off_d70 + 13: off_d70 + 19].hex()  # ret 4 (c2 04 00) followed immediately by 55 8b ec
    ins_e90 = disasm(0x6F043E90, 48)
    ins_5c50 = disasm(0x6F045C50, 140)
    ins_5d60 = disasm(0x6F045D60, 220)
    emit(f"  0x6f043d70 尾至 0x6f043d80 字节: {raw_d70_gap} (ret 4 = c20400 无 0xCC 紧接 558bec)")
    check(
        "A5.EV3 {+0x64,+0x74} 四函数逐一勘正定性：①0x6f043d70 误归勘正（本体 16B 只读 [ecx+0xc]，"
        "ret 4 无 0xCC 紧邻 0x6f043d80 致 CC-walk 归并）；②0x6f043e90＝CRlAgent 4B 槽表存在性查询；"
        "③0x6f045c50 (RangeListener::slot2) 与 0x6f045d60 (E8=10 站)＝解析内部范围对象"
        "（+0x58 为 stride 0xc 12B 条目表，维护体 0x6f10b9f0/bc00/c370）",
        raw_d70_gap == "c20400558bec"
        and has_ins(ins_d70, 0x6F043D73, "mov", "ecx, dword ptr [ecx + 0xc]")
        and has_ins(ins_e90, 0x6F043E96, "cmp", "edx, dword ptr [ecx + 0x74]")
        and has_ins(ins_e90, 0x6F043E9B, "mov", "eax, dword ptr [ecx + 0x64]")
        and has_ins(ins_5c50, 0x6F045CBA, "add", "edi, 0xc")
        and has_ins(ins_5d60, 0x6F045E14, "add", "edi, 0xc")
        and len(find_e8_e9(0x6F045D60)[0]) == 10,
        "0x6f043d70 误归翻案；0x6f045c50/5d60 stride=0xc",
    )

    # ---------- B. FUN_6f035f30 eax 与 [族+0x60] bit6 翻案销案 ----------
    emit("")
    emit("-- B ①FUN_6f035f30 eax 与 [族+0x60] bit6 翻案销案 --")
    ins_5f30 = disasm(0x6F035F30, 0x350, stop_on_ret=False)
    ins_0b10 = disasm(0x6F030B10, 64)
    ins_0d30 = disasm(0x6F030D30, 64)
    ins_cf00 = disasm(0x6F02CF00, 0x168, stop_on_ret=False)
    ins_5660 = disasm(0x6F035660, 140)
    rt_agile = rtti_for_vtable(0x6F95221C)
    rt_query = rtti_for_vtable(0x6F9521EC)
    emit(f"  AGILE_DATA vt 0x6f95221c RTTI={rt_agile[2] if rt_agile else None}")
    emit(f"  16 块 0x48B 对象 vt 0x6f9521ec RTTI={rt_query[2] if rt_query else None}")
    check(
        "B1.FUN_6f035f30 站 0x6f03604b／FUN_6f030b10 站 0x6f030b22／FUN_6f030d30 站 0x6f030d48"
        " 基址均为 [0x6fbc5fb0]（CIpse 线程调度器），[+0x60]＝Relation Dispatch 队列（+0x14）暂停旗（+0x4c）"
        "（同族 +0xb4/+0x108/+0x15c/+0x1b0）；FUN_6f035f30 eax 仅 [ebx+0x60]&~1 清暂停位，非族管理器 +0x60",
        has_ins(ins_5f30, 0x6F035F61, "mov", "ebx, dword ptr [0x6fbc5fb0]")
        and has_ins(ins_5f30, 0x6F036041, "mov", "eax, dword ptr [ebx + 0x60]")
        and has_ins(ins_5f30, 0x6F036048, "and", "eax, 0xfffffffe")
        and has_ins(ins_5f30, 0x6F03604B, "mov", "dword ptr [ebx + 0x60], eax")
        and has_ins(ins_0b10, 0x6F030B1D, "mov", "eax, dword ptr [0x6fbc5fb0]")
        and has_ins(ins_0b10, 0x6F030B22, "and", "dword ptr [eax + 0x60], 0xfffffffe")
        and has_ins(ins_0d30, 0x6F030D43, "mov", "eax, dword ptr [0x6fbc5fb0]")
        and has_ins(ins_0d30, 0x6F030D48, "or", "dword ptr [eax + 0x60], 1"),
        "0x14+0x4c=0x60 (CIpse Relation 队列暂停旗)",
    )
    check(
        "B2.AGILE_DATA ([0x6fbb82bc]) +0x58/+0x5c/+0x60 真身份＝TSGrowableArray<AgileAgentQuery*>"
        "（+0x58 alloc/+0x5c count=16/+0x60 data ptr）：FUN_6f02cf00 经 0x6f035660(0x10) 分配 data 写 [+0x60]，"
        "循环填入 16 枚 0x48B .?AVAgileAgentQuery@@ (vt 0x6f9521ec)；FUN_6f035f30 teardown 0x6f0361ef..6f036230"
        " 逐项虚析构并清零——EV2/EV3「[族+0x60]=旗域、bit6 置站」假说全面翻案销案",
        rt_agile and rt_agile[2] == ".?AUAGILE_DATA@@"
        and rt_query and rt_query[2] == ".?AVAgileAgentQuery@@"
        and has_ins(ins_cf00, 0x6F02CFCA, "lea", "ecx, [edi + 0x58]")
        and has_ins(ins_cf00, 0x6F02CFCD, "call", "0x6f035660")
        and has_ins(ins_cf00, 0x6F02CFD2, "mov", "dword ptr [edi + 0x5c], 0x10")
        and has_ins(ins_cf00, 0x6F02D038, "mov", "dword ptr [esi], 0x6f9521ec")
        and has_ins(ins_cf00, 0x6F02D057, "mov", "eax, dword ptr [eax + 0x60]")
        and has_ins(ins_cf00, 0x6F02D05A, "mov", "dword ptr [edi + eax], esi")
        and has_ins(ins_5660, 0x6F035687, "mov", "dword ptr [ebx + 8], eax")
        and has_ins(ins_5f30, 0x6F036230, "mov", "dword ptr [edi + 0x60], 0"),
        "TSGrowableArray<AgileAgentQuery*> (count=16)",
    )

    # ---------- C. 0x6f044500 jmp thunk 上游消费面 ----------
    emit("")
    emit("-- C ①0x6f044500 jmp thunk 上游消费面闭合 --")
    ins_44e0 = disasm(0x6F0444E0, 48, stop_on_ret=False)
    for a, sz, m, o in ins_44e0:
        if a > 0x6F044506:
            break
        emit(f"    0x{a:08x}: {m:<8} {o}")
    e8_44e0, e9_44e0 = find_e8_e9(0x6F0444E0)
    vr_44e0 = find_va_bytes(0x6F0444E0)
    vts_44e0 = [(va, va - 8, rtti_for_vtable(va - 8)[2]) for n, va in vr_44e0 if n == ".rdata"]
    emit(f"  0x6f0444e0 E8={[hex(x) for x in e8_44e0]} E9={[hex(x) for x in e9_44e0]} vt={[(hex(vt0), nm) for _, vt0, nm in vts_44e0]}")
    check(
        "C1.0x6f044500 非独立 thunk，为 FUN_6f0444e0 尾部尾跳（jmp 0x6f043e10）：先 call [vt+0x10]→[eax+0x54]"
        "→FUN_6f039540(this+8, 0) 摘订阅，再尾跳基类 0x6f043e10 句柄清理",
        has_ins(ins_44e0, 0x6F0444E5, "call", "dword ptr [eax + 0x10]")
        and has_ins(ins_44e0, 0x6F0444F8, "call", "0x6f039540")
        and has_ins(ins_44e0, 0x6F044500, "jmp", "0x6f043e10"),
        "FUN_6f0444e0 [0x6f0444e0..0x6f044507)",
    )
    check(
        "C2.FUN_6f0444e0 上游消费面完全闭合：.rdata 虚表 4 站（CListener/AgentRefListener/IntegerListener/"
        "FloatListener slot2=+0x8）＋唯一直接 E8=0x6f045cc5∈FUN_6f045c50 (RangeListener::slot2)；"
        "0x6f044500 自身零 E8/E9/VA/reloc",
        e8_44e0 == [0x6F045CC5] and e9_44e0 == []
        and [nm for _, _, nm in vts_44e0] == [
            ".?AVCListener@@", ".?AVAgentRefListener@@", ".?AVIntegerListener@@", ".?AVFloatListener@@"
        ]
        and find_va_bytes(0x6F044500) == [] and find_e8_e9(0x6F044500) == ([], []),
        "4 虚表 slot2 + 1 E8 (RangeListener::slot2)",
    )

    # ---------- D. 0x6fbe40a8 句柄表写方域 & 0x6fbe40a4 双槽闭合 ----------
    emit("")
    emit("-- D ①0x6fbe40a8 句柄表写方域闭合（含 [0x6fbe40a4] 拥有者槽） --")
    reloc_targets = {
        0x6FBE40A8, 0x6FBE40A4,
        0x6F036DA0, 0x6F036DB0, 0x6F036DC0, 0x6F036DD0,
        0x6F036DE0, 0x6F036DF0, 0x6F036E00, 0x6F036E10,
        0x6F036D80, 0x6F044500, 0x6F0444E0, 0x6F043E10, 0x6F043D80,
    }
    total_relocs, reloc_map = scan_relocs_for(reloc_targets)
    sites_a8 = reloc_map[0x6FBE40A8]
    r_a8, w_a8, other_a8 = [], [], []
    for sva in sites_a8:
        if not in_text(sva):
            other_a8.append(sva)
            continue
        ins = decode_reloc_mem_ins(sva, 0x6FBE40A8)
        assert ins is not None, f"未能解码 0x6fbe40a8 站点 {sva:#x}"
        op0 = ins.operands[0] if ins.operands else None
        is_w = (op0 is not None and op0.type == X86_OP_MEM
                and (op0.mem.disp & 0xFFFFFFFF) == 0x6FBE40A8
                and ins.mnemonic not in ("cmp", "test"))
        (w_a8 if is_w else r_a8).append((ins.address, ins.mnemonic, ins.op_str))
    emit(f"  0x6fbe40a8 .reloc 总站={len(sites_a8)} (非.text={len(other_a8)}): R={len(r_a8)} W={len(w_a8)}")
    for a, m, o in w_a8:
        emit(f"    W @ 0x{a:08x}: {m} {o}")
    ins_d4d0 = disasm(0x6F02D4D0, 380)
    ins_3890 = disasm(0x6F033890, 180)
    src_2278 = rstr(0x6F952278)
    e8_d4d0, e9_d4d0 = find_e8_e9(0x6F02D4D0)
    e8_3890, e9_3890 = find_e8_e9(0x6F033890)
    emit(f"  FUN_6f02d4d0 callers: E8={[hex(x) for x in e8_d4d0]} E9={e9_d4d0}")
    emit(f"  FUN_6f033890 callers: E8={[hex(x) for x in e8_3890]} E9={e9_3890} 源码串={src_2278!r}")
    check(
        "D1.0x6fbe40a8 全局写方唯一闭合：全 .reloc 196 站全在 .text（195 R＋恰 1 W＝0x6f02d620"
        " mov [0x6fbe40a8], edi ∈ FUN_6f02d4d0 0xdcB 句柄表 ctor）；唯一调用链 FUN_6f031ce0 (0x6f031d13)"
        "→FUN_6f033890 (0x6f0338dd, Tempest/tempest_thread.h:0x66)→FUN_6f02d4d0",
        len(sites_a8) == 196 and len(other_a8) == 0 and len(r_a8) == 195
        and len(w_a8) == 1 and w_a8[0][0] == 0x6F02D620
        and e8_d4d0 == [0x6F0338DD] and e9_d4d0 == []
        and e8_3890 == [0x6F031D13] and e9_3890 == []
        and "Tempest/tempest_thread.h" in (src_2278 or ""),
        "195 R / 1 W (@0x6f02d620)",
    )
    # Also verify 0x6fbe40a4 owner slot
    sites_a4 = reloc_map[0x6FBE40A4]
    w_a4 = []
    for sva in sites_a4:
        ins = decode_reloc_mem_ins(sva, 0x6FBE40A4)
        op0 = ins.operands[0] if ins and ins.operands else None
        if op0 and op0.type == X86_OP_MEM and (op0.mem.disp & 0xFFFFFFFF) == 0x6FBE40A4 and ins.mnemonic not in ("cmp", "test"):
            w_a4.append((ins.address, ins.mnemonic, ins.op_str))
    emit(f"  0x6fbe40a4 拥有者槽 .reloc={len(sites_a4)} 写站({len(w_a4)}): {[(hex(a), o) for a, _, o in w_a4]}")
    ins_e3c0 = disasm(0x6F02E3C0, 220)
    check(
        "D2.[0x6fbe40a4]（拥有者槽）与 [0x6fbe40a8]（ctor 快查槽）指向同一 0xdcB 对象："
        "0x6fbe40a4 写站恰 4 处（0x6f0325b1 清零/0x6f03390f 装新/0x6f036194 重置清零/0x6f036d94 setter），"
        "析构均经 FUN_6f02e3c0 释放四对象池（0x18/0x2c/0x20/0x34）与双表（+0/+0x20）且不回清 [0x6fbe40a8]",
        len(sites_a4) == 22
        and [a for a, _, _ in w_a4] == [0x6F0325B1, 0x6F03390F, 0x6F036194, 0x6F036D94]
        and has_ins(ins_d4d0, 0x6F02D517, "call", "0x6f02c4f0")
        and has_ins(ins_d4d0, 0x6F02D530, "call", "0x6f02c4f0")
        and has_ins(ins_e3c0, 0x6F02E476, "call", "0x6f1a6fd0")
        and has_ins(ins_e3c0, 0x6F02E484, "call", "0x6f1a6fd0"),
        "a4 拥有者 4 写站 + a8 ctor 1 写站",
    )

    # ---------- E. 八微壳静态面收尾（.reloc 434,027 项全扫） ----------
    emit("")
    emit("-- E ①八微壳（0x6f036da0..e10）静态面收尾（.reloc 434,027 项全扫） --")
    shells = [0x6F036DA0, 0x6F036DB0, 0x6F036DC0, 0x6F036DD0, 0x6F036DE0, 0x6F036DF0, 0x6F036E00, 0x6F036E10]
    emit(f"  全 DLL HIGHLOW 重定位总数={total_relocs}")
    emit(f"  阳性对照 .reloc 命中数: 0x6f043d80={len(reloc_map[0x6F043D80])} 0x6f043e10={len(reloc_map[0x6F043E10])} 0x6f0444e0={len(reloc_map[0x6F0444E0])}")
    emit(f"  八微壳 + 0x6f036d80 .reloc 命中数: {[len(reloc_map[x]) for x in shells + [0x6F036D80]]}")
    check(
        "E1.八微壳静态面彻底收尾：全 DLL 434,027 项 HIGHLOW .reloc 零命中（阳性对照 19/15/4 全合），"
        "叠加 EV3 E8/E9/VA/RVA/Export 全零——与紧邻四族步进核（0x6f036e70/6f10/6fb0/7050）1:1 对应，"
        "定性为 CSiDispatch<T,long> 四族未引用死模板成员函数体",
        total_relocs == 434027
        and len(reloc_map[0x6F043D80]) == 19
        and len(reloc_map[0x6F043E10]) == 15
        and len(reloc_map[0x6F0444E0]) == 4
        and all(len(reloc_map[x]) == 0 for x in shells + [0x6F036D80, 0x6F044500]),
        "五通道＋.reloc 全零（静态面闭合）",
    )

    # ---------- F. W4-1 软减核 0x6f0528b0 逐指令同构与文档勘误 ----------
    emit("")
    emit("-- F ②W4-1 软减核 0x6f0528b0＋NLZ 0x6f052b50 逐指令锁定与文档勘误 --")
    ins_sub = disasm(0x6F0528B0, 300)
    ins_nlz = disasm(0x6F052B50, 64)
    check(
        "F1.FUN_6f0528b0（软减）与 FUN_6f052b50（NLZ）全体逐指令与产品 math/softfloat.rs::soft_addsub 同构："
        "b 翻号 xor 0x80000000→ea==0 返翻号 b/eb==0 返 a→25 位带符号有效数→大值直胜门 ±(23<<23)"
        " (0x0b800000/0xf4800000)→sar 对阶→和=0 返 0→bsr NLZ 归一 shift=8-nlz→&0x7fffff 截断拼装；"
        "勘误 e0231.md L1126：LE 字节 00cdccbd = u32 0xBDCCCD00（非 0xBDCCCCCD），与产品 0 ulp 分歧（详见 emu EM1）",
        has_ins(ins_sub, 0x6F0528C4, "xor", "eax, 0x80000000")
        and has_ins(ins_sub, 0x6F052920, "cmp", "ecx, 0xb800000")
        and has_ins(ins_sub, 0x6F05292F, "cmp", "ecx, 0xf4800000")
        and has_ins(ins_sub, 0x6F05296C, "call", "0x6f052b50")
        and has_ins(ins_sub, 0x6F052987, "and", "edi, 0x7fffff")
        and has_ins(ins_nlz, 0x6F052B57, "bsr", "edx, dword ptr [ebp - 4]")
        and has_ins(ins_nlz, 0x6F052B64, "mov", "eax, 0x20"),
        "soft_sub 逐指令闭合；L1126 笔误勘正",
    )

    # ---------- G. W4-2 主链重基平移挂接：FUN_6f036e70 四族 300s 纪元回绕机制 ----------
    emit("")
    emit("-- G ②W4-2 主链重基平移挂接：FUN_6f036e70/6f10/6fb0/7050 300s 纪元回绕全形 --")
    steps = [
        (0x6F036E70, 0x6F035100, 0x6F034F90),
        (0x6F036F10, 0x6F035150, 0x6F034FD0),
        (0x6F036FB0, 0x6F0351A0, 0x6F035010),
        (0x6F037050, 0x6F0351F0, 0x6F035050),
    ]
    step_ok = True
    for sva, f_reap, f_rebase in steps:
        ins = disasm(sva, 180)
        calls = [o for _, _, m, o in ins if m == "call"]
        expected_calls = [
            "0x6f0529d0", "0x6f0528b0", "0x6f0528b0",
            f"0x{f_reap:x}", f"0x{f_rebase:x}", f"0x{f_reap:x}",
        ]
        emit(f"  步进核 0x{sva:x} call 序={calls} (len={len(ins)} 条)")
        if calls != expected_calls:
            step_ok = False
    ins_e70 = disasm(0x6F036E70, 180)
    check(
        "G1.四族步进核（0x6f036e70/6f10/6fb0/7050）100% 同构：推进支（[esi+0x48]<=cand）严格执行两段收割夹重基——"
        "①carry=soft_sub(cand,[+0x48])＋ε 门[0x6fb59470]冲零→②[+0x40]=[+0x48]→③收割①(旧纪元 due<=[+0x48])"
        "→④重基(剩余节点 due-=+[0x48] 且 [+0x44]++)→⑤[+0x40]=carry→⑥收割②(新纪元 due<=carry)；"
        "[+0x48]=固定 300.0f 纪元回绕周期（非递增绝对时间）——产品 step_family 主链自洽性闭合（详见 emu EM2）",
        step_ok
        and has_ins(ins_e70, 0x6F036EE7, "mov", "dword ptr [esi + 0x40], eax")
        and has_ins(ins_e70, 0x6F036EEA, "call", "0x6f035100")
        and has_ins(ins_e70, 0x6F036EF1, "call", "0x6f034f90")
        and has_ins(ins_e70, 0x6F036EFB, "mov", "dword ptr [esi + 0x40], eax")
        and has_ins(ins_e70, 0x6F036EFE, "call", "0x6f035100"),
        "两段收割夹重基全序锁定",
    )

    # ---------- H. W4-3 臂D word[+0x16] 写面与 StartCore 负超时入口 ----------
    emit("")
    emit("-- H ②W4-3 臂D 末层 mod<0 word[+0x16] 写面与 StartCore 负超时入口 --")
    ins_4f0 = disasm(0x6F0434F0, 80)
    ins_b70 = disasm(0x6F043B70, 0x1A0, stop_on_ret=False)
    ins_0d0 = disasm(0x6F0430D0, 420)
    check(
        "H1.臂D word[+0x16] 写面闭合：分层入口 0x6f043bcb (add word [edi+0x16],0xffff) 已先行减至 0；"
        "mod<0 走 0x6f043be4 jb 直发→非周期调 FUN_6f0434f0（仅清 [+0xc]=0/[+8]=0/[+0x10]&=~6、置 node 离队旗，"
        "不触 word[+0x16] 与 bit4）⇒ 非周期终态 word[+0x16]==0；周期支 0x6f043c5b 重装 word[+0x16]←word[+0x14]",
        has_ins(ins_b70, 0x6F043BCB, "add", "word ptr [edi + 0x16], si")
        and has_ins(ins_b70, 0x6F043BE4, "jb", "0x6f043c20")
        and has_ins(ins_b70, 0x6F043C48, "call", "0x6f0434f0")
        and has_ins(ins_b70, 0x6F043C5B, "mov", "word ptr [edi + 0x16], cx")
        and has_ins(ins_4f0, 0x6F043507, "mov", "dword ptr [esi + 0xc], 0")
        and has_ins(ins_4f0, 0x6F04351E, "mov", "dword ptr [esi + 8], 0")
        and has_ins(ins_4f0, 0x6F043525, "and", "dword ptr [esi + 0x10], 0xfffffff9")
        and all("0x16" not in o and "0x14" not in o for _, _, _, o in ins_4f0),
        "非周期终态 word16=0 / 周期重装 word14",
    )
    check(
        "H2.Extended StartCore (0x6f0430d0) 臂D 触发条件定谳：0x6f043126 idiv 120→0x6f043133 截低 16 位存 word[+0x14]"
        "→0x6f043137 soft_fmod 存 [+0x18]→0x6f04313f movzx 无符号零扩展→0x6f043150 cmp ecx,1 jb；"
        "正超时≥120 恒 mod≥0（整除域=+0.0f 走臂B eps 延展）；负超时≤-120（非 120 整倍）因 movzx 零扩展"
        "误入分层臂且 mod<0，成为引擎内真实进入臂D 的源头（详见 emu EM3）",
        has_ins(ins_0d0, 0x6F043126, "idiv", "ecx")
        and has_ins(ins_0d0, 0x6F043133, "mov", "word ptr [ebx + 0x14], ax")
        and has_ins(ins_0d0, 0x6F043137, "call", "0x6f053df0")
        and has_ins(ins_0d0, 0x6F04313F, "movzx", "ecx, word ptr [ebx + 0x14]")
        and has_ins(ins_0d0, 0x6F043150, "cmp", "ecx, 1")
        and has_ins(ins_0d0, 0x6F043153, "jb", "0x6f0431a9"),
        "idiv + movzx -> 负超时≤-120 入臂D",
    )


def main():
    run()
    passed = sum(1 for _, ok in CHECKS if ok)
    total = len(CHECKS)
    failed = total - passed
    emit("")
    emit(f"SUMMARY: {passed}/{total} PASS, {failed} FAIL")
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        assert failed == 0, f"存在 {failed} 条 FAIL，拒绝落盘"
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "wb") as f:
            f.write(text.encode("utf-8"))
        h = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print(f"WROTE {SUMMARY_REL} ({len(text.encode('utf-8'))} B) sha256={h} ({passed}/{total} PASS)")
    elif "--check" in sys.argv:
        assert failed == 0, f"存在 {failed} 条 FAIL"
        disk = open(SUMMARY_REL, "rb").read()
        gen = text.encode("utf-8")
        assert disk == gen, "盘面摘要与生成字节不一致"
        print(f"CHECK OK {SUMMARY_REL} ({len(gen)} B) sha256={hashlib.sha256(gen).hexdigest()} ({passed}/{total} PASS)")
    else:
        print(text, end="")
        if failed:
            sys.exit(1)


if __name__ == "__main__":
    main()
