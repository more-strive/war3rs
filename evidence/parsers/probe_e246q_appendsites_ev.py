#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246q_appendsites_ev.py v1 — E-0246 增补批 q：R479 沿留①「354ba0 余两站宿主 own-body」闭合＋同块邻体/步长规整器一次铺满（MENU-SCRIPT2-EV 续棒一 2026-12-18）
#   五体＝FUN_6f351080 容器 append 空槽分配器 / FUN_6f3510d0 串句柄带 setter / FUN_6f351130 串句柄查名 setter 变体 /
#         FUN_6f355690 容器 reserve / FUN_6f34d9a0 步长规整器（R479 沿留②部分收敛）＋FUN_6f350850 哈希桶查找体 extent 复钉
#   cc 块起点≠函数起点实测：块 0x6f35107a 真体起 0x6f351080（非标序言 56 形·6cc 垫前导）／块 0x6f355686 真体起 0x6f355690（10cc 垫前导）
#   零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
# 面：
#   S0 基线：Game.dll sha256 e04d1716…0c3a
#   S1 FUN_6f351080 [0x6f351080,0x6f3510d0) 0x50/37 条/垫 0＝容器 append 空槽分配器（非标序言 push esi·esi=ecx=this
#      容器 {+0 容量,+4 计数,+8 数组,+0xc 步长}：计数+1→容量门→步长规整 34d9a0→div 对齐→call 0x6f354ba0 重分配→
#      新槽=[数组+旧计数*4]→计数++→新槽清零→返槽址/0＝双出口 c3+ret）＝354ba0 站 0x6f3510ae 宿主·三通道零＝死码候选
#   S2 FUN_6f3510d0 [0x6f3510d0,0x6f351124) 0x54/32 条/垫 8cc＝串句柄带 setter（ret 0x10·4 栈参：call 0x6f350850 分配记录→
#      [记录+8]=名→旧 [+0x1c] 非空→Storm!403(0x6f9518fc/0xad7) 释放→Storm!507(0x6f9518fc/0xad8) 复制新串→[+0x1c]=新）
#      ＝R199 cb7e0 Storm 对既有 join 形·三通道零＝死码候选
#   S3 FUN_6f351130 [0x6f351130,0x6f35118f) 0x5F/38 条/垫 3cc＝串句柄查名 setter 变体（先 Storm!694 0x6f120694(push 名) 查名
#      →同构 350850+Storm 对＝S2 变体）＝350850 恰 2 站宿主之一（0x6f35114c）
#   S4 FUN_6f355690 [0x6f355690,0x6f3556d4) 0x44/32 条/垫 10cc＝容器 reserve（ret 8·2 栈参：esi=[ebp+8]+计数→容量门→
#      arg2 旗门（[ebp+0xc]≠0 才重分配）→步长规整→call 0x6f354ba0）＝354ba0 站 0x6f3556c9 宿主·三通道零＝死码候选
#   S5 FUN_6f34d9a0 [0x6f34d9a0,0x6f34d9d9) 0x39/21 条/垫 7cc＝步长规整器双出口 ret 4（arg≤0x40→xor 环降 pow2→cmovb 钳 1；
#      arg≥0x40→**[ecx+0xc]=0x40 步长槽上限钳写站**＋返 0x40）＝3560d0 读侧 [esi+0xc] 写侧对合＝E8 恰 3 站全录
#      {0x6f351096∈S1/0x6f3556b1∈S4/0x6f3560ee∈批 n② FUN_6f3560d0 extent}＝R479 沿留②部分收敛（业务名 UNPROVEN 保持）
#   S6 FUN_6f350850 [0x6f350850,0x6f3508ec) 0x9C/64 条/垫 4cc extent 复钉＋SEQ 全形＝哈希桶查找＋MRU 链摘插
#      （[+0x24]==-1→0x6f3505c0 惰建掩码；arg1&掩码→0x6f350fe0 桶头→vt+4 虚调站 call [edx+4](桶,arg2,arg3)；
#      命中 edx=[+4]+off/未命中 edx=this+8 链头→摘出+头插 [esi+8] 链头＝与批 n FUN_6f0bd630 摘插段同形）
#      ＝E8 恰 2 站 {0x6f3510df∈S2/0x6f35114c∈S3}
#   S7 caller/数据三通道普查：351080/3510d0/355690 三体 E8 直调零＋E9 尾跳零＋数据 dword 全节零＝死码候选三通道闭
#      （带界·运行期判别归他机沿留·先例 R199 cb7e0 形）
# 输出: evidence/summaries/e246q-appendsites.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246q-appendsites.txt")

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
tbody = rd(T[3], T[4])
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
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

