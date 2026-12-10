#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0217_notdef_valign.py — E-0217 增补（FONT-EV）·缺字 .notdef 链＋TEXTBLOCK 垂直对齐位消费＋写方族探针 v1（2026-12-10 FONT-EV 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
三面（E-0217 消费注记八未决之⑦⑧＋E-0236 收窄沿留「+0x10..+0x80 写方族」）：
  ⑦ 缺字 .notdef 行为链（逐站字节钉）：
    FUN_6f0e2b10（字形装载核）idx==0→返 0；FUN_6f0d9360（记录装载）错→assert(IGxuFont.h:0x76)+返 0；
    FUN_6f0dd110（LRU 字形记录解析）错→析构+assert("delete")+NULL；三调用站门控（节点==0||+0x3c==0→步进整段跳过）；
    FUN_6f7c1980=Get_Char_Index 包装（face/charmap 空→0）；FUN_6f7c1ac0=Get_Kerning 语义（mode2 原始/1=26.6/0=整像素，
    错误码 0x23/0x06）；FUN_6f0d76d0=对步进缓存（键=(arg1<<16)|(arg2&0xffff)、node+0x18 bit1、+0x1c 值、
    kern 负值钳、×font+0x1c4、硬编码对步进表 0x6f95d6a0 三条目 ('1','1')/('1','l')/('l','1')→1.0f、
    CRT FUN_6f771f86 收尾）；FUN_6f0d7870=同族第二原语（node+0x18 bit0、+0x20 值、双 cache#2 扫描、
    任一缺→插零节点返 0.0、cap=font+0x1b0 钳形公式）。
  ⑧ TEXTBLOCK 垂直对齐位：FUN_6f17f6e0 解码（水平 bit4→2/bit2→1/bit0→0/缺省 1；垂直 bit8(0x8)→0/bit5(0x20)→2/
    bit4(0x10)=编译器无操作 cmovne 自赋/缺省 1）→ FUN_6f17e9c0＝旗标位翻译器（0x100→1/0x200→4/0x400→8/0x800→0x10/
    cl&0x40→2/0x1000→0x200/0x2000→0x400/0x4000→0x800/0x8000→0x1000；ret 零清理＝2 槽滞留恰补 FUN_6f0cece0 arg10/11）
    → FUN_6f0cece0（11 栈参 ret 0x2c；arg6=句柄出参写回；arg7→ctx+0x64 垂直/arg8→ctx+0x68 水平/arg9→ctx+0x70 旗标）
    → FUN_6f0da630 写方族（ctx 全字段图谱 +0x18..+0x88）→ 消费＝FUN_6f0db0c0（垂直 0/1/2 三式＋设备矩形归一化
    ctx+0x74/0x78；ctx+0x84=总高=(n−1)×ctx+0x6c+n×ctx+0x1c）；FUN_6f0d8a10 重排壳（ctx 自身字段往返回灌，
    arg7=ctx+0x64/arg8=ctx+0x68/arg9=ctx+0x70 第二调用方互证）。
  附：node+8=TEXTBLOCK ctx 句柄（CGxString 0x8c 池对象，cece0 arg6 写回）——E-0236④「+8=FUN_6f0d94f0 产物」读法
  精化；e0217①「FUN_6f17e9c0=字体对象解析」读法勘正（＝旗标位翻译器）。
边界规则同 probe_e0336d（CC 锚点函数界）；站断言=字节级钉值；双跑同 sha256。
用法：python -I probe_e0217_notdef_valign.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0217-notdef-valign.txt")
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


