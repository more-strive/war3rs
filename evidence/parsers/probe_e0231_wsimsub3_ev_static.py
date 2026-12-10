#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0231_wsimsub3_ev_static.py — E-0231 增补（WSIM-EV3）静态取证探针（零桥 capstone 纯字节读）

R220 沿留①②④⑤（同窗第三班；查库命中即引：R219 WS1–WS5＋R220 WS6–WS8＋班十六..二十＋
E-0250 增补五/六＋E-0253＋E-0330 G2）：
  §0 目标身份
  §A 容器类身份：CAgentTimerEvent@0x6f952acc 槽表＋slot2 体＋vtable 立即数写站全表
     （C7 形 imm==0x6f952acc 的覆盖解码→宿主＋存偏移）→构造宿主带
  §B 走查宿主普查：四中继（0x6f0325c0/600/5e0/620）＋步进族（0x6f036e70/6f036fb0/6f036f10/
     6f037050）callers 全表→宿主容器源路由面（mgr+0x40/0x44、Ipse 内嵌偏移）
  §C FUN_6f03e790 判读素材：call 面＋实参污点存面（[ebp+8/0xc/0x10/0x14] 派生寄存器的
     经指针存站——&slot 形态裁断）
  §D 0x6f952360 真实槽边界（顺表扫描至非文本/COL 定界）
局限（如实）：vtable 立即数写站识别只覆盖覆盖解码成功形（回溯 ≤7 字节）；实参污点为
  函数内线性数据流（不跟 push/pop 中转、跨 call 弃 caller-saved）。
用法：
  python -I evidence/parsers/probe_e0231_wsimsub3_ev_static.py [--write]
  --write 仅在自检全 PASS 时写 evidence/summaries/e0231-wsimsub3-ev-static.txt（确定性输出）。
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
import probe_e0231_wsimsub_ev_static as W1  # noqa: E402
import probe_e0231_wsimsub2_ev_static as W2  # noqa: E402  (host_of)

GAME = ROOT / GAME_DLL_REL
SUMMARY_OUT = ROOT / "evidence" / "summaries" / "e0231-wsimsub3-ev-static.txt"

EVENT_VFT = 0x6F952ACC      # CAgentTimerEvent（R220 §B）
AGILE_MGR = 0x6FBB82BC
IPSE_SLOT = 0x6FBC5FB0
CSI_TIMER_VFT = 0x6F952360
EXT_VFT = 0x6F952AA0
EXT_S2 = 0x6F0430D0
GATE = 0x6F02EFC0
RELAYS = (0x6F0325C0, 0x6F032600, 0x6F0325E0, 0x6F032620)
STEPS = (0x6F036E70, 0x6F036FB0, 0x6F036F10, 0x6F037050)
FAM4_ID = 0x6F0FA7B0
ESC_BODY = 0x6F03E790
ROUTE_OFFS = ("0x14", "0x40", "0x44", "0x68", "0xbc", "0x110", "0x164")


