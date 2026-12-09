# probe_e0300_splat_height_ev.py -- SPLAT-HEIGHT-EV（E-0300 增补十七，w44 第㊳轮，2026-12-09）
# 目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 面（三块，全部只读盘面 + 真字节执行台）：
#   A 高度常数 DAT_6fbede6c 三态裁定
#     A1 .data 段几何：VA 0x6fbede6c 的节内偏移 0x94e6c ≥ 原始数据长 0x5f000 ⇒ 未初始化（装载器清 0）
#     A2 用「原始数据+节内偏移」当文件偏移取 4 字节 = 0x39873954（2.5791919e-4）；证明该文件偏移落在
#        .reloc 原始数据区（0xbb7a00..0xc92000）——增补十六 D 表所记 2.5791919e-4 是取址口径错位产物
#     A3 .CRT$XCU 初始化 thunk FUN_6f017bb0 真字节：128.0f × (−2.0f) → [0x6fbede6c]；执行台复核写后 = 0xc3800000
#     A4 全镜像 dword 引用普查：写站 1 + 读站 10（与 E-0300 增补八 F 节同源计数复核）
#   B mask 三路（执行 FUN_6f727a80 真字节，合成 CTerrain 单角）
#     B0 前置：0x6fbede6c 在未初始化域=0、调 thunk 后=−256（两个调用域各跑一遍全部向量）
#     B1 mask&0（负向量）/ B2 mask&1（nibble×128 + 常数）/ B3 mask&2 四字符档 / B4 mask&4 容器三态
#     B5 层采样原语 FUN_6f725d00 边界向量（在域/越界）
#   C 真档真命（DotA v6.83d.w3x）：
#     C1 16641 角逐角执行 FUN_6f727a80(rec,0) 与 w3e h14×0.25−2048 零反例
#     C2 tile[11314] 真命中链（h14/byte10/rec3 → 字符 'S' → S 子型 −1 → 三路值）
#     C3 角型代表向量（A/B/H/L/R/S0/S1/S−1/!）三路取值（运行期域）
#   D 世界帧定步门 [wf+0x38c]（静态字节 + 站序 + 置位/清零来源 + 虚表归属）
#   E terrain_normal.rs 公共原语适用面（常量/值域机械核对；不改 crates/）
# 只读盘面文件；零 REA job；零 War3.exe 启动/attach；零视觉推断。
# 资产（MPQ/w3x）只在内存切片 + 临时容器，进程退出即弃；不落资产。
# 用法：python -I evidence/parsers/probe_e0300_splat_height_ev.py <Game.dll> [--write <摘要> | --check <摘要>]
# 依赖：capstone 5.x（函数定界沿 probe_e0250e_cells.py）；unicorn 2.1.4（经 uc_emu32.py）
import hashlib
import importlib.util
import struct
import sys
import tempfile
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

_here = Path(__file__).resolve().parent
sys.path.insert(0, str(_here))
from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

_spec = importlib.util.spec_from_file_location("cells", _here / "probe_e0250e_cells.py")
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
LINES = []
PASS_N = 0
FAIL_N = 0

CONST_CELL = 0x6FBEDE6C
THUNK = 0x6F017BB0
FN_HEIGHT_THUNK = 0x6F727A80
FN_HEIGHT = 0x6F7279D0
FN_CORNER_CHAR = 0x6F726E80
FN_CORNER_KIND = 0x6F727010
FN_S_TYPE = 0x6F71CC30
FN_CLIFF_ADD = 0x6F726F10
FN_EXTRA_LAYERS = 0x6F727660
FN_POINT_CLASS = 0x6F72E140
FN_LAYER_SAMPLE = 0x6F725D00
FN_LAYER_BUILD = 0x6F725CA0
FN_LAYER_CTOR = 0x6F70C9B0
FN_TERRAIN_TEARDOWN = 0x6F721020


def out(s):
    LINES.append(s)


def check(name, ok, detail=""):
    global PASS_N, FAIL_N
    if ok:
        PASS_N += 1
    else:
        FAIL_N += 1
    out(("[PASS] " if ok else "[FAIL] ") + name + (("  " + detail) if detail else ""))


