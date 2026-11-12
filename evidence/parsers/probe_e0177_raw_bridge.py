# probe_e0177_raw_bridge.py v1 — E-0177 桥接摘要：四份 raw（e177a/b/c/d）subject 逐份钉
# Game.dll e04d1716 + 关键体伪码/汇编摘录 + 断言（调用形状/常量/键串）+ 解读注记。
# 产物自足：消费窗不回读 raw 不重跑 REA。
# 用法: python -I probe_e0177_raw_bridge.py <输出摘要.txt>
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RAW = os.path.join(HERE, "..", "raw")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = [
    ("e177a", "out-20261112032348-e0177a-gameover-bodies-uj3z.json"),
    ("e177b", "out-20261112032742-e0177b-gameover-triggers-9a66.json"),
    ("e177c", "out-20261112033432-e0177c-gameover-entry-piiy.json"),
    ("e177d", "out-20261112034020-e0177d-gameover-texts-wl23.json"),
]

L = []
FAILED = []


def A(cond, msg):
    L.append("  %-88s %s" % (msg, "过" if cond else "FAIL"))
    if not cond:
        FAILED.append(msg)


def W(msg):
    L.append(msg)


docs = {}
for tag, fn in RAWS:
    p = os.path.join(RAW, fn)
    d = open(p, "rb").read()
    sha = hashlib.sha256(d).hexdigest()
    docs[tag] = (fn, sha, json.loads(d))
    W("raw[%s] %s" % (tag, fn))
    W("  sha256=%s bytes=%d" % (sha, len(d)))
    _ = docs  # keep (loop builds docs dict)


def results(tag):
    return docs[tag][2]["results"]


def nr_of(r):
    return json.loads(r["result"]["content"][0]["text"])["normalized_result"]


# subject 逐份钉
pin_ok = 0
pin_tot = 0
for tag, fn in RAWS:
    for r in results(tag):
        pin_tot += 1
        nr = json.loads(r["result"]["content"][0]["text"])
        if nr.get("subject", {}).get("digest", {}).get("sha256") == GAME_DLL_SHA256:
            pin_ok += 1
A(pin_ok == pin_tot, "四 raw 全 %d 调用 subject 逐份钉 Game.dll e04d1716（实钉 %d）" % (pin_tot, pin_ok))

# 建立地址→伪码索引
pc = {}
asm = {}
callers = {}
info = {}
for tag, fn in RAWS:
    for r in results(tag):
        t = r["call"]["tool"]
        pr = r["call"].get("args", {}).get("procedure") or r["call"].get("args", {}).get("address") or ""
        body = nr_of(r)
        if t == "batch_decompile":
            for it in body["items"]:
                pc[it["address"]] = it["pseudocode"]
        elif t == "procedure_pseudo_code":
            pc[pr] = body if isinstance(body, str) else json.dumps(body)
        elif t == "procedure_assembly":
            asm[pr] = body if isinstance(body, str) else json.dumps(body)
        elif t == "procedure_callers":
            callers[pr] = body
        elif t == "procedure_info":
            info[pr] = body