def sec_event(p):
    """§A CAgentTimerEvent 容器类身份。"""
    W = p.w
    img = p.img
    nm = G.rtti(img, EVENT_VFT)
    W("## §A 容器类身份：CAgentTimerEvent@0x%08x（TD=%s）" % (EVENT_VFT, nm))
    head = [u or 0 for u in (W1.u32_at(img, EVENT_VFT + 4 * k) for k in range(6))]
    W("  槽0..5：%s" % " ".join("0x%08x" % x for x in head))
    s2 = head[2]
    if s2 and W1.is_text(img, s2):
        W("  === slot2 体 0x%08x（≤50 条）===" % s2)
        body = p.dump(s2, maxlines=50, title="CAgentTimerEvent slot2")
        for g in body:
            if "0x%08x" % AGILE_MGR in g.op_str or "0x%08x" % IPSE_SLOT in g.op_str \
                    or re.search(r"\+ (0x14|0x40|0x44|0x68|0xbc|0x110|0x164)\]", g.op_str):
                W("  [路由面] %s" % p.line(g))
    else:
        W("  slot2 非文本指针（0x%08x）" % (s2 or 0))
        body = []
    W("  ---- vtable 立即数写站全表（imm==0x%08x，C7 形覆盖解码）----" % EVENT_VFT)
    tb = img.data[img.traw:img.traw + img.tn]
    pat = struct.pack("<I", EVENT_VFT)
    stores = []
    i = tb.find(pat)
    while i >= 0:
        off = img.traw + i
        for back in range(1, 8):
            st = off - back
            if st < img.traw:
                continue
            g = img.decode(img.off2va(st), 16)
            if g is None or st + g.size <= off:
                continue
            if g.mnemonic == "mov" and g.op_str.replace(" ", "").endswith(",0x%08x" % EVENT_VFT) \
                    and "dword ptr [" in g.op_str:
                ent = None
                # 宿主定界：imm 位点走序言回扫＋锚点双通道自证
                pro = img.prologue_entry(st)
                if pro is not None:
                    starts, failed = img.sweep(pro, st + g.size)
                    if not failed and img.off2va(st) in starts:
                        ent = img.off2va(pro)
                if ent is None:
                    import bisect
                    idx = bisect.bisect_right(img.anchors, st) - 1
                    for a in reversed(img.anchors[max(0, idx - 16):idx + 1]):
                        starts, failed = img.sweep(a, st + g.size)
                        if not failed and img.off2va(st) in starts:
                            ent = img.off2va(a)
                            break
                pm = re.search(r"dword ptr \[([a-z]{3})(?: \+ (0x[0-9a-f]+))?\]", g.op_str)
                disp = int(pm.group(2), 16) if pm and pm.group(2) else (0 if pm else -1)
                stores.append((img.off2va(off), ent, g.op_str, disp))
            break
        i = tb.find(pat, i + 1)
    for site, ent, ops, disp in sorted(stores):
        W("    站 0x%08x  宿主=%s  disp=0x%x  mov %s" % (
            site, "0x%08x" % ent if ent else "未定界", disp if disp >= 0 else 0, ops))
    p.chk(nm == ".?AVCAgentTimerEvent@@", "c CAgentTimerEvent TD 名（R220 §B 锚）")
    W("  ---- §A2 plain/Extended vtable 立即数写站（容器嵌入图）----")
    for vft, tag in ((0x6F95254C, "CAgentTimer"), (0x6F952AA0, "CAgentTimerExtended")):
        pat2 = struct.pack("<I", vft)
        rows2 = []
        i2 = tb.find(pat2)
        while i2 >= 0:
            off = img.traw + i2
            for back in range(1, 8):
                st = off - back
                if st < img.traw:
                    continue
                g = img.decode(img.off2va(st), 16)
                if g is None or st + g.size <= off:
                    continue
                if g.mnemonic == "mov" and g.op_str.replace(" ", "").endswith(",0x%08x" % vft) \
                        and "dword ptr [" in g.op_str:
                    ent = None
                    pro = img.prologue_entry(st)
                    if pro is not None:
                        starts, failed = img.sweep(pro, st + g.size)
                        if not failed and img.off2va(st) in starts:
                            ent = img.off2va(pro)
                    if ent is None:
                        import bisect
                        idx = bisect.bisect_right(img.anchors, st) - 1
                        for a in reversed(img.anchors[max(0, idx - 16):idx + 1]):
                            starts, failed = img.sweep(a, st + g.size)
                            if not failed and img.off2va(st) in starts:
                                ent = img.off2va(a)
                                break
                    pm = re.search(r"dword ptr \[([a-z]{3})(?: \+ (0x[0-9a-f]+))?\]", g.op_str)
                    disp = int(pm.group(2), 16) if pm and pm.group(2) else (0 if pm else -1)
                    rows2.append((img.off2va(off), ent, disp))
                break
            i2 = tb.find(pat2, i2 + 1)
        W("  %s（0x%08x）vtable 装填站 %d：" % (tag, vft, len(rows2)))
        for site, ent, disp in sorted(rows2):
            W("    站 0x%08x  宿主=%s  容器偏移=0x%x" % (
                site, "0x%08x" % ent if ent else "未定界", disp if disp >= 0 else 0))
    W("")
    return body, stores

def sec_walkers(p):
    """§B 走查宿主普查：四中继＋步进族 callers 容器源路由面。"""
    W = p.w
    W("## §B 走查宿主普查（四中继＋步进族 callers）")
    hosts = {}
    for tgt in RELAYS + STEPS:
        r = p.callers(tgt, "walk target 0x%08x" % tgt)
        for s, h in r["call"] + r["jmp"]:
            if h is not None:
                hosts.setdefault(h, set()).add(tgt)
    W("  ---- 宿主容器源路由面 ----")
    for h in sorted(hosts):
        rows = []
        for g in p.fn_ins(h):
            if re.search(r"\+ (0x40|0x44|0x14|0x68|0xbc|0x110|0x164)\]", g.op_str) \
                    or "0x%08x" % AGILE_MGR in g.op_str or "0x%08x" % IPSE_SLOT in g.op_str:
                rows.append(p.line(g))
        W("  宿主 0x%08x  走查目标={%s}" % (h, ",".join("0x%08x" % t for t in sorted(hosts[h]))))
        for r in rows[:14]:
            W("    %s" % r)
    p.chk(GATE in hosts, "e 门体 FUN_6f02efc0 在走查宿主集（R219 锚）")
    W("")
    return hosts


