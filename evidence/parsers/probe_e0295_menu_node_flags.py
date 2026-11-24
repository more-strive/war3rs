#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""probe_e0295_menu_node_flags.py — E-0295 增补注记六（w41 菜单像素面取证窗）语料探针 v1。

问题：菜单背景模型 MainMenu3D(_exp).mdx 的穹顶类 geoset 绑在哪个节点、该节点带什么
标志位、静态姿态是什么——供引擎侧「节点标志 0x80（相机对存储门，E-0295⑩）/
0x08..0x40（billboard 类型位 0xe0，E-0235㉘）」消费面对合。
本脚本只报文件域事实；标志位的引擎语义以 Game.dll 证据为准，表内位名仅作阅读标签。

读取：复用 probe_e0042_uidref.Mpq（覆盖序 War3Patch→War3xLocal→War3x→war3，首中即用）。
解析（格式均引自在库证据，不自创）：
  通用对象 = [len 含自身][name 0x50][objectId][parentId][flags] 定长头 0x60 + 子块族按标签
  循环到 len 耗尽（E-0235 事实⑦/消费事实⑦：不受 flags 位门控）；轨模板
  [count][lineType][globalSeqId] + 帧 {time u32, dim×f32[, inTan+outTan 当 lineType>1]}；
  BONE 尾双 u32 在 gen 总长之外。GEOS 取 VRTX 包围盒 + GNDX/MTGC/MATS 骨骼绑定。
确定性：无时间戳、全表按档内序；连续两次运行输出同 sha256。

用法: python -I probe_e0295_menu_node_flags.py <安装根目录> <输出摘要.txt>
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq  # noqa: E402

CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
MODELS = [
    ("exp", r"UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx"),
    ("base", r"UI\Glues\MainMenu\MainMenu3D\MainMenu3d.mdx"),
]
# 阅读标签（MDX 节点标志位的通行叫法；引擎消费面以 Game.dll 证据为准）
NODE_FLAG_NAMES = [
    (0x1, "DontInheritTranslation"),
    (0x2, "DontInheritRotation"),
    (0x4, "DontInheritScaling"),
    (0x8, "Billboarded"),
    (0x10, "BillboardLockX"),
    (0x20, "BillboardLockY"),
    (0x40, "BillboardLockZ"),
    (0x80, "CameraAnchored"),
    (0x100, "Bone"),
    (0x200, "Light"),
    (0x400, "EventObject"),
    (0x800, "Attachment"),
    (0x1000, "ParticleEmitter"),
    (0x2000, "CollisionShape"),
    (0x4000, "RibbonEmitter"),
    (0x40000, "Unfogged"),
    (0x800000, "ModelSpace"),
    (0x1000000, "XYQuad"),
]
TRACK_DIM = {"KGSC": 3, "KGTR": 3, "KGRT": 4}
CAM_TRACK_DIM = {"KCTR": 3, "KTTR": 3, "KCRL": 1, "KTAT": 1, "KVIS": 1}


def u32(buf, pos):
    return struct.unpack_from("<I", buf, pos)[0]


def tag(v):
    b = struct.pack("<I", v)
    return b.decode("ascii") if all(32 <= c < 127 for c in b) else "%08x" % v


def chunks(buf):
    """MDLX 顶层分节：yield (tag, payload)。"""
    assert buf[:4] == b"MDLX", "not MDLX"
    pos = 4
    while pos + 8 <= len(buf):
        t, n = struct.unpack_from("<II", buf, pos)
        pos += 8
        yield tag(t), buf[pos:pos + n]
        pos += n


def read_track(buf, pos, nval):
    """已证轨模板（E-0235 事实⑦）：[count][lineType][globalSeqId]
    + 帧 {time u32, dim×f32[, inTan+outTan 当 lineType>1]}。返回 (lineType, gseq, keys, newpos)。"""
    count, line_type, gseq = struct.unpack_from("<III", buf, pos)
    pos += 12
    kw = 4 + 4 * nval * (3 if line_type > 1 else 1)
    keys = []
    for _ in range(count):
        frame = u32(buf, pos)
        value = struct.unpack_from("<%df" % nval, buf, pos + 4)
        keys.append((frame, value))
        pos += kw
    return line_type, gseq, keys, pos


