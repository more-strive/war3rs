# -*- coding: utf-8 -*-
"""RENDER-GEOS-EV 探针（render worldrender 台账 R156）：E-0288「边界沿留」未决④⑤⑥
＝CGeosetData 生产对象身份（callers 空翻面）＋+0x90/+0x94 写站谱＋cf20 四邻站 own-body。

用法：
  python -I evidence/parsers/probe_render_geos_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_geos_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_geos_ev.py --check  # 校验盘面摘要字节一致

面（E-0288 沿留④⑤⑥；查库先行＝三邻站 own-body 全库零在档（e0288 仅站地址）＝
空洞成立＝零桥 capstone＋PE 直读补证；e0285②③（CGeosetData ctor/构建体全尸/
段写方全尸）、e0223⑤（FUN_6f126250 体转录）、e0235⑧/e0252⑦/e0303 L152（a6a0
callers 四站）、e0303 L220/e0304⑬（FUN_6f131320 唯一调用点 0x6f13442b）、
e0234（FUN_6f13beb0 MDL 条带提交+6f13b940 提交+6f1249d0 析构既档）＝引用不重证。
零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、
零视觉判读；只读盘面 Game.dll 与 e0288/e0303（HEAD blob 权威面）。）

定谳预览：
  D1 ⑥cf20 四邻站 own-body：FUN_6f121420 44B 薄壳（三槽头清零+整带 cf20）/
     FUN_6f12c730 resize 体（0x2c 步条目·#401/#403/#405）/FUN_6f13b530 28B 同址
     门薄壳（this!=src 才 cf20）/0x6f126250 站=e0223⑤ 既档引用——外加
     FUN_6f12cbb0 ensure_capacity→c730、FUN_6f13b2b0 结构拷贝体（0xc4+ 域）、
     FUN_6f13b4f0/6f13b510 门薄壳农场（C3/u16 版）。
  D2 ④callers 全谱（真字节 E8 全 .text）：FUN_6f1216a0（CGeosetData ctor）恰 3
     站＝0x6f1262bf∈6f126250（既档）＋0x6f1313b9∈6f131320（新）＋0x6f13b9dd∈
     6f13b940（新）；FUN_6f131320 恰 1＝0x6f13442b∈6f134280（e0303 L220 复核
     一致）；FUN_6f13b940 恰 2＝0x6f13c0e8/0x6f13c101 均∈FUN_6f13beb0（e0234
     既档·早退支直调/正常支经 6f13b2b0 局部拷贝）；cf20 五站全复核命中；
     FUN_6f121420/FUN_6f13b530 零 E8＋全库 E9/imm32/vt 四通道零＝死码候选。
  D3 ⑤写站谱：CGeosetData 宿主 disp32 直接写站＝ctor 零清两站（0x6f1216f8/
     0x6f121702）唯二；lea reg,[X+0x90] 引用送达全 .text 恰 1（0x6f85fe57·非
     容器助手·非模型带）——对照组 +0x8c u16 索引流有送达站 0x6f13ba0f lea
     ecx,[esi+0x8c]→FUN_6f12d710（机制存在而 +0x90 无站）；消费侧 6f131320/
     6f13b940 对 +0x90/+0x94 全只读＝渲染侧 LAYS 趟容器带静态非零写站全库
     缺位＝装载侧共享直用（doc/dst 同址零拷贝门）设计，渲染侧构造链不填充。
  D4 生产路同构（6f131320/6f13b940 入口段）：0x6fbc6a8c 池+0x6f961814 标签→
     CGeoset（vtable 0x6f96170c=.?AVCGeoset@@ RTTI 直证）→0x6fbc6a78 池+
     0x6f96181c 标签→FUN_6f1216a0 ctor。
  D5 噪声正名：FUN_6f121880=CModel ctor（.?AVCModel@@）/FUN_6f74a970=CWorld
     Objects ctor（.?AVCWorldObjects@@）/FUN_6f12f0a0+FUN_6f12f2f0 bit2 位旗/
     FUN_6f13b2b0 结构拷贝体——全库 +0x90/+0x94 disp32 命中中非 CGeosetData
     宿主逐一体名。
"""
import hashlib
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off as _va2off_secs

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-geos-ev.txt")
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
    """全 .text E8 rel32 扫描：返回调 target 的站址列表（升序）。"""
    tb = struct.pack("<I", target & 0xFFFFFFFF)
    out = []
    for i in range(len(BUF) - 5):
        if BUF[i] == 0xE8:
            rel = struct.unpack_from("<i", BUF, i + 1)[0]
            if TVA + i + 5 + rel == target:
                out.append(TVA + i)
    return out


