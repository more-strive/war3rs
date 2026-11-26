#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44e-symexec.py v1 — SSE 标量直线码的符号执行器（E-0300 增补八）。

动机：矩阵/吸附原语的索引式若靠手抄 asm，一个下标抄错就会把「平移在旋转后是否保留」判反（本窗自查时实际发生过）。
本件让公式从指令流机械导出：按 capstone 细节逐指令模拟 GPR、栈、SSE 寄存器，把每个被写的输出槽记成一棵表达式树
（保留运算种类与结合次序），既可打印成人读公式，也可代入算术类做位级求值，与手写模型对拍。

支持：push/pop/mov/lea/xor(自异或)/sub|add esp,imm/and esp,imm/mov esp,ebp；movss/movsd/movaps/movups/movd/movq；
      mulss/addss/subss/divss；xorps/pxor；andpd/andps（绝对值掩码）；unpcklps；
      cvtss2sd/cvtsd2ss/cvtps2pd/cvtpd2ps/cvtdq2ps/cvttss2si；对 MSVCR120 `_libm_sse2_{sqrt,sin,cos}_precise`
      的调用（双精度）。「comiss → jcc → movaps」极小/极大惯用法记成 cmov 节点（保留比较方向与落选支）。
      其余指令按「不改变已建模状态」跳过并计入 skipped；其它 call 视作屏障（调用方保存寄存器与全部 xmm 置未知）。
      条件转移一律不跟（只走直线段）：带分支的函数须由调用方给出各支的地址段。x87 不建模。
