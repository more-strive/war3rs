# -*- coding: utf-8 -*-
"""
probe_e0211_boolexpr_emu.py — E-0211 增补（boolexpr 求值体）uc_emu32 真字节验收向量（BOOLEXPR-EV，2026-12-04）
对局线：让 unicorn 执行盘面 Game.dll 的真实指令流，对拍「由反汇编读出后独立写成」的 Python 模型（Q6）。
只读盘面文件；不启动、不 attach War3.exe；零 REA job。指令语义由 unicorn 提供，模型侧不含任何执行台状态。
  E0  模拟台标定（uc_emu32.selftest，只取结论行）
  E1  And／Or／Not × {空, 叶0, 叶1} 全组合：EAX 与调用序对拍；叶返回 7／0xFFFFFFFF 的真值归一
  E2  两层嵌套五式 × 全部叶赋值
  E3  基类求值体（CBooleanExpr／CBooleanBinaryOp）→ 1，且经虚调用生效
  E4  折算环 FUN_6f278bb0：kind 0–7 × 九种条件表；跨条件全量求值（无短路）与求值序；未挂接 kind 单元＝读址 0x78
  E4b TriggerAddCondition 体 FUN_6f278820 真字节建链三次，再由折算环验证「先加先评」
  E5  聚合器 FUN_6f279170：kind 0–7 × first × last × raw 全组合（EAX 与 [this+0x74] 写回）
  E6  CFilterFunc::eval 0x6f1e04c0 门序、VM 返回值透传、FUN_6f1da9a0 实参转发
  E7  组枚举逐单位回调 FUN_6f2162f0：上限／单位／属主／类型门与槽事件序
  E8  setter FUN_6f1e7590：is-a 'bExp' 门、引用计数换手、旧子式归零即调其 vt 槽0
  E9  TriggerEvaluate 体 FUN_6f2798b0／TriggerExecute 体 FUN_6f279d30／fire FUN_6f27c020
  E10 P④ 写方：挂接体 FUN_6f038110→CTriggerWar3 槽9 FUN_6f278b10→IntMini 槽3 FUN_6f043d80（kind 单元句柄/标签自域对象表抄入），再经真折算环／fire 读 kind
对象内存按静态布局自建（各字段来源见 Rig 各构造方法的注释；全部出自 e0211-boolexpr-static.txt 与 E-0269 §2–§5）。
用法：
  python -I evidence/parsers/probe_e0211_boolexpr_emu.py            # 输出到 stdout
  python -I evidence/parsers/probe_e0211_boolexpr_emu.py --write    # 自检全过才写摘要，有败即拒写
  python -I evidence/parsers/probe_e0211_boolexpr_emu.py --check    # 与在档摘要逐字节对拍
"""
import argparse
import contextlib
import hashlib
import io
import itertools
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import uc_emu32 as UC  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0211-boolexpr-emu.txt")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

TAG_AGL, TAG_AGA, TAG_BEXP = 0x2B61676C, 0x2B616761, 0x62457870        # '+agl' '+aga' 'bExp'
TAG_TCND = 0x74636E64                                                   # 'tcnd'
# is-a 静态父 tag 树（来源：六注册 thunk 的父 tag 常量，static §2）
PARENT = {0x2B666C74: TAG_BEXP, 0x624E6F74: TAG_BEXP, 0x62626F70: TAG_BEXP,   # '+flt' 'bNot' 'bbop'
          0x62416E64: 0x62626F70, 0x2B624F72: 0x62626F70, TAG_BEXP: 0x2B773361}  # 'bAnd' '+bOr' → 'bbop'；'bExp' → '+w3a'

VT_AND, VT_OR, VT_NOT = 0x6F966E44, 0x6F966ED4, 0x6F966F64
VT_FILTER, VT_EXPR, VT_BOP, VT_TCND = 0x6F966D08, 0x6F966BEC, 0x6F966DB4, 0x6F9752A0
VT_INT = 0x6F96FD88                     # 整数对象 IntMini vt（E-0269 §3）
EVAL = {"And": 0x6F1E0420, "Or": 0x6F1E0490, "Not": 0x6F1E0470, "base": 0x6F1E0460, "bop": 0x6F1E0450,
        "filter": 0x6F1E04C0}
FOLD, AGG = 0x6F278BB0, 0x6F279170
TRIG_EVAL, TRIG_EXEC, TRIG_FIRE, TRIG_RUN = 0x6F2798B0, 0x6F279D30, 0x6F27C020, 0x6F279D80
HANDLE_RESOLVE, IS_A = 0x6F037350, 0x6F02FBF0
CALL_CODE, VM_CALL, VM_HOST_CELL, FREE_STR = 0x6F1DA9A0, 0x6F1BFAC0, 0x6FBE4238, 0x6F7E3900
VM_PUSH, VM_POP, VM_GET = 0x6F26B980, 0x6F26B710, 0x6F1C3200
GROUP_CB, GROUP_ADD, UNIT_REF = 0x6F2162F0, 0x6F209EF0, 0x6F1B9690
SETTER = 0x6F1E7590
ADDCOND, TYPE_NODE, CTX_BUILD, LEND = 0x6F278820, 0x6F0219F0, 0x6F038B20, 0x6F1012B0
HANDLE_TBL_CELL, ENGINE_ALLOC, ENGINE_FREE = 0x6FBE40A8, 0x6F120628, 0x6F1205CE
VT_TRIG, ATTACH = 0x6F975340, 0x6F038110                # CTriggerWar3 vt；CAgent 挂接体 FUN_6f038110(实例, 上下文)
STUB_PAGE, LEAF_STUB, DTOR_STUB, TYPE_STUB = 0x05000000, 0x05000000, 0x05000010, 0x05000020

BUF = io.StringIO()
STATE = {"pass": 0, "fail": 0}


def p(s=""):
    BUF.write(s + "\n")


def chk(tag, cond, msg):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s %s" % ("PASS" if cond else "FAIL", tag, msg))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def u32(v):
    return v & 0xFFFFFFFF


def model(expr, vals):
    """独立模型：返回 (值, 叶调用序)。expr：None｜('leaf',名)｜('base',)｜('And',a,b)｜('Or',a,b)｜('Not',a)。"""
    tr = []

    def ev(e):
        if e is None:
            return 0
        k = e[0]
        if k == "leaf":
            tr.append(e[1])
            return vals[e[1]]
        if k == "base":
            return 1
        if k == "And":                      # 左空→0；左假→0（右不调）；右空→0；右假→0；否则 1
            if not ev(e[1]):
                return 0
            return 1 if ev(e[2]) else 0
        if k == "Or":                       # 左空→看右；左真→1（右不调）；右空→0；右真→1 否则 0
            if e[1] is not None and ev(e[1]):
                return 1
            return 1 if (e[2] is not None and ev(e[2])) else 0
        if k == "Not":                      # 子空→0；子真→0；子假→1
            if e[1] is None:
                return 0
            return 0 if ev(e[1]) else 1
        raise ValueError(k)

    return ev(expr), tr


def model_fold(kind, conds, vals):
    """折算环模型：andMode=kind∈{2,6}；逐条件求值（空包装/空子式计 0）全量无短路；andMode 取全真否则取有真。"""
    tr, ok = [], kind in (2, 6)
    acc = ok
    for c in conds:
        v = 0
        if c is not None and c != "nullexpr":      # 无包装／包装 +0x24 为空 → 计 0 且不调
            v, t = model(c, vals)
            tr += t
        acc = (acc and bool(v)) if ok else (acc or bool(v))
    return int(acc), tr


def model_agg(kind, first, last, raw):
    """聚合器模型：返回 (EAX, 新 last)。first=([this+0x58]==1)；changed=(last!=raw)。"""
    changed = int(last != raw)
    if kind in (0, 2):
        ret = raw
    elif kind == 1:
        ret = int(raw == 0)
    elif kind == 3:
        ret = int((not first) and changed)
    elif kind in (4, 6):
        ret = int(bool(raw) and (first or last == 0))
    elif kind == 5:
        ret = int((not raw) and (first or last != 0))
    else:
        ret = 0
    return ret, raw
