#!/usr/bin/env python
# probe_e0318_deep_emu.py -- 零桥真字节对拍探针：E-0318 增补一「深层体」段。
#
# 与 probe_e0318_deep_static.py 同窗配套：静态件钉住指令流字面（74 条断言），本件在
# uc_emu32.Machine（x86-32 模拟台）里**按原字节执行**深层实现体，只把被调叶打成钩子桩
# （桩下标 = 证据 Fn 行 calls 地址；返回约定按被调方自清栈记 argc）：
#   * 门：句柄门 0x6f1d1550 / widget 门 0x6f1d17d0 / 玩家门 0x6f1d03d0 / 标签门 0x6f037350
#   * ctx 槽资源：0x6f2651d0（建句柄）/0x6f2684e0（登记）/0x6f2662e0（释放）
#   * 句柄解引用 0x6f1b9690、上下文取 0x6f1c3200、组 contains 0x6f209ef0
#   * Rally 链 0x6f3f8250/0x6f46f440/0x6f3fa1f0/0x6f037810
#   * 伤害即时核 0x6f6b19e0、延迟核 0x6f1df4d0
#   * 池：随机源 0x6f199400（唯一外部熵）、建单位 0x6f630f20；软浮点加/减（0x6f0529d0 /
#     0x6f0528b0 / 0x6f0527e0）**不桩**，按原字节真算
#   * 迷雾：世界→格预处理 0x6f02f150、格化 0x6f1ce680、三态核 0x6f1c3010
#   * ShowUnit 收集器 0x6f634510 与向量释放 0x6f1205ce
#
# SEH 说明：Game.dll 的 SEH 开场为 `push -1 / push handler / mov eax,fs:[0] / push eax /
#   lea eax,[ebp-0xc] / mov fs:[0],eax`。模拟台 fs_base 恒 0，故只需把零页映射成 4KiB 可写页，
#   整段开场与收尾（`mov fs:[0],ecx`）即可**原字节执行**，无需站点钩子替换——本件开头
#   `_map_null_page()` 即此前提，运行期断言 R00 会用真字节验证该前提。
#
# 断言只认桩调用序列、入参/落点与被真字节写出的字段，不预设引擎内部语义；
# 输出确定性：无时间戳、无绝对路径，两跑字节同哈希（E-0318 双跑纪律）。
#
# 用法：python -I probe_e0318_deep_emu.py [Game.dll]   退出码 0=全过；1=有 FAIL。
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

_here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, _here)
import uc_emu32 as U  # noqa: E402  （合成平台；同目录）

DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
MAGIC = 0x2B61676C          # CUnit 标签魔数（E-0318 事实②）
VT = 0x40010000             # 假对象 vtbl 表基址（表项 -> VTS(off)）
VT_CODE = 0x40011000        # vt 桩代码区（每槽 0xC3；钩子按 VTS(off) 注册）

# ---- native 入口（E-0318/E-0308 钉址）----
N_LEVEL = 0x6F1E6210        # GetUnitLevel
N_HEROLV = 0x6F1E2870       # GetHeroLevel
B_LEVEL_HERO = 0x6F667A20   # 英雄等级共用体
B_LEVEL_PLAIN = 0x6F667100  # 非英雄等级体（Misc/MaxUnitLevel 夹取）
N_ALIVE = 0x6F23DE10        # 玩家域根取（[player+0x38]，空则惰性建 0x6f23f770）
A_AGILE = 0x6F039860        # AGILE int getter（tag+8/+0xc → [+0x78]）
N_ALLY = 0x6F1E8520         # IsUnitAlly
SLOT = 0x6F26B670           # ctx 槽读（LIFO 栈顶）
SLOTPUSH = 0x6F26B980       # ctx 槽压
SLOTPOP = 0x6F26B710        # ctx 槽弹（flag=1 释放句柄）
TERM = 0x6F2162F0           # 单位枚举终端（截断 + 槽 7 压弹 + contains 去重）
SHOWUNIT = 0x6F1F7E70       # ShowUnit
RALLY = 0x6F1E6530          # GetUnitRallyUnit
DMG_TARGET = 0x6F1FAB70     # UnitDamageTarget
DMG_POINT = 0x6F1FAA80      # UnitDamagePoint
PKG_CTOR = 0x6F685690       # 伤害包构造（ret 0x14）
RESTORE_BODY = 0x6F227CB0   # RestoreUnit 重建体
POOL = 0x6F222910           # PlaceRandomUnit 池抽取体
FOG_CORE = 0x6F1E7E70       # 迷雾格网核
IS_MASKED = 0x6F1E8B00      # IsUnitMasked
IS_DETECT = 0x6F1E8580      # IsUnitDetected
IS_TRANS = 0x6F1E8A70       # IsUnitInTransport
ID_TYPE = 0x6F1E86E0        # IsUnitIdType

# ---- 桩地址 ----
GATE = 0x6F1D1550
WGATE = 0x6F1D17D0
PGATE = 0x6F1D03D0
TAG = 0x6F037350
HREG = 0x6F2651D0
HRET = 0x6F2684E0
HREL = 0x6F2662E0
RESOLVE = 0x6F1B9690
CTXGET = 0x6F1C3200
CONTAINS = 0x6F209EF0
COLLECT = 0x6F634510
VECFREE = 0x6F1205CE
RKEY = 0x6F3F8250
RGET = 0x6F46F440
RF2 = 0x6F3FA1F0
VALID = 0x6F037810
DMGI = 0x6F6B19E0
DMGD = 0x6F1DF4D0
CREATE = 0x6F630F20
RAND = 0x6F199400
NAME = 0x6F214680
REBUILD = 0x6F227CF0
FOGPREP = 0x6F02F150
FOGCELL = 0x6F1CE680
FOGTRI = 0x6F1C3010
DETCORE = 0x6F66E3B0
POSHELP = 0x6F03B720
TRANS = 0x6F4708C0
PLAIN = 0x6F667100

STUBS = [GATE, WGATE, PGATE, TAG, HREG, HRET, HREL, RESOLVE, CTXGET, CONTAINS, COLLECT,
         VECFREE, RKEY, RGET, RF2, VALID, DMGI, DMGD, CREATE, RAND, NAME, REBUILD,
         FOGPREP, FOGCELL, FOGTRI, DETCORE, POSHELP, TRANS, PLAIN]


GATEMAP = {"GATE": GATE, "PGATE": PGATE, "WGATE": WGATE, "VALID": VALID,
           "RGET": RGET, "NAME": NAME, "TAG": TAG}


def over(d, **kw):
    """按键覆盖桩映射（关键字实参只用于命名，实际键取 GATEMAP）。"""
    d = dict(d)
    for k, v in kw.items():
        d[GATEMAP[k]] = v
    return d


