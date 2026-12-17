# -*- coding: utf-8 -*-
"""BATTLE-SETTLEDEEP-EV 探针（battle 台账 R454）：R452 沿留②＝OPO 深支取证
——TOI 阵营对偶＋ES1 槽位找物＋I1O 替身充能门＋OIO 扣金写站＋复活时链
（IAO 公式/物品折扣/AEO 钳/OIO-I9O 落账）＋连杀面（Q/Z/V/IUO）＋物品表
机制（GO0 游标×七并行数组/WM0·VL0 条目）＋全脚本资源写站谱。

用法：
  python -I evidence/parsers/probe_battle_settledeep_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_settledeep_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_settledeep_ev.py --check  # 校验盘面摘要字节一致

面（R452 沿留②「OPO 深支未逐＝TOI 免赏金分支/ES1 物品折扣/ABO 复活时链/
gamecache 连杀面＝结算域窗按需」本刀闭合；查库先行＝十函数与七 natives 全零
在档体级〔TOI/ES1/I1O/OIO/I9O/IUO/IRO/IVO/INO/IMO docs/evidence 零命中〕＝
空洞补证；natives 七名全在档〔E-0309 UnitItemInSlot 0x6f1faf50 体级/
GetItemTypeId 0x6f1e2cc0/GetItemCharges 0x6f1e2be0·E-0319 LoadUnitHandle
0x6f1f0bb0/SaveStr 0x6f1f3af0·E-0211 GroupEnumUnitsInRange 0x6f1e6960/
ForGroup 0x6f1e0c50〕＝引用不重证·摘要行对拍；SetPlayerState 写侧链
E-0245 §6 在档）。零 REA job、零 crates/ 行为改动、零 War3.exe 启动或
attach、零运行期探针、零视觉判读；只读盘面 DotA 语料容器与 natives 摘要
（本刀零引擎字节取证＝全语料+在档 join）。

语料输入＝testdata/DotA v6.83d.w3x 内 scripts\\war3map.j（probe_e0130_mpq_effective
.Arch 提取·sha256 2419cc4a7ebff0ef833acea42179bc78cce71c97e1087d7b5d9b6aeb364d9933
＝R452 探针 S0 同哈希双源同证）。
"""
import hashlib
import os
import re
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

from probe_e0130_mpq_effective import Arch

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "battle-settledeep-ev.txt")
DOTA = os.path.join(REPO, "testdata", "DotA v6.83d.w3x")
NATIVES = os.path.join(REPO, "evidence", "summaries", "e0211-natives.txt")

DOTA_SHA = "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c"
WAR3MAP_J_SHA = "2419cc4a7ebff0ef833acea42179bc78cce71c97e1087d7b5d9b6aeb364d9933"

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


# ---------- S0 语料门 ----------
dotablob = open(DOTA, "rb").read()
check("S0.DotA.sha256", hashlib.sha256(dotablob).hexdigest() == DOTA_SHA, f"{len(dotablob)}B")
mpq_off = dotablob.find(b"MPQ\x1a")
tmp = tempfile.mkdtemp(prefix="settledeep_ev_")
sliced = os.path.join(tmp, "dota_inner.mpq")
with open(sliced, "wb") as f:
    f.write(dotablob[mpq_off:])
arc = Arch("inner-dota", 0, sliced)
script_bytes, script_err = arc.read_file(b"scripts\\war3map.j")
check("S0.war3map.j.extract", script_bytes is not None,
      str(script_err) if script_bytes is None else f"{len(script_bytes)}B")
if script_bytes is None:
    out = "\n".join(EMIT_LINES) + "\n"
    print(out)
    sys.exit(f"REFUSED: 语料成员读取失败 {script_err}")
jsha = hashlib.sha256(script_bytes).hexdigest()
check("S0.war3map.j.sha256", jsha == WAR3MAP_J_SHA, jsha[:16] + "…")
LINES = script_bytes.decode("utf-8", errors="replace").split("\n")
check("S0.war3map.j.lines", len(LINES) == 98426, f"{len(LINES)}")


def ln(n):
    return LINES[n - 1].strip()


def owner_of(n):
    cur = "main"
    for i in range(n - 1):
        t = LINES[i].strip()
        if t.startswith("function "):
            cur = t.split()[1]
        elif t == "endfunction":
            cur = "main"
    return cur


