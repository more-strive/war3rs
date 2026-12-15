# -*- coding: utf-8 -*-
"""E-0279⑫ 域 AUDIO-ALERT2-EV：FUN_6f36da30 警报标签站定位＝WayPoint 5 站全谱＋分派链与
批处理静默语义（2026-12-16，音频线轮 47 AUDIO-ALERT2-EV·死窗留盘件消化窗）。

前身窗 AUDIO-ALERT-EV（sess_fe31cf7b·同一面两次续跑未落库判死）留盘探针
probe_audio_alert_ev.py --check 144/0 本窗复证通过（摘要 sha256
e06df3fdf4eb83d1bcb065f27d43e76e7890cb8d3f47ddb2c8f98b58b5234a9e 与其留盘任务记录
所载一致）＝钉值与结论全量真字节复核后继承；本探针＝独立归档件（S1–S8 钉值继承＋
S9 站-宿主归属机械增强），前身留盘三件零触碰不提交。

消费面：audio 台账轮 45（SHOREBAND-EV）沿留移交⑥「FUN_6f36da30 警报标签站定位
（E-0279⑫ 域按需）」＝定位该体在 Game.dll 的宿主函数、调用语境与警报标签语义，
逐站字节钉。轮 46 沿留⑤原样接转同名面（AUDIO-WATER-SLK-EV 未取）＝本窗铺面。

查库先行（零 REA job）：
  - E-0134 增补 AUDIO-EV15 七宿主卡③：FUN_6f36da30 [0x6f36da30,0x6f36e00d) 0x5dd 体界与
    E8 上游恰 1 站 0x6f36e43d∈FUN_6f36e2d0（本探针 S5 复核）。
  - E-0279 增补② 标签表：WayPoint×5 站址 0x6f36dff1/e13c/e2b5/e63d/e898（站级语境本窗补）。
  - E-0279 增补①：FUN_6f33bc20 首参 ecx＝标签串；门=0x6fb694a4 bit3。
  - e0129-audio callers(FUN_6f33bc20)=36：0x6f36da30/0x6f36e010/0x6f36e480 三宿主成员 join。
  - e0264：FUN_6f363d50 目标指示环（站后尾调 join）；e0318：FUN_6f364120 单位指示器
    （UnitAddIndicator 域，ecx=[model+0x3bc]）；e0250：FUN_6f76fab0 基面高；e0235：
    FUN_6f771f7a=_libm_sse2_sqrt_precise；e0257：fourCC 0x73707269 位形读法；
    CTARGET-TAIL-EV R398（e0213 增补）：FUN_6f1b9690=CAgentPtr<CUnit> 借出体、
    FUN_6f667470='u3w+' id 源、FUN_6f037350 句柄双表取值。
  真空洞＝五站门控语境、FUN_6f36e010/e2d0/e480/e940/e8e0 体界、上游链（FUN_6f2754b0／
  FUN_6f34e780）、批处理静默语义、串内容、负结论三通道——本探针补面（前身窗取证，
  本窗继承归档）。

零桥 capstone 真字节（零 REA job、零进程、零视觉判读、零 crates、零 unicorn/执行台）：
  S1  六体界：FUN_6f36da30(A·0x5dd·and esp 对齐·无 SEH)／FUN_6f36e010(B·0x2bd·无 SEH)／
      FUN_6f36e2d0(D·0x1ad·SEH)／FUN_6f36e480(C·0x456·SEH)／FUN_6f36e8e0(0x55·非本族)／
      FUN_6f36e940(P·0x11f·SEH 批处理总装)——体摘要 sha256 钉＋尾字节钉。
  S2  WayPoint 串 0x6f98de68（.rdata 文件偏移 0x98d268）＝"WayPoint\\0\\0\\0\\0
      RallyIndicatorDst\\0\\0\\0RallyIndicatorSrc…"三连串；五站对（mov ecx,串址＋E8 bc20）
      逐站字节钉。
  S3  arg4 门站：三执行体五门 cmp dword ptr [ebp+0x14],0（837d1400）＋je 条件跳转逐字节。
  S4  站后尾调：A→FUN_6f363830（交互带可行走覆载查询包装体，AUDIO-EV15 卡①）；
      B→FUN_6f363d50 目标指示环（e0264）；C→FUN_6f364120 单位指示器（e0318）。
  S5  分派链：e2d0 分派站表（e480×2＋e010＋da30·'lag+' 0x2b61676c 门四件套＋FUN_6f651530/
      FUN_6f667290/FUN_6f697870/FUN_6f6690e0 门）；P 环站（push 0＋call e2d0）；P 上游三站
      （0x6f27558e/5a2∈FUN_6f2754b0 双臂·0x6f34eab3∈FUN_6f34e780 挂起清理 [esi+0x270] 旗）；
      批处理静默语义定谳（arg2 恒 0→执行体 arg4 恒 0→播音+视觉尾调恒跳过·槽更新照走）。
  S6  负结论三通道：五体 imm32 全文件 0 命中（无虚表/函数指针装载）＋E9 尾跳 0＋E8 直调
      计数 A=1/B=1/D=1/C=2/P=3/S=6。
  S7  常量钉：[0x6f95ac20]=(1,0,0) 单位向量·[0x6f97b4a0] 首元 10.0f·[0x6f95fe88] 首元
      7.0f（±7.0f 三点采样偏移）·[0x6f950d8c]=1.0f。
  S8  walkable 双面：A 头段可见性门 FUN_6f34f3a0(1)＋基面高 FUN_6f76fab0×4 站＋
      FUN_6f76e630 蹦床站（EV14 在档 join）＋[ebx+0x598]/+0x59c 256 槽环形表（stride 0x1c）。
  S9  站-宿主归属机械断言（AUDIO-ALERT2-EV 增强）：五站∈宿主体界＋D 分派四站∈D＋
      P 环站∈P＋P 上游三站∈两上游宿主＋六体界互不重叠升序。

用法：python -I evidence/parsers/probe_audio_alert2_ev.py [--write|--check]
（--gen＝开发期冻结值产出，非验证口径。）
"""
import hashlib
import os
import struct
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
GEN = "--gen" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-alert2-ev.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(GAME_DIR, "Game.dll")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

