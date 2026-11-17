#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""ev-e0251 null-gate census（E-0251，2026-11-17 取证窗）。

从三个 REA raw 提取逐体门行与汇编关键行，附本窗定谳段，产出自足摘要
evidence/summaries/e0251-nullgate-census.txt。确定性产物：重跑同哈希。

输入（仓库相对路径）:
  evidence/raw/out-20261117042349-e0251-a-reps-agep.json   （A 代表族 9 体）
  evidence/raw/out-20261117042357-e0251-b-census-e48q.json （B 普查批 15 体）
  evidence/raw/out-20261117042723-e0251-c-ctxasm-hlyk.json （C 原语 4 体+汇编 3）
"""
import hashlib
import json
import re
import sys

RAW = {
    "A": "evidence/raw/out-20261117042349-e0251-a-reps-agep.json",
    "B": "evidence/raw/out-20261117042357-e0251-b-census-e48q.json",
    "C": "evidence/raw/out-20261117042723-e0251-c-ctxasm-hlyk.json",
}
OUT = "evidence/summaries/e0251-nullgate-census.txt"

# 名录：VA -> (native 名, 原版表 sig)。来源 crates/war3/src/jass/native_table.rs（E-0211 刀14 转录）。
CATALOG = {
    "0x6f1deef0": ("CreateUnit", "(Hplayer;IRRR)Hunit;"),
    "0x6f1e5600": ("GetStartLocationLoc", "(I)Hlocation;"),
    "0x6f1e5650": ("GetStartLocationX", "(I)R"),
    "0x6f1e5670": ("GetStartLocationY", "(I)R"),
    "0x6f1e55a0": ("GetStartLocPrio", "(II)Hstartlocprio;"),
    "0x6f1e55d0": ("GetStartLocPrioSlot", "(II)I"),
    "0x6f1e4000": ("GetPlayerStartLocation", "(Hplayer;)I"),
    "0x6f1e4020": ("GetPlayerStartLocationX", "(Hplayer;)R"),
    "0x6f1e4050": ("GetPlayerStartLocationY", "(Hplayer;)R"),
    "0x6f1e0c70": ("ForceAddPlayer", "(Hforce;Hplayer;)V"),
    "0x6f1f6320": ("SetPlayerState", "(Hplayer;Hplayerstate;I)V"),
    "0x6f1e3cc0": ("GetPlayerController", "(Hplayer;)Hmapcontrol;"),
    "0x6f1e3fe0": ("GetPlayerSlotState", "(Hplayer;)Hplayerslotstate;"),
    "0x6f1e4200": ("GetPlayerTechResearched", "(Hplayer;IB)B"),
    "0x6f1f6410": ("SetPlayerTechMaxAllowed", "(Hplayer;II)V"),
    "0x6f1de980": ("CreateSoundFromLabel", "(SBBBII)Hsound;"),
    "0x6f1f9e20": ("TriggerRegisterTimerExpireEvent", "(Htrigger;Htimer;)Hevent;"),
    "0x6f1f9650": ("TriggerRegisterGameStateEvent", "(Htrigger;Hgamestate;Hlimitop;R)Hevent;"),
    "0x6f1f9c60": ("TriggerRegisterPlayerUnitEvent",
                   "(Htrigger;Hplayer;Hplayerunitevent;Hboolexpr;)Hevent;"),
    "0x6f1f90e0": ("TriggerEvaluate", "(Htrigger;)B"),
    "0x6f1f9100": ("TriggerExecute", "(Htrigger;)V"),
    "0x6f1f8fe0": ("TimerStart", "(Htimer;RBC)V"),
    "0x6f1f1e70": ("Player", "(I)Hplayer;"),
    "0x6f1f9010": ("TriggerAddAction", "(Htrigger;C)Htriggeraction;"),
    "0x6f1d03d0": ("FUN_6f1d03d0(player 解析门)", "__thiscall"),
    "0x6f1d1410": ("FUN_6f1d1410(trigger 语境)", "__thiscall"),
    "0x6f1d0dd0": ("FUN_6f1d0dd0(timer 语境)", "__thiscall"),
    "0x6f1cf750": ("FUN_6f1cf750(force 语境)", "__thiscall"),
}

# 门行提取：伪码中与 null/边界判定相关的形态。
GATE_RE = re.compile(r"(==\s*0|!=\s*0|<\s*0x[0-9a-fA-F]+|0x[0-9a-fA-F]+\s*<\s*(param|uVar|iVar|local)|"
                     r"<\s*2\b|FUN_6f1d03d0|FUN_6f1d1410|"
                     r"FUN_6f1d0dd0|FUN_6f1cf750|FUN_6f2651d0|FUN_6f1c3200|0x2b61676c)")


def load_items(path):
    with open(path, encoding="utf-8") as f:
        j = json.load(f)
    out = {}
    for c in j["results"]:
        sc = c["result"]["structuredContent"]
        nr = sc["normalized_result"]
        if isinstance(nr, dict) and "items" in nr:
            for it in nr["items"]:
                out[it["address"]] = it["pseudocode"] or ""
        elif isinstance(nr, str):
            out["asm:" + sc.get("parameters", {}).get("procedure", "?")] = nr
    return out


def gate_lines(pc, limit=14):
    lines = []
    for ln in pc.split("\n"):
        s = ln.strip()
        if GATE_RE.search(s):
            lines.append("    " + s)
    return lines[:limit], len(lines)


def main():
    bodies = {}
    for tag, path in RAW.items():
        bodies.update(load_items(path))

    asm_keys = [k for k in bodies if k.startswith("asm:")]
    L = []
    A = L.append
    A("E-0251 JASS native null 门普查+解释器 null 语义臂补录（2026-11-17 取证窗）——自足摘要")
    A("target: Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
      "（testdata/WarcraftIIIFrozenThrone/Game.dll，开工 Get-FileHash 复核同值；三 raw subject 断言同值）")
    A("桥: 共享热桥 driver 24588（零冷启/零切目标）；3 job（a/b/c）零 isError；"
      "本脚本另对既有 raw out-20261114051519-e0211j-e-interp（E-0211j 在档）定点提取解释器臂=零新投。")
    A("")
    A("§0 产物清单")
    for tag in ("A", "B", "C"):
        with open(RAW[tag], "rb") as f:
            h = hashlib.sha256(f.read()).hexdigest()
        A("  %s=%s sha256=%s" % (tag, RAW[tag], h[:16] + "…"))
    A("  jobs: evidence/jobs/job-e0251-{a-reps(9体),b-census(15体),c-ctxasm(4体+3汇编)}.json")
    A("  evidence_id: a=ev_1c9b749e… b=ev_8517585d… c四体=ev_a9870c89… c汇编三件=ev_ccee564c…/ev_e9d5b488…/ev_d99bc095…")
    A("")

    A("§1 定谳总述（普查三形态+方法学勘误候选）")
    A("  ★M1 __thiscall AGILE 代理解析门（handle 形参 natives 的统一 null 门）：")
    A("    体首条目=`MOV ECX,[EBP+0x8]`（首形参句柄→ECX）→`CALL FUN_6f1d0XXX`→`TEST EAX;JZ`→缺省。")
    A("    解析门体（四名共用，见 §4）：in_ECX==0→返 0；验活 tag *(obj+0xc)==0x2b61676c 且 *(obj+0x20)==0")
    A("    →借出（引用计数+1）返对象指针；否则返 0。null 句柄→解析返 0→native 返缺省（§3 逐体表）。")
    A("    E-0211 增补W 已录 FUN_6f1d03d0「玩家句柄解析器（句柄表+tag 门，失败静默 no-op）」——本窗增量：")
    A("    thiscall 机制汇编定谳+四名共体+门后走向全谱。")
    A("  ★方法学勘误候选（普查伪码判读纪律）：Ghidra 对该族按 __cdecl 渲染，ECX 实参不可见→伪码呈")
    A("    「形参未引用/无参」假象（GetPlayerController/TimerStart/CreateUnit 三体汇编复核实证）。")
    A("    后续窗判读 native 体伪码须先核调用约定，勿以「形参未引用」直接定谳。")
    A("  ★M2 索引比较门（int 形参）：`param > 0xb → return 0`（start loc 索引族 0..11）。")
    A("  ★M3 全局表基门：`DAT_6fbe4238 == 0 → return 0`（表未初始化=值 0 判定，GetStartLocPrio 族）。")
    A("")

    A("§2 逐体门行摘录（机械提取，每体≤14 行）")
    for addr in sorted(CATALOG, key=lambda a: int(a, 16)):
        name, sig = CATALOG[addr]
        pc = bodies.get(addr)
        A("  %s %s %s" % (addr, name, sig))
        if pc is None:
            A("    (体不在本批 raw)")
            continue
        lines, total = gate_lines(pc)
        A("    [门行 %d 行，摘 %d]" % (total, len(lines)))
        L.extend(lines)
    A("")

    A("§3 门后 null 走向全谱（本窗审读定谳；伪码摘录见 §2，汇编三件见 §5）")
    A("  返 0（null 值）: GetStartLocationLoc/X/Y（M2 索引）/GetStartLocPrio(PrioSlot)（M3）/GetPlayerStartLocation{,X,Y}")
    A("    （M1）/GetPlayerSlotState（M1）/TriggerRegister 三族（M1，event 返 0）/TriggerAddAction（M1+M4）/CreateSoundFromLabel（M5）")
    A("  返常量 5: GetPlayerController（M1，汇编 `MOV EAX,5`——mapcontrol 域外哨兵，值语义沿留 N-3）")
    A("  静默 void（EAX 残留=解析门 0）: CreateUnit（返 null unit 句柄）/TimerStart（无操作）/SetPlayerState")
    A("    （state<0x1a 门且非 0x1a 门内值写）/SetPlayerTechMaxAllowed/GetPlayerTechResearched（返 void 体，")
    A("    sig 声 B——Ghidra void 判定与 sig 张力，见 §6 张力②）/ForceAddPlayer（双门 FUN_6f1cf750∧FUN_6f1d03d0）")
    A("    /TriggerEvaluate/TriggerExecute（FUN_6f1d1410 门）")
    A("  直通（无 null 面）: Player(i)——I 索引直传 FUN_6f1c3330（越界行为在其体内=沿留 N-1）+FUN_6f2651d0 幂等句柄")
    A("")

    A("§4 解析门原语同体定谳")
    A("  FUN_6f1d03d0/6f1d1410/6f1d0dd0/6f1cf750 四址批解析：伪码除函数名外逐字节同文（1749B×4，")
    A("  程序化比对 identical-prefix 实证）。实相=共用同一体（入口别名/JMP thunk 或 Ghidra 边界重合），")
    A("  四语境（player/trigger/timer/force）各以其名调用。体级（C 批 raw）：")
    for ln in gate_lines(bodies["0x6f1d03d0"], limit=16)[0]:
        A("  " + ln)
    A("  借出臂：`local_14[1]+=1`（引用计数）→返 local_14；魔数 `*(iVar5+0xc)==0x2b61676c`（LE 6c 67 61 2b）")
    A("  与 `*(iVar6+0x20)==0` 双验活。E-0211W 已录同名门（句柄表+tag 门）互证。")
    A("")

    A("§5 汇编复核三件（C 批，定谳 thiscall 机制）")
    for k in sorted(asm_keys):
        A("  ── %s" % k)
        for ln in bodies[k].split("\n"):
            s = ln.strip()
            if s:
                A("    " + s)
    A("")

    A("§6 sig↔体张力观察（如实登记，归 E-0211 归属窗裁决）")
    A("  ①GetPlayerStartLocation{,X,Y} 原版表 sig 带 (Hplayer;)，体经解析门用 ECX 形参——非张力，")
    A("    thiscall 定谳后自洽（§1）。")
    A("  ②GetPlayerTechResearched sig 返 B（boolean），体伪码 void——Ghidra 返回型判定疑（FUN_6f248ab0")
    A("    返回值流未逐字，沿留 N-6）；同理 TriggerEvaluate sig 返 B 体 void。")
    A("  ③GetStartLocationX/Y 原版表 sig 返 R（real）——原版表（E-0211 刀14 转录）即引擎实况，")
    A("    编组器按 sig 置返回槽型；common.j 声明面未核对（沿留，非本窗裁决面）。")
    A("")

    A("§7 解释器 null 语义臂补录（④ 残留；来源=既有 raw out-20261114051519-e0211j-e-interp-y693.json")
    A("   FUN_6f7f1a20 解释器全文定点提取，零新投；K⑥ 摘要 §3 已录 0x13/0x14/0x0c/0x0e/0x11/0x1a/0x1b，")
    A("   本节补 K⑥ 未录段。槽偏移换算：+0x68=提交域/+0x6c=型域/+0x70=值域（槽基 inst+(idx+2)*0x28）。）")
    A("  0x18 and/0x19 or：`值域==0` 判定组合（and=有 0 则 0/or=全 0 则 0），结果提交型 8；不读型域")
    A("    ——null（值 0）当 false 参与逻辑。")
    A("  0x1c <=/0x1d >=/0x1e </0x1f >：仅按**型域==4（integer）**分整型/浮点两支；无 null 专臂——型 2")
    A("    落浮点支（值 0.0f 参与浮点序比较），结果提交型 8。")
    A("  0x20 加/0x21 减：型域∈{4,5} 门，否则 break 空操作（无提交）；0x20 串拼接支型==6 双 6 才走。")
    A("  0x22 乘：型 4 整乘/型 5 浮乘/否则跳 LAB_6f7f2695=商 0 提交（同 0x24 模 else 臂）。")
    A("  0x23 除：除数型 4 值 0 或型 5 值 0.0（DAT_6fbb81d4）→FUN_6f7e36e0+返 7（除零）；型 2 落 else")
    A("    →iVar15=0（商 0，非错误路径）。")
    A("  0x24 模：除数型==4 且值≠0 才取模；否则值 0（非错误）。")
    A("  0x25 取负：型 4 取负/型 5 翻符号位（^0x80000000）；型 2 空。0x26 非：`值<1`→1/0（值 0→1）。")
    A("  0x27 return：有返回旗标（JassFrame+0xb8）时 `*out=*(inst+0x70)`=**槽 0 值域直读零型检查**——")
    A("    null 槽 0（{2,2,0}）→调用方读值 0（K⑥ §5③ 对合补全：返回型不验）。")
    A("  0x29 跳真：`值域!=0` 才跳；0x2a 跳假：`值域==0` 才跳——均**值域判定不读型**（null=值 0 同 false）。")
    A("  case 2/0x2b 无条件跳转：pc=FUN_6f7f2f00(imm)，不读槽。")
    A("")

    A("§8 普查口径与沿留")
    A("  本窗投递集=melee main 停点后去重 33 名中 handle/code 参数与读侧代表 24 体（批 A 9+批 B 15）+")
    A("  门原语 4 体+汇编 3 件。零新取证引用面：ForceEnumPlayers null 免疫（E-0245 体级）、SetPlayerAlliance")
    A("  双解析静默（E-0245）、TriggerAddAction/注册族订阅带（E-0211P/Q）、幂等句柄 FUN_6f2651d0（E-0211V）、")
    A("  解析门名（E-0211W）。无参构造/无 handle 面（CreateForce/CreateTrigger/CreateTimer/Rect/IsFog*/")
    A("  VersionGet/GetGameSpeed/SetAllItemTypeSlots/SetAllUnitTypeSlots/GetCameraBound 族/GetCameraMargin）")
    A("  未投（sig 筛选无 null 面）。melee 八链传递面 71 名余量沿留（E-0245 沿留清单承接）。")
    A("")
    A("§9 未决（N-1..N-8，如实登记）")
    A("  N-1 FUN_6f1c3330（Player(i) 玩家对象解析）体级未取——越界/null 索引行为沿留。")
    A("  N-2 四原语「同体四名」的入口关系（JMP thunk/别名）未逐址汇编。")
    A("  N-3 GetPlayerController null→返 5 的值语义（mapcontrol 域外哨兵）未逐字。")
    A("  N-4 FUN_6f630f20（CreateUnit 创建核，this=player+0x30 域）体级未取——null 只证到门层。")
    A("  N-5 CreateSoundFromLabel 内层 FUN_6f0516f0 串 intern/句柄域未逐字。")
    A("  N-6 §6 张力②：GetPlayerTechResearched/TriggerEvaluate 返回值流未逐字（sig 返 B 体 void）。")
    A("  N-7 魔数 0x2b61676c（LE \"lga+\"）语义=AGILE 代理类型标签候选未逐字（E-0211W W-④ 句柄表体沿留同域）。")
    A("  N-8 FUN_6f1f0c10（GetStartLocationLoc 的 location 构造）体级未取。")
    A("")
    A("§10 消费契约（写码窗指引，零实现要求）")
    A("  tick_exec/stream_vm 现行 null 实参路径（恒发 b=2→门过→编组透传 0→native 臂自行拒）与本窗全谱")
    A("  一致：引擎侧 handle 类 native 全部 M1 门拒 null→缺省，**无崩溃面无错误路径**——K⑥「码 6 门已过")
    A("  →后续全程安全」的 native 侧闭合。产品各臂现行缺省返回值应按 §3 全谱核对（返 0/返 5/静默 void")
    A("  三类）。")
    A("")

    out = "\n".join(L) + "\n"
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    h = hashlib.sha256(out.encode("utf-8")).hexdigest()
    print("summary=%s sha256=%s lines=%d" % (OUT, h, out.count("\n")))
    return 0


if __name__ == "__main__":
    sys.exit(main())