def body_full(entry):
    o = off(entry)
    pos = o
    insns = []
    while True:
        ins = next(md.disasm(tbody[pos:pos + 16], image_base + T[1] + pos))
        insns.append(ins)
        pos += ins.size
        if ins.mnemonic.startswith("ret") and pos < len(tbody) and tbody[pos] == 0xCC:
            break
        # 无缝邻接形：ret 后直接接下体 55 序言（S1 出口 B 形）
        if ins.mnemonic.startswith("ret") and tbody[pos] == 0x55 and ins.bytes[-1] in (0xC3,):
            break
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

# ============ S1 FUN_6f351080 容器 append 空槽分配器 ============
out("")
out("== S1 FUN_6f351080 容器 append 空槽分配器全形 SEQ（0x50/37 条·非标序言 56 形·6cc 垫前导＝cc 块起点≠函数起点实测） ==")
ins_s1, sz_s1, pad_s1 = body_full(0x6f351080)
ok((sz_s1, len(ins_s1), pad_s1) == (0x50, 37, 0), "S1 extent=0x50/37 条/垫 0（真尾 0x6f3510cf ret→0x6f3510d0 无缝邻接下体序言＝无缝形垫 0）")
ok(hashlib.sha256(tbody[off(0x6f351080):off(0x6f351080) + 0x50]).hexdigest() ==
   "45fe60017f01441ac773cebb30539b050af2913df92075a76bcbe63e7fa3acf9", "S1 体字节 sha256 45fe6001…acf9（整流机械锚）")
SEQ_S1 = [
    ("push", "esi"), ("mov", "esi, ecx"), ("push", "edi"), ("mov", "edi, dword ptr [esi + 4]"),
    ("inc", "edi"), ("cmp", "edi, dword ptr [esi]"), ("jbe", "0x6f3510b3"),
    ("mov", "ecx, dword ptr [esi + 0xc]"), ("test", "ecx, ecx"), ("jne", "0x6f35109d"),
    ("push", "edi"), ("mov", "ecx, esi"), ("call", "0x6f34d9a0"), ("mov", "ecx, eax"),
    ("xor", "edx, edx"), ("mov", "eax, edi"), ("div", "ecx"), ("test", "edx, edx"),
    ("je", "0x6f3510ab"), ("sub", "ecx, edx"), ("add", "edi, ecx"), ("push", "edi"),
    ("mov", "ecx, esi"), ("call", "0x6f354ba0"), ("mov", "ecx, dword ptr [esi + 4]"),
    ("mov", "eax, dword ptr [esi + 8]"), ("pop", "edi"), ("lea", "eax, [eax + ecx*4]"),
    ("inc", "ecx"), ("mov", "dword ptr [esi + 4], ecx"), ("pop", "esi"), ("test", "eax, eax"),
    ("je", "0x6f3510cd"), ("mov", "dword ptr [eax], 0"), ("ret", ""),
    ("xor", "eax, eax"), ("ret", ""),
]
seq_check(ins_s1, SEQ_S1, "S1 SEQ 37 条 mnemonic/op 全元组逐条对拍（裸 ret 渲染尾空格＝期望写空串口径·capstone ret 无操作数）")
pin(0x6f351080, "56", "S1 非标序言 push esi（无 ebp 帧·薄体形＝cc 回扫失效形态注记实证）")
pin(0x6f351087, "47", "S1 inc edi＝新计数=旧+1")
ok(e8_target(0x6f351096) == 0x6f34d9a0, "S1 步长规整站 0x6f351096→0x6f34d9a0（[esi+0xc]==0 兜底支）")
ok(e8_target(0x6f3510ae) == 0x6f354ba0, "S1 重分配站 0x6f3510ae→0x6f354ba0（批 n 普查站 2 复钉·宿主=本体）")
pin(0x6f3510ba, "8d0488", "S1 新槽址=[数组+旧计数*4]")
pin(0x6f3510c6, "c70000000000", "S1 新槽清零站")
pin(0x6f3510cc, "c3", "S1 出口 A ret（返槽址·裸 ret）")
pin(0x6f3510cd, "33c0", "S1 出口 B xor eax,eax（返 0）")

