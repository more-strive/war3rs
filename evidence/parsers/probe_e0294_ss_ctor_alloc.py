#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0294_ss_ctor_alloc.py — E-0294 增补（FONT-EV3）·CScoreScreen 装配宿主前置取证探针 v1（2026-12-10 字体线纯取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
面（E-0294 FONT-W2 消费注记沿留「站带基 [this+0x1a4]/宿主表指针六偏移分配方＝CScoreScreen ctor 未定位」收口）：
  ① ctor 定谳＝FUN_6f2a8440（查库先行命中 E-0013 构建器全表/E-0020 构造包装表/E-0016 伪码/E-0166 e166d raw；
    本窗汇编级钉死：体界 [0x6f2a8440,0x6f2a8a4a) len=1546、序言 55 8b ec、尾 ret 4；唯一 E8 caller=薄壳
    FUN_6f2a39e0 @0x6f2a3a32）。E-0166 事实⑥ 两屏构造体零按名建帧（生效档唯一帧源）互证。
  ② 分配方定谳＝ctor 内九容器构造期全量 grow（非惰建）：容器头 12B={capacity,count,base}（FUN_6f2dfd80
    `mov [ebx],eax` 容量写＋`mov [ebx+8],eax` 基址写——**基址写站形＝容器头 disp8，[reg+0x1a4] disp32 普查
    按构造漏检**＝FONT-EV2 负结论机理）；站带容器＝&this+0x19c {cap +0x19c,count +0x1a0,base +0x1a4}，
    grow=FUN_6f2e54e0(0xc) @0x6f2a8686（FUN_6f2dfd80 重分配 tag .?AUPlayerScoreData@@＋FUN_6f2a9390 逐槽
    构造）；六宿主表 (+0x1b0/+0x200/+0x20c/+0x230/+0x23c/+0x248) grow 站逐站钉死＋RTTI tag 族
    （E-0060 扩容族 11/11 闭合消费）；站带预编号环 12×0x6c=0x510、station+0x10=i+1。
  ③ 类身份辅助面＝双 vtable 写（主表 0x6f984aac/次表 0x6f984b94 imm 钉）；COL1 off=0/COL2 off=0xb4 同 TD
    .?AVCScoreScreen@@；CHD 六基链（CFrame→CLayer→CObserver→TRefCnt＋CLayoutFrame pmd disp=0xb4）＝
    **次表 9 槽＝CLayoutFrame 基类 vftable**（E-0064 vtables 摘要「次表 RTTI=.?AVCModelCinematic@@」勘误
    候选——探针表尾取到邻接下表 CModelCinematic COL @0x6f984bb8，机理在档归归属窗）；薄壳 Ordinal_401
    (0x290, CScoreScreen.h @0x6f984a58, 行 0x141)；槽55 纯虚表可达（E8 caller=0＋vtable[55]=0x6f2bed30
    直读）；+0x1a4 disp32 全库普查 114 站（本窗口径）与带界事实。
  ④ PlayerScoreData 站记录元素 ctor＝FUN_6f2a9390：+0x00..+0x2c 十二 u32 清零＋RCString@+0x30（头
    0x6f952f7c＋FUN_6f051310 空串）＋四 int 数组三元组 {used +0x3c/48/54/60, cap +0x40/4c/58/64(4/5/6/6),
    ptr +0x44/50/5c/68}（FUN_6f0e5c60 容量分配＋FUN_6f7716ba 清零）——与 FONT-EV2 站记录 +0x44/+0x50/
    +0x5c/+0x68「值指针」逐位对合（FONT-W2 机械对拍勘正闭合）；FUN_6f2dfd80 缩容路成员释放序在档。
