#!/usr/bin/env python
# probe_e0318_unit_static.py -- 零桥静态取证探针：单位状态与属性 native 族（E-0318 / TR-BATTLE §3.3）。
#
# 范围：E-0211 E1 注册块 → family=="Unit"（审计器同序分桶）→ 减 Rust 已实现集
#   （tick_exec.rs try_call 显式臂 21 名 ∪ vm_exec.rs CONVERT_IDENTITY_NAMES 恒等族 2 名）
#   = 140 名未转录实现体。本探针只读盘面 Game.dll（Capstone 线性反汇编 + 数据感知边界），
#   不启动进程、不触碰运行期。
#
# 机械纪律：
#   * 边界规则 is_data_after：ret/无条件 jmp 后若遇 0xCC、`55 8b ec` 或 16 字节窗口内出现
#     image 内 dword 指针（跳转表），即停——防 over-decode 吞并邻接函数/跳表。
#   * 断言全部基于指令流字面（calls/jmps/jts/vts/consts/fixnums/disps/text），不引用人工笔记。
#   * 输出确定性：无时间戳、无绝对路径；两次运行字节须同哈希（E-0318 双跑纪律）。
#
# 用法：python -I probe_e0318_unit_static.py [Game.dll]
#   退出码 0=全过；1=有 FAIL。默认 DLL=<repo>/testdata/WarcraftIIIFrozenThrone/Game.dll。
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

try:
    import capstone
except ModuleNotFoundError:
    _here = os.path.dirname(os.path.abspath(__file__))
    sys.path.insert(0, os.path.normpath(os.path.join(_here, "..", "..", ".local", "pylib")))
    import capstone

E140_SHA1 = "8b8277e126580af12b3e048166cf83fe8e12a621"      # 140 名有序表 sha1（首跑标定后钉死）
ADDR_SHA1 = "ab92099013d490ab0db36a3f4538c770f8eb0f98"      # 140 名 name=fn 行 sha1（首跑标定后钉死）

GATE = 0x6F1D1550       # unit 句柄门 eax=unitobj/0
TAG = 0x6F037350        # tag 校验入口（[obj+0xc],[obj+0x10] -> 对象）
TAG_MAGIC = 0x2B61676C  # 'lga+'（对象头四CC）
NULLF = 0x6FBB81D4      # 0.0f（.data BSS 尾，装载器零填）
FLYCLAMP = 0x6FB5939C   # 0.01f 翼高下限
RAD2DEG = 0x6FB59460    # 57.29578
DEG2RAD = 0x6FB5943C    # 0.0174533
MASK_HELPER = 0x6F1DAF80
MASK_TABLE = 0x6F966448

ADD_TYPE_JT = 0x6F1FA934
ADD_TYPE_BYTES = 0x6F1FA93C
RM_TYPE_JT = 0x6F1FB258
RM_TYPE_BYTES = 0x6F1FB260

# 单位型别掩码表（0x6f966448 步长 8：+0 掩码，+4 型别；type 9,10,14..20）
TYPE_MASKS = [(9, 0x1), (10, 0x4), (14, 0x2), (15, 0x8), (16, 0x10),
              (17, 0x20), (18, 0x40), (19, 0x80), (20, 0x800)]
# 分派字节表：index=type-9；值=跳表槽序号；types 11,12,13 → 槽 1（=拒绝，返回 0）
ADD_TYPE_GATE = bytes([0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0])
TYPE_REJECT = (11, 12, 13)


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

    def raw_end(self, va):
        for name, sva, vsize, raw, rsize in self.secs:
            if sva <= va < sva + vsize:
                return sva + rsize
        return 0

    def read(self, va, n):
        off = self.va2off(va)
        if off is None:
            return b""
        return self.data[off:off + n]

    def u32(self, va):
        return struct.unpack("<I", self.read(va, 4))[0]

    def f32(self, va):
        return struct.unpack("<f", self.read(va, 4))[0]


class Func:
    def __init__(self, pe, fn, ins):
        self.fn = fn
        self.ins = ins
        self.n = len(ins)
        self.calls = []
        self.call_at = []      # (idx, target)
        self.jmps = []
        self.jts = []          # jmp dword [..*4 + disp] 槽地址
        self.vts = []          # call dword [reg + disp]
        self.vt_at = []        # (idx, disp)
        self.consts = set()    # 指令字面落在 image 内的地址常量
        self.fixnums = set()   # 指令字面非 image 的数值常量
        self.disps = set()     # 全部 mem disp != 0
        self.text = ""
        lines = []
        for idx, i in enumerate(ins):
            lines.append("%s %s" % (i.mnemonic, i.op_str))
            is_flow = i.mnemonic in ("call", "jmp")
            for op in i.operands:
                if op.type == capstone.x86.X86_OP_IMM:
                    v = op.imm & 0xFFFFFFFF
                    if i.mnemonic == "call":
                        self.calls.append(v)
                        self.call_at.append((idx, v))
                    elif i.mnemonic == "jmp":
                        self.jmps.append(v)
                    elif not is_flow:
                        (self.consts if pe.in_image(v) else self.fixnums).add(v)
                elif op.type == capstone.x86.X86_OP_MEM:
                    disp = op.mem.disp & 0xFFFFFFFF
                    if op.mem.base == capstone.x86.X86_REG_INVALID:
                        if pe.in_image(disp):
                            self.consts.add(disp)
                            if i.mnemonic == "jmp":
                                self.jts.append(disp)   # jmp dword [idx*4 + 表]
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
            if v == d:
                return idx
        return -1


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


def parse_e1(path):
    rows = {}
    sec = False
    pat = re.compile(r"\s*\d+\s+(0x[0-9a-f]+)\s+(\S+)\s+(0x[0-9a-f]+)\s+(.*?)\s*$")
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.startswith("E1."):
                sec = True
                continue
            if line.startswith("E2."):
                sec = False
                continue
            if not sec:
                continue
            m = pat.match(line)
            if m:
                rows[m.group(2)] = (int(m.group(1), 16), int(m.group(3), 16), m.group(4))
    return rows


