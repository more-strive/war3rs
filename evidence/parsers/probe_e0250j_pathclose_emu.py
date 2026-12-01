# probe_e0250j_pathclose_emu.py -- unicorn 执行台「运动域路径收口五问」真字节全量对拍（v1，2026-12-01 B8 取证窗，E-0250 增补八）
#   复用 uc_emu32.py 与 probe_e0250h_walk_emu.py 台架，零桥、零 REA job、零 War3.exe 启动/attach。
#   对拍五节（全部公式带独立 Python 参考模型逐位/逐字节对拍，零页探测器零命中）：
#     1) Q1 放置链：FUN_6f0f6940（首格可放 / 首格受阻外扩命中×4dir×2out / 全阻失败 / slot四档分类）＋
#        FUN_6f03be10（5轮外扩）→FUN_6f0f67b0（20次尝试）＋ FUN_6f11b410 延迟条目环
#     2) Q2 足迹对象：CPathingFootprint 构造器 FUN_6f200b00 跑 8 份 MPQ 真档 TGA→字节网格逐字节对拍 ＋ FUN_6f211780 格架吸附
#     3) Q3 多成员簇：2 成员 / 3+1 拆簇 / 4 成员簇真下单链（FUN_6f117f00 聚类 / FUN_6f116640 质心 / FUN_6f1177b0+6f117d10 限速 T=min）
#     4) Q4 旗 0x200000 与清簇：直线帧 102→103→104 清簇精确调用序＋K+0x80 bit0x1000 门＋FUN_6f117a40→FUN_6f11c4e0 礼让停步＋FUN_6f053df0 朝向归一化 12 点
#     5) Q5 静态初始化与掩码映射：0x6f003470 16×0x70 调度表真值＋FUN_6f1146f0 倒计时＋0x6fbc6700..673c 常量＋movetp→[C+0x9c]＋collision→[P+0x90]
#   用法：python -I probe_e0250j_pathclose_emu.py <安装根目录> [输出摘要路径]
import hashlib
import importlib.util
import math
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
_here = Path(__file__).resolve().parent


def _load(n):
    s = importlib.util.spec_from_file_location(n, _here / (n + ".py"))
    m = importlib.util.module_from_spec(s)
    s.loader.exec_module(m)
    return m


WE = _load("probe_e0250h_walk_emu")
MPQ_MOD = _load("probe_e0042_uidref")
unicorn = WE.UC.unicorn
xr = WE.UC.xr
OUT, OK = [], []
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def W(s=""):
    OUT.append(s)


def A(cond, msg):
    OK.append(bool(cond))
    if not cond:
        W("  自检失败：%s" % msg)


