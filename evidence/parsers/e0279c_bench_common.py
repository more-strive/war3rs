# -*- coding: utf-8 -*-
"""E-0279c 执行台公共台架（AUDIO-EV3 纯取证窗 2026-12-09；主探针 probe_e0279c_audio_ev3.py 调用）。

性质：uc_emu32 真字节执行台的共享装配——映射页 0（SEH 序言读写 fs:[0]）、FPCW/MXCSR 线程缺省值、
栈 cookie 校验体保 EAX 桩、Storm 导入替身面、ANIMSOUND 池＋AnimLookups 表真初始化、合成 SLK DB
（真装载体 FUN_6f32f2c0 的数据源）、标签捕获桩。桩面逐条标注被替体的真实 ret n（ret_n 对表见主探针头注）。
只读盘面 Game.dll；不启动任何进程、不触碰运行期（unicorn 为指令语义器）。
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
import uc_emu32 as U  # noqa: E402
from uc_emu32 import xr  # noqa: E402

DLL = os.path.normpath(os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll"))

EAXr, ECXr, EDXr, EIPr, ESPr = (xr.UC_X86_REG_EAX, xr.UC_X86_REG_ECX, xr.UC_X86_REG_EDX,
                                xr.UC_X86_REG_EIP, xr.UC_X86_REG_ESP)

# AnimLookups 表宿主／ANIMSOUND 池（E-0279 增补⑥：静态初始化 FUN_6f008d30 / 池初始化 FUN_6f008b70）
TABLE_HOST = 0x6FBE6094
CAT_WORD = 0x6FB694A4  # 声音选项位字（.data 文件镜像初值 0x7f）
MASTER = 0x6FB69490    # SoundManager 日志对象指针槽


def cstr(mm, p, n=300):
    if not p:
        return b""
    b = mm.r(p, n)
    z = b.find(b"\0")
    return b[:z if z >= 0 else n]


def putstr(mm, s):
    if isinstance(s, str):
        s = s.encode("latin-1")
    p = mm.alloc(len(s) + 1)
    mm.w(p, s + b"\0")
    return p


def make_machine(cat=0x7F):
    """通用台：页 0 映射（fs:[0] 落 0 页）＋FPCW＋cookie 桩＋Storm 分配/名表替身。"""
    m = U.Machine(DLL)
    mu = m.mu
    mu.mem_map(0, 0x1000)
    mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.w32(CAT_WORD, cat)
    m.add_func_hook(0x6F771125, lambda mm, ab: (0, mm.mu.reg_read(EAXr)))  # 栈 cookie 校验（裸 ret，保 EAX）
    m.add_func_hook(0x6F77121F, lambda mm, ab: (1, 0))                    # CRT atexit（1 参）
    m.add_site_hook(0x6F008B8B, lambda mm: mm.mu.reg_write(EIPr, 0x6F008B8C))  # atexit 调用站跳过
    m.add_site_hook(0x6F008D4E, lambda mm: mm.mu.reg_write(EIPr, 0x6F008D4F))

    def s_alloc(mm, ab):
        return 4, mm.alloc(mm.r32(ab))                 # Storm!#401 SMemAlloc（4 实参 stdcall）

    def s_realloc(mm, ab):
        _old, n = mm.r32(ab), mm.r32(ab + 4)           # Storm!#405 SMemReAlloc（5 实参；按新尺寸另分配不拷旧）
        if n > 0x1000000:
            n = 0x1000
        return 5, mm.alloc(n)

    def fnv(mm, ab):
        h = 0x811C9DC5
        for c in cstr(mm, mm.r32(ab)):
            h = ((h ^ c) * 0x01000193) & 0xFFFFFFFF
        return 1, h                                   # Storm!#590 串哈希替身

    def strdup(mm, ab):
        s = cstr(mm, mm.r32(ab))
        p = mm.alloc(len(s) + 1)                      # Storm!#507 名驻留（3 实参）
        mm.w(p, s + b"\0")
        return 3, p

    def h_memset(mm, ab):
        dst, val, n = mm.r32(ab, 3)
        mm.w(dst, bytes([val & 0xFF]) * n)
        return 0, dst

    m.set_import(("Storm.dll", "#401"), s_alloc)
    m.set_import(("Storm.dll", "#403"), lambda mm, ab: (4, 0))
    m.set_import(("Storm.dll", "#405"), s_realloc)
    m.set_import(("Storm.dll", "#590"), fnv)
    m.set_import(("Storm.dll", "#507"), strdup)
    m.set_import(("MSVCR120.dll", "memset"), h_memset)
    logobj, logvt = m.alloc(8), m.alloc(0x20)
    m.w32(logobj, logvt)
    m.w32(MASTER, logobj)
    stub = m.alloc(16)
    m.w(stub, b"\xc3" * 16)
    m.w32(logvt + 0xC, stub)
    m.add_func_hook(stub, lambda mm, ab: (0, 0))
    return m


def init_animlookups(m):
    """真 FUN_6f008b70 池初始化＋真 FUN_6f008d30 表初始化。返回 (池初始化返回值, 表初始化返回值)。"""
    return m.call(0x6F008B70)[0], m.call(0x6F008D30)[0]


class SynthDb:
    """合成 SLK DB：FUN_6f17c020 返回的库对象（真 FUN_6f17bfa0 行计数／真 FUN_6f323ba0 取格经虚表 +0x10/+0x14）。"""

    def __init__(self, m):
        self.m = m
        self.vt, self.obj = m.alloc(0x40), m.alloc(0x20)
        m.w32(self.obj, self.vt)
        self.cells, self.nrows = {}, 0

        def mk(fn):
            p = m.alloc(16)
            m.w(p, b"\xc3" * 16)
            m.add_func_hook(p, fn)
            return p

        def h_count(mm, ab):
            return 0, self.nrows

        def h_cell(mm, ab):
            c = self.cells.get((mm.mu.reg_read(EDXr), mm.r32(ab)))
            if c is None:
                return 2, 0
            p = mm.alloc(8)
            mm.w(p, c)
            return 2, p

        m.w32(self.vt + 0x10, mk(h_count))
        m.w32(self.vt + 0x14, mk(h_cell))
        m.add_func_hook(0x6F17C020, lambda mm, ab: (0, self.obj))  # 开库（裸 ret）
        m.add_func_hook(0x6F17BC30, lambda mm, ab: (0, 1))        # 关库（裸 ret）

    def set_rows(self, rows):
        """rows=[(X1, X2), ...]（1 起行号；行 0＝表头不供格）。"""
        self.cells = {}
        for i, (a, b) in enumerate(rows):
            self.cells[(i + 1, 0)] = b"S\x00\x00\x00" + struct.pack("<I", putstr(self.m, a))
            self.cells[(i + 1, 1)] = b"S\x00\x00\x00" + struct.pack("<I", putstr(self.m, b))
        self.nrows = len(rows) + 1


def load_table(m, rows):
    """真 FUN_6f32f2c0 装载（合成 DB）。返回装载体返回值。"""
    db = SynthDb(m)
    db.set_rows(rows)
    return m.call(0x6F32F2C0, ecx=0xDEAD)[0]


def key4(s):
    """FUN_6f04f160 独立参考实现：前 ≤4 字节大端打包（NUL 即止）。"""
    h = 0
    for ch in s.encode("latin-1")[:4]:
        if ch == 0:
            break
        h = ((h << 8) | ch) & 0xFFFFFFFF
    return h


class LabelCapture:
    """FUN_6f33b890 桩（真体 ret 0x10＝4 栈参）：捕获送达的标签串。"""

    def __init__(self, m):
        self.labels = []
        self.m = m
        m.add_func_hook(0x6F33B890, self.h)
        self.hits = [0]
        m.add_site_hook(0x6F33B210, self.on_enter)

    def h(self, mm, ab):
        self.labels.append(cstr(mm, mm.mu.reg_read(ECXr)).decode("latin-1"))
        return 4, 0

    def on_enter(self, mm):
        self.hits[0] += 1

    def probe(self, code):
        """真 FUN_6f33b210(码, &位置, 0, 0)：返回送达标签或 None。"""
        self.labels = []
        self.hits[0] = 0
        pos = self.m.alloc(12)
        self.m.call(0x6F33B210, args=(0, 0), ecx=putstr(self.m, code), edx=pos)
        return self.labels[0] if self.labels else None


def walk_table(m):
    """AnimLookups 表桶链走查（编码取自真 FUN_6f3329f0：桶=12B，首柄 [桶+8]，柄+4=哈希，柄+0xc=下一柄（>0 续））。
    返回 (mask, [[柄, ...] 每桶], {柄: 哈希}, {柄: 标签串})。"""
    host = TABLE_HOST
    mask = m.r32(host + 0x24)
    base = m.r32(host + 0x1C)
    chains, hashes, labels = [], {}, {}
    for i in range(mask + 1):
        b = base + 12 * i
        h = m.r32(b + 8)
        chain = []
        guard = 0
        while h > 0 and h < 0x80000000 and guard < 100000:
            chain.append(h)
            hashes[h] = m.r32(h + 4)
            labels[h] = cstr(m, m.r32(h + 0x1C)).decode("latin-1")
            h = m.r32(h + 0xC)
            guard += 1
        chains.append(chain)
    return mask, chains, hashes, labels
