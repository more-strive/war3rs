#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246n_scriptprims_ev.py v1 — E-0246 增补批 n：R476 沿留①「ScriptDialog/TimerDialog 显示链底层原语」残面闭合（MENU-SCRIPT2-EV 2026-12-18）
#   四件＝FUN_6f354ba0 容器重分配 / FUN_6f3560d0 计数调整（收缩）体 / FUN_6f051310 RCString::assign / FUN_6f0bd630 CFrame 失效环插环体
#   ＋FUN_6f356ac0＝查库命中即闭（e0209 C3 体级 298B/27 块＋e0213 ⑥头段补全在档·本刀不重取）
#   五件清单来自 e0246 批 l 沿留「本刀 extent 已钉 0x58B/0xcbB/0x93B/0x12aB/未钉·语义名沿留按需」。
#   零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
# 面：
#   S0 基线：Game.dll sha256 e04d1716…0c3a（e0246 开工段）
#   S1 FUN_6f354ba0 全形 SEQ（0xCB/82 条/尾垫 5cc·批 l『0xcbB』复钉）＝TRefCnt 容器 realloc 三原语
#      {0x6f12062e realloc 失败→0x6f120628 alloc fallback→尾 0x6f1205ce free 旧块·tag 0x6fb8d5ac×4 站}＋
#      收缩环（新<旧：decref→零→vt+0 析构）＋拷贝环（min(cmovb)·新 acquire inc[+4]/旧 decref 析构双臂）＋[ebx]=esi 容量写
#   S2 FUN_6f3560d0 全形 SEQ（0x93/67 条/真尾 0x6f356163·批 l『0x93B』复钉＝真界对合·首截 0x65/47 条＝出口 A 早退假界注记）
#      ＝计数调整双出口：增长支（容量门→步长 [esi+0xc]（0→0x6f34d9a0 查询）→div round-up 对齐→call 0x6f354ba0 重分配→
#      清零环 [数组+i*4]=0 for i∈[count,new)）／收缩支（decref→零→vt+0 析构环）·双出口 ret 4
#   S3 FUN_6f051310 RCString::assign 全形 SEQ（0x58/37 条/双出口 ret 4·批 l『0x58B』复钉）
#      ＝e0085 活档字节锚逐字复钉（序言/释旧链/ret 4）＋e0255 STRSET 语义站复钉（param=0→inc [0x6fb59850]＋[esi+8]=哨兵
#      0x6fb5984c 直写；param≠0→call 0x6f051620→call 0x6f0510b0 intern→inc [edi+4] 计数++→释旧→[esi+8]=edi）
#   S4 FUN_6f0bd630 CFrame 失效环插环体 extent 新钉＋全形 SEQ（0x75/44 条/尾垫 11cc·真尾 0x6f0bd6a5）
#      ＝e0140 语义锚机器复钉（param≠0→vt+4 求值编排（槽1）非 0→惰性跳过 ret；esi≠0→edx=[0x6fb66418]+esi 变基／
#      esi==0→edx=0x6fb6641c 环头直形；摘除段（前驱修复 not/jg 双支）＋头插段（环头=新节点 [0x6fb6641c]=edx 尾站））
#   S5 caller/数据双通道普查：
#      3560d0 E8 恰 1 站 0x6f35553c∈FUN_6f3553e0 [0x6f3553e0,0x6f355617) 区间包含（批 l④ join）
#      354ba0 E8 恰 4 站 {0x6f34d1e5∈FUN_6f34d020 [0x6f34d020,0x6f34d222)（批 l③ join）/0x6f35610a∈FUN_6f3560d0 本刀 S2
#        上下游闭链/0x6f3510ae·0x6f3556c9 宿主候选=cc 块起点 0x6f35107a·0x6f355686（own-body 沿留按需·无缝邻接盲区声明）}
#      0bd630 E8 恰 95 站（e0140『callers 全景 50+』粗估→精确 95 勘正候选登记）＋既档 join 区间包含
#        {0x6f3555fe∈FUN_6f3553e0（批 l④ 布局原语调用站）/0x6f0a93c2∈[0x6f0a9390,0x6f0a93d6)（e0169 沿留④ 70B extent）/
#         0x6f0bd44a∈cc 块 0x6f0bd30b＝FUN_6f0bd310（e0140 布局族 join·cc 块口径）/0x6f0bd7b2∈块 0x6f0bd749/
#         0x6f0bd888∈块 0x6f0bd82e/0x6f0bd909∈块 0x6f0bd896＝布局族 7e0/8a0/960 带}
#      051310 E8 恰 478 站（RCString::assign 高频面·全表在摘要·e0255 七串名 token 二级体同形 join 不逐站钉）
#      四件数据 dword 全节扫描（.text/.data/.rdata 全节）零命中＝零 vtable/表挂载＝纯 E8 直调面（负结论双通道闭）
# 输出: evidence/summaries/e246n-scriptprims.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246n-scriptprims.txt")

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

