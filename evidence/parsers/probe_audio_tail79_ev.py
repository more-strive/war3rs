# -*- coding: utf-8 -*-
r"""E-0281 串/表域续＝轮 79＝FUN_6f181ae0（TAllocatedHandleObjectLeaf<CSpriteUber_>
deleting dtor）体级＋0x6f180cb0 尾跳跳板销案＝轮 78 沿留①收口
（音频线轮 79 AUDIO-TAIL79-EV·续棒窗·消费轮 78 沿留①余量）。
（2026-12-17，纯取证零码·零桥 capstone＋PE 直读＋档 blob 直读）。

定谳事实（详见 e0281.md 增补注记 2026-12-17 AUDIO-TAIL79-EV 节·事实 59）：
  59 ①FUN_6f181ae0 [0x6f181ae0,0x6f181b0b) 43B 18 条＝**TAllocatedHandleObjectLeaf
    <CSpriteUber_>$0IA@@ 类（vt 0x6f96485c·TD 0x6fb817ec 系）的 scalar deleting
    dtor（vt+0 槽在役·dword 恰 1）**＝与 FUN_6f181e50（CSpriteUber_ vt+0·轮 78）
    逐条同构（call 共用 base dtor FUN_6f1811e0＝两 deleting dtor 对称调 base＝
    析构链闭）＝模板包装类＝CSpriteUber_ 的分配句柄叶包装；
    ②0x6f180cb0＝5B 裸尾跳跳板（jmp 0x6f1811e0·int3 垫隔离·同族 0x6f180ca0→
    0x6f181170）＝引用面 E8/E9/dword 全零＝**增量链接残留跳板孤件**（非宿主体＝
    沿留「0x6f180cb0 宿主体级」销案＝轮 68 转发桩同口径·运行期间接面归他机）；
    ③核转＝CSpriteUber_ 全方法族（vt+3..+11＝0x6f182300/0x6f1826c0/0x6f1877d0/
    0x6f1848d0..0x6f184ab0）＝render 域在办面（e0302/e0295/e0332/e0304/e0231
    既档在案）＝勿取面（调度令 render E-0302）＝轮 78 沿留①的族部分核转闭。

用法：python -I evidence/parsers/probe_audio_tail79_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-tail79-ev.txt")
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


def raw_eq(img, va, want, tag):
    got = img.data[img.off(va):img.off(va) + len(want)]
    ok = got == want
    check(tag, ok, "%s got %s" % (hex(va), got.hex()))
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


def caller_eq(img, target, want_e8, want_e9, want_dw, tag):
    e8, e9 = e89_census(img, target)
    d = img.data
    needle = struct.pack("<I", target)
    hits = []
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
        hits.append(va if va is not None else j)
        p = j + 1
    ok = e8 == want_e8 and e9 == want_e9 and hits == want_dw
    check(tag, ok, "E8 %s E9 %s dword %s" % (
        [hex(x) for x in e8], [hex(x) for x in e9], [hex(x) for x in hits]))
    return ok


def run():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    check("s0:sha", sha == GAME_SHA, sha)
    img = Image(GAME_DLL)
    w("== AUDIO-TAIL79-EV FUN_6f181ae0 体级＋0x6f180cb0 跳板销案（轮 79）==")
    w("  S0 Game.dll sha256=%s" % sha[:16] + "…")

    # ---- S1 FUN_6f181ae0 extent＋逐条钉＋与 181e50 同构 ----
    w("  -- S1 FUN_6f181ae0 [181ae0,181b0b) 43B 18 条＝TAllocatedHandleObjectLeaf"
      "<CSpriteUber_> deleting dtor --")
    raw_eq(img, 0x6F181AE0, bytes.fromhex(
        "558bec568bf1e8f5f6fffff64508017413"),
        "s1:raw.head")
    pins_ae0 = [(0x6F181AE6, "call 0x6f1811e0"),
                (0x6F181AEB, "test byte ptr [ebp + 8], 1"),
                (0x6F181AEF, "je 0x6f181b04"),
                (0x6F181AF9, "push 0x6f950b70"),
                (0x6F181AFF, "call 0x6f1205ce"),
                (0x6F181B04, "mov eax, esi"),
                (0x6F181B08, "ret 4")]
    for va, want in pins_ae0:
        pin(img, va, want)
    raw_eq(img, 0x6F181B0B, b"\xcc" * 4, "s1:pad.ae0")
    # 与 181e50 同构：助记序列逐条对（call 站址差）
    def mns(va, cnt):
        return [(i.mnemonic, n(i.op_str)) for i in
                img.md.disasm(img.data[img.off(va):img.off(va)+64], va)][:cnt]
    a = mns(0x6F181AE0, 18)
    b = mns(0x6F181E50, 18)
    same = len(a) == len(b) == 18 and all(
        x[0] == y[0] and (x[1] == y[1] or (x[0] == "call" or x[0] == "je"))
        for x, y in zip(a, b))
    check("s1:twin.181e50", same, "18 条助记逐条同构（call/je 站址浮动豁免）")

    # ---- S2 RTTI 定名＋vt 槽在役 ----
    w("  -- S2 RTTI＝vt 0x6f96485c→TAllocatedHandleObjectLeaf<CSpriteUber_> --")
    d = img.data
    def rd32(va):
        return struct.unpack_from("<I", d, img.off(va))[0]
    def absfix(v):
        return v if 0x6F94E000 <= v < 0x6FBFA63C else 0x6F000000 + v
    vt = 0x6F96485C
    col = absfix(rd32(vt - 4))
    tdv = absfix(rd32(col + 0xC))
    to = img.off(tdv)
    nm = d[to+8:to+120].split(b"\0")[0].decode("ascii", "replace")
    check("s2:rtti", nm == ".?AV?$TAllocatedHandleObjectLeaf@VCSpriteUber_@@$0IA@@@",
          "name %r" % nm)
    caller_eq(img, 0x6F181AE0, [], [], [vt], "s2:dword.vt-only")
    w("  FUN_6f181ae0＝TAllocatedHandleObjectLeaf<CSpriteUber_>$0IA@@ 类（vt "
      "0x6f96485c）+0 槽 scalar deleting dtor＝与 FUN_6f181e50（CSpriteUber_ vt+0）"
      "逐条同构·call 共用 base dtor FUN_6f1811e0＝两 deleting dtor 对称调 base＝析构链闭；"
      "模板包装＝CSpriteUber_ 的分配句柄叶包装类")

    # ---- S3 0x6f180cb0 跳板销案 ----
    w("  -- S3 0x6f180cb0＝5B 尾跳跳板（jmp 6f1811e0）＝引用面全零孤件 --")
    raw_eq(img, 0x6F180CB0, bytes.fromhex("e92b050000"), "s3:thunk.raw")
    raw_eq(img, 0x6F180CB5, b"\xcc" * 11, "s3:thunk.pad")
    raw_eq(img, 0x6F180CA0, bytes.fromhex("e9cb040000"), "s3:twin.180ca0")
    caller_eq(img, 0x6F180CB0, [], [], [], "s3:census.zero")
    w("  0x6f180cb0＝5B jmp 0x6f1811e0（int3 垫隔离·同族 0x6f180ca0→jmp 0x6f181170）"
      "＝引用面 E8/E9/dword 全零＝增量链接残留跳板孤件（非宿主体＝轮 78 沿留「0x6f180cb0"
      " 宿主体级」销案＝轮 68 转发桩同口径·运行期间接面归他机）")

    # ---- S4 caller 链闭复核 ----
    w("  -- S4 base dtor caller 链闭复核 --")
    caller_eq(img, 0x6F1811E0, [0x6F181AE6, 0x6F181E56], [0x6F180CB0], [], "s4:c.1811e0")
    w("  6f1811e0 E8 恰 2 {0x6f181ae6∈TAllocatedHandleObjectLeaf dtor·0x6f181e56∈"
      "CSpriteUber_ deleting dtor}＋E9 恰 1 {0x6f180cb0 跳板}＝两 deleting dtor 对称"
      "调 base dtor＝析构链闭（轮 78 复钉零漂移）")

    # ---- S5 方法族核转注记 ----
    w("  -- S5 CSpriteUber_ 方法族核转（render 域在办面·勿取）--")
    w("  vt+3..+11＝{0x6f182300·0x6f1826c0·0x6f1877d0·0x6f1848d0..0x6f184ab0}＝render "
      "域在办面（e0302/e0295/e0332/e0304/e0231 既档在案）＝轮 78 沿留①的族部分核转闭"
      "（调度令 render E-0302 勿取·本刀不逐）")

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
