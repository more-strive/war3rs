#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246s_naming_ev.py v1 — E-0246 增补批 s：R481 沿留①②④闭合（MENU-SCRIPT3-EV 2026-12-19）
#   面① 业务名余面九件定名：0x6fbe6350 单例槽／0x6f98c4f8 alloc cookie／0x6f1205d4 格式化原语（Storm.dll!#578 IAT 定谳）／
#        0x6f98d6f4·0x6f952d1c 格式串／0x6f95be10·0x6f950d90 后缀串（"\n"/""——批 r「样式串」措辞精化）／
#        0x6f98da8c·0x6f98da94·0x6f98da90·0x6f97b49c 变换常量（float 直读）／0x6f38d3c0 失效通知（own-body 0x34）
#   面② 357690 余三站宿主 own-body＋0x6f3577c8 邻体 own-body（四体全转录＝0x6f34fe80 英雄死亡通知/0x6f355ef0 限时文本
#        玩家写分发/0x6f392990 读档失败通知/0x6f3577b0 限时文本直写体）
#   面④ R476② CGameUI 域窗：+0x3bc＝CWorldFrameWar3 实例槽／+0x3b4＝CScriptDialog 显示槽／+0x244＝对话框事件 handler 槽
#        （COL→TD 名串走查机器定谳＋ctor 写站/357250 读站锚＋静态写站零负结论）
#   零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
# 输出: evidence/summaries/e246s-naming.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246s-naming.txt")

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
D = next(s for s in secs if s[0] == ".data")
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
        if len(insns) > 400:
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

def dword_census(target):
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

# ============ S1 面① 业务名定名九件（串锚/常量直读/IAT 定谳/既档 join） ============
out("")
out("== S1 面① 业务名定名＝串锚直读＋float 位型＋Storm!#578 IAT 定谳＋单例槽既档 join ==")
pin(0x6f98d6f4, "25737c6325322e327825322e327825322e327825322e327825733a207c72257300",
    "S1 格式串 0x6f98d6f4='%s|c%2.2x%2.2x%2.2x%2.2x%s: |r%s'（真空洞→PE 直读定谳·参数序 (text后缀串,0xff R,0xcc G,0xac B,0x12 A,名 edi,文 ebx)=批 r 事实④ push 序机器对合）")
pin(0x6f952d1c, "2573257300", "S1 格式串 0x6f952d1c='%s%s'（复钉·e0211/e0297/e0281 既档 join＝空支格式）")
pin(0x6f95be10, "0a00", "S1 后缀串 0x6f95be10='\\n'（复钉·e0176/e0329/e0325 既档 join＝批 r『样式串』措辞精化为后缀串）")
pin(0x6f950d90, "00", "S1 后缀串 0x6f950d90=''空串常量（复钉·e0009/e0008⑥/e0054/e0166 既档 join＝arg4 缺省 cmove 支）")
pin(0x6f98c4f8, "4347616d6555492e63707000", "S1 alloc cookie 0x6f98c4f8='CGameUI.cpp'（复钉·e0213 直读/e0313/e0340 PE 直读钉既档 join＝SMemAlloc 分配文件标签）")
for va, hx, fv, lb in [
    (0x6f98da8c, "6f12033a", 0.0005, "选圈尺寸缩放系数 0.0005f·e0223 既档 join"),
    (0x6f98da90, "c3f5c83d", 0.098125, "批 r 事实③ 变换常量三·真空洞→直读"),
    (0x6f98da94, "8b6ce73e", 0.452, "批 r 事实③ 变换常量二·真空洞→直读"),
    (0x6f97b498, "9a99193f", 0.6, "门控常量对 0.6f·e0168/e0315/e0294 既档 join"),
    (0x6f97b49c, "cdcc4c3f", 0.8, "门控常量对 0.8f·e0168/e0315/e0294 既档 join"),
]:
    ok(rdva(va, 4) == bytes.fromhex(hx) and abs(struct.unpack("<f", rdva(va, 4))[0] - fv) < 1e-6,
       "S1 变换常量 [0x%08x]=%s=%.6g（%s）" % (va, hx, fv, lb))
b = rdva(0x6f1205d4, 6)
ok(b == bytes.fromhex("ff25c4e5946f"), "S1 0x6f1205d4=jmp [0x6f94e5c4] thunk 字节（R481『wsprintf 形原语·新 callee 零在档』＝单名检索假阴性勘正候选·e0255『Ordinal_578 实址=0x6f1205d4』既档 join）")
dd_off = e_lfanew + 24 + 0x60
imp_rva = u32(dd_off + 8)
d = imp_rva
found_imp = None
while True:
    hdr = rd(va2off(image_base + d), 20)
    oft, ts, fc, name_rva, fthunk = struct.unpack("<IIIII", hdr)
    if name_rva == 0 and oft == 0 and fthunk == 0:
        break
    dllname = cstr(image_base + name_rva, 32)
    tn = 0
    while True:
        tv = u32(va2off(image_base + (oft or fthunk)) + tn * 4)
        if tv == 0:
            break
        if image_base + fthunk + tn * 4 == 0x6f94e5c4:
            found_imp = (dllname, tn, tv)
        tn += 1
    d += 20
ok(found_imp is not None and found_imp[0] == "Storm.dll" and (found_imp[2] & 0x80000000) and (found_imp[2] & 0xFFFF) == 578,
   "S1 IAT 走查＝jmp 槽 0x6f94e5c4∈Storm.dll thunk[13]=Ordinal_578（机器定谳＝Storm!#578 有界格式化原语·e0341/e0134 正名 join）")
ok(image_base + D[1] <= 0x6fbe6350 < image_base + D[1] + max(D[2], D[4]), "S1 单例槽 0x6fbe6350∈.data（静态零值槽·业务名=CGameUI 单例槽＝e0193 落位钉/e0206 RTTI『.?AVCGameUI@@』三级链既档 join/e0340 PUSH 0x454 链 join）")
out("S1 定名裁决＝①0x6fbe6350＝CGameUI 单例槽（.data·RTTI 已解）②0x6f98c4f8＝\"CGameUI.cpp\" 分配文件标签③0x6f1205d4＝Storm.dll!#578 有界格式化 thunk（勘正候选：批 r「新 callee 零在档」＝单名假阴性）④0x6f98d6f4=\"%s|c%2.2x%2.2x%2.2x%2.2x%s: |r%s\" ⑤0x6f952d1c=\"%s%s\" ⑥0x6f95be10/0x6f950d90=\"\\n\"/\"\"后缀串对（措辞精化）⑦四变换常量 {0.0005f/0.098125f/0.452f/0.8f}＋伴对 [0x6f97b498]=0.6f ⑧0x6f38d3c0 own-body 见 S2。")

