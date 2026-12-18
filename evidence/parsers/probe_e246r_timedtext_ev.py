#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246r_timedtext_ev.py v1 — E-0246 增补批 r：R480 沿留③「e0278⑤ 面②限时文本 HUD 写对 FUN_6f34f3a0/6f357640 体级」闭合＋两 callee 一次铺满（MENU-SCRIPT2-EV 续棒二 2026-12-18）
#   四体＝FUN_6f34f3a0 CGameUI 单例惰建 getter / FUN_6f357640 限时文本 HUD 写包装 / FUN_6f357580 视口坐标变换+SetPoint 锚体 /
#         FUN_6f357690 限时文本主写体（0x408 栈·RGBA 格式化）
#   零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
# 面：
#   S0 基线：Game.dll sha256 e04d1716…0c3a
#   S1 FUN_6f34f3a0 [0x6f34f3a0,0x6f34f426) 0x86/44 条/垫 10cc＝CGameUI 单例惰建 getter（SEH 帧 0x6f8da071＋cookie 0x6fb6a774；
#      单例槽 [0x6fbe6350]；槽空∧ecx 惰建旗≠0→0x6f120628 alloc 0x454B（cookie 0x6f98c4f8/行 0x1aaf）→0x6f349fa0 ctor
#      〔E-0177 既档 join〕→槽写回；edx=销毁旗≠0→槽置 0；eax=槽值隐式返回·裸 ret c3）＝WSIM-EV19 单例访问器（e0213 销案表 join）
#   S2 FUN_6f357640 [0x6f357640,0x6f35768b) 0x4B/26 条/垫 5cc＝限时文本 HUD 写包装（ret 0x14·5 栈参：call 0x6f357580(x,y)
#      坐标锚定→call 0x6f357690 主写·arg5 [ebp+0x18] 按址传站〔push ecx 占位→[ecx]=第 5 参＝e0278 面②『JASS real 按址传』
#      机器坐实〕）＝e0278 面②『HUD 控制台写对』之二
#   S3 FUN_6f357580 [0x6f357580,0x6f357637) 0xB7/47 条/垫 9cc＝视口坐标变换+SetPoint 锚体（(x,y) float 双参负值钳 0；
#      [CGameUI+0x3e4] 视口帧→vt+0x10 虚调 16B 四 float 出参；四常量 {0x6f98da8c/94/90/[ebp±]} 线性变换＝视口归一化；
#      尾 call 0x6f0bd8a0 SetPoint〔E-0177 名 join〕(7,&y,1,[CGameUI+0x3e4],1,&x)＝锚模式 7）
#   S4 FUN_6f357690 [0x6f357690,0x6f3577a1) 0x111/85 条/垫 15cc＝限时文本主写体（ret 0x18·6 栈参·0x408 栈缓冲：
#      空串门双支——非空：call 357580(0,0) 重置→arg4 选串双形 {0x6f95be10/0x6f950d90 缺省}→push RGBA
#      {0xff,0xcc,0xac,0x12}＋格式串 0x6f98d6f4→call 0x6f1205d4 格式化 0x400 buf；
#      空：357580(0,0)＋格式串 0x6f952d1c 同原语；尾段 [CGameUI+0x3e8]≠0∧arg5≠0→vt+0x6c 虚调站(buf,&arg6,dur 栈参,0)
#      ＝arg6 按址 real；[CGameUI+0x23c]→[+0x10]→call 0x6f38d3c0(&buf,1) 失效通知；
#      尾 cookie xor ecx,ebp→call 0x6f771125＝R200 SDB2B 既档 cookie 尾 join）
#   S5 caller/dword 普查：34f3a0 E8 恰 478 站（e0213 销案表『424 callers』粗估→精确 478＝勘正候选·机器读数为准）；
#      357640 E8 恰 3 站＝e0278 面②双 native 三站全 join {0x6f1dfd83∈0x6f1dfd90 DisplayTimedTextFromPlayer/
#      0x6f1dfe4d·0x6f1dfed3∈0x6f1dfe70 DisplayTimedTextToPlayer}；357580 E8 恰 3 站 {0x6f35765e∈S2/0x6f3576d4∈S4
#      重置站/0x6f3577c8 宿主候选}；357690 E8 恰 4 站 {0x6f357681∈S2/0x6f350035·0x6f355f74·0x6f392bba 宿主候选 cc 块}；
#      四件数据 dword 全节零＝零 vtable 挂载
# 输出: evidence/summaries/e246r-timedtext.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246r-timedtext.txt")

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

