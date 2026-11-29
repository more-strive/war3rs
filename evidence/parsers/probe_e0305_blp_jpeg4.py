# probe v2  2026-11-29  E-0305 BLP JPEG 路四分量分量序：原序 (B,G,R,A)——E-0235 刀4「Adobe CMYK」读法勘误
# 前置：MPQ read_file 骨架复用 probe_e0023_blp_census.py / probe_e0006_decrypt.Crypt（已真档验证路径）；
#       基线 JPEG 解码为本探针自带的纯 numpy 实现（全分量 1×1 采样；逐块 Huffman→反量化→浮点 IDCT）。
# 用法: python -I probe_e0305_blp_jpeg4.py <corpus_dir> <out_summary.txt> [--series <flash-series.json>]... [--no-census]
#       --series 可重复：每份序列按其 role（pre-fix／post-fix）断言。
import hashlib
import json
import os
import struct
import sys
import zlib

import numpy as np

sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0006_decrypt import Crypt  # noqa: E402

ARCHIVE_POS = 0
CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]  # 生效链优先序（E-0130：后档胜出）
OUT = []
CHECKS = [0, 0]


def emit(s=""):
    OUT.append(s)


def check(ok, label):
    CHECKS[0 if ok else 1] += 1
    emit("  [%s] %s" % ("PASS" if ok else "FAIL", label))
    return ok


def sha256(b):
    return hashlib.sha256(b).hexdigest()


def base_name(name):
    p = name.rsplit(":", 1)[-1]
    return p.rsplit("\\", 1)[-1]


class Arch:
    def __init__(self, path):
        self.f = open(path, "rb")
        hdr = self.f.read(0x20)
        _, _, _, _, shift, hpos, bpos, hs, bc = struct.unpack("<4sIIHHIIII", hdr)
        self.sector = 0x200 << shift
        self.hs = hs
        self.c = Crypt()
        self.f.seek(hpos)
        hb = bytearray(self.f.read(hs * 16))
        self.c.decrypt(hb, self.c.hash_string(b"(hash table)", 3))
        self.f.seek(bpos)
        bb = bytearray(self.f.read(bc * 16))
        self.c.decrypt(bb, self.c.hash_string(b"(block table)", 3))
        self.bb = bb
        self.hb = hb

    def find(self, nb):
        n0, n1, n2 = (self.c.hash_string(nb, t) for t in (0, 1, 2))
        idx = n0 & (self.hs - 1)
        start = idx
        while True:
            e1, e2, lp, bi = struct.unpack_from("<4I", self.hb, idx * 16)
            if bi == 0xFFFFFFFF:
                return None
            if e1 == n1 and e2 == n2 and bi != 0xFFFFFFFE:
                return bi
            idx = (idx + 1) & (self.hs - 1)
            if idx == start:
                return None

    def read_file(self, name):
        bi = self.find(name if isinstance(name, bytes) else name.encode("latin-1"))
        if bi is None:
            return None, "MISSING"
        off, d4, d8, fl = struct.unpack_from("<4I", self.bb, bi * 16)
        if fl & 0xFF00 == 0:
            self.f.seek(off)
            return self.f.read(d8), fl
        n = (d8 + self.sector - 1) // self.sector
        key = self.c.hash_string(base_name((name if isinstance(name, str) else name.decode("latin-1"))).encode("latin-1"), 3)
        if fl & 0x20000:
            key = (((off - ARCHIVE_POS) + key) ^ d8) & 0xFFFFFFFF
        self.f.seek(off)
        raw = bytearray(self.f.read(d4))
        tr = raw[: 4 * (n + 1)]
        if fl & 0x10000:
            self.c.decrypt(tr, (key - 1) & 0xFFFFFFFF)
        table = struct.unpack("<%dI" % (n + 1), tr)
        out = bytearray()
        for k in range(n):
            data = bytes(raw[table[k]: table[k + 1]])
            if fl & 0x10000:
                data = bytearray(data)
                self.c.decrypt(data, (key + k) & 0xFFFFFFFF)
            real = self.sector
            if k == n - 1:
                tail = d8 & (self.sector - 1)
                if tail:
                    real = tail
            if len(data) == real:
                out += data
                continue
            if data[0] == 0x02:
                out += zlib.decompress(bytes(data[1:]))
            else:
                return None, "MARKER_%#x" % data[0]
        return bytes(out), fl


