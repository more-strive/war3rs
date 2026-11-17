# 任务记录：W2 写码班线D 世界成型消费刀——脚本造单位落世界（2026-11-17）

写码窗（纯消费零新 job）。基=共享树（开工时 main a6a61a88；他窗在途改动不碰不代提交；
验证=冻结树/隔离 target 单变量，见验证结果段）。

## 认领块（先）

**E-0253 U-B6（全量 EntityStore 集成·ScriptCall 源扩展）由本窗认领（2026-11-17
W2 线D）**——消费面=crates/war3/src/world_entities.rs（ScriptUnit 源变体）+
crates/war3/src/entity_store.rs（instantiate_script_unit）+crates/war3/src/
script_runtime/tick_exec.rs（落世界接线——线B 首批同文件，其窗已收口在 HEAD）+
新 e2e 套件。撞面检查：grep plans/TRACKS 本刀面（ScriptUnit/落世界）零认领在途；
git status 复核 tick_exec.rs/entity_store.rs/world_entities.rs 工作树零在途改动。

## 消费范围（证据全在库，零新 job）

- **E-0253 §3 工厂调用面**：CreateUnit 0x6f1deef0（玩家解析失败返 null 短路→工厂
  FUN_6f630f20→FUN_6f2651d0(unit,0) 句柄注册）；CreateUnitAtLoc 0x6f1def50
  （loc 解包 +0x24/+0x28→尾调 CreateUnit 本体=薄包装转发）。
- **E-0253 §13 main 推进判定**：StartingUnits 解锁至工厂调用面（工厂内层①=E-0210
  域沿留承接，产品面=宿主注入形同 tick_exec 先例）——本刀=工厂产物的**落世界面**：
  CUnit 位置/owner/类型/朝向进世界实体仓。
- **E-0250 C1 UnitState**（单位快照契约）：位置 x,y=vt 槽46 提供者 +0x70/+0x74
  （f32 世界单位，1 格=128.0）；owner=unit+0x30；类型 id=[unit+0x30] fourCC 位型
  （E-0253 §3 GetUnitTypeId 域事实）；face=CreateUnit 实参（FUN_6f0527e0 real
  装载——E-0211Y/E-0251 n 互证；doo rotation=弧度双表示注记在 melee_world 测试）。
- **E-0251 M1 null 走向全谱**：CreateUnit null player→静默返 null；CreateUnitAtLoc
  null loc→null——落世界臂同桥级臂 null 面（禁静默 0 槽纪律沿承：Unsupported
  结构化 NativeUnsupported{fn_va}，未闭名不实现）。
- **线B 首批基线**（melee_world_units_e0253.rs，HEAD 在库）：桥级 CreateUnit/
  CreateUnitAtLoc/SetPlayerState/GetPlayerState/开局位族/null 面已落=本刀不改
  桥级行为，只加落世界边；Booty Bay 59 单位=doo oracle 对拍已在库（同图同值锚）。

## 交付面（对任务书）

1. **world_entities.rs ScriptUnit 源扩展**（U-B6 模型面）：`EntitySource::ScriptUnit
   { handle, owner, x, y, face }`——脚本工厂路径第三源（与 ObjectTable/doo 分立，
   「世界实体域=另立面」注记延续）；`EntityStore::instantiate_script_unit`——
   零字段模板路径（放置事实 raw 在源；objdb 有效字段集成=U-B6 余项沿留）。
2. **tick_exec.rs 落世界接线**：TickExecCore.world_store（放置账本）+句柄→实体锚
   映射；create_unit_world 单一源补登记（CreateUnit/CreateUnitAtLoc 两产生站共用）。
   RemoveUnit=放置账本保留实例（引擎移除写方⑨沿留=记录形，账本=落世界时点事实，
   活性集口径仍=removed 旗行）。
3. **headless e2e（新增套件）**：三 melee 图（Booty Bay=war3.mpq:(2)BootyBay.w3m /
   Plunder Isle=war3.mpq:(2)PlunderIsle.w3m / Lost Temple=War3x.mpq:(4)LostTemple
   .w3x）复跑 〈init〉/config/main 码 1 后——世界实体数==世界单位集数、样本钉值
   （type/owner/x/y/face）、同图同值（双跑一致）；Booty Bay 另对 units.doo oracle
   同值（集合口径，在库先例同式）。
4. **Unsupported 纪律沿承**：CreateBlightedGoldmine/GroupEnumUnitsInRange 族/软浮点
   三核/GetRandomReal 等未闭名维持结构化拒（fn_va 如实），本刀零新实现零静默。

## 验收输入/预期

- 桥级：CreateUnit→world_store 实体登记（handle→EntityId 锚可查；obj_id=fourCC
  be_bytes；owner/x/y/face 原值）；CreateUnitAtLoc 同边；null player/loc→零登记
  零实体；RemoveUnit 后账本保留、活性集剔除。
