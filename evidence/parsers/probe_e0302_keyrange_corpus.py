# probe_e0302_keyrange_corpus.py -- E-0302 增补·采样核键范围语料探针（v1，2026-11-26 菜单台账第 56 轮取证窗 T3）
#   问题：引擎帧范围构造体 FUN_6f78a090 把「seq.start<=t 且 t<=seq.end」的键计入序列（闭区间，
#   asm 级，见 e0303.md/e0302.md 第 56 轮增补节与 e0303_keyrange_extract.py）。本探针只在
#   **文件数据域**对拍闭区间 [s,e] 与半开区间 [s,e) 两种读法在菜单 8 模型 SEQS[0] 上的差别，
#   并清点层 alpha 键轨（KMTA）种群——供引擎侧规则与第 55 轮登记的三条语料约束
#   （tests/anima_seqclock_e0302.rs corpus_unresolved4_*）对合。纯文件数据算术，不是引擎求值证据。
# 读取：复用 probe_e0042_uidref.Mpq（覆盖序 War3Patch→War3xLocal→War3x→war3，首中即用）。
# 线格式（均引自在库证据，不自创）：
#   通用对象/轨模板=probe_e0295_menu_node_flags（E-0235 事实⑦）；BONE=gen 核+尾双 u32
#   （crate::model parse_bones，E-0235）；GEOA=E-0235 刀8 读体；SEQS 132B=name[80]+start+end+
#   moveSpeed+nonLooping+rarity(f32)+syncPoint+extentRadius+min/max extent；
#   MTLS/LAYS：[incl][priorityPlane][flags]→LAYS[count]→层 [incl][6×u32 域][alpha f32]
#   +子块族到 incl 耗尽——KMTA=[tag][count][lineType][globalSeqId]+帧{time,value[,inTan,outTan]}
#   （二进制读体 FUN_6f828c60：KMTA→层+0x2c 轨〔FUN_6f826dc0=与 KGAO 同读体〕、
#   KMTF→层+0xc 轨〔FUN_6f826ed0，值域 u32 纹理号〕；静态 alpha→层+0x44）。
# 确定性：无时间戳、全表按档内序；连续两次运行输出同 sha256。
# 用法: python -I probe_e0302_keyrange_corpus.py <安装根目录> <输出摘要.txt>
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")  # LF 输出：重定向产物的哈希跨机一致
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq  # noqa: E402
from probe_e0295_menu_node_flags import chunks, tag, u32, read_track, TRACK_DIM  # noqa: E402

CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
GSEQ_NONE = 0xFFFFFFFF
# 菜单 8 模型（生效档路径；与 tests/anima_seqclock_e0302.rs 语料锚同表）
MODELS = [
    ("MainMenu3d", r"UI\Glues\MainMenu\MainMenu3d\MainMenu3d.mdx"),
    ("MainMenu3D_exp", r"UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx"),
    ("TopLeftPanel", r"UI\Glues\SpriteLayers\TopLeftPanel.mdx"),
    ("TopLeftPanel-Expansion", r"UI\Glues\SpriteLayers\Expansion\TopLeftPanel-Expansion.mdx"),
    ("TopRightPanel", r"UI\Glues\SpriteLayers\TopRightPanel.mdx"),
    ("TopRightPanel-Expansion", r"UI\Glues\SpriteLayers\Expansion\TopRightPanel-Expansion.mdx"),
    ("WarCraftIIILogo", r"UI\Glues\MainMenu\WarCraftIIILogo\WarCraftIIILogo.mdx"),
    ("WarCraftIIILogo_exp", r"UI\Glues\MainMenu\WarCraftIIILogo_exp\WarCraftIIILogo_exp.mdx"),
]
CORNER = ("TopLeftPanel-Expansion", "TopRightPanel-Expansion")
GEOS_TAGS = ("VRTX", "NRMS", "PTYP", "PCNT", "PVTX", "GNDX", "MTGC", "MATS", "UVAS")


def f32s(buf, pos, n):
    return struct.unpack_from("<%df" % n, buf, pos)


def load(root, inner):
    """按覆盖序取生效档：返回 (档名, 字节)；全档缺席返回 (None, None)。"""
    for arch in CHAIN:
        data = Mpq(os.path.join(root, arch)).read(inner)
        if data is not None:
            return arch, data
    return None, None