class Rig:
    """真字节执行台。为真者：六类 vt 与求值体、折算环、聚合器、句柄解析 FUN_6f037350、CAgentPtr 取整 FUN_6f039860、
    vm 惰建取 vm FUN_6f1c3200、调码体 FUN_6f1da9a0、建链体 FUN_6f278820、set/get 体与枚举回调本体。
    替身仅限外部世界：叶求值（VM 调码的结果）、VM 槽栈压/弹、VM 调码 FUN_6f1bfac0、is-a 父 tag 树、借出链三环、
    组入组、单位引用派生、动作环、串释放。"""

    def __init__(self, m):
        self.m = m
        self.vals, self.leaf_of, self.leaf_addr = {}, {}, {}
        self.trace, self.events = [], []
        self.next_handle = 1
        self.vm_ret, self.vm_out, self.vm_str = 1, 0, 0
        self.add_rc, self.unit_ok, self.unit_type = 0, True, 0
        self.host, self.vm = m.alloc(0x20), m.alloc(0x100)
        host = self.host
        m.w32(host + 0x1c, self.vm)                # FUN_6f1c3200：[host+0x1c] 非零即跳过惰建、原样返回（槽栈对象）
        m.w32(VM_HOST_CELL, host)
        self.tbl, self.arr = m.alloc(0x40), m.alloc(8 * 256)
        m.w32(self.tbl + 0xc, self.arr)
        m.w32(self.tbl + 0x1c, 256)                # FUN_6f037350：[tbl+0xc] 条目数组、[tbl+0x1c] 条目数；条目 {−2 有效, 对象}
        m.w32(HANDLE_TBL_CELL, self.tbl)
        m.w(STUB_PAGE, b"\xc3" * 0x1000)
        self.node, self.q = m.alloc(0x80), m.alloc(0x60)   # 类型节点（+0x70 生成器）与借出域对象（+0x54 借出实例）
        for addr, fn in ((LEAF_STUB, self._leaf), (DTOR_STUB, self._dtor), (TYPE_STUB, self._type), (IS_A, self._is_a),
                         (VM_PUSH, self._push), (VM_POP, self._pop), (VM_CALL, self._vmcall), (FREE_STR, self._free),
                         (GROUP_ADD, self._add), (UNIT_REF, self._unit_ref), (TRIG_RUN, self._run),
                         (TYPE_NODE, self._type_node), (CTX_BUILD, self._ctx), (LEND, self._lend)):
            m.add_func_hook(addr, fn)
        self.base_obj = m.alloc(0x24)              # CBooleanExpr 实例（0x24 B）
        m.w32(self.base_obj, VT_EXPR, 5, 0, 0, 0, 0, 0, 0, 0, 0)
        self.bop_obj = m.alloc(0x2c)               # CBooleanBinaryOp 实例（0x2c B）
        m.w32(self.bop_obj, VT_BOP, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0)

    # ---------- 替身 ----------
    @staticmethod
    def _ecx(mach):
        return mach.mu.reg_read(xr.UC_X86_REG_ECX)

    @staticmethod
    def _edx(mach):
        return mach.mu.reg_read(xr.UC_X86_REG_EDX)

    def _leaf(self, mach, argbase):                # 叶求值替身（thiscall 裸 ret）：ECX=叶对象
        name = self.leaf_of[self._ecx(mach)]
        self.trace.append(name)
        return 0, self.vals[name]

    def _dtor(self, mach, argbase):                # vt 槽0 标量删除析构替身
        self.events.append(("dtor", self._ecx(mach)))
        return 0, 0

    def _type(self, mach, argbase):                # 单位 vt 槽 0xec：类型号
        self.events.append(("type", self.unit_type))
        return 0, self.unit_type

    def _is_a(self, mach, argbase):                # is-a（fastcall ecx=tag edx=want 裸 ret）：真体＝want=='+aga' 或 tag==want 或父链命中
        tag, want, t = self._ecx(mach), self._edx(mach), self._ecx(mach)
        for _ in range(8):
            if t == want:
                return 0, 1
            t = PARENT.get(t)
            if t is None:
                break
        return 0, int(want == TAG_AGA)

    def _push(self, mach, argbase):                # VM 槽压入 thiscall(槽栈对象, idx, 值, 旗) ret 0xc；this 须为 FUN_6f1c3200 返回的 [宿主+0x1c]
        idx, val, flag = mach.r32(argbase, 3)
        if self._ecx(mach) != self.vm:
            raise UC.EmuError("槽压入的 this 非槽栈对象 [宿主+0x1c]")
        self.events.append(("push", idx, val, flag))
        return 3, 0

    def _pop(self, mach, argbase):                 # VM 槽弹出 thiscall(槽栈对象, idx, 释放) ret 8
        idx, rel = mach.r32(argbase, 2)
        if self._ecx(mach) != self.vm:
            raise UC.EmuError("槽弹出的 this 非槽栈对象 [宿主+0x1c]")
        self.events.append(("pop", idx, rel))
        return 2, 0

    def _vmcall(self, mach, argbase):              # 调码 thiscall(宿主, code, a1..a5) ret 0x18：a1=出参地址 a2=串地址；this=宿主非槽栈对象
        a = mach.r32(argbase, 6)
        self.events.append(("vmcall", int(self._ecx(mach) == self.host), tuple(a)))
        if a[1]:
            mach.w32(a[1], self.vm_out)
        if a[2]:
            mach.w32(a[2], self.vm_str)
        return 6, self.vm_ret

    def _free(self, mach, argbase):                # 串释放 cdecl(ecx=串)
        self.events.append(("free", self._ecx(mach)))
        return 0, 0

    def _add(self, mach, argbase):                 # 组入组 thiscall(组, 引用) ret 4
        self.events.append(("add", mach.r32(argbase)))
        return 1, self.add_rc

    def _unit_ref(self, mach, argbase):            # 单位引用派生（ecx=&out，栈参=单位，ret 4）：门不过即 out=0
        (unit,) = mach.r32(argbase, 1)
        out = unit if self.unit_ok else 0
        mach.w32(self._ecx(mach), out)
        self.events.append(("ref", out))
        return 1, 0

    def _run(self, mach, argbase):                 # 动作环 FUN_6f279d80 thiscall(触发器, 旗) ret 4
        self.events.append(("run", mach.r32(argbase)))
        return 1, 0

    def _type_node(self, mach, argbase):           # FUN_6f0219f0(tag)→类型节点（裸 ret）
        return 0, self.node

    def _ctx(self, mach, argbase):                 # FUN_6f038b20(&ctx, 生成器) ret 4：ctx 内容本面不读
        return 1, 0

    def _lend(self, mach, argbase):                # FUN_6f1012b0(&ctx, edx=1, 1) ret 4 → 域对象；[域对象+0x54]=新借出的 tcnd 包装
        w = self.new_wrapper()
        mach.w32(self.q + 0x54, w)
        self.events.append(("lend", w))
        return 1, self.q

    # ---------- 对象构造（字段来源见各注释） ----------
    def leaf(self, name):
        """叶＝CFilterFunc 实例 0x28 B（构造器写序 static §4）：+0 vt｜+4 引用计数｜+0x24 清零。vt 取 CFilterFunc vt 私有副本，
        仅槽30（求值）换叶替身、槽0（删除析构）换记录替身；槽7 tag getter 仍是真体 0x6f1e7300（'+flt'）。"""
        m = self.m
        vt = m.alloc(32 * 4)
        m.w(vt, m.r(VT_FILTER, 32 * 4))
        m.w32(vt + 0x78, LEAF_STUB)
        m.w32(vt, DTOR_STUB)
        obj = m.alloc(0x28)
        m.w32(obj, vt, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        self.leaf_of[obj], self.leaf_addr[name], self.vals[name] = name, obj, 1
        return obj

    def oper(self, kind, a, b=0):
        """算子实例（构造器写序 static §4）：And/Or 0x2c B（+0x24 左子式、+0x28 右子式）；Not 0x28 B（+0x24 子式）；vt＝真类 vt。"""
        vt = {"And": VT_AND, "Or": VT_OR, "Not": VT_NOT}[kind]
        obj = self.m.alloc(0x2c if kind != "Not" else 0x28)
        self.m.w32(obj, vt, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        self.m.w32(obj + 0x24, a)
        if kind != "Not":
            self.m.w32(obj + 0x28, b)
        return obj

    def build(self, e):
        """模型表达式 → 对象地址（None → 空指针 0）。"""
        if e is None:
            return 0
        if e[0] == "leaf":
            return self.leaf_addr[e[1]]
        if e[0] in ("base", "bop"):
            return self.base_obj if e[0] == "base" else self.bop_obj
        if e[0] == "Not":
            return self.oper("Not", self.build(e[1]))
        return self.oper(e[0], self.build(e[1]), self.build(e[2]))

    def register(self, obj, tag):
        """入合成句柄表：条目 {−2, 对象}；FUN_6f037350 以 [对象+0x18]==tag 核验。"""
        h = self.next_handle
        self.next_handle += 1
        self.m.w32(self.arr + h * 8, 0xFFFFFFFE, obj)
        return h

    def set_int(self, cell, value, tag):
        """IntMini{vt 0x6f96fd88, 0, 句柄, tag}（E-0269 §3）装入 cell；整数对象入句柄表，+0x78=整数值（FUN_6f039860 读）。"""
        obj = self.m.alloc(0x80)
        self.m.w32(obj + 0x18, tag)
        self.m.w32(obj + 0x78, value)
        self.m.w32(cell, VT_INT, 0, self.register(obj, tag), tag)

    def trigger(self, kind, gate=None):
        """触发器合成对象（只填本面读到的字段）：+0x34/+0x38 条件表头（空＝{self, ~self}，E-0269 §2 构造器写）；
        +0x48 kind 的 IntMini；+0x58 fire/execute 计数；+0x5c 执行计数；+0x64 fire 门的 IntMini；+0x74 上次裸值。"""
        trig = self.m.alloc(0x80)
        self.m.w32(trig + 0x34, trig + 0x34, u32(~(trig + 0x34)))
        self.set_int(trig + 0x48, kind, 0x696E7401)
        if gate is not None:
            self.set_int(trig + 0x64, gate, 0x696E7402)
        return trig

    def new_wrapper(self, cond=0):
        """tcnd 包装（CTriggerCondition 借出实例）：vt 0x6f9752a0（槽7 tag getter 真体 0x6f27a2c0）；+0x24＝条件 boolexpr。"""
        w = self.m.alloc(0x28)
        self.m.w32(w, VT_TCND, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        self.m.w32(w + 0x24, cond)
        return w

    def link(self, trig, conds):
        """按 FUN_6f278820 链接写法手工建表：头 +0x34＝最新节点、+0x38＝最旧节点（空＝~头）；
        节点 0xc B {+0 指向更旧, +4 指向更新, +8 包装}。conds 元素：表达式｜None（无包装）｜'nullexpr'（包装 +0x24 为空）。"""
        m, head, nodes = self.m, trig + 0x34, []
        for c in conds:
            n = m.alloc(0xc)
            w = 0 if c is None else self.new_wrapper(0 if c == "nullexpr" else self.build(c))
            m.w32(n, 0, 0, w)
            nodes.append(n)
        for i, n in enumerate(nodes):
            m.w32(n, nodes[i - 1] if i else head)
            m.w32(n + 4, nodes[i + 1] if i + 1 < len(nodes) else u32(~head))
        if nodes:
            m.w32(head, nodes[-1], nodes[0])
        return nodes

    def group(self, filt=0, limit=0, owner=-1, type_=-1, count=0):
        """CGroup 合成对象（FUN_6f222c60 落位字段）：+0x38 过滤式｜+0x40 属主(-1 任意)｜+0x44 类型(-1 任意)｜+0x48 上限(0 不限)｜+0x4c 已入计数。"""
        g = self.m.alloc(0x50)
        self.m.w32(g + 0x38, filt)
        self.m.w32(g + 0x40, u32(owner), u32(type_), limit, count)
        return g

    def unit(self, owner=0, refcnt=5):
        """单位合成对象：vt 私有 64 槽（槽0＝删除析构记录替身、槽 0xec/4=59＝类型号替身，余槽零）；+4 引用计数；+0x30 属主号。"""
        vt = self.m.alloc(64 * 4)
        self.m.w32(vt + 0, DTOR_STUB)
        self.m.w32(vt + 0xEC, TYPE_STUB)
        obj = self.m.alloc(0x40)
        self.m.w32(obj + 0x4, refcnt)
        self.m.w32(obj, vt)
        self.m.w32(obj + 0x30, owner)
        return obj

    # ---------- 调用 ----------
    def run(self, entry, ecx=None, edx=None, args=()):
        self.trace = []
        eax, esp = self.m.call(entry, args=args, ecx=ecx, edx=edx)
        if esp != UC.STACK_TOP - 0x100:
            raise UC.EmuError("栈未平衡：入口 0x%08x esp=0x%08x" % (entry, esp))
        return eax

    def ev(self, e):
        return self.run(LEAF_STUB, ecx=self.leaf_addr[e[1]]) if e[0] == "leaf" else self.run(EVAL[e[0]], ecx=self.build(e))
def fmt_e(e):
    if e is None:
        return "空"
    k = e[0]
    if k == "leaf":
        return e[1]
    if k in ("base", "bop"):
        return "基类Expr" if k == "base" else "基类Bop"
    if k == "Not":
        return "Not(%s)" % fmt_e(e[1])
    return "%s(%s,%s)" % (k, fmt_e(e[1]), fmt_e(e[2]))


def seq(tr):
    return "".join(tr) or "-"


def e0():
    p("\n§E0 模拟台标定")
    sha = sha256_file(GAME_DLL)
    p("目标: Game.dll sha256 %s" % sha)
    chk("E0.sha", sha == EXPECTED_GAME_SHA256, "Game.dll sha256 与在档一致")
    m = UC.Machine(GAME_DLL)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = UC.selftest(m)
    chk("E0.selftest", ok, "uc_emu32 标定自检：%s" % buf.getvalue().strip().split("\n")[-1])
    m.mu.mem_map(0, 0x1000)                 # SEH 序言读写 fs:[0]（FS 基址 0）
    m.mu.mem_map(STUB_PAGE, 0x1000)
    names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}

    def thunk_slot(va):
        if m.r(va, 2) != b"\xff\x25":
            raise UC.EmuError("0x%08x 不是导入转跳" % va)
        return m.r32(va + 2)

    alloc_key, free_key = names.get(thunk_slot(ENGINE_ALLOC)), names.get(thunk_slot(ENGINE_FREE))
    m.install_engine_alloc(alloc_key, free_key)
    chk("E0.alloc", alloc_key is not None and free_key is not None,
        "引擎分配/释放导入键：%s!%s／%s!%s（FUN_6f278820 建节点走此替身）"
        % (alloc_key[0] if alloc_key else "?", alloc_key[1] if alloc_key else "?",
           free_key[0] if free_key else "?", free_key[1] if free_key else "?"))
    return m


def e1(r):
    p("\n§E1 And／Or／Not × {空, 叶0, 叶1} 全组合（EAX 与调用序对拍独立模型）")
    p("  式 | 期望 EAX | 实得 EAX | 期望调用序 | 实得调用序")
    r.leaf("T")
    r.leaf("F")
    r.vals["T"], r.vals["F"] = 1, 0
    opts = (None, ("leaf", "F"), ("leaf", "T"))
    cases = ([("And", l, rr) for l in opts for rr in opts] + [("Or", l, rr) for l in opts for rr in opts]
             + [("Not", l, None) for l in opts])
    bad = 0
    for opname, l, rr in cases:
        e = (opname, l) if opname == "Not" else (opname, l, rr)
        want, wtr = model(e, r.vals)
        got = r.ev(e)
        ok = got == want and r.trace == wtr
        bad += not ok
        p("  %s | %d | %d | %s | %s%s" % (fmt_e(e), want, got, seq(wtr), seq(r.trace), "" if ok else "  ←不符"))
    chk("E1.table", bad == 0, "%d 式 EAX 与调用序全部对拍（不符=%d）：And 左空/左假即 0 且右不调；Or 左真即 1 且右不调；Not 子空即 0"
        % (len(cases), bad))
    r.leaf("N7")
    r.leaf("NF")
    r.vals["N7"], r.vals["NF"] = 7, 0xFFFFFFFF
    p("  真值归一（叶返回 7／0xFFFFFFFF）：式 | 期望 | 实得 | 调用序")
    bad = 0
    truth = [(("And", ("leaf", "N7"), ("leaf", "T")), 1), (("Or", ("leaf", "N7"), ("leaf", "T")), 1),
             (("Not", ("leaf", "N7")), 0), (("And", ("leaf", "NF"), ("leaf", "T")), 1),
             (("Or", ("leaf", "NF"), ("leaf", "T")), 1), (("Not", ("leaf", "NF")), 0)]
    for e, want in truth:
        _w, wtr = model(e, r.vals)
        got = r.ev(e)
        ok = got == want and r.trace == wtr
        bad += not ok
        p("  %s | %d | %d | %s%s" % (fmt_e(e), want, got, seq(r.trace), "" if ok else "  ←不符"))
    chk("E1.truthy", bad == 0, "非 0/1 叶值：算子按 test 归一，EAX 恒为 0/1（不符=%d）" % bad)


TREES = [
    ("And(Or(L0,L1),Not(L2))", ["L0", "L1", "L2"],
     lambda L: ("And", ("Or", L[0], L[1]), ("Not", L[2]))),
    ("Or(And(L0,L1),And(Not(L2),L3))", ["L0", "L1", "L2", "L3"],
     lambda L: ("Or", ("And", L[0], L[1]), ("And", ("Not", L[2]), L[3]))),
    ("Not(And(Or(L0,Not(L1)),L2))", ["L0", "L1", "L2"],
     lambda L: ("Not", ("And", ("Or", L[0], ("Not", L[1])), L[2]))),
    ("And(And(L0,Or(L1,L2)),Or(Not(L3),L4))", ["L0", "L1", "L2", "L3", "L4"],
     lambda L: ("And", ("And", L[0], ("Or", L[1], L[2])), ("Or", ("Not", L[3]), L[4]))),
    ("Or(Not(And(L0,L1)),Not(Or(L2,L3)))", ["L0", "L1", "L2", "L3"],
     lambda L: ("Or", ("Not", ("And", L[0], L[1])), ("Not", ("Or", L[2], L[3])))),
]


def e2(r):
    p("\n§E2 两层嵌套五式 × 全部叶赋值（EAX 与调用序对拍）")
    p("  式 | 叶赋值 | 期望 | 实得 | 调用序")
    bad = n = 0
    for title, names, mk in TREES:
        for name in names:
            r.leaf(name)
        e = mk([("leaf", x) for x in names])
        for bits in itertools.product((0, 1), repeat=len(names)):
            for name, b in zip(names, bits):
                r.vals[name] = b
            want, wtr = model(e, r.vals)
            got = r.ev(e)
            ok = got == want and r.trace == wtr
            bad += not ok
            n += 1
            p("  %s | %s | %d | %d | %s%s" % (title, "".join(str(b) for b in bits), want, got, seq(r.trace),
                                            "" if ok else "  ←不符"))
    chk("E2.trees", bad == 0, "五式两层嵌套共 %d 向量（不符=%d）：递归经 `mov eax,[ecx]; call [eax+0x78]`，子式值按 test 归一"
        % (n, bad))


def e3(r):
    p("\n§E3 基类求值体（槽30）与经真 vt 的虚调用")
    a1, a2 = r.run(EVAL["base"], ecx=r.base_obj), r.run(EVAL["bop"], ecx=r.bop_obj)
    p("  CBooleanExpr::eval 0x6f1e0460 → %d；CBooleanBinaryOp::eval 0x6f1e0450 → %d" % (a1, a2))
    bad = 0
    for e, want, wtr in ((("And", ("base",), ("leaf", "T")), 1, ["T"]), (("Or", ("base",), ("leaf", "T")), 1, []),
                         (("Not", ("base",)), 0, []), (("And", ("bop",), ("leaf", "F")), 0, ["F"]),
                         (("Or", ("leaf", "F"), ("bop",)), 1, ["F"]), (("Not", ("bop",)), 0, [])):
        got = r.ev(e)
        ok = got == want and r.trace == wtr
        bad += not ok
        p("  %s → %d（期望 %d）调用序 %s%s" % (fmt_e(e), got, want, seq(r.trace), "" if ok else "  ←不符"))
    chk("E3.base", a1 == 1 and a2 == 1 and bad == 0, "两基类体皆返 1；作子式时真值恒 1（不符=%d）" % bad)


LISTS = [("空", []), ("T", [("leaf", "T")]), ("F", [("leaf", "F")]), ("T,F", [("leaf", "T"), ("leaf", "F")]),
         ("F,T", [("leaf", "F"), ("leaf", "T")]), ("无包装,T", [None, ("leaf", "T")]),
         ("空子式,F", ["nullexpr", ("leaf", "F")]), ("T,空子式,F,T", [("leaf", "T"), "nullexpr", ("leaf", "F"), ("leaf", "T")]),
         ("And(F,T),Not(F)", [("And", ("leaf", "F"), ("leaf", "T")), ("Not", ("leaf", "F"))])]


def e4(r):
    p("\n§E4 折算环 FUN_6f278bb0（ECX=触发器；kind=[this+0x48] 整数，经真 FUN_6f039860＋真句柄解析取得）")
    p("  kind | 条件表（旧→新） | 期望 | 实得 | 调用序（期望＝实得）")
    bad = n = 0
    for kind in range(8):
        trig = r.trigger(kind)
        for title, conds in LISTS:
            r.m.w32(trig + 0x34, trig + 0x34, u32(~(trig + 0x34)))
            r.link(trig, conds)
            want, wtr = model_fold(kind, conds, r.vals)
            got = r.run(FOLD, ecx=trig)
            ok = got == want and r.trace == wtr
            bad += not ok
            n += 1
            p("  %d | %s | %d | %d | %s%s" % (kind, title, want, got, seq(r.trace), "" if ok else "  ←不符"))
    chk("E4.fold", bad == 0, "kind 0–7 × 九表＝%d 向量（不符=%d）：andMode 仅 kind 2／6；空表 andMode=1 否则 0；"
        "逐条件全量求值无跨条件短路；序＝表头 +0x38 起沿节点 +0x4" % (n, bad))
    # 未挂接的 kind 单元（构造器初值 句柄/标签 皆 −1）：解析返 0，FUN_6f039860 末指令 0x6f03986b `mov eax,[eax+0x78]`
    # 的有效读址＝0x78。执行台零页为 SEH 序言而可读（FS 基址 0；unicorn 2.1.4 下写 FS_BASE 为空操作，撤零页即先崩在序言 fs:[0]），故此处只观测不断流：
    # 记 0x6f03986b 执行前的 EAX 与零页读地址；「真进程零页不可读 ⇒ 该读即崩」是进程布局事实（E-0269 §4 同判），非引擎字节。
    mu = r.m.mu
    trig = r.trigger(2)
    r.m.w32(trig + 0x50, 0xFFFFFFFF, 0xFFFFFFFF)
    seen = {"eax": [], "reads": []}
    h_code = mu.hook_add(UC.unicorn.UC_HOOK_CODE,
                         lambda uc, a, s, ud: seen["eax"].append(uc.reg_read(xr.UC_X86_REG_EAX)),
                         begin=0x6F03986B, end=0x6F03986B)
    h_read = mu.hook_add(UC.unicorn.UC_HOOK_MEM_READ,
                         lambda uc, a, addr, s, v, ud: seen["reads"].append(addr), begin=0x70, end=0x7F)
    try:
        got = r.run(FOLD, ecx=trig)
    finally:
        mu.hook_del(h_code)
        mu.hook_del(h_read)
    chk("E4.unattached", seen["eax"] and set(seen["eax"]) == {0} and set(seen["reads"]) == {0x78} and got == 0,
        "kind 单元未挂接（句柄/标签 −1）：解析返 0（0x6f03986b 执行前 EAX=0，共 %d 次），该指令读址 %s——真进程零页不可读即崩；"
        "执行台零页可读，读得 kind=0 ⇒ OR 折空表＝%d（对照读数，不入契约）"
        % (len(seen["eax"]), ",".join("0x%x" % x for x in sorted(set(seen["reads"]))), got))


def e4b(r):
    p("\n§E4b TriggerAddCondition 体 FUN_6f278820 真字节建链三次，再由折算环验证「先加先评」")
    m, trig, bad = r.m, r.trigger(0), 0
    for name in "ABCD":
        r.leaf(name)
    conds = [("A", ("And", ("leaf", "A"), ("leaf", "B"))), ("B", ("leaf", "C")), ("C", ("Not", ("leaf", "D")))]
    wraps = []
    for _title, e in conds:
        obj = r.build(e)
        r.events = []
        w, esp = m.call(ADDCOND, args=(obj,), ecx=trig)
        lent = [x[1] for x in r.events if x[0] == "lend"]
        ok = esp == UC.STACK_TOP - 0x100 and len(lent) == 1 and w == lent[0]
        bad += not ok
        wraps.append(w)
        p("  加条件#%d：返回值＝借出的 tcnd 包装＝%s；[包装+0x24]＝条件对象＝%s；引用计数＝%d%s"
          % (len(wraps), "是" if ok else "否", "是" if m.r32(w + 0x24) == obj else "否", m.r32(w + 4), "" if ok else "  ←不符"))
        bad += m.r32(w + 0x24) != obj
    head = trig + 0x34
    n3 = m.r32(head)
    n2 = m.r32(n3)
    n1 = m.r32(n2)
    links = {"头+0": n3, "头+4": n1, "节点1+0": head, "节点1+4": n2, "节点2+0": n1, "节点2+4": n3,
             "节点3+0": n2, "节点3+4": u32(~head),
             "节点1+8": wraps[0], "节点2+8": wraps[1], "节点3+8": wraps[2]}
    got = {"头+0": m.r32(head), "头+4": m.r32(head + 4), "节点1+0": m.r32(n1), "节点1+4": m.r32(n1 + 4),
           "节点2+0": m.r32(n2), "节点2+4": m.r32(n2 + 4), "节点3+0": m.r32(n3), "节点3+4": m.r32(n3 + 4),
           "节点1+8": m.r32(n1 + 8), "节点2+8": m.r32(n2 + 8), "节点3+8": m.r32(n3 + 8)}
    ok = got == links
    bad += not ok
    p("  链结构：%s" % "；".join("%s=%s" % (k, "符" if got[k] == v else "不符") for k, v in links.items()))
    order_bad = 0
    for name, b in zip("ABCD", (1, 0, 0, 1)):          # And(A,B) 两叶皆评（A 真）、C 单叶、Not(D) 单叶 ⇒ 序 A,B,C,D
        r.vals[name] = b
    for kind in (0, 2):
        r.set_int(trig + 0x48, kind, 0x696E7401)
        got_v = r.run(FOLD, ecx=trig)
        order_bad += not (r.trace == ["A", "B", "C", "D"] and got_v == 0)
    chk("E4b.chain", bad == 0 and order_bad == 0,
        "三次建链后：头 +0x34＝最新节点、+0x38＝最旧节点，节点 +0 指向更旧、+4 指向更新、末节点 +4＝~头；"
        "折算环调用序 A,B,C,D＝入表序（不符=%d）" % (bad + order_bad))
    # 非法类型实参与空实参：包装仍建、+0x24 置空
    r.events = []
    w_bad, _ = m.call(ADDCOND, args=(r.new_wrapper(),), ecx=trig)
    w_null, _ = m.call(ADDCOND, args=(0,), ecx=trig)
    ok = m.r32(w_bad + 0x24) == 0 and m.r32(w_null + 0x24) == 0 and m.r32(head) != n3
    chk("E4b.reject", ok, "以 tcnd 包装充当条件或传 null：包装照建入表，[包装+0x24] 被置空（折算环按 0 计）")
def e5(r):
    p("\n§E5 聚合器 FUN_6f279170：first=([this+0x58]==1)、last=[this+0x74]、raw=折算环裸值（单叶条件表给出）")
    p("  kind | first | last | raw | 期望 EAX/新 last | 实得 EAX/新 last")
    r.leaf("R")
    bad = n = 0
    for kind in range(8):
        trig = r.trigger(kind)
        r.link(trig, [("leaf", "R")])
        for first in (0, 1):
            for last in (0, 1):
                for raw in (0, 1):
                    r.vals["R"] = raw
                    r.m.w32(trig + 0x58, 1 if first else 2)
                    r.m.w32(trig + 0x74, last)
                    want, wlast = model_agg(kind, first, last, raw)
                    got = r.run(AGG, ecx=trig)
                    glast = r.m.r32(trig + 0x74)
                    ok = got == want and glast == wlast
                    bad += not ok
                    n += 1
                    p("  %d | %d | %d | %d | %d/%d | %d/%d%s" % (kind, first, last, raw, want, wlast, got, glast,
                                                             "" if ok else "  ←不符"))
    chk("E5.agg", bad == 0, "kind 0–7 × first × last × raw＝%d 向量（不符=%d）：0/2 返 raw；1 返 (raw==0)；3 返 1 仅 ¬first∧changed；"
        "4/6 返 1 仅 raw∧(first∨last==0)；5 返 1 仅 ¬raw∧(first∨last≠0)；>6 返 0；每路皆写回 last=raw" % (n, bad))


def e6(r):
    p("\n§E6 CFilterFunc::eval 0x6f1e04c0 门序、透传与调码体 FUN_6f1da9a0")
    m, TAG_HDLR = r.m, 0x68646C72
    fobj = m.alloc(0x28)                       # 真 CFilterFunc vt（槽30＝真求值体）
    m.w32(fobj, VT_FILTER, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0)
    code = m.alloc(0x40)                       # code 引用（'hdlr' 代理）：+0xc 句柄｜+0x10 tag｜+0x24 内层码
    m.w32(code, VT_EXPR, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0)
    agent = m.alloc(0x40)                      # 句柄表内代理对象：+0xc '+agl'｜+0x18 tag（解析核验）｜+0x20 休眠旗标
    m.w32(agent + 0xc, TAG_AGL)
    m.w32(agent + 0x18, TAG_HDLR)
    h = r.register(agent, TAG_HDLR)

    def reset():
        m.w32(fobj + 0x24, code)
        m.w32(code + 0xc, h, TAG_HDLR)
        m.w32(code + 0x24, 0x11111111)
        m.w32(agent + 0xc, TAG_AGL)
        m.w32(agent + 0x20, 0)
        m.w32(r.arr + h * 8, 0xFFFFFFFE, agent)
        r.vm_ret, r.vm_out, r.vm_str = 1, 0, 0
        r.events = []

    rows = []

    def vec(title, setup, want, want_vm):
        reset()
        setup()
        got = r.run(EVAL["filter"], ecx=fobj)
        n_vm = sum(1 for x in r.events if x[0] == "vmcall")
        rows.append((title, want, got, n_vm, want_vm, got == want and n_vm == want_vm))
        return rows[-1]

    vec("code 引用为空", lambda: m.w32(fobj + 0x24, 0), 1, 0)
    vec("句柄越界", lambda: m.w32(code + 0xc, 9999), 1, 0)
    vec("句柄条目标记失效", lambda: m.w32(r.arr + h * 8, 0), 1, 0)
    vec("句柄表 tag 不符", lambda: m.w32(code + 0x10, TAG_AGL), 1, 0)
    vec("代理 '+agl' 不符", lambda: m.w32(agent + 0xc, 0x1234), 1, 0)
    vec("代理休眠", lambda: m.w32(agent + 0x20, 1), 1, 0)
    vec("VM 返 1、出参 0", lambda: setattr(r, "vm_out", 0), 0, 1)
    vec("VM 返 1、出参 1", lambda: setattr(r, "vm_out", 1), 1, 1)
    vec("VM 返 1、出参 7", lambda: setattr(r, "vm_out", 7), 7, 1)
    vec("VM 返 0（出参位置写 1）", lambda: (setattr(r, "vm_ret", 0), setattr(r, "vm_out", 1)), 0, 1)
    vec("VM 返 2（出参位置写 1）", lambda: (setattr(r, "vm_ret", 2), setattr(r, "vm_out", 1)), 0, 1)
    last = vec("VM 返 1、出参 0、返串非空", lambda: setattr(r, "vm_str", 0xABC0), 0, 1)
    freed = [x for x in r.events if x[0] == "free"]
    p("  向量 | 期望 EAX | 实得 EAX | VM 调用次数")
    bad = 0
    for title, want, got, n_vm, want_vm, ok in rows:
        bad += not ok
        p("  %s | %d | %d | %d%s" % (title, want, got, n_vm, "" if ok else "  ←不符"))
    chk("E6.gates", bad == 0 and freed == [("free", 0xABC0)],
        "门序五路（code 引用空／句柄不解析／'+agl' 不符／休眠）皆返 1 且不调 VM；调 VM 时 EAX=(返 1)?出参:0，出参原样透传不归一；"
        "返串非空即以 ECX=串调 0x6f7e3900（不符=%d）" % bad)
    reset()
    r.vm_out = 0x5A5A
    r.run(EVAL["filter"], ecx=fobj)
    reset()
    m.w32(code + 0x24, 0)                     # 内层码为空：调码体直接返 1、不写出参
    got = r.run(EVAL["filter"], ecx=fobj)
    chk("E6.stale", got == 0x5A5A and not any(x[0] == "vmcall" for x in r.events),
        "内层码 [code 引用+0x24] 为空：调码体返 1 而未写出参 ⇒ 求值体读未初始化的 [ebp-8]，得上次调用残留 0x%08x" % got)
    reset()
    a1, a2 = m.alloc(4), m.alloc(4)
    m.w32(a1, 0x77777777)
    r.vm_ret, r.vm_out, r.vm_str = 0x33, 5, 0xDEF0
    got = r.run(CALL_CODE, args=(a1, a2, 3, 4, 5), ecx=code)
    calls = [x for x in r.events if x[0] == "vmcall"]
    ok = (got == 0x33 and calls == [("vmcall", 1, (0x11111111, a1, a2, 3, 4, 5))]
          and m.r32(a1) == 5 and m.r32(a2) == 0xDEF0 and r.host != r.vm)
    chk("E6.forward", ok,
        "FUN_6f1da9a0(code 持有者,a1..a5)：调码实参＝(内层码,a1,a2,a3,a4,a5)、ECX=[0x6fbe4238] 宿主（≠槽栈对象 [宿主+0x1c]）、"
        "EAX 原样返回、ret 0x14 栈平衡%s" % ("" if ok else "；实得 EAX=0x%x 事件=%s [a1]=0x%x [a2]=0x%x"
                                       % (got, calls, m.r32(a1), m.r32(a2))))


def model_group(limit, count, unit_ok, g_owner, u_owner, g_type, u_type, filt, vals, add_rc, refcnt):
    """组枚举逐单位回调模型：返回 (EAX, 事件序, 叶调用序, 新已入计数)。"""
    ev, tr = [], []
    if limit and count >= limit:
        return 0, ev, tr, count
    ev.append(("ref", int(unit_ok)))
    if unit_ok:
        ok_type = True
        if g_owner != -1 and g_owner != u_owner:
            ok_type = False
        elif g_type != -1:
            ev.append(("type", u_type))
            ok_type = g_type == u_type
        if ok_type:
            ev.append(("push", 7, 1, 0))
            ok = True
            if filt is not None:
                v, tr = model(filt, vals)
                ok = bool(v)
            if ok:
                ev.append(("add", 1))
                count += int(add_rc == 0)
            ev.append(("pop", 7, 1))
        if refcnt == 1:
            ev.append(("dtor", 1))
    return 1, ev, tr, count


def e7(r):
    p("\n§E7 组枚举逐单位回调 FUN_6f2162f0（ECX=单位, EDX=组）：门与槽事件序")
    p("  向量 | 期望 EAX/计数 | 实得 EAX/计数 | 事件序（期望＝实得） | 叶调用序")
    m, bad, T, F = r.m, 0, ("leaf", "T"), ("leaf", "F")
    cases = [
        ("上限已满（限 2、已入 2）", dict(limit=2, count=2), {}, None),
        ("上限未满（限 2、已入 1）", dict(limit=2, count=1), {}, None),
        ("不限上限（已入 5）", dict(limit=0, count=5), {}, None),
        ("单位门不过", {}, {"unit_ok": False}, None),
        ("属主不符（组 3／单位 0）", dict(owner=3), {}, None),
        ("属主相符（组 0）", dict(owner=0), {}, None),
        ("类型不符（组 9／单位 8）", dict(type_=9), {"unit_type": 8}, None),
        ("类型相符（组 9／单位 9）", dict(type_=9), {"unit_type": 9}, None),
        ("空过滤式", {}, {}, None),
        ("过滤式假", {}, {}, F),
        ("过滤式真", {}, {}, T),
        ("过滤式真但入组返非 0", {}, {"add_rc": 1}, T),
        ("复合过滤式 And(F,T)", {}, {}, ("And", F, T)),
        ("复合过滤式 Or(F,T)", {}, {}, ("Or", F, T)),
        ("引用计数 1（释放即析构）", {}, {"refcnt": 1}, F),
        ("引用计数 1 且单位门不过", {}, {"refcnt": 1, "unit_ok": False}, None),
    ]
    for title, gkw, st, filt in cases:
        r.unit_ok, r.unit_type, r.add_rc = True, 0, 0
        for k, v in st.items():
            if k != "refcnt":
                setattr(r, k, v)
        refcnt = st.get("refcnt", 5)
        u = r.unit(owner=0, refcnt=refcnt)
        g = r.group(filt=r.build(filt) if filt is not None else 0, **gkw)
        r.events = []
        got = r.run(GROUP_CB, ecx=u, edx=g)
        count = m.r32(g + 0x4c)
        want, wev, wtr, wcount = model_group(gkw.get("limit", 0), gkw.get("count", 0), r.unit_ok, gkw.get("owner", -1), 0,
                                             gkw.get("type_", -1), r.unit_type, filt, r.vals, r.add_rc, refcnt)
        gev = []
        for x in r.events:
            gev.append(("push", x[1], 1, x[3]) if x[0] == "push" else ("add", 1) if x[0] == "add" else ("dtor", 1)
                        if x[0] == "dtor" else ("ref", int(x[1] != 0)) if x[0] == "ref" else x)
        pushed_ok = all(x[2] == u for x in r.events if x[0] == "push")
        ok = got == want and gev == wev and r.trace == wtr and count == wcount and pushed_ok
        bad += not ok
        p("  %s | %d/%d | %d/%d | %s | %s%s" % (title, want, wcount, got, count, " ".join(
            "%s%s" % (x[0], x[1:] if len(x) > 1 else "") for x in gev) or "-", seq(r.trace), "" if ok else "  ←不符"))
    chk("E7.groupcb", bad == 0, "十六向量全部对拍（不符=%d）：上限门先行（已入≥上限即返 0 且不碰单位）；单位门→属主门→类型门→"
        "压槽7(引用,旗 0)→过滤式 vt+0x78→过则入组（返 0 才计数）→弹槽7(释放)→引用计数归零即调 vt 槽0" % bad)


def model_setter(fields, a, b, isa, rc, dtors):
    """setter 模型：两实参各经 is-a 门；与现值不同才换手（释放旧、增新）。"""
    for i, new in enumerate((a, b)):
        new = new if isa(new) else 0
        if fields[i] != new:
            if fields[i]:
                rc[fields[i]] -= 1
                if rc[fields[i]] == 0:
                    dtors.append(fields[i])
            if new:
                rc[new] = rc.get(new, 0) + 1
            fields[i] = new


def e8(r):
    p("\n§E8 setter FUN_6f1e7590(ECX=算子对象, a, b)：is-a 'bExp' 门与引用计数换手")
    m = r.m
    names = {"T": r.leaf("T"), "F": r.leaf("F"), "OLD": r.leaf("OLD")}
    T, F, OLD, W = names["T"], names["F"], names["OLD"], r.new_wrapper()
    rc = {T: 5, F: 5, OLD: 1}
    for x, v in rc.items():
        m.w32(x + 4, v)
    isa = lambda x: x in rc
    objs = {"Or": r.oper("Or", 0, 0), "And(OLD)": r.oper("And", OLD, 0), "And2": r.oper("And", 0, 0)}
    fields = {k: [m.r32(v + 0x24), m.r32(v + 0x28)] for k, v in objs.items()}
    fields["And(OLD)"] = [OLD, 0]
    bad = 0

    def nm(x):
        for k, v in names.items():
            if v == x:
                return k
        return "空"

    for title, key, a, b in (("合法双子式", "Or", T, F), ("tcnd 包装充当子式", "Or", W, 0), ("两空", "Or", 0, 0),
                             ("旧子式计数 1 被置换", "And(OLD)", T, 0), ("同一叶作两子式", "And2", T, T),
                             ("原值重设", "And2", T, T), ("以包装置换真子式", "And2", W, F)):
        r.events = []
        r.run(SETTER, args=(a, b), ecx=objs[key])
        step_dtors = []
        model_setter(fields[key], a, b, isa, rc, step_dtors)
        got_f = [m.r32(objs[key] + 0x24), m.r32(objs[key] + 0x28)]
        got_rc = {x: m.r32(x + 4) for x in rc}
        got_dt = [x[1] for x in r.events if x[0] == "dtor"]
        ok = got_f == fields[key] and got_rc == rc and got_dt == step_dtors
        bad += not ok
        p("  %s：字段=%s/%s 引用计数 T/F/OLD=%d/%d/%d 本步析构=%s%s"
          % (title, nm(got_f[0]), nm(got_f[1]), got_rc[T], got_rc[F], got_rc[OLD],
             ",".join(nm(x) for x in got_dt) or "无", "" if ok else "  ←不符"))
    chk("E8.setter", bad == 0, "七步全部对拍（不符=%d）：非 'bExp' 族实参按空处理；同值不换手不增计数；旧子式释放至 0 即调其 vt 槽0" % bad)
def e9(r):
    p("\n§E9 TriggerEvaluate 体 FUN_6f2798b0／TriggerExecute 体 FUN_6f279d30／fire FUN_6f27c020（VM 取 vm 与槽压弹走真体＋替身）")
    m, bad, T = r.m, 0, ("leaf", "T")
    trig = r.trigger(0)
    r.link(trig, [T])
    r.vals["T"] = 1
    m.w32(trig + 0x58, 7, 0, 0)
    r.events = []
    got = r.run(TRIG_EVAL, ecx=trig)
    cnt3 = lambda t: [m.r32(t + 0x58), m.r32(t + 0x5c), m.r32(t + 0x74)]
    ok = (got == 1 and r.events == [("push", 2, trig, 0), ("pop", 2, 1)] and cnt3(trig) == [7, 0, 1])
    bad += not ok
    p("  TriggerEvaluate：EAX=%d；事件＝压槽2(this,旗0)→弹槽2(释放)；[0x58]/[0x5c]/[0x74]=%s%s"
      % (got, cnt3(trig), "" if ok else "  ←不符"))
    m.w32(trig + 0x74, 0xBAD)
    r.events = []
    r.run(TRIG_EXEC, args=(0,), ecx=trig)
    ok = (r.events == [("push", 2, trig, 0), ("run", 0), ("pop", 2, 1)] and r.trace == [] and cnt3(trig) == [8, 1, 0xBAD])
    bad += not ok
    p("  TriggerExecute(旗0)：事件＝压槽2→动作环(旗)→弹槽2；条件叶未被调用；[0x58]/[0x5c]/[0x74]=%s%s"
      % (["0x%x" % x for x in cnt3(trig)], "" if ok else "  ←不符"))
    gate0 = r.trigger(0, gate=0)
    r.link(gate0, [T])
    r.events = []
    r.run(TRIG_FIRE, ecx=gate0)
    ok = (r.events == [] and r.trace == [] and m.r32(gate0 + 0x58, 2) == [1, 0])
    bad += not ok
    p("  fire（[this+0x64] kind=0）：[0x58]++=%d 后即返，不评条件、不进动作环%s" % (m.r32(gate0 + 0x58), "" if ok else "  ←不符"))
    chk("E9.bodies", bad == 0, "TriggerEvaluate 不增 [0x58] 但走聚合器（含 last 写回）；TriggerExecute 增两计数、不评条件；fire 门 kind=0 即返（不符=%d）"
        % bad)
    seqs = []
    for kind in (0, 1, 3, 4, 5, 6, 7):
        trig_k = r.trigger(kind, gate=1)
        r.link(trig_k, [T])
        fires, runs = [], []
        cnt, last, exp = 0, 0, []
        for val in (1, 1, 0, 1, 0, 0, 1):
            r.vals["T"] = val
            r.events = []
            r.trace = []
            r.run(TRIG_FIRE, ecx=trig_k)
            cnt += 1
            ret, last = model_agg(kind, int(cnt == 1), last, val)
            exp.append(int(bool(ret)))
            runs.append(int(any(x[0] == "run" for x in r.events)))
            fires.append("".join(r.trace))
        ok = runs == exp and all(f == "T" for f in fires) and m.r32(trig_k + 0x58) == 7 and m.r32(trig_k + 0x5c) == sum(exp)
        seqs.append(ok)
        p("  fire kind=%d 条件序 T,T,F,T,F,F,T：动作=%s（模型 %s）；每次都评条件；[0x58]=%d [0x5c]=%d%s"
          % (kind, "".join(map(str, runs)), "".join(map(str, exp)), m.r32(trig_k + 0x58), m.r32(trig_k + 0x5c),
             "" if ok else "  ←不符"))
    chk("E9.fire", all(seqs), "七种 kind × 七步 fire 序列对拍聚合器模型（first=自增后 [0x58]==1）；执行计数＝触发了动作的步数（不符=%d）"
        % seqs.count(False))


def e10(r):
    p("\n§E10 P④ 写方真字节：挂接体 FUN_6f038110(实例, 域对象 q)→CTriggerWar3 槽9 FUN_6f278b10→IntMini 槽3 FUN_6f043d80，"
      "再经真折算环／fire 读 kind")
    m = r.m
    T0, T1, TAGQ = 0x696E7400, 0x696E7401, 0x2B747267   # 表项标签；'+trg'（域对象自身标签，仅作抄录值）

    def trig():
        """构造器初值形态的触发器（E-0269 §2）：真 CTriggerWar3 vt；两枚 IntMini{vt,0,句柄 −1,标签 −1}；空条件表。"""
        t = m.alloc(0x80)
        m.w32(t, VT_TRIG)
        m.w32(t + 0x34, t + 0x34, u32(~(t + 0x34)))
        for off in (0x48, 0x64):
            m.w32(t + off, VT_INT, 0, 0xFFFFFFFF, 0xFFFFFFFF)
        return t

    def domain(vals, count, self_tag):
        """合成域对象 q（仅填挂接链读到的字段）：+0xc '+agl'｜+0x14/+0x18 自身句柄对｜+0x64 表｜+0x74 计数；
        表项 0/1＝整数代理对象 {+0x14 句柄, +0x18 标签, +0x78 值}（注册进合成句柄表）。"""
        q, tbl, hs = m.alloc(0x80), m.alloc(4 * 8), {}
        hq = r.register(q, TAGQ)
        m.w32(q + 0xC, self_tag)
        m.w32(q + 0x14, hq)
        m.w32(q + 0x18, TAGQ)
        m.w32(q + 0x64, tbl)
        m.w32(q + 0x74, count)
        for idx, v in vals.items():
            e = m.alloc(0x80)
            tag = T0 if idx == 0 else T1
            hs[idx] = r.register(e, tag)
            m.w32(e + 0x14, hs[idx])
            m.w32(e + 0x18, tag)
            m.w32(e + 0x78, v)
            m.w32(tbl + 4 * idx, e)
        return q, hq, hs

    def model_cells(vals, count, ctx_null, agl_ok, hq, hs):
        """挂接链模型：IntMini#1←表项 0、IntMini#2←表项 1（槽9 序号基恒 0）；上下文空或非 '+agl' 不挂接；序号越界或表项空不动。"""
        on = not ctx_null and agl_ok
        one = lambda idx, v: ((0xFFFFFFFF, 0xFFFFFFFF, 0) if not on or idx >= count or v is None
                              else (hs[idx], T0 if idx == 0 else T1, 1))
        return one(0, vals.get(0)) + one(1, vals.get(1)) + ((hq, TAGQ) if on else (0xFFFFFFFF, 0xFFFFFFFF))

    cells = lambda t: tuple(m.r32(t + o) for o in (0x50, 0x54, 0x4C, 0x6C, 0x70, 0x68, 0x0C, 0x10))
    bad = 0
    T = ("leaf", "T")
    p("  向量 | 单元 {#1 句柄,标签,+4 ｜ #2 句柄,标签,+4 ｜ 自身 +0xc,+0x10} | 折算[T=1]/[T=0] | fire(T=1)")
    for title, vals, count, self_tag, ctx_null, want_fold, want_run in [
            ("表项 0/1＝2/2、计数 8", {0: 2, 1: 2}, 8, TAG_AGL, False, (1, 0), True),
            ("表项 0/1＝0/0、计数 8", {0: 0, 1: 0}, 8, TAG_AGL, False, (1, 0), False),
            ("表项 0/1＝7/2、计数 8", {0: 7, 1: 2}, 8, TAG_AGL, False, (1, 0), False),
            ("表项 0/1＝2/0、计数 8", {0: 2, 1: 0}, 8, TAG_AGL, False, (1, 0), False),
            ("上下文为空", {0: 2, 1: 2}, 8, TAG_AGL, True, None, None),
            ("上下文非 '+agl'", {0: 2, 1: 2}, 8, 0x1234, False, None, None),
            ("表计数 1（序号 1 越界）", {0: 2, 1: 2}, 1, TAG_AGL, False, None, None),
            ("表项 0 为空", {1: 2}, 8, TAG_AGL, False, None, None)]:
        q, hq, hs = domain(vals, count, self_tag)
        t = trig()
        r.events = []
        got = r.run(ATTACH, args=(0 if ctx_null else q,), ecx=t)
        ok = got == t and cells(t) == model_cells(vals, count, ctx_null, self_tag == TAG_AGL, hq, hs)
        fold_s, fire_s = "-", "-"
        if want_fold is not None:
            r.link(t, [T])
            folds = []
            for v in (1, 0):
                r.vals["T"] = v
                folds.append(r.run(FOLD, ecx=t))
            m.w32(t + 0x58, 0, 0)
            r.vals["T"] = 1
            r.events = []
            r.run(TRIG_FIRE, ecx=t)
            run = any(x[0] == "run" for x in r.events)
            ok = ok and tuple(folds) == want_fold and run == want_run
            fold_s, fire_s = "%d/%d" % tuple(folds), ("进动作环" if run else "不进")
        bad += not ok
        p("  %s | %s | %s | %s%s" % (title, " ".join("0x%x" % x if x not in (0, 1) else str(x) for x in cells(t)), fold_s, fire_s,
                                    "" if ok else "  ←不符"))
    chk("E10.attach", bad == 0,
        "八向量全部对拍（不符=%d）：挂接体抄 q 的 {+0x14,+0x18} 到实例 {+0xc,+0x10} 后调 vt 槽9；IntMini#1/#2 依次自 q 表项 0/1 抄句柄标签并 +4 自增；"
        "上下文空／非 '+agl'／序号越界／表项空则不动；挂得的 kind 值即时为真折算环（andMode 仅 2/6）与 fire 门（表项 1≠0）所用" % bad)


def run_probe():
    BUF.seek(0)
    BUF.truncate(0)
    STATE["pass"] = STATE["fail"] = 0
    p("E-0211 增补（boolexpr 求值体）uc_emu32 真字节验收探针 probe_e0211_boolexpr_emu.py v1（BOOLEXPR-EV，2026-12-04）")
    p("unicorn %s；uc_emu32.Machine；vt／字段来源＝e0211-boolexpr-static.txt §1/§4/§7/§8b/§11 与 E-0269 §2–§5；"
      "模型侧（model／model_fold／model_agg／model_group／model_setter）由反汇编读出后独立书写，不含执行台状态" % UC.unicorn.__version__)
    m = e0()
    r = Rig(m)
    for step in (e1, e2, e3, e4, e4b, e5, e6, e7, e8, e9, e10):
        step(r)
    p("\n# SUMMARY: PASS=%d / FAIL=%d" % (STATE["pass"], STATE["fail"]))
    return BUF.getvalue(), STATE["pass"], STATE["fail"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true", help="Write summary only if FAIL==0")
    ap.add_argument("--check", action="store_true", help="Verify summary matches on-disk file byte-for-byte")
    args = ap.parse_args()
    try:
        out, passed, failed = run_probe()
    except BaseException:
        sys.stdout.write(BUF.getvalue())
        raise
    out_bytes = out.encode("utf-8")
    digest = hashlib.sha256(out_bytes).hexdigest()
    if args.write:
        if failed != 0:
            sys.stderr.write("[REFUSE --write] self-test failed: PASS=%d, FAIL=%d\n" % (passed, failed))
            sys.stdout.write(out)
            sys.exit(1)
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        with open(SUMMARY_OUT, "wb") as f:
            f.write(out_bytes)
        print("[WROTE] %s (%d B, PASS=%d/FAIL=%d, sha256=%s)" % (SUMMARY_OUT, len(out_bytes), passed, failed, digest))
    elif args.check:
        if failed != 0:
            sys.stderr.write("[FAIL --check] self-test failed: PASS=%d, FAIL=%d\n" % (passed, failed))
            sys.exit(1)
        disk = open(SUMMARY_OUT, "rb").read()
        if disk != out_bytes:
            sys.stderr.write("[MISMATCH --check] disk=%s fresh=%s\n" % (hashlib.sha256(disk).hexdigest(), digest))
            sys.exit(2)
        print("[CHECK PASS] %s (%d B, PASS=%d/FAIL=%d, sha256=%s)" % (SUMMARY_OUT, len(out_bytes), passed, failed, digest))
    else:
        sys.stdout.write(out)
        if failed != 0:
            sys.exit(1)


if __name__ == "__main__":
    main()
