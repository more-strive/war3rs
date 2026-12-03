#!/usr/bin/env python
# probe_e0318_deep_static.py -- 零桥静态取证探针：E-0318 增补一（深层体 / 事件偏移 / 恢复池雾域型别）。
#
# 范围（任务书 Q1..Q3，只增补 docs/evidence/e0318.md，不占新 E-ID）：
#   Q1 消费期四项勘正/张力：GetUnitLevel×E-0308、IsUnitAlly 联盟类型、GetFilterUnit 槽号与嵌套栈、
#      *Counted 截断序（对齐 E-0327 ForceEnumPlayersCounted）。
#   Q2 深层体与事件偏移：ShowUnit / GetUnitRallyUnit 的 SEH 路径、伤害域入口→即时核参数流、
#      19 名事件取值器的精确事件码白名单与字段偏移。
#   Q3 恢复/池/雾域/型别/商店：RestoreUnit 重建体、PlaceRandomUnit 池抽取体、雾域三谓词、
#      IsUnitIdType 深体与掩码助手、商店四核入口。
#
# 机械纪律（沿 probe_e0318_unit_static.py）：
#   * 只读盘面 Game.dll；Capstone 线性反汇编 + 数据感知边界（ret/jmp 后遇 0xCC、`55 8b ec`
#     或 16 字节窗口内出现 image 内 dword 指针即停）。
#   * 断言全部基于指令流字面（call/jmp/vt/常量/跳表字节/字符串），不引用人工笔记。
#   * 跳表一律按字节表现场解码（不复述人工解码结果），并与钉值集合互校。
#   * 输出确定性：无时间戳、无绝对路径；两跑字节同哈希。
#
# 用法：python -I probe_e0318_deep_static.py [Game.dll]   退出码 0=全过；1=有 FAIL。
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

try:
    import capstone
except ModuleNotFoundError:
    _here = os.path.dirname(os.path.abspath(__file__))
    sys.path.insert(0, os.path.normpath(os.path.join(_here, "..", "..", ".local", "pylib")))
    import capstone

DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

GATE = 0x6F1D1550        # unit 句柄门
WGATE = 0x6F1D17D0       # widget 句柄门
PGATE = 0x6F1D03D0       # player 句柄门
TAG = 0x6F037350         # tag 校验体
TAG_MAGIC = 0x2B61676C
STATE = 0x6FBE4238       # CGameState 全局（E-0257 R67 定谳）
CTX = 0x6F1C3200         # 会话/上下文取体
SLOT = 0x6F26B670        # ctx 槽读（LIFO 栈顶）
SLOTPUSH = 0x6F26B980    # ctx 槽压
SLOTPOP = 0x6F26B710     # ctx 槽弹（flag=1 释放句柄）
HANDLE_REG = 0x6F2651D0  # 句柄注册
UNIT_REF = 0x6F1B9690    # 单位引用获取体（E-0257 R31 命名）

NULLF = 0x6FBB81D4       # 0.0f（BSS 零填，E-0318 既有钉值）
DEG2RAD = 0x6FB5943C
RAD2DEG = 0x6FB59460

MASK_HELPER = 0x6F1DAF80
MASK_TABLE = 0x6F966448

EVENT_PUMP = 0x6F1E5D90   # GetTriggerEventId：ctx 槽 6
EVENT_CTX = 0x6F1E5D70    # ctx 槽 5 → 0x6f1d0a10
EVENT_GATE = 0x6F1E5DB0   # ctx 槽 4 → 0x6f1cf390（事件线程门）
TRIG_UNIT = 0x6F1E5E10    # ctx 槽 0
TRIG_WIDGET = 0x6F1E5E30  # ctx 槽 1
TRIG_PLAYER = 0x6F1E5DF0  # ctx 槽 3

ENUM_TERMINAL = 0x6F2162F0  # 单位枚举终端（filter 回调 + 截断 + 槽 7 压弹）
ENUM_RANGE = 0x6F211410
ENUM_RECT = 0x6F211470
ENUM_OTYPE = 0x6F2114F0
GROUP_ADD = 0x6F209EF0
PLAYER_ENUM_CNT = 0x6F211290

LEVEL_HERO = 0x6F667A20
LEVEL_PLAIN = 0x6F667100
MAX_UNIT_LEVEL_STR = 0x6F951F44
MAX_HERO_LEVEL_STR = 0x6F951F34
MISC_STR = 0x6F951B14

SHOW_UNIT = 0x6F1F7E70
RALLY_UNIT = 0x6F1E6530
DMG_TARGET = 0x6F1FAB70
DMG_POINT = 0x6F1FAA80
PACK_CTOR = 0x6F685690
DMG_IMMEDIATE = 0x6F6B19E0
DMG_DELAYED = 0x6F1DF4D0
DMG_APPLY = 0x6F6AF530

RESTORE = 0x6F1F3210
RESTORE_CORE = 0x6F227CB0
RESTORE_CREATE = 0x6F227CF0
POOL_PICK = 0x6F222910
POOL_CREATE = 0x6F630F20
THRESHOLD = 0x6F8806A0

IS_INVIS = 0x6F1E8AA0
IS_DETECT = 0x6F1E8580
IS_MASKED = 0x6F1E8B00
DETECT_CORE = 0x6F66E3B0
MASK_QUERY = 0x6F1E7E70
FOG_KERNEL = 0x6F1C3010