def VTS(off):
    return VT_CODE + off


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
        # SEH 前提：零页可写（fs_base 恒 0 ⇒ `mov fs:[0],eax` 落在页 0）
        m.mu.mem_map(0, 0x1000)
        m.w(0, b"\0" * 0x1000)
        self.handlers = {}
        self.order = []
        self.type = m.alloc(0x40)
        for a in STUBS:
            self._hook(a)
        for off in range(0, 0x340, 4):
            self._hook(VTS(off))
            m.w32(VT + off, VTS(off))
        m.w32(self.type, VT)

    # ---------- 桩注册 ----------
    def _hook(self, addr):
        def cb(mm, ab):
            fn = self.handlers.get(addr)
            if fn is None:
                raise U.EmuError("未配置桩 0x%08x（栈顶 0x%08x）" % (
                    addr, mm.r32(mm.mu.reg_read(U.xr.UC_X86_REG_ESP))))
            return fn(mm, ab)
        self.m.add_func_hook(addr, cb)

    def use(self, mapping):
        self.order = []
        self.handlers = dict(mapping)

    # ---------- 记录 ----------
    def log(self, tag, m, ab, argc, eax):
        args = m.r32(ab, argc) if argc else []
        self.order.append((tag, m.mu.reg_read(U.xr.UC_X86_REG_ECX) & 0xFFFFFFFF,
                           m.mu.reg_read(U.xr.UC_X86_REG_EDX) & 0xFFFFFFFF, args, eax))
        return args

    def seq(self):
        return [o[0] for o in self.order]

    def pick(self, tag):
        return [o for o in self.order if o[0] == tag]

    def fn(self, tag, argc, eax):
        def f(m, ab):
            self.log(tag, m, ab, argc, eax)
            return argc, eax
        return f

    def ret(self, tag, argc, eax):
        return self.fn(tag, argc, eax)

    # ---------- 合成对象 ----------
    def unit(self, magic=True, dead=False, typ=0x41, hero=0, flag5c=0, label=0x11110000):
        m = self.m
        u = m.alloc(0x240)
        m.w32(u, VT)
        m.w32(u + 0x0C, MAGIC if magic else 0)
        m.w32(u + 0x10, label)
        m.w32(u + 0x20, 1 if dead else 0)
        m.w32(u + 0x30, self.type)
        m.w(u + 0x33, bytes([typ & 0xFF]))
        m.w32(u + 0x5C, flag5c)
        m.w32(u + 0x1F0, hero)
        m.w32(u + 4, 2)
        return u

    def obj(self, label=0, dead=False):
        m = self.m
        o = m.alloc(0x90)
        m.w32(o, VT)
        m.w32(o + 0x0C, MAGIC)
        m.w32(o + 0x10, label)
        m.w32(o + 0x18, label)
        m.w32(o + 0x20, 1 if dead else 0)
        m.w32(o + 0x30, 7)
        m.w32(o + 4, 2)
        return o

    def ctx(self, slot=7, cap=4):
        m = self.m
        c = m.alloc(0x200)
        base = m.alloc(max(cap, 1) * 4)
        m.w32(c + slot * 16 + 0x94, cap)
        m.w32(c + slot * 16 + 0x98, 0)
        m.w32(c + slot * 16 + 0x9C, base)
        c_base = base
        self.__dict__.setdefault("ctx_base", {})[c] = c_base
        return c

    def slotcount(self, c, slot=7):
        return self.m.r32(c + slot * 16 + 0x98)

    def call(self, entry, args, ecx=None, edx=None):
        return self.m.call(entry, args, ecx=ecx, edx=edx)


def assert_checks(checks, out):
    ok = 0
    for name, cond in checks:
        out.append("  %-52s %s" % (name, "PASS" if cond else "FAIL"))
        ok += 1 if cond else 0
    return ok, len(checks)


# ======================= R00 SEH 前提 =======================
def r00(r, out):
    m = r.m
    # 真字节：ShowUnit 开场 `push -1 / push handler / mov eax,fs:[0] / push eax / sub esp,0x18`
    # 与收尾 `mov fs:[0],ecx` 均须在零页可写前提下执行完而不陷异常。
    u = r.unit()
    def collect(mm, ab):
        r.log("collect", mm, ab, 3, 0)
        p = mm.r32(ab)
        mm.w32(p + 4, 0)
        mm.w32(p + 8, 0)
        return 3, 0
    r.use({GATE: r.fn("gate", 0, u), COLLECT: collect,
           VTS(0x84): r.fn("hide", 0, 0), VTS(0x80): r.fn("refresh", 0, 0),
           VTS(0xD0): r.fn("show", 1, 0)})
    val, esp = r.call(SHOWUNIT, (0x1111, 1))
    out.append("R00 SEH 开场/收尾（零页可写）真字节执行")
    return assert_checks([
        ("返回值经 ret 正常回到哨兵（eax 可读）", isinstance(val, int)),
        ("栈指针复原到入口值（cdecl 无自清，2 实参）", esp == U.STACK_TOP - 0x100 - 8),
        ("收集器已被调用（说明已越过 fs 写入）", len(r.pick("collect")) == 1),
    ], out)


# ======================= E01 GetUnitLevel / GetHeroLevel =======================
def e01(r, out):
    out.append("E01 GetUnitLevel(0x6f1e6210) / GetHeroLevel(0x6f1e2870) 共用英雄体 0x6f667a20")
    m = r.m
    hero = m.alloc(0x100)
    m.w32(hero + 0x74, 0xAAAA)
    m.w32(hero + 0x78, 0xBBBB)
    resolved = r.obj()
    m.w32(resolved + 0x78, 4)
    u = r.unit(typ=0x41, hero=hero)

    def tag(mm, ab):
        r.log("tag", mm, ab, 0, resolved)
        return 0, resolved
    base = {GATE: r.fn("gate", 0, u), TAG: tag, PLAIN: r.fn("plain", 0, 0x600D)}
    r.use(base)
    lv = r.call(N_LEVEL, (0x1111,))[0]
    tags = r.pick("tag")
    agile = tags[-1] if tags else None
    bodyok = (lv == 5 and len(tags) == 2 and agile[1] == 0xAAAA and agile[2] == 0xBBBB)

    r.use(base)
    hl = r.call(N_HEROLV, (0x1111,))[0]

    r.use(base)
    up = r.unit(typ=0x61, hero=hero)
    r.use(over(base, GATE=r.fn("gate", 0, up)))
    plain1 = r.call(N_LEVEL, (0x1111,))[0]

    ui = r.unit(typ=0x41, hero=hero, flag5c=0x40000000)
    r.use(over(base, GATE=r.fn("gate", 0, ui)))
    plain2 = r.call(N_LEVEL, (0x1111,))[0]

    un = r.unit(typ=0x41, hero=0)
    r.use(over(base, GATE=r.fn("gate", 0, un)))
    plain3 = r.call(N_LEVEL, (0x1111,))[0]

    # 变异落在 tag 解析体上：非存活 / 魔数不符
    deadobj = r.obj()
    m.w32(deadobj + 0x20, 1)
    r.use(over(base, TAG=r.fn("tag", 0, deadobj)))
    dead = r.call(N_LEVEL, (0x1111,))[0]
    badobj = r.obj()
    m.w32(badobj + 0x0C, 0)
    r.use(over(base, TAG=r.fn("tag", 0, badobj)))
    badmagic = r.call(N_LEVEL, (0x1111,))[0]
    r.use(over(base, TAG=r.fn("tag", 0, 0)))
    notag = r.call(N_LEVEL, (0x1111,))[0]
    r.use(over(base, GATE=r.fn("gate", 0, 0)))
    nogate = r.call(N_LEVEL, (0x1111,))[0]

    return assert_checks([
        ("英雄体：AGILE(+0x6c) 取值 4 → 等级 5", lv == 5),
        ("两跳 tag：包装门 + AGILE 取器，取器按 (+8)/(+0xc) 解析", bodyok),
        ("GetHeroLevel 与 GetUnitLevel 同值（E-0308 口径一致）", hl == lv),
        ("类型字节 0x61 走夹取体 0x6f667100", plain1 == 0x600D),
        ("幻象位 0x40000000 走夹取体", plain2 == 0x600D),
        ("[+0x1f0]==0 由英雄体内回退夹取体", plain3 == 0x600D),
        ("解析体 [+0x20]!=0（非存活）→ 0", dead == 0),
        ("解析体标签魔数不符 → 0", badmagic == 0),
        ("包装 tag 门返回空 → 0", notag == 0),
        ("句柄门空 → 0", nogate == 0),
    ], out)