def parse_seqs(payload):
    out = []
    for pos in range(0, len(payload) - 131, 132):
        nm = payload[pos:pos + 80].split(b"\0")[0].decode("latin-1")
        start, end, move, non_loop = struct.unpack_from("<4I", payload, pos + 80)
        out.append({"name": nm, "start": start, "end": end, "move": move, "non_loop": non_loop})
    return out


def parse_geoa(payload):
    """GEOA 读体（E-0235 刀8）：[incl][alpha f32][flags u32][color vec3][geosetId u32]+KGAC/KGAO。"""
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        incl = u32(payload, pos)
        p = pos + 4
        rec = {"alpha": f32s(payload, p, 1)[0], "flags": u32(payload, p + 4),
               "color": f32s(payload, p + 8, 3), "gid": u32(payload, p + 20), "kgao": None, "kgac": None}
        p += 24
        while p < pos + incl:
            sub = tag(u32(payload, p))
            p += 4
            if sub == "KGAO":
                lt, gq, keys, p = read_track(payload, p, 1)
                rec["kgao"] = (lt, gq, keys)
            elif sub == "KGAC":
                lt, gq, keys, p = read_track(payload, p, 3)
                rec["kgac"] = (lt, gq, keys)
            else:
                raise ValueError("GEOA 未知子块 %s" % sub)
        if p != pos + incl:
            raise ValueError("GEOA 记录未精确耗尽")
        out.append(rec)
        pos += incl
    return out


def parse_layers(payload):
    """MTLS→LAYS 逐层：基段六域+alpha、子块 tag 序、KMTA 轨（层 alpha 键轨）。"""
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        incl = u32(payload, pos)
        end = pos + incl
        pos += 4 + 8  # incl + priorityPlane + flags
        while pos + 8 <= end:
            t = tag(u32(payload, pos))
            cnt = u32(payload, pos + 4)
            pos += 8
            if t == "LAYS":
                for _ in range(cnt):
                    lincl = u32(payload, pos)
                    lay = {"filter": u32(payload, pos + 4), "shading": u32(payload, pos + 8),
                           "tex": u32(payload, pos + 12), "f24": u32(payload, pos + 16),
                           "uvset": u32(payload, pos + 20), "alpha": f32s(payload, pos + 24, 1)[0],
                           "sub": [], "kmta": None, "kmtf": None}
                    p = pos + 0x1C
                    while p + 4 <= pos + lincl:
                        st = tag(u32(payload, p))
                        lay["sub"].append(st)
                        p += 4
                        if st == "KMTF":
                            lt, gq, keys, p = read_track(payload, p, 1)  # 值域=u32 纹理号（位型承载，只用时刻）
                            lay["kmtf"] = (lt, gq, [k[0] for k in keys])
                        elif st == "KMTA":
                            lt, gq, keys, p = read_track(payload, p, 1)
                            lay["kmta"] = (lt, gq, keys)
                        else:
                            raise ValueError("LAYS 未知子块 %s" % st)
                    if p != pos + lincl:
                        raise ValueError("LAYS 层未精确耗尽")
                    out.append(lay)
                    pos += lincl
            else:
                pos += cnt
        pos = end
    return out


def parse_gen_objects(payload, bone=False):
    """通用对象节：定长头 0x60+子块族到 inclusive size 耗尽；BONE 另有尾双 u32（节体层）。"""
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        size = u32(payload, pos)
        name = payload[pos + 4:pos + 84].split(b"\0")[0].decode("latin-1")
        oid, pid, flags = struct.unpack_from("<III", payload, pos + 84)
        p = pos + 96
        tracks = {}
        pivot = None
        while p < pos + size:
            t = tag(u32(payload, p))
            if t in TRACK_DIM:
                lt, gq, keys, p = read_track(payload, p + 4, TRACK_DIM[t])
                tracks[t] = (lt, gq, keys)
            elif t == "PIVT" and pivot is None and p + 16 <= pos + size:
                pivot = f32s(payload, p + 4, 3)
                p += 16
            else:
                p += u32(payload, p + 4)
        if p != pos + size:
            raise ValueError("通用对象子块未精确耗尽 %s" % name)
        tail = None
        pos += size
        if bone:
            tail = struct.unpack_from("<2I", payload, pos)
            pos += 8
        out.append({"name": name, "id": oid, "parent": pid, "flags": flags, "tracks": tracks,
                    "pivot": pivot, "tail": tail})
    return out