# ============ S1 FUN_6f34f3a0 CGameUI 单例惰建 getter ============
out("")
out("== S1 FUN_6f34f3a0 CGameUI 单例惰建 getter 全形 SEQ（0x86/44 条·SEH 帧·双旗·裸 ret） ==")
ins_s1, sz_s1, pad_s1 = body_full(0x6f34f3a0)
ok((sz_s1, len(ins_s1), pad_s1) == (0x86, 44, 10), "S1 extent=0x86/44 条/垫 10cc（真尾 0x6f34f425 ret→0x6f34f426·本刀 own-body 新钉＝e0213 销案表『WSIM-EV19 单例访问器 424 callers』体级残面就此闭合）")
ok(hashlib.sha256(tbody[off(0x6f34f3a0):off(0x6f34f3a0) + 0x86]).hexdigest() ==
   "6f50ba845cf34472fe7809db0e126eaa831c5f82bfdd04ff20dbfe4f0e88324b", "S1 体字节 sha256 6f50ba84…324b（整流机械锚）")
SEQ_S1 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("push", "-1"), ("push", "0x6f8da071"),
    ("mov", "eax, dword ptr fs:[0]"), ("push", "eax"), ("sub", "esp, 8"), ("push", "esi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"), ("xor", "eax, ebp"), ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"), ("mov", "dword ptr fs:[0], eax"), ("mov", "esi, edx"),
    ("mov", "eax, dword ptr [0x6fbe6350]"), ("test", "eax, eax"), ("jne", "0x6f34f407"),
    ("test", "ecx, ecx"), ("je", "0x6f34f407"), ("push", "eax"), ("push", "0x1aaf"),
    ("push", "0x6f98c4f8"), ("push", "0x454"), ("call", "0x6f120628"),
    ("mov", "dword ptr [ebp - 0x10], eax"), ("mov", "dword ptr [ebp - 0x14], eax"),
    ("mov", "dword ptr [ebp - 4], 0"), ("test", "eax, eax"), ("je", "0x6f34f402"),
    ("mov", "ecx, eax"), ("call", "0x6f349fa0"), ("mov", "eax, dword ptr [0x6fbe6350]"),
    ("xor", "edx, edx"), ("mov", "ecx, eax"), ("test", "esi, esi"), ("cmovne", "ecx, edx"),
    ("mov", "dword ptr [0x6fbe6350], ecx"), ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"), ("pop", "ecx"), ("pop", "esi"), ("mov", "esp, ebp"),
    ("pop", "ebp"), ("ret", ""),
]
seq_check(ins_s1, SEQ_S1, "S1 SEQ 44 条 mnemonic/op 全元组逐条对拍")
pin(0x6f34f3a5, "6871a08d6f", "S1 SEH cookie 0x6f8da071（scope 表指针）")
pin(0x6f34f3b5, "a174a7b66f", "S1 stack cookie 0x6fb6a774 载（ xor ebp 校验形）")
pin(0x6f34f3c8, "a15063be6f", "S1 单例槽 [0x6fbe6350] 载站")
pin(0x6f34f3d6, "68af1a0000", "S1 push 0x1aaf＝alloc 行号参")
pin(0x6f34f3db, "68f8c4986f", "S1 push 0x6f98c4f8＝alloc cookie/文件名参")
pin(0x6f34f3e0, "6854040000", "S1 push 0x454＝CGameUI 对象尺寸 1084B")
ok(e8_target(0x6f34f3e5) == 0x6f120628, "S1 alloc 站 0x6f34f3e5→0x6f120628（批 n S1 fallback 分配原语同体 join）")
ok(e8_target(0x6f34f3fd) == 0x6f349fa0, "S1 ctor 站 0x6f34f3fd→0x6f349fa0（E-0177『CGameUI ctor FUN_6f349fa0 6120B』既档 join）")
pin(0x6f34f410, "890d5063be6f", "S1 槽写回站 [0x6fbe6350]=ecx（esi 销毁旗≠0→ecx=edx=0＝槽置 0）")
pin(0x6f34f425, "c3", "S1 裸 ret c3（eax=槽值隐式返回·e0177 调用形『CALL 0x6f34f3a0(ECX=1)→TEST EAX』机器对合）")

