#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0256 增补八 / E-0310 增补四 真字节对拍探针（PROD-ORDER-EV 纯取证窗，battle R75）。

执行台：`evidence/parsers/uc_emu32.py`（Unicorn x86-32，首选基址直映射 Game.dll 全镜像、
合成栈/堆、导入桩、返回哨兵）。每个向量独立 Machine；只执行**原版字节**，被依赖的下游
原语按地址只装一次钩子、由可变槽回放已知值（钩子只替换被调方，不替换被测体）。

覆盖：
  S1 Q1｜`vt+0x32c` 三槽体与队列谓词小体真值表
  S2 Q1｜槽写入站 `0x6f3da830` 两次落槽（`+0xa4`/`+0x11c`）与 `+0x9c` 槽位旗
  S3 Q2｜6 名 `GetOrder*` 取值器的键门（接受/失配）与空值返回
  S4 Q2｜技能残余 5 名的门序与返回值
  S5 Q3｜多盾扫描体 `0x6f46e2a0` 类型序/短路 + Spell Shield 消耗恰一次
  S6 Q3｜寻路节流门 `0x6f115060` 允许/节流序列

用法：python -I probe_e0256_e0310_prod_order_emu.py [--out PATH]
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "evidence", "parsers"))

from uc_emu32 import Machine, EmuError  # noqa: E402  （导入时把 .local/pylib 并入 sys.path）
import unicorn  # noqa: E402

XR = unicorn.x86_const
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
OUT_PATH = os.path.join(ROOT, "evidence", "summaries", "e0256-e0310-prod-order-emu.txt")
EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

LINES = []
CK = {"pass": 0, "fail": 0, "vec": 0}


def A(cond, name, detail=""):
    tag = "PASS" if cond else "FAIL"
    CK["pass" if cond else "fail"] += 1
    LINES.append("  [%s] %s%s" % (tag, name, (" | " + detail) if detail else ""))
    return cond


def head(t):
    LINES.append("")
    LINES.append(t)


def V():
    CK["vec"] += 1


def ecx_of(m):
    return m.mu.reg_read(XR.UC_X86_REG_ECX)


def u2f(v):
    return struct.unpack("<f", struct.pack("<I", v & 0xFFFFFFFF))[0]


def new_machine():
    """零页 SEH + cookie 保留 + BSS CReal 初值（与 E-0310 探针同一搭建口径）。"""
    m = Machine(GAME_DLL)
    m.mu.mem_map(0x00000000, 0x1000)
    m.w32(0x00000000, 0xFFFFFFFF)
    m.add_func_hook(0x6F771125, lambda mm, ab: (0, mm.mu.reg_read(XR.UC_X86_REG_EAX)))
    m.wf(0x6FBB81D4, 0.0)
    m.wf(0x6FBB81D8, 1.0)
    m.wf(0x6FBB81DC, 2.0)
    m.wf(0x6FBB823C, 50.0)
    return m


def make_stub(m, ret=0):
    p = m.alloc(16)
    m.w(p, b"\xb8" + struct.pack("<I", ret & 0xFFFFFFFF) + b"\xc3")
    return p


def make_vtable(m, slots=0x400):
    vt = m.alloc(slots)
    stub = make_stub(m, 0)
    for i in range(0, slots, 4):
        m.w32(vt + i, stub)
    return vt, stub


class Hooks(object):
    """按地址只装一次钩子；返回值从可变槽读取（重复 add_func_hook 会被忽略）。"""

    def __init__(self, m):
        self.m = m
        self.slots = {}
        self.counts = {}

    def ret(self, addr, key, argc=0, init=0):
        self.slots[key] = init
        self.counts[key] = 0
        m = self.m
        slots, counts = self.slots, self.counts

        def fn(mm, ab, k=key):
            counts[k] += 1
            return (argc, slots[k])

        m.add_func_hook(addr, fn)
        return key

    def put(self, key, v):
        self.slots[key] = v

    def n(self, key):
        return self.counts[key]


