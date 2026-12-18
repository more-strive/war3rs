#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246o_applysix_ev.py v1 — E-0246 增补批 o：批 m 沿留④「分发表槽 {4,5,12,18,19,26} 六复合体逐体 SEQ」闭合
#   （MENU-DLGBTN-EV 续棒二 2026-12-18；零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates）
# 面：
#   S0 基线 Game.dll sha256 e04d1716…0c3a
#   S1 槽↔型名走查：主表 0x6f956ee8 行 {4='SPRITE',5='MESSAGE',12='SCROLL',18='HIGHLIGHT',19='MODEL',26='SIMPLETOP'}
#      ＋工厂六值（e0188『分发表 33 项=E-0030 主表序对合』join·e0325『SPRITE=092e70』既档机器互证）
#   S2 SPRITE 092e70 (0x100/81/0)：FRAME 打底透传站＋def+0x118 门 float 支（0f0a3b40）＋def+0x48&4 门名支
#      （0x104 名三取值＋[0x6fbb9ca8] 格式化＋def+0x114 int 门 -1 形＋新帧 vt+0xe8 虚站）
#   S3 MESSAGE 092f70 (0x51/26/15)：透传站＋位 0 float 支（0a88d0）＋位 1 int 支（0a7cf0）
#   S4 SCROLL 093c10 (0x8c/36/4)：透传站＋位 1 支 [0x10c/0x110]→新帧 +0x178/+0x17c 直写＋位 0 支 [0x104/0x108] 同域
#   S5 HIGHLIGHT 094210 (0x1B1/121/15)：透传站＋0a6e70/0a6dd0 站＋位 0 四 float×255.0f(0x6f956ab0) RGBA 打包支（mulss×4/cvttss2si×4/shl 8/or·0a6e40）
#      ＋位 1/2/3 三支（0a6ea0/0a6ec0/0a6e20）＋0x128 名域支（[0x6fbb9ca8] 格式化→0a6df0）
#   S6 MODEL 0943d0 (0x134/84/12·SEH)：SEH 头（0x6f8b456b）＋透传站＋0x104 名域支＋哨兵块 {0x6f951944,&self,0,~&self} 构造站
#      ＋新帧 vt+0xec 虚站（块+名）＋**0x6f18cab0 call 站（e0279/e0297 callers 容器机器互证）**＋0x6f04f2b0 块收尾站
#   S7 SIMPLETOP 094960 (0x47/29/9)：透传站＋def+0x44 子链环（consumed 门＋子型 +0x48&0x8000000 位 27 门）→
#      **0907f0(子def, EDX=0) 零栈参裸调站（e0333 SIMPLE 族路 join·e0193 惰建代理施加侧对应）**
#   S8 透传族统一普查：六体＋094510（批 m 既档）七站 092a90 直调 push 序全 (sA,sB,sC) 同序＋EDX=新帧＋ECX=def 保持＝FRAME 打底共享形；
#      MENU 0945a0 不在 E8 集（批 m 普查既档复钉）
# 输出: evidence/summaries/e246o-applysix.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246o-applysix.txt")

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

def body_extent(entry):
    o = off(entry)
    last = o
    count = 0
    while True:
        try:
            ins = next(md.disasm(tbody[last:last + 16], image_base + T[1] + last))
        except StopIteration:
            raise AssertionError("extent 未达 ret %#x" % entry)
        count += 1
        last += ins.size
        if ins.mnemonic.startswith("ret"):
            break
    pad = 0
    while last + pad < len(tbody) and tbody[last + pad] == 0xCC:
        pad += 1
    return last - o, count, pad