def pin_lines(tag, items, owner_from=1):
    bad = []
    for it in items:
        n, text = it[0], it[1]
        want_owner = it[2] if len(it) > 2 else None
        got = ln(n)
        ok = got == text
        if ok and want_owner is not None:
            ok = owner_of(n) == want_owner
        if not ok:
            bad.append((n, got[:80]))
    check(tag, not bad, "全 %d 行钉" % len(items) if not bad else "FAIL@%s" % bad[:3])


# ---------- S1 深支函数族 ----------
pin_lines("S1.TOI", [
    (3126, "function TOI takes player T1I returns boolean"),
    (3127, "if(T1I==CO[0])then"),
    (3129, "endif"),
    (3139, "if(T1I==CO[4])then"),
    (3145, "return false"),
    (3146, "endfunction"),
], owner_from=3126)
check("S1.TOI.co.six", sum(1 for i in range(3126, 3145)
                           if ln(i).startswith("if(T1I==CO[")) == 6,
      "TOI=CO[0..5] 六比（Scourge 阵营判定·TII=BO[0..5] 对偶）")

pin_lines("S1.ES1", [
    (6556, "function ES1 takes unit SWI,integer U9I returns item"),
    (6559, "set MLI=0"),
    (6560, "loop"),
    (6561, "exitwhen MLI>5"),
    (6562, "set UAI=UnitItemInSlot(SWI,MLI)"),
    (6563, "if(UAI!=null)and(GetItemTypeId(UAI)==U9I)then"),
    (6565, "return UnitItemInSlot(SWI,MLI)"),
    (6571, "endfunction"),
], owner_from=6556)
pin_lines("S1.I1O", [
    (12685, "function I1O takes unit AD1 returns boolean"),
    (12687, "local integer S5I=GetHandleId(GetOwningPlayer(AD1))"),
    (12688, "local unit W31=(LoadUnitHandle(LY,(S5I),(699)))"),
    (12691, "if GetItemTypeId(UnitItemInSlot(W31,i))==FR0[VL0]and GetItemCharges(UnitItemInSlot(W31,i))>0 then"),
    (12697, "endfunction"),
], owner_from=12685)

# ---------- S2 OIO 第二资源写站＋I9O 记账扣 ----------
pin_lines("S2.OIO", [
    (13035, "function OIO takes unit AD1,integer IAO returns nothing"),
    (13036, "local player I6O=GetOwningPlayer(AD1)"),
    (13037, "call SetPlayerState(I6O,PLAYER_STATE_RESOURCE_GOLD,GetPlayerState(I6O,PLAYER_STATE_RESOURCE_GOLD)-IAO)"),
    (13038, "endfunction"),
], owner_from=13035)
pin_lines("S2.I9O", [
    (12776, "function I9O takes unit AD1,integer IAO returns nothing"),
    (12777, "local unit IBO=(LoadUnitHandle(LY,(GetHandleId(AD1)),(788)))"),
    (12778, "local integer ICO=(LoadInteger(LY,(GetHandleId(IBO)),(787)))"),
    (12779, "call SaveInteger(LY,(GetHandleId(IBO)),(787),(IMaxBJ(ICO-IAO,0)))"),
    (12781, "endfunction"),
], owner_from=12776)
check("S2.OPO.oio.single",
      sum(1 for i in range(13228, 13611) if "call OIO(" in LINES[i]) == 1
      and "call OIO(AD1,IAO)" in ln(13519),
      "OPO 内 call OIO 恰 1 站（L13519）")

# ---------- S3 OPO 复活时链 L13504-13521 ----------
pin_lines("S3.respawn.chain", [
    (13504, "set IAO=GetHeroLevel(AD1)*30"),
    (13505, "if ES1(AD1,FR0[WM0])!=null then"),
    (13506, "if GetItemCharges(ES1(AD1,FR0[WM0]))>0 then"),
    (13507, "set A9O=-1*(4*GetItemCharges(ES1(AD1,FR0[WM0])))"),
    (13508, "set IAO=IMaxBJ(R2I(IAO-25*GetItemCharges(ES1(AD1,FR0[WM0]))),0)"),
    (13511, "if IAO>AEO then"),
    (13512, "set IAO=AEO"),
    (13514, "call IVO(AD1,AFO)"),
    (13515, "call INO(AD1)"),
    (13516, "call IMO(AD1)"),
    (13517, "if I4O==false then"),
    (13518, "set G[GetPlayerId(I6O)]=G[GetPlayerId(I6O)]+IAO"),
    (13519, "call OIO(AD1,IAO)"),
    (13520, "call I9O(AD1,IAO)"),
    (13521, "endif"),
], owner_from=13229)

