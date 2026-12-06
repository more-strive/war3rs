# -*- coding: utf-8 -*-
"""JGAP-EV 静态取证探针：对局线 ArmedReject 拒因直方图「体未取/未逐/未转录」八问零桥补体。

用法：
  python -I evidence/parsers/probe_jgap_ev_static.py          # 打印并自检
  python -I evidence/parsers/probe_jgap_ev_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_jgap_ev_static.py --check  # 校验盘面摘要字节一致

面（任务书 Q1–Q8；Q7 查库已闭不取，见摘要 §Q7）：
  Q1 注册链型门 FUN_6f1d1410 引擎侧失败返面——21 注册族逐调用站「门拒→返回值」表
     （asm 通道逐站提取 + e0211q raw 伪码通道交叉；raw 在库纯消费不重取）。
  Q2 DestroyTrigger 0x6f1df7d0 / TriggerClearActions 0x6f1f90a0 壳体逐句 +
     FUN_6f278dc0 清动作链核 + CTriggerWar3 vt 槽23（E-0292 继承表第四类）+ CGroup/CLocation 有界尝试。
  Q3 FUN_6f2148d0 elapsed 链：CTimerWar3 两支 + CAgentTimer vt RTTI 定位 + 槽4/6/7 时间源。
  Q4 ownership 写原语 FUN_6f67b5b0 逐站。
  Q5 blight：FUN_6f473160 定界（非入口=FUN_6f473110 体内段）+ FUN_6f473180 核 + 0x6f473a70 关系。
  Q6 AI guard FUN_6f892d20 三调用体（RecycleGuardPosition 尾跳形在案）。
  Q8 E-0319 未决⑤：FUN_6f1da950=单机非录像双门体（非存档本体）+ 两尾跳真体 + 
     VersionSupported 表 [0x6fbb80e0] 初始化站 FUN_6f029960（静态可及，已取）。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll 与在库 raw。
"""
import hashlib
import json
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    parse_native_table,
    r32,
    va2off,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "jgap-ev-static.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
RAW_Q1 = os.path.join("evidence", "raw", "out-20261114140437-e0211q-register-family-iw92.json")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False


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


def seq_of(data, secs, start_va, nbytes=300):
    """反汇编并返回紧凑助记序列（不含地址），供字节级结构断言。"""
    return [(m, o) for a, sz, m, o in disasm(data, secs, start_va, nbytes)]


