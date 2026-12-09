# probe_e0300_splat_height_ev2.py -- SPLAT-HEIGHT-EV2（E-0300 增补十八，w44 第㊴轮，2026-12-09）
# 目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 面（增补十七未决清单可静态项清账；全部只读盘面＋真字节执行台；零 REA job／零 War3.exe／零 crates/）：
#   A 未决② FUN_6f725e80 分类体数据依赖：五体字节钉（5e80／742ac0／7231a0／5e50／72e140）＋
#     写方普查（+0x21e0／+0x9c4／+0x970 位 9）＋合成 w3e 经真装载器建地形后的决策表穷举＋四图分类普查
#   B 未决⑥ 四 4CC 键与四体职责：对账 E-0314 Q3（CTerrainDeformation）＋键→建体→求值间接调用链钉＋
#     求和站 FUN_6f727660 多条目向量（闭合 E-0314 U-W2）＋在档 E-0314 执行台探针 --check 复跑
#   C 未决⑤ FUN_6f368e90 内层分支：0x6f369044..0x6f36912d 段字节钉＋中段起跑五景＋[wf+0x330] 普查
#   D 未决⑦ 记录字节==装载器字节：合成流上执行真 FUN_6f733490，四图逐字节对拍打包模型（旧式／真式）
#     ＋尾站 FUN_6f73cd30 改写刻画＋增补十七 §C 读数在装载器真记录上复核
#   E 未决③ 置位站甲 0x6f392270 零引用面：三形全镜像扫描＋阳性对照＋孪生体扫描
# 台架：e0300_shev2_rig.py（Scanner／Emu／Loader／maps）；参考模型：e0300_shev2_models.py。
# 用法：python -I evidence/parsers/probe_e0300_splat_height_ev2.py <Game.dll> [--write <摘要> | --check <摘要>]
# 资产（MPQ/w3x）只在内存切片＋临时容器，进程退出前清理；不落资产。
import hashlib
import shutil
import struct
import subprocess
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
_here = Path(__file__).resolve().parent
sys.path.insert(0, str(_here))
import e0300_shev2_rig as R  # noqa: E402
import e0300_shev2_models as M  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
LINES = []
PASS_N = 0
FAIL_N = 0

FN_POINT_FOG = 0x6F725E80       # FUN_6f725e80(this, float* pos, int* out_bnd) → AL
FN_BIT9 = 0x6F742AC0            # FUN_6f742ac0(this) → ([this+0x970]>>9)&1
FN_CORNER_KEY = 0x6F7231A0       # FUN_6f7231a0(this, float* pos) → 角键或 −1
FN_CLASS = 0x6F725E50           # FUN_6f725e50(this, float* pos) → 4/2/1
FN_LAYER_GATE = 0x6F72E140      # FUN_6f72e140(this, col, row) → 类≠4
FN_DEFORM_SUM = 0x6F727660      # FUN_6f727660(deform, col, row) → 活跃形变高度和
FN_LAYER_SAMPLE = 0x6F725D00    # FUN_6f725d00(entry, col, row)
FN_FRAME_SYNC = 0x6F368E90      # CWorldFrameWar3 批量同步体
FN_ENUM_RECT = 0x6F02F3F0       # 空间矩形枚举器（ret 0x10）
FN_GATE_CALLBACK = 0x6F36F4C0   # 门开时逐对象回调
FN_FRAME_UPDATE = 0x6F368480    # CWorldFrameWar3::Update
FN_FRAME_CTOR = 0x6F35EFB0      # CWorldFrameWar3 ctor
FN_HEIGHT_THUNK = 0x6F727A80
FN_CORNER_CHAR = 0x6F726E80
FN_CORNER_KIND = 0x6F727010
FN_S_TYPE = 0x6F71CC30
FN_CLIFF_ADD = 0x6F726F10
FN_CELL_THUNK = 0x6F017BB0
CONST_CELL = 0x6FBEDE6C
FN_REG_TYPES = 0x6F76DA70       # 形变类型表注册（四键）
FN_TYPE_TABLE_ADD = 0x6F736200
FN_DEFORM_EVAL = 0x6F73F7A0     # 逐条目求值体（call eax 调高度函数）
STATION_A = 0x6F392270          # 置位站甲


def out(s):
    LINES.append(s)


def check(name, ok, detail=""):
    global PASS_N, FAIL_N
    if ok:
        PASS_N += 1
    else:
        FAIL_N += 1
    out(("[PASS] " if ok else "[FAIL] ") + name + (("  " + detail) if detail else ""))


def pin(sc, entry, table, nins=None):
    """字节钉：entry 线性反汇编里各地址指令文本恰为表值。返回 (ok, 缺项)。"""
    text = sc.text(entry)
    miss = ["0x%08x≠%s" % (a, text.get(a, "<无>")) for a, t in table.items() if text.get(a) != t]
    if nins is not None and len(text) != nins:
        miss.append("条数 %d≠%d" % (len(text), nins))
    return (not miss), miss


def mem_disp_disasm(sc, entry, disp):
    """函数体内内存操作数位移==disp 的指令（指令级）。"""
    md = sc.img.mdd
    o = sc.img.va2off(entry)
    hits = []
    for ins in md.disasm(sc.data[o:o + 0x800], entry):
        if ins.mnemonic == "int3":
            break
        for op in ins.operands:
            if op.type == R.X.X86_OP_MEM and op.mem.disp == disp:
                hits.append((ins.address, "%s %s" % (ins.mnemonic, ins.op_str)))
        if ins.mnemonic.startswith("ret"):
            break
    return hits


# ---------------- A 未决②：FUN_6f725e80 分类体数据依赖 ----------------