def parse_node(payload, pos):
    """通用对象：定长头 0x60 + 子块族按标签循环到 len 耗尽。end=通用核尾。"""
    size = u32(payload, pos)
    name = payload[pos + 4:pos + 84].split(b"\0")[0].decode("latin-1")
    oid, pid, flags = struct.unpack_from("<III", payload, pos + 84)
    p = pos + 96
    tracks = {}
    unknown = []
    while p < pos + size:
        t = tag(u32(payload, p))
        if t in TRACK_DIM:
            lt, gseq, keys, p = read_track(payload, p + 4, TRACK_DIM[t])
            tracks[t] = (lt, gseq, keys)
        else:  # 未知子块：[tag][len 含长度域] 跳段
            n = u32(payload, p + 4)
            unknown.append("%s(len=%d)" % (t, n))
            p += n
    return {"size": size, "name": name, "id": oid, "parent": pid, "flags": flags,
            "tracks": tracks, "unknown": unknown, "end": p}


def flag_names(flags):
    return "|".join(nm for bit, nm in NODE_FLAG_NAMES if flags & bit) or "(none)"


def parse_geosets(payload):
    """GEOS 分节（线格式=E-0235 事实⑦，同 crates/war3/src/model.rs::parse_geosets）：
    geoset=[incl]；子块=[tag][count]+数据（无 size 域）——VRTX n×vec3 / NRMS n×vec3 /
    PTYP n×u32 / PCNT n×u32 / PVTX n×u16 / GNDX n×u8 / MTGC n×u32 / MATS n×u32
    +尾{u32×3,f32,vec3×2}+组范围段{count+n×(f32+vec3×2)} / UVAS sets×{UVBS,[n],n×2f}。"""
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        size = u32(payload, pos)
        end = pos + size
        g = {"size": size, "ok": True, "why": ""}
        p = pos + 4
        try:
            while p + 8 <= end:
                t = tag(u32(payload, p))
                cnt = u32(payload, p + 4)
                p += 8
                if t == "VRTX":
                    v = struct.unpack_from("<%df" % (3 * cnt), payload, p)
                    p += 12 * cnt
                    xs, ys, zs = v[0::3], v[1::3], v[2::3]
                    g["nverts"] = cnt
                    g["min"] = (min(xs), min(ys), min(zs))
                    g["max"] = (max(xs), max(ys), max(zs))
                elif t == "GNDX":
                    gi = payload[p:p + cnt]
                    p += cnt
                    g["gndx"] = gi
                elif t == "MTGC":
                    g["mtgc"] = struct.unpack_from("<%dI" % cnt, payload, p)
                    p += 4 * cnt
                elif t == "MATS":
                    g["mats"] = struct.unpack_from("<%dI" % cnt, payload, p)
                    p += 4 * cnt
                    p += 16 + 24  # 尾 {u32×3,f32,vec3×2}
                    m = u32(payload, p)
                    p += 4 + m * 28  # 组范围段
                elif t == "UVAS":
                    for _ in range(cnt):
                        if tag(u32(payload, p)) != "UVBS":
                            raise ValueError("UVAS 内非 UVBS")
                        n = u32(payload, p + 4)
                        p += 8 + 8 * n
                else:  # NRMS/PTYP/PCNT/PVTX：定宽元素
                    w = {"NRMS": 12, "PTYP": 4, "PCNT": 4, "PVTX": 2}.get(t)
                    if w is None:
                        raise ValueError("未知子块 %s" % t)
                    p += w * cnt
            if p != end:
                raise ValueError("子块未精确耗尽 p=%d end=%d" % (p, end))
            gi, gc, mi = g["gndx"], g["mtgc"], g["mats"]
            per_group = []
            k = 0
            for c in gc:
                per_group.append(mi[k:k + c])
                k += c
            bind = {}
            for vip in gi:
                for bone in per_group[vip]:
                    bind[bone] = bind.get(bone, 0) + 1
            g["groups"] = len(gc)
            g["bind"] = dict(sorted(bind.items()))
        except Exception as e:  # 如实记不可解析，不猜
            g["ok"] = False
            g["why"] = repr(e)
        out.append(g)
        pos = end
    return out