栈模型：入口 esp 记作 4（8 字节对齐调用约定下 push ebp 后为 0，`and esp,~7` 不变）；栈地址是相对此基的整数。
只读；不启动任何进程。
"""
import math
import struct

from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_OP_REG

CALLER_SAVED = ("eax", "ecx", "edx")
LOAD16 = ("movaps", "movups", "movdqu", "movdqa")
BIN = {"mulss": "mul", "addss": "add", "subss": "sub", "divss": "div", "maxss": "max", "minss": "min"}
_TAKEN = {"ja": lambda a, b: a > b, "jnbe": lambda a, b: a > b, "jbe": lambda a, b: a <= b, "jna": lambda a, b: a <= b,
          "jae": lambda a, b: a >= b, "jnc": lambda a, b: a >= b, "jnb": lambda a, b: a >= b,
          "jb": lambda a, b: a < b, "jc": lambda a, b: a < b, "jnae": lambda a, b: a < b,
          "je": lambda a, b: a == b, "jz": lambda a, b: a == b, "jne": lambda a, b: a != b, "jnz": lambda a, b: a != b}
_UNORD_TAKEN = {"ja": False, "jnbe": False, "jbe": True, "jna": True, "jae": True, "jnc": True, "jnb": True,
                "jb": False, "jc": False, "jnae": False, "je": True, "jz": True, "jne": False, "jnz": False}


def f_of(b):
    return struct.unpack("<f", struct.pack("<I", b))[0]


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def unk4():
    return [("unk", "xmm")] * 4


class Sym:
    """直线段符号执行器。值：int（已知整数/栈地址）｜('ptr', 名, 字节偏移)｜表达式树 tuple。"""

    def __init__(self, img, ecx=None, edx=None, ptr_args=None, float_args=None, int_args=None):
        """ecx/edx：入口寄存器值（('ptr', 名, 0) 或 None）。ptr_args={栈参序号: 指针名}、float_args={序号: 变量名}、
        int_args={序号: 变量名或整数}（序号 0 = [ebp+8]）。"""
        self.img = img
        self.mem = {}
        self.symmem = {}
        self.stores = []
        self.gpr = {}
        self.xmm = {}
        self.sp = 4
        self.ebp = ("unk", "ebp")
        self.skipped = {}
        self.barriers = []
        self.cmp = None
        self.gpr["ecx"] = ecx or ("unk", "ecx")
        self.gpr["edx"] = edx or ("unk", "edx")
        for k, v in (ptr_args or {}).items():
            self.mem[8 + 4 * k] = ("ptr", v, 0)
        for k, v in (float_args or {}).items():
            self.mem[8 + 4 * k] = ("v", v)
        for k, v in (int_args or {}).items():
            self.mem[8 + 4 * k] = v if isinstance(v, int) else ("v", v)

    # ---- 寻址与读写 ----
    def _addr(self, g, op):
        m = op.mem
        if m.index:
            return None
        base = g.reg_name(m.base) if m.base else None
        if base in (None, "eip"):
            return ("abs", m.disp & 0xFFFFFFFF)
        val = self.sp if base == "esp" else (self.ebp if base == "ebp" else self.gpr.get(base))
        if isinstance(val, int):
            return ("stack", val + m.disp)
        if isinstance(val, tuple) and val[0] == "ptr":
            return ("ptr", val[1], val[2] + m.disp)
        return None

    def _load_dword(self, a):
        if a is None:
            return ("unk", "mem")
        if a[0] == "stack":
            if a[1] not in self.mem:
                self.mem[a[1]] = ("v", "stk[%+d]" % a[1])
            return self.mem[a[1]]
        if a[0] == "ptr":
            key = (a[1], a[2])
            if key not in self.symmem:
                self.symmem[key] = ("v", "%s[%d]" % (a[1], a[2] // 4) if a[2] % 4 == 0 else "%s+%#x" % (a[1], a[2]))
            return self.symmem[key]
        o = self.img.va2off(a[1])
        if o is None:
            return ("v", "[0x%08x]" % a[1])
        return struct.unpack_from("<I", self.img.data, o)[0]

    def _load_xmm(self, a, n):
        if a is None:
            return unk4()
        if a[0] == "abs":
            out = []
            for i in range(n // 4):
                va = a[1] + 4 * i
                o = self.img.va2off(va)
                out.append(("f", struct.unpack_from("<I", self.img.data, o)[0]) if o is not None else ("v", "[0x%08x]" % va))
            return out
        kind, p, base = (a[0], None, a[1]) if a[0] == "stack" else (a[0], a[1], a[2])
        return [self._load_dword(("stack", base + 4 * i)) if kind == "stack" else self._load_dword(("ptr", p, base + 4 * i))
                for i in range(n // 4)]

    def _store(self, a, off, val):
        if a is None:
            self.stores.append((("unk", "mem"), val))
        elif a[0] == "stack":
            self.mem[a[1] + off] = val
        elif a[0] == "ptr":
            key = (a[1], a[2] + off)
            self.symmem[key] = val
            self.stores.append((key, val))
        else:
            self.stores.append((("abs", a[1] + off), val))

    def _src(self, g, op):
        if op.type == X86_OP_REG:
            r = g.reg_name(op.reg)
            if r == "esp":
                return self.sp
            if r == "ebp":
                return self.ebp
            return self.gpr.get(r, ("unk", r))
        if op.type == X86_OP_IMM:
            return op.imm & 0xFFFFFFFF
        return self._load_dword(self._addr(g, op))

    def _lanes(self, r):
        if r not in self.xmm:
            self.xmm[r] = unk4()
        return self.xmm[r]

    def _ssl(self, g, op):
        """SSE 标量源操作数（寄存器 lane0 或内存 dword）→ 表达式。"""
        if op.type == X86_OP_REG:
            return self._lanes(g.reg_name(op.reg))[0]
        v = self._load_dword(self._addr(g, op))
        return ("f", v) if isinstance(v, int) else v

    # ---- 逐指令 ----
    def step(self, g):
        mn, ops = g.mnemonic, g.operands
        if self.cmp is not None:
            self.cmp["ttl"] -= 1
            if self.cmp["ttl"] <= 0:
                self.cmp = None
        if mn in ("nop", "int3", "ret", "cmp", "test", "comiss", "ucomiss", "leave", "endbr32") or mn[:1] == "j":
            if mn in ("comiss", "ucomiss") and ops[0].type == X86_OP_REG:
                self.cmp = {"d": g.reg_name(ops[0].reg), "s": g.reg_name(ops[1].reg) if ops[1].type == X86_OP_REG else None,
                            "jcc": None, "ttl": 3}
            elif mn[:1] == "j" and self.cmp is not None and self.cmp["jcc"] is None and mn in _TAKEN:
                self.cmp["jcc"] = mn
            return
        if mn == "push":
            self.sp -= 4
            self._store(("stack", self.sp), 0, self._src(g, ops[0]))
            return
        if mn == "pop":
            v = self._load_dword(("stack", self.sp))
            self.sp += 4
            r = g.reg_name(ops[0].reg)
            if r == "ebp":
                self.ebp = v
            else:
                self.gpr[r] = v
            return
        if mn == "mov":
            if ops[0].type == X86_OP_REG:
                r = g.reg_name(ops[0].reg)
                v = self._src(g, ops[1])
                if r == "esp":
                    if isinstance(v, int):
                        self.sp = v
                elif r == "ebp":
                    self.ebp = v
                else:
                    self.gpr[r] = v
            else:
                self._store(self._addr(g, ops[0]), 0, self._src(g, ops[1]))
            return
        if mn == "lea":
            a = self._addr(g, ops[1])
            r = g.reg_name(ops[0].reg)
            self.gpr[r] = (a[1] if a[0] == "stack" else ("ptr", a[1], a[2]) if a[0] == "ptr" else ("unk", "lea")) \
                if a else ("unk", "lea")
            return
        if mn in ("sub", "add") and ops[0].type == X86_OP_REG and ops[1].type == X86_OP_IMM \
                and g.reg_name(ops[0].reg) in ("esp", "ebp"):
            r = g.reg_name(ops[0].reg)
            cur = self.sp if r == "esp" else self.ebp
            if isinstance(cur, int):
                v = cur - ops[1].imm if mn == "sub" else cur + ops[1].imm
                if r == "esp":
                    self.sp = v
                else:
                    self.ebp = v
            return
        if mn == "and" and ops[0].type == X86_OP_REG and g.reg_name(ops[0].reg) == "esp" and ops[1].type == X86_OP_IMM:
            if isinstance(self.sp, int):
                self.sp = self.sp & (ops[1].imm & 0xFFFFFFFF)
            return
        if mn == "xor" and ops[0].type == X86_OP_REG and ops[1].type == X86_OP_REG and ops[0].reg == ops[1].reg:
            self.gpr[g.reg_name(ops[0].reg)] = 0
            return
        if mn in ("inc", "dec") and ops[0].type == X86_OP_REG:
            r = g.reg_name(ops[0].reg)
            v = self.gpr.get(r)
            self.gpr[r] = (v + 1 if mn == "inc" else v - 1) if isinstance(v, int) else ("unk", mn)
            return
        if mn == "call":
            t = self.img.call_target(g)
            if "sqrt_precise" in t or "sin_precise" in t or "cos_precise" in t:
                k = "sqrt" if "sqrt_precise" in t else ("sin" if "sin_precise" in t else "cos")
                self.xmm["xmm0"] = [(k, self._lanes("xmm0")[0])] + unk4()[:3]
            else:
                self.barriers.append((g.address, t))
                for r in CALLER_SAVED:
                    self.gpr[r] = ("unk", "call")
                for r in list(self.xmm):
                    self.xmm[r] = unk4()
            return
        # ---- SSE ----
        r0 = g.reg_name(ops[0].reg) if ops and ops[0].type == X86_OP_REG else None
        r1 = g.reg_name(ops[1].reg) if len(ops) > 1 and ops[1].type == X86_OP_REG else None
        if mn in LOAD16:
            if r0 and r1:
                new = list(self._lanes(r1))
                # 「comiss D,S → jcc → movaps X,Y」条件选择惯用法：X := Y 仅在 jcc 不跳时执行
                if self.cmp is not None and self.cmp["jcc"] and self.cmp["s"] in (r0, r1) \
                        and self.cmp["d"] in (r0, r1) and self.cmp["s"] != self.cmp["d"]:
                    c = self.cmp
                    d_expr, s_expr = self._lanes(c["d"])[0], self._lanes(c["s"])[0]
                    old_x, y = self._lanes(r0)[0], new[0]
                    if y is d_expr or y is s_expr:
                        node = ("cmov", c["jcc"], d_expr, s_expr, y, old_x)
                        new = [node] + new[1:]
                    self.cmp = None
                self.xmm[r0] = new
            elif r0:
                self.xmm[r0] = self._load_xmm(self._addr(g, ops[1]), 16)
            elif r1:
                a = self._addr(g, ops[0])
                for i, lane in enumerate(self._lanes(r1)):
                    self._store(a, 4 * i, lane)
            return
        if mn in ("movss", "movsd", "movq", "movd"):
            n = {"movss": 1, "movd": 1, "movsd": 2, "movq": 2}[mn]
            if r0 and r1:
                if mn == "movq":
                    self.xmm[r0] = list(self._lanes(r1))
                else:
                    lanes = list(self._lanes(r0))
                    for i in range(n):
                        lanes[i] = self._lanes(r1)[i]
                    self.xmm[r0] = lanes
            elif r0:
                src = ops[1]
                if src.type == X86_OP_REG:
                    v = self._src(g, src)
                    lanes = list(self._lanes(r0))
                    lanes[0] = ("i2f", ("v", "gpr")) if isinstance(v, tuple) and v[0] == "v" else ("i2f", v)
                    self.xmm[r0] = lanes
                else:
                    lanes = list(self._lanes(r0))
                    got = self._load_xmm(self._addr(g, src), 4 * n)
                    for i in range(n):
                        lanes[i] = ("f", got[i]) if isinstance(got[i], int) else got[i]
                    self.xmm[r0] = lanes
            else:
                a = self._addr(g, ops[0])
                if ops[0].type == X86_OP_REG:
                    self.gpr[g.reg_name(ops[0].reg)] = self._lanes(r1)[0]
                else:
                    for i, lane in enumerate(self._lanes(r1)[:n]):
                        self._store(a, 4 * i, lane)
            return
        if mn in BIN:
            lanes = list(self._lanes(r0))
            lanes[0] = (BIN[mn], lanes[0], self._ssl(g, ops[1]))
            self.xmm[r0] = lanes
            return
        if mn in ("xorps", "pxor") and r0 == r1:
            self.xmm[r0] = [("f", 0)] * 4
            return
        if mn in ("andpd", "andps"):
            if ops[1].type == X86_OP_REG:
                mask = [self._lanes(r1)[i] for i in range(4)]
            else:
                mask = self._load_xmm(self._addr(g, ops[1]), 16)
            lanes = list(self._lanes(r0))
            for i, mv in enumerate(mask):
                lanes[i] = ("abs", lanes[i]) if mv == ("f", 0x7FFFFFFF) else ("unk", "and")
            self.xmm[r0] = lanes
            return
        if mn == "unpcklps":
            d, s = self._lanes(r0), self._lanes(r1)
            self.xmm[r0] = [d[0], s[0], d[1], s[1]]
            return
        if mn in ("cvtss2sd", "cvtsd2ss"):
            lanes = list(self._lanes(r0))
            lanes[0] = ("f2d" if mn == "cvtss2sd" else "d2f", self._ssl(g, ops[1]))
            self.xmm[r0] = lanes
            return
        if mn == "cvtps2pd":
            s = self._ssl(g, ops[1]), (self._lanes(r1)[1] if r1 else self._load_xmm(self._addr(g, ops[1]), 8)[1])
            self.xmm[r0] = [("f2d", s[0]), ("f2d", s[1])] + unk4()[:2]
            return
        if mn == "cvtdq2ps":
            lanes = list(self._lanes(r0)) if r1 is None or r1 == r0 else list(self._lanes(r1))
            self.xmm[r0] = [("i2f", x) for x in lanes]
            return
        if mn == "cvttss2si" and ops[0].type == X86_OP_REG:
            self.gpr[g.reg_name(ops[0].reg)] = ("unk", "cvttss2si")
            return
        self.skipped[mn] = self.skipped.get(mn, 0) + 1

    def run(self, ins):
        for g in ins:
            self.step(g)
        return self

    # ---- 结果 ----
    def ptr_result(self, name):
        """指针 name 各字节偏移的终值（按写入序，后者覆盖前者）；经 GPR 立即数写的 dword 按位型转成 ('f', 位型)。"""
        res = {}
        for key, val in self.stores:
            if isinstance(key, tuple) and len(key) == 2 and key[0] == name:
                res[key[1]] = ("f", val & 0xFFFFFFFF) if isinstance(val, int) else val
        return res

    def inline(self, e, depth=0):
        """把结果里引用的栈槽符号（'stk[..]'）换成其定义式（递归）。"""
        if isinstance(e, int) or depth > 64:
            return e
        k = e[0]
        if k == "v" and e[1].startswith("stk["):
            addr = int(e[1][4:-1])
            d = self.mem.get(addr)
            if isinstance(d, tuple) and not (d[0] == "v" and d[1] == e[1]):
                return self.inline(d, depth + 1)
            return e
        if k in ("add", "mul", "sub", "div", "max", "min"):
            return (k, self.inline(e[1], depth + 1), self.inline(e[2], depth + 1))
        if k == "cmov":
            return tuple([k, e[1]] + [self.inline(x, depth + 1) for x in e[2:]])
        if k in ("abs", "f2d", "d2f", "sqrt", "sin", "cos", "i2f"):
            return (k, self.inline(e[1], depth + 1))
        return e


# ---------------- 表达式：打印 / 代入 / 位级求值 ----------------

def es(e):
    """表达式树 → 人读串（括号即结合次序）。"""
    if isinstance(e, int):
        return "%#x" % e
    k = e[0]
    if k == "f":
        return "f[%08x]" % e[1]
    if k == "v":
        return e[1]
    if k in ("add", "mul", "sub", "div"):
        return "(%s %s %s)" % (es(e[1]), {"add": "+", "mul": "*", "sub": "-", "div": "/"}[k], es(e[2]))
    if k == "max":
        return "maxss(%s, %s)" % (es(e[1]), es(e[2]))
    if k == "min":
        return "minss(%s, %s)" % (es(e[1]), es(e[2]))
    if k == "abs":
        return "|%s|" % es(e[1])
    if k == "f2d":
        return "D(%s)" % es(e[1])
    if k == "d2f":
        return "F(%s)" % es(e[1])
    if k == "sqrt":
        return "sqrt_d(%s)" % es(e[1])
    if k == "sin":
        return "sin_d(%s)" % es(e[1])
    if k == "cos":
        return "cos_d(%s)" % es(e[1])
    if k == "i2f":
        return "i2f(%s)" % es(e[1])
    if k == "cmov":
        return "cmov%s(%s, %s ; 不跳=%s, 跳=%s)" % (e[1], es(e[2]), es(e[3]), es(e[4]), es(e[5]))
    return "?%s" % (e,)


def subst(e, mapping):
    """把 ('v', 名) 节点换成 mapping[名] 的表达式树（递归到叶）。"""
    if isinstance(e, int):
        return e
    k = e[0]
    if k == "v":
        if e[1] not in mapping:
            return e
        m = mapping[e[1]]
        return e if m == e else subst(m, mapping)
    if k == "f":
        return e
    if k in ("add", "mul", "sub", "div", "max", "min"):
        return (k, subst(e[1], mapping), subst(e[2], mapping))
    if k == "cmov":
        return tuple([k, e[1]] + [subst(x, mapping) for x in e[2:]])
    if k in ("abs", "f2d", "d2f", "sqrt", "sin", "cos", "i2f"):
        return (k, subst(e[1], mapping))
    return e


def ev(e, M, D, env):
    """位级求值。M=单精度算术类（f32model.Py / Np），D=双精度算术（DPy / DNp），env=变量值。"""
    if isinstance(e, int):
        return f_of(e)
    k = e[0]
    if k == "f":
        return f_of(e[1])
    if k == "v":
        return env[e[1]]
    if k in ("add", "mul", "sub", "div"):
        return getattr(M, {"add": "add", "mul": "mul", "sub": "sub", "div": "div"}[k])(ev(e[1], M, D, env), ev(e[2], M, D, env))
    if k == "cmov":
        a, b = ev(e[2], M, D, env), ev(e[3], M, D, env)
        taken = _UNORD_TAKEN[e[1]] if (a != a or b != b) else _TAKEN[e[1]](a, b)
        return ev(e[5] if taken else e[4], M, D, env)
    if k == "max":
        a, b = ev(e[1], M, D, env), ev(e[2], M, D, env)
        return b if a != a else (a if a >= b else b)
    if k == "min":
        a, b = ev(e[1], M, D, env), ev(e[2], M, D, env)
        return b if a != a else (a if a <= b else b)
    if k == "abs":
        return abs(ev(e[1], M, D, env))
    if k == "f2d":
        return float(ev(e[1], M, D, env))
    if k == "d2f":
        return D.d2f(ev(e[1], M, D, env))
    if k == "sqrt":
        return D.sqrt(ev(e[1], M, D, env))
    if k == "sin":
        return D.sin(ev(e[1], M, D, env))
    if k == "cos":
        return D.cos(ev(e[1], M, D, env))
    if k == "i2f":
        return D.i2f(ev(e[1], M, D, env))
    raise ValueError("无法求值的节点 %r" % (e,))


class DPy:
    """双精度：Python（IEEE double，sqrt/sin/cos 正确舍入或 <1ulp）。"""
    name = "python-double"
    sqrt = staticmethod(math.sqrt)
    sin = staticmethod(math.sin)
    cos = staticmethod(math.cos)
    d2f = staticmethod(f32)
    i2f = staticmethod(f32)


class DNp:
    """双精度：numpy.float64（独立实现）。np = 已导入的 numpy 模块。"""
    name = "numpy-float64"

    def __init__(self, np):
        self.np = np

    def sqrt(self, x):
        return float(self.np.sqrt(self.np.float64(x)))

    def sin(self, x):
        return float(self.np.sin(self.np.float64(x)))

    def cos(self, x):
        return float(self.np.cos(self.np.float64(x)))

    def d2f(self, x):
        return float(self.np.float32(x))

    def i2f(self, x):
        return float(self.np.float32(x))


# ---------------- 公共子式命名（只为可读；数值求值仍用原式） ----------------

_CALLS = ("sqrt", "sin", "cos")
_KIDS = lambda e: tuple(e[2:]) if e[0] == "cmov" else (e[1], e[2]) if e[0] in ("add", "mul", "sub", "div", "max", "min") \
    else (e[1],) if e[0] in ("abs", "f2d", "d2f", "sqrt", "sin", "cos", "i2f") else tuple()


class Namer:
    """把一组输出式里反复出现的子式命名成 K1、K2…（含 CRT 调用且出现≥2 次，或不含调用但出现≥3 次且不是单个
    变量/常量）。定义按子式由小到大列出，定义内部已用更小的名字；输出式自顶向下匹配最大的已命名子式。"""

    def __init__(self, exprs):
        self.count, self.order, self.has_call = {}, [], {}
        for e in exprs:
            self._walk(e)
        cands = [n for n, c in self.count.items()
                 if (c >= 2 and self.has_call[n]) or (c >= 4 and self._size(n) >= 3)]
        cands.sort(key=lambda n: (self._size(n), self.order.index(n)))
        self.names = {n: "K%d" % (i + 1) for i, n in enumerate(cands)}

    def _walk(self, e):
        if not isinstance(e, tuple) or e[0] in ("v", "f", "unk"):
            return
        kids = _KIDS(e)
        for k in kids:
            self._walk(k)
        hc = e[0] in _CALLS or any(self.has_call.get(k, False) for k in kids if isinstance(k, tuple))
        self.has_call[e] = hc
        if e not in self.count:
            self.order.append(e)
        self.count[e] = self.count.get(e, 0) + 1

    def _size(self, e):
        return 2 + sum(self._size(k) for k in _KIDS(e) if isinstance(k, tuple)) if isinstance(e, tuple) else 1

    def rebuild(self, e):
        """输出式：命中的子式换成名字变量。"""
        if not isinstance(e, tuple) or e[0] in ("v", "f", "unk"):
            return e
        if e in self.names:
            return ("v", self.names[e])
        return self._with_kids(e, self.rebuild)

    @staticmethod
    def _with_kids(e, fn):
        """保留节点头（cmov 的头是两元：类名＋jcc 后缀），孩子逐个过 fn。"""
        return tuple(list(e[:2 if e[0] == "cmov" else 1]) + [fn(k) if isinstance(k, tuple) else k for k in _KIDS(e)])

    def definitions(self):
        """(名字, 定义式)：按编号升序；定义式只展开其孩子（内部已用更小的名字）。"""
        by_no = sorted(self.names, key=lambda n: int(self.names[n][1:]))
        return [(self.names[n], self._with_kids(n, self.rebuild)) for n in by_no]

    def lines(self, exprs, es):
        """(定义行列表, 命名后的输出式列表)。"""
        defs = ["%s = %s" % (nm, es(d)) for nm, d in self.definitions()]
        return defs, [es(self.rebuild(e)) for e in exprs]
