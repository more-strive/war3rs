# dev-w2-lineA-evsrc2 2026-11-17（触发器事件源消费刀——死亡族发射通路+三态扩张）

## 目标

W2 写码班线A：消费 E-0263（触发器事件源第二刀）+E-0247（死亡三键族既有消费面）
——①trigger_sources 三态表 Closed 行扩张落码；②区域 pending 链=结构化 Pending
登记（禁伪造点火）；③e2e：headless 单位死亡→死亡触发器注册→fire→动作执行全
链钉值断言。写码窗=纯消费零新 REA job。

## 消费（查库→引用，零新取证）

| 消费面 | 证据 | 产品承载 |
|---|---|---|
| fire 核 FUN_6f245080（CScriptEvent{+8,+0x10}+ctx 压槽3+FUN_6f2651d0(source,1) 源句柄注册=GetTriggerUnit 底座+tag "dcsw" 源活性门→vt slot4 分发→FUN_6f2662e0 回收） | E-0263 §1/§5（ev-p2-evsrc2_master.txt） | `tick_exec::emit_unit_death`+journal `DeathFireCore` 边+`ctx_event_source` 槽 |
| 分发宿主三桶 asm 钉（**勘正 E-0247「全域带」：0x80214=owner 玩家对象桶** FUN_6f65e170→FUN_6f668890→FUN_6f242e80；0x80235=单位自桶 FUN_6f65d6e0；0x80259=dedw sub 桶 FUN_6f633650→FUN_6f25e6d0） | E-0263 §1/§5 | `DeathBucket` 三值+`death_bucket()` 键映射 |
| CObserver 槽4 路由体 FUN_6f0562e0 纯转发（147B 体级）+桶走查 FUN_6f056340 | E-0263 §5（E-0094①/E-0101③ 互证） | 死亡链文档面（trigger_events::va_e0263 锚） |
| 死亡发射键序 [0x80214,0x80235,0x80259]（E-0247 发射链单一源） | E-0247 消费刀在库 | `death_emission_keys(true)` 复用（emit_unit_death 键序单一源） |
| 对象参数族固定键 3→7 枚（+EnterRegion 0x80205/LeaveRegion 0x80206/UnitInRange 0x8023d/PlayerAllianceChange 0x8020c） | E-0263 §5/§7 | `KEY_ENTER_REGION`/`KEY_LEAVE_REGION`/`KEY_UNIT_IN_RANGE`+`event_key` 四映射 |
| 区域链全环体级（router FUN_6f25f2d0→FUN_6f259f90 AURegionEvent+0x80275→drain FUN_6f259b80→键=0x80206-(flag!=0)）；唯一空洞=上游检测站 imm 零命中 | E-0263 §3/§8 | `region_internal_keys` 结构化登记+`KEY_PENDING_NOTIFY` 相邻族注记——**零点火面** |
| 三态表扩张判定（证据面 Closed 11 行/Pending 近闭/保持） | E-0263 §6 | `world_events::trigger_sources` 21 行重写（11/7/3） |
| 值域门体级直读（PlayerEvent {0xb..0x11}∪{0x105..0x10c}/PlayerUnitEvent {0x12..0x33}∪{0x10d..0x118}） | E-0263 §5（E-0253 同值✓互证） | `EventDomain::PlayerEvent/PlayerUnitEvent` 同步+测试钉值勘正 |
| 死亡跨越门（早警下界 0.1f） | E-0247 消费刀在库 | e2e 跨越读数=entity_store::death_gate_e0247（世界域接缝显式——receive_damage 管线 journal 零死亡发射键=E-0240 消费注记「真实分发=trigger_events 域」） |
| kind 门显式输入纪律 | E-0211 P③/P④ 边界 | e2e `set_eval_kinds(t,2,2)`（timer 面 e2e 同形） |

## 实现范围（五文件+三测试文件，零 bin/渲染域越界）

1. `script_runtime/trigger_events.rs`：固定键 3→7 常量四枚+`region_internal_keys`
   （ATTACH_ENTER/LEAVE+PENDING_NOTIFY——Pending 红线零点火面）+`va_e0263` 锚模块
   （fire 核/死亡发射体/三桶/订阅类五族 vtable）+`event_key` 四映射
   （EnterRegion/LeaveRegion/UnitInRange/PlayerAllianceChange）+`EventDomain`
   两域门同步（PlayerEvent/PlayerUnitEvent——E-0263 §5 体级直读）。