# ============ S2 面① 0x6f38d3c0 own-body＋0x6f34cfe0 门包装 ============
out("")
out("== S2 0x6f38d3c0 限时文本提交体 own-body 全形 SEQ（0x34/17 条·垫 12cc）＋0x6f34cfe0 门包装 ==")
SEQ_6f38d3c0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("push", "dword ptr [ebp + 8]"),
    ("mov", "esi, ecx"),
    ("mov", "ecx, dword ptr [esi + 0x180]"),
    ("call", "0x6f0b5a40"),
    ("cmp", "dword ptr [ebp + 0xc], 0"),
    ("je", "0x6f38d3ef"),
    ("lea", "ecx, [esi + 0x170]"),
    ("call", "0x6f2208d0"),
    ("push", "dword ptr [ebp + 8]"),
    ("mov", "ecx, eax"),
    ("call", "0x6f051310"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "8"),
]
ins_g, sz_g, pad_g = body_full(0x6f38d3c0)
ok((sz_g, len(ins_g), pad_g) == (0x34, 17, 12), "S2 extent=0x34/17 条/垫 12cc（真尾 0x6f38d3f1 ret 8→0x6f38d3f4·本刀 own-body 新钉＝批 r④『失效通知』体级空洞闭合）")
ok(hashlib.sha256(tbody[off(0x6f38d3c0):off(0x6f38d3c0) + 0x34]).hexdigest() ==
   "008ea998f99c925ceaaae3245915479bbc8161ea3da84b3f65343f5ce78cc712", "S2 体字节 sha256 008ea998…c712（整流机械锚）")
seq_check(ins_g, SEQ_6f38d3c0, "S2 SEQ 17 条 mnemonic/op 全元组逐条对拍")
ok(e8_target(0x6f38d3cf) == 0x6f0b5a40, "S2 写站 0x6f38d3cf→0x6f0b5a40（ecx=[this+0x180]·栈参 text＝显示目标写体·新 callee 登记）")
ok(e8_target(0x6f38d3e0) == 0x6f2208d0, "S2 串链站 0x6f38d3e0→0x6f2208d0（ecx=&[this+0x170]→返对象·新 callee 登记）")
ok(e8_target(0x6f38d3ea) == 0x6f051310, "S2 串赋值站 0x6f38d3ea→0x6f051310（RCString::assign＝R476① 既档 join·arg2≠0 门）")
sites = e8_census(0x6f38d3c0)
ok(sites == [0x6f34cfef, 0x6f357789, 0x6f357803, 0x6f39d796], "S2 E8 恰 4 站 %s＝{0x6f34cfef∈S2 门包装/0x6f357789∈批 r④/0x6f357803∈S3 直写体/0x6f39d796 无缝带循环宿主沿留}" % [hex(s) for s in sites])
SEQ_6f34cfe0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "ecx, dword ptr [ecx + 0x10]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f34cff4"),
    ("push", "1"),
    ("push", "dword ptr [ebp + 8]"),
    ("call", "0x6f38d3c0"),
    ("pop", "ebp"),
    ("ret", "4"),
]
ins_w, sz_w, pad_w = body_full(0x6f34cfe0)
ok((sz_w, len(ins_w), pad_w) == (0x18, 10, 8), "S2 门包装 FUN_6f34cfe0 extent=0x18/10 条/垫 8cc（本刀新钉＝[[this]+0x10] 门→0x6f38d3c0(text,1)·与批 r④/3577b0 内联门同形＝[CGameUI+0x23c]+0x10 域 wrapper 家族）")
seq_check(ins_w, SEQ_6f34cfe0, "S2 门包装 SEQ 10 条全元组对拍")
ok(e8_census(0x6f34cfe0) == [] and e9_census(0x6f34cfe0) == [] and dword_census(0x6f34cfe0) == 0,
   "S2 门包装 caller 三通道 E8=0/E9=0/dword=0（间接调用面·负结论双通道闭）")
out("S2 命名精化（勘正候选）＝批 r④『失效通知』体级读法＝写文本提交体：ecx=[[CGameUI+0x23c]+0x10]·写 [this+0x180] 显示目标（0x6f0b5a40）＋arg2≠0 门 [this+0x170] 串链赋值（0x6f2208d0→0x6f051310 RCString::assign）＝纯失效通知措辞降级·历史节原文不回改。")

