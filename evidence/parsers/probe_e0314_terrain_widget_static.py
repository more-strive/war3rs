#!/usr/bin/env python3
"""probe_e0314_terrain_widget_static.py — E-0314 地形通行与形变 native 族＋Widget 生命与坐标 native 族 静态取证探针（零桥）

覆盖 Q1–Q4 静态面（全部为盘面 Game.dll 的 capstone 线性反汇编钉值与数据直读；不启动进程、不碰共享桥）：
  0) 身份：Game.dll sha256、生效 common.j（War3Patch.mpq）sha256 与 16 条 native 声明原文；
  1) 16 个 native 入口形状（首指令＋被调目标序列＋虚调槽位移）；
  2) Q1 地形格读写：角点索引换算常数、记录位域掩码、刷涂循环形状、'NOTH' 特例、脏位与通知链；
  3) Q2 通行格网：pathingtype→位掩码跳转表、格高字节位操作、查询极性与连通域链掩码；
  4) Q3 地形形变：类型标签与注册表、管理器/条目尺寸、四高度函数常数、逐帧更新与烘焙形状、句柄计数器；
  5) Q4 Widget：四类 RTTI/虚表槽目标、三槽逐类形状、致死门常数与其写方普查。

用法：
  python -I evidence/parsers/probe_e0314_terrain_widget_static.py [--write]
"""

import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0130_mpq_effective import CHAIN, Arch  # noqa: E402
from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage, read_mpq_file  # noqa: E402

SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0314-terrain-widget-static.txt")
NATIVE_TABLE_REL = os.path.join("crates", "war3", "src", "jass", "native_table.rs")
COMMON_J_REL = "Scripts" + chr(92) + "common.j"

# 本窗 16 个 native（任务书点名 12 名地形通行形变＋4 名 Widget；按名序机械分组的「族 14」另含
# ResetTerrainFog/SetTerrainFog/SetTerrainFogEx 三名，归 E-0259，不在本窗面）。
NATIVES = [
    ("GetTerrainCliffLevel", "(RR)I", 0x6F1E5920),
    ("GetTerrainType", "(RR)I", 0x6F1E59C0),
    ("GetTerrainVariance", "(RR)I", 0x6F1E5A10),
    ("IsTerrainPathable", "(RRHpathingtype;)B", 0x6F1E8440),
    ("SetTerrainPathable", "(RRHpathingtype;B)V", 0x6F1F6C60),
    ("SetTerrainType", "(RRIIII)V", 0x6F1F6C90),
    ("TerrainDeformCrater", "(RRRRIB)Hterraindeformation;", 0x6F1F8B00),
    ("TerrainDeformRandom", "(RRRRRII)Hterraindeformation;", 0x6F1F8B60),
    ("TerrainDeformRipple", "(RRRRIIRRRB)Hterraindeformation;", 0x6F1F8BC0),
    ("TerrainDeformStop", "(Hterraindeformation;I)V", 0x6F1F8C40),
    ("TerrainDeformStopAll", "()V", 0x6F1F8C50),
    ("TerrainDeformWave", "(RRRRRRRRII)Hterraindeformation;", 0x6F1F8C60),
    ("GetWidgetLife", "(Hwidget;)R", 0x6F1E6730),
    ("GetWidgetX", "(Hwidget;)R", 0x6F1E6760),
    ("GetWidgetY", "(Hwidget;)R", 0x6F1E67A0),
    ("SetWidgetLife", "(Hwidget;R)V", 0x6F1F7DB0),
]

# 已知函数入口（用于给线性反汇编定上界：相邻函数间常有空隙无 int3 填充）。
FUNC_ENTRIES = sorted(set([
    va for _, _, va in NATIVES
] + [
    0x6F02F150, 0x6F0528B0, 0x6F052F30, 0x6F053A90, 0x6F05D760, 0x6F05F1D0, 0x6F030690, 0x6F030D70, 0x6F030EB0,
    0x6F036E20, 0x6F037350, 0x6F03B720, 0x6F03D790, 0x6F03EB50, 0x6F03EBF0, 0x6F0F5100, 0x6F0F5A80, 0x6F107740,
    0x6F108E10, 0x6F10D790, 0x6F10E2C0, 0x6F14D8B0, 0x6F199400, 0x6F1D17D0, 0x6F1E3BE0, 0x6F1F8C55,
    0x6F6337A0, 0x6F634E90, 0x6F634DE0, 0x6F636020, 0x6F667A40, 0x6F668DA0, 0x6F67B310, 0x6F6A4450,
    0x6F6A44C0, 0x6F6A6600, 0x6F63AAE0, 0x6F63AD90, 0x6F63D710,
    0x6F7011A0, 0x6F704EE0, 0x6F704F00, 0x6F70C9B0, 0x6F70D320, 0x6F712B30, 0x6F712C50, 0x6F712CB0,
    0x6F71BF80, 0x6F71C800, 0x6F71D360, 0x6F71D390, 0x6F71D3C0, 0x6F719FA0, 0x6F722A60, 0x6F722AA0,
    0x6F722B90, 0x6F722F10, 0x6F7231A0, 0x6F7232A0, 0x6F723780, 0x6F725CA0, 0x6F725D00, 0x6F726900,
    0x6F727510, 0x6F727550, 0x6F727730, 0x6F727770, 0x6F7313D0, 0x6F7329D0, 0x6F733AF0, 0x6F734700,
    0x6F73A960, 0x6F73D960, 0x6F73DF20, 0x6F73F7A0, 0x6F73FA20, 0x6F73FB60, 0x6F740E00, 0x6F741810,
    0x6F742250, 0x6F742890, 0x6F742D40, 0x6F744150, 0x6F744250, 0x6F757910, 0x6F75DAA0, 0x6F75DA10,
    0x6F75DC10, 0x6F76DA70, 0x6F76E560, 0x6F76E5F0, 0x6F76E600, 0x6F76F790,
    0x6F76FAB0, 0x6F76FB60, 0x6F76FB90, 0x6F76FBB0, 0x6F76FA90, 0x6F76FB40, 0x6F76FD10, 0x6F770010,
    0x6F770120, 0x6F770280, 0x6F7707D0, 0x6F770920, 0x6F770C20, 0x6F770DD0, 0x6F771060, 0x6F7710E0,
    0x6F7712E0, 0x6F771F7A, 0x6F771FB6, 0x6F77212E, 0x6F772180, 0x6F7654C0, 0x6F765350, 0x6F7685F0,
    0x6F736200, 0x6F726550, 0x6F71C810,
    0x6F412340, 0x6F10EA90, 0x6F10D7E0, 0x6F03AFB0, 0x6F03ADF0,
]))

# 尾跳 thunk（导入转跳）：只取首条指令。
THUNKS = {0x6F771F7A, 0x6F77212E, 0x6F771FB6, 0x6F704F00}