def body_full(entry):
    """probe_e0250e_bodies 规则＋双出口修正：线性解码越过早退出口（jcc 前向站），真界=最后一条 ret n＋尾随 cc 垫。"""
    o = off(entry)
    pos = o
    insns = []
    while True:
        ins = next(md.disasm(tbody[pos:pos + 16], image_base + T[1] + pos))
        insns.append(ins)
        pos += ins.size
        # 真界判定：ret 且其后随字节为 cc 垫/下一序言边界（本刀四件真尾后均接 cc 或垫）
        if ins.mnemonic.startswith("ret") and pos < len(tbody) and tbody[pos] == 0xCC:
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

# ============ S1 FUN_6f354ba0 容器重分配全形 ============
out("")
out("== S1 FUN_6f354ba0 容器重分配全形 SEQ（0xCB/82 条·批 l『0xcbB』复钉）＝TRefCnt 容器 realloc 三原语 {62e/628/5ce}＋tag 0x6fb8d5ac×4 ＋收缩环＋min 拷贝环 ==")
ins_s1, sz_s1, pad_s1 = body_full(0x6f354BA0)
ok((sz_s1, len(ins_s1), pad_s1) == (0xCB, 82, 5), "S1 extent=0xCB/82 条/尾垫 5cc（真尾 0x6f354c68 ret 4→0x6f354c6b·批 l『0xcbB』真界复钉）")
ok(hashlib.sha256(tbody[off(0x6f354BA0):off(0x6f354BA0) + 0xCB]).hexdigest() ==
   "e0ec524ddc27ef72cc640696b3a76c7f0d40b0d808b1cfa9edbf3f81298573c3", "S1 体字节 sha256 e0ec524d…573c3（整流机械锚）")