def lit_sites(target):
    tb = struct.pack("<I", target & 0xFFFFFFFF)
    out = []
    i = 0
    while True:
        j = BUF.find(tb, i)
        if j < 0:
            break
        out.append(TVA + j)
        i = j + 1
    return out


def lea_disp90_sites():
    out = []
    for i in range(len(BUF) - 8):
        if BUF[i] == 0x8D and (BUF[i + 1] & 0xC7) == 0x80:
            disp = struct.unpack_from("<i", BUF, i + 2)[0]
            if disp == 0x90:
                out.append(TVA + i)
    return out


WRITE_MN = ("mov", "or", "and", "xor", "add", "sub", "movdqu", "movq", "movss")
from capstone.x86 import X86_OP_MEM, X86_OP_REG

mdd = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
mdd.detail = True


def fieldscan_w(lo, hi, disp):
    """[lo,hi) 锚点重同步线性反汇编（规则同 probe_e0250e_bodies --fieldscan：
    int3 锚点集+解码中断重同步），返回写态（目的操作数）为 [reg+disp]（无变址）的站列表。"""
    anchors = []
    seg = BUF[lo - TVA:hi - TVA]
    i = 0
    while True:
        j = seg.find(b"\xcc", i)
        if j < 0:
            break
        k = j
        while k < len(seg) and seg[k] == 0xCC:
            k += 1
        anchors.append(lo + k)
        i = k
    if not anchors:
        anchors = [lo]
    out = []
    pos = anchors[0]
    ai = 1
    while pos < hi:
        try:
            for x in mdd.disasm(BUF[pos - TVA:hi - TVA], pos):
                if x.address >= hi:
                    break
                if x.mnemonic in WRITE_MN and x.operands:
                    op0 = x.operands[0]
                    if op0.type == X86_OP_MEM and op0.mem.disp == disp and op0.mem.index == 0:
                        out.append(x.address)
            break  # 全段解码成功至末
        except capstone.CsError:
            pass
        # 重同步：下一锚点
        while ai < len(anchors) and anchors[ai] <= pos:
            ai += 1
        if ai >= len(anchors):
            break
        pos = anchors[ai]
        ai += 1
    return sorted(set(out))


# ---------- D1 ⑥cf20 四邻站 own-body ----------
s1 = ins_map(0x6F121420, 0x30)
check("D1.f1420.extent", len(rb(0x6F121420, 0x2C)) == 0x2C and s1.get(0x6F12144C) == ("ret", "4")
      and rb(0x6F12144C, 3) == bytes.fromhex("c20400"),
      "FUN_6f121420 [0x6f121420,0x6f12144c) 44B·ret 4＝带拷薄壳")
check("D1.f1420.zero3", s1.get(0x6F121429) == ("mov", "dword ptr [esi], 0")
      and s1.get(0x6F12142F) == ("mov", "dword ptr [esi + 4], 0")
      and s1.get(0x6F121436) == ("mov", "dword ptr [esi + 8], 0"),
      "三槽头 {+0 cap,+4 count,+8 ptr} 清零（ecx=this）")
check("D1.f1420.call", s1.get(0x6F121443) == ("call", "0x6f12cf20")
      and s1.get(0x6F12143D) == ("push", "dword ptr [eax + 8]")
      and s1.get(0x6F121440) == ("push", "dword ptr [eax + 4]"),
      "整带 cf20([eax+4]=count,[eax+8]=data)·eax=this 返＝无门薄壳")

s3 = ins_map(0x6F13B530, 0x20)
check("D1.f530.extent", len(rb(0x6F13B530, 0x1C)) == 0x1C and s3.get(0x6F13B54C) == ("ret", "4"),
      "FUN_6f13b530 [0x6f13b530,0x6f13b54c) 28B·ret 4")
check("D1.f530.gate", s3.get(0x6F13B539) == ("cmp", "esi, eax")
      and s3.get(0x6F13B53B) == ("je", "0x6f13b548")
      and s3.get(0x6F13B543) == ("call", "0x6f12cf20"),
      "同址门 esi(this)==eax(src)→跳过；else cf20([src+4],[src+8])＝e0288 四站同址门形")

