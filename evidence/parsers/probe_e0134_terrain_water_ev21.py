# -*- coding: utf-8 -*-
"""E-0134④ 域 AUDIO-EV21：terrain 水面记录域（WaterLevelInfo）逐式＋每格地表均高数组（unreal）＋
TerrainTexture 条目域＋EH unwind 目录全成员表（2026-12-15，音频线轮 44 TERRAIN-WATER-EV）。

消费面：audio 台账轮 43（TERRAIN308-EV）沿留移交①②——
  ① WaterLevelInfo 记录域逐式（FUN_6f743420／FUN_6f743ec0／FUN_6f727df0）＋FUN_6f72b270／FUN_6f72b370 体级。
  ② TerrainTexture 条目 +4／+8／+0xc 语义与注册上游调用方逐站＋ctor EH funclet 目录全成员表。
查库先行：本面大半在库——E-0300 增补十一 D／十二／二十／二十一（raw ev49-a/b/c/d·ev52-a）与 e0268-b raw
  已有 FUN_6f743420／6f70e1a0／6f72b160／6f72b270／6f71ef30／6f719230／6f727df0／6f6c0810／6f713e40／6f713e90
  的 Ghidra 伪码与 uc_emu32 关键字段对拍；E-0252／E-0282／E-0299 已有注册族。本探针只补在库未覆盖面
  （站级字节钉、列序号机械配对、记录头与内嵌容器、运行期字段、每格均高数组、unwind 目录全表、条目读者）。

零桥 capstone 真字节（零 REA job、零进程、零视觉判读、零 crates、零 unicorn/执行台）：
  S1  CWaterDB 49 列名表＋vtable 槽 0..8＋槽 5..8 四取值体。
  S2  21 个列取值体的列序号（机械提取 push imm→call）＋alphaMode 跳表。
  S3  CWaterDB 行装载体 FUN_6f719230：取值调用→行偏移存储 机械配对。
  S4  WaterLevelInfo 行填充体 FUN_6f743420：行偏移→记录偏移 机械配对＋特殊站钉＋记录域全表合成。
  S5  元素子构造 FUN_6f70e1a0 零初始化集＋水层初始化 FUN_6f72b160 参数站＋水行 id 体 FUN_6f743ec0。
  S6  每格地表均高数组（CArray<unreal>@terrain+0x77c）：构建体 FUN_6f72b370＋读者 FUN_6f727e60＋
      转发桩 FUN_6f7707b0＋软浮点 unreal 四原语＋角点全加成地面高 FUN_6f727ab0＋容器域普查。
  S7  EH unwind 目录 A（ctor·38 项）／B（地形大析构体·37 项）全成员表＋FuncInfo 头。
  S8  TerrainTexture 条目写方两体钉表＋0xf4 读站普查与条目域读者分类。
  S9  注册上游逐站：FUN_6f73d020 三站（字母路径体＋CTextureListUndoable 两虚槽）／FUN_6f722f10 三站。
  S10 __security_check_cookie（FUN_6f771125）身份。
  S11 join 叙事。

用法：python -I evidence/parsers/probe_e0134_terrain_water_ev21.py [--write|--check]
（--gen＝开发期冻结值产出，非验证口径。）
"""
import bisect
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

try:
    import capstone  # noqa: F401
except ModuleNotFoundError:
    sys.path.insert(0, os.path.normpath(os.path.join(ROOT, ".local", "pylib")))
    import capstone  # noqa: F401

from probe_e0134_terrain308_ev20 import ANCH, BAND, DIGEST, DLL, GETTER, Image, conf, func_of, scan_value  # noqa: E402

WRITE = "--write" in sys.argv
GEN = "--gen" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0134-terrain-water-audio-ev21.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
STORM = os.path.join(GAME_DIR, "Storm.dll")
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

REG = capstone.x86.X86_OP_REG
IMM = capstone.x86.X86_OP_IMM
MEM = capstone.x86.X86_OP_MEM
XMM0 = capstone.x86.X86_REG_XMM0

LINES = []
CHECKS = []
MISSING = object()


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        print("[RED] %s  %s" % (name, detail))


def frz(key, value):
    """冻结值对拍（GEN 模式只产出不判定）。"""
    if GEN:
        print("FRZ[%r] = %s" % (key, lit(value)))
        return True
    exp = FRZ.get(key, MISSING)
    ok = exp == value
    check("frz:" + key, ok, "" if ok else "got %r exp %r" % (value, exp))
    return ok


def lit(v):
    """GEN 输出字面量（整数按十六进制）。"""
    if isinstance(v, bool) or v is None:
        return repr(v)
    if isinstance(v, int):
        return "0x%08x" % v if v >= 0 else str(v)
    if isinstance(v, tuple):
        return "(" + ", ".join(lit(x) for x in v) + ("," if len(v) == 1 else "") + ")"
    if isinstance(v, list):
        return "[" + ", ".join(lit(x) for x in v) + "]"
    return repr(v)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for blk in iter(lambda: f.read(1 << 20), b""):
            h.update(blk)
    return h.hexdigest()


def n(s):
    return s.replace(" ", "")


img = Image(DLL)
NAME, TVA, TVS, TRA, TRS = img.text
TEXT_LO, TEXT_HI = TVA, TVA + TVS


def ins(lo, hi):
    return [x for x in img.md.disasm(img.code(lo, hi - lo + 16), lo) if x.address < hi]


def e8_targets():
    out = set()
    d = img.data
    i = d.find(b"\xe8", TRA, TRA + TRS - 4)
    while i >= 0:
        va = TVA + (i - TRA)
        rel = struct.unpack_from("<i", d, i + 1)[0]
        t = (va + 5 + rel) & 0xFFFFFFFF
        if TEXT_LO <= t < TEXT_HI:
            out.add(t)
        i = d.find(b"\xe8", i + 1, TRA + TRS - 4)
    return out


E8T = e8_targets()


def tail_ok(hi, tail):
    o = img.off(hi)
    if tail.startswith("pad1:"):          # hi 前一字节为 CC/INT3 填充
        return img.data[o - 1] in (0xCC, 0xF3)
    want = bytes.fromhex(tail)            # hi 起的字节＝下一函数序言等（无填充打包区）
    return img.data[o:o + len(want)] == want


def body(name, lo, hi, tail, title):
    ls = ["%08x %s %s" % (x.address, x.mnemonic, x.op_str) for x in ins(lo, hi)]
    got = hashlib.sha256("\n".join(ls).encode()).hexdigest()
    frz("body:" + name, (lo, hi, len(ls), got))
    check("tail:" + name, tail_ok(hi, tail), "tail bytes at %08x" % hi)
    w("%s [%08x,%08x)（%d 条线性·体摘要 sha256 %s…）：" % (title, lo, hi, len(ls), got[:16]))


def pins(lo, hi, table, title):
    tbl = {x.address: (x.mnemonic, x.op_str) for x in ins(lo, hi)}
    for site, mnem, ops in table:
        got = tbl.get(site)
        ok = got is not None and got[0] == mnem and n(got[1]) == n(ops)
        check("pin:%08x" % site, ok, "%s %s" % got if got else "not-in-body")
        w("    %08x  %s %s" % (site, mnem, ops))


def call_sites(target):
    """E8／E9 站（字节扫描＋站址解码 size=5 复核）＋全镜像 dword 引用。"""
    out8, out9 = [], []
    d = img.data
    for opc, sink in ((0xE8, out8), (0xE9, out9)):
        i = d.find(bytes([opc]), TRA, TRA + TRS - 4)
        while i >= 0:
            va = TVA + (i - TRA)
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if (va + 5 + rel) & 0xFFFFFFFF == target:
                x = img.dis(va, 1)
                if x and x[0].size == 5:
                    sink.append(va)
            i = d.find(bytes([opc]), i + 1, TRA + TRS - 4)
    pat = struct.pack("<I", target)
    refs = []
    i = d.find(pat)
    while i >= 0:
        for sname, v, vs, ra, rs in img.secs:
            if ra <= i < ra + rs:
                refs.append("%s:%08x" % (sname.lstrip("."), v + (i - ra)))
        i = d.find(pat, i + 1)
    return out8, out9, refs


def reach(entry, site):
    """自 entry 线性解码可达 site（未先遇 ret/jmp 后随填充或 E8 目标入口界）。"""
    for x in img.md.disasm(img.code(entry, site + 16 - entry), entry):
        if x.address == site:
            return True
        if x.address > site:
            return False
        if x.mnemonic.startswith("ret") or x.mnemonic.startswith("jmp"):
            nxt = x.address + x.size
            o = img.off(nxt)
            if img.data[o] in (0xCC, 0xF3):
                return False
            if nxt in E8T and nxt != entry:
                return False
    return False


def hosts(sites):
    """站→真入口：最近可达锚点起逐锚点向前回溯（前一锚点可达当前起点即并入）。"""
    out = []
    for site in sites:
        k = bisect.bisect_right(ANCH, site) - 1
        j = k
        ent = 0
        while j >= 0 and site - ANCH[j] <= 0x8000:
            if reach(ANCH[j], site):
                ent = ANCH[j]
                break
            j -= 1
        while ent:
            p = bisect.bisect_left(ANCH, ent) - 1
            if p < 0 or ent - ANCH[p] > 0x4000 or not reach(ANCH[p], ent):
                break
            ent = ANCH[p]
        out.append(ent)
    return out


def s0_identity():
    got = (sha256_file(DLL), sha256_file(WAR3_EXE), sha256_file(STORM))
    check("game-dll-sha256", got[0] == DIGEST, got[0])
    check("war3-exe-sha256", got[1] == WAR3_EXE_SHA, got[1])
    check("storm-dll-sha256", got[2] == STORM_SHA, got[2])
    w("S0 目标身份：Game.dll sha256 %s…／War3.exe %s…／Storm.dll %s…（三哈希门 PASS）。" % (
        got[0][:16], got[1][:16], got[2][:16]))
    w("")


# ---------------------------------------------------------------- S1 CWaterDB 列名表与 vtable
COLTAB = 0x6FA510D8
CWVT = 0x6FA5304C


def col_td(vt):
    col = img.u32(vt - 4)
    td = img.u32(col + 12)
    return col, td, img.cstr(td + 8)


def s1_coldb():
    w("S1 CWaterDB（`.?AVCWaterDB@@`）列名表与 vtable：")
    names = tuple(img.cstr(img.u32(COLTAB + 4 * i)) for i in range(49))
    frz("COLNAMES", names)
    frz("CWATERDB_VT", tuple(img.u32(CWVT + 4 * s) for s in range(9)))
    frz("CWATERDB_COL", col_td(CWVT))
    pins(0x6F6C0810, 0x6F6C0880, [
        (0x6F6C083A, "push", "0x6fa53070"),
        (0x6F6C083F, "push", "0x6fa53078"),
        (0x6F6C0844, "call", "0x6f6c0670"),
        (0x6F6C0850, "mov", "esi, 0x6fa510d8"),
        (0x6F6C0855, "mov", "dword ptr [edi], 0x6fa5304c"),
        (0x6F6C0866, "call", "0x6f6c5880"),
        (0x6F6C086E, "cmp", "esi, 0x6fa5119c"),
    ], "ctor FUN_6f6c0810 列名注册环")
    w("  列名表 0x6fa510d8..0x6fa5119c（49 项·指针解串）：")
    for i, s in enumerate(names):
        w("    [%2d] %2d 0x%02x %s" % (i, i, i, s))
    slots = [img.u32(CWVT + 4 * s) for s in range(9)]
    for s, t in enumerate(slots):
        w("  vtable 0x6fa5304c 槽 %d（+%#x）→ %08x" % (s, 4 * s, t))
    body("slot5", 0x6F6D0D30, 0x6F6D0D57, "cc", "槽 5（字符串·vt+0x14）FUN_6f6d0d30")
    body("slot6", 0x6F6CF0F0, 0x6F6CF110, "558bec", "槽 6（整数·vt+0x18）FUN_6f6cf0f0")
    body("slot7", 0x6F6CE900, 0x6F6CE920, "558bec", "槽 7（浮点 st(0)·vt+0x1c）FUN_6f6ce900")
    body("slot8", 0x6F6D1C60, 0x6F6D1C87, "cc", "槽 8（浮点出参指针·vt+0x20）FUN_6f6d1c60")
    body("wrap_h", 0x6F6D3690, 0x6F6D36A4, "cc", "包装 FUN_6f6d3690（槽 7·列 0·ret 4）")
    body("wrap_href", 0x6F6D36B0, 0x6F6D36C8, "cc", "包装 FUN_6f6d36b0（槽 8·列 0·出参指针穿透·ret 8）")
    pins(0x6F6D3690, 0x6F6D36C8, [
        (0x6F6D3695, "push", "0"),
        (0x6F6D369A, "mov", "eax, dword ptr [eax + 0x1c]"),
        (0x6F6D36B5, "push", "0"),
        (0x6F6D36BD, "call", "dword ptr [eax + 0x20]"),
        (0x6F6D36C0, "mov", "eax, dword ptr [ebp + 8]"),
        (0x6F6D36C4, "ret", "8"),
    ], "两包装体列号 0（height）")
    c8, c9, _ = call_sites(0x6F6D36B0)
    frz("WRAP_HREF_CALLERS", (c8, c9))
    w("  FUN_6f6d36b0 调用站 E8 %d＝%s（全引擎唯一＝每格均高数组构建体）。" % (
        len(c8), " ".join("%08x" % s for s in c8)))
    w("")


# ---------------------------------------------------------------- S2 取值体列序号
GETTERS = [
    ("height", 0x6F6D3690), ("texFile", 0x6F6E5B80), ("numTex", 0x6F6DD930), ("texRate", 0x6F6E5BE0),
    ("texOffset", 0x6F6E5BC0), ("alphaMode", 0x6F6C6130), ("lighting", 0x6F6E7280), ("impassable", 0x6F6D39D0),
    ("cells", 0x6F6C7350), ("mmColor", 0x6F6DB680), ("vec9", 0x6F6DB4A0), ("vec12", 0x6F6DAB80),
    ("vec15", 0x6F6CA380), ("revX", 0x6F6E25B0), ("revY", 0x6F6E25D0), ("shoreInFog", 0x6F6E4E00),
    ("Smin", 0x6F6E4C40), ("Smax", 0x6F6E4C20), ("Dmin", 0x6F6CA080), ("Dmax", 0x6F6CA060),
]
GETTER_HI = {
    0x6F6D3690: 0x6F6D36A4, 0x6F6E5B80: 0x6F6E5B98, 0x6F6DD930: 0x6F6DD941, 0x6F6E5BE0: 0x6F6E5BF3,
    0x6F6E5BC0: 0x6F6E5BD1, 0x6F6C6130: 0x6F6C617C, 0x6F6E7280: 0x6F6E7298, 0x6F6D39D0: 0x6F6D39E8,
    0x6F6C7350: 0x6F6C7362, 0x6F6DB680: 0x6F6DB6A0, 0x6F6DB4A0: 0x6F6DB4F6, 0x6F6DAB80: 0x6F6DABD6,
    0x6F6CA380: 0x6F6CA3D6, 0x6F6E25B0: 0x6F6E25C8, 0x6F6E25D0: 0x6F6E25E8, 0x6F6E4E00: 0x6F6E4E18,
    0x6F6E4C40: 0x6F6E4C5D, 0x6F6E4C20: 0x6F6E4C3D, 0x6F6CA080: 0x6F6CA09D, 0x6F6CA060: 0x6F6CA07D,
}
GETTER_SET = {a for _, a in GETTERS}