# ============================================================
def s1_vt32c():
    head("[1] S1｜Q1 vt+0x32c 三槽体与队列谓词小体（原版字节真跑）")
    m = new_machine()

    V()
    eax, _ = m.call(0x6F41BD40)
    A(eax == 0x02100001, "CAbilityQueue::vt+0x32c → 0x2100001", "eax=0x%08x" % eax)

    V()
    eax, _ = m.call(0x6F4002D0, args=(0x1234,))
    A(eax == 0, "CAbilityBuildQueue::vt+0x32c → 0（恒吞）", "eax=0x%08x" % eax)

    V()
    eax, _ = m.call(0x6F3FF890)
    A(eax == 0, "CAbilityBaseBuild::vt+0x324 → 0", "eax=0x%08x" % eax)

    V()
    eax, _ = m.call(0x6F3FF8B0)
    A(eax == 1, "恒真谓词 0x6f3ff8b0 → 1", "eax=%d" % eax)

    obj = m.alloc(0x140)
    for val, exp, label in [(0, 0, "空"), (0x6F650CB0, 1, "非空")]:
        V()
        m.w32(obj + 0xA4, val)
        eax, _ = m.call(0x6F3FF8C0, ecx=obj)
        A(eax == exp, "队首槽非空谓词 [+0xa4] %s → %d" % (label, exp), "eax=%d" % eax)

    for val, exp, label in [(0, 0, "无"), (0x6F24B900, 1, "有")]:
        V()
        m.w32(obj + 0x94, val)
        eax, _ = m.call(0x6F3FF8D0, ecx=obj)
        A(eax == exp, "计时器存在谓词 [+0x94] %s → %d" % (label, exp), "eax=%d" % eax)

    for val, exp in [(0x04000000, 1), (0x00000000, 0), (0x03FFFFFF, 0)]:
        V()
        m.w32(obj + 0x20, val)
        eax, _ = m.call(0x6F3FF8E0, ecx=obj)
        A(eax == exp, "标志位谓词 ([+0x20]>>26)&1，入 0x%08x → %d" % (val, exp), "eax=%d" % eax)


# ============================================================
def s2_slot_write():
    head("[2] S2｜Q1 槽写入站 0x6f3da830 的两次落槽")
    m = new_machine()
    h = Hooks(m)
    queue = m.alloc(0x140)
    owner = m.alloc(0x40)
    m.w32(queue + 0x30, owner)
    m.w32(queue + 0xA0, 7)
    h.ret(0x6F668890, "owner", init=owner)
    h.ret(0x6F66EC30, "is_unit", init=1)
    h.ret(0x6F6ACE60, "is_abil", init=0)
    h.ret(0x6F206680, "tbl", argc=1, init=0)
    h.ret(0x6F24D520, "notify", argc=2, init=0)

    # 实读参数序：[ebp+8]=itemId [ebp+0xc]=param2 [ebp+0x10]=param3 [ebp+0x14]=slot [ebp+0x18]=param5
    V()
    m.call(0x6F3DA830, args=(0x1111, 0, 0x2222, 0, 1), ecx=queue)
    A(m.r32(queue + 0xA4) == 0x1111, "slot0 [+0xa4] = itemId",
      "[0xa4]=0x%x" % m.r32(queue + 0xA4))
    A(m.r32(queue + 0x9C) == 1, "param2==0 且 param5!=0 → [+0x9c] 置 bit0",
      "[0x9c]=0x%x" % m.r32(queue + 0x9C))

    V()
    m.call(0x6F3DA830, args=(0x3333, 1, 0x4444, 3, 0), ecx=queue)
    A(m.r32(queue + 0xA4 + 12) == 0x3333, "slot3 [+0xa4+3*4] = itemId（stride 4）",
      "[0xa4+12]=0x%x" % m.r32(queue + 0xA4 + 12))
    A(m.r32(queue + 0x11C + 12) == 0x4444, "slot3 [+0x11c+3*4] = param3（第二队列）",
      "[0x11c+12]=0x%x" % m.r32(queue + 0x11C + 12))
    A(m.r32(queue + 0x9C) == 1, "param2!=0 时不改 [+0x9c] 槽位旗", "[0x9c]=0x%x" % m.r32(queue + 0x9C))
    A(h.n("tbl") == 1, "param3 落槽前重置槽计时器容器（0x6f206680 恰 1 次）", "n=%d" % h.n("tbl"))


