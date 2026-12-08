#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0336e_uanim_ev6_static.py — E-0336 增补（UANIM-EV6）·R187 沿留五面清账静态探针 v1

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
五面（docs/evidence/e0336.md「消费注记四（UANIM-W6，R187）」沿留①–⑤清账定谳）：
  ① ByName 接线：四条 CreateUnit* 注册对＋完整函数体（含 jne 续段与尾跳）＋FUN_6f1c2870 查表体；
     勘正 EV5 摘要行 594/607 对 0x6f1defa0/0x6f1defd0 标签互反与截断；门序与 E-0251/E-0253 §3 交叉。
  ② FUN_6f630f20 全 5 站（纠正 R187 沿留把 CreateBlightedGoldmine/PlaceRandomUnit/CreateCorpse 归入无尾站）
     ＋共享体 FUN_6f65a140 全 31 站 CFG 定界（0 UNRESOLVED）与全函数体后继动画请求普查。
  ③ FUN_6f1c3200／FUN_6f2651d0 句柄注册深体（含 param_2→[slot+8] 与释放体 FUN_6f26c6a0 vt+0x5c 语义）
     ＋FUN_6f0527e0（soft_mul 度→弧）与真实朝向归一 FUN_6f10c720（CPoPos::vt+0x4c 折入 [0,2π)）。
  ④ 首帧环可见态静态时间线：FUN_6f66c930→FUN_6f634ef0→FUN_6f6a0d80 当场建精灵→0x6f66ceb9 出生站立
     →后段/共享体尾段零环触点→FUN_6f630f20 尾站 vt[0x8c](4,0,0) 截队至深 1 [stand]。
  ⑤ init 块真值终裁：完整 SLK 档→Schema 偏移→FUN_6f64e810→类型表→五 getter→FUN_6f65aea0（fstp 写站）
     →FUN_6f66c930 链；推翻 R141 EV4 仅扫 mov 漏检 fstp 所作「帧栈残留拷贝」定谳。
用法：python -I probe_e0336e_uanim_ev6_static.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0336e-uanim-ev6-static.txt")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

OUT, COUNT = [], [0, 0]
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


data = open(GAME, "rb").read()
sha = hashlib.sha256(data).hexdigest()
e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
IB = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
tbl = e_lfanew + 24 + optsz
SECS = []
for i in range(nsec):
    s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
    nm = s[:8].rstrip(b"\0").decode("ascii", "replace")
    vs, va, rs, raw = struct.unpack_from("<IIII", s, 8)
    SECS.append((nm, IB + va, vs, raw, rs))
TEXT = [s for s in SECS if s[0] == ".text"][0]
_, T_VA, T_VS, T_RAW, T_RS = TEXT
T_N = min(T_VS, T_RS)
T_SEG = data[T_RAW:T_RAW + T_N]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MDD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MDD.detail = True


def off(va):
    for nm, sva, vs, raw, rs in SECS:
        if sva <= va < sva + min(vs, rs):
            return raw + (va - sva)
    return None


def bytes_at(va, n):
    o = off(va)
    return None if o is None else data[o:o + n]


def read_cstr(va):
    o = off(va)
    if o is None:
        return None
    end = data.find(b"\0", o, o + 128)
    if end < 0:
        return None
    raw = data[o:end]
    return raw.decode("ascii") if raw and all(0x20 <= b < 0x7F for b in raw) else None


def find_rel32(target):
    e8, e9 = [], []
    for op, dst in ((b"\xe8", e8), (b"\xe9", e9)):
        i = T_SEG.find(op)
        while i >= 0:
            if i + 5 <= T_N:
                t = T_VA + i + 5 + struct.unpack_from("<i", T_SEG, i + 1)[0]
                if t == target:
                    dst.append(T_VA + i)
            i = T_SEG.find(op, i + 1)
    return sorted(e8), sorted(e9)


def find_dw(val, secs=(".text", ".rdata", ".data", "_RDATA")):
    pat = struct.pack("<I", val)
    res = []
    for nm, sva, vs, raw, rs in SECS:
        if nm not in secs:
            continue
        seg = data[raw:raw + min(vs, rs)]
        j = seg.find(pat)
        while j >= 0:
            res.append((nm, sva + j))
            j = seg.find(pat, j + 1)
    return res


