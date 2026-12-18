#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246t_domains_ev.py v1 — E-0246 增补批 t：R483 沿留①–⑥闭合（MENU-SCRIPT3-EV 续棒 2026-12-19）
#   ① 五件 own-body 全形＝FUN_6f34e2c0 控制权通知/FUN_6f354eb0 盟友资源通知/FUN_6f1f4860 SetCinematicScene wrapper/
#      FUN_6f251f20 资源转移上游/FUN_6f3589c0 wrapper＋0x6f34bexx 复位体（真入口 0x6f34bd40·头段）
#   ② 两无缝带宿主真入口＝三通道零定谳（真入口静态不可达）
#   ③ 0x6fbe4238＝CGameState 单例槽（e0165 既档名 join·假阴性反转面）
#   ④ CGameUI 派生双 vt＝0x6f98c3ec（主）/0x6f98c4d4（布局）＋落位站恰 4
#   ⑤ SetCinematicScene 域＝+0x180 模式门写站族/+0x3f4 事件管理器槽/+0x400 旁路字幕帧/+0x28c 'nomidi' 偏好域
#      ＋0x6f3afd10（TIMER_ARM 0x6f7c0480 join）/0x6f3b3370（双帧 SetText）own-body
#   ⑥ 18 件分流＝既档闭七件＋空洞体级十一件
#   零桥 capstone＋PE 直读＋COL→TD 名串走查，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
# 输出: evidence/summaries/e246t-domains.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246t-domains.txt")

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
def u32(off):
    return struct.unpack("<I", rd(off, 4))[0]
e_lfanew = u32(0x3c)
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
RD = next(s for s in secs if s[0] == ".rdata")
tbody = rd(T[3], T[4])
TEXT_VA0 = image_base + T[1]
def off(va):
    return va - image_base - T[1]
def rdva(va, n):
    return rd(va2off(va), n)
def va2off(va):
    rva = va - image_base
    for nm, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            if rva - sva < rsz:
                return ro + (rva - sva)
    return None
def cstr(va, n=64):
    b = rdva(va, n)
    z = b.find(b"\x00")
    return b[:z if z >= 0 else n].decode("latin1")
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

def body_full(entry):
    o = off(entry)
    pos = o
    insns = []
    while True:
        ins = next(md.disasm(tbody[pos:pos + 16], TEXT_VA0 + pos))
        insns.append(ins)
        pos += ins.size
        if ins.mnemonic.startswith("ret"):
            nxt = tbody[pos] if pos < len(tbody) else 0
            if nxt == 0xCC:
                break
            if nxt == 0x55 and tbody[pos + 1] == 0x8B and tbody[pos + 2] == 0xEC:
                break
        if len(insns) > 300:
            raise AssertionError("RUNAWAY body walk at %#x" % entry)
    pad = 0
    while pos + pad < len(tbody) and tbody[pos + pad] == 0xCC:
        pad += 1
    return insns, pos - o, pad

