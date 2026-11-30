#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44g-scenarios.py v1 — 世界渲染 w44⑦ 取证窗真实字节执行场景（E-0300 增补九）。

在 e0300-w44g-emu.Rig 上搭合成对象、跑盘面真身、返回纯读数（Python bytes／int／tuple），不含任何判读结论；
手写模型在 e0300-w44g-models.py，对拍在 e0300-w44g-compare.py／e0300-w44g-compare2.py，汇总入主探针
e0300-w44g-cliffskirt-probe.py。每个场景头注写明合成布局与替身面。

合成内存一律显式初始化；BSS 全局沿文件镜像为 0（与进程启动前一致）；静态初始化 thunk 以真身执行
（0x6f017bb0／6f017bf0／6f017c10，均在 _initterm 指针表 0x6f950a94 内）。
"""
import importlib.util
import struct
from pathlib import Path

HERE = Path(__file__).resolve().parent
_s = importlib.util.spec_from_file_location("w44g_emu", HERE / "e0300-w44g-emu.py")
EMU = importlib.util.module_from_spec(_s)
_s.loader.exec_module(EMU)

INIT_THUNKS = (0x6F017BB0, 0x6F017BF0, 0x6F017C10)
GATE_SKIRT = 0x6FB6A5F0
STACK_TOP = EMU.UC.STACK_TOP


def rig():
    r = EMU.Rig()
    for t in INIT_THUNKS:
        r.m.call(t, ecx=0)
    return r


def farr(r, vals):
    """f32 数组进合成堆（16 对齐）。"""
    a = r.m.alloc(12 * ((len(vals) + 2) // 3))
    r.m.w(a, EMU.pack_f32(vals))
    return a


def floats(b):
    return struct.unpack("<%df" % (len(b) // 4), b)


def u16s(b):
    return struct.unpack("<%dH" % (len(b) // 2), b)


# ───────────────────── 分配器 ─────────────────────

def run_chunk(r, n, entry=0x6F0D6B50, cap_field=None):
    a = r.m.alloc(16)
    r.m.w32(a, 0, 0, 0, cap_field or 0)
    eax, esp = r.m.call(entry, args=(n & 0xFFFFFFFF,), ecx=a)
    return eax, r.m.r32(a + 0xc), esp == STACK_TOP - 0x100


def run_vec_reserve(r, seq, gran=0):
    """FUN_6f0e0490(this, n) 序列：数组头 4 dword {容量,计数,指针,粒度}。逐次返回 (n, cap, count, gran, ptr, 新清零字节)。"""
    a = r.m.alloc(16)
    r.m.w32(a, 0, 0, 0, gran)
    res = []
    prev = 0
    for n in seq:
        r.m.call(0x6F0E0490, args=(n,), ecx=a)
        cap, cnt, ptr, g = r.m.r32(a, 4)
        res.append((n, cap, cnt, g, ptr, cnt - prev))
        prev = cnt
    return res


def run_idx_reserve(r, seq, gran=0, old=None):
    """FUN_6f0de110(this, n) 序列：u16 索引数组头 {容量,计数,指针,粒度}。old=(ptr,count) 预置旧缓冲。"""
    a = r.m.alloc(16)
    r.m.w32(a, 0, old[1] if old else 0, old[0] if old else 0, gran)
    res = []
    for n in seq:
        r.m.call(0x6F0DE110, args=(n,), ecx=a)
        cap, cnt, ptr, g = r.m.r32(a, 4)
        res.append((n, cap, cnt, g, ptr))
    return res, r.m.r32(a, 4)


# ───────────────────── 裙边体 ─────────────────────

def make_node(r, count, pos, nrm, nxt=0, slots=None, groups=None, uv=None):
    """CliffGeoset 节点（增补八 B 节数据布局）：+4 next｜+0xc 槽数｜+0x10 槽数组｜+0x30/+0x40 计数｜
    +0x34/+0x44 位置｜+0x50/+0x54 法线｜+0x64 UV｜+0x70/+0x74 绘制组。slots=[纹理值…]；groups=[(mode,devbuf,count,索引 u16 列表)]。"""
    m = r.m
    p = m.alloc(0x90)
    m.w32(p + 4, nxt)
    m.w32(p + 0x30, count)
    m.w32(p + 0x40, count)
    m.w32(p + 0x44, farr(r, pos))
    m.w32(p + 0x54, farr(r, nrm))
    if uv is not None:
        m.w32(p + 0x64, farr(r, uv))
    if slots:
        sa = m.alloc(0x18 * len(slots))
        for i, v in enumerate(slots):
            m.w32(sa + 0x18 * i, v, 0xb, 0, 0)
            if uv is not None:
                m.w32(sa + 0x18 * i + 0x10, m.r32(p + 0x64))
        m.w32(p + 0xc, len(slots))
        m.w32(p + 0x10, sa)
    if groups:
        ga = m.alloc(0x18 * len(groups))
        for i, (mode, devbuf, cnt, idx) in enumerate(groups):
            ip = m.alloc(2 * len(idx) + 16)                       # 尾垫 16 字节零：供越 count 读的线框展开取确定值
            m.w(ip, struct.pack("<%dH" % len(idx), *[x & 0xFFFF for x in idx]))
            m.w32(ga + 0x18 * i, mode, devbuf, 0, cnt, ip)       # {+0 mode,+4 设备缓冲,+0xc count,+0x10 索引}
        m.w32(p + 0x70, len(groups))
        m.w32(p + 0x74, ga)
    return p


def chain(r, nodes):
    for a, b in zip(nodes, nodes[1:]):
        r.m.w32(a + 4, b)
    e = r.m.alloc(0x40)
    r.m.w32(e + 0x1c, nodes[0] if nodes else 0)
    return e


def run_skirt(r, entry, gate):
    """FUN_6f736d50(条目)：gate=门值（写 0x6fb6a5f0）。返回 (事件表, 每节点 emit 顶点 f32 位型表, 每节点索引 u16 表, 残留分配数)。"""
    m = r.m
    m.w32(GATE_SKIRT, gate)
    r.reset_log()
    m.import_log.clear()
    eax, esp = m.call(0x6F736D50, args=(entry,), ecx=0)
    verts = [[EMU.bits(v) for v in floats(e[1])] for e in r.log if e[0] == "emit_pos"]
    idx = [list(u16s(e[1])) for e in r.log if e[0] == "elements_idx"]
    ev = [e for e in r.log if e[0] != "emit_pos" and e[0] != "elements_idx"]
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, events=ev, verts=verts, idx=idx,
                left=len(r.allocs), storm=[k[0][1] for k in m.import_log])


# ───────────────────── cliff 纹理面 FUN_6f736c20 ─────────────────────

def make_ctx(r, **f):
    """地形 ctx 合成（0x2300 字节清零后按字段写）；纹理值区从 0 号起。"""
    m = r.m
    c = m.alloc(0x2300)
    for k, v in f.items():
        m.w32(c + int(k, 16), v)
    return c


def run_cliff_face(r, ctx, entry):
    r.reset_log()
    r.m.import_log.clear()
    eax, esp = r.m.call(0x6F736C20, args=(entry,), ecx=ctx)
    ev = [e for e in r.log if e[0] not in ("emit_pos", "emit_nrm", "emit_uv", "elements_idx", "bind_block_mem")]
    mem = [e for e in r.log if e[0] in ("emit_pos", "emit_nrm", "emit_uv", "elements_idx", "bind_block_mem")]
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, events=ev, mem=mem,
                storm=[k[1] for k in r.m.import_log])


def run_wire(r, mode, count, idx, fwd):
    """FUN_6f705090(ECX=mode, EDX=count, (idx, stat, conv, fwd)) 以 conv=1 驱动线框展开 FUN_6f705120。"""
    m = r.m
    ip = m.alloc(2 * len(idx) + 16)                             # 尾垫 16 字节零（同 make_node）
    m.w(ip, struct.pack("<%dH" % len(idx), *[x & 0xFFFF for x in idx]))
    r.reset_log()
    m.import_log.clear()
    eax, esp = m.call(0x6F705090, args=(ip, 0, 1, fwd & 0xFFFFFFFF), ecx=mode, edx=count)
    ev = [e for e in r.log if e[0] != "emit_pos"]
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, events=ev, storm=[k[0][1] for k in m.import_log])


def run_draw_direct(r, mode, count, idx, stat):
    """FUN_6f705090 conv=0 直绘支（统计桶）：返回统计增量 [c88 桶, c7c 桶]。"""
    m = r.m
    ip = m.alloc(max(2 * len(idx), 2))
    m.w(ip, struct.pack("<%dH" % len(idx), *[x & 0xFFFF for x in idx]))
    b = stat & 0xFFFFFFFF
    m.w32(0x6FBEDC88 + 4 * b, 0)
    m.w32(0x6FBEDC7C + 4 * b, 0)
    r.reset_log()
    m.call(0x6F705090, args=(ip, stat, 0, 0xFFFFFFFF), ecx=mode, edx=count)
    return m.r32(0x6FBEDC88 + 4 * b), m.r32(0x6FBEDC7C + 4 * b), [e for e in r.log if e[0] != "emit_pos"]


# ───────────────────── 迷雾／阴影掩码贴图（引擎名 ShadowTexture／ShadowPixel） ─────────────────────

def fog_ctx(r, setting, boundary, block, grid_a, grid_b, lut_rgba, lut_u16, W=193, nblocks=0, build=0, u16_hdr=None):
    """迷雾掩码合成 ctx。grid_a：全局 ShadowPixel 字节网格（ctx+0x240，行距 4W）；grid_b：脏窗字节数组（ctx+0x280）；
    均为 list[行][列] 的 int。block=(col,row,win_xmin,win_ymin,win_xmax,win_ymax)：块列行与脏窗四界（ctx+0x25c/258/264/260）。
    nblocks>0 时另建块数组（+0x100 计数、+0x104 数组、块 +0x30/+0x34=列/行）与记录数组（+0x288 容量预置免增长）。"""
    m = r.m
    c = m.alloc(0x2300)
    m.w32(c + 0xb4, W)
    m.w32(c + 0x21e4, setting)
    m.w32(c + 0x21e0, boundary)
    col, row, wx0, wy0, wx1, wy1 = block
    m.w32(c + 0x25c, wx0)
    m.w32(c + 0x258, wy0)
    m.w32(c + 0x264, wx1)
    m.w32(c + 0x260, wy1)
    ha, hb = len(grid_a), len(grid_b)
    wa, wb = len(grid_a[0]), len(grid_b[0])
    pa, pb = m.alloc(ha * wa + 16), m.alloc(hb * wb + 16)
    m.w(pa, bytes(v for rw in grid_a for v in rw))
    m.w(pb, bytes(v for rw in grid_b for v in rw))
    m.w32(c + 0x240, pa)
    m.w32(c + 0x280, pb)
    m.w(c + 0x9dc, struct.pack("<512I", *(list(lut_rgba) + [0] * 512)[:512]))   # LUT 内联于 ctx：512 项（+0x100=边界半区）
    m.w(c + 0x19dc, struct.pack("<512H", *(list(lut_u16) + [0] * 512)[:512]))
    m.w32(c + 0x298, build)                       # 构建旗（FUN_6f72abd0 构建期置 1：填充体早退）
    if u16_hdr is not None:                       # 16bpp 暂存数组头 {容量,计数,指针,粒度}（ctx+0x228）
        m.w32(c + 0x228, *[v & 0xFFFFFFFF for v in u16_hdr])
    rec = m.alloc(0x10)
    m.w32(rec, col, row, 0, c)
    if nblocks:
        m.w32(c + 0x100, nblocks)
        bl = m.alloc(0x94 * nblocks)
        m.w32(c + 0x104, bl)
        for i in range(nblocks):
            m.w32(bl + 0x94 * i + 0x30, col + i)
            m.w32(bl + 0x94 * i + 0x34, row)
        m.w32(c + 0x288, 16, 0, m.alloc(16 * max(nblocks, 1)), 4)
    return c, rec, pa, pb


def run_fog_fill(r, setting, boundary, block, grid_a, grid_b, lut_rgba, lut_u16, W=193, build=0, u16_hdr=None):
    """FUN_6f727210(ctx, (rec, &H, &W))＝纹理回调 0x6f743e80 的 stage-1 填充体（真身）。build=ctx+0x298 构建旗。"""
    m = r.m
    c, rec, pa, pb = fog_ctx(r, setting, boundary, block, grid_a, grid_b, lut_rgba, lut_u16, W, 0, build, u16_hdr)
    hp, wp = m.alloc(8), m.alloc(8)
    m.w32(hp, 0xdeadbeef, 0xdeadbeef)
    m.w32(wp, 0xdeadbeef, 0xdeadbeef)
    r.reset_log()
    m.import_log.clear()
    eax, esp = m.call(0x6F727210, args=(rec, hp, wp), ecx=c)
    outp = m.r32(hp)
    nb = 0x200 if setting else 0x400
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, H=m.r32(hp), Wp=m.r32(wp),
                out=m.r(outp, nb) if m.r32(hp) else b"", rec0=m.r32(rec),
                hdr_u16=m.r32(c + 0x228, 4), hdr_dw=m.r32(c + 0x218, 4), bufs=(pa, pb), ctx=c,
                storm=[k[0][1] for k in m.import_log])


def run_dirty_blocks(r, W, nblocks, rect):
    """FUN_6f742500(ctx, (rect{x0,y0,x1,y1}))：FUN_6f7424e0(块) 以替身记块指针→块下标。"""
    m = r.m
    c = m.alloc(0x400)
    m.w32(c + 0xb4, W)
    m.w32(c + 0x28c, nblocks)
    bl = m.alloc(0x94 * max(nblocks, 1))
    m.w32(c + 0x104, bl)
    rp = m.alloc(16)
    m.w32(rp, *[v & 0xFFFFFFFF for v in rect])
    # 替身一次性挂上（uc_emu32 对同址重复挂钩不生效），读数经 rig 级列表带回
    if not hasattr(r, "dirty_hit"):
        r.dirty_hit = []
        r.hook(0x6F7424E0, 1, lambda mm, ab: (r.dirty_hit.append(mm.r32(ab)), (1, 0))[1])
    r.dirty_hit = []
    eax, esp = m.call(0x6F742500, args=(rp,), ecx=c)
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, blocks=[(p - bl) // 0x94 for p in r.dirty_hit])


def run_tex_dirty(r, seq, w=0x10, h=0x10):
    """FUN_6f7424c0(rec)（恒 {0,0,0,0}）与 FUN_6f0e38a0(对象, EDX, a, b, c) 的脏矩形并集（FUN_6f0e6bc0 真身）。
    seq 元素：'full'（走 FUN_6f7424c0）或 (x0, y0, x1, y1)。返回每步后的对象前 7 dword。"""
    m = r.m
    obj = m.alloc(0x38)
    m.w32(obj + 0, 0, 0, 0, 0, 0, h, w)
    rec = m.alloc(0x10)
    m.w32(rec + 8, obj)
    states = []
    for s in seq:
        if s == "full":
            eax, esp = m.call(0x6F7424C0, args=(rec,), ecx=0)
        else:
            x0, y0, x1, y1 = [v & 0xFFFFFFFF for v in s]
            # FUN_6f0e38a0(对象=ECX, EDX, (a1, a2, a3)) 在栈上排成 {a1, EDX, a3, a2}（0x6f0e38b5 取 [ebp+0x10]、0x6f0e38bb 取 [ebp+0xc]）
            # 交 FUN_6f0e3890→FUN_6f0e6bc0；按其读法 {x0, y0, x1, y1} ⇒ a1=x0、EDX=y0、a2=y1、a3=x1
            eax, esp = m.call(0x6F0E38A0, args=(x0, y1, x1), ecx=obj, edx=y0)
        states.append((eax, esp == STACK_TOP - 0x100, m.r32(obj, 7)))
    return states


def run_lut(r, setting, cid, c1, c2, c3):
    """FUN_6f71f040(ctx, (表号, 色A, 色B, 色C))：256 级三色渐变（0..0x80 A→B，0x80..0xff B→C）。"""
    m = r.m
    c = m.alloc(0x2300)
    m.w32(c + 0x21e4, setting)
    m.w32(c + 0x9dc, *[0xA5A5A5A5] * 256)
    m.w32(c + 0x19dc, *[0xA5A5A5A5] * 128)
    # FUN_6f71f040(ctx, (表号, &色A, &色B, &色C))：三色以指针传入（调用站 FUN_6f729fc0 传局部变量地址）
    pc = [m.alloc(4) for _ in range(3)]
    for p_, v in zip(pc, (c1, c2, c3)):
        m.w32(p_, v)
    eax, esp = m.call(0x6F71F040, args=(cid, pc[0], pc[1], pc[2]), ecx=c)
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100,
                rgba=m.r(c + 0x9dc + 1024 * cid, 1024) if not setting else None,      # 表号 cid：32bpp 每表 0x400 字节
                u16=m.r(c + 0x19dc + 512 * cid, 512) if setting else None)           # 16bpp 每表 0x200 字节


def run_rowconv(r, sel, src, w, h):
    """FUN_6f0eb9b0(ECX=源, EDX=格式选择(0=32bpp), (行字节数, 宽, 高, 目的))。"""
    m = r.m
    rb = (w * 4) if not sel else (w * 2)
    sp = m.alloc(len(src) + 16)
    m.w(sp, src)
    dp = m.alloc(h * w * 4 + 16)
    m.w32(dp, *[0xdeadbeef] * ((h * w * 4 + 16) // 4))
    eax, esp = m.call(0x6F0EB9B0, args=(rb, w, h, dp), ecx=sp, edx=sel)
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, out=m.r(dp, h * w * 4))


GL_ARITY = {"glGenTextures": 2, "glBindTexture": 2, "glTexParameteri": 3, "glPixelStorei": 2,
            "glTexImage2D": 9, "glTexSubImage2D": 9, "glFinish": 0, "glDeleteTextures": 2}


def make_gl_device(r, cap16=1, ext=0, lod=0):
    """把合成设备扩成 0x1000 字节、虚表换成 CGxDeviceOpenGl 真表（0x6f95d960）后再覆盖槽桩；其余槽＝真身。
    cap16=[dev+0xdc]≠0∧[dev+0xa4]>0x10（FUN_6f0eb600 的内部格式 LUT 门）；ext=[0x6fbc5e94] 扩展感知支。"""
    m = r.m
    dev = m.alloc(0x1000)
    vt = m.alloc(45 * 4)
    m.w(vt, bytes(m.r(EMU.DEVICE_VT, 45 * 4)))
    m.w32(dev, vt)
    m.w32(EMU.DEVICE_OBJ, dev)
    for off, name in EMU.SLOT_STUB.items():
        m.w32(vt + off, r.stub_addr[name])
    m.w32(dev + 0xa4, 0x20)
    m.w32(dev + 0xdc, 1)
    m.w32(dev + 0xd4, lod)           # mip 起始层偏移＝偏好 miplevel（E-0127 设置 id 0x09；设备虚表槽 6 写入；FUN_6f0eb600：base=min(层数−1, [dev+0xd4])）
    m.wf(dev + 0xbf0, 800.0)          # 视口宽（E-0268 面③：+0xbf0/+0xbec）
    m.wf(dev + 0xbec, 600.0)          # 视口高
    m.w32(dev + 0x80, 0)
    m.w32(dev + 0x84, m.alloc(64))
    m.w32(dev + 0x544, m.alloc(256))
    m.w32(dev + 0x53c, 64)
    m.w32(dev + 0x540, 0)
    m.w32(dev + 0x548, 4)
    m.w32(dev + 0x54c, 64)
    m.w32(dev + 0x550, 0)
    m.w32(dev + 0x554, m.alloc(256))
    m.w32(dev + 0x558, 4)
    if not cap16:
        m.w32(dev + 0xdc, 0)
    m.w32(0x6FBC5E94, ext)
    r.gl = []                      # OPENGL32 桩读数（属性查找在调用时进行，场景函数以 del r.gl[:] 清空）
    for name, n in GL_ARITY.items():
        def fn(mm, ab, _n=n, _name=name):
            args = mm.r32(ab, _n) if _n else []
            extra = None
            if _name == "glGenTextures":
                mm.w32(args[1], 0x60000001)
            if _name in ("glTexImage2D", "glTexSubImage2D"):
                w_, h_ = (args[3], args[4]) if _name == "glTexImage2D" else (args[4], args[5])
                extra = mm.r(args[8], w_ * h_ * 4) if args[8] else b""
            r.gl.append((_name, tuple(args), extra))
            return _n, 0
        key = next(k for k in mm_keys(r) if k[1] == name)
        m.set_import(key, fn)
    r.gl = []
    return dev


def mm_keys(r):
    return [(dll, nm) for dll, nm, _s, _a in r.m.imports]


# ───────────────────── 块级 quad 源／上传体／脏位分派／回退门／迷雾 pass／灯格取点 ─────────────────────

def run_block_quad(r, W, H, recs, col, row, flag=0):
    """FUN_6f740ac0(ctx, (块, 旗))：recs=格记录 7 dword 的列表（行主序 (W+1)·行+列）。
    合成：ctx+0xb4=W、+0xe4=记录数组、+0x14c→槽宿主（+0xc=槽表，0x4c 步，全零）；块 {+0=槽号 0,+0x30=列,+0x34=行}。
    旗≠0 时 FUN_6f740da0 以替身记调用。返回槽内位置／法线字节与事件。"""
    m = r.m
    c = m.alloc(0x2300)
    m.w32(c + 0xb4, W)
    m.w32(c + 0xb8, H)
    rp = m.alloc(0x1c * len(recs))
    m.w(rp, struct.pack("<%dI" % (7 * len(recs)), *[v & 0xFFFFFFFF for rec in recs for v in rec]))
    m.w32(c + 0xe4, rp)
    host = m.alloc(0x40)
    table = m.alloc(0x4c * 4)
    m.w32(host + 0xc, table)
    m.w32(c + 0x14c, host)
    blk = m.alloc(0x94)
    m.w32(blk, 0)
    m.w32(blk + 0x30, col)
    m.w32(blk + 0x34, row)
    if flag and not hasattr(r, "cascade_log"):
        r.cascade_log = []
        r.hook(0x6F740DA0, 1, lambda mm, ab: (r.cascade_log.append(mm.r32(ab)), (1, 0))[1])
    if flag:
        r.cascade_log = []
    r.reset_log()
    m.import_log.clear()
    eax, esp = m.call(0x6F740AC0, args=(blk, flag), ecx=c)
    cnt, pp, np_ = m.r32(table + 0x10), m.r32(table + 0x14), m.r32(table + 0x24)
    cnt2, np2 = m.r32(table + 0x20), m.r32(table + 0x24)
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, count=cnt, count2=cnt2,
                pos=m.r(pp, 12 * cnt) if pp else b"", nrm=m.r(np2, 12 * cnt2) if np2 else b"",
                hdr_a=m.r32(table + 0xc, 4), hdr_b=m.r32(table + 0x1c, 4),
                cascade=list(r.cascade_log) if flag else [], storm=[k[0][1] for k in m.import_log])


def run_block_uv(r, W, H, recs, col, row, bx, by, special, nodes):
    """FUN_6f718400(ctx, (块))：块级槽 UV＋非特殊格索引（特殊格谓词 FUN_6f72d060 以替身按 (列, 行) 查 special 集合）
    ＋条目节点 UV（node+0x64）。合成：ctx+0xb4/b8=W/H、+0x14c→槽宿主（+0xc=槽表，0x4c 步，全零）；块 {+0 槽号 0,
    +0x30 列,+0x34 行,+0x38/+0x3c 原点,+0x58/+0x5c 条目(0x24 步, 节点指针在 +0x1c),+0x7c 索引头}。nodes=[make_node]。"""
    m = r.m
    c = m.alloc(0x2300)
    m.w32(c + 0xb4, W)
    m.w32(c + 0xb8, H)
    rp = m.alloc(0x1c * len(recs))
    m.w(rp, struct.pack("<%dI" % (7 * len(recs)), *[v & 0xFFFFFFFF for rec in recs for v in rec]))
    m.w32(c + 0xe4, rp)
    host = m.alloc(0x40)
    table = m.alloc(0x4c * 4)
    m.w32(host + 0xc, table)
    m.w32(c + 0x14c, host)
    blk = m.alloc(0x94)
    m.w32(blk + 0, 0)
    m.w32(blk + 0x30, col)
    m.w32(blk + 0x34, row)
    m.wf(blk + 0x38, bx, by)
    m.call(0x6F740AC0, args=(blk, 0), ecx=c)                # 先建位置/法线（分派序：FUN_6f741770→FUN_6f740ac0 在前）
    ea = m.alloc(0x24 * max(len(nodes), 1))
    for i, nd in enumerate(nodes):
        m.w32(nd + 0x5c, 0, 0, 0, 0)                 # 节点 UV 流头清零（reserve 从空起）
        m.w32(ea + 0x24 * i + 0x1c, nd)
    m.w32(blk + 0x58, len(nodes))
    m.w32(blk + 0x5c, ea)
    m.w32(blk + 0x7c, 0, 0, 0, 0)
    # 替身一次性挂上（uc_emu32 对同址重复挂钩不生效）：特殊格集合与命中记录经 rig 级属性逐次更换
    r.spec_set, r.spec_hits = set(special), []
    if not hasattr(r, "spec_fn"):
        def pred(mm, ab):
            key = (mm.r32(ab), mm.r32(ab + 4))
            r.spec_hits.append(key)
            return 2, (1 if key in r.spec_set else 0)
        r.spec_fn = True
        r.hook(0x6F72D060, 2, pred)
    eax, esp = m.call(0x6F718400, args=(blk,), ecx=c)
    hits = list(r.spec_hits)
    nv = m.r32(table + 0x10)
    cnt, ip = m.r32(blk + 0x80), m.r32(blk + 0x84)
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, nv=nv, uv=m.r(m.r32(table + 0x34), 8 * nv) if nv else b"",
                count=cnt, idx=list(u16s(m.r(ip, 2 * cnt))) if cnt else [], hits=hits,
                node_uv=[m.r(m.r32(nd + 0x64), 8 * m.r32(nd + 0x40)) for nd in nodes], tail=m.r32(blk + 0x8c))


def make_handle(r, vcount, mode, icount):
    h = r.m.alloc(0x40)
    r.m.w32(h + 8, vcount)
    r.m.w32(h + 0xc, r.m.alloc(32 * vcount + 32))
    r.m.w32(h + 0x14, mode)
    r.m.w32(h + 0x18, icount)
    r.m.w32(h + 0x1c, r.m.alloc(2 * icount + 32))
    return h


def run_upload(r, count, pos, nrm, uv, group, flag):
    """FUN_6f73f430(节点, 组, 旗)：节点须恰 1 纹理槽。组=(mode, 设备缓冲句柄|0, count, 索引 u16 列表)。
    替身：FUN_6f0e34c0（设备缓冲创建：ECX=2、EDX=顶点数、(mode, 索引数)→合成句柄）、FUN_6f0e34f0（释放）。"""
    m = r.m
    mode, devbuf, cnt, idx = group
    if not hasattr(r, "buf_log"):
        r.buf_log = []
        r.hook(0x6F0E34C0, 2, lambda mm, ab: (r.buf_log.append(("create", mm.mu.reg_read(EMU.UC.xr.UC_X86_REG_EDX),
                                                                 mm.r32(ab), mm.r32(ab + 4))),
                                               (2, make_handle(r, mm.mu.reg_read(EMU.UC.xr.UC_X86_REG_EDX),
                                                               mm.r32(ab), mm.r32(ab + 4))))[1])
        r.hook(0x6F0E34F0, 0, lambda mm, ab: (r.buf_log.append(("release", mm.mu.reg_read(EMU.UC.xr.UC_X86_REG_ECX))), (0, 0))[1])
    r.buf_log = []
    node = make_node(r, count, pos, nrm, slots=[r.tex_value(0)], uv=uv, groups=[(mode, devbuf, cnt, idx)])
    ga = m.r32(node + 0x74)
    r.reset_log()
    m.import_log.clear()
    eax, esp = m.call(0x6F73F430, args=(node, ga, flag), ecx=0)
    h = m.r32(ga + 4)
    out = None
    if h:
        v, iv = m.r32(h + 8), m.r32(h + 0x18)
        out = (m.r(m.r32(h + 0xc), 32 * v), m.r(m.r32(h + 0x1c), 2 * iv), m.r32(h + 0x10), m.r32(h + 0x20),
               m.r32(h + 0x24), m.r32(h + 0x28))
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, handle=h, out=out, bufs=list(r.buf_log),
                storm=[k[0][1] for k in m.import_log])


DISPATCH_HOOKS = (0x6F741770, 0x6F73F750, 0x6F718400, 0x6F7160F0, 0x6F7178D0, 0x6F741980, 0x6F72A230, 0x6F742430,
                  0x6F73EE20, 0x6F718A70, 0x6F718780, 0x6F721680, 0x6F741D90, 0x6F717820, 0x6F72F1E0)


def run_dispatch(r, dirty, flags4e, load_flag=0):
    """FUN_6f721a50(ctx, (块))：块+0x4c=脏位、+0x4e=旗（bit1=已建门）；DAT_6fbed448=装载旗。
    分派目标（经尾跳 thunk 的三体钩在其真身上）全部替身记录。返回 (调用序, 清后脏位)。"""
    m = r.m
    if not hasattr(r, "disp_log"):
        r.disp_log = []
        for va in DISPATCH_HOOKS:
            r.hook(va, 1, lambda mm, ab, _va=va: (r.disp_log.append(_va), (1, 0))[1])
    r.disp_log = []
    m.w32(0x6FBED448, load_flag)
    blk = m.alloc(0x94)
    m.w32(blk + 0x4c, dirty & 0xFFFF)
    m.w(blk + 0x4e, struct.pack("<H", flags4e & 0xFFFF))
    eax, esp = m.call(0x6F721A50, args=(blk,), ecx=0)
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, calls=list(r.disp_log),
                dirty_after=m.r32(blk + 0x4c) & 0xFFFF)


def run_replace_post(r, mesh, kinds):
    """FUN_6f73f750(ctx, (块))＋FUN_6f73f580：放置两体替身记旗；FUN_6f73f430 替身记 (节点,组,旗)。
    kinds=条目 +0x10 bit0 列表（1=H/L 码路→FUN_6f742080，0=字母码路→FUN_6f73f610）；每条目 1 节点 2 组。"""
    m = r.m
    if not hasattr(r, "rep_log"):
        r.rep_log = []
        r.hook(0x6F742080, 1, lambda mm, ab: (r.rep_log.append(("FUN_6f742080", mm.r32(ab))), (1, 0))[1])
        r.hook(0x6F73F610, 1, lambda mm, ab: (r.rep_log.append(("FUN_6f73f610", mm.r32(ab))), (1, 0))[1])
        r.hook(0x6F73F430, 3, lambda mm, ab: (r.rep_log.append(("FUN_6f73f430", mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8))), (3, 1))[1])
    r.rep_log = []
    ctx = make_ctx(r, **{"0x150": mesh})
    ents, nodes = [], []
    for k in kinds:
        n = make_node(r, 1, [0, 0, 0], [0, 0, 1], groups=[(3, 0, 3, [0, 1, 1]), (4, 0, 3, [0, 1, 2])])
        e = m.alloc(0x24)
        m.w32(e + 0x10, k)
        m.w32(e + 0x1c, n)
        ents.append(e)
        nodes.append(n)
    ea = m.alloc(0x24 * len(ents))
    for i, e in enumerate(ents):
        m.w32(ea + 0x24 * i, *m.r32(e, 9))
    blk = m.alloc(0x94)
    m.w32(blk + 0x58, len(ents))
    m.w32(blk + 0x5c, ea)
    eax, esp = m.call(0x6F73F750, args=(blk,), ecx=ctx)
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, calls=list(r.rep_log),
                entries=[ea + 0x24 * i for i in range(len(ents))], nodes=nodes)


def run_fallback_gate(r, flags, sub, cls, obj_cls, load_flag):
    """FUN_6f737400(ctx, (类号, 子模式))：单对象；FUN_6f737310 替身记录。返回是否绘制。"""
    m = r.m
    if not hasattr(r, "fb_log"):
        r.fb_log = []
        r.hook(0x6F737310, 1, lambda mm, ab: (r.fb_log.append(mm.r32(ab)), (1, 0))[1])
    r.fb_log = []
    m.w32(0x6FBED448, load_flag)
    obj = m.alloc(0xa0)
    m.w32(obj + 0, obj_cls)
    m.w32(obj + 4, flags)
    c = m.alloc(0x400)
    m.w32(c + 0x2c8, 1)
    m.w32(c + 0x2cc, obj)
    eax, esp = m.call(0x6F737400, args=(cls, sub), ecx=c)
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, drawn=len(r.fb_log))


def run_fog_pass(r, flags970, a, b, cmode, quad, nodes):
    """FUN_6f737620(ctx, (投影旗 a, 回退旗 b, 回退模式 c))→FUN_6f737500(块) 真身。
    quad=None 或 (顶点 f32 列表, 法线 f32 列表, UV f32 列表, 索引 u16 列表)；nodes=[make_node…]（节点 UV=+0x64）。"""
    m = r.m
    if not hasattr(r, "fb_log"):
        r.fb_log = []
        r.hook(0x6F737310, 1, lambda mm, ab: (r.fb_log.append(mm.r32(ab)), (1, 0))[1])
    if not hasattr(r, "fb_gate"):
        r.fb_gate = []
        r.hook(0x6F737400, 2, lambda mm, ab: (r.fb_gate.append((mm.r32(ab), mm.r32(ab + 4))), (2, 0))[1])
    r.fb_gate = []
    ctx = make_ctx(r, **{"0x970": flags970})
    host = m.alloc(0x40)
    table = m.alloc(0x4c * 2)
    m.w32(host + 0xc, table)
    m.w32(ctx + 0x14c, host)
    if quad:
        pos, nrm, uv, idx = quad
        m.w32(table + 0x10, len(pos) // 3)
        m.w32(table + 0x14, farr(r, pos))
        m.w32(table + 0x20, len(nrm) // 3)
        m.w32(table + 0x24, farr(r, nrm))
        m.w32(table + 0x34, farr(r, uv))
    blk = m.alloc(0x94)
    m.w32(blk, 0 if quad else -1)
    rec = m.alloc(0x10)
    texobj = m.alloc(0x38)
    m.w32(rec + 8, texobj)
    m.w32(texobj, 0x5152ABCD)
    m.w32(blk + 0x78, rec)
    if quad:
        m.w32(blk + 0x80, len(quad[3]))
        ip = m.alloc(2 * len(quad[3]) + 2)
        m.w(ip, struct.pack("<%dH" % len(quad[3]), *[x & 0xFFFF for x in quad[3]]))
        m.w32(blk + 0x84, ip)
    if nodes:
        ea = m.alloc(0x24 * len(nodes))
        for i, n in enumerate(nodes):
            m.w32(ea + 0x24 * i + 0x1c, n)
        m.w32(blk + 0x58, len(nodes))
        m.w32(blk + 0x5c, ea)
    m.w32(ctx + 0x110, 1)
    m.w32(ctx + 0x114, m.alloc(4))
    m.w32(m.r32(ctx + 0x114), blk)
    r.reset_log()
    m.import_log.clear()
    eax, esp = m.call(0x6F737620, args=(a, b, cmode), ecx=ctx)
    ev = [e for e in r.log if e[0] not in ("emit_pos", "emit_nrm", "emit_uv", "elements_idx", "bind_block_mem")]
    mem = [e for e in r.log if e[0] in ("emit_pos", "emit_nrm", "emit_uv", "elements_idx", "bind_block_mem")]
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, events=ev, mem=mem, fallback=list(r.fb_gate),
                storm=[k[0][1] for k in m.import_log], texobj=texobj)


def run_light_point(r, b38, b3c, b40, b44, b48):
    """FUN_6f73a830(ctx, (块))→FUN_6f726500 真身→FUN_6f0cc650 替身记 (ECX=8, 栈=向量 xyz)；另直调 FUN_6f726500 取出参。"""
    m = r.m
    if not hasattr(r, "light_log"):
        r.light_log = []
        r.hook(0x6F0CC650, 3, lambda mm, ab: (r.light_log.append((mm.mu.reg_read(EMU.UC.xr.UC_X86_REG_ECX),
                                                                  mm.rf(ab), mm.rf(ab + 4), mm.rf(ab + 8))), (3, 0))[1])
    r.light_log = []
    blk = m.alloc(0x94)
    m.wf(blk + 0x38, b38, b3c, b40, b44)
    m.w32(blk + 0x48, b48)
    vp, cp = m.alloc(8), m.alloc(8)
    m.w32(vp, 0xdeadbeef, 0xdeadbeef, 0xdeadbeef)
    m.w32(cp, 0xdeadbeef)
    eax, esp = m.call(0x6F726500, args=(blk, vp, cp), ecx=0)
    direct = (m.rf(vp), m.rf(vp + 4), m.rf(vp + 8), m.r32(cp))
    eax2, esp2 = m.call(0x6F73A830, args=(blk,), ecx=0)
    return dict(direct=direct, light=list(r.light_log), esp_ok=esp == STACK_TOP - 0x100 and esp2 == STACK_TOP - 0x100)


def run_fog_create(r, setting, boundary, block, grid_a, grid_b, lut_rgba, lut_u16, nblocks=3, W=193):
    """FUN_6f72abd0(ctx)：ShadowTexture 数组构建（先 FUN_6f7217b0 拆旧再全量重建；每次调用都重建）。
    设备＝CGxDeviceOpenGl 真表（槽 42 创建 FUN_6f0ebab0、槽 14 FUN_6f0f0a30、槽 0 上传 FUN_6f0eb600 均真身；
    创建即上传，上传时回调 0x6f743e80→FUN_6f727210 真身取像素）；OPENGL32 导入以桩记录（glTexImage2D 触发时就地读像素）。
    返回每块记录 (列,行,纹理对象,块+0x78 回指) 与纹理对象 14 dword、GL 调用表。"""
    m = r.m
    c, rec, pa, pb = fog_ctx(r, setting, boundary, block, grid_a, grid_b, lut_rgba, lut_u16, W, nblocks)
    del r.gl[:]
    eax, esp = m.call(0x6F72ABD0, args=(), ecx=c)
    out = []
    bl = m.r32(c + 0x104)
    for i in range(m.r32(c + 0x28c)):
        rc = m.r32(c + 0x290) + 16 * i
        to = m.r32(rc + 8)
        out.append((m.r32(rc, 4), m.r32(to, 14) if to else None, m.r32(bl + 0x94 * i + 0x78) == rc))
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, count=m.r32(c + 0x28c), recs=out, gl=list(r.gl),
                build_flag=m.r32(c + 0x298), storm=[k[0][1] for k in m.import_log])


def run_tex_upload(r, w, h, fmt, flags, ext=0, cap16=1, color=0x80402010):
    """FUN_6f0e37e0(ECX=宽, EDX=高, (格式, 旗标, 上下文, 回调, &出参)) 以纯色回调 FUN_6f0d3760 驱动，
    经设备槽 42→槽 14→槽 0 真身走完创建＋上传。返回纹理对象 14 dword 与 GL 调用表（任意旗标→GL 采样参数）。"""
    m = r.m
    # 第 3 栈参＝回调的「上下文」dword，按值原样交回调（纯色回调 FUN_6f0d3760 以它为像素值）
    out = m.alloc(4)
    m.w32(out, 0)
    del r.gl[:]
    eax, esp = m.call(0x6F0E37E0, args=(fmt, flags, color, 0x6F0D3760, out), ecx=w, edx=h)
    to = m.r32(out)
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, texobj=m.r32(to, 14) if to else None, gl=list(r.gl))


def run_solid_create(r, color):
    """FUN_6f0d1200(this=纹理宿主, (色 dword))：纯色纹理（E-0252 事实③）。设备同 run_fog_create。"""
    m = r.m
    obj = m.alloc(0x18)
    del r.gl[:]
    eax, esp = m.call(0x6F0D1200, args=(color,), ecx=obj)
    to = m.r32(obj + 0xc)
    return dict(eax=eax, esp_ok=esp == STACK_TOP - 0x100, obj=m.r32(obj, 6), gl=list(r.gl),
                texobj=m.r32(to, 14) if to else None)