# ============ S2 FUN_6f3510d0 串句柄带 setter ============
out("")
out("== S2 FUN_6f3510d0 串句柄带 setter 全形 SEQ（0x54/32 条·ret 0x10·Storm!403/507 对＝R199 cb7e0 既有 join 形） ==")
ins_s2, sz_s2, pad_s2 = body_full(0x6f3510d0)
ok((sz_s2, len(ins_s2), pad_s2) == (0x54, 32, 12), "S2 extent=0x54/32 条/垫 8cc（真尾 0x6f351121 ret 0x10→0x6f351124·12cc 垫至 0x6f351130 下体）")
ok(hashlib.sha256(tbody[off(0x6f3510d0):off(0x6f3510d0) + 0x54]).hexdigest() ==
   "401f39fb18f6b495e258659abffbde30f5cf35c10778cbf332b8ea62139e016a", "S2 体字节 sha256 401f39fb…016a（整流机械锚）")
SEQ_S2 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"), ("mov", "esi, dword ptr [ebp + 8]"),
    ("push", "edi"), ("push", "dword ptr [ebp + 0x14]"), ("push", "dword ptr [ebp + 0x10]"),
    ("push", "esi"), ("call", "0x6f350850"), ("mov", "edi, eax"),
    ("mov", "dword ptr [edi + 8], esi"), ("mov", "eax, dword ptr [edi + 0x1c]"),
    ("mov", "esi, dword ptr [ebp + 0xc]"), ("cmp", "eax, esi"), ("je", "0x6f35111c"),
    ("test", "eax, eax"), ("je", "0x6f351109"), ("push", "0"), ("push", "0xad7"),
    ("push", "0x6f9518fc"), ("push", "eax"), ("call", "0x6f1205ce"), ("push", "0xad8"),
    ("push", "0x6f9518fc"), ("push", "esi"), ("call", "0x6f120688"),
    ("mov", "dword ptr [edi + 0x1c], eax"), ("mov", "eax, edi"), ("pop", "edi"), ("pop", "esi"),
    ("pop", "ebp"), ("ret", "0x10"),
]
seq_check(ins_s2, SEQ_S2, "S2 SEQ 32 条 mnemonic/op 全元组逐条对拍")
ok(e8_target(0x6f3510df) == 0x6f350850, "S2 记录分配站 0x6f3510df→0x6f350850（E8 恰 2 站宿主之一）")
pin(0x6f3510e6, "897708", "S2 [记录+8]=名（esi=[ebp+8] 直传形）")
pin(0x6f3510f9, "68d70a0000", "S2 push 0xad7＝Storm!403 释放句柄参（R199 cb7e0 Storm 对 join·stpl.h 0x6f9518fc 同对）")
pin(0x6f351104, "e8c5f4dcff", "S2 call 0x6f1205ce 站字节（释放）")
pin(0x6f351114, "e86ff5dcff", "S2 call 0x6f120688 站字节（Storm!507 复制·push 0xad8）")
pin(0x6f351121, "c21000", "S2 ret 0x10（4 栈参）")