def part_a_static(sc):
    out("# Part A: 未决② FUN_6f725e80 分类体数据依赖（五体字节钉＋写方普查；静态）")
    ok, miss = pin(sc, FN_POINT_FOG, {
        0x6F725E91: "subss xmm0, dword ptr [0x6fb6a670]", 0x6F725EA3: "subss xmm0, dword ptr [0x6fb6a670]",
        0x6F725EBE: "call 0x6f7231a0", 0x6F725EC5: "cmp ebx, -1",
        0x6F725ED5: "mov esi, dword ptr [edi + 0xb4]", 0x6F725EE0: "div ecx", 0x6F725EEA: "cmp ecx, esi",
        0x6F725EEE: "cmp eax, dword ptr [edi + 0xb8]", 0x6F725EF6: "cmp dword ptr [edi + 0x21e0], 0",
        0x6F725EFF: "mov eax, dword ptr [edi + 0xe4]", 0x6F725F0E: "test byte ptr [eax + ecx*4 + 0xc], 0xc0",
        0x6F725F25: "mov dword ptr [eax], esi", 0x6F725F29: "call 0x6f742ac0",
        0x6F725F4F: "add eax, dword ptr [edi + 0x9c4]", 0x6F725F57: "mov al, byte ptr [eax + ecx]",
        0x6F725F68: "ret 8"}, 84)
    check("A1 FUN_6f725e80（84 条）：x/y 各减 [0x6fb6a670]=64.0f → 6f7231a0 取角键 → ÷([this+0xb4]+1) 得 (行,列) → "
          "界 [this+0xb4]/[this+0xb8] → 边界=[this+0x21e0]≠0 ∧ ([[this+0xe4]+键·0x1c+0xc]&0xc0)≠0 → 位 9 门 6f742ac0 "
          "→ AL=[[this+0x9c4]+W·行+列]", ok and sc.f32(0x6FB6A670) == 64.0, "; ".join(miss))
    ok, miss = pin(sc, FN_BIT9, {
        0x6F742AC0: "mov eax, dword ptr [ecx + 0x970]", 0x6F742AC6: "shr eax, 9",
        0x6F742AC9: "and eax, 1", 0x6F742ACC: "ret"}, 4)
    check("A2 FUN_6f742ac0 = ([this+0x970]>>9)&1（位 9 读体，4 条）", ok, "; ".join(miss))
    ok, miss = pin(sc, FN_CORNER_KEY, {
        0x6F7231AE: "subss xmm0, dword ptr [edi + 0xc8]", 0x6F7231B6: "mulss xmm0, dword ptr [0x6f952108]",
        0x6F7231BE: "addss xmm0, dword ptr [0x6f950d88]", 0x6F7231F2: "subss xmm0, dword ptr [edi + 0xc4]",
        0x6F7231FD: "mov esi, dword ptr [edi + 0xb4]", 0x6F723203: "sar eax, 7", 0x6F723206: "and eax, 0x7fff",
        0x6F72325B: "movzx eax, ax", 0x6F72325E: "cmp edx, esi", 0x6F723260: "ja 0x6f723293",
        0x6F723265: "cmp ecx, dword ptr [edi + 0xb8]", 0x6F72326B: "ja 0x6f723293",
        0x6F72326D: "lea eax, [esi + 1]", 0x6F72327E: "mov eax, dword ptr [edi + 0xe4]",
        0x6F723286: "mov eax, dword ptr [eax + ecx*4 + 4]", 0x6F72328A: "and eax, 0x3ffff",
        0x6F723294: "or eax, 0xffffffff", 0x6F723299: "ret 4"}, 66)
    consts = (sc.f32(0x6F952108), sc.f32(0x6F950D88), sc.f32(0x6FA59550))
    check("A3 FUN_6f7231a0（66 条）：原点 [this+0xc8]/[+0xc4]、1/128、+0.5、魔数 65536.0 就近偶取整、"
          "无符号界 [this+0xb4]/[this+0xb8]、返回 [[this+0xe4]+idx·28+4]&0x3ffff（常量 %r/%r/%r）" % consts,
          ok and consts == (0.0078125, 0.5, 65536.0), "; ".join(miss))
    ok, miss = pin(sc, FN_CLASS, {
        0x6F725E58: "call 0x6f725e80", 0x6F725E5D: "cmp al, 0x40", 0x6F725E61: "mov eax, 4",
        0x6F725E6A: "mov cl, 0xc0", 0x6F725E6C: "cmp cl, al", 0x6F725E6E: "sbb eax, eax",
        0x6F725E70: "add eax, 2", 0x6F725E74: "ret 4"}, 16)
    check("A4 FUN_6f725e50（16 条）：AL<0x40 ⇒ 4；否则 2−(0xc0<AL) ⇒ [0x40,0xc0]→2、>0xc0→1", ok, "; ".join(miss))
    ok, miss = pin(sc, FN_LAYER_GATE, {
        0x6F72E148: "mov eax, dword ptr [edx + 0xb4]", 0x6F72E14E: "cmp dword ptr [ebp + 8], eax",
        0x6F72E151: "ja 0x6f72e203", 0x6F72E15A: "cmp ecx, dword ptr [edx + 0xb8]",
        0x6F72E176: "mov eax, dword ptr [edx + 0xe4]", 0x6F72E181: "and eax, 0x3fff",
        0x6F72E186: "or eax, 0x22c000", 0x6F72E18B: "shl eax, 9", 0x6F72E196: "and eax, 0x7fc000",
        0x6F72E1BC: "subss xmm0, dword ptr [0x6fa59554]", 0x6F72E1E1: "subss xmm0, dword ptr [0x6fa59548]",
        0x6F72E1EE: "call 0x6f725e50", 0x6F72E1F5: "cmp eax, 4", 0x6F72E1F8: "setne cl",
        0x6F72E203: "mov eax, 1", 0x6F72E200: "ret 8"}, 54)
    consts = (sc.f32(0x6FA59554), sc.f32(0x6FA59548))
    check("A5 FUN_6f72e140（54 条）：界 col>[+0xb4] ∨ row>[+0xb8] ⇒ 1；记录 dword0 解 (x−98304, y−98304, z−6144) "
          "→ FUN_6f725e50 → 类≠4（常量 %r/%r）" % consts, ok and consts == (98304.0, 6144.0), "; ".join(miss))
    bad = {}
    for name, entry in (("6f725e80", FN_POINT_FOG), ("6f742ac0", FN_BIT9), ("6f7231a0", FN_CORNER_KEY),
                        ("6f725e50", FN_CLASS), ("6f72e140", FN_LAYER_GATE), ("6f727660", FN_DEFORM_SUM)):
        h = [x for d in (0x100, 0x104) for x in mem_disp_disasm(sc, entry, d)]
        if h:
            bad[name] = h
    check("A6 增补十七 §F② 所记「+0x100/+0x104 块表」不在本链：六体（5e80/742ac0/7231a0/5e50/72e140/727660）"
          "体内位移 0x100/0x104 指令级命中数=0（块表属增补十六 §B5 FUN_6f721b70）", not bad, "%s" % bad)
    h21e0 = sc.disp_hits(0x6F70B000, 0x6F750000, 0x21E0)
    got = {(a, t) for a, t, _f in h21e0}
    want = {(0x6F70C72D, "mov dword ptr [ebx + 0x21e0], 1"), (0x6F725EF6, "cmp dword ptr [edi + 0x21e0], 0"),
            (0x6F727342, "cmp dword ptr [esi + 0x21e0], 0"), (0x6F7273C7, "cmp dword ptr [esi + 0x21e0], 0"),
            (0x6F73D8B6, "cmp dword ptr [ecx + 0x21e0], eax"), (0x6F73D8BE, "mov dword ptr [ecx + 0x21e0], eax")}
    ok, miss = pin(sc, 0x6F73D8B0, {
        0x6F73D8B6: "cmp dword ptr [ecx + 0x21e0], eax", 0x6F73D8BC: "je 0x6f73d8c9",
        0x6F73D8BE: "mov dword ptr [ecx + 0x21e0], eax", 0x6F73D8C4: "call 0x6f73ede0", 0x6F73D8CA: "ret 4"}, 9)
    check("A7 [+0x21e0] 读法：地形带 0x6f70b000..0x6f750000 指令级位移普查恰 6 站＝ctor 置 1（0x6f70c72d）／本链 1 读（0x6f725ef6）"
          "／FUN_6f727210 2 读／setter FUN_6f73d8b0 比较＋写（变更即 FUN_6f73ede0 全块标脏）",
          got == want and ok, "got=%s %s" % (sorted("%x" % a for a, _t in got), miss))
    h9c4 = sc.disp_hits(0x6F70B000, 0x6F750000, 0x9C4)
    writes = [(a, t) for a, t, _f in h9c4 if t.startswith("mov dword ptr") and t.endswith(", 0")]
    check("A8 [+0x9c4] 普查：地形带指令级恰 7 站，直接写仅 ctor 清 0（0x6f70c4f9），其余 6 站全为读"
          "（指针的非零写不在直接位移形内——运行期分配方沿留）", len(h9c4) == 7 and writes == [(0x6F70C4F9, "mov dword ptr [ebx + 0x9c4], 0")],
          "n=%d writes=%s" % (len(h9c4), ["%x" % a for a, _t in writes]))
    ok, miss = pin(sc, 0x6F76F4A0, {
        0x6F76F4AD: "or dword ptr [eax + 0x970], 0x200", 0x6F76F4C4: "and dword ptr [eax + 0x970], 0xfffffdff",
        0x6F76F4BE: "call 0x6f732820", 0x6F76F4D5: "call 0x6f732820"}, 16)
    callers = [site for _tag, site in sc.e8e9_sites(0x6F76F4A0)]
    ok2, miss2 = pin(sc, 0x6F231D90, {
        0x6F231DBC: "mov dword ptr [edi + 0x10], esi", 0x6F231DFB: "call 0x6f76f4a0",
        0x6F231E0F: "call 0x6f76f4a0", 0x6F231DF6: "mov ecx, 1", 0x6F231E0D: "xor ecx, ecx"}, 52)
    ok3, miss3 = pin(sc, 0x6F1E0BA0, {0x6F1E0BB1: "call 0x6f231d90", 0x6F1E0BB7: "ret"}, 9)
    ok4, miss4 = pin(sc, 0x6F1E7970, {0x6F1E7978: "mov eax, dword ptr [eax + 0x10]", 0x6F1E797B: "ret"}, 4)
    check("A9 [+0x970] 位 9 写方＝布尔 setter FUN_6f76f4a0（真 ⇒ or 0x200／假 ⇒ and ~0x200，各随 FUN_6f732820(0x200)）；"
          "其 9 个调用站=%s；FogMaskEnable(0x6f1e0ba0)→FUN_6f231d90（[fog+0x10]=flag；两臂调 0x6f76f4a0(1/0)），"
          "IsFogMaskEnabled 读 [fog+0x10]；ctor 值 0x7d91 位 9=0"
          % ["0x%08x" % s for s in callers],
          ok and ok2 and ok3 and ok4 and len(callers) == 9
          and sc.bytes(0x6F70C64F, 10).hex() == "c78370090000917d0000",
          "%s %s %s %s" % (miss, miss2, miss3, miss4))
    pairs = [("FUN_6f725e80", FN_POINT_FOG), ("FUN_6f725e50", FN_CLASS), ("FUN_6f72e140", FN_LAYER_GATE),
             ("FUN_6f742ac0", FN_BIT9), ("FUN_6f727660", FN_DEFORM_SUM)]
    sites = {name: ["0x%08x" % s for _t, s in sc.e8e9_sites(t)] for name, t in pairs}
    hosts = {name: sorted({"0x%08x" % h if h else "?" for _t, s in sc.e8e9_sites(t) for h in [sc.host_of(s)]})
             for name, t in pairs}
    check("A10 调用面（字节级 E8/E9；括号内为站点宿主函数）：5e80←[6f725da6, 6f725e58]；5e50←[6f72e1ee, 6f74262c, 6f75dce3]；"
          "72e140←仅 6f727670；742ac0←[6f725f29, 6f72caac, 6f74035a]；727660←[6f727a69, 6f72f889]（宿主＝逐顶点迷雾色 6f725d90／"
          "分类门 6f72e140／角高三位门 6f7279d0〔thunk 6f727a80 的尾跳目标〕／水顶点 6f72f790）  hosts=%s"
          % {k: sorted(v) for k, v in hosts.items()},
          sites == {"FUN_6f725e80": ["0x6f725da6", "0x6f725e58"],
                    "FUN_6f725e50": ["0x6f72e1ee", "0x6f74262c", "0x6f75dce3"],
                    "FUN_6f72e140": ["0x6f727670"], "FUN_6f742ac0": ["0x6f725f29", "0x6f72caac", "0x6f74035a"],
                    "FUN_6f727660": ["0x6f727a69", "0x6f72f889"]}
          and hosts["FUN_6f725e80"] == ["0x6f725d90", "0x6f725e50"] and hosts["FUN_6f725e50"][0] == "0x6f72e140"
          and hosts["FUN_6f72e140"] == ["0x6f727660"] and hosts["FUN_6f742ac0"][0] == "0x6f725e80"
          and hosts["FUN_6f727660"] == ["0x6f7279d0", "0x6f72f790"], "%s" % sites)


# ---------------- 真装载器建出的地形视图（供 A/B/D 执行台节共用） ----------------

