#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246x_hotkeychain_ev.py v1 — E-0246 增补批 x：R487 沿留②主面＋③④余力（MENU-RUNAWAY2-EV 续棒 2026-12-19）
#   ② e0335 沿留「热键字符→触发码换算体链」全链走查＝绑定梯 10 槽机读图＋写站三通道零断言＋0x1a00xx 立即数域普查
#     ＋换算链 own-body 族 22 体全转录（0x6f34f280 命中步→尾跳 0x6f391f00→预处理族→e0167/e0192 状态 setter join）
#   ③ id10/11 直调方宿主 own-body 对（FUN_6f350070/FUN_6f34e550·SEH cookie 孪生对·速度直调包装）
#   ④ id30 桩域机语义＝0x6f355ef0 [esi+0x180]∈{1,3} 门复钉＋桩写域 {3,4}（R487 join）＝值域全谱 {1,2,3,4}
#   零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
# 输出: evidence/summaries/e246x-hotkeychain.txt（断言全 PASS + sha256 双跑同哈希；--check 字节恒等）
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246x-hotkeychain.txt")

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

def seq_diff(got, exp):
    bad = [(k, g, e2) for k, (g, e2) in enumerate(zip(got, exp)) if g != e2]
    return (" 差异:%r" % bad[:4]) if bad else ""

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

# ============ S1 换算链面图＝绑定梯 10 槽＋写站三通道零＋0x1a00xx 立即数域＋e0335 具名站对线 ============
out("")
out("== S1 面图＝绑定梯 10 槽机读＋写站三通道零断言＋0x1a00xx 立即数域普查＋e0335 具名站对线 ==")
import re as _re
LADDER = [('0x6f3521ce', '0x434'), ('0x6f3521e0', '0x440'), ('0x6f35221a', '0x438'), ('0x6f35222c', '0x43c'), ('0x6f352241', '0x42c'), ('0x6f3522ca', '0x430'), ('0x6f35234f', '0x444'), ('0x6f352390', '0x44c'), ('0x6f3523d1', '0x448'), ('0x6f3523fd', '0x450')]
MODEREAD = [('0x6f3521ec', '0x408'), ('0x6f352357', '0x40c'), ('0x6f352398', '0x414'), ('0x6f3523d9', '0x410'), ('0x6f352405', '0x418')]
pos = 0
lad = []
mr = []
while True:
    ins = next(md.disasm(tbody[off(0x6f3520f0) + pos:off(0x6f3520f0) + pos + 16], 0x6f3520f0 + pos))
    if ins.mnemonic == "cmp":
        mm = _re.search(r"\+ (0x4[0-9a-f]{2})\]", ins.op_str)
        if mm: lad.append((hex(ins.address), mm.group(1)))
    if ins.mnemonic == "mov":
        mm = _re.search(r"\+ (0x4[0-9a-f]{2})\]", ins.op_str)
        if mm and mm.group(1) in ("0x408", "0x40c", "0x410", "0x414", "0x418"):
            mr.append((hex(ins.address), mm.group(1)))
    pos += ins.size
    if 0x6f3520f0 + pos >= 0x6f35274d: break
ok(lad == LADDER, "S1 绑定梯 cmp 站 10 全表恒等 {0x42c..0x450}（[ebx+0x10] 键值 vs CGameUI 绑定槽）")
ok(mr == MODEREAD, "S1 模式槽读站 5 全表恒等 {0x408..0x418}（槽面板配对读）")
SLOTS = set(v for _, v in LADDER)
wc = []
j = 0
n = len(tbody)
while j < n - 7:
    if tbody[j] == 0x89 and (tbody[j + 1] & 0xC7) == 0x80:
        d2 = struct.unpack("<i", tbody[j + 2:j + 6])[0]
        if d2 in SLOTS: wc.append(("direct", j))
    elif tbody[j] == 0xC7 and (tbody[j + 1] & 0xC7) == 0x80:
        d2 = struct.unpack("<i", tbody[j + 2:j + 6])[0]
        if d2 in SLOTS: wc.append(("c7", j))
    elif tbody[j] == 0x89 and (tbody[j + 1] & 0xC7) == 0x84:
        sib = tbody[j + 2]
        d2 = struct.unpack("<i", tbody[j + 3:j + 7])[0]
        if d2 in SLOTS and (sib >> 6) == 2: wc.append(("sib", j))
    elif tbody[j] == 0x8D and (tbody[j + 1] & 0xC7) == 0x80:
        d2 = struct.unpack("<i", tbody[j + 2:j + 6])[0]
        if d2 in SLOTS: wc.append(("lea", j))
    j += 1
ok(not wc, "S1 绑定槽 10 槽写站三通道（direct/c7/SIB/lea disp32）全 .text 恰 0＝槽填充走块拷或初始化域（负断言带窗）")
PROD = [('0x6f34b6ae', '0x1a0066'), ('0x6f34b6b5', '0x1a0066'), ('0x6f34b6c9', '0x1a0067'), ('0x6f34b6d0', '0x1a0067'), ('0x6f35f94b', '0x1a0064'), ('0x6f35f950', '0x1a0064'), ('0x6f35f95b', '0x1a0065'), ('0x6f35f960', '0x1a0065'), ('0x6f35f96d', '0x1a0068'), ('0x6f35f972', '0x1a0068'), ('0x6f367e34', '0x1a0068'), ('0x6f367ee4', '0x1a0068'), ('0x6f367f63', '0x1a0065'), ('0x6f367fb5', '0x1a0068'), ('0x6f368037', '0x1a0064'), ('0x6f368086', '0x1a0068'), ('0x6f36efad', '0x1a0066'), ('0x6f3725f0', '0x1a0066'), ('0x6f3725f5', '0x1a0066'), ('0x6f372602', '0x1a0067'), ('0x6f372607', '0x1a0067'), ('0x6f3734a5', '0x1a0066'), ('0x6f3734b2', '0x1a0067'), ('0x6f38be1a', '0x1a00cb'), ('0x6f38be1f', '0x1a00cb'), ('0x6f38c4a2', '0x1a0066'), ('0x6f38c4a7', '0x1a0066'), ('0x6f38c4be', '0x1a0067'), ('0x6f38c4c3', '0x1a0067'), ('0x6f390c63', '0x1a0066'), ('0x6f390c70', '0x1a0067'), ('0x6f396d81', '0x1a00ca'), ('0x6f396f76', '0x1a00c9'), ('0x6f3b5573', '0x1a012d'), ('0x6f3c0963', '0x1a0387'), ('0x6f3c0fb7', '0x1a0387'), ('0x6f3c10b7', '0x1a0388'), ('0x6f3c2952', '0x1a0389'), ('0x6f3c2b58', '0x1a0066'), ('0x6f3c2b69', '0x1a0067'), ('0x6f3c3444', '0x1a0066'), ('0x6f3c3449', '0x1a0066'), ('0x6f3c3461', '0x1a0067'), ('0x6f3c3466', '0x1a0067')]
pr = []
j = 0
while j < n - 5:
    if tbody[j] == 0x68:
        v = struct.unpack("<I", tbody[j + 1:j + 5])[0]
        if 0x1A0000 <= v < 0x1B0000: pr.append((hex(TEXT_VA0 + j), hex(v)))
    j += 1
ok(pr == PROD, "S1 0x1a00xx push 立即数站 " + str(len(PROD)) + " 全表恒等＝触发码＝常量域（无算术字符换算体·负断言；strict c7 形恰 0）")
NAMED = [('0x6f352199', '0x6f357f10'), ('0x6f3521a0', '0x6f252350'), ('0x6f3521b7', '0x6f0576f0'), ('0x6f352311', '0x6f3b0600'), ('0x6f35232e', '0x6f3b1b10'), ('0x6f35233e', '0x6f3b1620')]
pos = 0
gd = []
while True:
    ins = next(md.disasm(tbody[off(0x6f3520f0) + pos:off(0x6f3520f0) + pos + 16], 0x6f3520f0 + pos))
    if ins.mnemonic == "call" and ins.op_str.startswith("0x"):
        gd.append((hex(ins.address), ins.op_str))
    pos += ins.size
    if 0x6f3520f0 + pos >= 0x6f35274d: break
ok(all((s, t) in gd for s, t in NAMED), "S1 e0335 具名 6 站对线恒等（0x357f10/0x252350/0x576f0/0x3b0600/0x3b1b10/0x3b1620）")
ok(len(gd) == 53, "S1 键分发主臂 E8 census 恰 53 站（R487 S3 extent join 复钉 [0x6f3520f0,0x6f35274d) 0x65D/462）")

# ============ S2 换算链 own-body 族 22 体全转录（extent+SEQ 全元组+census+尾垫+体 sha+join） ============
out("")
out("== S2 换算链 own-body 族 22 体全转录 ==")