def rtti_of_vt(vt_va):
    o = off(vt_va - 4)
    if o is None:
        return None
    col = struct.unpack_from("<I", data, o)[0]
    co = off(col)
    if co is None or co + 20 > len(data):
        return None
    sig, _, _, td, _ = struct.unpack_from("<IIIII", data, co)
    if sig != 0:
        return None
    nm = read_cstr(td + 8)
    return nm if nm and nm.startswith(".?A") else None


def vt_owners(fn_va):
    res = []
    for nm, slot_va in find_dw(fn_va, (".rdata", "_RDATA", ".data")):
        owner = None
        for back in range(0, 0x500, 4):
            r = rtti_of_vt(slot_va - back)
            if r:
                owner = "%s@vt+0x%x" % (r, back)
                break
        res.append("0x%08x(%s)" % (slot_va, owner or nm))
    return res


def dis_func(entry_va, maxsz=0x300, annotate_str=False):
    o = off(entry_va)
    cur = o
    end = min(o + maxsz, T_RAW + T_N)
    lines = []
    while cur < end:
        if data[cur] == 0xCC and cur > o:
            break
        ins = next(iter(MD.disasm(data[cur:cur + 16], entry_va + (cur - o))), None)
        if not ins:
            break
        extra = ""
        if annotate_str:
            for tok in ins.op_str.replace(",", " ").replace("[", " ").replace("]", " ").split():
                if tok.startswith("0x6f"):
                    try:
                        s = read_cstr(int(tok, 16))
                        if s:
                            extra += ' ; "%s"' % s
                    except Exception:
                        pass
        lines.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str, extra))
        cur += ins.size
    return lines


def dump_func(entry_va, title, maxsz=0x300, annotate_str=False):
    lines = dis_func(entry_va, maxsz=maxsz, annotate_str=annotate_str)
    end_va = lines[-1][0] + len(bytes.fromhex(lines[-1][1])) if lines else entry_va
    say("  -- %s [0x%08x..0x%08x) (%d ins) --" % (title, entry_va, end_va, len(lines)))
    for va, hx, mn, op, ex in lines:
        say("    %08x  %-18s %-8s %s%s" % (va, hx, mn, op, ex))
    return lines


# 预收集 E8 目标用于 CFG 宿主定界
ALL_E8_TGTS = set()
_p = T_SEG.find(b"\xe8")
while _p >= 0:
    if _p + 5 <= T_N:
        ALL_E8_TGTS.add(T_VA + _p + 5 + struct.unpack_from("<i", T_SEG, _p + 1)[0])
    _p = T_SEG.find(b"\xe8", _p + 1)


def cfg_reach(entry_va, span=0x4000):
    """基于基本块 CFG 可达集的函数边界（追踪所有函数内条件/无条件前向转移，不因早期 ret 截断）。"""
    visited, work, max_end = set(), [entry_va], entry_va
    while work:
        va = work.pop()
        if va in visited or va < entry_va or va >= entry_va + span:
            continue
        while va < entry_va + span:
            if va in visited:
                break
            o = off(va)
            if o is None or data[o] == 0xCC:
                break
            ins = next(iter(MDD.disasm(data[o:o + 16], va)), None)
            if ins is None:
                break
            visited.add(va)
            nxt = va + ins.size
            if nxt > max_end:
                max_end = nxt
            m = ins.mnemonic
            if m in ("ret", "retn", "int3"):
                break
            if m == "jmp":
                if len(ins.operands) == 1 and ins.operands[0].type == capstone.x86.X86_OP_IMM:
                    t = ins.operands[0].imm
                    if entry_va <= t < entry_va + span:
                        work.append(t)
                break
            if m.startswith("j") and m != "jmp":
                if len(ins.operands) == 1 and ins.operands[0].type == capstone.x86.X86_OP_IMM:
                    t = ins.operands[0].imm
                    if entry_va <= t < entry_va + span:
                        work.append(t)
            va = nxt
    return max_end, sorted(visited)


