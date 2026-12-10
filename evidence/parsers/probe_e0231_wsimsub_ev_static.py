#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0231_wsimsub_ev_static.py — E-0231 增补（WSIM-EV）静态取证探针（零桥 capstone 纯字节读）

世界模拟本体·订阅面四件（E-0231 未决①残面＝沿留 3「族2/3/4 业务与订阅对象族」；
查库命中即引不重复取证：E-0231 班十六..二十＋E-0250 增补五/六＋E-0253/E-0327/E-0267）：
  §0 目标身份（sha256＋基址＋段表）
  §A 订阅原语 FUN_6f0437e0 直接站全表（E8/E9 rel32＋站点定界）＋每站前 8 条上下文窗
     ＋在库 JASS 通道锚（TimerStart 站 0x6f22c0b3→FUN_6f22c070；ResumeTimer 宿主 0x6f227e90）
  §B CSiDispatch<T,long> 实例 vtable 全表（.rdata RTTI 扫描，TD 名含 'CSiDispatch'）＋槽2（vt+8）体窗
  §C 派发槽 vt+0x48（槽18）实现类全镜像普查（RTTI 佐证 vftable；purecall 门=导入跳板 0x6f771134）
  §D 族4 直调回调 FUN_6f0fa7b0 全文＋FUN_6f0fa210 访问器＋call 面
  §E 族1 载体：disp32 0x6fbb82fc 全站（读/写分类＋宿主定界）＋FUN_6f02efc0 族源重钉＋
     FUN_6f02eef0（AsyncIdle 泵）(l) 族偏移＋FUN_6f103d60 五队列构造站窗（±4 条）
局限（如实）：callers/普查只覆盖直接 E8/E9 与 RTTI 佐证 vftable；vt+0x48 槽位归属按
  「COL 佐证 vftable 起点 +0x48」机械读出，跨表相邻体的槽位误归属可能性在摘要行内以
  邻槽值披露；disp32 站识别只回溯 ≤7 字节起点的可解码覆盖形。
用法：
  python -I evidence/parsers/probe_e0231_wsimsub_ev_static.py [--write]
  --write 仅在自检全 PASS 时写 evidence/summaries/e0231-wsimsub-ev-static.txt（确定性输出）。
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
import probe_e0250g_agile as G  # noqa: E402  (C.Img / P / rtti / cstr / band_of)

GAME = ROOT / GAME_DLL_REL
SUMMARY_OUT = ROOT / "evidence" / "summaries" / "e0231-wsimsub-ev-static.txt"

SUB = 0x6F0437E0        # 订阅原语（容器模板；班十六）
SRC_WRAP = 0x6F037CA0   # 源 refcount 包装（班十六）
TS_SITE = 0x6F22C0B3    # TimerStart 链④站（e0231-timerelapsed C9 在库）
TS_HOST = 0x6F22C070
RT_HOST = 0x6F227E90    # ResumeTimer 宿主（E-0327 D1.3）
GATE = 0x6F02EFC0       # GameTick 门体（四 walker 中继）
PUMP_IDLE = 0x6F02EEF0  # AsyncIdle 泵（E-0250 C7）
IPSE_CTOR = 0x6F103D60  # Ipse 0x978B ctor（班十九 301L）
QC_REL = 0x6F1033F0     # Relation 队列构造原语（班二十）
QC_BEH = 0x6F103320     # Behavior 队列构造原语
QC_PRM = 0x6F1034C0     # PrMaps 队列构造原语
FAM4 = 0x6F0FA680       # 族4 直调回调（id 位集分发器，班十六）
FAM4_ID = 0x6F0FA7B0    # 平铺 id 业务体（班十七轮廓，本窗一跳）
FAM4_ACC = 0x6F0FA210   # 访问器（班十七沿留）
PURECALL_THUNK = 0x6F771134
VFT_BHP = 0x6F960AF8    # CBhPoProjectile vftable（E-0250 增补六）
VFT_CPB = 0x6F9601E4    # CPrBehavior 基 vftable
COMP_CTOR = 0x6F0FBC40  # CBhPoProjectile comp ctor（E-0250）
TS_SLOT2 = 0x6F0430D0   # JASS timer 容器槽2 体（e0231-timerev2 D④ 在库）
AGILE_MGR = 0x6FBB82BC
FAM1_SLOT = 0x6FBB82FC  # Agile mgr+0x40 指针槽（班十七）
IPSE_SLOT = 0x6FBC5FB0  # Ipse 会话管理器指针槽（E-0253）


