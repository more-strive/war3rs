# 计划：实体模型绑定刀面（E-0229 × E-0235 消费·entity_render 沿留闭合）

日期：2026-11-16。窗口：写码窗（纯消费零新 REA job）。归属：实体模型绑定刀。

## 目标（任务六项）

1. 查明对象类型、模型路径、变体和玩家颜色的证据链；
2. 将 `EntityStore` 实体映射到已证 MDX/MDL 模型；
3. 接入位置、旋转、缩放、动画序列；
4. 缺失模型显式记录，不静默使用错误模型；
5. 先查 E-0229、E-0235、entity_render 未决项（已查）；
6. 明确区分「显式语料模型」与「真实实体驱动模型」。

## 证据链核对结果（查库先行，零新取证）

| 维度 | 结论 | 依据 | 处置 |
|---|---|---|---|
| 对象类型 | **已证** | E-0229 事实F-2（doo type 4CC 插入键 FUN_6f757030）/事实X-1（描述符↔工厂）/增补十三 事实A-2（定义门 FUN_6f751980）；产品面 `EntityInstance.obj_id` + `DooFamilyBands.resolve` | 直接消费，入绑定审计 |
| 变体 | **字段已证 / 映射未证** | E-0229 事实E-2（第二 u32=变体选择，语料 0..9）；未决16（per-type 上限/变体 SLK 列映射 `vt+0xdc` 未逐体） | 具名值入审计；「变体→模型路径」显式标未证，不猜 |
| 位置/旋转/缩放 | **已证** | E-0229 事实E-2 七浮点定名表 + 六图语料值域双钉；产品面 `DooPlacement` | 构造 `ModelTransform`（T+S+Rz）接入快照 |
| 模型路径（实体驱动） | **未证（U-ER-1）** | UnitUI/DoodadData `file` 域零取证（plan-entity-render U-ER-1 在案）；事实W-1 只证 MetaData 映射机制，`usca→modelScale/real` 非 file 域 | 显式 `Unresolved`，禁止凭 fourCC 猜路径 |
| 玩家颜色（实体染色） | **未证** | 库内仅 UI 队伍颜色（E-0163/E-0195）、JASS `ConvertPlayerColor` 句柄（E-0211）、UnitUI 英雄界面 `green`（E-0229 事实W-1 样例）——均非实体渲染染色 | 显式记未证，不产颜色值 |
| 动画序列 | **解析已证 / 实体级选择未证（U-ER-3）** | E-0235 刀1（SEQS 全字段）/刀10·⑤班（首循环序列承载）；`Skeleton::period_ms` = 首个 non_looping==0 序列 | 首循环承载入审计，实体状态驱动选择标未证 |

## 证据契约（刀面边界）

- **两来源两分（任务红线 6）**：`ModelSource::ExplicitCorpus{evidence}`（调用方显式声明 obj_id→已证语料模型路径+证据锚，如 E-0235 锚一 `MainMenu3d.mdx` cc2f5bc7…、锚二 `HeroArchMage.mdx` 693d6a43…、`game_frame::PROVEN_MODEL_MPQ_PATH`）与 `ModelSource::EntityDriven`（引擎从对象数据解析，U-ER-1 未证）——后者只产 `Unresolved`，**永不产猜测路径**。
- **解析三态**：`Resolved`（命中显式声明）/`Unresolved`（U-ER-1，附 reason）/`Missing`（声明命中但资源缺失，交 `BindError::ModelMissing` 拒绝）——无静默回退。
- **放置变换**：`ModelTransform` 由 `DooPlacement` 七浮点构造（T=xyz、S=scale_xyz、Rz=rotation）；轴向（单角→Z yaw）与 scale==0（引擎随机，未证）=工程承载声明。静态放置承载，非运行期移动（红线 5/6）。
- **序列绑定**：`SequenceBinding` 取首循环序列（name/interval/non_looping）+来源 `FirstLoopCarry`；实体级 Stand/Walk 状态选择=U-ER-3 未证显式登记。
- **玩家颜色**：`PlayerColorEvidence::Unproven` 显式承载，不产任何颜色值。
- **零行为**：无移动/战斗/寻路/AI/世界推进；只做绑定解析+静态变换+快照审计。

## 落点（归属文件）

- 新增 `crates/war3/src/render/entity_binding.rs`（解析层；依赖 world_entities/mapload/model，单向不被 entity_render 反向依赖）。
- `crates/war3/src/render/entity_render.rs`：加 `bind_with_plan`（携带 transform+sequence），`snapshot` 应用静态变换，快照/报告加审计字段；`bind` 保留原签名委托 identity（既有 8 测零改）。
- `crates/war3/src/render/mod.rs`：注册+再导出（render 模块内）。
- 新增 `crates/war3/tests/entity_model_binding_e0229_e0235.rs` + Cargo.toml `[[test]]` 注册（测试基础设施）。
- 本计划文件（任务记录）。

