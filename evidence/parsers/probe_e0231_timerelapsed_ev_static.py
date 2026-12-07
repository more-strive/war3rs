# -*- coding: utf-8 -*-
"""TIMER-ELAPSED-EV 静态取证探针：e0231 消费注记（2026-12-07 TIMER-ELAPSED-W）未决移交三件零桥定谳。

用法：
  python -I evidence/parsers/probe_e0231_timerelapsed_ev_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0231_timerelapsed_ev_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0231_timerelapsed_ev_static.py --check  # 校验盘面摘要字节一致

面（三件未决＋连带勘误）：
  A ①FUN_6f215560 出参深体：运行支=转发 CAgentTimerExtended vt+0x18（slot6）；暂停/未启动支=
     *out=[CTimerWar3+0x50] 单条 dword 直拷（零算术零钳）；返 EAX=&out。
     连带勘误：TimerGetRemaining 0x6f1f8f80 实调 0x6f215560（E-0327 D1.2「0x6f215570」=
     FUN_6f215560 体内中段地址非入口）；E-0269 补记十「队列/节点提取」读法勘正（出参=remaining 值）。
  B CTimerWar3+0x24 内嵌类定谳=CAgentTimerExtended（vt 0x6f952aa0，RTTI 名串自证；jgap 节所读
     0x6f95254c=CAgentTimer 基表）；ctor 0x6f20162f 全初值；Extended slot4/6（0x6f0433f0/0x6f043900）
     在 word[+0x14]==0（ctor 初装）时尾臂直调 CAgentTimer 版=JGAP-EV 读形域成立面。
  C ②时间源装配：时间源结构=族管理器单例 [0x6fbb82bc]；node+0xc 装配写站=FUN_6f043670@0x6f0436c7；
     调用链 TimerStart→FUN_6f22c070 步④→FUN_6f0437e0 壳→Extended vt 槽2 0x6f0430d0→FUN_6f043670；
     族+0x40 当前时刻写方=族1 步进体 FUN_6f036e70 双站（0x6f036ee7 值源推进/0x6f036efb 尾推）；
     0x6fbb8324=120.0f（CRT 初始化 thunk 0x6f002120）、0x6fbb81d4=0.0f 恒常量（thunk 0x6f001a30+零写站）。
  D ③未启动真值：ctor 初值 +0x30(node)=0、+0x48/+0x50=[0x6fbb81d4]=0.0f → TimerGetRemaining/
     TimerGetElapsed 未启动三读数全 0.0f（位级；位级执行对拍见 emu 探针）。
  E 关联面：Extended vt 槽3 fire 体（0x6f043b70）写 [0x6fb59828]=到期值/[0x6fb59830]=Extended=
     「当前到期定时器」全局登记写站（e0231 沿留5 关联面；读方沿留）。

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
    r32,
    va2off,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "e0231-timerelapsed-ev-static.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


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


def ins_text(insns):
    return [f"0x{a:x}: {m} {o}" for a, sz, m, o in insns]


def find_ins(insns, addr, mnemonic, op_str):
    for a, sz, m, o in insns:
        if a == addr and m == mnemonic and o == op_str:
            return True
    return False


def rtti_name(data, secs, vt):
    """vt-4 → COL（绝对地址形，e0292 校准）→ TD 名串；None=非 RTTI 表。"""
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


def scan_imm(data, secs, target):
    """全 .text 指令级扫：imm32==target 的 mov 站（dst 任意）。返回 [(addr, mnemonic, kind, op_str)]。"""
    for name, sva, vsize, raw, rsize in secs:
        if name == ".text":
            code = data[raw : raw + rsize]
            base = sva
            break
    else:
        return []
    hits = []
    for i in mdd.disasm(code, base):
        if len(i.operands) != 2:
            continue
        d, s = i.operands
        for o, kind in ((d, "dst"), (s, "src")):
            if o.type == X86_OP_IMM and o.imm == target:
                hits.append((i.address, i.mnemonic, kind, i.op_str))
            if (
                o.type == X86_OP_MEM
                and o.mem.base == 0
                and o.mem.index == 0
                and o.mem.disp == target
            ):
                hits.append((i.address, i.mnemonic, kind + "-disp", i.op_str))
    return hits


def bss_report(secs):
    """0x6fbb81d4/0x6fbb8324 落节报告：.data raw 窗口外=BSS 零初始化。"""
    rows = []
    for va in (0x6FBB81D4, 0x6FBB8324):
        for name, sva, vsize, raw, rsize in secs:
            if sva <= va < sva + vsize:
                rows.append((hex(va), name, "BSS(零初始化)" if va >= sva + rsize else "raw 有数据",
                             f"va-sec=0x{va - sva:x} rsize=0x{rsize:x}"))
                break
    return rows


def main():
    data = open(GAME, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    data_, base, secs = load_pe(GAME)
    assert data_ is data or data_ == data
    check("Game.dll SHA-256 基线", sha == GAME_DLL_SHA256, sha[:16] + "…")

    emit(f"target: {GAME}")
    emit(f"Game.dll sha256 {sha}")
    emit("")

    # ---------- A ①FUN_6f215560 出参深体 ----------
    emit("-- A ①FUN_6f215560 出参深体 --")
    body = disasm(data, secs, 0x6F215560, 0x40)
    emit("  [FUN_6f215560 全体]")
    for t in ins_text(body):
        emit(f"    {t}")
    end = body[-1][0]
    check(
        "A1.体界=0x6f215560..（暂停支 ret 4 @0x6f21558d 收尾）",
        find_ins(body, 0x6F21558D, "ret", "4") and end >= 0x6F21558D,
        f"末条 0x{end:x}",
    )
    check(
        "A2.运行支门=[edx+0x30]≠0∧[node+0x12]bit0==0",
        find_ins(body, 0x6F215565, "mov", "eax, dword ptr [edx + 0x30]")
        and find_ins(body, 0x6F21556B, "test", "eax, eax")
        and find_ins(body, 0x6F21556F, "test", "byte ptr [eax + 0x12], 1"),
    )
    check(
        "A3.运行支=转发 [this+0x24]vt+0x18(&out)（slot6）",
        find_ins(body, 0x6F215568, "lea", "ecx, [edx + 0x24]")
        and find_ins(body, 0x6F21557A, "call", "dword ptr [edx + 0x18]"),
    )
    check(
        "A4.暂停/未启动支=*out←[this+0x50] 单条 dword 直拷（零算术零钳）",
        find_ins(body, 0x6F215584, "mov", "eax, dword ptr [ebp + 8]")
        and find_ins(body, 0x6F215587, "mov", "ecx, dword ptr [edx + 0x50]")
        and find_ins(body, 0x6F21558A, "mov", "dword ptr [eax], ecx"),
    )
    check(
        "A5.返 EAX=&out（out 指针，两支同形）",
        find_ins(body, 0x6F21557D, "mov", "eax, dword ptr [ebp + 8]")
        and find_ins(body, 0x6F215584, "mov", "eax, dword ptr [ebp + 8]"),
    )
    entry = disasm(data, secs, 0x6F1F8F80, 0x28)
    emit("  [TimerGetRemaining 0x6f1f8f80 入口]")
    for t in ins_text(entry):
        emit(f"    {t}")
    check(
        "A6.勘误定谳：0x6f1f8f9a call 0x6f215560（E-0327 D1.2「0x6f215570」勘误候选成立）",
        find_ins(entry, 0x6F1F8F9A, "call", "0x6f215560"),
    )
    o = va2off(secs, 0x6F215570)
    check(
        "A7.0x6f215570=FUN_6f215560 体内中段（test [eax+0x12],1 指令第 2 字节 0x40，非入口）",
        data[o : o + 1] == b"\x40" and 0x6F215560 <= 0x6F215570 <= end,
        f"bytes@0x6f215570={data[o:o+4].hex()}（f6 40 12 01 中段）",
    )
    body_148d0 = disasm(data, secs, 0x6F2148D0, 0x60)
    check(
        "A8.FUN_6f2148d0 暂停支 0x6f214901 call 0x6f215560（jgap 在库对合）",
        find_ins(body_148d0, 0x6F214901, "call", "0x6f215560"),
    )
    emit("")

    # ---------- B CAgentTimerExtended 定谳 ----------
    emit("-- B CTimerWar3 ctor 与 CAgentTimerExtended --")
    ctor = disasm(data, secs, 0x6F20162F, 0xD0)
    emit("  [CTimerWar3 ctor 0x6f20162f 全体]")
    for t in ins_text(ctor):
        emit(f"    {t}")
    check(
        "B1.ctor 终表写站 0x6f20168e mov [edi],0x6f971174（e0292 CTimerWar3 vt 对合）",
        find_ins(ctor, 0x6F20168E, "mov", "dword ptr [edi], 0x6f971174"),
    )
    check(
        "B2.+0x24 内嵌=CAgentTimerExtended vt 0x6f952aa0（非 CAgentTimer 0x6f95254c——jgap 节勘误候选成立）",
        find_ins(ctor, 0x6F2016B2, "mov", "dword ptr [edi + 0x24], 0x6f952aa0")
        and rtti_name(data, secs, 0x6F952AA0) == ".?AVCAgentTimerExtended@@",
        f"RTTI={rtti_name(data, secs, 0x6F952AA0)}",
    )
    check(
        "B3.+0x44/+0x4c 两枚 FloatMini（vt 0x6f96fd80）",
        find_ins(ctor, 0x6F2016BF, "mov", "dword ptr [edi + 0x44], 0x6f96fd80")
        and find_ins(ctor, 0x6F2016CE, "mov", "dword ptr [edi + 0x4c], 0x6f96fd80")
        and rtti_name(data, secs, 0x6F96FD80) == ".?AVFloatMini@@",
        f"RTTI={rtti_name(data, secs, 0x6F96FD80)}",
    )
    check(
        "B4.+0x48/+0x50 初值=[0x6fbb81d4]（全局常量读装）",
        find_ins(ctor, 0x6F2016C6, "mov", "eax, dword ptr [0x6fbb81d4]")
        and find_ins(ctor, 0x6F2016CB, "mov", "dword ptr [edi + 0x48], eax")
        and find_ins(ctor, 0x6F2016D5, "mov", "eax, dword ptr [0x6fbb81d4]")
        and find_ins(ctor, 0x6F2016DA, "mov", "dword ptr [edi + 0x50], eax"),
    )
    check(
        "B5.零域初装 {+0x28,+0x2c,+0x30(node),+0x34}=0 立即数＋{+0x38,+0x40}=eax(xor eax,eax) 寄存器零",
        find_ins(ctor, 0x6F201694, "mov", "dword ptr [edi + 0x28], 0")
        and find_ins(ctor, 0x6F20169B, "mov", "dword ptr [edi + 0x2c], 0")
        and find_ins(ctor, 0x6F2016A4, "mov", "dword ptr [edi + 0x30], 0")
        and find_ins(ctor, 0x6F2016AB, "mov", "dword ptr [edi + 0x34], 0")
        and find_ins(ctor, 0x6F2016A2, "xor", "eax, eax")
        and find_ins(ctor, 0x6F2016B9, "mov", "dword ptr [edi + 0x38], eax")
        and find_ins(ctor, 0x6F2016BC, "mov", "dword ptr [edi + 0x40], eax"),
    )
    def words_at(va, n):
        o = va2off(secs, va)
        return struct.unpack_from(f"<{n}I", data, o)
    ext = words_at(0x6F952AA0, 13)
    base_vt = words_at(0x6F95254C, 24)
    emit(f"  CAgentTimerExtended vt 0x6f952aa0 槽0..12: {[hex(x) for x in ext]}")
    check(
        "B6.Extended 槽4/6/7/2/3=0x6f0433f0/0x6f043900/0x6f043460/0x6f0430d0/0x6f043b70",
        ext[4] == 0x6F0433F0 and ext[6] == 0x6F043900 and ext[7] == 0x6F043460 and ext[2] == 0x6F0430D0 and ext[3] == 0x6F043B70,
    )
    check(
        "B7.jgap 所读 CAgentTimer 基表槽4/6=0x6f0433c0/0x6f0438c0（在库对合，非 Extended 表）",
        base_vt[4] == 0x6F0433C0 and base_vt[6] == 0x6F0438C0,
    )
    s6e = disasm(data, secs, 0x6F043900, 0xD0)
    emit("  [CAgentTimerExtended slot6 0x6f043900 remaining getter]")
    for t in ins_text(s6e):
        emit(f"    {t}")
    check(
        "B8.Extended slot6：word[ecx+0x14]==0 → 0x6f0439ba call 0x6f0438c0（尾臂直调 CAgentTimer 版）",
        find_ins(s6e, 0x6F043921, "cmp", "word ptr [edi + 0x14], 0")
        and find_ins(s6e, 0x6F043926, "jbe", "0x6f0439b7")
        and find_ins(s6e, 0x6F0439BA, "call", "0x6f0438c0"),
    )
    check(
        "B9.Extended slot6 主臂同读形核心：node=[edi+0xc]、due=[node+4]、时间源=[node+0xc]+0x40",
        find_ins(s6e, 0x6F043968, "mov", "edx, dword ptr [edi + 0xc]")
        and find_ins(s6e, 0x6F04396E, "mov", "eax, dword ptr [edx + 0xc]")
        and find_ins(s6e, 0x6F043971, "add", "edx, 4"),
    )
    check(
        "B9b.主臂分层读 *(node+0xc)+0x40（add eax, 0x40 @0x6f043974）",
        find_ins(s6e, 0x6F043974, "add", "eax, 0x40"),
    )
    s4e = disasm(data, secs, 0x6F0433F0, 0x70)
    check(
        "B10.Extended slot4：word==0 → 0x6f04344c call 0x6f0433c0（尾臂转发）",
        find_ins(s4e, 0x6F04340D, "movzx", "edx, word ptr [ecx + 0x14]")
        and find_ins(s4e, 0x6F043414, "je", "0x6f043448")
        and find_ins(s4e, 0x6F04344C, "call", "0x6f0433c0"),
    )
    check(
        "B11.ctor [edi+0x38]=eax(0) → word[+0x14]==0 构造后成立 → JGAP-EV 读形域成立面（0x6f2016b9）",
        find_ins(ctor, 0x6F2016B9, "mov", "dword ptr [edi + 0x38], eax"),
    )
    emit("")

    # ---------- C ②时间源装配 ----------
    emit("-- C ②时间源=族管理器单例；装配链与写站 --")
    reg = disasm(data, secs, 0x6F0430D0, 0x190)
    emit("  [CAgentTimerExtended vt 槽2 0x6f0430d0 注册体（前段）]")
    for t in ins_text(reg[:40]):
        emit(f"    {t}")
    check(
        "C1.注册体首读 esi=[0x6fbb82bc]（族管理器单例，e0231 xrefs 233 站对合）",
        find_ins(reg, 0x6F0430D7, "mov", "esi, dword ptr [0x6fbb82bc]"),
    )
    check(
        "C2.档位读 [esi+0x44]/[esi+0x40]（分层/常规当前时刻两档）",
        find_ins(reg, 0x6F043102, "mov", "eax, dword ptr [esi + 0x44]")
        and find_ins(reg, 0x6F043107, "mov", "eax, dword ptr [esi + 0x40]"),
    )
    check(
        "C3.层数=trunc(timeout) idiv trunc([0x6fbb8324]) → word[ebx+0x14]",
        find_ins(reg, 0x6F043115, "mov", "ecx, 0x6fbb8324")
        and find_ins(reg, 0x6F043126, "idiv", "ecx")
        and find_ins(reg, 0x6F043133, "mov", "word ptr [ebx + 0x14], ax"),
    )
    alloc = disasm(data, secs, 0x6F043670, 0x90)
    emit("  [节点装配核 FUN_6f043670 全体]")
    for t in ins_text(alloc):
        emit(f"    {t}")
    check(
        "C4.自由链 [edi+0x38] pop / FUN_6f04d150 分配；[edi+0x3c] 计数++",
        find_ins(alloc, 0x6F043677, "mov", "edx, dword ptr [edi + 0x38]")
        and find_ins(alloc, 0x6F043689, "call", "0x6f04d150")
        and find_ins(alloc, 0x6F043697, "inc", "dword ptr [edi + 0x3c]"),
    )
    check(
        "C5.★node+0xc←族管理器（mov [esi+0xc], edi @0x6f0436c7＝时间源指针装配写站）",
        find_ins(alloc, 0x6F0436C7, "mov", "dword ptr [esi + 0xc], edi"),
    )
    check(
        "C6.node+4=*[ebp+0x14]（due，覆盖初装 [0x6fbb81d4]）；node+8=[ebp+0x10]（timeout）",
        find_ins(alloc, 0x6F0436A3, "mov", "eax, dword ptr [0x6fbb81d4]")
        and find_ins(alloc, 0x6F0436D0, "mov", "ecx, dword ptr [ebp + 0x14]")
        and find_ins(alloc, 0x6F0436D5, "mov", "dword ptr [esi + 4], ecx")
        and find_ins(alloc, 0x6F0436AE, "mov", "dword ptr [esi + 8], eax"),
    )
    check(
        "C7.node+0x10=0x20000（bit16 在队）；+0x14=序号；+0x18=回调对象([ebp+8])；+0x1c=*[ebp+0xc]",
        find_ins(alloc, 0x6F0436DB, "mov", "dword ptr [esi + 0x10], 0x20000")
        and find_ins(alloc, 0x6F0436B4, "mov", "dword ptr [esi + 0x14], eax")
        and find_ins(alloc, 0x6F0436BA, "mov", "dword ptr [esi + 0x18], eax")
        and find_ins(alloc, 0x6F0436CD, "mov", "dword ptr [esi + 0x1c], ecx"),
    )
    check(
        "C8.尾=入堆 FUN_6f032650（this=[edi+4] 族堆容器，栈参=node）",
        find_ins(alloc, 0x6F0436D8, "lea", "ecx, [edi + 4]")
        and find_ins(alloc, 0x6F0436E2, "call", "0x6f032650"),
    )
    start = disasm(data, secs, 0x6F22C070, 0x50)
    check(
        "C9.链①TimerStart 步④ 0x6f22c0b3 call 0x6f0437e0（ecx=[edi+0x24] Extended）",
        find_ins(start, 0x6F22C0A9, "lea", "ecx, [edi + 0x24]")
        and find_ins(start, 0x6F22C0B3, "call", "0x6f0437e0"),
    )
    shell = disasm(data, secs, 0x6F0437E0, 0xE0)
    check(
        "C10.链②FUN_6f0437e0=引用计数壳，真注册=间接 call [eax+8]（Extended vt 槽2）@0x6f043865",
        find_ins(shell, 0x6F043865, "call", "dword ptr [eax + 8]"),
    )
    check(
        "C11.链③node 写回 [ebx+0xc]（=CTimerWar3+0x30）两臂 0x6f0431a4/0x6f0431f7",
        find_ins(reg, 0x6F0431A4, "mov", "dword ptr [ebx + 0xc], eax")
        and find_ins(reg, 0x6F0431F7, "mov", "dword ptr [ebx + 0xc], eax"),
    )
    step = disasm(data, secs, 0x6F036E70, 0xB0)
    emit("  [族1 步进体 FUN_6f036e70 全体]")
    for t in ins_text(step):
        emit(f"    {t}")
    check(
        "C12.暂停门 byte[族+0x4c]&1 → 零推进零 fire ret 1",
        find_ins(step, 0x6F036E79, "test", "byte ptr [esi + 0x4c], 1")
        and find_ins(step, 0x6F036F05, "mov", "eax, 1"),
    )
    check(
        "C13.★族+0x40 写站双枚：0x6f036ee7=[值源推进后/fire 前]、0x6f036efb=尾推（事实J 字节级复核吻合）",
        find_ins(step, 0x6F036EE7, "mov", "dword ptr [esi + 0x40], eax")
        and find_ins(step, 0x6F036EFB, "mov", "dword ptr [esi + 0x40], eax"),
    )
    check(
        "C14.值源读 [esi+0x48] 与族对调用 FUN_6f035100/FUN_6f034f90（事实J 族对对合）",
        find_ins(step, 0x6F036E91, "movss", "xmm0, dword ptr [esi + 0x48]")
        and find_ins(step, 0x6F036EEA, "call", "0x6f035100")
        and find_ins(step, 0x6F036EF1, "call", "0x6f034f90"),
    )
    emit("  [CRT 初始化 thunk 窗]")
    for va, note in ((0x6F001A30, "0x6fbb81d4"), (0x6F002120, "0x6fbb8324")):
        o = va2off(secs, va)
        emit(f"    0x{va:x} ({note}): {data[o:o+12].hex()}")
    o324 = va2off(secs, 0x6F002120)
    od4 = va2off(secs, 0x6F001A30)
    check(
        "C15.0x6fbb8324=120.0f（thunk mov edx,0x78; mov ecx,0x6fbb8324; jmp → FUN_6f053b90）",
        data[o324 : o324 + 10] == bytes.fromhex("ba78000000") + b"\xb9" + struct.pack("<I", 0x6FBB8324),
        data[o324 : o324 + 10].hex(),
    )
    check(
        "C16.0x6fbb81d4=0.0f 恒常量（thunk xor edx,edx 明写 0 → FUN_6f053b90；33 d2 形编码）",
        data[od4 : od4 + 7] == b"\x33\xd2" + b"\xb9" + struct.pack("<I", 0x6FBB81D4),
        data[od4 : od4 + 7].hex(),
    )
    hits_d4 = scan_imm(data, secs, 0x6FBB81D4)
    wr_d4 = [h for h in hits_d4 if h[1] == "mov" and h[2] == "dst-disp"]
    hits_324 = scan_imm(data, secs, 0x6FBB8324)
    wr_324 = [h for h in hits_324 if h[1] == "mov" and h[2] == "dst-disp"]
    check(
        "C17.两常量 .text disp32 写站=0（45/4 接触站全读）＋落 .data BSS 零初始化窗",
        len(wr_d4) == 0 and len(wr_324) == 0,
        f"写站 d4={len(wr_d4)} 324={len(wr_324)}；接触站 d4={len(hits_d4)} 324={len(hits_324)}",
    )
    for row in bss_report(secs):
        emit(f"    落节: {row[0]} in {row[1]} = {row[2]} ({row[3]})")
    emit("")

    # ---------- D ③未启动真值 ----------
    emit("-- D ③未启动定时器真值（静态面；位级执行见 emu 探针）--")
    check(
        "D1.未启动=node==0（ctor +0x30=0）→ FUN_6f215560 暂停支 *out=[+0x50]=[0x6fbb81d4]=0.0f",
        find_ins(ctor, 0x6F2016A4, "mov", "dword ptr [edi + 0x30], 0")
        and find_ins(body, 0x6F21558A, "mov", "dword ptr [eax], ecx"),
    )
    check(
        "D2.TimerGetElapsed 暂停支=timeout−remaining=0.0f−0.0f=0.0f（软减 0x6f0528b0，jgap 在库）",
        find_ins(body_148d0, 0x6F214911, "mov", "eax, dword ptr [esi + 0x48]")
        and find_ins(body_148d0, 0x6F21491B, "call", "0x6f0528b0"),
    )
    to = disasm(data, secs, 0x6F216120, 0x40)
    emit("  [TimerGetTimeout 0x6f1f8fb0 被调 0x6f216120]")
    for t in ins_text(to):
        emit(f"    {t}")
    check(
        "D3.TimerGetTimeout 读形=[+0x48]（jgap/e0327 D1 在库对合；未启动=0.0f）",
        any("[ecx + 0x48]" in o or "[esi + 0x48]" in o for a, sz, m, o in to) or "0x48" in " ".join(o for a, sz, m, o in to),
        "; ".join(f"0x{a:x}: {m} {o}" for a, sz, m, o in to[:6]),
    )
    check(
        "D4.FloatMini 落位：+0x4c 统计对象 vt 槽0 被 PauseTimer 核调（e0269 补记十勘正＝(&remaining,1)）",
        find_ins(disasm(data, secs, 0x6F2227F0, 0x30), 0x6F222809, "call", "dword ptr [edx]"),
    )
    emit("")

    # ---------- E 关联面 ----------
    emit("-- E 关联面（本窗连带发现）--")
    fire = disasm(data, secs, 0x6F043B70, 0x1A0)
    check(
        "E1.Extended 槽3 fire 体写 [0x6fb59828]=到期值(node+0x1c)/[0x6fb59830]=Extended @0x6f043c20/25（当前到期定时器全局登记写站）",
        find_ins(fire, 0x6F043C20, "mov", "dword ptr [0x6fb59828], eax")
        and find_ins(fire, 0x6F043C25, "mov", "dword ptr [0x6fb59830], edi"),
    )
    check(
        "E2.长时分层臂 word[+0x16]-- 延展（FUN_6f043260 重挂，[edi+0xc]=新节点）",
        find_ins(fire, 0x6F043BCB, "add", "word ptr [edi + 0x16], si")
        and find_ins(fire, 0x6F043C04, "call", "0x6f043260"),
    )
    q = disasm(data, secs, 0x6F1E5D70, 0x20)
    check(
        "E3.FUN_6f1e5d70=ctx+FUN_6f26b670(5) 会话槽5 读（在库对合；不读 0x6fb59828/30——读方沿留）",
        find_ins(q, 0x6F1E5D7B, "push", "5") and find_ins(q, 0x6F1E5D7F, "call", "0x6f26b670"),
    )
    emit("")

    # ---------- 定谳 ----------
    emit("    定谳：")
    emit("      ① FUN_6f215560=CTimerWar3 通用 remaining 读面（thiscall ECX、栈参=&out、ret 4、返 EAX=&out）：")
    emit("         运行支（node≠0∧[node+0x12]bit0==0）转发 [this+0x24] CAgentTimerExtended vt+0x18（slot6=0x6f043900）；")
    emit("         暂停/未启动支 *out=[this+0x50] 单条 dword 直拷（零算术零钳零位转换）。")
    emit("         消费：TimerGetElapsed 暂停支=[+0x48]−*out（软减）；TimerGetRemaining 实调 0x6f215560；")
    emit("         PauseTimer 核以 *out 交 [+0x4c] FloatMini vt 槽0 记录。")
    emit("      ② 时间源结构=族管理器单例 [0x6fbb82bc]（事实J 族对象）：slot6 读形 [node+4]−[*(node+0xc)+0x40]")
    emit("         即 due−族+0x40 当前时刻。装配=TimerStart 每次调用即装配（非创建时）：TimerStart→FUN_6f22c070")
    emit("         步④→FUN_6f0437e0 壳→Extended vt 槽2 0x6f0430d0（读族+0x40/+0x44 档当前时刻、层数=trunc(timeout)/120）")
    emit("         →FUN_6f043670 节点装配核（node+0xc←族管理器 @0x6f0436c7、+4=due、+8=timeout、+0x10=0x20000、")
    emit("         +0x14=序号、+0x18=Extended 回调、+0x1c=到期值）→node 写回 [CTimerWar3+0x30]。族+0x40 写方=")
    emit("         族1 步进体 FUN_6f036e70 双站（0x6f036ee7=[族+0x48] 值源推进/0x6f036efb 尾推）；暂停位 byte[族+0x4c]&1")
    emit("         →零推进零 fire。0x6fbb8324=120.0f 分层档位（CRT thunk）；0x6fbb81d4=0.0f 恒常量（BSS+thunk+零写站三证）。")
    emit("      ③ 未启动定时器（TimerStart 未调，node==0）：TimerGetRemaining=[+0x50]=0.0f、TimerGetElapsed=")
    emit("         0.0f−0.0f=0.0f、TimerGetTimeout=[+0x48]=0.0f——三读数全 0.0f（位级 0x00000000，emu 对拍锁死）。")
    emit("         产品 TIMER-ELAPSED-W「零态记录承载」＝引擎真值复刻，非近似。")
    emit("      勘误三则：E-0327 D1.2「0x6f215570」=FUN_6f215560 体内中段非入口；JGAP-EV 节 CTimerWar3+0x24")
    emit("         内嵌类=CAgentTimerExtended（vt 0x6f952aa0）非 CAgentTimer（0x6f95254c），运行支 getter=Extended 版")
    emit("         0x6f0433f0/0x6f043900（word[+0x38]==0 ctor 初装域尾臂直调 CAgentTimer 版=JGAP 读形成立面）；")
    emit("         E-0269 补记十「队列/节点提取」读法勘正=出参 remaining 值、返回 &out 指针（PauseTimer 核实参=&n 非 node）。")
    emit("      沿留：Extended 分层钟臂（word[+0x38]≠0，0x6fbb8324=120.0f 档位+FUN_6f053b90/527e0/529d0 组合链）")
    emit("         位级未标定；0x6fb59828/0x6fb59830 读方（GetExpiredTimer 非槽5 通道）；Extended slot2 尾订阅段")
    emit("         （FUN_6f038ad0+源对象链）；FUN_6f043670 第2参（&timeout 组合槽）→node+0x1c 语义；FloatMini 类全形。")

    fails = [n for n, ok in CHECKS if not ok]
    total = len(CHECKS)
    passed = total - len(fails)
    emit("")
    emit(f"── 断言：{passed}/{total} PASS" + (f"；FAIL: {fails}" if fails else " ──"))

    if fails:
        print("\n".join(EMIT_LINES))
        print(f"FAIL={len(fails)}")
        return 1
    return 0


def write_or_check(mode):
    path = SUMMARY_REL
    code = main()
    if code != 0:
        return code
    blob = "\n".join(EMIT_LINES) + "\n"
    if mode == "--write":
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(blob)
        print(f"written {path} ({len(blob.encode('utf-8'))} bytes) sha256={hashlib.sha256(blob.encode('utf-8')).hexdigest()}")
        return 0
    # --check
    want = hashlib.sha256(blob.encode("utf-8")).hexdigest()
    try:
        disk = open(path, "rb").read().decode("utf-8")
    except FileNotFoundError:
        print(f"CHECK FAIL: {path} 不存在（先 --write）")
        return 1
    same = disk == blob
    print(f"check {path}: {'OK' if same else 'MISMATCH'} sha256={want}")
    if not same:
        d = disk.encode("utf-8")
        b = blob.encode("utf-8")
        print(f"  disk={len(d)}B/{hashlib.sha256(d).hexdigest()[:16]}…  built={len(b)}B/{want[:16]}…")
        return 1
    return 0


if __name__ == "__main__":
    arg = sys.argv[1] if len(sys.argv) > 1 else ""
    if arg == "--write":
        sys.exit(write_or_check("--write"))
    elif arg == "--check":
        sys.exit(write_or_check("--check"))
    else:
        code = main()
        sys.exit(code)
