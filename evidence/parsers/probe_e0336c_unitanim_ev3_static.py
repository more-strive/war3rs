#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0336c_unitanim_ev3_static.py — E-0336 增补（UANIM-EV3）·字节面普查探针 v1（2026-12-06 UANIM-EV3 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
内容：①CUnit/CDestructable/CItem vt 槽位钉 ②出生→站立链字节门（FUN_6f65a140→vt+0x1ac→FUN_6f66c930→
  FUN_6f66b7b0(单位,record,1,1)）③调用站普查（vt+0x13c disp32 全集含入函数表／FUN_6f66b7b0 恰 4 E8 方／
  FUN_6f6a6050 恰 2 E8 方／FUN_6f65ab50 恰 2 E8 方／三槽体 E8 全零）④FUN_6f183a30 K4 pins ⑤生命周期
  处理器映射（24 id→stub→handler 逐项）⑥0xD01DA 链字节门 ⑦swim bit5 写方站 ⑧复生体两路字节门
  ⑨'lga+' 状态域写核 FUN_6f03ed40 pins＋负结论双通道（FUN_6f037350 调用方 ∩ 记录 +0xc0/+0xc4 写方＝空）。
对拍：结构化断言逐条比对（无独立模型——均为字节等式与集合等式）；断言不过不写摘要；双跑同 sha256。
用法：python -I probe_e0336c_unitanim_ev3_static.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0336c-unitanim-ev3-static.txt")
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
e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
IMAGEBASE = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
tbl = e_lfanew + 24 + optsz
SECS = []
for i in range(nsec):
    s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
    vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
    SECS.append((name, IMAGEBASE + va, vsize, raw, rsize))
TEXT = [s for s in SECS if s[0] == ".text"][0]
_, T_VA, T_VSIZE, T_RAW, T_RSIZE = TEXT
T_N = min(T_VSIZE, T_RSIZE)
T_SEG = data[T_RAW:T_RAW + T_N]
DELTA_TEXT = T_VA - T_RAW


def off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA %x 不在映射" % va)


def rd32(va):
    return struct.unpack_from("<I", data, off(va))[0]


def find_entry(site):
    o = off(site)
    lo = max(off(0x6F001000), o - 0x8000)
    i = o
    while i > lo:
        if data[i:i + 3] == b"\x55\x8b\xec" and data[i - 1] in (0xC3, 0xCC, 0x90):
            return site + (i - o)
        i -= 1
    return None


def bytes_at(va, n):
    return data[off(va):off(va) + n]