class TerrainView:
    """包一层真装载器建出的 CTerrain：挂合成迷雾字节网格 [+0x9c4]、清形变容器 [+0x790]，提供模型读数。"""

    def __init__(self, e, res):
        self.e = e
        self.m = e.m
        self.terrain = res["terrain"]
        self.base = res["base"]
        self.W = res["W"]
        self.H = res["H"]
        self.n = res["n"]
        self.gb = bytearray((self.W + 2) * (self.H + 2))
        self.grid = e.alloc(len(self.gb))
        e.w32(self.terrain + 0x9C4, self.grid)
        e.w32(self.terrain + 0x790, 0)

    def rec(self, idx):
        return self.m.r(self.base + 28 * idx, 28)

    def set_grid(self, fn):
        self.gb = bytearray((fn(i) & 0xFF) for i in range(len(self.gb)))
        self.e.w(self.grid, bytes(self.gb))

    def set_flag(self, v):
        self.e.w32(self.terrain + 0x21E0, v)

    def set_bit9(self, v):
        cur = self.m.r32(self.terrain + 0x970)
        self.e.w32(self.terrain + 0x970, (cur & ~0x200) | (0x200 if v else 0))

    def set_rec12(self, idx, v):
        self.e.w(self.base + 28 * idx + 12, bytes([v & 0xFF]))

    def T(self, flag, bit9):
        m, base = self.m, self.base
        return {
            "origin_x": m.rf(self.terrain + 0xC8), "origin_y": m.rf(self.terrain + 0xC4),
            "W": self.W, "H": self.H, "flag": flag, "bit9": bit9,
            "rec12": lambda idx: m.r(base + 28 * idx + 12, 1)[0],
            "grid": lambda i: self.gb[i],
            "rec0": lambda idx: m.r32(base + 28 * idx),
            "key_of_idx": lambda idx: m.r32(base + 28 * idx + 4),
        }

    def gate_real(self, col, row):
        return self.e.call(FN_LAYER_GATE, (col, row), ecx=self.terrain)[0]

    def class_real(self, x, y):
        pos = self.e.alloc(12)
        self.e.wf(pos, x, y, 0.0)
        return self.e.call(FN_CLASS, (pos,), ecx=self.terrain)[0]

    def fog_real(self, x, y, out_ptr=0):
        pos = self.e.alloc(12)
        self.e.wf(pos, x, y, 0.0)
        return self.e.call(FN_POINT_FOG, (pos, out_ptr), ecx=self.terrain)[0]


def make_w3e(w, h, cx, cy, tiles, n_ts, ver=11):
    ids = b"LgrsKptrCdrtVgrs"[:4 * n_ts]
    b = (b"W3E!" + struct.pack("<I", ver) + b"A" + struct.pack("<I", 1) + struct.pack("<I", n_ts) + ids
         + struct.pack("<I", 1) + b"CLdi" + struct.pack("<II", w, h) + struct.pack("<ff", cx, cy))
    for t in tiles:
        b += struct.pack("<HHBBB", *t)
    return b


def synth_tiles():
    """6×6 合成 tile 表：高度 8192+32·k；water/cliff 字与 flag 字铺满边界位（0x4000→rec[0xc] 0x80、flag 0x80→0x40）、
    钳制位（低半字节 ≥ n_ts=2）与四个过渡位。"""
    tiles = []
    for idx in range(36):
        sa = 8192 + 32 * (idx % 5)
        sb = (0x4000 if idx % 3 == 0 else 0) | (0x2000 if idx % 7 == 0 else 0) | (idx % 4)
        fb = ((idx * 5) % 16) | (0x10 if idx % 2 else 0) | (0x20 if idx % 3 == 1 else 0) \
            | (0x40 if idx % 5 == 0 else 0) | (0x80 if idx % 4 == 2 else 0)
        tiles.append((sa, sb, fb, idx % 256, (idx * 7) % 256))
    return tiles


