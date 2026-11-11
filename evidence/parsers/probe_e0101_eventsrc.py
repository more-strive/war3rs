#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0101 F-EVT-SRC 控件事件号起源链——确定性探针。

输入：evidence/raw/out-…-e101a/b/c（共享桥 3 job）+ e94e（E-0094 派发回调体复用）
     + e64a（E-0064 槽55 loader 语料）+ Game.dll 活档（CControl vtable 槽值直读）。
断言：起源链逐环结构断言；摘要确定性重生成（UTF-8/LF 双跑同哈希）。
输出：evidence/summaries/e0101-event-src.txt
"""
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = ROOT / "evidence" / "summaries" / "e0101-event-src.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAWS = [
    "out-20261111050458-e101a-eventsrc-mgft.json",
    "out-20261111050544-e101b-bind-yjbp.json",
    "out-20261111050722-e101c-slot2-1jdo.json",
    "out-20261111030910-e94e-event-final-8xa1.json",
    "out-20261110134412-e64a-overrides-nrdw.json",
]
checks = []


def ck(name, cond, detail=""):
    checks.append((bool(cond), name, detail))


def items_of(fname):
    d = json.loads((RAW / fname).read_text(encoding="utf-8"))
    txt = d["results"][0]["result"]["content"][0]["text"]
    inner = json.loads(txt)
    subj = inner["subject"]["digest"]["sha256"]
    return inner["normalized_result"]["items"], subj


def pc(table, key):
    name, text, status = table[key]
    ck("status-ok:" + key, status == "ok", status)
    return text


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
    tables = {}
    for f in RAWS[:-1]:
        items, subj = items_of(f)
        ck("subject-sha:" + f, subj == GAME_SHA, subj[:16])
        t = {}
        for it in items:
            e = (it["procedure"]["name"], it.get("pseudocode") or "", it["status"])
            t[it["address"]] = e
            t.setdefault(it["procedure"]["name"], e)
        tables[f] = t
    # e64a：E-0064 旧版 raw，results[] 每项一个函数（normalized_result 可能是串或 items 表）
    d64 = json.loads((RAW / RAWS[-1]).read_text(encoding="utf-8"))
    e64_parts = []
    for r in d64["results"]:
        try:
            txt = r["result"]["content"][0]["text"]
        except Exception:
            continue
        try:
            inner = json.loads(txt)
        except Exception:
            e64_parts.append(txt)
            continue
        nr = inner.get("normalized_result")
        if isinstance(nr, dict) and "items" in nr:
            e64_parts.extend(it.get("pseudocode") or "" for it in nr["items"])
        elif isinstance(nr, str):
            e64_parts.append(nr)
    e64 = "\n".join(e64_parts)

    a = tables[RAWS[0]]
    b = tables[RAWS[1]]
    c = tables[RAWS[2]]
    d94 = tables[RAWS[3]]

    # ── ① 活档：CControl 主 vtable 槽值 ──
    data, va2off = pe()
    vt = 0x6F95CBF4
    slots = struct_slots = [int.from_bytes(data[va2off(vt) + i * 4:va2off(vt) + i * 4 + 4], "little") for i in range(68)]
    for idx, want in [(2, 0x6F056AF0), (3, 0x6F09B470), (7, 0x6F09D000), (19, 0x6F0BEEA0),
                      (60, 0x6F0BEFD0), (61, 0x6F0BF010), (66, 0x6F0BF4F0), (67, 0x6F0A95F0)]:
        ck("vt-slot%d" % idx, slots[idx] == want, "0x%x" % slots[idx])

    # ── ② 注册对：2922d0 三步 + 7c0920 控件集 + 0bf020 绑定原语 ──
    reg = pc(a, "0x6f2922d0")
    ck("reg-3step", "FUN_6f09ef40()" in reg and "FUN_6f7c0920" in reg and "FUN_6f0bf020(param_2,in_ECX,1)" in reg)
    cs = pc(a, "0x6f7c0920")
    ck("ctlset-tag", "CControlSet.cpp" in cs and re.search(r"Ordinal_401\(0x14,", cs) is not None)
    ck("ctlset-link", re.search(r"param_1 \+ 4\) = \*\(int \*\)\(param_1 \+ 4\) \+ 1", cs) is not None
       and re.search(r"\(in_ECX \+ 4\)", cs) is not None)
    bind = pc(b, "0x6f0bf020")
    ck("bind-pos", re.search(r"\(\*in_ECX \+ 8\)\)\(0x40090064,param_1,param_2\)", bind) is not None)
    ck("bind-neg", "FUN_6f056e00(0x40090064,param_2)" in bind)

    # ── ③ slot2 注册记录：AUObserverEventReg 节点 ──
    s2 = pc(c, "0x6f056af0")
    ck("s2-tag", "AUObserverEventReg" in s2)
    ck("s2-key", re.search(r"pcVar6\[1\] - 1 & param_1", s2) is not None)
    ck("s2-fields", re.search(r"puVar7\[1\] = param_1;", s2) is not None
       and re.search(r"puVar7\[3\] = param_2;", s2) is not None
       and re.search(r"puVar7\[2\] = param_3;", s2) is not None
       and re.search(r"param_3 \+ 4\) = \*\(int \*\)\(param_3 \+ 4\) \+ 1", s2) is not None)
    ck("s2-dedup", re.search(r"puVar7\[1\] == param_1\)", s2) is not None)

    # ── ④ 派发回调（E-0094 未决②闭合）：id 匹配→载荷覆写 event+8→观察者槽3 ──
    disp = pc(d94, "FUN_6f056340")
    ck("disp-match", re.search(r"pppppuVar7\[1\] == param_1", disp) is not None)
    ck("disp-payload", re.search(r"\*\(undefined4 \*\*\*\*\*\)\(param_2 \+ 8\) = pppppuVar7\[3\];", disp) is not None)
    ck("disp-callback", re.search(r"\(\*\(code \*\)\(\*\w+\)\[3\]\)\(param_2\)", disp) is not None)

    # ── ⑤ 槽7 激活：全局活动控件切换 + 槽37/36 通知 ──
    s7 = pc(b, "0x6f09cfd0")
    ck("act-global", "DAT_6fbb9d90" in s7)
    ck("act-notify", re.search(r"\*DAT_6fbb9d90 \+ 0x94\)\)\(\)", s7) is not None)
    ck("act-set", re.search(r"\*in_ECX \+ 0x90\)\)\(\)", s7) is not None)
    s7b = pc(a, "0x6f09d000")
    ck("act-fwd", "FUN_6f09cfd0" in s7b)

    # ── ⑥ 槽66 可见性传播（E-0074 未决①闭合） ──
    s66 = pc(a, "0x6f0bf4f0")
    ck("vis-delta", "FUN_6f0be380(0x10)" in s66 and "FUN_6f0be380(0x40)" in s66 and "FUN_6f0be380(0x20)" in s66)
    ck("vis-child65", re.search(r"\*in_ECX \+ 0x104\)\)\(0\)", s66) is not None)
    ck("vis-bubble5253", re.search(r"\+ 0xd0\)\)\(\)", s66) is not None and re.search(r"\+ 0xd4\)\)\(\)", s66) is not None)
    ck("vis-unload", re.search(r"\+ 0xd8\)\)\(1\)", s66) is not None)
    s67 = pc(a, "0x6f0a95f0")
    ck("s67-gate", "FUN_6f0be2d0" in s67 and "FUN_6f0bf2f0" in s67)

    # ── ⑦ 槽55 loader 语料（OptionsMenu 注册对实例） ──
    for name, eid in [("GameplayButton", "0"), ("VideoButton", "1"), ("SoundButton", "2")]:
        ck("opt55-%s" % name, ('FUN_6f2922d0("%s",%s)' % (name, eid)) in e64)
    ck("opt55-ctlset", e64.count("FUN_6f7c0920(") >= 11)

    # ── ⑧ 6f149710 池：仅键盘面（鼠标路径不用此解析器） ──
    dja = json.loads((RAW / RAWS[0]).read_text(encoding="utf-8"))
    x = json.loads(dja["results"][1]["result"]["content"][0]["text"])["normalized_result"]
    ck("hwnd-pool-4", len(x) == 4, str(len(x)))
    ck("hwnd-pool-disp", sum(1 for s_ in x if s_.startswith("0x6f14e3")) == 3, str([s_ for s_ in x]))

    # ── 摘要 ──
    raw_sha = {f: hashlib.sha256((RAW / f).read_bytes()).hexdigest() for f in RAWS}
    ok = sum(1 for c_ in checks if c_[0])
    L = []
    A = L.append
    A("# E-0101 F-EVT-SRC 控件事件号起源链：激活→观察者注册→派发→屏槽3 全链定案")
    A("# probe_e0101_eventsrc.py 确定性重生成（无时间戳；UTF-8/LF）")
    A("# 身份：Game.dll sha256=" + GAME_SHA)
    for f in RAWS:
        A("#   %s %s" % (f, raw_sha[f][:16]))
    A("# 断言 %d/%d 通过（含 CControl vtable 8 槽活档直读）" % (ok, len(checks)))
    for g, n, d_ in checks:
        A("  [%s] %s %s" % ("ok" if g else "FAIL", n, d_))
    A("")
    A("## 一、注册对机制（槽55 → 控件观察者表）")
    A("- 槽55 loader 惯用法（E-0064 raw 实证，COptionsMenu）：`FUN_6f2922d0(\"控件名\", 事件号)`")
    A("  = FUN_6f09ef40（查子控件→+0x18）→ FUN_6f7c0920（CControlSet.cpp:0x17，0x14B 节点挂")
    A("  screen+4 双向控件集链，控制+4 引用计数++，节点[3]=可见门控(控件+0xb0&3)）")
    A("  → **FUN_6f0bf020(事件号, screen, 1)**。")
    A("- FUN_6f0bf020 绑定原语：正路径 `control->vt+8`（槽2）`(0x40090064, 事件号, screen)`；")
    A("  负路径 FUN_6f056e00(0x40090064, screen) 反注册。")
    A("- 槽2 FUN_6f056af0：控件观察者哈希表（FUN_6f0565e0(1) 头：[1]=掩码、+4 桶表），桶键=")
    A("  **0x40090064（控件事件类别常量，非逐屏事件号）**；节点类型 **AUObserverEventReg**：")
    A("  **[1]=0x40090064 类别键、[2]=观察者（screen，引用计数++）、[3]=载荷=逐屏事件号**；")
    A("  (键,观察者) 对去重重注册；观察者 0 注册=摘链删除（负路径语义）。")
    A("")
    A("## 二、派发回调（E-0094 未决②闭合）：观察者→屏槽3")
    A("- FUN_6f056340 桶走查：`node[1]==event+8`（即类别键 0x40090064 命中）→")
    A("  **`event->+8 = node[3]`（载荷=逐屏事件号覆写事件结构！）** → `node[2]->vt+0xC`（观察者槽3）")
    A("  以事件结构调用，返回非 0 置 consumed。")
    A("- **事件号语义定案**：屏槽3 收到的 case 号 = 槽55 注册时写入节点[3] 的载荷；")
    A("  同控件可被多屏观察（(键,观察者) 对去重），载荷逐注册独立。")
    A("")
    A("## 三、激活语义（槽7）与通知位（槽66/67）")
    A("- 槽7 基体 FUN_6f09d000→FUN_6f09cfd0：this != 全局活动控件 DAT_6fbb9d90 时：")
    A("  旧活动控件->vt+0x94（槽37）→ DAT_6fbb9d90=this → this->vt+0x90（槽36）——")
    A("  **激活=活动控件全局切换 + 双侧通知**（E-0094 VK_RETURN types 6/10/0x10/0x14 的落点）。")
    A("- 槽66 基体 FUN_6f0bf4f0（E-0074 未决①闭合）：可见性 delta 位驱动——0x10→vt+0x104")
    A("  （槽65）取子项(0)+按 FUN_6f0be360(2) 走父槽52/53 可见位对；0x40→子项(1)+门控(1|0x10)")
    A("  走 52/53；0x20→卸载 this+0x1bc/0x1c0 引用（槽54(+0xd8)(1)+引用计数回落自删）——")
    A("  与 E-0094 上冒 34/35→父 52/53 同目标族。")
    A("- 槽67 基体 FUN_6f0a95f0：param 门→FUN_6f0be2d0 / FUN_6f0bf2f0（E-0074 未决④薄件之一）。")
    A("- CControl 主 vtable 活档槽值（0x6f95cbf4）：slot2=0x6f056af0 slot3=0x6f09b470 slot7=0x6f09d000")
    A("  slot19=0x6f0beea0 slot60=0x6f0befd0 slot61=0x6f0bf010 slot66=0x6f0bf4f0 slot67=0x6f0a95f0。")
    A("")
    A("## 四、全链图（本刀闭合段）")
    A("```")
    A("槽55 装载: FUN_6f2922d0(\"Btn\",N) → [find ctrl] → [CControlSet 挂链] → control.slot2(0x40090064,N,screen)")
    A("                                                            └─ AUObserverEventReg{键=0x40090064, 观察=screen, 载荷=N}")
    A("用户激活:  槽7 → 全局活动控件 DAT_6fbb9d90 切换（旧37/新36）")
    A("控件 fire: control.slot4(event{+8=0x40090064}) → event+0xC=control → slot5 守卫")
    A("          → FUN_6f056340 桶查键 0x40090064 → 命中载荷 N 覆写 event+8 → screen.slot3(event)")
    A("          → 屏槽3 switch(N) = E-0064 逐屏处理器表 ✓")
    A("```")
    A("")
    A("## 未决")
    A("① **fire 触发点**：鼠标点击/回车确认后调用控件槽4/5（event+8=0x40090064）的调用方未定位——")
    A("  精确探针已登记：Ghidra 立即数 0x40090064 全库检索=全部 fire 点；6f149710 xref 池仅 4 处")
    A("  （键盘分发器×3 + TAB 取焦点 6f149750×1）实证鼠标路径不走 hwnd 解析器。")
    A("② 槽36/37 基体（激活双侧通知内容）。③ 槽65 体（子项枚举）。④ AUObserverEventReg 摘链")
    A("  与析构次序（slot2 内联段已见，未逐句）。⑤ 每屏事件号全表：机制已闭合，24 屏逐屏")
    A("  (控件名→事件号) 全量抽取沿 E-0064 raw 批量机械展开（下一刀面）。")
    A("")
    A("## 适用范围")
    A("静态结构/调用形状/字段偏移/活档槽值；不含运行时行为。互证：E-0074（槽60/61→66/67 通知链）、")
    A("E-0094（槽4/5/派发器/槽3 转发/上冒52/53）、E-0064（槽55/槽3 面）、E-0061（焦点移交 DAT_6fbb9d98 族——")
    A("注意 DAT_6fbb9d90=活动控件 与 DAT_6fbb9d98=焦点持有者 为两个不同全局）。")

    OUT.write_text("\n".join(L) + "\n", encoding="utf-8", newline="\n")
    failed = [n for g, n, _ in checks if not g]
    if failed:
        print("FAILED:", failed)
        return 1
    print("assertions %d/%d ok -> %s" % (ok, len(checks), OUT))
    return 0


if __name__ == "__main__":
    sys.exit(main())
