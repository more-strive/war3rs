# e0300_shev2_rig.py -- SPLAT-HEIGHT-EV2（E-0300 增补十八，w44 第㊴轮，2026-12-09）执行台与装载器台架
# 目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 四件台架（供 probe_e0300_splat_height_ev2.py 使用；纯台架，不含被测结论）：
#   Scanner  盘面静态读取：节表／常量／函数线性反汇编（沿 probe_e0250e_cells.py 的 Img）／
#            三形引用扫描（绝对 dword、任意位置 rel32、RVA 形）／位移普查（指令级过滤）
#   Emu      真字节执行台（承 probe_e0300_splat_height_ev.py 的 Emu：成栈 [ret=stub][args][MAGIC]，
#            x87 返回值经 stub 的 fstp 落内存）
#   Loader   合成流上执行真装载器 FUN_6f733490：读体／记录初始化／打包循环／数组增长逻辑／尾站全真字节；
#            替身只有 Storm 分配器三转跳（0x6f120628/62e/5ce）与 FUN_6f7299e0（读配置算 +0x7ec..，
#            不碰记录数组）；libm sqrt 经 uc_emu32.install_msvcr_math（Python 双精度，IEEE 精确舍入）
#   maps     四图 w3e 取数（MPQ 只读、内存切片＋临时容器，调用方负责清理）
# 只读盘面文件；零 War3.exe 启动/attach；资产不落盘入仓。
import bisect
import hashlib
import importlib.util
import struct
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402
from capstone import x86_const as X  # noqa: E402

_here = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("cells", _here / "probe_e0250e_cells.py")
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
REPO = Path(__file__).resolve().parents[2]
DLL = REPO / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"


