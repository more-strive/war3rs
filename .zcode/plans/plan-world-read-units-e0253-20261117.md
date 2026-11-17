# E-0253 U-D3 世界读侧+HUD 数据接缝消费刀（纯消费零新 job）

窗口：写码窗（任务令 2026-11-17）。开工 HEAD b54e8c05；Game.dll sha256
`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
复核吻合（certutil）。零 REA job；零原版启动/attach/视觉识别。

## 1. 任务位与认领核对

- 承接 `docs/evidence/e0253.md` 消费注记二沿留 **U-D3**：「世界侧消费
  （WorldStateSnapshot/world_runtime 接落世界仓=独立窗）」——TRACKS 全文
  grep U-D3 仅该沿留行，无他窗在途认领；world_entry/world_state 段位历史
  刀均已收班（337/336 行），无冲突。
- U-D1（objdb 有效模板）/U-D2（移除写方⑨）/U-D4（melee 武装）**不在本刀**
  ——不得补默认行为。

## 2. 已证事实（单一源，全在库）

| 事实 | 证据 |
|---|---|
| CreateUnit/CreateUnitAtLoc 工厂调用面（玩家解析→FUN_6f630f20→句柄注册；null 短路零登记） | E-0253 §3 / E-0211Y / E-0251 M1 |
| 放置事实五域 {handle,owner,x,y,face} 契约级直证 | E-0250 C1（位置提供者 +0x70/+0x74、owner 读侧）+E-0253 注记二 |
| 活性集口径=UnitRecord removed 旗行（移除写方⑨沿留，账本=落世界时点事实不移除） | E-0253 注记二/§3 RemoveUnit |
| obj_id=fourCC（unit+0x30 类型 id 位型） | E-0253 §3 GetUnitTypeId |
| 落世界边=EntitySource::ScriptUnit 第三源+world_store 账本+句柄→实体锚 | E-0253 注记二（U-B6 已落码） |
| Booty Bay main 码 1 后 59 单位（'ngad' 首行 owner15 (−320,256,270)）；Plunder Isle 75（6×'ngol' 钉值）；Lost Temple main 结构化停 NewSoundEnvironment@0x6f1f15b0 停前零单位 | e0253 注记二+tests/world_formation_melee_e0253 在库钉值 |
| war3map.doo（前置快照实体仓）=造物/装饰族静态审计对象，与脚本单位另立面不混同 | E-0229/entity_store 模块头 |
| HUD 世界读侧=game_hud::data 单一数据源纪律（apply_world 单入口/HudWorldData） | game_hud/data.rs 模块头（223db05d） |

## 3. 接缝设计与单一数据源不变式

**问题**：脚本单位（ScriptUnit 实体）目前对 `WorldStateSnapshot`（实体面
=doo 前置快照审计）与 HUD `world_data`（选择集解析=doo 前置仓）均不可见
——身份/owner/位置/朝向无世界读侧出口。

**设计**（读侧投影，零新仓零持续可写副本）：
1. `world_state::ScriptUnitFace{entity,handle,obj_id,owner,x,y,face}`+
   `ScriptUnitsFace{units: Box<[..]>, ledger: usize}`——**投影函数**
   `script_units_face(&TickExecCore)`：活性集=每句柄（升序）取
   `units()[h]`（**活记录=单一数据源**，非 ScriptUnitFacts 创建快照）联
   `world_entity_of(h)` 锚。每次 `world_state()` 现算——无帧间持久副本，
   结构性免疫失同步（移除后活性集即收缩，账本数 ledger 另透）。
2. `world_state::assemble` 增参（唯一调用方=world_entry.world_state）；
   车道未装=空面。`WorldStateSnapshot.script_units` 新字段。
3. `world_entry::select_entity` 存在性门扩展：prelude doo 实例 **或**
   车道脚本单位实体（活性集内；迭代 units 键↔world_entity_of 比对——
   **tick_exec.rs 零改动**，访问器 units/world_store/world_entity_of 在库）。
4. `game_hud::data::world_data`：被选 id 解析序=doo 前置仓（原序不变）→
   **miss 后查 `snapshot.script_units`**（单一源=快照内投影面）；
   `SelectedEntityFace` 增 `unit: Option<ScriptUnitFace>`（身份/owner/位置/
   朝向四域+handle）。`apply_world` 签名不变（投影面已在快照内）。

**不越界**：removed 面只按旗收缩活性集（U-D2 语义不猜）；模板/生命/速度
域零携带（U-D1+states 键义未证）；battle/render 侧不动；tick_exec native/
触发器执行段零改动。

## 4. 接口未决（登记）

- **U-D3-a 跨仓 EntityId 命名空间重叠**：prelude doo 仓与脚本 world_store
  各自从 0 分配 EntityId（另立面并立既有事实）；SelectionModel 承载裸
  EntityId 无来源域——两仓同装配时数值撞号，world_data 解析按「doo 先」
  确定性落 doo 面。归属=选择域/实体域后续刀（选择模型加来源域或实体域
  归一）。本刀验收面=prelude 未装配或 script-only 场景。
- world_runtime.rs 无必要接线段（车道在 chain 侧持有；快照装配即接）——
  如实注记非遗漏。

## 5. 验收输入/预期（新套件 tests/world_read_units_e0253.rs）

| # | 输入 | 预期 |
|---|---|---|
| A1 | TickExecCore 直调：CreateUnit×2+RemoveUnit×1 | 投影活性=1 行、ledger=2；行域=活记录原值（owner/obj fourCC be/x/y/face） |
| A2 | Booty Bay 三文件编译+〈init〉/config+begin_world+main（码 1） | snapshot.script_units 59 行==ledger==world_store.len()；逐行三方对合（快照行==UnitRecord==ScriptUnitFacts）；首行 ('ngad',15,−320,256,270) 钉值 |
| A3 | Plunder Isle 同式（main 码 1） | 75 行；前 6 行 'ngol' owner15 face270+六矿坐标钉值（线D 在库钉值复用） |
| A4 | Booty 链 select_entity(脚本实体)→world_state()→game_hud::data::world_data | 门=true；快照 selection 含该 id；SelectedEntityFace.unit=Some 且四域==活记录；未知 id 门=false；空选择=零 unit 面 |
| A5 | Lost Temple 同式 | main Err(NativeUnsupported NewSoundEnvironment@0x6f1f15b0) 停面保持；snapshot.script_units 空（0 行/ledger 0）——不假开局 |

既有面回归：world_formation_melee_e0253 3/3、game_hud 族、world_state/
world_entry 单元、jass_tick_exec——触及套件+同域回归全绿；全量
`war3rs.ps1 test`/`build` 实跑记录退出码。

## 6. 验证与完成边界

- **实跑结果（2026-11-17）**：`war3rs.ps1 test` 落盘真码 **exit 0**，
  246 套件 `test result: ok`、零 FAILED、零 ignore 变更（WARP 类既有
  gated 面不动）；`war3rs.ps1 build` **exit 0**（release finished，
  日志 0 warning 0 error）。触及套件+同域回归单跑：world_read_units_e0253
  **5/5**、world_formation 3/3、melee_world_units ok、game_hud_session 6/6、
  game_hud_world 3/3、world_state 5/5、save_restore 8/8、entry_cmdqueue 5/5、
  evidence_index_format 5/5；`cargo check -p war3 --tests` 0 错；
  rustfmt --edition 2021 已跑触及文件。
- **过程归因**：中途一次 `--lib` 出现 `game_input::selection` 2 红=他窗
  E-0262 在途件（本刀未触 game_input，预存红对照归因）；收尾全量时其
  归属窗已自修复，全树 0 红。
- **完成边界**=身份/owner/位置/朝向四域经单一源（TickExecCore 活记录）
  供世界快照+HUD 消费；**不**宣称完整开局（melee 武装=U-D4、移除=U-D2、
  模板=U-D1、撞号消解=U-D3-a 沿留）；未自动提交（用户令）。
- **改动面**：`world_state.rs`（投影面+字段+assemble 增参）/
  `world_entry.rs`（world_state 接线+select 门）/`game_hud/data.rs`（unit
  读面+解析序）+`game_hud/tests.rs` 一行补字段+新套件+登记三件
  （e0253.md 注记三/EVIDENCE 行/TRACKS 行）。tick_exec.rs、entity_store、
  world_entities、world_runtime **零改动**。