# ============================================================
def s3_order_getters():
    head("[3] S3｜Q2 六名 GetOrder* 取值器：键门与空值返回")
    m = new_machine()
    h = Hooks(m)
    h.ret(0x6F1E5D90, "enum", init=0)
    h.ret(0x6F1E42D0, "ctx", init=0)
    h.ret(0x6F1E34F0, "ctx_u", init=0)
    h.ret(0x6F248370, "ord", init=0)
    h.ret(0x6F044150, "hobj", init=0)
    h.ret(0x6F669100, "widget", init=0)
    h.ret(0x6F6693C0, "wctx", init=0)
    h.ret(0x6F037350, "rec", init=0)
    h.ret(0x6F2651D0, "wres", argc=2, init=0)
    h.ret(0x6F1E5E10, "ordered", init=0)

    order = m.alloc(0x80)
    target = m.alloc(0x80)
    tv, _ = make_vtable(m)
    m.w32(target, tv)
    m.w32(target + 0xC, 1, 2)
    m.w32(target + 0x5C, 0x9001)
    m.w32(order + 0x38, 1, 1)
    m.w32(order + 0x44, 1, 1)
    m.w32(order + 0x58, 1, 1)
    m.wf(target + 0x48, 12.5)
    m.wf(target + 0x50, 9.25)
    rec = m.alloc(0x40)
    m.w32(rec + 0xC, 0x2B61676C)
    m.w32(rec + 0x20, 0)
    h.put("ctx", order)
    h.put("ctx_u", order)
    h.put("ord", order)
    h.put("hobj", target)
    h.put("widget", target)
    h.put("wctx", order)
    h.put("rec", rec)
    h.put("wres", target)

    for enum, label in [(39, "玩家级 POINT(39)"), (76, "单位级 POINT(76)")]:
        V()
        h.put("enum", enum)
        eax, _ = m.call(0x6F1E35C0, poison=False)
        A(abs(u2f(eax) - 12.5) < 1e-6, "GetOrderPointX %s → 12.5" % label, "eax=%.3f" % u2f(eax))
        V()
        eax, _ = m.call(0x6F1E3610, poison=False)
        A(abs(u2f(eax) - 9.25) < 1e-6, "GetOrderPointY %s → 9.25" % label, "eax=%.3f" % u2f(eax))

    for enum, label in [(38, "ISSUED_ORDER(38)"), (40, "TARGET(40)"), (75, "单位级 ORDER(75)"),
                        (0, "非订单键")]:
        V()
        h.put("enum", enum)
        eax, _ = m.call(0x6F1E35C0, poison=False)
        A(eax == 0, "GetOrderPointX 失配 %s → 0.0f" % label, "eax=0x%08x" % eax)

    cap = {"x": None, "y": None}

    def loc(mm, ab):
        a1, a2 = mm.r32(ab), mm.r32(ab + 4)
        cap["x"], cap["y"] = mm.rf(a1), mm.rf(a2)
        return (0, 0x5150)

    m.add_func_hook(0x6F1F0C10, loc)
    V()
    h.put("enum", 39)
    eax, _ = m.call(0x6F1E3520, poison=False)
    A(eax == 0x5150 and abs((cap["x"] or 0) - 12.5) < 1e-6 and abs((cap["y"] or 0) - 9.25) < 1e-6,
      "GetOrderPointLoc → 下传点 (12.5, 9.25) 并返 Location",
      "eax=0x%x x=%s y=%s" % (eax, cap["x"], cap["y"]))
    V()
    h.put("enum", 41)
    cap["x"] = cap["y"] = None
    eax, _ = m.call(0x6F1E3520, poison=False)
    A(eax == 0 and cap["x"] is None, "GetOrderPointLoc 失配 → 0 且不下传", "eax=0x%x" % eax)

    for enum, label in [(40, "玩家级 TARGET(40)"), (77, "单位级 TARGET(77)")]:
        V()
        h.put("enum", enum)
        n0 = h.n("widget")
        eax, _ = m.call(0x6F1E3660, poison=False)
        A(h.n("widget") == n0 + 1, "GetOrderTarget %s → 取目标 widget 恰好 1 次" % label,
          "n=%d eax=0x%08x" % (h.n("widget") - n0, eax))
        V()
        n1 = h.n("widget")
        eax, _ = m.call(0x6F1E3A00, poison=False)
        A(h.n("widget") == n1 + 1, "GetOrderTargetUnit %s → 同一取目标叶子" % label,
          "n=%d eax=0x%08x" % (h.n("widget") - n1, eax))

    for enum, label in [(39, "POINT(39)"), (38, "ISSUED_ORDER(38)"), (0, "非订单键")]:
        V()
        h.put("enum", enum)
        n2 = h.n("widget")
        eax, _ = m.call(0x6F1E3660, poison=False)
        A(eax == 0 and h.n("widget") == n2, "GetOrderTarget 失配 %s → 0 且不取目标" % label,
          "eax=0x%08x n=%d" % (eax, h.n("widget") - n2))

    unit = m.alloc(0x40)
    h.put("ordered", unit)
    for enum, ok in [(38, True), (39, True), (40, True), (75, True), (76, True), (77, True),
                     (41, False), (52, False), (54, False), (74, False), (78, False), (99, False)]:
        V()
        h.put("enum", enum)
        eax, _ = m.call(0x6F1E3B20, poison=False)
        want = unit if ok else 0
        A(eax == want, "GetOrderedUnit 键 %d → %s" % (enum, "被命令单位" if ok else "0"),
          "eax=0x%08x" % eax)


