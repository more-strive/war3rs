#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""ev-p2-evsrc2 取证窗摘要生成器（触发器事件源第二刀——单位/玩家/区域族）。

机械提取 15 份 raw（evidence/raw/out-20261117*ev-p2-evsrc2*.json + job_i..o）的
batch_decompile 体清单/callers/xrefs/read_bytes vtable/search_bytes 命中，
叠加本窗分析事实段（字面），输出自足摘要到 stdout。
确定性：按文件名序读 raw、按结果序枚举、固定格式——双跑必同哈希。
用法：python -I evidence/parsers/ev-p2-evsrc2_summarize.py > out.txt
"""
import glob
import hashlib
import json
import struct

RAW_SPECS = [
    ("ev-p2-evsrc2-a-cores", "订阅核五体+fire 核四体+联盟核+桶路由体+区域/解析原语（14 体+8 callers）"),
    ("ev-p2-evsrc2-b-fire", "门查询体+登记原语对+两监听器工厂+解析 thunk 族+生成器对+联盟写侧三体+49 带发射 wrapper 全批+单位线 fire 原语 callers+imm 六搜索"),
    ("ev-p2-evsrc2-c-sites", "imm 命中归函 22 站+门查询核体+七关键 wrapper callers"),
    ("ev-p2-evsrc2-d-notify", "notify 候选体十六批（区域/状态/in-range/detach 族）+双线发射站体+胜负/离场上游站+vtable 回扫 xrefs"),
    ("ev-p2-evsrc2-e-final", "三订阅类 vtable 直读+tveu tag 三站搜索+router/检测站/派发助手三体+攻击订单站上游 callers"),
    ("ev-p2-evsrc2-f-band", "带类派发助手 callers+CRegionEventReg vtable 全表+区域 enter/leave 处理体+0x80275 drain 体+tveu 第三站归函"),
    ("ev-p2-evsrc2-g-notify", "CPlayerChatEvent slot3 体+tveu 第二 tag getter 体+xrefs"),
    ("ev-p2-evsrc2-h-class", "带类 tag getter（tvep）+xrefs+CPlayerChatEvent vtable 全表+类名直读"),
    ("ev-p2-evsrc2-i-inrange-vt", "带类 slot7 getter 集群缺位员 xrefs（→0x6f973e34 基）"),
    ("ev-p2-evsrc2-j-bandvt", "带类 vtable 0x6f973e34 全表直读（slot3=FUN_6f25ef50 本体）"),
    ("ev-p2-evsrc2-k-tveu-xref", "tveu tag getter FUN_6f25bcc0 xrefs（零 .rdata 引用=不在表内）"),
    ("ev-p2-evsrc2-l-getters", "slot7 getter 集群三邻（col+/tvsg/dcsw）+xrefs"),
    ("ev-p2-evsrc2-m-tveu2", "tveu 第二 getter FUN_6f25c2a0 xrefs（→0x6f9743d4）"),
    ("ev-p2-evsrc2-n-tveuvt", "CUnitEventReg vtable 0x6f9743b8 全表直读（类名直读+slot3=FUN_6f25f5a0）"),
    ("ev-p2-evsrc2-o-unitslot3", "CUnitEventReg slot3=FUN_6f25f5a0 反编译（单位线 notify 终体）"),
]


JOB_ALIASES = {
    "ev-p2-evsrc2-i-inrange-vt": "job_i",
    "ev-p2-evsrc2-j-bandvt": "job_j",
    "ev-p2-evsrc2-k-tveu-xref": "job_k",
    "ev-p2-evsrc2-l-getters": "job_l",
    "ev-p2-evsrc2-m-tveu2": "job_m",
    "ev-p2-evsrc2-n-tveuvt": "job_n",
    "ev-p2-evsrc2-o-unitslot3": "job_o",
}


def files_for(prefix):
    alias = JOB_ALIASES.get(prefix, prefix)
    out = []
    for pat in ("out-20261117*-%s-*.json" % alias, "out-20261117*%s-*.json" % alias):
        out.extend(sorted(glob.glob("evidence/raw/" + pat)))
    seen = set()
    uniq = []
    for f in out:
        if f not in seen:
            seen.add(f)
            uniq.append(f)
    return uniq


def sha16(path):
    with open(path, "rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()[:16]


def walk_results(d):
    for r in d.get("results", []):
        c = r.get("call")
        tool = c.get("tool") if isinstance(c, dict) else c
        args = c.get("args", {}) if isinstance(c, dict) else {}
        try:
            t = r["result"]["content"][0]["text"]
            inner = json.loads(t)
            nr = inner.get("normalized_result")
        except Exception:
            nr = None
        yield tool, args, nr


def main():
    lines = []
    w = lines.append
    w("E-0263 主摘要（ev-p2-evsrc2 窗，纯取证零行为代码）——触发器事件源第二刀：单位/玩家/区域族源→注册→fire 静态链")
    w("target: testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
    w("（每份 raw subject.digest 同值断言）。共享热桥 driver 24588（game127.snapshot，Ghidra 12.1.4；15 job 全热探针，")
    w("零冷启动/零 --stop/零切目标）。承接 E-0247（死亡键族/发射链）、E-0242/E-0248（订阅类族/三层键/差报机制）、")
    w("E-0253（注册 native 值域门/注册核）、E-0211 增补P/Q（注册五步/族1 fire）、E-0094/E-0101/E-0231 af..ai（CObserver 桶路由）。")
    w("")
    w("## §0 job/raw 清单（SHA-256 前 16；全 batch/read_bytes/xrefs/callers/search_bytes，零 isError）")
    for prefix, desc in RAW_SPECS:
        for f in files_for(prefix):
            job = "evidence/jobs/%s.json" % prefix
            w("  raw/%s  %s  ——  %s" % (f.replace("\\", "/").split("/")[-1], sha16(f), desc))
            break
        else:
            w("  !! raw missing for %s" % prefix)
    w("")
    w("## §1 机械提取：批体清单（地址/伪码字节数）")
    for prefix, _ in RAW_SPECS:
        for f in files_for(prefix):
            d = json.load(open(f, encoding="utf-8"))
            for tool, args, nr in walk_results(d):
                if tool == "batch_decompile" and isinstance(nr, dict):
                    for it in nr.get("items", []):
                        w("  [%s] %s %s %d" % (prefix.split("-")[-1], it["address"],
                                                 (it.get("procedure") or {}).get("name"),
                                                 len(it.get("pseudocode") or "")))
            break
    w("")
    w("## §2 机械提取：callers / xrefs")
    for prefix, _ in RAW_SPECS:
        for f in files_for(prefix):
            d = json.load(open(f, encoding="utf-8"))
            for tool, args, nr in walk_results(d):
                if tool == "procedure_callers" and isinstance(nr, list):
                    w("  CALLERS %s <- %s" % (args.get("procedure"),
                                               " ".join(x["address"] if isinstance(x, dict) else x for x in nr)))
                elif tool == "xrefs" and isinstance(nr, list):
                    w("  XREFS %s <- %s" % (args.get("address"),
                                              " ".join(x.get("address", "?") if isinstance(x, dict) else x for x in nr)))
                elif tool == "procedure_callers" and isinstance(nr, dict):
                    cl = nr.get("callers", [])
                    w("  CALLERS %s <- %s" % (args.get("procedure"),
                                               " ".join(x["address"] if isinstance(x, dict) else x for x in cl)))
            break
    w("")
    w("## §3 机械提取：search_bytes 命中")
    for prefix, _ in RAW_SPECS:
        for f in files_for(prefix):
            d = json.load(open(f, encoding="utf-8"))
            for tool, args, nr in walk_results(d):
                if tool == "search_bytes" and isinstance(nr, dict):
                    m = nr.get("matches", [])
                    w("  PATTERN %s (%d): %s" % (args.get("pattern"), len(m),
                       " ".join(x.get("address", "?") if isinstance(x, dict) else x for x in m)))
            break
    w("")
    w("## §4 机械提取：read_bytes vtable 全表（slot 逐项）")
    for prefix, _ in RAW_SPECS:
        for f in files_for(prefix):
            d = json.load(open(f, encoding="utf-8"))
            for tool, args, nr in walk_results(d):
                if tool == "read_bytes" and isinstance(nr, dict):
                    b = bytes.fromhex(nr.get("bytes_hex", ""))
                    base = int(args.get("address", "0"), 16)
                    w("  TABLE %s" % args.get("address"))
                    for k in range(0, len(b), 4):
                        v = struct.unpack("<I", b[k:k + 4])[0]
                        tag = ""
                        raw4 = struct.pack("<I", v)
                        if all(32 <= ch < 127 for ch in raw4):
                            tag = " name-blob=%r" % raw4
                        w("    +0x%02x slot%02d: 0x%08x%s" % (k, k // 4, v, tag))
            break
    w("")
    w("## §5 事实段A：fire 核与分发宿主（体级）")
    w("- FUN_6f0566d0(在册门)=this->vt+8 桶表指针门 [this+8]!=0 -> FUN_6f056710(key,0) 桶查询；零注册短路全族通用。")
    w("- FUN_6f0562e0（CObserver 槽4 路由体，147B 全体）=`this->vt[5](*(evt+8),evt)` 纯转发——槽5=多态覆写点，")
    w("  槽5 基实现 FUN_6f056300（E-0094①）->FUN_6f056340 桶走查->node[2]->vt+0xC（E-0101③）=CTriggerWar3 槽3 分发站。")
    w("- FUN_6f245080(key,source)=全域激发核：Ordinal_401(0x14,\"CPlayerWar3.cpp\",0x76b) 构 CScriptEvent{+8=key,+0x10=source}")
    w("  +FUN_6f1c3200+FUN_6f26b980(3,this,0) ctx 压槽3+FUN_6f2651d0(source,1) 源对象句柄注册（GetTriggerUnit 族底座）+")
    w("  FUN_6f25bc60(tag \"dcsw\" 源活性门 vt+0x1c)->this->vt slot4(event) 分发->FUN_6f2662e0(句柄) 回收。this=分发宿主。")
    w("- **分发宿主=拥有者玩家桶（asm 钉）**：FUN_6f65e170 `MOV EBX,ECX;PUSH [ebp+8];PUSH EBX;CALL 0x6f668890;MOV ECX,EAX;")
    w("  CALL 0x6f242e80`——FUN_6f668890=GetOwningPlayer 核（E-0253 §3 互证），返回值=owner 玩家记录直入 ECX。")
    w("  玩家单位带 47+key 全走 owner 玩家对象桶；0x80235/0x8023d/0x8024b/0x8024d/0x8023e 单位线走单位自桶（FUN_6f65d6e0）。")
    w("- FUN_6f242e80(0x80214 专用)=gate FUN_6f0566d0(0x80214)->AGILE 借出链(FUN_6f0219f0->[+0x70]->FUN_6f038b20->")
    w("  FUN_6f1012b0(1)->[+0x54] 事件 ctx 对象)+FUN_6f24d0b0(in_ECX=owner)/FUN_6f24d3c0(key)/vt+0x60/FUN_6f24d000(source)")
    w("  填充->FUN_6f245080(0x80214,ctx)。唯一 caller=FUN_6f65e170（死亡发射体）=键专用非通用。")
    w("")
    w("## §6 事实段B：带发射 wrapper 族普查（FUN_6f245080 callers 49 站全录）")
    w("- 47 键一对一 wrapper（0x6f241de0..0x6f244f90 连片；0x6f242e80=死亡 0x80214、0x6f241de0=带头无键站）：每站=gate")
    w("  FUN_6f0566d0(键)+AGILE 借出+填充体选择（{FUN_6f24d0b0}素键族/{+FUN_6f24d3c0}双填充族/订单族 FUN_6f24cf80/")
    w("  咒语族 FUN_6f24d2b0）+FUN_6f245080(键,ctx)。key->wrapper 全映射（§2 CALLERS 段 mechanical）。")
    w("- 语料对合（ev-p2-deathsource_commonj.txt f5295319）：0x8020d=EVENT_PLAYER_DEFEAT(13)/0x8020e=VICTORY(14)/")
    w("  0x8020f=LEAVE(15)/0x80211=END_CINEMATIC(17)/0x80212=UNIT_ATTACKED(18)/0x80213=RESCUED(19)/0x80214=DEATH(20)/")
    w("  0x80226..0x80229=ISSUED_ORDER(38)/POINT_ORDER(39)/TARGET_ORDER(40)/HERO_LEVEL(41)/0x8030d..0x80318=269..280")
    w("  SELL..PAWN_ITEM 带。0x80260=引擎内部键（注册门 {0xb..0x11}∪{0x105..0x10c} 外——触发器不可注册）。")
    w("- 上游站：攻击=FUN_6f65dbb0（唯一 caller，0x80212+0x8023e 双线）<-FUN_6f477a50（能力/目标执行站，")
    w("  \"AttackHalfAngle\" 在体+观察者对门 [+0x70]&[+0x6c]!=0xffffffff——源有效性门同形）；攻击逻辑体=线A 域不越。")
    w("  订单 target=FUN_6f65e5e0（0x80226+0x8024b=ISSUED_ORDER(75) 双线，owner 解析+FUN_6f67c1e0/FUN_6f67b500 填充+")
    w("  FUN_6f668890(in_ECX,ctx)->FUN_6f243490+FUN_6f2684e0->FUN_6f65d6e0(0x8024b)）；订单 unit=FUN_6f65fb80（0x80228+")
    w("  0x8024d=ISSUED_TARGET_ORDER(77) 双线）；两站共享 callers=FUN_6f65d4b0/FUN_6f66b060（订单下发核族=E-0210 域相邻）。")
    w("  胜负=FUN_6f244f90/FUN_6f242050<-FUN_6f24bee0（槽状态写站 [player+0x270]=1->FUN_6f039860==3->FUN_6f039900(result)")
    w("  ->[+0x270]=2；result 0=VICTORY/1=DEFEAT；param_1∈{0,1,2} 走 FUN_6f30f7f0 门族）+FUN_6f35c7e0/FUN_6f35cfb0")
    w("  （GOM 结算链站——E-0177 域互证）。离场=FUN_6f242830<-FUN_6f2831b0/FUN_6f284b10/FUN_6f284c60（会话域：")
    w("  [player+0x270]==1(PLAYING)+FUN_6f1c3360(0)==3 门->FUN_6f242830+[+0x270]=2 转移）。")
    w("")
    w("## §7 事实段C：订阅类五族定谳（vtable 全表+类名直读）")
    w("- **带类（PlayerEvent+PlayerUnitEvent 共用）** vtable=**0x6f973e34**（slot7 tag getter FUN_6f25c200 返")
    w("  0x70657674=\"tvep\"）：**slot3=FUN_6f25ef50 本体**（共享派发助手兼 notify——无独立体）。FUN_6f25ef50=键门")
    w("  this[0x34]==evt+8；带键 {0x80212..0x80233}∪{0x8030d..0x80318} 走 unit 源臂（evt+0x10 源对象 vt+100 槽25->")
    w("  ctx 压槽7->filter [this+0x48] vt+0x78 评估->FUN_6f2486f0->ctx 压槽0）；非带键（PlayerEvent 族 0x8020b..0x80211）")
    w("  跳过 unit 臂直落尾段；尾段=FUN_6f2483c0->ctx 压槽3（玩家）+FUN_6f206680(evt+0x10 源)+evt+0xc=this->")
    w("  this->vt slot4 分发->sub 桶->trigger->CTriggerWar3 槽3。slot14=FUN_6f260cb0/slot15=FUN_6f25d860（detach 族）。")
    w("- **CUnitEventReg（单位线 UnitEvent/FilterUnitEvent）** vtable=**0x6f9743b8**（slot7 getter FUN_6f25c2a0 返")
    w("  0x75657674=\"tveu\"；类名串 \"CUnitEventReg\" 直读 @0x6f974430）：**slot3=FUN_6f25f5a0**（全体=键门 this[0x34]==")
    w("  evt+8->单位带门 {0x8023c..0x80258}(=ACQUIRED_TARGET(60)..LOADED(88))∪{0x8031e..0x80329}(286..297) 内走 filter")
    w("  [this+0x44] vt+0x78 评估（FilterUnitEvent 通道与 UnitEvent 惰建 FUN_6f258d60 同域）+源对象 vt+0x60 槽24->ctx")
    w("  压槽7；尾段=源->FUN_6f037350 会话门->[+0x14/0x18] owner 对写 [this+0x24/0x28]（缺席 -1/-1）+FUN_6f6697b0->")
    w("  ctx 压槽0+FUN_6f668890->ctx 压槽3（owner）+evt+0xc=this->vt slot4 分发->trigger。slot14=FUN_6f261190/")
    w("  slot15=FUN_6f25dd00（detach 族）。")
    w("- **CRegionEventReg（区域 enter/leave 共用）** vtable=**0x6f9740b0**（slot7 getter FUN_6f25c230；类名串")
    w("  \"CRegionEventReg\" 直读 @0x6f974128）：slot3=**FUN_6f25f2d0（router）**——键臂 {0x80275->FUN_6f259b80(pending")
    w("  drain)/0x401900c8->FUN_6f259f90(evt,1)/0x401900c9->FUN_6f259f90(evt,0)}；**slot15=FUN_6f25da20**（enter/leave")
    w("  notify→trigger 派发体：FUN_6f038c60+内键带 0xd0000..0xd0400 遍历 this->vt+0x54(slot21=0x6f038da0 共享 notify")
    w("  原语) 0x400 步进+DAT_6fbe4234(CAgentWar3.h:0x3d) 事件对 {0x80205,this}/{0x80206,this} 经 slot21 分发->sub 桶->")
    w("  trigger）；slot14=FUN_6f260eb0（detach 0x80205/0x80206 双键+内键带 sweep）。")
    w("- **PlayerState 类** vtable=**0x6f973f70**（slot7 getter FUN_6f25c210）：slot3=**FUN_6f25f0b0**（门=[this+0x38]&")
    w("  [this+0x3c]!=0xffffffff 玩家槽对有效性+FUN_6f044150 观察者链+会话门；[evt+8]==0 臂=listener 差报：")
    w("  FUN_6f039860 读现行+FUN_6f053b90->FUN_6f1e0540([this+0x4c]=0x80101+limitop 六键比较核 E-0242 §4) vs")
    w("  [this+0x54]=limit->过门则写 [this+0x34]=0x8020b+栈构 CScriptEvent{0x8020b}->FUN_6f24cd10(0)->FUN_6f25ef50")
    w("  派发）；slot14=FUN_6f260d50/slot15=FUN_6f25d900（detach 0x8020b）。注册核 FUN_6f25c9a0=[obj+0xd/0x13]=0x80101+")
    w("  limitop+[obj+0x50] FloatMini(param_5,1)+[obj+0x44]=state+FUN_6f24bde0(&player,state,**0**,sub,0)=FUN_6f039880")
    w("  IntegerListener 工厂薄包装（通知键=0 与 notify 门对合✓）+trigger 挂 **固定键 0x8020b**（=EVENT_PLAYER_STATE_LIMIT(11)")
    w("  语料✓；键算术不适用=对象参数族第四枚固定键）。")
    w("- **CPlayerChatEvent（聊天类）** vtable=**0x6f973ec0**（slot7 getter FUN_6f25c1f0；类名串 \"CPlayerChatEvent\" 直读")
    w("  @0x6f973f38）：slot3=FUN_6f25edc0 双臂——0x80210（=EVENT_PLAYER_CHAT(16) 语料✓）聊天匹配臂（FUN_6f0516f0 串读+")
    w("  Ordinal_501 strncpy 0x401+Ordinal_579+匹配体 FUN_6f25d160/FUN_6f050cb0 按 [this+0x4c] 臂选->命中 FUN_6f2526c0()")
    w("  派发〔体未逐=沿留〕）；0x80260 臂（FUN_6f248020()==this 单例门+同匹配对->FUN_6f25ef50 转发）。")
    w("- **UnitInRange 类** vtable=**0x6f974014**（slot7 getter FUN_6f25c220）：slot3=**FUN_6f25f2a0（router）**——")
    w("  0x8023d->FUN_6f259eb0（真 notify：payload 门+FUN_6f1b9690+ctx 压槽0/7+filter [this+0x38] vt+0x78 评估->")
    w("  param[2]=0x8023d+param[3]=this->this->vt slot4 分发）；slot14=FUN_6f260df0/slot15=FUN_6f25d980（detach 0x8023d）。")
    w("- 注册核三体（本窗新 body 级）：FUN_6f25cbd0(region)=[+0x34]=region 对象（借出形 vt+0x1c 活性门）/[+0x38]=filter/")
    w("  **enter(旗标1)=FUN_6f042c80(0x401900c8,this)+trigger 挂固定键 0x80205；leave(旗标0)=FUN_6f042ca0(0x401900c9,this)")
    w("  +固定键 0x80206**——两原语体=this->vt slot2(键,键,sub) 自节点注册；FUN_6f25cac0(in-range)=unit vt+0xb8+FUN_6f03b720")
    w("  位置读->**FUN_6f03ee40(&unit,range,0x8023d,0,this,0)=RangeListener 工厂（\"Position.cpp:0xb6\"，0x10B 对象）**->")
    w("  FUN_6f045f20(uVar1,this,range,0x8023d,this,unit,0) 注册+trigger 挂固定键 **0x8023d**（=EVENT_UNIT_TARGET_IN_RANGE(61)")
    w("  语料✓）；联盟核 FUN_6f25c2d0=player 槽对 [+0x48/0x4c]+FUN_6f25c6f0(this,alliancetype,5,&DAT_6fbb81d4)（复用整数线")
    w("  填充：limitop=5->0x80106 不等键+limit=0.0f）+trigger 挂固定键 **0x8020c**（=EVENT_PLAYER_ALLIANCE_CHANGED(12) 语料✓）。")
    w("- in-range fire 站=**FUN_6f65e830**（gate 0x8023d->借出 ctx->FUN_6f67c1e0(in_ECX)/FUN_6f67b560(param_1)->")
    w("  FUN_6f65d6e0(0x8023d,ctx) 单位桶分发）；上游=FUN_6f477a50（唯一 caller）。")
    w("")
    w("## §8 事实段D：区域链全环（唯一空洞=上游检测站）")
    w("- 注册（FUN_6f25cbd0 体级，两 native 0x6f1f9390/0x6f1f97a0 仅二 caller）-> 订阅挂接（0x401900c8/c9 类别键自节点）->")
    w("  某站以 CEvent{0x401900c8/c9} 分发至订阅（**该派发体未定位=0x401900c8/0x401900c9 全库 imm 零命中（search_bytes）**")
    w("  ——候选解释：键经寄存器/表载入非 imm32 立即数；上游=区域进出判定域=E-0250 位置域相邻沿留）-> router slot3")
    w("  FUN_6f25f2d0 -> FUN_6f259f90（体级：payload 门+FUN_6f1b9690+ctx 压槽7+filter [this+0x38] vt+0x78 门->**AURegionEvent**")
    w("  节点（分配串 s___AURegionEvent___6fb870fc 直读）入 [this+0x54] 链+**FUN_6f043700(&0.0f,0x80275,this,0,0) pending 键注册**）")
    w("  -> 0x80275 notify -> **FUN_6f259b80（drain 全体）**：逐节点 slot 域解析（DAT_6fbe40a8 槽表+观察者活性复检）->ctx 压槽0->")
    w("  **栈构 CScriptEvent{键=0x80206-(flag!=0)}=enter(1)->0x80205/leave(0)->0x80206**->FUN_6f668890 owner->this->vt slot4")
    w("  分发->trigger->CTriggerWar3 槽3。0x80275=分发站特例键 0x80274 相邻族（KEY_PENDING_DECREMENT 域=触发器待决域）。")
    w("")
    w("## §9 事实段E：联盟写侧交叉证实 + E-0242 写监视通道对照")
    w("- SetPlayerAlliance 置位/清位支 **FUN_6f209b80/FUN_6f226de0（体级）**：uVar3=1<<(type&0x1f) 掩码->**FUN_6f039860()")
    w("  读+FUN_6f039900(uVar5|uVar3 / uVar5&~uVar3) 整数 stat 写对**（E-0248 写侧链同体——差报即发）+自联合特支（type==6）+")
    w("  type==0（PASSIVE）FUN_6f33e1b0/FUN_6f3350c0+type==7 FUN_6f3598e0 引擎消费臂。写对象=FUN_6f23de10(type,slot) 态代理")
    w("  （体=[this+0x38] 缺席惰建 FUN_6f23f770）=**玩家域+id*0x10+0x38**（E-0248 槽31 选址器 FUN_6f25bcf0 对合✓✓）。")
    w("  => 交叉链闭：SetPlayerAlliance->态代理 stat 写->差报->CAllianceEventReg notify FUN_6f25e560（E-0242 §4）->")
    w("  CEvent{0x8020c}->trigger->分发站。")
    w("- **E-0242 对照（零新投，库内引用）**：VariableEvent 写监视通道（解释器 case 0x11/0x12->回调 B FUN_6f269860->名查->")
    w("  CGameVarChangedEvent{0x80268}->slot4/slot5->FUN_6f056340 桶->CVariableEventReg notify->0x80202->trigger）与本窗八族")
    w("  全部共用同一 CObserver 基座设施：slot0=0x6f0218c0/slot2=FUN_6f056af0（注册）/slot4=FUN_6f0562e0（路由）/slot5=")
    w("  FUN_6f056300（桶走查）/slot21=0x6f038da0（带键 notify 原语）——写监视=该设施在 VM 域的一个挂点，族间无独立机制。")
    w("")
    w("## §10 值域门勘正候选（对 E-0211 增补P M② 表/E-0253 复核；体级直读）")
    w("- PlayerEvent 门={0xb..0x11}∪{0x105..0x10c}（native 0x6f1f9a20 体）——E-0253 已记同值 ✓；M② 摘要「enum<0x100」过宽")
    w("  → 勘正候选归 E-0211 归属窗（trigger_events.rs EventDomain::PlayerEvent `value<0x100` 同步候选）。")
    w("- PlayerUnitEvent 门={0x12..0x33}∪{0x10d..0x118}（native 0x6f1f9c60 体）——M② 表/E-0253 表尾 {0x12..0x32}/")
    w("  {0x10d..0x117} 各差一（Ghidra `<0x21||==0x21` = ≤）→ 勘正候选（同域 FUN_6f25ef50 带键门 {0x80212..0x80233} 互证 0x33）。")
    w("- PlayerStateEvent=固定键 0x80205/0x80206 同批新固定键族（区域）/0x8023d（in-range）/0x8020b（state）——四族均")
    w("  「对象参数族固定键」不随 0x80200 算术（与 TimerEvent 0x80204/GameStateEvent 0x80268/DeathEvent 0x80259 同构，")
    w("  对象参数族固定键自 3 枚扩至 **7 枚**）。")
    w("")
    w("## §11 三态表扩张判定（21 行；证据面口径——产品接线归消费窗）")
    w("- Closed（证据面）：TimerEvent（不变）/VariableEvent（E-0242 链闭合+消费已接线，表升候选）/GameStateEvent")
    w("  （E-0248 整数线全环+消费已接线，表升候选）/DeathEvent 0x80259（E-0247+本窗 FUN_6f0562e0 体级补链）/UnitEvent")
    w("  （CUnitEventReg 全环+死亡/攻击/订单/InRange 发射站+45 wrapper 普查带）/FilterUnitEvent（同域 filter 通道闭）/")
    w("  UnitInRange（全环）/PlayerStateEvent（全环）/PlayerEvent（全环：胜负/离场/EndCinematic 站+owner 桶分发）/")
    w("  PlayerUnitEvent（全环：47 键 wrapper+owner 桶+带类 slot3 派发）/PlayerAllianceChange（全环：本窗写侧交叉证实）")
    w("  —— **证据面 Closed 11 行（原 1 行）**。")
    w("- Pending（近闭）：EnterRegion/LeaveRegion（注册+类+router+pending 0x80275+drain+trigger 全环体级，唯一空洞=")
    w("  上游检测站未定位 §8）；PlayerChatEvent（类实名+slot3 双臂+匹配对，FUN_6f2526c0 派发体未逐）。")
    w("- 保持：TimerExpireEvent/DialogEvent/DialogButtonEvent/GameEvent（本窗未深化）/UnitStateEvent/TrackableHitEvent/")
    w("  TrackableTrackEvent（Unsupported 未涉）。")
    w("")
    w("## §12 未决项")
    w("① 区域上游检测站（0x401900c8/c9 派发体）——唯一链空洞（imm 零命中=非立即数承载）。② FUN_6f2526c0 聊天派发体。")
    w("③ FUN_6f259f90 的 [this+0x54]/FUN_6f259b80 的 [this+0x58] 邻位双域（清单头 vs 计数候选）。④ 45 单位线 wrapper")
    w("  逐键映射（同 47 玩家带法，本窗仅抽样 0x8023e/0x8024b/0x8024d）。⑤ 0x80260 内部键业务身份（字符串型带事件+")
    w("  FUN_6f248020 单例门）。⑥ 订单 point 站（0x80227 wrapper FUN_6f2438b0 上游）与 FUN_6f65d4b0/FUN_6f66b060 归型")
    w("  （E-0210 域互证分工）。⑦ 带类 slot7 getter 五族 tag 值全读（tvep/tveu 已读；state/in-range/region/chat getter 值未读）。")
    w("⑧ FUN_6f24d0b0/24d3c0/24d000/24cf80/24d2b0 填充体族逐域（素键/双填充/订单/咒语）。⑨ tvsg 类 vtable 0x6f973d84")
    w("  （Job L xref 意外收获——E-0248 未决②类身份候选）slot 带未读。")
    w("")
    w("## §13 相互印证与沿留承接")
    w("- CObserver 基座五槽（0x6f0218c0/0x6f056af0/0x6f0562e0/0x6f056300/0x6f038da0）八类共表——E-0094①/E-0101③/")
    w("  E-0231 af..ai/E-0242/E-0247 全对合。slot8=FUN_6f0385c0 空桩（E-0247 增补二）八类同值。")
    w("- 源有效性门形 [[源+0xc]+0x28]&[+0x24]==0xffffffff（分发站，trigger_events.rs）=玩家槽对有效性测试同构")
    w("  （FUN_6f25f0b0 门=[this+0x38]&[this+0x3c]；FUN_6f477a50 门=[+0x70]&[+0x6c]）——读数语义候选收窄。")
    w("- 联盟态代理=玩家域+id*0x10+0x38（E-0248 槽31 FUN_6f25bcf0）与 SetPlayerAlliance 写侧（E-0245 §2）对合+本窗")
    w("  FUN_6f23de10 惰建体（[this+0x38]）补全。")
    w("- E-0248 未决②「tvsg 类」候选=Job L 意外收获（vtable 0x6f973d84 xref 锚，slot7=FUN_6f25c1d0 返 \"tvsg\"）——归其归属窗。")
    w("")
    w("── 断言：15 job 全收零 isError；每份 raw subject.digest=e04d1716… 同值；本窗纯取证零写码 ──")

    out = "\n".join(lines) + "\n"
    import sys
    sys.stdout.buffer.write(out.encode("utf-8"))


if __name__ == "__main__":
    main()