# 每函数「被调目标序列」钉值（call rel32 目标；虚调/导入调用另以形状钉）。
CALLS = {
    0x6F1E5920: [0x6F02F150, 0x6F0528B0, 0x6F052F30, 0x6F0528B0, 0x6F052F30, 0x6F76E560],
    0x6F1E59C0: [0x6F76E5F0],
    0x6F1E5A10: [0x6F76E600],
    0x6F1E8440: [0x6F1E3BE0, 0x6F030EB0],
    0x6F1F6C60: [0x6F1E3BE0, 0x6F030690],
    0x6F1F6C90: [0x6F76F790],
    0x6F1F8B00: [0x6F76FBB0],
    0x6F1F8B60: [0x6F770010],
    0x6F1F8BC0: [0x6F770120],
    0x6F1F8C60: [0x6F76FD10],
    0x6F1F8C40: [],  # TerrainDeformStop：尾跳 FUN_6f76fa90（形状钉）
    0x6F1F8C50: [],  # TerrainDeformStopAll：尾跳 FUN_6f76fb40（形状钉）
    0x6F1E6730: [0x6F1D17D0],
    0x6F1E6760: [0x6F1D17D0, 0x6F03B720],
    0x6F1E67A0: [0x6F1D17D0, 0x6F03B720],
    0x6F1F7DB0: [0x6F1D17D0],
    0x6F76F790: [0x6F771060, 0x6F71BF80],
    0x6F71BF80: [0x6F7231A0, 0x6F120628, 0x6F6EB7E0, 0x6F722F10, 0x6F14D8B0, 0x6F771F7A, 0x6F71C800, 0x6F7313D0,
                 0x6F722B90, 0x6F742250, 0x6F12062E, 0x6F723780, 0x6F741C10, 0x6F1205CE],
    0x6F7313D0: [0x6F742D40, 0x6F120628, 0x6F70CBF0, 0x6F712270, 0x6F712270, 0x6F73D960],
    0x6F73D960: [0x6F742890],
    0x6F742D40: [0x6F744250, 0x6F744250, 0x6F0E4990, 0x6F744150, 0x6F744150],
    0x6F742890: [0x6F722B90, 0x6F75DC10, 0x6F1205CE],
    0x6F722B90: [0x6F722B10, 0x6F733AF0, 0x6F771125],
    0x6F722F10: [0x6F713E40],
    0x6F71C800: [0x6F7011A0],
    0x6F71C810: [0x6F71CBC0],
    0x6F7011A0: [0x6F704EE0],
    0x6F704EE0: [],
    0x6F727510: [0x6F7231A0, 0x6F727550],
    0x6F727730: [0x6F7231A0, 0x6F727770],
    0x6F726900: [0x6F7329D0],
    0x6F76E560: [0x6F771060, 0x6F726900, 0x6F7710E0, 0x6F7654C0],
    0x6F76E5F0: [0x6F771060, 0x6F727510],
    0x6F76E600: [0x6F771060, 0x6F727730],
    0x6F02F150: [0x6F0528B0, 0x6F0528B0],
    0x6F030EB0: [0x6F030D70],
    0x6F030690: [0x6F107740, 0x6F0528B0, 0x6F0528B0, 0x6F053A90, 0x6F052F30, 0x6F053A90, 0x6F052F30,
                 0x6F036E20, 0x6F036E20],
    0x6F030D70: [0x6F107740, 0x6F0528B0, 0x6F0528B0, 0x6F03EB50, 0x6F0F5A80, 0x6F03EB50],
    0x6F0F5A80: [0x6F053A90, 0x6F052F30, 0x6F053A90, 0x6F052F30, 0x6F0F5100],
    0x6F76FBB0: [0x6F05D760, 0x6F05F1D0, 0x6F76FB60, 0x6F1205CE],
    0x6F770010: [0x6F05D760, 0x6F05F1D0, 0x6F76FB60, 0x6F1205CE],
    0x6F770120: [0x6F05D760, 0x6F05F1D0, 0x6F76FB60, 0x6F1205CE],
    0x6F76FD10: [0x6F771F7A, 0x6F771F7A, 0x6F05D760, 0x6F05F1D0, 0x6F76FB90, 0x6F1205CE],
    0x6F76FB60: [0x6F771060, 0x6F725CA0, 0x6F712C50],
    0x6F76FB90: [0x6F771060, 0x6F725CA0, 0x6F712CB0],
    0x6F712C50: [0x6F712CB0],
    0x6F712CB0: [0x6F722AA0, 0x6F70D320, 0x6F73A960, 0x6F19AD20, 0x6F19BA60, 0x6F7716BA, 0x6F726550,
                 0x6F712B30, 0x6F1205CE, 0x6F1205CE],
    0x6F76FA90: [0x6F771060, 0x6F725CA0, 0x6F73DF20],
    0x6F76FB40: [0x6F771060, 0x6F725CA0],
    0x6F73DF20: [0x6F722A60],
    0x6F71D390: [0x6F71D360],
    0x6F71D360: [0x6F740E00, 0x6F741810],
    0x6F725CA0: [0x6F120628, 0x6F70C9B0],
    0x6F76DA70: [0x6F771060, 0x6F725CA0, 0x6F736200, 0x6F736200, 0x6F736200, 0x6F736200],
    0x6F736200: [0x6F722AA0, 0x6F719870, 0x6F734660],
    0x6F73A960: [0x6F12062E],
    0x6F712B30: [0x6F734700, 0x6F710B80, 0x6F741810],
    0x6F73FA20: [0x6F7712E0, 0x6F73F7A0, 0x6F7232A0],
    0x6F73F7A0: [0x6F71D360, 0x6F740E00],
    0x6F7232A0: [0x6F725D00, 0x6F7712E0, 0x6F742890, 0x6F740E00, 0x6F741810],
    0x6F740E00: [0x6F742890, 0x6F741570, 0x6F75E0C0],
    0x6F7707D0: [0x6F771F7A, 0x6F77212E],
    0x6F770920: [0x6F771F7A, 0x6F77212E],
    0x6F770C20: [0x6F771F7A, 0x6F199400],
    0x6F770DD0: [0x6F771F7A, 0x6F771FB6],
    0x6F742250: [0x6F742430],
    0x6F741C10: [0x6F741D90, 0x6F726430, 0x6F757910],
    0x6F723780: [0x6F120628, 0x6F6EB7E0, 0x6F725030, 0x6F719FA0, 0x6F7313D0, 0x6F1205CE],
    0x6F1D17D0: [0x6F1C3200, 0x6F268380, 0x6F1D5720, 0x6F037350],
    0x6F03B720: [0x6F03D790],
    0x6F03D790: [0x6F037350, 0x6F10D790, 0x6F03EBF0, 0x6F0529D0, 0x6F0529D0],
    0x6F667A40: [0x6F03ADF0],
    0x6F67B310: [0x6F03AFB0, 0x6F6337A0],
    0x6F6A6600: [0x6F0528B0, 0x6F6A3BB0, 0x6F6337A0],
    0x6F63D710: [0x6F0528B0, 0x6F63A1F0],
    0x6F634DE0: [],
    0x6F636020: [],
    0x6F634E90: [],
    0x6F668DA0: [],
    0x6F6A44C0: [],
    0x6F63AD90: [],
    0x6F6A4450: [],
    0x6F63AAE0: [],    0x6F725D00: [], 0x6F722A60: [], 0x6F726550: [], 0x6F412340: [],
    0x6F10EA90: [0x6F10D790, 0x6F0527E0, 0x6F0529D0, 0x6F10D7E0], 0x6F10D7E0: [0x6F108E40],
    0x6F03AFB0: [0x6F037350, 0x6F10D790, 0x6F0527E0, 0x6F0529D0, 0x6F0528B0, 0x6F10E2C0],
    0x6F03ADF0: [0x6F037350, 0x6F10D790, 0x6F0527E0, 0x6F0529D0],
    0x6F10E2C0: [0x6F10EA90, 0x6F0529D0, 0x6F10E820], 0x6F10D790: [0x6F108E10],
    0x6F03EBF0: [0x6F0527E0, 0x6F0527E0, 0x6F0529D0, 0x6F0529D0],
}

# 虚调／尾跳形状钉：(函数, 助记符, 操作数子串)
SHAPE = [
    (0x6F1E6730, "call", "dword ptr [eax + 0x12c]"),
    (0x6F1E6760, "call", "dword ptr [eax + 0xb8]"),
    (0x6F1E67A0, "call", "dword ptr [eax + 0xb8]"),
    (0x6F1F7DB0, "call", "dword ptr [edx + 0x124]"),
    (0x6F1F8C40, "jmp", "0x6f76fa90"),
    (0x6F1F8C50, "jmp", "0x6f76fb40"),
    (0x6F76FB40, "jmp", "0x6f71d390"),
    (0x6F73F7A0, "call", "eax"),
    (0x6F6A6600, "call", "dword ptr [eax]"),
    (0x6F63D710, "call", "dword ptr [esi]"),
    (0x6F6337A0, "call", "dword ptr [eax + 0x10]"),
    (0x6F771F7A, "jmp", "dword ptr [0x6f94e424]"),
    (0x6F77212E, "jmp", "dword ptr [0x6f94e3d8]"),
    (0x6F771FB6, "jmp", "dword ptr [0x6f94e3fc]"),
    (0x6F704EE0, "call", "dword ptr [0x6f94e414]"),
    (0x6F14D8B0, "call", "dword ptr [0x6f94e8b0]"),
]


def dis_func(pe, va, max_insns=600):
    """从入口线性反汇编：遇 int3、或「ret 后紧跟 int3 填充／55 8B EC 序言／已知函数入口」即止；
    尾跳 thunk 只取首条。相邻函数间常有既无填充也无标准序言的叶函数，故另以「下一已知入口」为硬上界。"""
    off = pe.va2off(va)
    nxt = None
    for e in FUNC_ENTRIES:
        if e > va:
            nxt = e
            break
    limit = (nxt - va) if (nxt is not None and nxt - va <= 0x3000) else 0x1000
    code = pe.data[off:off + limit]
    out = []
    for ins in pe.md.disasm(code, va):
        if ins.mnemonic == "int3":
            break
        out.append(ins)
        if va in THUNKS:
            break
        if ins.mnemonic in ("ret", "retn"):
            k = ins.address - va + ins.size
            follow = code[k:k + 3]
            if follow[:1] == b"\xcc" or follow[:3] == b"\x55\x8b\xec" or (ins.address + ins.size) in FUNC_ENTRIES:
                break
        if len(out) >= max_insns:
            break
    return out


def calls_of(insns):
    out = []
    for i in insns:
        if i.mnemonic == "call" and re.fullmatch(r"0x[0-9a-f]+", i.op_str):
            out.append(int(i.op_str, 16))
    return out


def has_insn(insns, mnem, op_sub):
    return any(i.mnemonic == mnem and op_sub in i.op_str for i in insns)