def parse_geosets_bind(payload):
    """GEOS 逐 geoset 的绑定面：顶点数、GNDX（每顶点组号 u8）、MTGC、MATS、顶点 AABB。"""
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        size = u32(payload, pos)
        end = pos + size
        p = pos + 4
        g = {"nverts": 0, "gndx": [], "mtgc": [], "mats": [], "aabb": None}
        verts = None
        while p + 8 <= end:
            t = tag(u32(payload, p))
            cnt = u32(payload, p + 4)
            if t not in GEOS_TAGS:
                break
            p += 8
            if t == "VRTX":
                verts = f32s(payload, p, 3 * cnt)
                p += 12 * cnt
            elif t == "NRMS":
                p += 12 * cnt
            elif t in ("PTYP", "PCNT", "MTGC", "MATS"):
                if t == "MTGC":
                    g["mtgc"] = list(struct.unpack_from("<%dI" % cnt, payload, p))
                elif t == "MATS":
                    g["mats"] = list(struct.unpack_from("<%dI" % cnt, payload, p))
                p += 4 * cnt
            elif t == "PVTX":
                p += 2 * cnt
            elif t == "GNDX":
                g["gndx"] = list(payload[p:p + cnt])
                p += cnt
            elif t == "UVAS":
                for _ in range(cnt):
                    p += 8  # UVBS tag + count
                    p += 8 * u32(payload, p - 4)
        if verts:
            g["nverts"] = len(verts) // 3
            g["aabb"] = tuple((min(verts[c::3]), max(verts[c::3])) for c in range(3))
        out.append(g)
        pos = end
    return out


def rng(keys, s, e, closed):
    """键时刻区间筛选 → (lo, hi) 半开下标域。closed=True ⇒ [s,e]；否则 [s,e)。"""
    ts = [k[0] for k in keys]
    lo = 0
    while lo < len(ts) and ts[lo] < s:
        lo += 1
    hi = lo
    while hi < len(ts) and (ts[hi] <= e if closed else ts[hi] < e):
        hi += 1
    return lo, hi


def scalar_at(keys, s, e, time, closed, default):
    """标量轨读法值（引擎 FUN_6f789eb0/FUN_6f77a720 形；只落保持型 lineType 0——
    菜单语料 KGAO/KMTA 以 lt 0/3 为主，lt>0 的两读法插值差不在本探针范围，按帧 A 值近似并标注）：
    n=0→default；n=1→键值；n>=2→a=时刻<=time 的末键（time<t(first)→a=last）。返回 (值, n)。"""
    lo, hi = rng(keys, s, e, closed)
    n = hi - lo
    if n == 0:
        return default, 0
    if n == 1:
        return keys[lo][1][0], 1
    a = lo
    if time < keys[lo][0]:
        a = hi - 1
    else:
        for i in range(lo, hi):
            if keys[i][0] <= time:
                a = i
    return keys[a][1][0], n


def seq_names_at(seqs, t):
    return [i for i, s in enumerate(seqs) if s["start"] <= t <= s["end"]]


