# 实体实例化窗·doo 放置面刀（2026-11-14）

## 目标

把 objdb 有效字段查询与 world_entities/entity_store 模型推进到「地图放置记录→实体实例快照」：
优先闭合 war3map.doo 记录读取与来源引用；不实现单位行为；不接入 TickRuntime。

## 证据 ID 与查库经过

- **E-0229 增补十二 勘误三+消费注记五**（docs/evidence/e0229.md）：doo 读体 FUN_6f7567e0/
  写体 FUN_6f75b530（raw `evidence/raw/out-20261114045242-e0229o-merge-chain-7ia5.json`，
  本次开窗逐伪码复核）；注记五①已登记 doo 头对位勘误候选（归 mapload 归属窗=本窗）。
- **E-0229 七库标准带 ctor 表**（增补2 raw e#11）：CDestructableDB="Units\DestructableData"+
  DestructableID、CDoodadDB="Doodads\Doodads"+doodID——放置定义门族带单一源。
- **E-0229 事实X-1**：w3b/.w3d 双表语义（原版表 +0/修改表 +4=事实X-1）；.w3d=CCustomDoodadData、
  .w3b=CCustomDestructableData。
- **E-0212 事实D doo 行**（docs/evidence/e0212.md）：旧读法「@8 条目数」——本刀按勘误三作废
  （e0212.md 勘正段已追加）。
- 查库=零新 REA job（写码窗纪律）；语料侧解析（六图 doo 头/步长/族普查）=本机 testdata 探针，
  结论入 e0229.md 消费注记六。

## 冲突处置（任务书第 7 条）

mapload DooHeader 对位与引擎读序冲突**在册**（e0229 注记五① 勘误候选，证据=读/写体 raw
伪码双侧镜像+三图语料）；本窗为 mapload 实体子面归属窗，按既有证据执行勘正（非新写行为
代码建立在冲突上）：DooHeader{version@4, sub_format@8, count@12}+首记录@16。勘正落地+
e0212.md 勘正段登记后才开始 doo 记录面写码。

## 实现范围（本刀六文件）

1. `crates/war3/src/mapload.rs`：DooHeader 勘正+doo_record_stride（v7=42/v8=50）+
   DooRecord/DooFile/DooParseError/parse_doo_file（v∈{7,8} 门；v<7 布局可由读体门推演但
   语料零样本不落〔E-0212 w3e v<11 先例〕；v>8 vt 行区未证；记录区越界结构化；尾区 raw）。
2. `crates/war3/src/world_entities.rs`：EntitySource 两态（ObjectTable=w3u 路径原语义/
   Doo=放置）、PlacementFields（variant/7×f32/flags/row_area/tail_word 全 raw）、
   PLACEMENT_PENDING_FIELDS 五未决、DooFamily+两族带名、DooDefinitionRef、PlacementError；
   双编译 dead_code 豁免（worldstart 先例）。
3. `crates/war3/src/entity_store.rs`：DooFamilyBands（EffectChain 装载两族 SLK+行在档
   resolve）、PlacementDomains、instantiate_placement（来源门=doo 记录区下标→
   NoPlacementRecord；定义门=族带行∪w3b/w3d map_record→UnknownObject{missing 四域}）；
   materialize 尾段共享（w3u 字段绑定仅模板新建时求值——行为不变）。
4. 测试：mapload_e0212 doo 臂改勘正后钉值；新 tests/world_entities_doo_e0229.rs 八测；
   world_entities_e0229.rs 适配 EntitySource 形+固定临时名并发 flake 收口
   （7cf73266 收口班归因本窗的在档 flake）。

## 边界（任务红线）

- 零行为：无移动/寻路/攻击/动画/AI/碰撞/生命值变化。
- 不接入 TickRuntime；稳定只读 API（entity/entities/by_object/field/template+placement 投影）。
- w3u/w3b/w3d/w3a/w3h 对象定义 Effective/Unresolved 双态不变（objdb/objdata 零改动）。
- 放置字段语义除 type_id（读体插入键）外全 UNPROVEN——raw 透出不猜命名。

## 未决项（e0229 消费注记六沿留）

1. vt+0x60（读）/vt+0x5c（写）行区内容语义+长度逐体取证（现长度=六图算术反钉）。
2. 尾区两体 FUN_6f73a1d0/FUN_6f72f000 未逐体（8B 零 raw 承载）。
3. 七浮点逐字段语义（x/y/z/角度/缩放不猜）。
4. Doodad/DestructableMetaData 字段映射未装载——放置实体零字段模板。
5. lib.rs 晋升归 GameTick 集成窗（#[path] 双编译承载，前缀改写规则在模块文档）。

## 验证结果（冻结 worktree=HEAD 7cf73266+本刀文件；主树他窗 netcmd.rs 在途破编译不入场）

- world_entities_doo_e0229 **8/8**（六图头/布局钉值〔16+count×stride+8 精确闭合+全量
  4CC 边界核查〕/v7·v8 记录 raw 钉值/Booty Bay 族带通道〔造物+装饰〕/DotA 对象档通道
  〔D 族 266 条经 w3d 修改表〕/两段门结构化/解析错误四态/双路径共存与查询稳定面）。
- world_entities_e0229 6/6；mapload_e0212 11/11；objdb_e0229 4/4；slk_e0229 8/8；
  game_session_objdata_e0229 5/5；evidence_index_format 5/5。
- cargo check -p war3 零警；check --all-targets 本刀目标零警（余警=HEAD 既有族）；
  rustfmt 本刀文件 clean。
