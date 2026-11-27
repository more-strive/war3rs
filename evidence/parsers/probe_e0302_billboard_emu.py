# probe_e0302_billboard_emu.py -- E-0302 增补·节点旗标臂「真实字节执行」对拍手写模型（v1，2026-11-27 菜单台账第 59 轮取证窗 L2）
#   承接：e0302.md 第 57 轮未决 1（看板臂与「不继承」臂未逐）、第 58 轮消费注记各刀「沿留：看板臂（菜单 7 个看板节点）未建模」。
#   动机：这些臂是「读 asm → 手写」的结论，按项目通用纪律（2026-11-27）须让机器从同一段指令流重新导出并对拍。
#   本件用 uc_emu32（unicorn）在合成节点对象上执行 Game.dll 真实函数体，与独立转写的 Python 模型逐点对拍：
#     看板四体  FUN_6f77e650（位 0x08）／FUN_6f77e830（0x10）／FUN_6f77ea10（0x20）／FUN_6f77e5a0（0x38，经 FUN_6f77c9d0）
#               参考向量 c＝ctx+0x4c 三浮点；施加＝先 FUN_6f87dce0(栈顶, 4)〔三行各化 (|行|,0,0)〕再 FUN_6f780070
#               ＝栈顶 ← N·栈顶（N＝三行向量＋零平移，FUN_6f1aa2b0）。
#     逐节点求值 FUN_6f77fb40：平移体 → 门一（动画对象 +0x54 bit0x100）→ 门二 FUN_6f77c7f0 → [位组 0x38 分臂：旋转体／看板体] → 缩放体。
#     门二 FUN_6f77c7f0：`and byte [slot+0x24],0xfb`（0xfb 清 bit2）后 `test [slot+0x24],2`（测 bit1）——
#               bit1 清 → 返回 0（进位组分臂）；bit1 置 → FUN_6f77d560 构造朝向四元数施加到栈顶、返回 1（跳过位组分臂）。
#               门一（bit0x100）的置位途径两通道（字节形态＋在库伪码）均为空 ⇒ 1.27 静态面门关。
#     「不继承」四体 FUN_6f77b4c0／b470／b450／b4a0 与三施加体（FUN_6f77bb80／b560／b620）内的触发条件。
#     行走器前置 FUN_6f77a650（根矩阵备份进 ctx+8..0x44 并归一化栈顶三行）与 FUN_6f77cc30 的参考向量
#     （c＝normalize([带+0x34]−[带+0x30])，落在 ctx+0x4c）。
#   不符点回 asm 裁定，不改钉值转绿。读数见 evidence/summaries/e0302-billboard-emu.txt，登记见 e0302.md 第 59 轮增补节。
#   确定性：固定种子；无时间戳；连续两次运行输出同 sha256。
# 用法: python -I probe_e0302_billboard_emu.py <Game.dll> <安装根目录> <输出摘要.txt>
#   安装根目录只用于 L 节语料普查（菜单 8 模型，经 evidence/parsers/probe_e0302_keyrange_corpus 的 MPQ 读取）。
# 依赖：uc_emu32（unicorn 2.1.4）；capstone（字节级钉值）；probe_e0302_pivot_trs_emu（合成节点对象与 T·R·S 模型）。
import contextlib
import hashlib
import importlib.util
import io
import json
import math
import random
import re
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


pt = _load("probe_e0302_pivot_trs_emu")     # NodeWorld（合成节点／数据段／矩阵栈）、trs_model、closev、cancel_bound
pe = pt.pe                                   # probe_e0302_sampler_emu：f32、fbits、GAME_SHA、执行台装载
uc = pt.uc
f32, fbits = pe.f32, pe.fbits
E_NODE = 0x6F77FB40      # 逐节点求值
E_GATE = 0x6F77C7F0      # 看板门
E_QORI = 0x6F77D560      # 朝向四元数体（仅 c7f0 后半调用）
E_LOCKZ = 0x6F77E210     # 节点旗标位 0x40 的消费体（在 FUN_6f77db20 的 BONE 臂里；两处调用站）
E_BB = {0x08: 0x6F77E650, 0x10: 0x6F77E830, 0x20: 0x6F77EA10, 0x38: 0x6F77E5A0}
E_TR, E_RT, E_SC = 0x6F77BB80, 0x6F77B560, 0x6F77B620
E_WALK = 0x6F77E290
E_NI_T, E_NI_R, E_NI_RS, E_NI_S = 0x6F77B4C0, 0x6F77B470, 0x6F77B450, 0x6F77B4A0
E_WRAP, E_COMB, E_NORM = 0x6F780200, 0x6F780070, 0x6F87DCE0
E_BASIS = 0x6F77C9D0
E_BACK = 0x6F77A650      # 根矩阵备份＋归一化
E_WALK0 = 0x6F77CC30     # 行走器（0x80 支）
G_MAT = 0x6FBEE648
EPS_CC = 2.0 ** -22       # [0x6f95a884]=0x34800000：cc30 归一化门（|v|² ≥ ε 才归一化）
N1 = 600                 # 单体对拍例数
N2 = 3072                # fb40 全程总例数（128 个旗标字节值 × 24）
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
IDENT12 = pt.IDENT12
ZERO3 = (0.0, 0.0, 0.0)


# =====================================================================================================================
# 一、独立模型（float64；与引擎执行互为独立通道；行向量约定，12 浮点行主序 3×4＝三个基向量行＋平移行）
# =====================================================================================================================
def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(v):
    inv = 1.0 / math.sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2])
    return [v[0] * inv, v[1] * inv, v[2] * inv]


def neg(v):
    return [-v[0], -v[1], -v[2]]


def rows34(r0, r1, r2):
    return list(r0) + list(r1) + list(r2) + [0.0, 0.0, 0.0]


def mat_mul(A, B):
    """FUN_6f1aa2b0：out = A·B。out[3i+j] = Σk A[3i+k]·B[3k+j]（i<3）；out[9+j] = Σk A[9+k]·B[3k+j] + B[9+j]。"""
    out = [0.0] * 12
    for i in range(3):
        for j in range(3):
            out[3 * i + j] = A[3 * i] * B[j] + A[3 * i + 1] * B[3 + j] + A[3 * i + 2] * B[6 + j]
    for j in range(3):
        out[9 + j] = A[9] * B[j] + A[10] * B[3 + j] + A[11] * B[6 + j] + B[9 + j]
    return out


def row_len(M, i):
    return math.sqrt(M[3 * i] ** 2 + M[3 * i + 1] ** 2 + M[3 * i + 2] ** 2)


def diag_len(M):
    """FUN_6f87dce0(栈顶, 4)：3×3 化为对角阵 diag(|行0|,|行1|,|行2|)（行 0=(|r0|,0,0)、行 1=(0,|r1|,0)、行 2=(0,0,|r2|)）；平移行不动。"""
    return [row_len(M, 0), 0.0, 0.0, 0.0, row_len(M, 1), 0.0, 0.0, 0.0, row_len(M, 2)] + list(M[9:12])


def norm_rows(M):
    """FUN_6f87dce0(栈顶, 2)：三行各自归一化；平移行不动。"""
    out = list(M)
    for i in range(3):
        out[3 * i:3 * i + 3] = unit(M[3 * i:3 * i + 3])
    return out


def scale_rows(M, s):
    """FUN_6f780230→FUN_6f1ab240：行 i ×= s_i；平移行不动。"""
    out = list(M)
    for i in range(3):
        for j in range(3):
            out[3 * i + j] = M[3 * i + j] * s[i]
    return out


def norm_model(M, fl):
    """FUN_6f87dce0(矩阵, 旗标)：&6==2 归一化；==4 取各行长；==6 置单位阵；&1 平移行清零。"""
    k = fl & 6
    out = norm_rows(M) if k == 2 else diag_len(M) if k == 4 else (list(IDENT12[0:9]) + list(M[9:12])) if k == 6 else list(M)
    if fl & 1:
        out[9:12] = [0.0, 0.0, 0.0]
    return out


def bb(M, c, arm):
    """看板体：arm∈{0x08,0x10,0x20,0x38}。返回 N·diag_len(M)。"""
    if arm == 0x08 or arm == 0x10:
        f = unit(M[0:3] if arm == 0x08 else M[3:6])
        r = unit(cross(neg(c), f))
        N = rows34(f, cross(f, r), r) if arm == 0x08 else rows34(cross(f, r), f, r)
    elif arm == 0x20:
        n = unit([-c[0], c[1], 0.0])
        N = rows34([n[0], -n[1], 0.0], [n[1], n[0], 0.0], [0.0, 0.0, 1.0])
    else:
        i = neg(c)
        o2 = unit([-i[1], i[0], 0.0])
        N = rows34(i, o2, cross(i, o2))
    return mat_mul(N, diag_len(M))


def basis_model(v):
    """FUN_6f77c9d0(&v, &o1, &o2, &o3)：o1=v 拷贝；o2=normalize((−v.y, v.x, 0))；o3=cross(v, o2)。"""
    o2 = unit([-v[1], v[0], 0.0])
    return list(v), o2, cross(v, o2)


def apply_tr(M, v):
    """平移行 += v·R(M)（R＝3×3；行向量约定）。"""
    out = list(M)
    for j in range(3):
        out[9 + j] = M[9 + j] + v[0] * M[j] + v[1] * M[3 + j] + v[2] * M[6 + j]
    return out


def rot(M, q):
    """FUN_6f1aac70：M ← S(q)·M（S＝按 (x,y,z,w) 读的旋转阵，行向量形；第 57 轮已对拍）。"""
    return pt.trs_model(M, None, q, None, [0.0, 0.0, 0.0])


# bak＝ctx+8 起的根矩阵备份窗口（15 浮点）：[0:3] 行 0（ctx+8）、[3:6] 行 1（+0x14）、[6:9] 行 2（+0x20）、
# [9:12] 三行长度（+0x2c）、[12:15] 平移行（+0x38）。
def ni_t(M, bak):
    """FUN_6f77b4c0(ecx=ctx+0x38)：FUN_6f87dce0(栈顶,1) 清平移行 → 平移行 += 根平移行·R。"""
    return apply_tr(norm_model(M, 1), bak[12:15])


def ni_r(M, bak):
    """FUN_6f77b470(ecx=ctx)：FUN_6f87dce0(栈顶,6) 三行置单位（平移行保留）→ 行 i ×= len_i（ctx+0x2c）→ 栈顶 ← {行0;行1;行2}·栈顶。"""
    return mat_mul(rows34(bak[0:3], bak[3:6], bak[6:9]), scale_rows(IDENT12, bak[9:12]))[0:9] + list(M[9:12])


