#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_menu_keyname_ev.py v1 — E-0167 增补（2026-12-18 R472 复钉对账·MENU-KEYNAME-EV）
# 面: R471 沿留①「0x201/0x203/0x309 键码语义名」＋沿留②「倒计时初值写入方」双面复钉对账
#     （两闭合面查库命中＝E-0272 事实④ 销案/E-0315 §Q5 闭；本刀零桥 capstone＋PE 直读真字节
#      机械推导复钉＋补全 R471 兜底面「disp32 全节普查＋caller 谱·extent 区间包含核验」）
#   S0 Game.dll sha256 基线
#   S1 键码门 FUN_6f152dc0 真字节机械推导（体界＋头三段路径门＋字节表 0x6f15312c×跳表 0x6f153064
#      50 行全推导＝0x201=VK 0x0d 回车/0x203=VK 0x09 TAB/0x309=VK 0x79 F9/0x200=VK 0x1b ESC
#      ＋E-0174 D7 既档行行对合＋caller 唯一 0x6f153710 join）
#   S2 倒计时初值写站 FUN_6f29f580 own-body SEQ（0x6f29f58c 写 0xf）＋caller 谱（E8 恰 1
#      ＝0x6f2902a0∈COC slot55 装配尾段·E9 恰 1＝0x6f297d73∈slot25·imm32/数据引用零）
#   S3 双入口容器体（slot25 0x6f297d50 / COC slot55 0x6f290210）extent＋SEQ 锚＋COC vtable 槽 dword
#   S4 倒计时递减体 FUN_6f299130 own-body SEQ（dec/文本刷新/归零复位/拆钟/归零回调）＋caller 恰 1
#   S5 menu 带 [0x6f288000,0x6f2a0000) 写态 disp32=0x194 普查＝恰 7 站＋域归属分类＋extent 包含核验
#   S6 全 .text 写态 disp32=0x194 普查计数＋menu-glue 带站清点＋盲区声明（lea/add 取容器址形态）
# 输出: evidence/summaries/menu-keyname-ev.txt（断言全 PASS＋sha256 双跑同哈希）
import hashlib
import importlib.util
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")  # LF 输出：重定向产物哈希跨机一致
import capstone
from capstone.x86 import X86_OP_MEM

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = str(Path(__file__).resolve().parent.parent / "summaries" / "menu-keyname-ev.txt")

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

# 复用同目录 probe_e0250e_cells 的 PE/定界/函数范围/锚点代码（先例 probe_e0250e_bodies.py）
_spec = importlib.util.spec_from_file_location(
    "cells", Path(__file__).resolve().parent / "probe_e0250e_cells.py")
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
img = C.Img(DLL)

data = open(DLL, "rb").read()
sha = hashlib.sha256(data).hexdigest()
assert sha == EXPECT_SHA, "sha mismatch " + sha
out("probe_menu_keyname_ev v1 — E-0167 增补（2026-12-18 R472 复钉对账·MENU-KEYNAME-EV）")
out("target Game.dll sha256 = " + sha)
ok(True, "S0 Game.dll sha256 基线")


def seq(va, maxins=4000):
    """自 va 线性反汇编到 INT3 填充/解码中断/maxins（规则同 cells.iter_func）。"""
    got = []
    for g in img.iter_func(va, maxins, detail=False):
        got.append(g)
    return got


def extent(va):
    """[起, 末) 文件字节定界（cells.func_range 边界规则；末=不含）。"""
    end_off = img.func_end_off(va)
    return img.off2va(va2o := img.va2off(va)), img.off2va(end_off)


def ins_at(va):
    return img.decode(va, 16)


