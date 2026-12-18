#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246l_scriptdlg_ev.py v1 — E-0246 增补批 l：ScriptDialog/TimerDialog 显示链深体四件 own-body
#   （R474 沿留②＝e0278⑤「Dialog 显示 UI 链深体——glue 域」；零桥 capstone PE 直读，2026-12-18）
# 目标: testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716...7b09d0c3a
# 面:
#   S0 Game.dll sha256 基线
#   S1 FUN_6f3b1c30 own-body SEQ 30 条逐条＝DialogSetMessage UI 文本写后端（串容器 +0x174/文本帧 +0x170/
#      FUN_6f0aa130 SetText·E-0166 同族/slot53 显·slot52 隐对/FUN_6f3abe40 重排）
#   S2 FUN_6f357250 own-body SEQ 63 条逐条＝DialogDisplay UI 帧创建后端（+0x3b4 单显示槽换出 slot54/
#      FUN_6f350a70 getter 前站 E-0196 收口 join/CENTER SetPoint 父帧 +0x3bc/ac0d0·ac090 注册站 R474 批 k join/
#      +0x244 帧 +0xc 回链/FUN_6f356ac0·FUN_6f3abe40 尾）
#   S3 FUN_6f34d020 own-body 关键站＝TimerDialogDisplay 显后端（容器三联 {+0x398 容量,+0x39c 计数,+0x3a0 数组}·
#      命中 no-op/建锚 float 常量族/vt+0xd4 显/容量增长 pow2≥0x40·FUN_6f354ba0/ret 4·e0313 粗估 0x210B→0x202B 勘正候选）
#   S4 FUN_6f3553e0 own-body 关键站＝隐后端（SEH/命中→邻项重排锚/TRefCnt 数组移除/FUN_6f3560d0 收缩/
#      vt+0xd0 隐/SetMultiboard·SetLeaderboard 刷新 e0311 join/FUN_6f0bd630 布局原语/ret 4·e0313 粗估 0x260B→0x237B 勘正候选）
#   S5 上游单 caller 双向闭链（四件各恰 1 E8＝0x6f22be79/0x6f22b923/0x6f22bedc/0x6f22bee8∈三核 extent）
#      ＋既档身份 join（e0311/E-0177/E-0196/e0264/E-0166/e0313 触点在册）＋FUN_6f2147e0 惰取门/FUN_6f3abe40 重排体新钉
# 输出: evidence/summaries/e246l-scriptdlg.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib
import importlib.util
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = str(Path(__file__).resolve().parent.parent / "summaries" / "e246l-scriptdlg.txt")

lines = []
def out(s=""):
    print(s)
    lines.append(s)
npass = 0
def ok(cond, label):
    global npass
    assert cond, "FAIL: " + label
    npass += 1
    lines.append("[PASS] " + label)

_spec = importlib.util.spec_from_file_location(
    "cells", Path(__file__).resolve().parent / "probe_e0250e_cells.py")
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
img = C.Img(DLL)

data = open(DLL, "rb").read()
sha = hashlib.sha256(data).hexdigest()
assert sha == EXPECT_SHA, "sha mismatch " + sha
out("probe_e246l_scriptdlg_ev v1 — E-0246 增补批 l（ScriptDialog/TimerDialog 显示链深体四件＝R474②/e0278⑤）")
out("target Game.dll sha256 = " + sha)
ok(True, "S0 Game.dll sha256 基线")

TB = img.data[img.traw:img.traw + img.tn]
TVA = img.tva

def seq(va, end_va):
    got = []
    for g in img.iter_func(va, 20000, detail=False):
        if g.address >= end_va:
            break
        got.append((g.address, g.mnemonic, g.op_str))
    return got

def e8(target):
    hits = []
    i = TB.find(b"\xe8")
    while i >= 0:
        if i + 5 <= img.tn:
            t = TVA + i + 5 + struct.unpack_from("<i", TB, i + 1)[0]
            if t == target:
                hits.append(TVA + i)
        i = TB.find(b"\xe8", i + 1)
    return hits

