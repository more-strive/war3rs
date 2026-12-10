#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0231_wsimsub2_ev_static.py — E-0231 增补（WSIM-EV2）静态取证探针（零桥 capstone 纯字节读）

R219 沿留三件续攻（同窗第二班；查库命中即引不重复取证：R219 WS1–WS5＋班十六..二十＋
E-0250 增补五/六＋E-0330 G2＋E-0327 D4.3）：
  §0 目标身份
  §A 族1 载体写方：[0x6fbb82bc] 读污点→[reg'+disp] 存站线性数据流扫描（disp∈{0x38,0x3c,
     0x40,0x44,0x48}；FUN_6f02cf00 零 +0x40 直写＝R219 负锚复核）＋构造带三体窗
     （FUN_6f02fb10/FUN_6f02cf00/FUN_6f038ad0）
  §B CAgentTimer 族槽2 订阅体逐类：TD 名含 'CAgentTimer' vtable 全表→槽表头 6 槽＋槽2 体
     （≤40 条）→落族路由判读素材（[0x6fbb82bc]/[0x6fbc5fb0]/族偏移引用面）
  §C CBhPoBehavior：slot18 体 0x6f102770 全文＋call 面；comp ctor 0x6f0fbc20 直接站
     （E-0250 锚）；弹道 comp ctor 0x6f0fbc20 对偶（R219 已档 2 站）
  §D FUN_6f0fa680 全文（0x6f0fa7b0 入口形）＋?$CSiDispatch@VCAgentTimer@@K@@ 0x6f952360 槽表
局限（如实）：污点扫描是函数内线性数据流（不跟 push/pop 中转副本、不跟间接转移后继、
  跨 call 即弃 caller-saved）；「某 disp 零污点写站」只在该意义下成立。
用法：
  python -I evidence/parsers/probe_e0231_wsimsub2_ev_static.py [--write]
  --write 仅在自检全 PASS 时写 evidence/summaries/e0231-wsimsub2-ev-static.txt（确定性输出）。
