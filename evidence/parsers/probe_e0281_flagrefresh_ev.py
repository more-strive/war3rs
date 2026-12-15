# -*- coding: utf-8 -*-
r"""E-0281 旗刷新域消费按需件（2026-12-16，音频线轮 56 E0281-FLAGREFRESH-EV＝AUDIO-TAIL-EV
续棒接续刀自改名先例；消费轮 55 沿留②；零桥 capstone＋PE 直读通道）。

任务面（audio 台账轮 55 沿留②＝e0281 域件）＝①FUN_6f7596b0 虚分派槽宿主 vtable/COL
类名归属②FUN_6f7597c3 尾段（bit24 置位支）③FUN_6f759200 全体级。

查库先行（零 REA job·命中即引用）：
  - e0229 L481：vt+0x64=FUN_6f74eaa0（插入后转移）＝本窗槽对合 join。
  - e0281 事实C：FUN_6f753820=CDoodads vt+0xbc＝本窗槽对合 join。
  - e0249 事实E：FUN_6f75e4b0 `MOV ECX,[EDI+0xf8]`=CDoodads+0xf8=CDestructableDB
    ＝轮 55 定谳C [mgr+0xf8] 门 join。
  - e0229 勘误三：doo 记录 0x188 步长 +0x84 旗标域＝轮 55 bit24 域同构互证。
  真空洞＝旗刷新域三件全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-16 E0281-FLAGREFRESH-EV 节）：
  A. FUN_6f7596b0 槽宿主＝**CDoodads::vftable 基 0x6fa59c7c（[-1]→COL 0x6facbc4c
     →TD 0x6fbb4460＝'.?AVCDoodads@@'·td 字段=绝对 VA 形）**，槽 vt+0x70（idx 28）；
     槽对合双证＝vt+0x64=FUN_6f74eaa0（e0229）＋vt+0xbc=FUN_6f753820（e0281 事实C）
     ＝mgr=CDoodads 单例闭合（轮 55 [mgr+0xf8]=CDestructableDB join 兑现）；
     vftable 写方两站＝`mov dword [esi],0x6fa59c7c`（c7 06·站 VA 0x6f74a893/
     0x6f74bedc＝ctor 域）；vtable 区三段式＝[0x6fa59c7c,0x6fa59e18) CDoodads
     →CClippable（基 0x6fa59e1c·TD '.?AVCClippable@@'）→CBlightPuffs（基
     0x6fa59e48·TD '.?AVCBlightPuffs@@'）。
  B. FUN_6f7596b0 体尾段（[0x6f7596b0,0x6f7597db)·ret 4）＝bit24 置位支尾＝
     vt+0x38 虚调（rec,0）＋call FUN_6f74dfb0（轮 55 整覆写站 0x6f74e073 宿主
     ＝旗重写助写体 join）。
  C. FUN_6f759200＝**CBlightPuffs::vftable（基 0x6fa59e48）vt+0x28（idx 10）**
     ＝装饰物（荒地菌烟）动画状态推进体（[0x6f759200,0x6f75929a) 50 条·ret 4）：
     rec+0x150 状态域三分派——state0：FUN_6f6f1f50([rec+0x58],'birth',0,0) 失败
     →FUN_6f6f21e0([rec+0x58],'stand',0,0,0)→[rec+0x150]=1；state1：[rec+0x148]
     （寿命计时·e0298 FUN_6f74d290 init 0 join）>[rec+0x14c]（生命域）→
     FUN_6f6f1f50('death')→[rec+0x150]=2·否则 FUN_6f6f21e0('stand')；state2
     （终态）：and dword [rec+0x84],0xfeffffff＝**bit24 死态旗复位**（站
     0x6f759218 类属精化＝CBlightPuffs 动画终态支·轮 55 登记不翻原文）；
     动画名串字节钉＝0x6f98a388='birth'/0x6f98a390='death'/0x6f95b1a4='stand'。
  D. caller 通道＝FUN_6f759200 E8/E9 恰 0＋指针槽 VA 0x6fa59e70（槽值=
     FUN_6f759200）恰 1＝CBlightPuffs 虚分派；FUN_6f7596b0 同型（E8/E9=0＋槽
     0x6fa59cec·轮 55 已钉复证）。

方法论守恒：零桥 sweep 一律 img.r()/d[off()] 单次偏移（轮 55 双加 ra 缺陷教训
在档）；负结论前先核索引正确性。

零桥真字节（零 REA job、零进程、零视觉判读、零 crates、零 unicorn/执行台）：
  S0  Game.dll sha256 门。
  S1  CDoodads vtable 面：COL 字段＋TD 名字节钉＋三槽对合 join＋vftable 写方
      两站钉＋三段式边界（CClippable/CBlightPuffs TD 名）。
  S2  FUN_6f7596b0 尾段：体界（ret 0x6f7597d8 ret 4）＋四站钉＋vt+0x38 槽值。
  S3  FUN_6f759200：槽位（0x6fa59e70 槽值＋CBlightPuffs vt+0x28）＋体界
      （ret 0x6f759297 ret 4）＋状态机站级钉＋三动画名串字节钉。
  S4  caller 通道：FUN_6f759200/FUN_6f7596b0 E8/E9 恰 0＋指针槽恰 1。

用法：python -I evidence/parsers/probe_e0281_flagrefresh_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-flagrefresh-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def n(s):
    return s.replace(" ", "")


def off2va(img, o):
    for nm, v, vs, ra, rs in img.secs:
        if ra <= o < ra + rs:
            return v + (o - ra)
    return None


def pin(img, va, want):
    got = list(img.md.disasm(img.r(va, 16), va))[:1]
    got = n("%s %s" % (got[0].mnemonic, got[0].op_str)) if got else None
    ok = got == n(want)
    check("pin:%08x" % va, ok, "got %r want %r" % (got, n(want)))
    return ok


def e89_census(img, target):
    d = img.data
    _nm, tva, tvs, tra, trs = img.text
    hits = []
    for i in range(tra, tra + trs - 4):
        op = d[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if tva + (i - tra) + 5 + rel == target:
                hits.append(tva + (i - tra))
    return hits


def imm32_hits(img, val):
    d = img.data
    hits = []
    i = d.find(struct.pack("<I", val))
    while i >= 0:
        hits.append(i)
        i = d.find(struct.pack("<I", val), i + 1)
    return hits


VT_CD = 0x6FA59C7C      # CDoodads::vftable
COL_CD = 0x6FACBC4C
TD_CD = 0x6FBB4460
VT_CLIP = 0x6FA59E1C
COL_CLIP = 0x6FACBB74
TD_CLIP = 0x6FBB4210
VT_BP = 0x6FA59E48
COL_BP = 0x6FACBCD4
TD_BP = 0x6FBB4494
F_REFRESH = 0x6F7596B0  # FUN_6f7596b0 CDoodads vt+0x70
F_STATE = 0x6F759200    # FUN_6f759200 CBlightPuffs vt+0x28


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1():
    img = Image(GAME_DLL)
    d = img.data
    w("== S1 CDoodads::vftable 面（FUN_6f7596b0 槽宿主归属）==")
    col_ptr = img.u32(VT_CD - 4)
    ok1 = col_ptr == COL_CD
    check("s1:vftable_col_ptr", ok1, "%08x" % col_ptr)
    fo_col = img.off(COL_CD)
    sig, offs, cdo, td_rva, chd_rva = struct.unpack_from("<IiIII", d, fo_col)
    ok2 = sig == 0 and td_rva == TD_CD
    check("s1:col_fields", ok2, "sig=%08x td=%08x" % (sig, td_rva))
    tdo = img.off(TD_CD)
    nm = d[tdo + 8:tdo + 8 + 32]
    z = nm.find(b"\x00")
    name = nm[:z].decode("latin1")
    ok3 = name == ".?AVCDoodads@@"
    check("s1:td_name", ok3, name)
    w("  vtable 基 0x6fa59c7c：[-1]→COL 0x6facbc4c（sig=0·td 绝对 VA 0x6fbb4460）＝%s"
      % ("OK" if ok1 and ok2 else "MISMATCH"))
    w("  TD 名＝'%s'＝%s" % (name, "OK" if ok3 else "MISMATCH"))
    j1 = img.u32(VT_CD + 0x64)
    j2 = img.u32(VT_CD + 0xBC)
    ok4 = j1 == 0x6F74EAA0
    ok5 = j2 == 0x6F753820
    check("s1:join_vt64", ok4, "%08x" % j1)
    check("s1:join_vtbc", ok5, "%08x" % j2)
    s70 = img.u32(VT_CD + 0x70)
    ok6 = s70 == F_REFRESH
    check("s1:refresh_vt70", ok6, "%08x" % s70)
    w("  槽对合双证＝vt+0x64=FUN_6f74eaa0（e0229 join）＝%s／vt+0xbc=FUN_6f753820"
      "（e0281 事实C join）＝%s" % ("OK" if ok4 else "MISMATCH", "OK" if ok5 else "MISMATCH"))
    w("  FUN_6f7596b0＝CDoodads vt+0x70（idx 28）＝%s ⇒ mgr=CDoodads 单例闭合"
      % ("OK" if ok6 else "MISMATCH"))
    hits = imm32_hits(img, VT_CD)
    vas = sorted(off2va(img, h) for h in hits)
    ok7 = len(hits) == 2 and vas == [0x6F74A893, 0x6F74BEDC]
    ctx_ok = all(d[h - 2:h] == b"\xc7\x06" for h in hits)
    check("s1:vftable_writers", ok7 and ctx_ok,
          "vas=%s ctx=%s" % ([hex(x) for x in vas], ctx_ok))
    w("  vftable 写方两站＝mov dword [esi],0x6fa59c7c（c7 06 前缀）站 VA %s＝%s（ctor 域）"
      % ([hex(x) for x in vas], "OK" if ok7 and ctx_ok else "MISMATCH"))
    # vtable extent & boundaries
    bad = []
    for va in range(VT_CD, VT_CLIP, 4):
        val = img.u32(va)
        if not (0x6F001000 <= val < 0x6F94E000):
            bad.append((hex(va), "%08x" % val))
    ok8 = bad == [(hex(VT_CLIP - 4), "%08x" % COL_CLIP)]
    check("s1:extent_cdoodads", ok8, str(bad))
    nm_clip = d[img.off(TD_CLIP) + 8:img.off(TD_CLIP) + 8 + 32]
    nm_bp = d[img.off(TD_BP) + 8:img.off(TD_BP) + 8 + 32]
    ok9 = nm_clip[:nm_clip.find(b"\x00")] == b".?AVCClippable@@"
    ok10 = nm_bp[:nm_bp.find(b"\x00")] == b".?AVCBlightPuffs@@"
    check("s1:td_clippable", ok9, nm_clip[:24])
    check("s1:td_blightpuffs", ok10, nm_bp[:24])
    w("  三段式＝CDoodads [0x6fa59c7c,0x6fa59e18) 全 .text＝%s／CClippable 基 "
      "0x6fa59e1c TD '.?AVCClippable@@'＝%s／CBlightPuffs 基 0x6fa59e48 TD "
      "'.?AVCBlightPuffs@@'＝%s" % ("OK" if ok8 else "MISMATCH",
                                    "OK" if ok9 else "MISMATCH", "OK" if ok10 else "MISMATCH"))


def run_s2():
    img = Image(GAME_DLL)
    d = img.data
    w("== S2 FUN_6f7596b0 尾段（bit24 置位支）==")
    pins = [
        (0x6F7597C3, "mov eax, dword ptr [edi]"),
        (0x6F7597CA, "call dword ptr [eax + 0x38]"),
        (0x6F7597D0, "call 0x6f74dfb0"),
        (0x6F7597D8, "ret 4"),
    ]
    allok = all(pin(img, va, want) for va, want in pins)
    w("  尾段四站钉（vt+0x38 虚调(rec,0)＋call FUN_6f74dfb0＝轮 55 整覆写宿主 join＋ret 4）＝%s"
      % ("OK" if allok else "MISMATCH"))
    nxt = img.u32(VT_CD + 0x38)
    check("s2:vt38_slot", nxt == 0x6F74E860, "%08x" % nxt)
    w("  CDoodads vt+0x38 槽值＝0x%08x" % nxt)
    # body end cc（ret 4＝c2 04 00 三字节·体尾 0x6f7597db）
    o = img.off(0x6F7597DB)
    ok = d[o:o + 2] == b"\xcc\xcc"
    check("s2:body_end_cc", ok, d[o:o + 2].hex())
    w("  体界＝[0x6f7596b0,0x6f7597db)（ret 4 尾随 int3×2）＝%s" % "OK" if ok else "  体界＝MISMATCH")


def run_s3():
    img = Image(GAME_DLL)
    d = img.data
    w("== S3 FUN_6f759200＝CBlightPuffs vt+0x28 动画状态推进体 ==")
    slot = img.u32(0x6FA59E70)
    ok1 = slot == F_STATE
    check("s3:slot_value", ok1, "%08x" % slot)
    cont = True
    for va in range(VT_BP, 0x6FA59E74, 4):
        val = img.u32(va)
        if not (0x6F001000 <= val < 0x6F94E000):
            cont = False
    check("s3:bp_extent_cont", cont, "")
    idx = (0x6FA59E70 - VT_BP) // 4
    ok2 = idx == 10
    check("s3:slot_idx10", ok2, "idx=%d" % idx)
    w("  槽 0x6fa59e70 槽值=FUN_6f759200＝%s／CBlightPuffs 基 0x6fa59e48 槽带全 .text＝%s"
      "／槽位 vt+0x28（idx 10）＝%s" % ("OK" if ok1 else "MISMATCH",
                                       "OK" if cont else "MISMATCH", "OK" if ok2 else "MISMATCH"))
    pins = [
        (0x6F759200, "push ebp"),
        (0x6F759207, "mov eax, dword ptr [esi + 0x150]"),
        (0x6F759218, "and dword ptr [esi + 0x84], 0xfeffffff"),
        (0x6F759227, "mov eax, dword ptr [esi + 0x148]"),
        (0x6F759234, "cmp eax, dword ptr [esi + 0x14c]"),
        (0x6F75923C, "mov edx, 0x6f98a390"),
        (0x6F759241, "call 0x6f6f1f50"),
        (0x6F759246, "mov dword ptr [esi + 0x150], 2"),
        (0x6F759257, "mov edx, 0x6f95b1a4"),
        (0x6F75925C, "call 0x6f6f21e0"),
        (0x6F759269, "mov edx, 0x6f98a388"),
        (0x6F759272, "call 0x6f6f1f50"),
        (0x6F75927E, "mov edx, 0x6f95b1a4"),
        (0x6F75928B, "mov dword ptr [esi + 0x150], 1"),
        (0x6F759297, "ret 4"),
    ]
    allok = all(pin(img, va, want) for va, want in pins)
    check("s3:body_pins", allok, "15 站")
    w("  状态机 15 站级钉＝%s（state0 birth/stand→1／state1 [0x148]>[0x14c]→death→2·"
      "否则 stand／state2 终态清 bit24）" % ("OK" if allok else "MISMATCH"))
    for sva, want in ((0x6F98A388, b"birth"), (0x6F98A390, b"death"), (0x6F95B1A4, b"stand")):
        raw = img.r(sva, len(want) + 1)
        ok = raw == want + b"\x00"
        check("s3:str_%08x" % sva, ok, repr(raw))
        w("  动画名串 %08x＝%r＝%s" % (sva, want.decode(), "OK" if ok else "MISMATCH"))
    o = img.off(0x6F75929A)
    ok3 = d[o:o + 2] == b"\xcc\xcc"
    check("s3:body_end_cc", ok3, d[o:o + 2].hex())
    w("  体界＝[0x6f759200,0x6f75929a)（50 条·ret 4 尾随 int3×2）＝%s"
      % "OK" if ok3 else "  体界＝MISMATCH")
    w("  ⇒ 类属精化＝轮 55 复位站 0x6f759218 宿主＝CBlightPuffs 动画终态支"
      "（登记不翻原文·本节为类属补面）")


def run_s4():
    img = Image(GAME_DLL)
    w("== S4 caller 通道 ==")
    for f, label in ((F_STATE, "FUN_6f759200"), (F_REFRESH, "FUN_6f7596b0")):
        e8 = e89_census(img, f)
        ok = len(e8) == 0
        check("s4:e8_zero_%08x" % f, ok, str([hex(x) for x in e8]))
        w("  %s E8/E9 恰 0＝%s" % (label, "OK" if ok else "MISMATCH"))
    hits = imm32_hits(img, F_STATE)
    vas = sorted(off2va(img, h) for h in hits)
    ok = len(hits) == 1 and vas == [0x6FA59E70]
    check("s4:state_slot", ok, str([hex(x) for x in vas]))
    w("  FUN_6f759200 指针槽恰 1＝VA %s＝CBlightPuffs vt+0x28 虚分派＝%s"
      % ([hex(x) for x in vas], "OK" if ok else "MISMATCH"))
    hits2 = imm32_hits(img, F_REFRESH)
    vas2 = sorted(off2va(img, h) for h in hits2)
    ok2 = vas2 == [0x6FA59CEC]
    check("s4:refresh_slot", ok2, str([hex(x) for x in vas2]))
    w("  FUN_6f7596b0 指针槽恰 1＝VA 0x6fa59cec＝CDoodads vt+0x70（轮 55 复证）＝%s"
      % "OK" if ok2 else "  FUN_6f7596b0 指针槽＝MISMATCH")


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_flagrefresh_ev.py [--write|--check]")
        return 2
    run_s0()
    run_s1()
    run_s2()
    run_s3()
    run_s4()
    text = "\n".join(LINES) + "\n"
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