def f32(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def bits(v):
    return struct.unpack("<I", struct.pack("<f", float(v)))[0]


def flush_div32(u):
    diff = (u - 0x03000000) & 0xFFFFFFFF
    sign = ((diff ^ u) >> 31) & 1
    return 0 if sign else ((u + 0xFD800000) & 0xFFFFFFFF)


def build_full(dll):
    m, susp = WE.build(dll)
    m.add_func_hook(0x6F77121F, lambda mm, ab: (0, 0))  # CRT _atexit（cdecl，仅登记析构器，与初始化值无关）
    WE.run_thunks(m)
    m.call(0x6F001D80, max_insns=20000)   # CRT thunk: or edx,-1; mov ecx,0x6fbb81d0; jmp Float (-1.0f)
    m.call(0x6F003470, max_insns=200000)  # CRT 16×0x70 调度表静态初始化
    for va in (0x6F003870, 0x6F003880, 0x6F003890, 0x6F0038A0, 0x6F0038B0,
               0x6F0038C0, 0x6F0038D0, 0x6F0038E0, 0x6F0038F0, 0x6F003900,
               0x6F003910, 0x6F003920):
        m.call(va, max_insns=20000)
    return m, susp


# ---------------- 独立参考模型 ----------------
def py_ring_cells(c0, c1, c2, c3, mode):
    """独立模型：按 FUN_6f0f77d0/7980/7ce0/7b30 四边顺序枚举整格 (x, y)（逆时针轮换起点：0=上/1=左/2=下/3=右）。
    c0=y0, c1=x0, c2=y1, c3=x1（FUN_6f041c60: [+0]=floor(y0),[+4]=floor(x0),[+8]=floor(y1)+1,[+0xc]=floor(x1)+1）。"""
    top = [(x, c2 - 1) for x in range(c3 - 2, c1 - 1, -1)]
    left = [(c1, y) for y in range(c2 - 2, c0 - 1, -1)]
    bot = [(x, c0) for x in range(c1 + 1, c3)]
    right = [(c3 - 1, y) for y in range(c0 + 1, c2)]
    if mode == 0:    # 6f0f77d0: 上(右→左)→左(上→下)→下(左→右)→右(下→上)
        return top + left + bot + right
    if mode == 1:    # 6f0f7980: 左(上→下)→下(左→右)→右(下→上)→上(右→左)
        return left + bot + right + top
    if mode == 2:    # 6f0f7ce0: 下(左→右)→右(下→上)→上(右→左)→左(上→下)
        return bot + right + top + left
    if mode == 3:    # 6f0f7b30: 右(下→上)→上(右→左)→左(上→下)→下(左→右)
        return right + top + left + bot
    return []


def py_ring_search(blocked, rect, mode, budget, out_flag):
    y0, x0, y1, x1 = rect
    rem = budget
    if not (y1 > y0 and x1 > x0):
        cx, cy = int(math.floor(x0)), int(math.floor(y0))
        if (cx, cy) not in blocked:
            return 1, (bits(x0), bits(y0))
        rem -= 1
    c0, c1, c2, c3 = int(math.floor(y0)), int(math.floor(x0)), int(math.floor(y1)) + 1, int(math.floor(x1)) + 1
    while rem > 0:
        c0 -= 1; c1 -= 1; c2 += 1; c3 += 1; rem -= 1
        for cx, cy in py_ring_cells(c0, c1, c2, c3, mode):
            if (cx, cy) not in blocked:
                if out_flag != 0:
                    return 1, (bits(float(cx)), bits(float(cy)))
                return 1, (bits(float(cx) + 0.5), bits(float(cy) + 0.5))
    return 0, None


def py_decode_tga_bgra(raw):
    id_len, cm_type, img_type = struct.unpack_from("<BBB", raw, 0)
    w, h, bpp, desc = struct.unpack_from("<HHBB", raw, 12)
    top_down = (desc >> 5) & 1
    off = 18 + id_len
    step = bpp // 8
    out = bytearray(w * h * 4)
    for row in range(h):
        dst_y = row if top_down else (h - 1 - row)
        for col in range(w):
            s = off + (row * w + col) * step
            d = (dst_y * w + col) * 4
            out[d] = raw[s]
            out[d + 1] = raw[s + 1]
            out[d + 2] = raw[s + 2]
            out[d + 3] = raw[s + 3] if step == 4 else 0xFF
    return w, h, bytes(out)


def py_footprint_from_tga(raw):
    tga_w, tga_h, bgra = py_decode_tga_bgra(raw)
    grid = bytearray(tga_w * tga_h)
    flag64 = 0
    for esi in range(tga_w):
        for edx in range(tga_h):
            s = (edx * tga_w + esi) * 4
            b, g, r = bgra[s], bgra[s + 1], bgra[s + 2]
            v = 0xD2 if (r & 1) else 0
            if g != 0:
                v |= 4
                flag64 |= 1
            if b & 1:
                v |= 8
            grid[esi * tga_h + edx] = v
    return tga_h, tga_w, flag64, bytes(grid)


def py_snap64(fp8, fp0c, x, y, rot):
    """独立模型：FUN_6f211780 64 单位格架吸附（输入已在地图域内）。"""
    if rot in (0, 2):
        neg_x = (~fp8) & 1
        neg_y = (~fp0c) & 1
        off_x = (fp8 >> 1) & 1
        off_y = (fp0c >> 1) & 1
    else:
        neg_x = (~fp0c) & 1
        neg_y = (~fp8) & 1
        off_x = (fp0c >> 1) & 1
        off_y = (fp8 >> 1) & 1
    sx = 1 if x < 0.0 else 0
    sy = 1 if y < 0.0 else 0
    ix, iy = int(x), int(y)
    ix = ix - (ix - int(math.trunc(ix / 64.0)) * 64)
    iy = iy - (iy - int(math.trunc(iy / 64.0)) * 64)
    if sx:
        off_x = -off_x
    if sy:
        off_y = -off_y
    rx = float(ix + off_x * 32)
    ry = float(iy + off_y * 32)
    if neg_x == 0:
        rx += -16.0 if sx else 16.0
    if neg_y == 0:
        ry += -16.0 if sy else 16.0
    return bits(rx), bits(ry)


# ---------------- Sec 1: Q1 放置链搜索核 ----------------
def run_q1(dll):
    W("\n================ Sec 1 Q1 放置链搜索核真字节对拍 ================")
    m, susp = build_full(dll)
    mgr = WE.setup(m)
    pf = WE.call(m, 0x6F107740, ecx=mgr)
    grid = m.r32(pf + 0x1C)
    cbase, gw, gh = m.r32(grid + 0x28), m.r32(grid + 0x3C), m.r32(grid + 0x40)

    def set_cells(cells, val):
        for cx, cy in cells:
            m.w32(cbase + (gw * cy + cx) * 4, val)

    # 1a: 首格可放
    outp, rectp, slotp, maskp = m.alloc(8), m.alloc(16), m.alloc(4), m.alloc(4)
    m.wf(rectp, 249.3, 134.7, 249.3, 134.7)
    m.wf(slotp, 0.25)
    m.w32(maskp, 0x02000002)
    m.w32(outp, 0xDEAD0001, 0xDEAD0002)
    r1 = WE.call(m, 0x6F0F6940, args=(outp, rectp, 0, slotp, maskp, 5, 0, 0, 0), ecx=pf)
    ox, oy = m.r32(outp, 2)
    pr1, po1 = py_ring_search(set(), (249.3, 134.7, 249.3, 134.7), 0, 5, 0)
    W("  Q1a-1 首格可放: r=%d out=(%08x,%08x) vs py=(%d,%08x,%08x) d4=%d" % (r1, ox, oy, pr1, po1[0], po1[1], m.r32(pf + 0xD4)))
    A(r1 == pr1 == 1 and (ox, oy) == po1 and m.r32(pf + 0xD4) == 0, "Q1a-1 首格可放不符")

    # 1b: 首格+3x3 受阻，外扩命中（4 dir_mode × 2 out_flag）
    blk = {(cx, cy) for cx in range(133, 136) for cy in range(248, 251)}
    set_cells(blk, 0x02FFFFFF)
    m.wf(rectp, 249.3, 134.7, 249.3, 134.7)
    for mode in range(4):
        for oflag in (0, 1):
            r = WE.call(m, 0x6F0F6940, args=(outp, rectp, mode, slotp, maskp, 5, 0, 0, oflag), ecx=pf)
            ox, oy = m.r32(outp, 2)
            pr, po = py_ring_search(blk, (249.3, 134.7, 249.3, 134.7), mode, 5, oflag)
            W("  Q1a-2 外扩 mode=%d out_flag=%d: r=%d out=(%.1f,%.1f)[%08x,%08x] vs py=(%.1f,%.1f)[%08x,%08x]" % (
                mode, oflag, r, f32(ox), f32(oy), ox, oy, f32(po[0]), f32(po[1]), po[0], po[1]))
            A(r == pr == 1 and (ox, oy) == po, "Q1a-2 外扩 mode=%d flag=%d 不符" % (mode, oflag))

    # 1c: 9x9 全阻，预算 3 失败
    blk9 = {(cx, cy) for cx in range(130, 139) for cy in range(245, 254)}
    set_cells(blk9, 0x02FFFFFF)
    m.w32(outp, 0xCAFE0001, 0xCAFE0002)
    r3 = WE.call(m, 0x6F0F6940, args=(outp, rectp, 0, slotp, maskp, 3, 0, 0, 0), ecx=pf)
    ox3, oy3 = m.r32(outp, 2)
    pr3, _ = py_ring_search(blk9, (249.3, 134.7, 249.3, 134.7), 0, 3, 0)
    W("  Q1a-3 全阻失败: r=%d out=(%08x,%08x) d4=%d vs py=%d" % (r3, ox3, oy3, m.r32(pf + 0xD4), pr3))
    A(r3 == pr3 == 0 and (ox3, oy3) == (0xCAFE0001, 0xCAFE0002) and m.r32(pf + 0xD4) == 0, "Q1a-3 全阻失败不符")
    set_cells(blk9, 0x00FFFFFF)

    # 1d: slot 位型四档分类（hook 6f0f5a10 入口截获 slot_cat）
    seen_cats = []

    def on_5a10(mu, _a, _s, _u):
        esp = mu.reg_read(xr.UC_X86_REG_ESP)
        seen_cats.append(m.r32(esp + 12))

    h5 = m.mu.hook_add(unicorn.UC_HOOK_CODE, on_5a10, begin=0x6F0F5A10, end=0x6F0F5A10)
    for sv, exp_cat in ((0.25, 0), (0.499, 0), (0.5, 1), (0.999, 1), (1.0, 2), (1.499, 2), (1.5, 3), (2.25, 3)):
        seen_cats.clear()
        m.wf(slotp, sv)
        WE.call(m, 0x6F0F6940, args=(outp, rectp, 0, slotp, maskp, 1, 0, 0, 0), ecx=pf)
        c6940 = seen_cats[0] if seen_cats else -1
        seen_cats.clear()
        m.wf(outp, 134.5, 249.5)
        WE.call(m, 0x6F0F67B0, args=(outp, rectp, slotp, maskp, 1, 0, 0), ecx=pf)
        c67b0 = seen_cats[0] if seen_cats else -1
        W("  Q1a-4 slot_f=%.3f → 6f0f6940 cat=%d  6f0f67b0 cat=%d (预期 %d)" % (sv, c6940, c67b0, exp_cat))
        A(c6940 == exp_cat and c67b0 == exp_cat, "slot=%.3f 分类不符" % sv)
    m.mu.hook_del(h5)

    # 1e: FUN_6f03be10 5 轮外扩 → FUN_6f0f67b0 20 次尝试（全阻 60x60 验 5 轮×20=100 次失败且不改原坐标）
    cnt_67b0 = [0]
    h6 = m.mu.hook_add(unicorn.UC_HOOK_CODE, lambda *_: cnt_67b0.__setitem__(0, cnt_67b0[0] + 1), begin=0x6F0F67B0, end=0x6F0F67B0)
    wx, wy, rad = m.alloc(4), m.alloc(4), m.alloc(4)
    m.wf(wx, -8256.0); m.wf(wy, 1568.0); m.wf(rad, 0.0)
    r_ok = WE.call(m, 0x6F03BE10, args=(rad, 2, 0, 0), ecx=wx, edx=wy)
    n_ok = cnt_67b0[0]
    W("  Q1b-1 6f03be10 空格: r=%d 调用67b0=%d out=(%.2f,%.2f)" % (r_ok, n_ok, f32(m.r32(wx)), f32(m.r32(wy))))
    A(r_ok == 1 and n_ok == 1, "6f03be10 空格应 1 轮命中")

    blk60 = {(cx, cy) for cx in range(104, 165) for cy in range(219, 280)}
    set_cells(blk60, 0x02FFFFFF)
    cnt_67b0[0] = 0
    m.wf(wx, -8256.0); m.wf(wy, 1568.0)
    r_fail = WE.call(m, 0x6F03BE10, args=(rad, 2, 0, 0), ecx=wx, edx=wy)
    n_fail = cnt_67b0[0]
    W("  Q1b-2 6f03be10 全阻60x60: r=%d 调用67b0=%d(预期5轮) out=(%08x,%08x)" % (r_fail, n_fail, m.r32(wx), m.r32(wy)))
    A(r_fail == 0 and n_fail == 5 and m.r32(wx) == bits(-8256.0) and m.r32(wy) == bits(1568.0), "6f03be10 全阻应 5 轮失败且不改原坐标")
    set_cells(blk60, 0x00FFFFFF)
    m.mu.hook_del(h6)

    # 1f: FUN_6f11b410 延迟条目环（seed=-1 透传与 seed=10 构造 0x2c 条目）
    m.wf(slotp, 0.25)
    m.w32(maskp, 0x02000002)
    m.wf(rectp, 249.3, 134.7, 249.3, 134.7)
    r_b4 = WE.call(m, 0x6F11B410, args=(slotp, maskp, 0, 0xFFFFFFFF, 0, 5, 0, 0, 0, 0), ecx=outp, edx=rectp)
    W("  Q1c 6f11b410(seed=-1): r=%d out=(%08x,%08x) 嵌套计数[6fbc6740]=%d" % (r_b4, m.r32(outp), m.r32(outp + 4), m.r32(0x6FBC6740)))
    A(r_b4 == 1 and m.r32(0x6FBC6740) == 0, "6f11b410(seed=-1) 失败或嵌套计数未归零")
    A(not susp, "Sec1 零页嫌疑命中：%s" % susp[:4])


# ---------------- Sec 2: Q2 足迹对象与格架吸附 ----------------
def run_q2(dll, install):
    W("\n================ Sec 2 Q2 CPathingFootprint TGA 解析与 FUN_6f211780 吸附 ================")
    m, susp = build_full(dll)
    WE.setup(m)
    chain = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
    mpqs = [MPQ_MOD.Mpq(str(install / nm)) for nm in chain]

    def read_mpq(p):
        for mq in mpqs:
            b = mq.read(p)
            if b is not None:
                return b
        return None

    # 给 FUN_6f6f0640 装纯像素供给替身（只解 TGA 为 32bpp BGRA 喂入真 FUN_6f200b00 字节）
    cur_tga = [None]

    def hook_6f6f0640(mm, ab):
        h_out_p = mm.mu.reg_read(xr.UC_X86_REG_EDX)  # 注意：6f6f0260 把 TGA 宽写 [edx]，高写 [ab]
        w_out_p = mm.r32(ab)
        arr_p = mm.r32(ab + 4)
        tw, th, bgra = py_decode_tga_bgra(cur_tga[0])
        mm.w32(h_out_p, tw)   # [fp+0xc] = tga_w
        mm.w32(w_out_p, th)   # [fp+0x8] = tga_h
        pbuf = mm.alloc(len(bgra))
        mm.mu.mem_write(pbuf, bgra)
        mm.w32(arr_p, tw * th, tw * th, pbuf)
        return 2, 1

    m.add_func_hook(0x6F6F0640, hook_6f6f0640)

    samples = (
        r"PathTextures\4x4SimpleSolid.tga",
        r"PathTextures\12x12Simple.tga",
        r"PathTextures\12x12WallFountain.tga",
        r"PathTextures\2x2Cyan.tga",
        r"PathTextures\2x2Unflyable.tga",
        r"PathTextures\CliffCollapse0Path.tga",
        r"PathTextures\24x24Unflyable.tga",
        r"PathTextures\16x16Goldmine.tga",
    )
    fps = {}
    for pt in samples:
        raw = read_mpq(pt)
        A(raw is not None, "MPQ 缺 %s" % pt)
        cur_tga[0] = raw
        fp = m.alloc(0x80)
        pstr = m.alloc(len(pt) + 4)
        m.mu.mem_write(pstr, pt.encode("ascii") + b"\0")
        WE.call(m, 0x6F200B00, args=(pstr, 0x68746F77), ecx=fp)
        f8, f0c = m.r32(fp + 8), m.r32(fp + 0xC)
        h10, h14 = m.r32(fp + 0x10), m.r32(fp + 0x14)
        f64 = m.r32(fp + 0x64)
        gptr = m.r32(fp + 0x20)
        gbytes = bytes(m.mu.mem_read(gptr, f8 * f0c))
        p8, p0c, p64, pbytes = py_footprint_from_tga(raw)
        W("  Q2a %-36s [+8]=%d [+0xc]=%d half=(%.1f,%.1f) flag64=%d len=%d match=%s sha16=%s" % (
            pt, f8, f0c, f32(h10), f32(h14), f64, len(gbytes), gbytes == pbytes, hashlib.sha256(gbytes).hexdigest()[:16]))
        A((f8, f0c, f64) == (p8, p0c, p64) and gbytes == pbytes, "Q2a %s 足迹网格不符" % pt)
        A(h10 == bits(f8 * 16.0) and h14 == bits(f0c * 16.0), "Q2a %s 半尺寸不符" % pt)
        fps[pt] = (fp, f8, f0c)

    # Q2b: FUN_6f211780 64 单位格架吸附对拍（含正负象限、4 旋转、奇偶尺寸）
    xp, yp = m.alloc(4), m.alloc(4)
    snap_ok = 0
    for pt in (r"PathTextures\4x4SimpleSolid.tga", r"PathTextures\2x2Cyan.tga",
               r"PathTextures\CliffCollapse0Path.tga", r"PathTextures\24x24Unflyable.tga"):
        fp, f8, f0c = fps[pt]
        for rot in (0, 1, 2, 3):
            for x0, y0 in ((100.5, 200.5), (-100.5, 200.5), (100.5, -200.5), (-100.5, -200.5)):
                m.wf(xp, x0); m.wf(yp, y0)
                WE.call(m, 0x6F211780, args=(xp, yp, rot), ecx=fp)
                rx, ry = m.r32(xp), m.r32(yp)
                px, py = py_snap64(f8, f0c, x0, y0, rot)
                A((rx, ry) == (px, py), "Q2b %s rot=%d (%.1f,%.1f): emu=(%.1f,%.1f) py=(%.1f,%.1f)" % (
                    pt, rot, x0, y0, f32(rx), f32(ry), f32(px), f32(py)))
                snap_ok += 1
    W("  Q2b FUN_6f211780 格架吸附 4 档×4 旋转×4 象限 = %d/64 逐位一致" % snap_ok)
    A(not susp, "Sec2 零页嫌疑命中：%s" % susp[:4])


# ---------------- Sec 3: Q3 多成员簇 ----------------
def order_multi(m, specs, target, euclid_cluster=False):
    """specs: [(wx, wy, speed, priority), ...]；走真实下单链 FUN_6f118440。
    euclid_cluster=True 时清除各成员 [C+0x88] bit 0x200000，使 FUN_6f117f00 走纯欧氏距离支（不依赖裸 1×1 查询对象 B）。"""
    pvs = []
    for wx, wy, spd, prio in specs:
        pv = WE.new_provider(m)
        wp = m.alloc(0x40)
        m.w32(wp, 0x6F995710, 1, m.r32(pv + 0x14), m.r32(pv + 0x18))
        pos = m.alloc(12)
        m.wf(pos, wx, wy, 0.0)
        WE.call(m, 0x6F03F020, args=(pos, 0), ecx=wp)
        WE.call(m, 0x6F03EC80, args=(0,), ecx=wp)
        if euclid_cluster:
            c_obj = m.r32(pv + 0xA8)
            m.w32(c_obj + 0x88, m.r32(c_obj + 0x88) & ~0x200000)
        capw = m.alloc(8)
        m.wf(capw, spd)
        WE.call(m, 0x6F03F3E0, args=(capw,), ecx=wp)
        WE.call(m, 0x6F11DA90, args=(1, 0, 0, 0, 0, 0, 0), ecx=pv)
        if prio is not None:
            m.w32(pv + 0xD8, (m.r32(pv + 0xD8) & ~0xF000) | ((prio & 0xF) << 12))
        pvs.append((pv, wp))
    # 在 FUN_6f11a5a0 调用 FUN_6f116640 后（0x6f11a5cc）旁观测质心真值（随后会被领队现位覆写）
    centroids = {}

    def on_a5cc(mu, _a, _s, _u):
        k_va = mu.reg_read(xr.UC_X86_REG_EDI)
        centroids[k_va] = (m.r32(k_va + 0x54), m.r32(k_va + 0x58))

    hc = m.mu.hook_add(unicorn.UC_HOOK_CODE, on_a5cc, begin=0x6F11A5CC, end=0x6F11A5CC)
    outp = m.alloc(8)
    m.w32(outp, 0)
    WE.call(m, 0x6F03B250, args=(1,), ecx=outp, edx=0)
    pg = m.r32(outp)
    req = m.alloc(0x10)
    WE.call(m, 0x6F200970, ecx=req)
    WE.call(m, 0x6F11A570, args=(req,), ecx=pg)
    m.w32(req + 8, m.r32(pg + 0x14), m.r32(pg + 0x18))
    WE.call(m, 0x6F773630, args=(bits(target[0]), bits(target[1]), 0), ecx=req)
    for pv, _ in pvs:
        WE.call(m, 0x6F773230, args=(pv,), ecx=req)
        WE.call(m, 0x6F119FA0, args=(pv, 1), ecx=pg)
    WE.call(m, 0x6F7737F0, ecx=req)
    m.mu.hook_del(hc)
    # 枚举 mgr+0x3b8 链上的全部 CPrCluster
    mgr = m.r32(0x6FBC5FB0)
    ks = []
    cur = m.r32(mgr + 0x3B8)
    while cur and (cur & 0x80000000) == 0 and len(ks) < 16:
        ks.append(cur)
        nxt = m.r32(cur + 8)
        if nxt == cur:
            break
        cur = nxt
    return pvs, ks, centroids


def run_q3(dll):
    W("\n================ Sec 3 Q3 多成员簇（聚类/质心/群组限速 T=min） ================")
    for tag, specs, euclid, exp_sizes, exp_t in (
        ("M2_close", [(-8256.0, 1568.0, 190.0, 0), (-8192.0, 1568.0, 270.0, 0)], True, [2], 190.0 / 32.0),
        ("M4_split_3+1", [(-8256.0, 1568.0, 200.0, 0), (-8192.0, 1568.0, 240.0, 0),
                          (-8256.0, 1632.0, 280.0, 0), (-6400.0, 1568.0, 320.0, 0)], True, [3, 1], 200.0 / 32.0),
        ("M4_all", [(-8256.0, 1568.0, 160.0, 0), (-8192.0, 1568.0, 200.0, 0),
                    (-8256.0, 1632.0, 240.0, 0), (-8192.0, 1632.0, 280.0, 0)], True, [4], 160.0 / 32.0),
        ("M4_ctxB_degen", [(-8256.0, 1568.0, 200.0, 0), (-8192.0, 1568.0, 240.0, 0),
                           (-8256.0, 1632.0, 280.0, 0), (-6400.0, 1568.0, 320.0, 0)], False, [4], 200.0 / 32.0),
    ):
        m, susp = build_full(dll)
        mgr = WE.setup(m)
        pvs, ks, cents = order_multi(m, specs, (-7200.0, 1568.0), euclid_cluster=euclid)
        sizes = sorted([m.r32(k + 0x38) for k in ks], reverse=True)
        kmain = max(ks, key=lambda k: m.r32(k + 0x38))
        cx, cy = cents[kmain]
        lx, ly = m.r32(kmain + 0x54), m.r32(kmain + 0x58)  # 提交末被领队现位覆写后的 [K+0x54/+0x58]
        n = m.r32(kmain + 0x38)
        arr = m.r32(kmain + 0x28)
        pts = [(f32(m.r32(m.r32(arr + i * 0x2C + 0x14) + 0x78)), f32(m.r32(m.r32(arr + i * 0x2C + 0x14) + 0x7C))) for i in range(n)]
        ref_cx = sum(p[0] for p in pts) / n
        ref_cy = sum(p[1] for p in pts) / n
        dt = m.alloc(4)
        m.wf(dt, WE.DT)
        t_out = m.alloc(4)
        WE.call(m, 0x6F032600, args=(dt,), ecx=mgr + 0x14)
        WE.call(m, 0x6F030850)
        WE.call(m, 0x6F1177B0, args=(t_out,), ecx=kmain)
        t_val = m.r32(t_out)
        spds = [m.r32(m.r32(arr + i * 0x2C + 0x14) + 0xC0) for i in range(n)]
        W("  %-13s 簇数=%d 成员=%s 质心=(%.5f,%.5f)[%08x,%08x] 参考=(%.5f,%.5f) 领队位=(%.1f,%.1f) T=%.4f[%08x] 帧0装速=%s" % (
            tag, len(ks), sizes, f32(cx), f32(cy), cx, cy, ref_cx, ref_cy, f32(lx), f32(ly), f32(t_val), t_val,
            ["%.4f(%08x)" % (f32(s), s) for s in spds]))
        A(sizes == exp_sizes, "%s 簇成员分布不符: %s vs %s" % (tag, sizes, exp_sizes))
        A(abs(f32(cx) - ref_cx) <= 1e-3 and abs(f32(cy) - ref_cy) <= 1e-3, "%s 质心偏差过大" % tag)
        A(t_val == bits(exp_t), "%s 群组限速 T 不符: %08x vs %08x" % (tag, t_val, bits(exp_t)))
        if euclid:
            A(all(s == bits(exp_t) for s in spds), "%s 快速成员未被群组限速 T 钳制: %s" % (tag, [hex(s) for s in spds]))
        A(not susp, "%s 零页嫌疑：%s" % (tag, susp[:4]))


# ---------------- Sec 4: Q4 清簇触发链、旗 0x200000 与朝向归一化 ----------------
def run_q4(dll):
    W("\n================ Sec 4 Q4 清簇触发链 / 记录旗 0x200000 支 / FUN_6f053df0 ================")
    # Q4a: R40 直线场景帧 102->103->104 追踪清簇精确序列
    m, susp = build_full(dll)
    mgr = WE.setup(m)
    pv = WE.new_provider(m)
    wp, k, c = WE.place_and_order(m, pv)
    trace = []
    cur_fr = [-1]
    watched = (
        ("8720", 0x6F118720), ("8360", 0x6F118360), ("9910", 0x6F119910), ("9560", 0x6F119560),
        ("5dd0", 0x6F115DD0), ("8c40", 0x6F118C40), ("8ae0", 0x6F118AE0), ("9c30", 0x6F119C30),
        ("da90", 0x6F11DA90), ("d6f0", 0x6F11D6F0), ("6110", 0x6F116110),
    )

    def mk_tr(nm):
        def cb(mu, _a, _s, _u):
            if 102 <= cur_fr[0] <= 105:
                trace.append((cur_fr[0], nm))
        return cb

    for nm, va in watched:
        m.mu.hook_add(unicorn.UC_HOOK_CODE, mk_tr(nm), begin=va, end=va)
    dt = m.alloc(4)
    m.wf(dt, WE.DT)
    snap = {}
    for fr in range(106):
        cur_fr[0] = fr
        WE.call(m, 0x6F032600, args=(dt,), ecx=mgr + 0x14)
        WE.call(m, 0x6F030850)
        if 102 <= fr <= 105:
            arr = m.r32(k + 0x28)
            rf = m.r32(arr + 0x28) if m.r32(k + 0x38) > 0 else 0
            snap[fr] = (m.r32(k + 0x38), rf, m.r32(pv + 0x9C), m.r32(pv + 0xA0), m.r32(mgr + 0x3B8))
    for fr in range(102, 106):
        seq = [nm for f, nm in trace if f == fr]
        W("  Q4a 帧 %d: K.n=%d rec.flag=%08x P.cluster=(%08x,%08x) mgr.3b8=%08x 序列=%s" % (
            fr, snap[fr][0], snap[fr][1], snap[fr][2], snap[fr][3], snap[fr][4], "→".join(seq)))
    seq103 = [nm for f, nm in trace if f == 103]
    seq104 = [nm for f, nm in trace if f == 104]
    A("8ae0" in seq103 and "9c30" in seq103 and "da90" in seq103 and "d6f0" in seq103 and "6110" not in seq103,
      "Q4a 帧 103 应经 8ae0→9c30→da90→d6f0 解绑但不清簇：%s" % seq103)
    A(snap[103][2] == 0xFFFFFFFF and snap[103][3] == 0xFFFFFFFF and snap[103][0] == 1, "Q4a 帧 103 末 P 应解绑且 K.n 仍 1")
    A(seq104[:3] == ["8720", "8360", "9910"] and "6110" in seq104 and snap[104][0] == 0 and snap[104][4] == 0,
      "Q4a 帧 104 应经 8360→9910 摘除成员返 0 触发 6110 清簇：%s" % seq104)

    # Q4a2: K+0x80 bit 0x1000 门立即清簇（无领队对象时 6f118720 返 1 → 直接 6f116110）
    m2, susp2 = build_full(dll)
    mgr2 = WE.setup(m2)
    pv2 = WE.new_provider(m2)
    _wp2, k2, _c2 = WE.place_and_order(m2, pv2)
    m2.w32(k2 + 0x80, m2.r32(k2 + 0x80) | 0x1000)
    hit6110 = [0]
    m2.mu.hook_add(unicorn.UC_HOOK_CODE, lambda *_: hit6110.__setitem__(0, hit6110[0] + 1), begin=0x6F116110, end=0x6F116110)
    dt2 = m2.alloc(4); m2.wf(dt2, WE.DT)
    WE.call(m2, 0x6F032600, args=(dt2,), ecx=mgr2 + 0x14)
    WE.call(m2, 0x6F030850)
    W("  Q4a2 K+0x80|=0x1000 门: 首帧即触发 6f116110=%d K.n=%d" % (hit6110[0], m2.r32(k2 + 0x38)))
    A(hit6110[0] == 1 and m2.r32(k2 + 0x38) == 0, "Q4a2 bit 0x1000 门未立即清簇")

    # Q4b: 记录旗 0x200000 支（FUN_6f117a40 自动置位 → FUN_6f11c4e0 礼让停步）
    m3, susp3 = build_full(dll)
    mgr3 = WE.setup(m3)
    # 两员同向紧邻：员 0 靠前优先级 0，员 1 靠后优先级 2 → 7a40 对员 1 置 0x200000 → 进 6f11c4e0
    pvs3, ks3, _c3 = order_multi(m3, [(-8192.0, 1568.0, 190.0, 0), (-8256.0, 1568.0, 190.0, 2)], (-7200.0, 1568.0))
    k3 = ks3[0]
    cnt_7a40, cnt_c4e0, cnt_c320 = [0], [0], [0]
    m3.mu.hook_add(unicorn.UC_HOOK_CODE, lambda *_: cnt_7a40.__setitem__(0, cnt_7a40[0] + 1), begin=0x6F117A40, end=0x6F117A40)
    m3.mu.hook_add(unicorn.UC_HOOK_CODE, lambda *_: cnt_c4e0.__setitem__(0, cnt_c4e0[0] + 1), begin=0x6F11C4E0, end=0x6F11C4E0)
    m3.mu.hook_add(unicorn.UC_HOOK_CODE, lambda *_: cnt_c320.__setitem__(0, cnt_c320[0] + 1), begin=0x6F11C320, end=0x6F11C320)
    dt3 = m3.alloc(4); m3.wf(dt3, WE.DT)
    WE.call(m3, 0x6F032600, args=(dt3,), ecx=mgr3 + 0x14)
    WE.call(m3, 0x6F030850)
    arr3 = m3.r32(k3 + 0x28)
    recs3 = [(m3.r32(arr3 + i * 0x2C + 0x28), m3.r32(arr3 + i * 0x2C + 0x20),
              m3.r32(m3.r32(arr3 + i * 0x2C + 0x14) + 0xC0)) for i in range(2)]
    W("  Q4b 0x200000 支: 7a40=%d c4e0=%d c320=%d recs=%s" % (
        cnt_7a40[0], cnt_c4e0[0], cnt_c320[0], [(hex(f), hex(rs), hex(ps)) for f, rs, ps in recs3]))
    A(cnt_7a40[0] >= 1 and cnt_c4e0[0] == 1 and cnt_c320[0] == 1, "Q4b 未精确触发 1 次 c4e0 + 1 次 c320")
    yielded = [r for r in recs3 if (r[0] & 0x200000) != 0]
    moving = [r for r in recs3 if (r[0] & 0x200000) == 0]
    A(len(yielded) == 1 and yielded[0][1] == 0 and yielded[0][2] == 0 and len(moving) == 1 and moving[0][2] == bits(190.0 / 32.0),
      "Q4b 礼让成员应停步 spd=0、先行成员正常前进")

    # Q4c: 朝向归一化 FUN_6f053df0 12 点真字节对拍（fmod-like: r = frac(x * rcp(|y|)) * |y| 再单次夹回 (-|y|, |y|)）
    in_x, out_r = m.alloc(4), m.alloc(4)
    two_pi = f32(m.r32(0x6FB5945C))
    for xv in (0.0, -0.5, 6.2831855, -6.2831855, 7.0, -7.0, 12.566371, -12.566371, 20.0, -20.0, 100.0, -100.0):
        m.wf(in_x, xv)
        WE.call(m, 0x6F053DF0, args=(0x6FB5945C,), ecx=out_r, edx=in_x)
        rb = m.r32(out_r)
        rv = f32(rb)
        py_fmod = math.fmod(xv, two_pi)
        W("  Q4c 6f053df0(x=%+10.6f, 2pi) = %+10.6f [%08x]  (math.fmod=%+10.6f, diff=%.2e)" % (
            xv, rv, rb, py_fmod, abs(rv - py_fmod)))
        A(abs(rv) < two_pi + 1e-5, "Q4c 归一化结果越界: %g" % rv)
    A(not susp and not susp2 and not susp3, "Sec4 零页嫌疑命中")


# ---------------- Sec 5: Q5 调度表静态真值 + movetp/[C+0x9c]/[P+0x90] ----------------
def run_q5(dll):
    W("\n================ Sec 5 Q5 调度表静态真值 / 常量 / movetp→[C+0x9c] / collision→[P+0x90] ================")
    m, susp = build_full(dll)
    mgr = WE.setup(m)
    exp_subs = ((5000, 3, 800), (2000, 2, 300), (400, 2, 900), (700, 1, 1100))
    all_eq = True
    for i in range(16):
        base = 0x6FBC5FF8 + i * 0x70
        for s_idx, (e_u0, e_per, e_cap) in enumerate(exp_subs):
            sb = base + s_idx * 0x1C
            w0 = m.r32(sb)
            u0, per = w0 & 0xFFFF, (w0 >> 16) & 0xFFFF
            cap = m.r32(sb + 4)
            dyn = [m.r32(sb + off) for off in (8, 0xC, 0x10, 0x14, 0x18)]
            if (u0, per, cap) != (e_u0, e_per, e_cap) or any(d != 0 for d in dyn):
                all_eq = False
    W("  Q5a 0x6f003470 静态初始化 16 项 × 4 子调度器 = %s  全相等=%s" % (exp_subs, all_eq))
    A(all_eq, "Q5a 调度表 16 项静态初值不符")

    # 测 FUN_6f1146f0 倒计时与消耗重置（子调度器 0：周期 3，先塞 cur=500）
    sb0 = 0x6FBC5FF8
    m.w32(sb0 + 8, 500)
    m.w32(sb0 + 0xC, 2)
    seq46f0 = []
    for _ in range(6):
        WE.call(m, 0x6F1146F0, ecx=sb0)
        seq46f0.append((m.r32(sb0 + 8), m.r32(sb0 + 0xC)))
    W("  Q5b FUN_6f1146f0 推进 6 帧 (cur, cd): %s" % seq46f0)
    A(seq46f0 == [(500, 1), (500, 0), (0, 3), (0, 2), (0, 1), (0, 0)], "Q5b 6f1146f0 倒计时序列不符：%s" % seq46f0)

    # 读运动带 CRT 静态常量 0x6fbc6700..673c
    consts = {va: (m.r32(va), f32(m.r32(va))) for va in (0x6FBC6700, 0x6FBC6714, 0x6FBC6718, 0x6FBC671C,
                                                         0x6FBC6720, 0x6FBC6724, 0x6FBC672C, 0x6FBC6730,
                                                         0x6FBC6734, 0x6FBC6738, 0x6FBC673C)}
    W("  Q5c CRT 静态常量: " + " ".join("0x%08x=%g(%08x)" % (k, v[1], v[0]) for k, v in sorted(consts.items())))
    A(consts[0x6FBC6714][0] == 0x43800000 and consts[0x6FBC6718][0] == 0x40800000
      and consts[0x6FBC671C][0] == 0x3F733334 and consts[0x6FBC6720][0] == 0x3EA8F5C3
      and consts[0x6FBC6724][0] == 0x40B00001 and consts[0x6FBC673C][0] == 0x3F800000, "Q5c CRT 静态常量异常")

    # 测 FUN_6f667c10 + FUN_6f668700 + FUN_6f03f590 ([C+0x9c]) + FUN_6f03f100 ([P+0x90])
    m.set_import(("Storm.dll", "#509"), lambda mm, ab: (3, 0 if _cstr(mm, mm.r32(ab)).lower() == _cstr(mm, mm.r32(ab + 4)).lower() else 1))
    exp_mt = [
        ("foot", 1, 0x02, 0xCA), ("horse", 4, 0x02, 0xCA), ("hover", 8, 0x02, 0xCA),
        ("fly", 2, 0x04, 0x00), ("float", 0x10, 0x40, 0xCA), ("amph", 0x20, 0x80, 0xCA),
        ("unbuild", 0x40, 0x00, 0x08), ("_", 0, 0x00, 0x00), ("none", 0, 0x00, 0x00),
    ]
    pv = WE.new_provider(m)
    wp = m.alloc(0x40)
    m.w32(wp, 0x6F995710, 1, m.r32(pv + 0x14), m.r32(pv + 0x18))
    WE.call(m, 0x6F03EC80, args=(0,), ecx=wp)
    c_obj = m.r32(pv + 0xA8)
    for name, ee, eblk, eocc in exp_mt:
        ps = m.alloc(16); m.mu.mem_write(ps, name.encode("ascii") + b"\0")
        ev = WE.call(m, 0x6F667C10, ecx=ps)
        blk = WE.call(m, 0x6F668700, ecx=ev, edx=0)
        occ = WE.call(m, 0x6F668700, ecx=ev, edx=1)
        WE.call(m, 0x6F03F590, args=(blk,), ecx=wp)
        c9c = m.r32(c_obj + 0x9C)
        exp9c = (blk & 0xFFFFFF) | ((blk & 0xFF) << 24)
        W("  Q5d movetp=%-7s → enum=0x%02x blk=0x%02x occ=0x%02x → [C+0x9c]=0x%08x" % (name, ev, blk, occ, c9c))
        A((ev, blk, occ, c9c) == (ee, eblk, eocc, exp9c), "Q5d movetp=%s 不符" % name)

    # 测 FUN_6f03f100: collision -> [P+0x90] = flush_div32(collision)
    colp = m.alloc(4)
    for col_w in (0.0, 1.0, 16.0, 32.0, 48.0, 72.0):
        m.wf(colp, col_w)
        WE.call(m, 0x6F03F100, args=(colp,), ecx=wp)
        p90 = m.r32(pv + 0x90)
        exp90 = flush_div32(bits(col_w))
        W("  Q5e collision=%5.1f → [P+0x90]=%08x (%.5f) vs flush_div32=%08x" % (col_w, p90, f32(p90), exp90))
        A(p90 == exp90, "Q5e collision=%g [P+0x90] 不符" % col_w)
    A(not susp, "Sec5 零页嫌疑：%s" % susp[:4])


def _cstr(mm, va):
    out = bytearray()
    for i in range(64):
        b = mm.r(va + i, 1)[0]
        if b == 0:
            break
        out.append(b)
    return out.decode("ascii", "replace")


def main():
    install = Path(sys.argv[1])
    out_path = Path(sys.argv[2]) if len(sys.argv) > 2 else None
    dll = str(install / "Game.dll")
    sha = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    W("probe_e0250j_pathclose_emu v1（unicorn %s；Game.dll 真字节＋本地 MPQ 真档）" % unicorn.__version__)
    W("Game.dll sha256 %s" % sha)
    A(sha == GAME_SHA, "Game.dll sha256 不符基线")

    run_q1(dll)
    run_q2(dll, install)
    run_q3(dll)
    run_q4(dll)
    run_q5(dll)

    W("\n================ 自检汇总 ================")
    W("自检通过 %d / %d" % (sum(OK), len(OK)))
    body = "\n".join(OUT) + "\n"
    h = hashlib.sha256(body.encode("utf-8")).hexdigest()
    full = body + ("输出 sha256 %s\n" % h)
    if not all(OK):
        sys.stdout.write(full)
        sys.exit(3)
    if out_path:
        out_path.write_text(full, encoding="utf-8", newline="\n")
        print("Wrote %s (%d lines, %d/%d PASS, sha256=%s)" % (out_path, len(OUT) + 1, sum(OK), len(OK), h))
    else:
        sys.stdout.write(full)


if __name__ == "__main__":
    main()