def read_cstr(pe, va, maxlen=96):
    off = pe.va2off(va)
    if off is None:
        return None
    end = pe.data.find(b"\x00", off, off + maxlen)
    if end == -1:
        return None
    return pe.data[off:end].decode("latin1")


def parse_natives():
    text = open(os.path.join(ROOT, NATIVE_TABLE_REL), "r", encoding="utf-8").read()
    pat = re.compile(r'n\(\s*"([^"]+)",\s*"([^"]+)",\s*(0x[0-9a-fA-F_]+),\s*(true|false),?\s*\)', re.DOTALL)
    rows = {}
    for m in pat.finditer(text):
        rows[m.group(1)] = (m.group(2), int(m.group(3).replace("_", ""), 16))
    return rows


def rtti_name(pe, vt):
    """vtable-4 → COL → +0xc 类型描述符 → +8 类名串。"""
    col = pe.u32(vt - 4)
    td = pe.u32(col + 0xc)
    off = pe.va2off(td + 8)
    end = pe.data.find(b"\x00", off, off + 96)
    return pe.data[off:end].decode("ascii")


def refs_bytes(pe, val):
    """全镜像（文件背书节）内 u32==val 的全部出现位置。"""
    pat = struct.pack("<I", val & 0xFFFFFFFF)
    out = []
    for name, sva, vsize, raw, rsize in pe.secs:
        seg = pe.data[raw:raw + rsize]
        k = seg.find(pat)
        while k != -1:
            out.append((name, sva + k))
            k = seg.find(pat, k + 1)
    return out


