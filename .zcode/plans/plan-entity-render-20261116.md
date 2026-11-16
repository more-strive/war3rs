# 计划：EntityInstance → 模型渲染生命周期（E-0235 消费·实体渲染刀）

日期：2026-11-16。窗口：写码窗（纯消费零新 REA job）。归属：模型实体渲染生命周期刀。

## 目标

`EntityInstance`（E-0229 实体域，锚=`EntityId`）可绑定模型资源（MDLX 解析产物），
形成可审计的渲染生命周期：**绑定 → 动画（显式 GameTick 时间）→ 渲染快照 → 销毁释放**。

六项边界（任务给定）：

1. EntityInstance 可绑定模型资源；
2. 模型缺失/纹理缺失/节点缺失三失败面显式（结构化错误，不静默）；
3. 动画时间=显式 GameTick 时间输入（零墙钟）；
4. EntityInstance 销毁时释放渲染绑定；
5. 只实现模型绑定、动画、渲染快照；
6. 不实现单位移动、战斗、寻路、AI。

## 证据依赖（全部在库，零新取证）

- **E-0235 刀10·⑤班**（`render/anima.rs` 骨架求值+CPU 蒙皮承载面；其工程承载
  声明〔线性插值承载/四元数 wxyz 布局未证/GNDX 单骨刚性/序列选一=首循环〕
  全部继承，本刀不新增承载声明、不开新语义）；
- **E-0235 刀2/刀3**（`render/model3d.rs` `ModelMesh::build`=GEOS 合批+材质配对
  三源定谳+纹理槽解析；灰部件回退=刀3 既有承载）；
- **E-0229 增补十二 + world_entities**（EntityInstance/EntityId 形状；实体=静态
  审计对象零行为——本刀不越界）；
- **E-0231/E-0212 tick 纪律**（帧驱动时间戳显式输入、零墙钟——快照时间入参
  沿用同族口径 `i32` 毫秒）。

## 证据空洞（未决项登记，本刀不实现不猜测）

- **U-ER-1 实体→模型路径解析源**：原版「单位/装饰对象的模型 .mdx 路径来自哪个
  数据字段」（UnitUI/DoodadData 侧 file 域候选）零取证——本刀绑定 API 收
  **显式已解析资源**（`ModelResource`），路径解析面沿留（补录走
  「查库→投 job→登记」循环）。
- **U-ER-2 引擎侧实体渲染生命周期真身**：运行期对象 vt+0x10c=动画求值真身
  （E-0235 ah/ai/aj 沿留①）与实体渲染对象的创建/释放站未取——本刀生命周期
  形状=工程承载，引擎真值待证后升级。
- **U-ER-3 实体级序列选择**：原版按单位状态切 Stand/Walk 等序列的机制未证
  （=单位行为面）——本刀动画=anima.rs 既有「首循环序列」承载，不实现序列
  状态机（任务边界 6）。
- **U-ER-4 纹理缺失的引擎行为**：原版缺纹理时的呈现（垫图/拒绝/告警面）未证
  ——本刀=结构化记录（绑定报告+快照面），渲染垫图为刀3 既有白贴图承载。

## 落点（归属文件）

- 新增 `crates/war3/src/render/entity_render.rs`（本刀唯一行为文件；
  `anima.rs`/`model3d.rs` 零改动——纯顶层消费）。
- 新增测试 `crates/war3/tests/entity_render_e0235.rs`。

### 接线请求（本窗不改，归 lib/render 归属窗）

`crates/war3/src/render/mod.rs` 未列本刀可改清单——模块暂不经 lib 编译，测试经
`#[path = "../src/render/entity_render.rs"]` 双编译承载（沿 tick_runtime_e0231 /
game_host 先例）。**晋升请求**：render/mod.rs 增 `pub mod entity_render;` +
再导出，并把模块内 `war3::` 前缀改写 `crate::`（自名路径 lib 内 E0433 实测，
宿主装配班先例）。

## API 契约（写码前定案）

```rust
pub enum ModelResource { Present(MdlxModel), Missing { path, reason } }
pub enum BindError { ModelMissing{..}, NodeMissing{..}, AlreadyBound{..}, EntityNotBound{..} }
pub struct EntityRenderRegistry; // bind / destroy / snapshot / audit
pub struct BindReport;           // node_count/period_ms/parts/vertices/missing_textures/animated
pub struct EntityRenderSnapshot; // entity/obj_id/game_time_ms/anim_time_ms/period_ms/
                                 // animated/vertices{pos+uv}/indices/parts/bone_matrices/
                                 // missing_textures + stats()
```