双跑 --write 同 sha256 / --check 逐字节一致。用法：python -I probe_e0294_ss_ctor_alloc.py [--write|--check]
"""
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0294-ss-ctor-alloc.txt")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

OUT, COUNT = [], [0, 0]
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
CTOR = 0x6F2A8440
CTOR_END = 0x6F2A8A4A
SHELL = 0x6F2A39E0
SHELL_END = 0x6F2A3A5D
BAND_GROW = 0x6F2E54E0
BAND_GROW_END = 0x6F2E558D
RESERVE = 0x6F2DFD80
ELEM_CTOR = 0x6F2A9390
SS55 = 0x6F2BED30
VT_MAIN = 0x6F984AAC
VT_SECOND = 0x6F984B94


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


data = open(GAME, "rb").read()
check(hashlib.sha256(data).hexdigest() == GAME_SHA, "Game.dll sha256 == %s" % GAME_SHA)

e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
IMAGEBASE = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
tbl = e_lfanew + 24 + optsz
SECS = []
for i in range(nsec):
    s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
    vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
    SECS.append((name, IMAGEBASE + va, vsize, raw, rsize))
TEXT = [s for s in SECS if s[0] == ".text"][0]
_, T_VA, T_VSIZE, T_RAW, T_RSIZE = TEXT
T_N = min(T_VSIZE, T_RSIZE)
SEGB = data[T_RAW:T_RAW + T_N]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def bytes_at(va, n):
    o = off(va)
    return None if o is None else data[o:o + n]


def func_end(entry_va, max_bytes=0x20000):
    pos = off(entry_va)
    if pos is None:
        return None
    limit = min(pos + max_bytes, T_RAW + T_N)
    while pos < limit:
        if data[pos] == 0xCC:
            return T_VA + (pos - T_RAW)
        ins = next(iter(MD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            return T_VA + (pos - T_RAW)
        pos += ins.size
    return T_VA + (pos - T_RAW)


def disasm_range(entry, end):
    return list(MD.disasm(bytes_at(entry, end - entry), entry))


def stn(site, expect_bytes, note):
    b = bytes_at(site, len(expect_bytes) // 2)
    check(b == bytes.fromhex(expect_bytes), "%s @0x%08x = %s" % (note, site, expect_bytes))


def ins_at(site):
    return next(iter(MD.disasm(bytes_at(site, 16), site)), None)


def op(site, mnem, frag, note):
    ins = ins_at(site)
    ok = ins is not None and ins.mnemonic == mnem and frag in ins.op_str
    check(ok, "%s @0x%08x: %s %s" % (note, site, mnem, ins.op_str if ins else "?"))
    return ok


def call_target(site):
    ins = ins_at(site)
    if ins is None or ins.mnemonic != "call":
        return None
    return int(ins.op_str.replace("0x", ""), 16)


def e8_sites(target):
    out = []
    i = SEGB.find(b"\xe8")
    while i >= 0:
        if i + 5 <= T_N:
            site = T_VA + i
            if site + 5 + struct.unpack_from("<i", SEGB, i + 1)[0] == target:
                out.append(site)
        i = SEGB.find(b"\xe8", i + 1)
    return out


def read_dword(va):
    return struct.unpack("<I", bytes_at(va, 4))[0]


def cstr(va, maxlen=160):
    o = off(va)
    if o is None:
        return None
    end = data.find(b"\0", o, o + maxlen)
    return data[o:end].decode("ascii", "replace")


def disp32_write_sites(disp):
    """全 .text 扫描 mov r32,[reg+disp32]（89 /r mod2 含 SIB）与 mov [reg+disp32],imm32（C7 /0 mod2 含 SIB）"""
    out = []
    i = 0
    n = T_N
    while i < n - 6:
        b0 = SEGB[i]
        modrm = SEGB[i + 1]
        mod = modrm >> 6
        rm = modrm & 7
        if b0 == 0x89 and mod == 2:
            d = struct.unpack_from("<i", SEGB, i + 2)[0] if rm != 4 else struct.unpack_from("<i", SEGB, i + 3)[0]
            if d == disp:
                out.append(T_VA + i)
        elif b0 == 0xC7 and mod == 2 and (modrm >> 3) & 7 == 0:
            d = struct.unpack_from("<i", SEGB, i + 2)[0] if rm != 4 else struct.unpack_from("<i", SEGB, i + 3)[0]
            if d == disp:
                out.append(T_VA + i)
        i += 1
    return out


def col_fields(col_va):
    sig, o, cdoff, td, cd, selfp = struct.unpack("<IIIIII", bytes_at(col_va, 24))
    return sig, o, cdoff, td, cd, selfp


say("=" * 96)
say("E-0294 增补（FONT-EV3 2026-12-10）CScoreScreen 装配宿主前置取证（ctor 定谳＋分配方九容器＋RTTI/CHD 辅助面）探针摘要")
say("对象: Game.dll sha256 %s" % GAME_SHA)
say("查库先行命中: E-0013 构建器全表（屏12 CScoreScreen 0x290 FUN_6f2a8440 薄壳 0x6f2a39e0）＋E-0020 构造包装表")
say("  （ScoreScreen 11 调用面/calls 清单/尾组定名）＋E-0016 伪码＋E-0166 e166d raw（真构造体 FUN_6f2a8440 伪码＋")
say("  事实⑥ 两屏构造体零按名建帧）＋E-0060 扩容族 11/11（RTTI tag 族/PlayerScoreData 108B/12 槽坐实）＋")
say("  E-0064 vtables/overrides（主表 0x6f984aac 57槽 RTTI/槽55=0x6f2bed30/槽1·3·21）＋E-0002 PDB CScoreScreen.cpp。")
say("本窗净新增＝九容器头字段映射字节级＋分配站时机＋disp8 漏检机理＋COL/CHD 次表归属裁决。")
say("=" * 96)

say("")
say("## 面① ctor 体界与唯一 caller（薄壳工厂链）")
stn(0x6F2A8440, "558bec", "FUN_6f2a8440 序言 = push ebp; mov ebp,esp（55 8b ec 形）")
ce = func_end(CTOR)
check(ce == CTOR_END, "FUN_6f2a8440 体界 [0x6f2a8440,0x6f2a8a4a) len=1546（实测 end=0x%08x）" % ce)
stn(0x6F2A8A47, "c20400", "ctor 尾站 ret 4 @0x6f2a8a47")
stn(0x6F2A8457, "a174a7b66f", "cookie 读站 mov eax,[0x6fb6a774] @0x6f2a8457（/GS cookie DAT_6fb6a774）")
callers = e8_sites(CTOR)
check(callers == [0x6F2A3A32], "ctor E8 caller 全库恰 1 站 = 0x6f2a3a32（实测 %s）" % [hex(s) for s in callers])

say("")
say("## 面② 薄壳 FUN_6f2a39e0（屏幕工厂链构造包装调用端，E-0013/E-0011 表对合）")
se = func_end(SHELL)
check(se == SHELL_END, "FUN_6f2a39e0 体界 [0x6f2a39e0,0x6f2a3a5d) len=125（实测 end=0x%08x）" % se)
stn(SHELL, "558bec", "薄壳序言 55 8b ec")
op(0x6F2A3A14, "push", "0x290", "对象大小 0x290 压栈")
op(0x6F2A3A0F, "push", "0x6f984a58", "源锚串地址压栈")
op(0x6F2A3A0A, "push", "0x141", "断言行 0x141(=321) 压栈")
op(0x6F2A3A08, "push", "0", "第四参 0 压栈")
check(call_target(0x6F2A3A19) == 0x6F120628, "薄壳分配站 call 0x6f120628 @0x6f2a3a19 = Storm!401（Ordinal_401）")
op(0x6F2A3A2B, "test", "eax, eax", "分配失败门 test eax,eax @0x6f2a3a2b")
check(call_target(0x6F2A3A32) == CTOR, "构造包装调用站 call 0x6f2a8440 @0x6f2a3a32（ecx=new, push esi=屏参数）")
stn(0x6F2A3A46, "c20400", "薄壳成功路 ret 4 @0x6f2a3a46")
stn(0x6F2A3A5A, "c20400", "薄壳失败路 ret 4 @0x6f2a3a5a")
H_ANCHOR = "d:\\buildserver\\3\\work-git\\warcraft3-repository\\war3\\source\\glue\\CScoreScreen.h"
check(cstr(0x6F984A58) == H_ANCHOR, "0x6f984a58 源锚串 = %r（E-0002 PDB glue 子系统对合）" % H_ANCHOR)

say("")
say("## 面③ ctor 双 vtable 写站（主表＋0xb4 次表；E-0064 表地址对合）")
stn(0x6F2A8486, "c706ac4a986f", "主表写站 mov [esi],0x6f984aac @0x6f2a8486")
stn(0x6F2A848C, "c786b4000000944b986f", "次表写站 mov [esi+0xb4],0x6f984b94 @0x6f2a848c")
check(read_dword(VT_MAIN - 4) == 0x6FA81AC8, "主表 COL 槽 vftable[-1]=0x6fa81ac8")
check(read_dword(VT_SECOND - 4) == 0x6FA81B24, "次表 COL 槽 vftable[-1]=0x6fa81b24")

say("")
say("## 面④ 分配方定谳＝站带容器（头 &this+0x19c；count +0x1a0 / base +0x1a4 / cap +0x19c）")
stn(0x6F2A84E7, "c786a401000000000000", "ctor 零初始化站 mov [esi+0x1a4],0 @0x6f2a84e7（disp32 C7 形；带外站，见面⑧）")
stn(0x6F2A84DD, "c786a001000000000000", "count 域零初始化 mov [esi+0x1a0],0 @0x6f2a84dd")
stn(0x6F2A84FB, "c786ac01000000000000", "宿主表A count 域零初始化 mov [esi+0x1ac],0 @0x6f2a84fb")
op(0x6F2A867E, "push", "0xc", "站带 grow 实参 0xc(=12 站) 压栈 @0x6f2a867e")
stn(0x6F2A8680, "8d8e9c010000", "容器头 lea ecx,[esi+0x19c] @0x6f2a8680（thiscall this=&count-4）")
check(call_target(0x6F2A8686) == BAND_GROW, "站带 grow 站 call 0x6f2e54e0 @0x6f2a8686（构造期＝分配时机定谳）")
bg_end = func_end(BAND_GROW)
check(bg_end == BAND_GROW_END, "FUN_6f2e54e0 体界 [0x6f2e54e0,0x6f2e558d) len=173（实测 end=0x%08x）" % bg_end)
stn(BAND_GROW, "558bec", "FUN_6f2e54e0 序言 55 8b ec")
op(0x6F2E5510, "cmp", "esi, dword ptr [ebx + 4]", "count 门 cmp n,[ebx+4]（头+4=+0x1a0）@0x6f2e5510")
check(call_target(0x6F2E553B) == RESERVE, "容量预留站 call 0x6f2dfd80 @0x6f2e553b（FUN_6f2dfd80=PlayerScoreData 重分配体）")
stn(0x6F2E5550, "6bcf6c", "元素步长站 imul ecx,edi,0x6c @0x6f2e5550（0x6cB/站＝FONT-EV2 站取器 join）")
check(call_target(0x6F2E5562) == ELEM_CTOR, "逐槽构造站 call 0x6f2a9390 @0x6f2e5562（旧 count→n 每站元素 ctor）")
stn(0x6F2E5576, "897304", "count 写站 mov [ebx+4],esi @0x6f2e5576（disp8 形）")

say("")
say("## 面⑤ FUN_6f2dfd80＝站带容量预留/重分配体（基址写站 disp8 漏检机理铁证）")
stn(0x6F2DFE3A, "68949db86f", "重分配类型标签 push 0x6fb89d94 @0x6f2dfe3a")
check(cstr(0x6FB89D94) == ".?AUPlayerScoreData@@", "0x6fb89d94 tag = .?AUPlayerScoreData@@（E-0060 108B 槽类型名 join）")
stn(0x6F2DFE35, "6bf06c", "重分配字节数站 imul esi,eax,0x6c @0x6f2dfe35（n×0x6c）")
stn(0x6F2DFE3F, "8903", "容量写站 mov [ebx],eax @0x6f2dfe3f（头+0=+0x19c ← n；容器头第一域=capacity 定谳）")
check(call_target(0x6F2DFE43) == 0x6F12062E, "扩容主路 call 0x6f12062e @0x6f2dfe43 = Storm!405 realloc（AUDIO-EV5 同族先例）")
stn(0x6F2DFE48, "894308", "基址写站 mov [ebx+8],eax @0x6f2dfe48（头+8=+0x1a4 ← 新基；disp8 形＝[reg+0x1a4] disp32 普查按构造漏检）")
check(call_target(0x6F2DFE5C) == 0x6F120628, "失败回落 call 0x6f120628 @0x6f2dfe5c = Storm!401 分配")
stn(0x6F2DFE64, "894308", "回落基址写站 mov [ebx+8],eax @0x6f2dfe64")
check(call_target(0x6F2DFEA8) == 0x6F2A9250, "旧站搬运站 call 0x6f2a9250 @0x6f2dfea8（PlayerScoreData 复制）")
stn(0x6F2DFF59, "c20400", "FUN_6f2dfd80 尾 ret 4 @0x6f2dff59")
say("  缩容/搬运路成员释放序（+0x68/+0x5c/+0x50/+0x44 四指针 Storm!403 0x6f1205ce tag 0x6fb7e3dc ＋ +0x30 串")
say("  FUN_6f050a40）：0x6f2dfeb0(0x68)→0x6f2dfed1(0x5c)→0x6f2dfeeb(0x50)→0x6f2dff05(0x44)→0x6f2dff24(+0x30)。")
stn(0x6F2DFEB0, "8b441768", "释放读站 mov eax,[edi+edx+0x68] @0x6f2dfeb0（站记录四值指针域 join FONT-EV2）")
stn(0x6F2DFF1F, "8d4a30", "串析构取址 lea ecx,[edx+0x30] @0x6f2dff1f（RCString 成员）")

say("")
say("## 面⑥ 站带预编号环（12×0x6c=0x510；station+0x10=i+1）")
op(0x6F2A8870, "mov", "eax, dword ptr [esi + 0x1a4]", "站带基读站 mov eax,[esi+0x1a4] @0x6f2a8870（环基）")
stn(0x6F2A887E, "c7400401000000", "站+4=1 mov [eax+4],1 @0x6f2a887e（资格门初值域）")
stn(0x6F2A8885, "894810", "站+0x10=i+1 mov [eax+0x10],ecx @0x6f2a8885（预编号，ecx=edx+1）")
stn(0x6F2A89C7, "83c16c", "步长站 add ecx,0x6c @0x6f2a89c7")
stn(0x6F2A8A21, "81f910050000", "环界站 cmp ecx,0x510 @0x6f2a8a21")
check(12 * 0x6C == 0x510, "环域机械核算 12 站×0x6c=0x510（cmp 界对合）")
op(0x6F2A8A27, "jl", "0x6f2a8870", "回边站 jl 0x6f2a8870 @0x6f2a8a27")
check(call_target(0x6F2A88CB) == 0x6F2DF630, "站内 +0x23c[i] entry count grow→3 call 0x6f2df630 @0x6f2a88cb（ecx=&entry）")
check(call_target(0x6F2A88E9) == 0x6F0B50E0, "站内 +0x248[i] entry count grow→3 call 0x6f0b50e0 @0x6f2a88e9")
check(call_target(0x6F2A89AF) == 0x6F0B50E0, "站内 +0x1b0[i] entry count grow→5 call 0x6f0b50e0 @0x6f2a89af（帧槽[5] 计数）")
check(call_target(0x6F2A8A2F) == 0x6F0998E0, "ctor 尾站 call 0x6f0998e0 @0x6f2a8a2f（E-0020 尾组定名=标志位+键盘焦点安装）")

say("")
say("## 面⑦ 九容器构造期 grow 站全表（分配方字节级；容器头 12B={cap,count,base}＝面⑤定谳形）")
say("  （偏移三元组=(头,count,base)；grow helper ECX=&头；tag=E-0060 扩容族 RTTI 对合）")
stn(0x6F2A849B, "8dbe90010000", "容器头取址 lea edi,[esi+0x190] @0x6f2a849b（int 表头暂存 edi）")
stn(0x6F2A85CD, "8d9e34020000", "容器头取址 lea ebx,[esi+0x234] @0x6f2a85cd（TSFixedArray<CBackdropFrame*> 表头暂存 ebx）")
CT_ROWS = [
    (0x190, 0x194, 0x198, 0x6F060920, 0x6F2A866E, "push", "5", 0x6F2A8670, "mov", "ecx, edi",
     0x6F2A8672, 0x6FB7B868, ".I", "int[5] 表"),
    (0x1A8, 0x1AC, 0x1B0, 0x6F2E0440, 0x6F2A8698, "push", "edi", 0x6F2A8699, "lea", "ecx, [esi + 0x1a8]",
     0x6F2A869F, 0x6FB89DB4, ".?AV?$TSFixedArray@PAVCTextFrame@@@@", "TSFixedArray<CTextFrame*>"),
    (0x204, 0x208, 0x20C, 0x6F2DF7E0, 0x6F2A86F7, "push", "0xc", 0x6F2A86F9, "lea", "ecx, [esi + 0x204]",
     0x6F2A86FF, 0x6FB89DE4, ".PAVCModelFrame@@", "CModelFrame*[12]"),
    (0x1F8, 0x1FC, 0x200, 0x6F0B50E0, 0x6F2A8712, "push", "0xc", 0x6F2A8714, "lea", "ecx, [esi + 0x1f8]",
     0x6F2A871A, 0x6FB7D4E0, ".PAVCTextFrame@@", "CTextFrame*[12]"),
    (0x210, 0x214, 0x218, 0x6F2DF630, 0x6F2A8748, "push", "0xc", 0x6F2A874A, "lea", "ecx, [esi + 0x210]",
     0x6F2A8750, 0x6FB89E00, ".PAVCBackdropFrame@@", "CBackdropFrame*[12]"),
    (0x21C, 0x220, 0x224, 0x6F2DF630, 0x6F2A8763, "push", "0xc", 0x6F2A8765, "lea", "ecx, [esi + 0x21c]",
     0x6F2A876B, 0x6FB89E00, ".PAVCBackdropFrame@@", "CBackdropFrame*[12]"),
    (0x228, 0x22C, 0x230, 0x6F0B50E0, 0x6F2A877E, "push", "0xc", 0x6F2A8780, "lea", "ecx, [esi + 0x228]",
     0x6F2A8786, 0x6FB7D4E0, ".PAVCTextFrame@@", "CTextFrame*[12]"),
    (0x234, 0x238, 0x23C, 0x6F2E02C0, 0x6F2A8796, "push", "0xc", 0x6F2A8798, "mov", "ecx, ebx",
     0x6F2A879A, 0x6FB89E20, ".?AV?$TSFixedArray@PAVCBackdropFrame@@@@", "TSFixedArray<CBackdropFrame*>"),
    (0x240, 0x244, 0x248, 0x6F2E0440, 0x6F2A87DC, "push", "0xc", 0x6F2A87DE, "lea", "ecx, [esi + 0x240]",
     0x6F2A87E4, 0x6FB89DB4, ".?AV?$TSFixedArray@PAVCTextFrame@@@@", "TSFixedArray<CTextFrame*>"),
]
for hdr, cnt, base, helper, psite, pmnem, pfrag, csite, cmnem, cfrag, callsite, tag_va, tag, label in CT_ROWS:
    op(psite, pmnem, pfrag, "grow 实参（%s）" % label)
    op(csite, cmnem, cfrag, "容器头 this=%s @0x%08x" % (cfrag.replace("ecx, ", "").replace("edi", "[esi+0x190]头"), csite))
    tgt = call_target(callsite)
    check(tgt == helper, "grow 站 call FUN_%08x @0x%08x（容器 (+0x%x,+0x%x,+0x%x) %s）" % (helper, callsite, hdr, cnt, base, label))
    say("    -> (+0x%x,+0x%x,+0x%x) %s tag@0x%08x=%s" % (hdr, cnt, base, label, tag_va, tag))
op(0x6F2A872D, "push", "0xc", "重锻站实参（+0x204 容器第二 grow 块）")
op(0x6F2A872F, "lea", "ecx, [esi + 0x204]", "重锻站容器头 @0x6f2a872f")
check(call_target(0x6F2A8735) == 0x6F2DF7E0, "重锻站 call 0x6f2df7e0 @0x6f2a8735（+0x204 容器重复 grow 块＝编译器输出形态）")
for tag_va, tag in ((0x6FB7B868, ".I"), (0x6FB89DB4, ".?AV?$TSFixedArray@PAVCTextFrame@@@@"),
                    (0x6FB7D4E0, ".PAVCTextFrame@@"), (0x6FB89DE4, ".PAVCModelFrame@@"),
                    (0x6FB89E00, ".PAVCBackdropFrame@@"), (0x6FB89E20, ".?AV?$TSFixedArray@PAVCBackdropFrame@@@@")):
    check(cstr(tag_va) == tag, "tag 0x%08x = %s" % (tag_va, tag))
stn(0x6F2DF657, "894308", "FUN_6f2df630 基址写站 mov [ebx+8],eax @0x6f2df657（disp8 形通用机理第二证）")
say("  每站 int 表清零对（组基 load + store [eax+ecx*4]=0，i=[ebp+8]）：+0x200/+0x20c/+0x218/+0x224/+0x230 五表。")
for o, load_site, store_site in ((0x200, 0x6F2A88F5, 0x6F2A88FE), (0x20C, 0x6F2A8905, 0x6F2A890B),
                                 (0x218, 0x6F2A8912, 0x6F2A8918), (0x224, 0x6F2A891F, 0x6F2A8925),
                                 (0x230, 0x6F2A892C, 0x6F2A8932)):
    op(load_site, "mov", "dword ptr [esi + 0x%x]" % o, "int 表组基 load（+0x%x）" % o)
    stn(store_site, "c7048800000000", "int 表清零站 mov [eax+ecx*4],0 @0x%08x（+0x%x）" % (store_site, o))

say("")
say("## 面⑧ 槽55 绑定与可达性（E-0166③/FONT-EV2 对合）")
check(read_dword(VT_MAIN + 4 * 55) == SS55, "主表槽55 vtable[55]=0x6f2bed30（SCORE_SCREEN_TABLE const join 直读对合）")
check(read_dword(VT_MAIN + 4 * 1) == 0x6F2AE4E0, "主表槽1 = 0x6f2ae4e0（E-0064 覆写行对合）")
check(read_dword(VT_MAIN + 4 * 3) == 0x6F2D2950, "主表槽3 = 0x6f2d2950（E-0064 覆写行对合）")
check(read_dword(VT_MAIN + 4 * 21) == 0x6F2D7970, "主表槽21 = 0x6f2d7970（E-0064 覆写行对合）")
check(e8_sites(SS55) == [], "FUN_6f2bed30 E8 caller = 0（纯槽55 虚表可达；FONT-EV2 建站方唯一站 0x6f2bf5da 为其体内站，非 caller）")

say("")
say("## 面⑨ RTTI/COL/CHD 辅助面与次表归属裁决")
sig, offv, cdoff, td, cd, selfp = col_fields(0x6FA81AC8)
check(td == 0x6FB8A770, "COL1(0x6fa81ac8) td=0x6fb8a770")
check(offv == 0, "COL1 dwOffset=0（disp-0 完整对象）")
check(cstr(td + 8) == ".?AVCScoreScreen@@", "COL1 TD 名 = .?AVCScoreScreen@@")
sig2, offv2, cdoff2, td2, cd2, selfp2 = col_fields(0x6FA81B24)
check(td2 == 0x6FB8A770, "COL2(0x6fa81b24) td=0x6fb8a770（完整类 TD 同源）")
check(offv2 == 0xB4, "COL2 dwOffset=0xb4（次表位移＝ctor 写站 [esi+0xb4] join）")
nb = read_dword(cd + 8)
bca = read_dword(cd + 12)
check(cd == 0x6FA81ADC and nb == 6, "CHD 0x6fa81adc numBaseClasses=6（实测 %d @0x%08x）" % (nb, cd))
CHAIN = [("CScoreScreen", 5, None), ("CFrame", 4, None), ("CLayer", 2, None),
         ("CObserver", 1, None), ("TRefCnt", 0, None), ("CLayoutFrame", 0, 0xB4)]
for k, (nm, ncb, disp) in enumerate(CHAIN):
    bcd = read_dword(bca + 4 * k)
    btd = read_dword(bcd)
    bncb = read_dword(bcd + 4)
    pmd0 = read_dword(bcd + 8)
    ok = read_dword(bcd + 12) == -1 and read_dword(bcd + 16) == 0
    check(cstr(btd + 8) == ".?AV%s@@" % nm, "CHD base%d = %s（ncb=%d）" % (k, nm, bncb))
    check(bncb == ncb, "CHD base%d containedBases=%d" % (k, ncb))
    if disp is not None:
        check(pmd0 == disp, "CHD base%d CLayoutFrame pmd.memberDisplacement=0x%x（＝次表位移铁证）" % (k, disp))
SLOTS2 = [0x6F0A1F00, 0x6F0BD240, 0x6F2AD032, 0x6F0A2730, 0x6F0BCE10,
          0x6F0A26B0, 0x6F0BCE40, 0x6F0BCDF0, 0x6F0A1B70]
got2 = [read_dword(VT_SECOND + 4 * i) for i in range(9)]
check(got2 == SLOTS2, "次表 9 槽逐值 = %s（CLayoutFrame 基类 vftable 真身）" % [hex(v) for v in got2])
check(read_dword(0x6F984BB8) == 0x6FA800B8, "次表尾邻接 dword@0x6f984bb8 = 0x6fa800b8")
sig3, offv3, cdoff3, td3, cd3, selfp3 = col_fields(0x6FA800B8)
check(cstr(td3 + 8) == ".?AVCModelCinematic@@" and offv3 == 0,
      "邻接 COL(0x6fa800b8) = CModelCinematic off=0（＝E-0064 摘要「次表 RTTI」误取邻接下表 COL 机理；勘误候选归归属窗）")
check(read_dword(0x6F984BBC) == 0x6F031FB0, "CModelCinematic 主表 @0x6f984bbc slot0=0x6f031fb0（邻接在档）")

say("")
say("## 面⑩ +0x1a4 disp32 全库普查（本窗口径 89/C7 mod2 含 SIB）与带界事实")
sites = disp32_write_sites(0x1A4)
check(len(sites) == 114, "+0x1a4 disp32 写站总数 = 114（本窗机械口径；FONT-EV2 记 113＝口径差非事实矛盾）")
check(0x6F2A84E7 in sites, "ctor 零初始化站 0x6f2a84e7 在普查清单内（C7 86 形）")
check(CTOR < 0x6F2B0000, "ctor 0x6f2a8440 < FONT-EV2 扫描带起点 0x6f2b0000（负结论带域未覆盖 ctor 带——机理钉）")
BAND_LO, BAND_HI = 0x6F2B0000, 0x6F310000
inband = [s for s in sites if BAND_LO <= s < BAND_HI]
check(inband == sorted([0x6F2BBB8A, 0x6F2BD55C, 0x6F2DB717, 0x6F2E656C, 0x6F2E973F, 0x6F2EE6E9]),
      "带 [0x6f2b0000,0x6f310000) 内站清单 = 6 站逐值（实测 %s）" % " ".join(hex(s) for s in inband))
ld_end = func_end(0x6F2BD430)
check(ld_end == 0x6F2BD9F8, "宿主A FUN_6f2bd430（CLoading 槽55，E-0064 覆写行 join）体界 end=0x%08x" % ld_end)
check(0x6F2BD430 <= 0x6F2BD55C < ld_end, "0x6f2bd55c ∈ CLoading 槽55 体（他类玩家槽数组域）")
sw_end = func_end(0x6F2E6520)
check(sw_end == 0x6F2E6756, "宿主B FUN_6f2e6520（FONT-EV2 排除清单换屏族）体界 end=0x%08x" % sw_end)
check(0x6F2E6520 <= 0x6F2E656C < sw_end, "0x6f2e656c ∈ FUN_6f2e6520 体（换屏族他类字段）")
en_end = func_end(0x6F2E9660)
check(en_end == 0x6F2E9781, "宿主C FUN_6f2e9660（槽30 入场 thunk，E-0064③ join）体界 end=0x%08x" % en_end)
check(0x6F2E9660 <= 0x6F2E973F < en_end, "0x6f2e973f ∈ FUN_6f2e9660 体（入场态他类字段）")
db_end = func_end(0x6F2DB540)
check(0x6F2DB540 <= 0x6F2DB717 < db_end, "0x6f2db717 ∈ FUN_6f2db540 体（他类 float 域 imm=0x3d23d70a）")
say("  带内余两站 0x6f2bbb8a/0x6f2ee6e9＝宿主序言非 55 8b ec 未解析（前者 FONT-EV2 归 BN 邀请屏 FUN_6f2bbaf0 域）。")
say("  CScoreScreen 域零命中维持成立；分配方真基址写站＝FUN_6f2dfd80 [ebx+8] disp8（面⑤）——disp32 普查按构造不可见。")

say("")
say("## 面⑪ PlayerScoreData 站记录元素 ctor＝FUN_6f2a9390（E-0060 布局 join）")
ec_end = func_end(ELEM_CTOR)
check(ec_end == 0x6F2A9531, "FUN_6f2a9390 体界 [0x6f2a9390,0x6f2a9531) len=161（实测 end=0x%08x；尾 CC 填充至 0x6f2a9540 次函数）" % ec_end)
stn(ELEM_CTOR, "558bec", "元素 ctor 序言 55 8b ec")
op(0x6F2A93B7, "lea", "ecx, [edi + 0x30]", "RCString 成员取址 lea ecx,[edi+0x30] @0x6f2a93b7")
stn(0x6F2A9417, "c7017c2f956f", "串头写站 mov [ecx],0x6f952f7c @0x6f2a9417（RCString 空头）")
check(call_target(0x6F2A9431) == 0x6F051310, "串构造站 call 0x6f051310 @0x6f2a9431（FONT-EV2 站名串拷入原语 join）")
ARRAYS = [(0x3C, 0x40, 0x44, 4, 0x6F2A9450, 0x6F2A9455, 0x6F2A9468),
          (0x48, 0x4C, 0x50, 5, 0x6F2A948A, 0x6F2A948F, 0x6F2A94A2),
          (0x54, 0x58, 0x5C, 6, 0x6F2A94C4, 0x6F2A94C9, 0x6F2A94DC),
          (0x60, 0x64, 0x68, 6, 0x6F2A94FE, 0x6F2A9503, 0x6F2A9516)]
for used, cap, ptr, n, alloc_site, cap_site, zero_site in ARRAYS:
    stn(cap_site, "c747%02x%02x000000" % (cap, n), "cap 写站 mov [edi+0x%x],%d @0x%08x" % (cap, n, cap_site))
    check(call_target(alloc_site) == 0x6F0E5C60, "容量分配站 call 0x6f0e5c60 @0x%08x（cap=%d）" % (alloc_site, n))
    check(call_target(zero_site) == 0x6F7716BA, "数组清零站 call 0x6f7716ba @0x%08x（memset(ptr,0,cap*4)）" % zero_site)
check([a[3] for a in ARRAYS] == [4, 5, 6, 6], "四数组 cap 序列 = 4/5/6/6（E-0060「容量 4/5/6/6」逐值对合）")
check([a[0] for a in ARRAYS] == [0x3C, 0x48, 0x54, 0x60], "used 域序列 +0x3c/+0x48/+0x54/+0x60（E-0060 三元组序精确化）")
say("  三元组序对合：ptr 四域 +0x44/+0x50/+0x5c/+0x68 ＝ FONT-EV2 站记录「+0x44 int[4]/+0x50 int[5]/")
say("  +0x5c 值指针 int[5]/+0x68 int[6]」逐位对合（FONT-W2 机械对拍勘正闭合；used 域 +0x3c/+0x48/+0x54/+0x60 新扩）。")
check(call_target(0x6F2A9468) == 0x6F7716BA, "数组清零站 call 0x6f7716ba @0x6f2a9468（memset(ptr,0,cap*4)）")
stn(0x6F2A9530, "c3", "元素 ctor 尾 ret @0x6f2a9530")

say("")
say("## 汇总")
say("断言 %d / 失败 %d" % (COUNT[0], COUNT[1]))
say("查库引用（零重投）：E-0013/E-0020/E-0016/E-0166(e166d)/E-0060/E-0064/E-0011/E-0002/E-0061/E-0165EV 先例。")
say("本窗登记：docs/evidence/e0294.md 增补（FONT-EV3）＋本摘要＋探针；零 crates/ 零 REA job 零 War3.exe。")


def main():
    text = "\n".join(OUT) + "\n"
    if "--write" in sys.argv:
        with io.open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print("written %s sha256 %s (%d bytes)" % (SUMMARY, h1, len(text.encode("utf-8"))))
    else:
        old = io.open(SUMMARY, "r", encoding="utf-8", newline="").read() if os.path.exists(SUMMARY) else ""
        oldn = old.replace("\r\n", "\n")
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        h2 = hashlib.sha256(oldn.encode("utf-8")).hexdigest()
        ok = h1 == h2
        print("check %s (new %s vs on-disk %s)" % ("MATCH" if ok else "MISMATCH", h1[:16], h2[:16]))
        sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