# ============ S2 FUN_6f357640 限时文本 HUD 写包装 ============
out("")
out("== S2 FUN_6f357640 限时文本 HUD 写包装全形 SEQ（0x4B/26 条·ret 0x14·real 按址传站） ==")
ins_s2, sz_s2, pad_s2 = body_full(0x6f357640)
ok((sz_s2, len(ins_s2), pad_s2) == (0x4B, 26, 5), "S2 extent=0x4B/26 条/垫 5cc（真尾 0x6f357688 ret 0x14→0x6f35768b·本刀 own-body 新钉＝e0278 面②『HUD 控制台写对』之二）")
ok(hashlib.sha256(tbody[off(0x6f357640):off(0x6f357640) + 0x4B]).hexdigest() ==
   "047939e6f09a87a7c532eb83b17f7258ac657ea7ecef3a07a68c662f9b09e559", "S2 体字节 sha256 047939e6…e559（整流机械锚）")
SEQ_S2 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("movss", "xmm0, dword ptr [ebp + 0xc]"),
    ("push", "esi"), ("sub", "esp, 8"), ("mov", "esi, ecx"),
    ("movss", "dword ptr [esp + 4], xmm0"), ("movss", "xmm0, dword ptr [ebp + 8]"),
    ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f357580"),
    ("movss", "xmm0, dword ptr [ebp + 0x14]"), ("mov", "eax, dword ptr [ebp + 0x18]"),
    ("push", "ecx"), ("mov", "ecx, esp"), ("push", "1"), ("push", "0"), ("push", "ecx"),
    ("movss", "dword ptr [esp], xmm0"), ("push", "dword ptr [ebp + 0x10]"),
    ("mov", "dword ptr [ecx], eax"), ("mov", "ecx, esi"), ("push", "0"),
    ("call", "0x6f357690"), ("pop", "esi"), ("pop", "ebp"), ("ret", "0x14"),
]
seq_check(ins_s2, SEQ_S2, "S2 SEQ 26 条 mnemonic/op 全元组逐条对拍")
ok(e8_target(0x6f35765e) == 0x6f357580, "S2 坐标锚定站 0x6f35765e→0x6f357580（(x,y) 两 float 前置·SSE 栈排）")
ok(e8_target(0x6f357681) == 0x6f357690, "S2 主写站 0x6f357681→0x6f357690（this=CGameUI 直传·末 push 0）")
pin(0x6f35766b, "51", "S2 push ecx＝arg5 占位站（e0278 面②『JASS real 按址传——*param 读出后传值』机器坐实：ecx=esp→[ecx]=第 5 参写入＝按址槽）")
pin(0x6f357688, "c21400", "S2 ret 0x14（5 栈参）")

