# JGAP-EV 纯取证窗任务记录（2026-12-06，对局线）

## 目标

复跑 `native_coverage_audit_e0211`（NATIVE_AUDIT_NAMES=1）取 ArmedReject 拒因直方图，把标着「体未取／未逐／未转录」的拒因面逐句取证＋uc_emu32 真字节对拍，补到可落码。零 crates/ 行为码、零 War3.exe 启动/attach、零 REA job（零桥 capstone＋uc_emu32）。

## 拒因直方图（开工复跑原文）

- 全表 1291＝ArmedOk 1157／ArmedReject 134／TableUnsupported 0／NotInTable 0／Panic 0（common.j 1160＝ArmedOk 1108／ArmedReject 52）——与 HEAD 2b2f28a2 口径同值。
- 本班目标拒因（script_runtime grep 定名）：Q1＝注册链①型门拒×19＋注册链门拒×1（TriggerRegisterTimerEvent）；Q2＝DestroyTrigger／TriggerClearActions 各 1＋vt+0x5c 析构槽×2（RemoveRect/DestroyForce）；Q3＝TimerGetElapsed；Q4＝SetUnitOwner；Q5＝SetBlightLoc；Q6＝RecycleGuardPosition；Q7＝GetTournamentScore；Q8＝SaveGameCache／ReloadGameCachesFromDisk／VersionSupported。
- 范围外（任务书点名不取）：AI 空上下文 82／fire 窗口缺席 11／ctx 槽 3 缺席 1／fire 事件源槽 1／IsUnitIdType arity 1／运行期串堆 3／宿主无存档盘面 3。

## 查库结论（命中即引不重取）

- **Q7 已闭**：e0278.md 增补（2026-11-18 e 批）未决②闭——visitor FUN_6f24d610 体级定谳（[unit+0x5c]&0x40000000 跳过门→累加 FUN_6f66a020+FUN_6f671380+max(0,[[unit+0x1f0]+0x8c])）。本班零新取证；产品拒面待写码窗消费。
- **vt+0x5c 已有 E-0292 定谳**（延迟 PrRelation 请求登记槽非销毁；CTimerWar3/CForce/CRectWar3 继承表在档）——Q2 语义底座。
- **Q1 大半在库**：e0211p-trigger2（21 体注册链五步同构 raw 在库）＋e0251 M（解析器四体）＋e0253 §3（三名值域门＋null→0）＋e0211m（FUN_6f1d1410 失败路径释放返 0）——本班补齐「逐调用站门拒→返回值」表（在库 raw 纯消费＋asm 双通道）。
- e0328 §5（VersionSupported 读体 VER-S1／SaveGame 门面）、e0327 U3（0x6f473a70 荒地迷雾刷写）、e0278 面⑦（SetBlightLoc→6f472160→6f473180）、e0269 补记九（SetUnitOwner→6f67b5b0 形状）、e0231 刀12（timer 五体形状）均已载到哪一步逐处核清。

## 产物（证据 ID 归属）

- `evidence/parsers/probe_jgap_ev_static.py`（91/91）→ `evidence/summaries/jgap-ev-static.txt`（52,156 B，sha256 `73eda1d1a9799fa5…`）；
- `evidence/parsers/probe_jgap_ev_emu.py`（31/31）→ `evidence/summaries/jgap-ev-emu.txt`（3,321 B，sha256 `3a791cfea8dbc1d5…`）；
- 两探针 --write 双跑同哈希＋--check 逐字节一致；uc_emu32 --selftest 10/10 开工先过；Game.dll sha256 `e04d1716…` 班前复核吻合。
- 落档（文末「增补（JGAP-EV）」节）：e0269.md（Q1＋Q4）、e0245.md（Q2）、e0231.md（Q3）、e0278.md（Q5＋Q6）、e0319.md（Q8）＋EVIDENCE 五行增补 token＋TRACKS 三处＋台账 R116 节。

## 定谳摘要