def extent_end(h):
    return img.off2va(img.func_end_off(h))

# ============ S1 FUN_6f3b1c30＝DialogSetMessage 文本写后端 ============
out("")
out("== S1 FUN_6f3b1c30 own-body SEQ 30 条（串容器 +0x174/文本帧 +0x170/slot53·52 显隐对） ==")
W1 = [
    (0x6F3B1C30, "push", "ebp"), (0x6F3B1C31, "mov", "ebp, esp"),
    (0x6F3B1C33, "push", "esi"), (0x6F3B1C34, "mov", "esi, ecx"),
    (0x6F3B1C36, "push", "edi"), (0x6F3B1C37, "mov", "edi, dword ptr [ebp + 8]"),
    (0x6F3B1C3A, "push", "edi"), (0x6F3B1C3B, "lea", "ecx, [esi + 0x174]"),
    (0x6F3B1C41, "call", "0x6f051310"), (0x6F3B1C46, "test", "edi, edi"),
    (0x6F3B1C48, "je", "0x6f3b1c6b"), (0x6F3B1C4A, "cmp", "byte ptr [edi], 0"),
    (0x6F3B1C4D, "je", "0x6f3b1c6b"), (0x6F3B1C4F, "mov", "ecx, dword ptr [esi + 0x170]"),
    (0x6F3B1C55, "push", "edi"), (0x6F3B1C56, "call", "0x6f0aa130"),
    (0x6F3B1C5B, "mov", "ecx, dword ptr [esi + 0x170]"),
    (0x6F3B1C61, "mov", "eax, dword ptr [ecx]"),
    (0x6F3B1C63, "call", "dword ptr [eax + 0xd4]"), (0x6F3B1C69, "jmp", "0x6f3b1c79"),
    (0x6F3B1C6B, "mov", "ecx, dword ptr [esi + 0x170]"),
    (0x6F3B1C71, "mov", "eax, dword ptr [ecx]"),
    (0x6F3B1C73, "call", "dword ptr [eax + 0xd0]"), (0x6F3B1C79, "cmp", "dword ptr [ebp + 0xc], 0"),
    (0x6F3B1C7D, "je", "0x6f3b1c86"), (0x6F3B1C7F, "mov", "ecx, esi"),
    (0x6F3B1C81, "call", "0x6f3abe40"), (0x6F3B1C86, "pop", "edi"),
    (0x6F3B1C87, "pop", "esi"), (0x6F3B1C88, "pop", "ebp"), (0x6F3B1C89, "ret", "8"),
]
G1 = seq(0x6F3B1C30, 0x6F3B1C8C)
ok(G1 == W1, "S1 own-body SEQ %d 条逐条对合（ecx=this/arg1=串/arg2=flag·ret 8）" % len(G1))
ok(extent_end(0x6F3B1C30) == 0x6F3B1C8C, "S1 体界 [0x6f3b1c30,0x6f3b1c8c) 0x5cB")