# ============ S3 FUN_6f351130 串句柄查名 setter 变体 ============
out("")
out("== S3 FUN_6f351130 串句柄查名 setter 变体全形 SEQ（0x5F/38 条·Storm!694 查名前站＋同构 Storm 对） ==")
ins_s3, sz_s3, pad_s3 = body_full(0x6f351130)
ok((sz_s3, len(ins_s3), pad_s3) == (0x5F, 38, 1), "S3 extent=0x5F/38 条/垫 3cc（真尾 0x6f35118c ret 0xc→0x6f35118f·1cc 垫后 0x6f351190 下体·本刀新钉＝cc 伪块 0x6f351126 真宿主判定）")
ok(hashlib.sha256(tbody[off(0x6f351130):off(0x6f351130) + 0x5F]).hexdigest() ==
   "c92d9cc6f78bfa671ab99a079aac154493d2b711e6dc7e0026245c97a0965def", "S3 体字节 sha256 c92d9cc6…65def（整流机械锚）")
SEQ_S3 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("push", "ebx"), ("mov", "ebx, dword ptr [ebp + 8]"),
    ("push", "esi"), ("push", "edi"), ("push", "ebx"), ("mov", "edi, ecx"),
    ("call", "0x6f120694"), ("push", "dword ptr [ebp + 0x10]"), ("mov", "esi, eax"),
    ("mov", "ecx, edi"), ("push", "dword ptr [ebp + 0xc]"), ("push", "esi"),
    ("call", "0x6f350850"), ("mov", "edi, eax"), ("mov", "dword ptr [edi + 8], esi"),
    ("mov", "eax, dword ptr [edi + 0x1c]"), ("cmp", "eax, ebx"), ("je", "0x6f351186"),
    ("test", "eax, eax"), ("je", "0x6f351173"), ("push", "0"), ("push", "0xad7"),
    ("push", "0x6f9518fc"), ("push", "eax"), ("call", "0x6f1205ce"), ("push", "0xad8"),
    ("push", "0x6f9518fc"), ("push", "ebx"), ("call", "0x6f120688"),
    ("mov", "dword ptr [edi + 0x1c], eax"), ("mov", "eax, edi"), ("pop", "edi"), ("pop", "esi"),
    ("pop", "ebx"), ("pop", "ebp"), ("ret", "0xc"),
]
seq_check(ins_s3, SEQ_S3, "S3 SEQ 38 条 mnemonic/op 全元组逐条对拍")
ok(e8_target(0x6f35113c) == 0x6f120694, "S3 Storm!694 查名前站 0x6f35113c→0x6f120694（push ebx=名·与 S2 直传形异构定谳）")
ok(e8_target(0x6f35114c) == 0x6f350850, "S3 记录分配站 0x6f35114c→0x6f350850（350850 E8 恰 2 站宿主之二）")
out("S3 体字节 sha256: %s" % hashlib.sha256(tbody[off(0x6f351130):off(0x6f351130) + 0x5F]).hexdigest())

# ============ S4 FUN_6f355690 容器 reserve ============
out("")
out("== S4 FUN_6f355690 容器 reserve 全形 SEQ（0x44/32 条·ret 8·arg2 旗门） ==")
ins_s4, sz_s4, pad_s4 = body_full(0x6f355690)
ok((sz_s4, len(ins_s4), pad_s4) == (0x44, 32, 12), "S4 extent=0x44/32 条/垫 10cc（真尾 0x6f3556d1 ret 8→0x6f3556d4·块 0x6f355686 真体起＝10cc 垫前导）")
ok(hashlib.sha256(tbody[off(0x6f355690):off(0x6f355690) + 0x44]).hexdigest() ==
   "fa3856bd56985701255e0e49aea9f4c520b519b50b6a5e4f692756c2a7f7ad7a", "S4 体字节 sha256 fa3856bd…d7a（整流机械锚）")
