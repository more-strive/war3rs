#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44g-compare.py v1 — 世界渲染 w44⑦ 取证窗「手写模型 × 真实字节执行」对拍之一（E-0300 增补九）。

每一节：e0300-w44g-scenarios.py 在 unicorn 上跑 Game.dll 真身取读数，e0300-w44g-models.py 以手写式重算，逐位比对。
全部返回 (标签, 是否全符, 读数文本) 三元组列表，由主探针汇入自检。合成输入用固定种子随机＋定向边界值。
本件：裙边体／cliff 纹理面／数组分配器／线框展开／脏块与脏矩形／迷雾色 LUT／GL 行变换／块级 quad 与上传体／
块级槽 UV·索引·节点 UV／脏位分派（含重放置后处理）。
之二（e0300-w44g-compare2.py）：迷雾填充／回退门／迷雾投影 pass／灯格取点／GL 上传与创建／任务书 Q6。
"""
import random
import struct
import importlib.util
from pathlib import Path

HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


S = _load("e0300-w44g-scenarios")
M = _load("e0300-w44g-models")
E = _load("e0300-w44g-emu")

SKIRT_EVENTS = ["emit", "bucket", "bind_block", "aux", "elements", "draw", "submit_end", "end_batch"]


def std():
    r = S.rig()
    r.recorder(0x6F703B80, 0, ret=r.tex_value(0), tag="bucket")
    r.recorder(0x6F0E3710, 1, tag="aux")
    return r


def b4(vals):
    return struct.pack("<%dI" % len(vals), *[v & 0xFFFFFFFF for v in vals])


def sec_skirt():
    rnd = random.Random(2026)
    r = std()
    bad, nodes, nan, zero, empties = [0] * 5
    for _t in range(60):
        nds = []
        for _k in range(rnd.randrange(1, 4)):
            n = rnd.choice([0, 1, 2, 3, 5, 8, 13, 21, 34])
            kind = rnd.random()
            if kind < 0.25:
                nrm = [0] * (3 * n)
            elif kind < 0.5:
                nrm = [rnd.choice((0x3F800000, 0xBF800000, 0x40000000, 0xC0000000, 0x00800000, 0x7F000000, 0x80000000,
                                   0x7F7FFFFF, 0x00000001, 0x3F000000)) for _ in range(3 * n)]
            else:
                nrm = [E.bits(rnd.uniform(-4, 4)) for _ in range(3 * n)]
            pos = [E.bits(rnd.uniform(-1e6, 1e6)) for _ in range(3 * n)]
            nds.append((n, pos, nrm))
        ns = [S.make_node(r, n, S.floats(b4(p)), S.floats(b4(q))) for n, p, q in nds]
        res = S.run_skirt(r, S.chain(r, ns), 1)
        ev = [x for x in res["events"] if x[0] not in ("emit_mem", "emit_nrm", "emit_uv", "bind_block_mem")]
        bad += [x[0] for x in ev] != ["fmt_a", "fmt_b"] + SKIRT_EVENTS * len(nds)
        bad += not res["esp_ok"] or res["left"] != 0 or res["eax"] != 0
        bad += any(x[0] == "bind_buffer" for x in ev)
        bad += any(x[1:] != (0,) for x in ev if x[0] == "fmt_a") or any(x[1:] != (2,) for x in ev if x[0] == "fmt_b")
        bad += any(x[1] != 12 for x in ev if x[0] == "bucket")
        bad += any(x[1:] != (1, 0, 0xFFFFFFFF) for x in ev if x[0] == "aux")
        bad += [(x[1], x[2]) for x in ev if x[0] == "elements"] != [(1, 2 * n) for n, _p, _q in nds]
        emis = [x for x in ev if x[0] == "emit"]
        bad += [x[1] for x in emis] != [2 * n for n, _p, _q in nds]
        # FUN_6f0e35b0 实参（位置步长, 法线指针, 法线步长, 色, 色步长, 蒙皮, 蒙皮步长, UV0, UV0步长, UV1, UV1步长）
        bad += any((x[3], x[5], x[6], x[7], x[8], x[9], x[11], x[12], x[13]) != (12, 0, 0, 0, 0, 0, 0, 0, 0) for x in emis)
        for vb, ib, (n, p, q) in zip(res["verts"], res["idx"], nds):
            fb, fi = M.skirt_node(p, q)
            nodes += 1
            zero += n == 0
            nan += sum(1 for b in fb[3 * n:] if (b & 0x7FFFFFFF) > 0x7F800000)
            bad += (fb != vb or fi != ib)
    g0 = S.run_skirt(r, S.chain(r, [S.make_node(r, 3, S.floats(b4([0x3F800000] * 9)), S.floats(b4([0x3F800000] * 9)))]), 0)
    bad0 = (len(g0["events"]) != 0 or g0["verts"] or g0["idx"] or not g0["esp_ok"] or len(r.allocs) != 0)
    return [("裙边体 FUN_6f736d50：门=1 时 %d 节点（零法线／轴向／极值法线／空节点 %d）顶点与索引逐位==模型；事件骨架逐节点 8 事件；外扩 NaN/inf 顶点 %d"
             % (nodes, zero, nan), bad == 0, "不符=%d" % bad),
            ("裙边体：门=0（盘面值）真身零设备事件、零分配", bad0 == 0, "事件=%d" % len(g0["events"]))]


def sec_alloc():
    rnd = random.Random(7)
    r = S.rig()
    bad, n = 0, 0
    for v in list(range(0, 300)) + [0x7F, 0x80, 0x81, 0xFF, 0x100, 0x14, 0x15, 0x16, 0x1000, 0x7FFFFFFF, 0x80000000, 0xFFFFFFFF]:
        for entry, cap in ((0x6F0D6B50, 0x80), (0x6F0D6D90, 0x15)):
            eax, g, ok = S.run_chunk(r, v, entry)
            n += 1
            bad += (eax != M.chunk(v, cap) or g != (cap if M.chunk(v, cap) == cap else 0) or not ok)
    seq = [rnd.choice([0, 1, 2, 3, 5, 8, 16, 17, 33, 64, 100, 129, 300, 7]) for _ in range(40)]
    got = S.run_vec_reserve(r, seq)
    exp = M.vec_reserve(seq)
    badv = sum(1 for g, x in zip(got, exp) if (g[0], g[1], g[2], g[3], max(g[5], 0)) != x[:4] + (max(x[4], 0),))
    seq2 = [rnd.choice([0, 1, 4, 6, 8, 9, 16, 31, 96, 128, 200, 511]) for _ in range(40)]
    got, _hdr = S.run_idx_reserve(r, seq2)
    badi = sum(1 for g, x in zip(got, M.idx_reserve(seq2)) if g[1] != x[1])
    return [("数组粒度 FUN_6f0d6b50(cap 0x80)／FUN_6f0d6d90(cap 0x15)：%d 点==模型（n≥cap→写头并返 cap；否则 ≤n 最大 2 幂、下限 1、不写头）" % n,
             bad == 0, "不符=%d" % bad),
            ("C3Vector 数组 reserve FUN_6f0e0490：40 步序列 容量/计数/粒度/新清零数==模型（计数无条件:=n）", badv == 0, "不符=%d" % badv),
            ("u16 索引数组 reserve FUN_6f0de110：40 步 容量==n（不取整）", badi == 0, "不符=%d" % badi)]


def sec_wire():
    rnd = random.Random(9)
    bad, n = 0, 0
    r = std()
    for mode in range(0, 7):
        for cnt in range(0, 15):
            idx = [rnd.randrange(0, 300) for _ in range(cnt)]
            w = M.wire(mode, idx)
            if w is None:            # mode 4 且 count<2：引擎计数式无符号巨数的退化支，不入对拍
                continue
            m, oi, dr = w
            res = S.run_wire(r, mode, cnt, idx, -1)
            em = [x for x in res["events"] if x[0] == "elements"]
            ok = (len(em) == 1 and em[0][1] == m and em[0][2] == dr
                  and [x for x in res["events"] if x[0] == "elements_idx"][0][1] == struct.pack("<%dH" % dr, *oi[:dr])
                  and not any(x[0] == "bucket" for x in res["events"]))
            n += 1
            bad += not ok
    f2 = S.run_wire(r, 3, 3, [5, 6, 7], 2)
    n += 1
    bad += not any(x[0] == "bucket" and x[1] == 2 for x in f2["events"])
    d = S.run_draw_direct(r, 3, 9, list(range(9)), 2)
    d2 = S.run_draw_direct(r, 1, 7, list(range(7)), 0)
    return [("线框展开 FUN_6f705120：mode×count %d 例（含末组不足额：越 count 读以零垫钉死）绘制 mode=1、索引、计数==模型；fwd=−1 不绑桶、fwd=2 绑色类 2" % n,
             bad == 0, "不符=%d" % bad),
            ("FUN_6f705090 直绘支统计：mode 3/count 9 → 桶 +1、图元 +3；mode 1/count 7 → 桶 +1、图元 +0（FUN_6f70a260）",
             d[0] == 1 and d[1] == 3 and d2[0] == 1 and d2[1] == 0, "读数=%s/%s" % (d[:2], d2[:2]))]


def sec_dirty():
    rnd = random.Random(5)
    r = S.rig()
    bad = 0
    for _t in range(80):
        rect = [rnd.randrange(-400, 800) for _ in range(4)]
        if rnd.random() < 0.5:
            rect = [min(rect[0], rect[2]), min(rect[1], rect[3]), max(rect[0], rect[2]), max(rect[1], rect[3])]
        W = rnd.choice([32, 64, 128, 193, 256])
        res = S.run_dirty_blocks(r, W, 4, rect)
        bad += (res["blocks"] != M.dirty_blocks(rect, W >> 2) or not res["esp_ok"])
    for rect in ((16, 32, 48, 64), (0, 0, 0, 0), (17, 1, 33, 47), (767, 767, 768, 768)):
        res = S.run_dirty_blocks(r, 193, 4, rect)
        bad += res["blocks"] != M.dirty_blocks(rect, 193 >> 2)
    seq = [tuple(rnd.randrange(-20, 40) for _ in range(4)) for _ in range(16)]
    res = S.run_tex_dirty(r, seq)
    st = (0, 0, 0, 0, 16, 16)
    badt = 0
    for s, got in zip(seq, res):
        st = M.tex_dirty(st, s)[1:]
        badt += (got[2][0] != 1 or tuple(v & 0xFFFFFFFF for v in got[2][1:5]) != tuple(v & 0xFFFFFFFF for v in st[:4]) or got[1] is False)
    res = S.run_tex_dirty(r, ["full"])
    return [("脏块遍历 FUN_6f742500：80 随机矩形＋4 定向（含负／逆序／越界）块下标序==模型（界=向零取整式）", bad == 0, "不符=%d" % bad),
            ("纹理对象脏矩形 FUN_6f0e38a0→6f0e6bc0：16 步并集==模型；FUN_6f7424c0 恒置 (0,0,16,16)＋需渲旗 1",
             badt == 0 and res[0][2][:5] == [1, 0, 0, 16, 16], "不符=%d" % badt)]


def sec_lut_rowconv():
    rnd = random.Random(11)
    r = S.rig()
    bad, n = 0, 0
    for _t in range(16):
        cols = [bytes(rnd.randrange(256) for _ in range(4)) for _ in range(3)]
        c32 = [int.from_bytes(c, "little") for c in cols]
        cid = rnd.randrange(4)
        res = S.run_lut(r, 0, cid, *c32)
        bad += list(res["rgba"]) != [b for v in M.lut_rgba(*cols) for b in v.to_bytes(4, "little")]
        res = S.run_lut(r, 1, cid, *c32)
        bad += list(res["u16"]) != [b for v in M.lut_u16(*cols) for b in v.to_bytes(2, "little")]
        n += 2
    badr, nr = 0, 0
    for _t in range(12):
        w, h = rnd.randrange(1, 10), rnd.randrange(1, 7)
        src = bytes(rnd.randrange(256) for _ in range(4 * w * h + 12))
        badr += S.run_rowconv(r, 0, src, w, h)["out"] != M.rowconv32(src, w, h)
        src = bytes(rnd.randrange(256) for _ in range(2 * w * h))
        badr += S.run_rowconv(r, 1, src, w, h)["out"] != M.rowconv16(src, w, h)
        nr += 2
    o = S.run_rowconv(r, 0, bytes(range(1, 5)) * 4, 4, 1)["out"][:4].hex()
    o16 = S.run_rowconv(r, 1, struct.pack("<HH", 0x8421, 0x8421), 2, 1)["out"][:4].hex()
    return [("迷雾色 LUT FUN_6f71f040（32bpp→FUN_6f71ef30、16bpp→FUN_6f71ede0）：%d 表 256 项逐字节==模型" % n, bad == 0, "不符=%d" % bad),
            ("GL 行变换 FUN_6f0eb9b0：%d 例逐字节==模型；32bpp=交换字节 0↔2（BGRA→RGBA，01020304→%s）；16bpp=ARGB4444→RGBA8（8421→%s）"
             % (nr, o, o16), badr == 0, "不符=%d" % badr)]


def sec_quad_upload():
    rnd = random.Random(17)
    r = S.rig()
    bad, runs, badu = 0, 0, 0
    for _t in range(24):
        W, H = rnd.choice([(12, 9), (8, 8), (33, 17), (4, 4), (64, 64)])
        recs = [[rnd.randrange(0, 1 << 31) & 0xBFFFFFFF, i, (rnd.randrange(16) << 16), 0] + [rnd.randrange(1 << 32) for _ in range(3)]
                for i in range((W + 1) * (H + 1))]
        col, row = rnd.randrange(W // 4), rnd.randrange(H // 4)
        res = S.run_block_quad(r, W, H, recs, col, row, 0)
        pb, nb = M.block_quad(recs, W, H, col, row)
        runs += 1
        bad += (res["count"] != 64 or [E.bits(v) for v in S.floats(res["pos"])] != pb
                or list(struct.unpack("<192I", res["nrm"])) != nb
                or res["hdr_a"][:2] != [M.round_up(64, 0x15), 64] or res["hdr_b"][:2] != [M.round_up(64, 0x15), 64]
                or res["hdr_a"][3] != 0x15 or res["hdr_b"][3] != 0x15 or res["cascade"] != [] or not res["esp_ok"])
    resc = S.run_block_quad(r, 12, 9, [[1, 2, 3 << 16, 0, 0, 0, 0]] * 130, 2, 1, 1)
    for _t in range(10):
        cnt = rnd.randrange(1, 8)
        pos = [E.bits(rnd.uniform(-4000, 4000)) for _ in range(3 * cnt)]
        nrm = [E.bits(rnd.uniform(-1, 1)) for _ in range(3 * cnt)]
        uv = [E.bits(rnd.uniform(0, 1)) for _ in range(2 * cnt)]
        idx = [rnd.randrange(0, 300) for _ in range(rnd.randrange(1, 10))]
        res = S.run_upload(r, cnt, S.floats(b4(pos)), S.floats(b4(nrm)), S.floats(b4(uv)), (rnd.randrange(0, 6), 0, len(idx), idx), 1)
        vb, ib = M.upload(cnt, pos, nrm, uv, idx)
        badu += (res["eax"] != 1 or res["out"] is None or res["out"][0] != vb or res["out"][1] != ib
                 or res["out"][2:] != (1, 1, 0, 0) or res["bufs"] != [("create", cnt, res["bufs"][0][2], len(idx))])
    res = S.run_upload(r, 2, S.floats(b4([0] * 6)), S.floats(b4([0] * 6)), S.floats(b4([0] * 4)), (3, 0, 2, [0, 1]), 0)
    return [("块级 quad 源 FUN_6f740ac0：%d 轮（4×4 tile×4 角=64 顶点）位置/法线位型与数组头==模型；外环=块+0x34 向" % runs,
             bad == 0, "不符=%d" % bad),
            ("FUN_6f740ac0 旗≠0 → 尾调 FUN_6f740da0(块) 一次", len(resc["cascade"]) == 1 and resc["esp_ok"], "读数=%d 次" % len(resc["cascade"])),
            ("上传体 FUN_6f73f430：10 例 32B 交织 {位置,法线,UV}＋索引==模型；创建 (ECX=2, 顶点数, mode, 索引数)；解锁后 (1,1,0,0)",
             badu == 0, "不符=%d" % badu),
            ("上传体：句柄==0 ∧ 旗==0 → 返 0 不建不传", res["eax"] == 0 and res["out"] is None and res["bufs"] == [], "eax=%d" % res["eax"])]


def sec_block_uv():
    rnd = random.Random(29)
    r = S.rig()
    bad, n, cells, specs = 0, 0, 0, 0
    for _t in range(40):
        W, H = rnd.choice([(12, 9), (8, 8), (5, 6), (33, 17), (4, 4)])
        recs = [[rnd.randrange(0, 1 << 31) & 0xBFFFFFFF, i, (rnd.randrange(16) << 16), 0] + [rnd.randrange(1 << 32) for _ in range(3)]
                for i in range((W + 1) * (H + 1))]
        col, row = rnd.randrange(W // 4), rnd.randrange(H // 4)
        lo30, hi30, lo34, hi34 = col << 2, min((col << 2) + 4, W), row << 2, min((row << 2) + 4, H)
        allc = [(cc, rr) for rr in range(lo34, hi34) for cc in range(lo30, hi30)]
        special = {c_ for c_ in allc if rnd.random() < 0.3}
        bx, by = rnd.choice([(0.0, 0.0), (128.0, -512.0), (-512.0, 1024.5), (1024.5, 0.0)])
        nodes = []
        for _k in range(rnd.randrange(0, 3)):
            cnt = rnd.randrange(0, 5)
            nodes.append(S.make_node(r, cnt, [E.bits(rnd.uniform(-700, 700)) for _ in range(3 * cnt)],
                                     [E.bits(rnd.uniform(-1, 1)) for _ in range(3 * cnt)]))
        res = S.run_block_uv(r, W, H, recs, col, row, bx, by, special, nodes)
        wu, wi = M.block_uv(W, H, col, row, special)
        got_u = [E.bits(v) for v in S.floats(res["uv"])]
        n += 1
        cells += len(allc)
        specs += len(special)
        bad += (got_u != wu or res["idx"] != wi or res["count"] != len(wi) or res["nv"] != 4 * len(allc)
                or not res["esp_ok"] or res["tail"] != 0)
        bad += res["hits"] != allc + allc                      # 谓词两遍：计数控件一遍、UV/索引一遍，均行主序
        for k, nd in enumerate(nodes):
            want_n = M.node_uv([E.bits(v) for v in S.floats(mbytes(r, nd))], bx, by)
            bad += [E.bits(v) for v in S.floats(res["node_uv"][k])] != want_n
    return [("块级槽 UV／索引与节点 UV FUN_6f718400：%d 块（含贴边钳位；格 %d、特殊格 %d）UV 位型、非特殊格索引 {b,b+1,b+2,b+2,b+1,b+3}、"
             "节点 UV=((坐标−块原点)/512)·0.9375+0.0390625==模型；特殊格谓词 FUN_6f72d060 按 (列,行) 两遍行主序" % (n, cells, specs),
             bad == 0, "不符=%d" % bad)]


def mbytes(r, nd):
    cnt = r.m.r32(nd + 0x40)
    return r.m.r(r.m.r32(nd + 0x44), 12 * cnt)


def _face_norm(res):
    out = []
    for e in res["events"]:
        k = e[0]
        if k in ("fmt_a", "fmt_b", "aux"):
            out.append((k,) + tuple(v & 0xFFFFFFFF for v in e[1:]))
        elif k == "bind_block":
            out.append(("bind_block",))
        elif k == "bind_buffer":
            out.append(("bind_buffer", e[1]))
        elif k in ("emit", "bucket"):
            out.append((k, e[1] & 0xFFFFFFFF))
        elif k == "elements":
            out.append(("elements", e[1], e[2]))
        else:
            out.append((k,))
    return out


def sec_cliff_face():
    rnd = random.Random(43)
    bad, n = 0, 0
    tot = dict(slots=0, groups=0, buffered=0)
    for mesh in (0, 1):
        for conv in (0, 1):
            for wc in (0xFFFFFFFF, 2):
                for _t in range(10):
                    r = std()
                    nodes, spec = [], []
                    for _k in range(rnd.randrange(0, 3)):
                        ks = [rnd.randrange(0, 60) for _ in range(rnd.choice([0, 0, 1, 1, 2]))]
                        groups, gspec = [], []
                        for _g in range(rnd.randrange(0, 4)):
                            mode = rnd.choice([3, 4, 5, 1, 2, 6])
                            num = rnd.randrange(0, 10)
                            if mode == 4 and num < 2:
                                num = 2                      # mode 4 且 count<2 的退化支不入本节（sec_wire 单列）
                            idx = [rnd.randrange(0, 300) for _ in range(num)]
                            devbuf = rnd.choice([0, 0, 0, 0x51600000 + 16 * rnd.randrange(8)])
                            groups.append((mode, devbuf, num, idx))
                            if conv:
                                om, oi, oc = M.wire(mode, idx)
                                gspec.append((mode, devbuf, om, oc, oi[:oc]))
                            else:
                                gspec.append((mode, devbuf, mode, num, idx))
                        nv = rnd.randrange(1, 5)
                        pos = [E.bits(rnd.uniform(-9, 9)) for _ in range(3 * nv)]
                        nrm = [E.bits(rnd.uniform(-1, 1)) for _ in range(3 * nv)]
                        uv = None if rnd.random() < 0.3 else [E.bits(rnd.uniform(0, 1)) for _ in range(2 * nv)]
                        nd = S.make_node(r, nv, S.floats(b4(pos)), S.floats(b4(nrm)), slots=[r.tex_value(k) for k in ks],
                                         uv=uv, groups=groups)
                        nodes.append(nd)
                        spec.append(dict(nv=nv, ks=ks, node=nd, uv_ptr=r.m.r32(nd + 0x64), groups=gspec))
                        tot["slots"] += len(ks)
                        tot["groups"] += len(groups)
                        tot["buffered"] += sum(1 for g in groups if g[1])
                    ctx = S.make_ctx(r, **{"0x150": mesh, "0x970": (0x40 if conv else 0x7D91), "0x95c": wc})
                    res = S.run_cliff_face(r, ctx, S.chain(r, nodes))
                    n += 1
                    uploaded = bool(mesh) and not conv
                    want = M.cliff_face(mesh, conv, wc, [dict(nv=sp["nv"], slots=[0] * len(sp["ks"]),
                                                              groups=[g[:4] for g in sp["groups"]]) for sp in spec])
                    ok = _face_norm(res) == want and res["esp_ok"]
                    # 绑定块 {EDX=0, 1, 未写, [值+0xc]=对象, 未写, fmt=2}（FUN_6f704970 只写第 0/1/3/5 dword）；
                    # 槽绑定取该槽纹理值的对象，线框换色绑定取纯色桶（合成 0 号纹理值）的对象
                    slot_objs = iter(E.FAKE_TEX + 0x8000 + 16 * k for sp in spec for k in sp["ks"])
                    bucket_obj = E.FAKE_TEX + 0x8000
                    wbm = []
                    for i_, e_ in enumerate(want):
                        if e_[0] == "bind_block":
                            wbm.append((0, 1, 0, bucket_obj if i_ and want[i_ - 1][0] == "bucket" else next(slot_objs), 0, 2))
                    ok = ok and [x[1] for x in res["mem"] if x[0] == "bind_block_mem"] == wbm
                    em = [x for x in res["events"] if x[0] == "emit"]
                    em_spec = [sp for sp in spec for _k in range(len(sp["ks"]))
                               if any(not (uploaded and g[1]) for g in sp["groups"])]      # 每个发射过的槽一次
                    # 发射实参 (顶点数, 位置, 12, 法线, 12, 色 0/0, 蒙皮 0/0, UV0=槽+0x10, 8|0, UV1 0/0)；
                    # FUN_6f0e35b0 置空规则：属性指针为 0 时其步长一并清 0（0x6f0e35f6..3602）
                    ok = ok and len(em) == len(em_spec) and all(
                        (x[1], x[3], x[5], x[6], x[7], x[8], x[9], x[11], x[12], x[13])
                        == (sp["nv"], 12, 12, 0, 0, 0, 0, 8 if sp["uv_ptr"] else 0, 0, 0)
                        and x[2] == r.m.r32(sp["node"] + 0x44) and x[4] == r.m.r32(sp["node"] + 0x54) and x[10] == sp["uv_ptr"]
                        for x, sp in zip(em, em_spec))
                    want_i = [g[4] for sp in spec if sp["ks"] for _k in sp["ks"]
                              for g in sp["groups"] if not (uploaded and g[1])]      # 组循环在槽循环之内：无槽的节点零绘制
                    ok = ok and [list(S.u16s(x[1])) for x in res["mem"] if x[0] == "elements_idx"] == want_i
                    bad += not ok
    return [("cliff 纹理面 FUN_6f736c20：%d 例（ctx+0x150 两值×conv 两值×ctx+0x95c 两值；槽 %d、组 %d、其中有句柄 %d）事件序、"
             "槽绑定块、发射实参（含指针为 0 步长清 0）、索引内容==模型；已上传=(ctx+0x150≠0)∧conv==0，有句柄组只绑缓冲不发射" % (
                 n, tot["slots"], tot["groups"], tot["buffered"]), bad == 0, "不符=%d" % bad)]


DBR = []


def sec_dispatch():
    r = S.rig()
    bad, n = 0, 0
    for dirty in [0, 1, 2, 3, 4, 5, 6, 7, 0x10, 0x20, 0x40, 0x80, 0xFF, 0x100, 0x200, 0x400, 0x8000, 0x8001, 0xFFFF, 0x7FFF, 0x1F, 0xE6, 0x2A]:
        for f4e in (0, 1, 2, 3):
            for lf in (0, 1):
                res = S.run_dispatch(r, dirty, f4e, lf)
                seq, d = M.dispatch(dirty, f4e & 2, lf)
                n += 1
                bad += (res["calls"] != seq or res["dirty_after"] != d or not res["esp_ok"])
    res0 = S.run_dispatch(r, 1, 3, 0)
    res1 = S.run_dispatch(r, 1, 3, 1)
    badr = 0
    DBR.clear()
    r2 = std()                       # 独立台：上一节的分派替身挂着 FUN_6f73f750，会让真身不执行
    for mesh in (0, 1):
        res = S.run_replace_post(r2, mesh, [1, 0, 1])
        DBR.append((mesh, res))
        up = [x for x in res["calls"] if x[0] == "FUN_6f73f430"]
        ents = res["entries"]
        badr += ([x[0] for x in res["calls"][:3]] != ["FUN_6f742080", "FUN_6f73f610", "FUN_6f742080"]
                 or [x[1] for x in res["calls"][:3]] != ents or not res["esp_ok"]
                 or (mesh == 0 and up) or (mesh == 1 and (len(up) != 6 or any(x[3] != 0 or x[1] not in res["nodes"] for x in up)))
                 or (mesh == 0 and res["eax"] != 0) or (mesh == 1 and res["eax"] != 3))
    return [("脏位分派 FUN_6f721a50：%d 例（脏位×已建门×装载旗）调用序与清位==模型；bit0 支序=741770→73f750→718400→7160f0→7178d0（后三经尾跳 thunk）" % n,
             bad == 0, "不符=%d" % bad),
            ("分派 bit0 支在装载旗两值下调用序相同（741d90 只在 0x8000 支）", res0["calls"] == res1["calls"], ""),
            ("重放置 FUN_6f73f750→FUN_6f73f580：条目 +0x10 bit0 选 742080/73f610、旗=0；ctx+0x150=0 不上传（返 0）、=1 逐条目逐节点逐组 FUN_6f73f430(…,0)（3 条目×2 组，返条目数 3）",
             badr == 0, "不符=%d 读数=%s" % (badr, [(m_, x["eax"], [c[:2] for c in x["calls"]]) for m_, x in DBR]) if badr else "")]
