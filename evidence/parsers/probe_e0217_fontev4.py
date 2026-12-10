#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0217_fontev4.py — E-0217 增补（FONT-EV4）·五沿留②–⑤清账＋勘正候选裁决探针 v1（2026-12-10 字体线纯取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
五面（e0217.md 12-10 FONT-EV 增补尾「未决沿留②–⑤」＋e0334.md FONT-EV2 增补登记的勘正候选，本窗＝e0217 归属窗裁决）：
  ⑤ FUN_6f771f86 导入名＝IAT 静态可解：jmp [0x6f94e41c] thunk→未绑定 IAT 槽含 hint/name RVA→
    IMAGE_IMPORT_BY_NAME hint=1559 'ceil'，槽∈MSVCR120.dll FirstThunk [0x6f94e31c..0x6f94e494)；
    附 8e40 谓词槽 0x6f94e418＝hint 1718 'iswspace'（同 DLL 区间）。
  ④ [0x6fbbd35c]≠0 路径 FUN_6f0d76d0 基步语义：movss xmm1,[ecx+0x34] 在 CJK 分支前无条件装载；
    ≠0（CJK）→jne 跳过钳制段＝基步 node+0x34 原值无钳；==0（非 CJK）→min(wf, 无符号校正((float)uint(node+0x28)))
    （校正表 0x6f9517c0={0.0, 2^32}，[0]=0.0/[1]=4294967296.0 双精度位形钉值）；终值=ceil(基+kern×sc)+bonus
    （FUN_6f771f86=@0x6f0d7840 与 ⑤ 互锁）。caller xorps 0.0 依赖＝三调用站跳过路缺省：da870 0x6f0dad06 xmm1／
    db5c0 0x6f0db743 xmm3／db920 0x6f0dba47 xmm2（门前置 xorps，门不中保持 0.0）。
  ② cache#2(font+0x1c) 装载方族＋+0x28/+0x34 双度量写方定谳：FUN_6f0dbc80 全 .text 恰 2 E8 caller
    （0x6f0dd282∈FUN_6f0dd110 唯一活跃装载链；0x6f0db26d∈FUN_6f0db260=26B 薄壳 wrapper，零 E8 caller＋
    零 imm32 引用＝死码候选）；FUN_6f0d8e40 体内零 dd110/dbc80/9360 交互（真身=iswspace 词界扫描器，
    call [0x6f94e418] 三站）＝沿留②「8e40=装载方」前提勘误；记录 +0x28/+0x34 度量唯一写方=FUN_6f0d9360
    （单 caller dd110@0x6f0dd24f）；8090 带内 +0x28/+0x34 写站属 0x40B 纹理 cell 节点（GxuFontUtil.cpp:0x880
    分配，ctor 0x6f0d4500；+0x28=1 旗标 0x6f0d8173、+0x34/+0x38 计数对 0x6f0d815e..65、+0x3c=记录指针
    0x6f0d816b）＝非记录度量域——「栅格化带内写方」前提勘误；FUN_6f0d9060=UV 象限写站（读 cell+0x34/+0x3c
    →record+0x30，写 record+0x48 四 f32＋record+0x58=1）。
  ③ ctx+0x50 行数写方定谳：FUN_6f0d7e30 全体零 [reg+0x50] 写站（负扫描）；ctx+0x48=行列表容器
    {+0x4c 容量、+0x50 计数、+0x54 基址}——清零站=FUN_6f0dec10 [edi+8]=0 @0x6f0dec31（d7e30 入口 0x6f0d7e3d）；
    增量站=FUN_6f0dd4f0 [edi+4]=count+1 @0x6f0dd530（空行/行断直呼 0x6f0d7f6a＋字形行经发射体内部
    da870→dd4f0 @0x6f0da8b1）；消费=db0c0 读 [esi+0x50] @0x6f0db0cc→总高 [esi+0x84] @0x6f0db128。
  勘正候选裁决（e0217⑦②「+0x34 advance float」vs E-0334 事实⑦「+0x34 原宽 f32」）：
    FUN_6f0d9360 全 13 写站钉值：rec+0x34←out+0x14←(float)(int)[slot+0x40]×1/64（0x6f0e2c3b/0x6f0e2c53）；
    rec+0x28/+0x30←out+0x08←[slot+0x50]（bitmap.width，斜体位 font+0x1b8 mask 0x1→+2 0x6f0d942a）；rec+0x38←
    out+0x18←[slot+0x20]/64；rec+0x2c←out+0x0c←min(font+0xa4,[slot+0x4c])；rec+0x3c←out+0x10←[slot+0x54]；
    rec+0x40/+0x44←FUN_6f0e2a50 双出参。FT_Bitmap 块基=slot+0x4c（rows/width/pitch/buffer 四域次序+用途
    四重约束）；FUN_6f0e2a50 读 [slot+0x68]=bitmap_top＝FT_GlyphSlotRec 标准尾序第二锚（0x4c+0x18=bitmap_left
    0x64/+0x1c=bitmap_top 0x68）；metrics 带不可伸入 0x40 ⇒ slot+0x40=advance.x（26.6 像素）＝**+0x34 应读
    advance f32（像素），e0217⑦② 维持；E-0334「原宽 f32」标签勘误成立**（其公式本体与 emu 向量不受影响）。