# ============ S1 键码门 FUN_6f152dc0 真字节机械推导 ============
out("")
out("== S1 键码门 FUN_6f152dc0 真字节机械推导（体界＋三段路径门＋字节表×跳表全推导） ==")
gs, ge = extent(0x6f152dc0)
ok((gs, ge) == (0x6F152DC0, 0x6F153062), "S1 体界 [0x6f152dc0,0x6f153062) 0x%x B（ret 后接 8bff 垫+跳表数据）" % (ge - gs))
b = img.data[img.va2off(0x6F152DC0):img.va2off(0x6F152DC0) + 10]
ok(b == bytes.fromhex("83f9307c0583f9397e08"), "S1 头段字节 83f930/jl/83f939/jle＝数字带 [0x30,0x39] 门")
b = img.data[img.va2off(0x6F152DCA):img.va2off(0x6F152DCA) + 6]
ok(b == bytes.fromhex("8d41bf83f819"), "S1 字母门 lea eax,[ecx-0x41]+cmp 0x19（[0x41,0x5a] 恒等）")
ok(ins_at(0x6F152DD2).bytes.hex() == "890a", "S1 恒等写站 0x6f152dd2 mov dword [edx],ecx")
b = img.data[img.va2off(0x6F152DDA):img.va2off(0x6F152DDA) + 6]
ok(b == bytes.fromhex("8d419083f80b"), "S1 F 带门 lea eax,[ecx-0x70]+cmp 0xb（[0x70,0x7b]）")
b = img.data[img.va2off(0x6F152DE2):img.va2off(0x6F152DE2) + 8]
ok(b == bytes.fromhex("8d81900200008902"), "S1 F 带映射 lea eax,[ecx+0x290]→mov [edx],eax")
b = img.data[img.va2off(0x6F152DF0):img.va2off(0x6F152DF0) + 15]
ok(b == bytes.fromhex("83c1f881f9d60000000f875a020000"), "S1 表域门 add ecx,-8+cmp 0xd6+ja default（VK-8∈[0,0xd6]）")
ok(ins_at(0x6F152DFF).bytes.hex() == "0fb6812c31156f", "S1 索引读站 0x6f152dff movzx eax,byte [ecx+0x6f15312c]")
ok(ins_at(0x6F152E06).bytes.hex() == "ff24856430156f", "S1 派发站 0x6f152e06 jmp dword [eax*4+0x6f153064]")
IDX_T, JMP_T = 0x6F15312C, 0x6F153064

def gate_derive(vk):
    """真字节机械推导：VK→(引擎键码, 路径说明)。三段路径门按机器序。"""
    if 0x30 <= vk <= 0x39 or 0x41 <= vk <= 0x5A:
        return vk, "identity"
    if 0x70 <= vk <= 0x7B:
        return vk + 0x290, "F-band"
    k = vk - 8
    if not (0 <= k <= 0xD6):
        return 0, "default"
    ci = img.data[img.va2off(IDX_T + k)]
    h = struct.unpack_from("<I", img.data, img.va2off(JMP_T + ci * 4))[0]
    hb = img.data[img.va2off(h):img.va2off(h) + 6]
    assert hb[0] == 0xC7 and hb[1] == 0x02, "handler 0x%x 非 mov [edx],imm 形" % h
    return struct.unpack_from("<I", hb, 2)[0], "tbl ci=%d h=0x%x" % (ci, h)

# E-0174 D7 既档行全集（e0174-g1res.txt「键码门 FUN_6f152dc0」段逐行）+F 带+恒等+默认
EXPECT = {0x08: 0x202, 0x09: 0x203, 0x0D: 0x201, 0x10: 0x0, 0x11: 0x1, 0x12: 0x2,
          0x13: 0x211, 0x14: 0x20E, 0x1B: 0x200, 0x20: 0x20, 0x21: 0x20C, 0x22: 0x20D,
          0x23: 0x20B, 0x24: 0x20A, 0x25: 0x204, 0x26: 0x205, 0x27: 0x206, 0x28: 0x207,
          0x70: 0x300, 0x79: 0x309, 0x7B: 0x30B, 0x30: 0x30, 0x41: 0x41, 0x5A: 0x5A,
          0xDF: 0x0}
bad = {hex(k): (hex(gate_derive(k)[0]), hex(v)) for k, v in EXPECT.items() if gate_derive(k)[0] != v}
ok(not bad, "S1 机械推导×E-0174 D7 既档行行对合 %d 行全等（偏差=%s）" % (len(EXPECT), bad))
rows = {}
for k in range(0xD7):
    ci = img.data[img.va2off(IDX_T + k)]
    h = struct.unpack_from("<I", img.data, img.va2off(JMP_T + ci * 4))[0]
    rows.setdefault(ci, h)