def f32_of_bits(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def bits_of_f32(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def sha256_file(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


# ---------------- 盘面静态 ----------------

class Scanner:
    def __init__(self, path=DLL):
        self.img = C.Img(str(path))
        self.data = self.img.data
        self.secs = [(n, sva, vsz, raw, rsz) for n, sva, vsz, raw, rsz, _c in self.img.secs]

    def sec_of(self, va):
        for name, sva, vsize, raw, rsize, _chars in self.img.secs:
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

    def insns(self, entry, maxins=4000):
        """自入口线性反汇编到 INT3 填充／解码中断；返回 [(地址, 助记符, 操作数)]。"""
        return [(i.address, i.mnemonic, i.op_str) for i in self.img.iter_func(entry, maxins, False)]

    def text(self, entry, maxins=4000):
        return {a: ("%s %s" % (m, o)).rstrip() for a, m, o in self.insns(entry, maxins)}

    def cstr(self, va):
        o = self.img.va2off(va)
        return self.data[o:self.data.index(b"\0", o)].decode("latin1")

    def off2sec(self, off):
        for name, sva, vsize, raw, rsize in self.secs:
            if raw <= off < raw + rsize:
                return name, sva + (off - raw)
        return None, None

    def refs_abs(self, target):
        """形 (1)：全文件小端 dword == target（覆盖虚表／函数指针表／push|mov imm32）。"""
        pat = struct.pack("<I", target & 0xFFFFFFFF)
        out, i = [], 0
        d = self.data
        while True:
            i = d.find(pat, i)
            if i < 0:
                return out
            out.append(self.off2sec(i) + (i,))
            i += 1

    def refs_rel32(self, target):
        """形 (2)：任一原始节内任意字节位置 off，若 field_va + 4 + s32(field) == target 即命中
        （覆盖 E8/E9/0F 8x/lea-rel 等一切 PC 相对形，不依赖指令对齐）。
        实现：rel32 值随 off 线性递减 1，按 256 字节块以「高 3 字节常量＋低字节＝(V0−off)&0xff」筛候选再逐个核实。"""
        t = target & 0xFFFFFFFF
        d = self.data
        hits = []
        for name, sva, vsize, raw, rsize in self.secs:
            n = min(vsize, rsize)
            base = (t - sva - 4) & 0xFFFFFFFF  # off=0 处的 field 值
            for k in range(0, n, 256):
                V = (base - k) & 0xFFFFFFFF    # 块首 off=k 处的 field 值；块内逐字节减 1
                b = V & 0xFF
                # 块内高 24 位只在 j=b+1 处借位一次：两段各恒定
                spans = ((0, b, V >> 8), (b + 1, min(255, n - 1 - k), ((V - 256) & 0xFFFFFFFF) >> 8))
                for j0, j1, hi in spans:
                    if j1 < j0 or j1 - j0 + 4 < 4:
                        continue
                    pat = struct.pack("<I", (hi << 8) & 0xFFFFFFFF)[1:]  # 高 3 字节（低→高）
                    seg = d[raw + k + j0:raw + k + j1 + 4]
                    p = seg.find(pat)
                    while p >= 0:
                        off = k + j0 + p - 1
                        if struct.unpack_from("<I", d, raw + off)[0] == ((V - (off - k)) & 0xFFFFFFFF):
                            hits.append((name, sva + off))
                        p = seg.find(pat, p + 1)
        return hits

    def refs_rel32_naive(self, target, sec=".text"):
        """形 (2) 的朴素逐字节实现（自检对照用；只扫指定节）。"""
        t = target & 0xFFFFFFFF
        for name, sva, vsize, raw, rsize in self.secs:
            if name != sec:
                continue
            n = min(vsize, rsize)
            d = self.data
            out = []
            for off in range(n - 3):
                if struct.unpack_from("<I", d, raw + off)[0] == ((t - sva - 4 - off) & 0xFFFFFFFF):
                    out.append((name, sva + off))
            return out
        return []

    def refs_rva(self, target):
        """形 (3)：小端 dword == target−ImageBase（数据表存 RVA 的形）。"""
        return self.refs_abs(target - self.img.base)

    def host_of(self, site, maxback=24):
        """站点宿主函数入口：站点之前最近的 INT3 后首字节锚点中，取「自该锚点线性反汇编恰在站点处落于指令起点」
        的最远者；无则 None。"""
        off = self.img.va2off(site)
        if off is None:
            return None
        md = self.img.md
        best = None
        for a in self.img.prev_anchors(off, maxback):
            pos, n = a, 0
            while pos <= off and n < 6000:
                got = None
                for ins in md.disasm(self.data[pos:pos + 16], self.img.off2va(pos)):
                    got = ins
                    break
                if got is None or got.mnemonic == "int3":
                    break
                if got.address == site:
                    best = self.img.off2va(a)
                    break
                pos += got.size
                n += 1
        return best

    def e8e9_sites(self, target):
        """.text 字节级 E8/E9 rel32 解出的直达站（重叠匹配）。"""
        out = []
        tva, traw, tn = self.img.tva, self.img.traw, self.img.tn
        seg = self.data[traw:traw + tn]
        for op, tag in ((b"\xe8", "E8"), (b"\xe9", "E9")):
            i = seg.find(op)
            while i >= 0:
                if i + 5 <= tn:
                    tgt = tva + i + 5 + struct.unpack_from("<i", seg, i + 1)[0]
                    if tgt == target:
                        out.append((tag, tva + i))
                i = seg.find(op, i + 1)
        return sorted(out, key=lambda r: r[1])

    def disp_hits(self, lo, hi, disp, mnems=None):
        """带内位移普查：自 16 字节对齐的 INT3 后首字节线性反汇编，列出内存操作数位移==disp 的指令
        （指令级，去掉跨指令伪命中）。返回 [(指令地址, 文本, 宿主入口猜测)]。"""
        tva, traw = self.img.tva, self.img.traw
        tn = min(self.img.text[2], self.img.text[4])
        lo_off, hi_off = self.img.va2off(lo), self.img.va2off(hi)
        anchors = self.img.anchors
        k0 = bisect.bisect_left(anchors, lo_off)
        k1 = bisect.bisect_left(anchors, hi_off)
        md = self.img.mdd
        d = self.data
        seen = set()
        rows = []
        for a in anchors[k0:k1]:
            pos, n = a, 0
            while pos < hi_off and n < 6000 and (pos - traw) < tn:
                if d[pos] == 0xCC and pos != a:
                    break
                got = None
                for ins in md.disasm(d[pos:pos + 16], tva + (pos - traw)):
                    got = ins
                    break
                if got is None:
                    break
                if mnems is None or got.mnemonic in mnems:
                    for op in got.operands:
                        if op.type == X.X86_OP_MEM and op.mem.disp == disp and got.address not in seen:
                            # seen 只用于去重，不作为终止条件（失步的前序扫描可能已「见过」本函数入口）
                            rows.append((got.address, "%s %s" % (got.mnemonic, got.op_str), tva + (a - traw)))
                            seen.add(got.address)
                            break
                pos += got.size
                n += 1
        return rows


# ---------------- 真字节执行台 ----------------

class Emu:
    MAGIC = 0x30000000
    STACK_TOP = 0x00200000

    def __init__(self, dll=DLL):
        self.m = Machine(str(dll))
        self.mu = self.m.mu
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

    def call(self, entry, args=(), ecx=None, edx=None, maxins=2000000):
        """返回 (eax, st0_as_f32)；非浮点返回函数忽略第二项。"""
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
        self.m.pending_error = None
        mu.emu_start(entry, self.MAGIC, 0, maxins)
        if self.m.pending_error is not None:
            raise self.m.pending_error
        eip = mu.reg_read(xr.UC_X86_REG_EIP)
        if eip != self.MAGIC:
            raise self.m.EmuError("未达返回哨兵（入口 0x%08x，eip=0x%08x）" % (entry, eip))
        return mu.reg_read(xr.UC_X86_REG_EAX), self.rf(self.cap)


# ---------------- 真装载器台架 ----------------

FN_LOADER = 0x6F733490          # FUN_6f733490(this=CTerrain, stream, version) → 1；ret 8
SITE_LOOP_END = 0x6F733684      # 主循环出口（尾站前）
SITE_TAIL_END = 0x6F73369A      # FUN_6f73cd30 返回后、FUN_6f7299e0 前
THUNK_ALLOC, THUNK_REALLOC, THUNK_FREE = 0x6F120628, 0x6F12062E, 0x6F1205CE
FN_POST_CONFIG = 0x6F7299E0     # 读配置算 +0x7ec..（台内替身）
# 记录 word+0xc 的 `or …, ax` 写站（地形带位移普查所得七站；高字节即 rec[0xd]）
WORD13_OR_SITES = (
    (0x6F714FD9, xr.UC_X86_REG_EBX), (0x6F71A062, xr.UC_X86_REG_ESI), (0x6F71A06B, xr.UC_X86_REG_ESI),
    (0x6F71A086, xr.UC_X86_REG_ESI), (0x6F72D38A, xr.UC_X86_REG_EBX), (0x6F72D393, xr.UC_X86_REG_EBX),
    (0x6F72D3AF, xr.UC_X86_REG_EBX),
)


class Loader:
    """在合成流（窗口＝整段、永不重填）上执行真 FUN_6f733490。每图一台（Machine 新建，钩子不串图）。"""

    def __init__(self, dll=DLL):
        self.e = Emu(dll)
        m = self.e.m
        m.install_msvcr_math()
        self.allocs = []
        m.add_func_hook(THUNK_ALLOC, self._alloc)
        m.add_func_hook(THUNK_REALLOC, self._realloc)
        m.add_func_hook(THUNK_FREE, self._free)
        m.add_func_hook(FN_POST_CONFIG, lambda mm, ab: (0, 0))
        self.terrain = 0
        self.snap = {}
        self.word13 = {}
        self.phase = "loop"
        m.add_site_hook(SITE_LOOP_END, self._snap_loop)
        m.add_site_hook(SITE_TAIL_END, self._snap_tail)
        for site, reg in WORD13_OR_SITES:
            m.add_site_hook(site, self._mk_word13(site, reg))

    def _mk_word13(self, site, reg):
        def fn(mm):
            base = mm.mu.reg_read(reg)
            cur = struct.unpack("<H", mm.r(base + 0xC, 2))[0]
            ax = mm.mu.reg_read(xr.UC_X86_REG_EAX) & 0xFFFF
            if ((cur | ax) >> 8) != (cur >> 8):
                key = (self.phase, site)
                self.word13[key] = self.word13.get(key, 0) + 1
        return fn

    def _alloc(self, mm, ab):
        size = mm.r32(ab)
        p = mm.alloc(size)
        self.allocs.append(("alloc", 0, size, p))
        return 4, p

    def _realloc(self, mm, ab):
        old, size = mm.r32(ab), mm.r32(ab + 4)
        p = mm.alloc(size)
        self.allocs.append(("realloc", old, size, p))
        return 5, p

    def _free(self, mm, ab):
        self.allocs.append(("free", mm.r32(ab), 0, 0))
        return 4, 0

    def _array(self, mm):
        n = mm.r32(self.terrain + 0xE0)
        return n, mm.r32(self.terrain + 0xE4)

    def _snap_loop(self, mm):
        n, base = self._array(mm)
        self.snap["loop"] = bytes(mm.r(base, 28 * n))
        self.phase = "tail"

    def _snap_tail(self, mm):
        n, base = self._array(mm)
        self.snap["tail"] = bytes(mm.r(base, 28 * n))
        self.phase = "post"

    def load(self, w3e, w_off, ver, n_ts):
        """w3e＝整段 war3map.w3e 字节；w_off＝width 字段的文件偏移；n_ts＝地面 tileset 数（写 [this+0xf0]）。
        返回 dict：terrain／eax／n／base／pos／W／H／origin／loop（主循环后 28B×n）／tail（尾站后）／final／
        word13_sites（尾站阶段改写记录 word+0xc 高字节的站点计数）／allocs。"""
        e = self.e
        m = e.m
        mu = e.mu
        self.allocs = []
        self.snap = {}
        self.word13 = {}
        self.phase = "loop"
        terrain = e.alloc(0x2400)
        self.terrain = terrain
        e.w32(terrain + 0xF0, n_ts)
        body = bytes(w3e[w_off:])
        buf = e.alloc(len(body))
        e.w(buf, body)
        vt = e.alloc(0x20)
        e.w(vt, b"\xc3" * 0x20)
        refill = {"n": 0}

        def on_refill(mm, ab):
            refill["n"] += 1
            return 5, 0
        m.add_func_hook(vt + 8, on_refill)  # 重填回调（窗口＝整段，不应被调）
        stream = e.alloc(0x20)
        e.w32(stream, vt, buf, 0, len(body), len(body), 0)
        mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
        mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
        eax, _ = e.call(FN_LOADER, args=(stream, ver), ecx=terrain, maxins=1500000000)
        nrec, base = self._array(m)
        return {
            "terrain": terrain, "eax": eax, "n": nrec, "base": base,
            "pos": m.r32(stream + 0x14), "body": len(body),
            "W": m.r32(terrain + 0xB4), "H": m.r32(terrain + 0xB8),
            "origin_x": m.rf(terrain + 0xC8), "origin_y": m.rf(terrain + 0xC4),
            "loop": self.snap.get("loop"), "tail": self.snap.get("tail"),
            "final": bytes(m.r(base, 28 * nrec)),
            "word13": dict(sorted(self.word13.items())),
            "allocs": list(self.allocs),
            "refill": refill["n"],
        }


# ---------------- 真档取数 ----------------

MAPS = [
    ("roc-melee-2p-BootyBay", "war3.mpq", "(2)BootyBay.w3m"),
    ("tft-melee-4p-LostTemple", "War3x.mpq", "(4)LostTemple.w3x"),
    ("tft-melee-6p-GnollWood", "War3x.mpq", "(6)GnollWood.w3x"),
    ("custom-DotA683d", None, None),
]


def load_maps(tmpdir):
    """四图 war3map.w3e 字节；MPQ 只读，地图档切 0x200 头后落临时容器供 Arch 读取（tmpdir 由调用方清理）。"""
    spec = importlib.util.spec_from_file_location("mpqe", _here / "probe_e0130_mpq_effective.py")
    M = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(M)
    corpus = REPO / "testdata" / "WarcraftIIIFrozenThrone"
    dota = REPO / "testdata" / "DotA v6.83d.w3x"
    out = []
    for disp, mpq, inner in MAPS:
        if mpq is None:
            blob = dota.read_bytes()
            tag = "dota"
        else:
            blob = M.Arch(mpq, 0, str(corpus / mpq)).read_file(inner.encode("ascii"))[0]
            tag = inner.replace("(", "_").replace(")", "_")
        sliced = Path(tmpdir) / ("c__%s.mpq" % tag)
        sliced.write_bytes(blob[0x200:])
        out.append((disp, M.Arch("c-" + tag, 0, str(sliced)).read_file(b"war3map.w3e")[0]))
    return out


def parse_w3e_header(b):
    """w3e 头：magic／version／(ver>=6) letter+custom flag／tileset ids／(ver>=7) cliff ids；返回 width 字段偏移等。"""
    assert bytes(b[:4]) == b"W3E!"
    ver = struct.unpack_from("<I", b, 4)[0]
    q = 8
    if ver >= 6:
        q += 5
    n_ts = struct.unpack_from("<I", b, q)[0]
    q += 4 + 4 * n_ts
    n_cliff = 0
    if ver >= 7:
        n_cliff = struct.unpack_from("<I", b, q)[0]
        q += 4 + 4 * n_cliff
    return {"ver": ver, "n_ts": n_ts, "n_cliff": n_cliff, "w_off": q}


def make_tempdir(prefix):
    return tempfile.mkdtemp(prefix=prefix)