# ============ S2 FUN_6f357250＝DialogDisplay UI 帧创建后端 ============
out("")
out("== S2 FUN_6f357250 own-body SEQ 63 条（+0x3b4 单显示槽/CENTER SetPoint/注册站 R474 join） ==")
W2 = [
    (0x6F357250, "push", "ebp"), (0x6F357251, "mov", "ebp, esp"),
    (0x6F357253, "push", "edi"), (0x6F357254, "mov", "edi, ecx"),
    (0x6F357256, "call", "0x6f30e9a0"), (0x6F35725B, "test", "eax, eax"),
    (0x6F35725D, "jne", "0x6f357358"),
    (0x6F357263, "mov", "ecx, dword ptr [edi + 0x3b4]"), (0x6F357269, "push", "esi"),
    (0x6F35726A, "mov", "esi, dword ptr [ebp + 8]"), (0x6F35726D, "test", "ecx, ecx"),
    (0x6F35726F, "je", "0x6f35727f"), (0x6F357271, "cmp", "ecx, esi"),
    (0x6F357273, "je", "0x6f35727f"), (0x6F357275, "mov", "eax, dword ptr [ecx]"),
    (0x6F357277, "push", "1"), (0x6F357279, "call", "dword ptr [eax + 0xd8]"),
    (0x6F35727F, "mov", "ecx, edi"), (0x6F357281, "call", "0x6f350a70"),
    (0x6F357286, "test", "eax, eax"), (0x6F357288, "je", "0x6f357357"),
    (0x6F35728E, "test", "esi, esi"), (0x6F357290, "je", "0x6f357295"),
    (0x6F357292, "inc", "dword ptr [esi + 4]"),
    (0x6F357295, "mov", "ecx, dword ptr [edi + 0x3b4]"), (0x6F35729B, "test", "ecx, ecx"),
    (0x6F35729D, "je", "0x6f3572a8"), (0x6F35729F, "dec", "dword ptr [ecx + 4]"),
    (0x6F3572A2, "jne", "0x6f3572a8"), (0x6F3572A4, "mov", "eax, dword ptr [ecx]"),
    (0x6F3572A6, "call", "dword ptr [eax]"),
    (0x6F3572A8, "mov", "dword ptr [edi + 0x3b4], esi"), (0x6F3572AE, "test", "esi, esi"),
    (0x6F3572B0, "je", "0x6f357357"), (0x6F3572B6, "push", "ebx"),
    (0x6F3572B7, "push", "1"), (0x6F3572B9, "lea", "ecx, [esi + 0xb4]"),
    (0x6F3572BF, "call", "0x6f0bcb50"),
    (0x6F3572C4, "mov", "eax, dword ptr [edi + 0x3bc]"), (0x6F3572CA, "test", "eax, eax"),
    (0x6F3572CC, "je", "0x6f3572d5"), (0x6F3572CE, "add", "eax, 0xb4"),
    (0x6F3572D3, "jmp", "0x6f3572d7"), (0x6F3572D5, "xor", "eax, eax"),
    (0x6F3572D7, "movss", "xmm0, dword ptr [ebp + 0x10]"),
    (0x6F3572DC, "lea", "ecx, [esi + 0xb4]"), (0x6F3572E2, "push", "1"),
    (0x6F3572E4, "sub", "esp, 8"), (0x6F3572E7, "movss", "dword ptr [esp + 4], xmm0"),
    (0x6F3572ED, "movss", "xmm0, dword ptr [ebp + 0xc]"),
    (0x6F3572F2, "movss", "dword ptr [esp], xmm0"), (0x6F3572F7, "push", "4"),
    (0x6F3572F9, "push", "eax"), (0x6F3572FA, "push", "4"), (0x6F3572FC, "call", "0x6f0bd8a0"),
    (0x6F357301, "push", "1"), (0x6F357303, "push", "dword ptr [edi + 0x244]"),
    (0x6F357309, "mov", "ecx, esi"), (0x6F35730B, "push", "0xf0101"),
    (0x6F357310, "call", "0x6f0ac0d0"), (0x6F357315, "push", "1"),
    (0x6F357317, "push", "dword ptr [edi + 0x244]"), (0x6F35731D, "mov", "ecx, esi"),
    (0x6F35731F, "push", "0xf0102"), (0x6F357324, "call", "0x6f0ac090"),
    (0x6F357329, "mov", "ebx, dword ptr [edi + 0x244]"),
    (0x6F35732F, "inc", "dword ptr [esi + 4]"),
    (0x6F357332, "mov", "ecx, dword ptr [ebx + 0xc]"), (0x6F357335, "test", "ecx, ecx"),
    (0x6F357337, "je", "0x6f357342"), (0x6F357339, "dec", "dword ptr [ecx + 4]"),
    (0x6F35733C, "jne", "0x6f357342"), (0x6F35733E, "mov", "eax, dword ptr [ecx]"),
    (0x6F357340, "call", "dword ptr [eax]"), (0x6F357342, "push", "1"),
    (0x6F357344, "push", "ebx"), (0x6F357345, "mov", "ecx, edi"),
    (0x6F357347, "mov", "dword ptr [ebx + 0xc], esi"), (0x6F35734A, "call", "0x6f356ac0"),
    (0x6F35734F, "mov", "ecx, esi"), (0x6F357351, "call", "0x6f3abe40"),
    (0x6F357356, "pop", "ebx"), (0x6F357357, "pop", "esi"), (0x6F357358, "pop", "edi"),
    (0x6F357359, "pop", "ebp"), (0x6F35735A, "ret", "0xc"),
]
G2 = seq(0x6F357250, 0x6F35735D)
ok(G2 == W2, "S2 own-body SEQ %d 条逐条对合（ret 0xc）" % len(G2))
ok(extent_end(0x6F357250) == 0x6F35735D, "S2 体界 [0x6f357250,0x6f35735d) 0x10dB（R474 批 k 既档 extent join）")
ok((0x6F357310, "call", "0x6f0ac0d0") in G2 and (0x6F357324, "call", "0x6f0ac090") in G2,
   "S2 ac0d0@0x6f357310/ac090@0x6f357324 注册站＝R474 批 k caller 普查既档 join")

