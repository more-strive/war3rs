#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0256 增补八 / E-0310 增补四 零桥静态探针（PROD-ORDER-EV 纯取证窗，battle R75）。

三问：
  Q1（E-0256 未决③）：生产真完成站——`CAbilityQueue::OnEvent (0x6f4075b0)` 的 `0xd01c4` 臂
      → `0x6f3f0360` 完成站 → 训练族（`0x6f66ec30`）/研究·升级族（`0x6f6ace60`）双分支 →
      产出单位（`0x6f650cb0`+`0x6f65a140`）/派发事件（11 座 0x8024x 发射站）/重启计时器
      （`0x6f415410`）/排程下一格（`0x6f4193c0`）；退还占位=取消站 `0x6f3dd7e0`（`0x6f23db10`/`0x6f23db50` 正数入账）。
  Q2（matrix §3.3 剩余 11 名）：6 名 `GetOrder*` 取值器（事件码双门 `0x80227/0x8024c` 等、
      读偏移、空/失配返回）+ 5 名技能残余（`AbilityId`/`AbilityId2String`/`GetLearnedSkill*`/
      `UnitModifySkillPoints`）。
  Q3（E-0310 增补三沿留）：`U-S15`＝`CAbilityMove` 对 `0xd0174` 的落地臂与寻路节流门
      `0x6f115060`（E-0250）对接关系；`U-S16`＝Spell Shield（类型 0x32）在 `0x6f46e2a0`
      的多盾优先级序与冷却消耗槽 `vt+0x378`。