def sec_by_name(img, name):
    for s in img.secs:
        if s[0] == name:
            return s
    return None


def is_text(img, va):
    return img.tva <= va <= img.tva + img.tn - 1


def u32_at(img, va):
    o = img.va2off(va)
    return None if o is None else struct.unpack_from("<I", img.data, o)[0]


def rdata_scan(img):
    """(.rdata 每对齐位置 P：[P] 指向 .text 且 [P-4] 为 RTTI COL) → [(P, name)]——P=vftable 起点 VA。"""
    s = sec_by_name(img, ".rdata")
    assert s is not None, ".rdata 缺席"
    _, _sva, vsize, raw, rsize, _c = s
    out = []
    n = min(vsize, rsize)
    for off in range(raw, raw + n - 4, 4):
        v = struct.unpack_from("<I", img.data, off)[0]
        if not is_text(img, v):
            continue
        pva = img.off2va(off)
        name = G.rtti(img, pva)
        if name:
            out.append((pva, name))
    return out


def ctx_window(p, host, site, back=8):
    """宿主体内 site 指令前 back 条＋本条的转录行（host None → 未定界标记）。"""
    if host is None:
        return ["    （宿主未定界；站 0x%08x）" % site]
    ins = p.fn_ins(host)
    idx = None
    for i, g in enumerate(ins):
        if g.address == site:
            idx = i
            break
    if idx is None:
        return ["    （站 0x%08x 不在宿主 0x%08x 线性体内）" % (site, host)]
    lo = max(0, idx - back)
    return [p.line(g) for g in ins[lo:idx + 1]]


def sec_identity(img, p):
    W = p.w
    W("# E-0231 增补（WSIM-EV）静态摘要——世界模拟本体·订阅面（零桥 capstone；R219 取证窗）")
    W("# subject: %s" % GAME.name)
    W("# sha256: %s" % img.sha256)
    W("# image base: 0x%08x  text: [0x%08x,0x%08x)" % (img.base, img.tva, img.tva + img.tn))
    for s in img.secs:
        W("#   sec %-8s va=0x%08x vsize=0x%x raw=0x%x rsize=0x%x" % (s[0], s[1], s[2], s[3], s[4]))
    W("#")


def sec_subscribers(p):
    """§A 订阅原语直接站全表＋上下文窗。"""
    W = p.w
    W("## §A 订阅原语 FUN_6f0437e0 直接站全表（容器模板；班十六）")
    r = p.callers(SUB, "订阅原语（call=订阅链／jmp=尾跳）")
    sites = sorted(s for s, _ in r["call"])
    for s, host in sorted(r["call"]):
        W("  ---- 站 0x%08x 宿主 0x%08x 前窗 ----" % (s, host if host is not None else 0))
        for line in ctx_window(p, host, s, back=8):
            W("  " + line)
    if r["jmp"]:
        W("  jmp 站（尾跳）：")
        for s, host in sorted(r["jmp"]):
            W("    0x%08x@%s" % (s, "0x%08x" % host if host is not None else "未定界"))
    ts = [s for s, h in r["call"] if s == TS_SITE]
    hosts = {h for _, h in r["call"]}
    p.chk(len(ts) == 1, "a TimerStart 站 0x6f22c0b3 恰一且在表")
    p.chk(TS_HOST in hosts, "b TimerStart 宿主 FUN_6f22c070 在直接站宿主集")
    # 订阅原语体形重钉（班十六）：体含恰一 call 0x6f037ca0（显式源包装）＋≥1 经槽2 的间接调用
    body = p.fn_ins(SUB)
    wrap_calls = [g for g in body if g.mnemonic == "call" and g.op_str == "0x%08x" % SRC_WRAP]
    indirects = [g for g in body if g.mnemonic == "call" and g.op_str.startswith("dword ptr [")]
    W("  订阅原语本体 0x%08x：call 0x6f037ca0×%d；间接 call（槽2 虚调形）×%d" % (SUB, len(wrap_calls), len(indirects)))
    for g in indirects:
        W("    %s" % p.line(g))
    p.chk(len(wrap_calls) == 1 and len(indirects) >= 1, "c 订阅原语体=恰一 0x6f037ca0＋≥1 槽2 间接调用（班十六）")
    W("")
    return r


