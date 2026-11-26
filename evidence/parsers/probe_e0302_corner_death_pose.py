# probe_e0302_corner_death_pose.py -- E-0302 增补·菜单模型姿态两读法对拍（v1，2026-11-26/27 菜单台账第 56 轮取证窗 T3）
#   问题一：引擎采样核对「序列区间内无键」的节点轨=不施加（位移取缺省 0、旋转/缩放不施加
#   ⇒ 绑定姿态）；现行产品 `render::anima::sample_track` 是整轨前向定位＋首键保持（区间外键漏进
#   当前序列）。本探针在**文件数据域**做正向运动学，对拍三种姿态下顶点世界位置：
#     BIND = 全轨不施加（文件顶点原位）
#     ENG  = 引擎规则（FUN_6f789eb0/FUN_6f77aad0/FUN_6f77ae30：闭区间键域；n=0 不施加；
#            帧 b 在末键回绕首键；首键前 a=末键、帧内分=(time−t(first))/回绕跨度；全局轨走独立累加钟）
#     PROD = 产品现行读法（整轨 sample_track：t<=首键→首键值、t>=末键→末键值；全局轨 t=区间时刻 mod 时长）
#   问题二：四元数分量序——产品 `quat_to_mat3` 按 wxyz 读文件四元（E-0235 落码注记「wxyz 承载，
#   xyzw 布局未证」）；语料恒等键只以 (0,0,0,1) 出现、引擎旋转缺省常量 0x6f95fec0=(0,0,0,1)
#   （FUN_6f77ae30）⇒ 实部在末。本探针对 ENG 姿态分别按 wxyz/xyzw 读四元，给出序敏感性读数。
#   问题三：全局序列钟——引擎 FUN_6f77b8a0（FUN_6f77a1e0 每帧在旗标 0x80 下调）对每条全局序列做
#   time_g=(time_g+delta) mod dur（独立累加钟）；产品取「区间起点＋帧内时间」mod dur（序列回绕即跳）。
#   FK 模型=产品 `Skeleton::evaluate` 同构（节点局部=T·R·S；世界=父世界×局部；组调色板=组员
#   世界矩阵逐分量等权平均〔E-0276 事实④〕；无 PIVT 补偿=产品菜单路径 model3d::animate 现行）。
#   纯文件数据算术，不是引擎求值证据；引擎规则体的 asm 断言见 e0303_keyrange_extract.py。
# 读取/线格式：同 probe_e0302_keyrange_corpus（importlib 同目录加载）。
# 确定性：无时间戳；连续两次运行输出同 sha256。
# 用法: python -I probe_e0302_corner_death_pose.py <安装根目录> <输出摘要.txt>
import importlib.util
import math
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
_spec = importlib.util.spec_from_file_location("kc", Path(__file__).resolve().parent / "probe_e0302_keyrange_corpus.py")
K = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(K)

GSEQ_NONE = K.GSEQ_NONE
# 文件序下的恒等四元（按分量序假设）
IDENT_FILE = {"wxyz": (1.0, 0.0, 0.0, 0.0), "xyzw": (0.0, 0.0, 0.0, 1.0)}
FLOOR_TL, FLOOR_TR = 0.15, 1.0  # 第 55 轮 corpus_unresolved4_default_reading_displaces_visible_parts 下界
REG_TL, REG_TR = 0.22254, 1.66627  # 同测登记的实测 max（e0302.md 消费注记）


def read_track_t(buf, pos, nval):
    """轨模板带切线版（E-0235 事实⑦同模板）：帧 {time, dim×f32 值[, dim×f32 inTan, dim×f32 outTan]}。
    基座 probe_e0295_menu_node_flags.read_track 只回 (time, value)——切线是基表求值操作数，故本地重读。"""
    count, line_type, gseq = struct.unpack_from("<III", buf, pos)
    p = pos + 12
    keys = []
    for _ in range(count):
        t = K.u32(buf, p)
        val = tuple(struct.unpack_from("<%df" % nval, buf, p + 4))
        tang = None
        if line_type > 1:
            tang = tuple(struct.unpack_from("<%df" % (2 * nval), buf, p + 4 + 4 * nval))
        keys.append((t, val, tang))
        p += 4 + 4 * nval * (3 if line_type > 1 else 1)
    return line_type, gseq, keys, p