ok(len(rows) == 50, "S1 跳表 50 行全推导（49 实行＋default ci=49）＝E-0174「48 行映射」量级对合")
ok(gate_derive(0x0D) == (0x201, "tbl ci=2 h=0x6f152e3d"), "S1 定谳 0x201=VK 0x0d 回车/RETURN（R471①）")
ok(gate_derive(0x09) == (0x203, "tbl ci=1 h=0x6f152e55"), "S1 定谳 0x203=VK 0x09 TAB（R471①）")
ok(gate_derive(0x79) == (0x309, "F-band"), "S1 定谳 0x309=VK 0x79 F9（0x290+VK·R471①）")
ok(gate_derive(0x1B) == (0x200, "tbl ci=8 h=0x6f152e31"), "S1 定谳 0x200=VK 0x1b ESC（E-0064/E-0167 既档对合）")
tbody_va = img.tva
tb = img.data[img.traw:img.traw + img.tn]
gcall = []
i = tb.find(b"\xe8")
while i >= 0:
    if i + 5 <= img.tn:
        t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
        if t == 0x6F152DC0:
            gcall.append(img.tva + i)
    i = tb.find(b"\xe8", i + 1)
gj = []
i = tb.find(b"\xe9")
while i >= 0:
    if i + 5 <= img.tn:
        t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
        if t == 0x6F152DC0:
            gj.append(img.tva + i)
    i = tb.find(b"\xe9", i + 1)
h710s, h710e = extent(0x6F153710)
ok(gcall == [0x6F15387D] and gj == [] and h710s <= 0x6F15387D < h710e,
   "S1 gate E8 恰 1=0x6f15387d/E9 零＋站∈宿主 FUN_6f153710 [0x%x,0x%x)（E-0174「callers 唯一=0x6f153710」宿主级 join）" % (h710s, h710e))

# ============ S2 倒计时初值写站 FUN_6f29f580 own-body SEQ＋caller 谱 ============
out("")
out("== S2 FUN_6f29f580 own-body（初值写站 0x6f29f58c＝0xf）＋caller 谱（双入口路径） ==")
ws, we = extent(0x6F29F580)
ok((ws, we) == (0x6F29F580, 0x6F29F5C1), "S2 体界 [0x6f29f580,0x6f29f5c1) 0x%x B" % (we - ws))
want = [
    (0x6F29F580, "push", "esi"),
    (0x6F29F581, "push", "edi"),
    (0x6F29F582, "mov", "edi, ecx"),
    (0x6F29F584, "push", "0xf"),
    (0x6F29F586, "mov", "ecx, dword ptr [edi + 0x174]"),
    (0x6F29F58C, "mov", "dword ptr [edi + 0x194], 0xf"),
    (0x6F29F596, "call", "0x6f0aa0e0"),
    (0x6F29F59B, "lea", "ecx, [edi + 0x178]"),
    (0x6F29F5A1, "call", "0x6f7c0420"),
    (0x6F29F5A6, "push", "1"),
    (0x6F29F5A8, "push", "edi"),
    (0x6F29F5A9, "push", "0"),
    (0x6F29F5AB, "push", "ecx"),
    (0x6F29F5AC, "lea", "ecx, [edi + 0x178]"),
    (0x6F29F5B2, "mov", "dword ptr [esp], 0x3f800000"),
    (0x6F29F5B9, "call", "0x6f7c0480"),
    (0x6F29F5BE, "pop", "edi"),
    (0x6F29F5BF, "pop", "esi"),
    (0x6F29F5C0, "ret", ""),
]
got = [(g.address, g.mnemonic, g.op_str) for g in seq(0x6F29F580, 64)]
got = got[:len(want)]
ok(got == want, "S2 own-body SEQ %d 条逐条对合（push 0xf→写 0xf→文本刷新 0x6f0aa0e0→拆钟 0x6f7c0420→布防 0x6f7c0480〔repeat=1/owner/tag=0/1.0f=0x3f800000〕→ret）" % len(want))
ok(img.data[img.va2off(0x6F29F58C):img.va2off(0x6F29F58C) + 10].hex()
   == "c787940100000f000000", "S2 初值写站字节 0x6f29f58c=c787940100000f000000")
ok(we - ws == 0x41, "S2 体长 0x41B")
ok(struct.unpack_from("<I", img.data, img.va2off(0x6F29F5B2) + 3)[0] == 0x3F800000,
   "S2 布防周期 imm=0x3f800000（1.0f·E-0315 §Q5 join）")