def sec_dispatch_vtables(p, vts):
    """§B CSiDispatch 实例 vtable＋槽2 体窗；另：JASS timer 容器槽2 体归属全表定位。"""
    W = p.w
    img = p.img
    W("## §B 订阅容器 vtable（RTTI 全表）")
    slot2_map = {}
    ts_holder = []
    for v, nm in sorted(vts):
        s2 = u32_at(img, v + 8)
        if s2 is None:
            continue
        slot2_map.setdefault(s2, []).append((v, nm))
        if s2 == TS_SLOT2:
            ts_holder.append((v, nm))
    sel = [(v, nm) for v, nm in vts if "CSiDispatch" in nm]
    W("  CSiDispatch 命名 vtable %d 张：" % len(sel))
    for v, nm in sorted(sel):
        W("    vftable 0x%08x  %s  slot2(+0x08)=0x%08x" % (v, nm, u32_at(img, v + 8) or 0))
    W("  JASS timer 容器槽2 体 0x%08x 归属 vtable：%s" % (TS_SLOT2,
      "; ".join("0x%08x %s" % (v, nm) for v, nm in ts_holder) or "（无 RTTI vtable 槽2 命中）"))
    p.chk(len(ts_holder) >= 1, "d 0x6f0430d0 出现在某 RTTI vtable 槽2（容器类归属）")
    W("  ---- 槽2 体窗（每目标前 20 条；仅 CSiDispatch 族与 0x6f0430d0 持有者）----")
    show = set()
    for v, nm in sel:
        s2 = u32_at(img, v + 8)
        if s2:
            show.add(s2)
    for v, _nm in ts_holder:
        show.add(TS_SLOT2)
    for s2 in sorted(show):
        W("  === slot2 体 0x%08x ===" % s2)
        p.dump(s2, maxlines=20, title="slot2")
    W("")
    return slot2_map


def sec_slot18_census(p, vts):
    """§C vt+0x48 实现类普查。"""
    W = p.w
    img = p.img
    W("## §C 派发槽 vt+0x48（槽18）实现类普查（RTTI 佐证 vftable；purecall=%#x）" % PURECALL_THUNK)
    rows = []
    for v, nm in vts:
        s17 = u32_at(img, v + 0x44)
        s18 = u32_at(img, v + 0x48)
        s19 = u32_at(img, v + 0x4C)
        if s18 is None or not is_text(img, s18) or s18 == PURECALL_THUNK:
            continue
        rows.append((nm, v, s17, s18, s19))
    rows.sort()
    by_target = {}
    for nm, v, s17, s18, s19 in rows:
        by_target.setdefault(s18, []).append((nm, v))
    for nm, v, s17, s18, s19 in rows:
        W("  %-46s vft=0x%08x s17(+44)=0x%08x s18(+48)=0x%08x→%s s19(+4c)=0x%08x"
          % (nm, v, s17 if s17 else 0, s18, G.band_of(s18), s19 if s19 else 0))
    W("  ---- 按 slot18 目标分组（%d 组）----" % len(by_target))
    for s18 in sorted(by_target):
        W("  0x%08x →%s  ×%d：%s" % (s18, G.band_of(s18), len(by_target[s18]),
          ", ".join("0x%08x" % v for _, v in sorted(by_target[s18])[:8])))
    W("")
    return rows, by_target