SEQ_S4 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"), ("mov", "esi, dword ptr [ebp + 8]"),
    ("push", "edi"), ("mov", "edi, ecx"), ("add", "esi, dword ptr [edi + 4]"),
    ("cmp", "esi, dword ptr [edi]"), ("jbe", "0x6f3556ce"), ("cmp", "dword ptr [ebp + 0xc], 0"),
    ("je", "0x6f3556c6"), ("mov", "ecx, dword ptr [edi + 0xc]"), ("test", "ecx, ecx"),
    ("jne", "0x6f3556b8"), ("push", "esi"), ("mov", "ecx, edi"), ("call", "0x6f34d9a0"),
    ("mov", "ecx, eax"), ("xor", "edx, edx"), ("mov", "eax, esi"), ("div", "ecx"),
    ("test", "edx, edx"), ("je", "0x6f3556c6"), ("sub", "ecx, edx"), ("add", "esi, ecx"),
    ("push", "esi"), ("mov", "ecx, edi"), ("call", "0x6f354ba0"), ("pop", "edi"),
    ("pop", "esi"), ("pop", "ebp"), ("ret", "8"),
]
seq_check(ins_s4, SEQ_S4, "S4 SEQ 32 条 mnemonic/op 全元组逐条对拍")
ok(e8_target(0x6f3556b1) == 0x6f34d9a0, "S4 步长规整站 0x6f3556b1→0x6f34d9a0")
ok(e8_target(0x6f3556c9) == 0x6f354ba0, "S4 重分配站 0x6f3556c9→0x6f354ba0（批 n 普查站 4 复钉·宿主=本体）")
pin(0x6f3556a1, "837d0c00", "S4 cmp [ebp+0xc],0＝arg2 旗门（0→跳过重分配＝reserve 语义形）")

# ============ S5 FUN_6f34d9a0 步长规整器 ============
out("")
out("== S5 FUN_6f34d9a0 步长规整器全形 SEQ（0x39/21 条·双出口 ret 4·[ecx+0xc]=0x40 上限钳写站＝3560d0 读侧对合·R479 沿留②部分收敛） ==")
ins_s5, sz_s5, pad_s5 = body_full(0x6f34d9a0)
ok((sz_s5, len(ins_s5), pad_s5) == (0x39, 21, 7), "S5 extent=0x39/21 条/垫 7cc（真尾 0x6f34d9d6 ret 4→0x6f34d9d9·本刀新钉）")
ok(hashlib.sha256(tbody[off(0x6f34d9a0):off(0x6f34d9a0) + 0x39]).hexdigest() ==
   "c952debb0f6edf118d7168ade2e6b5b606aa499ce2506cfa8b654d0ae8d9431e", "S5 体字节 sha256 c952debb…9431e（整流机械锚）")
SEQ_S5 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("mov", "eax, dword ptr [ebp + 8]"),
    ("cmp", "eax, 0x40"), ("jae", "0x6f34d9c9"), ("lea", "ecx, [eax - 1]"),
    ("and", "ecx, eax"), ("je", "0x6f34d9bb"), ("mov", "eax, ecx"),
    ("lea", "ecx, [eax - 1]"), ("and", "ecx, eax"), ("jne", "0x6f34d9b2"),
    ("mov", "ecx, 1"), ("cmp", "eax, ecx"), ("cmovb", "eax, ecx"), ("pop", "ebp"),
    ("ret", "4"), ("mov", "dword ptr [ecx + 0xc], 0x40"), ("mov", "eax, 0x40"),
    ("pop", "ebp"), ("ret", "4"),
]
seq_check(ins_s5, SEQ_S5, "S5 SEQ 21 条 mnemonic/op 全元组逐条对拍")
pin(0x6f34d9a6, "83f840", "S5 cmp arg,0x40＝上限门")
pin(0x6f34d9c2, "0f42c1", "S5 cmovb eax,1＝<1 钳 1（pow2 下限）")
pin(0x6f34d9c9, "c7410c40000000", "S5 [ecx+0xc]=0x40＝步长槽上限钳写站（ecx=this·arg≥0x40 支＝3560d0 读侧 [esi+0xc] 写侧机器对合）")
out("S5 体字节 sha256: %s" % hashlib.sha256(tbody[off(0x6f34d9a0):off(0x6f34d9a0) + 0x39]).hexdigest())