w89 = []
i = tb.find(b"\xe8")
while i >= 0:
    if i + 5 <= img.tn:
        t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
        if t == 0x6F29F580:
            w89.append(("E8", img.tva + i))
    i = tb.find(b"\xe8", i + 1)
i = tb.find(b"\xe9")
while i >= 0:
    if i + 5 <= img.tn:
        t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
        if t == 0x6F29F580:
            w89.append(("E9", img.tva + i))
    i = tb.find(b"\xe9", i + 1)
ok(sorted(w89) == [("E8", 0x6F2902A0), ("E9", 0x6F297D73)],
   "S2 caller 谱 E8 恰 1=0x6f2902a0（装配布防）＋E9 恰 1=0x6f297d73（Show 重布防）＝双入口路径")
wimm = []
i = tb.find(struct.pack("<I", 0x6F29F580))
while i >= 0:
    wimm.append(img.tva + i)
    i = tb.find(struct.pack("<I", 0x6F29F580), i + 1)
ok(wimm == [], "S2 .text imm32 场＝0")
# 数据节 dword 引用（自 PE 头节表直读；ib+节 VA 起）
e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
opt_size = struct.unpack_from("<H", data, e_lfanew + 20)[0]
image_base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
sec_off = e_lfanew + 24 + opt_size
dsecs = []
for si in range(nsec):
    sb = sec_off + si * 40
    nm = data[sb:sb + 8].rstrip(b"\x00").decode()
    vsz, sva, rsz, ro = struct.unpack_from("<IIII", data, sb + 8)
    if nm in (".rdata", ".data"):
        dsecs.append((nm, sva, ro, rsz))
wref = []
for nm, sva, ro, rsz in dsecs:
    j = data.find(struct.pack("<I", 0x6F29F580), ro, ro + rsz)
    while j >= 0:
        wref.append((nm, image_base + sva + (j - ro)))
        j = data.find(struct.pack("<I", 0x6F29F580), j + 1, ro + rsz)
ok(wref == [], "S2 .rdata/.data dword 引用＝0（非 vtable 槽/非分发表·全库零在档 0x6f2902a0 互证）")
s25s, s25e = extent(0x6F297D50)
ok(s25s <= 0x6F297D73 < s25e, "S2 extent 包含：E9 站 0x6f297d73∈slot25 [0x%x,0x%x)" % (s25s, s25e))
s55s, s55e = extent(0x6F290210)
ok(s55s <= 0x6F2902A0 < s55e, "S2 extent 包含：E8 站 0x6f2902a0∈COC slot55 [0x%x,0x%x)（批 h 体界 0x6f2902c0=次体起点·含 cc 垫对合）" % (s55s, s55e))

# ============ S3 双入口容器体锚＋COC vtable 槽 dword ============
out("")
out("== S3 容器体（slot25 键注册编排／COC slot55 装配尾段）＋COC vtable 槽 dword ==")
ok((s25s, s25e) == (0x6F297D50, 0x6F297D78), "S3 slot25 体界 [0x6f297d50,0x6f297d78) 0x28B（e0246 批 h join）")
want25 = [
    (0x6F297D50, "push", "esi"),
    (0x6F297D51, "mov", "esi, ecx"),
    (0x6F297D53, "call", "0x6f09baf0"),
    (0x6F297D58, "mov", "edx, 0x201"),
    (0x6F297D5D, "mov", "ecx, esi"),
    (0x6F297D5F, "call", "0x6f09c700"),
    (0x6F297D64, "mov", "edx, 0x200"),
    (0x6F297D69, "mov", "ecx, esi"),
    (0x6F297D6B, "call", "0x6f09c700"),
    (0x6F297D70, "mov", "ecx, esi"),
    (0x6F297D72, "pop", "esi"),
    (0x6F297D73, "jmp", "0x6f29f580"),
]
got25 = [(g.address, g.mnemonic, g.op_str) for g in seq(0x6F297D50, 32)][:len(want25)]
ok(got25 == want25, "S3 slot25 SEQ 12 条（0x201/0x200→FUN_6f09c700 键注册原语→尾跳 0x6f29f580·e0246 批 h join）")
ok(img.data[img.va2off(0x6F297D73):img.va2off(0x6F297D73) + 5].hex() == "e908780000",
   "S3 slot25 尾跳字节 0x6f297d73=e908780000")