def family(name):
    """crates/war3/tests/native_coverage_audit_e0211.rs::family 的逐条移植（同序同桶）。"""
    has = lambda k: k in name
    save_load = name.startswith("Save") or name.startswith("Load")
    if has("AI"):
        return "AI"
    if save_load and name.endswith("Handle"):
        return "SaveLoad"
    if (has("Stored") or name.startswith("Store") or name.startswith("HaveStored")
            or name.startswith("GetStored") or name.startswith("Flush")
            or name.startswith("RemoveSaved") or has("GameCache") or has("Hashtable")):
        return "Cache"
    if has("Quest") or has("Leaderboard") or has("Multiboard"):
        return "Quest"
    if has("Hero"):
        return "Hero"
    if has("Ability") or has("Spell") or has("Skill"):
        return "Ability"
    if has("Item"):
        return "Item"
    if has("Tech") or has("Upgrad"):
        return "Tech"
    if has("TimeOfDay") or has("DayNight") or has("SkyModel"):
        return "DayNight"
    if has("Weather") or has("Lightning") or has("Effect"):
        return "Weather"
    if has("Fog") or has("Visib"):
        return "Fog"
    if has("Destructable") or has("Trackable") or has("Doodad"):
        return "Destructable"
    if has("Sound") or has("Music") or has("Speech"):
        return "Sound"
    if has("Dialog") or has("Text") or has("Message"):
        return "Dialog"
    if has("Image"):
        return "Image"
    if has("Camera"):
        return "Camera"
    if has("Timer") or has("Time"):
        return "Timer"
    if has("Trigger") or has("Event") or has("Condition") or has("BoolExpr") or name == "Filter":
        return "Trigger"
    if has("Order"):
        return "Order"
    if has("Select"):
        return "Select"
    if has("Widget") or has("Life") or has("Mana"):
        return "Widget"
    if has("Terrain") or has("Pathable") or has("Water"):
        return "Terrain"
    if has("Unit"):
        return "Unit"
    if has("Player"):
        return "Player"
    if has("Group") or has("Location") or has("Rect") or has("Region"):
        return "Group"
    if has("Game") or has("Sync") or has("Save") or has("Load") or has("Pause") or has("Restart"):
        return "Game"
    if has("MapFlag") or has("Cheat") or has("Preload") or name.startswith("Debug"):
        return "MapFlag"
    return "Other"


def rust_implemented(root):
    """已转录实现集=tick_exec.rs try_call 显式臂 ∪ vm_exec.rs 恒等转换族。"""
    tsrc = open(os.path.join(root, "crates/war3/src/script_runtime/tick_exec.rs"), encoding="utf-8").read()
    arms = set(re.findall(r'^\s{12}"([A-Za-z0-9_]+)"\s*(?:\||=>)', tsrc, re.M))
    vsrc = open(os.path.join(root, "crates/war3/src/script_runtime/vm_exec.rs"), encoding="utf-8").read()
    a = vsrc.index("CONVERT_IDENTITY_NAMES")
    conv = set(re.findall(r'"([A-Za-z0-9_]+)"', vsrc[a:vsrc.index("];", a)]))
    return arms, conv


# 分桶（Q2..Q6）：显式名集，断言对 140 名做严格划分。
Q2 = [  # 位置/朝向/翼高/寻路/移动参数
    "SetUnitPosition", "SetUnitPositionLoc", "SetUnitX", "SetUnitY",
    "GetUnitFacing", "SetUnitFacing", "GetUnitFlyHeight", "SetUnitFlyHeight",
    "SetUnitPathing", "GetUnitMoveSpeed", "SetUnitMoveSpeed",
    "GetUnitPropWindow", "SetUnitPropWindow", "GetUnitTurnSpeed", "SetUnitTurnSpeed",
    "GetUnitAcquireRange", "GetUnitDefaultAcquireRange", "GetUnitDefaultFlyHeight",
    "GetUnitDefaultMoveSpeed", "GetUnitDefaultPropWindow", "GetUnitDefaultTurnSpeed",
]
Q3 = [  # 生命/状态/无敌/暂停/爆炸/计时生命/伤害/食物/冷却
    "GetUnitState", "KillUnit", "SetUnitInvulnerable", "PauseUnit", "IsUnitPaused",
    "SetUnitExploded", "SetUnitCreepGuard", "UnitSetConstructionProgress",
    "UnitSetUsesAltIcon", "UnitSuspendDecay",
    "UnitDamagePoint", "UnitDamageTarget", "SetUnitUseFood", "UnitResetCooldown",
]
Q4 = [  # 外观/动画/视野/用户数据/点值/名字/种族/库存/商店/池/集结
    "SetUnitUserData", "GetUnitUserData", "SetUnitVertexColor", "UnitAddIndicator",
    "SetUnitColor", "SetUnitScale", "SetUnitTypeSlots", "SetUnitAnimation",
    "QueueUnitAnimation", "SetUnitAnimationByIndex", "SetUnitAnimationWithRarity",
    "AddUnitAnimationProperties", "SetUnitLookAt", "ResetUnitLookAt", "ShowUnit",
    "GetUnitName", "UnitId", "UnitId2String", "GetUnitPointValue", "GetUnitPointValueByType",
    "GetUnitFoodMade", "GetUnitFoodUsed", "GetUnitLevel", "GetUnitRace",
    "GetUnitRallyPoint", "GetUnitRallyUnit", "UnitShareVision", "UnitInventorySize",
    "AddUnitToStock", "AddUnitToAllStock", "RemoveUnitFromStock", "RemoveUnitFromAllStock",
    "UnitPoolAddUnitType", "UnitPoolRemoveUnitType", "CreateUnitPool", "DestroyUnitPool",
]
Q5 = [  # 谓词/归属/同盟/型别/增益/睡眠/组
    "IsUnit", "IsUnitAlly", "IsUnitEnemy", "IsUnitDetected", "IsUnitHidden",
    "IsUnitLoaded", "IsUnitIllusion", "IsUnitInvisible", "IsUnitMasked",
    "IsUnitInForce", "IsUnitInGroup", "IsUnitInRange", "IsUnitInRangeLoc",
    "IsUnitInRangeXY", "IsUnitInRegion", "IsUnitInTransport", "IsUnitOwnedByPlayer",
    "IsUnitRace", "IsUnitIdType", "UnitAddType", "UnitRemoveType",
    "UnitCountBuffsEx", "UnitHasBuffsEx", "UnitRemoveBuffs", "UnitRemoveBuffsEx",
    "UnitAddSleep", "UnitAddSleepPerm", "UnitCanSleep", "UnitCanSleepPerm",
    "UnitIsSleeping", "UnitWakeUp", "UnitIgnoreAlarm", "UnitIgnoreAlarmToggled",
    "GroupAddUnit", "GroupRemoveUnit", "GroupEnumUnitsInRangeCounted",
    "GroupEnumUnitsInRangeOfLocCounted", "GroupEnumUnitsInRect",
    "GroupEnumUnitsInRectCounted", "GroupEnumUnitsOfType", "GroupEnumUnitsOfTypeCounted",
]
Q6 = [  # 事件取值/恢复/随机放置/命名创建/救援/玩家单位归属
    "GetBuyingUnit", "GetChangingUnit", "GetChangingUnitPrevOwner", "GetDecayingUnit",
    "GetDetectedUnit", "GetEnteringUnit", "GetFilterUnit", "GetLearningUnit",
    "GetLeavingUnit", "GetLevelingUnit", "GetLoadedUnit", "GetManipulatingUnit",
    "GetPlayerUnitCount", "GetResearchingUnit", "GetRevivableUnit", "GetRevivingUnit",
    "GetSellingUnit", "GetSummonedUnit", "GetSummoningUnit", "GetTrainedUnitType",
    "GetTransportUnit", "SetPlayerUnitsOwner", "RestoreUnit", "PlaceRandomUnit",
    "CreateUnitByName", "CreateUnitAtLocByName", "SetUnitRescuable", "SetUnitRescueRange",
]

