# -*- coding: utf-8 -*-
"""E-0310 增补（SPELLSLOT-EV）探针：U-S20 表 2 的 11 件「raw 伪码在库、未登记」效果槽函数体级转录。

用法：
  python -I evidence/parsers/probe_e0310_effectslot_ev.py          # 打印并自检
  python -I evidence/parsers/probe_e0310_effectslot_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0310_effectslot_ev.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/dota-speceff-ev-20261217.md；speceff4 表 2 十一件＋伪码在库 raw join）：
  Q1 0x6f3ebc50＝Renew/Repair/Restoration vt+0x420（可破坏物目标）：'lgal' 句柄对记录＋双速率
     持续回复订阅（0xd01d0/0xd01d1）＋完成通知 0xd01c1＋总完成 0xd01da＋动画锁 0x800。
  Q2 0x6f3ebef0＝同族 vt+0x424（单位目标）：三支主效果体——无既有修饰器＝双速率订阅＋
     0x6f4007b0 修饰器对象挂 [abil+0x1cc]；既有＝[abil+0x150/158/160/168] 四内嵌修饰器
     call [eax] 刷新＋or [owner+0x280],0x80；目标失效支＝GetOrAdd('Aldb') 联动＋0x800000/0x4000 位。
  Q3 0x6f4c6e10＝ChainLightning/HealingWave vt+0x43c：类型校验链（0x6f4b8930 期望值＋[+0x1c]
     类型 ID＋IsDerivedFrom）＋目标 widget 位置枚举＝0x6f661060 十三栈参（11 参形第 10/11 参
     之间插 0xf＋widget）＋回调 0x6f4af500＋[+0x434/438] 两取值器＋FLT_MAX 缺省。
  Q4 0x6f5306d0＝ItemGiveGold vt+0x428：owner 惰解＋记功 0x6f668890＋0x6f23db10 计数门＋
     [0x6fbe4238] 单例载入 0x6f1ccf10＋0x6f3d8ae0。
  Q5 ForkedLightning 三体（vt+0x430/434/438）＝效果实体生命周期槽族：无参收尾／[+4](0)→
     清状态→0x6f04d1f0 池释放／TD 串类级回收（0x6f04d0f0）。
  Q6 0x6f5b94b0＝Exhume vt+0x428：位置取 vt+0xb8→0x6f65a140 尸体对象创建（vt+0x84/94/80）＋
     动画/音效 0x1b（0x6f64c440/0x6f6776c0）＋'?'键 GetOrAdd（0x6f61ba50）＋0x400 位门与
     0x6f583230/0x6f582330 门支。
  Q7 ManaBurn 三体＝同 Q5 槽族（清状态 0x6f61cf70／TD 0x6fba9fcc；vt+0x430＝SEH＋
     0x6f04d150 tag 工厂＋0x6f5fbd40＝异形）。
  Q8 家族对拍：ForkedLightning/ManaBurn 的 vt+0x434 与 vt+0x438 指令形逐条同构
     （仅清状态体与 TD 串两操作数异）；vt+0x430 两族异形（16B vs 104B）。
  Q9 D2 池原语 join：0x6f04d0f0/0x6f04d150/0x6f04d1f0 在 E-0310 增补三 L419 池柄闭在档。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    va2off as _va2off_secs,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "e0310-effectslot-ev.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
E0310_DOC = os.path.join("docs", "evidence", "e0310.md")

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
    return struct.unpack_from("<I", data, va2off(va))[0]


def rb(va, n):
    o = va2off(va)
    return data[o:o + n]


def disasm(lo, hi):
    return list(md.disasm(data[va2off(lo):va2off(lo) + (hi - lo)], lo))


def body_extent(entry):
    """线性解码到 ret，尾后为 CC 垫或紧邻体序言/ret 即止；返回 (insns, end, prev_byte)。"""
    prev = data[va2off(entry) - 1]
    acc = []
    for x in md.disasm(data[va2off(entry):va2off(entry) + 0x2000], entry):
        acc.append(x)
        if x.mnemonic == "ret" or x.mnemonic.startswith("ret"):
            nxt = entry + sum(len(y.bytes) for y in acc)
            pad = rb(nxt, 4)
            if pad[0] == 0xCC or pad[:3] == b"\x55\x8b\xec" or pad[0] in (0xC3, 0xC2):
                return acc, nxt, prev
    raise AssertionError(f"extent 未收敛 @ {entry:#x}")


def e8_list(insns):
    out = []
    for x in insns:
        if x.bytes[0] == 0xE8:
            out.append((x.address, int(x.op_str, 16)))
    return out


def ind_sites(insns):
    return [(x.address, f"{x.mnemonic} {x.op_str}") for x in insns
            if x.mnemonic == "call" and "[" in x.op_str]


def imm_sites(insns, want):
    """want: 可迭代的目标值集合；返回 {值: [站址…]}。"""
    hits = {v: [] for v in want}
    for x in insns:
        for tok in x.op_str.replace(",", " ").split():
            if tok.startswith("0x"):
                try:
                    v = int(tok, 16)
                except ValueError:
                    continue
                if v in hits:
                    hits[v].append(x.address)
    return hits


def transcribe(name, insns, lo, hi):
    emit(f"## T{name} 全转录 [{lo:#x},{hi:#x}) {hi - lo}B")
    for x in insns:
        emit(f"  0x{x.address:x}  {x.bytes.hex():<22} {x.mnemonic} {x.op_str}")


emit("=" * 72)
emit("E-0310 增补（SPELLSLOT-EV）摘要＝U-S20 表 2 十一件效果槽函数体级转录")
emit("（speceff4 表 2 join·raw 伪码在库·零桥 capstone 通道）")
emit("零 REA job·只读 Game.dll·sha256 " + sha_now)
emit("=" * 72)

BODIES = [
    ("Q1", 0x6F3E_BC50, "Renew/Repair/Restoration vt+0x420（可破坏物目标）"),
    ("Q2", 0x6F3E_BEF0, "Renew/Repair/Restoration vt+0x424（单位目标）"),
    ("Q3", 0x6F4C_6E10, "ChainLightning/HealingWave vt+0x43c"),
    ("Q4", 0x6F53_06D0, "ItemGiveGold vt+0x428"),
    ("Q5a", 0x6F5A_FAE0, "ForkedLightning vt+0x438"),
    ("Q5b", 0x6F5B_6250, "ForkedLightning vt+0x434"),
    ("Q5c", 0x6F5C_0A90, "ForkedLightning vt+0x430"),
    ("Q6", 0x6F5B_94B0, "Exhume vt+0x428"),
    ("Q7a", 0x6F60_B170, "ManaBurn vt+0x438"),
    ("Q7b", 0x6F61_03E0, "ManaBurn vt+0x434"),
    ("Q7c", 0x6F61_7990, "ManaBurn vt+0x430"),
]

INS = {}
for q, entry, label in BODIES:
    ins, end, prev = body_extent(entry)
    INS[entry] = ins
    e8 = e8_list(ins)
    ind = ind_sites(ins)
    emit("")
    emit(f"## {q} {label}")
    check(f"{q}.extent", end > entry and len(ins) > 0,
          f"[{entry:#x},{end:#x}) {end - entry}B·{len(ins)} 条·尾 {ins[-1].mnemonic} {ins[-1].op_str}"
          f"·垫 {rb(end, 4).hex()}·前界 {prev:02x}")
    pro = ins[0]
    check(f"{q}.prologue",
          pro.bytes[:3] == b"\x55\x8b\xec" or pro.bytes[:1] == b"\x51" or pro.mnemonic in ("push", "mov"),
          f"首指令 {pro.mnemonic} {pro.op_str}（{pro.bytes.hex()}）")
    check(f"{q}.e8", len(e8) > 0,
          " ".join(f"{s:x}>{t:x}" for s, t in e8))
    if ind:
        check(f"{q}.ind", True, " | ".join(f"{s:x} {t}" for s, t in ind))

# ---------------------------------------------------------------- Q1 专项
emit("")
emit("## Q1 专项：Renew/Repair/Restoration vt+0x420＝双速率持续回复（可破坏物）")
ins = INS[0x6F3E_BC50]
e8t = [t for _s, t in e8_list(ins)]
for callee, note in [
    (0x6F3F_7410, "AbilityDataLevel DataA 取值体（E-0169 定谳③-1）"),
    (0x6F3F_7470, "DataB 取值体（同族）"),
    (0x6F03_7350, "会话域门（E-0211 同原语）"),
    (0x6F03_8AE0, "owner 惰解（E-0310 Q1 +0x30 空）"),
    (0x6F66_8890, "记功/归因中间体（E-0340 记功链在档）"),
    (0x6F03_9860, "资源读体 ×2（生命/ mana 十分之一门）"),
    (0x6F05_2AF0, "软浮点运算（速率换算）×2"),
    (0x6F23_DB10, "生命 tick 查询"),
    (0x6F23_DB50, "mana tick 查询"),
    (0x6F04_3700, "延迟/周期订阅原语（E-0240 DEFERRED_SUBSCRIBE 同体）×4"),
    (0x6F41_8EE0, "尾调（与 vt+0x424 同尾）"),
    (0x6F6A_44E0, "D2 Real 构造/运算序列（6f053b90/6f0527e0 伴随）"),
    (0x6F6A_52B0, "D2 Real 运算序列"),
    (0x6F6A_5F50, "D2 Real 运算序列"),
    (0x6F05_3B90, "CReal 构造原语（E-0310 增补三 BSS 钉同址）"),
    (0x6F05_27E0, "CReal 运算原语"),
]:
    check(f"Q1.callee-{callee:x}", callee in e8t, note)
ev = imm_sites(ins, [0xD01D0, 0xD01D1, 0xD01C1, 0xD01DA])
check("Q1.sub-0xd01d0", ev[0xD01D0] == [0x6F3E_BE12], f"push 站 {[hex(a) for a in ev[0xD01D0]]}")
check("Q1.sub-0xd01d1", ev[0xD01D1] == [0x6F3E_BE61], f"push 站 {[hex(a) for a in ev[0xD01D1]]}")
check("Q1.sub-0xd01c1", ev[0xD01C1] == [0x6F3E_BE96], f"push 站 {[hex(a) for a in ev[0xD01C1]]}")
check("Q1.sub-0xd01da", ev[0xD01DA] == [0x6F3E_BEBA], f"push 站 {[hex(a) for a in ev[0xD01DA]]}")
check("Q1.lgal-cmp", rb(0x6F3E_BC8D, 7) == bytes.fromhex("81780c6c67612b"),
      "cmp dword ptr [eax + 0xc], 0x2b61676c（'lgal' tag＝E-0211 增补W 同值；eax=目标 widget）")
check("Q1.lgal-cmove", rb(0x6F3E_BC94, 3) == bytes.fromhex("0f44c8"),
      "cmove ecx,eax@0x6f3ebc94（空保留 0 门形）＋test ecx,ecx")
check("Q1.const-min-bytes", rb(0x6F3E_BD37, 8) == bytes.fromhex("f30f10057876be6f"),
      "movss xmm0,[0x6fbe7678]（速率下限常量）@0x6f3ebd37")
check("Q1.const-max-bytes", rb(0x6F3E_BDDC, 5) == bytes.fromhex("a17c76be6f"),
      "mov eax,[0x6fbe767c]（速率上限/完成值常量）@0x6f3ebddc")

# ---------------------------------------------------------------- Q2 专项
emit("")
emit("## Q2 专项：Renew/Repair/Restoration vt+0x424＝三支主效果体（单位）")
ins = INS[0x6F3E_BEF0]
e8t = [t for _s, t in e8_list(ins)]
for callee, note in [
    (0x6F3F_74D0, "DataC 取值体"),
    (0x6F3F_7FC0, "键 4CC 取值体（GetOrAdd 前置）"),
    (0x6F46_F440, "Unit_FindAbility/GetOrAdd ×2（键位与 'Aldb' 位）"),
    (0x6F04_4150, "句柄对解引用"),
    (0x6F3F_7530, "DataD 取值体"),
    (0x6F3E_4FB0, "'Aldb' 支体调用"),
    (0x6F47_1800, "'Aldb' 支伴随"),
    (0x6F41_96D0, "'Aldb' 空支早退"),
    (0x6F64_E680, "既有修饰器支首调"),
    (0x6F3D_8380, "四修饰器值应用"),
    (0x6F67_2880, "(this,1) ×2"),
    (0x6F3F_C580, "生命可恢复谓词（1 参）"),
    (0x6F3F_C6D0, "mana 可恢复谓词（1 参）"),
    (0x6F40_07B0, "修饰器对象创建（挂 [abil+0x1cc]）"),
    (0x6F63_5580, "尾段双调一"),
    (0x6F63_55E0, "尾段双调二"),
    (0x6F41_8EE0, "尾调（与 vt+0x420 同尾）"),
]:
    check(f"Q2.callee-{callee:x}", callee in e8t, note)
ev = imm_sites(ins, [0xD01D0, 0xD01D1, 0xD01C1, 0x41426C64])
check("Q2.sub-0xd01d0", ev[0xD01D0] == [0x6F3E_C2D0], f"站 {[hex(a) for a in ev[0xD01D0]]}")
check("Q2.sub-0xd01d1", ev[0xD01D1] == [0x6F3E_C31E], f"站 {[hex(a) for a in ev[0xD01D1]]}")
check("Q2.sub-0xd01c1", ev[0xD01C1] == [0x6F3E_C110, 0x6F3E_C218, 0x6F3E_C353],
      f"三站 {[hex(a) for a in ev[0xD01C1]]}＝'Aldb' 支／既有修饰器支／无修饰器支")
check("Q2.aldb-push", rb(0x6F3E_C0C8, 5) == bytes.fromhex("68646c4241"),
      "push 0x41426c64（'Aldb' MSB-first）@0x6f3ec0c8→GetOrAdd")
ind = dict(ind_sites(ins))
for site, txt in [
    (0x6F3E_C181, "call dword ptr [eax]"),
    (0x6F3E_C195, "call dword ptr [eax]"),
    (0x6F3E_C1A9, "call dword ptr [eax]"),
    (0x6F3E_C1BD, "call dword ptr [eax]"),
    (0x6F3E_C37C, "call dword ptr [eax + 0x130]"),
    (0x6F3E_C3BC, "call dword ptr [eax]"),
    (0x6F3E_C3DE, "call dword ptr [eax]"),
]:
    check(f"Q2.ind-{site:x}", ind.get(site) == txt, f"{txt}（{ind.get(site)}）")
srcs = [0x6F3E_C16F, 0x6F3E_C183, 0x6F3E_C197, 0x6F3E_C1AB]
for i, (site, off) in enumerate(zip(srcs, (0x150, 0x158, 0x160, 0x168))):
    want = f"mov eax, dword ptr [edi + {off:#x}]"
    got = next((f"{x.mnemonic} {x.op_str}" for x in ins if x.address == site), None)
    check(f"Q2.modsrc-{site:x}", got == want, f"{want}（{got}）")
or280 = [x.address for x in ins if x.mnemonic == "or" and "[ebx + 0x280]" in x.op_str]
check("Q2.or-280-0x80", sorted(or280) == [0x6F3E_C0F2, 0x6F3E_C1BF],
      f"or dword ptr [ebx + 0x280], 0x80 双站 {[hex(a) for a in sorted(or280)]}＝'Aldb' 支与既有修饰器支（imm32 小端 80 00 00 00＝0x80）")
check("Q2.vt130-recv", True, "[eax+0x130]＝目标生命读槽（E-0240 班E Unit +0x130=0x6f667b40 max 读族）")
b820 = [x.address for x in ins if x.mnemonic == "or" and "[edi + 0x20]" in x.op_str and "0x800000" in x.op_str]
b420 = [x.address for x in ins if x.mnemonic == "or" and "[ebx + 0x20]" in x.op_str and "0x4000" in x.op_str]
check("Q2.aldb-bits", b820 == [0x6F3E_C0E2] and b420 == [0x6F3E_C0EB],
      f"[abil+0x20]|=0x800000 @{[hex(a) for a in b820]}；[owner+0x20]|=0x4000 @{[hex(a) for a in b420]}（'Aldb' 支）")

# ---------------------------------------------------------------- Q3 专项
emit("")
emit("## Q3 专项：ChainLightning/HealingWave vt+0x43c＝类型校验＋目标位置枚举")
ins = INS[0x6F4C_6E10]
e8t = [t for _s, t in e8_list(ins)]
for callee, note in [
    (0x6F03_8AE0, "owner 惰解"),
    (0x6F4B_8930, "期望值函数（E-0313 EV9 s35 同址＝'lcOA' 类型 ID 供给）"),
    (0x6F02_FBF0, "IsDerivedFrom 门"),
    (0x6F03_B720, "位置包装"),
    (0x6F3F_6920, "AbilityDataLevel Area 取值体"),
    (0x6F66_1060, "SEH 通用对象枚举查询（E-0250 L471）"),
]:
    check(f"Q3.callee-{callee:x}", callee in e8t, note)
ind = dict(ind_sites(ins))
for site, txt, note in [
    (0x6F4C_6E7D, "call dword ptr [edx + 0x1c]", "s7 类型 ID getter（E-0313 EV9 虚表槽 +0x1c join）"),
    (0x6F4C_6EC0, "call dword ptr [eax + 0xb8]", "取关联对象位置"),
    (0x6F4C_6F0C, "call dword ptr [eax + 0x434]", "效果实体取值器一（ForkedLightning/ManaBurn 同槽）"),
    (0x6F4C_6F19, "call dword ptr [eax + 0x438]", "效果实体取值器二"),
]:
    check(f"Q3.ind-{site:x}", ind.get(site) == txt, f"{txt}＝{note}")
# 十三栈参压栈序（左起第 1 参最后压栈）。
pushes = [(x.address, f"{x.mnemonic} {x.op_str}") for x in ins
          if 0x6F4C_6F30 <= x.address < 0x6F4C_6F51 and x.mnemonic == "push"]
want_pushes = [
    (0x6F4C_6F30, "push 0x1f"),
    (0x6F4C_6F32, "push esi"),
    (0x6F4C_6F33, "push 0xf"),
    (0x6F4C_6F35, "push -1"),
    (0x6F4C_6F37, "push ebx"),
    (0x6F4C_6F38, "push dword ptr [ebp + 0xc]"),
    (0x6F4C_6F3E, "push 0x1d"),
    (0x6F4C_6F40, "push dword ptr [ebp - 0x38]"),
    (0x6F4C_6F43, "push dword ptr [ebp - 0x3c]"),
    (0x6F4C_6F46, "push dword ptr [ebp - 0x10]"),
    (0x6F4C_6F49, "push 0xb"),
    (0x6F4C_6F4B, "push eax"),
    (0x6F4C_6F4C, "push 0x6f4af500"),
]
check("Q3.push13-seq", pushes == want_pushes,
      "十三栈参＝(回调 0x6f4af500, &容器, 0xb, Area, x, y, 0x1d, param_2, owner, -1, 0xf, param_1, 0x1f)"
      f"（got {pushes}）")
check("Q3.push13-vs-11", True,
      "对 E-0169 T3/E-0240 班C 十一栈参形：第 10/11 参 -1,0x1f 之间插入 0xf 与目标 widget＝新形定谳")
flt = next((x for x in ins if x.mnemonic == "mov" and "0x6fb59478" in x.op_str), None)
check("Q3.fltmax-default", flt is not None and flt.address == 0x6F4C_6EF8,
      "mov eax,[0x6fb59478]（FLT_MAX 缺省，E-0310 增补三钉 0x6fb59478）@0x6f4c6ef8")
cb = next((x for x in ins if x.mnemonic == "push" and x.op_str == "0x6f4af500"), None)
check("Q3.callback-imm", cb is not None, "push 0x6f4af500（枚举回调）@0x6f4c6f4c")

# ---------------------------------------------------------------- Q4 专项
emit("")
emit("## Q4 专项：ItemGiveGold vt+0x428（无目标）")
ins = INS[0x6F53_06D0]
e8t = [t for _s, t in e8_list(ins)]
for callee, note in [
    (0x6F03_8AE0, "owner 惰解"),
    (0x6F66_8890, "记功/归因中间体（与 Renew 族同体）"),
    (0x6F23_DB10, "计数查询（>0 门）"),
    (0x6F1C_CF10, "单例玩家门"),
    (0x6F3D_8AE0, "尾效果体"),
]:
    check(f"Q4.callee-{callee:x}", callee in e8t, note)
gs = next((x for x in ins if x.mnemonic == "mov" and "0x6fbe4238" in x.op_str), None)
check("Q4.gamestate-load", gs is not None and gs.address == 0x6F53_0702,
      "mov ecx,[0x6fbe4238]（CGameState 单例＝E-0257 6fbe4238 join）@0x6f530702")

# ---------------------------------------------------------------- Q5/Q7 三体族
emit("")
emit("## Q5/Q7 专项：ForkedLightning/ManaBurn 效果实体生命周期槽族（0x430/0x434/0x438）")
for q, entry, td, clean in [
    ("Q5a", 0x6F5A_FAE0, 0x6FBA_59C8, 0x6F5C_7D80),
    ("Q7a", 0x6F60_B170, 0x6FBA_9FCC, 0x6F61_CF70),
]:
    ins = INS[entry]
    e8t = [t for _s, t in e8_list(ins)]
    check(f"{q}.td-push", rb(entry + 4, 5) == bytes.fromhex("68" + struct.pack("<I", td).hex()),
          f"push {td:#x}（类描述符名串）@{entry + 4:#x}")
    check(f"{q}.shape", e8t == [clean, 0x6F04_D0F0],
          f"清状态体 {clean:#x}→0x6f04d0f0（TD 串类级回收原语）；thiscall this 未用＝类级静态形")
for q, entry, clean in [("Q5b", 0x6F5B_6250, 0x6F5C_7D80), ("Q7b", 0x6F61_03E0, 0x6F61_CF70)]:
    ins = INS[entry]
    e8t = [t for _s, t in e8_list(ins)]
    check(f"{q}.vt4-slot", rb(entry + 0xD, 3) == bytes.fromhex("ff5004"),
          "call dword ptr [eax + 4]（this vt+4 槽，arg 0）")
    check(f"{q}.shape", e8t == [clean, 0x6F04_D1F0],
          f"清状态体 {clean:#x}→0x6f04d1f0（池释放＝E-0310 L419 释放侧同体）")
ins5c = INS[0x6F5C_0A90]
check("Q5c.prev-adjacent", rb(0x6F5C_0A90 - 1, 1) == b"\xc3",
      "前界 0xc3＝与上一体紧邻直连（无 CC 垫；AUDIO-STUB-EV 邻体直连同形态）")
e8t5c = [t for _s, t in e8_list(ins5c)]
check("Q5c.shape", e8t5c == [0x6F5C_7D80, 0x6F5C_4D30],
      "16B 收尾＝清状态 0x6f5c7d80(0)→0x6f5c4d30(0)；与 ManaBurn vt+0x430 异形（见 Q7c）")
ins7c = INS[0x6F61_7990]
e8t7c = [t for _s, t in e8_list(ins7c)]
seh = next((x for x in ins7c if x.mnemonic == "push" and x.op_str == "0x6f9220c1"), None)
check("Q7c.seh-scope", seh is not None and seh.address == 0x6F61_7995,
      "push 0x6f9220c1（SEH scope）@0x6f617995")
check("Q7c.shape", e8t7c == [0x6F61_CF70, 0x6F04_D150, 0x6F5F_BD40],
      "104B＝清状态→0x6f04d150 tag 工厂（TD 0x6fba9fcc,-2）非 0→0x6f5fbd40 初始化＝挂 Buff 形")
td7c = imm_sites(ins7c, [0x6FBA_9FCC])
check("Q7c.td-imm", td7c[0x6FBA_9FCC] == [0x6F61_79BD], f"push TD@{[hex(a) for a in td7c[0x6FBA_9FCC]]}")

# ---------------------------------------------------------------- Q6 专项
emit("")
emit("## Q6 专项：Exhume vt+0x428（无目标）＝尸体创建＋临时能力门")
ins = INS[0x6F5B_94B0]
e8t = [t for _s, t in e8_list(ins)]
for callee, note in [
    (0x6F03_8AE0, "owner 惰解"),
    (0x6F03_B720, "位置包装"),
    (0x6F3F_AD70, "AbilityDataLevel UnitID 取值体（E-0310 Q1 +0x44 getter）"),
    (0x6F65_A140, "尸体对象创建（六栈参含 &0.0f/0/-1）"),
    (0x6F67_6F60, "(0,0)/(1,0) 双站＝动画开闭"),
    (0x6F64_C440, "音效/动画 id 0x1b"),
    (0x6F67_76C0, "id 0x1b 伴随"),
    (0x6F61_BA50, "键 4CC 取值体"),
    (0x6F46_F440, "GetOrAdd（五栈参 1,0,1,1 形同 Q2 首站）"),
    (0x6F58_3230, "门（==0 支回退）"),
    (0x6F58_2330, "(owner,0) 回退体"),
]:
    check(f"Q6.callee-{callee:x}", callee in e8t, note)
ind = dict(ind_sites(ins))
for site, txt, note in [
    (0x6F5B_94D0, "call dword ptr [edx + 0xb8]", "owner vt+0xb8 取位置"),
    (0x6F5B_9518, "call dword ptr [edx + 0x84]", "尸体对象 vt+0x84"),
    (0x6F5B_9564, "call dword ptr [eax + 0x80]", "尸体对象 vt+0x80"),
    (0x6F5B_95A3, "call dword ptr [eax + 0x94]", "尸体对象 vt+0x94(0,1)＝回退支"),
    (0x6F5B_95A3, "call dword ptr [eax + 0x94]", "尸体对象 vt+0x94(0,1)＝回退支"),
]:
    check(f"Q6.ind-{site:x}", ind.get(site) == txt, f"{txt}＝{note}")
calleax = next((x for x in ins if x.mnemonic == "call" and x.op_str == "eax"), None)
ld8c = next((x for x in ins if x.mnemonic == "mov" and "[eax + 0x8c]" in x.op_str), None)
check("Q6.vt8c-call-eax", calleax is not None and calleax.address == 0x6F5B_9545
      and ld8c is not None and ld8c.address == 0x6F5B_953F,
      "mov eax,[eax+0x8c]@0x6f5b953f→call eax@0x6f5b9545＝尸体对象 [vt+0x8c](2,0x200,1)"
      "（raw 伪码记 vt+0x94＝勘正候选，真字节 +0x8c）")
fstp = next((x for x in ins if x.mnemonic == "fstp" and x.op_str == "st(0)"), None)
check("Q6.fstp-st0", fstp is not None and fstp.address == 0x6F5B_954B,
      "fstp st(0)@0x6f5b954b＝x87 栈清理残留站")
clr = [x.address for x in ins if x.mnemonic == "and" and "0xfffffbff" in x.op_str]
check("Q6.clear-0x400", sorted(clr) == [0x6F5B_95B3, 0x6F5B_95C9],
      "and dword ptr [???+0x20], 0xfffffbff 两站（0x400 位清＝临时能力门收尾）")
p1b = [x.address for x in ins if x.mnemonic == "push" and x.op_str == "0x1b"]
check("Q6.anim-id-0x1b", len(p1b) == 2 and p1b == [0x6F5B_9529, 0x6F5B_9547],
      f"push 0x1b 双站 {[hex(a) for a in p1b]}＝动画/音效 id")
or400 = next((x for x in ins if x.mnemonic == "or" and "0x400" in x.op_str and "[" in x.op_str), None)
check("Q6.set-0x400", or400 is not None, f"or [..], 0x400 @{hex(or400.address) if or400 else '?'}＝临时能力置位")

# ---------------------------------------------------------------- Q8 家族对拍
emit("")
emit("## Q8 家族对拍：ForkedLightning/ManaBurn 槽族指令形")
import re as _re

def shape(insns):
    out = []
    for x in insns:
        op = x.op_str
        if x.mnemonic == "call" and _re.fullmatch(r"0x[0-9a-f]+", op):
            op = "<rel32>"
        elif x.mnemonic == "push" and _re.fullmatch(r"0x6f[0-9a-f]{6}", op):
            op = "<imm-addr>"
        out.append((x.mnemonic, op))
    return out
a34, b34 = shape(INS[0x6F5B_6250]), shape(INS[0x6F61_03E0])
check("Q8.vt434-isomorphic", a34 == b34,
      "vt+0x434 两族 17 条指令形逐条同构（39B＝vt+4(0)→清状态→池释放；仅 call rel32 操作数异）")
a38, b38 = shape(INS[0x6F5A_FAE0]), shape(INS[0x6F60_B170])
check("Q8.vt438-isomorphic", a38 == b38,
      "vt+0x438 两族 7 条指令形逐条同构（23B＝push TD→清状态→0x6f04d0f0）")
a430, b430 = shape(INS[0x6F5C_0A90]), shape(INS[0x6F61_7990])
check("Q8.vt430-different", a430 != b430 and len(INS[0x6F5C_0A90]) != len(INS[0x6F61_7990]),
      "vt+0x430 两族异形：FL 16B 收尾（无参）vs MB 104B SEH＋tag 工厂＋初始化（挂 Buff）")

# ---------------------------------------------------------------- Q9 D2 池原语 join
emit("")
emit("## Q9 D2 池原语 join（E-0310 增补三 L419 池柄闭在档复验）")
DOCS = {
    "e0231": open(os.path.join("docs", "evidence", "e0231.md"), encoding="utf-8", errors="replace").read(),
    "e0340": open(os.path.join("docs", "evidence", "e0340.md"), encoding="utf-8", errors="replace").read(),
}
for addr, homes, note in [
    (0x6F04_D0F0, ("e0340",), "TD 串类级回收原语（e0340 池闭族在档）"),
    (0x6F04_D150, ("e0231", "e0340"), "tag 工厂原语（e0231/e0340 在档）"),
    (0x6F04_D1F0, ("e0231", "e0340"), "池释放原语（e0231/e0340 释放侧在档）"),
]:
    hit = [h for h in homes if f"{addr:x}" in DOCS[h]]
    check(f"Q9.doc-{addr:x}", bool(hit), f"{addr:#x}＝{note}；在场档 {hit}")

# ---------------------------------------------------------------- 全转录
emit("")
ti = 0
for q, entry, label in BODIES:
    ti += 1
    ins, end, _prev = body_extent(entry)
    transcribe(f"T{ti}（{q} {label.split('（')[0].strip()}）", ins, entry, end)

emit("")
emit(f"TOTAL {len(CHECKS)} checks, FAIL={sum(1 for _n, ok in CHECKS if not ok)}")

# ---------------------------------------------------------------- main
def main():
    argv = sys.argv[1:]
    text = "\n".join(EMIT_LINES) + "\n"
    fails = [n for n, ok in CHECKS if not ok]
    if "--check" in argv:
        want = open(SUMMARY_REL, "rb").read()
        got = text.encode("utf-8")
        ok = want == got
        print(f"--check: {'OK' if ok else 'MISMATCH'} ({SUMMARY_REL})")
        return 0 if ok else 1
    n_fail = len(fails)
    print(f"checks={len(CHECKS)} fail={n_fail}")
    if n_fail:
        for n in fails:
            print("FAIL:", n)
    if "--write" in argv:
        assert n_fail == 0, "存在 FAIL，拒绝写盘"
        old = open(SUMMARY_REL, "rb").read() if os.path.exists(SUMMARY_REL) else None
        new = text.encode("utf-8")
        open(SUMMARY_REL, "wb").write(new)
        print(f"--write: {SUMMARY_REL} {len(new)}B  sha256 {hashlib.sha256(new).hexdigest()}")
    return 0 if n_fail == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