def getter_cols(lo, hi):
    """机械提取：每个 call 之前、自上一 call 起的 imm 压栈序列（内存压栈不计）。"""
    out = []
    pend = []
    for x in ins(lo, hi):
        if x.mnemonic == "push" and x.operands and x.operands[0].type == IMM:
            pend.append(x.operands[0].imm & 0xFFFFFFFF)
        elif x.mnemonic == "call":
            out.append((x.address, tuple(pend)))
            pend = []
    return out


def s2_getters():
    w("S2 CWaterDB 列取值体列序号（机械提取：call 前的 imm 压栈序列＝列号·压栈逆序）：")
    names = [img.cstr(img.u32(COLTAB + 4 * i)) for i in range(49)]
    table = []
    for tag, a in GETTERS:
        hi = GETTER_HI[a]
        cols = getter_cols(a, hi)
        table.append((a, tuple("%08x:%s" % (c, ",".join("%d" % v for v in p)) for c, p in cols)))
        flat = sorted({v for _, p in cols for v in p})
        w("  %s FUN_%08x [%08x,%08x)：%s  ⇐ %s" % (
            tag, a, a, hi, "；".join("call %08x 前压 [%s]" % (c, ",".join("%d" % v for v in p)) for c, p in cols),
            "/".join(names[v] for v in flat)))
    frz("GETTER_COLS", tuple(table))
    # alphaMode 跳表与映射
    tbl = tuple(img.u32(0x6F6C617C + 4 * i) for i in range(5))
    frz("ALPHA_JUMPTABLE", tbl)
    mp = []
    for i, t in enumerate(tbl):
        x = img.dis(t, 1)[0]
        mp.append((t, x.mnemonic, x.op_str))
    frz("ALPHA_MAP", tuple("%s %s" % (m, o) for _, m, o in mp))
    pins(0x6F6C6130, 0x6F6C6190, [
        (0x6F6C6135, "push", "5"),
        (0x6F6C613A, "call", "dword ptr [eax + 0x18]"),
        (0x6F6C613D, "cmp", "eax, 4"),
        (0x6F6C6140, "ja", "0x6f6c6176"),
        (0x6F6C6142, "jmp", "dword ptr [eax*4 + 0x6f6c617c]"),
        (0x6F6C6176, "xor", "eax, eax"),
    ], "alphaMode 映射体 FUN_6f6c6130（列 5→混合档号）")
    w("  alphaMode 跳表 0x6f6c617c 五项＝%s；映射＝%s；越界（>4）→ 0（站 0x6f6c6176）。" % (
        " ".join("%08x" % t for t in tbl), "；".join("%08x %s" % (t, s) for (t, s) in zip(tbl, frz_alpha_map()))))
    w("")


def frz_alpha_map():
    mp = []
    for i in range(5):
        t = img.u32(0x6F6C617C + 4 * i)
        x = img.dis(t, 1)[0]
        mp.append("%s %s" % (x.mnemonic, x.op_str))
    return mp


# ---------------------------------------------------------------- S3 行装载体配对
LOADER = (0x6F719230, 0x6F719470)


def loader_pairs():
    """FUN_6f719230：每个列取值 call 之后、下一 call 之前，对行基址寄存器 ebx 的存储偏移。"""
    res = []
    cur = None
    for x in ins(*LOADER):
        if x.mnemonic == "call":
            t = int(x.op_str, 16) if x.op_str.startswith("0x") else 0
            cur = (x.address, t) if t in GETTER_SET else None
            continue
        if cur is None or not x.operands or x.operands[0].type != MEM:
            continue
        m = x.operands[0].mem
        if img.md.reg_name(m.base) != "ebx" or m.index != 0:
            continue
        if x.mnemonic in ("mov", "fstp", "movq") and (x.mnemonic != "mov" or x.operands[1].type == REG):
            res.append((cur[0], cur[1], m.disp))
    return res


def s3_loader():
    w("S3 CWaterDB 行装载体 FUN_6f719230（行对象＝FUN_6f72c250 桶摘插节点·thiscall(db,行键)）：")
    body("loader", LOADER[0], LOADER[1], "558bec", "行装载体全形")
    pairs = loader_pairs()
    frz("LOADER_PAIRS", tuple(pairs))
    by = {}
    for c, t, k in pairs:
        by.setdefault(k, (t, c))
    pins(LOADER[0], LOADER[1], [
        (0x6F719244, "call", "0x6f6d5740"),
        (0x6F71925A, "call", "0x6f17a710"),
        (0x6F71926B, "call", "0x6f72c250"),
        (0x6F719276, "mov", "dword ptr [ebx], esi"),
        (0x6F71927E, "mov", "dword ptr [ebx + 0x14], ecx"),
        (0x6F719283, "mov", "dword ptr [ebx + 0x18], edi"),
        (0x6F719286, "call", "0x6f6d3690"),
        (0x6F71928B, "fmul", "dword ptr [0x6f95d80c]"),
        (0x6F719291, "lea", "eax, [ebx + 0x20]"),
        (0x6F719294, "push", "0x104"),
        (0x6F7192A0, "call", "0x6f6e5b80"),
        (0x6F71929D, "fstp", "dword ptr [ebx + 0x1c]"),
        (0x6F719461, "cmp", "ebx, 3"),
    ], "行装载体关键站")
    w("  机械配对（取值调用站→行偏移存储）：")
    for c, t, k in pairs:
        w("    call %08x→FUN_%08x ⇒ [row+0x%x]" % (c, t, k))
    w("  字符串列 texFile（列 1）经 FUN_6f6e5b80(行,[ebx+0x20],0x104) 出参直写（站 0x6f719291 lea）＝行 +0x20 起 0x104 字节。")
    w("  尾段 3 组岸波精灵串（i<3：FUN_6f6e4e20(row,i) 计数＋FUN_6f6e4d10(row,i,buf,0x104,j) 逐串·"
      "步长 0x208／组、0x104／串·行 +0x184/+0x190 起）＝推定列组 shoreSFile/shoreSVar·shoreOCFile/"
      "shoreOCVar·shoreICFile/shoreICVar（22..27）——两取值体内业未逐＝推定（沿留）。")
    w("")


# ---------------------------------------------------------------- S4 行填充体与记录域全表
FILL = (0x6F743420, 0x6F7436D0)


def fill_pairs():
    """FUN_6f743420：edi＝行对象、ebx＝记录；「mov/movq REG,[edi+R]」后首个「mov/movq [ebx+K],REG」配对。"""
    res = []
    src = None
    for x in ins(*FILL):
        ops = x.operands
        if x.mnemonic == "mov" and len(ops) == 2 and ops[1].type == MEM and ops[1].mem.index == 0 \
                and img.md.reg_name(ops[1].mem.base) == "edi" and ops[0].type == REG:
            src = (img.md.reg_name(ops[0].reg), ops[1].mem.disp)
        elif x.mnemonic == "movq" and ops[1].type == MEM and ops[1].mem.index == 0 \
                and img.md.reg_name(ops[1].mem.base) == "edi":
            src = ("xmm0", ops[1].mem.disp)
        elif src and x.mnemonic in ("mov", "movq") and ops[0].type == MEM and ops[0].mem.index == 0 \
                and img.md.reg_name(ops[0].mem.base) == "ebx" and ops[1].type == REG:
            r = "xmm0" if ops[1].reg == XMM0 else img.md.reg_name(ops[1].reg)
            if r == src[0]:
                res.append((x.address, ops[0].mem.disp, src[1]))
                src = None
    return res


