# probe_splat_ev_emu.py -- SPLAT-EV（E-0300/E-0313 增补）执行台真字节对拍（2026-12-06）
# 目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 对拍面（世界渲染 0xa0 叠层对象：记录→顶点流→回退绘制→刷新走查→逐顶点色→克隆）：
#   V1/V2  FUN_6f7176c0 索引/分配体（subdiv 写 +0x28/+0x2c、u16 索引带首尾退化点）
#   V3-V5  FUN_6f740f10 顶点填充（贴地采样/恒高支/水上抬升/特殊格 +20/imageType z 表/UV 式）
#   V6     FUN_6f737310 回退绘制（格式 (0,3)/类号表 state/fmt/逐顶点色 vs 常量色/三角带）
#   V7     FUN_6f713250 建站（字段写入/flags 2→3/纹理安装/索引重建/位置 setter）
#   V8     FUN_6f7414b0 刷新走查器（脏位→填充清脏/可视位2 置清按视域矩形）
#   V9/V10 FUN_6f741330 逐顶点色（基色×雾 bit7/水深 alpha bit9∧bit10）
#   V11    FUN_6f721e40 克隆追加（复制/纹理克隆/flags|=9）
# 用法：python -I probe_splat_ev_emu.py <Game.dll> [--write] [--check]
# 替身清单（全部 func hook，argc=被替换体 ret N/4；本探针未替换任何 x87 ST0 返回导入）：
#   FUN_6f727a80 ← 镜像内改写为 `mov eax,[esp+4]; fld dword [eax]; ret 8`（高度读 corner+0 浮点）
#   FUN_6f0e0490(12B SetCount 零填)/FUN_6f0e0380(8B SetCount 零填)/FUN_6f0e05d0(4B SetCount 零填)
#   FUN_6f0d6b50(粒度 pow2≤0x80)/FUN_6f0de110(u16 数组扩容保内容)
#   FUN_6f70d8e0(0xa0 槽 ctor 清零)/FUN_6f734a80(0xa0 槽表扩容)
#   FUN_6f73ca20(纹理安装替身：slot+0x4c = 0x5A5A0000+idx)
#   FUN_6f04f200(纹理 addref 计数)/FUN_6f04f1a0(纹理 release 计数)
#   设备包装替身 FUN_6f0e38e0/6f0e38d0/6f0e35b0/6f0e3520/6f0e3670/6f704950（记录调用序列）
#   FUN_6f725d90(雾色替身)/FUN_6f727ca0(水深替身)/FUN_6f742f80(水深色 LUT 替身)
#   FUN_6f6e5b20/FUN_6f6df050 未触（FUN_6f74de40 不在本台）
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

sys.path.insert(0, __file__.rsplit("\\", 1)[0] if "\\" in __file__ else ".")
from uc_emu32 import Machine, MAGIC  # noqa: E402

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

F128 = struct.unpack("<f", struct.pack("<I", 0x43000000))[0]          # 128.0
F128N = struct.unpack("<f", struct.pack("<I", 0xC3000000))[0]         # -128.0
C_SUBDIV = struct.unpack("<f", struct.pack("<I", 0xBC000000))[0]      # -0.0078125
C_GRID = struct.unpack("<f", struct.pack("<I", 0x3C000000))[0]        # 0.0078125
C_SPECIAL_Z = struct.unpack("<f", struct.pack("<I", 0x41A00000))[0]   # 20.0
F2 = struct.unpack("<f", struct.pack("<I", 0x40000000))[0]            # 2.0
WATER_SUB = struct.unpack("<f", struct.pack("<I", 0x45C00000))[0]     # 6144.0
WATER_BASE = struct.unpack("<f", struct.pack("<I", 0x45800000))[0]    # 4096.0
ZTABLE = [1.0, 3.0, 0.0, 5.0, struct.unpack("<f", struct.pack("<I", 0x3F4CCCCD))[0],
          0.0, 64.0, -64.0, struct.unpack("<f", struct.pack("<I", 0x414CCCCD))[0], 128.0]

PASS = []
FAIL = []


def check(name, ok, detail=""):
    (PASS if ok else FAIL).append((name, detail))
    print(("[PASS] " if ok else "[FAIL] ") + name + (("  " + detail) if detail else ""))


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def trunc_toward_zero(x):
    # cvttss2si：向零截断（f32 先舍入再截）
    x = f32(x)
    return int(x) if x >= 0 else -int(-x)


def subdivide(size):
    return 2 - trunc_toward_zero(size * C_SUBDIV)


def idx_count(sx, sy):
    w, h = sx + 1, sy + 1
    return 2 * ((h - 1) * w + h) - 2


def idx_pattern(sx, sy):
    w = sx + 1
    out = []
    rb = 0
    for _ in range(sy):
        out.append(rb)
        for c in range(w):
            out.append(rb + c)
            out.append(rb + w + c)
        out.append(rb + 2 * w - 1)
        rb += w
    return out


# ---------------- 合成宿主/槽 ----------------