# ───────────────────────── BLP1 ─────────────────────────
def blp_header(d):
    assert d[:4] == b"BLP1", "magic"
    kind, ad, w, h, tag, gate = struct.unpack_from("<6I", d, 4)
    offs = struct.unpack_from("<16I", d, 0x1C)
    lens = struct.unpack_from("<16I", d, 0x5C)
    return dict(kind=kind, ad=ad, w=w, h=h, tag=tag, gate=gate, offs=offs, lens=lens)


def palette_mip0(d):
    """调色板路（kind=1）mip0：返回 (BGR float32 HxWx3, alpha uint8 HxW or None)。调色板 256×4B @0x9C（B,G,R,A 序）。"""
    hd = blp_header(d)
    assert hd["kind"] == 1
    n = hd["w"] * hd["h"]
    pal = np.frombuffer(d[0x9C:0x9C + 1024], np.uint8).reshape(256, 4)
    seg = d[hd["offs"][0]: hd["offs"][0] + hd["lens"][0]]
    idx = np.frombuffer(seg[:n], np.uint8)
    alpha = None
    if hd["ad"] == 8 and hd["tag"] in (3, 4):
        alpha = np.frombuffer(seg[n:n * 2], np.uint8).reshape(hd["h"], hd["w"])
    bgr = pal[idx][:, :3].reshape(hd["h"], hd["w"], 3).astype(np.float32)
    return bgr, alpha


def jpeg_stream(d, mip=0):
    """JPEG 路（kind=0）拼合流：共享头 @0xA0（长 @0x9C）＋段（E-0051 定案布局）。"""
    hd = blp_header(d)
    assert hd["kind"] == 0
    hlen = struct.unpack_from("<I", d, 0x9C)[0]
    off, ln = hd["offs"][mip], hd["lens"][mip]
    return d[0xA0: 0xA0 + hlen] + d[off: off + ln]


def jpeg_markers(stream):
    """SOS 前的标记表：返回 (markers[list of (marker, len)], sof dict, adobe transform or None, entropy_start)."""
    assert stream[:2] == b"\xff\xd8", "SOI"
    pos = 2
    markers = []
    sof = None
    adobe = None
    dri = 0
    while True:
        assert stream[pos] == 0xFF, "marker expected at %d" % pos
        m = stream[pos + 1]
        if m == 0xFF:
            pos += 1
            continue
        if m == 0xD8:
            pos += 2
            continue
        ln = struct.unpack_from(">H", stream, pos + 2)[0]
        seg = stream[pos + 4: pos + 2 + ln]
        markers.append((m, ln))
        if m == 0xDA:
            return markers, sof, adobe, dri, pos + 2 + ln
        if 0xC0 <= m <= 0xCF and m not in (0xC4, 0xC8, 0xCC):
            nf = seg[5]
            sof = dict(marker=m, precision=seg[0], h=struct.unpack_from(">H", seg, 1)[0],
                       w=struct.unpack_from(">H", seg, 3)[0], nf=nf,
                       comps=[(seg[6 + 3 * i], seg[7 + 3 * i] >> 4, seg[7 + 3 * i] & 15, seg[8 + 3 * i]) for i in range(nf)])
        if m == 0xEE and seg[:5] == b"Adobe":
            adobe = seg[11]
        if m == 0xDD:
            dri = struct.unpack_from(">H", seg, 0)[0]
        pos += 2 + ln


ZIGZAG = [0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7,
          14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31,
          39, 46, 53, 60, 61, 54, 47, 55, 62, 63]


def _huff_table(counts, syms):
    table = {}
    code = 0
    k = 0
    for n in range(1, 17):
        for _ in range(counts[n - 1]):
            table[(n, code)] = syms[k]
            k += 1
            code += 1
        code <<= 1
    return table