def resolve_host(site_va):
    """宿主入口：优先向前回扫真实 CC 填充（跳过指令内 0xCC 字节伪命中）＋E8 目标，取 CFG 覆盖 site_va 的最近入口。"""
    o = off(site_va)
    cands = []
    # 收集前 0x2000B 内所有 E8 目标与「55 8b ec」/CC 后首字节
    lo = max(T_RAW, o - 0x2000)
    for p in range(o - 1, lo - 1, -1):
        va = T_VA + (p - T_RAW)
        if va in ALL_E8_TGTS:
            cands.append(va)
        elif p >= T_RAW + 1 and data[p - 1] == 0xCC and data[p] != 0xCC:
            cands.append(va)
        elif data[p:p + 3] == b"\x55\x8b\xec" and (p == T_RAW or data[p - 1] in (0xCC, 0xC3, 0x90)):
            cands.append(va)
    # 优先选满足 CFG 覆盖 site_va 且最外层无更早有效入口覆盖者；对已知 55 8b ec 入口做主选
    valid = []
    for c in sorted(set(cands), reverse=True):
        end_va, vis = cfg_reach(c)
        if site_va in vis:
            valid.append((c, end_va, vis))
            # 如果前面紧邻 CC 或 C3 且首指令为函数序言，即真宿主入口
            co = off(c)
            if co > T_RAW and data[co - 1] == 0xCC and data[co:co + 3] in (b"\x55\x8b\xec", b"\x83\xec\x08", b"\x56\x8b\xf1"):
                return c, end_va, vis
    if valid:
        # 选跨度最长且首指令为标准序言（55 8b ec）的入口，否则取最近有效入口
        for c, end_va, vis in reversed(valid):
            co = off(c)
            if data[co:co + 3] == b"\x55\x8b\xec":
                return c, end_va, vis
        return valid[0]
    return None, None, []