SEQ_S1 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("mov", "eax, dword ptr [ebp + 8]"), ("push", "ebx"),
    ("mov", "ebx, ecx"), ("push", "esi"), ("push", "edi"), ("mov", "esi, eax"),
    ("mov", "edi, dword ptr [ebx + 8]"), ("cmp", "eax, dword ptr [ebx + 4]"), ("jae", "0x6f354bcb"),
    ("mov", "ecx, dword ptr [edi + esi*4]"), ("test", "ecx, ecx"), ("je", "0x6f354bc5"),
    ("dec", "dword ptr [ecx + 4]"), ("jne", "0x6f354bc5"), ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"), ("inc", "esi"), ("cmp", "esi, dword ptr [ebx + 4]"), ("jb", "0x6f354bb5"),
    ("mov", "esi, dword ptr [ebp + 8]"), ("push", "0x10"), ("push", "-2"),
    ("push", "0x6fb8d5ac"), ("lea", "eax, [esi*4]"), ("mov", "dword ptr [ebx], esi"), ("push", "eax"),
    ("push", "edi"), ("call", "0x6f12062e"), ("mov", "dword ptr [ebx + 8], eax"), ("test", "eax, eax"),
    ("jne", "0x6f354c64"), ("push", "eax"), ("push", "-2"), ("push", "0x6fb8d5ac"),
    ("lea", "eax, [esi*4]"), ("push", "eax"), ("call", "0x6f120628"), ("mov", "dword ptr [ebx + 8], eax"),
    ("test", "edi, edi"), ("je", "0x6f354c64"), ("mov", "eax, dword ptr [ebx + 4]"),
    ("cmp", "esi, eax"), ("cmovb", "eax, esi"), ("xor", "esi, esi"), ("mov", "dword ptr [ebp + 8], eax"),
    ("test", "eax, eax"), ("je", "0x6f354c55"), ("jmp", "0x6f354c20"), ("lea", "ecx, [ecx]"),
    ("mov", "edx, dword ptr [ebx + 8]"), ("lea", "ecx, [esi*4]"), ("add", "edx, ecx"), ("je", "0x6f354c3d"),
    ("mov", "eax, dword ptr [ecx + edi]"), ("mov", "dword ptr [edx], eax"), ("test", "eax, eax"),
    ("je", "0x6f354c3a"), ("inc", "dword ptr [eax + 4]"), ("mov", "eax, dword ptr [ebp + 8]"),
    ("mov", "ecx, dword ptr [ecx + edi]"), ("test", "ecx, ecx"), ("je", "0x6f354c50"),
    ("dec", "dword ptr [ecx + 4]"), ("jne", "0x6f354c50"), ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"), ("mov", "eax, dword ptr [ebp + 8]"), ("inc", "esi"),
    ("cmp", "esi, eax"), ("jb", "0x6f354c20"), ("push", "0"), ("push", "-2"),
    ("push", "0x6fb8d5ac"), ("push", "edi"), ("call", "0x6f1205ce"), ("pop", "edi"), ("pop", "esi"),
    ("pop", "ebx"), ("pop", "ebp"), ("ret", "4"),
]
got_s1 = [(i.mnemonic, i.op_str) for i in ins_s1]
bad = [(k, g, e) for k, (g, e) in enumerate(zip(got_s1, SEQ_S1)) if g != e]
ok(not bad and len(got_s1) == len(SEQ_S1), "S1 SEQ 82 条 mnemonic/op 全元组逐条对拍（机器解码照实抄）" + (" 差异:%r" % bad[:4] if bad else ""))
pin(0x6f354ba0, "558bec", "S1 序言（this=ecx=ebx 容器 {+0 容量,+4 计数,+8 数组}·arg=[ebp+8]=新容量）")
pin(0x6f354bad, "8b7b08", "S1 mov edi,[ebx+8]＝旧数组基载")
pin(0x6f354bb0, "3b4304", "S1 cmp 新容量,[ebx+4]（jae 0x6f354bcb＝仅新<旧走收缩环）")
pin(0x6f354bbc, "ff4904", "S1 收缩环 dec [ecx+4]→零→call [eax]＝vt+0 析构（TRefCnt 释放臂）")
pin(0x6f354bce, "6a10", "S1 push 0x10（对齐/flags 参）")
pin(0x6f354bd0, "6afe", "S1 push -2")
pin(0x6f354bd2, "68acd5b86f", "S1 push 0x6fb8d5ac＝内存标签④站之一")
pin(0x6f354bde, "8933", "S1 mov [ebx],esi＝容量写回新值（重分配前）")
ok(e8_target(0x6f354be2) == 0x6f12062e, "S1 realloc 站 0x6f354be2→0x6f12062e（push {edi=旧数组, esi*4=新字节数, tag, -2, 0x10}）")
ok(e8_target(0x6f354bfe) == 0x6f120628, "S1 fallback 分配站 0x6f354bfe→0x6f120628（realloc 失败 eax==0 支·push {esi*4, tag, -2, 0}）")
ok(e8_target(0x6f354c5f) == 0x6f1205ce, "S1 旧块释放站 0x6f354c5f→0x6f1205ce（push {edi=旧数组, tag, -2, 0}）")
pin(0x6f354c0f, "0f42c6", "S1 cmovb eax,esi＝min(新容量, 旧计数)（拷贝环上界）")
pin(0x6f354c37, "ff4004", "S1 拷贝环 acquire inc [eax+4]（新数组项引用计数++）")
pin(0x6f354c44, "ff4904", "S1 拷贝环旧项释放 dec [ecx+4]→零→call [eax] 析构")

# ============ S2 FUN_6f3560d0 计数调整（收缩）体全形 ============
out("")
out("== S2 FUN_6f3560d0 计数调整双出口全形 SEQ（0x93/67 条·批 l『0x93B』真界对合·首截 0x65/47 条＝出口 A 早退假界注记） ==")
ins_s2, sz_s2, pad_s2 = body_full(0x6f3560D0)
ok((sz_s2, len(ins_s2)) == (0x93, 67), "S2 extent=0x93/67 条（真尾 0x6f356160 ret 4→0x6f356163·批 l『0x93B』复钉·首截 0x65/47＝出口 A 假界勘正注记）")
ok(hashlib.sha256(tbody[off(0x6f3560D0):off(0x6f3560D0) + 0x93]).hexdigest() ==
   "812440800683dd88e78e5b87e2cdc934ff311f7af277ed44e9dfb405b78c0225", "S2 体字节 sha256 81244080…0225（整流机械锚）")