def jpeg_baseline_planes(stream):
    """基线顺序 JPEG → 逐分量平面（uint8 HxW）。全部量程＝图像尺寸（要求全分量 1×1 采样）。
    逐块 Huffman 解码 → 反量化 → 浮点 IDCT（±1 LSB 内；对拍量级远大于此）。"""
    pos = 2
    qt = {}
    huf = {}
    sof = None
    dri = 0
    while True:
        assert stream[pos] == 0xFF
        m = stream[pos + 1]
        if m == 0xFF:
            pos += 1
            continue
        if m == 0xD8:
            pos += 2
            continue
        ln = struct.unpack_from(">H", stream, pos + 2)[0]
        seg = stream[pos + 4: pos + 2 + ln]
        if m == 0xDA:
            ns = seg[0]
            scan = [(seg[1 + 2 * i], seg[2 + 2 * i] >> 4, seg[2 + 2 * i] & 15) for i in range(ns)]
            pos += 2 + ln
            break
        if m == 0xDB:
            k = 0
            while k < len(seg):
                pq, tq = seg[k] >> 4, seg[k] & 15
                k += 1
                if pq == 0:
                    qt[tq] = np.frombuffer(seg[k:k + 64], np.uint8).astype(np.float64)
                    k += 64
                else:
                    qt[tq] = np.array(struct.unpack_from(">64H", seg, k), np.float64)
                    k += 128
        elif m == 0xC4:
            k = 0
            while k < len(seg):
                tc, th = seg[k] >> 4, seg[k] & 15
                k += 1
                counts = list(seg[k:k + 16])
                k += 16
                syms = list(seg[k:k + sum(counts)])
                k += len(syms)
                huf[(tc, th)] = _huff_table(counts, syms)
        elif m == 0xDD:
            dri = struct.unpack_from(">H", seg, 0)[0]
        elif 0xC0 <= m <= 0xCF and m not in (0xC4, 0xC8, 0xCC):
            nf = seg[5]
            sof = dict(marker=m, precision=seg[0], h=struct.unpack_from(">H", seg, 1)[0],
                       w=struct.unpack_from(">H", seg, 3)[0], nf=nf,
                       comps=[(seg[6 + 3 * i], seg[7 + 3 * i] >> 4, seg[7 + 3 * i] & 15, seg[8 + 3 * i]) for i in range(nf)])
        pos += 2 + ln
    assert sof is not None and sof["marker"] in (0xC0, 0xC1), "baseline SOF only"
    assert dri == 0, "restart intervals not supported by this probe"
    for cid, hs, vs, tq in sof["comps"]:
        assert (hs, vs) == (1, 1), "component %d sampling %dx%d not supported" % (cid, hs, vs)
    # 熵码段：去字节填充（FF00→FF），至 EOI
    end = len(stream) - 2
    assert stream[end:end + 2] == b"\xff\xd9", "EOI"
    ent = bytearray()
    i = pos
    while i < end:
        b = stream[i]
        ent.append(b)
        if b == 0xFF and stream[i + 1] == 0x00:
            i += 2
            continue
        i += 1
    bits = np.unpackbits(np.frombuffer(bytes(ent), np.uint8))
    bmat = np.zeros((8, 8))
    for u in range(8):
        for x in range(8):
            bmat[u, x] = (1.0 / (2 ** 0.5) if u == 0 else 1.0) * np.cos((2 * x + 1) * u * 3.141592653589793 / 16.0)
    zz = np.array(ZIGZAG)
    for tq in qt:  # DQT 以 zigzag 序存储：自然序[i] = 存储[zz^{-1}(i)]
        qnat = np.empty(64, np.float64)
        qnat[zz] = qt[tq]
        qt[tq] = qnat
    W, H = sof["w"], sof["h"]
    mcus_x, mcus_y = (W + 7) // 8, (H + 7) // 8
    planes = [np.zeros((mcus_y * 8, mcus_x * 8), np.float64) for _ in range(sof["nf"])]
    order = [c[0] for c in sof["comps"]]
    tq_of = {c[0]: c[3] for c in sof["comps"]}
    state = {"pos": 0}

    def huff(tab):
        p = state["pos"]
        code = 0
        for n in range(1, 17):
            code = (code << 1) | int(bits[p])
            p += 1
            s = tab.get((n, code))
            if s is not None:
                state["pos"] = p
                return s
        raise AssertionError("bad Huffman code")

    def receive(s):
        if s == 0:
            return 0
        p = state["pos"]
        v = 0
        for k in range(s):
            v = (v << 1) | int(bits[p + k])
        state["pos"] = p + s
        return v - (1 << s) + 1 if v < (1 << (s - 1)) else v

    def block(dc_tab, ac_tab, pred):
        s = huff(dc_tab)
        pred = pred + receive(s)
        coef = np.zeros(64, np.float64)
        coef[0] = pred
        k = 1
        while k < 64:
            rs = huff(ac_tab)
            r, s = rs >> 4, rs & 15
            if s == 0:
                if r == 15:
                    k += 16
                    continue
                break
            k += r
            coef[zz[k]] = receive(s)
            k += 1
        return coef, pred

    for comp_i, (cs, td, ta) in enumerate(scan):
        assert cs == order[comp_i], "scan order"
    preds = [0] * len(scan)
    for my in range(mcus_y):
        for mx in range(mcus_x):
            for ci, (cs, td, ta) in enumerate(scan):
                coef, preds[ci] = block(huf[(0, td)], huf[(1, ta)], preds[ci])
                c8 = (coef * qt[tq_of[cs]]).reshape(8, 8)
                px = (bmat.T @ c8 @ bmat) / 4.0 + 128.0
                planes[ci][my * 8: my * 8 + 8, mx * 8: mx * 8 + 8] = px
    return sof, [np.clip(np.rint(p[:H, :W]), 0, 255).astype(np.uint8) for p in planes]


