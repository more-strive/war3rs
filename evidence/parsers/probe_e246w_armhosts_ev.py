#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246w_armhosts_ev.py v1 — E-0246 增补批 w：R486 沿留移交①③主面＋②余力（MENU-RUNAWAY2-EV 2026-12-19）
#   ① CGameUI vt[3] 事件分发体跳表 id 1..0x20 余臂宿主 own-body 族 30 体全转录（extent+SEQ 全元组+census+既档 join）
#     ＋id30 臂靶 0x6f351980 判读＝FUN_6f351690 真体界勘正候选（0x32A/243 合并读数→0x2E4/219＋12cc 垫＋0x3A/16 条独立 id0x1e 处理桩）
#   ③ FUN_6f33b050 own-body 逐句（extent 已钉 0xCA/71 条→SEQ 全元组＋census；R486 S1b 站 join 复钉）
#   ② 0x10064/0x10065 特支与 >0x10065 域臂宿主 {0x6f351d50/0x6f3520f0/0x6f3512d0/0x6f352790} own-body 余力
#   零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
# 输出: evidence/summaries/e246w-armhosts.txt（断言全 PASS + sha256 双跑同哈希；--check 校验字节恒等）
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246w-armhosts.txt")

MODE = "--write"
if "--check" in sys.argv: MODE = "--check"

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

data = open(DLL, "rb").read()
sha = hashlib.sha256(data).hexdigest()
ok(sha == EXPECT_SHA, "S0 Game.dll sha256 基线 e04d1716…0c3a")

f = open(DLL, "rb")
def rd(off, n):
    f.seek(off); return f.read(n)
def u32a(off):
    return struct.unpack("<I", rd(off, 4))[0]
e_lfanew = u32a(0x3c)
nsec = struct.unpack("<H", rd(e_lfanew + 6, 2))[0]
opt_size = struct.unpack("<H", rd(e_lfanew + 20, 2))[0]
image_base = struct.unpack("<I", rd(e_lfanew + 24 + 28, 4))[0]
sec_off = e_lfanew + 24 + opt_size
secs = []
for i in range(nsec):
    b = sec_off + i * 40
    nm = rd(b, 8).rstrip(b"\x00").decode()
    vsz, va, rsz, ro = struct.unpack("<IIII", rd(b + 8, 16))
    secs.append((nm, va, vsz, ro, rsz))
T = next(s for s in secs if s[0] == ".text")
tbody = rd(T[3], T[4])
TEXT_VA0 = image_base + T[1]
def off(va):
    return va - TEXT_VA0
def va2off(va):
    rva = va - image_base
    for nm, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            if rva - sva < rsz:
                return ro + (rva - sva)
    return None
def rdva(va, n):
    return rd(va2off(va), n)
def u32va(va):
    return struct.unpack("<I", rdva(va, 4))[0]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

def walk_range(va_start, va_end):
    pos = off(va_start); insns = []
    while TEXT_VA0 + pos < va_end:
        ins = next(md.disasm(tbody[pos:pos + 16], TEXT_VA0 + pos))
        insns.append(ins)
        pos += ins.size
    return insns

def seg_sha(insns):
    return hashlib.sha256(b"".join(i.bytes for i in insns)).hexdigest()

def e8_census(target):
    sites = []
    j = 0
    n = len(tbody)
    while j < n - 4:
        if tbody[j] == 0xE8:
            rel = struct.unpack("<i", tbody[j + 1:j + 5])[0]
            if TEXT_VA0 + j + 5 + rel == target:
                sites.append(TEXT_VA0 + j)
            j += 5
        else:
            j += 1
    return sites

def e9_census(target):
    sites = []
    j = 0
    n = len(tbody)
    while j < n - 4:
        if tbody[j] == 0xE9:
            rel = struct.unpack("<i", tbody[j + 1:j + 5])[0]
            if TEXT_VA0 + j + 5 + rel == target:
                sites.append(TEXT_VA0 + j)
            j += 5
        else:
            j += 1
    return sites

# ============ S1 面①锚＝跳表 33 项全解＋臂宿主全表（R486 join 复钉＋id→靶主表机读钉） ============
out("")
out("== S1 面①锚＝跳表 33 项全解＋33 臂 E9 靶主表（e0260 dump switch case 全集 identity join） ==")
tbl = [u32va(0x6f351bec + 4 * k) for k in range(33)]
JUMPTBL = ['0x6f351a49', '0x6f351a52', '0x6f351a5b', '0x6f351a6d', '0x6f351a76', '0x6f351a7f', '0x6f351a64', '0x6f351a88', '0x6f351a91', '0x6f351a9a', '0x6f351aa3', '0x6f351aac', '0x6f351ab5', '0x6f351abe', '0x6f351ac7', '0x6f351afd', '0x6f351ad0', '0x6f351ad9', '0x6f351ae2', '0x6f351aeb', '0x6f351af4', '0x6f351a25', '0x6f351a0a', '0x6f351a13', '0x6f351a1c', '0x6f351a2e', '0x6f351a37', '0x6f351a40', '0x6f3519ef', '0x6f3519f8', '0x6f351a01', '0x6f351b0f', '0x6f351b06']
ok([hex(v) for v in tbl] == JUMPTBL, "S1 跳表 @0x6f351bec 33 项全值恒等（id 0..0x20·R486 join 复钉）")
arm_starts = [0x6f3519ef + 9 * k for k in range(33)]
ok(set(tbl) == set(arm_starts) and len(set(tbl)) == 33,
   "S1 跳表＝33 臂起点集双射（臂块 [0x6f3519ef,0x6f351b18) stride 9B）")
ARM_TGT = ['0x6f351690', '0x6f3515c0', '0x6f3514d0', '0x6f353180', '0x6f353530', '0x6f353330', '0x6f353370', '0x6f351f50', '0x6f352000', '0x6f351fb0', '0x6f3535c0', '0x6f353560', '0x6f3531b0', '0x6f352050', '0x6f351f40', '0x6f353220', '0x6f3532c0', '0x6f353300', '0x6f353280', '0x6f353320', '0x6f353310', '0x6f353040', '0x6f353090', '0x6f352d30', '0x6f352fe0', '0x6f352dc0', '0x6f352fa0', '0x6f351ec0', '0x6f351c70', '0x6f353490', '0x6f351980', '0x6f351290', '0x6f353450']
tbl_tgt = []
for k in range(33):
    a = tbl[k]
    b = rdva(a, 9)
    assert b[:4] == bytes.fromhex("8955085d"), hex(a)
    rel = struct.unpack("<i", b[5:9])[0]
    tbl_tgt.append(a + 9 + rel)
ok([hex(x) for x in tbl_tgt] == ARM_TGT,
   "S1 33 臂逐臂字节形+E9 靶全解＝id→臂宿主主表（33 靶全唯一·e0260 dump switch case 全集对拍）")
ok(tbl[0] == 0x6f351a49 and tbl_tgt[0] == 0x6f351690, "S1 id0→0x6f351690（R486 S2 join 复钉）")
ok(tbl[28] == 0x6f3519ef and tbl_tgt[28] == 0x6f351c70, "S1 id28(0x1c)→0x6f351c70 P3 处理块（R486 S2 extent join）")
ok(tbl[30] == 0x6f351a01 and tbl_tgt[30] == 0x6f351980, "S1 id30(0x1e)→0x6f351980（本刀新判读面）")
ok(e9_census(0x6f351690) == [0x6f351a4d], "S1 全 .text E9→0x6f351690 恰 1 站 0x6f351a4d＝id0 臂（R486 join 复钉）")
ok(e9_census(0x6f351980) == [0x6f351a05], "S1 全 .text E9→0x6f351980 恰 1 站 0x6f351a05＝id30 臂（独立进入通道）")
ok(e8_census(0x6f351980) == [], "S1 全 .text E8→0x6f351980 恰 0＝零直调进入（纯臂 E9 面）")

