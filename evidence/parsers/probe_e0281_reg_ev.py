# -*- coding: utf-8 -*-
"""E-0281 域 E0281-REG-EV：FUN_6f12aa60 按名模型缓存条目取用/载荷重置体＋FUN_6f6dd5f0
扩展带表数体级（2026-12-16，音频台账轮 52·续棒窗·纯取证零码·零桥 capstone）。

消费面：audio 台账轮 50（E0281-WALK-EV）沿留①「FUN_6f12aa60 注册体级〔每站 edx=1 同形〕
＋FUN_6f6dd5f0 扩展带表数体级＝e0281 域按需」＝上刀直接下件；轮 51 沿留④「轮 50 沿留
①–④＝e0281 域（其窗域·原样）」确认归属。

查库先行（零 REA job）：
  - e0326（W1/L212/L252/L331）：0x6fbc6af0＝按名模型缓存单例（FUN_6f12a3c0 get-or-load
    链缓存槽·全实体共享）；缓存条目布局 {+0 名, +0x14 名串, +0x18 主对象句柄}（在档
    join＝本窗 [ebx+0x18] 门与 [ebx+0x18]=0 写站对合零重证）。
  - e0303:219：FUN_6f1333f0＝迭代器（ECX=遍历属主{+0x2c 计数,+0x30 数组}，EDX=回调，
    栈参=请求记录；回调约定 callback(ECX=材质号 i，EDX=用途带 out 记录，栈参=请求记录)）
    五调用点回调全表在档含 0x6f12aac1→回调 FUN_6f12dde0·请求记录=NULL＝零重证 join。
  - e0303:160：FUN_6f133a20←FUN_6f186220 链＝FUN_6f1333f0 迭代器同域。
  - e0223:352：FUN_6f197a00＝caller 全谱成员（e0223 链接池域）＝本窗 0x6f12aaef 站
    join（释放侧深内业沿留）；e0017：FUN_6f04f1a0＝清理原语（E-0017 域）。
  - e0250g-agile-asm.txt：FUN_6f6c6410＝asm 列表形态在档（lea edi,[eax+0x1e0]/
    lea ebx,[eax+0x1dc]）＝扩展带填充原语零重证 join。
  - E0281-WALK-EV 轮 50（上刀）：FUN_6f6f1c80 四段注册站 0x6f6f1d14/db0/e25/eab
    （mov edx,1; lea ecx,[ebp-0x108]; call FUN_6f12aa60 调用形）＋FUN_6f6dd676 站
    （FUN_6f6dd660 内 call FUN_6f6dd5f0）＝上游语境零重证。
  真空洞＝FUN_6f12aa60 体界/站级字节钉、FUN_6f6dd5f0 体级（全库零在档）＝本窗铺面。

零桥 capstone 真字节（零 REA job、零进程、零视觉判读、零 crates、零 unicorn/执行台）：
  S1  两体界：R=FUN_6f12aa60 [0x6f12aa60,0x6f12ab33)·SEH 栈 cookie·尾 cookie check
      ＋ret @0x6f12ab32／D=FUN_6f6dd5f0 [0x6f6dd5f0,0x6f6dd60d) 10 条极小体·ret c3
      @0x6f6dd60c——体摘要 sha256＋尾字节钉。
  S2  FUN_6f12aa60 站级钉＝按名模型缓存条目取用/载荷重置体全形：
      序言 cookie（DAT_6fb6a774）→FUN_6f129750(ecx=名串,edx=&[ebp-0x10c],栈=&buf)
      键构造→FUN_6f12b630(ecx=0x6fbc6af0 缓存单例,键,&buf) 桶查→[ebx+0x18] 主对象
      句柄门→旗 esi≠0 且句柄在→重建支（FUN_6f1333f0(回调 FUN_6f12dde0,NULL)=
      e0303 五调用点表 join→[edi+0x94] bit4 门→[edi+0xec]/[edi+0xe8] 循环逐项
      FUN_6f197a00 释放→FUN_6f04f1a0 清理）；句柄空或旗=0→重置支（[ebx+0x18]=0＋
      FUN_6f12d890＋vt[0] 虚分派）；尾 cookie check。
  S3  FUN_6f6dd5f0 全形逐条钉＝扩展带表数：[柄+0x1cc]≠0→FUN_6f6c6410（扩展带填充·
      e0250g join）→返 [柄+0x1e4]；未启用→0——与 FUN_6f6cac30 扩展带门/补偿臂
      字段（+0x1cc/+0x1e4/+0x1e8）逐字段接上。
  S4  上游普查：FUN_6f12aa60 E8 白名单（含 FUN_6f6f1c80 四站·上刀 join）＋
      FUN_6f6dd5f0 E8 恰 1 站 0x6f6dd676∈FUN_6f6dd660（上刀 join）＋E9/imm32。
  S5  回调函数体首钉：FUN_6f12dde0 序言（e0303 回调表在档·体级沿留）。

用法：python -I evidence/parsers/probe_e0281_reg_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-reg-ev.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(GAME_DIR, "Game.dll")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

LINES = []
CHECKS = []
MISSING = object()
FRZ = {
    "body:R:6f12aa60": (0x6f12aa60, 0x6f12ab33, 67, "edebd6355ed20fe4fca4a546cc7b7a0fa2f01a9ee1e9944a8f8ffa00fe317ad7"),
    "body:D:6f6dd5f0": (0x6f6dd5f0, 0x6f6dd60d, 11, "10589ddb3e0173278310addafcf639c24b5b3c7a7bd089143a846d1d60fabf8d"),
}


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
        tbl = {x.address: (x.mnemonic, x.op_str, x.bytes.hex()) for x in ins(src[0], src[1])}
    for site, mnem, ops, bhex in table:
        got = tbl.get(site)
        ok = got is not None and got[0] == mnem and n(got[1]) == n(ops) and got[2] == bhex
        check("pin:%08x" % site, ok, "%s %s" % (got[0], got[1]) if got else "not-in-window")
        w("  站 %08x  %-8s %-36s [%s]%s" % (site, mnem, ops, bhex, "" if ok else "  [MISMATCH]"))


def rel_call(site, target):
    rel = (target - site - 5) & 0xFFFFFFFF
    return "e8" + struct.pack("<I", rel).hex()


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for blk in iter(lambda: f.read(1 << 20), b""):
            h.update(blk)
    return h.hexdigest()


R_LO, R_HI = 0x6F12AA60, 0x6F12AB33
D_LO, D_HI = 0x6F6DD5F0, 0x6F6DD60D


def run_s0():
    w("== S0 哈希门 ==")
    g = sha256_file(GAME_DLL)
    we = sha256_file(WAR3_EXE)
    check("sha:game", g == GAME_SHA, g)
    check("sha:war3exe", we == WAR3_EXE_SHA, we)
    w("  Game.dll %s" % g)
    w("  War3.exe %s" % we)


def run_s1():
    w("== S1 两体界（体摘要 sha256＋尾字节） ==")
    for name, lo, hi in (("R:6f12aa60", R_LO, R_HI), ("D:6f6dd5f0", D_LO, D_HI)):
        cnt, sha = body_sha(lo, hi)
        frz("body:" + name, (lo, hi, cnt, sha))
        pro = tail_bytes(lo, 8).hex()
        w("  %s [%08x,%08x) %d 条·序言 %s·体摘要 sha256 %s…"
          % (name, lo, hi, cnt, pro, sha[:16]))
    for name, va, tail in (
        ("R-ret", 0x6F12AB2F, "8be55dc3"),
        ("R-last", 0x6F12AB32, "c3"),
        ("D-last", 0x6F6DD60C, "c3"),
    ):
        got = tail_bytes(va, len(tail) // 2).hex()
        check("tail:%s" % name, got == tail, "%s exp %s" % (got, tail))
        w("  %s @%08x [%s]" % (name, va, got))
    padp = tail_bytes(0x6F6DD60D, 3).hex()
    check("pad:D", padp == "cccccc", padp)
    w("  D 体后 pad 前 3B %s" % padp)
    nxt = tail_bytes(0x6F12AB33, 4).hex()
    check("next:6f12ab33", nxt == "cccccccc", nxt)
    w("  R 体后 pad 前 4B %s（cc×13 后邻体 FUN_6f12ab41 序言 558bec）" % nxt)


def run_s2():
    w("== S2 FUN_6f12aa60 站级钉＝按名模型缓存条目取用/载荷重置体 ==")
    pins([
        (0x6F12AA69, "mov", "eax, dword ptr [0x6fb6a774]", "a174a7b66f"),
        (0x6F12AA6E, "xor", "eax, ebp", "33c5"),
        (0x6F12AA70, "mov", "dword ptr [ebp - 4], eax", "8945fc"),
    ], "  序言 SEH cookie（DAT_6fb6a774·与 FUN_6f6f1c80 同 cookie 槽）：", src=(R_LO, R_HI))
    pins([
        (0x6F12AA74, "lea", "eax, [ebp - 0x108]", "8d85f8feffff"),
        (0x6F12AA7A, "mov", "esi, edx", "8bf2"),
        (0x6F12AA7C, "push", "eax", "50"),
        (0x6F12AA7D, "lea", "edx, [ebp - 0x10c]", "8d95f4feffff"),
        (0x6F12AA83, "call", "0x6f129750", rel_call(0x6F12AA83, 0x6F129750)),
        (0x6F12AA88, "test", "eax, eax", "85c0"),
        (0x6F12AA8A, "je", "0x6f12ab24", "0f8494000000"),
    ], "  键构造支：FUN_6f129750(ecx=名串入参,edx=&[ebp-0x10c],栈=&buf[0x104])＝名串哈希/"
       "键构造（体级沿留）·eax=0→尾段：", src=(R_LO, R_HI))
    pins([
        (0x6F12AA97, "mov", "ecx, 0x6fbc6af0", "b9f06abc6f"),
        (0x6F12AA9C, "push", "eax", "50"),
        (0x6F12AA9D, "push", "dword ptr [ebp - 0x10c]", "ffb5f4feffff"),
        (0x6F12AAA3, "call", "0x6f12b630", rel_call(0x6F12AAA3, 0x6F12B630)),
        (0x6F12AAA8, "mov", "ebx, eax", "8bd8"),
        (0x6F12AAAA, "test", "ebx, ebx", "85db"),
        (0x6F12AAAC, "je", "0x6f12ab23", "7475"),
        (0x6F12AAAE, "mov", "ecx, dword ptr [ebx + 0x18]", "8b4b18"),
        (0x6F12AAB1, "test", "ecx, ecx", "85c9"),
        (0x6F12AAB3, "je", "0x6f12ab04", "744f"),
        (0x6F12AAB5, "test", "esi, esi", "85f6"),
        (0x6F12AAB7, "je", "0x6f12aafc", "7443"),
    ], "  桶查与双门：FUN_6f12b630(ecx=0x6fbc6af0 按名缓存单例〔e0326 join〕,键,&buf)"
       "→ebx=条目（==0→尾段）→[ebx+0x18] 主对象句柄门〔条目布局 {+0 名,+0x14 名串,"
       "+0x18 主对象句柄} e0326 join〕（==0→重置支）→旗 esi≠0 门（==0→重置支跳尾清理）：",
        src=(R_LO, R_HI))
    pins([
        (0x6F12AABA, "push", "0", "6a00"),
        (0x6F12AABC, "mov", "edx, 0x6f12dde0", "bae0dd126f"),
        (0x6F12AAC1, "call", "0x6f1333f0", rel_call(0x6F12AAC1, 0x6F1333F0)),
        (0x6F12AAC6, "mov", "edi, dword ptr [ebx + 0x18]", "8b7b18"),
        (0x6F12AAC9, "test", "byte ptr [edi + 0x94], 0x10", "f6879400000010"),
        (0x6F12AAD0, "je", "0x6f12aafb", "7429"),
        (0x6F12AAD2, "mov", "esi, dword ptr [edi + 0xec]", "8bb7ec000000"),
        (0x6F12AAD8, "mov", "edi, dword ptr [edi + 0xe8]", "8bbfe8000000"),
        (0x6F12AAE2, "mov", "eax, dword ptr [esi]", "8b06"),
        (0x6F12AAE5, "mov", "ecx, dword ptr [eax + 0x18c]", "8b888c010000"),
        (0x6F12AAEF, "call", "0x6f197a00", rel_call(0x6F12AAEF, 0x6F197A00)),
        (0x6F12Aafb, "pop", "edi", "5f"),
        (0x6F12AAFC, "mov", "ecx, dword ptr [ebx + 0x18]", "8b4b18"),
        (0x6F12AAFF, "call", "0x6f04f1a0", rel_call(0x6F12AAFF, 0x6F04F1A0)),
    ], "  重建支（句柄在∧旗=1）：FUN_6f1333f0(回调 FUN_6f12dde0·请求记录 NULL＝e0303 "
       "五调用点表 join)→[主对象+0x94] bit4 门→[+0xec] 基/[+0xe8] 计数循环逐项 "
       "[项+0x18c]≠0→FUN_6f197a00（e0223 域 join＝释放侧）→FUN_6f04f1a0(句柄) 清理"
       "（e0017 join）：", src=(R_LO, R_HI))
    pins([
        (0x6F12AB05, "mov", "ecx, 0x6fbc6af0", "b9f06abc6f"),
        (0x6F12AB0A, "mov", "dword ptr [ebx + 0x18], 0", "c7431800000000"),
        (0x6F12AB11, "call", "0x6f12d890", rel_call(0x6F12AB11, 0x6F12D890)),
        (0x6F12AB16, "mov", "eax, dword ptr [0x6fbc6af0]", "a1f06abc6f"),
        (0x6F12AB21, "call", "dword ptr [eax]", "ff10"),
    ], "  重置支（句柄空∨旗=0）：[ebx+0x18]=0→FUN_6f12d890(缓存,条目)→vt[0](条目)"
       "虚分派（体级沿留）：", src=(R_LO, R_HI))
    pins([
        (0x6F12AB24, "mov", "ecx, dword ptr [ebp - 4]", "8b4dfc"),
        (0x6F12AB27, "xor", "ecx, ebp", "33cd"),
        (0x6F12AB2A, "call", "0x6f771125", rel_call(0x6F12AB2A, 0x6F771125)),
    ], "  尾 cookie check＝FUN_6f771125（EV21⑦ join）：", src=(R_LO, R_HI))


def run_s3():
    w("== S3 FUN_6f6dd5f0 全形逐条钉＝扩展带表数 ==")
    pins([
        (0x6F6DD5F0, "push", "esi", "56"),
        (0x6F6DD5F1, "mov", "esi, ecx", "8bf1"),
        (0x6F6DD5F3, "cmp", "dword ptr [esi + 0x1cc], 0", "83becc01000000"),
        (0x6F6DD5FA, "jne", "0x6f6dd600", "7504"),
        (0x6F6DD5FC, "xor", "eax, eax", "33c0"),
        (0x6F6DD5FE, "pop", "esi", "5e"),
        (0x6F6DD5FF, "ret", "", "c3"),
        (0x6F6DD600, "call", "0x6f6c6410", rel_call(0x6F6DD600, 0x6F6C6410)),
        (0x6F6DD605, "mov", "eax, dword ptr [esi + 0x1e4]", "8b86e4010000"),
        (0x6F6DD60B, "pop", "esi", "5e"),
        (0x6F6DD60C, "ret", "", "c3"),
    ], "  扩展带表数：[柄+0x1cc]（扩展带旗·与 FUN_6f6cac30 扩展带门同字段）≠0→"
       "FUN_6f6c6410（扩展带填充·e0250g join）→返 [柄+0x1e4]（扩展带条数·同 "
       "FUN_6f6cac30 补偿臂界字段）；未启用→0：", src=(D_LO, D_HI))


def run_s4():
    w("== S4 上游普查 ==")
    raw = img.data[TRA:TRA + TRS]
    for name, tgt, expect, note in (
        ("FUN_6f12aa60", R_LO, [0x6F6F1D14, 0x6F6F1DB0, 0x6F6F1E25, 0x6F6F1EAB,
                                0x6F75D21F, 0x6F75D86C],
         "（前四站＝FUN_6f6f1c80 四注册站·上刀 join；0x6f75d21f∈宿主候选 FUN_6f75c920／"
         "0x6f75d86c∈宿主候选 FUN_6f75cfb0＝0x6f75 域他宿主·深内业沿留）"),
        ("FUN_6f6dd5f0", D_LO, [0x6F6DD676], "（∈FUN_6f6dd660＝上刀 join）"),
    ):
        hits = []
        for i in range(TRS - 5):
            if raw[i] == 0xE8:
                rel = struct.unpack_from("<i", raw, i + 1)[0]
                site = TEXT_LO + i
                if site + 5 + rel == tgt:
                    hits.append(site)
        ok = hits == expect
        check("e8:%08x" % tgt, ok, "%r exp %r" % (hits, expect))
        w("  E8 直调 %s：%d 站 %s%s" % (name, len(hits),
          ", ".join("%08x" % h for h in hits), note))
    for tgt in (R_LO, D_LO):
        e9 = 0
        for i in range(TRS - 5):
            if raw[i] == 0xE9:
                rel = struct.unpack_from("<i", raw, i + 1)[0]
                if TEXT_LO + i + 5 + rel == tgt:
                    e9 += 1
        check("neg:e9:%08x" % tgt, e9 == 0, "%d hits" % e9)
        w("  E9 尾跳 0x%08x：%d 命中" % (tgt, e9))
        pat = struct.pack("<I", tgt)
        cnt = img.data.count(pat)
        check("neg:imm32:%08x" % tgt, cnt == 0, "%d hits" % cnt)
        w("  imm32 全文件 0x%08x：%d 命中" % (tgt, cnt))


def run_s5():
    w("== S5 回调函数体首钉 ==")
    got = tail_bytes(0x6F12DDE0, 8).hex()
    ok = got == "558bec83ec0c8b42"
    check("cb:6f12dde0-prologue", ok, got)
    w("  FUN_6f12dde0 序言 [%s]＝push ebp/mov ebp,esp/sub esp,0xc/mov edx,[edx]（"
      "e0303 五调用点回调表在档·体级沿留）" % got)


def main():
    if not GEN and not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_reg_ev.py [--write|--check] [--gen]")
        return 2
    run_s0()
    run_s1()
    run_s2()
    run_s3()
    run_s4()
    run_s5()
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