- 绑定：`bind(entity, obj_id, ModelResource, supplied_textures)` →
  `Result<BindReport, BindError>`；
  - `ModelResource::Missing` → `ModelMissing`（绑定拒绝）；
  - GNDX 骨下标 ≥ 骨架节点数（节点域在场时）→ `NodeMissing`（绑定拒绝）；
  - 零节点模型 GNDX 不消费（bind pose 承载，声明）；
  - 已绑定再绑 → `AlreadyBound`（须先 destroy）；
  - 纹理：`ModelMesh::texture_paths` 中未 supplied 的路径 → 软记录
    `missing_textures`（报告+绑定审计+快照部件面三处可见）；灰部件
    （replaceable≠0/无层）=刀3 既有回退不入缺失面。
- 快照：`snapshot(entity, game_time_ms: i32)` → `Result<Snapshot, BindError>`；
  时间=**显式入参**（调用方=帧驱动 ts_ms 同族），模块零墙钟；`anim_time_ms`=
  序列域折算值（`rem_euclid(period)`），两值都入快照供审计；顶点=CPU 蒙皮后
  `{pos3,uv2}`（静态模型=bind pose）；快照自含（vertices+indices+parts）。
- 销毁：`destroy(entity)` → `Result<(), BindError>`；移除绑定=释放
  （mesh/skeleton/bone 表随绑定 drop）；未绑定 → `EntityNotBound`。
  仓侧实体销毁→渲染释放的宿主接线=后续装配窗（本刀提供释放原语）。

## 验收输入/预期（测试落档）

真档锚（`war3.mpq` `UI\Glues\MainMenu\MainMenu3d\MainMenu3d.mdx`，2142419B，
sha256 `cc2f5bc7…89bf6a`，缺席=skip-with-reason 沿惯例）：

1. 绑定成功：BindReport nodes=385（BONE 374+HELP 11，刀4 锚）、parts=33、
   vertices=9307（刀2 锚）、animated=true、missing_textures 空（TEXS 全 supplied）；
2. 纹理缺失面：supply 空 → missing_textures=ModelMesh::texture_paths 全集，
   快照部件 `Missing{path}` 态计数对齐；
3. 动画时间：同 game_time 双快照逐字节相等（确定性）；`t` 与 `t+period` 快照
   相等（周期折算不变式）；快照回填 `game_time_ms`/`anim_time_ms`；
4. 销毁：destroy 后 snapshot/二次 destroy → `EntityNotBound`；他实体不受扰；
   destroy 后重绑成功（生命周期闭环）；
5. 合成失败面（直构 MdlxModel）：`ModelResource::Missing`→`ModelMissing`；
   GNDX 越界→`NodeMissing{node,node_count}`；双绑→`AlreadyBound`；
   未绑快照→`EntityNotBound`；
6. 静态模型（零骨）：bind pose 快照=mesh 顶点原值（皮肤恒等）。

验证口径：`cargo check -p war3 --all-targets` + 触及套件
`entity_render_e0235`+同域回归（`model_mdlx_e0235`）+ `cargo fmt` 触及文件
（聚焦验证口径令：不跑全量，全量归收班）。

## 任务记录

- 2026-11-16 计划定案，证据契约先行（本文件）；U-ER-1..4 空洞登记在案。
- 2026-11-16 落码收口：`render/entity_render.rs`（零 lib 注册，测试 `#[path]`
  双编译）+`tests/entity_render_e0235.rs` 8 测；`anima.rs`/`model3d.rs` 零改动
  （纯顶层消费；共享树内 model3d.rs 在途 +45 差异=frame3d 窗所属，未触碰）。
- 验证（冻结树 HEAD `523ac715` + 本刀三文件单一变量，
  `CARGO_TARGET_DIR` 隔离）：`entity_render_e0235` 8/8（真档锚 nodes=385/
  parts=33/verts=9307 实跑非 skip）+同域 `model_mdlx_e0235` 19/19+`anima`
  lib 单测 4/4+`cargo check --all-targets` 绿（glue_bnet 1 警=HEAD 既有）。
  共享树同轮曾 8/8 绿后被他窗在途编辑（netcmd 改名/frameui backend 派生）
  挡 lib——非本刀面（本刀文件不入 lib 编译图），按冻结树配方收口。
- 提交清单（三文件）：`crates/war3/src/render/entity_render.rs`、
  `crates/war3/tests/entity_render_e0235.rs`、本计划文件。

## 收口注记（2026-11-16 渲染链接线收口刀）

尾节「接线请求（本窗不改，归 lib/render 归属窗）」已由渲染链归属窗执行：`render/mod.rs` 增 `pub mod entity_render;`+再导出（BindError/BindReport/BindingAudit/EntityPartSnapshot/EntityRenderRegistry/EntityRenderSnapshot/EntitySnapshotStats/ModelResource/PartTexture），模块内 `war3::` 前缀改写 `crate::`，`tests/entity_render_e0235.rs` 撤 `#[path]` 双编译改 `war3::render::entity_render` 正式引用，Cargo.toml `[[test]]` 注册（required-features=["render"]）。语义零改动；冻结 worktree 验证 entity_render_e0235 8/8（真档层+合成层照旧）+同域回归全绿（见 plan-render-wiring-20261116.md）。U-ER-1..4 沿留不变。