# ============ S6 FUN_6f350850 哈希桶查找＋MRU 链 extent 复钉＋SEQ ============
out("")
out("== S6 FUN_6f350850 哈希桶查找＋MRU 链摘插全形 SEQ（0x9C/64 条·vt+4 虚调站·摘插段与批 n FUN_6f0bd630 同形） ==")
ins_s6, sz_s6, pad_s6 = body_full(0x6f350850)
ok((sz_s6, len(ins_s6), pad_s6) == (0x9C, 64, 4), "S6 extent=0x9C/64 条/垫 4cc（真尾 0x6f3508e9 ret 0xc→0x6f3508ec·本刀新钉）")
SEQ_S6 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("push", "ebx"), ("push", "esi"),
    ("mov", "esi, ecx"), ("push", "edi"), ("cmp", "dword ptr [esi + 0x24], -1"),
    ("jne", "0x6f350863"), ("call", "0x6f3505c0"), ("mov", "ebx, dword ptr [ebp + 8]"),
    ("mov", "ecx, esi"), ("mov", "edi, ebx"), ("and", "edi, dword ptr [esi + 0x24]"),
    ("push", "edi"), ("call", "0x6f350fe0"), ("test", "eax, eax"), ("je", "0x6f35087c"),
    ("mov", "edi, ebx"), ("and", "edi, dword ptr [esi + 0x24]"),
    ("mov", "eax, dword ptr [esi + 0x1c]"), ("lea", "ecx, [edi + edi*2]"),
    ("push", "dword ptr [ebp + 0x10]"), ("mov", "edx, dword ptr [esi]"),
    ("push", "dword ptr [ebp + 0xc]"), ("lea", "eax, [eax + ecx*4]"), ("mov", "ecx, esi"),
    ("push", "eax"), ("call", "dword ptr [edx + 4]"), ("mov", "ebx, eax"),
    ("test", "ebx, ebx"), ("je", "0x6f3508a0"), ("mov", "edx, dword ptr [esi + 4]"),
    ("add", "edx, ebx"), ("jmp", "0x6f3508a3"), ("lea", "edx, [esi + 8]"),
    ("mov", "edi, dword ptr [edx]"), ("test", "edi, edi"), ("je", "0x6f3508d2"),
    ("mov", "ecx, dword ptr [edx + 4]"), ("test", "ecx, ecx"), ("jg", "0x6f3508b4"),
    ("not", "ecx"), ("jmp", "0x6f3508bb"), ("mov", "eax, edx"),
    ("sub", "eax, dword ptr [edi + 4]"), ("add", "ecx, eax"),
    ("mov", "dword ptr [ecx], edi"), ("mov", "ecx, dword ptr [edx]"),
    ("mov", "eax, dword ptr [edx + 4]"), ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [edx], 0"), ("mov", "dword ptr [edx + 4], 0"),
    ("mov", "ecx, dword ptr [esi + 8]"), ("mov", "dword ptr [edx], ecx"), ("pop", "edi"),
    ("mov", "eax, dword ptr [ecx + 4]"), ("mov", "dword ptr [edx + 4], eax"),
    ("mov", "eax, ebx"), ("mov", "dword ptr [ecx + 4], ebx"),
    ("mov", "dword ptr [esi + 8], edx"), ("pop", "esi"), ("pop", "ebx"), ("pop", "ebp"),
    ("ret", "0xc"),
]
seq_check(ins_s6, SEQ_S6, "S6 SEQ 64 条 mnemonic/op 全元组逐条对拍")
ok(e8_target(0x6f35085e) == 0x6f3505c0, "S6 惰建掩码站 0x6f35085e→0x6f3505c0（[+0x24]==-1 门）")
ok(e8_target(0x6f35086e) == 0x6f350fe0, "S6 桶头取站 0x6f35086e→0x6f350fe0（arg1&掩码 桶 idx）")
pin(0x6f350890, "ff5204", "S6 call [edx+4]＝vt+4 虚调站（(桶,arg2,arg3)·哈希查找分发）")
pin(0x6f3508c5, "c70200000000", "S6 MRU 摘插段自环清站（与批 n FUN_6f0bd630 摘除段同形机器坐实）")
pin(0x6f3508e3, "895608", "S6 [esi+8]=edx＝链头=节点尾站（MRU 备忘录重排）")