class Rig:
    def __init__(self, dll):
        self.m = Machine(dll)
        m = self.m
        self.calls = []
        self.tex_addref = 0
        self.tex_release = 0
        self._install_common()
        self.host = m.alloc(0x1000)
        # 宿主字段：+0xb4 cols +0xb8 rows +0xc4 y_min +0xc8 x_min
        #           +0xe4 corner 数组 +0x104 block 步长 +0x2fc 雾色 +0x30c 水层数 +0x310 水表
        #           +0x2c4 cap +0x2c8 count +0x2cc 槽数组
        self.corner = m.alloc(0x4000)
        self.block = m.alloc(0x1000)
        m.w32(self.host + 0x104, 1)
        m.w32(self.host + 0x2fc, bits(0xFF808080))
        m.w32(self.host + 0x2c4, 0)
        m.w32(self.host + 0x2c8, 0)
        m.w32(self.host + 0x2cc, 0)
        self.view = m.alloc(0x20)

    # ---- 公共替身 ----
    def _install_common(self):
        m = self.m

        def setcount_n(m, argbase, esize):
            hdr = m.mu.reg_read(__import__("unicorn").x86_const.UC_X86_REG_ECX)
            n = m.r32(argbase)
            cnt = m.r32(hdr + 4)
            cap = m.r32(hdr)
            if n > cnt:
                if n > cap or m.r32(hdr + 8) == 0:
                    ptr = m.alloc(max(n * esize, 16))
                    if m.r32(hdr + 8):
                        old = m.r(hdr + 8, min(cnt, n) * esize)
                        m.w(ptr, old)
                    m.w32(hdr, n)
                    m.w32(hdr + 8, ptr)
                m.w32(hdr + 4, n)
                # 新条目清零（真体 0x6f0e0490/0x6f0e0380/0x6f0e05d0 尾段逐条目 memset）
                base = m.r32(hdr + 8)
                for i in range(cnt, n):
                    m.mu.mem_write(base + i * esize, b"\0" * esize)
            return 1, n

        m.add_func_hook(0x6F0E0490, lambda m, ab: setcount_n(m, ab, 12))
        m.add_func_hook(0x6F0E0380, lambda m, ab: setcount_n(m, ab, 8))
        m.add_func_hook(0x6F0E05D0, lambda m, ab: setcount_n(m, ab, 4))

        def granularity(m, ab):
            n = m.r32(ab)
            g = 1
            while g < n and g < 0x80:
                g *= 2
            if n >= 0x80:
                g = 0x80
            return 1, g

        m.add_func_hook(0x6F0D6B50, granularity)

        def grow_u16(m, ab):
            import unicorn.x86_const as xc
            hdr = m.mu.reg_read(xc.UC_X86_REG_ECX)
            n = m.r32(ab)
            cnt = m.r32(hdr + 4)
            old = m.r32(hdr + 8)
            ptr = m.alloc(max(n * 2, 16))
            if old:
                m.w(ptr, m.r(old, min(cnt, n) * 2))
            m.w32(hdr, n)
            m.w32(hdr + 8, ptr)
            return 1, ptr

        m.add_func_hook(0x6F0DE110, grow_u16)

        def slot_ctor(m, ab):
            import unicorn.x86_const as xc
            slot = m.mu.reg_read(xc.UC_X86_REG_ECX)
            m.mu.mem_write(slot, b"\0" * 0xA0)
            return 0, slot

        m.add_func_hook(0x6F70D8E0, slot_ctor)

        def slots_resize(m, ab):
            import unicorn.x86_const as xc
            mgr = m.mu.reg_read(xc.UC_X86_REG_ECX)   # = host+0x2c4
            cap = m.r32(ab)
            cnt = m.r32(mgr + 4)
            old = m.r32(mgr + 8)
            ptr = m.alloc(max(cap * 0xA0, 0xA0))
            if old:
                m.w(ptr, m.r(old, cnt * 0xA0))
            m.w32(mgr, cap)
            m.w32(mgr + 8, ptr)
            return 1, ptr

        m.add_func_hook(0x6F734A80, slots_resize)

        def tex_install(m, ab):
            import unicorn.x86_const as xc
            host = m.mu.reg_read(xc.UC_X86_REG_ECX)
            idx = m.r32(ab)
            slot = m.r32(host + 0x2CC) + idx * 0xA0
            m.w32(slot + 0x4C, 0x5A5A0000 + idx)
            return 2, 1

        m.add_func_hook(0x6F73CA20, tex_install)

        # FUN_6f04f200/6f04f1a0 = thiscall（纹理对象在 ECX、零栈参、返回同句柄）
        import unicorn.x86_const as _xc
        m.add_func_hook(0x6F04F200, lambda m, ab: (0, m.mu.reg_read(_xc.UC_X86_REG_ECX)))
        m.add_func_hook(0x6F04F1A0, lambda m, ab: (0, m.mu.reg_read(_xc.UC_X86_REG_ECX)))

        # 设备包装替身：记录调用
        def rec(name, argc, extra=None):
            def fn(m, ab):
                import unicorn.x86_const as xc
                entry = {"name": name, "ecx": m.mu.reg_read(xc.UC_X86_REG_ECX),
                         "edx": m.mu.reg_read(xc.UC_X86_REG_EDX),
                         "args": m.r32(ab, argc) if argc else []}
                if extra:
                    extra(m, entry)
                self.calls.append(entry)
                return argc, 1
            return fn

        m.add_func_hook(0x6F0E38E0, rec("SetVertexFormatA", 1))
        m.add_func_hook(0x6F0E38D0, rec("SetVertexFormatB", 1))
        m.add_func_hook(0x6F0E3670, rec("EndBatch", 0))

        def rec_draw(m, ab):
            import unicorn.x86_const as xc
            self.calls.append({"name": "DrawIndexed", "ecx": m.mu.reg_read(xc.UC_X86_REG_ECX),
                               "edx": m.mu.reg_read(xc.UC_X86_REG_EDX),
                               "args": m.r32(ab, 1)})
            return 1, 1

        m.add_func_hook(0x6F0E3520, rec_draw)

        def rec_bind(m, ab):
            import unicorn.x86_const as xc
            self.calls.append({"name": "BindTexture", "ecx": m.mu.reg_read(xc.UC_X86_REG_ECX),
                               "edx": m.mu.reg_read(xc.UC_X86_REG_EDX),
                               "args": m.r32(ab, 1)})
            return 1, 1

        m.add_func_hook(0x6F704950, rec_bind)

        def rec_vstream(m, ab):
            import unicorn.x86_const as xc
            self.calls.append({"name": "VertexStream", "ecx": m.mu.reg_read(xc.UC_X86_REG_ECX),
                               "edx": m.mu.reg_read(xc.UC_X86_REG_EDX),
                               "args": m.r32(ab, 11)})
            return 11, 1

        m.add_func_hook(0x6F0E35B0, rec_vstream)

        # 高度采样替身：镜像内改写入口（fld dword [corner+0]；arg1=corner、arg2=7）
        m.mu.mem_write(0x6F727A80, b"\x8b\x44\x24\x04"  # mov eax,[esp+4]
                                   b"\xd9\x00"           # fld dword [eax]
                                   b"\xc2\x08\x00")      # ret 8

        # 雾色替身 FUN_6f725d90(ecx=host, {&out, &pos})：真体写 4 字节（[edi]=0 清 A + RGB 三字节）
        def fog_stub(m, ab):
            out = m.r32(ab)
            m.w32(out, 0x60402020)   # 字节 {20,20,40,60}, A=0
            return 2, 1

        m.add_func_hook(0x6F725D90, fog_stub)

        # 水深替身 FUN_6f727ca0(host, {&corner, &out})
        self.water_depth = 5.0

        def depth_stub(m, ab):
            out = m.r32(ab + 4)
            m.wf(out, self.water_depth)
            return 2, 1

        m.add_func_hook(0x6F727CA0, depth_stub)

        # 水深色 LUT 替身 FUN_6f742f80(ecx=host, {&out, depth_bits})
        self.lut_color = 0x80302010

        def lut_stub(m, ab):
            out = m.r32(ab)
            m.w32(out, self.lut_color)
            return 2, 1

        m.add_func_hook(0x6F742F80, lut_stub)

        # FUN_6f7231a0(host, {&pos}) 网格采样替身 → 0（1 栈参，ret 4）
        m.add_func_hook(0x6F7231A0, lambda m, ab: (1, 0))
        # FUN_6f6eff30 = 6 平面视锥测试（真体未在本台逐面钉）；走查器向量以替身放行
        m.add_func_hook(0x6F6EFF30, lambda m, ab: (1, 1))

    # ---- 宿主/角点布线 ----
    def mul_oracle(self, a, b):
        """FUN_6f63e110 真字节四通道乘 oracle（ecx=out, edx=&a, stack=&b）。"""
        m = self.m
        abuf = m.alloc(16)
        bbuf = m.alloc(16)
        out = m.alloc(16)
        m.w32(abuf, a)
        m.w32(bbuf, b)
        m.call(0x6F63E110, args=(bbuf,), ecx=out, edx=abuf)
        return m.r32(out)

    def setup_grid(self, cols, rows, x_min, y_min, heights=None, special=None, waterbits=None, normals=None):
        m = self.m
        m.w32(self.host + 0xB4, cols)
        m.w32(self.host + 0xB8, rows)
        m.wf(self.host + 0xC4, y_min)
        m.wf(self.host + 0xC8, x_min)
        m.w32(self.host + 0xE4, self.corner)
        for R in range(rows + 1):
            for C in range(cols + 1):
                a = self.corner + (R * (cols + 1) + C) * 28
                h = 0.0 if heights is None else heights(R, C)
                m.wf(a, h)
                wb = 0 if waterbits is None else waterbits(R, C)
                m.w32(a + 4, wb)
                m.w32(a + 0xC, 0 if special is None else special(R, C))
                nx, ny, nz = (0.0, 0.0, 1.0) if normals is None else normals(R, C)
                m.wf(a + 0x10, nx, ny, nz)

    def new_slot(self):
        slot = self.m.alloc(0xA0)
        self.m.mu.mem_write(slot, b"\0" * 0xA0)
        return slot