## 验收输入/预期

真档（缺席 skip-with-reason）：Booty Bay `war3map.doo` rec0（LTlt, variant 4, placement `[-9088,-4160,292.625,4.7123895,1.0470535×3]`）经 `EntityStore::instantiate_placement` 物化；模型=E-0235 锚一 `MainMenu3d.mdx`（2142419B，cc2f5bc7…）。

1. 空显式表解析真实 LTlt 实体 → `Unresolved`（U-ER-1），对象类型/变体/放置已证面仍可读，玩家颜色/变体映射/序列选择三未证面显式；
2. 显式声明 LTlt→已证模型 → `Resolved{ExplicitCorpus{evidence}}`，两条来源可辨；
3. `bind_with_plan` + `snapshot`：顶点=`ModelTransform::apply`(局部顶点)，真档七浮点逐值对拍；同输入双跑全等；序列=首循环 carry；
4. 声明命中但模型资源 `Missing` → `BindError::ModelMissing`，零错误绑定残留；
5. 显式声明表去重/审计面（条目数、按 obj_id 查）；静态零变换模型=局部原值；
6. 未证面常量（U-ER-1/reason 文案）机器可核对。

验证口径：`cargo check -p war3 --all-targets` + 新套件 + 同域回归（`entity_render_e0235`/`world_entities_doo_e0229`/`model_mdlx_e0235`）+ `cargo fmt` 触及文件。

## 任务记录

- 2026-11-16 计划定案，证据契约先行；查库结论：对象类型/变体字段/放置七浮点已证，模型路径（U-ER-1）/玩家颜色/实体级序列（U-ER-3）未证，不补不猜。

### 落码收口（2026-11-16 实体模型绑定刀）

- 新增 `render/entity_binding.rs`（解析层：`ModelSource` 两分 / `ModelResolution` 三态 /
  `ModelTransform` 七浮点→T·Rz·S / `BindingEvidence` 四维+三未证 / `ModelBindingTable`
  显式声明 / `first_loop_sequence`）。`entity_render.rs` 加 `bind_with_plan`（三态硬门）
  + 快照应用静态变换 + 来源/序列/变换审计字段；`bind` 旧签名保留委托单位变换。
  `render/mod.rs` 注册+再导出；Cargo.toml `[[test]]` 注册新套件。
- **真档验收**（Booty Bay doo rec0 LTlt + MainMenu3d.mdx 锚一，均实跑非 skip）：
  空表→`Unresolved{U-ER-1}`；显式声明→`Resolved{ExplicitCorpus{evidence}}`；
  七浮点逐值（T=[-9088,-4160,292.625]/Rz=3π/2/S=1.0470535²）；真档绑定
  nodes=417/parts=33/verts=9307 + 来源/序列/变换回放 + 跨绑定逐顶点世界值对拍；
  缺失两态（Unresolved/Missing）与资源缺席双门→`ModelMissing` 零残留。
- **验证实际输出**（隔离 `CARGO_TARGET_DIR=D:/tmp/w3tgt-bind`，`CARGO_INCREMENTAL=0`）：
  新套件 `entity_model_binding_e0229_e0235` **9/9**；同域回归 `entity_render_e0235` **9/9**、
  `model_mdlx_e0235` **19/19**、`world_entities_doo_e0229` **10/10**（合计 47/0）；
  `cargo check -p war3 --all-targets` 全过（仅他窗既有 warning：glue_bnet/p1_menu_chain/
  jass_compiler）；`rustfmt --edition 2021` 触及四 Rust 文件 clean。
- **未决沿留（不实现不猜测）**：U-ER-1 实体→模型路径源（file 域零取证，需补录走
  「查库→投 job→登记」循环）；玩家颜色实体染色；实体级序列选择 U-ER-3；变体→
  模型映射 E-0229 未决16；旋转轴向（单角→Z yaw 承载）与 scale==0 随机区间未逐体。
- **共享树纪律**：`render/mod.rs`/`Cargo.toml` 含并行地形纹理窗在途 WIP
  （`terrain_art`/`terrain_textured`/`render_terrain_texture_e0212`）——本刀只施加
  自身 hunk，不代提交他窗改动；`entity_render.rs` diff 全属本刀。本刀不触
  EVIDENCE.md/TRACKS.md（任务文件白名单限定）。
