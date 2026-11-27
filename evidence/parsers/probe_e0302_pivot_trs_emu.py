# probe_e0302_pivot_trs_emu.py -- E-0302/E-0235 增补·节点局部位移的枢轴差、T·R·S 施加序与骨矩阵的枢轴回退
#   （真实字节执行对拍，v1，2026-11-27 菜单台账第 56 轮续作·取证窗 T3）
#   动机：E-0235 自 11-16 起沿留「PIVT 支点未消费」、事实㉕ 把「T·R·S 施加序／PIVT 消费／四元数→矩阵真身」列为未消；
#   第 56 轮姿态探针的引擎规则 FK 亦不含枢轴。本件用 uc_emu32 在合成节点对象上执行真实函数体，与独立转写模型对拍：
#     M2（引擎式，独立转写）：M ← D(s)·S(q)·T(t + P_node − P_parent)·M_parent
#         （12 浮点行主序 3×4：三个基向量行＋平移行，行向量约定 v' = v·M；三步依次左乘）；
#         子节点基＝父节点终值（行走器把栈顶整份复制到新层）；BONE：palette[bone] = T(−P)·M。
#     M1（对照＝产品现行 FK 口径，不含枢轴）：M ← D(s)·S(q)·T(t)·M_parent——量化「忽略枢轴」的偏差。
#   执行体：FUN_6f77fb40（逐节点求值，调用序 FUN_6f77bb80 平移→FUN_6f77b560 旋转→FUN_6f77b620 缩放）；
#           FUN_6f77e290（节点图行走器：矩阵栈 DAT_6fbee648 每层 0x30、实参=本节点枢轴与父节点枢轴）；
#           FUN_6f77db20（类型分派：0=空返、3=BONE=枢轴取负回退＋调色板直拷）。
#   查库：E-0235 事实㉕/㉘ 在库伪码（e235al/e235an/e0276k/e0276l）已给拓扑，本件只做机械执行验证，不重推拓扑。
# 确定性：固定种子；无时间戳；连续两次运行输出同 sha256。
# 用法: python -I probe_e0302_pivot_trs_emu.py <Game.dll> <输出摘要.txt>
import contextlib
import hashlib
import importlib.util
import io
import math
import random
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


pe = _load("probe_e0302_sampler_emu")       # 复用 uc_emu32 装载、World（合成节点／数据段）、rot_rows、f32、close
uc = pe.uc
E_NODE = 0x6F77FB40      # 逐节点求值
E_TR = 0x6F77BB80        # 平移施加体
E_RT = 0x6F77B560        # 旋转施加体
E_SC = 0x6F77B620        # 缩放施加体
E_WALK = 0x6F77E290      # 行走器
G_MAT = 0x6FBEE648       # 全局矩阵栈顶指针（DAT_6fbee648）
N_CASES = 2000


def rnd_unit_quat(rnd):
    v = [rnd.gauss(0, 1) for _ in range(4)]
    n = math.sqrt(sum(x * x for x in v))
    return tuple(pe.f32(x / n) for x in v)


def rnd_vec(rnd, lo, hi):
    return tuple(pe.f32(rnd.uniform(lo, hi)) for _ in range(3))


def trs_model(A, t, q, s, dp):
    """M2：行向量约定。q/s 为 None 表示该轨无键（该步跳过）；位移步恒施（无位移键时 t 取 0，枢轴差照样加）。
    dp＝本节点枢轴−父节点枢轴。"""
    rows = [list(A[0:3]), list(A[3:6]), list(A[6:9])]
    tr = list(A[9:12])
    t = (0.0, 0.0, 0.0) if t is None else t
    v = [t[i] + dp[i] for i in range(3)]
    tr = [tr[j] + v[0] * rows[0][j] + v[1] * rows[1][j] + v[2] * rows[2][j] for j in range(3)]
    if q is not None:
        S = pe.rot_rows(q)
        rows = [[sum(S[3 * k + i] * rows[i][j] for i in range(3)) for j in range(3)] for k in range(3)]
    if s is not None:
        rows = [[rows[i][j] * s[i] for j in range(3)] for i in range(3)]
    return rows[0] + rows[1] + rows[2] + tr