SEQ_S2 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("push", "ebx"), ("push", "esi"), ("mov", "esi, ecx"),
    ("push", "edi"), ("mov", "edi, dword ptr [ebp + 8]"), ("mov", "eax, dword ptr [esi + 4]"),
    ("cmp", "edi, eax"), ("jbe", "0x6f356135"), ("cmp", "edi, dword ptr [esi]"), ("jbe", "0x6f35610f"),
    ("mov", "ebx, dword ptr [esi + 0xc]"), ("test", "ebx, ebx"), ("jne", "0x6f3560f5"),
    ("push", "edi"), ("call", "0x6f34d9a0"), ("mov", "ebx, eax"), ("xor", "edx, edx"),
    ("mov", "eax, edi"), ("div", "ebx"), ("mov", "ecx, edi"), ("test", "edx, edx"), ("je", "0x6f356107"),
    ("mov", "ecx, ebx"), ("sub", "ecx, edx"), ("add", "ecx, edi"), ("push", "ecx"),
    ("mov", "ecx, esi"), ("call", "0x6f354ba0"), ("mov", "ecx, dword ptr [esi + 4]"),
    ("cmp", "ecx, edi"), ("jae", "0x6f356159"), ("mov", "eax, dword ptr [esi + 8]"),
    ("lea", "eax, [eax + ecx*4]"), ("test", "eax, eax"), ("je", "0x6f356126"),
    ("mov", "dword ptr [eax], 0"), ("inc", "ecx"), ("cmp", "ecx, edi"), ("jb", "0x6f356116"),
    ("mov", "dword ptr [esi + 4], edi"), ("pop", "edi"), ("pop", "esi"), ("pop", "ebx"),
    ("pop", "ebp"), ("ret", "4"), ("jae", "0x6f356159"), ("mov", "ebx, edi"),
    ("lea", "esp, [esp]"), ("mov", "eax, dword ptr [esi + 8]"),
    ("mov", "ecx, dword ptr [eax + ebx*4]"), ("test", "ecx, ecx"), ("je", "0x6f356153"),
    ("dec", "dword ptr [ecx + 4]"), ("jne", "0x6f356153"), ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"), ("inc", "ebx"), ("cmp", "ebx, dword ptr [esi + 4]"),
    ("jb", "0x6f356140"), ("mov", "dword ptr [esi + 4], edi"), ("pop", "edi"), ("pop", "esi"),
    ("pop", "ebx"), ("pop", "ebp"), ("ret", "4"),
]
got_s2 = [(i.mnemonic, i.op_str) for i in ins_s2]
bad = [(k, g, e) for k, (g, e) in enumerate(zip(got_s2, SEQ_S2)) if g != e]
ok(not bad and len(got_s2) == len(SEQ_S2), "S2 SEQ 67 条 mnemonic/op 全元组逐条对拍" + (" 差异:%r" % bad[:4] if bad else ""))
pin(0x6f3560d0, "558bec5356", "S2 序言（ecx=this=esi 容器 {+0 容量,+4 计数,+8 数组,+0xc 步长}·arg=[ebp+8]=edi 新计数）")
pin(0x6f3560e0, "7653", "S2 jbe 0x6f356135＝新≤计数→收缩支（增长域直落）")
pin(0x6f3560e4, "7629", "S2 jbe 0x6f35610f＝新≤容量→跳清零环（免重分配）")
pin(0x6f3560e6, "8b5e0c", "S2 mov ebx,[esi+0xc]＝步长槽载")
ok(e8_target(0x6f3560ee) == 0x6f34d9a0, "S2 步长兜底查询站 0x6f3560ee→0x6f34d9a0（[esi+0xc]==0 时 push 新容量查询）")
pin(0x6f3560f9, "f7f3", "S2 div ebx＝步长对齐取模")
pin(0x6f356101, "8bcb", "S2 round-up-to-multiple（rem≠0→ecx=步长−rem+新·rem==0→直用新）")
ok(e8_target(0x6f35610a) == 0x6f354ba0, "S2 重分配站 0x6f35610a→0x6f354ba0（本刀 S1＝上下游闭链·push 对齐后容量）")
pin(0x6f356120, "c70000000000", "S2 清零环 mov [数组+i*4],0 for i∈[计数,新)（增长域置空槽）")
pin(0x6f356132, "c20400", "S2 出口 A ret 4（增长支尾 0x6f356132）")
pin(0x6f35614a, "ff4904", "S2 收缩环 dec [ecx+4]→零→call [eax]＝vt+0 析构（TRefCnt 释放臂·与 S1 收缩环同形）")
pin(0x6f356160, "c20400", "S2 出口 B ret 4（收缩支尾 0x6f356160＝真尾·其后无缝邻接 0x6f356170 下体〔7×cc 垫〕）")

# ============ S3 FUN_6f051310 RCString::assign 全形 ============
out("")
out("== S3 FUN_6f051310 RCString::assign 全形 SEQ（0x58/37 条/双出口 ret 4·批 l『0x58B』复钉）＝e0085 字节锚逐字复钉＋e0255 STRSET 语义站 ==")
ins_s3, sz_s3, pad_s3 = body_full(0x6f051310)
ok((sz_s3, len(ins_s3)) == (0x58, 37), "S3 extent=0x58/37 条（真尾 0x6f051365 ret 4→0x6f051368·8cc 垫后邻 0x6f051370 下体·批 l『0x58B』复钉）")
ok(hashlib.sha256(tbody[off(0x6f051310):off(0x6f051310) + 0x58]).hexdigest() ==
   "3e853631b85e82c5e05f2025716f25442711cdac34fcdd966d5d23a0b2dc7569", "S3 体字节 sha256 3e853631…7569（整流机械锚）")