s2 = ins_map(0x6F12C730, 0x140)
check("D1.c730.extent", s2.get(0x6F12C730) == ("push", "ebp") and s2.get(0x6F12C744) == ("cmp", "esi, dword ptr [edi + 4]"),
      "FUN_6f12c730 resize 体·esi=[ebp+8] 新计数/edi=this 三槽头")
check("D1.c730.rel403", s2.get(0x6F12C759) == ("push", "0x6fb7e010") and s2.get(0x6F12C761) == ("call", "0x6f1205ce"),
      "走查支：条目步 0x2c·cap>4→FUN_6f1205ce（Storm!#403）释放（0x6fb7e010=C2Vector 池标签既档）")
check("D1.c730.rel401", s2.get(0x6F12C78E) == ("push", "0x6fb7fbc8") and s2.get(0x6F12C794) == ("call", "0x6f120628")
      and s2.get(0x6F12C79C) == ("mov", "dword ptr [edi + 8], eax")
      and s2.get(0x6F12C79F) == ("mov", "dword ptr [edi], esi"),
      "cap==1 内联态→FUN_6f120628（#401）分配 esi*0x2c→[+8] ptr/[+0] cap（0x6fb7fbc8=条目池标签）")
check("D1.c730.rel405", s2.get(0x6F12C82E) == ("push", "0x6fb7fbc8") and s2.get(0x6F12C835) == ("call", "0x6f12062e"),
      "cap!=1 堆态→FUN_6f12062e（#405）realloc（0x2c*n+0x10 对齐）")
check("D1.c730.copy", s2.get(0x6F12C7E1) == ("call", "0x6f12cf20")
      and s2.get(0x6F12C7FF) == ("add", "esi, 0x2c"),
      "逐条目 cf20 拷+0x2c 游标＝resize 体的条目搬运环")

s4 = ins_map(0x6F12CBB0, 0x40)
check("D1.enscap", s4.get(0x6F12CBB4) == ("mov", "esi, dword ptr [ebp + 8]")
      and s4.get(0x6F12CBBA) == ("add", "esi, dword ptr [edi + 4]")
      and s4.get(0x6F12CBE5) == ("call", "0x6f12c730") and s4.get(0x6F12CBED) == ("ret", "8"),
      "FUN_6f12cbb0 [0x6f12cbb0,0x6f12cbef) ensure_capacity 助手（req+=count→超 cap→pow2 对齐 6f126840→resize）ret 8")

s5 = ins_map(0x6F13B2B0, 0x1C0)
check("D1.b2b0.copy", s5.get(0x6F13B3C9) == ("mov", "eax, dword ptr [ebx + 0x90]")
      and s5.get(0x6F13B3CF) == ("mov", "dword ptr [edi + 0x90], eax")
      and s5.get(0x6F13B3D5) == ("movdqu", "xmm0, xmmword ptr [ebx + 0x94]")
      and s5.get(0x6F13B3DD) == ("movdqu", "xmmword ptr [edi + 0x94], xmm0"),
      "FUN_6f13b2b0 结构拷贝体（0xc4+ 域逐域）·+0x90 直拷+movdqu +0x94..0xa4 域拷＝跨类同偏移形")
check("D1.farm", ins_map(0x6F13B4F0, 0x20).get(0x6F13B503) == ("call", "0x6f13d350")
      and ins_map(0x6F13B510, 0x20).get(0x6F13B523) == ("call", "0x6f12cea0"),
      "薄壳农场带：FUN_6f13b4f0=C3 门薄壳（→6f13d350）/FUN_6f13b510=u16 门薄壳（→6f12cea0）")

# ---------- D2 ④callers 全谱（真字节 E8 全 .text） ----------
cf20 = e8_sites(0x6F12CF20)
check("D2.cf20.five", cf20 == [0x6F121443, 0x6F126306, 0x6F12C7E1, 0x6F13B543, 0x6F13BA49],
      "cf20 callers 恰 5 站＝raw procedure_callers 表全复核命中（1420/126250/c730/b530/b940）")
ctor = e8_sites(0x6F1216A0)
check("D2.ctor.three", ctor == [0x6F1262BF, 0x6F1313B9, 0x6F13B9DD],
      "FUN_6f1216a0（CGeosetData ctor·e0285② RTTI 既档）callers 恰 3 站＝0x6f1262bf∈6f126250（既档）"
      "＋0x6f1313b9∈6f131320（新）＋0x6f13b9dd∈6f13b940（新）")