# ============ S3 FUN_6f357580 视口坐标变换+SetPoint 锚体 ============
out("")
out("== S3 FUN_6f357580 视口坐标变换+SetPoint 锚体全形 SEQ（0xB7/47 条·四常量线性变换·锚模式 7） ==")
ins_s3, sz_s3, pad_s3 = body_full(0x6f357580)
ok((sz_s3, len(ins_s3), pad_s3) == (0xB7, 47, 9), "S3 extent=0xB7/47 条/垫 9cc（真尾 0x6f357634 ret 8→0x6f357637·本刀 extent 新钉）")
SEQ_S3 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("movss", "xmm1, dword ptr [ebp + 8]"),
    ("sub", "esp, 0x10"), ("xorps", "xmm0, xmm0"), ("comiss", "xmm1, xmm0"),
    ("push", "esi"), ("mov", "esi, ecx"), ("ja", "0x6f35759b"),
    ("movss", "dword ptr [ebp + 8], xmm0"), ("movss", "xmm1, dword ptr [ebp + 0xc]"),
    ("comiss", "xmm1, xmm0"), ("ja", "0x6f3575aa"),
    ("movss", "dword ptr [ebp + 0xc], xmm0"), ("mov", "ecx, dword ptr [esi + 0x3e4]"),
    ("lea", "edx, [ebp - 0x10]"), ("movups", "xmmword ptr [ebp - 0x10], xmm0"),
    ("push", "edx"), ("mov", "eax, dword ptr [ecx]"), ("call", "dword ptr [eax + 0x10]"),
    ("movss", "xmm1, dword ptr [ebp - 8]"), ("addss", "xmm1, dword ptr [0x6f98da8c]"),
    ("movss", "xmm0, dword ptr [0x6f98da94]"), ("movss", "xmm3, dword ptr [ebp - 4]"),
    ("subss", "xmm3, dword ptr [0x6f98da90]"), ("push", "1"), ("subss", "xmm0, xmm1"),
    ("mov", "ecx, dword ptr [esi + 0x3e8]"), ("sub", "esp, 8"),
    ("mulss", "xmm0, dword ptr [ebp + 0xc]"), ("addss", "xmm0, xmm1"),
    ("subss", "xmm0, dword ptr [ebp - 8]"), ("movss", "dword ptr [esp + 4], xmm0"),
    ("movss", "xmm0, dword ptr [0x6f97b49c]"), ("subss", "xmm0, xmm3"),
    ("mulss", "xmm0, dword ptr [ebp + 8]"), ("addss", "xmm0, xmm3"),
    ("subss", "xmm0, dword ptr [ebp - 4]"), ("movss", "dword ptr [esp], xmm0"),
    ("push", "1"), ("push", "dword ptr [esi + 0x3e4]"), ("push", "7"),
    ("call", "0x6f0bd8a0"), ("pop", "esi"), ("mov", "esp, ebp"), ("pop", "ebp"),
    ("ret", "8"),
]
seq_check(ins_s3, SEQ_S3, "S3 SEQ 47 条 mnemonic/op 全元组逐条对拍")
pin(0x6f35758e, "0f2fc8", "S3 comiss＝负值钳 0 门（x/y 各一·movss xmm0 清零覆写）")
pin(0x6f3575aa, "8b8ee4030000", "S3 [esi+0x3e4]＝视口帧句柄载（esi=CGameUI）")
pin(0x6f3575ba, "ff5010", "S3 vt+0x10 虚调站＝视口四值查询（edx=&16B 出参）")
pin(0x6f3575c2, "f30f580d8cda986f", "S3 addss 常量 [0x6f98da8c]＝线性变换四常量之一")
pin(0x6f3575ca, "f30f100594da986f", "S3 常量 [0x6f98da94] 载")
pin(0x6f3575d7, "f30f5c1d90da986f", "S3 subss 常量 [0x6f98da90] 载")
pin(0x6f357602, "f30f10059cb4976f", "S3 常量 [0x6f97b49c] 载")
ok(e8_target(0x6f35762b) == 0x6f0bd8a0, "S3 SetPoint 站 0x6f35762b→0x6f0bd8a0（E-0177 名 join·push {1,[esi+0x3e4],7,&y',1,&x'}＝锚模式 7）")