1. **Q1**：注册链型门 21 名门拒全返 0（空事件句柄）——15 显式 xor eax,eax；3 继承形（VariableEvent/TimerEvent/GameStateEvent，EAX=解析器 null 直 ret）；3 区域族（UnitInRange/EnterRegion/LeaveRegion）双解析无短路（FUN_6f1d1410＋FUN_6f1d1550/6f1d12d0 恒双跑）后 join xor；全 21 名门后零写副作用。值域门：e0253 三名已载 inline cmp/jmp→0，其余 raw 在库同构（未逐=不冒充）。
2. **Q2**：DestroyTrigger 12 条／TriggerClearActions 11 条壳体全录（null 静默 void；命中尾跳）；FUN_6f278dc0 清动作链核逐句（+0x44 链、ptr-diff 编码双链、rc 释放对、free 实参序 (node,0x6fb887e8,−2,0) emu 实证、链头清零=deleting-dtor 域承载〔桩建模登记〕）；CTriggerWar3 vt 0x6f975340 slot23=0x6f0385d0 直读＋CGroup vt 0x6f9707b4 slot23=共享体（E-292 未决②半闭；CLocation 三类名探针不命中沿留）。
3. **Q3**：FUN_6f2148d0 全体（两支）＋TimerGetElapsed 入口＋CAgentTimer vt=0x6f95254c（RTTI 链 TD 0x6fb7ab0c→COL 0x6fa6bc80）＋slot4/6/7 三 getter 体；elapsed=timeout−remaining；体内零钳形；时间源=节点 +0xc 间接指针域 +0x40；**软浮点真值修正**：0x6f0528b0 f32 逐段舍入，向量 (0.3,0.7,0.1) 引擎真值 0xBD999998≠朴素 f64 0xBD99999A（落码侧禁 f64 朴素预期）。
4. **Q4**：FUN_6f67b5b0 逐站（ret 0xc=3 栈参；同主快路零副作用；科技树对偶四支；food 域 ±（emu −3/+3 位级）；[player+0x248] 上限维护；本机槽门；终写 [unit+0x58]；**新事实=所有权变更事件键 0xd01a2**〔unit vt+0x10 post {tag 0x6fa4bb2c, key, unit, 旧主, 新主}〕＋vt 虚调站 +0xb4/+0x194/+0x1cc）。
5. **Q5**：FUN_6f473160 非入口（六通道零引用；含入 FUN_6f473110）；FUN_6f473110=blight 域序列化写体（vt 0x6f9adca0 +0x50=SaveGame 环槽20）；FUN_6f473180 唯一 E8 调用者∈FUN_6f472160；0x6f473a70=两核共驱＋tile 核体内 7 站（E-0327 U3 刷写驱动面闭）。
6. **Q6**：RecycleGuardPosition 尾跳 E9 0x6f892d20（站 0x6f1f2992）；FUN_6f893810/FUN_6f6608c0/FUN_6f88e130 三体逐句（[player+0x2d4] 守卫域对掩码、选区旗 or 2 emu、中立招募链）；emu 门极性双例。
7. **Q8**：FUN_6f1da950=单机非录像双门体（定性勘正——非存/读档本体；E8 调用者 7 站）；尾跳真体=FUN_6f2293b0（写，0x454 帧）/FUN_6f226c50=push 1→FUN_6f21a330(1)（读薄转发）；**VersionSupported 表初始化站=FUN_6f029960**（静态可及已取）：写站 0x6f029a37、写门 esi<version、阈值表 [1,2]@0x6fb592c8、sbb/inc emu 四向量；RoC 全不写（表保持 BSS）/TFT 仅 table[0]=1＝版本号<表项数槽位恒不可达。

## 未决项（沿留移交）

- CLocation vt 槽23 直读（名串链不可用——E-292 未决② 余半）。
- FUN_6f278dc0 的 ptr-diff 解链编码精确语义（站级已转录；emu 单节点链未覆盖双节点解链）＋FUN_6f1205ce 深体（deleting-dtor 摘链建模=桩）。
- FUN_6f2148d0 暂停支 FUN_6f215560 出参深体（e0269 补记十 域）；时间源结构 +0x40 域的会话装配站。
- FUN_6f67b5b0 深尾段 callee 深体（FUN_6f653170/FUN_6f66b670/FUN_6f1ccf30 等=依赖接口沿留）。
- FUN_6f473180 tile 核逐式（128/64 格对齐公式语境）；FUN_6f893810 的 FUN_6f89ea30/6f8aa520 深体。
- SaveGameCache 写档体 FUN_6f2293b0 与 FUN_6f21a330 深体＝E-0080/E-0092 逐字节映射（取到哪算哪——大体未逐如实登记）。
- FUN_6f029960 的 Storm 依赖段（FUN_6f313340 结构契约/FUN_6f1206dc 记录查找/FUN_6f0545c0 解析匹配门）——写站算术已 emu 直驱验证，壳段沿留。

## 验证

- 双探针裸跑 91/91＋31/31；--write 双跑同哈希＋--check 逐字节一致（两摘要）。
- evidence_index_format：主树快检＋隔离树权威（git archive 收班 HEAD＋本窗六 blob 叠置，独立 target，testdata Junction）＝5/5（读数见收班节）。
- 审计套件复跑同值（ArmedOk 1157／ArmedReject 134／0/0/0）。
- 全量未跑（多窗口令 2026-12-05）；本窗零 crates/ 触碰。

## 收班

- 提交：**9498a4de**（files changed=13 回读核对：五 e-doc 增补节 12–17 行/档＋EVIDENCE 5 换 5＋TRACKS 3 换 3＋台账 R116 节 8 行＋双探针 568/482 行＋双摘要 1220/56 行＋本任务记录 58 行——零卷入他窗件）；共享文档全走 PATH=BLOBFILE（基 1748120c 守卫过，HEAD 未动直提）；首次 COMMIT-REFUSE＝entries 文件 CRLF 尾污染 4 个盘面路径实参（tr -d '\r' 后重提，无半提交）。
- SKIP-WORKTREE-SYNC 八条「盘面已偏离基点」回执判读＝良性（五 e-doc 盘面=CRLF 检出形＋LF 追加，归一后==新 blob；EVIDENCE/TRACKS 盘面==blob 字节一致实测 True/True——盘面无落后态，后窗按盘面路径提交不会回退）。
- 提交消息 UTF-8 字节核（4652 B 解码无损；GBK 控制台乱码=显示现象）。
- HEAD 前移记录：开工 419061ad→blob 基 1748120c（6b62b54c INPUT-EV3=R115／06dc832b／1748120c 菜单 R114——均零 crates/，隔离树取数基=1748120c）→提交后 9498a4de；台账号=R116（追加前重读末节=R115 核定，提交前终核再过）。
- 隔离树清理：testdata Junction 先摘、`dir /S /AL` 零重解析点核后 rm（配方照 isolated-tree-verify-traps）。
