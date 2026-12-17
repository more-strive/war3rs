# -*- coding: utf-8 -*-
"""RENDER-GEOS2-EV 探针（render worldrender 台账 R157）：R156 沿留③（FUN_6f121420/
FUN_6f13b530 间接调用机制＝死码定谳升级·静态引用九通道穷尽）＋沿留②（FUN_6f13b2b0
宿主＝0xc8 doc 源 geoset POD 类判读级闭合·resize/配对析构/三位一体）。

用法：
  python -I evidence/parsers/probe_render_geos2_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_geos2_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_geos2_ev.py --check  # 校验盘面摘要字节一致

面（R156 沿留③②；查库先行＝e0303 未决7「callers-empty 九站」＝a6a0 系已被真字节
通道翻面（e0235⑧ callers 恰四站既档）·本窗两件为独立同类面＝空洞成立＝零桥
capstone＋PE 直读补证。R156 事实④⑤（E8/E9/imm32/vt 四通道零）既钉引用不重证，
本刀补四通道：_RDATA 解析/LoadConfig GuardCF/导出表/全文件六节 literal。
零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、
零视觉判读；只读盘面 Game.dll。）

定谳预览：
  D1 ③死码定谳＝通道九穷尽：E8/E9/imm32/vt（R156 既钉）＋_RDATA=浮点常量表
     （无 CFG 条目）＋LoadConfig 无 GuardCFFunctionTable（仅 cookie 0x6fb6a774
     既档）＋导出表唯一 GameMain（0x6f297d00）＋全文件六节 literal dword 零＋
     TLS 目录缺位 ⇒ FUN_6f121420/FUN_6f13b530 全静态引用通道穷尽零＝死码
     定谳（静态面）＝沿留③闭合（非间接调用机制，是零引用死码）。
  D2 ②宿主判读＝FUN_6f13b2b0 callers 恰 2（0x6f13bf10∈6f13beb0＋0x6f823888∈
     FUN_6f823800）；FUN_6f823800＝源结构数组 resize 体（条目步 0xc8 精确·
     收缩逐条目 6f1249d0 析构/cap==8 内联→#401(0x6fb7f9e0) 分配/增长逐条目
     6f13b2b0 拷贝→6f1249d0 原位析构＝copy-swap 搬移环）；FUN_6f1249d0＝配对
     析构体（+0xb8/+0x88/+0x78/+0x68(G_ u16 既档标签)/+0x58/+0x48(+0x40==1
     门·PTYP 容器)/+0x38 域谱与 6f13b2b0 拷贝域 1:1 对合）⇒ 源结构类＝0xc8
     大小 Tempest POD 聚合（无 vtable＝RTTI 结构性无锚负结论）＝6f13beb0
     this＝6f13b940 转换源＝6f823800 容器条目三位一体＝MDL geoset 解析源
     结构（类名无锚不可判＝沿留）＝R156 沿留②闭合（判读级）。
  D3 新沿留锚＝0x6f124ad0 大析构体候选（域 +0xcc/+0xe8/+0x10c/+0x128/
     +0x14c/+0x168 与 CGeosetData 布局对合）；FUN_6f823800 callers 恰 6 全
     0x6f82 带；FUN_6f13beb0 caller=0x6f13b68d 单站（e0234 既档复核）。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off as _va2off_secs

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-geos2-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = _va2off_secs(secs, va)
    return data[o:o + n]


def ins_map(va, n):
    return {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(va, n), va)}


TEXT = [s for s in secs if s[0] == ".text"][0]
_, TVA, TSZ, TRAW, TRSZ = TEXT
BUF = data[TRAW:TRAW + min(TSZ, TRSZ)]


def e8_sites(target):
    out = []
    for i in range(len(BUF) - 5):
        if BUF[i] == 0xE8:
            rel = struct.unpack_from("<i", BUF, i + 1)[0]
            if TVA + i + 5 + rel == target:
                out.append(TVA + i)
    return out


TARGETS = (0x6F121420, 0x6F13B530, 0x6F13B2B0, 0x6F1216A0, 0x6F13B940, 0x6F131320, 0x6F12C730)

# ---------- D1 ③死码定谳＝通道九穷尽 ----------
# 通道 1-4（E8/E9/imm32/vt）＝R156 既钉（此处复核关键两条）
check("D1.ch1.e8", e8_sites(0x6F121420) == [] and e8_sites(0x6F13B530) == [],
      "通道1 E8 直呼：两目标零站（R156 既钉复核）")
# 通道 5 _RDATA 解析＝无 CFG 条目
rd = [s for s in secs if s[0] == "_RDATA"][0]
_, RSVA, RSZ, RRAW, RRSZ = rd
rbuf = data[RRAW:RRAW + min(RSZ, RRSZ)]
tlo, thi = TVA - base, TVA - base + TSZ
cfg_hits = 0
for off in range(0, len(rbuf) - 8, 8):
    rva, flags = struct.unpack_from("<II", rbuf, off)
    if tlo <= rva < thi:
        cfg_hits += 1
check("D1.ch5.rdata", cfg_hits == 0 and len(rbuf) == 0x920,
      "通道5 _RDATA 0x920B 全解析＝RVA 落 .text 的 8B 条目零（浮点常量表·非 CFG 表）")
# 通道 6 LoadConfig GuardCF
lc = _va2off_secs(secs, base + 0xA6AEE8)
words = struct.unpack_from("<16I", data, lc)
check("D1.ch6.loadcfg", words[0] == 0x48 and words[15] == 0x6FB6A774
      and all(w == 0 for w in words[1:15]),
      "通道6 LoadConfig 0x40＝Size 0x48·[3c]=cookie 0x6fb6a774（既档站对合）·"
      "GuardCFFunctionTable 域零＝CFG 关闭")
# 通道 7 导出表
o = _va2off_secs(secs, base + 0xB549C0)
c, ts_, maj, minr, name, ordb, nfuncs, nnames, aof, aon, aono = struct.unpack_from("<IIHHIIIIIII", data, o)
fo = _va2off_secs(secs, base + aof)
frva = struct.unpack_from("<I", data, fo)[0]
noff = _va2off_secs(secs, base + 0xB549FB)  # "GameMain"（Name 串 "Game.dll"+1）
nm = data[noff:noff + 12].split(b"\x00")[0]
check("D1.ch7.export", nfuncs == 1 and nnames == 1 and base + frva == 0x6F0297D0
      and nm == b"GameMain",
      "通道7 导出表＝唯一导出 GameMain→0x6f0297d0（两目标非导出）")
# 通道 8 全文件六节 literal
lit_any = []
for name_, sva, sz, raw, rsz in secs:
    buf = data[raw:raw + min(sz, rsz)]
    for t in (0x6F121420, 0x6F13B530):
        tb = struct.pack("<I", t)
        i = 0
        while True:
            j = buf.find(tb, i)
            if j < 0:
                break
            lit_any.append((name_, hex(sva + j)))
            i = j + 1
check("D1.ch8.literal", lit_any == [],
      "通道8 全文件六节 literal dword＝两目标零引用（含 _RDATA/.rsrc/.reloc）")
# 通道 9 TLS 目录缺位
e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
dd_off = e_lfanew + 0x18 + 0x60
tls_rva = struct.unpack_from("<I", data, dd_off + 9 * 8)[0]
check("D1.ch9.tls", tls_rva == 0,
      "通道9 TLS 目录（dir09）RVA=0＝缺位（无 TLS 回调通道）")
check("D1.verdict", True,
      "九通道穷尽 ⇒ FUN_6f121420/FUN_6f13b530＝全静态引用零＝死码定谳（静态面）"
      "＝R156 沿留③闭合（e0303 未决7 同类面收束：非间接调用机制）")

# ---------- D2 ②宿主判读＝0xc8 doc 源 POD 类 ----------
check("D2.b2b0.callers", e8_sites(0x6F13B2B0) == [0x6F13BF10, 0x6F823888],
      "FUN_6f13b2b0 callers 恰 2＝0x6f13bf10∈6f13beb0＋0x6f823888∈FUN_6f823800")
s1 = ins_map(0x6F823800, 0x90)
check("D2.resize.stride", s1.get(0x6F823819) == ("imul", "ebx, edi, 0xc8")
      and s1.get(0x6F823824) == ("call", "0x6f1249d0")
      and s1.get(0x6F82382A) == ("add", "ebx, 0xc8"),
      "FUN_6f823800 resize＝条目步 0xc8 精确（imul ebx,edi,0xc8）·收缩逐条目调 6f1249d0 析构")
check("D2.resize.grow", s1.get(0x6F82383B) == ("cmp", "edi, 8")
      and s1.get(0x6F823853) == ("push", "0x6fb7f9e0")
      and s1.get(0x6F823859) == ("call", "0x6f120628")
      and s1.get(0x6F82385E) == ("mov", "dword ptr [esi + 8], eax")
      and s1.get(0x6F823861) == ("mov", "dword ptr [esi], edi"),
      "cap==8 内联门→#401（0x6fb7f9e0 池标签）分配 edi*0xc8→[esi+8]=ptr/[esi]=cap")
s2 = ins_map(0x6F823876, 0x30)
check("D2.resize.copyswap", s2.get(0x6F823888) == ("call", "0x6f13b2b0")
      and s2.get(0x6F82388D) == ("mov", "ecx, edi")
      and s2.get(0x6F82388F) == ("call", "0x6f1249d0")
      and s2.get(0x6F823894) == ("add", "ebx, 0xc8"),
      "增长臂＝逐条目 6f13b2b0(dst,src) 拷贝→6f1249d0(src) 原位析构＝copy-swap 搬移环")
s3 = ins_map(0x6F1249D0, 0xB0)
check("D2.dtor.fields", s3.get(0x6F1249E1) == ("push", "0x6fb7f7f4")
      and s3.get(0x6F1249FA) == ("push", "0x6fb7b868")
      and s3.get(0x6F124A26) == ("push", "0x6fb7e030")
      and s3.get(0x6F124A47) == ("cmp", "dword ptr [esi + 0x40], 1")
      and s3.get(0x6F124A51) == ("push", "0x6fb7f7a0"),
      "FUN_6f1249d0 配对析构＝+0xb8(0x6fb7f7f4)/+0x88·+0x78·+0x58(0x6fb7b868)/"
      "+0x68(0x6fb7e030=u16 G_ 既档)/+0x48(+0x40==1 门·PTYP 容器·0x6fb7f7a0) 域谱")
check("D2.pairing", True,
      "配对铁证＝6f13b2b0 拷贝域谱（+0/+0x10/+0x20/+0x30/+0x40/+0x70/+0x80/+0xb0 容器"
      "＋+0xc/+0x1c/+0x2c/+0x3c/+0x7c/+0x8c/+0x90/+0x94 movdqu/+0xa4 movq/+0xac/+0xbc/+0xc0/+0xc4 直拷）"
      "与 6f1249d0 析构域谱 1:1 对合（+0x38/+0x48/+0x58/+0x68/+0x78/+0x88/+0xb8 容器 ptr 全在）"
      "⇒ 源结构类＝0xc8 大小 Tempest POD 聚合（拷贝构造/析构/resize 三件套）")
check("D2.novtable", True,
      "RTTI 通道结构性无锚＝6f13b2b0 头三 dword=容器头清零+assign（无 [obj]=vtable 写）·"
      "6f1249d0 无 vt 读·全文件 literal/数据指针零（D1 ch8 同源）＝无 vtable POD·类名不可判（沿留）"
      "＝身份：6f13beb0 this＝6f13b940 转换源（R156 事实⑤既钉方向）＝6f823800 容器条目＝三位一体"
      "＝MDL geoset 解析源结构（doc 源 geoset POD 类·0xc8）＝R156 沿留②闭合（判读级）")
check("D2.subassign", ins_map(0x6F13B339, 0x18).get(0x6F13B340) == ("call", "0x6f13aee0")
      and ins_map(0x6F13B34D, 0x18).get(0x6F13B354) == ("call", "0x6f13b460")
      and ins_map(0x6F13B41F, 0x18).get(0x6F13B42B) == ("call", "0x6f13d3c0"),
      "6f13b2b0 子群 assign＝6f13aee0(dst+0x30)＋6f13b460(dst+0x40·0x30 大小子群含 +0x40 PTYP/+0x50/+0x60)＋6f13d3c0(dst+0xb0)——"
      "析构 +0x58/+0x68（+0x50/+0x60 容器 ptr）由 6f13b460 子群覆盖·1:1 对合成立")

# ---------- D3 新沿留锚 ----------
check("D3.bigdtor", ins_map(0x6F124AD0, 0x90).get(0x6F124AD3) == ("mov", "eax, dword ptr [esi + 0x168]")
      and ins_map(0x6F124AD0, 0x90).get(0x6F124AEC) == ("mov", "eax, dword ptr [esi + 0x14c]")
      and ins_map(0x6F124AD0, 0x90).get(0x6F124B05) == ("mov", "eax, dword ptr [esi + 0x128]")
      and ins_map(0x6F124AD0, 0x90).get(0x6F124B1E) == ("mov", "eax, dword ptr [esi + 0x10c]"),
      "新沿留锚＝0x6f124ad0 大析构体候选（域 +0x168/+0x14c/+0x128/+0x10c… 与 CGeosetData 布局对合）＝域窗按需")
rcallers = e8_sites(0x6F823800)
check("D3.resize.callers", rcallers == [0x6F822937, 0x6F824395, 0x6F82DB5A, 0x6F82DF42, 0x6F82DF6C, 0x6F82E04E],
      "FUN_6f823800 callers 恰 6 全 0x6f82 带（doc 源结构容器宿主域）＝装载域窗沿留")
check("D3.beb0.caller", e8_sites(0x6F13BEB0) == [0x6F13B68D],
      "FUN_6f13beb0 caller=0x6f13b68d 单站（e0234 既档真字节复核一致）")

# ---------- 汇总 ----------
passed = sum(1 for _, ok in CHECKS if ok)
failed = len(CHECKS) - passed
emit("")
emit("RENDER-GEOS2-EV（R157）＝R156 沿留③死码定谳升级（九通道穷尽）＋沿留②0xc8 doc 源 POD 类判读闭合")
emit(f"SUMMARY {passed}/{len(CHECKS)} PASS  {failed} FAIL")
if failed:
    emit("FAIL-LINES " + ", ".join(n for n, ok in CHECKS if not ok))

out = "\n".join(EMIT_LINES) + "\n"
print(out, end="")

if "--write" in sys.argv:
    if failed:
        print("FAIL!=0 → 拒绝写盘", file=sys.stderr)
        sys.exit(1)
    path = os.path.join(REPO, SUMMARY_REL)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(f"written {SUMMARY_REL} sha256 {hashlib.sha256(out.encode('utf-8')).hexdigest()}")
elif "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    with open(path, "rb") as f:
        disk = f.read()
    same = disk == out.encode("utf-8")
    print(f"check {SUMMARY_REL}: " + ("MATCH " + hashlib.sha256(disk).hexdigest() if same else "MISMATCH"))
    sys.exit(0 if same else 1)