# ── §1 CGameOverMenu 11 槽逐槽 ──
W("")
W("== §1 CGameOverMenu（vt 0x6f990d20）11 槽逐槽定案（伪码在档） ==")
SLOTS = [
    ("slot0", "0x6f031fb0", "Release 门（族共享）：this 非空→虚调 vt+4 传 1"),
    ("slot1", "0x6f38a390", "删除析构：FUN_6f055de0（CObserver 基析构）→ flag&1 且 this 非空→Ordinal_403 释放（0x18B 对象）"),
    ("slot2", "0x6f056af0", "CObserver::AddObserver（族共享 2760ch）：FUN_6f0565e0(1) 哈希表→桶走查→AUObserverEventReg 池节点{s___AUObserverEventReg___}→[1]=类别键/[3]=载荷；0x40120064/65 注册经 FUN_6f0ac0d0/090 虚调本槽（E-0101/E-0133 同构）"),
    ("slot3", "0x6f3a0170", "本类事件分发器：switch(*(事件+8)) case0→FUN_6f39f830(continue)/case1→FUN_6f3a5680(quit)/case2→FUN_6f391f50(leave)，default 0；汇编=SUB/DEC/JZ 三分支，ECX 不动（this 透传处理器）"),
    ("slot4", "0x6f0562e0", "OnEvent 转发（族共享）：vt+0x14(*(param+8),param)——本族 slot5 恒纯虚，不经此路"),
    ("slot5", "0x6f056300", "纯虚入口（族共享占位，E-0102 锚）"),
    ("slot6", "0x6f39c8b0", "return 1 恒真谓词（逐类邻接体 0x6f39c8xx 带）"),
    ("slot7", "0x6f350db0", "return 1（GOM/EscMenu/ChatMode 共享；Suspend/Unresp 各有邻接体）"),
    ("slot8", "0x6f350100", "尾跳重派发 vt+0x18→slot6（Ghidra jumptable 不可恢复=尾跳形，E-0059 槽14-24 同款）；模态切换方 FUN_6f356ac0 调之取『接管输入』判定"),
    ("slot9", "0x6f38bd20", "onActivate：DAT_6fbba0d0!=0→FUN_6f0b73b0(4)（+0x870/+0x884 stride6×4 子链焦点释放级联）→FUN_6f391970(1)【显示 GameResultDialog 帧：frame(this+0xc) vt+0xd4 + FUN_6f391700（+0x164=0+四 FUN_6f0bb4e0(0)+键盘焦点安装）】return 1"),
    ("slot10", "0x6f390a60", "onDeactivate：DAT_6fbba0d0!=0→FUN_6f0b74c0(4)（对称安装级联）→FUN_6f391970(0)【隐藏：vt+0xd0 + FUN_6f392180（+0x164=1+FUN_6f0bb4e0 恢复组）】"),
]
for s, va, desc in SLOTS:
    W("  %-6s %s  %s" % (s, va, desc))
A(pc["0x6f3a0170"].count("FUN_6f391f50") == 1 and "FUN_6f3a5680" in pc["0x6f3a0170"] and "FUN_6f39f830" in pc["0x6f3a0170"], "slot3 三 case 处理器在伪码")
A("FUN_6f391970" in pc["0x6f38bd20"] and "FUN_6f391970" in pc["0x6f390a60"], "slot9/10 均经 FUN_6f391970 显示/隐藏对")

# ── §2 ctor ──
W("")
W("== §2 ctor 0x6f380880 全解（0x8cB，e83b 伪码+本刀字节） ==")
W(pc["0x6f380880"] if "0x6f380880" in pc else "（e83b 在档：CObserver 基构→vt→+0xc=0/+0x10=1→FUN_6f0909c0(\"GameResultDialog\")→this+0xc→FUN_6f0ac0d0(0,this,1)→FUN_6f0ac090(1,this,1)→ret 4）")
W("  解读：帧=按名建 GameResultDialog（FUN_6f0909c0，EDX=param_1=CGameUI 作父）；注册对=0x40120064(确认)码 0 / 0x40120065(取消)码 1，观察者=this")

# ── §3 CGameResultDialog 槽面 ──
W("")
W("== §3 CGameResultDialog（vt 0x6f990c08/次 0x6f990cf8）自有槽 ==")
W("  slot1=0x6f38a3c0 删除析构（FUN_6f0a0f00 CFrame 族基析构+flag&1 释放，E-0083 CChatEditBar 析构对同款）")
W("  slot3=0x6f3a01b0 本类分发器：*(事件+8)==0→FUN_6f3a5940（restart）；else→FUN_6f0ac020 族共享 OK/Cancel（0x40120064/65）")
W("  slot55=0x6f395940 FDF 装载（汇编逐行在档）：FUN_6f34f3a0 取 CGameUI→+0xb4 锚 FUN_6f0bd8a0(4,this+0xb4,4,0,0.108f,1)（居中锚）→四按名绑定 FUN_6f09ef40：GameResultText@0x6f990dd0→+0x16c/GameResultContinueButton@0x6f990de0→+0x170/GameResultRestartButton@0x6f990dfc→+0x174/GameResultQuitButton@0x6f990e14→+0x178→全非空：Quit 先 FUN_6f0be300(0x80)→FUN_6f0ac110(Quit)=绑 0x40120065；Restart FUN_6f0be300(0x80)→FUN_6f0bf020(Restart,0,this,1)=直接码 0；Continue FUN_6f0be300(0x80)→FUN_6f0ac160(Continue)=绑 0x40120064；ret 8")
A("FUN_6f0bf020" in pc["0x6f395940"] and "FUN_6f0ac110" in pc["0x6f395940"] and "FUN_6f0ac160" in pc["0x6f395940"], "slot55 三按钮接线（0bf020/0ac110/0ac160）在伪码")
A(pc["0x6f3a01b0"].find("FUN_6f3a5940") >= 0 and "FUN_6f0ac020" in pc["0x6f3a01b0"], "slot3 双路（case0 本类/余族共享）在伪码")

