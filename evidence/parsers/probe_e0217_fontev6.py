#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0217_fontev6.py — E-0217 增补（FONT-EV6）·六沿留清账探针 v1（2026-12-17 字体线纯取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
六面（e0217.md 2026-12-11 FONT-EV5 增补尾「未决沿留（新登记）」原文逐项）：
  ① d8a80 级联链 [cur+0x1c]（链对三）与链对一/二/四各自列表身份——CHARCODEDESC（0x40B cell，TD .?AUCHARCODEDESC@@）
     四链对＝Storm TSExplicitList 链框，由各链头「加数 A」（头+0，链框在节点内的偏移常量）决定归属：
       P1 {+4 fwd,+8 bwd}  A=4   cache#3 哈希桶链（桶头 12B，FUN_6f0da3b0 写 A=4）
       P2 {+0xc,+0x10}    A=0xc TSHashTable<CHARCODEDESC> 表级全节点链（头=CGxFont+0x44 表的 +4，FUN_6f0d3e90 写 A=0xc）
       P3 {+0x18,+0x1c}   A=0x18 行链（头=TEXTURECACHEROW+4，FUN_6f0dfd10 写 A=0x18）——[cur+0x1c]=bwd=右邻（列号更大）
       P4 {+0x20,+0x24}   A=0x20 LRU（头=CGxFont+0x94，CGxFont ctor FUN_6f0d4300 写 A=0x20）
     编码：框 = (id==0 ? &头+4 : A+id)；头 {A, fwd, bwd}，空态 {A, &头+4, ~&头+4}；正向域存框绝对址、反向域存节点 id
     （=框−A），≤0＝~地址哨兵；detach 惯用语 prev = next.bwd 反推 A（与 E-0281 事实⑯ 同族）。
     行链方向：头 fwd(row+8)=最右 cell、头 bwd(row+0xc)=X=最左 cell；9040=左隙（左邻无则 = lo）、9020=右隙（右邻无则 0xff−hi）。
  ② ded50 链节点对象身份——CGxFont+8 链（A=8，节点框 {+8 fwd,+0xc bwd}）节点＝CGxString（0x8C，TD .?AUCGxString@@，
     初始化体 FUN_6f0d4400）；注册站＝FUN_6f0da630 头插（[str+0x44]=font 后）；+0x7c 槽位掩码（d7e30 `or`，源＝发射体出参）、
     +0x80 失效旗（ded50→e0ac0 置 1；dee20/dee80 见 1 即重跑 d7e30 后清零）；遍历站 ded50／FUN_6f0da210（逐串 da250 重排版）。
  ③ [0x6fb66588] 池头（任务书「照录不越证」项；普查中字面量命中翻面，全部为 Game.dll 静态字节·零越证）——非 Storm 池头，
     而是 Game.dll .data 静态 TSExplicitList（头 0x6fb66580，A=0；行记录 0x18B 空闲链）的 bwd；字面量写站 2（CRT 初始化器
     0x6f0031cc 空态／atexit 静态析构 0x6f944436 退出清零）＋读站 3；运行期更新＝dd460 弹出／dec40 回收的算址写 `[头+4]`
     ——均在 Game.dll（FONT-EV5②「Storm 侧」归属勘正）。
  ④ dc880 mode≠1 分支语义面——FUN_6f0dc880(ctr,id,mode,pos)：mode==1 插在锚前（fwd 序中位于锚的 bwd 侧），其余值（0/2/≥3）
     插在锚后；A<0 支现场反推；caller 全谱恰 2（8090 mode=1／dd590 mode=0）；dd590/dd540/db240/db260 静态零引用。
     姊妹体 FUN_6f0dc7e0（框=id，A 省略；尾后无 int3 直连 dc880）。
  ⑤ rec+0x38（horiBearingX/64）消费方——字体模块带内浮点读恰 1 站＝FUN_6f0da870@0x6f0dadb1（[cell+0x3c]→[rec+0x38]→ceil→
     加笔 x；[0x6fbbd35c]≠0 路门内）；全 .text「mov R,[X+0x3c]→同寄存器 [R+0x38] 浮点读」成对普查恰 1 站；带内其余 +0x38
     读站全属他域（CGxFont+0x38 桶基／CHARCODEDESC+0x38 列上界／CGxString+0x38 影偏）。
  ⑥ slot+0x18/+0x1c（mgr 数/数组基）写方族——槽 0x20B{+0 旗,+4,+8 纹理句柄,+0xc font,+0x10 槽号,+0x14 容量,+0x18 行数,
     +0x1c 行数组基}：ctor FUN_6f0d4860／dtor FUN_6f0d5d80／复位 FUN_6f0d74a0 直接清零；容器三体 FUN_6f0dfd10·de2b0·d4b50
     （this=&slot+0x14）；行数组元素＝TEXTURECACHEROW（TD .?AUTEXTURECACHEROW@@，0x10B）。
模型对拍（独立 Python 实现，期望值手推）：TSExplicitList dc880 语义／行分配器 8090＋驱逐 d8a80／LRU dd110。
边界规则同 probe_e0217_fontev5（CC 锚点函数界；打包无 CC 体以线性解码恰抵上界核）；站断言＝字节级钉值＋整段体界 sha256；
双跑同 sha256。
用法：python -I probe_e0217_fontev6.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

import capstone
from capstone.x86 import X86_OP_MEM, X86_REG_EBP, X86_REG_ESP

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0217-fontev6.txt")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

OUT, COUNT = [], [0, 0]
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


data = open(GAME, "rb").read()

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
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True
M32 = 0xFFFFFFFF


def sgn(v):
    return v - (1 << 32) if v & 0x80000000 else v


def off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def bytes_at(va, n):
    o = off(va)
    return None if o is None else data[o:o + n]


def u32(va):
    return struct.unpack("<I", bytes_at(va, 4))[0]


def cstr(va, m=96):
    b = bytes_at(va, m)
    return None if b is None else b.split(b"\0")[0].decode("latin1")


def rtti_name(vt):
    col = u32(vt - 4)
    td = u32(col + 0xC)
    return cstr(td + 8)


