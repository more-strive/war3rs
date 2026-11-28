# probe_e0302_billboard_fixed.py -- E-0302 第 59 轮修订契约 7／9／10 的固定验收向量（v1，2026-11-28 菜单 M2 写码窗）
#   承接：evidence/summaries/e0302-billboard-emu.txt E2／I 节——旗标位 0x40 的消费体 FUN_6f77e210 与行走器
#   FUN_6f77cc30 全程调色板在该摘要里只有随机例的「不符数」，没有可按同输入对拍的固定读数；J 节固定向量的起始矩阵
#   是单位旋转、单节点、不经行走器。写码窗（菜单 M2 刀③）要「同输入对拍」⇒ 本件补固定读数。
#   本件不立新结论：独立模型（probe_e0302_billboard_emu 的 node_model／lockz_model／ref_vec）原样复用，
#   每条固定向量仍与引擎真实字节执行（uc_emu32/unicorn）对拍，不符即断言红。**不改已登记的探针与摘要。**
#   节：
#     Z. 固定输入（全部写死；float32）
#     B. FUN_6f77e210（旗标位 0x40 的消费体）单步固定例——ECX=ctx，实参=float(ctx+0x40)
#     C. FUN_6f77fb40（逐节点求值）单步固定例——起始矩阵 A 非单位旋转（看板臂的 D 取自进入臂时的栈顶）
#     D. 行走器 FUN_6f77cc30 全程·单节点骨——旗标 8 值 × 根矩阵 {单位, 固定随机} × 键 {全键, 无键} ⇒ 骨调色板条目
#     E. 行走器全程·父子两层（菜单语料形）——HELP 父 0x08＋BONE 子 0x08；BONE 父 0x40＋BONE 子；BONE 父 0x08＋BONE 子 0x10
#   行走器序（FUN_6f77e290 asm：0x6f77e352 调 fb40 → 0x6f77e357..0x6f77e35f 子下标<子数则先递归子节点 → 子节点走完
#   0x6f77e369 才调 FUN_6f77db20 → 退层）：子节点以父的 fb40 终值为基，T(−P) 与 0x40 修正只作用于本节点层的调色板。
#   确定性：输入全部写死；无时间戳；连续两次运行输出同 sha256。
# 用法: python -I probe_e0302_billboard_fixed.py <Game.dll> <输出摘要.txt>
# 依赖：uc_emu32（unicorn 2.1.4）；probe_e0302_billboard_emu（模型与合成世界，import 复用，不改其文件）。
import contextlib
import hashlib
import importlib.util
import io
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


bb = _load("probe_e0302_billboard_emu")     # 独立模型 node_model／lockz_model／ref_vec／norm_rows／row_len；合成世界 BBWorld
pt, pe, uc = bb.pt, bb.pe, bb.uc
f32, fbits = bb.f32, bb.fbits
E_NODE, E_LOCKZ, E_WALK0 = bb.E_NODE, bb.E_LOCKZ, bb.E_WALK0


def V(*xs):
    return [f32(x) for x in xs]


# ---------------- 固定输入 ----------------
ROOT_I = V(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0)
ROOT_R = V(1.5, -0.25, 0.75, 0.5, 2.0, -1.25, -0.375, 0.625, 0.8, 120.5, -73.25, 41.5)
EYE = V(12.5, -3.25, 7.0)
TGT = V(-8.5, 20.75, 3.5)
P0 = V(100.0, 50.0, -25.0)
P1 = V(-15.5, 22.75, 9.5)
T1 = V(5.0, -3.0, 2.0)
Q1 = V(0.267261, 0.534522, 0.801784, 0.0)       # (1,2,3,0)/√14：绕 (1,2,3) 转 180°
S1 = V(2.0, 3.0, 0.5)
T2 = V(-4.25, 6.5, 1.75)
Q2 = V(0.0, 0.0, 0.7071068, 0.7071068)          # 绕 z 90°
S2 = V(1.5, 0.75, 1.25)
ZERO3 = [0.0, 0.0, 0.0]
BAK_I = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 7.0, 8.0, 9.0]   # J 节同值


def fs(v):
    return " ".join("%.9g" % x for x in v)


def bits(v):
    return "[" + " ".join(fbits(x) for x in v) + "]"


def lst(v):
    return "[" + fs(v) + "]"


def bak_of(root):
    """FUN_6f77a650 的备份窗口形（归一化行＋行长度＋平移行）。"""
    nr = bb.norm_rows(root)
    return nr[0:3] + nr[3:6] + nr[6:9] + [bb.row_len(root, i) for i in range(3)] + root[9:12]