# ============ S4 FUN_6f357690 限时文本主写体 ============
out("")
out("== S4 FUN_6f357690 限时文本主写体全形 SEQ（0x111/85 条·0x408 栈·RGBA 格式化·cookie 尾） ==")
ins_s4, sz_s4, pad_s4 = body_full(0x6f357690)
ok((sz_s4, len(ins_s4), pad_s4) == (0x111, 85, 15), "S4 extent=0x111/85 条/垫 15cc（真尾 0x6f35779e ret 0x18→0x6f3577a1·本刀 extent 新钉）")
SEQ_S4 = [
    ("push", "ebp"), ("mov", "ebp, esp"), ("sub", "esp, 0x408"),
    ("mov", "eax, dword ptr [0x6fb6a774]"), ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"), ("push", "ebx"),
    ("mov", "ebx, dword ptr [ebp + 0xc]"), ("push", "esi"), ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 8]"), ("mov", "esi, ecx"),
    ("mov", "ecx, dword ptr [ebp + 0x14]"), ("mov", "dword ptr [ebp - 0x408], ecx"),
    ("test", "edi, edi"), ("je", "0x6f35771c"), ("cmp", "byte ptr [edi], 0"),
    ("je", "0x6f35771c"), ("sub", "esp, 8"), ("mov", "ecx, esi"),
    ("mov", "dword ptr [esp + 4], 0"), ("mov", "dword ptr [esp], 0"),
    ("call", "0x6f357580"), ("cmp", "dword ptr [ebp - 0x408], 0"),
    ("mov", "ecx, 0x6f950d90"), ("push", "ebx"), ("push", "edi"), ("push", "0x12"),
    ("push", "0xac"), ("push", "0xcc"), ("push", "0xff"),
    ("mov", "eax, 0x6f95be10"), ("cmove", "eax, ecx"), ("push", "eax"),
    ("push", "0x6f98d6f4"), ("lea", "eax, [ebp - 0x404]"), ("push", "0x400"),
    ("push", "eax"), ("call", "0x6f1205d4"), ("add", "esp, 0x28"),
    ("jmp", "0x6f357746"), ("test", "ecx, ecx"), ("mov", "edx, 0x6f950d90"),
    ("push", "ebx"), ("mov", "eax, 0x6f95be10"), ("cmove", "eax, edx"),
    ("push", "eax"), ("push", "0x6f952d1c"), ("lea", "eax, [ebp - 0x404]"),
    ("push", "0x400"), ("push", "eax"), ("call", "0x6f1205d4"), ("add", "esp, 0x14"),
    ("cmp", "dword ptr [ebp + 0x18], 0"), ("je", "0x6f35776f"),
    ("mov", "ecx, dword ptr [esi + 0x3e8]"), ("lea", "edx, [ebp + 0x1c]"),
    ("movss", "xmm0, dword ptr [ebp + 0x10]"), ("push", "0"), ("push", "ecx"),
    ("mov", "eax, dword ptr [ecx]"), ("movss", "dword ptr [esp], xmm0"),
    ("push", "edx"), ("lea", "edx, [ebp - 0x404]"), ("push", "edx"),
    ("call", "dword ptr [eax + 0x6c]"), ("mov", "eax, dword ptr [esi + 0x23c]"),
    ("test", "eax, eax"), ("je", "0x6f35778e"), ("mov", "ecx, dword ptr [eax + 0x10]"),
    ("test", "ecx, ecx"), ("je", "0x6f35778e"), ("push", "1"),
    ("lea", "eax, [ebp - 0x404]"), ("push", "eax"), ("call", "0x6f38d3c0"),
    ("mov", "ecx, dword ptr [ebp - 4]"), ("pop", "edi"), ("pop", "esi"),
    ("xor", "ecx, ebp"), ("pop", "ebx"), ("call", "0x6f771125"),
    ("mov", "esp, ebp"), ("pop", "ebp"), ("ret", "0x18"),
]
seq_check(ins_s4, SEQ_S4, "S4 SEQ 85 条 mnemonic/op 全元组逐条对拍")
pin(0x6f357693, "81ec08040000", "S4 sub esp,0x408＝0x400 格式化 buf＋栈帧")
pin(0x6f3576bb, "803f00", "S4 空串门 [edi]==0（edi==0 双门）")
ok(e8_target(0x6f3576d4) == 0x6f357580, "S4 坐标重置站 0x6f3576d4→0x6f357580（(0,0) 形＝批 l ScriptDialog 居中同形）")
pin(0x6f3576e0, "b9900d956f", "S4 缺省串 0x6f950d90 载（arg4==0 cmove 选形）")
pin(0x6f3576e7, "6a12", "S4 push 0x12＝RGBA alpha 18")
pin(0x6f3576e9, "68ac000000", "S4 push 0xac＝RGBA B 172")
pin(0x6f3576ee, "68cc000000", "S4 push 0xcc＝RGBA G 204")
pin(0x6f3576f3, "68ff000000", "S4 push 0xff＝RGBA R 255")
pin(0x6f357701, "68f4d6986f", "S4 格式串 0x6f98d6f4（非空支）")
pin(0x6f35770c, "6800040000", "S4 push 0x400＝buf 容量")
ok(e8_target(0x6f357712) == 0x6f1205d4, "S4 格式化站 0x6f357712→0x6f1205d4（wsprintf 形原语·新 callee 零在档登记）")
pin(0x6f35772d, "681c2d956f", "S4 格式串 0x6f952d1c（空串支）")
pin(0x6f35774c, "8b8ee8030000", "S4 [esi+0x3e8]＝arg5 旗门帧句柄载")
pin(0x6f35776c, "ff506c", "S4 vt+0x6c 虚调站＝帧写(buf,&arg6,dur 栈参,0)＝arg6 按址 real（e0278 面② join）")
ok(e8_target(0x6f357789) == 0x6f38d3c0, "S4 失效通知站 0x6f357789→0x6f38d3c0（[CGameUI+0x23c]→[+0x10] 门·(&buf,1)）")
ok(e8_target(0x6f357796) == 0x6f771125, "S4 cookie 校验尾站 0x6f357796→0x6f771125（xor ecx,ebp→call＝R200 SDB2B 定谳① cookie 尾同体 join）")

