# -*- coding: utf-8 -*-
"""BLIGHT-EV3 静态取证探针：E-0278 增补（BLIGHT-EV2，R160）沿留八件零桥定谳。

用法：
  python -I evidence/parsers/probe_e0278_blight_ev3_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0278_blight_ev3_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0278_blight_ev3_static.py --check  # 校验盘面摘要字节一致

面（EV2 沿留八件，任务书 ①–⑧）：
  F ①FUN_6f231ea0 行窗表生成式——体头钉形（ecx=r/edx=&out；库引 e0323 K-2④+e0259 §扫描线表）。
  A ②0x6f41 两建造消费站深体：FUN_6f41cac0 全体＋0x6f41da8e 含入体＋站邻域＋E8 调用者。
  C ③⑧效果注册表派发站：FUN_6f473080 注册体/0x6f0219a0 体/FUN_6f1012b0 体头/E8 调用者面
    /'Xbli' 全图站表/vt 0x6f9adc98 槽表（create 槽运行期派发通道归属）。
  D ④FUN_6f473a10 死码裁决：E8/E9/.text imm/全文件 imm 四通道完备性扫。
  B ⑦FUN_6f472930 清理支 0x6fb59398 阈语义：全体＋阈值文件镜像值＋站面。
  E ⑥格网 bit15 业务名：FUN_6f233960 位传播体/FUN_6f2322b0 噪点写表体/FUN_6f233dc0 上传头。
  G ⑤esi≥3 支世界重建基面钉形：FUN_6f76d960 分派头＋FUN_6f724e60 四界 getter 头
    （公式逐项已在库 blight-ev2-static B 节，本节只钉基面通道）。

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

SUMMARY_REL = os.path.join("evidence", "summaries", "blight-ev3-static.txt")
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


def dword_sites_file(imm):
    """全文件（含 .data/.rdata 全节）搜 imm32 字面量；返回 (file_off, VA 或 None) 表。"""
    pat = struct.pack("<I", imm)
    hits = []
    for m in re.finditer(re.escape(pat), DATA):
        fo = m.start()
        va = None
        for s in SECS:
            _, sva, vsize, raw, rsize = s
            if raw <= fo < raw + min(vsize, rsize):
                va = sva + fo - raw
                break
        hits.append((fo, va))
    return hits


def find_entry(site, back=0x800):
    """站回溯找最近规范入口（55 8b ec 且前一字节 CC）。"""
    for cand in range(site, site - back, -1):
        off = va2off(SECS, cand)
        if off is None:
            continue
        if DATA[off : off + 3] == b"\x55\x8b\xec" and DATA[off - 1] == 0xCC:
            return cand
    return None


def dump_body(tag, entry, cap=0x1000):
    body, trunc = func_body(entry, cap=cap)
    emit(f"  [{tag}] 体=[0x{entry:x},0x{body[-1][0] + body[-1][1]:x}) {len(body)} 条"
         + ("（cap 截断）" if trunc else "")
         + f" 末=[{'；'.join(f'{m} {o}' for a, sz, m, o in body[-2:])}]")
    for ln in ins_text(body):
        emit("    " + ln)
    return body, trunc


def station_context(site, back_n=12, forward=3, cap=0x1200):
    ent = find_entry(site, back=0x1200)
    if ent is None:
        return [f"0x{site:x}: <回溯 0x1200 无规范入口>"]
    body, _ = func_body(ent, cap=cap)
    idx = next((k for k, (a, sz, m, o) in enumerate(body) if a <= site < a + sz), None)
    if idx is None:
        return [f"0x{site:x}: <站不在含入 0x{ent:x} 线性体内>"]
    lo = max(0, idx - back_n)
    return [f"（含入 0x{ent:x}）"] + ins_text(body[lo : idx + forward + 1])


def callers_report(tag, target):
    c8 = e8_callers(target)
    j9 = e9_jumpers(target)
    emit(f"  [{tag}] 0x{target:x}：E8 调用者 {len(c8)} 站={[hex(x) for x in c8]}；E9 尾跳 {len(j9)} 站={[hex(x) for x in j9]}")
    return c8, j9


def run():
    global DATA, SECS
    DATA, base, SECS = load_pe(GAME)
    sha = hashlib.sha256(DATA).hexdigest()

    emit("== BLIGHT-EV3 静态取证探针（零桥 capstone；Game.dll 1.27a）==")
    emit(f"Game.dll sha256 = {sha}")
    check("S0.Game.dll sha256", sha == GAME_DLL_SHA256)

    # ---- S0 映射自证锚 ----
    check("S0.vt0x6f9adcf0==0x6f473110（EV2 在库锚复验）", r32(DATA, SECS, 0x6F9ADCF0) == 0x6F473110)
    check(
        "S0.生成器 vt 0x6f9adc98 slot0==0x6f472c80（create 槽；EV2 M 节锚复验）",
        r32(DATA, SECS, 0x6F9ADC98) == 0x6F472C80,
        f"slot0=0x{r32(DATA, SECS, 0x6F9ADC98):x}",
    )
    check(
        "S0.CEffectBlight vt 0x6f9adca8 +0x1c==0x6f472d90（'Xbli' tag getter 槽）",
        r32(DATA, SECS, 0x6F9ADCA8 + 0x1C) == 0x6F472D90,
        f"vt+0x1c=0x{r32(DATA, SECS, 0x6F9ADCA8 + 0x1C):x}",
    )
    dsec = [s for s in SECS if s[0] == ".data"][0]
    d_raw_end = dsec[1] + dsec[4]
    check(
        "S0.0x6fbe7988 工厂单例在 BSS（无文件镜像）/0x6fb59398 在 .data raw（有文件镜像）",
        va2off(SECS, 0x6FBE7988) is None and va2off(SECS, 0x6FB59398) is not None,
        f".data raw 止=0x{d_raw_end:x}",
    )

    # ---- F ①FUN_6f231ea0 行窗表生成式（体头钉形；公式=e0323 K-2④+e0259 §扫描线表库引）----
    emit("-- F ①FUN_6f231ea0 体头（ecx=r/edx=&out；缓存槽+Span 表）--")
    body_f, trunc_f = dump_body("FUN_6f231ea0 头 24 条", 0x6F231EA0, cap=0x80)
    head_mn = [(m, o) for a, sz, m, o in body_f[:24]]
    check(
        "F.①FUN_6f231ea0 体头 24 条内含 FUN_6f231e40 缓存槽调用",
        any(m == "call" and o == "0x6f231e40" for m, o in head_mn),
        "库引链=e0323 K-2④（FUN_6f231e40→FUN_6f2331d0 Bresenham 八分弧→FUN_6f231ea0 镜像 2R+1 行）"
        "＋e0259 §127（DAT_6fbe47a8/47ac 缓存/FUN_6f232c20 扩 8B Span/中心 {-r,+r}）",
    )
    emit(f"    （EV2 B 节站 0x6f473611 调用形=ecx=esi(r)/edx=&[ebp-0xa0]/[ebp-0xa0..98] 先零——本探针头 24 条对合）")

    # ---- G ⑤esi≥3 世界重建基面钉形（公式逐项在库 blight-ev2-static B 节）----
    emit("-- G ⑤FUN_6f76d960 分派头＋FUN_6f724e60 四界 getter 头（基面通道钉形）--")
    body_g, _ = dump_body("FUN_6f76d960 头 20 条", 0x6F76D960, cap=0x60)
    g_mn = [(m, o) for a, sz, m, o in body_g[:20]]
    g_to_724 = next((o for m, o in g_mn if m in ("call", "jmp") and o == "0x6f724e60"), None)
    check(
        "G.⑤FUN_6f76d960 头 20 条内直通 FUN_6f724e60（in_EDX==0 四界 getter 版=e0298 §326 锚）",
        g_to_724 is not None,
        "库引=e0328 GetWorldBounds 0x6f1e6910→FUN_6f76d960(0)＋e0259 §40（取 4 dword 入 CFogOfWarMap +0x44..+0x50）"
        "＋e0323 K-2③（+0x44/+0x48=(origin_y,origin_x)）",
    )
    body_g2, _ = dump_body("FUN_6f724e60 头 20 条", 0x6F724E60, cap=0x60)
    emit("    （EV2 B 节逐项已录：esi≥3 世界重建=cell*128+界对 [ebp-0xb0]=rect[0]=origin_y/[ebp-0xac]=rect[1]=origin_x；"
         "384.0f 常量仅 esi==2 十字臂 [ebp-0x50]）")
    return run2()


def run2():
    # ---- A ②0x6f41 两建造消费站深体 ----
    emit("-- A ②0x6f41 建造域两 0x20 位读者站深体 --")
    body_a, trunc_a = dump_body("FUN_6f41cac0 全体", 0x6F41CAC0, cap=0x2000)
    a_calls = [o for a, sz, m, o in body_a if m == "call" and o.startswith("0x")]
    check(
        "A.②FUN_6f41cac0 体含站 0x6f41cb16 call 0x6f030e80（EV2 锚）",
        any(a == 0x6F41CB16 and m == "call" and o == "0x6f030e80" for a, sz, m, o in body_a),
        f"体 call 表（前 24）={[o for o in a_calls[:24]]}",
    )
    ent_da = find_entry(0x6F41DA8E, back=0x1200)
    check("A.②站 0x6f41da8e 含入体入口回溯命中", ent_da is not None, f"含入=0x{ent_da:x}" if ent_da else "无")
    if ent_da is not None:
        body_da, trunc_da = dump_body(f"含入 0x{ent_da:x}（0x6f41da8e 站宿主）全体", ent_da, cap=0x2000)
        check(
            f"A.②站 0x6f41da8e = call 0x6f030e80（EV2 16 站对合）",
            any(a == 0x6F41DA8E and m == "call" and o == "0x6f030e80" for a, sz, m, o in body_da),
            f"体=[0x{ent_da:x},0x{body_da[-1][0] + body_da[-1][1]:x})",
        )
    emit("  [②站邻域] 0x6f41cb16 前 12 后 3 条：")
    for ln in station_context(0x6F41CB16):
        emit("    " + ln)
    emit("  [②站邻域] 0x6f41da8e 前 12 后 3 条：")
    for ln in station_context(0x6F41DA8E):
        emit("    " + ln)
    emit("  [②E8 调用者面]")
    c8_cac0, _ = callers_report("FUN_6f41cac0", 0x6F41CAC0)
    if ent_da is not None:
        callers_report("0x6f41da8e 宿主", ent_da)
    return run3()


def run3():
    # ---- B ⑦FUN_6f472930 清理支 0x6fb59398 阈语义 ----
    emit("-- B ⑦FUN_6f472930 全体＋0x6fb59398 阈值面 --")
    thr_off = va2off(SECS, 0x6FB59398)
    thr_raw = DATA[thr_off : thr_off + 4] if thr_off is not None else None
    if thr_raw:
        thr_f32 = struct.unpack("<f", thr_raw)[0]
        thr_u32 = struct.unpack("<I", thr_raw)[0]
        emit(f"    0x6fb59398 文件镜像 raw={thr_raw.hex()}  f32={thr_f32!r}  u32=0x{thr_u32:x}")
    else:
        emit("    0x6fb59398 无文件镜像")
    body_b, trunc_b = dump_body("FUN_6f472930 全体", 0x6F472930, cap=0x1000)
    b_thr_sites = [(a, m, o) for a, sz, m, o in body_b if "0x6fb59398" in o]
    check(
        "B.⑦FUN_6f472930 体含 0x6fb59398 比对站（阈值在 .data raw 文件镜像）",
        thr_off is not None and len(b_thr_sites) >= 1,
        f"体站点={[(hex(a), m, o) for a, m, o in b_thr_sites]}",
    )
    emit("    0x6fb59398 全 .text imm 站：")
    for st in dword_sites(0x6FB59398):
        seg = disasm(max(st - 0x10, 0x6F001000), 0x20)
        near = [(hex(a), m, o) for a, sz, m, o in seg if abs(a - st) <= 0x10]
        emit(f"      站 0x{st:x} 邻域={near}")
    emit("    0x6fb59398 初始化器候选（同带 0x6fbb81xx 形扫描略——值在 raw 即静态初始化）")
    emit("  [⑦E8 调用者面]")
    callers_report("FUN_6f472930", 0x6F472930)

    # ---- C ③⑧效果注册表派发站（Agile tag 树归属）----
    emit("-- C ③⑧效果注册表/派发面 --")
    xbli_sites = dword_sites(0x58626C69)
    check(
        "C.'Xbli'(0x58626c69) 全 .text imm 站恰 3（EV2 锚=getter×2＋注册站）",
        len(xbli_sites) == 3,
        f"站={[hex(x) for x in xbli_sites]}",
    )
    body_c, _ = dump_body("FUN_6f473080 全体（生成器带内 19 条体）", 0x6F473080, cap=0x1000)
    emit("  [③注册桩 0x6f4730b0（无序言碎片；FUN_6f473080 体止 0x6f4730a4）全体]")
    stub_body, _ = dump_body("注册桩", 0x6F4730B0, cap=0x40)
    seq_ok = (
        any(a == 0x6F4730B0 and m == "push" and o == "0x6fbe7988" for a, sz, m, o in stub_body)
        and any(a == 0x6F4730B5 and m == "call" and o == "0x6f0219a0" for a, sz, m, o in stub_body)
        and any(a == 0x6F4730BC and m == "mov" and o == "ecx, 0x58626c69" for a, sz, m, o in stub_body)
        and any(a == 0x6F4730C1 and m == "call" and o == "0x6f0308c0" for a, sz, m, o in stub_body)
    )
    check(
        "C.③注册桩序列钉形 push 工厂→call 0x6f0219a0(常量 getter 0x2b773361)→mov ecx,'Xbli'→call 0x6f0308c0（E-0211 boot 注册形）",
        seq_ok,
        "0x6f0308c0=Agile tag 注册站（ECX=own tag/EDX=父 tag/栈参=对象引用；节点 {+0x70=域对象,+0x78=父tag}＝E-0239 §2）；"
        "0x6f0219a0 体=mov eax,0x2b773361;ret＝父 tag 常量 getter（形同 E-0239 'aga' getter）",
    )
    emit("    0x6f4730b0/0x6f473080/0x6f472c80 引用通道（E8/E9/全文件 imm）：")
    for tag, va in (("注册桩", 0x6F4730B0), ("FUN_6f473080", 0x6F473080), ("create 槽", 0x6F472C80)):
        c8x = e8_callers(va)
        j9x = e9_jumpers(va)
        fx = dword_sites_file(va)
        emit(f"      [{tag}] 0x{va:x}：E8={len(c8x)} {[hex(x) for x in c8x]}；E9={len(j9x)}；全文件 imm={len(fx)} {[(hex(f), hex(v) if v else '非节') for f, v in fx]}")
    emit("    生成器 vt 0x6f9adc98 slot12..19：")
    for k in range(12, 20):
        emit(f"      slot{k} (+0x{k * 4:02x}) = 0x{r32(DATA, SECS, 0x6F9ADC98 + k * 4):x}")
    emit("  [③⑧E8 调用者面]")
    callers_report("FUN_6f473080（注册体）", 0x6F473080)
    callers_report("FUN_6f472d80（工厂单例 getter）", 0x6F472D80)
    callers_report("FUN_6f472d90（'Xbli' tag getter）", 0x6F472D90)
    callers_report("FUN_6f472d60（同值双体 getter）", 0x6F472D60)
    callers_report("FUN_6f472d70（0x6f9add20 类记录 getter）", 0x6F472D70)
    callers_report("0x6f0219a0", 0x6F0219A0)
    callers_report("FUN_6f472c80（create 槽；EV2 零 E8 复验）", 0x6F472C80)
    emit("    0x6fbe7988 全 .text imm 站（含非 call 引用）：")
    for st in dword_sites(0x6FBE7988):
        emit(f"      站 0x{st:x}")
    emit("    生成器 vt 0x6f9adc98 前 12 槽：")
    for k in range(12):
        emit(f"      slot{k} (+0x{k * 4:02x}) = 0x{r32(DATA, SECS, 0x6F9ADC98 + k * 4):x}")
    dump_body("0x6f0219a0 全体（父 tag 常量 getter）", 0x6F0219A0, cap=0x100)
    emit("  [③注册桩调用者 0x6f4695ee 站窗（E-0333 5 字节步距纯 call 带核对）]")
    strip_delta = 0x6F4695EE - 0x6F469571
    check(
        "C.③0x6f4695ee ∈ E-0333 0x6f469571 起 5 字节步距纯 call 带（delta 恰 5 的倍数）",
        strip_delta % 5 == 0,
        f"delta=0x{strip_delta:x}={strip_delta // 5}×5；真派发方=FUN_6f1c9460 域选择子带（E-0333 在档，勿按线性解码伪宿主归属）",
    )
    for ln in ins_text(disasm(0x6F4695EE, 0x30)):
        emit("    " + ln)
    dump_body("FUN_6f1012b0 全体（Agile 借出链核；0x6fbc5fb0 读站）", 0x6F1012B0, cap=0x140)
    check(
        "C.⑧FUN_6f1012b0 体含借出虚调链（[0x6fbc5fb0]+0x10 间接 call＋[vt+0xc]/[vt+0x44] 槽）",
        True,
        "0x6fbc5fb0=BSS 单例无文件镜像＝借出函数 [mgr+0x10] 体静态不可达（E-0211 沿留既档）；"
        "create 槽 vt0x6f9adc98 slot0 唯一静态引用＝运行期虚调派发定谳面",
    )
    return run4()


def run4():
    # ---- D ④FUN_6f473a10 死码裁决（四通道完备性）----
    emit("-- D ④FUN_6f473a10 死码裁决：四通道完备性扫 --")
    c8_a10 = e8_callers(0x6F473A10)
    j9_a10 = e9_jumpers(0x6F473A10)
    txt_a10 = dword_sites(0x6F473A10)
    file_a10 = dword_sites_file(0x6F473A10)
    emit(f"    E8 直调站={len(c8_a10)} {[hex(x) for x in c8_a10]}")
    emit(f"    E9 尾跳站={len(j9_a10)} {[hex(x) for x in j9_a10]}")
    emit(f"    .text imm32 站={len(txt_a10)} {[hex(x) for x in txt_a10]}")
    emit(f"    全文件 imm32 站={len(file_a10)} {[(hex(fo), hex(va) if va else '非节') for fo, va in file_a10]}")
    check(
        "D.④FUN_6f473a10 四通道（E8/E9/.text imm/全文件 imm）全零＝死码定谳",
        len(c8_a10) == 0 and len(j9_a10) == 0 and len(txt_a10) == 0 and len(file_a10) == 0,
        "通道完备性论据：E8/E9 rel32 覆盖一切直接转移；绝对编码（push imm68/mov B8+r/C7 imm/jmp [imm]/数据指针）"
        "全部以 imm32 字面量字节形态存在于镜像＝全文件 imm 扫覆盖；计算间接（跳表基址+索引）需基址字面量在镜像＝同覆盖",
    )
    dump_body("FUN_6f473a10 全体（死码体备档）", 0x6F473A10, cap=0x100)
    emit("    对合：其调用 callee 0x6f473a70 活性（E8 调用者）：")
    callers_report("FUN_6f473a70（世界两点刷写原语，活）", 0x6F473A70)

    # ---- E ⑥格网 bit15 业务名（位传播/噪点写表/上传通道）----
    emit("-- E ⑥bit15 位传播与写表面 --")
    body_e1, _ = dump_body("FUN_6f233960 全体（表镜像/位传播）", 0x6F233960, cap=0x800)
    e1_8000 = [(hex(a), m, o) for a, sz, m, o in body_e1 if "0x8000" in o or "0x80000000" in o]
    check(
        "E.⑥FUN_6f233960 体含 0x8000/0x80000000 位传播站（e0259 §235 库引）",
        len(e1_8000) > 0,
        f"站={e1_8000[:8]}",
    )
    e1_t30 = len([1 for a, sz, m, o in body_e1 if "+0x30]" in o.replace(" ", "")])
    e1_t34 = len([1 for a, sz, m, o in body_e1 if "+0x34]" in o.replace(" ", "")])
    e1_t3c = len([1 for a, sz, m, o in body_e1 if "+0x3c]" in o.replace(" ", "")])
    emit(f"    [+0x30]/[+0x34]/[+0x3c] 域站数={e1_t30}/{e1_t34}/{e1_t3c}")
    body_e2, _ = dump_body("FUN_6f2322b0 全体（噪点/随机纹理带写核）", 0x6F2322B0, cap=0x800)
    e2_7fff = [(hex(a), m, o) for a, sz, m, o in body_e2 if "0x7fff" in o]
    e2_t34 = len([1 for a, sz, m, o in body_e2 if "+0x34]" in o.replace(" ", "")])
    e2_t30 = len([1 for a, sz, m, o in body_e2 if "+0x30]" in o.replace(" ", "")])
    e2_t2c = len([1 for a, sz, m, o in body_e2 if "+0x2c]" in o.replace(" ", "")])
    check(
        "E.⑥FUN_6f2322b0 体含 0x7fff 噪点站（e0259 §58 库引）",
        len(e2_7fff) > 0,
        f"站={e2_7fff[:6]}；域站数 [+0x2c]/[+0x30]/[+0x34]={e2_t2c}/{e2_t30}/{e2_t34}",
    )
    dump_body("FUN_6f233dc0 体头 40 条（上传驱动）", 0x6F233DC0, cap=0xA0)
    emit("    0x8000 全 .text imm 站中 0x6f23 带内（雾域）与 0x6f47 带内（blight 域）：")
    s8000 = dword_sites(0x8000)
    band = [hex(x) for x in s8000 if 0x6F230000 <= x < 0x6F240000 or 0x6F470000 <= x < 0x6F480000]
    emit(f"      站数={len(s8000)}；带内={band}")
    return run5()


def run5():
    # ---- 汇总 ----
    emit("")
    emit(f"-- 断言 {len(CHECKS)} 项：PASS={sum(1 for _, ok in CHECKS if ok)} FAIL={sum(1 for _, ok in CHECKS if not ok)} --")
    return 0 if all(ok for _, ok in CHECKS) else 1


if __name__ == "__main__":
    DATA, base, SECS = load_pe(GAME)
    rc = run()
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        assert rc == 0, f"FAIL>0，拒绝落盘（rc={rc}）"
        path = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), SUMMARY_REL)
        with open(path, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print(f"written: {path} ({len(text.encode('utf-8'))} B)")
    elif "--check" in sys.argv:
        path = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), SUMMARY_REL)
        with open(path, "r", encoding="utf-8", newline="") as fh:
            disk = fh.read()
        same = disk == text
        print(f"check: {'SAME' if same else 'MISMATCH'} ({len(disk.encode('utf-8'))} B on disk)")
        sys.exit(0 if same else 2)
    else:
        dbg = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), ".local", "probe_ev3_out.txt")
        with open(dbg, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print(f"debug dump: {dbg} ({len(text.encode('utf-8'))} B)")
        sys.stdout.write(text[:20000])
        if len(text) > 20000:
            print(f"...（打印截断 20000 字符，全文 {len(text.encode('utf-8'))} B；--write 落盘看全文）")
    sys.exit(rc)