def parse_cameras(payload):
    cams = []
    pos = 0
    while pos + 4 <= len(payload):
        size = u32(payload, pos)
        name = payload[pos + 4:pos + 84].split(b"\0")[0].decode("latin-1")
        # 文件域头序（本探针实测）：[name 0x50][position 3f][fov][far][near][target 3f]
        ppos = struct.unpack_from("<3f", payload, pos + 84)
        fov, far, near = struct.unpack_from("<3f", payload, pos + 96)
        ptgt = struct.unpack_from("<3f", payload, pos + 108)
        p = pos + 120
        tr = {}
        err = ""
        while p < pos + size:
            t2 = tag(u32(payload, p))
            if t2 in CAM_TRACK_DIM:
                try:
                    lt, gseq, keys, p = read_track(payload, p + 4, CAM_TRACK_DIM[t2])
                except Exception as e:
                    err = "%s 解析中断 %r" % (t2, e)
                    break
                tr[t2] = (lt, gseq, keys)
            else:
                n = u32(payload, p + 4)
                tr[t2] = ("skip", n)
                p += n
        cams.append({"name": name, "fov": fov, "far": far, "near": near,
                     "pos": ppos, "tgt": ptgt, "tracks": tr, "size": size,
                     "parsed": p - pos, "err": err})
        pos += size
    return cams


def fmt3(t):
    """任意维数值元组 → 定宽串（dim1 轨与 dim3/4 轨共用）。"""
    return "(" + ", ".join("%.6g" % x for x in tuple(t)) + ")"