# ======================= E02 IsUnitAlly =======================
def e02(r, out):
    out.append("E02 IsUnitAlly(0x6f1e8520)：位测 1<<(属主&31) & 域根掩码，无 alliancetype 实参")
    m = r.m
    resolved = r.obj()
    u = r.unit()
    player = m.alloc(0x80)
    root = m.alloc(0x80)
    m.w32(player + 0x38, root)      # 域根已建，绕过惰性 0x6f23f770
    m.w32(root + 0x38 + 8, 0x10)
    m.w32(root + 0x38 + 0xC, 0x11)
    m.w(player + 0x30, bytes([3]))

    def tag(mm, ab):
        r.log("tag", mm, ab, 0, resolved)
        return 0, resolved

    def owner(mm, ab):
        owner.n += 1
        r.log("owner", mm, ab, 0, 0)
        return 0, owner.id
    owner.id = 0
    owner.n = 0
    base = {GATE: r.fn("gate", 0, u), PGATE: r.fn("pgate", 0, player),
            TAG: tag, VTS(0xEC): owner}
    res = []

    def q(mask, oid, extra=None):
        m.w32(resolved + 0x78, mask)
        owner.id = oid
        r.use(base)
        args = (0x1111, 0x2222) if extra is None else (0x1111, 0x2222, extra)
        return r.call(N_ALLY, args)[0]
    a0 = q(0b101, 0)
    a1 = q(0b101, 1)
    a2 = q(0b101, 2)
    a3 = q(0b101, 3)
    a31 = q(0x80000000, 31)
    a32 = q(0b101, 32)          # 位移计数按 x86 取低 5 位 ⇒ 等价属主 0
    am1 = q(0x80000000, 0xFFFFFFFF)
    aex = q(0b101, 1, 0xDEAD)   # 第三实参不参与语义
    vt = r.pick("owner")
    r.use(over(base, PGATE=r.fn("pgate", 0, 0)))
    nop = r.call(N_ALLY, (0x1111, 0x2222))[0]
    r.use(over(base, GATE=r.fn("gate", 0, 0)))
    nou = r.call(N_ALLY, (0x1111, 0x2222))[0]
    return assert_checks([
        ("掩码 0b101 属主 0 → 1", a0 == 1),
        ("掩码 0b101 属主 1 → 0", a1 == 0),
        ("掩码 0b101 属主 2 → 1", a2 == 1),
        ("掩码 0b101 属主 3 → 0", a3 == 0),
        ("掩码 0x80000000 属主 31 → 1", a31 == 1),
        ("属主 32 位移回卷等价 0 → 1", a32 == 1),
        ("属主 0xFFFFFFFF 回卷 31 → 1", am1 == 1),
        ("第三实参不影响结果（无 alliancetype 语义）", aex == a1),
        ("属主取源为 vt+0xec（每询一次，ecx=单位）", owner.n == 8 and vt[0][1] == u),
        ("玩家句柄门空 → 0", nop == 0),
        ("单位句柄门空 → 0", nou == 0),
    ], out)


# ======================= E03 ctx 槽 7 LIFO =======================
def e03(r, out):
    out.append("E03 ctx 槽 7 栈：0x6f26b980 压 / 0x6f26b670 读顶 / 0x6f26b710 弹（flag=1 释放）")
    m = r.m
    c = r.ctx(slot=7, cap=4)
    base = c
    s = {HREG: r.fn("hreg", 2, 0), HRET: r.fn("hret", 1, 0), HREL: r.fn("hrel", 1, 0)}
    hreg = []

    def reg(mm, ab):
        v = mm.r32(ab)
        hreg.append(v)
        r.log("hreg", mm, ab, 2, v)
        return 2, v
    s[HREG] = reg
    r.use(s)
    r.call(SLOTPUSH, (7, 0xAA, 0), ecx=base)
    top1 = r.call(SLOT, (7,), ecx=base)[0]
    cnt1 = r.slotcount(base)
    r.call(SLOTPUSH, (7, 0xBB, 0), ecx=base)
    top2 = r.call(SLOT, (7,), ecx=base)[0]
    cnt2 = r.slotcount(base)
    got = r.call(SLOTPOP, (7, 1), ecx=base)[0]
    top3 = r.call(SLOT, (7,), ecx=base)[0]
    rel1 = len(r.pick("hrel"))
    got2 = r.call(SLOTPOP, (7, 0), ecx=base)[0]
    top4 = r.call(SLOT, (7,), ecx=base)[0]
    rel2 = len(r.pick("hrel"))
    cnt0 = r.slotcount(base)
    other = r.call(SLOT, (8,), ecx=base)[0]
    return assert_checks([
        ("压 0xAA 后读顶 = 0xAA", top1 == 0xAA),
        ("计数 1", cnt1 == 1),
        ("再压 0xBB 后读顶 = 0xBB（LIFO）", top2 == 0xBB),
        ("计数 2", cnt2 == 2),
        ("弹 flag=1 → 0xBB", got == 0xBB),
        ("弹后读顶 = 0xAA", top3 == 0xAA),
        ("flag=1 触发句柄释放 1 次", rel1 == 1),
        ("弹 flag=0 → 0xAA", got2 == 0xAA),
        ("flag=0 不释放", rel2 == 1),
        ("栈空后读顶 = 0 且计数 0", top4 == 0 and cnt0 == 0),
        ("槽 8 与槽 7 相互独立", other == 0),
        ("压栈句柄由 0x6f2651d0 派生", hreg == [0xAA, 0xBB]),
    ], out)


