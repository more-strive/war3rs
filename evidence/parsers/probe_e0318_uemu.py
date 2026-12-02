#!/usr/bin/env python
# probe_e0318_uemu.py -- 零桥真字节对拍探针：单位状态与属性 native 族（E-0318 / TR-BATTLE §3.3）。
#
# 与 probe_e0318_unit_static.py 同窗配套：静态探针钉住指令流字面，本探针在
# uc_emu32.Machine（x86-32 模拟台）里**按原字节执行** native 实现体，只把下列叶依赖
# 打成钩子桩（桩下标 = 证据 Fn 行 calls 地址；返回约定按被调方自清栈记 argc）：
#   * 句柄门 0x6f1d1550（ecx=handle -> eax=unitobj/0）
#   * 标签门 0x6f037350（ecx=[obj+0xc], edx=[obj+0x10] -> eax=obj/0）
#   * 组门 0x6f1cfb10、地点门 0x6f1d0010
#   * 对象模型助手 0x6f6a0ad0（ecx=unit -> eax=model/0）
#   * 各 native 体内 `call [vt+off]` 的虚槽（桩区 0x40010000+off，ECX/EDX/栈参原样记录）
# CUnit 假对象：+0x00 vtbl、+0x0c 魔数 0x2b61676c、+0x10 标签、+0x20 = 0（ShowUnit/IsUnitPaused
# 系校验条件），字段语义见 docs/evidence/e0318.md。
#
# 断言只认桩调用序列与入参/落点（寄存器、栈参、目标字段），不预设引擎内部语义；
# 输出确定性：无时间戳、无绝对路径，两跑字节同哈希（E-0318 双跑纪律）。
#
# 用法：python -I probe_e0318_uemu.py [Game.dll]   退出码 0=全过；1=有 FAIL。
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

_here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, _here)
import uc_emu32 as U  # noqa: E402  （合成平台；同目录）

GATE = 0x6F1D1550
TAG = 0x6F037350
GROUP_GATE = 0x6F1CFB10
LOC_GATE = 0x6F1D0010
MODEL_HELPER = 0x6F6A0AD0
MAGIC = 0x2B61676C
VT = 0x40010000            # 假对象 vtbl 表基址（表项 -> VTS(off)）
VT_CODE = 0x40011000       # vt 桩代码区（每槽 0xC3；钩子按 VTS(off) 地址注册）
THRASH = 0x40000F00        # 任意非桩返回值里可辨识的哨兵


def VTS(off):
    return VT_CODE + off

# native 入口（E-0318 钉址）
N_SETUNITX = 0x6F1F7C70
N_SETUNITY = 0x6F1F7CD0
N_SETPOS = 0x6F1F7930
N_SETPOSLOC = 0x6F1F7990
N_SETFLY = 0x6F1F7630
N_GETFLY = 0x6F1E61A0
N_VCOLOR = 0x6F1F7BD0
N_GETSTATE = 0x6F1E6600
N_ADDTYPE = 0x6F1FA8F0
N_RMTYPE = 0x6F1FB210
N_CONSTR = 0x6F1FB290
N_ALTICON = 0x6F1FB310
N_EXPLODED = 0x6F1F7480
N_CREEPGUARD = 0x6F1F7450
N_ISPAUSED = 0x6F1E8BC0
N_IGNOREALARM = 0x6F1FAE40
N_ALARMTOGGLED = 0x6F1FAEA0
N_ISSLEEPING = 0x6F1FAF10
N_KILL = 0x6F1EFCD0
N_INVULN = 0x6F1F7690
N_INDICATOR = 0x6F1FA580
N_GETFACING = 0x6F1E6130
N_SETFACING = 0x6F1F74E0
N_FOODMADE = 0x6F1E61C0
N_FOODUSED = 0x6F1E61E0
N_INVSIZE = 0x6F1FAEE0
N_RESETCD = 0x6F1FB270
N_PROPWIN = 0x6F1F79D0
N_ADDSLEEP = 0x6F1FA850
N_WAKEUP = 0x6F1FB590
N_RMBUFFS_EX = 0x6F1FB130
N_GROUPADD = 0x6F1E6910
N_GROUPREMOVE = 0x6F1E6E30
N_TIMEDLIFE = 0x6F1FA950
N_SETCOLOR = 0x6F1F7410
N_SETSCALE = 0x6F1F7A40
N_ACQ = 0x6F1E5F50

EMU_NAMES = [
    "GetUnitAcquireRange", "GetUnitFacing", "GetUnitFlyHeight", "GetUnitFoodMade",
    "GetUnitFoodUsed", "GroupAddUnit", "GroupRemoveUnit", "IsUnitPaused", "KillUnit",
    "SetUnitAnimationByIndex", "SetUnitColor", "SetUnitCreepGuard", "SetUnitExploded",
    "SetUnitFacing", "SetUnitFlyHeight", "SetUnitInvulnerable", "SetUnitPosition",
    "SetUnitPositionLoc", "SetUnitPropWindow", "SetUnitScale", "SetUnitVertexColor",
    "SetUnitX", "SetUnitY", "UnitAddIndicator", "UnitAddSleep", "UnitAddType",
    "UnitIgnoreAlarm", "UnitIgnoreAlarmToggled", "UnitInventorySize", "UnitIsSleeping",
    "UnitRemoveBuffsEx", "UnitRemoveType", "UnitResetCooldown",
    "UnitSetConstructionProgress", "UnitSetUsesAltIcon", "UnitSuspendDecay",
    "UnitWakeUp", "UnitApplyTimedLife",
]