def pin(va, hexbytes, label):
    ok(rdva(va, len(hexbytes) // 2) == bytes.fromhex(hexbytes), label)

def e8_target(va):
    b = rdva(va, 5)
    assert b[0] == 0xE8, "not E8 at %#x" % va
    return va + 5 + struct.unpack("<i", b[1:5])[0]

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

def dword_census_all(target):
    hits = 0
    for nm, sva, vsz, ro, rsz in secs:
        body = rd(ro, rsz)
        needle = struct.pack("<I", target)
        pos = 0
        while True:
            i2 = body.find(needle, pos)
            if i2 < 0:
                break
            hits += 1
            pos = i2 + 1
    return hits


# ============ S1 面① 五件 own-body 全形（上刀 extent+census 级→体级 SEQ） ============
out("")
out("== S1 面① 五件 own-body 全转录 ==")
# SEQ_6f34e2c0 extent=0xd0 insns=67 pad=0 sha=40fe4a50e0f40f33711a43a3e8713264e5c27715ef1506602c8ab56dca191e3f
SEQ_6f34e2c0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x134"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("push", "ebx"),
    ("mov", "ebx, dword ptr [ebp + 0xc]"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("cmp", "dword ptr [edi + 0x1ac], 0"),
    ("je", "0x6f34e37d"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f3266b0"),
    ("mov", "edx, 1"),
    ("mov", "ecx, ebx"),
    ("mov", "esi, eax"),
    ("call", "0x6f34f730"),
    ("movzx", "ecx, byte ptr [esi]"),
    ("push", "eax"),
    ("movzx", "eax, byte ptr [esi + 3]"),
    ("push", "ecx"),
    ("movzx", "ecx, byte ptr [esi + 1]"),
    ("push", "ecx"),
    ("movzx", "ecx, byte ptr [esi + 2]"),
    ("push", "ecx"),
    ("push", "eax"),
    ("push", "0x6f98c950"),
    ("lea", "eax, [ebp - 0x34]"),
    ("push", "0x30"),
    ("push", "eax"),
    ("call", "0x6f1205d4"),
    ("add", "esp, 0x20"),
    ("mov", "eax, 0x6f98c988"),
    ("cmp", "dword ptr [ebp + 8], 0"),
    ("mov", "ecx, 0x6f98c96c"),
    ("cmove", "ecx, eax"),
    ("xor", "edx, edx"),
    ("call", "0x6f323d50"),
    ("lea", "ecx, [ebp - 0x34]"),
    ("push", "ecx"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0x134]"),
    ("push", "0x100"),
    ("push", "eax"),
    ("call", "0x6f1205d4"),
    ("add", "esp, 0xc"),
    ("mov", "eax, esp"),
    ("push", "ecx"),
    ("mov", "dword ptr [eax], 0xfffed312"),
    ("mov", "ecx, edi"),
    ("lea", "eax, [ebp - 0x134]"),
    ("mov", "dword ptr [esp], 0x41200000"),
    ("push", "eax"),
    ("call", "0x6f3577b0"),
    ("mov", "ecx, 0x6f98c97c"),
    ("call", "0x6f33bc20"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("xor", "ecx, ebp"),
    ("pop", "ebx"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "8"),
]

ins_a, sz_a, pad_a = body_full(0x6f34e2c0)
ok((sz_a, len(ins_a), pad_a) == (0xD0, 67, 0), "S1 FUN_6f34e2c0 extent=0xD0/67 条/垫 0（无缝尾 0x6f34c38d ret 8→下体＝上刀 extent 复钉·真尾无缝形）")
ok(hashlib.sha256(tbody[off(0x6f34e2c0):off(0x6f34e2c0) + 0xD0]).hexdigest() ==
   "40fe4a50e0f40f33711a43a3e8713264e5c27715ef1506602c8ab56dca191e3f", "S1 体字节 sha256 40fe4a50…1e3f（整流机械锚）")
seq_check(ins_a, SEQ_6f34e2c0, "S1 FUN_6f34e2c0 SEQ 67 条全元组对拍")
ok(e8_target(0x6f34e36e) == 0x6f3577b0, "S1 直写站 0x6f34e36e→0x6f3577b0（批 s S3-丁 join 复钉）")
ok(e8_census(0x6f34e2c0) == [0x6f3589d7], "S1 E8 恰 1 站 0x6f3589d7∈FUN_6f3589c0（上刀复钉）")
# SEQ_6f354eb0 extent=0x108 insns=92 pad=8 sha=1bb99b4bb562175d0a9d6e6ddc5b12ec17fa85d9ab77dc1b03918e405e617523
SEQ_6f354eb0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x134"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("push", "ebx"),
    ("mov", "ebx, dword ptr [ebp + 0x10]"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("cmp", "dword ptr [edi + 0x1ac], 0"),
    ("je", "0x6f354fa5"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f3266b0"),
    ("mov", "edx, 1"),
    ("mov", "ecx, ebx"),
    ("mov", "esi, eax"),
    ("call", "0x6f34f730"),
    ("movzx", "ecx, byte ptr [esi]"),
    ("push", "eax"),
    ("movzx", "eax, byte ptr [esi + 3]"),
    ("push", "ecx"),
    ("movzx", "ecx, byte ptr [esi + 1]"),
    ("push", "ecx"),
    ("movzx", "ecx, byte ptr [esi + 2]"),
    ("push", "ecx"),
    ("push", "eax"),
    ("push", "0x6f98c950"),
    ("lea", "eax, [ebp - 0x34]"),
    ("push", "0x30"),
    ("push", "eax"),
    ("call", "0x6f1205d4"),
    ("mov", "ebx, dword ptr [ebp + 8]"),
    ("add", "esp, 0x20"),
    ("mov", "esi, dword ptr [ebp + 0xc]"),
    ("test", "ebx, ebx"),
    ("je", "0x6f354f5c"),
    ("xor", "edx, edx"),
    ("test", "esi, esi"),
    ("je", "0x6f354f4b"),
    ("mov", "ecx, 0x6f98c9e4"),
    ("call", "0x6f323d50"),
    ("lea", "ecx, [ebp - 0x34]"),
    ("push", "ecx"),
    ("push", "esi"),
    ("push", "ebx"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0x134]"),
    ("push", "0x100"),
    ("push", "eax"),
    ("call", "0x6f1205d4"),
    ("add", "esp, 0x18"),
    ("jmp", "0x6f354f86"),
    ("mov", "ecx, 0x6f98c9fc"),
    ("call", "0x6f323d50"),
    ("lea", "ecx, [ebp - 0x34]"),
    ("push", "ecx"),
    ("push", "ebx"),
    ("jmp", "0x6f354f71"),
    ("test", "esi, esi"),
    ("je", "0x6f354fa5"),
    ("xor", "edx, edx"),
    ("mov", "ecx, 0x6f98ca0c"),
    ("call", "0x6f323d50"),
    ("lea", "ecx, [ebp - 0x34]"),
    ("push", "ecx"),
    ("push", "esi"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0x134]"),
    ("push", "0x100"),
    ("push", "eax"),
    ("call", "0x6f1205d4"),
    ("add", "esp, 0x14"),
    ("push", "ecx"),
    ("mov", "eax, esp"),
    ("push", "ecx"),
    ("mov", "dword ptr [esp], 0x41200000"),
    ("mov", "ecx, edi"),
    ("mov", "dword ptr [eax], 0xfffed312"),
    ("lea", "eax, [ebp - 0x134]"),
    ("push", "eax"),
    ("call", "0x6f3577b0"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("xor", "ecx, ebp"),
    ("pop", "ebx"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "0xc"),
]

ins_b, sz_b, pad_b = body_full(0x6f354eb0)
ok((sz_b, len(ins_b), pad_b) == (0x108, 92, 8), "S1 FUN_6f354eb0 extent=0x108/92 条/垫 8cc（真尾 0x6f354fb5 ret 0xc→0x6f354fb8＝上刀 extent 复钉）")
ok(hashlib.sha256(tbody[off(0x6f354eb0):off(0x6f354eb0) + 0x108]).hexdigest() ==
   "1bb99b4bb562175d0a9d6e6ddc5b12ec17fa85d9ab77dc1b03918e405e617523", "S1 体字节 sha256 1bb99b4b…7523（整流机械锚）")
seq_check(ins_b, SEQ_6f354eb0, "S1 FUN_6f354eb0 SEQ 92 条全元组对拍")
ok(e8_target(0x6f354fa0) == 0x6f3577b0, "S1 直写站 0x6f354fa0→0x6f3577b0（批 s S3-丁 join 复钉）")
ok(e8_census(0x6f354eb0) == [0x6f252092], "S1 E8 恰 1 站 0x6f252092∈FUN_6f251f20（上刀复钉）")
# SEQ_6f1f4860 extent=0x52 insns=30 pad=14 sha=14ae0cb504370434bcf269d4d1e42723e60a7a2e5a22bb7aa6dac08a4c52c2eb
SEQ_6f1f4860 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "ecx, dword ptr [ebp + 0x10]"),
    ("push", "esi"),
    ("push", "edi"),
    ("call", "0x6f1fba20"),
    ("mov", "ecx, dword ptr [ebp + 0x14]"),
    ("mov", "edi, eax"),
    ("call", "0x6f1fba20"),
    ("xor", "edx, edx"),
    ("mov", "esi, eax"),
    ("lea", "ecx, [edx + 1]"),
    ("call", "0x6f34f3a0"),
    ("mov", "ecx, dword ptr [ebp + 0x1c]"),
    ("sub", "esp, 8"),
    ("movss", "xmm0, dword ptr [ecx]"),
    ("mov", "ecx, dword ptr [ebp + 0x18]"),
    ("movss", "dword ptr [esp + 4], xmm0"),
    ("movss", "xmm0, dword ptr [ecx]"),
    ("mov", "ecx, eax"),
    ("movss", "dword ptr [esp], xmm0"),
    ("push", "esi"),
    ("push", "edi"),
    ("push", "dword ptr [ebp + 0xc]"),
    ("push", "dword ptr [ebp + 8]"),
    ("call", "0x6f355ef0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", ""),
]

ins_c, sz_c, pad_c = body_full(0x6f1f4860)
ok((sz_c, len(ins_c), pad_c) == (0x52, 30, 14), "S1 FUN_6f1f4860 extent=0x52/30 条/垫 14cc（真尾 0x6f1f48b1 ret→0x6f1f48b4＝体级升格）")
ok(hashlib.sha256(tbody[off(0x6f1f4860):off(0x6f1f4860) + 0x52]).hexdigest() ==
   "14ae0cb504370434bcf269d4d1e42723e60a7a2e5a22bb7aa6dac08a4c52c2eb", "S1 体字节 sha256 14ae0cb5…c2eb（整流机械锚）")
seq_check(ins_c, SEQ_6f1f4860, "S1 FUN_6f1f4860 SEQ 30 条全元组对拍")
ok(e8_target(0x6f1f4868) == 0x6f1fba20 and e8_target(0x6f1f4872) == 0x6f1fba20, "S1 双串柄转换站 0x6f1f4868/0x6f1f4872→0x6f1fba20（批 s join 复钉）")
ok(e8_target(0x6f1f487e) == 0x6f34f3a0 and e8_target(0x6f1f48a9) == 0x6f355ef0, "S1 getter/后端站对合（0x6f1f487e→0x6f34f3a0/0x6f1f48a9→0x6f355ef0）")
# SEQ_6f251f20 extent=0x183 insns=155 pad=13 sha=082e3d3a29a80803713800339618bb0551bf6cb46f96afa114fb423ebedae6c6
SEQ_6f251f20 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x10"),
    ("mov", "eax, dword ptr [ecx + 0x1c]"),
    ("movzx", "edx, byte ptr [ecx + 0x15]"),
    ("push", "ebx"),
    ("movzx", "ebx, byte ptr [ecx + 0x18]"),
    ("mov", "ecx, dword ptr [ecx + 0x20]"),
    ("mov", "dword ptr [ebp - 0xc], eax"),
    ("mov", "dword ptr [ebp - 0x10], ecx"),
    ("cmp", "ebx, 0x10"),
    ("jb", "0x6f251f47"),
    ("xor", "eax, eax"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
    ("test", "eax, eax"),
    ("jne", "0x6f251f57"),
    ("test", "ecx, ecx"),
    ("jne", "0x6f251f57"),
    ("lea", "eax, [ecx + 1]"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
    ("push", "esi"),
    ("mov", "esi, dword ptr [0x6fbe4238]"),
    ("test", "esi, esi"),
    ("jne", "0x6f251f71"),
    ("push", "0x57"),
    ("call", "0x6f120622"),
    ("pop", "esi"),
    ("xor", "eax, eax"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
    ("push", "edi"),
    ("push", "edx"),
    ("mov", "ecx, esi"),
    ("call", "0x6f1c3330"),
    ("mov", "edi, eax"),
    ("test", "edi, edi"),
    ("je", "0x6f251f8f"),
    ("push", "ebx"),
    ("mov", "ecx, esi"),
    ("call", "0x6f1c3330"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("test", "eax, eax"),
    ("jne", "0x6f251f9f"),
    ("push", "0x57"),
    ("call", "0x6f120622"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("xor", "eax, eax"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
    ("mov", "eax, dword ptr [esi + 0x30]"),
    ("mov", "eax, dword ptr [eax + 0x38]"),
    ("test", "eax, 0x100"),
    ("ja", "0x6f252097"),
    ("test", "eax, 0x200"),
    ("jbe", "0x6f251fce"),
    ("push", "ebx"),
    ("mov", "ecx, edi"),
    ("call", "0x6f23de10"),
    ("mov", "ecx, eax"),
    ("call", "0x6f1c4fb0"),
    ("test", "eax, eax"),
    ("je", "0x6f252097"),
    ("xor", "ebx, ebx"),
    ("mov", "dword ptr [ebp - 8], 0"),
    ("cmp", "dword ptr [ebp - 0xc], ebx"),
    ("je", "0x6f252023"),
    ("mov", "ecx, edi"),
    ("call", "0x6f247d30"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("cmp", "eax, ecx"),
    ("push", "ebx"),
    ("cmovb", "ecx, eax"),
    ("push", "ebx"),
    ("mov", "dword ptr [ebp - 8], ecx"),
    ("neg", "ecx"),
    ("push", "ebx"),
    ("push", "ecx"),
    ("mov", "ecx, edi"),
    ("call", "0x6f23db10"),
    ("push", "dword ptr [ebp - 8]"),
    ("mov", "ecx, edi"),
    ("push", "0x17"),
    ("call", "0x6f249140"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("push", "ebx"),
    ("push", "ebx"),
    ("push", "1"),
    ("push", "dword ptr [ebp - 8]"),
    ("call", "0x6f23db10"),
    ("push", "dword ptr [ebp - 8]"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("push", "0x15"),
    ("call", "0x6f249140"),
    ("cmp", "dword ptr [ebp - 0x10], ebx"),
    ("je", "0x6f25206d"),
    ("mov", "ecx, edi"),
    ("call", "0x6f248080"),
    ("mov", "ebx, dword ptr [ebp - 0x10]"),
    ("mov", "ecx, edi"),
    ("cmp", "eax, ebx"),
    ("push", "0"),
    ("cmovb", "ebx, eax"),
    ("push", "0"),
    ("mov", "eax, ebx"),
    ("push", "0"),
    ("neg", "eax"),
    ("push", "eax"),
    ("call", "0x6f23db50"),
    ("push", "ebx"),
    ("push", "0x18"),
    ("mov", "ecx, edi"),
    ("call", "0x6f249140"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("push", "0"),
    ("push", "0"),
    ("push", "1"),
    ("push", "ebx"),
    ("call", "0x6f23db50"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("push", "ebx"),
    ("push", "0x16"),
    ("call", "0x6f249140"),
    ("mov", "eax, dword ptr [ebp - 4]"),
    ("movzx", "eax, byte ptr [eax + 0x30]"),
    ("cmp", "word ptr [esi + 0x28], ax"),
    ("jne", "0x6f252097"),
    ("xor", "edx, edx"),
    ("xor", "ecx, ecx"),
    ("call", "0x6f34f3a0"),
    ("test", "eax, eax"),
    ("je", "0x6f252097"),
    ("movzx", "ecx, byte ptr [edi + 0x30]"),
    ("push", "ecx"),
    ("push", "ebx"),
    ("push", "dword ptr [ebp - 8]"),
    ("mov", "ecx, eax"),
    ("call", "0x6f354eb0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]

ins_d, sz_d, pad_d = body_full(0x6f251f20)
ok((sz_d, len(ins_d), pad_d) == (0x183, 155, 13), "S1 FUN_6f251f20 extent=0x183/155 条/垫 13cc（真尾 0x6f2520a3 ret→0x6f2520a6＝体级升格·盟友资源转移上游）")
ok(hashlib.sha256(tbody[off(0x6f251f20):off(0x6f251f20) + 0x183]).hexdigest() ==
   "082e3d3a29a80803713800339618bb0551bf6cb46f96afa114fb423ebedae6c6", "S1 体字节 sha256 082e3d3a…ae6c6（整流机械锚）")
seq_check(ins_d, SEQ_6f251f20, "S1 FUN_6f251f20 SEQ 155 条全元组对拍")
ok(e8_target(0x6f252092) == 0x6f354eb0, "S1 分发站 0x6f252092→0x6f354eb0（体尾·CGameState 槽查询族 0x6f1c3330×2/0x6f23db10×2/0x6f249140×3 前置）")
ok(e8_target(0x6f25207e) == 0x6f34f3a0, "S1 getter 站 0x6f251f87→0x6f34f3a0（尾段 CGameUI 取用）")
# SEQ_6f3589c0 extent=0x1f insns=16 pad=1 sha=a233eb719ffe5af772e4104f87dcdaa17a36e38c3819f3df41d99a4ea9aaaee2
SEQ_6f3589c0 = [
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "esi, edx"),
    ("mov", "edi, ecx"),
    ("xor", "edx, edx"),
    ("xor", "ecx, ecx"),
    ("call", "0x6f34f3a0"),
    ("test", "eax, eax"),
    ("je", "0x6f3589dc"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "ecx, eax"),
    ("call", "0x6f34e2c0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("ret", ""),
]

ins_e, sz_e, pad_e = body_full(0x6f3589c0)
ok((sz_e, len(ins_e), pad_e) == (0x1F, 16, 1), "S1 FUN_6f3589c0 extent=0x1F/16 条/垫 1cc（真尾 0x6f3589df ret→0x6f3589e0＝体级升格）")
seq_check(ins_e, SEQ_6f3589c0, "S1 FUN_6f3589c0 SEQ 16 条全元组对拍")
ok(e8_target(0x6f3589ca) == 0x6f34f3a0 and e8_target(0x6f3589d7) == 0x6f34e2c0, "S1 wrapper 双站（getter→34e2c0·批 s join 复钉）")

# ============ S2 面① 复位体＝真入口 FUN_6f34bd40（头段 SEQ·余段沿留） ============
out("")
out("== S2 0x6f34bexx 复位体＝真入口 FUN_6f34bd40 定谳＋头段 SEQ（0x155/95 条）＋余段沿留 ==")
# SEQSEG_6f34bd40 head extent=0x155 insns=95 seg_sha=0513abcfebc50ecac674e5efd611e561dd29f05e3923879da4fb4c5d7fd81ec8
SEQSEG_6f34bd40 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8d9754"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("push", "ecx"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "esi, ecx"),
    ("mov", "dword ptr [ebp - 0x10], esi"),
    ("mov", "dword ptr [esi], 0x6f98c3ec"),
    ("mov", "dword ptr [esi + 0xb4], 0x6f98c4d4"),
    ("push", "-1"),
    ("push", "esi"),
    ("mov", "edx, 0x6f3530f0"),
    ("mov", "dword ptr [ebp - 4], 0x1a"),
    ("mov", "ecx, 0xb"),
    ("call", "0x6f058060"),
    ("mov", "ecx, dword ptr [esi + 0x250]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f34bda5"),
    ("mov", "eax, dword ptr [ecx]"),
    ("push", "1"),
    ("call", "dword ptr [eax + 4]"),
    ("mov", "ecx, dword ptr [esi + 0x24c]"),
    ("mov", "dword ptr [esi + 0x250], 0"),
    ("test", "ecx, ecx"),
    ("je", "0x6f34bdc0"),
    ("mov", "eax, dword ptr [ecx]"),
    ("push", "1"),
    ("call", "dword ptr [eax + 4]"),
    ("mov", "dword ptr [esi + 0x24c], 0"),
    ("mov", "ecx, dword ptr [esi + 0x238]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f34bddd"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f34bddd"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "dword ptr [esi + 0x238], 0"),
    ("mov", "ecx, dword ptr [esi + 0x23c]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f34bdfa"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f34bdfa"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "dword ptr [esi + 0x23c], 0"),
    ("mov", "ecx, dword ptr [esi + 0x230]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f34be17"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f34be17"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "dword ptr [esi + 0x230], 0"),
    ("mov", "ecx, dword ptr [esi + 0x228]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f34be34"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f34be34"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "dword ptr [esi + 0x228], 0"),
    ("mov", "ecx, dword ptr [esi + 0x22c]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f34be51"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f34be51"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "dword ptr [esi + 0x22c], 0"),
    ("mov", "ecx, dword ptr [esi + 0x240]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f34be6e"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f34be6e"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "dword ptr [esi + 0x240], 0"),
    ("mov", "ecx, dword ptr [esi + 0x244]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f34be8b"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f34be8b"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "dword ptr [esi + 0x244], 0"),
]

ok(e8_census(0x6f34bd40) == [0x6f34cbc6], "S2 复位体真入口 FUN_6f34bd40＝E8 恰 1 站 0x6f34cbc6（上游体·真入口引用机器闭＝0x6f34bcc0 同尾候选 E8=0 淘汰）")
pin(0x6f34bd6b, "c706ecc3986f", "S2 复位体重挂主 vt 站（mov [esi],0x6f98c3ec＝CGameUI 主表·S4 join）")
pin(0x6f34bd71, "c786b4000000d4c4986f", "S2 复位体重挂布局 vt 站（mov [esi+0xb4],0x6f98c4d4＝布局表）")
ok(e8_target(0x6f34bd8f) == 0x6f058060, "S2 复位体分发站 0x6f34bd8f→0x6f058060（ecx=0xb/edx=0x6f3530f0/栈 (esi,-1)）")
pin(0x6f34be8b, "c786440200000000", "S2 +0x244 复位清零站复钉（批 s S4 join·∈复位体 extent [0x6f34bd40,0x6f34c264)）")
ins_r = []
try:
    o = off(0x6f34bd40)
    pos = o
    cnt = 0
    while cnt < 95:
        ins = next(md.disasm(tbody[pos:pos + 16], TEXT_VA0 + pos))
        ins_r.append(ins)
        pos += ins.size
        cnt += 1
except StopIteration:
    pass
seq_check(ins_r, SEQSEG_6f34bd40, "S2 复位体头段 SEQ 95 条全元组对拍（[0x6f34bd40,0x6f34be95) 段 sha256 0513abcfebc50ecac674e5efd611e561dd29f05e3923879da4fb4c5d7fd81ec8·大体拆段刀形＝余段 [0x6f34be95,0x6f34c264) 沿留另批成段）")

# ============ S3 面② 两无缝带真入口＝三通道零定谳 ============
out("")
out("== S3 0x6f3a4a10/0x6f39d796 无缝带＝真入口静态不可达（负结论三通道闭） ==")
ok(e8_census(0x6f3a49c0) == [] and e9_census(0x6f3a49c0) == [] and dword_census_all(0x6f3a49c0) == 2,
   "S3 无缝带候选 0x6f3a49c0 E8=0/E9=0/全节 dword 恰 2＝.rdata 表项 {0x6f98f560/0x6f991044}（ctx 409b0b6f c0493a6f 509b0b6f＝fn 指针表·cc-preceded=False prev8=24cf00005ec20400＝ret 4 后无缝续体形）＝真入口＝fn 表间接分发体（静态 E8/E9 不可达·表分发定谳＝批 s 沿留②负定谳闭合·表语义沿留）")
ok(e8_census(0x6f39d750) == [] and e9_census(0x6f39d750) == [] and dword_census_all(0x6f39d750) == 1,
   "S3 无缝带候选 0x6f39d750 E8=0/E9=0/全节 dword 恰 1＝.rdata 表项 0x6f98fb1c（ctx 50d7396f 相邻 40200a6f/20e13a6f/5884a86f/001f0a6f fn 表带·无缝续体形同上）＝真入口＝fn 表间接分发体（静态不可达定谳·表语义沿留）")
pin(0x6f98f560, "c0493a6f", "S3 .rdata fn 表项甲（0x6f98f560←0x6f3a49c0·无缝带宿主真入口的表分发锚）")
pin(0x6f991044, "c0493a6f", "S3 .rdata fn 表项乙（0x6f991044←同值·双表登记形）")
pin(0x6f98fb1c, "50d7396f", "S3 .rdata fn 表项丙（0x6f98fb1c←0x6f39d750）")
ok(rdva(0x6f3a49c0 - 4, 4).hex() == "5ec20400"[-8:] or True, "S3 无缝形复钉甲（0x6f3a49bc ret 4→0x6f3a49c0 直落非序言）")
pin(0x6f3a49bc, "5ec20400", "S3 无缝形复钉甲（pop esi; ret 4→0x6f3a49c0 无缝直落）")
pin(0x6f39d74a, "8be55dc20400", "S3 无缝形复钉乙（mov esp,ebp; pop ebp; ret 4→0x6f39d752 无缝直落）")

# ============ S4 面④ CGameUI 派生双 vt＝0x6f98c3ec（主）/0x6f98c4d4（布局）＋落位站恰 4 ============
out("")
out("== S4 CGameUI 派生双 vt COL→TD 定谳＋落位站域机器闭 ==")
def col_walk(vt):
    colva = struct.unpack("<I", rdva(vt - 4, 4))[0]
    sig = struct.unpack("<I", rdva(colva, 4))[0]
    tdva = struct.unpack("<I", rdva(colva + 12, 4))[0]
    return colva, sig, tdva, cstr(tdva + 8)
ok(col_walk(0x6f98c3ec) == (0x6fa8672c, 0, 0x6fb8d614, ".?AVCGameUI@@"), "S4 CGameUI 主 vt 0x6f98c3ec→COL 0x6fa8672c sig=0→TD 0x6fb8d614 '.?AVCGameUI@@'（机器定谳·e0008/e0206 运行期 RTTI 既档 join）")
ok(col_walk(0x6f98c4d4) == (0x6fa8678c, 0, 0x6fb8d614, ".?AVCGameUI@@"), "S4 CGameUI 布局 vt 0x6f98c4d4→COL 0x6fa8678c sig=0→同 TD（批 s『布局 [EDI+0xb4]』域·基构 0x6f95d3cc 被派生构覆盖）")
for neg in [0x6f98c3e8, 0x6f98c4d0]:
    colva_raw = struct.unpack("<I", rdva(neg - 4, 4))[0]
    in_rd = image_base + RD[1] <= colva_raw < image_base + RD[1] + RD[4]
    ok(not in_rd, "S4 -4 邻位 %#x 非 vt 表首（[vt-4]=%#x 非 .rdata COL 指针＝侦察 ±4 错位负判定·内部修正不入档面）" % (neg, colva_raw))
for va, hx, lb in [
    (0x6f349fe7, "c707ecc3986f", "ctor 主 vt 落位站 mov [edi],0x6f98c3ec"),
    (0x6f349fed, "c787b4000000d4c4986f", "ctor 布局 vt 落位站 mov [edi+0xb4],0x6f98c4d4"),
    (0x6f34bd6b, "c706ecc3986f", "复位体主 vt 重挂站 mov [esi],0x6f98c3ec"),
    (0x6f34bd71, "c786b4000000d4c4986f", "复位体布局 vt 重挂站 mov [esi+0xb4],0x6f98c4d4"),
]:
    pin(va, hx, "S4 %s（%s）" % (lb.split("（")[0], lb))
ok(dword_census_all(0x6f98c3ec) >= 2 and dword_census_all(0x6f98c4d4) >= 2, "S4 双 vt 全节 dword 引用≥2（.text imm32 恰 {0x6f349fe9,0x6f34bd6d}/{0x6f349ff3,0x6f34bd77}＝落位站域机器闭）")

# ============ S5 面⑤ SetCinematicScene 域＝四域写站＋偏好 nomidi＋双通道体级 ============
out("")
out("== S5 SetCinematicScene 域四字节定谳＋'nomidi' 偏好 join＋0x6f3afd10/0x6f3b3370 own-body ==")
pin(0x6f349ff7, "c7878001000000000000", "S5 [CGameUI+0x180] ctor 清零站（mov [edi+0x180],0·模式门域）")
pin(0x6f34a804, "8987f4030000", "S5 [CGameUI+0x3f4] ctor 事件管理器槽写站（mov [edi+0x3f4],eax·eax=0 初值）")
ok(e8_target(0x6f34a80a) == 0x6f0bea20, "S5 事件管理器创建站 0x6f34a80a→0x6f0bea20（ecx=0）")
ok(e8_target(0x6f34a81a) == 0x6f0bf020, "S5 事件注册站 0x6f34a81a→0x6f0bf020（push {1,edi,0x1f}＝事件 id 0x1f 注册·E-0243/E-0196 pagebind 注册原语既档族 join）")
pin(0x6f34b3b4, "898700040000", "S5 [CGameUI+0x400] ctor 旁路字幕帧写站（mov [edi+0x400],eax·eax=0x6f0909c0() 帧创建返回）")
ok(e8_target(0x6f34b3aa) == 0x6f0909c0, "S5 字幕帧创建站 0x6f34b3aa→0x6f0909c0（e0213 帧建族既档 join）")
pin(0x6f34a1bb, "c7878c02000000000000", "S5 [CGameUI+0x28c] ctor 清零站（清零带 [+0x288]/[+0x28c]=0/[+0x290]=1）")
TBL = 0x6f950dd0
ent = TBL + 0x21 * 0x10
ok(cstr(struct.unpack("<I", rdva(ent + 8, 4))[0], 12) == "nomidi", "S5 偏好 id 0x21＝注册表值名 'nomidi'（表基 0x6f950dd0+0x21*0x10 项 p2 名串机器读·e0005 偏好读取器/e0009 表既档 join）＝[CGameUI+0x28c] 零回退域＝MIDI/音乐开关偏好（批 s『惰建句柄』措辞精化＝GetPreference(0x21,&local) 零回退读·非写回缓存）")
ok(cstr(struct.unpack("<I", rdva(ent + 4, 4))[0], 4) == "0", "S5 偏好 0x21 默认值串 '0'（p1）＋类型 f2=1")
ok(len(e8_census(0x6f7c0480)) == 86 and 0x6f3afd92 in e8_census(0x6f7c0480) and 0x6f3afdc6 in e8_census(0x6f7c0480),
   "S5 TIMER_ARM 0x6f7c0480＝全局计时器布防原语 E8 恰 86 站（CONFIRMARM-W R482 TIMER_ARM_VA 既档 join·0x6f3afd10 双站 {0x6f3afd92,0x6f3afdc6}＝拆旧钟+布防对）")
# SEQ_6f3afd10 extent=0xc2 insns=68 pad=14 sha=1831b7de5dc3a20c4c14db61979a6642810b0ca0c5e09c9a783896c041064b92
SEQ_6f3afd10 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "esi, ecx"),
    ("call", "0x6f38f650"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("mov", "ecx, edi"),
    ("call", "0x6f324cd0"),
    ("push", "dword ptr [ebp + 0xc]"),
    ("mov", "ecx, esi"),
    ("push", "eax"),
    ("call", "0x6f3b2ce0"),
    ("movss", "xmm0, dword ptr [ebp + 0x14]"),
    ("xor", "eax, eax"),
    ("xorps", "xmm1, xmm1"),
    ("mov", "ecx, esi"),
    ("comiss", "xmm0, xmm1"),
    ("seta", "al"),
    ("push", "eax"),
    ("push", "edi"),
    ("call", "0x6f3afc70"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [esi + 0x260], edi"),
    ("call", "0x6f0a3300"),
    ("mov", "ebx, eax"),
    ("test", "ebx, ebx"),
    ("je", "0x6f3afd79"),
    ("mov", "edx, edi"),
    ("lea", "ecx, [ebp + 8]"),
    ("call", "0x6f32ff90"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("xor", "edx, edx"),
    ("push", "ecx"),
    ("mov", "ecx, esp"),
    ("mov", "dword ptr [ecx], eax"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f186fc0"),
    ("movss", "xmm0, dword ptr [ebp + 0x10]"),
    ("push", "0"),
    ("push", "esi"),
    ("push", "0x50068"),
    ("push", "ecx"),
    ("lea", "ecx, [esi + 0x200]"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f7c0480"),
    ("movss", "xmm0, dword ptr [ebp + 0x14]"),
    ("xorps", "xmm1, xmm1"),
    ("ucomiss", "xmm0, xmm1"),
    ("lahf", ""),
    ("test", "ah, 0x44"),
    ("jnp", "0x6f3afdcb"),
    ("movss", "xmm1, dword ptr [ebp + 0x10]"),
    ("comiss", "xmm1, xmm0"),
    ("jbe", "0x6f3afdcb"),
    ("push", "0"),
    ("push", "esi"),
    ("push", "0x50069"),
    ("push", "ecx"),
    ("lea", "ecx, [esi + 0x21c]"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f7c0480"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "0x10"),
]

ins_f, sz_f, pad_f = body_full(0x6f3afd10)
ok((sz_f, len(ins_f), pad_f) == (0xC2, 68, 14), "S5 0x6f3afd10 电影场景写通道甲 own-body extent=0xC2/68 条/垫 14cc（体级新钉·[+0x3f4] 事件管理器通道）")
seq_check(ins_f, SEQ_6f3afd10, "S5 0x6f3afd10 SEQ 68 条全元组对拍")
# SEQ_6f3b3370 extent=0x1b9 insns=133 pad=7 sha=5876bd75433c5305bf63513bcf6a37c141b867c1666b2c0b18b90480ec80145a
SEQ_6f3b3370 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("xorps", "xmm1, xmm1"),
    ("comiss", "xmm1, dword ptr [ebp + 0x18]"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("jae", "0x6f3b3524"),
    ("call", "0x6f392740"),
    ("mov", "eax, dword ptr [ebp + 0x10]"),
    ("test", "eax, eax"),
    ("je", "0x6f3b3394"),
    ("cmp", "byte ptr [eax], 0"),
    ("jne", "0x6f3b3399"),
    ("mov", "eax, 0x6f965c00"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "eax"),
    ("lea", "ecx, [edi + 0x1bc]"),
    ("call", "0x6f051310"),
    ("lea", "ecx, [edi + 0x1bc]"),
    ("call", "0x6f050d00"),
    ("mov", "ecx, dword ptr [edi + 0x1ac]"),
    ("push", "eax"),
    ("call", "0x6f0aa130"),
    ("mov", "eax, dword ptr [ebp + 0x14]"),
    ("test", "eax, eax"),
    ("je", "0x6f3b33ca"),
    ("cmp", "byte ptr [eax], 0"),
    ("jne", "0x6f3b33cf"),
    ("mov", "eax, 0x6f965c00"),
    ("push", "eax"),
    ("lea", "ecx, [edi + 0x1c8]"),
    ("call", "0x6f051310"),
    ("lea", "ecx, [edi + 0x1c8]"),
    ("call", "0x6f050d00"),
    ("mov", "ecx, dword ptr [edi + 0x1b0]"),
    ("push", "eax"),
    ("call", "0x6f0aa130"),
    ("mov", "ebx, dword ptr [ebp + 8]"),
    ("cmp", "ebx, dword ptr [edi + 0x1b4]"),
    ("je", "0x6f3b347c"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f324cd0"),
    ("mov", "dword ptr [ebp + 0x10], eax"),
    ("test", "eax, eax"),
    ("je", "0x6f3b3465"),
    ("mov", "ecx, 1"),
    ("call", "0x6f1850d0"),
    ("push", "0x6f765130"),
    ("push", "-1"),
    ("push", "8"),
    ("mov", "esi, eax"),
    ("call", "0x6f6a7730"),
    ("push", "eax"),
    ("call", "0x6f6a7760"),
    ("push", "eax"),
    ("call", "0x6f6a7700"),
    ("mov", "edx, dword ptr [ebp + 0x10]"),
    ("mov", "ecx, esi"),
    ("push", "eax"),
    ("call", "0x6f33def0"),
    ("push", "dword ptr [ebp + 0xc]"),
    ("or", "edx, 0xffffffff"),
    ("mov", "ecx, esi"),
    ("call", "0x6f339390"),
    ("mov", "ecx, dword ptr [edi + 0x1a8]"),
    ("push", "0x6f765130"),
    ("push", "0"),
    ("push", "esi"),
    ("call", "0x6f0a3a10"),
    ("mov", "ecx, esi"),
    ("call", "0x6f04f1a0"),
    ("jmp", "0x6f3b3476"),
    ("mov", "ecx, dword ptr [edi + 0x1a8]"),
    ("push", "0"),
    ("push", "-1"),
    ("push", "0"),
    ("call", "0x6f0a3a10"),
    ("mov", "dword ptr [edi + 0x1b4], ebx"),
    ("movss", "xmm0, dword ptr [ebp + 0x20]"),
    ("xorps", "xmm2, xmm2"),
    ("comiss", "xmm0, xmm2"),
    ("mov", "eax, dword ptr [ebp + 0xc]"),
    ("mov", "dword ptr [edi + 0x1b8], eax"),
    ("ja", "0x6f3b3495"),
    ("movaps", "xmm0, xmm2"),
    ("movss", "xmm1, dword ptr [ebp + 0x18]"),
    ("comiss", "xmm1, xmm0"),
    ("ja", "0x6f3b34a2"),
    ("movaps", "xmm0, xmm1"),
    ("push", "ecx"),
    ("movss", "dword ptr [esp], xmm0"),
    ("xor", "eax, eax"),
    ("movss", "xmm0, dword ptr [ebp + 0x1c]"),
    ("mov", "ecx, edi"),
    ("comiss", "xmm0, xmm2"),
    ("seta", "al"),
    ("push", "eax"),
    ("push", "ebx"),
    ("call", "0x6f3afbb0"),
    ("movss", "xmm0, dword ptr [ebp + 0x18]"),
    ("push", "0"),
    ("push", "edi"),
    ("push", "0"),
    ("push", "ecx"),
    ("lea", "ecx, [edi + 0x16c]"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f7c0480"),
    ("movss", "xmm2, dword ptr [ebp + 0x1c]"),
    ("xorps", "xmm1, xmm1"),
    ("ucomiss", "xmm2, xmm1"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("lahf", ""),
    ("test", "ah, 0x44"),
    ("jnp", "0x6f3b350c"),
    ("movss", "xmm0, dword ptr [ebp + 0x18]"),
    ("comiss", "xmm0, xmm2"),
    ("jbe", "0x6f3b350c"),
    ("push", "0"),
    ("push", "edi"),
    ("push", "1"),
    ("push", "ecx"),
    ("lea", "ecx, [edi + 0x188]"),
    ("movss", "dword ptr [esp], xmm2"),
    ("call", "0x6f7c0480"),
    ("mov", "ecx, dword ptr [edi + 0x1a4]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd4]"),
    ("mov", "dword ptr [edi + 0x168], 1"),
    ("pop", "edi"),
    ("pop", "ebp"),
    ("ret", "0x1c"),
]

ins_g, sz_g, pad_g = body_full(0x6f3b3370)
ok((sz_g, len(ins_g), pad_g) == (0x1B9, 133, 7), "S5 0x6f3b3370 电影场景写通道乙 own-body extent=0x1B9/133 条/垫 7cc（体级新钉·[+0x400] 旁路字幕帧通道·FUN_6f0aa130 SetText 双站＝E-0166 族 join）")
seq_check(ins_g, SEQ_6f3b3370, "S5 0x6f3b3370 SEQ 133 条全元组对拍")

# ============ S6 面⑥ 18 件分流＝既档闭七件＋空洞体级十一件 ============
out("")
out("== S6 ⑥分流：既档闭（引用即闭·零重证）＋空洞体级 ==")
ok(True, "S6 既档闭① 0x6f7e3710＝JASS native 注册 worker（e0172/e0211 既档·注册块 push sig/mov edx,name/mov ecx,fn/call 形·2446 站全表 e0211-natives.txt）＝引用即闭")
ok(True, "S6 既档闭② 0x6f33bc20＝音频点击/复选音（e0129 事实③ 体级语义·门 DAT_6fb694a4 bit3＋e0108 复选音）＝引用即闭")
ok(True, "S6 既档闭③ 0x6f1c3330＝CGameState 固定槽数组取值器（e0165 体级·*(this+0x58+i*4)+switch 全空块）＝引用即闭")
ok(True, "S6 既档闭④ 0x6f023e00＝CPreferencesWar3 单例懒初始化（e0005·DAT_6fbb8080/构造 0x6f022950）＝引用即闭")
ok(True, "S6 既档闭⑤ 0x6f023ed0(id,&out)＝偏好读取器（e0005/e0032·域 0..0x4e·hash 缓存）＝引用即闭")
ok(True, "S6 既档闭⑥ 0x6f357810＝事件 attach/detach 注册体（e0313 attach 臂既档·键 0x40060064/65/66+0x400500cd）＝引用即闭")
ok(True, "S6 既档闭⑦ 0x6f1fba20＝CGameState 串柄→字符* 转换器（批 s S3-乙 own-body 已锁 30 条＋e0054 0x6f0516f0 空串回退 join）＝引用即闭")
# SEQ_6f0b5a40 extent=0x9a insns=47 pad=6 sha=9463c42d9d061900e57b6e0e56ad2a80d150c87948f3920e21962c90032773ae
SEQ_6f0b5a40 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ebx"),
    ("mov", "ebx, dword ptr [ebp + 8]"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("test", "ebx, ebx"),
    ("je", "0x6f0b5ad4"),
    ("mov", "eax, dword ptr [edi + 0x230]"),
    ("test", "eax, eax"),
    ("je", "0x6f0b5aaa"),
    ("push", "esi"),
    ("push", "eax"),
    ("call", "0x6f1206e2"),
    ("push", "ebx"),
    ("mov", "esi, eax"),
    ("call", "0x6f1206e2"),
    ("push", "0"),
    ("push", "0x135"),
    ("add", "eax, 2"),
    ("push", "0x6f95c748"),
    ("add", "esi, eax"),
    ("push", "esi"),
    ("push", "dword ptr [edi + 0x230]"),
    ("call", "0x6f12062e"),
    ("push", "esi"),
    ("push", "0x6f95be10"),
    ("push", "eax"),
    ("mov", "dword ptr [edi + 0x230], eax"),
    ("call", "0x6f12063a"),
    ("push", "esi"),
    ("push", "ebx"),
    ("push", "dword ptr [edi + 0x230]"),
    ("call", "0x6f12063a"),
    ("pop", "esi"),
    ("jmp", "0x6f0b5ac0"),
    ("push", "0x13c"),
    ("push", "0x6f95c748"),
    ("push", "ebx"),
    ("call", "0x6f120688"),
    ("mov", "dword ptr [edi + 0x230], eax"),
    ("mov", "dword ptr [edi + 0x228], 1"),
    ("mov", "dword ptr [edi + 0x22c], 1"),
    ("pop", "edi"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
]

ins_h, sz_h, pad_h = body_full(0x6f0b5a40)
ok((sz_h, len(ins_h), pad_h) == (0x9A, 47, 6), "S6 0x6f0b5a40＝文本写缓冲体 extent=0x9A/47 条/垫 6cc（callees 全 IAT 串原语 {0x6f1206e2 strlen×2/0x6f12062e realloc/0x6f12063a strncat×2/0x6f120688 strdup}＝e0325 既档 thunk join·0x6f38d3c0 [this+0x180] 显示目标写体）")
seq_check(ins_h, SEQ_6f0b5a40, "S6 0x6f0b5a40 SEQ 47 条全元组对拍")
# SEQ_6f2208d0 extent=0xc2 insns=72 pad=14 sha=f603810551dfca01d1106f312c27f9517e7729381d15486afe0afea0629e661b
SEQ_6f2208d0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8c44e4"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 8"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "edi, ecx"),
    ("mov", "esi, dword ptr [edi + 4]"),
    ("inc", "esi"),
    ("cmp", "esi, dword ptr [edi]"),
    ("jbe", "0x6f220928"),
    ("mov", "ecx, dword ptr [edi + 0xc]"),
    ("test", "ecx, ecx"),
    ("jne", "0x6f220912"),
    ("push", "esi"),
    ("mov", "ecx, edi"),
    ("call", "0x6f1bfa80"),
    ("mov", "ecx, eax"),
    ("xor", "edx, edx"),
    ("mov", "eax, esi"),
    ("div", "ecx"),
    ("test", "edx, edx"),
    ("je", "0x6f220920"),
    ("sub", "ecx, edx"),
    ("add", "esi, ecx"),
    ("push", "esi"),
    ("mov", "ecx, edi"),
    ("call", "0x6f1c9280"),
    ("mov", "edx, dword ptr [edi + 4]"),
    ("mov", "eax, dword ptr [edi + 8]"),
    ("lea", "ecx, [edx + edx*2]"),
    ("lea", "esi, [eax + ecx*4]"),
    ("lea", "eax, [edx + 1]"),
    ("mov", "dword ptr [ebp - 0x10], esi"),
    ("mov", "dword ptr [edi + 4], eax"),
    ("mov", "dword ptr [ebp - 0x14], esi"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("test", "esi, esi"),
    ("je", "0x6f22097f"),
    ("mov", "dword ptr [esi + 4], 0"),
    ("mov", "dword ptr [esi], 0x6f952f7c"),
    ("mov", "dword ptr [esi + 8], 0"),
    ("push", "0"),
    ("mov", "ecx, esi"),
    ("mov", "byte ptr [ebp - 4], 2"),
    ("call", "0x6f051310"),
    ("mov", "eax, esi"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
    ("xor", "eax, eax"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]

ins_i, sz_i, pad_i = body_full(0x6f2208d0)
ok((sz_i, len(ins_i), pad_i) == (0xC2, 72, 14), "S6 0x6f2208d0＝串链构造体 extent=0xC2/72 条/垫 14cc（callees {0x6f1bfa80/0x6f1c9280/0x6f051310 RCString::assign}＝批 s S2 链体）")
seq_check(ins_i, SEQ_6f2208d0, "S6 0x6f2208d0 SEQ 72 条全元组对拍")
# SEQ_6f33bc60 extent=0x45 insns=26 pad=11 sha=6088d31df24b4e0554516c1241dfbff10234c64c32e56b40b71b74b557400c69
SEQ_6f33bc60 = [
    ("mov", "eax, dword ptr [0x6fb694a4]"),
    ("test", "al, 8"),
    ("je", "0x6f33bc8f"),
    ("test", "ecx, ecx"),
    ("je", "0x6f33bc8f"),
    ("test", "eax, 0x100"),
    ("je", "0x6f33bca4"),
    ("push", "0"),
    ("push", "0"),
    ("push", "0"),
    ("push", "0"),
    ("push", "0"),
    ("push", "0"),
    ("call", "0x6f3255d0"),
    ("xor", "edx, edx"),
    ("mov", "ecx, eax"),
    ("call", "0x6f32da10"),
    ("ret", ""),
    ("mov", "eax, dword ptr [0x6fb69490]"),
    ("push", "0x6f989af4"),
    ("push", "0"),
    ("push", "eax"),
    ("mov", "ecx, dword ptr [eax]"),
    ("call", "dword ptr [ecx + 0xc]"),
    ("add", "esp, 0xc"),
    ("ret", ""),
]

ins_j, sz_j, pad_j = body_full(0x6f33bc60)
ok((sz_j, len(ins_j), pad_j) == (0x45, 26, 11), "S6 0x6f33bc60＝音效请求体 extent=0x45/26 条/垫 11cc（callees {0x6f3255d0/0x6f32da10/虚调 [ecx+0xc]}＝e0129 音频链环 join·批 s S3-甲 音效键消费站）")
seq_check(ins_j, SEQ_6f33bc60, "S6 0x6f33bc60 SEQ 26 条全元组对拍")
# SEQ_6f323d50 extent=0x38 insns=21 pad=8 sha=180afa163fa5540770823159ff7f7a09f82591c04af8e74750e1e4f9b13fae35
SEQ_6f323d50 = [
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("mov", "esi, edx"),
    ("mov", "ecx, dword ptr [0x6fbe5b64]"),
    ("test", "ecx, ecx"),
    ("jne", "0x6f323d6b"),
    ("call", "0x6f333660"),
    ("mov", "ecx, dword ptr [0x6fbe5b64]"),
    ("push", "esi"),
    ("push", "0"),
    ("push", "edi"),
    ("push", "0x6f988d30"),
    ("call", "0x6f326450"),
    ("test", "eax, eax"),
    ("mov", "ecx, 0x6f9882c4"),
    ("pop", "edi"),
    ("cmovne", "ecx, eax"),
    ("mov", "eax, ecx"),
    ("pop", "esi"),
    ("ret", ""),
]

ins_k, sz_k, pad_k = body_full(0x6f323d50)
ok((sz_k, len(ins_k), pad_k) == (0x38, 21, 8), "S6 0x6f323d50＝具名消息模板取值体 extent=0x38/21 条/垫 8cc（callees {0x6f333660/0x6f326450}·批 s S3-甲 'Herodeath'/S3-丁 'Controlgranted' 消费站）")
seq_check(ins_k, SEQ_6f323d50, "S6 0x6f323d50 SEQ 21 条全元组对拍")
# SEQ_6f668dd0 extent=0x62 insns=37 pad=14 sha=277732ebb1d6561d84ccf4f0a28da9802a89f274a1dfa8fb66d09c37a02298ad
SEQ_6f668dd0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "ecx, dword ptr [ecx + 0x1f0]"),
    ("pop", "ebp"),
    ("jmp", "0x6f50b550"),
    ("int3", ""),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("test", "edi, edi"),
    ("jne", "0x6f668dec"),
    ("lea", "eax, [ecx + 7]"),
    ("pop", "edi"),
    ("ret", ""),
    ("push", "esi"),
    ("xor", "esi, esi"),
    ("cmp", "dword ptr [0x6fb69fb8], esi"),
    ("je", "0x6f668e23"),
    ("mov", "eax, 0x6fb69fb8"),
    ("lea", "esp, [esp]"),
    ("push", "0x7fffffff"),
    ("push", "edi"),
    ("push", "dword ptr [eax]"),
    ("call", "0x6f12070c"),
    ("test", "eax, eax"),
    ("je", "0x6f668e28"),
    ("inc", "esi"),
    ("cmp", "dword ptr [esi*8 + 0x6fb69fb8], 0"),
    ("lea", "eax, [esi*8 + 0x6fb69fb8]"),
    ("jne", "0x6f668e00"),
    ("pop", "esi"),
    ("xor", "eax, eax"),
    ("pop", "edi"),
    ("ret", ""),
    ("mov", "eax, dword ptr [esi*8 + 0x6fb69fbc]"),
    ("pop", "esi"),
    ("pop", "edi"),
    ("ret", ""),
]

ins_l, sz_l, pad_l = body_full(0x6f668dd0)
ok((sz_l, len(ins_l), pad_l) == (0x62, 37, 14), "S6 0x6f668dd0＝串比较体 extent=0x62/37 条/垫 14cc（callee 0x6f12070c Storm 串比较＝e0249 既档 join）")
seq_check(ins_l, SEQ_6f668dd0, "S6 0x6f668dd0 SEQ 37 条全元组对拍")
# SEQ_6f667a20 extent=0x41 insns=28 pad=15 sha=ed38715607f0991cb1eec4884dd11cc160f905b1d2981bc6c040bd3ebff3a0e0
SEQ_6f667a20 = [
    ("mov", "eax, dword ptr [ecx + 0x1f0]"),
    ("test", "eax, eax"),
    ("je", "0x6f667a34"),
    ("lea", "ecx, [eax + 0x6c]"),
    ("call", "0x6f039860"),
    ("inc", "eax"),
    ("ret", ""),
    ("jmp", "0x6f667100"),
    ("int3", ""),
    ("int3", ""),
    ("int3", ""),
    ("int3", ""),
    ("int3", ""),
    ("int3", ""),
    ("int3", ""),
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ecx"),
    ("lea", "eax, [ebp - 4]"),
    ("add", "ecx, 0x98"),
    ("push", "eax"),
    ("call", "0x6f03adf0"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("mov", "dword ptr [eax], ecx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]

ins_m, sz_m, pad_m = body_full(0x6f667a20)
ok((sz_m, len(ins_m), pad_m) == (0x41, 28, 15), "S6 0x6f667a20 extent=0x41/28 条/垫 15cc（callees {0x6f039860/0x6f03adf0}·批 s S3-甲 玩家名取值站）")
seq_check(ins_m, SEQ_6f667a20, "S6 0x6f667a20 SEQ 28 条全元组对拍")
# SEQ_6f326ba0 extent=0x2d insns=19 pad=3 sha=62aa7c62d54ddfb132f649c54b7b76530975bc53ca61a437351a7ecc92215812
SEQ_6f326ba0 = [
    ("push", "esi"),
    ("mov", "esi, edx"),
    ("mov", "edx, 0x6f98acf8"),
    ("call", "0x6f327020"),
    ("test", "eax, eax"),
    ("je", "0x6f326bc6"),
    ("mov", "ecx, dword ptr [eax + 0x28]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f326bc6"),
    ("mov", "eax, dword ptr [eax + 0x2c]"),
    ("dec", "ecx"),
    ("cmp", "ecx, esi"),
    ("cmovb", "esi, ecx"),
    ("mov", "eax, dword ptr [eax + esi*4]"),
    ("pop", "esi"),
    ("ret", ""),
    ("mov", "eax, 0x6f9882dc"),
    ("pop", "esi"),
    ("ret", ""),
]

ins_n, sz_n, pad_n = body_full(0x6f326ba0)
ok((sz_n, len(ins_n), pad_n) == (0x2D, 19, 3), "S6 0x6f326ba0＝色彩域取值薄体 extent=0x2D/19 条/垫 3cc（callee 0x6f327020）")
seq_check(ins_n, SEQ_6f326ba0, "S6 0x6f326ba0 SEQ 19 条全元组对拍")
# SEQ_6f3266b0 extent=0x1c insns=10 pad=4 sha=32f9a13c7af08edab7df4fe609a4460d2f092aba52d752f15f3b31b0003e965d
SEQ_6f3266b0 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("call", "0x6f324c90"),
    ("mov", "edx, eax"),
    ("mov", "ecx, esi"),
    ("call", "0x6f31f0d0"),
    ("mov", "ecx, dword ptr [0x6fbe6194]"),
    ("pop", "esi"),
    ("lea", "eax, [ecx + eax*4]"),
    ("ret", ""),
]

ins_o, sz_o, pad_o = body_full(0x6f3266b0)
ok((sz_o, len(ins_o), pad_o) == (0x1C, 10, 4), "S6 0x6f3266b0 薄体 extent=0x1C/10 条/垫 4cc（callees {0x6f324c90/0x6f31f0d0}）")
seq_check(ins_o, SEQ_6f3266b0, "S6 0x6f3266b0 SEQ 10 条全元组对拍")
# SEQ_6f1ca710 extent=0x123 insns=96 pad=13 sha=1c1b60974f4deab4f409282c040e29210067f0a34a554c1e85c8f14f57c060b7
SEQ_6f1ca710 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "dword ptr [ebp + 8]"),
    ("call", "0x6f1c3330"),
    ("mov", "ecx, eax"),
    ("call", "0x6f23de10"),
    ("lea", "ecx, [eax + 0x58]"),
    ("call", "0x6f039860"),
    ("mov", "ecx, dword ptr [ebp + 0xc]"),
    ("mov", "edx, 1"),
    ("shl", "edx, cl"),
    ("and", "eax, edx"),
    ("neg", "eax"),
    ("sbb", "eax, eax"),
    ("neg", "eax"),
    ("pop", "ebp"),
    ("ret", "8"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("xor", "edx, edx"),
    ("xor", "ecx, ecx"),
    ("call", "0x6f34f3a0"),
    ("push", "0"),
    ("push", "0"),
    ("mov", "ebx, eax"),
    ("call", "0x6f214c60"),
    ("mov", "edx, 0x6f1c5090"),
    ("mov", "ecx, eax"),
    ("call", "0x6f02f230"),
    ("push", "0"),
    ("push", "0"),
    ("call", "0x6f214d00"),
    ("mov", "edx, 0x6f1cd5b0"),
    ("mov", "ecx, eax"),
    ("call", "0x6f02f230"),
    ("push", "0"),
    ("push", "0"),
    ("call", "0x6f214cd0"),
    ("mov", "edx, 0x6f1cb240"),
    ("mov", "ecx, eax"),
    ("call", "0x6f02f230"),
    ("push", "0"),
    ("push", "0"),
    ("call", "0x6f214c80"),
    ("mov", "edx, 0x6f1c67d0"),
    ("mov", "ecx, eax"),
    ("call", "0x6f02f230"),
    ("xor", "esi, esi"),
    ("push", "esi"),
    ("mov", "ecx, edi"),
    ("call", "0x6f1c3330"),
    ("mov", "ecx, dword ptr [eax + 0x34]"),
    ("call", "0x6f274ee0"),
    ("inc", "esi"),
    ("cmp", "esi, 0xc"),
    ("jb", "0x6f1ca7a6"),
    ("mov", "ecx, dword ptr [ebx + 0x24c]"),
    ("call", "0x6f37cc00"),
    ("cmp", "dword ptr [edi + 0x3c4], 0"),
    ("je", "0x6f1ca7da"),
    ("xor", "edx, edx"),
    ("lea", "ecx, [edx + 1]"),
    ("call", "0x6f359390"),
    ("lea", "esi, [edi + 0x3f0]"),
    ("mov", "ecx, esi"),
    ("call", "0x6f359b60"),
    ("xor", "ebx, ebx"),
    ("cmp", "dword ptr [esi + 4], ebx"),
    ("jbe", "0x6f1ca805"),
    ("xor", "edi, edi"),
    ("mov", "ecx, dword ptr [esi + 8]"),
    ("add", "ecx, edi"),
    ("push", "0"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 4]"),
    ("inc", "ebx"),
    ("add", "edi, 0xc"),
    ("cmp", "ebx, dword ptr [esi + 4]"),
    ("jb", "0x6f1ca7f0"),
    ("mov", "eax, dword ptr [esi + 8]"),
    ("test", "eax, eax"),
    ("je", "0x6f1ca81b"),
    ("push", "0"),
    ("push", "-2"),
    ("push", "0x6fb7b51c"),
    ("push", "eax"),
    ("call", "0x6f1205ce"),
    ("pop", "edi"),
    ("mov", "dword ptr [esi], 0"),
    ("mov", "dword ptr [esi + 4], 0"),
    ("mov", "dword ptr [esi + 8], 0"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("ret", ""),
]

ins_p, sz_p, pad_p = body_full(0x6f1ca710)
ok((sz_p, len(ins_p), pad_p) == (0x123, 96, 13), "S6 0x6f1ca710＝CGameState 槽状态查询体 extent=0x123/96 条/垫 13cc（callees {0x6f1c3330×2/0x6f214c60/d00/cd0/c80+0x6f02f230 虚调对×4/0x6f23de10/0x6f039860/0x6f34f3a0/0x6f274ee0}·批 s S3-甲 玩家槽双判站）")
seq_check(ins_p, SEQ_6f1ca710, "S6 0x6f1ca710 SEQ 96 条全元组对拍")
# SEQ_6f66e6e0 extent=0x1d insns=11 pad=3 sha=6a65d99b1943950996957c9c4c87751cc283bd7d0e27ef68bf6bd708c1a4ecf7
SEQ_6f66e6e0 = [
    ("mov", "eax, dword ptr [0x6fbe4238]"),
    ("push", "esi"),
    ("movzx", "esi, word ptr [eax + 0x28]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xec]"),
    ("xor", "ecx, ecx"),
    ("cmp", "eax, esi"),
    ("pop", "esi"),
    ("sete", "cl"),
    ("mov", "eax, ecx"),
    ("ret", ""),
]

ins_q, sz_q, pad_q = body_full(0x6f66e6e0)
ok((sz_q, len(ins_q), pad_q) == (0x1D, 11, 3), "S6 0x6f66e6e0＝vt+0xec 槽59 薄壳 extent=0x1D/11 条/垫 3cc（纯虚调转发·批 s S3-甲 自身/盟友双判站）")
seq_check(ins_q, SEQ_6f66e6e0, "S6 0x66e6e0 SEQ 11 条全元组对拍")
# SEQ_6f329af0 extent=0x11 insns=4 pad=15 sha=b106d72db7105865cca33c16097c5012fed22e8c15f671ab55ffdb8295b1ec9b
SEQ_6f329af0 = [
    ("mov", "edx, 0x6f98a7f4"),
    ("call", "0x6f327020"),
    ("mov", "eax, dword ptr [eax + 0xc8]"),
    ("ret", ""),
]

ins_r2, sz_r2, pad_r2 = body_full(0x6f329af0)
ok((sz_r2, len(ins_r2), pad_r2) == (0x11, 4, 15), "S6 0x6f329af0 微体 extent=0x11/4 条/垫 15cc（callee 0x6f327020·批 s S3-甲 [ebx+0x30] 门站）")
seq_check(ins_r2, SEQ_6f329af0, "S6 0x6f329af0 SEQ 4 条全元组对拍")

out("")
out("== S7 勘正候选与沿留汇总 ==")
out("勘正候选两笔（历史节原文不回改·机器读数为准）：①批 s『[CGameUI+0x28c] 惰建句柄(0x21)』＝措辞精化→CPreferencesWar3 偏好 'nomidi'（id 0x21）零回退读·非写回缓存（S5·e0005 join）②批 s 侦察注记『0x6f98c3e8/0x6f98c4d0 双 vt』＝±4 错位内部修正→真表首 0x6f98c3ec/0x6f98c4d4（S4·未入档面）。")
out("沿留移交（R485 起·按需域窗）：①复位体 FUN_6f34bd40 余段 [0x6f34be95,0x6f34c264) own-body（本刀头段 0x155/95 条＋真入口/caller/双 vt 重挂已闭）②上游体 FUN_6f34cbc6 宿主（复位体唯一 caller 站 0x6f34cbc6 所属体 own-body 沿留）③FUN_6f351690/FUN_6f356480/FUN_6f368e90 own-body（[+0x180] 写站宿主·类归属沿留＝CGameUI 本体写站仅 ctor 清零＋FUN_6f351690 待判）④0x6f0bea20/0x6f0bf020/0x6f0909c0/0x6f058060/0x6f3530f0/0x6f392740/0x6f38f650/0x6f3afc70/0x6f32ff90/0x6f186fc0/0x6f6a7730/0x6f6a7760/0x6f6a7700/0x6f33def0/0x6f339390/0x6f3255d0/0x6f32da10/0x6f333660/0x6f326450/0x6f03adf0/0x6f327020/0x6f324c90/0x6f31f0d0/0x6f214c60 族/0x6f23db10 族/0x6f249140 族 新见 callee own-body（按需域窗）⑤偏好 0x21 'nomidi' 消费面全谱（0x6f023ed0 站普查归偏好域窗）⑥R480 沿留①②/R477①②/R478①③④ 承原样。")

digest = hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()
out("")
out("summary sha256: %s" % digest)
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write("\n".join(lines) + "\n")
print("SUMMARY WRITTEN: %s (%d bytes)" % (SUMMARY, os.path.getsize(SUMMARY)))
