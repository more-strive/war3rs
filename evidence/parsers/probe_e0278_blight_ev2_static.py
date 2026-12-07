# -*- coding: utf-8 -*-
"""BLIGHT-EV2 静态取证探针：E-0278 消费注记二（R152）沿留八件零桥定谳。

用法：
  python -I evidence/parsers/probe_e0278_blight_ev2_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0278_blight_ev2_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0278_blight_ev2_static.py --check  # 校验盘面摘要字节一致

面（任务书 ①–⑥）：
  A 归属勘误字节面：0x6f472160 止点/FUN_6f472320 起止/0x6f4724ca 含入/FUN_6f472530 序言
    /FUN_6f473180 止点（桥 resolve 为权威通道另录 job/raw；本节=零桥字节锚）。
  B tile 核 FUN_6f473180 全体逐句 + 7 刷写站实参推导（逐站回溯推参窗口）。
  C 0x6f473a70 行填两 callee 调用面 ABI（推参序直录）。
  D 行填两 callee FUN_6f2332d0/FUN_6f2334f0 全体 + E8 调用者面（雾格 per-cell 值语义）。
  E 0x6f1ce680 原点/缩放读核全体 + E8 调用者面（坐标变换面）。
  F 布防回调 FUN_6f472880 全体 + dword 引用面（0x4fb0000 空间枚举 visitor）。
  G blight 域 vt 0x6f9adca0 全槽 + ctor 搜索 + 槽体转录（④序列化环枚举序/读写对）。
  H 0x4fb0000 分类掩码全 .text 站表 + 含入函数归属（⑤消费域=E-0309 可破坏物掩码互证）。
  I 0x6fbb81e0/0x6fbb81d4 引用站 + CRT 初始化站（⑤值定谳；e0328 增补一 item5 先验对合）。
  J blight 查询槽消费面（vt 槽 E8 调用者带外站＝U3 建造联动接口）。
  K 七字段写方普查（0x6f472000..0x6f474000 带内 [reg+0xNN] 写站按字段归组——④语义面）。

零 REA 行为码、零 crates/ 触碰、零 War3.exe 启动或 attach；只读盘面 Game.dll 与在库证据。
"""
import hashlib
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
    r32,
    rf32,
    va2off,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "blight-ev2-static.txt")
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

DATA = None
SECS = None


def disasm(start_va, nbytes=300):
    off = va2off(SECS, start_va)
    assert off is not None, f"VA 0x{start_va:08x} 不在任何节内"
    code = DATA[off : off + nbytes]
    return [(i.address, i.size, i.mnemonic, i.op_str) for i in md.disasm(code, start_va)]


def func_body(entry_va, cap=0x1000):
    """func_range 规则（probe_e0250e_cells）：线性解码至「其后无函数内直接转移目标」的
    ret/无条件 jmp，或 INT3 填充；cap 为安全上限（字节）。返回 (指令表, cap 截断旗)。"""
    off = va2off(SECS, entry_va)
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    tend = raw + min(vsize, rsize)
    pos = off
    limit = min(off + cap, tend)
    bmax = -1
    out = []
    truncated = False
    while pos < limit:
        if DATA[pos] == 0xCC:
            break
        ins = next(iter(md.disasm(DATA[pos : pos + 16], sva + pos - raw)), None)
        if ins is None:
            break
        tgt = None
        if ins.op_str.startswith("0x"):
            try:
                tgt = int(ins.op_str, 16)
            except ValueError:
                tgt = None
        mn = ins.mnemonic
        nxt = ins.address + ins.size
        pos += ins.size
        out.append((ins.address, ins.size, mn, ins.op_str))
        if (mn == "ret" or mn == "jmp") and bmax < nxt:
            break
        if tgt is not None and mn.startswith("j") and tgt > bmax and tgt < entry_va + cap:
            bmax = tgt
    else:
        truncated = pos >= limit and limit < tend
    return out, truncated


def ins_text(insns):
    return [f"0x{a:x}: {m} {o}" for a, sz, m, o in insns]


def e8_callers(target):
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    code = DATA[raw : raw + min(vsize, rsize)]
    out = []
    for o in range(len(code) - 5):
        if code[o] == 0xE8 and struct.unpack_from("<i", code, o + 1)[0] + sva + o + 5 == target:
            out.append(sva + o)
    return out


def e9_jumpers(target):
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    code = DATA[raw : raw + min(vsize, rsize)]
    out = []
    for o in range(len(code) - 5):
        if code[o] == 0xE9 and struct.unpack_from("<i", code, o + 1)[0] + sva + o + 5 == target:
            out.append(sva + o)
    return out