SEQ_S3 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"), ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 8]"), ("mov", "esi, ecx"), ("test", "edi, edi"),
    ("jne", "0x6f05133d"), ("inc", "dword ptr [0x6fb59850]"), ("mov", "ecx, dword ptr [esi + 8]"),
    ("test", "ecx, ecx"), ("je", "0x6f051330"), ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 8]"), ("pop", "edi"),
    ("mov", "dword ptr [esi + 8], 0x6fb5984c"), ("pop", "esi"), ("pop", "ebp"), ("ret", "4"),
    ("call", "0x6f051620"), ("push", "edi"), ("mov", "ecx, eax"), ("call", "0x6f0510b0"),
    ("mov", "edi, eax"), ("test", "edi, edi"), ("je", "0x6f051353"), ("inc", "dword ptr [edi + 4]"),
    ("mov", "ecx, dword ptr [esi + 8]"), ("test", "ecx, ecx"), ("je", "0x6f05135f"),
    ("mov", "eax, dword ptr [ecx]"), ("call", "dword ptr [eax + 8]"),
    ("mov", "dword ptr [esi + 8], edi"), ("pop", "edi"), ("pop", "esi"), ("pop", "ebp"), ("ret", "4"),
]
got_s3 = [(i.mnemonic, i.op_str) for i in ins_s3]
bad = [(k, g, e) for k, (g, e) in enumerate(zip(got_s3, SEQ_S3)) if g != e]
ok(not bad and len(got_s3) == len(SEQ_S3), "S3 SEQ 37 条 mnemonic/op 全元组逐条对拍" + (" 差异:%r" % bad[:4] if bad else ""))
pin(0x6f051310, "558bec5657", "S3 序言（E-0085 活档字节锚『prologue 55 8b ec 56 57 8b 7d 08 8b f1』前半复钉）")
pin(0x6f051315, "8b7d088bf1", "S3 序言后半 mov edi,[ebp+8]/mov esi,ecx（E-0085 锚逐字对合）")
pin(0x6f051324, "8b4e0885c974058b01ff5008", "S3 释旧链＝E-0085 活档字节锚逐字复钉（出口 A 支·vt+8 释旧 call）")
pin(0x6f05131e, "ff055098b56f", "S3 inc [0x6fb59850]＝哨兵路径全局计数器（param==0 空串支）")
pin(0x6f051331, "c74608", "S3 [esi+8] 槽写站前缀（E-0255 STRSET 定谳『[this+8]=当前槽指针』复钉）")
ok(rdva(0x6f051334, 4) == struct.pack("<I", 0x6fb5984c), "S3 [esi+8]=0x6fb5984c＝空串哨兵 vftable 直写（E-0255『param=0→空串哨兵 &PTR_vftable_6fb5984c』机器复钉）")
pin(0x6f05133a, "c20400", "S3 出口 A ret 4（E-0085 锚『ret 4』复钉）")
ok(e8_target(0x6f05133d) == 0x6f051620, "S3 call 0x6f051620＝查表/容器站（param≠0 支首站·E-0255 intern 链前站）")
ok(e8_target(0x6f051345) == 0x6f0510b0, "S3 call 0x6f0510b0＝intern 站（E-0255『param≠0→FUN_6f0510b0 intern』机器复钉）")
pin(0x6f051350, "ff4704", "S3 inc [edi+4]＝串节点引用计数++（E-0255『intern+引用计数++』复钉）")
pin(0x6f05135a, "8b01", "S3 释旧链 B 支前缀（与 A 支同形·8b 4e 08 起同 E-0085 锚形）")
pin(0x6f05135f, "897e08", "S3 [esi+8]=edi＝intern 结果写槽")
pin(0x6f051365, "c20400", "S3 出口 B ret 4（真尾 0x6f051365→0x6f051368）")