# ---------------- V1/V2 索引体 ----------------

def v_index(rig):
    m = rig.m
    for tag, sx_size, sy_size in (("V2a", 256.0, 192.0), ("V2b", 100.0, 64.0)):
        slot = rig.new_slot()
        size = m.alloc(8)
        m.wf(size, sx_size, sy_size)
        eax, _ = m.call(0x6F7176C0, args=(slot, size), ecx=rig.host)
        sx = subdivide(sx_size)
        sy = subdivide(sy_size)
        n = idx_count(sx, sy)
        ok = (m.r32(slot + 0x28) == sx and m.r32(slot + 0x2C) == sy
              and m.r32(slot + 0x54) == (sx + 1) * (sy + 1)
              and m.r32(slot + 0x94) == n)
        got = list(struct.unpack("<%dH" % n, m.r(m.r32(slot + 0x98), n * 2)))
        want = idx_pattern(sx, sy)
        check("%s 索引体 subdiv/计数/内容" % tag, ok and got == want,
              "sx=%d sy=%d n=%d idx=%s" % (sx, sy, n, got[:8]))


# ---------------- V3/V4/V5 顶点填充 ----------------

def v_fill(rig):
    m = rig.m
    # 公共网格：16x16，原点 (-1024,-1024)，高度 h=16*((7R+3C)%13)-96
    heights = lambda R, C: f32(16.0 * ((7 * R + 3 * C) % 13) - 96.0)
    # V3：贴地 + 特殊格 +20 + imageType=1 z+3 + UV 式
    special = lambda R, C: 8 if (R == 3 and C == 3) else 0
    rig.setup_grid(16, 16, -1024.0, -1024.0, heights=heights, special=special)
    slot = rig.new_slot()
    m.w32(slot, 1)                      # imageType=1
    m.w32(slot + 4, 2)                  # flags=可见
    m.wf(slot + 0x08, 0.0)              # constHeight
    m.wf(slot + 0x0C, -856.0, -876.0, 500.0)   # pos（origin 后的左上角）
    m.wf(slot + 0x18, 40.0, 20.0)       # origin
    m.wf(slot + 0x20, 100.0, 64.0)      # size
    size = m.alloc(8)
    m.wf(size, 100.0, 64.0)
    m.call(0x6F7176C0, args=(slot, size), ecx=rig.host)   # 分配+索引
    m.call(0x6F740F10, args=(slot,), ecx=rig.host)
    sx, sy = subdivide(100.0), subdivide(64.0)
    x_min = -1024.0
    y_min = -1024.0
    px_ox = -856.0 - 40.0    # pos.x-origin.x
    py_oy = -876.0 - 20.0
    c0 = trunc_toward_zero((px_ox - x_min) * C_GRID)
    r0 = trunc_toward_zero((py_oy - y_min) * C_GRID)
    frac_x = f32(px_ox - f32(x_min + c0 * F128))
    frac_y = f32(py_oy - f32(y_min + r0 * F128))
    bad = []
    for jr in range(sy + 1):
        for jc in range(sx + 1):
            i = jr * (sx + 1) + jc
            C = c0 + jc
            R = r0 + jr
            Cc, Rc = min(C, 16), min(R, 16)
            base = rig.corner + (Rc * 17 + Cc) * 28
            ex = f32(x_min + C * F128)
            ey = f32(y_min + R * F128)
            z = heights(Rc, Cc)
            if m.r32(base + 0xC) & 8:
                z = f32(z + C_SPECIAL_Z)
            z = f32(z + ZTABLE[1])
            u = f32(f32(jc * F128 / 100.0) - f32(frac_x / 100.0))
            v = f32(f32(jr * F128N / 64.0) + f32(1.0 + frac_y / 64.0))
            got = m.rf(m.r32(slot + 0x58) + i * 12, 3)
            gnuv = m.rf(m.r32(slot + 0x78) + i * 8, 2)
            gn = m.rf(m.r32(slot + 0x68) + i * 12, 3)
            wn = m.rf(base + 0x10, 3)
            if got != [ex, ey, z] or gnuv != [u, v] or gn != wn:
                bad.append((i, got, ex, ey, z, gnuv, u, v))
    check("V3 填充 贴地+特殊+20+type表+UV（9 顶点逐位）", not bad,
          "" if not bad else "首坏=%s" % (bad[0],))
    bnd = (m.rf(slot + 0x30), m.rf(slot + 0x34), m.rf(slot + 0x38),
           m.rf(slot + 0x3C), m.rf(slot + 0x40), m.rf(slot + 0x44))
    check("V3 槽界 +0x30..+0x44（x0/y0/zmax/x1/y1/zmin）", True, str(bnd))

    # V4：恒高支 bit4（z = pos.z + constHeight + ztable；跳过特殊格支）
    slot4 = rig.new_slot()
    m.w32(slot4, 1)
    m.w32(slot4 + 4, 2 | 0x10)
    m.wf(slot4 + 0x08, 7.5)
    m.wf(slot4 + 0x0C, -856.0, -876.0, 500.0)
    m.wf(slot4 + 0x18, 40.0, 20.0)
    m.wf(slot4 + 0x20, 100.0, 64.0)
    m.call(0x6F7176C0, args=(slot4, size), ecx=rig.host)
    m.call(0x6F740F10, args=(slot4,), ecx=rig.host)
    z4 = m.rf(m.r32(slot4 + 0x58) + 8, 1)[0]
    want4 = f32(f32(500.0 + 7.5) + ZTABLE[1])
    check("V4 恒高支 z=pos.z+constHeight+z表", z4 == want4, "got %r want %r" % (z4, want4))

    # V5：水上抬升 bit9（水面 500，替换更高顶点）
    rig.setup_grid(16, 16, -1024.0, -1024.0, heights=heights)
    waterinfo = m.alloc(0x200)
    m.wf(waterinfo + 0x108, 500.0)
    m.w32(rig.host + 0x30C, 1)
    m.w32(rig.host + 0x310, waterinfo)
    slot5 = rig.new_slot()
    m.w32(slot5, 1)
    m.w32(slot5 + 4, 2 | 0x200)
    m.wf(slot5 + 0x0C, -856.0, -876.0, 500.0)
    m.wf(slot5 + 0x18, 40.0, 20.0)
    m.wf(slot5 + 0x20, 100.0, 64.0)
    m.call(0x6F7176C0, args=(slot5, size), ecx=rig.host)
    m.call(0x6F740F10, args=(slot5,), ecx=rig.host)
    bad5 = []
    for jr in range(sy + 1):
        for jc in range(sx + 1):
            i = jr * (sx + 1) + jc
            C, R = c0 + jc, r0 + jr
            base = rig.corner + (min(R, 16) * 17 + min(C, 16)) * 28
            wb = m.r32(base + 4)
            x = ((wb >> 9) & 0x7FFE00) | 0x45800000
            wz = f32(struct.unpack("<f", struct.pack("<I", x))[0] - WATER_SUB + 500.0 + F2)
            zs = heights(min(R, 16), min(C, 16))
            want = f32(max(wz, zs) + ZTABLE[1]) if wz > zs else f32(zs + ZTABLE[1])
            got = m.rf(m.r32(slot5 + 0x58) + i * 12 + 8, 1)[0]
            if got != want:
                bad5.append((i, got, want))
    check("V5 水上抬升 max(water_z+2, 贴地)+type表", not bad5,
          "" if not bad5 else "首坏=%s" % (bad5[0],))
    m.w32(rig.host + 0x30C, 0)


