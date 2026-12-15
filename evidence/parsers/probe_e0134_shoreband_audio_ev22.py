# -*- coding: utf-8 -*-
"""E-0134④ 域 AUDIO-EV22：岸波精灵串列组两体内业＋列号公式＋[0x6fbb81d4] 零填充全局槽与
动态初始化通道＋WaterLevelInfo 三方向旗（2026-12-16，音频线轮 45 SHOREBAND-EV）。

消费面：audio 台账轮 44（TERRAIN-WATER-EV）沿留移交①②——
  ① 岸波精灵串列组：FUN_6f6e4e20／FUN_6f6e4d10 两体内业，行尾段三组串的列号公式。
  ② [0x6fbb81d4] 静态缺省单元值语义（E-0245 勘正候选⑥ 消费裁定）＋WaterLevelInfo
     +0x168/+0x16c/+0x170 运行期状态位语义（消费侧帧动画体 FUN_6f715270）。

查库先行（零 REA job）：FUN_6f719230 尾段三组环伪码在库（ev49-b raw·行 +0x184/+0x190·步长
  0x208/0x104）；FUN_6f715270 全式读法在库（E-0300 增补十二 C·W14——但三方向旗位命名未证）；
  CWaterDB 49 列名表与 vtable 槽 5..8 在库（EV21 S1）；__security_check_cookie 在库（EV21 S10）。
  真空洞＝两体内业、列号公式、零填充尾区字节通道、动态初始化 thunk、三方向旗写站——本探针补面。

零桥 capstone 真字节（零 REA job、零进程、零视觉判读、零 crates、零 unicorn/执行台）：
  S1  .data 节边界与镜像通道：VA 0x6fbb81d4＝零填充尾区（节内偏移 0x5f1d4 ≥ raw 0x5f000）；
      0x3fa3faf7 全文件恰 1 站＝_RDATA VA 0x6fbfb1d4（越界读假值源）；R110 thunk 0x6f001bf0 join。
  S2  动态初始化通道：写原语 FUN_6f053b90（零臂原值存／非零臂软件 int→float 位转换）；
      [0x6fbb81d4] 初始化 thunk [0x6f001a30,0x6f001a3c)＝xor edx,edx 显式写 0；E9→写原语 205 站。
  S3  全引擎普查（E8 函数起点 30996·213.5 万指令覆盖）：[0x6fbb81d4] 读站 2551（零绝对写站）；
      形态分类 mov/push/comiss/movss；已知站成员核。
  S4  FUN_6f6e4e20 [0x6f6e4e20,0x6f6e4e78)：组→Var 列号跳转表三臂（0x17/0x19/0x1b）＋尾跳
      vt+0x18（slot6 整数取值体）＋i 越界零臂；CWaterDB vtable 槽 5/6 实核。
  S5  FUN_6f6e4d10 [0x6f6e4d10,0x6f6e4df7)：两 0x104 栈缓冲＋先取 col 0x15（shoreDir）再按组
      取 File 列（0x16/0x18/0x1a）＋j==-1 随机臂（FUN_6f704ee0＝MSVCR120!rand 均匀 [lo,hi)）＋
      Storm!Ordinal_578 组装尾调（fmt '%s\\%s\\%s'@0x6fa5308c·ext '.mdl'@0x6f970c50）＋Storm
      侧校验壳（负参 raise 0x57）→内业 0x1503a3f0。
  S6  行装载环站（FUN_6f719230 [+0x184/+0x190·步长 4/0x208·cmp 3]）＋跨域 join
      FUN_6f6f1c80 预载走查器两站（e0281 域）。
  S7  FUN_6f715270 [0x6f715270,0x6f715505)：三方向旗写站（+0x170 Z 振荡 ±1／+0x168 U 往复 ±1／
      +0x16c V 往复 ±1）＋环绕常量 [0x6f950d8c]=1.0f＋帧索引链（+0x174/+0x178）＋尾调
      FUN_6f715110。
  S8  init 写站（FUN_6f743420 [ebp-0x118]/[ebp-0x114]=1→movq [+0x168]／[+0x170]=1／
      movq 零对 [+0x15c,+0x160]）。
  S9  [0x6fbb81d4] 消费站：FUN_6f72b370 两站（has==0 臂＋角环 w 臂）＋FUN_6f727e60
      count==0 臂＋e0245 四 rect getter 解析失败臂（0x6f1e459f/0x6f1e45bf/0x6f1e45df/0x6f1e45ff）。
  S10 join 叙事与勘正/精化清单。

用法：python -I evidence/parsers/probe_e0134_shoreband_audio_ev22.py [--write|--check]
（--gen＝开发期冻结值产出，非验证口径。）
"""
import bisect
import hashlib
import os
import re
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
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0134-shoreband-audio-ev22.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(GAME_DIR, "Game.dll")
STORM_DLL = os.path.join(GAME_DIR, "Storm.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

REG = capstone.x86.X86_OP_REG
IMM = capstone.x86.X86_OP_IMM
MEM = capstone.x86.X86_OP_MEM

LINES = []
CHECKS = []
MISSING = object()
FRZ = {
    "data:va2rel": (0x6fb59000, 0x000a163c, 0x00b57800, 0x0005f000, 0x6fbb81d4, 0x0005f1d4),
    "data:fa3faf7_hits": (1, 0x00bb69d4),
    "init:e9_writer_census": (205, 0x6f0019c8),
    "census:function_starts": 30996,
    "census:covered": 2135091,
    "census:hits": 2551,
    "census:mov": 1706,
    "census:push": 517,
    "census:comiss_ucomiss": 246,
    "census:movss": 73,
    "census:absolute_writes": 0,
    "body:e4e20": (0x6f6e4e20, 0x6f6e4e5e, 24, "1c67e40350e115886ba9c57f8d369603a03face7b9e70111f0984eadb6c95524"),
    "vtable:cwaterdb_5_8": (0x6fa5304c, 0x6f6d0d30, 0x6f6cf0f0, 0x6f6ce900, 0x6f6d1c60),
    "body:e4d10": (0x6f6e4d10, 0x6f6e4df7, 84, "19dc0118900bbb0a96e4e06e36e89261dca3ecf9a2684d4aba9a4fe41c5b183b"),
    "body:f704ee0": (0x6f704ee0, 0x6f704f00, 18, "90a1916e0531a6b38a58f806ad386b8d9a06d2f297da943dd613cac572c32849"),
    "const:fmt": b"%s\\%s\\%s",
    "const:ext": b".mdl\x00",
    "thunk:e4d10_storm578": (0x6f1205d4, 0x6f94e5c4),
    "body:storm578": (0x1503ae30, 0x1503ae64, 24, "3cd92c20963c5103095a9e21e6550f0299c4b7b25ec14cc08cea1555d6b3c45c"),
    "xdom:e4e20_callers": [0x6f6e4d3b, 0x6f6f1e74, 0x6f719414],
    "xdom:e4d10_callers": [0x6f6f1e9b, 0x6f71943e],
    "body:f715270": (0x6f715270, 0x6f715505, 132, "b171fe04f32e33a2e7451d791d820dcfa740d72a00c9f6946a1f4c1c89b2b789"),
    "const:wrap_1.0": b"\x00\x00\x80?",
}


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        print("[RED] %s  %s" % (name, detail))


def frz(key, value):
    if GEN:
        print("FRZ[%r] = %s" % (key, lit(value)))
        return True
    exp = FRZ.get(key, MISSING)
    ok = exp == value
    check("frz:" + key, ok, "" if ok else "got %r exp %r" % (value, exp))
    return ok


def lit(v):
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


img = Image(GAME_DLL)
NAME, TVA, TVS, TRA, TRS = img.text
TEXT_LO, TEXT_HI = TVA, TVA + TVS


def ins(lo, hi):
    return [x for x in img.md.disasm(img.code(lo, hi - lo + 16), lo) if x.address < hi]


def tail_ok(hi, tail):
    o = img.off(hi)
    if tail.startswith("pad:"):
        run = img.data[o:o + 16]
        return run[0] == 0xCC
    want = bytes.fromhex(tail)
    return img.data[o:o + len(want)] == want


def body(name, lo, hi, tail, title):
    ls = ["%08x %s %s" % (x.address, x.mnemonic, x.op_str) for x in ins(lo, hi)]
    got = hashlib.sha256("\n".join(ls).encode()).hexdigest()
    frz("body:" + name, (lo, hi, len(ls), got))
    check("tail:" + name, tail_ok(hi, tail), "tail bytes at %08x" % hi)
    w("%s [%08x,%08x)（%d 条线性·体摘要 sha256 %s…）：" % (title, lo, hi, len(ls), got[:16]))
    for line in ls:
        w("  " + line)


def pins(lo, hi, table, title):
    tbl = {x.address: (x.mnemonic, x.op_str) for x in ins(lo, hi)}
    w("%s：" % title)
    for site, mnem, ops in table:
        got = tbl.get(site)
        ok = got is not None and got[0] == mnem and n(got[1]) == n(ops)
        check("pin:%08x" % site, ok, "%s %s" % got if got else "not-in-body")
        w("  站 %08x  %s %s%s" % (site, mnem, ops, "" if ok else "  [MISMATCH]"))


def storm_img():
    return Image(STORM_DLL)


def storm_ins(simg, lo, hi):
    return [x for x in simg.md.disasm(simg.r(lo, hi - lo + 16), lo) if x.address < hi]


def storm_body(name, simg, lo, hi, title):
    ls = ["%08x %s %s" % (x.address, x.mnemonic, x.op_str) for x in storm_ins(simg, lo, hi)]
    got = hashlib.sha256("\n".join(ls).encode()).hexdigest()
    frz("body:" + name, (lo, hi, len(ls), got))
    w("%s [%08x,%08x)（%d 条·体摘要 sha256 %s…）：" % (title, lo, hi, len(ls), got[:16]))
    for line in ls:
        w("  " + line)


def run_s1():
    w("== S1 .data 节边界与镜像通道 ==")
    check("sha:game", sha256_file(GAME_DLL) == GAME_SHA, "Game.dll digest")
    check("sha:storm", sha256_file(STORM_DLL) == STORM_SHA, "Storm.dll digest")
    secs = dict((nm, (v, vs, ra, rs)) for nm, v, vs, ra, rs in img.secs)
    dv, dvs, dra, drs = secs[".data"]
    va = 0x6FBB81D4
    rel = va - dv
    frz("data:va2rel", (dv, dvs, dra, drs, va, rel))
    check("data:zerofill", rel >= drs,
          "rel=%08x rawsize=%08x -> zero-fill tail" % (rel, drs))
    w(".data VA=%08x VSIZE=%x RAW=%08x RAWSIZE=%x；VA 0x6fbb81d4 节内偏移 %08x ≥ RAWSIZE %x"
      "＝零填充尾区（文件无字节·加载值 0x00000000）。" % (dv, dvs, dra, drs, rel, drs))
    # whole-file search: 0x3fa3faf7 exactly once, at .data-raw-end + 0x1d4 (= _RDATA VA 0x6fbfb1d4)
    pat = struct.pack("<I", 0x3FA3FAF7)
    hits = []
    start = 0
    while True:
        i = img.data.find(pat, start)
        if i < 0:
            break
        hits.append(i)
        start = i + 1
    frz("data:fa3faf7_hits", (len(hits), hits[0] if hits else None))
    check("data:fa3faf7_once", len(hits) == 1 and hits[0] == dra + rel, "file offsets of 0x3fa3faf7")
    rv, rvs, rra, rrs = secs["_RDATA"]
    w("0x3fa3faf7 全文件恰 1 站＝文件偏移 %08x＝.data raw 尾(+0x1d4)＝_RDATA VA %08x 字节——"
      "EV21「镜像 0x3fa3faf7」系 .data 越界读落在 _RDATA 的假值（勘正候选⑥ 推翻）。" % (hits[0], rv + (hits[0] - rra)))
    # R110 join: thunk 0x6f001bf0 writes 300 (0x12c) to 0x6fbb8268 via writer
    pins(0x6F001BF0, 0x6F001BFF, [
        (0x6F001BF0, "mov", "edx, 0x12c"),
        (0x6F001BF5, "mov", "ecx, 0x6fbb8268"),
        (0x6F001BFA, "jmp", "0x6f053b90"),
    ], "R110 thunk 0x6f001bf0（edx=0x12c=300→[0x6fbb8268]=300.0f）")


def run_s2():
    w("")
    w("== S2 动态初始化通道 ==")
    # writer primitive FUN_6f053b90: zero arm + non-zero arm stations
    pins(0x6F053B90, 0x6F053BE0, [
        (0x6F053B91, "mov", "edi, ecx"),
        (0x6F053B93, "test", "edx, edx"),
        (0x6F053B95, "jne", "0x6f053b9d"),
        (0x6F053B97, "mov", "dword ptr [edi], edx"),
        (0x6F053BB2, "call", "0x6f052b50"),
        (0x6F053BD6, "shl", "eax, 0x17"),
        (0x6F053BDB, "or", "eax, ebx"),
    ], "写原语 FUN_6f053b90（零臂原值存／非零臂软件 int→float 位转换）")
    # initializer thunk for [0x6fbb81d4]
    pins(0x6F001A30, 0x6F001A3C, [
        (0x6F001A30, "xor", "edx, edx"),
        (0x6F001A32, "mov", "ecx, 0x6fbb81d4"),
        (0x6F001A37, "jmp", "0x6f053b90"),
    ], "[0x6fbb81d4] 初始化 thunk（xor edx,edx＝显式写 0）")
    # E9 census to writer
    cnt = 0
    first = None
    d = img.data
    i = d.find(b"\xe9", TRA, TRA + TRS - 4)
    while i >= 0:
        v = TVA + (i - TRA)
        rel = struct.unpack_from("<i", d, i + 1)[0]
        if (v + 5 + rel) & 0xFFFFFFFF == 0x6F053B90:
            cnt += 1
            if first is None:
                first = v
        i = d.find(b"\xe9", i + 1, TRA + TRS - 4)
    frz("init:e9_writer_census", (cnt, first))
    w("动态初始化 thunk 带：E9→写原语 FUN_6f053b90 恰 %d 站（首站 %08x）＝节尾零填充全局的"
      "int→float 动态初始化器族；[0x6fbb81d4] 的 thunk 写值 0→运行期初值 0.0f。" % (cnt, first))


def run_s3():
    w("")
    w("== S3 [0x6fbb81d4] 全引擎普查（E8 函数起点法） ==")
    d = img.data
    starts = set()
    i = d.find(b"\xe8", TRA, TRA + TRS - 4)
    while i >= 0:
        v = TVA + (i - TRA)
        rel = struct.unpack_from("<i", d, i + 1)[0]
        t = (v + 5 + rel) & 0xFFFFFFFF
        if TEXT_LO <= t < TEXT_HI:
            starts.add(t)
        i = d.find(b"\xe8", i + 1, TRA + TRS - 4)
    frz("census:function_starts", len(starts))
    md = img.md
    hits = []
    covered = 0
    for s in sorted(starts):
        code = img.r(s, 0x8000)
        addr = s
        j = 0
        m = len(code)
        while j < m:
            try:
                x = next(md.disasm(code[j:j + 16], addr))
            except StopIteration:
                break
            for op in x.operands:
                if (op.type == IMM and op.imm == 0x6FBB81D4) or \
                   (op.type == MEM and op.mem.base == 0 and op.mem.disp == 0x6FBB81D4):
                    hits.append((x.address, x.mnemonic, x.op_str))
                    break
            if x.mnemonic == "ret" and j + x.size < m and code[j + x.size] == 0xCC:
                break
            addr += x.size
            j += x.size
            covered += 1
    frz("census:covered", covered)
    frz("census:hits", len(hits))
    cls = {}
    for _, mn, _ops in hits:
        cls[mn] = cls.get(mn, 0) + 1
    frz("census:mov", cls.get("mov", 0))
    frz("census:push", cls.get("push", 0))
    frz("census:comiss_ucomiss", cls.get("comiss", 0) + cls.get("ucomiss", 0))
    frz("census:movss", cls.get("movss", 0))
    writes = [h for h in hits
              if h[1] in ("mov", "movss") and h[2].startswith("dword ptr [0x6fbb81d4],")]
    frz("census:absolute_writes", len(writes))
    known = (0x6F72B388, 0x6F72B424, 0x6F727E72)
    got = set(h[0] for h in hits)
    for k in known:
        check("census:known_%08x" % k, k in got, "known station in census")
    w("E8 函数起点 %d·覆盖 %d 条指令：[0x6fbb81d4] 读站恰 %d（mov %d／push 取址 %d／"
      "comiss+ucomiss %d／movss %d）·绝对写站 0——全引擎热读 float 槽（静态零填充＋动态初始化写 0）。"
      % (len(starts), covered, len(hits), cls.get("mov", 0), cls.get("push", 0),
         cls.get("comiss", 0) + cls.get("ucomiss", 0), cls.get("movss", 0)))


def run_s4():
    w("")
    w("== S4 FUN_6f6e4e20 组计数取值体（岸波三组·Var 列） ==")
    body("e4e20", 0x6F6E4E20, 0x6F6E4E5E, "pad:", "FUN_6f6e4e20 组计数（thiscall(ecx=CWaterDB 行), 栈参 2=组 i）")
    pins(0x6F6E4E20, 0x6F6E4E5E, [
        (0x6F6E4E23, "mov", "eax, dword ptr [ebp + 0xc]"),
        (0x6F6E4E39, "mov", "dword ptr [ebp + 0xc], 0x1b"),
        (0x6F6E4E41, "jmp", "dword ptr [eax + 0x18]"),
        (0x6F6E4E46, "mov", "dword ptr [ebp + 0xc], 0x19"),
        (0x6F6E4E4E, "jmp", "dword ptr [eax + 0x18]"),
        (0x6F6E4E53, "mov", "dword ptr [ebp + 0xc], 0x17"),
        (0x6F6E4E5B, "jmp", "dword ptr [eax + 0x18]"),
        (0x6F6E4E31, "xor", "eax, eax"),
        (0x6F6E4E34, "ret", "8"),
    ], "组→Var 列三臂（i=0→0x17=23 shoreSVar／i=1→0x19=25 shoreOCVar／i=2→0x1b=27 shoreICVar）"
       "＋列值覆写栈参 2 尾跳 vt+0x18＋i 越界零臂 ret 8")
    vt = 0x6FA5304C
    s5, s6, s7, s8 = (img.u32(vt + 4 * k) for k in (5, 6, 7, 8))
    frz("vtable:cwaterdb_5_8", (vt, s5, s6, s7, s8))
    check("vtable:slot5_str", s5 == 0x6F6D0D30, "vtable slot5")
    check("vtable:slot6_int", s6 == 0x6F6CF0F0, "vtable slot6")
    check("vtable:slot8_flt", s8 == 0x6F6D1C60, "vtable slot8")
    w("计数列公式 col_Var(i) = 23 + 2*i（i∈{0,1,2}）＝{23 shoreSVar, 25 shoreOCVar, 27 shoreICVar}；"
      "取值通道＝行 vtable（CWaterDB::vftable 0x6fa5304c）槽 6（+0x18·整数取值体 FUN_6f6cf0f0）——"
      "vtable 槽 5/6/8 实核 {%08x, %08x, %08x}。i∉{0,1,2} 返 0。" % (s5, s6, s8))


def run_s5():
    w("")
    w("== S5 FUN_6f6e4d10 岸波串取值体（shoreDir 前缀＋File 列＋Storm!578 组装） ==")
    body("e4d10", 0x6F6E4D10, 0x6F6E4DF7, "pad:", "FUN_6f6e4d10 串取值（thiscall(ecx=行), 栈参 行,组,目的,0x104,j）")
    pins(0x6F6E4D10, 0x6F6E4DF7, [
        (0x6F6E4D23, "mov", "eax, dword ptr [ebp + 0x10]"),
        (0x6F6E4D27, "mov", "ebx, dword ptr [ebp + 0x18]"),
        (0x6F6E4D2B, "mov", "esi, dword ptr [ebp + 0xc]"),
        (0x6F6E4D3B, "call", "0x6f6e4e20"),
        (0x6F6E4D42, "jne", "0x6f6e4d59"),
        (0x6F6E4D5E, "mov", "edx, eax"),
        (0x6F6E4D60, "xor", "ecx, ecx"),
        (0x6F6E4D62, "call", "0x6f704ee0"),
        (0x6F6E4D77, "push", "0x15"),
        (0x6F6E4D7E, "call", "dword ptr [edx + 0x14]"),
        (0x6F6E4D8C, "lea", "ecx, [esi + 0x1a]"),
        (0x6F6E4D91, "mov", "ecx, 0x18"),
        (0x6F6E4D98, "mov", "ecx, 0x16"),
        (0x6F6E4DB1, "call", "dword ptr [eax + 0x14]"),
        (0x6F6E4DB4, "push", "0x6f970c50"),
        (0x6F6E4DC9, "push", "0x6fa5308c"),
        (0x6F6E4DD7, "call", "0x6f1205d4"),
        (0x6F6E4DE4, "mov", "eax, 1"),
        (0x6F6E4DF4, "ret", "0x14"),
    ], "计数→j==-1 随机臂→vt 槽 5 col 0x15（shoreDir）→组 File 列 {0x16,0x18,0x1a}→"
       "Storm!#578(dest,0x104,fmt,dir,file,file,j,ext)→返 1")
    # FUN_6f704ee0 random pick body
    body("f704ee0", 0x6F704EE0, 0x6F704F00, "ff2514e4946f", "FUN_6f704ee0 均匀随机 [lo,hi)（ecx=lo, edx=hi）")
    pins(0x6F704EE0, 0x6F704F00, [
        (0x6F704EE6, "sub", "esi, edi"),
        (0x6F704EF1, "call", "dword ptr [0x6f94e414]"),
        (0x6F704EF8, "idiv", "esi"),
        (0x6F704EFA, "lea", "eax, [edi + edx]"),
        (0x6F704EFF, "ret", ""),
    ], "range<=0 返 lo／否则 MSVCR120!rand()%range+lo")
    # constants
    c1 = img.r(0x6FA5308C, 8)
    c2 = img.r(0x6F970C50, 5)
    frz("const:fmt", c1)
    frz("const:ext", c2)
    check("const:fmt_is_sss", c1 == b"%s\\%s\\%s", "fmt string")
    check("const:ext_is_mdl", c2 == b".mdl\x00", "ext string")
    # thunk identity
    b = img.r(0x6F1205D4, 6)
    iat = struct.unpack_from("<I", b, 2)[0] if b[:2] == b"\xff\x25" else None
    frz("thunk:e4d10_storm578", (0x6F1205D4, iat))
    check("thunk:storm578_iat", iat == 0x6F94E5C4, "thunk jmp [iat]")
    w("尾调 thunk 0x6f1205d4＝jmp [0x6f94e5c4]＝Storm.dll!Ordinal_578；fmt='%s\\%s\\%s'"
      "@0x6fa5308c·ext='.mdl'@0x6f970c50；j==-1→FUN_6f704ee0(0,count) 随机变体"
      "（MSVCR120!rand IAT 0x6f94e414）。")
    # Storm side: validation shell
    simg = storm_img()
    storm_body("storm578", simg, 0x1503AE30, 0x1503AE64, "Storm!Ordinal_578 校验壳")
    sp = [(0x1503AE45, "jne", "0x1503ae52"),
          (0x1503AE47, "push", "0x57"),
          (0x1503AE49, "call", "0x1501d770"),
          (0x1503AE5D, "call", "0x1503a3f0")]
    stbl = {x.address: (x.mnemonic, x.op_str) for x in storm_ins(simg, 0x1503AE30, 0x1503AE64)}
    for site, mnem, ops in sp:
        got = stbl.get(site)
        ok = got is not None and got[0] == mnem and n(got[1]) == n(ops)
        check("spin:%08x" % site, ok, "%s %s" % got if got else "not-in-body")
    w("Storm 侧＝参数校验壳：负参 raise 0x57（0x1501d770）→尾调内业 0x1503a3f0"
      "（令牌拆分内业归 Storm 域沿留）。")


def run_s6():
    w("")
    w("== S6 行装载环站（FUN_6f719230 尾段三组环）＋跨域 join ==")
    check("bytes:7193fd", img.code(0x6F7193FD, 6).hex() == "8d8190010000", "lea [+0x190] bytes")
    check("bytes:719406", img.code(0x6F719406, 6).hex() == "8d8184010000", "lea [+0x184] bytes")
    pins(0x6F7193C0, 0x6F719470, [
        (0x6F7193FD, "lea", "eax, [ecx + 0x190]"),
        (0x6F719406, "lea", "eax, [ecx + 0x184]"),
        (0x6F719414, "call", "0x6f6e4e20"),
        (0x6F719421, "mov", "dword ptr [ecx], eax"),
        (0x6F719434, "push", "0x104"),
        (0x6F71943E, "call", "0x6f6e4d10"),
        (0x6F719444, "add", "edi, 0x104"),
        (0x6F719452, "add", "dword ptr [ebp - 4], 4"),
        (0x6F719457, "add", "dword ptr [ebp - 8], 0x208"),
        (0x6F719461, "cmp", "ebx, 3"),
    ], "三组环：组计数→行 +0x184+4i（0x6f719421）／组串逐 j→行 +0x190+0x208i+0x104j／cmp 3")
    # cross-domain join: preload walker FUN_6f6f1c80
    d = img.data

    def e8_callers(t):
        out = []
        i = d.find(b"\xe8", TRA, TRA + TRS - 4)
        while i >= 0:
            v = TVA + (i - TRA)
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if (v + 5 + rel) & 0xFFFFFFFF == t:
                out.append(v)
            i = d.find(b"\xe8", i + 1, TRA + TRS - 4)
        return out

    c20 = e8_callers(0x6F6E4E20)
    c10 = e8_callers(0x6F6E4D10)
    frz("xdom:e4e20_callers", c20)
    frz("xdom:e4d10_callers", c10)
    check("xdom:e4e20_3", c20 == [0x6F6E4D3B, 0x6F6F1E74, 0x6F719414], "e4e20 E8 callers")
    check("xdom:e4d10_2", c10 == [0x6F6F1E9B, 0x6F71943E], "e4d10 E8 callers")
    w("E8 调用方普查：FUN_6f6e4e20←{FUN_6f6e4d10 内部 0x6f6e4d3b, FUN_6f6f1c80 0x6f6f1e74, "
      "FUN_6f719230 0x6f719414}；FUN_6f6e4d10←{FUN_6f6f1c80 0x6f6f1e9b, FUN_6f719230 0x6f71943e}"
      "——FUN_6f6f1c80＝tilesetSpecific 门预载走查器（e0281 域）同调两体＝e0281 R2"
      "「FUN_6f6e4d10 族三段语义未证」的同体事实面由本节闭合（其调用域侧归 e0281 窗消费）。")


def run_s7():
    w("")
    w("== S7 FUN_6f715270 水体帧动画步进（三方向旗定谳） ==")
    body("f715270", 0x6F715270, 0x6F715505, "pad:",
         "FUN_6f715270（thiscall(ecx=ctx), 栈参 arg8,argC,dt；逐层 [ctx+0x310]+i*0x17c·[ctx+0x30c] 层）")
    pins(0x6F715270, 0x6F715505, [
        (0x6F715283, "cmp", "dword ptr [ebx + 0x30c], 0"),
        (0x6F7152A0, "mov", "edi, dword ptr [ebx + 0x310]"),
        (0x6F7152A6, "movss", "xmm0, dword ptr [esi + edi + 0x130]"),
        (0x6F7152AF, "movd", "xmm1, dword ptr [esi + edi + 0x170]"),
        (0x6F7152E6, "addss", "xmm1, dword ptr [esi + edi + 0x164]"),
        (0x6F7152EF, "comiss", "xmm1, xmm0"),
        (0x6F7152FD, "mov", "dword ptr [esi + edi + 0x170], 0xffffffff"),
        (0x6F715318, "mov", "dword ptr [esi + edi + 0x170], 1"),
        (0x6F71532C, "cmp", "dword ptr [esi + edi + 0x134], 0"),
        (0x6F715334, "movd", "xmm2, dword ptr [esi + edi + 0x168]"),
        (0x6F71533D, "movd", "xmm1, dword ptr [esi + edi + 0x16c]"),
        (0x6F715354, "addss", "xmm2, dword ptr [esi + edi + 0x15c]"),
        (0x6F71535D, "addss", "xmm1, dword ptr [esi + edi + 0x160]"),
        (0x6F715391, "mov", "dword ptr [esi + edi + 0x168], 0xffffffff"),
        (0x6F7153B5, "mov", "dword ptr [esi + edi + 0x168], 1"),
        (0x6F7153ED, "cmp", "dword ptr [esi + edi + 0x138], 0"),
        (0x6F71540E, "mov", "dword ptr [esi + edi + 0x16c], 0xffffffff"),
        (0x6F715432, "mov", "dword ptr [esi + edi + 0x16c], 1"),
        (0x6F715474, "addss", "xmm3, dword ptr [esi + edi + 0x174]"),
        (0x6F715493, "divss", "xmm1, dword ptr [esi + edi + 0x150]"),
        (0x6F7154BF, "add", "eax, dword ptr [esi + edi + 0x14c]"),
        (0x6F7154C7, "idiv", "ecx"),
        (0x6F7154CC, "mov", "dword ptr [esi + edi + 0x178], edx"),
        (0x6F7154D4, "add", "esi, 0x17c"),
        (0x6F7154F9, "call", "0x6f715110"),
    ], "Z 振荡臂 +0x164/+0x170（越 maxZ[+0x118] 置 −1 0x6f7152fd·低 minZ[+0x124] 置 +1 0x6f715318）"
       "＋U 臂 +0x15c/+0x168（revX[+0x134]≠0 往复·0x6f715391/0x6f7153b5）＋V 臂 +0x160/+0x16c"
       "（revY[+0x138] 门·0x6f71540e/0x6f715432）＋帧链 +0x174/+0x150/+0x140/+0x14c/+0x178"
       "＋尾调 FUN_6f715110")
    wc = img.r(0x6F950D8C, 4)
    frz("const:wrap_1.0", wc)
    check("const:wrap_is_1.0", wc == b"\x00\x00\x80\x3f", "wrap constant")
    w("三方向旗定谳：+0x170＝Z 振荡方向旗（int ±1·初 1·每帧超界翻向无 rev 门）；"
      "+0x168＝U 滚动方向旗（int ±1·初 1·仅 revX≠0 往复模式写·环绕模式恒不写）；"
      "+0x16c＝V 滚动方向旗（int ±1·初 1·仅 revY≠0 往复模式写）——环绕步进 ±1.0"
      "（[0x6f950d8c]=1.0f）钳界［maxX/maxY +0x110/+0x114·minX/minY +0x11c/+0x120］；"
      "帧索引链与 W14 公式逐式实证（t=+0x174+dt 存回·period=numTex[+0x140]/texRate[+0x150]·"
      "idx=(trunc(rem/period*numTex)+texOffset[+0x14c]) % numTex→+0x178）。")


def run_s8():
    w("")
    w("== S8 行填充体 init 写站（FUN_6f743420） ==")
    pins(0x6F743420, 0x6F7436D0, [
        (0x6F7435D9, "mov", "dword ptr [ebp - 0x118], 1"),
        (0x6F7435E5, "mov", "dword ptr [ebp - 0x114], 1"),
        (0x6F74369E, "movq", "qword ptr [ebx + 0x15c], xmm0"),
        (0x6F7436AE, "movq", "qword ptr [ebx + 0x168], xmm0"),
        (0x6F7436B6, "mov", "dword ptr [ebx + 0x164], eax"),
        (0x6F7436BC, "mov", "dword ptr [ebx + 0x170], 1"),
    ], "init：[ebp-0x118]=1／[ebp-0x114]=1→movq [+0x168]=+0x16c=1；[+0x170]=1；"
       "xorps 零对 [+0x15c,+0x160]=0；[+0x164]=eax（Z 偏移源）")
    w("WaterLevelInfo 运行期域 init：+0x15c/+0x160（U/V 滚动位）＝0、+0x164（Z 振荡位）＝eax、"
      "+0x168/+0x16c/+0x170（三方向旗）＝1 常量——EV21 记录表「=1」三域的写站闭面。")


def run_s9():
    w("")
    w("== S9 [0x6fbb81d4] 消费站（terrain 域＋e0245 域） ==")
    pins(0x6F72B370, 0x6F72B545, [
        (0x6F72B388, "mov", "eax, dword ptr [0x6fbb81d4]"),
        (0x6F72B424, "mov", "eax, dword ptr [0x6fbb81d4]"),
    ], "FUN_6f72b370 两站（has==0 臂 H＝全局；角环 w 臂）")
    pins(0x6F727E60, 0x6F727E80, [
        (0x6F727E66, "cmp", "dword ptr [esi + 0x780], 0"),
        (0x6F727E72, "mov", "ecx, dword ptr [0x6fbb81d4]"),
        (0x6F727E79, "mov", "dword ptr [eax], ecx"),
    ], "FUN_6f727e60 count==0 臂（*out＝全局）")
    for lo, hi, site in ((0x6F1E4590, 0x6F1E45B0, 0x6F1E459F),
                         (0x6F1E45B0, 0x6F1E45D0, 0x6F1E45BF),
                         (0x6F1E45D0, 0x6F1E45F0, 0x6F1E45DF),
                         (0x6F1E45F0, 0x6F1E4610, 0x6F1E45FF)):
        pins(lo, hi, [(site, "mov", "eax, dword ptr [0x6fbb81d4]")],
             "rect getter @%08x 解析失败臂" % lo)
    w("terrain 域消费＝缺省单元值语义（FUN_6f72b370 has==0 臂 H／角环 w；FUN_6f727e60 "
      "count==0 臂 *out）＝运行期初值 0.0f；e0245 四 rect getter 解析失败臂同值——"
      "e0245 原文「DAT_6fbb81d4=0.0f」维持（勘正候选⑥ 推翻·裁定注记归 e0245.md）。")


def run_s10():
    w("")
    w("== S10 join 叙事 ==")
    w("①岸波精灵串列组：装载环 FUN_6f719230 尾段 3 组环（在库伪码 join）逐组"
      "FUN_6f6e4e20(行,i) 取计数（Var 列 col=23+2i·vtable 槽 6 整数取值体）存行 +0x184+4i，"
      "FUN_6f6e4d10(行,i,buf,0x104,j) 逐串（vt 槽 5 先取 col 21 shoreDir 前缀、再取 File 列 "
      "col=22+2i、Storm!Ordinal_578 以 '%s\\%s\\%s'+'.mdl' 组装第 j 个精灵路径入 buf）存行 "
      "+0x190+0x208i+0x104j；组序＝shoreS/shoreOC/shoreIC——EV21 S3 尾段「列组为推定」由本节"
      "机械证实转实证。②[0x6fbb81d4]＝.data 零填充尾区全局 float 槽：静态无字节、动态初始化"
      "thunk 显式写 0、全引擎 2551 读站零绝对写站；terrain 域缺省单元语义（0.0f）与 e0245 "
      "解析失败返回值（0.0f）维持；业务名与指针通道运行期再写＝沿留。③WaterLevelInfo "
      "+0x168/+0x16c/+0x170＝U/V/Z 三方向旗（int ±1·dword 写非位域·init=1·消费体 FUN_6f715270 "
      "站级全钉）——R44 沿留「位语义」措辞精化为方向旗语义。")


def main():
    if not GEN and not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0134_shoreband_audio_ev22.py [--write|--check] [--gen]")
        return 2
    run_s1()
    run_s2()
    run_s3()
    run_s4()
    run_s5()
    run_s6()
    run_s7()
    run_s8()
    run_s9()
    run_s10()
    text = "\n".join(LINES) + "\n"
    if GEN:
        return 0
    reds = [c for c in CHECKS if not c[1]]
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d lines)" % (SUMM, len(LINES)))
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    return 1 if reds else 0


if __name__ == "__main__":
    sys.exit(main())