builder = e8_sites(0x6F131320)
check("D2.builder.one", builder == [0x6F13442B],
      "FUN_6f131320 callers 恰 1＝0x6f13442b∈FUN_6f134280（e0303 L220 既档真字节复核一致）")
segw = e8_sites(0x6F13B940)
check("D2.segw.two", segw == [0x6F13C0E8, 0x6F13C101],
      "FUN_6f13b940 callers 恰 2＝0x6f13c0e8/0x6f13c101 均∈FUN_6f13beb0（e0234 既档·两站全体内）")
hg = e8_sites(0x6F126250)
check("D2.hg.one", hg == [0x6F12A77C],
      "FUN_6f126250 caller 恰 1＝0x6f12a77c∈FUN_6f12a6a0（e0235⑧/e0252⑦ 既档复核）")
check("D2.dead.pair", e8_sites(0x6F121420) == [] and e8_sites(0x6F13B530) == [],
      "FUN_6f121420/FUN_6f13b530 零 E8 直呼站")
lits = {t: lit_sites(t) for t in (0x6F121420, 0x6F13B530, 0x6F12C730, 0x6F13B940, 0x6F131320, 0x6F1216A0)}
check("D2.lit.vt.zero", all(v == [] for v in lits.values()),
      "六目标 imm32 绝对引用全 .text 零站（+D8 .rdata/.data 零 vt 槽）＝1420/b530 死码候选·四通道闭环")

s6 = ins_map(0x6F13C0D0, 0x40)
check("D2.beb0.norm", s6.get(0x6F13C0D9) == ("push", "dword ptr [ebp + 8]")
      and s6.get(0x6F13C0DC) == ("mov", "edx, dword ptr [ebp - 0xe8]")
      and s6.get(0x6F13C0E2) == ("lea", "ecx, [ebp - 0xd8]")
      and s6.get(0x6F13C0E8) == ("call", "0x6f13b940")
      and s6.get(0x6F13C0F5) == ("call", "0x6f1249d0"),
      "6f13beb0 正常支＝6f13b2b0 局部拷贝 [ebp-0xd8]→6f13b940(局部,[ebp+8])→6f1249d0 析构（e0234 提交/析构既档对合）")
check("D2.beb0.early", s6.get(0x6F13C0FE) == ("push", "ecx") and s6.get(0x6F13C0FF) == ("mov", "ecx, eax")
      and s6.get(0x6F13C101) == ("call", "0x6f13b940"),
      "早退支＝门（test cl,1/edi）任一零→6f13b940(this=eax 直调)")

# ---------- D3 ⑤写站谱 ----------
s7 = ins_map(0x6F1216A0, 0xB0)
check("D3.ctor.zero", s7.get(0x6F1216F8) == ("mov", "dword ptr [ecx + 0x90], 0")
      and s7.get(0x6F121702) == ("mov", "dword ptr [ecx + 0x94], 0"),
      "CGeosetData ctor 零清两站 0x6f1216f8 [ecx+0x90]=0/0x6f121702 [ecx+0x94]=0＝宿主写站唯二")
band_w = fieldscan_w(0x6F120000, 0x6F140000, 0x90) + fieldscan_w(0x6F120000, 0x6F140000, 0x94)
band_w_addr = sorted(set(band_w))
check("D3.band.writes", band_w_addr == [0x6F1216F8, 0x6F121702, 0x6F12198D, 0x6F121997,
                                        0x6F12F0DD, 0x6F12F0E6, 0x6F12F35F, 0x6F12F368,
                                        0x6F130D26, 0x6F13B3CF, 0x6F13B3DD],
      "模型带 +0x90/+0x94 disp32 写站恰 11＝ctor 零清 2＋CModel ctor 2＋bit2 位旗 4＋0x130cd0 拷贝体 1＋6f13b2b0 拷贝体 2")
check("D3.noise.name", ins_map(0x6F121880, 0x10).get(0x6F12188A) == ("mov", "dword ptr [ecx], 0x6f96173c"),
      "噪声正名①：FUN_6f121880=CModel ctor（[ecx]=0x6f96173c vtable→.?AVCModel@@）其 +0x90/+0x94 站属 CModel")
lea90 = lea_disp90_sites()
check("D3.lea90.one", lea90 == [0x6F85FE57],
      "lea reg,[X+0x90] 全 .text 恰 1 站＝0x6f85fe57（call 0x6f840450·非容器助手·非模型带）＝+0x90 引用送达零")
