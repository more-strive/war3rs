# uc_emu32.py -- x86-32 模拟台（unicorn）：把盘面 Game.dll 按首选基址映射进 unicorn，配合成栈／合成堆、
#   导入拦截与引擎分配器替身，用于「执行真实字节」对拍手写模型（E-0302/E-0303 第 56 轮续作，2026-11-27 菜单像素面取证窗 T3）。
#   动机：取证窗里「读 asm → 手写成公式」的结论须让机器从同一段指令流重新导出并对拍（项目通用纪律 2026-11-27）。
#   只读盘面文件；不启动任何进程、不触碰运行期；指令语义由 unicorn（QEMU）提供，不含本件自写的指令解释。
# 依赖：unicorn（pip install unicorn==2.1.4；本机装在 <仓库>/.local/pylib，import 失败时自动加该路径）。
# 用法：python -I uc_emu32.py <Game.dll> --selftest      # 模拟台标定自检（独立实现对拍简单函数）
#       模块：from uc_emu32 import Machine；m = Machine(dll)；m.call(entry, args=(), ecx=.., edx=..)
# 约定：__thiscall/__fastcall 由调用方给 ecx/edx；栈参按 C 顺序（args[0] 为最左实参）压栈；被调方自清栈（ret n）。
#   合成地址：栈 0x00100000..0x00200000；堆 0x10000000 起（bump 分配，alloc() 归零）；导入桩 0x20000000 起；
#   返回哨兵 0x30000000（不映射）；未初始化通用寄存器置毒值 0x7DE00000+k·0x1000（不映射，误读即报错）。
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")


def _import_unicorn():
    try:
        import unicorn  # noqa: F401
    except ModuleNotFoundError:
        here = os.path.dirname(os.path.abspath(__file__))
        sys.path.insert(0, os.path.normpath(os.path.join(here, "..", "..", ".local", "pylib")))
        import unicorn  # noqa: F401
    import unicorn
    return unicorn


unicorn = _import_unicorn()
from unicorn import x86_const as xr  # noqa: E402

STACK_BASE, STACK_SIZE = 0x00100000, 0x00100000
STACK_TOP = STACK_BASE + STACK_SIZE
HEAP_BASE, HEAP_SIZE = 0x10000000, 0x04000000
IMP_BASE, IMP_SIZE = 0x20000000, 0x00010000
MAGIC = 0x30000000
POISON = 0x7DE00000
PAGE = 0x1000


class EmuError(Exception):
    pass


def _align(n, a=PAGE):
    return (n + a - 1) // a * a