# ============ S3 FUN_6f34d020＝TimerDialogDisplay 显后端 ============
out("")
out("== S3 FUN_6f34d020 关键站（容器三联/命中 no-op/建锚 float 族/vt 显/容量增长） ==")
E3 = extent_end(0x6F34D020)
ok(E3 == 0x6F34D222, "S3 体界 [0x6f34d020,0x6f34d222)（机器读数 0x%x B＝e0313 记 0x210B 粗估勘正候选·历史节原文不回改）" % (E3 - 0x6F34D020))
G3 = seq(0x6F34D020, E3)
K3 = [
    (0x6F34D02D, "mov", "edi, dword ptr [ebx + 0x39c]"),
    (0x6F34D037, "mov", "eax, dword ptr [ebx + 0x3a0]"),
    (0x6F34D040, "cmp", "dword ptr [eax], esi"),
    (0x6F34D042, "je", "0x6f34d21b"),
    (0x6F34D058, "mov", "edi, dword ptr [ebx + 0x3ac]"),
    (0x6F34D05E, "mov", "eax, dword ptr [ebx + 0x3a8]"),
    (0x6F34D0AA, "mov", "dword ptr [esp + 4], 0xbc75c28f"),
    (0x6F34D0B2, "mov", "dword ptr [esp], 0xbba3d70a"),
    (0x6F34D148, "mov", "eax, dword ptr [ebx + 0x3a0]"),
    (0x6F34D14E, "mov", "eax, dword ptr [eax + edi*4 - 4]"),
    (0x6F34D16A, "mov", "dword ptr [esp + 4], 0"),
    (0x6F34D172, "mov", "dword ptr [esp], 0xbb03126f"),
    (0x6F34D17C, "push", "5"),
    (0x6F34D183, "mov", "eax, dword ptr [esi]"),
    (0x6F34D187, "call", "dword ptr [eax + 0xd4]"),
    (0x6F34D193, "add", "ebx, 0x398"),
    (0x6F34D1A7, "cmp", "edi, 0x40"),
    (0x6F34D1C8, "mov", "dword ptr [ebx + 0xc], 0x40"),
    (0x6F34D1E5, "call", "0x6f354ba0"),
    (0x6F34D207, "inc", "dword ptr [esi + 4]"),
    (0x6F34D219, "mov", "dword ptr [edi], esi"),
    (0x6F34D21F, "ret", "4"),
]
ok(all(k in G3 for k in K3), "S3 关键站 %d 处全对合（容器三联读 0x39c/0x3a0·命中 je no-op·Multiboard/Leaderboard 框 0x3ac/0x3a8·float 常量族·末元素锚 push 5·vt+0xd4 显·{+0x398 容量 0x40 下限·FUN_6f354ba0 重分配}·TRefCnt 追加·ret 4）" % len(K3))
ok((0x6F34D0BE, "call", "0x6f0bd8a0") in G3 and (0x6F34D17E, "call", "0x6f0bd8a0") in G3,
   "S3 SetPoint 站×2（FUN_6f0bd8a0·E-0222 族）")

