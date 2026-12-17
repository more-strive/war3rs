# -*- coding: utf-8 -*-
"""BATTLE-SETTLEVAL-EV 探针（battle 台账 R451）：R449 沿留①＝击杀结算脚本值面
——UP1 计分数组 C[]＋OPO 赏金资源链（O0O/UT1→AA1→SetPlayerState）＋脚本变量
读出面（VM 数组族读原语＋玩家状态读写原语对）体级/走查定谳。

用法：
  python -I evidence/parsers/probe_battle_settleval_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_settleval_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_settleval_ev.py --check  # 校验盘面摘要字节一致

面（R449 沿留①「UP1 计分数组 C[]/OPO 赏金资源链（O0O/UT1 玩家资源写方）＝需脚本
变量读出面与深 handler 走查」；查库先行＝引擎五体与 VM 数组族全在档〔E-0245 §6/
E-0253 §4/E-0255 §2+增补/e0279 增补㉘/E-0211 §224+增补O/Z-3〕引用不重证；本刀补
＝语料值面机械钉值〔DotA v6.83d war3map.j 逐行〕＋引擎锚零桥字节复钉〔capstone
PE 直读〕＋native 注册表 join；零 REA job、零 crates/ 行为改动、零 War3.exe 启动
或 attach、零运行期探针、零视觉判读；只读盘面 Game.dll 与 DotA 语料容器）：
  S0 语料门：Game.dll sha＋DotA v6.83d.w3x sha＋scripts\\war3map.j 成员提取 sha
     （Arch 读出与窗内抽出份同哈希 2419cc4a…＝双源同字节）＋98426 行。
  S1 全局声明钉值（globals 块）：`integer array A`(L4)/`integer array B`(L5)/
     `integer array C`(L6)/`unit array K1`(L91)/`player array BO`(L104)/
     `player array CO`(L105)/`player DO=null`(L106)/`integer array EK0`(L1129)/
     `integer array EL0`(L1130)/`player array EP0`(L1136) 十行逐字。
  S2 UP1 计分处理器全形态 [L12560,L12640]：UR1 空体〔L12560-12561＝UP1 尾调
     是空操作〕＋sig L12562＋id=GetUnitTypeId(GetTriggerUnit()) L12563＋DO 门
     L12564＋**C[] 计分臂 L12565 逐字**＋12 个 elseif id 分支〔fourCC 解码表
     ugho/unec/esen/edry/u001/u002/e00V/e00W/ebal/e026/umtw/u00R〕＋UP1 内
     set C[=1/set B[=12/set A[=12〔恰与 12 分支一一对应〕＋**全脚本写站谱＝
     set C[ 恰 1 站、set B[ 恰 12 站、set A[ 恰 12 站且全部落在 UP1 区间**＝
     UP1 是 A/B/C 三计分数组的唯一写方＋L12639 call UR1()＋L12640 endfunction。
  S3 OPO 结算主 handler 全形态 [L13229,L13611] 383 行：sig＋读入四行 L13231-
     13234〔AD1=GetDyingUnit/UX1=GetKillingUnit/AB1=GetOwningPlayer(UX1)/
     I6O=GetOwningPlayer(AD1)〕＋**读金 L13259 GetPlayerState(I6O,
     PLAYER_STATE_RESOURCE_GOLD)**＋EL0 差值 L13260 AEO=ADO-EL0[GetPlayerId(
     I6O)]＋连杀表八档 L13389-13415〔x=P[pid(I6O)]>2∧OQO==false→AC1={60,120,
     180,240,300,360,420,480}〕＋公式 L13459-13460〔AC1+=100+GetHeroLevel(AD1)
     *9+100〕＋分摊分派 L13464-13476〔AB1==BO[0]/CO[0]∧ACO==0→call O0O(AB1,
     AC1)×2；ACO>1→call UT1(AD1,UX1,AC1)〕＋直发四行 L13493-13496〔EL0[pid(
     AB1)]+=AC1/EK0[pid(AB1)]+=AC1/call AA1(AB1,AC1,AD1)/Y[pid(AB1)]+=AC1〕＋
     gamecache 击杀矩阵 L13522-13523〔SaveInteger/LoadInteger LY (400+pid)/(450
     +pid) 与 (400+pid)/(500+pid)〕＋L13581 call TriggerExecute(CH)。
  S4 O0O 阵营分摊写方 [L13005,L13034] 30 行：sig takes player AB1,integer AC1
     ＋TII(AB1) 阵营门〔L13008/L13013〕＋分母 VW1=T8I(OO)/T8I(AO)〔L13009/
     L13011＝阵营 force 活跃玩家计数〕＋loop TGI 1..5〔exitwhen TGI>5〕＋
     T3I(BO[TGI]) 活跃门〔playing∧user〕＋EL0/EK0 += AC1/VW1＋call AA1(BO[
     TGI],AC1/VW1,K1[pid(BO[TGI])])〔else CO[TGI] 侧同构〕。
  S5 UT1 助攻分摊写方 [L12538,L12559] 22 行：sig takes unit AD1,unit UX1,real
     ROI＋L12541 call US1(AD1,UX1)〔填 EP0[1..5]〕＋EP0 非空计数环 L12542-
     12548〔NPI〕＋分发环 L12550-12558〔EL0/EK0 += R2I(ROI/NPI)＋call AA1(
     EP0[i],R2I(ROI/NPI),K1[pid(EP0[i])])〕。
  S6 AA1 玩家资源写方终端 [L5018,L5039] 22 行：sig takes player AB1,integer
     AC1,unit AD1＋L5019 CreateTextTag＋**L5021 call SetPlayerState(AB1,
     PLAYER_STATE_RESOURCE_GOLD,GetPlayerState(AB1,PLAYER_STATE_RESOURCE_GOLD)
     +AC1)＝引擎 native 读-改-写〔全链唯一资源落账站〕**＋texttag 族 L5022-
     5038〔SetTextTagText "+I2S(AC1)" 0.025/PosUnit/Color 255,220,0,255/
     Velocity 0,0.03/GetLocalPlayer 本地门 L5026-5032〔GoldCredit.mdl〕/
     GetUnitState(AD1,UNIT_STATE_LIFE)>0.5 门 L5033〔DestroyEffect(
     AddSpecialEffectTarget(s,AD1,"overhead"))〕/Fadepoint 2/Lifespan 3/
     Permanent false〕。
  S7 辅助函数族：US1 [L12509,L12537]〔EP0[1..5]=null 五清＋set EP0[x]=Player(
     O91) 助攻者填充〕＋UN1 [L12489,L12508]〔助攻计数〕＋O4O [L13067,L13069]
     〔null killer/同阵营联盟免赏金门〕＋TII [L3105,L3125]〔BO[0..5] 六比〕＋
     T3I [L3150,L3157]〔GetPlayerSlotState==PLAYER_SLOT_STATE_PLAYING∧
     GetPlayerController==MAP_CONTROL_USER〕＋T8I/T7I [L3174,L3183]〔ForForce
     活跃计数〕＋O3O [L13058,L13066]〔OPO 触发条件＝IsUnitType HERO∧type!=
     1311788365〕＋ULI [L4356,L4358]〔恒真条件〕＋UMI [L4359,L4366]〔16 玩家
     TriggerRegisterPlayerUnitEvent 环〕。
  S8 死亡触发器挂接：DG 五行 L93496-93500 逐字〔CreateTrigger＋BO[0]/CO[0]/DO
     三玩家 EVENT_PLAYER_UNIT_DEATH 注册（Condition ULI）＋TriggerAddAction(
     DG, function UP1)〕＋OPO 触发器五行 L93505-93509 逐字〔CreateTrigger＋
     UMI(t,EVENT_PLAYER_UNIT_DEATH)＋TriggerAddCondition(Condition O3O)＋
     TriggerAddAction(t, function OPO)＋set EG=t〕。
  E1 GetPlayerState 0x6f1e4080 体级（capstone）：体头 [0x6f1e4080,0x6f1e4091)
     null 门〔call 0x6f1d03d0 解析/test/jne/pop ebp/ret＝null→0〕＋值域门
     0x6f1e4091..0x6f1e409f〔cmp esi,0x19/jbe/…/xor eax,eax＝>0x19→0〕＋
     **子格寻址 0x6f1e409f lea ecx,[esi+4]/shl ecx,4/add ecx,eax〔=玩家记录
     +(state+4)*0x10，读侧与写侧 e0279 同构〕**→call 0x6f039860＋÷10 折算形
     0x6f1e40ad〔lea ecx,[esi-1]/mov edi,1/cmp/sbb/and 0xfffffff7/add 0xa〕。
  E2 SetPlayerState 0x6f1f6320 [0x6f1f6320,0x6f1f6373) 83B：解析门〔call
     0x6f1d03d0/test esi/je 0x6f1f6370 静默退〕＋值域门 cmp edx,0x19/ja 尾段＋
     {0xf,0x10} 门 lea ecx,[edx-0xf]/cmp 1/ja else 支 0x6f1f6364＋×10 序〔lea
     eax,[edx-0xf]/mov ecx,1/cmp/sbb/and 0xfffffff7/add 0xa/imul eax,[ebp+
     0x10]〕＋else 支 mov eax,[ebp+0x10] 原值直通＋双支同 call 0x6f1cbea0
     (push edx=state·push eax=值·ecx=esi=玩家)＋尾 pop esi/pop ebp/ret＋
     int3 垫 5B。
  E3 FUN_6f1cbea0 [0x6f1cbea0,0x6f1cbeeb) 75B ret 8：{1,2}×10 序〔lea eax,
     [ecx-1]/sbb edx,edx/and 0xfffffff7/add 0xa/imul edx,[ebp+0xc]〕＋钳
     0x989680=10^7〔cmp/jbe/sar 0x1f/not/and〕＋**子格寻址 0x6f1cbeda add ecx,
     4/shl ecx,4/push edx/add ecx,esi〔esi=CPlayerWar3〕/call 0x6f039900＝
     e0279 增补㉘ 字节钉复钉（state 槽=CPlayerWar3+(state+4)*0x10·state 1=
     GOLD→+0x50/state 2=LUMBER→+0x60）**。
  E4 读/写原语对：FUN_6f039860 [0x6f039860,0x6f03986f) 15B/5 条〔EDX=[ECX+0xc]
     /ECX=[ECX+8]/CALL 0x6f037350/EAX=[EAX+0x78]/ret＝子格 {+8 句柄,+0xc tag}
     解析→+0x78 值读〕＋FUN_6f039900 [0x6f039900,0x6f039923) 35B〔同构＋ECX=
     [EBP+8] 新值/push 0/EDX=[EAX+0x78] 旧值/[EAX+0x78]=ECX/push old/call
     0x6f10d5d0 旧值释放/ret 4＝e0255 增补 asm 复钉〕。
  E5 VM 数组族三体（脚本数组读出面）：FUN_6f7ed050 [0x6f7ed050,0x6f7ed06b)
     27B〔edx=idx/cmp edx,[ecx+8] 容量门/jb 界外 xor eax/ret 4；界内 mov eax,
     [ecx+0xc]/mov eax,[eax+edx*4]/ret 4＝容量界内取·越界→0＝e0211 增补O〕＋
     FUN_6f7ec6e0 [0x6f7ec6e0,0x6f7ec722) 66B〔元素型门 [edi+0x18] cmp 9/jl＋
     add eax,-5/sete dl＝==0xc 串门·[ebp+0x14] cmp 1/jge＝inst+0x48 边界旗标
     门·call 0x6f7f1470 生长（lea eax,[esi+1]=idx+1）·call 0x6f7ec6c0 写入
     （ecx=[edi+0x20] 存储对象）·ret 0x10〕＋FUN_6f7f1470 体头 12 条钉〔型门
     cmp [esi+0x18],9/jl·存储对象 [esi+0x20] 门·旧存储释放 0x6f1205ce(-2
     哨兵)·[edi+4]/[edi+8]/[edi+0xc] 三零·vt[0] 析构·0x6f120628 分配 0x14
     ×0x532〕。
  E6 解释器 0x11/0x12 臂锚站复钉（e0211 Z-3/C14 在档站址）：0x6f7f1e6d cmp
     edx,eax/0x6f7f1e6f setne cl/0x6f7f1e77 je 0x6f7f1ecf〔未变化→直落元素
     写站＝只写零通知〕＋0x6f7f1ecf push [ebx+0x48]/mov ecx,esi〔元素写原语
     站·inst+0x48 旗标〕＋0x6f7f1f63 jmp 0x6f7f1c3a〔臂尾回派发环头〕＋
     0x6f7f1d9d call 0x6f7ec660〔0x11 槽两相写站〕。
  E7 native 注册表 join（e0211-natives.txt 摘要行对拍＋site 三站字节复扫）：
     SetPlayerState site 0x6f1ecc2d〔68 push 名串 0x6f96b89c/ba sig 0x6f96b8b8
     /b9 fn 0x6f1f6320/e8 注册器 0x6f7e3710〕＋GetPlayerState site 0x6f1ecc41
    〔fn 0x6f1e4080〕＋GetPlayerId site 0x6f1ecad9〔fn 0x6f1e3d20〕＋fn 体头
     55 8b ec 8b 4d 08 序言钉＋摘要行三行机械解析对拍。

产品读面（消费契约引用，不进探针）：TickExecDomain::global(name)→VarCell
  {kind,value,initialized,array: Option<Vec<i32>>}（tick_exec/runtime.rs；
  globals=Instance+0x285c ScriptDataTable 同位跨泵持久域）＋stream_vm.rs
  0x0e/0x11 标量读写臂与 0x10/0x12 数组读写臂（E-0211 增补O 消费落码）＋
  tick_exec/native/players.rs SetPlayerState/GetPlayerState 双臂（×10 存储约定
  可逆对，E-0245 §6/E-0255 §2 消费）。UP1 计分 C[] 读出＝exec.global("C")→
  array[pid]；赏金落账读出＝player_state(slot,1)（×10 域）或 try_call(
  "GetPlayerState")（÷10 折算）。
"""
import hashlib
import os
import re
import struct
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off as _va2off_secs
from probe_e0130_mpq_effective import Arch

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "battle-settleval-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
DOTA = os.path.join(REPO, "testdata", "DotA v6.83d.w3x")