# 指令级钉值：(VA, 「助记符 操作数」原文)。全部抄自本窗 capstone 线性反汇编读数。
INSN_PINS = [
    # ---- Q1 读侧 ----
    (0x6F1E5956, "lea ecx, [eax - 0x3000000]"), (0x6F1E595E, "add eax, 0xfd800000"),
    (0x6F1E5968, "and ecx, eax"), (0x6F1E59AF, "push 0"), (0x6F1E59B5, "call 0x6f76e560"),
    (0x6F052F3D, "cmp eax, 0x7f"), (0x6F052F40, "jae 0x6f052f46"), (0x6F052F60, "shr edx, cl"),
    (0x6F02F185, "comiss xmm0, xmm1"), (0x6F02F18A, "comiss xmm1, dword ptr [ecx]"),
    (0x6F02F1B1, "comiss xmm0, xmm1"), (0x6F02F1C2, "comiss xmm1, dword ptr [edx]"),
    (0x6F7231B6, "mulss xmm0, dword ptr [0x6f952108]"), (0x6F7231BE, "addss xmm0, dword ptr [0x6f950d88]"),
    (0x6F7231E0, "addss xmm0, dword ptr [0x6fa59550]"), (0x6F723203, "sar eax, 7"),
    (0x6F723206, "and eax, 0x7fff"), (0x6F72325B, "movzx eax, ax"), (0x6F723260, "ja 0x6f723293"),
    (0x6F723286, "mov eax, dword ptr [eax + ecx*4 + 4]"), (0x6F72328A, "and eax, 0x3ffff"),
    (0x6F723294, "or eax, 0xffffffff"),
    (0x6F727581, "movsx ecx, byte ptr [eax + ecx*4 + 8]"), (0x6F727586, "and ecx, 0xf"),
    (0x6F727589, "cmp ecx, dword ptr [edx + 0xf0]"), (0x6F727591, "mov eax, dword ptr [edx + 0xf4]"),
    (0x6F727599, "mov eax, dword ptr [eax + ecx*8]"),
    (0x6F7277A1, "movzx eax, byte ptr [eax + ecx*4 + 9]"), (0x6F7277A6, "and eax, 0x1f"),
    (0x6F726909, "cmp ecx, dword ptr [esi + 0xbc]"), (0x6F726914, "cmp eax, dword ptr [esi + 0xc0]"),
    (0x6F72694B, "movzx eax, byte ptr [eax + ecx*4 + 0xa]"), (0x6F726950, "and eax, 0xf"),
    (0x6F7329D9, "add eax, 2"), (0x6F7329E2, "sar eax, 2"),
    (0x6F765530, "mov eax, dword ptr [eax + ecx*4]"), (0x6F76553E, "cmovg eax, dword ptr [ebp - 4]"),
    (0x6F76E5B0, "cmovg edi, dword ptr [ebp + 8]"), (0x6F722F40, "cmp dword ptr [ecx], edx"),
    (0x6F722F45, "add ecx, 0x10"), (0x6F722F1D, "or eax, 0xffffffff"), (0x6F722F5E, "call 0x6f713e40"),
    # ---- Q1 写侧（刷涂核） ----
    (0x6F71BFD1, "cmp esi, 0x48544f4e"), (0x6F71BFDF, "movss xmm1, dword ptr [0x6f98e00c]"),
    (0x6F71C03A, "sub ecx, dword ptr [ebp + 0x10]"), (0x6F71C03D, "inc ecx"), (0x6F71C044, "cmovg edi, ecx"),
    (0x6F71C04E, "lea eax, [ecx - 1]"), (0x6F71C059, "cmovl edx, eax"), (0x6F71C060, "sub eax, ecx"),
    (0x6F71C066, "inc eax"), (0x6F71C06B, "cmovg edx, eax"), (0x6F71C081, "cmovl ecx, eax"),
    (0x6F71C086, "cmp dword ptr [ebp + 0x14], eax"), (0x6F71C08D, "sete al"),
    (0x6F71C1D5, "test al, 1"), (0x6F71C1D7, "jne 0x6f71c2d3"), (0x6F71C1FC, "call 0x6f771f7a"),
    (0x6F71C20B, "cmp eax, 1"), (0x6F71C20E, "jle 0x6f71c21c"), (0x6F71C210, "dec eax"),
    (0x6F71C218, "divss xmm1, xmm0"), (0x6F71C223, "comiss xmm1, dword ptr [0x6f950d8c]"),
    (0x6F71C22A, "ja 0x6f71c2cf"), (0x6F71C23E, "or word ptr [esp + 0x64], 0x40"),
    (0x6F71C246, "mov eax, 0xffbf"), (0x6F71C24D, "mov cl, byte ptr [esp + 0x60]"),
    (0x6F71C25A, "and al, 0xf"), (0x6F71C262, "cmp edx, -1"), (0x6F71C27A, "and cl, 0x1f"),
    (0x6F71C28D, "and al, 0x1f"), (0x6F71C295, "mov eax, 0xfffb"), (0x6F71C29A, "and word ptr [esp + 0x64], ax"),
    (0x6F71C2AD, "and esi, 0x3ffff"), (0x6F71C2B7, "call 0x6f7313d0"), (0x6F71C2C6, "call 0x6f722b90"),
    (0x6F71C309, "cmp dword ptr [0x6fbed448], 0"), (0x6F71C327, "or word ptr [eax + 0x4c], 8"),
    (0x6F71C337, "call 0x6f742250"), (0x6F71C3BC, "call 0x6f723780"), (0x6F71C3CB, "call 0x6f741c10"),
    (0x6F71C139, "sete al"),
    (0x6F7313F2, "call 0x6f742d40"), (0x6F7313F9, "je 0x6f731403"), (0x6F731403, "cmp dword ptr [ebp + 0x10], 0"),
    (0x6F731453, "push dword ptr [ebp + 0x14]"), (0x6F73145C, "call 0x6f73d960"),
    (0x6F73D98A, "mov dl, byte ptr [ecx + 0xb]"), (0x6F73D9A9, "mov byte ptr [esi + eax + 0xb], dl"),
    (0x6F73D9AD, "call 0x6f742890"), (0x6F73D9B4, "mov dword ptr [ebx + 0x938], 1"),
    (0x6F742D54, "test eax, 0x3ffff"), (0x6F742D6B, "test al, 0xf"), (0x6F742D7A, "test al, 0x1f"),
    (0x6F742D86, "cmp ax, word ptr [edi + 0xc]"), (0x6F742DF2, "test al, 0xf"), (0x6F742DF8, "test cl, 0xf0"),
    (0x6F742DFF, "test bl, 0xe0"),
    (0x6F7428BF, "test eax, 0x8017"), (0x6F7428C6, "or eax, 0x100"), (0x6F7428D5, "push 1"),
    (0x6F74290F, "or word ptr [eax + 0x4c], si"), (0x6F742918, "test esi, 0x8014"),
    (0x6F74293C, "call 0x6f75dc10"),
    (0x6F722BC3, "cvtdq2ps xmm4, xmm4"), (0x6F722BE6, "mulss xmm4, dword ptr [0x6f95d80c]"),
    (0x6F722C07, "addss xmm4, dword ptr [0x6f950d8c]"), (0x6F722C83, "call 0x6f722b10"),
    (0x6F722C9F, "imul ecx, ecx, 0x94"),
    (0x6F723892, "mov ecx, 0xfffb"), (0x6F7238A9, "and ax, cx"), (0x6F7238AE, "mov word ptr [ebp - 0x30], ax"),
    (0x6F7238BF, "call 0x6f7313d0"), (0x6F72386D, "push 0x10"),
    (0x6F14D8C5, "mov eax, 0x10"), (0x6F14D8BE, "mov eax, 0x12"), (0x6F14D8CC, "mov eax, 0x11"),
    (0x6F14D8D8, "mov ecx, 0xf000"), (0x6F14D8E5, "setne al"),
    # ---- Q2 ----
    (0x6F1E3BE6, "cmp eax, 7"), (0x6F1E3BE9, "ja 0x6f1e3c12"), (0x6F1E3BF2, "or al, 0xff"),
    (0x6F1E3BF6, "mov al, 2"), (0x6F1E3BFA, "mov al, 4"), (0x6F1E3BFE, "mov al, 8"),
    (0x6F1E3C02, "mov al, 0x10"), (0x6F1E3C06, "mov al, 0x20"), (0x6F1E3C0A, "mov al, 0x40"),
    (0x6F1E3C0E, "mov al, 0x80"), (0x6F1E3C12, "xor al, al"),
    (0x6F1E8443, "push 0"), (0x6F1E8450, "add esp, 4"), (0x6F1E8456, "movzx eax, al"),
    (0x6F1F6C65, "cmp dword ptr [ebp + 0x14], eax"), (0x6F1F6C68, "sete al"), (0x6F1F6C81, "call 0x6f030690"),
    (0x6F030EBC, "shl eax, 0x18"), (0x6F030E34, "mov dword ptr [ebx + 0xd4], esi"),
    (0x6F030E53, "cmovne esi, ecx"), (0x6F030E5F, "call 0x6f03eb50"), (0x6F030E66, "mov dword ptr [ebx + 0xd4], edi"),
    (0x6F0F5A96, "mov dword ptr [ebx + 0xa4], eax"), (0x6F0F5139, "and eax, dword ptr [ecx + 0xa4]"),
    (0x6F0F513F, "test eax, 0xff000000"), (0x6F0F5144, "jne 0x6f0f521b"), (0x6F0F514A, "and esi, 0xffffff"),
    (0x6F0F5150, "cmp esi, 0xffffff"), (0x6F0F5159, "mov eax, 1"), (0x6F0F520A, "mov dword ptr [ecx + 0xd0], 1"),
    (0x6F0F521C, "mov dword ptr [ecx + 0xd0], 1"), (0x6F0F5226, "xor eax, eax"),
    (0x6F0306B5, "add eax, 0x70"), (0x6F0306DC, "add eax, 0x6c"), (0x6F0306CB, "add eax, 0xfd800000"),
    (0x6F030737, "cmp eax, ecx"), (0x6F03073B, "cmp esi, dword ptr [ebx + 0x40]"),
    (0x6F030743, "mov dl, byte ptr [ebp + 8]"), (0x6F030746, "imul ecx, esi"), (0x6F030749, "add ecx, eax"),
    (0x6F03074B, "mov eax, dword ptr [ebx + 0x28]"), (0x6F03074E, "lea ecx, [eax + ecx*4]"),
    (0x6F030740, "push dword ptr [ebp + 0xc]"), (0x6F030751, "call 0x6f036e20"), (0x6F030765, "xor ecx, ecx"),
    (0x6F036E26, "test esi, esi"), (0x6F036E2C, "movzx edx, dl"), (0x6F036E2F, "shl edx, 0x18"),
    (0x6F036E32, "cmp dword ptr [ebp + 8], 0"), (0x6F036E3A, "and eax, 0xff000000"),
    (0x6F036E3F, "or eax, edx"), (0x6F036E43, "and ecx, 0xffffff"), (0x6F036E56, "and eax, ecx"),
    (0x6F036E58, "and eax, 0xff000000"), (0x6F036E5F, "and ecx, 0xffffff"),
    (0x6F107740, "mov eax, dword ptr [ecx + 0x24c]"), (0x6F053A98, "and esi, 0xff"),
    (0x6F053A9E, "sub esi, 0x7f"), (0x6F053B11, "or eax, 0x80000000"),
    # ---- Q3 形变 ----
    (0x6F76FCB3, "mov dword ptr [ebp - 0x38], 0x63726174"), (0x6F7700CC, "mov dword ptr [ebp - 0x3c], 0x72616e64"),
    (0x6F770212, "mov dword ptr [ebp - 0x3c], 0x72697070"), (0x6F76FFBC, "mov dword ptr [esp + 0x50], 0x6d767776"),
    (0x6F76DA81, "push 0x6f7707d0"), (0x6F76DA86, "push 0x63726174"), (0x6F76DA92, "push 0x6f770dd0"),
    (0x6F76DA97, "push 0x72697070"), (0x6F76DAA3, "push 0x6f770920"), (0x6F76DAA8, "push 0x6d767776"),
    (0x6F76DAB4, "push 0x6f770c20"), (0x6F76DAB9, "push 0x72616e64"),
    (0x6F725CAC, "cmp dword ptr [esi + 0x790], 0"), (0x6F725CB7, "push 0x120"), (0x6F725CC1, "push 0x30"),
    (0x6F725CCF, "call 0x6f70c9b0"), (0x6F725CD4, "mov dword ptr [esi + 0x790], eax"),
    (0x6F70C9ED, "mov dword ptr [ecx + 0x18], eax"),
    (0x6F73DF35, "shl ecx, 4"), (0x6F73DF38, "sub ecx, eax"), (0x6F73DF3D, "mov dword ptr [eax + ecx*8 + 0x5c], 1"),
    (0x6F73DF4B, "mov dword ptr [ecx + 0x60], eax"), (0x6F73DF51, "mov dword ptr [ecx + 0x64], eax"),
    (0x6F71D3A5, "cmp dword ptr [eax + 4], 0"), (0x6F71D3B4, "add ebx, 0x78"), (0x6F71D369, "mov dword ptr [eax + 4], 0"),
    (0x6F726550, "mov eax, dword ptr [ecx + 0x14]"), (0x6F726556, "mov dword ptr [ecx + 0x14], edx"),
    (0x6F712CE7, "mov eax, dword ptr [ecx + esi*8 + 4]"), (0x6F712D10, "subss xmm1, xmm2"),
    (0x6F712D30, "mulss xmm1, xmm0"), (0x6F712D96, "mulss xmm0, dword ptr [0x6fa580cc]"),
    (0x6F712DA0, "sub eax, edx"), (0x6F712DDB, "cmovg eax, ecx"), (0x6F712DE1, "cvttss2si eax, xmm0"),
    (0x6F712E11, "mulss xmm0, dword ptr [0x6fa580cc]"), (0x6F712E02, "cvttss2si ecx, xmm0"),
    (0x6F712E0E, "mov dword ptr [ebp - 0x6c], ecx"), (0x6F712E11, "mulss xmm0, dword ptr [0x6fa580cc]"),
    (0x6F712E19, "cvttss2si eax, xmm0"), (0x6F712E2E, "mulss xmm0, dword ptr [0x6f952108]"),
    (0x6F712E4A, "cvttss2si esi, xmm0"), (0x6F712E53, "sar edi, 0x1f"), (0x6F712E58, "and edi, dword ptr [ebp + 0x10]"),
    (0x6F712E90, "imul esi, ecx"), (0x6F712EF2, "mov dword ptr [ebp - 0x88], eax"), (0x6F712F01, "call 0x6f712b30"),
    (0x6F73FA29, "mulss xmm0, dword ptr [0x6f95668c]"), (0x6F73FA39, "add dword ptr [edi + 0x10], eax"),
    (0x6F73FB2E, "movss xmm1, dword ptr [0x6f950d8c]"), (0x6F73FB29, "call 0x6f7232a0"),
    (0x6F73FAFD, "cmp eax, dword ptr [esi + 0x34]"), (0x6F73FB17, "call 0x6f73f7a0"),
    (0x6F73FB1F, "mov dword ptr [esi + 0x48], eax"),
    (0x6F73F8A1, "and ecx, 0x7fc000"), (0x6F73F8B0, "and eax, 0x7fc000"), (0x6F73F8EF, "ja 0x6f73f9e6"),
    (0x6F73F8C9, "subss xmm2, xmm3"), (0x6F73F97E, "mov dword ptr [ebp - 0x28], eax"),
    (0x6F73F99E, "addss xmm1, xmm0"), (0x6F73F9AA, "divss xmm1, xmm0"), (0x6F73F9B3, "call eax"),
    (0x6F73F9C3, "mulss xmm0, dword ptr [ebp - 4]"), (0x6F73F9D0, "imul ecx, dword ptr [ebp - 0x14]"),
    (0x6F73F9E1, "movss dword ptr [eax + ecx*4], xmm0"), (0x6F73F80E, "ucomiss xmm2, xmm1"),
    (0x6F73F826, "call 0x6f71d360"),
    (0x6F7232B3, "mov dword ptr [edx + 4], 0"), (0x6F7232AF, "cmp dword ptr [edx + 8], 0"),
    (0x6F72330D, "and eax, 0x3fff"), (0x6F723312, "or eax, 0x22c000"), (0x6F723317, "shl eax, 9"),
    (0x6F723327, "subss xmm1, dword ptr [0x6fa59548]"), (0x6F72333B, "addss xmm0, dword ptr [0x6fa59544]"),
    (0x6F723343, "mulss xmm0, dword ptr [0x6f9618b0]"), (0x6F723350, "and esi, 0xffffc000"),
    (0x6F723356, "or eax, esi"), (0x6F723367, "push 1"), (0x6F72336D, "call 0x6f742890"),
    (0x6F77081B, "divss xmm3, dword ptr [esi + 8]"), (0x6F770820, "comiss xmm1, xmm3"),
    (0x6F770876, "mulss xmm3, dword ptr [0x6f950d88]"), (0x6F77087E, "mulss xmm3, dword ptr [0x6f95a588]"),
    (0x6F770889, "call 0x6f77212e"), (0x6F770894, "mulss xmm1, dword ptr [esi + 0xc]"),
    (0x6F77089E, "addss xmm1, dword ptr [esi + 0x18]"), (0x6F7708A8, "xorps xmm0, xmmword ptr [0x6f95a590]"),
    (0x6F7709B0, "comiss xmm0, dword ptr [esi + 0x1c]"), (0x6F7709BE, "divss xmm2, dword ptr [esi + 0x1c]"),
    (0x6F7709D0, "comiss xmm1, xmm0"), (0x6F770A0F, "divss xmm6, xmm0"), (0x6F770A8E, "comiss xmm0, xmm1"),
    (0x6F770A93, "fldz "), (0x6F770A9B, "divss xmm0, xmm1"), (0x6F770AB7, "mulss xmm0, dword ptr [0x6f95a588]"),
    (0x6F770AC3, "call 0x6f77212e"), (0x6F770AD5, "mulss xmm2, dword ptr [0x6f950d88]"),
    (0x6F770AF6, "comiss xmm2, xmm3"), (0x6F770AFF, "divss xmm2, dword ptr [0x6fa5a944]"),
    (0x6F770C78, "jbe 0x6f770c82"), (0x6F770CB2, "mov ecx, dword ptr [0x6fbc5fb0]"),
    (0x6F770CC3, "and eax, 0x7fffff"), (0x6F770CD0, "or eax, 0x3f800000"),
    (0x6F770CED, "subss xmm0, dword ptr [esp + 0x14]"), (0x6F770CFF, "comiss xmm1, xmm0"),
    (0x6F770D17, "divss xmm1, dword ptr [0x6fa5a948]"), (0x6F770D46, "divss xmm0, dword ptr [0x6fa5a944]"),
    (0x6F770E1C, "mulss xmm1, xmm3"), (0x6F770E2D, "mulss xmm0, xmm4"), (0x6F770E35, "comiss xmm2, xmm0"),
    (0x6F770E42, "divss xmm2, xmm3"), (0x6F770E63, "mulss xmm0, dword ptr [esi + 0x14]"),
    (0x6F770E68, "mulss xmm2, dword ptr [esi + 0x10]"), (0x6F770E74, "call 0x6f771fb6"),
    (0x6F770E79, "cmp dword ptr [esi + 0x1c], 0"), (0x6F770E85, "subss xmm1, dword ptr [esp + 0xc]"),
    (0x6F770E8F, "mulss xmm0, dword ptr [esi + 0xc]"), (0x6F770E94, "xorps xmm0, xmmword ptr [0x6f95a590]"),
    (0x6F770E9B, "mulss xmm0, xmm1"), (0x6F770EAF, "mov dword ptr [esp + 0xc], 0"),
    # ---- Q4 Widget ----
    (0x6F1E6742, "mov eax, dword ptr [0x6fbb81d4]"), (0x6F1E6751, "call dword ptr [eax + 0x12c]"),
    (0x6F1E6757, "mov eax, dword ptr [eax]"), (0x6F1E6783, "call dword ptr [eax + 0xb8]"),
    (0x6F1E678B, "call 0x6f03b720"), (0x6F1E6790, "mov eax, dword ptr [ebp - 0xc]"),
    (0x6F1E67D0, "mov eax, dword ptr [ebp - 8]"), (0x6F1F7DC3, "push dword ptr [ebp + 0xc]"),
    (0x6F1F7DC6, "call dword ptr [edx + 0x124]"),
    (0x6F1D180C, "test esi, esi"), (0x6F1D1854, "cmp dword ptr [eax + 0xc], 0x2b61676c"),
    (0x6F1D186F, "inc dword ptr [edi + 4]"),
    (0x6F67B322, "comiss xmm0, dword ptr [0x6fbb81d4]"), (0x6F67B32F, "cmova eax, edx"),
    (0x6F67B329, "lea ecx, [esi + 0x98]"), (0x6F67B333, "call 0x6f03afb0"), (0x6F67B33A, "call 0x6f6337a0"),
    (0x6F667A47, "add ecx, 0x98"), (0x6F667A4E, "call 0x6f03adf0"),
    (0x6F6A660F, "mov eax, dword ptr [edi + 0x64]"), (0x6F6A6612, "lea ecx, [edi + 0x60]"),
    (0x6F6A661B, "call dword ptr [eax]"), (0x6F6A6630, "comiss xmm0, dword ptr [ebp - 4]"),
    (0x6F6A665D, "comiss xmm0, dword ptr [ebp + 8]"), (0x6F6A666B, "comiss xmm0, dword ptr [ebp - 8]"),
    (0x6F6A666F, "jae 0x6f6a6678"), (0x6F6A6673, "call 0x6f6a3bb0"), (0x6F6A667A, "call 0x6f6337a0"),
    (0x6F63D724, "comiss xmm0, dword ptr [edx]"), (0x6F63D73C, "cmovbe eax, edx"),
    (0x6F63D72C, "lea ecx, [ebx + 0x54]"), (0x6F63D798, "call 0x6f63a1f0"),
    (0x6F6A4456, "mov ecx, dword ptr [ecx + 0x64]"), (0x6F63AAE6, "mov ecx, dword ptr [ecx + 0x58]"),
    (0x6F634DE6, "mov ecx, dword ptr [0x6fbb81d4]"), (0x6F636020, "ret 4"),
    (0x6F634E90, "xor eax, eax"), (0x6F668DA0, "lea eax, [ecx + 0x164]"),
    (0x6F6A44C0, "lea eax, [ecx + 0x70]"), (0x6F63AD90, "lea eax, [ecx + 0x64]"),
    (0x6F03B728, "mov dword ptr [esi + 8], 0"), (0x6F03B73C, "call 0x6f03d790"),
]