LINES = []
CHECKS = []
MISSING = object()
FRZ = {
    "body:A:6f36da30": (0x6f36da30, 0x6f36e00d, 349, "684d0188381a8ae3a534f3ef767f27af444907399a1fe75cb987352f69e4cc10"),
    "body:B:6f36e010": (0x6f36e010, 0x6f36e2cd, 225, "aa56c788cb202af697c86167994437136fc0e21124c6d118f65184f9c0cd2b40"),
    "body:D:6f36e2d0": (0x6f36e2d0, 0x6f36e47d, 137, "04443892321c3b7e6920fa28c385a3a4516451910dc319a826722c184b7514c8"),
    "body:C:6f36e480": (0x6f36e480, 0x6f36e8d6, 338, "6b924e8c1f82b0145f96f57fb624e7f5fa8686cc391b0d512102a1d55f4bba1b"),
    "body:S:6f36e8e0": (0x6f36e8e0, 0x6f36e935, 31, "c943ff42c98472f96455f8006606525fc060b5c671461336c31bec797e2bcd22"),
    "body:P:6f36e940": (0x6f36e940, 0x6f36ea5f, 81, "1add3b95398d3c3453899b5c9c9d8124e7f431b69c137cac77e04220f7b37aad"),
    "str:waypoint": b"WayPoint\x00\x00\x00\x00RallyIndicatorDst\x00\x00\x00RallyIndicatorSr",
}

BC20 = 0x6F33BC20
WAY_STR = 0x6F98DE68
FIVE = (
    (0x6F36DFEC, 0x6F36DFF1, "6f36da30"),
    (0x6F36E137, 0x6F36E13C, "6f36e010"),
    (0x6F36E2B0, 0x6F36E2B5, "6f36e010"),
    (0x6F36E638, 0x6F36E63D, "6f36e480"),
    (0x6F36E893, 0x6F36E898, "6f36e480"),
)
BODIES = (
    ("A:6f36da30", 0x6F36DA30, 0x6F36E00D),
    ("B:6f36e010", 0x6F36E010, 0x6F36E2CD),
    ("D:6f36e2d0", 0x6F36E2D0, 0x6F36E47D),
    ("C:6f36e480", 0x6F36E480, 0x6F36E8D6),
    ("S:6f36e8e0", 0x6F36E8E0, 0x6F36E935),
    ("P:6f36e940", 0x6F36E940, 0x6F36EA5F),
)


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def lit(v):
    if isinstance(v, bool) or v is None:
        return repr(v)
    if isinstance(v, int):
        return "0x%08x" % v if 0 <= v else str(v)
    return repr(v)