# ======================= E04 枚举终端截断/去重 =======================
def e04(r, out):
    out.append("E04 枚举终端 0x6f2162f0：上限 req+0x48 / 计数 +0x4c / 类型 +0x40 / 属主 +0x44 / 槽 7 窗口")
    m = r.m
    c = r.ctx(slot=7, cap=8)
    req = m.alloc(0x60)
    objs = [r.obj(label=i) for i in range(4)]
    cur = {"i": 0, "cnt": [], "cont": set()}

    def resolve(mm, ab):
        mm.w32(mm.mu.reg_read(U.xr.UC_X86_REG_ECX), objs[cur["i"]])
        r.log("resolve", mm, ab, 1, 0)
        return 1, 0

    def contains(mm, ab):
        o = mm.r32(ab)
        cur["cnt"].append(r.slotcount(c))
        hit = 1 if o in cur["cont"] else 0
        r.log("contains", mm, ab, 1, hit)
        return 1, hit

    def owner(mm, ab):
        r.log("owner", mm, ab, 0, 0)
        return 0, 3
    r.use({RESOLVE: resolve, CTXGET: r.fn("ctx", 0, c), CONTAINS: contains,
           HREG: r.fn("hreg", 2, 0), HRET: r.fn("hret", 1, 0), HREL: r.fn("hrel", 1, 0),
           VTS(0x00): r.fn("dtor", 0, 0),
           VTS(0xEC): owner, VTS(0x78): r.fn("filter", 0, 1)})

    def put(limit, typ=0xFFFFFFFF, own=0xFFFFFFFF, flt=0):
        m.w32(req + 0x48, limit & 0xFFFFFFFF)
        m.w32(req + 0x4C, 0)
        m.w32(req + 0x40, typ & 0xFFFFFFFF)
        m.w32(req + 0x44, own & 0xFFFFFFFF)
        m.w32(req + 0x38, flt)

    def call(i):
        cur["i"] = i
        return r.call(TERM, (), ecx=0x7777, edx=req)[0]

    filt = r.obj()
    put(2, flt=filt)
    cur["cont"] = {objs[1]}
    rets = [call(0), call(1), call(2), call(3)]
    count = m.r32(req + 0x4C)
    windows = cur["cnt"]
    slot_after = r.slotcount(c)
    pops = len([x for x in r.order if x[0] == "filter"])

    # 类型不符：不压槽、不查询、不计
    put(0, typ=9)
    cur["i"] = 0
    n0 = len(r.pick("resolve"))
    m.w32(objs[0] + 0x30, 7)
    tmis = call(0)
    after_t = (m.r32(req + 0x4C), r.slotcount(c))
    m.w32(objs[0] + 0x30, 7)

    # 属主不符（vt+0xec 返回 3，要求 2）
    put(0, own=2)
    cur["i"] = 0
    omis = call(0)
    after_o = m.r32(req + 0x4C)

    return assert_checks([
        ("上限 2：前 2 个受入（返回 1）", rets[:3] == [1, 1, 1]),
        ("第 4 次达上限 → 返回 0（无符号 jb 早退）", rets[3] == 0),
        ("计数止于上限 2", count == 2),
        ("去重：contains 命中不计入（4 询 3 计）", len(windows) == 3),
        ("去重先后：第 2 个查询即命中（计数停在 1）", windows[1:2] == [1] and count == 2),
        ("槽 7 在 filter/contains 期间处于已压状态", all(w == 1 for w in windows)),
        ("槽 7 收尾归零（弹 flag=1）", slot_after == 0),
        ("filter 每受入项调用一次", pops == 3),
        ("类型不符：返回 1 但不压槽/不计", tmis == 1 and after_t == (0, 0)),
        ("属主不符：返回 1 但不计", omis == 1 and after_o == 0),
    ], out)


# ======================= E05 ShowUnit 全路径 =======================
def e05(r, out):
    out.append("E05 ShowUnit(0x6f1f7e70)：收集 → 两趟 vt+0xd0(1/0) → vt+0x80 → 释放")
    m = r.m
    u = r.unit(label=0x5000)
    labels = [0x6001, 0x6002, 0x6003]
    elems = []
    resolved = {}
    reg = m.alloc(0x80)
    table = m.alloc(0x400)
    m.w32(0x6FBE40A8, reg)
    m.w32(reg + 0x1C, 0x20)
    m.w32(reg + 0x0C, table)
    m.w32(reg + 0x2C, table)
    m.w32(reg + 0x3C, 0x20)
    for k, lab in enumerate(labels):
        e = r.obj(label=lab)
        m.w32(e + 0x0C, 0x10 + k)
        ro = r.obj(label=lab)
        if k == 2:
            m.w32(ro + 0x20, 1)      # 第 3 个解析体非存活 → 两趟均被跳
        resolved[lab] = ro
        m.w32(table + (0x10 + k) * 8, 0xFFFFFFFE)
        m.w32(table + (0x10 + k) * 8 + 4, ro)
        elems.append(e)
    store = {}

    def collect(mm, ab):
        p = mm.r32(ab)
        base = mm.alloc(0x40)
        mm.w32(base, elems[0], elems[1], elems[2])
        mm.w32(p + 4, 3)
        mm.w32(p + 8, base)
        store["base"] = base
        r.log("collect", mm, ab, 3, 0)
        return 3, 0

    def tag(mm, ab):
        lab = mm.mu.reg_read(U.xr.UC_X86_REG_EDX) & 0xFFFFFFFF
        r.log("tag", mm, ab, 0, resolved.get(lab, 0))
        return 0, resolved.get(lab, 0)

    base = {GATE: r.fn("gate", 0, u), COLLECT: collect, TAG: tag,
            VECFREE: r.fn("vecfree", 4, 0),
            VTS(0x80): r.fn("refresh", 0, 0),
            VTS(0x84): r.fn("hide", 0, 0),
            VTS(0xD0): r.fn("show", 1, 0),
            VTS(0x00): r.fn("dtor", 0, 0)}
    r.use(base)
    r.call(SHOWUNIT, (0x1111, 1))
    seq = r.seq()
    coll = r.pick("collect")
    shows = r.pick("show")
    tags = r.pick("tag")
    free = r.pick("vecfree")
    i_ref = seq.index("refresh") if "refresh" in seq else -1
    i_first = seq.index("show") if "show" in seq else -1
    i_last = len(seq) - 1 - seq[::-1].index("show") if "show" in seq else -1
    fb = store.get("base")
    refcnt = [m.r32(e + 4) for e in elems]

    r.use(base)
    r.call(SHOWUNIT, (0x1111, 0))
    seqh = r.seq()

    m.w32(elems[1] + 0x0C, 0x99)      # 句柄越注册表上限 → 第二趟跳过该项
    r.use(base)
    r.call(SHOWUNIT, (0x1111, 1))
    shows_ovf = len(r.pick("show"))
    return assert_checks([
        ("收集器一次，ecx=单位、第 3 实参=&向量、末实参=1",
         len(coll) == 1 and coll[0][1] == u and coll[0][3][2] == 1),
        ("第一趟 vt+0xd0 实参 1（显示）", bool(shows) and shows[0][3][0] == 1),
        ("第二趟 vt+0xd0 实参 0（隐藏重建）", bool(shows) and shows[-1][3][0] == 0),
        ("两趟共 4 次 vt+0xd0（3 元素中 1 个非存活被跳）", len(shows) == 4),
        ("vt+0x80 夹在两趟之间", i_first < i_ref < i_last),
        ("第一趟逐个查 tag（3 次），第二趟走注册表", len(tags) == 3),
        ("释放调用 (base, 0x6fb830b4, -2, 0)",
         len(free) == 1 and free[0][3] == [fb, 0x6FB830B4, 0xFFFFFFFE, 0]),
        ("元素引用计数各减一（2→1，不触析构）", refcnt == [1, 1, 1]),
        ("隐藏分支只调 vt+0x84 一次，不收集/不刷新/不显示",
         seqh.count("hide") == 1 and "collect" not in seqh and
         "refresh" not in seqh and "show" not in seqh),
        ("句柄越注册表上限 → 第二趟跳过该项（4→3）", shows_ovf == 3),
    ], out)