class Machine:
    """x86-32 模拟台。Game.dll 各节按首选基址映射（不做重定位——文件镜像即首选布局）。"""

    def __init__(self, path):
        self.path = path
        self.data = open(path, "rb").read()
        d = self.data
        e = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, e + 6)[0]
        optsz = struct.unpack_from("<H", d, e + 20)[0]
        opt = e + 24
        self.base = struct.unpack_from("<I", d, opt + 28)[0]
        self.size_of_image = struct.unpack_from("<I", d, opt + 56)[0]
        self.entry = struct.unpack_from("<I", d, opt + 16)[0]
        dd = opt + 96  # 数据目录（PE32）
        self.imports_rva = struct.unpack_from("<I", d, dd + 8)[0]
        self.delay_rva = struct.unpack_from("<I", d, dd + 13 * 8)[0]
        tbl = opt + optsz
        self.secs = []
        for i in range(nsec):
            s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
            name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((name, va, vsize, raw, rsize))
        self.mu = unicorn.Uc(unicorn.UC_ARCH_X86, unicorn.UC_MODE_32)
        mu = self.mu
        img = _align(self.size_of_image)
        mu.mem_map(self.base, img)
        # 头 + 各节原始字节
        mu.mem_write(self.base, d[:self.secs[0][3]] if self.secs else b"")
        for name, va, vsize, raw, rsize in self.secs:
            if rsize:
                mu.mem_write(self.base + va, d[raw:raw + rsize])
        mu.mem_map(STACK_BASE, STACK_SIZE)
        mu.mem_map(HEAP_BASE, HEAP_SIZE)
        mu.mem_map(IMP_BASE, IMP_SIZE)
        mu.mem_write(IMP_BASE, b"\xc3" * IMP_SIZE)
        self.heap_ptr = HEAP_BASE
        self.imports = []            # [(dll, name, iat_va)]
        self.imp_names = []          # 按桩序：key
        self.import_impls = {}       # key -> fn(machine, argbase) -> (argc, eax)
        self.import_log = []
        self._install_imports()
        mu.hook_add(unicorn.UC_HOOK_CODE, self._import_cb, begin=IMP_BASE, end=IMP_BASE + IMP_SIZE - 1)
        self.func_hooks = {}         # 地址 -> fn(machine, argbase) -> (argc, eax)
        self.func_hook_handles = []
        self.site_hooks = {}         # 地址 -> fn(machine)（指令前拦截，自改 EIP）
        self.calls = 0

    # ---------- 导入 ----------
    def _cstr(self, rva):
        for name, va, vsize, raw, rsize in self.secs:
            if va <= rva < va + max(vsize, rsize):
                off = raw + (rva - va)
                break
        else:
            return "?"
        return self.data[off:off + 96].split(b"\0", 1)[0].decode("ascii", "replace")

    def _install_imports(self):
        mu = self.mu
        idx = 0
        # 描述符与 thunk 都按 RVA 经已映射内存读（节表已映射，虚长部分读 0）
        def words(rva, n):
            return list(struct.unpack("<%dI" % n, mu.mem_read(self.base + rva, 4 * n)))

        def stub():
            nonlocal idx
            addr = IMP_BASE + idx * 16
            self.imp_names.append(None)
            idx += 1
            return addr

        def thunks(dll, t, ft, step=4):
            j = 0
            while True:
                v = words(t + step * j, 1)[0]
                if v == 0:
                    break
                if v & 0x80000000:
                    key = (dll, "#%d" % (v & 0xFFFF))
                else:
                    key = (dll, self._cstr(v + 2))
                slot = ft + 4 * j
                addr = stub()
                self.imp_names[(addr - IMP_BASE) // 16] = key
                mu.mem_write(self.base + slot, struct.pack("<I", addr))
                self.imports.append((dll, key[1], self.base + slot, addr))
                j += 1

        if self.imports_rva:
            p = self.imports_rva
            while True:
                oft, ts, fc, name_rva, ft = words(p, 5)
                if not (oft or name_rva or ft):
                    break
                dll = self._cstr(name_rva)
                thunks(dll, oft or ft, ft)
                p += 20
        if self.delay_rva:
            p = self.delay_rva
            while True:
                attrs, dll_rva, hmod, int_rva, iat_rva = words(p, 5)
                if not (attrs or dll_rva or int_rva or iat_rva):
                    break
                dll = self._cstr(dll_rva & 0x7FFFFFFF) if attrs & 1 else "?"
                thunks(dll, int_rva, iat_rva, step=8 if not (attrs & 1) else 4)
                p += 32

    def set_import(self, key, fn):
        self.import_impls[key] = fn

    def _import_cb(self, mu, address, size, ud):
        idx = (address - IMP_BASE) // 16
        key = self.imp_names[idx]
        esp = mu.reg_read(xr.UC_X86_REG_ESP)
        ret = self.r32(esp)
        fn = self.import_impls.get(key)
        if fn is None:
            # 钩子里不直接抛：记下并停机，由 call() 统一抛出（免得被模拟器吞掉）
            self.pending_error = EmuError("未建模导入 %s!%s（桩 0x%08x，返回地址 0x%08x）" % (key[0], key[1], address, ret))
            mu.emu_stop()
            return
        try:
            res = fn(self, esp + 4)
        except EmuError as ex:
            self.pending_error = ex
            mu.emu_stop()
            return
        argc, eax = res[0], res[1]
        self.import_log.append((key, argc, eax))
        mu.reg_write(xr.UC_X86_REG_EAX, eax & 0xFFFFFFFF)
        if len(res) > 2 and res[2] is not None:
            # CRT `_libm_sse2_*`：双精度结果经 xmm0 低 64 位返回
            mu.reg_write(xr.UC_X86_REG_XMM0, struct.unpack("<Q", struct.pack("<d", res[2]))[0])
        mu.reg_write(xr.UC_X86_REG_ESP, esp + 4 + 4 * argc)
        mu.reg_write(xr.UC_X86_REG_EIP, ret)

    # ---------- x87 / SSE 寄存器小工具 ----------
    def xmm_f64(self, i):
        v = self.mu.reg_read(getattr(xr, "UC_X86_REG_XMM%d" % i))
        return struct.unpack("<d", struct.pack("<Q", v & 0xFFFFFFFFFFFFFFFF))[0]

    def xmm_f32(self, i):
        v = self.mu.reg_read(getattr(xr, "UC_X86_REG_XMM%d" % i))
        return struct.unpack("<f", struct.pack("<I", v & 0xFFFFFFFF))[0]

    def install_msvcr_math(self, dll="MSVCR120.dll"):
        """CRT `_libm_sse2_{acos,asin,atan,cos,exp,log10,pow,sin,sqrt,tan}_precise`：实参与结果走 xmm0（pow 另取 xmm1），
        cdecl（调用方清栈，argc=0）。用 Python 双精度 math（与 MSVCR120 实现在末位可能有 1ulp 级差，对拍带容差）。"""
        import math

        def one(name, f):
            def impl(m, argbase):
                return 0, 0, f(m.xmm_f64(0))
            self.set_import((dll, "_libm_sse2_%s_precise" % name), impl)

        one("acos", math.acos)
        one("asin", math.asin)
        one("atan", math.atan)
        one("cos", math.cos)
        one("exp", math.exp)
        one("log10", math.log10)
        one("sin", math.sin)
        one("sqrt", math.sqrt)
        one("tan", math.tan)
        self.set_import((dll, "_libm_sse2_pow_precise"), lambda m, ab: (0, 0, m.xmm_f64(0) ** m.xmm_f64(1)))

    def add_site_hook(self, addr, fn):
        """地址处指令执行前的拦截：fn(machine) 自行读写内存并改写 EIP（跳过被替换的指令段）。"""
        self.site_hooks[addr] = fn
        self.mu.hook_add(unicorn.UC_HOOK_CODE, self._site_cb, begin=addr, end=addr)

    def _site_cb(self, mu, address, size, ud):
        fn = self.site_hooks[address]
        try:
            fn(self)
        except EmuError as ex:
            self.pending_error = ex
            mu.emu_stop()

    def add_func_hook(self, addr, fn):
        if addr in self.func_hooks:
            return
        self.func_hooks[addr] = fn
        self.func_hook_handles.append(
            self.mu.hook_add(unicorn.UC_HOOK_CODE, self._func_cb, begin=addr, end=addr))

    def _func_cb(self, mu, address, size, ud):
        fn = self.func_hooks[address]
        esp = mu.reg_read(xr.UC_X86_REG_ESP)
        ret = self.r32(esp)
        try:
            argc, eax = fn(self, esp + 4)
        except EmuError as ex:
            self.pending_error = ex
            mu.emu_stop()
            return
        mu.reg_write(xr.UC_X86_REG_EAX, eax & 0xFFFFFFFF)
        mu.reg_write(xr.UC_X86_REG_ESP, esp + 4 + 4 * argc)
        mu.reg_write(xr.UC_X86_REG_EIP, ret)

    # ---------- 合成内存 ----------
    def alloc(self, size, align=16):
        p = (self.heap_ptr + align - 1) // align * align
        self.heap_ptr = p + max(size, 1)
        if self.heap_ptr > HEAP_BASE + HEAP_SIZE:
            raise EmuError("合成堆耗尽")
        self.mu.mem_write(p, b"\0" * max(size, 1))
        return p

    def w(self, addr, blob):
        self.mu.mem_write(addr, blob)

    def w32(self, addr, *vals):
        self.mu.mem_write(addr, struct.pack("<%dI" % len(vals), *[v & 0xFFFFFFFF for v in vals]))

    def wf(self, addr, *vals):
        self.mu.mem_write(addr, struct.pack("<%df" % len(vals), *vals))

    def r(self, addr, n):
        return bytes(self.mu.mem_read(addr, n))

    def r32(self, addr, n=None):
        """n 省略→标量；给 n（即使为 1）→列表。"""
        if n is None:
            return struct.unpack("<I", self.r(addr, 4))[0]
        return list(struct.unpack("<%dI" % n, self.r(addr, 4 * n)))

    def rf(self, addr, n=None):
        if n is None:
            return struct.unpack("<f", self.r(addr, 4))[0]
        return list(struct.unpack("<%df" % n, self.r(addr, 4 * n)))

    # ---------- 调用 ----------
    def call(self, entry, args=(), ecx=None, edx=None, max_insns=2000000, poison=True):
        """调用映像内函数，返回 (eax, esp_after)。栈每次复位；合成堆内容保留（调用间可复用对象）。"""
        mu = self.mu
        self.calls += 1
        esp = STACK_TOP - 0x100
        for v in reversed(args):
            esp -= 4
            mu.mem_write(esp, struct.pack("<I", v & 0xFFFFFFFF))
        esp -= 4
        mu.mem_write(esp, struct.pack("<I", MAGIC))
        regs = [xr.UC_X86_REG_EAX, xr.UC_X86_REG_EBX, xr.UC_X86_REG_ECX, xr.UC_X86_REG_EDX,
                xr.UC_X86_REG_ESI, xr.UC_X86_REG_EDI]
        for k, r in enumerate(regs):
            if r == xr.UC_X86_REG_ECX and ecx is not None:
                mu.reg_write(r, ecx & 0xFFFFFFFF)
            elif r == xr.UC_X86_REG_EDX and edx is not None:
                mu.reg_write(r, edx & 0xFFFFFFFF)
            else:
                mu.reg_write(r, POISON + k * 0x1000 if poison else 0)
        mu.reg_write(xr.UC_X86_REG_EBP, POISON + 0x7000 if poison else 0)
        mu.reg_write(xr.UC_X86_REG_ESP, esp)
        for i in range(8):
            mu.reg_write(getattr(xr, "UC_X86_REG_XMM%d" % i), 0)
        mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
        self.pending_error = None
        try:
            mu.emu_start(entry, MAGIC, 0, max_insns)
        except unicorn.UcError as ex:
            eip = mu.reg_read(xr.UC_X86_REG_EIP)
            raise EmuError("模拟异常 %s @0x%08x（入口 0x%08x；eax=0x%08x ecx=0x%08x edx=0x%08x）" % (
                ex, eip, entry, mu.reg_read(xr.UC_X86_REG_EAX), mu.reg_read(xr.UC_X86_REG_ECX),
                mu.reg_read(xr.UC_X86_REG_EDX))) from None
        eip = mu.reg_read(xr.UC_X86_REG_EIP)
        if self.pending_error is not None:
            raise self.pending_error
        if eip != MAGIC:
            raise EmuError("未达返回哨兵（指令预算耗尽或停机；入口 0x%08x，eip=0x%08x）" % (entry, eip))
        return mu.reg_read(xr.UC_X86_REG_EAX), mu.reg_read(xr.UC_X86_REG_ESP)

    # ---------- 引擎分配器替身（Storm 导入；调用点未见栈清理 ⇒ 被调方自清 4 实参） ----------
    def install_engine_alloc(self, alloc_key, free_key):
        def alloc(m, argbase):
            size = m.r32(argbase)
            return 4, m.alloc(size)
        self.set_import(alloc_key, alloc)
        self.set_import(free_key, lambda m, argbase: (4, 0))


def selftest(dll):
    """模拟台标定：用与采样核无关的简单函数，以独立实现对拍调用约定／映射／整数／浮点／x87 通路。
    dll 可为盘面路径或已建好的 Machine。返回 True=全过。"""
    import random
    m = dll if isinstance(dll, Machine) else Machine(dll)
    ok = [0, 0]
    out = []

    def A(cond, msg):
        ok[0 if cond else 1] += 1
        out.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    out.append("# uc_emu32 标定自检：%s" % dll)
    out.append("  ImageBase=0x%08x SizeOfImage=0x%x 导入项=%d" % (m.base, m.size_of_image, len(m.imports)))
    rnd = random.Random(0x56)
    # T1 跨度体 FUN_6f78a1b0(&ka,&kb,len)：t(b)-t(a)，负则 +len
    buf = m.alloc(16)
    bad = 0
    for _ in range(2000):
        ta, tb, ln = rnd.randint(-5000, 20000), rnd.randint(-5000, 20000), rnd.randint(1, 100000)
        m.w32(buf, ta & 0xFFFFFFFF, tb & 0xFFFFFFFF)
        eax, esp = m.call(0x6F78A1B0, args=(buf, buf + 4, ln), ecx=POISON)
        want = tb - ta
        if want < 0:
            want += ln
        if eax != want & 0xFFFFFFFF or esp != STACK_TOP - 0x100:
            bad += 1
    A(bad == 0, "T1 FUN_6f78a1b0 跨度体 2000 点对拍（thiscall＋3 栈参自清）不符=%d" % bad)
    # T2 键游标 FUN_6f789940/940 同体：keys+stride*i；FUN_6f789e30：p+stride*n
    trk = m.alloc(32)
    m.w32(trk, 0x11223344, 7, 0x28)
    eax, _ = m.call(0x6F789940, args=(5,), ecx=trk)
    A(eax == 0x11223344 + 0x28 * 5, "T2 FUN_6f789940 键地址=基+步长×下标")
    eax, _ = m.call(0x6F789E30, args=(0x11110000,), ecx=trk)
    A(eax == 0x11110000 + 0x28, "T2 FUN_6f789e30 指针推进=栈上指针+轨步长（+8）")
    eax, _ = m.call(0x6F789E40, args=(), ecx=trk)
    A(eax == 0x11223344, "T2 FUN_6f789e40 取键基")
    # T3 全局钟 FUN_6f77b8a0(node, delta；EDX=数据段)：unsigned (time+delta) mod dur；dur==0 → 写 0
    node = m.alloc(0x80)
    data_ = m.alloc(0x40)
    tg = m.alloc(64)
    dur = m.alloc(64)
    m.w32(node + 0x5C, tg)
    m.w32(data_ + 0x20, dur)
    bad = 0
    for _ in range(300):
        n = rnd.randint(1, 4)
        ts = [rnd.randint(0, 10 ** 6) for _ in range(n)]
        ds = [rnd.choice([0, rnd.randint(1, 10 ** 6)]) for _ in range(n)]
        m.w32(tg, *ts)
        m.w32(dur, *ds)
        m.w32(node + 0x60, n)
        delta = rnd.randint(0, 10 ** 6)
        m.call(0x6F77B8A0, args=(delta,), ecx=node, edx=data_)
        got = m.r32(tg, n)
        want = [((t + delta) & 0xFFFFFFFF) % d if d else 0 for t, d in zip(ts, ds)]
        if got != want:
            bad += 1
    A(bad == 0, "T3 FUN_6f77b8a0 全局钟 300 点对拍不符=%d" % bad)
    # T4 四元数施加 FUN_6f1aac70(this=单位阵, q=恒等 (0,0,0,1))：this×R = 单位阵（12 浮点）
    mat = m.alloc(64)
    m.wf(mat, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 3, 5, 7, 1)
    q = m.alloc(16)
    m.wf(q, 0, 0, 0, 1)
    m.call(0x6F1AAC70, args=(q,), ecx=mat)
    got = m.rf(mat, 16)
    A(got == [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 3.0, 5.0, 7.0, 1.0],
      "T4 FUN_6f1aac70 恒等四元数×单位阵（含平移保留）：SSE／movdqu／call 通路")
    # T5 导入拦截：引擎分配器（Storm 导入）替身——分配 2 实参×… 经 FUN_6f78a000 分配体走一遍
    names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}

    def thunk_slot(va):
        """导入转跳 `jmp dword ptr [slot]`（ff 25 disp32）→ slot 地址。"""
        if m.r(va, 2) != b"\xff\x25":
            raise EmuError("0x%08x 不是导入转跳" % va)
        return m.r32(va + 2)

    alloc_key = names.get(thunk_slot(0x6F120628))
    free_key = names.get(thunk_slot(0x6F1205CE))
    out.append("  转跳 0x6f120628→[0x%08x]=%s；0x6f1205ce→[0x%08x]=%s" % (
        thunk_slot(0x6F120628), alloc_key, thunk_slot(0x6F1205CE), free_key))
    if alloc_key and free_key:
        m.install_engine_alloc(alloc_key, free_key)
        vec = m.alloc(8)
        m.w32(vec, 0xDEADBEEF, 0xDEADBEEF)
        m.call(0x6F78A000, args=(3,), ecx=vec)
        ptr, cnt = m.r32(vec, 2)
        A(cnt == 3 and HEAP_BASE <= ptr < m.heap_ptr and m.r(ptr, 24) == b"\0" * 24,
          "T5 FUN_6f78a000（3 条）经导入替身分配：[0]=零化数组指针、[4]=3")
        m.call(0x6F1205CE, args=(ptr, 0x6F9565DC, 0xFFFFFFFF, 0))
        A(m.import_log and all(k in (alloc_key, free_key) for k, _, _ in m.import_log), "T5 导入日志仅含分配/释放两项")
    else:
        A(False, "T5 导入表缺分配器转跳槽")
    # T6 x87 通路：Hermite 基表系数 FUN_6f7897f0 于 u=0/1 取端点（φ0(0)=1、φ3(1)=1）
    f32 = lambda x: struct.unpack("<I", struct.pack("<f", x))[0]
    for u, want0, want3 in ((0.0, 1.0, 0.0), (1.0, 0.0, 1.0)):
        # 标量 Hermite 体 FUN_6f7891d0(ecx=&a.value, edx=&a.outTan；栈参=&b.inTan, &b.value, u(float 位型), out；ret 0x10)
        a = m.alloc(16)
        m.wf(a, 2.0, 7.0)
        m.wf(a + 8, -3.0, 5.0)  # b.inTan, b.value
        res = m.alloc(4)
        m.wf(res, 123.0)
        m.call(0x6F7891D0, args=(a + 8, a + 12, f32(u), res), ecx=a, edx=a + 4)
        got = m.rf(res)
        want = 2.0 * want0 + 7.0 * 0.0 + (-3.0) * 0.0 + 5.0 * want3
        A(abs(got - want) < 1e-6, "T6 FUN_6f7891d0 标量 Hermite u=%.0f → %.6f（x87 基表通路；端点值=%.1f）" % (u, got, want))
    text = "\n".join(out) + "\n"
    print(text, end="")
    print("-- 自检 %d/%d PASS" % (ok[0], ok[0] + ok[1]))
    return ok[1] == 0


if __name__ == "__main__":
    if len(sys.argv) >= 3 and sys.argv[2] == "--selftest":
        sys.exit(0 if selftest(sys.argv[1]) else 1)
    print(__doc__)