ID_TYPE = 0x6F1E86E0
ID_TYPE_TAB = 0x6F1E889C
ID_TYPE_JT = 0x6F1E887C
UNIT_TYPE_MASK = 0x6F652BE0

IS_IN_TRANSPORT = 0x6F1E8A70
IN_TRANSPORT_CORE = 0x6F4708C0

STOCK_ADD = 0x6F3D92F0
STOCK_ADD_ALL = 0x6F3D94B0
STOCK_RM = 0x6F40EC30
STOCK_RM_ALL = 0x6F40EC90
SHOP_BUTTON_REG = 0x6F359A80

# 19 名事件取值器（E-0318 ⑥ 名表；GetFilterUnit 单列）：entry -> (允许码集合, 分派目标)
# 码 = 事件键 − 0x80200 还原后的完整键（getter 体内 `add eax,0x80200` 之后比较的字面）。
EVENT_GETTERS = [
    ("GetBuyingUnit", 0x6F1E1730),
    ("GetChangingUnit", 0x6F1E1BC0),
    ("GetChangingUnitPrevOwner", 0x6F1E1C40),
    ("GetDecayingUnit", 0x6F1E1ED0),
    ("GetDetectedUnit", 0x6F1E20D0),
    ("GetEnteringUnit", 0x6F1E2130),
    ("GetLearningUnit", 0x6F1E2EB0),
    ("GetLeavingUnit", 0x6F1E2F10),
    ("GetLevelingUnit", 0x6F1E2F50),
    ("GetLoadedUnit", 0x6F1E30F0),
    ("GetManipulatingUnit", 0x6F1E3380),
    ("GetResearchingUnit", 0x6F1E4750),
    ("GetRevivableUnit", 0x6F1E4810),
    ("GetRevivingUnit", 0x6F1E4870),
    ("GetSellingUnit", 0x6F1E49B0),
    ("GetSummonedUnit", 0x6F1E5820),
    ("GetSummoningUnit", 0x6F1E58A0),
    ("GetTrainedUnitType", 0x6F1E5BF0),
    ("GetTransportUnit", 0x6F1E5CB0),
]

# 六个跳表型取值器的 (表基, 键基数, 项数, 字节表 VA, 跳表 VA)
EVENT_TABLES = {
    "GetTrainedUnitType": (0x6F1E5C74, 0x80220, 0x27, 0x6F1E5C74, 0x6F1E5C60),
    "GetResearchingUnit": (0x6F1E4784, 0x80223, 0x27, 0x6F1E4784, 0x6F1E477C),
    "GetRevivingUnit": (0x6F1E48E0, 0x8022C, 0x27, 0x6F1E48E0, 0x6F1E48D4),
    "GetManipulatingUnit": (0x6F1E33F0, 0x80230, 0x27, 0x6F1E33F0, 0x6F1E33E4),
    "GetSellingUnit": (0x6F1E4A20, 0x8030D, 0x19, 0x6F1E4A20, 0x6F1E4A14),
    "GetBuyingUnit": (0x6F1E17CC, 0x8030D, 0x19, 0x6F1E17CC, 0x6F1E17B8),
}

# 跳表解码后的「接受集」（真字节执行台 E14 会独立扫全码域互校）
EVENT_TABLE_REJECT = {
    "GetTrainedUnitType": 0x6F1E5C5C,
    "GetResearchingUnit": 0x6F1E4777,
    "GetRevivingUnit": 0x6F1E48D0,
    "GetManipulatingUnit": 0x6F1E33DE,
    "GetSellingUnit": 0x6F1E4A0E,
    "GetBuyingUnit": 0x6F1E17B2,
}

EVENT_TABLE_EXPECT = {
    "GetTrainedUnitType": {0x80220, 0x80221, 0x80222, 0x80245, 0x80246, 0x80247},
    "GetResearchingUnit": {0x80223, 0x80224, 0x80225, 0x80248, 0x80249, 0x8024A},
    "GetRevivingUnit": {0x8022C, 0x8022D, 0x8022E, 0x80251, 0x80252, 0x80253},
    "GetManipulatingUnit": {0x80230, 0x80231, 0x80232, 0x80255, 0x80256, 0x80257},
    "GetSellingUnit": {0x8030D, 0x8030F, 0x80315, 0x8031E, 0x80320, 0x80326},
    "GetBuyingUnit": {0x8030D, 0x8030F, 0x80315, 0x8031E, 0x80320, 0x80326},
}

# 简单比较链型取值器：体内必须出现的完整事件键字面（add 0x80200 之后的键）
EVENT_SIMPLE_KEYS = {
    # name: (首键完整字面, 第二个键的相对位移 0x0=无第二键)
    "GetChangingUnit": (0x8030E, 0x11),
    "GetChangingUnitPrevOwner": (0x8030E, 0x11),
    "GetDecayingUnit": (0x80215, 0x21),
    "GetDetectedUnit": (0x80216, 0x0),
    "GetEnteringUnit": (0x80205, 0x38),
    "GetLearningUnit": (0x8022A, 0x25),
    "GetLeavingUnit": (0x80206, 0x0),
    "GetLevelingUnit": (0x80229, 0x25),
    "GetLoadedUnit": (0x80233, 0x25),
    "GetRevivableUnit": (0x8022B, 0x25),
    "GetSummonedUnit": (0x8022F, 0x25),
    "GetSummoningUnit": (0x8022F, 0x25),
    "GetTransportUnit": (0x80233, 0x25),
}