def ni_rs(M, bak):
    """FUN_6f77b450(ecx=ctx)：FUN_6f87dce0(栈顶,4) → 栈顶 ← {行0;行1;行2}·栈顶。"""
    return mat_mul(rows34(bak[0:3], bak[3:6], bak[6:9]), diag_len(M))


def ni_s(M, bak):
    """FUN_6f77b4a0(ecx=ctx+0x2c)：FUN_6f87dce0(栈顶,2) 三行归一化 → 行 i ×= len_i。"""
    return scale_rows(norm_rows(M), bak[9:12])


def tr_model(A, t, Pn, Pp, fb, bak):
    """FUN_6f77bb80：t＝KGTR 采样（无轨取 0）；fb＝节点旗标字节。位 0 置：先走不继承四体，且 v＝P父＋t（不减父枢轴）。"""
    M = list(A)
    v = list(t)
    if fb & 1:
        M = ni_t(M, bak)
        k = fb & 6
        if k == 6:
            M = ni_r(M, bak)
        elif k == 4:
            M = ni_rs(M, bak)
        elif k == 2:
            M = ni_s(M, bak)
        v = [Pp[i] + t[i] for i in range(3)]
    return apply_tr(M, [Pn[i] - Pp[i] + v[i] for i in range(3)])


def rt_model(M, q, fb, bak):
    """FUN_6f77b560：(fb&7)==4 → b450；有旋转轨 → M ← S(q)·M。"""
    if (fb & 7) == 4:
        M = ni_rs(M, bak)
    return rot(M, q) if q is not None else M


def sc_model(M, s, fb, bak):
    """FUN_6f77b620：(fb&3)==2 → fb&4 ? b470 : b4a0；有缩放轨 → 行 i ×= s_i。"""
    if (fb & 3) == 2:
        M = ni_r(M, bak) if (fb & 4) else ni_s(M, bak)
    return scale_rows(M, s) if s is not None else M


def node_model(A, t, q, s, Pn, Pp, c, fb, bak):
    """FUN_6f77fb40（fb bit7＝0：CameraAnchored 臂 FUN_6f77e020 不在本模型内）。"""
    M = tr_model(A, t, Pn, Pp, fb, bak)
    k = fb & 0x38
    if k == 0x38:
        M = bb(M, c, 0x38)
    M = rt_model(M, q, fb, bak)
    if k in (0x08, 0x10, 0x20):
        M = bb(M, c, k)
    return sc_model(M, s, fb, bak)


def lockz_model(M, bak, c):
    """FUN_6f77e210(ecx=ctx, arg=float(ctx+0x40)＝bak 平移行 z)——节点旗标位 0x40 的消费体（在 FUN_6f77db20 的 BONE 臂里）：
    先 b450（栈顶 ← {bak 行}·diag(|栈顶行|)），再 平移行 −= c×10（z 分量以根平移行 z 为基）。"""
    M = ni_rs(M, bak)
    return M[0:9] + [M[9] - c[0] * 10.0, M[10] - c[1] * 10.0, bak[14] - c[2] * 10.0]


def ref_vec(A, B):
    """FUN_6f77cc30：v＝A−B（带+0x34 − 带+0x30）；|v|² ≥ ε 才归一化。"""
    v = [A[i] - B[i] for i in range(3)]
    n2 = sum(x * x for x in v)
    return unit(v) if n2 >= EPS_CC else v


# =====================================================================================================================
# 二、字节级钉值工具
# =====================================================================================================================
def ins_at(m, entry, addrs, span):
    code = bytes(m.mu.mem_read(entry, span))
    got = {}
    want = set(addrs)
    seq = []
    for ins in MD.disasm(code, entry):
        seq.append((ins.address, ins.mnemonic, "%s %s" % (ins.mnemonic, ins.op_str)))
        if ins.address in want:
            got[ins.address] = "%s %s" % (ins.mnemonic, ins.op_str)
    return got, seq


def scan_sites(m, targets):
    hits = {t: [] for t in targets}
    for name, va, vsize, raw, rsize in m.secs:
        if name != ".text":
            continue
        n = min(vsize, rsize)
        buf = m.data[raw:raw + n]
        sva = m.base + va
        for op, kind in ((0xE8, "call"), (0xE9, "jmp")):
            start = 0
            while True:
                i = buf.find(bytes([op]), start)
                if i < 0 or i + 5 > n:
                    break
                start = i + 1
                tgt = (sva + i + 5 + struct.unpack_from("<i", buf, i + 1)[0]) & 0xFFFFFFFF
                if tgt in hits:
                    hits[tgt].append((sva + i, kind))
    return hits


def text_bytes(m):
    """(.text 节起始 VA, 字节串)。"""
    for name, va, vsize, raw, rsize in m.secs:
        if name == ".text":
            return m.base + va, m.data[raw:raw + min(vsize, rsize)]
    raise SystemExit("无 .text")


def access_sites(m, disp, lo=None, hi=None):
    """对 [reg+disp8]（mod=01、非 SIB）的访问站：RMW／test／cmp／mov 读写。返回 [(va, 文本)]。
    只按操作码字节＋ModRM 形态筛，命中处再由 capstone 从该地址解码一条取文本（与 zero_scan_callers 同法，消费方回读上下文）。"""
    sva, buf = text_bytes(m)
    out = []
    for op in (0x81, 0x83, 0x80, 0xF6, 0xF7, 0x89, 0x8B, 0x88, 0x8A, 0xC6, 0xC7, 0x39, 0x3B, 0x85):
        i = buf.find(bytes([op]))
        while i >= 0:
            va = sva + i
            if (lo is None or lo <= va < hi) and i + 3 <= len(buf):
                mm = buf[i + 1]
                if (mm >> 6) == 1 and (mm & 7) != 4 and buf[i + 2] == disp:
                    ins = next(MD.disasm(buf[i:i + 12], va), None)
                    if ins is not None:
                        out.append((va, "%s %s" % (ins.mnemonic, ins.op_str)))
            i = buf.find(bytes([op]), i + 1)
    return sorted(out)


def abs_dword_sites(m, addr):
    sva, buf = text_bytes(m)
    pat = struct.pack("<I", addr)
    out = []
    i = buf.find(pat)
    while i >= 0:
        out.append(sva + i)
        i = buf.find(pat, i + 1)
    return out


def lib_pseudo_writers():
    """通道 2：在库 Ghidra C 伪码（evidence/raw 全库）里，凡对 `+ 0x54)` 的写／位操作表达式，按函数名归并去重。
    返回 {函数名: {表达式行}}（只收写形态：`+ 0x54) = ` 且左侧含 0x54；`*(.. + 0x54) = ...`）。"""
    rawdir = HERE.parent / "raw"
    res = {}
    for fp in sorted(rawdir.glob("*.json")):
        try:
            d = json.loads(fp.read_text(encoding="utf-8"))
        except Exception:
            continue
        for r in d.get("results", []) or []:
            for item in (r.get("result") or {}).get("content", []) or []:
                try:
                    pl = json.loads(item.get("text", ""))
                except Exception:
                    continue
                nres = pl.get("normalized_result") or pl if isinstance(pl, dict) else None
                if not isinstance(nres, dict):
                    continue
                texts = []
                for b in nres.get("items", []) or []:
                    if isinstance(b, dict) and isinstance(b.get("pseudocode"), str):
                        texts.append(b["pseudocode"])
                if isinstance(nres.get("pseudocode"), str):
                    texts.append(nres["pseudocode"])
                if isinstance(nres.get("normalized_result"), str):
                    texts.append(nres["normalized_result"])
                for tx in texts:
                    cur = None
                    for line in tx.splitlines():
                        s = line.strip()
                        if s.startswith(("void ", "undefined", "int ", "uint ", "float", "bool ", "char ", "byte ")):
                            k = s.find("FUN_")
                            if k >= 0:
                                cur = s[k:s.find("(", k)]
                        # 写形态：`*(T *)(基 + 0x54) = 右值`（右侧紧跟赋值号）；读形态 `x = *(T *)(基 + 0x54);` 不收
                        if cur and "+ 0x54)" in s and s.split("+ 0x54)", 1)[1][:5].lstrip().startswith("="):
                            res.setdefault(cur, set()).add(s)
    return res


# =====================================================================================================================
# 三、合成世界
# =====================================================================================================================
class BBWorld(pt.NodeWorld):
    def __init__(self, m):
        super().__init__(m)
        self.hit = {}
        self.c_seen = []
        for a in list(E_BB.values()) + [E_QORI, E_NI_T, E_NI_R, E_NI_RS, E_NI_S]:
            self.hit[a] = 0
            m.add_site_hook(a, self._probe(a))     # 入口处只计数/记录，不改 EIP（函数体照常执行）

    def _probe(self, a):
        def fn(mm):
            self.hit[a] += 1
            if a in E_BB.values():
                self.c_seen.append(mm.rf(mm.mu.reg_read(uc.xr.UC_X86_REG_ECX), 3))
        return fn

    def set_c(self, c):
        self.m.wf(self.ctx + 0x4C, *c)

    def set_bak(self, bak):
        self.m.wf(self.ctx + 8, *bak)

    def bak(self):
        return self.m.rf(self.ctx + 8, 15)

    def hits_bb(self):
        return sum(self.hit[a] for a in E_BB.values())


def rnd_vec(rnd, lo, hi):
    return [f32(rnd.uniform(lo, hi)) for _ in range(3)]


def rnd_mat(rnd):
    return [f32(rnd.uniform(-3, 3)) for _ in range(9)] + [f32(rnd.uniform(-50, 50)) for _ in range(3)]


def rnd_quat(rnd):
    v = [rnd.gauss(0, 1) for _ in range(4)]
    n = math.sqrt(sum(x * x for x in v))
    return tuple(f32(x / n) for x in v)


def rnd_c(rnd):
    """参考向量：模在 0.3..3（避开看板体归一化的除零与退化叉积）。"""
    while True:
        c = rnd_vec(rnd, -2.0, 2.0)
        if 0.3 <= math.sqrt(sum(x * x for x in c)) <= 3.0:
            return c


def rnd_s(rnd):
    return [f32(rnd.uniform(0.5, 2.0)) for _ in range(3)]


def rnd_bak(rnd):
    """合成的根矩阵备份窗口：三行（模 ≥0.5，免 ni_r/ni_s 退化）＋长度＋平移行。"""
    rows = [rnd_vec(rnd, -3, 3) for _ in range(3)]
    for r in rows:
        n = math.sqrt(sum(x * x for x in r))
        if n < 0.5:
            r[0] = f32(r[0] + 1.5)
    return rows[0] + rows[1] + rows[2] + [f32(rnd.uniform(0.5, 2.0)) for _ in range(3)] + rnd_vec(rnd, -50, 50)


