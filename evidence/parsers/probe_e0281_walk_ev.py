# -*- coding: utf-8 -*-
"""E-0281 域 E0281-WALK-EV：FUN_6f6f1c80 预载走查器域侧＝四数据库 tilesetSpecific 预载
体级字节钉＋R45 join 两站语境＋行枚举原语补面（2026-12-16，音频台账轮 50·续棒窗·纯取证零码）。

消费面：audio 台账轮 49（TERRAIN-WATER-TABLE2-W）沿留移交（轮 50 起）④「FUN_6f6f1c80
走查器域侧＝e0281 窗」。R45（SHOREBAND-EV）定谳③已闭 FUN_6f6f1c80 同调两体的 callee 侧
事实（FUN_6f6e4e20/6f6e4d10 col 公式——e0134 侧），「其调用域侧归 e0281 窗消费」＝本窗铺。

查库先行（零 REA job）：
  - e0281 事实C（L111-116）：预载走查器两层概括（伪码级·本窗升格字节钉）＋适用范围
    「FUN_6f6e4d10 族三段语义未证=残留」（L168）——R45 e0134 侧已闭三段语义（col 21
    shoreDir/col_File(i)=22+2i/Storm!578 组装），本窗伪码 join 销案对齐。
  - raw out-20261118141921-e0278m-runtime-callers-cgm9.json items[0]：FUN_6f6f1c80
    完整 Ghidra 伪码 2270 字符（batch_decompile 内点 0x6f6f1d04/da0/e15 归容器）＝四段
    循环形状在档；本窗全部升格站级字节钉。
  - e0340 EV35⑦（L850）：FUN_6f702730=CDestructableDB/FUN_6f702ac0=CDoodadDB/
    FUN_6f706020=CUnitDB 懒单例 getter（133B 同构族·零重证 join）；e0340:323：
    FUN_6f6dd650=表数（10B）/FUN_6f6cabe0=表柄（77B）；e0300 ev52-a：FUN_6f7064d0=
    CWaterDB 单例惰初始化；e0281 L74：FUN_6f6e6780=单位读出原语（域 0x22）；e0281
    L92-94：FUN_6f6cffc0/6f6cffe0=造物/装饰 numVar getter、FUN_6f6e5c20/5c40/5c60=
    三族 tilesetSpecific 预载门；e0281 事实C：FUN_6f6cf840/6f6cf930 拼名体逐段；
    EV21⑦（e0134）：FUN_6f771125=__security_check_cookie。
  真空洞＝FUN_6f6f1c80 体界/站级字节钉、R45 join 两站语境、上游进入通道、
  FUN_6f6dd660/FUN_6f6cac30 体级（零在档）——本窗铺面。

零桥 capstone 真字节（零 REA job、零进程、零视觉判读、零 crates、零 unicorn/执行台）：
  S1  三体界：FUN_6f6f1c80 [0x6f6f1c80,0x6f6f1eed) 195 条·SEH cookie·ret@0x6f6f1eec+
      pad cc×4（邻体 FUN_6f6f1ef0）／FUN_6f6dd660 [0x6f6dd660,0x6f6dd683) 16 条·和形计数
      ／FUN_6f6cac30 [0x6f6cac30,0x6f6cac88) 34 条·两带行柄——体摘要 sha256＋尾字节钉。
  S2  四段站级钉：造物段（CDestructableDB getter→6f6dd660(1) 全行数→6f6cac30 行柄→
      6f6e5c20 门→6f6cffc0 numVar→6f6cf840 六实参 (柄,buf,0x104,变体,0,0)=S 形→
      6f12aa60(edx=1)）；装饰段（6f702ac0→同链 6f6e5c40/6f6cffe0→6f6cf930 四实参）；
      单位段（6f706020→6f6e5c60 门·无 numVar→6f6e6780 三实参单发）；水面段（6f7064d0
      →6f6dd650 无参计数→6f6cabe0 柄→三段循环 edi∈[0,3)→6f6e4e20 Var→6f6e4d10 五实
      参→6f12aa60）；尾 cookie check＝6f771125（EV21⑦ join）。
  S3  R45 join 两站语境：0x6f6f1e74 call FUN_6f6e4e20（三段循环头·edi=段号）／
      0x6f6f1e9b call FUN_6f6e4d10（变体内层·五实参压栈序）逐站字节钉。
  S4  上游负结论三通道：E8 直调恰 0／E9 尾跳恰 0／imm32 全文件恰 0＝静态进入通道未定位
      （jump table/间接或 dead code＝沿留）。
  S5  FUN_6f6dd660 和形逐条钉＝FUN_6f6dd650()+(arg≠0?FUN_6f6dd5f0():0)（全行数＝基础+
      扩展带和）；FUN_6f6cac30 两带行柄逐臂钉（基础带 i<6f6dd650()→6f6cabe0(i)；
      扩展带 [柄+0x1cc]≠0→[柄+0x1e8][i−基础]；越界→NULL）＝e0340:323 扫描路（仅基础
      带）与本走查器（含扩展带）的带差异定谳。
  S6  序言 cookie：mov eax,[0x6fb6a774]; xor eax,ebp; mov [ebp-4],eax 逐字节。

用法：python -I evidence/parsers/probe_e0281_walk_ev.py [--write|--check]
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-walk-ev.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(GAME_DIR, "Game.dll")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

LINES = []
CHECKS = []
MISSING = object()
FRZ = {
    "body:W:6f6f1c80": (0x6f6f1c80, 0x6f6f1eed, 195, "88218a9f8c8e6aae05e6f922fe64bf7b0d616bd99bd99aec47146ac778bc8465"),
    "body:C:6f6dd660": (0x6f6dd660, 0x6f6dd683, 16, "df17d6b0373d1ba6333dc23db1c60178227a852d6873d4b859b44eb769f4c23f"),
    "body:H:6f6cac30": (0x6f6cac30, 0x6f6cac88, 39, "2423afd33d68934ea25f69f21acaf05c362626f0b7a582a35f3b1579eeaf75f0"),
}

LINES[:] = []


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
        w("  站 %08x  %-8s %-34s [%s]%s" % (site, mnem, ops, bhex, "" if ok else "  [MISMATCH]"))


def rel_call(site, target):
    rel = (target - site - 5) & 0xFFFFFFFF
    return "e8" + struct.pack("<I", rel).hex()


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for blk in iter(lambda: f.read(1 << 20), b""):
            h.update(blk)
    return h.hexdigest()


W_LO, W_HI = 0x6F6F1C80, 0x6F6F1EED
C_LO, C_HI = 0x6F6DD660, 0x6F6DD683
H_LO, H_HI = 0x6F6CAC30, 0x6F6CAC88


def run_s0():
    w("== S0 哈希门 ==")
    g = sha256_file(GAME_DLL)
    we = sha256_file(WAR3_EXE)
    check("sha:game", g == GAME_SHA, g)
    check("sha:war3exe", we == WAR3_EXE_SHA, we)
    w("  Game.dll %s" % g)
    w("  War3.exe %s" % we)


def run_s1():
    w("== S1 三体界（体摘要 sha256＋尾字节） ==")
    for name, lo, hi in (("W:6f6f1c80", W_LO, W_HI), ("C:6f6dd660", C_LO, C_HI), ("H:6f6cac30", H_LO, H_HI)):
        cnt, sha = body_sha(lo, hi)
        frz("body:" + name, (lo, hi, cnt, sha))
        pro = tail_bytes(lo, 8).hex()
        w("  %s [%08x,%08x) %d 条·序言 %s·体摘要 sha256 %s…"
          % (name, lo, hi, cnt, pro, sha[:16]))
    for name, va, tail in (
        ("W", 0x6F6F1EE9, "8be55dc3"),
        ("W-ret", 0x6F6F1EEC, "c3"),
        ("C-ret", 0x6F6DD680, "c20400"),
        ("H-ret2", 0x6F6CAC85, "c20400"),
    ):
        got = tail_bytes(va, len(tail) // 2).hex()
        check("tail:%s" % name, got == tail, "%s exp %s" % (got, tail))
        w("  %s @%08x [%s]" % (name, va, got))
    padp = tail_bytes(0x6F6F1EED, 3).hex()
    check("pad:W", padp == "cccccc", padp)
    w("  W 体后 pad 前 3B %s" % padp)
    nb = tail_bytes(0x6F6F1EF0, 3).hex()
    check("next:6f6f1ef0-prologue", nb == "558bec", nb)
    w("  邻体 FUN_6f6f1ef0 序言 %s" % nb)


def run_s2():
    w("== S2 四段站级钉（FUN_6f6f1c80） ==")
    pins([
        (0x6F6F1C89, "mov", "eax, dword ptr [0x6fb6a774]", "a174a7b66f"),
        (0x6F6F1C8E, "xor", "eax, ebp", "33c5"),
        (0x6F6F1C90, "mov", "dword ptr [ebp - 4], eax", "8945fc"),
    ], "  序言 SEH cookie（DAT_6fb6a774 栈 cookie 形）：", src=(W_LO, W_HI))
    pins([
        (0x6F6F1C96, "call", "0x6f702730", rel_call(0x6F6F1C96, 0x6F702730)),
        (0x6F6F1C9D, "push", "1", "6a01"),
        (0x6F6F1CA1, "call", "0x6f6dd660", rel_call(0x6F6F1CA1, 0x6F6DD660)),
        (0x6F6F1CC3, "call", "0x6f6cac30", rel_call(0x6F6F1CC3, 0x6F6CAC30)),
        (0x6F6F1CCD, "call", "0x6f6e5c20", rel_call(0x6F6F1CCD, 0x6F6E5C20)),
        (0x6F6F1CD9, "call", "0x6f6cffc0", rel_call(0x6F6F1CD9, 0x6F6CFFC0)),
        (0x6F6F1CF0, "push", "0", "6a00"),
        (0x6F6F1CF2, "push", "0", "6a00"),
        (0x6F6F1CF4, "push", "esi", "56"),
        (0x6F6F1CF5, "push", "0x104", "6804010000"),
        (0x6F6F1D04, "call", "0x6f6cf840", rel_call(0x6F6F1D04, 0x6F6CF840)),
        (0x6F6F1D09, "mov", "edx, 1", "ba01000000"),
        (0x6F6F1D14, "call", "0x6f12aa60", rel_call(0x6F6F1D14, 0x6F12AA60)),
    ], "  段1 造物：CDestructableDB getter→6f6dd660(1) 全行数→行柄→门 e38→numVar→"
       "6f6cf840 六实参 (柄,buf,0x104,变体,0,0)=S 形→6f12aa60(edx=1) 注册：",
        src=(W_LO, W_HI))
    pins([
        (0x6F6F1D37, "call", "0x6f702ac0", rel_call(0x6F6F1D37, 0x6F702AC0)),
        (0x6F6F1D42, "call", "0x6f6dd660", rel_call(0x6F6F1D42, 0x6F6DD660)),
        (0x6F6F1D63, "call", "0x6f6cac30", rel_call(0x6F6F1D63, 0x6F6CAC30)),
        (0x6F6F1D6D, "call", "0x6f6e5c40", rel_call(0x6F6F1D6D, 0x6F6E5C40)),
        (0x6F6F1D79, "call", "0x6f6cffe0", rel_call(0x6F6F1D79, 0x6F6CFFE0)),
        (0x6F6F1DA0, "call", "0x6f6cf930", rel_call(0x6F6F1DA0, 0x6F6CF930)),
        (0x6F6F1DB0, "call", "0x6f12aa60", rel_call(0x6F6F1DB0, 0x6F12AA60)),
    ], "  段2 装饰：CDoodadDB getter→同链→门 e32→numVar→6f6cf930 四实参→注册：",
        src=(W_LO, W_HI))
    pins([
        (0x6F6F1DD3, "call", "0x6f706020", rel_call(0x6F6F1DD3, 0x6F706020)),
        (0x6F6F1DDE, "call", "0x6f6dd660", rel_call(0x6F6F1DDE, 0x6F6DD660)),
        (0x6F6F1DF3, "call", "0x6f6cac30", rel_call(0x6F6F1DF3, 0x6F6CAC30)),
        (0x6F6F1DFD, "call", "0x6f6e5c60", rel_call(0x6F6F1DFD, 0x6F6E5C60)),
        (0x6F6F1E15, "call", "0x6f6e6780", rel_call(0x6F6F1E15, 0x6F6E6780)),
        (0x6F6F1E25, "call", "0x6f12aa60", rel_call(0x6F6F1E25, 0x6F12AA60)),
    ], "  段3 单位：CUnitDB getter→门 e31·无 numVar→6f6e6780 三实参单发→注册：",
        src=(W_LO, W_HI))
    pins([
        (0x6F6F1E33, "call", "0x6f7064d0", rel_call(0x6F6F1E33, 0x6F7064D0)),
        (0x6F6F1E42, "call", "0x6f6dd650", rel_call(0x6F6F1E42, 0x6F6DD650)),
        (0x6F6F1E63, "call", "0x6f6cabe0", rel_call(0x6F6F1E63, 0x6F6CABE0)),
        (0x6F6F1EC2, "cmp", "edi, 3", "83ff03"),
        (0x6F6F1EC5, "jl", "0x6f6f1e70", "7ca9"),
        (0x6F6F1EDA, "jl", "0x6f6f1e60", "7c84"),
    ], "  段4 水面：CWaterDB getter→6f6dd650 无参计数→柄→三段循环 edi∈[0,3)（cmp 3 站"
       "＝「三段」伪码验证）：", src=(W_LO, W_HI))
    pins([
        (0x6F6F1EDC, "mov", "ecx, dword ptr [ebp - 4]", "8b4dfc"),
        (0x6F6F1EE4, "call", "0x6f771125", rel_call(0x6F6F1EE4, 0x6F771125)),
    ], "  尾 cookie check＝FUN_6f771125（EV21⑦ join）：", src=(W_LO, W_HI))
    # 变体循环边界站（四段）
    pins([
        (0x6F6F1D20, "jl", "0x6f6f1cf0", "7cce"),
        (0x6F6F1DBC, "jl", "0x6f6f1d90", "7cd2"),
        (0x6F6F1E31, "jl", "0x6f6f1df0", "7cbd"),
        (0x6F6F1EB3, "jl", "0x6f6f1e81", "7ccc"),
    ], "  四段变体内层循环回边站（esi∈[0,numVar/Var)）：", src=(W_LO, W_HI))


def run_s3():
    w("== S3 R45 join 两站语境（水面段） ==")
    pins([
        (0x6F6F1E6E, "xor", "edi, edi", "33ff"),
        (0x6F6F1E70, "push", "edi", "57"),
        (0x6F6F1E71, "push", "eax", "50"),
        (0x6F6F1E74, "call", "0x6f6e4e20", rel_call(0x6F6F1E74, 0x6F6E4E20)),
        (0x6F6F1E7B, "xor", "esi, esi", "33f6"),
    ], "  join 站一 0x6f6f1e74 call FUN_6f6e4e20＝三段循环头（ecx=柄，栈参 edi=段号"
       "[0,3)，返回 Var 计数→ebx）：", src=(W_LO, W_HI))
    pins([
        (0x6F6F1E8D, "push", "esi", "56"),
        (0x6F6F1E8E, "push", "0x104", "6804010000"),
        (0x6F6F1E93, "push", "eax", "50"),
        (0x6F6F1E94, "push", "edi", "57"),
        (0x6F6F1E95, "push", "dword ptr [ebp - 0x114]", "ffb5ecfeffff"),
        (0x6F6F1E9B, "call", "0x6f6e4d10", rel_call(0x6F6F1E9B, 0x6F6E4D10)),
        (0x6F6F1EA0, "mov", "edx, 1", "ba01000000"),
        (0x6F6F1EAB, "call", "0x6f12aa60", rel_call(0x6F6F1EAB, 0x6F12AA60)),
    ], "  join 站二 0x6f6f1e9b call FUN_6f6e4d10＝变体内层五实参压栈序 "
       "(esi=变体,0x104,buf,edi=段号,[ebp-0x114]=柄)→6f12aa60(edx=1)：", src=(W_LO, W_HI))


def run_s4():
    w("== S4 上游负结论三通道 ==")
    raw = img.data[TRA:TRA + TRS]
    targets = (W_LO,)
    for opc, tag in ((0xE8, "E8"), (0xE9, "E9")):
        hits = []
        for i in range(TRS - 5):
            if raw[i] == opc:
                rel = struct.unpack_from("<i", raw, i + 1)[0]
                site = TEXT_LO + i
                tgt = site + 5 + rel
                if tgt in targets:
                    hits.append(site)
        check("neg:%s" % tag, len(hits) == 0, "%d hits" % len(hits))
        w("  %s 直达 0x6f6f1c80：%d 命中" % (tag, len(hits)))
    pat = struct.pack("<I", W_LO)
    cnt = 0
    i = img.data.find(pat)
    while i >= 0:
        cnt += 1
        i = img.data.find(pat, i + 1)
    check("neg:imm32", cnt == 0, "%d hits" % cnt)
    w("  imm32 全文件 0x6f6f1c80：%d 命中＝无虚表/函数指针装载" % cnt)
    w("  三通道全零＝静态进入通道未定位（jump table/间接或 dead code＝沿留）")


def run_s5():
    w("== S5 行枚举原语补面 ==")
    pins([
        (0x6F6DD665, "mov", "edi, ecx", "8bf9"),
        (0x6F6DD667, "call", "0x6f6dd650", rel_call(0x6F6DD667, 0x6F6DD650)),
        (0x6F6DD66C, "cmp", "dword ptr [ebp + 8], 0", "837d0800"),
        (0x6F6DD672, "je", "0x6f6dd67d", "7409"),
        (0x6F6DD676, "call", "0x6f6dd5f0", rel_call(0x6F6DD676, 0x6F6DD5F0)),
        (0x6F6DD67B, "add", "eax, esi", "03c6"),
        (0x6F6DD680, "ret", "4", "c20400"),
    ], "  FUN_6f6dd660＝和形计数：FUN_6f6dd650()（基础带表数·e0340:323 join）＋"
       "(arg≠0?FUN_6f6dd5f0()（扩展带表数·空洞新钉）:0)＝全行数：", src=(C_LO, C_HI))
    pins([
        (0x6F6CAC38, "call", "0x6f6dd650", rel_call(0x6F6CAC38, 0x6F6DD650)),
        (0x6F6CAC42, "cmp", "edi, ebx", "3bfb"),
        (0x6F6CAC44, "jge", "0x6f6cac55", "7d0f"),
        (0x6F6CAC49, "call", "0x6f6cabe0", rel_call(0x6F6CAC49, 0x6F6CABE0)),
        (0x6F6CAC52, "ret", "4", "c20400"),
        (0x6F6CAC55, "cmp", "dword ptr [esi + 0x1cc], 0", "83becc01000000"),
        (0x6F6CAC5C, "jne", "0x6f6cac67", "7509"),
        (0x6F6CAC76, "jge", "0x6f6cac5e", "7de6"),
        (0x6F6CAC78, "mov", "eax, dword ptr [esi + 0x1e8]", "8b86e8010000"),
        (0x6F6CAC7E, "mov", "eax, dword ptr [eax + edi*4]", "8b04b8"),
        (0x6F6CAC85, "ret", "4", "c20400"),
    ], "  FUN_6f6cac30＝两带行柄取值：基础带 i<6f6dd650()→6f6cabe0(i)；越界→扩展带门 "
       "[柄+0x1cc]≠0→补偿 i−基础<[柄+0x1e4]→[柄+0x1e8][i−基础]；越界双带→NULL 臂：",
        src=(H_LO, H_HI))
    w("  带差异定谳：e0340:323 全表扫描路＝仅基础带（6f6dd650×6f6cabe0）；本走查器 "
      "FUN_6f6f1c80＝6f6dd660(1) 含扩展带全行数＋FUN_6f6cac30 两带行柄＝走查含扩展带行。")


def main():
    if not GEN and not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_walk_ev.py [--write|--check] [--gen]")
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