DOTA_SHA = "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c"
WAR3MAP_J_SHA = "2419cc4a7ebff0ef833acea42179bc78cce71c97e1087d7b5d9b6aeb364d9933"
WAR3MAP_J_LINES = 98426

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

# ---------- S0 语料门 ----------
data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def va2off(va):
    return _va2off_secs(secs, va)


def rb(va, n):
    o = va2off(va)
    return data[o:o + n]


def disasm_at(va, n):
    return [(x.address, x.mnemonic, x.op_str) for x in md.disasm(rb(va, n), va)]


dotablob = open(DOTA, "rb").read()
check("S0.DotA.sha256", hashlib.sha256(dotablob).hexdigest() == DOTA_SHA, f"{len(dotablob)}B")
mpq_off = dotablob.find(b"MPQ\x1a")
tmp = tempfile.mkdtemp(prefix="settleval_ev_")
sliced = os.path.join(tmp, "dota_inner.mpq")
with open(sliced, "wb") as f:
    f.write(dotablob[mpq_off:])
arc = Arch("inner-dota", 0, sliced)
script_bytes, script_err = arc.read_file(b"scripts\\war3map.j")
check("S0.war3map.j.extract", script_bytes is not None, str(script_err) if script_bytes is None else f"{len(script_bytes)}B")
if script_bytes is None:
    out = "\n".join(EMIT_LINES) + "\n"
    print(out)
    sys.exit(f"REFUSED: 语料成员读取失败 {script_err}")