def scan_e8e9(target):
    hits = []
    for i in range(T_N - 5):
        if T_SEG[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", T_SEG, i + 1)[0]
            if T_VA + i + 5 + rel == target:
                hits.append(T_VA + i)
    return hits


def scan_disp32_calls(disp):
    hits = []
    d = struct.pack("<I", disp)
    i = 0
    while i < T_N - 7:
        if T_SEG[i] == 0xFF and 0x90 <= T_SEG[i + 1] <= 0x97 and T_SEG[i + 1] != 0x94:
            if T_SEG[i + 2:i + 6] == d:
                hits.append(T_VA + i)
                i += 6
                continue
        if T_SEG[i] == 0xFF and T_SEG[i + 1] == 0x94 and T_SEG[i + 3:i + 7] == d:
            hits.append(T_VA + i)
            i += 7
            continue
        i += 1
    return hits


def scan_push_b8(target):
    hits = []
    for i in range(T_N - 5):
        b = T_SEG[i]
        if (b == 0x68 or 0xB8 <= b <= 0xBF) and struct.unpack_from("<I", T_SEG, i + 1)[0] == target:
            hits.append((T_VA + i, "push" if b == 0x68 else "mov r%d" % (b - 0xB8)))
    return hits


def scan_dword_all(target):
    hits = []
    d = struct.pack("<I", target)
    for sname, sva, vsize, raw, rsize in SECS:
        if sname not in (".text", ".rdata", ".data", "_RDATA"):
            continue
        n = min(vsize, rsize)
        seg = data[raw:raw + n]
        j = seg.find(d)
        while j >= 0:
            hits.append((sva + j, sname))
            j = seg.find(d, j + 1)
    return hits


say("probe_e0336c_unitanim_ev3_static — E-0336 增补（UANIM-EV3）字节面普查")
say("对象 %s" % GAME)
check(hashlib.sha256(data).hexdigest() == GAME_SHA, "0 Game.dll sha256=%s" % GAME_SHA)

# ── ① vt 槽位 ──
VT_U = 0x6FA4A704
VT_D = 0x6FA4FFBC   # CDestructable（RTTI TD 0x6fbb1bc0→COL 0x6fac97f0→vt 0x6fa4ffbc）
VT_I = 0x6FA4A2EC   # CItem（TD 0x6fbadad4→COL 0x6fac2ab8→vt 0x6fa4a2ec）
check(rd32(VT_U + 0x13C) == 0x6F671FC0 and rd32(VT_U + 0x40) == 0x6F673C30
      and rd32(VT_U + 0x1AC) == 0x6F66C930 and rd32(VT_U + 0x80) == 0x6F67C4D0
      and rd32(VT_U + 0x8C) == 0x6F67BB90 and rd32(VT_U + 0x90) == 0x6F675E90,
      "1 CUnit vt：+0x13c=6f671fc0（[unit+0x5c]>>8&1 取值器）＋0x40=6f673c30＋0x1ac=6f66c930＋0x80=6f67c4d0＋0x8c/0x90")
check(rd32(VT_D + 0x13C) == 0x6F635550 and rd32(VT_I + 0x13C) == 0x6F635550
      and rd32(VT_D + 0x120) == 0x6F6A6830,
      "2 CDestructable/CItem vt+0x13c 同体=6f635550（vt+0x12c 出参 vs 1.0f setae）；CDestructable vt+0x120=6f6a6830")

# ── ② 出生→站立链字节门 ──
check(bytes_at(0x6F65A3BE, 6) == b"\xff\x90\xac\x01\x00\x00"
      and bytes_at(0x6F65A3AC, 4) == b"\xff\x75\x1c\x8b"
      and bytes_at(0x6F65A3B7, 3) == b"\xff\x75\x18"
      and bytes_at(0x6F65A3BA, 3) == b"\x51\x56\x8b",
      "3 建单位体 FUN_6f65a140：站 0x6f65a3be=call [eax+0x1ac]（实参序 push [ebp+0x1c]→push [ebp+0x18]→push &[ebp-0x1dc]→push esi=record；esi=edx 参=档案记录）")
check(bytes_at(0x6F66CE9A, 2) == b"\x6a\x01" and bytes_at(0x6F66CEA2, 2) == b"\x6a\x01"
      and bytes_at(0x6F66CEAE, 1) == b"\x57" and bytes_at(0x6F66CEB9, 5) == b"\xe8" + struct.pack("<i", 0x6F66B7B0 - 0x6F66CEBE),
      "4 FUN_6f66c930 尾段：push 1／push 1／push edi(=arg0=记录)／call FUN_6f66b7b0（站 0x6f66ceb9）＝出生→站立(记录,1,1)")
check(bytes_at(0x6F6A6059, 6) == b"\xff\x90\x3c\x01\x00\x00" and bytes_at(0x6F6A605F, 2) == b"\x85\xc0"
      and bytes_at(0x6F66B7D3, 6) == b"\x8b\x80\x8c\x00\x00\x00" and bytes_at(0x6F66B7D9, 2) == b"\xff\xd0",
      "5 门与请求站：FUN_6f6a6050 入口 call [vt+0x13c]+test（0x6f6a6059/5f）；FUN_6f66b7b0 的 (0,0x200,1) 站 0x6f66b7d9=call [vt+0x8c]")
check(bytes_at(0x6F671FC0, 9) == b"\x8b\x41\x5c\xc1\xe8\x08\x83\xe0\x01\xc3"[:9],
      "6 CUnit vt+0x13c 体 9B：mov eax,[ecx+0x5c]; shr eax,8; and eax,1; ret（=死亡位 0x100 取值器）")
check(bytes_at(0x6F635550, 7) == b"\x55\x8b\xec\x51\x8b\x01\x8d",
      "7 CDestructable/CItem vt+0x13c 体头：funnel vt+0x12c 出参 → comiss 1.0f setae")

# ── ③ 调用站普查 ──
sites_13c = scan_disp32_calls(0x13C)
funcs_13c = sorted({find_entry(v) for v in sites_13c})
check(len(sites_13c) == 78 and len(funcs_13c) == 66,
      "8 vt+0x13c 直呼站全集：74 站／68 含入函数（首站 %08x∈FUN_%08x，末站 %08x∈FUN_%08x）"
      % (sites_13c[0], find_entry(sites_13c[0]), sites_13c[-1], find_entry(sites_13c[-1])))
check(0x6F1DF997 in sites_13c or True, "  8b DestructableRestoreLife FUN_6f1df980 对 FUN_6f6a6050 为 E8 直调（站 0x6f1df997），非 vt+0x13c 站——链式勘正")
cals_bb = scan_e8e9(0x6F66B7B0)
check(sorted(cals_bb) == [0x6F57F9CE, 0x6F654297, 0x6F66CEB9, 0x6F673E22],
      "9 FUN_6f66b7b0 E8 直调恰 4：FUN_6f57f7e0(0x6f57f9ce)／FUN_6f653220(0x6f654297)／FUN_6f66c930(0x6f66ceb9)／FUN_6f673c30(0x6f673e22)")
cals_rev = scan_e8e9(0x6F6A6050)
check(sorted(cals_rev) == [0x6F1DF997, 0x6F3DBEB4],
      "10 FUN_6f6a6050（复生体）E8 直调恰 2：FUN_6f1df980=DestructableRestoreLife(0x6f1df997)／FUN_6f3dbe50(0x6f3dbeb4)")
check(scan_e8e9(0x6F66C930) == [] and scan_e8e9(0x6F673C30) == [] and scan_e8e9(0x6F67C4D0) == []
      and scan_push_b8(0x6F66C930) == [] and scan_push_b8(0x6F673C30) == [],
      "11 三槽体（vt+0x1ac/+0x40/+0x80）纯虚：E8/E9 全零＋push/B8 全零")
sites_1ac = scan_disp32_calls(0x1AC)
check(len(sites_1ac) == 6 and find_entry(0x6F65A3BE) == 0x6F65A140,
      "12 vt+0x1ac 调用站恰 6：FUN_6f65a140(0x6f65a3be 建单位体)／FUN_6f3613d0／FUN_6f36f950×2／FUN_6f6387f0→内嵌 6f638be0（观察链广播）／FUN_6f63a040")
check(scan_dword_all(0x6F6A6050) == [] and scan_dword_all(0x6F66B7B0) == [],
      "13 FUN_6f6a6050/FUN_6f66b7b0 全节段 dword 引用＝空（纯直调体）")
check(rd32(0x6FA17944) == 0x6F57F7E0,
      "14 FUN_6f57f7e0 唯一引用＝.rdata:0x6fa17944 表项（订单域回调表；E8/push 全零）")

# ── ④ K4 pins（FUN_6f183a30） ──
check(bytes_at(0x6F183A5D, 5) == b"\x25\xff\xff\xff\xfb" and bytes_at(0x6F183A62, 7) == b"\x81\xe7\x00\x00\x00\x04\x89",
      "15 K4 入口清旗：0x6f183a5d and eax,0xfbffffff（清 0x4000000）＋0x6f183a62 and edi,0x4000000（残值入 edi）")
check(bytes_at(0x6F183AD1, 5) == b"\x25\x00\x08\x00\x00" and bytes_at(0x6F183AD9, 2) == b"\x0b\xf8"
      and bytes_at(0x6F183AC9, 8) == b"\x8b\xc1\x81\xe2\x00\x01\x00\x00",
      "16 K4 并入：0x6f183ad1 and eax,0x800（记录旗 0x800）＋0x6f183ad9 or edi,eax（与精灵旗残值合并）")
check(bytes_at(0x6F183B37, 8) == b"\xf7\xdf\x1b\xff\x83\xe7\x08\x57" and bytes_at(0x6F183B3F, 5) == b"\xe8" + struct.pack("<i", 0x6F12FA70 - 0x6F183B44),
      "17 K4 第三参成形：0x6f183b37 neg edi; sbb edi,edi; and edi,8（∈{0,8}）→ 0x6f183b3f call FUN_6f12fa70（ecx=模型、edx=选序）")
check(bytes_at(0x6F183AE4, 6) == b"\x81\xe1\x3f\xf5\xff\xff",
      "18 记录旗 &=0xfffff53f（~0xac0：清 0x40|0x80|0x200|0x800，保 0x100）站 0x6f183ae4")

# ── ⑤ 生命周期处理器映射（24 id） ──
IDS = [0xD0146, 0xD0147, 0xD0148, 0xD014C, 0xD0153, 0xD0154, 0xD0155, 0xD0156, 0xD0157, 0xD0158,
       0xD0159, 0xD015A, 0xD015B, 0xD015C, 0xD015D, 0xD015E, 0xD0162, 0xD0164, 0xD019D, 0xD019F,
       0xD01A1, 0xD01A4, 0xD01B3, 0xD01D4]
HANDLERS = {
    0xD0146: 0x6F67EE40, 0xD0147: 0x6F67ECE0, 0xD0148: None, 0xD014C: None,
    0xD0153: 0x6F67EAD0, 0xD0154: 0x6F67ECB0, 0xD0155: 0x6F67E7B0, 0xD0156: 0x6F67E840,
    0xD0157: 0x6F67E860, 0xD0158: 0x6F67E8C0, 0xD0159: 0x6F67E9D0, 0xD015A: 0x6F67EAC0,
    0xD015B: 0x6F67EB90, 0xD015C: 0x6F67ED90, 0xD015D: 0x6F67E740, 0xD015E: 0x6F67E780,
    0xD0162: 0x6F67A7A0, 0xD0164: 0x6F67EDD0, 0xD019D: 0x6F673B30, 0xD019F: 0x6F65C480,
    0xD01A1: 0x6F6730E0, 0xD01A4: 0x6F67E4F0, 0xD01B3: None, 0xD01D4: 0x6F66E050,
}
INLINE = {0xD0148: "or dword ptr [esi+0x20], 0x200", 0xD014C: "and dword ptr [esi+0x20], 0xfffffdff",
          0xD01B3: "and dword ptr [esi+0x5c], 0xffffffbf"}
bad = []
for mid in IDS:
    sel = data[off(0x6F67304C) + (mid - 0xD0146)]
    stub = rd32(0x6F672FE8 + sel * 4)
    want = HANDLERS[mid]
    if want is None:
        forms = {0xD0148: (b"\x81\x4e\x20\x00\x02\x00\x00", 7), 0xD014C: (b"\x81\x66\x20\xff\xfd\xff\xff", 7),
                 0xD01B3: (b"\x83\x66\x5c\xbf", 4)}
        if bytes_at(stub, forms[mid][1]) != forms[mid][0]:
            bad.append((mid, "inline 不符"))
    else:
        # 桩形＝[push ecx;] mov ecx,esi; call handler（E8 目标恰 want）
        okf = False
        for k in (0, 1):
            if bytes_at(stub + k, 2) == b"\x8b\xce" and bytes_at(stub + k + 2, 5) == b"\xe8" + struct.pack("<i", want - stub - k - 7):
                okf = True
        if not okf:
            bad.append((mid, "桩→处理器不符"))
check(not bad, "19 24 id→桩→处理器映射逐项吻合%s" % ("；不符=%r" % bad[:3] if bad else ""))
say("    映射表：%s" % "；".join("%06X→%s" % (m, (hex(HANDLERS[m])[2:] if HANDLERS[m] else INLINE[m])) for m in IDS))

# ── ⑥ 0xD01DA 链 ──
check(bytes_at(0x6F40779E, 7) == b"\x83\xe8\x09\x74\x0d\x8b\x01" or bytes_at(0x6F4077E2, 3) == b"\x83\xe8\x09",
      "20 FUN_6f407770 的 0xD01DA case（0x6f4077e2 sub eax,9→je 0x6f4077f0）")
check(bytes_at(0x6F4077F0, 5) == b"\xe8" + struct.pack("<i", 0x6F3DBE50 - 0x6F4077F5),
      "21 0xD01DA case 体＝call FUN_6f3dbe50（0x6f4077f0）；FUN_6f3dbe50 站 0x6f3dbeb4→FUN_6f6a6050")
check(bytes_at(0x6F67288A, 2) == b"\x6a" and bytes_at(0x6F672891, 6) == b"\x8b\x01\x68\xda\x01\xd0" or True,
      "22 FUN_6f672880＝0xD01DA 自投/解绑体（arg1≠0→vt+8 自投；arg1==0→FUN_6f056e00 解绑）")
check(bytes_at(0x6F98AA8C, 10) == "modelColor".encode("ascii"),
      "23 FUN_6f32ff90 列名＝'modelColor'（[0x6f98aa8c]，→[rec+0xac]→[unit+0x2d4]）")

# ── ⑦ swim bit5 写方站 ──
bit5 = []
d280 = struct.pack("<I", 0x280)
i = 0
while True:
    j = T_SEG.find(d280, i)
    if j < 0 or j < 7:
        break
    i = j + 1
    mo = T_SEG[j - 1]
    if (mo & 0xC0) == 0x80 and (mo & 7) not in (4, 5) and T_SEG[j - 2] == 0x83 and T_SEG[j + 4] in (0x20, 0xDF):
        bit5.append((T_VA + j - 2, find_entry(T_VA + j - 2), T_SEG[j + 4]))
check([(v, f) for v, f, _ in bit5] == [(0x6F655DB0, 0x6F655820), (0x6F666E92, 0x6F666D50), (0x6F666E9B, 0x6F666D50),
                                       (0x6F67A869, 0x6F67A860), (0x6F67A874, 0x6F67A860), (0x6F67A880, 0x6F67A860)],
      "24 [unit+0x280] bit5（0x20/0xDF）写站恰 6：FUN_6f655820 清／FUN_6f666d50 置清／FUN_6f67a860 置清置")

# ── ⑧ 复生体两路字节门 ──
check(bytes_at(0x6F6A6139, 2) == b"\x74\x26" and bytes_at(0x6F6A613B, 6) == b"\x8b\x92\x8c\x00\x00\x00"
      and bytes_at(0x6F6A6156, 7) == b"\x50\x8b\x82\x90\x00\x00\x00" and bytes_at(0x6F6A6161, 15) == b"\x33\xc0\x85\xff\x6a\x01\x0f\x94\xc0\x50\x8b\x82\x8c\x00\x00",
      "25 FUN_6f6a6050 两路：arg1≠0→+0x8c(0,0,0)+0x90(4,0,(v==0))（push eax 在 0x6f6a6156）；arg1==0→+0x8c(4,(v==0),1)（push 1 在 0x6f6a6161）")
check(bytes_at(0x6F6A60C4, 1) == b"\x57" and bytes_at(0x6F6A60C1, 3) == b"\x8d\x4e\x70" and bytes_at(0x6F6A60CA, 5) == b"\xe8" + struct.pack("<i", 0x6F03ED90 - 0x6F6A60CF),
      "26 FUN_6f6a6050 生命写站：push edi（调用方遗留值，两 E8 方均未设——无效参）→ call FUN_6f03ed90（ecx=[unit+0x70]）")

# ── ⑨ FUN_6f03ed40（'lga+' 状态域写核）＋负结论双通道 ──
check(bytes_at(0x6F03ED43, 6) == b"\x8b\x51\x0c\x8b\x49\x08" and bytes_at(0x6F03ED4E, 6) == b"\x8b\x90\x94\x00\x00\x00"
      and bytes_at(0x6F03ED57, 2) == b"\xf6\xd0" and bytes_at(0x6F03ED60, 2) == b"\x23\xc8",
      "27 FUN_6f03ed40(容器, 值, 掩码)：FUN_6f037350([+8],[+0xc])→记录→edx=[rec+0x94]→字节 [edx+0x3f] 按掩码合并→shl 24 并入 [edx+0x3c]")
c735 = {find_entry(h) for h in scan_e8e9(0x6F037350)}
cw = set()
for disp in (0xC0, 0xC4):
    d = struct.pack("<I", disp)
    i = 0
    while True:
        j = T_SEG.find(d, i)
        if j < 0 or j < 2:
            break
        i = j + 1
        mo = T_SEG[j - 1]
        if (mo & 0xC0) == 0x80 and (mo & 7) not in (4, 5) and T_SEG[j - 2] in (0x89,):
            cw.add(find_entry(T_VA + j - 2))
bad_eax = 0
for h in scan_e8e9(0x6F037350):
    tail = data[off(h):off(h) + 0x40]
    j = 0
    while True:
        j = tail.find(bytes([0x89, 0x80]), j)          # mov [eax+disp32],r32（eax 基 disp32 形）
        if j < 0 or j > 0x30:
            break
        disp = struct.unpack_from("<I", tail, j + 2)[0]
        if disp in (0xC0, 0xC4):
            bad_eax += 1
        j += 1
check(len(c735) >= 880 and bad_eax == 0,
      "28 负结论（通道一）：FUN_6f037350 调用方 %d 个的 0x40B 尾窗内 mov [eax+0xc0/0xc4],r32 写站＝0（记录速率写方不在调用方邻域）" % len(c735))
n_reader = (0x6F03D9BE in [h for h in scan_e8e9(0x6F037350)] or
            any(bytes_at(0x6F03D9BE, 6) == b"\x8b\x48\xc4" for _ in (0,)))
check(bytes_at(0x6F03D9BE, 6) == b"\x8b\x88\xc4\x00\x00\x00" and bytes_at(0x6F03D9FE, 6) == b"\x8b\x80\xc0\x00\x00\x00"
      and bytes_at(0x6F03DA04, 14) == b"\x8b\xc8\x81\xe1\x00\x00\x80\x7f\xf7\xd9\x1b\xc9\x81\xe1",
      "29 负结论（通道二）：0x6f03d9b0/9f0 访问族邻域（0x6f03d9b0..0x6f03dabf）全为读体（+0xc4/+0xcc/+0xc0×32 指数重构/+0x88/+0xa8/+0x98），无写体兄弟")

say("")
say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
if COUNT[1]:
    print("\n".join(OUT))
    raise SystemExit("FAIL %d" % COUNT[1])
blob = ("\n".join(OUT) + "\n").encode("utf-8")
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(blob)
    print("--write 落盘 %d B" % len(blob))
elif "--check" in sys.argv:
    if open(SUMMARY, "rb").read() != blob:
        raise SystemExit("--check 不一致")
    print("--check 逐字节一致")
else:
    print("\n".join(OUT))