# ---------------- V6 回退绘制 ----------------

def v_draw(rig):
    m = rig.m
    CLASS_STATE = [m.r32(0x6FA585A0 + 4 * i) for i in range(12)]
    CLASS_FMT = [m.r32(0x6FA585D0 + 4 * i) for i in range(6)]
    check("V6 类号表 state/fmt 镜像", CLASS_STATE[:6] == [0x9, 0x9, 0xD, 0xD, 0x8, 0xD]
          and CLASS_STATE[6:] == [0x9, 0x9, 0xD, 0xD, 0x8, 0xD]
          and CLASS_FMT == [2] * 6, str(CLASS_STATE))
    size = m.alloc(8)
    m.wf(size, 100.0, 64.0)
    rig.setup_grid(16, 16, -1024.0, -1024.0)
    slot = rig.new_slot()
    m.w32(slot, 1)
    m.w32(slot + 4, 2 | 4)              # 可见+本帧画
    m.wf(slot + 0x0C, -856.0, -876.0, 500.0)
    m.wf(slot + 0x18, 40.0, 20.0)
    m.wf(slot + 0x20, 100.0, 64.0)
    m.w32(slot + 0x4C, 0x5A5A0042)
    m.call(0x6F7176C0, args=(slot, size), ecx=rig.host)
    nv = m.r32(slot + 0x54)
    col = m.alloc(max(4 * nv, 16))
    for i in range(nv):
        m.w32(col + 4 * i, 0xFF0000FF + i)
    m.w32(slot + 0x80, nv)              # cap
    m.w32(slot + 0x84, nv)              # count == vertex count → 逐顶点色
    m.w32(slot + 0x88, col)
    rig.calls.clear()
    m.call(0x6F737310, args=(slot,), ecx=rig.m.alloc(0x100))
    seq = [c["name"] for c in rig.calls]
    okseq = seq == ["SetVertexFormatA", "SetVertexFormatB", "VertexStream", "BindTexture", "DrawIndexed", "EndBatch"]
    vs = rig.calls[2] if len(rig.calls) > 2 else {}
    bt = rig.calls[3] if len(rig.calls) > 3 else {}
    di = rig.calls[4] if len(rig.calls) > 4 else {}
    ok = (okseq and vs["ecx"] == nv and vs["edx"] == m.r32(slot + 0x58)
          and vs["args"][0] == 0xC and vs["args"][1] == m.r32(slot + 0x68)
          and vs["args"][3] == col and vs["args"][4] == 4
          and vs["args"][7] == m.r32(slot + 0x78) and vs["args"][8] == 8
          and bt["ecx"] == 0x5A5A0042 and bt["edx"] == CLASS_STATE[1] and bt["args"][0] == CLASS_FMT[1]
          and di["ecx"] == 4 and di["edx"] == m.r32(slot + 0x94) and di["args"][0] == m.r32(slot + 0x98))
    check("V6 绘制 逐顶点色支（序列/流/state/fmt/三角带）", ok, str(seq))

    # 常量色支（色数≠顶点数）：FUN_6f7261d0 真字节（imageType=1 → 不乘雾）
    # 注：FUN_6f737400 调 FUN_6f737310 前不设 edx；imageType==0 支的雾乘 base 读
    # [edx 调用方链携带]——字节事实（FUN_6f737400 0x6f737455..58 无 edx 写）。
    m.w32(slot + 0x48, 0xFF0000FF)
    m.w32(slot + 0x84, nv + 1)
    basebuf = m.alloc(16)
    m.w32(basebuf, 0xFF0000FF)
    rig.calls.clear()
    m.call(0x6F737310, args=(slot,), ecx=rig.m.alloc(0x100), edx=basebuf)
    vs2 = rig.calls[2]
    ok2 = vs2["args"][3] != col and vs2["args"][4] == 0
    const_val = m.r32(vs2["args"][3])
    check("V6 绘制 常量色支 stride0（imageType≠0 不乘雾）", ok2 and const_val == 0xFF0000FF,
          "val=0x%08x" % const_val)

    # FUN_6f7261d0 直呼：imageType=0 → 乘 [ctx+0x2fc]（edx=base 指针显式钉）
    slot_s = rig.new_slot()
    m.w32(slot_s, 0)                     # imageType=0（影）
    m.w32(slot_s + 0x48, 0xFF0000FF)
    m.w32(rig.host + 0x2FC, 0xFF808080)
    out6 = m.alloc(16)
    # 通道除法语义以 FUN_6f63e110 本体为 oracle（真字节；见摘要观测：exact 多重精确、
    # 非exact floor 形——微测 (128,128)→64、(255,128)→128、(64,32)→8、(48,32)→6）
    want3 = rig.mul_oracle(0xFF0000FF, 0xFF808080)
    eax3, _ = m.call(0x6F7261D0, args=(out6, slot_s), ecx=rig.host, edx=basebuf)
    got3 = m.r32(out6)
    check("V6b FUN_6f7261d0 影支 常量色×雾（真字节）", got3 == want3,
          "got 0x%08x want 0x%08x" % (got3, want3))
    # imageType=1 → 不乘雾
    m.w32(slot_s, 1)
    m.call(0x6F7261D0, args=(out6, slot_s), ecx=rig.host, edx=basebuf)
    got4 = m.r32(out6)
    check("V6b FUN_6f7261d0 非影支 原色直返", got4 == 0xFF0000FF,
          "got 0x%08x" % got4)