check("D3.lea8c.ref", ins_map(0x6F13BA0F, 0x10).get(0x6F13BA13) == ("lea", "ecx, [esi + 0x8c]")
      and ins_map(0x6F13BA0F, 0x10).get(0x6F13BA19) == ("call", "0x6f12d710"),
      "对照组：+0x8c u16 索引流有送达站 0x6f13ba0f lea ecx,[esi+0x8c]→FUN_6f12d710＝送达机制存在而 +0x90 无站")

s8 = ins_map(0x6F13B9E8, 0x70)
check("D3.segw.ro", s8.get(0x6F13BA20) == ("cmp", "dword ptr [esi + 0x90], edi")
      and s8.get(0x6F13BA26) == ("jbe", "0x6f13ba69")
      and s8.get(0x6F13BA37) == ("mov", "ecx, dword ptr [esi + 0x94]")
      and s8.get(0x6F13BA3F) == ("cmp", "ecx, eax")
      and s8.get(0x6F13BA41) == ("je", "0x6f13ba51")
      and s8.get(0x6F13BA49) == ("call", "0x6f12cf20"),
      "6f13b940 LAYS 环全只读＝0x6f13ba20 cmp [esi+0x90],0 jbe 短路门＋0x6f13ba37 mov ecx,[esi+0x94] "
      "＋同址共享门（带游标==doc 条目→je 跳）＋cf20 环")
check("D3.builder.ro", ins_map(0x6F1313EA, 0x1E).get(0x6F1313FB) == ("mov", "eax, dword ptr [esi + 0x90]")
      and ins_map(0x6F1316E7, 0x20).get(0x6F1316ED) == ("mov", "esi, dword ptr [ebx + 0x94]")
      and ins_map(0x6F1316E7, 0x20).get(0x6F1316F5) == ("mov", "eax, dword ptr [edi + 0x94]")
      and ins_map(0x6F1316E7, 0x20).get(0x6F1316FB) == ("test", "ecx, ecx")
      and ins_map(0x6F1316E7, 0x20).get(0x6F1316FD) == ("je", "0x6f131735"),
      "6f131320 构建体 +0x90/+0x94 全只读＝0x6f1313fb [esi+0x90] doc 计数门＋0x6f1316ed/f5 双带指针 "
      "＋0x6f1316fb test ecx,ecx je UV memcpy 环 count 门")

# ---------- D4 生产路同构 ----------
s9 = ins_map(0x6F131320, 0xE0)
check("D4.b1320.path", s9.get(0x6F13135B) == ("mov", "ecx, 0x6fbc6a8c")
      and s9.get(0x6F131360) == ("call", "0x6f04d150")
      and s9.get(0x6F131375) == ("mov", "dword ptr [ebx], 0x6f96170c")
      and s9.get(0x6F1313A9) == ("mov", "ecx, 0x6fbc6a78")
      and s9.get(0x6F1313B9) == ("call", "0x6f1216a0")
      and s9.get(0x6F1313F6) == ("call", "0x6f12ae10"),
      "6f131320 生产路＝0x6fbc6a8c 池/0x6f961814 标签→CGeoset（vtable 0x6f96170c）→0x6fbc6a78 池/"
      "0x6f96181c 标签→ctor（0x6f1313b9 站）→doc 直拷三元组→a6a0 颜色站（e0303 L206 既档 0x6f1313f6 对合）")
s10 = ins_map(0x6F13B940, 0xB0)
check("D4.b940.path", s10.get(0x6F13B97F) == ("mov", "ecx, 0x6fbc6a8c")
      and s10.get(0x6F13B984) == ("call", "0x6f04d150")
      and s10.get(0x6F13B999) == ("mov", "dword ptr [esi], 0x6f96170c")
      and s10.get(0x6F13B9CD) == ("mov", "ecx, 0x6fbc6a78")
      and s10.get(0x6F13B9DD) == ("call", "0x6f1216a0"),
      "6f13b940 生产路＝同构双句柄序（0x6f96170c CGeoset vtable 直证）＝段写方自身即从零构造转换体")