def m1_rgba(planes):
    """E-0305 映射 M1（文件域原序）：分量 0=蓝、1=绿、2=红、3=alpha → (RGB float, alpha float)。"""
    c0, c1, c2, c3 = (p.astype(np.float64) for p in planes)
    return np.stack([c2, c1, c0], axis=-1), c3


def old_formula_rgb(planes):
    """E-0235 刀4 旧读法（产品现行）折算到文件域原序：jpeg-decoder 0.3.2 对无 Adobe 标记的四分量流按 CMYK 输出
    (255−c)(255−m)(255−y)(255−k)（color_convert_line_cmyk），产品再取 Adobe 反相式 R=(255−C)(255−K)/255、alpha 恒 255
    ⇒ 文件域：R=B·A/255、G=G·A/255、B=R·A/255（红蓝对调，alpha 丢失）。"""
    b, g, r, a = (p.astype(np.float64) for p in planes)
    return np.stack([b * a / 255.0, g * a / 255.0, r * a / 255.0], axis=-1)


def mean_rgb(x):
    return [round(float(v), 1) for v in x.reshape(-1, x.shape[-1]).mean(axis=0)]


def mad(a, b):
    d = np.abs(a - b)
    return float(d.mean()), [round(float(v), 2) for v in d.reshape(-1, 3).mean(axis=0)]


