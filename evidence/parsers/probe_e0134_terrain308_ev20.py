# -*- coding: utf-8 -*-
"""E-0134④ 域 AUDIO-EV20：terrain 结构域 +0x308 语义＋层表/变体表构建方与写站穷尽普查
（2026-12-15，音频线轮 43 TERRAIN308-EV）。

消费面：audio 台账轮 42（TERRAIN-AUDIO-EV）沿留移交①②——
  ② +0x308 域语义（FUN_6f70ea80 体级全形：是什么／谁读谁写／与 +0x30c／+0x310 的关系）。
  ① 余量：+0xf0／+0xf4 非零值填充写方＋层表构建方（+0x30c 非零写站）＝全 .text 穷尽扫描
     （disp32＋imm32 两形·锚点对齐窗多锚投票·容器方法形回溯）。

零桥 capstone 真字节（零 REA job、零进程、零视觉判读、零 crates、零 unicorn/执行台）：
  S1  FUN_6f70ea80 全形（WaterLevelInfo 数组容器释放）。
  S2  调用站／静态引用普查（E8／E9／全镜像 dword）。
  S3  类型标签串定名。
  S4  ctor FUN_6f70be00 两容器零值带（变体容器 +0xec..+0xf8／层容器 +0x308..+0x314）。
  S5  水层初始化/重置体 FUN_6f72b160 全形＋五调用站实参。
  S6  SetCount FUN_6f73bc40 全形（+0x30c 计数写站）。
  S7  Reserve FUN_6f735030 全形（+0x308 容量写站／+0x310 基写站）＋默认粒度＋元素子对象零构造。
  S8  容器方法闭包（caller 普查＋零调用站死码清单）。
  S9  ctor EH funclet 目录两族（+0x308→0x6f70f100／+0xec→0x6f70f0c0）。
  S10 层容器三域 0x308／0x30c／0x310 全 .text 对齐窗普查。
  S11 变体容器（TerrainTexture 数组 @terrain+0xec）写方族七体＋注册入口三族。
  S12 变体容器四域 0xec／0xf0／0xf4／0xf8 全 .text 对齐窗普查＋带外地形感知函数消元。
  S13 join 叙事。

用法：python -I evidence/parsers/probe_e0134_terrain308_ev20.py [--write|--check]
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

from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0134-terrain308-audio-ev20.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
STORM = os.path.join(GAME_DIR, "Storm.dll")
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        print("[RED] %s  %s" % (name, detail))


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
TEXT_LO, TEXT_HI = TVA, TVA + TRS
BAND = (0x6F700000, 0x6F750000)
GETTER = 0x6F771060


# ---------------------------------------------------------------- 对齐窗扫描基建
def build_anchors():
    """函数入口锚点＝CC 填充后的 16 对齐入口 ∪ 全 .text E8/E9 rel32 目标。"""
    d = img.data
    anchors = set()
    for va in range((TVA + 15) & ~15, TEXT_HI, 16):
        o = img.off(va)
        if o is None:
            continue
        if d[o] != 0xCC and d[o - 1] == 0xCC:
            anchors.add(va)
    for opc in (0xE8, 0xE9):
        i = d.find(bytes([opc]), TRA, TRA + TRS - 4)
        while i >= 0:
            va = TVA + (i - TRA)
            rel = struct.unpack_from("<i", d, i + 1)[0]
            t = (va + 5 + rel) & 0xFFFFFFFF
            if TEXT_LO <= t < TEXT_HI:
                anchors.add(t)
            i = d.find(bytes([opc]), i + 1, TRA + TRS - 4)
    return sorted(anchors)


ANCH = build_anchors()


def func_of(site):
    k = bisect.bisect_right(ANCH, site) - 1
    return ANCH[k] if k >= 0 else None


def calls_to(target):
    """E8／E9 rel32 站（字节扫描＋站址解码 size=5 复核）。"""
    out8, out9 = [], []
    d = img.data
    for opc, sink in ((0xE8, out8), (0xE9, out9)):
        i = d.find(bytes([opc]), TRA, TRA + TRS - 4)
        while i >= 0:
            va = TVA + (i - TRA)
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if (va + 5 + rel) & 0xFFFFFFFF == target:
                ins = img.dis(va, 1)
                if ins and ins[0].size == 5:
                    sink.append(va)
            i = d.find(bytes([opc]), i + 1, TRA + TRS - 4)
    return out8, out9


def dword_refs(target):
    """全镜像 imm32 等值 dword 槽（VA 列表）。"""
    pat = struct.pack("<I", target)
    out = []
    i = img.data.find(pat)
    while i >= 0:
        for name, v, vs, ra, rs in img.secs:
            if ra <= i < ra + rs:
                out.append(v + (i - ra))
        i = img.data.find(pat, i + 1)
    return out


def occs(value):
    out = []
    i = img.data.find(struct.pack("<I", value), TRA, TRA + TRS)
    while i >= 0:
        out.append(TVA + (i - TRA))
        i = img.data.find(struct.pack("<I", value), i + 1, TRA + TRS)
    return out


def byte_level(v, value):
    """自 [v-9,v-1] 各起点解码一字节级候选：disp32 或 imm32 == value 恰落 [v,v+4)。"""
    res = {}
    for a in range(v - 9, v):
        if a < TEXT_LO:
            continue
        for x in img.md.disasm(img.code(a, 16), a, count=1):
            ok = False
            kind = None
            if x.disp == value and x.disp_size == 4 and x.address + x.disp_offset == v:
                ok, kind = True, "disp"
            elif x.imm_size == 4 and x.address + x.size - x.imm_size == v:
                for op in x.operands:
                    if op.type == 2 and (op.imm & 0xFFFFFFFF) == value:  # X86_OP_IMM
                        ok, kind = True, "imm"
            if ok:
                res[(x.address, x.size, x.mnemonic + " " + x.op_str)] = kind
    return res


def aligned(site):
    """自最近 <=12 锚点线性解码，对站址指令投票（三票一致即停）。"""
    k = bisect.bisect_right(ANCH, site) - 1
    votes = {}
    tried = 0
    j = k
    while j >= 0 and tried < 12 and site - ANCH[j] <= 0x8000:
        a = ANCH[j]
        j -= 1
        tried += 1
        cnt = 0
        for x in img.md.disasm(img.code(a, site + 16 - a), a):
            if x.address == site:
                key = (x.address, x.size, x.mnemonic + " " + x.op_str)
                votes[key] = votes.get(key, 0) + 1
                if votes[key] >= 3:
                    return votes, tried
                break
            if x.address > site:
                break
            cnt += 1
            if cnt > 20000:
                break
    return votes, tried


def classify(text):
    m, _, ops = text.partition(" ")
    dst, _, src = ops.partition(",")
    dst = dst.strip()
    src = src.strip()
    mem_dst = "ptr [" in dst or dst.startswith("[")
    mem_src = "[" in src
    if m == "lea":
        return "addr"
    if m == "mov":
        if mem_dst and not mem_src:
            return "W"
        if mem_src and not mem_dst:
            return "R"
        if mem_dst and mem_src:
            return "R->W"
    if m in ("cmp", "test", "push", "bt", "ucomiss", "comiss", "fucomip", "fld", "movss", "movsd",
             "movd", "movq", "movlps", "movups", "movdqu", "movaps", "movdqa", "crc32", "pmovmskb"):
        if m in ("movss", "movsd", "movd", "movq", "movlps", "movups", "movdqu", "movaps", "movdqa",
                 "fld") and mem_dst and not mem_src:
            return "W"
        if m in ("cmp", "test", "ucomiss", "comiss", "fucomip") and mem_dst and mem_src:
            return "RMW"
        return "R" if not mem_dst else "R"
    if m in ("add", "sub", "or", "and", "xor", "inc", "dec", "movsx", "movzx", "shl", "shr", "sar",
             "imul", "neg", "not", "xadd", "cmpxchg", "setne", "sete", "seta", "setb", "adc", "sbb",
             "rol", "ror", "bts", "btr", "btc", "shld", "shrd", "movsxd", "lea"):
        if mem_dst:
            return "RMW"
        return "R"
    if m.startswith("j") or m.startswith("set") or m.startswith("cmov"):
        return "R"
    return "?"


def scan_value(value):
    """全 .text 对 value 的对齐窗普查：[(addr,size,text,kind,cls,votes,tried,func,n_bl)] 升序。"""
    res = []
    for v in occs(value):
        bl = byte_level(v, value)
        if not bl:
            continue
        for (a, sz, text), kind in bl.items():
            votes, tried = aligned(a)
            nv = votes.get((a, sz, text), 0)
            res.append((a, sz, text, kind, classify(text), nv, tried, func_of(a), len(bl)))
            break
    res.sort(key=lambda r: r[0])
    return res


def conf(res):
    return [r for r in res if r[5] >= 1]


def unconf(res):
    return [r for r in res if r[5] == 0]


def row(r):
    return "%08x|%s|%s|%s" % (r[0], r[3], r[4], r[2])


def canon(rows):
    rows = sorted(rows)
    return len(rows), hashlib.sha256("\n".join(rows).encode()).hexdigest()


def body_lines(lo, hi):
    out = []
    for x in img.md.disasm(img.code(lo, hi - lo), lo):
        if x.address >= hi:
            break
        out.append("%08x %s %s" % (x.address, x.mnemonic, x.op_str))
    return out


def body_check(name, lo, hi, cnt, dig, title):
    ls = body_lines(lo, hi)
    got = hashlib.sha256("\n".join(ls).encode()).hexdigest()
    check("body:%s" % name, len(ls) == cnt and got == dig, "%d %s" % (len(ls), got))
    o = img.off(hi)
    check("int3:%s" % name, img.data[o] == 0xCC, hex(img.data[o]))
    w("%s [%08x,%08x)（%d 条线性·体摘要 sha256 %s…·体尾 int3 实钉）：" % (title, lo, hi, cnt, dig[:16]))


def pins(lo, hi, table, title):
    tbl = {}
    for x in img.md.disasm(img.code(lo, hi - lo), lo):
        if x.address >= hi:
            break
        tbl[x.address] = (x.mnemonic, x.op_str)
    w("  钉表 %s（%d 站）：" % (title, len(table)))
    for site, mnem, ops in table:
        ins = tbl.get(site)
        ok = ins is not None and ins[0] == mnem and n(ins[1]) == n(ops)
        check("pin:%08x" % site, ok, "%s %s" % ins if ins else "not-in-body")
        w("    %08x  %s %s" % (site, mnem, ops))


# ---------------------------------------------------------------- 钉值（自 Game.dll 机械生成）
BODY = {
    "EA80": (0x6F70EA80, 0x6F70EAD3, 34, "5b10b35c64c0b5c6ff6a77d2bea7cc2f6f85dd080a249a09ae94a41ae413decd"),
    "B160": (0x6F72B160, 0x6F72B264, 72, "34ff68baa8292bdf4b7f16097c4ee04b5695e8347ec96423e8e48bfe27f1c24a"),
    "BC40": (0x6F73BC40, 0x6F73BD09, 80, "934fc6727808da3553f86c93a161081ac4d15c8d39af2083b60c2d55f62cc5ea"),
    "5030": (0x6F735030, 0x6F735176, 107, "94e968163aebf140fe7c40b996fcfd79311075946336b5fb41486a2935c76148"),
    "9AB0": (0x6F719AB0, 0x6F719AE9, 21, "faefe813823ee0c841d413f787dafdfa3f9a27a701204bf666366d505dfad62d"),
    "E1A0": (0x6F70E1A0, 0x6F70E235, 23, "bc59a65641a8354fcf512c35c179dde698db65e14ba7f7279680adbc73e7a50c"),
    "E40V": (0x6F713E40, 0x6F713E84, 29, "1d5d1360e9a98966f95103bb8705b7a0b147df5edef0d9b3a85be4a6cd4c0c22"),
    "E90V": (0x6F713E90, 0x6F713F9E, 97, "054634745554b9158e355262d995dfb61597989663ffc9851e8c65314afd8ed8"),
    "FA0V": (0x6F713FA0, 0x6F714037, 55, "7975cf0cb66c5926f68a29635d99e6f8c3ead249504e55867988ea4751a23d03"),
    "C70V": (0x6F734C70, 0x6F734D0F, 65, "193525e762914fcffabc8c84915bdac4d72bb226e9172a35183913142f381d07"),
    "9F0V": (0x6F7199F0, 0x6F719A29, 21, "0cc245194dde5809f922645507a6633ad4879ff055c889cc7cbc7878976e5868"),
    "D3D0": (0x6F71D3D0, 0x6F71D449, 34, "8bc71caed47cae02f4cfd88a365815d35414009de526b56954910b444946f640"),
    "2F10": (0x6F722F10, 0x6F722F77, 45, "089cb3e3b5e1087cdc565365a3090b39b84343f0ce2f521179031ffe5611ba0e"),
    "F0C0": (0x6F70F0C0, 0x6F70F0D7, 9, "f77ebae51e19609c6b70cd87940ba2df57c013e5c95616c0115ef4317b9258f2"),
}

CALLERS = {
    "EA80": (0x6F70EA80, [0x6F70FDC7, 0x6F7117A6, 0x6F71D223, 0x6F7219B5], [0x6F70F100]),
    "BC40": (0x6F73BC40, [0x6F72B1B2], []),
    "5030": (0x6F735030, [0x6F7383E9, 0x6F73BC7A], []),
    "9AB0": (0x6F719AB0, [0x6F7383D1, 0x6F73BC5E], []),
    "E1A0": (0x6F70E1A0, [0x6F70E359, 0x6F73BCA0], []),
    "B160": (0x6F72B160, [0x6F71C784, 0x6F723E8A, 0x6F7295D6, 0x6F72EF35, 0x6F7328C5], []),
    "1930": (0x6F721930, [0x6F72109C, 0x6F72B16C], []),
    "F100": (0x6F70F100, [], [0x6F932122, 0x6F9324DA]),
    "E40V": (0x6F713E40, [0x6F722F5E, 0x6F733395, 0x6F73D1B8], []),
    "E90V": (0x6F713E90, [0x6F713E63], []),
    "FA0V": (0x6F713FA0, [0x6F733309], []),
    "C70V": (0x6F734C70, [0x6F713EFA, 0x6F713FD9, 0x6F731D7E, 0x6F7382F9], []),
    "9F0V": (0x6F7199F0, [0x6F713EE2, 0x6F713FC1, 0x6F731D66, 0x6F7382E1], []),
    "D3D0": (0x6F71D3D0, [0x6F7210D5, 0x6F73D199], []),
    "2F10": (0x6F722F10, [0x6F71BC85, 0x6F71C101, 0x6F741AE8], []),
    "D020": (0x6F73D020, [0x6F72F6B1, 0x6F736199, 0x6F73E3F9], []),
    "3230": (0x6F733230, [0x6F72EEE0], []),
    "C260": (0x6F73C260, [0x6F72930C, 0x6F73350E, 0x6F738F72], []),
    "DEAD_7383B0": (0x6F7383B0, [], []),
    "DEAD_7382C0": (0x6F7382C0, [], []),
    "DEAD_70E350": (0x6F70E350, [], []),
    "DEAD_731D50": (0x6F731D50, [], []),
    "DEAD_7117A0": (0x6F7117A0, [], []),
    "DEAD_71D200": (0x6F71D200, [], []),
    "DEAD_71D220": (0x6F71D220, [], []),
    "DEAD_71C780": (0x6F71C780, [], []),
    "DEAD_7328C0": (0x6F7328C0, [], []),
}

NO_DWORD_REFS = [0x6F70EA80, 0x6F73BC40, 0x6F735030, 0x6F713E40, 0x6F713E90, 0x6F713FA0, 0x6F734C70,
                 0x6F71D3D0, 0x6F72B160, 0x6F721930, 0x6F70F0E0, 0x6F70F0F0, 0x6F70F100, 0x6F722F10,
                 0x6F73D020, 0x6F733230, 0x6F7383B0, 0x6F7382C0, 0x6F70E350, 0x6F731D50, 0x6F7117A0,
                 0x6F71D200, 0x6F71D220, 0x6F71C780, 0x6F7328C0, 0x6F719AB0, 0x6F7199F0, 0x6F70E1A0]

TAGS = {
    0x6FB7FCC8: ".PAUHTEXTURE__@@",
    0x6FBB3B6C: ".?AUWaterLevelInfo@@",
    0x6FBB3A50: ".?AUTerrainTexture@@",
    0x6FBB3A70: ".?AUTerrainModel@@",
    0x6FBB3A34: ".?AVTerrainVertex@@",
    0x6FBB3D64: ".?AUTerrainWaterModel@@",
    0x6FBB3C84: ".?AUWEGeoset@@",
    0x6FBB3D44: ".?AUShoreWaveModel@@",
    0x6FB7E030: ".G",
    0x6F950B70: "delete",
    0x6FA58FBC: "WESTRING_WARNING_INVALIDTEXTUREID",
}

EXP = {
    "LAYER_TOTAL:0x308": (203, "2beedec419237a577c43860a5eb8529dcdc4ecee8041189039be8708f89eb82a"),
    "LAYER_BAND_ALL:0x308": (5, "b4f3ad970cc4ffe28e95c04c9c9104e23facc0a7da922fffae637a5e1b958124"),
    "LAYER_BAND_W:0x308": (2, "d83f70c756bf00ed3837e1ddc18e95c987ec84e3b5ff42f97509c370c683e7e3"),
    "LAYER_IMM_ALL:0x308": (11, "62288310e2be6f1a43ac665a2b8b6400e294cb5b06be3ef97ec4643960c04af4"),
    "LAYER_UNCONF:0x308": (1, "ba5eced41ec3a4bc632de171b762bb416e522e5fc958b432558cf782b978ecf6"),
    "LAYER_TOTAL:0x30c": (118, "897ccf31da2f4fbb116087e07d00fed31750b7962a88d8c99d092f72faef4786"),
    "LAYER_BAND_ALL:0x30c": (21, "1ca7594a69e79d261452244de387ea4bec6e8996cf74d91bc2210f86996e26fe"),
    "LAYER_BAND_W:0x30c": (2, "0885de7a5454421644fc2805aac826c385367cc34d9d727d8acb4ee27b8232ad"),
    "LAYER_IMM_ALL:0x30c": (3, "eb4f3cf6ccfb274b080e4473a6e35e9847d9a57231e169241d551e0a6636099d"),
    "LAYER_UNCONF:0x30c": (0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
    "LAYER_TOTAL:0x310": (168, "8756d926e0b8ee88d24b13ac612435b85dc868861697d0740a2f6d1b91b249a1"),
    "LAYER_BAND_ALL:0x310": (34, "22f7ee17b20d2be07fcc57b7de7e36baa6240f322f2bd80587148b4fe0a50a41"),
    "LAYER_BAND_W:0x310": (2, "634d02b3fdb0b89ff5aa77575d0e98e8eb4e7de918b70d839f1ca6c8509752b5"),
    "LAYER_IMM_ALL:0x310": (12, "d31335acb1bf48146435e7aba5066b1bd912bc62fb907c503710b999e3a4c1b1"),
    "LAYER_UNCONF:0x310": (0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
    "LAYER_LEA_OOB:0x308": (13, "b2f817c48a401f42c2e4911cda1d9ad05bf52937cca2fff3ee69db7fce36bfab"),
    "LAYER_ADD_IMM_ALL:0x308": (6, "580396f6a67a143b4530183f9f0a6e47b2b8f4129d9585cee67e0fd412dc8889"),
    "GETTER_AWARE_FUNCS": (115, "ff0d7612b9ef62ced4d02d76ad227bf9eea3d6d222dc6911e16feeab4d787c00"),
    "VAR_TOTAL:0xec": (1345, "203920055c06afe14263e3ecd2fb64bb52aa3461d0a140579199c88f85f87742"),
    "VAR_BAND_WRA:0xec": (6, "4d9a84ff0e42f60cc9c110dd3eb816e3950f140199a50e2264241bf0c06f3e20"),
    "VAR_BAND_W:0xec": (5, "6cf4c2329e2ff61ebc445b73fa4dbeb96f3e7e0ea893b4eef4d4baa6f9eb1f09"),
    "VAR_AWARE_OOB_WRA:0xec": (0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
    "VAR_UNCONF:0xec": (1, "46c76ad704a026319069f11c460b81738537c4e6e70a56307ff3a89913283d97"),
    "VAR_BAND_UNCONF:0xec": (0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
    "VAR_TOTAL:0xf0": (791, "b51737dd1ed1c0ba1ef9004f3de11c81f49d69e3b62732006996112a5b4a0e14"),
    "VAR_BAND_WRA:0xf0": (3, "7e640484d5953d32ab64941d8861ccd1bcf9394b5da1a55874205a908b8bcf3f"),
    "VAR_BAND_W:0xf0": (3, "7e640484d5953d32ab64941d8861ccd1bcf9394b5da1a55874205a908b8bcf3f"),
    "VAR_AWARE_OOB_WRA:0xf0": (1, "723a21c6f4182a96375d5774b3f2f13ca040e14974b40427026688b4e3d8f901"),
    "VAR_UNCONF:0xf0": (8, "1ec1bd09c7e758dc85ee4bc4a4b9fd254b967229a5a4eee18402f9f83cf0f265"),
    "VAR_BAND_UNCONF:0xf0": (5, "1e663204b07a8ec31f388e81e92d2ad3f1f1c466735c4f30a92b8e0d3f312a00"),
    "VAR_TOTAL:0xf4": (597, "9ba423e1e329be6d6763a8060696c8141fb71fad6cf77be9c3afeb7ddd2b5b4a"),
    "VAR_BAND_WRA:0xf4": (4, "a65585ff80e7cd5abf20ba6dccf8b812488482bb017e7bc63213610348388c5e"),
    "VAR_BAND_W:0xf4": (4, "a65585ff80e7cd5abf20ba6dccf8b812488482bb017e7bc63213610348388c5e"),
    "VAR_AWARE_OOB_WRA:0xf4": (0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
    "VAR_UNCONF:0xf4": (5, "b210e2cd5a1d786f5de8497b5f890f1aca946f8c360be3fd1f4c6158170849af"),
    "VAR_BAND_UNCONF:0xf4": (0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
    "VAR_TOTAL:0xf8": (630, "87a3224f498608e5896b1992542dab1d8d65368f6bcb10f5e1af4521274b00db"),
    "VAR_BAND_WRA:0xf8": (2, "c02ddfac5bf75b3d4d791631fe0af2578811665a082c0e878ed34cc1efe33737"),
    "VAR_BAND_W:0xf8": (2, "c02ddfac5bf75b3d4d791631fe0af2578811665a082c0e878ed34cc1efe33737"),
    "VAR_AWARE_OOB_WRA:0xf8": (0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
    "VAR_UNCONF:0xf8": (4, "2c9bcb7fe0d96e47fc32113a11f64dac80bba16e6f703293ff54fc46443a6348"),
    "VAR_BAND_UNCONF:0xf8": (0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
    "VAR_ADDRFORM_0xEC_ALL": (104, "7188f3f555f3833a2b7c4866b46502c3ef6a03e0ab20759eef238e925cc6d5a0"),
    "VAR_BAND_ADDRFORM_0xEC": (2, "28d60d3f1b29c4b355ee2d2b12e3f2c65ef03476c7fe243366d556a65251c269"),
    "VAR_FUNCLET_ADDRFORM_0xEC": (2, "fe17af0cd2afda5d6282c2cb79f72fa6c138f49c04baf1e42f37dd22a98e0f28"),
}

PINS = {
    "ctor": (0x6F70BE00, 0x6F70C380, [
        (0x6F70BF12, "mov", "dword ptr [ebx + 0xc4], 0"),
        (0x6F70BF1C, "mov", "dword ptr [ebx + 0xc8], 0"),
        (0x6F70BF26, "mov", "dword ptr [ebx + 0xcc], 0"),
        (0x6F70BF30, "mov", "dword ptr [ebx + 0xd0], 0"),
        (0x6F70BF3A, "mov", "dword ptr [ebx + 0xdc], 0"),
        (0x6F70BF44, "mov", "dword ptr [ebx + 0xe0], 0"),
        (0x6F70BF4E, "mov", "dword ptr [ebx + 0xe4], 0"),
        (0x6F70BF58, "mov", "dword ptr [ebx + 0xe8], 0"),
        (0x6F70BF62, "mov", "dword ptr [ebx + 0xec], 0"),
        (0x6F70BF6C, "mov", "dword ptr [ebx + 0xf0], 0"),
        (0x6F70BF76, "mov", "dword ptr [ebx + 0xf4], 0"),
        (0x6F70BF80, "mov", "dword ptr [ebx + 0xf8], 0"),
        (0x6F70C332, "lea", "ecx, [ebx + 0x2d4]"),
        (0x6F70C33D, "mov", "dword ptr [ebx + 0x2fc], 0"),
        (0x6F70C347, "mov", "dword ptr [ebx + 0x308], 0"),
        (0x6F70C351, "mov", "dword ptr [ebx + 0x30c], 0"),
        (0x6F70C35B, "mov", "dword ptr [ebx + 0x310], 0"),
        (0x6F70C365, "mov", "dword ptr [ebx + 0x314], 0"),
        (0x6F70C36F, "mov", "dword ptr [ebx + 0x320], 0"),
    ]),
    "bigdtor": (0x6F70FC70, 0x6F70FDE0, [
        (0x6F70FDC1, "lea", "ecx, [esi + 0x308]"),
        (0x6F70FDC7, "call", "0x6f70ea80"),
        (0x6F70FDCC, "lea", "ecx, [esi + 0x2d4]"),
    ]),
    "dtor6f721020": (0x6F721020, 0x6F7210E0, [
        (0x6F72109C, "call", "0x6f721930"),
        (0x6F7210A3, "call", "0x6f721300"),
        (0x6F7210AA, "cmp", "dword ptr [esi + 0x100], ebx"),
        (0x6F7210B4, "mov", "eax, dword ptr [esi + 0x104]"),
        (0x6F7210BF, "call", "0x6f721680"),
        (0x6F7210C5, "add", "edi, 0x94"),
        (0x6F7210D5, "call", "0x6f71d3d0"),
    ]),
    "1930": (0x6F721930, 0x6F7219DE, [
        (0x6F7219AF, "lea", "ecx, [ebx + 0x308]"),
        (0x6F7219B5, "call", "0x6f70ea80"),
        (0x6F7219BB, "mov", "dword ptr [ebx + 0x308], 0"),
        (0x6F7219C5, "mov", "dword ptr [ebx + 0x30c], 0"),
        (0x6F7219CF, "mov", "dword ptr [ebx + 0x310], 0"),
        (0x6F7219DD, "ret", ""),
    ]),
    "thunk_e920": (0x6F70F0E0, 0x6F70F0E5, [(0x6F70F0E0, "jmp", "0x6f70e920")]),
    "thunk_e9e0": (0x6F70F0F0, 0x6F70F0F5, [(0x6F70F0F0, "jmp", "0x6f70e9e0")]),
    "thunk_ea80": (0x6F70F100, 0x6F70F105, [(0x6F70F100, "jmp", "0x6f70ea80")]),
    "funcletA": (0x6F931FA0, 0x6F932130, [
        (0x6F931FE0, "add", "ecx, 0xec"),
        (0x6F931FE6, "jmp", "0x6f70f0c0"),
        (0x6F93211C, "add", "ecx, 0x308"),
        (0x6F932122, "jmp", "0x6f70f100"),
    ]),
    "funcletB": (0x6F932360, 0x6F9324E0, [
        (0x6F9323A0, "add", "ecx, 0xec"),
        (0x6F9323A6, "jmp", "0x6f70f0c0"),
        (0x6F9324D4, "add", "ecx, 0x308"),
        (0x6F9324DA, "jmp", "0x6f70f100"),
    ]),
    "d020": (0x6F73D020, 0x6F73D1E0, [
        (0x6F73D199, "call", "0x6f71d3d0"),
        (0x6F73D1B5, "push", "dword ptr [eax + esi*4]"),
        (0x6F73D1B8, "call", "0x6f713e40"),
    ]),
    "3230": (0x6F733230, 0x6F7333A0, [
        (0x6F7332E5, "call", "0x6f7274a0"),
        (0x6F733309, "call", "0x6f713fa0"),
        (0x6F733395, "call", "0x6f713e40"),
    ]),
    "b160call_c784": (0x6F71C780, 0x6F71C790, [(0x6F71C784, "call", "0x6f72b160")]),
    "b160call_3e8a": (0x6F723D50, 0x6F723E90, [(0x6F723E8A, "call", "0x6f72b160")]),
    "b160call_95d6": (0x6F729260, 0x6F7295E0, [(0x6F7295D6, "call", "0x6f72b160")]),
    "b160call_ef35": (0x6F72EE70, 0x6F72EF40, [(0x6F72EF35, "call", "0x6f72b160")]),
    "b160call_28c5": (0x6F7328C0, 0x6F7328D0, [(0x6F7328C5, "call", "0x6f72b160")]),
    "elim_76f250": (0x6F76F250, 0x6F76F26B, [
        (0x6F76F253, "call", "0x6f771060"),
        (0x6F76F258, "mov", "dword ptr [eax + 0x820], esi"),
        (0x6F76F25E, "call", "0x6f770fe0"),
        (0x6F76F263, "mov", "dword ptr [eax + 0xf0], esi"),
    ]),
    "c260": (0x6F73C260, 0x6F73C2B0, [
        (0x6F73C26A, "cmp", "edi, dword ptr [esi + 4]"),
        (0x6F73C274, "cmp", "edi, dword ptr [esi]"),
        (0x6F73C278, "mov", "ebx, dword ptr [esi + 0xc]"),
        (0x6F73C280, "call", "0x6f719cb0"),
        (0x6F73C29C, "call", "0x6f7358e0"),
        (0x6F73C2A1, "mov", "ebx, dword ptr [esi + 4]"),
    ]),
    "reset9260": (0x6F729260, 0x6F729320, [
        (0x6F7292D6, "mov", "dword ptr [edi + 0xdc], 0"),
        (0x6F7292E0, "lea", "ecx, [edi + 0xdc]"),
        (0x6F7292E6, "mov", "dword ptr [edi + 0xe0], 0"),
        (0x6F7292F0, "mov", "dword ptr [edi + 0xe4], 0"),
        (0x6F72930C, "call", "0x6f73c260"),
    ]),
    "loader334": (0x6F733490, 0x6F733520, [
        (0x6F733508, "lea", "ecx, [esi + 0xdc]"),
        (0x6F73350E, "call", "0x6f73c260"),
    ]),
    "ea80": (0x6F70EA80, 0x6F70EAD3, [
        (0x6F70EA81, "mov", "ebx, ecx"),
        (0x6F70EA86, "cmp", "dword ptr [ebx + 4], esi"),
        (0x6F70EA89, "jbe", "0x6f70eaba"),
        (0x6F70EA90, "mov", "eax, dword ptr [ebx + 8]"),
        (0x6F70EA93, "mov", "eax, dword ptr [eax + edi + 0x144]"),
        (0x6F70EA9C, "je", "0x6f70eaad"),
        (0x6F70EAA2, "push", "0x6fb7fcc8"),
        (0x6F70EAA8, "call", "0x6f1205ce"),
        (0x6F70EAAE, "add", "edi, 0x17c"),
        (0x6F70EAB4, "cmp", "esi, dword ptr [ebx + 4]"),
        (0x6F70EAB7, "jb", "0x6f70ea90"),
        (0x6F70EABA, "mov", "eax, dword ptr [ebx + 8]"),
        (0x6F70EAC7, "push", "0x6fbb3b6c"),
        (0x6F70EACD, "call", "0x6f1205ce"),
        (0x6F70EAD2, "ret", ""),
    ]),
    "b160": (0x6F72B160, 0x6F72B264, [
        (0x6F72B16C, "call", "0x6f721930"),
        (0x6F72B171, "cmp", "dword ptr [esi + 0x30c], 0"),
        (0x6F72B17E, "mov", "edx, dword ptr [esi + 0xe0]"),
        (0x6F72B18E, "mov", "eax, dword ptr [esi + 0xe4]"),
        (0x6F72B197, "test", "byte ptr [eax], 0x10"),
        (0x6F72B1AA, "push", "1"),
        (0x6F72B1AC, "lea", "ecx, [esi + 0x308]"),
        (0x6F72B1B2, "call", "0x6f73bc40"),
        (0x6F72B1B7, "mov", "cl, byte ptr [esi + 0x1d0]"),
        (0x6F72B1E0, "mov", "edx, dword ptr [esi + 0x310]"),
        (0x6F72B1E8, "call", "0x6f743420"),
        (0x6F72B206, "fstp", "dword ptr [esi + 0x31c]"),
        (0x6F72B228, "mov", "dword ptr [esi + 0x320], edx"),
        (0x6F72B25A, "call", "0x6f72b270"),
    ]),
    "bc40": (0x6F73BC40, 0x6F73BD09, [
        (0x6F73BC4B, "mov", "eax, dword ptr [esi + 4]"),
        (0x6F73BC4E, "cmp", "edi, eax"),
        (0x6F73BC52, "cmp", "edi, dword ptr [esi]"),
        (0x6F73BC56, "mov", "ebx, dword ptr [esi + 0xc]"),
        (0x6F73BC5E, "call", "0x6f719ab0"),
        (0x6F73BC7A, "call", "0x6f735030"),
        (0x6F73BC88, "imul", "ebx, ecx, 0x17c"),
        (0x6F73BC9A, "add", "ecx, 0x110"),
        (0x6F73BCA0, "call", "0x6f70e1a0"),
        (0x6F73BCB4, "mov", "dword ptr [esi + 4], edi"),
        (0x6F73BCD3, "mov", "eax, dword ptr [eax + ecx + 0x144]"),
        (0x6F73BCE2, "push", "0x6fb7fcc8"),
        (0x6F73BCFF, "mov", "dword ptr [esi + 4], edi"),
        (0x6F73BD06, "ret", "4"),
    ]),
    "5030": (0x6F735030, 0x6F735176, [
        (0x6F735087, "push", "0x10"),
        (0x6F735091, "push", "0x6fbb3b6c"),
        (0x6F735096, "mov", "dword ptr [esi], ebx"),
        (0x6F73509A, "call", "0x6f12062e"),
        (0x6F73509F, "mov", "dword ptr [esi + 8], eax"),
        (0x6F7350B3, "call", "0x6f120628"),
        (0x6F7350BB, "mov", "dword ptr [esi + 8], eax"),
        (0x6F73512C, "call", "0x6f70e0e0"),
        (0x6F735173, "ret", "4"),
    ]),
    "9ab0": (0x6F719AB0, 0x6F719AE9, [
        (0x6F719AB6, "cmp", "eax, 8"),
        (0x6F719AD9, "mov", "dword ptr [ecx + 0xc], 8"),
        (0x6F719AE0, "mov", "eax, 8"),
    ]),
    "e1a0": (0x6F70E1A0, 0x6F70E235, [
        (0x6F70E1A0, "mov", "dword ptr [ecx], 0"),
        (0x6F70E1B6, "mov", "dword ptr [ecx + 0xc], 0"),
        (0x6F70E234, "ret", ""),
    ]),
    "e40v": (0x6F713E40, 0x6F713E84, [
        (0x6F713E4C, "call", "0x6f7274a0"),
        (0x6F713E5D, "add", "eax, 0x1c"),
        (0x6F713E63, "call", "0x6f713e90"),
        (0x6F713E6C, "mov", "edx, dword ptr [esi + 0xf0]"),
        (0x6F713E72, "mov", "ecx, dword ptr [esi + 0xf4]"),
        (0x6F713E78, "add", "edx, edx"),
        (0x6F713E7A, "mov", "dword ptr [ecx + edx*8 - 0x10], edi"),
    ]),
    "e90v": (0x6F713E90, 0x6F713F9E, [
        (0x6F713EC9, "add", "edi, 0xec"),
        (0x6F713ED0, "mov", "esi, dword ptr [edi + 4]"),
        (0x6F713ED4, "cmp", "esi, dword ptr [edi]"),
        (0x6F713EE2, "call", "0x6f7199f0"),
        (0x6F713EFA, "call", "0x6f734c70"),
        (0x6F713F0A, "mov", "dword ptr [edi + 4], eax"),
        (0x6F713F0D, "add", "esi, dword ptr [edi + 8]"),
        (0x6F713F20, "mov", "dword ptr [esi + 4], ebx"),
        (0x6F713F27, "mov", "dword ptr [esi], 0"),
        (0x6F713F2F, "call", "0x6f6fe930"),
        (0x6F713F44, "mov", "dword ptr [esi + 0xc], ecx"),
        (0x6F713F47, "cmp", "dword ptr [0x6fbed448], 0"),
        (0x6F713F8D, "mov", "dword ptr [esi + 8], eax"),
        (0x6F713F90, "mov", "eax, 1"),
    ]),
    "fa0v": (0x6F713FA0, 0x6F714037, [
        (0x6F713FA5, "mov", "esi, dword ptr [ecx + 0xf0]"),
        (0x6F713FAC, "lea", "edi, [ecx + 0xec]"),
        (0x6F713FC1, "call", "0x6f7199f0"),
        (0x6F713FD9, "call", "0x6f734c70"),
        (0x6F713FE9, "mov", "dword ptr [edi + 4], eax"),
        (0x6F714001, "call", "0x6f703b80"),
        (0x6F714008, "call", "0x6f04f200"),
        (0x6F714014, "mov", "dword ptr [esi + 4], eax"),
        (0x6F71401A, "call", "0x6f703460"),
        (0x6F714022, "mov", "dword ptr [esi + 8], eax"),
        (0x6F714025, "mov", "dword ptr [esi], 0"),
        (0x6F71402B, "mov", "dword ptr [esi + 0xc], 0"),
    ]),
    "c70v": (0x6F734C70, 0x6F734D0F, [
        (0x6F734C82, "push", "0x6fbb3a50"),
        (0x6F734C87, "shl", "esi, 4"),
        (0x6F734C92, "mov", "dword ptr [edi], eax"),
        (0x6F734C94, "call", "0x6f12062e"),
        (0x6F734C99, "mov", "dword ptr [edi + 8], eax"),
        (0x6F734CA9, "call", "0x6f120628"),
        (0x6F734CAE, "mov", "dword ptr [edi + 8], eax"),
    ]),
    "9f0v": (0x6F7199F0, 0x6F719A29, [
        (0x6F7199F6, "cmp", "eax, 0x10"),
        (0x6F719A19, "mov", "dword ptr [ecx + 0xc], 0x10"),
        (0x6F719A20, "mov", "eax, 0x10"),
    ]),
    "d3d0": (0x6F71D3D0, 0x6F71D449, [
        (0x6F71D3D6, "cmp", "dword ptr [esi + 0xf0], ebx"),
        (0x6F71D3E1, "mov", "eax, dword ptr [esi + 0xf4]"),
        (0x6F71D3E7, "mov", "ecx, dword ptr [edi + eax + 4]"),
        (0x6F71D3EF, "call", "0x6f04f1a0"),
        (0x6F71D41D, "push", "0x6fbb3a50"),
        (0x6F71D423, "call", "0x6f1205ce"),
        (0x6F71D428, "mov", "dword ptr [esi + 0xec], 0"),
        (0x6F71D432, "mov", "dword ptr [esi + 0xf0], 0"),
        (0x6F71D43C, "mov", "dword ptr [esi + 0xf4], 0"),
    ]),
    "2f10": (0x6F722F10, 0x6F722F77, [
        (0x6F722F27, "mov", "edi, dword ptr [ebx + 0xf0]"),
        (0x6F722F36, "mov", "ecx, dword ptr [ebx + 0xf4]"),
        (0x6F722F40, "cmp", "dword ptr [ecx], edx"),
        (0x6F722F45, "add", "ecx, 0x10"),
        (0x6F722F5E, "call", "0x6f713e40"),
        (0x6F722F67, "mov", "esi, dword ptr [ebx + 0xf0]"),
    ]),
    "f0c0": (0x6F70F0C0, 0x6F70F0D7, [
        (0x6F70F0C0, "mov", "eax, dword ptr [ecx + 8]"),
        (0x6F70F0CB, "push", "0x6fbb3a50"),
        (0x6F70F0D1, "call", "0x6f1205ce"),
    ]),
}


# ---------------------------------------------------------------- S0 身份
def s0_identity():
    check("s0:game-sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    check("s0:war3exe-sha", sha256_file(WAR3_EXE) == WAR3_EXE_SHA, WAR3_EXE_SHA[:16])
    check("s0:storm-sha", sha256_file(STORM) == STORM_SHA, STORM_SHA[:16])
    w("S0 身份：Game.dll sha256=%s／War3.exe %s…5e0f2／Storm.dll %s…e63eb（三哈希门全过）。"
      % (DIGEST, WAR3_EXE_SHA[:16], STORM_SHA[:16]))
    w("S0b 对齐窗扫描基建：.text [%08x,%08x)；函数入口锚点＝CC 填充后 16 对齐入口 ∪ 全 .text E8/E9 "
      "rel32 目标＝%d 个；每处 4 字节 LE 出现先做字节级候选解码（disp32／imm32 恰落该 4 字节），"
      "再自最近 <=12 锚点线性解码投票定指令边界——对齐票数>=1 计入确认站，零票候选单列排除。" % (TEXT_LO, TEXT_HI, len(ANCH)))
    w("")


# ---------------------------------------------------------------- S1 EA80 全形
def s1_ea80():
    body_check("EA80", *BODY["EA80"], title="S1 FUN_6f70ea80 WaterLevelInfo 数组容器释放体")
    pins(*PINS["ea80"], title="FUN_6f70ea80 关键站")
    w("  定谳：**FUN_6f70ea80＝WaterLevelInfo 数组容器的释放方法**（thiscall·this＝容器基＝terrain+0x308；"
      "容器布局 16B＝{+0 容量／+4 计数／+8 基指针／+0xc 增长粒度}）：mov ebx,ecx（this）→cmp [ebx+4],esi(0)"
      "／jbe 跳过→逐层 mov eax,[ebx+8]→mov eax,[eax+edi+0x144]（层记录 +0x144＝HTEXTURE 句柄表指针）"
      "非空→push 0／push -2／push 0x6fb7fcc8／push eax／call 0x6f1205ce（typed-free）→add edi,0x17c／"
      "cmp esi,[ebx+4]／jb→尾段 mov eax,[ebx+8]→test→非空 push 0／push -2／push 0x6fbb3b6c／push eax／"
      "call 0x6f1205ce→ret。**本体内 [this+0]（＝terrain+0x308）零访问、三域零清零**（清零由调用方 "
      "FUN_6f721930 尾组承担＝增补 AUDIO-EV19④ join）。")
    w("")


# ---------------------------------------------------------------- S2 调用站／静态引用
def s2_callers():
    w("S2 调用站／静态引用普查（E8／E9 rel32 字节扫描＋站址解码复核；全镜像 dword 等值槽）：")
    for name in ("EA80", "BC40", "5030", "9AB0", "E1A0", "B160", "1930", "F100", "E40V", "E90V", "FA0V",
                 "C70V", "9F0V", "D3D0", "2F10", "D020", "3230", "C260", "DEAD_7383B0", "DEAD_7382C0",
                 "DEAD_70E350", "DEAD_731D50", "DEAD_7117A0", "DEAD_71D200", "DEAD_71D220",
                 "DEAD_71C780", "DEAD_7328C0"):
        target, e8, e9 = CALLERS[name]
        g8, g9 = calls_to(target)
        check("callers:%s:e8" % name, g8 == e8, str([hex(x) for x in g8]))
        check("callers:%s:e9" % name, g9 == e9, str([hex(x) for x in g9]))
        w("  FUN_%08x：E8 恰 %d 站 %s｜E9 恰 %d 站 %s" % (
            target, len(g8), "{%s}" % ",".join("%08x" % x for x in g8) if g8 else "∅",
            len(g9), "{%s}" % ",".join("%08x" % x for x in g9) if g9 else "∅"))
    bad = {}
    for t in NO_DWORD_REFS:
        r = dword_refs(t)
        if r:
            bad[t] = r
    check("dword-refs:all-zero", not bad, str([(hex(k), len(v)) for k, v in bad.items()]))
    w("  全镜像 dword 等值槽：%d 体全零（%s）＝**无静态虚表入口**（负结论两通道＝E8/E9 普查＋dword 引用"
      "普查同时成立）。" % (len(NO_DWORD_REFS), "／".join("%08x" % t for t in NO_DWORD_REFS[:8]) + "…"))
    g8, g9 = calls_to(GETTER)
    check("callers:GETTER:e8-count", len(g8) == 162, str(len(g8)))
    check("callers:GETTER:e9", g9 == [], str(g9))
    w("  地形单例 getter FUN_6f771060：E8 恰 162 站／E9 恰 0（S12 带外消元用）。")
    w("")
    w("  定谳：FUN_6f70ea80 E8 恰 4＝{0x6f70fdc7∈地形大析构体（lea ecx,[esi+0x308] 站 0x6f70fdc1）／"
      "0x6f7117a6∈FUN_6f7117a0（带 delete this 的 scalar deleting destructor·标签 0x6f950b70=\"delete\"·"
      "零调用站）／0x6f71d223∈FUN_6f71d220（释放＋三域清零包装·零调用站）／0x6f7219b5∈FUN_6f721930}；"
      "E9 恰 1＝0x6f70f100（16B 对齐纯 jmp thunk）←E9 {0x6f932122∈ctor EH funclet 目录 A、"
      "0x6f9324da∈目录 B}（mov ecx,[ebp-0x14]／add ecx,0x308／jmp 0x6f70f100）。")
    w("")


# ---------------------------------------------------------------- S3 标签串
def s3_tags():
    w("S3 类型标签串定名（typed-free／重分配实参·.data 静态串对象直读）：")
    for a, s in sorted(TAGS.items()):
        got = img.cstr(a)
        check("tag:%08x" % a, got == s, repr(got))
        w("  [0x%08x]＝%s" % (a, got))
    w("  定谳：层表基＝**WaterLevelInfo[]**（步长 0x17c·E-0300 band2 ③「layertableload」同表 join）／"
      "逐层 +0x144＝**HTEXTURE* 句柄表**（.PAUHTEXTURE__@@）／变体表基＝**TerrainTexture[]**（步长 "
      "0x10·S11）／同模板另两实例化基＝TerrainWaterModel[]（步长 0x50·FUN_6f70e920）与 WEGeoset[]"
      "（步长 0x4c·FUN_6f70e9e0）＝三释放体同模板形 {+4 计数／+8 基}。")
    w("")


# ---------------------------------------------------------------- S4 ctor 零值带
def s4_ctor():
    cnt = len(body_lines(0x6F70BE00, 0x6F70C380))
    check("ctor:count", cnt == 172, str(cnt))
    w("S4 ctor FUN_6f70be00 两容器零值带：")
    pins(*PINS["ctor"], title="ctor FUN_6f70be00 零值带（[0x6f70be00,0x6f70c380) 自入口线性 172 条）")
    pins(*PINS["c260"], title="S4b 角记录容器 SetCount FUN_6f73c260 关键站")
    pins(*PINS["reset9260"], title="S4b FUN_6f729260 地形复位带取址段")
    pins(*PINS["loader334"], title="S4b w3e 装载体 FUN_6f733490 取址段")
    w("  S4b 定谳：角记录容器 {+0xdc 容量／+0xe0 计数／+0xe4 基／+0xe8 增长粒度}＝**TerrainVertex[]**"
      "（释放标签 0x6fbb3a34）——SetCount FUN_6f73c260（thiscall(this=terrain+0xdc)·站 0x6f73c274 "
      "cmp edi,[esi] 容量／0x6f73c278 mov ebx,[esi+0xc] 粒度→默认粒度 FUN_6f719cb0／Reserve FUN_6f7358e0）"
      "调用站 {0x6f72930c∈FUN_6f729260 地形复位带〔lea ecx,[edi+0xdc]〕／0x6f73350e∈FUN_6f733490 w3e "
      "装载体〔lea ecx,[esi+0xdc]〕／0x6f738f72}＝增补 AUDIO-EV19⑤「+0xe8 步进单位」读法精化为增长粒度域；"
      "三容器同模板（角记录 +0xdc／变体 +0xec／层表 +0x308）。")
    w("  定谳：ctor 内联零初始化**两容器**——变体容器四域 +0xec/+0xf0/+0xf4/+0xf8（站 0x6f70bf62/6c/76/80；"
      "前接角记录容器四域 +0xdc/+0xe0/+0xe4/+0xe8 站 0x6f70bf3a/44/4e/58＝增补 AUDIO-EV19⑤ join 且 "
      "+0xe8＝该容器增长粒度域精化）＋层容器四域 +0x308/+0x30c/+0x310/+0x314（站 0x6f70c347/51/5b/65；"
      "前接 +0x2fc 站 0x6f70c33d、后接 +0x320 站 0x6f70c36f）。**+0xf0＝TerrainTexture 数组计数域"
      "（非「变体 nibble 上限」的独立字段——增补 AUDIO-EV19⑤ 读法精化：e560 站 0x6f72e5ac 的界即"
      "已注册地形纹理条目计数）**。")
    w("")


# ---------------------------------------------------------------- S5 B160
def s5_b160():
    body_check("B160", *BODY["B160"], title="S5 FUN_6f72b160 水层初始化/重置体")
    pins(*PINS["b160"], title="FUN_6f72b160 关键站")
    for key in ("b160call_c784", "b160call_3e8a", "b160call_95d6", "b160call_ef35", "b160call_28c5"):
        pins(*PINS[key], title="FUN_6f72b160 调用站 " + key.split("_")[1])
    w("  定谳：thiscall(terrain)＋栈参 flag ret 4——flag≠0→call FUN_6f721930（释放层表，站 0x6f72b16c）；"
      "cmp [esi+0x30c],0／ja 0x6f72b25f（已建→返回，站 0x6f72b171）；角记录扫描 [esi+0xe0] 计数×"
      "[esi+0xe4] 基·步长 0x1c·test byte [eax],0x10（rec+0xc 位 0x10）全无→返回；命中→**push 1／"
      "lea ecx,[esi+0x308]／call FUN_6f73bc40（站 0x6f72b1aa/ac/b2＝SetCount(1)＝层表构建入口）**→"
      "mov cl,[esi+0x1d0]（terrain+0x1d0 字节）经 FUN_6f743ec0 取记录→FUN_6f727df0 查验（空→"
      "FUN_6f743ec0(edx=1,cl=0x4c) 回退）→mov edx,[esi+0x310]＋ecx=记录→FUN_6f743420（WaterLevelInfo "
      "记录初始化）→FUN_6f701dd0 x87 出口→fstp [esi+0x31c]→[类型记录+0x124]→+0x320／[+0x180]→+0x734／"
      "[+0x13c]→+0x738→fstp +0x730→call FUN_6f72b270（层 0 首 dword 消费体＝水面呈现参数域）。"
      "五调用站实参＝flag 0：0x6f71c784∈FUN_6f71c780（包装·零调用站）／0x6f723e8a∈FUN_6f723d50；"
      "flag 1：0x6f7295d6∈FUN_6f729260（地形复位带·前写 [edi+0x1d0] 并调 FUN_6f729920）／"
      "0x6f72ef35∈FUN_6f72ee70（装载级联全编排·E-0300 域）／0x6f7328c5∈FUN_6f7328c0（包装·零调用站）。")
    w("")


# ---------------------------------------------------------------- S6 SetCount
def s6_setcount():
    body_check("BC40", *BODY["BC40"], title="S6 FUN_6f73bc40 WaterLevelInfo 容器 SetCount(n)")
    pins(*PINS["bc40"], title="FUN_6f73bc40 关键站")
    w("  定谳：thiscall(容器)＋栈参 n ret 4——mov eax,[esi+4]（旧计数）／cmp edi,eax／jbe 收缩支；"
      "增长支：**cmp edi,[esi]（n vs 容量＝+0x308 的活码唯一读站，站 0x6f73bc52；另死码 FUN_6f7383bd）**／jbe 免重分配→"
      "（不足）mov ebx,[esi+0xc]（粒度）／零→push edi／call FUN_6f719ab0→向上取整（div·余数非零→"
      "n+粒度−余）→push ecx／call FUN_6f735030（Reserve）→新元素构造 [旧计数,n)：imul ebx,ecx,0x17c／"
      "mov ecx,[esi+8]／add ecx,ebx／add ecx,0x110／call FUN_6f70e1a0→**mov [esi+4],edi（站 0x6f73bcb4＝"
      "+0x30c 计数写站）**；收缩支：imul ecx,edi,0x17c→逐元素 [base+idx·0x17c+0x144] 非空→typed-free"
      "（标签 HTEXTURE 句柄表）→mov [esi+4],edi（站 0x6f73bcff）。唯一调用站 0x6f72b1b2（实参恒 1）＝"
      "**+0x30c 静态取值域 {0,1}**。")
    w("")


# ---------------------------------------------------------------- S7 Reserve 等
def s7_reserve():
    body_check("5030", *BODY["5030"], title="S7 FUN_6f735030 WaterLevelInfo 容器 Reserve(newCap)")
    pins(*PINS["5030"], title="FUN_6f735030 关键站")
    body_check("9AB0", *BODY["9AB0"], title="S7b FUN_6f719ab0 默认增长粒度")
    pins(*PINS["9ab0"], title="FUN_6f719ab0 关键站")
    body_check("E1A0", *BODY["E1A0"], title="S7c FUN_6f70e1a0 WaterLevelInfo+0x110 子对象零构造")
    pins(*PINS["e1a0"], title="FUN_6f70e1a0 关键站")
    w("  定谳：Reserve thiscall(容器)＋栈参 newCap——newCap<计数→先释放 [newCap,计数) 的 +0x144 表；"
      "push 0x10／push -2／push 0x6fbb3b6c／**mov [esi],ebx（站 0x6f735096＝+0x308 容量非零写站·全引擎"
      "唯一）**／imul edi,ebx,0x17c（字节数）／push edi／push ecx(旧基)／call 0x6f12062e（重分配）→"
      "**mov [esi+8],eax（站 0x6f73509f＝+0x310 基写站）**；失败支→call 0x6f120628（新分配）→"
      "mov [esi+8],eax（站 0x6f7350bb）→搬移旧元素（rep movsd 0x41 dword＋+0x108/+0x10c 直拷＋"
      "FUN_6f70e0e0 子对象搬移＋释放旧元素 +0x144 表）→释放旧基。调用站 {0x6f73bc7a∈SetCount／"
      "0x6f7383e9∈FUN_6f7383b0（ReserveMore·零调用站）}。默认粒度 FUN_6f719ab0：n<8→≤n 的最大 2 幂"
      "（(n−1)&n 迭代清最低置位）下限 1；n≥8→mov [ecx+0xc],8（站 0x6f719ad9＝+0x314 粒度回写）返 8；"
      "n=1→粒度 1→Reserve(1)→容量 1。FUN_6f70e1a0＝WaterLevelInfo+0x110 子对象零构造（+0..+0x38／"
      "+0x4c..+0x60 共 20 dword 清零）。")
    w("")


# ---------------------------------------------------------------- S8 闭包
def s8_closure():
    w("S8 容器方法闭包（由 S2 普查合成·直调面闭合＋零静态引用＝无虚分派）：")
    w("  层容器（terrain+0x308）可达方法全闭：ctor 内联（S4）／SetCount FUN_6f73bc40←FUN_6f72b160 唯一／"
      "Reserve FUN_6f735030←SetCount（活）＋FUN_6f7383b0（死）／默认粒度 FUN_6f719ab0←SetCount（活）＋"
      "FUN_6f7383b0（死）／子对象零构造 FUN_6f70e1a0←SetCount（活）＋FUN_6f70e350（死）／释放 "
      "FUN_6f70ea80←FUN_6f721930·地形大析构·thunk 0x6f70f100←EH funclet（活）＋FUN_6f7117a0·"
      "FUN_6f71d220（死）。")
    w("  零调用站死码清单（E8／E9／dword 三通道全空）：FUN_6f7383b0（层容器 ReserveMore）／"
      "FUN_6f70e350（WaterLevelInfo 构造包装）／FUN_6f731d50（TerrainTexture 容器 "
      "Add→槽）／FUN_6f7382c0（TerrainTexture 容器 ReserveMore）／FUN_6f7117a0（层容器 deleting "
      "destructor）／FUN_6f71d200·FUN_6f71d220（释放＋清零包装对）／FUN_6f71c780·FUN_6f7328c0"
      "（FUN_6f72b160 两包装）。")
    w("  **+0x308 域定谳＝容量（已分配 WaterLevelInfo 槽数）**：写＝ctor 零值 0x6f70c347／Reserve "
      "0x6f735096／释放零值 0x6f7219bb；读＝SetCount 0x6f73bc52 唯一（另死码 FUN_6f7383bd）；取址＝"
      "lea 0x6f70fdc1／0x6f7219af／0x6f72b1ac＋EH funclet add 0x6f93211c／0x6f9324d4；生命周期取值 "
      "0→1（Reserve(1)）→0（释放）。与 +0x30c（计数＝SetCount 置 1／释放清 0）＋0x310（基＝Reserve "
      "分配／释放清 0）同属 16B 容器四域，容量仅供 SetCount 的重分配判定、活码内无第二读者（死码 FUN_6f7383bd 除外）。")
    w("")


# ---------------------------------------------------------------- S9 funclet 目录
def s9_funclets():
    w("S9 地形析构体／释放体／thunk／ctor EH funclet 目录钉表：")
    for key, title in (("dtor6f721020", "地形析构体 FUN_6f721020"), ("bigdtor", "地形大析构体（含 0x6f70fdc7）"),
                       ("1930", "层表释放体 FUN_6f721930"), ("thunk_e920", "jmp thunk→FUN_6f70e920"),
                       ("thunk_e9e0", "jmp thunk→FUN_6f70e9e0"), ("thunk_ea80", "jmp thunk→FUN_6f70ea80"),
                       ("funcletA", "ctor EH funclet 目录 A（函数 0x6f931fa0）"),
                       ("funcletB", "ctor EH funclet 目录 B（函数 0x6f932360）"),
                       ("f0c0", "TerrainTexture 基-only 释放 FUN_6f70f0c0")):
        pins(*PINS[key], title=title)
    body_check("F0C0", *BODY["F0C0"], title="S9 FUN_6f70f0c0 TerrainTexture 数组基-only 释放体")
    w("  定谳：地形析构体 FUN_6f721020 内 call FUN_6f721930（0x6f72109c·层表释放）→call FUN_6f721300→"
      "TerrainModel 数组循环（[esi+0x100] 计数×[esi+0x104] 基·步长 0x94·FUN_6f721680）→call "
      "FUN_6f71d3d0（0x6f7210d5·变体表释放）；地形大析构体 lea ecx,[esi+0x308]／call FUN_6f70ea80"
      "（0x6f70fdc1/c7）→lea ecx,[esi+0x2d4]（0x6f70fdcc）；ctor EH funclet 目录＝逐成员 11 字节项"
      "mov ecx,[ebp-0x14]／add ecx,K／jmp 释放体——**+0x308→jmp 0x6f70f100（→FUN_6f70ea80）两目录各一"
      "（0x6f93211c/0x6f9324d4）＋0xec→jmp 0x6f70f0c0（基-only 释放·0x6f931fe0/0x6f9323a0）**＝imm32 "
      "add 形的容器取址通道（disp32 lea 形之外的唯一补集）。")
    w("")


# ---------------------------------------------------------------- S10 层容器普查
def exp_check(key, recs):
    rows = [x if isinstance(x, str) else row(x) for x in recs]
    cnt, dig = canon(rows)
    ec, ed = EXP[key]
    check("census:%s" % key, (cnt, dig) == (ec, ed), "%d %s" % (cnt, dig))
    return cnt


def s10_layer():
    w("S10 层容器三域 0x308／0x30c／0x310 全 .text 对齐窗普查（disp32＋imm32 两形；对齐票数>=1 为确认站，"
      "零票字节级候选单列排除）：")
    res = {}
    for val in (0x308, 0x30C, 0x310):
        allr = scan_value(val)
        res[val] = conf(allr)
        uz = unconf(allr)
        k = "0x%x" % val
        tot = exp_check("LAYER_TOTAL:" + k, res[val])
        exp_check("LAYER_UNCONF:" + k, uz)
        band = [r for r in res[val] if BAND[0] <= r[0] < BAND[1]]
        exp_check("LAYER_BAND_ALL:" + k, band)
        bw = [r for r in band if r[4] == "W"]
        exp_check("LAYER_BAND_W:" + k, bw)
        imm = [r for r in res[val] if r[3] == "imm"]
        exp_check("LAYER_IMM_ALL:" + k, imm)
        nd = sum(1 for r in res[val] if r[3] == "disp")
        w("  0x%x：全 .text 确认 %d 站（disp %d＋imm %d）｜零票候选 %d｜地形带 [%08x,%08x) 内 %d 站（W %d）。"
          % (val, tot, nd, len(imm), len(uz), BAND[0], BAND[1], len(band), len(bw)))
        for r in uz:
            w("    零票候选（排除）｜%08x｜f=%08x｜%s" % (r[0], r[7] or 0, r[2]))
    w("  地形带内逐站（值｜站址｜形｜类｜宿主函数锚｜指令）：")
    for val in (0x308, 0x30C, 0x310):
        for r in res[val]:
            if BAND[0] <= r[0] < BAND[1]:
                w("    0x%x｜%08x｜%s｜%-4s｜f=%08x｜%s" % (val, r[0], r[3], r[4], r[7] or 0, r[2]))
    imm308 = [r for r in res[0x308] if r[3] == "imm"]
    adds = [r for r in imm308 if r[2].startswith("add")]
    exp_check("LAYER_ADD_IMM_ALL:0x308", adds)
    w("  0x308 imm 形全 .text 逐站：")
    for r in imm308:
        w("    %08x｜f=%08x｜%s" % (r[0], r[7] or 0, r[2]))
    lea_oob = [r for r in res[0x308] if r[2].startswith("lea") and not (BAND[0] <= r[0] < BAND[1])]
    exp_check("LAYER_LEA_OOB:0x308", lea_oob)
    w("  0x308 lea 形带外 %d 站（逐站紧随调用目标均属他类方法族·与层容器方法闭包零交集）：" % len(lea_oob))
    w("    " + "／".join("%08x(f=%08x)" % (r[0], r[7] or 0) for r in lea_oob))
    w("  定谳：地形带内三域**直形写站全为零值写**（ctor 0x6f70c347/51/5b＋释放体 0x6f7219bb/c5/cf）；"
      "+0x308 直形读站零（仅取址 lea 0x6f70fdc1／0x6f7219af／0x6f72b1ac）；+0x30c／+0x310 其余全为读站"
      "（e430／df50／FUN_6f72b160／FUN_6f72b270／FUN_6f72b370／FUN_6f72fd50／E-0300 在档 6f715110／"
      "6f723d50／6f71c400／6f737960 等）。**非零写站全部落容器方法形**（this=terrain+0x308 的 "
      "[esi]／[esi+4]／[esi+8]）＝S6/S7：0x6f73bcb4·0x6f73bcff（计数）／0x6f735096（容量）／"
      "0x6f73509f·0x6f7350bb（基）。imm 形地形相关仅 EH funclet 两站 0x6f93211c／0x6f9324d4"
      "（add ecx,0x308→jmp 0x6f70f100），其余 imm 站＝他类 add ecx 4 站／sub esp 帧尺寸 4 站／cmp 1 站；"
      "相邻偏移 0x2f8／0x300／0x304／0x314／0x318 带内扫描无偏置基址形（0x2fc 的 add ecx 站 "
      "0x6f7261e8 系作实参压栈非基址）。")
    w("")


# ---------------------------------------------------------------- S11 变体容器写方族
def s11_variant():
    w("S11 变体容器（TerrainTexture 数组 @terrain+0xec）写方族——布局 {容量@+0xec／计数@+0xf0／"
      "基@+0xf4／粒度@+0xf8}·条目 16B {+0 fourCC／+4 对象句柄／+8 值／+0xc 旗}：")
    body_check("E40V", *BODY["E40V"], title="S11a FUN_6f713e40 地形纹理注册体 RegisterTerrainTexture(fourCC)")
    pins(*PINS["e40v"], title="FUN_6f713e40 关键站")
    body_check("E90V", *BODY["E90V"], title="S11b FUN_6f713e90 按对象追加变体条目")
    pins(*PINS["e90v"], title="FUN_6f713e90 关键站")
    body_check("FA0V", *BODY["FA0V"], title="S11c FUN_6f713fa0 追加缺省变体条目")
    pins(*PINS["fa0v"], title="FUN_6f713fa0 关键站")
    body_check("C70V", *BODY["C70V"], title="S11d FUN_6f734c70 TerrainTexture 容器 Reserve(newCap)")
    pins(*PINS["c70v"], title="FUN_6f734c70 关键站")
    body_check("9F0V", *BODY["9F0V"], title="S11e FUN_6f7199f0 默认增长粒度（16B 实例化）")
    pins(*PINS["9f0v"], title="FUN_6f7199f0 关键站")
    body_check("D3D0", *BODY["D3D0"], title="S11f FUN_6f71d3d0 变体表释放体")
    pins(*PINS["d3d0"], title="FUN_6f71d3d0 关键站")
    body_check("2F10", *BODY["2F10"], title="S11g FUN_6f722f10 按 fourCC 查找或注册（返回变体下标）")
    pins(*PINS["2f10"], title="FUN_6f722f10 关键站")
    for key, title in (("d020", "FUN_6f73d020 整表替换"), ("3230", "FUN_6f733230 装载链注册段")):
        pins(*PINS[key], title=title)
    w("  定谳（写站谱）：")
    w("    ① FUN_6f713e40（thiscall(terrain)·栈参 fourCC ret 4）：call FUN_6f7274a0（AGILE_TYPE_DATA "
      "查记录·miss→ret 0）→push 0／add eax,0x1c／push eax／push edi(fourCC)／call FUN_6f713e90→成功→"
      "mov edx,[esi+0xf0]／mov ecx,[esi+0xf4]／add edx,edx／**mov [ecx+edx*8-0x10],edi（站 0x6f713e7a＝"
      "条目[count−1].+0 fourCC 回写＝增补 AUDIO-EV19②「条目首 dword＝fourCC」的写方）**。调用站 3＝"
      "0x6f722f5e∈FUN_6f722f10／0x6f733395∈FUN_6f733230／0x6f73d1b8∈FUN_6f73d020。")
    w("    ② FUN_6f713e90：add edi,0xec（站 0x6f713ec9 取容器址）→mov esi,[edi+4]／inc esi／cmp esi,[edi]"
      "→不足→粒度 FUN_6f7199f0／取整／Reserve FUN_6f734c70（站 0x6f713efa）→mov eax,[edi+4]／shl esi,4／"
      "lea eax,[eax+1]／**mov [edi+4],eax（站 0x6f713f0a＝+0xf0 计数写站）**→add esi,[edi+8]→条目填充 "
      "{+4=对象 ebx／+0=0／ecx=ebx→FUN_6f6fe930(&arg1,&out)／+0xc=(arg1>out)／+8=arg1 或 [0x6fbed448]≠0 "
      "调试支色值}→ret 1。调用站唯一 0x6f713e63∈FUN_6f713e40。")
    w("    ③ FUN_6f713fa0（缺省项·无栈参）：mov esi,[ecx+0xf0]／lea edi,[ecx+0xec]（站 0x6f713fac）→"
      "同形增长→**mov [edi+4],eax（站 0x6f713fe9＝+0xf0 计数写站第二处）**→条目 {+4="
      "FUN_6f04f200(FUN_6f703b80(2))／+8=FUN_6f703460(edx=3,栈参 2) 结果／+0=0／+0xc=0}。调用站唯一 "
      "0x6f733309∈FUN_6f733230（装载链：call FUN_6f7274a0（0x6f7332e5）后类型查无→加缺省项＋"
      "WESTRING_WARNING_INVALIDTEXTUREID 告警）。")
    w("    ④ FUN_6f734c70（Reserve·thiscall(容器)·栈参 newCap）：push 0x10／push -2／push "
      "0x6fbb3a50／shl esi,4／mov ebx,[edi+8]／push ebx／**mov [edi],eax（站 0x6f734c92＝+0xec 容量写站）**"
      "／call 0x6f12062e→**mov [edi+8],eax（站 0x6f734c99·回退支 0x6f734cae＝+0xf4 基写站）**→回退支"
      "搬移 16B 条目→释放旧基。调用站 {0x6f713efa／0x6f713fd9（活）／0x6f731d7e∈FUN_6f731d50（Add→槽·"
      "零调用站）／0x6f7382f9∈FUN_6f7382c0（ReserveMore·零调用站）}。")
    w("    ⑤ FUN_6f7199f0：n<0x10→≤n 的最大 2 幂（下限 1）；n≥0x10→mov [ecx+0xc],0x10（站 0x6f719a19＝"
      "+0xf8 粒度回写）返 0x10。")
    w("    ⑥ FUN_6f71d3d0（释放·thiscall(terrain)）：cmp [esi+0xf0],ebx 逐条目 [base+idx·0x10+4] 非空→"
      "FUN_6f04f1a0（句柄释放）→基非空→typed-free（标签 TerrainTexture）→mov [esi+0xec],0／"
      "mov [esi+0xf0],0／mov [esi+0xf4],0（站 0x6f71d428/32/3c）。调用站 {0x6f7210d5∈FUN_6f721020 "
      "地形析构体／0x6f73d199∈FUN_6f73d020}。")
    w("    ⑦ 注册入口三族：FUN_6f722f10（fourCC=0→−1；线性查 cmp [ecx],edx 步长 0x10 命中→下标；未命中"
      "且允许→call FUN_6f713e40（0x6f722f5e）→成功→计数−1；调用站 {0x6f71bc85／0x6f71c101／"
      "0x6f741ae8}）／FUN_6f733230（w3e 装载链·调用站唯一 0x6f72eee0∈FUN_6f72ee70）／FUN_6f73d020"
      "（整表替换：call FUN_6f71d3d0（0x6f73d199）→循环 push [eax+esi*4]（[list+8] 基×[list+4] 计数 "
      "dword 表）→call FUN_6f713e40（0x6f73d1b8）；调用站 {0x6f72f6b1／0x6f736199／0x6f73e3f9}）。")
    w("")


# ---------------------------------------------------------------- S12 变体容器普查
def s12_variant_census():
    w("S12 变体容器四域 0xec／0xf0／0xf4／0xf8 全 .text 对齐窗普查（地形带＝带内；带外按「所在函数含 "
      "getter FUN_6f771060 调用」判地形感知）：")
    g8, g9 = calls_to(GETTER)
    gfuncs = sorted({func_of(s) for s in set(g8) | set(g9)})
    exp_check("GETTER_AWARE_FUNCS", ["%08x" % f for f in gfuncs])
    w("  地形感知函数 %d 个（getter 调用站 162 处的宿主锚）。" % len(gfuncs))
    res = {}
    gf = set(gfuncs)
    for val in (0xEC, 0xF0, 0xF4, 0xF8):
        allr = scan_value(val)
        res[val] = conf(allr)
        uz = unconf(allr)
        k = "0x%x" % val
        tot = exp_check("VAR_TOTAL:" + k, res[val])
        exp_check("VAR_UNCONF:" + k, uz)
        bz = [r for r in uz if BAND[0] <= r[0] < BAND[1]]
        exp_check("VAR_BAND_UNCONF:" + k, bz)
        wra = [r for r in res[val] if r[3] == "disp" and r[4] in ("W", "RMW", "addr")]
        band = [r for r in wra if BAND[0] <= r[0] < BAND[1]]
        exp_check("VAR_BAND_WRA:" + k, band)
        exp_check("VAR_BAND_W:" + k, [r for r in band if r[4] == "W"])
        aware = [r for r in wra if not (BAND[0] <= r[0] < BAND[1]) and r[7] in gf]
        exp_check("VAR_AWARE_OOB_WRA:" + k, aware)
        other = len(wra) - len(band) - len(aware)
        w("  0x%x：全 .text 确认 %d 站｜零票候选 %d（带内 %d）｜W/RMW/addr 共 %d＝带内 %d＋带外地形感知 %d＋"
          "带外非地形感知 %d。" % (val, tot, len(uz), len(bz), len(wra), len(band), len(aware), other))
        for r in band:
            w("    带内 ｜%08x｜%-4s｜f=%08x｜%s" % (r[0], r[4], r[7] or 0, r[2]))
        for r in aware:
            w("    带外地形感知｜%08x｜%-4s｜f=%08x｜%s" % (r[0], r[4], r[7] or 0, r[2]))
        for r in bz:
            w("    带内零票候选（排除）｜%08x｜f=%08x｜%s" % (r[0], r[7] or 0, r[2]))
    af = [r for r in res[0xEC] if r[2].startswith("lea") or (r[3] == "imm" and r[2].startswith("add"))]
    exp_check("VAR_ADDRFORM_0xEC_ALL", af)
    exp_check("VAR_BAND_ADDRFORM_0xEC", [r for r in af if BAND[0] <= r[0] < BAND[1]])
    exp_check("VAR_FUNCLET_ADDRFORM_0xEC", [r for r in af if 0x6F931FA0 <= r[0] < 0x6F932600])
    pins(*PINS["elim_76f250"], title="带外唯一疑似站消元 FUN_6f76f250")
    for st in (0x6F74A82F, 0x6F74A902, 0x6F74AAD1, 0x6F74AB29, 0x6F74A912, 0x6F74E979, 0x6F74EAEC):
        check("othercls:%08x:not-getter-aware" % st, func_of(st) not in gf, "%08x" % (func_of(st) or 0))
    w("  0x6f74a／0x6f74e 带同布局他类 7 站（0x6f74a82f／0x6f74a902／0x6f74aad1／0x6f74ab29／0x6f74a912／"
      "0x6f74e979／0x6f74eaec）：宿主函数均不含 getter 调用（显式断言 7 条）。")
    w("  容器取址形（lea／add 0xec）全 .text %d 站；地形相关恰 4＝add edi,0xec 0x6f713ec9（FUN_6f713e90）"
      "／lea edi,[ecx+0xec] 0x6f713fac（FUN_6f713fa0）／EH funclet add ecx,0xec 0x6f931fe0／0x6f9323a0；"
      "余 %d 站属他类同偏移域。" % (len(af), len(af) - 4))
    w("  定谳：①直形通道——地形带内属单例的 W 站全为零值写：ctor {0x6f70bf62（+0xec）／0x6f70bf6c（+0xf0）"
      "／+0x6f70bf76（+0xf4）／0x6f70bf80（+0xf8）}＋释放体 {0x6f71d428／0x6f71d432／0x6f71d43c}；"
      "带内其余 W 站＝0x6f74a／0x6f74e 带同 16B 容器布局他类 7 站（宿主函数均不含 getter 调用＝显式断言）；"
      "带内零票候选 5 处（sar ×3／fdivr ×2·全在 0xf0 值）＝非指令边界排除；"
      "带外地形感知 W 站唯一 0x6f76f263∈FUN_6f76f250 经核＝"
      "eax 系第二 getter FUN_6f770fe0 的返回值（另件单例·非 terrain）＝消元。②容器方法形通道——"
      "取址站闭合到 FUN_6f713e90／FUN_6f713fa0 两活体＋Reserve FUN_6f734c70（S11④）。**两通道一致＝"
      "+0xf0／+0xf4 非零写方集合闭合**：计数 0x6f713f0a／0x6f713fe9；基 0x6f734c99／0x6f734cae；"
      "容量 0x6f734c92；粒度回写 0x6f719a19。")
    w("")


# ---------------------------------------------------------------- S13 join
def s13_join():
    w("S13 join 与勘正：")
    w("  查库先行：FUN_6f70ea80 全库命中（e0300 三 raw 各 2 处＋e0300-band2-nines 摘要＋e0300.md＋EV19 探针/摘要自引）内出现均为他体伪码 callee 引用（out-20261124125948-e0300v／"
      "out-20261124125448-e0300t／out-20261123025345-e0300j raw＋e0300-band2-nines 摘要＋e0300.md）"
      "＝本体零在档；E-0300 band2 ③「layerringband／layertableload：结构面全钉＋**装载写方未定位"
      "（四路负面结论）**」＝本节闭合——写方以容器方法形落码（this=terrain+0x308 的无位移／disp8 形），"
      "按 terrain 基 disp32 形扫属结构性零命中；层表结构面（+0x108 水面高／+0x140 纹理计数／+0x144 "
      "纹理指针数组）与本节 HTEXTURE 句柄表释放形互证。e0300.md 本窗零触碰（收口注记归地形域窗）。")
    w("  增补 AUDIO-EV19 沿留清账：①+0xf0/+0xf4 非零值填充写方＝TerrainTexture 注册族（S11①②③④）"
      "＋层表构建方＝FUN_6f72b160→FUN_6f73bc40→FUN_6f735030（S5/S6/S7）；②+0x308 域＝WaterLevelInfo "
      "容器容量域（S1/S8）。EV19⑤「+0xf0＝变体 nibble 上限」读法精化＝已注册 TerrainTexture 条目计数"
      "（e560 门＝变体下标<计数）；EV19⑦ FPT 门闭态语义维持（未注册→计数 0→jae 恒拒）。")
    w("  消费接口（音频侧·写码窗按需）：FPT 使能门 FUN_6f76e7d0→FUN_6f72e520→FUN_6f72e560 的变体表＝"
      "TerrainTexture 注册表（注册入口 FUN_6f722f10／FUN_6f733230／FUN_6f73d020 三族·条目 fourCC→"
      "AGILE_TYPE_DATA→+0x124）；层表使能门 cmp [terrain+0x30c],0＝已建水层（计数 1）。crates 零触碰。")
    w("  域归属与沿留：WaterLevelInfo 记录域逐式（FUN_6f743420／FUN_6f743ec0／FUN_6f727df0 体内业／"
      "+0x108..+0x178）＝地形域按需；FUN_6f72b270／FUN_6f72b370 水面呈现与每格纹理数组体级＝地形域"
      "按需；TerrainTexture 条目 +4/+8/+0xc 语义（FUN_6f6fe930／FUN_6f703460／FUN_6f6fe6d0）与注册"
      "上游调用方逐站（FUN_6f73d020 三调用站／FUN_6f722f10 三调用站）＝地形域按需；ctor EH funclet "
      "目录全成员表（0x6f931fa0 带）＝地形域按需；运行期取值归 TR-HARNESS。")
    w("  适用范围：静态真字节（零桥 capstone·自入口线性解码＋体摘要＋对齐窗多锚投票普查）；普查负结论"
      "均两通道成立（直形 disp32＋imm32 对齐窗普查／容器取址站回溯）。零 REA job、零新 raw、零新 E-ID、"
      "零 War3.exe 启动/attach、零运行期探针、零 unicorn/执行台、零视觉判读、零 crates/。")


def build():
    del LINES[:]
    del CHECKS[:]
    s0_identity()
    s1_ea80()
    s2_callers()
    s3_tags()
    s4_ctor()
    s5_b160()
    s6_setcount()
    s7_reserve()
    s8_closure()
    s9_funclets()
    s10_layer()
    s11_variant()
    s12_variant_census()
    s13_join()
    return "\n".join(LINES) + "\n"


def main():
    text = build()
    red = [c for c in CHECKS if not c[1]]
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
    elif os.path.exists(SUMM):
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