def part_a_emu(ldres_real, synth):
    out("# Part A（续）：决策表穷举＋四图分类普查（真字节 FUN_6f725e50／6f72e140 对拍模型；地形＝真装载器建出）")
    ld, sres, stiles = synth
    sv = TerrainView(ld.e, sres)
    bad = []
    cases = 0
    grids = (0x00, 0x3F, 0x40, 0x7F, 0xC0, 0xC1, 0xFF)
    flags = (0x00, 0x40, 0x80, 0xC0)
    for bit9 in (0, 1):
        sv.set_bit9(bit9)
        for flag in (0, 1):
            sv.set_flag(flag)
            for g in grids:
                sv.set_grid(lambda i, g=g: g)
                for rf in flags:
                    for idx in range(sv.n):
                        sv.set_rec12(idx, rf)
                        T = sv.T(flag, bit9)
                        col, row = idx % (sv.W + 1), idx // (sv.W + 1)
                        x, y = M.corner_world(T["rec0"](idx))
                        got_cls = sv.class_real(x, y)
                        got_gate = sv.gate_real(col, row)
                        al, _b = M.fog_al(M.f32(x - 64.0), M.f32(y - 64.0), T)
                        want_cls = M.class_of(al)
                        want_gate = M.gate_model(col, row, T)
                        cases += 1
                        if got_cls != want_cls or got_gate != want_gate:
                            bad.append((bit9, flag, g, rf, idx, got_cls, want_cls, got_gate, want_gate))
    check("A11 决策表穷举（合成 6×6 w3e 经真装载器建地形，原点取非 128 倍数 100.5/−77.25）：位 9×[0x21e0]×格值 7 档×rec[0xc] 高 2 位 4 态"
          "×36 角＝%d 例，真字节 FUN_6f725e50 类与 FUN_6f72e140 门对拍模型不符=%d" % (cases, len(bad)), not bad, "%s" % bad[:4])
    # 直接向量：界外／末行末列／出参语义
    sv.set_bit9(1)
    sv.set_flag(1)
    sv.set_grid(lambda i: 0x5A)
    far = sv.fog_real(1.0e6, 1.0e6)
    neg = sv.fog_real(-1.0e6, 0.0)
    o1 = ld.e.alloc(4)
    ld.e.w32(o1, 0x55555555)
    W, H = sv.W, sv.H
    last_col = M.corner_world(sv.m.r32(sv.base + 28 * (W)))       # (col=W,row=0)
    bnd_idx = (W + 1) * 2 + 2
    x, y = M.corner_world(sv.m.r32(sv.base + 28 * bnd_idx))
    sv.set_rec12(bnd_idx, 0x40)
    v_b = sv.fog_real(x, y, o1)
    b_val = ld.e.r32(o1)
    sv.set_rec12(bnd_idx, 0x00)
    ld.e.w32(o1, 0x55555555)
    v_nb = sv.fog_real(x, y, o1)
    nb_val = ld.e.r32(o1)
    check("A12 FUN_6f725e80 向量：远处/负坐标 ⇒ 角键 −1 ⇒ 0x%08x／0x%08x；AL 取格值 0x%02x；出参非空时写边界旗（rec[0xc]&0xc0≠0 ⇒ %d，"
          "否则 %d），指针为 0 时不写" % (far, neg, v_b & 0xFF, b_val, nb_val),
          far == 0xFFFFFFFF and neg == 0xFFFFFFFF and (v_b & 0xFF) == 0x5A and b_val == 1 and nb_val == 0
          and (v_nb & 0xFF) == 0x5A and last_col is not None, "")
    # 末行／末列恒 0xff（界 [this+0xb4]/[this+0xb8]）
    edge = []
    for col, row in ((W, 0), (0, H), (W, H)):
        x, y = M.corner_world(sv.m.r32(sv.base + 28 * ((W + 1) * row + col)))
        edge.append(sv.class_real(x, y))
    check("A13 末列/末行角（列=W 或 行=H）在 FUN_6f725e80 内走 0x6f725f60 臂 ⇒ AL=0xff ⇒ 类 1 ⇒ 门=1：%s" % edge,
          edge == [1, 1, 1] and sv.gate_real(W, 0) == 1 and sv.gate_real(0, H) == 1, "")
    # 四图分类普查（地形＝真装载器建出；记录为装载器主循环真字节）
    for disp, res in ldres_real:
        v = TerrainView(res[0].e, res[1])
        n, W, H = v.n, v.W, v.H
        n_edge = (H + 1) + (W + 1) - 1
        c40 = c80 = cc0 = n_bnd_in = 0
        for idx in range(n):
            b12 = v.rec(idx)[12]
            in_range = (idx % (W + 1) < W) and (idx // (W + 1) < H)
            c40 += 1 if b12 & 0x40 else 0
            c80 += 1 if b12 & 0x80 else 0
            cc0 += 1 if b12 & 0xC0 else 0
            n_bnd_in += 1 if (b12 & 0xC0) and in_range else 0
        regimes = (
            (0, 0, lambda i: 0),
            (0, 1, lambda i: 0x00),
            (0, 1, lambda i: 0xFF),
            (1, 0, lambda i: 0x3F),
            (1, 0, lambda i: 0x40),
            (1, 1, lambda i: (i * 37) & 0xFF),
        )
        counts = []
        pers = 0
        for bit9, flag, gfn in regimes:
            v.set_bit9(bit9)
            v.set_flag(flag)
            v.set_grid(gfn)
            T = v.T(flag, bit9)
            cnt = mcnt = 0
            for row in range(H + 1):
                for col in range(W + 1):
                    g = v.gate_real(col, row)
                    mg = M.gate_model(col, row, T)
                    cnt += g
                    mcnt += mg
                    pers += 1 if g != mg else 0
            counts.append((cnt, mcnt))
        r0, r2, r4 = counts[0][0], counts[2][0], counts[4][0]
        check("A14 %s 分类普查（%d 角，W=%d H=%d）：六制门=1 角数（真字节,模型）=%s；逐角不符=%d；"
              "期望 末行末列=%d、R2=末行末列+域内边界角、R4=全角" % (disp, n, W, H, counts, pers, n_edge),
              all(a == b for a, b in counts) and pers == 0 and r0 == n_edge and r4 == n and r2 == n_edge + n_bnd_in,
              "n_edge=%d n_bnd_in=%d r0=%d r2=%d r4=%d" % (n_edge, n_bnd_in, r0, r2, r4))
        out("  [CENSUS] %s 装载器真记录 rec[0xc]：位6(=flag&0x80)=%d 位7(=water&0x4000)=%d 任一=%d（域内=%d；旧模型 0xf0 基底下任一恒=%d）"
            % (disp, c40, c80, cc0, n_bnd_in, n))


# ---------------- B 未决⑥：四 4CC 键与四体职责（对账 E-0314 Q3） ----------------

FN_CRATER, FN_RIPPLE, FN_WAVE, FN_RANDOM = 0x6F7707D0, 0x6F770DD0, 0x6F770920, 0x6F770C20
KEY_CRATER, KEY_RIPPLE, KEY_WAVE, KEY_RANDOM = 0x63726174, 0x72697070, 0x6D767776, 0x72616E64
TD_DEFORM = 0x6FBB3C24               # RTTI 类型描述符 .?AUTerrainDeformation@@
E0314_EMU_SUMMARY_SHA = "68f2acc06ce01ff5c8407f1045c61d9486c58218f5e97756ba1cd0f48ce9d093"


def part_b_static(sc):
    out("# Part B: 未决⑥ 四 4CC 键与四体职责（对账 E-0314 Q3 CTerrainDeformation；静态钉）")
    ok, miss = pin(sc, FN_REG_TYPES, {
        0x6F76DA73: "call 0x6f771060", 0x6F76DA7A: "call 0x6f725ca0",
        0x6F76DA81: "push 0x6f7707d0", 0x6F76DA86: "push 0x63726174", 0x6F76DA8D: "call 0x6f736200",
        0x6F76DA92: "push 0x6f770dd0", 0x6F76DA97: "push 0x72697070", 0x6F76DA9E: "call 0x6f736200",
        0x6F76DAA3: "push 0x6f770920", 0x6F76DAA8: "push 0x6d767776", 0x6F76DAAF: "call 0x6f736200",
        0x6F76DAB4: "push 0x6f770c20", 0x6F76DAB9: "push 0x72616e64", 0x6F76DAC0: "call 0x6f736200",
        0x6F76DAC6: "ret"}, 24)
    fourcc = [struct.pack("<I", k)[::-1].decode("ascii") for k in (KEY_CRATER, KEY_RIPPLE, KEY_WAVE, KEY_RANDOM)]
    mem = [struct.pack("<I", k).decode("ascii") for k in (KEY_CRATER, KEY_RIPPLE, KEY_WAVE, KEY_RANDOM)]
    check("B1 类型表注册 FUN_6f76da70（24 条）：取地形单例→惰建 [terrain+0x790]→连注四键 {键→函数}=0x63726174→0x6f7707d0／"
          "0x72697070→0x6f770dd0／0x6d767776→0x6f770920／0x72616e64→0x6f770c20；键 dword 的内存字节序=%s（增补十七记法），"
          "按 FourCC 大端读=%s（E-0314 Q3 记法——同一键的两种写法）" % (mem, fourcc), ok, "; ".join(miss))
    ok, miss = pin(sc, FN_TYPE_TABLE_ADD, {
        0x6F73620B: "call 0x6f722aa0", 0x6F736212: "cmp ecx, -1", 0x6F736215: "jne 0x6f736268",
        0x6F73625E: "mov dword ptr [edx], ebx", 0x6F736260: "mov dword ptr [edx + 4], eax", 0x6F736265: "ret 8"}, 56)
    ok2, miss2 = pin(sc, 0x6F76FB60, {
        0x6F76FB72: "call 0x6f771060", 0x6F76FB79: "call 0x6f725ca0", 0x6F76FB80: "call 0x6f712c50"}, 15)
    ok3, miss3 = pin(sc, 0x6F76FB90, {
        0x6F76FB96: "call 0x6f771060", 0x6F76FB9D: "call 0x6f725ca0", 0x6F76FBA4: "call 0x6f712cb0"}, 10)
    ok4, miss4 = pin(sc, 0x6F712CB0, {
        0x6F712CC6: "call 0x6f722aa0", 0x6F712CE4: "mov ecx, dword ptr [ebx + 0x28]"}, 202)
    check("B2 键→条目链：表追加 FUN_6f736200（查重 6f722aa0，条目 8B={键@+0,函数@+4}）；建体尾的放置 helper 6f76fb60／6f76fb90 "
          "= 地形单例→惰建 [terrain+0x790]→放置核 6f712c50／6f712cb0（核首按键查类型表 [容器+0x28]）",
          ok and ok2 and ok3 and ok4, "%s %s %s %s" % (miss, miss2, miss3, miss4))
    builders = (
        ("TerrainDeformCrater 0x6f1f8b00@0x6f1f8b56", 0x6F1F8B00, 0x6F1F8B56, 0x6F76FBB0,
         {0x6F76FCB3: "mov dword ptr [ebp - 0x38], 0x63726174", 0x6F76FCDD: "call 0x6f76fb60"}),
        ("TerrainDeformRandom 0x6f1f8b60@0x6f1f8bb7", 0x6F1F8B60, 0x6F1F8BB7, 0x6F770010,
         {0x6F7700CC: "mov dword ptr [ebp - 0x3c], 0x72616e64", 0x6F7700F3: "call 0x6f76fb60"}),
        ("TerrainDeformRipple 0x6f1f8bc0@0x6f1f8c36", 0x6F1F8BC0, 0x6F1F8C36, 0x6F770120,
         {0x6F770212: "mov dword ptr [ebp - 0x3c], 0x72697070", 0x6F77022D: "call 0x6f76fb60"}),
        ("TerrainDeformWave 0x6f1f8c60@0x6f1f8cdf", 0x6F1F8C60, 0x6F1F8CDF, 0x6F76FD10,
         {0x6F76FFBC: "mov dword ptr [esp + 0x50], 0x6d767776", 0x6F76FFDC: "call 0x6f76fb90"}),
    )
    res = []
    for label, nat, site, builder, table in builders:
        tnat = sc.text(nat)
        okb, mb = pin(sc, builder, table)
        res.append(tnat.get(site) == "call 0x%08x" % builder and okb)
    check("B3 native→建体→键：四建体内各嵌本类键立即数并调放置 helper——%s" % [b[0] for b in builders],
          all(res), "%s" % res)
    ok, miss = pin(sc, FN_DEFORM_EVAL, {0x6F73F996: "mov eax, dword ptr [esi + 0x30]", 0x6F73F9B3: "call eax"}, 173)
    check("B4 求值体 FUN_6f73f7a0（173 条）：逐条目以 [条目+0x30] 为高度函数指针间接调用（0x6f73f996 取、0x6f73f9b3 call eax）"
          "⇒ 四体＝条目类型函数，职责＝求该形变在一点的位移高度（x87 返回）", ok, "; ".join(miss))
    bodies = (("crater 0x6f7707d0", FN_CRATER, 64, {"call 0x6f771f7a", "call 0x6f77212e"}),
              ("ripple 0x6f770dd0", FN_RIPPLE, 69, {"call 0x6f771f7a", "call 0x6f771fb6"}),
              ("wave 0x6f770920", FN_WAVE, 140, {"call 0x6f771f7a", "call 0x6f77212e"}),
              ("random 0x6f770c20", FN_RANDOM, 82, {"call 0x6f771f7a", "call 0x6f199400"}))
    got = []
    for label, entry, n, calls in bodies:
        t = sc.text(entry)
        got.append((len(t) == n, {v for v in t.values() if v.startswith("call 0x")} == calls))
    ok_rand, miss_rand = pin(sc, FN_RANDOM, {0x6F770CB2: "mov ecx, dword ptr [0x6fbc5fb0]", 0x6F770CB8: "call 0x6f199400"})
    td = sc.bytes(TD_DEFORM, 16)
    name = sc.cstr(TD_DEFORM + 8)
    tag = sc.cstr(0x6FA58B58)
    vert = sc.cstr(0x6FBB3A34)
    check("B5 四体调用集（sqrt=0x6f771f7a；cos=0x6f77212e／sin=0x6f771fb6／RNG 6f199400〔random 经单例 [0x6fbc5fb0]〕）＝%s；"
          "RTTI TD 0x6fbb3c24 名=%r；[terrain+0x790] 分配标签=%r（行 0x30、0x120B）；角记录数组增长标签=%r"
          % ([(b[0], sorted(b[3])) for b in bodies], name, tag, vert),
          all(a and b for a, b in got) and ok_rand and name == ".?AUTerrainDeformation@@"
          and tag.replace("/", "\\").endswith("warcraft3-repository\\War3\\Source\\WorldEdit\\CTerrain.cpp") and vert == ".?AVTerrainVertex@@",
          "%s %s" % (got, miss_rand))
    ok, miss = pin(sc, FN_DEFORM_SUM, {
        0x6F72766D: "mov ecx, dword ptr [ebx + 0x18]", 0x6F727670: "call 0x6f72e140", 0x6F727679: "fldz",
        0x6F727683: "mov edi, dword ptr [ebx + 4]", 0x6F727691: "mov eax, dword ptr [ebx + 8]",
        0x6F727699: "cmp dword ptr [eax + 4], 0", 0x6F7276A8: "call 0x6f725d00", 0x6F7276AD: "fadd dword ptr [ebp - 4]",
        0x6F7276B6: "add esi, 0x78", 0x6F7276C5: "ret 8"}, 45)
    check("B6 求和站 FUN_6f727660（45 条）：首调分类门 FUN_6f72e140([deform+0x18] 的宿主地形, col, row)，非 0 即 fldz 返回；"
          "否则按条目序（步长 0x78，计数 [deform+4]、数组 [deform+8]）对 [条目+4]≠0 的活跃条目取 FUN_6f725d00(条目,col,row) "
          "逐条 x87 f32 累加 ⇒ 增补十七所称「层容器／层条目／层采样」＝CTerrainDeformation 的管理器／条目／本条目网格采样",
          ok, "; ".join(miss))


def build_deform(e, terrain, W, H, specs):
    """合成 CTerrainDeformation：specs=[(active, value, (c1, r1) 或 None)]，每条目网格仅 (3,3) 处有值。"""
    cont = e.alloc(0x120)
    arr = e.alloc(0x78 * max(1, len(specs)))
    e.w32(cont + 4, len(specs))
    e.w32(cont + 8, arr)
    e.w32(cont + 0x18, terrain)
    e.w32(cont + 0x1C, len(specs))
    for k, (act, val, lim) in enumerate(specs):
        ent = arr + 0x78 * k
        e.w32(ent + 4, act)
        e.w32(ent + 0x10, 0)
        e.w32(ent + 0x14, 0)
        e.w32(ent + 0x18, W if lim is None else lim[0])
        e.w32(ent + 0x1C, H if lim is None else lim[1])
        hh = e.alloc((W + 2) * (H + 2) * 4)
        vals = [0.0] * ((W + 2) * (H + 2))
        vals[3 * (W + 1) + 3] = val   # FUN_6f725d00 行距 = c1+1
        e.wf(hh, *vals)
        e.w32(ent + 0x70, hh)
    e.w32(terrain + 0x790, cont)
    return cont


def part_b_emu(synth):
    out("# Part B（续）：求和站多条目向量（真字节 FUN_6f727660 对拍模型；闭合 E-0314 U-W2）＋在档 E-0314 探针复跑")
    ld, sres, _tiles = synth
    e = ld.e
    names = {slot: (dll, nm) for dll, nm, slot, _stub in e.m.imports}

    def thunk(va):
        if e.m.r(va, 2) != b"\xff\x25":
            return None
        return names.get(e.m.r32(va + 2))
    iat = {hex(va): thunk(va) for va in (0x6F771F7A, 0x6F77212E, 0x6F771FB6)}
    check("B7 三 libm 转跳槽的导入名（IAT 实读）：%s" % iat,
          iat == {"0x6f771f7a": ("MSVCR120.dll", "_libm_sse2_sqrt_precise"),
                  "0x6f77212e": ("MSVCR120.dll", "_libm_sse2_cos_precise"),
                  "0x6f771fb6": ("MSVCR120.dll", "_libm_sse2_sin_precise")}, "")
    sv = TerrainView(e, sres)
    W, H = sv.W, sv.H
    sv.set_bit9(0)
    sv.set_flag(0)
    sv.set_grid(lambda i: 0)
    big = 16777216.0
    vecs = (
        ("活跃+1／失活+8／活跃+2", [(1, 1.0, None), (0, 8.0, None), (1, 2.0, None)], True),
        ("2^24、1、1（顺序 f32 舍入）", [(1, big, None), (1, 1.0, None), (1, 1.0, None)], True),
        ("1、1、2^24", [(1, 1.0, None), (1, 1.0, None), (1, big, None)], True),
        ("零条目", [], True),
        ("全失活", [(0, 5.0, None), (0, 7.0, None)], True),
        ("单条目但层界外", [(1, 5.0, (1, 1))], True),
        ("活跃+1／失活+8／活跃+2 且门关（位 9=1、格=0x40）", [(1, 1.0, None), (0, 8.0, None), (1, 2.0, None)], False),
    )
    rows = []
    bad = 0
    for label, specs, gate_open in vecs:
        cont = build_deform(e, sres["terrain"], W, H, specs)
        if gate_open:
            sv.set_bit9(0)
            sv.set_grid(lambda i: 0)
        else:
            sv.set_bit9(1)
            sv.set_grid(lambda i: 0x40)
        got = e.call(FN_DEFORM_SUM, (3, 3), ecx=cont)[1]
        want = M.deform_sum([(a, v if lim is None else 0.0) for a, v, lim in specs], 3, 3, gate_open)
        rows.append((label, got, want))
        bad += 1 if got != want else 0
    check("B8 FUN_6f727660 多条目向量（(3,3) 取样）：%s ⇒ 不符=%d（逐条按条目序 f32 累加：(2^24,1,1)=2^24、(1,1,2^24)=2^24+2；"
          "失活条目跳过；门关恒 0.0）" % ([(l, g) for l, g, _w in rows], bad), bad == 0, "%s" % rows)
    summ = R.REPO / "evidence" / "summaries" / "e0314-terrain-widget-emu.txt"
    sha = R.sha256_file(summ)
    txt = summ.read_bytes().decode("utf-8", "replace")
    proc = subprocess.run(
        [sys.executable, "-I", str(R.REPO / "evidence" / "parsers" / "probe_e0314_terrain_widget_emu.py"), "--check"],
        capture_output=True, cwd=str(R.REPO))
    so = proc.stdout.decode("utf-8", "replace")
    last = [ln for ln in so.splitlines() if ln.strip()][-1:]
    check("B9 在档 E-0314 执行台探针 --check 复跑：rc=%d 末行=%s；摘要 sha256=%s…%s（含类型表四项与四高度函数行=%s）"
          % (proc.returncode, last, sha[:12], sha[-6:], "crat" in txt and "0x6f7707d0" in txt and "0x6f770c20" in txt),
          proc.returncode == 0 and "ALL-MATCH" in so and "PASS=190/190" in so and sha == E0314_EMU_SUMMARY_SHA
          and "0x6f7707d0" in txt and "0x6f770dd0" in txt and "0x6f770920" in txt and "0x6f770c20" in txt, "")


# ---------------- C 未决⑤：FUN_6f368e90 内层分支 ----------------

FN_TERRAIN_CTOR = 0x6F70BE00


def part_c_static(sc):
    out("# Part C: 未决⑤ FUN_6f368e90 门段分支条件（静态钉＋[wf+0x330] 普查）")
    text = sc.text(FN_FRAME_SYNC)
    ok, miss = pin(sc, FN_FRAME_SYNC, {
        0x6F369044: "cmp dword ptr [esi + 0x38c], 0", 0x6F36904B: "mov dword ptr [ebp - 0x64], 0",
        0x6F3690EC: "mov dword ptr [ebp - 8], 0", 0x6F3690F3: "je 0x6f36912d", 0x6F3690F5: "lea eax, [ebp - 0x70]",
        0x6F3690F8: "mov dword ptr [ebp - 0x70], esi", 0x6F3690FB: "push eax", 0x6F3690FC: "push 0x6f36f4c0",
        0x6F369101: "push 0", 0x6F369103: "push 0", 0x6F369105: "mov edx, 0x4fd0000",
        0x6F36910A: "mov dword ptr [ebp - 0x6c], 0", 0x6F369111: "lea ecx, [esi + 0x1d4]",
        0x6F369117: "mov dword ptr [ebp - 0x68], 0", 0x6F36911E: "call 0x6f02f3f0",
        0x6F369123: "mov dword ptr [esi + 0x38c], 0", 0x6F36912D: "call 0x6f6a4440"}, 298)
    between = [t for a, t in text.items() if 0x6F36904B <= a < 0x6F3690F3]
    mono = len(between) == 24 and all(t.startswith("mov dword ptr [ebp - ") for t in between)
    hits = sorted((a, t) for a, t, _f in sc.disp_hits(FN_FRAME_SYNC, 0x6F369368, 0x38C))
    check("C1 FUN_6f368e90（298 条）门段：0x6f369044 cmp [esi+0x38c],0 → 其间 24 条全为局部 mov（不改标志）→ 0x6f3690f3 je 跳过整段；"
          "门开支＝上下文 {this=esi,0,0}@[ebp-0x70] → FUN_6f02f3f0(ecx=&[wf+0x1d4], edx=0x4fd0000, 栈 (0,0,回调 0x6f36f4c0,&ctx)) "
          "→ 0x6f369123 清 0；体内 +0x38c 访存恰 2 处=%s" % ["0x%08x %s" % h for h in hits],
          ok and mono and hits == [(0x6F369044, "cmp dword ptr [esi + 0x38c], 0"), (0x6F369123, "mov dword ptr [esi + 0x38c], 0")],
          "%s between=%d" % (miss, len(between)))
    ok, miss = pin(sc, FN_ENUM_RECT, {
        0x6F02F3F6: "mov eax, dword ptr [ebp + 8]", 0x6F02F411: "push eax", 0x6F02F412: "push 1",
        0x6F02F414: "call 0x6f042110", 0x6F02F41C: "ret 0x10"}, 18)
    ok2, miss2 = pin(sc, FN_GATE_CALLBACK, {
        0x6F36F4EA: "mov edi, dword ptr [edx]", 0x6F36F4FB: "call 0x6f667470", 0x6F36F506: "call dword ptr [edx + 0x1c]",
        0x6F36F50D: "call 0x6f02fbf0", 0x6F36F519: "inc dword ptr [ebx + 4]", 0x6F36F52E: "call dword ptr [eax + 0xf0]",
        0x6F36F54E: "call dword ptr [eax + 0xb8]", 0x6F36F5AC: "call dword ptr [eax + 0x104]"})
    check("C2 枚举器 FUN_6f02f3f0 = 4 栈参包装→空间枚举核 6f042110（ret 0x10；E-0309/E-0324 同体）；回调 0x6f36f4c0（fastcall ecx=对象,edx=&ctx）："
          "ctx->[0] 取帧→'+w3u' 类型门→活对象虚槽 7/类型核 6f02fbf0→引用计数+1→虚槽 60(+0xf0) 传 1→位置虚槽 46(+0xb8)→…→虚槽 65(+0x104)"
          "＝对枚举到的单位做一次重同步", ok and ok2, "%s %s" % (miss, miss2))
    ok, miss = pin(sc, FN_FRAME_UPDATE, {
        0x6F368841: "cmp dword ptr [esi + 0x330], 0", 0x6F368848: "je 0x6f368851", 0x6F36884C: "call 0x6f368e90"}, None)
    band = sc.disp_hits(0x6F356400, 0x6F3A7400, 0x330, ("mov", "cmp", "test", "lea"))
    got = sorted((a, t) for a, t, _f in band)
    ok_other, miss_other = pin(sc, 0x6F356480, {
        0x6F356496: "lea ecx, [esi + 0x2a8]", 0x6F3564A1: "lea ecx, [esi + 0x2ec]", 0x6F3564AC: "lea ecx, [esi + 0x330]"})
    host_lea = sc.host_of(0x6F3564AC)
    check("C3 [wf+0x330]：带 0x6f356400..0x6f3a7400（覆盖世界帧族与 CGameUI 构造邻域）指令级位移普查恰 6 站——"
          "三 lea（0x6f3564ac/0x6f356585/0x6f356825）宿主＝FUN_6f356480（E-0328 过场与界面门：CGameUI::ShowInterface，"
          "+0x2a8/+0x2ec/+0x330 三连内嵌子对象取址，与 [wf+0x330] 同偏移异对象）；ctor 置 1（0x6f35f291）；FUN_6f368480 两读"
          "（0x6f368841→6f368e90／0x6f3688bf→6f368e00）⇒ 世界帧带内 [wf+0x330] 无运行期写方，FUN_6f368e90 每帧必调",
          ok and got == [(0x6F3564AC, "lea ecx, [esi + 0x330]"), (0x6F356585, "lea ecx, [esi + 0x330]"),
                         (0x6F356825, "lea ecx, [esi + 0x330]"), (0x6F35F291, "mov dword ptr [esi + 0x330], 1"),
                         (0x6F368841, "cmp dword ptr [esi + 0x330], 0"), (0x6F3688BF, "cmp dword ptr [esi + 0x330], 0")]
          and ok_other and host_lea == 0x6F356480, "%s host=%s %s" % (["0x%08x %s" % g for g in got], hex(host_lea or 0), miss_other))
    sites = sc.e8e9_sites(FN_FRAME_SYNC)
    check("C4 FUN_6f368e90 全镜像字节级 E8/E9 调用站恰 1 处＝0x6f36884c（CWorldFrameWar3::Update slot11 内，受 [wf+0x330]≠0 门）",
          sites == [("E8", 0x6F36884C)], "%s" % sites)


def part_c_emu(e):
    out("# Part C（续）：门段中段起跑五景（真字节 0x6f369044..0x6f36912d；FUN_6f02f3f0 为记录替身）")
    m = e.m
    mu = e.mu
    wf = e.alloc(0x800)
    frame = e.alloc(0x400)
    ebp = frame + 0x200
    esp = ebp - 0x90
    e.w32(ebp - 4, m.r32(0x6FB6A774) ^ ebp)
    log = []
    ret = [0]

    def stub(mm, ab):
        esp_ = mm.mu.reg_read(xr.UC_X86_REG_ESP)
        a = mm.r32(ab, 4)
        log.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.mu.reg_read(xr.UC_X86_REG_EDX), tuple(a), tuple(mm.r32(a[3], 3))))
        return 4, ret[0]

    m.add_func_hook(FN_ENUM_RECT, stub)
    rows = []
    bad = 0
    for gate_value, rv in ((0, 0), (1, 0), (1, 0x12345678), (2, 5), (0xFFFFFFFF, 7)):
        log.clear()
        ret[0] = rv
        e.w32(wf + 0x38C, gate_value)
        mu.reg_write(xr.UC_X86_REG_ESI, wf)
        mu.reg_write(xr.UC_X86_REG_EBP, ebp)
        mu.reg_write(xr.UC_X86_REG_ESP, esp)
        m.pending_error = None
        mu.emu_start(0x6F369044, 0x6F36912D, 0, 100000)
        if m.pending_error is not None:
            raise m.pending_error
        eip = mu.reg_read(xr.UC_X86_REG_EIP)
        calls = len(log)
        after = m.r32(wf + 0x38C)
        rows.append((gate_value, rv, calls, after))
        want = M.frame_gate_clear(gate_value)
        good = eip == 0x6F36912D and (calls, after) == want
        if gate_value != 0:
            ecx, edx, a, ctx = log[0]
            good = good and ecx == wf + 0x1D4 and edx == 0x4FD0000 and a == (0, 0, FN_GATE_CALLBACK, a[3]) \
                and ctx == (wf, 0, 0)
        bad += 0 if good else 1
    check("C5 门段五景（门值, 枚举器返回值）→（枚举器调用次数, 清后 [wf+0x38c]）＝%s；门开时枚举器实参恰为 "
          "ecx=&[wf+0x1d4]、edx=0x4fd0000、栈 (0,0,0x6f36f4c0,&ctx)、ctx={wf,0,0}；不符=%d"
          % ([(hex(g), r, c, a) for g, r, c, a in rows], bad), bad == 0, "")