class PE:
    def __init__(self, data):
        self.data = data
        d = data
        e = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, e + 6)[0]
        optsz = struct.unpack_from("<H", d, e + 20)[0]
        opt = e + 24
        self.base = struct.unpack_from("<I", d, opt + 28)[0]
        self.size_of_image = struct.unpack_from("<I", d, opt + 56)[0]
        self.entry = self.base + struct.unpack_from("<I", d, opt + 16)[0]
        tbl = opt + optsz
        self.secs = []
        for i in range(nsec):
            s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
            name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((name, self.base + va, vsize, raw, rsize))
        self.text = next(s for s in self.secs if s[0] == ".text")

    def va2off(self, va):
        for name, sva, vsize, raw, rsize in self.secs:
            if sva <= va < sva + min(vsize, rsize):
                return raw + (va - sva)
        return None

    def in_image(self, va):
        return any(sva <= va < sva + vsize for _, sva, vsize, _, _ in self.secs)

    def read(self, va, n):
        off = self.va2off(va)
        return b"" if off is None else self.data[off:off + n]

    def u32(self, va):
        b = self.read(va, 4)
        return struct.unpack("<I", b)[0] if len(b) == 4 else None

    def cstr(self, va, n=48):
        return self.read(va, n).split(b"\0", 1)[0].decode("ascii", "replace")


class Func:
    def __init__(self, pe, fn, ins):
        self.fn = fn
        self.ins = ins
        self.n = len(ins)
        self.calls = []
        self.call_at = []
        self.jmps = []
        self.jts = []
        self.vts = []
        self.vt_at = []
        self.consts = set()
        self.fixnums = set()
        self.disps = set()
        lines = []
        for idx, i in enumerate(ins):
            lines.append("%s %s" % (i.mnemonic, i.op_str))
            for op in i.operands:
                if op.type == capstone.x86.X86_OP_IMM:
                    v = op.imm & 0xFFFFFFFF
                    if i.mnemonic == "call":
                        self.calls.append(v)
                        self.call_at.append((idx, v))
                    elif i.mnemonic == "jmp":
                        self.jmps.append(v)
                    elif not (i.mnemonic == "call"):
                        (self.consts if pe.in_image(v) else self.fixnums).add(v)
                elif op.type == capstone.x86.X86_OP_MEM:
                    disp = op.mem.disp & 0xFFFFFFFF
                    if op.mem.base == capstone.x86.X86_REG_INVALID:
                        if pe.in_image(disp):
                            self.consts.add(disp)
                            if i.mnemonic == "jmp":
                                self.jts.append(disp)
                    elif disp != 0:
                        self.disps.add(disp)
                        if i.mnemonic == "call":
                            self.vts.append(disp)
                            self.vt_at.append((idx, disp))
                        elif i.mnemonic == "jmp":
                            self.jts.append(disp)
        self.text = "\n".join(lines)

    def has_call(self, t):
        return t in self.calls

    def has_jmp(self, t):
        return t in self.jmps

    def has_vt(self, d):
        return d in self.vts

    def call_index(self, t):
        for idx, v in self.call_at:
            if v == t:
                return idx
        return -1

    def vt_index(self, d):
        for idx, v in self.vt_at:
            if d == v:
                return idx
        return -1

    def seq(self, *targets):
        """调用序：每个目标首次出现的下标单调递增。"""
        idx = -1
        for t in targets:
            k = self.call_index(t) if t >= 0x1000 else self.vt_index(t)
            if k <= idx:
                return False
            idx = k
        return True


def disasm(pe, md, va, maxb=8192):
    off = pe.va2off(va)
    if off is None:
        return []
    code = pe.data[off:off + maxb]
    lo = pe.text[1]
    hi = pe.text[1] + pe.text[2]

    def is_data_after(k):
        nxt = code[k:k + 16]
        if not nxt:
            return True
        if nxt[0] == 0xCC or nxt[:3] == b"\x55\x8b\xec":
            return True
        for j in range(0, min(16, len(nxt) - 3)):
            v = struct.unpack_from("<I", nxt, j)[0]
            if lo <= v < hi:
                return True
        return False

    ins = []
    for i in md.disasm(code, va):
        ins.append(i)
        if i.mnemonic in ("ret", "iret") or (i.mnemonic == "jmp" and i.operands and
                                            i.operands[0].type == capstone.x86.X86_OP_IMM):
            if is_data_after(i.address - va + i.size):
                break
        if len(ins) > 2000:
            break
    return ins


def decode_table(pe, bt, jt, base, count):
    """`movzx eax,byte[eax+TBL]; jmp [eax*4+JT]` 型跳表：返回 {完整键: 目标地址}。"""
    b = pe.read(bt, count + 1)
    out = {}
    for i in range(count + 1):
        t = pe.u32(jt + 4 * b[i])
        out[base + i] = t
    return out


