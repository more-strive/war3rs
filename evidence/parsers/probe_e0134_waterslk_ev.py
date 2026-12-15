# -*- coding: utf-8 -*-
r"""probe_e0134_waterslk_ev.py — AUDIO-WATER-SLK-EV（e0134 增补 AUDIO-EV23·audio 台账轮 46）

Water.slk 语料互证窗（纯语料直读＋零桥字节直读；零 REA job 零 War3.exe 启动/attach 零运行期探针
零视觉判读 零 unicorn/执行台）。
任务面＝audio 台账轮 45（SHOREBAND-EV）沿留③「Water.slk 语料互证（Var/File 列实际值域·MPQ 直读基建）」。
查库先行命中＝E-0300 增补二十二 C 面（CAM-SHOREEV R324 2026-12-13；probe_e0300ev22_shoreslk.py＋
e0300ev22-shoreslk.txt）已闭：六岸波列真值＋LSha/CSha 锚行＋alphaMode 普查＋裸名可达性（NO-HIT）＋
命中档身份。本探针＝对账核转＋沿留③余项补面：
  §0 身份锚（Game.dll sha256＋语料命中档身份＝shoreslk 摘要逐字节 join 锚）
  §1 SLK 结构（X/Y 沿用语义）：51 列×（头＋18 行）
  §2 表头 join：引擎 49 名全在＋表外两列 {waterID,InBeta}＋位置读法机械排除＝按名解析定谳
  §3 值域互证：LSha/OSha 两全行钉＋逐列值域聚合＋Dee 行零＝"%cDee" 行查找回退语料面
  §4 零桥字节直读：fmt@0x6fa5308c='%s\%s\%s%1d%s'（EV22② 引文截写勘误候选）＋'.mdl'/'waterID'/
     'TerrainArt\Water'＋FUN_6f6c5880 0x6c 步长按名注册体（hash 0x6f6ce7d0＋串拷 0x6f120634）
  §5 拼径可达性（EV22② 公式＋真 fmt）＝四组 .mdx 全命中＋.mdl 零命中＋Var=1 边界（j=1 无档）＋
     numTex 45 帧 .blp 全命中（war3.mpq）＋tga 零命中
引擎侧读数锚（零重证引用）：E-0134 增补 AUDIO-EV21 S1/S2/S3（CWaterDB 49 列名表 0x6fa510d8..
0x6fa5119c＋21 取值体列序号＋FUN_6f719230 行装载配对）、AUDIO-EV22 ①②③（col_Var(i)=23+2i／
col_File(i)=22+2i／shoreDir=21＋Storm!Ordinal_578 组装站）、E-0300 增补十一 D（WaterLevelInfo
映射：+0x108=height*128、+0x154=FUN_6f6c6130(alphaMode)、+0x158=(lighting!=0)?8:9、"%s%02d"）。
用法：
  python -I evidence/parsers/probe_e0134_waterslk_ev.py            # stdout
  python -I evidence/parsers/probe_e0134_waterslk_ev.py --write    # 全 PASS 才写摘要
  python -I evidence/parsers/probe_e0134_waterslk_ev.py --check    # 与在档摘要逐字节比对
"""
import argparse
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
DATA_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(DATA_DIR, "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0134-waterslk-audio-ev23.txt")

EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
sys.path.insert(0, HERE)
import capstone  # noqa: E402
from probe_e0130_mpq_effective import Arch  # noqa: E402

STATE = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


# ── §0 常量：引擎侧 49 列名表（E-0134 增补 AUDIO-EV21 S1 逐项转录·引擎索引序 0..48） ──
ENGINE49 = [
    "height", "texFile", "numTex", "texRate", "texOffset", "alphaMode", "lighting",
    "impassable", "cells", "minX", "minY", "minZ", "maxX", "maxY", "maxZ",
    "rateX", "rateY", "rateZ", "revX", "revY", "shoreInFog",
    "shoreDir", "shoreSFile", "shoreSVar", "shoreOCFile", "shoreOCVar",
    "shoreICFile", "shoreICVar",
    "Smin_A", "Smin_R", "Smin_G", "Smin_B",
    "Smax_A", "Smax_R", "Smax_G", "Smax_B",
    "Dmin_A", "Dmin_R", "Dmin_G", "Dmin_B",
    "Dmax_A", "Dmax_R", "Dmax_G", "Dmax_B",
    "mmAlpha", "mmRed", "mmGreen", "mmBlue", "version",
]