def parse_gen_t(payload, bone=False):
    """通用对象节（带切线轨）：定长头 0x60+子块族到 inclusive size 耗尽；BONE 尾双 u32。"""
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        size = K.u32(payload, pos)
        name = payload[pos + 4:pos + 84].split(b"\0")[0].decode("latin-1")
        oid, pid, flags = struct.unpack_from("<III", payload, pos + 84)
        p = pos + 96
        tracks = {}
        while p < pos + size:
            t = K.tag(K.u32(payload, p))
            if t in K.TRACK_DIM:
                lt, gq, keys, p = read_track_t(payload, p + 4, K.TRACK_DIM[t])
                tracks[t] = (lt, gq, keys)
            else:
                p += K.u32(payload, p + 4)
        if p != pos + size:
            raise ValueError("通用对象子块未精确耗尽 %s" % name)
        pos += size
        if bone:
            pos += 8
        out.append({"name": name, "id": oid, "parent": pid, "flags": flags, "tracks": tracks})
    return out


def parse_vertices(payload):
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        size = K.u32(payload, pos)
        end = pos + size
        p = pos + 4
        verts = None
        while p + 8 <= end:
            t = K.tag(K.u32(payload, p))
            cnt = K.u32(payload, p + 4)
            if t not in K.GEOS_TAGS:
                break
            p += 8
            if t == "VRTX":
                verts = list(struct.iter_unpack("<3f", payload[p:p + 12 * cnt]))
                p += 12 * cnt
            elif t == "NRMS":
                p += 12 * cnt
            elif t in ("PTYP", "PCNT", "MTGC", "MATS"):
                p += 4 * cnt
            elif t == "PVTX":
                p += 2 * cnt
            elif t == "GNDX":
                p += cnt
            elif t == "UVAS":
                for _ in range(cnt):
                    p += 8
                    p += 8 * K.u32(payload, p - 4)
        out.append(verts or [])
        pos = end
    return out


def mat_identity():
    return [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]  # 列主序 4×4


def mat_mul(a, b):
    return [sum(a[k * 4 + r] * b[c * 4 + k] for k in range(4)) for c in range(4) for r in range(4)]


def mat_apply(m, v):
    return tuple(m[12 + r] + sum(m[c * 4 + r] * v[c] for c in range(3)) for r in range(3))


def quat_to_mat3(q):
    """产品 quat_to_mat3 同式：入参=wxyz。"""
    x, y, z, w = q[1], q[2], q[3], q[0]
    return [
        1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w),
        2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w),
        2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y),
    ]


def to_wxyz(q, order):
    return tuple(q) if order == "wxyz" else (q[3], q[0], q[1], q[2])


def quat_slerp(a, b, f):
    dot = sum(x * y for x, y in zip(a, b))
    if dot < 0.9:
        d, sign = (-dot, -1.0) if dot < 0.0 else (dot, 1.0)
        sin_o = math.sqrt(abs(1.0 - d * d))
        if abs(sin_o) < 4.7683716e-07:
            return tuple(a)
        omega = math.atan2(sin_o, d)
        sa = math.sin((1.0 - f) * omega) / sin_o
        sb = math.sin(f * omega) / sin_o * sign
        return tuple(x * sa + y * sb for x, y in zip(a, b))
    out = [x * (1.0 - f) + y * f for x, y in zip(a, b)]
    n = math.sqrt(sum(x * x for x in out)) or 1.0
    return tuple(x / n for x in out)


def quat_eval(lt, a, b, f):
    """E-0235 ao 事实㉖：1=slerp/2=squad/0=帧 A/3 及以上=空桩（None=不写）。"""
    if lt == 0:
        return tuple(a[1])
    if lt == 1:
        return quat_slerp(a[1], b[1], f)
    if lt == 2:
        ab = quat_slerp(a[1], b[1], f)
        return quat_slerp(ab, ab, 2.0 * f * (1.0 - f))
    return None


def basis(lt, u):
    if lt == 2:  # Hermite（E-0276 事实① 基表 @0x6fb6a8b0）
        return (2 * u ** 3 - 3 * u ** 2 + 1, u ** 3 - 2 * u ** 2 + u, u ** 3 - u ** 2, -2 * u ** 3 + 3 * u ** 2)
    if lt == 3:  # Bezier（@0x6fb6a8f0）
        return ((1 - u) ** 3, 3 * u * (1 - u) ** 2, 3 * u ** 2 * (1 - u), u ** 3)
    return None


def eval_pair(lt, a, b, f):
    """产品 eval_pair 同形（E-0276 事实①）：0=帧 A 值；1=线性；2/3=基表（a.value·φ0+a.outTan·φ1+b.inTan·φ2+b.value·φ3）；
    >3=不写（None）。"""
    av, bv = a[1], b[1]
    if lt > 3:
        return None
    if lt == 0:
        return tuple(av)
    if lt == 1:
        return tuple(x * (1.0 - f) + y * f for x, y in zip(av, bv))
    at, bt = a[2], b[2]
    p0, p1, p2, p3 = basis(lt, f)
    return tuple(av[i] * p0 + at[len(av) + i] * p1 + bt[i] * p2 + bv[i] * p3 for i in range(len(av)))