# ============ S7 caller/数据三通道普查 ============
out("")
out("== S7 caller E8/E9＋数据 dword 三通道普查＝三体死码候选闭＋两 callee 站全录 ==")
blocks = []
_i = 0; _n = len(tbody); _start = 0; _run = 0
for _idx in range(_n):
    if tbody[_idx] == 0xCC:
        _run += 1
        if _run == 2:
            blocks.append((_start, _idx - 1))
            _start = _idx + 1
    else:
        _run = 0
blocks.append((_start, _n))
targets = {0x6f351080: "351080", 0x6f3510d0: "3510d0", 0x6f355690: "355690",
           0x6f350850: "350850", 0x6f34d9a0: "34d9a0"}
e8_sites = {t: [] for t in targets}
e9_sites = {t: [] for t in targets}
for (bs, be) in blocks:
    seg = tbody[bs:be]
    va0 = image_base + T[1] + bs
    j = 0
    while j < len(seg) - 4:
        if seg[j] == 0xE8:
            rel = struct.unpack("<i", seg[j+1:j+5])[0]
            tgt = va0 + j + 5 + rel
            if tgt in targets:
                e8_sites[tgt].append(va0 + j)
            j += 5
        elif seg[j] == 0xE9:
            rel = struct.unpack("<i", seg[j+1:j+5])[0]
            tgt = va0 + j + 5 + rel
            if tgt in targets:
                e9_sites[tgt].append(va0 + j)
            j += 1
        else:
            j += 1
ok(not e8_sites[0x6f351080] and not e9_sites[0x6f351080], "S7 351080 E8 直调零＋E9 尾跳零")
ok(not e8_sites[0x6f3510d0] and not e9_sites[0x6f3510d0], "S7 3510d0 E8 直调零＋E9 尾跳零")
ok(not e8_sites[0x6f355690] and not e9_sites[0x6f355690], "S7 355690 E8 直调零＋E9 尾跳零")
dword_hits = []
for nm, va, vsz, ro, rsz in secs:
    body = rd(ro, rsz)
    for t in (0x6f351080, 0x6f3510d0, 0x6f355690):
        needle = struct.pack("<I", t)
        pos = 0
        while True:
            i2 = body.find(needle, pos)
            if i2 < 0:
                break
            dword_hits.append(t)
            pos = i2 + 1
ok(not dword_hits, "S7 三体数据 dword 全节扫描零＝零 vtable/表挂载")
out("S7 死码候选登记＝FUN_6f351080/FUN_6f3510d0/FUN_6f355690 三体 E8+E9+dword 三通道全零（带界·运行期判别归他机沿留·先例 R199 cb7e0 形）＝354ba0 站 0x6f3510ae/0x6f3556c9 两宿主本身零引用＝容器原语死码带形态登记")
s34 = sorted(e8_sites[0x6f34d9a0])
ok(s34 == [0x6f351096, 0x6f3556b1, 0x6f3560ee], "S7 34d9a0 E8 恰 3 站全录 %s" % [hex(s) for s in s34])
ok(0x6f351080 <= 0x6f351096 < 0x6f3510d0 and 0x6f355690 <= 0x6f3556b1 < 0x6f3556d4 and 0x6f3560d0 <= 0x6f3560ee < 0x6f356163,
   "S7 三站宿主区间包含 {0x6f351096∈S1 extent/0x6f3556b1∈S4 extent/0x6f3560ee∈批 n② FUN_6f3560d0 [0x6f3560d0,0x6f356163)}")