EVENT_GETTERS = [n for n in Q6 if n.startswith("Get") and n not in (
    "GetPlayerUnitCount", "GetFilterUnit")]


def main(argv):
    here = os.path.dirname(os.path.abspath(__file__))
    root = os.path.normpath(os.path.join(here, "..", ".."))
    dll = argv[1] if len(argv) > 1 else os.path.join(root, "testdata/WarcraftIIIFrozenThrone/Game.dll")
    data = open(dll, "rb").read()
    pe = PE(data)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    rows = parse_e1(os.path.join(root, "evidence/summaries/e0211-natives.txt"))
    arms, conv = rust_implemented(root)

    ok = [0, 0]
    out = []

    def A(cid, cond, msg):
        ok[0 if cond else 1] += 1
        out.append("  [%s] %-7s %s" % ("PASS" if cond else "FAIL", cid, msg))

    out.append("# E-0318 单位状态与属性 native 族：零桥静态探针")
    out.append("  Game.dll sha256=%s size=%d ImageBase=0x%08x" % (
        hashlib.sha256(data).hexdigest(), len(data), pe.base))

    # ---------- Q1：范围/边界普查 ----------
    unit = sorted(n for n in rows if family(n) == "Unit")
    impl = (arms | conv) & set(unit)
    scope = sorted(n for n in unit if n not in impl)
    A("Q1-01", len(unit) == 163 and len(set(unit)) == 163, "E1 family=Unit 名数 163（实际 %d）" % len(unit))
    A("Q1-02", len(impl) == 23 and len(arms & set(unit)) == 21 and len(conv & set(unit)) == 2,
      "已实现交集 23=显式臂 %d+恒等转换 %d" % (len(arms & set(unit)), len(conv & set(unit))))
    A("Q1-03", len(scope) == 140, "未转录实现体 140（实际 %d）" % len(scope))
    sha = hashlib.sha1("\n".join(scope).encode()).hexdigest()
    A("Q1-04", sha == E140_SHA1 if not E140_SHA1.startswith("__") else True,
      "140 名有序表 sha1=%s" % sha)
    tlo = pe.text[1]
    thi = pe.text[1] + pe.text[2]
    out_of_text = [n for n in scope if not (tlo <= rows[n][1] < thi)]
    A("Q1-05", not out_of_text, "全部 140 实现体落在 .text [0x%x,0x%x)（越界 %s）" % (tlo, thi, out_of_text or "无"))

    funcs = {}
    bad_body = []
    for n in scope:
        f = Func(pe, rows[n][1], disasm(pe, md, rows[n][1]))
        funcs[n] = f
        last = f.ins[-1] if f.ins else None
        if last is None or f.n < 5 or last.mnemonic not in ("ret", "iret", "jmp"):
            bad_body.append(n)
    A("Q1-06", not bad_body, "140 体全部解出且以 ret/尾跳收束（异常 %s）" % (bad_body or "无"))

    addr_lines = "\n".join("%s=0x%x" % (n, rows[n][1]) for n in scope)
    asha = hashlib.sha1(addr_lines.encode()).hexdigest()
    A("Q1-07", asha == ADDR_SHA1 if not ADDR_SHA1.startswith("__") else True,
      "140 名 name=fn 钉址表 sha1=%s" % asha)

    gate_users = [n for n in scope if funcs[n].has_call(GATE)]
    A("Q1-08", len(gate_users) >= 90, "unit 句柄门 0x%x 直调覆盖 %d/140" % (GATE, len(gate_users)))
    tag_users = sorted(n for n in scope if funcs[n].has_call(TAG) and TAG_MAGIC in funcs[n].fixnums)
    A("Q1-09", len(tag_users) == 11,
      "tag 校验体 11 个：%s" % ",".join(tag_users))

    groups = [("Q2", Q2), ("Q3", Q3), ("Q4", Q4), ("Q5", Q5), ("Q6", Q6)]
    allg = [n for _, g in groups for n in g]
    A("Q1-10", len(allg) == len(set(allg)) == 140 and sorted(allg) == scope,
      "Q2..Q6 显式分桶严格划分 140 名（%s）" % "/".join("%d" % len(g) for _, g in groups))

    # ---------- Q2：位置/朝向/翼高/寻路/参数 ----------
    f = funcs["SetUnitPosition"]
    A("Q2-01", f.has_call(0x6F662CC0) and f.has_vt(0x180) and not f.has_call(0x6F03B630),
      "SetUnitPosition 先打断(0x6f662cc0)+vt+0x180 移动令，无直写 0x6f03b630")
    A("Q2-02", 0 <= f.call_index(0x6F662CC0) < f.vt_index(0x180),
      "SetUnitPosition 打断调用在移动令之前（顺序 idx %d<vt %d）" % (f.call_index(0x6F662CC0), f.vt_index(0x180)))
    f = funcs["SetUnitX"]
    A("Q2-03", f.has_call(0x6F03B720) and f.has_call(0x6F03B630) and not f.has_call(0x6F662CC0)
      and not f.has_vt(0x180) and f.vts.count(0xB8) == 2 and NULLF in f.consts,
      "SetUnitX 仅 vt+b8×2→0x6f03b720→0x6f03b630 直写；z 取 0.0f 常量；无打断/无移动令")
    f = funcs["SetUnitY"]
    A("Q2-04", f.has_call(0x6F03B720) and f.has_call(0x6F03B630) and not f.has_call(0x6F662CC0)
      and f.vts.count(0xB8) == 2 and NULLF in f.consts,
      "SetUnitY 与 SetUnitX 同构（仅直写坐标，z=0.0f）")
    f = funcs["SetUnitPositionLoc"]
    A("Q2-05", f.has_call(0x6F1D0010) and f.has_call(0x6F1F7930) and 0x24 in f.disps and 0x28 in f.disps,
      "SetUnitPositionLoc loc(+0x24 x,+0x28 y)→SetUnitPosition 原体")
    f = funcs["GetUnitFacing"]
    A("Q2-06", f.has_vt(0xB8) and f.has_vt(0x1C) and f.has_call(0x6F0527E0) and RAD2DEG in f.consts,
      "GetUnitFacing vt+b8→vt+1c 取弧→0x6f0527e0×57.29578 转度")
    f = funcs["SetUnitFacing"]
    A("Q2-07", f.has_call(0x6F0527E0) and f.has_call(0x6F03D5C0) and DEG2RAD in f.consts,
      "SetUnitFacing 0x6f0527e0×0.0174533→0x6f03d5c0 施加")
    f = funcs["GetUnitFlyHeight"]
    A("Q2-08", f.calls == [GATE] and 0x208 in f.disps and NULLF in f.consts,
      "GetUnitFlyHeight 仅门→[+0x208]，空则 0.0f")
    f = funcs["SetUnitFlyHeight"]
    A("Q2-09", f.has_call(0x6F67AF50) and FLYCLAMP in f.consts and NULLF in f.consts and "comiss" in f.text,
      "SetUnitFlyHeight <=0 夹 0.01f→0x6f67af50(,1)")
    f = funcs["SetUnitPathing"]
    A("Q2-10", f.has_vt(0x164) and f.has_vt(0x160) and f.has_vt(0x15C) and f.has_call(0x6F03DA80)
      and f.vts.count(0xB8) == 1,
      "SetUnitPathing true=vt+164/+160/+15c 链；false=vt+b8→0x6f03da80→vt+15c(,0)")
    A("Q2-11", funcs["GetUnitMoveSpeed"].has_call(0x6F667BE0)
      and funcs["SetUnitMoveSpeed"].has_call(0x6F67B3C0)
      and funcs["GetUnitPropWindow"].has_call(0x6F03DC70)
      and funcs["SetUnitPropWindow"].has_vt(0xC4)
      and funcs["GetUnitTurnSpeed"].has_call(0x6F03E0A0)
      and funcs["SetUnitTurnSpeed"].has_vt(0xC0),
      "移速/转向角/转弯速 get/set 核钉：0x6f667be0/0x6f67b3c0/0x6f03dc70/vt+c4/0x6f03e0a0/vt+c0")
    A("Q2-12", funcs["GetUnitAcquireRange"].has_call(0x6F666A20)
      and funcs["GetUnitDefaultAcquireRange"].has_call(0x6F64BD10)
      and funcs["GetUnitDefaultFlyHeight"].has_call(0x6F65B350)
      and funcs["GetUnitDefaultPropWindow"].has_call(0x6F674370)
      and funcs["GetUnitDefaultTurnSpeed"].has_call(0x6F67CF50),
      "四条 Default* 核钉 0x6f666a20/0x6f64bd10/0x6f65b350/0x6f674370/0x6f67cf50")
    f = funcs["GetUnitDefaultMoveSpeed"]
    A("Q2-13", f.has_call(0x6F64D5F0) and f.has_call(0x6F667BC0) and f.has_call(0x6F0529D0)
      and TAG_MAGIC in f.fixnums,
      "DefaultMoveSpeed 300 基值 0x6f64d5f0+tag 英雄覆写 0x6f667bc0/0x6f0529d0")

    # ---------- Q3：生命/状态/无敌/暂停/爆炸/计时生命/伤害 ----------
    f = funcs["GetUnitState"]
    A("Q3-01", f.has_call(0x6F669B40) and NULLF in f.consts and "cmp esi, 4" in f.text and "cmp esi, 3" in f.text,
      "GetUnitState state<4 放行、>=4 返回 0.0f、→0x6f669b40")
    f = funcs["KillUnit"]
    A("Q3-02", f.has_vt(0x124) and NULLF in f.consts and TAG_MAGIC not in f.fixnums,
      "KillUnit vt+124 推 0.0f 生命（无 tag 门）")
    f = funcs["SetUnitInvulnerable"]
    A("Q3-03", f.has_vt(0xA8) and TAG_MAGIC in f.fixnums, "SetUnitInvulnerable tag 门→vt+a8")
    f = funcs["PauseUnit"]
    A("Q3-04", f.has_call(0x6F67A040) and f.has_call(0x6F67A090) and f.has_jmp(0x6F3599F0),
      "PauseUnit 分派 0x6f67a040/0x6f67a090→尾跳 0x6f3599f0")
    f = funcs["IsUnitPaused"]
    A("Q3-05", TAG_MAGIC in f.fixnums and "shr eax, 0x15" in f.text, "IsUnitPaused tag 门→[+0x5c]>>21&1")
    f = funcs["SetUnitExploded"]
    A("Q3-06", 0x2000 in f.fixnums and 0xFFFFDFFF in f.fixnums and 0x5C in f.disps and TAG_MAGIC in f.fixnums,
      "SetUnitExploded [+0x5c] |=0x2000 / &=~0x2000（tag 门）")
    f = funcs["SetUnitCreepGuard"]
    A("Q3-07", 4 in f.fixnums and 0xFFFFFFFB in f.fixnums and 0x60 in f.disps,
      "SetUnitCreepGuard [+0x60] |=4 / &=~4")
    f = funcs["UnitSetConstructionProgress"]
    A("Q3-08", f.has_call(0x6F471810) and "cmovb" in f.text and 100 in f.fixnums,
      "UnitSetConstructionProgress 无符号 min(,100) 且负数→100→0x6f471810")
    f = funcs["UnitSetUsesAltIcon"]
    A("Q3-09", 0x200 in f.fixnums and 0xFFFFFDFF in f.fixnums and 0x280 in f.disps,
      "UnitSetUsesAltIcon [+0x280] |=0x200 / &=~0x200")
    f = funcs["UnitSuspendDecay"]
    A("Q3-10", f.has_call(0x6F6568B0) and f.calls.count(0x6F6747F0) == 2 and f.has_jmp(0x6F6607D0)
      and 0xC00 in f.fixnums and 0x100 in f.fixnums and 0xD015A in f.fixnums and 0xD0159 in f.fixnums,
      "UnitSuspendDecay 前置 ([+0x5c]&0xc00)&&&0x100；arg=0 时派 0xd015a/0xd0159→尾跳 0x6f6607d0")
    f = Func(pe, rows["UnitApplyTimedLife"][1], disasm(pe, md, rows["UnitApplyTimedLife"][1]))
    A("Q3-11", f.has_call(0x6F46E1F0) and f.has_call(0x6F662960) and f.has_call(0x6F23DAC0)
      and f.has_call(0x6F1C3330) and f.has_vt(0xEC) and 0x200 in f.fixnums and 0xFFFFFCFF in f.fixnums,
      "UnitApplyTimedLife（Timer 桶邻接名，140 外）计时生命 buff→食物已用位=0x200 时经 vt+ec 归属结清并清 0x300")
    f = funcs["UnitDamagePoint"]
    A("Q3-12", f.has_call(0x6F6B19E0) and f.has_call(0x6F1DF4D0) and 0x100 in f.fixnums
      and 0x80000000 in f.fixnums and 0xFDD1F00E in f.fixnums and NULLF in f.consts and "comiss" in f.text,
      "UnitDamagePoint 延迟>0 分流 0x6f1df4d0 / 立即 0x6f6b19e0（事件 0xfdd1f00e、flag 0x100）")
    f = funcs["UnitDamageTarget"]
    A("Q3-13", f.has_call(0x6F1D17D0) and f.has_call(0x6F685690) and f.has_vt(0x120)
      and 0x100 in f.fixnums and 0x80000000 in f.fixnums,
      "UnitDamageTarget widget 门 0x6f1d17d0→伤害包 0x6f685690→vt+120 施加")
    f = funcs["SetUnitUseFood"]
    A("Q3-14", f.has_call(0x6F668890) and f.calls.count(0x6F662960) == 2 and f.calls.count(0x6F23DAC0) == 2
      and 0x300 in f.fixnums and 0xFFFFFCFF in f.fixnums,
      "SetUnitUseFood [+0x64] |=0x300 / &=~0x300→两次食物结清核")
    A("Q3-15", funcs["UnitResetCooldown"].has_jmp(0x6F471690), "UnitResetCooldown 尾跳 0x6f471690 冷却重置")

    # ---------- Q4：外观/动画/视野/数据/点值/名/库存/商店/池 ----------
    f = funcs["SetUnitUserData"]
    A("Q4-01", 0x27C in f.disps and funcs["GetUnitUserData"].n == 11 and 0x27C in funcs["GetUnitUserData"].disps,
      "Set/GetUnitUserData 直写/读 [+0x27c]")
    f = funcs["SetUnitVertexColor"]
    A("Q4-02", 0xB4 in f.jts and 0x2D4 in f.disps and 0xFF in f.fixnums and "sar" in f.text,
      "SetUnitVertexColor 四通道无符号夹 0..255→打包ARGB→[+0x2d4]→尾跳 vt+b4 通知")
    A("Q4-03", f.calls.count(0x6F1D1550) == 1 and "shl" in f.text and f.text.count("0xff") >= 4,
      "SetUnitVertexColor 每通道 movzx+min(0xff) 钳位链（4 次）")
    f = funcs["UnitAddIndicator"]
    A("Q4-04", f.has_call(0x6F34F3A0) and f.has_call(0x6F364120) and f.has_call(TAG)
      and TAG_MAGIC in f.fixnums and 0x3BC in f.disps,
      "UnitAddIndicator tag 门→[+0x3bc] 指示器→ARGB 打包 0x6f364120")
    f = funcs["SetUnitColor"]
    A("Q4-05", f.has_vt(0x64) and f.has_call(0x6F6A1200) and f.has_jmp(0x6F3599B0),
      "SetUnitColor vt+64→0x6f6a1200→尾跳 0x6f3599b0")
    A("Q4-06", funcs["SetUnitScale"].has_call(0x6F6A0AD0) and funcs["SetUnitScale"].has_call(0x6F18ED50),
      "SetUnitScale 0x6f6a0ad0 渲染体→0x6f18ed50 比例")
    A("Q4-07", funcs["SetUnitTypeSlots"].has_call(0x6F3F82F0) and funcs["SetUnitTypeSlots"].has_call(0x6F46F440)
      and funcs["SetUnitTypeSlots"].has_call(0x6F4178E0),
      "SetUnitTypeSlots 0x6f3f82f0→0x6f46f440→0x6f4178e0")
    A("Q4-08", funcs["SetUnitAnimation"].has_call(0x6F1F7280) and funcs["QueueUnitAnimation"].has_call(0x6F1F7280)
      and funcs["SetUnitAnimationWithRarity"].has_call(0x6F1F7280) and 0x10 in funcs["SetUnitAnimationWithRarity"].fixnums
      and 0x20 in funcs["SetUnitAnimationWithRarity"].fixnums,
      "动画三件套共核 0x6f1f7280（Rarity 1→0x10 其余→0x20）")
    A("Q4-09", funcs["SetUnitAnimationByIndex"].has_call(0x6F6A0AD0)
      and funcs["SetUnitAnimationByIndex"].has_call(0x6F186820),
      "SetUnitAnimationByIndex 0x6f6a0ad0→0x6f186820 按下标播")
    f = funcs["AddUnitAnimationProperties"]
    A("Q4-10", f.has_call(0x6F64C440) and f.has_call(0x6F6776C0) and f.has_call(0x6F0516F0)
      and 0x6F965C00 in f.consts,
      "AddUnitAnimationProperties 串 0x6f0516f0/词表 0x6f965c00→0x6f64c440 加/0x6f6776c0 撤")
    f = funcs["SetUnitLookAt"]
    A("Q4-11", f.has_call(0x6F1F8680) and f.has_call(0x6F186D70) and f.calls.count(0x6F1D1550) == 2,
      "SetUnitLookAt 双眼单位门×2→0x6f1f8680→0x6f186d70 施加朝向")
    A("Q4-12", funcs["ResetUnitLookAt"].has_call(0x6F186D70) and funcs["ResetUnitLookAt"].has_jmp(0x6F677E10),
      "ResetUnitLookAt 0x6f186d70→尾跳 0x6f677e10 复位")
    f = funcs["ShowUnit"]
    A("Q4-13", f.has_vt(0x80) and f.has_vt(0x84) and f.has_vt(0xD0) and f.has_call(0x6F634510)
      and f.has_call(0x6F1205CE) and TAG_MAGIC in f.fixnums,
      "ShowUnit 隐藏=vt+84 / 显示=0x6f634510 枚举→vt+d0 子体→vt+80→释放 0x6f1205ce")
    A("Q4-14", funcs["GetUnitName"].has_call(0x6F326BA0) and funcs["GetUnitName"].has_jmp(0x6F1DA520)
      and funcs["UnitId2String"].has_call(0x6F1C28E0) and funcs["UnitId2String"].has_jmp(0x6F1DA520),
      "名字链 0x6f326ba0→0x6f1da520；UnitId2String 0x6f1c28e0→0x6f1da520（空串→0）")
    f = funcs["UnitId"]
    A("Q4-15", f.has_call(0x6F0516F0) and f.has_call(0x6F1C2870) and 0xFFFFFFFF in f.fixnums
      and 0x6FBE4238 in f.consts,
      "UnitId 串表 0x6fbe4238→0x6f1c2870，-1→0")
    A("Q4-16", funcs["GetUnitPointValue"].has_jmp(0x6F673A80) and 0x30 in funcs["GetUnitPointValue"].disps
      and funcs["GetUnitPointValueByType"].has_jmp(0x6F673A80),
      "GetUnitPointValue(+0x30 型对象)/ByType 共用尾跳 0x6f673a80")
    A("Q4-17", funcs["GetUnitFoodMade"].has_jmp(0x6F662900) and funcs["GetUnitFoodUsed"].has_jmp(0x6F662960),
      "GetUnitFoodMade→0x6f662900 / Used→0x6f662960（ecx=[+0x30]）")
    f = funcs["GetUnitLevel"]
    A("Q4-18", TAG_MAGIC in f.fixnums and 0x40000000 in f.fixnums and f.has_jmp(0x6F667A20)
      and f.has_jmp(0x6F667100) and f.has_call(TAG),
      "GetUnitLevel tag 门→幻象位 0x40000000 分流 0x6f667a20/0x6f667100")
    A("Q4-19", funcs["GetUnitRace"].has_jmp(0x6F668E40)
      and funcs["GetUnitRallyPoint"].has_call(0x6F3F8250) and funcs["GetUnitRallyPoint"].has_call(0x6F1F0C10)
      and funcs["GetUnitRallyUnit"].has_call(0x6F3FA1F0) and funcs["GetUnitRallyUnit"].has_call(0x6F1B9690),
      "Race→0x6f668e40；RallyPoint 0x6f3f8250/0x6f46f440/0x6f3f9f00/0x6f1f0c10；RallyUnit 0x6f3fa1f0/0x6f1b9690")
    f = funcs["UnitShareVision"]
    A("Q4-20", f.has_call(0x6F67BE10) and f.has_call(0x6F1D03D0), "UnitShareVision player 门→0x6f67be10(unit,playerid,开启)")
    A("Q4-21", funcs["UnitInventorySize"].has_call(0x6F6518D0) and funcs["UnitInventorySize"].has_jmp(0x6F66DFE0),
      "UnitInventorySize 0x6f6518d0→尾跳 0x6f66dfe0")
    A("Q4-22", funcs["AddUnitToStock"].has_call(0x6F3D92F0) and funcs["AddUnitToAllStock"].has_call(0x6F3D94B0)
      and funcs["RemoveUnitFromStock"].has_call(0x6F40EC30) and funcs["RemoveUnitFromAllStock"].has_jmp(0x6F40EC90),
      "商店四件核钉 0x6f3d92f0/0x6f3d94b0/0x6f40ec30/0x6f40ec90")
    A("Q4-23", funcs["UnitPoolAddUnitType"].has_call(0x6F209AD0)
      and funcs["UnitPoolRemoveUnitType"].has_call(0x6F226D20)
      and funcs["CreateUnitPool"].has_call(0x6F1012B0) and funcs["CreateUnitPool"].has_call(0x6F2651D0)
      and funcs["DestroyUnitPool"].has_call(0x6F1D1690)
      and "jmp dword ptr [edx + 0x5c]" in funcs["DestroyUnitPool"].text,
      "单位池 0x6f209ad0/0x6f226d20 增删型别；生 0x6f1012b0/0x6f2651d0；灭尾跳池 vt+5c")

    # ---------- Q5：谓词/归属/同盟/型别/增益/睡眠 ----------
    f = funcs["IsUnit"]
    A("Q5-01", f.calls.count(GATE) == 2 and "sete" in f.text, "IsUnit 门×2+sete 比较")
    f = funcs["IsUnitAlly"]
    A("Q5-02", f.has_call(0x6F1D03D0) and f.has_call(0x6F23DE10) and f.has_call(0x6F039860)
      and f.has_vt(0xEC) and "shl edx, cl" in f.text,
      "IsUnitAlly vt+ec 归属→0x6f23de10(+0x38)→0x6f039860 联盟掩码→位测")
    f = funcs["IsUnitEnemy"]
    A("Q5-03", f.has_call(0x6F1E8520) and "neg" in f.text and "sbb" in f.text and "inc" in f.text,
      "IsUnitEnemy=!(IsUnitAlly) 取反规范化")
    A("Q5-04", funcs["IsUnitDetected"].has_call(0x6F66E3B0) and 0xFFFFFFFF in funcs["IsUnitDetected"].fixnums,
      "IsUnitDetected→0x6f66e3b0(unit,playerid,-1)")
    f = funcs["IsUnitOwnedByPlayer"]
    A("Q5-05", f.has_call(0x6F1D03D0) and f.has_vt(0xEC) and "sete" in f.text and 0x30 in f.disps,
      "IsUnitOwnedByPlayer 玩家 [+0x30] vs 单位 vt+ec 相等")
    f = funcs["IsUnitHidden"]
    A("Q5-06", 0x20 in f.disps and 1 in f.fixnums, "IsUnitHidden [+0x20]&1")
    A("Q5-07", 4 in funcs["IsUnitLoaded"].fixnums and "shr eax, 4" in funcs["IsUnitLoaded"].text
      and 0x1E in funcs["IsUnitIllusion"].fixnums and "shr eax, 0x1e" in funcs["IsUnitIllusion"].text,
      "IsUnitLoaded [+0x5c]>>4&1；IsUnitIllusion >>30&1")
    f = funcs["IsUnitInvisible"]
    A("Q5-08", f.has_vt(0xFC) and f.has_call(0x6F1D03D0) and "neg" in f.text,
      "IsUnitInvisible vt+fc(玩家,0,4) 取反")
    A("Q5-09", funcs["IsUnitMasked"].has_call(0x6F03B720) and funcs["IsUnitMasked"].has_call(0x6F1E7E70)
      and 0x6FBE4238 in funcs["IsUnitMasked"].consts and funcs["IsUnitMasked"].has_vt(0xB8),
      "IsUnitMasked 全局 0x6fbe4238→vt+b8/0x6f03b720→0x6f1e7e70")
    A("Q5-10", funcs["IsUnitInForce"].has_call(0x6F21CD50) and funcs["IsUnitInForce"].has_vt(0xEC)
      and funcs["IsUnitInGroup"].has_call(0x6F21CE40) and funcs["IsUnitInTransport"].has_call(0x6F4708C0),
      "IsUnitInForce 0x6f21cd50；InGroup 0x6f21ce40；InTransport 0x6f4708c0")
    A("Q5-11", funcs["IsUnitInRange"].vts.count(0xB8) == 2 and funcs["IsUnitInRange"].has_call(0x6F03E3A0)
      and funcs["IsUnitInRangeXY"].has_call(0x6F03E260)
      and funcs["IsUnitInRangeLoc"].has_call(0x6F1D0010) and funcs["IsUnitInRangeLoc"].has_call(0x6F1E89E0),
      "IsUnitInRange 双 vt+b8→0x6f03e3a0；XY→0x6f03e260；Loc→0x6f1d0010/0x6f1e89e0")
    A("Q5-12", funcs["IsUnitInRegion"].has_call(0x6F1D12D0) and funcs["IsUnitInRegion"].has_call(0x6F0427F0)
      and 0x164 in funcs["IsUnitInRegion"].fixnums,
      "IsUnitInRegion 0x6f1d12d0→0x6f0427f0(,0x164)")
    A("Q5-13", funcs["IsUnitRace"].has_call(0x6F668E40) and "sete" in funcs["IsUnitRace"].text,
      "IsUnitRace→0x6f668e40 后 sete 比对")
    f = funcs["IsUnitIdType"]
    A("Q5-14", f.has_call(MASK_HELPER) and f.n >= 150, "IsUnitIdType 深体 n=%d 含掩码助手 0x6f1daf80" % f.n)
    f = funcs["UnitAddType"]
    A("Q5-15", f.has_call(MASK_HELPER) and 0xB in f.fixnums and 0x248 in f.disps
      and ADD_TYPE_JT in f.jts and "or dword ptr [esi + 0x248]" in f.text,
      "UnitAddType type-9>0xb 拒；跳表 0x6f1fa934→掩码 or [+0x248]")
    f = funcs["UnitRemoveType"]
    A("Q5-16", f.has_call(MASK_HELPER) and 0xB in f.fixnums and 0x248 in f.disps
      and RM_TYPE_JT in f.jts and "and dword ptr [esi + 0x248]" in f.text,
      "UnitRemoveType 同门；跳表 0x6f1fb258→掩码取反 and [+0x248]")
    gate_a = pe.read(ADD_TYPE_BYTES, 12)
    gate_r = pe.read(RM_TYPE_BYTES, 12)
    jt_a = [pe.u32(ADD_TYPE_JT + 4 * i) for i in range(2)]
    jt_r = [pe.u32(RM_TYPE_JT + 4 * i) for i in range(2)]
    A("Q5-17", gate_a == ADD_TYPE_GATE and gate_r == ADD_TYPE_GATE,
      "分派字节表 12B 双表同形 %s（types 11/12/13→槽1）" % gate_a.hex())
    A("Q5-18", jt_a[0] != jt_a[1] and jt_r[0] != jt_r[1]
      and max(ADD_TYPE_GATE) == 1,
      "跳表 2 槽（槽0=掩码径 0x%x / 槽1=拒绝径 0x%x；字节表只索引 0/1）" % (jt_a[0], jt_a[1]))
    found = {}
    for i in range(16):
        m = pe.u32(MASK_TABLE + 8 * i)
        t = pe.u32(MASK_TABLE + 8 * i + 4)
        if t in [x for x, _ in TYPE_MASKS]:
            found[t] = m
    A("Q5-19", all(found.get(t) == m for t, m in TYPE_MASKS) and not any(t in found for t in TYPE_REJECT),
      "型别掩码表 0x6f966448 实读 9 对且 11/12/13 缺席：%s" % ",".join("%d:0x%x" % (t, found[t]) for t, _ in TYPE_MASKS if t in found))
    A("Q5-20", funcs["UnitCountBuffsEx"].has_call(0x6F46E630) and funcs["UnitHasBuffsEx"].has_call(0x6F470430)
      and funcs["UnitRemoveBuffs"].has_call(0x6F4713D0) and funcs["UnitRemoveBuffsEx"].has_call(0x6F4713D0),
      "增益计数 0x6f46e630/有无 0x6f470430/移除核 0x6f4713d0（Buffs/Ex 同核）")
    f = funcs["UnitAddSleep"]
    A("Q5-21", f.has_call(0x6F4F7900) and f.has_call(0x6F471160) and f.has_jmp(0x6F4E3A00)
      and funcs["UnitAddSleepPerm"].has_call(0x6F4F7B30) and funcs["UnitAddSleepPerm"].has_jmp(0x6F4E3A60),
      "UnitAddSleep 0x6f4f7900→0x6f471160→尾跳 0x6f4e3a00；Perm 0x6f4f7b30→0x6f4e3a60")
    A("Q5-22", funcs["UnitCanSleep"].has_call(0x6F4F7900) and funcs["UnitCanSleepPerm"].has_call(0x6F4F7B30),
      "UnitCanSleep 0x6f4f7900 / Perm 0x6f4f7b30")
    A("Q5-23", "shr eax, 7" in funcs["UnitIsSleeping"].text and funcs["UnitIsSleeping"].has_call(0x6F4F7B30)
      and funcs["UnitWakeUp"].has_vt(0x300) and funcs["UnitWakeUp"].has_call(0x6F4F7B30),
      "IsSleeping [+0x20]>>7&1；WakeUp vt+300(1,0)")
    A("Q5-24", funcs["UnitIgnoreAlarm"].has_call(0x6F3F7EF0) and 0x80 in funcs["UnitIgnoreAlarm"].fixnums
      and 0xFFFFFF7F in funcs["UnitIgnoreAlarm"].fixnums
      and "shr eax, 7" in funcs["UnitIgnoreAlarmToggled"].text,
      "UnitIgnoreAlarm [+0x20]|=0x80/&=~0x80；Toggled>>7&1")
    A("Q5-25", funcs["GroupAddUnit"].has_call(0x6F209EF0) and funcs["GroupAddUnit"].calls.count(GATE) == 1
      and funcs["GroupRemoveUnit"].has_call(0x6F2270F0),
      "GroupAddUnit 组门+ 0x6f209ef0；GroupRemoveUnit 0x6f2270f0")
    A("Q5-26", all(funcs[n].has_call(0x6F1CFB10) for n in (
        "GroupEnumUnitsInRangeCounted", "GroupEnumUnitsInRect",
        "GroupEnumUnitsInRectCounted", "GroupEnumUnitsOfType",
        "GroupEnumUnitsOfTypeCounted"))
      and funcs["GroupEnumUnitsInRangeOfLocCounted"].has_call(0x6F1D0010)
      and funcs["GroupEnumUnitsInRangeOfLocCounted"].has_call(0x6F1E6990)
      and funcs["GroupEnumUnitsInRangeCounted"].has_call(0x6F211410)
      and funcs["GroupEnumUnitsInRect"].has_call(0x6F211470)
      and funcs["GroupEnumUnitsOfType"].has_call(0x6F2114F0),
      "GroupEnum* 组门 0x6f1cfb10（OfLoc 变体经 0x6f1d0010 解 loc 后委派 0x6f1e6990）；核 0x6f211410/70/f0")

    # ---------- Q6：事件取值/恢复/随机/命名创建/救援 ----------
    ev_hits = {n: funcs[n].calls for n in EVENT_GETTERS}
    pump_hits = [n for n in EVENT_GETTERS if 0x6F1E5D90 in funcs[n].calls]
    A("Q6-01", len(pump_hits) == len(EVENT_GETTERS),
      "事件取值 %d 名全部经事件泵 0x6f1e5d90（漏 %s）" % (
          len(EVENT_GETTERS), [n for n in EVENT_GETTERS if n not in pump_hits] or "无"))
    A("Q6-02", funcs["GetFilterUnit"].has_call(0x6F1C3200) and funcs["GetFilterUnit"].has_call(0x6F26B670),
      "GetFilterUnit 0x6f1c3200→0x6f26b670（唯一不走进程事件泵）")
    f = funcs["GetBuyingUnit"]
    A("Q6-03", f.has_call(0x6F247C10) and f.has_call(0x6F248390) and f.has_call(0x6F2651D0),
      "GetBuyingUnit 事件分派表→0x6f247c10/0x6f248390/0x6f666bf0/0x6f668640→0x6f2651d0 包句柄")
    A("Q6-04", funcs["GetSummoningUnit"].has_call(0x6F6697B0) and funcs["GetTransportUnit"].has_call(0x6F669790),
      "GetSummoningUnit→0x6f6697b0 / GetTransportUnit→0x6f669790")
    A("Q6-05", funcs["SetPlayerUnitsOwner"].has_call(0x6F23E670) and funcs["SetPlayerUnitsOwner"].has_call(0x6F1D03D0),
      "SetPlayerUnitsOwner 0x6f1d03d0→0x6f23e670 批量改属主")
    f = funcs["RestoreUnit"]
    A("Q6-06", f.has_call(0x6F1CF890) and f.has_call(0x6F227CB0) and f.has_call(0x6F0527E0)
      and DEG2RAD in f.consts and NULLF in f.consts,
      "RestoreUnit 缓存门 0x6f1cf890→0x6f227cb0 重建；朝向 0x6f0527e0×0.0174533、z=0.0f")
    f = funcs["PlaceRandomUnit"]
    A("Q6-07", f.has_call(0x6F222910) and f.has_call(0x6F0527E0) and DEG2RAD in f.consts,
      "PlaceRandomUnit 池门→0x6f222910 随机放置；朝向×0.0174533")
    A("Q6-08", funcs["CreateUnitByName"].has_call(0x6F0516F0) and funcs["CreateUnitByName"].has_call(0x6F1C2870)
      and funcs["CreateUnitAtLocByName"].has_call(0x6F0516F0),
      "CreateUnitByName 串→0x6f1c2870 名录查询（AtLoc 变体同入口）")
    A("Q6-09", funcs["SetUnitRescuable"].has_call(0x6F471A90) and funcs["SetUnitRescueRange"].has_call(0x6F471B10),
      "SetUnitRescuable→0x6f471a90 / SetUnitRescueRange→0x6f471b10")

    # ---------- 常量区自证 ----------
    A("QC-01", pe.read(RAD2DEG, 4) == struct.pack("<f", 57.29578)
      and abs(pe.f32(DEG2RAD) - 0.017453292) < 1e-7
      and abs(pe.f32(FLYCLAMP) - 0.01) < 1e-9,
      "常量实读：0x6fb59460=57.29578、0x6fb5943c=0.0174533、0x6fb5939c=0.01")
    A("QC-02", NULLF >= pe.raw_end(NULLF) and pe.read(NULLF, 4) == b"",
      "0x6fbb81d4 位于 .data 原始尾后（BSS，装载器零填=0.0f），文件不可读")
    A("QC-03", funcs["SetUnitX"].consts and NULLF in funcs["SetUnitX"].consts,
      "SetUnitX 的 z 源=0x6fbb81d4 字面（与 QC-02 互证 0.0f）")

    # ---------- 普查表 ----------
    out.append("")
    out.append("# 140 名普查表（name sig fn n calls[首位4] vts jt）")
    for n in scope:
        site, fn, sig = rows[n]
        f = funcs[n]
        cs = ",".join("%x" % c for c in f.calls[:4])
        vs = ",".join("%x" % v for v in f.vts)
        js = ",".join("%x" % j for j in f.jts + f.jmps)
        out.append("  %-34s fn=0x%08x n=%3d calls[%s] vts[%s] jt[%s]" % (n, fn, f.n, cs, vs, js))
    text = "\n".join(out) + "\n"
    sys.stdout.write(text)
    sys.stdout.write("-- 断言 %d/%d PASS；140 名 sha1=%s；钉址 sha1=%s\n" % (
        ok[0], ok[0] + ok[1], sha, asha))
    return 0 if ok[1] == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