# ============ S5 caller/dword 普查 ============
out("")
out("== S5 caller E8＋数据 dword 普查＝e0278 面② join＋478 勘正候选 ==")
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
targets = {0x6f34f3a0: "34f3a0", 0x6f357640: "357640", 0x6f357580: "357580", 0x6f357690: "357690"}
e8_sites = {t: [] for t in targets}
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
        else:
            j += 1
s1 = sorted(e8_sites[0x6f34f3a0])
ok(len(s1) == 478, "S5 34f3a0 E8 恰 478 站（e0213 对账销案表『WSIM-EV19 单例访问器（424 callers）』粗估→精确 478＝勘正候选登记·机器读数为准·全表在摘要）")
ok(image_base + T[1] <= min(s1) and max(s1) < image_base + T[1] + len(tbody), "S5 34f3a0 站域界内")
s2 = sorted(e8_sites[0x6f357640])
ok(s2 == [0x6f1dfd83, 0x6f1dfe4d, 0x6f1dfed3], "S5 357640 E8 恰 3 站 %s＝e0278 面②双 native 三站全 join" % [hex(s) for s in s2])
ok(0x6f1dfd00 <= s2[0] < 0x6f1dfd90 and 0x6f1dfe00 <= s2[1] < 0x6f1dfe70 and 0x6f1dfe70 <= s2[2] < 0x6f1dfe70 + 0x100, "S5 站域形＝FromPlayer 前段站（<0x6f1dfd90）＋ToPlayer 前段站（<0x6f1dfe70）＋ToPlayer 体内第二站（≥0x6f1dfe70）＝双 native 调用面三站机器读数（e0278 面② native 入口径径·前段站＝入口前包装段）")
s3 = sorted(e8_sites[0x6f357580])
ok(s3 == [0x6f35765e, 0x6f3576d4, 0x6f3577c8], "S5 357580 E8 恰 3 站 {0x6f35765e∈S2 extent/0x6f3576d4∈S4 重置站/0x6f3577c8 宿主候选＝垫后邻体}")
ok(0x6f357640 <= 0x6f35765e < 0x6f35768b and 0x6f357690 <= 0x6f3576d4 < 0x6f3577a1, "S5 357580 前两站区间包含复钉")
s4 = sorted(e8_sites[0x6f357690])
ok(s4 == [0x6f350035, 0x6f355f74, 0x6f357681, 0x6f392bba], "S5 357690 E8 恰 4 站 {0x6f357681∈S2 extent/0x6f350035·0x6f355f74·0x6f392bba 宿主候选 cc 块 own-body 沿留按需}")
ok(0x6f357640 <= 0x6f357681 < 0x6f35768b, "S5 357690 本刀站区间包含")
dword_hits = []
for nm, va, vsz, ro, rsz in secs:
    body = rd(ro, rsz)
    for t in targets:
        needle = struct.pack("<I", t)
        pos = 0
        while True:
            i2 = body.find(needle, pos)
            if i2 < 0:
                break
            dword_hits.append(t)
            pos = i2 + 1