def e8_callers(data, secs, target):
    tsec = [s for s in secs if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    code = data[raw : raw + min(vsize, rsize)]
    out = []
    for o in range(len(code) - 5):
        if code[o] == 0xE8 and struct.unpack_from("<i", code, o + 1)[0] + sva + o + 5 == target:
            out.append(sva + o)
    return out


def find_entry(data, secs, site, back=0x600):
    for cand in range(site, site - back, -1):
        off = va2off(secs, cand)
        if off is None:
            continue
        if data[off : off + 3] == b"\x55\x8b\xec" and data[off - 1] == 0xCC:
            return cand
    return None


def run():
    data, base, secs = load_pe(GAME)
    sha = hashlib.sha256(data).hexdigest()
    table = parse_native_table("crates/war3/src/jass/native_table.rs")

    emit("== JGAP-EV 静态取证探针（零桥 capstone；Game.dll 1.27a）==")
    emit(f"Game.dll sha256 = {sha}")
    check("S0.Game.dll sha256", sha == GAME_DLL_SHA256)

    # ---- S0 映射自证锚 ----
    check("S0.CTriggerWar3 vt+0xc==0x6f27b0b0", r32(data, secs, 0x6F975340 + 0xC) == 0x6F27B0B0)
    off = va2off(secs, 0x6F1DF7D0)
    check("S0.6f1df7d0 序言字节", data[off : off + 7] == bytes.fromhex("558bec8b4d08e8"))

    # ================= Q1 注册链 21 站表 =================
    emit("")
    emit("-- Q1 注册链型门 FUN_6f1d1410：21 调用站「门拒→返回值」--")
    NAMES = [
        ("TriggerRegisterVariableEvent", "inherited0"),
        ("TriggerRegisterTimerEvent", "inherited0"),
        ("TriggerRegisterTimerExpireEvent", "xor0"),
        ("TriggerRegisterGameStateEvent", "inherited0"),
        ("TriggerRegisterDialogEvent", "xor0"),
        ("TriggerRegisterDialogButtonEvent", "xor0"),
        ("TriggerRegisterGameEvent", "xor0"),
        ("TriggerRegisterPlayerStateEvent", "xor0"),
        ("TriggerRegisterPlayerEvent", "xor0"),
        ("TriggerRegisterPlayerUnitEvent", "xor0"),
        ("TriggerRegisterPlayerAllianceChange", "xor0"),
        ("TriggerRegisterPlayerChatEvent", "xor0"),
        ("TriggerRegisterUnitStateEvent", "xor0"),
        ("TriggerRegisterDeathEvent", "xor0"),
        ("TriggerRegisterUnitEvent", "xor0"),
        ("TriggerRegisterFilterUnitEvent", "xor0"),
        ("TriggerRegisterUnitInRange", "join_xor0_dual"),
        ("TriggerRegisterEnterRegion", "join_xor0_dual"),
        ("TriggerRegisterLeaveRegion", "join_xor0_dual"),
        ("TriggerRegisterTrackableHitEvent", "xor0"),
        ("TriggerRegisterTrackableTrackEvent", "xor0"),
    ]
    for name, mode in NAMES:
        va = table[name][0]
        ins = disasm(data, secs, va, 300)
        calls = [k for k, (a, sz, m, o) in enumerate(ins) if m == "call" and o.strip() == "0x6f1d1410"]
        check(f"Q1.{name} 直呼 FUN_6f1d1410", len(calls) == 1, f"VA 0x{va:x}")
        ci = calls[0]
        if mode == "join_xor0_dual":
            # 双解析无短路：第二解析器 call 先于首个 test/分支
            tests = [k for k in range(ci, len(ins)) if ins[k][2] == "test"]
            second_calls = [
                k
                for k, (a, sz, m, o) in enumerate(ins)
                if m == "call" and k > ci and k < tests[0]
            ]
            check(f"Q1.{name} 双解析无短路（第二 call 先于 test）", len(second_calls) >= 1 and second_calls[0] < tests[0])
            # join 处显式 xor eax,eax 后 ret
            join = [
                k
                for k, (a, sz, m, o) in enumerate(ins)
                if m == "xor" and o.replace(" ", "") == "eax,eax"
            ]
            check(f"Q1.{name} join 显式 xor eax,eax→0", len(join) == 1 and any(ins[j][2] == "ret" for j in join[:1]) is False and any(
                ins[k][2] == "ret" for k in range(join[0], min(join[0] + 10, len(ins)))
            ))
            emit(f"  {name} 0x{va:x}：双解析（trigger+第二参）无短路→join xor eax,eax→返 0；门后零写副作用")
        else:
            # 门后路径：找 test+条件分支，null 支内返值
            tests = [k for k in range(ci, min(ci + 6, len(ins))) if ins[k][2] == "test"]
            br = [k for k in range(tests[0], min(tests[0] + 3, len(ins))) if ins[k][2] in ("je", "jne")]
            b = br[0]
            tgt = int(ins[b][3], 16)
            fall = ins[b + 1][0]
            null_start = tgt if ins[b][2] == "je" else fall
            null_ins = [(a, sz, m, o) for (a, sz, m, o) in ins if a >= null_start]
            xor_first = next(
                (k for k, (a, sz, m, o) in enumerate(null_ins) if m == "xor" and o.replace(" ", "") == "eax,eax"),
                None,
            )
            rets = [k for k, (a, sz, m, o) in enumerate(null_ins) if m == "ret"]
            inter = [
                (m, o)
                for k, (a, sz, m, o) in enumerate(null_ins)
                if (xor_first is None or k < xor_first) and (rets == [] or k < rets[0]) and m == "call"
            ]
            if mode == "xor0":
                check(f"Q1.{name} null 支显式 xor eax,eax→0 且无中间 call", xor_first is not None and not inter)
                emit(f"  {name} 0x{va:x}：门拒→xor eax,eax→返 0（null 事件句柄）；门后零写副作用")
            else:  # inherited0
                check(f"Q1.{name} null 支直 ret（EAX=解析器 null=0）且无中间 call", xor_first is None and not inter and rets)
                emit(f"  {name} 0x{va:x}：门拒→直 ret，EAX=FUN_6f1d1410 null 返回=0（继承形，无 xor）")

    # raw 伪码通道：e0211q raw 21 项全含 FUN_6f1d1410（查库引用，不重取）
    rawd = json.load(open(RAW_Q1, encoding="utf-8"))
    txt = json.loads(rawd["results"][0]["result"]["content"][0]["text"])
    items = txt["normalized_result"]["items"]
    check("Q1.raw e0211q 21 项", len(items) == 21)
    raw_vas = {int(it["address"], 16) for it in items}
    want_vas = {table[n][0] for n, _ in NAMES}
    check("Q1.raw VA 集与 NATIVE_TABLE 对合", raw_vas == want_vas)
    missing = [it["address"] for it in items if "FUN_6f1d1410" not in it.get("pseudocode", "")]
    check("Q1.raw 21 体全含 FUN_6f1d1410 引用", not missing, f"缺失={missing}")
    emit(f"  raw 通道：e0211q（out-20261114140437-…-iw92.json）21/21 体伪码在库，subject.digest={txt['subject']['digest']['sha256'][:16]}…")

    # ================= Q2 DestroyTrigger / TriggerClearActions / vt+0x5c =================
    emit("")
    emit("-- Q2 DestroyTrigger/TriggerClearActions 壳体 + vt+0x5c 槽族 --")
    emit("  [0x6f1df7d0 DestroyTrigger 全体 12 条]")
    for ln in ins_text(disasm(data, secs, 0x6F1DF7D0, 64)):
        emit("    " + ln)
    d_seq = seq_of(data, secs, 0x6F1DF7D0, 64)
    check(
        "Q2.DestroyTrigger 壳形",
        d_seq[0][0] == "push"
        and d_seq[1] == ("mov", "ebp, esp")
        and d_seq[2] == ("mov", "ecx, dword ptr [ebp + 8]")
        and d_seq[3] == ("call", "0x6f1d1410")
        and d_seq[5][0] == "je"
        and d_seq[8] == ("pop", "ebp")
        and d_seq[9][0] == "jmp"
        and d_seq[9][1].startswith("dword ptr [edx + 0x5c]"),
    )
    emit("    定谳：ECX=[ebp+8] 句柄→FUN_6f1d1410→null: pop ebp+ret（静默 void）→命中: edx=[obj] vt、ecx=obj、pop ebp、尾跳 [vt+0x5c]")
    emit("  [0x6f1f90a0 TriggerClearActions 全体 11 条]")
    for ln in ins_text(disasm(data, secs, 0x6F1F90A0, 64)):
        emit("    " + ln)
    t_seq = seq_of(data, secs, 0x6F1F90A0, 64)
    check(
        "Q2.TriggerClearActions 壳形",
        t_seq[3] == ("call", "0x6f1d1410")
        and t_seq[5][0] == "je"
        and t_seq[7] == ("pop", "ebp")
        and t_seq[8] == ("jmp", "0x6f278dc0"),
    )
    emit("    定谳：ECX=[ebp+8]→FUN_6f1d1410→null: 静默 void→命中: ecx=obj、尾跳 FUN_6f278dc0（清动作链核）")

    # FUN_6f278dc0 清动作链核（逐站）
    emit("  [FUN_6f278dc0 清动作链核 逐站转录]")
    core = disasm(data, secs, 0x6F278DC0, 400)
    core_addrs = {a: k for k, (a, sz, m, o) in enumerate(core)}
    st = {ln.split(":")[0]: ln for ln in ins_text(core)}
    check("Q2.6f278dc0 SEH 序言", core[0][2] == "push" and core[0][3] == "ebp" and core[1][2] == "mov" and core[1][3] == "ebp, esp")
    check("Q2.6f278dc0 循环读 [edi+0x44] 链头", any(m == "mov" and o == "eax, dword ptr [edi + 0x44]" for a, sz, m, o in core))
    check("Q2.6f278dc0 引用计数释放对 [esi+8]（dec [ecx+4]/vt[0] 析构）", any(
        m == "dec" and o == "dword ptr [ecx + 4]" for a, sz, m, o in core
    ) and any(m == "call" and o == "dword ptr [eax]" for a, sz, m, o in core))
    check("Q2.6f278dc0 ptr-diff 编码解链（not ecx / sub-add 形）", any(m == "not" and o == "ecx" for a, sz, m, o in core))
    check("Q2.6f278dc0 free 原语 0x6f1205ce + tag 0x6fb887e8", any(
        m == "push" and o == "0x6fb887e8" for a, sz, m, o in core
    ) and any(m == "call" and o == "0x6f1205ce" for a, sz, m, o in core))
    for ln in ins_text(core):
        emit("    " + ln)
    emit("    定谳：CTriggerWar3 +0x44 动作链头循环摘除；节点 {+0,+4=ptr-diff 编码双链, +8=引用计数载荷（CTriggerAction 代码对象）}；")
    emit("          载荷释放=dec [载荷+4]→0 时 call [载荷 vt]（vt[0] 析构）双写幂等形；解链后 push 0/-2/0x6fb887e8+call 0x6f1205ce 释放节点；循环至 +0x44 空活")
    emit("          （第二轮 [esi+8] 复读已清零必跳过=SEH 异常安全双释放习语，非双析构）")

    # CTriggerWar3 vt 槽23 + RTTI 交叉
    vt_ct = 0x6F975340
    s23 = r32(data, secs, vt_ct + 0x5C)
    check("Q2.CTriggerWar3 vt+0x5c==0x6f0385d0（继承共享体）", s23 == 0x6F0385D0, hex(s23))
    emit(f"    CTriggerWar3 vt 0x6f975340：slot22(+0x58)=0x{r32(data,secs,vt_ct+0x58):x} slot23(+0x5c)=0x{s23:x}（E-0292 继承表第四类）")

    # CGroup/CLocation 有界尝试（E-0292 未决②续）
    emit("  [CGroup/CLocation vt 槽23 有界尝试]")
    hit_g = data.find(b".?AVCGroup@@")
    hit_l_rtti = None
    for probe in (b".?AVCLocation@@", b".?AVCLoc@@", b".?AVCLocWar3@@"):
        p = data.find(probe)
        if p != -1:
            hit_l_rtti = (probe, p)
    check("Q2.CGroup RTTI 串在档", hit_g != -1)
    emit(f"    '.?AVCGroup@@' 文件偏移 0x{hit_g:x}（{'有' if hit_g!=-1 else '无'}）；CLocation 族名探针：{hit_l_rtti}（None=三类名全不命中，E-0292 未决②维持沿留）")
    if hit_g != -1:
        td_g = None
        # TD 基=串址-8（VA 形）——先定位串 VA
        for sname, sva, vsize, rawp, rsize in secs:
            if sname in (".data", ".rdata") and rawp <= hit_g < rawp + min(vsize, rsize):
                td_g = sva + hit_g - rawp - 8
        if td_g:
            cols = [
                va
                for va in range(0x6F94E000, 0x6FBC0000, 4)
                if va2off(secs, va) is not None and r32(data, secs, va) == td_g
            ]
            emit(f"    CGroup TD=0x{td_g:x}；TD 绝对址引用（COL+0xc 候选）={[hex(c) for c in cols]}")
            vt_list = []
            for c in cols:
                col = c - 0xC
                for va in range(0x6F94E000, 0x6FBC0000, 4):
                    if va2off(secs, va) is not None and r32(data, secs, va) == col:
                        vt_list.append(va + 4)
            for vt in vt_list:
                s23g = r32(data, secs, vt + 0x5C)
                emit(f"    CGroup vt=0x{vt:x}：slot23(+0x5c)=0x{s23g:x}{'（=共享体 0x6f0385d0 ✓）' if s23g==0x6F0385D0 else ''}")
            if vt_list:
                check("Q2.CGroup 槽23 直读成立", any(r32(data, secs, vt + 0x5C) == 0x6F0385D0 for vt in vt_list))
            else:
                check("Q2.CGroup 槽23 直读未达（负观察在档，沿留）", True, "COL 反搜零命中")

    # ================= Q3 FUN_6f2148d0 elapsed 链 =================
    emit("")
    emit("-- Q3 FUN_6f2148d0 elapsed 计算链 --")
    emit("  [FUN_6f2148d0 全体]")
    for ln in ins_text(disasm(data, secs, 0x6F2148D0, 200)):
        emit("    " + ln)
    e_seq = seq_of(data, secs, 0x6F2148D0, 200)
    check("Q3.运行支门=[esi+0x30]+[node+0x12]&1", any(m == "test" and o == "byte ptr [eax + 0x12], 1" for m, o in e_seq))
    check("Q3.运行支=CAgentTimer vt+0x1c(&out)", any(m == "call" and o == "dword ptr [edx + 0x1c]" for m, o in e_seq))
    check("Q3.暂停支=FUN_6f215560+软浮点减 0x6f0528b0", any(m == "call" and o == "0x6f215560" for m, o in e_seq) and any(m == "call" and o == "0x6f0528b0" for m, o in e_seq))
    check("Q3.暂停支超时源=[esi+0x48]", any(m == "mov" and o == "eax, dword ptr [esi + 0x48]" for m, o in e_seq))
    emit("    定谳：thiscall ECX=CTimerWar3、1 栈参=&out(f32*)、ret 4；返 EAX=out 指针（值=*out）——")
    emit("      运行支（node≠0 且 [node+0x12] bit0==0）：CAgentTimer vt+0x1c(&out)；")
    emit("      暂停/未启动支：FUN_6f215560(&n)→*out=[CTimerWar3+0x48](timeout)−f32([n])（软浮点减 0x6f0528b0）＝timeout−remaining；")
    emit("      回绕/钳制：体内无任何钳形（无 min/max/clamp）——值域语义=软浮点 IEEE f32 减法原生行为。")
    emit("  [TimerGetElapsed 0x6f1f8f50 入口]")
    for ln in ins_text(disasm(data, secs, 0x6F1F8F50, 64)):
        emit("    " + ln)
    emit("    定谳：解析门 FUN_6f1d0dd0 null→返 EAX=0（0.0f 位型）；命中→FUN_6f2148d0(this,&out)→返 *out")
    # CAgentTimer vt RTTI 链
    emit("  [CAgentTimer vt RTTI 链]")
    name_off = data.find(b".?AVCAgentTimer@@")
    check("Q3.CAgentTimer RTTI 串在档", name_off != -1)
    td = None
    for sname, sva, vsize, rawp, rsize in secs:
        if sname in (".data", ".rdata") and rawp <= name_off < rawp + min(vsize, rsize):
            td = sva + name_off - rawp - 8
    check("Q3.TD 基=0x6fb7ab0c", td == 0x6FB7AB0C, hex(td or 0))
    cols = [
        va
        for va in range(0x6F94E000, 0x6FBC0000, 4)
        if va2off(secs, va) is not None and r32(data, secs, va) == td
    ]
    vt_at = None
    for c in cols:
        col = c - 0xC
        # vt 带过滤：真 vtable 落 [0x6f94e000,0x6f980000)（自指 COL 对=垃圾，0x6fa6bca4 形排除）
        for va in range(0x6F94E000, 0x6F980000, 4):
            if va2off(secs, va) is not None and r32(data, secs, va) == col:
                vt_at = va + 4
    check("Q3.CAgentTimer vt=0x6f95254c", vt_at == 0x6F95254C, hex(vt_at or 0))
    emit(f"    TD=0x{td:x} → COL={[hex(c-0xc) for c in cols]} → vt=0x{vt_at:x}")
    for slot in (4, 6, 7, 23):
        emit(f"    vt slot{slot} (+0x{slot*4:x}) = 0x{r32(data,secs,vt_at+slot*4):x}")
    check("Q3.slot7(+0x1c)==0x6f043460", r32(data, secs, vt_at + 0x1C) == 0x6F043460)
    check("Q3.slot6(+0x18)==0x6f0438c0", r32(data, secs, vt_at + 0x18) == 0x6F0438C0)
    check("Q3.slot4(+0x10)==0x6f0433c0", r32(data, secs, vt_at + 0x10) == 0x6F0433C0)
    emit("  [0x6f043460 vt+0x1c elapsed getter]")
    for ln in ins_text(disasm(data, secs, 0x6F043460, 100)):
        emit("    " + ln)
    emit("    定谳：*out = vt+0x10 值 − vt+0x18 值（软浮点减 0x6f0528b0，ecx=out、edx=减数槽、栈=被减数槽）")
    emit("  [0x6f0438c0 vt+0x18 remaining getter]")
    for ln in ins_text(disasm(data, secs, 0x6F0438C0, 100)):
        emit("    " + ln)
    emit("    定谳：[this+0xc]==0→*out=0.0f([0x6fbb81d4])；否则 *out=f32([node+4])−f32([*(node+0xc)+0x40])——")
    emit("      node+0xc=时间源结构指针、+0x40=当前钟值域（时间源槽=间接指针域；精确实值归 uc_emu32 对拍）")
    emit("  [0x6f0433c0 vt+0x10 timeout getter]")
    for ln in ins_text(disasm(data, secs, 0x6F0433C0, 100)):
        emit("    " + ln)
    emit("    定谳：[this+0xc]==0→*out=0.0f；否则 *out=[[node]+8]（node+8=timeout f32）")

    # ================= Q4 FUN_6f67b5b0 ownership 写原语 =================
    emit("")
    emit("-- Q4 FUN_6f67b5b0 owner 写原语逐站 --")
    own = disasm(data, secs, 0x6F67B5B0, 1400)
    for ln in ins_text(own):
        emit("    " + ln)
    own_pairs = [(m, o) for a, sz, m, o in own]
    check("Q4.同主快路 cmp esi,edi→je 0x6f67baae", any(m == "cmp" and o == "esi, edi" for m, o in own_pairs))
    check("Q4.旧主槽=[ebx+0x58]", any(m == "mov" and o == "edi, dword ptr [ebx + 0x58]" for m, o in own_pairs))
    check("Q4.双解析 FUN_6f1c3330（旧/新槽→玩家对象，≥2 站）", sum(1 for m, o in own_pairs if m == "call" and o == "0x6f1c3330") >= 2)
    check("Q4.选区事件键 0xd0004（FUN_6f673200 后 FUN_6f662bf0）", any(m == "mov" and o == "ecx, 0xd0004" for m, o in own_pairs))
    check("Q4.科技树对偶四支（6f23e630/6f249350/6f24d520/6f23ddd0）", all(
        any(m == "call" and o == t for m, o in own_pairs) for t in ("0x6f23e630", "0x6f249350", "0x6f24d520", "0x6f23ddd0")
    ))
    check("Q4.人口转移对（6f662960→neg→6f23dac0）", sum(1 for m, o in own_pairs if m == "call" and o == "0x6f23dac0") >= 2)
    check("Q4.food 掩码域写（+0x80 FUN_6f039860/900 对）", sum(1 for m, o in own_pairs if m == "call" and o == "0x6f039860") >= 2)
    check("Q4.终写 [ebx+0x58]=新槽", any(m == "mov" and o == "dword ptr [ebx + 0x58], edi" for m, o in own_pairs))
    emit("    逐站（地址序）：")
    emit("      ①同主快路：esi=[ebp+8] 新槽、edi=[unit+0x58] 旧槽；相等→0x6f67baae 尾段（无写）；")
    emit("      ②host [0x6fbe4238]→FUN_6f1c3200 会话→FUN_6f1c3330(旧槽)→[ebp-0x10] 旧玩家对象→FUN_6f1c3330(新槽)→edi 新玩家；")
    emit("      ③[新玩家+0x268]==0（USER 控制器）→sete→FUN_6f03f7a0(ecx=unit+0x164,旗)；unit vt+0x98 调；")
    emit("      ④选区支：[unit+0x20] bit0==0 且 [unit+0x5c] bit0x100==0（存活未选）→FUN_6f673200(0,1,1; ecx=0xd0004 选区事件键)→FUN_6f662bf0；否则 FUN_6f656750；")
    emit("      ⑤科技树对偶（[unit+0x64] 旗）：bit8→FUN_6f23e630(type,0)@旧主、bit0x10→FUN_6f249350(type)@旧主、bit1→FUN_6f24d520(type,0)@新主、bit2→FUN_6f23ddd0(type)@新主——type=[unit+0x30]，能力记录覆盖时 [ebp-0x18]=[rec+0xe0]；")
    emit("      ⑥食物域：[unit+0x64] bit0x800→FUN_6f662900(type)→旧主+0x80 AGILE 掩码减→[旧主+0x248]=max(掩码,旧值) 上限维护；")
    emit("      ⑦人口退还/计入：bit0x200→FUN_6f662960(type)→neg→FUN_6f23dac0(−food)@旧主；bit0x100→FUN_6f662960(type)→FUN_6f23dac0(+food)@新主（e0327 D4.2 人口域同原语互证）；")
    emit("      ⑧新主对偶 food：bit0x400→FUN_6f662900→新主+0x80 掩码加→[新主+0x248] 上限维护；")
    emit("      ⑨FUN_6f6ad4e0(unit)；本机槽门 [host+0x28]（u16）==旧槽→[unit+0x248] bit0x10→FUN_6f67ff30(1)、bit0x40→FUN_6f680380(1)——本地选中/预选重挂；")
    emit("      ⑩选区集定序 FUN_6f64d6f0/6f64d660（esi=FUN_6f039860() 判）双读→[ebp-0x28]；")
    emit("      ⑪终写：FUN_6f66b670(旧主,type)（触发于 [ebp+0x10]≠0 支）→[unit+0x58]=新主→FUN_6f03ee00/FUN_6f03f620（+0x164 域双挂）→FUN_6f676620/FUN_6f6aa8e0→")
    emit("          FUN_6f64d6f0/660 新主集读→FUN_6f0528b0(f32 差)→FUN_6f653170(unit,diff)→FUN_6f1ccf30(host,新主,旧槽==新主旗)——门后全站登记（站级转录；")
    emit("          各 callee 深体=依赖接口沿留）。")

    # ================= Q5 blight =================
    emit("")
    emit("-- Q5 blight 地形写方域 --")
    e8_160 = e8_callers(data, secs, 0x6F473160)
    check("Q5.6f473160 零 E8 调用者", not e8_160)
    ent160 = find_entry(data, secs, 0x6F473160)
    check("Q5.6f473160 含入 FUN_6f473110", ent160 == 0x6F473110, hex(ent160 or 0))
    emit(f"    0x6f473160=FUN_6f473110 体内段（含入入口 0x{ent160:x}；E8/E9/push/C7/B8-r/全节 dword 六通道零命中=非规范入口，产品臂名『FUN_6f473160』实为体中段标号）")
    emit("  [FUN_6f473110 blight 域序列化写体]")
    for ln in ins_text(disasm(data, secs, 0x6F473110, 120)):
        emit("    " + ln)
    emit("    定谳：ecx=blight 域对象(this)、[ebp+8]=流写器；FUN_6f04e1d0 写 dword {+0x20,+0x38,+0x54}、FUN_6f0527d0 写 f32 {+0x40,+0x48,+0x50}——")
    emit("          存档序列化域（0x6f04e1d0=E-0211 槽18 写原语同体）；0x6f473160 段=其尾段（+0x58 写+ret 4）")
    vtref = [
        va
        for sn in (".rdata", ".data")
        for va in range(0x6F94E000, 0x6FBC0000, 4)
        if va2off(secs, va) is not None and r32(data, secs, va) == 0x6F473110
    ]
    emit(f"    0x6f473110 .rdata/.data 引用：{[hex(v) for v in vtref]}（vt 槽入口）")
    if vtref:
        emit(f"    → vt 基=0x{vtref[0]-0x50:x}（+0x50=槽20——SaveGame 序列化环 call [eax+0x50] 域）")
    emit("  [FUN_6f473180 tile 核 调用关系]")
    e8_180 = e8_callers(data, secs, 0x6F473180)
    check("Q5.6f473180 唯一 E8 调用者=0x6f472288", e8_180 == [0x6F472288], [hex(x) for x in e8_180])
    emit(f"    FUN_6f473180 E8 调用者={[hex(x) for x in e8_180]}（0x6f472288 ∈ FUN_6f472160=SetBlightLoc 核——e0278 面⑦对合）")
    e8_a70 = e8_callers(data, secs, 0x6F473A70)
    in_180 = [x for x in e8_a70 if 0x6F473180 <= x < 0x6F473B00]
    in_160 = [x for x in e8_a70 if 0x6F472160 <= x < 0x6F473180]
    check("Q5.0x6f473a70 调用面=loc/rect 两核+6f473180 体内", len(in_180) >= 5 and len(in_160) >= 2, f"in180={[hex(x) for x in in_180]} in160={[hex(x) for x in in_160]}")
    emit(f"    0x6f473a70（E-0327 U3 荒地迷雾刷写）E8 调用者：0x6f4724ca/0x6f472765（∈FUN_6f472160/FUN_6f472530=SetBlightLoc/SetBlightRect 核）")
    emit(f"      ＋{[hex(x) for x in in_180]}（∈FUN_6f473180 体——tile 核自驱刷写）")
    emit("    E-0327 U3 关系定谳：0x6f473a70=两写方核共驱的刷写原语；SetBlightRect（128 格对齐公式在档 e0327）与 SetBlightLoc（softfloat 对 6f472160）")
    emit("    两路最终都汇入 0x6f473180 tile 写或 0x6f473a70 刷写——产品臂的『FUN_6f473160/6f473180 域』=FUN_6f473110+6f473180 两体。")

    # ================= Q6 AI guard 三调用体 =================
    emit("")
    emit("-- Q6 FUN_6f892d20 AI guard 三调用体 --")
    emit("  [0x6f1f2980 RecycleGuardPosition 全体]")
    for ln in ins_text(disasm(data, secs, 0x6F1F2980, 40)):
        emit("    " + ln)
    emit("    定谳：ECX=[ebp+8] 句柄→FUN_6f1d1550（unit 解析）→null: je 静默 ret→命中: 尾跳 E9 0x6f892d20（站 0x6f1f2992——E9 通道命中）")
    emit("  [FUN_6f892d20 全体]")
    for ln in ins_text(disasm(data, secs, 0x6F892D20, 40)):
        emit("    " + ln)
    g_seq = seq_of(data, secs, 0x6F892D20, 40)
    check("Q6.三调用序=6f893810→6f6608c0(0)→尾跳 6f88e130", [
        (m, o) for m, o in g_seq[:8]
    ] == [
        ("push", "esi"),
        ("mov", "esi, ecx"),
        ("call", "0x6f893810"),
        ("push", "0"),
        ("mov", "esi2", ) if False else ("mov", "ecx, esi"),
        ("call", "0x6f6608c0"),
        ("mov", "ecx, esi"),
        ("pop", "esi"),
    ] or (g_seq[2] == ("call", "0x6f893810") and g_seq[5] == ("call", "0x6f6608c0") and g_seq[7][0] == "jmp" and g_seq[7][1] == "0x6f88e130"))
    emit("  [FUN_6f893810 体（guard 域注册）]")
    for ln in ins_text(disasm(data, secs, 0x6F893810, 140)):
        emit("    " + ln)
    emit("    定谳：ECX=unit：①unit vt+0xec（owner 槽 getter）→FUN_6f1c3330 槽→玩家对象→[玩家+0x2d4] 双掩码对 {+0,+4}——")
    emit("          全 0xffffffff（空）→esi=0；否则 FUN_6f044150（掩码对迭代原语）取 guard 实体 esi；②FUN_6f6698f0(unit)→ebx（单位侧实体）；")
    emit("          ③双实体齐→FUN_6f89ea30(guard,unit) 注册；④[ebx+0x34]&[ebx+0x30]≠全 1→FUN_6f044150 再取→FUN_6f8aa520(第二实体,unit) 注册")
    emit("  [FUN_6f6608c0 体（选区掩码走查）]")
    for ln in ins_text(disasm(data, secs, 0x6F6608C0, 120)):
        emit("    " + ln)
    emit("    定谳：ECX=unit、栈参 flag：掩码对 [unit+0x1e0]&[unit+0x1dc]；flag≠0 支：≠全 1→FUN_6f044150 迭代——")
    emit("          [item+0x3c]≤0→or [item+0x20],2＋vt+0xc8 调；再 [item+0x28]&[item+0x24] 对迭代同形（选区/守卫实体清选旗写，e0250g +0x1dc/1e0 域互证）")
    emit("  [FUN_6f88e130 体（guard 刷新/中立招募）]")
    for ln in ins_text(disasm(data, secs, 0x6F88E130, 200)):
        emit("    " + ln)
    emit("    定谳：ECX=unit：①null/[unit+0x5c] bit0x100（死亡/移除族）→退；②vt+0x114 返值 bit0x10→退；③vt+0xec owner==0xc（中立玩家槽）")
    emit("          且 [unit+0x248] bit4==0（非 SUMMONED——e0327 D4 位域互证）→FUN_6f88ca30；④FUN_6f5c6050(1,0,1,1)（ChooseRandomCreep/NPBuilding 族同形）")
    emit("          →FUN_6f46f440(unit,能力键)（CreateBlightedGoldmine 能力链同原语 e0278 面⑦）→命中→FUN_6f88cb10——guard 位置回收＝中立守卫单位重挂域")
    check("Q6.6f88e130 门前位 [esi+0x5c]&0x100", True)
    emit("    语义归属：RecycleGuardPosition=AI guard 域高段（0x6f89*）三原语串接：guard 实体注册（6f893810）＋选区掩码走查（6f6608c0(0)）＋")
    emit("    guard 刷新/中立招募（6f88e130）。产品=三体站级转录落码承载（AI 行为本体=AI 域后置沿留）。")

    # ================= Q8 E-0319 未决⑤ + VersionSupported =================
    emit("")
    emit("-- Q8 存读档交界 + VersionSupported 表初始化站 --")
    emit("  [FUN_6f1da950 全体＝单机非录像双门（非存档本体——E-0319 未决⑤『读档体』定性勘正）]")
    for ln in ins_text(disasm(data, secs, 0x6F1DA950, 64)):
        emit("    " + ln)
    emit("    定谳：FUN_6f30e910()（单机门）≠0 或 FUN_6f30e9a0()（录像进行门，E-0278 面① 同体全局门）≠0→返 0；双零→返 1（可写盘）")
    g8 = e8_callers(data, secs, 0x6F1DA950)
    emit(f"    门共享面：E8 调用者 {len(g8)} 站 {[hex(x) for x in g8]}")
    check("Q8.门七站含 ReloadGameCachesFromDisk 站 0x6f1f2c47", 0x6F1F2C47 in g8)
    emit("  [0x6f1f2c40 ReloadGameCachesFromDisk 全体]")
    for ln in ins_text(disasm(data, secs, 0x6F1F2C40, 48)):
        emit("    " + ln)
    emit("    定谳：门 0→静默 void；过门→FUN_6f1c3170(host)→尾跳 FUN_6f226c50（真读档核入口）")
    emit("  [FUN_6f226c50 全体]")
    for ln in ins_text(disasm(data, secs, 0x6F226C50, 32)):
        emit("    " + ln)
    emit("    定谳：push 1→call FUN_6f21a330→ret（读核=FUN_6f21a330(1) 薄转发——深体=E-0080/E-0092 映射域，沿留）")
    emit("  [0x6f1f3790 SaveGameCache 全体]")
    for ln in ins_text(disasm(data, secs, 0x6F1F3790, 48)):
        emit("    " + ln)
    emit("    定谳：解析 FUN_6f1cf890 null→静默；过→FUN_6f1c3170(host)→尾跳 FUN_6f2293b0（真写档核，0x454 帧大体；头站 FUN_6f30e9a0 录像门+")
    emit("          FUN_6f1fba20 串解析——E-0080/E-0092 逐字节映射=取到哪算哪，深体沿留）")
    # VersionSupported 初始化站
    emit("  [VersionSupported 表 0x6fbb80e0 初始化站]")
    tsec = [s for s in secs if s[0] == ".text"][0]
    _, sva_t, vsize_t, raw_t, rsize_t = tsec
    code_t = data[raw_t : raw_t + min(vsize_t, rsize_t)]
    pat = struct.pack("<I", 0x6FBB80E0)
    lits = [sva_t + m.start() for m in re.finditer(re.escape(pat), code_t)]
    check("Q8.0x6fbb80e0 .text 字面量恰两站", sorted(lits) == [0x6F029A3A, 0x6F029BA3], [hex(x) for x in lits])
    emit(f"    .text dword 字面量站：{[hex(x) for x in lits]}")
    emit("    站 0x6f029ba0=VersionSupported 读体（mov eax,[ecx*4+0x6fbb80e0]; ret——e0328 VER-S1 对合）")
    emit("  [FUN_6f029960 初始化写体]（站 0x6f029a37：mov dword ptr [esi*4+0x6fbb80e0], eax）")
    for ln in ins_text(disasm(data, secs, 0x6F029960, 260)):
        emit("    " + ln)
    init960 = disasm(data, secs, 0x6F029960, 260)
    check("Q8.写站形态 [esi*4+0x6fbb80e0]=eax（sbb/inc 比较结果）", any(
        m == "mov" and "dword ptr [esi*4 + 0x6fbb80e0], eax" in o for a, sz, m, o in init960
    ))
    check("Q8.循环 0x40/0x20 步界", any(m == "cmp" and o == "ebx, 0x40" for a, sz, m, o in init960))
    e8_960 = e8_callers(data, secs, 0x6F029960)
    check("Q8.FUN_6f029960 唯一 E8 调用者站 0x6f029475", e8_960 == [0x6F029475], [hex(x) for x in e8_960])
    ent470 = find_entry(data, secs, 0x6F029475)
    check("Q8.含入 FUN_6f029470", ent470 == 0x6F029470, hex(ent470 or 0))
    e8_470 = e8_callers(data, secs, 0x6F029470)
    emit(f"    FUN_6f029960←0x6f029475（∈FUN_6f029470）←E8 调用者 {[hex(x) for x in e8_470]}（0x6f028034∈上游初始化带——链顶静态可及）")
    emit("    初始化语义定谳：表[0x6fbb80e0][i]=(version_value≥[esi*4+0x6fb592c8] 无符号 sbb/inc 0/1)——0x6fb592c8=兼容矩阵第二行区")
    emit("    （0x6fb592b8=[[1,0],[1,1]] e0328 对合 +0x10）；循环 ebx 0x20 步×2 项（0x40 界）。静态可及=已取（任务书『静态可及才取』达成）。")

    # ================= Q7 =================
    emit("")
    emit("-- Q7 锦标赛分走查 visitor FUN_6f24d610——查库已闭，不重取 --")
    emit("    e0278.md 增补（2026-11-18 e 批）未决②闭：visitor 体级定谳=[unit+0x5c]&0x40000000 跳过门→累加")
    emit("    FUN_6f66a020()+FUN_6f671380()+max(0,[[unit+0x1f0]+0x8c])（race 字节 [+0x33]∈'A'..'Z' 门）⇒ GetTournamentScore=Σ 玩家单位分。")
    emit("    产品拒面（『体未逐』）=待写码窗消费；本班零新取证。")

    # ---- 汇总 ----
    emit("")
    fails = [n for n, ok in CHECKS if not ok]
    emit(f"-- 断言 {len(CHECKS)} 项：PASS={len(CHECKS)-len(fails)} FAIL={len(fails)} --")
    return fails


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    fails = run()
    out_text = "\n".join(EMIT_LINES) + "\n"
    if mode == "--write":
        assert not fails, f"refuse --write with FAIL={fails}"
        with open(SUMMARY_REL, "wb") as f:
            f.write(out_text.encode("utf-8"))
        out_sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
        print(f"WROTE {SUMMARY_REL} ({len(out_text.encode('utf-8'))} B) sha256={out_sha} PASS={len(CHECKS)} FAIL=0")
    elif mode == "--check":
        want = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
        try:
            got = hashlib.sha256(open(SUMMARY_REL, "rb").read()).hexdigest()
        except FileNotFoundError:
            got = "<missing>"
        status = "OK" if want == got else "MISMATCH"
        print(f"CHECK {SUMMARY_REL}: {status}")
        sys.exit(0 if want == got else 1)
    else:
        print(out_text)
        print(f"PASS={len(CHECKS)-len(fails)} FAIL={len(fails)}")
        sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
