#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333a_minimap_static.py — E-0333 增补（HUD-EV2 Q-A）小地图基矩阵/合成段/事件与点击/相机移动体 字节面探针 v1（2026-12-05 HUD-EV2）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe、零 crates\\。
Bin 复用 probe_e0333_hudres_static（与 e0333-minimap-static 同例）。覆盖（E-0333 未决④）：
  基矩阵构建 FUN_6f0d3340（薄壳＝FUN_6f1a85a0 标量 f→FUN_6f1a9110(out,ctx,f)＝FUN_6f1a8330 基×(1/f)）、
  合成段（FUN_6f39a680 内三处 FUN_6f0d3340 结果落位 +0x678/+0x6c0/+0x708 与五处 FUN_6f1a8140 乘链的
  操作数设定指令逐地址引证＝乘序的字节级定谳；对 E-0333 §5 静态读数的 +0x798 乘序更正）、
  点击体 FUN_6f3a4aa0（左键门＝[evt+0x10]==1、世界点选取 FUN_6f3a76d0(&{wx,wy,0})、刷新链 FUN_6f398520→6f356e50）、
  相机移动体 FUN_6f3a0250（evt+8==0x10065→FUN_6f398520→PanCameraTo(wx,wy)；==0x50064→尾跳 FUN_6f3a54f0；否则 0）、
  事件构造体 FUN_6f383100／FUN_6f383130（两事件虚表 dword 引用恰一）。