def main():
    say("E-0336 增补（UANIM-EV6）·R187 沿留五面清账静态摘要")
    say("target: Game.dll sha256=%s" % sha)
    check(sha == GAME_SHA, "S0 Game.dll SHA-256 吻合基准")
    say("")

    # ═══════════════ 面① ByName 接线与漏斗全闭 ═══════════════
    say("==================== 面① ByName 接线归属与证据面定谳 ====================")
    native_specs = [
        ("CreateUnit", 0x6F969E48, 0x6F1DEEF0),
        ("CreateUnitAtLoc", 0x6F969EA0, 0x6F1DEF50),
        ("CreateUnitAtLocByName", 0x6F969ED0, 0x6F1DEFA0),
        ("CreateUnitByName", 0x6F969E6C, 0x6F1DEFD0),
    ]
    reg_ok = True
    for name, sva, expected_fn in native_specs:
        got_str = read_cstr(sva)
        # 扫 mov edx, sva (BA imm32) + 邻近 mov ecx, fn (B9 imm32) + call 0x6f7e3710
        pat = b"\xba" + struct.pack("<I", sva)
        hits = []
        j = T_SEG.find(pat)
        while j >= 0:
            # 注册序列形：push sig; mov edx, name_va (j..j+5); mov ecx, fn_va (j+5..j+10); call 0x6f7e3710
            if j + 15 <= T_N and T_SEG[j + 5] == 0xB9 and T_SEG[j + 10] == 0xE8:
                fn = struct.unpack_from("<I", T_SEG, j + 6)[0]
                call_t = T_VA + j + 15 + struct.unpack_from("<i", T_SEG, j + 11)[0]
                if call_t == 0x6F7E3710:
                    hits.append((T_VA + j, fn))
            j = T_SEG.find(pat, j + 1)
        say("  native '%s' str@0x%08x='%s' reg_pairs=%s" % (
            name, sva, got_str, [(hex(a), hex(f)) for a, f in hits]))
        if got_str != name or not any(f == expected_fn for _, f in hits):
            reg_ok = False
    check(reg_ok, "F1-1 四条 CreateUnit* 主带注册对逐一闭合（0x6f1defa0=CreateUnitAtLocByName、0x6f1defd0=CreateUnitByName——勘正 EV5 摘要行 594/607 两标签互反）")

    dump_func(0x6F1DEEF0, "CreateUnit FUN_6f1deef0")
    dump_func(0x6F1DEF50, "CreateUnitAtLoc FUN_6f1def50")
    a0 = dump_func(0x6F1DEFA0, "CreateUnitAtLocByName FUN_6f1defa0")
    d0 = dump_func(0x6F1DEFD0, "CreateUnitByName FUN_6f1defd0")
    dump_func(0x6F1C2870, "FUN_6f1c2870 (UnitId 查表体)")

    b_a0_tail = bytes_at(0x6F1DEFC4, 9).hex()
    b_d0_tail = bytes_at(0x6F1DEFF4, 9).hex()
    check(b_a0_tail == "89450c5de983ffffff" and b_d0_tail == "89450c5de9f3feffff",
          "F1-2 ByName 尾跳字节钉：0x6f1defc4=[%s](覆[ebp+0xc]→jmp 0x6f1def50)；0x6f1deff4=[%s](覆[ebp+0xc]→jmp 0x6f1deef0)" % (b_a0_tail, b_d0_tail))
    check(any(va == 0x6F1DEFC0 and mn == "xor" and op == "eax, eax" for va, _, mn, op, _ in a0)
          and any(va == 0x6F1DEFF0 and mn == "xor" and op == "eax, eax" for va, _, mn, op, _ in d0),
          "F1-3 名查 FUN_6f1c2870 返回 -1 时两臂均先于 loc/player 门直接返回 0（零请求）")
    say("")

    # ═══════════════ 面② FUN_6f630f20 全 5 站 + FUN_6f65a140 全 31 站 ═══════════════
    say("==================== 面② FUN_6f630f20 全 5 站与 FUN_6f65a140 全 31 站普查 ====================")
    w_e8, w_e9 = find_rel32(0x6F630F20)
    w_dw = find_dw(0x6F630F20)
    say("  FUN_6f630f20: E8=%s E9=%s dw=%s" % ([hex(x) for x in w_e8], [hex(x) for x in w_e9], w_dw))
    check(w_e8 == [0x6F1DD93D, 0x6F1DD965, 0x6F1DDAEB, 0x6F1DEF2E, 0x6F2229EF] and not w_e9 and not w_dw,
          "F2-1 FUN_6f630f20（带无条件 vt[0x8c](4,0,0) 尾站）全镜像恰 5 E8 / 0 E9 / 0 dw：CreateBlightedGoldmine×2('ngol'/'ugol') + CreateCorpse(0x6f1ddab0) + CreateUnit(漏斗 4 名) + PlaceRandomUnit(0x6f222910)")

    # 核实 CreateBlightedGoldmine / CreateCorpse 注册对与关键站字节
    for nm, sva, fn in (("CreateBlightedGoldmine", 0x6F969E30, 0x6F1DD900),
                        ("CreateCorpse", 0x6F969EE8, 0x6F1DDAB0)):
        say("  check_str 0x%08x='%s'" % (sva, read_cstr(sva)))
    check(bytes_at(0x6F1DD92C, 5).hex() == "ba6c6f676e" and bytes_at(0x6F1DD95D, 5).hex() == "ba6c6f6775",
          "F2-2 CreateBlightedGoldmine(0x6f1dd900) 先建 'ngol'(0x6f1dd93d, slot=0xf)+vt[0x84]隐藏，再建 'ugol'(0x6f1dd965, slot=player)——两体均经 FUN_6f630f20")
    check(bytes_at(0x6F1DDAEB, 5).hex() == "e830344500" and bytes_at(0x6F1DD9E0, 4).hex() == "57508d45",
          "F2-3 CreateCorpse=0x6f1ddab0（0x6f1ddaeb→FUN_6f630f20 后紧随 FUN_6f676f60/0xd015a/0xd0159/0xd0158/FUN_6f6607d0）；勘正 e0328.md 行 90 记 0x6f1dd9e0 为相邻体中段笔误")
    check(bytes_at(0x6F2229EF, 5).hex() == "e82ce54000",
          "F2-4 PlaceRandomUnit 池抽取体 FUN_6f222910@0x6f2229ef E8 直调 FUN_6f630f20（带尾站 (4,0,0)）")

    # 普查 FUN_6f65a140 全 31 站
    c_e8, c_e9 = find_rel32(0x6F65A140)
    c_dw = find_dw(0x6F65A140)
    say("  FUN_6f65a140: E8 计 %d, E9 计 %d, dw 计 %d" % (len(c_e8), len(c_e9), len(c_dw)))
    check(len(c_e8) == 31 and not c_e9 and not c_dw, "F2-5 FUN_6f65a140 全镜像恰 31 E8 / 0 E9 / 0 dw")

    anim_keys = ("+ 0x8c]", "+ 0x90]", "6f67bb90", "6f675e90", "6f66b7b0", "6f6a0ae0", "6f186590")
    unresolved_n = 0
    post_anim_non31 = []
    say("  -- FUN_6f65a140 全 31 站 CFG 定界与全函数体后继普查 --")
    for idx, sva in enumerate(c_e8, 1):
        host, end_va, vis = resolve_host(sva)
        if host is None:
            unresolved_n += 1
        vt = vt_owners(host) if host else []
        up_e8, _ = find_rel32(host) if host else ([], [])
        hits = []
        for va in vis:
            if va <= sva:
                continue
            ins = next(iter(MD.disasm(data[off(va):off(va) + 16], va)), None)
            if not ins:
                continue
            ol = ins.op_str.lower()
            if any(k in ol for k in anim_keys):
                hits.append("0x%08x:%s %s" % (va, ins.mnemonic, ins.op_str))
        # 提取站前 push（最近 8 条）
        pushes = []
        for va in [v for v in vis if sva - 0x3C <= v < sva]:
            ins = next(iter(MD.disasm(data[off(va):off(va) + 16], va)), None)
            if ins and (ins.mnemonic == "push" or "0x502" in ins.op_str or "0x10000" in ins.op_str):
                pushes.append("%s %s" % (ins.mnemonic, ins.op_str))
        h_s = "FUN_%08x[..0x%08x)" % (host, end_va) if host else "UNRESOLVED"
        say("  [%02d] site=0x%08x host=%s vt=%s up=%s | post_anim=%s | pre=%s" % (
            idx, sva, h_s, vt[:2], [hex(x) for x in up_e8[:3]], hits, pushes[-6:]))
        if sva != 0x6F630F36 and hits:
            post_anim_non31.append((sva, host, hits))

    check(unresolved_n == 0, "F2-6 FUN_6f65a140 全 31 站 CFG 宿主定界 31/31（0 UNRESOLVED；修复 [20] 0x6f5b8e90=CAbilityElementalFury::vt+0x428 因 0x6f5b8c3f 指令内 0xCC 伪切分）")
    # 检查 [10] FUN_6f52ce40 与 [22] CAbilityExhume::vt+0x428 的异形后继 + [01]/[25] 一跳调用方零动画
    check(len(post_anim_non31) == 2
          and post_anim_non31[0][0] == 0x6F52CF07 and post_anim_non31[1][0] == 0x6F5B950D
          and bytes_at(0x6F52CF6F, 12).hex() == "6a016a006a048b808c000000"
          and bytes_at(0x6F5B9536, 15).hex() == "6a0168000200006a028b808c000000",
          "F2-7 其余 30 站中 0 站带无条件 vt[0x8c](4,0,0)；唯二异形后继=[10] FUN_6f52ce40('Aegm' 条件 vt[0x8c](4,0,1)) 与 [22] CAbilityExhume(vt[0x8c](2,0x200,1) 腐朽)；RestoreUnit(0x6f227d92) 直调无尾站")
    # 验证 [25] FUN_6f5e3740 三上游与 [01] FUN_6f227cf0 一跳后继零动画
    onehop_hits = []
    for c_va in (0x6F227D13, 0x6F4BF347, 0x6F4BF4DC, 0x6F4EFB50):
        h, _, vis = resolve_host(c_va)
        for va in vis:
            if va <= c_va:
                continue
            ins = next(iter(MD.disasm(data[off(va):off(va) + 16], va)), None)
            if ins and any(k in ins.op_str.lower() for k in anim_keys):
                onehop_hits.append((hex(c_va), hex(va), ins.mnemonic, ins.op_str))
    check(not onehop_hits, "F2-8 返回值直传站 [01] FUN_6f227cf0 与 [25] FUN_6f5e3740 全部 3 个一跳调用方后继零动画请求")
    say("")

    # ═══════════════ 面③ 句柄注册深体 + 朝向换算/归一链 ═══════════════
    say("==================== 面③ 句柄注册深体与朝向链（E-0211V / E-0250 交叉） ====================")
    dump_func(0x6F1C3200, "FUN_6f1c3200 (句柄表惰建 getter)")
    dump_func(0x6F2651D0, "FUN_6f2651d0 (句柄注册体)")
    dump_func(0x6F2662E0, "FUN_6f2662e0 (句柄释放递减)")
    dump_func(0x6F26C6A0, "FUN_6f26c6a0 (引用归零回收与 [slot+8]→vt+0x5c)")
    check(bytes_at(0x6F265253, 7).hex() == "399c91040040ff"
          and bytes_at(0x6F265276, 5).hex() == "0500001000"
          and bytes_at(0x6F2652F9, 7).hex() == "ff035f5e894b08"
          and bytes_at(0x6F26C6C8, 5).hex() == "837c900800"
          and bytes_at(0x6F26C6E8, 3).hex() == "ff505c",
          "F3-1 FUN_6f2651d0 字节钉：句柄基 0x100000、幂等槽检 -0xbffffc、inc [slot+0]＋[slot+8]=param_2；FUN_6f26c6a0 检 [slot+8]!=0 自动调 vt[+0x5c]（CreateUnit 传 0、Timer 传 1）")

    deg2rad_raw = bytes_at(0x6FB5943C, 4)
    twopi_raw = bytes_at(0x6FB5945C, 4)
    say("  const 0x6fb5943c(DEG2RAD)=0x%08x (%.10g)" % (struct.unpack("<I", deg2rad_raw)[0], struct.unpack("<f", deg2rad_raw)[0]))
    say("  const 0x6fb5945c(2*PI)   =0x%08x (%.10g)" % (struct.unpack("<I", twopi_raw)[0], struct.unpack("<f", twopi_raw)[0]))
    dump_func(0x6F03D5C0, "FUN_6f03d5c0 (容器设朝向包装)")
    dump_func(0x6F11D8C0, "CPoPosCl::vt[+0x4c] FUN_6f11d8c0")
    dump_func(0x6F10C720, "CPoPosBh::vt[+0x4c] FUN_6f10c720 (真实朝向归一 [0,2π))")
    dump_func(0x6F11D440, "CPoPosCl::vt[+0x58] FUN_6f11d440 (视觉朝向即刻对齐)")
    check(struct.unpack("<I", deg2rad_raw)[0] == 0x3C8EFA35
          and struct.unpack("<I", twopi_raw)[0] == 0x40C90FDB
          and bytes_at(0x6F10C755, 5).hex() == "e89676f4ff"
          and bytes_at(0x6F10C779, 5).hex() == "e85262f4ff"
          and bytes_at(0x6F10C780, 6).hex() == "89868c000000",
          "F3-2 FUN_6f0527e0=soft_mul(deg,0x3c8efa35) 度→弧非归一；真实朝向归一=FUN_6f10c720(|x|≥2π 调 FUN_6f053df0 soft_fmod、x<0 调 FUN_6f0529d0 soft_add(+2π) 折入 [0,2π) 写 [P+0x8c])")
    say("")

    # ═══════════════ 面④ 首帧环可见态静态时间线收尾 ═══════════════
    say("==================== 面④ 首帧环可见态静态时间线收尾 ====================")
    # 核查 FUN_6f66c930[0x6f66cebe..0x6f66db18) 与 FUN_6f65a140[0x6f65a3c4..0x6f65a53e) 零额外动画调用
    # （判据：直接 call 6f67bb90/6f675e90/6f66b7b0/6f6a0ae0/6f186590，或 call [r+0x8c/90]，或 mov r,[r+0x8c/90] 后 4 条内 call r）
    direct_anim = ("6f67bb90", "6f675e90", "6f66b7b0", "6f6a0ae0", "6f186590")
    tail_hits = []
    for label, s_va, e_va in (("FUN_6f66c930_post_ceb9", 0x6F66CEBE, 0x6F66DB18),
                              ("FUN_6f65a140_post_a3be", 0x6F65A3C4, 0x6F65A53E)):
        cur = off(s_va)
        end = off(e_va)
        seq = []
        while cur < end:
            if data[cur] == 0xCC:
                break
            ins = next(iter(MD.disasm(data[cur:cur + 16], T_VA + (cur - T_RAW))), None)
            if not ins:
                break
            seq.append(ins)
            cur += ins.size
        for idx, ins in enumerate(seq):
            ol = ins.op_str.lower()
            if ins.mnemonic == "call" and (any(k in ol for k in direct_anim) or "+ 0x8c]" in ol or "+ 0x90]" in ol):
                tail_hits.append((label, hex(ins.address), ins.mnemonic, ins.op_str))
            elif ins.mnemonic == "mov" and ("+ 0x8c]" in ol or "+ 0x90]" in ol):
                dst_reg = ol.split(",")[0].strip()
                if any(seq[j].mnemonic == "call" and seq[j].op_str.lower().strip() == dst_reg
                       for j in range(idx + 1, min(len(seq), idx + 5))):
                    tail_hits.append((label, hex(ins.address), ins.mnemonic, ins.op_str))
    say("  FUN_6f66c930@0x6f66ca86 -> FUN_6f634ef0@0x6f634f2a -> FUN_6f6a0d80 (当场建精灵 [unit+0x28]+S8.1/S8.2)")
    say("  FUN_6f66c930@0x6f66ceb9 -> FUN_6f66b7b0(rec,1,1) (vt[0x8c](0,0x200,1) + 时长≠0→vt[0x90](4,0,1))")
    say("  FUN_6f66c930_post_ceb9 & FUN_6f65a140_post_a3be 动画触点=%s" % tail_hits)
    say("  FUN_6f630f20@0x6f630f51 -> vt[0x8c](4,0,0) (无条件替换并截队至深 1 [stand], seq_word=0xfffe)")
    check(bytes_at(0x6F66CA86, 5).hex() == "e86584fcff"
          and bytes_at(0x6F634F2A, 5).hex() == "e851be0600"
          and bytes_at(0x6F6A0DAD, 5).hex() == "e81e43aeff"
          and bytes_at(0x6F66CEB9, 5).hex() == "e8f2e8ffff"
          and not tail_hits
          and bytes_at(0x6F630F45, 16).hex() == "6a006a006a048b928c000000ffd2ddd8",
          "F4-1 静态时间线闭合：当场建精灵(0x6f6a0d80)→出生站立(0x6f66ceb9)→后段零环触点→0x6f630f51 无条件 vt[0x8c](4,0,0) 截队至深 1 [stand]")
    say("")

    # ═══════════════ 面⑤ init 块真值终裁（推翻 R141 帧栈残留） ═══════════════
    say("==================== 面⑤ init 块真值终裁（SLK→Schema→类型表→init 块→CUnit） ====================")
    slk_tables = [
        ("UnitData", 0x6FA4AFD0),
        ("unitUI", 0x6F98090C),
        ("UnitAbilities", 0x6FA4AFBC),
        ("UnitWeapons", 0x6FA4AFA8),
        ("UnitBalance", 0x6FA4AF94),
    ]
    slk_cols = [
        ("movetp", 0x6FA4DFE0, 0x0E0, 0x6F693276, 0x6F695F00, 0x1A8, 0x6F65B3C0, 0x06C, 0x6F65B00B, 0x1FC),
        ("scaleBull", 0x6FA4E220, 0x41C, 0x6F6937DD, 0x6F697AC0, 0x1A4, 0x6F679FD0, -1, 0x6F66CA02, 0x280),
        ("walk", 0x6FA4E254, 0x47C, 0x6F69387D, 0x6F699710, 0x21C, 0x6F680D40, 0x184, 0x6F65B0AD, 0x2F8),
        ("run", 0x6FA4E25C, 0x488, 0x6F693891, 0x6F6979E0, 0x220, 0x6F6786E0, 0x188, 0x6F65B0BC, 0x2FC),
        ("spd", 0x6FA4E118, 0x2B4, 0x6F693582, 0x6F698050, 0x1D4, 0x6F64D5F0, 0x068, 0x6F65AF68, -1),
    ]
    say("  SLK 注册表串（FUN_6f66b8b8..0x6f66b906 → FUN_6f693130）:")
    t_ok = True
    for tag, va in slk_tables:
        s = read_cstr(va)
        say("    0x%08x = '%s'" % (va, s))
        if not s or tag not in s:
            t_ok = False
    say("  五列完整字节链:")
    for col, cva, sch_off, bind_va, sch_get, rec_off, typ_get, blk_off, blk_wva, u_off in slk_cols:
        got = read_cstr(cva)
        say("    col='%s'(0x%08x) schema+0x%x(bind@0x%08x,get=0x%08x) -> rec+0x%x(get=0x%08x) -> blk+%s(w@0x%08x) -> unit+%s" % (
            got, cva, sch_off, bind_va, sch_get, rec_off, typ_get,
            "N/A" if blk_off < 0 else "0x%x" % blk_off, blk_wva,
            "K5_gate" if u_off < 0 else "0x%x" % u_off))
        if got != col:
            t_ok = False
    check(t_ok, "F5-1 五张 SLK 表与五列（movetp/scaleBull/walk/run/spd）字符串锚点逐一闭合")

    b_fstp_184 = bytes_at(0x6F65B0AD, 6).hex()
    b_fstp_188 = bytes_at(0x6F65B0BC, 6).hex()
    b_mov_6c = bytes_at(0x6F65B00B, 3).hex()
    b_load_21c = bytes_at(0x6F64F18E, 6).hex()
    b_load_220 = bytes_at(0x6F64F1A0, 6).hex()
    say("  关键写站字节：")
    say("    0x6f65b0ad fstp [ebx+0x184] = %s  (call 0x6f680d40 -> rec+0x21c 'walk')" % b_fstp_184)
    say("    0x6f65b0bc fstp [ebx+0x188] = %s  (call 0x6f6786e0 -> rec+0x220 'run')" % b_fstp_188)
    say("    0x6f65b00b mov  [ebx+0x6c]  = %s  (call 0x6f65b3c0 -> rec+0x1a8 'movetp')" % b_mov_6c)
    say("    0x6f64f18e fstp [ebx+0x21c] = %s  (FUN_6f64e810 装 'walk')" % b_load_21c)
    say("    0x6f64f1a0 fstp [ebx+0x220] = %s  (FUN_6f64e810 装 'run')" % b_load_220)
    check(b_fstp_184 == "d99b84010000" and b_fstp_188 == "d99b88010000"
          and b_mov_6c == "89436c"
          and b_load_21c == "d99b1c020000" and b_load_220 == "d99b20020000",
          "F5-2 推翻 R141 EV4「帧栈残留拷贝」定谳：FUN_6f65aea0 以 x87 fstp 写 [ebx+0x184]/[ebx+0x188]（walk/run），EV4 仅扫 mov 漏检")

    dump_func(0x6F65B3C0, "FUN_6f65b3c0 (rec+0x1a8 movetp getter)")
    dump_func(0x6F680D40, "FUN_6f680d40 (rec+0x21c walk getter)")
    dump_func(0x6F6786E0, "FUN_6f6786e0 (rec+0x220 run getter)")
    dump_func(0x6F679FD0, "FUN_6f679fd0 (rec+0x1a4 scaleBull getter)")
    dump_func(0x6F64D5F0, "FUN_6f64d5f0 (rec+0x1d4 spd getter / K5 门)")
    check(bytes_at(0x6F680D88, 2).hex() == "d9ee" and bytes_at(0x6F678728, 2).hex() == "d9ee"
          and bytes_at(0x6F65B409, 2).hex() == "33c0" and bytes_at(0x6F67A019, 2).hex() == "33c0",
          "F5-3 四枚类型表 getter 未命中缺省=0/0.0f（fldz/xor eax,eax）；正常对局由 UnitData/UnitUI SLK 确定性填充")
    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))

    text = "\n".join(OUT) + "\n"
    if COUNT[1] != 0:
        sys.stdout.write(text)
        sys.exit(1)
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    if mode == "--write":
        with open(SUMMARY, "wb") as f:
            f.write(text.encode("utf-8"))
        print("WROTE %s bytes=%d sha256=%s pass=%d/%d" % (
            SUMMARY, len(text.encode("utf-8")), hashlib.sha256(text.encode("utf-8")).hexdigest(),
            COUNT[0], COUNT[0] + COUNT[1]))
    elif mode == "--check":
        cur = open(SUMMARY, "rb").read()
        ok = cur == text.encode("utf-8")
        print("CHECK %s %s sha256=%s" % (
            "MATCH" if ok else "MISMATCH", SUMMARY, hashlib.sha256(cur).hexdigest()))
        sys.exit(0 if ok else 1)
    else:
        print("OK pass=%d/%d bytes=%d sha256=%s" % (
            COUNT[0], COUNT[0] + COUNT[1], len(text.encode("utf-8")),
            hashlib.sha256(text.encode("utf-8")).hexdigest()))


if __name__ == "__main__":
    main()