# ============ S4 FUN_6f0bd630 CFrame 失效环插环体 extent 新钉＋全形 ============
out("")
out("== S4 FUN_6f0bd630 CFrame 失效环插环体 extent 新钉＋全形 SEQ（0x75/44 条/尾垫 11cc·e0140 语义锚机器复钉） ==")
ins_s4, sz_s4, pad_s4 = body_full(0x6f0bd630)
ok((sz_s4, len(ins_s4), pad_s4) == (0x75, 44, 11), "S4 extent=0x75/44 条/尾垫 11cc（真尾 0x6f0bd6a2 ret 4→0x6f0bd6a5·本刀新钉〔批 l 记『未钉』就此闭合〕）")
ok(hashlib.sha256(tbody[off(0x6f0bd630):off(0x6f0bd630) + 0x75]).hexdigest() ==
   "561a41d632cc0d508ee3efa738153ec0a79c5c60feb6bcca7e58ff64b1f0d308", "S4 体字节 sha256 561a41d6…d308（整流机械锚）")
SEQ_S4 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("cmp", "dword ptr [ebp + 8], 0"), ("push", "esi"),
    ("mov", "esi, ecx"), ("je", "0x6f0bd645"), ("mov", "eax, dword ptr [esi]"),
    ("call", "dword ptr [eax + 4]"), ("test", "eax, eax"), ("jne", "0x6f0bd6a0"),
    ("test", "esi, esi"), ("je", "0x6f0bd653"), ("mov", "edx, dword ptr [0x6fb66418]"),
    ("add", "edx, esi"), ("jmp", "0x6f0bd658"), ("mov", "edx, 0x6fb6641c"), ("push", "edi"),
    ("mov", "edi, dword ptr [edx]"), ("test", "edi, edi"), ("je", "0x6f0bd688"),
    ("mov", "ecx, dword ptr [edx + 4]"), ("test", "ecx, ecx"), ("jg", "0x6f0bd66a"),
    ("not", "ecx"), ("jmp", "0x6f0bd671"), ("mov", "eax, edx"), ("sub", "eax, dword ptr [edi + 4]"),
    ("add", "ecx, eax"), ("mov", "dword ptr [ecx], edi"), ("mov", "ecx, dword ptr [edx]"),
    ("mov", "eax, dword ptr [edx + 4]"), ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [edx], 0"), ("mov", "dword ptr [edx + 4], 0"),
    ("mov", "ecx, dword ptr [0x6fb6641c]"), ("mov", "dword ptr [edx], ecx"), ("pop", "edi"),
    ("mov", "eax, dword ptr [ecx + 4]"), ("mov", "dword ptr [edx + 4], eax"),
    ("mov", "dword ptr [ecx + 4], esi"), ("mov", "dword ptr [0x6fb6641c], edx"),
    ("pop", "esi"), ("pop", "ebp"), ("ret", "4"),
]
got_s4 = [(i.mnemonic, i.op_str) for i in ins_s4]
bad = [(k, g, e) for k, (g, e) in enumerate(zip(got_s4, SEQ_S4)) if g != e]
ok(not bad and len(got_s4) == len(SEQ_S4), "S4 SEQ 44 条 mnemonic/op 全元组逐条对拍" + (" 差异:%r" % bad[:4] if bad else ""))
pin(0x6f0bd630, "558bec837d0800", "S4 序言（ecx=this=esi CLayoutFrame·arg=[ebp+8] param）")
pin(0x6f0bd63c, "8b06", "S4 [esi] vt 载＋call [eax+4]＝vt+4 求值编排槽（E-0140『虚调本表槽1』机器复钉）")
pin(0x6f0bd643, "755b", "S4 jne 0x6f0bd6a0＝已有效惰性跳过直 ret（E-0140『惰性求值』复钉）")
pin(0x6f0bd649, "8b151864b66f", "S4 mov edx,[0x6fb66418]＝变基（E-0140『变基 DAT_6fb66418+ecx』机器复钉）")
pin(0x6f0bd653, "ba1c64b66f", "S4 esi==0→edx=0x6fb6641c 环头直形（E-0140『PTR_LOOP_6fb6641c 失效环』复钉）")
pin(0x6f0bd658, "57", "S4 push edi（摘除段头）")
pin(0x6f0bd666, "f7d1", "S4 摘除段 not ecx（[edx+4]≤0 支＝负步长修正）")
pin(0x6f0bd671, "8939", "S4 [ecx]=edi＝前驱.next=旧头（摘除双写之一）")
pin(0x6f0bd67b, "c70200000000", "S4 [edx]=0＝节点自环清（摘除双写之二）")
pin(0x6f0bd688, "8b0d1c64b66f", "S4 头插段 mov ecx,[0x6fb6641c]＝环头载")
pin(0x6f0bd697, "897104", "S4 [旧头+4]=esi＝旧头.prev=新节点")
pin(0x6f0bd69a, "89151c64b66f", "S4 [0x6fb6641c]=edx＝环头=新节点（头插尾站·失效登记完成）")
pin(0x6f0bd6a2, "c20400", "S4 ret 4（真尾 0x6f0bd6a2→0x6f0bd6a5·11cc 垫后邻 0x6f0bd6b0 下一块）")

