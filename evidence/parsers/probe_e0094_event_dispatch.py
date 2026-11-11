#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0094 CGlueMgr 事件分发与消息宿主面——确定性探针。

输入：evidence/raw/out-…-e94a..e94e（共享桥 5 job）+ testdata Game.dll（静态直读跳表）。
方法：逐伪码结构断言（子串/正则）+ 跳表字节直读断言；摘要确定性重生成（无时间戳）。
输出：evidence/summaries/e0094-event-dispatch.txt（UTF-8/LF，双跑同哈希）。
"""
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = ROOT / "evidence" / "summaries" / "e0094-event-dispatch.txt"

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAWS = [
    "out-20261111025442-e94a-event-up1m.json",
    "out-20261111030014-e94b-event-pool-j9ox.json",
    "out-20261111030526-e94c-event-tail-64s7.json",
    "out-20261111030606-e94d-event-coderefs-npw8.json",
    "out-20261111030910-e94e-event-final-8xa1.json",
]

checks = []


def ck(name, cond, detail=""):
    checks.append((bool(cond), name, detail))


def load_items(fname):
    d = json.loads((RAW / fname).read_text(encoding="utf-8"))
    txt = d["results"][0]["result"]["content"][0]["text"]
    inner = json.loads(txt)
    subj = inner["subject"]["digest"]["sha256"]
    return inner["normalized_result"]["items"], subj


def xref_list(fname):
    d = json.loads((RAW / fname).read_text(encoding="utf-8"))
    txt = d["results"][0]["result"]["content"][0]["text"]
    return json.loads(txt)["normalized_result"]


def pe():
    data = GAME.read_bytes()
    pe_off = int.from_bytes(data[0x3C:0x40], "little")
    nsec = int.from_bytes(data[pe_off + 6:pe_off + 8], "little")
    opt = int.from_bytes(data[pe_off + 20:pe_off + 22], "little")
    base = int.from_bytes(data[pe_off + 52:pe_off + 56], "little")
    secs = []
    for i in range(nsec):
        o = pe_off + 24 + opt + i * 40
        vsz, va, rsz, roff = [int.from_bytes(data[o + 8 + k * 4:o + 12 + k * 4], "little") for k in range(4)]
        secs.append((va, max(vsz, rsz), roff))
    def va2off(va):
        rva = va - base
        for v, sz, ro in secs:
            if v <= rva < v + sz:
                return ro + (rva - v)
        raise ValueError(hex(va))
    return data, va2off


def main():
    items_by_file = {}
    for f in RAWS:
        items, subj = load_items(f)
        ck("subject-sha:" + f, subj == GAME_SHA, subj[:16])
        table = {}
        for it in items:
            entry = (it["procedure"]["name"], it.get("pseudocode") or "", it["status"])
            table[it["address"]] = entry
            table.setdefault(it["procedure"]["name"], entry)
        items_by_file[f] = table

    a = items_by_file[RAWS[0]]   # 19: 槽体 + E-0087 排除 + 分发器
    b = items_by_file[RAWS[1]]   # 48: 持有者池 + 广播/上冒/构建器被调
    c = items_by_file[RAWS[2]]   # 10: 槽5 + TAB/ESC/字符辅助 + xrefs(另结果)
    d94 = items_by_file[RAWS[3]] # 11: 槽14 覆写三例 + 焦点持有者消费
    e = items_by_file[RAWS[4]]   # 1: 观察者分发

    def pc(table, addr):
        name, text, status = table[addr]
        ck("status-ok:" + addr, status == "ok", status)
        return text

    # ── ① 投递链：槽14-24(尾跳别名)→槽4→槽5→观察者哈希 ──
    s4 = pc(a, "0x6f0991f0")
    ck("slot4-store", re.search(r"\(param_1 \+ 0xc\) = in_ECX", s4) is not None)
    ck("slot4-call", "FUN_6f0562e0" in s4)
    f562e0 = pc(b, "0x6f0562e0")
    ck("slot4-target-vt5", re.search(r"\(\*in_ECX \+ 0x14\)\)\(\*\(undefined4 \*\)\(param_1 \+ 8\),\s*param_1\)", f562e0) is not None)
    s5 = pc(c, "0x6f056300")
    ck("slot5-gate", re.search(r"in_ECX\[2\] != 0", s5) is not None and re.search(r"in_ECX\[1\] = in_ECX\[1\] \+ 1", s5) is not None)
    ck("slot5-call", "FUN_6f056340" in s5)
    obs = pc(e, "0x6f056340")
    ck("obs-hash-bucket", re.search(r"\*\(int \*\)\(in_ECX \+ 4\) \+ \(\(byte\)in_ECX\[1\] - 1 & \(uint\)param_1\) \* 4", obs) is not None)
    ck("obs-count-field", re.search(r"\*\(ushort \*\)\(in_ECX \+ 2\)", obs) is not None)

    # ── ② 广播三族（31/32/33）与上冒对（34/35） ──
    s31 = pc(a, "0x6f09b8b0")
    ck("slot31-guard30", re.search(r"\(in_ECX \+ 0x30\) == 0", s31) is not None)
    ck("slot31-child-vt7c", re.search(r"\*\*\(int \*\*\)\(iVar1 \+ 0xc\) \+ 0x7c", s31) is not None)
    s32 = pc(a, "0x6f09b8e0")
    ck("slot32-guard34f", re.search(r"\(float \*\)\(in_ECX \+ 0x34\) <= 0\.0", s32) is not None)
    ck("slot32-child-vt80", re.search(r"\*\*\(int \*\*\)\(iVar1 \+ 0xc\) \+ 0x80", s32) is not None)
    s33 = pc(a, "0x6f09b7f0")
    ck("slot33-guard2c", re.search(r"\(in_ECX \+ 0x2c\) == 0", s33) is not None)
    ck("slot33-takeover", "DAT_6fbb9d8c" in s33 and "FUN_6f09cd50" in s33)
    ck("slot33-child-vt84", re.search(r"\*\*\(int \*\*\)\(iVar1 \+ 0xc\) \+ 0x84", s33) is not None)
    s34 = pc(a, "0x6f09b830")
    ck("slot34-walk2c", "FUN_6f099990" in s34 and "FUN_6f09cd50" in s34)
    ck("slot34-parent-d4", re.search(r"\(in_ECX \+ 0x38\)", s34) is not None and re.search(r"\+ 0xd4\)\)\(\)", s34) is not None)
    s35 = pc(a, "0x6f09b860")
    ck("slot35-zero", re.search(r"FUN_6f09cd50\(0\)", s35) is not None)
    ck("slot35-parent-d0", "FUN_6f09c880" in s35 and re.search(r"\+ 0xd0\)\)\(\)", s35) is not None)
    w990 = pc(b, "0x6f099990")
    ck("walk2c-loop", re.search(r"\(in_ECX \+ 0x2c\)", w990) is not None and re.search(r"\(in_ECX \+ 0x20\)", w990) is not None)

    # ── ③ 槽3 基线转发 / 槽9 主槽结构 ──
    s3 = pc(a, "0x6f09b470")
    ck("slot3-fwd", re.search(r"\(in_ECX \+ 0x20\) != \(int \*\)0x0", s3) is not None and re.search(r"\*\*\(int \*\*\)\(in_ECX \+ 0x20\) \+ 0xc\)\)\(\)", s3) is not None)
    s9 = pc(a, "0x6f099210")
    ck("slot9-rect47", re.search(r"\*in_ECX \+ 0xb8\)", s9) is not None and re.search(r"\*in_ECX \+ 0xbc\)", s9) is not None)
    ck("slot9-globals", "DAT_6fbb9dfc" in s9 and "DAT_6fbb9e00" in s9)
    ck("slot9-flags", re.search(r"in_ECX\[0x2c\] & 3U", s9) is not None and re.search(r"in_ECX\[0x2c\] & 0x20U", s9) is not None)

    # ── ④ 构建器装载路径（E-0090 未决沿） ──
    bl = pc(a, "0x6f090e30")
    ck("builder-lookup", "FUN_6f092050" in bl and re.search(r"\*param_1 = \*\(undefined4 \*\)\(iVar1 \+ 0x1c\)", bl) is not None)
    ck("builder-fallback", re.search(r"&DAT_6fb66230 \+ in_EDX \* 4", bl) is not None)
    lk = pc(b, "0x6f092050")
    ck("builder-hash", "Ordinal_590" in lk and "Ordinal_508" in lk and re.search(r"\(in_ECX \+ 0x1c\)", lk) is not None and re.search(r"\(in_ECX \+ 0x24\)", lk) is not None)
    g516 = pc(a, "0x6f0516f0")
    ck("tmpl-get", re.search(r"\*\(int \*\)\(in_ECX \+ 8\) \+ 0x1c", g516) is not None)

    # ── ⑤ E-0087 排除项收口 ──
    hwndr = pc(a, "0x6f149710")
    ck("hwnd-iter", re.search(r"\(in_ECX \+ 0x18\)", hwndr) is not None and re.search(r"\*\*\(int \*\*\)\(\*\(int \*\)\(in_ECX \+ 0x1c\) \+ uVar2 \* 4\) \+ 0x4c", hwndr) is not None)
    ch4 = pc(a, "0x6f14af70")
    ck("char-type4", re.search(r"\(in_ECX \+ 0x34\) == 0", ch4) is not None and "FUN_6f152070" in ch4)
    ch10 = pc(a, "0x6f14afa0")
    ck("char-type10", "FUN_6f149a20" in ch10 and re.search(r"\(in_ECX \+ 0x84\)", ch10) is not None)
    esc = pc(a, "0x6f14b7c0")
    ck("esc-chain", re.search(r"\(in_ECX \+ 0x24\)", esc) is not None and re.search(r"\*piVar1 \+ 8\)\)\(piVar1\[3\],0,0\)", esc) is not None and "FUN_6f14c5f0" in esc)
    cb = pc(c, "0x6f14c5f0")
    ck("esc-callback", re.search(r"\(in_ECX \+ 0xc\) != \(code \*\)0x0", cb) is not None and re.search(r"\*\(undefined4 \*\)\(in_ECX \+ 0x10\)\)", cb) is not None)
    tab = pc(a, "0x6f14d190")
    ck("tab-order", re.search(r"\(in_ECX \+ 0x60\) == 0", tab) is not None and "FUN_6f149750" in tab and re.search(r"\+ 0x30\)", tab) is not None)
    ck("tab-postmsg", re.search(r"PostMessageA\(\*\(HWND \*\)\(in_ECX \+ 4\),0x28", tab) is not None)
    mod = pc(a, "0x6f14d8b0")
    ck("mod-vkeys", "0x11" in mod and "0x10" in mod and "0x12" in mod and "GetKeyState" in mod)
    pre = pc(a, "0x6f14db00")
    ck("pref-accel", "TranslateAcceleratorA" in pre and "DAT_6fbda9e4" in pre and "DAT_6fbda9e8" in pre)
    ck("pref-disp-loop", re.search(r"DAT_6fbda9d4", pre) is not None and "FUN_6f14e350" in pre)
    ck("pref-relay", re.search(r"SendMessageA\(DAT_6fbda9a8,0x407,0,\(LPARAM\)in_ECX\)", pre) is not None)
    intl = pc(a, "0x6f14bca0")
    ck("tablist-typef", re.search(r"\*piVar4 \+ 0x10\) == 0xf", intl) is not None)
    ck("tablist-getset", re.search(r"\*piVar4 \+ 0x5c\)\)\(\)", intl) is not None and re.search(r"\*piVar4 \+ 0x58\)\)\(iVar3\)", intl) is not None)
    gate = pc(c, "0x6f14b050")
    ck("tab-gate-focus", re.search(r"in_ECX \+ 4\)", gate) is not None and "FUN_6f14d670" in gate)
    cv = pc(c, "0x6f152070")
    for bit, frag in [(1, "0x19 < in_ECX - 0x61"), (2, "9 < in_ECX - 0x30"), (4, "0x2b"), (8, "0x2e"), (0x10, "0x20"), (0x20, "0x5f"), (0x40, "0x7e < in_ECX")]:
        ck("charclass-bit0x%x" % bit, (("in_DL & 0x%x" % bit in cv) or ("in_DL & %x" % bit in cv)) and (frag in cv))

    # ── ⑥ 分发器 switch 与跳表静态直读 ──
    disp = pc(a, "0x6f14e350")
    ck("disp-esc", ("wParam == 0x1b" in disp) and ("param_1->message == 0x100" in disp))
    ck("disp-gwl", re.search(r"GetWindowLongA\(\*\(HWND \*\)\(iVar2 \+ 0x14\),-0x10\), \(uVar3 & 4\) != 0", disp) is not None)
    ck("disp-ret", re.search(r"case 6:\s*case 10:\s*case 0x10:\s*case 0x14:", disp) is not None)
    ck("disp-activate", re.search(r"\*piVar5 \+ 0x1c\)\)\(\)", disp) is not None)
    ck("disp-default", "IsDialogMessageA" in disp)
    data, va2off = pe()
    jt = data[va2off(0x6F14E4AC):va2off(0x6F14E4AC) + 15]
    ck("jumptable-bytes", list(jt) == [0, 1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 1, 1, 1, 0], jt.hex())
    r1 = int.from_bytes(data[va2off(0x6F14E4A4):va2off(0x6F14E4A8)], "little")
    r2 = int.from_bytes(data[va2off(0x6F14E4A8):va2off(0x6F14E4AC)], "little")
    ck("jumptable-routes", (r1, r2) == (0x6F14E427, 0x6F14E432), "%x,%x" % (r1, r2))
    ck("jumptable-consistency", [jt[i] for i in (0, 4, 10, 14)] == [0, 0, 0, 0] and sum(jt) == 11)

    # ── ⑦ 槽14 覆写三例（家族语义由派生覆写定义） ──
    o1 = pc(d94, "FUN_6f2d7b40")
    ck("ovr-loading-gate", re.search(r"\(in_ECX \+ 0x168\) == 1", o1) is not None and "FUN_6f2cdba0" in o1 and "FUN_6f09ba20" in o1)
    o2 = pc(d94, "FUN_6f367c70")
    ck("ovr-200-gate", "FUN_6f09ba20" in o2 and re.search(r"in_ECX\[200\] != 0", o2) is not None)
    o3 = pc(d94, "FUN_6f3a2e10")
    ck("ovr-mask", re.search(r"in_ECX\[0x182\] & \*\(uint \*\)\(param_1 \+ 0x14\)", o3) is not None and re.search(r"\*in_ECX \+ 0x10\)\)\(local_30\)", o3) is not None)
    lay = pc(d94, "FUN_6f098f50")
    ck("layer-node", "AULAYERNODE" in lay and "CLayer::LAYERNODE::vftable" in lay)

    # ── ⑧ xref 池计数（原始清单长度） ──
    # e94a results: [batch, xrefs(6f2c0920), xrefs(6fbe5384)]
    dja = json.loads((RAW / RAWS[0]).read_text(encoding="utf-8"))
    x1 = json.loads(dja["results"][1]["result"]["content"][0]["text"])["normalized_result"]
    x2 = json.loads(dja["results"][2]["result"]["content"][0]["text"])["normalized_result"]
    ck("pool-getter-38", len(x1) == 38, str(len(x1)))
    ck("pool-dat-4", len(x2) == 4, str(len(x2)))
    djc = json.loads((RAW / RAWS[2]).read_text(encoding="utf-8"))
    xr = [json.loads(djc["results"][i]["result"]["content"][0]["text"])["normalized_result"] for i in range(1, 6)]
    ck("xref-focus-18", len(xr[0]) == 18, str(len(xr[0])))
    ck("xref-slot4-157", len(xr[1]) == 157, str(len(xr[1])))
    ck("xref-slot14-90", len(xr[2]) == 90, str(len(xr[2])))
    ck("xref-slot5-1272", len(xr[3]) == 1272, str(len(xr[3])))
    ck("xref-cd50-4", len(xr[4]) == 4, str(len(xr[4])))
    vt_zone = [x for x in xr[1] if int(x, 16) >= 0x6F950000 and int(x, 16) < 0x6F9A0000]
    ck("slot4-vtable-zone", len(vt_zone) >= 140, str(len(vt_zone)))

    # ── 摘要生成（确定性） ──
    raw_sha = {f: hashlib.sha256((RAW / f).read_bytes()).hexdigest() for f in RAWS}
    ok = sum(1 for c_ in checks if c_[0])
    lines = []
    A = lines.append
    A("# E-0094 CGlueMgr 事件分发与消息宿主面：投递链/广播上冒/消息宿主排除项收口")
    A("# probe_e0094_event_dispatch.py 确定性重生成（无时间戳；UTF-8/LF）")
    A("# 身份：Game.dll sha256=" + GAME_SHA)
    A("# 输入 raw（sha256 前 16）：")
    for f in RAWS:
        A("#   %s %s" % (f, raw_sha[f][:16]))
    A("# 方法：伪码结构断言 %d 条 + 跳表字节直读断言；下面为分类表与断言结果。" % len(checks))
    A("")
    A("## 断言：%d/%d 通过" % (ok, len(checks)))
    for good, name, detail in checks:
        A("  [%s] %s %s" % ("ok" if good else "FAIL", name, detail))
    A("")
    A("## 一、投递链定案（槽14-24 → 槽4 → 槽5 → 观察者哈希）")
    A("- 槽14-24 = 11 个同形别名 thunk（E-0059 尾跳族）：虚调用落本对象 vtable+0x10 = 槽4；")
    A("  槽号本身被丢弃——11 槽在基类层无独立语义，语义由派生类逐槽覆写定义（见 §四）。")
    A("- 槽4 FUN_6f0991f0：*(event+0xC)=this（登记分发宿主）→ FUN_6f0562e0；")
    A("  FUN_6f0562e0：this->vt+0x14（槽5）(event+8, event)。事件结构已知字段：+0xC=宿主对象、")
    A("  +0x8=事件键（观察者哈希桶键）、+0x14=掩码/种类位、+0x24/+0x28=float 坐标（FUN_6f3a2e10 消费）。")
    A("- 槽5 FUN_6f056300：守卫 this[2]!=0 → this[1]++ → FUN_6f056340 → 引用计数回落自删。")
    A("- FUN_6f056340：观察者桶表 this+4，桶键 = event键 & (this[1]-1)（掩码 this[1]，计数 this+2 ushort），")
    A("  逐节点派发（this[0]==1 时含摘链）；观察者注册面 = 槽2（E-0059 CObserver 事件注册）互证。")
    A("")
    A("## 二、广播三族与上冒对（31-35 逐槽体）")
    A("- 槽31 FUN_6f09b8b0：守卫 this+0x30==0 → 子链（this+0x1c 首、+8 链）逐个 child->vt+0x7C(槽31)(param)。")
    A("- 槽32 FUN_6f09b8e0：守卫 *(float*)(this+0x34)<=0.0 → 子链 child->vt+0x80(槽32)(param)。")
    A("- 槽33 FUN_6f09b7f0：守卫 this+0x2c==0 → 接管者 DAT_6fbb9d8c==this 时 FUN_6f09cd50(param) →")
    A("  子链 child->vt+0x84(槽33)(param)。渲染上下文三守卫（+0x30 int/+0x34 float/+0x2c int）。")
    A("- 槽34 FUN_6f09b830：FUN_6f099990 沿 this+0x20 链找最近 +0x2c 非零者 → FUN_6f09cd50(值)；")
    A("  有父（this+0x38）→ FUN_6f0985b0(父) → 尾跳 父->vt+0xD4（槽53）。")
    A("- 槽35 FUN_6f09b860：FUN_6f09cd50(0)；有父 → FUN_6f09c880(父) → 尾跳 父->vt+0xD0（槽52）。")
    A("  上冒目标 = 父对象槽52/53 可见位对（E-0059 命名互证）；FUN_6f09cd50/85b0/c880 均走")
    A("  FUN_6f0ca010/0ca0f0 渲染状态机（0x6f0ca020 单例消费）。")
    A("")
    A("## 三、槽3/槽9 与消息宿主（E-0087 排除项全收口）")
    A("- 槽3 基线 FUN_6f09b470：this+0x20（当前屏）非空 → 尾跳 当前屏->vt+0xC（屏槽3 事件分发器）——")
    A("  CGlueMgr 槽3 = 向当前屏转发的基线（E-0064 消费侧闭合）。")
    A("- 槽9 FUN_6f099210：渲染递归主槽：守卫 this[0x2c]&3 / &0x20；调 vt+0xB8(槽46 边界)/vt+0xBC(槽47 内衬)")
    A("  取矩形入 param_1[2..5]；+0x2c&4 且 &8 时翻转 param_1[0xb] 可见位并换入/出全局 DAT_6fbb9dfc/e00；")
    A("  FUN_6f098690/FUN_6f78a1d0/FUN_6f0e3980 变换+绘制链。")
    A("- FUN_6f14db00 引擎预滤：DAT_6fbda9c8 总门 → 加速键表数组（DAT_6fbda9e4 计数/DAT_6fbda9e8 表，")
    A("  项+0x18 hAccTable/+0x10 hWnd）TranslateAcceleratorA；WM_KEYDOWN(0x100)+wParam==0x2e(VK_DELETE)")
    A("  特例继续分发 → DAT_6fbda9d4 计数循环逐槽调 FUN_6f14e350（UI 分发器）→")
    A("  SendMessageA(DAT_6fbda9a8, 0x407, 0, msg) 中继。")
    A("- FUN_6f14e350（115 指令体复核 + 跳表直读）：ESC+KEYDOWN → FUN_6f149710(hwnd) 命中解析 →")
    A("  type==4 且 GetWindowLongA(child+0x14, GWL_ID(-0x10))&4 → FUN_6f14b7c0；WM_CHAR → type==4")
    A("  FUN_6f14af70 / type==10 FUN_6f14afa0 / 返回 0 → FUN_6f14d370 MessageBeep；VK_RETURN+KEYDOWN →")
    A("  child+4 位 0x40 门 → 跳表索引=child[+0x10]-6（15 路字节表 0x6f14E4AC=")
    A("  [0,1,1,1,0,1,1,1,1,1,0,1,1,1,0]，0=激活路 → 仅 type∈{6,10,0x10,0x14} 调 child->vt+0x1C(槽7)")
    A("  激活；双路目标 0x6F14E427/0x6F14E432）；TAB+KEYDOWN → FUN_6f14b050 焦点门（this+4==FUN_6f14d670）→")
    A("  修饰键态 FUN_6f14d8b0（VK 0x11/0x10/0x12 三态探针）分流 FUN_6f14bca0（列表内 0x5C 取/0x58 设")
    A("  焦点索引 ±1 环绕，项类型 +0x10==0xF）或 FUN_6f14d190（兄弟 +0x30 序全表遍历 +")
    A("  FUN_6f14afe0/6f14b1a0 双门，PostMessageA(hwnd, 0x28, 项+0x14, 1)）；默认 IsDialogMessageA。")
    A("- FUN_6f152070 字符类别验证器（E-0072 互证）：ch≤0x1F 恒过；否则按 DL 位允许集：bit0=字母、")
    A("  bit1=数字、bit2=+-、bit3='.'、bit4=空格、bit5='_'、bit6=≤0x7E；任一不允许即拒。")
    A("- FUN_6f14c5f0 ESC 回调：this+0xC 函数指针非空则以 (p1,p2,p3,this+0x10) 调用。")
    A("- FUN_6f149710 hwnd 解析器：子表（this+0x18 计数/this+0x1C 数组）逐个 child->vt+0x4C(槽19)(msg)")
    A("  命中测试，返回首个命中子对象 → **槽19=命中测试谓词**（帧族）。")
    A("")
    A("## 四、槽14 覆写三例与家族语义机制")
    A("- FUN_6f2d7b40：this+0x168==1（装载态门，E-0064 CLoading 家族互证）→ FUN_6f2cdba0，否则落基体")
    A("  FUN_6f09ba20——派生类逐槽覆写+基体回退的直接实证。")
    A("- FUN_6f367c70：先基体 FUN_6f09ba20(param)，后 this[200]（+0x320）门与大局部事件结构处理。")
    A("- FUN_6f3a2e10：基体先行；param+0x14 掩码 & this[0x182] → 写 this[0x183] + FUN_6f0bc8d0(1)；")
    A("  param+0x24/+0x28 float 经 this[0x1CB..0x1D2] 变换后构造 16B 事件结构，虚派发 this->vt+0x10（槽4）。")
    A("- FUN_6f098f50：CLayer::LAYERNODE 层节点压栈（AU 内存标记），消费焦点持有者全局并调 +0xD8（槽54）卸载。")
    A("- **事件语义机制定案**：基类 11 槽同为别名；派生屏幕逐槽覆写装载/事件门（CLoading 槽14/20/21/27、")
    A("  本刀三例），屏级「逐事件号处理器语义」由 槽3 分发器 case 号（E-0064 面）+ 槽55 注册对驱动，")
    A("  非槽14-24 槽号本身——matrix 各屏行未决沿 E-0064 raw 普查收口，不属本刀。")
    A("")
    A("## 五、构建器装载路径（E-0090 未决沿收口）")
    A("- FUN_6f090e30：FUN_6f092050(name) 查具名模板哈希（Ordinal_590 哈希、表 this+0x1C、掩码 +0x24、")
    A("  0xC 步节点、Ordinal_508 比名——与 E-0085 HASHLOOK 0x6f073950 同构）；命中 → *out=节点+0x1C，")
    A("  返 节点+0x18；未中 → 静态表 DAT_6fb66230[idx]（idx=in_EDX）。")
    A("- FUN_6f0516f0：this+8 引用对象非空 → 返 +0x1C 名字，否则 0（E-0053 行为描述体级确认）。")
    A("")
    A("## 六、xref 池与归属")
    A("- FUN_6f2c0920（CGlueMgr 单例 getter）调用点 38；DAT_6fbe5384 直读点 4（3 点在 getter 体内）。")
    A("- 槽4 体 0x6f0991f0 引用 157（vtable 数据区 [0x6f950000,0x6f9A0000) 内 %d——帧族 vtable 全景）；" % len(vt_zone))
    A("- 槽14 体 0x6f09ba20 引用 90（vtable 数据 + 3 代码点=覆写三例的基体直调）；")
    A("- 槽5 体 0x6f056300 引用 1272（几乎每个帧族 vtable 均含）；FUN_6f09cd50 引用 4（33/34/35 + 0x6f0c1904）。")
    A("- 焦点持有者 DAT_6fbb9d98 消费 18 点（0x6f09xxxx 管理区 10 + 0x6f0aed/0x6f0beb 渲染区 + 0x6f29cf99）。")
    A("")
    A("## 未决")
    A("① 槽14-24 逐槽号语义名：基类层为别名（本刀定案），派生屏逐槽覆写普查沿 E-0064 raw 展开（他刀面）。")
    A("② FUN_6f056340 观察者节点回调调用形状（walker 摘链体未逐句转录）与观察者注册面（槽2 体）逐参。")
    A("③ CControl 槽60/61（E-0074）→ 屏槽3 事件号起源链（槽55 注册对 → 通知上冒）未投；")
    A("   屏级事件号定名依赖该链。④ [0x6fbdab7c/78] 退出对写侧、外框入口（E-0087 遗留）未触。")
    A("⑤ 槽19 命中测试实参（param_1=LPMSG）到点坐标的字段换算未逐参。")
    A("")
    A("## 适用范围")
    A("静态结构、调用形状、跳表字节与守卫/字段偏移。不含运行时行为。所有结论可追溯")
    A("evidence/raw/out-…-e94*.json（subject=Game.dll %s）与本探针断言清单。" % GAME_SHA[:16])

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    failed = [n for g, n, _ in checks if not g]
    if failed:
        print("FAILED:", failed)
        return 1
    print("assertions %d/%d ok -> %s" % (ok, len(checks), OUT))
    return 0


if __name__ == "__main__":
    sys.exit(main())