def main():
    dll, root, out_path = sys.argv[1], sys.argv[2], (sys.argv[3] if len(sys.argv) > 3 else "")
    L = []
    asserts = []

    def A(cond, msg):
        asserts.append(bool(cond))
        L.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    def close(got, want, atol=3e-5):
        return pt.closev(got, want, 3e-5, atol)

    L.append("# E-0302 第 59 轮：节点旗标臂（看板／不继承）真实字节执行对拍（uc_emu32/unicorn %s；零桥零进程）" % uc.unicorn.__version__)
    L.append("")
    # ================= A =================
    L.append("A. 身份与工具")
    digest = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    L.append("  Game.dll sha256 = %s" % digest)
    A(digest == pe.GAME_SHA, "Game.dll sha256 与基准一致")
    m = uc.Machine(dll)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = uc.selftest(m)
    A(ok, "uc_emu32 标定自检全过（%s）" % buf.getvalue().strip().splitlines()[-1].replace("-- 自检 ", "").replace(" PASS", " 项过"))
    W = BBWorld(m)
    rnd = random.Random(0x5B01)
    L.append("")
    # ================= B =================
    L.append("B. 字节级钉值（capstone 线性反汇编＋字节直读；地址＝Game.dll 首选基址）")
    want = {
        # fb40：调用序；四看板体实参 ECX=ctx+0x4c
        0x6F77FB53: "test al, 0x10", 0x6F77FBC8: "test byte ptr [ebx + 0xb1], 0x80", 0x6F77FBDC: "call 0x6f77e020",
        0x6F77FBEA: "call 0x6f77bb80", 0x6F77FBF2: "test dword ptr [eax + 0x54], 0x100", 0x6F77FBF9: "je 0x6f77fc0d",
        0x6F77FC00: "call 0x6f77c7f0", 0x6F77FC05: "test eax, eax", 0x6F77FC07: "jne 0x6f77fca7",
        0x6F77FC14: "and eax, 0x38", 0x6F77FC17: "add eax, -8", 0x6F77FC1A: "cmp eax, 0x30", 0x6F77FC1D: "ja 0x6f77fc9e",
        0x6F77FC26: "jmp dword ptr [eax*4 + 0x6f77fcbc]",
        0x6F77FC31: "call 0x6f77b560", 0x6F77FC36: "lea ecx, [edi + 0x4c]", 0x6F77FC39: "call 0x6f77e650",
        0x6F77FC42: "call 0x6f77b620",
        0x6F77FC54: "call 0x6f77b560", 0x6F77FC59: "lea ecx, [edi + 0x4c]", 0x6F77FC5C: "call 0x6f77e830",
        0x6F77FC65: "call 0x6f77b620",
        0x6F77FC77: "call 0x6f77b560", 0x6F77FC7C: "lea ecx, [edi + 0x4c]", 0x6F77FC7F: "call 0x6f77ea10",
        0x6F77FC88: "call 0x6f77b620",
        0x6F77FC96: "lea ecx, [edi + 0x4c]", 0x6F77FC99: "call 0x6f77e5a0", 0x6F77FCA2: "call 0x6f77b560",
        0x6F77FCAB: "call 0x6f77b620",
        # c7f0：`and [slot+0x24],0xfb`（清 bit2）后 `test [slot+0x24],2`（测 bit1）
        0x6F77C803: "mov eax, dword ptr [edi + 0x18]", 0x6F77C806: "mov esi, dword ptr [eax + esi*4]",
        0x6F77C809: "and byte ptr [esi + 0x24], 0xfb", 0x6F77C80D: "test byte ptr [esi + 0x24], 2",
        0x6F77C811: "jne 0x6f77c81e", 0x6F77C815: "xor eax, eax", 0x6F77C81B: "ret 4", 0x6F77C879: "call 0x6f77d560",
        0x6F77C87E: "test byte ptr [edi + 0x54], 0x10", 0x6F77C8C3: "call 0x6f1aac70", 0x6F77C8D3: "ret 4",
        # 看板四体：取行、旗标 4、组合
        0x6F77E676: "movq xmm0, qword ptr [eax]", 0x6F77E68C: "mov eax, dword ptr [eax + 8]",
        0x6F77E7D5: "mov ecx, 4", 0x6F77E813: "call 0x6f780200", 0x6F77E825: "call 0x6f780070",
        0x6F77E856: "movq xmm0, qword ptr [eax + 0xc]", 0x6F77E86D: "mov eax, dword ptr [eax + 0x14]",
        0x6F77EB24: "call 0x6f780200", 0x6F77EB36: "call 0x6f780070", 0x6F77EA42: "mov dword ptr [esp + 0x20], 0x3f800000",
        0x6F77E5BB: "mov dword ptr [ebp - 0x24], 0", 0x6F77E5F1: "mov dword ptr [ebp - 0x18], 0",
        0x6F77E621: "call 0x6f77c9d0", 0x6F77E626: "mov ecx, 4", 0x6F77E62B: "call 0x6f780200",
        0x6F77E63A: "call 0x6f780070",
        # 原语
        0x6F780200: "mov edx, ecx", 0x6F780202: "mov ecx, dword ptr [0x6fbee648]", 0x6F780208: "jmp 0x6f87dce0",
        0x6F87DCEA: "mov ebx, edx", 0x6F87DCEE: "and eax, 6", 0x6F87DD0B: "mov dword ptr [esi], 0x3f800000",
        0x6F87DF85: "test bl, 1", 0x6F87DF8A: "mov dword ptr [esi + 0x24], 0",
        0x6F7800F3: "call 0x6f1aa2b0", 0x6F7800D8: "push esi", 0x6F7800B1: "lea edx, [ebp - 0x30]",
        # 不继承四体
        0x6F77B4C3: "mov ecx, 1", 0x6F77B4C8: "call 0x6f780200", 0x6F77B473: "mov ecx, 6", 0x6F77B478: "call 0x6f780200",
        0x6F77B480: "call 0x6f780230", 0x6F77B485: "lea eax, [esi + 0x20]", 0x6F77B489: "lea edx, [esi + 0x14]",
        0x6F77B48C: "lea ecx, [esi + 8]", 0x6F77B48F: "call 0x6f780070",
        0x6F77B453: "mov ecx, 4", 0x6F77B458: "call 0x6f780200", 0x6F77B45D: "lea eax, [esi + 0x20]",
        0x6F77B461: "lea edx, [esi + 0x14]", 0x6F77B464: "lea ecx, [esi + 8]", 0x6F77B467: "call 0x6f780070",
        0x6F77B4A3: "mov ecx, 2", 0x6F77B4A8: "call 0x6f780200", 0x6F77B4AD: "mov ecx, esi", 0x6F77B4B0: "jmp 0x6f780230",
        0x6F77B47D: "lea ecx, [esi + 0x2c]",
        # 三施加体的触发条件
        0x6F77BC46: "test byte ptr [ebx + 0xb1], 1", 0x6F77BC50: "je 0x6f77bca8", 0x6F77BC52: "lea ecx, [esi + 0x38]",
        0x6F77BC55: "call 0x6f77b4c0", 0x6F77BC61: "and eax, 6", 0x6F77BC64: "cmp eax, 6", 0x6F77BC69: "mov ecx, esi",
        0x6F77BC6B: "call 0x6f77b470", 0x6F77BC72: "test al, 4", 0x6F77BC76: "mov ecx, esi", 0x6F77BC78: "call 0x6f77b450",
        0x6F77BC7F: "test al, 2", 0x6F77BC83: "lea ecx, [esi + 0x2c]", 0x6F77BC86: "call 0x6f77b4a0",
        0x6F77BCA8: "mov eax, dword ptr [ebp + 8]", 0x6F77BCB0: "subss xmm0, dword ptr [edi + 4]",
        0x6F77BC99: "addss xmm5, dword ptr [ebp - 0xc]",
        0x6F77B575: "and al, 7", 0x6F77B577: "cmp al, 4", 0x6F77B57B: "call 0x6f77b450",
        0x6F77B637: "and al, 3", 0x6F77B639: "cmp al, 2", 0x6F77B63D: "test cl, 4", 0x6F77B644: "call 0x6f77b470",
        0x6F77B64E: "call 0x6f77b4a0", 0x6F77B6F6: "call 0x6f780230",
        # cc30：参考向量与 ctx 落位（esp 在 0x6f77cc4f 的 bfe0 返回后不再变化直到 a650 调用）
        0x6F77CC36: "sub esp, 0x78", 0x6F77CC54: "mov eax, dword ptr [esi + 0x34]",
        0x6F77CC57: "mov ecx, dword ptr [esi + 0x30]", 0x6F77CC62: "subss xmm0, dword ptr [ecx]",
        0x6F77CC5A: "mov dword ptr [esp + 0x70], esi", 0x6F77CC89: "movss dword ptr [esp + 0x74], xmm0",
        0x6F77CCD6: "movss xmm0, dword ptr [0x6f95a884]", 0x6F77CD0E: "movss dword ptr [esp + 0x74], xmm0",
        0x6F77CD2F: "lea ecx, [esp + 0x28]", 0x6F77CD33: "call 0x6f77a650", 0x6F77CDA2: "call 0x6f77e290",
        # 位 0x40 的消费体 FUN_6f77e210 与其在类型分派 FUN_6f77db20（及其副本 FUN_6f77df10）BONE 臂里的调用点
        0x6F77E219: "call 0x6f77b450", 0x6F77E224: "movss xmm3, dword ptr [0x6f97b4a0]",
        0x6F77E22C: "movss xmm1, dword ptr [esi + 0x54]", 0x6F77E242: "movss xmm0, dword ptr [esi + 0x4c]",
        0x6F77E258: "subss xmm4, xmm0", 0x6F77E25C: "movss xmm0, dword ptr [esi + 0x50]", 0x6F77E266: "subss xmm2, xmm0",
        0x6F77E26A: "movss xmm0, dword ptr [ebp + 8]", 0x6F77E26F: "subss xmm0, xmm1",
        0x6F77DE9B: "test byte ptr [esi + 0xb1], 0x40", 0x6F77DEA4: "movss xmm0, dword ptr [edi + 0x40]",
        0x6F77DEA9: "push ecx", 0x6F77DEAA: "movss dword ptr [esp], xmm0", 0x6F77DEAF: "call 0x6f77e210",
        0x6F77DFC6: "test byte ptr [edi + 0xb1], 0x40", 0x6F77DFCF: "movss xmm0, dword ptr [esi + 0x40]",
        0x6F77DFDA: "call 0x6f77e210", 0x6F77DEBD: "mov eax, dword ptr [edi + 0x48]",
        # 参考向量两个 vec3 的上游实参序（非 0 路 FUN_6f76f9b0 → FUN_6f7637e0 → FUN_6f12f0a0 → FUN_6f12e900）：
        # 槽 #8（target）读入 [ebp-0xc]、槽 #7（eye）读入 [ebp-0x18]；压栈序 ⇒ 带+0x30=eye、带+0x34=target
        0x6F76F9CC: "mov edx, 8", 0x6F76F9EF: "call 0x6f18ea90", 0x6F76F9F7: "mov edx, 7",
        0x6F76F9FF: "call 0x6f18ea90", 0x6F76FA17: "push ecx", 0x6F76FA1D: "push eax",
        0x6F76FA1E: "lea eax, [ebp - 0x18]", 0x6F76FA21: "push eax", 0x6F76FA29: "call 0x6f7637e0",
        0x6F76383F: "push dword ptr [ebp + 0xc]", 0x6F763844: "push dword ptr [ebp + 8]", 0x6F763847: "push ecx",
        0x6F76384B: "movss dword ptr [esp], xmm0", 0x6F763850: "call 0x6f12f0a0",
        0x6F12F146: "push dword ptr [ebp + 0x10]", 0x6F12F14B: "push dword ptr [ebp + 0xc]", 0x6F12F150: "call 0x6f12e900",
        0x6F12EA05: "mov eax, dword ptr [ebp + 8]", 0x6F12EA08: "mov dword ptr [ebp - 0x30], eax",
        0x6F12EA0B: "mov eax, dword ptr [ebp + 0xc]", 0x6F12EA0E: "mov dword ptr [ebp - 0x2c], eax",
        0x6F12EA25: "mov ecx, dword ptr [eax + 0x98]", 0x6F12EA2B: "call 0x6f77c260",
    }
    entries = ((0x6F77FB40, 0x170), (0x6F77C7F0, 0x1000), (0x6F77E650, 0x1000), (0x6F77E830, 0x1000), (0x6F77EA10, 0x1000),
               (0x6F77E5A0, 0x1000), (0x6F780200, 0x1000), (0x6F87DCE0, 0x1000), (0x6F780070, 0x1000), (0x6F77B4C0, 0x1000),
               (0x6F77B470, 0x1000), (0x6F77B450, 0x1000), (0x6F77B4A0, 0x1000), (0x6F77BB80, 0x1000), (0x6F77B560, 0x1000),
               (0x6F77B620, 0x1000), (0x6F77CC30, 0x180), (0x6F77E210, 0x1000), (0x6F77DB20, 0x1000), (0x6F77DF10, 0x1000),
               (0x6F76F9B0, 0x1000), (0x6F7637E0, 0x1000), (0x6F12F0A0, 0x1000), (0x6F12E900, 0x1000))
    got = {}
    seq_cc = None
    for ent, span in entries:
        g, seq = ins_at(m, ent, [a for a in want if ent <= a < ent + span], span)
        got.update(g)
        if ent == E_WALK0:
            seq_cc = seq
    miss = sorted(a for a in want if got.get(a) != want[a])
    A(not miss, "逐指令断言 %d 条全中%s" % (len(want), "" if not miss else "；不符=" + " ".join(
        "0x%08x:%r≠%r" % (a, got.get(a), want[a]) for a in miss)))
    mid = [(a, mn) for a, mn, _ in seq_cc if 0x6F77CC54 <= a < 0x6F77CD2F]
    A(not any(x in ("push", "pop") for _, x in mid),
      "cc30：0x6f77cc54..0x6f77cd2f 之间零 push/pop ⇒ [esp+0x28]（行走器 ctx）与 [esp+0x74] 同一 esp；0x74−0x28=0x4c ⇒ 参考向量落在 ctx+0x4c")
    A(got.get(0x6F77CC62) == "subss xmm0, dword ptr [ecx]" and got.get(0x6F77CC54) == "mov eax, dword ptr [esi + 0x34]"
      and got.get(0x6F77CC57) == "mov ecx, dword ptr [esi + 0x30]",
      "cc30：v = [带+0x34] − [带+0x30]；|v|² ≥ [0x6f95a884]=%.9g 才归一化（seta al 取 ε>|v|² 则跳过）；[esp+0x70]=带 ⇒ ctx+0x48=带" % EPS_CC)
    jt = list(struct.unpack("<4I", m.r(0x6F77FCBC, 16)))
    bt = list(m.r(0x6F77FCD0, 0x31))
    A(jt == [0x6F77FC2D, 0x6F77FC50, 0x6F77FC73, 0x6F77FC96] and bt[0] == 0 and bt[8] == 1 and bt[0x18] == 2 and bt[0x30] == 3
      and all(x == 4 for i, x in enumerate(bt) if i not in (0, 8, 0x18, 0x30)),
      "fb40 跳转表 @0x6f77fcbc={%s}；字节表 @0x6f77fcd0（索引＝旗标&0x38−8）：0→e650（旋转后） 8→e830 0x18→ea10 "
      "0x30→e5a0（旋转前） 其余→无看板" % ",".join("0x%08x" % v for v in jt))
    A(m.rf(0x6F950D8C, 1) == [1.0] and list(struct.unpack("<4I", m.r(0x6F95A590, 16))) == [0x80000000] * 4
      and m.rf(0x6F95FEC0, 4) == [0.0, 0.0, 0.0, 1.0] and m.rf(0x6F95A884, 1) == [EPS_CC] and m.rf(0x6F97B4A0, 1) == [10.0],
      "常量：0x6f950d8c=1.0f；0x6f95a590=符号掩码×4；0x6f95fec0=(0,0,0,1)；0x6f95a884=2^-22；0x6f97b4a0=10.0f")
    sites = scan_sites(m, [E_GATE, E_QORI, E_NODE, E_BACK, E_WALK0, E_LOCKZ] + list(E_BB.values()) + [E_NI_T, E_NI_R, E_NI_RS, E_NI_S, E_WRAP, E_COMB])
    exp = {
        E_GATE: [(0x6F77FC00, "call")], E_QORI: [(0x6F77C879, "call")], E_NODE: [(0x6F77E352, "call")],
        E_LOCKZ: [(0x6F77DEAF, "call"), (0x6F77DFDA, "call")],
        E_BACK: [(0x6F77CBB3, "call"), (0x6F77CD33, "call")], E_WALK0: [(0x6F77C26C, "call")],
        E_BB[0x08]: [(0x6F77FC39, "call"), (0x6F77FD50, "call")], E_BB[0x10]: [(0x6F77FC5C, "call"), (0x6F77FD70, "call")],
        E_BB[0x20]: [(0x6F77FC7F, "call"), (0x6F77FD90, "call")], E_BB[0x38]: [(0x6F77FC99, "call"), (0x6F77FDA7, "call")],
        E_NI_T: [(0x6F77BC55, "call")], E_NI_R: [(0x6F77B644, "call"), (0x6F77BC6B, "call"), (0x6F77E14B, "call")],
        E_NI_RS: [(0x6F77B57B, "call"), (0x6F77BC78, "call"), (0x6F77E219, "call")],
        E_NI_S: [(0x6F77B64E, "call"), (0x6F77BC86, "call")],
        E_WRAP: [(a, "call") for a in (0x6F77B458, 0x6F77B478, 0x6F77B4A8, 0x6F77B4C8, 0x6F77C7CE, 0x6F77E62B, 0x6F77E813,
                                       0x6F77E9F4, 0x6F77EB24, 0x6F77F223)],
        E_COMB: [(a, "call") for a in (0x6F77B467, 0x6F77B48F, 0x6F77C7DA, 0x6F77E63A, 0x6F77E825, 0x6F77EA06, 0x6F77EB36)],
    }
    bad = {hex(k): (sorted(v), sorted(exp[k])) for k, v in sites.items() if sorted(v) != sorted(exp[k])}
    A(not bad, "E8/E9 rel32 全 .text 直呼/尾跳站逐函数等于在档清单%s" % ("" if not bad else "；不符=" + repr(bad)))
    A(sites[E_QORI] == [(0x6F77C879, "call")], "⇒ FUN_6f77d560（朝向四元数体）唯一进入点在 FUN_6f77c7f0 后半段；四看板体各两站＝fb40 与 0x6f77fd10（fb40 的精简副本，同一套位组分臂）")
    A(sites[E_LOCKZ] == [(0x6F77DEAF, "call"), (0x6F77DFDA, "call")],
      "⇒ FUN_6f77e210（旗标位 0x40 的消费体）两处调用站＝类型分派 FUN_6f77db20（0x80 支 e290 用）与其副本 FUN_6f77df10（非 0x80 支 e3c0 用）的 BONE 臂")
    L.append("  调用站清单：" + "；".join("0x%08x←%s" % (k, ",".join("0x%08x%s" % (a, "" if s == "call" else "(jmp)") for a, s in sorted(v)))
                                        for k, v in sorted(sites.items())))
    A(not miss, "参考向量上游实参序（指令钉值，未做跨函数执行对拍）：FUN_6f76f9b0 先以 edx=8 读槽 #8（target）入 [ebp-0xc]、"
                "再以 edx=7 读槽 #7（eye）入 [ebp-0x18]；压栈自低到高 &eye／&target／浮点／ecx ⇒ FUN_6f7637e0(eye, target)；"
                "FUN_6f7637e0 与 FUN_6f12f0a0 各自原序转压 ⇒ FUN_6f12e900(节点, 带, eye, target)；带+0x30←eye、带+0x34←target"
                " ⇒ 参考向量 v = target − eye（相机前向）；E-0276⑤「FUN_6f7637e0(目标,位置)」的实参序读反＝勘正候选")
    L.append("")
    # ================= C =================
    L.append("C. 门二 FUN_6f77c7f0(ctx, 本节点枢轴) 执行读数（姿态槽记录 +0x24 取 0..255；动画对象 +0x54∈{0,0x100}；后半段所需对象已合成）")
    slot_rec = m.alloc(0x60)
    slot_arr = m.alloc(8)
    objs = m.alloc(12 * 16)                # [动画对象+0xdc] 数组：12 字节步 vec3 ×16（下标＝槽记录 +0x25）
    m.w32(W.node + 0xDC, objs)
    m.wf(objs, *[f32(rnd.uniform(-300, 300)) for _ in range(48)])
    pn, pp = m.alloc(16), m.alloc(16)
    m.wf(pn, 1.0, 2.0, 3.0)
    m.wf(pp, 0.0, 0.0, 0.0)
    rec = W.make_rec(m.alloc(0x100), 0, 0, 0, None, None, None)
    m.w32(slot_arr, slot_rec, slot_rec + 8)
    m.w32(W.node + 0x18, slot_arr)        # 本节与 C2 节把槽组改指姿态槽记录；节末复原
    badc = {"返回值": 0, "+0x24 写值": 0, "d560 命中": 0, "栈": 0}
    rets = {}
    for fl in (0, 0x100):
        W.set_flags(fl)
        for v in range(256):
            m.w(slot_rec + 0x24, bytes([v, 0x0D]))
            W.set_bak(rnd_bak(rnd))
            W.set_mat(rnd_mat(rnd))
            h0 = W.hit[E_QORI]
            eax, esp = m.call(E_GATE, args=(pn,), ecx=W.ctx, edx=rec)
            want = 1 if v & 2 else 0
            rets.setdefault((v & 2, fl), set()).add(eax)
            badc["返回值"] += eax != want
            badc["+0x24 写值"] += m.r(slot_rec + 0x24, 2) != bytes([v & 0xFB, 0x0D])
            badc["d560 命中"] += (W.hit[E_QORI] - h0) != want
            badc["栈"] += esp != uc.STACK_TOP - 0x100
    L.append("  512 例返回值集合（按 槽 bit1×动画旗标）=%s；不符数=%s" % (
        {("bit1=%d,fl=0x%x" % k): sorted(v) for k, v in sorted(rets.items())}, badc))
    A(not any(badc.values()),
      "门二：先 `and [slot+0x24],0xfb`（0xfb=11111011b，清 bit2）再 `test [slot+0x24],2`（测 bit1）——bit1 清→返回 0、d560 零执行；"
      "bit1 置→经 FUN_6f77d560 构造朝向四元数并施加到栈顶、返回 1")
    # ---- C2. 门一：动画对象 +0x54 bit0x100 的置位途径（两通道） ----
    L.append("")
    L.append("C2. 门一（动画对象 +0x54 bit0x100）置位途径——负结论两通道")
    sva, tbuf = text_bytes(m)
    imm = b"\x00\x01\x00\x00"
    ops = []
    for op in (0x81, 0xF7):
        i = tbuf.find(bytes([op]))
        while i >= 0:
            for mod, ln in ((1, 7), (2, 10)):
                if i + ln <= len(tbuf):
                    mm = tbuf[i + 1]
                    disp_ok = (mod == 1 and (mm & 7) != 4 and tbuf[i + 2] == 0x54 and tbuf[i + 3:i + 7] == imm) or \
                               (mod == 2 and (mm & 7) != 4 and tbuf[i + 2:i + 6] == b"\x54\x00\x00\x00" and tbuf[i + 6:i + 10] == imm)
                    if (mm >> 6) == mod and disp_ok and (op == 0x81 or ((mm >> 3) & 7) == 0):
                        ins = next(MD.disasm(tbuf[i:i + ln], sva + i), None)
                        ops.append((sva + i, "%s %s" % (ins.mnemonic, ins.op_str)))
            i = tbuf.find(bytes([op]), i + 1)
    L.append("  通道 1（字节形态，全 .text）：`81/F7` 对 [reg+0x54]（mod=01/10，非 SIB）带立即数 0x100 的站＝%s" % (
        " ".join("0x%08x %s" % x for x in ops)))
    A(len(ops) == 1 and ops[0][0] == 0x6F77FBF2 and ops[0][1].startswith("test"),
      "全 .text 对 +0x54 的 0x100 立即数操作只有 FUN_6f77fb40 的这一条 test（读），无任何 or/add/and 写站")
    band_lo, band_hi = 0x6F778000, 0x6F78A000
    acc = access_sites(m, 0x54, band_lo, band_hi)
    rmw = [(a, t) for a, t in acc if t.split()[0] in ("or", "and", "xor", "add", "sub")]
    L.append("  动画带 0x%08x..0x%08x 内对 [reg+0x54] 的位操作站 %d 处：%s" % (
        band_lo, band_hi, len(rmw), "；".join("0x%08x %s" % x for x in rmw)))
    setters = [t for _, t in rmw if t.split()[0] != "and"]
    A(all((int(t.split(", ")[1], 16) & 0x100) == 0 for t in setters),
      "其中能置位的 or/add/xor/sub 站（%d 处）立即数均不含 bit 0x100；and 站只能清位 ⇒ 位操作不能置 bit 0x100" % len(setters))
    writers = lib_pseudo_writers()
    hexre = re.compile(r"0x[0-9a-f]+")

    def rhs_class(line):
        """右值分类：'and'（只能清位）；'or'（| 之后的立即数可置位）；'imm'（纯立即数赋值）；'other'（实参/拷贝/拼接，无位运算）。"""
        rhs = line.split("=", 1)[1]
        if "||" in rhs:
            return "other", False
        if "&" in rhs:
            return "and", False
        if "|" in rhs:
            tail = rhs.split("|", 1)[1]
            return "or", any((int(x, 16) & 0x100) for x in hexre.findall(tail))
        vals = hexre.findall(rhs)
        return ("imm", any((int(x, 16) & 0x100) for x in vals)) if vals else ("other", False)
    cls = {}
    hit100 = {}
    for f, v in writers.items():
        for s in v:
            k, bad100 = rhs_class(s)
            cls.setdefault(k, set()).add(f)
            if bad100:
                hit100.setdefault(f, []).append(s)
    L.append("  通道 2（在库 Ghidra 伪码全库）：对 `+ 0x54)` 的写表达式共 %d 个函数；右值分类（函数数）＝%s；可置位右值含 bit 0x100 的＝%s" % (
        len(writers), {k: len(v) for k, v in sorted(cls.items())}, hit100 or "无"))
    A(not hit100, "在库伪码全库：or／纯立即数赋值的右值位型均不含 bit 0x100，and 站只能清位（独立于字节形态的第二通道）")
    L.append("  通道 2 的『其他』右值（实参/拷贝，无位运算）所在函数：%s（无一在动画带 0x6f778000..0x6f78a000）" % sorted(cls.get("other", set())))
    A(not any(0x6F778000 <= int(f[4:], 16) < 0x6F78A000 for f in cls.get("other", set())),
      "动画带内对 +0x54 的非位运算写站不在在库伪码命中集内（ctor／赋值算子的写入形态＝整字段实参拷贝，由通道 1 的字节扫描与 E-0302 事实⑪ 覆盖）")
    L.append("  通道 2 的 or／纯立即数赋值右值：or=%s；imm=%s" % (
        sorted((f, sorted(x for x in writers[f] if rhs_class(x)[0] == "or")) for f in cls.get("or", set())),
        sorted((f, sorted(x for x in writers[f] if rhs_class(x)[0] == "imm")) for f in cls.get("imm", set()))))
    m_ref = abs_dword_sites(m, 0x6FBEE63C)
    L.append("  全局 OR 掩码 DAT_6fbee63c 的绝对地址出现站＝%s；唯一写站 FUN_6f77a400（0x6f77a404 `or …,8`／0x6f77a40c `and …,~8`）只动 bit3" % (
        " ".join("0x%08x" % a for a in m_ref)))
    i1 = next(MD.disasm(tbuf[0x6F77A404 - sva:0x6F77A404 - sva + 12], 0x6F77A404), None)
    i2 = next(MD.disasm(tbuf[0x6F77A40C - sva:0x6F77A40C - sva + 12], 0x6F77A40C), None)
    L.append("  FUN_6f77a400 体：%s；%s" % ((i1.mnemonic + " " + i1.op_str) if i1 else "?", (i2.mnemonic + " " + i2.op_str) if i2 else "?"))
    A(m_ref == [0x6F77A21E, 0x6F77A406, 0x6F77A40E] and i1 is not None and i1.mnemonic == "or"
      and i1.op_str == "dword ptr [0x6fbee63c], 8" and i2 is not None and i2.mnemonic == "and"
      and i2.op_str == "dword ptr [0x6fbee63c], 0xfffffff7",
      "DAT_6fbee63c 值域⊆{0,8}（FUN_6f77a400：或 8／与 ~8，零直呼/尾跳站）；动画对象 +0x54 的其余写站＝ctor 实参（E-0302 事实⑪：{0x80,0,0,0}）、"
      "赋值拷贝、`&=~0x20` 写回 ⇒ bit0x100 无置位途径")
    # ---- C3. 两道门在 FUN_6f77fb40 里的开合（结构断言） ----
    L.append("")
    L.append("C3. 两道门在 FUN_6f77fb40 里的开合（节点旗标 0x08；结构断言）")
    m.w32(W.node + 0x18, W.slots_arr)
    st = {}
    for afl in (0, 0x100):
        for sv in (0x00, 0x02):
            W.set_bak(rnd_bak(rnd))
            W.set_c(rnd_c(rnd))
            m.w(W.slots + 0x24, bytes([sv, 0x0D]))
            W.setup([(0, 1000)], 0, 0, afl)
            rec = W.make_rec(m.alloc(0x100), 0, 0, 0x08, None, None, None)
            W.set_mat(rnd_mat(rnd))
            h0 = (W.hit[E_QORI], W.hits_bb())
            m.call(E_NODE, args=(pn, pp), ecx=W.ctx, edx=rec)
            st[(afl, sv)] = (W.hit[E_QORI] - h0[0], W.hits_bb() - h0[1], m.r(W.slots + 0x24, 1)[0])
    L.append("  (动画旗标, 槽+0x24) → (d560 命中, 看板体命中, 槽+0x24 终值)：%s" % st)
    A(st[(0, 0x02)] == (0, 1, 0x02) and st[(0, 0x00)] == (0, 1, 0x00),
      "门一关（bit0x100 清）：门二不被调（槽 +0x24 不被改写），走位组分臂")
    A(st[(0x100, 0x02)] == (1, 0, 0x02) and st[(0x100, 0x00)] == (0, 1, 0x00),
      "门一开：门二被调——槽 bit1 置 ⇒ d560 执行 1 次、位组分臂被跳过（看板体零命中）、返回 1；槽 bit1 清 ⇒ 清 bit2、返回 0、走位组分臂")
    A(all(st[k][2] == k[1] & 0xFB or k[0] == 0 for k in st),
      "⇒ 对 1.27 静态面（门一恒关）：FUN_6f77c7f0 与 FUN_6f77d560 在逐节点求值里不可达；菜单看板节点只走位组臂")
    L.append("")
    # ================= D =================
    L.append("D. 原语：FUN_6f87dce0 旗标、FUN_6f780070 组合、FUN_6f77c9d0 三输出（各 N=%d）" % (N1 // 2))
    badn = {}
    for fl in range(8):
        k = 0
        for _ in range(N1 // 8):
            M0 = rnd_mat(rnd)
            W.set_mat(M0)
            m.call(E_WRAP, ecx=fl)
            k += not close(W.mat(), norm_model(M0, fl), 1e-6)
        badn[fl] = k
    L.append("  FUN_6f780200(旗标)→FUN_6f87dce0(栈顶)：旗标 0..7 不符数=%s" % badn)
    A(not any(badn.values()),
      "&6==2 三行各自归一化；==4 化对角阵 diag(|行0|,|行1|,|行2|)；==6 三行置单位（平移行保留）；&1 平移行清零；其余不动（作用对象＝全局矩阵栈顶 [0x6fbee648]）")
    badc = 0
    a0, a1, a2 = m.alloc(16), m.alloc(16), m.alloc(16)
    for _ in range(N1 // 2):
        M0 = rnd_mat(rnd)
        r0, r1, r2 = rnd_vec(rnd, -3, 3), rnd_vec(rnd, -3, 3), rnd_vec(rnd, -3, 3)
        m.wf(a0, *r0)
        m.wf(a1, *r1)
        m.wf(a2, *r2)
        W.set_mat(M0)
        m.call(E_COMB, args=(a2,), ecx=a0, edx=a1)
        badc += not close(W.mat(), mat_mul(rows34(r0, r1, r2), M0), 1e-5)
    L.append("  FUN_6f780070(&行0,&行1,&行2)：栈顶 ← {行0;行1;行2;0}·栈顶  不符=%d/%d" % (badc, N1 // 2))
    A(badc == 0, "FUN_6f780070：栈顶 ← N·栈顶（FUN_6f1aa2b0：out=A·B，A＝新三行、B＝原栈顶；N 平移行＝0 ⇒ 原平移行保留）")
    badb = 0
    o2, o3, o4 = m.alloc(16), m.alloc(16), m.alloc(16)
    for _ in range(N1 // 2):
        v = rnd_c(rnd)
        m.wf(a0, *v)
        m.w(o2, b"\0" * 16)
        m.w(o3, b"\0" * 16)
        m.w(o4, b"\0" * 16)
        m.call(E_BASIS, args=(o3, o4), ecx=a0, edx=o2)
        e1, e2, e3 = basis_model(v)
        badb += not (close(m.rf(o2, 3), e1) and close(m.rf(o3, 3), e2) and close(m.rf(o4, 3), e3))
    L.append("  FUN_6f77c9d0(&v,&o1,&o2,&o3)：o1=v；o2=normalize((−v.y,v.x,0))；o3=cross(v,o2)  不符=%d/%d" % (badb, N1 // 2))
    A(badb == 0, "FUN_6f77c9d0 三输出模型 0 不符")
    L.append("")
    # ================= E =================
    L.append("E. 看板四体单步（ECX=ctx+0x4c；随机栈顶矩阵 M 与参考向量 c；栈顶+0x30 的下一层另填随机矩阵；各 N=%d）" % N1)
    for arm, ent in sorted(E_BB.items()):
        bad = alt = 0
        for _ in range(N1):
            M0 = rnd_mat(rnd)
            c = rnd_c(rnd)
            m.wf(W.stack + 0x30, *rnd_mat(rnd))
            W.set_c(c)
            W.set_mat(M0)
            m.call(ent, ecx=W.ctx + 0x4C)
            got_m = W.mat()
            bad += not close(got_m, bb(M0, c, arm))
            if arm == 0x10:
                alt += close(got_m, bb(M0, c, 0x08))
        L.append("  旗标 0x%02x → FUN_%08x：不符=%d/%d%s" % (arm, ent, bad, N1,
                                                               "" if arm != 0x10 else "；若按 0x08 式（取行 0）碰巧相同 %d 例" % alt))
        A(bad == 0, "看板 0x%02x 臂模型 0 不符：%s" % (arm, {
            0x08: "f=normalize(M 行 0)；r=normalize(cross(−c,f))；u=cross(f,r)；栈顶 ← {f;u;r}·diag(|行0|,|行1|,|行2|)",
            0x10: "f=normalize(M 行 1)；r、u 同式；栈顶 ← {u;f;r}·diag(|行0|,|行1|,|行2|)",
            0x20: "n=normalize((−c.x,c.y,0))；栈顶 ← {(n.x,−n.y,0);(n.y,n.x,0);(0,0,1)}·diag(|行|)",
            0x38: "i=−c；o2=normalize((−i.y,i.x,0))；o3=cross(i,o2)；栈顶 ← {i;o2;o3}·diag(|行|)（i 不归一化）"}[arm]))
    L.append("")
    # ================= E2 =================
    L.append("E2. 旗标位 0x40 的消费体 FUN_6f77e210(ecx=ctx, arg=float(ctx+0x40)) 单步（随机栈顶矩阵 M、根备份 bak、参考向量 c；N=%d）" % (N1 // 2))
    bade = 0
    for _ in range(N1 // 2):
        M0 = rnd_mat(rnd)
        c = rnd_c(rnd)
        bak = rnd_bak(rnd)
        W.set_bak(bak)
        W.set_c(c)
        W.set_mat(M0)
        m.call(E_LOCKZ, args=(struct.unpack("<I", struct.pack("<f", bak[14]))[0],), ecx=W.ctx)
        bade += not close(W.mat(), lockz_model(M0, bak, c))
    L.append("  不符=%d/%d" % (bade, N1 // 2))
    A(bade == 0, "FUN_6f77e210：b450〔栈顶 ← {bak 行}·diag(|栈顶行|)〕后 平移行 x/y −= c.x/c.y×10，z ← 根平移行 z(ctx+0x40) − c.z×10")
    L.append("")
    # ================= F =================
    L.append("F. 行走器前置 FUN_6f77a650(ctx)：根矩阵备份进 ctx＋各行长度（栈顶不动；N=%d）" % (N1 // 2))
    badk = {"备份=归一化行": 0, "长度": 0, "平移": 0, "栈顶不变": 0, "对照:备份=原值": 0}
    for _ in range(N1 // 2):
        R0 = rnd_mat(rnd)
        W.set_mat(R0)
        m.w(W.ctx + 8, b"\0" * 0x3C)
        m.call(E_BACK, ecx=W.ctx)
        bak = W.bak()
        nr = norm_rows(R0)
        badk["备份=归一化行"] += not all(close(bak[3 * i:3 * i + 3], nr[3 * i:3 * i + 3]) for i in range(3))
        badk["长度"] += not close(bak[9:12], [row_len(R0, i) for i in range(3)], 1e-5)
        badk["平移"] += bak[12:15] != R0[9:12]
        badk["栈顶不变"] += W.mat() != R0
        badk["对照:备份=原值"] += not all(close(bak[3 * i:3 * i + 3], R0[3 * i:3 * i + 3]) for i in range(3))
    L.append("  不符数：%s" % badk)
    A(badk["备份=归一化行"] == 0 and badk["长度"] == 0 and badk["平移"] == 0 and badk["栈顶不变"] == 0,
      "FUN_6f77a650：ctx+8/+0x14/+0x20 ← 栈顶三行各自的单位向量；ctx+0x2c/+0x30/+0x34 ← 三行长度；ctx+0x38 ← 平移行；栈顶原样不动")
    A(badk["对照:备份=原值"] == N1 // 2, "对照读法「备份＝原行」全数不符 ⇒ 备份的是归一化后的行")
    L.append("")
    # ================= G =================
    per = N2 // 128
    L.append("G. 逐节点求值 FUN_6f77fb40 全程（节点旗标字节 0x00..0x7f 全枚举 × 键有/无 × 枢轴同/异 × 动画对象旗标 0/0x100；每值 %d 例）" % per)
    badf = {}
    cnt = 0
    bb_hits = 0
    for fb in range(0x80):
        for k in range(per):
            A0 = rnd_mat(rnd)
            t, q, s = rnd_vec(rnd, -20, 20), rnd_quat(rnd), rnd_s(rnd)
            Pn, Pp = rnd_vec(rnd, -500, 500), rnd_vec(rnd, -500, 500)
            if k % 2:
                Pp = list(Pn)
            c = rnd_c(rnd)
            bak = rnd_bak(rnd)
            ht, hq, hs = bool(k & 2), bool(k & 4), bool(k & 8)
            W.set_bak(bak)
            W.set_c(c)
            W.setup([(0, 1000)], 0, 0, 0x100 if (k & 16) else 0)
            rec = W.make_rec(m.alloc(0x100), 0, 0, fb, [(0, tuple(t))] if ht else None,
                             [(0, tuple(q))] if hq else None, [(0, tuple(s))] if hs else None)
            m.wf(pn, *Pn)
            m.wf(pp, *Pp)
            W.set_mat(A0)
            m.w(W.slots + 0x24, b"\0\0")                  # 本节点姿态槽记录 +0x24/+0x25：门二关（bit1 清）
            h0 = W.hits_bb()
            m.call(E_NODE, args=(pn, pp), ecx=W.ctx, edx=rec)
            bb_hits += W.hits_bb() - h0
            cnt += 1
            want_m = node_model(A0, tuple(t) if ht else (0.0, 0.0, 0.0), tuple(q) if hq else None,
                                tuple(s) if hs else None, Pn, Pp, c, fb, bak)
            if not pt.closev(W.mat(), want_m, 3e-5, 5e-7 * pt.cancel_bound(A0, t, Pn, Pp)):
                badf["0x%02x" % fb] = badf.get("0x%02x" % fb, 0) + 1
                if "样本" not in badf:
                    badf["样本"] = (fb, k, [round(v, 4) for v in W.mat()], [round(v, 4) for v in want_m])
    sample = badf.pop("样本", None)
    L.append("  例数=%d 不符=%d %s；看板体入口命中=%d（旗标&0x38∈{8,0x10,0x20,0x38} 的旗标值 64 个 × %d 例各 1 次）"
             % (cnt, sum(badf.values()), dict(sorted(badf.items())), bb_hits, per))
    if sample:
        L.append("  不符样本（旗标, k, 引擎, 模型）：%r" % (sample,))
    A(not badf and bb_hits == 64 * per,
      "FUN_6f77fb40 终值＝缩放体(看板(旋转体(平移体(A))))——平移体含枢轴差〔位 0 置：v＝P本＋t 且先走不继承四体〕；"
      "旋转体〔(旗标&7)==4 先 b450〕；看板体〔0x08/0x10/0x20 在旋转后、0x38 在旋转前；位组为 0 或仅 0x40 时无看板〕；"
      "缩放体〔(旗标&3)==2 先 b470/b4a0〕；门二关（槽 bit1 清）时动画对象 bit0x100 不改变结果")
    L.append("")
    # ================= H =================
    L.append("H. 三施加体单步（旗标 0..7 全枚举；N=%d/值）" % (N1 // 8))
    bad3 = {"平移体": 0, "旋转体": 0, "缩放体": 0}
    for fb in range(8):
        for _ in range(N1 // 8):
            A0 = rnd_mat(rnd)
            t, q, s = rnd_vec(rnd, -20, 20), rnd_quat(rnd), rnd_s(rnd)
            Pn, Pp = rnd_vec(rnd, -500, 500), rnd_vec(rnd, -500, 500)
            bak = rnd_bak(rnd)
            W.set_bak(bak)
            W.setup([(0, 1000)], 0, 0, 0)
            rec = W.make_rec(m.alloc(0x100), 0, 0, fb, [(0, tuple(t))], [(0, tuple(q))], [(0, tuple(s))])
            m.wf(pn, *Pn)
            m.wf(pp, *Pp)
            W.set_mat(A0)
            m.call(E_TR, args=(pn, pp), ecx=W.ctx, edx=rec)
            bad3["平移体"] += not pt.closev(W.mat(), tr_model(A0, t, Pn, Pp, fb, bak), 3e-5, 5e-7 * pt.cancel_bound(A0, t, Pn, Pp))
            W.set_mat(A0)
            m.call(E_RT, ecx=W.ctx, edx=rec)
            bad3["旋转体"] += not close(W.mat(), rt_model(A0, tuple(q), fb, bak), 5e-6)
            W.set_mat(A0)
            m.call(E_SC, ecx=W.ctx, edx=rec)
            bad3["缩放体"] += not close(W.mat(), sc_model(A0, tuple(s), fb, bak), 5e-6)
    L.append("  不符数：%s" % bad3)
    A(not any(bad3.values()),
      "平移体：位 0 置 → b4c0(ctx+0x38)〔平移行←根平移行·R〕且 v＝P父＋t，再按 (位组&6) 走 b470/b450/b4a0，最后平移行 += (P本−P父+v)·R；"
      "旋转体：(旗标&7)==4 → b450；缩放体：(旗标&3)==2 → 位 4 ? b470 : b4a0(ctx+0x2c)")
    L.append("  「不继承」四体（读 ctx+8 起的根矩阵备份 bak）：b4c0 平移行←bak 平移行·R〔先清〕；b470 栈顶←{bak 行}·D(bak 长度)；"
             "b450 栈顶←{bak 行}·diag(|栈顶行|)；b4a0 栈顶←D(bak 长度)·归一化(栈顶)")
    L.append("")
    # ================= I =================
    L.append("I. 行走器 FUN_6f77cc30 全程（bfe0 初始化＋参考向量＋a650 备份＋记录环＋e290→fb40→db20；单节点骨，"
             "旗标 ∈ {0x00,0x08,0x10,0x20,0x38,0x40,0x48,0x78}；各 %d 例）" % (N1 // 8))
    band = m.alloc(0x80)
    va_, vb_ = m.alloc(16), m.alloc(16)
    roots = m.alloc(8)                     # [数据段+0xb0]＝根节点记录指针数组；[数据段+0xac]＝根数
    m.w32(band, W.palette)                 # ctx+0x48=带；[带+0]=调色板基
    m.w32(band + 0x10, W.piv_obj)           # → ctx+0x44（枢轴表对象）
    m.w32(band + 0x30, vb_)                 # 带+0x30
    m.w32(band + 0x34, va_)                 # 带+0x34
    m.w32(W.data + 0xB0, roots)
    m.w32(W.data + 0xAC, 1)
    badw = {}
    cvec_bad = 0
    n_cc = 0
    n_cmp = 0
    for fb in (0x00, 0x08, 0x10, 0x20, 0x38, 0x40, 0x48, 0x78):
        is_bb = (fb & 0x38) in (0x08, 0x10, 0x20, 0x38)
        for k in range(N1 // 8):
            Root = rnd_mat(rnd)
            t, q, s = rnd_vec(rnd, -20, 20), rnd_quat(rnd), rnd_s(rnd)
            P0 = rnd_vec(rnd, -500, 500)
            if k % 5 == 0:
                vb = rnd_vec(rnd, -9, 9)
                va = list(vb)                               # 两 vec3 相同 ⇒ 不归一化（c=0）
            else:
                vb, va = rnd_vec(rnd, -900, 900), rnd_vec(rnd, -900, 900)
            m.wf(vb_, *vb)
            m.wf(va_, *va)
            m.wf(W.pivots, *P0)
            m.wf(pp, 0.0, 0.0, 0.0)
            m.wf(W.palette, *(rnd_vec(rnd, -9, 9) * 4))
            W.setup([(0, 1000)], 0, 0, 0x80)               # 0x80 支（事实⑪：主工厂恒 0x80）
            rec = W.make_rec(m.alloc(0x100), 0, 3, fb, [(0, tuple(t))], [(0, tuple(q))], [(0, tuple(s))], 3, None)
            m.w32(roots, rec)
            W.set_mat(Root)
            W.c_seen.clear()
            m.call(E_WALK0, args=(band,), ecx=W.node, edx=W.data)
            n_cc += 1
            c = ref_vec(va, vb)
            if len(W.c_seen) != (1 if is_bb else 0) or (is_bb and not close(W.c_seen[0], c)):
                cvec_bad += 1
            if k % 5 == 0 and is_bb:
                continue                          # c＝零向量：位组看板体归一化出 inf/NaN，终值不对拍（只核参考向量）
            n_cmp += 1
            nr = norm_rows(Root)
            bak = nr[0:3] + nr[3:6] + nr[6:9] + [row_len(Root, i) for i in range(3)] + Root[9:12]       # ＝a650 的备份窗口
            want_pal = pt.trs_model(node_model(Root, tuple(t), tuple(q), tuple(s), P0, [0.0, 0.0, 0.0], c, fb, bak),
                                    None, None, None, [-v for v in P0])                                  # db20 的 BONE 臂：T(−P)
            if fb & 0x40:
                want_pal = lockz_model(want_pal, bak, c)
            got_pal = m.rf(W.palette + 0x30 * 3, 12)
            if not pt.closev(got_pal, want_pal, 3e-5, 5e-7 * pt.cancel_bound(Root, t, P0)):
                badw["0x%02x" % fb] = badw.get("0x%02x" % fb, 0) + 1
    L.append("  看板体入口实读的参考向量（ctx+0x4c）与 normalize([带+0x34]−[带+0x30]) 不符=%d/%d；骨调色板条目不符=%s（终值对拍 %d 例）"
             % (cvec_bad, n_cc, badw, n_cmp))
    A(cvec_bad == 0, "参考向量：c＝[带+0x34]−[带+0x30]，|v|²≥2^-22 时归一化，否则保持差值（两 vec3 相同 ⇒ 零向量）；位组看板体每节点恰读一次")
    A(not badw, "行走器下骨节点调色板＝[位 0x40 置 ⇒ FUN_6f77e210]·T(−P)·缩放体(看板臂(旋转体(平移体(根矩阵)))))——栈顶＝根矩阵原值（a650 不动栈顶）；"
                "位组看板臂夹在枢轴差平移与 T(−P) 之间；位 0x40 的 e210 在 T(−P) 之后、调色板拷贝之前")
    L.append("")
    # ================= J =================
    L.append("J. 验收向量（FUN_6f77fb40；起始矩阵 A＝单位旋转＋平移行 (10,20,30)；参考向量 c=(0.3,0.5,0.81)；枢轴 本=(100,50,−25) 父=(30,10,5)；"
             "位移键 (5,−3,2)／绕 z 90°／缩放 (2,3,0.5)；根备份 bak＝单位阵三行／长度 (1,1,1)／平移 (7,8,9)；浮点给 float32 位型）")
    A0 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 10.0, 20.0, 30.0]
    qz = (0.0, 0.0, 0.7071068, 0.7071068)
    BAK = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 7.0, 8.0, 9.0]
    vec_ok = 0
    for label, fb, tr, rt, sc in (
            ("旗标 0x08·无键（仅枢轴差）", 0x08, None, None, None), ("旗标 0x08·全键", 0x08, (5.0, -3.0, 2.0), qz, (2.0, 3.0, 0.5)),
            ("旗标 0x10·全键", 0x10, (5.0, -3.0, 2.0), qz, (2.0, 3.0, 0.5)), ("旗标 0x20·全键", 0x20, (5.0, -3.0, 2.0), qz, (2.0, 3.0, 0.5)),
            ("旗标 0x38·全键", 0x38, (5.0, -3.0, 2.0), qz, (2.0, 3.0, 0.5)), ("旗标 0x40·全键（无看板）", 0x40, (5.0, -3.0, 2.0), qz, (2.0, 3.0, 0.5)),
            ("旗标 0x09·全键（不继承位移＋看板 0x08）", 0x09, (5.0, -3.0, 2.0), qz, (2.0, 3.0, 0.5)),
            ("旗标 0x06·全键（不继承旋转＋缩放）", 0x06, (5.0, -3.0, 2.0), qz, (2.0, 3.0, 0.5)),
            ("旗标 0x07·全键（三位全置）", 0x07, (5.0, -3.0, 2.0), qz, (2.0, 3.0, 0.5))):
        Pn, Pp = (100.0, 50.0, -25.0), (30.0, 10.0, 5.0)
        W.set_bak(BAK)
        W.set_c((0.3, 0.5, 0.81))
        W.setup([(0, 1000)], 0, 0, 0)
        rec = W.make_rec(m.alloc(0x100), 0, 0, fb, [(0, tr)] if tr else None, [(0, rt)] if rt else None, [(0, sc)] if sc else None)
        m.wf(pn, *Pn)
        m.wf(pp, *Pp)
        W.set_mat(A0)
        m.call(E_NODE, args=(pn, pp), ecx=W.ctx, edx=rec)
        got12 = W.mat()
        want12 = node_model(A0, tr or (0.0, 0.0, 0.0), rt, sc, list(Pn), list(Pp), (0.3, 0.5, 0.81), fb, BAK)
        vec_ok += close(got12, want12)
        L.append("  [%s] %s ⇒ [%s]" % ("✓" if close(got12, want12) else "✗", label, " ".join(fbits(v) for v in got12)))
    A(vec_ok == 9, "验收向量逐条等于模型（9/9）")
    L.append("")
    # ================= K0 =================
    L.append("K0. 节点类型号（节点记录 +0xb0）与类型分派 FUN_6f77db20 的臂（静态钉值：记录 ctor FUN_6f781fb0(this, typeId) 与七个子类 ctor）")
    SUB = ((0x6F781C00, 1, 0x6FA5CFC8, "CAnimLightObj"), (0x6F781EE0, 2, 0x6FA5CFD0, "CAnimModelObj"),
           (0x6F780FF0, 3, 0x6FA5CFC0, "CAnimBoneObj"), (0x6F781780, 4, 0x6FA5CFD8, "CAnimEmitterObj"),
           (0x6F781480, 5, 0x6FA5CFE0, "CAnimEmitter2Obj"), (0x6F7820C0, 6, 0x6FA5CFE8, "CAnimRibbonObj"),
           (0x6F781A30, 7, 0x6FA5CFB8, "CAnimEventObj"))

    def cstr(va):
        return bytes(m.r(va, 64)).split(b"\0")[0].decode("ascii", "replace")
    want0 = {0x6F781FBE: "mov al, byte ptr [ebp + 8]", 0x6F781FC1: "mov byte ptr [esi + 0xb0], al",
             0x6F781FC9: "mov dword ptr [esi], 0x6fa5cfb0", 0x6F781FCF: "mov dword ptr [esi + 0xa8], 0",
             0x6F781FE3: "mov byte ptr [esi + 0xb1], 0", 0x6F781FF4: "mov dword ptr [esi + 0xb8], 0",
             0x6F781FFE: "mov dword ptr [esi + 0xbc], 0", 0x6F782018: "ret 4"}
    g0 = ins_at(m, 0x6F781FB0, list(want0), 0x1000)[0]
    A(all(g0.get(a) == t for a, t in want0.items()),
      "记录 ctor FUN_6f781fb0(this, typeId byte)：+0xb0=typeId、+0xb1（旗标）=0、+0xa8（姿态下标）=0、+0xac=0、+0xb8/+0xbc（子表）=0；基类 vtable=0x6fa5cfb0")
    base_name = cstr(m.r32(m.r32(0x6FA5CFB0 - 4) + 0xC) + 8)
    A(base_name == ".?AUCAnimObj@@", "基类 vtable 的 RTTI 类型名＝.?AUCAnimObj@@（无专用子类的节点＝基类 ⇒ typeId 0）")
    ok_sub = True
    for ent, tid, vt, cname in SUB:
        w = {ent: "push esi", ent + 1: "push %d" % tid, ent + 3: "mov esi, ecx", ent + 5: "call 0x6f781fb0"}
        g, seq = ins_at(m, ent, list(w), 0x1000)
        has_vt = any(t == "mov dword ptr [esi], 0x%08x" % vt for _, _, t in seq[:40])
        name = cstr(m.r32(m.r32(vt - 4) + 0xC) + 8)
        L.append("    typeId=%d  ctor=0x%08x  vtable=0x%08x  RTTI=%s  ctor 直呼站=%d" % (
            tid, ent, vt, name, len(scan_sites(m, [ent])[ent])))
        ok_sub &= all(g.get(a) == t for a, t in w.items()) and has_vt and name == ".?AU%s@@" % cname
    A(ok_sub, "七个子类 ctor 各以常量 typeId 调基类：1=CAnimLightObj／2=CAnimModelObj／3=CAnimBoneObj／4=CAnimEmitterObj／"
              "5=CAnimEmitter2Obj／6=CAnimRibbonObj／7=CAnimEventObj（RTTI 类型名逐个对合）")
    s_base = [a for a, _k in scan_sites(m, [0x6F781FB0])[0x6F781FB0]]
    A(s_base == sorted([ent + 5 for ent, _, _, _ in SUB] + [0x6F784CC2]) and all(scan_sites(m, [ent])[ent] == [] for ent, _, _, _ in SUB),
      "基类 ctor 的直呼站＝七个子类 ctor＋拷贝算子 FUN_6f784350@0x6f784cc2（先置 0 再覆写）；七个子类 ctor 均零直呼站（经分配器/工厂表间接进入）")
    gd = ins_at(m, 0x6F77DB20, [0x6F77DB31, 0x6F77DB38, 0x6F77DB3B, 0x6F77DB41], 0x1000)[0]
    tbl = list(struct.unpack("<8I", m.r(0x6F77DEF0, 32)))
    A(gd == {0x6F77DB31: "movzx eax, byte ptr [esi + 0xb0]", 0x6F77DB38: "cmp eax, 7",
             0x6F77DB3B: "ja 0x6f77ddee", 0x6F77DB41: "jmp dword ptr [eax*4 + 0x6f77def0]"}
      and tbl == [0x6F77DEE6, 0x6F77DB55, 0x6F77DB48, 0x6F77DDEE, 0x6F77DC12, 0x6F77DC56, 0x6F77DCF5, 0x6F77DD34],
      "类型分派 FUN_6f77db20：typeId=[记录+0xb0]，cmp 7／ja → 0x6f77ddee；跳转表 @0x6f77def0＝case0→0x6f77dee6（空返）／"
      "case1→0x6f77db55（光源）／case2→0x6f77db48（→FUN_6f77daa0）／case3→0x6f77ddee（骨：T(−P)→〔旗标 0x40 ⇒ FUN_6f77e210〕→调色板拷贝）／"
      "case4→0x6f77dc12／case5→0x6f77dc56／case6→0x6f77dcf5／case7→0x6f77dd34；case 1/2/4/5/6/7 臂体级见在库伪码（e0276l）与 E-0235 事实㉕，"
      "本窗只登记适用范围（不写调色板、不改顶点蒙皮矩阵）")
    L.append("")
    # ================= K =================
    L.append("K. 语料普查（菜单 8 模型；文件数据域；节点旗标取 BONE/HELP 对象头 +0x58 的 u32＝名 80B＋id＋父之后的旗标）")
    K = _load("probe_e0302_keyrange_corpus")
    CDP = _load("probe_e0302_corner_death_pose")
    OBJ_BLOCKS = ("BONE", "HELP", "CAMS", "LITE", "PRIM", "RIBB", "EVTS", "ATTACH", "PHMT", "PREM", "CORN", "FAFX", "BPOS")
    hist = {}
    flagged = []
    chunk_face = {}
    for name, path in K.MODELS:
        mod = CDP.load_model(root, name)
        arch, data = K.load(root, path)
        blks = {}
        for t, payload in K.chunks(data):
            if t in OBJ_BLOCKS:
                blks.setdefault(t, []).append(payload)
        for t, ps in sorted(blks.items()):
            chunk_face.setdefault(t, []).append("%s:%s" % (name, "+".join("%dB" % len(x) for x in ps)))
        h = {}
        binds = {}
        for gi, g in enumerate(mod["geos"]):       # 矩阵组员＝MATS 按 MTGC 切片（产品 model.rs 组链模型）
            off = 0
            for size in g["mtgc"]:
                mem = g["mats"][off:off + size]
                off += size
                for nid in mem:
                    binds.setdefault(nid, []).append((gi, size, len(mem)))
        for n in mod["nodes"]:
            f = n["flags"]
            h[f] = h.get(f, 0) + 1
            if f & 0x78:
                flagged.append((name, n, binds.get(n["id"], []), mod))
        hist[name] = h
        n_bone = sum(len(CDP.parse_gen_t(x, True)) for x in blks.get("BONE", []))
        n_help = sum(len(CDP.parse_gen_t(x)) for x in blks.get("HELP", []))
        L.append("  %-24s 生效档=%s BONE=%d HELP=%d 节点旗标直方图=%s" % (
            name, arch, n_bone, n_help, dict(sorted(h.items()))))
    L.append("  节点类顶层块出现面：%s" % {t: chunk_face.get(t) for t in OBJ_BLOCKS if t in chunk_face})
    L.append("  旗标低字节含 0x38 位组或 0x40 位的节点（名、id、父、旗标；三轨键数〔全局序列号，−1＝非全局〕；所绑几何集）：")
    for name, n, bind, mod in flagged:
        tr = n["tracks"]
        desc = "  ".join("%s %d键〔gseq=%d〕" % (k, len(tr[k][2]) if k in tr else 0, tr[k][1] if k in tr and tr[k][1] != K.GSEQ_NONE else -1)
                         for k in ("KGTR", "KGRT", "KGSC"))
        L.append("    %s / %-10s id=%-3d parent=%-3d flags=0x%-3x %s" % (name, n["name"], n["id"], n["parent"], n["flags"], desc))
        for gi, size, nmem in bind:
            L.append("        绑定 gs%d（顶点 %d；该组顶点 %d、组员 %d 节点）Stand 起点可见=%s" % (
                gi, mod["geos"][gi]["nverts"], size, nmem, gi in CDP.visible_at(mod, mod["seqs"][0]["start"])))
    bits = sorted({b for h in hist.values() for f in h for b in range(8) if f & (1 << b)})
    L.append("  菜单 8 模型节点旗标低字节出现的位（0..7）＝%s（bit3＝0x08 Billboarded；bit6＝0x40）" % bits)
    L.append("  带旗标位的根节点（父＝−1）的子树规模：子孙节点数、其绑定的几何集与顶点数（看板作用于根 ⇒ 子孙继承其朝向）：")
    for name, n, bind, mod in flagged:
        if n["parent"] != 0xFFFFFFFF:
            continue
        kids = {n["id"]}
        grew = True
        while grew:
            grew = False
            for x in mod["nodes"]:
                if x["parent"] in kids and x["id"] not in kids:
                    kids.add(x["id"])
                    grew = True
        gs = {}
        for gi, g in enumerate(mod["geos"]):
            off = 0
            for size in g["mtgc"]:
                if any(nid in kids for nid in g["mats"][off:off + size]):
                    gs[gi] = (g["nverts"], gi in CDP.visible_at(mod, mod["seqs"][0]["start"]))
                off += size
        nroots = sum(1 for x in mod["nodes"] if x["parent"] == 0xFFFFFFFF)
        L.append("    %s / %s id=%d flags=0x%x：全模型根节点 %d 个；本根子树节点 %d/%d；子树绑定的几何集（顶点数, Stand 可见）＝%s；子树顶点合计 %d" % (
            name, n["name"], n["id"], n["flags"], nroots, len(kids), len(mod["nodes"]),
            {gi: gs[gi] for gi in sorted(gs)}, sum(v[0] for v in gs.values())))
    grp = [x for x in flagged if x[1]["flags"] & 0x38]
    lockz = [x for x in flagged if (x[1]["flags"] & 0x40) and not (x[1]["flags"] & 0x38)]
    A(bits == [3, 6], "语料锚：菜单 8 模型节点旗标低字节只出现 bit3 与 bit6（不继承三位 0x07 零出现 ⇒ 「不继承」臂不触菜单语料）")
    A(len(grp) == 6 and all(x[0] == "MainMenu3D_exp" and (x[1]["flags"] & 0x38) == 0x08 for x in grp),
      "语料锚：位组看板节点 6 个，全在 MainMenu3D_exp，旗标位组＝0x08（Billboarded）；其余 7 模型零个")
    A(len(lockz) == 1 and lockz[0][0] == "MainMenu3d" and lockz[0][1]["flags"] == 0x140,
      "语料锚：旗标位 0x40 而无位组的节点恰 1 个，在 MainMenu3d，旗标＝0x140（0x40＋Bone）")
    text = "\n".join(L) + "\n"
    tail = "-- 断言 %d/%d PASS\n" % (sum(asserts), len(asserts))
    if out_path:
        Path(out_path).write_text(text + tail, encoding="utf-8", newline="\n")
    print(text + tail, end="")
    print("summary-sha256=%s" % hashlib.sha256((text + tail).encode("utf-8")).hexdigest())
    return all(asserts)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