def sec_esc_body(p):
    """§C FUN_6f03e790 判读素材：call 面＋实参污点存面。"""
    W = p.w
    W("## §C FUN_6f03e790 判读素材（R220 沿留④）")
    body = p.fn_ins(ESC_BODY)
    calls = [(g.address, p.img.call_target(g)) for g in body if g.mnemonic == "call"]
    W("  call 面（%d）：\n%s" % (len(calls), "\n".join(
        "    0x%08x→%s" % (a, t) for a, t in calls)))
    sub = [1 for _, t in calls if "0x%08x" % 0x6F0437E0 in t]
    W("  含订阅原语 FUN_6f0437e0 调用：%s" % ("有" if sub else "无"))
    # 实参污点：[ebp+8/0xc/0x10/0x14] 派生寄存器→经指针存站
    argtaint = {}
    stores = []
    for g in body:
        mn, ops = g.mnemonic, g.op_str
        if mn == "mov" and "," in ops:
            dst, src = ops.split(",", 1)
            dst, src = dst.strip(), src.strip()
            m = re.match(r"\[ebp \+ (0x[0-9a-f]+)\]$", src)
            if m and dst in ("eax", "ecx", "edx", "ebx", "esi", "edi"):
                argtaint[dst] = m.group(1)
            elif src in argtaint and dst in ("eax", "ecx", "edx", "ebx", "esi", "edi"):
                argtaint[dst] = argtaint[src]
            elif dst.startswith("dword ptr ["):
                b = re.match(r"dword ptr \[([a-z]{3})(?: \+ (0x[0-9a-f]+))?\]$", dst.replace(" ", ""))
                if b and b.group(1) in argtaint:
                    disp = int(b.group(2), 16) if b.group(2) else 0
                    stores.append((g.address, argtaint[b.group(1)], disp, ops))
        elif mn == "lea" and "," in ops:
            dst, src = ops.split(",", 1)
            dst, src = dst.strip(), src.strip()
            m = re.search(r"\[ebp \+ (0x[0-9a-f]+)\]", src)
            if m and dst in ("eax", "ecx", "edx", "ebx", "esi", "edi"):
                argtaint[dst] = m.group(1)
        elif mn in ("call",):
            for r in ("eax", "ecx", "edx"):
                argtaint.pop(r, None)
    W("  实参派生经指针存站（%d）：" % len(stores))
    for a, arg, d, ops in stores:
        W("    0x%08x  [arg+%s 基]%+d  %s %s" % (a, arg, d, "mov", ops))
    W("  ---- 全文（≤220 条，R220 摘要已有；此处重排供判读）----")
    p.dump(ESC_BODY, maxlines=220, title="FUN_6f03e790")
    W("")
    return calls, stores


def sec_boundary(p):
    """§D 0x6f952360 真实槽边界。"""
    W = p.w
    img = p.img
    W("## §D CSiDispatch<CAgentTimer,K> vtable 0x%08x 真实槽边界" % CSI_TIMER_VFT)
    k = 0
    while True:
        u = W1.u32_at(img, CSI_TIMER_VFT + 4 * k)
        if u is None or not W1.is_text(img, u):
            W("  slot%02d (+0x%02x) = 0x%08x  ←非文本＝表尾定界" % (k, 4 * k, u or 0))
            break
        nxt = W1.u32_at(img, CSI_TIMER_VFT + 4 * (k + 1))
        col = G.rtti(img, CSI_TIMER_VFT + 4 * (k + 1))
        W("  slot%02d (+0x%02x) = 0x%08x%s" % (k, 4 * k, u,
          "  ←次位为 COL 佐证 vtable 起点（%s）＝本表止" % col if col else ""))
        if col:
            break
        k += 1
        if k > 32:
            W("  （超 32 槽截断）")
            break
    W("")
    return k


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
        p.chk(img.sha256 == EXPECTED_GAME_SHA256, "0 目标 sha256")
        p.chk(img.base == 0x6F000000, "1 基址 0x6f000000")
        sec_event(p)
        sec_walkers(p)
        sec_esc_body(p)
        n = sec_boundary(p)
        p.chk(0 < n <= 32, "f 槽边界扫描收敛")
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