# ============ S5 caller/数据双通道普查 ============
out("")
out("== S5 caller E8＋数据 dword 双通道普查（cc 块起点=宿主候选口径·无缝邻接盲区声明；既有 extent 在档站做区间包含断言） ==")
# cc 块表（连续>=2 个 0xCC 为界）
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
def block_of(va):
    o = off(va)
    for (s, e2) in blocks:
        if s <= o < e2:
            return image_base + T[1] + s, e2 - s
    return None, 0
targets = {0x6f354ba0: "354ba0", 0x6f3560d0: "3560d0", 0x6f051310: "051310", 0x6f0bd630: "0bd630"}
sites = {t: [] for t in targets}
for (bs, be) in blocks:
    seg = tbody[bs:be]
    va0 = image_base + T[1] + bs
    j = 0
    while j < len(seg) - 4:
        if seg[j] == 0xE8:
            rel = struct.unpack("<i", seg[j+1:j+5])[0]
            tgt = va0 + j + 5 + rel
            if tgt in targets:
                sites[tgt].append(va0 + j)
            j += 5
        else:
            j += 1
ok(sites[0x6f3560d0] == [0x6f35553c], "S5 3560d0 E8 恰 1 站 0x6f35553c")
ok(0x6f3553e0 <= 0x6f35553c < 0x6f355617, "S5 0x6f35553c∈FUN_6f3553e0 [0x6f3553e0,0x6f355617)＝TimerDialogDisplay 隐后端区间包含（批 l④『FUN_6f3560d0 收缩』join 机器坐实）")
s354 = sorted(sites[0x6f354ba0])
ok(s354 == [0x6f34d1e5, 0x6f3510ae, 0x6f3556c9, 0x6f35610a], "S5 354ba0 E8 恰 4 站 %s" % [hex(s) for s in s354])
ok(0x6f34d020 <= 0x6f34d1e5 < 0x6f34d222, "S5 0x6f34d1e5∈FUN_6f34d020 [0x6f34d020,0x6f34d222)＝TimerDialogDisplay 显后端（批 l③『容器追加重分配』join 机器坐实）")
ok(0x6f3560d0 <= 0x6f35610a < 0x6f356163, "S5 0x6f35610a∈FUN_6f3560d0 本刀 extent＝S1↔S2 上下游闭链（3560d0 增长支重分配站）")
b1, l1 = block_of(0x6f3510ae); b2, l2 = block_of(0x6f3556c9)
ok((b1, l1) == (0x6f35107a, 0xAA) and (b2, l2) == (0x6f355686, 0x4e), "S5 354ba0 余两站宿主候选＝cc 块 {0x6f35107a/0xAA, 0x6f355686/0x4e}（cc 块口径·own-body 沿留按需·无缝邻接盲区声明）")
s0bd = sorted(sites[0x6f0bd630])
ok(len(s0bd) == 95, "S5 0bd630 E8 恰 95 站（e0140『callers 全景 50+』粗估→精确 95＝勘正候选登记·机器读数为准）")
ok(0x6f3553e0 <= 0x6f3555fe < 0x6f355617, "S5 0bd630 join：0x6f3555fe∈FUN_6f3553e0 extent＝批 l④『FUN_6f0bd630 布局原语』调用站机器坐实")
ok(0x6f0a9390 <= 0x6f0a93c2 < 0x6f0a93d6, "S5 0bd630 join：0x6f0a93c2∈[0x6f0a9390,0x6f0a93d6)＝e0169 沿留④ 70B『push 1; lea ecx,[this+0xb4]; call 0x6f0bd630』区间包含复钉")
b3, l3 = block_of(0x6f0bd44a); b4, l4 = block_of(0x6f0bd7b2); b5, l5 = block_of(0x6f0bd888); b6, l6 = block_of(0x6f0bd909)
ok((b3, l3) == (0x6f0bd30b, 0x151) and (b4, l4) == (0x6f0bd749, 0x74) and (b5, l5) == (0x6f0bd82e, 0x66) and (b6, l6) == (0x6f0bd896, 0x7f),
   "S5 0bd630 布局族四站 cc 块归属 {0x6f0bd44a→0x6f0bd30b(FUN_6f0bd310 e0140 join)/0x6f0bd7b2→0x6f0bd749/0x6f0bd888→0x6f0bd82e/0x6f0bd909→0x6f0bd896}＝e0140『布局族 0bd310/7e0/8a0/960』带对合（cc 块口径）")