s50 = sorted(e8_sites[0x6f350850])
ok(s50 == [0x6f3510df, 0x6f35114c], "S7 350850 E8 恰 2 站 {0x6f3510df∈S2 extent/0x6f35114c∈S3 extent}")
ok(0x6f3510d0 <= 0x6f3510df < 0x6f351124 and 0x6f351130 <= 0x6f35114c < 0x6f35118f, "S7 350850 两站区间包含复钉")

out("")
out("断言 %d/%d PASS" % (npass, npass))
out("")
out("关键锚：R479 沿留①就此闭合＝FUN_6f351080〔真体起 0x6f351080＝cc 块 0x6f35107a 起点≠函数起点实测·非标序言 56 形·容器 append 空槽分配器（计数+1→容量门→34d9a0 步长规整→div 对齐→call 0x6f354ba0→新槽=[数组+旧计数*4] 清零→返槽址/0 双出口）·354ba0 站 0x6f3510ae 宿主〕＋FUN_6f355690〔真体起 0x6f355690＝块 0x6f355686 起点≠函数起点·容器 reserve（ret 8·arg2 旗门≠0 才重分配）·354ba0 站 0x6f3556c9 宿主〕＝两宿主 own-body 全形＋同块邻体一次铺满＝FUN_6f3510d0 串句柄带 setter（ret 0x10·Storm!403(0x6f9518fc/0xad7)释放+Storm!507(/0xad8)复制＝R199 cb7e0 既有 join 形）＋FUN_6f351130 串句柄查名 setter 变体（Storm!694 0x6f120694 查名前站＋同构 Storm 对＝S2 异构对·350850 双站宿主之二）；R479 沿留②部分收敛＝FUN_6f34d9a0 步长规整器 extent 新钉＋全形（arg≤0x40 xor 环降 pow2·cmovb 钳 1／arg≥0x40→**[ecx+0xc]=0x40 步长槽上限钳写站**＝批 n② 3560d0 读侧 [esi+0xc] 写侧机器对合·E8 恰 3 站全录 {S1/S4/批 n②}）＋FUN_6f350850 哈希桶查找＋MRU 链摘插 extent 复钉＋全形（[+0x24]==-1→3505c0 惰建掩码·350fe0 桶头·vt+4 虚调站·摘插段与批 n FUN_6f0bd630 同形机器坐实·E8 恰 2 站 {S2/S3}）＝死码候选登记＝FUN_6f351080/3510d0/355690 三体 E8+E9+dword 三通道全零（354ba0 站两宿主本身零引用·容器原语死码带形态·带界·运行期判别归他机沿留·先例 R199 cb7e0 形）＝业务名余面（0x6f120694 Storm!694/0x6f3505c0 惰建掩码/0x6f350fe0 桶头取/0x6f120688 Storm!507/0x6f1205ce Storm!403）＝UNPROVEN 保持（机器读数全钉·归按需域窗）。")
out("本刀＝MENU-SCRIPT2-EV 续棒一（menu 台账 R480·批 q）·批号顺延 p→q·基点 ad15bd01（TEAMHDR-SHADOW-W 文档笔＋RENDER-SDBHOST3-EV R203 两笔与本窗三共享档零交集）。")

digest = hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()
out("")
out("summary sha256: %s" % digest)
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write("\n".join(lines) + "\n")
print("SUMMARY WRITTEN: %s (%d bytes)" % (SUMMARY, os.path.getsize(SUMMARY)))