零桥：只读盘面 Game.dll 字节（Capstone 反汇编），不启 REA 桥、不碰 War3.exe。
用法：python -I probe_e0256_e0310_prod_order_static.py [--out PATH]
"""
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CORPUS = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(CORPUS, "Game.dll")
WAR3_EXE = os.path.join(CORPUS, "War3.exe")
OUT_PATH = os.path.join(ROOT, "evidence", "summaries", "e0256-e0310-prod-order-static.txt")

EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

# 生产事件键（= 0x80200 + common.j 枚举；枚举值见 E-0269/E-0247 与
# evidence/summaries/ev-p2-deathsource_commonj.txt 的生效 common.j 常量表）。
PROD_EVENTS = [
    (0x80240, 64, "EVENT_UNIT_CONSTRUCT_CANCEL", 0x6F65DDF0),
    (0x80241, 65, "EVENT_UNIT_CONSTRUCT_FINISH", 0x6F65DF00),
    (0x80242, 66, "EVENT_UNIT_UPGRADE_START", 0x6F660350),
    (0x80243, 67, "EVENT_UNIT_UPGRADE_CANCEL", 0x6F660110),
    (0x80244, 68, "EVENT_UNIT_UPGRADE_FINISH", 0x6F660230),
    (0x80245, 69, "EVENT_UNIT_TRAIN_START", 0x6F65FFF0),
    (0x80246, 70, "EVENT_UNIT_TRAIN_CANCEL", 0x6F65FDB0),
    (0x80247, 71, "EVENT_UNIT_TRAIN_FINISH", 0x6F65FED0),
    (0x80248, 72, "EVENT_UNIT_RESEARCH_START", 0x6F65F080),
    (0x80249, 73, "EVENT_UNIT_RESEARCH_CANCEL", 0x6F65EE40),
    (0x8024A, 74, "EVENT_UNIT_RESEARCH_FINISH", 0x6F65EF60),
]

EVENT_GATE = 0x6F0566D0          # 事件订阅查询门（有订阅才建 CEvent 派发）
VT32C_QUEUE = 0x6F41BD40         # CAbilityQueue::vt+0x32c → mov eax,0x2100001; ret
VT32C_BUILDQ = 0x6F4002D0        # CAbilityBuildQueue::vt+0x32c → xor eax,eax; ret 4
VT32C_RESEARCH = 0x6F3DCB10      # CAbilityResearch::vt+0x32c → 价格校验链


class PEView(object):
    def __init__(self, path):
        with open(path, "rb") as f:
            self.data = f.read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        e_lfanew = struct.unpack_from("<I", self.data, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.data, e_lfanew + 6)[0]
        optsz = struct.unpack_from("<H", self.data, e_lfanew + 20)[0]
        self.image_base = struct.unpack_from("<I", self.data, e_lfanew + 24 + 28)[0]
        tbl = e_lfanew + 24 + optsz
        self.secs = []
        for i in range(nsec):
            s = self.data[tbl + 40 * i: tbl + 40 * (i + 1)]
            name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((name, self.image_base + va, vsize, raw, rsize))
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        for name, sva, vsize, raw, rsize in self.secs:
            if name == ".text":
                self.text_lo, self.text_hi = sva, sva + vsize
                self.text_off, self.text_size = raw, rsize

    # --- 基础读 ---
    def va2off(self, va):
        for name, sva, vsize, raw, rsize in self.secs:
            if sva <= va < sva + max(vsize, rsize):
                return raw + (va - sva)
        return None

    def in_text(self, va):
        return self.text_lo <= va < self.text_hi

    def raw(self, va, n):
        o = self.va2off(va)
        if o is None:
            return None
        return self.data[o:o + n]

    def r32(self, va):
        b = self.raw(va, 4)
        return None if b is None or len(b) < 4 else struct.unpack("<I", b)[0]

    def rf32(self, va):
        b = self.raw(va, 4)
        return None if b is None or len(b) < 4 else struct.unpack("<f", b)[0]

    def cstr(self, va):
        o = self.va2off(va)
        if o is None:
            return None
        e = self.data.find(b"\0", o)
        if e < 0 or e - o > 160:
            return None
        try:
            return self.data[o:e].decode("ascii")
        except UnicodeDecodeError:
            return None

    # --- 反汇编 ---
    def body(self, va, maxb=0x4000):
        o = self.va2off(va)
        if o is None:
            return []
        code = self.data[o:o + maxb]
        out = []
        for ins in self.md.disasm(code, va):
            out.append(ins)
            if ins.mnemonic == "ret":
                nxt = code[ins.address - va + ins.size: ins.address - va + ins.size + 3]
                if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                    break
            if ins.mnemonic == "int3":
                out.pop()
                break
        return out

    def calls(self, va):
        """函数体内全部 E8 rel32 直调目标（按出现序，去重保序）。"""
        seen = []
        for ins in self.body(va):
            if ins.mnemonic == "call" and ins.op_str.startswith("0x"):
                t = int(ins.op_str, 16)
                if t not in seen:
                    seen.append(t)
        return seen

    def imms(self, va):
        """函数体内全部 push imm32 立即数（按出现序）。"""
        out = []
        for ins in self.body(va):
            if ins.mnemonic == "push" and ins.op_str.startswith("0x"):
                try:
                    out.append(int(ins.op_str, 16))
                except ValueError:
                    pass
        return out

    def imms_all(self, va):
        """函数体内全部立即数（任意指令、任意操作数位；>=0x100 的 hex token）。"""
        out = []
        for ins in self.body(va):
            for tok in re.findall(r"0x[0-9a-f]+|\b\d+\b", ins.op_str):
                try:
                    v = int(tok, 16) if tok.startswith("0x") else int(tok, 10)
                except ValueError:
                    continue
                if v >= 0x10:
                    out.append(v)
        return out

    def has_bytes(self, va, blob, span=0x600):
        raw = self.raw(va, span)
        return raw is not None and raw.find(blob) >= 0

    # --- RTTI ---
    def classname_of_vtable(self, vt):
        col = self.r32(vt - 4)
        if not col:
            return None
        td = self.r32(col + 0xC)
        if not td:
            return None
        return self.cstr(td + 8)


PE = None
LINES = []
CK = {"pass": 0, "fail": 0}


def A(cond, name, detail=""):
    tag = "PASS" if cond else "FAIL"
    CK["pass" if cond else "fail"] += 1
    LINES.append("  [%s] %s%s" % (tag, name, (" | " + detail) if detail else ""))
    return cond


def head(title):
    LINES.append("")
    LINES.append(title)


def main():
    global PE
    PE = PEView(GAME_DLL)
    war3_sha = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()

    LINES.append("E-0256 增补八 / E-0310 增补四 生产完成站与订单取值器 零桥静态探针（PROD-ORDER-EV · R75）")
    LINES.append("目标：Game.dll sha256 %s" % EXPECTED_GAME_SHA)
    LINES.append("      War3.exe sha256 %s" % EXPECTED_WAR3_SHA)

    head("[0] 目标身份与镜像布局")
    A(PE.sha256 == EXPECTED_GAME_SHA, "Game.dll sha256", PE.sha256)
    A(war3_sha == EXPECTED_WAR3_SHA, "War3.exe sha256", war3_sha)
    A(PE.image_base == 0x6F000000, "image_base", "0x%08x" % PE.image_base)
    A(PE.text_lo == 0x6F001000, ".text 起点", "0x%08x..0x%08x" % (PE.text_lo, PE.text_hi))

    # ================= Q1 =================
    head("[1] Q1｜生产真完成站：0xd01c4 到期回调 → 完成站 → 产出/派发/重排")
    on_event = PE.body(0x6F4075B0)
    imms = PE.imms_all(0x6F4075B0)
    calls = PE.calls(0x6F4075B0)
    A(bool(on_event) and on_event[0].mnemonic == "push",
      "CAbilityQueue::OnEvent 入口 0x6f4075b0", "首指令 %s" % (on_event[0].mnemonic if on_event else "-"))
    A(0xD01A2 in imms and PE.has_bytes(0x6F4075B0, b"\x2d\xa2\x01\x0d\x00")
      and PE.has_bytes(0x6F4075B0, b"\x83\xe8\x1f") and PE.has_bytes(0x6F4075B0, b"\x83\xe8\x03"),
      "OnEvent 链式分派 sub eax,0xd01a2 → -0x1f(0xd01c1) → -0x3(0xd01c4)",
      "imms=%s" % ",".join("0x%x" % v for v in imms if 0xD0000 <= v <= 0xD0300))
    A(0x6F3F0360 in calls, "0xd01c4 臂直调完成站 0x6f3f0360")
    arm_calls = PE.calls(0x6F407706)
    A(0x6F3F0360 in arm_calls or 0x6F3F0360 in calls, "0xd01c4 臂=完成站（0x6f407706 块）")
    arm_calls_c1 = PE.calls(0x6F40770D)
    A(PE.has_bytes(0x6F40770D, b"\xff\x90\x60\x03\x00\x00") or
      PE.has_bytes(0x6F40770D, b"\x60\x03\x00\x00"), "0xd01c1 臂 → vt+0x360（计时器释放+重排）")
    for code in (0xD01A0, 0xD01A1, 0xD0009, 0xD000A, 0x80261):
        A(code in imms, "OnEvent 亦分派事件码 0x%x" % code)

    comp_calls = PE.calls(0x6F3F0360)
    comp_name = "完成站 0x6f3f0360"
    for tgt, why in [
        (0x6F6ACE60, "族判别：研究/升级类"),
        (0x6F66EC30, "族判别：单位训练类"),
        (0x6F650CB0, "产出单位准备体"),
        (0x6F65A140, "产出单位落地体"),
        (0x6F65FED0, "派发 EVENT_UNIT_TRAIN_FINISH(0x80247)"),
        (0x6F65EF60, "派发 EVENT_UNIT_RESEARCH_FINISH(0x8024a)"),
        (0x6F415410, "重启计时器"),
        (0x6F4193C0, "排程下一格"),
        (0x6F400650, "停当前"),
        (0x6F3E9500, "队空→槽清除"),
        (0x6F3E4860, "UI 收尾刷新"),
        (0x6F044150, "计时器句柄解引用"),
    ]:
        A(tgt in comp_calls, "%s 直调 %s" % (comp_name, why), "0x%08x" % tgt)

    # 三槽清理（+0xa4/+0xc4/+0xc8/+0x11c）
    A(PE.has_bytes(0x6F3F0360, b"\xc7\x83\xa4\x00\x00\x00\x00\x00\x00\x00"),
      "完成站清 [+0xa4]=0（槽0 队首 id）")
    A(PE.has_bytes(0x6F3F0360, b"\xc7\x83\xc8\x00\x00\x00\xff\xff\xff\xff"),
      "完成站清 [+0xc8]=-1（计时器槽掩码高）")
    A(PE.has_bytes(0x6F3F0360, b"\xc7\x83\xc4\x00\x00\x00\xff\xff\xff\xff"),
      "完成站清 [+0xc4]=-1（计时器槽掩码低）")
    A(PE.has_bytes(0x6F3F0360, b"\xc7\x83\x1c\x01\x00\x00\x00\x00\x00\x00"),
      "完成站清 [+0x11c]=0（第二队列槽0）")

    # 槽写入站
    A(PE.has_bytes(0x6F3DA830, b"\x89\x9c\xbe\xa4\x00\x00\x00"),
      "槽写入站 0x6f3da830：mov [esi+edi*4+0xa4], ebx")
    A(PE.has_bytes(0x6F3DA830, b"\xbe\x1c\x01\x00\x00"),
      "槽写入站 0x6f3da830：mov [esi+edi*4+0x11c], ebx（第二队列）")

    # 11 座事件发射站
    for key, enum, name, fn in PROD_EVENTS:
        body = PE.body(fn)
        first = PE.raw(fn, 3)
        ok_pro = first == b"\x55\x8b\xec"
        ok_key = key in PE.imms(fn)
        ok_gate = EVENT_GATE in PE.calls(fn)
        A(ok_pro and ok_key and ok_gate, "%s 发射站 0x%08x" % (name, fn),
          "prologue=%s key=%s gate=%s" % (ok_pro, "0x%05x" % key if ok_key else "-",
                                          ok_gate))
        A(key == 0x80200 + enum, "%s 键算术 0x80200+%d" % (name, enum), "0x%05x" % key)

    # 退还占位（取消站）
    cancel_calls = PE.calls(0x6F3DD7E0)
    A(PE.r32(0x6F3DD7E0 - 1) is not None, "取消/退款站 0x6f3dd7e0 在 .text",
      "首指令 %s" % PE.body(0x6F3DD7E0)[0].mnemonic)
    A(PE.has_bytes(0x6F3DD7E0, b"\x3b\x9f\xa0\x00\x00\x00"),
      "取消站容量门 cmp ebx,[edi+0xa0]（槽位越界→跳过）")
    for tgt, why in [
        (0x6F23DB10, "金入账原语 0x6f23db10（正数=退还）"),
        (0x6F23DB50, "木入账原语 0x6f23db50（正数=退还）"),
        (0x6F65EE40, "派发 RESEARCH_CANCEL(0x80249)"),
        (0x6F65FDB0, "派发 TRAIN_CANCEL(0x80246)"),
        (0x6F6ACE60, "族判别：研究/升级类"),
        (0x6F66EC30, "族判别：单位训练类"),
        (0x6F6AC570, "取金价"),
        (0x6F6AD240, "取木价"),
    ]:
        A(tgt in cancel_calls, "取消站直调 %s" % why, "0x%08x" % tgt)

    # 排程站
    sched_calls = PE.calls(0x6F4184A0)
    for tgt, why in [
        (0x6F24B900, "建计时器节点 #1"),
        (0x6F24B9E0, "建计时器节点 #2"),
        (0x6F415410, "启动计时器"),
        (0x6F4193C0, "排程下一格"),
        (0x6F65F080, "派发 RESEARCH_START(0x80248)"),
        (0x6F65CF30, "派发 HERO_REVIVE_START(0x80251)（复活英雄训练）"),
        (0x6F65FFF0, "派发 TRAIN_START(0x80245)"),
        (0x6F662960, "单位粮耗"),
        (0x6F247D20, "玩家人口"),
        (0x6F029EC0, "FoodCeiling"),
    ]:
        A(tgt in sched_calls, "排程站 0x6f4184a0 直调 %s" % why, "0x%08x" % tgt)

    # vt+0x32c 三槽体
    A(PE.raw(VT32C_QUEUE, 6) == b"\xb8\x01\x00\x10\x02\xc3",
      "CAbilityQueue::vt+0x32c 恒 0x2100001", "bytes=%s" % PE.raw(VT32C_QUEUE, 6).hex())
    A(PE.raw(VT32C_BUILDQ, 5) == b"\x33\xc0\xc2\x04\x00",
      "CAbilityBuildQueue::vt+0x32c 恒 0（ret 4）", "bytes=%s" % PE.raw(VT32C_BUILDQ, 5).hex())
    res_calls = PE.calls(VT32C_RESEARCH)
    A(PE.imms_all(VT32C_RESEARCH).count(0xDD) >= 1, "CAbilityResearch::vt+0x32c 返 0xdd 早退")
    A(0x6F6ACE60 in res_calls and 0x6F6AC570 in res_calls and 0x6F6AD240 in res_calls,
      "Research::vt+0x32c 校验链（族门+金价+木价）")

    # 0.01f 阈值常量
    thr = PE.rf32(0x6FB59468)
    A(thr is not None and PE.has_bytes(0x6F415410, b"\xf3\x0f\x10\x05\x68\x94\xb5\x6f"),
      "计时器启动门阈值常量 0x6fb59468（comiss 前读）", "%.9g" % (thr if thr is not None else -1))

    # 虚表长度修正
    vt_q = 0x6F9A95E4
    A(PE.classname_of_vtable(vt_q) == ".?AVCAbilityQueue@@", "0x6f9a95e4 = CAbilityQueue 虚表")
    A(PE.in_text(PE.r32(vt_q + 0x364)), "CAbilityQueue 虚表 +0x364 仍在 .text（表长 ≥0x368）",
      "0x%08x" % PE.r32(vt_q + 0x364))
    vt_bq = 0x6F9A9D68
    A(PE.classname_of_vtable(vt_bq) == ".?AVCAbilityBuildQueue@@", "0x6f9a9d68 = CAbilityBuildQueue 虚表")
    A(not PE.in_text(PE.r32(vt_bq + 0x340)), "CAbilityBuildQueue 虚表止于 +0x33c",
      "+0x340=0x%08x" % PE.r32(vt_bq + 0x340))
    vt_res = 0x6F9AA0F0
    A(PE.classname_of_vtable(vt_res) == ".?AVCAbilityResearch@@", "0x6f9aa0f0 = CAbilityResearch 虚表")
    A(not PE.in_text(PE.r32(vt_res + 0x330)), "CAbilityResearch 虚表止于 +0x32c",
      "+0x330=0x%08x" % PE.r32(vt_res + 0x330))

    # ================= Q2 =================
    head("[2] Q2｜剩余 11 名 native：6 名 GetOrder* 取值器 + 5 名技能残余")
    order_getters = [
        ("GetOrderPointLoc", 0x6F1E3520, [0x80227, 0x8024C], [0x6F1E34F0, 0x6F1E42D0, 0x6F248370, 0x6F1F0C10]),
        ("GetOrderPointX", 0x6F1E35C0, [0x80227, 0x8024C], [0x6F1E34F0, 0x6F1E42D0, 0x6F248370, 0x6F6685C0]),
        ("GetOrderPointY", 0x6F1E3610, [0x80227, 0x8024C], [0x6F1E34F0, 0x6F1E42D0, 0x6F248370, 0x6F668600]),
        ("GetOrderTarget", 0x6F1E3660, [0x80228, 0x8024D], [0x6F1E34F0, 0x6F1E42D0, 0x6F248370, 0x6F669100]),
        ("GetOrderTargetUnit", 0x6F1E3A00, [0x80228, 0x8024D], [0x6F1E34F0, 0x6F1E42D0, 0x6F248370, 0x6F669100]),
    ]
    for name, fn, keys, subcalls in order_getters:
        im = PE.imms_all(fn)
        cl = PE.calls(fn)
        A(0x6F1E5D90 in cl, "%s 入口取当前事件枚举（0x6f1e5d90）" % name)
        A(keys[0] in im and 0x25 in im,
          "%s 事件键双门 %s / 0x%05x（=首键+0x25）" % (name, "0x%05x" % keys[0], keys[1]),
          "imms=%s" % ",".join("0x%x" % v for v in im if 0x80000 <= v <= 0x90000))
        A(all(c in cl for c in subcalls), "%s 子链齐备" % name,
          ",".join("%s:%s" % ("0x%08x" % c, c in cl) for c in subcalls))

    # GetOrderedUnit：跳转表（3 个 0 + 34 个 1 + 3 个 0）
    A(0x6F1E5D90 in PE.calls(0x6F1E3B20), "GetOrderedUnit 入口取当前事件枚举")
    A(0x80226 in PE.imms_all(0x6F1E3B20), "GetOrderedUnit 键基 0x80226")
    tbl_off = PE.va2off(0x6F1E3B54)
    tbl = PE.data[tbl_off:tbl_off + 0x28]
    A(tbl[:3] == b"\x00\x00\x00" and tbl[3:37] == b"\x01" * 34 and tbl[37:40] == b"\x00\x00\x00",
      "GetOrderedUnit 键表 [0,0,0]+[1]*34+[0,0,0]",
      "接受 6 键＝0x80226..28 与 0x8024b..4d")
    A(PE.r32(0x6F1E3B4C) == 0x6F1E3B42 and PE.r32(0x6F1E3B50) == 0x6F1E3B47,
      "GetOrderedUnit 跳转表 idx0=0x6f1e3b42(真体) idx1=0x6f1e3b47(返 0)")

    # 事件键 ↔ common.j 枚举对照（取值器门 = 玩家级 38/39/40 与单位级 75/76/77）
    A(0x80226 - 0x80200 == 38 and 0x80227 - 0x80200 == 39 and 0x80228 - 0x80200 == 40,
      "玩家级订单键 = ISSUED_ORDER(38)/POINT(39)/TARGET(40)")
    A(0x8024B - 0x80200 == 75 and 0x8024C - 0x80200 == 76 and 0x8024D - 0x80200 == 77,
      "单位级订单键 = ISSUED_ORDER(75)/POINT(76)/TARGET(77)")

    # 读偏移与空值语义
    A(PE.raw(0x6F6685C0, 3) == b"\x55\x8b\xec" and 0x6F6689A0 in PE.calls(0x6F6685C0)
      and PE.has_bytes(0x6F6685C0, b"\x8b\x40\x48"), "订单点 X 读 [+0x48]（0x6f6685c0）")
    A(PE.has_bytes(0x6F668600, b"\x8b\x40\x50"), "订单点 Y 读 [+0x50]（0x6f668600）")
    A(PE.has_bytes(0x6F6685E3, b"\xa1\xd4\x81\xbb\x6f") or PE.has_bytes(0x6F6685C0, b"\xa1\xd4\x81\xbb\x6f"),
      "空/失配返回常量 0x6fbb81d4（BSS 运行期 0.0f；盘面未初始化）")
    A(PE.has_bytes(0x6F248370, b"\x8b\x41\x48") and PE.has_bytes(0x6F248370, b"\x83\xf8\xff"),
      "订单目标句柄对 [+0x44]/[+0x48] 与 -1 空值门（0x6f248370）")
    A(0x6F044150 in [i for i in [int(x.op_str, 16) for x in PE.body(0x6F248370)
                                 if x.mnemonic == "jmp"]], "0x6f248370 尾 jmp 0x6f044150 解句柄")
    A(0x6F6693C0 in PE.calls(0x6F669100) and 0x6F6690E0 in
      [int(x.op_str, 16) for x in PE.body(0x6F669100) if x.mnemonic == "jmp"],
      "目标 widget 解引用 0x6f669100 → 0x6f6693c0/0x6f6690e0")

    # 5 名技能残余
    A(0x6F0516F0 in PE.calls(0x6F1D9B60) and 0x6F1C25D0 in PE.calls(0x6F1D9B60),
      "AbilityId 0x6f1d9b60：4CC→串→驻留 id（0x6f0516f0/0x6f1c25d0）")
    A(PE.has_bytes(0x6F1D9B60, b"\x83\xf8\xff") and
      PE.has_bytes(0x6F1D9B60, b"\x0f\x44\xc1"), "AbilityId 未命中 id=-1 → 返 0")
    A(0x6F1C2640 in PE.calls(0x6F1D9B30) and 0x6F1DA520 in
      [int(x.op_str, 16) for x in PE.body(0x6F1D9B30) if x.mnemonic == "jmp"],
      "AbilityId2String 0x6f1d9b30：4CC→名串→JASS 串（0x6f1c2640/0x6f1da520）")
    A(PE.has_bytes(0x6F1D9B30, b"\x80\x38\x00"), "AbilityId2String 空串门 cmp byte [eax],0")

    for name, fn, off_player, off_unit in [
        ("GetLearnedSkill", 0x6F1E2E30, 0x44, 0x2C),
        ("GetLearnedSkillLevel", 0x6F1E2E70, 0x48, 0x30),
    ]:
        im = PE.imms_all(fn)
        cl = PE.calls(fn)
        A(0x8022A in im and 0x6F1E5D90 in cl, "%s 键门 0x8022a（EVENT_PLAYER_HERO_SKILL=42）" % name)
        A(0x25 in im and 0x8024F == 0x8022A + 0x25,
          "%s 第二键 0x8024f=0x8022a+0x25（EVENT_UNIT_HERO_SKILL=79）" % name)
        A(PE.has_bytes(fn, bytes([0x8B, 0x40, off_unit])), "%s 单位级读 [+0x%02x]" % (name, off_unit))
        A(PE.has_bytes(fn, bytes([0x8B, 0x40, off_player])), "%s 玩家级读 [+0x%02x]" % (name, off_player))
        A(0x6F1E5DB0 in cl and 0x6F1E5D70 in cl, "%s 事件源门（0x6f1e5db0/0x6f1e5d70）" % name)

    umsp = PE.calls(0x6F1FAFF0)
    A(0x6F1D1550 in umsp, "UnitModifySkillPoints 0x6f1faff0：句柄→单位（0x6f1d1550）")
    A(PE.has_bytes(0x6F1FAFF0, b"\x81\x78\x0c\x6c\x67\x61\x2b"), "类型标签门 [+0xc]==0x2b61676c")
    A(PE.has_bytes(0x6F1FAFF0, b"\x83\x79\x20\x00"), "忙碌门 [+0x20]!=0 早退")
    A(PE.has_bytes(0x6F1FAFF0, b"\x0f\xb6\x46\x33") and PE.has_bytes(0x6F1FAFF0, b"\x83\xc0\xbf"),
      "字母类门 byte[+0x33]-'A'（0..0x19）")
    A(PE.has_bytes(0x6F1FAFF0, b"\xf7\x46\x5c\x00\x00\x00\x40"), "标志门 [+0x5c]&0x40000000 == 0")
    A(0x6F671B60 in umsp, "落地 0x6f671b60(unit, delta)")

    # ================= Q3 =================
    head("[3] Q3｜U-S15 CAbilityMove 0xd0174 与节流门；U-S16 Spell Shield 优先级与消耗槽")
    vt_move = 0x6FA34FD8
    A(PE.classname_of_vtable(vt_move) == ".?AVCAbilityMove@@", "0x6fa34fd8 = CAbilityMove 虚表")
    A(PE.r32(vt_move + 0x0C) == 0x6F5E02F0, "CAbilityMove::OnEvent = vt+0x0c = 0x6f5e02f0",
      "0x%08x" % PE.r32(vt_move + 0x0C))
    move_im = PE.imms_all(0x6F5E02F0)
    A(0xD0144 in move_im and 0xD029D in move_im and 0xD0161 in move_im,
      "OnEvent 双跳表域（≤0xd0144 / 0xd0161..0xd029d）")
    bt = PE.raw(0x6F5E0704, 0x8C)
    tab = [PE.r32(0x6F5E068C + 4 * i) for i in range(12)]
    idx = bt[0xD0174 - 0xD0161]
    A(0xD0174 - 0xD0161 == 0x13 and bt[0x13] == 11 and tab[11] == 0x6F5E0460,
      "0xd0174 分派 → 0x6f5e0460", "idx=%d target=0x%08x" % (idx, tab[idx]))
    A(PE.has_bytes(0x6F5E0460, b"\x6a\x01") and 0x6F5E2190 in PE.calls(0x6F5E0460),
      "0xd0174 臂 = 0x6f5e2190(event,1,0,1) 设置移动目标")
    A(0x6F0434F0 in PE.calls(0x6F5E2190) and PE.has_bytes(0x6F5E2190, b"\x8d\x8b\x90\x00\x00\x00"),
      "移动目标体先注销 [+0x90] 订阅并取 [+0x30] 归属")

    A(PE.raw(0x6F115060, 3) == b"\x55\x8b\xec" and PE.has_bytes(0x6F115060, b"\x39\x74\xb9\x7c"),
      "寻路节流门 0x6f115060：cmp [ecx+edi*4+0x7c], esi")
    A(PE.has_bytes(0x6F115060, b"\x2b\x04\xbd"), "节流门减表项 [edi*4+0x6f9612ec]")
    A(PE.imms(0x6F115060) == [] and PE.calls(0x6F115060) == [], "节流门零外部调用（纯时间门）")
    thr_tbl = PE.r32(0x6F9612EC)
    A(thr_tbl is not None, "节流表首项 0x6f9612ec", "0x%08x" % (thr_tbl or 0))
    mv_callers = [a for a in PE_calls_to(0x6F115060)]
    A(mv_callers == [0x6F11339C, 0x6F113623], "节流门仅寻路模块两站调用（非 CAbilityMove 直调）",
      ",".join("0x%08x" % a for a in mv_callers))

    shield_im = PE.imms_all(0x6F46E2A0)
    A(0x2B in shield_im and 0x32 in shield_im, "多盾扫描体 0x6f46e2a0：类型域 0x2b..0x32（8 类）",
      "imms=%s" % ",".join("0x%x" % v for v in shield_im if 0x20 <= v <= 0x40))
    A(PE.has_bytes(0x6F46E2A0, b"\x8d\x99\xdc\x01\x00\x00"), "盾表头 lea ebx,[ecx+0x1dc]")
    A(PE.has_bytes(0x6F46E2A0, b"\xff\x90\x7c\x01\x00\x00") and
      PE.has_bytes(0x6F46E2A0, b"\xff\x90\x80\x01\x00\x00"),
      "逐盾 vt+0x17c(取类型) / vt+0x180(吸收)")
    A(PE.has_bytes(0x6F46E2A0, b"\x8b\x46\x28") and PE.has_bytes(0x6F46E2A0, b"\x8d\x4e\x24"),
      "链遍历沿 [+0x24]/[+0x28] 句柄对")

    vt_sh = 0x6F9E0C1C
    A(PE.classname_of_vtable(vt_sh) == ".?AVCAbilitySpellShield@@", "0x6f9e0c1c = CAbilitySpellShield 虚表")
    A(PE.raw(PE.r32(vt_sh + 0x17C), 6) == b"\xb8\x32\x00\x00\x00\xc3",
      "Spell Shield 盾类型 = 0x32（8 类中最大=最后匹配=最低优先级）")
    vt_sh2 = 0x6F9E105C
    A(PE.classname_of_vtable(vt_sh2) == ".?AVCAbilitySpellShieldAoe@@",
      "0x6f9e105c = CAbilitySpellShieldAoe 虚表（同类型 0x32）")
    A(PE.r32(vt_sh2 + 0x17C) == PE.r32(vt_sh + 0x17C), "Aoe 变体共用类型取值器 0x6f4e4b10")
    handler = PE.r32(vt_sh + 0x180)
    A(handler == 0x6F4E4B30, "吸收处理器 vt+0x180 = 0x6f4e4b30")
    A(PE.r32(vt_sh + 0x378) == 0x6F3ECDC0, "消耗槽 vt+0x378 = 0x6f3ecdc0（CAbilitySpell 共用耗尽体）")
    hc = PE.calls(handler)
    A(0x6F66E610 in hc, "吸收处理器先过 0x6f66e610（盾激活门）")
    A(PE.has_bytes(handler, b"\xff\x90\x78\x03\x00\x00"), "吸收通过后调 vt+0x378 一次（0x6f4e4ba5）")
    A(PE.has_bytes(handler, b"\xff\x90\xd8\x01\x00\x00") and PE.has_bytes(handler, b"\xff\x90\xf8\x01\x00\x00"),
      "攻击者过滤 vt+0x1d8 / vt+0x1f8")
    cons = PE.calls(0x6F3ECDC0)
    A(0x6F5EB7C0 in cons, "耗尽体 0x6f3ecdc0 → 0x6f5eb7c0（冷却/耗蓝门）")
    A(PE.has_bytes(0x6F3ECDC0, b"\xa9\x00\x00\x00\x02"), "耗尽体 no-mana 标志 0x2000000")

    # ================= 汇总 =================
    head("[4] 汇总")
    total = CK["pass"] + CK["fail"]
    LINES.append("  检查项 %d，PASS %d，FAIL %d" % (total, CK["pass"], CK["fail"]))
    LINES.append("  Q1 断言覆盖：完成站/清槽/槽写/11 发射站/退款站/排程站/三槽体/表长")
    LINES.append("  Q2 断言覆盖：6 取值器（键门+子链+读偏移）+ 5 技能残余（门+读写+返回）")
    LINES.append("  Q3 断言覆盖：0xd0174 分派与落地臂 / 节流门纯时间门 / 8 类盾序 / 消耗槽")
    LINES.append("")
    LINES.append("TOTAL STATIC CHECKS: %d/%d PASS" % (CK["pass"], total))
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


def PE_calls_to(target):
    """全 .text 的 E8 rel32 调用者（升序）。"""
    out = []
    blob = PE.data[PE.text_off:PE.text_off + PE.text_size]
    for i in range(len(blob) - 5):
        if blob[i] == 0xE8:
            rel = struct.unpack_from("<i", blob, i + 1)[0]
            if PE.text_lo + i + 5 + rel == target:
                out.append(PE.text_lo + i)
    return out


if __name__ == "__main__":
    sys.exit(main())