def main(corpus, dst, series_path=None, census=True):
    emit("E-0305 BLP JPEG 路四分量分量序（probe_e0305_blp_jpeg4.py v2）")
    arcs = []
    emit("A. 身份")
    for a in CHAIN:
        p = os.path.join(corpus, a)
        if os.path.isfile(p):
            h = sha256(open(p, "rb").read())
            emit("  %s sha256 = %s" % (a, h))
            arcs.append(Arch(p))
    check(len(arcs) == 4, "四档全在（%d）" % len(arcs))

    def effective(name):
        for i, ar in enumerate(arcs):
            d, why = ar.read_file(name)
            if d is not None:
                return d, CHAIN[i]
        return None, None

    emit()
    emit("B. 目标对：MainMenu3D_exp 翻页轨第 3 帧的双编码（E-0303 事实㉝：TEXS[20] 路径异于其余 29 帧）")
    jpeg_name = "Textures" + chr(92) + "ocean_h.03.blp"
    pal_name = chr(92).join(["UI", "Glues", "MainMenu", "MainMenu3d_exp", "ocean_h.03.blp"])
    pal2_name = chr(92).join(["UI", "Glues", "MainMenu", "MainMenu3d_exp", "ocean_h.02.blp"])
    dj, sj = effective(jpeg_name)
    dp, sp = effective(pal_name)
    d2, s2 = effective(pal2_name)
    check(dj is not None and dp is not None and d2 is not None, "三件在档（%s / %s / %s）" % (sj, sp, s2))
    hj, hp = blp_header(dj), blp_header(dp)
    emit("  JPEG 路  %-44s %7d B sha256 %s  kind=%d alpha_depth=%d tag=%d %dx%d" % (jpeg_name, len(dj), sha256(dj), hj["kind"], hj["ad"], hj["tag"], hj["w"], hj["h"]))
    emit("  调色板路 %-44s %7d B sha256 %s  kind=%d alpha_depth=%d tag=%d" % (pal_name, len(dp), sha256(dp), hp["kind"], hp["ad"], hp["tag"]))
    emit("  调色板路 %-44s %7d B sha256 %s  kind=%d（相邻帧对照）" % (pal2_name, len(d2), sha256(d2), blp_header(d2)["kind"]))
    check(sha256(dj) == "e1551382134fc1eed32a65c20954ab8cd4ff580f821e46527abc34c20e6ec065" and len(dj) == 32570, "JPEG 路帧字节数与哈希")
    check(sha256(dp) == "5a4bfce1e64652c1de837b268ea691d83c3eed4e09587dd98edfad01b44958cf" and len(dp) == 175942, "调色板路帧字节数与哈希")
    check(hj["kind"] == 0 and hp["kind"] == 1 and hj["ad"] == 8 and hj["tag"] == 4 and hp["tag"] == 4, "两帧编码类型：kind 0（JPEG 路）vs 1（调色板路），alpha 深度 8、tag 4")

    emit()
    emit("C. JPEG 结构（共享头＋mip0 段）")
    stream = jpeg_stream(dj, 0)
    markers, sof, adobe, dri, ent_start = jpeg_markers(stream)
    emit("  流长 %d B；SOS 前标记：%s" % (len(stream), " ".join("FF%02X(%d)" % (m, l) for m, l in markers)))
    emit("  SOF：标记 FF%02X 精度 %d %dx%d 分量数 %d (id,h,v,tq)=%s" % (sof["marker"], sof["precision"], sof["w"], sof["h"], sof["nf"], sof["comps"]))
    emit("  Adobe APP14：%s ；DRI=%d" % (adobe, dri))
    check(sof["nf"] == 4 and sof["marker"] == 0xC0, "基线四分量 JPEG（SOF0）")
    check(adobe is None, "无 Adobe APP14（非 Adobe CMYK/YCCK 形态）")

    emit()
    emit("D. 原始分量与映射件对拍（同一帧画作的两种编码）")
    sof2, planes = jpeg_baseline_planes(stream)
    comps = [p.astype(np.float64) for p in planes]
    for i, c in enumerate(comps):
        emit("  分量 c%d：mean=%.1f min=%d max=%d" % (i, c.mean(), int(c.min()), int(c.max())))
    emit("  （分量序：c0=蓝 c1=绿 c2=红 c3=alpha——原序、非反相、非 CMYK；jpeg-decoder 0.3.2 对该流输出 255−原值）")
    sib_bgr, sib_alpha = palette_mip0(dp)
    sib_rgb = sib_bgr[..., ::-1]
    m1_rgb, m1_a = m1_rgba(planes)
    old_rgb = old_formula_rgb(planes)
    emit("  调色板路帧 真彩 RGB 均值 = %s ；alpha 平面 mean=%.1f min=%d max=%d" % (
        mean_rgb(sib_rgb), sib_alpha.mean(), int(sib_alpha.min()), int(sib_alpha.max())))
    emit("  M1（R=分量2, G=分量1, B=分量0, A=分量3）  RGB 均值 = %s" % mean_rgb(m1_rgb))
    emit("  旧读法（产品现行，折算文件域：R=B·A/255, G=G·A/255, B=R·A/255）RGB 均值 = %s" % mean_rgb(old_rgb))
    m_m1 = mad(m1_rgb, sib_rgb)
    m_old = mad(old_rgb, sib_rgb)
    m_swap = mad(m1_rgb[..., ::-1], sib_rgb)
    sib2_rgb, _ = palette_mip0(d2)
    m_ctrl = mad(m1_rgb, sib2_rgb[..., ::-1])
    emit("  逐像素平均绝对差（0..255；方括号=逐通道 R,G,B）：")
    emit("    M1        vs 调色板路同帧 = %.2f %s" % m_m1)
    emit("    旧读法    vs 调色板路同帧 = %.2f %s" % m_old)
    emit("    M1 红蓝互换 vs 同帧       = %.2f" % m_swap[0])
    emit("    M1        vs 调色板路相邻帧 02 = %.2f（对照：相邻帧自身差异量级）" % m_ctrl[0])
    check(m_m1[0] < 2.5, "M1 与调色板路同帧逐像素差 < 2.5（JPEG 有损噪声级）")
    check(m_old[0] > 40.0 and m_old[1][0] > 60.0 and m_old[1][2] > 60.0 and m_old[1][1] < 5.0, "旧读法与同帧差 > 40：R、B 两通道各错 > 60，G 通道 < 5（红蓝对调签名）")
    check(m_swap[0] > 40.0, "M1 红蓝互换后差 > 40")
    check(m_ctrl[0] < 4.0, "对照：M1 与相邻帧 02 的差在相邻帧差异量级（< 4）")

    emit()
    emit("E. alpha：第 4 分量＝A（原序）")
    emit("  M1 alpha（分量 3）：mean=%.1f min=%d max=%d" % (m1_a.mean(), int(m1_a.min()), int(m1_a.max())))
    emit("  调色板路同帧 alpha 平面：mean=%.1f min=%d max=%d" % (sib_alpha.mean(), int(sib_alpha.min()), int(sib_alpha.max())))
    check(abs(m1_a.mean() - sib_alpha.mean()) < 1.0 and int(m1_a.min()) >= 235, "M1 alpha 与调色板路同帧 alpha 平面统计一致（均值差 < 1、最小值 ≥ 235）")
    for nm, label in (("Textures" + chr(92) + "Blue_Glow2.blp", "Blue_Glow2"), ("Textures" + chr(92) + "Albatross.blp", "Albatross"),
                      ("Textures" + chr(92) + "Ice_Natural01.blp", "Ice_Natural01")):
        d, src = effective(nm)
        hd = blp_header(d)
        if hd["kind"] != 0:
            emit("  %s：kind=%d（非 JPEG 路，跳过）" % (label, hd["kind"]))
            continue
        st = jpeg_stream(d, 0)
        try:
            _sf, pl = jpeg_baseline_planes(st)
        except AssertionError as e:
            emit("  %s：解码约束未满足（%s），跳过" % (label, e))
            continue
        rgb, al = m1_rgba(pl)
        old = old_formula_rgb(pl)
        h, w = al.shape
        emit("  %-15s sha256 %s  M1 RGB 均值=%s  旧读法 RGB 均值=%s  alpha mean=%.1f 四角=%s 中心=%.0f  旧读法 alpha（恒 255）" % (
            label, sha256(d)[:16], mean_rgb(rgb), mean_rgb(old), al.mean(), [int(al[0, 0]), int(al[0, w - 1]), int(al[h - 1, 0]), int(al[h - 1, w - 1])], al[h // 2, w // 2]))
        if label == "Blue_Glow2":
            check(rgb[..., 2].mean() > rgb[..., 0].mean() + 20, "Blue_Glow2：M1 下蓝通道均值高出红通道 20 以上（文件名自证色相；旧读法为红）")
        if label == "Albatross":
            check(al.min() == 0 and al.max() == 255 and (al < 255).mean() > 0.2, "Albatross：M1 alpha 含全透明与不透明两端、非不透明像素 > 20%（抠图轮廓；旧读法恒 255）")
    emit("  引擎侧（在库引用，E-0235 事实⑬）：FUN_6f7beed0 IJL 属性 DIBChannels=0（自动）/DIBColor=4/JPGChannels=4——四分量出口由 ijl15 内建映射；ijl15 内部映射未反编译（E-0235 未决17 沿留）＝本档未决①")

    emit()
    emit("F. 全链普查（四档生效版本；.blp）")
    if census:
        seen = set()
        tally = {}
        bad = {}
        names_by_arch = []
        for i, ar in enumerate(arcs):
            lf, why = ar.read_file("(listfile)")
            names = []
            for x in lf.replace(b"\r\n", b"\n").replace(b"\r", b"\n").split(b"\n"):
                x = x.strip()
                if x.lower().endswith(b".blp"):
                    names.append(x.decode("latin-1"))
            names_by_arch.append(names)
        total = 0
        for i in range(len(arcs)):
            for nm in names_by_arch[i]:
                low = nm.lower()
                if low in seen:
                    continue
                seen.add(low)
                d, why = effective(nm)
                if d is None or len(d) < 0xA4:
                    bad[repr(why)] = bad.get(repr(why), 0) + 1
                    continue
                total += 1
                if d[:4] != b"BLP1":
                    key = "magic " + d[:4].decode("latin-1")
                else:
                    hd = blp_header(d)
                    if hd["kind"] == 1:
                        key = "调色板路 kind=1 tag=%d alpha_depth=%d" % (hd["tag"], hd["ad"])
                    else:
                        try:
                            _mk, sf, ad, _dri, _e = jpeg_markers(jpeg_stream(d, 0))
                            key = "JPEG 路 kind=0 分量数=%d Adobe=%s tag=%d alpha_depth=%d" % (
                                sf["nf"] if sf else -1, ad, hd["tag"], hd["ad"])
                        except AssertionError as e:
                            key = "JPEG 路 解析失败 %s" % e
                tally[key] = tally.get(key, 0) + 1
        emit("  生效 .blp 总数 %d；不可读 %s" % (total, bad))
        for k in sorted(tally, key=lambda k: -tally[k]):
            emit("  %6d  %s" % (tally[k], k))
        jpeg_total = sum(v for k, v in tally.items() if k.startswith("JPEG 路 kind=0"))
        four = sum(v for k, v in tally.items() if k.startswith("JPEG 路 kind=0 分量数=4"))
        adobe_n = sum(v for k, v in tally.items() if k.startswith("JPEG 路 kind=0") and "Adobe=None" not in k)
        pal_total = sum(v for k, v in tally.items() if k.startswith("调色板路"))
        emit("  合计：JPEG 路 %d ／ 调色板路 %d ／ 其他 %d" % (jpeg_total, pal_total, total - jpeg_total - pal_total))
        check(jpeg_total == four, "JPEG 路全为四分量（零三分量）")
        check(adobe_n == 0, "JPEG 路零 Adobe APP14（E-0235 未决18「6 变体全 Adobe APP14 形态」不成立）")
    else:
        emit("  （--no-census：跳过）")

    emit()
    emit("G. 产品缺陷观测与修复复核（输入：离屏抓帧序列的逐帧统计 JSON；逐份按 role 断言）")
    series_paths = [sys.argv[i + 1] for i, a in enumerate(sys.argv) if a == "--series"]
    for sp in series_paths:
        if not os.path.isfile(sp):
            emit("  （缺文件 %s）" % sp)
            check(False, "序列文件在档 %s" % sp)
            continue
        s = json.load(open(sp, encoding="utf-8"))
        caps = s["per_capture"]
        mean = np.array([c["mean"] for c in caps])
        t = np.array([c["t"] for c in caps])
        signed = np.array([c["signed"] for c in caps])
        f6 = np.array([c["f6"] for c in caps])
        emit("  ── %s [%s]：包 sha256 %s；抓帧 %d 张、跨度 %.2fs；水面窗 x[%d,%d) y[%d,%d)" % (
            os.path.basename(sp), s.get("role"), s.get("package_sha256"), len(caps), t[-1] - t[0], *s["window"]))
        flash = [i for i in range(1, len(caps)) if abs(signed[i]) > 1.5]
        ups = [i for i in flash if signed[i] > 0]
        emit("     单帧突变抓帧（|窗均符号差|>1.5）：%s" % flash)
        emit("     突变帧突变量：" + "，".join("%d:%+.2f" % (i, signed[i]) for i in ups))
        gaps = [t[ups[k + 1]] - t[ups[k]] for k in range(len(ups) - 1)]
        emit("     相邻间隔（s）：%s ＝翻页周期 1.290s 的 %s 倍" % (
            [round(float(g), 3) for g in gaps], [round(float(g / 1.29), 2) for g in gaps]))
        big = [int(i) + 1 for i in np.nonzero(f6 > 0.10)[0]]
        emit("     窗内 >6 亮度变化像素占比：最大 %.3f；占比 >0.10 的抓帧 %s" % (float(f6.max()), big))
        c = s.get("flash_colour", {})
        emit("     首个突变帧变化像素均色 BGR %s→%s；窗均符号差 %s；四邻域相邻率 %s" % (
            c.get("before_bgr"), c.get("after_bgr"), c.get("mean_signed_dBGR_window"), c.get("contiguity")))
        if s.get("role") == "pre-fix":
            check(s.get("package_sha256") == "fc29030dca5682d9ff462f92f29c297945ef3cc584e4830b3b1d1479c0bbcfb0", "修复前序列取自第 67 轮包 fc29030d…")
            check(len(ups) >= 4 and all(gaps) and all(abs(g / 1.29 - round(g / 1.29)) < 0.08 for g in gaps), "修复前：突变间隔＝翻页轨全局序列周期 1.290s 的整数倍（±8%）")
            check(f6[ups].mean() > 0.15 and float(np.delete(f6, flash).mean()) < 0.05, "修复前：突变帧窗内 >6 亮度像素占比 %.3f（非突变帧 %.4f）" % (
                float(f6[ups].mean()) if ups else 0.0, float(np.delete(f6, flash).mean())))
            check(c.get("mean_signed_dBGR_window", [0, 0, 0])[0] < -15 and c.get("mean_signed_dBGR_window", [0, 0, 0])[2] > 15, "修复前：突变帧窗均符号差蓝降红升（红蓝对调签名）")
        elif s.get("role") == "post-fix":
            check(s.get("package_sha256", "").startswith("42895e32bdd43e84"), "修复后序列取自第 69 轮包 42895e32…")
            check(len(big) == 0 and float(f6.max()) < 0.05, "修复后：零抓帧的窗内 >6 亮度像素占比超过 0.10（最大 %.3f）" % float(f6.max()))
            check(abs(signed).max() < 2.0, "修复后：窗均亮度单帧突变量 < 2.0（最大 %.3f；修复前 4.14）" % float(abs(signed).max()))
    if not series_paths:
        emit("  （未提供序列）")

    emit()
    emit("H. 未决")
    emit("  ① ijl15 内部四分量→RGBA 映射未反编译（E-0235 未决17）；本档映射件由文件域双编码对拍钉定")
    emit("  ② JPEG 路对 tag=5∧alpha 深度 8 的 21 张是否消费 alpha（引擎 JPEG 路恒四通道出口；上传/混合看材质）")
    emit("  ③ 浮点 IDCT 与整数 IDCT 的 ±1 LSB 差（不影响对拍量级）")
    emit()
    emit("断言 %d/%d" % (CHECKS[0], CHECKS[0] + CHECKS[1]))
    open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(OUT) + "\n")
    print("asserts %d/%d ; summary sha256 %s" % (CHECKS[0], CHECKS[0] + CHECKS[1], sha256("\n".join(OUT).encode("utf-8"))))
    return CHECKS[1]


if __name__ == "__main__":
    corpus = sys.argv[1]
    dst = sys.argv[2]
    do_census = "--no-census" not in sys.argv
    sys.exit(1 if main(corpus, dst, None, do_census) else 0)