2. `script_runtime/tick_exec.rs`：`ctx_event_source` 事件源槽（timer 的 ctx_slot5
   分立）+journal 两边（`DeathEmitted`/`DeathFireCore`）+`emit_unit_death` 发射面
   （在册门短路→fire 核→按注册序逐触发器分发站→动作环；**零世界模拟零跨越判定**
   ——调用方持跨越事实）+`DeathBucket`/`DeathKeyReport`/`DeathEmissionReport`+
   `GetTriggerUnit` 接线（事件源槽读面；缺席=结构化拒不猜缺席返回值；
   GetDyingUnit/GetKillingUnit 体未取证=沿 catch-all 结构化拒）。
3. `world_events.rs`：`trigger_sources` 21 行三态扩张（Closed 11/7 Pending/
   3 Unsupported）+模块文档语义对齐（Closed=证据面全环+产品通路面；世界侧自主
   激发体归 consumers_for 表各行——源侧表与消费侧表分立）。
4. `tests/death_source_e0263.rs`（新）：e2e 五测——①死亡全链钉值（三键序
   trace=321+三桶身份+GetTriggerUnit 读回+journal 逐边 DeathEmitted→
   （DeathFireCore→Dispatched→ActionRun）×3）②零注册在册门短路（FUN_6f0566d0
   gate 先于 AGILE 借出）③源活性门 "dcsw" 读数 false→SourceInvalid 三键全挡
   ④区域登记键值钉定+零点火面（死亡通路键集=死亡三键，区域键零触碰）⑤分母
   对账 11/7/3=21。
5. `tests/trigger_events_e0211.rs`：值域钉值勘正（PlayerEvent/PlayerUnitEvent
   新域四正向+四负向）+固定键扩张测试（七枚族+区域内部键+PENDING_NOTIFY=
   0x80274+1 相邻族对合）。
6. `tests/trigger_journal_e0211_e0231.rs`：`trigger_sources_pinned` 重写
   （Closed 11/21 分母+三态名集全钉）+`kind()` 助手双登记（DeathEmitted/
   DeathFireCore——新枚举变体穷举 match 双登记坑预防）。

## 有意偏差与勘正登记

- **E-0247「全域带」读法勘正落码**：0x80214 分发宿主=owner 玩家对象桶
  （DeathBucket::OwnerPlayer——E-0263 §5 asm 钉）；E-0247 档勘正叙事归其归属窗。
- **PlayerStateEvent 固定键 0x8020b**：常量钉值承载（KEY_PLAYER_STATE_EVENT），
  `event_key` 键算术模型**未同步**（state→0x80200+state 模型重推导=E-0263 §5
  「归 E-0211/E-0253 归属窗」路由——未决登记，不越权改键模型）。
- **EventDomain 两域门同步**：E-0263 §5 标注「同步候选」且 §6 指明
  trigger_events.rs 值域同步为消费面——按体级直读落码；E-0211/E-0253 文档叙事
  勘正归其归属窗。
- **GATE_KIND P③/P④ 纪律沿守**：e2e 过 kind 门=set_eval_kinds(2,2) 显式输入
  （kind↔ctor 写值映射未证不推导——timer 面 e2e 同形）。

## 未决项（沿留登记）

- U-EV①：区域上游检测站（CEvent{0x401900c8/c9} 派发体未定位=imm 零命中，键非
  imm32 承载）——E-0263 未决①沿留，取证前置=R3 线B/E-0250 位置域相邻；解锁后
  区域两行 Pending→Closed。
- U-EV②：聊天派发体 FUN_6f2526c0（E-0263 未决②）——PlayerChatEvent Pending。
- U-EV③：PlayerStateEvent 键模型重推导（0x80200+state vs 固定键 0x8020b）——
  归 E-0211/E-0253 归属窗；同步时 player_states 值域门 state<0x1a 是否保留一并
  裁决。
- U-EV④：GameEvent/PlayerEvent/PlayerUnitEvent 文档叙事勘正（M② 表尾差一/过宽
  读法）——归 E-0211/E-0253 归属窗（产品侧已按 E-0263 §5 直读同步）。
- U-EV⑤：观察者桶节点序（FUN_6f056340 桶走查引擎序未钉——产品=注册序迭代，
  桶头插/尾插未证）；多触发器同键触发顺序=下一取证点。