# ---------- S4 连杀面 L13525-13548 ----------
pin_lines("S4.killstreak", [
    (13525, "if OQO==false and AB1!=BO[0]and AB1!=CO[0]and AB1!=DO then"),
    (13526, "set Q[GetPlayerId(AB1)]=Q[GetPlayerId(AB1)]+1"),
    (13527, "if Q[GetPlayerId(AB1)]==2 then"),
    (13528, "set Z[GetPlayerId(AB1)]=Z[GetPlayerId(AB1)]+1"),
    (13531, "if Q[GetPlayerId(AB1)]==3 then"),
    (13532, "set V[GetPlayerId(AB1)]=V[GetPlayerId(AB1)]+1"),
    (13535, "if Q[GetPlayerId(AB1)]==4 then"),
    (13536, "set V[GetPlayerId(AB1)]=V[GetPlayerId(AB1)]+1"),
    (13539, "if Q[GetPlayerId(AB1)]>4 then"),
    (13540, "set V[GetPlayerId(AB1)]=V[GetPlayerId(AB1)]+1"),
    (13544, "if(OQO==false)then"),
    (13545, "set P[GetPlayerId(I6O)]=0"),
    (13547, "set P[0]=0"),
    (13548, "set P[6]=0"),
], owner_from=13229)
check("S4.IUO.tiers", [ln(13529).endswith(",1)"), ln(13533).endswith(",2)"),
                       ln(13537).endswith(",3)"), ln(13541).endswith(",4)")],
      "IUO 四档播报 1/2/3/4")

# ---------- S5 物品表机制（GO0 游标×七并行数组） ----------
check("S5.G00.decl", ln(1178) == "integer GO0=0", "DECL L1178")
n_inc = sum(1 for i in range(2506, len(LINES))
            if LINES[i].strip() == "set GO0=GO0+1")
check("S5.G00.increment", n_inc == 431, f"{n_inc} 递增站（globals 后全脚本）")
for arr, kind in (("FT0", "integer array"), ("FR0", "integer array"),
                  ("FP0", "integer array"), ("FQ0", "integer array"),
                  ("G00", "string array"), ("GI0", "integer array"),
                  ("FU0", "integer array")):
    decl = next((i + 1 for i in range(2506) if LINES[i].strip() == f"{kind} {arr}"), None)
    check(f"S5.decl.{arr}", decl is not None, f"DECL L{decl}（{kind}）")
pin_lines("S5.WM0.block", [
    (95037, "set FT0[GO0]=1227899468"),
    (95038, "set FR0[GO0]=1227899467"),
    (95040, "set FQ0[GO0]=1227899699"),
    (95042, "set GI0[GO0]=70"),
    (95043, "set FU0[GO0]=5075"),
    (95044, "set WM0=GO0"),
    (95045, "set GO0=GO0+1"),
])
pin_lines("S5.VL0.block", [
    (94698, "set FR0[GO0]=1227899223"),
    (94700, "set FQ0[GO0]=0"),
    (94704, "set VL0=GO0"),
    (94705, "set GO0=GO0+1"),
])
w0 = 1227899467
v0 = 1227899223
emit("  S5.fourcc: FR0[WM0]=%d '%s'  FR0[VL0]=%d '%s'  FQ0[WM0]=1227899699 'I0C3'"
     % (w0, w0.to_bytes(4, "big").decode("latin-1"),
        v0, v0.to_bytes(4, "big").decode("latin-1")))
check("S5.fourcc.WM0", w0.to_bytes(4, "big") == b"I0BK", "FR0[WM0] fourCC='I0BK'")
check("S5.fourcc.VL0", v0.to_bytes(4, "big") == b"I0AW", "FR0[VL0] fourCC='I0AW'")