# ---------------- D 未决⑦：记录字节 == 装载器字节（合成流上执行真装载器） ----------------

FN_HDR_LOADER = 0x6F733230      # w3e 头装载（letter/flag/tileset 表）
FN_TILE_V11 = 0x6F743820        # v11 tile→记录前 12B＋byte9/byte10
FN_TILE_OLD = 0x6F7438D0        # v<11 tile 路径
FN_REC_TEMPLATE = 0x6F72B110    # 28B 记录模板（尾 12B＝(0,0,1.0)）
FN_REC_GROW = 0x6F73C260        # 记录数组增长
FN_ORIGIN_BACK = 0x6F729920     # 首/末角反解原点四值


def part_d_static(sc):
    out("# Part D: 未决⑦ 记录字节==装载器字节（装载器本体字节钉）")
    ok, miss = pin(sc, R.FN_LOADER, {
        0x6F7334CE: "lea eax, [edx - 1]", 0x6F7334D1: "mov dword ptr [esi + 0xb4], eax",
        0x6F7334D7: "lea eax, [ecx - 1]", 0x6F7334DA: "mov dword ptr [esi + 0xb8], eax",
        0x6F7334E0: "cmp ebx, 0xb", 0x6F7334E3: "jl 0x6f733501",
        0x6F7334EB: "call 0x6f04d520", 0x6F7334F6: "call 0x6f04d520",
        0x6F733501: "imul ecx, edx", 0x6F73350E: "call 0x6f73c260", 0x6F733519: "test eax, eax",
        0x6F733550: "lea eax, [ebp - 0x38]", 0x6F733556: "call 0x6f72b110",
        0x6F733561: "cmp ebx, 0xb", 0x6F733566: "call 0x6f743820", 0x6F73356E: "call 0x6f7438d0",
        0x6F733573: "mov ebx, dword ptr [ebp - 0x34]", 0x6F733576: "and ebx, 0xfffc0000", 0x6F73357C: "or ebx, edi",
        0x6F73358F: "div dword ptr [ebp - 4]", 0x6F7335C9: "call 0x6f7712e0",
        0x6F7335DE: "shl esi, 0x17", 0x6F7335E1: "and ecx, 0x3fff", 0x6F7335E9: "and esi, 0xff803fff",
        0x6F733621: "shl eax, 0xe", 0x6F733624: "or esi, eax", 0x6F733626: "mov dword ptr [ebp - 0x38], esi",
        0x6F73362F: "movsx eax, cl", 0x6F733632: "and eax, 0xf", 0x6F733635: "cmp eax, dword ptr [esi + 0xf0]",
        0x6F73363B: "jb 0x6f733643", 0x6F73363D: "and cl, 0xf0", 0x6F733640: "mov byte ptr [ebp - 0x30], cl",
        0x6F733643: "mov ecx, dword ptr [esi + 0xe4]", 0x6F733649: "and ebx, 0x3ffff",
        0x6F73364F: "movdqu xmm0, xmmword ptr [ebp - 0x38]", 0x6F733664: "movdqu xmmword ptr [ecx + edx*4], xmm0",
        0x6F73366E: "movq qword ptr [ecx + edx*4 + 0x10], xmm0", 0x6F733677: "mov dword ptr [ecx + edx*4 + 0x18], eax",
        0x6F73367E: "jb 0x6f733550", 0x6F733686: "call 0x6f729920", 0x6F733695: "call 0x6f73cd30",
        0x6F73369C: "call 0x6f7299e0", 0x6F7336A3: "mov eax, 1", 0x6F7336AC: "ret 8"}, 149)
    check("D1 FUN_6f733490（149 条）：w/h→[+0xb4]=w−1/[+0xb8]=h−1；ver≥0xb 再读 2×f32 原点（FUN_6f04d520）；"
          "分配 w·h 条 28B（FUN_6f73c260→0x6f7358e0，条目步 0x1c，RTTI .?AVTerrainVertex@@）；逐 tile＝模板 FUN_6f72b110 → "
          "（ver≥0xb？FUN_6f743820 : FUN_6f7438d0）→ dword0 高 18 位重打包（col<<23|row<<14|h14）→ nibble 钳制（≥[+0xf0] 清 0）→ "
          "movdqu 28B 写入；尾站序＝FUN_6f729920（原点反解）→FUN_6f73cd30（全图法线刷新）→FUN_6f7299e0（配置）→eax=1",
          ok, "; ".join(miss))
    ok, miss = pin(sc, FN_REC_TEMPLATE, {
        0x6F72B12E: "mov dword ptr [ecx], 0x80402000", 0x6F72B134: "mov dword ptr [ecx + 4], 0x80000000",
        0x6F72B13B: "mov word ptr [ecx + 8], 0xef", 0x6F72B141: "mov dword ptr [ecx + 0xa], 0xf0",
        0x6F72B148: "mov dword ptr [ecx + 0x18], eax", 0x6F72B14E: "ret 4"}, 17)
    ok2, miss2 = pin(sc, FN_TILE_V11, {
        0x6F743830: "call 0x6f04d3e0", 0x6F743835: "movsx eax, word ptr [ebp - 8]", 0x6F74383B: "and eax, 0x3fff",
        0x6F743840: "mov dword ptr [esi], eax", 0x6F743846: "call 0x6f04d3e0", 0x6F74384B: "movsx eax, word ptr [ebp - 0xc]",
        0x6F74384F: "shl eax, 0x12", 0x6F743852: "mov dword ptr [esi + 4], eax", 0x6F743855: "movzx eax, word ptr [ebp - 0xc]",
        0x6F743859: "test eax, 0x4000", 0x6F743860: "mov eax, 0x80", 0x6F743865: "or word ptr [esi + 0xc], ax",
        0x6F74386F: "call 0x6f04d3b0", 0x6F743874: "mov al, byte ptr [esi + 8]", 0x6F743877: "mov cl, byte ptr [ebp - 1]",
        0x6F74387A: "xor al, cl", 0x6F74387C: "and al, 0xf", 0x6F74387E: "xor byte ptr [esi + 8], al",
        0x6F743881: "test cl, 0x10", 0x6F743886: "or word ptr [esi + 0xc], 2",
        0x6F74388B: "test cl, 0x20", 0x6F743890: "or word ptr [esi + 0xc], 4",
        0x6F743895: "test cl, 0x40", 0x6F74389A: "or word ptr [esi + 0xc], 0x10",
        0x6F74389F: "test cl, cl", 0x6F7438A3: "or word ptr [esi + 0xc], 0x40",
        0x6F7438AE: "call 0x6f04d3b0", 0x6F7438B9: "call 0x6f04d3b0", 0x6F7438C3: "ret"}, 59)
    check("D2 rec[8]／rec[0xc] 真式：模板写 rec[8]=0xEF、[+0xa..0xd]=dword 0xf0、尾 12B=(0,0,1.0f)；v11 tile 体读 flag 字节后 "
          "执行 al=([rec+8]^flag)&0xf → xor [rec+8] —— 模板低半字节 0xF 与 xor 自逆 ⇒ rec[8]=0xE0|(flag&0xF)（钳制前）；"
          "flag 位 4/5/6/7 与 water 位 0x4000 各置 rec[0xc] 低字 0x2/0x4/0x10/0x40/0x80 ⇒ rec[0xc] 无 0xf0 基底；"
          "最后 byte9→rec[9]、byte10→rec[+0xa]（把模板 dword 0xf0 的首字节覆盖掉）",
          ok and ok2, "%s %s" % (miss, miss2))
    check("D3 增补十六 §D 表／增补十七 build_records 的旧式两处勘误候选：rec[8]=0xEF^(flag&0xF) ⇒ 真式 0xE0|(flag&0xF)"
          "（低半字节被误取反）；rec[0xc]=0xF0|… ⇒ 真式无 0xF0 基底（0xF0 是模板 dword 的残迹，byte10 落位即被覆盖）；"
          "rec[9]/byte9、rec[0xa]/byte10 直存两处维持", True, "")