jsha = hashlib.sha256(script_bytes).hexdigest()
check("S0.war3map.j.sha256", jsha == WAR3MAP_J_SHA, jsha[:16] + "…")
LINES = script_bytes.decode("utf-8", errors="replace").split("\n")
check("S0.war3map.j.lines", len(LINES) == WAR3MAP_J_LINES, f"{len(LINES)}")


def ln(n):
    """1-based 行取 strip 文本。"""
    return LINES[n - 1].strip()


def owner_of(n, upto=None):
    """行 n 的所属函数（function ... takes 起算）。"""
    start = 1 if upto is None else upto
    cur = "main"
    for i in range(start - 1, n):
        t = LINES[i].strip()
        if t.startswith("function "):
            cur = t.split()[1]
    return cur


def pin_lines(tag, items, owner_from=1):
    """items=[(行号, 期望文本[, 期望所属函数])]——逐行全等断言。"""
    bad = []
    for it in items:
        n, text = it[0], it[1]
        want_owner = it[2] if len(it) > 2 else None
        got = ln(n)
        ok = got == text
        if ok and want_owner is not None:
            ok = owner_of(n, owner_from) == want_owner
        if not ok:
            bad.append((n, got[:80]))
    check(tag, not bad, "全 %d 行钉" % len(items) if not bad else "FAIL@%s" % bad[:3])