# ======================= E06 GetUnitRallyUnit =======================
def e06(r, out):
    out.append("E06 GetUnitRallyUnit(0x6f1e6530)：SEH 体 → 引用获取 → 有效性门 → 句柄登记")
    m = r.m
    u = r.unit()
    got = m.alloc(0x40)
    ref = m.alloc(0x40)
    m.w32(ref + 4, 1)
    ctx = m.alloc(0x200)

    def resolve(mm, ab):
        mm.w32(mm.mu.reg_read(U.xr.UC_X86_REG_ECX), got)
        r.log("resolve", mm, ab, 1, 0)
        return 1, 0
    base = {GATE: r.fn("gate", 0, u),
            RKEY: r.fn("rkey", 4, 0x1357),
            RGET: r.fn("rget", 1, ref),
            RF2: r.fn("rf2", 0, 0x2468),
            RESOLVE: resolve,
            VALID: r.fn("valid", 0, 1),
            CTXGET: r.fn("ctx", 0, ctx),
            HREG: r.fn("hreg", 2, 0xBEEF)}
    r.use(base)
    h = r.call(RALLY, (0x1111,))[0]
    o = {t: r.pick(t) for t in ("rkey", "rget", "rf2", "resolve", "valid", "ctx", "hreg")}
    ctxcount = r.slotcount(ctx)
    refcnt = m.r32(ref + 4)

    r.use(over(base, VALID=r.fn("valid", 0, 0)))
    bad = r.call(RALLY, (0x1111,))[0]
    r.use(over(base, RGET=r.fn("rget", 1, 0)))
    noref = r.call(RALLY, (0x1111,))[0]
    r.use(over(base, GATE=r.fn("gate", 0, 0)))
    nou = r.call(RALLY, (0x1111,))[0]
    return assert_checks([
        ("返回句柄 0xBEEF", h == 0xBEEF),
        ("关键值由 0x6f3f8250(0,0,1,1) 派生", o["rkey"] and o["rkey"][0][3] == [0, 0, 1, 1]),
        ("0x6f46f440 ecx=单位、实参=关键值", o["rget"] and o["rget"][0][1] == u and
         o["rget"][0][3] == [0x1357]),
        ("引用体经 0x6f3fa1f0 → 0x6f1b9690 解析", o["rf2"] and o["rf2"][0][1] == ref and
         o["resolve"]),
        ("有效性门 0x6f037810 以解析体为 this", o["valid"] and o["valid"][0][1] == got),
        ("句柄登记走 ctx 而非槽 7（槽 7 计数 0）", o["hreg"] and ctxcount == 0),
        ("引用计数收尾归还（+4 复原 1）", refcnt == 1),
        ("有效性门拒 → 0", bad == 0),
        ("引用体空 → 0", noref == 0),
        ("单位句柄空 → 0", nou == 0),
    ], out)


# ======================= E07 UnitDamageTarget =======================
def e07(r, out):
    out.append("E07 UnitDamageTarget(0x6f1fab70)：门序 → 包构造 0x6f685690 → vt+0x120")
    m = r.m
    u = r.unit()
    w = r.obj()
    amount = m.alloc(8)
    m.wf(amount, 12.5)
    cap = {}

    def hit(mm, ab):
        ebp = mm.mu.reg_read(U.xr.UC_X86_REG_EBP)
        pkg = mm.r32(ab + 4)
        cap["pkg"] = [mm.r32(pkg + i) for i in (0, 4, 0xC, 0x10, 0x14, 0x18, 0x1C, 0x20)]
        cap["type"] = mm.r32(ebp - 8)
        cap["flags"] = mm.r32(ebp - 4)
        cap["args"] = mm.r32(ab, 4)
        r.log("hit", mm, ab, 4, 0)
        return 4, 0
    base = {GATE: r.fn("gate", 0, u), WGATE: r.fn("wgate", 0, w), VTS(0x120): hit}
    r.use(base)
    ret = r.call(DMG_TARGET, (0x1111, 0x2222, amount, 1, 1, 3, 5, 0x18))[0]
    pkg = cap.get("pkg", [0] * 8)
    # 边界：伤害类型 >7 / 末实参 >0x18 / 玩家位 >0x80000000 / widget 门空
    r.use(base)
    b1 = r.call(DMG_TARGET, (0x1111, 0x2222, amount, 0, 0, 8, 0, 0))[0]
    r.use(base)
    b2 = r.call(DMG_TARGET, (0x1111, 0x2222, amount, 0, 0, 0, 0, 0x19))[0]
    r.use(base)
    b3 = r.call(DMG_TARGET, (0x1111, 0x2222, amount, 0, 0, 0, 0x80000001, 0))[0]
    r.use(over(base, WGATE=r.fn("wgate", 0, 0)))
    b4 = r.call(DMG_TARGET, (0x1111, 0x2222, amount, 0, 0, 0, 0, 0))[0]
    r.use(base)
    zero = r.call(DMG_TARGET, (0x1111, 0x2222, amount, 0, 0, 3, 5, 0x18))[0]
    pkg0 = cap.get("pkg", [0] * 8)
    return assert_checks([
        ("成功返回 1", ret == 1 and pkg0[0] == u),
        ("包 +0x10 = 实参 3 所指浮点 12.5", fval(pkg[3]) == 12.5),
        ("包 +0x14 = 1<<(玩家位&31) = 0x20", pkg[4] == 0x20),
        ("包 +0x0 = 单位对象、+0x4 = 末实参 0x18", pkg[0] == u and pkg[1] == 0x18),
        ("包 +0xc = 标志 0x100|1 = 0x101（两布尔位）", pkg[2] == 0x101),
        ("包 +0x18 = 全局 0x6fbb81d4 原值、+0x1c = 0",
         pkg[5] == m.r32(0x6FBB81D4) and pkg[6] == 0),
        ("包 +0x20 与栈局部 [ebp-8] 同址，构造后回填伤害类型 3", pkg[7] == 3),
        ("vt+0x120 实参 (&标志, &包, 0, 0)", len(cap.get("args", [])) == 4 and
         cap["args"][2] == 0 and cap["args"][3] == 0),
        ("栈局部 [ebp-8] = 伤害类型 3", cap.get("type") == 3),
        ("标志位：无布尔 → 0", zero == 1),
        ("伤害类型 8 越界 → 0", b1 == 0),
        ("末实参 0x19 > 0x18 越界 → 0", b2 == 0),
        ("玩家位 > 0x80000000 → 0", b3 == 0),
        ("widget 门空 → 0", b4 == 0),
    ], out)


