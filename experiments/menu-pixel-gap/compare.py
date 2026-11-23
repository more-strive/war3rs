# 菜单像素差距对照（台账第 37 轮口径复刻；w51 aspect 勘误消费刀验收面）
#
# 用法（python -I）：
#   python -I experiments/menu-pixel-gap/compare.py <我方帧> <参考图> [--w N --h N]
#     <我方帧>   = menu_preview --dump-frame 产物（raw RGBA，行距按 256 字节
#                  对齐——window.rs dump_frame_to 的 bpr=next_multiple_of_256），
#                  文件名形如 <前缀>.s<屏号>；raw 输入必须给 --w/--h
#                  （默认 800/600=菜单呈现纹理）。
#     <参考图>   = 用户正版截图 PNG（如 reference-user.png，1999×1125）。
#                  **参考图不入仓**——路径缺失即显式报错退出，不静默跳过。
#
# 输出：4×3 宏格表（列=宽 1/4，行=高 1/3），逐格 luma（BT.601）与 RGB
# 均值+两图差值。口径=第 37 轮：上带 y<h/3（当时我方 14-16 vs 参考
# 134-172）/中带（(77,69,65) vs (152,153,176)）。
#
# 边界（AGENTS）：像素对照只用于量化差距与回归，不反推实现参数。

import argparse
import os
import struct
import sys
import zlib


def fail(msg: str) -> None:
    print(f"ERROR: {msg}", file=sys.stderr)
    raise SystemExit(2)


def load_raw_rgba(path: str, w: int, h: int):
    if not os.path.isfile(path):
        fail(f"我方帧不存在: {path}")
    size = os.path.getsize(path)
    packed = w * h * 4
    padded = (w * 4 + 255) // 256 * 256 * h
    # menu_preview dump_frame_to 逐行裁填充=打包 RGBA（实测 800×600→1920000B）；
    # 兼容回退=未裁的 256 对齐行距形态。
    if size == packed:
        stride = w * 4
    elif size == padded:
        stride = (w * 4 + 255) // 256 * 256
    else:
        fail(
            f"raw 帧尺寸不符: {path} 文件 {size}B ≠ 打包 {packed}B/对齐 {padded}B"
            f"（核对 --w/--h）"
        )
    with open(path, "rb") as f:
        data = f.read()
    rows = []
    for y in range(h):
        base = y * stride
        rows.append(data[base : base + w * 4])
    return w, h, rows


def load_png(path: str):
    """极简 PNG 读（非隔行 8bit Gray/RGB/RGBA/调色板；PIL 不可用时的
    自含回退路径）。"""
    if not os.path.isfile(path):
        fail(f"参考图不存在: {path}（参考图不入仓——请向用户取原始截图路径，不得以自行截图替代）")
    with open(path, "rb") as f:
        data = f.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        fail(f"非 PNG 文件: {path}")
    pos = 8
    w = h = bd = ct = None
    idat = bytearray()
    plte = trns = None
    while pos < len(data):
        (length,) = struct.unpack(">I", data[pos : pos + 4])
        ctype = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        if ctype == b"IHDR":
            w, h, bd, ct = struct.unpack(">IIBB", chunk[:10])
            if bd != 8:
                fail(f"仅支持 8bit 深度（实测 {bd}）: {path}")
            if ct not in (0, 2, 3, 4, 6):
                fail(f"不支持的颜色类型 {ct}: {path}")
        elif ctype == b"PLTE":
            plte = [tuple(chunk[i : i + 3]) for i in range(0, len(chunk), 3)]
        elif ctype == b"tRNS":
            trns = chunk
        elif ctype == b"IDAT":
            idat += chunk
        elif ctype == b"IEND":
            break
        pos += 12 + length
    if not idat or w is None:
        fail(f"PNG 数据不完整: {path}")
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[ct]
    raw = zlib.decompress(bytes(idat))
    stride = w * channels
    if len(raw) < (stride + 1) * h:
        fail(f"PNG 像素数据短读: {path}")
    # 去滤波（bcp=逐字节 filters 0-4）。
    out = bytearray(w * h * 4)
    prev = bytearray(stride)
    for y in range(h):
        ft = raw[y * (stride + 1)]
        line = bytearray(raw[y * (stride + 1) + 1 : (y + 1) * (stride + 1)])
        if ft == 1:
            for i in range(channels, stride):
                line[i] = (line[i] + line[i - channels]) & 0xFF
        elif ft == 2:
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 0xFF
        elif ft == 3:
            for i in range(stride):
                a = line[i - channels] if i >= channels else 0
                line[i] = (line[i] + ((a + prev[i]) >> 1)) & 0xFF
        elif ft == 4:
            for i in range(stride):
                a = line[i - channels] if i >= channels else 0
                b = prev[i]
                c = prev[i - channels] if i >= channels else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[i] = (line[i] + pr) & 0xFF
        for x in range(w):
            o = x * channels
            d = (y * w + x) * 4
            if ct == 0:
                g = line[o]
                out[d : d + 4] = bytes((g, g, g, 255))
            elif ct == 2:
                out[d : d + 4] = bytes((line[o], line[o + 1], line[o + 2], 255))
            elif ct == 3:
                idx = line[o]
                rgb = plte[idx] if plte and idx < len(plte) else (0, 0, 0)
                a = trns[idx] if trns and idx < len(trns) else 255
                out[d : d + 4] = bytes((rgb[0], rgb[1], rgb[2], a))
            elif ct == 4:
                g = line[o]
                out[d : d + 4] = bytes((g, g, g, line[o + 1]))
            else:
                out[d : d + 4] = bytes((line[o], line[o + 1], line[o + 2], line[o + 3]))
        prev = line
    rows = [out[y * w * 4 : (y + 1) * w * 4] for y in range(h)]
    return w, h, rows