def at(va, hexstr, what):
    b = bytes_at(va, len(hexstr) // 2)
    check(b is not None and b.hex() == hexstr, "%s @0x%08x = %s" % (what, va, hexstr))


def find_callers(target):
    """E8+E9 rel32 direct sites (lesson 35), ascending."""
    out = []
    pos = T_RAW
    end = T_RAW + T_N
    while pos < end - 5:
        op = data[pos]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", data, pos + 1)[0]
            site = T_VA + (pos - T_RAW)
            if site + 5 + rel == target:
                out.append((site, "E8" if op == 0xE8 else "E9"))
        pos += 1
    return out


def dword_refs(target):
    """dword == target in non-.text sections (lesson 90 fourth channel)."""
    out = []
    for name, sva, vsize, raw, rsize in SECS:
        if name == ".text":
            continue
        for k in range(min(vsize, rsize) // 4):
            if struct.unpack_from("<I", data, raw + 4 * k)[0] == target:
                out.append(sva + 4 * k)
    return sorted(out)


def callers_eq(fn, expect, what):
    check(find_callers(fn) == expect, "%s E8/E9 caller 全谱 = %s" % (what, ["0x%08x/%s" % (a, k) for a, k in expect]))


def no_refs(fn, what):
    check(find_callers(fn) == [] and dword_refs(fn) == [], "%s 静态零引用（E8/E9=0 ∧ 非 .text dword=0）" % what)


check(hashlib.sha256(data).hexdigest() == GAME_SHA, "Game.dll sha256 == %s" % GAME_SHA)

say("")
say("### S0 类型名（RTTI/TD 串·PE 直读）")
for vt, nm in [(0x6F95D640, ".?AV?$TSHashTable@UGLYPHBITMAPDATA@@VHASHKEY_NONE@@@@"), (0x6F95D654, ".?AV?$TSHashTable@UCHARCODEDESC@@VHASHKEY_NONE@@@@"),
               (0x6F95D668, ".?AV?$TSHashTable@UKERNNODE@@VKERNINGHASHKEY@@@@"), (0x6F95D67C, ".?AV?$TAllocatorHashTable@UKERNNODE@@VKERNINGHASHKEY@@$0IA@@@")]:
    check(rtti_name(vt) == nm, "vft 0x%08x → COL→TD→名 = %s" % (vt, nm))
for va, nm in [(0x6FB7DF74, ".?AUCHARCODEDESC@@"), (0x6FB7DE00, ".?AUCGxString@@"), (0x6FB7E058, ".?AUTEXTURECACHEROW@@")]:
    check(cstr(va) == nm, "TD 0x%08x = %s" % (va, nm))
check(bytes_at(0x6F95D6C4, 15) == b"GxuFontUtil.cpp", "0x6f95d6c4 串 = 'GxuFontUtil.cpp'（Storm 分配/释放文件 tag）")
check(bytes_at(0x6F771F86, 6).hex() == "ff251ce4946f", "0x6f771f86 = jmp [0x6f94e41c]（MSVCR120!ceil thunk，E-0217 FONT-EV4⑤ 在档）")

# ---------------------------------------------------------------- 站钉（生成器出口令对齐真字节）
RANGES = [
    (0x6F0D4500, 0x6F0D4565, '7f7be8b3690172b7e226d96ec281beab290ca6360e2d94bab38a487e6197ea6b', [
        (0x6F0D4500, 'c7410400000000', 'CHARCODEDESC ctor [+4]=0（桶链 fwd）'),
        (0x6F0D4509, 'c7410800000000', '[+8]=0（桶链 bwd）'),
        (0x6F0D4510, 'c7410c00000000', '[+0xc]=0（表级链 fwd）'),
        (0x6F0D4517, 'c7411000000000', '[+0x10]=0（表级链 bwd）'),
        (0x6F0D451E, 'c7411800000000', '[+0x18]=0（行链 fwd）'),
        (0x6F0D4525, 'c7411c00000000', '[+0x1c]=0（行链 bwd）'),
        (0x6F0D452C, 'c7412000000000', '[+0x20]=0（LRU fwd）'),
        (0x6F0D4533, 'c7412400000000', '[+0x24]=0（LRU bwd）'),
        (0x6F0D453A, 'c7412800000000', '[+0x28]=0'),
        (0x6F0D4541, 'c7412cffffffff', '[+0x2c]=-1'),
        (0x6F0D4548, 'c74130ffffffff', '[+0x30]=-1'),
        (0x6F0D454F, 'c74134ffffffff', '[+0x34]=-1'),
        (0x6F0D4556, 'c7413800000000', '[+0x38]=0'),
        (0x6F0D455D, 'c7413c00000000', '[+0x3c]=0'),
        (0x6F0D4564, 'c3', 'ret（+0 键不在 ctor：dd110 写 char）'),
    ]),
    (0x6F0DA3B0, 0x6F0DA405, '04b597a0d7cb156aa60b67a6d70840f2583a63e69c36110a8e1279aca6b84798', [
        (0x6F0DA3B9, '6a04', 'push 4（初始桶数）'),
        (0x6F0DA3BE, '8d4e14', 'ecx=&tbl+0x14'),
        (0x6F0DA3C1, 'c7462403000000', '[tbl+0x24]=3（mask）'),
        (0x6F0DA3C8, 'e8b35b0000', 'call dff80（建 4 个 12B 桶头）'),
        (0x6F0DA3D6, '833e04', 'cmp [桶],4（A==4 即已初始化）'),
        (0x6F0DA3DD, 'e84e6a0000', 'call e0e30（摘清桶内节点）'),
        (0x6F0DA3E2, '8d4604', 'eax=&桶+4（桶头框）'),
        (0x6F0DA3E5, 'c70604000000', '[桶]=4（★A=4）'),
        (0x6F0DA3EB, '8900', '[头框]=&头框'),
        (0x6F0DA3ED, 'f7d0', 'not eax'),
        (0x6F0DA3EF, '894608', '[桶+8]=~&头框（空态）'),
    ]),
    (0x6F0D3E90, 0x6F0D3F06, 'cc11e6c4e5cafd1c8c1e605cc93623b768111580cf12ee6d8368ee63a5e506b6', [
        (0x6F0D3E97, 'c70654d6956f', '[tbl]=vft TSHashTable<CHARCODEDESC>'),
        (0x6F0D3E93, '8d4608', 'eax=&tbl+8（全节点链头框）'),
        (0x6F0D3EAE, 'c74604dddddddd', '[tbl+4]=0xdddddddd（未初始化标记）'),
        (0x6F0D3EB5, '89460c', '[tbl+0xc]=~&tbl+8'),
        (0x6F0D3EDB, '837e040c', 'cmp [tbl+4],0xc'),
        (0x6F0D3EE4, 'e847cf0000', 'call e0e30'),
        (0x6F0D3EE9, '8d4608', 'eax=&tbl+8'),
        (0x6F0D3EEC, 'c746040c000000', '[tbl+4]=0xc（★A=0xc·[font+0x48]）'),
        (0x6F0D3EF3, '8900', '[tbl+8]=&tbl+8'),
        (0x6F0D3EF5, 'f7d0', 'not eax'),
        (0x6F0D3EF7, '89460c', '[tbl+0xc]=~&tbl+8'),
        (0x6F0D3EFD, 'c74624ffffffff', '[tbl+0x24]=-1（mask 未建）'),
    ]),
    (0x6F0D3F10, 0x6F0D3F86, 'd8055c2d06dc8b5e0edd4999d0e015c78a5df604cf0787f015219e24c8fff2a7', [
        (0x6F0D3F17, 'c70640d6956f', '[tbl]=vft TSHashTable<GLYPHBITMAPDATA>'),
        (0x6F0D3F6C, 'c746040c000000', '[tbl+4]=0xc（★A=0xc·[font+0x20]）'),
        (0x6F0D3F64, 'e817cf0000', 'call e0e80'),
        (0x6F0D3F7D, 'c74624ffffffff', '[tbl+0x24]=-1'),
    ]),
    (0x6F0D3F90, 0x6F0D4006, '32f2996ef775cb27880e7f28b0e92bedf0da463a55af94297ca1b484ab16ca98', [
        (0x6F0D3F97, 'c70668d6956f', '[tbl]=基类 vft TSHashTable<KERNNODE>'),
        (0x6F0D3FEC, 'c746040c000000', '[tbl+4]=0xc（★A=0xc·[font+0x70]）'),
        (0x6F0D3FE4, 'e827cf0000', 'call e0f10'),
        (0x6F0D3FFD, 'c74624ffffffff', '[tbl+0x24]=-1'),
    ]),
    (0x6F0DBB90, 0x6F0DBC71, 'df4da903cdb2a84b9d0858186fa633154c79e914d7584bb487ce4326e8e12098', [
        (0x6F0DBB98, '837e24ff', 'cmp [tbl+0x24],-1'),
        (0x6F0DBB9E, 'e80de8ffff', 'call da3b0（惰性建桶）'),
        (0x6F0DBBAA, '237e24', 'edi=char&mask'),
        (0x6F0DBBAE, 'e87d120000', 'call dce30（衰减/扩容）'),
        (0x6F0DBBC5, '8d1c88', 'ebx=&桶[idx]'),
        (0x6F0DBBC2, '8b7d08', 'edi=[ebp+8]（cell id）'),
        (0x6F0DBBCC, '8b13', 'edx=[桶]+cell（框=cell+4）'),
        (0x6F0DBBD2, '8d5304', 'id==0→&桶+4'),
        (0x6F0DBC0B, '8b4b04', 'ecx=[桶+4]（头 fwd）'),
        (0x6F0DBC0E, '890a', '[框]=头.fwd（头插）'),
        (0x6F0DBC10, '8b4104', 'eax=[头.fwd+4]'),
        (0x6F0DBC13, '894204', '[框+4]=头.fwd.bwd'),
        (0x6F0DBC16, '897904', '头.fwd.bwd=cell id'),
        (0x6F0DBC19, '895304', '[桶+4]=框'),
        (0x6F0DBC20, '8b5604', 'edx=[tbl+4]（A=0xc）'),
        (0x6F0DBC23, '03d7', 'add edx,cell（框=cell+0xc）'),
        (0x6F0DBC27, '8d5608', 'id==0→&tbl+8'),
        (0x6F0DBC59, '8b4e08', 'ecx=[tbl+8]（全节点链头 fwd）'),
        (0x6F0DBC5C, '890a', '[框]=头.fwd（头插）'),
        (0x6F0DBC64, '897904', '头.fwd.bwd=cell id'),
        (0x6F0DBC68, '895608', '[tbl+8]=框'),
        (0x6F0DBC6E, 'c20800', 'ret 8'),
    ]),
    (0x6F0DFD10, 0x6F0DFD8B, '9f339040a183ab81d377a5192e772a8406c57e8c92ae0048222ab7778a0538d8', [
        (0x6F0DFD1A, '3b5e04', 'cmp n,[ctr+4]（count）'),
        (0x6F0DFD1D, '7466', '相等即返'),
        (0x6F0DFD23, 'e8284effff', 'call d4b50（n==0 摧毁）'),
        (0x6F0DFD28, '891e', '[ctr]=0（cap）'),
        (0x6F0DFD2A, '895e04', '[ctr+4]=0（count）'),
        (0x6F0DFD2D, '895e08', '[ctr+8]=0（base）'),
        (0x6F0DFD37, 'e874e5ffff', 'call de2b0（预留）'),
        (0x6F0DFD3C, '8b4604', 'eax=[ctr+4]'),
        (0x6F0DFD48, 'c1e204', 'shl edx,4（元素 0x10B）'),
        (0x6F0DFD57, 'c70000000000', '[row+0]=0（最大空隙宽）'),
        (0x6F0DFD5D, '8d4808', 'ecx=&row+8（行链头框）'),
        (0x6F0DFD6D, '8909', '[头框]=&头框'),
        (0x6F0DFD6F, 'f7d1', 'not ecx'),
        (0x6F0DFD71, 'c7400418000000', '[row+4]=0x18（★A=0x18）'),
        (0x6F0DFD78, '89480c', '[row+0xc]=~&row+8'),
        (0x6F0DFD82, '895e04', '[ctr+4]=n（★count 写站=slot+0x18）'),
    ]),
    (0x6F0DE2B0, 0x6F0DE3F5, '67e3016d882fd71b8b5ce65416beb3eddb3d53a1381230f9b7e28c519ad7296e', [
        (0x6F0DE31D, '8903', '[ctr]=n（cap）'),
        (0x6F0DE31F, '6858e0b76f', 'push TD TEXTURECACHEROW'),
        (0x6F0DE329, 'e800230400', 'call Storm realloc(0x6f12062e)'),
        (0x6F0DE32E, '894308', '[ctr+8]=base（★base 写站=slot+0x1c）'),
        (0x6F0DE342, 'e8e1220400', 'call Storm alloc（realloc 败）'),
        (0x6F0DE34A, '894308', '[ctr+8]=base'),
        (0x6F0DE3E7, 'e8e2210400', 'call Storm free（旧数组）'),
    ]),
    (0x6F0D4B50, 0x6F0D4BD1, '27000af7b29a2a94d368de5199744cd318a34c910ebde8d2fceca4eb674f3aa3', [
        (0x6F0D4B5C, '397804', 'cmp [ctr+4],0'),
        (0x6F0D4B65, '8b7008', 'esi=[ctr+8]（base）'),
        (0x6F0D4B68, '8d4b04', 'ecx=i*0x10+4（&row+4 链头）'),
        (0x6F0D4B6D, 'e8bec20000', 'call e0e30（逐行摘清 cell）'),
        (0x6F0D4BC2, '6858e0b76f', 'push TD TEXTURECACHEROW'),
        (0x6F0D4BC8, 'e801ba0400', 'call Storm free(base)'),
    ]),
    (0x6F0D4860, 0x6F0D489A, '8081201ee68d004c57670c1d147cb803504e34b1081777256a8a754da54e5e7f', [
        (0x6F0D4860, 'c70101000000', '[slot+0]=1'),
        (0x6F0D4868, 'c7410400000000', '[slot+4]=0'),
        (0x6F0D486F, 'c7410800000000', '[slot+8]=0'),
        (0x6F0D4876, 'c7410c00000000', '[slot+0xc]=0'),
        (0x6F0D487D, 'c7411000000000', '[slot+0x10]=0'),
        (0x6F0D4884, 'c7411400000000', '[slot+0x14]=0'),
        (0x6F0D488B, 'c7411800000000', '[slot+0x18]=0（mgr 数初值）'),
        (0x6F0D4892, 'c7411c00000000', '[slot+0x1c]=0（mgr 基初值）'),
        (0x6F0D4899, 'c3', 'ret'),
    ]),
    (0x6F0D5D80, 0x6F0D5E18, '2903021c5befc7074603e53604bb7ec0d46266bde84d620391c2498220a1dd9c', [
        (0x6F0D5DA9, '8b4e08', 'ecx=[slot+8]（纹理句柄）'),
        (0x6F0D5DB7, 'e864da0000', 'call e3820（纹理解引用）'),
        (0x6F0D5DBF, 'c7460800000000', '[slot+8]=0'),
        (0x6F0D5DBC, '8b4604', 'eax=[slot+4]'),
        (0x6F0D5DD7, 'e8f2a70400', 'call Storm free(IGxuFont.h@0x101)'),
        (0x6F0D5DDC, '8d4e14', 'ecx=&slot+0x14'),
        (0x6F0D5DDF, 'c7460400000000', '[slot+4]=0'),
        (0x6F0D5DE6, 'e865edffff', 'call d4b50（释放行数组）'),
        (0x6F0D5DEB, '8d4e14', 'ecx=&slot+0x14'),
        (0x6F0D5DEE, 'c7461400000000', '[slot+0x14]=0'),
        (0x6F0D5DF5, 'c7461800000000', '[slot+0x18]=0（★dtor 清零）'),
        (0x6F0D5DFC, 'c7461c00000000', '[slot+0x1c]=0（★dtor 清零）'),
        (0x6F0D5E03, 'e848edffff', 'call d4b50（空转）'),
        (0x6F0D5E17, 'c3', 'ret'),
    ]),
    (0x6F0D74A0, 0x6F0D75DA, 'a01857e4efac72db82206bfcc6be1ff4913d686cf6e33ef49f56c37afc324862', [
        (0x6F0D74A7, 'bb08000000', 'ebx=8（槽数）'),
        (0x6F0D74B1, '8db8d0010000', 'edi=font+0x1d0（=slot0+8）'),
        (0x6F0D74B7, '8b0f', 'ecx=[edi]（[slot+8]）'),
        (0x6F0D74BD, 'e85ec30000', 'call e3820'),
        (0x6F0D74C5, 'c70700000000', '[edi]=0'),
        (0x6F0D74C2, '8b47fc', 'eax=[edi-4]（[slot+4]）'),
        (0x6F0D74DC, 'e8ed900400', 'call Storm free'),
        (0x6F0D74E1, '8d4f0c', 'ecx=&slot+0x14'),
        (0x6F0D74E4, 'c747fc00000000', '[slot+0x14]=0'),
        (0x6F0D74EB, 'e860d6ffff', 'call d4b50（逐槽释放行数组）'),
        (0x6F0D74F0, 'c7470c00000000', '[slot+0x18]=0（★复位清零）'),
        (0x6F0D74F7, 'c7471000000000', '[slot+0x1c]=0（★复位清零）'),
        (0x6F0D74FE, 'c7471400000000', '[下一 slot+0]=0'),
        (0x6F0D7505, '83c720', 'edi+=0x20'),
        (0x6F0D7508, '4b', 'dec ebx'),
        (0x6F0D7509, '75ac', 'jne 逐槽'),
        (0x6F0D7511, '8d4e04', 'ecx=&tbl(font+0x44)+4'),
        (0x6F0D751B, 'e810990000', 'call e0e30（摘清全节点链）'),
        (0x6F0D7540, 'ff10', 'call [eax]（vt[0] 逐 CHARCODEDESC 释放）'),
        (0x6F0D7590, '8d8b94000000', 'ecx=&font+0x94（LRU 头）'),
        (0x6F0D7596, 'e835fcffff', 'call d71d0（清空 LRU）'),
        (0x6F0D75A8, 'e863990000', 'call e0f10（KERNNODE 表）'),
    ]),
    (0x6F0D71D0, 0x6F0D72C4, 'f0d77e99a9f1931a7191200b85bbbcccf112053483d5cd872233e3b8ef80e340', [
        (0x6F0D71D5, '8b5308', 'edx=[ctr+8]（头 bwd=最新端起）'),
        (0x6F0D71DA, '0f8ee0000000', 'jle 退出'),
        (0x6F0D71E0, '8b7a20', 'P4 fwd [edx+0x20]'),
        (0x6F0D7213, '8b7a18', 'P3 fwd [edx+0x18]'),
        (0x6F0D7246, '8b7a0c', 'P2 fwd [edx+0xc]'),
        (0x6F0D7279, '8b7a04', 'P1 fwd [edx+4]'),
        (0x6F0D72B0, '6874dfb76f', 'push TD CHARCODEDESC'),
        (0x6F0D72B6, 'e813930400', 'call Storm free'),
        (0x6F0D72BB, 'e915ffffff', 'jmp 71d5（循环）'),
        (0x6F0D72C3, 'c3', 'ret'),
    ]),
    (0x6F0D4300, 0x6F0D43F5, '92e184b57f5dd5523cee4251cd6734daa2dfa64946fc7f51b709da385663a7f5', [
        (0x6F0D432A, 'c70700000000', '[font+0]=0'),
        (0x6F0D4330, 'c7470400000000', '[font+4]=0'),
        (0x6F0D4337, '8d470c', 'eax=&font+0xc（CGxString 链头框）'),
        (0x6F0D434E, '8900', '[font+0xc]=&font+0xc'),
        (0x6F0D4350, 'f7d0', 'not eax'),
        (0x6F0D4352, 'c7470808000000', '[font+8]=8（★A=8）'),
        (0x6F0D4359, '894710', '[font+0x10]=~&font+0xc（空态）'),
        (0x6F0D435C, 'c7471400000000', '[font+0x14]=0'),
        (0x6F0D4363, 'c7471800000000', '[font+0x18]=0'),
        (0x6F0D436D, 'e89efbffff', 'call d3f10(font+0x1c)'),
        (0x6F0D4375, 'e816fbffff', 'call d3e90(font+0x44)'),
        (0x6F0D437D, 'e80efcffff', 'call d3f90(font+0x6c)'),
        (0x6F0D4382, 'c7476c7cd6956f', '[font+0x6c]=vft TAllocatorHashTable<KERNNODE,KERNINGHASHKEY,128>'),
        (0x6F0D4389, '8d8798000000', 'eax=&font+0x98（LRU 头框）'),
        (0x6F0D439C, '8900', '[font+0x98]=&font+0x98'),
        (0x6F0D439E, 'f7d0', 'not eax'),
        (0x6F0D43A0, 'c7879400000020000000', '[font+0x94]=0x20（★A=0x20）'),
        (0x6F0D43AA, '89879c000000', '[font+0x9c]=~&font+0x98（空态）'),
        (0x6F0D43B0, '68805d0d6f', 'push dtor d5d80'),
        (0x6F0D43B5, '6860480d6f', 'push ctor d4860'),
        (0x6F0D43BA, '6a08', 'push 8'),
        (0x6F0D43BC, '6a20', 'push 0x20'),
        (0x6F0D43BE, '8d87c8010000', 'eax=&font+0x1c8（槽数组）'),
        (0x6F0D43C9, 'c787b001000000000000', '[font+0x1b0]=0'),
        (0x6F0D43D3, 'c787c401000000000000', '[font+0x1c4]=0'),
        (0x6F0D43DD, 'e8d2d66900', 'call eh vector ctor iterator'),
    ]),
    (0x6F0D4400, 0x6F0D4500, 'b6e9bd070120bec34ca2e56f0dc93389e629e78de135936e2c8d9da02c0059fc', [
        (0x6F0D4400, 'c70100000000', '[str+0]=0（全局链 fwd）'),
        (0x6F0D4408, 'c7410400000000', '[str+8]=0（font 链 fwd）'),
        (0x6F0D440F, 'c7410800000000', '[str+0xc]=0（font 链 bwd）'),
        (0x6F0D4424, 'c7411400000000', '[str+0x14]=0'),
        (0x6F0D442B, 'c741180ad7a33c', '[str+0x18]=0x3ca3d70a(0.002)'),
        (0x6F0D4432, 'c7411c0ad7a33c', '[str+0x1c]=0.002'),
        (0x6F0D4439, 'c7412000000000', '[str+0x20]=0'),
        (0x6F0D4440, 'c7412400000000', '[str+0x24]=0'),
        (0x6F0D4447, 'c7412800000000', '[str+0x28]=0'),
        (0x6F0D444E, 'c7412cffffffff', '[str+0x2c]=-1'),
        (0x6F0D4455, 'c74130000000ff', '[str+0x30]=0xff000000'),
        (0x6F0D445C, 'c741340ad7a33a', '[str+0x34]=0x3aa3d70a'),
        (0x6F0D4463, 'c741380ad7a3ba', '[str+0x38]=0xbaa3d70a'),
        (0x6F0D446A, 'c7413c0000803f', '[str+0x3c]=1.0'),
        (0x6F0D4471, 'c741400000803f', '[str+0x40]=1.0'),
        (0x6F0D4478, 'c7414400000000', '[str+0x44]=0（font 指针）'),
        (0x6F0D44A2, 'c7415c00000000', '[str+0x5c]=0（文本缓冲）'),
        (0x6F0D44A9, 'c7416000000000', '[str+0x60]=0（容量）'),
        (0x6F0D44CC, 'c7417400000000', '[str+0x74]=0'),
        (0x6F0D44DA, 'c7417c00000000', '[str+0x7c]=0（槽位掩码）'),
        (0x6F0D44E1, 'c7818000000000000000', '[str+0x80]=0（失效旗）'),
        (0x6F0D44EB, 'c7818400000000000000', '[str+0x84]=0'),
        (0x6F0D44F5, 'c7818800000000000000', '[str+0x88]=0'),
        (0x6F0D44FF, 'c3', 'ret（体 0x100=256B 界；0x8C 字段域）'),
    ]),
    (0x6F0D94F0, 0x6F0D9574, '9b5e6499198163605be5b7e42279c8db2d9a3e569d315eebb3d4349c3fddf048', [
        (0x6F0D94F1, '8b359465b66f', 'esi=[0x6fb66594]（空闲链头 id）'),
        (0x6F0D9500, '85d2', 'edx=[esi]（框=节点基·A=0）'),
        (0x6F0D9509, '7f04', 'jg 解析前驱'),
        (0x6F0D9532, '6a08', 'push 8'),
        (0x6F0D9534, '6afe', 'push -2'),
        (0x6F0D9538, '6800deb76f', 'push TD CGxString'),
        (0x6F0D953F, '688c000000', 'push 0x8c'),
        (0x6F0D9547, 'e8dc700400', 'call Storm alloc'),
        (0x6F0D9552, 'e8a9aeffff', 'call d4400（初始化）'),
        (0x6F0D955F, '740e', 'je（flag==0 不入全局链）'),
        (0x6F0D9561, '6a00', 'push 0（pos=0 即头）'),
        (0x6F0D9563, '57', 'push edi（mode=2）'),
        (0x6F0D9564, '56', 'push esi（id）'),
        (0x6F0D9565, 'b99865b66f', 'ecx=0x6fb66598（全局活链头）'),
        (0x6F0D956A, 'e871320000', 'call dc7e0'),
        (0x6F0D9573, 'c3', 'ret'),
    ]),
    (0x6F0DD540, 0x6F0DD58E, '5d84ce2c9f3ce8c0c7176d2f52d93d343da1a9049a86a1b1f7ce09efcb364150', [
        (0x6F0DD553, '6800deb76f', 'push TD CGxString'),
        (0x6F0DD558, '058c000000', 'add eax,0x8c'),
        (0x6F0DD55E, 'e8c5300400', 'call Storm alloc'),
        (0x6F0DD569, 'e8926effff', 'call d4400'),
        (0x6F0DD579, '740b', 'je（pos==0 不插）'),
        (0x6F0DD57B, '6a00', 'push 0（mode=0）'),
        (0x6F0DD581, 'e85af2ffff', 'call dc7e0'),
        (0x6F0DD58B, 'c20c00', 'ret 0xc'),
    ]),
    (0x6F0DD590, 0x6F0DD5DC, '655311cc69076917690b303069a485ea64a909c7e5640096f064fb071dee2cb7', [
        (0x6F0DD598, '83c808', 'or eax,8'),
        (0x6F0DD5A3, '6874dfb76f', 'push TD CHARCODEDESC'),
        (0x6F0DD5A8, '83c040', 'add eax,0x40'),
        (0x6F0DD5AC, 'e877300400', 'call Storm alloc'),
        (0x6F0DD5B7, 'e8446fffff', 'call d4500'),
        (0x6F0DD5C7, '740b', 'je（pos==0 不插）'),
        (0x6F0DD5C9, '6a00', 'push 0（mode=0）'),
        (0x6F0DD5CF, 'e8acf2ffff', 'call dc880'),
        (0x6F0DD5D9, 'c20c00', 'ret 0xc'),
    ]),
    (0x6F0DC7E0, 0x6F0DC92A, 'd8101b96637c35f96999e820b5eaa98ecb2d897d6f46cec819585d56cc4535ae', [
        (0x6F0DC7E6, '8b7d08', 'edi=[ebp+8]（id）'),
        (0x6F0DC7EB, '8bd7', 'edx=edi（★框=id·A 省略）'),
        (0x6F0DC7EF, '7503', 'jne'),
        (0x6F0DC7F1, '8d5304', 'lea edx,[ebx+4]（id==0→头框）'),
        (0x6F0DC7F4, '8b32', 'esi=[edx]（fwd）'),
        (0x6F0DC7F8, '7429', 'je 跳过摘链'),
        (0x6F0DC7FA, '8b4a04', 'ecx=[edx+4]（bwd id）'),
        (0x6F0DC7FF, '7f04', 'jg 解析'),
        (0x6F0DC801, 'f7d1', 'not ecx（哨兵）'),
        (0x6F0DC805, '8bc2', 'mov eax,edx'),
        (0x6F0DC807, '2b4604', 'sub eax,[esi+4]（★A 由 next.bwd 现场反推）'),
        (0x6F0DC80A, '03c8', 'add ecx,eax'),
        (0x6F0DC80C, '8931', '[ecx]=esi（prev.fwd=next）'),
        (0x6F0DC810, '8b4204', 'mov eax,[edx+4]'),
        (0x6F0DC813, '894104', '[esi+4]=prev'),
        (0x6F0DC816, 'c70200000000', '[edx]=0'),
        (0x6F0DC81C, 'c7420400000000', '[edx+4]=0'),
        (0x6F0DC823, '8b7510', 'esi=[ebp+0x10]（pos id）'),
        (0x6F0DC82A, '8d7304', 'lea esi,[ebx+4]（pos==0→头框）'),
        (0x6F0DC82D, 'ff4d0c', 'dec [ebp+0xc]（★mode−1）'),
        (0x6F0DC830, '7416', 'je 848（★mode==1→插锚前）'),
        (0x6F0DC832, '8b0e', 'ecx=[esi]（锚.fwd）'),
        (0x6F0DC834, '890a', '[edx]=锚.fwd'),
        (0x6F0DC836, '8b4104', 'mov eax,[ecx+4]'),
        (0x6F0DC839, '894204', '[edx+4]=锚.fwd.bwd'),
        (0x6F0DC83C, '897904', '[锚.fwd+4]=edi（本 id）'),
        (0x6F0DC840, '8916', '[esi]=edx（锚.fwd=本框）'),
        (0x6F0DC845, 'c20c00', 'ret 0xc'),
        (0x6F0DC848, '8932', '[edx]=esi（本.fwd=锚框）'),
        (0x6F0DC84A, '8b4604', 'eax=[锚+4]'),
        (0x6F0DC84D, '894204', '[edx+4]=锚.bwd'),
        (0x6F0DC850, '8b4e04', 'ecx=[锚+4]（锚.bwd id）'),
        (0x6F0DC857, '7f0e', 'jg 解析'),
        (0x6F0DC859, 'f7d1', 'not ecx'),
        (0x6F0DC85B, '8911', '[ecx]=edx（前驱.fwd=本框）'),
        (0x6F0DC85D, '897e04', '[锚+4]=edi'),
        (0x6F0DC864, 'c20c00', 'ret 0xc'),
        (0x6F0DC87D, 'c20c00', 'ret 0xc（dc7e0 真尾·尾后无 int3 直连 dc880）'),
        (0x6F0DC880, '55', 'push ebp（dc880 入口·紧邻）'),
        (0x6F0DC88B, '85db', 'test ebx,ebx（id==0？）'),
        (0x6F0DC88F, '8b17', 'edx=[edi]（★A=[ctr]）'),
        (0x6F0DC891, '03d3', 'add edx,ebx（框=A+id）'),
        (0x6F0DC895, '8d5704', 'lea edx,[edi+4]（id==0→头框）'),
        (0x6F0DC898, '8b32', 'esi=[edx]'),
        (0x6F0DC89C, '7429', 'je 跳过摘链'),
        (0x6F0DC89E, '8b4a04', 'ecx=[edx+4]'),
        (0x6F0DC8A3, '7f04', 'jg 解析'),
        (0x6F0DC8A5, 'f7d1', 'not ecx'),
        (0x6F0DC8A9, '8bc2', 'mov eax,edx'),
        (0x6F0DC8AB, '2b4604', 'sub eax,[esi+4]'),
        (0x6F0DC8AE, '03c8', 'add ecx,eax'),
        (0x6F0DC8B0, '8931', '[ecx]=esi'),
        (0x6F0DC8B2, '8b0a', 'ecx=[edx]'),
        (0x6F0DC8B4, '8b4204', 'eax=[edx+4]'),
        (0x6F0DC8B7, '894104', '[ecx+4]=eax'),
        (0x6F0DC8BA, 'c70200000000', '[edx]=0'),
        (0x6F0DC8C0, 'c7420400000000', '[edx+4]=0'),
        (0x6F0DC8C7, '8b4510', 'eax=[ebp+0x10]（pos id）'),
        (0x6F0DC8CE, '8b37', 'esi=[edi]（A）'),
        (0x6F0DC8D0, '03f0', 'add esi,eax（锚框=A+pos）'),
        (0x6F0DC8D4, '8d7704', 'lea esi,[edi+4]（pos==0→头框）'),
        (0x6F0DC8D7, 'ff4d0c', 'dec [ebp+0xc]（★mode−1）'),
        (0x6F0DC8DA, '7416', 'je 8f2（★mode==1→插锚前）'),
        (0x6F0DC8DC, '8b0e', 'ecx=[esi]（锚.fwd）'),
        (0x6F0DC8DE, '890a', '[edx]=锚.fwd'),
        (0x6F0DC8E1, '8b4104', 'eax=[锚.fwd+4]'),
        (0x6F0DC8E4, '894204', '[edx+4]=锚.fwd.bwd'),
        (0x6F0DC8E7, '895904', '[锚.fwd+4]=ebx（本 id）'),
        (0x6F0DC8EA, '8916', '[esi]=edx（锚.fwd=本框）'),
        (0x6F0DC8EF, 'c20c00', 'ret 0xc'),
        (0x6F0DC8F2, '8932', '[edx]=esi（本.fwd=锚框）'),
        (0x6F0DC8F4, '8b4604', 'eax=[锚+4]'),
        (0x6F0DC8F7, '894204', '[edx+4]=锚.bwd'),
        (0x6F0DC8FA, '8b4e04', 'ecx=[锚+4]'),
        (0x6F0DC8FD, '8b3f', 'edi=[edi]（A）'),
        (0x6F0DC901, '7f0e', 'jg 用 A'),
        (0x6F0DC903, 'f7d1', 'not ecx'),
        (0x6F0DC906, '8911', '[ecx]=edx（前驱.fwd=本框）'),
        (0x6F0DC908, '895e04', '[锚+4]=ebx'),
        (0x6F0DC90E, 'c20c00', 'ret 0xc'),
        (0x6F0DC911, '85ff', 'test edi,edi'),
        (0x6F0DC913, '7907', 'jns 用 A'),
        (0x6F0DC915, '8b06', 'eax=[esi]（A<0：A=锚框−锚.fwd.bwd 现场反推）'),
        (0x6F0DC917, '8bfe', 'edi=esi'),
        (0x6F0DC919, '2b7804', 'sub edi,[eax+4]'),
        (0x6F0DC91C, '03cf', 'add ecx,edi（前驱框=bwd id+A）'),
        (0x6F0DC91F, '8911', '[ecx]=edx'),
        (0x6F0DC921, '895e04', '[锚+4]=ebx'),
        (0x6F0DC927, 'c20c00', 'ret 0xc'),
    ]),
    (0x6F0D8090, 0x6F0D832C, '03c4972186f6dd945ec7afc4c34163eb3054f0eb6c7a46a53e4537b1af135e40', [
        (0x6F0D809D, '8b7f30', 'W=[rec+0x30]'),
        (0x6F0D80A3, '393e', 'cmp [row],W'),
        (0x6F0D80A5, '730a', 'jae（最大空隙≥W 才续）'),
        (0x6F0D80B2, '8b5e0c', 'X=[row+0xc]（行链头 bwd=列号最大端）'),
        (0x6F0D80B7, '0f8ec8010000', 'X≤0→空行路'),
        (0x6F0D80C7, 'e8740f0000', 'call 9040(X)（X 低列侧空隙）'),
        (0x6F0D80CC, '8906', '[row]=eax'),
        (0x6F0D80D0, '0f82ea000000', '9040<W→找隙路'),
        (0x6F0D80E4, 'e83f850400', '主路 Storm alloc 0x40（行号 0x880）'),
        (0x6F0D80EF, 'e80cc4ffff', 'call d4500'),
        (0x6F0D80FF, '8b7e04', 'edi=[row+4]+new（框=new+A）'),
        (0x6F0D8106, '8d7e08', 'id==0→&row+8'),
        (0x6F0D8138, '8b5604', 'edx=[row+4]（A）'),
        (0x6F0D8141, '8b0c1a', 'ecx=[A+X]（X.fwd）'),
        (0x6F0D8144, '890f', 'new.fwd=X.fwd'),
        (0x6F0D8146, '8b4104', 'eax=[X.fwd+4]'),
        (0x6F0D8149, '894704', 'new.bwd=X.fwd.bwd'),
        (0x6F0D814F, '894104', 'X.fwd.bwd=new id'),
        (0x6F0D8152, '893c1a', 'X.fwd=new 框（插在 X 之后）'),
        (0x6F0D8155, '8b4334', 'eax=[X+0x34]（X.lo）'),
        (0x6F0D815E, '894338', 'new.hi=X.lo-1'),
        (0x6F0D8161, '2b45fc', 'sub eax,W'),
        (0x6F0D8165, '894334', 'new.lo=X.lo-W'),
        (0x6F0D816B, '89433c', 'new+0x3c=rec'),
        (0x6F0D816E, 'e8ed0e0000', 'call 9060'),
        (0x6F0D8173, 'c7432801000000', 'new+0x28=1'),
        (0x6F0D8181, 'e8ba0e0000', 'row+0=9040(X)'),
        (0x6F0D8195, 'e8860e0000', 'max 环 call 9020'),
        (0x6F0D819E, '8906', '[row]=eax'),
        (0x6F0D81AE, '8b7804', 'next=[A+cur+4]（沿 bwd）'),
        (0x6F0D81B3, '7fde', 'jg 续'),
        (0x6F0D81C0, '8d4604', '找隙路 eax=&row+4'),
        (0x6F0D81C7, '8b38', 'edi=[row+4]'),
        (0x6F0D81C9, '03fb', 'add edi,X'),
        (0x6F0D81CD, '8d7804', 'lea edi,[eax+4]'),
        (0x6F0D81D0, '8b7f04', 'edi=[frame+4]（cur.bwd）'),
        (0x6F0D81D9, '0f4ef8', 'cmovle（≤0→0）'),
        (0x6F0D81DC, 'e83f0e0000', 'call 9020(cur)（cur 高列侧空隙）'),
        (0x6F0D81E1, '837df400', 'cmp 扩展旗,[ebp-0xc]'),
        (0x6F0D81E7, '3b06', '二趟 eax≤[row]→跳'),
        (0x6F0D81EB, '8906', '[row]=eax'),
        (0x6F0D81EF, '3b45fc', '一趟 9020<W→825d'),
        (0x6F0D81F4, '6a00', 'push 0'),
        (0x6F0D81F6, '68a5080000', 'push 0x8a5（行号）'),
        (0x6F0D8202, 'e821840400', 'call Storm alloc'),
        (0x6F0D820D, 'e8eec2ffff', 'call d4500'),
        (0x6F0D821E, '53', 'push ebx（pos=cur）'),
        (0x6F0D821F, '6a01', 'push 1（mode=1 插 cur 前）'),
        (0x6F0D8221, '57', 'push edi（new id）'),
        (0x6F0D8222, '8d4e04', 'ecx=&row+4'),
        (0x6F0D8225, 'e856460000', 'call dc880'),
        (0x6F0D822A, '8b4338', 'eax=[cur+0x38]（cur.hi）'),
        (0x6F0D8235, '894734', 'new.lo=cur.hi+1'),
        (0x6F0D8234, '49', 'ecx=W-1'),
        (0x6F0D823B, '03c1', 'add eax,ecx'),
        (0x6F0D823F, '894738', 'new.hi=cur.hi+W'),
        (0x6F0D8245, '89473c', 'new+0x3c=rec'),
        (0x6F0D8248, 'e8130e0000', 'call 9060'),
        (0x6F0D824D, 'c7472801000000', 'new+0x28=1'),
        (0x6F0D8254, 'c745f401000000', '[ebp-0xc]=1（扩展完成旗）'),
        (0x6F0D825D, '85ff', 'test edi,edi'),
        (0x6F0D825F, '7419', 'je 827a（走尽无隙→返 0）'),
        (0x6F0D8261, '8d4604', 'ebx=edi（cur=next）'),
        (0x6F0D8268, '0f8555ffffff', 'jne 81c3（续走）'),
        (0x6F0D826E, '8b45f8', 'eax=[ebp-8]（返扩展 cell）'),
        (0x6F0D8285, '6a00', '空行路 alloc 行号 0x86e'),
        (0x6F0D82AD, '8b5604', 'edx=[row+4]'),
        (0x6F0D82B0, '03d7', 'add edx,edi'),
        (0x6F0D82B4, '8d5608', 'lea edx,[esi+8]'),
        (0x6F0D82E6, '8b4e08', 'ecx=[row+8]（头 fwd）'),
        (0x6F0D82EC, '890a', 'new.fwd=头.fwd（头插）'),
        (0x6F0D82F1, '8b4104', 'eax=[头.fwd+4]'),
        (0x6F0D82F4, '894204', 'new.bwd=头.fwd.bwd'),
        (0x6F0D82FA, '897904', '头.fwd.bwd=new id'),
        (0x6F0D82FF, '895608', '[row+8]=new 框'),
        (0x6F0D8302, '2906', '[row]-=W'),
        (0x6F0D8305, '894738', 'new.hi=W-1'),
        (0x6F0D830B, 'c7473400000000', 'new.lo=0（列 [0,W-1]）'),
        (0x6F0D8315, 'e8460d0000', 'call 9060'),
        (0x6F0D831B, 'c7472801000000', 'new+0x28=1'),
        (0x6F0D8329, 'c20c00', 'ret 0xc'),
    ]),
    (0x6F0D9020, 0x6F0D9038, '0a9b8081ba67ea6373667b693892dc8570df7800b9a20618e770408b1e4ef992', [
        (0x6F0D9020, '8b411c', 'n=[cell+0x1c]（bwd id）'),
        (0x6F0D9025, '7e08', 'n≤0→缺省'),
        (0x6F0D9027, '8b4034', 'eax=[n+0x34]（bwd.lo）'),
        (0x6F0D902A, '2b4138', 'sub eax,[cell+0x38]（−hi）'),
        (0x6F0D902D, '48', 'dec eax'),
        (0x6F0D902F, 'b8ff000000', '缺省 eax=0xff'),
        (0x6F0D9034, '2b4138', '0xff−cell.hi'),
    ]),
    (0x6F0D9040, 0x6F0D9054, '2b8183caa80abbc8633cfba615c8619af808e7ff64b7e732043664b46d47495c', [
        (0x6F0D9040, '8b4118', 'P=[cell+0x18]（fwd 框）'),
        (0x6F0D9043, '8b00', 'Q=[P]'),
        (0x6F0D9045, '8b5004', 'edx=[Q+4]（fwd 的 id）'),
        (0x6F0D9048, '8b4134', 'eax=cell.lo'),
        (0x6F0D904D, '7e04', 'edx≤0→返 cell.lo'),
        (0x6F0D904F, '2b4238', 'sub eax,[edx+0x38]（−fwd.hi）'),
    ]),
    (0x6F0D8A80, 0x6F0D8D7B, '2166437389842474f4869d7eef92b77954592e3e54b10cac2e00e18eac7518a4', [
        (0x6F0D8A90, '8b423c', 'rec=[victim+0x3c]'),
        (0x6F0D8A93, '8b7030', 'W=[rec+0x30]'),
        (0x6F0D8A96, '8b470c', 'eax=[row+0xc]'),
        (0x6F0D8AA8, '8b4f04', 'ecx=[row+4]'),
        (0x6F0D8AAB, '03c8', 'add ecx,eax'),
        (0x6F0D8AAF, '8d4f08', 'lea ecx,[edi+8]'),
        (0x6F0D8AC6, '3bce', 'cmp ecx(0),esi'),
        (0x6F0D8AC8, '0f8365020000', 'jae 8d33'),
        (0x6F0D8AD2, 'e849050000', 'call 9020(cur)'),
        (0x6F0D8AD7, '8b4e38', 'ecx=[cur+0x38]'),
        (0x6F0D8ADC, '2b4e34', 'sub ecx,[cur+0x34]'),
        (0x6F0D8ADF, '034dfc', 'add ecx,[ebp-4]（acc）'),
        (0x6F0D8AE2, '8d5001', 'lea edx,[eax+1]'),
        (0x6F0D8AE5, '8b461c', 'next=[cur+0x1c]（★级联沿行链 bwd）'),
        (0x6F0D8AEB, '03d1', "add edx,ecx（acc'=acc+9020+1+宽）"),
        (0x6F0D8AEF, '8955fc', '[ebp-4]=edx'),
        (0x6F0D8AF4, '0f4ec1', 'cmovle（next≤0→0）'),
        (0x6F0D8AF7, '8945f4', '[ebp-0xc]=next'),
        (0x6F0D8AFE, '8b4b24', 'esi=[cur+0x24]（P4 bwd）'),
        (0x6F0D8B11, '8931', '[ecx]=esi'),
        (0x6F0D8B19, '894104', '[next+4]=prev'),
        (0x6F0D8B1C, 'c7432000000000', '[cur+0x20]=0'),
        (0x6F0D8B23, 'c7432400000000', '[cur+0x24]=0'),
        (0x6F0D8B2A, '8b7318', 'esi=[cur+0x18]（P3 fwd）'),
        (0x6F0D8B44, '8931', '[ecx]=esi'),
        (0x6F0D8B4C, '894104', '[next+4]=prev'),
        (0x6F0D8B4F, 'c7431800000000', '[cur+0x18]=0'),
        (0x6F0D8B56, 'c7431c00000000', '[cur+0x1c]=0'),
        (0x6F0D8B5D, '8b730c', 'esi=[cur+0xc]（P2 fwd）'),
        (0x6F0D8B77, '8931', '[ecx]=esi'),
        (0x6F0D8B7F, '894104', '[next+4]=prev'),
        (0x6F0D8B82, 'c7430c00000000', '[cur+0xc]=0'),
        (0x6F0D8B89, 'c7431000000000', '[cur+0x10]=0'),
        (0x6F0D8B90, '8b7304', 'esi=[cur+4]（P1 fwd）'),
        (0x6F0D8BAA, '8931', '[ecx]=esi'),
        (0x6F0D8BB2, '894104', '[next+4]=prev'),
        (0x6F0D8BB5, 'c7430400000000', '[cur+4]=0'),
        (0x6F0D8BBC, 'c7430800000000', '[cur+8]=0'),
        (0x6F0D8BC3, '6a00', 'push 0'),
        (0x6F0D8BC5, '6afe', 'push -2'),
        (0x6F0D8BC7, '6874dfb76f', 'push TD CHARCODEDESC'),
        (0x6F0D8BCD, 'e8fc790400', 'call Storm free'),
        (0x6F0D8BDE, '8903', '[ebx]=next（*pVictim=next）'),
        (0x6F0D8BE2, '0f85defeffff', 'jne 8ac6（级联）'),
        (0x6F0D8BE8, '3bce', 'cmp acc,W'),
        (0x6F0D8BEA, '0f8343010000', 'jae 8d33'),
        (0x6F0D8BF0, '8b4708', 'eax=[row+8]（头 fwd）'),
        (0x6F0D8C07, '8903', '[ebx]=eax'),
        (0x6F0D8C1D, 'e81e040000', 'call 9040'),
        (0x6F0D8D33, '8b4f0c', 'ecx=[row+0xc]'),
        (0x6F0D8D3A, 'e801030000', 'call 9040'),
        (0x6F0D8D43, '8907', '[row]=eax'),
        (0x6F0D8D52, 'e8c9020000', 'call 9020'),
        (0x6F0D8D5B, '8907', '[row]=eax'),
        (0x6F0D8D6B, '8b7004', 'esi=[eax+4]'),
        (0x6F0D8D78, 'c20400', 'ret 4'),
    ]),
    (0x6F0DD110, 0x6F0DD457, 'dd5f2cd23e366dae712b5b00116ced8de3327427f925313162239dffc2db943d', [
        (0x6F0DD11E, '8b4768', 'eax=[font+0x68]（mask）'),
        (0x6F0DD121, '8d5744', 'edx=&font+0x44'),
        (0x6F0DD12F, '23c3', 'and eax,char'),
        (0x6F0DD134, '8b421c', 'eax=[tbl+0x1c]（桶数组）'),
        (0x6F0DD137, '8b548808', 'edx=[桶+8]（头 bwd）'),
        (0x6F0DD140, '7e0e', 'jle 未命中'),
        (0x6F0DD142, '391a', 'cmp [edx],char（键=[cell+0]）'),
        (0x6F0DD146, '8b01', 'eax=[桶]（A=4）'),
        (0x6F0DD148, '8b541004', 'edx=[A+edx+4]（沿 bwd 走桶链）'),
        (0x6F0DD158, 'e8534a0000', 'call e1bb0（[font+0xa0]->+0x24）'),
        (0x6F0DD19F, '6a5c', 'push 0x5c（记录尺寸）'),
        (0x6F0DD1A1, 'e882340400', 'call Storm alloc'),
        (0x6F0DD1B0, 'e8bb73ffff', 'call d4570'),
        (0x6F0DD1BC, '8bb794000000', 'esi=[font+0x94]+edx（★LRU 框=cell+0x20）'),
        (0x6F0DD1C4, '8b1e', 'ebx=[esi]（fwd）'),
        (0x6F0DD1CA, '8b4e04', 'ecx=[esi+4]（bwd）'),
        (0x6F0DD1D1, 'f7d1', 'not ecx'),
        (0x6F0DD1DC, '8919', '[ecx]=ebx'),
        (0x6F0DD1E3, '894104', '[ebx+4]=prev'),
        (0x6F0DD1E6, 'c70600000000', '[esi]=0'),
        (0x6F0DD1EC, 'c7460400000000', '[esi+4]=0'),
        (0x6F0DD1F3, '8d9f98000000', 'ebx=&font+0x98（LRU 头框）'),
        (0x6F0DD1F9, '891e', '[esi]=头框（fwd=头=尾插）'),
        (0x6F0DD1FB, '8b4304', 'eax=[头+4]（头.bwd）'),
        (0x6F0DD1FE, '894604', '[esi+4]=头.bwd'),
        (0x6F0DD201, '8b4b04', 'ecx=[头+4]'),
        (0x6F0DD204, '8bbf94000000', 'edi=[font+0x94]（A）'),
        (0x6F0DD20E, 'f7d1', 'not ecx'),
        (0x6F0DD213, '8931', '[ecx]=esi'),
        (0x6F0DD216, '895304', '[头+4]=edx（头.bwd=本 id=MRU 端）'),
        (0x6F0DD224, '8b03', 'eax=[ebx]（A<0 反推）'),
        (0x6F0DD22B, '03cf', 'add ecx,edi'),
        (0x6F0DD230, '8931', '[ecx]=esi（旧尾.fwd=本框）'),
        (0x6F0DD233, '895304', '[头+4]=edx'),
        (0x6F0DD24F, 'e80cc1ffff', 'call 9360'),
        (0x6F0DD282, 'e8f9e9ffff', 'call dbc80（cache#2 插入）'),
        (0x6F0DD287, '891f', '[rec+0]=char'),
        (0x6F0DD28E, '05c8010000', 'eax=font+0x1c8（槽数组）'),
        (0x6F0DD296, '83780800', 'cmp [slot+8],0'),
        (0x6F0DD29A, '0f84d7000000', 'je 惰性建槽'),
        (0x6F0DD2A3, 'e87895ffff', 'call d6820(slot,rec)'),
        (0x6F0DD2B6, '83c020', 'add eax,0x20'),
        (0x6F0DD2BC, '83fb08', 'cmp ebx,8'),
        (0x6F0DD2C4, '8b8398000000', 'eax=[font+0x98]（LRU 头 fwd）'),
        (0x6F0DD2CA, '8b00', 'eax=[eax]（首.fwd）'),
        (0x6F0DD2CC, '8b4804', 'ecx=[eax+4]（★victim=最老 id）'),
        (0x6F0DD2D1, '7e6a', 'jle 空池'),
        (0x6F0DD2D3, '8b412c', '槽号=[victim+0x2c]'),
        (0x6F0DD2D6, '8d93c8010000', 'edx=font+0x1c8'),
        (0x6F0DD2DF, 'c1e005', 'shl eax,5'),
        (0x6F0DD2E7, '8b4130', '序=[victim+0x30]'),
        (0x6F0DD2F2, 'c1e604', 'shl esi,4'),
        (0x6F0DD2F5, '03721c', 'esi=[slot+0x1c]+序*0x10（row）'),
        (0x6F0DD2FE, 'e87db7ffff', 'call d8a80(row,&victim)'),
        (0x6F0DD303, 'ff75f8', 'push 槽号'),
        (0x6F0DD308, 'e8431a0000', 'call ded50(font,槽号)'),
        (0x6F0DD30D, 'ffb3b0010000', 'push [font+0x1b0]'),
        (0x6F0DD31A, 'e871adffff', 'call 8090(row,rec,序,行宽)'),
        (0x6F0DD32C, '89462c', '[new+0x2c]=槽号'),
        (0x6F0DD332, '895e30', '[new+0x30]=序'),
        (0x6F0DD335, 'c70001000000', '[slot+0]=1'),
        (0x6F0DD34D, 'e83ee8ffff', 'call dbb90(&tbl,cell,char)'),
        (0x6F0DD355, '891e', '[cell+0]=char'),
        (0x6F0DD357, '8b9a94000000', 'ebx=[font+0x94]+esi'),
        (0x6F0DD3F2, '8d8a98000000', 'ecx=&font+0x98'),
        (0x6F0DD3F8, '890b', '[ebx]=头框'),
        (0x6F0DD3FA, '8b4104', 'eax=[头+4]'),
        (0x6F0DD400, '894304', '[ebx+4]=头.bwd'),
        (0x6F0DD406, '8b8294000000', 'eax=[font+0x94]'),
        (0x6F0DD413, 'f7d1', 'not ecx'),
        (0x6F0DD42B, '03c8', 'add ecx,eax'),
        (0x6F0DD42D, '8919', '[ecx]=ebx'),
        (0x6F0DD42F, '897204', '[头+4]=esi'),
        (0x6F0DD377, '83fbff', 'cmp ebx,-1'),
        (0x6F0DD390, '8b81b8010000', 'eax=[font+0x1b8]'),
        (0x6F0DD396, '83e004', 'and eax,4'),
        (0x6F0DD39C, 'e88fafffff', 'call d8330（建槽纹理）'),
        (0x6F0DD3AE, 'e8fdd3ffff', 'call da7b0(slot,font,槽号,行宽)'),
        (0x6F0DD3B6, 'e86594ffff', 'call d6820'),
        (0x6F0DD3C5, '895e2c', '[esi+0x2c]=槽号'),
    ]),
    (0x6F0DA7B0, 0x6F0DA7F7, '9b1ec8133ec7f36326b383ba4360bce534a7431e19177865d91f5408647b73b3', [
        (0x6F0DA7BC, '89470c', '[slot+0xc]=font'),
        (0x6F0DA7C5, '894710', '[slot+0x10]=槽号'),
        (0x6F0DA7BF, '8d4f14', 'ecx=&slot+0x14'),
        (0x6F0DA7C8, 'b800010000', 'eax=0x100'),
        (0x6F0DA7CD, 'f77510', 'div [ebp+0x10]（行数=0x100/行宽）'),
        (0x6F0DA7D3, 'e838550000', 'call dfd10(&slot+0x14,行数)'),
        (0x6F0DA7E0, '8b471c', 'eax=[slot+0x1c]（行数组基）'),
        (0x6F0DA7E3, '8d4910', 'ecx+=0x10'),
        (0x6F0DA7E6, 'c74401f000010000', '[row]=0x100'),
        (0x6F0DA7F4, 'c20c00', 'ret 0xc'),
    ]),
    (0x6F0DA630, 0x6F0DA7A5, '7bf783dd77b5c39bdff7c9fb50bded9d3fbd4ae03d01fe53d55d8f68d8fd4256', [
        (0x6F0DA634, '8b5d1c', 'ebx=[ebp+0x1c]（font 实参）'),
        (0x6F0DA63C, 'e8a1600400', 'call strlen(0x6f1206e2)'),
        (0x6F0DA672, 'e8b15f0400', 'call Storm alloc(缓冲)'),
        (0x6F0DA681, 'e8ae5f0400', 'call memcpy(0x6f120634)'),
        (0x6F0DA6CA, '894670', '[str+0x70]=flags（a10）'),
        (0x6F0DA6D2, '89462c', '[str+0x2c]=基色'),
        (0x6F0DA6ED, '895e44', '[str+0x44]=font（★绑定）'),
        (0x6F0DA6F0, '8b7b08', 'edi=[font+8]（A=8）'),
        (0x6F0DA6F3, '03fe', 'add edi,esi（框=str+8）'),
        (0x6F0DA6F5, '8b17', 'edx=[edi]'),
        (0x6F0DA6F9, '7429', 'je 跳过摘链'),
        (0x6F0DA706, '8bc7', 'mov eax,edi'),
        (0x6F0DA708, '2b4204', 'sub eax,[edx+4]'),
        (0x6F0DA70B, '03c8', 'add ecx,eax'),
        (0x6F0DA70D, '8911', '[ecx]=edx'),
        (0x6F0DA70F, '8b0f', 'ecx=[edi]'),
        (0x6F0DA714, '894104', '[edx+4]=prev'),
        (0x6F0DA717, 'c70700000000', '[edi]=0'),
        (0x6F0DA71D, 'c7470400000000', '[edi+4]=0'),
        (0x6F0DA724, 'f6452c04', 'test a10,4'),
        (0x6F0DA728, '8b530c', 'edx=[font+0xc]（头 fwd）'),
        (0x6F0DA72B, '8917', '[edi]=头.fwd（★头插）'),
        (0x6F0DA72D, '8b4204', 'eax=[头.fwd+4]'),
        (0x6F0DA730, '894704', '[edi+4]=头.fwd.bwd'),
        (0x6F0DA733, '897204', '[头.fwd+4]=str id'),
        (0x6F0DA736, '897b0c', '[font+0xc]=框'),
        (0x6F0DA741, '8bcb', 'ecx=font'),
        (0x6F0DA743, 'e8b848ffff', 'call cf000（行高）'),
        (0x6F0DA748, 'd95e18', 'fstp [str+0x18]'),
        (0x6F0DA794, 'e897d6ffff', 'call d7e30（排版）'),
        (0x6F0DA79B, 'b801000000', 'eax=1'),
        (0x6F0DA7A2, 'c23000', 'ret 0x30'),
    ]),
    (0x6F0DA210, 0x6F0DA246, '188837e2fd75c9c85992c4ee429cc91c58415ba71caed78a27815259a3804cd5', [
        (0x6F0DA214, 'e887d2ffff', 'call d74a0（清缓存）'),
        (0x6F0DA21B, 'e8e06f0000', 'call e1200'),
        (0x6F0DA220, '8b7710', 'esi=[font+0x10]（CGxString 链头 bwd）'),
        (0x6F0DA225, '7e1c', 'jle 空'),
        (0x6F0DA229, 'e822000000', 'call da250(str)'),
        (0x6F0DA232, '8b4708', 'eax=[font+8]（A=8）'),
        (0x6F0DA235, '03c6', 'add eax,esi'),
        (0x6F0DA239, '8d470c', 'lea eax,[edi+0xc]'),
        (0x6F0DA23C, '8b7004', 'esi=[eax+4]（沿 bwd）'),
        (0x6F0DA241, '7fe4', 'jg 续'),
        (0x6F0DA245, 'c3', 'ret'),
    ]),
    (0x6F0DA250, 0x6F0DA2A7, '9ab0d5fc23ca03eb5311ab733a6efc7497b7775837789b5e252c050814ebb159', [
        (0x6F0DA253, 'f6467004', 'test [str+0x70],4'),
        (0x6F0DA25C, 'e89f4dffff', 'call cf000（font 行高）'),
        (0x6F0DA261, 'd95e18', 'fstp [str+0x18]'),
        (0x6F0DA29A, 'f30f11461c', '[str+0x1c]=max(行高,…）'),
        (0x6F0DA2A2, 'e989dbffff', 'jmp d7e30（★尾跳重排版）'),
    ]),
    (0x6F0DED50, 0x6F0DED86, '6dfa6639b0e507cb126f0edbd407e12598bd2efe673cd2d5580450c59f01d471', [
        (0x6F0DED57, '8b7710', 'esi=[font+0x10]（CGxString 链头 bwd）'),
        (0x6F0DED5C, '7e22', 'jle 空'),
        (0x6F0DED5F, '8b5d08', 'ebx=槽号'),
        (0x6F0DED63, '8bce', 'ecx=CGxString'),
        (0x6F0DED65, 'e8561d0000', 'call e0ac0(str,槽号)'),
        (0x6F0DED6E, '8b4708', 'eax=[font+8]（A=8）'),
        (0x6F0DED71, '03c6', 'add eax,esi（框=str+8）'),
        (0x6F0DED75, '8d470c', 'lea eax,[edi+0xc]'),
        (0x6F0DED78, '8b7004', 'esi=[eax+4]（沿 bwd）'),
        (0x6F0DED7D, '7fe3', 'jg 续'),
        (0x6F0DED83, 'c20400', 'ret 4'),
    ]),
    (0x6F0E0AC0, 0x6F0E0AE2, '4a9817263a3709bb54a9f13abbca4c62505a526e83d5813e649502ce28174a52', [
        (0x6F0E0AC5, 'b801000000', 'eax=1'),
        (0x6F0E0ACD, 'd3e0', 'shl eax,cl（1<<槽号）'),
        (0x6F0E0ACF, '85427c', 'test [str+0x7c],eax（槽位掩码）'),
        (0x6F0E0AD2, '740a', 'je 未用'),
        (0x6F0E0AD4, 'c7828000000001000000', '[str+0x80]=1（★失效旗）'),
        (0x6F0E0ADF, 'c20400', 'ret 4'),
    ]),
    (0x6F0D7E30, 0x6F0D808C, '33b3b650f6b3a8c8ea54ba7a8fd930948dad55c8df80c06d112dd3ca5ac108a7', [
        (0x6F0D801F, 'c745ec00000000', '[ebp-0x14]=0（槽掩码出参清零）'),
        (0x6F0D802A, '8bcf', 'lea eax,[ebp-0x14]'),
        (0x6F0D8035, 'e836280000', 'call da870（发射体）'),
        (0x6F0D8044, '8b45ec', 'eax=[ebp-0x14]'),
        (0x6F0D8047, '09477c', 'or [str+0x7c],eax（★槽位掩码累加）'),
        (0x6F0D806D, 'e84e300000', 'call db0c0'),
        (0x6F0D8074, 'e807110000', 'call d9180'),
    ]),
    (0x6F0DEE20, 0x6F0DEE76, '7e58b3477c3ab9162a06ff9420887d58ec17fdebfb5dba76f742a8be68e64296', [
        (0x6F0DEE26, '837f5000', 'cmp [str+0x50],0'),
        (0x6F0DEE2C, '83bf8000000000', 'cmp [str+0x80],0'),
        (0x6F0DEE33, '7420', 'je 不重排'),
        (0x6F0DEE35, 'ff775c', 'push [str+0x5c]'),
        (0x6F0DEE38, '8b4f44', 'ecx=[str+0x44]（font）'),
        (0x6F0DEE3B, 'e87081ffff', 'call d6fb0'),
        (0x6F0DEE46, 'e8e58fffff', 'call d7e30（★重排版）'),
        (0x6F0DEE4B, 'c7878000000000000000', '[str+0x80]=0（清失效旗）'),
        (0x6F0DEE5C, 'e81f7affff', 'call d6880'),
        (0x6F0DEE63, 'e818d5ffff', 'call dc380（绘制）'),
        (0x6F0DEE6B, 'e8d00a0000', 'call df940'),
    ]),
    (0x6F0DEE80, 0x6F0DF065, 'b6fa5dabd8d8b0449a59e0f8d9ba977321bbbf032bf508601c68fa5b017e1791', [
        (0x6F0DEE8C, '837e5000', 'cmp [str+0x50],0'),
        (0x6F0DEE96, '83be8000000000', 'cmp [str+0x80],0'),
        (0x6F0DEE9D, '7420', 'je 不重排'),
        (0x6F0DEEA2, '8b4e44', 'ecx=[str+0x44]（font）'),
        (0x6F0DEEA5, 'e80681ffff', 'call d6fb0'),
        (0x6F0DEEB0, 'e87b8fffff', 'call d7e30（★重排版）'),
        (0x6F0DEEB5, 'c7868000000000000000', '[str+0x80]=0（清失效旗）'),
    ]),
    (0x6F0DA870, 0x6F0DB0BA, 'b13e886631badb70356c29ad7d3e4125d435f38d836d3b4f85ad48cc0284a33c', [
        (0x6F0DAA7F, 'e88c260000', 'call dd110（取 cell）'),
        (0x6F0DAC0D, 'e8fe240000', 'call dd110'),
        (0x6F0DAD74, '833d5cd3bb6f00', 'cmp [0x6fbbd35c],0'),
        (0x6F0DADA9, '7447', 'je（==0 路跳过轴承）'),
        (0x6F0DADAB, '8b463c', 'eax=[cell+0x3c]（记录指针）'),
        (0x6F0DADB1, 'f30f104038', 'movss xmm0,[rec+0x38]（★唯一消费站）'),
        (0x6F0DADB6, '0f5ac0', 'cvtps2pd'),
        (0x6F0DADBE, 'dd45c4', 'fld qword'),
        (0x6F0DADC4, 'e8bd716900', 'call ceil(0x6f771f86)'),
        (0x6F0DADD4, '660f5ac0', 'cvtpd2ps'),
        (0x6F0DADD8, 'f30f5845a8', 'addss xmm0,[ebp-0x58]（笔 x）'),
        (0x6F0DADDD, 'f30f11856cffffff', '[ebp-0x94]=x 原点'),
        (0x6F0DADF2, '8b463c', 'eax=[cell+0x3c]'),
        (0x6F0DADFA, '8b4028', 'eax=[rec+0x28]（位图宽）'),
        (0x6F0DB0B7, 'c21400', 'ret 0x14'),
    ]),
    (0x6F0D76D0, 0x6F0D786A, 'e0b4948d74439153965562776656a320cbdea9cd32120bde23748907d7b42db6', [
        (0x6F0D7772, '8b4140', 'eax=[font+0x40]（cache#2 mask）'),
        (0x6F0D7775, '83f8ff', 'cmp eax,-1'),
        (0x6F0D777F, '8b4138', 'eax=[font+0x38]（★他域=cache#2 桶基）'),
        (0x6F0D77B5, 'f30f104934', 'movss xmm1,[rec+0x34]'),
    ]),
    (0x6F0D7870, 0x6F0D7A89, '74a2062b706530b44612e60e41aab46c87085383b3c956aca3fa143e1f9da194', [
        (0x6F0D78BE, '8b4640', 'eax=[font+0x40]'),
        (0x6F0D78CE, '8b4038', 'eax=[font+0x38]（★他域=cache#2 桶基）'),
        (0x6F0D78FE, '8b4640', 'eax=[font+0x40]'),
        (0x6F0D7906, '8b7638', 'esi=[font+0x38]（他域）'),
        (0x6F0D7927, '8b7b38', 'edi=[font+0x38]（他域）'),
    ]),
    (0x6F0D9340, 0x6F0D9348, 'fa1a126f6259521f166af0c39400f7ce727225ccd8f39f94f9cd62fb7ba51cd5', [
        (0x6F0D9340, '8b4138', 'eax=[cell+0x38]（★他域=cell.hi）'),
        (0x6F0D9343, '2b4134', 'sub eax,[cell+0x34]'),
        (0x6F0D9346, '40', 'inc eax'),
        (0x6F0D9347, 'c3', 'ret（cell 宽 getter）'),
    ]),
    (0x6F0D6650, 0x6F0D681D, '1cd23aae9ffe28f96495f9451d7f396b81f45b7d1e734d2b275bd64570457c1e', [
        (0x6F0D665C, 'f30f104034', 'movss xmm0,[str+0x34]'),
        (0x6F0D6663, 'f30f104838', 'movss xmm1,[str+0x38]（★他域=CGxString 影偏）'),
    ]),
    (0x6F0DB240, 0x6F0DB25A, '59c8fc2f73bd90127a79b938a89dcd7b9e41aa9553369e03928fafbb876872c3', [
        (0x6F0DB24D, 'e83e090000', 'call dbb90'),
        (0x6F0DB252, '893e', '[esi]=edi'),
    ]),
    (0x6F0DB260, 0x6F0DB27A, '2f22ab818472f1022e9fd71d066bbfd3caf1461cccd9d34e534cbb4dc9950863', [
        (0x6F0DB26D, 'e80e0a0000', 'call dbc80'),
        (0x6F0DB272, '893e', '[esi]=edi'),
    ]),
    (0x6F0E1BB0, 0x6F0E1BB4, 'e27121b8816e0aef2ed29676899d26e79f66af7e5ee5aed902be7208122bb635', [
        (0x6F0E1BB0, '8b4124', 'eax=[ecx+0x24]'),
        (0x6F0E1BB3, 'c3', 'ret'),
    ]),
    (0x6F0DB5C0, 0x6F0DB914, '645479c4bca72d3528554eda92b27f11e98e64786642c57531a6586d73751b4c', [
        (0x6F0DB727, 'e8e4190000', 'call dd110（CJK 发射体取 cell）'),
    ]),
    (0x6F0DB920, 0x6F0DBB83, '7b67a478583e34f041fc0403bb9a98c534b19e31f83654d6b6794bc2e54220d2', [
        (0x6F0DBA2E, 'e8dd160000', 'call dd110（CJK 发射体取 cell）'),
    ]),
    (0x6F0E0E30, 0x6F0E0E73, 'e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa', [
        (0x6F0E0E30, '56', 'push esi'),
        (0x6F0E0E72, 'c3', 'ret'),
    ]),
    (0x6F003180, 0x6F003198, 'd4c541947336e55063ec7ecaddb976987d4736bfef26fd32af5c8905253a6e8f', [
        (0x6F003180, 'b89065b66f', 'CRT 初始化器：eax=&0x6fb66590（CGxString 空闲链头框）'),
        (0x6F003185, 'f7d0', 'not eax'),
        (0x6F003187, '683043946f', 'push 静态析构 0x6f944330'),
        (0x6F00318C, 'a39465b66f', '[0x6fb66594]=~头框（空态）'),
        (0x6F003191, 'e889e07600', 'call atexit(0x6f77121f)'),
        (0x6F003197, 'c3', 'ret'),
    ]),
    (0x6F0031A0, 0x6F0031B8, '58cadc8657af58b3da597f57c3c410fdb91a46d87b690277210b3e7907548995', [
        (0x6F0031A0, 'b87865b66f', 'CRT 初始化器：eax=&0x6fb66578（TEXTLINETEXTURE 空闲链头框）'),
        (0x6F0031A7, '689043946f', 'push 静态析构 0x6f944390'),
        (0x6F0031AC, 'a37c65b66f', '[0x6fb6657c]=~头框'),
        (0x6F0031B7, 'c3', 'ret'),
    ]),
    (0x6F0031C0, 0x6F0031D8, 'b1d5c14883c37f92a396eaba8011d7403ecf12a143db77fafe3af79ceaf54956', [
        (0x6F0031C0, 'b88465b66f', 'CRT 初始化器：eax=&0x6fb66584（★行记录空闲链头框）'),
        (0x6F0031C5, 'f7d0', 'not eax'),
        (0x6F0031C7, '68f043946f', 'push 静态析构 0x6f9443f0'),
        (0x6F0031CC, 'a38865b66f', '[0x6fb66588]=~&0x6fb66584（★字面量写站 1/2＝空态）'),
        (0x6F0031D1, 'e849e07600', 'call atexit'),
        (0x6F0031D7, 'c3', 'ret'),
    ]),
    (0x6F0031E0, 0x6F0031F8, 'fbe4d30e60f04e660cf36604fe7dc09edac885f17d8eacd3db4ea57720cf0a74', [
        (0x6F0031E0, 'b89c65b66f', 'CRT 初始化器：eax=&0x6fb6659c（CGxString 全局活链头框）'),
        (0x6F0031E7, '685044946f', 'push 静态析构 0x6f944450'),
        (0x6F0031EC, 'a3a065b66f', '[0x6fb665a0]=~头框'),
        (0x6F0031F7, 'c3', 'ret'),
    ]),
    (0x6F0DD460, 0x6F0DD4E4, 'b12966b0682104e4eb815682fe6d646681fd090644a368b933d99898abd2e2e9', [
        (0x6F0DD461, '8b358865b66f', 'esi=[0x6fb66588]（★字面量读站：行记录空闲链 bwd 端）'),
        (0x6F0DD469, '7e33', 'jle→Storm alloc 路'),
        (0x6F0DD46B, '8b16', 'edx=[esi]（rec.fwd）'),
        (0x6F0DD471, '8b4e04', 'ecx=[esi+4]（rec.bwd id）'),
        (0x6F0DD476, '7f04', 'jg 解析前驱'),
        (0x6F0DD478, 'f7d1', 'not ecx（≤0→头框 0x6fb66584）'),
        (0x6F0DD47C, '8bc6', 'mov eax,esi'),
        (0x6F0DD47E, '2b4204', 'sub eax,[edx+4]（A 由 next.bwd 反推）'),
        (0x6F0DD481, '03c8', 'add ecx,eax（前驱框）'),
        (0x6F0DD483, '8911', '[ecx]=edx（prev.fwd=next）'),
        (0x6F0DD485, '8b16', 'edx=[esi]（next）'),
        (0x6F0DD487, '8b4e04', 'ecx=[esi+4]（prev id）'),
        (0x6F0DD48A, '894a04', '[edx+4]=ecx（★算址写：next=头框时即写 [0x6fb66588]）'),
        (0x6F0DD48D, 'c70600000000', '[rec]=0'),
        (0x6F0DD493, 'c7460400000000', '[rec+4]=0'),
        (0x6F0DD49A, '8bc6', 'eax=rec（快路返回）'),
        (0x6F0DD49D, 'c3', 'ret'),
        (0x6F0DD4AA, '6a18', 'push 0x18（空链回落 Storm alloc）'),
        (0x6F0DD4AC, 'e877310400', 'call Storm alloc'),
    ]),
    (0x6F0DEC40, 0x6F0DECB1, 'e653f9c752611650e393f0be59cedcfa7b1f7e94b746cd8c94c35b1adc37aca8', [
        (0x6F0DEC61, 'c7460c00000000', '[rec+0xc]=0（组计数清零）'),
        (0x6F0DEC68, '8b16', 'edx=[rec]（fwd）'),
        (0x6F0DEC6E, '8b4e04', 'ecx=[rec+4]（bwd id）'),
        (0x6F0DEC79, '8bc6', 'mov eax,esi'),
        (0x6F0DEC7B, '2b4204', 'sub eax,[edx+4]（A 反推）'),
        (0x6F0DEC80, '8911', '[ecx]=edx'),
        (0x6F0DEC87, '894104', '[edx+4]=prev'),
        (0x6F0DEC8A, 'c70600000000', '[rec]=0'),
        (0x6F0DEC90, 'c7460400000000', '[rec+4]=0'),
        (0x6F0DEC97, '8b0d8465b66f', 'ecx=[0x6fb66584]（空闲链头 fwd）'),
        (0x6F0DEC9D, '890e', '[rec]=头（★回收头插）'),
        (0x6F0DECA0, '8b4104', 'eax=[头+4]'),
        (0x6F0DECA3, '894604', '[rec+4]=头.bwd'),
        (0x6F0DECA6, '897104', '[头+4]=rec（★算址写：头=头框时即写 [0x6fb66588]）'),
        (0x6F0DECA9, '89358465b66f', '[0x6fb66584]=rec'),
        (0x6F0DECB0, 'c3', 'ret'),
    ]),
    (0x6F0DECC0, 0x6F0DECD0, '5973dd0acfc77ad8662ab260f6ab50053601cf86410c1cf16ef7e93f80869e4e', [
        (0x6F0DECC1, '8bf1', 'esi=行组'),
        (0x6F0DECC9, 'e8c2170000', 'call e0490(&组+0x18,0)（组容器清）'),
    ]),
    (0x6F0DEB70, 0x6F0DEC08, 'de1544062339f8921543e9b9d4d4b7e32cfafe047fa315d6b81b483ffacb0600', [
        (0x6F0DEB71, '8bf1', 'esi=CGxString（回收体）'),
        (0x6F0DEB74, '8b7e10', 'edi=[str+0x10]（全局活链 fwd）'),
        (0x6F0DEB99, 'c7461000000000', '[str+0x10]=0（摘链尾）'),
        (0x6F0DEBA7, '8d4e48', 'ecx=&str+0x48（行容器）'),
        (0x6F0DEBAA, 'e861000000', 'call dec10（逐行回收行记录）'),
        (0x6F0DEBB1, 'ba9065b66f', 'edx=0x6fb66590（CGxString 空闲链头框）'),
        (0x6F0DEBB6, '0f45d6', 'cmovne edx,esi（框=节点基）'),
        (0x6F0DEBB9, '8b3a', 'edi=[edx]'),
        (0x6F0DEBD1, '8939', '[ecx]=edi'),
        (0x6F0DEBD8, '894104', '[edi+4]=prev'),
        (0x6F0DEBDB, 'c70200000000', '[edx]=0'),
        (0x6F0DEBE1, 'c7420400000000', '[edx+4]=0'),
        (0x6F0DEBE8, '8b0d9065b66f', 'ecx=[0x6fb66590]（空闲链头）'),
        (0x6F0DEBEE, '890a', '[edx]=头（头插）'),
        (0x6F0DEBF1, '8b4104', 'eax=[头+4]'),
        (0x6F0DEBF4, '894204', '[edx+4]=头.bwd'),
        (0x6F0DEBF7, '897104', '[头+4]=str id（★写 [0x6fb66594] 当头=头框）'),
        (0x6F0DEBFC, '89159065b66f', '[0x6fb66590]=str'),
        (0x6F0DEC03, 'e9d889ffff', 'jmp d75e0'),
    ]),
    (0x6F9443F0, 0x6F944441, '42b099738e785e67f34a99ad65b62d0ab36a0a054dea41881e9f3624816448fb', [
        (0x6F9443F0, 'b98065b66f', '静态析构（atexit）：ecx=0x6fb66580（行记录空闲链头）'),
        (0x6F9443F5, 'e8d6ca79ff', 'call e0ed0（摘清全部）'),
        (0x6F9443FA, '8b158465b66f', 'edx=[0x6fb66584]'),
        (0x6F944402, '743c', 'je 退出'),
        (0x6F944404, '8b0d8865b66f', 'ecx=[0x6fb66588]（字面量读站）'),
        (0x6F94440E, 'f7d1', 'not ecx'),
        (0x6F944412, 'b88465b66f', 'mov eax,0x6fb66584'),
        (0x6F944417, '2b4204', 'sub eax,[edx+4]'),
        (0x6F94441C, '8911', '[ecx]=edx'),
        (0x6F94441E, '8b0d8465b66f', 'ecx=[0x6fb66584]'),
        (0x6F944424, 'a18865b66f', 'eax=[0x6fb66588]（字面量读站）'),
        (0x6F944429, '894104', '[ecx+4]=eax'),
        (0x6F94442C, 'c7058465b66f00000000', '[0x6fb66584]=0'),
        (0x6F944436, 'c7058865b66f00000000', '[0x6fb66588]=0（★字面量写站 2/2＝退出清零）'),
        (0x6F944440, 'c3', 'ret'),
    ]),
    (0x6F944450, 0x6F9444A1, '6f8824a6936ecc11161e337aca83a337d2ca334173f79af86bb74cfdd037999c', [
        (0x6F944450, 'b99865b66f', '静态析构：ecx=0x6fb66598（CGxString 全局活链头）'),
        (0x6F944455, 'e896c979ff', 'call e0df0'),
        (0x6F944496, 'c705a065b66f00000000', '[0x6fb665a0]=0'),
    ]),
    (0x6F944330, 0x6F944381, '89e08d1b5f84923f66ced73f2f4143b51db505a1c484067b9d806df0d1be079f', [
        (0x6F944330, 'b98c65b66f', '静态析构：ecx=0x6fb6658c（CGxString 空闲链头）'),
        (0x6F944335, 'e8b6ca79ff', 'call e0df0'),
        (0x6F944376, 'c7059465b66f00000000', '[0x6fb66594]=0'),
    ]),
    (0x6F0CE750, 0x6F0CE7FD, '0403b70a503fc1889950c72820b28e3289b6fe4afd017f285349eda6b174c414', [
        (0x6F0CE777, '8b7708', 'esi=[edi+8]（链 bwd 端起）'),
        (0x6F0CE77C, '7e6e', 'jle 退出'),
        (0x6F0CE78A, 'e8b19f0000', 'call d8740（行记录析构）'),
        (0x6F0CE796, '6a00', 'push 0'),
        (0x6F0CE79A, '6850deb76f', 'push TD .PAUTEXTLINETEXTURE@@'),
        (0x6F0CE7A0, 'e8291e0500', 'call Storm free'),
    ]),
    (0x6F0CF480, 0x6F0CF4E9, 'e9634be41c3ce5a51ffda478c44d46f8cd1ab3a6b8a28c9f2f18ea4a6aaa8c9f', [
        (0x6F0CF480, '8b359465b66f', '关停：esi=[0x6fb66594]（CGxString 空闲链）'),
        (0x6F0CF48C, 'e87f640000', 'call d5910（析构）'),
        (0x6F0CF495, '6800deb76f', 'push TD CGxString'),
        (0x6F0CF49B, 'e82e110500', 'call Storm free'),
        (0x6F0CF4A0, 'ebde', 'jmp 480（循环）'),
        (0x6F0CF4A2, '8b357c65b66f', 'esi=[0x6fb6657c]（TEXTLINETEXTURE 空闲链）'),
        (0x6F0CF4AE, 'e8cd660000', 'call d5b80'),
        (0x6F0CF4B7, '68c4ddb76f', 'push TD TEXTLINETEXTURE'),
        (0x6F0CF4BD, 'e80c110500', 'call Storm free'),
        (0x6F0CF4C4, 'b98065b66f', 'ecx=0x6fb66580（行记录空闲链头）'),
        (0x6F0CF4C9, 'e882f2ffff', 'call ce750（释放全部空闲行记录）'),
    ]),
    (0x6F0DD110, 0x6F0DD457, 'dd5f2cd23e366dae712b5b00116ced8de3327427f925313162239dffc2db943d', [
        (0x6F0DD15D, '8b4f40', 'dd110 cache#2 查找签名（非邻接形）：ecx=[font+0x40]（mask）'),
        (0x6F0DD169, '83f9ff', 'cmp ecx,-1（−1＝表未建）'),
    ]),
    (0x6F0D8330, 0x6F0D8367, 'ee1a79d856ff9c1f65cd998c2ddfe8766589c49827c4599341bbc44c7bfc3825', [
        (0x6F0D8333, '8b5508', 'd8330 建槽纹理：edx=旗实参'),
        (0x6F0D8338, '394508', 'cmp [ebp+8],0'),
        (0x6F0D833E, '0f95c0', 'setne al'),
        (0x6F0D8341, '83e2c0', 'and edx,~0xc0'),
        (0x6F0D8344, '83e003', 'and eax,3'),
        (0x6F0D8347, '0bc2', 'or eax,edx（旗=(实参≠0)*3|(实参&~0xc0)）'),
        (0x6F0D8349, 'ba00010000', 'edx=0x100（纹理宽）'),
        (0x6F0D834E, '8d4e08', 'ecx=&slot+8（★出参=纹理句柄槽）'),
        (0x6F0D8352, '68a0080e6f', 'push 0x6f0e08a0'),
        (0x6F0D8357, '56', 'push esi（slot）'),
        (0x6F0D8359, '6a01', 'push 1'),
        (0x6F0D835D, 'e87eb40000', 'call e37e0（建纹理→[slot+8]）'),
        (0x6F0D8364, 'c20400', 'ret 4'),
    ]),
]

SECTION = {
    0x6F0D4500: "### 面① CHARCODEDESC（cell，0x40B）四链对＝四条 TSExplicitList（链头加数 A 定归属）",
    0x6F0DA3B0: "面①-A P1 {+4,+8}：A=4＝cache#3 哈希桶链（桶头 12B，惰性建桶体写 A）",
    0x6F0D3E90: "面①-B P2 {+0xc,+0x10}：A=0xc＝TSHashTable 表级全节点链（CGxFont 内嵌三表同模板）",
    0x6F0DBB90: "面①-C 双链插入体：同一 cell 先插桶链（框=cell+4）再插表级链（框=cell+0xc）",
    0x6F0DFD10: "面①-D P3 {+0x18,+0x1c}：A=0x18＝行链（行数组元素 TEXTURECACHEROW 0x10B）／面⑥ 行数组容器三体",
    0x6F0D4860: "面⑥ 槽（0x20B）ctor/dtor 与 CGxFont 复位体 d74a0：slot+0x18/+0x1c 直接清零站",
    0x6F0D4300: "面①-E·② CGxFont ctor：[font+8]=8（CGxString 链 A）＋[font+0x94]=0x20（LRU A）",
    0x6F0D4400: "面② CGxString（0x8C）初始化体＋空闲链分配体",
    0x6F0DD540: "面④ 两个「Storm 分配＋ctor＋插入」体（静态零引用）",
    0x6F0DC7E0: "面④ TSExplicitList 插入体：dc7e0（框=id）＋dc880（框=A+id）",
    0x6F0D8090: "面①-F 行分配器 FUN_6f0d8090＋间隙读面 9020/9040",
    0x6F0D8A80: "面①-G 驱逐级联 d8a80（四对 detach 次序 P4→P3→P2→P1）＋LRU 清空体 d71d0",
    0x6F0DD110: "面①-H dd110 编排（桶链查→LRU 重挂→槽池/驱逐→双链插入→MRU 尾插）",
    0x6F0DA7B0: "面⑥ da7b0（经 dfd10 建行数组）",
    0x6F0DA630: "面② CGxString 注册站 da630（头插进 CGxFont+8 链）＋遍历站 da210",
    0x6F0DED50: "面② ded50→e0ac0（按槽位标脏）",
    0x6F0D7E30: "面② 槽位掩码累加（d7e30）＋失效旗消费（dee20/dee80）",
    0x6F0DA870: "面⑤ rec+0x38 唯一消费站（发射体 da870）",
    0x6F0D76D0: "面⑤ 带内他域 +0x38 读站（CGxFont+0x38=cache#2 桶基；CHARCODEDESC+0x38=列上界；CGxString+0x38=影偏）",
    0x6F0DB240: "面④ 两个 26B 包装体（静态零引用）＋e1bb0 取值桩＋CJK 发射体取 cell 站",
    0x6F0DEB70: "面② 附：CGxString 回收体 deb70（全局活链摘链→行记录逐个回收→空闲链头插）",
    0x6F9443F0: "面③ 静态析构族（atexit）与关停释放",
}
_PRINTED = set()
for lo, hi, sha, pins in RANGES:
    if lo in SECTION and lo not in _PRINTED:
        _PRINTED.add(lo)
        say("")
        say(SECTION[lo])
    b = bytes_at(lo, hi - lo)
    check(hashlib.sha256(b).hexdigest() == sha, "体界 [0x%08x,0x%08x) len=%d sha256=%s…" % (lo, hi, len(b), sha[:16]))
    for va, hx, lab in pins:
        at(va, hx, lab)

say("")
say("### C1 caller／引用普查（E8+E9 双码＋非 .text dword 第四通道）")
callers_eq(0x6F0DC880, [(0x6F0D8225, "E8"), (0x6F0DD5CF, "E8")], "FUN_6f0dc880")
callers_eq(0x6F0DC7E0, [(0x6F0D956A, "E8"), (0x6F0DD581, "E8")], "FUN_6f0dc7e0")
callers_eq(0x6F0D8A80, [(0x6F0DD2FE, "E8")], "FUN_6f0d8a80")
callers_eq(0x6F0DED50, [(0x6F0DD308, "E8")], "FUN_6f0ded50")
callers_eq(0x6F0E0AC0, [(0x6F0DED65, "E8")], "FUN_6f0e0ac0")
callers_eq(0x6F0DA630, [(0x6F0CED63, "E8"), (0x6F0CF394, "E8")], "FUN_6f0da630（CGxString 注册站唯一体）")
callers_eq(0x6F0DA210, [(0x6F0CF7E8, "E8")], "FUN_6f0da210")
callers_eq(0x6F0DA250, [(0x6F0DA229, "E8")], "FUN_6f0da250")
callers_eq(0x6F0D71D0, [(0x6F0D7596, "E8")], "FUN_6f0d71d0")
callers_eq(0x6F0D74A0, [(0x6F0D73BF, "E9"), (0x6F0DA214, "E8")], "FUN_6f0d74a0")
callers_eq(0x6F0D94F0, [(0x6F0CED0F, "E8"), (0x6F0CF33C, "E8")], "FUN_6f0d94f0（CGxString 分配体）")
callers_eq(0x6F0DEB70, [(0x6F0CEE7B, "E8"), (0x6F0CF3B1, "E8")], "FUN_6f0deb70（CGxString 回收体）")
callers_eq(0x6F0DEC10, [(0x6F0D7E3D, "E8"), (0x6F0DEBAA, "E8")], "FUN_6f0dec10（行列表清空·逐行回收）")
callers_eq(0x6F0DEC40, [(0x6F0DEC26, "E8")], "FUN_6f0dec40（行记录回收体）")
callers_eq(0x6F0DD460, [(0x6F0DD533, "E8")], "FUN_6f0dd460（行记录弹出体＝FUN_6f0dd4f0 唯一 caller）")
callers_eq(0x6F0CE750, [(0x6F0CF4C9, "E8")], "FUN_6f0ce750（关停释放空闲行记录）")
callers_eq(0x6F0CF480, [], "FUN_6f0cf480（关停释放三链·E8/E9 零＝函数指针面）")
callers_eq(0x6F0DFD10, [(0x6F0DA7D3, "E8")], "FUN_6f0dfd10")
callers_eq(0x6F0DE2B0, [(0x6F0DFD37, "E8")], "FUN_6f0de2b0")
callers_eq(0x6F0D4B50, [(0x6F0D5DE6, "E8"), (0x6F0D5E03, "E8"), (0x6F0D61C6, "E8"), (0x6F0D70A3, "E8"), (0x6F0D7439, "E8"),
                        (0x6F0D74EB, "E8"), (0x6F0DFD23, "E8"), (0x6F8B6F16, "E9")], "FUN_6f0d4b50")
callers_eq(0x6F0D4300, [(0x6F0CEC23, "E8"), (0x6F0D0095, "E8")], "FUN_6f0d4300（CGxFont ctor）")
callers_eq(0x6F0D4400, [(0x6F0D9552, "E8"), (0x6F0DD569, "E8")], "FUN_6f0d4400（CGxString 初始化体）")
callers_eq(0x6F0DD110, [(0x6F0DAA7F, "E8"), (0x6F0DAC0D, "E8"), (0x6F0DB727, "E8"), (0x6F0DBA2E, "E8")], "FUN_6f0dd110（三发射体各取 cell）")
callers_eq(0x6F0D4860, [], "FUN_6f0d4860（槽 ctor＝函数指针面，eh vector ctor iterator 实参）")
callers_eq(0x6F0D5D80, [], "FUN_6f0d5d80（槽 dtor＝函数指针面）")
callers_eq(0x6F0D3E90, [(0x6F0D4375, "E8")], "FUN_6f0d3e90")
callers_eq(0x6F0D3F10, [(0x6F0D436D, "E8")], "FUN_6f0d3f10")
callers_eq(0x6F0D3F90, [(0x6F0D3943, "E8"), (0x6F0D437D, "E8")], "FUN_6f0d3f90")
callers_eq(0x6F0D9020, [(0x6F0D8195, "E8"), (0x6F0D81DC, "E8"), (0x6F0D8AD2, "E8"), (0x6F0D8D52, "E8")], "FUN_6f0d9020（=FONT-EV5 ④ 在档）")
callers_eq(0x6F0D9040, [(0x6F0D80C7, "E8"), (0x6F0D8181, "E8"), (0x6F0D8C1D, "E8"), (0x6F0D8D3A, "E8")], "FUN_6f0d9040（=FONT-EV5 ④ 在档）")
callers_eq(0x6F0DA7B0, [(0x6F0DD3AE, "E8")], "FUN_6f0da7b0")
callers_eq(0x6F0DBB90, [(0x6F0DB24D, "E8"), (0x6F0DD34D, "E8")], "FUN_6f0dbb90")
callers_eq(0x6F0DBC80, [(0x6F0DB26D, "E8"), (0x6F0DD282, "E8")], "FUN_6f0dbc80（=FONT-EV4 ② 在档）")
callers_eq(0x6F0DA3B0, [(0x6F0DBB9E, "E8")], "FUN_6f0da3b0")
callers_eq(0x6F0D6820, [(0x6F0DD2A3, "E8"), (0x6F0DD3B6, "E8")], "FUN_6f0d6820")
no_refs(0x6F0DD590, "FUN_6f0dd590（CHARCODEDESC Storm 分配体·dc880 mode=0 的唯一另一 caller）")
no_refs(0x6F0DD540, "FUN_6f0dd540（CGxString Storm 分配体·dc7e0 mode=0）")
no_refs(0x6F0DB240, "FUN_6f0db240（dbb90 包装体）")
no_refs(0x6F0DB260, "FUN_6f0db260（dbc80 包装体＝FONT-EV4「死码候选」复核成立）")

say("")
say("### C2 「框=[B+8]+id」邻接形普查（字体模块带 [0x6f0d0000,0x6f0e4000)）")


def scan_frame8(lo, hi):
    p, end, out = T_RAW + (lo - T_VA), T_RAW + (hi - T_VA), []
    while p < end - 3:
        if data[p] == 0x8B:
            modrm = data[p + 1]
            if (modrm >> 6) == 1 and (modrm & 7) not in (4, 5) and data[p + 2] == 0x08:
                va = T_VA + (p - T_RAW)
                ins = list(MD.disasm(data[p:p + 40], va))
                if len(ins) >= 2:
                    i0, i1 = ins[0], ins[1]
                    dst = i0.op_str.split(",")[0].strip()
                    src1 = i1.op_str.split(",")[1].strip() if "," in i1.op_str else ""
                    if (i1.mnemonic == "add" and i1.op_str.startswith(dst + ",") and "ptr" not in i1.op_str
                            and src1 in ("eax", "ecx", "edx", "ebx", "esi", "edi")):
                        out.append(va)
        p += 1
    return out


F8 = scan_frame8(0x6F0D0000, 0x6F0E4000)
F8_ALL = [0x6F0D35B2, 0x6F0D36DC, 0x6F0D3730, 0x6F0D4BF5, 0x6F0D4C75, 0x6F0D4CF5, 0x6F0D4D75, 0x6F0DA232, 0x6F0DA6F0, 0x6F0DED6E, 0x6F0DFC20,
          0x6F0DFD50, 0x6F0DFED7, 0x6F0DFF18, 0x6F0DFFD7, 0x6F0E0018, 0x6F0E00D7, 0x6F0E0118, 0x6F0E01D7, 0x6F0E0218, 0x6F0E02D7, 0x6F0E0318,
          0x6F0E041E, 0x6F0E053C, 0x6F0E0590, 0x6F0E1625, 0x6F0E28A7, 0x6F0E28E8, 0x6F0E3B55]
check(F8 == F8_ALL, "带内 `mov R,[B+8]; add R,S` 邻接形站全集 = 29 站 %s" % ["0x%08x" % v for v in F8])
F8_CGX = [v for v in F8 if v in (0x6F0DA232, 0x6F0DA6F0, 0x6F0DED6E)]
check(F8_CGX == [0x6F0DA232, 0x6F0DA6F0, 0x6F0DED6E],
      "其中 CGxFont+8 链（A=8·CGxString 框）域 = 恰 3 站 {da210 遍历, da630 注册/摘链, ded50 遍历}；余 26 站为 {cap,count,base@+8} 数组容器基址环/拷贝环他域")

say("")
say("### C3 [0x6fb66588]＝Game.dll 静态 TSExplicitList（行记录空闲链）bwd（面③：FONT-EV5②「Storm 侧」勘正）")


def dword_sites_in_text(val):
    needle = struct.pack("<I", val)
    out, p = [], T_RAW
    end = T_RAW + T_N
    while True:
        k = data.find(needle, p, end)
        if k < 0:
            break
        out.append(T_VA + (k - T_RAW))
        p = k + 1
    return out


S88 = dword_sites_in_text(0x6FB66588)
check(S88 == [0x6F0031CD, 0x6F0DD463, 0x6F944406, 0x6F944425, 0x6F944438],
      "Game.dll .text 内 dword 0x6fb66588 字面量出现恰 5 处（操作数字节位）= %s" % ["0x%08x" % v for v in S88])
check(bytes_at(0x6F0031CC, 1) == b"\xa3" and bytes_at(0x6F0DD461, 2) == b"\x8b\x35" and bytes_at(0x6F944404, 2) == b"\x8b\x0d"
      and bytes_at(0x6F944424, 1) == b"\xa1" and bytes_at(0x6F944436, 2) == b"\xc7\x05",
      "形别：字面量写站 2＝{CRT 初始化器 0x6f0031cc A3 形（空态）, 静态析构 0x6f944436 C7 05 形（退出清零）}；读站 3＝{dd460@0x6f0dd461, 0x6f944404, 0x6f944424}")
check(bytes_at(0x6FB66580, 36) == bytes.fromhex("000000008465b66f00000000000000009065b66f00000000000000009c65b66f00000000")
      and u32(0x6FB665A4) == 0x3B000000,
      ".data 静态三连链头 {0x6fb66580 行记录, 0x6fb6658c CGxString 空闲, 0x6fb66598 CGxString 全局活}：文件态 {A=0, fwd=&self+4, bwd=0}")
check(cstr(0x6FB7DE50) == ".PAUTEXTLINETEXTURE@@" and cstr(0x6FB7DDC4) == ".?AUTEXTLINETEXTURE@@", "关停释放 tag：TEXTLINETEXTURE 族（同带第 4 条静态链 0x6fb66574 的成员类型）")
check(bytes_at(0x6F0DD461, 6) == b"\x8b\x35\x88\x65\xb6\x6f" and bytes_at(0x6F0DD48A, 3) == b"\x89\x4a\x04"
      and bytes_at(0x6F0DEC97, 6) == b"\x8b\x0d\x84\x65\xb6\x6f" and bytes_at(0x6F0DECA6, 3) == b"\x89\x71\x04",
      "运行期更新方（算址写·字面量扫描不可见）：弹出 dd460@0x6f0dd48a `[edx+4],ecx`（next=头框时）／回收 dec40@0x6f0deca6 `[ecx+4],rec`（头=头框时）——均在 Game.dll")

say("")
say("### C4 面⑤ rec+0x38 消费方普查")


def band_scan(lo, hi, disp):
    ents = set()
    o_lo, o_hi = T_RAW + (lo - T_VA), T_RAW + (hi - T_VA)
    p = o_lo
    while p < o_hi:
        if data[p] == 0xCC and p + 1 < o_hi and data[p + 1] != 0xCC:
            ents.add(p + 1)
            p += 1
            continue
        p += 1
    p = T_RAW
    while p < T_RAW + T_N - 5:
        if data[p] in (0xE8, 0xE9):
            t = T_VA + (p - T_RAW) + 5 + struct.unpack_from("<i", data, p + 1)[0]
            if lo <= t < hi:
                ents.add(T_RAW + (t - T_VA))
        p += 1
    for name, sva, vsize, raw, rsize in SECS:
        if name == ".text":
            continue
        for k in range(min(vsize, rsize) // 4):
            v = struct.unpack_from("<I", data, raw + 4 * k)[0]
            if lo <= v < hi:
                ents.add(T_RAW + (v - T_VA))
    ents = sorted(ents)
    res = {}
    for i, eo in enumerate(ents):
        nxt = next((e for e in ents[i + 1:] if e > eo), None)
        lim = nxt if nxt is not None else min(eo + 0x4000, o_hi)
        pos = eo
        while pos < lim:
            if data[pos] == 0xCC:
                break
            ins = next(iter(MD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
            if ins is None:
                break
            for op in ins.operands:
                if op.type == X86_OP_MEM and op.mem.disp == disp and op.mem.base not in (X86_REG_EBP, X86_REG_ESP, 0):
                    res[ins.address] = (ins.mnemonic, ins.op_str)
            pos += ins.size
    return res


B38 = band_scan(0x6F0D0000, 0x6F0E4000, 0x38)


def is_float_read(m, s):
    return m == "fld" or (m in ("movss", "movsd", "movlps") and s.split(",")[0].strip().startswith("xmm"))


FLOAT_RD = sorted(a for a, (m, s) in B38.items() if is_float_read(m, s))
check(FLOAT_RD == [0x6F0D2593, 0x6F0D2993, 0x6F0D29E7, 0x6F0D6663, 0x6F0DADB1],
      "带内 [reg+0x38] 浮点读站全集 = 5 站 %s" % ["0x%08x" % v for v in FLOAT_RD])
OTHER38 = {
    0x6F0D2593: "他域（0x6f0d2370 体＝矩阵/向量数学带）", 0x6F0D2993: "他域（0x6f0d2942 体）", 0x6F0D29E7: "他域（0x6f0d29e7 体）",
    0x6F0D6663: "他域 CGxString+0x38 影偏（FUN_6f0d6650 this=CGxString）",
    0x6F0D777F: "他域 CGxFont+0x38＝cache#2 桶基（同体读 [font+0x40] mask）", 0x6F0D78CE: "他域 CGxFont+0x38 桶基", 0x6F0D7906: "他域 CGxFont+0x38 桶基",
    0x6F0D7927: "他域 CGxFont+0x38 桶基", 0x6F0D822A: "他域 CHARCODEDESC+0x38 列上界（8090）", 0x6F0D8AD7: "他域 CHARCODEDESC+0x38 列上界（d8a80）",
    0x6F0D8C22: "他域 CHARCODEDESC+0x38 列上界（d8a80）", 0x6F0D9340: "他域 CHARCODEDESC+0x38 列上界（宽 getter）",
    0x6F0D9465: "写站 rec+0x38（FUN_6f0d9360，FONT-EV4 在档）", 0x6F0D31C3: "他域写站（宿主 0x6f0d30f0）", 0x6F0D32C8: "他域写站（宿主 0x6f0d31d0）",
    0x6F0D0ADE: "他域整型写站（宿主 0x6f0d0a80）", 0x6F0D0B53: "他域整型写站（宿主 0x6f0d0af0）", 0x6F0D0F64: "他域整型读站（宿主 0x6f0d0f50）",
    0x6F0D251A: "他域整型写站（宿主 0x6f0d2370）", 0x6F0D2757: "他域整型写站（宿主 0x6f0d2370）", 0x6F0D47B3: "他域零初值站（宿主 0x6f0d4750）",
    0x6F0D5C1A: "他域零初值站（宿主 0x6f0d5b80）", 0x6F0DAC40: "他域取址站 lea（da870 内 esi=行组元素容器头）", 0x6F0DECE4: "他域取址站 lea（宿主 0x6f0decc0）",
    0x6F0E06E2: "他域整型写站（宿主 0x6f0e06d0）", 0x6F0E2E00: "他域虚调站 call [eax+0x38]（宿主 0x6f0e2df0）",
    0x6F0D4463: "CGxString 初始化体写站 [str+0x38]←−0.00125（影偏缺省）", 0x6F0D4556: "CHARCODEDESC ctor 零初值站",
    0x6F0D815E: "CHARCODEDESC 写站 hi（8090 左向填）", 0x6F0D823F: "CHARCODEDESC 写站 hi（8090 找隙路）", 0x6F0D8305: "CHARCODEDESC 写站 hi（8090 空行路）",
    0x6F0D902A: "CHARCODEDESC 读站 hi（9020）", 0x6F0D9034: "CHARCODEDESC 读站 hi（9020 缺省支）", 0x6F0D904F: "CHARCODEDESC 读站 hi（9040）",
}
say("     带内 +0x38 全站分类（reg≠ebp/esp；宿主入口＝CC-run/E8E9/dword 三源入口集）")
for a in sorted(B38):
    m, s = B38[a]
    if a == 0x6F0DADB1:
        check(is_float_read(m, s) and "eax" in s, "0x%08x %s %s ＝ rec+0x38 唯一消费站" % (a, m, s))
    else:
        check(a in OTHER38, "0x%08x %s %s ＝ %s" % (a, m, s, OTHER38.get(a, "!!!未归类")))
check(len(B38) == 35, "带内 +0x38 站总数 = 35（浮点读 5／其余他域 30）")

p, end, nload, PAIRS = T_RAW, T_RAW + T_N, 0, []
while p < end - 3:
    if data[p] == 0x8B:
        modrm = data[p + 1]
        if (modrm >> 6) == 1 and (modrm & 7) not in (4, 5) and data[p + 2] == 0x3C:
            va = T_VA + (p - T_RAW)
            ins = list(MD.disasm(data[p:p + 96], va))
            if ins:
                i0 = ins[0]
                if i0.mnemonic == "mov" and "+ 0x3c]" in i0.op_str:
                    nload += 1
                    R = i0.op_str.split(",")[0].strip()
                    for k in ins[1:9]:
                        if k.mnemonic in ("mov", "lea", "pop", "xor", "add", "sub", "movzx", "movsx") and k.op_str.startswith(R + ","):
                            break
                        if k.mnemonic == "call" and R == "eax":
                            break
                        if k.mnemonic in ("movss", "fld", "movsd") and ("[%s + 0x38]" % R) in k.op_str:
                            PAIRS.append((va, k.address))
                            break
    p += 1
check(nload == 592, "全 .text `mov R,[X+0x3c]`（X≠ebp/SIB，disp8 形）站数 = 592")
check(PAIRS == [(0x6F0DADAB, 0x6F0DADB1)], "其中 8 条指令内后随同寄存器 `[R+0x38]` 浮点读者 = 恰 1 站（0x6f0dadab→0x6f0dadb1∈FUN_6f0da870）")

LS = []
p = T_RAW
while p < T_RAW + T_N - 6:
    if data[p] == 0x8B and (data[p + 1] >> 6) == 1 and (data[p + 1] & 7) not in (4, 5) and data[p + 2] == 0x40:
        reg = (data[p + 1] >> 3) & 7
        if data[p + 3] == 0x83 and data[p + 4] == 0xF8 + reg and data[p + 5] == 0xFF:
            LS.append(T_VA + (p - T_RAW))
    p += 1
LSB = [v for v in LS if 0x6F0D0000 <= v < 0x6F0E4000]
check(LSB == [0x6F0D7772, 0x6F0D78BE, 0x6F0D78FE],
      "带内 cache#2（TSHashTable<GLYPHBITMAPDATA>）查找签名邻接形站 `mov R,[font+0x40]; cmp R,-1` = 3 站 %s（宿主 76d0/7870×2；dd110 同签名非邻接形＝0x6f0dd15d→0x6f0dd169 另钉）" % ["0x%08x" % v for v in LSB])
check(not any(0x6F0DD110 <= v < 0x6F0DD457 for v in FLOAT_RD) and not any(0x6F0D76D0 <= v < 0x6F0D7A89 for v in FLOAT_RD),
      "cache#2 查找宿主 dd110／76d0／7870 体内零 [reg+0x38] 浮点读站 → 记录指针两路（[cell+0x3c]／cache#2 查找）均无第二个 rec+0x38 浮点消费者")

say("")
say("### M1 TSExplicitList 模型对拍（dc880/dc7e0 逐句转录；期望按「mode==1 插锚前·其余插锚后」独立手推）")


class TSL:
    """头 {A@H, fwd@H+4, bwd@H+8}；框=(id==0 ? H+4 : A+id)；框 {fwd@框, bwd@框+4}。"""

    def __init__(self):
        self.m = {}

    def g(self, a):
        return self.m.get(a, 0)

    def init(self, H, A):
        self.m[H] = A & M32
        self.m[H + 4] = H + 4
        self.m[H + 8] = (~(H + 4)) & M32

    def frame(self, H, i):
        return H + 4 if i == 0 else (self.g(H) + i) & M32

    def unlink(self, H, F):
        if self.g(F) != 0:
            nxt = self.g(F)
            prv_id = self.g(F + 4)
            if sgn(prv_id) <= 0:
                prv = (~prv_id) & M32
            else:
                prv = (F - self.g(nxt + 4) + prv_id) & M32
            self.m[prv] = nxt
            self.m[nxt + 4] = self.g(F + 4)
            self.m[F] = 0
            self.m[F + 4] = 0

    def insert(self, H, i, mode, pos):
        F = self.frame(H, i)
        self.m.setdefault(F, 0)
        self.m.setdefault(F + 4, 0)
        self.unlink(H, F)
        anc = self.frame(H, pos)
        if ((mode - 1) & M32) != 0:
            c = self.g(anc)
            self.m[F] = c
            self.m[F + 4] = self.g(c + 4)
            self.m[c + 4] = i
            self.m[anc] = F
        else:
            self.m[F] = anc
            self.m[F + 4] = self.g(anc + 4)
            prv_id = self.g(anc + 4)
            A = self.g(H)
            if sgn(prv_id) <= 0:
                self.m[(~prv_id) & M32] = F
            else:
                if sgn(A) < 0:
                    A = (anc - self.g(self.g(anc) + 4)) & M32
                self.m[(prv_id + A) & M32] = F
            self.m[anc + 4] = i

    def fwd(self, H):
        A = self.g(H)
        out, p, n = [], self.g(H + 4), 0
        while p != H + 4 and n < 64:
            out.append((p - A) & M32)
            p = self.g(p)
            n += 1
        return out

    def bwd(self, H):
        A = self.g(H)
        out, i, n = [], self.g(H + 8), 0
        while sgn(i) > 0 and n < 64:
            out.append(i)
            i = self.g((A + i + 4) & M32)
            n += 1
        return out

    def audit(self, H):
        ids = self.fwd(H)
        A = self.g(H)
        if not ids:
            return self.g(H + 4) == H + 4 and sgn(self.g(H + 8)) <= 0
        fr = [(A + i) & M32 for i in ids]
        ok = self.g(H + 4) == fr[0] and self.g(H + 8) == ids[-1] and self.g(fr[-1]) == H + 4
        ok = ok and sgn(self.g(fr[0] + 4)) <= 0 and ((~self.g(fr[0] + 4)) & M32) == H + 4
        for k in range(len(ids) - 1):
            ok = ok and self.g(fr[k]) == fr[k + 1] and self.g(fr[k + 1] + 4) == ids[k]
        return ok


L = TSL()
for A in (4, 8, 0xC, 0x18, 0x20):
    H = 0x20000000 + A * 0x100
    L.init(H, A)
    n1, n2, n3, n4, n5 = [0x10000000 + k * 0x100 for k in range(5)]
    seq = [(n1, 0, 0, [n1]), (n2, 0, n1, [n1, n2]), (n3, 1, n1, [n3, n1, n2]), (n4, 2, n3, [n3, n4, n1, n2]),
           (n5, 0, 0, [n5, n3, n4, n1, n2]), (n4, 0, 0, [n4, n5, n3, n1, n2]), (n1, 1, n2, [n4, n5, n3, n1, n2])]
    ok = True
    for i, mode, pos, exp in seq:
        L.insert(H, i, mode, pos)
        ok = ok and L.fwd(H) == exp and L.bwd(H) == exp[::-1] and L.audit(H)
    check(ok, "A=0x%x 七步插入（mode 0/1/2·pos 头/节点）正向序与反向序全中＋链一致性审计过" % A)

say("     （期望序：mode≠1＝紧随锚后、mode==1＝紧居锚前；空态 bwd=~&头+4 负值终止）")

say("")
say("### M2 LRU（P4·A=0x20）：dd110 尾插＝dc880(mode 1,pos 0)；victim＝头 fwd 首节点")
Lr = TSL()
HL = 0x21000000
Lr.init(HL, 0x20)
a, b, c, d = [0x11000000 + k * 0x40 for k in range(4)]
for x in (a, b, c):
    Lr.insert(HL, x, 1, 0)
v1 = Lr.fwd(HL)[0]
Lr.insert(HL, b, 1, 0)                      # 命中重挂（摘链＋尾插）
v2 = Lr.fwd(HL)[0]
Lr.unlink(HL, (0x20 + a) & M32)             # 驱逐最老
Lr.insert(HL, d, 1, 0)
v3 = Lr.fwd(HL)[0]
check((v1, v2, v3) == (a, a, c) and Lr.fwd(HL) == [c, b, d] and Lr.audit(HL),
      "LRU 序：尾插 a,b,c→victim=a；命中 b→[a,c,b] victim=a；驱逐 a 后尾插 d→[c,b,d] victim=c")

say("")
say("### M3 桶链/表级链双头插（dbb90）与 CGxString 注册（da630）：查找/遍历走 bwd＝插入序")
Lb = TSL()
HB, HT, HF = 0x22000000, 0x22000100, 0x22000200
Lb.init(HB, 4)
Lb.init(HT, 0xC)
Lb.init(HF, 8)
c1, c2, c3 = [0x12000000 + k * 0x100 for k in range(3)]
for x in (c1, c2, c3):
    Lb.insert(HB, x, 0, 0)
    Lb.insert(HT, x, 0, 0)
check(Lb.fwd(HB) == [c3, c2, c1] and Lb.bwd(HB) == [c1, c2, c3] and Lb.fwd(HT) == [c3, c2, c1] and Lb.bwd(HT) == [c1, c2, c3]
      and Lb.audit(HB) and Lb.audit(HT), "同一节点双链：桶链/表级链均头插，bwd 走查序＝插入序 [c1,c2,c3]（dd110 桶链查找即此向）")
s1, s2, s3 = [0x13000000 + k * 0x100 for k in range(3)]
for x in (s1, s2, s3):
    Lb.insert(HF, x, 0, 0)
check(Lb.fwd(HF) == [s3, s2, s1] and Lb.bwd(HF) == [s1, s2, s3] and Lb.audit(HF),
      "CGxString 链头插：ded50/da210 沿 bwd 遍历序＝注册序 [s1,s2,s3]")

say("")
say("### M4 行分配器（8090）＋驱逐级联（d8a80）模型对拍（期望值手推；行宽 0x100）")
ROWW = 0x100


class RowSim:
    def __init__(self, Ls, row):
        self.L, self.row, self.H = Ls, row, row + 4
        Ls.init(self.H, 0x18)
        self.w = ROWW
        self.c = {}
        self.nid = 0x30000000

    def new(self):
        self.nid += 0x40
        return self.nid

    def order(self):                          # 头 fwd 起＝最右→最左
        return self.L.fwd(self.H)

    def right(self, x):                       # bwd 邻（[x+0x1c]）＝右邻；无则 0
        o = self.order()
        k = o.index(x)
        return o[k - 1] if k > 0 else 0

    def g9040(self, x):                       # 左隙：左邻无则 = lo
        o = self.order()
        k = o.index(x)
        lo = self.c[x][0]
        return lo if k == len(o) - 1 else lo - self.c[o[k + 1]][1] - 1

    def g9020(self, x):                       # 右隙：右邻无则 0xff−hi
        o = self.order()
        k = o.index(x)
        hi = self.c[x][1]
        return 0xFF - hi if k == 0 else self.c[o[k - 1]][0] - hi - 1

    def tail(self):                           # [row]=9040(X) 后自 X 沿 bwd 取 max(9020)
        o = self.order()
        if not o:
            self.w = 0
            return
        X = o[-1]
        self.w = self.g9040(X)
        cur = X
        while True:
            g = self.g9020(cur)
            if g > self.w:
                self.w = g
            cur = self.right(cur)
            if cur == 0:
                return

    def alloc(self, W):                       # FUN_6f0d8090
        if self.w < W:
            return None
        o = self.order()
        cid = self.new()
        if not o:                             # 空行路：列 [0,W−1]，头插
            self.c[cid] = (0, W - 1)
            self.L.insert(self.H, cid, 0, 0)
            self.w = self.w - W
            return cid
        X = o[-1]
        self.w = self.g9040(X)
        if self.w >= W:                       # 左向填：[X.lo−W, X.lo−1]，插在 X 之后（fwd）
            self.c[cid] = (self.c[X][0] - W, self.c[X][0] - 1)
            self.L.insert(self.H, cid, 0, X)
            self.tail()
            return cid
        cur, ext, flag = X, None, False       # 找隙路：自 X 沿 bwd 取首个 9020≥W 的 cur
        while True:
            nxt = self.right(cur)
            g = self.g9020(cur)
            if flag:
                if g > self.w:
                    self.w = g
            elif g >= W:                      # 扩展 cell：[cur.hi+1, cur.hi+W]，插在 cur 之前（fwd）
                ext = cid
                self.c[cid] = (self.c[cur][1] + 1, self.c[cur][1] + W)
                self.L.insert(self.H, cid, 1, cur)
                flag = True
                cur = ext
                continue
            elif nxt == 0:
                return None
            cur = nxt
            if cur == 0:
                return ext

    def evict(self, victim, W):               # FUN_6f0d8a80
        acc, freed, cur = 0, [], victim
        while acc < W:
            lo, hi = self.c[cur]
            acc = acc + self.g9020(cur) + 1 + (hi - lo)
            nxt = self.right(cur)
            self.L.unlink(self.H, (0x18 + cur) & M32)
            del self.c[cur]
            freed.append(cur)
            cur = nxt
            if cur == 0:
                break
        while cur == 0 and acc < W:           # 第二相：自最右 cell 起继续
            o = self.order()
            if not o:
                break
            cur = o[0]
            while acc < W:
                lo, hi = self.c[cur]
                acc = acc + self.g9020(cur) + 1 + (hi - lo)
                nxt = self.right(cur)
                self.L.unlink(self.H, (0x18 + cur) & M32)
                del self.c[cur]
                freed.append(cur)
                cur = nxt
                if cur == 0:
                    break
        self.tail()
        return acc, freed


def span(r, ids):
    return [r.c[i] for i in ids]


R1 = RowSim(L, 0x40000000)
A = R1.alloc(20)
B = R1.alloc(30)
C = R1.alloc(50)
D = R1.alloc(10)
E = R1.alloc(10)
check(span(R1, [A, B, C, D, E]) == [(0, 19), (20, 49), (50, 99), (100, 109), (110, 119)] and R1.order() == [E, D, C, B, A] and R1.w == 136
      and L.audit(R1.H), "建行 20/30/50/10/10：列区间首尾相接 0..119、行链 fwd 序 [E,D,C,B,A]（最右居首）、[row]=136")
acc, freed = R1.evict(C, 1)
check(acc == 50 and freed == [C] and R1.w == 136, "驱逐 C 目标宽 1：acc=50（=D.lo−C.lo）恰释放 C；[row] 尾段重算=136")
F = R1.alloc(30)
check(R1.c[F] == (50, 79) and R1.order() == [E, D, F, B, A] and R1.w == 136, "再分配 30：找隙路落 [50,79]（B 右隙 50≥30）插在 B 前；[row]=136")
G = R1.alloc(25)
check(R1.c[G] == (120, 144) and R1.w == 111, "再分配 25：落 E 右隙 [120,144]；[row]=111（=0xff−144）")
H = R1.alloc(12)
check(R1.c[H] == (80, 91) and R1.w == 111, "再分配 12：落 F 右隙 20 内紧贴 [80,91]（余隙 8）")
I = R1.alloc(8)
check(R1.c[I] == (92, 99) and R1.w == 111 and R1.order() == [G, E, D, I, H, F, B, A], "再分配 8：落 H 右隙 8 恰满 [92,99]")
check(R1.alloc(112) is None, "分配 112：入口守门 [row]=111<112 → 返 0")
acc, freed = R1.evict(B, 112)
check(acc == 236 and freed == [B, F, H, I, D, E, G] and R1.order() == [A] and R1.w == 236,
      "驱逐 B 目标宽 112：沿 bwd 逐个释放 B,F,H,I,D,E,G 至行尾，acc=236（=0x100−B.lo）；[row]=236")
J = R1.alloc(112)
check(R1.c[J] == (20, 131) and R1.order() == [J, A] and R1.w == 124, "换新 112：落 A 右隙 [20,131]；[row]=124")

R2 = RowSim(L, 0x40001000)
A2 = R2.alloc(20)
B2 = R2.alloc(30)
C2 = R2.alloc(50)
acc, freed = R2.evict(A2, 1)
check(acc == 20 and freed == [A2] and R2.w == 156, "驱逐最左 A：[row]=max(9040(B)=20, 9020(C)=156)=156")
K = R2.alloc(15)
check(R2.c[K] == (5, 19) and R2.order() == [C2, B2, K], "左向填：9040(B)=20≥15 → K=[5,19] 紧贴 B 左侧，插在 B 之后（fwd）成新最左")
L2 = R2.alloc(5)
check(R2.c[L2] == (0, 4) and R2.order() == [C2, B2, K, L2] and R2.w == 156, "左向填 5：L=[0,4] 行左端填满；[row]=156")
M2 = R2.alloc(7)
check(R2.c[M2] == (100, 106) and R2.order() == [M2, C2, B2, K, L2] and R2.w == 149, "分配 7：左端无隙→找隙路落 C 右隙 [100,106]；[row]=149")
check(L.audit(R2.H), "R2 行链一致性审计过")

R3 = RowSim(L, 0x40002000)
for w in (20, 30, 50):
    R3.alloc(w)
o3 = R3.order()
acc, freed = R3.evict(o3[1], 240)   # o3=[C,B,A]，victim=B
check(acc == 492 and len(freed) == 3 and R3.w == 0 and R3.order() == [], "驱逐目标宽 240：第一相释放 B,C 至行尾 acc=236<240 → 第二相自最右 A 续释 acc=492；行空 [row]=0")
check(R3.alloc(256) is None, "空行 [row]=0 < 256 → 返 0")
say("     模型结论：fwd=左邻（列号小端）／bwd=右邻；首 cell [0,W−1]；找隙路＝自最左 cell 沿 bwd 首个右隙≥W 处紧贴下沿分配")

say("")
say("### 校验计数")
say("断言 %d 项：PASS %d / FAIL %d" % (COUNT[0] + COUNT[1], COUNT[0], COUNT[1]))
if COUNT[1]:
    say("!! 存在 FAIL 项——禁止 --write")
    print("\n".join(OUT))
    sys.exit(1)

body = "\n".join(OUT) + "\n"
sha = hashlib.sha256(body.encode("utf-8")).hexdigest()

if "--write" in sys.argv:
    old = open(SUMMARY, "rb").read().decode("utf-8") if os.path.exists(SUMMARY) else None
    if old is not None and old != body:
        print("!! 摘要与既有文件不一致——确定性破坏，拒绝覆写")
        sys.exit(1)
    with open(SUMMARY, "wb") as f:
        f.write(body.encode("utf-8"))
    print("WROTE %s (%d B) sha256=%s" % (SUMMARY, len(body.encode("utf-8")), sha))
elif "--check" in sys.argv:
    old = open(SUMMARY, "rb").read().decode("utf-8")
    ok = old == body
    print("CHECK %s sha256=%s" % ("OK" if ok else "MISMATCH", sha))
    if not ok:
        sys.exit(1)
else:
    print(body)
    print("sha256=%s" % sha)
    print("(use --write / --check)")