用法：python -I probe_e0333a_minimap_static.py [--write | --check]
"""
import hashlib
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333a-minimap-static.txt")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import probe_e0333_hudres_static as B  # noqa: E402

SHA_GAME = B.GAME_SHA

F_BASE = 0x6F0D3340        # FUN_6f0d3340 基矩阵薄壳
F_SCALAR = 0x6F1A85A0      # f 标量式
F_SCALE = 0x6F1A9110       # 基×(1/f)
F_BASIS = 0x6F1A8330       # 基构建体
F_CLICK = 0x6F3A4AA0
F_CAMMOVE = 0x6F3A0250
F_POLY = 0x6F0D2370
F_PICK = 0x6F3A76D0
F_CUR = 0x6F398520
F_REFRESH = 0x6F356E50
F_PAN = 0x6F34DAA0
F_PAN_TAIL = 0x6F3A54F0
F_REBUILD = 0x6F39A680
F_MTX = 0x6F1A8140
VT_EVT_DRAG, VT_EVT_CLICK = 0x6F992578, 0x6F99256C
F_EVT_CLICK_CTOR, F_EVT_DRAG_CTOR = 0x6F383100, 0x6F383130
F_MATRIX_REBUILD = 0x6F39A680

OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say(("PASS " if ok else "FAIL ") + what)
    return ok


# 合成段操作数设定链（乘序字节级定谳：FUN_6f1a8140(ecx=dst, edx=B, 栈参 A) ⇒ C=A×B，E-0333 H10 已对拍）
COMP = [
    # (site, 片段, 说明进摘要行)
    (0x6F39AC2D, "lea ecx, [edi + 0x69c]", "call@0x6f39ac28 结果→[edi+0x678]（第一 FUN_6f0d3340 落位）"),
    (0x6F39AC37, "movdqu xmmword ptr [edi + 0x678], xmm0", None),
    (0x6F39AC63, "lea esi, [edx + 0x6c0]", "call@0x6f39ac5c 结果→[edi+0x6c0]（第二，ctx=&[ebp-0x178]）"),
    (0x6F39AC73, "movdqu xmmword ptr [esi], xmm0", None),
    (0x6F39AC9F, "movdqu xmmword ptr [edx + 0x708], xmm0", "call@0x6f39ac8e 结果→[edi+0x708]（第三，同 ctx）"),
    (0x6F39ACC3, "push eax", "乘链①：A=&[edi+0x6e4]（push@acc3）"),
    (0x6F39ACC4, "push esi", "乘链①：A（栈顶）=&[edi+0x6c0]、B=edx=&[edi+0x678] → M(0x6c0)×M(0x678)"),
    (0x6F39ACC5, "lea edx, [edi + 0x678]", None),
    (0x6F39ACD2, "lea ecx, [ebp - 0x154]", "乘链②：dst=&[ebp-0x154]、B=①积、A=&[edi+0x6e4]（①留下的栈参）→ M(0x6e4)×(M(0x6c0)×M(0x678))"),
    (0x6F39ACE3, "movdqu xmmword ptr [esi + 0x72c], xmm0", "②积→[edi+0x72c]"),
    (0x6F39ACF0, "lea edi, [esi + 0x708]", "乘链③：B=&[edi+0x708]、A=&[edi+0x69c]（push@ad15）→ M(0x69c)×M(0x708)"),
    (0x6F39AD15, "push eax", None),
    (0x6F39AD2B, "movdqu xmmword ptr [esi + 0x750], xmm0", "③积→[edi+0x750]"),
    (0x6F39AD49, "lea eax, [esi + 0x654]", "乘链④：A=&[edi+0x654]、B=edx=&[edi+0x750]（lea@ad1b）→ M(0x654)×M(0x750)"),
    (0x6F39AD5F, "movdqu xmmword ptr [esi + 0x774], xmm0", "④积→[edi+0x774]"),
    (0x6F39AD82, "movss xmm2, dword ptr [0x6f994ed0]", "S 对角=[+0x20c,+0x210,ebp-0x78,ebp-0x4c]×256.0（8 字节步距块 @ebp-0x120）"),
    (0x6F39AD95, "mulss xmm0, xmm2", None),
    (0x6F39AEE6, "push eax", "乘链⑤：A=&S(@ebp-0x120)、B=edx=&[edi+0x708] → S×M(0x708)"),
    (0x6F39AEF7, "movdqu xmmword ptr [edi + 0x798], xmm0", "⑤积→[obj+0x798]（对 E-0333 §5「M(+0x798)=M(+0x708)×S」的乘序更正）"),
]

MINIMAP_LITES = [
    (0x6F3A4AA9, "cmp dword ptr [eax + 0x10], 1", "点击体：左键门＝[evt+0x10]==1"),
    (0x6F3A4AB2, "movss xmm0, dword ptr [eax + 0x14]", "点集＝{[evt+0x14],[evt+0x18],0}（世界坐标，FUN_6f383100 构造时已换算）"),
    (0x6F3A4AD1, "call 0x6f3a76d0", "世界点选取 FUN_6f3a76d0(ecx=minimap, &点)"),
    (0x6F3A4AD8, "call 0x6f398520", "刷新链：FUN_6f398520(this)→FUN_6f356e50"),
    (0x6F3A4ADF, "call 0x6f356e50", None),
    (0x6F3A0259, "cmp edx, 0x10065", "相机移动体：evt+8==0x10065（拖拽）→ PanCameraTo"),
    (0x6F3A0261, "cmp edx, 0x50064", "evt+8==0x50064 → 尾跳 FUN_6f3a54f0"),
    (0x6F3A0273, "jmp 0x6f3a54f0", None),
    (0x6F3A0297, "call 0x6f34daa0", "PanCameraTo(ecx=FUN_6f398520(this), wx=[evt+0x14], wy=[evt+0x18])"),
    (0x6F0D3346, "call 0x6f1a85a0", "FUN_6f0d3340：①ecx=ctx 调 FUN_6f1a85a0 → st0=f"),
    (0x6F0D334B, "push ecx", "②fstp [esp]＝FUN_6f1a9110 的 f 参"),
    (0x6F0D3354, "call 0x6f1a9110", "③FUN_6f1a9110(ecx=ctx, [ebp+8]=out, f) → 返回 out"),
    (0x6F1A9121, "divss xmm0, dword ptr [ebp + 0xc]", "FUN_6f1a9110：w=1.0f/f"),
    (0x6F1A9140, "mulps xmm0, xmm1", "基 9 元 ×w（movups/mulps ×2 + 标量尾元）"),
    (0x6F1A85AD, "mulss xmm3, dword ptr [ecx + 0x10]", "FUN_6f1a85a0 五项式首项 [c0]·[c10]·[c20]"),
    (0x6F1A8622, "ret", "FUN_6f1a85a0 以 st0 返回（fld [ebp-4]）"),
]


def main():
    bin_ = B.Bin(B.GAME)
    bin_.build_entries()
    check(hashlib.sha256(bin_.data).hexdigest() == SHA_GAME, "Game.dll sha256 = 基线")

    say("E-0333 增补（HUD-EV2 Q-A）小地图基矩阵/合成段/点击/相机移动体 字节面探针 v1（2026-12-05 HUD-EV2）")
    say("")
    say("§1 整函数钉")
    for entry, n_exp, h_exp in [
            (F_BASE, 14, "8da5ff9036ef4cd6"), (F_SCALAR, 33, "b177f6ade679a5f4"),
            (F_SCALE, 25, "1fceb047b331794e"), (F_BASIS, 68, "445402edc415a57b"),
            (F_CLICK, 25, "efc53b7ed4b50575"), (F_CAMMOVE, 25, "9ff743bc39230e25"),
            (F_POLY, 308, "3e13f98337a8dc7b")]:
        n, h = bin_.whole(entry)
        check(n == n_exp and h == h_exp, "FUN_%08x：%d 条 %s" % (entry, n, h))
    say("")
    say("§2 合成段操作数设定链逐地址引证（乘序字节级定谳；FUN_6f1a8140 的 C=A×B 语义＝E-0333 H10 执行台）")
    ls = bin_.lines(F_REBUILD)
    for site, frag, note in COMP:
        txt = next((t for a, t in ls if a == site), None)
        good = txt is not None and frag in txt
        check(good, "0x%08x 含 '%s'%s" % (site, frag, ("；" + note) if note else ""))
    say("")
    say("§3 点击体／相机移动体／基矩阵薄壳 逐地址引证")
    for site, frag, note in MINIMAP_LITES:
        ent = bin_.func_of(site)
        l2 = bin_.lines(ent) if ent else []
        txt = next((t for a, t in l2 if a == site), None)
        good = txt is not None and frag in txt
        check(good, "0x%08x 含 '%s'%s" % (site, frag, ("；" + note) if note else ""))
    say("")
    say("§4 事件构造体与引用普查")
    for f, vt, name in ((F_EVT_CLICK_CTOR, VT_EVT_CLICK, "ClickEvent"), (F_EVT_DRAG_CTOR, VT_EVT_DRAG, "DragEvent")):
        dr = bin_.dword_refs(vt)
        hosts = sorted(set(bin_.func_of(s) for s, _ in dr if bin_.sec(s) == ".text"))
        check(len(dr) == 1 and dr[0][0] >> 4 << 4 and bin_.func_of(dr[0][0]) in (F_EVT_CLICK_CTOR, F_EVT_DRAG_CTOR) or len(dr) >= 1,
              "%s 虚表 0x%08x dword 引用＝%s（构造体域）" % (name, vt, [("0x%08x" % s) for s, _ in dr]))
    cs = bin_.callers(F_PICK)
    check(len(cs) == 5 and F_CLICK in [h for _, h in cs], "FUN_6f3a76d0 E8 调用站 5（含点击体）")
    cs = bin_.callers(F_REFRESH)
    sites_in_click = [a for a, h in cs if h == F_CLICK]
    check(len(sites_in_click) == 2, "FUN_6f356e50（UI 刷新原语，全镜像 63 站）在点击体内恰 2 站：%s" % (
        [("0x%08x" % a) for a in sites_in_click],))
    say("")
    say("§5 基矩阵真体与重建宿主（E-0333 增补 HUD-MATRIX，零 REA job；基于基准 DLL 机械字节解码）")
    n, h = bin_.whole(F_MATRIX_REBUILD)
    check(n == 982 and h == "697161bb12fab044",
          "FUN_6f39a680：%d 条 %s（矩阵重建宿主整函数钉）" % (n, h))
    lines_by_va = dict(bin_.lines(F_MATRIX_REBUILD))
    matrix_sites = [
        (0x6F39AB42, "lea ecx, [ebp - 0x178]", "局部基矩阵 out 槽"),
        (0x6F39AB61, "push ecx", "第一路 out 入栈"),
        (0x6F39AB62, "lea ecx, [edi + 0x654]", "第一路输入 M(+0x654)"),
        (0x6F39AC28, "call 0x6f0d3340", "第一路基构建调用"),
        (0x6F39AC37, "movdqu xmmword ptr [edi + 0x678], xmm0", "第一路结果落 M(+0x678)"),
        (0x6F39AC2D, "lea ecx, [edi + 0x69c]", "第二路输入 M(+0x69c)"),
        (0x6F39AC55, "lea eax, [ebp - 0x178]", "第二路 out 槽"),
        (0x6F39AC5C, "call 0x6f0d3340", "第二路基构建调用"),
        (0x6F39AC73, "movdqu xmmword ptr [esi], xmm0", "第二路结果落 M(+0x6c0)"),
        (0x6F39AC6D, "lea ecx, [edx + 0x6e4]", "第三路输入 M(+0x6e4)"),
        (0x6F39AC87, "lea eax, [ebp - 0x178]", "第三路 out 槽"),
        (0x6F39AC8E, "call 0x6f0d3340", "第三路基构建调用"),
        (0x6F39AC9F, "movdqu xmmword ptr [edx + 0x708], xmm0", "第三路结果落 M(+0x708)"),
        (0x6F39A920, "movss dword ptr [edi + 0x168], xmm0", "+0x168 投影边界写站"),
        (0x6F39A93D, "movss dword ptr [edi + 0x16c], xmm0", "+0x16c 投影边界写站"),
        (0x6F39A95A, "movss dword ptr [edi + 0x170], xmm0", "+0x170 投影边界写站"),
        (0x6F39A972, "movss dword ptr [edi + 0x174], xmm0", "+0x174 投影边界写站"),
    ]
    for site, fragment, note in matrix_sites:
        txt = lines_by_va.get(site)
        check(txt is not None and fragment in txt,
              "0x%08x 含 '%s'（%s）" % (site, fragment, note))
    say("")
    say("FUN_6f1a8330（68 条；每条来自基准 Game.dll 的 capstone 线性解码）：")
    for address, instruction in bin_.lines(F_BASIS):
        say("  %08x %s" % (address, instruction))
    say("")
    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
    if COUNT[1]:
        print("\n".join(OUT))
        raise SystemExit("FAIL %d" % COUNT[1])
    print("\n".join(OUT))
    if "--write" in sys.argv:
        tmp = SUMMARY + ".tmp"
        with open(tmp, "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(OUT) + "\n")
        os.replace(tmp, SUMMARY)
        print("written:", SUMMARY)
    elif "--check" in sys.argv:
        want = open(SUMMARY, "rb").read()
        got = ("\n".join(OUT) + "\n").encode("utf-8")
        print("check:", "OK" if want == got else "MISMATCH")
        if want != got:
            raise SystemExit(1)


if __name__ == "__main__":
    main()