# ============ S4 FUN_6f3553e0＝TimerDialogDisplay 隐后端 ============
out("")
out("== S4 FUN_6f3553e0 关键站（SEH/命中→邻项重排/TRefCnt 移除/收缩/隐/刷新对） ==")
E4 = extent_end(0x6F3553E0)
ok(E4 == 0x6F355617, "S4 体界 [0x6f3553e0,0x6f355617)（机器读数 0x237B＝e0313 记 0x260B 粗估勘正候选·历史节原文不回改）")
G4 = seq(0x6F3553E0, E4)
K4 = [
    (0x6F355416, "mov", "edx, dword ptr [edi + 0x39c]"),
    (0x6F355430, "mov", "eax, dword ptr [edi + 0x3a0]"),
    (0x6F355436, "mov", "ecx, dword ptr [eax + ebx*4]"),
    (0x6F35543C, "cmp", "ecx, dword ptr [ebp + 8]"),
    (0x6F355457, "mov", "esi, dword ptr [eax + ebx*4 - 4]"),
    (0x6F355466, "call", "0x6f0bcb50"),
    (0x6F355489, "mov", "dword ptr [esp], 0xbb03126f"),
    (0x6F355495, "call", "0x6f0bd8a0"),
    (0x6F3554A9, "mov", "eax, dword ptr [edi + 0x3bc]"),
    (0x6F3554C3, "mov", "dword ptr [esp + 4], 0xbc75c28f"),
    (0x6F3554D7, "call", "0x6f0bd8a0"),
    (0x6F3554F9, "mov", "eax, dword ptr [edi + esi*4 + 4]"),
    (0x6F355501, "inc", "dword ptr [eax + 4]"),
    (0x6F35550B, "dec", "dword ptr [ecx + 4]"),
    (0x6F355512, "call", "dword ptr [eax]"),
    (0x6F355518, "mov", "dword ptr [edi + esi*4], eax"),
    (0x6F35552A, "lea", "ecx, [edi + 0x398]"),
    (0x6F35553C, "call", "0x6f3560d0"),
    (0x6F355541, "mov", "ecx, dword ptr [ebp - 0x24]"),
    (0x6F355546, "call", "dword ptr [eax + 0xd0]"),
    (0x6F35555B, "mov", "eax, dword ptr [edi + 0x3ac]"),
    (0x6F355568, "call", "0x6f356bf0"),
    (0x6F35556F, "mov", "eax, dword ptr [edi + 0x3a8]"),
    (0x6F35557C, "call", "0x6f356900"),
    (0x6F355590, "mov", "esi, dword ptr [esi]"),
    (0x6F3555FE, "call", "0x6f0bd630"),
    (0x6F355614, "ret", "4"),
]
ok(all(k in G4 for k in K4), "S4 关键站 %d 处全对合（容器线性查·命中→邻项重排锚 {FUN_6f0bcb50 重锚+SetPoint 0xbb03126f/默认帧 0x3bc+0xbc75c28f 双支}·TRefCnt 数组移除 {inc 下项/dec-dealloc 当前/memmove 形}·FUN_6f3560d0 收缩·vt+0xd0 隐·SetMultiboard 0x6f356bf0/SetLeaderboard 0x6f356900 刷新对 e0311 join·FUN_6f0bd630 布局原语·ret 4）" % len(K4))
ok((0x6F3553E5, "push", "0x6f8da319") in G4, "S4 SEH 帧站（push 0x6f8da319·cookie 0x6fb6a774 族形）")

# ============ S5 上游单 caller 双向闭链＋既档身份 join ============
out("")
out("== S5 上游单 caller 双向闭链＋既档身份 join ==")
up = {0x6F357250: 0x6F22BE79, 0x6F3B1C30: 0x6F22B923,
      0x6F34D020: 0x6F22BEDC, 0x6F3553E0: 0x6F22BEE8}
for tgt, st in up.items():
    got = e8(tgt)
    ok(got == [st], "S5 0x%08x E8 caller 恰 1＝0x%08x（单 caller）" % (tgt, st))
