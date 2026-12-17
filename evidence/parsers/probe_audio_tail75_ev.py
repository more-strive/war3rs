# -*- coding: utf-8 -*-
r"""E-0281 串/表域＝轮 75＝dtor 其余 caller 宿主带＋PROPARRAY 域三体体级
（音频线轮 75 AUDIO-TAIL75-EV·消费轮 74 沿留④⑤）。
（2026-12-17，纯取证零码·零桥 capstone＋PE 直读＋档 blob 直读）。

定谳事实（详见 e0281.md 增补注记 2026-12-17 AUDIO-TAIL75-EV 节·事实㊿–51）：
  ㊺ T2 条目/表邻域带 [0x6f1a1ca0,0x6f1a1e95) 全带 10 体 extents 全钉（三通道
    零孤体带）＝桶框摘链微体 1ca0／.H 释放微体 1ce0〔沿留清单「0x6f1a1cf0」
    锚位精化＝1cf0 是其体内 push 站非体起点〕／条目 deleting 前缀体 1d00
    （memdtor 1a50→E9 尾跳 ndtor 1b40＝事实㉞ 1d06/1d0e 两站宿主＝naked
    4360/4380 同形位）／.H 释放微体重体 1d20／stride-0xc 寻址微体 1d40／
    头框 deleting dtor 1d60／表 deleting dtor "delete" 形 1dc0（call 1aa0
    vs vt+8 槽 1df0 call 1bd0＝两形对）／条目 deleting dtor "delete" 形全
    21 条 1e60（vs vt+0 槽 2910 16 条同构差一参："delete"/-1 vs 类 tag
    ".?AUCAnimList@@"/-2）＋T2 RemoveAndRelease 孤体 2140（3700→[vt]+0
    flag 透传＝轮 74 CB/CL 版 4af0/4b10 的 T2 同位死克隆）＋条目销毁辅体
    2160 复钉＋邻带锚框重置 2110/读值 2130 两微体＝全三通道零；
  51 PROPARRAY 域三体＝3ea0 双段释放助体（[3ea0,3eed) 34 条＝逐记录 ".H"
    环＋数组本体 #403(PROPARRAY,-2)·caller 全谱 10 站归属闭＝E8 恰 8
    {4366/4386 naked 前缀㊺旧、4569/45a9∈4560/45a0 条目 deleting 析构㊹、
    4b52∈4b30/4ba2∈4b80 ndtor㊹、553a∈5530/556a∈5560 释放 vt+0㊹}＋E9 恰 2
    {3e13∈3e20·3ff0∈3f70}）＋61c0 记录数组重分配迁移体（[61c0,633b) 135 条
    ＝#405 realloc@6229→败→#401 新配@6242＋逐记录深拷贝迁移（.H 数组
    #405(0,n*4) 新配@62c0＋逐 dword 拷贝环→旧 .H #403 释放）→尾 #403 旧
    数组·caller 全谱＝E8 恰 2 {5115∈50d0, 65f9∈65c0}）＋45e0 条目 deleting
    dtor 简形孤体（[45e0,4618) 23 条·三通道零·vs 4560/45a0 全形差＝单段
    [ecx+8] 形·T2 域同构位 1e20）；
  52 伴生三件＝47f0 粒度取幂体真身（[47f0,4829) 21 条双出口＝arg≥0x10 写
    [ecx+0xc]=0x10 返 0x10／<0x10 下舍 2^n 环＋cmovb 钳 1·E8 恰 2 {50f6,
    65e1}＝轮 72 ㊳「粒度取幂五件」中 4560/45a0 经轮 74 ㊹ 勘正后取幂体正
    身）＋50d0 PROPARRAY 预留体（[50d0,5182) 69 条 Reserve(need,zeroFlag)
    ＝47f0 粒度→div 对齐→61c0@5115→memset 0x6f7716ba@5135→四零环→[+4]=
    need+1·E8 恰 2 {4636∈4620 CB 节点 ctor, 4716∈4700 CL 节点 ctor}）＋
    65c0 PROPARRAY 增长体（[65c0,6604) 32 条 Grow(delta,zeroFlag)·三通道
    零）；IAT 三桩钉＝0x6f1205ce→slot 0x6f94e5c8＝Storm!#403 free／
    0x6f12062e→slot 0x6f94e67c＝Storm!#405 数组重分配（轮 60 在档·
    0x80000195）／0x6f120628→slot 0x6f94e678＝Storm!#401 alloc（e0053
    事实⑧ FF25 disp32 直槽形）；tag cstr 五件钉。

用法：python -I evidence/parsers/probe_audio_tail75_ev.py [--write|--check]
"""
import hashlib
import os
import re
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

