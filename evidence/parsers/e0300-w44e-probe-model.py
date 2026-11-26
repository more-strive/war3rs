#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44e-probe-model.py v1 — 位级模型锚、手写模型 vs 符号执行式求值对拍、全 .text +0x78 普查（E-0300 增补八）。

  section_model  I-N 节：
    I-N-1 角与 sin/cos 余量、各层 z 基、两个恒等体
    I-N-2 手写模型（e0300-w44e-f32model）vs 符号执行式求值（e0300-w44e-symexec 导出的各原语式，按 FUN_6f1ad590
           的接线复合）：多组（角、轴、normalize、位置、顶点、法线）输入下逐位相同；手写模型自身再以纯 Python 与
           numpy.float32 两套算术互证
    I-N-3 方位表四个整数字段与放置偏移位型
    I-N-4 FUN_6f72c2f0 双线性：手写模型 vs 符号执行式求值逐位相同；门与 FUN_6f714520 吸附门/回写门的手读样例
    I-N-5 FUN_6f726380＋FUN_6f7262b0 矩形层号样例（纯整数）
  mode_sweep78  全 .text 位移 0x78 存储普查（负结论的镜像级通道；耗时较长，单独成模式与摘要）
只读；输出确定性。
"""
import math

MODEL_CONSTS = [
    (0x6FB6A66C, "π/180"), (0x6FA59560, "−90.0"), (0x6F95D80C, "128.0"), (0x6FA59554, "98304.0"),
    (0x6FA59548, "6144.0"), (0x6F952108, "1/128"), (0x6FA59558, "K1"), (0x6FA5952C, "K2"),
    (0x6F9618B0, "4.0"), (0x6F95A884, "eps"), (0x6FB6A6A4, "DAT_6fb6a6a4"), (0x6F95D54C, "thunk 乘数"),
]
ORIENT_TABLE = 0x6FA58408   # 16×0x18 {code[4], 镜像串[4], F8, Fc, F10, F14}


def _npbits(np, v):
    return int(np.float32(v).view(np.uint32))


def _hx(vals, bf):
    return " ".join("%08x" % bf(v) for v in vals)


def sym_compose(SX, sym, normalize):
    """按 FUN_6f1ad590 的接线（A=this、B=R）与 FUN_6f73e130 的调用序，把符号执行导出的各原语式复合成
    Mv[16]、Mn[16] 与两处 xform 出参[3] 的表达式树（变量：angle、a0..a2、p0..p2、v0..v2、n0..n2）。"""
    rot = sym["rot1"] if normalize != 0 else sym["rot0"]
    ax = {"angle": ("v", "angle")}
    ax.update(("AXIS[%d]" % j, ("v", "a%d" % j)) for j in range(3))
    R = [SX.subst(rot[4 * k], ax) for k in range(16)]
    ident = [sym["ident"][4 * k] for k in range(16)]
    mp = dict(("M[%d]" % j, ident[j]) for j in range(16))
    mp.update(("P[%d]" % j, ("v", "p%d" % j)) for j in range(3))
    T = [SX.subst(sym["translate"].get(4 * k, ident[k]), mp) for k in range(16)]
    ab = dict([("A[%d]" % j, T[j]) for j in range(16)] + [("B[%d]" % j, R[j]) for j in range(16)])
    mv = [SX.subst(sym["matmul"][4 * k], ab) for k in range(16)]
    ib = dict([("A[%d]" % j, ident[j]) for j in range(16)] + [("B[%d]" % j, R[j]) for j in range(16)])
    mn = [SX.subst(sym["matmul"][4 * k], ib) for k in range(16)]

    def xf(mat, prefix):
        m2 = dict(("M[%d]" % j, mat[j]) for j in range(16))
        m2.update(("V[%d]" % j, ("v", "%s%d" % (prefix, j))) for j in range(3))
        return [SX.subst(sym["xform"][4 * i], m2) for i in range(3)]
    return mv, mn, xf(mv, "v"), xf(mn, "n")


def section_model(img, Z, FM, SX, sym, out):
    out("")
    out("== I-N. 位级模型锚与对拍（手写模型 vs 符号执行式求值；各用纯 Python 与 numpy.float32 两套算术，逐项断言位级相同）==")
    Py, Np = FM.Py, FM.Np()
    DPy, DNp = SX.DPy(), (SX.DNp(FM.np) if FM.np is not None else None)
    bfp = Z.bits
    bfn = (lambda v: _npbits(FM.np, v)) if FM.np is not None else None
    consts = {}
    for va, nm in MODEL_CONSTS:
        w = Z.word(img, va)
        consts[nm] = Z.f_of(w)
        out("const %-16s @0x%08x bits=%08x f32=%r" % (nm, va, w, Z.f_of(w)))
    pi180, m90, k128 = consts["π/180"], consts["−90.0"], consts["128.0"]
    zbase = FM.f32(consts["DAT_6fb6a6a4"] * consts["thunk 乘数"])
    checks, fails, anchor = [], [], {}

    def chk(label, ok):
        checks.append((label, ok))
        if not ok:
            fails.append(label)
    arith = [("Py", Py, DPy, bfp)] + ([("Np", Np, DNp, bfn)] if FM.np is not None else [])

    out("")
    out("-- I-N-1 角、sin/cos 余量、各层 z 基、两个恒等体 --")
    angle = Py.mul(pi180, m90)
    out("angle = (π/180)f32 × (−90.0)f32 = %r bits=%08x" % (angle, bfp(angle)))
    if FM.np is not None:
        for nm, x in (("sin", math.sin(float(angle))), ("cos", math.cos(float(angle)))):
            v = FM.np.float32(x)
            lo, hi = FM.np.nextafter(v, FM.np.float32("-inf")), FM.np.nextafter(v, FM.np.float32("inf"))
            margin = min(abs(x - float(lo)), abs(float(hi) - x)) / abs(x)
            out("  %s((double)angle)=%.17g → f32=%r bits=%08x；到相邻 f32 的相对距离=%.3g"
                "（CRT sin/cos 的相对误差须远小于此才不改位型）" % (nm, x, float(v), _npbits(FM.np, float(v)), margin))
    for layer in range(16):
        z = Py.add(Py.mul(FM.f32(float(layer)), k128), zbase)
        out("  z(层%2d) = (float)%d × 128.0 + (%r) = %r bits=%08x" % (layer, layer, zbase, z, bfp(z)))
    ident_vals = [sym["ident"][4 * k] for k in range(16)]
    chk("两个恒等体（FUN_6f0d0af0/FUN_6f729040）同值", ident_vals == [sym["ident_void"][4 * k] for k in range(16)])
    chk("恒等体=单位阵", [Z.f_of(v[1]) for v in ident_vals] == FM.identity())

    out("")
    out("-- I-N-2 手写模型 vs 符号执行式求值（顶点阵 Mv 含平移；法线阵 Mn 无平移写入）--")
    comp = {0: sym_compose(SX, sym, 0), 1: sym_compose(SX, sym, 1)}

    def z_of(layer):
        return Py.add(Py.mul(FM.f32(float(layer)), k128), zbase)
    cases = [
        ("cliff 形：角=−90×π/180，轴=(0,0,1)，normalize=1", angle, (0.0, 0.0, 1.0), 1,
         [(1234.5, -567.25, z_of(2)), (0.0, 0.0, z_of(0)),
          (FM.f32(-98304.0 + 4096.0 + 3.0 * k128), FM.f32(-98304.0 + 8192.0 + 5.0 * k128), z_of(7)),
          (-0.0, 0.0, z_of(0))],
         [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), (64.0, 64.0, 64.0),
          (-128.0, 128.0, 200.0), (0.5, -0.5, 16.0)],
         [(0.0, 0.0, 1.0), (1.0, 0.0, 0.0), (0.6, 0.0, 0.8), (0.0, -1.0, 0.0)]),
        ("normalize=0 支：角 0.5，轴 (3,4,5)（非单位）", 0.5, (3.0, 4.0, 5.0), 0,
         [(10.0, 20.0, 30.0), (FM.f32(-98304.0 + 128.0), FM.f32(-98304.0 + 512.0), z_of(1))],
         [(0.0, 0.0, 0.0), (1.0, 2.0, 3.0), (-64.0, 96.0, -32.0)],
         [(0.0, 0.0, 1.0), (0.57735026, 0.57735026, 0.57735026)]),
        ("轴 (0,0.6,0.8)，角 2.0，normalize=1", 2.0, (0.0, 0.6, 0.8), 1,
         [(0.0, 0.0, 0.0), (5.5, -6.25, 7.125)], [(1.0, 0.0, 0.0), (0.0, 0.0, 1.0)], [(1.0, 0.0, 0.0), (0.0, 1.0, 0.0)]),
        ("角 0.0（sin=0 边界），轴 z，normalize=1", 0.0, (0.0, 0.0, 1.0), 1,
         [(-1.5, 2.5, -3.5)], [(3.0, -4.0, 5.0), (-0.0, 0.0, -2.0)], [(0.0, -1.0, 0.0), (0.0, 0.0, -1.0)]),
        ("角 π（f32），轴 y，normalize=1", FM.f32(math.pi), (0.0, 1.0, 0.0), 1,
         [(100.0, 200.0, 300.0)], [(1.0, 0.0, 0.0), (0.0, 0.0, -1.0)], [(0.0, 0.0, 1.0)]),
    ]

    def fv(t):
        """测试输入一律先舍入到 f32（纯 Python 路以双精度承载 f32 值，numpy 路先转 float32——输入须本身是 f32 可精确表示）。"""
        return tuple(FM.f32(x) for x in t)
    cases = [(t, FM.f32(a), fv(ax), nz, [fv(p) for p in ps], [fv(v) for v in vs], [fv(n) for n in ns_])
             for t, a, ax, nz, ps, vs, ns_ in cases]
    for title, ang, axis, normalize, positions, verts, norms in cases:
        mv_e, mn_e, out_v, out_n = comp[1 if normalize != 0 else 0]
        for pos in positions:
            for v in verts:
                for n in norms:
                    env = {"angle": ang, "a0": axis[0], "a1": axis[1], "a2": axis[2], "p0": pos[0], "p1": pos[1],
                           "p2": pos[2], "v0": v[0], "v1": v[1], "v2": v[2], "n0": n[0], "n1": n[1], "n2": n[2]}
                    got = {}
                    for an, M, D, bf in arith:
                        hmv, hmn = FM.build_matrices(M, pos, ang, axis, normalize)
                        hv, hn = FM.xform(M, hmv, v), FM.xform(M, hmn, n)
                        sv = [SX.ev(e, M, D, env) for e in out_v]
                        sn = [SX.ev(e, M, D, env) for e in out_n]
                        smv = [SX.ev(e, M, D, env) for e in mv_e]
                        got[an] = ([bf(x) for x in hv + hn + hmv], [bf(x) for x in sv + sn + smv])
                        chk("%s｜手写=符号执行[%s] pos=%s v=%s n=%s" % (title, an, pos, v, n), got[an][0] == got[an][1])
                        if title.startswith("cliff") and pos is positions[0] and v is verts[0] and n is norms[0]:
                            anchor["R"] = [bf(x) for x in FM.rot_matrix(M, ang, axis, normalize)]
                            anchor["Mv"] = [bf(x) for x in hmv]
                            anchor["Mn"] = [bf(x) for x in hmn]
                            anchor["out_v"] = [bf(x) for x in hv]
                            anchor["out_n"] = [bf(x) for x in hn]
                            anchor["angle"] = bf(ang)
                    if "Np" in got:
                        chk("%s｜纯Python=numpy pos=%s v=%s n=%s（手写与符号执行两路）" % (title, pos, v, n),
                            got["Py"] == got["Np"])
        out("  %-44s 输入组合 %d 组（位置 %d×顶点 %d×法线 %d）" % (
            title, len(positions) * len(verts) * len(norms), len(positions), len(verts), len(norms)))
    pos0 = cases[0][4][0]
    out("  cliff 形锚（位置 %s）：angle bits=%08x" % (pos0, anchor["angle"]))
    out("    R  = %s" % " ".join("%08x" % b for b in anchor["R"]))
    out("    Mv = %s" % " ".join("%08x" % b for b in anchor["Mv"]))
    out("    Mn = %s" % " ".join("%08x" % b for b in anchor["Mn"]))
    out("    顶点 (0,0,0)→ %s；法线 (0,0,1)→ %s" % (" ".join("%08x" % b for b in anchor["out_v"]),
                                              " ".join("%08x" % b for b in anchor["out_n"])))
    chk("cliff 形：Mv[12..14]==位置位型", anchor["Mv"][12:15] == [bfp(x) for x in pos0])
    chk("cliff 形：Mv[:12]==R[:12] 且 Mv[15]==1.0", anchor["Mv"][:12] == anchor["R"][:12] and anchor["Mv"][15] == 0x3F800000)
    chk("cliff 形：Mn==R", anchor["Mn"] == anchor["R"])
    chk("cliff 形：角位型=0xbfc90fdb", anchor["angle"] == 0xBFC90FDB)

    out("")
    out("-- I-N-3 方位表 @0x%08x（16×0x18 {code[4], 镜像串[4], F8, Fc, F10, F14}）--" % ORIENT_TABLE)
    out("  F8/Fc=放置偏移：FUN_6f742080 pos.x=(float)F8×128.0+(Xf−98304.0)，pos.y=(float)Fc×128.0+(Yf−98304.0)；")
    out("  F10/F14=条目范围偏移：FUN_6f713700 条目+0xc=x+F10、条目+0x8=y+F14")
    for i in range(16):
        base = ORIENT_TABLE + i * 0x18
        o = img.va2off(base)
        code = img.data[o:o + 4].decode("latin-1")
        code2 = img.data[o + 4:o + 8].decode("latin-1")
        f = [Z.word(img, base + k) for k in (0x08, 0x0C, 0x10, 0x14)]
        sf = [x - (1 << 32) if x & 0x80000000 else x for x in f]
        fx, fy = Py.mul(FM.f32(float(sf[0])), k128), Py.mul(FM.f32(float(sf[1])), k128)
        out("  [%2d] code=%s 镜像=%s F8=%+d Fc=%+d F10=%+d F14=%+d  F8×128=%r bits=%08x  Fc×128=%r bits=%08x" % (
            i, repr(code), repr(code2), sf[0], sf[1], sf[2], sf[3], fx, bfp(fx), fy, bfp(fy)))

    out("")
    out("-- I-N-4 FUN_6f72c2f0 双线性：手写模型 vs 符号执行式求值 --")
    k1, k2, r128, eps, k4 = consts["K1"], consts["K2"], consts["1/128"], consts["eps"], consts["4.0"]
    hs = [(50.0, 64.0, 40.0, 88.0), (7.0, 3.0, 3.0, 9.0), (1.0, 2.0, 3.0, 0.0), (-5.0, -5.0, -5.0, -5.0)]
    ns = [[0.0, 0.0, 1.0], [0.1, 0.0, 0.99], [0.0, 0.2, 0.98], [-0.3, 0.3, 0.9]]
    ios = [(32.0, 64.0, 5.0, 1), (-1.0, 64.0, 5.0, 1), (128.2, 1.0, 5.0, 0), (64.0, 64.0, 0.0, 1), (0.5, 127.5, -3.25, 1)]
    hs = [fv(h) for h in hs]
    ns = [list(fv(n)) for n in ns]
    ios = [fv(io[:3]) + (io[3],) for io in ios]
    io_e = sym["bil_io"][8]
    nrm_e = [sym["bil_nrm"][4 * i] for i in range(3)]
    n_gate = 0
    for h in hs:
        for dx, dy, z, snap in ios:
            for an, M, D, bf in arith:
                hz, hn, gate = FM.bilinear(M, [dx, dy, z], h, snap, ns, k1, k2, r128)
                if not gate:
                    n_gate += 1
                    continue
                env = {"IO[0]": dx, "IO[1]": dy, "IO[2]": z}
                env.update(("H[%d]" % i, h[i]) for i in range(4))
                env.update(("N[%d]" % i, ns[i // 3][i % 3]) for i in range(12))
                chk("bilinear[%s] h=%s io=%s z 手写=符号执行" % (an, h, (dx, dy, z, snap)),
                    bf(hz) == bf(SX.ev(io_e, M, D, env)))
                if snap:
                    chk("bilinear[%s] h=%s io=%s 法线 手写=符号执行" % (an, h, (dx, dy, z, snap)),
                        [bf(x) for x in hn] == [bf(SX.ev(e, M, D, env)) for e in nrm_e])
    out("  四角高度 %s；四角法线 %s；io(dx,dy,z,snap) %s" % (hs, ns, ios))
    out("  门不过（u 或 v 不在 [K1,K2]）的组合数=%d（符号执行不建模门，只核手写模型的门结果）" % n_gate)
    for dx, dy, z, snap in ios[:3]:
        hz, hn, gate = FM.bilinear(Py, [dx, dy, z], hs[0], snap, ns, k1, k2, r128)
        out("  样例 io=%s h=%s → 门=%s z=%r bits=%08x normal=%s" % (
            (dx, dy, z, snap), hs[0], gate, hz, bfp(hz),
            ("%s [%s]" % (" ".join("%r" % x for x in hn), _hx(hn, bfp))) if hn else "（不写）"))
    out("  FUN_6f714520 吸附门（flag≠0：a=min(|dx|,|dx−128|)、c=min(|dy|,|dy−128|)，4.0≤a 或 4.0≤c → 不吸）与回写门（|新z−旧z|<eps 不回写）：")
    for dx, dy, flag in ((1.0, 1.0, 1), (3.9, 125.0, 1), (4.0, 64.0, 1), (-1.0, 129.0, 1), (64.0, 64.0, 1), (1.0, 1.0, 0)):
        snapv, a, c = FM.snap_gate(Py, dx, dy, flag, k128, k4)
        if FM.np is not None:
            chk("snap_gate 纯Python=numpy dx=%s dy=%s flag=%d" % (dx, dy, flag),
                FM.snap_gate(Np, dx, dy, flag, k128, k4) == (snapv, a, c))
        out("    dx=%r dy=%r flag=%d → snap=%d a=%r c=%r" % (dx, dy, flag, snapv, a, c))
    for old, new in ((0.0, 0.0), (0.0, eps / 2), (0.0, eps), (1.0, 1.0 + eps * 4), (2.0, 2.0 - eps)):
        out("    |新 %r − 旧 %r| → (回写, 差)=%s" % (new, old, FM.write_back(Py, old, new, eps)))

    out("")
    out("-- I-N-5 FUN_6f726380＋FUN_6f7262b0 矩形层号（纯整数；闭区间；行/列钳到 ≤w/≤h；min 初值 cap、max 初值 0）--")
    grid = {(c, r): (c * 7 + r * 3) % 5 for c in range(6) for r in range(5)}

    def layer(c, r):
        return grid[(min(c, 5), min(r, 4))]
    out("  合成层号表（行 r=0..4，列 c=0..5）：" + " ; ".join("r%d=%s" % (r, [layer(c, r) for c in range(6)]) for r in range(5)))
    for rect, cap in (((1, 2, 1, 2), 3), ((3, 1, 1, 3), 3), ((0, 0, 4, 4), 15), ((4, 4, 4, 4), 2), ((2, 5, 2, 5), 15)):
        out("  rect{r0,c0,r1,c1}=%s cap=%d → (min 层, max 层)=%s" % (rect, cap, FM.rect_min_layer(layer, rect, cap, 5, 4)))

    out("")
    out("-- 对拍汇总：%d 项，不符 %d 项%s" % (len(checks), len(fails), "" if not fails else "  ← " + " ; ".join(fails[:6])))
    return {"checks": checks, "fails": fails, "anchor": anchor, "consts": consts}


def mode_sweep78(img, Z, FACTS, out):
    lo, hi = img.tva, img.tva + img.tn
    out("== 全 .text 位移 0x78 存储普查 [0x%08x,0x%08x)（基址非 ebp/esp/eip，任意变址形）==" % (lo, hi))
    st = FACTS.sweep_stores(img, lo, hi, 0x78)
    out("存储站总数=%d" % len(st))
    idx = [s for s in st if FACTS.INDEXED_78.search(s[2])]
    out("带变址形=%d" % len(idx))
    for e, va, t in idx:
        out("  fn=0x%08x  0x%08x: %s" % (e, va, t))
    inside = [s for s in st if FACTS.TERRAIN_LO <= s[1] < FACTS.TERRAIN_HI]
    outside = [s for s in st if not (FACTS.TERRAIN_LO <= s[1] < FACTS.TERRAIN_HI)]
    out("地形带内=%d 地形带外=%d" % (len(inside), len(outside)))
    imm0 = sum(1 for s in st if s[2].endswith(", 0"))
    imm = sum(1 for s in st if FACTS.IMM.search(s[2]))
    out("形式：立即数 0=%d 任立即数=%d 寄存器/内存源=%d" % (imm0, imm, len(st) - imm))
    ents = sorted({s[0] for s in outside})
    cand = []
    for ent in ents:
        tc = FACTS.func_calls_in(img, ent, FACTS.TERRAIN_CORE_LO, FACTS.TERRAIN_CORE_HI)
        if tc:
            cand.append((ent, tc))
    out("带外宿主函数=%d 个；其中直调地形模块函数 [0x%08x,0x%08x) 的=%d" % (
        len(ents), FACTS.TERRAIN_CORE_LO, FACTS.TERRAIN_CORE_HI, len(cand)))
    for ent, tc in cand[:40]:
        out("  fn=0x%08x terrain_callees=%s" % (ent, " ".join("0x%x" % c for c in tc[:6])))
    return {"st": st, "idx": idx, "inside": inside, "outside": outside, "cand": cand}