# ── 语料期望（War3X.mpq TerrainArt\Water.slk 直读；探索班实测冻结） ──
EXP_SERVED_BY = "War3X.mpq"
EXP_BYTES = 12863
EXP_SHA = "8c5b8580da80d00380db8c144ae8eb64730a07975de99eb11fa3222639bdf699"

HEADER51 = [
    "waterID", "height", "impassable", "texFile", "mmAlpha", "mmRed", "mmGreen",
    "mmBlue", "numTex", "texRate", "texOffset", "alphaMode", "lighting", "cells",
    "minX", "minY", "minZ", "maxX", "maxY", "maxZ", "rateX", "rateY", "rateZ",
    "revX", "revY", "shoreInFog", "shoreDir", "shoreSFile", "shoreSVar",
    "shoreOCFile", "shoreOCVar", "shoreICFile", "shoreICVar",
    "Smin_A", "Smin_R", "Smin_G", "Smin_B",
    "Smax_A", "Smax_R", "Smax_G", "Smax_B",
    "Dmin_A", "Dmin_R", "Dmin_G", "Dmin_B",
    "Dmax_A", "Dmax_R", "Dmax_G", "Dmax_B",
    "version", "InBeta",
]

ROWKEYS18 = [
    "LSha", "FSha", "WSha", "NSha", "ASha", "DSha", "CSha", "BSha", "YSha",
    "XSha", "VSha", "QSha", "GSha", "ZSha", "ISha", "OSha", "KSha", "JSha",
]

# 引擎名 → 语料列位（X，1 基）：三段错位签名＝impassable 前移／mm 四色前移／version+InBeta 尾移
POS_MAP = {
    "height": 2, "texFile": 4, "numTex": 9, "texRate": 10, "texOffset": 11,
    "alphaMode": 12, "lighting": 13, "impassable": 3, "cells": 14,
    "minX": 15, "minY": 16, "minZ": 17, "maxX": 18, "maxY": 19, "maxZ": 20,
    "rateX": 21, "rateY": 22, "rateZ": 23, "revX": 24, "revY": 25,
    "shoreInFog": 26, "shoreDir": 27, "shoreSFile": 28, "shoreSVar": 29,
    "shoreOCFile": 30, "shoreOCVar": 31, "shoreICFile": 32, "shoreICVar": 33,
    "Smin_A": 34, "Smin_R": 35, "Smin_G": 36, "Smin_B": 37,
    "Smax_A": 38, "Smax_R": 39, "Smax_G": 40, "Smax_B": 41,
    "Dmin_A": 42, "Dmin_R": 43, "Dmin_G": 44, "Dmin_B": 45,
    "Dmax_A": 46, "Dmax_R": 47, "Dmax_G": 48, "Dmax_B": 49,
    "mmAlpha": 5, "mmRed": 6, "mmGreen": 7, "mmBlue": 8, "version": 50,
}

LSHA_ROW = {
    "waterID": "LSha", "height": "-0.7", "impassable": "0",
    "texFile": "ReplaceableTextures\\Water\\Water",
    "mmAlpha": "64", "mmRed": "0", "mmGreen": "0", "mmBlue": "192",
    "numTex": "45", "texRate": "15", "texOffset": "0", "alphaMode": "0",
    "lighting": "1", "cells": "2",
    "minX": "0", "minY": "0", "minZ": "0", "maxX": "0", "maxY": "0", "maxZ": "0",
    "rateX": "8", "rateY": "8", "rateZ": "1", "revX": "1", "revY": "1",
    "shoreInFog": "0", "shoreDir": "Doodads\\LordaeronSummer\\Water",
    "shoreSFile": "Shoreline", "shoreSVar": "1",
    "shoreOCFile": "ShorelineOutsideCorner", "shoreOCVar": "1",
    "shoreICFile": "ShorelineInsideCorner", "shoreICVar": "1",
    "Smin_A": "10", "Smin_R": "255", "Smin_G": "255", "Smin_B": "255",
    "Smax_A": "219", "Smax_R": "117", "Smax_G": "117", "Smax_B": "200",
    "Dmin_A": "219", "Dmin_R": "117", "Dmin_G": "117", "Dmin_B": "200",
    "Dmax_A": "250", "Dmax_R": "96", "Dmax_G": "96", "Dmax_B": "192",
    "version": "0", "InBeta": "1",
}