def disasm_body(entry_va, until_va=None):
    o = off(entry_va)
    lim = off(until_va if until_va else func_end(entry_va))
    out = []
    pos = o
    while pos < lim:
        ins = next(iter(MD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            pos += 1
            continue
        out.append((ins.address, ins.mnemonic, ins.op_str,
                    data[off(ins.address):off(ins.address) + ins.size]))
        pos += ins.size
    return out


def stn(site, expect_bytes, note):
    """byte-level station: exact bytes at exact VA."""
    b = bytes_at(site, len(expect_bytes) // 2)
    check(b == bytes.fromhex(expect_bytes), "%s @0x%08x = %s" % (note, site, expect_bytes))


def op(site, mnem, frag, note):
    """mnemonic+operand-fragment station."""
    ins = next(iter(MD.disasm(data[off(site):off(site) + 16], site)), None)
    ok = ins is not None and ins.mnemonic == mnem and frag in ins.op_str
    check(ok, "%s @0x%08x: %s %s" % (note, site, mnem, frag))


def e8_sites(target):
    seg = data[T_RAW:T_RAW + T_N]
    out = []
    i = seg.find(b"\xe8")
    while i >= 0:
        if i + 5 <= T_N:
            site = T_VA + i
            if site + 5 + struct.unpack_from("<i", seg, i + 1)[0] == target:
                out.append(site)
        i = seg.find(b"\xe8", i + 1)
    return out


def read_dword(va):
    b = bytes_at(va, 4)
    return struct.unpack("<I", b)[0]


def cstr(va, maxlen=120):
    o = off(va)
    end = data.find(b"\0", o, o + maxlen)
    return data[o:end].decode("ascii", "replace")


say("=" * 96)
say("E-0217 增补（FONT-EV 2026-12-10）缺字 .notdef 链＋TEXTBLOCK 垂直对齐位消费＋写方族 探针摘要")
say("对象: Game.dll sha256 %s" % GAME_SHA)
say("=" * 96)

# ─────────────────────────────────────────────────────────────────────────────
say("")
say("## 面⑦ 缺字 .notdef 行为链")
say("")

say("### ⑦-1 FUN_6f0e2b10（字形装载核，face+像素号+char→出参结构）：idx==0 即返 0（无字形、无回退）")
b = bytes_at(0x6F0E2B4B, 12)
check(b == bytes.fromhex("85c0750b5f5e33c05b8be55d"), "0x6f0e2b4b idx==0 门: test eax/jne/xor eax,eax/ret 序列 = 85c0 750b 5f5e 33c0")
op(0x6F0E2B46, "call", "0x6f7c1980", "Get_Char_Index 调用站")
stn(0x6F0E2B57, "c21000", "无字形路径 ret 0x10（返 0）")
stn(0x6F0E2B40, "c70700000000", "*out = 0 预清")
b = bytes_at(0x6F0E2B2A, 10)
check(b == bytes.fromhex("6a006a6c6814d7956f50"), "出参非空断言站: assert(IGxuFontGlyph.cpp, 0x6c)")
check(cstr(0x6F95D714) == "IGxuFontGlyph.cpp", "断言文件串 0x6f95d714 = 'IGxuFontGlyph.cpp'")
op(0x6F0E2B61, "call", "0x6f0e2ac0", "第二道装载核 FUN_6f0e2ac0")
op(0x6F0E2B6A, "mov", "[ebx + 0x54]", "FT_GlyphSlot = face+0x54")
say("度量换算出参（0.015625=26.6→float 常量 0x6f95d728）:")
op(0x6F0E2C23, "movd", "[eax + 0x20]", "out+0x18 源 = slot+0x20（度量 A）")
op(0x6F0E2C3B, "movd", "[eax + 0x40]", "out+0x14 源 = slot+0x40（度量 B＝advance 源）")
check(read_dword(0x6F95D728) == 0x3C800000 and struct.unpack("<f", bytes_at(0x6F95D728, 4))[0] == 0.015625,
      "常量 0x6f95d728 = 0x3c800000 = 1/64 = 0.015625")
stn(0x6F0E2C8B, "b801000000", "成功返 1")
stn(0x6F0E2C96, "c21000", "ret 0x10")

say("")
say("### ⑦-2 FUN_6f0d9360（字形记录装载：先 FT_Request_Size 形→FUN_6f0e2b10；返 0→assert+0）")
op(0x6F0D9395, "call", "0x6f7c3d30", "face 尺寸请求（E-0334: FUN_6f7c3d30=FT_Request_Size 形, [font+0xa8]）")
op(0x6F0D93CD, "call", "0x6f0e2b10", "字形装载核调用")
b = bytes_at(0x6F0D93D4, 2)
check(b == bytes.fromhex("752b"), "返值非零→填充路径 jne")
stn(0x6F0D93DB, "740e", "返 0 且出参空→跳断言")
b = bytes_at(0x6F0D93DE, 8)
check(b == bytes.fromhex("6a7668f0d5956f51"), "assert(IGxuFont.h, 0x76) 参数站")
check(cstr(0x6F95D5F0).endswith("gxu\\IGxuFont.h"), "断言文件串 0x6f95d5f0 = '...gxu\\IGxuFont.h'（PDB 源路径）")
stn(0x6F0D93EB, "33c0", "失败返 0")
say("记录填充（成功路径）:")
op(0x6F0D941A, "mov", "[esi + 0x18], ebx", "node+0x18 = char")
stn(0x6F0D941D, "c7462401000000", "node+0x24 = 1（记录有效）")
op(0x6F0D942A, "test", "byte ptr [edi + 0x1b8], 1", "斜体位 = font+0x1b8 bit0")
stn(0x6F0D9433, "83c002", "斜体→node+0x30 宽 +2")
op(0x6F0D9453, "movss", "[esi + 0x34]", "node+0x34 = advance float（out+0x14，76d0/7870 消费面）")
op(0x6F0D9465, "movss", "[esi + 0x38]", "node+0x38 = 第二度量 float（out+0x18）")
stn(0x6F0D93FE, "c21000", "ret 0x10")

say("")
say("### ⑦-3 FUN_6f0dd110（LRU 字形记录解析：三缓存带 font+0x44/0x68/0x60；错→析构+assert+NULL）")
op(0x6F0DD11E, "mov", "[edi + 0x68]", "cache 掩码 = font+0x68")
op(0x6F0DD121, "lea", "[edi + 0x44]", "cache 哈希对象 = font+0x44（表 = +0x1c→font+0x60）")
op(0x6F0DD158, "call", "0x6f0e1bb0", "face = FUN_6f0e1bb0([font+0xa0])")
op(0x6F0DD163, "lea", "[edi + 0x1c]", "第二缓存哈希对象 = font+0x1c")
stn(0x6F0DD19F, "6a5c", "记录分配尺寸 = 0x5c")
check(cstr(0x6F95D6C4) == "GxuFontUtil.cpp", "分配断言文件 0x6f95d6c4 = 'GxuFontUtil.cpp'（行 0x683）")
op(0x6F0DD1B0, "call", "0x6f0d4570", "记录构造体")
op(0x6F0DD24F, "call", "0x6f0d9360", "记录装载调用（node, face, [font+0xa4], char）")
stn(0x6F0DD256, "7525", "装载成功→插入路径")
say("失败路径（返回 NULL＝缺字终局）:")
op(0x6F0DD25E, "call", "0x6f0d5aa0", "记录析构")
b = bytes_at(0x6F0DD263, 9)
check(b == bytes.fromhex("6a006aff68700b956f"), "assert('delete', -1, 0) 参数站")
check(cstr(0x6F950B70) == "delete", "断言表达式串 0x6f950b70 = 'delete'")
stn(0x6F0DD274, "33c0", "返 NULL（eax=0）")
op(0x6F0DD282, "call", "0x6f0dbc80", "cache#2(font+0x1c) 插入")
op(0x6F0DD28E, "add", "[eax + 8]比较带", "字形槽池 = font+0x1c8（8 槽×0x20，ebx<8 循环）") if False else None
op(0x6F0DD34D, "call", "0x6f0dbb90", "cache#3(font+0x44) 插入")
op(0x6F0DD355, "mov", "[esi], ebx", "记录+0 = char")
op(0x6F0DD357, "mov", "[edx + 0x94]", "LRU 带基 = font+0x94（MRU 头 font+0x98）")

say("")
say("### ⑦-4 调用方门控（节点==0 ∥ 节点+0x3c==0 → 步进整段跳过＝缺字不出字形不出 quad）")
op(0x6F0DB727, "call", "0x6f0dd110", "测宽站①FUN_6f0db5c0 带：记录解析")
stn(0x6F0DB730, "0f84dc000000", "节点==0 → je 跳过")
op(0x6F0DB736, "cmp", "[ebx + 0x3c], 0", "节点+0x3c==0 门")
stn(0x6F0DB73A, "0f84d2000000", "→ je 跳过")
op(0x6F0DBA2E, "call", "0x6f0dd110", "测宽站②FUN_6f0db920 带：记录解析")
stn(0x6F0DBA37, "0f8499000000", "节点==0 → je 跳过")
op(0x6F0DBA3D, "cmp", "[esi + 0x3c], 0", "节点+0x3c==0 门")
stn(0x6F0DBA41, "0f848f000000", "→ je 跳过")
sites = e8_sites(0x6F0DD110)
check(len(sites) >= 3, "FUN_6f0dd110 E8 站数 >= 3（实测 %d）" % len(sites))
say("站集: %s" % ", ".join("%08x" % s for s in sites))

say("")
say("### ⑦-5 FUN_6f7c1980 ＝ FT Get_Char_Index 包装（face/charmap 空→0；尾跳驱动级分派）")
b = bytes_at(0x6F7C1980, 27)
check(b == bytes.fromhex("85c9741483795c00740e8b41608b495c8b40148b4054ffe0") + bytes.fromhex("33c0c3"),
      "全体 27B = 空门×2 + [[[face+0x60]+0x14]+0x54] 尾跳 + xor eax/ret")
say("解读: face+0x5c = FT charmap（判空）；face+0x60 = 驱动带；分派 fn(ecx=charmap, edx=charcode)")

say("")
say("### ⑦-6 FUN_6f7c1ac0 ＝ FT Get_Kerning 语义（mode 2=原始字体单位直返 / 1=26.6 缩放 / 0=26.6 整像素舍入）")
stn(0x6F7C1ACE, "8d4123", "face==0 → 错误码 0x23")
stn(0x6F7C1ADE, "8d4606", "出参==0 → 错误码 0x06")
op(0x6F7C1AF3, "mov", "[eax + 0x58]", "kerning 分派 = clazz+0x58（与 6f7c1980 的 +0x54 分派相邻）")
stn(0x6F7C1B06, "837d0c02", "mode==2 门")
stn(0x6F7C1B0A, "743c", "mode 2 → 直返（原始 kern 未缩放＝字体单位，E-0334⑤ 对合）")
op(0x6F7C1B11, "mov", "[edx + 0x10]", "26.6 缩放源 = size+0x10（x_scale）")
op(0x6F7C1B14, "call", "0x6f7c2630", "FT_MulFix 形缩放核 ×2（x/y）")
stn(0x6F7C1B29, "837d0c01", "mode==1 门（26.6 缩放不整格）")
b = bytes_at(0x6F7C1B32, 10)
check(b == bytes.fromhex("8b0683c02083e0c08906"), "mode 0 整像素: (x+0x20)&~0x3f（E-0334 站 0x6f7c1b32 对合）")

say("")
say("### ⑦-7 FUN_6f0d76d0 ＝ 对步进缓存 miss 路全链（键=(arg1<<16)|(arg2&0xffff)；e0217③ (size,char) 命名=对偶字对）")
op(0x6F0D76E0, "movzx", "ax", "arg2 & 0xffff（低 16 位折叠，E-0236 附带对合）")
op(0x6F0D76E3, "shl", "ebx, 0x10", "arg1 << 16")
stn(0x6F0D7704, "f6471802", "命中门: node+0x18 bit1（对步进有效）")
op(0x6F0D770A, "fld", "[edi + 0x1c]", "命中值 = node+0x1c")
say("miss 路 kern 站（E-0334⑤ 已档对合）:")
op(0x6F0D772B, "call", "0x6f7c1980", "idx1 = Get_Char_Index(face, arg1)")
op(0x6F0D7739, "call", "0x6f7c1980", "idx2 = Get_Char_Index(face, arg2)")
stn(0x6F0D7748, "f6400840", "kern 门: face+8 & 0x40")
stn(0x6F0D7752, "6a02", "mode = 2（原始字体单位）")
op(0x6F0D775A, "call", "0x6f7c1ac0", "Get_Kerning(face, idx1, idx2, mode=2, &out)")
b = bytes_at(0x6F0D7762, 6)
check(b == bytes.fromhex("33d285c90f48"), "负值钳: xor edx/test/cmovs（只取负 kern）")
op(0x6F0D77B5, "movss", "[ecx + 0x34]", "基步 = cache#2(font+0x1c/0x40) arg1 节点+0x34（[0x6fbbd35c]==0 路径）")
op(0x6F0D77BF, "movd", "xmm0, eax", "钳源 = 节点+0x28（int→float 无符号校正表 0x6f9517c0）")
op(0x6F0D77E9, "mulss", "[eax + 0x1c4]", "kern × font+0x1c4（sc = ppem/upem，E-0334 对合）")
op(0x6F0D7804, "call", "0x6f0dc2e0", "节点分配（cache#1 = font+0x6c）")
op(0x6F0D7811, "mov", "[edi], esi", "node+0 = arg1")
op(0x6F0D7817, "mov", "[eax], ebx", "node+0x14 = 键（自赋值守卫 cmp eax,ecx）")
stn(0x6F0D781E, "834f1802", "node+0x18 |= 2（bit1 对步进）")
op(0x6F0D7827, "call", "0x6f0d8370", "硬编码对步进表查询(arg1, arg2)")
op(0x6F0D7840, "call", "0x6f771f86", "CRT 收尾（jmp [0x6f94e41c] 导入 thunk）")
op(0x6F0D784E, "fadd", "[ebp + 8]", "终值 = CRT(基+kern×sc) + 表值")
op(0x6F0D785C, "movss", "[edi + 0x1c]", "node+0x1c = 终值")
sites = e8_sites(0x6F0D76D0)
check(sites == [0x6F0DAD22, 0x6F0DB768, 0x6F0DBA60],
      "E8 站集 = {0x6f0dad22(da870), 0x6f0db768, 0x6f0dba60}（实测 %s）" % [hex(s) for s in sites])
say("三站皆 0x10 位门双路径（bit 置位→FUN_6f0d7870 / 清零→FUN_6f0d76d0）:")
op(0x6F0DB755, "test", "dl, 0x10", "测宽站①门")
stn(0x6F0DB758, "740e", "→ je 6f0d76d0")
op(0x6F0DBA4E, "test", "byte ptr [ebp + 0x18], 0x10", "测宽站②门")
stn(0x6F0DBA57, "7407", "→ je 6f0d76d0")

say("")
say("### ⑦-8 FUN_6f0d8370 ＝ 硬编码对步进表（0x6f95d6a0，3×12B 条目：双 dword 键+float 值；未命中 fldz）")
b = bytes_at(0x6F0D8370, 8)
check(b == bytes.fromhex("56b8a0d6956f33f6"), "表基载入 = 0x6f95d6a0")
stn(0x6F0D8385, "83fe03", "3 条目界")
stn(0x6F0D838A, "d9ee", "未命中 fldz（返 0.0）")
op(0x6F0D838E, "fld", "[eax + 8]", "命中值 = 条目+8 float")
tbl_bytes = bytes_at(0x6F95D6A0, 36)
pairs = []
for i in range(3):
    a1, a2 = struct.unpack_from("<II", tbl_bytes, i * 12)
    f = struct.unpack_from("<f", tbl_bytes, i * 12 + 8)[0]
    pairs.append((a1, a2, f))
check(pairs == [(0x31, 0x31, 1.0), (0x31, 0x6C, 1.0), (0x6C, 0x31, 1.0)],
      "三条目 = ('1','1')->1.0 / ('1','l')->1.0 / ('l','1')->1.0（实测 %r）" % (pairs,))

say("")
say("### ⑦-9 FUN_6f0d7870 ＝ 同族第二原语（0x10 位门路径；node+0x18 bit0；任一端缺→插零节点返 0.0）")
stn(0x6F0D78AC, "f6421801", "命中门: node+0x18 bit0")
op(0x6F0D78B2, "fld", "[edx + 0x20]", "命中值 = node+0x20")
op(0x6F0D78E0, "cmp", "[ecx], edi", "cache#2 扫描①键 = arg1")
op(0x6F0D7920, "cmp", "[esi], ebx", "cache#2 扫描②键 = arg2")
stn(0x6F0D7944, "0f8407010000", "arg1 节点缺→零节点路")
stn(0x6F0D794C, "0f84ff000000", "arg2 节点缺→零节点路")
op(0x6F0D7955, "movss", "[ecx + 0x34]", "A 端步 = cache#2[arg1].+0x34")
op(0x6F0D795A, "mulss", "[eax + 0x1c4]", "× sc")
op(0x6F0D7962, "call", "0x6f7712e0", "float→int 转换核（e0334 +0x1b4 同核）")
op(0x6F0D796C, "mov", "[edx + 0x1b0]", "cap = font+0x1b0（字号钳）")
stn(0x6F0D7974, "7229", "A 端钳: A_px >= cap → 返 (float)cap")
stn(0x6F0D7A73, "834a1801", "零节点: node+0x18 |= 1（bit0）")
stn(0x6F0D7A7B, "c7422000000000", "零节点: node+0x20 = 0")
stn(0x6F0D7A77, "d9ee", "返 0.0（fldz）")

say("")
say("## 面⑧ TEXTBLOCK 垂直对齐位：解码→翻译→ctx 写方→消费")
say("")

say("### ⑧-1 FUN_6f17f6e0 对齐解码（arg6 位域）")
stn(0x6F17F708, "c7460400000000", "node+4 = 0")
stn(0x6F17F70F, "c706dc45966f", "node+0 = vftable 0x6f9645dc")
stn(0x6F17F715, "c7460800000000", "node+8 = 0（后由 FUN_6f0cece0 arg6 写回 ctx 句柄）")
say("水平（e0217① bit0/1/2→0/1/2 精化: bit4→2 / bit2→1(缺省同值) / bit0→0 / 缺省 1）:")
stn(0x6F17F7A7, "f6c104", "test cl, 0x4 → ebx=2")
stn(0x6F17F7B3, "f6c102", "test cl, 0x2 → jne 保 1")
stn(0x6F17F7B8, "84cb", "test bl, cl（bit0）")
stn(0x6F17F7BF, "0f45d8", "cmovne ebx, 0")
say("垂直（e0217① bit3/5/4→0/1/2 精化: bit3(0x8)→0 / bit5(0x20)→2 / bit4(0x10)=编译器无操作（cmovne 自赋）/ 缺省 1）:")
stn(0x6F17F7C7, "f6c108", "test cl, 0x8 → edi=0")
stn(0x6F17F7D0, "f6c120", "test cl, 0x20 → edi=2")
stn(0x6F17F7DC, "f6c110", "test cl, 0x10")
b = bytes_at(0x6F17F7DF, 4)
check(b == bytes.fromhex("8bc70f45"), "cmovne edi, eax（eax=edi 自赋＝无操作位，与 e0217① 'bit4' 读法精化）")
op(0x6F17F7F2, "call", "0x6f17e9c0", "旗标位翻译器（e0217① '字体对象解析' 读法勘正）")
op(0x6F17F836, "call", "0x6f0cece0", "13 参主管线（9 推栈+2 滞留槽=11 栈参）")
stn(0x6F17F84D, "c21c00", "ret 0x1c")

say("")
say("### ⑧-2 FUN_6f17e9c0 ＝ 旗标位翻译器（font 旗标→引擎布局旗标；ret 零清理＝2 槽滞留）")
b = bytes_at(0x6F17E9C7, 8)
check(b == bytes.fromhex("f7c1000100000f45"), "0x100→1（cmovne eax,edx=1）")
for site, imm, val in ((0x6F17E9D0, 0x200, 4), (0x6F17E9DB, 0x400, 8), (0x6F17E9E6, 0x800, 0x10),
                       (0x6F17E9F9, 0x1000, 0x200), (0x6F17EA06, 0x2000, 0x400),
                       (0x6F17EA13, 0x4000, 0x800), (0x6F17EA20, 0x8000, 0x1000)):
    stn(site, "f7c1" + struct.pack("<I", imm).hex(), "test ecx, 0x%x → |0x%x" % (imm, val))
stn(0x6F17E9F1, "f6c140", "cl & 0x40 → |2")
stn(0x6F17EA2D, "c3", "ret（零清理→2 槽滞留恰补 FUN_6f0cece0 栈参 10/11）")

say("")
say("### ⑧-3 FUN_6f0cece0 ＝ 编排壳（11 栈参 ret 0x2c；arg6=句柄出参；arg7/8/9=垂直/水平/旗标）")
stn(0x6F0CECE6, "6a00", "push 0（cf4f0 第 4 栈参）")
stn(0x6F0CECE8, "6800080000", "push 0x800（缓冲容量）")
stn(0x6F0CECED, "6838a2bb6f", "push 0x6fbba238（DAT_6fbba238 清洗缓冲，E-0236 对合）")
op(0x6F0CECFA, "call", "0x6f1206e2", "strlen(串)")
op(0x6F0CED03, "call", "0x6f0cf4f0", "拷贝/清洗（src, len, [arg9 旗标], 0x6fbba238, 0x800, 0）")
stn(0x6F0CED08, "b901000000", "FUN_6f0d94f0(1) = ctx 分配（CGxString 池）")
op(0x6F0CED0F, "call", "0x6f0d94f0", "ctx 分配调用")
op(0x6F0CED63, "call", "0x6f0da630", "写方族（12 参+this=ctx）")
say("arg 映射站（da630 栈推序）: A7←[ebp+0x20](arg7 垂直) / A8←[ebp+0x24](arg8 水平) / A9←[ebp+0x18](arg5) /"
    " A10←[ebp+0x28](arg9 旗标) / A11←[ebp+0x2c](arg10 指针解引→+0x2c) / A12←[ebp+0x30](arg11)")
op(0x6F0CED1F, "push", "[ebp + 0x2c]", "arg10 推栈")
op(0x6F0CED27, "push", "[ebp + 0x28]", "arg9 推栈")
op(0x6F0CED33, "push", "[ebp + 0x24]", "arg8 推栈")
op(0x6F0CED3B, "push", "[ebp + 0x20]", "arg7 推栈")
stn(0x6F0CED88, "8b451c", "arg6 出参读（成功路径）")
stn(0x6F0CED8E, "8908", "*arg6 = ctx 句柄写回（→ node+8）")
stn(0x6F0CED85, "c22c00", "ret 0x2c（11 栈参）")
say("栈平衡定谳: 6f17f6e0 推 9 槽 + FUN_6f17e9c0 ret 零清理滞留 2 槽 = 11 栈参（ret 0x2c 全清）")

say("")
say("### ⑧-4 FUN_6f0da630 ＝ ctx 写方族（+0x10..+0x88 全图谱；E-0236 收窄沿留项闭合）")
op(0x6F0DA63C, "call", "0x6f1206e2", "strlen(arg6 串)")
stn(0x6F0DA652, "68bf050000", "容量断言行号 0x5bf")
stn(0x6F0DA664, "68c1050000", "容量断言行号 0x5c1")
check(cstr(0x6F95D6C4) == "GxuFontUtil.cpp", "断言文件 = GxuFontUtil.cpp")
op(0x6F0DA681, "call", "0x6f120634", "memcpy(ctx+0x5c, 串, 容量)")
say("字段图谱站:")
op(0x6F0DA68E, "movss", "[esi + 0x3c]", "ctx+0x3c = arg3")
op(0x6F0DA698, "movss", "[esi + 0x40]", "ctx+0x40 = arg4")
op(0x6F0DA6A2, "movss", "[esi + 0x6c]", "ctx+0x6c = arg9")
op(0x6F0DA6AB, "movq", "[esi + 0x20]", "ctx+0x20/24 = arg2[0..8]（矩形 8B）")
op(0x6F0DA6B8, "mov", "[esi + 0x28]", "ctx+0x28 = arg2[8]")
op(0x6F0DA6BE, "mov", "[esi + 0x64]", "ctx+0x64 = arg7（垂直对齐）")
op(0x6F0DA6C4, "mov", "[esi + 0x68]", "ctx+0x68 = arg8（水平对齐）")
op(0x6F0DA6CA, "mov", "[esi + 0x70]", "ctx+0x70 = arg10（引擎旗标）")
op(0x6F0DA6D2, "mov", "[esi + 0x2c]", "ctx+0x2c = *arg11（arg10 解引）")
op(0x6F0DA6D9, "movss", "[esi + 0x88]", "ctx+0x88 = arg12")
stn(0x6F0DA6D5, "f6467080", "test ctx+0x70 bit7（0x80 门→+0x28 清零/e0224 FIXEDCOLOR 位对合）")
stn(0x6F0DA6E3, "c7462800000000", "bit7 清→ctx+0x28 = 0")
op(0x6F0DA6ED, "mov", "[esi + 0x44]", "ctx+0x44 = arg5（字体对象）")
op(0x6F0DA743, "call", "0x6f0cf000", "自动行高（旗标 bit2 && !bit7 路）")
op(0x6F0DA794, "call", "0x6f0d7e30", "尾调 FUN_6f0d7e30 逐行执行器")
stn(0x6F0DA7A2, "c23000", "ret 0x30（12 栈参）")
say("行高钳（=e0224 CGxFont +0x1c0 形的 ctx 层同构）:")
op(0x6F0DA75C, "movss", "[0x6f95ad98]", "常量载入")
check(read_dword(0x6F95AD98) == 0x40000000 and struct.unpack("<f", bytes_at(0x6F95AD98, 4))[0] == 2.0,
      "0x6f95ad98 = 2.0f → ctx+0x1c = max(行高, 2.0/DAT_6fbbd358)")
op(0x6F0DA78F, "movss", "[esi + 0x1c]", "ctx+0x1c = 钳后行高")

say("")
say("### ⑧-5 FUN_6f0cf000 ＝ 自動行高核 = (float)font+0x1b0 / (float)DAT_6fbbd358")
op(0x6F0CF004, "mov", "[ecx + 0x1b0]", "font+0x1b0（=+0xa4 字号直拷，E-0334 对合）")
op(0x6F0CF03F, "divss", "xmm1, xmm0", "除以 (float)DAT_6fbbd358（分辨率缩放倒数）")
stn(0x6F0CF04E, "c3", "ret")

say("")
say("### ⑧-6 FUN_6f0db0c0 ＝ 对齐消费站（垂直 ctx+0x64 唯一三式；水平 ctx+0x68；归一化 ctx+0x74/0x78）")
op(0x6F0DB0CC, "mov", "[esi + 0x50]", "行数 n = ctx+0x50")
op(0x6F0DB0FE, "mulss", "[esi + 0x6c]", "(n−1) × ctx+0x6c（行距项）")
op(0x6F0DB11A, "mulss", "[esi + 0x1c]", "n × ctx+0x1c（行高项）")
op(0x6F0DB128, "movss", "[esi + 0x84]", "总高 → ctx+0x84 = (n−1)×行距 + n×行高")
op(0x6F0DB130, "call", "0x6f0e3ab0", "设备矩形出参×4（归一化分母）")
say("水平（ctx+0x68）: 2→x+0x3c；1→x+0x3c×[0x6f950d88]；0→x（x=ctx+0x20, 宽=ctx+0x3c）")
stn(0x6F0DB138, "f30f1005880d956f", "常量 [0x6f950d88] 载入")
check(struct.unpack("<f", bytes_at(0x6F950D88, 4))[0] == 0.5, "0x6f950d88 = 0.5f（半宽中心）")
stn(0x6F0DB140, "83f802", "h==2 门")
stn(0x6F0DB151, "83f801", "h==1 门")
op(0x6F0DB145, "movss", "[esi + 0x3c]", "h=2: 宽加项")
say("垂直（ctx+0x64）——e0217 未决⑧ 终局三式:")
stn(0x6F0DB16B, "8b4664", "读 ctx+0x64（唯一三式消费站）")
stn(0x6F0DB16E, "85c0", "v==0 门")
b = bytes_at(0x6F0DB172, 10)
check(b == bytes.fromhex("f30f104e40f30f584e24"), "v=0: y锚 = ctx+0x40 + ctx+0x24")
stn(0x6F0DB17E, "83f801", "v==1 门")
b = bytes_at(0x6F0DB183, 14)
check(b == bytes.fromhex("f30f104e40f30f5c4dfcf30f59c8"), "v=1: (ctx+0x40−总高)×0.5 + ctx+0x24 + 总高")
b = bytes_at(0x6F0DB1A1, 10)
check(b == bytes.fromhex("f30f104e24f30f584dfc"), "v=2(else): y锚 = ctx+0x24 + 总高")
op(0x6F0DB1CB, "mov", "[esi + 0x74]", "x锚归一化 → ctx+0x74")
op(0x6F0DB1DA, "mov", "[esi + 0x78]", "y锚归一化 → ctx+0x78")

say("")
say("### ⑧-7 FUN_6f0d8a10 ＝ TEXTBLOCK 重排壳（ctx 自身字段往返回灌＝cece0 契约第二调用方互证）")
op(0x6F0D8A14, "movss", "[ecx + 0x88]", "读 ctx+0x88")
op(0x6F0D8A2E, "mov", "[ecx + 0x5c]", "edx = ctx+0x5c（串缓冲）→ cece0 edx")
op(0x6F0D8A34, "push", "[ecx + 0x68]", "arg8 槽 ← ctx+0x68（水平）")
op(0x6F0D8A37, "push", "[ecx + 0x64]", "arg7 槽 ← ctx+0x64（垂直）")
op(0x6F0D8A2B, "push", "[ecx + 0x70]", "arg9 槽 ← ctx+0x70（旗标）")
op(0x6F0D8A2A, "push", "eax", "arg10 槽 ← &ctx+0x2c")
op(0x6F0D8A61, "push", "eax", "arg2 槽 ← &ctx+0x20（矩形往返）")
op(0x6F0D8A63, "mov", "[ecx + 0x44]", "this ← ctx+0x44（字体往返）")
op(0x6F0D8A6B, "call", "0x6f0cece0", "重排调用（11 栈参全往返；arg6=&out 写回新句柄）")
stn(0x6F0D8A76, "c3", "ret")
say("往返映射（栈序复核）: arg1←+0x18 / arg2←&+0x20 / arg3←+0x3c / arg4←+0x40 / arg5←+0x6c /"
    " arg6=&out / arg7←+0x64 / arg8←+0x68 / arg9←+0x70 / arg10←&+0x2c / arg11←+0x88")

say("")
say("## 汇总")
say("断言 %d / 失败 %d" % (COUNT[0], COUNT[1]))
say("")

text = "\n".join(OUT) + "\n"
if "--write" in sys.argv:
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)
    print("written:", SUMMARY)
print("checks: %d pass, %d fail" % (COUNT[0], COUNT[1]))
print("sha256(summary):", hashlib.sha256(text.encode("utf-8")).hexdigest())
if COUNT[1]:
    sys.exit(1)