- e2e：三图 main 码 1 后 store.len()==core.world_unit_count()==钉值（开工实测回填，
  机械复演=同图同值）；样本单位字段钉值。
- 既有：melee_world_units_e0253 3/3（线B 套件不红——落世界边为纯增量）+
  game_client_script 7/7 + entry 面 + jass_compiler 36/36 回归。

## 未决项

U-D1 objdb 有效字段集成（ScriptUnit 模板零字段——有效定义快照=后续窗）；
U-D2 引擎 RemoveUnit 写方⑨（E-0253 沿留）——账本移除语义不猜；U-D3 世界侧
（WorldStateSnapshot/world_runtime）消费落世界仓=独立窗；U-D4 melee 触发器武装
（U-B1 P③ kind 域）照旧——main 码 1=真空完成口径不变。

## 实现范围与撤除

实现=ScriptUnit 源+instantiate_script_unit+TickExecCore.world_store+e2e。
撤除=无（纯增量；不改桥级既有行为钉值）。禁改=compiler.rs/stream_vm.rs/
world_runtime/unit_orders.rs 等他窗在途域。

## 验证结果（终验回填 2026-11-17）

- **验证法=冻结树单变量**（他窗四域在途：render anima 合帧刀 5c23da42 在途段/
  E-0263 死亡发射窗 tick_exec+trigger_events hunks/E-0255 HUD 会话接线窗/
  E-0250 消费窗 TRACKS 行——共享树 test 红=他窗域不代修）。冻结 worktree
  `war3rs-fz-w2d`（HEAD 基 a6c39e7b/5c23da42 tick_exec blob 同值 97bc0578）
  +testdata Junction+CARGO_TARGET_DIR 隔离；本刀 hunks 重放脚本
  （replay-w2d-hunks.py，锚缺失即抛错，他窗 hunks 零带入）。
- **本刀套件**：`world_formation_melee_e0253` **3/3**——①桥级落世界面
  （ScriptUnit 事实五域/零字段模板/句柄→实体锚/null 零登记/RemoveUnit 账本
  口径）；②双图钉值+oracle（Booty 59/Plunder 75；store==活性集；样本钉值；
  store↔记录面全集逐行对合；Plunder war3mapUnits.doo 77=2 sloc+75 集合对拍
  容差 0.1〔编辑器一位小数导出差 -2558.45 vs -2558.4 实测〕；Booty 对拍=线B
  套件在库）；③Lost Temple 结构化停 NewSoundEnvironment@0x6f1f15b0+停前
  零单位零实体。
- **邻域回归（冻结树）**：game_client_script 7/7+game_client_entry 7/7+
  melee_world_units_e0253 3/3+world_entry_script 8/8+jass_tick_exec 18/18+
  evidence_index_format 5/5（共享树含我行跑）。
- **全量**（冻结树 `cargo test --workspace --no-fail-fast`）：**238 套件 ok/
  2299 过+唯一挂=evidence_index_format 列内容单段上限（E-0264 行 71 字超限=
  冻结基座陈旧行，HEAD a6c39e7b 基座事实；共享树已由 E-0264 窗自修——本刀
  行实测过格式门：共享树 evidence_index_format 5/5）。fail-fast 两轮早停教训
  =基座红挡全量须 --no-fail-fast 取全貌。**
- **实测钉值三则**：①Plunder Isle war3map.j CreateUnit 75 单位（6×'ngol'
  owner15+2×'ngme' owner15+67 敌对 owner12；尾 'ngns'(3801.4,-1709.1,275.565)）
  与 units.doo 77=2 sloc+75 同值（集合口径）；②Lost Temple（War3x.mpq
  (4)LostTemple.w3m，.w3x 同停）main 停 InitSounds 链 NewSoundEnvironment
  （创建链未及——units=0）；③K⑥ 文记 LostTemple code=1+chain_hash=0xda9fd8
  不可复现（实测 0x63a3963d 双停）=勘误候选登记。
- rustfmt 五文件（--edition 2021）。

## 外科提交清单（本窗归属）

crates/war3/src/world_entities.rs（全）+crates/war3/src/entity_store.rs（全）+
crates/war3/src/render/entity_binding.rs（ScriptUnit 臂一节——EntitySource 新
变体穷举 match 编译补面）+crates/war3/src/script_runtime/tick_exec.rs（8 hunks
——他窗死亡发射 5 hunks 剥离=直造 blob）+crates/war3/tests/
world_formation_melee_e0253.rs（新）+docs/evidence/e0253.md（消费注记二）+
docs/EVIDENCE.md（E-0253 行）+docs/TRACKS.md（挂号行）+本档。EVIDENCE/TRACKS
三窗并发在途（E-0255/E-0263/E-0264 行）=直造 blob 剥他窗行（#34 配方）。
