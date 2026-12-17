# -*- coding: utf-8 -*-
"""BATTLE-DEADARM-EV 探针（battle 台账 R444）：E-0318 单位死亡臂缺口补证——IsUnitType case1
DEAD 臂（vt+0x13c 虚调目标体）＋GetKillingUnit 匹配臂 killer 解析尾调体级。

用法：
  python -I evidence/parsers/probe_battle_deadarm_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_deadarm_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_deadarm_ev.py --check  # 校验盘面摘要字节一致

面（消费认领：DotA 两写码链 dota_firstattack／dota_lane_spawn_e0328 死亡处理器臂
NativeUnsupported 拒点＝harness 结构化拒维持面——call.rs case1「vt+0x13c 虚调」与
event_context.rs GetKillingUnit「匹配臂 killer 解析体未逐」两处禁猜拒）：
  Q1 IsUnitType 0x6f1e8cc0 全体 [0x6f1e8cc0,0x6f1e8e14) 340B＋跳表 27 项
     [0x6f1e8e14,0x6f1e8e80)：case1→0x6f1e8cf2＝mov eax,[esi]/mov ecx,esi/pop esi/
     pop ebp/jmp dword ptr [eax+0x13c]；默认臂 0x6f1e8e0f＝xor eax,eax/pop esi/
     pop ebp/ret；9/10/14..20 共臂 0x6f1e8e01（在档分类组）。
  Q2 CUnit vt 0x6fa4a704（E-0240 在档基址）+0x13c 槽＝0x6f671fc0（邻槽 +0x138/
     +0x140 对照钉）。
  Q3 DEAD 叶体 0x6f671fc0 [0x6f671fc0,0x6f671fca) 10B/4 条：mov eax,[ecx+0x5c]/
     shr eax,8/and eax,1/ret＝**[unit+0x5c]>>8&1（bit0x100 旗标读）**——与 E-0247
     「[+0x5c]bit0x100 已死门」对合；谓词域直读，无深链。
  Q4 GetKillingUnit 0x6f1e2dc0 全长 **86B/30 条**（勘正候选：e0269 补记七「64B
     全臂」旧界不含尾段 0x6f1e2dfd..0x6f1e2e15 wrap 座——登记不翻原文）：键泵
     0x6f1e5d90（返回 raw 事件 id）+0x80200→sub 0x80214/je＋sub 0x21/jne 双桶
     {0x80214,0x80235}→不匹配 xor/ret=0；0x80235 臂 call 0x6f1e5d70（槽 5 读
     事件对象）test/je→mov ecx,eax→call 0x6f668640；0x80214 臂同槽 5 读→
     jne 0x6f1e2df6→mov ecx,eax→call 0x6f248390；共同尾段 mov ecx,[0x6fbe4238]→
     call 0x6f1c3200→push 0/push esi→call 0x6f2651d0（E-0263 §5 GetTriggerUnit
     族包句柄底座，在档引用）。
  Q5 killer 解析体 A＝unit 线 0x6f668640 [0x6f668640,0x6f668655) 21B/8 条：
     mov eax,[ecx+0x30]/add ecx,0x2c/and eax,[ecx]/cmp eax,-1/jne→jmp 0x6f044150/
     xor eax,eax/ret＝**击杀源对 [evt+0x2c(tag)]/[evt+0x30(id)]，AND==-1 门（双双
     -1＝空 killer→0）**——对偶 E-0240/E-0247 填充锚 FUN_6f67b560（在档）。
  Q6 killer 解析体 B＝player 线 0x6f248390 [0x6f248390,0x6f2483a5) 21B/8 条：同构
     对偏移 [+0x38(tag)]/[+0x3c(id)]——player 单位线事件击杀源对另座。
  Q7 共享解析体 0x6f044150 [0x6f044150,0x6f04416b) 27B/11 条：mov edx,[ecx+4]/
     mov ecx,[ecx]→call 0x6f037350（tag 校验体，E-0318 ⑤ 在档门）→test/je ret0→
     cmp [eax+0x20],0/jne ret0→mov eax,[eax+0x54]/ret＝**{tag,id} 句柄对解析→
     [+0x20] 有效性门→返回 killer 对象指针 [+0x54]**；双解析体尾跳同座。
  Q8 tag 体 0x6f037350 [0x6f037350,0x6f0373be) 110B/47 条全转录：store=[0x6fbe40a8]
     双路径（tag<0x80000000：bound [store+0x1c]/array [store+0xc]/步长 8/门
     [entry+tag*8]==-2/obj=[entry+tag*8+4]；tag≥0x80000000：tag&0x7fffffff/bound
     [store+0x3c]/array [store+0x2c]）→obj 校验 [obj+0x18]==id(edx)→cmove 返回。
  Q9 ctx 槽读侧：GetTriggerEventId 0x6f1e5d90＝session 0x6fbe4238→0x6f1c3200→
     push 6→0x6f26b670（**槽 6＝事件 id**）；0x6f1e5d70＝同座 push 5（**槽 5＝
     事件对象**）→jmp 0x6f1d0a10（SEH 句柄解析）——GetTriggerPlayer（槽 3）/
     GetExpiredTimer（槽 5）同族在档互证。
  V  执行向量（uc_emu32 真字节执行台，分段单实例小向量）：
     V-A DEAD 叶体直执行 ecx∈{0,0x100,0xff,0x1ff,0x40000100}→(f>>8)&1；
     V-B IsUnitType 全分发（钩 0x6f1d1550 门替身）：ut=1 flags 五向量＋ut=0x1b
     越界→0＋null unit→0；
     V-C GetKillingUnit 全链（钩泵/槽5/wrap 替身）：①pair{-1,-1}→0 零 wrap；
     ②{tag=0x11,id=0x22}→合成句柄 store（A[0x11*8]=-2/OBJ+0x18=0x22/+0x20=0/
     +0x54=P）→wrap arg1==P→返替身句柄；③OBJ+0x20=1→0 零 wrap；④id 错配→0
     零 wrap；⑤0x80214 线 pair+0x38/+0x3c id=0x33→wrap arg1==P2；⑥键 0x99→0
     零槽 5 触碰；⑦0x80235 槽 5=0→0。

零 REA job（桥冷＝零桥 capstone＋unicorn 执行台通道）、零 crates/ 行为改动、
零 War3.exe 启动或 attach、零运行期探针、零视觉判读；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off as _va2off_secs

SUMMARY_REL = os.path.join("evidence", "summaries", "battle-deadarm-ev.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def va2off(va):
    return _va2off_secs(secs, va)


def rd(va):
    o = va2off(va)
    assert o is not None, f"VA {va:#x} not mapped"
    return struct.unpack_from("<I", data, o)[0]


def rb(va, n):
    o = va2off(va)
    assert o is not None, f"VA {va:#x} not mapped"
    return data[o:o + n]


def disasm_at(va, n):
    return list(md.disasm(rb(va, n), va))


CUNIT_VT = 0x6FA4A704          # E-0240 在档 CUnit vtable 基址
VT_DEAD_SLOT = CUNIT_VT + 0x13C
DEAD_LEAF = 0x6F671FC0
ISUNITTYPE = 0x6F1E8CC0
JT = 0x6F1E8E14
JT_END = JT + 27 * 4
GETKILL = 0x6F1E2DC0
PARSER_A = 0x6F668640          # unit 线（0x80235）
PARSER_B = 0x6F248390          # player 线（0x80214）
RESOLVER = 0x6F044150
TAGBODY = 0x6F037350
PUMP = 0x6F1E5D90              # GetTriggerEventId＝槽 6
SLOT5 = 0x6F1E5D70             # 槽 5＝事件对象
SESSION_G = 0x6FBE4238
TAGSTORE_G = 0x6FBE40A8
WRAP = 0x6F2651D0
SESSION_RESOLVE = 0x6F1C3200
SLOT_READER = 0x6F26B670

# 钉值（首跑标定后钉死；sha 为盘面字节重算对拍）
BODIES = {
    ISUNITTYPE: dict(end=0x6F1E8E14, size=340,
                     sha="516430bda0232b627f22b7209a8466798453856b145a3333468b7fb0bc07045f",
                     name="IsUnitType body（跳表前）"),
    DEAD_LEAF: dict(end=0x6F671FCA, size=10,
                    sha="032667d772840a388ae6ac60108096091e89598ecdc0ebf7ac2b1c619785a898",
                    name="DEAD leaf"),
    GETKILL: dict(end=0x6F1E2E16, size=86,
                  sha="164bd0f11e7e5375d03fe54da7d78eb6e5713a02bc5b8bad3cd176e768ee4f61",
                  name="GetKillingUnit"),
    PARSER_A: dict(end=0x6F668655, size=21,
                   sha="8096b7ada482a2e536f266a4d0c670dae5773ffda3f686674786c47868588e6f",
                   name="killer parser A（unit 线）"),
    PARSER_B: dict(end=0x6F2483A5, size=21,
                   sha="ad1082c95fb38b4dad11f4b1720a27b9c8d0ee6d917300196a34105a2f955b6e",
                   name="killer parser B（player 线）"),
    RESOLVER: dict(end=0x6F04416B, size=27,
                   sha="8d8ddceb27044ae9fd7c8ffa88a7b0eb21c49ff8b6bdd46b2947edd6d11bae5d",
                   name="shared resolver"),
    TAGBODY: dict(end=0x6F0373BE, size=110,
                  sha="5c1839d5a77260ce08d058d5f901920b1c86ce0a045bc1a0c97e0f13039efcb4",
                  name="tag body"),
    PUMP: dict(end=0x6F1E5DA5, size=21,
               sha="5bcd7f0f53d50942f4cdc6a7926c2c0d84e5cecaa269191fdbf66c1a8adc1ef6",
               name="GetTriggerEventId（槽 6）"),
    SLOT5: dict(end=0x6F1E5D8B, size=27,
                sha="b939b3d8ee42244dae872adfe93599993ee6f5b774653dfdb16b30a3d0ce358b",
                name="slot5 reader（jmp 终止）"),
}
JT_SHA = "607d31ee2900c6ec775c132b380449467a155357aedd995184b443823a3638e6"

for e in sorted(BODIES):
    meta = BODIES[e]
    blob = rb(e, meta["size"])
    sha = hashlib.sha256(blob).hexdigest()
    end = e + meta["size"]
    insns = disasm_at(e, meta["size"])
    check(f"Q.extent.{e:x}", sha == meta["sha"],
          f"[{e:#x},{end:#x}) {meta['size']}B/{len(insns)}条 sha={sha[:16]}…")
    emit(f"  {meta['name']} {e:#x}: [{e:#x},{end:#x}) {meta['size']}B/{len(insns)}条 sha={sha[:16]}…")

# ---------- Q1 跳表与 case1 形状 ----------
jt = [rd(JT + i * 4) for i in range(27)]
check("Q1.jt.blob", hashlib.sha256(rb(JT, JT_END - JT)).hexdigest() == JT_SHA, f"{len(jt)}项")
check("Q1.jt.case1", jt[1] == 0x6F1E8CF2, f"{jt[1]:#x}")
check("Q1.jt.common", all(jt[i] == 0x6F1E8E01 for i in (9, 10, 14, 15, 16, 17, 18, 19, 20)),
      "9/10/14..20→0x6f1e8e01 共臂（在档分类组）")
c1 = disasm_at(0x6F1E8CF2, 12)
c1_shape = [(x.mnemonic, x.op_str) for x in c1]
check("Q1.case1.block", c1_shape == [
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("jmp", "dword ptr [eax + 0x13c]"),
], " | ".join(f"{m} {o}" for m, o in c1_shape))
dflt = disasm_at(0x6F1E8E0F, 5)
dflt_shape = [(x.mnemonic, x.op_str) for x in dflt]
check("Q1.default.arm", dflt_shape == [
    ("xor", "eax, eax"), ("pop", "esi"), ("pop", "ebp"), ("ret", ""),
], " | ".join(f"{m} {o}" for m, o in dflt_shape))
emit(f"  跳表 27 项 case1→{jt[1]:#x}（vt+0x13c 虚调块）；默认臂→xor/ret=0")

# ---------- Q2 CUnit vt+0x13c 槽 ----------
slot = rd(VT_DEAD_SLOT)
check("Q2.vt13c.slot", slot == DEAD_LEAF, f"vt+0x13c={slot:#x}")
nb = {d: rd(CUNIT_VT + d) for d in (0x138, 0x140)}
emit(f"  CUnit vt {CUNIT_VT:#x}+0x13c={slot:#x}；邻槽 +0x138={nb[0x138]:#x} +0x140={nb[0x140]:#x}")

# ---------- Q3 DEAD 叶体语义（操作数机械派生） ----------
leaf = disasm_at(DEAD_LEAF, 10)
leaf_shape = [(x.mnemonic, x.op_str) for x in leaf]
check("Q3.leaf.block", leaf_shape == [
    ("mov", "eax, dword ptr [ecx + 0x5c]"),
    ("shr", "eax, 8"),
    ("and", "eax, 1"),
    ("ret", ""),
], " | ".join(f"{m} {o}" for m, o in leaf_shape))
emit("  DEAD 谓词＝[unit+0x5c]>>8&1（bit0x100 旗标读——E-0247 已死门对合；写方=死亡处理器旗标步 +0x5c|=0x100 在档）")

# ---------- Q4 GetKillingUnit 键派发与尾段（操作数机械派生） ----------
gk = disasm_at(GETKILL, 86)
gm = {x.address: (x.mnemonic, x.op_str) for x in gk}


def _imm(op):
    return int(op.split(",")[1].strip(), 16) if op.split(",")[1].strip().startswith("0x") else int(op.split(",")[1].strip())


sub1 = _imm(gm[0x6F1E2DCB][1])
sub2 = _imm(gm[0x6F1E2DD2][1])
check("Q4.keys", (sub1, sub2) == (0x80214, 0x21), f"sub {sub1:#x} / sub {sub2:#x}→双桶 {{0x80214,0x80235}}")
calls = {}
for x in gk:
    if x.mnemonic == "call":
        tgt = int(x.op_str, 16)
        calls.setdefault(tgt, []).append(x.address)
check("Q4.pump.slot5", calls.get(PUMP) == [0x6F1E2DC0] and calls.get(SLOT5) == [0x6F1E2DD7, 0x6F1E2DE9],
      f"pump {calls.get(PUMP)} slot5 {calls.get(SLOT5)}")
check("Q4.tail.calls", calls.get(PARSER_A) == [0x6F1E2DE2] and calls.get(PARSER_B) == [0x6F1E2DF8],
      f"A {calls.get(PARSER_A)} B {calls.get(PARSER_B)}")
check("Q4.epilogue.wrap", calls.get(WRAP) == [0x6F1E2E0F] and calls.get(SESSION_RESOLVE) == [0x6F1E2E05],
      f"wrap {calls.get(WRAP)} session {calls.get(SESSION_RESOLVE)}")
check("Q4.session.global", any("0x6fbe4238" in x.op_str for x in gk),
      "mov ecx,[0x6fbe4238] 尾段在体")

# ---------- Q5/Q6 解析体对偏移与尾跳（操作数机械派生） ----------
pa = disasm_at(PARSER_A, 21)
pa_ops = [(x.mnemonic, x.op_str) for x in pa]
check("Q5.parserA.block", pa_ops == [
    ("mov", "eax, dword ptr [ecx + 0x30]"),
    ("add", "ecx, 0x2c"),
    ("and", "eax, dword ptr [ecx]"),
    ("cmp", "eax, -1"),
    ("jne", "0x6f668650"),
    ("xor", "eax, eax"),
    ("ret", ""),
    ("jmp", hex(RESOLVER)),
], " | ".join(f"{m} {o}" for m, o in pa_ops))
check("Q5.parserA.pair", pa_ops[0] == ("mov", "eax, dword ptr [ecx + 0x30]") and
      pa_ops[1] == ("add", "ecx, 0x2c") and pa_ops[3] == ("cmp", "eax, -1"),
      "[evt+0x30]&[evt+0x2c]==-1 门")
check("Q5.parserA.tail", pa_ops[7] == ("jmp", hex(RESOLVER)), f"尾跳 {pa_ops[7][1]}")
check("Q5.parserA.pad", rb(PARSER_A + 21, 11) == b"\xcc" * 11, "尾 int3 填充→邻体 0x6f668660 分界")

pb = disasm_at(PARSER_B, 21)
pb_ops = [(x.mnemonic, x.op_str) for x in pb]
check("Q6.parserB.pair", pb_ops[0] == ("mov", "eax, dword ptr [ecx + 0x3c]") and
      pb_ops[1] == ("add", "ecx, 0x38") and pb_ops[3] == ("cmp", "eax, -1"),
      "[evt+0x3c]&[evt+0x38]==-1 门")
check("Q6.parserB.tail", pb_ops[7] == ("jmp", hex(RESOLVER)), f"尾跳 {pb_ops[7][1]}")
check("Q6.parserB.pad", rb(PARSER_B + 21, 11) == b"\xcc" * 11, "尾 int3 填充→邻体 0x6f2483b0 分界")

# ---------- Q7 共享解析体 ----------
rs = disasm_at(RESOLVER, 27)
rs_ops = [(x.mnemonic, x.op_str) for x in rs]
check("Q7.resolver.block", rs_ops == [
    ("mov", "edx, dword ptr [ecx + 4]"),
    ("mov", "ecx, dword ptr [ecx]"),
    ("call", hex(TAGBODY)),
    ("test", "eax, eax"),
    ("je", "0x6f044168"),
    ("cmp", "dword ptr [eax + 0x20], 0"),
    ("jne", "0x6f044168"),
    ("mov", "eax, dword ptr [eax + 0x54]"),
    ("ret", ""),
    ("xor", "eax, eax"),
    ("ret", ""),
], " | ".join(f"{m} {o}" for m, o in rs_ops))
emit("  共享解析＝{tag=[ecx],id=[ecx+4]}→tag 体→[obj+0x20]==0 门→返回 [obj+0x54]（killer 对象指针）")

# ---------- Q8 tag 体双路径（操作数机械派生） ----------
tb = disasm_at(TAGBODY, 110)
t_ops = [(x.mnemonic, x.op_str) for x in tb]
t_by = {x.address: (x.mnemonic, x.op_str) for x in tb}
check("Q8.store.global", t_by[0x6F037352] == ("mov", "esi, dword ptr [0x6fbe40a8]"),
      f"store={TAGSTORE_G:#x}")
check("Q8.highbitsplit", t_by[0x6F03735D] == ("shr", "edi, 0x1f") and t_by[0x6F037360] == ("test", "edi, edi"),
      "tag bit31 双路径分流")
check("Q8.lowpath", t_by[0x6F037364] == ("cmp", "ecx, dword ptr [esi + 0x1c]") and
      t_by[0x6F037369] == ("mov", "eax, dword ptr [esi + 0xc]") and
      t_by[0x6F03736C] == ("cmp", "dword ptr [eax + ecx*8], -2") and
      t_by[0x6F0373B0] == ("mov", "ecx, dword ptr [eax + ecx*8 + 4]") and
      t_by[0x6F0373B6] == ("cmp", "dword ptr [ecx + 0x18], ebx"),
      "低路径：bound[+0x1c]/array[+0xc]/步长8/-2 门/obj[+4]/id 校验 [obj+0x18]==ebx")
check("Q8.highpath", t_by[0x6F037378] == ("mov", "edx, ecx") and
      t_by[0x6F03737A] == ("and", "edx, 0x7fffffff") and
      t_by[0x6F037380] == ("cmp", "edx, dword ptr [esi + 0x3c]") and
      t_by[0x6F037385] == ("mov", "eax, dword ptr [esi + 0x2c]"),
      "高路径：tag&0x7fffffff/bound[+0x3c]/array[+0x2c]")
check("Q8.cmove", t_by[0x6F0373A7] == ("cmove", "eax, ecx") and t_by[0x6F0373BA] == ("cmove", "eax, ecx"),
      "双路径尾 cmove（id 匹配→obj 否则 0）")

# ---------- Q9 ctx 槽读侧 ----------
pump = disasm_at(PUMP, 21)
p_ops = [(x.mnemonic, x.op_str) for x in pump]
check("Q9.pump.slot6", p_ops == [
    ("mov", "ecx, dword ptr [0x6fbe4238]"),
    ("call", hex(SESSION_RESOLVE)),
    ("push", "6"),
    ("mov", "ecx, eax"),
    ("call", hex(SLOT_READER)),
    ("ret", ""),
], " | ".join(f"{m} {o}" for m, o in p_ops))
s5 = disasm_at(SLOT5, 27)
s_ops = [(x.mnemonic, x.op_str) for x in s5]
check("Q9.slot5.push5", s_ops[2] == ("push", "5") and s_ops[-1] == ("jmp", "0x6f1d0a10"),
      "槽 5＝事件对象；尾跳 0x6f1d0a10 SEH 解析")
emit("  槽 6＝事件 id（pump）；槽 5＝事件对象；GetTriggerPlayer 槽 3/GetExpiredTimer 槽 5 同族在档互证")

# ---------- Q10 勘正候选观察 ----------
emit("  勘正候选（登记不翻原文·归属窗裁定）：e0269 补记七「GetKillingUnit 0x6f1e2dc0（64B 全臂）」"
     "——体全长 86B/30 条；旧 64B 界不含尾段 [0x6f1e2dfd,0x6f1e2e16) wrap 座（本次体级转录补证）")

# ---------- V 执行向量（uc 真字节执行台） ----------
emit()
emit("== V 执行向量（uc_emu32 分段单实例小向量） ==")
from uc_emu32 import Machine

m = Machine(GAME)
wrap_calls = []
slot5_calls = [0]
pump_value = [0]
slot5_value = [0]
gate_value = [0]


def _hook_pump(mm, argbase):
    return 0, pump_value[0]


def _hook_slot5(mm, argbase):
    slot5_calls[0] += 1
    return 0, slot5_value[0]


def _hook_wrap(mm, argbase):
    arg1 = mm.r32(argbase)
    wrap_calls.append(arg1)
    # 真 wrap（0x6f2651d0）null 门：test ebx,ebx→je 走 null 返路径——替身同构。
    return 2, (0x7777 if arg1 else 0)


def _hook_session(mm, argbase):
    return 0, 0x5E5510


def _hook_gate(mm, argbase):
    return 0, gate_value[0]


m.add_func_hook(PUMP, _hook_pump)
m.add_func_hook(SLOT5, _hook_slot5)
m.add_func_hook(WRAP, _hook_wrap)
m.add_func_hook(SESSION_RESOLVE, _hook_session)
m.add_func_hook(0x6F1D1550, _hook_gate)

# 合成对象（堆 bump，一次分配全链复用）
VT = m.alloc(0x200)
U = m.alloc(0x300)
m.w32(U + 0, VT)
m.w32(VT + 0x13C, DEAD_LEAF)
E = m.alloc(0x60)
STORE = m.alloc(0x80)
ARR = m.alloc(0x40 * 8)
OBJ = m.alloc(0x100)
OBJ2 = m.alloc(0x100)
m.w32(TAGSTORE_G, STORE)
m.w32(STORE + 0x1C, 0x40)
m.w32(STORE + 0x0C, ARR)

# V-A DEAD 叶体直执行（ecx=unit 记录指针，读 [ecx+0x5c]）
REC = m.alloc(0x100)
for f in (0x0, 0x100, 0xFF, 0x1FF, 0x40000100):
    m.w32(REC + 0x5C, f)
    eax, _ = m.call(DEAD_LEAF, ecx=REC, max_insns=64)
    check(f"V-A.leaf.{f:#x}", eax == ((f >> 8) & 1), f"[REC+0x5c]={f:#x}→{eax}")

# V-B IsUnitType 全分发（钩门替身）
for f in (0x0, 0x100, 0xFF, 0x1FF):
    m.w32(U + 0x5C, f)
    gate_value[0] = U
    eax, _ = m.call(ISUNITTYPE, args=(U, 1), max_insns=512)
    check(f"V-B.isdead.{f:#x}", eax == ((f >> 8) & 1), f"ut=1 flags={f:#x}→{eax}")
gate_value[0] = U
m.w32(U + 0x5C, 0x100)
eax, _ = m.call(ISUNITTYPE, args=(U, 0x1B), max_insns=512)
check("V-B.oob.ut1b", eax == 0, f"ut=0x1b（>0x1a 越界）→{eax}")
gate_value[0] = 0
eax, _ = m.call(ISUNITTYPE, args=(0, 1), max_insns=512)
check("V-B.null.unit", eax == 0, f"null unit→{eax}")

# V-C GetKillingUnit 全链
FAKE_H = 0x7777

# ①pair{-1,-1}→解析 0→尾段 wrap(0)→返 0（wrap null 门替身同构）
pump_value[0] = 0x35
slot5_value[0] = E
m.w32(E + 0x2C, 0xFFFFFFFF)
m.w32(E + 0x30, 0xFFFFFFFF)
wrap_calls.clear()
slot5_calls[0] = 0
eax, _ = m.call(GETKILL, max_insns=2048)
check("V-C.1.empty.pair", eax == 0 and wrap_calls == [0] and slot5_calls[0] == 1,
      f"pair{{-1,-1}}→{eax} wrap_arg1={[hex(x) for x in wrap_calls]} slot5={slot5_calls[0]}")

# ②有效对→tag 解析→wrap arg1==P→替身句柄
m.w32(E + 0x2C, 0x11)
m.w32(E + 0x30, 0x22)
m.w32(ARR + 0x11 * 8, 0xFFFFFFFE)
m.w32(ARR + 0x11 * 8 + 4, OBJ)
m.w32(OBJ + 0x18, 0x22)
m.w32(OBJ + 0x20, 0)
P1 = 0x1111000
m.w32(OBJ + 0x54, P1)
wrap_calls.clear()
eax, _ = m.call(GETKILL, max_insns=2048)
check("V-C.2.hit", eax == FAKE_H and wrap_calls == [P1], f"→{eax:#x} wrap_arg1={[hex(x) for x in wrap_calls]}")

# ③OBJ+0x20=1（无效门）→解析 0→wrap(0)→返 0
m.w32(OBJ + 0x20, 1)
wrap_calls.clear()
eax, _ = m.call(GETKILL, max_insns=2048)
check("V-C.3.gate.block", eax == 0 and wrap_calls == [0], f"→{eax} wrap_arg1={[hex(x) for x in wrap_calls]}")
m.w32(OBJ + 0x20, 0)

# ④id 错配（OBJ+0x18≠0x22）→解析 0→wrap(0)→返 0
m.w32(OBJ + 0x18, 0x99)
wrap_calls.clear()
eax, _ = m.call(GETKILL, max_insns=2048)
check("V-C.4.id.mismatch", eax == 0 and wrap_calls == [0], f"→{eax} wrap_arg1={[hex(x) for x in wrap_calls]}")
m.w32(OBJ + 0x18, 0x22)

# ⑤player 线 0x80214：pair+0x38/+0x3c id=0x33
pump_value[0] = 0x14
m.w32(E + 0x38, 0x11)
m.w32(E + 0x3C, 0x33)
m.w32(ARR + 0x11 * 8 + 4, OBJ2)
m.w32(OBJ2 + 0x18, 0x33)
m.w32(OBJ2 + 0x20, 0)
P2 = 0x2222000
m.w32(OBJ2 + 0x54, P2)
wrap_calls.clear()
slot5_calls[0] = 0
eax, _ = m.call(GETKILL, max_insns=2048)
check("V-C.5.playerline", eax == FAKE_H and wrap_calls == [P2] and slot5_calls[0] == 1,
      f"→{eax:#x} wrap_arg1={[hex(x) for x in wrap_calls]} slot5={slot5_calls[0]}")

# ⑥键不匹配（0x80299）→0 零槽 5
pump_value[0] = 0x99
wrap_calls.clear()
slot5_calls[0] = 0
eax, _ = m.call(GETKILL, max_insns=2048)
check("V-C.6.key.miss", eax == 0 and slot5_calls[0] == 0 and len(wrap_calls) == 0,
      f"→{eax} slot5={slot5_calls[0]} wrap={len(wrap_calls)}")

# ⑦0x80235 但槽 5=0→0
pump_value[0] = 0x35
slot5_value[0] = 0
wrap_calls.clear()
slot5_calls[0] = 0
eax, _ = m.call(GETKILL, max_insns=2048)
check("V-C.7.slot5.null", eax == 0 and slot5_calls[0] == 1 and len(wrap_calls) == 0,
      f"→{eax} slot5={slot5_calls[0]} wrap={len(wrap_calls)}")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-DEADARM-EV（battle 台账 R444）＝E-0318 单位死亡臂缺口补证——IsUnitType case1 DEAD 臂"
     "（vt+0x13c 槽→0x6f671fc0 叶体＝[unit+0x5c]>>8&1）＋GetKillingUnit 全链体级（双桶键门→槽 5"
     "事件对象→双 killer 解析体→共享 tag 解析→wrap 包句柄）。零 REA job、零 crates/ 改动、"
     "零 War3.exe 启动/attach、零运行期探针。")

out = "\n".join(EMIT_LINES) + "\n"
print(out)

if "--write" in sys.argv:
    if nfail:
        sys.exit(f"REFUSED: {nfail} FAIL")
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(f"SUMMARY WRITTEN {SUMMARY_REL} {len(out.encode('utf-8'))}B")
elif "--check" in sys.argv:
    with open(SUMMARY_REL, "rb") as f:
        disk = f.read()
    same = disk == out.encode("utf-8")
    print(f"CHECK {'SAME' if same else 'MISMATCH'} sha256={hashlib.sha256(disk).hexdigest()}")
    sys.exit(0 if same else 1)
elif nfail:
    sys.exit(f"{nfail} FAIL")