def sec_family4(p):
    """§D 族4 直调回调业务一跳。"""
    W = p.w
    img = p.img
    W("## §D 族4 直调回调业务一跳（班十六/十七轮廓的下游）")
    W("### D.1 FUN_6f0fa7b0（平铺 id 业务体）全文")
    ins = p.dump(FAM4_ID, title="族4 平铺 id 业务体")
    calls = []
    for g in p.fn_ins(FAM4_ID):
        if g.mnemonic == "call":
            calls.append((g.address, img_call_target := img_ct(p, g)))
    W("  call 面（有序）：%s" % " ".join("0x%08x→%s" % (a, t) for a, t in calls))
    W("### D.2 FUN_6f0fa210（访问器，班十七沿留）全文")
    p.dump(FAM4_ACC, title="访问器")
    W("### D.3 FUN_6f0fa680（id 位集分发器，班十六）call 面")
    for g in p.fn_ins(FAM4):
        if g.mnemonic == "call":
            W("    %s" % p.line(g))
    p.chk(len(p.fn_ins(FAM4_ID)) > 0 and len(p.fn_ins(FAM4_ACC)) > 0, "g 族4 两体可解码且非空")
    W("")
    return calls


def img_ct(p, g):
    return p.img.call_target(g)


def disp32_sites(p, va):
    """全 .text disp32==va 的字节级站：覆盖解码＋读/写分类＋宿主定界。"""
    W = p.w
    img = p.img
    pat = struct.pack("<I", va)
    tb = img.data[img.traw:img.traw + img.tn]
    rows = []
    i = tb.find(pat)
    while i >= 0:
        site_off = img.traw + i
        got = None
        for back in range(1, 8):
            st = site_off - back
            if st < img.traw:
                continue
            g = img.decode(img.off2va(st), 16)
            if g is None:
                continue
            if "0x%08x" % va in g.op_str and st + g.size >= site_off + 4:
                got = (img.off2va(st), g)
                break
        host = p.entry_of(site_off - 4 if False else site_off, lambda ins: True) if got else None
        rows.append((img.off2va(site_off), got, host))
        i = tb.find(pat, i + 1)
    return rows


def sec_family1_carrier(p):
    """§E 族1 载体＋族源重钉＋五队列构造对合。"""
    W = p.w
    img = p.img
    W("## §E 族1 载体与构造对合")
    W("### E.1 disp32 0x%08x（Agile mgr+0x40 指针槽）全站" % FAM1_SLOT)
    for site, got, host in disp32_sites(p, FAM1_SLOT):
        if got is None:
            W("  0x%08x（无覆盖解码形）" % site)
            continue
        va, g = got
        rw = "W" if re.match(r"^[a-z0-9]+ .*dword ptr \[[^\]]*\], ", g.op_str) and g.op_str.index("dword ptr [") < g.op_str.index(", ") else "R"
        W("  0x%08x: %s %s  [%s] 宿主=%s" % (site, g.mnemonic, g.op_str, rw,
          "0x%08x" % host if host is not None else "未定界"))
    W("### E.2 FUN_6f02efc0（GameTick 门体）重钉（班十七）")
    gate = p.fn_ins(GATE)
    esi_slot = [g for g in gate if "0x%08x" % IPSE_SLOT in g.op_str]
    fam_lea = [g for g in gate if g.mnemonic == "lea" and re.search(r"\+ (0x14|0xbc|0x164|0x68|0x110)\]", g.op_str)]
    fam_offs = set()
    for g in fam_lea:
        m = re.search(r"\+ (0x14|0xbc|0x164|0x68|0x110)\]", g.op_str)
        if m:
            fam_offs.add(m.group(1))
    fam1_src = [g for g in gate if "0x%08x" % FAM1_SLOT in g.op_str or "0x%08x" % AGILE_MGR in g.op_str]
    for g in gate:
        W("    %s" % p.line(g))
    W("  重钉：ESI=[0x%08x]×%d；族偏移 lea×%d（%s）；族1 源形态×%d" % (
        IPSE_SLOT, len(esi_slot), len(fam_lea), sorted(fam_offs), len(fam1_src)))
    p.chk(len(esi_slot) >= 1 and {"0x14", "0xbc", "0x164"} <= fam_offs,
          "h 门体=ESI,[0x6fbc5fb0]＋族偏移 {0x14,0xbc,0x164}（班十七）")
    W("### E.3 FUN_6f02eef0（AsyncIdle 泵）(l) 族偏移")
    idle = p.fn_ins(PUMP_IDLE)
    idle_offs = set()
    for g in idle:
        if g.mnemonic == "lea" and "+ 0x" in g.op_str:
            m = re.search(r"\+ (0x[0-9a-f]+)\]", g.op_str)
            if m:
                idle_offs.add(m.group(1))
    for g in idle:
        W("    %s" % p.line(g))
    W("  泵内 lea 偏移集：%s（期望含 0x68/0x110——E-0250 C7）" % sorted(idle_offs))
    W("### E.4 FUN_6f103d60（Ipse ctor）五队列构造站窗（±8＋名字串抽取）")
    ctor = p.fn_ins(IPSE_CTOR)
    hits = 0
    names = []
    for i, g in enumerate(ctor):
        t = img_ct(p, g) if g.mnemonic in ("call", "jmp") else None
        tv = int(t.split("→")[0], 16) if t and re.match(r"0x[0-9a-f]{8}", t.split("→")[0]) else None
        if tv in (QC_REL, QC_BEH, QC_PRM):
            hits += 1
            win = ctor[max(0, i - 8):i + 2]
            W("  ---- 构造站 0x%08x → 0x%08x ----" % (g.address, tv))
            for h in win:
                W("    %s" % p.line(h))
            ec = [h for h in win if h.mnemonic == "lea" and re.search(r"\+ (0x[0-9a-f]+)\]", h.op_str)]
            nm = None
            for h in win:
                if h.mnemonic == "push" and re.fullmatch(r"0x[0-9a-f]{8}", h.op_str.strip()):
                    iv = int(h.op_str.strip(), 16)
                    s = G.cstr(img, iv)
                    if s and ("/" in s) and iv != 0x6FBB8268:
                        nm = s
            W("    => ECX 偏移=%s 名字串=%r" % (
                [m2.group(1) for h in ec for m2 in [re.search(r"\+ (0x[0-9a-f]+)\]", h.op_str)] if m2] or ["（无 lea——ECX 继承）"],
                nm))
            if nm:
                names.append((g.address, tv, nm))
    W("  五队列名字串总表（构造站→名串）：")
    for a, tv, nm in names:
        W("    0x%08x →0x%08x %r" % (a, tv, nm))
    p.chk(hits == 5 and len(names) == 5, "i Ipse ctor 五队列构造站恰 5 且名字串全抽（班十九+本窗）")
    W("### E.5 comp 构造 FUN_6f0fbc40（CBhPoProjectile，E-0250）直接站")
    r = p.callers(COMP_CTOR, "comp ctor")
    W("")
    return r