# ---------- S1 全局声明 ----------
pin_lines("S1.globals.decl", [
    (4, "integer array A"),
    (5, "integer array B"),
    (6, "integer array C"),
    (91, "unit array K1"),
    (104, "player array BO"),
    (105, "player array CO"),
    (106, "player DO=null"),
    (1129, "integer array EK0"),
    (1130, "integer array EL0"),
    (1136, "player array EP0"),
])

# ---------- S2 UP1 计分处理器 ----------
pin_lines("S2.UP1.head", [
    (12560, "function UR1 takes nothing returns nothing"),
    (12561, "endfunction"),
    (12562, "function UP1 takes nothing returns nothing"),
    (12563, "local integer id=GetUnitTypeId(GetTriggerUnit())"),
    (12564, "if GetOwningPlayer(GetTriggerUnit())==DO then"),
    (12565, "set C[GetPlayerId(GetOwningPlayer(GetKillingUnit()))]=C[GetPlayerId(GetOwningPlayer(GetKillingUnit()))]+1"),
])
ID_TABLE = [1969711215, 1970169187, 1702061422, 1701081721, 1966092337, 1966092338,
            1697656918, 1697656919, 1700946284, 1697657398, 1970107511, 1966092370]
got_ids = re.findall(r"elseif\(id==(\d+)\)then", "\n".join(LINES[12565:12639]))
check("S2.UP1.id.table", [int(x) for x in got_ids] == ID_TABLE, f"{len(got_ids)} 分支")
fourcc = [int(x).to_bytes(4, "big").decode("latin-1") for x in ID_TABLE]
emit("  S2.UP1.id.fourcc=" + "/".join(fourcc))
check("S2.UP1.fourcc", fourcc == ["ugho", "unec", "esen", "edry", "u001", "u002",
                                  "e00V", "e00W", "ebal", "e026", "umtw", "u00R"],
      "/".join(fourcc))


def count_writes(lo, hi, arr):
    return sum(1 for i in range(lo - 1, hi) if LINES[i].strip().startswith(f"set {arr}["))
# S2 计数：UP1 区间 [12562,12640] 与全脚本
for arr in ("C", "B", "A"):
    n_up = count_writes(12562, 12640, arr)
    n_all = count_writes(1, len(LINES), arr)
    exp = {"C": 1, "B": 12, "A": 12}[arr]
    check(f"S2.write.{arr}", n_up == exp and n_all == exp,
          f"UP1 内={n_up} 全脚本={n_all}（UP1=唯一写方）")

pin_lines("S2.UP1.tail", [
    (12639, "call UR1()"),
    (12640, "endfunction"),
], owner_from=12562)

# ---------- S3 OPO ----------
pin_lines("S3.OPO.head", [
    (13229, "function OPO takes nothing returns nothing"),
    (13231, "local unit AD1=GetDyingUnit()"),
    (13232, "local unit UX1=GetKillingUnit()"),
    (13233, "local player AB1=GetOwningPlayer(UX1)"),
    (13234, "local player I6O=GetOwningPlayer(AD1)"),
    (13259, "local integer ADO=GetPlayerState(I6O,PLAYER_STATE_RESOURCE_GOLD)"),
    (13260, "local integer AEO=ADO-EL0[GetPlayerId(I6O)]"),
], owner_from=13229)
check("S3.OPO.span", ln(13611) == "endfunction" and owner_of(13611, 13229) == "OPO",
      "尾行 L13611 endfunction（body 383 行）")
STREAK = [(13391, "60"), (13394, "120"), (13397, "180"), (13400, "240"),
          (13403, "300"), (13406, "360"), (13409, "420"), (13412, "480")]
pin_lines("S3.OPO.streak", [
    (13389, "if x>2 and OQO==false then"),
    (13390, "if x==3 then"),
    *[(n, f"set AC1={v}") for n, v in STREAK],
    (13415, "endif"),
], owner_from=13229)
pin_lines("S3.OPO.formula", [
    (13459, "if OQO==false then"),
    (13460, "set AC1=AC1+100+GetHeroLevel(AD1)*9+100"),
    (13464, "if AB1==BO[0]or AB1==CO[0]then"),
    (13465, "if ACO==0 then"),
    (13468, "call O0O(AB1,AC1)"),
    (13473, "elseif ACO>1 then"),
    (13475, "call UT1(AD1,UX1,AC1)"),
    (13493, "set EL0[GetPlayerId(AB1)]=EL0[GetPlayerId(AB1)]+AC1"),
    (13494, "set EK0[GetPlayerId(AB1)]=EK0[GetPlayerId(AB1)]+AC1"),
    (13495, "call AA1(AB1,AC1,AD1)"),
    (13496, "set Y[GetPlayerId(AB1)]=Y[GetPlayerId(AB1)]+AC1"),
    (13522, "call SaveInteger(LY,(400+GetPlayerId(AB1)),(450+GetPlayerId(I6O)),((LoadInteger(LY,(400+GetPlayerId(AB1)),(450+GetPlayerId(I6O))))+1))"),
    (13523, "call SaveInteger(LY,(400+GetPlayerId(I6O)),(500+GetPlayerId(AB1)),((LoadInteger(LY,(400+GetPlayerId(I6O)),(500+GetPlayerId(AB1))))+1))"),
    (13581, "call TriggerExecute(CH)"),
], owner_from=13229)