def pair_eval(kind, lt, ka, kb, f):
    return quat_eval(lt, ka, kb, f) if kind == "KGRT" else eval_pair(lt, ka, kb, f)


def prod_sample(kind, track, tseq, glbs):
    """产品现行：全局轨 t_track=tseq mod GLBS[gseq]（.max(1)）；整轨 sample_track（首键前保持首键、
    末键后保持末键）。返回 None=该 kind 不写（空桩）。"""
    lt, gq, keys = track
    t = tseq if gq == GSEQ_NONE else tseq % max(glbs[gq], 1)
    if len(keys) == 1 or t <= keys[0][0]:
        return tuple(keys[0][1])
    if t >= keys[-1][0]:
        return tuple(keys[-1][1])
    for i in range(len(keys) - 1):
        a, b = keys[i], keys[i + 1]
        if a[0] <= t <= b[0]:
            f = (t - a[0]) / (b[0] - a[0]) if b[0] > a[0] else 0.0
            return pair_eval(kind, lt, a, b, f)
    return tuple(keys[-1][1])


def scan_le(keys, time, lo=0, hi=None):
    """全扫：域内时刻<=time 的末键下标（无则 lo）。"""
    hi = len(keys) if hi is None else hi
    a = lo
    for i in range(lo, hi):
        if keys[i][0] <= time:
            a = i
    return a


def eng_sample(kind, track, s, e, tseq, gtime, glbs, default):
    """引擎规则。返回 (值或 None=不写, 是否施加)。
    非全局：闭区间键域；n=0→不施加；n=1→键值；n>=2→a=时刻<=time 的末键，time<t(first)→a=末键且
      帧内分=(time−t(first))/回绕跨度（aad0/ae30 重扫后帧 A 指针仍为首键）；b=a+1，a=末键时回绕首键
      （FUN_6f77b2a0）；跨度负则 +区间长。
    全局：time_g=gtime mod dur（FUN_6f77b8a0 独立累加钟）；a=前向扫描（FUN_6f77b1e0；time_g<t(first)→0）；
      a==首且 t(first)>time_g→a=时刻<=dur 的末键；b=a+1，a=末键时回绕 0；跨度负则 +dur。"""
    lt, gq, keys = track
    n_all = len(keys)
    if gq != GSEQ_NONE:
        dur = glbs[gq] if gq < len(glbs) else 0
        tg = gtime % dur if dur else 0
        if n_all == 0:
            return (tuple(default), False)
        if n_all == 1:
            return (tuple(keys[0][1]), True)
        a = scan_le(keys, tg)
        if a == 0 and keys[0][0] > tg:
            a = scan_le(keys, dur)
        out2 = tg - keys[a][0]
        b = 0 if a == n_all - 1 else a + 1
        span = keys[b][0] - keys[a][0]
        if span < 0:
            span += dur
    else:
        lo, hi = K.rng(keys, s, e, True)
        n = hi - lo
        if n == 0:
            return (tuple(default), False)
        if n == 1:
            return (tuple(keys[lo][1]), True)
        a = scan_le(keys, tseq, lo, hi)
        rescanned = False
        if a == lo and keys[lo][0] > tseq:
            a = scan_le(keys, e, lo, hi)
            rescanned = True
        out2 = tseq - (keys[lo][0] if rescanned else keys[a][0])
        b = lo if a == hi - 1 else a + 1
        span = keys[b][0] - keys[a][0]
        if span < 0:
            span += (e - s)
    lt_eff = lt if span != 0 else 0
    u = (out2 / span) if span != 0 else 0.0
    return (pair_eval(kind, lt_eff, keys[a], keys[b], u), True)


def node_trs(n, mode, tseq, gtime, s, e, glbs, order, local_diff):
    tr, rot, sc = (0.0, 0.0, 0.0), IDENT_FILE[order], (1.0, 1.0, 1.0)
    for kind, dflt in (("KGTR", (0.0, 0.0, 0.0)), ("KGRT", IDENT_FILE[order]), ("KGSC", (1.0, 1.0, 1.0))):
        k = n["tracks"].get(kind)
        if not k:
            continue
        pe = eng_sample(kind, k, s, e, tseq, gtime, glbs, dflt)
        ve = pe[0] if pe[1] else dflt
        ve = ve if ve is not None else dflt
        if mode == "eng":
            v = ve
        else:
            v = prod_sample(kind, k, tseq, glbs)
            v = v if v is not None else dflt
        if local_diff is not None and tuple(v) != tuple(ve):
            local_diff.append((n["name"], kind, k[0], k[1], k[2][0][0], tuple(k[2][0][1])))
        if kind == "KGTR":
            tr = v
        elif kind == "KGRT":
            rot = v
        else:
            sc = v
    return tr, rot, sc