- U-EV⑥：GetDyingUnit/GetKillingUnit 读侧体（FUN_6f67b560 击杀源对填充锚在档
  ——读侧实现体未取证=沿 catch-all 结构化拒）。
- U-EV⑦：UnitInRange/PlayerState/PlayerEvent/PlayerAllianceChange 行=fire 核
  同构通路锚在档（Closed），世界侧自主激发体未接线——世界模拟本体域归
  consumers_for 表各行（combat-damage Unsupported 红线不动）。

## 验证结果

（冻结树单变量——共享 lib 被他窗在途红挡〔render/model3d.rs bone_of_vertex
在途改=非本窗面，归因在案〕：冻结 worktree D:/code/GameCode/war3rs-frozen-w2a
@HEAD a6c39e7b+本窗文件集〔tick_exec 重建=HEAD+本窗 hunk，线D 在途段不在〕，
CARGO_TARGET_DIR 隔离。）

- death_source_e0263：5/5（全链钉值+短路+源门+区域零点火+分母）。
- trigger_events_e0211 / trigger_journal_e0211_e0231 / jass_tick_exec_e0211_e0231：
  重钉后随全量绿。两轮中间红如实归因：①e2e 首轮两红=kind 门 P③/P④ 显式输入
  缺位——`set_eval_kinds(2,2)` 补齐后绿（timer 面 e2e 同形纪律）；②全桥测试
  `registration_family_bridge_all_21` 一红=PlayerEvent 旧域值 0xff 出域+四枚新
  固定键期望表缺位——按 E-0263 §5 同步勘正（0xd=DEFEAT 语料对合带+四枚
  ObjectParam 键）后绿。
- 全量 `cargo test --workspace --no-fail-fast`（冻结树，testdata Junction 建链
  +隔离 target）：**CARGO_EXIT=0，239 套件 2307 过/0 红**（其中 evidence_index_
  format 5/5=含 E-0264 行拆段合规修复后）。
- 首轮全量红二则如实：assetflow_e0157 六红=冻结树缺 testdata Junction（既知
  配方 #31③ 建链后绿）；E-0264 索引行增补段 71 字超 50=HEAD 既有红非本窗面
  （e8f9f03a 卷入行——拆段合规修复不删内容，跨窗机械修复归因在案）。

## 竞速与共享树记录

- 开工时共享树在途：W2 线D（U-B6 世界成型——tick_exec/world_entities/entity_store）
  +渲染窗（model3d/anima/game_hud 在途红）。本窗 tick_exec 编辑与线D 不同段
  （互不覆盖）；提交时外科式暂存（本窗 hunk 过滤——线D 段留共享树）。
- 中途 HEAD 前移：a6c39e7b「添加对比」（他窗 analysis 档入仓）——非本窗面，
  冻结树基取该 HEAD。
- **三窗连发提交竞速实录（收口 8cd0c146）**：暂存中途线D 落库两连
  （55cbbfd3+946967ac——tick_exec/EVIDENCE/TRACKS/e0253.md 皆入），共享 index
  陈旧项污染 `git diff`（worktree-vs-index 伪 diff 骗过 patch 过滤=kept=0 假象
  ——diff HEAD 直比解）；首提交 efdb84ec 被第二窗竞速击中（read-tree 基
  946967ac 过时，commit 时 HEAD 已 7f1c2a75=E-0260 窗落库——**误删其两新文件
  lineB plan+model_palette 测试**）；即行 CAS amend 修复（基重建 7f1c2a75+本窗
  11 文件 delta，rev-parse 双验后 amend）→**8cd0c146**（11 文件+1193/−130，
  E-0260 窗文件完整复活，零删除）；共享 index reset 收口（残留幻影项清零）；
  合流 HEAD 五套件复跑全绿（death_source 5/trigger_events/trigger_journal 18/
  jass_tick_exec 11/index_format 5）。配方归档=GIT_INDEX_FILE 临时 index+直造
  blob+rev-parse CAS 双验（首验 HEAD==待修提交∧父==期望基）。
- 竞速窗三连（55cbbfd3/7f1c2a75/efdb84ec→amend）期间本窗与线D/E-0260 窗零撞面
  （段域互斥+窗口纪律沿守）——卷入与被卷入均零；efdb84ec 误删系基过时非段域
  越界，amend 即修。