s510 = sites[0x6f051310]
ok(len(s510) == 478, "S5 051310 E8 恰 478 站（RCString::assign 高频面·全表在摘要·e0255 七串名 token 二级体同形 join 不逐站钉）")
ok(min(s510) >= image_base + T[1] and max(s510) < image_base + T[1] + len(tbody), "S5 051310 站域界内（全 .text 界·min/max 合法性）")
# 数据 dword 全节扫描（第二通道）
dword_hits = []
for nm, va, vsz, ro, rsz in secs:
    body = rd(ro, rsz)
    for t in targets:
        needle = struct.pack("<I", t)
        pos = 0
        while True:
            i = body.find(needle, pos)
            if i < 0:
                break
            dword_hits.append((nm, image_base + va + i, t))
            pos = i + 1
ok(not dword_hits, "S5 四件数据 dword 全节扫描零命中＝零 vtable/数据表挂载＝纯 E8 直调面（负结论双通道闭：E8 正向全谱＋dword 全节零）")

out("")
out("断言 %d/%d PASS" % (npass, npass))
out("")
out("关键锚：R476 沿留①五件原语残面就此闭合＝FUN_6f354ba0〔批 l 0xcbB 复钉·TRefCnt 容器 realloc 三原语 {0x6f12062e realloc→0x6f120628 alloc fallback→0x6f1205ce free 旧块·tag 0x6fb8d5ac×4·新<旧收缩环 decref/vt+0 析构·min(cmovb) 拷贝环 acquire/decref 双臂·容量 [ebx]=esi 写回〕＋FUN_6f3560d0〔批 l 0x93B 真界对合·首截 0x65/47 条＝出口 A 早退假界勘正注记·计数调整双出口 ret 4：增长支容量门→步长 [esi+0xc]（0→0x6f34d9a0 兜底）→div round-up→call 0x6f354ba0→清零环／收缩支 decref/vt+0 析构环〕＋FUN_6f051310〔批 l 0x58B 复钉·RCString::assign（E-0061 身份）双出口：param=0→inc [0x6fb59850]＋[esi+8]=哨兵 0x6fb5984c 直写／param≠0→0x6f051620→0x6f0510b0 intern→inc [edi+4] 计数++→释旧→写槽·E-0085 序言/释旧链/ret 4 活档字节锚逐字对合·E-0255 STRSET 语义全站机器坐实〕＋FUN_6f0bd630〔批 l 记『未钉』→本刀新钉 0x75/44 条/尾垫 11cc·CFrame 失效环插环体：vt+4 惰性门（E-0140 槽1 复钉）→esi≠0 变基 [0x6fb66418]+esi／esi==0 环头 0x6fb6641c 直形→摘除段（前驱修复 not/jg 双支+自环清）→头插段（环头=新节点尾站 [0x6fb6641c]=edx）·E-0140 语义定案全锚机器坐实〕＋FUN_6f356ac0＝查库命中即闭（E-0209 C3 体级 298B/27 块＋E-0213 ⑥头段补全在档·本刀零重取）；caller/数据双通道普查＝3560d0 E8 恰 1 站 0x6f35553c∈FUN_6f3553e0（批 l④ join）／354ba0 E8 恰 4 站 {0x6f34d1e5∈FUN_6f34d020（批 l③ join）/0x6f35610a∈3560d0 S1↔S2 上下游闭链/0x6f3510ae·0x6f3556c9 宿主候选 cc 块 {0x6f35107a/0xAA·0x6f355686/0x4e} own-body 沿留按需}／0bd630 E8 恰 95 站（e0140『50+』→精确 95 勘正候选）join {0x6f3555fe∈3553e0/0x6f0a93c2∈e0169 extent/布局族四站 cc 块对合}／051310 E8 恰 478 站；四件数据 dword 全节零＝零 vtable 挂载纯直调面＝业务名余面（0x6f12062e/628/5ce 内存原语族·0x6f34d9a0 步长查询·0x6f051620 查表·0x6fb59850 计数器·0x6fb8d5ac 标签·0x6fb66418/41c 环基）＝UNPROVEN 登记（机器读数全钉·归按需域窗）。")
out("本刀＝MENU-SCRIPT2-EV（menu 台账 R477）·在飞稿避雷＝MENU-DLGBTN-EV 批 m（R472③ 094510 栈参·sess_944e46da idle 候棒）零触碰零收编＝批号避 m 取 n·三共享档互列避雷。")

digest = hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()
out("")
out("summary sha256: %s" % digest)
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write("\n".join(lines) + "\n")
print("SUMMARY WRITTEN: %s (%d bytes)" % (SUMMARY, os.path.getsize(SUMMARY)))
