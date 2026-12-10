# GAME-TICK-W 对局线整合消费写码窗任务记录（R228，2026-12-10 开窗／12-11 收刀；R226 撞号让号——见尾节存证）

## 目标

WSIM-W（R222，8610e139）缺席登记的整合窗面消费：①world_events GAME_TICK 表按 WS10 七队列全景重排（逐队列产品建模完备性核对，缺的队列/走查宿主按证据补建模）；②族2/3 派发执行域接线（Relation main/Behavior main 走查与派发在产品 tick 链的执行位，WS3_FIRE_CHAIN 有序表为蓝图）；③族4 fire 执行域接线（prmaps_patrol 转录核进 GAME_TICK 链，触发=一次性变更旗位图）；④CAgentTimerEvent 2 槽表等沿留面产品侧取舍登记。**班中补令（AI-REDRESS-W R224，0dccc5d9 落库）**：TIMER 两红修复纳入本刀（候选 A/B 按引擎真值选形），验收增补＝battle_ai_drive_e0330 21/21＋TIMER 域 pinned 四套件定向全绿。

## 开工对账

- 必读：AGENTS.md／docs/PROJECT.md／docs/EVIDENCE.md／docs/TRACKS.md／docs/tracks/tr-battle.md／docs/CONVENTIONS.md／docs/COLLABORATION.md 已读；基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a`。
- 查库命中即引：E-0231 增补（WSIM-EV R219）§WS1–WS5＋（WSIM-EV2 R220）§WS6–WS8＋（WSIM-EV3 R221）§WS9–WS11＋WSIM-W 消费注记（R222）；E-0250 队列表（类型#1=0x6f0325e0/0x6f036f10/0x6f037140＝族3 对 mgr+0xbc/+0x110；类型#2=族2 对 mgr+0x14/+0x68；C7 驱动归属注记）；E-0267 §5（CProximityMap 空间系统＝CSiRequest 族、区域挂接 [region+0x20]）；E-0330 增补三（AI Sleep 分块 R96 fmod 核）＋e0330.md 先存红裁决节（R224）。零新 REA job、零新 E-ID。
- 台账号位：实读末节=R225（CAM-W 已落库；任务书预期 R225 在途错开，实读 CAM-W 已取 225）→ **本窗预取 R226**（「实读有变按实读顺延」；后因 CAM-EV2 先落保号 R226 让号改 R228——见尾节存证）。AI-REDRESS-W 实为 R224 已落库（0dccc5d9）。

## 七队列差距清单（WS10_QUEUE_WALK_HOSTS 逐队列×产品建模完备性，R228 对账结论）

| # | 队列 | 槽 | 走查宿主 | R222 后产品现状 | R228 处置 |
|---|---|---|---|---|---|
| 1 | Agile/Timer Dispatch/Queue（族1 main） | mgr+0x40 | GameTick 门体 FUN_6f02efc0 | TimerDomain families[0]＋execute_family1_fire 真执行（jass-tick-execution 行 Closed）；WS7/WS9 订阅 23 站全落本域 | 承载齐备；候选 A 收割窗执行落码（见补令节）→ panorama 行0 Closed |
| 2 | Agile/Timer Dispatch/Queue (l)（族1 l） | mgr+0x44 | AsyncIdle 泵 FUN_6f02eef0（双趟 0x6f02ef20/ef82） | (l) 队状态**缺席**（宿主A 299 分块循环 F4 全形在档） | 缺席登记（panorama 行1 Pending） |
| 3 | Ipse/Relation Dispatch/Queue（族2 main） | +0x14 | GameTick 门体 | TimerDomain families[1] 形状级；fire=vt+0x48 槽18（CBhPoBehavior ret4 空桩／CBhPoProjectile 真体＝单源 motion_dispatch） | 执行位边 FamilyDispatch 接线＋委托登记（行2 Pending） |
| 4 | Ipse/Relation Dispatch/Queue (l) | +0x68 | 泵＋重建体 FUN_6f035f30 冲刷（双趟 0x6f036056/087） | 缺席 | 缺席登记（行3 Pending） |
| 5 | Ipse/Behavior Dispatch/Queue（族3 main） | +0xbc | GameTick 门体 | TimerDomain families[2] 形状级＋E-0250 类型#1 comp 队列单队列承载（motion chain；mgr+0xbc 门体驱动/mgr+0x110 泵驱动，bit31 队选位） | 执行位边＋委托单源 motion chain drive（行4 Pending） |
| 6 | Ipse/Behavior Dispatch/Queue (l) | +0x110 | 泵＋重建冲刷（双趟 0x6f0360b8/0ec） | 泵面已承载（motion_due_batch→ChainHostBridge.drive＝C7）；重建冲刷无产品宿主 | 重建冲刷缺席登记（行5 Pending） |
| 7 | Ipse/PrMaps Optimizer/Queue（族4） | +0x164 | GameTick 门体 | TimerDomain families[3] 形状级＋prmaps_patrol 转录核（R222 C4，零执行域接线） | **真执行接线**：TickExecCore.prmaps_patrol 进 on_game_tick（行6 Closed） |

## 补令消化：TIMER 两红修复（AI-REDRESS-W R224 移交）

**选形定谳＝候选 A（handler 收割窗内执行）＋GameTick 车道供给引擎真值形修正**，两形均为引擎真值锚定：

1. **候选 A**（R224 候选；TIMER-EV2 ②「收割体在 fire 体回调内即时重装填——同收割可重弹」emu 形＋R224 裁决原文「引擎真值下缝不存在（handler 同收割内执行→重排被重基平移）」）：`TimerDomain::step_family_with_exec`（单源=step_family_impl 重构，step_family/step_family_with_dt 委托零行为变化）；tick_exec on_game_tick 族1 handler 经活核/活堆/会话域 mem::take 换入临时 TickExecDomain、每弹收割回调执行 execute_family1_fire、返回即换出（状态零漂移）；per-fire 堆钟等位（emu E3「fire 窗堆钟=被弹节点 due」）=回调窗内 now_040=fire.due、窗后还原步进核值。W3「收集先于执行」建模分歧就此翻案（R224 明令授权）。
2. **供给修正**（TIMER-EV4 G1 引擎真值：`[堆+0x48]`=**固定 300.0f 纪元回绕周期**——CRT 0x6f001bf0 初装＋值源维护四微壳 `.reloc` 六通道全零死模板=运行期零写方；新常量 `tick_consumers::EPOCH_WRAP_PERIOD`=300.0f，位型 join VALUE_SOURCE_INIT_BITS）：on_game_tick 步进值源改传纪元周期常量、dt=now−上次读数（GameTick 载荷同域秒差分）⇒ 推进支只在族钟真跨 300.0f 纪元时走，**子 300 场景=空转支纯推进（TIMER-EV2 ② 空转支弹出基=cand 引擎真值沿守），族钟/dues 恒绝对域、零重基**。旧「值源=推进读数」供给把首 tick 判成推进支（`src<=cand` 恒等式成立）＝重基逐 tick 平移族钟至相对域——与 AI 重排绝对域 due（`arm`＝soft_add(family_now, step)，E-0330 G2⑤）和空转支 cand 基三者相撞＝R224 三因子根源。fire 时刻与旧供给逐点等价（子 300 场景旧模型相对域滞后=一致滞后，到点时刻相同）；差异仅在真跨纪元帧的重基侧＝引擎形。
3. **两红机械推演**（修复后逐 tick）：red1（250.5s 链）tick(120) 空转支 T=120 pops due=120 → in-collect handler 重排 due=soft_add(120,120)=240（绝对域入绝对域堆）→ tick(240) 空转支 cand=240 pops → handler now=max(family_now,240)=240 → 余量段 due=soft_add(240,10.5000114)=250.5 ✓（测试 plan.due==250.5 断言）→ tick(250.5) pops → AiThread Fire → runs=2 ✓。red2（120 整倍数）tick(120) pops → tail=+0.0→微段 due=soft_add(120,0.0001)=120.0001 → tick(120.0001) pops → Fire ✓ runs=2 ✓。
4. **wrap 场景沿留照登**（补令明令）：300s 纪元回绕 tick 的 handler 窗重排引擎真值形（EMU EM2 对拍面）＝沿留——候选 A 下 exec 内重排节点被同支重基平移的机制已落码（g7 重基平移支对拍），wrap tick 的 handler 窗时钟读数引擎值未 emu 对拍＝沿留。

## 实现范围

- **C1 world_events GAME_TICK 表重排**：world-simulation-body 行 chain 重写（WS10 四主队身份/门体 lea 序/WS3_FIRE_CHAIN 有序表/四族 fire 执行位/300.0f 纪元周期/(l) 三队与重建冲刷走查宿主/WS7-WS9 订阅闭网——tick_runtime_e0231 既钉 token「FUN_6f34d430」「6f037050」沿守）；新 `seven_queue_panorama()`＋`QueuePanoramaRow`（队列身份三列=WS10_QUEUE_WALK_HOSTS const join 零复制＋产品承载/执行位/完备性三列）；ASYNC_IDLE idle-observers 行 chain 升级（三 (l) 队全景＋FUN_6f035f30 重建冲刷＋缺席登记指引）。
- **C2 族2/3 派发执行位**：`FamilyDispatchLane`/`FamilyDispatchShape`/`family_dispatch_lane()`（WS3_FIRE_CHAIN×WS10_QUEUE_WALK_HOSTS×WS10_MAIN_QUEUE_ROW_BY_FAMILY 三表 const join 零复制；族1=None=分立 DispatchStation 面）；FireExecRecord 增 `lane`/`patrol` 两字段；族2/3 fire=TimerFire 边＋FamilyDispatch 边（walk/step/fire/队列身份逐字段）＋**委托登记零执行**（vt48 体单源=motion_dispatch::vt48_dispatch，comp 队列状态在 motion chain——本域零伪造）。
- **C3 族4 fire 执行域**：TickExecCore 增 `prmaps_patrol: PrMapsPatrol`＋`prmaps_entities: PatrolEntities`；族4 fire=直调形真执行 dispatch_dirty_tiles（每 fire 一趟；旗清后同 tick 后续族4 fire=空趟＝WS8 形）；journal 三边 `FamilyDispatch`/`Family4Patrol`/`Family4PatrolRejected`（拒=位图保持=该批未消费，后续 fire 可再消费）；显式输入面 `prmaps_mark_dirty_tile`（组/位置位；E-0267 注册侧写方沿留）。
- **C4 沿留取舍登记**：subscription.rs `PRODUCT_RETENTION_FACES` 四件（CAgentTimerEvent 2 槽表＝不建模记录对象（JASS timer 面=TimerObject+TimerExtRecord 承载已足）／CAgentTimerEvent 寄存器中转装填形＝不建模／FUN_6f03e790 &mgr+0x40 读面＝不建模（WS11 运动域判定，E-0250 域）／CBhPoBehavior comp 惰建包装器＝不建模（WS8 负结论））；CAGENT_TIMER_EVENT_VTABLE 注记升级；world_sim_sub/mod.rs 移交注记消化改写。
- **注释时效回写（零行为）**：ScriptTickSummary.other_family_fires（tick_runtime.rs——形状车道 supply 未动，零可观察差异）。
- **新测试**：battle_wsimsub_e0231 G 节九件（g1 表重排/panorama join、g2 ASYNC (l) 注记、g3 lane join、g4 族2/3 执行位边+零伪造、g5 族4 真执行一次性旗、g5b 结构化拒旗保持、g6 取舍四件、g7 候选 A 收割窗三支对拍、g8 纪元周期位型 join）。

## 锚更新三件（pinned 套件，随供给形平移——逐件机械推导）

1. `jass_tick_exec` timer_fire_window_clock_is_due_e0231(:2316)：窗后族钟锚 `soft_add(0,dt)`→`soft_add(0.03,dt)`（旧供给首帧推进支回绕 carry=0→引擎真值形帧1 尾 0.03 绝对域沿守；断言语义「窗后=步进核尾值 cand（收割恢复形）」不变，soft_add 截断式机械对拍）。
2. `jass_tick_exec` timer_ev3_execute_arms_registration_e0231(:3064)：child due 锚 `soft_add(120,eps)`→`soft_add(240,eps)`（旧相对域（重基平移产物）→绝对域（零重基）；测试注释帧序重推导——层 due 240/重臂 240/child 240+eps；场景机制断言（延展早退/直发序/写站句柄 t2/帧4 堆空）全数沿守不变）。
3. `trigger_journal` kind() op 名表：补 FamilyDispatch/Family4Patrol/Family4PatrolRejected 三臂（新 journal op 非穷尽 match 编译面——加法臂，既有臂零触碰）。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕；TMP/TEMP 重定向 .local/gametick-w-tmp 子目录＝在档 TEMP 根写拦截配方）

- **补令验收**：battle_ai_drive_e0330 **21/21**（两红 long_sleep_splits_into_chunks_then_remainder／integer_multiple_sleep_takes_micro_segment_before_wake 转绿）。
- **TIMER pinned 四套件**：jass_tick_exec 40/40（两锚更新后）／tick_runtime 33/33／save_restore_p2 8/8／trigger_journal 5/5（三臂补后）。
- **本窗定向**：battle_wsimsub_e0231 **37/37**（28 既有＋9 新 G 节）。
- **同域 10 套件**：battle_state 11／world_entry 10／motion_truth 19／motion_wire 6／motion_mapdomain 11／world_entry_fxhost 27／world_entry_frame_host_gate 13／（tick_runtime/jass_tick_exec/save_restore 见上）——全绿。
- **扩展安全集**：entry_cmdqueue 5／runtime_assembly 4／world_entry_script 8／input_stamped_tickread 11／worldclock 13／worldstart 10／evidence_index_format 6——全绿。
- `cargo check -p war3 --lib` EXIT=0（30 告警全既有面，无一涉本窗触及件）。
- 触及 13 件 rustfmt --check 幂等（tick_exec.rs/runtime.rs 曾被 rustfmt 翻 LF——按行尾守卫配方还原纯 CRLF 后 --check 复核过，如实记录）。
- 行尾守恒：CRLF 八件（anchors/tick_consumers mod/tick_exec/runtime/journal/state＋jass/trigger_journal 测试件）＋LF 七件（tick_runtime/world_events/world_sim_sub mod/subscription/wsimsub 套件/台账/任务记录）——逐件 python 计数复核。

## 缺席面／沿留移交

1. 三 (l) 队（族1(l)/族2(l)/族3(l)）产品承载＝缺席登记（panorama 行1/3/5 Pending）——泵走查域可执行模型=后续窗。
2. 重建体 FUN_6f035f30 冲刷执行域＝缺席登记（行5 execution 注记）。
3. 族2/3 vt48 真体（CBhPoProjectile）执行对接：单源 motion_dispatch 已在 motion chain 泵面执行（E-0250 域）；GameTick 门体序位 lane 已登记，comp 入队链（订阅 comp 创建链＝WS8 惰建面沿留）未接线。
4. E-0267 注册侧（变更旗写方 rect→空间写）＝沿留；产品侧显式输入面 prmaps_mark_dirty_tile 已开。
5. wrap 场景（300s 纪元回绕）handler 窗重排引擎真值形（EMU EM2 对拍）＝沿留（补令明令）。
6. TimerCreate 注册带（WS1 23 站中音效/ability/buff/商店四带宿主对象域）＝沿留维持（subscription 落族闭网在档，产品对象域未建模）。
7. 勘正候选（归 E-0250 域窗，本窗零触碰 motion 文件）：world_runtime/motion_chain/drive.rs 模块头注记「walker 弹出到期（FUN_6f036fb0）」与 E-0250 队列表类型#1（族3=步进 0x6f036f10）不符——WS3 消歧前的旧读法，注释级。
8. tick_runtime 形状车道（script_game_tick 不在场支）supply＝旧 wrapper（step_family 推进读数供给）——形状域零 fire 零重基可观察差异，未改（单例纪律：执行域在场时形状车道不运行）。

## 多窗纪律

- 零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR、零 REA job、零新 E-ID、零 evidence/raw 触碰。
- 零触碰他窗在途件：menuflow/mouse.rs／render/frameui/editbox.rs／menuflow/mouse/focus4_tests.rs（menu-lobby-textx 在途）；camstate 系（CAM-W 已落库）；ai 三件 M 已由 AI-REDRESS-W R224 裁决收编落库（本窗零触碰）。
- 零 dist/.local 入仓面（对拍零、临时 TMP 子目录 .local/gametick-w-tmp、G 节拼接残件 .local/gametick-w-section-g.rs 可再生）。
- ai 三件 M 不触（补令「不触则留树」——本窗未触 ai/timer.rs）。
- 共享索引 EVIDENCE.md/TRACKS.md/tr-battle.md 不在本窗文件域＝索引 token 与前沿行归收班窗（R168/R174/R175/R224 先例）；e0231.md 消费注记＝R222 WSIM-W 先例（消费窗详情档登记）。

## 撞号让号存证（2026-12-11 调度令·记录面让号勘误）

- **撞号实态**：本窗主提交 266cebde（记录面含台账节）以节号 **R226** 落库；先落窗 CAM-EV2（提交 2301aa1d）已保号 R226（台账行内节「## R226（2026-12-10 CAM-EV2…）」），AI-FMT-W 续 R227。本窗开窗时 CAM-EV2 未落库（开工实读台账末节=R225），其落库时序在本窗主提交之前／并行交错——按**先落保号**惯例本窗让号。
- **处置**（调度令·仅记录面，零代码零证据档改动）：①台账节头 R226→R228＋节内自引联动（号位史句、「台账 R226 节（LF 追加）」让号前记法系本节追加文本自述——台账正文实际无该自引行，e0231 消费注记内「对局台账 R226 节」自引同系让号前误记，按令零证据档改动不回触，以本存证与本节为准）；②tr-battle.md 前沿行/索引行核验零指本节（免联动，CAM-EV2 的 R226 记法不动）；③本节存证；④window_stage 提交仅含台账＋任务记录记录面两件。
- **修复后落库哈希**：本让号提交哈希见 git log（docs(menu/battle): GAME-TICK-W 台账节让号勘误 R226→R228）；主提交 266cebde 消息内「对局台账 R226」自称系让号前误记（消息不可 amend——后续窗可能已基于该 HEAD 作业），归属以本存证与台账 R228 节为准。
- **教训**（多窗台账占号）：开窗实读末节认领号位后，收刀提交前应再实读一次台账末节核对占号实态——本窗提交与 CAM-EV2/AI-FMT-W 落库交错致撞号；后续窗沿用「提交前占号复核」步。
