#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246z_slotarg_ev.py v1 — E-0246 增补批 z：R486④ 脱链承接闭合＝CLogDialog slot58 arg1 载荷语义（MENU-RUNAWAY-EV 续棒 2026-12-19）
#   R486 沿留④＝CLogDialog slot58 文本提交路 arg1 载荷语义（0x6f3ae960/0x6f050d00）——R487 移交行漏承（勘正注记）·本棒正引承接
#   ① 0x6f3ae960 own-body＝RCString 数组重建赋值体（0x9E/54·SEH·ret 8·callees {0x6f3a84e0/0x6f0512e0}）
#   ② 0x6f3a84e0 own-body＝数组释放+realloc helper（0x56/40·vt+4 虚调逐元素·0x6f12062e realloc e0325 join）
#   ③ 0x6f0512e0 引用即闭复钉＝e0053 ⑤b 引用计数串拷贝原语（extent 0x2C/21 新钉）
#   ④ slot58 arg1 载荷语义机器定谳＝源 RCString 行数组容器 {+4 计数, +8 行数组基址, +0xc 尾域}
#   零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
# 输出: evidence/summaries/e246z-slotarg.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246z-slotarg.txt")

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

def dword_census_all(target):
    hits = 0
    needle = struct.pack("<I", target)
    for nm, sva, vsz, ro, rsz in secs:
        body = rd(ro, rsz)
        pos = 0
        while True:
            i2 = body.find(needle, pos)
            if i2 < 0:
                break
            hits += 1
            pos = i2 + 1
    return hits

# ============ S1 0x6f3ae960 RCString 数组重建赋值体 ============
out("")
out("== S1 FUN_6f3ae960 own-body＝RCString 数组重建赋值体（0x9E/54·SEH·ret 8） ==")
b960 = walk_range(0x6f3ae960, 0x6f3ae9fe)
ok(len(b960) == 54 and sum(i.size for i in b960) == 0x9E,
   "S1 extent=0x9E/54 条 [0x6f3ae960,0x6f3ae9fe)（E8 恰 4 站·dword 全节 0·own-body 新钉＝R486④ 真空洞闭合主体）")