# ---------- S4 O0O ----------
pin_lines("S4.O0O", [
    (13005, "function O0O takes player AB1,integer AC1 returns nothing"),
    (13008, "if TII(AB1)then"),
    (13009, "set VW1=T8I(OO)"),
    (13011, "set VW1=T8I(AO)"),
    (13013, "if TII(AB1)then"),
    (13014, "loop"),
    (13015, "exitwhen TGI>5"),
    (13016, "if T3I(BO[TGI])then"),
    (13017, "set EL0[GetPlayerId(BO[TGI])]=EL0[GetPlayerId(BO[TGI])]+AC1/VW1"),
    (13018, "set EK0[GetPlayerId(BO[TGI])]=EK0[GetPlayerId(BO[TGI])]+AC1/VW1"),
    (13019, "call AA1(BO[TGI],AC1/VW1,K1[GetPlayerId(BO[TGI])])"),
    (13021, "set TGI=TGI+1"),
    (13022, "endloop"),
    (13026, "if T3I(CO[TGI])then"),
    (13027, "set EL0[GetPlayerId(CO[TGI])]=EL0[GetPlayerId(CO[TGI])]+AC1/VW1"),
    (13028, "set EK0[GetPlayerId(CO[TGI])]=EK0[GetPlayerId(CO[TGI])]+AC1/VW1"),
    (13029, "call AA1(CO[TGI],AC1/VW1,K1[GetPlayerId(CO[TGI])])"),
    (13034, "endfunction"),
], owner_from=13005)

# ---------- S5 UT1 ----------
pin_lines("S5.UT1", [
    (12538, "function UT1 takes unit AD1,unit UX1,real ROI returns nothing"),
    (12541, "call US1(AD1,UX1)"),
    (12542, "loop"),
    (12543, "exitwhen i>5"),
    (12544, "if EP0[i]!=null then"),
    (12545, "set NPI=NPI+1"),
    (12548, "endloop"),
    (12550, "loop"),
    (12551, "exitwhen i>5"),
    (12552, "if EP0[i]!=null then"),
    (12553, "set EL0[GetPlayerId(EP0[i])]=EL0[GetPlayerId(EP0[i])]+R2I(ROI/NPI)"),
    (12554, "set EK0[GetPlayerId(EP0[i])]=EK0[GetPlayerId(EP0[i])]+R2I(ROI/NPI)"),
    (12555, "call AA1(EP0[i],R2I(ROI/NPI),K1[GetPlayerId(EP0[i])])"),
    (12559, "endfunction"),
], owner_from=12538)

# ---------- S6 AA1 ----------
pin_lines("S6.AA1", [
    (5018, "function AA1 takes player AB1,integer AC1,unit AD1 returns nothing"),
    (5019, "local texttag t=CreateTextTag()"),
    (5021, "call SetPlayerState(AB1,PLAYER_STATE_RESOURCE_GOLD,GetPlayerState(AB1,PLAYER_STATE_RESOURCE_GOLD)+AC1)"),
    (5022, 'call SetTextTagText(t,"+"+I2S(AC1),0.025)'),
    (5023, "call SetTextTagPosUnit(t,AD1,0)"),
    (5024, "call SetTextTagColor(t,255,220,0,255)"),
    (5025, "call SetTextTagVelocity(t,0,0.03)"),
    (5026, "if GetLocalPlayer()==AB1 then"),
    (5027, "call SetTextTagVisibility(t,true)"),
    (5028, 'set s="UI\\\\Feedback\\\\GoldCredit\\\\GoldCredit.mdl"'),
    (5033, "if GetUnitState(AD1,UNIT_STATE_LIFE)>0.5 then"),
    (5034, 'call DestroyEffect(AddSpecialEffectTarget(s,AD1,"overhead"))'),
    (5036, "call SetTextTagFadepoint(t,2)"),
    (5037, "call SetTextTagLifespan(t,3)"),
    (5038, "call SetTextTagPermanent(t,false)"),
    (5039, "endfunction"),
], owner_from=5018)