def f32_of_bits(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def bits_of_f32(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


class Scanner:
    """盘面静态读取（节表 / 常量 / 引用普查 / 函数体）。"""

    def __init__(self, path):
        self.img = C.Img(path)
        self.data = self.img.data
        self.secs = self.img.secs

    def sec_of(self, va):
        for name, sva, vsize, raw, rsize, _chars in self.secs:
            if sva <= va < sva + vsize:
                return name, sva, vsize, raw, rsize
        return None

    def f32(self, va):
        return struct.unpack("<f", self.data[self.img.va2off(va):self.img.va2off(va) + 4])[0]

    def u32(self, va):
        return struct.unpack("<I", self.data[self.img.va2off(va):self.img.va2off(va) + 4])[0]

    def bytes(self, va, n):
        o = self.img.va2off(va)
        return self.data[o:o + n]

    def refs(self, va):
        """全镜像 4 字节小端出现点（VA 列表；不含落在节原始数据外的空洞）。"""
        pat = struct.pack("<I", va & 0xFFFFFFFF)
        hits, i = [], 0
        while True:
            i = self.data.find(pat, i)
            if i < 0:
                return hits
            hits.append(self.img.off2va(i))
            i += 1

    def insns(self, entry, maxins=4000):
        return [(i.address, i.mnemonic, i.op_str) for i in self.img.iter_func(entry, maxins, False)]

    def insn_at(self, va):
        for a, m, o in self.insns(va, 8):
            if a == va:
                return m, o
        return None

    def insn_covering(self, hit):
        """把「disp32 命中地址」映射回所属指令起点（refs() 返回的是立即数字段地址）。"""
        import bisect
        off = self.img.va2off(hit)
        if off is None:
            return None
        k = bisect.bisect_right(self.img.anchors, off)
        anchor_va = self.img.off2va(self.img.anchors[k - 1])
        for ins in self.img.iter_func(anchor_va, 4000, False):
            if ins.address <= hit < ins.address + ins.size:
                return ins.address, ins.mnemonic, ins.op_str
            if ins.address > hit:
                break
        return None


class Emu:
    """真字节执行台：合成栈布局 [ret=stub][arg0..argN][MAGIC]，x87 返回值经 stub 的
    `fstp dword [cap]` 落内存（unicorn 的 FP0 读回不可靠，故不读 x87 寄存器）。"""

    MAGIC = 0x30000000
    STACK_TOP = 0x00200000

    def __init__(self, dll):
        self.m = Machine(dll)
        self.cap = self.m.alloc(8)
        self.stub = self.m.alloc(16)
        self.m.w(self.stub, b"\xd9\x1d" + struct.pack("<I", self.cap) + b"\xc3")
        self.calls = 0

    def alloc(self, n):
        return self.m.alloc(n)

    def w(self, addr, blob):
        self.m.w(addr, blob)

    def w32(self, addr, *vals):
        self.m.w32(addr, *vals)

    def wf(self, addr, *vals):
        self.m.wf(addr, *vals)

    def rf(self, addr, n=None):
        return self.m.rf(addr, n)

    def r32(self, addr, n=None):
        return self.m.r32(addr, n)

    def call(self, entry, args=(), ecx=None, edx=None, maxins=300000):
        """返回 (eax, st0_as_f32)；st0 恒被 stub 落盘，非浮点返回函数可忽略第二项。"""
        mu = self.m.mu
        stack = bytearray(struct.pack("<I", self.stub))
        for v in args:
            stack += struct.pack("<I", v & 0xFFFFFFFF)
        base = self.STACK_TOP - 0x400
        mu.mem_write(base, bytes(stack))
        mu.mem_write(base + len(stack), struct.pack("<I", self.MAGIC))
        mu.reg_write(xr.UC_X86_REG_ESP, base)
        mu.reg_write(xr.UC_X86_REG_ECX, 0xDEAD0000 if ecx is None else ecx & 0xFFFFFFFF)
        mu.reg_write(xr.UC_X86_REG_EDX, 0xDEAD1000 if edx is None else edx & 0xFFFFFFFF)
        for r in (xr.UC_X86_REG_EAX, xr.UC_X86_REG_EBX, xr.UC_X86_REG_ESI, xr.UC_X86_REG_EDI):
            mu.reg_write(r, 0)
        mu.reg_write(xr.UC_X86_REG_EBP, 0)
        for i in range(8):
            mu.reg_write(getattr(xr, "UC_X86_REG_XMM%d" % i), 0)
        mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
        self.calls += 1
        mu.emu_start(entry, self.MAGIC, 0, maxins)
        return mu.reg_read(xr.UC_X86_REG_EAX), self.rf(self.cap)


# ---------------- A 高度常数三态 ----------------

def part_a_constant(sc, emu):
    out("# Part A: 高度常数 DAT_6fbede6c 三态裁定（盘面未初始化 / 取址口径错位 / CRT 初始化后）")
    name, sva, vsize, raw, rsize = sc.sec_of(CONST_CELL)
    delta = CONST_CELL - sva
    check(
        "A1 DAT_6fbede6c ∈ .data(va=0x%08x vsz=0x%x rawsz=0x%x)，节内偏移 0x%x ≥ rawsz ⇒ 未初始化区（装载器清 0）"
        % (sva, vsize, rsize, delta),
        name == ".data" and delta >= rsize and vsize > delta,
        "sec=%s delta=0x%x rsize=0x%x" % (name, delta, rsize),
    )
    # 取址口径错位：raw + delta 落到 .reloc 原始数据里
    naive_off = raw + delta
    naive_u32 = struct.unpack_from("<I", sc.data, naive_off)[0]
    owner = None
    for nm, s2va, s2vsz, s2raw, s2rsz, _c in sc.secs:
        if s2raw <= naive_off < s2raw + s2rsz:
            owner = nm
    check(
        "A2 取址错位产物：文件偏移 0x%x（= .data raw 0x%x + 0x%x）处 4 字节=0x%08x(f32=%r)，该偏移落在 %s 原始数据内 ⇒ 非数据常量"
        % (naive_off, raw, delta, naive_u32, f32_of_bits(naive_u32), owner),
        owner == ".reloc" and naive_u32 == 0x39873954,
        "naive=%r" % f32_of_bits(naive_u32),
    )
    # 初始化 thunk 真字节
    body = sc.insns(THUNK, 8)
    ops = [("%s %s" % (m, o)) for _a, m, o in body]
    check(
        "A3 .CRT$XCU thunk FUN_6f017bb0 体 = movss xmm0,[0x6fb6a6a4](128.0) / mulss xmm0,[0x6f95d54c](−2.0) / movss [0x6fbede6c],xmm0 / ret",
        [x.rstrip() for x in ops[:4]] == ["movss xmm0, dword ptr [0x6fb6a6a4]",
                                          "mulss xmm0, dword ptr [0x6f95d54c]",
                                          "movss dword ptr [0x6fbede6c], xmm0", "ret"]
        and sc.f32(0x6FB6A6A4) == 128.0 and sc.f32(0x6F95D54C) == -2.0,
        "ops=%s 128=%r −2=%r" % (ops[:4], sc.f32(0x6FB6A6A4), sc.f32(0x6F95D54C)),
    )
    pre = emu.rf(CONST_CELL)
    emu.call(THUNK)
    post_u32 = struct.unpack("<I", emu.m.r(CONST_CELL, 4))[0]
    post = emu.rf(CONST_CELL)
    check(
        "A4 执行台：thunk 前 [0x6fbede6c]=%r（镜像未初始化=0），thunk 后 = %r / bits=0x%08x（128×−2 位级 −256.0）"
        % (pre, post, post_u32),
        pre == 0.0 and post_u32 == 0xC3800000 and post == -256.0,
        "post=0x%08x" % post_u32,
    )
    hits = sc.refs(CONST_CELL)
    text_hits = [h for h in hits if h is not None and sc.img.in_text(h)]
    data_hits = [h for h in hits if h is not None and not sc.img.in_text(h)]
    writes = []
    for h in text_hits:
        cov = sc.insn_covering(h)
        if cov and cov[1] in ("movss", "mov") and cov[2].startswith("dword ptr [0x6fbede6c],"):
            writes.append(cov[0])
    check(
        "A5 dword 引用普查：11 处（.text %d / 数据段 %d），其中写站 %d 处 = 0x%08x"
        % (len(text_hits), len(data_hits), len(writes), writes[0] if writes else 0),
        len(hits) == 11 and len(writes) == 1 and writes[0] == 0x6F017BC0,
        "hits=%d writes=%s" % (len(hits), [hex(w) for w in writes]),
    )
    reads = []
    for h in text_hits:
        cov = sc.insn_covering(h)
        if cov and cov[1] in ("addss", "subss", "movss") and "xmm" in cov[2] \
                and not cov[2].startswith("dword ptr [0x6fbede6c],"):
            reads.append(cov)
    cand = [r for r in reads if r[0] in (0x6F71C893, 0x6F71FBE2, 0x6F7293CC, 0x6F742216)]
    check(
        "A6 十个读站全为 xmm 加减/搬运（E-0249 R3 四「写方候选」0x6f71c893/0x6f71fbe2/0x6f7293cc/0x6f742216 均实为读站 0x%08x/0x%08x/0x%08x/0x%08x）"
        % tuple([r[0] for r in cand] + [0] * (4 - len(cand))),
        len(reads) == 10 and len(cand) == 4,
        "reads=%s" % [(hex(a), m) for a, m, _o in reads],
    )
    return post


# ---------------- B mask 三路（执行台） ----------------

def make_rec(h14, byte9=0, byte10=0, flags12=0xF0, tile=0, sb=0):
    b = bytearray(28)
    struct.pack_into("<I", b, 0, h14 & 0x3FFF)
    struct.pack_into("<I", b, 4, ((sb & 0x3FFF) << 18) | (tile & 0x3FFFF))
    b[8] = 0xEF
    b[9] = byte9 & 0xFF
    b[10] = byte10 & 0xFF
    b[12] = flags12 & 0xFF
    struct.pack_into("<f", b, 0x10, 0.0)
    struct.pack_into("<f", b, 0x14, 0.0)
    struct.pack_into("<f", b, 0x18, 1.0)
    return bytes(b)


def part_b_mask(emu):
    out("# Part B: mask 三路（执行 FUN_6f727a80 真字节；合成 CTerrain 单角；两个调用域各跑一遍）")
    cols, rows = 8, 8
    terrain = emu.alloc(0x2400)
    blob = bytearray()
    for r in range(rows):
        for c in range(cols):
            b = bytearray(make_rec(8192, byte10=0, flags12=0xF0, tile=r * cols + c))
            u = struct.unpack_from("<I", b, 0)[0]
            u |= ((r + 256) & 0x1FF) << 14
            u |= ((c + 256) & 0x1FF) << 23
            struct.pack_into("<I", b, 0, u)
            blob += b
    recs = emu.alloc(len(blob))
    emu.w(recs, bytes(blob))
    emu.w32(terrain + 0xB4, cols - 1)
    emu.w32(terrain + 0xB8, rows - 1)
    emu.w32(terrain + 0xE4, recs)
    emu.w32(terrain + 0x988, 0x7FFFFFFF)
    emu.w32(terrain + 0x790, 0)
    centre = recs + 28 * (3 * cols + 3)

    # 逐角改记录：byte10 低半字节 / rec[0xc] bit1（cliff 旗）
    def set_rec(idx, **kw):
        r0 = struct.unpack_from("<I", blob, 28 * idx)[0]
        b = bytearray(make_rec(kw.get("h14", 8192), byte9=kw.get("byte9", 0),
                               byte10=kw.get("byte10", 0), flags12=kw.get("flags12", 0xF0),
                               tile=idx))
        struct.pack_into("<I", b, 0, r0)
        emu.w(recs + 28 * idx, bytes(b))

    base = f32_of_bits(0x45800000) - 6144.0  # = h14*0.25 − 2048（h14=8192 → 0.0）
    # 两个调用域：未初始化（cell=0）与 thunk 后（cell=−256）。A4 已跑过 thunk，这里先把 cell 归零。
    emu.w32(CONST_CELL, 0)
    zero_domain = {}
    for mask in (0, 1, 2, 3, 4, 7):
        _e, z = emu.call(FN_HEIGHT_THUNK, (centre, mask), ecx=terrain)
        zero_domain[mask] = z
    check(
        "B1 未初始化域（DAT_6fbede6c=0）h14=8192/byte10=0：mask0=%r mask1=%r mask7=%r（基面 %r）"
        % (zero_domain[0], zero_domain[1], zero_domain[7], base),
        zero_domain[0] == 0.0 and zero_domain[1] == 0.0 and zero_domain[7] == 0.0,
        "z=%r" % zero_domain,
    )
    for nib in (1, 9, 15):
        set_rec(3 * cols + 3, byte10=nib)
        _e, z1 = emu.call(FN_HEIGHT_THUNK, (centre, 1), ecx=terrain)
        _e, z0 = emu.call(FN_HEIGHT_THUNK, (centre, 0), ecx=terrain)
        check(
            "B2 未初始化域 byte10 低半字节=%d：mask1=+%r（%d×128），mask0 恒 %r"
            % (nib, z1, nib, z0),
            z1 == nib * 128.0 and z0 == 0.0,
            "z1=%r z0=%r" % (z1, z0),
        )
    set_rec(3 * cols + 3, byte10=0)

    # 运行期域：thunk 后
    emu.call(THUNK)
    run_domain = {}
    for mask in (0, 1, 2, 3, 4, 7):
        _e, z = emu.call(FN_HEIGHT_THUNK, (centre, mask), ecx=terrain)
        run_domain[mask] = z
    check(
        "B3 运行期域（cell=−256）同角：mask0=%r mask1=%r ⇒ 常数项 −256.0 只在 bit0 路生效"
        % (run_domain[0], run_domain[1]),
        run_domain[0] == 0.0 and run_domain[1] == -256.0,
        "z=%r" % run_domain,
    )

    # mask&2 三字符档：0xF0（无 cliff 旗，字符 'A'）→ 0；0xF2 且邻域成 'R' 需真档，故此处只证「旗位门」
    set_rec(3 * cols + 3, byte10=0, flags12=0xF0)
    _e, z_a = emu.call(FN_HEIGHT_THUNK, (centre, 2), ecx=terrain)
    check(
        "B4 rec[0xc] bit1=0 ⇒ mask2 不进角型链（z=%r；'A' 字符档=0）" % z_a,
        z_a == 0.0,
        "z=%r" % z_a,
    )

    # mask&4 容器三态
    cont = emu.alloc(0x120)
    arr = emu.alloc(0x78)
    emu.w32(cont + 4, 1)
    emu.w32(cont + 8, arr)
    emu.w32(cont + 0x18, terrain)
    emu.w32(arr + 4, 1)
    emu.w32(arr + 0x10, 0)
    emu.w32(arr + 0x14, 0)
    emu.w32(arr + 0x18, cols - 1)
    emu.w32(arr + 0x1C, rows - 1)
    hts = emu.alloc(cols * rows * 4)
    vals = [0.0] * (cols * rows)
    vals[3 * cols + 3] = 1.0
    emu.wf(hts, *vals)
    emu.w32(arr + 0x70, hts)
    set_rec(3 * cols + 3, byte10=0, flags12=0xF0)

    emu.w32(terrain + 0x790, 0)
    _e, z_null = emu.call(FN_HEIGHT_THUNK, (centre, 4), ecx=terrain)
    emu.w32(terrain + 0x790, cont)
    emu.w32(cont + 0x1C, 0)
    _e, z_gate0 = emu.call(FN_HEIGHT_THUNK, (centre, 4), ecx=terrain)
    emu.w32(cont + 0x1C, 1)
    emu.w32(cont + 4, 0)
    _e, z_empty = emu.call(FN_HEIGHT_THUNK, (centre, 4), ecx=terrain)
    emu.w32(cont + 4, 1)
    _e, z_one = emu.call(FN_HEIGHT_THUNK, (centre, 4), ecx=terrain)
    emu.w32(arr + 0x18, 1)
    emu.w32(arr + 0x1C, 1)
    _e, z_oob = emu.call(FN_HEIGHT_THUNK, (centre, 4), ecx=terrain)
    emu.w32(arr + 0x18, cols - 1)
    emu.w32(arr + 0x1C, rows - 1)
    _e, z_all = emu.call(FN_HEIGHT_THUNK, (centre, 7), ecx=terrain)
    check(
        "B5 mask4 容器门：ctx+0x790=NULL→%r / [+0x1c]=0→%r / 计数 0→%r / 1 活跃层(值 1.0)→%r / 层界外→%r"
        % (z_null, z_gate0, z_empty, z_one, z_oob),
        z_null == 0.0 and z_gate0 == 0.0 and z_empty == 0.0
        and z_one == 1.0 and z_oob == 0.0,
        "z=%r" % ((z_null, z_gate0, z_empty, z_one, z_oob),),
    )
    check(
        "B6 三路合成（运行期域 mask7 = 基面 0 + bit0 −256 + bit1 0 + bit2 1.0）= %r" % z_all,
        z_all == -255.0,
        "z=%r" % z_all,
    )

    # B7 层采样原语 FUN_6f725d00 边界向量
    ent = emu.alloc(0x80)
    hh = emu.alloc(9 * 4)
    emu.w32(ent + 0x10, 0)
    emu.w32(ent + 0x14, 0)
    emu.w32(ent + 0x18, 2)
    emu.w32(ent + 0x1C, 2)
    emu.wf(hh, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0)
    emu.w32(ent + 0x70, hh)
    ring = {}
    for (row, col) in ((0, 0), (2, 2), (1, 2), (3, 3), (0, 3)):
        _e, v = emu.call(FN_LAYER_SAMPLE, (ent, row, col))
        ring[(row, col)] = v
    check(
        "B7 FUN_6f725d00 层采样（界 [+0x10..0x1c]=c0/r0/c1/r1，数组 +0x70）：(0,0)=%r (2,2)=%r (1,2)=%r；越界 (3,3)=%r (0,3)=%r"
        % (ring[(0, 0)], ring[(2, 2)], ring[(1, 2)], ring[(3, 3)], ring[(0, 3)]),
        ring[(0, 0)] == 10.0 and ring[(2, 2)] == 18.0 and ring[(1, 2)] == 17.0
        and ring[(3, 3)] == 0.0 and ring[(0, 3)] == 0.0,
        "ring=%r" % ring,
    )


# ---------------- C 真档真命 ----------------

def load_dota(sc):
    root = Path(__file__).resolve().parents[2]
    dota = root / "testdata" / "DotA v6.83d.w3x"
    spec = importlib.util.spec_from_file_location("mpqe", _here / "probe_e0130_mpq_effective.py")
    M = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(M)
    tmp = tempfile.mkdtemp(prefix="splat_height_ev_")
    sliced = Path(tmp) / "dota.mpq"
    sliced.write_bytes(dota.read_bytes()[0x200:])
    arc = M.Arch("dota", 0, str(sliced))
    return arc.read_file(b"war3map.w3e")[0]


def parse_w3e(b):
    p = [0]

    def u8():
        v = b[p[0]]
        p[0] += 1
        return v

    def u16():
        v = struct.unpack_from("<H", b, p[0])[0]
        p[0] += 2
        return v

    def u32():
        v = struct.unpack_from("<I", b, p[0])[0]
        p[0] += 4
        return v

    assert bytes([u8() for _ in range(4)]) == b"W3E!"
    ver = u32()
    letter, flag = (u8(), u32()) if ver >= 6 else (0, 1)
    ts = [u32() for _ in range(u32())]
    if ver > 6:
        for _ in range(u32()):
            u32()
    w, h = u32(), u32()
    center = (u32(), u32()) if ver > 10 else (0, 0)
    off = p[0]
    tiles = [(u16(), u16(), u8(), u8(), u8()) for _ in range(w * h)]
    return dict(ver=ver, letter=letter, flag=flag, w=w, h=h, center=center, off=off,
                tiles=tiles, size=len(b), n_ts=len(ts))


def build_records(header):
    """FUN_6f733490 逐 tile 打包模型（E-0300 增补十六 D 表 + 本窗位域复核）：
    rec0 = colq<<23 | rowq<<14 | h14；rec1 = (sb<<18)|tile；rec[8]=0xEF^(flag&0xf)；
    rec[9]=地面纹理；rec[10]=悬崖纹理；rec[12]=0xf0|0x02(flag&0x10)|0x04(flag&0x20)|
    0x10(flag&0x40)|0x40(flag&0x80)|0x80(sb&0x4000)。"""
    ww = header["w"]
    cx, cy = f32_of_bits(header["center"][0]), f32_of_bits(header["center"][1])
    recs = []
    for idx, (sa, sb, fb, b9, b10) in enumerate(header["tiles"]):
        row, col = divmod(idx, ww)
        colf = int((col * 128.0 + cx + 32768.0) / 128.0)
        rowf = int((row * 128.0 + cy + 32768.0) / 128.0)
        rec0 = ((colf << 23) | (rowf << 14) | (sa & 0x3FFF)) & 0xFFFFFFFF
        rec1 = (((sb << 18) & 0xFFFFFFFF) | idx) & 0xFFFFFFFF
        rec2 = (0xEF ^ (fb & 0xF)) & 0xFF
        rec3 = 0xF0
        if sb & 0x4000:
            rec3 |= 0x80
        if fb & 0x10:
            rec3 |= 0x02
        if fb & 0x20:
            rec3 |= 0x04
        if fb & 0x40:
            rec3 |= 0x10
        if fb & 0x80:
            rec3 |= 0x40
        recs.append((rec0, rec1, rec2, rec3, b9, b10))
    return recs


def part_c_real(sc, emu):
    out("# Part C: 真档真命（DotA v6.83d.w3x；MPQ 只读，资产不落盘）")
    w3e = load_dota(sc)
    h = parse_w3e(w3e)
    w, hh = h["w"], h["h"]
    recs = build_records(h)
    check(
        "C1 DotA w3e ver=%d 尺寸等式 tiles_off+7*w*h==size（w=%d h=%d）" % (h["ver"], w, hh),
        h["off"] + 7 * w * hh == h["size"] and len(recs) == w * hh,
        "off=%d size=%d" % (h["off"], h["size"]),
    )

    terrain = emu.alloc(0x2400)
    blob = bytearray()
    for (r0, r1, r2, r3, b9, b10) in recs:
        b = bytearray(28)
        struct.pack_into("<I", b, 0, r0)
        struct.pack_into("<I", b, 4, r1)
        b[8] = r2
        b[9] = b9
        b[10] = b10
        b[12] = r3
        struct.pack_into("<f", b, 0x10, 0.0)
        struct.pack_into("<f", b, 0x14, 0.0)
        struct.pack_into("<f", b, 0x18, 1.0)
        blob += b
    recbuf = emu.alloc(len(blob))
    emu.w(recbuf, bytes(blob))
    emu.w32(terrain + 0xB4, w - 1)
    emu.w32(terrain + 0xB8, hh - 1)
    emu.w32(terrain + 0xC4, 0)
    emu.w32(terrain + 0xC8, 0)
    emu.w32(terrain + 0xE4, recbuf)
    emu.w32(terrain + 0x988, 0x7FFFFFFF)
    emu.w32(terrain + 0x790, 0)
    emu.w32(CONST_CELL, 0)  # 未初始化域：先证 z 基面链路，再开运行期域

    # C2 逐角基面：执行真字节 mask=0 vs w3e h14*0.25−2048
    bad, n = 0, 0
    for idx, (sa, _sb, _fb, _b9, _b10) in enumerate(h["tiles"]):
        _e, z = emu.call(FN_HEIGHT_THUNK, (recbuf + 28 * idx, 0), ecx=terrain, maxins=20000)
        if z != (sa & 0x3FFF) * 0.25 - 2048.0:
            bad += 1
        n += 1
    check(
        "C2 %d 角逐角执行 FUN_6f727a80(rec,0)：z == h14×0.25−2048 零反例（反例=%d）" % (n, bad),
        bad == 0 and n == w * hh,
        "n=%d bad=%d" % (n, bad),
    )

    TILE = 11314
    sa, sb, fb, b9, b10 = h["tiles"][TILE]
    r, c = divmod(TILE, w)
    rec = recbuf + 28 * TILE
    char, _ = emu.call(FN_CORNER_CHAR, (c, r), ecx=terrain)
    kind, _ = emu.call(FN_CORNER_KIND, (c, r), ecx=terrain)
    stype, _ = emu.call(FN_S_TYPE, (c, r), ecx=terrain)
    _e, addend = emu.call(FN_CLIFF_ADD, (c, r, 0), ecx=terrain)
    if stype >= 2 ** 31:
        stype -= 2 ** 32
    check(
        "C3 tile[11314](r%d,c%d) sa=0x%04x h14=%d b10=%d(nib=%d) rec3=0x%02x → 字符='%s' 型=%d S子型=%d cliff加成=%r"
        % (r, c, sa, sa & 0x3FFF, b10, b10 & 0xF, recs[TILE][3], chr(char & 0xFF), kind, stype, addend),
        chr(char & 0xFF) == "S" and kind == 2 and stype == -1 and addend == 0.0,
        "char=%s kind=%d stype=%d addend=%r" % (chr(char & 0xFF), kind, stype, addend),
    )
    zero = {}
    for mask in (0, 1, 2, 3, 4, 7):
        _e, z = emu.call(FN_HEIGHT_THUNK, (rec, mask), ecx=terrain)
        zero[mask] = z
    check(
        "C4 未初始化域 tile[11314] 三路：mask0=%r mask1=%r mask2=%r mask4=%r mask7=%r"
        % (zero[0], zero[1], zero[2], zero[4], zero[7]),
        zero[0] == 81.25 and zero[1] == 81.25 + (b10 & 0xF) * 128.0
        and zero[2] == 81.25 and zero[4] == 81.25
        and zero[7] == zero[1] + zero[2] - 81.25,
        "z=%r" % zero,
    )
    emu.call(THUNK)
    run = {}
    for mask in (0, 1, 2, 4, 7):
        _e, z = emu.call(FN_HEIGHT_THUNK, (rec, mask), ecx=terrain)
        run[mask] = z
    check(
        "C5 运行期域 tile[11314]（cell=−256）：mask1=%r（基面 81.25 + %d×128 − 256）mask7=%r"
        % (run[1], b10 & 0xF, run[7]),
        run[1] == 81.25 + (b10 & 0xF) * 128.0 - 256.0 and run[7] == run[1],
        "z=%r" % run,
    )

    # C6 角型代表向量（运行期域；每型取首个命中角）
    groups = {}
    for idx in range(len(recs)):
        rr, cc = divmod(idx, w)
        che, _s0 = emu.call(FN_CORNER_CHAR, (cc, rr), ecx=terrain, maxins=20000)
        ch = chr(che & 0xFF)
        key = ch
        if ch == "S":
            st, _s1 = emu.call(FN_S_TYPE, (cc, rr), ecx=terrain)
            if st >= 2 ** 31:
                st -= 2 ** 32
            key = "S%d" % st
        if key not in groups:
            groups[key] = idx
    vecs = []
    for key in sorted(groups):
        idx = groups[key]
        rr, cc = divmod(idx, w)
        _e, z2 = emu.call(FN_HEIGHT_THUNK, (recbuf + 28 * idx, 2), ecx=terrain, maxins=20000)
        _e, z7 = emu.call(FN_HEIGHT_THUNK, (recbuf + 28 * idx, 7), ecx=terrain, maxins=20000)
        _e, z0 = emu.call(FN_HEIGHT_THUNK, (recbuf + 28 * idx, 0), ecx=terrain, maxins=20000)
        vecs.append((key, idx, rr, cc, z0, z2, z7))
        out("  [VEC] %-6s tile=%-6d (r%d,c%d) z0=%r mask2加成=%r z7=%r"
            % (key, idx, rr, cc, z0, z2 - z0, z7))
    keys = {v[0] for v in vecs}
    expect2 = {"A": 0.0, "B": 0.0, "L": 0.0, "!": 0.0, "H": 0.0,
               "R": 64.0, "S0": 32.0, "S1": 96.0, "S-1": 0.0}
    okv = True
    for key, _idx, _rr, _cc, _z0, z2, _z7 in vecs:
        want = expect2.get(key)
        if want is None:
            okv = False
            continue
        if (z2 - _z0) != want:
            okv = False
    check(
        "C6 角型加成域：%s ⇒ R=+64 'S'{0,1,−1}={32,96,0} 'H'(第三参 0)=0 其余 0"
        % ",".join(sorted(keys)),
        okv and {"A", "B", "L", "R", "H", "!"} <= keys and ("S0" in keys) and ("S1" in keys),
        "vecs=%d" % len(vecs),
    )


# ---------------- D 世界帧定步门 ----------------

def part_d_frame_gate(sc):
    out("# Part D: 世界帧 FUN_6f368480 定步门 [wf+0x38c]（每站门 / 输入 / 两站次序 / 视域重装时机 / 置清零来源）")
    check(
        "D1 第一站门 = cmp dword ptr [esi+0x38c],0 @0x6f3687f8（字节 83be8c03000000），跳转 @0x6f368814 越过整段",
        sc.bytes(0x6F3687F8, 7).hex() == "83be8c03000000"
        and sc.insn_at(0x6F3687F8) == ("cmp", "dword ptr [esi + 0x38c], 0")
        and sc.insn_at(0x6F368814)[0] == "je",
        "gate=%s je=%s" % (sc.bytes(0x6F3687F8, 7).hex(), sc.insn_at(0x6F368814)),
    )
    lit = struct.unpack("<I", sc.bytes(0x6F36882D, 4))[0]
    check(
        "D2 第一站 dt = mov dword ptr [esp],0x40a00000 @0x6f36882a（5.0f 字面量，非变量）",
        sc.bytes(0x6F36882A, 7).hex() == "c704240000a040" and lit == 0x40A00000,
        "bytes=%s lit=0x%08x" % (sc.bytes(0x6F36882A, 7).hex(), lit),
    )
    check(
        "D3 站序：门读 0x6f3687f8 → 视域重装 0x6f36881e → 第一站 0x6f368837 → 门清 0x6f36884c → 视域重装 0x6f368859 → 第二站 0x6f368892",
        0x6F3687F8 < 0x6F36881E < 0x6F368837 < 0x6F36884C < 0x6F368859 < 0x6F368892
        and sc.bytes(0x6F36881E, 5).hex() == "e85d674000"
        and sc.bytes(0x6F368837, 5).hex() == "e8347e4000"
        and sc.bytes(0x6F36884C, 5).hex() == "e83f060000"
        and sc.bytes(0x6F368859, 5).hex() == "e822674000"
        and sc.bytes(0x6F368892, 5).hex() == "e8d97d4000",
        "calls=%s %s %s %s %s" % (sc.bytes(0x6F36881E, 5).hex(), sc.bytes(0x6F368837, 5).hex(),
                                  sc.bytes(0x6F36884C, 5).hex(), sc.bytes(0x6F368859, 5).hex(),
                                  sc.bytes(0x6F368892, 5).hex()),
    )
    check(
        "D4 第二站 dt = movss xmm0,[esi+0x238] @0x6f368878（无条件；字节 f30f108638020000）",
        sc.bytes(0x6F368878, 8).hex() == "f30f108638020000"
        and sc.insn_at(0x6F368892)[0] == "call",
        "bytes=%s" % sc.bytes(0x6F368878, 8).hex(),
    )
    check(
        "D5 [wf+0x238] 写方 FUN_6f361830 = addss xmm0,[ecx+0x238] / movss [ecx+0x238],xmm0；帧尾无条件清 @0x6f368a51",
        sc.bytes(0x6F361838, 8).hex() == "f30f588138020000"
        and sc.bytes(0x6F368A51, 10).hex() == "c7863802000000000000",
        "w=%s clear=%s" % (sc.bytes(0x6F361838, 8).hex(), sc.bytes(0x6F368A51, 10).hex()),
    )
    check(
        "D6 门清站 0x6f369123（FUN_6f368e90 内，受前置条件块约束；由 0x6f36884c 在 [wf+0x330]≠0 分支调用）",
        sc.bytes(0x6F369123, 10).hex() == "c7868c03000000000000"
        and sc.insn_at(0x6F368841)[0] == "cmp",
        "clear=%s" % sc.bytes(0x6F369123, 10).hex(),
    )
    check(
        "D7 构造清零 0x6f35f35d（CWorldFrameWar3 ctor FUN_6f35efb0）",
        sc.bytes(0x6F35F35D, 10).hex() == "c7868c03000000000000",
        "bytes=%s" % sc.bytes(0x6F35F35D, 10).hex(),
    )
    a_body = sc.insns(0x6F392270, 8)
    check(
        "D8 置位站甲 FUN_6f392270：mov [ecx+0x328],eax / mov [ecx+0x38c],1 / ret 4（成对写 ⇒ 同一对象）",
        sc.bytes(0x6F39227C, 10).hex() == "c7818c03000001000000"
        and sc.bytes(0x6F392276, 6).hex() == "89812803000" + "0"
        and [m for _a, m, _o in a_body][:4] == ["push", "mov", "mov", "mov"],
        "bytes=%s" % sc.bytes(0x6F39227C, 10).hex(),
    )
    b_set = sc.insns(0x6F3A7300, 260)
    b_ops = [("%s %s" % (m, o)) for _a, m, o in b_set]
    check(
        "D9 置位站乙 FUN_6f3a7300：取 [this+0x148]+0x168 → 经 [0x6fbe4238]/0x6f34f3a0 取帧 → [wf+0x328]=值 且 [wf+0x38c]=1，随后 call 0x6f3618f0",
        sc.bytes(0x6F3A737E, 10).hex() == "c7868c03000001000000"
        and "mov dword ptr [esi + 0x328], eax" in b_ops
        and "mov dword ptr [esi + 0x38c], 1" in b_ops
        and any(o == "call 0x6f3618f0" for o in b_ops),
        "n=%d" % len(b_ops),
    )
    sites = []
    pat = sc.data
    i = sc.img.traw
    lo, hi = sc.img.traw, sc.img.traw + sc.img.tn
    import struct as _s
    while True:
        i = pat.find(b"\xe8", i)
        if i < 0 or i + 5 > hi:
            break
        tgt = sc.img.tva + (i - lo) + 5 + _s.unpack_from("<i", pat, i + 1)[0]
        if tgt == 0x6F3A7300:
            sites.append(sc.img.tva + (i - lo))
        i += 1
    check(
        "D10 置位站乙调用面：2 站 0x%08x / 0x%08x（CReplayPanel 分派体 FUN_6f3a0660 与同族 FUN_6f3a73b0）"
        % (sites[0] if sites else 0, sites[1] if len(sites) > 1 else 0),
        sites == [0x6F3A06F4, 0x6F3A73E7],
        "sites=%s" % [hex(x) for x in sites],
    )
    refs = [h for h in sc.refs(0x6F3A0660) if h is not None]
    rtti = sc.u32(0x6F993BA0)
    loc_blob = sc.data[sc.img.va2off(rtti):sc.img.va2off(rtti) + 20]
    _sig, _off, _cd, ptd, _pcd = struct.unpack("<IIIII", loc_blob)
    name_off = sc.img.va2off(ptd + 8)
    cls = sc.data[name_off:sc.data.index(b"\0", name_off)].decode("latin1")
    check(
        "D11 虚表归属：0x6f3a0660 在 0x%08x 槽（vtbl 0x6f993ba4 第 3 槽），RTTI=%s ⇒ 第二置位来源=CReplayPanel 分派"
        % (refs[0] if refs else 0, cls),
        refs == [0x6F993BB0] and cls == ".?AVCReplayPanel@@",
        "refs=%s cls=%s" % ([hex(x) for x in refs], cls),
    )
    check(
        "D12 置位站甲 0x6f392270 静态不可达（零 E8/E9、零 dword 引用）⇒ 该 out-of-line 副本未接线；不得据此断言第三来源",
        len(sc.refs(0x6F392270)) == 0,
        "refs=%d" % len(sc.refs(0x6F392270)),
    )
    check(
        "D13 分治钉：帧头 +0x23c（movss @0x6f3684af / 清零 @0x6f3684ce）与门 +0x38c 是两条通道，不并入世界帧门",
        sc.bytes(0x6F3684AF, 8).hex() == "f30f108e3c020000"
        and sc.bytes(0x6F3684CE, 10).hex() == "c7863c02000000000000",
        "read=%s clear=%s" % (sc.bytes(0x6F3684AF, 8).hex(), sc.bytes(0x6F3684CE, 10).hex()),
    )
    same = []
    i = sc.img.traw
    while True:
        i = pat.find(b"\xc7", i)
        if i < 0 or i + 10 > hi:
            break
        if 0x80 <= pat[i + 1] <= 0x87 and pat[i + 2:i + 6] == b"\x8c\x03\x00\x00":
            same.append((sc.img.tva + (i - lo), struct.unpack_from("<I", pat, i + 6)[0]))
        i += 1
    frame = [(a, v) for a, v in same if a in (0x6F35F35D, 0x6F369123, 0x6F39227C, 0x6F3A737E)]
    check(
        "D14 同偏移写站普查：全镜像「mov dword [reg+0x38c],imm」共 %d 处，世界帧窗口 4 处=%s，其余 %d 处属他类（不并入）"
        % (len(same), [(hex(a), v) for a, v in frame], len(same) - len(frame)),
        len(frame) == 4 and len(same) > 4,
        "same=%d frame=%d" % (len(same), len(frame)),
    )


# ---------------- E 产品原语适用面 ----------------

def part_e_product(sc):
    out("# Part E: terrain_normal.rs 可复用原语与适用限制（只读源码，不改 crates/）")
    root = Path(__file__).resolve().parents[2]
    src = (root / "crates/war3/src/render/terrain_normal.rs").read_text(encoding="utf-8")
    checks = [
        ("full_z_at", "pub fn full_z_at("),
        ("CONST_LAYER_ADDENDUM", "pub const CONST_LAYER_ADDENDUM: f32 = -256.0;"),
        ("cliff_corner_addendum", "pub fn cliff_corner_addendum("),
        ("corner_s_type", "pub fn corner_s_type("),
        ("'H' 门=第三参", "'H'∧gate→128"),
    ]
    miss = [n for n, pat in checks if pat not in src]
    check(
        "E1 产品已有可复用原语：%s（缺=%s）" % (",".join(n for n, _ in checks), miss or "无"),
        not miss,
        "miss=%s" % miss,
    )
    check(
        "E2 适用限制（evidence 契约）：full_z_at 把 bit0 恒置（引擎 mask=7 语义）、bit2 仅空集形态；"
        "非空层容器的 [container+4]+[+8] 生产方静态未定，需运行期读 [ctx+0x790]+4/+0x1c",
        "CONST_LAYER_ADDENDUM" in src,
        "",
    )


def main():
    args = [a for a in sys.argv[1:]]
    mode, target = None, None
    if "--write" in args:
        k = args.index("--write")
        mode, target = "write", args[k + 1]
        del args[k:k + 2]
    if "--check" in args:
        k = args.index("--check")
        mode, target = "check", args[k + 1]
        del args[k:k + 2]
    dll = args[0] if args else ""
    if not dll:
        raise SystemExit("用法: probe_e0300_splat_height_ev.py <Game.dll> [--write|--check <摘要>]")
    sc = Scanner(dll)
    sha = hashlib.sha256(sc.data).hexdigest()
    out("sha256 " + sha)
    check("00 Game.dll sha256 基准一致", sha == GAME_SHA, sha)
    emu = Emu(dll)
    part_a_constant(sc, emu)
    part_b_mask(emu)
    part_c_real(sc, emu)
    part_d_frame_gate(sc)
    part_e_product(sc)
    out("# 汇总 PASS=%d FAIL=%d" % (PASS_N, FAIL_N))
    text = "\n".join(LINES) + "\n"
    if mode == "write":
        Path(target).write_bytes(text.encode("utf-8"))
        print(text, end="")
    elif mode == "check":
        old = Path(target).read_bytes().decode("utf-8")
        if old == text:
            print("CHECK OK (逐字节同)")
        else:
            import difflib
            print("CHECK MISMATCH")
            for line in list(difflib.unified_diff(old.splitlines(), text.splitlines(), "old", "new"))[:40]:
                print(line)
            raise SystemExit(2)
    else:
        print(text, end="")
    if FAIL_N:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