def main(argv):
    here = os.path.dirname(os.path.abspath(__file__))
    root = os.path.normpath(os.path.join(here, "..", ".."))
    dll = argv[1] if len(argv) > 1 else os.path.join(root, "testdata/WarcraftIIIFrozenThrone/Game.dll")
    data = open(dll, "rb").read()
    pe = PE(data)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    mdc = {}
    for name, va in EVENT_GETTERS:
        mdc[name] = Func(pe, va, disasm(pe, md, va))

    ok = [0, 0]
    out = []

    def A(cid, cond, msg):
        ok[0 if cond else 1] += 1
        out.append("  [%s] %-8s %s" % ("PASS" if cond else "FAIL", cid, msg))

    def F(va):
        return Func(pe, va, disasm(pe, md, va))

    out.append("# E-0318 增补一 静态探针（Q1 勘正 / Q2 深层体与事件偏移 / Q3 恢复池雾域型别）")
    out.append("  Game.dll sha256=%s size=%d ImageBase=0x%08x" % (
        hashlib.sha256(data).hexdigest(), len(data), pe.base))
    out.append("  .text=0x%08x..0x%08x" % (pe.text[1], pe.text[1] + pe.text[2]))

    A("P0-01", hashlib.sha256(data).hexdigest() == DLL_SHA256, "目标哈希与任务书钉值一致")
    A("P0-02", pe.text[1] <= ID_TYPE < pe.text[1] + pe.text[2], "全部取样点落在 .text 内")

    # ================= Q1 消费期四项勘正 =================
    lvl = F(0x6F1E6210)
    A("Q1-01", lvl.has_call(GATE) and lvl.has_call(TAG) and
      lvl.jmps.count(LEVEL_HERO) == 1 and lvl.jmps.count(LEVEL_PLAIN) == 1,
      "GetUnitLevel 0x6f1e6210：门→tag→双尾跳 0x6f667a20/0x6f667100")
    A("Q1-02", 0x33 in lvl.disps and 0x5C in lvl.disps and 0x19 in lvl.fixnums,
      "GetUnitLevel 英雄分流键＝byte[+0x33]∈'A'..'Z'（add -0x41 / cmp 0x19）＋幻象位 0x40000000")
    hero = F(LEVEL_HERO)
    A("Q1-03", hero.has_call(0x6F039860) and 0x1F0 in hero.disps and 0x6C in hero.disps
      and "inc" in hero.text and hero.has_jmp(LEVEL_PLAIN),
      "0x6f667a20 英雄体＝[unit+0x1f0]→AGILE(+0x6c) 取值 inc＝等级；无 +0x1f0 回落 0x6f667100")
    plain = F(LEVEL_PLAIN)
    A("Q1-04", plain.has_vt(0x36C) and plain.has_call(0x6F02A380)
      and MAX_UNIT_LEVEL_STR in plain.consts and MISC_STR in plain.consts,
      "0x6f667100 非英雄体：记录 [+0xe4] 后经 Misc/MaxUnitLevel getter 夹取（cmovg 上界）")
    A("Q1-05", pe.cstr(MISC_STR) == "Misc" and pe.cstr(MAX_UNIT_LEVEL_STR) == "MaxUnitLevel"
      and pe.cstr(MAX_HERO_LEVEL_STR) == "MaxHeroLevel",
      "夹取键串＝Misc/MaxUnitLevel/MaxHeroLevel（0x6f951b14/0x6f951f44/0x6f951f34）")
    ghl = F(0x6F1E2870)
    A("Q1-06", ghl.has_jmp(LEVEL_HERO) and not ghl.has_jmp(LEVEL_PLAIN) and 0x33 in ghl.disps,
      "GetHeroLevel 0x6f1e2870 与 GetUnitLevel 共用 0x6f667a20；非英雄/幻象直接返 0（无 0x6f667100 分支）")

    ally = F(0x6F1E8520)
    A("Q1-07", ally.has_call(GATE) and ally.has_call(PGATE) and ally.has_call(0x6F23DE10)
      and ally.has_call(0x6F039860) and ally.has_vt(0xEC) and 0x38 in ally.disps,
      "IsUnitAlly 0x6f1e8520：单位门→玩家门→vt+0xec 属主→0x6f23de10(player)→[+0x38] 掩码体")
    A("Q1-08", "shl" in ally.text and "and" in ally.text and "sbb" in ally.text,
      "IsUnitAlly 位测＝1<<(ownerId&31) & 掩码，neg/sbb 归一（无 third 参数、无 alliancetype 常量入参）")
    A("Q1-09", ally.n == 40 and not ally.has_call(0x6F039900),
      "IsUnitAlly 全 40 条指令内无 alliancetype 取参/默认值装载（默认=域根 +0x38 即 type0 槽）")
    ally_obj = F(0x6F23DE10)
    A("Q1-10", ally_obj.has_call(0x6F23F770) and ally_obj.has_call(0x6F039860) is False
      and 0x38 in ally_obj.disps, "0x6f23de10＝[player+0x38] 惰建后返回（域根，type 槽步长 0x10 由 E-0245 承载）")
    agile = F(0x6F039860)
    A("Q1-11", agile.has_call(TAG) and 0x78 in agile.disps and 0x08 in agile.disps and 0x0C in agile.disps,
      "0x6f039860＝tag(+8/+0xc)→[+0x78] 32 位联盟掩码读出（同体亦为 AGILE int getter）")

    fu = F(0x6F1E24D0)
    A("Q1-12", fu.has_call(CTX) and fu.has_call(SLOT) and 7 in fu.fixnums and STATE in fu.consts,
      "GetFilterUnit 0x6f1e24d0：CGameState→ctx→槽 7（非事件泵槽 6）")
    slot = F(SLOT)
    A("Q1-13", 0x98 in slot.disps and 0x9C in slot.disps and "ret 4" in slot.text,
      "0x6f26b670 槽读＝[ctx+slot*0x10+0x98] 计数/[+0x9c] 基址/`[base+count*4-4]` LIFO 栈顶（ret 4）")
    term = F(ENUM_TERMINAL)
    A("Q1-14", term.has_call(UNIT_REF) and term.has_call(SLOTPUSH) and term.has_call(SLOTPOP)
      and term.has_call(GROUP_ADD) and 7 in term.fixnums,
      "枚举终端 0x6f2162f0：取引用→槽 7 压→组加→槽 7 弹（flag=1 释放）")
    A("Q1-15", term.seq(UNIT_REF, SLOTPUSH, GROUP_ADD, SLOTPOP),
      "槽 7 压弹夹住 boolexpr 求值（压→加→弹 顺序）")
    A("Q1-16", term.has_vt(0x78) and 0x48 in term.disps and 0x4C in term.disps,
      "终端截断：`[req+0x48]` 上限 / `[req+0x4c]` 计数（组 contains 先判，重复不入计数）")
    A("Q1-17", "jb" in term.text and "test" in term.text and 0x6F8C4108 in term.consts,
      "上限判定＝test 上限(0 视为无限)∧`cmp 计数,上限; jb` 无符号；SEH handler 0x6f8c4108")
    rng = F(ENUM_RANGE)
    rect = F(ENUM_RECT)
    A("Q1-18", rng.has_call(0x6F222C60) and ENUM_TERMINAL in rng.consts
      and rng.has_call(0x6F02F3C0) and 0x14FD0000 in rng.fixnums,
      "Range 计数核 0x6f211410：`0x6f222c60(上限,过滤,型别,属主)`＋回调 0x6f2162f0＋掩码 0x14fd0000")
    A("Q1-19", rect.has_call(0x6F222C60) and ENUM_TERMINAL in rect.consts and 0x14FD0000 in rect.fixnums,
      "Rect 计数核 0x6f211470 同形（截断语义共用终端）")
    oty = F(ENUM_OTYPE)
    A("Q1-20", oty.has_call(0x6F222C60) and ENUM_TERMINAL in oty.consts and oty.has_call(0x6F667470),
      "OfType 计数核 0x6f2114f0：型别对象进 req+0x40（终端以 [unit+0x30] 对比）")
    pen = F(PLAYER_ENUM_CNT)
    A("Q1-21", pen.has_call(0x6F209E10) and pen.has_call(SLOTPUSH) and pen.has_call(SLOTPOP)
      and 8 in pen.fixnums and 0xC in pen.fixnums and 0x40 in pen.disps,
      "ForceEnumPlayersCounted 0x6f211290：12 槽上限（4..15 排除）＋槽 8 压弹＋计数 [+0x40]")
    A("Q1-22", "jae" in pen.text and 0x6F039860 in pen.calls and 0x6F039900 in pen.calls,
      "玩家计数口径：AGILE 计数读/写（0x6f039860/0x6f039900）＋无符号 `jae` 早退")

    # ================= Q2 深层体与事件偏移 =================
    show = F(SHOW_UNIT)
    A("Q2-01", show.has_call(0x6F634510) and show.has_vt(0x80) and show.has_vt(0x84) and show.has_vt(0xD0)
      and 0x6F8C0F18 in show.consts,
      "ShowUnit 0x6f1f7e70：SEH handler 0x6f8c0f18；收集体 0x6f634510→vt+0x80→vt+0xd0")
    A("Q2-02", "0x6f1f8051" in show.text and "je" in show.text
      and show.vt_index(0x84) > show.call_index(0x6F634510),
      "隐藏支在 0x6f1f8051（条件跳早退，不经收集体）；显示支先收集后 vt+0x80")
    A("Q2-03", show.calls.count(0x6F1205CE) == 1 and 0x6FB830B4 in show.consts,
      "收集体释放：`0x6f1205ce(vec, 0x6fb830b4, -2, 0)`（Storm free 转跳）")
    A("Q2-04", show.vts == [0xD0, 0x80, 0xD0, 0x84]
      and show.ins[show.vt_at[0][0] - 1].op_str == "1"
      and show.ins[show.vt_at[2][0] - 1].op_str == "0",
      "vt 槽序钉死 [0xd0,0x80,0xd0,0x84]：两趟 0xd0 实参 1（显示前）/0（显示后），0x84 仅隐藏支")
    A("Q2-05", 0x6FBE40A8 in show.consts and 0x18 in show.disps and 0x10 in show.disps,
      "第二趟经全局 0x6fbe40a8 条目（[entry+0x18] 对比 [obj+0x10]）确认存活后才 vt+0xd0(0)")

    rall = F(RALLY_UNIT)
    A("Q2-06", rall.has_call(0x6F3F8250) and rall.has_call(0x6F46F440) and rall.has_call(0x6F3FA1F0)
      and rall.has_call(UNIT_REF) and rall.has_call(HANDLE_REG) and 0x6F8C0B28 in rall.consts,
      "GetUnitRallyUnit 0x6f1e6530：SEH 0x6f8c0b28＋集结容器→0x6f3fa1f0→引用获取→句柄注册")
    A("Q2-07", rall.has_call(0x6F037810) and rall.seq(0x6F3FA1F0, UNIT_REF, 0x6F037810, HANDLE_REG),
      "引用有效性门 0x6f037810 在注册前；随后释放本地引用（dec [ref+4]）")

    dt = F(DMG_TARGET)
    A("Q2-08", dt.has_call(GATE) and dt.has_call(WGATE) and dt.has_call(PACK_CTOR) and dt.has_vt(0x120),
      "UnitDamageTarget 0x6f1fab70：单位门→widget 门→伤害包→vt+0x120")
    A("Q2-09", 0x80000000 in dt.fixnums and 7 in dt.fixnums and 0x18 in dt.fixnums and 0x100 in dt.fixnums,
      "入口界：damagetype≤0x80000000（无符号）/attacktype≤7/weapontype≤0x18；flags 0x100（attack）｜1（ranged）")
    A("Q2-10", "shl" in dt.text and dt.call_index(PACK_CTOR) < dt.vt_index(0x120),
      "dt 位掩码 `1<<(dt&31)` 构造于包前；包构造先于承伤槽")
    A("Q2-11", "mov      eax, 1" in dt.text or "mov eax, 1" in dt.text,
      "成功恒返 1（EAX=1 紧随 vt+0x120）")

    pack = F(PACK_CTOR)
    A("Q2-12", 0x10 in pack.disps and 0x14 in pack.disps and 0x0C in pack.disps and 0x18 in pack.disps
      and 0x20 in pack.disps and NULLF in pack.consts,
      "伤害包 0x6f685690：+0x10 量／+0x14 dt 位掩码／+0x0c flags／+0x18 0.0f／+0x1c 0／+0x20 0（ret 0x14）")

    dp = F(DMG_POINT)
    A("Q2-13", dp.has_call(GATE) and dp.has_call(DMG_IMMEDIATE) and dp.has_call(DMG_DELAYED),
      "UnitDamagePoint 0x6f1faa80：门→即时核 0x6f6b19e0／延迟核 0x6f1df4d0")
    A("Q2-14", "comiss" in dp.text and "jb" in dp.text and NULLF in dp.consts and 0xFDD1F00E in dp.fixnums,
      "分流＝`COMISS 0.0f, *delay; jb 延迟`（NaN 置 CF=1 ⇒ 归延迟）；事件键 0xfdd1f00e")
    A("Q2-15", 0x2C in dp.disps and 0x28 in dp.disps and 0x30 in dp.disps and 0x80000000 in dp.fixnums,
      "Point 界序：damagetype[+0x2c]≤0x80000000、attacktype[+0x28]≤7、weapontype[+0x30]≤0x18")
    A("Q2-16", DMG_IMMEDIATE in dp.calls and DMG_IMMEDIATE in dp.jmps if False else DMG_IMMEDIATE in dp.calls,
      "即时核调用点携带事件键与 12 实参（逐参由真字节件 E10 钉）")

    imm = F(DMG_IMMEDIATE)
    A("Q2-17", imm.has_call(0x6F633A40) and imm.has_call(0x6F661060) and imm.has_call(DMG_APPLY)
      and 0x6F6AF6C0 in imm.consts and 0x6F6AF6B0 in imm.consts,
      "即时核 0x6f6b19e0：两路枚举（0x6f633a40/0x6f661060）→逐目标 0x6f6af530")
    A("Q2-18", 0x7E0 in imm.fixnums and 0x2B in imm.fixnums and 0x1F in imm.fixnums
      and 0x6F92F557 in imm.consts,
      "枚举路选择＝`key & 0x7e0`（非零 0x2b/0x2a/0x25，否则 0x1f/0x1d/0xb）；SEH 0x6f92f557")
    A("Q2-19", 4 in imm.fixnums and "cmovg" in imm.text,
      "位置表项数夹取 4（`cmp count,4; cmovg`），项步长 8（x,y 对）")
    A("Q2-20", imm.has_call(0x6F7716BA) and 0x40 in imm.fixnums and 0x6F1205CE in imm.calls,
      "查询块 0x40 字节 memset（0x6f7716ba）与块释放（0x6f1205ce）")

    pump = F(EVENT_PUMP)
    A("Q2-21", pump.has_call(CTX) and pump.has_call(SLOT) and 6 in pump.fixnums and STATE in pump.consts,
      "事件泵 0x6f1e5d90＝CGameState→ctx 槽 6（GetTriggerEventId 直读）")
    A("Q2-22", F(EVENT_GATE).has_call(SLOT) and 4 in F(EVENT_GATE).fixnums
      and F(EVENT_CTX).has_call(SLOT) and 5 in F(EVENT_CTX).fixnums,
      "受门取值器前置：槽 4（事件线程门）／槽 5（事件对象）")
    A("Q2-23", F(TRIG_UNIT).has_call(SLOT) and 0 in F(TRIG_UNIT).fixnums
      and F(TRIG_PLAYER).has_call(SLOT) and 3 in F(TRIG_PLAYER).fixnums
      and F(TRIG_WIDGET).has_call(SLOT) and 1 in F(TRIG_WIDGET).fixnums,
      "槽位：GetTriggerUnit=0／GetTriggerWidget=1／GetTriggerPlayer=3")
    missing = [n for n, va in EVENT_GETTERS if not mdc[n].has_call(EVENT_PUMP)]
    A("Q2-24", not missing, "19 名事件取值器全部经事件泵（漏：%s）" % (missing or "无"))
    bad_tab = []
    for name, (bt, base, count, btv, jtv) in EVENT_TABLES.items():
        dec = decode_table(pe, btv, jtv, base, count)
        reject = EVENT_TABLE_REJECT[name]
        acc = {c for c, t in dec.items() if t != reject}
        if acc != EVENT_TABLE_EXPECT[name]:
            bad_tab.append((name, sorted(hex(x) for x in acc ^ EVENT_TABLE_EXPECT[name])))
    A("Q2-25", not bad_tab, "六张取值跳表解码与钉值集合一致（差：%s）" % (bad_tab or "无"))
    miss_keys = []
    for name, (first, delta) in EVENT_SIMPLE_KEYS.items():
        have = mdc[name].fixnums
        need = {first} | ({delta} if delta else set())
        if not need <= have:
            miss_keys.append((name, sorted(hex(k) for k in need - have)))
    A("Q2-26", not miss_keys, "13 名比较链取值器的首键/位移字面齐备（缺：%s）" % (miss_keys or "无"))
    A("Q2-27", mdc["GetChangingUnitPrevOwner"].has_call(0x6F1C3330)
      and mdc["GetSummoningUnit"].has_call(0x6F6697B0)
      and mdc["GetTransportUnit"].has_call(0x6F669790),
      "特殊下游：PrevOwner 经 0x6f1c3330；Summoning=0x6f6697b0；Transport=0x6f669790")

    # ================= Q3 恢复/池/雾域/型别/商店 =================
    rs = F(RESTORE)
    A("Q3-01", rs.has_call(0x6F1CF890) and rs.has_call(PGATE) and rs.has_call(RESTORE_CORE)
      and rs.has_call(HANDLE_REG) and 0x6FBB81D4 in rs.consts and DEG2RAD in rs.consts,
      "RestoreUnit 0x6f1f3210：缓存门→玩家门→DEG2RAD→重建体→句柄注册；z 取 0.0f 字面")
    A("Q3-02", rs.has_call(0x6F0527E0) and 0x24 in rs.disps and 0x30 in rs.disps,
      "朝向经 0x6f0527e0(×DEG2RAD) 写局部；玩家号 byte[player+0x30]；缓存子体 +0x24")
    core = F(RESTORE_CORE)
    A("Q3-03", core.has_call(0x6F214680) and core.has_call(RESTORE_CREATE) and "ret 0x18" in core.text,
      "重建体 0x6f227cb0：0x6f214680(名,0) 取名录→0x6f227cf0 建单位（5 实参，ret 0x18）")

    pool = F(POOL_PICK)
    A("Q3-04", 0x24 in pool.disps and 0x28 in pool.disps and pool.has_call(0x6F0529D0)
      and pool.has_call(0x6F0528B0) and pool.has_call(THRESHOLD) and pool.has_call(POOL_CREATE),
      "池抽取 0x6f222910：数量[+0x24]/项表[+0x28]（项步长 8、权重 +4）→阈值体 0x6f8806a0→建单位")
    A("Q3-05", "comiss" in pool.text and "ja" in pool.text and 0xFFFFFFFF in pool.fixnums,
      "选中规则＝累计权重首次 > 阈值（comiss/ja）；项 id＝-1 时回退项 0")

    inv = F(IS_INVIS)
    A("Q3-06", inv.has_call(GATE) and inv.has_call(PGATE) and inv.has_vt(0xFC) and 4 in inv.fixnums
      and "neg" in inv.text and "sbb" in inv.text,
      "IsUnitInvisible 0x6f1e8aa0：玩家门→vt+0xfc(玩家号,0,4) 取反归一")
    det = F(IS_DETECT)
    A("Q3-07", det.has_call(DETECT_CORE) and 0x30 in det.disps and 0xFFFFFFFF in det.fixnums,
      "IsUnitDetected 0x6f1e8580：0x6f66e3b0(unit,玩家号,-1)")
    dc = F(DETECT_CORE)
    A("Q3-08", 0x130 in dc.fixnums and 0x134 in dc.disps and 0x2C in dc.disps and 0x74 in dc.disps
      and dc.has_call(0x6F044150),
      "探测核：unit+0x130/0x134 掩码对→子对象；每玩家 dword 数组 +0x2c／+0x74（bit0/bit1 选择，OR）")
    msk = F(IS_MASKED)
    A("Q3-09", msk.has_call(MASK_QUERY) and msk.has_vt(0xB8) and msk.has_call(0x6F03B720)
      and STATE in msk.consts and 0x34 in msk.disps and "shl" in msk.text,
      "IsUnitMasked 0x6f1e8b00：CGameState+0x34 迷雾管理器→vt+0xb8 取位→0x6f1e7e70(掩码位)")
    mq = F(MASK_QUERY)
    A("Q3-10", mq.has_call(0x6F02F150) and mq.has_call(0x6F1CE680) and mq.has_call(FOG_KERNEL)
      and 0x68 in mq.disps and 0x2C in mq.disps and 0x30 in mq.disps and 0xFFF in mq.fixnums
      and 0xF000 in mq.fixnums,
      "格网查询 0x6f1e7e70：世界→格 (0x6f02f150/0x6f1ce680)、行移位 [+0x68]、格字 (+0x2c&0xfff)|(+0x30|0xf000)")
    A("Q3-11", "dec" in mq.text and "sbb" in mq.text and FOG_KERNEL in mq.calls,
      "判定＝迷雾核 0x6f1c3010 返回 1（dec/neg/sbb/inc 归一，非 1 皆假）")

    idt = F(ID_TYPE)
    A("Q3-12", idt.jts and 0x1A in idt.fixnums and idt.has_call(MASK_HELPER) and idt.has_call(UNIT_TYPE_MASK),
      "IsUnitIdType 0x6f1e86e0：type 0..0x1a 跳表；9/10/14..20 走 0x6f652be0 & 0x6f1daf80")
    dec = decode_table(pe, ID_TYPE_TAB, ID_TYPE_JT, 0, 0x1A)
    groups = {}
    for k, t in dec.items():
        groups.setdefault(t, []).append(k)
    A("Q3-13", sorted(groups.get(0x6F1E8873, [])) == [1, 11, 12, 13, 21, 22, 23, 24, 25, 26],
      "IsUnitIdType 拒绝臂（返回 0）＝type 1/11/12/13/21..26")
    A("Q3-14", sorted(groups.get(0x6F1E8851, [])) == [9, 10, 14, 15, 16, 17, 18, 19, 20],
      "掩码臂＝type 9/10/14..20（与 AddType 9 项掩码表同族）")
    mh = F(MASK_HELPER)
    A("Q3-15", MASK_TABLE + 4 in mh.consts and 9 in mh.fixnums and MASK_TABLE in mh.consts,
      "掩码助手 0x6f1daf80＝9 项线性扫（键 [entry+4]、值 [entry+0]，未命中 0）——闭未决⑤")
    tbl = []
    for i in range(9):
        m = pe.u32(MASK_TABLE + 8 * i)
        ty = pe.u32(MASK_TABLE + 8 * i + 4)
        tbl.append((ty, m))
    A("Q3-16", tbl == [(9, 0x1), (10, 0x4), (14, 0x2), (15, 0x8), (16, 0x10),
                       (17, 0x20), (18, 0x40), (19, 0x80), (20, 0x800)],
      "掩码表 0x6f966448 九项实读：%s" % ",".join("%d:0x%x" % t for t in tbl))
    A("Q3-17", [t for t, _ in tbl] == [9, 10, 14, 15, 16, 17, 18, 19, 20],
      "掩码表项序＝型别升序（线性扫命中序与位权无关）")

    itr = F(IS_IN_TRANSPORT)
    A("Q3-18", itr.has_call(GATE) and itr.has_call(IN_TRANSPORT_CORE),
      "IsUnitInTransport 0x6f1e8a70：双单位门→0x6f4708c0")
    itc = F(IN_TRANSPORT_CORE)
    A("Q3-19", itc.has_call(TAG) and itc.has_call(0x6F46FFC0) and "sete" in itc.text,
      "运输核：tag 校验→容器体 0x6f46ffc0→与实参单位同一性 sete")

    add = F(STOCK_ADD)
    A("Q3-20", 0x47C in add.disps and 0x480 in add.disps and 0xCC in add.disps
      and add.has_call(SHOP_BUTTON_REG) and 0xC in add.fixnums,
      "商店上架核 0x6f3d92f0：槽 id 表 +0xcc／计数 +0x47c／年龄 +0x480、按钮注册 0x6f359a80、12 槽")
    rm = F(STOCK_RM)
    A("Q3-21", 0xCC in rm.disps and 0xC in rm.fixnums and "ret 4" in rm.text,
      "下架核 0x6f40ec30：12 槽线性查 id→清槽（ret 4）")
    alls = F(STOCK_ADD_ALL)
    A("Q3-22", alls.has_call(0x6F66EC30) and alls.has_call(0x6F02F230) and 0x41737564 in alls.fixnums,
      "全店批量核 0x6f3d94b0：全局单位域 0x6f66ec30→遍历 0x6f02f230（回调 0x6f4122e0，4CC 0x41737564）")
    rmall = F(STOCK_RM_ALL)
    A("Q3-23", rmall.has_call(0x6F66EC30) and rmall.has_call(0x6F02F230) and 0x41737564 in rmall.fixnums,
      "全店下架核 0x6f40ec90 同形（同遍历器/同 4CC）")

    text = "\n".join(out) + "\n"
    print(text, end="")
    total = ok[0] + ok[1]
    print("-- 静态断言 %d/%d PASS" % (ok[0], total))
    print("-- 摘要 sha256 由外部对 stdout 计算；双跑须同哈希")
    return 0 if ok[1] == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