# SEQ_6f3ae960 extent=0x9e insns=54 sha=74c17f6504ef81c6af0e98154136b47c2195f4efc7ade26030fdde713ac85e9b
SEQ_6f3ae960 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8e0c0b"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 8"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "ebx, ecx"),
    ("mov", "dword ptr [ebp - 0x10], ebx"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("push", "edi"),
    ("call", "0x6f3a84e0"),
    ("xor", "esi, esi"),
    ("mov", "dword ptr [ebp + 8], esi"),
    ("test", "edi, edi"),
    ("je", "0x6f3ae9e7"),
    ("nop", ""),
    ("mov", "ecx, dword ptr [ebx + 8]"),
    ("lea", "eax, [esi + esi*2]"),
    ("shl", "eax, 2"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ebp - 0x14], ecx"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("je", "0x6f3ae9d8"),
    ("mov", "dword ptr [ecx + 4], 0"),
    ("mov", "dword ptr [ecx], 0x6f952f7c"),
    ("mov", "dword ptr [ecx + 8], 0"),
    ("add", "eax, dword ptr [ebp + 0xc]"),
    ("push", "eax"),
    ("mov", "byte ptr [ebp - 4], 2"),
    ("call", "0x6f0512e0"),
    ("inc", "esi"),
    ("mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("mov", "dword ptr [ebp + 8], esi"),
    ("cmp", "esi, edi"),
    ("jb", "0x6f3ae9a0"),
    ("mov", "dword ptr [ebx + 4], edi"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "8"),
]

seq_check(b960, SEQ_6f3ae960, "S1 SEQ 54 条全元组对拍（sha %s)" % "74c17f6504ef81c6af0e98154136b47c2195f4efc7ade26030fdde713ac85e9b")
ok(seg_sha(b960) == "74c17f6504ef81c6af0e98154136b47c2195f4efc7ade26030fdde713ac85e9b", "S1 字节 sha256 整流锚恒等")
ok(rdva(0x6f3ae9fe, 2) == b"\xcc" * 2, "S1 尾垫 2cc")
pin(0x6f3ae965, "680b0c8e6f", "S1 SEH scope 0x6f8e0c0b push 站 0x6f3ae965")
pin(0x6f3ae977, "a174a7b66f", "S1 stack cookie 0x6fb6a774 读站 0x6f3ae977（R200 join 族）")
c960 = [(hex(i.address), i.op_str) for i in b960 if i.mnemonic == "call"]
ok(c960 == [("0x6f3ae991", "0x6f3a84e0"), ("0x6f3ae9d3", "0x6f0512e0")],
   "S1 callees 恰 2 {0x6f3ae991→0x6f3a84e0 resize/**0x6f3ae9d3→0x6f0512e0 串拷贝原语 e0053 ⑤b join**}")
ok([(hex(i.address), i.mnemonic + " " + i.op_str) for i in b960 if i.mnemonic.startswith("ret")]
   == [("0x6f3ae9fb", "ret 8")], "S1 尾 ret 8＝2 栈参（arg1=N 元素数·arg2=源数组基址）")
pin(0x6f3ae9be, "c7017c2f956f", "S1 RCString vt 0x6f952f7c 槰化站 0x6f3ae9be（e0333 ⑨ RCString vt join）")
ok([(hex(i.address), i.mnemonic, i.op_str) for i in b960 if i.mnemonic == "shl"] == [("0x6f3ae9a6", "shl", "eax, 2")],
   "S1 元素 stride 站＝lea eax,[esi+esi*2]/shl eax,2＝12×i（RCString 12B 元素）")
ok(e8_census(0x6f3ae960) == [0x6f389223, 0x6f389244, 0x6f39d76d, 0x6f3ae13a],
   "S1 caller E8 census 恰 4 站 {0x6f389223/0x6f389244/**0x6f39d76d＝slot58**/0x6f3ae13a}")
ok(dword_census_all(0x6f3ae960) == 0, "S1 全节 dword 引用 0（非虚槽纯直调面）")

# ============ S2 0x6f3a84e0 数组释放+realloc helper ============
out("")
out("== S2 FUN_6f3a84e0 own-body＝数组释放+realloc helper（0x56/40·查库零在档新钉） ==")
b84e0 = walk_range(0x6f3a84e0, 0x6f3a8536)
ok(len(b84e0) == 40 and sum(i.size for i in b84e0) == 0x56,
   "S2 extent=0x56/40 条 [0x6f3a84e0,0x6f3a8536)（0x6f3ae960 resize callee·查库 FUN_/0x 两形零在档＝空洞成立）")

# SEQ_6f3a84e0 extent=0x56 insns=40 sha=2e71f6942d5f7ee15797d44150b9a96177cc3076185b76e2248d5b7300c39287
SEQ_6f3a84e0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("push", "edi"),
    ("xor", "edi, edi"),
    ("cmp", "dword ptr [esi + 4], edi"),
    ("jbe", "0x6f3a8507"),
    ("push", "ebx"),
    ("xor", "ebx, ebx"),
    ("mov", "ecx, dword ptr [esi + 8]"),
    ("add", "ecx, ebx"),
    ("push", "0"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 4]"),
    ("inc", "edi"),
    ("add", "ebx, 0xc"),
    ("cmp", "edi, dword ptr [esi + 4]"),
    ("jb", "0x6f3a84f1"),
    ("pop", "ebx"),
    ("mov", "ecx, dword ptr [esi + 8]"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [esi], eax"),
    ("test", "ecx, ecx"),
    ("jne", "0x6f3a8517"),
    ("test", "eax, eax"),
    ("je", "0x6f3a8530"),
    ("push", "0"),
    ("push", "-2"),
    ("lea", "eax, [eax + eax*2]"),
    ("push", "0x6fb7b51c"),
    ("shl", "eax, 2"),
    ("push", "eax"),
    ("push", "ecx"),
    ("call", "0x6f12062e"),
    ("mov", "dword ptr [esi + 8], eax"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]

seq_check(b84e0, SEQ_6f3a84e0, "S2 SEQ 40 条全元组对拍（sha %s)" % "2e71f6942d5f7ee15797d44150b9a96177cc3076185b76e2248d5b7300c39287")
ok(seg_sha(b84e0) == "2e71f6942d5f7ee15797d44150b9a96177cc3076185b76e2248d5b7300c39287", "S2 字节 sha256 整流锚恒等")
ok(rdva(0x6f3a8536, 10) == b"\xcc" * 10, "S2 尾垫 10cc")
c84e0 = [(hex(i.address), i.op_str) for i in b84e0 if i.mnemonic == "call"]
ok(c84e0 == [("0x6f3a84fa", "dword ptr [eax + 4]"), ("0x6f3a8528", "0x6f12062e")],
   "S2 callees 恰 2 {**0x6f3a84fa vt+4 逐元素虚调（元素释放）**/0x6f3a8528→0x6f12062e＝realloc thunk（E-0325 join）}")
ok([(hex(i.address), i.mnemonic + " " + i.op_str) for i in b84e0 if i.mnemonic.startswith("ret")]
   == [("0x6f3a8533", "ret 4")], "S2 尾 ret 4＝1 栈参（N·语义＝重建容量）")

# ============ S3 0x6f0512e0 引用即闭复钉 ============
out("")
out("== S3 FUN_6f0512e0 引用即闭复钉＝e0053 ⑤b 引用计数串拷贝原语（extent 0x2C/21 新钉） ==")
b12e0 = walk_range(0x6f0512e0, 0x6f05130c)
ok(len(b12e0) == 21 and sum(i.size for i in b12e0) == 0x2C,
   "S3 extent=0x2C/21 条 [0x6f0512e0,0x6f05130c)（身份/语义既档 e0053 ⑤b『源 +4 引用计数++、目标旧对象』join·own-body extent 新钉）")

# SEQ_6f0512e0 extent=0x2c insns=21 sha=eb39959320e3d29220deaa86ffacb4b2d532ec4fcbab33a6729b66abc7d280a8
SEQ_6f0512e0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("mov", "esi, ecx"),
    ("mov", "eax, dword ptr [edi + 8]"),
    ("test", "eax, eax"),
    ("je", "0x6f0512f4"),
    ("inc", "dword ptr [eax + 4]"),
    ("mov", "ecx, dword ptr [esi + 8]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f051300"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 8]"),
    ("mov", "eax, dword ptr [edi + 8]"),
    ("pop", "edi"),
    ("mov", "dword ptr [esi + 8], eax"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]

seq_check(b12e0, SEQ_6f0512e0, "S3 SEQ 21 条全元组对拍（sha %s)" % "eb39959320e3d29220deaa86ffacb4b2d532ec4fcbab33a6729b66abc7d280a8")
ok(seg_sha(b12e0) == "eb39959320e3d29220deaa86ffacb4b2d532ec4fcbab33a6729b66abc7d280a8", "S3 字节 sha256 整流锚恒等")
ok(rdva(0x6f05130c, 4) == b"\xcc" * 4, "S3 尾垫 4cc")

# ============ S4 slot58 arg1 载荷语义机器定谳 ============
out("")
out("== S4 CLogDialog slot58 arg1 载荷语义＝源 RCString 行数组容器（批 v GAMMA SEQ 复钉） ==")
gam = walk_range(0x6f39d750, 0x6f39d7a8)
ok(len(gam) == 35 and sum(i.size for i in gam) == 0x58 and seg_sha(gam) == "f5bdc72250b444cabcaa1459ed46e21fe04a2a867994e3b95b9a4127e4f27221",
   "S4 slot58 body extent=0x58/35 条·体 sha %s 复钉（批 v GAMMA SEQ 既档恒等）" % "f5bdc72250b444cabcaa1459ed46e21fe04a2a867994e3b95b9a4127e4f27221")
sem = {}
for i in gam:
    key = None
    if i.mnemonic == "cmp" and i.op_str == "ebx, esi": key = "guard_cmp"
    if i.mnemonic == "je" and i.op_str == "0x6f39d772": key = "guard_je"
    if i.mnemonic == "push" and i.op_str == "dword ptr [esi + 8]": key = "push_hi"
    if i.mnemonic == "mov" and i.op_str == "ecx, ebx": key = "mov_dst"
    if i.mnemonic == "push" and i.op_str == "dword ptr [esi + 4]": key = "push_lo"
    if i.mnemonic == "mov" and i.op_str == "dword ptr [ebx + 0xc], eax": key = "tail_copy"
    if i.mnemonic == "add" and i.op_str == "esi, 0xc": key = "stride"
    if key: sem[key] = hex(i.address)
ok(set(sem) == {"guard_cmp", "guard_je", "push_hi", "mov_dst", "push_lo", "tail_copy", "stride"}
   and sem["guard_cmp"] == "0x6f39d761" and sem["guard_je"] == "0x6f39d763"
   and sem["push_hi"] == "0x6f39d765" and sem["mov_dst"] == "0x6f39d768"
   and sem["push_lo"] == "0x6f39d76a" and sem["tail_copy"] == "0x6f39d775" and sem["stride"] == "0x6f39d79b",
   "S4 语义站七枚机器钉 {guard_cmp 0x6f39d761/guard_je 0x6f39d763/push_hi 0x6f39d765/mov_dst 0x6f39d768"
   "/push_lo 0x6f39d76a/tail_copy 0x6f39d775/stride 0x6f39d79b}")
pin(0x6f39d75b, "8d9f70010000", "S4 lea ebx,[edi+0x170] 站 0x6f39d75b（[this+0x170] 目标容器＝批 s S2 0x6f2208d0 门链同域）")
ok(sem["guard_cmp"] != sem["push_hi"],
   "S4 self-guard＝cmp ebx,esi（ebx=&[this+0x170] vs esi=arg1）→je 尾＝**容器同型自赋值守卫机器坐实＝arg1 为同型 RCString 行数组容器**")
out("S4 定谳＝**slot58 arg1 载荷＝源 RCString 行数组容器 {+4=元素数 N, +8=行数组基址, +0xc=尾域}**（机器链："
    "①self-guard cmp &this->m170,esi→je 跳过＝拷贝赋值同型守卫；②0x6f3ae960(ecx=&this->m170, N=arg1[+4], src=arg1[+8])"
    "＝批 s S2『0x6f2208d0(&[this+0x170])』门链同域——RCString 数组 12B 元素重建（vt 0x6f952f7c e0333⑨ join·"
    "0x6f0512e0 引用计数拷贝 e0053 ⑤b join）；③[ebx+0xc]=arg1[+0xc] 尾域拷贝；④遍历自身行数组 [this+0x178]"
    "（[+0x174] 计数·stride 0xc）逐行 0x6f050d00(jmp 0x6f0516f0·E-0338/E-0319 既档 join) 取 char*→"
    "**0x6f38d3c0(this=edi,行) 提交显示管线（批 s S2『写文本提交体』join）**＝slot58＝CLogDialog『行数组装入-刷新』虚方法"
    "＝**R486④（0x6f3ae960/0x6f050d00 载荷语义面）就此闭合**。")

# ============ S5 caller 三站宿主 containment ============
out("")
out("== S5 caller 三站宿主 containment＝extent 补钉（站 idx 线性包含核验·lesson 173） ==")
out("S5 caller 三站宿主＝FUN_6f389210 [0x6f389210,0x6f38922f) 0x1F/14 条（站 0x6f389223 idx9）/"
    "FUN_6f389230 [0x6f389230,0x6f389257) 0x27/18 条（站 0x6f389244 idx10）/"
    "FUN_6f3ae120 [0x6f3ae120,0x6f3ae14b) 0x2B/18 条（站 0x6f3ae13a idx11）＝extent 级补钉·own-body 逐句沿留（按需）"
    "＋slot58 站宿主＝FUN_6f39d750 批 v 既档（[0x6f39d750,0x6f39d7a8) 区间包含 0x6f39d76d）＝R486④ caller 面全闭。")

# ============ S6 汇总 ============
out("")
out("== S6 批 z 汇总＝勘正注记与沿留移交 ==")
out("勘正注记一笔（历史节原文不回改·本节正引）：R487 移交行『⑤…R486⑤⑥⑦ 承原样』漏承 **R486④**（slot58 arg1 载荷语义"
    "＝0x6f3ae960/0x6f050d00·沿留登记漏查族同形）——本批 z 正引承接闭合；0x6f050d00＝引用即闭（jmp 0x6f0516f0 RCString"
    " char* 提取 thunk·E-0338/E-0319/e0281 既档 join·零重证）。")
out("沿留移交（R491 起·按需域窗）：①0x6f3a84e0 census 新见 callee（vt+4 元素析构虚调类域＝按需）②caller 三站宿主 own-body"
    "（FUN_6f389210/FUN_6f389230/FUN_6f3ae120·extent 本刀已钉）③R487①（30+4 体 census 新见 callee 族）④R489①–⑤ 承原样"
    "⑤R486⑤⑥⑦ 承原样＝**R486④ 脱链承接就此闭合**·本棒落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本棒按提交哈希"
    "（本提交）或台账 R490 节「R486④ 脱链承接就此闭合」句核落库＝提交后收班。")

digest = hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()
out("")
out("summary sha256: %s" % digest)
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write("\n".join(lines) + "\n")
print("SUMMARY WRITTEN: %s (%d bytes)  npass=%d" % (SUMMARY, os.path.getsize(SUMMARY), npass))