def frz(key, value):
    if GEN:
        print("FRZ[%r] = %s" % (key, lit(value)))
        return True
    exp = FRZ.get(key, MISSING)
    ok = exp == value
    check("frz:" + key, ok, "" if ok else "got %r exp %r" % (value, exp))
    return ok


def n(s):
    return s.replace(" ", "")


img = Image(GAME_DLL)
NAME, TVA, TVS, TRA, TRS = img.text
TEXT_LO, TEXT_HI = TVA, TVA + TVS


def ins(lo, hi):
    return [x for x in img.md.disasm(img.code(lo, hi - lo + 16), lo) if x.address < hi]


def body_sha(lo, hi):
    ls = ["%08x %s %s" % (x.address, x.mnemonic, x.op_str) for x in ins(lo, hi)]
    return len(ls), hashlib.sha256("\n".join(ls).encode()).hexdigest()


def tail_bytes(va, k):
    o = img.off(va)
    return img.data[o:o + k]


def pins(table, title, src=None):
    w("%s：" % title)
    if src is None:
        lo_all = min(t[0] for t in table) - 0x40
        hi_all = max(t[0] for t in table) + 0x40
        tbl = {x.address: (x.mnemonic, x.op_str, x.bytes.hex()) for x in ins(lo_all, hi_all)}
    else:
        tbl = {x.address: (x.mnemonic, x.op_str, x.bytes.hex())
               for x in ins(src[0], src[1])}
    for site, mnem, ops, bhex in table:
        got = tbl.get(site)
        ok = got is not None and got[0] == mnem and n(got[1]) == n(ops) and got[2] == bhex
        check("pin:%08x" % site, ok, "%s %s" % (got[0], got[1]) if got else "not-in-window")
        w("  站 %08x  %-8s %-28s [%s]%s" % (site, mnem, ops, bhex, "" if ok else "  [MISMATCH]"))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for blk in iter(lambda: f.read(1 << 20), b""):
            h.update(blk)
    return h.hexdigest()


def e8_scan(target_lo, target_hi, aligned=True):
    """全 .text E8 直调站（字节级 0xE8＋rel32 落界，线性全扫；aligned=站须为指令起点）。"""
    hits = []
    raw = img.data[TRA:TRA + TRS]
    for i in range(TRS - 5):
        if raw[i] == 0xE8:
            rel = struct.unpack_from("<i", raw, i + 1)[0]
            site = TEXT_LO + i
            tgt = site + 5 + rel
            if target_lo <= tgt < target_hi:
                if aligned and not is_aligned(site):
                    continue
                hits.append((site, tgt))
    return hits


_ALIGN_SET = None


def align_set():
    """指令起点并集＝六体＋两上游宿主的线性解码。"""
    global _ALIGN_SET
    if _ALIGN_SET is None:
        segs = [(lo, hi) for _, lo, hi in BODIES]
        segs.append((0x6F2754B0, 0x6F2755AE))
        segs.append((0x6F34E780, 0x6F34EAD4))
        s = set()
        for lo, hi in segs:
            s.update(x.address for x in ins(lo, hi))
        _ALIGN_SET = s
    return _ALIGN_SET


def is_aligned(site):
    return site in align_set()


def run_s0():
    w("== S0 哈希门 ==")
    g = sha256_file(GAME_DLL)
    we = sha256_file(WAR3_EXE)
    check("sha:game", g == GAME_SHA, g)
    check("sha:war3exe", we == WAR3_EXE_SHA, we)
    w("  Game.dll %s" % g)
    w("  War3.exe %s" % we)