# ============================================================
def s4_skill_natives():
    head("[4] S4｜Q2 技能残余 5 名：门序与返回值")
    m = new_machine()
    h = Hooks(m)

    h.ret(0x6F0516F0, "str", init=0x11223344)
    h.ret(0x6F1C25D0, "id", argc=1, init=0x77)
    V()
    eax, _ = m.call(0x6F1D9B60, args=(0x41486274,), poison=False)
    A(eax == 0x77, "AbilityId('AHbt') → 驻留 id 0x77", "eax=0x%x" % eax)
    V()
    h.put("id", 0xFFFFFFFF)
    eax, _ = m.call(0x6F1D9B60, args=(0x41486274,), poison=False)
    A(eax == 0, "AbilityId 未注册（id=-1）→ 0", "eax=0x%x" % eax)

    name = m.alloc(0x20)
    m.w(name, b"AHbt\x00")
    empty = m.alloc(0x10)
    m.w(empty, b"\x00")
    h.ret(0x6F1C2640, "nptr", argc=1, init=name)
    h.ret(0x6F1DA520, "sh", init=0x1234)
    V()
    eax, _ = m.call(0x6F1D9B30, args=(0x41486274,), poison=False)
    A(eax == 0x1234, "AbilityId2String('AHbt') → JASS 串句柄", "eax=0x%x" % eax)
    V()
    h.put("nptr", empty)
    eax, _ = m.call(0x6F1D9B30, args=(0x41486274,), poison=False)
    A(eax == 0, "AbilityId2String 空串 → 0", "eax=0x%x" % eax)

    ctx = m.alloc(0x60)
    m.w32(ctx + 0x2C, 0xAABB0001)
    m.w32(ctx + 0x30, 3)
    m.w32(ctx + 0x44, 0xAABB0002)
    m.w32(ctx + 0x48, 5)
    h.ret(0x6F1E5D90, "enum", init=42)
    h.ret(0x6F1E5DB0, "src", init=1)
    h.ret(0x6F1E5D70, "hero", init=ctx)
    for enum, skill, lvl in [(42, 0xAABB0002, 5), (79, 0xAABB0001, 3)]:
        V()
        h.put("enum", enum)
        eax, _ = m.call(0x6F1E2E30, poison=False)
        A(eax == skill, "GetLearnedSkill 事件%d → 技能 id 0x%x" % (enum, skill), "eax=0x%x" % eax)
        V()
        eax, _ = m.call(0x6F1E2E70, poison=False)
        A(eax == lvl, "GetLearnedSkillLevel 事件%d → 等级 %d" % (enum, lvl), "eax=%d" % eax)
    for enum in (0, 41, 78, 80):
        V()
        h.put("enum", enum)
        eax, _ = m.call(0x6F1E2E30, poison=False)
        A(eax == 0, "GetLearnedSkill 失配事件%d → 0" % enum, "eax=0x%x" % eax)

    unit = m.alloc(0x80)
    rec = m.alloc(0x40)
    m.w32(rec + 0xC, 0x2B61676C)
    m.w32(rec + 0x20, 0)
    m.w(unit + 0x33, b"A")
    m.w32(unit + 0x5C, 0)
    m.w32(unit + 0xC, 1, 0)
    h.ret(0x6F1D1550, "unit", init=unit)
    h.ret(0x6F037350, "rec", init=rec)
    h.ret(0x6F671B60, "apply", argc=1, init=1)

    V()
    eax, _ = m.call(0x6F1FAFF0, args=(unit, 3), poison=False)
    A(eax == 1, "UnitModifySkillPoints(unit,+3) → 1（透传落地体）",
      "eax=%d apply=%d" % (eax, h.n("apply")))

    V()
    h.put("unit", 0)
    eax, _ = m.call(0x6F1FAFF0, args=(unit, 3), poison=False)
    A(eax == 0, "UnitModifySkillPoints 句柄失配 → 0", "eax=%d" % eax)
    h.put("unit", unit)

    V()
    m.w32(rec + 0xC, 0x2B61676D)
    eax, _ = m.call(0x6F1FAFF0, args=(unit, 3), poison=False)
    A(eax == 0, "UnitModifySkillPoints 类型标签不符 → 0", "eax=%d" % eax)
    m.w32(rec + 0xC, 0x2B61676C)

    V()
    m.w32(rec + 0x20, 1)
    eax, _ = m.call(0x6F1FAFF0, args=(unit, 3), poison=False)
    A(eax == 0, "UnitModifySkillPoints 忙碌位 [+0x20]!=0 → 0", "eax=%d" % eax)
    m.w32(rec + 0x20, 0)

    for ch, ok in ((b"Z", True), (b"a", False), (b"0", False), (b"[", False)):
        V()
        m.w(unit + 0x33, ch)
        eax, _ = m.call(0x6F1FAFF0, args=(unit, 3), poison=False)
        A(eax == (1 if ok else 0),
          "UnitModifySkillPoints '%s' %s A..Z 字母域 → %d" % (ch.decode(), "在内" if ok else "域外", 1 if ok else 0),
          "eax=%d" % eax)
    m.w(unit + 0x33, b"A")

    V()
    m.w32(unit + 0x5C, 0x40000000)
    eax, _ = m.call(0x6F1FAFF0, args=(unit, 3), poison=False)
    A(eax == 0, "UnitModifySkillPoints [+0x5c]&0x40000000 → 0", "eax=%d" % eax)