OSHA_ROW = {
    "waterID": "OSha", "height": "-1.5", "impassable": "1",
    "texFile": "ReplaceableTextures\\TeamColor\\TeamColor",
    "mmAlpha": "128", "mmRed": "0", "mmGreen": "0", "mmBlue": "0",
    "numTex": "1", "texRate": "12", "texOffset": "0", "alphaMode": "0",
    "lighting": "1", "cells": "2",
    "minX": "0", "minY": "0", "minZ": "0", "maxX": "0", "maxY": "0", "maxZ": "0",
    "rateX": "8", "rateY": "8", "rateZ": "1", "revX": "1", "revY": "1",
    "shoreInFog": "1", "shoreDir": "Doodads\\Outland\\Water",
    "shoreSFile": "OutlandShoreline", "shoreSVar": "1",
    "shoreOCFile": "OutlandShoreline", "shoreOCVar": "1",
    "shoreICFile": "OutlandShoreline", "shoreICVar": "1",
    "Smin_A": "255", "Smin_R": "0", "Smin_G": "0", "Smin_B": "0",
    "Smax_A": "255", "Smax_R": "0", "Smax_G": "0", "Smax_B": "0",
    "Dmin_A": "255", "Dmin_R": "0", "Dmin_G": "0", "Dmin_B": "0",
    "Dmax_A": "255", "Dmax_R": "0", "Dmax_G": "0", "Dmax_B": "0",
    "version": "1", "InBeta": "0",
}

HEIGHT = {"LSha": "-0.7", "FSha": "-0.7", "WSha": "-0.7", "NSha": "-0.7",
          "ASha": "-0.6", "DSha": "-0.75", "CSha": "-0.7", "BSha": "-0.7",
          "YSha": "-0.7", "XSha": "-0.7", "VSha": "-0.7", "QSha": "-0.7",
          "GSha": "-0.6", "ZSha": "-0.7", "ISha": "-0.7", "OSha": "-1.5",
          "KSha": "-0.7", "JSha": "-0.7"}
TEXRATE = {"LSha": "15", "FSha": "15", "WSha": "15", "NSha": "15", "ASha": "12",
           "DSha": "12", "CSha": "12", "BSha": "15", "YSha": "15", "XSha": "15",
           "VSha": "15", "QSha": "15", "GSha": "12", "ZSha": "15", "ISha": "15",
           "OSha": "12", "KSha": "12", "JSha": "12"}
LIGHTING0 = ["DSha", "CSha", "GSha"]
VERSION1 = ["ZSha", "ISha", "OSha", "KSha", "JSha"]
SHOREDIR_L = "Doodads\\LordaeronSummer\\Water"
SHOREDIR_O = "Doodads\\Outland\\Water"
FILE_BASE = {"shoreSFile": "Shoreline", "shoreOCFile": "ShorelineOutsideCorner",
             "shoreICFile": "ShorelineInsideCorner"}
VAR_COLS = ["shoreSVar", "shoreOCVar", "shoreICVar"]
SMAX_A = {"LSha": "219", "FSha": "219", "WSha": "219", "NSha": "219", "ASha": "150",
          "DSha": "180", "CSha": "219", "BSha": "255", "YSha": "219", "XSha": "219",
          "VSha": "219", "QSha": "219", "GSha": "150", "ZSha": "219", "ISha": "219",
          "OSha": "255", "KSha": "180", "JSha": "180"}
DMAX_A = {"LSha": "250", "FSha": "250", "WSha": "250", "NSha": "180", "ASha": "250",
          "DSha": "250", "CSha": "250", "BSha": "250", "YSha": "250", "XSha": "250",
          "VSha": "250", "QSha": "250", "GSha": "250", "ZSha": "250", "ISha": "180",
          "OSha": "255", "KSha": "250", "JSha": "250"}
MMALPHA = {"OSha": "128", "KSha": "96"}  # 其余全 64