# emu 裁定补钉（probe_e0314_terrain_widget_emu.py 真字节对拍中逐条回 asm 裁定出的读法；2026-12-02）
EMU_PINS = [
    # Q1 默认变化权重抽取：表内联于 mgr+0xa0（+0xa4 计数、+0xa8 数据）；计数<8 只跳过 SIMD 段；r=1+rand()%(Σ−1)
    (0x6F71C800, "add ecx, 0xa0"), (0x6F71C806, "xor edx, edx"), (0x6F71C808, "call 0x6f7011a0"),
    (0x6F7011A8, "mov esi, dword ptr [ecx + 4]"), (0x6F7011B6, "test esi, esi"), (0x6F7011B8, "jle 0x6f70125d"),
    (0x6F7011BE, "cmp esi, 8"), (0x6F7011C1, "jb 0x6f70125d"), (0x6F7011C7, "mov edi, dword ptr [ecx + 8]"),
    (0x6F7012A9, "mov eax, 0x64"), (0x6F7012B0, "cmovl edx, eax"), (0x6F7012B8, "call 0x6f704ee0"),
    (0x6F7012D2, "cmp edi, edx"), (0x6F7012D4, "jle 0x6f7012e7"), (0x6F7012E7, "mov eax, dword ptr [ebx + eax*8]"),
    (0x6F704EF1, "call dword ptr [0x6f94e414]"), (0x6F704EF8, "idiv esi"), (0x6F704EFA, "lea eax, [edi + edx]"),
    # Q3 条目构造 FUN_6f712cb0：+0xc=sets（时长为负）；maxLoops=max(f14,1)；bounds 先回绕再钳
    (0x6F712DC5, "test ecx, ecx"), (0x6F712DCF, "sets al"), (0x6F712DDE, "mov dword ptr [ebp - 0x54], eax"),
    (0x6F712DEE, "sub edi, eax"), (0x6F712E9B, "jbe 0x6f712eca"), (0x6F712E5E, "cmp ecx, dword ptr [ebp + 0x10]"),
    (0x6F712E63, "sar ecx, 0x1f"), (0x6F712E6E, "cmp edx, eax"), (0x6F712E7C, "cmp esi, eax"),
    # Q3 逐帧 FUN_6f73fa20：间隔门（无符号比较）、回卷计次、start 修正、到期相位=1
    (0x6F73FA79, "cmp dword ptr [esi + 0x44], 0"), (0x6F73FA7D, "jbe 0x6f73fa91"), (0x6F73FA82, "cmp ebx, edx"),
    (0x6F73FA84, "jbe 0x6f73fa91"), (0x6F73FA8B, "jb 0x6f73fb36"), (0x6F73FACF, "comiss xmm0, xmm1"),
    (0x6F73FAD2, "jbe 0x6f73faf4"), (0x6F73FAD7, "subss xmm0, xmm1"), (0x6F73FADC, "comiss xmm0, xmm1"),
    (0x6F73FADF, "ja 0x6f73fad7"), (0x6F73FAEB, "cvttss2si eax, xmm2"), (0x6F73FAEF, "sub ecx, eax"),
    (0x6F73FB00, "jl 0x6f73fb0c"), (0x6F73FB02, "mov ebx, 1"), (0x6F73FB07, "movaps xmm0, xmm1"),
    (0x6F73FB24, "je 0x6f73fb2e"),
    # Q3 求值 FUN_6f73f7a0：淡出系数、到 1 即失活（lahf/test ah,0x44/jp）、径向门、淡出乘
    (0x6F73F7C0, "je 0x6f73f832"), (0x6F73F7CA, "je 0x6f73f80e"), (0x6F73F802, "divss xmm2, xmm0"),
    (0x6F73F806, "comiss xmm2, xmm1"), (0x6F73F809, "jb 0x6f73f80e"), (0x6F73F80B, "movaps xmm2, xmm1"),
    (0x6F73F814, "subss xmm0, xmm2"), (0x6F73F81E, "test ah, 0x44"), (0x6F73F821, "jp 0x6f73f832"),
    (0x6F73F888, "cmp dword ptr [esi + 0x20], 0"), (0x6F73F895, "je 0x6f73f8f8"), (0x6F73F8B5, "mulss xmm0, xmm0"),
    (0x6F73F8D6, "subss xmm2, dword ptr [esi + 0x24]"), (0x6F73F8DB, "subss xmm1, dword ptr [esi + 0x28]"),
    (0x6F73F8EC, "comiss xmm1, xmm0"), (0x6F73F9B9, "fstp dword ptr [ebp + 8]"), (0x6F73F9C1, "je 0x6f73f9c8"),
    # Q3 烘焙 FUN_6f7232a0 / 采样 FUN_6f725d00（只读本条目网格）/ 失活体 / 句柄查找 / 槽位复用
    (0x6F7232BA, "je 0x6f723397"), (0x6F72331D, "call 0x6f725d00"), (0x6F725D0A, "cmp esi, dword ptr [eax + 0x14]"),
    (0x6F725D37, "fld dword ptr [eax + ecx*4]"), (0x6F725D3E, "fldz "), (0x6F71D3A9, "je 0x6f71d3b3"),
    (0x6F71D3AE, "call 0x6f71d360"), (0x6F722A7B, "je 0x6f722a82"), (0x6F722A7D, "cmp dword ptr [ecx + esi], edi"),
    (0x6F722A80, "je 0x6f722a8d"), (0x6F712B49, "je 0x6f712b85"),
    # Q3 四高度函数的分支点
    (0x6F770823, "ja 0x6f77082a"), (0x6F770830, "ja 0x6f770835"), (0x6F770842, "jbe 0x6f770853"),
    (0x6F77085B, "jbe 0x6f770876"), (0x6F770868, "divss xmm2, xmm0"), (0x6F77086C, "subss xmm1, xmm2"),
    (0x6F770E31, "addss xmm0, xmm1"), (0x6F770E38, "jbe 0x6f770e42"), (0x6F770EAD, "ja 0x6f770eb7"),
    (0x6F770A13, "jbe 0x6f770a1a"), (0x6F770A18, "ja 0x6f770a24"), (0x6F770A1D, "jbe 0x6f770a36"),
    (0x6F770A22, "jbe 0x6f770a36"), (0x6F770A39, "jbe 0x6f770a40"), (0x6F770A3E, "ja 0x6f770a4a"),
    (0x6F770A43, "jbe 0x6f770a5c"), (0x6F770A48, "jbe 0x6f770a5c"), (0x6F770ABF, "cvtss2sd xmm0, xmm0"),
    (0x6F770AED, "mulss xmm0, xmm2"), (0x6F770B0F, "xorps xmm0, xmmword ptr [0x6f95a590]"), (0x6F770D52, "mulss xmm2, xmm3"),
    # Q3 建条目体：crater 相位键=duration/total；ripple 键 4/5=波数×π、键 7=limitNeg 原 dword；wave 方向符号翻转与总时长
    (0x6F76FBE0, "add edi, edx"), (0x6F76FBE4, "movd xmm1, edx"), (0x6F76FC12, "movss dword ptr [ebp + 0x14], xmm1"),
    (0x6F76FC22, "movss dword ptr [ebp + 0x18], xmm1"), (0x6F76FCDD, "call 0x6f76fb60"),
    (0x6F7701C7, "mulss xmm0, dword ptr [0x6f95a588]"), (0x6F7701E8, "mulss xmm0, dword ptr [0x6f95a588]"),
    (0x6F7701FF, "mov dword ptr [edi + 0x1c], eax"), (0x6F76FD81, "divss xmm2, xmm0"),
    (0x6F76FDC2, "xorps xmm2, xmmword ptr [0x6f95a590]"), (0x6F76FDE7, "addss xmm1, dword ptr [0x6f950d84]"),
    (0x6F76FE03, "mov eax, dword ptr [ebp + 0x18]"), (0x6F76FE49, "cvttss2si ecx, xmm0"), (0x6F76FE4D, "lea edx, [ecx + eax]"),
    (0x6F76FE74, "comiss xmm3, xmm0"), (0x6F76FE7D, "jbe 0x6f76fe84"), (0x6F76FE87, "comiss xmm0, xmm3"),
    (0x6F76FE99, "ja 0x6f76fe9e"), (0x6F76FFD0, "mov dword ptr [esp + 0x64], eax"), (0x6F76FBA4, "call 0x6f712cb0"),
    # Q4 生命链：致死门比较点、FloatMiniB 夹取、单位 delta 写链、×32 技巧
    (0x6F1E67C3, "call dword ptr [eax + 0xb8]"), (0x6F6A6620, "mov eax, dword ptr [0x6fb593e0]"), (0x6F6A6634, "jbe 0x6f6a6663"),
    (0x6F6A664B, "movss xmm0, dword ptr [0x6fb59398]"), (0x6F6A6661, "jbe 0x6f6a6678"), (0x6F63D745, "mov eax, dword ptr [0x6fb593e0]"),
    (0x6F63D759, "jbe 0x6f63d788"), (0x6F63D794, "jae 0x6f63d79d"), (0x6F41234F, "comiss xmm0, xmm1"),
    (0x6F412352, "jbe 0x6f41235e"), (0x6F412354, "mov eax, dword ptr [ecx + 8]"), (0x6F412365, "cmova edx, eax"),
    (0x6F03D7C6, "and ecx, 0x7f800000"), (0x6F03D7CC, "neg ecx"), (0x6F03D7CE, "sbb ecx, ecx"),
    (0x6F03D7D0, "add eax, 0x70"), (0x6F03D7D3, "and ecx, 0x2800000"), (0x6F03D7D9, "add ecx, dword ptr [ebp - 8]"),
    (0x6F03D7FD, "add eax, 0x6c"), (0x6F03D818, "mov ecx, dword ptr [0x6fbb81d4]"), (0x6F03D834, "mov dword ptr [eax + 8], ecx"),
    (0x6F03EC08, "lea edx, [ebx + 0x84]"), (0x6F03EC1A, "lea edx, [ebx + 0x80]"), (0x6F03EC2C, "lea edx, [ebx + 0x7c]"),
    (0x6F03EC47, "lea edx, [ebx + 0x78]"), (0x6F03AFFB, "comiss xmm0, xmm1"), (0x6F03AFFE, "ja 0x6f03b00c"),
    (0x6F03B009, "cmova ecx, eax"), (0x6F03B01B, "call 0x6f0528b0"), (0x6F03B023, "call 0x6f10e2c0"),
    (0x6F10E2C8, "call 0x6f10ea90"), (0x6F10E2DE, "call 0x6f0529d0"), (0x6F10E30C, "mov dword ptr [esi], eax"),
    (0x6F10E315, "call 0x6f10e820"), (0x6F10EAE4, "mov dword ptr [esi + 0x78], eax"), (0x6F10EAE7, "call 0x6f10d7e0"),
    (0x6F10D7EF, "call 0x6f108e40"), (0x6F10D7A4, "call 0x6f108e10"), (0x6F03AE0A, "call 0x6f10d790"),
    (0x6F03AE16, "call 0x6f0527e0"), (0x6F03AE22, "call 0x6f0529d0"), (0x6F03AE4A, "cmova ecx, eax"),
]
IAT_PINS = [  # (IAT 槽, dll, 名)：导入转跳目标
    (0x6F94E414, "MSVCR120.dll", "rand"), (0x6F94E424, "MSVCR120.dll", "_libm_sse2_sqrt_precise"),
    (0x6F94E3D8, "MSVCR120.dll", "_libm_sse2_cos_precise"), (0x6F94E3FC, "MSVCR120.dll", "_libm_sse2_sin_precise"),
]