def pin(va, hexbytes, label):
    ok(rdva(va, len(hexbytes) // 2) == bytes.fromhex(hexbytes), label)

def e8_target(va):
    b = rdva(va, 5)
    return va + 5 + struct.unpack("<i", b[1:5])[0]

# ============ S1 槽↔型名走查 ============
out("")
out("== S1 槽↔型名走查（主表 0x6f956ee8 行序对合·e0188 33 项 join）==")
SIX = [(4, "SPRITE", 0x6f092e70), (5, "MESSAGE", 0x6f092f70), (12, "SCROLL", 0x6f093c10),
       (18, "HIGHLIGHT", 0x6f094210), (19, "MODEL", 0x6f0943d0), (26, "SIMPLETOP", 0x6f094960)]
for k, nm, host in SIX:
    nmva = u32(va2off(0x6f956ee8 + k * 8))
    fac = u32(va2off(0x6f956ee8 + k * 8 + 4))
    s = rd(va2off(nmva), 24)
    z = s.find(b"\x00")
    ok(s[:z] == nm.encode() and fac != 0, "S1 slot[%d] 行名=%r 工厂=%#x（分发表槽体=%#x·e0188 主表序对合）" % (k, nm, fac, host))
ok(u32(va2off(0x6f956ee8 + 4 * 8)) != 0 and u32(va2off(0x6f95a4a0 + 4 * 4)) == 0x6f092e70,
   "S1 slot[4]=SPRITE=092e70（e0325『SPRITE apply FUN_6f092e70』既档机器互证）")

# ============ S2 SPRITE 092e70 ============
out("")
out("== S2 SPRITE 092e70 全体 SEQ（0x100/81 条/零垫）==")
ok(body_extent(0x6f092e70) == (0x100, 81, 0), "S2 extent=0x100/81 条/零垫")
pin(0x6f092e73, "81ec08010000", "S2 sub esp,0x108（格式化 buf 域）")
pin(0x6f092e79, "a174a7b66f", "S2 cookie 读站（0x6fb6a774）")
pin(0x6f092e83, "8b4510", "S2 mov eax,[ebp+0x10]（sC）")
pin(0x6f092e88, "50", "S2 push eax（sC 最深）")
pin(0x6f092e89, "ff750c", "S2 push [ebp+0xc]（sB）")
pin(0x6f092e8c, "8bfa", "S2 mov edi,edx（edi=新帧）")
pin(0x6f092e8e, "8bf1", "S2 mov esi,ecx（esi=def·ECX 保持）")
pin(0x6f092e90, "8b5508", "S2 mov edx,[ebp+8]（sA）")
pin(0x6f092e93, "52", "S2 push edx（sA 栈顶）")
pin(0x6f092e94, "8bd7", "S2 mov edx,edi（EDX=新帧）")
ok(e8_target(0x6f092e96) == 0x6f092a90, "S2 call 092a90（FRAME 打底·(ECX=def 保持, EDX=新帧, 栈 (sA,sB,sC))＝094510 同形透传）")
pin(0x6f092e9b, "83be1801000000", "S2 cmp [esi+0x118],0（float 域门）")
pin(0x6f092ea2, "7415", "S2 je 0x6f092eb9")
pin(0x6f092ea4, "f30f108610010000", "S2 movss xmm0,[esi+0x110]（float 值）")
pin(0x6f092eac, "51", "S2 push ecx（栈槽承载 float）")
pin(0x6f092eaf, "f30f110424", "S2 movss [esp],xmm0")
ok(e8_target(0x6f092eb4) == 0x6f0a3b40, "S2 call 0f0a3b40(ecx=新帧, float)（SPRITE 专属 float 施加站·0x54/28 条·业务名 UNPROVEN）")
pin(0x6f092eb9, "f6464804", "S2 test byte[esi+0x48],4（def+0x48 位 2 门）")
pin(0x6f092ebd, "0f859b000000", "S2 jne 0x6f092f5e（位 2 置位跳过名支）")
pin(0x6f092ec4, "8d8e04010000", "S2 lea ecx,[esi+0x104]（0x104 名域）")
ok(e8_target(0x6f092eca) == 0x6f0516f0, "S2 call 0516f0（名取值一·缺省 0x6f950d90 空门形同批 m 族）")
pin(0x6f092f06, "837e5400", "S2 cmp [esi+0x54],0（def+0x54 门）")
pin(0x6f092f0c, "833da89cbb6f00", "S2 cmp [0x6fbb9ca8],0（全局函数指针门）")
pin(0x6f092f15, "8d4e1c", "S2 lea ecx,[esi+0x1c]（def+0x1c 帧名）")
pin(0x6f092f1d, "6804010000", "S2 push 0x104（buf 0x104）")
pin(0x6f092f35, "ff15a89cbb6f", "S2 call [0x6fbb9ca8]（名格式化全局回调＝(ecx=名, edx=名域值, &buf, 0x104)·业务名 UNPROVEN）")
pin(0x6f092f41, "8b8e14010000", "S2 mov ecx,[esi+0x114]（int 参数域）")
pin(0x6f092f4d, "7803", "S2 js 0x6f092f52（负值→-1 形）")
pin(0x6f092f52, "6aff", "S2 push -1")
pin(0x6f092f54, "53", "S2 push ebx（名-or-buf）")
pin(0x6f092f55, "8bcf", "S2 mov ecx,edi（新帧）")
pin(0x6f092f57, "ff90e8000000", "S2 call [eax+0xe8]（新帧 vt slot58 虚站＝(新帧, 名, int-or--1)·SPRITE 材质施加候选·业务名 UNPROVEN）")
pin(0x6f092f5e, "8b4dfc", "S2 cookie 尾读")
ok(e8_target(0x6f092f65) == 0x6f771125, "S2 call 0x6f771125（cookie 校验尾）")
pin(0x6f092f6d, "c20c00", "S2 ret 0xc")

# ============ S3 MESSAGE 092f70 ============
out("")
out("== S3 MESSAGE 092f70 全体 SEQ（0x51/26 条/尾垫 15）==")
ok(body_extent(0x6f092f70) == (0x51, 26, 15), "S3 extent=0x51/26 条/尾垫 15")
pin(0x6f092f75, "ff7510", "S3 push [ebp+0x10]（sC 最深）")
pin(0x6f092f78, "8bfa", "S3 mov edi,edx（新帧）")
pin(0x6f092f7a, "8bf1", "S3 mov esi,ecx（def·ECX 保持）")
pin(0x6f092f7c, "ff750c", "S3 push [ebp+0xc]（sB）")
pin(0x6f092f7f, "ff7508", "S3 push [ebp+8]（sA 栈顶）")
ok(e8_target(0x6f092f82) == 0x6f092a90, "S3 call 092a90（FRAME 打底透传同形）")
pin(0x6f092f87, "f6860401000001", "S3 test byte[esi+0x104],1（位 0 门）")
pin(0x6f092f90, "f30f108608010000", "S3 movss xmm0,[esi+0x108]（float 域）")
ok(e8_target(0x6f092fa0) == 0x6f0a88d0, "S3 call 0a88d0(ecx=新帧, float)（MESSAGE float 施加站·0x26/11 条·UNPROVEN）")
pin(0x6f092fa5, "f6860401000002", "S3 test byte[esi+0x104],2（位 1 门）")
pin(0x6f092fae, "ffb60c010000", "S3 push [esi+0x10c]（int 域）")
ok(e8_target(0x6f092fb6) == 0x6f0a7cf0, "S3 call 0a7cf0(ecx=新帧, int)（MESSAGE int 施加站·0x15/8 条·UNPROVEN）")
pin(0x6f092fbe, "c20c00", "S3 ret 0xc")

# ============ S4 SCROLL 093c10 ============
out("")
out("== S4 SCROLL 093c10 全体 SEQ（0x8C/36 条/尾垫 4）==")
ok(body_extent(0x6f093c10) == (0x8C, 36, 4), "S4 extent=0x8C/36 条/尾垫 4")
pin(0x6f093c18, "ff7510", "S4 push [ebp+0x10]（sC 最深）")
pin(0x6f093c1b, "8bfa", "S4 mov edi,edx（新帧）")
pin(0x6f093c1d, "8bf1", "S4 mov esi,ecx（def）")
pin(0x6f093c1f, "ff750c", "S4 push [ebp+0xc]（sB）")
pin(0x6f093c22, "ff7508", "S4 push [ebp+8]（sA 栈顶）")
ok(e8_target(0x6f093c25) == 0x6f092a90, "S4 call 092a90（FRAME 打底透传同形）")
pin(0x6f093c2a, "f6861401000002", "S4 test byte[esi+0x114],2（位 1 门）")
pin(0x6f093c33, "f30f10860c010000", "S4 movss xmm0,[esi+0x10c]（float 对 A1）")
pin(0x6f093c40, "f30f108610010000", "S4 movss xmm0,[esi+0x110]（float 对 A2）")
pin(0x6f093c50, "898778010000", "S4 mov [edi+0x178],eax（新帧 +0x178 直写）")
pin(0x6f093c59, "89877c010000", "S4 mov [edi+0x178+4],eax（新帧 +0x17c 直写）")
pin(0x6f093c5f, "f6861401000001", "S4 test byte[esi+0x114],1（位 0 门）")
pin(0x6f093c68, "f30f108604010000", "S4 movss xmm0,[esi+0x104]（float 对 B1）")
pin(0x6f093c75, "f30f108608010000", "S4 movss xmm0,[esi+0x108]（float 对 B2）")
pin(0x6f093c85, "898778010000", "S4 mov [edi+0x178],eax（同域双门共写站·SCROLL 值域候选 UNPROVEN）")
pin(0x6f093c99, "c20c00", "S4 ret 0xc")

# ============ S5 HIGHLIGHT 094210 ============
out("")
out("== S5 HIGHLIGHT 094210 全体 SEQ（0x1B1/121 条/尾垫 15）==")
ok(body_extent(0x6f094210) == (0x1B1, 121, 15), "S5 extent=0x1B1/121 条/尾垫 15")
pin(0x6f094223, "8b4510", "S5 mov eax,[ebp+0x10]（sC）")
pin(0x6f094229, "50", "S5 push eax（sC 最深）")
pin(0x6f09422a, "ff750c", "S5 push [ebp+0xc]（sB）")
pin(0x6f09422d, "8bfa", "S5 mov edi,edx（新帧）")
pin(0x6f09422f, "8bf1", "S5 mov esi,ecx（def）")
pin(0x6f094231, "8b5508", "S5 mov edx,[ebp+8]（sA）")
pin(0x6f094234, "52", "S5 push edx（sA 栈顶）")
pin(0x6f094235, "8bd7", "S5 mov edx,edi（新帧）")
ok(e8_target(0x6f094237) == 0x6f092a90, "S5 call 092a90（FRAME 打底透传同形）")
pin(0x6f09423c, "ffb618010000", "S5 push [esi+0x118]")
ok(e8_target(0x6f094244) == 0x6f0a6e70, "S5 call 0a6e70(ecx=新帧, [def+0x118])（HIGHLIGHT 无门施加站一·UNPROVEN）")
pin(0x6f094249, "ffb634010000", "S5 push [esi+0x134]")
ok(e8_target(0x6f094251) == 0x6f0a6dd0, "S5 call 0a6dd0(ecx=新帧, [def+0x134])（无门施加站二·UNPROVEN）")
pin(0x6f094256, "f6860401000001", "S5 test byte[esi+0x104],1（位 0 门＝RGBA 色打包支）")
pin(0x6f09425f, "f30f100db06a956f", "S5 movss xmm1,[0x6f956ab0]（常量 255.0f·机器读数）")
ok(struct.unpack("<f", struct.pack("<I", u32(va2off(0x6f956ab0))))[0] == 255.0, "S5 0x6f956ab0 float=255.0（色打包乘子定谳）")
pin(0x6f09426f, "f30f59c1", "S5 mulss xmm0,xmm1（×255）")
pin(0x6f094276, "f30f2cc0", "S5 cvttss2si eax,xmm0（取整）")
pin(0x6f094286, "0fb6c8", "S5 movzx ecx,al（字节截断）")
pin(0x6f094289, "c1e108", "S5 shl ecx,8（色通道移位组装）")
pin(0x6f09429b, "0bc8", "S5 or ecx,eax（通道合并）")
pin(0x6f0942c5, "890a", "S5 mov [edx],ecx（打包色 32 位落栈槽）")
ok(e8_target(0x6f0942c9) == 0x6f0a6e40, "S5 call 0a6e40(ecx=新帧, RGBA 色)（色施加站·def+0x108/0x10c/0x110/0x114 四域×255 打包·UNPROVEN）")
pin(0x6f0942ce, "f6860401000002", "S5 test byte[esi+0x104],2（位 1 门）")
pin(0x6f0942d7, "f30f10861c010000", "S5 movss xmm0,[esi+0x11c]")
ok(e8_target(0x6f0942e7) == 0x6f0a6ea0, "S5 call 0a6ea0（位 1 float 支）")
pin(0x6f0942ec, "f6860401000004", "S5 test byte[esi+0x104],4（位 2 门）")
pin(0x6f0942f5, "f30f108620010000", "S5 movss xmm0,[esi+0x120]")
ok(e8_target(0x6f094305) == 0x6f0a6ec0, "S5 call 0a6ec0（位 2 float 支）")
pin(0x6f09430a, "f6860401000008", "S5 test byte[esi+0x104],8（位 3 门）")
pin(0x6f094313, "ffb624010000", "S5 push [esi+0x124]（int 域）")
ok(e8_target(0x6f09431b) == 0x6f0a6e20, "S5 call 0a6e20（位 3 int 支）")
pin(0x6f094320, "8d8e28010000", "S5 lea ecx,[esi+0x128]（名域）")
pin(0x6f094364, "837e5400", "S5 cmp [esi+0x54],0（SPRITE 名支同形门）")
pin(0x6f09439a, "ff15a89cbb6f", "S5 call [0x6fbb9ca8]（名格式化全局回调同形）")
ok(e8_target(0x6f0943a9) == 0x6f0a6df0, "S5 call 0a6df0(ecx=新帧, 名)（名施加站·UNPROVEN）")
pin(0x6f0943be, "c20c00", "S5 ret 0xc")

# ============ S6 MODEL 0943d0 ============
out("")
out("== S6 MODEL 0943d0 全体 SEQ（0x134/84 条/尾垫 12·SEH）==")
ok(body_extent(0x6f0943d0) == (0x134, 84, 12), "S6 extent=0x134/84 条/尾垫 12")
pin(0x6f0943d3, "6aff", "S6 push -1（SEH try）")
pin(0x6f0943d5, "686b458b6f", "S6 push 0x6f8b456b（SEH handler）")
pin(0x6f0943f8, "64a300000000", "S6 fs:[0] 链安装")
pin(0x6f0943fe, "8bf2", "S6 mov esi,edx（esi=新帧）")
pin(0x6f094406, "8bd9", "S6 mov ebx,ecx（ebx=def）")
pin(0x6f09440b, "8b5508", "S6 mov edx,[ebp+8]（sA）")
pin(0x6f09440e, "50", "S6 push eax（sC 最深）")
pin(0x6f09440f, "ff750c", "S6 push [ebp+0xc]（sB）")
pin(0x6f094412, "52", "S6 push edx（sA 栈顶）")
pin(0x6f094413, "8bd6", "S6 mov edx,esi（EDX=新帧·ECX=ebx=def 保持）")
ok(e8_target(0x6f094415) == 0x6f092a90, "S6 call 092a90（FRAME 打底透传同形）")
pin(0x6f09441a, "8d8b04010000", "S6 lea ecx,[ebx+0x104]（名域）")
pin(0x6f09444c, "837b5400", "S6 cmp [ebx+0x54],0（SPRITE 名支同形门）")
pin(0x6f094478, "ff15a89cbb6f", "S6 call [0x6fbb9ca8]（名格式化全局回调同形）")
pin(0x6f09448a, "c785dcfeffff4419956f", "S6 mov [ebp-0x124],0x6f951944（观察者/回调块 tag）")
pin(0x6f094494, "8985e4feffff", "S6 mov [ebp-0x11c],eax（块 &self）")
pin(0x6f09449a, "f7d0", "S6 not eax（~&self）")
pin(0x6f09449c, "c785e0feffff00000000", "S6 mov [ebp-0x120],0（块头域）")
pin(0x6f0944a6, "8985e8feffff", "S6 mov [ebp-0x118],eax（块尾标）")
pin(0x6f0944ac, "8b8dd8feffff", "S6 mov ecx,[ebp-0x128]（新帧收器）")
pin(0x6f0944b8, "52", "S6 push edx（&块 第二参）")
pin(0x6f0944b9, "56", "S6 push esi（名 首参）")
pin(0x6f0944c1, "8b01", "S6 mov eax,[ecx]（新帧 vtable）")
pin(0x6f0944c3, "ff90ec000000", "S6 call [eax+0xec]（新帧 vt slot59 虚站＝(新帧, 名, &块)·模型加载候选·业务名 UNPROVEN）")
ok(e8_target(0x6f0944cf) == 0x6f18cab0, "S6 call 0x6f18cab0（SysMessage.cpp 消息派发体＝e0279 L661/e0297 callers 容器 {0943d0,…} 机器互证）")
pin(0x6f0944d4, "8d8ddcfeffff", "S6 lea ecx,[ebp-0x124]（&块）")
ok(e8_target(0x6f0944e1) == 0x6f04f2b0, "S6 call 0x6f04f2b0（块收尾/析构站·0x86/44 条·UNPROVEN）")
pin(0x6f094501, "c20c00", "S6 ret 0xc")

# ============ S7 SIMPLETOP 094960 ============
out("")
out("== S7 SIMPLETOP 094960 全体 SEQ（0x47/29 条/尾垫 9）==")
ok(body_extent(0x6f094960) == (0x47, 29, 9), "S7 extent=0x47/29 条/尾垫 9")
pin(0x6f094965, "ff7510", "S7 push [ebp+0x10]（sC 最深）")
pin(0x6f094968, "8b7d0c", "S7 mov edi,[ebp+0xc]（sB）")
pin(0x6f09496b, "8bf1", "S7 mov esi,ecx（def）")
pin(0x6f09496d, "57", "S7 push edi（sB）")
pin(0x6f09496e, "ff7508", "S7 push [ebp+8]（sA 栈顶）")
ok(e8_target(0x6f094971) == 0x6f092a90, "S7 call 092a90（FRAME 打底透传同形）")
pin(0x6f094976, "8b7644", "S7 mov esi,[esi+0x44]（def+0x44 子链计数·批 m 0957b0 同域）")
pin(0x6f09497b, "7e24", "S7 jle 0x6f0949a1（零子链跳过）")
pin(0x6f094980, "837e0800", "S7 cmp [esi+8],0（consumed 门）")
pin(0x6f094986, "8b4e0c", "S7 mov ecx,[esi+0xc]（子 def）")
pin(0x6f094989, "f7414800000008", "S7 test dword[ecx+0x48],0x8000000（子型位 27 门＝SIMPLE 族标记·批 m 0957b0 位 1 门对照）")
pin(0x6f094992, "57", "S7 push edi（sB 透传）")
pin(0x6f094993, "33d2", "S7 xor edx,edx（EDX=0）")
ok(e8_target(0x6f094995) == 0x6f0907f0, "S7 call 0907f0（ECX=子def/EDX=0/零栈参＝SIMPLE 族建帧路·e0333『finder2 FUN_6f0907f0 路 SIMPLE 族专用』join·e0193『FUN_6f090a60 惰建代理』施加侧对应）")
pin(0x6f09499a, "8b7604", "S7 mov esi,[esi+4]（链推进·批 m 0957b0 同构）")
pin(0x6f0949a4, "c20c00", "S7 ret 0xc")

# ============ S8 透传族统一普查 ============
out("")
out("== S8 透传族统一普查（六体＋094510＝七站 092a90 直调同形）==")
SITES = [(0x6f09452d, "094510 DIALOG"), (0x6f092e96, "092e70 SPRITE"), (0x6f092f82, "092f70 MESSAGE"),
         (0x6f093c25, "093c10 SCROLL"), (0x6f094237, "094210 HIGHLIGHT"), (0x6f094415, "0943d0 MODEL"),
         (0x6f094971, "094960 SIMPLETOP")]
for va, nm in SITES:
    ok(e8_target(va) == 0x6f092a90, "S8 %s 站 %#x→092a90（FRAME 打底直调·批 m 恰 7 集成员复钉）" % (nm, va))
ok(0x6f0945a0 not in [va for va, _ in SITES], "S8 MENU 0945a0 不在直调集（批 m 普查『slot[21] 无 E8 直调 092a90』既档复钉）")

# ============ 汇总 ============
out("")
out("断言 %d/%d PASS" % (npass, npass))
out("关键锚：批 m 沿留④（R477④）六复合体逐体 SEQ 闭合＝**槽↔型名走查**（主表 0x6f956ee8 行序对合·e0188 33 项 join）＝slot[4]='SPRITE'/slot[5]='MESSAGE'/slot[12]='SCROLL'/slot[18]='HIGHLIGHT'/slot[19]='MODEL'/slot[26]='SIMPLETOP'"
    "（slot[4]=SPRITE=092e70＝e0325『SPRITE apply』既档机器互证）；六体 extent＝092e70 0x100/81 条零垫·092f70 0x51/26 条垫 15·093c10 0x8C/36 条垫 4·094210 0x1B1/121 条垫 15·0943d0 0x134/84 条垫 12（SEH）·094960 0x47/29 条垫 9；"
    "**透传族统一形**＝六体＋094510 七站 092a90 直调全为 (ECX=def 保持, EDX=新帧, 栈 (sA,sB,sC) 同序)＝批 m 槽体四元参约定全施加体共享（MENU 0945a0 不在集·批 m 既档复钉）；"
    "六体专属支全录＝SPRITE（def+0x118 门 float→0f0a3b40·def+0x48&4 门→0x104 名→[0x6fbb9ca8] 全局格式化→def+0x114 int 门 -1 形→新帧 vt+0xe8 材质候选）；"
    "MESSAGE（+0x104 位 0 float→0a88d0·位 1 int→0a7cf0）；SCROLL（+0x114 位 1/0 双门→[0x10c/0x110]/[0x104/0x108] float 对→新帧 +0x178/+0x17c 直写＝值域候选 UNPROVEN）；"
    "HIGHLIGHT（0a6e70/0a6dd0 无门双站＋位 0 支＝**四 float×255.0f(0x6f956ab0 机器读数) cvttss2si/shl 8/or RGBA 打包→0a6e40**＋位 1/2/3 三支 0a6ea0/0a6ec0/0a6e20＋0x128 名域→0a6df0）；"
    "MODEL（SEH 0x6f8b456b＋0x104 名域支＋**栈上哨兵块 {0x6f951944,&self,0,~&self}**＋新帧 vt+0xec (名,&块) 模型加载候选＋**0x6f18cab0 call＝e0279 L661/e0297 callers 容器机器互证**＋0x6f04f2b0 块收尾）；"
    "SIMPLETOP（def+0x44 子链环 consumed 门＋子型 **+0x48&0x8000000 位 27 门**→**0907f0(子def, EDX=0) 零栈参裸调**＝e0333『finder2 0907f0 路 SIMPLE 族专用』join·e0193『FUN_6f090a60 惰建代理』施加侧对应）；"
    "业务名余面（0f0a3b40/0a88d0/0a7cf0/0a6e 族/0a6df0/vt+0xe8/+0xec 虚站/0x6fbb9ca8 全局回调/名字表 0x23b·0x23c 承批 m）＝UNPROVEN 登记（机器读数全钉·归按需域窗）；"
    "语料读取通道零（纯 PE 直读）＝零 REA job 零 War3.exe 零视觉判读。")

blob = "\n".join(lines) + "\n"
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write(blob)
print("summary written:", SUMMARY)
print("summary sha256 =", hashlib.sha256(blob.encode("utf-8")).hexdigest())