def part_d_emu(ldres_real, synth, maps):
    out("# Part D（续）：四图真装载器 vs 打包模型逐字节对拍＋尾站刻画＋增补十七 §C 读数在装载器真记录上复核")
    tot_bad = 0
    for disp, (ld, res) in ldres_real:
        n, W, H = res["n"], res["W"], res["H"]
        loop, tail, final = res["loop"], res["tail"], res["final"]
        w3e = dict((d, b) for d, b in maps)[disp]
        hh = R.parse_w3e_header(w3e)
        q = hh["w_off"] + 8 + 8
        tiles = [struct.unpack_from("<HHBBB", w3e, q + 7 * i) for i in range(n)]
        cx, cy = res["origin_x"], res["origin_y"]
        w = W + 1
        old = b"".join(M.model_record(i, w, cx, cy, tiles[i], hh["n_ts"], False) for i in range(n))
        new = b"".join(M.model_record(i, w, cx, cy, tiles[i], hh["n_ts"], True) for i in range(n))
        diff_old, diff_new = {}, {}
        for i in range(n):
            for j in range(28):
                if loop[i * 28 + j] != old[i * 28 + j]:
                    diff_old[j] = diff_old.get(j, 0) + 1
                if loop[i * 28 + j] != new[i * 28 + j]:
                    diff_new[j] = diff_new.get(j, 0) + 1
        good = loop == new and diff_old == {8: n, 12: n}
        tot_bad += 0 if good else 1
        check("D4 %s：真装载器主循环快照 == 真式模型（逐字节，%d 记录×28B）＝%s；旧式（增补十六 §D）差异仅字节 8 与 12 各 %d/%d"
              % (disp, n, "全等" if loop == new else "不符", diff_old.get(8, 0), n), good,
              "diff_new=%s diff_old=%s" % (diff_new, diff_old))
        ch = {}
        for i in range(n):
            for j in range(28):
                if tail[i * 28 + j] != loop[i * 28 + j]:
                    ch[j] = ch.get(j, 0) + 1
        ok_tail = final == tail and set(ch) <= {13, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26}
        tot_bad += 0 if ok_tail else 1
        check("D5 %s 尾站刻画：终态==FUN_6f73cd30 后快照＝%s；改写字节集⊆{13,16..26}（+0x10..+0x18=法线三 float 全刷新、"
              "byte13=rec[0xc] 高字节被法线体置位）＝%s；refill 回调调用=%d（窗口＝整段，零重填）"
              % (disp, final == tail, {k: ch[k] for k in sorted(ch)}, res.get("refill", -1)), ok_tail,
              "")
    # 尾站 byte13 写站（阶段化钩子计数；真字节）
    sc2 = R.Scanner()
    host_of = {}
    loop_all = []
    for _disp, (ld2, res2) in ldres_real:
        loop_all += [k for k in res2["word13"] if k[0] == "loop"]
    disp, (ld, res) = ldres_real[3]
    v = TerrainView(ld.e, res)
    sites = {("0x%08x" % site): cnt for (_ph, site), cnt in res["word13"].items() if _ph == "tail"}
    for s in sites:
        host_of[s] = "0x%08x" % (sc2.host_of(int(s, 16)) or 0)
    check("D6 尾站 byte13 写站（DotA，阶段化站点计数）：主循环阶段无高字节改写＝%s；尾站阶段 %s（宿主 %s＝FUN_6f719fa0／"
          "FUN_6f72d1d0 法线域旗写；位语义归 E-0298/E-0314 rec+0xc 旗域沿留）"
          % (not loop_all, sites, sorted(set(host_of.values()))),
          not loop_all and bool(sites) and set(host_of.values()) <= {"0x6f719fa0", "0x6f72d1d0", "0x6f714e20"},
          "loop_all=%s host_of=%s" % (loop_all, host_of))
    # 增补十七 §C 读数复核（装载器真记录）
    rows = []
    bad = 0
    for disp, (ld, res) in ldres_real:
        v = TerrainView(ld.e, res)
        n, W, H = v.n, v.W, v.H
        cnt = 0
        for idx in range(n):
            recp = v.base + 28 * idx
            _eax, z = v.e.call(FN_HEIGHT_THUNK, (recp, 0), ecx=v.terrain, maxins=20000)
            r0 = ld.e.m.r32(recp)
            h14 = ((r0 & 0x3FFF) | 0x22C000) << 9 & 0xFFFFFFFF
            want = M.f32bits(h14) - 6144.0
            if z != want:
                cnt += 1
        rows.append((disp, n, cnt))
        bad += cnt
    check("D7 四图逐角 mask=0（真装载器记录×真字节 FUN_6f727a80）对 (h14|0x22c000)<<9 位式：反例=%s（合计 %d）"
          % (rows, bad), bad == 0, "")
    disp, (ld, res) = ldres_real[3]
    ld.e.call(FN_CELL_THUNK)  # 运行期域（cell=−256；本 Machine 内）
    v = TerrainView(ld.e, res)
    TILE = 11314
    rec = v.rec(TILE)
    w = v.W + 1
    r0 = ld.e.m.r32(v.base + 28 * TILE)
    r, c = divmod(TILE, w)
    char = ld.e.call(FN_CORNER_CHAR, (c, r), ecx=v.terrain)[0]
    kind = ld.e.call(FN_CORNER_KIND, (c, r), ecx=v.terrain)[0]
    st = ld.e.call(FN_S_TYPE, (c, r), ecx=v.terrain)[0]
    if st >= 2 ** 31:
        st -= 2 ** 32
    _e, add = ld.e.call(FN_CLIFF_ADD, (c, r, 0), ecx=v.terrain)
    _e, z0 = ld.e.call(FN_HEIGHT_THUNK, (v.base + 28 * TILE, 0), ecx=v.terrain, maxins=20000)
    _e, z1 = ld.e.call(FN_HEIGHT_THUNK, (v.base + 28 * TILE, 1), ecx=v.terrain, maxins=20000)
    check("D8 DotA tile[11314]（装载器真记录）：rec[0xc]=0x%02x rec[9]=%d rec[10]=%d → 字符=%r kind=%d S子型=%d cliff加成=%r；"
          "运行期域 mask0=%r mask1=%r（增补十七 §C3/C5 同角同读数——记录字节与打包模型在高度链上同源）"
          % (rec[12], rec[9], rec[10], chr(char & 0xFF), kind, st, add, z0, z1),
          chr(char & 0xFF) == "S" and kind == 2 and st == -1 and add == 0.0
          and rec[10] == 25 and abs(z0 - 81.25) < 1e-4 and abs(z1 - (81.25 + 9 * 128 - 256.0)) < 1e-4, "")