def dword_sites(imm):
    """全 .text 搜 imm32 字面量站（字节序小端）。"""
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    code = DATA[raw : raw + min(vsize, rsize)]
    pat = struct.pack("<I", imm)
    return [sva + m.start() for m in re.finditer(re.escape(pat), code)]


def find_entry(site, back=0x800):
    """站回溯找最近规范入口（55 8b ec 且前一字节 CC）。"""
    for cand in range(site, site - back, -1):
        off = va2off(SECS, cand)
        if off is None:
            continue
        if DATA[off : off + 3] == b"\x55\x8b\xec" and DATA[off - 1] == 0xCC:
            return cand
    return None


def push_context(call_site, back_n=14):
    """刷写站回溯推参窗口：call 站前 back_n 条指令。"""
    ent = find_entry(call_site, back=0x1000)
    if ent is None:
        return [f"0x{call_site:x}: <回溯 0x1000 无规范入口>"]
    body, _ = func_body(ent, cap=0x1200)
    idx = next((k for k, (a, sz, m, o) in enumerate(body) if a == call_site), None)
    if idx is None:
        return [f"0x{call_site:x}: <站不在含入 0x{ent:x} 线性体内>"]
    lo = max(0, idx - back_n)
    return ins_text(body[lo : idx + 1])


BLIGHT_VT = 0x6F9ADCA0
BAND_LO, BAND_HI = 0x6F472000, 0x6F474000
FIELD_OFFS = (0x20, 0x38, 0x40, 0x48, 0x50, 0x54, 0x58)


def field_station(op_str):
    """匹配 [reg(+reg)?+off] 形（任意 32 位寄存器）：返回 (off, is_dest)。非匹配 None。"""
    st = op_str.replace(" ", "")
    mo = re.match(r"^(?:(?:byte|word|dword)ptr)?\[e?[a-z]{2,3}(?:\+e?[a-z]{2,3})?\+(0x[0-9a-f]+)\](.*)$", st)
    if mo:
        return int(mo.group(1), 16), mo.group(2) == ""
    mo2 = re.match(r"^(?:(?:byte|word|dword)ptr)?\[e?[a-z]{2,3}\](.*)$", st)
    if mo2:
        return 0, mo2.group(1) == ""
    return None


