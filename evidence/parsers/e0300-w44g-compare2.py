#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44g-compare2.py v1 — 世界渲染 w44⑦ 取证窗「手写模型 × 真实字节执行」对拍之二（E-0300 增补九）。

迷雾填充／回退门／迷雾投影 pass／灯格取点／GL 上传参数与纹理创建／任务书 Q6（边界角法线缺省槽、矩形层号无钳位、世界→格 −1）。
约定同 e0300-w44g-compare.py：每节返回 (标签, 是否全符, 读数文本) 三元组列表。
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
C1 = _load("e0300-w44g-compare")


def _std():
    return C1.std()


def sec_fallback():
    bad, n = 0, 0
    r = S.rig()
    for lf in (0, 1):
        for sub in (0, 1, 2, 3):
            for objc in (0, 1):
                for f in range(0, 0x800):
                    res = S.run_fallback_gate(r, f, sub, 0, objc, lf)
                    n += 1
                    bad += ((res["drawn"] == 1) != M.fallback(f, sub, objc == 0, lf)) or not res["esp_ok"]
    return [("回退门 FUN_6f737400：%d 例（旗 0..0x7ff×子模式×类号匹配×装载旗）是否绘制==模型" % n, bad == 0, "不符=%d" % bad)]


def sec_fog_fill():
    rnd = random.Random(37)
    bad, n = 0, 0
    r = S.rig()
    for setting in (0, 1):
        for boundary in (0, 1):
            for _t in range(10):
                W = rnd.choice([4, 8, 24, 193])
                col, row = rnd.randrange(W // 4), rnd.randrange(W // 4)
                wy0 = rnd.randrange(0, row * 16 + 1)
                wx0 = rnd.randrange(0, col * 16 + 1)
                blk = (col, row, wx0, wy0, col * 16 + 16 + rnd.randrange(0, 40), row * 16 + 16 + rnd.randrange(0, 40))
                rows_a = (row + 1) * 16 + rnd.randrange(0, 5)
                A = [rnd.choice([0, 0, 0x10, 0x11, 0x20, 0x31, 0x12]) for _ in range(rows_a * 4 * W)]
                pb = blk[4] - blk[2]
                rows_b = row * 16 + 16 - wy0 + rnd.randrange(0, 5)
                B = [rnd.randrange(256) for _ in range(rows_b * pb)]
                LR = [rnd.randrange(1 << 32) for _ in range(512)]       # 512 项＝表号 0／1 两表（边界半区即表 1）
                LU = [rnd.randrange(1 << 16) for _ in range(512)]
                res = S.run_fog_fill(r, setting, boundary, blk, [A[i * 4 * W:(i + 1) * 4 * W] for i in range(rows_a)],
                                     [B[i * pb:(i + 1) * pb] for i in range(rows_b)], LR, LU, W)
                want = M.fog_fill(setting, boundary, blk, A, B, LR, LU, W)
                n += 1
                # H＝暂存区指针：32bpp＝[ctx+0x220]（dword 数组）、16bpp＝[ctx+0x230]（u16 数组）
                bad += (res["out"] != want[2] or res["Wp"] != want[0] or res["rec0"] != col or not res["esp_ok"]
                        or res["H"] != r.m.r32(res["ctx"] + (0x230 if setting else 0x220)))
    # 构建旗 ctx+0x298≠0：填充体早退，暂存区保持 reserve 后的零（创建期上传空白的来源）
    blk = (1, 1, 0, 0, 40, 40)
    z = [0] * 256
    e0 = S.run_fog_fill(r, 0, 0, blk, [z] * 48, [z] * 48, z, z, 8, build=1)
    e1 = S.run_fog_fill(r, 1, 0, blk, [z] * 48, [z] * 48, z, z, 8, build=1)
    okb = (e0["out"] == bytes(1024) and e0["Wp"] == 0x40 and e1["out"] == bytes(512) and e1["Wp"] == 0x20
           and e0["hdr_dw"][1] == 0x100 and e0["hdr_dw"][2] != 0 and e1["hdr_u16"][1] == 0x100 and e1["hdr_u16"][2] != 0)
    # 16bpp 暂存数组头：容量<0x100 或计数<0x100 → 按粒度取整扩到 ≥0x100、计数:=0x100；否则只写计数
    hd = {}
    for name, hdr in (("gran0x40", (0, 0, 0, 0x40)), ("gran0", (0, 0, 0, 0)), ("big", None)):
        rr = S.rig()
        if hdr is None:
            hdr = (0x200, 0x180, rr.m.alloc(0x400), 8)         # 既有大缓冲：不扩容
        hd[name] = tuple(S.run_fog_fill(rr, 1, 0, blk, [z] * 48, [z] * 48, z, z, 8, u16_hdr=hdr)["hdr_u16"][:2])
    okh = hd == {"gran0x40": (0x100, 0x100), "gran0": (0x100, 0x100), "big": (0x200, 0x100)}
    return [("迷雾填充 FUN_6f727210（回调 0x6f743e80 stage 1）：16×16 texel=LUT[脏窗字节 + 0x100·(边界旗∧(网格字节&0x10))]，%d 例"
             "（设置两值×边界旗两值×窗原点/行距/网格随机；LUT 512 项＝表 0／表 1）逐字节==模型；行字节 0x40(32bpp)/0x20(16bpp)" % n, bad == 0, "不符=%d" % bad),
            ("构建旗 ctx+0x298≠0 → 填充体早退：暂存区＝reserve 后的零（32bpp 1024B／16bpp 512B），行字节照写", okb,
             "读数=%s/%s 头=%s/%s" % (len(e0["out"]), len(e1["out"]), e0["hdr_dw"], e1["hdr_u16"])),
            ("16bpp 暂存数组 reserve（FUN_6f0d6b50 粒度＋FUN_6f0de110）：头 (0,0,·,0x40)→容量 0x100；(0,0,·,0)→粒度体写头 0x80、容量 0x100；"
             "(0x200,0x180)→不动容量只写计数 0x100", okh, "读数=%s" % (hd,))]

def sec_fog_pass():
    quad = ([0, 0, 5, 128, 0, 5, 0, 128, 5, 128, 128, 5], [0, 0, 1] * 4, [0, 0, 1, 0, 0, 1, 1, 1], [0, 1, 2, 2, 1, 3])
    bad = 0
    for fl, a, b, c, want_fb, want_pass in ((0x7D91, 1, 1, 0, (0, 0), True), (0x7D91, 1, 1, 2, (0, 2), True),
                                            (0x7D91, 0, 1, 0, (0, 0), False), (0x7D91, 1, 0, 0, None, True),
                                            (0x7C91, 1, 1, 0, None, True), (0xFD91, 1, 1, 0, (0, 0), True),
                                            (0x7D91 & ~0x80, 1, 1, 0, None, False), (0xFD91 & ~0x80, 1, 1, 0, None, False)):
        r = _std()
        n1 = S.make_node(r, 3, [1, 2, 3, 10, 20, 30, 100, 200, 300], [0, 0, 2, 3, 0, 4, 0, 0, 0], uv=[0.1, 0.2, 0.3, 0.4, 0.5, 0.6],
                         groups=[(3, 0, 3, [0, 1, 2]), (4, 0, 3, [0, 1, 2])])
        n2 = S.make_node(r, 2, [-5, -6, -7, 0.5, 0.25, -0.125], [1, 1, 1, 0, 0, 0], uv=[0.7, 0.8, 0.9, 1.0], groups=[(3, 0, 3, [0, 1, 0])])
        res = S.run_fog_pass(r, fl, a, b, c, quad, [n1, n2])
        kinds = [x[0] for x in res["events"]]
        fb = tuple(res["fallback"]) if res["fallback"] else None
        ok = fb == ((want_fb,) if want_fb else None) and (len(kinds) > 0) == want_pass
        if want_pass:
            want = ["fmt_a", "fmt_b", "bind_block", "aux", "emit", "elements", "draw", "submit_end", "end_batch",
                    "emit", "elements", "draw", "submit_end", "elements", "draw", "submit_end", "end_batch",
                    "emit", "elements", "draw", "submit_end", "end_batch"]
            ok = ok and kinds == want
            em = [x for x in res["events"] if x[0] == "emit"]
            ok = ok and [x[1] for x in em] == [4, 3, 2]
            ok = ok and all((x[3], x[5], x[6], x[9], x[11], x[13]) == (12, 12, 0, 0, 8, 0) for x in em)
            el = [x for x in res["events"] if x[0] == "elements"]
            ok = ok and [(x[1], x[2]) for x in el] == [(3, 6), (3, 3), (4, 3), (3, 3)]
            bm = [x[1] for x in res["mem"] if x[0] == "bind_block_mem"]
            ok = ok and bm == [(0, 1, 0, res["texobj"], 0, 2)]
            uv = [x[1] for x in res["mem"] if x[0] == "emit_uv"]
            ok = ok and len(uv) == 3 and uv[0] == struct.pack("<8f", 0, 0, 1, 0, 0, 1, 1, 1)
            ok = ok and [x[1] for x in res["mem"] if x[0] == "elements_idx"][0] == struct.pack("<6H", 0, 1, 2, 2, 1, 3)
        bad += not ok
    return [("迷雾投影 pass FUN_6f737620→6f737500：8 组（旗 0x80/0x100/0x8000×投影旗×回退旗×回退模式）回退调用 (0,c)／pass 是否执行／设备事件序与实参==判读",
             bad == 0, "不符=%d" % bad)]


def sec_light():
    r = S.rig()
    res = S.run_light_point(r, 10.0, 20.0, 100.0, 300.0, 0x11223344)
    want = M.light_point(10.0, 20.0, 100.0, 300.0, 256.0)
    got = tuple(E.bits(v) for v in res["direct"][:3])
    res2 = S.run_light_point(r, -3000.5, 4500.25, 768.0, -1024.0, 7)
    want2 = M.light_point(-3000.5, 4500.25, 768.0, -1024.0, 256.0)
    got2 = tuple(E.bits(v) for v in res2["direct"][:3])
    ok = (got == want and res["light"] == [(8, res["direct"][0], res["direct"][1], res["direct"][2])] and res["direct"][3] == 0x11223344
          and got2 == want2 and res2["direct"][3] == 7 and res["esp_ok"] and res2["esp_ok"])
    return [("逐块灯格取点 FUN_6f73a830→6f726500→6f0cc650(ECX=8, 栈=块原点 xy+(256.0,256.0), z=(块+0x44+块+0x40)·0.5)；出参色=块+0x48 原样",
             ok, "位型读数=%s／%s" % ([hex(v) for v in got], [hex(v) for v in got2]))]


def sec_gl():
    bad, n = 0, 0
    for lod in (0, 2):
        for ext in (0, 1):
            for cap in (0, 1):
                r = S.rig()
                S.make_gl_device(r, cap16=cap, ext=ext, lod=lod)
                for fl in range(0, 0x40):
                    for (w, h) in ((64, 32), (16, 16), (1, 1), (5, 3)):
                        sel = 1 if (fl & 0x20) else 0
                        ww = 64 if sel else w
                        res = S.run_tex_upload(r, ww, h, sel, fl)
                        mag, mn, ws, wt, img, _, _ = M.tex_params(fl, ww, h, sel, ext, cap, lod)
                        tips = [(a[1], a[2]) for nm, a, ex in res["gl"] if nm == "glTexParameteri"]
                        imgs = [(a[1], a[2], a[3], a[4]) for nm, a, ex in res["gl"] if nm == "glTexImage2D"]
                        rl = [a[1] for nm, a, ex in res["gl"] if nm == "glPixelStorei"]
                        px = [ex for nm, a, ex in res["gl"] if nm == "glTexImage2D"]
                        n += 1
                        bad += (tips != [(0x2800, mag), (0x2801, mn), (0x2802, ws), (0x2803, wt)] or imgs != img
                                # GL_UNPACK_ROW_LENGTH＝回调报告的行字节数 W（纯色回调恒 w·4）>>2（32bpp）／>>1（16bpp）
                                or rl != [(i[2] * 4) >> (1 if sel else 2) for i in img]
                                or [(a[6], a[7]) for nm, a, ex in res["gl"] if nm == "glTexImage2D"] != [(0x1908, 0x1401)] * len(img)
                                or not res["esp_ok"] or res["eax"] != 1
                                or res["texobj"][0] != 0 or res["texobj"][5:7] != [ww, h])
                        if sel:      # 16bpp：回调源 4 字节/像素，行变换按 ARGB4444 解包每 2 字节
                            want_px = M.rowconv16(struct.pack("<I", 0x80402010)[:2], 1, 1)[:4]
                        else:
                            want_px = bytes((0x40, 0x20, 0x10, 0x80))
                        # 首层高为 0（mip 起始层 ≥2 且纹理高 <4）时该次上传零像素，无从验像素
                        bad += img[0][3] != 0 and px[0][:4] != want_px
    r = S.rig()
    S.make_gl_device(r)
    solid = {}
    for color in (0xFFFF0000, 0xFF0000FF, 0xFFFFFFFF, 0xFF00FF00, 0xFF00FFFF, 0xFF6F2583):
        res = S.run_solid_create(r, color)
        px = [ex for nm, a, ex in res["gl"] if nm == "glTexImage2D"][0]
        tip = ["%x=%x" % (a[1], a[2]) for nm, a, ex in res["gl"] if nm == "glTexParameteri"]
        img = ["%x/%d/%d" % (a[2], a[3], a[4]) for nm, a, ex in res["gl"] if nm == "glTexImage2D"]
        to = res["texobj"]
        solid["%08x" % color] = (px[:4].hex(), tip, img, to[5], to[6], to[7], hex(to[8]), hex(to[9]), res["eax"] == 1)
    exp_px = {"ffff0000": "ff0000ff", "ff0000ff": "0000ffff", "ffffffff": "ffffffff", "ff00ff00": "00ff00ff",
              "ff00ffff": "00ffffff", "ff6f2583": "6f2583ff"}
    bads = sum(1 for c, v in solid.items() if v[0] != exp_px[c] or v[1] != ["2800=2601", "2801=2601", "2802=2900", "2803=2900"]
               or v[2] != ["1908/8/8"] or v[3] != 8 or v[4] != 8 or v[5] != 0 or not v[8]
               or v[6] != hex(int(c, 16) & 0xFFFFFFC1 | 1) or v[7] != "0x" + c)
    rnd2 = random.Random(23)
    A = [rnd2.randrange(256) for _ in range(64 * 64)]
    B = [rnd2.randrange(256) for _ in range(64 * 64)]
    LR = [rnd2.randrange(1 << 32) for _ in range(512)]
    LU = [rnd2.randrange(1 << 16) for _ in range(512)]
    cre = {}
    for setting in (0, 1):
        for ext in (0, 1):
            r = S.rig()
            S.make_gl_device(r, ext=ext)
            res = S.run_fog_create(r, setting, 1, (1, 1, 0, 0, 40, 40), [A[i * 64:(i + 1) * 64] for i in range(64)],
                                  [B[i * 64:(i + 1) * 64] for i in range(64)], LR, LU, nblocks=3, W=16)
            tips = [a[2] for nm, a, ex in res["gl"] if nm == "glTexParameteri"][:4]
            img = [(a[2], a[3], a[4], a[7], a[8]) for nm, a, ex in res["gl"] if nm == "glTexImage2D"]
            px0 = [ex for nm, a, ex in res["gl"] if nm == "glTexImage2D"][0]
            recs = res["recs"]
            cre[(setting, ext)] = dict(
                eax=res["eax"], count=res["count"], tips=["%x" % v for v in tips],
                img=[("%x" % a, b, c, "%x" % d, "%x" % e_) for a, b, c, d, e_ in img], blank=(px0 == bytes(1024)),
                to=["%x" % v for v in recs[0][1][:14]], cols=[rr[0][:2] for rr in recs], back=[rr[2] for rr in recs],
                ngl=len(res["gl"]), build=res["build_flag"])
    okc = all(v["eax"] == 3 and v["count"] == 3 and v["blank"] and all(v["back"]) and v["build"] == 0
              and v["cols"] == [[1, 1], [2, 1], [3, 1]] and v["to"][0] == "0"
              and v["to"][5:8] == ["10", "10", "%x" % s_] and v["to"][8] == ("21" if s_ else "1")
              and v["to"][10] == "6f743e80" and v["tips"][:2] == ["2601", "2601"]
              and v["tips"][2:] == (["812f", "812f"] if e_ else ["2900", "2900"])
              and v["img"][0][1:4] == (16, 16, "1401") and len(v["img"]) == 3      # 每块 1 次（单层）
              and v["img"][0][0] == ("8056" if s_ else "1908") and v["ngl"] == 24
              for (s_, e_), v in cre.items())
    return [("纹理上传参数 FUN_6f0eb600：%d 例（旗标 0..0x3f×尺寸×mip 偏移×扩展位×能力位）mag/min/wrapS/wrapT/各级(层,内部格式,宽,高)/行宽/GL 格式类型==模型；32bpp 像素=交换字节 0↔2、16bpp=ARGB4444 解包"
             % n, bad == 0, "不符=%d" % bad),
           ("纯色纹理 FUN_6f0d1200：8×8、GL_RGBA(0x1908)/UNSIGNED_BYTE、LINEAR/LINEAR、双轴 GL_CLAMP(0x2900)、单层；旗标=(色&~0x3e)|1；像素=色 dword 经行变换 ⇒ 通道命名 0xAARRGGBB（GL R=位 16..23）",
             bads == 0, "读数=%s" % {c: v[0] for c, v in solid.items()}),
           ("迷雾贴图创建 FUN_6f72abd0→设备槽 42（FUN_6f0ebab0→FUN_6f0e6980→构造 FUN_6f0e45d0→槽 14 视口门→槽 0 上传）：每块 16×16；对象 {需渲=0(上传后),宽高 16,格式=设置≠0,旗标=1|(设置&1)<<5,上下文=记录,回调=0x6f743e80}；创建期上传空白像素（ctx+0x298 构建旗）；GL 参数按设置/扩展位",
             okc, "读数=%s" % {"%d/%d" % k: (v["tips"], v["img"][0], v["blank"], v["to"][5:11]) for k, v in cre.items()})]


def sec_q6():
    """任务书 Q6：边界角法线缺省槽（零载荷→FUN_6f72c2f0 实际写出位型）、矩形层号无钳位、世界→格 −1 的读址。"""
    out = []
    r = S.rig()
    m = r.m
    io_, hp, np_, pay = m.alloc(16), m.alloc(16), m.alloc(16), m.alloc(64)
    m.wf(io_, 64.0, 64.0, 7.0)
    m.wf(hp, 10.0, 20.0, 30.0, 40.0)
    m.wf(np_, 1.0, 2.0, 3.0)
    m.w(pay, bytes(48))
    m.call(0x6F72C2F0, args=(io_, hp, 1, np_, pay), ecx=0)
    zero_payload = ["%x" % v for v in m.r32(np_, 3)]
    m.wf(np_, 1.0, 2.0, 3.0)
    m.w(pay, struct.pack("<12f", *([1.0, 0.0, 0.0] * 4)))
    m.call(0x6F72C2F0, args=(io_, hp, 1, np_, pay), ecx=0)
    unit_x = ["%x" % v for v in m.r32(np_, 3)]
    m.wf(np_, 1.0, 2.0, 3.0)
    m.w(pay, bytes(48))
    m.call(0x6F72C2F0, args=(io_, hp, 0, np_, pay), ecx=0)
    nosnap = ["%x" % v for v in m.r32(np_, 3)]
    out.append(("边界角法线缺省槽：FUN_6f72c2f0 在四角载荷全零且近角吸附时实际写出的法线位型=%s（对照：载荷=(1,0,0)×4→%s；不吸附→出参不变 %s）"
                % (zero_payload, unit_x, nosnap), zero_payload == ["ffc00000"] * 3 and unit_x == ["3f800000", "0", "0"]
                and nosnap == ["%x" % E.bits(v) for v in (1.0, 2.0, 3.0)], ""))
    r = S.rig()
    m = r.m
    W, H = 4, 4
    c = m.alloc(0x1000)
    m.w32(c + 0xb4, W)
    m.w32(c + 0xb8, H)
    rp = m.alloc(0x1c * ((W + 1) * (H + 1) + 80))
    m.w32(c + 0xe4, rp)
    for i in range((W + 1) * (H + 1)):
        m.w(rp + 0x1c * i + 10, bytes([(3 if i != (W + 1) * H + W else 7), 0]))
    mn, mx = m.alloc(4), m.alloc(4)
    got = {}
    for col, row in ((0, 0), (2, 2), (3, 3), (4, 4), (5, 1), (6, 6)):     # 栈参序=(列, 行, &min, &max)（执行读数定名）
        m.w32(mn, 0xEEEEEEEE)
        m.w32(mx, 0xEEEEEEEE)
        m.call(0x6F7262B0, args=(col, row, mn, mx), ecx=c, edx=col)
        got["%d,%d" % (col, row)] = (m.r32(mn), m.r32(mx))
    okq = (got["0,0"] == (3, 3) and got["2,2"] == (3, 3) and got["3,3"] == (3, 7) and got["4,4"] == (0, 7)
           and got["5,1"] == (3, 3) and got["6,6"] == (0, 0))
    out.append(("矩形层号扫描 FUN_6f7262b0 无钳位（记录 5×5、仅 (列4,行4) 层=7、其余=3、界外内存=0）：问 (列,行)→(min,max) 读数=%s——末角 (4,4) 的 +1 邻角读越记录数组（下标 25/30/31）"
                % (got,), okq, ""))
    r = S.rig()
    m = r.m
    W, H = 8, 8
    c = m.alloc(0x1000)
    m.w32(c + 0xb4, W)
    m.w32(c + 0xb8, H)
    base = m.alloc(0x1c * 400)
    m.w32(c + 0xe4, base)
    read = []
    r.hook(0x6F722900, 1, lambda mm, ab: (1, 0xFFFFFFFF))
    r.hook(0x6F7279D0, 4, lambda mm, ab: (read.append((mm.r32(ab), mm.r32(ab + 4), (mm.r32(ab + 8) - base) // 0x1c, mm.r32(ab + 12))), (4, 0))[1])
    r.hook(0x6F714520, 5, lambda mm, ab: (5, 0))
    node = S.make_node(r, 1, [1.0, 1.0, 1.0], [0.0, 0.0, 1.0])
    ent = m.alloc(0x24)
    m.w32(ent + 0x1c, node)
    m.call(0x6F714650, args=(ent, 1), ecx=c)
    inb = len(read) == 4 and all(0 <= x[2] < (W + 1) * (H + 1) for x in read)
    out.append(("FUN_6f714650 对世界→格 −1：替身令 FUN_6f722900 返 −1，实际送到 FUN_6f7279d0 的四角 (列,行,记录下标,旗)=%s（记录 81 条；下标全部在界内=%s）"
                % (read, inb), len(read) == 4, ""))
    return out