# ---------- S7 辅助函数族 ----------
pin_lines("S7.US1", [
    (12509, "function US1 takes unit AD1,unit UX1 returns boolean"),
    (12517, "set EP0[1]=null"),
    (12518, "set EP0[2]=null"),
    (12519, "set EP0[3]=null"),
    (12520, "set EP0[4]=null"),
    (12521, "set EP0[5]=null"),
    (12529, "if UJ1!=O91 and UZ1(O91,UY1)then"),
    (12530, "set EP0[x]=Player(O91)"),
    (12537, "endfunction"),
], owner_from=12509)
pin_lines("S7.UN1.O4O", [
    (12489, "function UN1 takes unit AD1,unit UX1 returns integer"),
    (12508, "endfunction"),
    (13067, "function O4O takes player I6O,player AB1,unit UX1 returns boolean"),
    (13068, "return UX1==null or GetKillingUnit()==null or(TII(I6O)and TII(AB1))or(TOI(I6O)and TOI(AB1))"),
    (13069, "endfunction"),
])
pin_lines("S7.helpers", [
    (3105, "function TII takes player T1I returns boolean"),
    (3125, "endfunction"),
    (3150, "function T3I takes player T4I returns boolean"),
    (3151, "if(GetPlayerSlotState(T4I)==PLAYER_SLOT_STATE_PLAYING)then"),
    (3152, "if(GetPlayerController(T4I)==MAP_CONTROL_USER)then"),
    (3174, "function T7I takes nothing returns nothing"),
    (3175, "if(T3I(GetEnumPlayer())==true)then"),
    (3176, "set bj_forceCountPlayers=bj_forceCountPlayers+1"),
    (3179, "function T8I takes force f returns integer"),
    (3180, "set bj_forceCountPlayers=0"),
    (3181, "call ForForce(f,function T7I)"),
    (3182, "return bj_forceCountPlayers"),
    (13058, "function O3O takes nothing returns boolean"),
    (13059, "if IsUnitType(GetTriggerUnit(),UNIT_TYPE_HERO)==true and GetUnitTypeId(GetTriggerUnit())!=1311788365 then"),
    (13066, "endfunction"),
    (4356, "function ULI takes nothing returns boolean"),
    (4357, "return true"),
    (4359, "function UMI takes trigger t,playerunitevent UNI returns nothing"),
    (4362, "call TriggerRegisterPlayerUnitEvent(t,Player(MLI),UNI,Condition(function ULI))"),
    (4364, "exitwhen MLI==16"),
    (4366, "endfunction"),
])

# ---------- S8 死亡触发器挂接 ----------
pin_lines("S8.hookup", [
    (93496, "set DG=CreateTrigger()"),
    (93497, "call TriggerRegisterPlayerUnitEvent(DG,BO[0],EVENT_PLAYER_UNIT_DEATH,Condition(function ULI))"),
    (93498, "call TriggerRegisterPlayerUnitEvent(DG,CO[0],EVENT_PLAYER_UNIT_DEATH,Condition(function ULI))"),
    (93499, "call TriggerRegisterPlayerUnitEvent(DG,DO,EVENT_PLAYER_UNIT_DEATH,Condition(function ULI))"),
    (93500, "call TriggerAddAction(DG,function UP1)"),
    (93505, "set t=CreateTrigger()"),
    (93506, "call UMI(t,EVENT_PLAYER_UNIT_DEATH)"),
    (93507, "call TriggerAddCondition(t,Condition(function O3O))"),
    (93508, "call TriggerAddAction(t,function OPO)"),
    (93509, "set EG=t"),
], owner_from=93489)

# ---------- E 面：引擎字节锚（capstone PE 直读） ----------

def at(va, n=4):
    b = rb(va, n)
    return b.hex(" ")


def first_insns(va, count):
    return disasm_at(va, 64)[:count]


def ins_map(va, n):
    return {a: (m, o) for a, m, o in disasm_at(va, n)}


# E1 GetPlayerState 0x6f1e4080
g1 = ins_map(0x6F1E4080, 0x40)
check("E1.null.gate", g1.get(0x6F1E4086) == ("call", "0x6f1d03d0")
      and g1.get(0x6F1E408B) == ("test", "eax, eax")
      and g1.get(0x6F1E4090) == ("ret", ""),
      "体头 null 门→ret（解析失败返 0）")
check("E1.range.gate", g1.get(0x6F1E4095) == ("cmp", "esi, 0x19")
      and g1.get(0x6F1E4098) == ("jbe", "0x6f1e409f")
      and g1.get(0x6F1E409A) == ("xor", "eax, eax"),
      "值域门 >0x19→0（e0253 §4 对合）")
check("E1.subcell", g1.get(0x6F1E409F) == ("lea", "ecx, [esi + 4]")
      and g1.get(0x6F1E40A2) == ("shl", "ecx, 4")
      and g1.get(0x6F1E40A6) == ("add", "ecx, eax")
      and g1.get(0x6F1E40A8) == ("call", "0x6f039860"),
      "子格寻址=玩家记录+(state+4)*0x10（读侧与 e0279 写侧同构）→0x6f039860")
check("E1.divisor", g1.get(0x6F1E40AD) == ("lea", "ecx, [esi - 1]")
      and g1.get(0x6F1E40B8) == ("sbb", "ecx, ecx")
      and g1.get(0x6F1E40BA) == ("and", "ecx, 0xfffffff7")
      and g1.get(0x6F1E40BD) == ("add", "ecx, 0xa"),
      "÷10 折算形（{1,2}/{0xf,0x10} 双段÷10·E-0255 §2 对合）")

# E2 SetPlayerState 0x6f1f6320（体 [0x6f1f6320,0x6f1f6373) 83B＋int3 垫）
blob2 = rb(0x6F1F6320, 0x53)
pad2 = rb(0x6F1F6373, 5)
check("E2.extent", len(blob2) == 0x53 and blob2[0x52:0x53] == b"\xc3" and pad2 == b"\xcc" * 5,
      f"83B（体尾 ret@0x6f1f6372）＋int3 垫 5B（0x6f1f6373..78）")
s2 = ins_map(0x6F1F6320, 0x53)
check("E2.parse.gate", s2.get(0x6F1F6327) == ("call", "0x6f1d03d0")
      and s2.get(0x6F1F6330) == ("je", "0x6f1f6370"),
      "解析门（失败静默退 0x6f1f6370）")
check("E2.range.gate", s2.get(0x6F1F6335) == ("cmp", "edx, 0x19")
      and s2.get(0x6F1F6338) == ("ja", "0x6f1f6370"),
      "值域门 <0x1a（e0245 §6 对合）")