class NodeWorld(pe.World):
    """在采样核对拍的 World 之上加：逐节点定位槽组、矩阵栈、节点记录。"""

    def __init__(self, m):
        super().__init__(m)
        self.slots = m.alloc(0x24 * 8)          # 槽组：+0 KGTR 槽、+0xc KGRT 槽、+0x18 KGSC 槽
        self.slots_arr = m.alloc(4 * 8)
        m.w32(self.node + 0x18, self.slots_arr)
        for i in range(8):
            m.w32(self.slots_arr + 4 * i, self.slots + 0x24 * i)
        self.stack = m.alloc(0x30 * 32)         # 矩阵栈（每层 0x30＝12 浮点）
        self.pivots = m.alloc(12 * 8)
        self.piv_obj = m.alloc(16)              # ctx[0x44]→obj：+8=枢轴表
        m.w32(self.piv_obj + 8, self.pivots)
        m.w32(self.ctx + 0x44, self.piv_obj)
        self.pal_obj = m.alloc(16)              # ctx[0x48]→obj：[0]=调色板基
        self.palette = m.alloc(0x30 * 8)
        m.w32(self.pal_obj, self.palette)
        m.w32(self.ctx + 0x48, self.pal_obj)
        m.w32(G_MAT, self.stack)

    def make_rec(self, at, idx, typ, flags_b1, tr, rt, sc, bone_idx=0, children=None):
        """节点记录：+4 KGTR 轨／+0x20 KGRT 轨／+0x3c KGSC 轨（内嵌 0x1c 字节轨对象）、+0xa8 姿态下标、
        +0xac 骨下标、+0xb0 类型、+0xb1 旗标、+0xb8 子数(u16)、+0xbc 子表。键记录＝{time, 值, inTan, outTan}。"""
        m = self.m
        m.w(at, b"\0" * 0x100)
        for off, fam, keys in ((4, "vec3", tr), (0x20, "quat", rt), (0x3c, "vec3", sc)):
            if not keys:
                continue
            stride, d = pe.STRIDE[fam], pe.DIM[fam]
            base = m.alloc(stride * (len(keys) + 1))
            for i, k in enumerate(keys):
                a = base + stride * i
                m.w32(a, k[0])
                m.wf(a + 4, *k[1])
                m.wf(a + 4 + 4 * d, *((0.0,) * d))
                m.wf(a + 4 + 8 * d, *((0.0,) * d))
            m.w32(at + off, base, len(keys), stride, 0, 0, pe.GSEQ_NONE, 1)
            m.call(pe.E["range"], args=(self.data + 0x18,), ecx=at + off)
        m.w32(at + 0xa8, idx)
        m.w32(at + 0xac, bone_idx)
        m.w(at + 0xb0, bytes([typ, flags_b1 & 0xFF]))
        m.w(at + 0xC4, b"\xff")                 # 骨门 FUN_6f77b130(this=节点记录)：记录[0xc4]==0xff ⇒ 恒放行（不走变体组可见度表）
        if children:
            ch = m.alloc(4 * len(children))
            m.w32(ch, *children)
            m.w32(at + 0xbc, ch)
        m.w(at + 0xb8, struct_u16(len(children or ())))
        return at

    def set_mat(self, mat12):
        self.m.wf(self.stack, *mat12)
        self.m.w32(G_MAT, self.stack)

    def mat(self, off=0):
        return self.m.rf(self.stack + off, 12)


def struct_u16(v):
    return bytes([v & 0xFF, (v >> 8) & 0xFF])


def closev(x, y, tol=3e-5, atol=3e-5):
    """相对容差 tol；绝对容差 atol（相消得小量时用：float32 中间量相对舍入 ~6e-8 × 项量级 × 若干步）。"""
    return len(x) == len(y) and all(math.isclose(p, q, rel_tol=tol, abs_tol=atol) for p, q in zip(x, y))