def run_s1():
    w("== S1 六体界（体摘要 sha256＋尾字节） ==")
    for name, lo, hi in BODIES:
        cnt, sha = body_sha(lo, hi)
        frz("body:" + name, (lo, hi, cnt, sha))
        pro = tail_bytes(lo, 8).hex()
        w("  %s [%08x,%08x) %d 条·序言 %s·体摘要 sha256 %s…"
          % (name, lo, hi, cnt, pro, sha[:16]))
    # 尾字节：A/B/C ret 0x10·D ret 8·S ret 0xc·P ret 4（随后 cc pad）
    for name, va, tail in (
        ("A", 0x6F36E00A, "c21000"),
        ("B", 0x6F36E2CD, "c21000"),
        ("D", 0x6F36E47D, "c20800"),
        ("C", 0x6F36E8D3, "c21000"),
        ("S", 0x6F36E932, "c20c00"),
        ("P", 0x6F36EA5F, "c20400"),
    ):
        got = tail_bytes(va, len(tail) // 2).hex()
        check("tail:%s" % name, got == tail, "%s exp %s" % (got, tail))
        w("  %s 尾 %08x [%s]" % (name, va, got))
    padp = tail_bytes(0x6F36EA62, 13).hex()
    check("pad:P", padp == "cc" * 13, padp)
    w("  P 体后 pad [cc×13] %s" % padp)


def run_s2():
    w("== S2 WayPoint 串与五站 ==")
    o = img.off(WAY_STR)
    chunk = img.data[o:o + 48]
    frz("str:waypoint", chunk)
    w("  串 %08x（.rdata）48B: %r" % (WAY_STR, chunk))
    check("str:waypoint-prefix", chunk.startswith(b"WayPoint\0\0\0\0RallyIndicatorDst\0\0\0RallyIndicatorSr"),
          chunk[:20])
    w("  邻串 join：RallyIndicatorDst/%08x·RallyIndicatorSrc/%08x（偏移 +0xc/+0x20）"
      % (WAY_STR + 0xC, WAY_STR + 0x20))
    table = []
    for pre, site, host in FIVE:
        table.append((pre, "mov", "ecx, 0x6f98de68", "b968de986f"))
    pins([table[0]], "  站一 mov ecx,0x6f98de68（五站同址同串）：", src=(0x6F36DA30, 0x6F36E00D))
    pins(table[1:3], "  站二/三 mov ecx,0x6f98de68：", src=(0x6F36E010, 0x6F36E2CD))
    pins(table[3:5], "  站四/五 mov ecx,0x6f98de68：", src=(0x6F36E480, 0x6F36E8D6))
    table2 = []
    for pre, site, host in FIVE:
        rel = (BC20 - site - 5) & 0xFFFFFFFF
        table2.append((site, "call", "0x6f33bc20",
                       ("e8" + struct.pack("<I", rel).hex())))
    pins([table2[0]], "  站一 E8 call FUN_6f33bc20：", src=(0x6F36DA30, 0x6F36E00D))
    pins(table2[1:3], "  站二/三 E8 call FUN_6f33bc20：", src=(0x6F36E010, 0x6F36E2CD))
    pins(table2[3:5], "  站四/五 E8 call FUN_6f33bc20：", src=(0x6F36E480, 0x6F36E8D6))


def run_s3():
    w("== S3 arg4 门站（cmp [ebp+0x14],0＝三执行体五门） ==")
    pins([
        (0x6F36DFE4, "cmp", "dword ptr [ebp + 0x14], 0", "837d1400"),
        (0x6F36DFEA, "je", "0x6f36e004", "7418"),
    ], "  A 门站：", src=(0x6F36DA30, 0x6F36E00D))
    pins([
        (0x6F36E12D, "cmp", "dword ptr [ebp + 0x14], 0", "837d1400"),
        (0x6F36E131, "je", "0x6f36e2c7", "0f8490010000"),
        (0x6F36E2A8, "cmp", "dword ptr [ebp + 0x14], 0", "837d1400"),
        (0x6F36E2AE, "je", "0x6f36e2c7", "7417"),
    ], "  B 门站（两站同门）：", src=(0x6F36E010, 0x6F36E2CD))
    pins([
        (0x6F36E62E, "cmp", "dword ptr [ebp + 0x14], 0", "837d1400"),
        (0x6F36E632, "je", "0x6f36e8ab", "0f8473020000"),
        (0x6F36E88B, "cmp", "dword ptr [ebp + 0x14], 0", "837d1400"),
        (0x6F36E891, "je", "0x6f36e8ab", "7418"),
    ], "  C 门站（两站同门）：", src=(0x6F36E480, 0x6F36E8D6))


def run_s4():
    w("== S4 站后尾调（旗过门后） ==")
    pins([
        (0x6F36DFF6, "push", "dword ptr [esp + 0x24]", "ff742424"),
        (0x6F36DFFA, "mov", "ecx, dword ptr [esp + 0x50]", "8b4c2450"),
        (0x6F36DFFE, "push", "ebx", "53"),
        (0x6F36DFFF, "call", "0x6f363830", "e82c58ffff"),
    ], "  A 尾调（→6f363830 交互带可行走覆载查询包装体·AUDIO-EV15 卡①）：",
        src=(0x6F36DA30, 0x6F36E00D))
    pins([
        (0x6F36E141, "push", "0", "6a00"),
        (0x6F36E143, "push", "dword ptr [ebp + 8]", "ff7508"),
        (0x6F36E146, "mov", "ecx, ebx", "8bcb"),
        (0x6F36E148, "push", "edi", "57"),
        (0x6F36E149, "call", "0x6f363d50", "e8025cffff"),
        (0x6F36E2BA, "push", "0", "6a00"),
        (0x6F36E2BC, "push", "dword ptr [ebp + 8]", "ff7508"),
        (0x6F36E2BF, "mov", "ecx, esi", "8bce"),
        (0x6F36E2C1, "push", "edi", "57"),
        (0x6F36E2C2, "call", "0x6f363d50", "e8895affff"),
    ], "  B 尾调（→6f363d50 目标指示环·e0264 join）：", src=(0x6F36E010, 0x6F36E2CD))
    pins([
        (0x6F36E642, "mov", "ecx, esi", "8bce"),
        (0x6F36E644, "jmp", "0x6f36e8a0", "e957020000"),
        (0x6F36E89D, "mov", "ecx, dword ptr [ebp - 0x14]", "8b4dec"),
        (0x6F36E8A0, "push", "0", "6a00"),
        (0x6F36E8A2, "push", "dword ptr [ebp + 0x10]", "ff7510"),
        (0x6F36E8A5, "push", "edi", "57"),
        (0x6F36E8A6, "call", "0x6f364120", "e87558ffff"),
    ], "  C 尾调（→6f364120 单位指示器·e0318 UnitAddIndicator 域 join）：",
        src=(0x6F36E480, 0x6F36E8D6))


def run_s5():
    w("== S5 分派链与批处理静默语义 ==")
    pins([
        (0x6F36E385, "push", "dword ptr [ebp + 0xc]", "ff750c"),
        (0x6F36E38A, "push", "dword ptr [esi + 0x24]", "ff7624"),
        (0x6F36E38D, "push", "esi", "56"),
        (0x6F36E38E, "push", "eax", "50"),
        (0x6F36E38F, "call", "0x6f36e480", "e8ec000000"),
        (0x6F36E3A9, "push", "dword ptr [ebp + 0xc]", "ff750c"),
        (0x6F36E3AE, "push", "dword ptr [esi + 0x24]", "ff7624"),
        (0x6F36E3B1, "push", "esi", "56"),
        (0x6F36E3B2, "push", "eax", "50"),
        (0x6F36E3B3, "call", "0x6f36e010", "e858fcffff"),
        (0x6F36E3C9, "push", "dword ptr [ebp + 0xc]", "ff750c"),
        (0x6F36E3D7, "call", "0x6f36e480", "e8a4000000"),
        (0x6F36E3F6, "mov", "ecx, dword ptr [eax + 0x48]", "8b4848"),
        (0x6F36E3FC, "mov", "ecx, dword ptr [eax + 0x50]", "8b4850"),
        (0x6F36E402, "push", "dword ptr [eax + 0x24]", "ff7024"),
        (0x6F36E405, "push", "eax", "50"),
        (0x6F36E437, "lea", "eax, [ebp - 0x1c]", "8d45e4"),
        (0x6F36E43A, "mov", "ecx, edi", "8bcf"),
        (0x6F36E43C, "push", "eax", "50"),
        (0x6F36E43D, "call", "0x6f36da30", "e8eef5ffff"),
    ], "  FUN_6f36e2d0 分派臂（四 push 顺序＝执行体 [ebp+8..0x14]，arg4←[ebp+0xc]）：",
        src=(0x6F36E2D0, 0x6F36E47D))
    pins([
        (0x6F36E319, "cmp", "dword ptr [eax + 0xc], 0x2b61676c", "81780c6c67612b"),
        (0x6F36E320, "sete", "cl", "0f94c1"),
        (0x6F36E332, "cmp", "dword ptr [edx + 0x20], 0", "837a2000"),
    ], "  'lag+'（0x2b61676c）门四件套（FUN_6f037350→tag 门→[+0x20] 零门）：",
        src=(0x6F36E2D0, 0x6F36E47D))
    pins([
        (0x6F36EA10, "push", "0", "6a00"),
        (0x6F36EA12, "push", "dword ptr [ebp + esi*4 - 0x418]", "ffb4b5e8fbffff"),
        (0x6F36EA1B, "call", "0x6f36e2d0", "e8b0f8ffff"),
    ], "  FUN_6f36e940 批处理环（arg2 恒 0＝旗恒 0＝静默）：", src=(0x6F36E940, 0x6F36EA5F))
    pins([
        (0x6F275587, "mov", "ecx, dword ptr [esi + 0x3bc]", "8b8ebc030000"),
        (0x6F27558D, "push", "edi", "57"),
        (0x6F27558E, "call", "0x6f36e940", "e8ad930f00"),
        (0x6F27559A, "mov", "ecx, dword ptr [esi + 0x3bc]", "8b8ebc030000"),
        (0x6F2755A0, "push", "0", "6a00"),
        (0x6F2755A2, "call", "0x6f36e940", "e899930f00"),
        (0x6F275597, "ret", "4", "c20400"),
    ], "  FUN_6f2754b0 双臂（'lag+' 门＋FUN_6f651530 门过→e940(edi 记录)；败→e940(NULL)）：",
        src=(0x6F2754B0, 0x6F2755AE))
    pins([
        (0x6F34EA62, "cmp", "dword ptr [esi + 0x270], 0", "83be7002000000"),
        (0x6F34EA6D, "call", "0x6f272380", "e80e39f2ff"),
        (0x6F34EAB0, "push", "edi", "57"),
        (0x6F34EAB1, "mov", "ecx, ebx", "8bcb"),
        (0x6F34EAB3, "call", "0x6f36e940", "e888fe0100"),
        (0x6F34EAB8, "mov", "dword ptr [esi + 0x270], 0", "c7867002000000000000"),
        (0x6F34EAD3, "ret", "", "c3"),
    ], "  FUN_6f34e780 挂起清理（[esi+0x270] 旗门→FUN_6f272380 取记录→门→e940(edi)→清旗）：",
        src=(0x6F34E780, 0x6F34EAD4))
    pins([
        (0x6F27557C, "mov", "ecx, edi", "8bcf"),
        (0x6F27557E, "call", "0x6f651530", "e8adbf3d00"),
    ], "  FUN_6f2754b0 门站（FUN_6f651530）：", src=(0x6F2754B0, 0x6F2755AE))
    pins([
        (0x6F36E36C, "lea", "eax, [ebp - 0x34]", "8d45cc"),
        (0x6F36E370, "call", "0x6f667290", "e81b8f2f00"),
        (0x6F36E37C, "call", "0x6f697870", "e8ef943200"),
        (0x6F36E3C4, "call", "0x6f6690e0", "e817ad2f00"),
        (0x6F36E340, "call", "0x6f1fdc00", "e8bbf8e8ff"),
        (0x6F36E350, "call", "0x6f1fdb60", "e80bf8e8ff"),
        (0x6F36E35C, "call", "0x6f685640", "e8df723100"),
    ], "  e2d0 记录门协作者站（FUN_6f667290/6f697870/6f6690e0/6f1fdc00/6f1fdb60/6f685640）：",
        src=(0x6F36E2D0, 0x6F36E47D))


def run_s6():
    w("== S6 负结论三通道 ==")
    targets = {lo: name for name, lo, hi in BODIES}
    imm_hits = {lo: [] for lo in targets}
    pat_cache = {lo: struct.pack("<I", lo) for lo in targets}
    for lo, pat in pat_cache.items():
        i = img.data.find(pat)
        while i >= 0:
            imm_hits[lo].append(i)
            i = img.data.find(pat, i + 1)
    for lo, name in sorted(targets.items()):
        cnt = len(imm_hits[lo])
        check("neg:imm32:%s" % name, cnt == 0, "%d hits" % cnt)
        w("  imm32 全文件 0x%08x（%s）：%d 命中＝无虚表/函数指针装载" % (lo, name, cnt))
    raw = img.data[TRA:TRA + TRS]
    e9_hits = {lo: 0 for lo in targets}
    for i in range(TRS - 5):
        if raw[i] == 0xE9:
            rel = struct.unpack_from("<i", raw, i + 1)[0]
            site = TEXT_LO + i
            tgt = site + 5 + rel
            if tgt in e9_hits:
                e9_hits[tgt] += 1
    for lo, cnt in sorted(e9_hits.items()):
        check("neg:e9:%08x" % lo, cnt == 0, "%d hits" % cnt)
        w("  E9 尾跳 0x%08x：%d 命中" % (lo, cnt))
    for name, lo, hi in BODIES:
        hits = e8_scan(lo, hi, aligned=False)
        expect = {
            "A:6f36da30": [0x6F36E43D],
            "B:6f36e010": [0x6F36E3B3],
            "D:6f36e2d0": [0x6F36E3EA, 0x6F36E41B, 0x6F36EA1B],
            "C:6f36e480": [0x6F36E38F, 0x6F36E3D7],
            "S:6f36e8e0": [0x6F36197E, 0x6F361996, 0x6F369013, 0x6F36902B, 0x6F36FF4E, 0x6F36FFCE],
            "P:6f36e940": [0x6F27558E, 0x6F2755A2, 0x6F34EAB3, 0x6F36E9E2],
        }[name]
        got_sites = [s for s, t in hits]
        ok = got_sites == expect
        check("neg:e8count:%s" % name, ok,
              "%r exp %r" % (got_sites, expect))
        note = ""
        if name == "D:6f36e2d0":
            note = "（0x6f36e3ea/0x6f36e41b＝字节巧合·非指令起点——真站 0x6f36ea1b∈P 线性解码）"
        if name == "P:6f36e940":
            note = "（0x6f36e9e2＝'mov [ebp-0x18],0' disp8 位形字节巧合——真站前三∈FUN_6f2754b0/FUN_6f34e780）"
        w("  E8 直调 %s：%d 站 %s%s" % (name, len(hits),
          ", ".join("%08x→%08x" % h for h in hits), note))


def run_s7():
    w("== S7 常量钉 ==")
    for va, fmt, expect, tag in (
        (0x6F95AC20, "<4f", (1.0, 0.0, 0.0, 0.0), "单位 X 向量（A 旗臂 movaps 源）"),
        (0x6F97B4A0, "<4f", (10.0, 30.0, 60.0, 600.0), "A 采样点 x−10.0f 首元"),
        (0x6F95FE88, "<4f", (7.0, 127.5, 0.2, 0.0), "A 三点采样 ±7.0f 首元"),
        (0x6F950D8C, "<1f", (1.0,), "sqrt 归一化除数（EV21 join）"),
    ):
        o = img.off(va)
        got = struct.unpack_from(fmt, img.data, o)
        ok = all(abs(a - b) < 1e-6 for a, b in zip(got, expect))
        check("const:%08x" % va, ok, "%r exp %r" % (got, expect))
        w("  [%08x] %r＝%s" % (va, got, tag))


def run_s8():
    w("== S8 walkable 双面（A 头段）＋环形槽域 ==")
    pins([
        (0x6F36DA3D, "xor", "edx, edx", "33d2"),
        (0x6F36DA47, "lea", "ecx, [edx + 1]", "8d4a01"),
        (0x6F36DA4A, "call", "0x6f34f3a0", "e85119feff"),
        (0x6F36DA8A, "call", "0x6f76fab0", "e821204000"),
        (0x6F36DABD, "call", "0x6f76e630", "e86e0b4000"),
        (0x6F36DAC2, "test", "eax, eax", "85c0"),
        (0x6F36DB19, "call", "0x6f361f90", "e87244ffff"),
        (0x6F36DAF9, "and", "eax, 0xff", "25ff000000"),
        (0x6F36DBB5, "call", "0x6f3b4aa0", "e8e66e0400"),
        (0x6F36DB31, "mov", "dword ptr [edi + 0x10], 1", "c7471001000000"),
    ], "  A 头段站（可见性门→基面高→上覆物蹦床→旗阈→环形槽条目→vt+0x3c0 位置→武装旗）：",
        src=(0x6F36DA30, 0x6F36E00D))
    pins([
        (0x6F36E5B2, "call", "0x6f361f90", "e8d939ffff"),
        (0x6F36E5B7, "mov", "dword ptr [ebx + 0x10], 1", "c7431001000000"),
        (0x6F36E626, "add", "ecx, 0x18", "83c118"),
        (0x6F36E629, "call", "0x6f360800", "e8d221ffff"),
    ], "  C 环形槽域站（命中 [槽+0xc]==edi→[槽+0x18] 方法 FUN_6f360800；miss→新槽武装旗 1）：",
        src=(0x6F36E480, 0x6F36E8D6))
    pins([
        (0x6F36E128, "call", "0x6f360800", "e8d326ffff"),
    ], "  B 环形槽域站：", src=(0x6F36E010, 0x6F36E2CD))


def run_s9():
    w("== S9 站-宿主归属机械断言（AUDIO-ALERT2-EV 增强） ==")
    body_lo = {lo: (lo, hi) for _, lo, hi in BODIES}
    # 五站∈宿主体界
    for pre, site, host in FIVE:
        lo = int(host, 16)
        hi = body_lo[lo][1]
        ok = lo <= site < hi
        check("s9:site:%08x" % site, ok, "%08x not in [%08x,%08x)" % (site, lo, hi))
        w("  站对 %08x∈%s [%08x,%08x)＝%s" % (site, host, lo, hi, "OK" if ok else "MISMATCH"))
    # D 分派四站∈D 体界＋P 环站∈P 体界
    d_lo, d_hi = body_lo[0x6F36E2D0]
    p_lo, p_hi = body_lo[0x6F36E940]
    for site in (0x6F36E38F, 0x6F36E3B3, 0x6F36E3D7, 0x6F36E43D):
        ok = d_lo <= site < d_hi
        check("s9:dispatch:%08x" % site, ok, "not in D body")
        w("  D 分派站 %08x∈D＝%s" % (site, "OK" if ok else "MISMATCH"))
    ok = p_lo <= 0x6F36EA1B < p_hi
    check("s9:ploop:6f36ea1b", ok, "not in P body")
    w("  P 环站 6f36ea1b∈P＝%s" % ("OK" if ok else "MISMATCH"))
    # P 上游三站∈两上游宿主
    ok = 0x6F2754B0 <= 0x6F27558E < 0x6F2755AE and 0x6F2754B0 <= 0x6F2755A2 < 0x6F2755AE
    check("s9:upstream:6f2754b0", ok, "not in FUN_6f2754b0")
    w("  P 上游站 6f27558e/6f2755a2∈FUN_6f2754b0＝%s" % ("OK" if ok else "MISMATCH"))
    ok = 0x6F34E780 <= 0x6F34EAB3 < 0x6F34EAD4
    check("s9:upstream:6f34e780", ok, "not in FUN_6f34e780")
    w("  P 上游站 6f34eab3∈FUN_6f34e780＝%s" % ("OK" if ok else "MISMATCH"))
    # 六体界互不重叠升序
    bounds = sorted((lo, hi, name) for name, lo, hi in BODIES)
    ok2 = all(bounds[i][1] <= bounds[i + 1][0] for i in range(len(bounds) - 1))
    check("s9:disjoint", ok2, str([(nm, hex(l), hex(h)) for l, h, nm in bounds]))
    w("  六体界互不重叠升序＝%s" % ("OK" if ok2 else "MISMATCH"))


def main():
    if not GEN and not WRITE and "--check" not in sys.argv:
        print("usage: probe_audio_alert2_ev.py [--write|--check] [--gen]")
        return 2
    run_s0()
    run_s1()
    run_s2()
    run_s3()
    run_s4()
    run_s5()
    run_s6()
    run_s7()
    run_s8()
    run_s9()
    text = "\n".join(LINES) + "\n"
    if GEN:
        return 0
    reds = [c for c in CHECKS if not c[1]]
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d lines)" % (SUMM, len(LINES)))
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    for c in reds:
        print("RED %s %s" % (c[0], c[2]))
    return 1 if reds else 0


if __name__ == "__main__":
    sys.exit(main())