check("E2.x10.seq", s2.get(0x6F1F6342) == ("lea", "eax, [edx - 0xf]")
      and s2.get(0x6F1F634E) == ("sbb", "eax, eax")
      and s2.get(0x6F1F6350) == ("and", "eax, 0xfffffff7")
      and s2.get(0x6F1F6353) == ("add", "eax, 0xa")
      and s2.get(0x6F1F6356) == ("imul", "eax, dword ptr [ebp + 0x10]"),
      "{0xf,0x10}→值×10 汇编写死（LEA/CMP/SBB/AND/ADD/IMUL）")
check("E2.else.passthru", s2.get(0x6F1F6364) == ("mov", "eax, dword ptr [ebp + 0x10]"),
      "else 支原值直通（0x6f1f6364）")
check("E2.call.bea0", s2.get(0x6F1F635C) == ("call", "0x6f1cbea0")
      and s2.get(0x6F1F636B) == ("call", "0x6f1cbea0"),
      "双支同 call 0x6f1cbea0（push edx=state·push eax=值）")

# E3 FUN_6f1cbea0（[0x6f1cbea0,0x6f1cbeeb) 75B ret 8）
blob3 = rb(0x6F1CBEA0, 0x4D)
s3 = ins_map(0x6F1CBEA0, 0x4D)
check("E3.extent", len(blob3) == 0x4D and s3.get(0x6F1CBEEA) == ("ret", "8"),
      "77B（[0x6f1cbea0,0x6f1cbeed)）·ret 8 @0x6f1cbeea")
check("E3.x10", s3.get(0x6F1CBEAE) == ("lea", "eax, [ecx - 1]")
      and s3.get(0x6F1CBEB6) == ("sbb", "edx, edx")
      and s3.get(0x6F1CBEBB) == ("add", "edx, 0xa")
      and s3.get(0x6F1CBEBE) == ("imul", "edx, dword ptr [ebp + 0xc]"),
      "{1,2}→×10 序（GOLD/LUMBER 资源族）")
check("E3.clamp", s3.get(0x6F1CBEC7) == ("cmp", "edx, 0x989680")
      and s3.get(0x6F1CBECF) == ("sar", "edx, 0x1f")
      and s3.get(0x6F1CBED4) == ("and", "edx, 0x989680"),
      ">10^7 钳 0x989680（e0245 §6 对合）")
check("E3.subcell", s3.get(0x6F1CBEDA) == ("add", "ecx, 4")
      and s3.get(0x6F1CBEDD) == ("shl", "ecx, 4")
      and s3.get(0x6F1CBEE1) == ("add", "ecx, esi")
      and s3.get(0x6F1CBEE3) == ("call", "0x6f039900"),
      "0x6f1cbeda add ecx,4/shl ecx,4＝CPlayerWar3+(state+4)*0x10 子格→0x6f039900"
      "（e0279 增补㉘ 字节钉复钉·state1=GOLD→+0x50/state2=LUMBER→+0x60）")

# E4 读/写原语对
r86 = disasm_at(0x6F039860, 0x18)
check("E4.read860", [(a, m) for a, m, _ in r86[:5]] == [
    (0x6F039860, "mov"), (0x6F039863, "mov"), (0x6F039866, "call"),
    (0x6F03986B, "mov"), (0x6F03986E, "ret")]
      and r86[0][2] == "edx, dword ptr [ecx + 0xc]"
      and r86[3][2] == "eax, dword ptr [eax + 0x78]",
      "FUN_6f039860 15B/5 条＝子格 {+8,+0xc}→0x6f037350→[obj+0x78] 值读"
      "（e0255 增补 asm 复钉）")
s9 = ins_map(0x6F039900, 0x25)
check("E4.write900", s9.get(0x6F03990E) == ("mov", "ecx, dword ptr [ebp + 8]")
      and s9.get(0x6F039913) == ("mov", "edx, dword ptr [eax + 0x78]")
      and s9.get(0x6F039916) == ("mov", "dword ptr [eax + 0x78], ecx")
      and s9.get(0x6F03991C) == ("call", "0x6f10d5d0")
      and s9.get(0x6F039922) == ("ret", "4"),
      "FUN_6f039900 35B＝写新值 [obj+0x78]＋旧值 FUN_6f10d5d0 释放·ret 4")

# E5 VM 数组族三体
blobd = rb(0x6F7ED050, 0x1B)
sd = ins_map(0x6F7ED050, 0x1B)
check("E5.get.d050", len(blobd) == 0x1B
      and sd.get(0x6F7ED056) == ("cmp", "edx, dword ptr [ecx + 8]")
      and sd.get(0x6F7ED061) == ("mov", "eax, dword ptr [ecx + 0xc]")
      and sd.get(0x6F7ED064) == ("mov", "eax, dword ptr [eax + edx*4]")
      and sd.get(0x6F7ED068) == ("ret", "4")
      and sd.get(0x6F7ED05B) == ("xor", "eax, eax"),
      "FUN_6f7ed050 27B＝容量门 [ecx+8]（越界→0）/界内 [ecx+0xc][idx*4]"
      "（脚本数组读出面=容量界内取·e0211 增补O）")
sw = ins_map(0x6F7EC6E0, 0x45)
check("E5.write.6e0", sw.get(0x6F7EC6E9) == ("cmp", "eax, 9")
      and sw.get(0x6F7EC6EE) == ("add", "eax, -5")
      and sw.get(0x6F7EC6F6) == ("sete", "dl")
      and sw.get(0x6F7EC6FD) == ("cmp", "dword ptr [ebp + 0x14], 1")
      and sw.get(0x6F7EC709) == ("lea", "eax, [esi + 1]")
      and sw.get(0x6F7EC70D) == ("call", "0x6f7f1470")
      and sw.get(0x6F7EC715) == ("mov", "ecx, dword ptr [edi + 0x20]")
      and sw.get(0x6F7EC719) == ("call", "0x6f7ec6c0")
      and sw.get(0x6F7EC721) == ("ret", "0x10"),
      "FUN_6f7ec6e0 66B＝元素型==0xc 串门（cmp 9/jl·add -5/sete）＋inst+0x48 "
      "边界旗标门（cmp 1/jge）＋FUN_6f7f1470(idx+1,1) 惰性生长＋FUN_6f7ec6c0 "
      "写入（存储=[edi+0x20]）")