ok(not dword_hits, "S5 四件数据 dword 全节扫描零＝零 vtable/表挂载＝纯 E8 直调面（负结论双通道闭）")

out("")
out("断言 %d/%d PASS" % (npass, npass))
out("")
out("关键锚：R480 沿留③就此闭合＝e0278 面②『限时文本 HUD 写对 FUN_6f34f3a0/6f357640 体级』＝FUN_6f34f3a0〔own-body 新钉 0x86/44 条＝CGameUI 单例惰建 getter：SEH 帧 0x6f8da071+cookie 0x6fb6a774·单例槽 [0x6fbe6350]·槽空∧ecx 惰建旗≠0→0x6f120628 alloc 0x454B（cookie 0x6f98c4f8/行 0x1aaf）→0x6f349fa0 ctor〔E-0177 join〕→槽写回／edx=销毁旗≠0→槽置 0／eax=槽值隐式返回·裸 ret c3·E-0177 调用形『CALL(ECX=1)→TEST EAX』机器对合·e0213 销案表『WSIM-EV19 单例访问器（424 callers）』体级残面闭合〕＋FUN_6f357640〔own-body 新钉 0x4B/26 条 ret 0x14＝五参包装：357580(x,y) 坐标锚定→357690 主写·arg5 按址槽站〔push ecx 占位→[ecx]=参＝e0278 面②『JASS real 按址传』机器坐实〕·E8 恰 3 站＝e0278 面②双 native 三站全 join {0x6f1dfd83∈0x6f1dfd90 FromPlayer/0x6f1dfe4d·0x6f1dfed3∈0x6f1dfe70 ToPlayer}〕＋两 callee 一次铺满＝FUN_6f357580〔extent 新钉 0xB7/47 条 ret 8＝视口坐标变换+SetPoint 锚体：(x,y) 负值钳 0→[CGameUI+0x3e4] vt+0x10 虚调 16B 四 float 出参→四常量 {0x6f98da8c/94/90/0x6f97b49c} 线性变换＝视口归一化→尾 call 0x6f0bd8a0 SetPoint〔E-0177 名 join〕(7,&y',1,[CGameUI+0x3e4],1,&x')＝锚模式 7〕＋FUN_6f357690〔extent 新钉 0x111/85 条 ret 0x18·0x408 栈＝限时文本主写体：空串门双支（非空：357580(0,0) 重置→arg4 选串双形 {0x6f95be10/0x6f950d90 缺省}→RGBA {0xff,0xcc,0xac,0x12}＋格式串 0x6f98d6f4→0x6f1205d4 格式化 0x400 buf〔wsprintf 形原语·新 callee 零在档登记〕／空：格式串 0x6f952d1c 同原语）→[CGameUI+0x3e8] arg5 旗门 vt+0x6c 虚调帧写(buf,&arg6,dur 栈参,0)＝arg6 按址 real→[CGameUI+0x23c]→0x6f38d3c0 失效通知→尾 cookie 0x6f771125 校验〔R200 SDB2B 既档 cookie 尾同体 join〕〕＝普查＝34f3a0 E8 恰 478 站〔e0213 销案表『424 callers』粗估→精确 478＝勘正候选·机器读数为准〕/357580 恰 3/357690 恰 4/四件 dword 全节零＝业务名余面（0x6fbe6350 单例槽/0x6f98c4f8 alloc cookie/0x6f1205d4 格式化原语/0x6f98d6f4·0x6f952d1c 格式串/0x6f95be10·0x6f950d90 样式串/0x6f98da8c·0x6f98da94·0x6f98da90·0x6f97b49c 变换常量/0x6f38d3c0 失效通知/0x6f120694 等承原样）＝UNPROVEN 保持（机器读数全钉·归按需域窗）。")
out("本刀＝MENU-SCRIPT2-EV 续棒二（menu 台账 R481·批 r）·批号顺延 q→r·基点 386e14de（本窗上棒·零前移）·本会话续棒 2/2 满＝调度换新窗。")

digest = hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()
out("")
out("summary sha256: %s" % digest)
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write("\n".join(lines) + "\n")
print("SUMMARY WRITTEN: %s (%d bytes)" % (SUMMARY, os.path.getsize(SUMMARY)))