def model_report(label, archive, path, data):
    L = []
    version = None
    nodes = []
    geos = []
    pivt = None
    cams = []
    seqs = []
    tags = []
    for t, payload in chunks(data):
        tags.append("%s:%d" % (t, len(payload)))
        if t == "VERS":
            version = u32(payload, 0)
        elif t == "SEQS":
            # SEQS 记录 132B：name[80] + interval[2] + moveSpeed + flags + rarity + syncPoint
            for pos in range(0, len(payload) - 131, 132):
                nm = payload[pos:pos + 80].split(b"\0")[0].decode("latin-1")
                a, b, spd, fl, rar, sync = struct.unpack_from("<6I", payload, pos + 80)
                seqs.append((nm, a, b, spd, fl, rar, sync))
        elif t in ("BONE", "HELP"):
            pos = 0
            while pos + 4 <= len(payload):
                nd = parse_node(payload, pos)
                nd["kind"] = t
                nd["tail"] = list(struct.unpack_from("<II", payload, nd["end"])) if t == "BONE" else []
                nodes.append(nd)
                pos = nd["end"] + (8 if t == "BONE" else 0)  # BONE 尾双 u32 在 gen 总长之外
        elif t == "GEOS":
            geos = parse_geosets(payload)
        elif t == "PIVT":
            pivt = [struct.unpack_from("<3f", payload, 12 * i) for i in range(len(payload) // 12)]
        elif t == "CAMS":
            cams = parse_cameras(payload)
    byid = {nd["id"]: nd for nd in nodes}
    L.append("== %s  %s!%s" % (label, archive, path))
    L.append("   size=%d sha256=%s" % (len(data), hashlib.sha256(data).hexdigest()))
    L.append("   VERS=%s" % version)
    L.append("   chunks=%s" % " ".join(tags))
    L.append("[nodes] BONE+HELP count=%d  PIVT count=%s" % (len(nodes), None if pivt is None else len(pivt)))
    hist = {}
    for nd in nodes:
        hist[nd["flags"]] = hist.get(nd["flags"], 0) + 1
    L.append("   flags 直方图: " + " ".join("0x%x:%d" % kv for kv in sorted(hist.items())))
    for nd in nodes:
        trs = " ".join("%s(%d键,线型%d,全局序%d)" % (k, len(v[2]), v[0], v[1])
                       for k, v in sorted(nd["tracks"].items()))
        pv = pivt[nd["id"]] if pivt is not None and nd["id"] < len(pivt) else None
        L.append("   node[%d] %s %-28s parent=%d flags=0x%05x {%s} %s%s pivot=%s" % (
            nd["id"], nd["kind"], nd["name"], nd["parent"] if nd["parent"] != 0xFFFFFFFF else -1,
            nd["flags"], flag_names(nd["flags"]), trs or "无轨",
            (" tail=%s" % nd["tail"]) if nd["tail"] else "",
            fmt3(pv) if pv else "-"))
        if nd["unknown"]:
            L.append("      未知子块: %s" % " ".join(nd["unknown"]))
    L.append("[geosets] count=%d" % len(geos))
    for i, g in enumerate(geos):
        if not g["ok"]:
            L.append("   geoset[%d] 解析失败 %s" % (i, g["why"]))
            continue
        bind = " ".join("%d:%d%s" % (b, n, "" if b in byid else "(非BONE/HELP节点id)") for b, n in g["bind"].items())
        L.append("   geoset[%2d] verts=%5d min=%s max=%s groups=%d bind=%s" % (
            i, g["nverts"], fmt3(g["min"]), fmt3(g["max"]), g["groups"], bind or "(无骨骼段)"))
    L.append("[cameras] count=%d" % len(cams))
    L.append("[sequences] count=%d (name, start, end, moveSpeed, flags, rarity, syncPoint)" % len(seqs))
    for s in seqs:
        L.append("   seq %-24s [%d, %d) moveSpeed=%d flags=0x%x rarity=%d syncPoint=%d" % s)
    for c in cams:
        L.append("   cam %-24s fov=%.7g far=%.7g near=%.7g pos=%s tgt=%s size=%d parsed=%d%s" % (
            c["name"], c["fov"], c["far"], c["near"], fmt3(c["pos"]), fmt3(c["tgt"]),
            c["size"], c["parsed"], (" " + c["err"]) if c["err"] else ""))
        for k in sorted(c["tracks"]):
            v = c["tracks"][k]
            if v[0] == "skip":
                L.append("      %s 跳段 len=%d" % (k, v[1]))
            else:
                L.append("      %s 线型%d 全局序%d 键数%d 首=(t=%d,%s) 末=(t=%d,%s)" % (
                    k, v[0], v[1], len(v[2]), v[2][0][0], fmt3(v[2][0][1]),
                    v[2][-1][0], fmt3(v[2][-1][1])))
        # 相机轨全键（两相位时间线的文件域依据）：KCTR=相机位移、KTTR=目标位移、KCRL=旋转
        for k in ("KCTR", "KTTR", "KCRL"):
            v = c["tracks"].get(k)
            if v and v[0] != "skip":
                for i, (fr, val) in enumerate(v[2]):
                    L.append("      key %s[%2d] t=%6d value=%s" % (k, i, fr, fmt3(val)))
    L.append("")
    return L, cams, seqs


def camera_phase_table(cams, seqs):
    """派生表（纯算术，输入=上表文件域键）：线性轨（线型 1）逐键时刻的相机位置/目标
    = 头域基准 + 轨值；KCTR/KTTR 同帧对齐时直接相加，否则按线性插值到 KCTR 帧时刻。
    只为阅读两相位时间线，不是引擎求值体的证据。"""
    L = []
    for c in cams:
        kctr = c["tracks"].get("KCTR")
        kttr = c["tracks"].get("KTTR")
        if not kctr or kctr[0] != 1:
            continue
        L.append("   [派生] %s 相机位置/目标随 KCTR 帧（基准 pos=%s tgt=%s）" % (
            c["name"], fmt3(c["pos"]), fmt3(c["tgt"])))
        for fr, off in kctr[2]:
            toff = (0.0, 0.0, 0.0)
            if kttr and kttr[0] == 1:
                ks = kttr[2]
                if fr <= ks[0][0]:
                    toff = ks[0][1]
                elif fr >= ks[-1][0]:
                    toff = ks[-1][1]
                else:
                    for (t0, v0), (t1, v1) in zip(ks, ks[1:]):
                        if t0 <= fr <= t1:
                            u = (fr - t0) / (t1 - t0)
                            toff = tuple(a + (b - a) * u for a, b in zip(v0, v1))
                            break
            pos = tuple(p + o for p, o in zip(c["pos"], off))
            tgt = tuple(p + o for p, o in zip(c["tgt"], toff))
            d = tuple(t - e for e, t in zip(pos, tgt))
            n = sum(x * x for x in d) ** 0.5
            fwd = tuple(x / n for x in d) if n else d
            seq = next((s[0] for s in seqs if s[1] <= fr < s[2]), "(序列间隙)")
            L.append("      t=%6d 序=%s eye=%s at=%s 前向=(%.4f, %.4f, %.4f)" % (
                fr, seq, fmt3(pos), fmt3(tgt), fwd[0], fwd[1], fwd[2]))
    return L


def main(root, out_path):
    lines = []
    for label, path in MODELS:
        for arc in CHAIN:
            full = os.path.join(root, arc)
            if not os.path.exists(full):
                continue
            mpq = Mpq(full)
            if mpq.find(path) is None:
                continue
            rep, cams, seqs = model_report(label, arc, path, mpq.read(path))
            lines.extend(rep)
            lines.extend(camera_phase_table(cams, seqs))
            lines.append("")
            break
        else:
            lines.append("== %s 四档均未命中 %s" % (label, path))
    text = "\n".join(lines) + "\n"
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    sys.stdout.buffer.write(text.encode("utf-8"))
    sys.stdout.buffer.write(b"sha256: " + hashlib.sha256(text.encode("utf-8")).hexdigest().encode("ascii") + b"\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
