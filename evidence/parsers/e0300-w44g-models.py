#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44g-models.py v1 — 世界渲染 w44⑦ 取证窗手写模型（E-0300 增补九）。

每一式都由 asm 阅读手写（出处＝e0300.md 增补九各节所引函数体），与 e0300-w44g-scenarios.py 的真实字节执行
互为独立通道：这里不含任何读盘反汇编，浮点用 numpy.float32 逐运算舍入（引擎 SSE 单精度）。
写码窗消费的「式」以增补九为准；本件是那些式的可执行形，供探针对拍。
"""
import math
import struct

import numpy as np

f32 = np.float32


def bits(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def fbits(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


NAN_INDEF = 0xFFC00000          # x86 SSE 无效运算产出（「实不定值」：符号位置 1 的静默 NaN）


def _quiet(b):
    return (b | 0x00400000) & 0xFFFFFFFF


def _isnan(b):
    return (b & 0x7F800000) == 0x7F800000 and (b & 0x007FFFFF) != 0


def _round32(v):
    """双精度值→f32 位型：NaN→实不定值；溢出→±inf（struct 对超界值抛 OverflowError）。"""
    if v != v:
        return NAN_INDEF
    try:
        return struct.unpack("<I", struct.pack("<f", v))[0]
    except OverflowError:
        return 0x7F800000 if v > 0 else 0xFF800000


def fadd(a, b):
    """addss a, b（a为目的操作数：两操作数皆 NaN 取 a）。f32 加法在双精度里精确，单次舍入。"""
    if _isnan(a):
        return _quiet(a)
    if _isnan(b):
        return _quiet(b)
    return _round32(fbits(a) + fbits(b))


def fmul(a, b):
    if _isnan(a):
        return _quiet(a)
    if _isnan(b):
        return _quiet(b)
    return _round32(fbits(a) * fbits(b))


def fdiv(a, b):
    if _isnan(a):
        return _quiet(a)
    if _isnan(b):
        return _quiet(b)
    x, y = fbits(a), fbits(b)
    if y == 0.0:
        if x == 0.0 or x != x:
            return NAN_INDEF
        return 0x7F800000 if (x > 0) == (not math.copysign(1, y) < 0) else 0xFF800000
    return _round32(x / y)


def fsqrt_d_to_f(a):
    """cvtss2sd→sqrt_precise→cvtsd2ss：双精度开方再舍入到 f32（对 f32 入参双舍入无差）。"""
    x = fbits(a)
    if x != x:
        return _quiet(a)
    if x < 0:
        return NAN_INDEF
    return _round32(math.sqrt(x))


# ───────────────────── 分配器 ─────────────────────

def chunk(n, cap):
    """FUN_6f0d6b50(cap=0x80)／FUN_6f0d6d90(cap=0x15)：n≥cap→cap；否则 ≤n 的最大 2 的幂（下限 1）。"""
    n &= 0xFFFFFFFF
    if n >= cap:
        return cap
    v = n
    while v & (v - 1):
        v &= v - 1
    return max(v, 1)


def round_up(n, g):
    return n if n % g == 0 else n + (g - n % g)


def vec_reserve(seq, gran=0, gcap=0x15):
    """FUN_6f0e0490(this, n)：计数:=n（无条件，缩小也写）；n>计数才扩：n>容量→按粒度取整扩容。
    粒度体 FUN_6f0d6d90(this, n) 只在 n≥gcap 时把 gcap 写回头 +0xc 并返 gcap；n<gcap 时只返 ≤n 最大 2 幂、不写头。
    返回每步 (n, 容量, 计数, 头内粒度, 新清零元素数)。"""
    cap, cnt, g = 0, 0, gran
    out = []
    for n in seq:
        z = 0
        if n > cnt:
            if n > cap:
                use = g if g else chunk(n, gcap)
                if g == 0 and n >= gcap:
                    g = gcap
                cap = round_up(n, use)
            z = n - cnt
        cnt = n
        out.append((n, cap, cnt, g, z))
    return out


def idx_reserve(seq, gran=0):
    """FUN_6f0de110(this, n)：容量:=n（不取整——取整在调用方：粒度体 FUN_6f0d6b50 只在 n≥0x80 时写头 0x80）；计数不动。"""
    return [(n, n) for n in seq]


# ───────────────────── 裙边体 FUN_6f736d50（门开启时的生成式） ─────────────────────

SKIRT_LEN = f32(128.0) * f32(0.25)          # [0x6fb6a6a4]×[0x6f9517a0] = 32.0


def skirt_node(pos, nrm):
    """pos/nrm：每顶点 3 个 f32 的位型列表。返回 (顶点位型 2N×3, 索引 u16 2N)。"""
    n = len(pos) // 3
    P = [pos[3 * i:3 * i + 3] for i in range(n)]
    X = []
    for i in range(n):
        x, y, z = (fbits(v) for v in nrm[3 * i:3 * i + 3])
        xb, yb, zb = nrm[3 * i:3 * i + 3]
        len2 = fadd(fadd(fmul(yb, yb), fmul(xb, xb)), fmul(zb, zb))     # (ny·ny + nx·nx) + nz·nz
        inv = fdiv(0x3F800000, fsqrt_d_to_f(len2))                      # 1.0f / (float)sqrt((double)len2)
        ext = [fmul(fmul(c, inv), 0x42000000) for c in (xb, yb, zb)]     # (n·inv)·32.0
        P.append([fadd(p, e) for p, e in zip(P[i], ext)])                # pos + ext
    flat = [b for v in P for b in v]
    idx = []
    for i in range(n):
        idx += [i & 0xFFFF, (i + n) & 0xFFFF]
    return flat, idx


# ───────────────────── cliff 纹理面 FUN_6f736c20（事件骨架模型） ─────────────────────

AUX_RESET = (1, 0, 0xFFFFFFFF)     # FUN_6f704970 内的辅助纹理级复位 FUN_6f0e3710(1, &缺省值[0x6fb6a508])
TEX_BIND = [("bind_block",), ("aux",) + AUX_RESET]   # FUN_6f704970 一次：绑定块 0x6fbedb08（设备 vt+0x98）＋辅助纹理级复位


def cliff_face(mesh, conv, wire_cls, nodes):
    """FUN_6f736c20(ctx, (条目))：mesh=ctx+0x150≠0、conv=FUN_6f73de40(ctx)≠0、wire_cls=ctx+0x95c（−1＝不换色）。
    nodes=[dict(slots=[槽 UV 指针], groups=[(mode, 设备缓冲|0, 出绘制 mode, 出绘制计数)])]。
    返回事件序：每槽 纹理绑定→逐组 [已上传∧有句柄→绑定缓冲｜首次→发射→(线框换色：取纯色桶＋桶纹理绑定)→绘制]→
    发射过则结束批发射。线框换色 FUN_6f705120：转发参≠−1 → FUN_6f703b80(色类) → FUN_6f704950(桶, 0, fmt 2)。"""
    uploaded = bool(mesh) and not conv
    ev = [("fmt_a", 0), ("fmt_b", 2)]
    for nd in nodes:
        for _uv in nd["slots"]:
            ev += list(TEX_BIND)
            emitted = False
            for mode, devbuf, out_mode, out_count in nd["groups"]:
                if uploaded and devbuf:
                    ev.append(("bind_buffer", devbuf))
                    continue
                if not emitted:
                    ev.append(("emit", nd["nv"]))
                    emitted = True
                if conv and wire_cls != 0xFFFFFFFF:
                    ev += [("bucket", wire_cls)] + TEX_BIND
                ev += [("elements", out_mode, out_count), ("draw",), ("submit_end",)]
            if emitted:
                ev.append(("end_batch",))
    return ev


# ───────────────────── 线框展开 FUN_6f705120 ─────────────────────

def wire(mode, idx):
    """mode 3：每 3 索引→三边 {a,b,b,c,c,a}；mode 4：三角带每新增 2 顶点→两三角各三边；其余原样。
    返回 (绘制 mode, 写出的索引, 绘制计数)。mode 4 且 count<2：计数式 (count−2)·6 在无符号域为巨数——引擎退化支，返回 None。"""
    if mode == 4 and len(idx) < 2:
        return None
    if mode in (3, 4):
        # 引擎按 ⌈count/3⌉（mode 3）／((count−3)>>1)+1（mode 4）迭代，末组不足额时读越过 count 的内存（越界读内容不确定）；
        # 对拍场景把缓冲尾垫成 0，故 pad＝0。绘制计数＝mode 3: 2·count；mode 4: (count−2)·6。
        pad = list(idx) + [0, 0, 0]
        out = []
        if mode == 3:
            for t in range((len(idx) + 2) // 3):
                a, b, c = pad[3 * t], pad[3 * t + 1], pad[3 * t + 2]
                out += [a, b, b, c, c, a]
            drawn = 2 * len(idx)
        else:
            for t in range(0, max(len(idx) - 2, 0), 2):
                a, b, c, d = pad[t], pad[t + 1], pad[t + 2], pad[t + 3]
                out += [a, b, b, c, c, a, c, b, b, d, d, c]
            drawn = (len(idx) - 2) * 6 & 0xFFFFFFFF
        return 1, out, drawn
    return mode, list(idx), len(idx)


# ───────────────────── 迷雾掩码 ─────────────────────

def _sar16(v):
    """编译器对有符号数 >>4 的惯用式：(v + (v<0 ? 15 : 0)) >> 4（向零取整到 16 的倍数，再算术右移）。"""
    return (v + (15 if v < 0 else 0)) >> 4


def sdiv16(v):
    """FUN_6f742500 下界：x0/y0 直接过 _sar16。"""
    return _sar16(v)


def ceil16(v):
    """FUN_6f742500 上界：x1/y1 先 +15 再过 _sar16（负数再 +15）。"""
    return _sar16(v + 15)


def dirty_blocks(rect, bw):
    """FUN_6f742500：列 c0..c1−1（rect[0]/[2]）、行 r0..r1−1（rect[1]/[3]）；块下标=列·bw+行。"""
    x0, y0, x1, y1 = rect
    c0, r0, c1, r1 = sdiv16(x0), sdiv16(y0), ceil16(x1), ceil16(y1)
    out = []
    for c in range(c0, c1):
        for rr in range(r0, r1):
            out.append(c * bw + rr)
    return out


def tex_dirty(state, rect):
    """FUN_6f0e6bc0：置需渲旗；矩形与累积脏矩形并集（空矩形＝整幅 (0,0,宽,高)）。state=(x0,y0,x1,y1,w,h)。"""
    x0, y0, x1, y1, w, h = state
    a, b, c, d = rect
    if a < c and b < d:
        return (1, min(a, x0), min(b, y0), max(c, x1), max(d, y1), w, h)
    return (1, 0, 0, w, h, w, h)


def _ramp(a, b, c, pack):
    """两段渐变共用架：第一段覆盖下标 [0,0x80]（A→B，t=k/0x80），第二段覆盖 [0x80,0xff]（B→C，t=(i−0x80)/0x7f）；
    第二段覆写第一段的 0x80 项（t=0=B）。每通道 v=(int)((止−起)·t+起)（cvttss2si 截断），pack 把四通道打包成一项。"""
    out = [0] * 256
    for lo, hi, p, q in ((0, 0x80, a, b), (0x80, 0xFF, b, c)):
        span = hi - lo
        for i in range(lo, hi + 1):
            t = f32(i - lo) / f32(span)
            ch = [int(f32((q[k] - p[k]) * t) + f32(p[k])) & 0xFF for k in range(4)]
            out[i] = pack(ch)
    return out


def lut_rgba(a, b, c):
    """FUN_6f71f040（ctx+0x21e4==0）→FUN_6f71ef30：32bpp 项＝四字节原样（内存序 字节0..3）。"""
    return _ramp(a, b, c, lambda ch: ch[0] | (ch[1] << 8) | (ch[2] << 16) | (ch[3] << 24))


def lut_u16(a, b, c):
    """FUN_6f71f040（ctx+0x21e4≠0）→FUN_6f71ede0：每通道 v+=8（v<0xf7）后取高半字节；u16=A4|R4|G4|B4（位 15..12..0）。"""
    def pack(ch):
        n = [((v + 8) & 0xFF) >> 4 if v < 0xF7 else v >> 4 for v in ch]
        return (n[3] << 12) | (n[2] << 8) | (n[1] << 4) | n[0]
    return _ramp(a, b, c, pack)


def rowconv32(src, w, h, pitch=None):
    """FUN_6f0eb9b0（EDX=0）：逐像素交换字节 0 与 2；行距 pitch 像素（缺省＝宽）。"""
    pitch = pitch or w
    out = bytearray(h * w * 4)
    for y in range(h):
        for x in range(w):
            s = (y * pitch + x) * 4
            d = (y * w + x) * 4
            out[d:d + 4] = bytes((src[s + 2], src[s + 1], src[s], src[s + 3]))
    return bytes(out)


def rowconv16(src, w, h):
    """FUN_6f0eb9b0（EDX≠0）：ARGB4444 → RGBA8（各半字节左移 4）。"""
    out = bytearray(h * w * 4)
    for i in range(h * w):
        u = src[2 * i] | (src[2 * i + 1] << 8)
        out[4 * i:4 * i + 4] = bytes(((u >> 4) & 0xF0, u & 0xF0, (u << 4) & 0xF0, (u >> 12) << 4))   # n2,n1,n0,n3 各左移 4
    return bytes(out)


def fog_fill(setting, boundary, block, A, B, lut_r, lut_u, W):
    """FUN_6f727210：texel(x,y)=LUT[B(x,y) + 0x100·(boundary≠0 ∧ (A(x,y)&0x10))]，16×16。
    A=ctx+0x240 网格（行距 4W）、B=ctx+0x280 脏窗数组（行距 wx1−wx0）。返回 (行字节数, 行数, 像素字节)。"""
    col, row, wx0, wy0, wx1, wy1 = block
    pitch = wx1 - wx0
    out = bytearray()
    for y in range(16):
        for x in range(16):
            a = A[(row * 16 + y) * (4 * W) + col * 16 + x]
            b = B[((row * 16 + y - wy0) * pitch - wx0) + col * 16 + x]
            k = b + (0x100 if (boundary and (a & 0x10)) else 0)
            if setting:
                out += struct.pack("<H", lut_u[k])
            else:
                out += struct.pack("<I", lut_r[k])
    return (0x20 if setting else 0x40), None, bytes(out)


def block_quad(recs, W, H, col, row):
    """FUN_6f740ac0：矩形 r0=col<<2..+4、c0=row<<2..+4（钳 W/H）；逐 (r,c,k∈0..3)：记录 (dy[k]+c)·(W+1)+dx[k]+r；
    pos.x=f32((rec0>>9)&0x7fc000|0x47800000)−98304、pos.y=f32(rec0&0x7fc000|0x47800000)−98304、
    pos.z=FUN_6f7279d0(键列,键行,rec,7)（无 cliff 旗）：f32(f32(层·128)+(−256))+f32(base) 的结合序；
    法线=rec+0x10 三 dword 原样。返回 (pos 位型, nrm 位型)。"""
    DX, DY = (0, 1, 0, 1), (0, 0, 1, 1)
    r0, c0 = col << 2, row << 2
    r1, c1 = min(r0 + 4, W), min(c0 + 4, H)
    pos, nrm = [], []
    for c in range(c0, c1):            # 外环＝块+0x34 向（记录主序：×(W+1)）
        for r in range(r0, r1):        # 内环＝块+0x30 向
            for k in range(4):
                rec = recs[(DY[k] + c) * (W + 1) + DX[k] + r]
                x = fbits((rec[0] >> 9) & 0x7FC000 | 0x47800000) - f32(98304.0)
                y = fbits(rec[0] & 0x7FC000 | 0x47800000) - f32(98304.0)
                base = fbits(((rec[0] & 0x3FFF) | 0x22C000) << 9) - f32(6144.0)     # 位域拼 f32 位型
                layer = (rec[2] >> 16) & 0xF
                z = f32((f32(layer) * f32(128.0)) + f32(-256.0)) + f32(base)
                pos += [bits(x), bits(y), bits(z)]
                nrm += [rec[4], rec[5], rec[6]]
    return pos, nrm


def upload(count, pos, nrm, uv, idx):
    """FUN_6f73f430：32B 交织 {位置 12, 法线 12, UV 8}×count；索引 memcpy 2×len(idx)。入参为位型列表。返回 (顶点字节, 索引字节)。"""
    out = bytearray()
    for i in range(count):
        out += b"".join(struct.pack("<I", b & 0xFFFFFFFF) for b in pos[3 * i:3 * i + 3] + nrm[3 * i:3 * i + 3] + uv[2 * i:2 * i + 2])
    return bytes(out), struct.pack("<%dH" % len(idx), *[v & 0xFFFF for v in idx])


MASK_SCALE = f32(0.9375)          # 0x6fa59528
MASK_OFFSET = f32(0.0390625)      # 0x6fa59524
MASK_BLOCK = f32(512.0)           # 0x6fb6a674／0x6fb6a678：块边长（4 tile × 128）


def block_uv(W, H, col, row, special):
    """FUN_6f718400：矩形＝块+0x30 轴（记录列，世界 x）[col·4, min(col·4+4, W))、块+0x34 轴（记录行，世界 y）
    [row·4, min(row·4+4, H))；su=1/w、sv=1/h；逐格（行主序）4 顶点 UV＝(U0,V0),(U1,V0),(U0,V1),(U1,V1)，
    Ui=(i+{0,1})·su·0.9375+0.0390625、Vj=(j+{0,1})·sv·0.9375+0.0390625（结合序：乘 su、乘 0.9375、加偏移）；
    非特殊格（(列,行)∉special）追加 6 索引 {b,b+1,b+2,b+2,b+1,b+3}，b=4×格序号。返回 (顶点 UV 位型表, 索引表)。"""
    lo30, hi30 = col << 2, min((col << 2) + 4, W)
    lo34, hi34 = row << 2, min((row << 2) + 4, H)
    su, sv = f32(1.0) / f32(hi30 - lo30), f32(1.0) / f32(hi34 - lo34)
    uvs, idx, b = [], [], 0
    for j, rr in enumerate(range(lo34, hi34)):
        v0 = f32(f32(f32(j) * sv) * MASK_SCALE) + MASK_OFFSET
        v1 = f32(f32(f32(j + 1) * sv) * MASK_SCALE) + MASK_OFFSET
        for i, cc in enumerate(range(lo30, hi30)):
            u0 = f32(f32(f32(i) * su) * MASK_SCALE) + MASK_OFFSET
            u1 = f32(f32(f32(i + 1) * su) * MASK_SCALE) + MASK_OFFSET
            uvs += [bits(u0), bits(v0), bits(u1), bits(v0), bits(u0), bits(v1), bits(u1), bits(v1)]
            if (cc, rr) not in special:
                idx += [b, b + 1, b + 2, b + 2, b + 1, b + 3]
            b += 4
    return uvs, idx


def node_uv(pos, bx, by):
    """FUN_6f718400 尾段：节点逐顶点 u=((x−块.x)·(1/512))·0.9375+0.0390625、v=((y−块.y)·(1/512))·0.9375+0.0390625。"""
    s = f32(1.0) / MASK_BLOCK
    out = []
    for i in range(len(pos) // 3):
        x, y = fbits(pos[3 * i]), fbits(pos[3 * i + 1])
        out += [bits(f32(f32(f32(x - f32(bx)) * s) * MASK_SCALE) + MASK_OFFSET),
                bits(f32(f32(f32(y - f32(by)) * s) * MASK_SCALE) + MASK_OFFSET)]
    return out


# ───────────────────── 分派／门 ─────────────────────

def dispatch(dirty, built, load):
    """FUN_6f721a50：返回调用序（地址标号）与清后脏位。"""
    seq = []
    d = dirty
    if not built:
        return seq, d
    if d & 0x8000:
        seq += [0x6F721680] + ([0x6F741D90] if load else []) + [0x6F717820, 0x6F72F1E0]
        return seq, d            # 该支尾返；脏位由 FUN_6f717820 收尾清（替身下不清）
    if d & 1:
        seq += [0x6F741770, 0x6F73F750, 0x6F718400, 0x6F7160F0, 0x6F7178D0]
        d &= ~1 & 0xFFFF
    if d & 4:
        seq += [0x6F741980, 0x6F72A230, 0x6F742430]
        d &= ~4 & 0xFFFF
    if d & 0x10:
        seq += [0x6F73EE20]
        d &= ~0x10 & 0xFFFF
    if d & 0x20:
        seq += [0x6F7178D0]
        d &= ~0x20 & 0xFFFF
    if d & 2:
        seq += [0x6F718A70]
        d &= ~2 & 0xFFFF
    if d & 0x40:
        seq += [0x6F718780]
        d &= ~0x40 & 0xFFFF
    if d & 0x80:
        seq += [0x6F7160F0]
        d &= ~0x80 & 0xFFFF
    return seq, d


def fallback(f, sub, match, load):
    """FUN_6f737400 单对象门。"""
    if not (f & 1) or not match:
        return False
    if sub == 1 and (f & 0x200):
        return False
    if sub == 2 and not (f & 0x200):
        return False
    return bool((f & 0x40) or load or (f & 0x20)) and bool(f & 4)


# ───────────────────── 纹理上传参数（FUN_6f0eb600） ─────────────────────

MAG = (0x2600, 0x2601, 0x2601, 0x2601)
MIN = (0x2600, 0x2601, 0x2701, 0x2703)
IFMT = (0x8058, 0x8056, 0x8057, 0x8050)


def tex_params(flags, w, h, fmt, ext, cap16, lod):
    """返回 (mag, min, wrapS, wrapT, [(GL层, 内部格式, 宽, 高)…], 行长像素, 行字节数)。"""
    k = flags & 3
    if ext:
        ws = 0x2901 if (flags & 4) else 0x812F
        wt = 0x2901 if (flags & 8) else 0x812F
    else:
        ws = 0x2901 if (flags & 4) else 0x2900
        wt = 0x2901 if (flags & 8) else 0x2900
    levels = 1 + int(math.floor(math.log2(max(w, h))))
    if k in (0, 1) and not (flags & 0x10):
        base, top = 0, 1
    else:
        base = min(levels - 1, lod)
        top = base + 1 if (flags & 0x10) else levels
    # 内部格式：sel=(旗标 bit5 ? 格式 : 0)；[dev+0xdc]≠0∧[dev+0xa4]>0x10（cap16）时 sel==0→GL_RGBA，否则 LUT[sel]
    sel = fmt if (flags & 0x20) else 0
    internal = 0x1908 if (cap16 and sel == 0) else IFMT[sel]
    img = []
    ww, hh = w >> base, h >> base       # 首层尺寸＝w>>base、h>>base，不钳 1（0x6f0eb79c/79e）；仅其后各层钳 ≥1（0x6f0eb94c..957）

    for lv in range(base, top):
        img.append((lv - base, internal, ww, hh))
        ww, hh = max(ww >> 1, 1), max(hh >> 1, 1)
    return MAG[k], MIN[k], ws, wt, img, None, None


def light_point(b38, b3c, b40, b44, off):
    """FUN_6f726500：(+0x38+off, +0x3c+off, (max+min)·0.5, +0x48)。"""
    return (bits(f32(b38) + f32(off)), bits(f32(b3c) + f32(off)),
            bits(f32(f32(b44) + f32(b40)) * f32(0.5)))