Cores = {0x6F22BE40: (0x6F22BE79, 0x6F22BE95), 0x6F22B910: (0x6F22B923, 0x6F22B92C),
         0x6F22BEA0: (0x6F22BEDC, 0x6F22BEE8)}
for h, (s1, s2) in Cores.items():
    e = extent_end(h)
    ok(img.va2off(h) <= img.va2off(s1) < img.func_end_off(h), "S5 站 0x%08x∈核 0x%08x extent（区间包含）" % (s1, h))
ok(extent_end(0x6F22BE40) == 0x6F22BE95 and extent_end(0x6F22B910) == 0x6F22B92C
   and extent_end(0x6F22BEA0) == 0x6F22BEF4,
   "S5 三核 extent＝FUN_6f22be40 0x55B（DialogDisplay 显示核）/FUN_6f22b910 0x1cB（DialogSetMessage 核）/FUN_6f22bea0 0x54B（TimerDialogDisplay 核·显 0x6f22bedc/隐 0x6f22bee8 双支）＝e0278 面①⑤ 既档 join")
# FUN_6f2147e0 惰取门＋FUN_6f3abe40 重排体新钉
G5 = seq(0x6F2147E0, extent_end(0x6F2147E0))
ok(extent_end(0x6F2147E0) == 0x6F214809 and
   (0x6F2147E3, "cmp", "dword ptr [esi + 0x3c], 0") in G5 and
   (0x6F2147FE, "call", "dword ptr [eax + 0xd0]") in G5 and
   (0x6F214804, "mov", "eax, dword ptr [esi + 0x3c]") in G5,
   "S5 FUN_6f2147e0＝对话框 UI 上下文惰取门（[+0x3c] 零→FUN_6f390310+FUN_6f3b3590 惰建+vt+0xd0 隐·体界 0x29B·e0278「≠0 门」体级新钉）")
ok(extent_end(0x6F3ABE40) == 0x6F3AC037 and
   (0x6F3ABE4B, "call", "0x6f38f6c0") in seq(0x6F3ABE40, 0x6F3AC037) and
   (0x6F3ABE7C, "call", "0x6f0516f0") in seq(0x6F3ABE40, 0x6F3AC037),
   "S5 FUN_6f3abe40＝对话框 UI 尺寸重排体（[esi+0x16c] 门+串 [esi+0x174] FUN_6f0516f0 c_str+vt+0x1c 高度读+float 常量三锚·体界 0x1f7B·ARCHIVE-ZERO 本刀新钉）")
# callee extent 新钉记录
ok(extent_end(0x6F354BA0) == 0x6F354C6B and extent_end(0x6F3560D0) == 0x6F356163,
   "S5 新 callee extent＝FUN_6f354ba0 0xcbB（TimerDialog 容器重分配）/FUN_6f3560d0 0x93B（容器收缩）＝ARCHIVE-ZERO 本刀新钉")

out("")
out("== 收束 ==")
out("S1–S5 断言 %d 项全 PASS。显示链四件 own-body 闭：" % npass)
out("FUN_6f3b1c30（DialogSetMessage 文本写·slot53/52 对）←FUN_6f22b910←DialogSetMessage 0x6f1dfbe0；")
out("FUN_6f357250（DialogDisplay 帧创建·+0x3b4 单显示槽·CENTER 父帧 +0x3bc·载荷 0xf0101/0xf0102 注册）")
out("←FUN_6f22be40←DialogDisplay 0x6f1dfb70；FUN_6f34d020/FUN_6f3553e0（TimerDialog 显/隐·容器三联")
out("{+0x398,+0x39c,+0x3a0}·TRefCnt·邻项重排·SetMultiboard/SetLeaderboard 刷新）←FUN_6f22bea0←")
out("TimerDialogDisplay 0x6f1f8de0。")

summary = "\n".join(lines) + "\n"
Path(SUMMARY).write_text(summary, encoding="utf-8", newline="\n")
print("summary sha256 =", hashlib.sha256(summary.encode("utf-8")).hexdigest())
print("PASS", npass)
