# probe_e0301_pivot_panel.py -- E-0301 消费注记二「补偿后面板被传送离位」像素观察的文件数据域复核
#   （v1，2026-11-27 菜单台账第 62 轮取证窗 L2 续班；零桥零码）
#   承接：e0301.md 消费注记二（2026-11-20 回滚的枢轴试验式 T(p)·W·T(−p)；「TopLeftPanel-Expansion 360/1256 顶点位移 max 996.5
#   ⇒ 面板传送离位」）与勘正候选注记（2026-11-27：「像素观察未在文件数据域复现」＝e0302.md 第 57 轮未决 4）。
#   本件在文件数据域做五件事（姿态模型沿用 probe_e0302_corner_death_pose.py：ENG＝引擎真式，式子经
#   probe_e0302_pivot_trs_emu.py 真实字节执行对拍；EXP＝回滚试验式＝产品 anima.rs::pivot_compensate 字面式
#   {t' = t + p − R·p} 套在无枢轴世界变换上；PLAIN＝产品现行无补偿；PROD 采样＝产品整轨读法）：
#     A. 目标身份；
#     B. 四角层模型全部序列逐 100ms：可见件上 max|ENG − EXP|——试验式是否会把面板顶点移离引擎位置；
#     C. 审计口径复算（产品 tests/model_hole_audit.rs::corner_pivot_displacement_audit：t=0 全顶点「无补偿 − 补偿」）：
#        四元数按 wxyz 读（产品当时缺陷）＝e0301 所记 360／996.5、172／2.77；按 xyzw 读（现行）的读数；
#     D. 审计大数的来源归属：枢轴远离原点、产品整轨读法在 t=0 施加了旋转的节点（|p − R·p| 大）及其几何集的可见性；
#        以及补偿后位置对文件原位的偏差（「补偿后」是否真的离位）；
#     E. 产品现行读法对引擎真式的可见顶点位移（按序列族）——与枢轴试验式无关的现行偏差面。
#   不含：任何像素读数、运行期取值、原版同相位对拍。确定性：固定步长；无时间戳；连续两次运行输出同 sha256。
# 用法: python -I probe_e0301_pivot_panel.py <安装根目录> <输出摘要.txt>
import hashlib
import importlib.util
import math
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


CDP = _load("probe_e0302_corner_death_pose")
K = CDP.K
STEP = 100
CORNERS = ["TopLeftPanel", "TopLeftPanel-Expansion", "TopRightPanel", "TopRightPanel-Expansion"]
MENU_STATES = ("Death", "Stand Alternate", "Birth", "Stand", "MainMenu Birth", "MainMenu Stand", "MainMenu Death")


def alpha_at(m, gi, s, e, time):
    rec = next((x for x in m["geoas"] if x["gid"] == gi), None)
    if rec is None or rec["kgao"] is None:
        return 1.0
    return K.scalar_at(rec["kgao"][2], s, e, time, True, 1.0)[0]


def visible_in(m, s, e, time):
    return [gi for gi in range(len(m["geos"])) if alpha_at(m, gi, s, e, time) > 0]


def ndisp(pa, pb, sel, thr):
    return sum(1 for gi in sel for a, b in zip(pa[gi], pb[gi]) if math.dist(a, b) > thr)


def maxdisp(pa, pb, sel):
    return max((math.dist(a, b) for gi in sel for a, b in zip(pa[gi], pb[gi])), default=0.0)


def seq_family(sq):
    """序列族：菜单态七条（角层模型 SEQS[0..6]）单列；其余按界面态名前缀归并，兜底「其他界面态」。"""
    nm = sq["name"]
    if nm in MENU_STATES:
        return "菜单态七序列"
    for pre, fam in (("RealmSelection", "RealmSelection*"), ("Battlenet", "Battlenet*"), ("SinglePlayerSkirmish", "Skirmish*"),
                     ("SinglePlayer", "SinglePlayer*"), ("MainCancelPanel", "MainCancelPanel*")):
        if nm.startswith(pre):
            return fam
    return "其他界面态"