# ---------------- E 未决③：置位站甲 0x6f392270 零引用面复核 ----------------

PAT_A = b"\xc7\x81\x8c\x03\x00\x00\x01\x00\x00\x00"   # mov dword ptr [ecx+0x38c], 1
PAT_B = b"\xc7\x86\x8c\x03\x00\x00\x01\x00\x00\x00"   # mov dword ptr [esi+0x38c], 1
FN_STATION_B = 0x6F3A7300
FN_DISPATCH_B = 0x6F3A0660


def part_e(sc):
    out("# Part E: 未决③ 置位站甲 0x6f392270 零引用面复核（两独立通道＋阳性对照＋孪生形普查）")
    ok, miss = pin(sc, STATION_A, {
        0x6F392270: "push ebp", 0x6F392271: "mov ebp, esp", 0x6F392273: "mov eax, dword ptr [ebp + 8]",
        0x6F392276: "mov dword ptr [ecx + 0x328], eax", 0x6F39227C: "mov dword ptr [ecx + 0x38c], 1",
        0x6F392286: "pop ebp", 0x6F392287: "ret 4"}, 7)
    pad_lo = sc.bytes(0x6F392262, 14)
    pad_hi = sc.bytes(0x6F39228A, 6)
    check("E1 站甲本体（7 条，thiscall：[ecx+0x328]=arg 且 [ecx+0x38c]=1 成对写、ret 4）；前后界＝INT3 填充"
          "（0x6f392262..0x6f39226f=%s／0x6f39228a..0x6f39228f=%s）⇒ 独立 out-of-line 体"
          % (pad_lo.hex(), pad_hi.hex()),
          ok and set(pad_lo) == {0xCC} and set(pad_hi) == {0xCC}, "; ".join(miss))
    rel_a = sc.refs_rel32(STATION_A)
    abs_a = sc.refs_abs(STATION_A)
    rva_a = sc.refs_rva(STATION_A)
    naive_a = sc.refs_rel32_naive(STATION_A)
    check("E2 通道一（相对形，任意字节位 rel32，覆盖 E8/E9/0F8x/lea-rel 等）：0 命中（快扫=朴素逐字节 %s）"
          % naive_a, not rel_a and not naive_a, "rel=%s abs=%s rva=%s" % (rel_a, abs_a, rva_a))
    check("E3 通道二（绝对形，全镜像小端 dword==VA 与 RVA 形）：均 0 命中",
          not abs_a and not rva_a, "abs=%s rva=%s" % (abs_a, rva_a))
    ctl_rel_b = sc.refs_rel32(FN_STATION_B)
    ctl_abs_d = sc.refs_abs(FN_DISPATCH_B)
    ctl_rel_e = sc.refs_rel32(FN_FRAME_SYNC)
    ctl_rel_80 = sc.refs_rel32(FN_POINT_FOG)
    check("E4 阳性对照（同扫描器）：0x6f3a7300 rel32=%s；0x6f3a0660 abs(VA)=%s（虚表槽 0x6f993bb0）；0x6f368e90 rel32=%s；"
          "0x6f725e80 rel32=%s ⇒ 扫描器可检出两类引用形"
          % ([(n, hex(v)) for n, v in ctl_rel_b], [hex(sva) for _n, sva, _off in ctl_abs_d],
             [(n, hex(v)) for n, v in ctl_rel_e], [(n, hex(v)) for n, v in ctl_rel_80]),
          [v for _n, v in ctl_rel_b] == [0x6F3A06F5, 0x6F3A73E8]
          and [sva for _n, sva, _off in ctl_abs_d] == [0x6F993BB0] and [v for _n, v in ctl_rel_e] == [0x6F36884D]
          and [v for _n, v in ctl_rel_80] == [0x6F725DA7, 0x6F725E59], "")
    d = sc.data
    hit_a, hit_b = [], []
    for pat, acc in ((PAT_A, hit_a), (PAT_B, hit_b)):
        i = 0
        while True:
            i = d.find(pat, i)
            if i < 0:
                break
            nm, va = sc.off2sec(i)
            if va is not None:
                acc.append((nm, va))
            i += 1
    band = (0x6F35EFB0, 0x6F3A7400)
    in_band_a = [va for _nm, va in hit_a if band[0] <= va < band[1]]
    in_band_b = [va for _nm, va in hit_b if band[0] <= va < band[1]]
    ok_b, miss_b = pin(sc, FN_STATION_B, {
        0x6F3A7378: "mov dword ptr [esi + 0x328], eax", 0x6F3A737E: "mov dword ptr [esi + 0x38c], 1",
        0x6F3A7388: "call 0x6f3618f0"}, 52)
    rtti = sc.u32(0x6F993BA0)
    blob = sc.bytes(rtti, 20)
    _sig, _o, _cd, ptd, _pcd = struct.unpack("<IIIII", blob)
    cls = sc.cstr(ptd + 8)
    check("E5 孪生写对普查（mov dword [reg+0x38c],1 的 ecx/esi 两编形，全镜像=%d/%d 处；世界帧带 0x6f35efb0..0x6f3a7400 内各恰 1 处）："
          "[ecx 形]带内=%s（站甲 0x6f39227c）、[esi 形]带内=%s（站乙 0x6f3a737e）；站乙 52 条＝[esi+0x328]=eax／[esi+0x38c]=1／"
          "call 0x6f3618f0，分派体 0x6f3a0660 在虚表 0x6f993ba4 第 3 槽 RTTI=%r（增补十七 §D 乙=CReplayPanel 分派维持；"
          "带外命中＝他类对象同偏移写站，与增补十七 D14「46 处、窗内 4 处」同面）⇒ 复核结论维持：甲全镜像零引用"
          "（相对形＋绝对形两通道）静态不可达，不得当第三来源；乙为唯一活置位来源"
          % (len(hit_a), len(hit_b), ["0x%08x" % v for v in in_band_a], ["0x%08x" % v for v in in_band_b], cls),
          in_band_a == [0x6F39227C] and in_band_b == [0x6F3A737E] and ok_b and cls == ".?AVCReplayPanel@@"
          and all(nm == ".text" for nm, _va in hit_a + hit_b), "%s 全部=%s/%s" % (miss_b, hit_a, hit_b))


