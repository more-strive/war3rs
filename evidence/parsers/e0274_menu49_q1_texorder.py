# e0274_menu49_q1_texorder.py -- E-0274 事实④带内序：第 49 轮跑 3 运行期采样的纹理对象指针↔TEXS 下标对合（v1，2026-11-28 菜单台账第 65 轮）
#   纯离线解码（零桥、零 REA job、零 War3.exe 启动）。输入=菜单台账第 49 轮批次 A 跑 3 的原始采样
#   menu49-run3-summary.json（只读探针 menu49_probe3.py 产物；q1 记录带逐条：child/flags/pass/reg/槽条目+4、
#   槽条目原始 0x24 字节、纹理对象原始 0x40 字节）。从盘面字节独立钉定：
#   ① child 下标＝几何集下标（0x18 步块，空洞＝距离带件集）；
#   ② 纹理对象地址≡基址＋TEXS 下标×0x40（MainMenu3D_exp 的 GEOS→MTLS→TEXS 映射经 war3::model 解析转写）；
#   ③ 水面件（mat 13，KMTF 翻页 18..47）当时的纹理对象落在格点 37；
#   ④ 比较器 FUN_6f137d50 非 bit1 组（纹理对象指针升序→同指针按 child 序）作用在采样上＝绘制序
#      [4,16,5,17,1,3,9,15,10,0,11,14,2]，水面恒在末位。
#   --summary 输出确定性摘要；无 --summary 跑断言门。
# 用法：python -I e0274_menu49_q1_texorder.py <menu49-run3-summary.json> [--summary]
import hashlib
import json
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

# MainMenu3D_exp.mdx（War3x.mpq: UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx，798,240 B）
# 经 war3::model::parse 转写（2026-11-28 本窗 dump；Rust 侧 tests/menu_band_order_e0274 由档内独立重导）：
# 几何集下标 → (材质下标, 层0 filter_mode, 层0 shading, 静态 TEXS 下标)。
GEOS = {
    0: (8, 1, 0x00, 13), 1: (3, 0, 0x00, 5), 2: (13, 0, 0x00, 0), 3: (3, 0, 0x00, 5),
    4: (0, 0, 0x00, 0), 5: (1, 0, 0x00, 1), 6: (2, 3, 0xA1, 2), 7: (4, 3, 0x21, 8),
    8: (5, 3, 0x10, 10), 9: (6, 1, 0x10, 11), 10: (7, 0, 0x00, 12), 11: (9, 0, 0x00, 14),
    12: (10, 3, 0x21, 15), 13: (11, 3, 0x21, 15), 14: (12, 0, 0x01, 16), 15: (6, 1, 0x10, 11),
    16: (0, 0, 0x00, 0), 17: (1, 0, 0x00, 1),
}
WATER_FLIP = (18, 47)   # mat 13 层0 KMTF 轨 30 键的 TEXS 下标域（ocean_h.01..30）
TEXOBJ_STRIDE = 0x40
SLOT_STRIDE = 0x3C
PASS_SET = [0, 1, 2, 3, 4, 5, 9, 10, 11, 14, 15, 16, 17]   # fmt<2 件（第 49 轮运行期计数 13）
DIST_SET = [6, 7, 8, 12, 13]


def m_fmt(filter_mode):
    return {0: 0, 1: 1, 2: 2, 3: 3, 4: 3}.get(filter_mode, 4 if filter_mode == 5 else 0)


def slot_flags(filter_mode, shading):
    f = 0
    if filter_mode == 2:
        f |= 8
    elif 3 <= filter_mode <= 6:
        f |= 0xA
    if shading & 0x10:
        f |= 0x10
    if shading & 0x20:
        f |= 2
    if shading & 0x40:
        f |= 4
    if shading & 0x80000000:
        f |= 8
    return f