def main():
    root, out_path = sys.argv[1], (sys.argv[2] if len(sys.argv) > 2 else "")
    L, asserts = [], []

    def say(line=""):
        L.append(line)
        print(line)

    def A(cond, msg):
        asserts.append(bool(cond))
        say("  [%s] %s" % ("PASS" if cond else "FAIL", msg))
        return cond

    say("# E-0301 第 62 轮：「补偿后面板被传送离位」文件数据域复核（角层四模型全序列；零桥零进程）")
    say("")
    say("A. 目标身份（覆盖序 %s）" % "→".join(K.CHAIN))
    models = {name: CDP.load_model(root, name) for name, _p in K.MODELS}
    for name, m in models.items():
        say("  %-26s 生效档=%-14s %dB sha256=%s  SEQS=%d 节点=%d 几何集=%d 枢轴=%d" % (
            name, m["arch"], m["size"], m["sha"][:16], len(m["seqs"]), len(m["nodes"]), len(m["geos"]), len(m["pivots"])))
    A(len(models) == 8 and all(m["sha"] for m in models.values()) and all(len(models[n]["seqs"]) == 62 for n in CORNERS),
      "菜单 8 模型可读；角层四模型各 62 条序列")
    say("")
    # ================= B =================
    say("B. 回滚试验式 EXP 对引擎真式 ENG 的位移（可见件；四角层模型全部序列逐 %dms）" % STEP)
    worst = {}
    for name in CORNERS:
        m = models[name]
        piv = m["pivots"]
        gmax, gcnt, gnv, ntime = 0.0, 0, 0, 0
        per = {}
        for sq in m["seqs"]:
            s, e = sq["start"], sq["end"]
            fmax, fcnt = 0.0, 0
            for t in sorted(set(x for x in list(range(s, e, STEP)) + [e - 1] if s <= x < e)):
                sel = visible_in(m, s, e, t)
                if not sel:
                    continue
                ntime += 1
                pe = CDP.skinned_piv(m["geos"], m["verts"], CDP.pose_world(m["nodes"], m["by_id"], "engp", t, t, s, e, m["glbs"], "xyzw", pivots=piv), sel, piv)
                ex = CDP.skinned_exp(m["geos"], m["verts"], CDP.pose_world(m["nodes"], m["by_id"], "eng", t, t, s, e, m["glbs"], "xyzw"), sel, piv)
                gnv += sum(len(m["verts"][gi]) for gi in sel)
                fmax, fcnt = max(fmax, maxdisp(pe, ex, sel)), fcnt + ndisp(pe, ex, sel, 1e-2)
            key = seq_family(sq)
            per[key] = (max(per.get(key, (0.0, 0))[0], fmax), per.get(key, (0.0, 0))[1] + fcnt)
            gmax, gcnt = max(gmax, fmax), gcnt + fcnt
        worst[name] = (gmax, gcnt)
        say("  %-26s 抽样时刻 %d、可见顶点样本 %d：max|ENG−EXP|=%.4f；偏差>0.01 的顶点样本=%d；按序列族 max=%s" % (
            name, ntime, gnv, gmax, gcnt, " ".join("%s:%.4f" % (k, v[0]) for k, v in per.items())))
    A(max(v[0] for v in worst.values()) < 0.03,
      "四角层模型全部序列：回滚试验式对引擎真式的可见顶点最大偏差 %.4f（链式不等价的残差；对照「传送离位」的量级 997）⇒ 试验式不会把面板传送离位" % max(
          v[0] for v in worst.values()))
    say("")
    # ================= C =================
    say("C. 审计口径复算（t=0、全顶点、「无补偿 − 补偿」；对应产品 tests/model_hole_audit.rs::corner_pivot_displacement_audit 的 skeleton.evaluate(0.0)）")
    got = {}
    for name in CORNERS:
        m = models[name]
        piv = m["pivots"]
        allsel = list(range(len(m["geos"])))
        row = []
        for order in ("wxyz", "xyzw"):
            w = CDP.pose_world(m["nodes"], m["by_id"], "prod", 0, 0, 0, 1, m["glbs"], order)
            p0 = CDP.skinned(m["geos"], m["verts"], w, allsel)
            ex = CDP.skinned_exp(m["geos"], m["verts"], w, allsel, piv)
            rest = {gi: [tuple(v) for v in m["verts"][gi]] for gi in allsel}
            row.append((ndisp(p0, ex, allsel, 1e-4), maxdisp(p0, ex, allsel), maxdisp(p0, rest, allsel), maxdisp(ex, rest, allsel)))
        got[name] = row
        say("  %-26s 全顶点 %d：按 wxyz 读（产品当时缺陷）→ 位移顶点=%d max=%.2f（无补偿对文件原位 %.2f、补偿后对文件原位 %.2f）；"
            "按 xyzw 读（现行）→ 位移顶点=%d max=%.2f（无补偿对原位 %.2f、补偿后对原位 %.2f）" % (
                name, sum(len(m["verts"][gi]) for gi in allsel), row[0][0], row[0][1], row[0][2], row[0][3], row[1][0], row[1][1], row[1][2], row[1][3]))
    A(got["TopLeftPanel-Expansion"][0][0] == 360 and abs(got["TopLeftPanel-Expansion"][0][1] - 996.52) < 0.5
      and got["TopRightPanel-Expansion"][0][0] == 172 and abs(got["TopRightPanel-Expansion"][0][1] - 2.77) < 0.1,
      "e0301 所记「TopLeftPanel-Expansion 360／996.5、TopRightPanel-Expansion 172／2.77」＝四元数按 wxyz 读时「无补偿 − 补偿」的差（逐数复现）")
    A(got["TopRightPanel"][1][0] == 0 and got["TopRightPanel-Expansion"][1][0] == 0
      and got["TopLeftPanel"][1][0] == 304 and got["TopLeftPanel-Expansion"][1][0] == 304
      and all(abs(got[n][1][1] - 997.04) < 0.1 for n in ("TopLeftPanel", "TopLeftPanel-Expansion")),
      "按 xyzw 读：TopRight 两档归零（该锚在 TopRight 纯属分量序缺陷）；TopLeft 两档仍有 304 顶点／max 997.04（另有来源，见 D）")
    say("")
    # ================= D =================
    say("D. 审计大数的来源归属（t=0、产品整轨读法、四元数按 xyzw）：枢轴远离原点且被施加了旋转的节点 ⇒ |p − R·p|；其几何集在各序列的可见性")
    for name in ("TopLeftPanel", "TopLeftPanel-Expansion"):
        m = models[name]
        piv = m["pivots"]
        src = []
        for n in m["nodes"]:
            k = n["tracks"].get("KGRT")
            if not k or n["id"] not in piv:
                continue
            v = CDP.prod_sample("KGRT", k, 0, m["glbs"])
            if v is None:
                continue
            p = piv[n["id"]]
            r3 = CDP.quat_to_mat3(CDP.to_wxyz(v, "xyzw"))
            rp = [sum(r3[c * 3 + r] * p[c] for c in range(3)) for r in range(3)]
            d = math.dist(p, rp)
            if d > 100.0:
                src.append((n["name"], n["id"], k[2][0][0], len(k[2]), tuple(round(x, 3) for x in v), tuple(round(x, 2) for x in p), d))
        say("  %s：|p − R·p|>100 的节点 %d 个：" % (name, len(src)))
        for nm, nid, t0, nk, q, p, d in src:
            say("      %-18s id=%d KGRT %d 键（首键 t=%d）t=0 读数 q(xyzw)=%s 枢轴=%s |p−R·p|=%.2f" % (nm, nid, nk, t0, q, p, d))
        allsel = list(range(len(m["geos"])))
        w = CDP.pose_world(m["nodes"], m["by_id"], "prod", 0, 0, 0, 1, m["glbs"], "xyzw")
        p0 = CDP.skinned(m["geos"], m["verts"], w, allsel)
        ex = CDP.skinned_exp(m["geos"], m["verts"], w, allsel, piv)
        rest = {gi: [tuple(v) for v in m["verts"][gi]] for gi in allsel}
        ids = {x[1] for x in src}
        geo_big = [gi for gi in allsel if ndisp({gi: p0[gi]}, {gi: ex[gi]}, [gi], 1.0)]
        ok_member = True
        for gi in geo_big:
            g = m["geos"][gi]
            mem = {x for vi in range(len(m["verts"][gi])) for x in CDP._members(g, vi)}
            ok_member = ok_member and bool(mem & ids)
            fam_vis = {}
            for sq in m["seqs"]:
                s, e = sq["start"], sq["end"]
                amax = max(alpha_at(m, gi, s, e, t) for t in sorted(set(x for x in list(range(s, e, 50)) + [e - 1] if s <= x < e)))
                key = seq_family(sq)
                fam_vis[key] = max(fam_vis.get(key, 0.0), amax)
            say("      几何集 %d（顶点 %d，成员含来源节点=%s）：无补偿对原位 max=%.2f、补偿后对原位 max=%.2f；各序列族最大 alpha=%s" % (
                gi, len(m["verts"][gi]), bool(mem & ids), maxdisp(p0, rest, [gi]), maxdisp(ex, rest, [gi]),
                " ".join("%s:%.2f" % kv for kv in fam_vis.items())))
        menu_inv = all(all(alpha_at(m, gi, m["seqs"][i]["start"], m["seqs"][i]["end"], t) <= 0
                           for i in range(len(MENU_STATES)) for t in range(m["seqs"][i]["start"], m["seqs"][i]["end"], 33))
                       for gi in geo_big)
        A(ok_member and menu_inv and all(maxdisp({gi: ex[gi]}, {gi: rest[gi]}, [gi]) < 1.0 for gi in geo_big),
          "%s：t=0 偏差>1 的 %d 个几何集的成员都含「远枢轴＋被施加旋转」节点；这些几何集在菜单态七序列全程 alpha≤0（不可见）；"
          "补偿后它们对文件原位偏差 <1 ⇒ 大数是「无补偿把绕远枢轴旋转的件转离原位」的量，不是补偿把它们传送离位" % (name, len(geo_big)))
    say("")
    # ================= E =================
    say("E. 产品现行读法 PROD（无补偿、整轨取样、四元数 xyzw）对引擎真式 ENG 的可见顶点位移（按序列族的最大值；与枢轴试验式无关）")
    summ = {}
    for name in CORNERS:
        m = models[name]
        piv = m["pivots"]
        per = {}
        for sq in m["seqs"]:
            s, e = sq["start"], sq["end"]
            fmax, fcnt = 0.0, 0
            for t in sorted(set(x for x in list(range(s, e, 500)) + [e - 1] if s <= x < e)):
                sel = visible_in(m, s, e, t)
                if not sel:
                    continue
                pe = CDP.skinned_piv(m["geos"], m["verts"], CDP.pose_world(m["nodes"], m["by_id"], "engp", t, t, s, e, m["glbs"], "xyzw", pivots=piv), sel, piv)
                pp = CDP.skinned(m["geos"], m["verts"], CDP.pose_world(m["nodes"], m["by_id"], "prod", t, t, s, e, m["glbs"], "xyzw"), sel)
                d = maxdisp(pe, pp, sel)
                if d > fmax:
                    fmax, fcnt = d, ndisp(pe, pp, sel, 1e-3)
            key = seq_family(sq)
            if fmax > per.get(key, (0.0, 0))[0]:
                per[key] = (fmax, fcnt)
        summ[name] = per
        say("  %-26s %s" % (name, "；".join("%s:max=%.2f(位移顶点 %d)" % (k, v[0], v[1]) for k, v in per.items())))
    A(all(summ[n]["菜单态七序列"][0] < 1e-6 for n in ("TopLeftPanel", "TopLeftPanel-Expansion"))
      and all(summ[n]["菜单态七序列"][0] < 1.7 for n in ("TopRightPanel", "TopRightPanel-Expansion"))
      and all(summ[n]["RealmSelection*"][0] > 900.0 for n in ("TopLeftPanel", "TopLeftPanel-Expansion")),
      "菜单态七序列（SEQS[0..6]）内现行读法对引擎真式：TopLeft 两档 0、TopRight 两档 <1.7；RealmSelection 序列内 TopLeft 两档 997"
      "（即 D 的那批几何集在那些界面态可见、现行无补偿读法把它们转离原位）")
    say("")
    say("  读法：B＝回滚试验式在角层四模型全序列对引擎真式的最大偏差；C＝产品审计口径在两种分量序下的数值；"
        "D＝审计大数的来源节点与可见性；E＝现行采样读法自身的偏差面")
    text = "\n".join(L) + "\n"
    tail = "-- 断言 %d/%d PASS\n" % (sum(asserts), len(asserts))
    print(tail, end="")
    print("summary-sha256=%s" % hashlib.sha256((text + tail).encode("utf-8")).hexdigest())
    if out_path and all(asserts):
        Path(out_path).write_text(text + tail, encoding="utf-8", newline="\n")
    return all(asserts)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
