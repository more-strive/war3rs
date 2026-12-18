#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246v_runaway_ev.py v1 — E-0246 增补批 v：R485 沿留移交①②⑤闭合（MENU-RUNAWAY-EV 2026-12-19）
#   ① FUN_6f32da10 播放引擎核大体 own-body＝真体界勘正拆段 [0x6f32da10,0x6f32de76) 1126B/317 条（3 段 call 站相界 SEQ）
#     ＋0x6f32de80 环境音源销旧序列独立体新钉（R415 ⑤b 合并读数勘正候选·机器读数为准）
#   ② FUN_6f351690 this 归属机器闭＝CGameUI 主 vt[3] 槽事件分发体 FUN_6f3519c0（跳表 0x6f351bec 33 项·id 0..0x20）
#     id0 臂 0x6f351a49 `mov [ebp+8],edx; pop ebp; jmp 0x6f351690`＝E9 尾跳宿主定谳＋COL→TD '.?AVCGameUI@@'
#   ⑤ fn 表三锚语义＝C++ 虚调分发域定谳：0x6f98f560=CStatBar vt[13]／0x6f991044=CHeroLevelBar vt[13]（同体 0x6f3a49c0
#     每帧更新体·e0264 D1 join）／0x6f98fb1c=CLogDialog vt[58]（0x6f39d750 own-body 新钉·0x6f38d3c0 文本提交路 join）
#   零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
# 输出: evidence/summaries/e246v-runaway.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246v-runaway.txt")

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
    return va - image_base - T[1]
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
def cstr(va):
    b = rdva(va, 64)
    return b.split(b"\x00")[0].decode("utf-8", errors="replace")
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