def bits(f):
    return struct.unpack("<I", struct.pack("<f", f))[0]


def fval(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


class Rig:
    def __init__(self, dll):
        self.m = U.Machine(dll)
        m = self.m
        m.mu.mem_map(0x40000000, 0x20000)
        m.w(0x40000000, b"\xc3" * 0x20000)
        self.handlers = {}
        self.order = []
        self.fail = []

        self.obj = m.alloc(0x500)
        self.attr = m.alloc(0x40)
        self.type = m.alloc(0x40)
        self.model = m.alloc(0x40)
        self.player = m.alloc(0x40)
        self.group = m.alloc(0x40)
        self.loc = m.alloc(0x40)
        self.vec = m.alloc(0x40)
        self.f = m.alloc(0x40)

        addrs = set([GATE, TAG, GROUP_GATE, LOC_GATE, MODEL_HELPER])
        for off in range(0, 0x340, 4):
            addrs.add(VTS(off))
        for a in sorted(addrs):
            self._hook(a)
        for off in range(0, 0x340, 4):
            m.w32(VT + off, VTS(off))

    def _hook(self, addr):
        def cb(mm, ab):
            fn = self.handlers.get(addr)
            if fn is None:
                raise U.EmuError("未配置桩 0x%08x（返回 0x%08x）" % (
                    addr, mm.r32(mm.mu.reg_read(U.xr.UC_X86_REG_ESP))))
            return fn(mm, ab)
        self.m.add_func_hook(addr, cb)

    # ---------- 事件记录 ----------
    def log(self, tag, m, ab, argc, eax, extra=None):
        args = m.r32(ab, argc) if argc else []
        self.order.append((tag, m.mu.reg_read(U.xr.UC_X86_REG_ECX) & 0xFFFFFFFF,
                           m.mu.reg_read(U.xr.UC_X86_REG_EDX) & 0xFFFFFFFF,
                           args, eax))
        return args

    def use(self, mapping):
        self.order = []
        for a in mapping:
            self._hook(a)
        self.handlers = dict(mapping)

    def clear(self):
        self.handlers = {}

    # ---------- 假对象 ----------
    def fresh(self, flags5c=0, flags64=0, flags60=0, flags280=0, fly=0.0, typemask=0):
        m = self.m
        m.w(self.obj, b"\0" * 0x500)
        m.w32(self.obj, VT)
        m.w32(self.obj + 0x0C, MAGIC)
        m.w32(self.obj + 0x10, 0x11110000)
        m.w32(self.obj + 0x30, self.type)
        m.w32(self.obj + 0x5C, flags5c)
        m.w32(self.obj + 0x60, flags60)
        m.w32(self.obj + 0x64, flags64)
        m.w32(self.obj + 0x248, typemask)
        m.w32(self.obj + 0x280, flags280)
        m.wf(self.obj + 0x208, fly)
        m.w(self.attr, b"\0" * 0x40)
        m.w32(self.attr, VT)
        m.w32(self.model, VT)
        return self.obj

    def gate(self):
        obj = self.obj

        def fn(m, ab):
            h = m.mu.reg_read(U.xr.UC_X86_REG_ECX)
            self.log("gate", m, ab, 0, obj if h else 0)
            return 0, obj if h else 0
        return fn

    def tag(self):
        obj = self.obj

        def fn(m, ab):
            self.log("tag", m, ab, 0, obj)
            return 0, obj
        return fn

    def vt(self, off, tag, argc, eax, extra=None):
        def fn(m, ab):
            self.log(tag, m, ab, argc, eax, extra)
            return argc, eax
        return fn

    def fn(self, tag, argc, eax, hook=None):
        def f(m, ab):
            if hook is not None:
                hook(m, ab)
            self.log(tag, m, ab, argc, eax)
            return argc, eax
        return f

    def call(self, entry, args):
        return self.m.call(entry, args)[0]

    def stubs(self, base):
        s = {GATE: self.gate(), TAG: self.tag()}
        s.update(base)
        return s


def assert_checks(checks, out):
    ok = 0
    for name, cond in checks:
        out.append("  %-46s %s" % (name, "PASS" if cond else "FAIL"))
        ok += 1 if cond else 0
    return ok, len(checks)


def t01_setunitx(r, out):
    r.fresh()
    xp = r.f
    r.m.wf(xp, 12.5)
    seq = []

    def b8(m, ab):
        n = len([o for o in seq if o == "b8"])
        seq.append("b8")
        if n == 0:
            p = m.r32(ab)
            m.wf(p, 1.0, 7.0, 9.0)
            r.log("b8#0", m, ab, 1, 0xB8A)
            return 1, 0xB8A
        r.log("b8#1", m, ab, 0, 0x5678)
        return 0, 0x5678
    got = {}

    def b630(m, ab):
        p = m.r32(ab)
        got["vec"] = m.rf(p, 3)
        r.log("b630", m, ab, 1, 0)
        return 1, 0
    r.use(r.stubs({VTS(0xB8): b8,
                   0x6F03B720: r.fn("b720", 0, 0),
                   0x6F03B630: b630}))
    r.call(N_SETUNITX, (1, xp))
    o = [x[0] for x in r.order if x[0] != "gate"]
    out.append("T01 SetUnitX")
    return assert_checks([
        ("顺序 b8->b720->b8->b630", o == ["b8#0", "b720", "b8#1", "b630"]),
        ("b8 第二跳 ecx==unit", [x for x in r.order if x[0] == "b8#1"][0][1] == r.obj),
        ("b630 ecx==b8#1 返回值", [x for x in r.order if x[0] == "b630"][0][1] == 0x5678),
        ("向量 x=12.5", got.get("vec", [0, 0, 0])[0] == 12.5),
        ("向量 y=首跳写出值 7.0", got.get("vec", [0, 0, 0])[1] == 7.0),
        ("向量 z=0.0", got.get("vec", [0, 0, 0])[2] == 0.0),
        ("无中断 0x6f662cc0 / 无 vt+0x180", not any(x[0] in ("int", "v180") for x in r.order)),
    ], out)


def t02_setunity(r, out):
    r.fresh()
    yp = r.f
    r.m.wf(yp, 23.75)
    seq = []

    def b8(m, ab):
        n = len([o for o in seq if o == "b8"])
        seq.append("b8")
        if n == 0:
            p = m.r32(ab)
            m.wf(p, 5.0, -1.0, -2.0)
            r.log("b8#0", m, ab, 1, 0xB8A)
            return 1, 0xB8A
        r.log("b8#1", m, ab, 0, 0x5678)
        return 0, 0x5678
    got = {}

    def b630(m, ab):
        p = m.r32(ab)
        got["vec"] = m.rf(p, 3)
        r.log("b630", m, ab, 1, 0)
        return 1, 0
    r.use(r.stubs({VTS(0xB8): b8, 0x6F03B720: r.fn("b720", 0, 0), 0x6F03B630: b630}))
    r.call(N_SETUNITY, (1, yp))
    out.append("T02 SetUnitY")
    return assert_checks([
        ("向量 x=首跳写出值 5.0", got.get("vec", [0, 0, 0])[0] == 5.0),
        ("向量 y=23.75", got.get("vec", [0, 0, 0])[1] == 23.75),
        ("向量 z=0.0", got.get("vec", [0, 0, 0])[2] == 0.0),
        ("无中断 / 无 vt+0x180", not any(x[0] in ("int", "v180") for x in r.order)),
    ], out)


def t03_setposition(r, out):
    r.fresh()
    xp = r.m.alloc(4)
    yp = r.m.alloc(4)
    r.m.wf(xp, 12.5)
    r.m.wf(yp, -7.25)
    got = {}

    def v180(m, ab):
        args = m.r32(ab, 10)
        got["args"] = args
        got["fx"] = m.rf(args[0], 1)[0]
        got["fy"] = m.rf(args[1], 1)[0]
        r.log("v180", m, ab, 10, 0)
        return 10, 0
    r.use(r.stubs({0x6F662CC0: r.fn("int", 1, 0), VTS(0x180): v180}))
    r.call(N_SETPOS, (1, xp, yp))
    o = [x[0] for x in r.order if x[0] != "gate"]
    a = got.get("args", [])
    out.append("T03 SetUnitPosition")
    return assert_checks([
        ("顺序 中断->vt+0x180", o == ["int", "v180"]),
        ("中断实参=1", [x for x in r.order if x[0] == "int"][0][3] == [1]),
        ("vt+0x180 十实参", len(a) == 10),
        ("实参1=x 指针", got.get("fx") == 12.5),
        ("实参2=y 指针", got.get("fy") == -7.25),
        ("实参3-10 = 1,1,-1,0,0,0,-1,0",
         a[2:] == [1, 1, 0xFFFFFFFF, 0, 0, 0, 0xFFFFFFFF, 0]),
        ("不走 vt+0xb8/0x6f03b630", not any(x[0].startswith("b8") for x in r.order)),
    ], out)


def t04_setpositionloc(r, out):
    r.fresh()
    r.m.wf(r.loc + 0x24, 1.5)
    r.m.wf(r.loc + 0x28, 2.5)
    got = {}

    def v180(m, ab):
        args = m.r32(ab, 10)
        got["fx"] = m.rf(args[0], 1)[0]
        got["fy"] = m.rf(args[1], 1)[0]
        r.log("v180", m, ab, 10, 0)
        return 10, 0
    r.use(r.stubs({LOC_GATE: r.fn("loc", 0, r.loc),
                   0x6F662CC0: r.fn("int", 1, 0),
                   VTS(0x180): v180}))
    r.call(N_SETPOSLOC, (1, 0x1234))
    out.append("T04 SetUnitPositionLoc")
    return assert_checks([
        ("地点对象实参=0x1234", [x for x in r.order if x[0] == "loc"][0][1] == 0x1234),
        ("x 取自 +0x24 = 1.5", got.get("fx") == 1.5),
        ("y 取自 +0x28 = 2.5", got.get("fy") == 2.5),
        ("委派 SetUnitPosition（先中断后 0x180）",
         [x[0] for x in r.order if x[0] in ("int", "v180")] == ["int", "v180"]),
    ], out)


def t05_setflyheight(r, out):
    r.fresh()
    h = r.m.alloc(4)
    rate = r.m.alloc(4)
    r.m.wf(rate, 0.5)
    got = {}

    def af(m, ab):
        args = m.r32(ab, 4)
        got["args"] = args
        got["h"] = m.rf(args[1], 1)[0]
        return 4, 0
    r.use(r.stubs({0x6F67AF50: af}))
    r.m.wf(h, 2.5)
    r.call(N_SETFLY, (1, h, rate))
    pos = got.get("args", [])
    pos_h = got.get("h")
    r.order = []
    r.m.wf(h, 0.0)
    r.call(N_SETFLY, (1, h, rate))
    neg = got.get("args", [])
    const = r.m.rf(0x6FB5939C, 1)[0]
    out.append("T05 SetUnitFlyHeight")
    return assert_checks([
        ("正高度四实参", len(pos) == 4),
        ("实参4 选择子=1", pos[3:] == [1]),
        ("正高度走 height 指针", pos_h == 2.5),
        ("rate 指针透传", pos[2] == rate if len(pos) > 2 else False),
        ("<=0 高度走 0x6fb5939c 常量", len(neg) > 1 and neg[1] == 0x6FB5939C),
        ("常量值=0.01（板载字面）", abs(const - 0.01) < 1e-6),
    ], out)


def t06_getflyheight(r, out):
    r.fresh(fly=34.5)
    r.use(r.stubs({}))
    e1 = r.call(N_GETFLY, (1,))
    e2 = r.call(N_GETFLY, (0,))
    out.append("T06 GetUnitFlyHeight")
    return assert_checks([
        ("有效句柄 = +0x208 = 34.5", fval(e1) == 34.5),
        ("空句柄 = 0.0f", e2 == 0),
    ], out)


def t07_vertexcolor(r, out):
    r.fresh()
    calls = []

    def b4(m, ab):
        calls.append((m.mu.reg_read(U.xr.UC_X86_REG_ECX) & 0xFFFFFFFF, m.r32(ab, 0)))
        return 0, 0
    r.use(r.stubs({MODEL_HELPER: r.fn("model", 0, VT),
                   VTS(0xB4): b4}))
    r.call(N_VCOLOR, (1, 10, 20, 30, 40))
    v1 = r.m.r32(r.obj + 0x2D4)
    r.call(N_VCOLOR, (1, 0xFFFFFFFF, 300, 256, 0))
    v2 = r.m.r32(r.obj + 0x2D4)
    out.append("T07 SetUnitVertexColor")
    return assert_checks([
        ("(10,20,30,40) -> ARGB 0x280a141e", v1 == 0x280A141E),
        ("(-1,300,256,0) 负->0 超->255 -> 0x0000ffff", v2 == 0x0000FFFF),
        ("写后 tail vt+0xb4 ecx=unit", len(calls) == 2 and calls[0][0] == r.obj),
    ], out)


def t08_getstate(r, out):
    r.fresh()
    st = r.m.alloc(4)
    r.m.wf(st, 42.0)
    got = {}

    def conv(m, ab):
        args = m.r32(ab, 2)
        got.setdefault("states", []).append(args[1])
        m.wf(args[0], 42.0)
        return 2, args[0]
    r.use(r.stubs({0x6F669B40: conv}))
    e2 = r.call(N_GETSTATE, (1, 2))
    e3 = r.call(N_GETSTATE, (1, 3))
    e4 = r.call(N_GETSTATE, (1, 4))
    en = r.call(N_GETSTATE, (1, 0xFFFFFFFF))
    e0 = r.call(N_GETSTATE, (0, 0))
    out.append("T08 GetUnitState")
    return assert_checks([
        ("state2 转换链 -> 42.0", fval(e2) == 42.0),
        ("state3 转换链 -> 42.0", fval(e3) == 42.0),
        ("state4 短路 0.0f", e4 == 0),
        ("state-1 短路 0.0f", en == 0),
        ("空句柄 0.0f", e0 == 0),
        ("转换器只收到 state 2/3", got.get("states") == [2, 3]),
    ], out)


def t09_addremove_type(r, out):
    r.fresh()
    r.use(r.stubs({}))
    a15 = r.call(N_ADDTYPE, (1, 15))
    m15 = r.m.r32(r.obj + 0x248)
    a20 = r.call(N_ADDTYPE, (1, 20))
    m20 = r.m.r32(r.obj + 0x248)
    a11 = r.call(N_ADDTYPE, (1, 11))
    m11 = r.m.r32(r.obj + 0x248)
    a21 = r.call(N_ADDTYPE, (1, 21))
    rm = r.call(N_RMTYPE, (1, 15))
    m2 = r.m.r32(r.obj + 0x248)
    nul = r.call(N_ADDTYPE, (0, 15))
    out.append("T09 UnitAddType/UnitRemoveType")
    return assert_checks([
        ("add 15 -> 返回1 掩码|8", a15 == 1 and m15 == 0x8),
        ("add 20 -> 掩码|0x800", a20 == 1 and m20 == 0x808),
        ("add 11 -> 返回0 掩码不变", a11 == 0 and m11 == 0x808),
        ("add 21 -> 越界返回0", a21 == 0),
        ("remove 15 -> 掩码清 8", rm == 1 and m2 == 0x800),
        ("空句柄 -> 0", nul == 0),
    ], out)


def t10_construction(r, out):
    r.fresh()
    got = []

    def cb(m, ab):
        a = m.r32(ab, 1)[0]
        got.append(a)
        return 1, 0
    r.use(r.stubs({0x6F471810: cb}))
    r.call(N_CONSTR, (1, 0xFFFFFFFF))
    r.call(N_CONSTR, (1, 150))
    r.call(N_CONSTR, (1, 50))
    r.call(N_CONSTR, (1, 0))
    r.call(N_CONSTR, (0, 77))
    out.append("T10 UnitSetConstructionProgress")
    return assert_checks([
        ("-1 -> 100", got[0:1] == [100]),
        ("150 -> 100", got[1:2] == [100]),
        ("50 -> 50", got[2:3] == [50]),
        ("0 -> 0", got[3:4] == [0]),
        ("空句柄不调用", len(got) == 4),
    ], out)


def t11_flags(r, out):
    r.fresh()
    r.use(r.stubs({}))
    r.call(N_ALTICON, (1, 1))
    f1 = r.m.r32(r.obj + 0x280)
    r.call(N_ALTICON, (1, 0))
    f2 = r.m.r32(r.obj + 0x280)
    r.call(N_EXPLODED, (1, 1))
    f3 = r.m.r32(r.obj + 0x5C)
    r.call(N_EXPLODED, (1, 0))
    f4 = r.m.r32(r.obj + 0x5C)
    r.call(N_CREEPGUARD, (1, 1))
    f5 = r.m.r32(r.obj + 0x60)
    r.call(N_CREEPGUARD, (1, 0))
    f6 = r.m.r32(r.obj + 0x60)
    out.append("T11 UnitSetUsesAltIcon/SetUnitExploded/SetUnitCreepGuard")
    return assert_checks([
        ("AltIcon true -> +0x280|0x200", f1 == 0x200),
        ("AltIcon false -> 清", f2 == 0),
        ("Exploded true -> +0x5c|0x2000", f3 == 0x2000),
        ("Exploded false -> 清", f4 == 0),
        ("CreepGuard true -> +0x60|4", f5 == 4),
        ("CreepGuard false -> 清", f6 == 0),
    ], out)


def t12_ispaused(r, out):
    r.fresh(flags5c=0x200000)
    r.use(r.stubs({}))
    e1 = r.call(N_ISPAUSED, (1,))
    r.fresh(flags5c=0)
    e2 = r.call(N_ISPAUSED, (1,))
    e0 = r.call(N_ISPAUSED, (0,))
    out.append("T12 IsUnitPaused")
    return assert_checks([
        ("+0x5c bit21 -> 1", e1 == 1),
        ("无位 -> 0", e2 == 0),
        ("空句柄 -> 0", e0 == 0),
    ], out)


def t13_ignorealarm(r, out):
    r.fresh()
    r.use(r.stubs({
        0x6F3F7EF0: r.fn("attrq", 4, 0xDEAD),
        0x6F46F440: r.fn("attrget", 1, r.attr),
    }))

    def attrq(m, ab):
        args = m.r32(ab, 4)
        r.log("attrq", m, ab, 4, 0xDEAD)
        return 4, 0xDEAD
    r.use(r.stubs({0x6F3F7EF0: attrq,
                   0x6F46F440: r.fn("attrget", 1, r.attr)}))
    e1 = r.call(N_IGNOREALARM, (1, 1))
    b1 = r.m.r32(r.attr + 0x20)
    e2 = r.call(N_ALARMTOGGLED, (1,))
    e3 = r.call(N_IGNOREALARM, (1, 0))
    b3 = r.m.r32(r.attr + 0x20)
    e4 = r.call(N_ALARMTOGGLED, (1,))
    q = [x for x in r.order if x[0] == "attrq"]
    out.append("T13 UnitIgnoreAlarm/UnitIgnoreAlarmToggled")
    return assert_checks([
        ("属性查询四实参 = 0,0,1,1", len(q) > 0 and q[0][3] == [0, 0, 1, 1]),
        ("true -> 返回1 且 +0x20 bit7", e1 == 1 and b1 == 0x80),
        ("Toggled -> 1", e2 == 1),
        ("false -> 清 bit7", e3 == 1 and b3 == 0),
        ("Toggled -> 0", e4 == 0),
    ], out)


def t14_sleep(r, out):
    r.fresh()
    got = []

    def slp(m, ab):
        got.append(m.r32(ab, 4))
        return 4, 0xBEEF
    r.use(r.stubs({0x6F4F7B30: slp,
                   0x6F46F440: r.fn("attrget", 1, r.attr)}))
    e1 = r.call(N_ISSLEEPING, (1,))
    r.m.w32(r.attr + 0x20, 0x80)
    e2 = r.call(N_ISSLEEPING, (1,))
    r.use(r.stubs({0x6F4F7B30: slp,
                   0x6F46F440: r.fn("attrget", 1, r.attr),
                   VTS(0x300): r.vt(0x300, "v300", 2, 0)}))
    r.m.w32(r.attr + 0x20, 0)
    r.call(N_WAKEUP, (1,))
    wk = [x for x in r.order if x[0] == "v300"]
    out.append("T14 UnitIsSleeping/UnitWakeUp")
    return assert_checks([
        ("睡眠查询实参 = 1,0,1,1", got[0] == [1, 0, 1, 1]),
        ("+0x20 bit7=0 -> 0", e1 == 0),
        ("+0x20 bit7=1 -> 1", e2 == 1),
        ("WakeUp 走 vt+0x300 实参 [1,0]", len(wk) == 1 and wk[0][3] == [1, 0]),
    ], out)


def t15_kill_invuln(r, out):
    r.fresh()
    r.use(r.stubs({VTS(0x124): r.vt(0x124, "v124", 1, 0),
                   VTS(0xA8): r.vt(0xA8, "va8", 1, 0)}))
    r.call(N_KILL, (1,))
    k = [x for x in r.order if x[0] == "v124"]
    r.order = []
    r.call(N_KILL, (0,))
    kn = [x for x in r.order if x[0] == "v124"]
    r.order = []
    r.call(N_INVULN, (1, 1))
    r.use(r.stubs({VTS(0xA8): r.vt(0xA8, "va8", 1, 0)}))
    r.order = []
    r.call(N_INVULN, (1, 0))
    va = [x for x in r.order if x[0] == "va8"]
    out.append("T15 KillUnit/SetUnitInvulnerable")
    return assert_checks([
        ("Kill -> vt+0x124 一实参且指向 0.0f", len(k) == 1 and fval(r.m.r32(k[0][3][0])) == 0.0),
        ("空句柄不调用", len(kn) == 0),
        ("Invuln -> vt+0xa8 ecx=unit", len(va) == 1 and va[0][1] == r.obj),
        ("Invuln false 实参=0", va[0][3] == [0]),
    ], out)


def t16_indicator(r, out):
    r.fresh()
    got = {}

    def add(m, ab):
        a = m.r32(ab, 3)
        got["arg"] = m.r32(a[2])
        r.log("0x6f364120", m, ab, 3, 0)
        return 3, 0
    r.use(r.stubs({0x6F34F3A0: r.fn("f3a0", 0, r.model),
                   0x6F364120: add}))
    r.call(N_INDICATOR, (1, 10, 20, 30, 40))
    call = [x for x in r.order if x[0] == "f3a0"]
    call2 = [x for x in r.order if x[0] == "0x6f364120"]
    out.append("T16 UnitAddIndicator")
    return assert_checks([
        ("0x6f34f3a0 ecx=1 edx=0", call[0][1] == 1 and call[0][2] == 0),
        ("0x6f364120 三实参", len(call2) == 1 and len(call2[0][3]) == 3),
        ("实参1=unit 实参2=0", call2[0][3][0] == r.obj and call2[0][3][1] == 0),
        ("ARGB=(10,20,30,40)->0x280a141e", got.get("arg") == 0x280A141E),
        ("ecx=[模型+0x3bc]", call2[0][1] == r.m.r32(r.model + 0x3BC)),
    ], out)


def t17_facing(r, out):
    r.fresh()
    r.m.wf(r.loc, 1.0)
    got = {}

    def mo18(m, ab):
        p = m.r32(ab)
        return 1, p

    def conv(m, ab):
        c = m.r32(ab, 1)
        got.setdefault("conv", []).append(
            (m.mu.reg_read(U.xr.UC_X86_REG_ECX) & 0xFFFFFFFF,
             m.mu.reg_read(U.xr.UC_X86_REG_EDX) & 0xFFFFFFFF, c[0]))
        r.log("conv", m, ab, 1, 0)
        return 1, 0
    r.use(r.stubs({VTS(0xB8): r.vt(0xB8, "b8", 1, r.model),
                   VTS(0x1C): r.vt(0x1C, "v1c", 1, bits(1.0)),
                   0x6F0527E0: conv}))
    r.m.wf(r.f, 1.0)
    r.call(N_GETFACING, (1,))
    gf = [x for x in r.order if x[0] == "conv"]

    def setconv(m, ab):
        c = m.r32(ab, 1)
        p = m.mu.reg_read(U.xr.UC_X86_REG_ECX) & 0xFFFFFFFF
        m.wf(p, 1.5707963)
        got["deg2rad"] = (m.mu.reg_read(U.xr.UC_X86_REG_EDX) & 0xFFFFFFFF, c[0])
        return 1, 0
    r.use(r.stubs({VTS(0xB8): r.vt(0xB8, "b8", 0, r.model),
                   0x6F0527E0: setconv,
                   0x6F03D5C0: r.fn("d5c0", 2, 0)}))
    r.order = []
    r.call(N_SETFACING, (1, bits(90.0)))
    dz = got.get("deg2rad", (0, 0))
    d5 = [x for x in r.order if x[0] == "d5c0"]
    out.append("T17 GetUnitFacing/SetUnitFacing")
    return assert_checks([
        ("GetFacing: vt+0xb8 后 vt+0x1c 取角", len(gf) == 1),
        ("GetFacing: 转换 edx=1.0f 常量=RAD2DEG", len(gf) == 1 and gf[0][2] == bits(1.0) and gf[0][3] == [0x6FB59460]),
        ("SetFacing: 转换 edx=90.0f 常量=DEG2RAD", dz == (bits(90.0), 0x6FB5943C)),
        ("SetFacing: 0x6f03d5c0 两实参 ecx=MOVER", len(d5) == 1 and d5[0][1] == r.model and len(d5[0][3]) == 2),
    ], out)


def t18_food(r, out):
    r.fresh()
    r.use(r.stubs({0x6F662900: r.fn("made", 0, 2),
                   0x6F662960: r.fn("used", 0, 3)}))
    e1 = r.call(N_FOODMADE, (1,))
    e2 = r.call(N_FOODUSED, (1,))
    made = [x for x in r.order if x[0] == "made"]
    e3 = r.call(N_FOODMADE, (0,))
    out.append("T18 GetUnitFoodMade/GetUnitFoodUsed")
    return assert_checks([
        ("FoodMade -> 2", e1 == 2),
        ("FoodUsed -> 3", e2 == 3),
        ("尾跳 ecx=[unit+0x30] 型别对象", len(made) == 1 and made[0][1] == r.type),
        ("空句柄 -> eax 原值（不跳）", e3 == 0),
    ], out)


def t19_invsize_resetcd(r, out):
    r.fresh()
    r.use(r.stubs({0x6F6518D0: r.fn("pred", 0, 7),
                   0x6F66DFE0: r.fn("size", 0, 6),
                   0x6F471690: r.fn("reset", 0, 0)}))
    e1 = r.call(N_INVSIZE, (1,))
    e2 = r.call(N_INVSIZE, (0,))
    r.order = []
    r.call(N_RESETCD, (1,))
    rs = [x for x in r.order if x[0] == "reset"]
    out.append("T19 UnitInventorySize/UnitResetCooldown")
    return assert_checks([
        ("前置 0x6f6518d0 通过 -> 尾跳 -> 6", e1 == 6),
        ("空句柄 -> 0", e2 == 0),
        ("冷却尾跳 ecx=unit", len(rs) == 1 and rs[0][1] == r.obj),
    ], out)


def t20_propwindow(r, out):
    r.fresh()
    r.use(r.stubs({VTS(0xC4): r.vt(0xC4, "vc4", 1, 0)}))
    r.call(N_PROPWIN, (1, bits(10.0)))
    v = [x for x in r.order if x[0] == "vc4"]
    out.append("T20 SetUnitPropWindow")
    return assert_checks([
        ("vt+0xc4 ecx=unit", len(v) == 1 and v[0][1] == r.obj),
        ("实参 = 10.0f 位型", len(v) == 1 and v[0][3] == [bits(10.0)]),
    ], out)


def t21_sleep_add(r, out):
    r.fresh()
    ret = {"attr": r.attr}

    def attrget(m, ab):
        return 1, ret["attr"]
    r.use(r.stubs({0x6F4F7900: r.fn("can", 4, 0xCAFE),
                   0x6F46F440: attrget,
                   0x6F471160: r.fn("sleepadd", 1, 0),
                   0x6F4E3A00: r.fn("tail", 0, 0)}))
    r.call(N_ADDSLEEP, (1, 0))
    sa = [x for x in r.order if x[0] == "sleepadd"]
    can1 = [x for x in r.order if x[0] == "can"]
    r.order = []
    r.call(N_ADDSLEEP, (1, 1))
    skip = [x for x in r.order if x[0] in ("sleepadd", "tail")]
    ret["attr"] = 0
    r.order = []
    r.call(N_ADDSLEEP, (1, 1))
    tl = [x for x in r.order if x[0] == "tail"]
    out.append("T21 UnitAddSleep")
    return assert_checks([
        ("Can 查询四实参 = 0,0,1,1", len(can1) > 0 and can1[0][3] == [0, 0, 1, 1]),
        ("存量标志 0 且属性对象非空 -> 0x6f471160(属性)", len(sa) == 1 and sa[0][3] == [r.attr]),
        ("存量标志 1 且属性非空 -> 两者皆无", len(skip) == 0),
        ("属性为空 -> 尾跳 0x6f4e3a00", len(tl) == 1),
    ], out)


def t22_rmbuffex(r, out):
    r.fresh()
    r.use(r.stubs({0x6F4713D0: r.fn("rmbuff", 9, 0)}))
    args = (1, 11, 12, 13, 14, 15, 16, 17, 18)
    r.call(N_RMBUFFS_EX, args)
    c = [x for x in r.order if x[0] == "rmbuff"]
    out.append("T22 UnitRemoveBuffsEx")
    return assert_checks([
        ("九实参 ecx=unit", len(c) == 1 and c[0][1] == r.obj and len(c[0][3]) == 9),
        ("栈序 d,c,e,f,g,a,b,0,1", len(c) == 1 and c[0][3] == [14, 13, 15, 16, 17, 11, 12, 0, 1]),
    ], out)


def t23_group(r, out):
    r.fresh()
    r.use(r.stubs({GROUP_GATE: r.fn("ggate", 0, r.group),
                   0x6F209EF0: r.fn("gadd", 1, 0),
                   0x6F2270F0: r.fn("grm", 1, 0)}))
    r.call(N_GROUPADD, (1, 1))
    ga = [x for x in r.order if x[0] == "gadd"]
    r.order = []
    r.call(N_GROUPREMOVE, (1, 1))
    gr = [x for x in r.order if x[0] == "grm"]
    n = len(r.order)
    r.call(N_GROUPADD, (1, 0))
    out.append("T23 GroupAddUnit/GroupRemoveUnit")
    return assert_checks([
        ("Add: 组门->单位门->0x6f209ef0(unit)", len(ga) == 1 and ga[0][1] == r.group and ga[0][3] == [r.obj]),
        ("Remove: 0x6f2270f0(unit)", len(gr) == 1 and gr[0][1] == r.group and gr[0][3] == [r.obj]),
        ("空单位不调用", len([x for x in r.order[n:] if x[0] in ("gadd", "grm")]) == 0),
    ], out)


def t24_timedlife(r, out):
    r.fresh(flags64=0x200)
    r.m.w32(0x6FBE4238, 0x0C0DE000)
    r.use(r.stubs({0x6F46E1F0: r.fn("bind", 2, 0),
                   VTS(0xEC): r.vt(0xEC, "vec", 0, 3),
                   0x6F1C3330: r.fn("pid", 1, r.player),
                   0x6F662960: r.fn("food", 0, 2),
                   0x6F23DAC0: r.fn("adj", 1, 0)}))
    r.call(N_TIMEDLIFE, (1, bits(5.0), 0x12345678))
    bind = [x for x in r.order if x[0] == "bind"]
    fin = [x for x in r.order if x[0] in ("vec", "pid", "food", "adj")]
    flags = r.m.r32(r.obj + 0x64)
    r.order = []
    r.fresh(flags64=0)
    r.use(r.stubs({0x6F46E1F0: r.fn("bind", 2, 0)}))
    r.call(N_TIMEDLIFE, (1, bits(5.0), 0x12345678))
    none = [x for x in r.order if x[0] in ("vec", "pid", "food", "adj")]
    out.append("T24 UnitApplyTimedLife（Timer 桶邻接，140 外）")
    return assert_checks([
        ("绑定 0x6f46e1f0 收 (时长, 缓冲类型)", len(bind) == 1 and bind[0][3] == [bits(5.0), 0x12345678]),
        ("0x200 分支: 取主子=3 -> pid(3)", any(x[0] == "pid" and x[3] == [3] for x in fin)),
        ("费用回调实参 = -2", any(x[0] == "adj" and x[3] == [0xFFFFFFFE] for x in fin)),
        ("清 +0x64 的 0x300", flags == 0),
        ("无 0x200 位则短路", len(none) == 0),
    ], out)


def t25_setcolor(r, out):
    r.fresh()
    r.use(r.stubs({VTS(0x64): r.vt(0x64, "vc64", 1, 0x77),
                   0x6F6A1200: r.fn("apply", 1, 0),
                   0x6F3599B0: r.fn("tail", 0, 0)}))
    r.call(N_SETCOLOR, (1, 5))
    c = [x for x in r.order if x[0] == "vc64"]
    a = [x for x in r.order if x[0] == "apply"]
    t = [x for x in r.order if x[0] == "tail"]
    out.append("T25 SetUnitColor")
    return assert_checks([
        ("vt+0x64(5) -> 0x77", len(c) == 1 and c[0][3] == [5]),
        ("0x6f6a1200(0x77)", len(a) == 1 and a[0][3] == [0x77]),
        ("尾跳 0x6f3599b0 ecx=unit edx=1", len(t) == 1 and t[0][1] == r.obj and t[0][2] == 1),
    ], out)


def t26_setscale(r, out):
    r.fresh()
    sp = r.m.alloc(4)
    r.m.wf(sp, 2.0)
    r.use(r.stubs({MODEL_HELPER: r.fn("model", 0, r.model),
                   0x6F18ED50: r.fn("scale", 1, 0)}))
    r.call(N_SETSCALE, (1, sp, 0, 0))
    sc = [x for x in r.order if x[0] == "scale"]
    out.append("T26 SetUnitScale")
    return assert_checks([
        ("0x6f18ed50 ecx=model edx=2", len(sc) == 1 and sc[0][1] == r.model and sc[0][2] == 2),
        ("单栈实参 = 2.0f 位型", len(sc) == 1 and sc[0][3] == [bits(2.0)]),
    ], out)


def t27_acquire(r, out):
    r.fresh()

    def acq(m, ab):
        p = m.r32(ab)
        m.wf(p, 500.0)
        r.log("acq", m, ab, 1, p)
        return 1, p
    r.use(r.stubs({0x6F666A20: acq}))
    e = r.call(N_ACQ, (1,))
    a = [x for x in r.order if x[0] == "acq"]
    out.append("T27 GetUnitAcquireRange")
    return assert_checks([
        ("0x6f666a20 一出参", len(a) == 1 and len(a[0][3]) == 1),
        ("返回 *出参 = 500.0", fval(e) == 500.0),
    ], out)


TESTS = [t01_setunitx, t02_setunity, t03_setposition, t04_setpositionloc,
         t05_setflyheight, t06_getflyheight, t07_vertexcolor, t08_getstate,
         t09_addremove_type, t10_construction, t11_flags, t12_ispaused,
         t13_ignorealarm, t14_sleep, t15_kill_invuln, t16_indicator,
         t17_facing, t18_food, t19_invsize_resetcd, t20_propwindow,
         t21_sleep_add, t22_rmbuffex, t23_group, t24_timedlife,
         t25_setcolor, t26_setscale, t27_acquire]


def main(argv):
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    dll = argv[1] if len(argv) > 1 else os.path.join(root, "testdata/WarcraftIIIFrozenThrone/Game.dll")
    data = open(dll, "rb").read()
    out = []
    out.append("probe_e0318_uemu -- 单位状态与属性 native 真字节对拍（零桥）")
    out.append("Game.dll sha256=%s size=%d" % (hashlib.sha256(data).hexdigest(), len(data)))
    emu_sha = hashlib.sha1("\n".join(sorted(EMU_NAMES)).encode()).hexdigest()
    out.append("对拍名表 %d 名 sha1=%s" % (len(EMU_NAMES), emu_sha))

    rig = Rig(dll)
    ok = total = 0
    for t in TESTS:
        try:
            o, n = t(rig, out)
        except U.EmuError as ex:
            out.append("  %-46s FAIL（模拟异常: %s）" % (t.__name__, ex))
            o, n = 0, 1
        ok += o
        total += n
    out.append("-- 断言 %d/%d PASS；对拍名表 %d 名 sha1=%s" % (ok, total, len(EMU_NAMES), emu_sha))
    body = "\n".join(out)
    print(body)
    print("-- 输出 sha256=%s" % hashlib.sha256((body + "\n").encode()).hexdigest())
    return 0 if ok == total else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