def pose_world(nodes, by_id, mode, tseq, gtime, s, e, glbs, order="wxyz", diff=None):
    """全节点世界矩阵。mode='bind'|'eng'|'prod'。"""
    world = {}

    def world_of(nid, guard):
        if nid in world:
            return world[nid]
        n = by_id[nid]
        if mode == "bind":
            tr, rot, sc = (0.0, 0.0, 0.0), IDENT_FILE[order], (1.0, 1.0, 1.0)
        else:
            tr, rot, sc = node_trs(n, mode, tseq, gtime, s, e, glbs, order, diff)
        m = mat_identity()
        r3 = quat_to_mat3(to_wxyz(rot, order))
        for c in range(3):
            for r in range(3):
                m[c * 4 + r] = r3[c * 3 + r] * sc[c]
        m[12], m[13], m[14] = tr
        pid = n["parent"]
        if pid in by_id and pid not in guard and pid != nid:
            m = mat_mul(world_of(pid, guard | {nid}), m)
        world[nid] = m
        return m
    for n in nodes:
        world_of(n["id"], set())
    return world


def skinned(geos, verts, world, sel):
    pts = {}
    for gi in sel:
        g = geos[gi]
        offs, off = [], 0
        for c in g["mtgc"]:
            offs.append(off)
            off += c
        out = []
        for vi, v in enumerate(verts[gi]):
            grp = g["gndx"][vi] if vi < len(g["gndx"]) else 0
            members = g["mats"][offs[grp]:offs[grp] + g["mtgc"][grp]] if grp < len(offs) else []
            ms = [world[m] for m in members if m in world]
            if not ms:
                out.append(tuple(v))
                continue
            pal = [sum(mm[k] for mm in ms) / len(ms) for k in range(16)]
            out.append(mat_apply(pal, v))
        pts[gi] = out
    return pts


def aabb(pts):
    return tuple((min(p[c] for p in pts), max(p[c] for p in pts)) for c in range(3))


def maxdisp(pa, pb, sel):
    return max((math.dist(a, b) for gi in sel for a, b in zip(pa[gi], pb[gi])), default=0.0)