tail = [(g.address, g.mnemonic, g.op_str) for g in seq(0x6F290210, 64)]
ok((0x6F290270, "call", "0x6f0ac160") in tail, "S3 COC slot55 尾段 ac160（Cancel 帧 0x40120064 注册包装）站")
ok((0x6F290286, "mov", "edx, 0x201") in tail and (0x6F290292, "mov", "edx, 0x200") in tail,
   "S3 COC slot55 尾段键注册 0x201@0x6f290286/0x200@0x6f290292（FUN_6f09c700）")
ok((0x6F2902A0, "call", "0x6f29f580") in tail, "S3 COC slot55 尾段布防站 0x6f2902a0 call 0x6f29f580")
ok(img.data[img.va2off(0x6F2902A0):img.va2off(0x6F2902A0) + 5].hex() == "e8dbf20000",
   "S3 布防站字节 0x6f2902a0=e8dbf20000")
je_st = [a for (a, m, o) in [(g.address, g.mnemonic, g.op_str) for g in seq(0x6F290210, 64)]
         if m == "je" and o == "0x6f2902ae"]
ok(je_st == [0x6F290251, 0x6F29025A, 0x6F29025E],
   "S3 批 h 三帧非空门 je 0x6f2902ae 恰 3 站={0x6f290251,0x6f29025a,0x6f29025e}（任一缺帧跳过接线与倒计时尾段）")
vt = 0x6F979194
slots = {0x0C: 0x6F296830, 0x54: 0x6F2978B0, 0x64: 0x6F297D50, 0xD4: 0x6F09D450,
         0xDC: 0x6F290210, 0xE4: 0x6F296150, 0xE8: 0x6F296160}
ok(all(struct.unpack_from("<I", img.data, img.va2off(vt + off))[0] == v
       for off, v in slots.items()),
   "S3 COC vtable 0x6f979194 槽 dword {slot3/slot21/slot25/slot53/slot55/slot57/slot58} 全对合")

# ============ S4 倒计时递减体 FUN_6f299130 own-body＋caller 恰 1 ============
out("")
out("== S4 FUN_6f299130 own-body（dec/文本刷新/归零复位/拆钟/归零回调）＋caller 恰 1 ==")
cs, ce = extent(0x6F299130)
ok((cs, ce) == (0x6F299130, 0x6F299176), "S4 体界 [0x6f299130,0x6f299176) 0x46B（e0246 批 h join）")
want130 = [
    (0x6F299130, "push", "esi"),
    (0x6F299131, "mov", "esi, ecx"),
    (0x6F299133, "dec", "dword ptr [esi + 0x194]"),
    (0x6F299139, "push", "dword ptr [esi + 0x194]"),
    (0x6F29913F, "mov", "ecx, dword ptr [esi + 0x174]"),
    (0x6F299145, "call", "0x6f0aa0e0"),
    (0x6F29914A, "cmp", "dword ptr [esi + 0x194], 0"),
    (0x6F299151, "ja", "0x6f29916f"),
    (0x6F299153, "lea", "ecx, [esi + 0x178]"),
    (0x6F299159, "mov", "dword ptr [esi + 0x194], 0"),
    (0x6F299163, "call", "0x6f7c0420"),
    (0x6F299168, "mov", "ecx, esi"),
    (0x6F29916A, "call", "0x6f0abf70"),
    (0x6F29916F, "mov", "eax, 1"),
    (0x6F299174, "pop", "esi"),
    (0x6F299175, "ret", ""),
]
got130 = [(g.address, g.mnemonic, g.op_str) for g in seq(0x6F299130, 32)][:len(want130)]
ok(got130 == want130, "S4 own-body SEQ 16 条（dec 0x6f299133→push 值→[esi+0x174] 接收→0x6f0aa0e0→ja 门→归零复位 0x6f299159→拆钟 0x6f7c0420→归零回调 0x6f0abf70·e0246 批 h join）")
ok(img.data[img.va2off(0x6F299133):img.va2off(0x6F299133) + 6].hex() == "ff8e94010000",
   "S4 dec 站字节 0x6f299133=ff8e94010000")
c130 = []
i = tb.find(b"\xe8")
while i >= 0:
    if i + 5 <= img.tn:
        t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
        if t == 0x6F299130:
            c130.append(img.tva + i)
    i = tb.find(b"\xe8", i + 1)