try:
    import capstone
except ModuleNotFoundError:
    sys.path.insert(0, os.path.normpath(os.path.join(ROOT, ".local", "pylib")))
    import capstone

from probe_ui_audio_render_tail_static import Image  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-tail75-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = "53528a03042aa07ecb7e049090c37243b94aae67"  # 对账基点（台账末节轮 74）
PREV_SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-tail74-ev.txt")
PREV_SHA = "771fbf0c587e6099d9b7777c2ab23e473f2c21c9a5bb942fa49b3d50b5169374"

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def n(s):
    return s.replace(" ", "")


def pin(img, va, want):
    got = list(img.md.disasm(img.r(va, 16), va))[:1]
    got = n("%s %s" % (got[0].mnemonic, got[0].op_str)) if got else None
    ok = got == n(want)
    check("pin:%08x" % va, ok, "got %r want %r" % (got, n(want)))
    return ok


def pins(img, table, tag):
    res = [pin(img, va, want) for va, want in table]
    check(tag + ":count", len(res) == len(table), "%d" % len(res))
    return all(res)


def body_end(img, va, cap=0x1000):
    d = img.data
    o = img.off(va)
    end = va
    cnt = 0
    for i in img.md.disasm(d[o:o + cap], va):
        end = i.address + i.size
        cnt += 1
        if i.mnemonic.startswith("ret"):
            no = img.off(i.address) + i.size
            nxt = d[no:no + 8]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
        if i.address - va > cap - 16:
            break
    return end, cnt


def extent(img, va, want_end, want_cnt, tag):
    end, cnt = body_end(img, va)
    ok = end == want_end and cnt == want_cnt
    check(tag, ok, "end %s cnt %d (want %s/%d)" % (hex(end), cnt, hex(want_end), want_cnt))
    return ok