# ============================================================
def s5_shield():
    head("[5] S5｜Q3 多盾扫描体 0x6f46e2a0 与 Spell Shield 消耗恰一次")
    m = new_machine()
    applied = []

    unit = m.alloc(0x200)
    m.w32(unit + 0x1DC, 1, 1)

    def mk(kind):
        vt, _ = make_vtable(m, 0x400)
        tstub = make_stub(m, kind)
        astub = make_stub(m, 0)
        m.w32(vt + 0x17C, tstub)
        m.w32(vt + 0x180, astub)
        obj = m.alloc(0x40)
        m.w32(obj, vt)
        m.w32(obj + 0x24, 0xFFFFFFFF, 0xFFFFFFFF)
        info = {"obj": obj, "verdict": 0, "calls": 0}

        def absorb(mm, ab, i=info):
            i["calls"] += 1
            applied.append(i["obj"])
            return (3, i["verdict"])

        m.add_func_hook(astub, absorb)
        return info

    head_obj = {"seq": []}
    m.add_func_hook(0x6F044150, lambda mm, ab: (0, head_obj["seq"][0] if head_obj["seq"] else 0))

    def run(obj):
        head_obj["seq"] = [obj] if obj else []
        del applied[:]
        V()
        return m.call(0x6F46E2A0, args=(0, 0, 0), ecx=unit, poison=False)[0]

    eax = run(None)
    A(eax == 0 and not applied, "盾表头解析为空 → 0", "eax=%d" % eax)

    sh = mk(0x32)
    sh["verdict"] = 1
    eax = run(sh["obj"])
    A(eax == 1 and applied == [sh["obj"]], "单盾(类型 0x32)吸收成功 → 1 且只评估 1 次",
      "eax=%d calls=%d" % (eax, sh["calls"]))

    sh["verdict"] = 0
    sh["calls"] = 0
    eax = run(sh["obj"])
    A(eax == 0 and sh["calls"] == 1, "单盾吸收失败 → 0 且不重复评估（类型扫过即止）",
      "eax=%d calls=%d" % (eax, sh["calls"]))

    lo = mk(0x2B)
    lo["verdict"] = 1
    eax = run(lo["obj"])
    A(eax == 1 and applied == [lo["obj"]], "类型 0x2b 在扫描域内且命中 → 1（升序首类）",
      "eax=%d" % eax)

    out = mk(0x33)
    out["verdict"] = 1
    eax = run(out["obj"])
    A(eax == 0 and out["calls"] == 0, "类型 0x33 越域 → 不评估不吸收 → 0",
      "eax=%d calls=%d" % (eax, out["calls"]))

    m2 = new_machine()
    h2 = Hooks(m2)
    ability = m2.alloc(0x400)
    vt2, _ = make_vtable(m2, 0x400)
    cstub = make_stub(m2, 0)
    m2.w32(vt2 + 0x378, cstub)
    cons = {"n": 0}
    m2.add_func_hook(cstub, lambda mm, ab: (0, cons.__setitem__("n", cons["n"] + 1) or 0))
    m2.w32(ability, vt2)
    own = m2.alloc(0x80)
    m2.w32(ability + 0x30, own)
    m2.w32(own + 0x5C, 0)
    m2.w32(ability + 0x20, 0)
    h2.ret(0x6F66E610, "g", argc=1, init=1)

    att = m2.alloc(0x400)
    vt3, _ = make_vtable(m2, 0x400)
    m2.w32(att, vt3)

    V()
    cons["n"] = 0
    eax, _ = m2.call(0x6F4E4B30, args=(1, own, 0), ecx=ability, poison=False)
    A(eax == 1 and cons["n"] == 1, "无攻击者 → 吸收 1 且 vt+0x378 恰调 1 次",
      "eax=%d consume=%d" % (eax, cons["n"]))

    V()
    cons["n"] = 0
    m2.w32(own + 0x5C, 0x40000000)
    eax, _ = m2.call(0x6F4E4B30, args=(1, own, 0), ecx=ability, poison=False)
    A(eax == 0 and cons["n"] == 0, "归属单位死亡位 → 0 且不消耗",
      "eax=%d consume=%d" % (eax, cons["n"]))
    m2.w32(own + 0x5C, 0)

    V()
    cons["n"] = 0
    m2.w32(ability + 0x20, 0x200)
    eax, _ = m2.call(0x6F4E4B30, args=(1, own, 0), ecx=ability, poison=False)
    A(eax == 0 and cons["n"] == 0, "能力禁用位 [+0x20]&0x200 → 0 且不消耗",
      "eax=%d consume=%d" % (eax, cons["n"]))
    m2.w32(ability + 0x20, 0)

    V()
    cons["n"] = 0
    h2.put("g", 0)
    eax, _ = m2.call(0x6F4E4B30, args=(1, own, 0), ecx=ability, poison=False)
    A(eax == 0 and cons["n"] == 0, "盾未激活（0x6f66e610→0）→ 0 且不消耗",
      "eax=%d consume=%d" % (eax, cons["n"]))
    h2.put("g", 1)

    V()
    cons["n"] = 0
    eax, _ = m2.call(0x6F4E4B30, args=(1, own, att), ecx=ability, poison=False)
    A(eax == 0 and cons["n"] == 0, "攻击者存在且 vt+0x1d8/vt+0x1f8 皆假 → 0 且不消耗",
      "eax=%d consume=%d" % (eax, cons["n"]))

    V()
    cons["n"] = 0
    m2.w32(vt3 + 0x1D8, make_stub(m2, 1))
    eax, _ = m2.call(0x6F4E4B30, args=(1, own, att), ecx=ability, poison=False)
    A(eax == 1 and cons["n"] == 1, "攻击者 vt+0x1d8 为真 → 放行并消耗 1 次",
      "eax=%d consume=%d" % (eax, cons["n"]))