# ---------------- main ----------------

def main():
    args = list(sys.argv[1:])
    mode, target = None, None
    if "--write" in args:
        k = args.index("--write")
        mode, target = "write", args[k + 1]
        del args[k:k + 2]
    if "--check" in args:
        k = args.index("--check")
        mode, target = "check", args[k + 1]
        del args[k:k + 2]
    dll = args[0] if args else ""
    if not dll:
        raise SystemExit("用法: probe_e0300_splat_height_ev2.py <Game.dll> [--write|--check <摘要>]")
    sc = R.Scanner(dll)
    sha = hashlib.sha256(sc.data).hexdigest()
    out("sha256 " + sha)
    check("00 Game.dll sha256 基准一致", sha == GAME_SHA, sha)
    check("00b 台架 sha256：rig=%s models=%s probe=%s（自证钉）"
          % (R.sha256_file(_here / "e0300_shev2_rig.py")[:12],
             R.sha256_file(_here / "e0300_shev2_models.py")[:12],
             R.sha256_file(Path(__file__).resolve())[:12]), True, "")
    part_a_static(sc)
    part_b_static(sc)
    part_c_static(sc)
    part_d_static(sc)
    part_e(sc)
    # 真装载器四图＋合成图
    tmp = R.make_tempdir("shev2_ev2_")
    try:
        maps = R.load_maps(tmp)
        ldres = []
        for disp, w3e in maps:
            h = R.parse_w3e_header(w3e)
            ld = R.Loader()
            res = ld.load(w3e, h["w_off"], h["ver"], h["n_ts"])
            ldres.append((disp, (ld, res)))
        tiles = synth_tiles()
        sw = make_w3e(6, 6, 100.5, -77.25, tiles, 2)
        hs = R.parse_w3e_header(sw)
        sld = R.Loader()
        sres = sld.load(sw, hs["w_off"], hs["ver"], hs["n_ts"])
        synth = (sld, sres, tiles)
        part_a_emu(ldres, synth)
        part_b_emu(synth)
        part_c_emu(sld.e)
        part_d_emu(ldres, synth, maps)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    out("# 汇总 PASS=%d FAIL=%d" % (PASS_N, FAIL_N))
    text = "\n".join(LINES) + "\n"
    if mode == "write":
        Path(target).write_bytes(text.encode("utf-8"))
        print(text, end="")
    elif mode == "check":
        old = Path(target).read_bytes().decode("utf-8")
        if old == text:
            print("CHECK OK (逐字节同)")
        else:
            import difflib
            print("CHECK MISMATCH")
            for line in list(difflib.unified_diff(old.splitlines(), text.splitlines(), "old", "new"))[:40]:
                print(line)
            raise SystemExit(2)
    else:
        print(text, end="")
    if FAIL_N:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