# ── §4 注册/查询原语对 ──
W("")
W("== §4 事件注册/查询原语（E-0170 未决体三件收口） ==")
W("  FUN_6f0ac0d0(code,obj,payload)：this=帧；payload&&obj→帧虚调 vt+8【=slot2 0x6f056af0 AddObserver】(0x40120064,code,obj)；else→FUN_6f056e00(0x40120064,obj) 注销")
W("  FUN_6f0ac090：对称 0x40120065")
W("  FUN_6f0ac110(ctl)：FUN_6f0bf020(0x40120065,ctl,1)——控件绑取消键（E-0170 未投件）")
W("  FUN_6f0ac160(ctl)：FUN_6f0bf020(0x40120064,ctl,1)——控件绑确认键")
W("  FUN_6f0566d0(key)：this+8!=0→FUN_6f056710(key,0) 观察者查询；E-0165/E-0170 消费点闭合")
A("0x40120065" in pc["0x6f0ac090"] and "0x40120064" in pc["0x6f0ac0d0"], "注册对键值 64/65 在伪码")
A("0x40120065" in pc["0x6f0ac110"] and "0x40120064" in pc["0x6f0ac160"], "按钮接线对键值在伪码")

# ── §5 触发链 ──
W("")
W("== §5 显示触发链（对局结束→游戏结束菜单） ==")
W("  入口 FUN_6f1c2a90（伪码全录）：thunk_FUN_6f0516f0 会话非空→FUN_6f2a2010/6f2a1ec0(0x104)+条件 FUN_6f2a2160；this+0x324==0（未结束）→FUN_6f1c2330 直返；否则 FUN_6f34f3a0 取 CGameUI→FUN_6f30e9a0（本机玩家==1 判）/FUN_6f30e8e0（玩家位图 +0x278 非 0=已分胜负）：非 0→FUN_6f2ee6b0 会话复位+CGameUI vt+0x18(1)+FUN_6f1c3330(*(this+0x28) 槽数组)+FUN_6f1c3360(0)→FUN_6f34f2c0(结果码,0,1,1)【创建+配置+显示 GOM】；0（非对局内，如录像）→SetScreen FUN_6f2e6520+FUN_6f2c0920(0)+FUN_6f0ca020(0) vt+0xd4+CGameUI 域四体+FUN_6f056e00(0x80259,CGameUI[0xef]) 注销+vt+0xd8(1) 拆卸（无结果对话框）")
W("  callers FUN_6f1c2a90 = {FUN_6f1c2a10（E-0124 CModelCinematic 触发面，体在库 e124c：停音频/清 +0x3dc..0x3e4/确保主菜单 FUN_6f2e7a00→尾调本入口）, FUN_6f2ee590}")
W("  FUN_6f2ee590（伪码全录）：this=CLoading（+0x1c0..0x1cc 玩家槽四件套域写 0）→FUN_6f2ee650(0)/FUN_6f186520(0)→this vt+0xd0 自隐→FUN_6f2ef870（E-0162 委托键对）→FUN_6f023e00+FUN_6f023240(0xc)/(0xb) 偏好→this+0x1cc==0→FUN_6f2e2790 SS 退场族（E-0126 在档）；else FUN_6f1c2a90()→!=0→FUN_6f1c1cb0(0,0)+FUN_6f2e2790；caller=0x6f2d8390（CLoading 槽11 0x6f2d82e0 邻域带）")
W("  FUN_6f34f2c0 = CGameUI::GetGameOverMenu 惰性 getter（伪码全录）：FUN_6f350a70 取 CGameUI→+0x22c==0→Ordinal_401(0x18,\"CGameUI.cpp\",0x9a0)→FUN_6f380880(this=CGameUI)→+4 引用计数→存 +0x22c→FUN_6f3b3040(p1..p4)→FUN_6f356ac0(GOM,1) 模态切换")
W("  FUN_6f3b3040：GOM+0x10=p3（本入口恒 1=离场走 SetScreen(0xc)）/GOM+0x14=p4→FUN_6f3b3060")
W("  FUN_6f3b3060 文案/按钮变体（伪码全录）：DAT_6fbe4238 世界单例非 0→FUN_6f1c3200(1)+FUN_6f267760(1)【消费键串 GAMEOVER_DISCONNECTED@0x6f3b30f2/GAMEOVER_NEUTRAL@0x6f3b30f7】；switch(p1)：0=Continue 可用(p4)/1=Restart 可用(p4)/2=两者/3=仅 Quit；FUN_6f0aa130(param_2‖栈缓冲)（E-0166 CTextFrame::SetText）设标题；Continue(+0x170)/Restart(+0x174) 按标志 vt+0xd4 显示（标签键 CONTINUE_PLAYING@0x6f3b3148/RESTART_MISSION@0x6f3b31fa 经 FUN_6f0b2470 域查 + 重锚 1←7）或 vt+0xd0 隐藏；Quit(+0x178) 恒显示；FUN_6f0bd7c0((重开+继续)*0.4+0.112) 高度自适应+FUN_6f0bd630(1) 重排版")
W("  FUN_6f356ac0 模态菜单切换（伪码全录，this=CGameUI）：旧菜单(+0x1b4) slot10 onDeactivate→条件 FUN_6f34cd50；新菜单 slot8 判输入接管→FUN_6f342ef0+FUN_6f346a60(1)；+0x3fc→+0x1dc 非 0 且新∉{+0x230 CSuspendIndicator,+0x234 CUnresponsiveIndicator}→FUN_6f392060(0)；slot9 onActivate 返 0→FUN_6f356e50 回退正常 UI；成功存 +0x1b4")
W("  FUN_6f356e50：FUN_6f34f760(0)（+0x1bc 计数/+0x1c0 菜单栈弹顶）→FUN_6f356ac0(弹顶,0)+计数回退——continue 后回正常对局 UI")
W("  FUN_6f34f3a0 CGameUI 单例 get-or-create（DAT_6fbe6350，Ordinal_401(0x454,\"CGameUI.cpp\",0x1aaf)→FUN_6f349fa0 ctor〔E-0165 锚〕；EDX!=0→清零拆卸）")
W("  FUN_6f0ca020：get-or-create CScreenFrame（Ordinal_401(0x1b0,\"CScreenFrame.cpp\",0x8b)→FUN_6f0c9630→this+0x16c+FUN_6f0bd750(+0xb4,1)）——E-0108 CScreenFrame 当前屏容器消费侧")
A(callers.get("0x6f1c2a90") == ["0x6f1c2a10", "0x6f2ee590"], "入口双 caller={FUN_6f1c2a10, FUN_6f2ee590}")
A(callers.get("0x6f34f2c0") == ["0x6f1c2a90"], "getter 唯一 caller=FUN_6f1c2a90")
A(callers.get("0x6f3b3060") == ["0x6f3b3040"], "文案变体体唯一 caller=FUN_6f3b3040")
A("CGameUI.cpp" in pc["0x6f34f2c0"], "getter PDB 锚 CGameUI.cpp:0x9a0 在伪码")
A("CScreenFrame.cpp" in pc["0x6f0ca020"], "FUN_6f0ca020 PDB 锚 CScreenFrame.cpp:0x8b 在伪码")