def col_of_row(pairs):
    by = {}
    for c, t, k in pairs:
        by.setdefault(k, (t, c))
    out = {}
    for k, (t, c) in by.items():
        cols = [v for _, p in getter_cols(t, GETTER_HI[t]) for v in p]
        if len(cols) == 3:                      # 连续三元组（三 float 列）
            base = min(x for x in by if by[x][0] == t)
            out[k] = (t, cols[0] + (k - base) // 4)
        elif len(cols) == 1:
            out[k] = (t, cols[0])
        else:                                   # 四色打包列组
            out[k] = (t, tuple(cols))
    return out


def s4_fill():
    w("S4 WaterLevelInfo 行填充体 FUN_6f743420（thiscall(ecx=水行 4CC·edx=记录)·唯一调用站 0x6f72b1e8∈FUN_6f72b160）：")
    body("fill", FILL[0], FILL[1], "558bec", "行填充体全形（体尾 ret 后紧随下一函数序言＝无填充打包区）")
    pairs = fill_pairs()
    frz("FILL_PAIRS", tuple(pairs))
    names = [img.cstr(img.u32(COLTAB + 4 * i)) for i in range(49)]
    corr = col_of_row(loader_pairs())
    table = []
    for _, k, r in pairs:
        t, col = corr[r]
        nm = names[col] if isinstance(col, int) else "/".join(names[v] for v in col)
        table.append((k, r, col if isinstance(col, int) else -1, nm))
    table = tuple(table)
    frz("RECORD_TABLE", table)
    pins(FILL[0], FILL[1], [
        (0x6F74343A, "call", "0x6f727df0"),
        (0x6F743441, "mov", "dword ptr [ebx], esi"),
        (0x6F743443, "push", "0x104"),
        (0x6F743448, "lea", "eax, [ebx + 4]"),
        (0x6F74344B, "lea", "ecx, [edi + 0x20]"),
        (0x6F743450, "call", "0x6f120634"),
        (0x6F743458, "lea", "esi, [ebx + 0x13c]"),
        (0x6F743505, "mov", "eax, 8"),
        (0x6F74350A, "cmp", "dword ptr [edi + 0x138], 0"),
        (0x6F743511, "cmove", "eax, ecx"),
        (0x6F743514, "mov", "dword ptr [ebx + 0x158], eax"),
        (0x6F74351A, "mov", "edi, dword ptr [edi + 0x128]"),
        (0x6F743520, "cmp", "edi, dword ptr [esi + 4]"),
        (0x6F743525, "cmp", "edi, dword ptr [esi]"),
        (0x6F743539, "call", "0x6f131b30"),
        (0x6F743561, "call", "0x6f1352b0"),
        (0x6F743566, "mov", "dword ptr [esi + 4], edi"),
        (0x6F743575, "push", "0x6f9701e8"),
        (0x6F74359A, "call", "0x6f6fe6d0"),
        (0x6F7435A8, "mov", "dword ptr [eax], 0x400000c0"),
        (0x6F7435AE, "call", "0x6f1974f0"),
        (0x6F7435BB, "mov", "dword ptr [eax + esi*4], ecx"),
        (0x6F7435CB, "movss", "xmm1, dword ptr [0x6f950d8c]"),
        (0x6F7435D9, "mov", "dword ptr [ebp - 0x118], 1"),
        (0x6F7435E5, "mov", "dword ptr [ebp - 0x114], 1"),
        (0x6F7435FA, "mulss", "xmm0, dword ptr [0x6f95d80c]"),
        (0x6F743609, "mov", "dword ptr [ebx + 0x174], 0"),
        (0x6F743613, "divss", "xmm1, xmm0"),
        (0x6F743617, "mov", "dword ptr [ebx + 0x178], 0"),
        (0x6F74369E, "movq", "qword ptr [ebx + 0x15c], xmm0"),
        (0x6F7436AE, "movq", "qword ptr [ebx + 0x168], xmm0"),
        (0x6F7436B6, "mov", "dword ptr [ebx + 0x164], eax"),
        (0x6F7436BC, "mov", "dword ptr [ebx + 0x170], 1"),
        (0x6F7436C7, "call", "0x6f771125"),
        (0x6F7436CF, "ret", ""),
    ], "行填充体特殊站")
    scaled = [(x.address, x.operands[0].mem.disp) for x in ins(0x6F743621, 0x6F743698)
              if x.mnemonic == "movss" and x.operands[0].type == MEM]
    frz("FILL_SCALED", tuple(scaled))
    frz("FILL_CONSTS", (img.u32(0x6F950D8C), img.u32(0x6F95D80C), img.r(0x6F9701E8, 7),
                        img.u32(0x6FB593D4), img.u32(0x6FBB81D4)))
    w("  记录域全表（机械合成：行填充存储站｜记录偏移←行偏移｜Water.slk 列）：")
    for (site, k, r), (_, _, col, nm) in zip(pairs, table):
        w("    %08x  rec +0x%03x ← row +0x%03x ⇐ 列 %d %s" % (site, k, r, col, nm))
    w("  缩放站（×1/(cells×128.0)）：" + "／".join("+0x%x@%08x" % (k, a) for a, k in scaled))
    w("  定谳：记录头 {+0＝水行 4CC（esi＝ecx 实参·站 0x6f743441）｜+4..+0x107＝texFile 串拷贝"
      "（FUN_6f120634(dst=[ebx+4],src=[row+0x20],0x104)·站 0x6f743450）}；浮点/整数域 13 站见上表（qword "
      "存储站 0x6f74347d／0x6f743499／0x6f7434b5 各携两 float：+0x11c/+0x120←minX/minY、+0x110/+0x114←"
      "maxX/maxY、+0x128/+0x12c←rateX/rateY）；+0x158＝(行 lighting≠0) ? 8 : 9（cmove 站 0x6f743511·cmp "
      "[row+0x138]）；内嵌 CArray<HTEXTURE>@+0x13c（esi＝ebx+0x13c·站 0x6f743458）：容量 +0x13c／计数 "
      "+0x140←行 numTex（[row+0x128]·站 0x6f743566）／基 +0x144／粒度 +0x148（增长：n>[esi+4]∧n>[esi]→"
      "粒度缺省 FUN_6f131b30／Reserve FUN_6f1352b0·站 0x6f743539/0x6f743561）；逐帧 i<numTex："
      "sprintf(buf,\"%s%02d\",texFile,i)→FUN_6f6fe6d0(buf,0,1,1)（站 0x6f74359a·edx=0＝无旗标指针）→空则 "
      "FUN_6f1974f0(0x400000c0) 纯色（站 0x6f7435ae）→[基+i*4]（站 0x6f7435bb）；缩放 inv＝1.0[0x6f950d8c]"
      "/(cells×128.0[0x6f95d80c]) 乘 maxX/maxY/minX/minY/rateX/rateY 六域；运行期初值：+0x15c/+0x160＝0"
      "（UV 滚动）／+0x164＝0（Z 偏移）／+0x168／+0x16c＝1（运行期状态位·位语义沿留）／+0x170＝1／+0x174＝0（动画时间）／"
      "+0x178＝0（纹理帧号）。在库 join：E-0300 增补十一 D「关键字段精确式」与增补十二 A/C（maxZ=+0x118／"
      "minZ=+0x124／revX=+0x134／revY=+0x138／texRate=+0x150／texOffset=+0x14c／+0x15c·+0x160 UV／+0x164 Z／"
      "+0x174 时间／+0x178 帧号）与本表逐项对合。")
    w("")


# ---------------------------------------------------------------- S5 子构造／水层初始化参数站／水行 id 体
def s5_init():
    w("S5 元素子构造 FUN_6f70e1a0 零初始化集＋水层初始化 FUN_6f72b160 参数站＋水行 id 体 FUN_6f743ec0：")
    body("e1a0", 0x6F70E1A0, 0x6F70E235, "cc", "子构造 FUN_6f70e1a0（this＝元素+0x110）")
    zero = []
    for x in ins(0x6F70E1A0, 0x6F70E235):
        if x.mnemonic == "mov" and x.operands[0].type == MEM and x.operands[1].type == IMM \
                and x.operands[1].imm == 0:
            zero.append(0x110 + x.operands[0].mem.disp)
    frz("E1A0_ZERO", tuple(zero))
    pins(0x6F73BC93, 0x6F73BCB7, [
        (0x6F73BC93, "mov", "ecx, dword ptr [esi + 8]"),
        (0x6F73BC96, "add", "ecx, ebx"),
        (0x6F73BC9A, "add", "ecx, 0x110"),
        (0x6F73BCA0, "call", "0x6f70e1a0"),
        (0x6F73BCAE, "dec", "eax"),
        (0x6F73BCB2, "jne", "0x6f73bc93"),
        (0x6F73BCB4, "mov", "dword ptr [esi + 4], edi"),
    ], "SetCount FUN_6f73bc40 新元素子构造环")
    w("  零初始化偏移（元素基）：" + "／".join("+0x%x" % z for z in zero) + "。")
    w("  ⇒ WaterLevelInfo 记录＝{+0 水行 4CC｜+4 texFile[0x104]｜+0x110 起子对象（高/界/速率/内嵌 HTEXTURE 容器/"
      "动画域·0x6c 字节）}，步长 0x17c；子构造只清指针/容器/运行期域，+0x14c..+0x158 与 +0x178 由行填充体赋值。")
    pins(0x6F72B160, 0x6F72B264, [
        (0x6F72B1B2, "call", "0x6f73bc40"),
        (0x6F72B1B7, "mov", "cl, byte ptr [esi + 0x1d0]"),
        (0x6F72B1BD, "mov", "edx, 1"),
        (0x6F72B1C2, "call", "0x6f743ec0"),
        (0x6F72B1CB, "call", "0x6f727df0"),
        (0x6F72B1D7, "mov", "cl, 0x4c"),
        (0x6F72B1D9, "call", "0x6f743ec0"),
        (0x6F72B1E0, "mov", "edx, dword ptr [esi + 0x310]"),
        (0x6F72B1E8, "call", "0x6f743420"),
        (0x6F72B1EF, "mov", "edx, 0x6fa593a8"),
        (0x6F72B1F4, "mov", "ecx, 0x6fa593bc"),
        (0x6F72B1F9, "call", "0x6f701dd0"),
        (0x6F72B1FE, "mov", "cl, byte ptr [esi + 0x1d0]"),
        (0x6F72B206, "fstp", "dword ptr [esi + 0x31c]"),
        (0x6F72B20C, "call", "0x6f743ec0"),
        (0x6F72B213, "call", "0x6f727df0"),
        (0x6F72B21D, "mov", "edx, dword ptr [eax + 0x124]"),
        (0x6F72B228, "mov", "dword ptr [esi + 0x320], edx"),
        (0x6F72B22E, "mov", "edx, dword ptr [eax + 0x180]"),
        (0x6F72B234, "mov", "dword ptr [esi + 0x734], edx"),
        (0x6F72B23A, "mov", "edx, 0x6fa593c4"),
        (0x6F72B23F, "mov", "eax, dword ptr [eax + 0x13c]"),
        (0x6F72B247, "mov", "dword ptr [esi + 0x738], eax"),
        (0x6F72B24D, "call", "0x6f701dd0"),
        (0x6F72B254, "fstp", "dword ptr [esi + 0x730]"),
        (0x6F72B25A, "call", "0x6f72b270"),
    ], "水层初始化 FUN_6f72b160 参数站（体摘要见增补 AUDIO-EV20 S5）")
    body("ec0", 0x6F743EC0, 0x6F743F10, "8b41", "水行 id 体 FUN_6f743ec0（thiscall 约定外·cl=tileset 字母·edx=档）")
    pins(0x6F743EC0, 0x6F743F10, [
        (0x6F743ED1, "cmp", "edx, 2"),
        (0x6F743ED4, "mov", "eax, 0x6fa59398"),
        (0x6F743ED9, "mov", "esi, 0x6fa5939c"),
        (0x6F743EDE, "cmovne", "eax, esi"),
        (0x6F743EE2, "movsx", "eax, cl"),
        (0x6F743EE6, "push", "0x6fa593a0"),
        (0x6F743EF1, "call", "0x6f1205d4"),
        (0x6F743EFC, "call", "0x6f6c8d20"),
    ], "水行 id 体关键站")
    frz("EC0_STRS", (img.cstr(0x6FA59398), img.cstr(0x6FA5939C), img.cstr(0x6FA593A0),
                     img.cstr(0x6FA593A8), img.cstr(0x6FA593BC), img.cstr(0x6FA593C4)))
    for t, title in ((0x6F743EC0, "FUN_6f743ec0"), (0x6F727DF0, "FUN_6f727df0"), (0x6F743420, "FUN_6f743420"),
                     (0x6F72B270, "FUN_6f72b270"), (0x6F70E1A0, "FUN_6f70e1a0")):
        c8, c9, refs = call_sites(t)
        hs = hosts(c8)
        frz("callers:%08x" % t, (tuple(c8), tuple(hs), tuple(c9), len(refs)))
        w("  %s 调用站 E8 %d＝%s｜E9 %d｜dword 引用 %d。" % (
            title, len(c8), " ".join("%08x∈%08x" % (s, h) for s, h in zip(c8, hs)), len(c9), len(refs)))
    w("  定谳（FUN_6f72b160 参数站·体摘要见增补 AUDIO-EV20 S5）：SetCount(1) 后①FUN_6f743ec0(cl=[terrain+"
      "0x1d0] tileset 字母, edx=1)→sprintf(\"%c%s\", 字母, 档≠2 ? \"Sha\" : \"Dee\")（cmovne 站 0x6f743ede）"
      "→FUN_6f6c8d20 little-endian 打包 4CC；②FUN_6f727df0(4CC) 查行·空→回退 FUN_6f743ec0('L',1)＝「LSha」"
      "（站 0x6f72b1d7/0x6f72b1d9）；③FUN_6f743420(行 4CC, 记录基=[terrain+0x310])（站 0x6f72b1e0/0x6f72b1e8）；"
      "④FUN_6f701dd0(\"Water\",\"DeepLevelPathing\",0)→[terrain+0x31c]（x87 fstp·站 0x6f72b206）；⑤二次 "
      "FUN_6f743ec0(tileset 字母, 0)→FUN_6f727df0 取行→行空即返回（站 0x6f72b21b）→[terrain+0x320]←行 +0x124"
      "（列 44..47 mm 色 ARGB·ev49-c/d 打包形）／[terrain+0x734]←行 +0x180（列 20 shoreInFog）／[terrain+0x738]"
      "←行 +0x13c（列 7 impassable）；⑥FUN_6f701dd0(\"Water\",\"WavesDepth\",0)→[terrain+0x730]（站 "
      "0x6f72b254）；⑦FUN_6f72b270 深度色 LUT（站 0x6f72b25a·在库 W14／ev49-a）。")
    w("")


# -*- coding: utf-8 -*-
# ---------------------------------------------------------------- S6 每格地表均高数组
CELL = (0x6F72B370, 0x6F72B545)
SOFT = (
    ("i2f", 0x6F053B90, 0x6F053BE5, "cc", "unreal 整数→浮点 FUN_6f053b90（ecx=&out·edx=int→&out）"),
    ("fsub", 0x6F0528B0, 0x6F0529B4, "cc", "unreal 减 FUN_6f0528b0（ecx=&out·edx=&a·栈=&b→&out·ret 4）"),
    ("fadd", 0x6F0529D0, 0x6F052AE2, "cc", "unreal 加 FUN_6f0529d0（同形·ret 4）"),
    ("fmul", 0x6F0527E0, 0x6F0528AB, "cccccccccc558bec", "unreal 乘 FUN_6f0527e0（同形·ret 4）"),
    ("g7ab0", 0x6F727AB0, 0x6F727B6C, "cc", "角点全加成地面高（(col,row) 形）FUN_6f727ab0·ret 0xc"),
    ("r7e60", 0x6F727E60, 0x6F727ED8, "cc", "读者 FUN_6f727e60（thiscall(terrain)·栈参 3·ret 0xc）"),
    ("t7b0", 0x6F7707B0, 0x6F7707CE, "cccc558bec", "转发桩 FUN_6f7707b0（getter→读者·ret 4）"),
    ("c1c0", 0x6F70F1C0, 0x6F70F1D7, "cc", "容器释放 thunk FUN_6f70f1c0"),
)


def auto_hi(lo):
    """线性解码到 ret/jmp 后随 CC/INT3 填充或 E8 目标入口（函数界）。"""
    for x in img.md.disasm(img.code(lo, 0x400), lo):
        if x.mnemonic.startswith("ret") or x.mnemonic.startswith("jmp"):
            nxt = x.address + x.size
            o = img.off(nxt)
            if img.data[o] in (0xCC, 0xF3):
                return nxt
            if nxt in E8T and nxt != lo:
                return nxt
    return lo


def s6_cell():
    w("S6 每格地表（含水）均高数组 CArray<unreal>@terrain+0x77c（构建体 FUN_6f72b370·读者 FUN_6f727e60）：")
    body("b370", CELL[0], CELL[1], "cc", "构建体 FUN_6f72b370 全形")
    pins(CELL[0], CELL[1], [
        (0x6F72B37B, "cmp", "eax, dword ptr [ecx + 0x30c]"),
        (0x6F72B381, "sbb", "eax, eax"),
        (0x6F72B383, "neg", "eax"),
        (0x6F72B385, "mov", "dword ptr [ebp - 0x20], eax"),
        (0x6F72B388, "mov", "eax, dword ptr [0x6fbb81d4]"),
        (0x6F72B38D, "mov", "dword ptr [ebp - 0x1c], eax"),
        (0x6F72B392, "mov", "eax, dword ptr [ecx + 0x310]"),
        (0x6F72B398, "push", "dword ptr [eax]"),
        (0x6F72B39E, "call", "0x6f7064d0"),
        (0x6F72B3A5, "call", "0x6f6d36b0"),
        (0x6F72B3AF, "mov", "dword ptr [ebp - 0x1c], eax"),
        (0x6F72B3B4, "mov", "esi, dword ptr [ecx + 0xb4]"),
        (0x6F72B3BA, "imul", "esi, dword ptr [ecx + 0xb8]"),
        (0x6F72B3C2, "lea", "edi, [ecx + 0x77c]"),
        (0x6F72B3D8, "push", "esi"),
        (0x6F72B3DB, "call", "0x6f719cf0"),
        (0x6F72B3F7, "call", "0x6f334df0"),
        (0x6F72B401, "mov", "dword ptr [edi + 4], esi"),
        (0x6F72B424, "mov", "eax, dword ptr [0x6fbb81d4]"),
        (0x6F72B42B, "mov", "dword ptr [ebp - 0x14], eax"),
        (0x6F72B433, "mov", "edi, dword ptr [esi + 0x6fa583c4]"),
        (0x6F72B43E, "mov", "ebx, dword ptr [esi + 0x6fa583d4]"),
        (0x6F72B446, "push", "ebx"),
        (0x6F72B447, "push", "edi"),
        (0x6F72B449, "call", "0x6f727ab0"),
        (0x6F72B452, "mov", "eax, dword ptr [ebp - 0xc]"),
        (0x6F72B455, "mov", "dword ptr [ebp - 0x10], eax"),
        (0x6F72B45D, "mov", "eax, dword ptr [edx + 0xb4]"),
        (0x6F72B463, "inc", "eax"),
        (0x6F72B472, "mov", "eax, dword ptr [edx + 0xe4]"),
        (0x6F72B478, "mov", "edx, 0x1800"),
        (0x6F72B47D, "mov", "eax, dword ptr [eax + ecx*4 + 4]"),
        (0x6F72B484, "shr", "eax, 9"),
        (0x6F72B487, "and", "eax, 0x7ffe00"),
        (0x6F72B48C, "or", "eax, 0x45800000"),
        (0x6F72B494, "call", "0x6f053b90"),
        (0x6F72B4A0, "call", "0x6f0528b0"),
        (0x6F72B4A5, "lea", "eax, [ebp - 0x1c]"),
        (0x6F72B4AF, "call", "0x6f0529d0"),
        (0x6F72B4B6, "mov", "dword ptr [ebp - 0x10], eax"),
        (0x6F72B4C1, "comiss", "xmm0, dword ptr [ebp - 0x10]"),
        (0x6F72B4CB, "cmovbe", "eax, ecx"),
        (0x6F72B4D2, "call", "0x6f0529d0"),
        (0x6F72B4E2, "mov", "dword ptr [ebp - 0x14], eax"),
        (0x6F72B4E5, "cmp", "esi, 0x10"),
        (0x6F72B4F8, "mov", "edi, dword ptr [esi + 0xb4]"),
        (0x6F72B4FE, "mov", "esi, dword ptr [esi + 0x784]"),
        (0x6F72B504, "imul", "edi, edx"),
        (0x6F72B507, "mov", "edx, 0x6fb593d4"),
        (0x6F72B50E, "call", "0x6f0527e0"),
        (0x6F72B51F, "mov", "dword ptr [esi + edi*4], eax"),
        (0x6F72B544, "ret", ""),
    ], "构建体钉表")
    for name, lo, hi, tail, title in SOFT:
        body(name, lo, hi, tail, title)
    for name, lo in (("grain", 0x6F719CF0), ("reserve", 0x6F334DF0)):
        hi = auto_hi(lo)
        body(name, lo, hi, "cc", "CArray<unreal> 粒度缺省 FUN_%08x" % lo if name == "grain"
             else "CArray<unreal> Reserve FUN_%08x" % lo)
    pins(0x6F727AB0, 0x6F727B6C, [
        (0x6F727ABC, "mov", "edx, 0x1800"),
        (0x6F727AC5, "imul", "eax, dword ptr [ebp + 0x10]"),
        (0x6F727ACA, "mov", "esi, dword ptr [ecx + 0xe4]"),
        (0x6F727AD4, "add", "eax, dword ptr [ebp + 0xc]"),
        (0x6F727AE3, "and", "eax, 0x3fff"),
        (0x6F727AE8, "or", "eax, 0x22c000"),
        (0x6F727AED, "shl", "eax, 9"),
        (0x6F727AF3, "call", "0x6f053b90"),
        (0x6F727AFF, "call", "0x6f0528b0"),
        (0x6F727B04, "mov", "al, byte ptr [esi + edi*4 + 0xa]"),
        (0x6F727B0B, "and", "al, 0xf"),
        (0x6F727B0D, "push", "0x6fbede84"),
        (0x6F727B15, "call", "0x6f053b90"),
        (0x6F727B1F, "call", "0x6f0527e0"),
        (0x6F727B25, "mov", "edx, 0x6fbede88"),
        (0x6F727B2D, "call", "0x6f0529d0"),
        (0x6F727B3F, "call", "0x6f726fa0"),
        (0x6F727B52, "call", "0x6f0529d0"),
        (0x6F727B5C, "call", "0x6f0529d0"),
        (0x6F727B69, "ret", "0xc"),
    ], "FUN_6f727ab0 钉表")
    pins(0x6F727E60, 0x6F727ED8, [
        (0x6F727E66, "cmp", "dword ptr [esi + 0x780], 0"),
        (0x6F727E72, "mov", "ecx, dword ptr [0x6fbb81d4]"),
        (0x6F727E79, "mov", "dword ptr [eax], ecx"),
        (0x6F727E7C, "ret", "0xc"),
        (0x6F727E83, "and", "edx, 3"),
        (0x6F727E87, "mov", "edi, dword ptr [esi + 0xb4]"),
        (0x6F727E97, "sar", "ecx, 2"),
        (0x6F727E9C, "lea", "edx, [edi - 1]"),
        (0x6F727E9F, "sar", "eax, 2"),
        (0x6F727EB3, "dec", "edx"),
        (0x6F727EBF, "imul", "edi, eax"),
        (0x6F727EC2, "mov", "eax, dword ptr [esi + 0x784]"),
        (0x6F727ECA, "mov", "ecx, dword ptr [eax + edi*4]"),
        (0x6F727ED5, "ret", "0xc"),
    ], "读者 FUN_6f727e60 钉表")
    pins(0x6F7707B0, 0x6F7707CE, [
        (0x6F7707B4, "push", "dword ptr [ebp + 8]"),
        (0x6F7707B7, "mov", "esi, ecx"),
        (0x6F7707B9, "push", "edx"),
        (0x6F7707BA, "push", "esi"),
        (0x6F7707BB, "call", "0x6f771060"),
        (0x6F7707C2, "call", "0x6f727e60"),
        (0x6F7707CB, "ret", "4"),
    ], "转发桩 FUN_6f7707b0 钉表")
    pins(0x6F70F1C0, 0x6F70F1D7, [
        (0x6F70F1C0, "mov", "eax, dword ptr [ecx + 8]"),
        (0x6F70F1CB, "push", "0x6fb8c814"),
        (0x6F70F1D1, "call", "0x6f1205ce"),
    ], "容器释放 thunk FUN_6f70f1c0")
    frz("CELL_STRS", (img.cstr(0x6FB8C814), img.cstr(0x6FB7B868)))
    frz("CELL_CONSTS", (img.u32(0x6FBB81D4), img.u32(0x6FB593D4),
                        tuple(struct.unpack("<4i", img.r(0x6FA583C4, 16))),
                        tuple(struct.unpack("<4i", img.r(0x6FA583D4, 16)))))
    pins(0x6F72B0F0, 0x6F72B110, [
        (0x6F72B0F0, "mov", "ecx, ebx"),
        (0x6F72B0F2, "call", "0x6f729d90"),
        (0x6F72B0F7, "cmp", "dword ptr [0x6fbed448], 0"),
        (0x6F72B0FE, "jne", "0x6f72b107"),
        (0x6F72B102, "call", "0x6f72b370"),
        (0x6F72B10D, "ret", "8"),
    ], "唯一调用方 FUN_6f72ad30（格均高度 MIP 金字塔·E-0282）尾门")
    for t, title in ((CELL[0], "FUN_6f72b370"), (0x6F727E60, "FUN_6f727e60"), (0x6F7707B0, "FUN_6f7707b0"),
                     (0x6F727AB0, "FUN_6f727ab0")):
        c8, c9, refs = call_sites(t)
        hs = hosts(c8)
        frz("callers:%08x" % t, (tuple(c8), tuple(hs), tuple(c9), tuple(refs)))
        w("  %s 调用站 E8 %d＝%s｜E9 %d｜dword 引用 %d。" % (
            title, len(c8), " ".join("%08x∈%08x" % (s, h) for s, h in zip(c8, hs)), len(c9), len(refs)))
    # 容器四域普查（地形带内确认站）
    for val in (0x77C, 0x780, 0x784, 0x788):
        c = conf(scan_value(val))
        bandrows = [r for r in c if BAND[0] <= r[0] < BAND[1]]
        oob = [r for r in c if not (BAND[0] <= r[0] < BAND[1])]
        frz("CELLBAND:0x%x" % val, tuple((r[0], r[3], r[4], r[7] or 0) for r in bandrows))
        frz("CELLOOB_N:0x%x" % val, (len(c), len(oob)))
        w("  0x%x：全 .text 确认 %d｜地形带内 %d｜带外 %d。" % (val, len(c), len(bandrows), len(oob)))
        for r in bandrows:
            w("    带内 %08x｜%s｜%-4s｜f=%08x｜%s" % (r[0], r[3], r[4], r[7] or 0, r[2]))
    w("  定谳：容器 {容量@+0x77c／计数@+0x780／基@+0x784／粒度@+0x788}（ctor 零值带四站·锚 0x6f70c177 为 "
      "ctor FUN_6f70be00 体内标签）＝CArray<unreal>（释放 thunk FUN_6f70f1c0 typed-free 标签 %s）。"
      "FUN_6f72b370（thiscall(terrain)·无栈参）：has＝([terrain+0x30c]≠0)；H＝[0x6fbb81d4]（静态缺省单元·"
      "镜像字节 0x3fa3faf7），has≠0 时 H＝*CWaterDB 槽 8(out, 层 0 记录 +0 的水行 4CC 值, 列 0 height·"
      "原值不乘 128)；SetCount 至 N＝[+0xb4]×[+0xb8]（粒度缺省 FUN_6f719cf0／Reserve FUN_6f334df0·计数站 "
      "0x6f72b401）；逐格 (col,row)：S＝[0x6fbb81d4]；四角 (col+dx,row+dy)（dx={0,1,0,1}@0x6fa583c4·"
      "dy={0,0,1,1}@0x6fa583d4）：g＝FUN_6f727ab0(col',row')（角点全加成地面高）；has≠0 时 w＝(角基高位"
      "装配 ((rec1>>9)&0x7ffe00|0x45800000) − 6144.0)＋H（unreal 减／加）；S＋＝(g≤w·含无序 ? w : g)"
      "（comiss＋cmovbe 选指针·站 0x6f72b4c1/0x6f72b4cb），has＝0 时 S＋＝g；基[(w−1)·row+col]＝"
      "0.25[0x6fb593d4]×S（unreal 乘·写站 0x6f72b51f）＝每格四角「地表或水面取高」均值。调用方唯一＝"
      "FUN_6f72ad30（格均高度 MIP 金字塔·E-0282）尾门 [0x6fbed448]==0（游戏态才建·World Editor 不建）。"
      "读者 FUN_6f727e60(&out,x,y)：计数 0→out＝[0x6fbb81d4]；否则 col＝x/4（向零截断）钳 [0,w−2]·row＝y/4 "
      "钳 [0,h−2]→out＝基[(w−1)·row+col]；唯一调用方＝转发桩 FUN_6f7707b0（ecx=x·edx=y·栈=&out→getter "
      "FUN_6f771060→读者·ret 4）←FUN_6f234710／FUN_6f666f20 两站。unreal 四原语（软浮点族·E-0211 增补R"
      "「real 助手族」）：FUN_6f053b90＝int→浮点（E-0211 已名「浮点指数打包助手」）／FUN_6f0528b0＝减"
      "（栈参 b 取负后与 a 相加·站 0x6f0528c4 xor 0x80000000／0x6f052944 lea）／FUN_6f0529d0＝加（站 "
      "0x6f052a60 lea）／FUN_6f0527e0＝乘（站 0x6f052837 mul）。" % img.cstr(0x6FB8C814))
    w("")


# ---------------------------------------------------------------- S7 EH unwind 目录
def parse_dir(lo):
    out = []
    a = lo
    while True:
        i1 = img.dis(a, 1)
        if not i1 or i1[0].mnemonic != "mov" or not i1[0].op_str.startswith("ecx, dword ptr [ebp - "):
            break
        slot = i1[0].op_str[len("ecx, dword ptr ["):-1]
        a2 = a + i1[0].size
        i2 = img.dis(a2, 1)[0]
        k = None
        if i2.mnemonic == "add" and i2.op_str.startswith("ecx, "):
            k = int(i2.op_str.split(", ")[1], 16)
            a3 = a2 + i2.size
        else:
            a3 = a2
        i3 = img.dis(a3, 1)[0]
        if i3.mnemonic != "jmp":
            break
        tgt = int(i3.op_str, 16)
        out.append((a, slot, k, a3, tgt))
        a = a3 + i3.size
    return out, a


def real_target(tgt):
    """≤3 条且以 jmp imm 收尾的 thunk（含 this 调整形）逐级跟进；返回 (终点, 链文本)。"""
    chain = []
    cur = tgt
    for _ in range(4):
        seq = []
        jumped = False
        for x in img.md.disasm(img.code(cur, 0x40), cur):
            seq.append(x)
            if len(seq) > 3:
                break
            if x.mnemonic == "jmp" and x.op_str.startswith("0x"):
                chain.append("%08x %s %s" % (x.address, x.mnemonic, x.op_str))
                nxt = int(x.op_str, 16)
                if nxt != cur:
                    cur = nxt
                jumped = True
                break
        if not jumped:
            break
    return cur, tuple(chain)


def cstr_printable(v):
    if v is None or not (0x6F94E000 <= v < 0x6FBFA63C):
        return None
    s = img.cstr(v, 72)
    if s and 4 <= len(s) <= 64 and all(0x20 <= ord(c) < 0x7F for c in s):
        return s
    return None


def body_facts(R):
    tags = []
    n = 0
    seq = []
    for x in img.md.disasm(img.code(R, 0x400), R):
        seq.append(x)
        n += 1
        if x.mnemonic.startswith("ret") or x.mnemonic.startswith("jmp"):
            nxt = x.address + x.size
            o = img.off(nxt)
            if img.data[o] in (0xCC, 0xF3) or (nxt in E8T and nxt != R):
                break
    for x in seq[:n]:
        for op in x.operands:
            v = None
            if op.type == IMM:
                v = op.imm & 0xFFFFFFFF
            elif op.type == MEM:
                v = op.mem.disp & 0xFFFFFFFF
            s = cstr_printable(v)
            if s and (v, s) not in tags:
                tags.append((v, s))
    return n, tuple(tags)


def s7_unwind():
    w("S7 CTerrain 成员 unwind 目录全成员表（逐项 mov ecx,[this 槽]／add ecx,K／jmp 析构 thunk）：")
    for tag, lo, push_site, push_val, fi, maxs in (
            ("A", 0x6F931FA0, 0x6F70BE05, 0x6F9321A5, 0x6FB466C0, 0x26),
            ("B", 0x6F932360, 0x6F70FC75, 0x6F93255D, 0x6FB46814, 0x25)):
        ents, end = parse_dir(lo)
        rows = []
        for a, slot, k, jt, tgt in ents:
            R, chain = real_target(tgt)
            n, tags = body_facts(R)
            rows.append((a, slot, -1 if k is None else k, jt, tgt, R, n, tags, chain))
        frz("EH_%s" % tag, tuple(rows))
        frz("EH_%s_END" % tag, end)
        frz("EH_%s_FUNCINFO" % tag, (img.u32(fi), img.u32(fi + 4), img.u32(fi + 8), img.u32(fi + 0x20),
                                     img.u32(fi + 0x24), img.u32(fi + 0x28)))
        pins(push_site - 2, push_site + 4, [
            (push_site - 2, "push", "-1"),
            (push_site, "push", "0x%08x" % push_val),
        ], "属主函数序言（EH 注册帧）")
        cf = push_val
        pins(cf, cf + 0x20, [
            (cf + 0x11, "mov", "eax, 0x%08x" % fi),
            (cf + 0x16, "jmp", "0x6f771234"),
        ], "catch/unwind funclet 0x%08x" % cf)
        w("  目录 %s [%08x,%08x) 项数 %d（this 槽 [%s]）｜FuncInfo 0x%08x：magic 0x%x·maxState %d·pUnwindMap 0x%08x"
          "｜属主＝序言 push 0x%08x@%08x。" % (
              tag, lo, end, len(ents), rows[0][1], fi,
              img.u32(fi), img.u32(fi + 4), img.u32(fi + 8), push_val, push_site))
        for a, slot, k, jt, tgt, R, n, tags, chain in rows:
            kk = "+0x%x" % k if k >= 0 else "(基类·无 add)"
            th = "" if not chain else " thunk链[" + "｜".join(chain) + "]"
            tg = "；".join("%s" % s for _, s in tags)
            w("    %08x [%s] %-14s jmp@%08x→%08x%s ⇒ %08x（%d 条）%s" % (a, slot, kk, jt, tgt, th, R, n, tg))
    names = []
    for vt in (0x6F964DF8, 0x6F952158, 0x6FA588D0):
        col = img.u32(vt - 4)
        td = img.u32(col + 12)
        names.append("%08x=%s" % (vt, img.cstr(td + 8)))
    frz("EH_BASE_NAMES", tuple(names))
    w("  定谳：目录 A＝CTerrain ctor FUN_6f70be00 的 unwind 表（FuncInfo 0x6fb466c0·maxState 38·序言 push "
      "0x6f9321a5@0x6f70be05）：38 项＝37 成员＋1 基类项（第 12 项·this 槽 [ebp-0x10]·无成员偏移→thunk "
      "0x6f70e370→0x6f1a6fd0 基类析构）；目录 B＝地形大析构体 FUN_6f70fc70 的 unwind 表（FuncInfo "
      "0x6fb46814·maxState 37·push 0x6f93255d@0x6f70fc75）：37 项＝同序成员、无基类项、this 槽 [ebp-0x10]。"
      "两表同序＝CTerrain 成员构造序。虚表名：%s（＋0x154 成员＝CPriorityQ<TerrainLayerPriority,TerrainLayerPriority>〔CEntity 派生·vftable 0x6fa588d0〕"
      "子对象·析构链 FUN_6f70e390→0x6f1a6fd0）。三容器成员：+0xdc→FUN_6f70f1a0（TerrainVertex[]）／"
      "+0xec→FUN_6f70f0c0（TerrainTexture[]）／+0x308→thunk 0x6f70f100→FUN_6f70ea80（WaterLevelInfo[]）／"
      "+0x77c→FUN_6f70f1c0（unreal[]＝每格均高数组）。" % "／".join(names))
    w("")


# ---------------------------------------------------------------- S8 条目写方与读者
def entry_access(site):
    x0 = img.dis(site, 1)[0]
    dst = img.md.reg_name(x0.operands[0].reg) if x0.operands and x0.operands[0].type == REG else None
    derived = {dst} if dst else set()
    for x in ins(site + x0.size, site + 0x50)[:8]:
        ops = x.operands
        for op in ops:
            if op.type == MEM:
                b = img.md.reg_name(op.mem.base) if op.mem.base else None
                ix = img.md.reg_name(op.mem.index) if op.mem.index else None
                if b in derived or ix in derived:
                    acc = "W" if op.access & 2 and not (op.access & 1) else "R"
                    return (x.address, "%s %s" % (x.mnemonic, x.op_str), op.mem.disp & 0xF, acc)
        if x.mnemonic == "mov" and len(ops) == 2 and ops[0].type == REG \
                and img.md.reg_name(ops[0].reg) in derived:
            src = ops[1]
            keep = (src.type == REG and img.md.reg_name(src.reg) in derived) or (
                src.type == MEM and (img.md.reg_name(src.mem.base) in derived if src.mem.base else False))
            if not keep:
                derived.discard(img.md.reg_name(ops[0].reg))
        elif x.mnemonic in ("mov", "add") and len(ops) == 2 and ops[1].type == REG and ops[0].type == REG \
                and img.md.reg_name(ops[1].reg) in derived:
            derived.add(img.md.reg_name(ops[0].reg))
    return None


def s8_entry():
    w("S8 TerrainTexture 条目域（写方两体钉表＋基址 0xf4 读站普查与读者分类）：")
    body("e90", 0x6F713E90, 0x6F713F9E, "cccc558bec", "条目创建体 FUN_6f713e90（thiscall(terrain)·ret 8）")
    body("fa0", 0x6F713FA0, 0x6F714037, "cc", "缺省项追加体 FUN_6f713fa0")
    pins(0x6F713E90, 0x6F713F9E, [
        (0x6F713EAA, "and", "eax, 0xffffffd1"),
        (0x6F713EAF, "or", "eax, 0x11"),
        (0x6F713EB2, "push", "ebx"),
        (0x6F713EB6, "call", "0x6f6fe6d0"),
        (0x6F713EBF, "jne", "0x6f713ec9"),
        (0x6F713EC6, "ret", "8"),
        (0x6F713EC9, "add", "edi, 0xec"),
        (0x6F713EFA, "call", "0x6f734c70"),
        (0x6F713F0A, "mov", "dword ptr [edi + 4], eax"),
        (0x6F713F12, "mov", "dword ptr [esi + 8], 0"),
        (0x6F713F20, "mov", "dword ptr [esi + 4], ebx"),
        (0x6F713F27, "mov", "dword ptr [esi], 0"),
        (0x6F713F2F, "call", "0x6f6fe930"),
        (0x6F713F34, "mov", "eax, dword ptr [ebp + 8]"),
        (0x6F713F39, "cmp", "eax, dword ptr [ebp - 4]"),
        (0x6F713F3C, "mov", "eax, 0xff000000"),
        (0x6F713F41, "setg", "cl"),
        (0x6F713F44, "mov", "dword ptr [esi + 0xc], ecx"),
        (0x6F713F47, "cmp", "dword ptr [0x6fbed448], 0"),
        (0x6F713F4E, "je", "0x6f713f8d"),
        (0x6F713F61, "mov", "dword ptr [ebp - 0xc], 0x3e000000"),
        (0x6F713F68, "cmp", "eax, dword ptr [ebp - 4]"),
        (0x6F713F6B, "jg", "0x6f713f74"),
        (0x6F713F6D, "mov", "dword ptr [ebp - 0xc], 0x3e800000"),
        (0x6F713F79, "mov", "dword ptr [ebp - 0x10], 0x3e800000"),
        (0x6F713F86, "call", "0x6f6ecf00"),
        (0x6F713F8D, "mov", "dword ptr [esi + 8], eax"),
        (0x6F713F90, "mov", "eax, 1"),
        (0x6F713F9B, "ret", "8"),
    ], "FUN_6f713e90 条目三域写站")
    pins(0x6F713FA0, 0x6F714037, [
        (0x6F713FAC, "lea", "edi, [ecx + 0xec]"),
        (0x6F713FE9, "mov", "dword ptr [edi + 4], eax"),
        (0x6F713FFC, "mov", "ecx, 2"),
        (0x6F714001, "call", "0x6f703b80"),
        (0x6F714008, "call", "0x6f04f200"),
        (0x6F71400D, "push", "3"),
        (0x6F71400F, "mov", "edx, 2"),
        (0x6F714014, "mov", "dword ptr [esi + 4], eax"),
        (0x6F71401A, "call", "0x6f703460"),
        (0x6F714020, "mov", "eax, dword ptr [eax]"),
        (0x6F714022, "mov", "dword ptr [esi + 8], eax"),
        (0x6F714025, "mov", "dword ptr [esi], 0"),
        (0x6F71402B, "mov", "dword ptr [esi + 0xc], 0"),
    ], "FUN_6f713fa0 缺省项三域写站")
    # 0xf4 读站普查
    c = conf(scan_value(0xF4))
    bandrows = [r for r in c if BAND[0] <= r[0] < BAND[1]]
    frz("VAR_F4_TOTAL", (len(c), len(bandrows)))
    g8, g9, _ = call_sites(GETTER)
    gf = {func_of(s) for s in g8 + g9}
    table = []
    for r in bandrows:
        site, kind, cls, anchor = r[0], r[3], r[4], r[7] or 0
        acc = entry_access(site) if cls == "R" and kind == "disp" else None
        table.append((site, kind, cls, anchor, acc, (anchor in gf)))
    frz("VAR_F4_BAND", tuple(table))
    frz("VAR_F4_LABEL_HOSTS", tuple(hosts([0x6F7242CE, 0x6F729C5F])))
    w("  0xf4 全 .text 确认 %d 站｜地形带内 %d 站（读站后 8 条内首个以基址派生寄存器寻址的内存访问＝条目域；"
      "disp&0xf＝条目内偏移）：" % (len(c), len(bandrows)))
    for site, kind, cls, anchor, acc, aw in table:
        if acc:
            w("    %08x｜%-3s｜%-4s｜锚 %08x｜getter感知=%d｜条目 +0x%x %s @%08x %s" % (
                site, kind, cls, anchor, 1 if aw else 0, acc[2], acc[3], acc[0], acc[1]))
        else:
            w("    %08x｜%-3s｜%-4s｜锚 %08x｜getter感知=%d｜（基址整体使用／无派生寻址）" % (
                site, kind, cls, anchor, 1 if aw else 0))
    w("  体内标签站真入口：0x6f7242ce∈FUN_6f7240e0（锚 0x6f724120）／0x6f729c5f∈FUN_6f729b80（锚 0x6f729c40）。")
    oob = [r for r in c if not (BAND[0] <= r[0] < BAND[1]) and r[7] in gf and r[3] == "disp"
           and r[4] in ("R", "RMW", "addr")]
    frz("VAR_F4_OOB_AWARE_R", tuple(r[0] for r in oob))
    w("  带外 getter 感知读站 %d。" % len(oob))
    cnt = {}
    for t in table:
        if t[4]:
            cnt[t[4][2]] = cnt.get(t[4][2], 0) + 1
    frz("VAR_F4_FIELDS", tuple(sorted(cnt.items())))
    w("  派生寻址站按条目内偏移计数：" + "／".join("+0x%x×%d" % (k, v) for k, v in sorted(cnt.items())) +
      "（余为基址整体使用：ctor 零值／释放清零／typed-free／同偏移他类）。")
    w("  定谳（条目 16B·在库 e0300 增补十九 §C 布局 {+0 fourCC／+4 纹理对象／+8 色／+0xc 旗} 的语义定名）："
      "FUN_6f713e90(路径, 句柄=0)：句柄 0→FUN_6f6fe6d0(路径,0,1,1)（旗标 (0&~0x2e)|0x11＝0x11·站 "
      "0x6f713eaa/0x6f713eaf）→仍 0 → ret 0（不建条目）；增长（粒度 FUN_6f7199f0／Reserve FUN_6f734c70·"
      "计数站 0x6f713f0a）→条目 {+4＝句柄／+0＝0（fourCC 由 FUN_6f713e40 站 0x6f713e7a 回写）／+0xc＝(W>H)"
      "（FUN_6f6fe930：edx 出参→[ebp+8]＝宽·栈出参 [ebp-4]＝高·setg 站 0x6f713f41）／+8＝色：0xff000000"
      "（游戏态·[0x6fbed448]==0）或 World Editor 旗≠0 时 FUN_6f6ecf00(纹理,{0,0,0.25 或 0.125,0.25},0) "
      "平均色（站 0x6f713f86·e0300 L846「纹理子区平均色」）}→ret 1。FUN_6f713fa0（缺省项）：+4＝"
      "FUN_6f04f200(FUN_6f703b80(2)) 纯色桶纹理／+8＝*FUN_6f703460(2,3)（缺省纯色桶色·0xAARRGGBB）／+0＝0／"
      "+0xc＝0。读者：+4＝FUN_6f71d3d0（逐句柄释放／清零）与 FUN_6f729b80（站 0x6f729c69·变体旗≠0 时经 "
      "FUN_6f715510 取变体纹理·越表取缺省桶色·调用方 FUN_6f72a230）；+0xc＝FUN_6f729b80（站 0x6f729c65）；"
      "**+8 色唯一读者＝FUN_6f7240e0 站 0x6f7242d6（静态零引用：E8／E9／全镜像 dword 三通道）**。四站"
      "（0x6f730ef6／0x6f74d9c4／0x6f74f394／0x6f74f3a2）宿主不含地形单例 getter 调用且无派生寻址＝"
      "同偏移他类（与 EV20 S12 同口径排除）。")
    for t, title in ((0x6F7240E0, "FUN_6f7240e0（+8 色）"), (0x6F729B80, "FUN_6f729b80（+0xc／+4）")):
        c8, c9, refs = call_sites(t)
        hs = hosts(c8)
        frz("callers:%08x" % t, (tuple(c8), tuple(hs), tuple(c9), tuple(refs)))
        w("  %s：E8 %d＝%s｜E9 %d｜dword 引用 %d。" % (
            title, len(c8), " ".join("%08x∈%08x" % (s, h) for s, h in zip(c8, hs)), len(c9), len(refs)))
    w("")


# ---------------------------------------------------------------- S9 注册上游
VT = 0x6FA58938


def vt_class(vt):
    col = img.u32(vt - 4)
    td = img.u32(col + 12)
    return col, td, img.cstr(td + 8)


def s9_upstream():
    w("S9 注册上游逐站（FUN_6f73d020 三站／FUN_6f722f10 三站）：")
    d8, d9, drefs = call_sites(0x6F73D020)
    dh = hosts(d8)
    frz("callers:6f73d020", (tuple(d8), tuple(dh), tuple(d9), len(drefs)))
    w("  FUN_6f73d020（tileset 装载编排·PDB 锚 WorldEdit/CTerrainTextures.cpp）调用站 E8 %d＝%s｜E9 %d。" % (
        len(d8), " ".join("%08x∈%08x" % (s, h) for s, h in zip(d8, dh)), len(d9)))
    body("f640", 0x6F72F640, 0x6F72F788, "cc", "站①宿主 FUN_6f72f640（字母路径：Terrain.slk 字母→行号→tile 列表→重建）")
    pins(0x6F72F640, 0x6F72F788, [
        (0x6F72F684, "push", "dword ptr [ebp + 8]"),
        (0x6F72F687, "mov", "ecx, dword ptr [esi + 0x81c]"),
        (0x6F72F694, "call", "0x6f6d1860"),
        (0x6F72F69D, "mov", "ecx, dword ptr [esi + 0x81c]"),
        (0x6F72F6A4, "call", "0x6f6d18d0"),
        (0x6F72F6A9, "push", "0"),
        (0x6F72F6AE, "mov", "ecx, esi"),
        (0x6F72F6B1, "call", "0x6f73d020"),
        (0x6F72F6C1, "push", "0x6fb7b868"),
    ], "FUN_6f72f640 关键站")
    c8, c9, refs = call_sites(0x6F72F640)
    hs = hosts(c8)
    frz("callers:6f72f640", (tuple(c8), tuple(hs), tuple(c9), len(refs)))
    w("  FUN_6f72f640 调用站 E8 %d＝%s。" % (len(c8), " ".join("%08x∈%08x" % (s, h) for s, h in zip(c8, hs))))
    for name, lo, hi in (("stub_vt4", 0x6F73E3F0, 0x6F73E404), ("stub_vt8", 0x6F736190, 0x6F7361A4)):
        body(name, lo, hi, "cc", "站%s CTextureListUndoable 虚槽体 FUN_%08x" % (
            "②" if name == "stub_vt4" else "③", lo))
        pins(lo, hi, [
            (lo, "lea", "eax, [ecx + 0x18]" if name == "stub_vt8" else "eax, [ecx + 8]"),
            (lo + 3, "mov", "ecx, dword ptr [ecx + 4]"),
            (lo + 6, "push", "0"),
            (lo + 8, "push", "eax"),
            (lo + 9, "call", "0x6f73d020"),
            (lo + 0xE, "mov", "eax, 1"),
            (lo + 0x13, "ret", ""),
        ], "虚槽体钉表")
        c8, c9, refs = call_sites(lo)
        frz("callers:%08x" % lo, (tuple(c8), tuple(c9), tuple(refs)))
        w("  FUN_%08x：E8 %d｜E9 %d｜dword 引用＝%s（虚表槽·无直调）。" % (lo, len(c8), len(c9), " ".join(refs)))
    fam = []
    for vt in (0x6FA58900, 0x6FA5891C, 0x6FA58938, 0x6FA58954):
        col, td, nm = vt_class(vt)
        fam.append((vt, col, nm, tuple(img.u32(vt + 4 * s) for s in range(6))))
    frz("UNDO_FAMILY", tuple(fam))
    for vt, col, nm, sl in fam:
        w("  vtable %08x（COL %08x·%s）：%s" % (vt, col, nm, " ".join("%08x" % t for t in sl)))
    for vt, title in ((VT, "CTextureListUndoable"), (0x6FA58900, "CVertexUndoable"), (0x6FA5891C, "CVertexUndoableGroup"),
                      (0x6FA58954, "CCliffDoodadUndoable")):
        _, _, refs = call_sites(vt)
        frz("vtrefs:%08x" % vt, tuple(refs))
        w("  %s vtable dword 引用＝%s。" % (title, " ".join(refs)))
    f8, f9, _ = call_sites(0x6F722F10)
    fh = hosts(f8)
    frz("callers:6f722f10", (tuple(f8), tuple(fh), tuple(f9)))
    w("  FUN_6f722f10（find-or-insert）调用站 E8 %d＝%s｜E9 %d。" % (
        len(f8), " ".join("%08x∈%08x" % (s, h) for s, h in zip(f8, fh)), len(f9)))
    pins(0x6F71BC80, 0x6F71BC91, [
        (0x6F71BC80, "push", "1"),
        (0x6F71BC82, "push", "ecx"),
        (0x6F71BC83, "mov", "ecx, ebx"),
        (0x6F71BC85, "call", "0x6f722f10"),
        (0x6F71BC8A, "mov", "ch, al"),
    ], "站① 0x6f71bc85")
    pins(0x6F71C0EA, 0x6F71C10A, [
        (0x6F71C0EA, "cmp", "esi, 0x48544f4e"),
        (0x6F71C0F0, "jne", "0x6f71c0fc"),
        (0x6F71C0F2, "mov", "dword ptr [esp + 0x20], 0xffffffff"),
        (0x6F71C0FC, "push", "1"),
        (0x6F71C0FE, "push", "esi"),
        (0x6F71C0FF, "mov", "ecx, ebx"),
        (0x6F71C101, "call", "0x6f722f10"),
        (0x6F71C106, "mov", "dword ptr [esp + 0x20], eax"),
    ], "站② 0x6f71c101")
    pins(0x6F741AE3, 0x6F741AFB, [
        (0x6F741AE3, "push", "1"),
        (0x6F741AE5, "push", "eax"),
        (0x6F741AE6, "mov", "ecx, esi"),
        (0x6F741AE8, "call", "0x6f722f10"),
        (0x6F741AED, "mov", "cl, byte ptr [ebx + 8]"),
        (0x6F741AF0, "shl", "al, 4"),
        (0x6F741AF3, "and", "cl, 0xf"),
        (0x6F741AF6, "or", "al, cl"),
        (0x6F741AF8, "mov", "byte ptr [ebx + 8], al"),
    ], "站③ 0x6f741ae8")
    for site in f8:
        x = img.dis(site, 1)[0]
        frz("site_target:%08x" % site, (x.mnemonic, x.op_str))
    for lo, title in ((0x6F71B5E0, "站①宿主 FUN_6f71b5e0"), (0x6F71BF80, "站②宿主 FUN_6f71bf80"),
                      (0x6F741980, "站③宿主 FUN_6f741980")):
        c8, c9, refs = call_sites(lo)
        hs = hosts(c8)
        frz("callers:%08x" % lo, (tuple(c8), tuple(hs), tuple(c9), len(refs)))
        w("  %s：E8 %d＝%s｜E9 %d｜dword 引用 %d。" % (
            title, len(c8), " ".join("%08x∈%08x" % (s, h) for s, h in zip(c8, hs)), len(c9), len(refs)))
    w("  定谳：FUN_6f73d020 三站＝①FUN_6f72f640（字母路径：[terrain+0x81c] Terrain.slk DB→FUN_6f6d1860"
      "(字母)→行号→FUN_6f6d18d0(行,列表)→FUN_6f73d020(列表,0)；调用站 FUN_6f729260@0x6f7295c6（地形复位带）／"
      "FUN_6f733230@0x6f7333cb（w3e 装载链）／FUN_6f73d6f0@0x6f73d70a）②③＝CTextureListUndoable"
      "（vtable 0x6fa58938·COL 0x6facb920·E-0252 ctor FUN_6f70ca10·vtable 引用 0x6f70ca20/0x6f710165/"
      "0x6f711ab8）槽 1（vt+4）FUN_6f73e3f0＝以 this+8 数组、槽 2（vt+8）FUN_6f736190＝以 this+0x18 数组"
      "各调 FUN_6f73d020(数组头,0) 并返 1＝World Editor 撤销系统对前后两份 tile 4CC 数组的重放槽（虚分派·"
      "无直调·dword 引用唯一＝vtable 槽）；兄弟类 CVertexUndoable／CVertexUndoableGroup／"
      "CCliffDoodadUndoable 同形。FUN_6f722f10 三站＝①0x6f71bc85∈FUN_6f71b5e0（静态零引用·顶点编辑带："
      "push 1／push fourCC→al 存 [ebp-0x75]）②0x6f71c101∈FUN_6f71bf80（\"NOTH\" 0x48544f4e→−1·否则 "
      "find-or-insert；调用方 FUN_6f76f790 世界分派带）③0x6f741ae8∈FUN_6f741980（悬崖角纹理 nibble 重建："
      "byte10 高 nibble＝idx·站 0x6f741af8）。")
    w("")


# ---------------------------------------------------------------- S10 cookie
def s10_cookie():
    w("S10 FUN_6f771125＝__security_check_cookie：")
    body("cookie", 0x6F771125, 0x6F771134, "ff2584e4946f", "FUN_6f771125（体尾紧随下一函数序言）")
    pins(0x6F771125, 0x6F771134, [
        (0x6F771125, "cmp", "ecx, dword ptr [0x6fb6a774]"),
        (0x6F77112B, "jne", "0x6f77112f"),
        (0x6F77112D, "repz ret", ""),
        (0x6F77112F, "jmp", "0x6f771c63"),
    ], "FUN_6f771125 全形")
    pins(0x6F7725F8, 0x6F772606, [
        (0x6F772600, "mov", "dword ptr [0x6fb6a774], ecx"),
    ], "cookie 单元写站（__security_init_cookie）")
    pins(FILL[0], FILL[1], [
        (0x6F743429, "mov", "eax, dword ptr [0x6fb6a774]"),
        (0x6F74342E, "xor", "eax, ebp"),
        (0x6F743430, "mov", "dword ptr [ebp - 4], eax"),
        (0x6F7435D6, "mov", "ecx, dword ptr [ebp - 4]"),
        (0x6F7435E3, "xor", "ecx, ebp"),
        (0x6F7436C7, "call", "0x6f771125"),
    ], "样本：FUN_6f743420 序言存 cookie／尾段校验")
    c8, c9, refs = call_sites(0x6F771125)
    frz("cookie_calls", (len(c8), len(c9)))
    w("  调用站 E8 %d｜E9 %d。" % (len(c8), len(c9)))
    w("")


# ---------------------------------------------------------------- S11 join
def s11_join():
    w("S11 join 与勘正：")
    w("  查库先行（命中即引用·零重证）：E-0300 增补十一 D Q4b（2026-12-01）已闭 LayerTableLoad 全链"
      "FUN_6f72b160(1)→FUN_6f73bc40→FUN_6f735030→FUN_6f743ec0→FUN_6f727df0→FUN_6f719230→FUN_6f743420，"
      "并由消费注记十落码（terrain_water_table.rs）；增补十二（W14）＝FUN_6f72b270 深度色 LUT／FUN_6f715270 "
      "帧动画（maxZ/minZ/revX/revY/帧索引读式）并由消费注记十一落码；增补二十／二十一（ev49-a/b/c/d·"
      "ev52-a）＝FUN_6f743420／6f70e1a0／6f72b160／6f72b270／6f71ef30／6f719230／6f6c0810／6f727df0 "
      "伪码与 49 列名表、四色打包形；e0268-b raw＝FUN_6f713e40／6f713e90 伪码与 FUN_6f73d020 三调用站；"
      "E-0252＝FUN_6f73d020 编排与 CTextureListUndoable 构造 FUN_6f70ca10；E-0282＝FUN_6f722f10 "
      "find-or-insert 与 FUN_6f741980；e0300 增补十七／十八／十九＝FUN_6f6fe930（宽高出参）／FUN_6f703460 "
      "（缺省纯色桶）／条目 16B 布局与 +0xc=(W>H)。")
    w("  勘正候选（登记不翻原文）：①增补 AUDIO-EV20③「E-0300 band2 ③ 装载写方未定位＝本节闭合」——"
      "该洞先由 E-0300 增补十一 D 闭合（2026-12-01），EV20③ 属独立复证；②增补 AUDIO-EV20 S9「ctor EH "
      "funclet 目录两族」——目录 B（0x6f932360·37 项·无基类项·this=[ebp-0x10]）属主＝地形大析构体 "
      "FUN_6f70fc70（push 0x6f93255d），非 ctor；两目录真界＝A [0x6f931fa0,0x6f9321a5)／B "
      "[0x6f932360,0x6f93255d)；③E-0300 增补二十「FUN_6f727df0 callers 恰 4」＝函数级，站级恰 5"
      "（FUN_6f72b160 内两站）；④E-0300 增补二十「49 列名」摘要为缩写，漏列 minZ(11)／maxZ(14)／"
      "shoreICFile(26)／shoreICVar(27)；⑤E-0282 G「FUN_6f789c60 callers={0x6f71bc85/0x6f71c101/"
      "0x6f741ae8/0x6f77ceba}」前三站实为 FUN_6f722f10 调用站；⑥E-0245「DAT_6fbb81d4=0.0f」与镜像字节 "
      "0x3fa3faf7 不符（静态单元·.text 零写形）；⑦增补 AUDIO-EV20④「条目 16B {+4 对象句柄／+8 值／"
      "+0xc 旗}」域定名＝+8 色 dword（游戏态恒 0xff000000）／+0xc＝(W>H) 变体旗。")
    w("  跨域销面：FUN_6f771125 身份沿留（battle 台账 R391②／E-0255／e0333）＝__security_check_cookie；"
      "E-0211 增补R「real 助手族 FUN_6f0527e0／6f0528b0／6f0529d0 体未取」＝unreal 乘／减／加三原语。")
    w("  消费接口：WaterLevelInfo 记录域全表（S4）＋行偏移↔列号（S2/S3）供 terrain_water_table.rs "
      "注记级对齐；每格均高数组（S6）＝FUN_6f72ad30 MIP 金字塔底层（游戏态重建·读者经转发桩）；条目 +8 "
      "色唯一读者 FUN_6f7240e0 静态零引用、+4／+0xc 读者 FUN_6f729b80；注册上游三站语义（字母路径／"
      "World Editor 撤销虚槽）。crates 零触碰。")
    w("  适用范围：静态真字节（零桥 capstone·线性解码＋体摘要＋机械配对＋对齐窗多锚投票普查）；"
      "负结论均两通道成立（E8／E9／全镜像 dword）。零 REA job、零新 raw、零新 E-ID、零 War3.exe "
      "启动/attach、零运行期探针、零 unicorn/执行台、零视觉判读。")


# ---------------------------------------------------------------- 冻结值（自 Game.dll 机械生成后回填）
FRZ = {
    'COLNAMES': ('height', 'texFile', 'numTex', 'texRate', 'texOffset', 'alphaMode', 'lighting', 'impassable', 'cells', 'minX', 'minY', 'minZ', 'maxX', 'maxY', 'maxZ', 'rateX', 'rateY', 'rateZ', 'revX', 'revY', 'shoreInFog', 'shoreDir', 'shoreSFile', 'shoreSVar', 'shoreOCFile', 'shoreOCVar', 'shoreICFile', 'shoreICVar', 'Smin_A', 'Smin_R', 'Smin_G', 'Smin_B', 'Smax_A', 'Smax_R', 'Smax_G', 'Smax_B', 'Dmin_A', 'Dmin_R', 'Dmin_G', 'Dmin_B', 'Dmax_A', 'Dmax_R', 'Dmax_G', 'Dmax_B', 'mmAlpha', 'mmRed', 'mmGreen', 'mmBlue', 'version'),
    'CWATERDB_VT': (0x6f6c4c50, 0x6f6d0e60, 0x6f6cf340, 0x6f6ceb40, 0x6f6d1d80, 0x6f6d0d30, 0x6f6cf0f0, 0x6f6ce900, 0x6f6d1c60),
    'CWATERDB_COL': (0x6facadbc, 0x6fbb2f9c, '.?AVCWaterDB@@'),
    'body:slot5': (0x6f6d0d30, 0x6f6d0d57, 0xd, '9535d68954c9b10b8e52bc5b5f22ca5cedbe809a01a80fc327d5b7bca6d557e8'),
    'body:slot6': (0x6f6cf0f0, 0x6f6cf110, 0xa, 'c64098fb8bb4eead49f732c863b0e2b840185b6171d845d6afc2d82dd770eb20'),
    'body:slot7': (0x6f6ce900, 0x6f6ce920, 0xa, 'a8412501a22920ad27f1fbd54ccd9cb4367da4f2075c0191665e1f625ad9824e'),
    'body:slot8': (0x6f6d1c60, 0x6f6d1c87, 0xd, '803189e7d36290ebc1f27e5a0775ce0863dd0d77a19f1c8968267d31a7ce2240'),
    'body:wrap_h': (0x6f6d3690, 0x6f6d36a4, 0xa, 'd9f6a586d6615684b48952f701fa8c6d35a7c23d76d11fe2f1d1f0169bd01875'),
    'body:wrap_href': (0x6f6d36b0, 0x6f6d36c8, 0xb, '84f03dc90df889addee89cdda5f22046dbad39462d07bf7e8ea65c7f1bc68d48'),
    'WRAP_HREF_CALLERS': ([0x6f72b3a5], []),
    'GETTER_COLS': ((0x6f6d3690, ('6f6d369d:0',)), (0x6f6e5b80, ('6f6e5b90:1',)), (0x6f6dd930, ('6f6dd93a:2',)), (0x6f6e5be0, ('6f6e5bed:3',)), (0x6f6e5bc0, ('6f6e5bca:4',)), (0x6f6c6130, ('6f6c613a:5',)), (0x6f6e7280, ('6f6e728a:6',)), (0x6f6d39d0, ('6f6d39da:7',)), (0x6f6c7350, ('6f6c735a:8',)), (0x6f6db680, ('6f6db691:44,47,46,45',)), (0x6f6db4a0, ('6f6db4ca:9', '6f6db4d8:10', '6f6db4e7:11')), (0x6f6dab80, ('6f6dabaa:12', '6f6dabb8:13', '6f6dabc7:14')), (0x6f6ca380, ('6f6ca3aa:15', '6f6ca3b8:16', '6f6ca3c7:17')), (0x6f6e25b0, ('6f6e25ba:18',)), (0x6f6e25d0, ('6f6e25da:19',)), (0x6f6e4e00, ('6f6e4e0a:20',)), (0x6f6e4c40, ('6f6e4c51:28,31,30,29',)), (0x6f6e4c20, ('6f6e4c31:32,35,34,33',)), (0x6f6ca080, ('6f6ca091:36,39,38,37',)), (0x6f6ca060, ('6f6ca071:40,43,42,41',))),
    'ALPHA_JUMPTABLE': (0x6f6c6149, 0x6f6c6152, 0x6f6c615b, 0x6f6c6164, 0x6f6c616d),
    'ALPHA_MAP': ('mov eax, 2', 'mov eax, 3', 'mov eax, 4', 'mov eax, 5', 'mov eax, 1'),
    'body:loader': (0x6f719230, 0x6f719470, 0xc0, 'a01557fe9d9ab13d99c2cdd8100cedf2f308e6adc86579f4b9abefece26729f4'),
    'LOADER_PAIRS': ((0x6f719286, 0x6f6d3690, 0x1c), (0x6f7192ac, 0x6f6db680, 0x124), (0x6f7192bc, 0x6f6dd930, 0x128), (0x6f7192ca, 0x6f6e5be0, 0x12c), (0x6f7192d8, 0x6f6e5bc0, 0x130), (0x6f7192e6, 0x6f6c6130, 0x134), (0x6f7192f4, 0x6f6e7280, 0x138), (0x6f719302, 0x6f6d39d0, 0x13c), (0x6f719310, 0x6f6c7350, 0x140), (0x6f719322, 0x6f6db4a0, 0x144), (0x6f719322, 0x6f6db4a0, 0x14c), (0x6f719343, 0x6f6dab80, 0x150), (0x6f719343, 0x6f6dab80, 0x158), (0x6f719364, 0x6f6ca380, 0x15c), (0x6f719364, 0x6f6ca380, 0x164), (0x6f719381, 0x6f6e25b0, 0x168), (0x6f71938f, 0x6f6e25d0, 0x16c), (0x6f7193a1, 0x6f6e4c40, 0x170), (0x6f7193b5, 0x6f6e4c20, 0x174), (0x6f7193c9, 0x6f6ca080, 0x178), (0x6f7193dd, 0x6f6ca060, 0x17c), (0x6f7193ed, 0x6f6e4e00, 0x180)),
    'body:fill': (0x6f743420, 0x6f7436d0, 0x9a, '454e497c5ec3e8ed352774c56ab36b29623d947abc77aa3a248e40890b928dbd'),
    'FILL_PAIRS': ((0x6f74345e, 0x108, 0x1c), (0x6f74346f, 0x10c, 0x140), (0x6f74347d, 0x11c, 0x144), (0x6f74348b, 0x124, 0x14c), (0x6f743499, 0x110, 0x150), (0x6f7434a7, 0x118, 0x158), (0x6f7434b5, 0x128, 0x15c), (0x6f7434c3, 0x130, 0x164), (0x6f7434cf, 0x134, 0x168), (0x6f7434db, 0x138, 0x16c), (0x6f7434e7, 0x150, 0x12c), (0x6f7434f3, 0x14c, 0x130), (0x6f7434ff, 0x154, 0x134)),
    'RECORD_TABLE': ((0x108, 0x1c, 0x0, 'height'), (0x10c, 0x140, 0x8, 'cells'), (0x11c, 0x144, 0x9, 'minX'), (0x124, 0x14c, 0xb, 'minZ'), (0x110, 0x150, 0xc, 'maxX'), (0x118, 0x158, 0xe, 'maxZ'), (0x128, 0x15c, 0xf, 'rateX'), (0x130, 0x164, 0x11, 'rateZ'), (0x134, 0x168, 0x12, 'revX'), (0x138, 0x16c, 0x13, 'revY'), (0x150, 0x12c, 0x3, 'texRate'), (0x14c, 0x130, 0x4, 'texOffset'), (0x154, 0x134, 0x5, 'alphaMode')),
    'FILL_SCALED': ((0x6f74362d, 0x110), (0x6f743641, 0x114), (0x6f743654, 0x11c), (0x6f743668, 0x120), (0x6f74367c, 0x128), (0x6f743690, 0x12c)),
    'FILL_CONSTS': (0x3f800000, 0x43000000, b'%s%02d\x00', 0x3e800000, 0x3fa3faf7),
    'body:e1a0': (0x6f70e1a0, 0x6f70e235, 0x17, 'bc59a65641a8354fcf512c35c179dde698db65e14ba7f7279680adbc73e7a50c'),
    'E1A0_ZERO': (0x110, 0x114, 0x118, 0x11c, 0x120, 0x124, 0x128, 0x12c, 0x130, 0x134, 0x138, 0x13c, 0x140, 0x144, 0x148, 0x15c, 0x160, 0x164, 0x168, 0x16c, 0x170),
    'body:ec0': (0x6f743ec0, 0x6f743f10, 0x1d, '87f1d4006868e0b702c0db5623df91c813c0c012e1a85e7aee959284eebc4e07'),
    'EC0_STRS': ('Dee', 'Sha', '%c%s', 'DeepLevelPathing', 'Water', 'WavesDepth'),
    'callers:6f743ec0': ((0x6f72b1c2, 0x6f72b1d9, 0x6f72b20c), (0x6f72b160, 0x6f72b160, 0x6f72b160), (), 0x0),
    'callers:6f727df0': ((0x6f71891b, 0x6f72b1cb, 0x6f72b213, 0x6f72b2ff, 0x6f74343a), (0x6f718780, 0x6f72b160, 0x6f72b160, 0x6f72b270, 0x6f743420), (), 0x0),
    'callers:6f743420': ((0x6f72b1e8,), (0x6f72b160,), (), 0x0),
    'callers:6f72b270': ((0x6f72b25a,), (0x6f72b160,), (), 0x0),
    'callers:6f70e1a0': ((0x6f70e359, 0x6f73bca0), (0x6f70e350, 0x6f73bc40), (), 0x0),
    'body:b370': (0x6f72b370, 0x6f72b545, 0x96, 'b4a72217324ecaf89c04f97f5ce1bfecf5c5c51ebf2a91a9dcf356fb4f019a95'),
    'body:i2f': (0x6f053b90, 0x6f053be5, 0x27, 'f8778361e338a7cef773dd8a98d01f283b5a1020bb8daaad24dc25d07e0fff25'),
    'body:fsub': (0x6f0528b0, 0x6f0529b4, 0x65, 'ef62e69485b4aba32d19e9e9d327eeb3832cd732e772175edb582adf5921818f'),
    'body:fadd': (0x6f0529d0, 0x6f052ae2, 0x6c, '413a0df20acb95fc92ee970a982dda1f5ce81a1cebe4e9c99d8869d296a6f245'),
    'body:fmul': (0x6f0527e0, 0x6f0528ab, 0x4e, '33cf1bf7aa99ad519636e75cce685cfd4a5374a88c9935f51a78001fc51f32b3'),
    'body:g7ab0': (0x6f727ab0, 0x6f727b6c, 0x3c, 'ac22c4195b6768e767b1cd2fbe680ba73987bb172b8022aa8383a1a8fc3ed52d'),
    'body:r7e60': (0x6f727e60, 0x6f727ed8, 0x2f, '722a4c724c975d061ce262e571a72c32971cfa6f85d8a875e62f037d2a9aba63'),
    'body:t7b0': (0x6f7707b0, 0x6f7707ce, 0xe, '1dd1d84fd7406e2966e34e8ea08b7fd09504bac00644e555f023cafb9e200cee'),
    'body:c1c0': (0x6f70f1c0, 0x6f70f1d7, 0x9, 'f8f5fd4d6e861be13f7559ec57a76edfb615d8de8b1dc087622f68f09cad1fd2'),
    'body:grain': (0x6f719cf0, 0x6f719d29, 0x15, 'c51eeadbaa9e30aec8adf7b4af2d11f299de84a8358629cf903eab45bed4c63e'),
    'body:reserve': (0x6f334df0, 0x6f334e71, 0x34, 'a60cbee070af02daa5e4fe497654d2cdfad3f3902c57daea2217cacac9c4bef4'),
    'CELL_STRS': ('.?AVunreal@@', '.I'),
    'CELL_CONSTS': (0x3fa3faf7, 0x3e800000, (0x0, 0x1, 0x0, 0x1), (0x0, 0x0, 0x1, 0x1)),
    'callers:6f72b370': ((0x6f72b102,), (0x6f72ad30,), (), ()),
    'callers:6f727e60': ((0x6f7707c2,), (0x6f7707b0,), (), ()),
    'callers:6f7707b0': ((0x6f23487c, 0x6f666f62), (0x6f234710, 0x6f666f20), (), ()),
    'callers:6f727ab0': ((0x6f72b449,), (0x6f72b370,), (), ()),
    'CELLBAND:0x77c': ((0x6f70c3da, 'disp', 'W', 0x6f70c177), (0x6f72b3c2, 'disp', 'addr', 0x6f72b370)),
    'CELLOOB_N:0x77c': (0x9, 0x7),
    'CELLBAND:0x780': ((0x6f70c3e0, 'disp', 'W', 0x6f70c177), (0x6f727e66, 'disp', 'R', 0x6f727e60)),
    'CELLOOB_N:0x780': (0x7, 0x5),
    'CELLBAND:0x784': ((0x6f70c3e6, 'disp', 'W', 0x6f70c177), (0x6f70fd5d, 'disp', 'R', 0x6f70fc70), (0x6f727ec2, 'disp', 'R', 0x6f727e60), (0x6f72b4fe, 'disp', 'R', 0x6f72b370)),
    'CELLOOB_N:0x784': (0x7, 0x3),
    'CELLBAND:0x788': ((0x6f70c3ec, 'disp', 'W', 0x6f70c177),),
    'CELLOOB_N:0x788': (0x5, 0x4),
    'EH_A': ((0x6f931fa0, 'ebp - 0x14', 0xc, 0x6f931fa6, 0x6f70ef20, 0x6f70ef20, 0x9, ((0x6fbb39b4, '.?AUOcclusionVertex@CTerrain@@'),), ()), (0x6f931fab, 'ebp - 0x14', 0x1c, 0x6f931fb1, 0x6f70ef40, 0x6f70ef40, 0x9, ((0x6fbb39dc, '.?AUOcclusionVertexObjects@CTerrain@@'),), ()), (0x6f931fb6, 'ebp - 0x14', 0x2c, 0x6f931fbc, 0x6f70ef00, 0x6f70ef00, 0x9, ((0x6fbb3a0c, '.?AUOccluderObject@CTerrain@@'),), ()), (0x6f931fc1, 'ebp - 0x14', 0xa0, 0x6f931fca, 0x6f6ea4f0, 0x6f6ea4f0, 0x9, ((0x6fbb338c, '.?AUObjectChance@@'),), ()), (0x6f931fcf, 'ebp - 0x14', 0xdc, 0x6f931fd8, 0x6f70f1a0, 0x6f70f1a0, 0x9, ((0x6fbb3a34, '.?AVTerrainVertex@@'),), ()), (0x6f931fdd, 'ebp - 0x14', 0xec, 0x6f931fe6, 0x6f70f0c0, 0x6f70f0c0, 0x9, ((0x6fbb3a50, '.?AUTerrainTexture@@'),), ()), (0x6f931feb, 'ebp - 0x14', 0xfc, 0x6f931ff4, 0x6f70f080, 0x6f70f080, 0x25, ((0x6fbb3a70, '.?AUTerrainModel@@'), (0x6fbb3a50, '.?AUTerrainTexture@@')), ()), (0x6f931ff9, 'ebp - 0x14', 0x10c, 0x6f932002, 0x6f70edc0, 0x6f70edc0, 0x9, ((0x6fbb3a8c, '.PAUTerrainModel@@'),), ()), (0x6f932007, 'ebp - 0x14', 0x11c, 0x6f932010, 0x6f70f000, 0x6f70f000, 0x5d, ((0x6fbb3aa8, '.?AUTerrainGridModel@@'), (0x6fbb3b50, '.?AUTerrainImage@@'), (0x6fbb3a70, '.?AUTerrainModel@@'), (0x6fbb3a50, '.?AUTerrainTexture@@')), ()), (0x6f932015, 'ebp - 0x14', 0x12c, 0x6f93201e, 0x6f70eeb0, 0x6f70eeb0, 0x9, ((0x6fbb3ac8, '.?AUCliffType@@'),), ()), (0x6f932023, 'ebp - 0x14', 0x13c, 0x6f93202c, 0x6f70ee60, 0x6f70e580, 0x22, ((0x6fb7dfec, '.?AVCImVector@NTempest@@'), (0x6fbb3ae0, '.?AUCliffDoodad@@')), ('6f70ee60 jmp 0x6f70e580',)), (0x6f932031, 'ebp - 0x10', -1, 0x6f932034, 0x6f70e370, 0x6f1a6fd0, 0x7, (), ('6f70e370 jmp 0x6f1a6fd0',)), (0x6f932039, 'ebp - 0x14', 0x154, 0x6f932042, 0x6f70e390, 0x6f1a6fd0, 0x7, (), ('6f70e396 jmp 0x6f1a6fd0',)), (0x6f932047, 'ebp - 0x14', 0x174, 0x6f932050, 0x6f05ca70, 0x6f05ca70, 0x9, (), ()), (0x6f932055, 'ebp - 0x14', 0x184, 0x6f93205e, 0x6f70eed0, 0x6f70eed0, 0x9, ((0x6fbb3afc, '.?AUDoodadPathing@@'),), ()), (0x6f932063, 'ebp - 0x14', 0x194, 0x6f93206c, 0x6f029d40, 0x6f029d40, 0x9, (), ()), (0x6f932071, 'ebp - 0x14', 0x1a4, 0x6f93207a, 0x6f02dcb0, 0x6f02dcb0, 0x9, (), ()), (0x6f93207f, 'ebp - 0x14', 0x1bc, 0x6f932088, 0x6f19aa40, 0x6f19aa40, 0x9, (), ()), (0x6f93208d, 'ebp - 0x14', 0x1e0, 0x6f932096, 0x6f029d40, 0x6f029d40, 0x9, (), ()), (0x6f93209b, 'ebp - 0x14', 0x218, 0x6f9320a4, 0x6f0d4ee0, 0x6f0d4ee0, 0x9, ((0x6fb7dfec, '.?AVCImVector@NTempest@@'),), ()), (0x6f9320a9, 'ebp - 0x14', 0x228, 0x6f9320b2, 0x6f0d4e20, 0x6f0d4e20, 0x9, (), ()), (0x6f9320b7, 'ebp - 0x14', 0x238, 0x6f9320c0, 0x6f70f180, 0x6f70f180, 0x9, ((0x6fbb3b18, '.?AVShadowPixel@@'),), ()), (0x6f9320c5, 'ebp - 0x14', 0x268, 0x6f9320ce, 0x6f02dcb0, 0x6f02dcb0, 0x9, (), ()), (0x6f9320d3, 'ebp - 0x14', 0x278, 0x6f9320dc, 0x6f02dcb0, 0x6f02dcb0, 0x9, (), ()), (0x6f9320e1, 'ebp - 0x14', 0x288, 0x6f9320ea, 0x6f70ef60, 0x6f70ef60, 0x9, ((0x6fbb3b34, '.?AUShadowTexture@@'),), ()), (0x6f9320ef, 'ebp - 0x14', 0x29c, 0x6f9320f8, 0x6f70f4e0, 0x6f70f4e0, 0x2f, (), ()), (0x6f9320fd, 'ebp - 0x14', 0x2c4, 0x6f932106, 0x6f70f040, 0x6f70f040, 0x41, ((0x6fbb3b50, '.?AUTerrainImage@@'), (0x6fbb3a70, '.?AUTerrainModel@@'), (0x6fbb3a50, '.?AUTerrainTexture@@')), ()), (0x6f93210b, 'ebp - 0x14', 0x2d4, 0x6f932114, 0x6f70f600, 0x6f70f600, 0x2f, (), ()), (0x6f932119, 'ebp - 0x14', 0x308, 0x6f932122, 0x6f70f100, 0x6f70ea80, 0x22, ((0x6fb7fcc8, '.PAUHTEXTURE__@@'), (0x6fbb3b6c, '.?AUWaterLevelInfo@@')), ('6f70f100 jmp 0x6f70ea80',)), (0x6f932127, 'ebp - 0x14', 0x740, 0x6f932130, 0x6f0d4ec0, 0x6f0d4ec0, 0x9, ((0x6fb7df54, '.?AVC3Vector@NTempest@@'),), ()), (0x6f932135, 'ebp - 0x14', 0x750, 0x6f93213e, 0x6f0d4ea0, 0x6f0d4ea0, 0x9, ((0x6fb7e010, '.?AVC2Vector@NTempest@@'),), ()), (0x6f932143, 'ebp - 0x14', 0x760, 0x6f93214c, 0x6f0d4ee0, 0x6f0d4ee0, 0x9, ((0x6fb7dfec, '.?AVCImVector@NTempest@@'),), ()), (0x6f932151, 'ebp - 0x14', 0x77c, 0x6f93215a, 0x6f70f1c0, 0x6f70f1c0, 0x9, ((0x6fb8c814, '.?AVunreal@@'),), ()), (0x6f93215f, 'ebp - 0x14', 0x794, 0x6f932168, 0x6f70eef0, 0x6f70e650, 0x22, ((0x6fbb3b8c, '.?AUHeightMap@@'),), ('6f70eef0 jmp 0x6f70e650',)), (0x6f93216d, 'ebp - 0x14', 0x7a4, 0x6f932176, 0x6f710480, 0x6f710480, 0x9, (), ()), (0x6f93217b, 'ebp - 0x14', 0x9ac, 0x6f932184, 0x6f02dcb0, 0x6f02dcb0, 0x9, (), ()), (0x6f932189, 'ebp - 0x14', 0x9bc, 0x6f932192, 0x6f02dcb0, 0x6f02dcb0, 0x9, (), ()), (0x6f932197, 'ebp - 0x14', 0x9cc, 0x6f9321a0, 0x6f70edc0, 0x6f70edc0, 0x9, ((0x6fbb3a8c, '.PAUTerrainModel@@'),), ())),
    'EH_A_END': 0x6f9321a5,
    'EH_A_FUNCINFO': (0x19930522, 0x26, 0x6fb466e4, 0x1, 0xffffffff, 0x6f931fa0),
    'EH_B': ((0x6f932360, 'ebp - 0x10', 0xc, 0x6f932366, 0x6f70ef20, 0x6f70ef20, 0x9, ((0x6fbb39b4, '.?AUOcclusionVertex@CTerrain@@'),), ()), (0x6f93236b, 'ebp - 0x10', 0x1c, 0x6f932371, 0x6f70ef40, 0x6f70ef40, 0x9, ((0x6fbb39dc, '.?AUOcclusionVertexObjects@CTerrain@@'),), ()), (0x6f932376, 'ebp - 0x10', 0x2c, 0x6f93237c, 0x6f70ef00, 0x6f70ef00, 0x9, ((0x6fbb3a0c, '.?AUOccluderObject@CTerrain@@'),), ()), (0x6f932381, 'ebp - 0x10', 0xa0, 0x6f93238a, 0x6f6ea4f0, 0x6f6ea4f0, 0x9, ((0x6fbb338c, '.?AUObjectChance@@'),), ()), (0x6f93238f, 'ebp - 0x10', 0xdc, 0x6f932398, 0x6f70f1a0, 0x6f70f1a0, 0x9, ((0x6fbb3a34, '.?AVTerrainVertex@@'),), ()), (0x6f93239d, 'ebp - 0x10', 0xec, 0x6f9323a6, 0x6f70f0c0, 0x6f70f0c0, 0x9, ((0x6fbb3a50, '.?AUTerrainTexture@@'),), ()), (0x6f9323ab, 'ebp - 0x10', 0xfc, 0x6f9323b4, 0x6f70f080, 0x6f70f080, 0x25, ((0x6fbb3a70, '.?AUTerrainModel@@'), (0x6fbb3a50, '.?AUTerrainTexture@@')), ()), (0x6f9323b9, 'ebp - 0x10', 0x10c, 0x6f9323c2, 0x6f70edc0, 0x6f70edc0, 0x9, ((0x6fbb3a8c, '.PAUTerrainModel@@'),), ()), (0x6f9323c7, 'ebp - 0x10', 0x11c, 0x6f9323d0, 0x6f70f000, 0x6f70f000, 0x5d, ((0x6fbb3aa8, '.?AUTerrainGridModel@@'), (0x6fbb3b50, '.?AUTerrainImage@@'), (0x6fbb3a70, '.?AUTerrainModel@@'), (0x6fbb3a50, '.?AUTerrainTexture@@')), ()), (0x6f9323d5, 'ebp - 0x10', 0x12c, 0x6f9323de, 0x6f70eeb0, 0x6f70eeb0, 0x9, ((0x6fbb3ac8, '.?AUCliffType@@'),), ()), (0x6f9323e3, 'ebp - 0x10', 0x13c, 0x6f9323ec, 0x6f70ee60, 0x6f70e580, 0x22, ((0x6fb7dfec, '.?AVCImVector@NTempest@@'), (0x6fbb3ae0, '.?AUCliffDoodad@@')), ('6f70ee60 jmp 0x6f70e580',)), (0x6f9323f1, 'ebp - 0x10', 0x154, 0x6f9323fa, 0x6f70e390, 0x6f1a6fd0, 0x7, (), ('6f70e396 jmp 0x6f1a6fd0',)), (0x6f9323ff, 'ebp - 0x10', 0x174, 0x6f932408, 0x6f05ca70, 0x6f05ca70, 0x9, (), ()), (0x6f93240d, 'ebp - 0x10', 0x184, 0x6f932416, 0x6f70eed0, 0x6f70eed0, 0x9, ((0x6fbb3afc, '.?AUDoodadPathing@@'),), ()), (0x6f93241b, 'ebp - 0x10', 0x194, 0x6f932424, 0x6f029d40, 0x6f029d40, 0x9, (), ()), (0x6f932429, 'ebp - 0x10', 0x1a4, 0x6f932432, 0x6f02dcb0, 0x6f02dcb0, 0x9, (), ()), (0x6f932437, 'ebp - 0x10', 0x1bc, 0x6f932440, 0x6f19aa40, 0x6f19aa40, 0x9, (), ()), (0x6f932445, 'ebp - 0x10', 0x1e0, 0x6f93244e, 0x6f029d40, 0x6f029d40, 0x9, (), ()), (0x6f932453, 'ebp - 0x10', 0x218, 0x6f93245c, 0x6f0d4ee0, 0x6f0d4ee0, 0x9, ((0x6fb7dfec, '.?AVCImVector@NTempest@@'),), ()), (0x6f932461, 'ebp - 0x10', 0x228, 0x6f93246a, 0x6f0d4e20, 0x6f0d4e20, 0x9, (), ()), (0x6f93246f, 'ebp - 0x10', 0x238, 0x6f932478, 0x6f70f180, 0x6f70f180, 0x9, ((0x6fbb3b18, '.?AVShadowPixel@@'),), ()), (0x6f93247d, 'ebp - 0x10', 0x268, 0x6f932486, 0x6f02dcb0, 0x6f02dcb0, 0x9, (), ()), (0x6f93248b, 'ebp - 0x10', 0x278, 0x6f932494, 0x6f02dcb0, 0x6f02dcb0, 0x9, (), ()), (0x6f932499, 'ebp - 0x10', 0x288, 0x6f9324a2, 0x6f70ef60, 0x6f70ef60, 0x9, ((0x6fbb3b34, '.?AUShadowTexture@@'),), ()), (0x6f9324a7, 'ebp - 0x10', 0x29c, 0x6f9324b0, 0x6f70f4e0, 0x6f70f4e0, 0x2f, (), ()), (0x6f9324b5, 'ebp - 0x10', 0x2c4, 0x6f9324be, 0x6f70f040, 0x6f70f040, 0x41, ((0x6fbb3b50, '.?AUTerrainImage@@'), (0x6fbb3a70, '.?AUTerrainModel@@'), (0x6fbb3a50, '.?AUTerrainTexture@@')), ()), (0x6f9324c3, 'ebp - 0x10', 0x2d4, 0x6f9324cc, 0x6f70f600, 0x6f70f600, 0x2f, (), ()), (0x6f9324d1, 'ebp - 0x10', 0x308, 0x6f9324da, 0x6f70f100, 0x6f70ea80, 0x22, ((0x6fb7fcc8, '.PAUHTEXTURE__@@'), (0x6fbb3b6c, '.?AUWaterLevelInfo@@')), ('6f70f100 jmp 0x6f70ea80',)), (0x6f9324df, 'ebp - 0x10', 0x740, 0x6f9324e8, 0x6f0d4ec0, 0x6f0d4ec0, 0x9, ((0x6fb7df54, '.?AVC3Vector@NTempest@@'),), ()), (0x6f9324ed, 'ebp - 0x10', 0x750, 0x6f9324f6, 0x6f0d4ea0, 0x6f0d4ea0, 0x9, ((0x6fb7e010, '.?AVC2Vector@NTempest@@'),), ()), (0x6f9324fb, 'ebp - 0x10', 0x760, 0x6f932504, 0x6f0d4ee0, 0x6f0d4ee0, 0x9, ((0x6fb7dfec, '.?AVCImVector@NTempest@@'),), ()), (0x6f932509, 'ebp - 0x10', 0x77c, 0x6f932512, 0x6f70f1c0, 0x6f70f1c0, 0x9, ((0x6fb8c814, '.?AVunreal@@'),), ()), (0x6f932517, 'ebp - 0x10', 0x794, 0x6f932520, 0x6f70eef0, 0x6f70e650, 0x22, ((0x6fbb3b8c, '.?AUHeightMap@@'),), ('6f70eef0 jmp 0x6f70e650',)), (0x6f932525, 'ebp - 0x10', 0x7a4, 0x6f93252e, 0x6f710480, 0x6f710480, 0x9, (), ()), (0x6f932533, 'ebp - 0x10', 0x9ac, 0x6f93253c, 0x6f02dcb0, 0x6f02dcb0, 0x9, (), ()), (0x6f932541, 'ebp - 0x10', 0x9bc, 0x6f93254a, 0x6f02dcb0, 0x6f02dcb0, 0x9, (), ()), (0x6f93254f, 'ebp - 0x10', 0x9cc, 0x6f932558, 0x6f70edc0, 0x6f70edc0, 0x9, ((0x6fbb3a8c, '.PAUTerrainModel@@'),), ())),
    'EH_B_END': 0x6f93255d,
    'EH_B_FUNCINFO': (0x19930522, 0x25, 0x6fb46838, 0x1, 0xffffffff, 0x6f932360),
    'EH_BASE_NAMES': ('6f964df8=.?AVCMemBlock@NTempest@@', '6f952158=.?AVCEntity@NTempest@@', '6fa588d0=.?AV?$CPriorityQ@VTerrainLayerPriority@@V1@@NTempest@@'),
    'body:e90': (0x6f713e90, 0x6f713f9e, 0x61, '054634745554b9158e355262d995dfb61597989663ffc9851e8c65314afd8ed8'),
    'body:fa0': (0x6f713fa0, 0x6f714037, 0x37, '7975cf0cb66c5926f68a29635d99e6f8c3ead249504e55867988ea4751a23d03'),
    'VAR_F4_TOTAL': (0x255, 0x1b),
    'VAR_F4_BAND': ((0x6f70bf76, 'disp', 'W', 0x6f70bf5f, None, False), (0x6f710045, 'disp', 'R', 0x6f70fc70, None, False), (0x6f713e72, 'disp', 'R', 0x6f713e40, (0x6f713e7a, 'mov dword ptr [ecx + edx*8 - 0x10], edi', 0x0, 'W'), False), (0x6f719ffc, 'disp', 'R', 0x6f719fa0, (0x6f71a005, 'mov eax, dword ptr [ecx + eax]', 0x0, 'R'), False), (0x6f71d3e1, 'disp', 'R', 0x6f71d3d0, (0x6f71d3e7, 'mov ecx, dword ptr [edi + eax + 4]', 0x4, 'R'), False), (0x6f71d3f4, 'disp', 'R', 0x6f71d3d0, (0x6f71d3fa, 'mov dword ptr [edi + eax + 4], 0', 0x4, 'W'), False), (0x6f71d40f, 'disp', 'R', 0x6f71d3d0, None, False), (0x6f71d43c, 'disp', 'W', 0x6f71d3d0, None, False), (0x6f722f36, 'disp', 'R', 0x6f722f10, (0x6f722f40, 'cmp dword ptr [ecx], edx', 0x0, 'R'), False), (0x6f723040, 'disp', 'R', 0x6f722f80, (0x6f723048, 'push dword ptr [eax + ecx]', 0x0, 'R'), False), (0x6f7230f8, 'disp', 'R', 0x6f722f80, (0x6f723100, 'mov eax, dword ptr [edx]', 0x0, 'R'), False), (0x6f7242ce, 'disp', 'R', 0x6f724120, (0x6f7242d6, 'mov ecx, dword ptr [ecx + eax*8 + 8]', 0x8, 'R'), False), (0x6f727591, 'disp', 'R', 0x6f727550, (0x6f727599, 'mov eax, dword ptr [eax + ecx*8]', 0x0, 'R'), False), (0x6f727610, 'disp', 'R', 0x6f7275b0, (0x6f72761c, 'mov eax, dword ptr [esi + eax - 0x10]', 0x0, 'R'), False), (0x6f729c5f, 'disp', 'R', 0x6f729c40, (0x6f729c65, 'cmp dword ptr [ecx + 0xc], 0', 0xc, 'R'), False), (0x6f72ceab, 'disp', 'R', 0x6f72ccc0, (0x6f72ceb3, 'mov ecx, dword ptr [eax + ecx*8]', 0x0, 'R'), False), (0x6f72e5b7, 'disp', 'R', 0x6f72e560, (0x6f72e5bd, 'mov ecx, dword ptr [ecx]', 0x0, 'R'), False), (0x6f730ef6, 'disp', 'R', 0x6f730a70, None, False), (0x6f73a610, 'disp', 'R', 0x6f73a5c0, (0x6f73a618, 'push dword ptr [eax + ebx]', 0x0, 'R'), False), (0x6f73d400, 'disp', 'R', 0x6f73d020, (0x6f73d40f, 'mov esi, dword ptr [ebx + eax]', 0x0, 'R'), False), (0x6f73f0f0, 'disp', 'R', 0x6f73f0c0, (0x6f73f0f6, 'mov ecx, dword ptr [ecx + edi]', 0x0, 'R'), False), (0x6f7429c0, 'disp', 'R', 0x6f742990, (0x6f7429cc, 'push dword ptr [eax + ebx]', 0x0, 'R'), False), (0x6f74a82f, 'disp', 'W', 0x6f74a7e0, None, False), (0x6f74a902, 'disp', 'W', 0x6f74a860, None, False), (0x6f74d9c4, 'disp', 'R', 0x6f74d920, None, False), (0x6f74f394, 'disp', 'R', 0x6f74f2d0, None, False), (0x6f74f3a2, 'disp', 'R', 0x6f74f2d0, None, False)),
    'VAR_F4_LABEL_HOSTS': (0x6f7240e0, 0x6f729b80),
    'VAR_F4_OOB_AWARE_R': (),
    'VAR_F4_FIELDS': ((0x0, 0xd), (0x4, 0x2), (0x8, 0x1), (0xc, 0x1)),
    'callers:6f7240e0': ((), (), (), ()),
    'callers:6f729b80': ((0x6f72a423,), (0x6f72a230,), (), ()),
    'callers:6f73d020': ((0x6f72f6b1, 0x6f736199, 0x6f73e3f9), (0x6f72f640, 0x6f736190, 0x6f73e3f0), (), 0x0),
    'body:f640': (0x6f72f640, 0x6f72f788, 0x6c, '1daa80dab4477484a41ec33eac5d82e32d1139e9f634966b82fdfd9bc9a9c340'),
    'callers:6f72f640': ((0x6f7295c6, 0x6f7333cb, 0x6f73d70a), (0x6f729260, 0x6f733230, 0x6f73d6f0), (), 0x0),
    'body:stub_vt4': (0x6f73e3f0, 0x6f73e404, 0x7, 'beb8a748adefc4b274ac2f3ab2cada764d4b4b0a232788b7d5e3ea174a6a2c89'),
    'callers:6f73e3f0': ((), (), ('rdata:6fa5893c',)),
    'body:stub_vt8': (0x6f736190, 0x6f7361a4, 0x7, '1f7481580c34af438cd8a9800061d7fad51b10275f617aa15b33804a6d986e5e'),
    'callers:6f736190': ((), (), ('rdata:6fa58940',)),
    'UNDO_FAMILY': ((0x6fa58900, 0x6facb8d4, '.?AVCVertexUndoable@@', (0x6f711b70, 0x6f73e410, 0x6f7361b0, 0x6f6efdb0, 0x6f6ee480, 0x6f731390)), (0x6fa5891c, 0x6facb860, '.?AVCVertexUndoableGroup@@', (0x6f711ba0, 0x6f73e430, 0x6f7361d0, 0x6f72d120, 0x6f6ee480, 0x6f7313a0)), (0x6fa58938, 0x6facb920, '.?AVCTextureListUndoable@@', (0x6f711ab0, 0x6f73e3f0, 0x6f736190, 0x6f6efdb0, 0x6f6ee480, 0x6f731380)), (0x6fa58954, 0x6facb96c, '.?AVCCliffDoodadUndoable@@', (0x6f7119f0, 0x6f73e3b0, 0x6f736150, 0x6f6efdb0, 0x6f6ee480, 0x6f731330))),
    'vtrefs:6fa58938': ('text:6f70ca20', 'text:6f710165', 'text:6f711ab8'),
    'vtrefs:6fa58900': ('text:6f70cbf8',),
    'vtrefs:6fa5891c': ('text:6f70cc72', 'text:6f71029c', 'text:6f7124fa', 'text:6f714168', 'text:6f71a28e', 'text:6f71a531', 'text:6f71ad86', 'text:6f71ba86', 'text:6f71c0b9', 'text:6f71c5a3', 'text:6f7208e6', 'text:6f7237dd', 'text:6f737afe'),
    'vtrefs:6fa58954': ('text:6f70bd9d',),
    'callers:6f722f10': ((0x6f71bc85, 0x6f71c101, 0x6f741ae8), (0x6f71b5e0, 0x6f71bf80, 0x6f741980), ()),
    'site_target:6f71bc85': ('call', '0x6f722f10'),
    'site_target:6f71c101': ('call', '0x6f722f10'),
    'site_target:6f741ae8': ('call', '0x6f722f10'),
    'callers:6f71b5e0': ((), (), (), 0x0),
    'callers:6f71bf80': ((0x6f76f7a9,), (0x6f76f790,), (), 0x0),
    'callers:6f741980': ((0x6f717870, 0x6f721ad8, 0x6f74196a), (0x6f717820, 0x6f721a50, 0x6f741950), (), 0x0),
    'body:cookie': (0x6f771125, 0x6f771134, 0x4, '0d4e90af21ab05bf5dd3a51ffad72c1a20899d6ab09d7773cf6cac5adabd4c6c'),
    'cookie_calls': (0x43a8, 0x0),
}


def build():
    del LINES[:]
    del CHECKS[:]
    s0_identity()
    s1_coldb()
    s2_getters()
    s3_loader()
    s4_fill()
    s5_init()
    s6_cell()
    s7_unwind()
    s8_entry()
    s9_upstream()
    s10_cookie()
    s11_join()
    return "\n".join(LINES) + "\n"


def main():
    text = build()
    red = [c for c in CHECKS if not c[1]]
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
    elif not GEN and os.path.exists(SUMM):
        with open(SUMM, "r", encoding="utf-8", newline="") as f:
            old = f.read()
        if hashlib.sha256(old.encode("utf-8")).hexdigest() != digest:
            print("[RED] summary-hash-drift")
            red.append(("summary-hash", False, digest))
    print("checks=%d pass=%d red=%d" % (len(CHECKS), len(CHECKS) - len(red), len(red)))
    print("summary-sha256=%s" % digest)
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main())
