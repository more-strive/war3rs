#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44g-emu.py v1 — 世界渲染 w44⑦ 取证窗真实字节执行台（E-0300 增补九）。

目的：把「读 asm → 手写成式」的判读交给 unicorn 执行 Game.dll 真实字节对拍（项目纪律 2026-11-27）。
本件只做执行与读数采集；场景在 e0300-w44g-scenarios.py，手写模型在 e0300-w44g-models.py（两套独立实现互拍，
对拍节在 e0300-w44g-compare.py／compare2.py，汇总入主探针 e0300-w44g-cliffskirt-probe.py）。

执行面（全部走盘面原字节，不做任何指令级自写解释）：
  裙边体 FUN_6f736d50／数组分配器 FUN_6f0e0490／6f0d6b50／6f0de110／6f0d6d90
  设备薄包装真身 FUN_6f0e35b0／6f0e3520／6f0e3550／6f0e3540／6f0e3640／6f0e3670／6f0e38e0／6f0e38d0／
  6f0e3500／6f0e34b0（设备对象＝合成对象＋合成虚表，槽 24/25/26/27/28/29/30/38/40 落在本件桩上，桩只记实参）
  cliff 纹理面 FUN_6f736c20／发射分派 FUN_6f705090／线框展开 FUN_6f705120／可见门 FUN_6f73de20／conv FUN_6f73de40
  迷雾掩码：创建 FUN_6f72abd0（设备槽 42 以 FUN_6f0e6980 真身＋Storm 分配替身执行）、纹理对象构造 FUN_6f0e45d0、
  标脏 FUN_6f7424c0／6f7424e0／6f742500／6f73ede0／6f0e38a0／6f0e3890／6f0e6bc0、填充 FUN_6f727210、
  LUT FUN_6f71f040／6f71ede0／6f71ef30、行变换 FUN_6f0eb9b0
  块级 quad 源 FUN_6f740ac0／级联 FUN_6f740da0／6f740cb0、上传体 FUN_6f73f430／FUN_6f741610、矩形 FUN_6f725030
  回退绘制门 FUN_6f737400／6f737620／6f737310、逐块灯取点 FUN_6f726500／6f73a830

替身面（头注列出，全部在本件 stub 字典里）：Storm!#401/#403/#405（引擎分配器）、MSVCR120!memcpy/memset、
MSVCR120!_libm_sse2_sqrt_precise（uc_emu32 自带）、纯色桶取用 FUN_6f703b80（只记色类）、纹理层复位 FUN_6f0e3710、
设备缓冲创建/释放 FUN_6f0e34c0／6f0e34f0、选灯 FUN_6f0cc650（只记入参）。其余一律真身。