CONST_PINS = [
    (0x6F952108, 0.0078125), (0x6F950D88, 0.5), (0x6FA59550, 65536.0), (0x6F98E00C, 64.0), (0x6F950D8C, 1.0),
    (0x6FA580CC, -0.0078125), (0x6FA59548, 6144.0), (0x6FA59544, 2048.0), (0x6F9618B0, 4.0), (0x6FA59554, 98304.0),
    (0x6F95A588, 3.1415927410125732), (0x6F9517A4, 0.8999999761581421), (0x6FA5A944, 0.10000002384185791),
    (0x6FA5A948, 0.19999998807907104), (0x6F97B49C, 0.800000011920929), (0x6F95AD98, 2.0), (0x6F95668C, 1000.0),
    (0x6F950D84, 0.0),
]

U32_PINS = [
    (0x6F95A590, 0x80000000), (0x6F95A894, 0x7FFFFFFF), (0x6FB593E0, 0x3ECCCCCD), (0x6FB59398, 0x3A83126F),
    (0x6F9517C0, 0), (0x6F9517C8, 0),
]

JUMP_TABLE_PINS = [(0x6F1E3C18, [0x6F1E3BF2, 0x6F1E3BF6, 0x6F1E3BFA, 0x6F1E3BFE, 0x6F1E3C02, 0x6F1E3C06,
                                 0x6F1E3C0A, 0x6F1E3C0E])]