def main(root, out_path):
    L = []
    asserts = []

    def A(cond, msg):
        asserts.append((bool(cond), msg))
        L.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    L.append("# E-0302 增补·采样核键范围语料探针 v1（闭区间读法对拍；纯文件数据域）")
    L.append("")
    L.append("A. 目标身份（覆盖序 %s，首中即用）" % "→".join(CHAIN))
    L.append("   引擎侧规则体=FUN_6f78a090（闭区间）/FUN_6f789eb0/FUN_6f77a720/FUN_6f775c90/FUN_6f785260——asm 断言见 e0303_keyrange_extract.py")
    loaded = {}
    for name, inner in MODELS:
        arch, data = load(root, inner)
        if data is None:
            L.append("   %-24s MISSING %s" % (name, inner))
            continue
        loaded[name] = (arch, data)
        L.append("   %-24s %s!%s  %dB sha256=%s" % (name, arch, inner, len(data), hashlib.sha256(data).hexdigest()))
    L.append("")
    L.append("B. SEQS[0]")
    seqs_all = {}
    for name in loaded:
        arch, data = loaded[name]
        for t, payload in chunks(data):
            if t == "SEQS":
                seqs_all[name] = parse_seqs(payload)
        s0 = seqs_all[name][0]
        L.append("   %-24s SEQS=%d  SEQS[0]=%-12s [%d,%d) nonLooping=%d" % (
            name, len(seqs_all[name]), s0["name"], s0["start"], s0["end"], s0["non_loop"]))
    L.append("")
    L.append("C. 层 alpha 键轨（KMTA）普查 ⇒ CAnimMaterialLayer 种群")
    L.append("   （引擎 FUN_6f775c90 预计数=[层+0x30]≠0 的层数；FUN_6f785260 同门追加，记录+0x1c=层全局序号=帧字节偏移）")
    cml = {}
    for name in loaded:
        arch, data = loaded[name]
        layers = []
        for t, payload in chunks(data):
            if t == "MTLS":
                layers = parse_layers(payload)
        kmta = [l for l in layers if l["kmta"] is not None]
        cml[name] = kmta
        subs = {}
        for l in layers:
            for s in l["sub"]:
                subs[s] = subs.get(s, 0) + 1
        L.append("   %-24s 层数=%d  KMTA 层=%d  KMTF 层=%d  静态 alpha 域=%s" % (
            name, len(layers), len(kmta), sum(1 for l in layers if l["kmtf"] is not None),
            sorted(set("%.4g" % l["alpha"] for l in layers))))
        # 趟记录模式码（引擎 FUN_6f13c1b0→+0x20=shading bit0〔Unshaded〕；FUN_6f13c270→+0x24：
        # shading bit1〔SphereEnvMap〕→11，否则 层+0x24!=-1→12，否则 10）
        f2 = {}
        for l in layers:
            v = 11 if (l["shading"] & 2) else (12 if l["f24"] != GSEQ_NONE else 10)
            f2[v] = f2.get(v, 0) + 1
        L.append("      趟记录模式码：+0x20 Unshaded 层数=%d  +0x24 分布=%s  filter 域=%s  shading 域=%s" % (
            sum(1 for l in layers if l["shading"] & 1), dict(sorted(f2.items())),
            sorted(set(l["filter"] for l in layers)), sorted(set(l["shading"] for l in layers))))
    A(sum(len(cml[n]) for n in cml if n not in ("WarCraftIIILogo", "WarCraftIIILogo_exp")) == 0,
      "背景两档+角层四档：KMTA 层数=0 ⇒ CAnimMaterialLayer 计数（CAnimData+0x8c）=0，FUN_6f77c440 环体不执行")
    A(len(cml.get("WarCraftIIILogo", [])) == 1 and len(cml.get("WarCraftIIILogo_exp", [])) == 1,
      "Logo 两档：各 1 层带 KMTA")
    for name in ("WarCraftIIILogo", "WarCraftIIILogo_exp"):
        for l in cml.get(name, []):
            lt, gq, keys = l["kmta"]
            seqs = seqs_all[name]
            lo, hi = rng(keys, seqs[0]["start"], seqs[0]["end"], True)
            lo2, hi2 = rng(keys, seqs[0]["start"], seqs[0]["end"], False)
            L.append("      %s KMTA lt=%d gseq=%d keys=%s" % (
                name, lt, gq, " ".join("%d:%g" % (k[0], k[1][0]) for k in keys)))
            L.append("         SEQS=%s" % "; ".join("%d=%s[%d,%d)" % (i, s["name"], s["start"], s["end"]) for i, s in enumerate(seqs)))
            L.append("         SEQS[0] 闭区间键=%s (n=%d)  半开 n=%d" % (
                " ".join("%d:%g" % (k[0], k[1][0]) for k in keys[lo:hi]) or "—", hi - lo, hi2 - lo2))
    L.append("")
    L.append("D. KGAO 在 SEQS[0]：闭/半开读法差别（读法值：n=0→闭=1.0〔引擎 KGAO 路缺省，FUN_6f77b710〕/半开=GEOA 静态 alpha〔现行产品承载〕）")
    for name in loaded:
        arch, data = loaded[name]
        geoas, geos = [], []
        for t, payload in chunks(data):
            if t == "GEOA":
                geoas = parse_geoa(payload)
            elif t == "GEOS":
                geos = parse_geosets_bind(payload)
        s0 = seqs_all[name][0]
        st, en = s0["start"], s0["end"]
        t_end = en if s0["non_loop"] else max(en - 1, st)
        diff = [g for g in geoas if g["kgao"] and rng(g["kgao"][2], st, en, True) != rng(g["kgao"][2], st, en, False)]

        def vis(closed, time):
            out = []
            for gi in range(len(geos)):
                g = next((x for x in geoas if x["gid"] == gi), None)
                if g is None or g["kgao"] is None:
                    out.append(gi)
                    continue
                v = scalar_at(g["kgao"][2], st, en, time, closed, 1.0 if closed else g["alpha"])[0]
                if v > 0:
                    out.append(gi)
            return out
        n_nogeo = sum(1 for gi in range(len(geos)) if not any(x["gid"] == gi for x in geoas))
        vc0, vh0, vce, vhe = vis(True, st), vis(False, st), vis(True, t_end), vis(False, t_end)
        d_first = [g for g in diff if scalar_at(g["kgao"][2], st, en, st, True, 1.0)[0] != scalar_at(g["kgao"][2], st, en, st, False, g["alpha"])[0]]
        d_end = [g for g in diff if scalar_at(g["kgao"][2], st, en, t_end, True, 1.0)[0] != scalar_at(g["kgao"][2], st, en, t_end, False, g["alpha"])[0]]
        L.append("   %-24s GEOS=%d GEOA=%d（无 GEOA 记录件=%d）  闭≠半开记录=%d  首帧取值不同=%d  尾帧取值不同=%d" % (
            name, len(geos), len(geoas), n_nogeo, len(diff), len(d_first), len(d_end)))
        L.append("      可见件数 首帧：闭=%d 半开=%d ‖ 尾帧(t=%d)：闭=%d 半开=%d" % (len(vc0), len(vh0), t_end, len(vce), len(vhe)))
        L.append("      首帧可见集 闭=%s" % vc0)
        if vh0 != vc0:
            L.append("      首帧可见集 半开=%s" % vh0)
        if name in CORNER:
            for g in geoas:
                if not g["kgao"] or g not in diff:
                    continue
                keys = g["kgao"][2]
                lo, hi = rng(keys, st, en, True)
                s0v, n = scalar_at(keys, st, en, st, True, 1.0)
                s0h, nh = scalar_at(keys, st, en, st, False, g["alpha"])
                sev, _ = scalar_at(keys, st, en, t_end, True, 1.0)
                seh, _ = scalar_at(keys, st, en, t_end, False, g["alpha"])
                L.append("      gs[%2d] staticAlpha=%g KGAO lt=%d gseq=%d 全轨键数=%d  闭域键=%s  首帧 闭=%g(n=%d) 半开=%g(n=%d)  尾帧 闭=%g 半开=%g" % (
                    g["gid"], g["alpha"], g["kgao"][0], g["kgao"][1], len(keys),
                    " ".join("%d:%g" % (k[0], k[1][0]) for k in keys[lo:hi]) or "—", s0v, n, s0h, nh, sev, seh))
    L.append("")
    L.append("D2. KGAO 端点键全表：键时刻恰等于某序列 end 的非全局 KGAO 键（闭区间把它计入『结束于该时刻的序列』）")
    for name in loaded:
        geoas = []
        for t, payload in chunks(loaded[name][1]):
            if t == "GEOA":
                geoas = parse_geoa(payload) or []
        seqs = seqs_all[name]
        ends = {}
        for i, s in enumerate(seqs):
            ends.setdefault(s["end"], []).append(i)
        rows = []
        for g in geoas:
            if not g["kgao"] or g["kgao"][1] != GSEQ_NONE:
                continue
            for (kt, kv) in g["kgao"][2]:
                if kt in ends:
                    for si in ends[kt]:
                        s = seqs[si]
                        lo, hi = rng(g["kgao"][2], s["start"], s["end"], True)
                        nh = hi - lo - rng(g["kgao"][2], s["start"], s["end"], False)[1] + rng(g["kgao"][2], s["start"], s["end"], False)[0]
                        rows.append("gs[%d] t=%d『%s[%d,%d)』键值=%g 闭 n=%d 半开 n=%d%s" % (
                            g["gid"], kt, s["name"], s["start"], s["end"], kv[0], hi - lo, nh,
                            "（半开无键→闭单键）" if (nh == 0 and hi - lo == 1) else ""))
        menu0 = [r for r in rows if ("[%d,%d)" % (seqs_all[name][0]["start"], seqs_all[name][0]["end"])) in r]
        L.append("   %-24s 端点键 KGAO 记录=%d（其中属 SEQS[0]=%d）" % (name, len(rows), len(menu0)))
        for r in rows[:40]:
            L.append("      %s" % r)
        if len(rows) > 40:
            L.append("      …（余 %d 条略）" % (len(rows) - 40))
        A(not menu0, "%s：SEQS[0] 内无 KGAO 端点键（菜单态 KGAO 闭/半开同值）" % name)
    L.append("")
    L.append("E. 节点轨（BONE+HELP，非全局）在 SEQS[0] 闭区间内 (无键, 有键)——对第 55 轮 corpus_unresolved4 计数")
    nodes_all = {}
    for name in loaded:
        arch, data = loaded[name]
        nodes = []
        for t, payload in chunks(data):
            if t == "BONE":
                nodes.extend(parse_gen_objects(payload, bone=True))
            elif t == "HELP":
                nodes.extend(parse_gen_objects(payload))
        nodes_all[name] = nodes
        s0 = seqs_all[name][0]
        row = {}
        for kind in ("KGTR", "KGRT", "KGSC"):
            emp = ins = 0
            for n in nodes:
                k = n["tracks"].get(kind)
                if not k or k[1] != GSEQ_NONE:
                    continue
                lo, hi = rng(k[2], s0["start"], s0["end"], True)
                if hi > lo:
                    ins += 1
                else:
                    emp += 1
            row[kind] = (emp, ins)
        piv = [n["pivot"] for n in nodes if n["pivot"]]
        L.append("   %-24s 节点=%d  KGTR(无,有)=%s  KGRT=%s  KGSC=%s  非零 PIVT=%d/%d" % (
            name, len(nodes), row["KGTR"], row["KGRT"], row["KGSC"],
            sum(1 for p in piv if any(abs(c) > 1e-6 for c in p)), len(piv)))
        if name == "TopLeftPanel-Expansion":
            A(row["KGTR"] == (15, 7) and row["KGRT"] == (66, 4), "TopLeft-Expansion Death 闭区间：KGTR (15,7) KGRT (66,4)（第 55 轮锚同值）")
        if name == "TopRightPanel-Expansion":
            A(row["KGTR"] == (10, 7) and row["KGRT"] == (51, 0), "TopRight-Expansion Death 闭区间：KGTR (10,7) KGRT (51,0)（第 55 轮锚同值）")
        if name == "MainMenu3D_exp":
            s0 = seqs_all[name][0]
            for kind, exp in (("KGTR", 103), ("KGRT", 157), ("KGSC", 6)):
                tr = [n["tracks"][kind] for n in nodes if kind in n["tracks"]]
                nonempty = sum(1 for k in tr if rng(k[2], s0["start"], s0["end"], True)[1] > rng(k[2], s0["start"], s0["end"], True)[0])
                A(len(tr) == exp and nonempty == exp, "_exp Stand 闭区间 %s 轨=%d 全非空（约束三）" % (kind, exp))
                endk = 0
                same = True
                for k in tr:
                    ts = [f[0] for f in k[2]]
                    if s0["end"] in ts:
                        i = ts.index(s0["end"])
                        if i > 0:
                            endk += 1
                            a, b = k[2][i - 1][1], k[2][i][1]
                            same = same and all(abs(x - y) < 1e-6 for x, y in zip(a, b))
                L.append("      _exp %s：Stand 端点键(33333)为尾键且前有内键的轨=%d 值同前一内键=%s" % (kind, endk, same))
                A(same, "_exp Stand %s 端点键值同前一内键（约束三）" % kind)
    L.append("")
    L.append("F. 端点键（t==SEQS[0].end）：闭≠半开的非全局轨数 / 其中『半开无键→闭有键』数（节点轨三族+KGAO+KMTA）")
    for name in loaded:
        s0 = seqs_all[name][0]
        st, en = s0["start"], s0["end"]
        parts = []
        for kind in ("KGTR", "KGRT", "KGSC"):
            tot = only = 0
            for n in nodes_all[name]:
                k = n["tracks"].get(kind)
                if not k or k[1] != GSEQ_NONE:
                    continue
                c, h = rng(k[2], st, en, True), rng(k[2], st, en, False)
                if c != h:
                    tot += 1
                    if h[1] == h[0] and c[1] > c[0]:
                        only += 1
            parts.append("%s=%d/%d" % (kind, tot, only))
        geoas = []
        for t, payload in chunks(loaded[name][1]):
            if t == "GEOA":
                geoas = parse_geoa(payload) or []
        tot = only = 0
        for g in geoas:
            if not g["kgao"] or g["kgao"][1] != GSEQ_NONE:
                continue
            c, h = rng(g["kgao"][2], st, en, True), rng(g["kgao"][2], st, en, False)
            if c != h:
                tot += 1
                if h[1] == h[0] and c[1] > c[0]:
                    only += 1
        parts.append("KGAO=%d/%d" % (tot, only))
        tot = only = 0
        for l in cml[name]:
            c, h = rng(l["kmta"][2], st, en, True), rng(l["kmta"][2], st, en, False)
            if c != h:
                tot += 1
                if h[1] == h[0] and c[1] > c[0]:
                    only += 1
        parts.append("KMTA=%d/%d" % (tot, only))
        L.append("   %-24s %s" % (name, "  ".join(parts)))
    L.append("")
    L.append("G. 角层 Death 态（闭区间 KGAO 读法）可见件**直接绑定骨**的 Death 内键况（文件域清单；祖先链与 FK 见 probe_e0302_corner_death_pose.py）")
    for name in CORNER:
        if name not in loaded:
            continue
        arch, data = loaded[name]
        geoas, geos = [], []
        for t, payload in chunks(data):
            if t == "GEOA":
                geoas = parse_geoa(payload)
            elif t == "GEOS":
                geos = parse_geosets_bind(payload)
        nodes = nodes_all[name]
        seqs = seqs_all[name]
        s0 = seqs[0]
        by_id = {n["id"]: n for n in nodes}
        L.append("   %s：Death [%d,%d] nonLooping=%d" % (name, s0["start"], s0["end"], s0["non_loop"]))
        for gi, g in enumerate(geos):
            rec = next((x for x in geoas if x["gid"] == gi), None)
            if rec is not None and rec["kgao"] is not None and scalar_at(rec["kgao"][2], s0["start"], s0["end"], s0["start"], True, 1.0)[0] <= 0:
                continue  # Death 态不可见件
            used = sorted(set(g["gndx"])) if g["gndx"] else []
            chain_ids = []
            off = 0
            offs = []
            for c in g["mtgc"]:
                offs.append(off)
                off += c
            for u in used:
                if u < len(offs):
                    chain_ids.extend(g["mats"][offs[u]:offs[u] + g["mtgc"][u]])
            names = []
            for nid in sorted(set(chain_ids)):
                n = by_id.get(nid)
                names.append("%s" % n["name"] if n else "#%d" % nid)
            L.append("      gs[%2d] %s 顶点=%d AABB=x[%g,%g] y[%g,%g] z[%g,%g] 组数=%d 用组=%s 骨=%s" % (
                gi, "无 GEOA" if rec is None else "KGAO 闭读法>0", g["nverts"],
                g["aabb"][0][0], g["aabb"][0][1], g["aabb"][1][0], g["aabb"][1][1], g["aabb"][2][0], g["aabb"][2][1],
                len(g["mtgc"]), used, names))
            for nid in sorted(set(chain_ids)):
                n = by_id.get(nid)
                if n is None:
                    continue
                for kind in ("KGTR", "KGRT"):
                    k = n["tracks"].get(kind)
                    if not k:
                        continue
                    if k[1] != GSEQ_NONE:
                        L.append("            %s %s 全局轨 gseq=%d" % (n["name"], kind, k[1]))
                        continue
                    lo, hi = rng(k[2], s0["start"], s0["end"], True)
                    if hi > lo:
                        L.append("            %s %s Death 内有键 n=%d lt=%d 键=%s" % (
                            n["name"], kind, hi - lo, k[0], " ".join("%d:(%s)" % (
                                k[2][i][0], ",".join("%.3f" % v for v in k[2][i][1])) for i in range(lo, hi))))
                    else:
                        k0 = k[2][0]
                        seqi = seq_names_at(seqs, k0[0])
                        L.append("            %s %s Death 内无键 lt=%d 首键=%d%s=(%s) 末键=%d" % (
                            n["name"], kind, k[0], k0[0],
                            ("『%s』" % seqs[seqi[0]]["name"]) if seqi else "",
                            ",".join("%.3f" % v for v in k0[1]), k[2][-1][0]))
    L.append("")
    text = "\n".join(L) + "\n"
    ok = all(v for v, _ in asserts)
    text += "-- 断言 %d/%d PASS\n" % (sum(1 for v, _ in asserts if v), len(asserts))
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    sys.stdout.write(text)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