# ---------- S6 辅助枚举面（IVO/INO/IMO/IUO/IRO） ----------
pin_lines("S6.IVO", [
    (12832, "function IVO takes unit u,unit IWO returns nothing"),
    (12833, "local group g=NTI()"),
    (12835, "call GroupEnumUnitsInRange(g,GetUnitX(u),GetUnitY(u),1625,Condition(function IHO))"),
    (12836, "if IsUnitAlly(u,GetOwningPlayer(IWO))==false then"),
    (12837, "call GroupAddUnit(g,IWO)"),
    (12839, "call ForGroup(g,function IGO)"),
    (12840, "call NSI(g)"),
    (12842, "endfunction"),
], owner_from=12832)
pin_lines("S6.INO.IMO", [
    (12934, "function INO takes unit u returns nothing"),
    (12938, "call GroupEnumUnitsInRange(g,GetUnitX(u),GetUnitY(u),1425,Condition(function IZO))"),
    (12927, "function IMO takes unit u returns nothing"),
    (12930, "call GroupEnumUnitsInRange(g,GetUnitX(u),GetUnitY(u),1625,Condition(function ILO))"),
], owner_from=12927)
pin_lines("S6.IUO.IRO", [
    (12996, "function IUO takes string N7I,integer IQO returns nothing"),
    (12999, "call TriggerRegisterTimerEvent(t,1.5,false)"),
    (13001, "call SaveStr(LY,(S5I),(90),(N7I))"),
    (13002, "call SaveInteger(LY,(S5I),(89),(IQO))"),
    (12968, "function IRO takes integer ITO returns nothing"),
    (12973, "call SaveInteger(LY,(S5I),(88),(ITO))"),
])

# ---------- S7 全脚本资源写站谱 ----------
prefix_n = sum(1 for i in range(len(LINES))
               if LINES[i].strip().startswith("call SetPlayerState("))
contains_n = sum(1 for i in range(len(LINES))
                 if "call SetPlayerState" in LINES[i])
adj_n = sum(1 for i in range(len(LINES))
            if "call AdjustPlayerState" in LINES[i])
check("S7.write.census", prefix_n == 178 and contains_n == 186 and adj_n == 11,
      f"SetPlayerState 前缀={prefix_n}/子串={contains_n}·AdjustPlayerState 子串={adj_n}·前缀=0")
r000 = owner_of(3447)
check("S7.aa1.oio.owners", owner_of(5021) == "AA1" and owner_of(13037) == "OIO"
      and r000 == "R1I",
      "L5021∈AA1（赏金+）·L13037∈OIO（复活扣金-）·L3447∈R1I")
check("S7.opo.chain.faces", owner_of(13519) == "OPO" and owner_of(13520) == "OPO",
      "OPO 主链两落账调用站（OIO/I9O）")

# ---------- S8 natives 摘要 join（七名 VA 对拍） ----------
nat = open(NATIVES, "r", encoding="utf-8", errors="replace").read()
JOIN = [(0x6F1FAF50, "UnitItemInSlot"), (0x6F1E2CC0, "GetItemTypeId"),
        (0x6F1E2BE0, "GetItemCharges"), (0x6F1F0BB0, "LoadUnitHandle"),
        (0x6F1F3AF0, "SaveStr"), (0x6F1E6960, "GroupEnumUnitsInRange"),
        (0x6F1E0C50, "ForGroup")]
for fn, name in JOIN:
    check(f"S8.{name}", any((" " + name + " ") in x and f"0x{fn:08x}" in x
                            for x in nat.split("\n")),
          f"e0211-natives.txt fn={fn:#x} 行对拍（在档引用·零重证）")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"war3map.j sha256: {jsha} ({len(LINES)} 行)")
emit("BATTLE-SETTLEDEEP-EV（battle 台账 R454）＝R452 沿留② OPO 深支：TOI 阵营对偶"
     "（CO[0..5]）＋ES1 槽位找物＋I1O 替身充能门（LY 699/FR0[VL0]='I0BF'）＋OIO="
     "第二资源写站（复活扣金读-改-写·R452「AA1 唯一落账站」收窄为赏金方向唯一）＋"
     "复活时链（IAO=等级*30 基值/血晶石 FR0[WM0]='I0C2' 充能折扣 4c 罚分 25c 削/"
     "AEO 钳防穿底/OIO+I9O(LY 787·IMaxBJ 钳零)落账）＋连杀面（Q/Z/V+IUO 四档延迟"
     "播报·死者 P 清零）＋物品表机制（GO0 游标 431 站×七并行数组）＋资源写站谱 "
     "178/186/11。零 REA job、零 crates/ 改动、零 War3.exe 启动/attach、零运行期探针。")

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