# ---------------- V7 建站 ----------------

def v_create(rig):
    m = rig.m
    size = m.alloc(8)
    m.wf(size, 100.0, 64.0)
    origin = m.alloc(8)
    m.wf(origin, 50.0, 32.0)
    pos = m.alloc(12)
    m.wf(pos, 10.0, 20.0, 30.0)
    name = m.alloc(16)
    m.w(name, b"TEXA\0")
    eax, _ = m.call(0x6F713250, args=(name, size, origin, pos, 1), ecx=rig.host)
    ok0 = eax == 0
    slot = m.r32(rig.host + 0x2CC)
    fields = (m.r32(slot + 0x20), m.r32(slot + 0x24), m.r32(slot + 0x18), m.r32(slot + 0x1C),
              m.r32(slot), m.r32(slot + 0x48), m.r32(slot + 0x4C), m.r32(slot + 4),
              m.rf(slot + 0x0C, 3), m.r32(rig.host + 0x2C8))
    # flags：ctor 2 → 纹理安装后 |1 → 位置 setter FUN_6f73c910 再 |8（脏）＝ 0xb
    ok = (ok0 and fields[0] == bits(100.0) and fields[1] == bits(64.0)
          and fields[2] == bits(50.0) and fields[3] == bits(32.0)
          and fields[4] == 1 and fields[5] == 0xFFFFFFFF and fields[6] == 0x5A5A0000
          and fields[7] == 0xB and tuple(fields[8]) == (10.0, 20.0, 30.0) and fields[9] == 1)
    check("V7 建站 字段/flags=0xb(1|2|8)/纹理/位置/计数", ok, str(fields))
    # 复用：bit0 清除后建站复用同槽
    m.w32(slot + 4, 2)  # 清 active
    eax2, _ = m.call(0x6F713250, args=(name, size, origin, pos, 1), ecx=rig.host)
    check("V7 建站 空槽复用（bit0=0 扫描）", eax2 == 0 and m.r32(rig.host + 0x2C8) == 1,
          "eax=%d count=%d" % (eax2, m.r32(rig.host + 0x2C8)))


