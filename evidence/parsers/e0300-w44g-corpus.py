#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44g-corpus.py v1 — 世界渲染 w44⑦ 取证窗三图裙边向量（E-0300 增补九）。

复用 w44f 探针（e0300-w44f-cliffband-probe.py）的装载→放置→变换→吸附管线（import，不改），对任务书三图
（Booty Bay／Lost Temple／DotA v6.83d）算裙边体的落码向量：
  模型通道：e0300-w44g-models.skirt_node（手写式）；
  执行通道：unicorn 跑 Game.dll 真身 FUN_6f736d50（门 0x6fb6a5f0 合成置 1 以观察体；另以门=0 复核恒早退）。
两通道各自生成规范串并取 sha256，须相等；规范串形（ASCII，Rust 侧同形）：
  S <条目序> <节点序> <N>
  V <条目序> <节点序> <顶点序 0..2N−1> <x:08x> <y:08x> <z:08x>        （顶点 i<N＝吸附后工作位置；i≥N＝沿法线外扩）
  I <条目序> <节点序> <i0 i1 … i(2N−1)>                                  （u16：{k, k+N} 交替）
与 w44f 一致性自检：本件重算的吸附后几何规范串 sha256 须等于在档 w44f 摘要的 geom_final_sha256 钉值。
"""
import copy
import hashlib
import importlib.util
import os
import struct
from pathlib import Path

HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


W44F = _load("e0300-w44f-cliffband-probe")
M = _load("e0300-w44g-models")
S = _load("e0300-w44g-scenarios")

LABELS = tuple(label for label, _kp in W44F.W44D.MAPS)      # 与 w44f 摘要「== <label> ==」节名一致（地图文件名）


def build_blocks(label, kind, srcpath, mpq, rows, model_cache):
    """镜像 w44f.run_map 的条目→放置→变换→吸附段（不产出文本）。返回 (块序, 自检统计)。"""
    W = W44F
    if kind == "cascade":
        msrc = mpq.exists(srcpath)
        blob = mpq.arc(msrc).read_file(srcpath.encode("latin-1"))[0]
    else:
        blob = open(srcpath, "rb").read()
    assert blob[:4] in (b"HM3W", b"W3E!"), blob[:4]
    tmp = os.path.join(os.environ.get("TEMP", "."), "w44g_%d_%s" % (os.getpid(), label.replace(" ", "_")))
    with open(tmp, "wb") as f:
        f.write(blob[0x200:])
    m = W.W44D.Arch("map", 0, tmp)
    w3e = m.read_file(b"war3map.w3e")[0]
    m.close()
    os.remove(tmp)
    d = W.W44D.parse_w3e(w3e)
    rec = W.Records(d)
    ch = W.W44D.chain(rec.g, W.LAYER_CAP)
    rec.char = ch["char"]
    rec.cells = W.W44D.Cells(rec.g, ch)
    ref_ids = [i.decode("latin-1") for i in d["refs"]]
    refs = [rows[r] if r in rows else None for r in ref_ids]
    normals, zero_corners, non256 = W.build_normals(rec, ch, W.LAYER_CAP)
    reqs, sk, _lines = W.enumerate_requests(rec, refs, mpq)
    blocks, order = {}, []
    for ei, r in enumerate(reqs):
        bk = (r["bc"], r["br"])
        if bk not in blocks:
            blocks[bk] = dict(bc=r["bc"], br=r["br"], entries=[])
            order.append(bk)
        model = W.load_model(mpq, r["name"], model_cache)
        nodes = W.clone_nodes(model[0]) if model is not None else []
        x, y = r["x"], r["y"]
        if r["kind"] == "hl":
            _c, _f8, _fc, f10, f14 = W.ORIENT[r["orient"]]
            rect = [y, x, y + f14, x + f10]
        else:
            rect = [y, x, y, x]
        e = dict(ei=ei, kind=r["kind"], x=x, y=y, orient=r["orient"], type_no=r["type_no"], name=r["name"],
                 rect=rect, cells=rec.cells, char=rec.char, nodes=nodes, pos=None, angle=None)
        pl = W.place_transform(rec, e, 1)
        if pl == "RANGE":
            pl = None
        if pl is not None:
            e["pos"], e["angle"] = pl["pos"], pl["angle"]
            e["orient"] = pl["orient"]
        W.snap_entry(rec, normals, e, 1)
        blocks[bk]["entries"].append(e)
    return [blocks[k] for k in order], dict(hl=sum(1 for r in reqs if r["kind"] == "hl"), reqs=len(reqs),
                                            skips=dict(sorted(sk.items())), non256=non256)


def skirt_text(blocks, pinned_only):
    """模型通道规范串与统计。pinned_only=True 时跳过含 Pending 法线顶点（边界占位）的节点。"""
    ls, st = [], dict(nodes=0, verts=0, skirt_verts=0, idx=0, nan=0, zero_n=0, pending_nodes=0, skipped_nodes=0,
                      empty_nodes=0)
    for blk in blocks:
        for e in blk["entries"]:
            for ni, nd in enumerate(e["nodes"]):
                st["nodes"] += 1
                st["verts"] += nd["nv"]
                n = nd["nv"]
                if n == 0:
                    st["empty_nodes"] += 1
                if any(nd["pflag"]):
                    st["pending_nodes"] += 1
                    if pinned_only:
                        st["skipped_nodes"] += 1
                        continue
                pos = [W44F.bits(c) for v in nd["working"] for c in v]
                nrm = [W44F.bits(c) for v in nd["normals"] for c in v]
                fb, fi = M.skirt_node(pos, nrm)
                for i in range(n):
                    if nrm[3 * i] == 0 and nrm[3 * i + 1] == 0 and nrm[3 * i + 2] == 0:
                        st["zero_n"] += 1
                st["nan"] += sum(1 for b in fb[n * 3:] if (b & 0x7FFFFFFF) > 0x7F800000)
                st["skirt_verts"] += 2 * n
                st["idx"] += 2 * n
                ls.append("S %d %d %d" % (e["ei"], ni, n))
                for i, b in enumerate(fb):
                    if i % 3 == 0:
                        ls.append("V %d %d %d" % (e["ei"], ni, i // 3))
                    ls[-1] += " %08x" % b
                ls.append(("I %d %d" % (e["ei"], ni)) + ("".join(" %d" % v for v in fi)))
    return ls, st


def real_skirt(r, blocks, gate):
    """执行通道：逐条目以真身 FUN_6f736d50 生成规范串（与模型同形）。返回 (行, 统计, 逐节点是否与位型对拍前的原始读数)。"""
    m = r.m
    ls, st = [], dict(nodes=0, verts=0, skirt_verts=0, idx=0, nan=0, calls=0, esp_bad=0)
    for blk in blocks:
        for e in blk["entries"]:
            if not e["nodes"]:
                continue
            ns = []
            for nd in e["nodes"]:
                pb = struct.pack("<%dI" % (3 * nd["nv"]), *[W44F.bits(c) for v in nd["working"] for c in v])
                nb = struct.pack("<%dI" % (3 * nd["nv"]), *[W44F.bits(c) for v in nd["normals"] for c in v])
                ns.append(S.make_node(r, nd["nv"], S.floats(pb), S.floats(nb)))
            ent = S.chain(r, ns)
            res = S.run_skirt(r, ent, gate)
            st["calls"] += 1
            st["esp_bad"] += not res["esp_ok"]
            if gate == 0:
                st["events"] = st.get("events", 0) + len(r.log)      # 门=0：设备桩零触发＝恒早退
                st["nodes"] += len(e["nodes"])
                st["verts"] += sum(nd["nv"] for nd in e["nodes"])
                continue
            for ni, (vb, ib, nd) in enumerate(zip(res["verts"], res["idx"], e["nodes"])):
                n = nd["nv"]
                st["nodes"] += 1
                st["verts"] += n
                st["skirt_verts"] += 2 * n
                st["idx"] += 2 * n
                st["nan"] += sum(1 for b in vb[n * 3:] if (b & 0x7FFFFFFF) > 0x7F800000)
                ls.append("S %d %d %d" % (e["ei"], ni, n))
                for i, b in enumerate(vb):
                    if i % 3 == 0:
                        ls.append("V %d %d %d" % (e["ei"], ni, i // 3))
                    ls[-1] += " %08x" % b
                ls.append(("I %d %d" % (e["ei"], ni)) + ("".join(" %d" % v for v in ib)))
    return ls, st


def sha_lines(ls):
    return hashlib.sha256(("\n".join(ls) + "\n").encode("ascii")).hexdigest()


def run(mpq, rows, srcs, w44f_summary):
    """srcs={label: (kind, path)}；w44f_summary=在档 w44f 摘要文本（取 geom_final_sha256 钉值）。返回 {label: dict}。"""
    out = {}
    model_cache = {}
    if not W44F.K:
        W44F.read_statics()                      # w44f 的常量表（K／ORIENT／缺省桶色）；无输出副作用
    for label in LABELS:
        kind, srcpath = srcs[label]
        blocks, info = build_blocks(label, kind, srcpath, mpq, rows, model_cache)
        seg = w44f_summary.split("== %s ==" % label, 1)[1].split("\n== ", 1)[0]
        pin = [l.split("geom_final_sha256=", 1)[1].strip() for l in seg.splitlines() if "geom_final_sha256=" in l][0]
        gfinal = sha_lines(W44F.geom_lines(blocks, True))
        ls_all, st_all = skirt_text(blocks, False)
        ls_pin, st_pin = skirt_text(blocks, True)
        r = S.rig()
        r.recorder(0x6F703B80, 0, ret=r.tex_value(0), tag="bucket")
        r.recorder(0x6F0E3710, 1, tag="aux")
        ls_real, st_real = real_skirt(r, blocks, 1)
        _, st_gate0 = real_skirt(r, blocks, 0)
        out[label] = dict(
            info=info, blocks=len(blocks), geom_final_matches_pin=(gfinal == pin), geom_final_sha=gfinal,
            model=dict(st=st_all, sha_all=sha_lines(ls_all), lines=len(ls_all), st_pin=st_pin,
                       sha_pin=sha_lines(ls_pin), lines_pin=len(ls_pin)),
            real=dict(st=st_real, sha_all=sha_lines(ls_real), lines=len(ls_real),
                      same=(ls_real == ls_all), gate0=st_gate0),
            w3e_sha=None)
    return out