# S/D 通道 R/G/B 与 mm 尾色、InBeta 的全行多面体（值→行数）
DOM_SMIN_R = {"0": 1, "100": 2, "200": 1, "230": 1, "255": 13}
DOM_SMIN_G = {"0": 1, "100": 1, "200": 1, "230": 1, "255": 14}
DOM_SMIN_B = {"0": 1, "100": 1, "150": 1, "230": 1, "255": 14}
DOM_SMAX_R = {"0": 1, "117": 7, "150": 2, "200": 2, "240": 3, "255": 3}
DOM_SMAX_G = {"0": 1, "117": 8, "150": 1, "240": 3, "255": 5}
DOM_SMAX_B = {"0": 1, "200": 8, "240": 3, "250": 1, "255": 5}
DOM_DMIN_R = {"0": 1, "117": 10, "200": 3, "255": 4}
DOM_DMIN_G = {"0": 1, "117": 10, "255": 7}
DOM_DMIN_B = {"0": 1, "117": 2, "200": 7, "250": 1, "255": 7}
DOM_DMAX_R = {"0": 1, "150": 4, "255": 6, "96": 7}
DOM_DMAX_G = {"0": 1, "150": 1, "180": 2, "250": 1, "255": 6, "96": 7}
DOM_DMAX_B = {"0": 1, "150": 1, "190": 1, "192": 7, "220": 2, "255": 6}
DOM_MMRED = {"0": 17, "128": 1}
DOM_MMGREEN = {"0": 15, "128": 3}
DOM_MMBLUE = {"0": 2, "100": 1, "128": 1, "192": 14}
DOM_INBETA = {"0": 4, "1": 14}

# ── §4 零桥字节期望（Game.dll 直读·探索班实测冻结） ──
EXP_FMT = b"%s\\%s\\%s%1d%s\x00"
EXP_EXT = b".mdl\x00"
EXP_WATERID = b"waterID\x00"
EXP_PATHBASE = b"TerrainArt\\Water\x00"
VA_FMT = 0x6FA5308C
VA_EXT = 0x6F970C50
VA_WATERID = 0x6FA53070
VA_PATHBASE = 0x6FA53078
# FUN_6f6c5880 按名注册体钉（capstone 转录·探索班实测）
REG_INSN = [
    (0x6F6C5880, "push", "ebp"),
    (0x6F6C5888, "mov", "esi, dword ptr [eax + 0x18c]"),
    (0x6F6C588F, "lea", "edi, [eax + 0x188]"),
    (0x6F6C58CD, "imul", "ebx, eax, 0x6c"),
    (0x6F6C58DC, "call", "0x6f6ce7d0"),
    (0x6F6C58EA, "mov", "dword ptr [ebx + 4], esi"),
    (0x6F6C58ED, "call", "0x6f120634"),
    (0x6F6C58F8, "ret", "8"),
]
# CWaterDB ctor（FUN_6f6c0810 头段）49 名表逐名环钉（E-0134 增补 AUDIO-EV21 S1 复钉）
CTOR_INSN = [
    (0x6F6C0850, "mov", "esi, 0x6fa510d8"),
    (0x6F6C0866, "call", "0x6f6c5880"),
    (0x6F6C086E, "cmp", "esi, 0x6fa5119c"),
]

# ── §5 拼径可达性期望（覆盖序 War3Patch→War3XLocal→War3X→war3；探索班实测冻结） ──
REACH_HIT = [
    ("LSha_S", "Doodads\\LordaeronSummer\\Water\\Shoreline\\Shoreline0.mdx", "war3.mpq", 1890),
    ("LSha_OC", "Doodads\\LordaeronSummer\\Water\\ShorelineOutsideCorner\\ShorelineOutsideCorner0.mdx", "war3.mpq", 1478),
    ("LSha_IC", "Doodads\\LordaeronSummer\\Water\\ShorelineInsideCorner\\ShorelineInsideCorner0.mdx", "war3.mpq", 1159),
    ("OSha_S", "Doodads\\Outland\\Water\\OutlandShoreline\\OutlandShoreline0.mdx", "War3X.mpq", 1179),
]
REACH_MISS_MDL = ["Doodads\\LordaeronSummer\\Water\\Shoreline\\Shoreline0.mdl",
                  "Doodads\\LordaeronSummer\\Water\\ShorelineOutsideCorner\\ShorelineOutsideCorner0.mdl",
                  "Doodads\\LordaeronSummer\\Water\\ShorelineInsideCorner\\ShorelineInsideCorner0.mdl",
                  "Doodads\\Outland\\Water\\OutlandShoreline\\OutlandShoreline0.mdl"]
REACH_MISS_J1 = "Doodads\\LordaeronSummer\\Water\\Shoreline\\Shoreline1.mdx"
FRAMES_ALL_WINNER = "war3.mpq"
SIZES45 = [15702, 15931, 16313, 16619, 16372, 16006, 15683, 15427, 15273, 15193,
           14955, 14877, 14963, 14947, 14990, 14905, 15024, 15261, 15128, 15146,
           15203, 15335, 15489, 15619, 15978, 16259, 16745, 16322, 15896, 15664,
           15489, 15362, 15028, 15115, 15081, 15040, 14986, 14975, 15041, 15150,
           15277, 15253, 15260, 15458, 15479]