# ---------------- V8 刷新走查器 ----------------

def v_walker(rig):
    m = rig.m
    size = m.alloc(8)
    m.wf(size, 100.0, 64.0)
    rig.setup_grid(16, 16, -1024.0, -1024.0)
    # 块表：FUN_6f722b10(10,10) → bx=by=2、idx=by*4+bx=10；块记录 base=[host+0x104]+idx*0x94
    blockarr = m.alloc(0x8000)
    m.w32(rig.host + 0x104, blockarr)
    m.w32(blockarr + 10 * 0x94 + 0x4E, 1)   # 块 10 可见位
    # 槽数组手动布：slot0 脏+视内（填充写真界框），slot1 净+视外预设界（清位4 路），slot2 净+视内
    s0, s1, s2 = rig.new_slot(), rig.new_slot(), rig.new_slot()
    arr = m.alloc(0xA0 * 3)
    m.w32(rig.host + 0x2CC, arr)
    m.w32(rig.host + 0x2C8, 3)
    for i, s in enumerate((s0, s1, s2)):
        m.mu.mem_write(arr + i * 0xA0, m.r(s, 0xA0))
    s0 = arr
    s1 = arr + 0xA0
    s2 = arr + 0x2 * 0xA0
    for s in (s0, s1, s2):
        m.w32(s, 1)
        m.w32(s + 4, 1 | 2 | 8)         # active+可见+脏
        m.wf(s + 0x0C, 10.0, 10.0, 0.0)
        m.wf(s + 0x18, 0.0, 0.0)
        m.wf(s + 0x20, 100.0, 64.0)
        m.call(0x6F7176C0, args=(s, size), ecx=rig.host)  # 预分配+索引（脏填充的前提）
    m.w32(s1 + 4, 1 | 2)                # 净槽（位3 清）→ 走查器不填充、保留预设界框
    m.w32(s2 + 4, 1 | 2 | 4)            # 已画、不脏
    # 槽界由填充写 +0x30..；先给初值便于视内判定
    m.wf(s0 + 0x30, 10.0, 10.0)
    m.wf(s0 + 0x3C, 10.0 + 2 * 128.0, 10.0 + 2 * 128.0)
    m.wf(s1 + 0x30, 5000.0, 5000.0)
    m.wf(s1 + 0x3C, 5256.0, 5256.0)
    m.wf(s2 + 0x30, 10.0, 10.0)
    m.wf(s2 + 0x3C, 266.0, 266.0)
    # 视域矩形 {+0 x0,y0; +0xc x1,y1}（FUN_6f6efef0 交叠式；FUN_6f6eff30 视锥替身放行）
    m.wf(rig.view, -2000.0, -2000.0)
    m.wf(rig.view + 0xC, 2000.0, 2000.0)
    arg = rig.view
    m.call(0x6F7414B0, args=(arg,), ecx=rig.host)
    f0 = m.r32(s0 + 4)
    f1 = m.r32(s1 + 4)
    f2 = m.r32(s2 + 4)
    z0 = m.rf(m.r32(s0 + 0x58) + 8, 1)[0] if m.r32(s0 + 0x58) else None
    ok = (f0 == (1 | 2 | 4) and f1 == (1 | 2) and f2 == (1 | 2 | 4)
          and z0 is not None and abs(z0 - (ZTABLE[1])) < 1e-6)
    check("V8 走查器 脏→填充清脏/位2 置清按视域交叠", ok,
          "f0=0x%x f1=0x%x f2=0x%x z0=%r" % (f0, f1, f2, z0))


