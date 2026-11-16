# 任务记录：地图对象数据独立合入模型（原版表+修改表→有效定义；2026-11-16）

## 目标

为 war3map 对象数据（w3u 族双表）建立**独立合入模型**：原版表+修改表 →
有效定义（EntityTemplate）或 UnresolvedDefinition。覆盖序严格按 E-0229
闭合面实现；未闭合面一律结构化分流（Conflict/Pending），断言不可进入
Effective，不自行决定。

## 证据 ID 与依赖（纯消费，零新 REA job）

- **E-0229**（`docs/evidence/e0229.md`）：
  - 增补十二 事实X-1：记录头语义（原版表={目标id(+0), 空(+4)}；修改表=
    {基id(+0), 新id(+4)}；Human01 `nvlk→nC00`/`hfoo→hC01` 语料钉值）。
  - 增补十二 事实U-1：键控施加 FUN_6f6c5990=last-wins 去重（phase0 按
    +0 键/phase1 按 +4 键；命中覆写/miss 尾插）。
  - 增补十二 事实T-1：双表施加/归一化体 FUN_6f6e5ca0（相位1 原版表→
    相位3 修改表；在库门 FUN_6f6d5740 未命中静默丢弃；施加产物=CCustom*Data
    自身双数组**非写库**；仅 item 支直证）。
  - 增补十二 适用范围：**引擎侧逐单元格写方未逐体**（MetaData→DB cell
    写体与 ~100 行字段 getter 族）——条目级/跨表组合施加序未证的根因。
  - 增补五 事实I-1：条目 type 0..3（2=Code2 读体 FUN_6f0527b0 未开）+
    辅对门 vt+0x14（w3a/w3d 开，等级/变体施加语义未证）。
  - 消费注记二：w3a 修改表空（1364+0）=语料事实（空修改表测试锚）。
- **raw 直读复核（本刀）**：`evidence/raw/out-20261114050739-e0229u-apply-core-tuaa.json`
  内 `ev_4fe7445f…` FUN_6f6c5990 伪码全文——0x18 步长**整槽覆写**
  （`*puVar1=*param_1; puVar1[1]=…; FUN_6f6e33a0(mods 拷贝); puVar1[5]=…`）
  ⇒ 同键后记录**整体替换**前记录（早记录不相交字段不存活）。此为
  「同表同键多记录=末记录整替」闭合面的直接依据。
- 在库对照面（只读不修改）：`crates/war3/src/objdb.rs`
  `UnitObjDb::effective_field`/`map_record`（读侧组合实现，含标准值——
  本模型不重复该域）。

## 证据契约（覆盖序闭合面边界）

**已闭合（可实现为 Effective）**：
1. 同表同键多记录 → 末记录**整槽替换**胜出（raw ev_4fe7445f 直证）；
2. 归一化产物=双数组各自键控去重（FUN_6f6e5ca0/FUN_6f6c5990 体级）；
3. Own 单来源条目 + 值语义已证（type 0/1/3 且无辅对）→ Effective
   （原始值保留：Int=u32 原值/Real=f32 位原值/Str 原串，零 MetaData 解释）。

**未闭合（不可进入 Effective，结构化分流）**——缺口登记=`object_merge.rs`
`MERGE_ORDER_GAPS`（6 条，测试断言在册）：
1. **条目级施加序**：同一记录内同 fourCC 多条目 → Conflict(SameRecordEntryOrder)；
2. **跨表组合施加序**：基侧原版表/被遮蔽原版表/基侧修改表记录与本记录
   竞逐 → Conflict(CrossSourceComposition)；
3. **基侧适用性**：仅基侧定义、对象=修改表新建（施加产物双数组独立+查询
   getter 未逐体）→ Pending(BaseSideApplication)；
4. **同 id 双表并存**：原版表 +0 键=修改表 +4 新 id 同值（归一化不消解）
   → Pending(ShadowedOriginalRecord)；
5. **custom→custom 基链**：基 id 亦有修改表记录，零证据 →
   Pending(CustomBaseChain)；
6. **在库门与 objdb 分歧**（模型边界注记）：在库门 FUN_6f6d5740 独立模型
   不评（标准库在档性=objdb 域）；objdb `effective_field` 同键多记录
   **全量贡献**读法 vs 本模型 raw **整槽替换**——同键多记录不相交字段面
   分歧（objdb 下早记录字段存活、本模型不存活），objdb.rs 禁改归其归属窗
   裁决。

## 实现范围

- 新建 `crates/war3/src/game_session/object_merge.rs`：MergeModel（胜者
  收集：修改表 +4 键优先→原版表 +0 键；组合面三来源固定序收集）+ 五态
  FieldBinding（Effective/Missing/Unknown/Conflict/Pending）+ 来源标识
  （RecordTable/RecordRelation/WinnerRecord/FieldSource）+
  EntityTemplate/UnresolvedDefinition。零 crate 依赖（仅 objdata）。
- 新建 `crates/war3/tests/object_merge_e0229.rs`：七类测试（任务书口径，
  合成输入零语料依赖）。
- **挂载形态**：object_merge.rs 未入 lib 模块树（`game_session` 声明位与
  lib.rs 均不在本刀白名单），测试 `#[path]` 双编译（objdata_e0229/
  world_entities 晋升前先例同型）；晋升归后续窗。
- **禁改面核对**：objdata.rs/objdb.rs/entity_store.rs/world_entities.rs/
  world_entry.rs/lib.rs/HUD/渲染/JASS 零触碰；git status 仅新增两文件
  （他窗在途件不碰不代提交）。
- **红线沿守**：不生成单位行为/技能公式/攻击属性/AI；不触标准库值/
  MetaData 解释（读侧组合含标准值=objdb 域）。

## 验证结果（实际输出）

- `cargo test -p war3 --test object_merge_e0229` → **7 passed; 0 failed;
  0 ignored**（空修改表/单字段覆盖/多字段覆盖+同键整替/未知字段
  Code2+辅对/冲突+Pending 三态断言不可进入 Effective/缺定义拒绝实例化/
  双跑一致）。
- 同域回归：objdata_e0229 **14/14** + objdb_e0229 **4/4** +
  game_session_objdata_e0229 **5/5** + world_entities_e0229 **6/6**。
- `rustfmt --check crates/war3/src/game_session/object_merge.rs
  crates/war3/tests/object_merge_e0229.rs` → exit=0（测试文件初跑 5 处
  换行已就地格式化后复查 clean）。
- lib 零改动（休眠文件不入 lib 模块树），全套件面无回归风险；全量
  `./war3rs.ps1 test` 本刀未跑（共享树他窗在途 .cargo/config.toml 与
  vm_exec.rs 编译态归属他窗，全量门禁归收口窗）。

## 未决项（=MERGE_ORDER_GAPS 六条，消费侧待证据）

- 条目级施加序/跨表组合施加序/基侧适用性/同 id 双表并存/custom 基链：
  全部待引擎 cell 写侧（FUN_6f6e2cb0 下游）与查询 getter 族取证闭合；
  闭合前对应字段保持 Conflict/Pending，不进入 Effective。
- objdb 全量贡献读法 vs 本模型整槽替换的分歧：归 objdb 归属窗裁决
  （若裁决翻案，本模型同键整替面随 raw 伪码重核）。
- 本模型晋升 lib 模块树（game_session 声明位）：归后续窗。