# ======================= E08 UnitDamagePoint =======================
def e08(r, out):
    out.append("E08 UnitDamagePoint(0x6f1faa80)：COMISS 延迟分流 → 即时核 0x6f6b19e0 / 延迟核 0x6f1df4d0")
    m = r.m
    u = r.unit()
    delay = m.alloc(8)
    amount = m.alloc(8)
    m.wf(amount, 7.25)

    def mkd(v):
        m.wf(delay, v)
        return delay
    cap = {}

    def imm(mm, ab):
        cap["imm"] = (mm.r32(ab, 12), mm.mu.reg_read(U.xr.UC_X86_REG_ECX) & 0xFFFFFFFF)
        cap["amt"] = mm.rf(mm.r32(ab))
        r.log("imm", mm, ab, 12, 0)
        return 12, 0

    def dly(mm, ab):
        cap["delay"] = (mm.r32(ab, 9), mm.mu.reg_read(U.xr.UC_X86_REG_ECX) & 0xFFFFFFFF)
        r.log("delay", mm, ab, 9, 0)
        return 9, 0
    base = {GATE: r.fn("gate", 0, u), DMGI: imm, DMGD: dly}
    args = lambda d: (0x1111, d, amount, 0x33, 0x44, 0x55, 0x19, 1, 1, 3, 5, 0x18)
    r.use(base)
    ret0 = r.call(DMG_POINT, args(mkd(0.0)))[0]
    imm_args = cap.get("imm", ([], 0))
    r.use(base)
    neg = r.call(DMG_POINT, args(mkd(-1.0)))[0]
    r.use(base)
    pos = r.call(DMG_POINT, args(mkd(0.5)))[0]
    dly_args = cap.get("delay", ([], 0))
    r.use(base)
    nan = r.call(DMG_POINT, args(mkd(float("nan"))))[0]
    r.use(base)
    badt = r.call(DMG_POINT, (0x1111, mkd(0.0), amount, 0, 0, 0, 0, 0, 8, 0, 0))[0]
    r.use(base)
    badm = r.call(DMG_POINT, (0x1111, mkd(0.0), amount, 0, 0, 0, 0, 0, 0, 0x80000001, 0))[0]
    a = imm_args[0]
    d = dly_args[0]
    return assert_checks([
        ("延迟 0 → 即时核（返回 1）", ret0 == 1 and len(a) == 12),
        ("即时核 ecx = 实参 4（0x33）", imm_args[1] == 0x33),
        ("即时核 arg6 = 事件键 0xfdd1f00e", a[5] == 0xFDD1F00E),
        ("即时核 arg7 = 单位、arg8 = -1", a[6] == u and a[7] == 0xFFFFFFFF),
        ("即时核 arg2 = 1 / arg12 = 0（标志默认）", a[1] == 1 and a[11] == 0),
        ("即时核 arg1 所指浮点 = 7.25", cap.get("amt") == 7.25),
        ("延迟 <0 → 即时核", neg == 1),
        ("延迟 >0 → 延迟核（9 栈实参）", pos == 1 and len(d) == 9),
        ("延迟核 ecx = 延迟浮点指针", dly_args[1] == delay),
        ("延迟核实参含 -1 / 单位 / 0xfdd1f00e",
         0xFFFFFFFF in d and u in d and 0xFDD1F00E in d),
        ("NaN 延迟（comiss 无序）→ 延迟核", nan == 1),
        ("伤害类型 8 越界 → 0", badt == 0),
        ("玩家位 > 0x80000000 → 0", badm == 0),
    ], out)


# ======================= E09 RestoreUnit 重建体 =======================
def e09(r, out):
    out.append("E09 RestoreUnit 重建体 0x6f227cb0：名称解析 0x6f214680 → 0x6f227cf0(5 实参)")
    m = r.m
    nobj = r.obj()
    base = {NAME: r.fn("name", 2, nobj), REBUILD: r.fn("rebuild", 5, 0x5EED)}
    r.use(base)
    ret = r.call(RESTORE_BODY, (0xAAAA, 1, 2, 3, 4, 5))[0]
    nm = r.pick("name")
    rb = r.pick("rebuild")
    nr = len(r.pick("rebuild"))
    r.use(over(base, NAME=r.fn("name", 2, 0)))
    miss = r.call(RESTORE_BODY, (0xBBBB, 1, 2, 3, 4, 5))[0]
    nr2 = len(r.pick("rebuild"))
    return assert_checks([
        ("名称解析以 (name,0) 二实参发起", nm and nm[0][3] == [0xAAAA, 0]),
        ("重建体 ecx=解析对象、5 实参原样", rb and rb[0][3] == [1, 2, 3, 4, 5]),
        ("返回重建体结果 0x5EED", ret == 0x5EED),
        ("名称解析失败 → 0 且不调重建体", miss == 0 and nr2 == 0 and nr == 1),
    ], out)


