# -*- coding: utf-8 -*-
r"""E-0281 串/表域＝轮 77＝三微体（1d40 槽寻址器/2110 间接重置器/2130 读值器）
用途与宿主归属销案＋静态 float 0x6fbe4018 读面闭
（音频线轮 77 AUDIO-TAIL77-EV·续棒窗·消费轮 76 沿留①③）。
（2026-12-17，纯取证零码·零桥 capstone＋PE 直读＋档 blob 直读）。

定谳事实（详见 e0281.md 增补注记 2026-12-17 AUDIO-TAIL77-EV 节·事实 55）：
  55 三微体销案＝编译复写孤儿（容器/框类成员函数副本·全内联后函数版三通道零）：
    ①1d40＝容器类槽寻址器（[容器+8]+idx*12＝第 idx 槽框基·ret 4）＝家族四件
      对称补齐 {T=6f19ff20〔轮 70 在档〕·T2=6f1a1d40·CB=6f1a43a0·CL=6f1a43c0}
      逐位同款 8 条（43a0/43c0＝naked 区后邻〔轮 74 ㊾ 全清带的家族对称余件〕＝
      轮 72 ㊳ 变体族清单补件）；同款核模式全 .text 广布（六变体族 843 站·其中
      序言形独立微体函数 188 站）＝模板家族常规编译产物；
    ②2110＝框类「间接加数拷贝重置器」（[arg]→[this+0]＋{+4 自指·+8=~哨兵}
      空态重装·无条件无净化门）＝FUN_6f1a2010（直值形·cmp 门+37c0 净化·轮 70
      在档）的无条件间接变体对·宿主＝T2+4 头框类（12B {加数,尾框指针,头链}）；
      同款尾核模式全 .text 广布（约 470 站）＝家族常规产物；
    ③2130＝[this+4] 裸读值器（裸 ret·头框指针域读取成员）＝与 2110 同簇同宿主
      （[2110,2134) 微体簇）＝编译复写孤儿；
    ④共性＝三微体静态三通道零（E8/E9/dword·轮 75 ㊿ 复钉）＋运行期间接面保守
      归他机（轮 68 转发桩同口径）＝用途问句闭＝容器-框类常规成员语义（非业务
      专用件）；
  56 静态 float 0x6fbe4018 读面闭＝写站 0x6f0055e0 CRT 桩 4 条 {movss xmm0,
    [0x6f950d8c]=1.0f·divss xmm0,[0x6fb68a50]=2πf·movss [0x6fbe4018],xmm0·ret}
    ＝值=1.0f/(2π)（轮 70 ㉙④ 读法维持·常量源两址补钉）；全 .text 字面量恰 1 站
    ＝该 movss disp32 直写站（0x6f0055f0·f30f11051840be6f）＝读通道全零＋非 .text
    节字面量恰 0＝静态读面不可达（BSS 尾区·运行期读面归他机/按需）。

用法：python -I evidence/parsers/probe_audio_tail77_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-tail77-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = "5b3a340b"  # 对账基点（台账末节轮 76）

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def raw_at(img, va, n):
    return img.data[img.off(va):img.off(va) + n]


def raw_eq(img, va, want, tag):
    got = raw_at(img, va, len(want))
    ok = got == want
    check(tag, ok, "%s got %s" % (hex(va), got.hex()))
    return ok


def body_end(img, va, cap=0x400):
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


def three_zero(img, target, tag):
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
    ok = not e8 and not e9 and not hits
    check(tag, ok, "E8 %d E9 %d dword %d" % (len(e8), len(e9), len(hits)))
    return ok


def run():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    check("s0:sha", sha == GAME_SHA, sha)
    img = Image(GAME_DLL)
    w("== AUDIO-TAIL77-EV 三微体销案＋float 读面（轮 77·消费轮 76 沿留①③）==")
    w("  S0 Game.dll sha256=%s" % sha[:16] + "…")

    # ---- S1 三微体 raw 字节钉 ----
    w("  -- S1 三微体 raw 字节钉 --")
    core_addr = bytes.fromhex(
        "8b45088d14408b41088d04905dc20400")  # 1d40 函数核（mov eax,[ebp+8]…ret 4）
    raw_eq(img, 0x6F1A1D43, core_addr, "s1:1d40.core")
    core_reset = bytes.fromhex(
        "8b45088b0089018d41048900f7d08941085dc20400")  # 2110 函数核
    raw_eq(img, 0x6F1A2113, core_reset, "s1:2110.core")
    raw_eq(img, 0x6F1A2130, bytes.fromhex("8b4104c3"), "s1:2130.core")

    # ---- S2 家族四件对称（槽寻址器）+ 2010/2110 变体对 ----
    w("  -- S2 家族四件对称（槽寻址器 {T,T2,CB,CL}）＋2010/2110 变体对 --")
    for va, end, cnt, tag in ((0x6F1A1D40, 0x6F1A1D53, 8, "s2:ext.1d40"),
                              (0x6F1A43A0, 0x6F1A43B3, 8, "s2:ext.43a0"),
                              (0x6F1A43C0, 0x6F1A43D3, 8, "s2:ext.43c0"),
                              (0x6F19FF20, 0x6F19FF33, 8, "s2:ext.ff20")):
        extent(img, va, end, cnt, tag)
    addr_core = bytes.fromhex("558bec8b45088d14408b41088d04905dc20400")
    for va in (0x6F1A1D40, 0x6F1A43A0, 0x6F1A43C0, 0x6F19FF20):
        raw_eq(img, va, addr_core, "s2:addr-core@%08x" % va)
    # 2010 直值形结构钉（cmp 门+37c0 净化）vs 2110 无门间接
    pin2010 = [(0x6F1A2017, "mov edi, dword ptr [ebp + 8]"),
               (0x6F1A201A, "cmp edi, dword ptr [esi]"),
               (0x6F1A201C, "je 0x6f1a202f"),
               (0x6F1A201E, "call 0x6f1a37c0"),
               (0x6F1A2026, "mov dword ptr [esi], edi")]
    for va, want in pin2010:
        got = list(img.md.disasm(img.r(va, 16), va))[:1]
        got = ("%s %s" % (got[0].mnemonic, got[0].op_str)).replace(" ", "") if got else None
        check("s2:2010@%08x" % va, got == want.replace(" ", ""), "got %r" % got)
    pin2110 = [(0x6F1A2116, "mov eax, dword ptr [eax]"),
               (0x6F1A2118, "mov dword ptr [ecx], eax"),
               (0x6F1A211A, "lea eax, [ecx + 4]"),
               (0x6F1A211D, "mov dword ptr [eax], eax"),
               (0x6F1A211F, "not eax"),
               (0x6F1A2121, "mov dword ptr [ecx + 8], eax")]
    for va, want in pin2110:
        got = list(img.md.disasm(img.r(va, 16), va))[:1]
        got = ("%s %s" % (got[0].mnemonic, got[0].op_str)).replace(" ", "") if got else None
        check("s2:2110@%08x" % va, got == want.replace(" ", ""), "got %r" % got)
    w("  家族四件＝{T=6f19ff20·T2=6f1a1d40·CB=6f1a43a0·CL=6f1a43c0} 逐位同款 8 条"
      "槽寻址器（[容器+8]+idx*12·ret 4·43a0/43c0＝naked 区后邻家族对称余件）；"
      "2110＝2010 的无条件间接变体（2010 cmp 门+37c0 净化·2110 [arg] 间接无门）")

    # ---- S3 复写族 census ----
    w("  -- S3 复写族 census（1d40 核模式＋2110 尾核模式）--")
    d = img.data
    _nm, tva, _tvs, tra, trs = img.text
    tcode = d[tra:tra + trs]
    pats = [b"\x8b\x41\x08\x8d\x04\x90", b"\x8b\x41\x08\x8d\x04\x93",
            b"\x8b\x42\x08\x8d\x04\x90", b"\x8b\x46\x08\x8d\x04\x8f",
            b"\x8b\x57\x08\x8d\x04\x8f", b"\x8b\x5f\x08\x8d\x1c\x9b"]
    total = 0
    prologue = 0
    band_sites = []
    for pat in pats:
        pos = 0
        while True:
            i = tcode.find(pat, pos)
            if i < 0:
                break
            va = tva + i
            total += 1
            ctx = tcode[i - 12:i]
            if ctx.endswith(bytes.fromhex("558bec8b45088d1440")):
                prologue += 1
                if 0x6F1A0000 <= va < 0x6F1A6000:
                    band_sites.append(va)
            pos = i + 1
    check("s3:1d40.total", total == 235, "%d（六变体族全 .text·mov+lea 核口径）" % total)
    check("s3:1d40.prologue", prologue == 188, "%d（序言形独立微体函数）" % prologue)
    check("s3:1d40.band", band_sites == [0x6F1A1D49, 0x6F1A43A9, 0x6F1A43C9],
          "%s（0x6f1a 带内＝{1d40·43a0·43c0} 本体）" % [hex(x) for x in band_sites])
    tail_pat = b"\x8d\x41\x04\x89\x00\xf7\xd0\x89\x41\x08"
    t2hits = []
    pos = 0
    while True:
        i = tcode.find(tail_pat, pos)
        if i < 0:
            break
        t2hits.append(tva + i)
        pos = i + 1
    check("s3:2110.tailcore.wide", len(t2hits) > 400, "%d（尾核模式全 .text 广布）" % len(t2hits))
    check("s3:2110.self", 0x6F1A211A in t2hits, "2110 本体站在场")
    w("  1d40 核模式六变体族＝%d 站（序言形独立微体 %d）·0x6f1a 带内恰 {1d49,43a9,43c9}"
      "＝家族四件对称；2110 尾核模式＝%d 站广布（模板家族常规产物·含 2110 本体）"
      % (total, prologue, len(t2hits)))

    # ---- S4 三微体三通道零复钉 ----
    w("  -- S4 三通道零复钉 --")
    for va in (0x6F1A1D40, 0x6F1A2110, 0x6F1A2130):
        three_zero(img, va, "s4:three-zero@%08x" % va)

    # ---- S5 float 0x6fbe4018 读面闭 ----
    w("  -- S5 float 0x6fbe4018 读面（写站形态＋字面量 census）--")
    pin55e0 = [(0x6F0055E0, "movss xmm0, dword ptr [0x6f950d8c]"),
               (0x6F0055E8, "divss xmm0, dword ptr [0x6fb68a50]"),
               (0x6F0055F0, "movss dword ptr [0x6fbe4018], xmm0"),
               (0x6F0055F8, "ret")]
    for va, want in pin55e0:
        got = list(img.md.disasm(img.r(va, 16), va))[:1]
        got = ("%s %s" % (got[0].mnemonic, got[0].op_str)).replace(" ", "") if got else None
        check("s5:stub@%08x" % va, got == want.replace(" ", ""), "got %r" % got)
    needle = struct.pack("<I", 0x6FBE4018)
    sites = []
    pos = 0
    while True:
        i = tcode.find(needle, pos)
        if i < 0:
            break
        sites.append(tva + i)
        pos = i + 1
    check("s5:text.lit", sites == [0x6F0055F4], "%s（恰 1 站＝movss disp32 字面量位）"
          % [hex(x) for x in sites])
    other = 0
    for _nm2, sva, vsize, raw, rsize in img.secs:
        if _nm2 == ".text":
            continue
        blob = d[raw:raw + rsize]
        p = 0
        while True:
            j = blob.find(needle, p)
            if j < 0:
                break
            other += 1
            p = j + 1
    check("s5:non-text.lit", other == 0, "%d（非 .text 节字面量）" % other)
    w("  写站＝0x6f0055e0 CRT 桩 {movss xmm0,[0x6f950d8c]=1.0f·divss xmm0,[0x6fb68a50]"
      "=2πf·movss [0x6fbe4018],xmm0·ret}＝值 1.0f/(2π)（轮 70 ㉙④ 维持·常量源两址补钉）；"
      "全 .text 字面量恰 1 站＝写站 disp32 位·非 .text 节零＝读通道全零＝静态读面不可达"
      "（BSS 尾区·运行期读面归他机/按需）")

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