j130 = []
i = tb.find(b"\xe9")
while i >= 0:
    if i + 5 <= img.tn:
        t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
        if t == 0x6F299130:
            j130.append(img.tva + i)
    i = tb.find(b"\xe9", i + 1)
s3s, s3e = extent(0x6F296830)
ok(c130 == [0x6F296845] and j130 == [] and s3s <= 0x6F296845 < s3e,
   "S4 caller 恰 1＝E8 0x6f296845∈COC slot3 [0x%x,0x%x)（E-0167 事实⑤ evt0 支 join）" % (s3s, s3e))

# ============ S5 menu 带写态 disp32=0x194 普查＝恰 7 站＋域归属＋extent 包含核验 ============
out("")
out("== S5 menu 带 [0x6f288000,0x6f2a0000) 写态 disp32=0x194 普查（7 站·域归属·extent 包含） ==")

def fieldscan(lo, hi, disps):
    """写态 disp32 站扫描（扫描法同 probe_e0250e_bodies --fieldscan：整带单次线性解码+
    锚点重同步；fn 标签=img.entry_label 窗口边界规则；基址寄存器且无变址、排除 ebp/esp 基）。"""
    lo_off, hi_off = img.va2off(lo), img.va2off(hi)
    if hi_off is None:  # 带末越出节界（全 .text 扫描）→ .text 末文件偏移
        hi_off = img.traw + img.tn
    starts = sorted(a for a in img.anchors if lo_off <= a < hi_off)
    res, k, pos = [], 0, (starts[0] if starts else hi_off)
    while pos < hi_off:
        img.sweep(pos, hi_off)
        st = img.sweeps[pos]
        for va, size, mn, tgt in st["ins"]:
            if not (lo <= va < hi):
                continue
            g = img.decode(va, 16)
            if g is None or g.size != size:
                continue
            for op in g.operands:
                if op.type == X86_OP_MEM and op.mem.index == 0 and op.mem.disp in disps \
                        and op.mem.base != 0 \
                        and img.md.reg_name(op.mem.base) not in ("ebp", "esp") \
                        and (op.access & capstone.CS_AC_WRITE):
                    res.append((img.entry_label(pos, va), va,
                                "%s %s" % (g.mnemonic, g.op_str)))
        if not st["failed"]:
            break
        while k < len(starts) and starts[k] <= st["pos"]:
            k += 1
        if k >= len(starts):
            break
        pos = starts[k]
    return res

band = fieldscan(0x6F288000, 0x6F2A0000, {0x194})
band_set = sorted(band)
EXPECT_BAND = sorted([
    (0x6F288D70, 0x6F288DCD, "mov dword ptr [esi + 0x194], 0"),
    (0x6F288F00, 0x6F288F6C, "mov dword ptr [esi + 0x194], 0x64"),
    (0x6F28FCF0, 0x6F28FD84, "mov dword ptr [esi + 0x194], eax"),
    (0x6F299130, 0x6F299133, "dec dword ptr [esi + 0x194]"),
    (0x6F299130, 0x6F299159, "mov dword ptr [esi + 0x194], 0"),
    (0x6F29C670, 0x6F29C676, "mov dword ptr [ecx + 0x194], edx"),
    (0x6F29F580, 0x6F29F58C, "mov dword ptr [edi + 0x194], 0xf"),
])
ok(band_set == EXPECT_BAND, "S5 menu 带写站恰 7 站逐站对合（fn/站址/形态）")
ok(all(fo <= va < fe for fo, va, fe in [
    (extent(fn)[0], va, extent(fn)[1]) for fn, va, _ in band]),
   "S5 七站 extent 区间包含核验全过（落档前站宿主归属·零桥纪律）")
ok(band_set[0][1] == 0x6F288DCD and extent(0x6F288D70)[1] == 0x6F288DF0,
   "S5 ctor FUN_6f288d70 体界 [0x6f288d70,0x6f288df0) 0x80B（ret 4 尾·E-0167④ 清零站 0x6f288dcd join）")
ok(img.data[img.va2off(0x6F288F14):img.va2off(0x6F288F14) + 6].hex() == "c706949b976f",
   "S5 CPlayerSlot ctor 直读 vftable 写站 0x6f288f14=c706949b976f（0x6f979b94·R467 join）")