def e89_census(img, target):
    d = img.data
    _nm, tva, _tvs, tra, trs = img.text
    e8, e9 = [], []
    for i in range(tra, tra + trs - 4):
        op = d[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if tva + (i - tra) + 5 + rel == target:
                (e8 if op == 0xE8 else e9).append(tva + (i - tra))
    return e8, e9


def call_eq(img, target, want_e8, want_e9, tag):
    e8, e9 = e89_census(img, target)
    ok = e8 == want_e8 and e9 == want_e9
    check(tag, ok, "E8 %s E9 %s" % ([hex(x) for x in e8], [hex(x) for x in e9]))
    return ok


def three_zero(img, target, tag):
    e8, e9 = e89_census(img, target)
    d = img.data
    needle = struct.pack("<I", target)
    hits = []
    i = 0
    while True:
        i = d.find(needle, i)
        if i < 0:
            break
        va = None
        for _nm, v, vs, ra, rs in img.secs:
            if ra <= i < ra + rs:
                va = v + (i - ra)
                break
        hits.append(va)
        i += 1
    ok = e8 == [] and e9 == [] and hits == []
    check(tag, ok, "E8 %s E9 %s dword %s" % ([hex(x) for x in e8],
                                             [hex(x) for x in e9],
                                             [hex(x) for x in hits]))
    return ok


def blob(path):
    out = subprocess.run(["git", "show", BASE + ":" + path], cwd=ROOT,
                         capture_output=True)
    return out.stdout if out.returncode == 0 else None


def summ_sha(path):
    try:
        s = open(path, "rb").read().replace(b"\r\n", b"\n")
        return hashlib.sha256(s).hexdigest()
    except OSError:
        return None


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1():
    w("== S1 对账 join＋在档标记（基点 %s blob·基点台账末节＝轮 74）==" % BASE[:8])
    ok_r = summ_sha(PREV_SUMM) == PREV_SHA
    check("s1:prev_summ_sha", ok_r, PREV_SHA)
    e281 = blob("docs/evidence/e0281.md")
    led = blob(".zcode/plans/audio-asset-ledger.md")
    tra = blob("docs/tracks/tr-audio.md")
    ok281 = e281 is not None and "AUDIO-TAIL74-EV".encode() in e281
    okled = led is not None and "### 轮 74：AUDIO-TAIL74-EV".encode("utf-8") in led
    oktra = tra is not None and "AUDIO-TAIL74-EV".encode() in tra
    check("s1:e0281_blob", ok281, "AUDIO-TAIL74-EV 节在档")
    check("s1:ledger_blob", okled, "台账末节轮 74 在档")
    check("s1:tr_audio_blob", oktra, "前沿行轮 74 在档")
    w("  轮 74 摘要 sha join＝%s；e0281 AUDIO-TAIL74-EV 节／台账轮 74／tr-audio 前沿行"
      " blob 标记＝%s/%s/%s"
      % ("OK" if ok_r else "MISMATCH", "OK" if ok281 else "MISMATCH",
         "OK" if okled else "MISMATCH", "OK" if oktra else "MISMATCH"))


# ------------------------------------------------- S2 面④ 带 extents
BAND4 = [
    (0x6F1A1CA0, 0x6F1A1CDD, 22),
    (0x6F1A1CE0, 0x6F1A1CF7, 9),
    (0x6F1A1D20, 0x6F1A1D37, 9),
    (0x6F1A1D40, 0x6F1A1D53, 8),
    (0x6F1A1D60, 0x6F1A1DC0, 37),
    (0x6F1A1DC0, 0x6F1A1DEB, 18),
    (0x6F1A1DF0, 0x6F1A1E1B, 18),
    (0x6F1A1E20, 0x6F1A1E58, 23),
    (0x6F1A1E60, 0x6F1A1E95, 21),
    (0x6F1A2140, 0x6F1A215C, 13),
    (0x6F1A2160, 0x6F1A21A5, 29),
    (0x6F1A2110, 0x6F1A2128, 11),
    (0x6F1A2130, 0x6F1A2134, 2),
]


def run_s2(img):
    w("== S2 事实㊿ 带 extents 全钉（1ca0..1e95 十体＋2140/2160/2110/2130）==")
    ok = True
    for va, end, cnt in BAND4:
        ok &= extent(img, va, end, cnt, "s2:ext%05x" % (va & 0xFFFFF))
    # 1d00＝E9 尾体（jmp 终界非 ret·body_end 扫描器局限＝轮 74 先例）＝jmp 终界＋pad 双钉
    ok &= pin(img, 0x6F1A1D0E, "jmp 0x6f1a1b40")
    b = img.r(0x6F1A1D13, 0x6F1A1D20 - 0x6F1A1D13)
    ok_pad = set(b) <= {0xCC}
    check("s2:pad1d13", ok_pad, "len %d" % len(b))
    ok &= ok_pad
    ok &= extent(img, 0x6F1A2910, 0x6F1A293A, 16, "s2:ext2910_vt0")
    w("  带 10 体＋2140/2160/2110/2130 extents＝%s（1d00 E9 尾体＝jmp 终界 0x6f1a1d13 "
      "＋pad [1d13,1d20) int3 双钉）；vt+0 槽 2910 [2910,293a) 16 条复钉＝%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok else "MISMATCH"))
    return ok


# ------------------------------------------------- S3 面④ 转录钉
def run_s3(img):
    w("== S3 事实㊿ 转录钉＝1d00 前缀形／1e60 全形 vs 2910 槽形／2140/2160／微体群 ==")
    ok = pins(img, [
        (0x6F1A1D00, "push esi"),
        (0x6F1A1D01, "mov esi, ecx"),
        (0x6F1A1D03, "lea ecx, [esi + 0x1c]"),
        (0x6F1A1D06, "call 0x6f1a1a50"),
        (0x6F1A1D0B, "mov ecx, esi"),
        (0x6F1A1D0D, "pop esi"),
        (0x6F1A1D0E, "jmp 0x6f1a1b40"),
    ], "s3:1d00_prefix")
    ok &= pins(img, [
        (0x6F1A1E60, "push ebp"),
        (0x6F1A1E64, "mov esi, ecx"),
        (0x6F1A1E66, "lea ecx, [esi + 0x1c]"),
        (0x6F1A1E69, "call 0x6f1a1a50"),
        (0x6F1A1E70, "call 0x6f1a1b40"),
        (0x6F1A1E75, "test byte ptr [ebp + 8], 1"),
        (0x6F1A1E7B, "test esi, esi"),
        (0x6F1A1E81, "push -1"),
        (0x6F1A1E83, "push 0x6f950b70"),
        (0x6F1A1E89, "call 0x6f1205ce"),
        (0x6F1A1E92, "ret 4"),
    ], "s3:1e60_full")
    ok &= pins(img, [
        (0x6F1A2914, "mov esi, dword ptr [ebp + 8]"),
        (0x6F1A291A, "call 0x6f1a1a50"),
        (0x6F1A2921, "call 0x6f1a1b40"),
        (0x6F1A292A, "push 0x6fb823d8"),
        (0x6F1A2928, "push -2"),
        (0x6F1A2930, "call 0x6f1205ce"),
        (0x6F1A2937, "ret 4"),
    ], "s3:2910_slotform")
    ok &= pins(img, [
        (0x6F1A2144, "push dword ptr [ebp + 8]"),
        (0x6F1A2149, "call 0x6f1a3700"),
        (0x6F1A214E, "mov eax, dword ptr [edi]"),
        (0x6F1A2152, "push dword ptr [ebp + 8]"),
        (0x6F1A2155, "call dword ptr [eax]"),
        (0x6F1A2159, "ret 4"),
    ], "s3:2140_rar")
    ok &= pins(img, [
        (0x6F1A2160, "push ebp"),
        (0x6F1A2165, "mov edi, dword ptr [ebp + 8]"),
        (0x6F1A216C, "mov esi, dword ptr [ecx]"),
        (0x6F1A216E, "add esi, edi"),
        (0x6F1A2172, "lea esi, [ecx + 4]"),
        (0x6F1A2175, "mov esi, dword ptr [esi + 4]"),
        (0x6F1A2178, "lea ecx, [edi + 0x1c]"),
        (0x6F1A217F, "cmovle esi, eax"),
        (0x6F1A2182, "call 0x6f1a1a50"),
        (0x6F1A2189, "call 0x6f1a1b40"),
        (0x6F1A2192, "push 0x6fb823d8"),
        (0x6F1A2198, "call 0x6f1205ce"),
        (0x6F1A219E, "mov eax, esi"),
        (0x6F1A21A2, "ret 4"),
    ], "s3:2160_aux")
    ok &= pins(img, [
        (0x6F1A2110, "push ebp"),
        (0x6F1A2116, "mov eax, dword ptr [eax]"),
        (0x6F1A2118, "mov dword ptr [ecx], eax"),
        (0x6F1A211D, "mov dword ptr [eax], eax"),
        (0x6F1A211F, "not eax"),
        (0x6F1A2121, "mov dword ptr [ecx + 8], eax"),
        (0x6F1A2124, "pop ebp"),
    ], "s3:2110_anchor")
    ok &= pin(img, 0x6F1A2130, "mov eax, dword ptr [ecx + 4]")
    ok &= pin(img, 0x6F1A2133, "ret")
    ok &= pins(img, [
        (0x6F1A1CA0, "push esi"),
        (0x6F1A1CA3, "call 0x6f1a37c0"),
        (0x6F1A1CA8, "mov edx, dword ptr [esi + 4]"),
        (0x6F1A1CCD, "mov dword ptr [esi + 4], 0"),
        (0x6F1A1CDB, "pop esi"),
    ], "s3:1ca0_unlink")
    ok &= pins(img, [
        (0x6F1A1CE0, "mov eax, dword ptr [ecx + 8]"),
        (0x6F1A1CEB, "push 0x6fb7a270"),
        (0x6F1A1CF1, "call 0x6f1205ce"),
        (0x6F1A1CF6, "ret"),
    ], "s3:1ce0_hfree")
    ok &= pins(img, [
        (0x6F1A1D20, "mov eax, dword ptr [ecx + 8]"),
        (0x6F1A1D2B, "push 0x6fb7a270"),
        (0x6F1A1D31, "call 0x6f1205ce"),
        (0x6F1A1D36, "ret"),
    ], "s3:1d20_hfree")
    ok &= pins(img, [
        (0x6F1A1D40, "push ebp"),
        (0x6F1A1D43, "mov eax, dword ptr [ebp + 8]"),
        (0x6F1A1D46, "lea edx, [eax + eax*2]"),
        (0x6F1A1D4C, "lea eax, [eax + edx*4]"),
        (0x6F1A1D50, "ret 4"),
    ], "s3:1d40_addr")
    ok &= pins(img, [
        (0x6F1A1D60, "push ebp"),
        (0x6F1A1D65, "mov esi, ecx"),
        (0x6F1A1D67, "call 0x6f1a37c0"),
        (0x6F1A1D6C, "mov edi, dword ptr [esi + 4]"),
        (0x6F1A1D9F, "test byte ptr [ebp + 8], 1"),
        (0x6F1A1DAD, "push 0x6f950b70"),
        (0x6F1A1DB3, "call 0x6f1205ce"),
        (0x6F1A1DBD, "ret 4"),
    ], "s3:1d60_headbox")
    ok &= pins(img, [
        (0x6F1A1DC0, "push ebp"),
        (0x6F1A1DC6, "call 0x6f1a1aa0"),
        (0x6F1A1DCB, "test byte ptr [ebp + 8], 1"),
        (0x6F1A1DD9, "push 0x6f950b70"),
        (0x6F1A1DDF, "call 0x6f1205ce"),
        (0x6F1A1DE8, "ret 4"),
        (0x6F1A1DF0, "push ebp"),
        (0x6F1A1DF6, "call 0x6f1a1bd0"),
        (0x6F1A1E09, "push 0x6f950b70"),
        (0x6F1A1E18, "ret 4"),
    ], "s3:1dc0_1df0_twins")
    ok &= pins(img, [
        (0x6F1A1E20, "push ebp"),
        (0x6F1A1E26, "mov eax, dword ptr [esi + 8]"),
        (0x6F1A1E31, "push 0x6fb7a270"),
        (0x6F1A1E37, "call 0x6f1205ce"),
        (0x6F1A1E3C, "test byte ptr [ebp + 8], 1"),
        (0x6F1A1E46, "push 0x6f950b70"),
        (0x6F1A1E4C, "call 0x6f1205ce"),
        (0x6F1A1E55, "ret 4"),
    ], "s3:1e20_paentry")
    w("  1d00 前缀体（memdtor→E9 尾跳 ndtor＝㉞ 1d06/1d0e 站宿主）／1e60 全形 vs 2910"
      " 槽形（\"delete\"/-1 vs tag/-2）／2140 RAR／2160 辅体／2110/2130/1ca0/1ce0/"
      "1d20/1d40/1d60/1dc0·1df0 双形／1e20＝%s" % ("OK" if ok else "MISMATCH"))
    return ok


# ------------------------------------------------- S4 面④ census
LONERS4 = [0x6F1A1CA0, 0x6F1A1CE0, 0x6F1A1D00, 0x6F1A1D20, 0x6F1A1D40,
           0x6F1A1D60, 0x6F1A1DC0, 0x6F1A1E20, 0x6F1A1E60, 0x6F1A2140,
           0x6F1A2160, 0x6F1A2110, 0x6F1A2130]
NDTOR_E8 = [0x6F1A1E70, 0x6F1A2189, 0x6F1A2921]
NDTOR_E9 = [0x6F1A1D0E, 0x6F8BCBA3]
MEMDTOR_E8 = [0x6F1A1D06, 0x6F1A1E69, 0x6F1A2182, 0x6F1A291A]
MEMDTOR_E9 = [0x6F1A1A03, 0x6F1A1B20]


def run_s4(img):
    w("== S4 事实㊿ census＝带 13 体三通道零＋1b40/1a50 在档值复核 ==")
    ok = True
    for va in LONERS4:
        ok &= three_zero(img, va, "s4:tz%05x" % (va & 0xFFFFF))
    ok &= call_eq(img, 0x6F1A1B40, NDTOR_E8, NDTOR_E9, "s4:ndtor_census")
    ok &= call_eq(img, 0x6F1A1A50, MEMDTOR_E8, MEMDTOR_E9, "s4:memdtor_census")
    w("  带 13 体三通道零＝%s；节点 dtor 1b40 E8 %s E9 %s／成员 dtor 1a50 E8 %s "
      "E9 %s＝事实㉞ 复核＝%s"
      % ("OK" if ok else "MISMATCH",
         [hex(x) for x in NDTOR_E8], [hex(x) for x in NDTOR_E9],
         [hex(x) for x in MEMDTOR_E8], [hex(x) for x in MEMDTOR_E9],
         "OK" if ok else "MISMATCH"))
    return ok


# ------------------------------------------------- S5 面⑤ 3ea0
EA0_E8 = [0x6F1A4366, 0x6F1A4386, 0x6F1A4569, 0x6F1A45A9,
          0x6F1A4B52, 0x6F1A4BA2, 0x6F1A553A, 0x6F1A556A]
EA0_E9 = [0x6F1A3E13, 0x6F1A3FF0]


def run_s5(img):
    w("== S5 事实51 3ea0 双段释放助体＝extent＋转录＋caller 全谱 10 站 ==")
    ok = extent(img, 0x6F1A3EA0, 0x6F1A3EED, 34, "s5:ext3ea0")
    ok &= pins(img, [
        (0x6F1A3EA0, "push ebx"),
        (0x6F1A3EA1, "mov ebx, ecx"),
        (0x6F1A3EA6, "cmp dword ptr [ebx + 4], esi"),
        (0x6F1A3EB0, "mov eax, dword ptr [ebx + 8]"),
        (0x6F1A3EB3, "mov eax, dword ptr [eax + edi + 8]"),
        (0x6F1A3EBF, "push 0x6fb7a270"),
        (0x6F1A3EC5, "call 0x6f1205ce"),
        (0x6F1A3ECB, "add edi, 0x10"),
        (0x6F1A3ED4, "mov eax, dword ptr [ebx + 8]"),
        (0x6F1A3EE1, "push 0x6fb824a4"),
        (0x6F1A3EE7, "call 0x6f1205ce"),
        (0x6F1A3EEC, "ret"),
    ], "s5:stations3ea0")
    ok &= call_eq(img, 0x6F1A3EA0, EA0_E8, EA0_E9, "s5:census3ea0")
    ok &= pins(img, [
        (0x6F1A4569, "call 0x6f1a3ea0"),
        (0x6F1A45A9, "call 0x6f1a3ea0"),
        (0x6F1A4B52, "call 0x6f1a3ea0"),
        (0x6F1A4BA2, "call 0x6f1a3ea0"),
        (0x6F1A553A, "call 0x6f1a3ea0"),
        (0x6F1A556A, "call 0x6f1a3ea0"),
    ], "s5:caller_stations")
    w("  3ea0 [3ea0,3eed) 34 条＝逐记录 \".H\" 环＋数组本体 #403(PROPARRAY,-2) 裸 ret＝%s；"
      "caller 全谱＝E8 恰 8＋E9 恰 2＋dword 零＝%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok else "MISMATCH"))
    return ok


# ------------------------------------------------- S6 面⑤ 61c0
C0_E8 = [0x6F1A5115, 0x6F1A65F9]


def run_s6(img):
    w("== S6 事实51 61c0 记录数组重分配迁移体＝extent＋转录＋caller 全谱恰 2 ==")
    ok = extent(img, 0x6F1A61C0, 0x6F1A633B, 135, "s6:ext61c0")
    ok &= pins(img, [
        (0x6F1A61C0, "push ebp"),
        (0x6F1A61C7, "mov ebx, dword ptr [ebp + 8]"),
        (0x6F1A61CC, "mov edi, ecx"),
        (0x6F1A61D3, "mov ecx, dword ptr [edi + 8]"),
        (0x6F1A61F0, "mov eax, dword ptr [edi]"),
        (0x6F1A61FA, "push 0x6fb7a270"),
        (0x6F1A6200, "call 0x6f1205ce"),
        (0x6F1A6206, "add edi, 0x10"),
        (0x6F1A6217, "push 0x10"),
        (0x6F1A6219, "push -2"),
        (0x6F1A621B, "mov esi, ebx"),
        (0x6F1A621F, "push 0x6fb824a4"),
        (0x6F1A6229, "call 0x6f12062e"),
        (0x6F1A622E, "mov dword ptr [edi + 8], eax"),
        (0x6F1A6233, "jne 0x6f1a6332"),
        (0x6F1A623C, "push 0x6fb824a4"),
        (0x6F1A6242, "call 0x6f120628"),
        (0x6F1A6255, "mov edi, dword ptr [edi + 4]"),
        (0x6F1A625A, "cmovb edi, ebx"),
        (0x6F1A6283, "mov eax, dword ptr [ebp - 4]"),
        (0x6F1A6286, "add esi, dword ptr [eax + 8]"),
        (0x6F1A628B, "mov dword ptr [esi], 0"),
        (0x6F1A62A7, "mov dword ptr [esi], edi"),
        (0x6F1A62B1, "push 0x6fb7a270"),
        (0x6F1A62C0, "call 0x6f12062e"),
        (0x6F1A62C5, "mov dword ptr [esi + 8], eax"),
        (0x6F1A62D1, "mov edx, dword ptr [esi + 8]"),
        (0x6F1A62DF, "mov ecx, dword ptr [ecx + ebx]"),
        (0x6F1A62EC, "mov dword ptr [esi + 4], edi"),
        (0x6F1A6302, "push 0x6fb7a270"),
        (0x6F1A6308, "call 0x6f1205ce"),
        (0x6F1A6327, "push 0x6fb824a4"),
        (0x6F1A632D, "call 0x6f1205ce"),
        (0x6F1A6338, "ret 4"),
    ], "s6:stations61c0")
    ok &= call_eq(img, 0x6F1A61C0, C0_E8, [], "s6:census61c0")
    ok &= pins(img, [
        (0x6F1A5115, "call 0x6f1a61c0"),
        (0x6F1A65F9, "call 0x6f1a61c0"),
    ], "s6:caller_stations")
    w("  61c0 [61c0,633b) 135 条＝旧尾 .H 释放环→#405 realloc@6229→败 #401@6242→"
      "min 钳迁移环（新槽三零→[+0]/[+4]/[+0xc] 复制＋.H #405(0,n*4)@62c0 新配＋"
      "逐 dword 拷贝 62d1 环→旧 .H #403@6308）→尾 #403(旧数组,PROPARRAY)@632d＝%s；"
      "caller 全谱＝E8 恰 2 {5115∈50d0, 65f9∈65c0} 零 E9 零 dword＝%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok else "MISMATCH"))
    return ok


# ------------------------------------------------- S7 面⑤ 45e0
def run_s7(img):
    w("== S7 事实51 45e0 条目 deleting dtor 简形孤体＝extent＋转录＋三通道零 ==")
    ok = extent(img, 0x6F1A45E0, 0x6F1A4618, 23, "s7:ext45e0")
    ok &= pins(img, [
        (0x6F1A45E0, "push ebp"),
        (0x6F1A45E4, "mov esi, ecx"),
        (0x6F1A45E6, "mov eax, dword ptr [esi + 8]"),
        (0x6F1A45F1, "push 0x6fb7a270"),
        (0x6F1A45F7, "call 0x6f1205ce"),
        (0x6F1A45FC, "test byte ptr [ebp + 8], 1"),
        (0x6F1A4606, "push 0x6f950b70"),
        (0x6F1A460C, "call 0x6f1205ce"),
        (0x6F1A4611, "mov eax, esi"),
        (0x6F1A4615, "ret 4"),
    ], "s7:stations45e0")
    ok &= three_zero(img, 0x6F1A45E0, "s7:tz45e0")
    ok &= extent(img, 0x6F1A4560, 0x6F1A4595, 21, "s7:ext4560")
    ok &= extent(img, 0x6F1A45A0, 0x6F1A45D5, 21, "s7:ext45a0")
    ok &= pins(img, [
        (0x6F1A4566, "lea ecx, [esi + 0x1c]"),
        (0x6F1A4570, "call 0x6f1a4020"),
        (0x6F1A45A6, "lea ecx, [esi + 0x1c]"),
        (0x6F1A45B0, "call 0x6f1a40b0"),
    ], "s7:fullform_4560_45a0")
    w("  45e0 [45e0,4618) 23 条＝[esi+8] \".H\"→#403→flag&1→\"delete\"·三通道零＝%s；"
      "4560/45a0 全形复钉（3ea0@4569/45a9→条目体 4020/40b0→\"delete\"＝事实㊹）＝%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok else "MISMATCH"))
    return ok


# ------------------------------------------------- S8 伴生件
def iat_stub(img, va):
    b = img.r(va, 6)
    if b[0] == 0xFF and b[1] == 0x25:
        slot = struct.unpack_from("<I", b, 2)[0]
        return slot
    return None


def run_s8(img):
    w("== S8 事实52 伴生三件＝47f0/50d0/65c0＋IAT 三桩＋cstr 五件 ==")
    ok = extent(img, 0x6F1A47F0, 0x6F1A4829, 21, "s8:ext47f0")
    ok &= pins(img, [
        (0x6F1A47F0, "push ebp"),
        (0x6F1A47F3, "mov eax, dword ptr [ebp + 8]"),
        (0x6F1A47F6, "cmp eax, 0x10"),
        (0x6F1A47F9, "jae 0x6f1a4819"),
        (0x6F1A47FB, "lea ecx, [eax - 1]"),
        (0x6F1A47FE, "and ecx, eax"),
        (0x6F1A4802, "mov eax, ecx"),
        (0x6F1A4809, "jne 0x6f1a4802"),
        (0x6F1A480B, "mov ecx, 1"),
        (0x6F1A4812, "cmovb eax, ecx"),
        (0x6F1A4816, "ret 4"),
        (0x6F1A4819, "mov dword ptr [ecx + 0xc], 0x10"),
        (0x6F1A4820, "mov eax, 0x10"),
        (0x6F1A4826, "ret 4"),
    ], "s8:stations47f0")
    ok &= call_eq(img, 0x6F1A47F0, [0x6F1A50F6, 0x6F1A65E1], [], "s8:census47f0")
    ok &= extent(img, 0x6F1A50D0, 0x6F1A5182, 69, "s8:ext50d0")
    ok &= pins(img, [
        (0x6F1A50D0, "push ebp"),
        (0x6F1A50DA, "cmp esi, dword ptr [edi + 4]"),
        (0x6F1A50DD, "jb 0x6f1a517c"),
        (0x6F1A50E4, "lea ebx, [esi + 1]"),
        (0x6F1A50EB, "mov eax, dword ptr [edi + 0xc]"),
        (0x6F1A50F6, "call 0x6f1a47f0"),
        (0x6F1A5102, "div dword ptr [ebp + 8]"),
        (0x6F1A5115, "call 0x6f1a61c0"),
        (0x6F1A5135, "call 0x6f7716ba"),
        (0x6F1A5157, "mov dword ptr [eax], 0"),
        (0x6F1A5178, "mov dword ptr [edi + 4], ebx"),
        (0x6F1A517F, "ret 8"),
    ], "s8:stations50d0")
    ok &= call_eq(img, 0x6F1A50D0, [0x6F1A4636, 0x6F1A4716], [], "s8:census50d0")
    ok &= extent(img, 0x6F1A65C0, 0x6F1A6604, 32, "s8:ext65c0")
    ok &= pins(img, [
        (0x6F1A65C0, "push ebp"),
        (0x6F1A65CA, "add esi, dword ptr [edi + 4]"),
        (0x6F1A65CD, "cmp esi, dword ptr [edi]"),
        (0x6F1A65CF, "jbe 0x6f1a65fe"),
        (0x6F1A65D7, "mov ecx, dword ptr [edi + 0xc]"),
        (0x6F1A65E1, "call 0x6f1a47f0"),
        (0x6F1A65EC, "div ecx"),
        (0x6F1A65F9, "call 0x6f1a61c0"),
        (0x6F1A6601, "ret 8"),
    ], "s8:stations65c0")
    ok &= three_zero(img, 0x6F1A65C0, "s8:tz65c0")
    slot5ce = iat_stub(img, 0x6F1205CE)
    slot62e = iat_stub(img, 0x6F12062E)
    slot628 = iat_stub(img, 0x6F120628)
    ok &= slot5ce == 0x6F94E5C8 and slot62e == 0x6F94E67C and slot628 == 0x6F94E678
    check("s8:iat_slots", ok, "%s %s %s" % (hex(slot5ce or 0), hex(slot62e or 0),
                                            hex(slot628 or 0)))
    for va, want in [(0x6FB823D8, ".?AUCAnimList@@"),
                     (0x6FB824A4, ".?AUPROPARRAY@@"),
                     (0x6FB7A270, ".H"),
                     (0x6F950B70, "delete"),
                     (0x6F9518FC, "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\Storm\\H\\stpl.h")]:
        got = img.cstr(va, 96)
        ok &= got == want
        check("s8:cstr:%08x" % va, got == want, "got %r" % got)
    w("  47f0 [47f0,4829) 21 条双出口取幂体＋E8 恰 2 {50f6,65e1}＝%s；50d0 [50d0,5182) "
      "69 条 Reserve＋E8 恰 2 {4636∈4620, 4716∈4700}＝%s；65c0 [65c0,6604) 32 条 Grow＝%s；"
      "IAT 三桩 5ce→0x6f94e5c8(#403)／62e→0x6f94e67c(#405)／628→0x6f94e678(#401)＝%s；"
      "cstr 五件钉＝%s"
      % ("OK" if ok else "MISMATCH", "OK" if ok else "MISMATCH",
         "OK" if ok else "MISMATCH", "OK" if ok else "MISMATCH",
         "OK" if ok else "MISMATCH"))
    return ok


def main():
    img = Image(GAME_DLL)
    run_s0()
    run_s1()
    run_s2(img)
    run_s3(img)
    run_s4(img)
    run_s5(img)
    run_s6(img)
    run_s7(img)
    run_s8(img)
    total = len(CHECKS)
    failed = [c for c in CHECKS if not c[1]]
    mode = "WRITE" if WRITE else "CHECK"
    for name, okv, detail in failed:
        w("FAIL %s  %s" % (name, detail))
    w("")
    w("== %s 汇总 ==" % mode)
    w("checks=%d  passed=%d  failed=%d" % (total, total - len(failed), len(failed)))
    sha = hashlib.sha256(("\n".join(LINES) + "\n").encode("utf-8")).hexdigest()
    w("summary_sha256=%s" % sha)
    if WRITE:
        with open(SUMM, "wb") as f:
            f.write(("\n".join(LINES) + "\n").encode("utf-8"))
        print("written:", SUMM)
    print("checks=%d passed=%d failed=%d" % (total, total - len(failed), len(failed)))
    print("summary_sha256=%s" % sha)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