CSTR_PINS = [
    (0x6FA58B58, "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\WorldEdit/CTerrain.cpp"),
    (0x6FA59270, "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\WorldEdit/CTerrainTextures.cpp"),
    (0x6F952094, "new"),
]

WIDGET_CLASSES = [
    ("CWidget", 0x6FA49F4C, ".?AVCWidget@@", {0x0B8: 0x6F634E90, 0x124: 0x6F636020, 0x12C: 0x6F634DE0}),
    ("CUnit", 0x6FA4A704, ".?AVCUnit@@", {0x0B8: 0x6F668DA0, 0x124: 0x6F67B310, 0x12C: 0x6F667A40}),
    ("CDestructable", 0x6FA4FFBC, ".?AVCDestructable@@", {0x0B8: 0x6F6A44C0, 0x124: 0x6F6A6600, 0x12C: 0x6F6A4450}),
    ("CItem", 0x6FA4A2EC, ".?AVCItem@@", {0x0B8: 0x6F63AD90, 0x124: 0x6F63D710, 0x12C: 0x6F63AAE0}),
]

TERRAIN_CLASSES = [  # RTTI 类型描述符（无虚表结构体）名钉
    (0x6FBB3C24, ".?AUTerrainDeformation@@"),
]


def pe_imports(pe):
    """IAT 槽 → (dll, 名)：按 PE 导入表走一遍（名项取名字串，序号项记 '#n'）。"""
    e_lfanew = struct.unpack_from("<I", pe.data, 0x3C)[0]
    imp_rva = struct.unpack_from("<I", pe.data, e_lfanew + 24 + 96 + 8)[0]
    out = {}
    p = pe.base + imp_rva
    while True:
        oft, _ts, _fc, name_rva, ft = struct.unpack_from("<IIIII", pe.data, pe.va2off(p))
        if not (oft or name_rva or ft):
            break
        dll = read_cstr(pe, pe.base + name_rva, 64)
        t, k = pe.base + (oft or ft), 0
        while True:
            v = pe.u32(t + 4 * k)
            if v == 0:
                break
            nm = "#%d" % (v & 0xFFFF) if v & 0x80000000 else read_cstr(pe, pe.base + v + 2, 64)
            out[pe.base + ft + 4 * k] = (dll, nm)
            k += 1
        p += 20
    return out


def insn_text(pe, va):
    off = pe.va2off(va)
    for ins in pe.md.disasm(pe.data[off:off + 16], va):
        return "%s %s" % (ins.mnemonic, ins.op_str)
    return None


def classify_ref(pe, site):
    """abs32 引用站读写分类（按前一至前四字节的操作码形）；返回 (R/W, 前缀 hex)。"""
    off = pe.va2off(site)
    b1 = pe.data[off - 1]
    b2 = pe.data[off - 2]
    b3 = pe.data[off - 3]
    b4 = pe.data[off - 4]
    modrm_abs = (b1 & 0xC7) == 0x05
    if b1 == 0xA3 or (b2 == 0xC7 and modrm_abs) or (b2 in (0x89, 0xFF) and modrm_abs) or (
        b2 in (0x29, 0x09, 0x31, 0x21, 0x19, 0x01, 0x11) and modrm_abs
    ) or (b4 == 0xF3 and b3 == 0x0F and b2 == 0x11 and modrm_abs) or (b3 == 0x66 and b2 == 0xC7 and modrm_abs):
        return "W", pe.data[off - 4:off].hex()
    return "R", pe.data[off - 4:off].hex()


def direct_refs(pe, va):
    """abs32 dword 与 E8/E9 rel32 两路直接引用计数（全文件背书节）。"""
    n = 0
    pat = struct.pack("<I", va)
    for name, sva, vsize, raw, rsize in pe.secs:
        seg = pe.data[raw:raw + rsize]
        k = seg.find(pat)
        while k != -1:
            n += 1
            k = seg.find(pat, k + 1)
        if name == ".text":
            for m in re.finditer(rb"[\xe8\xe9]", seg):
                k = m.start()
                if k + 5 > len(seg):
                    continue
                if (sva + k + 5 + struct.unpack_from("<i", seg, k + 1)[0]) & 0xFFFFFFFF == va:
                    n += 1
    return n