只读盘面文件；不启动/不 attach 任何进程；不碰共享桥。确定性：合成内存全部显式初始化，输出只含读数。
"""
import importlib.util
import struct
from pathlib import Path

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("uc_emu32", HERE / "uc_emu32.py")
UC = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(UC)

DLL = HERE.parents[1] / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
GAMEDLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
DEV_STUBS = 0x21000000          # 设备虚槽桩地址区（独立映射，避开 uc_emu32 的导入桩区）
DEVICE_OBJ = 0x6FBC5420         # 引擎全局：当前渲染设备对象指针
DEVICE_VT = 0x6F95D960          # CGxDeviceOpenGl 虚表（E-0106 在库）
SLOT_STUB = {0x60: "fmt_a", 0x64: "fmt_b", 0x68: "emit", 0x6c: "elements", 0x70: "draw", 0x74: "submit_end",
             0x78: "end_batch", 0x98: "bind_block", 0xa0: "bind_buffer"}
SLOT_ARGC = {"fmt_a": 1, "fmt_b": 1, "emit": 13, "elements": 3, "draw": 0, "submit_end": 0, "end_batch": 0,
             "bind_block": 1, "bind_buffer": 1}     # 各桩 argc＝包装层压栈数（被调方自清）：fmt_a/fmt_b/bind_buffer/bind_block 各 push ecx 一枚
FAKE_TEX = 0x51500000           # 合成「纹理值」区（0x10000）：值 v=FAKE_TEX+16k，[v+0xc]=对象（FAKE_TEX+0x8000+16k）


class EmuError(Exception):
    pass


class Rig:
    """一次构建、多次调用：m.call 每次复位栈；合成堆内容跨调用保留。"""

    def __init__(self, dll=DLL):
        import hashlib
        self.sha = hashlib.sha256(Path(dll).read_bytes()).hexdigest()
        if self.sha != GAMEDLL_SHA:
            raise EmuError("Game.dll sha256 MISMATCH: %s" % self.sha)
        m = UC.Machine(str(dll))
        self.m = m
        m.mu.mem_map(0, 0x1000)                       # fs:[0] 落 0 页（SEH 序言读 fs:[0]；帧链内容无语义）
        m.mu.mem_map(DEV_STUBS, 0x1000)
        m.mu.mem_write(DEV_STUBS, b"\xc3" * 0x1000)
        m.mu.mem_map(FAKE_TEX, 0x10000)               # 合成纹理值区（显式清零，读数确定）
        m.install_msvcr_math()
        self.log = []
        self.allocs = {}
        self._install_storm()
        self._install_crt()
        self.stub_addr = {}             # 槽桩名 → 桩地址（合成虚表重建时引用）
        self._install_device()
        self.stub = {}

    # ---------- 导入替身 ----------
    def _thunk_key(self, va):
        if self.m.r(va, 2) != b"\xff\x25":
            raise EmuError("0x%08x 不是导入转跳" % va)
        slot = self.m.r32(va + 2)
        for dll, nm, s, _ in self.m.imports:
            if s == slot:
                return (dll, nm)
        raise EmuError("导入槽 0x%08x 不在导入表" % slot)

    def _install_storm(self):
        m = self.m
        k401 = self._thunk_key(0x6F120628)
        k403 = self._thunk_key(0x6F1205CE)
        k405 = self._thunk_key(0x6F12062E)
        self.storm_keys = (k401, k403, k405)

        def alloc(mm, ab):
            size = mm.r32(ab)
            p = mm.alloc(max(size, 1))
            self.allocs[p] = size
            return 4, p

        def free(mm, ab):
            p = mm.r32(ab)
            self.allocs.pop(p, None)
            return 4, 0

        def realloc(mm, ab):
            old, size = mm.r32(ab), mm.r32(ab + 4)
            p = mm.alloc(max(size, 1))
            self.allocs[p] = size
            if old:
                n = min(self.allocs.get(old, 0), size)
                if n:
                    mm.w(p, mm.r(old, n))
                self.allocs.pop(old, None)
            return 5, p

        m.set_import(k401, alloc)
        m.set_import(k403, free)
        m.set_import(k405, realloc)

    def _install_crt(self):
        m = self.m
        names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}

        def key_of_thunk(va):
            return names.get(self.m.r32(va + 2))

        kmemcpy = key_of_thunk(0x6F771A66)
        kmemset = key_of_thunk(0x6F7716BA)

        def memcpy(mm, ab):
            dst, src, n = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)
            if n:
                mm.w(dst, mm.r(src, n))
            return 3, dst

        def memset(mm, ab):
            dst, c, n = mm.r32(ab), mm.r32(ab + 4) & 0xFF, mm.r32(ab + 8)
            if n:
                mm.w(dst, bytes([c]) * n)
            return 3, dst

        m.set_import(kmemcpy, memcpy)
        m.set_import(kmemset, memset)

    # ---------- 设备对象与虚槽桩 ----------
    def _install_device(self):
        m = self.m
        self.vt = m.alloc(45 * 4)
        self.dev = m.alloc(0x40)
        m.w32(self.dev, self.vt)
        m.w32(DEVICE_OBJ, self.dev)
        for i, (off, name) in enumerate(sorted(SLOT_STUB.items())):
            a = DEV_STUBS + 0x10 * i
            self.stub_addr[name] = a
            m.w32(self.vt + off, a)
            m.add_func_hook(a, self._slot_fn(name))

    def _slot_fn(self, name):
        argc = SLOT_ARGC[name]

        def fn(mm, argbase):
            args = mm.r32(argbase, argc) if argc else []
            self.log.append((name,) + tuple(args))
            # 桩触发时就地留档：调用方稍后可能释放／复用这些缓冲（裙边索引数组只增不减、被下一节点复写）
            if name == "emit":
                count, pos = args[0], args[1]
                self.log.append(("emit_pos", mm.r(pos, 12 * count) if pos else b""))
                a1, a2, a3, a8, a9 = args[2], args[3], args[4], args[9], args[10]
                self.log.append(("emit_nrm", mm.r(a2, a3 * count) if (a2 and a3) else b""))
                self.log.append(("emit_uv", mm.r(a8, a9 * count) if (a8 and a9) else b""))
            elif name == "elements":
                self.log.append(("elements_idx", mm.r(args[2], 2 * args[1]) if args[2] else b""))
            elif name == "bind_block":
                self.log.append(("bind_block_mem", tuple(mm.r32(args[0], 6)) if args[0] else ()))
            return argc, 0
        return fn

    def hook(self, va, argc, fn):
        """整函数替身：fn(machine, argbase) -> (argc, eax)。"""
        self.stub[va] = (argc, fn)
        self.m.add_func_hook(va, fn)

    def recorder(self, va, argc, ret=0, tag=None, read=None):
        """只记入参的替身：log 追加 (tag, ecx, edx, *栈参)；read(machine, args) -> 额外读数列表。"""
        m = self.m
        from unicorn import x86_const as xr

        def fn(mm, argbase):
            args = mm.r32(argbase, argc) if argc else []
            ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
            edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
            extra = read(mm, args) if read else []
            self.log.append((tag or ("fn_%08x" % va), ecx, edx) + tuple(args) + tuple(extra))
            return argc, ret
        self.stub[va] = (argc, fn)
        m.add_func_hook(va, fn)

    # ---------- 合成对象小工具 ----------
    def tex_value(self, k):
        """合成纹理值：FUN_6f197840(值)=[值+0xc]=纹理对象；FUN_6f704970 把对象指针写进绑定块 0x6fbedb08 的第 4 dword。
        值区 FAKE_TEX..+0x8000（每值 16B，k<0x800），对象区 FAKE_TEX+0x8000..（首 dword 为识别码）。"""
        v = FAKE_TEX + 16 * k
        obj = FAKE_TEX + 0x8000 + 16 * k
        if obj + 16 > FAKE_TEX + 0x10000:
            raise EmuError("合成纹理值区耗尽")
        self.m.w32(v, 0, 0, 0, obj)
        self.m.w32(obj, 0x51508000 + 16 * k, 0, 0, 0)
        return v

    def reset_log(self):
        self.log = []


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def pack_f32(vs):
    return struct.pack("<%df" % len(vs), *vs)