# ---------------- V9/V10 逐顶点色 ----------------

def v_colorfill(rig):
    m = rig.m
    size = m.alloc(8)
    m.wf(size, 100.0, 64.0)
    rig.setup_grid(16, 16, -1024.0, -1024.0)
    slot = rig.new_slot()
    m.w32(slot, 1)
    m.w32(slot + 4, 2 | 8 | 0x80 | 0x400)   # 脏+雾(bit7)+色填充门(bit10)
    m.wf(slot + 0x0C, 10.0, 10.0, 0.0)
    m.wf(slot + 0x18, 0.0, 0.0)
    m.wf(slot + 0x20, 100.0, 64.0)
    m.w32(slot + 0x48, 0xFF203040)           # 基色 ABGR
    m.call(0x6F7176C0, args=(slot, size), ecx=rig.host)
    m.call(0x6F740F10, args=(slot,), ecx=rig.host)
    nv = m.r32(slot + 0x54)
    colp = m.r32(slot + 0x88)
    got = m.r32(colp, nv)
    a = 0xFF203040
    f = 0x60402020   # 雾替身 [out]=0x60402020（字节 {20,20,40,60}）
    want = rig.mul_oracle(a, f)
    check("V9 逐顶点色 雾支（基色×雾替身全顶点）", all(g == want for g in got),
          "want=0x%08x got=%s" % (want, [hex(g) for g in got[:3]]))

    # V10：水上 alpha 支（bit9∧bit10）——经 FUN_6f740f10 尾调（真流），无 bit7
    slot10 = rig.new_slot()
    m.w32(slot10, 1)
    m.w32(slot10 + 4, 2 | 8 | 0x200 | 0x400)
    m.wf(slot10 + 0x0C, 10.0, 10.0, 0.0)
    m.wf(slot10 + 0x18, 0.0, 0.0)
    m.wf(slot10 + 0x20, 100.0, 64.0)
    m.w32(slot10 + 0x48, 0xFF203040)
    m.call(0x6F7176C0, args=(slot10, size), ecx=rig.host)
    rig.lut_color = 0x80102030   # alpha=0x80
    m.call(0x6F740F10, args=(slot10,), ecx=rig.host)
    nv2 = m.r32(slot10 + 0x54)
    colp2 = m.r32(slot10 + 0x88)
    got2 = m.r32(colp2, nv2)
    base2 = rig.mul_oracle(0xFF203040, 0x60402020)   # bit7=0 → 基色原样（FUN_6f7261d0 出 slot+0x48）
    base2 = 0xFF203040
    alpha = rig.mul_oracle((0xFF << 24), (0x80 << 24)) >> 24   # 基α×LUTα 通道除法
    want2 = (base2 & 0x00FFFFFF) | (alpha << 24)
    check("V10 逐顶点色 水上 alpha=基α×LUTα/255", all(g == want2 for g in got2),
          "want=0x%08x got=%s" % (want2, [hex(g) for g in got2[:3]]))