s470 = disasm_at(0x6F7F1470, 96)
check("E5.grow.470", s470[5] == (0x6F7F1477, "cmp", "dword ptr [esi + 0x18], 9")
      and s470[7] == (0x6F7F147D, "mov", "edi, dword ptr [esi + 0x20]")
      and s470[19] == (0x6F7F149B, "call", "0x6f1205ce"),
      "FUN_6f7f1470 体头＝型门 [esi+0x18] cmp 9（idx5）＋存储对象 [esi+0x20] 门（idx7）＋旧存储 "
      "0x6f1205ce(-2 哨兵) 释放（idx19）")
check("E5.grow.tail3", s470[20] == (0x6F7F14A0, "mov", "dword ptr [edi + 4], 0")
      and s470[21] == (0x6F7F14A7, "mov", "dword ptr [edi + 8], 0")
      and s470[22] == (0x6F7F14AE, "mov", "dword ptr [edi + 0xc], 0"),
      "旧存储 [edi+4]/[edi+8]/[edi+0xc] 三零（重建前清）")

# E6 解释器 0x11/0x12 臂锚站（e0211 Z-3/C14 站址复钉）
s6a = ins_map(0x6F7F1E6D, 0x10)
check("E6.changed.gate", s6a.get(0x6F7F1E6D) == ("cmp", "edx, eax")
      and s6a.get(0x6F7F1E6F) == ("setne", "cl")
      and s6a.get(0x6F7F1E77) == ("je", "0x6f7f1ecf"),
      "0x12 changed 门（未变化→直落元素写站＝只写零通知）")
s6b = disasm_at(0x6F7F1ECF, 5)
check("E6.write.station", s6b[0][1] == "push" and s6b[0][2] == "dword ptr [ebx + 0x48]"
      and s6b[1][1] == "mov" and s6b[1][2] == "ecx, esi",
      "元素写原语站（inst+0x48 旗标入栈·ecx=esi 存储）")
check("E6.loop.back", ins_map(0x6F7F1F63, 5).get(0x6F7F1F63) == ("jmp", "0x6f7f1c3a"),
      "0x12 臂尾回派发环头 0x6f7f1c3a")
check("E6.scalar.write", ins_map(0x6F7F1D9D, 5).get(0x6F7F1D9D) == ("call", "0x6f7ec660"),
      "0x11 槽两相写站（FUN_6f7ec660）")

# E7 native 注册表 join
SITES = [(0x6F1ECC2D, 0x6F96B89C, 0x6F96B8B8, 0x6F1F6320, "SetPlayerState"),
         (0x6F1ECC41, 0x6F96B8C8, 0x6F96B8E4, 0x6F1E4080, "GetPlayerState"),
         (0x6F1ECAD9, 0x6F967DF8, 0x6F96B67C, 0x6F1E3D20, "GetPlayerId")]
for site, name_ptr, sig_ptr, fn, name in SITES:
    b = rb(site, 16)
    ok = (b[0] == 0x68 and struct.unpack_from("<I", b, 1)[0] == name_ptr
          and b[5] == 0xBA and struct.unpack_from("<I", b, 6)[0] == sig_ptr
          and b[10] == 0xB9 and struct.unpack_from("<I", b, 11)[0] == fn
          and b[15] == 0xE8)
    head = rb(fn, 6)
    ok = ok and head == b"\x55\x8b\xec\x8b\x4d\x08"
    check(f"E7.site.{name}", ok,
          f"site {site:#x} push 名串/mov edx sig/mov ecx fn={fn:#x}/e8＋fn 体头 "
          f"55 8b ec 8b 4d 08")
nat = open(os.path.join(REPO, "evidence", "summaries", "e0211-natives.txt"),
           "r", encoding="utf-8", errors="replace").read()
for fn, name in ((0x6F1F6320, "SetPlayerState"), (0x6F1E4080, "GetPlayerState")):
    check(f"E7.summary.{name}", any((" " + name + " ") in ln2 and f"0x{fn:08x}" in ln2
                                    for ln2 in nat.split("\n")),
          f"e0211-natives.txt 行对拍 fn={fn:#x}")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit(f"war3map.j sha256: {jsha} ({len(LINES)} 行)")
emit("BATTLE-SETTLEVAL-EV（battle 台账 R451）＝R449 沿留① 击杀结算脚本值面：UP1 计分"
     "三数组 A/B/C 唯一写方（12 id 分支 fourCC 表）＋OPO 赏金链（读金 GetPlayerState/"
     "连杀表/公式 100+等级*9+100/O0O 阵营分摊 AC1/VW1/UT1 助攻分摊 R2I(ROI/NPI)/"
     "AA1 终端 SetPlayerState 读-改-写）＋脚本变量读出面字节复钉（6f7ed050 容量界内取/"
     "6f7ec6e0 型门+旗标门+生长/6f1cbea0 子格寻址 (state+4)*0x10）。零 REA job、零 "
     "crates/ 改动、零 War3.exe 启动/attach、零运行期探针。")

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