# --- 梯前 prep 体 0x6f252350 ---
B_prep = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8c93b8"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 0x1c"),
    ("push", "ebx"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "ebx, ecx"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("jne", "0x6f2523d9"),
    ("lea", "eax, [ebx - 0x80305]"),
    ("cmp", "eax, 7"),
    ("ja", "0x6f2523d9"),
    ("movzx", "eax, byte ptr [eax + 0x6f2523f0]"),
    ("jmp", "dword ptr [eax*4 + 0x6f2523ec]"),
    ("mov", "ecx, dword ptr [0x6fbe4238]"),
    ("movzx", "eax, word ptr [ecx + 0x28]"),
    ("push", "eax"),
    ("call", "0x6f1c3330"),
    ("test", "eax, eax"),
    ("je", "0x6f2523d9"),
    ("push", "ebx"),
    ("mov", "ecx, eax"),
    ("call", "0x6f0566d0"),
    ("test", "eax, eax"),
    ("je", "0x6f2523d9"),
    ("lea", "ecx, [ebp - 0x28]"),
    ("call", "0x6f24fcc0"),
    ("sub", "bl, 5"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("xor", "edx, edx"),
    ("mov", "byte ptr [ebp - 0x10], bl"),
    ("lea", "ecx, [ebp - 0x28]"),
    ("call", "0x6f24db00"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]
B_prep_E8 = [('0x6f252378', '0x6f30e9a0'), ('0x6f2523a5', '0x6f1c3330'), ('0x6f2523b1', '0x6f0566d0'), ('0x6f2523bd', '0x6f24fcc0'), ('0x6f2523d4', '0x6f24db00')]
B_prep_RETS = ['0x6f2523e8']
B_prep_E8C = ['0x6f3521a0', '0x6f3527da']
B_prep_E9C = []
ins = walk_range(0x6f252350, 0x6f2523e9)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_prep, "S2 梯前 prep 体 0x6f252350 own-body extent [0x6f252350,0x6f2523e9) 0x99/48 条 SEQ 全元组对拍" + seq_diff(got, B_prep))
ok(seg_sha(ins) == "f2957aa71ddd2e921734146634c850dfe9551b34f8443eac1a1a890d5354adc8", "S2 梯前 prep 体 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_prep_RETS, "S2 梯前 prep 体 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_prep_E8, "S2 梯前 prep 体 E8 census 恒等（5 站）")
ok(rdva(0x6f252350 + 0x99, 0) == bytes([]), "S2 梯前 prep 体 尾垫 0cc")
ok([hex(s) for s in e8_census(0x6f252350)] == B_prep_E8C, "S2 梯前 prep 体 进入通道 E8 census 恒等（2 直调）")
ok([hex(s) for s in e9_census(0x6f252350)] == B_prep_E9C, "S2 梯前 prep 体 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(e8_census(0x6f252350) == [0x6f3521a0, 0x6f3527da], "S2 梯前 prep 体 join：e0335 join：梯站 0x6f3521a0＋邻域分派体站 0x6f3527da")

# --- 0x434 命中步 0x6f34f280 ---
B_step434 = [
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("call", "0x6f350a70"),
    ("test", "eax, eax"),
    ("je", "0x6f34f2b4"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("jne", "0x6f34f2b4"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [edi + 0x228]"),
    ("test", "esi, esi"),
    ("je", "0x6f34f2b3"),
    ("push", "1"),
    ("push", "esi"),
    ("mov", "ecx, edi"),
    ("call", "0x6f356ac0"),
    ("mov", "ecx, esi"),
    ("pop", "esi"),
    ("pop", "edi"),
    ("jmp", "0x6f391f00"),
    ("pop", "esi"),
    ("pop", "edi"),
    ("ret", ""),
]
B_step434_E8 = [('0x6f34f283', '0x6f350a70'), ('0x6f34f28c', '0x6f30e9a0'), ('0x6f34f2a5', '0x6f356ac0')]
B_step434_RETS = ['0x6f34f2b5']
B_step434_E8C = ['0x6f3521d8']
B_step434_E9C = []
ins = walk_range(0x6f34f280, 0x6f34f2b6)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_step434, "S2 0x434 命中步 0x6f34f280 own-body extent [0x6f34f280,0x6f34f2b6) 0x36/23 条 SEQ 全元组对拍" + seq_diff(got, B_step434))
ok(seg_sha(ins) == "04dfdc3ffbea1527b054ca5a1f690dc69865bc21b8db78c12b785dcc31d923f3", "S2 0x434 命中步 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_step434_RETS, "S2 0x434 命中步 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_step434_E8, "S2 0x434 命中步 E8 census 恒等（3 站）")
ok(rdva(0x6f34f280 + 0x36, 10) == bytes([0xCC]) * 10, "S2 0x434 命中步 尾垫 10cc")
ok([hex(s) for s in e8_census(0x6f34f280)] == B_step434_E8C, "S2 0x434 命中步 进入通道 E8 census 恒等（1 直调）")
ok([hex(s) for s in e9_census(0x6f34f280)] == B_step434_E9C, "S2 0x434 命中步 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(set([1865747056, 1865476512, 1865771712]) == set(t for s, t in got8), "S2 0x434 命中步 join：e0335 join：0x434 命中步＝0x350a70 门→0x30e9a0 门（e0213 join）→切 [edi+0x228] 面板 0x6f356ac0(1)")
ok(any('+ 0x228]' in i.op_str for i in ins), "S2 0x434 命中步 join op + 0x228]：e0335 join：[edi+0x228] 面板槽读站")
ok(e8_census(0x6f34f280) == [0x6f3521d8], "S2 0x434 命中步 join：唯一直调站 0x6f3521d8∈键分发主臂（e8_census 恰 1）")

# --- 门 helper a70 0x6f350a70 ---
B_gate_a70 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("test", "esi, esi"),
    ("je", "0x6f350a87"),
    ("call", "0x6f099980"),
    ("xor", "edx, edx"),
    ("cmp", "esi, eax"),
    ("pop", "esi"),
    ("sete", "dl"),
    ("mov", "eax, edx"),
    ("ret", ""),
    ("xor", "eax, eax"),
    ("pop", "esi"),
    ("ret", ""),
]
B_gate_a70_E8 = [('0x6f350a77', '0x6f099980')]
B_gate_a70_RETS = ['0x6f350a86', '0x6f350a8a']
B_gate_a70_E8C = ['0x6f214332', '0x6f2143e5', '0x6f214822', '0x6f22beca', '0x6f34e6cc', '0x6f34e72c', '0x6f34f283', '0x6f34f2e9', '0x6f352318', '0x6f3525bc', '0x6f3525ff', '0x6f3526cc', '0x6f35271c', '0x6f357281', '0x6f359412', '0x6f3594b2', '0x6f359e92', '0x6f3669a7', '0x6f39f089', '0x6f3a42c0']
B_gate_a70_E9C = []
ins = walk_range(0x6f350a70, 0x6f350a8b)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_gate_a70, "S2 门 helper a70 0x6f350a70 own-body extent [0x6f350a70,0x6f350a8b) 0x1B/14 条 SEQ 全元组对拍" + seq_diff(got, B_gate_a70))
ok(seg_sha(ins) == "6875106f1b202b819da0283eb01ec30db073bc3f6d2152dd8d73ad9f66872ae1", "S2 门 helper a70 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_gate_a70_RETS, "S2 门 helper a70 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_gate_a70_E8, "S2 门 helper a70 E8 census 恒等（1 站）")
ok(rdva(0x6f350a70 + 0x1b, 5) == bytes([0xCC]) * 5, "S2 门 helper a70 尾垫 5cc")
ok([hex(s) for s in e8_census(0x6f350a70)] == B_gate_a70_E8C, "S2 门 helper a70 进入通道 E8 census 恒等（20 直调）")
ok([hex(s) for s in e9_census(0x6f350a70)] == B_gate_a70_E9C, "S2 门 helper a70 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]

# --- 门 helper a90 0x6f350a90 ---
B_gate_a90 = [
    ("mov", "eax, dword ptr [ecx + 0x41c]"),
    ("test", "eax, eax"),
    ("je", "0x6f350ab2"),
    ("test", "byte ptr [eax + 0xb0], 3"),
    ("jne", "0x6f350ab2"),
    ("cmp", "dword ptr [ecx + 0x180], 1"),
    ("je", "0x6f350ab2"),
    ("mov", "eax, 1"),
    ("ret", ""),
    ("xor", "eax, eax"),
    ("ret", ""),
]
B_gate_a90_E8 = []
B_gate_a90_RETS = ['0x6f350ab1', '0x6f350ab4']
B_gate_a90_E8C = ['0x6f1caffb', '0x6f34edd3', '0x6f352149', '0x6f35249d', '0x6f39329f', '0x6f3b4abc']
B_gate_a90_E9C = []
ins = walk_range(0x6f350a90, 0x6f350ab5)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_gate_a90, "S2 门 helper a90 0x6f350a90 own-body extent [0x6f350a90,0x6f350ab5) 0x25/11 条 SEQ 全元组对拍" + seq_diff(got, B_gate_a90))
ok(seg_sha(ins) == "2ae7cd269af4a52b58d77cc5d969cd93e5202e139ca110d39eabefc56c637acd", "S2 门 helper a90 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_gate_a90_RETS, "S2 门 helper a90 ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_gate_a90_E8, "S2 门 helper a90 E8 census 恒等（0 站）")
ok(rdva(0x6f350a90 + 0x25, 11) == bytes([0xCC]) * 11, "S2 门 helper a90 尾垫 11cc")
ok([hex(s) for s in e8_census(0x6f350a90)] == B_gate_a90_E8C, "S2 门 helper a90 进入通道 E8 census 恒等（6 直调）")
ok([hex(s) for s in e9_census(0x6f350a90)] == B_gate_a90_E9C, "S2 门 helper a90 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]

# --- 尾跳体 1f00 0x6f391f00 ---
B_tail_1f00 = [
    ("push", "esi"),
    ("push", "0"),
    ("mov", "esi, ecx"),
    ("call", "0x6f3b1b10"),
    ("mov", "ecx, dword ptr [esi + 0x18]"),
    ("push", "4"),
    ("call", "0x6f3b1ea0"),
    ("mov", "eax, dword ptr [esi + 0x18]"),
    ("pop", "esi"),
    ("mov", "dword ptr [eax + 0x174], 1"),
    ("ret", ""),
]
B_tail_1f00_E8 = [('0x6f391f05', '0x6f3b1b10'), ('0x6f391f0f', '0x6f3b1ea0')]
B_tail_1f00_RETS = ['0x6f391f22']
B_tail_1f00_E8C = []
B_tail_1f00_E9C = ['0x6f34f2ae']
ins = walk_range(0x6f391f00, 0x6f391f23)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_tail_1f00, "S2 尾跳体 1f00 0x6f391f00 own-body extent [0x6f391f00,0x6f391f23) 0x23/11 条 SEQ 全元组对拍" + seq_diff(got, B_tail_1f00))
ok(seg_sha(ins) == "8fb92db254650ec7c275d1290043b350deea144c6969de3b091241cafec9e8e7", "S2 尾跳体 1f00 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_tail_1f00_RETS, "S2 尾跳体 1f00 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_tail_1f00_E8, "S2 尾跳体 1f00 E8 census 恒等（2 站）")
ok(rdva(0x6f391f00 + 0x23, 13) == bytes([0xCC]) * 13, "S2 尾跳体 1f00 尾垫 13cc")
ok([hex(s) for s in e8_census(0x6f391f00)] == B_tail_1f00_E8C, "S2 尾跳体 1f00 进入通道 E8 census 恒等（0 直调）")
ok([hex(s) for s in e9_census(0x6f391f00)] == B_tail_1f00_E9C, "S2 尾跳体 1f00 进入通道 E9 census 恒等（1 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok([t for s, t in got8] == [0x6f3b1b10, 0x6f3b1ea0], "S2 尾跳体 1f00 join：预处理族 join：调 0x6f3b1b10＋0x6f3b1ea0（e0335 预处理对）")
ok(e9_census(0x6f391f00) == [0x6f34f2ae], "S2 尾跳体 1f00 join：唯一进入＝step434 尾跳站 0x6f34f2ae（E9 恰 1）")

# --- 0x204..0x207 臂 0x6f357f10 ---
B_arm204 = [
    ("add", "ecx, 0xfffffdfc"),
    ("cmp", "ecx, 3"),
    ("ja", "0x6f357f4e"),
    ("jmp", "dword ptr [ecx*4 + 0x6f357f54]"),
    ("neg", "edx"),
    ("sbb", "edx, edx"),
    ("lea", "eax, [edx + 0x80306]"),
    ("ret", ""),
    ("neg", "edx"),
    ("sbb", "edx, edx"),
    ("lea", "eax, [edx + 0x80308]"),
    ("ret", ""),
    ("neg", "edx"),
    ("sbb", "edx, edx"),
    ("lea", "eax, [edx + 0x8030c]"),
    ("ret", ""),
    ("neg", "edx"),
    ("sbb", "edx, edx"),
    ("lea", "eax, [edx + 0x8030a]"),
    ("ret", ""),
    ("xor", "eax, eax"),
    ("ret", ""),
]
B_arm204_E8 = []
B_arm204_RETS = ['0x6f357f2c', '0x6f357f37', '0x6f357f42', '0x6f357f4d', '0x6f357f50']
B_arm204_E8C = ['0x6f352199', '0x6f3527d3']
B_arm204_E9C = []
ins = walk_range(0x6f357f10, 0x6f357f51)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_arm204, "S2 0x204..0x207 臂 0x6f357f10 own-body extent [0x6f357f10,0x6f357f51) 0x41/22 条 SEQ 全元组对拍" + seq_diff(got, B_arm204))
ok(seg_sha(ins) == "7b9d0f908d931dcbc11c90ed65b2469c4799e72dd23a3238941f015d8bfbbe16", "S2 0x204..0x207 臂 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_arm204_RETS, "S2 0x204..0x207 臂 ret 站表恒等（5 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_arm204_E8, "S2 0x204..0x207 臂 E8 census 恒等（0 站）")
ok(rdva(0x6f357f10 + 0x41, 0) == bytes([]), "S2 0x204..0x207 臂 尾垫 0cc")
ok([hex(s) for s in e8_census(0x6f357f10)] == B_arm204_E8C, "S2 0x204..0x207 臂 进入通道 E8 census 恒等（2 直调）")
ok([hex(s) for s in e9_census(0x6f357f10)] == B_arm204_E9C, "S2 0x204..0x207 臂 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(e8_census(0x6f357f10) == [0x6f352199, 0x6f3527d3], "S2 0x204..0x207 臂 join：e0335 join：梯站 0x6f352199＋邻域分派体站 0x6f3527d3（机读双 caller）")
ok(got8 == [] and len(B_arm204_RETS) == 5, "S2 0x204..0x207 臂 join：零 call＋ret 5 站＝纯早退梯体")

# --- 0x448 臂 0x6f352d70 ---
B_arm448 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ecx"),
    ("push", "ebx"),
    ("push", "esi"),
    ("call", "0x6f023e00"),
    ("mov", "esi, eax"),
    ("lea", "eax, [ebp - 4]"),
    ("push", "eax"),
    ("push", "0x38"),
    ("mov", "ecx, esi"),
    ("call", "0x6f023ed0"),
    ("xor", "ebx, ebx"),
    ("mov", "ecx, esi"),
    ("cmp", "dword ptr [ebp + 8], ebx"),
    ("setne", "bl"),
    ("xor", "eax, eax"),
    ("add", "ebx, dword ptr [ebp - 4]"),
    ("cmp", "ebx, 2"),
    ("cmova", "ebx, eax"),
    ("push", "ebx"),
    ("push", "0x38"),
    ("call", "0x6f025a70"),
    ("push", "ebx"),
    ("push", "0x38"),
    ("mov", "ecx, esi"),
    ("call", "0x6f023310"),
    ("pop", "esi"),
    ("mov", "eax, 1"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_arm448_E8 = [('0x6f352d76', '0x6f023e00'), ('0x6f352d85', '0x6f023ed0'), ('0x6f352da2', '0x6f025a70'), ('0x6f352dac', '0x6f023310')]
B_arm448_RETS = ['0x6f352dbb']
B_arm448_E8C = ['0x6f34b766', '0x6f3523ec', '0x6f352d63']
B_arm448_E9C = []
ins = walk_range(0x6f352d70, 0x6f352dbe)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_arm448, "S2 0x448 臂 0x6f352d70 own-body extent [0x6f352d70,0x6f352dbe) 0x4E/33 条 SEQ 全元组对拍" + seq_diff(got, B_arm448))
ok(seg_sha(ins) == "3a58de49293e43f7cb499a670a33ddae6d125fe1fd9324ae52c36a72cc5ecf80", "S2 0x448 臂 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_arm448_RETS, "S2 0x448 臂 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_arm448_E8, "S2 0x448 臂 E8 census 恒等（4 站）")
ok(rdva(0x6f352d70 + 0x4e, 2) == bytes([0xCC]) * 2, "S2 0x448 臂 尾垫 2cc")
ok([hex(s) for s in e8_census(0x6f352d70)] == B_arm448_E8C, "S2 0x448 臂 进入通道 E8 census 恒等（3 直调）")
ok([hex(s) for s in e9_census(0x6f352d70)] == B_arm448_E9C, "S2 0x448 臂 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(e8_census(0x6f352d70) == [0x6f34b766, 0x6f3523ec, 0x6f352d63], "S2 0x448 臂 join：机读三 caller＝CGameUI ctor 站 0x6f34b766＋梯站 0x6f3523ec＋前体尾站 0x6f352d63")

# --- 0x444 臂主体 0x6f3573b0 ---
B_arm444_main = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("xor", "edx, edx"),
    ("mov", "eax, dword ptr [esi + 0x3c0]"),
    ("cmp", "dword ptr [eax + 0x62c], edx"),
    ("je", "0x6f3573fc"),
    ("mov", "ecx, 0x6f98c660"),
    ("call", "0x6f324ad0"),
    ("mov", "ecx, dword ptr [esi + 0x40c]"),
    ("push", "eax"),
    ("push", "1"),
    ("call", "0x6f0bba40"),
    ("xor", "edx, edx"),
    ("mov", "ecx, 0x6f98c684"),
    ("call", "0x6f324ad0"),
    ("mov", "ecx, dword ptr [esi + 0x40c]"),
    ("push", "eax"),
    ("push", "2"),
    ("call", "0x6f0bba40"),
    ("mov", "ecx, 0x6f98c6a8"),
    ("jmp", "0x6f357433"),
    ("mov", "ecx, 0x6f98c6cc"),
    ("call", "0x6f324ad0"),
    ("mov", "ecx, dword ptr [esi + 0x40c]"),
    ("push", "eax"),
    ("push", "1"),
    ("call", "0x6f0bba40"),
    ("xor", "edx, edx"),
    ("mov", "ecx, 0x6f98c6f0"),
    ("call", "0x6f324ad0"),
    ("mov", "ecx, dword ptr [esi + 0x40c]"),
    ("push", "eax"),
    ("push", "2"),
    ("call", "0x6f0bba40"),
    ("mov", "ecx, 0x6f98c714"),
    ("xor", "edx, edx"),
    ("call", "0x6f324ad0"),
    ("mov", "ecx, dword ptr [esi + 0x40c]"),
    ("push", "eax"),
    ("push", "0"),
    ("call", "0x6f0bba40"),
    ("pop", "esi"),
    ("ret", ""),
]
B_arm444_main_E8 = [('0x6f3573c8', '0x6f324ad0'), ('0x6f3573d6', '0x6f0bba40'), ('0x6f3573e2', '0x6f324ad0'), ('0x6f3573f0', '0x6f0bba40'), ('0x6f357401', '0x6f324ad0'), ('0x6f35740f', '0x6f0bba40'), ('0x6f35741b', '0x6f324ad0'), ('0x6f357429', '0x6f0bba40'), ('0x6f357435', '0x6f324ad0'), ('0x6f357443', '0x6f0bba40')]
B_arm444_main_RETS = ['0x6f357449']
B_arm444_main_E8C = ['0x6f350574', '0x6f35237f', '0x6f3530d8']
B_arm444_main_E9C = []
ins = walk_range(0x6f3573b0, 0x6f35744a)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_arm444_main, "S2 0x444 臂主体 0x6f3573b0 own-body extent [0x6f3573b0,0x6f35744a) 0x9A/43 条 SEQ 全元组对拍" + seq_diff(got, B_arm444_main))
ok(seg_sha(ins) == "b786a463109c61fc4774f3b2941edacbcb00dc7c580d58de24de15a186e1d059", "S2 0x444 臂主体 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_arm444_main_RETS, "S2 0x444 臂主体 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_arm444_main_E8, "S2 0x444 臂主体 E8 census 恒等（10 站）")
ok(rdva(0x6f3573b0 + 0x9a, 6) == bytes([0xCC]) * 6, "S2 0x444 臂主体 尾垫 6cc")
ok([hex(s) for s in e8_census(0x6f3573b0)] == B_arm444_main_E8C, "S2 0x444 臂主体 进入通道 E8 census 恒等（3 直调）")
ok([hex(s) for s in e9_census(0x6f3573b0)] == B_arm444_main_E9C, "S2 0x444 臂主体 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]

# --- 0x444 臂 setter(0x62c) 0x6f3b4fe0 ---
B_arm444_set = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [ecx + 0x62c], esi"),
    ("mov", "dword ptr [ecx + 0x61c], 1"),
    ("call", "0x6f023e00"),
    ("push", "esi"),
    ("push", "0x3a"),
    ("mov", "ecx, eax"),
    ("call", "0x6f025a70"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_arm444_set_E8 = [('0x6f3b4ff7', '0x6f023e00'), ('0x6f3b5001', '0x6f025a70')]
B_arm444_set_RETS = ['0x6f3b5008']
B_arm444_set_E8C = ['0x6f352378', '0x6f3530d1', '0x6f3830d7']
B_arm444_set_E9C = []
ins = walk_range(0x6f3b4fe0, 0x6f3b500b)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_arm444_set, "S2 0x444 臂 setter(0x62c) 0x6f3b4fe0 own-body extent [0x6f3b4fe0,0x6f3b500b) 0x2B/14 条 SEQ 全元组对拍" + seq_diff(got, B_arm444_set))
ok(seg_sha(ins) == "e56fcc627054ae46e15e594e67af236bc95816134f52c7dfe84110ded79955ee", "S2 0x444 臂 setter(0x62c) 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_arm444_set_RETS, "S2 0x444 臂 setter(0x62c) ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_arm444_set_E8, "S2 0x444 臂 setter(0x62c) E8 census 恒等（2 站）")
ok(rdva(0x6f3b4fe0 + 0x2b, 5) == bytes([0xCC]) * 5, "S2 0x444 臂 setter(0x62c) 尾垫 5cc")
ok([hex(s) for s in e8_census(0x6f3b4fe0)] == B_arm444_set_E8C, "S2 0x444 臂 setter(0x62c) 进入通道 E8 census 恒等（3 直调）")
ok([hex(s) for s in e9_census(0x6f3b4fe0)] == B_arm444_set_E9C, "S2 0x444 臂 setter(0x62c) 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]

# --- 0x44c 臂主体 0x6f356270 ---
B_arm44c_main = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("xor", "edx, edx"),
    ("mov", "eax, dword ptr [esi + 0x3c0]"),
    ("cmp", "dword ptr [eax + 0x630], edx"),
    ("je", "0x6f3562bc"),
    ("mov", "ecx, 0x6f98c794"),
    ("call", "0x6f324ad0"),
    ("mov", "ecx, dword ptr [esi + 0x414]"),
    ("push", "eax"),
    ("push", "1"),
    ("call", "0x6f0bba40"),
    ("xor", "edx, edx"),
    ("mov", "ecx, 0x6f98c7b4"),
    ("call", "0x6f324ad0"),
    ("mov", "ecx, dword ptr [esi + 0x414]"),
    ("push", "eax"),
    ("push", "2"),
    ("call", "0x6f0bba40"),
    ("mov", "ecx, 0x6f98c7d4"),
    ("jmp", "0x6f3562f3"),
    ("mov", "ecx, 0x6f98c7f8"),
    ("call", "0x6f324ad0"),
    ("mov", "ecx, dword ptr [esi + 0x414]"),
    ("push", "eax"),
    ("push", "1"),
    ("call", "0x6f0bba40"),
    ("xor", "edx, edx"),
    ("mov", "ecx, 0x6f98c81c"),
    ("call", "0x6f324ad0"),
    ("mov", "ecx, dword ptr [esi + 0x414]"),
    ("push", "eax"),
    ("push", "2"),
    ("call", "0x6f0bba40"),
    ("mov", "ecx, 0x6f98c840"),
    ("xor", "edx, edx"),
    ("call", "0x6f324ad0"),
    ("mov", "ecx, dword ptr [esi + 0x414]"),
    ("push", "eax"),
    ("push", "0"),
    ("call", "0x6f0bba40"),
    ("pop", "esi"),
    ("ret", ""),
]
B_arm44c_main_E8 = [('0x6f356288', '0x6f324ad0'), ('0x6f356296', '0x6f0bba40'), ('0x6f3562a2', '0x6f324ad0'), ('0x6f3562b0', '0x6f0bba40'), ('0x6f3562c1', '0x6f324ad0'), ('0x6f3562cf', '0x6f0bba40'), ('0x6f3562db', '0x6f324ad0'), ('0x6f3562e9', '0x6f0bba40'), ('0x6f3562f5', '0x6f324ad0'), ('0x6f356303', '0x6f0bba40')]
B_arm44c_main_RETS = ['0x6f356309']
B_arm44c_main_E8C = ['0x6f34d4ec', '0x6f350582', '0x6f3523c0', '0x6f353028']
B_arm44c_main_E9C = []
ins = walk_range(0x6f356270, 0x6f35630a)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_arm44c_main, "S2 0x44c 臂主体 0x6f356270 own-body extent [0x6f356270,0x6f35630a) 0x9A/43 条 SEQ 全元组对拍" + seq_diff(got, B_arm44c_main))
ok(seg_sha(ins) == "51a402360a8061c85783eba3c5c9a21c0e437e9a871eadee805b1cc46a152669", "S2 0x44c 臂主体 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_arm44c_main_RETS, "S2 0x44c 臂主体 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_arm44c_main_E8, "S2 0x44c 臂主体 E8 census 恒等（10 站）")
ok(rdva(0x6f356270 + 0x9a, 6) == bytes([0xCC]) * 6, "S2 0x44c 臂主体 尾垫 6cc")
ok([hex(s) for s in e8_census(0x6f356270)] == B_arm44c_main_E8C, "S2 0x44c 臂主体 进入通道 E8 census 恒等（4 直调）")
ok([hex(s) for s in e9_census(0x6f356270)] == B_arm44c_main_E9C, "S2 0x44c 臂主体 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]

# --- 0x44c 臂 setter(0x630) 0x6f3b4b70 ---
B_arm44c_set = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [ecx + 0x630], esi"),
    ("mov", "dword ptr [ecx + 0x61c], 1"),
    ("call", "0x6f023e00"),
    ("push", "esi"),
    ("push", "0x39"),
    ("mov", "ecx, eax"),
    ("call", "0x6f025a70"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_arm44c_set_E8 = [('0x6f3b4b87', '0x6f023e00'), ('0x6f3b4b91', '0x6f025a70')]
B_arm44c_set_RETS = ['0x6f3b4b98']
B_arm44c_set_E8C = ['0x6f34d4e5', '0x6f3523b9', '0x6f353021', '0x6f3830b9']
B_arm44c_set_E9C = []
ins = walk_range(0x6f3b4b70, 0x6f3b4b9b)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_arm44c_set, "S2 0x44c 臂 setter(0x630) 0x6f3b4b70 own-body extent [0x6f3b4b70,0x6f3b4b9b) 0x2B/14 条 SEQ 全元组对拍" + seq_diff(got, B_arm44c_set))
ok(seg_sha(ins) == "4e9c7620427d7d3655e0bc4f748fe110d6e5854a1f7ef40035e92c643b1a23ec", "S2 0x44c 臂 setter(0x630) 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_arm44c_set_RETS, "S2 0x44c 臂 setter(0x630) ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_arm44c_set_E8, "S2 0x44c 臂 setter(0x630) E8 census 恒等（2 站）")
ok(rdva(0x6f3b4b70 + 0x2b, 5) == bytes([0xCC]) * 5, "S2 0x44c 臂 setter(0x630) 尾垫 5cc")
ok([hex(s) for s in e8_census(0x6f3b4b70)] == B_arm44c_set_E8C, "S2 0x44c 臂 setter(0x630) 进入通道 E8 census 恒等（4 直调）")
ok([hex(s) for s in e9_census(0x6f3b4b70)] == B_arm44c_set_E9C, "S2 0x44c 臂 setter(0x630) 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]

# --- 邻体 1f00 0x6f351f00 ---
B_b_1f00 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ecx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("call", "0x6f023e00"),
    ("mov", "esi, eax"),
    ("lea", "eax, [ebp - 4]"),
    ("push", "eax"),
    ("push", "0x2c"),
    ("mov", "ecx, esi"),
    ("call", "0x6f023ed0"),
    ("xor", "edx, edx"),
    ("mov", "ecx, esi"),
    ("cmp", "dword ptr [ebp - 4], edx"),
    ("sete", "dl"),
    ("push", "edx"),
    ("push", "0x2c"),
    ("call", "0x6f025a70"),
    ("mov", "ecx, edi"),
    ("call", "0x6f356380"),
    ("pop", "edi"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]
B_b_1f00_E8 = [('0x6f351f08', '0x6f023e00'), ('0x6f351f17', '0x6f023ed0'), ('0x6f351f29', '0x6f025a70'), ('0x6f351f30', '0x6f356380')]
B_b_1f00_RETS = ['0x6f351f3f']
B_b_1f00_E8C = ['0x6f351ef1', '0x6f352423']
B_b_1f00_E9C = []
ins = walk_range(0x6f351f00, 0x6f351f40)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_b_1f00, "S2 邻体 1f00 0x6f351f00 own-body extent [0x6f351f00,0x6f351f40) 0x40/28 条 SEQ 全元组对拍" + seq_diff(got, B_b_1f00))
ok(seg_sha(ins) == "8a19f2330260f0aff4c7c2ace71235bf5a8758be5fe0dfcfdbbf2a3451913240", "S2 邻体 1f00 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_b_1f00_RETS, "S2 邻体 1f00 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_b_1f00_E8, "S2 邻体 1f00 E8 census 恒等（4 站）")
ok(rdva(0x6f351f00 + 0x40, 0) == bytes([]), "S2 邻体 1f00 尾垫 0cc")
ok([hex(s) for s in e8_census(0x6f351f00)] == B_b_1f00_E8C, "S2 邻体 1f00 进入通道 E8 census 恒等（2 直调）")
ok([hex(s) for s in e9_census(0x6f351f00)] == B_b_1f00_E9C, "S2 邻体 1f00 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(e8_census(0x6f351f00) == [0x6f351ef1, 0x6f352423], "S2 邻体 1f00 join：机读双 caller＝前体尾站＋梯站 0x6f352423")

# --- 邻体 3510 0x6f353510 ---
B_b_3510 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("xor", "ecx, ecx"),
    ("call", "0x6f0576f0"),
    ("neg", "eax"),
    ("mov", "ecx, esi"),
    ("sbb", "eax, eax"),
    ("inc", "eax"),
    ("push", "eax"),
    ("call", "0x6f357d90"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", "4"),
]
B_b_3510_E8 = [('0x6f353515', '0x6f0576f0'), ('0x6f353522', '0x6f357d90')]
B_b_3510_RETS = ['0x6f35352d']
B_b_3510_E8C = ['0x6f3524e5']
B_b_3510_E9C = []
ins = walk_range(0x6f353510, 0x6f353530)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_b_3510, "S2 邻体 3510 0x6f353510 own-body extent [0x6f353510,0x6f353530) 0x20/13 条 SEQ 全元组对拍" + seq_diff(got, B_b_3510))
ok(seg_sha(ins) == "b1b5587cea36479b8f0e55ac1f8010c6fa84239f48264548856c66acf89f9e2e", "S2 邻体 3510 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_b_3510_RETS, "S2 邻体 3510 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_b_3510_E8, "S2 邻体 3510 E8 census 恒等（2 站）")
ok(rdva(0x6f353510 + 0x20, 0) == bytes([]), "S2 邻体 3510 尾垫 0cc")
ok([hex(s) for s in e8_census(0x6f353510)] == B_b_3510_E8C, "S2 邻体 3510 进入通道 E8 census 恒等（1 直调）")
ok([hex(s) for s in e9_census(0x6f353510)] == B_b_3510_E9C, "S2 邻体 3510 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(e8_census(0x6f353510) == [0x6f3524e5], "S2 邻体 3510 join：唯一直调站 0x6f3524e5∈键分发主臂（e0333g 归属勘正注记面）")

# --- 链 5480（e0223 join） 0x6f3a5480 ---
B_ch_5480 = [
    ("xor", "edx, edx"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("lea", "ecx, [edx + 1]"),
    ("call", "0x6f34f3a0"),
    ("test", "eax, eax"),
    ("je", "0x6f3a54be"),
    ("mov", "ecx, eax"),
    ("call", "0x6f354680"),
    ("call", "0x6f30e3c0"),
    ("mov", "ecx, dword ptr [esi + 0x134]"),
    ("test", "eax, eax"),
    ("mov", "eax, dword ptr [ecx]"),
    ("je", "0x6f3a54b7"),
    ("push", "1"),
    ("push", "2"),
    ("call", "dword ptr [eax + 0x70]"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", ""),
    ("push", "0"),
    ("push", "1"),
    ("call", "dword ptr [eax + 0x70]"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", ""),
]
B_ch_5480_E8 = [('0x6f3a5488', '0x6f34f3a0'), ('0x6f3a5493', '0x6f354680'), ('0x6f3a5498', '0x6f30e3c0')]
B_ch_5480_RETS = ['0x6f3a54b6', '0x6f3a54c4']
B_ch_5480_E8C = ['0x6f352472', '0x6f3a069e']
B_ch_5480_E9C = []
ins = walk_range(0x6f3a5480, 0x6f3a54c5)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_ch_5480, "S2 链 5480（e0223 join） 0x6f3a5480 own-body extent [0x6f3a5480,0x6f3a54c5) 0x45/26 条 SEQ 全元组对拍" + seq_diff(got, B_ch_5480))
ok(seg_sha(ins) == "7d765e5f328cc593385a7c4f3d9bd6f5c699f796f44dd93820a8b0846e488067", "S2 链 5480（e0223 join） 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_ch_5480_RETS, "S2 链 5480（e0223 join） ret 站表恒等（2 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_ch_5480_E8, "S2 链 5480（e0223 join） E8 census 恒等（3 站）")
ok(rdva(0x6f3a5480 + 0x45, 11) == bytes([0xCC]) * 11, "S2 链 5480（e0223 join） 尾垫 11cc")
ok([hex(s) for s in e8_census(0x6f3a5480)] == B_ch_5480_E8C, "S2 链 5480（e0223 join） 进入通道 E8 census 恒等（2 直调）")
ok([hex(s) for s in e9_census(0x6f3a5480)] == B_ch_5480_E9C, "S2 链 5480（e0223 join） 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(e8_census(0x6f3a5480) == [0x6f352472, 0x6f3a069e], "S2 链 5480（e0223 join） join：机读双 caller＝梯站＋0x6f3a069e（e0223 identity join）")

# --- 链 8360（e0255/e0340 join） 0x6f3a8360 ---
B_ch_8360 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x108"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("push", "0"),
    ("push", "0x104"),
    ("lea", "eax, [ebp - 0x108]"),
    ("mov", "edx, 0x6f990bf4"),
    ("push", "eax"),
    ("mov", "ecx, 0x6f951b14"),
    ("call", "0x6f02a420"),
    ("push", "0x104"),
    ("push", "0x6f965f60"),
    ("lea", "eax, [ebp - 0x108]"),
    ("push", "eax"),
    ("call", "0x6f12063a"),
    ("lea", "ecx, [ebp - 0x108]"),
    ("call", "0x6f2528f0"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("xor", "ecx, ebp"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]
B_ch_8360_E8 = [('0x6f3a838b', '0x6f02a420'), ('0x6f3a83a1', '0x6f12063a'), ('0x6f3a83ac', '0x6f2528f0'), ('0x6f3a83b6', '0x6f771125')]
B_ch_8360_RETS = ['0x6f3a83be']
B_ch_8360_E8C = ['0x6f35256e']
B_ch_8360_E9C = []
ins = walk_range(0x6f3a8360, 0x6f3a83bf)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_ch_8360, "S2 链 8360（e0255/e0340 join） 0x6f3a8360 own-body extent [0x6f3a8360,0x6f3a83bf) 0x5F/26 条 SEQ 全元组对拍" + seq_diff(got, B_ch_8360))
ok(seg_sha(ins) == "eaa396b1c528a3782334654e1b8ac98489f882a365c78b956d45624c8e642fae", "S2 链 8360（e0255/e0340 join） 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_ch_8360_RETS, "S2 链 8360（e0255/e0340 join） ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_ch_8360_E8, "S2 链 8360（e0255/e0340 join） E8 census 恒等（4 站）")
ok(rdva(0x6f3a8360 + 0x5f, 1) == bytes([0xCC]) * 1, "S2 链 8360（e0255/e0340 join） 尾垫 1cc")
ok([hex(s) for s in e8_census(0x6f3a8360)] == B_ch_8360_E8C, "S2 链 8360（e0255/e0340 join） 进入通道 E8 census 恒等（1 直调）")
ok([hex(s) for s in e9_census(0x6f3a8360)] == B_ch_8360_E9C, "S2 链 8360（e0255/e0340 join） 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(e8_census(0x6f3a8360) == [0x6f35256e], "S2 链 8360（e0255/e0340 join） join：唯一直调站 0x6f35256e∈键分发主臂（e0255/e0340 identity join）")

# --- 链 2790（e0210d18 join） 0x6f252790 ---
B_ch_2790 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8c9488"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 0x18"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "dword ptr [ebp - 0x20], 0"),
    ("mov", "dword ptr [ebp - 0x1c], 0xa0061"),
    ("mov", "dword ptr [ebp - 0x18], 0"),
    ("mov", "dword ptr [ebp - 0x14], 2"),
    ("mov", "word ptr [ebp - 0x10], 0x61"),
    ("mov", "dword ptr [ebp - 0x24], 0x6f97327c"),
    ("xor", "edx, edx"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("lea", "ecx, [ebp - 0x24]"),
    ("call", "0x6f24e0c0"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]
B_ch_2790_E8 = [('0x6f2527ea', '0x6f24e0c0')]
B_ch_2790_RETS = ['0x6f2527fd']
B_ch_2790_E8C = ['0x6f3524c8']
B_ch_2790_E9C = []
ins = walk_range(0x6f252790, 0x6f2527fe)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_ch_2790, "S2 链 2790（e0210d18 join） 0x6f252790 own-body extent [0x6f252790,0x6f2527fe) 0x6E/28 条 SEQ 全元组对拍" + seq_diff(got, B_ch_2790))
ok(seg_sha(ins) == "0af0ded9c6e0395d50eb61b01f5d045d6b2ade13611dd33e581deffb5551dae3", "S2 链 2790（e0210d18 join） 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_ch_2790_RETS, "S2 链 2790（e0210d18 join） ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_ch_2790_E8, "S2 链 2790（e0210d18 join） E8 census 恒等（1 站）")
ok(rdva(0x6f252790 + 0x6e, 2) == bytes([0xCC]) * 2, "S2 链 2790（e0210d18 join） 尾垫 2cc")
ok([hex(s) for s in e8_census(0x6f252790)] == B_ch_2790_E8C, "S2 链 2790（e0210d18 join） 进入通道 E8 census 恒等（1 直调）")
ok([hex(s) for s in e9_census(0x6f252790)] == B_ch_2790_E9C, "S2 链 2790（e0210d18 join） 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(e8_census(0x6f252790) == [0x6f3524c8], "S2 链 2790（e0210d18 join） join：唯一直调站 0x6f3524c8∈键分发主臂（e0210d18 identity join）")

# --- 预处理头 3b0600 0x6f3b0600 ---
B_pp_head = [
    ("push", "esi"),
    ("push", "0"),
    ("mov", "esi, ecx"),
    ("call", "0x6f3b1b10"),
    ("mov", "ecx, dword ptr [esi + 0x18]"),
    ("push", "1"),
    ("call", "0x6f3b1ea0"),
    ("pop", "esi"),
    ("ret", ""),
]
B_pp_head_E8 = [('0x6f3b0605', '0x6f3b1b10'), ('0x6f3b060f', '0x6f3b1ea0')]
B_pp_head_RETS = ['0x6f3b0615']
B_pp_head_E8C = ['0x6f352311', '0x6f352627', '0x6f3930c1', '0x6f3a0b45']
B_pp_head_E9C = []
ins = walk_range(0x6f3b0600, 0x6f3b0616)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_pp_head, "S2 预处理头 3b0600 0x6f3b0600 own-body extent [0x6f3b0600,0x6f3b0616) 0x16/9 条 SEQ 全元组对拍" + seq_diff(got, B_pp_head))
ok(seg_sha(ins) == "98d3a845737cfe72c4b73a3ba06f404789ff93dd347ed66d67d00a710ffaba6b", "S2 预处理头 3b0600 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_pp_head_RETS, "S2 预处理头 3b0600 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_pp_head_E8, "S2 预处理头 3b0600 E8 census 恒等（2 站）")
ok(rdva(0x6f3b0600 + 0x16, 10) == bytes([0xCC]) * 10, "S2 预处理头 3b0600 尾垫 10cc")
ok([hex(s) for s in e8_census(0x6f3b0600)] == B_pp_head_E8C, "S2 预处理头 3b0600 进入通道 E8 census 恒等（4 直调）")
ok([hex(s) for s in e9_census(0x6f3b0600)] == B_pp_head_E9C, "S2 预处理头 3b0600 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(e8_census(0x6f3b0600) == [0x6f352311, 0x6f352627, 0x6f3930c1, 0x6f3a0b45], "S2 预处理头 3b0600 join：机读四 caller＝梯双站＋0x6f3930c1＋e0209 C4 路由器 case0 站 0x6f3a0b45∈FUN_6f3a0af0（containment 机读核）")

# --- 预处理主 3b1b10（e0192 子 tab setter） 0x6f3b1b10 ---
B_pp_tab = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("mov", "ecx, dword ptr [esi + 0x14]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3b1b25"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd0]"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [esi + 0xc], eax"),
    ("cmp", "eax, 3"),
    ("ja", "0x6f3b1c00"),
    ("push", "edi"),
    ("jmp", "dword ptr [eax*4 + 0x6f3b1c14]"),
    ("mov", "edi, dword ptr [esi + 0x18]"),
    ("test", "edi, edi"),
    ("je", "0x6f3b1b46"),
    ("inc", "dword ptr [edi + 4]"),
    ("mov", "ecx, dword ptr [esi + 0x14]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3b1b56"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f3b1b56"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("xor", "ecx, ecx"),
    ("mov", "dword ptr [esi + 0x14], edi"),
    ("call", "0x6f30df40"),
    ("xor", "ecx, ecx"),
    ("cmp", "al, 0xff"),
    ("setne", "cl"),
    ("push", "ecx"),
    ("mov", "ecx, esi"),
    ("call", "0x6f3b2760"),
    ("jmp", "0x6f3b1bff"),
    ("mov", "edi, dword ptr [esi + 0x1c]"),
    ("test", "edi, edi"),
    ("je", "0x6f3b1b7e"),
    ("inc", "dword ptr [edi + 4]"),
    ("mov", "ecx, dword ptr [esi + 0x14]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3b1b8e"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f3b1b8e"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "dword ptr [esi + 0x14], edi"),
    ("mov", "ecx, dword ptr [esi + 0x1c]"),
    ("call", "0x6f39db20"),
    ("jmp", "0x6f3b1bff"),
    ("mov", "edi, dword ptr [esi + 0x20]"),
    ("test", "edi, edi"),
    ("je", "0x6f3b1ba5"),
    ("inc", "dword ptr [edi + 4]"),
    ("mov", "ecx, dword ptr [esi + 0x14]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3b1bb5"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f3b1bb5"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "ecx, edi"),
    ("mov", "dword ptr [esi + 0x14], edi"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3b1bc6"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd4]"),
    ("push", "1"),
    ("jmp", "0x6f3b1bf7"),
    ("mov", "edi, dword ptr [esi + 0x20]"),
    ("test", "edi, edi"),
    ("je", "0x6f3b1bd4"),
    ("inc", "dword ptr [edi + 4]"),
    ("mov", "ecx, dword ptr [esi + 0x14]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3b1be4"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f3b1be4"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "ecx, edi"),
    ("mov", "dword ptr [esi + 0x14], edi"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3b1bf5"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd4]"),
    ("push", "2"),
    ("mov", "ecx, dword ptr [esi + 0x20]"),
    ("call", "0x6f3b23a0"),
    ("pop", "edi"),
    ("mov", "ecx, dword ptr [esi + 0x14]"),
    ("pop", "esi"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3b1c10"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd4]"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_pp_tab_E8 = [('0x6f3b1b5b', '0x6f30df40'), ('0x6f3b1b6a', '0x6f3b2760'), ('0x6f3b1b94', '0x6f39db20'), ('0x6f3b1bfa', '0x6f3b23a0')]
B_pp_tab_RETS = ['0x6f3b1c11']
B_pp_tab_E8C = ['0x6f35232e', '0x6f391eb5', '0x6f391ee5', '0x6f391f05', '0x6f391f35', '0x6f39f2ba', '0x6f3a4a30', '0x6f3a52a0', '0x6f3a5668', '0x6f3a5b00', '0x6f3b0605']
B_pp_tab_E9C = []
ins = walk_range(0x6f3b1b10, 0x6f3b1c14)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_pp_tab, "S2 预处理主 3b1b10（e0192 子 tab setter） 0x6f3b1b10 own-body extent [0x6f3b1b10,0x6f3b1c14) 0x104/99 条 SEQ 全元组对拍" + seq_diff(got, B_pp_tab))
ok(seg_sha(ins) == "5740730cfc756489c03f73790197b7c60286f0a6945c9a23a5410575934f60d1", "S2 预处理主 3b1b10（e0192 子 tab setter） 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_pp_tab_RETS, "S2 预处理主 3b1b10（e0192 子 tab setter） ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_pp_tab_E8, "S2 预处理主 3b1b10（e0192 子 tab setter） E8 census 恒等（4 站）")
ok(rdva(0x6f3b1b10 + 0x104, 0) == bytes([]), "S2 预处理主 3b1b10（e0192 子 tab setter） 尾垫 0cc")
ok([hex(s) for s in e8_census(0x6f3b1b10)] == B_pp_tab_E8C, "S2 预处理主 3b1b10（e0192 子 tab setter） 进入通道 E8 census 恒等（11 直调）")
ok([hex(s) for s in e9_census(0x6f3b1b10)] == B_pp_tab_E9C, "S2 预处理主 3b1b10（e0192 子 tab setter） 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(e8_census(0x6f3b1b10) == [0x6f35232e, 0x6f391eb5, 0x6f391ee5, 0x6f391f05, 0x6f391f35, 0x6f39f2ba, 0x6f3a4a30, 0x6f3a52a0, 0x6f3a5668, 0x6f3a5b00, 0x6f3b0605], "S2 预处理主 3b1b10（e0192 子 tab setter） join：机读 11 caller＝尾跳体站＋ESC 族站×3＋e0192 表臂站四 {0x6f3a4a30/0x6f3a52a0/0x6f3a5668/0x6f3a5b00}（e0192 join 复钉）")

# --- 预处理 thunk 3b1620 0x6f3b1620 ---
B_pp_thunk = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "ecx, dword ptr [ecx + 0x18]"),
    ("pop", "ebp"),
    ("jmp", "0x6f3b1ea0"),
]
B_pp_thunk_E8 = []
B_pp_thunk_RETS = []
B_pp_thunk_E8C = ['0x6f35233e']
B_pp_thunk_E9C = []
ins = walk_range(0x6f3b1620, 0x6f3b162c)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_pp_thunk, "S2 预处理 thunk 3b1620 0x6f3b1620 own-body extent [0x6f3b1620,0x6f3b162c) 0xC/5 条 SEQ 全元组对拍" + seq_diff(got, B_pp_thunk))
ok(seg_sha(ins) == "d3907e5348a809fd79e8c5f82316717323b87fd513aca37f2d8dfc098401aee0", "S2 预处理 thunk 3b1620 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_pp_thunk_RETS, "S2 预处理 thunk 3b1620 ret 站表恒等（0 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_pp_thunk_E8, "S2 预处理 thunk 3b1620 E8 census 恒等（0 站）")
ok(rdva(0x6f3b1620 + 0xc, 4) == bytes([0xCC]) * 4, "S2 预处理 thunk 3b1620 尾垫 4cc")
ok([hex(s) for s in e8_census(0x6f3b1620)] == B_pp_thunk_E8C, "S2 预处理 thunk 3b1620 进入通道 E8 census 恒等（1 直调）")
ok([hex(s) for s in e9_census(0x6f3b1620)] == B_pp_thunk_E9C, "S2 预处理 thunk 3b1620 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(e8_census(0x6f3b1620) == [0x6f35233e], "S2 预处理 thunk 3b1620 join：唯一直调站 0x6f35233e∈键分发主臂（e0335 预处理对）")
ok([t for s, t in got9] == [0x6f3b1ea0], "S2 预处理 thunk 3b1620 join：机读形＝E9 转发 thunk→0x6f3b1ea0（E9 恰 1 站·0x6f3b1ea0 的 E9 进入恰本站）")
ok(e9_census(0x6f3b1ea0) == [got9[0][0]], "S2 预处理 thunk 3b1620 join：靶体 E9 进入恰本站")

# --- 预处理状态 setter 3b1ea0（e0167 join） 0x6f3b1ea0 ---
B_pp_state = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x404"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("mov", "eax, dword ptr [esi + 0x168]"),
    ("mov", "dword ptr [esi + 0x174], 0"),
    ("cmp", "eax, edi"),
    ("je", "0x6f3b214c"),
    ("test", "eax, eax"),
    ("jne", "0x6f3b1f08"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "eax, dword ptr [eax + 0x18]"),
    ("call", "eax"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("fstp", "dword ptr [esi + 0x184]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "eax, dword ptr [eax + 0x1c]"),
    ("call", "eax"),
    ("fstp", "dword ptr [esi + 0x188]"),
    ("mov", "ecx, dword ptr [esi + 0x18c]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd0]"),
    ("mov", "ecx, dword ptr [esi + 0x1c4]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd0]"),
    ("mov", "ecx, dword ptr [esi + 0x1ec]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd0]"),
    ("mov", "ecx, dword ptr [esi + 0x200]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd0]"),
    ("mov", "ecx, dword ptr [esi + 0x214]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd0]"),
    ("cmp", "edi, 7"),
    ("ja", "0x6f3b2146"),
    ("jmp", "dword ptr [edi*4 + 0x6f3b2160]"),
    ("movss", "xmm0, dword ptr [esi + 0x184]"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bd960"),
    ("movss", "xmm0, dword ptr [esi + 0x188]"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bd7c0"),
    ("jmp", "0x6f3b2146"),
    ("movss", "xmm0, dword ptr [esi + 0x1e4]"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bd960"),
    ("movss", "xmm0, dword ptr [esi + 0x1e8]"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bd7c0"),
    ("lea", "edx, [ebp - 0x404]"),
    ("mov", "ecx, 0x6f990674"),
    ("push", "0x400"),
    ("cmp", "edi, 2"),
    ("je", "0x6f3b1ff9"),
    ("mov", "ecx, 0x6f990688"),
    ("call", "0x6f090b00"),
    ("mov", "ecx, dword ptr [esi + 0x1d4]"),
    ("lea", "eax, [ebp - 0x404]"),
    ("push", "eax"),
    ("call", "0x6f0b2470"),
    ("mov", "ecx, eax"),
    ("call", "0x6f0aa130"),
    ("mov", "ecx, dword ptr [esi + 0x1c4]"),
    ("jmp", "0x6f3b213e"),
    ("movss", "xmm0, dword ptr [esi + 0x1bc]"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bd960"),
    ("movss", "xmm0, dword ptr [esi + 0x1c0]"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bd7c0"),
    ("mov", "ecx, dword ptr [esi + 0x18c]"),
    ("jmp", "0x6f3b213e"),
    ("movss", "xmm0, dword ptr [esi + 0x1f8]"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bd960"),
    ("movss", "xmm0, dword ptr [esi + 0x1fc]"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bd7c0"),
    ("mov", "ecx, dword ptr [esi + 0x1ec]"),
    ("jmp", "0x6f3b213e"),
    ("movss", "xmm0, dword ptr [esi + 0x204]"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bd960"),
    ("movss", "xmm0, dword ptr [esi + 0x208]"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bd7c0"),
    ("mov", "ecx, dword ptr [esi + 0x200]"),
    ("jmp", "0x6f3b213e"),
    ("movss", "xmm0, dword ptr [esi + 0x218]"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bd960"),
    ("movss", "xmm0, dword ptr [esi + 0x21c]"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [esi + 0x17c]"),
    ("add", "ecx, 0xb4"),
    ("movss", "dword ptr [esp], xmm0"),
    ("call", "0x6f0bd7c0"),
    ("mov", "ecx, dword ptr [esi + 0x214]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xd4]"),
    ("mov", "dword ptr [esi + 0x168], edi"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("pop", "edi"),
    ("xor", "ecx, ebp"),
    ("pop", "esi"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
B_pp_state_E8 = [('0x6f3b1f78', '0x6f0bd960'), ('0x6f3b1f97', '0x6f0bd7c0'), ('0x6f3b1fbb', '0x6f0bd960'), ('0x6f3b1fda', '0x6f0bd7c0'), ('0x6f3b1ff9', '0x6f090b00'), ('0x6f3b200b', '0x6f0b2470'), ('0x6f3b2012', '0x6f0aa130'), ('0x6f3b203c', '0x6f0bd960'), ('0x6f3b205b', '0x6f0bd7c0'), ('0x6f3b2085', '0x6f0bd960'), ('0x6f3b20a4', '0x6f0bd7c0'), ('0x6f3b20ce', '0x6f0bd960'), ('0x6f3b20ed', '0x6f0bd7c0'), ('0x6f3b2114', '0x6f0bd960'), ('0x6f3b2133', '0x6f0bd7c0'), ('0x6f3b2153', '0x6f771125')]
B_pp_state_RETS = ['0x6f3b215b']
B_pp_state_E8C = ['0x6f380219', '0x6f391ebf', '0x6f391eef', '0x6f391f0f', '0x6f39f37a', '0x6f39f388', '0x6f39f4ec', '0x6f39f95c', '0x6f3a0c25', '0x6f3a0c33', '0x6f3a1a0c', '0x6f3a1a51', '0x6f3a5621', '0x6f3a726c', '0x6f3a72ec', '0x6f3b060f']
B_pp_state_E9C = ['0x6f3b1627']
ins = walk_range(0x6f3b1ea0, 0x6f3b215e)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_pp_state, "S2 预处理状态 setter 3b1ea0（e0167 join） 0x6f3b1ea0 own-body extent [0x6f3b1ea0,0x6f3b215e) 0x2BE/152 条 SEQ 全元组对拍" + seq_diff(got, B_pp_state))
ok(seg_sha(ins) == "cf60933b54eb5f84e3794e5f82d4a5c0c402e5fb4ca560bc850a6b34ab955218", "S2 预处理状态 setter 3b1ea0（e0167 join） 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_pp_state_RETS, "S2 预处理状态 setter 3b1ea0（e0167 join） ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_pp_state_E8, "S2 预处理状态 setter 3b1ea0（e0167 join） E8 census 恒等（16 站）")
ok(rdva(0x6f3b1ea0 + 0x2be, 0) == bytes([]), "S2 预处理状态 setter 3b1ea0（e0167 join） 尾垫 0cc")
ok([hex(s) for s in e8_census(0x6f3b1ea0)] == B_pp_state_E8C, "S2 预处理状态 setter 3b1ea0（e0167 join） 进入通道 E8 census 恒等（16 直调）")
ok([hex(s) for s in e9_census(0x6f3b1ea0)] == B_pp_state_E9C, "S2 预处理状态 setter 3b1ea0（e0167 join） 进入通道 E9 census 恒等（1 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(e8_census(0x6f3b1ea0) == [0x6f380219, 0x6f391ebf, 0x6f391eef, 0x6f391f0f, 0x6f39f37a, 0x6f39f388, 0x6f39f4ec, 0x6f39f95c, 0x6f3a0c25, 0x6f3a0c33, 0x6f3a1a0c, 0x6f3a1a51, 0x6f3a5621, 0x6f3a726c, 0x6f3a72ec, 0x6f3b060f], "S2 预处理状态 setter 3b1ea0（e0167 join） join：机读 16 E8 caller（e0192 表臂站 {0x6f3a1a0c/0x6f3a1a51/0x6f3a5621/0x6f3a726c/0x6f3a72ec}∈集合 join 复钉）＋E9 恰 1＝thunk 0x6f3b1627")

# --- id10 直调方 500070 0x6f350070 ---
B_id10_caller = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8da0f8"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 0x18"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "dword ptr [ebp - 0x20], 0"),
    ("mov", "dword ptr [ebp - 0x1c], 0xa0084"),
    ("mov", "dword ptr [ebp - 0x18], 0"),
    ("mov", "dword ptr [ebp - 0x14], 2"),
    ("mov", "word ptr [ebp - 0x10], 0x84"),
    ("mov", "dword ptr [ebp - 0x24], 0x6f986f80"),
    ("lea", "eax, [ebp - 0x24]"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("push", "eax"),
    ("call", "0x6f3535c0"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]
B_id10_caller_E8 = [('0x6f3500c9', '0x6f3535c0')]
B_id10_caller_RETS = ['0x6f3500dc']
B_id10_caller_E8C = ['0x6f3a06ce']
B_id10_caller_E9C = []
ins = walk_range(0x6f350070, 0x6f3500dd)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_id10_caller, "S2 id10 直调方 500070 0x6f350070 own-body extent [0x6f350070,0x6f3500dd) 0x6D/28 条 SEQ 全元组对拍" + seq_diff(got, B_id10_caller))
ok(seg_sha(ins) == "e1634951032eb386cc42dedd925080400e53753277d6e349f43e6841baaf655b", "S2 id10 直调方 500070 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_id10_caller_RETS, "S2 id10 直调方 500070 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_id10_caller_E8, "S2 id10 直调方 500070 E8 census 恒等（1 站）")
ok(rdva(0x6f350070 + 0x6d, 3) == bytes([0xCC]) * 3, "S2 id10 直调方 500070 尾垫 3cc")
ok([hex(s) for s in e8_census(0x6f350070)] == B_id10_caller_E8C, "S2 id10 直调方 500070 进入通道 E8 census 恒等（1 直调）")
ok([hex(s) for s in e9_census(0x6f350070)] == B_id10_caller_E9C, "S2 id10 直调方 500070 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(got8 == [(0x6f3500c9, 0x6f3535c0)], "S2 id10 直调方 500070 join：R487 join：唯一 call＝0x6f3500c9→0x6f3535c0（加速支直调包装）")

# --- id11 直调方 34e550 0x6f34e550 ---
B_id11_caller = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8d9f88"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 0x18"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "dword ptr [ebp - 0x20], 0"),
    ("mov", "dword ptr [ebp - 0x1c], 0xa0085"),
    ("mov", "dword ptr [ebp - 0x18], 0"),
    ("mov", "dword ptr [ebp - 0x14], 2"),
    ("mov", "word ptr [ebp - 0x10], 0x85"),
    ("mov", "dword ptr [ebp - 0x24], 0x6f986f8c"),
    ("lea", "eax, [ebp - 0x24]"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("push", "eax"),
    ("call", "0x6f353560"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]
B_id11_caller_E8 = [('0x6f34e5a9', '0x6f353560')]
B_id11_caller_RETS = ['0x6f34e5bc']
B_id11_caller_E8C = ['0x6f3a06dd']
B_id11_caller_E9C = []
ins = walk_range(0x6f34e550, 0x6f34e5bd)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == B_id11_caller, "S2 id11 直调方 34e550 0x6f34e550 own-body extent [0x6f34e550,0x6f34e5bd) 0x6D/28 条 SEQ 全元组对拍" + seq_diff(got, B_id11_caller))
ok(seg_sha(ins) == "138e046278cf1886cd23d874ad7d15166411cb52f9cf7695e364d08b82d7c9d3", "S2 id11 直调方 34e550 体字节 sha256 整流锚恒等")
ok([hex(i.address) for i in ins if i.mnemonic == "ret"] == B_id11_caller_RETS, "S2 id11 直调方 34e550 ret 站表恒等（1 站）")
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == B_id11_caller_E8, "S2 id11 直调方 34e550 E8 census 恒等（1 站）")
ok(rdva(0x6f34e550 + 0x6d, 3) == bytes([0xCC]) * 3, "S2 id11 直调方 34e550 尾垫 3cc")
ok([hex(s) for s in e8_census(0x6f34e550)] == B_id11_caller_E8C, "S2 id11 直调方 34e550 进入通道 E8 census 恒等（1 直调）")
ok([hex(s) for s in e9_census(0x6f34e550)] == B_id11_caller_E9C, "S2 id11 直调方 34e550 进入通道 E9 census 恒等（0 尾跳）")
got9 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == 'jmp' and i.op_str.startswith('0x')]
ok(got8 == [(0x6f34e5a9, 0x6f353560)], "S2 id11 直调方 34e550 join：R487 join：唯一 call＝0x6f34e5a9→0x6f353560（减速支直调包装）")

# twin assertions (probe-side) — norm-masked structural equality (R546 C8/C9/C10 归一化形)
def relnorm(got, start):
    o2 = []
    for (m, op) in got:
        if op.startswith("0x") and (m == "call" or m.startswith("j")):
            op = "ABS"
        elif m == "mov" and op.startswith("ecx, 0x6f98"):
            op = "mov ecx, VTIMM"
        else:
            op = op.replace("+ 0x62c]", "+ SLOT]").replace("+ 0x630]", "+ SLOT]")
            op = op.replace("+ 0x40c]", "+ MODE]").replace("+ 0x414]", "+ MODE]")
            if m == "push" and op.startswith("0x6f8d"): op = "COOKIE"
            if m == "push" and op in ("0x3a", "0x39"): op = "ARG"
            if m == "mov" and op.endswith("0xa0084"): op = "EVTIMM"
            if m == "mov" and op.endswith("0xa0085"): op = "EVTIMM"
            if m == "mov" and op.endswith(", 0x84"): op = "WORDIMM"
            if m == "mov" and op.endswith(", 0x85"): op = "WORDIMM"
            if m == "mov" and op.endswith("0x6f986f80"): op = "DESCPTR"
            if m == "mov" and op.endswith("0x6f986f8c"): op = "DESCPTR"
        o2.append((m, op))
    return o2
ga = [(i.mnemonic, i.op_str) for i in walk_range(0x6f3573b0, 0x6f35744a)]
gb = [(i.mnemonic, i.op_str) for i in walk_range(0x6f356270, 0x6f35630a)]
ra = relnorm(ga, 0x6f3573b0)
rb = relnorm(gb, 0x6f356270)
raw = [(x, y) for x, y in zip(ga, gb) if x != y]
ok(ra == rb and len(ga) == 43 and len(raw) == 14,
   "S2 孪生对 0x6f3573b0/0x6f356270＝43 条归一化恒等（掩码 {状态槽 0x62c/0x630＋模式槽 0x40c/0x414＋vt imm＋同构 call abs}）·rawdiff 恰 14（0x444/0x44c 臂主体参数化对）")
ga = [(i.mnemonic, i.op_str) for i in walk_range(0x6f3b4fe0, 0x6f3b500b)]
gb = [(i.mnemonic, i.op_str) for i in walk_range(0x6f3b4b70, 0x6f3b4b9b)]
ra = relnorm(ga, 0x6f3b4fe0)
rb = relnorm(gb, 0x6f3b4b70)
raw = [(x, y) for x, y in zip(ga, gb) if x != y]
ok(ra == rb and len(ga) == 14 and len(raw) == 2 and "+ 0x62c]" in raw[0][0][1] and "+ 0x630]" in raw[0][1][1] and raw[1][0][1] == "0x3a" and raw[1][1][1] == "0x39",
   "S2 孪生对 0x6f3b4fe0/0x6f3b4b70＝14 条归一化恒等·rawdiff 恰 2＝{状态槽写 0x62c/0x630＋arg imm 0x3a/0x39}（两状态位 setter 对）")
ga = [(i.mnemonic, i.op_str) for i in walk_range(0x6f350070, 0x6f3500dd)]
gb = [(i.mnemonic, i.op_str) for i in walk_range(0x6f34e550, 0x6f34e5bd)]
ra = relnorm(ga, 0x6f350070)
rb = relnorm(gb, 0x6f34e550)
raw = [(x, y) for x, y in zip(ga, gb) if x != y]
ok(ra == rb and len(ga) == 28 and len(raw) == 5 and "0xa0084" in raw[1][0][1] and "0xa0085" in raw[1][1][1] and raw[4][0][1] == "0x6f3535c0" and raw[4][1][1] == "0x6f353560",
   "S3 孪生对 0x6f350070/0x6f34e550＝28 条归一化恒等·rawdiff 恰 5＝{SEH cookie 0x6f8da0f8/0x6f8d9f88＋事件码 imm 0xa0084/0xa0085＋word imm 0x84/0x85＋desc ptr 0x6f986f80/0x6f986f8c＋直调 0x6f3535c0/0x6f353560}（速度事件构造＋直调包装对·0xa0084/0xa0085＝加速/减速触发码）")

# ============ S4 面④＝id30 桩域机语义＝0x6f355ef0 复钉＋值域全谱 ============
out("")
out("== S4 面④＝0x6f355ef0 [esi+0x180]∈{1,3} 门复钉（e0333e 61 条既档 join）＋id30 桩写域 {3,4}（R487 join）＝[CGameUI+0x180] 值域全谱 {1,2,3,4} ==")
F55EF0_SEQ = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("mov", "eax, dword ptr [esi + 0x180]"),
    ("cmp", "eax, 1"),
    ("je", "0x6f355f7e"),
    ("cmp", "eax, 3"),
    ("je", "0x6f355f7e"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("test", "eax, eax"),
    ("je", "0x6f355f34"),
    ("movss", "xmm0, dword ptr [ebp + 0x1c]"),
    ("sub", "esp, 8"),
    ("mov", "ecx, dword ptr [esi + 0x3f4]"),
    ("movss", "dword ptr [esp + 4], xmm0"),
    ("movss", "xmm0, dword ptr [ebp + 0x18]"),
    ("movss", "dword ptr [esp], xmm0"),
    ("push", "dword ptr [ebp + 0xc]"),
    ("push", "eax"),
    ("call", "0x6f3afd10"),
    ("mov", "eax, dword ptr [esi + 0x28c]"),
    ("mov", "dword ptr [ebp + 0x1c], eax"),
    ("test", "eax, eax"),
    ("jne", "0x6f355f53"),
    ("call", "0x6f023e00"),
    ("lea", "ecx, [ebp + 0x1c]"),
    ("push", "ecx"),
    ("push", "0x21"),
    ("mov", "ecx, eax"),
    ("call", "0x6f023ed0"),
    ("movss", "xmm0, dword ptr [ebp + 0x18]"),
    ("push", "ecx"),
    ("mov", "eax, esp"),
    ("mov", "dword ptr [eax], 0xffffffff"),
    ("push", "dword ptr [ebp + 0x1c]"),
    ("push", "1"),
    ("push", "ecx"),
    ("movss", "dword ptr [esp], xmm0"),
    ("mov", "ecx, esi"),
    ("push", "dword ptr [ebp + 0x14]"),
    ("push", "dword ptr [ebp + 0x10]"),
    ("call", "0x6f357690"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "0x18"),
    ("movss", "xmm0, dword ptr [ebp + 0x1c]"),
    ("sub", "esp, 0xc"),
    ("mov", "ecx, dword ptr [esi + 0x400]"),
    ("mov", "dword ptr [esp + 8], 0"),
    ("movss", "dword ptr [esp + 4], xmm0"),
    ("movss", "xmm0, dword ptr [ebp + 0x18]"),
    ("movss", "dword ptr [esp], xmm0"),
    ("push", "dword ptr [ebp + 0x14]"),
    ("push", "dword ptr [ebp + 0x10]"),
    ("push", "dword ptr [ebp + 0xc]"),
    ("push", "dword ptr [ebp + 8]"),
    ("call", "0x6f3b3370"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "0x18"),
]
F55EF0_E8 = [('0x6f355f2f', '0x6f3afd10'), ('0x6f355f41', '0x6f023e00'), ('0x6f355f4e', '0x6f023ed0'), ('0x6f355f74', '0x6f357690'), ('0x6f355fb0', '0x6f3b3370')]
ins = walk_range(0x6f355ef0, 0x6f355fba)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(len(got) == 61 and sum(i.size for i in ins) == 0xCA, "S4 0x6f355ef0 extent [0x6f355ef0,0x6f355fba) 0xCA/61 条（e0333e『整函数钉 61 条』既档 join 复钉·sha 口径异不采·条数/extent 恒等）")
ok(got == F55EF0_SEQ, "S4 0x6f355ef0 SEQ 61 条全元组对拍" + seq_diff(got, F55EF0_SEQ))
got8 = [(i.address, int(i.op_str, 16)) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")]
ok([(hex(s), hex(t)) for s, t in got8] == F55EF0_E8, "S4 0x6f355ef0 E8 census 恒等（5 站）")
ok(any(s == 0x6f355f2f and t == 0x6f3afd10 for s, t in got8), "S4 e0333 join：站 0x6f355f2f→FUN_6f3afd10（肖像域触发壳）")
ok(rdva(0x6f355ef6, 6) == bytes.fromhex("8b8680010000") and rdva(0x6f355efc, 3) == bytes.fromhex("83f801") and rdva(0x6f355f01, 3) == bytes.fromhex("83f803"), "S4 [esi+0x180] 读站 0x6f355ef6＋cmp 1@0x6f355efc＋cmp 3@0x6f355f01＝模式门值域 {1,3} 机读复钉（e0340③乙 join）")
stub = walk_range(0x6f351980, 0x6f3519ba)
ok(rdva(0x6f351982, 7) == bytes.fromhex("83b98001000002") and any(i.mnemonic == "add" and i.op_str == "eax, 3" for i in stub), "S4 id30 桩 [ecx+0x180]==2 门＋写域 {3,4}（R487 S1b join 复钉）＝[CGameUI+0x180] 值域全谱 {1,2,3,4} 状态机 join（业务语义名＝电影场景模式域机·tr-glue 可写刀消费面）")

# ============ S5 汇总 ============
out("")
out("== S5 批 x 汇总＝定谳与沿留 ==")
out("定谳＝②热键字符→触发码换算体链全链闭合：绑定梯 10 槽 {0x42c..0x450} cmp 站机读图＋模式槽 5 读 {0x408..0x418}＋写站三通道恰 0（direct/c7/SIB/lea disp32·全 .text 负断言带窗＝槽填充走块拷/初始化域）＋0x1a00xx push 立即数站普查＝触发码常量域无算术换算体；换算链结构＝键值 [ebx+0x10] 逐槽比对→位置映射（模式槽+0x138 门+面板槽）→臂体（own-body 22 体全转录闭合·含 0x6f34f280 命中步→尾跳 0x6f391f00→预处理族 {0x6f3b0600/0x6f3b1b10/0x6f3b1620/0x6f3b1ea0}→e0167 MainPanel 状态 setter/e0192 子 tab setter join）＝『热键字符→触发码换算』定谳＝绑定槽值→梯位映射→面板/状态触发（无独立字符算术换算体·e0335 沿留面就此闭合）；③id10/11 直调方宿主对 own-body＋SEH cookie 孪生断言；④0x6f355ef0 61 条既档 join 复钉＋[0x180] 值域 {1,3}＋桩写域 {3,4}＝值域全谱 {1,2,3,4} 状态机。")
out("沿留移交（R489 起·按需域窗）＝①22 体 census 新见 callee own-body 族（0x6f3b2760/0x6f39db20/0x6f3b23a0/0x6f30df40/0x6f3b2180 等·查库后按需·只在被消费时再取证）②绑定槽填充体（块拷/初始化域·设置载入链·归偏好/设置域窗）③聊天互斥门写方（e0335 沿留维持件·归聊天域窗）④0x62c/0x630 两状态位业务语义名（worldframe 域窗·[0x3c0]+0x62c/0x630）⑤R480①②/R477①②/R478①③④⑦/R485⑥⑦/R486⑤⑥⑦/R487①③④⑤ 承原样。")

digest = hashlib.sha256(("\n".join(lines)).encode("utf-8")).hexdigest()
out("")
out("summary sha256: %s" % digest)
summary = ("\n".join(lines)) + "\n"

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