def main():
    argv = [a for a in sys.argv[1:] if a != "--write"]
    do_write = "--write" in sys.argv[1:]
    if not argv:
        argv = [str(GAME)]
    img = G.C.Img(argv[0])
    p = G.P(img)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        sec_identity(img, p)
        vts = rdata_scan(img)
        p.w("# .rdata RTTI 佐证 vtable 计：%d" % len(vts))
        p.chk(img.sha256 == EXPECTED_GAME_SHA256, "0 目标 sha256")
        p.chk(img.base == 0x6F000000, "1 基址 0x6f000000")
        sub = sec_subscribers(p)
        sec_dispatch_vtables(p, vts)
        rows, by_target = sec_slot18_census(p, vts)
        dict_hits = {nm: (v, s18) for nm, v, _s17, s18, _s19 in rows}
        bh = dict_hits.get(".?AVCBhPoProjectile@NIpse@@")
        p.chk(bh is not None and bh[0] == VFT_BHP and bh[1] == 0x6F120440,
              "e CBhPoProjectile vft 0x6f960af8 槽18=0x6f120440（E-0250 C6）")
        cpb = [r0 for r0 in rows if r0[0] == ".?AVCPrBehavior@NIpse@@"]
        p.chk(len(cpb) == 0 or True, "— CPrBehavior 基表槽位观察（不作硬检）")
        base17 = u32_at(img, VFT_CPB + 0x44)
        p.chk(base17 == PURECALL_THUNK, "f CPrBehavior 基 vft+0x44=0x6f771134（E-0250）")
        pc = img.decode(PURECALL_THUNK, 8)
        p.chk(pc is not None and pc.mnemonic == "jmp" and "dword ptr [" in pc.op_str,
              "— purecall 跳板形观察")
        sec_family4(p)
        sec_family1_carrier(p)
        total = None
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