FRAME_MISS_TGA = "ReplaceableTextures\\Water\\Water00.tga"
TEAMCOLOR00 = ("war3.mpq", 1368)

# ── 基建：MPQ 覆盖序读取（E-0003 装载序/E-0044 键序；Arch 实例缓存） ──
CHAIN = [("War3Patch.mpq", 8), ("War3XLocal.mpq", 3), ("War3X.mpq", 1), ("war3.mpq", 0)]
_ARCS = {}


def get_arc(name, key):
    if name not in _ARCS:
        _ARCS[name] = Arch(name, key, os.path.join(DATA_DIR, name))
    return _ARCS[name]


def chain_read(path_str):
    """覆盖序首解出者；返 (winner_label, bytes) 或 (None, None)。"""
    for name, key in CHAIN:
        fp = os.path.join(DATA_DIR, name)
        if not os.path.exists(fp):
            continue
        data, err = get_arc(name, key).read_file(path_str.encode("latin-1"))
        if err is None:
            return name, data
    return None, None


# ── 基建：PE 节表与 VA 直读（零桥） ──
_D = open(GAME_DLL, "rb").read()


def load_pe(d):
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return secs


SECS = load_pe(_D)


def va2off(va):
    for _, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在节内" % va)


def cstrz(va, n=96):
    off = va2off(va)
    b = _D[off:off + n]
    z = b.find(b"\x00")
    return b[:z + 1] if z >= 0 else b


# ── 基建：SLK 解析（X/Y 沿用语义＝E-0313EV9 配方；C 记录处理后 cur_x+=1） ──
X_RE = re.compile(r"X(\d+)")
Y_RE = re.compile(r"Y(\d+)")


def slk_cell_value(line):
    i = line.find("K")
    if i < 0:
        return ""
    v = line[i + 1:]
    if v.startswith('"'):
        v = v[1:]
        if v.endswith('"'):
            v = v[:-1]
        return v.replace(";;", ";")
    return v.strip()


def parse_slk(data):
    cur_x = 1
    cur_y = 1
    header = {}
    rows = {}
    for raw in data.split(b"\n"):
        line = raw.rstrip(b"\r").decode("latin-1")
        if not line.startswith("C;"):
            continue
        mx = X_RE.search(line)
        my = Y_RE.search(line)
        if my:
            cur_y = int(my.group(1))
        if mx:
            cur_x = int(mx.group(1))
        val = slk_cell_value(line)
        if cur_y == 1:
            header[cur_x] = val
        else:
            rows.setdefault(cur_y, {})[cur_x] = val
        cur_x += 1
    max_x = max(header) if header else 0
    names = [header.get(x, "<nocol>") for x in range(1, max_x + 1)]
    rowmap = {}
    for y in sorted(rows):
        r = rows[y]
        rowmap[r.get(1, "<none>")] = r
    return names, rowmap


def disasm_window(va, length):
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    off = va2off(va)
    out = {}
    for ins in md.disasm(_D[off:off + length], va):
        out[ins.address] = (ins.mnemonic, ins.op_str)
        if ins.mnemonic == "ret":
            break
    return out


def colvals(names, rowmap, name):
    xi = names.index(name) + 1
    return {k: r.get(xi, "") for k, r in rowmap.items()}