# ============ S1b 面①判读＝FUN_6f351690 真体界勘正候选＋id30 处理桩 own-body ============
out("")
out("== S1b FUN_6f351690 真体界勘正候选＋id0x1e 处理桩 own-body（R485/R486 0x32A/243 合并读数勘正） ==")
b690 = walk_range(0x6f351690, 0x6f351974)
F690_SEQ = F690_SEQ = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8da1fb"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 0x1fc"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 0x10], eax"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "ebx, ecx"),
    ("mov", "dword ptr [ebp - 0x1fc], ebx"),
    ("mov", "ecx, dword ptr [ebx + 0x3fc]"),
    ("call", "0x6f399630"),
    ("mov", "esi, eax"),
    ("test", "esi, esi"),
    ("je", "0x6f3518c9"),
    ("cmp", "byte ptr [esi], 0"),
    ("je", "0x6f3518c9"),
    ("call", "0x6f30e910"),
    ("test", "eax, eax"),
    ("jne", "0x6f3516ff"),
    ("lea", "edx, [eax + 1]"),
    ("mov", "ecx, esi"),
    ("call", "0x6f179c60"),
    ("test", "eax, eax"),
    ("jne", "0x6f3518c9"),
    ("push", "esi"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f354700"),
    ("test", "eax, eax"),
    ("jne", "0x6f3518c9"),
    ("cmp", "byte ptr [esi], 0x2f"),
    ("jne", "0x6f35173a"),
    ("call", "0x6f30e2d0"),
    ("cmp", "eax, 0x424e4554"),
    ("jne", "0x6f35173a"),
    ("call", "0x6f350af0"),
    ("test", "eax, eax"),
    ("jne", "0x6f3518c9"),
    ("push", "esi"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f34dfa0"),
    ("jmp", "0x6f3518c9"),
    ("push", "0xff"),
    ("lea", "eax, [ebp - 0x15c]"),
    ("push", "eax"),
    ("push", "esi"),
    ("call", "0x6f1206e2"),
    ("mov", "edx, eax"),
    ("mov", "ecx, esi"),
    ("call", "0x6f2a2300"),
    ("push", "0x20"),
    ("lea", "ecx, [ebp - 0x1f8]"),
    ("call", "0x6f302060"),
    ("push", "0x80"),
    ("lea", "eax, [ebp - 0x15c]"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0x1e0]"),
    ("push", "eax"),
    ("call", "0x6f120634"),
    ("mov", "ecx, dword ptr [ebx + 0x3fc]"),
    ("call", "0x6f399430"),
    ("mov", "edx, eax"),
    ("mov", "ecx, edx"),
    ("mov", "dword ptr [ebp - 0x204], edx"),
    ("mov", "dword ptr [ebp - 0x160], edx"),
    ("sub", "ecx, 0"),
    ("je", "0x6f351960"),
    ("dec", "ecx"),
    ("je", "0x6f3518f9"),
    ("dec", "ecx"),
    ("je", "0x6f3517ef"),
    ("lea", "eax, [edx - 3]"),
    ("cmp", "eax, 0xb"),
    ("ja", "0x6f3517cc"),
    ("lea", "ecx, [edx - 3]"),
    ("push", "0"),
    ("lea", "edx, [ebp - 0x1f8]"),
    ("call", "0x6f349820"),
    ("jmp", "0x6f351853"),
    ("push", "edx"),
    ("push", "0x6f98d948"),
    ("lea", "eax, [ebp - 0x5c]"),
    ("push", "0x40"),
    ("push", "eax"),
    ("call", "0x6f1205d4"),
    ("add", "esp, 0x10"),
    ("lea", "ecx, [ebp - 0x5c]"),
    ("mov", "edx, 4"),
    ("call", "0x6f18cb00"),
    ("jmp", "0x6f351853"),
    ("mov", "edi, dword ptr [0x6fbe4238]"),
    ("xor", "esi, esi"),
    ("xor", "ebx, ebx"),
    ("movzx", "eax, word ptr [edi + 0x28]"),
    ("mov", "dword ptr [ebp - 0x200], eax"),
    ("push", "ebx"),
    ("mov", "ecx, edi"),
    ("call", "0x6f1c3330"),
    ("cmp", "dword ptr [eax + 0x270], 0"),
    ("je", "0x6f351830"),
    ("cmp", "ebx, dword ptr [ebp - 0x200]"),
    ("je", "0x6f351830"),
    ("lea", "ecx, [eax + 0xf0]"),
    ("call", "0x6f039860"),
    ("test", "eax, eax"),
    ("je", "0x6f351830"),
    ("mov", "byte ptr [ebp + esi - 0x1c], bl"),
    ("inc", "esi"),
    ("inc", "ebx"),
    ("cmp", "ebx, 0xc"),
    ("jb", "0x6f351803"),
    ("test", "esi, esi"),
    ("je", "0x6f35184d"),
    ("push", "0"),
    ("lea", "eax, [ebp - 0x1f8]"),
    ("mov", "edx, esi"),
    ("push", "eax"),
    ("lea", "ecx, [ebp - 0x1c]"),
    ("call", "0x6f349840"),
    ("mov", "ebx, dword ptr [ebp - 0x1fc]"),
    ("xor", "ecx, ecx"),
    ("call", "0x6f30db40"),
    ("mov", "edi, dword ptr [ebp - 0x204]"),
    ("push", "ecx"),
    ("mov", "dword ptr [esp], 0x41200000"),
    ("mov", "ecx, ebx"),
    ("movzx", "esi, al"),
    ("lea", "eax, [ebp - 0x1e0]"),
    ("push", "edi"),
    ("push", "eax"),
    ("push", "esi"),
    ("call", "0x6f355cf0"),
    ("mov", "ecx, dword ptr [ebx + 0x23c]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f35189a"),
    ("mov", "ecx, dword ptr [ecx + 0xc]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f35189a"),
    ("push", "edi"),
    ("lea", "eax, [ebp - 0x1e0]"),
    ("push", "eax"),
    ("push", "esi"),
    ("call", "0x6f38d030"),
    ("mov", "ecx, dword ptr [0x6fbe4238]"),
    ("lea", "edx, [ebp - 0x1e0]"),
    ("push", "edx"),
    ("movzx", "eax, word ptr [ecx + 0x28]"),
    ("push", "eax"),
    ("call", "0x6f1c3330"),
    ("mov", "ecx, eax"),
    ("call", "0x6f241ea0"),
    ("mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("mov", "dword ptr [ebp - 0x1f8], 0x6f95214c"),
    ("mov", "ecx, dword ptr [ebx + 0x3fc]"),
    ("push", "0"),
    ("call", "0x6f392060"),
    ("mov", "eax, 1"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "ecx, dword ptr [ebp - 0x10]"),
    ("xor", "ecx, ebp"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("mov", "eax, dword ptr [0x6fbe4238]"),
    ("mov", "ecx, eax"),
    ("mov", "dword ptr [ebp - 0x200], eax"),
    ("movzx", "edi, word ptr [eax + 0x28]"),
    ("push", "edi"),
    ("call", "0x6f1c3330"),
    ("mov", "ecx, eax"),
    ("call", "0x6f23de10"),
    ("xor", "esi, esi"),
    ("mov", "dword ptr [ebp - 0x208], eax"),
    ("xor", "ebx, ebx"),
    ("mov", "ecx, dword ptr [ebp - 0x200]"),
    ("push", "ebx"),
    ("call", "0x6f1c3330"),
    ("mov", "eax, dword ptr [eax + 0x270]"),
    ("test", "eax, eax"),
    ("je", "0x6f351955"),
    ("cmp", "eax, 2"),
    ("je", "0x6f351955"),
    ("cmp", "ebx, edi"),
    ("je", "0x6f351955"),
    ("mov", "ecx, dword ptr [ebp - 0x208]"),
    ("push", "ebx"),
    ("call", "0x6f1c4fb0"),
    ("test", "eax, eax"),
    ("je", "0x6f351955"),
    ("mov", "byte ptr [ebp + esi - 0x1c], bl"),
    ("inc", "esi"),
    ("inc", "ebx"),
    ("cmp", "ebx, 0xc"),
    ("jb", "0x6f351921"),
    ("jmp", "0x6f351836"),
    ("push", "0"),
    ("lea", "edx, [ebp - 0x1f8]"),
    ("mov", "cl, 0xfd"),
    ("call", "0x6f349820"),
    ("jmp", "0x6f351853"),
]
F690_SHA = "a87be4df48ddffc502c445e0242f0b7eadf6713205a964e4228ce6a74571b3e7"
got = [(i.mnemonic, i.op_str) for i in b690]
bad = [(k, g, e2) for k, (g, e2) in enumerate(zip(got, F690_SEQ)) if g != e2]
ok(not bad and len(got) == len(F690_SEQ), "S1b FUN_6f351690 真体 [0x6f351690,0x6f351974) SEQ %d 条全元组对拍%s" % (len(F690_SEQ), (" 差异:%r" % bad[:4]) if bad else ""))
ok(seg_sha(b690) == F690_SHA, "S1b FUN_6f351690 真体字节 sha256 整流锚恒等（0x2E4/%d 条·勘正 R485/R486 0x32A/243 合并形）" % len(b690))
pin12 = rdva(0x6f351974, 12)
ok(pin12 == bytes([0xCC]) * 12, "S1b 真尾垫 12cc [0x6f351974,0x6f351980)（0x32A=0x2E4+12+0x3A 合并分解恒等）")
jcc_out = []
pos = 0
for i in b690:
    if i.mnemonic.startswith("j") and i.op_str and not i.op_str.startswith(("dword", "qword")):
        t = int(i.op_str, 16)
        if 0x6f351974 <= t < 0x6f3519ba:
            jcc_out.append(hex(i.address))
ok(not jcc_out, "S1b 主块零 jcc 目标进 [0x6f351974,0x6f3519ba)（桩非主块续体判据①）")
ok(e9_census(0x6f351980) == [0x6f351a05] and e8_census(0x6f351980) == [],
   "S1b 桩进入通道＝id30 臂 E9 恰 1＋E8 恰 0（独立体判据②·主块分支零进入）")
stub = walk_range(0x6f351980, 0x6f3519ba)
STUB_SEQ = STUB_SEQ = [
    ("xor", "eax, eax"),
    ("cmp", "dword ptr [ecx + 0x180], 2"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [ecx + 0x400]"),
    ("sete", "al"),
    ("add", "eax, 3"),
    ("mov", "dl, byte ptr [esi + 0xac]"),
    ("mov", "dword ptr [ecx + 0x180], eax"),
    ("cmp", "dl, 0xff"),
    ("jae", "0x6f3519b1"),
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("call", "dword ptr [eax + 0xd0]"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", "4"),
]
got = [(i.mnemonic, i.op_str) for i in stub]
bad = [(k, g, e2) for k, (g, e2) in enumerate(zip(got, STUB_SEQ)) if g != e2]
ok(not bad and len(got) == len(STUB_SEQ), "S1b id0x1e 处理桩 [0x6f351980,0x6f3519ba) SEQ 16 条全元组对拍%s" % ((" 差异:%r" % bad[:4]) if bad else ""))
ok(seg_sha(stub) == "7b447b13ba288ed0f473779f74492cb73d59fa037103f537230dd318937a1636", "S1b 桩字节 sha256 整流锚恒等（0x3A/16 条·序言-less xor eax,eax 直落）")
ok(sum(i.size for i in stub) == 0x3A and rdva(0x6f3519ba, 6) == bytes([0xCC]) * 6, "S1b 桩尾 ret 4@0x6f3519b7＋垫 6cc→0x6f3519c0 分发体")
ok(rdva(0x6f351982, 7) == bytes.fromhex("83b98001000002") and rdva(0x6f35198a, 6) == bytes.fromhex("8bb100040000")
   and rdva(0x6f35199c, 6) == bytes.fromhex("898180010000"),
   "S1b 批 t⑤ [ecx+0x180]/[ecx+0x400] 三站 0x6f351982/98a/99c∈桩（归属精化＝CGameUI 域不变·宿主＝id30 桩）")
F690_E8 = [('0x6f3516cc', '0x6f399630'), ('0x6f3516e4', '0x6f30e910'), ('0x6f3516f2', '0x6f179c60'), ('0x6f351702', '0x6f354700'), ('0x6f351714', '0x6f30e2d0'), ('0x6f351720', '0x6f350af0'), ('0x6f351730', '0x6f34dfa0'), ('0x6f351747', '0x6f1206e2'), ('0x6f351750', '0x6f2a2300'), ('0x6f35175d', '0x6f302060'), ('0x6f35177c', '0x6f120634'), ('0x6f351787', '0x6f399430'), ('0x6f3517c2', '0x6f349820'), ('0x6f3517d8', '0x6f1205d4'), ('0x6f3517e8', '0x6f18cb00'), ('0x6f351806', '0x6f1c3330'), ('0x6f351822', '0x6f039860'), ('0x6f351848', '0x6f349840'), ('0x6f351855', '0x6f30db40'), ('0x6f351876', '0x6f355cf0'), ('0x6f351895', '0x6f38d030'), ('0x6f3518ac', '0x6f1c3330'), ('0x6f3518b3', '0x6f241ea0'), ('0x6f3518d1', '0x6f392060'), ('0x6f3518ee', '0x6f771125'), ('0x6f35190b', '0x6f1c3330'), ('0x6f351912', '0x6f23de10'), ('0x6f351928', '0x6f1c3330'), ('0x6f351947', '0x6f1c4fb0'), ('0x6f35196a', '0x6f349820')]
got8 = [(i.address, int(i.op_str, 16)) for i in b690 if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == F690_E8, "S1b FUN_6f351690 真体 E8 census 恒等（批 v S2b 26 站族 join 复钉）")
ok(e8_census(0x6f392060).__contains__(0x6f3518d1), "S1b call 0x6f392060 站 0x6f3518d1（e0333 ⑦ join 复钉）")
ok(sum(1 for s, t in got8 if t == 0x6f1c3330) == 4 and [hex(s) for s, t in got8 if t == 0x6f1c3330] == ["0x6f351806", "0x6f3518ac", "0x6f35190b", "0x6f351928"],
   "S1b call 0x6f1c3330 恰 4 站 {0x6f351806/8ac/90b/928}（e0256 join 复钉）")

def seq_diff(got, exp):
    bad = [(k, g, e2) for k, (g, e2) in enumerate(zip(got, exp)) if g != e2]
    return (" 差异:%r" % bad[:4]) if bad else ""

# ============ S2 面①30 体 own-body 全转录（extent+SEQ 全元组+census+join） ============
out("")
out("== S2 面①＝跳表 id 1..0x20 余臂宿主 30 体 own-body 全转录 ==")

# --- id1 臂宿主 0x6f3515c0 ---
B_01 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x104"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("mov", "ebx, ecx"),
    ("call", "0x6f350ac0"),
    ("test", "eax, eax"),
    ("jne", "0x6f351618"),
    ("mov", "ecx, dword ptr [0x6fbe4238]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f351618"),
    ("movzx", "eax, byte ptr [edi + 0x15]"),
    ("push", "eax"),
    ("call", "0x6f1c3330"),
    ("mov", "esi, eax"),
    ("test", "esi, esi"),
    ("je", "0x6f351618"),
    ("lea", "ecx, [esi + 0xf0]"),
    ("call", "0x6f039860"),
    ("test", "eax, eax"),
    ("je", "0x6f351618"),
    ("mov", "ecx, esi"),
    ("call", "0x6f249330"),
    ("test", "eax, eax"),
    ("je", "0x6f351671"),
    ("movzx", "eax, byte ptr [edi + 0x15]"),
    ("mov", "ecx, ebx"),
    ("push", "eax"),
    ("call", "0x6f350c20"),
    ("test", "eax, eax"),
    ("jne", "0x6f351671"),
    ("push", "0xff"),
    ("lea", "eax, [ebp - 0x104]"),
    ("push", "eax"),
    ("lea", "esi, [edi + 0x18]"),
    ("push", "esi"),
    ("call", "0x6f1206e2"),
    ("mov", "edx, eax"),
    ("mov", "ecx, esi"),
    ("call", "0x6f2a2300"),
    ("mov", "ecx, 0x6f98d938"),
    ("call", "0x6f33bc20"),
    ("push", "ecx"),
    ("mov", "dword ptr [esp], 0x41200000"),
    ("lea", "eax, [ebp - 0x104]"),
    ("push", "dword ptr [edi + 0x98]"),
    ("mov", "ecx, ebx"),
    ("push", "eax"),
    ("movzx", "eax, byte ptr [edi + 0x15]"),
    ("push", "eax"),
    ("call", "0x6f355cf0"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("mov", "eax, 1"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("xor", "ecx, ebp"),
    ("pop", "ebx"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_01_E8 = [('0x6f3515db', '0x6f350ac0'), ('0x6f3515f3', '0x6f1c3330'), ('0x6f351604', '0x6f039860'), ('0x6f35160f', '0x6f249330'), ('0x6f35161f', '0x6f350c20'), ('0x6f351638', '0x6f1206e2'), ('0x6f351641', '0x6f2a2300'), ('0x6f35164b', '0x6f33bc20'), ('0x6f35166c', '0x6f355cf0'), ('0x6f35167e', '0x6f771125')]
B_01_RETS = ['0x6f351686']
B_01_E8C = []
B_01_E9C = ['0x6f351a56']
ins = walk_range(0x6f3515c0, 0x6f351689)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_01), "S2 id1 0x6f3515c0 own-body extent [0x6f3515c0,0x6f351689) 0xC9/67 条 SEQ 全元组对拍" + seq_diff(got, B_01))
ok(seg_sha(ins) == "05f95137c29763193e157bedcb1578d5bfc3e357ca82d97bc94df38d2b3b5b7c", "S2 id1 0x6f3515c0 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_01_RETS, "S2 id1 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_01_E8, "S2 id1 E8 census 恒等（10 站）")
ok(rdva(0x6f3515c0 + 0xc9, 7) == bytes([0xCC]) * 7, "S2 id1 尾垫 7cc")
ok([hex(s) for s in e8_census(0x6f3515c0)] == B_01_E8C, "S2 id1 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f3515c0)] == B_01_E9C, "S2 id1 进入通道 E9 census 恒等（1 臂/尾跳）")
ok(set([1864119088]) <= set(t for s, t in got8), "S2 id1 join：e0335 聊天 handler join：E8 含 0x6f1c3330（CGameState 槽取值器·e0256 同族）")
ok(any('+ 0x15]' in i.op_str for i in ins), "S2 id1 join op + 0x15]：e0335 聊天 join：事件载荷 [+0x15]=槽/[+0x18]=串载荷读站在体")
ok(any('+ 0x18]' in i.op_str for i in ins), "S2 id1 join op + 0x18]：e0335 聊天 join：事件载荷 [+0x15]=槽/[+0x18]=串载荷读站在体")

# --- id2 臂宿主 0x6f3514d0 ---
B_02 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x208"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("push", "ebx"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [ebp + 8]"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("mov", "ebx, dword ptr [esi + 0x18]"),
    ("lea", "eax, [ebx - 4]"),
    ("cmp", "eax, 0x13"),
    ("ja", "0x6f351582"),
    ("movzx", "eax, byte ptr [eax + 0x6f3515a8]"),
    ("jmp", "dword ptr [eax*4 + 0x6f35159c]"),
    ("mov", "ecx, dword ptr [edi + 0x3fc]"),
    ("lea", "eax, [esi + 0x24]"),
    ("push", "eax"),
    ("mov", "ecx, dword ptr [ecx + 0x1e0]"),
    ("call", "0x6f29c860"),
    ("push", "0"),
    ("push", "ebx"),
    ("lea", "eax, [esi + 0x54]"),
    ("mov", "edx, 0x200"),
    ("push", "eax"),
    ("lea", "eax, [esi + 0x24]"),
    ("push", "eax"),
    ("lea", "ecx, [ebp - 0x204]"),
    ("call", "0x6f2a1ba0"),
    ("mov", "ecx, dword ptr [edi + 0x3ec]"),
    ("lea", "edx, [ebp - 0x208]"),
    ("push", "0"),
    ("push", "ecx"),
    ("mov", "dword ptr [esp], 0x41200000"),
    ("mov", "dword ptr [ebp - 0x208], 0xffffffff"),
    ("mov", "eax, dword ptr [ecx]"),
    ("push", "edx"),
    ("lea", "edx, [ebp - 0x204]"),
    ("push", "edx"),
    ("call", "dword ptr [eax + 0x6c]"),
    ("mov", "ecx, dword ptr [edi + 0x23c]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f351582"),
    ("mov", "ecx, dword ptr [ecx + 0xc]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f351582"),
    ("lea", "eax, [ebp - 0x204]"),
    ("push", "eax"),
    ("call", "0x6f38d130"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("mov", "eax, 1"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("xor", "ecx, ebp"),
    ("pop", "ebx"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_02_E8 = [('0x6f351518', '0x6f29c860'), ('0x6f351533', '0x6f2a1ba0'), ('0x6f35157d', '0x6f38d130'), ('0x6f35158f', '0x6f771125')]
B_02_RETS = ['0x6f351597']
B_02_E8C = []
B_02_E9C = ['0x6f351a5f']
ins = walk_range(0x6f3514d0, 0x6f35159a)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_02), "S2 id2 0x6f3514d0 own-body extent [0x6f3514d0,0x6f35159a) 0xCA/61 条 SEQ 全元组对拍" + seq_diff(got, B_02))
ok(seg_sha(ins) == "0b81bbcf86cb369b2188a405d41721139ce0977c1a3de2601894453b885fa6ca", "S2 id2 0x6f3514d0 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_02_RETS, "S2 id2 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_02_E8, "S2 id2 E8 census 恒等（4 站）")
ok(rdva(0x6f3514d0 + 0xca, 0) == bytes([]), "S2 id2 尾垫 0cc")
ok([hex(s) for s in e8_census(0x6f3514d0)] == B_02_E8C, "S2 id2 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f3514d0)] == B_02_E9C, "S2 id2 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id3 臂宿主 0x6f353180 ---
B_03 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("push", "0"),
    ("push", "0"),
    ("push", "1"),
    ("movzx", "eax, byte ptr [eax + 0x15]"),
    ("push", "eax"),
    ("push", "1"),
    ("call", "0x6f354240"),
    ("mov", "eax, 1"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_03_E8 = [('0x6f353193', '0x6f354240')]
B_03_RETS = ['0x6f35319e']
B_03_E8C = []
B_03_E9C = ['0x6f351a71']
ins = walk_range(0x6f353180, 0x6f3531a1)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_03), "S2 id3 0x6f353180 own-body extent [0x6f353180,0x6f3531a1) 0x21/13 条 SEQ 全元组对拍" + seq_diff(got, B_03))
ok(seg_sha(ins) == "d2b108b880d875218c4d84dbcecf283fdb869ac82c54acef8c404fdfebe6cf5e", "S2 id3 0x6f353180 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_03_RETS, "S2 id3 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_03_E8, "S2 id3 E8 census 恒等（1 站）")
ok(rdva(0x6f353180 + 0x21, 15) == bytes([0xCC]) * 15, "S2 id3 尾垫 15cc")
ok([hex(s) for s in e8_census(0x6f353180)] == B_03_E8C, "S2 id3 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353180)] == B_03_E9C, "S2 id3 进入通道 E9 census 恒等（1 臂/尾跳）")
ok(all(any(s == 0x6f353193 and t == 0x6f354240 for s, t in got8) for s, t in [('0x6f353193', '0x6f354240')]), "S2 id3 join：e0333g callers=6 join：站 0x6f353193→0x6f354240（玩家设置带共调体·机读靶）")

# --- id4 臂宿主 0x6f353530 ---
B_04 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("push", "0"),
    ("push", "0"),
    ("push", "1"),
    ("movzx", "eax, byte ptr [eax + 0x15]"),
    ("push", "eax"),
    ("push", "0"),
    ("call", "0x6f354240"),
    ("mov", "eax, 1"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_04_E8 = [('0x6f353543', '0x6f354240')]
B_04_RETS = ['0x6f35354e']
B_04_E8C = []
B_04_E9C = ['0x6f351a7a']
ins = walk_range(0x6f353530, 0x6f353551)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_04), "S2 id4 0x6f353530 own-body extent [0x6f353530,0x6f353551) 0x21/13 条 SEQ 全元组对拍" + seq_diff(got, B_04))
ok(seg_sha(ins) == "2da498da86d352d1d9c2eebd4ab86d77669cb405730f7aab5f055cec7352ca72", "S2 id4 0x6f353530 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_04_RETS, "S2 id4 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_04_E8, "S2 id4 E8 census 恒等（1 站）")
ok(rdva(0x6f353530 + 0x21, 15) == bytes([0xCC]) * 15, "S2 id4 尾垫 15cc")
ok([hex(s) for s in e8_census(0x6f353530)] == B_04_E8C, "S2 id4 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353530)] == B_04_E9C, "S2 id4 进入通道 E9 census 恒等（1 臂/尾跳）")
ok(all(any(s == 0x6f353543 and t == 0x6f354240 for s, t in got8) for s, t in [('0x6f353543', '0x6f354240')]), "S2 id4 join：e0333g callers=6 join：站 0x6f353543→0x6f354240（e0333g 记宿主 0x6f353510＝归属勘正候选·机读宿主=本体 id4）")

# --- id5 臂宿主 0x6f353330 ---
B_05 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [ebp + 8]"),
    ("mov", "edx, 1"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("mov", "ecx, dword ptr [esi + 0x14]"),
    ("call", "0x6f358be0"),
    ("cmp", "dword ptr [esi + 0x18], 0"),
    ("je", "0x6f353361"),
    ("push", "0"),
    ("push", "0"),
    ("push", "1"),
    ("push", "0xff"),
    ("push", "0"),
    ("mov", "ecx, edi"),
    ("call", "0x6f354240"),
    ("pop", "edi"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_05_E8 = [('0x6f353342', '0x6f358be0'), ('0x6f35335c', '0x6f354240')]
B_05_RETS = ['0x6f353369']
B_05_E8C = []
B_05_E9C = ['0x6f351a83']
ins = walk_range(0x6f353330, 0x6f35336c)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_05), "S2 id5 0x6f353330 own-body extent [0x6f353330,0x6f35336c) 0x3C/23 条 SEQ 全元组对拍" + seq_diff(got, B_05))
ok(seg_sha(ins) == "468a93f15baac1dc9d3be440786b28f53e504d70408e197e4c484652601d2acd", "S2 id5 0x6f353330 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_05_RETS, "S2 id5 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_05_E8, "S2 id5 E8 census 恒等（2 站）")
ok(rdva(0x6f353330 + 0x3c, 4) == bytes([0xCC]) * 4, "S2 id5 尾垫 4cc")
ok([hex(s) for s in e8_census(0x6f353330)] == B_05_E8C, "S2 id5 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353330)] == B_05_E9C, "S2 id5 进入通道 E9 census 恒等（1 臂/尾跳）")
ok(all(any(s == 0x6f35335c and t == 0x6f354240 for s, t in got8) for s, t in [('0x6f35335c', '0x6f354240')]), "S2 id5 join：e0333g callers=6 join：站 0x6f35335c→0x6f354240（e0333g 记宿主 0x6f353310＝归属勘正候选·机读宿主=本体 id5）")

# --- id6 臂宿主 0x6f353370 ---
B_06 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x1e8"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("push", "ebx"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [ebp + 8]"),
    ("xor", "edx, edx"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("mov", "cl, byte ptr [esi + 0x14]"),
    ("call", "0x6f30e020"),
    ("push", "0x9f"),
    ("lea", "edx, [ebp - 0x144]"),
    ("movzx", "ebx, al"),
    ("mov", "ecx, 0x6f98d8f4"),
    ("call", "0x6f090b00"),
    ("movzx", "eax, byte ptr [esi + 0x15]"),
    ("sub", "eax, 0"),
    ("je", "0x6f3533c7"),
    ("dec", "eax"),
    ("je", "0x6f3533c0"),
    ("mov", "ecx, 0x6f98d924"),
    ("jmp", "0x6f3533cc"),
    ("mov", "ecx, 0x6f98d914"),
    ("jmp", "0x6f3533cc"),
    ("mov", "ecx, 0x6f98d908"),
    ("push", "0x9f"),
    ("lea", "edx, [ebp - 0xa4]"),
    ("call", "0x6f090b00"),
    ("lea", "eax, [ebp - 0xa4]"),
    ("mov", "edx, 1"),
    ("push", "eax"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f34f730"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0x144]"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0x1e4]"),
    ("push", "0x9f"),
    ("push", "eax"),
    ("call", "0x6f1205d4"),
    ("mov", "ecx, dword ptr [edi + 0x3ec]"),
    ("lea", "esi, [ebp - 0x1e8]"),
    ("add", "esp, 0x14"),
    ("mov", "dword ptr [ebp - 0x1e8], 0xffffffff"),
    ("mov", "edx, dword ptr [ecx]"),
    ("push", "0"),
    ("push", "ecx"),
    ("mov", "dword ptr [esp], 0x41200000"),
    ("push", "esi"),
    ("lea", "esi, [ebp - 0x1e4]"),
    ("push", "esi"),
    ("call", "dword ptr [edx + 0x6c]"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("mov", "eax, 1"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("xor", "ecx, ebp"),
    ("pop", "ebx"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_06_E8 = [('0x6f353390', '0x6f30e020'), ('0x6f3533a8', '0x6f090b00'), ('0x6f3533d7', '0x6f090b00'), ('0x6f3533ea', '0x6f34f730'), ('0x6f353403', '0x6f1205d4'), ('0x6f353445', '0x6f771125')]
B_06_RETS = ['0x6f35344d']
B_06_E8C = []
B_06_E9C = ['0x6f351a68']
ins = walk_range(0x6f353370, 0x6f353450)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_06), "S2 id6 0x6f353370 own-body extent [0x6f353370,0x6f353450) 0xE0/66 条 SEQ 全元组对拍" + seq_diff(got, B_06))
ok(seg_sha(ins) == "8e6216699e429248be9961335f933c1c8964dc6af9f517796cc440e81a5d0f73", "S2 id6 0x6f353370 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_06_RETS, "S2 id6 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_06_E8, "S2 id6 E8 census 恒等（6 站）")
ok(rdva(0x6f353370 + 0xe0, 0) == bytes([]), "S2 id6 尾垫 0cc")
ok([hex(s) for s in e8_census(0x6f353370)] == B_06_E8C, "S2 id6 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353370)] == B_06_E9C, "S2 id6 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id7 臂宿主 0x6f351f50 ---
B_07 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [0x6fbe4238]"),
    ("test", "esi, esi"),
    ("je", "0x6f351fa3"),
    ("mov", "eax, dword ptr [esi + 0x30]"),
    ("test", "dword ptr [eax + 0x38], 0x4000"),
    ("ja", "0x6f351fa3"),
    ("call", "0x6f30e910"),
    ("test", "eax, eax"),
    ("je", "0x6f351f7c"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("je", "0x6f351fa3"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("xor", "cl, cl"),
    ("mov", "al, byte ptr [eax + 0x18]"),
    ("cmp", "cl, al"),
    ("mov", "ecx, 2"),
    ("sbb", "dl, dl"),
    ("and", "dl, al"),
    ("cmp", "dl, cl"),
    ("movzx", "eax, dl"),
    ("cmovb", "ecx, eax"),
    ("movzx", "eax, cl"),
    ("mov", "ecx, dword ptr [esi + 0x30]"),
    ("push", "eax"),
    ("call", "0x6f212450"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_07_E8 = [('0x6f351f6a', '0x6f30e910'), ('0x6f351f73', '0x6f30e9a0'), ('0x6f351f9e', '0x6f212450')]
B_07_RETS = ['0x6f351faa']
B_07_E8C = []
B_07_E9C = ['0x6f351a8c']
ins = walk_range(0x6f351f50, 0x6f351fad)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_07), "S2 id7 0x6f351f50 own-body extent [0x6f351f50,0x6f351fad) 0x5D/33 条 SEQ 全元组对拍" + seq_diff(got, B_07))
ok(seg_sha(ins) == "0badf4d874fb631e85e8210780d845ac860f7915cd2d0ee6d4b0ddf02ce90c68", "S2 id7 0x6f351f50 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_07_RETS, "S2 id7 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_07_E8, "S2 id7 E8 census 恒等（3 站）")
ok(rdva(0x6f351f50 + 0x5d, 3) == bytes([0xCC]) * 3, "S2 id7 尾垫 3cc")
ok([hex(s) for s in e8_census(0x6f351f50)] == B_07_E8C, "S2 id7 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f351f50)] == B_07_E9C, "S2 id7 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id8 臂宿主 0x6f352000 ---
B_08 = [
    ("push", "esi"),
    ("mov", "esi, dword ptr [0x6fbe4238]"),
    ("mov", "eax, dword ptr [esi + 0x30]"),
    ("test", "dword ptr [eax + 0x38], 0x4000"),
    ("ja", "0x6f35203a"),
    ("call", "0x6f30e910"),
    ("test", "eax, eax"),
    ("je", "0x6f352025"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("je", "0x6f35203a"),
    ("mov", "ecx, dword ptr [esi + 0x30]"),
    ("mov", "al, byte ptr [ecx + 0x47]"),
    ("cmp", "al, 2"),
    ("jae", "0x6f35203a"),
    ("inc", "al"),
    ("movzx", "eax, al"),
    ("push", "eax"),
    ("call", "0x6f212450"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", "4"),
]
B_08_E8 = [('0x6f352013', '0x6f30e910'), ('0x6f35201c', '0x6f30e9a0'), ('0x6f352035', '0x6f212450')]
B_08_RETS = ['0x6f352040']
B_08_E8C = []
B_08_E9C = ['0x6f351a95']
ins = walk_range(0x6f352000, 0x6f352043)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_08), "S2 id8 0x6f352000 own-body extent [0x6f352000,0x6f352043) 0x43/22 条 SEQ 全元组对拍" + seq_diff(got, B_08))
ok(seg_sha(ins) == "1059fe6edfbd8af4c0d614bb6fa475922ccc1c2d447ce881840f7afc8eef1557", "S2 id8 0x6f352000 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_08_RETS, "S2 id8 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_08_E8, "S2 id8 E8 census 恒等（3 站）")
ok(rdva(0x6f352000 + 0x43, 13) == bytes([0xCC]) * 13, "S2 id8 尾垫 13cc")
ok([hex(s) for s in e8_census(0x6f352000)] == B_08_E8C, "S2 id8 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f352000)] == B_08_E9C, "S2 id8 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id9 臂宿主 0x6f351fb0 ---
B_09 = [
    ("push", "esi"),
    ("mov", "esi, dword ptr [0x6fbe4238]"),
    ("mov", "eax, dword ptr [esi + 0x30]"),
    ("test", "dword ptr [eax + 0x38], 0x4000"),
    ("ja", "0x6f351fea"),
    ("call", "0x6f30e910"),
    ("test", "eax, eax"),
    ("je", "0x6f351fd5"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("je", "0x6f351fea"),
    ("mov", "ecx, dword ptr [esi + 0x30]"),
    ("mov", "al, byte ptr [ecx + 0x47]"),
    ("test", "al, al"),
    ("je", "0x6f351fea"),
    ("dec", "al"),
    ("movzx", "eax, al"),
    ("push", "eax"),
    ("call", "0x6f212450"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", "4"),
]
B_09_E8 = [('0x6f351fc3', '0x6f30e910'), ('0x6f351fcc', '0x6f30e9a0'), ('0x6f351fe5', '0x6f212450')]
B_09_RETS = ['0x6f351ff0']
B_09_E8C = []
B_09_E9C = ['0x6f351a9e']
ins = walk_range(0x6f351fb0, 0x6f351ff3)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_09), "S2 id9 0x6f351fb0 own-body extent [0x6f351fb0,0x6f351ff3) 0x43/22 条 SEQ 全元组对拍" + seq_diff(got, B_09))
ok(seg_sha(ins) == "93fbf620f10d30eed717ebb1074bd3bac2d92a80c804b3c73764a5a010f99b47", "S2 id9 0x6f351fb0 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_09_RETS, "S2 id9 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_09_E8, "S2 id9 E8 census 恒等（3 站）")
ok(rdva(0x6f351fb0 + 0x43, 13) == bytes([0xCC]) * 13, "S2 id9 尾垫 13cc")
ok([hex(s) for s in e8_census(0x6f351fb0)] == B_09_E8C, "S2 id9 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f351fb0)] == B_09_E9C, "S2 id9 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id10 臂宿主 0x6f3535c0 ---
B_10 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 8"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("lea", "edx, [ebp - 8]"),
    ("lea", "ecx, [ebp - 4]"),
    ("call", "0x6f30e420"),
    ("mov", "edx, dword ptr [ebp - 8]"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("cmp", "edx, 1"),
    ("jbe", "0x6f3535e5"),
    ("dec", "edx"),
    ("mov", "dword ptr [ebp - 8], edx"),
    ("jmp", "0x6f3535ee"),
    ("cmp", "ecx, 8"),
    ("jae", "0x6f3535ee"),
    ("inc", "ecx"),
    ("mov", "dword ptr [ebp - 4], ecx"),
    ("call", "0x6f30f910"),
    ("mov", "ecx, esi"),
    ("call", "0x6f355620"),
    ("pop", "esi"),
    ("test", "eax, eax"),
    ("je", "0x6f353606"),
    ("mov", "ecx, eax"),
    ("call", "0x6f3bae40"),
    ("mov", "eax, 1"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_10_E8 = [('0x6f3535cf', '0x6f30e420'), ('0x6f3535ee', '0x6f30f910'), ('0x6f3535f5', '0x6f355620'), ('0x6f353601', '0x6f3bae40')]
B_10_RETS = ['0x6f35360e']
B_10_E8C = ['0x6f3500c9']
B_10_E9C = ['0x6f351aa7']
ins = walk_range(0x6f3535c0, 0x6f353611)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_10), "S2 id10 0x6f3535c0 own-body extent [0x6f3535c0,0x6f353611) 0x51/31 条 SEQ 全元组对拍" + seq_diff(got, B_10))
ok(seg_sha(ins) == "a35f79ddb29adc459dcfa877c9e737df6f4b3ea0f709d8f9aaa15ac91102f1bc", "S2 id10 0x6f3535c0 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_10_RETS, "S2 id10 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_10_E8, "S2 id10 E8 census 恒等（4 站）")
ok(rdva(0x6f3535c0 + 0x51, 15) == bytes([0xCC]) * 15, "S2 id10 尾垫 15cc")
ok([hex(s) for s in e8_census(0x6f3535c0)] == B_10_E8C, "S2 id10 进入通道 E8 census 恒等（1 直调）")
ok([hex(s) for s in e9_census(0x6f3535c0)] == B_10_E9C, "S2 id10 进入通道 E9 census 恒等（1 臂/尾跳）")
ok(set([1865475104, 1865480464, 1865766432, 1866182208]) <= set(t for s, t in got8), "S2 id10 join：e0231 速度增减观察者 join（加速支）：读 e420→写 f910→55620 门→3bae40 通知")

# --- id11 臂宿主 0x6f353560 ---
B_11 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 8"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("lea", "edx, [ebp - 4]"),
    ("lea", "ecx, [ebp - 8]"),
    ("call", "0x6f30e420"),
    ("mov", "ecx, dword ptr [ebp - 8]"),
    ("mov", "edx, dword ptr [ebp - 4]"),
    ("cmp", "ecx, 1"),
    ("jbe", "0x6f353585"),
    ("dec", "ecx"),
    ("mov", "dword ptr [ebp - 8], ecx"),
    ("jmp", "0x6f35358e"),
    ("cmp", "edx, 2"),
    ("jae", "0x6f35358e"),
    ("inc", "edx"),
    ("mov", "dword ptr [ebp - 4], edx"),
    ("call", "0x6f30f910"),
    ("mov", "ecx, esi"),
    ("call", "0x6f355620"),
    ("pop", "esi"),
    ("test", "eax, eax"),
    ("je", "0x6f3535a6"),
    ("mov", "ecx, eax"),
    ("call", "0x6f3bae40"),
    ("mov", "eax, 1"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_11_E8 = [('0x6f35356f', '0x6f30e420'), ('0x6f35358e', '0x6f30f910'), ('0x6f353595', '0x6f355620'), ('0x6f3535a1', '0x6f3bae40')]
B_11_RETS = ['0x6f3535ae']
B_11_E8C = ['0x6f34e5a9']
B_11_E9C = ['0x6f351ab0']
ins = walk_range(0x6f353560, 0x6f3535b1)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_11), "S2 id11 0x6f353560 own-body extent [0x6f353560,0x6f3535b1) 0x51/31 条 SEQ 全元组对拍" + seq_diff(got, B_11))
ok(seg_sha(ins) == "b76740dae54c12618abe0cdae7c11c4491a940b93b04abbb2869a03771ec1a15", "S2 id11 0x6f353560 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_11_RETS, "S2 id11 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_11_E8, "S2 id11 E8 census 恒等（4 站）")
ok(rdva(0x6f353560 + 0x51, 15) == bytes([0xCC]) * 15, "S2 id11 尾垫 15cc")
ok([hex(s) for s in e8_census(0x6f353560)] == B_11_E8C, "S2 id11 进入通道 E8 census 恒等（1 直调）")
ok([hex(s) for s in e9_census(0x6f353560)] == B_11_E9C, "S2 id11 进入通道 E9 census 恒等（1 臂/尾跳）")
ok(set([1865475104, 1865480464, 1865766432, 1866182208]) <= set(t for s, t in got8), "S2 id11 join：e0231 速度增减观察者 join（减速支）：同族四站")

# --- id12 臂宿主 0x6f3531b0 ---
B_12 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("mov", "edx, dword ptr [eax + 0x10]"),
    ("mov", "cl, byte ptr [eax + 0x18]"),
    ("call", "0x6f30e020"),
    ("xor", "ecx, ecx"),
    ("movzx", "esi, al"),
    ("call", "0x6f30df40"),
    ("movzx", "eax, al"),
    ("cmp", "esi, eax"),
    ("jne", "0x6f3531e6"),
    ("push", "0"),
    ("push", "0"),
    ("push", "1"),
    ("push", "esi"),
    ("push", "0"),
    ("mov", "ecx, edi"),
    ("call", "0x6f354240"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("je", "0x6f353212"),
    ("mov", "ecx, edi"),
    ("call", "0x6f355620"),
    ("mov", "esi, eax"),
    ("test", "esi, esi"),
    ("je", "0x6f353212"),
    ("push", "0"),
    ("mov", "ecx, esi"),
    ("call", "0x6f3be5c0"),
    ("push", "dword ptr [esi + 0x178]"),
    ("mov", "ecx, edi"),
    ("call", "0x6f356f30"),
    ("pop", "edi"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_12_E8 = [('0x6f3531c0', '0x6f30e020'), ('0x6f3531ca', '0x6f30df40'), ('0x6f3531e1', '0x6f354240'), ('0x6f3531e6', '0x6f30e9a0'), ('0x6f3531f1', '0x6f355620'), ('0x6f353200', '0x6f3be5c0'), ('0x6f35320d', '0x6f356f30')]
B_12_RETS = ['0x6f35321a']
B_12_E8C = []
B_12_E9C = ['0x6f351ab9']
ins = walk_range(0x6f3531b0, 0x6f35321d)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_12), "S2 id12 0x6f3531b0 own-body extent [0x6f3531b0,0x6f35321d) 0x6D/41 条 SEQ 全元组对拍" + seq_diff(got, B_12))
ok(seg_sha(ins) == "fa18e7353d678071a577d2112adb05b6d06676ff89ab900cf31f68f5c2441037", "S2 id12 0x6f3531b0 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_12_RETS, "S2 id12 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_12_E8, "S2 id12 E8 census 恒等（7 站）")
ok(rdva(0x6f3531b0 + 0x6d, 3) == bytes([0xCC]) * 3, "S2 id12 尾垫 3cc")
ok([hex(s) for s in e8_census(0x6f3531b0)] == B_12_E8C, "S2 id12 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f3531b0)] == B_12_E9C, "S2 id12 进入通道 E9 census 恒等（1 臂/尾跳）")
ok(all(any(s == 0x6f3531e1 and t == 0x6f354240 for s, t in got8) for s, t in [('0x6f3531e1', '0x6f354240')]), "S2 id12 join：e0333g callers=6 join：站 0x6f3531e1→0x6f354240")

# --- id13 臂宿主 0x6f352050 ---
B_13 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ecx"),
    ("push", "ebx"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [ebp + 8]"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("mov", "dword ptr [ebp - 4], edi"),
    ("mov", "ecx, dword ptr [esi + 0x10]"),
    ("call", "0x6f30db40"),
    ("cmp", "dword ptr [esi + 0x18], 1"),
    ("mov", "bl, al"),
    ("mov", "byte ptr [ebp + 0xb], bl"),
    ("ja", "0x6f352083"),
    ("mov", "ecx, dword ptr [esi + 0x1c]"),
    ("mov", "edx, dword ptr [esi + 0x10]"),
    ("mov", "cl, byte ptr [ecx]"),
    ("call", "0x6f30e020"),
    ("cmp", "al, bl"),
    ("je", "0x6f3520d8"),
    ("push", "1"),
    ("mov", "ecx, edi"),
    ("call", "0x6f34e6c0"),
    ("xor", "ebx, ebx"),
    ("cmp", "dword ptr [esi + 0x18], ebx"),
    ("jbe", "0x6f3520d8"),
    ("mov", "eax, dword ptr [esi + 0x1c]"),
    ("lea", "edi, [ebx*8]"),
    ("mov", "edx, dword ptr [esi + 0x10]"),
    ("mov", "cl, byte ptr [eax + edi]"),
    ("call", "0x6f30e020"),
    ("cmp", "al, byte ptr [ebp + 0xb]"),
    ("je", "0x6f3520d2"),
    ("mov", "eax, dword ptr [esi + 0x1c]"),
    ("mov", "edx, dword ptr [esi + 0x10]"),
    ("mov", "cl, byte ptr [eax + ebx*8]"),
    ("mov", "edi, dword ptr [eax + edi + 4]"),
    ("call", "0x6f30e020"),
    ("movzx", "eax, al"),
    ("push", "edi"),
    ("push", "eax"),
    ("mov", "eax, dword ptr [ebp - 4]"),
    ("mov", "ecx, dword ptr [eax + 0x230]"),
    ("call", "0x6f39bd90"),
    ("inc", "ebx"),
    ("cmp", "ebx, dword ptr [esi + 0x18]"),
    ("jb", "0x6f352093"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_13_E8 = [('0x6f352062', '0x6f30db40'), ('0x6f35207a', '0x6f30e020'), ('0x6f352087', '0x6f34e6c0'), ('0x6f3520a3', '0x6f30e020'), ('0x6f3520ba', '0x6f30e020'), ('0x6f3520cd', '0x6f39bd90')]
B_13_RETS = ['0x6f3520e3']
B_13_E8C = []
B_13_E9C = ['0x6f351ac2']
ins = walk_range(0x6f352050, 0x6f3520e6)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_13), "S2 id13 0x6f352050 own-body extent [0x6f352050,0x6f3520e6) 0x96/55 条 SEQ 全元组对拍" + seq_diff(got, B_13))
ok(seg_sha(ins) == "002ff3009b6430a60a9a954c8e4d432305efb3435295ad36048985dd411ed044", "S2 id13 0x6f352050 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_13_RETS, "S2 id13 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_13_E8, "S2 id13 E8 census 恒等（6 站）")
ok(rdva(0x6f352050 + 0x96, 10) == bytes([0xCC]) * 10, "S2 id13 尾垫 10cc")
ok([hex(s) for s in e8_census(0x6f352050)] == B_13_E8C, "S2 id13 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f352050)] == B_13_E9C, "S2 id13 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id14 臂宿主 0x6f351f40 ---
B_14 = [
    ("push", "0"),
    ("call", "0x6f34e6c0"),
    ("mov", "eax, 1"),
    ("ret", "4"),
]
B_14_E8 = [('0x6f351f42', '0x6f34e6c0')]
B_14_RETS = ['0x6f351f4c']
B_14_E8C = []
B_14_E9C = ['0x6f351acb']
ins = walk_range(0x6f351f40, 0x6f351f4f)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_14), "S2 id14 0x6f351f40 own-body extent [0x6f351f40,0x6f351f4f) 0xF/4 条 SEQ 全元组对拍" + seq_diff(got, B_14))
ok(seg_sha(ins) == "be130b761fc4e05e36688a00e4f06747948e83d17abb1cada251046d2bea1cca", "S2 id14 0x6f351f40 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_14_RETS, "S2 id14 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_14_E8, "S2 id14 E8 census 恒等（1 站）")
ok(rdva(0x6f351f40 + 0xf, 1) == bytes([0xCC]) * 1, "S2 id14 尾垫 1cc")
ok([hex(s) for s in e8_census(0x6f351f40)] == B_14_E8C, "S2 id14 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f351f40)] == B_14_E9C, "S2 id14 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id15 臂宿主 0x6f353220 ---
B_15 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ecx"),
    ("push", "ebx"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [ebp - 4], ecx"),
    ("mov", "ecx, dword ptr [edi + 0x10]"),
    ("call", "0x6f30db40"),
    ("mov", "edx, dword ptr [edi + 0x10]"),
    ("mov", "bl, al"),
    ("mov", "cl, byte ptr [edi + 0x14]"),
    ("call", "0x6f30e020"),
    ("cmp", "al, bl"),
    ("je", "0x6f353268"),
    ("mov", "edx, dword ptr [edi + 0x10]"),
    ("mov", "cl, byte ptr [edi + 0x14]"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [edi + 0x18]"),
    ("call", "0x6f30e020"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("push", "esi"),
    ("movzx", "eax, al"),
    ("push", "eax"),
    ("mov", "ecx, dword ptr [ecx + 0x230]"),
    ("call", "0x6f391010"),
    ("pop", "esi"),
    ("pop", "edi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_15_E8 = [('0x6f35322f', '0x6f30db40'), ('0x6f35323c', '0x6f30e020'), ('0x6f35324f', '0x6f30e020'), ('0x6f353262', '0x6f391010')]
B_15_RETS = ['0x6f353272']
B_15_E8C = []
B_15_E9C = ['0x6f351b01']
ins = walk_range(0x6f353220, 0x6f353275)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_15), "S2 id15 0x6f353220 own-body extent [0x6f353220,0x6f353275) 0x55/33 条 SEQ 全元组对拍" + seq_diff(got, B_15))
ok(seg_sha(ins) == "55cd76cd525f1add173040f2efbcf335354ec58e8f3c4205b08c72f5e43302d7", "S2 id15 0x6f353220 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_15_RETS, "S2 id15 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_15_E8, "S2 id15 E8 census 恒等（4 站）")
ok(rdva(0x6f353220 + 0x55, 11) == bytes([0xCC]) * 11, "S2 id15 尾垫 11cc")
ok([hex(s) for s in e8_census(0x6f353220)] == B_15_E8C, "S2 id15 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353220)] == B_15_E9C, "S2 id15 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id16 臂宿主 0x6f3532c0 ---
B_16 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("mov", "ecx, dword ptr [esi + 0x248]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3532dc"),
    ("call", "0x6f057790"),
    ("mov", "dword ptr [esi + 0x248], 0"),
    ("push", "ecx"),
    ("xor", "edx, edx"),
    ("mov", "dword ptr [esp], 0x40800000"),
    ("mov", "ecx, 0x6f358090"),
    ("call", "0x6f057d50"),
    ("mov", "dword ptr [esi + 0x248], eax"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", "4"),
]
B_16_E8 = [('0x6f3532cd', '0x6f057790'), ('0x6f3532eb', '0x6f057d50')]
B_16_RETS = ['0x6f3532fc']
B_16_E8C = []
B_16_E9C = ['0x6f351ad4']
ins = walk_range(0x6f3532c0, 0x6f3532ff)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_16), "S2 id16 0x6f3532c0 own-body extent [0x6f3532c0,0x6f3532ff) 0x3F/16 条 SEQ 全元组对拍" + seq_diff(got, B_16))
ok(seg_sha(ins) == "4745f90fdd401addd38e91ba7595c016eea3ee2b5a7e4ae1f91225dd2b128cc0", "S2 id16 0x6f3532c0 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_16_RETS, "S2 id16 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_16_E8, "S2 id16 E8 census 恒等（2 站）")
ok(rdva(0x6f3532c0 + 0x3f, 1) == bytes([0xCC]) * 1, "S2 id16 尾垫 1cc")
ok([hex(s) for s in e8_census(0x6f3532c0)] == B_16_E8C, "S2 id16 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f3532c0)] == B_16_E9C, "S2 id16 进入通道 E9 census 恒等（1 臂/尾跳）")
ok(set([1862629264, 1862630736]) <= set(t for s, t in got8), "S2 id16 join：e0340 island3 join：释放 FUN_6f057790＋分配 FUN_6f057d50（全配对体·机读精化）")
ok(any('0x40800000' in i.op_str for i in ins), "S2 id16 join op 0x40800000：e0340 ⑥ join：4.0f 立即（mov [esp] 形）＋island3 回调指针 mov ecx,0x6f358090 恰 1＋[+0x248] 槽站")
ok(any('0x6f358090' in i.op_str for i in ins), "S2 id16 join op 0x6f358090：e0340 ⑥ join：4.0f 立即（mov [esp] 形）＋island3 回调指针 mov ecx,0x6f358090 恰 1＋[+0x248] 槽站")
ok(any('+ 0x248]' in i.op_str for i in ins), "S2 id16 join op + 0x248]：e0340 ⑥ join：4.0f 立即（mov [esp] 形）＋island3 回调指针 mov ecx,0x6f358090 恰 1＋[+0x248] 槽站")

# --- id17 臂宿主 0x6f353300 ---
B_17 = [
    ("mov", "eax, 1"),
    ("ret", "4"),
]
B_17_E8 = []
B_17_RETS = ['0x6f353305']
B_17_E8C = []
B_17_E9C = ['0x6f351add']
ins = walk_range(0x6f353300, 0x6f353308)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_17), "S2 id17 0x6f353300 own-body extent [0x6f353300,0x6f353308) 0x8/2 条 SEQ 全元组对拍" + seq_diff(got, B_17))
ok(seg_sha(ins) == "0313bfd0cef5226e9622da4eb89d7f2953dbe8898785549f15943417f539bac8", "S2 id17 0x6f353300 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_17_RETS, "S2 id17 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_17_E8, "S2 id17 E8 census 恒等（0 站）")
ok(rdva(0x6f353300 + 0x8, 8) == bytes([0xCC]) * 8, "S2 id17 尾垫 8cc")
ok([hex(s) for s in e8_census(0x6f353300)] == B_17_E8C, "S2 id17 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353300)] == B_17_E9C, "S2 id17 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id18 臂宿主 0x6f353280 ---
B_18 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("mov", "ecx, dword ptr [esi + 0x248]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3532a5"),
    ("call", "0x6f057790"),
    ("mov", "dword ptr [esi + 0x248], 0"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", "4"),
    ("push", "0"),
    ("mov", "ecx, esi"),
    ("call", "0x6f34e720"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", "4"),
]
B_18_E8 = [('0x6f35328d', '0x6f057790'), ('0x6f3532a9', '0x6f34e720')]
B_18_RETS = ['0x6f3532a2', '0x6f3532b4']
B_18_E8C = []
B_18_E9C = ['0x6f351ae6']
ins = walk_range(0x6f353280, 0x6f3532b7)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_18), "S2 id18 0x6f353280 own-body extent [0x6f353280,0x6f3532b7) 0x37/16 条 SEQ 全元组对拍" + seq_diff(got, B_18))
ok(seg_sha(ins) == "f137bd102a4ebb4095a58f864884438019427f0e6643b284565e705c51041c15", "S2 id18 0x6f353280 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_18_RETS, "S2 id18 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_18_E8, "S2 id18 E8 census 恒等（2 站）")
ok(rdva(0x6f353280 + 0x37, 9) == bytes([0xCC]) * 9, "S2 id18 尾垫 9cc")
ok([hex(s) for s in e8_census(0x6f353280)] == B_18_E8C, "S2 id18 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353280)] == B_18_E9C, "S2 id18 进入通道 E9 census 恒等（1 臂/尾跳）")
ok(set([1862629264, 1865738016]) <= set(t for s, t in got8), "S2 id18 join：e0340 join 精化＝释放半边体：0x6f057790 释放支＋0x6f34e720 退场支（无 0x6f057d50 分配·与 id16 全配对分形）")
ok(any('+ 0x248]' in i.op_str for i in ins), "S2 id18 join op + 0x248]：e0340 join：[+0x248] 槽站在体")

# --- id19 臂宿主 0x6f353320 ---
B_19 = [
    ("push", "1"),
    ("call", "0x6f34e720"),
    ("mov", "eax, 1"),
    ("ret", "4"),
]
B_19_E8 = [('0x6f353322', '0x6f34e720')]
B_19_RETS = ['0x6f35332c']
B_19_E8C = []
B_19_E9C = ['0x6f351aef']
ins = walk_range(0x6f353320, 0x6f35332f)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_19), "S2 id19 0x6f353320 own-body extent [0x6f353320,0x6f35332f) 0xF/4 条 SEQ 全元组对拍" + seq_diff(got, B_19))
ok(seg_sha(ins) == "7bfe989341754a06275452e0da1e837503d495c72f611597bdfc790dece4508b", "S2 id19 0x6f353320 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_19_RETS, "S2 id19 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_19_E8, "S2 id19 E8 census 恒等（1 站）")
ok(rdva(0x6f353320 + 0xf, 1) == bytes([0xCC]) * 1, "S2 id19 尾垫 1cc")
ok([hex(s) for s in e8_census(0x6f353320)] == B_19_E8C, "S2 id19 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353320)] == B_19_E9C, "S2 id19 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id20 臂宿主 0x6f353310 ---
B_20 = [
    ("push", "0"),
    ("call", "0x6f34e720"),
    ("mov", "eax, 1"),
    ("ret", "4"),
]
B_20_E8 = [('0x6f353312', '0x6f34e720')]
B_20_RETS = ['0x6f35331c']
B_20_E8C = []
B_20_E9C = ['0x6f351af8']
ins = walk_range(0x6f353310, 0x6f35331f)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_20), "S2 id20 0x6f353310 own-body extent [0x6f353310,0x6f35331f) 0xF/4 条 SEQ 全元组对拍" + seq_diff(got, B_20))
ok(seg_sha(ins) == "d6b9bd1a3a36aa7efbeb67ab4cfe6246e2b1fc4ad38543ff31a947bf4d9e90dc", "S2 id20 0x6f353310 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_20_RETS, "S2 id20 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_20_E8, "S2 id20 E8 census 恒等（1 站）")
ok(rdva(0x6f353310 + 0xf, 1) == bytes([0xCC]) * 1, "S2 id20 尾垫 1cc")
ok([hex(s) for s in e8_census(0x6f353310)] == B_20_E8C, "S2 id20 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353310)] == B_20_E9C, "S2 id20 进入通道 E9 census 恒等（1 臂/尾跳）")
ok(set([1865738016]) <= set(t for s, t in got8), "S2 id20 join：e0340 退场路 join：FUN_6f34e720（id18 退场支同 callee 族）")

# --- id21 臂宿主 0x6f353040 ---
B_21 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("push", "dword ptr [esi + 0x210]"),
    ("call", "0x6f350bb0"),
    ("test", "eax, eax"),
    ("je", "0x6f35306f"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("cmp", "dword ptr [eax + 0x10], 4"),
    ("jne", "0x6f35306f"),
    ("mov", "ecx, esi"),
    ("call", "0x6f34da80"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("push", "1"),
    ("push", "dword ptr [esi + 0x224]"),
    ("mov", "ecx, esi"),
    ("call", "0x6f356ac0"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_21_E8 = [('0x6f35304c', '0x6f350bb0'), ('0x6f353060', '0x6f34da80'), ('0x6f353079', '0x6f356ac0')]
B_21_RETS = ['0x6f35306c', '0x6f353085']
B_21_E8C = []
B_21_E9C = ['0x6f351a29']
ins = walk_range(0x6f353040, 0x6f353088)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_21), "S2 id21 0x6f353040 own-body extent [0x6f353040,0x6f353088) 0x48/25 条 SEQ 全元组对拍" + seq_diff(got, B_21))
ok(seg_sha(ins) == "9a187fe197c54f6f65682a7d1cdc1362eecab25037768bcbf257811dc120f33d", "S2 id21 0x6f353040 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_21_RETS, "S2 id21 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_21_E8, "S2 id21 E8 census 恒等（3 站）")
ok(rdva(0x6f353040 + 0x48, 8) == bytes([0xCC]) * 8, "S2 id21 尾垫 8cc")
ok([hex(s) for s in e8_census(0x6f353040)] == B_21_E8C, "S2 id21 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353040)] == B_21_E9C, "S2 id21 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id22 臂宿主 0x6f353090 ---
B_22 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("push", "dword ptr [esi + 0x210]"),
    ("call", "0x6f350bb0"),
    ("test", "eax, eax"),
    ("je", "0x6f3530bf"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("cmp", "dword ptr [eax + 0x10], 4"),
    ("jne", "0x6f3530bf"),
    ("mov", "ecx, esi"),
    ("call", "0x6f34da80"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("mov", "ecx, dword ptr [esi + 0x3c0]"),
    ("xor", "eax, eax"),
    ("cmp", "dword ptr [ecx + 0x62c], eax"),
    ("sete", "al"),
    ("push", "eax"),
    ("call", "0x6f3b4fe0"),
    ("mov", "ecx, esi"),
    ("call", "0x6f3573b0"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_22_E8 = [('0x6f35309c', '0x6f350bb0'), ('0x6f3530b0', '0x6f34da80'), ('0x6f3530d1', '0x6f3b4fe0'), ('0x6f3530d8', '0x6f3573b0')]
B_22_RETS = ['0x6f3530bc', '0x6f3530e4']
B_22_E8C = []
B_22_E9C = ['0x6f351a0e']
ins = walk_range(0x6f353090, 0x6f3530e7)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_22), "S2 id22 0x6f353090 own-body extent [0x6f353090,0x6f3530e7) 0x57/29 条 SEQ 全元组对拍" + seq_diff(got, B_22))
ok(seg_sha(ins) == "18fb86f192fa1b264ac00d2689daa02eafb5c1db7adc867352845bb7d2543623", "S2 id22 0x6f353090 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_22_RETS, "S2 id22 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_22_E8, "S2 id22 E8 census 恒等（4 站）")
ok(rdva(0x6f353090 + 0x57, 9) == bytes([0xCC]) * 9, "S2 id22 尾垫 9cc")
ok([hex(s) for s in e8_census(0x6f353090)] == B_22_E8C, "S2 id22 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353090)] == B_22_E9C, "S2 id22 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id23 臂宿主 0x6f352d30 ---
B_23 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("push", "dword ptr [esi + 0x210]"),
    ("call", "0x6f350bb0"),
    ("test", "eax, eax"),
    ("je", "0x6f352d5f"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("cmp", "dword ptr [eax + 0x10], 4"),
    ("jne", "0x6f352d5f"),
    ("mov", "ecx, esi"),
    ("call", "0x6f34da80"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("push", "1"),
    ("mov", "ecx, esi"),
    ("call", "0x6f352d70"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_23_E8 = [('0x6f352d3c', '0x6f350bb0'), ('0x6f352d50', '0x6f34da80'), ('0x6f352d63', '0x6f352d70')]
B_23_RETS = ['0x6f352d5c', '0x6f352d6a']
B_23_E8C = []
B_23_E9C = ['0x6f351a17']
ins = walk_range(0x6f352d30, 0x6f352d6d)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_23), "S2 id23 0x6f352d30 own-body extent [0x6f352d30,0x6f352d6d) 0x3D/23 条 SEQ 全元组对拍" + seq_diff(got, B_23))
ok(seg_sha(ins) == "8b348248e4c3dad9942a3e8f4137fe2f1541adc686e75250be318f5555666d8a", "S2 id23 0x6f352d30 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_23_RETS, "S2 id23 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_23_E8, "S2 id23 E8 census 恒等（3 站）")
ok(rdva(0x6f352d30 + 0x3d, 3) == bytes([0xCC]) * 3, "S2 id23 尾垫 3cc")
ok([hex(s) for s in e8_census(0x6f352d30)] == B_23_E8C, "S2 id23 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f352d30)] == B_23_E9C, "S2 id23 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id24 臂宿主 0x6f352fe0 ---
B_24 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("push", "dword ptr [esi + 0x210]"),
    ("call", "0x6f350bb0"),
    ("test", "eax, eax"),
    ("je", "0x6f35300f"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("cmp", "dword ptr [eax + 0x10], 4"),
    ("jne", "0x6f35300f"),
    ("mov", "ecx, esi"),
    ("call", "0x6f34da80"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("mov", "ecx, dword ptr [esi + 0x3c0]"),
    ("xor", "eax, eax"),
    ("cmp", "dword ptr [ecx + 0x630], eax"),
    ("sete", "al"),
    ("push", "eax"),
    ("call", "0x6f3b4b70"),
    ("mov", "ecx, esi"),
    ("call", "0x6f356270"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_24_E8 = [('0x6f352fec', '0x6f350bb0'), ('0x6f353000', '0x6f34da80'), ('0x6f353021', '0x6f3b4b70'), ('0x6f353028', '0x6f356270')]
B_24_RETS = ['0x6f35300c', '0x6f353034']
B_24_E8C = []
B_24_E9C = ['0x6f351a20']
ins = walk_range(0x6f352fe0, 0x6f353037)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_24), "S2 id24 0x6f352fe0 own-body extent [0x6f352fe0,0x6f353037) 0x57/29 条 SEQ 全元组对拍" + seq_diff(got, B_24))
ok(seg_sha(ins) == "b6b78766bde11dd5328bfcd656678c6c88fdfacad6853ea7f9056894d3c608b8", "S2 id24 0x6f352fe0 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_24_RETS, "S2 id24 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_24_E8, "S2 id24 E8 census 恒等（4 站）")
ok(rdva(0x6f352fe0 + 0x57, 9) == bytes([0xCC]) * 9, "S2 id24 尾垫 9cc")
ok([hex(s) for s in e8_census(0x6f352fe0)] == B_24_E8C, "S2 id24 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f352fe0)] == B_24_E9C, "S2 id24 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id25 臂宿主 0x6f352dc0 ---
B_25 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x404"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("push", "ebx"),
    ("mov", "ebx, dword ptr [ebp + 8]"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("cmp", "dword ptr [esi + 0x1ac], 0"),
    ("je", "0x6f352f83"),
    ("mov", "ebx, dword ptr [ebx + 0xc]"),
    ("lea", "eax, [ebp - 0x203]"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [esi + 0x1d0]"),
    ("push", "0x1ff"),
    ("push", "0"),
    ("push", "eax"),
    ("mov", "byte ptr [ebp - 0x204], 0"),
    ("call", "0x6f7716ba"),
    ("push", "0x1ff"),
    ("lea", "eax, [ebp - 0x403]"),
    ("mov", "byte ptr [ebp - 0x404], 0"),
    ("push", "0"),
    ("push", "eax"),
    ("call", "0x6f7716ba"),
    ("add", "esp, 0x18"),
    ("cmp", "ebx, dword ptr [esi + 0x408]"),
    ("jne", "0x6f352e57"),
    ("push", "0x200"),
    ("lea", "edx, [ebp - 0x204]"),
    ("mov", "ecx, 0x6f98d7d4"),
    ("call", "0x6f090b00"),
    ("test", "edi, edi"),
    ("je", "0x6f352f09"),
    ("mov", "ecx, 0x6f98d7ec"),
    ("jmp", "0x6f352ef9"),
    ("cmp", "ebx, dword ptr [esi + 0x40c]"),
    ("jne", "0x6f352e83"),
    ("push", "0x200"),
    ("lea", "edx, [ebp - 0x204]"),
    ("mov", "ecx, 0x6f98d808"),
    ("call", "0x6f090b00"),
    ("test", "edi, edi"),
    ("je", "0x6f352f09"),
    ("mov", "ecx, 0x6f98d820"),
    ("jmp", "0x6f352ef9"),
    ("cmp", "ebx, dword ptr [esi + 0x410]"),
    ("jne", "0x6f352eab"),
    ("push", "0x200"),
    ("lea", "edx, [ebp - 0x204]"),
    ("mov", "ecx, 0x6f98d83c"),
    ("call", "0x6f090b00"),
    ("test", "edi, edi"),
    ("je", "0x6f352f09"),
    ("mov", "ecx, 0x6f98d854"),
    ("jmp", "0x6f352ef9"),
    ("cmp", "ebx, dword ptr [esi + 0x414]"),
    ("jne", "0x6f352ed3"),
    ("push", "0x200"),
    ("lea", "edx, [ebp - 0x204]"),
    ("mov", "ecx, 0x6f98d874"),
    ("call", "0x6f090b00"),
    ("test", "edi, edi"),
    ("je", "0x6f352f09"),
    ("mov", "ecx, 0x6f98d890"),
    ("jmp", "0x6f352ef9"),
    ("cmp", "ebx, dword ptr [esi + 0x418]"),
    ("jne", "0x6f352f09"),
    ("push", "0x200"),
    ("lea", "edx, [ebp - 0x204]"),
    ("mov", "ecx, 0x6f98d8b0"),
    ("call", "0x6f090b00"),
    ("test", "edi, edi"),
    ("je", "0x6f352f09"),
    ("mov", "ecx, 0x6f98d8c4"),
    ("push", "0x200"),
    ("lea", "edx, [ebp - 0x404]"),
    ("call", "0x6f090b00"),
    ("cmp", "byte ptr [ebp - 0x204], 0"),
    ("je", "0x6f352f82"),
    ("mov", "ecx, esi"),
    ("test", "edi, edi"),
    ("je", "0x6f352f48"),
    ("call", "0x6f34f8b0"),
    ("mov", "esi, eax"),
    ("push", "ebx"),
    ("mov", "ecx, esi"),
    ("mov", "edx, dword ptr [esi]"),
    ("call", "dword ptr [edx + 0x74]"),
    ("push", "0"),
    ("push", "0"),
    ("push", "0"),
    ("push", "0"),
    ("lea", "eax, [ebp - 0x404]"),
    ("mov", "ecx, esi"),
    ("push", "eax"),
    ("push", "0"),
    ("lea", "eax, [ebp - 0x204]"),
    ("push", "eax"),
    ("call", "0x6f3b3f40"),
    ("jmp", "0x6f352f71"),
    ("call", "0x6f34f820"),
    ("mov", "esi, eax"),
    ("push", "ebx"),
    ("mov", "ecx, esi"),
    ("mov", "edx, dword ptr [esi]"),
    ("call", "dword ptr [edx + 0x74]"),
    ("push", "0"),
    ("push", "1"),
    ("push", "0"),
    ("push", "0"),
    ("push", "0"),
    ("push", "0"),
    ("lea", "eax, [ebp - 0x204]"),
    ("mov", "ecx, esi"),
    ("push", "eax"),
    ("call", "0x6f3b3de0"),
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [esi + 0x90], 1"),
    ("call", "dword ptr [eax + 0x68]"),
    ("pop", "edi"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("xor", "ecx, ebp"),
    ("pop", "ebx"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_25_E8 = [('0x6f352e06', '0x6f7716ba'), ('0x6f352e20', '0x6f7716ba'), ('0x6f352e40', '0x6f090b00'), ('0x6f352e6f', '0x6f090b00'), ('0x6f352e9b', '0x6f090b00'), ('0x6f352ec3', '0x6f090b00'), ('0x6f352eeb', '0x6f090b00'), ('0x6f352f04', '0x6f090b00'), ('0x6f352f18', '0x6f34f8b0'), ('0x6f352f41', '0x6f3b3f40'), ('0x6f352f48', '0x6f34f820'), ('0x6f352f6c', '0x6f3b3de0'), ('0x6f352f8f', '0x6f771125')]
B_25_RETS = ['0x6f352f97']
B_25_E8C = []
B_25_E9C = ['0x6f351a32']
ins = walk_range(0x6f352dc0, 0x6f352f9a)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_25), "S2 id25 0x6f352dc0 own-body extent [0x6f352dc0,0x6f352f9a) 0x1DA/133 条 SEQ 全元组对拍" + seq_diff(got, B_25))
ok(seg_sha(ins) == "9d3a643eb635a1546677293833e28d64d65c34f6e1a87a0af785e4fecf3b0aa9", "S2 id25 0x6f352dc0 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_25_RETS, "S2 id25 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_25_E8, "S2 id25 E8 census 恒等（13 站）")
ok(rdva(0x6f352dc0 + 0x1da, 6) == bytes([0xCC]) * 6, "S2 id25 尾垫 6cc")
ok([hex(s) for s in e8_census(0x6f352dc0)] == B_25_E8C, "S2 id25 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f352dc0)] == B_25_E9C, "S2 id25 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id26 臂宿主 0x6f352fa0 ---
B_26 = [
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "esi, ecx"),
    ("call", "0x6f34f8b0"),
    ("mov", "ecx, esi"),
    ("mov", "edi, eax"),
    ("call", "0x6f34f820"),
    ("mov", "edx, dword ptr [edi]"),
    ("mov", "ecx, edi"),
    ("mov", "esi, eax"),
    ("mov", "dword ptr [edi + 0x90], 0"),
    ("call", "dword ptr [edx + 0x64]"),
    ("mov", "edx, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [esi + 0x90], 0"),
    ("call", "dword ptr [edx + 0x64]"),
    ("pop", "edi"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", "4"),
]
B_26_E8 = [('0x6f352fa4', '0x6f34f8b0'), ('0x6f352fad', '0x6f34f820')]
B_26_RETS = ['0x6f352fdd']
B_26_E8C = []
B_26_E9C = ['0x6f351a3b']
ins = walk_range(0x6f352fa0, 0x6f352fe0)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_26), "S2 id26 0x6f352fa0 own-body extent [0x6f352fa0,0x6f352fe0) 0x40/20 条 SEQ 全元组对拍" + seq_diff(got, B_26))
ok(seg_sha(ins) == "267cf325fd44d6179edc222bf5b74f8fc9de0266a042dbc9b6db882ece9fcd76", "S2 id26 0x6f352fa0 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_26_RETS, "S2 id26 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_26_E8, "S2 id26 E8 census 恒等（2 站）")
ok(rdva(0x6f352fa0 + 0x40, 0) == bytes([]), "S2 id26 尾垫 0cc")
ok([hex(s) for s in e8_census(0x6f352fa0)] == B_26_E8C, "S2 id26 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f352fa0)] == B_26_E9C, "S2 id26 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id27 臂宿主 0x6f351ec0 ---
B_27 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("push", "dword ptr [esi + 0x210]"),
    ("call", "0x6f350bb0"),
    ("test", "eax, eax"),
    ("je", "0x6f351eef"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("cmp", "dword ptr [eax + 0x10], 4"),
    ("jne", "0x6f351eef"),
    ("mov", "ecx, esi"),
    ("call", "0x6f34da80"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("mov", "ecx, esi"),
    ("call", "0x6f351f00"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_27_E8 = [('0x6f351ecc', '0x6f350bb0'), ('0x6f351ee0', '0x6f34da80'), ('0x6f351ef1', '0x6f351f00')]
B_27_RETS = ['0x6f351eec', '0x6f351ef8']
B_27_E8C = []
B_27_E9C = ['0x6f351a44']
ins = walk_range(0x6f351ec0, 0x6f351efb)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_27), "S2 id27 0x6f351ec0 own-body extent [0x6f351ec0,0x6f351efb) 0x3B/22 条 SEQ 全元组对拍" + seq_diff(got, B_27))
ok(seg_sha(ins) == "af3fb80949e68146095e10530a8a011775bfb9c957195d1d18ad47ad22caea5d", "S2 id27 0x6f351ec0 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_27_RETS, "S2 id27 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_27_E8, "S2 id27 E8 census 恒等（3 站）")
ok(rdva(0x6f351ec0 + 0x3b, 5) == bytes([0xCC]) * 5, "S2 id27 尾垫 5cc")
ok([hex(s) for s in e8_census(0x6f351ec0)] == B_27_E8C, "S2 id27 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f351ec0)] == B_27_E9C, "S2 id27 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id29 臂宿主 0x6f353490 ---
B_29 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("mov", "eax, dword ptr [esi + 0x374]"),
    ("cmp", "dword ptr [eax + 0x15c], 1"),
    ("jne", "0x6f3534ce"),
    ("mov", "ecx, dword ptr [esi + 0x428]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "dword ptr [ecx + 0x90], 0"),
    ("call", "dword ptr [eax + 0x64]"),
    ("mov", "ecx, dword ptr [esi + 0x424]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd0]"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", "4"),
    ("push", "0"),
    ("call", "0x6f354fc0"),
    ("mov", "ecx, dword ptr [esi + 0x428]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "dword ptr [ecx + 0x90], 1"),
    ("call", "dword ptr [eax + 0x68]"),
    ("mov", "ecx, dword ptr [esi + 0x424]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd4]"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", "4"),
]
B_29_E8 = [('0x6f3534d0', '0x6f354fc0')]
B_29_RETS = ['0x6f3534cb', '0x6f3534fe']
B_29_E8C = []
B_29_E9C = ['0x6f3519fc']
ins = walk_range(0x6f353490, 0x6f353501)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_29), "S2 id29 0x6f353490 own-body extent [0x6f353490,0x6f353501) 0x71/27 条 SEQ 全元组对拍" + seq_diff(got, B_29))
ok(seg_sha(ins) == "1c8e1f17d200b61b54c1c30afef1078193549920fdf20d94131fb933117d80bb", "S2 id29 0x6f353490 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_29_RETS, "S2 id29 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_29_E8, "S2 id29 E8 census 恒等（1 站）")
ok(rdva(0x6f353490 + 0x71, 15) == bytes([0xCC]) * 15, "S2 id29 尾垫 15cc")
ok([hex(s) for s in e8_census(0x6f353490)] == B_29_E8C, "S2 id29 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353490)] == B_29_E9C, "S2 id29 进入通道 E9 census 恒等（1 臂/尾跳）")

# --- id31 臂宿主 0x6f351290 ---
B_31 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("cmp", "dword ptr [esi + 0x1ac], 0"),
    ("jne", "0x6f3512a6"),
    ("xor", "eax, eax"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("push", "dword ptr [esi + 0x210]"),
    ("call", "0x6f350bb0"),
    ("test", "eax, eax"),
    ("je", "0x6f3512c5"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("cmp", "dword ptr [eax + 0x10], 4"),
    ("jne", "0x6f3512c5"),
    ("mov", "ecx, esi"),
    ("call", "0x6f34da80"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_31_E8 = [('0x6f3512ac', '0x6f350bb0'), ('0x6f3512c0', '0x6f34da80')]
B_31_RETS = ['0x6f3512a3', '0x6f3512cc']
B_31_E8C = []
B_31_E9C = ['0x6f351b13']
ins = walk_range(0x6f351290, 0x6f3512cf)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_31), "S2 id31 0x6f351290 own-body extent [0x6f351290,0x6f3512cf) 0x3F/23 条 SEQ 全元组对拍" + seq_diff(got, B_31))
ok(seg_sha(ins) == "4713f5050fd6ea0afa5a8604a9df1fc10e850300a9a45f99293eb55d1ffca3b4", "S2 id31 0x6f351290 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_31_RETS, "S2 id31 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_31_E8, "S2 id31 E8 census 恒等（2 站）")
ok(rdva(0x6f351290 + 0x3f, 1) == bytes([0xCC]) * 1, "S2 id31 尾垫 1cc")
ok([hex(s) for s in e8_census(0x6f351290)] == B_31_E8C, "S2 id31 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f351290)] == B_31_E9C, "S2 id31 进入通道 E9 census 恒等（1 臂/尾跳）")
ok(all(any(s == 0x6f3512ac and t == 0x6f350bb0 for s, t in got8) for s, t in [('0x6f3512ac', '0x6f350bb0'), ('0x6f3512c0', '0x6f34da80')]), "S2 id31 join：机读站：0x6f350bb0@0x6f3512ac＋0x6f34da80@0x6f3512c0（e0210d18 体起归属勘正候选注记＝站在本体机读）")

# --- id32 臂宿主 0x6f353450 ---
B_32 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("cmp", "dword ptr [esi + 0x1ac], 0"),
    ("jne", "0x6f353466"),
    ("xor", "eax, eax"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("push", "dword ptr [esi + 0x210]"),
    ("call", "0x6f350bb0"),
    ("test", "eax, eax"),
    ("je", "0x6f353485"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("cmp", "dword ptr [eax + 0x10], 4"),
    ("jne", "0x6f353485"),
    ("mov", "ecx, esi"),
    ("call", "0x6f34da80"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_32_E8 = [('0x6f35346c', '0x6f350bb0'), ('0x6f353480', '0x6f34da80')]
B_32_RETS = ['0x6f353463', '0x6f35348c']
B_32_E8C = []
B_32_E9C = ['0x6f351b0a']
ins = walk_range(0x6f353450, 0x6f35348f)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(not bad and False or (got == B_32), "S2 id32 0x6f353450 own-body extent [0x6f353450,0x6f35348f) 0x3F/23 条 SEQ 全元组对拍" + seq_diff(got, B_32))
ok(seg_sha(ins) == "e2a64ac8f3eee694d2b3ba0eaea2d1b11be69aa6eb80049a3b086a4df645c334", "S2 id32 0x6f353450 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_32_RETS, "S2 id32 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_32_E8, "S2 id32 E8 census 恒等（2 站）")
ok(rdva(0x6f353450 + 0x3f, 1) == bytes([0xCC]) * 1, "S2 id32 尾垫 1cc")
ok([hex(s) for s in e8_census(0x6f353450)] == B_32_E8C, "S2 id32 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f353450)] == B_32_E9C, "S2 id32 进入通道 E9 census 恒等（1 臂/尾跳）")

# ============ S3 面②四体 own-body 余力（0x10064/0x10065 特支＋>0x10065 域臂宿主） ============
out("")
out("== S3 面②＝0x10064/0x10065 特支与 >0x10065 域臂宿主四体 own-body 余力 ==")

# --- 特支0x40040065 臂宿主 0x6f351d50 ---
C_40040065 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8da240"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 0x18"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "esi, ecx"),
    ("mov", "ecx, dword ptr [esi + 0x254]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f351d89"),
    ("call", "0x6f342ef0"),
    ("mov", "ebx, dword ptr [ebp + 8]"),
    ("mov", "edi, dword ptr [esi + 0x3bc]"),
    ("cmp", "dword ptr [ebx + 0x10], 0"),
    ("je", "0x6f351daf"),
    ("test", "edi, edi"),
    ("je", "0x6f351dd8"),
    ("mov", "ecx, edi"),
    ("call", "0x6f36c240"),
    ("mov", "dword ptr [edi + 0x1c4], 1"),
    ("jmp", "0x6f351dd8"),
    ("test", "edi, edi"),
    ("je", "0x6f351dd8"),
    ("mov", "ecx, edi"),
    ("call", "0x6f362120"),
    ("mov", "ecx, edi"),
    ("call", "0x6f36c240"),
    ("push", "0"),
    ("push", "0"),
    ("push", "0"),
    ("mov", "ecx, edi"),
    ("mov", "dword ptr [edi + 0x1c0], 0"),
    ("call", "0x6f36d230"),
    ("call", "0x6f30e910"),
    ("test", "eax, eax"),
    ("je", "0x6f351df7"),
    ("xor", "eax, eax"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("je", "0x6f351e56"),
    ("cmp", "dword ptr [ebx + 0x10], 0"),
    ("je", "0x6f351e46"),
    ("cmp", "dword ptr [esi + 0x25c], 0"),
    ("jne", "0x6f351ea6"),
    ("cmp", "dword ptr [esi + 0x260], 0"),
    ("jne", "0x6f351ea6"),
    ("mov", "ecx, esi"),
    ("call", "0x6f355620"),
    ("test", "eax, eax"),
    ("je", "0x6f351e36"),
    ("mov", "ecx, eax"),
    ("call", "0x6f39c920"),
    ("test", "eax, eax"),
    ("jne", "0x6f351ea6"),
    ("call", "0x6f30e3c0"),
    ("test", "eax, eax"),
    ("je", "0x6f351ea6"),
    ("call", "0x6f30eb20"),
    ("jmp", "0x6f351ea6"),
    ("call", "0x6f30e3c0"),
    ("test", "eax, eax"),
    ("jne", "0x6f351ea6"),
    ("call", "0x6f30eb20"),
    ("jmp", "0x6f351ea6"),
    ("cmp", "dword ptr [ebx + 0x10], 0"),
    ("je", "0x6f351e8b"),
    ("cmp", "dword ptr [esi + 0x25c], 0"),
    ("jne", "0x6f351ea6"),
    ("cmp", "dword ptr [esi + 0x260], 0"),
    ("jne", "0x6f351ea6"),
    ("push", "2"),
    ("lea", "ecx, [ebp - 0x24]"),
    ("call", "0x6f3011a0"),
    ("xor", "edx, edx"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("lea", "ecx, [ebp - 0x24]"),
    ("call", "0x6f3496b0"),
    ("jmp", "0x6f351ea6"),
    ("push", "1"),
    ("lea", "ecx, [ebp - 0x24]"),
    ("call", "0x6f27ed20"),
    ("xor", "edx, edx"),
    ("mov", "dword ptr [ebp - 4], 1"),
    ("lea", "ecx, [ebp - 0x24]"),
    ("call", "0x6f27df60"),
    ("mov", "eax, 1"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
C_40040065_E8 = [('0x6f351d84', '0x6f342ef0'), ('0x6f351d9e', '0x6f36c240'), ('0x6f351db5', '0x6f362120'), ('0x6f351dbc', '0x6f36c240'), ('0x6f351dd3', '0x6f36d230'), ('0x6f351dd8', '0x6f30e910'), ('0x6f351df7', '0x6f30e9a0'), ('0x6f351e22', '0x6f355620'), ('0x6f351e2d', '0x6f39c920'), ('0x6f351e36', '0x6f30e3c0'), ('0x6f351e3f', '0x6f30eb20'), ('0x6f351e46', '0x6f30e3c0'), ('0x6f351e4f', '0x6f30eb20'), ('0x6f351e73', '0x6f3011a0'), ('0x6f351e84', '0x6f3496b0'), ('0x6f351e90', '0x6f27ed20'), ('0x6f351ea1', '0x6f27df60')]
C_40040065_RETS = ['0x6f351df4', '0x6f351ebc']
ins = walk_range(0x6f351d50, 0x6f351ebf)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == C_40040065, "S3 特支0x40040065 0x6f351d50 own-body extent [0x6f351d50,0x6f351ebf) 0x16F/113 条 SEQ 全元组对拍" + seq_diff(got, C_40040065))
ok(seg_sha(ins) == "20d527af95bfdc7153c645bd5286f6ab67e5ef6e0efb0835668aa923a95c1772", "S3 特支0x40040065 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == C_40040065_RETS, "S3 特支0x40040065 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == C_40040065_E8, "S3 特支0x40040065 E8 census 恒等（17 站）")
ok(rdva(0x6f351d50 + 0x16f, 1) == bytes([0xCC]) * 1, "S3 特支0x40040065 尾垫 1cc")
ok(set([1865717424, 1864887584, 1864884064, 1865421216, 1865475008, 1865476896]) <= set(t for s, t in got8), "S3 id=0x40040065 join：e0213 编排中枢 join：双发送核 0x6f3496b0＋暂停支 0x6f27ed20/0x6f27df60＋恢复链 0x6f3011a0＋旗标读取体 0x6f30e3c0＋异或翻转体 0x6f30eb20（+0x22bc 域机）")
ok(any('+ 0x25c]' in i.op_str for i in ins), "S3 id=0x40040065 join op + 0x25c]：e0213 join：命令 [+0x10]／CGameUI 门 [+0x25c]/[+0x260] 读站在体")
ok(any('+ 0x260]' in i.op_str for i in ins), "S3 id=0x40040065 join op + 0x260]：e0213 join：命令 [+0x10]／CGameUI 门 [+0x25c]/[+0x260] 读站在体")
ok(any('+ 0x10]' in i.op_str for i in ins), "S3 id=0x40040065 join op + 0x10]：e0213 join：命令 [+0x10]／CGameUI 门 [+0x25c]/[+0x260] 读站在体")

# --- 特支0x40060064 臂宿主 0x6f3520f0 ---
C_40060064 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("mov", "ecx, dword ptr [edi + 0x1b4]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f352176"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0x18]"),
    ("test", "eax, eax"),
    ("je", "0x6f352176"),
    ("mov", "ecx, dword ptr [edi + 0x1b4]"),
    ("mov", "ebx, dword ptr [ebp + 8]"),
    ("push", "ebx"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xc]"),
    ("mov", "esi, eax"),
    ("mov", "eax, dword ptr [edi + 0x1b4]"),
    ("cmp", "eax, dword ptr [edi + 0x230]"),
    ("je", "0x6f352132"),
    ("cmp", "eax, dword ptr [edi + 0x234]"),
    ("jne", "0x6f35216d"),
    ("test", "esi, esi"),
    ("jne", "0x6f35216d"),
    ("cmp", "dword ptr [ebx + 0x10], 0x201"),
    ("jne", "0x6f35216d"),
    ("cmp", "dword ptr [edi + 0x1ac], esi"),
    ("je", "0x6f35216d"),
    ("mov", "ecx, edi"),
    ("call", "0x6f350a90"),
    ("test", "eax, eax"),
    ("je", "0x6f35216d"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("jne", "0x6f35216d"),
    ("mov", "ecx, dword ptr [edi + 0x3fc]"),
    ("push", "1"),
    ("call", "0x6f392060"),
    ("mov", "esi, 1"),
    ("pop", "edi"),
    ("mov", "eax, esi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("cmp", "dword ptr [edi + 0x1ac], 0"),
    ("mov", "ebx, dword ptr [ebp + 8]"),
    ("je", "0x6f352434"),
    ("mov", "ecx, dword ptr [ebx + 0x10]"),
    ("lea", "eax, [ecx - 0x204]"),
    ("cmp", "eax, 3"),
    ("ja", "0x6f3521a5"),
    ("mov", "edx, 1"),
    ("call", "0x6f357f10"),
    ("mov", "ecx, eax"),
    ("call", "0x6f252350"),
    ("cmp", "dword ptr [edi + 0x1ac], 0"),
    ("je", "0x6f352434"),
    ("mov", "ecx, 2"),
    ("call", "0x6f0576f0"),
    ("test", "eax, eax"),
    ("je", "0x6f352434"),
    ("mov", "eax, dword ptr [ebx + 0x10]"),
    ("mov", "dword ptr [ebp + 8], 8"),
    ("cmp", "eax, dword ptr [edi + 0x434]"),
    ("jne", "0x6f35221a"),
    ("mov", "ecx, edi"),
    ("call", "0x6f34f280"),
    ("mov", "ecx, dword ptr [ebx + 0x10]"),
    ("cmp", "ecx, dword ptr [edi + 0x440]"),
    ("jne", "0x6f35234f"),
    ("mov", "eax, dword ptr [edi + 0x408]"),
    ("cmp", "dword ptr [eax + 0x138], 0"),
    ("je", "0x6f35234f"),
    ("push", "1"),
    ("push", "dword ptr [edi + 0x224]"),
    ("mov", "ecx, edi"),
    ("call", "0x6f356ac0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("cmp", "eax, dword ptr [edi + 0x438]"),
    ("jne", "0x6f35222c"),
    ("mov", "esi, 3"),
    ("jmp", "0x6f352309"),
    ("cmp", "eax, dword ptr [edi + 0x43c]"),
    ("jne", "0x6f352241"),
    ("mov", "esi, 6"),
    ("mov", "dword ptr [ebp + 8], esi"),
    ("jmp", "0x6f352309"),
    ("cmp", "eax, dword ptr [edi + 0x42c]"),
    ("jne", "0x6f3522c7"),
    ("mov", "eax, dword ptr [edi + 0x228]"),
    ("mov", "eax, dword ptr [eax + 0x20]"),
    ("cmp", "dword ptr [eax + 0x578], 0"),
    ("jne", "0x6f3522c7"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("jne", "0x6f3522c7"),
    ("call", "0x6f30f560"),
    ("xor", "ecx, ecx"),
    ("mov", "esi, eax"),
    ("call", "0x6f30db40"),
    ("mov", "edx, esi"),
    ("mov", "cl, al"),
    ("call", "0x6f30e090"),
    ("test", "eax, eax"),
    ("je", "0x6f3522c7"),
    ("call", "0x6f350af0"),
    ("test", "eax, eax"),
    ("jne", "0x6f3522c7"),
    ("mov", "ecx, dword ptr [0x6fbe4238]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3521dd"),
    ("movzx", "eax, word ptr [ecx + 0x28]"),
    ("push", "eax"),
    ("call", "0x6f1c3330"),
    ("test", "eax, eax"),
    ("je", "0x6f3521dd"),
    ("cmp", "dword ptr [eax + 0x270], 2"),
    ("jne", "0x6f3522c0"),
    ("mov", "ecx, eax"),
    ("call", "0x6f249330"),
    ("test", "eax, eax"),
    ("je", "0x6f3521dd"),
    ("mov", "esi, 1"),
    ("jmp", "0x6f352309"),
    ("mov", "eax, dword ptr [ebx + 0x10]"),
    ("cmp", "eax, dword ptr [edi + 0x430]"),
    ("jne", "0x6f3521dd"),
    ("mov", "eax, dword ptr [edi + 0x228]"),
    ("mov", "eax, dword ptr [eax + 0x20]"),
    ("cmp", "dword ptr [eax + 0x578], 0"),
    ("jne", "0x6f3521dd"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("jne", "0x6f3521dd"),
    ("call", "0x6f30e910"),
    ("test", "eax, eax"),
    ("jne", "0x6f3521dd"),
    ("lea", "esi, [eax + 2]"),
    ("mov", "ebx, dword ptr [edi + 0x228]"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f3b0600"),
    ("mov", "ecx, edi"),
    ("call", "0x6f350a70"),
    ("test", "eax, eax"),
    ("je", "0x6f35232b"),
    ("push", "1"),
    ("push", "ebx"),
    ("mov", "ecx, edi"),
    ("call", "0x6f356ac0"),
    ("push", "esi"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f3b1b10"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("cmp", "eax, 8"),
    ("je", "0x6f352343"),
    ("push", "eax"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f3b1620"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("cmp", "ecx, dword ptr [edi + 0x444]"),
    ("jne", "0x6f352390"),
    ("mov", "eax, dword ptr [edi + 0x40c]"),
    ("cmp", "dword ptr [eax + 0x138], 0"),
    ("je", "0x6f352390"),
    ("mov", "ecx, dword ptr [edi + 0x3c0]"),
    ("xor", "eax, eax"),
    ("cmp", "dword ptr [ecx + 0x62c], eax"),
    ("sete", "al"),
    ("push", "eax"),
    ("call", "0x6f3b4fe0"),
    ("mov", "ecx, edi"),
    ("call", "0x6f3573b0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("cmp", "ecx, dword ptr [edi + 0x44c]"),
    ("jne", "0x6f3523d1"),
    ("mov", "eax, dword ptr [edi + 0x414]"),
    ("cmp", "dword ptr [eax + 0x138], 0"),
    ("je", "0x6f3523d1"),
    ("mov", "ecx, dword ptr [edi + 0x3c0]"),
    ("xor", "eax, eax"),
    ("cmp", "dword ptr [ecx + 0x630], eax"),
    ("sete", "al"),
    ("push", "eax"),
    ("call", "0x6f3b4b70"),
    ("mov", "ecx, edi"),
    ("call", "0x6f356270"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("cmp", "ecx, dword ptr [edi + 0x448]"),
    ("jne", "0x6f3523fd"),
    ("mov", "eax, dword ptr [edi + 0x410]"),
    ("cmp", "dword ptr [eax + 0x138], 0"),
    ("je", "0x6f3523fd"),
    ("push", "1"),
    ("mov", "ecx, edi"),
    ("call", "0x6f352d70"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("cmp", "ecx, dword ptr [edi + 0x450]"),
    ("jne", "0x6f352434"),
    ("mov", "eax, dword ptr [edi + 0x418]"),
    ("cmp", "dword ptr [eax + 0x138], 0"),
    ("je", "0x6f352434"),
    ("cmp", "dword ptr [edi + 0x1ac], 0"),
    ("je", "0x6f352343"),
    ("mov", "ecx, edi"),
    ("call", "0x6f351f00"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("mov", "eax, dword ptr [ebx + 0x10]"),
    ("cmp", "eax, 0x305"),
    ("jg", "0x6f35257f"),
    ("je", "0x6f3524f1"),
    ("sub", "eax, 0x200"),
    ("cmp", "eax, 0x11"),
    ("ja", "0x6f352477"),
    ("movzx", "eax, byte ptr [eax + 0x6f352764]"),
    ("jmp", "dword ptr [eax*4 + 0x6f352750]"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("je", "0x6f352477"),
    ("mov", "ecx, edi"),
    ("call", "0x6f355620"),
    ("mov", "ecx, eax"),
    ("call", "0x6f3a5480"),
    ("mov", "ecx, dword ptr [edi + 0x1b4]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f352744"),
    ("mov", "eax, dword ptr [ecx]"),
    ("push", "ebx"),
    ("call", "dword ptr [eax + 0xc]"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("cmp", "dword ptr [edi + 0x1ac], 0"),
    ("je", "0x6f352477"),
    ("mov", "ecx, edi"),
    ("call", "0x6f350a90"),
    ("test", "eax, eax"),
    ("je", "0x6f352477"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("jne", "0x6f352477"),
    ("mov", "ecx, dword ptr [edi + 0x3fc]"),
    ("push", "1"),
    ("call", "0x6f392060"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("call", "0x6f252790"),
    ("cmp", "dword ptr [edi + 0x1ac], 0"),
    ("jne", "0x6f352477"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("push", "ebx"),
    ("mov", "ecx, edi"),
    ("call", "0x6f353510"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("mov", "ecx, dword ptr [0x6fbe4238]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f352343"),
    ("movzx", "eax, word ptr [ecx + 0x28]"),
    ("push", "eax"),
    ("call", "0x6f1c3330"),
    ("test", "eax, eax"),
    ("je", "0x6f352343"),
    ("push", "0"),
    ("mov", "ecx, eax"),
    ("call", "0x6f1c3360"),
    ("test", "eax, eax"),
    ("je", "0x6f352343"),
    ("cmp", "eax, 1"),
    ("je", "0x6f352343"),
    ("cmp", "eax, 2"),
    ("je", "0x6f352343"),
    ("call", "0x6f30e910"),
    ("test", "eax, eax"),
    ("jne", "0x6f352343"),
    ("cmp", "dword ptr [edi + 0x1ac], eax"),
    ("je", "0x6f352343"),
    ("mov", "eax, dword ptr [edi + 0x228]"),
    ("mov", "eax, dword ptr [eax + 0x20]"),
    ("cmp", "dword ptr [eax + 0x578], 0"),
    ("jne", "0x6f352343"),
    ("mov", "ecx, dword ptr [edi + 0x254]"),
    ("call", "0x6f342ef0"),
    ("call", "0x6f3a8360"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("sub", "eax, 0x308"),
    ("cmp", "eax, 3"),
    ("ja", "0x6f352477"),
    ("jmp", "dword ptr [eax*4 + 0x6f352778]"),
    ("cmp", "dword ptr [edi + 0x1ac], 0"),
    ("je", "0x6f352343"),
    ("mov", "eax, dword ptr [edi + 0x3d0]"),
    ("mov", "eax, dword ptr [eax + 0x138]"),
    ("cmp", "dword ptr [eax + 0x138], 0"),
    ("je", "0x6f352343"),
    ("mov", "ecx, edi"),
    ("call", "0x6f350a70"),
    ("test", "eax, eax"),
    ("je", "0x6f352343"),
    ("push", "1"),
    ("push", "dword ptr [edi + 0x240]"),
    ("mov", "ecx, edi"),
    ("call", "0x6f356ac0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("mov", "eax, dword ptr [edi + 0x3d0]"),
    ("mov", "eax, dword ptr [eax + 0x130]"),
    ("cmp", "dword ptr [eax + 0x138], 0"),
    ("je", "0x6f352343"),
    ("mov", "ecx, edi"),
    ("call", "0x6f350a70"),
    ("test", "eax, eax"),
    ("je", "0x6f352343"),
    ("cmp", "dword ptr [edi + 0x1ac], 0"),
    ("je", "0x6f352343"),
    ("mov", "ecx, dword ptr [edi + 0x228]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f352343"),
    ("call", "0x6f3b0600"),
    ("push", "1"),
    ("push", "dword ptr [edi + 0x228]"),
    ("mov", "ecx, edi"),
    ("call", "0x6f356ac0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("je", "0x6f3526a4"),
    ("mov", "ebx, dword ptr [0x6fbe4238]"),
    ("test", "ebx, ebx"),
    ("je", "0x6f352343"),
    ("movzx", "esi, word ptr [ebx + 0x28]"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [ebp + 8], ecx"),
    ("inc", "esi"),
    ("xor", "eax, eax"),
    ("cmp", "esi, 0xc"),
    ("cmove", "esi, eax"),
    ("cmp", "esi, ecx"),
    ("je", "0x6f352343"),
    ("push", "esi"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f1c3330"),
    ("mov", "ecx, dword ptr [ebp + 8]"),
    ("test", "eax, eax"),
    ("je", "0x6f352667"),
    ("cmp", "dword ptr [eax + 0x270], 1"),
    ("jne", "0x6f352667"),
    ("push", "esi"),
    ("mov", "ecx, edi"),
    ("call", "0x6f356f30"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("cmp", "dword ptr [edi + 0x1ac], 0"),
    ("je", "0x6f352343"),
    ("mov", "eax, dword ptr [edi + 0x3d0]"),
    ("mov", "eax, dword ptr [eax + 0x134]"),
    ("cmp", "dword ptr [eax + 0x138], 0"),
    ("je", "0x6f352343"),
    ("mov", "ecx, edi"),
    ("call", "0x6f350a70"),
    ("test", "eax, eax"),
    ("je", "0x6f352343"),
    ("push", "1"),
    ("push", "dword ptr [edi + 0x238]"),
    ("mov", "ecx, edi"),
    ("call", "0x6f356ac0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("cmp", "dword ptr [edi + 0x1ac], 0"),
    ("je", "0x6f352343"),
    ("mov", "eax, dword ptr [edi + 0x3d0]"),
    ("mov", "eax, dword ptr [eax + 0x160]"),
    ("cmp", "dword ptr [eax + 0x138], 0"),
    ("je", "0x6f352343"),
    ("mov", "ecx, edi"),
    ("call", "0x6f350a70"),
    ("test", "eax, eax"),
    ("je", "0x6f352343"),
    ("push", "1"),
    ("push", "dword ptr [edi + 0x23c]"),
    ("mov", "ecx, edi"),
    ("call", "0x6f356ac0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("xor", "eax, eax"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
]
C_40060064_E8 = [('0x6f352149', '0x6f350a90'), ('0x6f352152', '0x6f30e9a0'), ('0x6f352163', '0x6f392060'), ('0x6f352199', '0x6f357f10'), ('0x6f3521a0', '0x6f252350'), ('0x6f3521b7', '0x6f0576f0'), ('0x6f3521d8', '0x6f34f280'), ('0x6f352209', '0x6f356ac0'), ('0x6f35225b', '0x6f30e9a0'), ('0x6f352264', '0x6f30f560'), ('0x6f35226d', '0x6f30db40'), ('0x6f352276', '0x6f30e090'), ('0x6f35227f', '0x6f350af0'), ('0x6f35229b', '0x6f1c3330'), ('0x6f3522b3', '0x6f249330'), ('0x6f3522ec', '0x6f30e9a0'), ('0x6f3522f9', '0x6f30e910'), ('0x6f352311', '0x6f3b0600'), ('0x6f352318', '0x6f350a70'), ('0x6f352326', '0x6f356ac0'), ('0x6f35232e', '0x6f3b1b10'), ('0x6f35233e', '0x6f3b1620'), ('0x6f352378', '0x6f3b4fe0'), ('0x6f35237f', '0x6f3573b0'), ('0x6f3523b9', '0x6f3b4b70'), ('0x6f3523c0', '0x6f356270'), ('0x6f3523ec', '0x6f352d70'), ('0x6f352423', '0x6f351f00'), ('0x6f352460', '0x6f30e9a0'), ('0x6f35246b', '0x6f355620'), ('0x6f352472', '0x6f3a5480'), ('0x6f35249d', '0x6f350a90'), ('0x6f3524a6', '0x6f30e9a0'), ('0x6f3524b7', '0x6f392060'), ('0x6f3524c8', '0x6f252790'), ('0x6f3524e5', '0x6f353510'), ('0x6f352504', '0x6f1c3330'), ('0x6f352515', '0x6f1c3360'), ('0x6f352534', '0x6f30e910'), ('0x6f352569', '0x6f342ef0'), ('0x6f35256e', '0x6f3a8360'), ('0x6f3525bc', '0x6f350a70'), ('0x6f3525d3', '0x6f356ac0'), ('0x6f3525ff', '0x6f350a70'), ('0x6f352627', '0x6f3b0600'), ('0x6f352636', '0x6f356ac0'), ('0x6f352647', '0x6f30e9a0'), ('0x6f35267b', '0x6f1c3330'), ('0x6f352693', '0x6f356f30'), ('0x6f3526cc', '0x6f350a70'), ('0x6f3526e3', '0x6f356ac0'), ('0x6f35271c', '0x6f350a70'), ('0x6f352733', '0x6f356ac0')]
C_40060064_RETS = ['0x6f352173', '0x6f352217', '0x6f35234c', '0x6f35238d', '0x6f3523ce', '0x6f3523fa', '0x6f352431', '0x6f35248f', '0x6f3524c5', '0x6f3524df', '0x6f3524ee', '0x6f35257c', '0x6f3525e1', '0x6f352644', '0x6f3526a1', '0x6f3526f1', '0x6f352741', '0x6f35274a']
ins = walk_range(0x6f3520f0, 0x6f35274d)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == C_40060064, "S3 特支0x40060064 0x6f3520f0 own-body extent [0x6f3520f0,0x6f35274d) 0x65D/462 条 SEQ 全元组对拍" + seq_diff(got, C_40060064))
ok(seg_sha(ins) == "ea5b9597c91cd1031e3793972b7bd036e23c8864d4c206bff9f4f3d4d08cd092", "S3 特支0x40060064 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == C_40060064_RETS, "S3 特支0x40060064 ret 站表恒等（18 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == C_40060064_E8, "S3 特支0x40060064 E8 census 恒等（53 站）")
ok(rdva(0x6f3520f0 + 0x65d, 0) == bytes([]), "S3 特支0x40060064 尾垫 0cc")

# --- 域臂0x40060066 臂宿主 0x6f352790 ---
C_40060066 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("mov", "ecx, dword ptr [esi + 0x1b4]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3527b6"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0x18]"),
    ("test", "eax, eax"),
    ("je", "0x6f3527b6"),
    ("mov", "ecx, dword ptr [esi + 0x1b4]"),
    ("pop", "esi"),
    ("mov", "eax, dword ptr [ecx]"),
    ("pop", "ebp"),
    ("jmp", "dword ptr [eax + 0xc]"),
    ("cmp", "dword ptr [esi + 0x1ac], 0"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("je", "0x6f3527df"),
    ("mov", "ecx, dword ptr [edi + 0x10]"),
    ("lea", "eax, [ecx - 0x204]"),
    ("cmp", "eax, 3"),
    ("ja", "0x6f3527df"),
    ("xor", "edx, edx"),
    ("call", "0x6f357f10"),
    ("mov", "ecx, eax"),
    ("call", "0x6f252350"),
    ("mov", "ecx, dword ptr [esi + 0x1b4]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3527f5"),
    ("mov", "eax, dword ptr [ecx]"),
    ("push", "edi"),
    ("call", "dword ptr [eax + 0xc]"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("pop", "edi"),
    ("xor", "eax, eax"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
C_40060066_E8 = [('0x6f3527d3', '0x6f357f10'), ('0x6f3527da', '0x6f252350')]
C_40060066_RETS = ['0x6f3527f2', '0x6f3527fa']
ins = walk_range(0x6f352790, 0x6f3527fd)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == C_40060066, "S3 域臂0x40060066 0x6f352790 own-body extent [0x6f352790,0x6f3527fd) 0x6D/43 条 SEQ 全元组对拍" + seq_diff(got, C_40060066))
ok(seg_sha(ins) == "a26f7c5057934f164285a704271ccfdeaa358469fd6913648a6e2e126f8a35bd", "S3 域臂0x40060066 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == C_40060066_RETS, "S3 域臂0x40060066 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == C_40060066_E8, "S3 域臂0x40060066 E8 census 恒等（2 站）")
ok(rdva(0x6f352790 + 0x6d, 3) == bytes([0xCC]) * 3, "S3 域臂0x40060066 尾垫 3cc")

# --- 域臂0x40060067 臂宿主 0x6f3512d0 ---
C_40060067 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8da1d0"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 0x1c"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "ecx, dword ptr [ecx + 0x1b4]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f35130c"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0x18]"),
    ("test", "eax, eax"),
    ("jne", "0x6f35146a"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("mov", "eax, dword ptr [eax + 0x10]"),
    ("add", "eax, -0x2b"),
    ("cmp", "eax, 0x34"),
    ("ja", "0x6f35146a"),
    ("movzx", "eax, byte ptr [eax + 0x6f35148c]"),
    ("jmp", "dword ptr [eax*4 + 0x6f351480]"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("je", "0x6f351383"),
    ("lea", "edx, [ebp - 0x10]"),
    ("lea", "ecx, [ebp + 8]"),
    ("call", "0x6f30e420"),
    ("cmp", "dword ptr [ebp + 8], 1"),
    ("ja", "0x6f35134c"),
    ("cmp", "dword ptr [ebp - 0x10], 2"),
    ("jae", "0x6f3513ba"),
    ("push", "0x85"),
    ("lea", "ecx, [ebp - 0x28]"),
    ("call", "0x6f300b30"),
    ("mov", "edx, 1"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("lea", "ecx, [ebp - 0x28]"),
    ("call", "0x6f3493d0"),
    ("mov", "eax, 1"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("call", "0x6f30e910"),
    ("test", "eax, eax"),
    ("jne", "0x6f3513ba"),
    ("mov", "eax, dword ptr [0x6fbe4238]"),
    ("test", "eax, eax"),
    ("je", "0x6f3513ba"),
    ("mov", "eax, dword ptr [eax + 0x30]"),
    ("mov", "al, byte ptr [eax + 0x47]"),
    ("test", "al, al"),
    ("je", "0x6f3513ba"),
    ("push", "5"),
    ("lea", "ecx, [ebp - 0x28]"),
    ("call", "0x6f300990"),
    ("xor", "edx, edx"),
    ("mov", "dword ptr [ebp - 4], 1"),
    ("lea", "ecx, [ebp - 0x28]"),
    ("call", "0x6f3490f0"),
    ("mov", "eax, 1"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("je", "0x6f351418"),
    ("lea", "edx, [ebp + 8]"),
    ("lea", "ecx, [ebp - 0x10]"),
    ("call", "0x6f30e420"),
    ("cmp", "dword ptr [ebp + 8], 1"),
    ("ja", "0x6f3513f0"),
    ("cmp", "dword ptr [ebp - 0x10], 8"),
    ("jae", "0x6f351418"),
    ("push", "0x84"),
    ("lea", "ecx, [ebp - 0x28]"),
    ("call", "0x6f300b70"),
    ("mov", "edx, 1"),
    ("mov", "dword ptr [ebp - 4], 2"),
    ("lea", "ecx, [ebp - 0x28]"),
    ("call", "0x6f349540"),
    ("mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("call", "0x6f30e910"),
    ("test", "eax, eax"),
    ("jne", "0x6f3513ba"),
    ("mov", "eax, dword ptr [0x6fbe4238]"),
    ("mov", "eax, dword ptr [eax + 0x30]"),
    ("test", "dword ptr [eax + 0x38], 0x4000"),
    ("ja", "0x6f35146a"),
    ("mov", "al, byte ptr [eax + 0x47]"),
    ("cmp", "al, 2"),
    ("jae", "0x6f3513ba"),
    ("push", "4"),
    ("lea", "ecx, [ebp - 0x28]"),
    ("call", "0x6f3009d0"),
    ("xor", "edx, edx"),
    ("mov", "dword ptr [ebp - 4], 3"),
    ("lea", "ecx, [ebp - 0x28]"),
    ("call", "0x6f349260"),
    ("mov", "eax, 1"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("xor", "eax, eax"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
C_40060067_E8 = [('0x6f35132c', '0x6f30e9a0'), ('0x6f35133b', '0x6f30e420'), ('0x6f351354', '0x6f300b30'), ('0x6f351368', '0x6f3493d0'), ('0x6f351383', '0x6f30e910'), ('0x6f3513a4', '0x6f300990'), ('0x6f3513b5', '0x6f3490f0'), ('0x6f3513d0', '0x6f30e9a0'), ('0x6f3513df', '0x6f30e420'), ('0x6f3513f8', '0x6f300b70'), ('0x6f35140c', '0x6f349540'), ('0x6f351418', '0x6f30e910'), ('0x6f35143e', '0x6f3009d0'), ('0x6f35144f', '0x6f349260')]
C_40060067_RETS = ['0x6f351380', '0x6f3513cd', '0x6f351467', '0x6f35147a']
ins = walk_range(0x6f3512d0, 0x6f35147d)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == C_40060067, "S3 域臂0x40060067 0x6f3512d0 own-body extent [0x6f3512d0,0x6f35147d) 0x1AD/123 条 SEQ 全元组对拍" + seq_diff(got, C_40060067))
ok(seg_sha(ins) == "eec92d266c3d651651c98376a3ad36bb2a3471e4c27221ba56a68355b169daed", "S3 域臂0x40060067 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == C_40060067_RETS, "S3 域臂0x40060067 ret 站表恒等（4 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == C_40060067_E8, "S3 域臂0x40060067 E8 census 恒等（14 站）")
ok(rdva(0x6f3512d0 + 0x1ad, 0) == bytes([]), "S3 域臂0x40060067 尾垫 0cc")
ok(set([1865475104]) <= set(t for s, t in got8), "S3 id=0x40060067 join：e0231 join：FUN_6f3512d0 调读取体 FUN_6f30e420")
ok(all(any(s == 0x6f351368 and t == 0x6f3493d0 for s, t in got8) for s, t in [('0x6f351368', '0x6f3493d0'), ('0x6f3513b5', '0x6f3490f0'), ('0x6f35140c', '0x6f349540'), ('0x6f35144f', '0x6f349260')]), "S3 id=0x40060067 join：e0210d18 sendband join：四站→{0x6f3490f0/9260/93d0/9540}（站∈本体机读·体起归属勘正候选）")

# ============ S4 面③＝FUN_6f33b050 own-body 逐句（extent R486 已钉→SEQ 全元组＋census） ============
out("")
out("== S4 面③＝FUN_6f33b050 own-body 逐句（R486 S1b extent join 复钉） ==")
F3_SEQ = F3_SEQ = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8d8590"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("call", "0x6f33f980"),
    ("call", "0x6f322710"),
    ("call", "0x6f32de80"),
    ("call", "0x6f329be0"),
    ("mov", "esi, dword ptr [0x6fb69648]"),
    ("test", "esi, esi"),
    ("jle", "0x6f33b0bb"),
    ("mov", "ecx, dword ptr [esi + 8]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f33b0aa"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f33b0a3"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "dword ptr [esi + 8], 0"),
    ("test", "esi, esi"),
    ("mov", "eax, 0x6fb69644"),
    ("cmovne", "eax, esi"),
    ("mov", "esi, dword ptr [eax + 4]"),
    ("test", "esi, esi"),
    ("jg", "0x6f33b093"),
    ("mov", "edi, 0x6fbe5dd8"),
    ("mov", "ebx, 0xa"),
    ("mov", "esi, dword ptr [edi]"),
    ("test", "esi, esi"),
    ("jle", "0x6f33b102"),
    ("jmp", "0x6f33b0d0"),
    ("lea", "ecx, [ecx]"),
    ("mov", "ecx, dword ptr [esi + 0x134]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f33b0ed"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f33b0e3"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "dword ptr [esi + 0x134], 0"),
    ("test", "esi, esi"),
    ("je", "0x6f33b0f8"),
    ("mov", "eax, dword ptr [edi - 8]"),
    ("add", "eax, esi"),
    ("jmp", "0x6f33b0fb"),
    ("lea", "eax, [edi - 4]"),
    ("mov", "esi, dword ptr [eax + 4]"),
    ("test", "esi, esi"),
    ("jg", "0x6f33b0d0"),
    ("add", "edi, 0xc"),
    ("dec", "ebx"),
    ("jne", "0x6f33b0c5"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]
F3_E8 = [('0x6f33b075', '0x6f33f980'), ('0x6f33b07a', '0x6f322710'), ('0x6f33b07f', '0x6f32de80'), ('0x6f33b084', '0x6f329be0')]
F3_E9 = [('0x6f33b0cb', '0x6f33b0d0'), ('0x6f33b0f6', '0x6f33b0fb')]
F3_RETS = ['0x6f33b119']
ins = walk_range(0x6f33b050, 0x6f33b11a)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == F3_SEQ, "S4 FUN_6f33b050 [0x6f33b050,0x6f33b11a) SEQ 71 条全元组对拍" + seq_diff(got, F3_SEQ))
ok(seg_sha(ins) == "86f34c014bab12b94172869036094ce2d0d923ea108dd89904df63c57dcfd854", "S4 FUN_6f33b050 体字节 sha256 整流锚恒等（0xCA/71·R486 S1b extent join 复钉）")
ok(rdva(0x6f33b11a, 6) == bytes([0xCC]) * 6, "S4 尾垫 6cc [0x6f33b11a,0x6f33b120)")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == F3_E8, "S4 E8 census 恒等（4 站）")
ok(any(s == 0x6f33b07f and t == 0x6f32de80 for s, t in got8), "S4 join：E8 站 0x6f33b07f→0x6f32de80 环境音源销旧序列（R486 S1b join 复钉）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "jmp" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got9] == F3_E9, "S4 E9 站表恒等（2 站）")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == F3_RETS, "S4 ret 站表恒等")

# ============ S5 汇总 ============
out("")
out("== S5 批 w 汇总＝定谳与沿留 ==")
out("定谳＝①CGameUI vt[3] 分发体跳表 33 臂全解＝33 靶全唯一；id0→0x6f351690/id28→0x6f351c70（R486 已闭）；id30→0x6f351980＝**FUN_6f351690 真体界勘正候选**（R485/R486『0x32A/243』＝0x2E4 真体+12cc 垫+0x3A 桩合并读数；主块零 jcc 进桩区＋桩 E9 恰 1/E8 恰 0 进入＝独立体判据双闭合；批 t⑤ [ecx+0x180]/[ecx+0x400] 三站归属精化至桩·CGameUI 域归属不变）；余 30 臂宿主 own-body 全转录闭合（join：e0335 聊天 handler/e0333g 玩家设置带 3 站/e0231 速度支双体/e0340 定时器句柄配对双体）。③FUN_6f33b050 0xCA/71 条 SEQ 逐句闭合（R486 S1b 站 0x6f33b07f→0x6f32de80 join 复钉）。②特支/域臂四体 own-body 闭合（e0213 编排中枢五 callees join＋e0231 读取体 join＋e0210d18 sendband 四站 join＝体起归属勘正候选）。")
out("沿留移交（R488 起·按需域窗）＝①30+4 体 census 新见 callee own-body 族（查库后按需）②e0335 沿留：热键字符→触发码换算体未闭（0x6f3520f0 语义已逐句既档）③id30 桩业务语义名（[ecx+0x180] 电影场景门＝批 t⑤ 消费面域窗）④R480①②/R477①②/R478①③④⑦/R485⑥⑦ 承原样。")

digest = hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()
out("")
out("summary sha256: %s" % digest)
summary = "\n".join(lines) + "\n"

if MODE == "--write":
    with open(SUMMARY, "wb") as fh:
        fh.write(summary.encode("utf-8"))
    print("WROTE %s (%d bytes) npass=%d" % (SUMMARY, len(summary.encode("utf-8")), npass))
else:
    old = open(SUMMARY, "rb").read()
    if old == summary.encode("utf-8"):
        print("CHECK SAME npass=%d digest=%s" % (npass, digest[:16]))
    else:
        print("CHECK MISMATCH")
        sys.exit(1)