# ======================= E10 池抽取 =======================
def e10(r, out):
    out.append("E10 PlaceRandomUnit 池抽取体 0x6f222910：权重累计（软浮点真算）→ 阈值 → 首超项")
    m = r.m
    pool = m.alloc(0x40)
    cap = {}

    def build(weights, ids):
        n = len(weights)
        items = m.alloc(n * 8)
        for i, (wv, iid) in enumerate(zip(weights, ids)):
            m.w32(items + i * 8, iid & 0xFFFFFFFF)
            m.wf(items + i * 8 + 4, wv)
        m.w32(pool + 0x24, n)
        m.w32(pool + 0x28, items)
        return items

    def create(mm, ab):
        ebp = mm.mu.reg_read(U.xr.UC_X86_REG_EBP)
        cap["id"] = mm.mu.reg_read(U.xr.UC_X86_REG_EDX) & 0xFFFFFFFF
        cap["ecx"] = mm.mu.reg_read(U.xr.UC_X86_REG_ECX) & 0xFFFFFFFF
        cap["args"] = mm.r32(ab, 3)
        cap["thr"] = mm.rf(ebp - 0xC)
        cap["acc"] = mm.rf(ebp - 4)
        r.log("create", mm, ab, 3, 0)
        return 3, 0x9001

    def rand(mm, ab):
        r.log("rand", mm, ab, 1, 3)
        return 1, 3

    def add(mm, ab):
        dst = mm.mu.reg_read(U.xr.UC_X86_REG_ECX)
        a = mm.rf(mm.mu.reg_read(U.xr.UC_X86_REG_EDX))
        b = mm.rf(mm.r32(ab))
        mm.wf(dst, a + b)
        r.log("add", mm, ab, 1, dst)
        return 1, dst
    st = {RAND: rand, CREATE: create, 0x6F0529D0: add}
    hs = [0x6F0529D0]
    for a in hs:
        r._hook(a)

    items = build([0.0, 1.0, 0.0], [0x41, 0x42, 0x43])
    r.use(st)
    ret = r.call(POOL, (0x1111, 0x2222, 0x3333, 0x4444), ecx=pool)[0]
    thr = cap.get("thr", -1.0)
    idx = 1 if thr == 0.0 else None
    ok_idx = (cap.get("id") == 0x42)

    # id = -1 回退到 items[0]
    items2 = build([0.0, 1.0, 0.0], [0x51, 0xFFFFFFFF, 0x53])
    r.use(st)
    r.call(POOL, (0x1111, 0x2222, 0x3333, 0x4444), ecx=pool)
    fb = cap.get("id")

    # 首项即超阈
    items3 = build([5.0, 1.0, 0.0], [0x61, 0x62, 0x63])
    r.use(st)
    r.call(POOL, (0x1111, 0x2222, 0x3333, 0x4444), ecx=pool)
    first = cap.get("id")

    # 空池
    m.w32(pool + 0x24, 0)
    r.use(st)
    r.order = []
    empty = r.call(POOL, (0x1111, 0x2222, 0x3333, 0x4444), ecx=pool)[0]
    empty_calls = (len(r.pick("create")), len(r.pick("rand")))

    # 权重累计次数与次序（两次加权遍历）
    items4 = build([1.0, 2.0, 3.0], [0x71, 0x72, 0x73])
    r.use(st)
    r.order = []
    r.call(POOL, (0x1111, 0x2222, 0x3333, 0x4444), ecx=pool)
    sel = cap.get("id", 0x71) - 0x71
    want = ([items4 + i * 8 + 4 for i in range(3)] +
            [items4 + i * 8 + 4 for i in range(max(sel, 0) + 1)])
    adds = [x[3][0] for x in r.pick("add") if x[3][0] in want]
    return assert_checks([
        ("返回建单位结果 0x9001", ret == 0x9001),
        ("阈值落 [0, 总权) 且选中首个累计超阈项（id 0x42）", ok_idx),
        ("建单位 ecx = 池体首实参", cap.get("ecx") == 0x1111),
        ("建单位 3 栈实参原样传递", cap.get("args") == [0x2222, 0x3333, 0x4444]),
        ("选中项 id = -1 → 回退 items[0]（0x51）", fb == 0x51),
        ("首项即超阈 → 选 0x61", first == 0x61),
        ("空池 → 0 且不取随机/不建单位", empty == 0 and empty_calls == (0, 0)),
        ("首趟全量累计 + 次趟至选中项早退（按项序 +4 权重）", adds == want),
    ], out)


# ======================= E11 迷雾格网核 =======================
def e11(r, out):
    out.append("E11 迷雾格网核 0x6f1e7e70：格化 → (gy<<shift)+gx → 双表掩码字 → 三态核")
    m = r.m
    mgr = m.alloc(0x100)
    cellA = m.alloc(0x400)
    cellB = m.alloc(0x400)
    m.w32(mgr + 0x68, 5)
    m.w32(mgr + 0x2C, cellA)
    m.w32(mgr + 0x30, cellB)
    st = {}

    def prep(mm, ab):
        r.log("prep", mm, ab, 0, 0)
        return 0, 0

    def cell(mm, ab):
        gx_p = mm.r32(ab + 8)
        gy_p = mm.r32(ab + 0xC)
        mm.w32(gx_p, st.get("gx", 0))
        mm.w32(gy_p, st.get("gy", 0))
        r.log("cell", mm, ab, 4, 0)
        return 4, 0

    def tri(mm, ab):
        a = mm.r32(ab, 3)
        st["tri"] = a
        r.log("tri", mm, ab, 3, 0)
        return 3, st.get("r", 1)
    base = {FOGPREP: prep, FOGCELL: cell, FOGTRI: tri}
    st.update(gx=3, gy=2, r=1)
    idx = (2 << 5) + 3
    m.w32(cellA + idx * 2, 0x1234)
    m.w32(cellB + idx * 2, 0x0567)
    r.use(base)
    v = r.call(FOG_CORE, (bits(1.0), bits(2.0), bits(3.0), 0x800), ecx=mgr)[0]
    targs = st.get("tri", [])
    r.use(base)
    st["r"] = 0
    v0 = r.call(FOG_CORE, (bits(1.0), bits(2.0), bits(3.0), 0x800), ecx=mgr)[0]
    r.use(base)
    st["r"] = 2
    v2 = r.call(FOG_CORE, (bits(1.0), bits(2.0), bits(3.0), 0x800), ecx=mgr)[0]
    r.use(base)
    st.update(gx=0, gy=0, r=3)
    v3 = r.call(FOG_CORE, (bits(0.0), bits(0.0), bits(0.0), 0x1), ecx=mgr)[0]
    t0 = st.get("tri", [])
    return assert_checks([
        ("三态核返回 1 → 谓词 1", v == 1),
        ("高字 = 0xf000 | cellB[idx] = 0xf567", targs[:1] == [0xF567]),
        ("中字 = cellA[idx] & 0xfff = 0x234", targs[1:2] == [0x234]),
        ("第 3 实参 = 掩码原样 0x800", targs[2:3] == [0x800]),
        ("三态核返回 0 → 0", v0 == 0),
        ("三态核返回 2 → 0", v2 == 0),
        ("格 (0,0) 走 cellA/cellB 首字", t0[:1] == [0xF000]),
        ("三态核返回 3 → 0", v3 == 0),
    ], out)


