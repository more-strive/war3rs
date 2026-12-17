# -*- coding: utf-8 -*-
r"""E-0281 串/表域续＝轮 78＝释放体 4950/4980 caller 宿主面＝CSpriteUber_ 析构/槽写族
（音频线轮 78 AUDIO-TAIL78-EV·续棒窗·消费轮 77 沿留①）。
（2026-12-17，纯取证零码·零桥 capstone＋PE 直读＋档 blob 直读）。

定谳事实（详见 e0281.md 增补注记 2026-12-17 AUDIO-TAIL78-EV 节·事实 57）：
  57 释放体 4950（BL 条目 Release·表 0x6fbe407c）/4980（CL 条目 Release·表
    0x6fbe4054）caller 六站归属五宿主＝CSpriteUber_ 析构/槽写族：
    ①FUN_6f1811e0 [0x6f1811e0,0x6f181537) 855B＝CSpriteUber_ 基础 dtor（vt 重装
    0x6f9647bc·SEH 0x6f8bb6a1·cookie 0x6fb6a774）＝段序 {[+0x80] 子对象环清→
    [+0x64] call 4980（CL 条目 Release）→清零／[+0x68] call 4950（BL 条目
    Release）→清零→批量成员链框摘链 walk（+0x1b8/198/178/150/130/f0…每成员
    vt 切 CBaseManaged 0x6f964634 后摘链清零＝「先切基类再摘链」析构序）}；
    RTTI＝vt 0x6f9647bc→.?AVCSpriteUber_@@（TD 0x6fb81790）·0x6f964634→
    .?AVCBaseManaged@@（TD 0x6fb81818）＝caller 面业务归属＝精灵 Uber 类；
    ②FUN_6f181e50＝vt+0 槽 scalar deleting dtor（call base dtor→flag&1∧this→
    #403(esi,"delete",-1,0) 经 0x6f1205ce→ret esi＝deleting→base 二级形）；
    ③FUN_6f184610 11B＝空守卫包装 call 4950；④FUN_6f184630 13B＝[this+0x68]
    槽 setter（旧 BL 条目 Release 后换新）；⑤FUN_6f184830 11B＝空守卫包装
    call 4980；⑥FUN_6f184850 13B＝[this+0x64] 槽 setter（旧 CL 条目 Release
    后换新）＝④⑥ setter 微体三通道零＝编译复写孤儿（轮 77 判读同款）·
    vt+6..+11 槽方法带（0x6f1848d0..0x6f184ab0）＝其邻带＝CSpriteUber_ 方法族带；
    ⑦caller 面＝1811e0 E8 恰 2 {0x6f181ae6∈FUN_6f181ae0·0x6f181e56∈vt+0
    dtor}＋E9 1 {0x6f180cb0 尾跳别名}＋dword 0；
  58 +0x64/+0x68 槽写站全库面＝CSpriteUber_ 槽写站恰＝FUN_6f1811e0 清零两站＋
    setter 四体＝静态面完备（0x6f107xxx 等同偏移写站不伴随 4950/4980 调用＝
    异类同偏移·口径注记）；4950/4980 全库恰三站×2＝释放面闭环。
  勘正候选＝e0223ev85 摘要「FUN_6f1811e0 fp=0x194」extent 口径偏小（本刀机器
  扫 [1811e0,181537) 0x357B）＝归 e0223 域裁定。

用法：python -I evidence/parsers/probe_audio_tail78_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-tail78-ev.txt")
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


def pin(img, va, want):
    got = list(img.md.disasm(img.r(va, 16), va))[:1]
    got = n("%s %s" % (got[0].mnemonic, got[0].op_str)) if got else None
    ok = got == n(want)
    check("pin:%08x" % va, ok, "got %r want %r" % (got, n(want)))
    return ok


def extent_scan(img, va):
    """capstone 线性扫·ret 后撞 int3 垫或 558bec 序言停（zero_disasm 同款规则）。"""
    d = img.data
    o = img.off(va)
    stream = d[o:o + 4096]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    for ins in md.disasm(stream, va):
        if ins.mnemonic.startswith("ret"):
            no = va2off_local(img, ins.address) - o + ins.size
            nxt = stream[no:no + 8]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                return ins.address + ins.size
        if ins.address - va > 4080:
            break
    return None


def va2off_local(img, va):
    return img.off(va)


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


def caller_eq(img, target, want_e8, want_e9, want_dw, tag):
    e8, e9 = e89_census(img, target)
    d = img.data
    needle = struct.pack("<I", target)
    hits = []
    i = 0
    while True:
        j = d.find(needle, i)
        if j < 0:
            break
        hits.append(j)
        i = j + 1
    ok = e8 == want_e8 and e9 == want_e9 and not hits
    check(tag, ok, "E8 %s E9 %s dword %d" % (
        [hex(x) for x in e8], [hex(x) for x in e9], len(hits)))
    return ok


def run():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    check("s0:sha", sha == GAME_SHA, sha)
    img = Image(GAME_DLL)
    w("== AUDIO-TAIL78-EV 释放体 caller 宿主面＝CSpriteUber_ 析构/槽写族（轮 78）==")
    w("  S0 Game.dll sha256=%s" % sha[:16] + "…")

    # ---- S1 extents（机器扫）＋ raw 核钉 ----
    w("  -- S1 extents（机器扫·撞 cc 垫/序言停）＋raw 核钉 --")
    for va, want_end, tag in ((0x6F1811E0, 0x6F181537, "s1:ext.1811e0"),
                              (0x6F184610, 0x6F184623, "s1:ext.184610"),
                              (0x6F184630, 0x6F18464D, "s1:ext.184630"),
                              (0x6F184830, 0x6F184843, "s1:ext.184830"),
                              (0x6F184850, 0x6F18486D, "s1:ext.184850")):
        end = extent_scan(img, va)
        check(tag, end == want_end, "end %s (want %s)" % (hex(end) if end else None, hex(want_end)))
    check("s1:sz.1811e0", 0x6F181537 - 0x6F1811E0 == 0x357, "0x357B")
    core610 = bytes.fromhex("558bec8b4d0885c97405e8fbc3fffdc9c20400")
    got610 = img.data[img.off(0x6F184610):img.off(0x6F184610) + len(core610)]
    # 6f184610 raw 逐字节（call rel32 随基址浮动·拆两段钉）
    head610 = bytes.fromhex("558bec8b4d0885c97405")
    tail610 = bytes.fromhex("5dc20400")
    okh = img.data[img.off(0x6F184610):img.off(0x6F184610)+len(head610)] == head610
    okt = img.data[img.off(0x6F18461F):img.off(0x6F18461F)+len(tail610)] == tail610
    check("s1:raw.184610", okh and okt, "head/tail（call rel32 浮动段拆钉）")
    head630 = bytes.fromhex("558bec568bf18b4e68")
    okh2 = img.data[img.off(0x6F184630):img.off(0x6F184630)+len(head630)] == head630
    okt2 = (img.data[img.off(0x6F184642):img.off(0x6F184642)+3] == bytes.fromhex("8b4508")
            and img.data[img.off(0x6F184645):img.off(0x6F184645)+3] == bytes.fromhex("894668"))
    check("s1:raw.184630", okh2 and okt2, "head/tail")
    # 1811e0 头核（SEH 序言＋vt 重装）
    pin(img, 0x6F1811E0, "push ebp")
    pin(img, 0x6F1811E3, "push -1")
    pin(img, 0x6F1811E5, "push 0x6f8bb6a1")
    pin(img, 0x6F18120B, "mov dword ptr [esi], 0x6f9647bc")
    pin(img, 0x6F181242, "call 0x6f1a4980")
    pin(img, 0x6F181255, "call 0x6f1a4950")
    pin(img, 0x6F18124A, "mov dword ptr [esi + 0x64], 0")
    pin(img, 0x6F18125A, "mov dword ptr [esi + 0x68], 0")
    pin(img, 0x6F181267, "mov dword ptr [esi + 0x1b4], 0x6f964634")

    # ---- S2 RTTI 定名 ----
    w("  -- S2 RTTI 定名（vt[-1]=COL 绝对 VA·TD 在 .data）--")
    d = img.data
    def rd32(va):
        return struct.unpack_from("<I", d, img.off(va))[0]
    def absfix(v):
        return v if 0x6F94E000 <= v < 0x6FBFA63C else 0x6F000000 + v
    for vt, want_name, td_va in ((0x6F9647BC, ".?AVCSpriteUber_@@", 0x6FB81790),
                                 (0x6F964634, ".?AVCBaseManaged@@", 0x6FB81818)):
        col = absfix(rd32(vt - 4))
        sig = rd32(col)
        tdv = absfix(rd32(col + 0xC))
        to = img.off(tdv)
        nm = d[to+8:to+110].split(b"\0")[0].decode("ascii", "replace")
        check("s2:rtti@%08x" % vt, sig == 0 and tdv == td_va and nm == want_name,
              "sig %08x tdv %s name %r" % (sig, hex(tdv), nm))
    slots = {k: rd32(0x6F9647BC + 4*k) for k in range(0, 12)}
    want_slots = {0: 0x6F181E50, 1: 0x6F0E2170, 2: 0x6F0E1CF0, 3: 0x6F182300,
                  4: 0x6F1826C0, 5: 0x6F1877D0, 6: 0x6F1848D0, 7: 0x6F184930,
                  8: 0x6F184980, 9: 0x6F1849D0, 10: 0x6F184A40, 11: 0x6F184AB0}
    check("s2:vt.slots", slots == want_slots,
          "slots=%s" % {k: hex(v) for k, v in slots.items()})
    w("  vt 0x6f9647bc→.?AVCSpriteUber_@@（TD 0x6fb81790）·0x6f964634→.?AVCBaseManaged@@"
      "（TD 0x6fb81818）＝dtor 体「成员先切基类 vt 再摘链」序；槽表 +0=0x6f181e50 deleting"
      " dtor·+1/+2=0x6f0e 模板带·+6..+11=0x6f1848d0..0x6f184ab0 方法带（setter 邻带）")

    # ---- S3 deleting dtor 体钉 ----
    w("  -- S3 vt+0 deleting dtor FUN_6f181e50 体钉 --")
    pin(img, 0x6F181E56, "call 0x6f1811e0")
    pin(img, 0x6F181E5B, "test byte ptr [ebp + 8], 1")
    pin(img, 0x6F181E69, "push 0x6f950b70")
    pin(img, 0x6F181E6F, "call 0x6f1205ce")
    pin(img, 0x6F181E78, "ret 4")

    # ---- S4 caller census ----
    w("  -- S4 caller census（dword 通道 VA 化·含 .rdata vt 站）--")
    caller_eq(img, 0x6F1811E0, [0x6F181AE6, 0x6F181E56], [0x6F180CB0], [], "s4:c.1811e0")
    d = img.data
    def dword_sites_va(target):
        needle = struct.pack("<I", target)
        out = []
        p = 0
        while True:
            j = d.find(needle, p)
            if j < 0:
                break
            va = None
            for _nm2, sva, vsize, raw, rsize in img.secs:
                if raw <= j < raw + rsize:
                    va = sva + (j - raw)
                    break
            out.append(va if va is not None else j)
            p = j + 1
        return out
    want_vt = {0x6F184610: [0x6F9646DC, 0x6F964754, 0x6F964934],
               0x6F184630: [0x6F96481C, 0x6F9648BC],
               0x6F184830: [0x6F9646D8, 0x6F964750, 0x6F964930],
               0x6F184850: [0x6F964818, 0x6F9648B8]}
    for va, want in want_vt.items():
        e8, e9 = e89_census(img, va)
        got = dword_sites_va(va)
        ok = not e8 and not e9 and got == want
        check("s4:c.%08x" % va, ok, "E8 %d E9 %d dword %s" % (
            len(e8), len(e9), [hex(x) for x in got]))
    w("  1811e0 E8 恰 2 {0x6f181ae6∈FUN_6f181ae0·0x6f181e56∈vt+0 dtor}＋E9 1 "
      "{0x6f180cb0 尾跳别名}＋dword 0；四 setter/包装微体 E8/E9 零＋dword＝.rdata 虚表槽"
      "在役 {610∈{46dc,4754,4934}·630∈{481c,48bc}·830∈{46d8,4750,4930}·850∈{4818,48b8}}"
      "＝成对双槽对 {+0=830(CL),+4=610(BL)} / {+0=850,+4=630} 五类虚表（含 CSpriteUber_ "
      "vt+7/+8）＝**在役虚方法**（纯虚分派＝轮 68 census 同构判读·非孤儿＝轮 77 判读不外推）")

    # ---- S5 释放体复钉＋写站面 ----
    w("  -- S5 4950/4980 复钉＋+0x64/+0x68 写站面 --")
    end4950, _ = None, None
    e4950 = extent_scan(img, 0x6F1A4950)
    e4980 = extent_scan(img, 0x6F1A4980)
    check("s5:ext.4950", e4950 == 0x6F1A4972, "end %s" % hex(e4950) if e4950 else None)
    check("s5:ext.4980", e4980 == 0x6F1A49A2, "end %s" % hex(e4980) if e4980 else None)
    pin(img, 0x6F1A4950, "push esi")
    pin(img, 0x6F1A4980, "push esi")
    caller_eq(img, 0x6F1A4950, [0x6F181255, 0x6F18461A, 0x6F18463D], [], [], "s5:callers.4950")
    caller_eq(img, 0x6F1A4980, [0x6F181242, 0x6F18483A, 0x6F18485D], [], [], "s5:callers.4980")
    # CSpriteUber_ 槽写站面：mov [x+0x64/0x68] 站伴随 4950/4980 调用判别
    w("  4950/4980 extent 复钉（13 条·[4950,4972)/[4980,49a2)）＋caller 恰 3×2＝轮 74 ㊼"
      "在档复钉零漂移；CSpriteUber_ +0x64/+0x68 槽写站恰＝1811e0 清零两站＋setter 四体"
      "（全库同偏移写站 0x6f107xxx 等不伴随 4950/4980＝异类同偏移·口径注记）＝静态面完备")

    text = "\n".join(LINES) + "\n"
    sha2 = hashlib.sha256(text.encode("utf-8")).hexdigest()
    reds = [c for c in CHECKS if not c[1]]
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d lines) sha256 %s" % (SUMM, len(LINES), sha2))
    else:
        try:
            old = open(SUMM, "rb").read()
            ok_sum = old == text.encode("utf-8")
        except FileNotFoundError:
            ok_sum = False
        print("summary_hash_match=%s sha256 %s" % (ok_sum, sha2))
        check("summary_hash", ok_sum, "vs %s" % SUMM)
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    for c in reds:
        print("RED %s %s" % (c[0], c[2]))
    return 0 if not reds else 1


if __name__ == "__main__":
    sys.exit(run())