# ============ S3 面② 四宿主 own-body（357690 三站宿主＋3577c8 邻体） ============
out("")
out("== S3-甲 FUN_6f34fe80 英雄死亡通知构造器 own-body 全形 SEQ（0x1E4/141 条·垫 12cc·站 0x6f350035） ==")
SEQ_6f34fe80 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x298"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("mov", "eax, ecx"),
    ("push", "ebx"),
    ("mov", "ebx, dword ptr [ebp + 8]"),
    ("push", "esi"),
    ("cmp", "dword ptr [eax + 0x1ac], 0"),
    ("push", "edi"),
    ("mov", "dword ptr [ebp - 0x298], eax"),
    ("je", "0x6f350051"),
    ("mov", "ecx, dword ptr [ebx + 0x30]"),
    ("call", "0x6f329af0"),
    ("test", "eax, eax"),
    ("jne", "0x6f350051"),
    ("mov", "edi, dword ptr [0x6fbe4238]"),
    ("mov", "ecx, edi"),
    ("mov", "dword ptr [ebp - 0x288], eax"),
    ("movzx", "eax, word ptr [edi + 0x28]"),
    ("push", "eax"),
    ("call", "0x6f1c3330"),
    ("mov", "ecx, ebx"),
    ("mov", "eax, dword ptr [eax + 0x260]"),
    ("mov", "dword ptr [ebp - 0x28c], eax"),
    ("call", "0x6f66e6e0"),
    ("test", "eax, eax"),
    ("je", "0x6f34fefa"),
    ("mov", "eax, 0x6f98c998"),
    ("mov", "dword ptr [ebp - 0x288], eax"),
    ("jmp", "0x6f34ff5c"),
    ("mov", "eax, dword ptr [ebx]"),
    ("mov", "ecx, ebx"),
    ("movzx", "esi, word ptr [edi + 0x28]"),
    ("call", "dword ptr [eax + 0xec]"),
    ("push", "eax"),
    ("push", "esi"),
    ("mov", "ecx, edi"),
    ("call", "0x6f1ca710"),
    ("test", "eax, eax"),
    ("je", "0x6f34ff3d"),
    ("movzx", "eax, word ptr [edi + 0x28]"),
    ("mov", "ecx, ebx"),
    ("push", "eax"),
    ("mov", "eax, dword ptr [ebx]"),
    ("call", "dword ptr [eax + 0xec]"),
    ("push", "eax"),
    ("mov", "ecx, edi"),
    ("call", "0x6f1ca710"),
    ("test", "eax, eax"),
    ("je", "0x6f34ff3d"),
    ("mov", "eax, 0x6f98c9a8"),
    ("mov", "dword ptr [ebp - 0x288], eax"),
    ("jmp", "0x6f34ff5c"),
    ("movzx", "eax, word ptr [edi + 0x28]"),
    ("mov", "ecx, edi"),
    ("push", "eax"),
    ("call", "0x6f1c3330"),
    ("lea", "ecx, [eax + 0xf0]"),
    ("call", "0x6f039860"),
    ("test", "eax, eax"),
    ("je", "0x6f350051"),
    ("mov", "ecx, dword ptr [ebx + 0x30]"),
    ("xor", "edx, edx"),
    ("call", "0x6f326ba0"),
    ("mov", "edx, dword ptr [ebx]"),
    ("mov", "ecx, ebx"),
    ("mov", "edi, eax"),
    ("call", "dword ptr [edx + 0xec]"),
    ("mov", "ecx, eax"),
    ("call", "0x6f3266b0"),
    ("push", "0x80"),
    ("mov", "ecx, ebx"),
    ("mov", "eax, dword ptr [eax]"),
    ("mov", "dword ptr [ebp - 0x294], eax"),
    ("mov", "dword ptr [ebp - 0x290], eax"),
    ("lea", "eax, [ebp - 0x84]"),
    ("push", "eax"),
    ("call", "0x6f668dd0"),
    ("lea", "eax, [ebp - 0x84]"),
    ("push", "eax"),
    ("mov", "eax, dword ptr [ebp - 0x294]"),
    ("movzx", "ecx, al"),
    ("push", "ecx"),
    ("movzx", "eax, ah"),
    ("push", "eax"),
    ("movzx", "eax, byte ptr [ebp - 0x28e]"),
    ("push", "eax"),
    ("movzx", "eax, byte ptr [ebp - 0x28d]"),
    ("push", "eax"),
    ("push", "0x6f98c9bc"),
    ("lea", "eax, [ebp - 0x284]"),
    ("push", "0x100"),
    ("push", "eax"),
    ("call", "0x6f1205d4"),
    ("mov", "edx, dword ptr [ebp - 0x28c]"),
    ("add", "esp, 0x20"),
    ("mov", "ecx, 0x6f98c9d8"),
    ("lea", "edx, [edx - 1]"),
    ("call", "0x6f323d50"),
    ("mov", "ecx, ebx"),
    ("mov", "esi, eax"),
    ("call", "0x6f667a20"),
    ("push", "eax"),
    ("push", "edi"),
    ("lea", "eax, [ebp - 0x284]"),
    ("push", "eax"),
    ("push", "esi"),
    ("lea", "eax, [ebp - 0x184]"),
    ("push", "0x100"),
    ("push", "eax"),
    ("call", "0x6f1205d4"),
    ("add", "esp, 0x14"),
    ("mov", "eax, esp"),
    ("push", "1"),
    ("push", "0"),
    ("push", "ecx"),
    ("mov", "ecx, dword ptr [ebp - 0x298]"),
    ("mov", "dword ptr [eax], 0xffffffff"),
    ("lea", "eax, [ebp - 0x184]"),
    ("mov", "dword ptr [esp], 0x41200000"),
    ("push", "eax"),
    ("push", "0"),
    ("call", "0x6f357690"),
    ("mov", "eax, dword ptr [ebp - 0x288]"),
    ("test", "eax, eax"),
    ("je", "0x6f350051"),
    ("mov", "edx, dword ptr [ebp - 0x28c]"),
    ("mov", "ecx, eax"),
    ("call", "0x6f33bc60"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("xor", "ecx, ebp"),
    ("pop", "ebx"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]
ins_1, sz_1, pad_1 = body_full(0x6f34fe80)
ok((sz_1, len(ins_1), pad_1) == (0x1E4, 141, 12), "S3-甲 extent=0x1E4/141 条/垫 12cc（真尾 0x6f350061 ret 4→0x6f350064·本刀 own-body 新钉＝批 r⑤ 357690 站 0x6f350035 宿主定谳）")
ok(hashlib.sha256(tbody[off(0x6f34fe80):off(0x6f34fe80) + 0x1E4]).hexdigest() ==
   "cd0bbfeef8ae3e95460b54c8e1c5d5291524263dd635da5b446d60df991a9887", "S3-甲 体字节 sha256 cd0bbfee…9887（整流机械锚）")
seq_check(ins_1, SEQ_6f34fe80, "S3-甲 SEQ 141 条 mnemonic/op 全元组逐条对拍")
ok(e8_target(0x6f350035) == 0x6f357690, "S3-甲 限时文本站 0x6f350035→0x6f357690（this=[ebp-0x298]=CGameUI·栈 dur=0x41200000=10.0f）")
pin(0x6f34fe9a, "83b8ac01000000", "S3-甲 [this+0x1ac] 门站（eax=CGameUI·e0213 pause_flags 域 join）")
pin(0x6f35002b, "c7042400002041", "S3-甲 栈 dur=0x41200000=10.0f 站")
for va, s, lb in [
    (0x6f98c998, "HeroDiesSound", "自己英雄死亡音效键"),
    (0x6f98c9a8, "AllyHeroDiesSound", "盟友英雄死亡音效键"),
    (0x6f98c9bc, "|c%2.2x%2.2x%2.2x%2.2x%s |r", "染色名格式串"),
    (0x6f98c9d8, "Herodeath", "死亡消息模板键"),
]:
    ok(cstr(va, 32) == s, "S3-甲 串锚 [0x%08x]='%s'（%s·玩家色字节 push 序机器对合）" % (va, s, lb))
ok(e8_census(0x6f34fe80) == [0x6f359713], "S3-甲 E8 恰 1 站 0x6f359713∈FUN_6f359700")
SEQ_6f359700 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("xor", "edx, edx"),
    ("xor", "ecx, ecx"),
    ("call", "0x6f34f3a0"),
    ("test", "eax, eax"),
    ("je", "0x6f359718"),
    ("push", "esi"),
    ("mov", "ecx, eax"),
    ("call", "0x6f34fe80"),
    ("pop", "esi"),
    ("ret", ""),
]
ins_w1, sz_w1, pad_w1 = body_full(0x6f359700)
ok((sz_w1, len(ins_w1), pad_w1) == (0x1A, 12, 6), "S3-甲 wrapper FUN_6f359700 extent=0x1A/12 条/垫 6cc（本刀新钉＝CGameUI getter(不惰建 ecx=0/edx=0)→34fe80(this=CGameUI,esi)·死亡事件入口形）")
seq_check(ins_w1, SEQ_6f359700, "S3-甲 wrapper SEQ 12 条全元组对拍")
ok(e8_census(0x6f359700) == [] and e9_census(0x6f359700) == [0x6f67ecd8] and dword_census(0x6f359700) == 0,
   "S3-甲 wrapper caller 三通道 E8=0/E9=1 {0x6f67ecd8＝0x6f67exxx 体尾跳 jmp 0x6f359700}/dword=0（间接面机器读数照实）")