边界规则同 probe_e0217_notdef_valign（CC 锚点函数界）；站断言=字节级钉值；双跑同 sha256。
用法：python -I probe_e0217_fontev4.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0217-fontev4.txt")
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


def find_callers(target):
    callers = []
    pos = T_RAW
    end = T_RAW + T_N
    while pos < end - 5:
        if data[pos] == 0xE8:
            rel = struct.unpack_from("<i", data, pos + 1)[0]
            site = T_VA + (pos - T_RAW)
            if site + 5 + rel == target:
                callers.append(site)
        pos += 1
    return callers


def imm32_refs(value):
    pat = struct.pack("<I", value)
    hits = []
    pos = T_RAW
    while True:
        i = data.find(pat, pos, T_RAW + T_N)
        if i < 0:
            break
        hits.append(T_VA + (i - T_RAW))
        pos = i + 1
    return hits


def disasm_one(va):
    ins = next(iter(MD.disasm(bytes_at(va, 16), va)), None)
    return None if ins is None else (ins.mnemonic, ins.op_str, bytes_at(va, ins.size).hex())


def at(va, want_hex, what):
    got = bytes_at(va, len(want_hex) // 2)
    check(got is not None and got.hex() == want_hex, "%s @%s = %s" % (what, hex(va), want_hex))


def ins_at(va, want, what):
    g = disasm_one(va)
    check(g is not None and (g[0] + " " + g[1]) == want, "%s @%s: %s" % (what, hex(va), want))


say("")
say("### 面⑤ FUN_6f771f86 导入名＝IAT 静态解析（沿留⑤销案）")
at(0x6f771f86, "ff251ce4946f", "thunk jmp [0x6f94e41c] 字节")
slot_file = struct.unpack_from("<I", data, off(0x6f94e41c))[0]
check(IMAGEBASE + slot_file == 0x6fb55970, "IAT 0x6f94e41c 文件态(未绑定)=name RVA 0x%08x" % slot_file)
nb = bytes_at(IMAGEBASE + slot_file, 32)
hint = struct.unpack_from("<H", nb, 0)[0]
nm = nb[2:nb.index(b"\0", 2)].decode("ascii", "replace")
check(hint == 1559 and nm == "ceil", "IMAGE_IMPORT_BY_NAME @0x6fb55970 = hint %d '%s'" % (hint, nm))
dd = e_lfanew + 24 + 96
imp_rva = struct.unpack_from("<I", data, dd + 8)[0]
imp_va = IMAGEBASE + imp_rva
dlls = []
d = 0
while d < 64:
    desc = bytes_at(imp_va + d * 20, 20)
    if not desc:
        break
    ilt_rva, _tds, _fwc, name_rva, ft_rva = struct.unpack("<IIIII", desc)
    if ilt_rva == 0 and ft_rva == 0 and name_rva == 0:
        break
    dll = bytes_at(IMAGEBASE + name_rva, 64).split(b"\0")[0].decode("ascii", "replace")
    dlls.append((dll, IMAGEBASE + ft_rva))
    d += 1
owner = [x for x in dlls if x[1] <= 0x6f94e41c < x[1] + 4 * 94 + 0x400]
msvc = [x for x in dlls if x[0] == "MSVCR120.dll"]
check(bool(msvc), "import directory 含 MSVCR120.dll 描述符")
msvc_ft = msvc[0][1]
moff = off(msvc_ft)
n = 0
while struct.unpack_from("<I", data, moff + 4 * n)[0] != 0:
    n += 1
check(msvc_ft <= 0x6f94e41c < msvc_ft + 4 * n,
      "IAT 0x6f94e41c ∈ MSVCR120.dll FirstThunk [0x%x..0x%x) (%d thunks)" % (msvc_ft, msvc_ft + 4 * n, n))
slot2 = struct.unpack_from("<I", data, off(0x6f94e418))[0]
nb2 = bytes_at(IMAGEBASE + slot2, 32)
hint2 = struct.unpack_from("<H", nb2, 0)[0]
nm2 = nb2[2:nb2.index(b"\0", 2)].decode("ascii", "replace")
check(hint2 == 1718 and nm2 == "iswspace", "IAT 0x6f94e418 = hint %d '%s'（8e40 词界谓词）" % (hint2, nm2))
check(msvc_ft <= 0x6f94e418 < msvc_ft + 4 * n, "IAT 0x6f94e418 ∈ 同一 MSVCR120 区间")
say("沿留⑤销案：FUN_6f771f86 = MSVCR120!ceil 导入 thunk（IAT 未绑定态静态可解，非运行期专属）")
say("互锁：76d0 终值=ceil(基+kern×sc)+bonus 与 E-0334 D 节公式对合；e0217⑦附定谳「CRT 收尾」定名")

say("")
say("### 面④ [0x6fbbd35c]≠0 路径 76d0 基步语义（沿留④销案）")
e76 = func_end(0x6f0d76d0)
check(e76 == 0x6f0d786a, "FUN_6f0d76d0 体界 [0x6f0d76d0, 0x%x) len=%d" % (e76, e76 - 0x6f0d76d0))
at(0x6f0d76d0, "558bec83ec18", "序言")
at(0x6f0d7704, "f6471802", "cache#1 命中门 node+0x18 bit1")
at(0x6f0d770a, "d9471c", "命中值 fld [node+0x1c]")
at(0x6f0d77ae, "833d5cd3bb6f00", "cmp [0x6fbbd35c], 0（CJK 旗标分支）")
at(0x6f0d77b5, "f30f104934", "基步装载 movss xmm1,[ecx+0x34]＝分支前无条件")
at(0x6f0d77ba, "7523", "jne 0x6f0d77df：CJK≠0 路跳过钳制段＝基步=node+0x34 原值无钳")
at(0x6f0d77bc, "8b4128", "非 CJK：mov eax,[ecx+0x28]（取整宽 int）")
at(0x6f0d77bf, "660f6ec0", "movd xmm0, eax")
at(0x6f0d77c3, "f30fe6c0", "cvtdq2pd")
at(0x6f0d77c7, "c1e81f", "shr eax, 0x1f（符号位选校正表项）")
at(0x6f0d77ca, "f20f5804c5c017956f", "addsd xmm0,[eax*8+0x6f9517c0]（无符号校正）")
at(0x6f0d77d3, "660f5ac0", "cvtpd2ps")
at(0x6f0d77d7, "0f2fc8", "comiss xmm1, xmm0（wf vs (float)uint(wi)）")
at(0x6f0d77da, "7603", "jbe：wf<=wi 保持 xmm1")
at(0x6f0d77dc, "0f28c8", "movaps xmm1, xmm0＝min 取 wi")
o0 = struct.unpack_from("<d", data, off(0x6f9517c0))[0]
o1 = struct.unpack_from("<d", data, off(0x6f9517c8))[0]
check(o0 == 0.0, "校正表 [0x6f9517c0] = 0.0 (double)")
check(o1 == 4294967296.0, "校正表 [0x6f9517c8] = 2^32 (double, bits %s)" % bytes_at(0x6f9517c8, 8).hex())
at(0x6f0d7772, "8b4140", "cache#2 掩码 = [font+0x40]")
at(0x6f0d7775, "83f8ff", "cmp eax, -1（空表门）")
at(0x6f0d7778, "7432", "je 0x6f0d77ac")
at(0x6f0d77ac, "33c9", "xor ecx, ecx＝cache#2 未命中→节点 NULL")
at(0x6f0d777f, "8b4138", "cache#2 表基 = [font+0x38]")
at(0x6f0d7790, "3931", "链键 cmp [ecx], esi（node+0 == arg1）")
at(0x6f0d77e9, "f30f5980c4010000", "kern × [font+0x1c4]（sc）")
at(0x6f0d77f1, "f30f58c1", "addss xmm0, xmm1（kern_px+基）")
at(0x6f0d7840, "e841a76900", "call 0x6f771f86（=ceil，与面⑤互锁）")
at(0x6f0d784e, "d84508", "fadd [ebp+8]（+bonus）")
at(0x6f0d785c, "f30f11471c", "node+0x1c = 终值")
say("④ 定谳：CJK（[0x6fbbd35c]≠0）基步＝record+0x34 原值（不与 +0x28 取小）；非 CJK＝min(wf, (float)uint(wi))")
say("（与 E-0334 D 节 W(p) 形逐位对合；「caller xorps 0.0 依赖」见面 F 三站）")

say("")
say("### 面 F caller xorps 0.0 依赖＝三调用站跳过路缺省")
ins_at(0x6f0dad06, "xorps xmm1, xmm1", "da870 站门前置 xorps xmm1")
at(0x6f0dad0b, "7422", "da870 门不中 je 0x6f0dad2f（xmm1 保持 0.0）")
ins_at(0x6f0db743, "xorps xmm3, xmm3", "db5c0 站门前置 xorps xmm3")
at(0x6f0db748, "742b", "db5c0 门不中 je 0x6f0db775（xmm3 保持 0.0）")
ins_at(0x6f0dba47, "xorps xmm2, xmm2", "db920 站门前置 xorps xmm2")
at(0x6f0dba4c, "741f", "db920 门不中 je 0x6f0dba6d（xmm2 保持 0.0）")
at(0x6f0dba6d, "833d5cd3bb6f00", "db920 CJK 旗标分支（同 76d0 形）")
say("沿留④括注定谳：跳过路步进缺省=caller 侧 xorps 初始化（三站同形），非 76d0 体内分支")

say("")
say("### 面② cache#2 装载方族＋+0x28/+0x34 双度量写方定谳（沿留②销案）")
cs = find_callers(0x6f0dbc80)
check(cs == [0x6f0db26d, 0x6f0dd282], "FUN_6f0dbc80（cache#2 插入体）E8 caller 全谱恰 2 站 %s" % [hex(c) for c in cs])
ed2 = func_end(0x6f0db260)
check(ed2 == 0x6f0db27a, "FUN_6f0db260 体界 [0x6f0db260, 0x%x) len=%d（26B 薄壳）" % (ed2, ed2 - 0x6f0db260))
at(0x6f0db26d, "e80e0a0000", "db260 → call 0x6f0dbc80")
at(0x6f0db272, "893e", "db260 尾 [esi] = edi")
check(find_callers(0x6f0db260) == [], "FUN_6f0db260 零 E8 caller")
check(imm32_refs(0x6f0db260) == [], "FUN_6f0db260 零 imm32 引用（死码候选）")
cdd = find_callers(0x6f0dd110)
check(len(cdd) == 4, "FUN_6f0dd110 E8 caller 数 = %d（站集 %s）" % (len(cdd), [hex(c) for c in cdd]))
check(0x6f0dd24f in find_callers(0x6f0d9360), "FUN_6f0d9360 唯一 caller = 0x6f0dd24f∈dd110")
c8e = find_callers(0x6f0d8e40)
check(c8e == [0x6f0d6e88], "FUN_6f0d8e40 E8 caller = 0x6f0d6e88∈FUN_6f0d6e10（断行体）")
e8e = func_end(0x6f0d8e40)
check(e8e == 0x6f0d901c, "FUN_6f0d8e40 体界 [0x6f0d8e40, 0x%x) len=%d" % (e8e, e8e - 0x6f0d8e40))
bad8e = []
pos, va = off(0x6f0d8e40), 0x6f0d8e40
endpos = off(e8e)
while pos < endpos:
    ins = next(iter(MD.disasm(data[pos:pos + 16], va)), None)
    if ins is None:
        pos += 1
        va += 1
        continue
    if ins.mnemonic == "call" and ins.op_str in ("0x6f0dd110", "0x6f0dbc80", "0x6f0d9360"):
        bad8e.append(hex(ins.address))
    pos += ins.size
    va += ins.size
check(bad8e == [], "8e40 体零 dd110/dbc80/9360 调用（装载方前提勘误）%s" % bad8e)
at(0x6f0d8ed2, "ff1518e4946f", "8e40 谓词 call [0x6f94e418]=iswspace 站①")
at(0x6f0d8efc, "ff1518e4946f", "8e40 iswspace 站②")
at(0x6f0d8f30, "ffd7", "8e40 iswspace 站③（间接 call edi）")
c80 = find_callers(0x6f0d8090)
check(c80 == [0x6f0d6849, 0x6f0dd31a], "FUN_6f0d8090（纹理 cell 分配体）E8 caller = d6820+dd110 %s" % [hex(c) for c in c80])
at(0x6f0d80e4, "e83f850400", "8090 Storm 分配 call 0x6f120628（0x40B cell）")
at(0x6f0d80ef, "e80cc4ffff", "8090 cell ctor call 0x6f0d4500")
at(0x6f0d8173, "c7432801000000", "cell+0x28 = 1（旗标）")
at(0x6f0d815e, "894338", "cell+0x38 = eax−1（计数对①）")
at(0x6f0d8165, "894334", "cell+0x34 = eax−width+1（计数对②）")
at(0x6f0d816b, "89433c", "cell+0x3c = [ebp+8]＝记录指针")
at(0x6f0d8168, "8b4508", "8090 arg1 = [ebp+8]（记录）读入")
at(0x6f0d9163, "f30f7f4348", "9060 UV 象限 movdqu [record+0x48]（16B 四 f32）")
at(0x6f0d916e, "c7405801000000", "9060 record+0x58 = 1（纹理就绪旗标）")
at(0x6f0d90b9, "8b5f3c", "9060 读 cell+0x3c（记录指针）")
at(0x6f0d90d9, "8b4330", "9060 读 record+0x30（宽+斜体）")
say("② 定谳：装载方族＝{dd110（活跃）, db260（死码候选）}；8e40＝iswspace 词界扫描器非装载方；")
say("     记录 +0x28/+0x34 度量唯一写方=9360；8090 带 +0x28/+0x34 写站属 0x40B cell 节点（时戳/旗标/记录指针）")
say("     「栅格化带内写方」前提勘误；新扩记录域：+0x48 UV 象限 16B（9060）、+0x58 纹理就绪旗标")

say("")
say("### 面③ ctx+0x50 行数写方定谳（沿留③销案）")
e7e = func_end(0x6f0d7e30)
check(e7e == 0x6f0d808c, "FUN_6f0d7e30 体界 [0x6f0d7e30, 0x%x) len=%d" % (e7e, e7e - 0x6f0d7e30))
w50 = []
pos, va = off(0x6f0d7e30), 0x6f0d7e30
endpos = off(e7e)
while pos < endpos:
    ins = next(iter(MD.disasm(data[pos:pos + 16], va)), None)
    if ins is None:
        pos += 1
        va += 1
        continue
    if "+ 0x50]" in ins.op_str and ins.mnemonic in ("mov", "add", "inc", "or", "and", "sub"):
        w50.append((hex(ins.address), ins.mnemonic + " " + ins.op_str))
    pos += ins.size
    va += ins.size
check(w50 == [], "d7e30 全体零 [reg+0x50] 写站（负扫描）%s" % w50)
at(0x6f0d7e3a, "8d4f48", "d7e30 入口 lea ecx,[edi+0x48]（行列表容器）")
at(0x6f0d7e3d, "e8ce6d0000", "d7e30 入口 call 0x6f0dec10（容器清）")
at(0x6f0d7f6a, "e881550000", "行断支 call 0x6f0dd4f0（压入）")
edc = func_end(0x6f0dec10)
check(edc == 0x6f0dec3b, "FUN_6f0dec10 体界 [0x6f0dec10, 0x%x) len=%d" % (edc, edc - 0x6f0dec10))
at(0x6f0dec31, "c7470800000000", "dec10 [edi+8]=0＝ctx+0x50 计数清零站")
at(0x6f0dec20, "8b4f0c", "dec10 基址 = [edi+0xc]＝ctx+0x54")
ed4 = func_end(0x6f0dd4f0)
check(ed4 == 0x6f0dd53d, "FUN_6f0dd4f0 体界 [0x6f0dd4f0, 0x%x) len=%d" % (ed4, ed4 - 0x6f0dd4f0))
at(0x6f0dd4f1, "8b7108", "dd4f0 计数 = [ecx+8]＝ctx+0x50")
at(0x6f0dd4f9, "3b37", "dd4f0 容量门 cmp esi,[edi]＝[ctx+0x4c]")
at(0x6f0dd527, "8b4708", "dd4f0 基址 = [edi+8]＝ctx+0x54")
at(0x6f0dd530, "894704", "dd4f0 [edi+4]=count+1＝ctx+0x50 增量站")
at(0x6f0dd533, "e828ffffff", "dd4f0 行记录构造 call 0x6f0dd460")
check(0x6f0da8b1 in [c for c in find_callers(0x6f0dd4f0)], "da870→dd4f0 站 0x6f0da8b1（字形行压入）")
at(0x6f0da8b1, "e83a2c0000", "da870 call dd4f0 字节")
at(0x6f0db0cc, "8b5650", "db0c0 消费 n = [esi+0x50]")
at(0x6f0db128, "f30f118e84000000", "db0c0 总高 [esi+0x84] = (n−1)×+0x6c + n×+0x1c")
say("③ 定谳：ctx+0x50＝行列表容器计数字段（容器@ctx+0x48：+0x4c 容量/+0x50 计数/+0x54 基址）；")
say("     写方=dec10 清零＋dd4f0 逐行压入增计数（空行/行断直呼＋字形行经 da870 内部）；d7e30 本体零直写")
say("     语义：每行恰一记录（字形行经发射体、空行经行断支）⇒ n=行数，总高=(n−1)×行距+n×行高自洽")

say("")
say("### 面C 勘正候选裁决：rec+0x34 字节级归属（e0217⑦② vs E-0334 事实⑦）")
e93 = func_end(0x6f0d9360)
check(e93 == 0x6f0d947e, "FUN_6f0d9360 体界 [0x6f0d9360, 0x%x) len=%d" % (e93, e93 - 0x6f0d9360))
at(0x6f0d9360, "558bec6aff", "序言+SEH push -1")
at(0x6f0d938a, "8b97a8000000", "请求尺寸源 = [font+0xa8]")
at(0x6f0d9395, "e896a96e00", "call 0x6f7c3d30（FT_Request_Size 形）")
at(0x6f0d93aa, "8b97a4000000", "edx = [font+0xa4]（行钳上限）")
at(0x6f0d93b3, "d1e8", "斜体位引出 shr eax,1")
at(0x6f0d93b5, "f7d0", "not eax")
at(0x6f0d93be, "83e001", "and eax, 1＝斜体派生 0/1（[font+0x1b8] 位0 取反位）")
at(0x6f0d93c6, "ffb7b4010000", "push [font+0x1b4]")
at(0x6f0d93cd, "e83e970000", "call 0x6f0e2b10（字形装载核）")
at(0x6f0d941a, "895e18", "rec+0x18 = char")
at(0x6f0d941d, "c7462401000000", "rec+0x24 = 1（有效）")
at(0x6f0d9424, "894628", "rec+0x28 = out+0x08（取整宽 int）")
at(0x6f0d9427, "894630", "rec+0x30 = out+0x08（初值同源）")
at(0x6f0d942a, "f687b801000001", "斜体位 test byte [font+0x1b8], 1（mask 0x1＝bit0）")
at(0x6f0d9433, "83c002", "斜体→宽 +2")
at(0x6f0d9436, "894630", "rec+0x30 = 宽+2 重写站")
at(0x6f0d9441, "89462c", "rec+0x2c = out+0x0c（rows min(px_a4, bitmap.rows)）")
at(0x6f0d9447, "89463c", "rec+0x3c = out+0x10（pitch）")
at(0x6f0d944d, "894640", "rec+0x40 = out+0x1c（a50 出参①）")
at(0x6f0d9453, "f30f114634", "rec+0x34 = out+0x14（争议域写站）")
at(0x6f0d945d, "894644", "rec+0x44 = out+0x20（a50 出参②）")
at(0x6f0d9465, "f30f114638", "rec+0x38 = out+0x18（第二 f32）")
at(0x6f0d940e, "89461c", "rec+0x1c = out+0x00（位图缓冲指针）")
at(0x6f0d9414, "894620", "rec+0x20 = out+0x04（rows×pitch 尺寸）")
say("")
say("### 面C2 FUN_6f0e2b10 出参图谱（slot 域→out 域映射）")
ee2 = func_end(0x6f0e2b10)
check(ee2 == 0x6f0e2c99, "FUN_6f0e2b10 体界 [0x6f0e2b10, 0x%x) len=%d" % (ee2, ee2 - 0x6f0e2b10))
at(0x6f0e2b40, "c70700000000", "out 预清 [edi]=0")
at(0x6f0e2b6a, "8b4354", "slot = [font+0x54]")
at(0x6f0e2b77, "8b704c", "esi = [slot+0x4c]（bitmap.rows）")
at(0x6f0e2b81, "8b5850", "ebx = [slot+0x50]（bitmap.width）")
at(0x6f0e2b84, "8b4054", "eax = [slot+0x54]（bitmap.pitch）")
at(0x6f0e2b7c, "8b7858", "edi_t = [slot+0x58]（bitmap.buffer 指针）")
at(0x6f0e2b87, "0f42d1", "cmovb：rows = min(font+0xa4, bitmap.rows)")
at(0x6f0e2b8a, "0faff0", "imul esi, eax＝size = rows×pitch")
at(0x6f0e2c0f, "897704", "out+0x04 = size")
at(0x6f0e2c15, "894710", "out+0x10 = pitch")
at(0x6f0e2c18, "890f", "out+0x00 = 分配缓冲（memcpy 目标）")
at(0x6f0e2c1a, "895f08", "out+0x08 = width（→rec+0x28/+0x30）")
at(0x6f0e2c1d, "89570c", "out+0x0c = rows")
at(0x6f0e2c20, "8b4654", "slot 重载 = [font+0x54]")
at(0x6f0e2c23, "660f6e4020", "movd xmm0,[slot+0x20]（metrics 带内 f32 源①）")
at(0x6f0e2c2b, "f30f590528d7956f", "mulss ×[0x6f95d728]（1/64＝0x3c800000）")
at(0x6f0e2c33, "f30f114718", "out+0x18 = [slot+0x20]/64")
at(0x6f0e2c3b, "660f6e4040", "movd xmm0,[slot+0x40]（26.6 度量源＝争议域源头）")
at(0x6f0e2c53, "f30f114714", "out+0x14 = [slot+0x40]/64（→rec+0x34）")
at(0x6f0e2c7a, "e8d1fdffff", "call 0x6f0e2a50（仅真位图路；[ebp-8]==0 门）")
at(0x6f0e2c82, "89471c", "out+0x1c = a50 出参①")
at(0x6f0e2c88, "894720", "out+0x20 = a50 出参②")
say("")
say("### 面C3 slot 尾序双锚（FT_Bitmap 基址＋bitmap_top）")
ea5 = func_end(0x6f0e2a50)
check(ea5 == 0x6f0e2aba, "FUN_6f0e2a50 体界 [0x6f0e2a50, 0x%x) len=%d" % (ea5, ea5 - 0x6f0e2a50))
at(0x6f0e2a6a, "8b4154", "a50 slot = [face+0x54]（与 e2b10 同源）")
at(0x6f0e2a70, "8b4868", "a50 读 [slot+0x68]＝bitmap_top（FT 标准尾序锚②）")
at(0x6f0e2a62, "3bde", "a50 高门 cmp ebx, esi")
inv64 = struct.unpack_from("<I", data, off(0x6f95d728))[0]
check(inv64 == 0x3C800000, "1/64 常量 [0x6f95d728] = 0x3c800000 (0.015625)")
say("")
say("### 面C4 裁决登记")
say("① rec+0x34 ← out+0x14 ← (float)(int)[slot+0x40] × 1/64：源=FT slot 26.6 整型域，非位图整宽")
say("② slot+0x50＝FT_Bitmap.width（bitmap 基址=slot+0x4c：rows/width/pitch/buffer 次序×用途四重约束——")
say("   rows=min 钳/pitch×rows=size/buffer=memcpy 源/width→rec+0x28 取整宽）")
say("③ slot+0x68＝bitmap_top（a50 读，0x4c+0x18 布局自洽：bitmap_left=0x64/bitmap_top=0x68）＝标准尾序第二锚")
say("④ metrics 带（≤slot+0x37）不可伸入 0x40（位图块 0x4c 结构性互斥）⇒ slot+0x40=advance.x（标准尾序：")
say("   advance.x 0x40/advance.y 0x44/format 0x48/bitmap 0x4c）")
say("⑤ 裁决：rec+0x34＝advance f32（像素，26.6/64）——e0217⑦②「advance float」维持；")
say("   E-0334 事实⑦「+0x34＝原宽 f32」标签勘误成立（其公式本体 W=min/CJK w=+0x34 与 77+8 emu 向量")
say("   不受影响——向量钉偏移与算术；合成度量表 +0x34 值系分析师模型值不裁决语义）；")
say("   E-0334 C12 落码契约「(取整宽, 原宽)」读法应更正「(取整宽, advance)」＝归 E-0334 归属窗登记")
say("⑥ 附：E-0334「+0x1b8 位 1」应读 bit0（mask 0x1，站 0x6f0d942a 钉值）——标签级勘误随本节登记")

say("")
say("### 面B 76d0/7870 消费面补钉（rec+0x34 双消费方复核）")
at(0x6f0d7955, "f30f104134", "7870 A_px 源 = cache#2[A].+0x34（与 76d0 同域）")
at(0x6f0d795a, "f30f5980c4010000", "7870 × [font+0x1c4]（sc；eax=[ebp-4]=入口 ecx=font）")
at(0x6f0d7962, "e879996900", "7870 call 0x6f7712e0（float→int 截断核）")
at(0x6f0d796c, "8b9ab0010000", "7870 cap = [font+0x1b0]")
at(0x6f0db789, "f30f104034", "db5c0 CJK 支 w = [*(node+0x3c)+0x34]（字形条目指针解引）")
at(0x6f0db782, "8b433c", "db5c0 条目指针 = [node+0x3c]（槽池对象→记录）")
at(0x6f0db790, "8b4028", "db5c0 非 CJK 支 wi = [*(node+0x3c)+0x28]")
say("新结构面：dd110 返回＝字形槽池对象（cache#3 节点）{+0 char、+0x2c 槽号、+0x30 …、+0x3c=记录指针}；")
say("cache#2 节点＝0x5c 记录本体（dd110 直插）；公式之「e」（GLYPHBITMAPDATA）＝*(槽池对象+0x3c)＝记录")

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
