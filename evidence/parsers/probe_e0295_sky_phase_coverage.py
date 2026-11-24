#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""probe_e0295_sky_phase_coverage.py — E-0295 增补注记六（w41 菜单像素面取证窗）语料探针 v1。

问题：菜单背景模型 MainMenu3D(_exp).mdx 的相机轨（KCTR/KTTR）把相机放在不同相位时，
屏幕三带各被哪个 geoset 覆盖——判「参考图（上带=天空）摄于哪一相机相位」这一候选的
几何可行性。纯文件数据算术，不是引擎求值体的证据；相机/投影公式引自在库契约：
  E-0295 增补注记五/六：前向 f=normalize(target−position)、up=ẑ（roll 轨 #5=0）、
  行主 3×4 view 行=(s,u,f)、平移=−(s,u,f)·eye；投影 FUN_6f0d31d0（E-0297 增补事实⑤）：
  m5=1/tan(fov·0.5/√(aspect²+1))、m0=m5/aspect、m11=+1（D3D 前向 +z）。
  KCTR/KTTR 线型 1（线性）=位移偏移，eye=position+KCTR(t)、at=target+KTTR(t)
  （「KCTR 相对偏移」读法=E-0297 运行期事实②在案；本探针只做派生算术）。
光栅：CPU z-buffer（深度=view z），无背面剔除，近平面后的三角形整片丢弃（不截断）。
确定性：无时间戳；连续两次运行输出同 sha256。