def run():
    global DATA, SECS
    DATA, base, SECS = load_pe(GAME)
    sha = hashlib.sha256(DATA).hexdigest()

    emit("== BLIGHT-EV2 静态取证探针（零桥 capstone；Game.dll 1.27a）==")
    emit(f"Game.dll sha256 = {sha}")
    check("S0.Game.dll sha256", sha == GAME_DLL_SHA256)

    # ---- S0 映射自证锚 ----
    check("S0.vt0x6f9adcf0==0x6f473110（jgap §Q5 在库锚）", r32(DATA, SECS, 0x6F9ADCF0) == 0x6F473110)
    dsec = [s for s in SECS if s[0] == ".data"][0]
    d_raw_end = dsec[1] + dsec[4]
    check("S0.0x6fbb81d0..e0/0x6fbede70..74 均在 .data 虚拟尾（BSS 无文件镜像）", all(va2off(SECS, v) is None for v in (0x6FBB81D0, 0x6FBB81E0, 0x6FBEDE70, 0x6FBEDE74)), f".data raw 止=0x{d_raw_end:x}（e0328 item5『文件镜像全零』对合——值面全走初始化器站）")
    # 刷写格网常量初始化器站（e0328 增补一 item5 形：mov edx,N; mov ecx,&槽; jmp int_to_f32 0x6f053b90；N 兼十/十六进制印形）
    def _num_forms(n):
        return {f"edx, {n}", f"edx, {hex(n)}", f"edx, 0x{n:x}h"}

    for cv, nval, tag in ((0x6FBEDE70, 128, "128（格步）"), (0x6FBEDE74, 64, "64（半步）")):
        sts = dword_sites(cv)
        hits = []
        for st in sts:
            seg = [(m, o) for a, sz, m, o in disasm(max(st - 0x10, 0x6F001000), 0x20)]
            for k in range(len(seg) - 2):
                edx_ok = seg[k][0] == "mov" and seg[k][1] in _num_forms(nval)
                ecx_ok = seg[k + 1][0] == "mov" and seg[k + 1][1] == f"ecx, {hex(cv)}"
                if edx_ok and ecx_ok and seg[k + 2][0] == "jmp":
                    hits.append((st, tuple(seg[k : k + 3])))
        check(f"S0.0x{cv:x} 初始化器站（mov edx,{nval}; mov ecx,&槽; jmp）", len(hits) >= 1, f"站={[hex(h[0]) for h in hits]} 形={[h[1] for h in hits[:1]]}")
        emit(f"    0x{cv:x}（{tag}）站表={[hex(x) for x in sts]}；初始化器命中={[hex(h[0]) for h in hits]}")
        for st, form in hits[:1]:
            for ln in ins_text(disasm(max(st - 0x10, 0x6F001000), 0x20)):
                emit("      " + ln)

    # ================= A 归属勘误字节面（jgap §Q5 勘误候选裁决） =================
    emit("")
    emit("-- A 归属勘误字节面（0x6f4724ca∈FUN_6f472320；0x6f472765∈FUN_6f472530）--")
    emit("  [0x6f472300..0x6f472340 FUN_6f472160 止点＋FUN_6f472320 序言]")
    for ln in ins_text(disasm(0x6F472300, 0x40)):
        emit("    " + ln)
    body_160, _ = func_body(0x6F472160)
    end_160 = body_160[-1][0] + body_160[-1][1]
    check("A.6f472160 末条=ret 0xc @0x6f472310", body_160[-1][2] == "ret" and body_160[-1][3] == "0xc" and body_160[-1][0] == 0x6F472310, f"末条 {ins_text(body_160[-1:])}")
    off_320 = va2off(SECS, 0x6F472320)
    fe_4ca = find_entry(0x6F4724CA)
    check("A.6f472320 序言=55 8b ec 且 0x6f4724ca 回溯含入=0x6f472320", DATA[off_320 : off_320 + 3] == b"\x55\x8b\xec" and fe_4ca == 0x6F472320, f"find_entry(0x6f4724ca)=0x{fe_4ca or 0:x}")
    body_320, _ = func_body(0x6F472320)
    end_320 = body_320[-1][0] + body_320[-1][1]
    check("A.6f4724ca 落 [0x6f472320, 末条)", 0x6F472320 <= 0x6F4724CA < end_320, f"FUN_6f472320 体=[0x6f472320,0x{end_320:x}) 末条={ins_text(body_320[-1:])}")
    body_530, _ = func_body(0x6F472530)
    off_530 = va2off(SECS, 0x6F472530)
    end_530 = body_530[-1][0] + body_530[-1][1]
    check("A.6f472530 序言=55 8b ec 且 0x6f472765 含入", DATA[off_530 : off_530 + 3] == b"\x55\x8b\xec" and 0x6F472530 <= 0x6F472765 < end_530)
    emit(f"    FUN_6f472320 体=[0x6f472320,0x{end_320:x})（{len(body_320)} 条，末={ins_text(body_320[-1:])}）；FUN_6f472530 体=[0x6f472530,0x{end_530:x})（{len(body_530)} 条，末={ins_text(body_530[-1:])}）")
    emit(f"    FUN_6f472160 体=[0x6f472160,0x{end_160:x})（{len(body_160)} 条）——0x6f4724ca 不在其内＝jgap §Q5 摘要行『∈FUN_6f472160』失准坐实")
    emit("  [0x6f4724b0..0x6f4724e0 站邻域（0x6f4724ca∈FUN_6f472320 连续代码）]")
    for ln in ins_text(disasm(0x6F4724B0, 0x30)):
        emit("    " + ln)
    body_180, _ = func_body(0x6F473180)
    end_180 = body_180[-1][0] + body_180[-1][1]
    emit(f"  FUN_6f473180 体=[0x6f473180,0x{end_180:x}) {len(body_180)} 条（末={ins_text(body_180[-1:])}）；0x6f473a70 刷写原语起于其后")
    check("A.6f473180 体止于 0x6f473a70 前", 0x6F473180 < end_180 <= 0x6F473A70)

    # ================= B tile 核 FUN_6f473180 全体 =================
    emit("")
    emit("-- B tile 核 FUN_6f473180 全体逐句（刷写站实参推导）--")
    for ln in ins_text(body_180):
        emit("    " + ln)
    emit("  [体刷写站回溯推参窗口（各站前 14 条）]")
    SITES_BODY = [0x6F473355, 0x6F47336E, 0x6F473382, 0x6F47339E, 0x6F4733B3, 0x6F473983]
    SITES_ALL = [0x6F473355, 0x6F47336E, 0x6F473382, 0x6F47339E, 0x6F4733B3, 0x6F473983, 0x6F473A5A]
    site_calls = [body_180[k][0] for k, (a, sz, m, o) in enumerate(body_180) if m == "call" and o == "0x6f473a70"]
    check("B.体内 0x6f473a70 调用站恰 6 且站址对合（0x6f473a5a 归属见 B2）", len(site_calls) == 6 and site_calls == SITES_BODY, f"站={[hex(x) for x in site_calls]}")
    for s in SITES_ALL:
        emit(f"    -- 站 0x{s:x} --")
        for ln in push_context(s, 14):
            emit("      " + ln)
    # ---- B2 站 7 含入体 FUN_6f473a10（jgap 粗区间『∈6f473180』归属细化） ----
    emit("  [B2 站 0x6f473a5a 含入体 FUN_6f473a10 全体]")
    body_a10, _ = func_body(0x6F473A10)
    for ln in ins_text(body_a10):
        emit("    " + ln)
    end_a10 = body_a10[-1][0] + body_a10[-1][1]
    check("B2.0x6f473a5a∈FUN_6f473a10 且体在 [0x6f473a0f,0x6f473a70) 内", 0x6F473A10 <= 0x6F473A5A < end_a10 and 0x6F473A0F <= 0x6F473A10 and end_a10 <= 0x6F473A70, f"体=[0x6f473a10,0x{end_a10:x}) 末={ins_text(body_a10[-1:])}")
    e8_a10 = e8_callers(0x6F473A10)
    check("B2.FUN_6f473a10 零 E8 调用者（负观察＝指针/vt 调用面，N9 通道）", len(e8_a10) == 0, f"E8={len(e8_a10)}")
    for x in e8_a10:
        emit(f"    调用站 0x{x:x}（含入=0x{find_entry(x) or 0:x}）邻域：")
        for ln in ins_text(disasm(max(x - 0x18, 0x6F001000), 0x30)):
            emit("      " + ln)
    emit(f"    体 0x6fbb81e0 引用站：{[hex(a) for a, sz, m, o in body_180 if '0x6fbb81e0' in o]}")
    emit(f"    体 0x6fbede70/74 引用站：{[hex(a) for a, sz, m, o in body_180 if '0x6fbede7' in o]}")
    emit(f"    体 0x6f1ce680 调用站：{[hex(a) for a, sz, m, o in body_180 if m == 'call' and o == '0x6f1ce680']}")
    emit(f"    体软浮点站（0x6f0529d0/0x6f0528b0/0x6f053df0/0x6f0527d0/0x6f0527e0）：{[hex(a) for a, sz, m, o in body_180 if m == 'call' and o in ('0x6f0529d0', '0x6f0528b0', '0x6f053df0', '0x6f0527d0', '0x6f0527e0')]}")

    # ================= C 0x6f473a70 行填调用面 ABI =================
    emit("")
    emit("-- C 0x6f473a70 行填两 callee 调用面 ABI --")
    body_a70, _ = func_body(0x6F473A70)
    for ln in ins_text(body_a70):
        emit("    " + ln)
    set_site = next((a for a, sz, m, o in body_a70 if m == "call" and o == "0x6f2332d0"), None)
    clr_site = next((a for a, sz, m, o in body_a70 if m == "call" and o == "0x6f2334f0"), None)
    check("C.行填两 callee 各恰一站", set_site is not None and clr_site is not None, f"set=0x{set_site or 0:x} clr=0x{clr_site or 0:x}")
    if set_site:
        emit(f"  [置位行填站 0x{set_site:x} 前 12 条]")
        for ln in push_context(set_site, 12):
            emit("    " + ln)
    if clr_site:
        emit(f"  [清位行填站 0x{clr_site:x} 前 12 条]")
        for ln in push_context(clr_site, 12):
            emit("    " + ln)

    # ================= D 行填两 callee 全体 =================
    emit("")
    emit("-- D 行填两 callee FUN_6f2332d0/FUN_6f2334f0 全体（雾格 per-cell 值语义）--")
    for entry, tag in ((0x6F2332D0, "FUN_6f2332d0（置位支行填）"), (0x6F2334F0, "FUN_6f2334f0（清位支行填）")):
        emit(f"  [{tag} 全体]")
        bd, _ = func_body(entry)
        for ln in ins_text(bd):
            emit("    " + ln)
        emit(f"    体=[0x{entry:x},0x{bd[-1][0]+bd[-1][1]:x}) {len(bd)} 条 末={ins_text(bd[-1:])}")
        e8 = e8_callers(entry)
        check(f"D.0x{entry:x} E8 调用者≥1", len(e8) >= 1, f"{[hex(x) for x in e8]}")

    # ================= E 0x6f1ce680 原点/缩放 =================
    emit("")
    emit("-- E 0x6f1ce680 网格原点/缩放读核全体（坐标变换面）--")
    body_ce, _ = func_body(0x6F1CE680)
    for ln in ins_text(body_ce):
        emit("    " + ln)
    emit(f"    体=[0x6f1ce680,0x{body_ce[-1][0]+body_ce[-1][1]:x}) {len(body_ce)} 条 末={ins_text(body_ce[-1:])}")
    e8_ce = e8_callers(0x6F1CE680)
    check("E.0x6f1ce680 E8 调用者≥1", len(e8_ce) >= 1, f"共 {len(e8_ce)} 站：{[hex(x) for x in e8_ce[:24]]}{'…' if len(e8_ce) > 24 else ''}")

    # ================= F 布防回调 FUN_6f472880 =================
    emit("")
    emit("-- F 布防回调 FUN_6f472880 全体（0x4fb0000 空间枚举 visitor）--")
    body_cb, _ = func_body(0x6F472880)
    for ln in ins_text(body_cb):
        emit("    " + ln)
    emit(f"    体=[0x6f472880,0x{body_cb[-1][0]+body_cb[-1][1]:x}) {len(body_cb)} 条 末={ins_text(body_cb[-1:])}")
    refs_cb = dword_sites(0x6F472880)
    check("F.0x6f472880 dword 引用面（登记站）", len(refs_cb) >= 3, f"{[hex(x) for x in refs_cb]}")

    # ================= G blight 域 vt 全槽 + ctor =================
    emit("")
    emit("-- G blight 域 vt 0x6f9adca0 槽表（64 槽）+ COL 解析 + 环分发器面（④序列化环）--")
    slots = [(i, r32(DATA, SECS, BLIGHT_VT + i * 4)) for i in range(64)]
    for i, v in slots:
        emit(f"    slot{i:>2} (+0x{i*4:02x}) = 0x{v:x}")
    check("G.+0x50==0x6f473110（七字段写体在带内）", r32(DATA, SECS, BLIGHT_VT + 0x50) == 0x6F473110)
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva_t, vsize_t, raw_t, rsize_t = tsec
    tend_t = sva_t + min(vsize_t, rsize_t)

    def in_text(v):
        return sva_t <= v < tend_t

    # COL→TD→类名解析（vt 带内全部非 .text 指针；MSVC x86 COL: +0xc=TD, TD+8=名串）
    emit("  [COL→TD→类名（带内非 .text 指针逐个）]")
    for i, v in slots:
        if in_text(v):
            continue
        try:
            td = r32(DATA, SECS, v + 0xC)
            name_bytes = DATA[va2off(SECS, td + 8) : va2off(SECS, td + 8) + 64]
            name = name_bytes.split(b"\0", 1)[0].decode("ascii", "replace")
            emit(f"    slot{i} 0x{v:x}（COL 候选）→ TD=0x{td:x} → 名={name!r}")
        except Exception as exc:
            emit(f"    slot{i} 0x{v:x}（COL 解析失败：{exc}）")
    # 环分发器：slot16/17（1025-id 分块环）与 slot19（ref 走查）的 E8 调用者
    for fn, tag in ((0x6F4730D0, "slot+0x40 环（0xd0000..0xd0400 call [vt+0x50]）"), (0x6F472F00, "slot+0x44 环（call [vt+0x54]）"), (0x6F472A20, "slot+0x4c ref 走查（{+0x20,+0x38,+0x3c,+0x44,+0x4c,+0x54,+0x58}）"), (0x6F472930, "[+0x54] inc 写体")):
        e8 = e8_callers(fn)
        emit(f"  [{tag}] 0x{fn:x} E8 调用者 {len(e8)} 站：{[hex(x) for x in e8[:16]]}{'…' if len(e8) > 16 else ''}")
        for x in e8[:4]:
            emit(f"    站 0x{x:x}（含入=0x{find_entry(x) or 0:x}）邻域：")
            for ln in ins_text(disasm(max(x - 0x14, sva_t), 0x2C)):
                emit("      " + ln)
    emit("  [FUN_6f472930 全体（[+0x54] inc 写体）]")
    bd_2930, _ = func_body(0x6F472930)
    for ln in ins_text(bd_2930):
        emit("    " + ln)
    # N 段：CEffectBlight 配套体级（LOAD 对偶/工厂四CC/移除 stat 族/walker 原语/前类 COL）
    emit("  [N1 FUN_6f472f40 全体（vt+0x4c LOAD 对偶候选）]")
    bd_f40, tr_f40 = func_body(0x6F472F40, cap=0x200)
    for ln in ins_text(bd_f40):
        emit("    " + ln)
    emit(f"    体=[0x6f472f40,0x{bd_f40[-1][0]+bd_f40[-1][1]:x}) {len(bd_f40)} 条{' cap截断' if tr_f40 else ''}")
    emit("  [N2 四CC 0x58626c69（'Xbli'，CEffectBlight 注册键）.text 站表]")
    st_xbli = dword_sites(0x58626C69)
    emit(f"    站表（{len(st_xbli)} 站）：{[hex(x) for x in st_xbli]}")
    for st in st_xbli[:8]:
        emit(f"    -- 站 0x{st:x}（含入=0x{find_entry(st) or 0:x}）邻域 --")
        for ln in ins_text(disasm(max(st - 0x20, sva_t), 0x48)):
            emit("      " + ln)
    emit("  [N3 FUN_6f473b10 全体（FUN_6f472930 的带内调用宿主）]")
    bd_b10, tr_b10 = func_body(0x6F473B10, cap=0x200)
    for ln in ins_text(bd_b10):
        emit("    " + ln)
    emit(f"    体=[0x6f473b10,0x{bd_b10[-1][0]+bd_b10[-1][1]:x}) {len(bd_b10)} 条{' cap截断' if tr_b10 else ''}")
    for entry, cap, tag in ((0x6F472BF0, 0x200, "N4 FUN_6f472bf0（移除 stat tag ①/调用 6f472930）"), (0x6F472BD0, 0x120, "N5 FUN_6f472bd0（移除 stat tag ②）"), (0x6F472D60, 0x80, "N6 FUN_6f472d60（flag 槽置 1）"), (0x6F039810, 0x80, "N7 FUN_6f039810（ref 走查原语①）"), (0x6F03AC00, 0x80, "N8 FUN_6f03ac00（ref 走查原语②）")):
        emit(f"  [{tag} 全体]")
        bd, tr = func_body(entry, cap=cap)
        for ln in ins_text(bd):
            emit("    " + ln)
        tail = ins_text(bd[-1:]) if bd else ["<空>"]
        emit(f"    体=[0x{entry:x},0x{bd[-1][0]+bd[-1][1]:x}) {len(bd)} 条{' cap截断' if tr else ''} 末={tail}")
    emit("  [N9 FUN_6f473a10 dword/E9 引用面（零 E8 的补通道）]")
    emit(f"    .text dword 站：{[hex(x) for x in dword_sites(0x6F473A10)]}")
    e9_a10 = e9_jumpers(0x6F473A10)
    emit(f"    .text E9 尾跳站：{[hex(x) for x in e9_a10]}")
    check("N9.FUN_6f473a10 三通道零引用（死码/编辑器残面候选登记）", not dword_sites(0x6F473A10) and not e9_a10)
    emit("  [N11 CEffectBlight 工厂链：ctor FUN_6f471e70＋生成器 create FUN_6f472c80]")
    for entry, cap, tag in ((0x6F471E70, 0x200, "FUN_6f471e70（CEffectBlight ctor，站 0x6f471ece 写 vt）"), (0x6F471E20, 0x80, "FUN_6f471e20（InstanceGenerator<CEffectBlight> ctor）"), (0x6F472C80, 0x200, "FUN_6f472c80（生成器 create 槽）")):
        emit(f"  [{tag} 全体]")
        bd, tr = func_body(entry, cap=cap)
        for ln in ins_text(bd):
            emit("    " + ln)
        tail = ins_text(bd[-1:]) if bd else ["<空>"]
        emit(f"    体=[0x{entry:x},0x{bd[-1][0]+bd[-1][1]:x}) {len(bd)} 条{' cap截断' if tr else ''} 末={tail}")
    e8_2c80 = e8_callers(0x6F472C80)
    emit(f"    FUN_6f472c80 E8 调用者 {len(e8_2c80)} 站：{[hex(x) for x in e8_2c80]}")
    for x in e8_2c80[:8]:
        emit(f"    站 0x{x:x}（含入=0x{find_entry(x) or 0:x}）邻域：")
        for ln in ins_text(disasm(max(x - 0x18, sva_t), 0x30)):
            emit("      " + ln)
    # N12：IsPointBlighted 读侧（U3 建造面定谳锚）
    emit("  [N12 IsPointBlighted 0x6f1e8250（(RR)B）＋寻路位读核 FUN_6f030e80]")
    for entry, tag in ((0x6F1E8250, "IsPointBlighted native"), (0x6F030E80, "FUN_6f030e80（寻路位读核）")):
        emit(f"  [{tag} 全体]")
        bd, tr = func_body(entry, cap=0x200)
        for ln in ins_text(bd):
            emit("    " + ln)
        tail = ins_text(bd[-1:]) if bd else ["<空>"]
        emit(f"    体=[0x{entry:x},0x{bd[-1][0]+bd[-1][1]:x}) {len(bd)} 条{' cap截断' if tr else ''} 末={tail}")
    emit("  [FUN_6f030e80 E8 调用者站表（0x20 位读者＝建造/查询消费面）]")
    e8_e80 = e8_callers(0x6F030E80)
    emit(f"    共 {len(e8_e80)} 站：{[hex(x) for x in e8_e80]}")
    sites_20 = []
    for x in e8_e80:
        seg = disasm(max(x - 0x14, sva_t), 0x18)
        if any(m == "push" and o == "0x20" for a, sz, m, o in seg):
            sites_20.append(x)
    check("N12.FUN_6f030e80 调用者中 push 0x20 位读者≥1（blight 位读面）", len(sites_20) >= 1, f"0x20 位站 {[hex(x) for x in sites_20]}（全 {len(e8_e80)} 站）")
    for x in sites_20[:8]:
        emit(f"    -- 0x20 位读者站 0x{x:x}（含入=0x{find_entry(x) or 0:x}）邻域 --")
        for ln in ins_text(disasm(max(x - 0x18, sva_t), 0x30)):
            emit("      " + ln)
    emit("  [N10 前类 COL 0x6fa906c8→TD→类名]")
    try:
        td_p = r32(DATA, SECS, 0x6FA906C8 + 0xC)
        nb = DATA[va2off(SECS, td_p + 8) : va2off(SECS, td_p + 8) + 64]
        emit(f"    TD=0x{td_p:x} → 名={nb.split(b'\x00', 1)[0].decode('ascii', 'replace')!r}")
    except Exception as exc:
        emit(f"    解析失败：{exc}")
    emit("  [vt 基址候选站邻域（0x6f9adc98×2 / 0x6f9adca8×1）]")
    for cand in (0x6F9ADC98, 0x6F9ADCA8):
        for st in dword_sites(cand):
            emit(f"    -- 0x{cand:x} 站 0x{st:x}（含入=0x{find_entry(st) or 0:x}）--")
            for ln in ins_text(disasm(max(st - 0x20, sva_t), 0x48)):
                emit("      " + ln)
    emit("  [vt 槽体转录（每槽 ≤0x140B func_body；非 .text 跳过；cap 截断标注）]")
    for i, v in slots:
        if not in_text(v):
            continue
        bd, tr = func_body(v, cap=0x140)
        tail = ins_text(bd[-1:]) if bd else ["<空>"]
        emit(f"    -- slot{i} 0x{v:x}（{len(bd)} 条{' cap截断' if tr else ''}，末={tail}）--")
        for ln in ins_text(bd):
            emit("      " + ln)

    # ================= H 0x4fb0000 全站表 =================
    emit("")
    emit("-- H 0x4fb0000 可破坏物分类掩码全 .text 站表（⑤消费域）--")
    st4fb = dword_sites(0x04FB0000)
    check("H.0x4fb0000 .text 站表≥3", len(st4fb) >= 3, f"共 {len(st4fb)} 站")
    emit(f"    站表（{len(st4fb)} 站）：{[hex(x) for x in st4fb]}")
    for st in st4fb:
        ent = find_entry(st)
        emit(f"    -- 站 0x{st:x}（含入=0x{ent or 0:x}）--")
        for ln in ins_text(disasm(max(st - 0x18, sva_t), 0x38)):
            emit("      " + ln)

    # ================= I 0x6fbb81e0/0x6fbb81d4 引用与初始化 =================
    emit("")
    emit("-- I 0x6fbb81e0（tile 核软乘常量）值定谳：引用站＋CRT 初始化站 --")
    st_e0 = dword_sites(0x6FBB81E0)
    check("I.0x6fbb81e0 .text 引用站≥1", len(st_e0) >= 1, f"{[hex(x) for x in st_e0]}")
    for st in st_e0:
        emit(f"    -- 0x6fbb81e0 站 0x{st:x}（含入=0x{find_entry(st) or 0:x}）前 8 条＋后 8 条 --")
        seg = disasm(max(st - 0x14, sva_t), 0x34)
        for ln in ins_text(seg):
            emit("      " + ln)
    st_d4 = dword_sites(0x6FBB81D4)
    emit(f"    0x6fbb81d4（=0.0f 阈，e0328 item5/jgap Q3 先验）.text 站表（{len(st_d4)} 站）：{[hex(x) for x in st_d4]}")
    st_1d0 = dword_sites(0x6FBB81D0)
    emit(f"    0x6fbb81d0（=-1.0f）.text 站表（{len(st_1d0)} 站）：{[hex(x) for x in st_1d0]}")

    # ================= J 查询槽消费面（U3 建造联动接口） =================
    emit("")
    emit("-- J blight 查询槽带外消费面（vt 槽 E8 调用者带外站＝U3 联动接口）--")
    for i, v in slots:
        if not in_text(v):
            continue
        e8 = e8_callers(v)
        outside = [x for x in e8 if not (BAND_LO <= x < BAND_HI)]
        if outside:
            emit(f"    slot{i} 0x{v:x}：E8 共 {len(e8)} 站，带外 {len(outside)} 站 {['0x%x' % x for x in outside[:12]]}{'…' if len(outside) > 12 else ''}")

    # ================= K 七字段写方普查 =================
    emit("")
    emit("-- K blight 带内七字段写方普查（0x6f472000..0x6f474000；④语义面）--")
    band_off = va2off(SECS, BAND_LO)
    band_code = DATA[band_off : va2off(SECS, BAND_HI)]
    entries = []
    for o in range(1, len(band_code) - 4):
        if band_code[o : o + 3] == b"\x55\x8b\xec" and band_code[o - 1] == 0xCC:
            entries.append(BAND_LO + o)
    emit(f"    带内规范入口 {len(entries)} 个：{[hex(x) for x in entries]}")
    writes = {fo: [] for fo in FIELD_OFFS}
    reads = {fo: [] for fo in FIELD_OFFS}
    for e in entries:
        bd, _ = func_body(e, cap=0x800)
        for a, sz, m, o in bd:
            fs = field_station(o)
            if fs is None:
                continue
            fo, is_dest = fs
            if fo not in FIELD_OFFS:
                continue
            stripped = o.replace(" ", "")
            if is_dest:
                writes[fo].append((e, a, f"{m} {o}"))
            elif m == "mov" and stripped.count(",") == 1 and stripped.split(",")[1].startswith("["):
                reads[fo].append((e, a, f"{m} {o}"))
    for fo in FIELD_OFFS:
        ws = writes[fo]
        emit(f"    [+0x{fo:x}] 写站 {len(ws)} 处：")
        for e, a, t in ws:
            emit(f"      0x{a:x} (∈0x{e:x}): {t}")
        rs = reads[fo]
        emit(f"    [+0x{fo:x}] 读站 {len(rs)} 处（前 16）：")
        for e, a, t in rs[:16]:
            emit(f"      0x{a:x} (∈0x{e:x}): {t}")

    # ================= L 访谈链：0x6f6a63f0（visitor 动作）/0x6f6a4440/0x6f1df8d0 =================
    emit("")
    emit("-- L 空间枚举访谈链体级（⑤消费域动作面＋U3 联动）--")
    for entry, cap, tag in ((0x6F6A63F0, 0x300, "FUN_6f6a63f0（visitor 动作核）"), (0x6F6A4440, 0x80, "FUN_6f6a4440（回调前置无参取数）"), (0x6F1DF8D0, 0xC0, "FUN_6f1df8d0（EnumDestructablesInRect visitor）")):
        emit(f"  [{tag} 全体]")
        bd, tr = func_body(entry, cap=cap)
        for ln in ins_text(bd):
            emit("    " + ln)
        tail = ins_text(bd[-1:]) if bd else ["<空>"]
        emit(f"    体=[0x{entry:x},0x{bd[-1][0]+bd[-1][1]:x}) {len(bd)} 条{' cap截断' if tr else ''} 末={tail}")
    emit("  [native_table 对合] 0x6f1e0140/0x6f1e01d9 站归属：")
    sys.path.insert(0, os.path.join("crates", "war3", "src", "jass"))
    try:
        from probe_e0324_doodad_audio_static import parse_native_table
        tbl = parse_native_table("crates/war3/src/jass/native_table.rs")
        for nm, info in tbl.items():
            va = info[0]
            if va in (0x6F1E0140, 0x6F1DF8D0) or 0x6F1E0140 <= va <= 0x6F1E0250:
                emit(f"    {nm} = 0x{va:x}")
    except Exception as exc:
        emit(f"    <native_table 不可用：{exc}>")

    # ================= M vt 基候选扫描（ctor 面） =================
    emit("")
    emit("-- M vt 基候选与 ctor 面（0x6f9adca0 全文件零字面量站的替代通道）--")
    emit("    vt 带邻域 dword dump（0x6f9adc80..0x6f9add00）：")
    for va in range(0x6F9ADC80, 0x6F9ADD00, 4):
        emit(f"    0x{va:x} = 0x{r32(DATA, SECS, va):x}")
    base_cands = []
    tsec2 = [s for s in SECS if s[0] == ".text"][0]
    _, sva2, vsize2, raw2, rsize2 = tsec2
    code2 = DATA[raw2 : raw2 + min(vsize2, rsize2)]
    for cand in range(0x6F9ADC80, 0x6F9ADD04, 4):
        pat = struct.pack("<I", cand)
        n = len(re.findall(re.escape(pat), code2))
        if n:
            base_cands.append((cand, n))
    check("M.vt 带邻域 .text 基址候选=0（vt 由基类链/表间接安装＝负观察登记）" if not base_cands else "M.vt 带邻域 .text 基址候选", True, f"候选={[('0x%x' % c, n) for c, n in base_cands]}")
    for probe_vt, tag in ((0x6F950BD0, "slot3 析构所写基类 vt 0x6f950bd0"), (0x6F95214C, "slot3 前置写 0x6f95214c")):
        sts = dword_sites(probe_vt)
        emit(f"    {tag}：.text 站 {len(sts)} 处 {[hex(x) for x in sts[:10]]}{'…' if len(sts) > 10 else ''}")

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