ok(struct.unpack_from("<I", img.data, img.va2off(0x6F97723C))[0] == 0x6F28FCF0
   and 0x6F97723C - 0x6F977160 == 0xDC,
   "S5 CDialogWar3 slot55 装配体归属：.rdata 槽 0x6f97723c=主表 0x6f977160+0xdc=slot55（R466 join）")
cb = []
i = tb.find(b"\xe8")
while i >= 0:
    if i + 5 <= img.tn:
        t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
        if t == 0x6F29C670:
            cb.append(img.tva + i)
    i = tb.find(b"\xe8", i + 1)
ok(cb == [0x6F296D90, 0x6F2987F5, 0x6F29A710],
   "S5 残障 setter FUN_6f29c670 E8 恰 3={0x6f296d90,0x6f2987f5,0x6f29a710}（E-0277 档 {100|[90,100)|[80,90)|[70,80)|else} join·TeamSetup/PlayerSlot 域）")
cdomain = [(fn, va) for fn, va, _ in band if fn in (0x6F288D70, 0x6F299130, 0x6F29F580)]
ok(sorted(cdomain) == [(0x6F288D70, 0x6F288DCD), (0x6F299130, 0x6F299133),
                       (0x6F299130, 0x6F299159), (0x6F29F580, 0x6F29F58C)],
   "S5 COptionsConfirmDialog 倒计时域写方集闭＝{ctor=0, dec, 归零复位=0, 初值=0xf}")
nonzero = [(fn, va, form) for fn, va, form in band if fn in (0x6F288D70, 0x6F299130, 0x6F29F580)
           and not form.endswith(", 0") and not form.startswith("dec")]
ok(nonzero == [(0x6F29F580, 0x6F29F58C, "mov dword ptr [edi + 0x194], 0xf")],
   "S5 域内唯一非零写站＝FUN_6f29f580 0x6f29f58c=0xf（初值写入方唯一·E-0315 §Q5 闭值 15 复钉）")

# ============ S6 全 .text 普查计数＋menu-glue 带清点＝对合 ============
out("")
out("== S6 全 .text 写态 disp32=0x194 普查（143 站）＋menu-glue 带清点＋盲区声明 ==")
full = fieldscan(img.tva, img.tva + img.tn, {0x194})
ok(len(full) == 143, "S6 全 .text 写站 143 处（写态·基址寄存器·无变址·排除 ebp/esp 基）")
ok(set((va, form) for _, va, form in band).issubset(set((va, form) for _, va, form in full)),
   "S6 menu 带 7 站⊂全节 143 站（带扫描与全节扫描同法互证）")
mglue = [(fn, va) for fn, va, _ in full if fn < 0x6F300000]
out("-- menu-glue 带（fn<0x6f300000）写站 %d 处（他域对象 +0x194 字段·各归其域窗）--" % len(mglue))
for fn, va in sorted(mglue):
    out("   fn=0x%08x  0x%08x" % (fn, va))
out("-- 盲区声明：disp32 直扫不覆盖「lea/add 取容器址后 [reg+小位移] 写」形态（零桥 lesson 61 族）；")
out("   倒计时域写方集的完备性由域函数体级 SEQ 全解码背书（S2/S4 体级解码覆盖一切寻址形态），")
out("   全节 143 站仅作跨域普查维度，不据此对其他对象域下完备结论。--")

out("")
out("== 收束 ==")
out("S1–S6 断言 %d 项全 PASS。R471 沿留①（0x201=VK 0x0d 回车/0x203=VK 0x09 TAB/0x309=VK 0x79 F9）" % npass)
out("＝E-0272 事实④ 销案面真字节复钉；R471 沿留②（倒计时初值写入方＝FUN_6f29f580 写 0xf，")
out("双入口 {COC slot55 装配布防 E8 0x6f2902a0 / slot25 Show 重布防 E9 0x6f297d73}）＝E-0315 §Q5")
out("闭面复钉＋写方集闭＋双路径新钉。汇总 sha256 见下。")

summary = "\n".join(lines) + "\n"
Path(SUMMARY).write_text(summary, encoding="utf-8", newline="\n")
print("summary sha256 =", hashlib.sha256(summary.encode("utf-8")).hexdigest())
print("PASS", npass)