# ---------- D5 RTTI/噪声正名 ----------
def rtti(vft):
    o = _va2off_secs(secs, vft - 4)
    if o is None:
        return None
    col = struct.unpack_from("<I", data, o)[0]
    o2 = _va2off_secs(secs, col)
    if o2 is None:
        return None
    sig, off, cd, ptd, pcd = struct.unpack_from("<5I", data, o2)
    if sig != 0:
        return None
    o3 = _va2off_secs(secs, ptd + 8)
    return data[o3:o3 + 200].split(b"\x00", 1)[0].decode("ascii", "replace")


check("D5.rtti", rtti(0x6F96170C) == ".?AVCGeoset@@" and rtti(0x6F9616EC) == ".?AVCGeosetData@@"
      and rtti(0x6F9616DC) == ".?AV?$TAllocatedHandleObject@VCGeosetData@@$0CAA@@@"
      and rtti(0x6FA59AC8) == ".?AVCWorldObjects@@" and rtti(0x6F96173C) == ".?AVCModel@@",
      "RTTI 五锚：0x6f96170c=CGeoset/0x6f9616ec=CGeosetData/0x6f9616dc=TAllocatedHandleObject<CGeosetData>"
      "（e0231 既档对合）/0x6fa59ac8=CWorldObjects（6f74a970 噪声正名）/0x6f96173c=CModel")
check("D5.worldobj.noise", ins_map(0x6F74A970, 0x14).get(0x6F74A97B) == ("mov", "dword ptr [esi], 0x6fa59ac8"),
      "噪声正名②：FUN_6f74a970=CWorldObjects ctor（装载域 +0x90/+0x94 站属 CWorldObjects）")

# ---------- D6 e0303 指针核转（HEAD blob 权威面） ----------
e = subprocess.run(["git", "show", "HEAD:docs/evidence/e0303.md"],
                   capture_output=True, cwd=REPO).stdout.decode("utf-8", errors="replace")
check("D6.e0303.uv", "FUN_6f13c1b0" in e and "FUN_6f13c270" in e and "0x6f1241ab" in e,
      "e0303 第 52 轮现行未决②实锚在档＝FUN_6f13c1b0/FUN_6f13c270（趟记录 UV 两域）+0x6f1241ab/"
      "0x6f1258db 拷贝算子族＝e0288 沿留②指针刷新依据")
check("D6.e0303.fmt", "菜单带 fmt 域" in e and "仍未锚" in e,
      "e0303 第 47 轮运行期 fmt 观测面闭（菜单带 fmt∈{0,1}）+注册 EDX 静态源仍未锚＝e0288 沿留③核转依据")
e288 = subprocess.run(["git", "show", "HEAD:docs/evidence/e0288.md"],
                      capture_output=True, cwd=REPO).stdout.decode("utf-8", errors="replace")
check("D6.e0288.claim", "CGeosetData 生产对象身份" in e288 and "cf20 四邻站" in e288,
      "e0288 边界沿留④⑤⑥任务面在 HEAD blob 权威面在档")

# ---------- D8 .rdata/.data vt 槽 ----------
def seg_refs(target, seg_name):
    for name, sva, sz, raw, rsz in secs:
        if name == seg_name:
            buf = data[raw:raw + min(sz, rsz)]
            tb = struct.pack("<I", target)
            out = []
            i = 0
            while True:
                j = buf.find(tb, i)
                if j < 0:
                    break
                if j % 4 == 0:
                    out.append(sva + j)
                i = j + 1
            return out
    return []


check("D8.vt.zero", all(seg_refs(t, ".rdata") == [] and seg_refs(t, ".data") == []
                        for t in (0x6F121420, 0x6F13B530, 0x6F12C730, 0x6F13B940, 0x6F131320, 0x6F1216A0)),
      "六目标 .rdata/.data 四字对齐指针引用零＝1420/b530 无 vt 槽（四通道负结论成立）")

# ---------- 汇总 ----------
passed = sum(1 for _, ok in CHECKS if ok)
failed = len(CHECKS) - passed
emit("")
emit(f"RENDER-GEOS-EV E-0288 增补（R156）＝CGeosetData 生产身份 callers 空翻面＋+0x90/+0x94 写站谱＋cf20 四邻站 own-body")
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
    h = hashlib.sha256(out.encode("utf-8")).hexdigest()
    print(f"written {SUMMARY_REL} sha256 {h}")
elif "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    with open(path, "rb") as f:
        disk = f.read()
    same = disk == out.encode("utf-8")
    print(f"check {SUMMARY_REL}: " + ("MATCH " + hashlib.sha256(disk).hexdigest() if same else "MISMATCH"))
    sys.exit(0 if same else 1)
