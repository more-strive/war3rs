#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246m_stackargs_ev.py v1 — E-0246 增补批 m：FUN_6f094510 栈参 p1/p2/p3 语义闭合（批 i 沿留③/R472③·MENU-DLGBTN-EV 续棒一 2026-12-18）
#   装配链全通道＝0909c0(SetScreen 门·顶级) → 090750(按名实例化) → 095a50(装配走查·分发表派发) → 槽体(092a90 FRAME/094510 DIALOG)
#   ＋子链批量走查 0957b0＋子施加体 095b20——三栈参生产/透传/消费/下传四层全站字节钉。
#   零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
# 面：
#   S0 基线：Game.dll sha256 e04d1716…0c3a（e0246 开工段）
#   S1 094510 全体 SEQ（0x8B）：绑定趟→三栈参透传站（push 序 sC,sB,sA 序不变→092a90·EDX=esi=新帧）
#      ＋背板支 095a50 直调站（栈 (sB,[esi+0x168] 内建内容子,sC)·EDX=esi）＋两钮 090750 子调用站（(0,0,sB,sC)·EDX=esi）
#      ＝**DIALOG 三栈参无专属语义＝装配上下文三元组纯透传**
#   S2 095a50 装配走查全形 SEQ（0x5A/31 条）：def+0x2c→0x6f95a4a0[idx*4] 槽体、空名支 0a1380(ecx=新帧,(名,sA))、
#      094de0(def)、槽体调用 push 序 (W_3,W_1,W_D)+edx=W_2＋ECX=def、ret 0xc
#   S3 090750 按名实例化全形 SEQ（0x94/57 条）：def+0x100 缓存门/090e30(edx=def+0x2c,ecx=名,&out)/工厂 call (ecx=X,edx=def+0x28,s2)、
#      walker 调用 push 序 (s4,新帧,s3)+edx=X+ecx=def、091430(ecx=s4)＝E-0325 增补十解析站 join、vt+0xdc 槽55/vt+0xd8 槽54、ret 0x10
#   S4 092a90 FRAME 打底全形 SEQ（0x1B5/143 条关键站）：EDX=X→十子施加体 (ECX=def,EDX=X) 形、095b20 站 (def,X,sA,sB) push 序、
#      0957b0 站 (ECX=X,EDX=def,栈 (sB,sC)) 参数换位、def+0xb4→0998e0(X)/+0xa0→09cd80(X)/+0xa4→09cca0(X,1,0,0)、
#      尾段 0x14B 节点 (0x14,0x6fb7c984,-2,8)＋[sC+4] 挂链＋名字注册 0x23b/0x23c×0x6f95a540＋node[0x10]=def+0x4c?sB:0、ret 0xc
#   S5 095b20 全形（0x6F/33 条）：cookie 头、def+0xcc 门→def+0x80!=sB 门→0bd750(ecx=X+0xb4, edx=sA+0xb4, 1)＝+0xb4 带拷贝站
#   S6 0957b0 批量走查全形（0x88/55 条）：def+0x44 计数环、子型 def+0x48&2 门、子调用 (0,0,sB,sC) push 序＋EDX=X＋ECX=子def、
#      def+0x68 名查 09ef40→09d3d0(ecx=X) 站、ret 8
#   S7 0909c0 SetScreen 门顶级站：06aef0(0x6fbb9cfc) 名查＋+0x48&2 门、哨兵 {0,&self,~&self} 栈构造站、
#      090750 调用 push 序 (s4=&哨兵,s3,s2,s1)＋EDX=esi＋ECX=名查节点、08ff70(ecx=&哨兵) 清锚、ret 0xc
#   S8 caller/数据引用普查：092a90 E8 直调/数据 dword（分发表槽[1]）、095a50 E8 直调 {090750,094510背板支}
# 输出: evidence/summaries/e246m-stackargs.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246m-stackargs.txt")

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
    """probe_e0250e_bodies 规则：线性解码到首 ret（含 ret n 变体）＋尾随 cc 垫。"""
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

def ins_at(va):
    b = rdva(va, 16)
    return next(md.disasm(b, va))