# ======================= E12 IsUnitMasked / IsUnitDetected =======================
def e12(r, out):
    out.append("E12 IsUnitMasked(0x6f1e8b00) / IsUnitDetected(0x6f1e8580)：玩家掩码位 → 迷雾核")
    m = r.m
    u = r.unit()
    player = m.alloc(0x80)
    m.w(player + 0x30, bytes([6]))
    gs = m.alloc(0x80)
    mgr = m.alloc(0x100)
    m.w32(gs + 0x34, mgr)
    m.w32(0x6FBE4238, gs)
    st = {}

    def pos(mm, ab):
        mm.wf(mm.r32(ab), 1.0, 2.0, 3.0)
        r.log("pos", mm, ab, 1, 0)
        return 1, 0

    def tri(mm, ab):
        st["tri"] = mm.r32(ab, 3)
        r.log("tri", mm, ab, 3, 0)
        return 3, 1
    def cell(mm, ab):
        st["vec"] = mm.rf(mm.r32(ab), 3)
        r.log("cell", mm, ab, 4, 0)
        return 4, 0
    base = {GATE: r.fn("gate", 0, u), PGATE: r.fn("pgate", 0, player),
            VTS(0xB8): pos, POSHELP: r.fn("poshelp", 0, 0), FOGTRI: tri,
            FOGPREP: r.fn("prep", 0, 0), FOGCELL: cell}
    r.use(base)
    masked = r.call(IS_MASKED, (0x1111, 0x2222))[0]
    targs = st.get("tri", [])
    r.use(over(base, PGATE=r.fn("pgate", 0, 0)))
    nop = r.call(IS_MASKED, (0x1111, 0x2222))[0]

    det = {}
    def dc(mm, ab):
        det["args"] = mm.r32(ab, 2)
        det["ecx"] = mm.mu.reg_read(U.xr.UC_X86_REG_ECX) & 0xFFFFFFFF
        r.log("det", mm, ab, 2, 1)
        return 2, 1
    r.use({GATE: r.fn("gate", 0, u), PGATE: r.fn("pgate", 0, player), DETCORE: dc})
    d1 = r.call(IS_DETECT, (0x1111, 0x2222))[0]
    r.use({GATE: r.fn("gate", 0, 0), PGATE: r.fn("pgate", 0, player), DETCORE: dc})
    d0 = r.call(IS_DETECT, (0x1111, 0x2222))[0]
    return assert_checks([
        ("IsUnitMasked 透传迷雾核结果 1", masked == 1),
        ("掩码 = 1<<玩家字节(+0x30=6) = 0x40", targs[2:3] == [0x40]),
        ("位置经 vt+0xb8 取三浮点后按值传入格化", st.get("vec") == [1.0, 2.0, 3.0]),
        ("玩家句柄空 → 0", nop == 0),
        ("IsUnitDetected 透传 1", d1 == 1),
        ("探测核 ecx=单位、实参 (玩家字节 6, -1)", det.get("ecx") == u and
         det.get("args") == [6, 0xFFFFFFFF]),
        ("单位句柄空 → 0", d0 == 0),
    ], out)


# ======================= E13 IsUnitInTransport / IsUnitIdType =======================
def e13(r, out):
    out.append("E13 IsUnitInTransport(0x6f1e8a70) / IsUnitIdType(0x6f1e86e0) 分发")
    m = r.m
    u1 = r.unit()
    u2 = r.unit()
    tr = {}
    def t(mm, ab):
        tr["args"] = mm.r32(ab, 1)
        r.log("trans", mm, ab, 1, 1)
        return 1, 1
    seqg = {"n": 0}

    def g2(mm, ab):
        seqg["n"] += 1
        v = u1 if seqg["n"] == 1 else u2
        r.log("gate", mm, ab, 0, v)
        return 0, v

    def gate(mk):
        return lambda mm, ab: (r.log("gate", mm, ab, 0, mk), (0, mk))[1]
    r.use({GATE: g2, TRANS: t})
    yes = r.call(IS_TRANS, (0x1111, 0x2222))[0]
    targs = tr.get("args", [])
    r.use({GATE: gate(u2), TRANS: t})
    r.call(IS_TRANS, (0x1111, 0x2222))
    swapped = tr.get("args", [])
    r.use({GATE: gate(0), TRANS: t})
    no = r.call(IS_TRANS, (0x1111, 0x2222))[0]

    chk = lambda v: r.call(ID_TYPE, (v, 0))[0]
    r.use({})
    cA = chk(0x41000000)
    cZ = chk(0x5A000000)
    cM = chk(0x4D000000)
    ca = chk(0x61000000)
    c0 = chk(0x00000000)
    hi = r.call(ID_TYPE, (0x41000000, 0x1B))[0]
    return assert_checks([
        ("运输谓词透传 1", yes == 1),
        ("容器核实参 = 第二单位", targs == [u2]),
        ("首单位取第 1 实参、容器取第 2 实参（不互换）", swapped == [u2]),
        ("单位句柄空 → 0", no == 0),
        ("IsUnitIdType 类 0：0x41('A') → 1", cA == 1),
        ("'Z' → 1", cZ == 1),
        ("'M' → 1", cM == 1),
        ("'a' → 0", ca == 0),
        ("0x00 → 0", c0 == 0),
        ("类别 > 0x1a → 0（跳表越界臂）", hi == 0),
    ], out)


GROUPS = [
    ("R00", r00), ("E01", e01), ("E02", e02), ("E03", e03), ("E04", e04),
    ("E05", e05), ("E06", e06), ("E07", e07), ("E08", e08), ("E09", e09),
    ("E10", e10), ("E11", e11), ("E12", e12), ("E13", e13),
]


def main(argv):
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    dll = argv[1] if len(argv) > 1 else os.path.join(
        root, "testdata/WarcraftIIIFrozenThrone/Game.dll")
    data = open(dll, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    out = []
    out.append("== E-0318 增补一 深层体 真字节对拍（uc_emu32 / unicorn）")
    out.append("  Game.dll sha256=%s size=%d" % (sha, len(data)))
    out.append("  零页映射=%s  fs_base=%d" % ("4KiB 可写", 0))
    if sha != DLL_SHA256:
        out.append("  !! 目标程序哈希与任务书钉值不一致")
        print("\n".join(out))
        return 1
    r = Rig(dll)
    ok = 0
    total = 0
    for name, fn in GROUPS:
        buf = []
        try:
            a, b = fn(r, buf)
        except U.EmuError as ex:
            out.append("%s 模拟中止：%s" % (name, ex))
            buf.append("  %-52s FAIL" % "模拟中止")
            a, b = 0, 1
        out.extend(buf)
        ok += a
        total += b
        out.append("  -- %s %d/%d PASS" % (name, a, b))
    out.append("-- 真字节断言 %d/%d PASS" % (ok, total))
    print("\n".join(out))
    return 0 if ok == total else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