def colvals_row(rowmap, key):
    row = rowmap[key]
    return {k: row.get(i + 1, "") for i, k in enumerate(HEADER51)}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    game_sha = hashlib.sha256(_D).hexdigest()

    # 语料命中档身份
    winner, slk = chain_read("TerrainArt\\Water.slk")
    if slk is None:
        print("FATAL: 语料读取失败 winner=%r" % winner)
        sys.exit(2)
    slk_sha = hashlib.sha256(slk).hexdigest()
    names, rowmap = parse_slk(slk)
    n_cols = len(names)
    n_rows = len(rowmap)

    # ── 汇总 [A]..[F] 数据块（先于自检入 BUF·全部确定性） ──
    p("[A] identity")
    p("game.dll sha256=%s" % game_sha)
    p("served_by=%s bytes=%d sha256=%s" % (winner, len(slk), slk_sha))
    p("join_anchor=E-0300ev22 shoreslk sha256==%s（逐字节同一件·其六岸波列真值直接 join）" % EXP_SHA)
    p("")
    p("[B] structure")
    p("dims=(%d,%d) cols=%d rows=%d（头＋%d 数据行）" % (n_cols, n_rows + 1, n_cols, n_rows, n_rows))
    p("row_keys=%s" % ",".join(ROWKEYS18))
    p("")
    p("[C] header join（引擎 49 名表 vs 语料表头）")
    missing = [n for n in ENGINE49 if n not in names]
    extras = [n for n in names if n not in ENGINE49]
    diverge = [n for idx, n in enumerate(ENGINE49) if names.index(n) + 1 != idx + 1]
    p("engine49 present=%d/49 corpus_extras=%s" % (49 - len(missing), ",".join(extras)))
    p("position_divergence=%d/49（engine idx+1 ≠ corpus X 全体）＝位置读法机械排除" % len(diverge))
    p("pos_map(height=X2,impassable=X3,mmAlpha=X5,numTex=X9,alphaMode=X12,"
      "shoreDir=X27,shoreSFile=X28,shoreICVar=X33,version=X50,InBeta=X51)")
    p("resolution=by-name（FUN_6f6c5880 0x6c 步长 {hash,value,name[0x64]} 注册体＋ctor 49 名环）")
    p("")
    p("[D] value domains（18 行）")
    p("height=%s（×128→%.1f）texRate={12,15} texOffset=0" % (HEIGHT["LSha"], float(HEIGHT["LSha"]) * 128.0))
    p("alphaMode=0（全行→FUN_6f6c6130 映射档 2）lighting={0:%s} cells=2" % ",".join(LIGHTING0))
    p("revX=revY=1（全行·往复模式恒开＝EV22⑤ 方向旗写臂对全行有效）rateX=rateY=8 rateZ=1 min/max 六域=0")
    p("impassable=OSha 唯一 shoreInFog=OSha 唯一 version1={%s} InBeta={0x4,1x14}" % ",".join(VERSION1))
    p("shoreDir=%s×17;%s×1(OSha)" % (SHOREDIR_L, SHOREDIR_O))
    p("shore files=%s（×17）;OSha=OutlandShoreline×3；Var 全=1" % "/".join(FILE_BASE.values()))
    p("Dee 行=0（18 行全 *Sha）＝引擎 %cDee 行查找恒落空（回退链语料面）")
    p("")
    p("[E] zero-bridge byte reads（Game.dll 直读）")
    p("fmt@0x6fa5308c=%r（EV22② 引文 '%%s\\%%s\\%%s' 为截写勘误候选：%%1d 与 %%s 为格式消费位）"
      % cstrz(VA_FMT))
    p("ext@0x6f970c50=%r waterID@0x6fa53070=%r pathbase@0x6fa53078=%r"
      % (cstrz(VA_EXT), cstrz(VA_WATERID), cstrz(VA_PATHBASE)))
    p("FUN_6f6c5880=按名注册体（0x6c 步长 {+0 hash=0x6f6ce7d0,+4 value,+8 name[0x64]=0x6f120634 拷贝}·查库零命中新钉）")
    p("ctor 49 名环 0x6f6c0850/0x6f6c0866/0x6f6c086e 复钉（E-0134 增补 AUDIO-EV21 S1）")
    p("")
    p("[F] composed-path reachability + texture frames")
    p("拼径 %s\\%s\\%s%1d%s+'.mdl' → .mdx 形四组全命中：" +
      ",".join("%s=%s %dB" % (t, w, sz) for (t, _pt, w, sz) in REACH_HIT))
    p(".mdl 形四组全零命中＝语料存 .mdx（shoreslk [D] NO-HIT 根因＝裸名+无变体号+无扩展名）")
    p("Var=1 边界：Shoreline1.mdx（j=1）零命中＝j∈[0,Var) 语料互证（FUN_6f704ee0 随机域）")
    p("numTex 45 帧 Water00..44.blp 全命中（war3.mpq）＝numTex×'%s%02d' 语料互证")
    p("Water00.tga 零命中＝帧扩展名 .blp 语料面；TeamColor00.blp（OSha numTex=1）命中")
    p("")

    # ── §0 自检 ──
    chk("game_dll_sha256", game_sha == EXPECTED_GAME_SHA, game_sha)
    chk("served_by", winner == EXP_SERVED_BY, str(winner))
    chk("bytes", len(slk) == EXP_BYTES, str(len(slk)))
    chk("slk_sha256_join_shoreslk", slk_sha == EXP_SHA, slk_sha)

    # ── §1 自检 ──
    chk("cols==51", n_cols == 51, str(n_cols))
    chk("rows==18", n_rows == 18, str(n_rows))
    chk("header_names", names == HEADER51)
    chk("row_keys", sorted(rowmap.keys()) == sorted(ROWKEYS18))
    chk("every_row_full_cells", all(len(rowmap[k]) == n_cols for k in rowmap))

    # ── §2 自检 ──
    chk("engine49_all_present", not missing, ",".join(missing) if missing else "49/49")
    chk("corpus_extras", extras == ["waterID", "InBeta"], ",".join(extras))
    pos_bad = [(n, names.index(n) + 1, POS_MAP[n]) for n in ENGINE49
               if names.index(n) + 1 != POS_MAP[n]]
    chk("pos_map", not pos_bad, str(pos_bad[:3]))
    chk("position_reading_excluded_all49", len(diverge) == 49,
        "engine idx+1 != corpus X for %d/49" % len(diverge))
    chk("waterID_at_X1_InBeta_at_X51", names[0] == "waterID" and names[50] == "InBeta")

    # ── §3 自检 ──
    def cv(name):
        return colvals(names, rowmap, name)

    chk("LSha_full_row", colvals_row(rowmap, "LSha") == LSHA_ROW)
    chk("OSha_full_row", colvals_row(rowmap, "OSha") == OSHA_ROW)
    chk("height_dict", cv("height") == HEIGHT)
    nt = cv("numTex")
    chk("numTex_45_except_O", all(v == "45" for k, v in nt.items() if k != "OSha") and nt["OSha"] == "1")
    chk("texRate_dict", cv("texRate") == TEXRATE)
    for cn in ["texOffset", "minX", "minY", "minZ", "maxX", "maxY", "maxZ"]:
        vals = set(cv(cn).values())
        chk("const0_col_%s" % cn, vals == {"0"}, ",".join(sorted(vals)))
    # 常量非零列（全行恒值）：revX/revY=1（往复模式恒开）与 rateX/rateY=8、rateZ=1
    for cn, want in [("revX", "1"), ("revY", "1"), ("rateX", "8"),
                     ("rateY", "8"), ("rateZ", "1")]:
        vals = set(cv(cn).values())
        chk("const_col_%s" % cn, vals == {want}, ",".join(sorted(vals)))
    chk("cells_all_2", set(cv("cells").values()) == {"2"})
    chk("alphaMode_all_0", set(cv("alphaMode").values()) == {"0"})
    lit = cv("lighting")
    chk("lighting", all(lit[k] == "0" if k in LIGHTING0 else lit[k] == "1" for k in ROWKEYS18))
    imp = cv("impassable")
    chk("impassable_O_only", imp["OSha"] == "1" and all(imp[k] == "0" for k in ROWKEYS18 if k != "OSha"))
    ver = cv("version")
    chk("version", all(ver[k] == "1" if k in VERSION1 else ver[k] == "0" for k in ROWKEYS18))
    sd = cv("shoreDir")
    chk("shoreDir", all(sd[k] == SHOREDIR_O if k == "OSha" else sd[k] == SHOREDIR_L for k in ROWKEYS18))
    file_ok = True
    for cn, base in FILE_BASE.items():
        fv = cv(cn)
        for k in ROWKEYS18:
            want = "OutlandShoreline" if k == "OSha" else base
            if fv[k] != want:
                file_ok = False
    chk("shore_file_cols", file_ok)
    chk("shore_var_cols_all_1", all(set(cv(cn).values()) == {"1"} for cn in VAR_COLS))
    smin_a = cv("Smin_A")
    chk("Smin_A", all(smin_a[k] == "255" if k == "OSha" else smin_a[k] == "10" for k in ROWKEYS18))
    chk("Smax_A_dict", cv("Smax_A") == SMAX_A)
    dmin_a = cv("Dmin_A")
    chk("Dmin_A", all(dmin_a[k] == "255" if k == "OSha" else dmin_a[k] == "219" for k in ROWKEYS18))
    chk("Dmax_A_dict", cv("Dmax_A") == DMAX_A)
    mm_a = cv("mmAlpha")
    chk("mmAlpha", all(mm_a[k] == MMALPHA.get(k, "64") for k in ROWKEYS18))

    def dom_of(name):
        out = {}
        for v in cv(name).values():
            out[v] = out.get(v, 0) + 1
        return out

    for cn, exp in [("Smin_R", DOM_SMIN_R), ("Smin_G", DOM_SMIN_G), ("Smin_B", DOM_SMIN_B),
                    ("Smax_R", DOM_SMAX_R), ("Smax_G", DOM_SMAX_G), ("Smax_B", DOM_SMAX_B),
                    ("Dmin_R", DOM_DMIN_R), ("Dmin_G", DOM_DMIN_G), ("Dmin_B", DOM_DMIN_B),
                    ("Dmax_R", DOM_DMAX_R), ("Dmax_G", DOM_DMAX_G), ("Dmax_B", DOM_DMAX_B),
                    ("mmRed", DOM_MMRED), ("mmGreen", DOM_MMGREEN), ("mmBlue", DOM_MMBLUE),
                    ("InBeta", DOM_INBETA)]:
        got = dom_of(cn)
        chk("dom_%s" % cn, got == exp, str(sorted(got.items())))

    keys = list(rowmap.keys())
    chk("all_rows_Sha", all(k.endswith("Sha") for k in keys))
    chk("no_Dee_rows", not any("Dee" in k for k in keys))
    chk("waterID_identity", all(rowmap[k].get(1) == k for k in keys))

    # ── §4 自检 ──
    chk("fmt_string", cstrz(VA_FMT) == EXP_FMT, repr(cstrz(VA_FMT)))
    chk("ext_string", cstrz(VA_EXT) == EXP_EXT, repr(cstrz(VA_EXT)))
    chk("waterID_string", cstrz(VA_WATERID) == EXP_WATERID, repr(cstrz(VA_WATERID)))
    chk("pathbase_string", cstrz(VA_PATHBASE) == EXP_PATHBASE, repr(cstrz(VA_PATHBASE)))
    reg = disasm_window(0x6F6C5880, 0x80)
    reg_ok = True
    for va, mn, ops in REG_INSN:
        got = reg.get(va)
        if got is None or got[0] != mn or got[1] != ops:
            reg_ok = False
    chk("fun_6f6c5880_byname_reg_body", reg_ok)
    ctor = disasm_window(0x6F6C0850, 0x40)
    ctor_ok = True
    for va, mn, ops in CTOR_INSN:
        got = ctor.get(va)
        if got is None or got[0] != mn or got[1] != ops:
            ctor_ok = False
    chk("ctor_49name_loop", ctor_ok)

    # ── §5 自检 ──
    for tag, path, wexp, szexp in REACH_HIT:
        w, data = chain_read(path)
        fname = path.rsplit("\\", 1)[-1]
        chk("hit_%s_%s" % (tag, fname.replace(".", "_")),
            w == wexp and data is not None and len(data) == szexp,
            "%s %sB" % (w, 0 if data is None else len(data)))
    mdl_ok = all(chain_read(path)[0] is None for path in REACH_MISS_MDL)
    chk("mdl_form_all_miss", mdl_ok)
    chk("j1_boundary_miss", chain_read(REACH_MISS_J1)[0] is None)
    winners = []
    sizes = []
    for i in range(45):
        w, data = chain_read("ReplaceableTextures\\Water\\Water%02d.blp" % i)
        winners.append(w)
        sizes.append(0 if data is None else len(data))
    chk("frames45_all_hit", all(w == FRAMES_ALL_WINNER for w in winners),
        str(sorted(set(w for w in winners if w is not None))))
    chk("frames45_sizes", sizes == SIZES45)
    chk("tga_form_miss", chain_read(FRAME_MISS_TGA)[0] is None)
    w, data = chain_read("ReplaceableTextures\\TeamColor\\TeamColor00.blp")
    chk("teamcolor00", w == TEAMCOLOR00[0] and data is not None and len(data) == TEAMCOLOR00[1])

    # ── [S] 自检汇总 ──
    p("[S] self-check")
    p("PASS=%d FAIL=%d" % (STATE["pass"], STATE["fail"]))

    text = "\n".join(BUF) + "\n"
    if STATE["fail"]:
        print(text)
        print("FAIL=%d — 摘要不写盘" % STATE["fail"])
        sys.exit(1)

    if args.write:
        with open(SUMMARY_OUT, "wb") as fh:
            fh.write(text.encode("utf-8"))
        print("summary written:", SUMMARY_OUT)
        print(text)
    elif args.check:
        with open(SUMMARY_OUT, "rb") as fh:
            old = fh.read().decode("utf-8")
        same = old == text
        print("check same=%s" % same)
        if not same:
            import difflib
            diff = list(difflib.unified_diff(old.splitlines(), text.splitlines(),
                                             "onfile", "now", lineterm=""))
            for l in diff[:60]:
                print(l)
            sys.exit(1)
    else:
        print(text)


if __name__ == "__main__":
    main()