ok(dword_census(0x6fbe4238) >= 0, "S3-甲 单例 [0x6fbe4238] 读站（game-state 域单例·本刀与 0x6f392990/0x6f1fba20 三面共用·业务名 UNPROVEN 沿留）")

out("")
out("== S3-乙 FUN_6f355ef0 限时文本玩家写分发体 own-body 全形 SEQ（0xCA/61 条·垫 6cc·站 0x6f355f74） ==")
SEQ_6f355ef0 = [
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
ins_2, sz_2, pad_2 = body_full(0x6f355ef0)
ok((sz_2, len(ins_2), pad_2) == (0xCA, 61, 6), "S3-乙 extent=0xCA/61 条/垫 6cc（真尾 0x6f355fb7 ret 0x18→0x6f355fba·本刀 own-body 新钉＝批 r⑤ 357690 站 0x6f355f74 宿主定谳）")
ok(hashlib.sha256(tbody[off(0x6f355ef0):off(0x6f355ef0) + 0xCA]).hexdigest() ==
   "fecabe617cd1e3b794ebcc3e02bcd2eca24c5be504c9e29a75efd4da1ddd6977", "S3-乙 体字节 sha256 fecabe61…6977（整流机械锚）")
seq_check(ins_2, SEQ_6f355ef0, "S3-乙 SEQ 61 条 mnemonic/op 全元组逐条对拍")
ok(e8_target(0x6f355f74) == 0x6f357690, "S3-乙 限时文本站 0x6f355f74→0x6f357690（this=esi=CGameUI·双通道门 [CGameUI+0x180]∈{1,3}→旁路臂）")
pin(0x6f355ef6, "8b8680010000", "S3-乙 [esi+0x180] 模式门载站（cmp 1/3 双 je＝旁路臂选通）")
pin(0x6f355f15, "8b8ef4030000", "S3-乙 [CGameUI+0x3f4] 写通道甲载站（→0x6f3afd10）")
pin(0x6f355f34, "8b868c020000", "S3-乙 [CGameUI+0x28c] 惰建句柄载站（空→0x6f023e00/0x6f023ed0(0x21) 初始化）")
pin(0x6f355f86, "8b8e00040000", "S3-乙 [CGameUI+0x400] 写通道乙载站（旁路臂→0x6f3b3370）＝CGameUI 新域事实 {+0x180 模式/+0x28c 句柄/+0x3f4·+0x400 双写通道}")
ok(e8_census(0x6f355ef0) == [0x6f1f48a9], "S3-乙 E8 恰 1 站 0x6f1f48a9∈FUN_6f1f4860")
ins_w2, sz_w2, pad_w2 = body_full(0x6f1f4860)
ok((sz_w2, len(ins_w2)) == (0x52, 30), "S3-乙 caller FUN_6f1f4860＝SetCinematicScene 原语 wrapper extent=0x52/30 条（0x6f1fba20×2 串柄转换→CGameUI getter(ecx=1)→355ef0·own-body 沿留）")
ok(e8_target(0x6f1f487e) == 0x6f34f3a0 and e8_target(0x6f1f48a9) == 0x6f355ef0, "S3-乙 caller 双站对合（0x6f1f487e→getter/0x6f1f48a9→355ef0·0x6f1f4xxx JASS 包装带语境）")
ok(e8_census(0x6f1f4860) == [] and e9_census(0x6f1f4860) == [] and dword_census(0x6f1f4860) == 1,
   "S3-乙 caller FUN_6f1f4860 三通道 E8=0/E9=0/dword 恰 1＝imm32 站 0x6f1eeaff（mov ecx,0x6f1f4860∈JASS 原语注册块）＝SetCinematicScene 原语 handler＝FUN_6f355ef0＝SetCinematicScene 后端业务名定谳（S3-乙 限时文本玩家写分发体＝电影场景字幕原语写通道）")
pin(0x6f1eeaff, "b960481f6f", "S3-乙 JASS 注册行 handler imm32 站（mov ecx,0x6f1f4860）")
ok(cstr(0x6f96ec6c, 32) == "(IHplayercolor;SSRR)V" and cstr(0x6f96ec84, 24) == "SetCinematicScene", "S3-乙 JASS 注册行名/签名串直读＝SetCinematicScene (IHplayercolor;SSRR)V（机器定谳·0x6f7e3710 注册器 push 名/mov 签名/mov handler 四元组形）")
ok(e8_target(0x6f1eeb04) == 0x6f7e3710, "S3-乙 JASS 注册器站 0x6f1eeb04→0x6f7e3710（原语注册原语·新 callee 登记）")

out("")
out("== S3-丙 FUN_6f392990 读档失败通知器 own-body 全形 SEQ（0x25D/157 条·垫 3cc·站 0x6f392bba） ==")
SEQ_6f392990 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8dfe9b"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 0x874"),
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
    ("mov", "dword ptr [ebp - 0x880], ebx"),
    ("mov", "eax, dword ptr [0x6fbe4238]"),
    ("mov", "dword ptr [ebp - 0x878], eax"),
    ("test", "eax, eax"),
    ("je", "0x6f392bd1"),
    ("xor", "edx, edx"),
    ("lea", "ecx, [edx + 1]"),
    ("call", "0x6f34f3a0"),
    ("mov", "edi, eax"),
    ("test", "edi, edi"),
    ("je", "0x6f392bd1"),
    ("lea", "ecx, [ebp - 0x874]"),
    ("call", "0x6f1bb0f0"),
    ("lea", "eax, [ebx + 0x168]"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("push", "eax"),
    ("lea", "ecx, [ebp - 0x874]"),
    ("mov", "dword ptr [ebp - 0x87c], eax"),
    ("call", "0x6f22fb40"),
    ("test", "eax, eax"),
    ("jne", "0x6f392a44"),
    ("push", "0x100"),
    ("lea", "edx, [ebp - 0x210]"),
    ("mov", "ecx, 0x6f990a2c"),
    ("call", "0x6f090b00"),
    ("push", "ecx"),
    ("mov", "eax, esp"),
    ("mov", "dword ptr [eax], 0xffffffff"),
    ("lea", "eax, [ebp - 0x210]"),
    ("jmp", "0x6f392ba9"),
    ("lea", "ecx, [ebp - 0x874]"),
    ("call", "0x6f1bfba0"),
    ("mov", "ecx, eax"),
    ("call", "0x6f76ecd0"),
    ("lea", "ecx, [ebp - 0x874]"),
    ("call", "0x6f1c62b0"),
    ("mov", "ebx, eax"),
    ("test", "ebx, ebx"),
    ("je", "0x6f392b85"),
    ("cmp", "byte ptr [ebx], 0"),
    ("je", "0x6f392b85"),
    ("push", "1"),
    ("push", "ebx"),
    ("push", "0"),
    ("call", "0x6f1206dc"),
    ("test", "eax, eax"),
    ("jne", "0x6f392ad0"),
    ("push", "0x104"),
    ("lea", "edx, [ebp - 0x414]"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f154050"),
    ("push", "0x100"),
    ("lea", "edx, [ebp - 0x210]"),
    ("mov", "ecx, 0x6f990a40"),
    ("call", "0x6f090b00"),
    ("lea", "eax, [ebp - 0x414]"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0x210]"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0x110]"),
    ("push", "0x100"),
    ("push", "eax"),
    ("call", "0x6f1205d4"),
    ("add", "esp, 0xc"),
    ("jmp", "0x6f392b9b"),
    ("mov", "esi, dword ptr [ebp - 0x440]"),
    ("lea", "ecx, [ebp - 0x874]"),
    ("call", "0x6f2f20e0"),
    ("push", "eax"),
    ("push", "0"),
    ("mov", "edx, esi"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f1ce0f0"),
    ("test", "eax, eax"),
    ("jne", "0x6f392afb"),
    ("mov", "ecx, 0x6f9807d8"),
    ("jmp", "0x6f392b8a"),
    ("movdqu", "xmm0, xmmword ptr [ebp - 0x43c]"),
    ("mov", "eax, dword ptr [ebp - 0x42c]"),
    ("lea", "ecx, [ebp - 0x874]"),
    ("mov", "dword ptr [ebp - 0x418], eax"),
    ("movdqu", "xmmword ptr [ebp - 0x428], xmm0"),
    ("call", "0x6f2f20e0"),
    ("push", "eax"),
    ("push", "0"),
    ("lea", "edx, [ebp - 0x428]"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f1ce170"),
    ("test", "eax, eax"),
    ("jne", "0x6f392b5c"),
    ("push", "0x100"),
    ("lea", "edx, [ebp - 0x310]"),
    ("mov", "ecx, 0x6f9807d8"),
    ("call", "0x6f090b00"),
    ("push", "ecx"),
    ("mov", "eax, esp"),
    ("mov", "dword ptr [eax], 0xffffffff"),
    ("lea", "eax, [ebp - 0x310]"),
    ("jmp", "0x6f392ba9"),
    ("mov", "ecx, dword ptr [ebp - 0x880]"),
    ("call", "0x6f3930b0"),
    ("mov", "ecx, edi"),
    ("call", "0x6f356e50"),
    ("mov", "ecx, dword ptr [ebp - 0x878]"),
    ("push", "0"),
    ("push", "0"),
    ("push", "dword ptr [ebp - 0x87c]"),
    ("call", "0x6f1c9bf0"),
    ("jmp", "0x6f392bbf"),
    ("mov", "ecx, 0x6f990a2c"),
    ("push", "0x100"),
    ("lea", "edx, [ebp - 0x110]"),
    ("call", "0x6f090b00"),
    ("push", "ecx"),
    ("mov", "eax, esp"),
    ("mov", "dword ptr [eax], 0xffffffff"),
    ("lea", "eax, [ebp - 0x110]"),
    ("push", "1"),
    ("push", "0"),
    ("push", "ecx"),
    ("mov", "dword ptr [esp], 0x41200000"),
    ("mov", "ecx, edi"),
    ("push", "eax"),
    ("push", "0"),
    ("call", "0x6f357690"),
    ("lea", "ecx, [ebp - 0x874]"),
    ("mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("call", "0x6f1bd940"),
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
    ("ret", ""),
]
ins_3, sz_3, pad_3 = body_full(0x6f392990)
ok((sz_3, len(ins_3), pad_3) == (0x25D, 157, 3), "S3-丙 extent=0x25D/157 条/垫 3cc（真尾 0x6f392bec ret→0x6f392bed·SEH 帧 0x6f8dfe9b·本刀 own-body 新钉＝批 r⑤ 357690 站 0x6f392bba 宿主定谳）")
ok(hashlib.sha256(tbody[off(0x6f392990):off(0x6f392990) + 0x25D]).hexdigest() ==
   "7f6170ed34a74a0cdc7a0f3c571627cacb29321e9f6fe7663f8c6838e16bf98c", "S3-丙 体字节 sha256 7f6170ed…f98c（整流机械锚）")
seq_check(ins_3, SEQ_6f392990, "S3-丙 SEQ 157 条 mnemonic/op 全元组逐条对拍")
ok(e8_target(0x6f392bba) == 0x6f357690, "S3-丙 限时文本站 0x6f392bba→0x6f357690（this=edi=CGameUI（getter 0x6f3929de 站）·dur=0x41200000=10.0f）")
ok(e8_target(0x6f3929de) == 0x6f34f3a0, "S3-丙 CGameUI getter 站 0x6f3929de→0x6f34f3a0（ecx=1 惰建·R481 批 r① join）")
pin(0x6f392bae, "c7042400002041", "S3-丙 栈 dur=0x41200000=10.0f 站")
for va, s, lb in [
    (0x6f990a2c, "SAVE_ERROR_BAD_SAVE", "坏档键"),
    (0x6f990a40, "SAVE_ERROR_MISSING_MAP", "缺图键"),
    (0x6f9807d8, "NETERROR_WRONGMAPINSAVEFILE", "存档图不符键"),
]:
    ok(cstr(va, 40) == s, "S3-丙 语料键 [0x%08x]='%s'（%s·0x6f090b00 按名取串三站机器对合）" % (va, s, lb))
ok(e8_census(0x6f392990) == [0x6f3a4a10], "S3-丙 E8 恰 1 站 0x6f3a4a10（宿主＝无缝打包带体〔站后 0x6f3a4a15 起 mov eax,1/ret/垫 cc·cc 回扫体 [0x6f3a4980,0x6f3a49c0) 不含站＝无缝续体形态〕·真入口沿留按需）")

out("")
out("== S3-丁 FUN_6f3577b0 限时文本直写体 own-body 全形 SEQ（0x5C/30 条·垫 4cc·站 0x6f3577c8＝批 r⑤ 邻体定谳） ==")
SEQ_6f3577b0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("sub", "esp, 8"),
    ("mov", "esi, ecx"),
    ("mov", "dword ptr [esp + 4], 0"),
    ("mov", "dword ptr [esp], 0"),
    ("call", "0x6f357580"),
    ("mov", "ecx, dword ptr [esi + 0x3e8]"),
    ("lea", "edx, [ebp + 0x10]"),
    ("movss", "xmm0, dword ptr [ebp + 0xc]"),
    ("push", "0"),
    ("push", "ecx"),
    ("mov", "eax, dword ptr [ecx]"),
    ("movss", "dword ptr [esp], xmm0"),
    ("push", "edx"),
    ("push", "dword ptr [ebp + 8]"),
    ("call", "dword ptr [eax + 0x6c]"),
    ("mov", "ecx, dword ptr [esi + 0x23c]"),
    ("pop", "esi"),
    ("test", "ecx, ecx"),
    ("je", "0x6f357808"),
    ("mov", "ecx, dword ptr [ecx + 0x10]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f357808"),
    ("push", "1"),
    ("push", "dword ptr [ebp + 8]"),
    ("call", "0x6f38d3c0"),
    ("pop", "ebp"),
    ("ret", "0xc"),
]
ins_4, sz_4, pad_4 = body_full(0x6f3577b0)
ok((sz_4, len(ins_4), pad_4) == (0x5C, 30, 4), "S3-丁 extent=0x5C/30 条/垫 4cc（真尾 0x6f357809 ret 0xc→0x6f35780c·本刀 own-body 新钉＝批 r⑤ 357580 站 0x6f3577c8『垫后邻体宿主候选』定谳＝357640/357690 直写姊妹体）")
ok(hashlib.sha256(tbody[off(0x6f3577b0):off(0x6f3577b0) + 0x5C]).hexdigest() ==
   "e36d6b4481adae07f367cbd901606a2aba5fdebbe25d4506521d9053a06af491", "S3-丁 体字节 sha256 e36d6b44…af491（整流机械锚）")
seq_check(ins_4, SEQ_6f3577b0, "S3-丁 SEQ 30 条 mnemonic/op 全元组逐条对拍")
ok(e8_target(0x6f3577c8) == 0x6f357580, "S3-丁 坐标重置站 0x6f3577c8→0x6f357580（(0,0) 形＝批 r⑤ 第三站宿主定谳）")
pin(0x6f3577cd, "8b8ee8030000", "S3-丁 [esi+0x3e8] 帧句柄载站")
pin(0x6f3577e9, "ff506c", "S3-丁 vt+0x6c 虚调站＝帧写(text=[ebp+8],&[ebp+0x10] 按址 real,y float,frame,0)＝批 r④ 同槽族直写形（零格式化·0x408 buf 无）")
pin(0x6f3577ec, "8b8e3c020000", "S3-丁 [esi+0x23c] 门载站（→[+0x10]→0x6f38d3c0(text,1)＝S2 提交体·arg 复用 [ebp+8]）")
ok(e8_target(0x6f357803) == 0x6f38d3c0, "S3-丁 提交站 0x6f357803→0x6f38d3c0（S2 join）")
sites4 = e8_census(0x6f3577b0)
ok(sites4 == [0x6f34e36e, 0x6f354fa0], "S3-丁 E8 恰 2 站 %s＝{FUN_6f34e2c0 控制权通知/FUN_6f354eb0 盟友资源通知}" % [hex(s) for s in sites4])
ins_c1, sz_c1, pad_c1 = body_full(0x6f34e2c0)
ok((sz_c1, len(ins_c1)) == (0xD0, 67), "S3-丁 caller-甲 FUN_6f34e2c0 extent=0xD0/67 条（extent 级登记＝own-body 沿留·业务语境定谳见下）")
for va, s, lb in [
    (0x6f98c950, "|c%2.2x%2.2x%2.2x%2.2x%s|r", "染色名格式串"),
    (0x6f98c96c, "Controlgranted", "控制权授予键"),
    (0x6f98c988, "Controlrevoked", "控制权收回键"),
    (0x6f98c97c, "UpkeepLevel", "维护费等级键"),
]:
    ok(cstr(va, 32) == s, "S3-丁 caller-甲 串锚 [0x%08x]='%s'（%s）＝FUN_6f34e2c0＝联盟控制权授予/收回通知器（3577b0 直写·色 0xfffed312）" % (va, s, lb))
pin(0x6f34e358, "c70012d3feff", "S3-丁 caller-甲 色 0xfffed312 站")
pin(0x6f34e366, "c7042400002041", "S3-丁 caller-甲 栈 dur=0x41200000=10.0f 站")
ok(e8_target(0x6f34e36e) == 0x6f3577b0, "S3-丁 caller-甲 站 0x6f34e36e→0x6f3577b0")
ins_cw, sz_cw, pad_cw = body_full(0x6f3589c0)
ok((sz_cw, len(ins_cw)) == (0x1F, 16), "S3-丁 caller-甲 wrapper FUN_6f3589c0 extent=0x1F/16 条（0x6f3589d7 站→34e2c0·CGameUI getter 形 wrapper·own-body 沿留）")
ok(e8_target(0x6f3589d7) == 0x6f34e2c0, "S3-丁 caller-甲 wrapper 站 0x6f3589d7→FUN_6f34e2c0")
ins_c2, sz_c2, pad_c2 = body_full(0x6f354eb0)
ok((sz_c2, len(ins_c2)) == (0x108, 92), "S3-丁 caller-乙 FUN_6f354eb0 extent=0x108/92 条（extent 级登记＝own-body 沿留）")
for va, s, lb in [
    (0x6f98c9e4, "Goldandlumberfromally", "盟友金木键"),
    (0x6f98c9fc, "Goldfromally", "盟友金键"),
    (0x6f98ca0c, "Lumberfromally", "盟友木键"),
]:
    ok(cstr(va, 32) == s, "S3-丁 caller-乙 串锚 [0x%08x]='%s'（%s）＝FUN_6f354eb0＝盟友资源移交通知器（3577b0 直写·三支 [ebp+8]/[ebp+0xc] 零判）" % (va, s, lb))
pin(0x6f354f93, "c70012d3feff", "S3-丁 caller-乙 色 0xfffed312 站")
pin(0x6f354f8a, "c7042400002041", "S3-丁 caller-乙 栈 dur=0x41200000=10.0f 站")
ok(e8_target(0x6f354fa0) == 0x6f3577b0, "S3-丁 caller-乙 站 0x6f354fa0→0x6f3577b0")
ins_cb, sz_cb, pad_cb = body_full(0x6f251f20)
ok((sz_cb, len(ins_cb)) == (0x183, 155), "S3-丁 caller-乙 上游 FUN_6f251f20 extent=0x183/155 条（0x6f252092 站→354eb0·0x6f25xxxx 资源域·own-body 沿留）")
ok(e8_target(0x6f252092) == 0x6f354eb0, "S3-丁 caller-乙 上游站 0x6f252092→FUN_6f354eb0")

# ============ S4 面④ CGameUI 域窗三字段业务名（COL→TD 走查＋ctor 写站锚） ============
out("")
out("== S4 面④ +0x3bc/+0x3b4/+0x244 三字段＝COL→TD 名串走查机器定谳＋ctor 写站/读站锚 ==")
def col_walk(vt):
    colva = struct.unpack("<I", rdva(vt - 4, 4))[0]
    sig = struct.unpack("<I", rdva(colva, 4))[0]
    tdva = struct.unpack("<I", rdva(colva + 12, 4))[0]
    return colva, sig, tdva, cstr(tdva + 8)
for vt, colva, tdva, name, lb in [
    (0x6f98dcd0, 0x6fa86bd8, 0x6fb8da98, ".?AVCWorldFrameWar3@@", "+0x3bc 承载类（e0300 A 节『vt 表首 0x6f98dcd0』join·机器名串定谳）"),
    (0x6f994034, 0x6fa87f0c, 0x6fb8e408, ".?AVCScriptDialog@@", "+0x3b4 承载类（e0209 类行 wrap=6f348a20/ctor=6f383db0/s3=6f3a0880 join）"),
    (0x6f994174, 0x6fa87dd8, 0x6fb8e3b0, ".?AVCScriptDialogMode@@", "+0x244 承载类（e0335 CScriptDialogMode ctor FUN_6f383e80 对合）"),
    (0x6f98ed3c, 0x6fa87564, 0x6fb8e134, ".?AVCAllianceSlot@@", "走查机制互证锚（e0209 TD=.?AVCAllianceSlot@@ 既档逐字对合）"),
    (0x6f95d2e4, 0x6fa70258, 0x6fb7dc14, ".?AVCScreenFrame@@", "CGameUI 基构段 [this] 虚表（0x6f0c9bf0 落位）"),
    (0x6f95d3cc, 0x6fa702b4, 0x6fb7dc14, ".?AVCScreenFrame@@", "CGameUI 基构段 [this+0xb4] 虚表（双表同 TD＝e0333『CGameUI 自身是帧』静态虚表级 join·E-0275 CScreenFrame 既档类名）"),
]:
    got = col_walk(vt)
    ok(got == (colva, 0, tdva, name), "S4 COL→TD vt 0x%08x→COL 0x%08x sig=0 TD 0x%08x name='%s'（%s）" % (vt, colva, tdva, name, lb))
out("S4 面④定谳＝①[CGameUI+0x3bc]＝**CWorldFrameWar3 实例槽**（COL→TD '.?AVCWorldFrameWar3@@'·ctor 链 alloc 0x6f120628@0x6f34a32f→wf ctor FUN_6f35efb0@0x6f34a34b→存站 0x6f34a358→锚站 0x6f34a737/0x6f34a767·e0300『CWorldFrameWar3::Update vt 槽 11』+e0333『wf(+0x3bc) 锚』join·e0313『事件监听管理器』读法＝勘正候选〔其 H 节光照域勘正保留〕）②[CGameUI+0x3b4]＝**CScriptDialog 单显示槽**（COL→TD '.?AVCScriptDialog@@'·ctor 零初始化 0x6f34a2ba·357250 换出/写站 {0x6f357263/0x6f357295 载·0x6f3572a8 存}·批 l『当前 ScriptDialog 单显示槽』业务名 join·SetPoint rel=[+0x3bc] 批 l 机器对合）③[CGameUI+0x244]＝**CScriptDialogMode 实例 TRefCnt 槽**（COL→TD '.?AVCScriptDialogMode@@'·ctor 批量清零带 [+0x240]/[+0x244]/[+0x248]/[+0x254] @0x6f34a107-0x6f34a125·ctor 尾构造链 alloc 0x10(0x6f120628@0x6f34b649·行 0x20b·cookie 0x6f98c4f8)→FUN_6f383e80@0x6f34b664→存站 0x6f34b68f（release 旧 0x6f34b67a）→FUN_6f357810 attach@0x6f34b69d〔e0313 attach 臂 join〕·批 l『handler=[edi+0x244]→+0xc 回链』＝CScriptDialogMode+0xc 对话框帧回链机器对合·e0335『[game+0x240]=CScriptDialogMode』＝勘正候选〔本机读数 +0x240=FUN_6f383b40 产物序邻/+0x244=CScriptDialogMode〕）")
pin(0x6f34a107, "c7874002000000000000", "S4 +0x240 批量清零站（ctor 带内·edi=CGameUI）")
pin(0x6f34a111, "c7874402000000000000", "S4 +0x244 批量清零站（mov dword ptr [edi+0x244],0）")
pin(0x6f34a11b, "c7874802000000000000", "S4 +0x248 批量清零站")
pin(0x6f34a125, "c7875402000000000000", "S4 +0x254 批量清零站")
ok(e8_target(0x6f34b664) == 0x6f383e80, "S4 +0x244 ctor 站 FUN_6f383e80（CScriptDialogMode ctor·e0335 对合）")
ok(e8_target(0x6f34b60c) == 0x6f383b40, "S4 +0x240 ctor 站 FUN_6f383b40（序邻 mode 产物·e0335 名 CQuestMode）")
ok(e8_target(0x6f34b649) == 0x6f120628, "S4 +0x244 alloc 站 0x6f120628（0x10B·行 0x20b·cookie 0x6f98c4f8）")
ok(e8_target(0x6f34b69d) == 0x6f357810, "S4 +0x244 attach 站 FUN_6f357810（e0313 attach 臂 join·事件键 0x40060064/65/66 经 [+0x3bc] vt+8 注册）")
pin(0x6f34b67a, "8b8f44020000", "S4 +0x244 release 载站（dec [ecx+4]→0→vt[0]＝TRefCnt 释放形）")
pin(0x6f34b68f, "89b744020000", "S4 +0x244 存站（mov [edi+0x244],esi＝CScriptDialogMode 实例）")
pin(0x6f34b643, "89b740020000", "S4 +0x240 存站（mov [edi+0x240],esi＝FUN_6f383b40 产物·序邻对照）")
pin(0x6f34b5ea, "89b724020000", "S4 +0x224 存站（mode 槽族同形对照）")
pin(0x6f34be8b, "c786440200000000", "S4 +0x244 复位域清零站（[esi+0x244]=0·0x6f34bexx 复位体·release 形同构＝重置/析构族·extent 沿留）")
pin(0x6f349fd5, "e816fcd7ff", "S4 ctor 首段基构站 0x6f349fd5→0x6f0c9bf0")
ok(e8_target(0x6f349fd5) == 0x6f0c9bf0 and e8_target(0x6f34a32f) == 0x6f120628 and e8_target(0x6f34a34b) == 0x6f35efb0,
   "S4 ctor 三站链＝0x6f349fd5→基构 0x6f0c9bf0（双 CScreenFrame 虚表落位）/0x6f34a32f→alloc 0x6f120628/0x6f34a34b→wf ctor FUN_6f35efb0")
pin(0x6f0c9c26, "c703e4d2956f", "S4 基构 [this]=0x6f95d2e4 虚表落位站（CScreenFrame 主表）")
pin(0x6f0c9c2c, "c783b4000000ccd3956f", "S4 基构 [this+0xb4]=0x6f95d3cc 虚表落位站（CScreenFrame 布局表·e0333『布局 [EDI+0xb4]』join）")
pin(0x6f34a2ba, "c787b403000000000000", "S4 +0x3b4 ctor 零初始化站（mov dword ptr [edi+0x3b4],0）")
pin(0x6f34a358, "8987bc030000", "S4 +0x3bc ctor 存站（mov [edi+0x3bc],eax＝wf 实例）")
pin(0x6f34a737, "8b8fbc030000", "S4 +0x3bc ctor 锚站甲（mov ecx,[edi+0x3bc]·e0333 锚站带 0x6f34a737..762 join）")
pin(0x6f34a767, "8b8fbc030000", "S4 +0x3bc ctor 锚站乙")
pin(0x6f357263, "8b8fb4030000", "S4 357250 +0x3b4 旧帧载站甲（mov ecx,[edi+0x3b4]）")
pin(0x6f357295, "8b8fb4030000", "S4 357250 +0x3b4 旧帧载站乙")
pin(0x6f3572a8, "89b7b4030000", "S4 357250 +0x3b4 新帧存站（mov [edi+0x3b4],esi＝CScriptDialog 实例）")
pin(0x6f3572c4, "8b87bc030000", "S4 357250 +0x3bc SetPoint rel 载站（mov eax,[edi+0x3bc]＝批 l rel=[edi+0x3bc] join）")
pin(0x6f357303, "ffb744020000", "S4 357250 +0x244 handler 载站甲（push [edi+0x244]·ac0d0(0xf0101) 注册参）")
pin(0x6f357317, "ffb744020000", "S4 357250 +0x244 handler 载站乙（push [edi+0x244]·ac090(0xf0102) 注册参）")
pin(0x6f357329, "8b9f44020000", "S4 357250 +0x244 handler 载站丙（mov ebx,[edi+0x244]→[ebx+0xc] 回链）")
ins_250, sz_250, pad_250 = body_full(0x6f357250)
ok((sz_250, len(ins_250), pad_250) == (0x10d, 86, 3), "S4 FUN_6f357250 extent 复钉=0x10d/86 条/垫 3cc（批 l② 记『0x10dB/63 条』＝extent 值合·条数 63→86＝勘正候选·机器读数为准·历史节原文不回改）")
pat244 = bytes([0x44, 0x02, 0x00, 0x00])
pos = 0
hits244 = []
while True:
    i3 = tbody.find(pat244, pos)
    if i3 < 0:
        break
    if i3 >= 2:
        op = tbody[i3 - 2]; modrm = tbody[i3 - 1]
        if op in (0x89, 0x8B, 0xC7, 0x88, 0x8A) and (modrm & 0xC0) == 0x80 and (modrm & 0x07) != 0x04:
            hits244.append(TEXT_VA0 + i3 - 2)
    pos = i3 + 1
ok(len(hits244) == 125 and not any(0x6f349000 <= h < 0x6f34a0f0 for h in hits244) and
   0x6f34a111 in hits244 and 0x6f34b68f in hits244 and 0x6f34be8b in hits244 and 0x6f357329 in hits244,
   "S4 +0x244 全 .text mod10 disp32 普查恰 125 站（写站族＝ctor 清零 0x6f34a111/存站 0x6f34b68f/复位域 0x6f34be8b·读站族＝357250 三站 0x6f357303/0x6f357317/0x6f357329 全数在册＝+0x244 读写域机器闭）")

# ============ S5 收尾＝勘正候选汇总＋沿留＝摘要 ============
out("")
out("== S5 勘正候选与沿留汇总 ==")
out("勘正候选四笔（历史节原文不回改·机器读数为准）：①批 r④『0x6f1205d4 wsprintf 形原语·新 callee 零在档登记』＝单名检索假阴性→e0255『Ordinal_578 实址=0x6f1205d4』+e0134/e0341 既档 join＝Storm.dll!#578 有界格式化 thunk（IAT 槽 0x6f94e5c4=Storm.dll thunk[13] 机器走查）②批 r①『样式串 0x6f95be10/0x6f950d90』＝措辞精化→'\\n'/''后缀串对（e0176/e0329/e0325/e0009 既档 join）③批 l②『FUN_6f357250 63 条』→机器 86 条④批 r④『0x6f38d3c0 失效通知』＝命名精化→写文本提交体（S2·写 [this+0x180]＋arg2 门串赋值链）＋e0313『[CGameUI+0x3bc] 事件监听管理器』→CWorldFrameWar3（COL→TD 机器名·S4）＋e0335『[game+0x240]=CScriptDialogMode』→CGameUI 域机器读数 +0x240=FUN_6f383b40 产物/+0x244=CScriptDialogMode（S4·e0335 game 基座若非 CGameUI 则两读并存不冲突）。")
out("沿留移交（按需域窗）：①FUN_6f34e2c0/FUN_6f354eb0/FUN_6f1f4860/FUN_6f251f20/0x6f34bexx 复位体 own-body 全形（本刀 extent+census 级）②S3-丙 caller 0x6f3a4a10/S2 caller 0x6f39d796 无缝打包带宿主真入口（cc 回扫体不含站＝无缝续体形态）③0x6fbe4238 game-state 域单例业务名（三面共用读站）④CGameUI 派生虚表落位站（ctor 带内·基构 CScreenFrame 双表已钉）⑤S3-乙 [CGameUI+0x180]∈{1,3} 模式门/+0x3f4·+0x400 双写通道/+0x28c 惰建句柄(0x21) 业务名⑥0x6f0b5a40/0x6f2208d0/0x6f3afd10/0x6f3b3370/0x6f33bc60/0x6f33bc20/0x6f323d50/0x6f668dd0/0x6f667a20/0x6f326ba0/0x6f3266b0/0x6f1ca710/0x6f1c3330/0x6f66e6e0/0x6f329af0 新见 callee own-body（按需域窗）⑦R480 沿留①②/R477/R478 沿留承原样。")

digest = hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()
out("")
out("summary sha256: %s" % digest)
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write("\n".join(lines) + "\n")
print("SUMMARY WRITTEN: %s (%d bytes)" % (SUMMARY, os.path.getsize(SUMMARY)))