def load_model(root, name):
    arch, data = K.load(root, dict(K.MODELS)[name])
    m = {"arch": arch, "sha": K.hashlib.sha256(data).hexdigest(), "size": len(data), "geoas": [], "geos": [],
         "verts": [], "seqs": [], "nodes": [], "glbs": []}
    for t, payload in K.chunks(data):
        if t == "GEOA":
            m["geoas"] = K.parse_geoa(payload)
        elif t == "GEOS":
            m["geos"] = K.parse_geosets_bind(payload)
            m["verts"] = parse_vertices(payload)
        elif t == "SEQS":
            m["seqs"] = K.parse_seqs(payload)
        elif t == "GLBS":
            m["glbs"] = list(struct.unpack_from("<%dI" % (len(payload) // 4), payload, 0))
        elif t == "BONE":
            m["nodes"].extend(parse_gen_t(payload, bone=True))
        elif t == "HELP":
            m["nodes"].extend(parse_gen_t(payload))
    m["by_id"] = {n["id"]: n for n in m["nodes"]}
    return m


def visible_at(m, time):
    s0 = m["seqs"][0]
    out = []
    for gi in range(len(m["geos"])):
        rec = next((x for x in m["geoas"] if x["gid"] == gi), None)
        if rec is None or rec["kgao"] is None or K.scalar_at(rec["kgao"][2], s0["start"], s0["end"], time, True, 1.0)[0] > 0:
            out.append(gi)
    return out


def track_census(m):
    """BONE+HELP 节点轨：{kind: (全局轨数, 非全局轨数)}；KGRT 键分量序统计。"""
    row = {}
    q = {"keys": 0, "id_last": 0, "id_first": 0, "big_last": 0, "big_first": 0}
    for n in m["nodes"]:
        for kind in ("KGTR", "KGRT", "KGSC"):
            k = n["tracks"].get(kind)
            if not k:
                continue
            g, ng = row.get(kind, (0, 0))
            row[kind] = (g + (1 if k[1] != GSEQ_NONE else 0), ng + (1 if k[1] == GSEQ_NONE else 0))
            if kind == "KGRT":
                for (_, vals, _) in k[2]:
                    q["keys"] += 1
                    q["id_last"] += int(all(abs(x) < 1e-5 for x in vals[:3]) and abs(abs(vals[3]) - 1) < 1e-5)
                    q["id_first"] += int(abs(abs(vals[0]) - 1) < 1e-5 and all(abs(x) < 1e-5 for x in vals[1:]))
                    q["big_last"] += int(abs(vals[3]) >= max(abs(x) for x in vals[:3]))
                    q["big_first"] += int(abs(vals[0]) >= max(abs(x) for x in vals[1:]))
    return row, q


def main(root, out_path):
    L = []
    asserts = []

    def A(cond, msg):
        asserts.append((bool(cond), msg))
        L.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    L.append("# E-0302 增补·菜单模型姿态两读法对拍 v1（文件数据域 FK；BIND/ENG/PROD 三姿态＋四元数序＋全局钟）")
    L.append("")
    L.append("A. 目标身份（覆盖序 %s）与节点轨普查（BONE+HELP）" % "→".join(K.CHAIN))
    models = {}
    for name in K.MODELS:
        nm = name[0]
        models[nm] = load_model(root, nm)
        m = models[nm]
        s0 = m["seqs"][0]
        row, q = track_census(m)
        L.append("   %-24s %s  %dB sha256=%s" % (nm, m["arch"], m["size"], m["sha"]))
        L.append("      SEQS=%d SEQS[0]=%s[%d,%d) nonLooping=%d  GLBS=%d  节点=%d GEOS=%d" % (
            len(m["seqs"]), s0["name"], s0["start"], s0["end"], s0["non_loop"], len(m["glbs"]), len(m["nodes"]), len(m["geos"])))
        L.append("      节点轨(全局,非全局): KGTR=%s KGRT=%s KGSC=%s" % (row.get("KGTR", (0, 0)), row.get("KGRT", (0, 0)), row.get("KGSC", (0, 0))))
        L.append("      KGRT 键=%d  恒等形(0,0,0,1)=%d  恒等形(1,0,0,0)=%d  |q[3]|>=max=%d  |q[0]|>=max=%d" % (
            q["keys"], q["id_last"], q["id_first"], q["big_last"], q["big_first"]))
        A(q["id_first"] == 0 and (q["keys"] == 0 or q["id_last"] > 0), "%s：KGRT 恒等键只以 (0,0,0,1) 出现（实部在末）" % nm)
    L.append("")
    L.append("B. 角层 Death 态可见件（闭区间 KGAO 读法）三姿态世界 AABB（x,y）与顶点位移（四元数按 wxyz=产品假设；两读法差异面=C 节泄漏轨）")
    leak_all = {}
    for nm in K.CORNER:
        m = models[nm]
        s0 = m["seqs"][0]
        st, en = s0["start"], s0["end"]
        vis = visible_at(m, st)
        kgrt_keyed = [n["name"] for n in m["nodes"] if "KGRT" in n["tracks"] and n["tracks"]["KGRT"][1] == GSEQ_NONE
                      and K.rng(n["tracks"]["KGRT"][2], st, en, True)[1] > K.rng(n["tracks"]["KGRT"][2], st, en, True)[0]]
        L.append("   %s：可见件=%s；Death 内有键 KGRT=%d 条%s" % (nm, vis, len(kgrt_keyed), ("（%s）" % kgrt_keyed) if kgrt_keyed else ""))
        for t_abs, label in ((st, "首帧 t=%d" % st), (en, "尾帧 t=%d" % en)):
            diff = []
            sel = visible_at(m, t_abs)
            pb = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "bind", t_abs, t_abs, st, en, m["glbs"]), sel)
            pe = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "eng", t_abs, t_abs, st, en, m["glbs"]), sel)
            pp = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "prod", t_abs, t_abs, st, en, m["glbs"], diff=diff), sel)
            d_ep, d_eb = maxdisp(pe, pp, sel), maxdisp(pe, pb, sel)
            L.append("      %s：可见件顶点位移 max |ENG−PROD|=%.5f  |ENG−BIND|=%.5f  |PROD−BIND|=%.5f" % (label, d_ep, d_eb, maxdisp(pp, pb, sel)))
            for gi in sel:
                ae, ap = aabb(pe[gi]), aabb(pp[gi])
                L.append("         gs[%2d] ENG x[%7.4f,%7.4f] y[%7.4f,%7.4f] ‖ PROD x[%7.4f,%7.4f] y[%7.4f,%7.4f] ‖ |ENG−PROD|max=%6.4f" % (
                    gi, ae[0][0], ae[0][1], ae[1][0], ae[1][1], ap[0][0], ap[0][1], ap[1][0], ap[1][1],
                    max(math.dist(a, b) for a, b in zip(pe[gi], pp[gi]))))
            if t_abs == st:
                leak_all[nm] = sorted(set(diff))
                reg = REG_TL if nm.startswith("TopLeft") else REG_TR
                A(abs(d_ep - reg) < 2e-3, "%s 首帧 |ENG−PROD|=%.5f 对上第 55 轮登记值 %.5f（±2e-3）" % (nm, d_ep, reg))
                A(d_ep >= (FLOOR_TL if nm.startswith("TopLeft") else FLOOR_TR), "%s 首帧 |ENG−PROD| ≥ 第 55 轮断言下界" % nm)
                A(d_eb < 1e-6, "%s 首帧 |ENG−BIND|=0（引擎规则下 Death 首帧=绑定姿态）" % nm)
    L.append("")
    L.append("C. 泄漏轨清单：首帧局部值 ENG≠PROD 的节点轨（Death 内无键、现行读法按首键保持而引擎不施加）")
    for nm, rows in leak_all.items():
        m = models[nm]
        s0 = m["seqs"][0]
        kinds = sorted(set(r[1] for r in rows))
        L.append("   %s：%d 条；族=%s" % (nm, len(rows), kinds))
        for (node, kind, lt, gq, k0t, k0v) in rows[:200]:
            seqi = K.seq_names_at(m["seqs"], k0t)
            L.append("      %-18s %s lt=%d gseq=%d 首键 t=%d『%s』=(%s)" % (
                node, kind, lt, gq, k0t, m["seqs"][seqi[0]]["name"] if seqi else "?", ",".join("%.4g" % v for v in k0v)))
        A(kinds == ["KGRT"], "%s：泄漏轨全为 KGRT（KGTR 无键轨首键=(0,0,0)=缺省，两读法同值）" % nm)
    L.append("")
    L.append("D. 四元数分量序敏感性（SEQS[0] 首帧、ENG 姿态、全几何集全顶点）：按 wxyz（产品假设）与 xyzw（语料恒等键/引擎缺省常量所指）读同一批键")
    for nm in ("TopLeftPanel-Expansion", "TopRightPanel-Expansion", "MainMenu3D_exp", "MainMenu3d"):
        m = models[nm]
        s0 = m["seqs"][0]
        st, en = s0["start"], s0["end"]
        sel = list(range(len(m["geos"])))
        pw = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "eng", st, 0, st, en, m["glbs"], "wxyz"), sel)
        px = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "eng", st, 0, st, en, m["glbs"], "xyzw"), sel)
        moved = [gi for gi in sel if max((math.dist(a, b) for a, b in zip(pw[gi], px[gi])), default=0.0) > 1e-6]
        allw = [p for gi in sel for p in pw[gi]]
        allx = [p for gi in sel for p in px[gi]]
        L.append("   %-24s 首帧 max|wxyz−xyzw|=%.5f  受影响几何集=%d/%d%s" % (nm, maxdisp(pw, px, sel), len(moved), len(sel), ("=%s" % moved) if len(moved) <= 12 else ""))
        L.append("      全顶点 AABB wxyz: x[%g,%g] y[%g,%g] z[%g,%g]" % (
            aabb(allw)[0][0], aabb(allw)[0][1], aabb(allw)[1][0], aabb(allw)[1][1], aabb(allw)[2][0], aabb(allw)[2][1]))
        L.append("      全顶点 AABB xyzw: x[%g,%g] y[%g,%g] z[%g,%g]" % (
            aabb(allx)[0][0], aabb(allx)[0][1], aabb(allx)[1][0], aabb(allx)[1][1], aabb(allx)[2][0], aabb(allx)[2][1]))
        if nm == "TopRightPanel-Expansion":
            A(maxdisp(pw, px, sel) < 1e-6, "TopRight-Expansion 首帧四元数序不敏感（Death 内有键 KGRT=0）")
    L.append("")
    L.append("E. 背景 `_exp` SEQS[0]=Stand：键范围/回绕读法差（ENG vs PROD，四元数同按 xyzw，全局钟同取首圈内累加=gtime=t）")
    m = models["MainMenu3D_exp"]
    s0 = m["seqs"][0]
    st, en = s0["start"], s0["end"]
    sel = list(range(len(m["geos"])))
    for t_abs in (st, (st + en) // 2, en - 1):
        diff = []
        pe = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "eng", t_abs, t_abs, st, en, m["glbs"], "xyzw"), sel)
        pp = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "prod", t_abs, t_abs, st, en, m["glbs"], "xyzw", diff=diff), sel)
        kinds = {}
        for r in diff:
            kinds[r[1]] = kinds.get(r[1], 0) + 1
        L.append("   t=%-6d max|ENG−PROD|=%.5f  局部值不同轨=%d %s  例=%s" % (
            t_abs, maxdisp(pe, pp, sel), len(diff), kinds, ["%s/%s" % (r[0], r[1]) for r in diff[:6]]))
    L.append("")
    L.append("F. 全局序列钟口径差（`_exp`，ENG 采样不变只换全局钟）：引擎=累加钟 gtime mod dur（FUN_6f77b8a0）vs 产品=区间时刻 mod dur")
    L.append("   （Stand [0,33333) 循环：经过 ms=elapsed 时区间帧内时刻=elapsed mod 33333）")
    len_ms = en - st
    for elapsed in (16_667, 40_000, 50_000, 100_000):
        frame_t = elapsed % len_ms
        t_abs = st + frame_t
        same = elapsed == frame_t
        pe = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "eng", t_abs, elapsed, st, en, m["glbs"], "xyzw"), sel)
        pp = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "eng", t_abs, t_abs, st, en, m["glbs"], "xyzw"), sel)
        L.append("   elapsed=%-7d 区间时刻=%-6d max|引擎全局钟−产品全局钟|=%.5f%s" % (elapsed, t_abs, maxdisp(pe, pp, sel), "  （首圈内两钟同值）" if same else ""))
    L.append("")
    L.append("G. 角层 Death 态可见件屏幕落位（层正交域 world x,y∈[0,1]、y 向上：px=(x·800,(1−y)·600)；产品 menuflow/window.rs")
    L.append("   corner3d=ortho(0,1,0,1,0,500)×identity view，E-0233①/E-0295②）：AABB 像素矩形与在屏顶点比（0≤x,y≤1）")
    W, H = 800.0, 600.0

    def onscreens(pts):
        n = sum(1 for p in pts if 0.0 <= p[0] <= 1.0 and 0.0 <= p[1] <= 1.0)
        return n, len(pts)

    def rect(pts):
        b = aabb(pts)
        return "x[%4.0f,%4.0f] y[%3.0f,%3.0f]" % (b[0][0] * W, b[0][1] * W, (1.0 - b[1][1]) * H, (1.0 - b[1][0]) * H)
    for nm in K.CORNER:
        m = models[nm]
        s0 = m["seqs"][0]
        st, en = s0["start"], s0["end"]
        L.append("   %s" % nm)
        for t_abs, label in ((st, "首帧 t=%d" % st), (en, "尾帧 t=%d" % en)):
            sel = visible_at(m, t_abs)
            pe = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "eng", t_abs, t_abs, st, en, m["glbs"]), sel)
            pp = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "prod", t_abs, t_abs, st, en, m["glbs"]), sel)
            L.append("      %s：在屏件数 ENG=%d PROD=%d（共 %d）" % (label, sum(1 for gi in sel if onscreens(pe[gi])[0]), sum(1 for gi in sel if onscreens(pp[gi])[0]), len(sel)))
            for gi in sel:
                ne, nall = onscreens(pe[gi])
                npd, _ = onscreens(pp[gi])
                L.append("         gs[%2d] ENG %s 在屏顶点 %d/%d ‖ PROD %s 在屏顶点 %d/%d" % (gi, rect(pe[gi]), ne, nall, rect(pp[gi]), npd, nall))
            if t_abs == st:
                gears = [0, 1] if nm.startswith("TopLeft") else [9, 10]
                A(all(onscreens(pe[gi])[0] > 0 for gi in gears), "%s 首帧齿轮件 %s 引擎规则下均有在屏顶点（屏幕底角）" % (nm, gears))
                A(all(onscreens(pp[gi])[0] <= 1 for gi in gears) and any(onscreens(pp[gi])[0] == 0 for gi in gears),
                  "%s 首帧齿轮件 %s 产品现行读法下至多 1 个顶点在屏（镜像到 x<0）" % (nm, gears))
            else:
                off_eng = [gi for gi in sel if onscreens(pe[gi])[0] == 0]
                on_eng = [gi for gi in sel if onscreens(pe[gi])[0] == len(pe[gi])]
                L.append("      尾帧引擎规则：全出屏=%s  全在屏=%s" % (off_eng, on_eng))
                A(off_eng == ([0, 1, 2, 3, 4, 5, 6] if nm.startswith("TopLeft") else [9, 10, 11, 13]),
                  "%s 尾帧引擎规则下出屏件集合=Death 退场件（位移轨把件送出正交域）" % nm)
                A(on_eng == ([] if nm.startswith("TopLeft") else [0, 1, 20, 21, 22, 23]), "%s 尾帧引擎规则下留屏件集合" % nm)
    L.append("")
    L.append("H. 背景 `_exp` 首帧（Stand t=0）四元数序差的屏幕落位：产品相机与投影（**产品口径，非引擎证据**——")
    L.append("   相机=第 55 轮首帧日志 DUMP-CAM t=0 行 eye/at/fov/near，投影=render::perspective_e0295＋D3D 前向 view 基；800×600）")
    EYE, AT, FOV, NEAR = (4204.58, 506.31, 414.76), (-1802.13, 349.02, 940.46), 1.04656, 331.0

    def _norm(v):
        ln = math.sqrt(sum(c * c for c in v))
        return tuple(c / ln for c in v)

    def _cross(x, y):
        return (x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0])
    aspect = W / H
    tk = math.tan((1.0 / math.sqrt(aspect * aspect + 1.0)) * FOV * 0.5)
    zb = _norm(tuple(e - a_ for e, a_ in zip(EYE, AT)))
    xs_ = _norm(_cross((0.0, 0.0, 1.0), zb))
    ys_ = _cross(zb, xs_)

    def project(p):
        d = tuple(p[i] - EYE[i] for i in range(3))
        xv = sum(xs_[i] * d[i] for i in range(3))
        yv = sum(ys_[i] * d[i] for i in range(3))
        zv = -sum(zb[i] * d[i] for i in range(3))
        if zv < NEAR:
            return None
        return ((xv / (tk * aspect * zv) + 1.0) * 0.5 * W, (1.0 - yv / (tk * zv)) * 0.5 * H)

    def envelope(pts):
        sp = [project(p) for p in pts]
        vis = [q for q in sp if q is not None]
        ins = [q for q in vis if 0.0 <= q[0] < W and 0.0 <= q[1] < H]
        if not vis:
            return len(vis), 0, None
        return len(vis), len(ins), (min(q[0] for q in vis), max(q[0] for q in vis), min(q[1] for q in vis), max(q[1] for q in vis))

    m = models["MainMenu3D_exp"]
    s0 = m["seqs"][0]
    st, en = s0["start"], s0["end"]
    sel = list(range(len(m["geos"])))
    pw = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "eng", st, 0, st, en, m["glbs"], "wxyz"), sel)
    px = skinned(m["geos"], m["verts"], pose_world(m["nodes"], m["by_id"], "eng", st, 0, st, en, m["glbs"], "xyzw"), sel)
    L.append("   eye=%s at=%s fov=%s near=%s aspect=%.4f" % (EYE, AT, FOV, NEAR, aspect))
    stat = {}
    for gi in sel:
        vw, iw, bw = envelope(pw[gi])
        vx, ix, bx = envelope(px[gi])
        stat[gi] = (vw, iw, bw, vx, ix, bx)
        if (vw, iw, bw) != (vx, ix, bx):
            L.append("      gs[%2d] wxyz（产品假设）: 视锥内顶点 %d/%d 屏内 %d 投影包络 x[%6.0f,%6.0f] y[%5.0f,%5.0f] ‖ xyzw（引擎序）: 视锥内 %d/%d 屏内 %d 投影包络 x[%6.0f,%6.0f] y[%5.0f,%5.0f]" % (
                gi, vw, len(pw[gi]), iw, bw[0], bw[1], bw[2], bw[3], vx, len(px[gi]), ix, bx[0], bx[1], bx[2], bx[3]))
    A(stat[0][1] >= 3 * stat[0][4] and (stat[0][2][1] - stat[0][2][0]) > 2.0 * (stat[0][5][1] - stat[0][5][0]),
      "_exp gs0 首帧：产品假设下屏内顶点数≥引擎序的 3 倍且投影包络宽度≥2 倍（整条横带 vs 左缘小片）")
    A((stat[11][2][1] - stat[11][2][0]) > 3.0 * (stat[11][5][1] - stat[11][5][0]),
      "_exp gs11 首帧：产品假设下投影包络宽度>引擎序的 3 倍（散到下半屏 vs 右下小片）")
    L.append("")
    text = "\n".join(L) + "\n"
    ok = all(v for v, _ in asserts)
    text += "-- 断言 %d/%d PASS\n" % (sum(1 for v, _ in asserts if v), len(asserts))
    text += "-- 口径：FK=产品 Skeleton::evaluate 同构（T·R·S；世界=父×局部；组调色板=组员等权平均；无 PIVT 补偿=model3d::animate 现行）。\n"
    text += "--      纯文件数据域读数；引擎 T·R·S 施加序与 PIVT 消费的体级证据沿 E-0235 ㉕/E-0276 残项；locator 缓存下标的瞬态（首扫/倒退）未建模，取稳态全扫。\n"
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    sys.stdout.write(text)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