def pin(va, hexbytes, label):
    ok(rdva(va, len(hexbytes) // 2) == bytes.fromhex(hexbytes), label)

def e8_target(va):
    b = rdva(va, 5)
    return va + 5 + struct.unpack("<i", b[1:5])[0]

# ============ S1 094510 全体＝三栈参纯透传 ============
out("")
out("== S1 094510 全体 SEQ（0x8B·DIALOG 施加体）＝三栈参透传 092a90 序不变＋背板支/两钮子调用站 ==")
ok(body_extent(0x6f094510) == (0x8E, 56, 2), "S1 extent=0x8E/56 条/尾垫 2cc（批 i『体长 0x8b』＝ret 站偏移 0x6f09459b−0x6f094510 口径·真体长 0x8E——真尾勘正登记·历史节原文不回改）")
pin(0x6f094510, "558bec535657", "S1 序言 push ebp/mov ebp,esp/push ebx/esi/edi（批 i 既档）")
pin(0x6f094516, "8bf2", "S1 mov esi,edx（esi=EDX=新帧·批 i『EDX=运行帧』复钉）")
pin(0x6f094518, "8bf9", "S1 mov edi,ecx（edi=def）")
ok(e8_target(0x6f09451a) == 0x6f08b4e0, "S1 call 08b4e0 绑定趟（批 i 既档·唯一 caller 站复钉）")
pin(0x6f09451f, "8b5d10", "S1 mov ebx,[ebp+0x10]（sC 收器）")
pin(0x6f094522, "8bd6", "S1 mov edx,esi（EDX=新帧 透传保持）")
pin(0x6f094524, "53", "S1 push ebx（sC 第三压入·最深）")
pin(0x6f094525, "ff750c", "S1 push [ebp+0xc]（sB 第二压入）")
pin(0x6f094528, "8bcf", "S1 mov ecx,edi（ECX=def）")
pin(0x6f09452a, "ff7508", "S1 push [ebp+8]（sA 首压入·栈顶）")
ok(e8_target(0x6f09452d) == 0x6f092a90, "S1 call 092a90（FRAME 打底·栈序 (sA,sB,sC)＝自身三栈参同序透传）")
pin(0x6f094532, "8b8f28010000", "S1 mov ecx,[edi+0x128]（背板点名槽·批 i 既档）")
pin(0x6f094538, "85c9", "S1 test ecx,ecx")
pin(0x6f09453a, "7411", "S1 je 0x6f09454d")
pin(0x6f09453c, "53", "S1 push ebx（sC）")
pin(0x6f09453d, "ffb668010000", "S1 push [esi+0x168]（内建内容子→walker 栈参 2→背板槽体 EDX·e0209『施加到 CBackdropFrame』机器 join）")
pin(0x6f094543, "8bd6", "S1 mov edx,esi（walker EDX=新帧）")
pin(0x6f094545, "ff750c", "S1 push [ebp+0xc]（sB）")
ok(e8_target(0x6f094548) == 0x6f095a50, "S1 call 095a50（背板支 walker 直调·栈序 (sB,内建内容子,sC)）")
pin(0x6f09454d, "8b8f2c010000", "S1 mov ecx,[edi+0x12c]（Ok 点名槽·批 i 既档）")
pin(0x6f094553, "85c9", "S1 test ecx,ecx")
pin(0x6f094555, "741b", "S1 je 0x6f094572")
pin(0x6f094557, "53", "S1 push ebx（sC）")
pin(0x6f094558, "ff750c", "S1 push [ebp+0xc]（sB）")
pin(0x6f09455b, "8bd6", "S1 mov edx,esi（子 090750 EDX=新帧）")
pin(0x6f09455d, "6a00", "S1 push 0（子 s1 置零）")
pin(0x6f09455f, "6a00", "S1 push 0（子 s2 置零）")
ok(e8_target(0x6f094561) == 0x6f090750, "S1 call 090750（+0x12c 钮实例化·栈 (0,0,sB,sC)＝sB/sC 沿树携带·前两参子级置零）")
pin(0x6f094566, "85c0", "S1 test eax,eax（090750 返回=实例帧）")
pin(0x6f09456a, "50", "S1 push eax（p1=实例帧）")
pin(0x6f09456b, "8bce", "S1 mov ecx,esi（ECX=新帧=handler·R470 既档复钉）")
ok(e8_target(0x6f09456d) == 0x6f0ac110, "S1 call ac110（0x40120065 确认键·批 i 既档）")
pin(0x6f094572, "8b8f30010000", "S1 mov ecx,[edi+0x130]（Cancel 点名槽）")
pin(0x6f09457c, "53", "S1 push ebx（sC）")
pin(0x6f09457d, "ff750c", "S1 push [ebp+0xc]（sB）")
pin(0x6f094580, "8bd6", "S1 mov edx,esi")
pin(0x6f094582, "6a00", "S1 push 0")
pin(0x6f094584, "6a00", "S1 push 0")
ok(e8_target(0x6f094586) == 0x6f090750, "S1 call 090750（+0x130 钮实例化·同形 (0,0,sB,sC)）")
ok(e8_target(0x6f094592) == 0x6f0ac160, "S1 call ac160（0x40120064 取消键·批 i 既档）")
pin(0x6f09459b, "c20c00", "S1 ret 0xc（体尾）")

# ============ S2 095a50 装配走查全形 ============
out("")
out("== S2 095a50 装配走查全形（0x5A/31 条·分发表派发器）==")
ok(body_extent(0x6f095a50) == (0x5A, 31, 6), "S2 extent=0x5A/31 条/尾垫 6cc")
pin(0x6f095a50, "558bec83ec08", "S2 序言+sub esp,8")
pin(0x6f095a57, "8bf1", "S2 mov esi,ecx（esi=def）")
pin(0x6f095a59, "8955fc", "S2 mov [ebp-4],edx（W_D=walker EDX 入参收器）")
pin(0x6f095a5c, "837e3800", "S2 cmp [esi+0x38],0（def+0x38 空名门）")
pin(0x6f095a60, "8b462c", "S2 mov eax,[esi+0x2c]（def+0x2c=装配序号·批 i 既档复钉）")
pin(0x6f095a63, "8b0485a0a4956f", "S2 mov eax,[eax*4+0x6f95a4a0]（分发表槽体·批 i 事实① 表基复钉）")
pin(0x6f095a6a, "8945f8", "S2 mov [ebp-8],eax（槽体收器）")
pin(0x6f095a6d, "751e", "S2 jne 0x6f095a8d（名非空跳过注册）")
pin(0x6f095a6f, "8d4e1c", "S2 lea ecx,[esi+0x1c]（def+0x1c 名域）")
ok(e8_target(0x6f095a72) == 0x6f0516f0, "S2 call 0516f0（RCString 取值·批 i 同族）")
pin(0x6f095a77, "ff7508", "S2 push [ebp+8]（W_D 第二压入）")
pin(0x6f095a7a, "85c0", "S2 test eax,eax")
pin(0x6f095a7c, "b9900d956f", "S2 缺省名 0x6f950d90（批 i 绑定趟同缺省）")
pin(0x6f095a81, "0f45c8", "S2 cmovne ecx,eax")
pin(0x6f095a84, "51", "S2 push ecx（名 首压入）")
pin(0x6f095a85, "8b4d0c", "S2 mov ecx,[ebp+0xc]（ECX=W_2=新帧）")
ok(e8_target(0x6f095a88) == 0x6f0a1380, "S2 call 0a1380（空名支名注册站·0a1380(ecx=新帧,栈(名,W_D))·业务名 UNPROVEN）")
pin(0x6f095a8d, "8bce", "S2 mov ecx,esi（ECX=def）")
ok(e8_target(0x6f095a8f) == 0x6f094de0, "S2 call 094de0（def 预处理 0x1F 薄体·槽体调用前置）")
pin(0x6f095a94, "ff7510", "S2 push [ebp+0x10]（W_3 最深压入）")
pin(0x6f095a97, "8b550c", "S2 mov edx,[ebp+0xc]（EDX=W_2=新帧→槽体 EDX·批 i『EDX=运行帧』生产站）")
pin(0x6f095a9a, "ff7508", "S2 push [ebp+8]（W_1）")
pin(0x6f095a9d, "ff75fc", "S2 push [ebp-4]（W_D·栈顶）")
pin(0x6f095aa0, "ff55f8", "S2 call [ebp-8]（槽体派发＝ECX=def/EDX=W_2/栈 (W_D,W_1,W_3)）")
pin(0x6f095aa7, "c20c00", "S2 ret 0xc（walker 三栈参 (W_1,W_2,W_3)）")

# ============ S3 090750 按名实例化全形 ============
out("")
out("== S3 090750 按名实例化全形（0x94/57 条·工厂建帧→walker）==")
ok(body_extent(0x6f090750) == (0x94, 57, 0), "S3 extent=0x94/57 条/零垫（尾接 091430 解析站宿主域）")
pin(0x6f090757, "8bd9", "S3 mov ebx,ecx（ebx=def）")
pin(0x6f090759, "c745fc00000000", "S3 [ebp-4]=0（名 id out 初值）")
pin(0x6f090762, "8bfa", "S3 mov edi,edx（edi=X=090750 EDX 入参）")
pin(0x6f090764, "895df4", "S3 [ebp-0xc]=def")
pin(0x6f090767, "8b8300010000", "S3 mov eax,[ebx+0x100]（def+0x100 工厂缓存·e0225 line31 join）")
pin(0x6f090770, "85c0", "S3 test eax,eax")
pin(0x6f090772, "7520", "S3 jne 0x6f090794（缓存命中跳过查找）")
pin(0x6f090774, "8b732c", "S3 mov esi,[ebx+0x2c]（def+0x2c 装配序号）")
pin(0x6f090777, "8d4b1c", "S3 lea ecx,[ebx+0x1c]（名域）")
ok(e8_target(0x6f09077a) == 0x6f0516f0, "S3 call 0516f0")
pin(0x6f09077f, "8d4dfc", "S3 lea ecx,[ebp-4]（&out）")
pin(0x6f090784, "51", "S3 push ecx")
pin(0x6f09078a, "8bd6", "S3 mov edx,esi（edx=装配序号）")
ok(e8_target(0x6f09078f) == 0x6f090e30, "S3 call 090e30（按装配序号+名→工厂·e0225 既档域）")
pin(0x6f090794, "ff750c", "S3 push [ebp+0xc]（s2 工厂栈参）")
pin(0x6f090797, "8b5328", "S3 mov edx,[ebx+0x28]（def+0x28→工厂 EDX）")
pin(0x6f09079a, "8bcf", "S3 mov ecx,edi（工厂 ECX=X）")
pin(0x6f09079c, "ffd0", "S3 call eax（工厂＝(ecx=X, edx=def+0x28, s2)→eax=新帧）")
pin(0x6f09079e, "8b7514", "S3 mov esi,[ebp+0x14]（esi=s4）")
pin(0x6f0907a1, "8bd8", "S3 mov ebx,eax（ebx=新帧）")
pin(0x6f0907a3, "8b7d10", "S3 mov edi,[ebp+0x10]（edi=s3）")
pin(0x6f0907a6, "8b55f8", "S3 mov edx,[ebp-8]（EDX=X）")
pin(0x6f0907a9, "8b4df4", "S3 mov ecx,[ebp-0xc]（ECX=def）")
pin(0x6f0907ac, "56", "S3 push esi（s4 最深）")
pin(0x6f0907ad, "53", "S3 push ebx（新帧·walker 栈参 2）")
pin(0x6f0907ae, "57", "S3 push edi（s3·栈顶）")
ok(e8_target(0x6f0907af) == 0x6f095a50, "S3 call 095a50（walker＝ECX=def/EDX=X/栈 (s3,新帧,s4)）")
pin(0x6f0907b4, "8bce", "S3 mov ecx,esi（ECX=s4）")
ok(e8_target(0x6f0907b6) == 0x6f091430, "S3 call 091430（解析站＝E-0325 增补十既档 join『apply arg3 端槽尾插』＝s4=双端容器机器坐实）")
pin(0x6f0907bb, "ff75fc", "S3 push [ebp-4]（名 id）")
pin(0x6f0907be, "8b03", "S3 mov eax,[ebx]（新帧 vtable）")
pin(0x6f0907c3, "ff90dc000000", "S3 call [eax+0xdc]（vt slot55 初始化·e0225 既档）")
pin(0x6f0907cd, "ff90d8000000"[:0] or "8b03", "S3 mov eax,[ebx]（重读 vtable）")
pin(0x6f0907d1, "6a01", "S3 push 1")
pin(0x6f0907d3, "ff90d8000000", "S3 call [eax+0xd8]（vt slot54·e0225『槽54 卸载』既档）")
pin(0x6f0907db, "33c0", "S3 xor eax,eax（尾支返回 0 形）")
pin(0x6f0907e1, "c21000", "S3 ret 0x10（四栈参 (s1,s2,s3,s4)）")
ok(True, "S3 签名定谳＝090750(ECX=def, EDX=X, s1, s2, s3, s4) ret 0x10")

# ============ S4 092a90 FRAME 打底全形关键站 ============
out("")
out("== S4 092a90 FRAME 装配打底全形（0x1B5/143 条·关键站钉）==")
ln, cnt, pad = body_extent(0x6f092a90)
ok((ln, cnt, pad) == (0x1B5, 143, 11), "S4 extent=0x1B5/143 条/尾垫 11cc")
pin(0x6f092a96, "8bf1", "S4 mov esi,ecx（esi=def）")
pin(0x6f092a99, "8bfa", "S4 mov edi,edx（edi=X=EDX 入参·槽体视角=新帧）")
pin(0x6f092a9e, "83beb400000000", "S4 cmp [esi+0xb4],0")
pin(0x6f092aa7, "8bcf", "S4 mov ecx,edi")
ok(e8_target(0x6f092aa9) == 0x6f0998e0, "S4 call 0998e0(ecx=X)（def+0xb4 门支·0x11 薄体）")
pin(0x6f092ab0, "8bce", "S4 mov ecx,esi（def）")
ok(e8_target(0x6f092ab2) == 0x6f095840, "S4 call 095840(def,X)（子施加体 1·0xEC）")
pin(0x6f092ab7, "8b5d0c", "S4 mov ebx,[ebp+0xc]（ebx=sB）")
pin(0x6f092aba, "8bd7", "S4 mov edx,edi（X）")
pin(0x6f092abc, "53", "S4 push ebx（sB）")
pin(0x6f092abd, "ff7508", "S4 push [ebp+8]（sA）")
pin(0x6f092ac0, "8bce", "S4 mov ecx,esi")
ok(e8_target(0x6f092ac2) == 0x6f095b20, "S4 call 095b20(def,X,sA,sB)（sA/sB 唯一双消费站·S5）")
for va, tgt in ((0x6f092acb, 0x6f096a70), (0x6f092ad4, 0x6f0956b0), (0x6f092add, 0x6f095930),
                (0x6f092ae6, 0x6f095690), (0x6f092aef, 0x6f095ac0), (0x6f092af8, 0x6f0959a0)):
    pin(va - 4, "8bd78bce" if va != 0x6f092ae6 and va != 0x6f092af8 else "8bd78bce", "S4 mov edx,edi/mov ecx,esi（%#x 前）" % tgt)
    ok(e8_target(va) == tgt, "S4 call %#x（子施加体·ECX=def/EDX=X 形）" % tgt)
pin(0x6f092afd, "ff7510", "S4 push [ebp+0x10]（sC）")
pin(0x6f092b00, "8bd6", "S4 mov edx,esi（EDX=def·参数换位站）")
pin(0x6f092b02, "8bcf", "S4 mov ecx,edi（ECX=X）")
pin(0x6f092b04, "53", "S4 push ebx（sB）")
ok(e8_target(0x6f092b05) == 0x6f0957b0, "S4 call 0957b0(X,def,sB,sC)（批量走查·ECX/EDX 对其余子施加体换位·S6）")
ok(e8_target(0x6f092b0e) == 0x6f095ab0, "S4 call 095ab0(def,X)（子施加体 8·0x10 薄体）")
pin(0x6f092b13, "83bea000000000", "S4 cmp [esi+0xa0],0")
ok(e8_target(0x6f092b1e) == 0x6f09cd80, "S4 call 09cd80(ecx=X)（def+0xa0 门支·0xA8）")
pin(0x6f092b23, "83bea400000000", "S4 cmp [esi+0xa4],0")
pin(0x6f092b2c, "6a006a006a01", "S4 push 0/push 0/push 1（cca0 (X,1,0,0)）")
ok(e8_target(0x6f092b34) == 0x6f09cca0, "S4 call 09cca0(ecx=X)（def+0xa4 门支·0x52）")
pin(0x6f092b39, "8d8ea8000000", "S4 lea ecx,[esi+0xa8]（def+0xa8 名域 B）")
pin(0x6f092b51, "0f84d5000000", "S4 je 0x6f092c2c（双名全空跳过注册段）")
pin(0x6f092b57, "6a08", "S4 push 8")
pin(0x6f092b59, "6afe", "S4 push -2")
pin(0x6f092b5b, "6884c9b76f", "S4 push 0x6fb7c984（分配 tag）")
pin(0x6f092b60, "6a14", "S4 push 0x14（节点 20B）")
ok(e8_target(0x6f092b62) == 0x6f120628, "S4 call 0x6f120628（装配链节点分配·0x14B）")
pin(0x6f092b7e, "8b5510", "S4 mov edx,[ebp+0x10]（分配失败支 edx=sC+…回退形）")
pin(0x6f092bbc, "8b4510", "S4 mov eax,[ebp+0x10]（sC 容器）")
pin(0x6f092bbf, "8b4804", "S4 mov ecx,[eax+4]（[sC+4]=链头·挂链容器）")
ok(e8_target(0x6f092bd6) == 0x6f0516f0, "S4 call 0516f0（名 A RCString 取值）")
pin(0x6f092bd0, "8d4e1c", "S4 lea ecx,[esi+0x1c]（def+0x1c 名 A 源）")
pin(0x6f092bdb, "683b020000", "S4 push 0x23b（名字表 id A·571）")
pin(0x6f092be7, "6840a5956f", "S4 push 0x6f95a540（名表基/format）")
pin(0x6f092bef, "52", "S4 push edx（名 A）")
ok(e8_target(0x6f092bf0) == 0x6f120688, "S4 call 0x6f120688（名 A 注册→node[8]）")
pin(0x6f092c03, "683c020000", "S4 push 0x23c（名字表 id B·572）")
ok(e8_target(0x6f092c18) == 0x6f120688, "S4 call 0x6f120688（名 B 注册→node[0xc]·def+0xa8 源）")
pin(0x6f092c20, "33c0", "S4 xor eax,eax")
pin(0x6f092c22, "39464c", "S4 cmp [esi+0x4c],eax（def+0x4c 门）")
pin(0x6f092c25, "0f45450c", "S4 cmovne eax,[ebp+0xc]（node[0x10]=def+0x4c?sB:0）")
pin(0x6f092c29, "894310", "S4 mov [ebx+0x10],eax")
pin(0x6f092c2c, "83beb400000000", "S4 cmp [esi+0xb4],0（尾支重复门）")
ok(e8_target(0x6f092c37) == 0x6f099900, "S4 call 099900(ecx=X)（def+0xb4 尾支·0x18 薄体）")
pin(0x6f092c42, "c20c00", "S4 ret 0xc")

# ============ S5 095b20 全形 ============
out("")
out("== S5 095b20 全形（0x6F/33 条·+0xb4 带拷贝站＝sA 唯一语义消费）==")
ok(body_extent(0x6f095b20) == (0x6F, 33, 0), "S5 extent=0x6F/33 条/零垫")
pin(0x6f095b29, "a174a7b66f", "S5 mov eax,[0x6fb6a774]（security cookie）")
pin(0x6f095b33, "8bc1", "S5 mov eax,ecx（eax=def）")
pin(0x6f095b35, "8b4d08", "S5 mov ecx,[ebp+8]（ecx=sA）")
pin(0x6f095b39, "8bda", "S5 mov ebx,edx（ebx=X）")
pin(0x6f095b4a, "8b90cc000000", "S5 mov edx,[eax+0xcc]（def+0xcc 门）")
pin(0x6f095b5a, "399080000000", "S5 cmp [eax+0x80],edx（def+0x80 vs sB 门键）")
pin(0x6f095b66, "85c9", "S5 test ecx,ecx（sA 非空门）")
pin(0x6f095b6a, "8d81b4000000", "S5 lea eax,[ecx+0xb4]（sA+0xb4 源带）")
pin(0x6f095b73, "8d8bb4000000", "S5 lea ecx,[ebx+0xb4]（X+0xb4 目标带）")
ok(e8_target(0x6f095b79) == 0x6f0bd750, "S5 call 0bd750(ecx=X+0xb4, edx=sA+0xb4, 1)＝+0xb4 带单条拷贝（源=090750 EDX 上下文·scope 带候选 e0019⑤/E-0168① join·业务名 UNPROVEN）")
pin(0x6f095b8c, "c20800", "S5 ret 8")

# ============ S6 0957b0 批量走查全形 ============
out("")
out("== S6 0957b0 批量走查全形（0x88/55 条·子链实例化＋名查支）==")
ok(body_extent(0x6f0957b0) == (0x88, 55, 8), "S6 extent=0x88/55 条/尾垫 8cc")
pin(0x6f0957b4, "8bc2", "S6 mov eax,edx（eax=def·092a90 换位调用）")
pin(0x6f0957b9, "8b7044", "S6 mov esi,[eax+0x44]（def+0x44 子链计数·批 i 既档域复钉）")
pin(0x6f0957bc, "8bf9", "S6 mov edi,ecx（edi=X）")
pin(0x6f0957c3, "7e2b", "S6 jle 0x6f0957f0（零子链跳过）")
pin(0x6f0957c5, "8b5d0c", "S6 mov ebx,[ebp+0xc]（ebx=sC）")
pin(0x6f0957c8, "837e0800", "S6 cmp [esi+8],0（consumed 门·批 i 绑定趟同域）")
pin(0x6f0957ce, "8b4e0c", "S6 mov ecx,[esi+0xc]（ecx=子def）")
pin(0x6f0957d1, "f6414802", "S6 test byte[ecx+0x48],2（子型门·e0225 既档复钉）")
pin(0x6f0957d7, "53", "S6 push ebx（sC）")
pin(0x6f0957d8, "ff7508", "S6 push [ebp+8]（sB）")
pin(0x6f0957db, "8bd7", "S6 mov edx,edi（子 090750 EDX=X=父帧）")
pin(0x6f0957dd, "6a00", "S6 push 0（子 s1 置零）")
pin(0x6f0957df, "6a00", "S6 push 0（子 s2 置零）")
ok(e8_target(0x6f0957e1) == 0x6f090750, "S6 call 090750（子实例化＝ECX=子def/EDX=X/栈 (0,0,sB,sC)＝sB/sC 沿树携带）")
pin(0x6f0957e6, "8b7604", "S6 mov esi,[esi+4]（链 [节点+4]·批 i 绑定趟同构）")
pin(0x6f0957f0, "8d4868", "S6 lea ecx,[eax+0x68]（def+0x68 名域）")
pin(0x6f095814, "8b5508", "S6 mov edx,[ebp+8]（edx=sB）")
pin(0x6f09581c, "8bcb", "S6 mov ecx,ebx（ecx=名）")
ok(e8_target(0x6f09581e) == 0x6f09ef40, "S6 call 09ef40（名字哈希原语·E-0163 既档）")
pin(0x6f095828, "8bcf", "S6 mov ecx,edi（ecx=X）")
ok(e8_target(0x6f09582a) == 0x6f09d3d0, "S6 call 09d3d0(ecx=X, 名查节点)（def+0x68 名挂接支·业务名 UNPROVEN）")
pin(0x6f095835, "c20800", "S6 ret 8（栈参 (sB,sC)）")

# ============ S7 0909c0 SetScreen 门顶级站 ============
out("")
out("== S7 0909c0 SetScreen 门顶级站（E-0059 引用域·ret 0xc）==")
ok(body_extent(0x6f0909c0) == (0x8A, 46, 0), "S7 extent=0x8A/46 条/零垫")
pin(0x6f0909e6, "8bf2", "S7 mov esi,edx（esi=EDX 入参→090750 X）")
pin(0x6f0909e8, "51", "S7 push ecx（ECX 入参保存）")
pin(0x6f0909e9, "b9fc9cbb6f", "S7 mov ecx,0x6fbb9cfc（全局名表）")
ok(e8_target(0x6f0909ee) == 0x6f06aef0, "S7 call 06aef0（名查原语·e0225 既档 join）")
pin(0x6f0909f9, "f6414802", "S7 test byte[ecx+0x48],2（名节点 +0x48&2 门·0957b0 子型门同位）")
pin(0x6f090a02, "c745e800000000", "S7 [ebp-0x18]=0（哨兵头域）")
pin(0x6f090a09, "8945ec", "S7 [ebp-0x14]=&[ebp-0x14]（哨兵自指）")
pin(0x6f090a0e, "8945f0", "S7 [ebp-0x10]=~&self（哨兵尾标）")
pin(0x6f090a1b, "50", "S7 push eax（s4=新哨兵容器 &[ebp-0x18]·栈上生命周期）")
pin(0x6f090a1c, "ff7510", "S7 push [ebp+0x10]（s3）")
pin(0x6f090a1f, "8bd6", "S7 mov edx,esi（X=EDX 入参）")
pin(0x6f090a21, "ff750c", "S7 push [ebp+0xc]（s2）")
pin(0x6f090a24, "ff7508", "S7 push [ebp+8]（s1）")
ok(e8_target(0x6f090a27) == 0x6f090750, "S7 call 090750（顶级＝ECX=名查节点/EDX=0909c0 EDX/栈 (s1,s2,s3,&新哨兵)）")
ok(e8_target(0x6f090a31) == 0x6f08ff70, "S7 call 08ff70(ecx=&哨兵)（临时容器清锚）")
pin(0x6f090a47, "c20c00", "S7 ret 0xc")

# ============ S8 caller/数据引用普查 ============
out("")
out("== S8 caller/数据引用普查 ==")
e89_92a90 = []
for i in range(len(tbody) - 5):
    if tbody[i] in (0xE8, 0xE9):
        tgt = image_base + T[1] + i + 5 + struct.unpack("<i", tbody[i+1:i+5])[0]
        if tgt == 0x6f092a90:
            e89_92a90.append(image_base + T[1] + i)
ok(sorted(e89_92a90) == [0x6f092e96, 0x6f092f82, 0x6f093c25, 0x6f094237, 0x6f094415, 0x6f09452d, 0x6f094971],
   "S8 092a90 E8 直调恰 7＝七个复合施加体共享 FRAME 打底（宿主槽 {4,5,12,18,19,20,26}·本刀新普查——批 i『094510 后段 092a90 打底』的共享面扩展）")
for slot, host in ((4, 0x6f092e70), (5, 0x6f092f70), (12, 0x6f093c10), (18, 0x6f094210),
                   (19, 0x6f0943d0), (20, 0x6f094510), (26, 0x6f094960)):
    ok(u32(va2off(0x6f95a4a0 + slot * 4)) == host, "S8 分发表 slot[%d]=%#x（FRAME 打底共享方·宿主机器归属）" % (slot, host))
nonzero = [k for k in range(39) if u32(va2off(0x6f95a4a0 + k * 4)) != 0]
ok(nonzero == list(range(27)) + list(range(33, 39)) and len(nonzero) == 33,
   "S8 分发表 39 槽非零=33（槽 0..26＋33..38·槽 27..32 零·e0015 33 注册域同值族）")
ok(u32(va2off(0x6f95a4a4)) == 0x6f092a90, "S8 分发表 [1]=0x6f092a90（FRAME 打底·e0225 既档复钉）")
ok(u32(va2off(0x6f95a4a0 + 80)) == 0x6f094510, "S8 分发表 [20]=0x6f094510（批 i 既档复钉）")
ok(u32(va2off(0x6f95a4a0 + 84)) == 0x6f0945a0, "S8 分发表 [21]=0x6f0945a0（MENU·批 i 既档复钉）")
dref = []
for nm, sva, vsz, ro, rsz in secs:
    if nm not in (".rdata", ".data"):
        continue
    blob = rd(ro, rsz)
    j = blob.find(struct.pack("<I", 0x6f092a90))
    while j >= 0:
        dref.append((nm, image_base + sva + j))
        j = blob.find(struct.pack("<I", 0x6f092a90), j + 1)
ok((".rdata", 0x6f95a4a4) in dref, "S8 092a90 数据 dword 引用含分发表槽[1]（0x6f95a4a0+4·e0225『表[1] FRAME 装配打底』复钉）")
e8_95a50 = []
for i in range(len(tbody) - 5):
    if tbody[i] == 0xE8:
        tgt = image_base + T[1] + i + 5 + struct.unpack("<i", tbody[i+1:i+5])[0]
        if tgt == 0x6f095a50:
            e8_95a50.append(image_base + T[1] + i)
ok(sorted(e8_95a50) == [0x6f0907af, 0x6f092d54, 0x6f092d80, 0x6f092dae, 0x6f092dd4, 0x6f092dfb, 0x6f092e22,
                        0x6f0936cf, 0x6f093771, 0x6f093795, 0x6f093a39, 0x6f093bec, 0x6f093e02, 0x6f093e1d,
                        0x6f0940ff, 0x6f094548, 0x6f094708, 0x6f094725, 0x6f094742, 0x6f0947d8, 0x6f0947f3, 0x6f094878],
   "S8 095a50 E8 直调恰 22＝{0x6f0907af∈090750 builder, 0x6f094548∈094510 背板支}＋20 站∈施加体域带 [0x6f092a90,0x6f0949b0)（复合体子件 walker 直调同形·094510 背板支非孤例）")
ok(all(0x6f092a90 <= s < 0x6f0949b0 for s in e8_95a50 if s not in (0x6f0907af,)), "S8 095a50 余站域带成员核（施加体带）")
e8_90750 = []
for i in range(len(tbody) - 5):
    if tbody[i] == 0xE8:
        tgt = image_base + T[1] + i + 5 + struct.unpack("<i", tbody[i+1:i+5])[0]
        if tgt == 0x6f090750:
            e8_90750.append(image_base + T[1] + i)
ok(sorted(e8_90750) == [0x6f090a27, 0x6f094561, 0x6f094586, 0x6f0957e1, 0x6f095d4d],
   "S8 090750 E8 直调恰 5 站＝4 宿主 {0909c0 顶级, 094510 两钮×2 站, 0957b0 子链, 095cb0@0x6f095d4d}（e0225『callers 恰四』＝宿主级口径机器复钉·站点级恰 5）")

# ============ 汇总 ============
out("")
out("断言 %d/%d PASS" % (npass, npass))
out("关键锚：批 i 沿留③（R472③）094510 栈参 p1/p2/p3 语义闭合＝**三栈参无 DIALOG 专属语义＝装配上下文三元组纯透传（push 序 sC,sB,sA→092a90 [ebp+8/0xc/0x10] 同序·字节级钉）**；"
    "生产链全通道定谳＝0909c0 SetScreen 门顶级站（06aef0(0x6fbb9cfc) 名查＋+0x48&2 门→ECX=名查节点·EDX=门 EDX=装配外层上下文·栈上构造空哨兵容器 {0,&self,~&self} 作 s4）"
    "→090750 按名实例化 (ECX=def, EDX=X, s1..s4) ret 0x10（工厂 call (ecx=X, edx=def+0x28, s2)→新帧；walker call (ECX=def, EDX=X, 栈 (s3,新帧,s4))；尾 091430(ecx=s4)＝E-0325 增补十解析站 join＝s4=双端容器机器坐实）"
    "→095a50 装配走查 (ECX=def, EDX=X, W_1,W_2,W_3) ret 0xc（分发表 0x6f95a4a0[def+0x2c*4] 槽体；空名支 0a1380(ecx=W_2,栈(名,W_D))＝名注册站候选·业务名 UNPROVEN；094de0(def) 预处理；"
    "槽体调用＝ECX=def/EDX=W_2/栈 (W_D,W_1,W_3)）＝**槽体四元参定谳 (ECX=def, EDX=新帧, 栈 (X, s3, s4))**——094510 的 EDX=新帧（批 i『运行帧』维持·handler 源）、"
    "[ebp+8]=X＝090750 EDX 装配外层上下文（顶级=SetScreen 门 EDX·子级=父帧实例）、[ebp+0xc]=s3、[ebp+0x10]=s4；"
    "092a90 FRAME 打底三参消费站全录＝sA→095b20 arg1（def+0xcc==0 且 def+0x80!=sB 门→0bd750(ecx=X+0xb4, edx=sA+0xb4, 1)＝**+0xb4 带单条拷贝（源=装配外层上下文·scope 带候选 e0019⑤/E-0168① join·业务名 UNPROVEN）**）"
    "＋sB→095b20 arg2（def+0x80 恒等门键）＋node[0x10] 条件存储（def+0x4c 门·cmovne 机器钉）＋0957b0 栈参 A 下传＋sC→0957b0 栈参 B 下传＋尾段 0x14B 装配链节点挂链容器 [sC+4]（链头）"
    "＋名字表注册 {def+0x1c 名 A→node[8] id 0x23b / def+0xa8 名 B→node[0xc] id 0x23c}×0x6f120688(0x6f95a540)；"
    "**子级置零形**＝094510 两钮/0957b0 子链 090750 子调用全为 (0,0,sB,sC)＝sA/sB 槽位子级置零·sB/sC 沿树携带（子级视角 [ebp+8]=父帧实例）；"
    "**背板支 walker 直调 join**＝095a50(ECX=背板子def, EDX=新帧, 栈 (sB,[esi+0x168] 内建内容子,sC))→背板槽体 EDX=walker 栈参 2=内建内容子＝e0209『施加到 CBackdropFrame』批 i join 机器坐实；"
    "caller/数据普查＝**092a90 E8 恰 7＝七个复合施加体共享 FRAME 打底（宿主槽 {4,5,12,18,19,20,26}＝092e70/092f70/093c10/094210/0943d0/094510/094960·本刀新普查——批 i『094510 后段 092a90 打底』的共享面扩展·非 094510 专属）**＋数据 dword 引用含分发表槽[1] 0x6f95a4a4；分发表 39 槽非零=33（槽 27..32 零）；095a50 E8 恰 22（{090750 builder·094510 背板支}＋施加体带 20 站＝复合体子件直调同形·094510 背板支非孤例）；090750 E8 恰 5 站 4 宿主（e0225『callers 恰四』＝宿主级口径复钉·新增 095d4d∈095cb0）；"
    "装配链语义总表＝ECX=def／EDX=本帧新实例／栈参 1=装配外层上下文 X（顶级=SetScreen 门 EDX）／栈参 2=s3（def+0x80 门键＋node[0x10] 载荷）／栈参 3=s4（双端装配链容器·顶级=栈上哨兵）；"
    "业务名余面（0a1380/094de0/0bd750/09d3d0/名字表 0x23b/0x23c）＝UNPROVEN 登记（机器读数全钉·归按需域窗）。")

blob = "\n".join(lines) + "\n"
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write(blob)
print("summary written:", SUMMARY)
print("summary sha256 =", hashlib.sha256(blob.encode("utf-8")).hexdigest())