用法: python -I probe_e0295_sky_phase_coverage.py <安装根目录> <输出摘要.txt>
"""
import hashlib
import math
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq  # noqa: E402
from probe_e0295_menu_node_flags import chunks, tag, u32, parse_cameras  # noqa: E402

MODEL = ("exp", "War3x.mpq", r"UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx")
W, H = 240, 180  # 4:3，三带各 60 行
ASPECT = 4.0 / 3.0
NEAR, FAR = 100.0, 70000.0  # near 取 E-0297 运行期注记二记值（文件域 331，二者均远小于场景尺度）


def parse_geos_full(payload):
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        end = pos + u32(payload, pos)
        p = pos + 4
        g = {"bind": set()}
        while p + 8 <= end:
            t = tag(u32(payload, p))
            cnt = u32(payload, p + 4)
            p += 8
            if t == "VRTX":
                g["v"] = [struct.unpack_from("<3f", payload, p + 12 * i) for i in range(cnt)]
                p += 12 * cnt
            elif t == "PCNT":
                g["pcnt"] = struct.unpack_from("<%dI" % cnt, payload, p)
                p += 4 * cnt
            elif t == "PVTX":
                g["idx"] = struct.unpack_from("<%dH" % cnt, payload, p)
                p += 2 * cnt
            elif t == "GNDX":
                g["gndx"] = payload[p:p + cnt]
                p += cnt
            elif t == "MATS":
                g["mats"] = struct.unpack_from("<%dI" % cnt, payload, p)
                p += 4 * cnt + 40
                p += 4 + u32(payload, p) * 28
            elif t == "MTGC":
                g["mtgc"] = struct.unpack_from("<%dI" % cnt, payload, p)
                p += 4 * cnt
            elif t == "UVAS":
                for _ in range(cnt):
                    p += 8 + 8 * u32(payload, p + 4)
            elif t in ("NRMS", "PTYP"):
                p += (12 if t == "NRMS" else 4) * cnt
            else:
                raise ValueError("未知子块 %s" % t)
        if p != end:
            raise ValueError("子块未精确耗尽")
        # 三角形：PTYP=4（三角带，E-0235⑦ 全档恒 4）按 PCNT 分段展开
        tris = []
        k = 0
        for n in g["pcnt"]:
            ix = g["idx"][k:k + n]
            k += n
            for i in range(len(ix) - 2):
                a, b, c = ix[i], ix[i + 1], ix[i + 2]
                tris.append((a, c, b) if i % 2 else (a, b, c))
        g["tris"] = tris
        out.append(g)
        pos = end
    return out


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def norm(a):
    n = math.sqrt(dot(a, a))
    return (a[0] / n, a[1] / n, a[2] / n) if n else a


def view_basis(eye, at):
    f = norm(sub(at, eye))
    s = norm(cross(f, (0.0, 0.0, 1.0)))
    u = cross(s, f)
    return s, u, f


def raster(geos, eye, at, fov):
    s, u, f = view_basis(eye, at)
    m5 = 1.0 / math.tan(fov * 0.5 / math.sqrt(ASPECT * ASPECT + 1.0))
    m0 = m5 / ASPECT
    depth = [1e30] * (W * H)
    owner = [-1] * (W * H)
    dropped_near = 0
    for gi, g in enumerate(geos):
        scr = []
        for p in g["v"]:
            d = sub(p, eye)
            xv, yv, zv = dot(s, d), dot(u, d), dot(f, d)
            scr.append((m0 * xv / zv if zv > 1e-9 else None, m5 * yv / zv if zv > 1e-9 else None, zv))
        for a, b, c in g["tris"]:
            (ax, ay, az), (bx, by, bz), (cx, cy, cz) = scr[a], scr[b], scr[c]
            if az < NEAR or bz < NEAR or cz < NEAR or az > FAR or bz > FAR or cz > FAR:
                dropped_near += 1
                continue
            # NDC→像素；三带行界 0..59/60..119/120..179
            x0, y0 = (ax + 1) * 0.5 * W, (1 - ay) * 0.5 * H
            x1, y1 = (bx + 1) * 0.5 * W, (1 - by) * 0.5 * H
            x2, y2 = (cx + 1) * 0.5 * W, (1 - cy) * 0.5 * H
            minx, maxx = max(0, int(min(x0, x1, x2))), min(W - 1, int(max(x0, x1, x2)) + 1)
            miny, maxy = max(0, int(min(y0, y1, y2))), min(H - 1, int(max(y0, y1, y2)) + 1)
            if minx > maxx or miny > maxy:
                continue
            area = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0)
            if abs(area) < 1e-12:
                continue
            for py in range(miny, maxy + 1):
                yc = py + 0.5
                row = py * W
                for px in range(minx, maxx + 1):
                    xc = px + 0.5
                    w0 = ((x1 - xc) * (y2 - yc) - (x2 - xc) * (y1 - yc)) / area
                    w1 = ((x2 - xc) * (y0 - yc) - (x0 - xc) * (y2 - yc)) / area
                    w2 = 1.0 - w0 - w1
                    if w0 < 0 or w1 < 0 or w2 < 0:
                        continue
                    z = w0 * az + w1 * bz + w2 * cz
                    i = row + px
                    if z < depth[i]:
                        depth[i] = z
                        owner[i] = gi
    bands = {}
    for i, o in enumerate(owner):
        bands.setdefault((i // W) // 60, {}).setdefault(o, 0)
        bands[(i // W) // 60][o] += 1
    text = []
    for b in (0, 1, 2):
        parts = ["空(清屏色):%.1f%%" % (100.0 * bands.get(b, {}).get(-1, 0) / (W * 60))]
        for gi, n in sorted(bands.get(b, {}).items(), key=lambda kv: -kv[1]):
            if gi >= 0:
                parts.append("geoset[%d]:%.1f%%" % (gi, 100.0 * n / (W * 60)))
        text.append("      %s带 %s" % ("上中下"[b], " ".join(parts)))
    return text, dropped_near


def lerp_track(keys, t):
    if t <= keys[0][0]:
        return keys[0][1]
    if t >= keys[-1][0]:
        return keys[-1][1]
    for (t0, v0), (t1, v1) in zip(keys, keys[1:]):
        if t0 <= t <= t1:
            a = (t - t0) / float(t1 - t0)
            return tuple(x + (y - x) * a for x, y in zip(v0, v1))
    return keys[-1][1]


def main(root, out_path):
    mpq = Mpq(os.path.join(root, MODEL[1]))
    data = mpq.read(MODEL[2])
    geos, cams, seqs = [], [], []
    for t, payload in chunks(data):
        if t == "GEOS":
            geos = parse_geos_full(payload)
        elif t == "CAMS":
            cams = parse_cameras(payload)
        elif t == "SEQS":
            for pos in range(0, len(payload) - 131, 132):
                nm = payload[pos:pos + 80].split(b"\0")[0].decode("latin-1")
                seqs.append((nm,) + struct.unpack_from("<6I", payload, pos + 80))
    L = []
    L.append("== sky-phase coverage  %s!%s" % (MODEL[1], MODEL[2]))
    L.append("   size=%d sha256=%s" % (len(data), hashlib.sha256(data).hexdigest()))
    L.append("   光栅 %dx%d z-buffer 无背面剔除 near=%g far=%g aspect=%g" % (W, H, NEAR, FAR, ASPECT))
    L.append("   geosets=%d 三角形总数=%d" % (len(geos), sum(len(g["tris"]) for g in geos)))
    for c in cams:
        kctr = c["tracks"]["KCTR"][2]
        kttr = c["tracks"]["KTTR"][2]
        fov = c["fov"]
        times = sorted(set([k[0] for k in kctr] + [k[0] for k in kttr] + [s[1] for s in seqs] + [s[2] for s in seqs]))
        m5 = 1.0 / math.tan(fov * 0.5 / math.sqrt(ASPECT * ASPECT + 1.0))
        vfov = 2.0 * math.atan(1.0 / m5)
        hfov = 2.0 * math.atan(ASPECT / m5)
        L.append("   cam %s fov=%.7g（E-0295 契约：vFOV=%.2f° hFOV=%.2f°）" % (
            c["name"], fov, math.degrees(vfov), math.degrees(hfov)))
        for t in times:
            eye = tuple(p + o for p, o in zip(c["pos"], lerp_track(kctr, t)))
            at = tuple(p + o for p, o in zip(c["tgt"], lerp_track(kttr, t)))
            seq = next((s[0] for s in seqs if s[1] <= t < s[2]), "(序列间隙)")
            s_, u_, f_ = view_basis(eye, at)
            L.append("   [t=%6d 序=%s] eye=(%.2f, %.2f, %.2f) at=(%.2f, %.2f, %.2f) 前向=(%.4f, %.4f, %.4f) 仰角=%.1f°" % (
                t, seq, eye[0], eye[1], eye[2], at[0], at[1], at[2], f_[0], f_[1], f_[2], math.degrees(math.asin(f_[2]))))
            text, dropped = raster(geos, eye, at, fov)
            L.extend(text)
            L.append("      (近平面/远平面外整片丢弃的三角形: %d)" % dropped)
    text_out = "\n".join(L) + "\n"
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text_out)
    sys.stdout.buffer.write(text_out.encode("utf-8"))
    sys.stdout.buffer.write(b"sha256: " + hashlib.sha256(text_out.encode("utf-8")).hexdigest().encode("ascii") + b"\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