def tp(M, p):
    """db20 的 BONE 臂：M ← T(−p)·M（行向量）。"""
    return pt.trs_model(M, None, None, None, [-x for x in p])


def main():
    dll, out_path = sys.argv[1], (sys.argv[2] if len(sys.argv) > 2 else "")
    L, asserts = [], []

    def A(cond, msg):
        asserts.append(bool(cond))
        L.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    def close(got, want):
        return pt.closev(got, want, 3e-5, 3e-5)

    L.append("# E-0302 第 59 轮修订契约 7／9／10：固定验收向量（uc_emu32/unicorn %s；零桥零进程；模型＝probe_e0302_billboard_emu 原样复用）"
             % uc.unicorn.__version__)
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
    W = bb.BBWorld(m)
    pn, pp = m.alloc(16), m.alloc(16)
    L.append("")
    # ================= Z =================
    L.append("Z. 固定输入（全部写死；float32；12 浮点＝行主序 3×4 行向量约定，bak＝FUN_6f77a650 备份窗口 15 浮点）")
    for name, v in (("ROOT_I", ROOT_I), ("ROOT_R", ROOT_R), ("EYE", EYE), ("TGT", TGT), ("P0", P0), ("P1", P1),
                    ("T1", T1), ("Q1", Q1), ("S1", S1), ("T2", T2), ("Q2", Q2), ("S2", S2), ("BAK_I", BAK_I)):
        L.append("  %s=%s" % (name, lst(v)))
    C_REF = bb.ref_vec(TGT, EYE)
    L.append("  C_REF(target−eye，|v|²≥2^-22 归一化)=%s" % lst(C_REF))
    L.append("  BAK_R(ROOT_R 经 FUN_6f77a650 的模型形)=%s" % lst(bak_of(ROOT_R)))
    L.append("")
    # ================= B =================
    L.append("B. FUN_6f77e210（旗标位 0x40 的消费体）单步固定例（ECX=ctx，实参=float(ctx+0x40)＝bak 平移行 z；行＝M=[12] bak=[15] c=[3] ⇒ 栈顶 [12 浮点 float32 位型]）")
    bad_b = 0
    for label, M0, bak, c in (
            ("B1", V(1, 0, 0, 0, 1, 0, 0, 0, 1, 10, 20, 30), BAK_I, V(0.3, 0.5, 0.81)),
            ("B2", V(2, 0, 0, 0, 0, 3, 0, -1, 0, 5, -6, 7), V(0, 0, 3, 2, 0, 0, 0, -0.5, 0, 3, 2, 0.5, 100, -40, 12.5),
             V(0.267261, 0.534522, 0.801784)),
            ("B3", ROOT_R, bak_of(ROOT_R), C_REF),
            ("B4", V(0.5, 0.5, -0.7071068, -0.5, 0.5, 0.7071068, 0.7071068, 0.7071068, 0.0, -3.5, 8.25, 0.125),
             [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0], V(0.0, 0.0, -1.0))):
        W.set_bak(bak)
        W.set_c(c)
        W.set_mat(M0)
        m.call(E_LOCKZ, args=(struct.unpack("<I", struct.pack("<f", bak[14]))[0],), ecx=W.ctx)
        got = W.mat()
        want = bb.lockz_model(M0, bak, c)
        bad_b += not close(got, want)
        L.append("  %s M=%s bak=%s c=%s ⇒ %s" % (label, lst(M0), lst(bak), lst(c), bits(got)))
    A(bad_b == 0, "FUN_6f77e210 固定例 4 条＝模型（不符=%d）：先 b450〔三行 ← normalize(bak 行)_i × |栈顶行_i|〕，"
                  "再平移行 x/y −= c.x/c.y×10、z ← bak 平移行 z − c.z×10" % bad_b)
    L.append("")
    # ================= C =================
    L.append("C. FUN_6f77fb40（逐节点求值）单步固定例——起始矩阵 A＝ROOT_R（三行长度互异；看板臂的 D 取自进入臂时的栈顶）；"
             "键 T1／Q1／S1；枢轴 本=P0 父=(30,10,5)；c＝C_REF（行＝fb=[旗标字节] ⇒ 栈顶 [12 浮点 float32 位型]）")
    PP = V(30.0, 10.0, 5.0)
    L.append("  PP=%s" % lst(PP))
    bak_c = bak_of(ROOT_R)
    bad_c = 0
    for fb in (0x00, 0x08, 0x10, 0x20, 0x38, 0x40, 0x48):
        W.set_bak(bak_c)
        W.set_c(C_REF)
        W.setup([(0, 1000)], 0, 0, 0)
        rec = W.make_rec(m.alloc(0x100), 0, 0, fb, [(0, tuple(T1))], [(0, tuple(Q1))], [(0, tuple(S1))])
        m.wf(pn, *P0)
        m.wf(pp, *PP)
        m.w(W.slots + 0x24, b"\0\0")
        W.set_mat(ROOT_R)
        m.call(E_NODE, args=(pn, pp), ecx=W.ctx, edx=rec)
        got = W.mat()
        want = bb.node_model(ROOT_R, tuple(T1), tuple(Q1), tuple(S1), P0, PP, C_REF, fb, bak_c)
        bad_c += not close(got, want)
        L.append("  C fb=0x%02x ⇒ %s" % (fb, bits(got)))
    A(bad_c == 0, "FUN_6f77fb40 固定例 7 条＝模型（不符=%d）：平移体 →〔0x38 臂〕→ 旋转体 →〔0x08／0x10／0x20 臂〕→ 缩放体" % bad_c)
    L.append("")
    # ================= D =================
    band = m.alloc(0x80)
    va_, vb_ = m.alloc(16), m.alloc(16)
    roots = m.alloc(8)
    m.w32(band, W.palette)
    m.w32(band + 0x10, W.piv_obj)
    m.w32(band + 0x30, vb_)
    m.w32(band + 0x34, va_)
    m.w32(W.data + 0xB0, roots)
    m.w32(W.data + 0xAC, 1)
    m.wf(vb_, *EYE)
    m.wf(va_, *TGT)
    m.wf(W.pivots, *P0)
    m.wf(pp, 0.0, 0.0, 0.0)
    L.append("D. 行走器 FUN_6f77cc30 全程·单节点骨（bfe0 初始化＋参考向量＋a650 备份＋记录环＋e290→fb40→db20；类型 3、骨下标 3；"
             "带 eye=EYE target=TGT ⇒ c＝C_REF；枢轴 P0、父枢轴 0；序列 [0,1000] 时刻 0；动画对象旗标 0x80）")
    L.append("  行＝fb=[旗标字节] root=I|R keys=full|none（full＝T1／Q1／S1 各一键；none＝三轨皆无） ⇒ 骨调色板条目 [12 浮点 float32 位型]")
    bad_d = 0
    c_bad = 0
    n_d = 0
    for fb in (0x00, 0x08, 0x10, 0x20, 0x38, 0x40, 0x48, 0x78):
        is_bb = (fb & 0x38) in (0x08, 0x10, 0x20, 0x38)
        for rname, Root in (("I", ROOT_I), ("R", ROOT_R)):
            bak = bak_of(Root)
            for kname, keys in (("full", ([(0, tuple(T1))], [(0, tuple(Q1))], [(0, tuple(S1))])),
                                ("none", (None, None, None))):
                m.wf(W.palette, *([7.5] * 12 * 8))
                W.setup([(0, 1000)], 0, 0, 0x80)
                rec = W.make_rec(m.alloc(0x100), 0, 3, fb, keys[0], keys[1], keys[2], 3, None)
                m.w32(roots, rec)
                W.set_mat(Root)
                W.c_seen.clear()
                m.call(E_WALK0, args=(band,), ecx=W.node, edx=W.data)
                n_d += 1
                c_ok = len(W.c_seen) == (1 if is_bb else 0) and (not is_bb or close(W.c_seen[0], C_REF))
                c_bad += not c_ok
                wm = bb.node_model(Root, tuple(T1) if kname == "full" else tuple(ZERO3),
                                   tuple(Q1) if kname == "full" else None, tuple(S1) if kname == "full" else None,
                                   P0, ZERO3, C_REF, fb, bak)
                want = tp(wm, P0)
                if fb & 0x40:
                    want = bb.lockz_model(want, bak, C_REF)
                got = m.rf(W.palette + 0x30 * 3, 12)
                bad_d += not close(got, want)
                L.append("  D fb=0x%02x root=%s keys=%s ⇒ %s" % (fb, rname, kname, bits(got)))
    A(c_bad == 0, "看板体入口实读的参考向量（ctx+0x4c）＝C_REF，位组看板节点恰读 1 次、无位组节点 0 次（不符=%d）" % c_bad)
    A(bad_d == 0, "行走器单节点骨固定例 %d 条＝模型（不符=%d）：调色板＝[位 0x40 ⇒ e210]·T(−P0)·缩放体(看板臂(旋转体(平移体(根矩阵))))" % (n_d, bad_d))
    L.append("")
    # ================= E =================
    L.append("E. 行走器全程·父子两层（同一带与参考向量；父＝根记录〔带外父 ⇒ 父枢轴 0〕、子＝父的唯一子记录〔父枢轴 P0〕）")
    L.append("  行＝例名 root=I|R ⇒ 父层栈顶=[12 位型] 子层栈顶=[12 位型] 父调色板=[12 位型|-] 子调色板=[12 位型 float32 位型]")
    L.append("  （HELP 类型 0 不写调色板；BONE 层栈顶＝db20 的 T(−P) 与〔位 0x40 ⇒〕e210 之后的 12 浮点，与调色板条目同值）")
    K1, K2, K0 = ([(0, tuple(T1))], [(0, tuple(Q1))], [(0, tuple(S1))]), ([(0, tuple(T2))], [(0, tuple(Q2))], [(0, tuple(S2))]), (None, None, None)
    # (例名, 父类型, 父旗标, 父键, 子类型, 子旗标, 子键)；父骨下标 1、子骨下标 2。
    E_CASES = (
        ("E1 HELP父0x08无键+BONE子0x08全键", 0, 0x08, K0, 3, 0x08, K1),
        ("E2 BONE父0x40全键+BONE子0x00全键2", 3, 0x40, K1, 3, 0x00, K2),
        ("E3 BONE父0x08全键+BONE子0x10全键2", 3, 0x08, K1, 3, 0x10, K2),
        ("E4 BONE父0x00全键2+BONE子0x48全键", 3, 0x00, K2, 3, 0x48, K1),
    )
    bad_e = 0
    n_e = 0
    m.wf(W.pivots + 12 * 0, *P0)
    m.wf(W.pivots + 12 * 1, *P1)
    bone0, bone1 = 1, 2
    for label, typ0, fb0, (tr0, rt0, sc0), typ1, fb1, (tr1, rt1, sc1) in E_CASES:
        for rname, Root in (("I", ROOT_I), ("R", ROOT_R)):
            bak = bak_of(Root)
            m.wf(W.palette, *([7.5] * 12 * 8))
            W.setup([(0, 1000)], 0, 0, 0x80)
            r1 = W.make_rec(m.alloc(0x100), 1, typ1, fb1, tr1, rt1, sc1, bone1, None)
            r0 = W.make_rec(m.alloc(0x100), 0, typ0, fb0, tr0, rt0, sc0, bone0, [r1])
            m.w32(roots, r0)
            W.set_mat(Root)
            m.call(E_WALK0, args=(band,), ecx=W.node, edx=W.data)
            n_e += 1
            k0 = (tr0 is not None, rt0 is not None, sc0 is not None)
            k1 = (tr1 is not None, rt1 is not None, sc1 is not None)
            M0 = bb.node_model(Root, tuple(tr0[0][1]) if k0[0] else tuple(ZERO3), tuple(rt0[0][1]) if k0[1] else None,
                               tuple(sc0[0][1]) if k0[2] else None, P0, ZERO3, C_REF, fb0, bak)
            M1 = bb.node_model(M0, tuple(tr1[0][1]) if k1[0] else tuple(ZERO3), tuple(rt1[0][1]) if k1[1] else None,
                               tuple(sc1[0][1]) if k1[2] else None, P1, P0, C_REF, fb1, bak)
            lay0 = M0 if typ0 == 0 else tp(M0, P0)
            if typ0 == 3 and (fb0 & 0x40):
                lay0 = bb.lockz_model(lay0, bak, C_REF)
            lay1 = tp(M1, P1)
            if fb1 & 0x40:
                lay1 = bb.lockz_model(lay1, bak, C_REF)
            got0, got1 = W.mat(0x30), W.mat(0x60)
            bad_e += not close(got0, lay0)
            bad_e += not close(got1, lay1)
            pal0 = "-"
            if typ0 == 3:
                gp0 = m.rf(W.palette + 0x30 * bone0, 12)
                bad_e += not close(gp0, lay0)
                pal0 = bits(gp0)
            gp1 = m.rf(W.palette + 0x30 * bone1, 12)
            bad_e += not close(gp1, lay1)
            L.append("  E %s root=%s ⇒ 父层栈顶=%s 子层栈顶=%s 父调色板=%s 子调色板=%s"
                     % (label, rname, bits(got0), bits(got1), pal0, bits(gp1)))
    A(bad_e == 0, "行走器父子两层固定例 %d 条＝模型（不符=%d）：子以父的 fb40 终值为基；T(−P) 与位 0x40 修正只进本节点层的调色板" % (n_e, bad_e))
    L.append("")
    L.append("-- 断言 %d/%d %s" % (sum(asserts), len(asserts), "PASS" if all(asserts) else "FAIL"))
    text = "\n".join(L) + "\n"
    if out_path:
        Path(out_path).write_bytes(text.encode("utf-8"))
    sys.stdout.write(text)
    return all(asserts)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