def pin(va, hexbytes, label):
    ok(rdva(va, len(hexbytes) // 2) == bytes.fromhex(hexbytes), label)

def seq_check(insns, expect, label):
    got = [(i.mnemonic, i.op_str) for i in insns]
    bad = [(k, g, e) for k, (g, e) in enumerate(zip(got, expect)) if g != e]
    ok(not bad and len(got) == len(expect), label + (" 差异:%r" % bad[:4] if bad else ""))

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

def e8_into_region(lo, hi):
    sites = []
    j = 0
    n = len(tbody)
    while j < n - 4:
        if tbody[j] == 0xE8:
            rel = struct.unpack("<i", tbody[j + 1:j + 5])[0]
            t = TEXT_VA0 + j + 5 + rel
            if lo <= t < hi:
                sites.append((TEXT_VA0 + j, t))
            j += 5
        else:
            j += 1
    return sites

# ============ S1 面① FUN_6f32da10 播放引擎核大体 own-body＝真体界勘正＋拆段 SEQ ============
out("")
out("== S1 面① FUN_6f32da10 真体界勘正＋拆段 SEQ（大体拆段刀形·段边界取 call 站相界） ==")
main1 = walk_range(0x6f32da10, 0x6f32de76)
ok(len(main1) == 317 and sum(i.size for i in main1) == 0x466,
   "S1 主块 extent=0x466/317 条 [0x6f32da10,0x6f32de76)（R415 ⑤b 1178B 合并形勘正候选·真体界 0x6f32de76 截断）")
rets1 = [(hex(i.address), i.mnemonic + " " + i.op_str) for i in main1 if i.mnemonic.startswith("ret")]
ok(rets1 == [("0x6f32daa2", "ret 0x18"), ("0x6f32dae2", "ret 0x18"), ("0x6f32dc39", "ret 0x18"),
             ("0x6f32de26", "ret 0x18"), ("0x6f32de47", "ret 0x18"), ("0x6f32de73", "ret 0x18")],
   "S1 ret 站 6 全 ret 0x18（5 早退＋尾 0x18@0x6f32de73·R415『6 站 ret 0x18 早退＋尾 ret』读数合分）")
ok(rdva(0x6f32de76, 10) == b"\xcc" * 10, "S1 真尾垫 10cc [0x6f32de76,0x6f32de80)")
main_branches_into_tail = [1 for i in main1 if i.mnemonic.startswith("j") and i.op_str.startswith("0x")
                           and 0x6f32de76 <= int(i.op_str, 16) < 0x6f32deaa]
ok(not main_branches_into_tail, "S1 主块分支零进入 [0x6f32de76,0x6f32deaa) 尾区（独立体判据①）")

seg1 = walk_range(0x6f32da10, 0x6f32db6a)
seg2 = walk_range(0x6f32db6a, 0x6f32dd36)
seg3 = walk_range(0x6f32dd36, 0x6f32de76)
ok([hex(seg1[-1].address), hex(seg2[-1].address), hex(seg3[-1].address)]
   == ["0x6f32db65", "0x6f32dd31", "0x6f32de73"], "S1 段界＝call 站相界（SEG1 界 call 0x6f1c0130 站 0x6f32db65/SEG2 界 call 0x6f323340 站 0x6f32dd31/SEG3 尾 ret）")

# SEG1 [0x6f32da10,0x6f32db6a) 105 条·界=call 0x6f1c0130 站尾 0x6f32db6a
SEG_6f32da10_A = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x1e0"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("test", "byte ptr [0x6fb694a4], 8"),
    ("mov", "eax, dword ptr [ebp + 0xc]"),
    ("push", "ebx"),
    ("push", "esi"),
    ("mov", "esi, edx"),
    ("mov", "dword ptr [ebp - 0x1bc], eax"),
    ("mov", "edx, dword ptr [ebp + 0x18]"),
    ("mov", "ebx, ecx"),
    ("mov", "ecx, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [ebp - 0x1b8], ecx"),
    ("mov", "dword ptr [ebp - 0x1b4], edx"),
    ("je", "0x6f32de4a"),
    ("test", "ebx, ebx"),
    ("je", "0x6f32de4a"),
    ("test", "eax, eax"),
    ("je", "0x6f32da63"),
    ("mov", "dword ptr [eax], 0"),
    ("or", "ecx, 0x10"),
    ("lea", "edx, [ebp - 0x1ac]"),
    ("push", "edi"),
    ("push", "ecx"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f3262e0"),
    ("mov", "edi, eax"),
    ("test", "edi, edi"),
    ("jne", "0x6f32daa5"),
    ("mov", "eax, dword ptr [0x6fb69490]"),
    ("push", "0x6f989b18"),
    ("push", "edi"),
    ("push", "eax"),
    ("mov", "ecx, dword ptr [eax]"),
    ("call", "dword ptr [ecx + 0xc]"),
    ("add", "esp, 0xc"),
    ("lea", "eax, [edi + 3]"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("xor", "ecx, ebp"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "0x18"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f31fb60"),
    ("test", "eax, eax"),
    ("je", "0x6f32dad0"),
    ("mov", "eax, dword ptr [0x6fb694a8]"),
    ("cmp", "eax, 1"),
    ("je", "0x6f32dac3"),
    ("test", "dword ptr [edi + 0x40], 0x40000"),
    ("jne", "0x6f32dad0"),
    ("test", "eax, eax"),
    ("je", "0x6f32dae5"),
    ("test", "dword ptr [edi + 0x40], 0x20000"),
    ("je", "0x6f32dae5"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("xor", "eax, eax"),
    ("pop", "ebx"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("xor", "ecx, ebp"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "0x18"),
    ("cmp", "eax, 1"),
    ("je", "0x6f32dbfd"),
    ("test", "byte ptr [edi + 0x40], 1"),
    ("je", "0x6f32dbfd"),
    ("movss", "xmm0, dword ptr [edi + 0x50]"),
    ("ucomiss", "xmm0, dword ptr [0x6f950d84]"),
    ("lahf", ""),
    ("test", "ah, 0x44"),
    ("jnp", "0x6f32dbfd"),
    ("test", "esi, esi"),
    ("je", "0x6f32dbfd"),
    ("test", "byte ptr [esi], 2"),
    ("je", "0x6f32dbfd"),
    ("mov", "eax, dword ptr [0x6fbe4238]"),
    ("mov", "dword ptr [ebp - 0x1a8], eax"),
    ("test", "eax, eax"),
    ("je", "0x6f32db72"),
    ("cmp", "dword ptr [eax + 0x3dc], 0"),
    ("je", "0x6f32db72"),
    ("lea", "eax, [esi + 0xc]"),
    ("push", "eax"),
    ("lea", "ecx, [ebp - 0x1d4]"),
    ("call", "0x6f8806f0"),
    ("push", "0"),
    ("push", "4"),
    ("push", "0"),
    ("lea", "eax, [ebp - 0x1d4]"),
    ("push", "eax"),
    ("lea", "ecx, [ebp - 0x1e0]"),
    ("call", "0x6f3180b0"),
    ("mov", "ecx, dword ptr [ebp - 0x1a8]"),
    ("push", "eax"),
    ("call", "0x6f1c0130"),
]

# SEG2 [0x6f32db6a,0x6f32dd36) 110 条·界=call 0x6f323340 站尾 0x6f32dd36
SEG_6f32da10_B = [
    ("test", "eax, eax"),
    ("je", "0x6f32dc24"),
    ("movq", "xmm0, qword ptr [0x6fbe61b0]"),
    ("mov", "eax, dword ptr [0x6fbe61b8]"),
    ("movq", "qword ptr [ebp - 0x1c8], xmm0"),
    ("movss", "xmm1, dword ptr [ebp - 0x1c8]"),
    ("movss", "xmm2, dword ptr [ebp - 0x1c4]"),
    ("subss", "xmm2, dword ptr [esi + 0x10]"),
    ("subss", "xmm1, dword ptr [esi + 0xc]"),
    ("mov", "dword ptr [ebp - 0x1c0], eax"),
    ("movss", "xmm0, dword ptr [ebp - 0x1c0]"),
    ("subss", "xmm0, dword ptr [esi + 0x14]"),
    ("mulss", "xmm2, xmm2"),
    ("mulss", "xmm1, xmm1"),
    ("mulss", "xmm0, xmm0"),
    ("addss", "xmm2, xmm1"),
    ("addss", "xmm2, xmm0"),
    ("movss", "xmm0, dword ptr [edi + 0x50]"),
    ("comiss", "xmm2, xmm0"),
    ("jbe", "0x6f32dbfd"),
    ("mov", "eax, dword ptr [0x6fb69490]"),
    ("sub", "esp, 0x10"),
    ("cvtps2pd", "xmm0, xmm0"),
    ("mov", "ecx, dword ptr [eax]"),
    ("movsd", "qword ptr [esp + 8], xmm0"),
    ("cvtps2pd", "xmm0, xmm2"),
    ("movsd", "qword ptr [esp], xmm0"),
    ("push", "0x6f989b3c"),
    ("push", "0"),
    ("push", "eax"),
    ("call", "dword ptr [ecx + 0xc]"),
    ("add", "esp, 0x1c"),
    ("jmp", "0x6f32dc24"),
    ("test", "dword ptr [edi + 0x40], 0x2000"),
    ("je", "0x6f32dc3c"),
    ("cmp", "dword ptr [0x6fbe5d78], 5"),
    ("je", "0x6f32dc3c"),
    ("mov", "eax, dword ptr [0x6fb69490]"),
    ("push", "0x6f989b74"),
    ("mov", "ecx, dword ptr [eax]"),
    ("push", "0"),
    ("push", "eax"),
    ("call", "dword ptr [ecx + 0xc]"),
    ("add", "esp, 0xc"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 4"),
    ("pop", "ebx"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("xor", "ecx, ebp"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "0x18"),
    ("lea", "ecx, [ebp - 0x1a4]"),
    ("call", "0x6f13faa0"),
    ("test", "esi, esi"),
    ("mov", "dword ptr [ebp - 0x1a4], 0"),
    ("lea", "ecx, [ebp - 0x1a4]"),
    ("mov", "edx, edi"),
    ("cmovne", "ecx, esi"),
    ("mov", "dword ptr [ebp - 0x1b0], ecx"),
    ("call", "0x6f32ab90"),
    ("cmp", "dword ptr [edi + 0x6c], 0"),
    ("je", "0x6f32dc76"),
    ("mov", "edx, edi"),
    ("call", "0x6f32a9b0"),
    ("mov", "eax, dword ptr [edi + 0x70]"),
    ("push", "0x103"),
    ("mov", "dword ptr [ebp - 0x1ac], eax"),
    ("lea", "eax, [ebp - 0x107]"),
    ("push", "0"),
    ("push", "eax"),
    ("mov", "byte ptr [ebp - 0x108], 0"),
    ("call", "0x6f7716ba"),
    ("add", "esp, 0xc"),
    ("lea", "eax, [ebp - 0x108]"),
    ("mov", "ecx, edi"),
    ("push", "dword ptr [ebp + 0x10]"),
    ("push", "dword ptr [ebp - 0x1b8]"),
    ("push", "0x104"),
    ("push", "eax"),
    ("call", "0x6f3327a0"),
    ("mov", "ecx, dword ptr [ebp - 0x1bc]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f32dcc7"),
    ("mov", "eax, dword ptr [edi + 0x70]"),
    ("mov", "dword ptr [ecx], eax"),
    ("cmp", "byte ptr [ebp - 0x108], 0"),
    ("jne", "0x6f32dce1"),
    ("mov", "eax, dword ptr [0x6fb69490]"),
    ("push", "0x6f989bb0"),
    ("mov", "ecx, dword ptr [eax]"),
    ("jmp", "0x6f32dc1b"),
    ("mov", "eax, dword ptr [edi + 0x70]"),
    ("mov", "ecx, dword ptr [edi + 0x38]"),
    ("mov", "dword ptr [ebp - 0x1a8], ecx"),
    ("cmp", "eax, -1"),
    ("je", "0x6f32dd03"),
    ("test", "dword ptr [edi + 0x40], 0x400"),
    ("je", "0x6f32dd03"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ebp - 0x1a8], ecx"),
    ("cmp", "dword ptr [ebp + 0x1c], 0"),
    ("mov", "dword ptr [ebp - 0x118], 0"),
    ("mov", "dword ptr [ebp - 0x114], 0"),
    ("mov", "dword ptr [ebp - 0x110], 0"),
    ("mov", "dword ptr [ebp - 0x10c], 0"),
    ("je", "0x6f32dda6"),
    ("call", "0x6f323340"),
]

# SEG3 [0x6f32dd36,0x6f32de76) 102 条·尾 ret 0x18@0x6f32de73
SEG_6f32da10_C = [
    ("push", "dword ptr [ebp - 0x1b4]"),
    ("mov", "esi, eax"),
    ("lea", "ecx, [esi + 8]"),
    ("call", "0x6f1bde60"),
    ("push", "ebx"),
    ("mov", "ecx, 0x6fbe60bc"),
    ("call", "0x6f332d80"),
    ("mov", "ecx, eax"),
    ("test", "ecx, ecx"),
    ("je", "0x6f32dd80"),
    ("mov", "edx, dword ptr [edi + 0x70]"),
    ("cmp", "edx, -1"),
    ("je", "0x6f32dd80"),
    ("cmp", "edx, dword ptr [ecx + 0x1c]"),
    ("jae", "0x6f32dd80"),
    ("mov", "eax, dword ptr [ecx + 0x20]"),
    ("mov", "eax, dword ptr [eax + edx*4]"),
    ("mov", "dword ptr [esi + 0xc], eax"),
    ("mov", "edx, dword ptr [edi + 0x70]"),
    ("cmp", "edx, dword ptr [ecx + 0x2c]"),
    ("jae", "0x6f32dd87"),
    ("mov", "eax, dword ptr [ecx + 0x30]"),
    ("mov", "eax, dword ptr [eax + edx*4]"),
    ("mov", "dword ptr [esi + 0x10], eax"),
    ("jmp", "0x6f32dd8e"),
    ("mov", "dword ptr [esi + 0xc], 0xffffffff"),
    ("mov", "dword ptr [esi + 0x10], 0xbf800000"),
    ("mov", "dword ptr [ebp - 0x118], esi"),
    ("mov", "dword ptr [ebp - 0x114], esi"),
    ("mov", "dword ptr [ebp - 0x110], esi"),
    ("mov", "dword ptr [ebp - 0x10c], esi"),
    ("mov", "ecx, dword ptr [edi + 0x40]"),
    ("call", "0x6f3229f0"),
    ("mov", "esi, eax"),
    ("mov", "ecx, edi"),
    ("mov", "eax, dword ptr [ebp + 0x1c]"),
    ("neg", "eax"),
    ("push", "1"),
    ("sbb", "eax, eax"),
    ("and", "eax, 4"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0x118]"),
    ("push", "eax"),
    ("push", "0x6f989bf0"),
    ("push", "0x6f989be0"),
    ("push", "dword ptr [ebp + 0x14]"),
    ("push", "dword ptr [0x6fb69490]"),
    ("call", "0x6f324bd0"),
    ("mov", "edx, dword ptr [edi + 0x3c]"),
    ("push", "ecx"),
    ("fstp", "dword ptr [esp]"),
    ("push", "dword ptr [edi + 0x2c]"),
    ("lea", "ecx, [ebp - 0x108]"),
    ("push", "dword ptr [ebp - 0x1a8]"),
    ("push", "esi"),
    ("push", "dword ptr [ebp - 0x1b0]"),
    ("call", "0x6f144e30"),
    ("mov", "esi, eax"),
    ("test", "esi, esi"),
    ("je", "0x6f32de29"),
    ("mov", "eax, dword ptr [ebp - 0x1ac]"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [edi + 0x70], eax"),
    ("call", "0x6f33dea0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("xor", "ecx, ebp"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "0x18"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f335520"),
    ("mov", "ecx, esi"),
    ("call", "0x6f33dea0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("xor", "ecx, ebp"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "0x18"),
    ("mov", "eax, dword ptr [0x6fb69490]"),
    ("push", "0x6f989af4"),
    ("push", "0"),
    ("push", "eax"),
    ("mov", "ecx, dword ptr [eax]"),
    ("call", "dword ptr [ecx + 0xc]"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("add", "esp, 0xc"),
    ("xor", "ecx, ebp"),
    ("mov", "eax, 4"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "0x18"),
]

seq_check(seg1, SEG_6f32da10_A, "S1 SEG1 SEQ 105 条全元组对拍（[0x6f32da10,0x6f32db6a) 346B·sha %s)" % "58471f018d3627d2aca653e752fdf96882f865f38b13ba99725d5d5ae2db2ea7")
seq_check(seg2, SEG_6f32da10_B, "S1 SEG2 SEQ 110 条全元组对拍（[0x6f32db6a,0x6f32dd36) 460B·sha %s)" % "24f2030de64651c95df460a3179214d7661860afaa47f6de4cb27efaa0e8db05")
seq_check(seg3, SEG_6f32da10_C, "S1 SEG3 SEQ 102 条全元组对拍（[0x6f32dd36,0x6f32de76) 320B·sha %s)" % "338a5c710ca7ead404cc30d7e61f8d9db7fea84b4870eaf488e5665e78304bc7")
ok(seg_sha(seg1) == "58471f018d3627d2aca653e752fdf96882f865f38b13ba99725d5d5ae2db2ea7" and seg_sha(seg2) == "24f2030de64651c95df460a3179214d7661860afaa47f6de4cb27efaa0e8db05" and seg_sha(seg3) == "338a5c710ca7ead404cc30d7e61f8d9db7fea84b4870eaf488e5665e78304bc7",
   "S1 三段字节 sha256 整流锚恒等")

E8_MAIN = [
    ("0x6f32da70", "0x6f3262e0"),
    ("0x6f32da9a", "0x6f771125"),
    ("0x6f32daa7", "0x6f31fb60"),
    ("0x6f32dada", "0x6f771125"),
    ("0x6f32db41", "0x6f8806f0"),
    ("0x6f32db59", "0x6f3180b0"),
    ("0x6f32db65", "0x6f1c0130"),
    ("0x6f32dc31", "0x6f771125"),
    ("0x6f32dc42", "0x6f13faa0"),
    ("0x6f32dc64", "0x6f32ab90"),
    ("0x6f32dc71", "0x6f32a9b0"),
    ("0x6f32dc94", "0x6f7716ba"),
    ("0x6f32dcb3", "0x6f3327a0"),
    ("0x6f32dd31", "0x6f323340"),
    ("0x6f32dd41", "0x6f1bde60"),
    ("0x6f32dd4c", "0x6f332d80"),
    ("0x6f32dda9", "0x6f3229f0"),
    ("0x6f32ddd9", "0x6f324bd0"),
    ("0x6f32ddfb", "0x6f144e30"),
    ("0x6f32de11", "0x6f33dea0"),
    ("0x6f32de1e", "0x6f771125"),
    ("0x6f32de2b", "0x6f335520"),
    ("0x6f32de32", "0x6f33dea0"),
    ("0x6f32de3f", "0x6f771125"),
    ("0x6f32de6b", "0x6f771125"),
]
e8_got = [(hex(i.address), i.op_str) for i in main1 if i.mnemonic == "call" and i.bytes[0] == 0xE8]
ok(e8_got == E8_MAIN, "S1 主块 E8 census 25 站全表恒等")
vt_got = [(hex(i.address), i.op_str) for i in main1 if i.mnemonic == "call" and i.bytes[0] != 0xE8]
ok(vt_got == [("0x6f32da89", "dword ptr [ecx + 0xc]"), ("0x6f32dbf5", "dword ptr [ecx + 0xc]"),
              ("0x6f32dc1e", "dword ptr [ecx + 0xc]"), ("0x6f32de59", "dword ptr [ecx + 0xc]")],
   "S1 主块 vt+0xc 虚调恰 4 站 {0x6f32da89/0x6f32dbf5/0x6f32dc1e/0x6f32de59}")
tset = {}
for a, t in e8_got:
    tset[t] = tset.get(t, 0) + 1
ok(tset.get("0x6f13faa0", 0) == 1, "S1 callee join 0x6f13faa0 声音对象 ctor（E-0129 事实③ callers-7 既档 join）")
ok(tset.get("0x6f3262e0", 0) == 1, "S1 callee join 0x6f3262e0（E-0283 callers 恰含播放核 join）")
ok(tset.get("0x6f335520", 0) == 1, "S1 callee join 0x6f335520 负缓存插入（E-0151『live insert path in-place in play core』join）")
ok(tset.get("0x6f324bd0", 0) == 1 and tset.get("0x6f144e30", 0) == 1,
   "S1 callee join 0x6f324bd0 垫帧穿透＋0x6f144e30 深栈帧终端（battle R415 静态回调表 0x6f989bf0 消费对 join）")
ok(tset.get("0x6f33dea0", 0) == 2, "S1 callee join 0x6f33dea0 返码折叠器恰 2 站（R415 ⑤d join）")
ok(tset.get("0x6f771125", 0) == 6, "S1 stack cookie 0x6f771125 __security_check_cookie 恰 6 站（R200 SDB2B 定谳① join）")
ok([hex(i.address) for i in main1 if "0x6f989bf0" in i.op_str] == ["0x6f32ddc6"],
   "S1 push 0x6f989bf0 指令站恰 1＝0x6f32ddc6（imm 场 0x6f32ddc7＝battle R415 ② 读站口径对合·lesson 152 imm 场≠指令起点）")
pin(0x6f32ddcb, "68e09b986f", "S1 push 0x6f989be0 int 表对站 0x6f32ddcb（battle R415『push 表; push int 表』对 join）")

out("")
out("== S1b FUN_6f32de80 环境音源销旧序列独立体新钉（R415 ⑤b 合并读数勘正候选主体） ==")
fin = walk_range(0x6f32de80, 0x6f32deaa)
ok(len(fin) == 9 and sum(i.size for i in fin) == 0x2A,
   "S1b 独立体 extent=0x2A/9 条 [0x6f32de80,0x6f32deaa)（主块分支零进入＋独立 E8 进入通道）")

# SEG4 FUN_6f32de80 环境音源销旧序列体 [0x6f32de80,0x6f32deaa) 9 条
SEG_6f32de80_fin = [
    ("mov", "ecx, dword ptr [0x6fbe5b60]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f32dea9"),
    ("mov", "edx, 1"),
    ("call", "0x6f33d940"),
    ("mov", "ecx, dword ptr [0x6fbe5b60]"),
    ("call", "0x6f33a300"),
    ("mov", "dword ptr [0x6fbe5b60], 0"),
    ("ret", ""),
]

seq_check(fin, SEG_6f32de80_fin, "S1b 独立体 SEQ 9 条全元组对拍（sha %s)" % "29e4ff600c20a8d5a139398fe3ac046e8169ab3dce39d93429fe1657dbb8504d")
ok(rdva(0x6f32dea9, 1) == b"\xc3" and rdva(0x6f32deaa, 6) == b"\xcc" * 6,
   "S1b 尾裸 ret@0x6f32dea9＋垫 6cc（下一体 0x6f32deb0 起）")
e8in = e8_into_region(0x6f32de80, 0x6f32dea9)
ok(e8in == [(0x6f33b07f, 0x6f32de80)], "S1b 独立体进入通道 E8 恰 1 站 0x6f33b07f→0x6f32de80（恰 1＝独立体判据②）")
host = walk_range(0x6f33b050, 0x6f33b11a)
ok(len(host) == 71 and [i.address for i in host].count(0x6f33b07f) == 1,
   "S1b 站宿主＝FUN_6f33b050 [0x6f33b050,0x6f33b11a) 71 条·站 0x6f33b07f∈体（线性包含核验）")
ok(sum(i.size for i in host) == 0x6f33b11a - 0x6f33b050, "S1b 宿主体字节守恒 0xCA")

out("S1 定谳＝①FUN_6f32da10 真体界 [0x6f32da10,0x6f32de76) 1126B/317 条·6 站 ret 0x18（5 早退＋尾）·垫 10cc；"
    "②0x6f32de80 起 0x2A/9 条独立体＝环境音源销旧序列（[0x6fbe5b60] 门→0x6f33d940(EDX=1)→0x6f33a300→清零→ret"
    "·E-0279 ptm callee FUN_6f33bb90『销旧』同型 join＋E-0129 环4 FUN_6f33d870 音乐全停同型 join）·caller E8 恰 1 站"
    "0x6f33b07f∈FUN_6f33b050〔0xCA/71 条·新 extent〕＝**R415 ⑤b『真体界 [0x6f32da10,0x6f32dea9) 1178B/336 条』"
    "合并读数勘正候选（336=317+10 int3 垫+9·两体合并·历史节原文不回改·机器读数为准）**；③拆段 SEQ 三段＋独立体 SEQ 全元组对拍闭合"
    "＝E-0246 批 u 沿留①就此闭合。")

# ============ S2 面② FUN_6f351690 this 归属＝CGameUI vt[3] 分发体尾跳链机器闭 ============
out("")
out("== S2 面② CGameUI 主 vt[3]＝事件分发体 FUN_6f3519c0（跳表 33 项·id0 臂→0x6f351690） ==")
vt5 = dict(("vt[%d]" % k, u32va(0x6f98c3ec + 4 * k)) for k in range(5))
ok([vt5[k] for k in ("vt[0]", "vt[1]", "vt[2]", "vt[3]", "vt[4]")]
   == [0x6f031fb0, 0x6f34cbc0, 0x6f056af0, 0x6f3519c0, 0x6f0991f0],
   "S2 CGameUI 主 vt 0x6f98c3ec 槽值表 {vt0=0x6f031fb0/vt1=0x6f34cbc0〔批 u 复位体 caller join〕/vt2=0x6f056af0"
   "〔e0168 派发环 join〕/**vt3=0x6f3519c0**〔本窗分发体〕/vt4=0x6f0991f0}（批 u S2 槽值 join 复钉）")
pin(0x6f3519ba, "cc" * 6, "S2 FUN_6f351690 垫 6cc [0x6f3519ba,0x6f3519c0)（批 u extent join 尾）")
pin(0x6f3519c0, "558bec", "S2 分发体序言 push ebp;mov ebp,esp @0x6f3519c0＝vt[3] 槽值直落")

p1 = walk_range(0x6f3519c0, 0x6f351bec)
ok(len(p1) == 176 and sum(i.size for i in p1) == 0x22C,
   "S2 分发体 P1 [0x6f3519c0,0x6f351bec) 0x22C/176 条（序言+界检+33 事件臂+域臂）")

# DISP P1 [0x6f3519c0,0x6f351bec) 序言+界检+33 臂+域臂
DISP_6f3519c0_P1 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "edx, dword ptr [ebp + 8]"),
    ("mov", "eax, dword ptr [edx + 8]"),
    ("cmp", "eax, 0x10065"),
    ("ja", "0x6f351b18"),
    ("cmp", "eax, 0x10064"),
    ("jae", "0x6f351b93"),
    ("cmp", "eax, 0x20"),
    ("ja", "0x6f351bd1"),
    ("jmp", "dword ptr [eax*4 + 0x6f351bec]"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f351c70"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353490"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f351980"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353090"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f352d30"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f352fe0"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353040"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f352dc0"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f352fa0"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f351ec0"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f351690"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f3515c0"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f3514d0"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353370"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353180"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353530"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353330"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f351f50"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f352000"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f351fb0"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f3535c0"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353560"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f3531b0"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f352050"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f351f40"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f3532c0"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353300"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353280"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353320"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353310"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353220"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f353450"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f351290"),
    ("cmp", "eax, 0x1a0068"),
    ("ja", "0x6f351b7c"),
    ("je", "0x6f351b93"),
    ("cmp", "eax, 0x5006e"),
    ("ja", "0x6f351b57"),
    ("je", "0x6f351b93"),
    ("cmp", "eax, 0x50065"),
    ("ja", "0x6f351bd1"),
    ("cmp", "eax, 0x50064"),
    ("jae", "0x6f351b93"),
    ("cmp", "eax, 0x30064"),
    ("jb", "0x6f351bd1"),
    ("cmp", "eax, 0x30067"),
    ("jbe", "0x6f351b93"),
    ("mov", "eax, 1"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("cmp", "eax, 0x1a0065"),
    ("ja", "0x6f351bd1"),
    ("cmp", "eax, 0x1a0064"),
    ("jae", "0x6f351b93"),
    ("cmp", "eax, 0xf0101"),
    ("jb", "0x6f351bd1"),
    ("cmp", "eax, 0xf0102"),
    ("jbe", "0x6f351b93"),
    ("mov", "eax, 1"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("cmp", "eax, 0x40060064"),
    ("ja", "0x6f351bc7"),
    ("je", "0x6f351bbe"),
    ("cmp", "eax, 0x40040065"),
    ("je", "0x6f351bb5"),
    ("cmp", "eax, 0x400500c9"),
    ("jne", "0x6f351bd1"),
    ("cmp", "dword ptr [ecx + 0x1ac], 0"),
    ("jne", "0x6f351ba2"),
    ("xor", "eax, eax"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("mov", "ecx, dword ptr [ecx + 0x1b4]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f351bd1"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "dword ptr [eax + 0xc]"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f351d50"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f3520f0"),
    ("sub", "eax, 0x40060066"),
    ("je", "0x6f351be3"),
    ("dec", "eax"),
    ("je", "0x6f351bda"),
    ("mov", "eax, 1"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f3512d0"),
    ("mov", "dword ptr [ebp + 8], edx"),
    ("pop", "ebp"),
    ("jmp", "0x6f352790"),
]

seq_check(p1, DISP_6f3519c0_P1, "S2 分发体 P1 SEQ 176 条全元组对拍（sha %s)" % "7c69732840862aaa9a2c8ec37fdf4bb83645e9664a35fcae68143dfb6471e3e0")
ok(seg_sha(p1) == "7c69732840862aaa9a2c8ec37fdf4bb83645e9664a35fcae68143dfb6471e3e0", "S2 P1 字节 sha256 整流锚恒等")

tbl = [u32va(0x6f351bec + 4 * k) for k in range(33)]
JUMPTBL = ["0x6f351a49", "0x6f351a52", "0x6f351a5b", "0x6f351a6d", "0x6f351a76", "0x6f351a7f", "0x6f351a64", "0x6f351a88", "0x6f351a91", "0x6f351a9a", "0x6f351aa3", "0x6f351aac", "0x6f351ab5", "0x6f351abe", "0x6f351ac7", "0x6f351afd", "0x6f351ad0", "0x6f351ad9", "0x6f351ae2", "0x6f351aeb", "0x6f351af4", "0x6f351a25", "0x6f351a0a", "0x6f351a13", "0x6f351a1c", "0x6f351a2e", "0x6f351a37", "0x6f351a40", "0x6f3519ef", "0x6f3519f8", "0x6f351a01", "0x6f351b0f", "0x6f351b06"]
ok([hex(v) for v in tbl] == JUMPTBL, "S2 跳表 @0x6f351bec 33 项全值恒等（id 0..0x20）")
arm_starts = [0x6f3519ef + 9 * k for k in range(33)]
ok(set(tbl) == set(arm_starts) and len(set(tbl)) == 33,
   "S2 跳表＝33 臂起点集双射（臂 stride 9B: mov [ebp+8],edx; pop ebp; jmp rel32）")
ok(tbl[0] == 0x6f351a49, "S2 tbl[0]（id 0）＝0x6f351a49")
ok(tbl[28] == 0x6f3519ef, "S2 tbl[28]（id 0x1c）＝0x6f3519ef→P3 处理块")
ok(not (0x6f001000 <= u32va(0x6f351c70) < 0x6f950000),
   "S2 跳表界完整性：tbl[33] 位（0x6f351c70）非代码指针＝表恰 33 项 [0x6f351bec,0x6f351c70)")
pin(0x6f351a49, "8955085de93efcffff", "S2 id0 臂字节钉 @0x6f351a49＝mov [ebp+8],edx; pop ebp; jmp rel32")
ok(0x6f351a52 + struct.unpack("<i", rdva(0x6f351a4e, 4))[0] == 0x6f351690,
   "S2 id0 臂 E9 rel32 目标＝0x6f351690（跳表 id0→臂→尾跳 FUN_6f351690）")
pre_arm = walk_range(0x6f3519c0, 0x6f351a52)
ecxw = [i for i in pre_arm if i.op_str.split(", ")[0] == "ecx" and i.mnemonic in
        ("mov", "lea", "xor", "add", "sub", "and", "or", "pop", "inc", "dec")]
ok(len(pre_arm) == 44 and not ecxw,
   "S2 入臂前 44 条零 ECX 写站（vt[3] 派发 ECX=this 全程保持）")
ok(e9_census(0x6f351690) == [0x6f351a4d],
   "S2 全 .text E9→0x6f351690 恰 1 站 0x6f351a4d（批 u caller 三通道 join 复钉·唯一入口=id0 臂）")

p3 = walk_range(0x6f351c70, 0x6f351d42)
ok(len(p3) == 49 and sum(i.size for i in p3) == 0xD2,
   "S2 分发体 P3 [0x6f351c70,0x6f351d42) 0xD2/49 条＝id0x1c 处理块（跳表后唯一直落代码区·E9@0x6f3519f3 臂靶 0x6f351c70）")

# DISP P3 [0x6f351c70,0x6f351d42) id0x1c 处理块
DISP_6f3519c0_P3 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("mov", "eax, dword ptr [esi + 0x41c]"),
    ("cmp", "byte ptr [eax + 0xac], 0xff"),
    ("jae", "0x6f351ca7"),
    ("mov", "ecx, dword ptr [esi + 0x3f4]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd0]"),
    ("mov", "ecx, dword ptr [esi + 0x41c]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd0]"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", "4"),
    ("push", "0"),
    ("call", "0x6f354fc0"),
    ("mov", "eax, dword ptr [esi + 0x3c0]"),
    ("mov", "dword ptr [eax + 0x624], 1"),
    ("mov", "dword ptr [eax + 0x61c], 1"),
    ("mov", "ecx, dword ptr [esi + 0x3f4]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd4]"),
    ("mov", "ecx, dword ptr [esi + 0x3ec]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "dword ptr [ecx + 0x90], 1"),
    ("call", "dword ptr [eax + 0x68]"),
    ("mov", "ecx, dword ptr [esi + 0x3f0]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "dword ptr [ecx + 0x90], 1"),
    ("call", "dword ptr [eax + 0x68]"),
    ("mov", "ecx, dword ptr [esi + 0x3e4]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "dword ptr [ecx + 0x90], 1"),
    ("call", "dword ptr [eax + 0x68]"),
    ("mov", "eax, dword ptr [esi + 0x3ac]"),
    ("test", "eax, eax"),
    ("je", "0x6f351d27"),
    ("push", "eax"),
    ("mov", "ecx, esi"),
    ("call", "0x6f356bf0"),
    ("mov", "eax, dword ptr [esi + 0x3a8]"),
    ("test", "eax, eax"),
    ("je", "0x6f351d39"),
    ("push", "eax"),
    ("mov", "ecx, esi"),
    ("call", "0x6f356900"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", "4"),
]

seq_check(p3, DISP_6f3519c0_P3, "S2 分发体 P3 SEQ 49 条全元组对拍（sha %s)" % "30bcb9573153b2ca7a45191e70106a394914e71514a0f8153e20656100e4760b")
ok(seg_sha(p3) == "30bcb9573153b2ca7a45191e70106a394914e71514a0f8153e20656100e4760b", "S2 P3 字节 sha256 整流锚恒等")
ok(rdva(0x6f351d42, 14) == b"\xcc" * 14,
   "S2 P3 尾垫 14cc [0x6f351d42,0x6f351d50)（0x6f351d50＝臂靶下一体序言 55 8b ec）")
ok(e8_census(0x6f3519c0) == [], "S2 分发体直接 E8 callers 全零（纯 vt[3] 虚调间接面·E-0244『fire→屏槽3』既档 join）")

colv, sigv, tdv, namev = u32va(0x6f98c3ec - 4), u32va(u32va(0x6f98c3ec - 4)), u32va(u32va(0x6f98c3ec - 4) + 12), cstr(u32va(u32va(0x6f98c3ec - 4) + 12) + 8)
ok((hex(colv), sigv, hex(tdv), namev) == ("0x6fa8672c", 0, "0x6fb8d614", ".?AVCGameUI@@"),
   "S2 COL→TD 走查 vt 0x6f98c3ec→COL 0x6fa8672c sig=0→TD 0x6fb8d614→'.?AVCGameUI@@'（批 t 事实④ join 复钉）")

out("")
out("== S2b FUN_6f351690 复钉＋this 归属定谳 ==")
b690 = walk_range(0x6f351690, 0x6f3519ba)
ok(len(b690) == 243 and sum(i.size for i in b690) == 0x32A and seg_sha(b690) == "51890878216d212e7d335cf95d25c8a8fcb1587771c41d061ea69e04855b1940",
   "S2b FUN_6f351690 extent=0x32A/243 条/体 sha 51890878…1940 复钉（批 u S3 join·垫 6cc 前钉）")
pin(0x6f35199c, "898180010000", "S2b 写站 0x6f35199c＝mov dword [ecx+0x180],eax（ECX=this 形·[CGameUI+0x180] 批 t⑤ join）")
pin(0x6f351982, "83b98001000002", "S2b 读站 0x6f351982＝cmp dword [ecx+0x180],2（==2 门）")
pin(0x6f35198a, "8bb100040000", "S2b 读站 0x6f35198a＝mov esi,[ecx+0x400]（[CGameUI+0x400] 旁路字幕帧槽·批 t⑤ join）")
B690_E8 = {
    "0x6f039860": 1,
    "0x6f1205d4": 1,
    "0x6f120634": 1,
    "0x6f1206e2": 1,
    "0x6f179c60": 1,
    "0x6f18cb00": 1,
    "0x6f1c3330": 4,
    "0x6f1c4fb0": 1,
    "0x6f23de10": 1,
    "0x6f241ea0": 1,
    "0x6f2a2300": 1,
    "0x6f302060": 1,
    "0x6f30db40": 1,
    "0x6f30e2d0": 1,
    "0x6f30e910": 1,
    "0x6f349820": 2,
    "0x6f349840": 1,
    "0x6f34dfa0": 1,
    "0x6f350af0": 1,
    "0x6f354700": 1,
    "0x6f355cf0": 1,
    "0x6f38d030": 1,
    "0x6f392060": 1,
    "0x6f399430": 1,
    "0x6f399630": 1,
    "0x6f771125": 1,
}
from collections import Counter
cnt = Counter(i.op_str for i in b690 if i.mnemonic == "call" and i.bytes[0] == 0xE8)
ok(dict(cnt) == B690_E8, "S2b FUN_6f351690 E8 目标多重集恒等（%d 目标族）" % len(B690_E8))
ok([hex(i.address) for i in b690 if i.op_str == "0x6f392060"] == ["0x6f3518d1"],
   "S2b call 0x6f392060 恰 1 站 0x6f3518d1（e0333 ⑦ callers 表 join·CGameUI ctor 同为 co-caller）")
ok([hex(i.address) for i in b690 if i.op_str == "0x6f1c3330"] == ["0x6f351806", "0x6f3518ac", "0x6f35190b", "0x6f351928"],
   "S2b call 0x6f1c3330 恰 4 站 {0x6f351806/0x6f3518ac/0x6f35190b/0x6f351928}（e0256 procedure_callers 表 join·CGameState 槽取值器）")

out("S2 定谳＝**FUN_6f351690 this 归属＝CGameUI** 机器闭：①CGameUI 主 vt[3] 槽＝FUN_6f3519c0 事件分发体"
    "〔0x22C/176 条 P1＋跳表 33 项＋0xD2/49 条 P3·extent [0x6f3519c0,0x6f351d42)·E8 callers 全零＝纯虚调面〕；"
    "②分发体读 [arg1+8] 事件 id·cmp 界检 {0..0x20 跳表/0x10064·0x10065 特支/>0x10065 域臂}·**id 0→跳表项 tbl[0]=0x6f351a49"
    "→臂 `mov [ebp+8],edx; pop ebp; jmp 0x6f351690`**〔全 .text E9→0x6f351690 唯一站〕；③入臂前 44 条零 ECX 写"
    "＝vt 派发 ECX=this 全程保持·尾跳链直达；④COL→TD '.?AVCGameUI@@'（批 t④ join）；⑤体内 [ecx+0x180] 写站 0x6f35199c"
    "＋[ecx+0x400] 字幕帧槽读（批 t⑤ join）＝CGameUI 域自洽＝**E-0246 批 u 沿留②就此闭合（尾跳 thunk 靶形解明＝id0 事件臂宿主）**。")

# ============ S3 面⑤ fn 表三锚语义＝C++ 虚调分发域 ============
out("")
out("== S3 面⑤ fn 表三锚＝CStatBar/CHeroLevelBar vt[13]＋CLogDialog vt[58]（COL→TD 定名） ==")
for tag, coladdr, vtbase, td, nm in [
    ("alpha", 0x6fa8814c, 0x6f98f52c, "0x6fb8e4d8", ".?AVCStatBar@@"),
    ("beta", 0x6fa888f4, 0x6f991010, "0x6fb8e780", ".?AVCHeroLevelBar@@"),
    ("gamma", 0x6fa883fc, 0x6f98fa34, "0x6fb8e5c8", ".?AVCLogDialog@@"),
]:
    got_col = u32va(vtbase - 4)
    got_sig = u32va(got_col)
    got_td = u32va(got_col + 12)
    got_nm = cstr(got_td + 8)
    ok((hex(got_col), got_sig, hex(got_td), got_nm) == (hex(coladdr), 0, td, nm),
       "S3 COL→TD %s 表基 0x%08x→COL 0x%08x sig=0→TD %s→'%s'" % (tag, vtbase, coladdr, td, nm))
ok(u32va(0x6f98f560) == 0x6f3a49c0 and u32va(0x6f991044) == 0x6f3a49c0,
   "S3 锚甲/锚乙＝CStatBar vt[13](+0x34)@0x6f98f560＝CHeroLevelBar vt[13]@0x6f991044＝0x6f3a49c0（e0264 D1c『每帧更新体』"
   "既档 join 复钉＋β 侧同体共享新钉＝批 t『双表登记形』解明）")
ok(u32va(0x6f98fb1c) == 0x6f39d750,
   "S3 锚丙＝CLogDialog vt[58](+0xE8)@0x6f98fb1c＝0x6f39d750（E-0209 槽值既档 join 复钉·n=59 主表尾槽）")
ab = []
for k in range(32):
    a = u32va(0x6f98f52c + 4 * k)
    b = u32va(0x6f991010 + 4 * k)
    if a != b:
        ab.append((k, hex(a), hex(b)))
ok(ab == [(2, "0x6f38b310", "0x6f38a480"), (9, "0x6f0b9650", "0x6f395a80"), (23, "0x6f0b9a70", "0x6f3a2290")],
   "S3 CStatBar/CHeroLevelBar 32 槽差分恰 3 槽 {2,9,23}·余 29 槽同值（槽23 差值 0x6f3a2290＝e0333 表既档 join·兄弟类继承形）")

out("")
out("== S3b CLogDialog vt[58] own-body（0x6f39d750·无缝带） ==")
gam = walk_range(0x6f39d750, 0x6f39d7a8)
ok(len(gam) == 35 and sum(i.size for i in gam) == 0x58,
   "S3b own-body extent=0x58/35 条 [0x6f39d750,0x6f39d7a8)（批 t③『静态不可达』真入口体级新钉）")

# CLogDialog vt[58] own-body [0x6f39d750,0x6f39d7a8) 0x58/35 条
GAMMA_6f39d750 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ebx"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [ebp + 8]"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("lea", "ebx, [edi + 0x170]"),
    ("cmp", "ebx, esi"),
    ("je", "0x6f39d772"),
    ("push", "dword ptr [esi + 8]"),
    ("mov", "ecx, ebx"),
    ("push", "dword ptr [esi + 4]"),
    ("call", "0x6f3ae960"),
    ("mov", "eax, dword ptr [esi + 0xc]"),
    ("mov", "dword ptr [ebx + 0xc], eax"),
    ("mov", "ebx, dword ptr [edi + 0x174]"),
    ("test", "ebx, ebx"),
    ("je", "0x6f39d7a1"),
    ("xor", "esi, esi"),
    ("mov", "ecx, dword ptr [edi + 0x178]"),
    ("add", "ecx, esi"),
    ("push", "0"),
    ("call", "0x6f050d00"),
    ("push", "eax"),
    ("mov", "ecx, edi"),
    ("call", "0x6f38d3c0"),
    ("add", "esi, 0xc"),
    ("dec", "ebx"),
    ("jne", "0x6f39d784"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
]

seq_check(gam, GAMMA_6f39d750, "S3b SEQ 35 条全元组对拍（sha %s)" % "f5bdc72250b444cabcaa1459ed46e21fe04a2a867994e3b95b9a4127e4f27221")
ok(seg_sha(gam) == "f5bdc72250b444cabcaa1459ed46e21fe04a2a867994e3b95b9a4127e4f27221", "S3b 字节 sha256 整流锚恒等")
gcal = [(hex(i.address), i.op_str) for i in gam if i.mnemonic == "call"]
ok(gcal == [("0x6f39d76d", "0x6f3ae960"), ("0x6f39d78e", "0x6f050d00"), ("0x6f39d796", "0x6f38d3c0")],
   "S3b callees 恰 3 {0x6f3ae960/0x6f050d00/**0x6f38d3c0**}（0x6f38d3c0＝批 s S2『写文本提交体』join＝slot58 文本提交路）")
ok([hex(i.address) for i in gam if i.mnemonic.startswith("ret")] == ["0x6f39d7a5"],
   "S3b 尾 ret 4@0x6f39d7a5")
ok(rdva(0x6f39d7a8, 8) == b"\xcc" * 8 and rdva(0x6f39d7b0, 8) == bytes.fromhex("558bec81ec040800"),
   "S3b 垫 8cc→下一体 0x6f39d7b0 序言 55 8b ec（0x804 栈帧）")

out("")
out("== S3c CStatBar/CHeroLevelBar vt[13] own-body（0x6f3a49c0·无缝带） ==")
alp = walk_range(0x6f3a49c0, 0x6f3a4a1b)
ok(len(alp) == 24 and sum(i.size for i in alp) == 0x5B,
   "S3c own-body extent=0x5B/24 条 [0x6f3a49c0,0x6f3a4a1b)（e0264 D1c 每帧更新体·extent 级新钉）")

# CStatBar/CHeroLevelBar vt[13] own-body [0x6f3a49c0,0x6f3a4a1b) 0x5B/24 条
ALPHA_6f3a49c0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("movss", "xmm0, dword ptr [ebp + 8]"),
    ("push", "esi"),
    ("push", "ecx"),
    ("mov", "esi, ecx"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bc0c0"),
    ("movss", "xmm0, dword ptr [esi + 0x150]"),
    ("subss", "xmm0, dword ptr [ebp + 8]"),
    ("comiss", "xmm0, dword ptr [0x6f950d84]"),
    ("movss", "dword ptr [esi + 0x150], xmm0"),
    ("ja", "0x6f3a4a0b"),
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("push", "dword ptr [esi + 0x154]"),
    ("mov", "dword ptr [esi + 0x150], 0x3e800000"),
    ("call", "dword ptr [eax + 0x78]"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("call", "0x6f392990"),
    ("mov", "eax, 1"),
    ("ret", ""),
]

seq_check(alp, ALPHA_6f3a49c0, "S3c SEQ 24 条全元组对拍（sha %s)" % "c946df1bcc35bcfc1fb423dd0f95df7e34e3e3f5849ecf272085b5df2effcd37")
ok(seg_sha(alp) == "c946df1bcc35bcfc1fb423dd0f95df7e34e3e3f5849ecf272085b5df2effcd37", "S3c 字节 sha256 整流锚恒等")
ok([(hex(i.address), i.mnemonic + " " + i.op_str) for i in alp if i.mnemonic.startswith("ret")]
   == [("0x6f3a4a0d", "ret 4"), ("0x6f3a4a1a", "ret ")],
   "S3c 双 ret（早退 ret 4@0x6f3a4a0d＋尾裸 ret@0x6f3a4a1a·无缝带内连续·裸助记符尾空格照实）")
ok(rdva(0x6f3a4a1b, 5) == b"\xcc" * 5, "S3c 尾垫 5cc")

out("")
out("== S3d ctor 虚表落位站（imm32 census） ==")
for vt, expect, label in [
    (0x6f98fa34, ["0x6f3820e4"], "CLogDialog 主 vt 落位站 0x6f3820e4（E-0083 text_refs join·ctor FUN_6f3820d0）"),
    (0x6f991010, ["0x6f380da3"], "CHeroLevelBar vt 落位站 0x6f380da3（E-0209 ctor 0x6f380d60 join）"),
    (0x6f98f52c, ["0x6f383f96"], "CStatBar vt 落位站 0x6f383f96（∈FUN_6f383f60＝E-0209『CHeroLevelBar 基构造 0x6f383f60』join＝CStatBar ctor）"),
]:
    needle = struct.pack("<I", vt)
    hits = []
    j = 0
    n = len(tbody)
    while j < n - 4:
        if tbody[j:j + 4] == needle:
            hits.append(TEXT_VA0 + j)
        j += 1
    ok([hex(h) for h in hits] == expect, "S3d " + label)

out("S3 定谳＝**fn 表三锚语义＝C++ 虚调分发域**（批 t③『静态不可达』根因定谳＝普通虚调用 call [vt+slot*4]，"
    "非独立分发表）：①锚 0x6f98f560＝**CStatBar 主 vt[13]**（COL 0x6fa8814c·32 槽·slot13=0x6f3a49c0＝每帧更新体"
    "〔E-0264 D1c 既档 join〕）；②锚 0x6f991044＝**CHeroLevelBar 主 vt[13]**（COL 0x6fa888f4·32 槽·同体 0x6f3a49c0"
    "＝基类 slot13 继承共享·两表差分恰 3 槽 {2,9,23}）；③锚 0x6f98fb1c＝**CLogDialog 主 vt[58]**（COL 0x6fa883fc·"
    "59 槽主表尾槽·0x6f39d750 own-body 0x58/35 条新钉＝文本提交路〔callees {0x6f3ae960/0x6f050d00/0x6f38d3c0 批 s join}〕）；"
    "④三 ctor 落位站 {0x6f3820e4/0x6f380da3/0x6f383f96} 恰 1 各＝E-0083/E-0209 既档 join＋CStatBar ctor=FUN_6f383f60 新钉"
    "＝**E-0246 批 u 沿留⑥（R485 ⑤）就此闭合**。")

# ============ S4 汇总 ============
out("")
out("== S4 批 v 汇总＝勘正候选与沿留移交 ==")
out("勘正候选一笔（历史节原文不回改·机器读数为准）：R415 ⑤b『FUN_6f32da10 真体界 [0x6f32da10,0x6f32dea9) 1178B/336 条』"
    "＝合并读数勘正候选→真体界 [0x6f32da10,0x6f32de76) 1126B/317 条（6 站 ret 0x18·垫 10cc）＋0x6f32de80 起环境音源销旧序列"
    "独立体 0x2A/9 条（E8 恰 1 站 0x6f33b07f∈FUN_6f33b050·E-0279 销旧同型 join）。")
out("沿留移交（R487 起·按需域窗）：①分发体 id 表语义余面＝id 0..0x20 逐 id 臂宿主 own-body 族 33 件（本窗只闭 id0 臂"
    "0x6f351690 与 id0x1c 臂 P3 处理块 extent·余臂靶清单在摘要 arm_targets）②0x10064/0x10065 特支与 >0x10065 域臂宿主"
    "{0x6f351d50/0x6f3520f0/0x6f3512d0/0x6f352790} own-body（按需）③FUN_6f33b050 own-body 逐句（extent 已钉 0xCA/71 条）"
    "④CLogDialog slot58 文本提交路的 arg1 载荷语义（0x6f3ae960/0x6f050d00 own-body 按需）⑤批 u 沿留③ 71 件 callee 族承原样"
    "（只在被消费时再取证）⑥偏好 0x21 'nomidi' 消费面＝归偏好域窗承令 ⑦R480①②/R477①②/R478①③④⑦ 承原样。")

digest = hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()
out("")
out("summary sha256: %s" % digest)
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write("\n".join(lines) + "\n")
print("SUMMARY WRITTEN: %s (%d bytes)  npass=%d" % (SUMMARY, os.path.getsize(SUMMARY), npass))