def cancel_bound(A, *vecs):
    """平移行各项的量级上界估计：max|A| × (1 + Σ 各向量最大分量)。"""
    v = 1.0
    for vec in vecs:
        if vec:
            v += max(abs(c) for c in vec)
    return max(abs(c) for c in A) * v


def main():
    dll, out_path = sys.argv[1], (sys.argv[2] if len(sys.argv) > 2 else "")
    lines = []
    asserts = []

    def A(cond, msg):
        asserts.append(bool(cond))
        lines.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    lines.append("# E-0302/E-0235 第 56 轮续作：节点枢轴差、T·R·S 施加序、骨矩阵枢轴回退（uc_emu32/unicorn %s；零桥零进程）" % uc.unicorn.__version__)
    lines.append("")
    lines.append("A. 身份与工具")
    digest = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    lines.append("  Game.dll sha256 = %s" % digest)
    A(digest == pe.GAME_SHA, "Game.dll sha256 与基准一致")
    m = uc.Machine(dll)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = uc.selftest(m)
    A(ok, "uc_emu32 标定自检全过（%s）" % buf.getvalue().strip().splitlines()[-1].replace("-- 自检 ", "").replace(" PASS", " 项过"))
    W = NodeWorld(m)
    W.setup([(0, 1000)], 0, 0, 0)
    rnd = random.Random(0x5A01)
    pn = m.alloc(16)
    pp = m.alloc(16)
    rnd_mat = lambda: [pe.f32(rnd.uniform(-3, 3)) for _ in range(3)] + [pe.f32(rnd.uniform(-3, 3)) for _ in range(3)] + \
                      [pe.f32(rnd.uniform(-3, 3)) for _ in range(3)] + [pe.f32(rnd.uniform(-50, 50)) for _ in range(3)]
    rnd_A = lambda: rnd_mat()
    lines.append("")
    # ---------------- B. 三施加体单步 ----------------
    lines.append("B. 三施加体单步（各 N=%d；随机起始矩阵 A、枢轴对；t/q/s 单键轨）" % (N_CASES // 4))
    N1 = N_CASES // 4
    bad = {"平移": 0, "旋转": 0, "缩放": 0}
    bad_no_piv = 0
    for _ in range(N1):
        A0 = rnd_A()
        t = rnd_vec(rnd, -20, 20)
        q = rnd_unit_quat(rnd)
        s = rnd_vec(rnd, 0.5, 2.0)
        Pn, Pp = rnd_vec(rnd, -500, 500), rnd_vec(rnd, -500, 500)
        m.wf(pn, *Pn)
        m.wf(pp, *Pp)
        rec = W.make_rec(m.alloc(0x100), 0, 0, 0, [(0, t)], [(0, q)], [(0, s)])
        W.set_mat(A0)
        m.call(E_TR, args=(pn, pp), ecx=W.ctx, edx=rec)
        if not closev(W.mat(), trs_model(A0, t, None, None, [Pn[i] - Pp[i] for i in range(3)])):
            bad["平移"] += 1
        if not closev(W.mat(), trs_model(A0, t, None, None, (0.0, 0.0, 0.0))):
            bad_no_piv += 1
        W.set_mat(A0)
        m.call(E_RT, args=(), ecx=W.ctx, edx=rec)
        if not closev(W.mat(), trs_model(A0, None, q, None, (0.0, 0.0, 0.0))):
            bad["旋转"] += 1
        W.set_mat(A0)
        m.call(E_SC, args=(), ecx=W.ctx, edx=rec)
        for k in range(12):
            if not math.isclose(W.mat()[k], trs_model(A0, None, None, s, (0.0, 0.0, 0.0))[k], rel_tol=3e-5, abs_tol=3e-5):
                bad["缩放"] += 1
                break
    lines.append("  不符计数：平移体=%d  旋转体=%d  缩放体=%d；平移体若按「无枢轴」读（v=t）不符=%d/%d" % (
        bad["平移"], bad["旋转"], bad["缩放"], bad_no_piv, N1))
    A(bad["平移"] == 0, "平移体 FUN_6f77bb80：平移行 += (t + 本节点枢轴 − 父节点枢轴)·R(A)（行向量约定；与起始矩阵的 3×3 部分相乘）")
    A(bad["旋转"] == 0, "旋转体 FUN_6f77b560：M ← S(q)·A（S＝按 (x,y,z,w) 读的标准旋转阵数列，行向量形）")
    A(bad["缩放"] == 0, "缩放体 FUN_6f77b620：M 的第 i 基向量行 ×= s_i，平移行不动（M ← D(s)·A）")
    A(bad_no_piv == N1, "同一读数若按「v=t」（产品现行口径，不含枢轴差）则全数不符 ⇒ 枢轴差是位移体的一部分")
    lines.append("")
    # ---------------- C. FUN_6f77fb40 全程 ----------------
    lines.append("C. FUN_6f77fb40 全程（调用序 平移→旋转→缩放；三类键有/无 8 组合 × 枢轴相同/不同，各 N=%d）" % (N_CASES // 16))
    N2 = N_CASES // 16
    tot = 0
    badc = {}
    for has_t in (0, 1):
        for has_q in (0, 1):
            for has_s in (0, 1):
                for same_piv in (0, 1):
                    for _ in range(N2):
                        A0 = rnd_A()
                        t = rnd_vec(rnd, -20, 20)
                        q = rnd_unit_quat(rnd)
                        s = rnd_vec(rnd, 0.5, 2.0)
                        Pn, Pp = rnd_vec(rnd, -500, 500), rnd_vec(rnd, -500, 500)
                        if same_piv:
                            Pp = Pn
                        m.wf(pn, *Pn)
                        m.wf(pp, *Pp)
                        rec = W.make_rec(m.alloc(0x100), 0, 0, 0, [(0, t)] if has_t else None, [(0, q)] if has_q else None,
                                         [(0, s)] if has_s else None)
                        W.set_mat(A0)
                        m.call(E_NODE, args=(pn, pp), ecx=W.ctx, edx=rec)
                        tot += 1
                        if not closev(W.mat(), trs_model(A0, t if has_t else None, q if has_q else None, s if has_s else None,
                                                        [Pn[i] - Pp[i] for i in range(3)])):
                            key = "t%dq%ds%dp%d" % (has_t, has_q, has_s, same_piv)
                            badc[key] = badc.get(key, 0) + 1
    lines.append("  例数=%d  不符=%d %s" % (tot, sum(badc.values()), sorted(badc.items())))
    A(sum(badc.values()) == 0, "FUN_6f77fb40 终值＝D(s)·S(q)·T(t + P_node − P_parent)·A（行向量约定；无键的步跳过；枢轴差与位移键无关恒施加）")
    lines.append("")
    # ---------------- D. 行走器父子两层 ----------------
    lines.append("D. 行走器 FUN_6f77e290 父子两层（父类型 0、子类型 3 骨；N=%d）" % (N_CASES // 10))
    N3 = N_CASES // 10
    badw = {"父终值": 0, "子层栈顶(＝骨矩阵)": 0, "骨矩阵": 0, "栈顶": 0}
    for _ in range(N3):
        A0 = rnd_A()
        t0, t1 = rnd_vec(rnd, -20, 20), rnd_vec(rnd, -20, 20)
        q0, q1 = rnd_unit_quat(rnd), rnd_unit_quat(rnd)
        s0, s1 = rnd_vec(rnd, 0.5, 2.0), rnd_vec(rnd, 0.5, 2.0)
        P0, P1, Pp0 = rnd_vec(rnd, -500, 500), rnd_vec(rnd, -500, 500), rnd_vec(rnd, -500, 500)
        bone = rnd.randint(0, 7)
        m.wf(W.pivots + 12 * 0, *P0)
        m.wf(W.pivots + 12 * 1, *P1)
        m.wf(pp, *Pp0)
        r0 = W.make_rec(m.alloc(0x100), 0, 0, 0, [(0, t0)], [(0, q0)], [(0, s0)], 0, [0])
        r1 = W.make_rec(m.alloc(0x100), 1, 3, 0, [(0, t1)], [(0, q1)], [(0, s1)], bone, None)
        m.w32(m.r32(r0 + 0xbc), r1)
        pal_fill = [pe.f32(rnd.uniform(-9, 9)) for _ in range(12 * 8)]
        m.wf(W.palette, *pal_fill)
        W.set_mat(A0)
        m.call(E_WALK, args=(pp,), ecx=W.ctx, edx=r0)
        if m.r32(G_MAT) != W.stack:
            badw["栈顶"] += 1
        M0 = trs_model(A0, t0, q0, s0, [P0[i] - Pp0[i] for i in range(3)])
        M1 = trs_model(M0, t1, q1, s1, [P1[i] - P0[i] for i in range(3)])
        want_bone = trs_model(M1, None, None, None, [-P1[i] for i in range(3)])    # T(−P₁)·子终值
        # 枢轴与随机量可达数百，平移行是数百量级的项相消而得——绝对容差按项量级取（6e-8×8×上界）
        atol0 = 5e-7 * cancel_bound(A0, t0, P0, Pp0)
        atol1 = 5e-7 * cancel_bound(M0, t1, P1, P0)
        if not closev(W.mat(0x30), M0, atol=atol0):
            badw["父终值"] += 1
            if "父" not in badw:
                badw["父"] = (A0, t0, q0, s0, P0, Pp0, W.mat(0x30), M0)
        if not closev(W.mat(0x60), want_bone, atol=atol1):
            badw["子层栈顶(＝骨矩阵)"] += 1
        got = m.rf(W.palette + 0x30 * bone, 12)
        if not closev(got, want_bone, atol=atol1):
            badw["骨矩阵"] += 1
    lines.append("  不符计数：%s" % {k: v for k, v in badw.items() if not isinstance(v, tuple)})
    if "父" in badw:
        A0, t0, q0, s0, P0, Pp0, g, w = badw["父"]
        lines.append("    父终值不符样本：A=%s t=%s q=%s s=%s P0=%s Pp0=%s" % ([round(v, 3) for v in A0], [round(v, 3) for v in t0],
                     [round(v, 4) for v in q0], [round(v, 3) for v in s0], [round(v, 2) for v in P0], [round(v, 2) for v in Pp0]))
        lines.append("      引擎=%s" % [round(v, 4) for v in g])
        lines.append("      模型=%s" % [round(v, 4) for v in w])
        lines.append("      相对误差=%s" % [round(abs(a - b) / max(abs(b), 1e-3), 6) for a, b in zip(g, w)])
    A(badw["父终值"] == 0 and badw["子层栈顶(＝骨矩阵)"] == 0 and badw["骨矩阵"] == 0 and badw["栈顶"] == 0,
      "父终值＝D·S·T(t₀+P₀−Pp₀)·A；子层以父终值为基再施 D·S·T(t₁+P₁−P₀)；骨臂把 T(−P₁) 原地作用于子层栈顶并把该 12 浮点直拷进调色板；行走后栈顶复位")
    lines.append("")
    # ---------------- E. 偏差量级（对照 M1＝无枢轴） ----------------
    lines.append("E. 「忽略枢轴」的偏差量级：单节点骨（行走器、类型 3；父枢轴取原点），t=0、s=1、绕 z 90°")
    lines.append("   （引擎骨矩阵＝T(−P)·S·T(P)＝绕枢轴旋转；无枢轴模型＝S＝绕模型原点旋转）")
    qz90 = (0.0, 0.0, 0.7071068, 0.7071068)
    m.wf(pp, 0.0, 0.0, 0.0)
    dev_ok = 0
    for label, P in (("_exp Cylinder27 枢轴", (1438.6, 1002.5, -50.5)), ("MainMenu3d grass 枢轴", (1247.6, -166.8, 69.6)),
                     ("枢轴在原点", (0.0, 0.0, 0.0))):
        P0 = tuple(pe.f32(v) for v in P)
        m.wf(W.pivots, *P0)
        rec = W.make_rec(m.alloc(0x100), 0, 3, 0, [(0, (0.0, 0.0, 0.0))], [(0, qz90)], [(0, (1.0, 1.0, 1.0))], 3, None)
        W.set_mat(IDENT12)
        m.call(E_WALK, args=(pp,), ecx=W.ctx, edx=rec)
        got = m.rf(W.palette + 0x30 * 3, 12)
        want = trs_model(trs_model(IDENT12, None, qz90, None, P0), None, None, None, [-v for v in P0])
        m1 = trs_model(IDENT12, None, qz90, None, (0.0, 0.0, 0.0))
        dev_ok += closev(got, want)
        diff = max(abs(a - b) for a, b in zip(got, m1))
        lines.append("  %-22s 引擎骨矩阵平移行=(%.2f, %.2f, %.2f)〔＝P−P·S〕  无枢轴模型平移行=(%.2f, %.2f, %.2f)  12 元最大差=%.2f" % (
            label, got[9], got[10], got[11], m1[9], m1[10], m1[11], diff))
    A(dev_ok == 3, "单节点骨矩阵＝T(−P)·S·T(P)（绕枢轴旋转；3/3）——无枢轴模型等于把这一旋转搬到模型原点")
    lines.append("")
    # ---------------- F. 验收向量 ----------------
    lines.append("F. 验收向量（FUN_6f77fb40；起始矩阵 A＝单位旋转＋平移行 (10,20,30)；浮点给 float32 位型）")
    A0 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 10.0, 20.0, 30.0]
    vec_ok = 0
    for label, t, q, s, Pn, Pp in (
            ("A·仅位移", (5.0, -3.0, 2.0), None, None, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)),
            ("A·仅枢轴差（无位移键）", None, None, None, (100.0, 50.0, -25.0), (30.0, 10.0, 5.0)),
            ("A·绕 z 90°", None, (0.0, 0.0, 0.7071068, 0.7071068), None, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)),
            ("A·缩放", None, None, (2.0, 3.0, 0.5), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)),
            ("A·全量带枢轴差", (5.0, -3.0, 2.0), (0.0, 0.0, 0.7071068, 0.7071068), (2.0, 3.0, 0.5), (100.0, 50.0, -25.0), (30.0, 10.0, 5.0))):
        m.wf(pn, *Pn)
        m.wf(pp, *Pp)
        rec = W.make_rec(m.alloc(0x100), 0, 0, 0, [(0, t)] if t else None, [(0, q)] if q else None, [(0, s)] if s else None)
        W.set_mat(A0)
        m.call(E_NODE, args=(pn, pp), ecx=W.ctx, edx=rec)
        got = W.mat()
        want = trs_model(A0, t, q, s, [Pn[i] - Pp[i] for i in range(3)])
        okc = closev(got, want)
        vec_ok += okc
        lines.append("  [%s] %s ⇒ [%s]" % ("✓" if okc else "✗", label, " ".join(pe.fbits(v) for v in got)))
    A(vec_ok == 5, "验收向量逐条等于 M2（5/5）")
    lines.append("")
    text = "\n".join(lines) + "\n"
    tail = "-- 断言 %d/%d PASS\n" % (sum(asserts), len(asserts))
    if out_path:
        Path(out_path).write_text(text + tail, encoding="utf-8", newline="\n")
    print(text + tail, end="")
    print("summary-sha256=%s" % hashlib.sha256((text + tail).encode("utf-8")).hexdigest())
    sys.exit(0 if all(asserts) else 1)


IDENT12 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]

if __name__ == "__main__":
    main()