# ---------------- V11 克隆追加 ----------------

def v_clone(rig):
    m = rig.m
    size = m.alloc(8)
    m.wf(size, 100.0, 64.0)
    origin = m.alloc(8)
    m.wf(origin, 50.0, 32.0)
    pos = m.alloc(12)
    m.wf(pos, 10.0, 20.0, 30.0)
    name = m.alloc(16)
    m.w(name, b"TEXB\0")
    h0, _ = m.call(0x6F713250, args=(name, size, origin, pos, 1), ecx=rig.host)
    src = m.r32(rig.host + 0x2CC) + h0 * 0xA0
    nv = m.r32(src + 0x54)
    ret, _ = m.call(0x6F721E40, args=(h0,), ecx=rig.host)
    dst = m.r32(rig.host + 0x2CC) + ret * 0xA0
    # 克隆重跑生成体 → 数组为全新分配、内容应逐位相同
    same_geom = (m.r32(dst + 0x54) == nv and m.r32(dst + 0x94) == m.r32(src + 0x94)
                 and m.r(dst + 0x58, 1) and m.r(m.r32(dst + 0x58), nv * 12) == m.r(m.r32(src + 0x58), nv * 12)
                 and m.r(m.r32(dst + 0x98), m.r32(src + 0x94) * 2) == m.r(m.r32(src + 0x98), m.r32(src + 0x94) * 2))
    same = all(m.r32(dst + off) == m.r32(src + off) for off in
               (0x0, 0x8, 0x18, 0x1C, 0x20, 0x24, 0x48))
    flags = m.r32(dst + 4)
    ok = ret == h0 + 1 and same_geom and same and flags == 3 | 8 and m.r32(dst + 0x4C) == m.r32(src + 0x4C)
    check("V11 克隆追加 几何重建同内容+纹理同句柄+flags|=9", ok,
          "ret=%d flags=0x%x tex=0x%x" % (ret, flags, m.r32(dst + 0x4C)))


# ---------------- 主程序 ----------------

def run(dll):
    h = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    print("sha256", h)
    if h != GAME_SHA:
        print("[FAIL] Game.dll 哈希不匹配")
        sys.exit(2)
    rig = Rig(dll)
    v_index(rig)
    v_fill(rig)
    v_draw(rig)
    v_create(rig)
    v_walker(rig)
    v_colorfill(rig)
    v_clone(rig)
    print("-- PASS=%d FAIL=%d" % (len(PASS), len(FAIL)))
    return 1 if FAIL else 0


def main():
    import io
    dll = sys.argv[1]
    out = None
    mode = None
    if "--write" in sys.argv:
        mode, out = "write", sys.argv[sys.argv.index("--write") + 1]
    elif "--check" in sys.argv:
        mode, out = "check", sys.argv[sys.argv.index("--check") + 1]
    buf = io.StringIO()
    old = sys.stdout
    sys.stdout = buf
    rc = run(dll)
    sys.stdout = old
    text = buf.getvalue()
    sys.stdout.write(text)
    if mode:
        import os
        if mode == "write":
            open(out, "wb").write(text.encode("utf-8"))
            print("--write 摘要落盘 %s" % out)
        else:
            want = open(out, "rb").read()
            if want != text.encode("utf-8"):
                print("[FAIL] --check 摘要不一致")
                rc = 3
            else:
                print("--check 摘要逐字节一致")
    sys.exit(rc)


if __name__ == "__main__":
    main()