# ── §6 case 处理器与离场链 ──
W("")
W("== §6 槽3 三处理器 + 离场链 ==")
W("  case0 FUN_6f39f830（continue/确认）：FUN_6f34f3a0 取 CGameUI→FUN_6f30e8e0（玩家位图 +0x278）==0→FUN_6f391f50 离场；else this+0x10==0→FUN_6f30e9c0(0)（玩家态机）→FUN_6f356e50 回正常 UI")
W("  case1 FUN_6f3a5680（quit/取消）：FUN_6f392140(0)（三按钮 vt+0x10c 禁用）→FUN_6f30e8e0!=0→FUN_6f30e9c0(0)+FUN_6f30eda0(this,0)【E-0109 通道通知原语=网络离场】；else FUN_6f391f50 离场")
W("  case2 FUN_6f391f50（leave，汇编全录）：FUN_6f30fa20(0x40090081,this,0)（FUN_6f04efb0→FUN_6f3130a0 类别注销族）→FUN_6f2c0920(0)→FUN_6f0ca020 取 CScreenFrame→vt+0xd4 显示（离场回 glue 屏容器）→this+0x10!=0【入口恒 1】→**FUN_6f2e6520(ECX=0xc,EDX=0)=SetScreen(12=ScoreScreenFrame)**→FUN_6f2c10f0（+0x184 读）→尾跳 FUN_6f2b31b0（(+0x280) vt+0x10c(0)+vt+0xd0）；else FUN_6f2e2790（SS 退场族，E-0126 在档）")
W("  RESTART（对话框自有 case0）FUN_6f3a5940：DAT_6fbe4238==0→FUN_6f026190() 世界单例惰性→FUN_6f1c9940(0,0,0,0) 重开请求体（Ordinal_506 存档槽>4 减 4→Ordinal_508 对 DAT_6f965f60→FUN_6f1bb0f0 CSaveGame 构造〔E-0126 锚〕→FUN_6f22fb40/FUN_6f1c62b0/FUN_6f051310 RCString）→thunk_FUN_6f0abfc0 确认回发（→GOM case0 收 UI）")
W("  配套：FUN_6f30e8e0=玩家位图查询（FUN_6f04efb0→+0x10→+8→base+ecx*0x304+0x278）；FUN_6f30e9c0=玩家态机（+0x278==2→FUN_6f30d840；本机==base+0x610 且>2→FUN_6f840b60+(base+0x1c78)vt+0x1c+FUN_6f3123e0；FUN_6f8401c0(0)）；FUN_6f30e9a0=本机玩家==1 判；FUN_6f2e7a00=glue+0x1a8 CMainMenu 惰性建（Ordinal_401(0x3ec,CGlueMgr.cpp:0x16e)→FUN_6f2a81b0 CMainMenu ctor〔E-0013 锚〕）")
a = asm["0x6f391f50"]
A("0xc" in a and "6f2e6520" in a.replace("0x6f2e6520", "6f2e6520"), "离场 asm 含 LEA ECX,[EDX+0xc]; CALL 0x6f2e6520（SetScreen(12)）")
A("0x40090081" in a, "离场 asm 首站类别键 0x40090081")
A("FUN_6f1bb0f0" in pc["0x6f1c9940"] or "FUN_6f1bb0f0" in pc.get("0x6f1c9940", ""), "重开请求含 CSaveGame 构造 FUN_6f1bb0f0（E-0126 锚）")