"""
import contextlib
import hashlib
import io
import re
import struct
import sys
from pathlib import Path

import capstone

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL  # noqa: E402
import probe_e0250g_agile as G  # noqa: E402
import probe_e0231_wsimsub_ev_static as W1  # noqa: E402  (rdata_scan/is_text/u32_at/sec_by_name)

GAME = ROOT / GAME_DLL_REL
SUMMARY_OUT = ROOT / "evidence" / "summaries" / "e0231-wsimsub2-ev-static.txt"

AGILE_MGR = 0x6FBB82BC
IPSE_SLOT = 0x6FBC5FB0
GATE = 0x6F02EFC0
MGR_WRAP_CTOR = 0x6F02FB10   # Agile 管理器 wrapper ctor（班十八）
MGR_CTOR = 0x6F02CF00        # Agile 管理器构造（班十八；R219 负锚体）
GEN_REG = 0x6F038AD0         # CAgentGenerator 注册（班十八/E-0211 勘误段）
FAM4_BITS = 0x6F0FA680
FAM4_ID = 0x6F0FA7B0
BHP_VFT = 0x6F960A98         # CBhPoBehavior（E-0250）
BHP_S18 = 0x6F102770
BHP_CTOR = 0x6F0FBC20        # CBhPoBehavior 构造（E-0250）
PRJ_CTOR = 0x6F0FBC40        # CBhPoProjectile 构造（E-0250/R219）
EXT_VFT = 0x6F952AA0         # CAgentTimerExtended（R219/刀12）
EXT_S2 = 0x6F0430D0
CSI_TIMER_VFT = 0x6F952360   # ?$CSiDispatch@VCAgentTimer@@K@@（R219 沿留④）
WATCH_DISPS = (0x38, 0x3C, 0x40, 0x44, 0x48)
GP = ("eax", "ecx", "edx", "ebx", "esi", "edi", "ebp", "esp")
CALLER_SAVED = ("eax", "ecx", "edx")


def parse_mem(op):
    """'dword ptr [ecx + 0x40]' → ('ecx', 0x40)；无 +disp → ('ecx', 0)；非寄存器基 → None。"""
    m = re.match(r"dword ptr \[([a-z]{3})(?: \+ (0x[0-9a-f]+))?\]$", op.strip())
    if not m:
        return None
    return m.group(1), int(m.group(2), 16) if m.group(2) else 0


def host_of(p, img, byte_off, needle_va):
    """字节位点→覆盖指令候选×宿主验证（prologue 序言回扫＋CC 锚点，sweep 须含覆盖起点）。"""
    import bisect
    for back in range(1, 8):
        st = byte_off - back
        if st < img.traw:
            continue
        g = img.decode(img.off2va(st), 16)
        if g is None or st + g.size <= byte_off or "0x%08x" % needle_va not in g.op_str:
            continue

        def ok(aoff):
            starts, failed = img.sweep(aoff, st + g.size)
            return (not failed) and img.off2va(st) in starts

        cand = []
        pro = img.prologue_entry(st)
        if pro is not None:
            cand.append(pro)
        idx = bisect.bisect_right(img.anchors, st) - 1
        cand.extend(img.anchors[max(0, idx - 16):idx + 1])
        seen = set()
        for aoff in cand:
            if aoff in seen:
                continue
            seen.add(aoff)
            if ok(aoff):
                return img.off2va(aoff), g
    return None, None


def sec_mgr_taint(p):
    """§A 族1 载体写方：污点扫描＋取址逃逸四站被调猎捕＋构造带三体窗。"""
    W = p.w
    img = p.img
    W("## §A 族1 载体（AgileMgr+0x40 指针槽）寄存器形写方")
    tb = img.data[img.traw:img.traw + img.tn]
    pat = struct.pack("<I", AGILE_MGR)
    entries = set()
    i = tb.find(pat)
    while i >= 0:
        ent, _g = host_of(p, img, img.traw + i, AGILE_MGR)
        if ent is not None:
            entries.add(ent)
        i = tb.find(pat, i + 1)
    entries = sorted(entries)
    W("  [0x%08x] disp32 读宿主 %d 个（污点扫描域）" % (AGILE_MGR, len(entries)))
    flagged = []
    for ent in entries:
        ins = p.fn_ins(ent)
        taint = {}
        for g in ins:
            mn = g.mnemonic
            ops = g.op_str
            if mn in ("call", "jmp") and not ops.startswith("0x"):
                for r in CALLER_SAVED:
                    taint.pop(r, None)
                continue
            if mn == "call":
                for r in CALLER_SAVED:
                    taint.pop(r, None)
                continue
            if mn == "mov" and "," in ops:
                dst, src = ops.split(",", 1)
                dst, src = dst.strip(), src.strip()
                if src == "dword ptr [0x%08x]" % AGILE_MGR and dst in GP:
                    taint[dst] = 0
                elif dst.startswith("dword ptr ["):
                    pm = parse_mem(dst.replace("dword ptr ", "", 1))
                    if pm and pm[0] in taint:
                        total = taint[pm[0]] + pm[1]
                        if total in WATCH_DISPS:
                            flagged.append((ent, g.address, ops, total))
                elif src in GP and dst in GP:
                    if src in taint:
                        taint[dst] = taint[src]
                    else:
                        taint.pop(dst, None)
                elif dst in GP:
                    taint.pop(dst, None)
            elif mn == "lea" and "," in ops:
                dst, src = ops.split(",", 1)
                dst = dst.strip()
                pm = parse_mem(src.strip())
                if pm and dst in GP:
                    taint[dst] = taint[pm[0]] + pm[1] if pm[0] in taint else None
                    if taint[dst] is None:
                        taint.pop(dst, None)
                elif dst in GP:
                    taint.pop(dst, None)
            elif mn == "pop" and ops.strip() in GP:
                taint.pop(ops.strip(), None)
            elif mn in ("xor", "sub") and ops.strip() == "%s, %s" % (ops.split(",")[0].strip(), ops.split(",")[1].strip()):
                taint.pop(ops.split(",")[0].strip(), None)
    W("  污点写站（disp∈{%s}）：%d" % (",".join("0x%x" % d for d in WATCH_DISPS), len(flagged)))
    for ent, site, ops, disp in sorted(flagged):
        W("    宿主 0x%08x  站 0x%08x  disp=0x%x  %s %s" % (ent, site, disp, "mov", ops))
    neg = [g for g in p.fn_ins(MGR_CTOR)
           if g.mnemonic == "mov" and g.op_str.startswith("dword ptr [") and "+ 0x40]" in g.op_str]
    W("  负锚复核：FUN_6f02cf00 内 [reg+0x40] 存站＝%d（R219＝0）" % len(neg))
    p.chk(len(neg) == 0, "d FUN_6f02cf00 零 [reg+0x40] 存站（R219 负锚）")
    W("  ---- §A2 取址逃逸四站被调猎捕（0x6fbb82fc 字面地址站；R219 E.1 四站定界收口）----")
    pat_fc = struct.pack("<I", 0x6FBB82FC)
    esc = []
    i = tb.find(pat_fc)
    while i >= 0:
        off = img.traw + i
        site_va = img.off2va(off)
        host, g = host_of(p, img, off, 0x6FBB82FC)
        ins_list = p.fn_ins(host) if host is not None else None
        nxt = None
        if ins_list:
            started = False
            for gg in ins_list:
                if not started and gg.address <= site_va and gg.address + gg.size > site_va:
                    started = True
                    continue
                if started and gg.mnemonic in ("call", "jmp"):
                    t = img.call_target(gg)
                    if t and re.match(r"0x[0-9a-f]{8}", t.split("→")[0]):
                        nxt = (gg.address, int(t.split("→")[0], 16), t)
                    break
        W("  站 0x%08x  宿主=%s  形=%s %s  下一直接转移=%s" % (
            site_va, "0x%08x" % host if host else "未定界",
            g.mnemonic if g else "?", g.op_str if g else "",
            ("0x%08x@0x%08x %s" % (nxt[1], nxt[0], nxt[2])) if nxt else "无"))
        if nxt:
            esc.append((site_va, host, nxt[1]))
        i = tb.find(pat_fc, i + 1)
    for site_va, host, callee in sorted(esc):
        W("  === 逃逸被调 0x%08x 头 30 条（站 0x%08x）===" % (callee, site_va))
        body = p.dump(callee, maxlines=30, title="escape callee")
        st = [gg for gg in body if gg.mnemonic == "mov" and gg.op_str.startswith("dword ptr [")]
        for gg in st[:8]:
            W("    [首存面] %s" % p.line(gg))
    W("  ---- §A3 构造带＋写方候选体窗 ----")
    for fn, tag, lim in ((MGR_WRAP_CTOR, "wrapper ctor", 60), (MGR_CTOR, "mgr ctor", 60),
                         (GEN_REG, "CAgentGenerator 注册", 80),
                         (0x6F031CE0, "'ipse' 会话创建体（E-0253；0x6f031d85 [edi+0x40] 存站归属裁断）", 130),
                         (0x6F03E790, "逃逸被调全文（三弹道带站共喂 &slot）", 220),
                         (0x6F001E80, "init 带站宿主（mov ecx,&slot）", 60)):
        W("  === FUN_%08x 体（%s，前 %d 条）===" % (fn, tag, lim))
        p.dump(fn, maxlines=lim, title=tag)
    W("")
    return entries, flagged

def sec_agenttimer(p, vts):
    """§B CAgentTimer 族槽2 订阅体逐类。"""
    W = p.w
    img = p.img
    sel = sorted((v, nm) for v, nm in vts if "CAgentTimer" in nm)
    W("## §B CAgentTimer 族 vtable 全表（TD 名含 'CAgentTimer'）：%d 张" % len(sel))
    ext_hit = []
    for v, nm in sel:
        head = [u or 0 for u in (W1.u32_at(img, v + 4 * k) for k in range(6))]
        s2 = head[2]
        W("  ---- vftable 0x%08x  %s" % (v, nm))
        W("      槽0..5：%s" % " ".join("0x%08x" % x for x in head))
        if s2 and W1.is_text(img, s2):
            W("      === slot2 体 0x%08x（≤40 条）===" % s2)
            body = p.dump(s2, maxlines=40, title="slot2")
            route = [g for g in body
                     if "0x%08x" % AGILE_MGR in g.op_str or "0x%08x" % IPSE_SLOT in g.op_str
                     or re.search(r"\+ (0x14|0x40|0x44|0x68|0xbc|0x110|0x164)\]", g.op_str)]
            for g in route:
                W("      [路由面] %s" % p.line(g))
            if v == EXT_VFT:
                ext_hit.append(s2)
        else:
            W("      slot2 非文本指针（0x%08x）——体略" % (s2 or 0))
    p.chk(ext_hit == [EXT_S2], "e CAgentTimerExtended@0x6f952aa0 槽2=0x6f0430d0（刀12/R219 锚）")
    W("")
    return sel


def sec_bhp(p):
    """§C CBhPoBehavior slot18 体＋创建链。"""
    W = p.w
    img = p.img
    W("## §C CBhPoBehavior slot18 体与创建链")
    W("### C.1 slot18 体 0x%08x 全文" % BHP_S18)
    body = p.dump(BHP_S18, title="CBhPoBehavior slot18")
    calls = [(g.address, img.call_target(g)) for g in p.fn_ins(BHP_S18) if g.mnemonic == "call"]
    W("  call 面（有序）：%s" % " ".join("0x%08x→%s" % (a, t) for a, t in calls))
    W("### C.2 comp ctor 0x%08x（CBhPoBehavior，E-0250）直接站" % BHP_CTOR)
    r = p.callers(BHP_CTOR, "CBhPoBehavior comp ctor")
    W("### C.3 对偶：comp ctor 0x%08x（CBhPoProjectile；R219 已档 2 站复钉）" % PRJ_CTOR)
    r2 = p.callers(PRJ_CTOR, "CBhPoProjectile comp ctor")
    s18 = W1.u32_at(img, BHP_VFT + 0x48)
    p.chk(BHP_VFT == 0x6F960A98 and s18 == BHP_S18, "f CBhPoBehavior vft/slot18 锚（E-0250+R219）")
    p.chk(len(p.fn_ins(BHP_S18)) > 0, "g slot18 体非空")
    W("")
    return calls, r, r2


def sec_family4_entry(p):
    """§D FUN_6f0fa680 入口形＋CSiDispatch<CAgentTimer,K> 槽表。"""
    W = p.w
    img = p.img
    W("## §D FUN_6f0fa680（族4 id 位集分发器）全文与入口形")
    body = p.dump(FAM4_BITS, title="族4 分发器")
    hits = [g for g in p.fn_ins(FAM4_BITS)
            if "0x%08x" % FAM4_ID in g.op_str]
    for g in hits:
        W("  [入口形] %s" % p.line(g))
    p.chk(len(hits) >= 1, "h FUN_6f0fa680 体含 0x6f0fa7b0 引用≥1")
    W("## §D2 ?$CSiDispatch@VCAgentTimer@@K@@ vtable 0x%08x 槽表（前 24 槽）" % CSI_TIMER_VFT)
    for k in range(24):
        u = W1.u32_at(img, CSI_TIMER_VFT + 4 * k)
        if u is None:
            break
        tag = "text" if W1.is_text(img, u) else "非文本"
        W("  slot%02d (+0x%02x) = 0x%08x  %s" % (k, 4 * k, u, tag))
    W("")
    return hits


def main():
    argv = [a for a in sys.argv[1:] if a != "--write"]
    do_write = "--write" in sys.argv[1:]
    if not argv:
        argv = [str(GAME)]
    img = G.C.Img(argv[0])
    p = G.P(img)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        W1.sec_identity(img, p)
        vts = W1.rdata_scan(img)
        p.w("# .rdata RTTI 佐证 vtable 计：%d" % len(vts))
        p.chk(img.sha256 == EXPECTED_GAME_SHA256, "0 目标 sha256")
        p.chk(img.base == 0x6F000000, "1 基址 0x6f000000")
        entries, flagged = sec_mgr_taint(p)
        # 门体字节紧随 AsyncIdle 泵（无 CC 填充）→ 回扫宿主=泵体属正常；门体显式转录＋体内
        # mgr 读断言（R219 §E.2 已档，本窗重钉为污点域外锚）。
        gate_body = p.fn_ins(GATE)
        gate_read = [gg for gg in gate_body if "0x%08x" % AGILE_MGR in gg.op_str]
        p.chk(len(gate_body) >= 15 and len(gate_read) >= 1,
              "b 门体 FUN_6f02efc0 显式转录（≥15 条）且含 mgr 读≥1（R219 §E.2 重钉）")
        p.dump(GATE, title="门体重钉（污点域外锚；字节紧随 AsyncIdle 泵无 CC 填充）")
        sel = sec_agenttimer(p, vts)
        sec_bhp(p)
        sec_family4_entry(p)
        p.w("")
        p.w("## 自检汇总")
        for f in p.fails:
            p.w("  FAIL: %s" % f)
        p.w("TOTAL %s（%d fail）" % ("PASS" if not p.fails else "FAIL", len(p.fails)))
    out = buf.getvalue()
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    print(out, end="")
    if do_write:
        if p.fails:
            print("自检未过，不写摘要", file=sys.stderr)
            return 3
        SUMMARY_OUT.write_text(out, encoding="utf-8", newline="\n")
        h = hashlib.sha256(SUMMARY_OUT.read_bytes()).hexdigest()
        print("written %s (%d B) sha256=%s" % (SUMMARY_OUT, len(out.encode("utf-8")), h), file=sys.stderr)
    return 0 if not p.fails else 3


if __name__ == "__main__":
    sys.exit(main())