def try_pil_png(path: str):
    try:
        from PIL import Image
    except ImportError:
        return None
    if not os.path.isfile(path):
        fail(f"参考图不存在: {path}（参考图不入仓——请向用户取原始截图路径，不得以自行截图替代）")
    img = Image.open(path).convert("RGBA")
    w, h = img.size
    px = img.tobytes()
    rows = [px[y * w * 4 : (y + 1) * w * 4] for y in range(h)]
    return w, h, rows


def cell_stats(rows, w, h, gx, gy):
    x0, x1 = gx * w // 4, (gx + 1) * w // 4
    y0, y1 = gy * h // 3, (gy + 1) * h // 3
    n = r = g = b = 0
    for y in range(y0, y1):
        row = rows[y]
        for x in range(x0, x1):
            d = x * 4
            a = row[d + 3]
            if a == 0:
                continue
            r += row[d]
            g += row[d + 1]
            b += row[d + 2]
            n += 1
    if n == 0:
        return None
    r, g, b = r / n, g / n, b / n
    luma = 0.299 * r + 0.587 * g + 0.114 * b
    return luma, r, g, b, n


def main():
    ap = argparse.ArgumentParser(description="4×3 宏格 luma/RGB 均值对照（第 37 轮口径）")
    ap.add_argument("ours")
    ap.add_argument("reference")
    ap.add_argument("--w", type=int, default=800)
    ap.add_argument("--h", type=int, default=600)
    args = ap.parse_args()

    ow, oh, orows = load_raw_rgba(args.ours, args.w, args.h)
    ref = try_pil_png(args.reference) or load_png(args.reference)
    rw, rh, rrows = ref
    print(f"ours   : {args.ours} {ow}x{oh}")
    print(f"ref    : {args.reference} {rw}x{rh}")
    print()
    bands = ["上带", "中带", "下带"]
    print(f"{'格':<10}{'我方 luma':>10}{'参考 luma':>10}{'Δluma':>8}{'我方 RGB':>22}{'参考 RGB':>22}")
    for gy in range(3):
        for gx in range(4):
            s1 = cell_stats(orows, ow, oh, gx, gy)
            s2 = cell_stats(rrows, rw, rh, gx, gy)
            name = f"{bands[gy]} 列{gx + 1}"
            if not s1 or not s2:
                print(f"{name:<10} 空格（缺数据）")
                continue
            print(
                f"{name:<10}{s1[0]:>10.1f}{s2[0]:>10.1f}{s2[0] - s1[0]:>8.1f}"
                f"  ({s1[1]:>5.0f},{s1[2]:>5.0f},{s1[3]:>5.0f})"
                f"  ({s2[1]:>5.0f},{s2[2]:>5.0f},{s2[3]:>5.0f})"
            )
    # 带级汇总（第 37 轮叙事口径：上带/中带）。
    for gy, label in [(0, "上带"), (1, "中带"), (2, "下带")]:
        ls1, ls2 = [], []
        for gx in range(4):
            s1 = cell_stats(orows, ow, oh, gx, gy)
            s2 = cell_stats(rrows, rw, rh, gx, gy)
            if s1 and s2:
                ls1.append(s1[0])
                ls2.append(s2[0])
        if ls1:
            print(f"\n{label}: 我方 luma {min(ls1):.0f}-{max(ls1):.0f} vs 参考 {min(ls2):.0f}-{max(ls2):.0f}")


if __name__ == "__main__":
    main()