# ============================================================
def s6_throttle():
    head("[6] S6｜Q3 寻路节流门 0x6f115060（E-0250）允许/节流序列")
    m = new_machine()
    T = m.r32(0x6F9612EC)
    ctx = m.alloc(0x40)
    out = m.alloc(0x10)
    m.w32(ctx + 0x7C, 0)

    V()
    eax, _ = m.call(0x6F115060, args=(0, T, out), ecx=ctx)
    A(eax == 1 and m.r32(ctx + 0x7C) == T, "首帧 now=T → 放行(1) 并记时基",
      "eax=%d out=%d stored=%d T=%d" % (eax, m.r32(out), m.r32(ctx + 0x7C), T))

    V()
    eax, _ = m.call(0x6F115060, args=(0, T + 1, out), ecx=ctx)
    A(eax == 0 and m.r32(out) == 1, "now=T+1（<周期）→ 节流(0)，输出余隙 1",
      "eax=%d out=%d" % (eax, m.r32(out)))

    V()
    eax, _ = m.call(0x6F115060, args=(0, 2 * T, out), ecx=ctx)
    A(eax == 1 and m.r32(ctx + 0x7C) == 2 * T, "now=2T（≥周期）→ 放行(1) 并推进时基",
      "eax=%d stored=%d" % (eax, m.r32(ctx + 0x7C)))

    V()
    m.w32(ctx + 0x7C, 0x1000)
    eax, _ = m.call(0x6F115060, args=(0, 0x800, out), ecx=ctx)
    A(eax == 1 and m.r32(out) == T and m.r32(ctx + 0x7C) == 0x800,
      "时基回绕（stored>now）→ 重算 stored=now-T 后视作满周期放行",
      "eax=%d out=%d stored=0x%x" % (eax, m.r32(out), m.r32(ctx + 0x7C)))


