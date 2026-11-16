# 任务记录：doo 字段具名+变长行区消费刀（P2 装载/世界入口窗，2026-11-16）

## 目标

选缺口：**放置记录字段语义空洞**——E-0229 增补十三（取证刀X，2026-11-14）已把
`PLACEMENT_PENDING_FIELDS` 五项全部具名（事实E-2）并把两件移交工作移交归属窗
（消费注记七：mapload 变长行区+world_entities/entity_store 具名），截至本班
零消费。本刀=移交件收口，服务优先目标「装载成功→世界入口建立→首帧前状态可审计」
的第三段（放置记录可审计性从 raw 升级为具名）。

## 证据 ID 与依赖（纯消费，零新 REA job）

- E-0229 增补十三：事实C-2（行区读/写体逐体——FUN_6f7571c0/FUN_6f75ba60）、
  事实D-2（尾段双体——FUN_6f72f000/FUN_6f73a1d0）、事实E-2（七浮点/变体/旗标/
  行区字节/尾 u32 逐字段定名+六图值域双钉）、消费注记七（移交清单）。
- E-0229 消费注记五/六（前置：doo 放置面落码形态与六图钉值）+勘误三（头对位）。
- E-0212 刀1/刀15/勘正段（mapload doo 载体与头对位勘正）。
- w7 raw 复核：`evidence/raw/out-20261114141958-e0229w7-vt-impls-o7py.json`
  FUN_6f7571c0 伪码全文（本刀落码前逐句复核转录一致性）。
- 语料摘要权威：`evidence/summaries/e0229-doo-corpus-vtdoo.txt`（值域普查，
  断言 19/19 双跑同哈希）。

## 证据契约（刀面边界）

1. mapload：行区变长步行（v>6 1B+v>7 条目表）+尾段结构化（段头+条目段）；
   `doo_record_stride` 降级为语料 oracle；错误面 RecordsOutOfRange→
   TruncatedRecord/TruncatedTail。版本门 v∈{7,8} 维持（v>8 机械可推演但语料
   零样本不落——w3e v<11 同例）。
2. world_entities：PlacementFields 具名改形；PLACEMENT_PENDING_FIELDS 重整为
   剩余空洞；新增 PLACEMENT_FIELD_NAMING 已名锚表（10 行）。
3. world_prelude/game_session：注记与清单引用（`[&str;5]` 形状不变零破坏）。
4. 红线沿守：零行为（无移动/寻路/战斗/AI）；units.doo（未决14/15）不入本刀；
   生命%=放置档静态字段非运行期生命面。

## 实现范围

- `crates/war3/src/mapload.rs`：DooPlacement/DooRowArea/DooRowEntryTable/
  DooTailRegion 四新类型+DooRecord/DooFile 改形+parse_doo_file 步行化。
- `crates/war3/src/world_entities.rs`：PlacementFields 改形+两清单重整+模块
  边界注记更新。
- `crates/war3/src/world_prelude.rs`/`game_session/load.rs`：doc 注记。
- 测试：`world_entities_doo_e0229.rs`（8→10：+v8 条目表转录向量+六图值域聚合
  oracle）+`world_entity_state_e0229.rs` synth 适配+`mapload_e0212.rs`
  零改动（stride oracle 兼容）。

## 验证结果（实际输出）

- `cargo test -p war3 --test world_entities_doo_e0229` → **10 passed; 0 failed**
- 同域回归 9 套件全绿（81 测）：world_entities_e0229 8 / world_entity_state_e0229 5 /
  mapload_e0212 11 / world_state_e0212_e0229_e0231 5 / world_entry_e0231 10 /
  game_session_e0212 8 / game_session_objdata_e0229 4 / objdata_e0229 14 / objdb_e0229 4
- rustfmt（edition 2021）自有六文件 clean；`cargo check -p war3 --all-targets`
  本刀面零错零新警（余错=渲染链窗在途 render_game_frame/ChainStepReport，非本刀面）。
- 全量 `./war3rs.ps1 test`：见文末补记（共享树他窗在途状态）。

## 未决项

- v8 行区条目数>0 落地形态（语料零样本=沿留取证，合成向量仅锁转录形状）。
- 行区条目对内容语义；per-type 上限/缩放区间 SLK 列映射（增补十三未决16）；
  flags 高位；尾段条目业务（未决20）。
- kind2 宿主/units.doo（未决14/15）=独立刀；**wts 串表装载**=下一刀候选
  （E-0212 A11 状态机+勘正1 六图可读+事实Q-1 施加序；TRIGSTR 消费体未取=未决⑤）。

## 距离「真实进入一张地图」的硬条件

装载→世界入口→首帧前审计链在真档上已通（game_session 装载/世界预置/世界状态
快照全绿）。当前硬缺口=**世界推进面的时间戳源与开跑触发源**（E-0231
MISSING_INPUTS：now 值源写方未证⑧/开跑触发源——归 tick/取证窗，非本刀面）+
**实体→模型绑定**（渲染链窗沿留 U-ER-1，本刀已把放置实体字段面全部具名为其
输入侧）。本窗内下一硬件=wts 串表装载（地图元数据真名）。

## 登记面

- docs/evidence/e0229.md 消费注记九（认领+落码+验证+沿留）。
- docs/EVIDENCE.md E-0229 行增补列 token（外科 blob）。
- docs/TRACKS.md TR-BATTLE 刀行（外科 blob）。
- 提交=window_stage commit（临时 index+CAS；共享文件走预构造 blob）。

## 全量 test 补记（提交前回填）

本窗补记：`cargo check -p war3 --all-targets --target-dir target-route` 通过（仅既有测试 warning）。
针对性测试编译阶段受 Windows `link.exe` LNK1104 文件占用影响，未形成可执行测试结果；
`./war3rs.ps1 test` 同样受共享 `target/debug/deps` 并发链接锁影响失败，未见 Rust 编译错误。