def main():
    write_mode = "--write" in sys.argv
    game_path = os.path.join(ROOT, GAME_DLL_REL)
    pe = PeImage(game_path)
    checks = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    lines = []
    lines.append("# E-0314 地形通行与形变 native 族＋Widget 生命与坐标 native 族 静态取证摘要")
    lines.append(f"Game.dll sha256: {pe.sha256}")
    chk("game_dll_sha256", pe.sha256 == EXPECTED_GAME_SHA256, pe.sha256)

    # ------------------------------------------------------------------
    # 0. 生效 common.j（War3Patch.mpq）与 16 条声明
    # ------------------------------------------------------------------
    mpq_root = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
    archs = [Arch(fn, pri, os.path.join(mpq_root, fn)) for fn, pri in CHAIN
             if os.path.exists(os.path.join(mpq_root, fn))]
    common = None
    src = None
    for a in archs:
        raw = read_mpq_file(a, COMMON_J_REL)
        if raw is not None:
            common, src = raw, a.label
            break
    cj_sha = hashlib.sha256(common).hexdigest() if common else ""
    lines.append(f"common.j 生效源: {src} sha256: {cj_sha} ({len(common) if common else 0} bytes)")
    chk("common_j_source", src == "War3Patch.mpq", str(src))
    text = common.decode("utf-8", "replace")
    decl = {}
    for m in re.finditer(r"^\s*native\s+(\w+)\s+takes\s+(.*?)\s+returns\s+(\S+)", text, re.M):
        decl[m.group(1)] = (m.group(2), m.group(3))
    pathing_consts = {m.group(1): m.group(2) for m in re.finditer(
        r"^\s*constant\s+pathingtype\s+(\w+)\s*=\s*ConvertPathingType\((\d+)\)", text, re.M)}

    # ------------------------------------------------------------------
    # 1. native 表与入口形状
    # ------------------------------------------------------------------
    rows = parse_natives()
    lines.append("\n## 1. 16 个 native：注册表行、common.j 声明、入口被调序列")
    for name, sig, va in NATIVES:
        chk(f"native_table_{name}", rows.get(name) == (sig, va), f"got={rows.get(name)}")
        d = decl.get(name)
        chk(f"common_j_decl_{name}", d is not None, "missing")
        if d:
            nparams = len([p for p in d[0].split(",") if p.strip()]) if d[0].strip() != "nothing" else 0
            sig_params = len(re.findall(r"[RIBH]", sig.split(")")[0][1:]))
            chk(f"common_j_arity_{name}", nparams == sig_params, f"common.j={nparams} sig={sig_params} :: {d[0]}")
        ins = dis_func(pe, va)
        got = calls_of(ins)
        exp = CALLS[va]
        chk(f"native_calls_{name}", got == exp,
            "got=%s exp=%s" % ([hex(x) for x in got], [hex(x) for x in exp]))
        head = "; ".join("%s %s" % (i.mnemonic, i.op_str) for i in ins[:3])
        lines.append(f"  0x{va:08x} {name:24s} {sig:34s} calls={[hex(x) for x in got]}")
        lines.append(f"      head: {head}")
        if d:
            lines.append(f"      common.j: native {name} takes {d[0]} returns {d[1]}")
    lines.append("  pathingtype 常量: " + ", ".join(f"{k}={v}" for k, v in pathing_consts.items()))
    chk("pathing_consts_8", len(pathing_consts) == 8 and pathing_consts.get("PATHING_TYPE_WALKABILITY") == "1"
        and pathing_consts.get("PATHING_TYPE_AMPHIBIOUSPATHING") == "7", str(pathing_consts))

    # ------------------------------------------------------------------
    # 2. 被调函数形状（调用目标序列＋虚调/尾跳）
    # ------------------------------------------------------------------
    lines.append("\n## 2. 被调函数调用目标序列")
    for fn, exp in sorted(CALLS.items()):
        got = calls_of(dis_func(pe, fn))
        chk(f"calls_0x{fn:08x}", got == exp,
            "got=%s exp=%s" % ([hex(x) for x in got], [hex(x) for x in exp]))
        lines.append(f"  0x{fn:08x} -> {[hex(x) for x in got]}")
    for fn, mnem, op in SHAPE:
        chk(f"shape_0x{fn:08x}_{op[-12:]}", has_insn(dis_func(pe, fn), mnem, op), f"{mnem} {op}")
    lines.append("  形状钉（虚调/尾跳/导入转跳）: " + "; ".join(f"0x{fn:x}:{m} {o}" for fn, m, o in SHAPE))

    # ------------------------------------------------------------------
    # 3. 指令级钉值
    # ------------------------------------------------------------------
    lines.append("\n## 3. 指令级钉值（%d 条；其中 emu 裁定补钉 %d 条）" % (len(INSN_PINS) + len(EMU_PINS), len(EMU_PINS)))
    bad = []
    for va, exp in INSN_PINS + EMU_PINS:
        got = insn_text(pe, va)
        if got != exp:
            bad.append(f"0x{va:08x} got='{got}' exp='{exp}'")
    chk("insn_pins_all", not bad, "; ".join(bad[:6]))
    lines.append("  全部一致" if not bad else "\n".join("  MISMATCH " + b for b in bad))

    # ------------------------------------------------------------------
    # 4. 数据钉值
    # ------------------------------------------------------------------
    lines.append("\n## 4. 常数、跳转表、分配标签")
    for va, exp in CONST_PINS:
        got = pe.f32(va)
        chk(f"f32_0x{va:08x}", got == exp, f"got={got!r} exp={exp!r}")
        lines.append(f"  [0x{va:08x}] = {got!r} (bits 0x{pe.u32(va):08x})")
    for va, exp in U32_PINS:
        chk(f"u32_0x{va:08x}", pe.u32(va) == exp, f"got=0x{pe.u32(va):08x}")
        lines.append(f"  [0x{va:08x}] = 0x{pe.u32(va):08x}")
    for base, exp in JUMP_TABLE_PINS:
        got = [pe.u32(base + 4 * i) for i in range(len(exp))]
        chk("jump_table_0x6f1e3c18", got == exp, f"got={[hex(x) for x in got]}")
        lines.append(f"  FUN_6f1e3be0 跳转表 0x{base:08x}: {[hex(x) for x in got]}")
    for va, exp in CSTR_PINS:
        got = read_cstr(pe, va, 140)
        chk(f"cstr_0x{va:08x}", got == exp, f"got={got!r}")
        lines.append(f"  [0x{va:08x}] = {got!r}")
    imp = pe_imports(pe)
    for slot, dll, name in IAT_PINS:
        got = imp.get(slot)
        chk(f"iat_0x{slot:08x}", got == (dll, name), f"got={got}")
        lines.append(f"  IAT [0x{slot:08x}] = {got[0] + '!' + got[1] if got else None}")

    # ------------------------------------------------------------------
    # 5. RTTI 与虚表槽
    # ------------------------------------------------------------------
    lines.append("\n## 5. Widget 四类 RTTI / vtable / 三槽目标")
    for cls, vt, rname, slots in WIDGET_CLASSES:
        got_name = rtti_name(pe, vt)
        chk(f"rtti_{cls}", got_name == rname, f"got={got_name!r}")
        for off, target in slots.items():
            chk(f"slot_{cls}_{off:03x}", pe.u32(vt + off) == target, f"got=0x{pe.u32(vt + off):08x}")
            lines.append(f"  {cls:14s} vt=0x{vt:08x} rtti={got_name} +0x{off:03x}=0x{pe.u32(vt + off):08x}")
    for td, rname in TERRAIN_CLASSES:
        off = pe.va2off(td + 8)
        end = pe.data.find(b"\x00", off, off + 64)
        got = pe.data[off:end].decode("ascii")
        chk(f"rtti_td_0x{td:08x}", got == rname, f"got={got!r}")
        lines.append(f"  TD 0x{td:08x} = {got}")

    # ------------------------------------------------------------------
    # 6. 致死门常数与写方普查；装载标志写方
    # ------------------------------------------------------------------
    lines.append("\n## 6. 致死门 DAT_6fb593e0 引用普查 / 装载标志 DAT_6fbed448 写方")
    gate_refs = refs_bytes(pe, 0x6FB593E0)
    gate_code = [a for s, a in gate_refs if s == ".text"]
    kinds = [classify_ref(pe, a)[0] for a in gate_code]
    chk("gate_refs_21", len(gate_refs) == 21, f"n={len(gate_refs)}")
    chk("gate_no_code_writer", "W" not in kinds, f"kinds={kinds}")
    lines.append(f"  DAT_6fb593e0 (=0.4f) 引用 {len(gate_refs)} 处，其中 .text {len(gate_code)} 处，读写分类 {sorted(set(kinds))}")
    for a in gate_code:
        k, pre = classify_ref(pe, a)
        lines.append(f"    0x{a:08x} {k} pre={pre}")
    n405 = len(refs_bytes(pe, 0x3ECF5C29))
    chk("no_0_405_constant", n405 == 0, f"n={n405}")
    lines.append(f"  0.405f (0x3ECF5C29) 在文件背书节内出现次数: {n405}")
    load_refs = [a for s, a in refs_bytes(pe, 0x6FBED448) if s == ".text"]
    kinds = [classify_ref(pe, a)[0] for a in load_refs]
    chk("load_flag_refs_41", len(load_refs) == 41, f"n={len(load_refs)}")
    chk("load_flag_single_writer", kinds.count("W") == 1, f"kinds={kinds}")
    wsite = [a for a, k in zip(load_refs, kinds) if k == "W"]
    lines.append(f"  DAT_6fbed448 .text 引用 {len(load_refs)} 处: R={kinds.count('R')} W={kinds.count('W')} "
                 f"写站={[hex(a) for a in wsite]}")
    if wsite:
        setter = wsite[0] - 2
        chk("load_flag_writer_is_setter", insn_text(pe, setter) == "mov dword ptr [0x6fbed448], ecx",
            insn_text(pe, setter))
        chk("load_flag_setter_no_direct_ref", direct_refs(pe, setter) == 0, f"n={direct_refs(pe, setter)}")
        lines.append(f"  唯一写站所在体 0x{setter:08x}（mov [0x6fbed448], ecx; ret）两路直接引用数=0")

    # ------------------------------------------------------------------
    # 汇总
    # ------------------------------------------------------------------
    passed = sum(1 for _, ok, _ in checks if ok)
    failed = sum(1 for _, ok, _ in checks if not ok)
    lines.append(f"\n## 自检结果: {passed}/{len(checks)} PASS (FAIL={failed})")
    for name, ok, detail in checks:
        if not ok:
            lines.append(f"  [FAIL] {name}: {detail}")

    out_text = "\n".join(lines) + "\n"
    sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"probe_e0314_terrain_widget_static: {passed}/{len(checks)} PASS, FAIL={failed}, sha256={sha}")
    if failed > 0:
        for name, ok, detail in checks:
            if not ok:
                print(f"  FAIL {name}: {detail}")
        sys.exit(1)

    if write_mode:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(out_text)
        print(f"WROTE {SUMMARY_OUT} ({len(out_text)} bytes, sha256={sha})")
    else:
        print("(dry run; add --write to write the summary)")


if __name__ == "__main__":
    main()