# ============================================================
def main():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    LINES.append("E-0256 增补八 / E-0310 增补四 生产完成站与订单取值器 真字节探针（PROD-ORDER-EV · R75）")
    LINES.append("执行台：uc_emu32（Unicorn %s，x86-32，首选基址直映射，零注入零写进程）"
                 % getattr(unicorn, "__version__", "?"))
    LINES.append("目标：Game.dll sha256 %s" % EXPECTED_GAME_SHA)
    if sha != EXPECTED_GAME_SHA:
        LINES.append("  [FAIL] Game.dll sha256 不符：%s" % sha)
        CK["fail"] += 1
    else:
        LINES.append("  [PASS] Game.dll sha256 一致")
        CK["pass"] += 1

    s1_vt32c()
    s2_slot_write()
    s3_order_getters()
    s4_skill_natives()
    s5_shield()
    s6_throttle()

    head("[7] 汇总")
    LINES.append("  向量 %d，断言 PASS %d FAIL %d" % (CK["vec"], CK["pass"], CK["fail"]))
    LINES.append("")
    LINES.append("TOTAL EMU VECTORS: %d  PASS: %d  FAIL: %d" % (CK["vec"], CK["pass"], CK["fail"]))
    text = "\n".join(LINES) + "\n"
    out = OUT_PATH
    for i, a in enumerate(sys.argv):
        if a == "--out" and i + 1 < len(sys.argv):
            out = sys.argv[i + 1]
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print(text)
    print("written -> %s" % out)
    return 0 if CK["fail"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