def dwords(hexstr):
    raw = bytes.fromhex(hexstr)
    return list(struct.unpack("<%dI" % (len(raw) // 4), raw[:len(raw) // 4 * 4]))


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    summary_mode = "--summary" in sys.argv[1:]
    if not args:
        print("usage: e0274_menu49_q1_texorder.py <menu49-run3-summary.json> [--summary]")
        sys.exit(2)
    raw = open(args[0], "rb").read()
    doc = json.loads(raw.decode("utf-8"))
    recs = doc["q1_records"]
    asserts = []

    def A(cond, msg):
        asserts.append((bool(cond), msg))

    lines = ["# E-0274 事实④带内序·第 49 轮跑 3 采样纹理对象↔TEXS 对合摘要（离线解码 v1）", ""]
    lines.append("A. 输入身份")
    lines.append("  menu49-run3-summary.json sha256 = %s（%d B）" % (hashlib.sha256(raw).hexdigest(), len(raw)))
    lines.append("  pid=%s gamedll_base=%s samples=%s walks=%s" % (doc.get("pid"), doc.get("gamedll_base"), doc.get("samples"), doc.get("walks")))

    # ---- B. 记录集形状 ----
    lines.append("")
    lines.append("B. q1 记录带形状")
    main13 = [r for r in recs if r["n"] == 21]
    other = [r for r in recs if r["n"] != 21]
    A(len(recs) == 15 and len(main13) == 13 and len(other) == 2, "15 条＝13 条 MM 相位稳定件＋2 条瞬态件")
    c0 = min(int(r["child"], 16) for r in main13)
    ks = sorted((int(r["child"], 16) - c0) // 0x18 for r in main13)
    A(all((int(r["child"], 16) - c0) % 0x18 == 0 for r in main13), "13 条 child 构成 0x18 步块")
    A(ks == PASS_SET, "child 下标集＝逐趟带件集 %s（空洞＝距离带 %s）" % (PASS_SET, DIST_SET))
    lines.append("  child 块基 0x%08x，下标集=%s ⇒ child 下标＝几何集下标，空洞＝距离带件 %s" % (c0, ks, DIST_SET))

    by_k = {(int(r["child"], 16) - c0) // 0x18: r for r in main13}
    slots = {k: dwords(r["slot_raw"]) for k, r in by_k.items()}
    texs = {k: dwords(r["tex_raw"]) for k, r in by_k.items()}
    A(all(s[0] == 2 and s[2] == 1 for s in slots.values()), "13 条槽条目 +0x00=2、+0x08=1")
    S = {k: int(r["rec4"], 16) - 4 for k, r in by_k.items()}
    s0 = min(S.values())
    A(all((S[k] - s0) % SLOT_STRIDE == 0 for k in S), "槽条目按 0x3c 步落格（基 0x%08x）" % s0)
    j = {k: (S[k] - s0) // SLOT_STRIDE for k in S}
    # 首次使用序＝几何集序（几何集 3/15/16/17 复用已建槽）
    first_use = []
    for k in range(18):
        if GEOS[k][0] not in first_use:
            first_use.append(GEOS[k][0])
    A(len(first_use) == 14, "14 个材质首次使用序无重复（几何集 3/15/16/17 复用已建槽）")
    j_exp = {k: first_use.index(GEOS[k][0]) for k in PASS_SET}
    A(j == j_exp, "槽下标＝材质首次使用序（几何集序）%s" % j_exp)
    lines.append("  槽下标 j＝材质首次使用序：%s" % ", ".join("k%d→j%d(mat %d)" % (k, j[k], GEOS[k][0]) for k in PASS_SET))

    # ---- C. 旗标/fmt 对合 ----
    lines.append("")
    lines.append("C. 槽条目 +0x04 旗标与 +0x18 fmt 对合（创建式 FUN_6f13ca00）")
    for k in PASS_SET:
        _mat, filt, shade, _tex = GEOS[k]
        A(slots[k][1] == slot_flags(filt, shade), "k%d 槽 +0x04=%#x＝旗标公式(filter %d, shading %#x)" % (k, slots[k][1], filt, shade))
        A(slots[k][6] == m_fmt(filt), "k%d 槽 +0x18=%d＝M(filter %d)" % (k, slots[k][6], filt))
    lines.append("  13/13 旗标与 fmt 逐条对合（k9/k15=0x10＝Chains_silver TwoSided；k0=fmt 1；余 0）")

    # ---- D. 纹理对象格点 ----
    lines.append("")
    lines.append("D. 纹理对象地址≡基址＋TEXS 下标×0x40")
    base = slots[4][4]
    obs = {}
    for k in PASS_SET:
        if k == 2:
            continue
        t = slots[k][4]
        A((t - base) % TEXOBJ_STRIDE == 0 and (t - base) // TEXOBJ_STRIDE == GEOS[k][3],
          "k%d 纹理对象 0x%08x＝基址 0x%08x＋TEXS %d×0x40" % (k, t, base, GEOS[k][3]))
        obs[GEOS[k][3]] = t
    # 链读：passrec＝下一槽条目 +0x10 起 0x2c 字节（[S_j+0x38]→S_{j+1}），其首 dword＝下一槽的纹理对象
    j_to_k = {j[k]: k for k in PASS_SET}
    chain = {}
    for k in PASS_SET:
        pr = dwords(by_k[k]["passrec_raw"])
        jj = j[k] + 1
        if jj in j_to_k:
            kk = j_to_k[jj]
            A(pr[0] == slots[kk][4], "k%d passrec 首 dword＝下一槽(k%d)纹理对象（[S+0x38] 链读对合）" % (k, kk))
        elif jj == 5:
            chain[2] = pr[0]
            A((pr[0] - base) // TEXOBJ_STRIDE == 2 and (pr[0] - base) % TEXOBJ_STRIDE == 0,
              "链读 j4→j5（mat 2 Blue_Glow2）纹理对象 0x%08x＝TEXS 2 格点" % pr[0])
            obs[2] = pr[0]
        elif jj == 11:
            chain[15] = pr[0]
            A((pr[0] - base) // TEXOBJ_STRIDE == 15 and (pr[0] - base) % TEXOBJ_STRIDE == 0,
              "链读 j10→j11（mat 10 grad1）纹理对象 0x%08x＝TEXS 15 格点" % pr[0])
            obs[15] = pr[0]
    lines.append("  纹理对象基址 0x%08x（TEXS 0 Iceberg_New）；观测到的静态纹理对象格点：" % base)
    for tex in sorted(obs):
        lines.append("    TEXS %2d → 0x%08x" % (tex, obs[tex]))
    tw = slots[2][4]
    A((tw - base) % TEXOBJ_STRIDE == 0 and WATER_FLIP[0] <= (tw - base) // TEXOBJ_STRIDE <= WATER_FLIP[1],
      "水面（k2）纹理对象 0x%08x＝格点 %d ∈ 翻页域 %d..%d" % (tw, (tw - base) // TEXOBJ_STRIDE, WATER_FLIP[0], WATER_FLIP[1]))
    A((tw - base) // TEXOBJ_STRIDE == 37, "水面当时格点＝37（ocean_h.20）")
    lines.append("  水面（k2，mat 13 KMTF 翻页）当时纹理对象 0x%08x＝格点 37（TEXS 37＝ocean_h.20）" % tw)
    dims = {k: (texs[k][5], texs[k][6]) for k in PASS_SET}
    lines.append("  纹理尺寸 [T+0x14]W×[T+0x18]H：%s" % ", ".join("k%d %d×%d" % (k, dims[k][0], dims[k][1]) for k in PASS_SET))
    A(dims[14] == (0x200, 0x200) and dims[9] == (0x40, 0x20) and dims[0] == (0x100, 0x80),
      "尺寸对合：天穹 0x200²、Chains 0x40×0x20、Albatross 0x100×0x80")

    # ---- E. 比较器序 ----
    lines.append("")
    lines.append("E. 比较器 FUN_6f137d50 非 bit1 组（纹理对象指针升序，同指针按 child）作用在采样上")
    ptr_of = {k: slots[k][4] for k in PASS_SET}
    order = sorted(PASS_SET, key=lambda k: (ptr_of[k], k))
    A(order == [4, 16, 5, 17, 1, 3, 9, 15, 10, 0, 11, 14, 2], "采样指针升序序＝[4,16,5,17,1,3,9,15,10,0,11,14,2]")
    lines.append("  绘制序（升序走排序后指针表）：%s" % order)
    lines.append("  ⇒ 天穹（k14，TEXS 16）第 8 组、水面（k2，TEXS 18..47）恒末位")
    inv = True
    for tid in range(WATER_FLIP[0], WATER_FLIP[1] + 1):
        o = sorted(PASS_SET, key=lambda k: (tid if k == 2 else GEOS[k][3], k))
        inv &= o[-1] == 2 and o.index(2) > o.index(14)
    A(inv, "翻页域 18..47 全 30 帧下水面恒末位、恒后于天穹")
    lines.append("  翻页域 18..47 逐帧验证：水面恒末位、恒后于天穹（30/30）")

    lines.append("")
    lines.append("F. 断言清单（%d 条）" % len(asserts))
    for v, m in asserts:
        lines.append("  [%s] %s" % ("PASS" if v else "FAIL", m))
    text = "\n".join(lines) + "\n"
    n_ok = sum(1 for v, _ in asserts if v)
    ok = all(v for v, _ in asserts)
    verdict = "-- 断言 %d/%d %s；digest %s\n" % (n_ok, len(asserts), "PASS" if ok else "FAIL",
                                                 hashlib.sha256(text.encode("utf-8")).hexdigest()[:16])
    if summary_mode:
        print(text + verdict, end="")
    else:
        print("asserts %d/%d %s" % (n_ok, len(asserts), "PASS" if ok else "FAIL"))
        for v, m in asserts:
            if not v:
                print("  [FAIL] %s" % m)
        print("summary-sha256(首 16)=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest()[:16])
    sys.exit(0 if ok else 1)


main()