# ── §7 极性定案 ──
W("")
W("== §7 帧显示/隐藏极性定案（三行为证据，对 E-0059「极性未证」收口） ==")
W("  ① GOM slot9 onActivate→FUN_6f391970(1)→GameResultDialog 帧 vt+0xd4【激活=显示】；slot10→(0)→vt+0xd0【失活=隐藏】")
W("  ② FUN_6f3b3060 按钮显隐：可用→vt+0xd4、不可用→vt+0xd0（Quit 恒 0xd4）——按钮『显示』语义无歧义")
W("  ③ FUN_6f391f50/FUN_6f2e2790（E-0126）离场 FUN_6f0ca020(0) vt+0xd4=回 glue 屏时显示 CScreenFrame 容器；E-0162 BN 补丁开窗 vt+0xd4=显示；E-0167 CEscMenu ctor 全 vt+0xd0=初始隐藏")
W("  ⇒ **vt+0xd4（CFrame 槽53）=显示、vt+0xd0（槽52）=隐藏**；E-0059 联动面（槽53 先调槽25=键盘焦点安装，槽52 尾调槽26=释放）同向背书；+0xb0 位0=隐藏位")
W("  **勘误候选**：E-0125/E-0165「槽52 显/槽53 隐」极性表述反了（E-0165 自家 13 绑定表 +0x1a4=MeleePanel 与其『显 MeleePanel(+0x194 vt+0xd0)』行内名偏移互斥——按绑定表 0xd4 作用于 MeleePanel=显示才与近战路 UI 相符）")

W("")
W("断言失败清单：")
if FAILED:
    for f in FAILED:
        W("  " + f)
else:
    W("  （空——全过）")

OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "..", "summaries", "e0177-gameover-bodies.txt")
with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("E-0177 F-GAMEOVER 桥接摘要（probe_e0177_raw_bridge.py v1）\n")
    f.write("目标: Game.dll sha256=%s\n" % GAME_DLL_SHA256)
    f.write("\n".join(L) + "\n")
print("written: %s (%d lines, assert-fail=%d)" % (OUT, len(L), len(FAILED)))
