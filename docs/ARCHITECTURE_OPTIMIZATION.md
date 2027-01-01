# 架构复查与优化候选登记

建档：2026-12-28。基准：`54774b85d`（main；建档时工作树干净，读数均为该 commit 实测）。

性质：**工程维护层**——记录 2026-12-28 架构复查的实测读数、优化候选（O-ID）与「保持不动」边界。不改行为代码、不投 REA、不跑全量门；不自成行为/验收依据——证据事实以 [`EVIDENCE.md`](EVIDENCE.md) 为准，行为完成度以 [`matrix.md`](matrix.md) 为准，立项以 [`PROJECT.md`](PROJECT.md) 为准；结构现状说明见 [`ARCHITECTURE.md`](ARCHITECTURE.md)，文件组织规范见 `PROJECT.md`「Rust 文件组织与代码顺序」＋[`CODE_AUDIT.md`](CODE_AUDIT.md)，公共项目录见 [`CONVENTIONS.md`](CONVENTIONS.md)。

## 用法（后续窗口必读）

- 开工前查本文 §2 候选表；命中本任务触及面的候选，按「建议动作」在**归属范围内**顺手执行，并在提交信息/任务记录引用 O-ID。
- 新候选按同格式登记（O-ID 递增，读数注明日期与 commit）。消案不删行：状态改「已消案」并注提交短哈希。
- 候选不是行为契约：行为、状态机、坐标、时序等仍只由 REA 与资源解析证据确定。纯搬家/文档/构建配置类刀无需新证据（`AGENTS.md` 写码纪律），行为相关项仍须先取证。
- 多窗纪律不变：每窗只改自己文件范围（`docs/COLLABORATION.md`）；不跑全量门；`O-3` 这类构建/测试组织变更须先量测、后分刀。

## 1. 现状实测读数（2026-12-28 @ `54774b85d`）

### 1.1 规模

| 项 | 实测 |
|---|---|
| workspace | 2 个 crate：`crates/war3`（核心库 + 3 bin + 4 example）、`crates/war3-recorder`（原版侧动态验证工具） |
| `crates/war3/src` | 1,118 个 `.rs`，467,335 行 |
| `crates/war3/tests` | 644 个 `.rs`（其中 `tests/*.rs` 顶层 573 个＝Cargo 自动测试目标），434,638 行 |
| 测试函数 | `src` 内 `#[test]` 1,434 条；`tests/` 内 `#[test]` 5,231 条 |
| `lib.rs` 顶层 `pub mod` | 69 个（另有 `bin/` 与 4 个 example） |
| 超 1000 行源文件 | 33 个（含 2 个测试外移件；对照 `CODE_AUDIT.md` 已登记 16 个 → **17 个未登记**，见 O-2） |

源目录前 9 名（行数 / 文件数）：

| 目录 | 行数 | 文件数 |
|---|---:|---:|
| `world_runtime/` | 94,180 | 237 |
| `render/` | 72,630 | 189 |
| `glue/` | 49,334 | 119 |
| `menuflow/` | 39,478 | 89 |
| `script_runtime/` | 35,369 | 80 |
| `game_hud/` | 26,762 | 72 |
| `game_input/` | 20,727 | 29 |
| `bin/` | 13,683 | 23 |
| `fdf/` | 13,551 | 41 |

### 1.2 构建与门禁

- `war3` 默认 feature＝`render`（wgpu `=30.0.2`、winit `=0.30.13`、pollster `=0.4.0`）。可选门：`win32`、`fontraster`、`harness`、`harness-render`。
- `./war3rs.ps1 test`＝`cargo test --workspace`：`war3` 实际在 `render + harness` 下编译（`war3-recorder` 依赖统一拉启 `harness`）；**`win32` / `fontraster` / `harness-render` 不在默认门禁内**（`fontraster`/`win32` 仅 `package-milestone` 的 `--features render fontraster win32 --bin game_client` 构建覆盖）。
- 已实施、保持勿回退的构建配置：`[profile.dev.package.war3] opt-level=1`＋依赖 `opt-level=2`；`[profile.test] debug = "line-tables-only"`；`.cargo/config.toml` `build.jobs = 8`；关键依赖精确钉版（`jpeg-decoder`/`wgpu`/`winit`/`pollster`/`sha2`/`freetype`）；核心解析面零第三方依赖、JSON 仅 `harness::json`（无 serde）。
- 仓库当前**没有 CI workflow**（`.github` 已删除；`git log` 见「删除ci/cd」），但 `rust-toolchain.toml` 注释仍引用 `.github/workflows/ci.yml`（文档漂移，O-1）。

### 1.3 模块依赖面（近似读数）

口径：按行去 `//` 注释后统计 `crate::<顶层模块>` 文本引用，汇总跨顶层模块边。共 **310 条**跨顶层模块边。

- 入度（被依赖）前 10：`glue` 421、`world_runtime` 341、`render` 307、`fdf` 289、`font` 134、`model` 79、`game_input` 62、`jass` 56、`mapload` 51、`game_session` 51。
- 出度（依赖他方）前 10：`menuflow` 977、`script_runtime` 303、`render` 283、`game_hud` 201、`world_entry` 194、`glue` 137、`game_input` 90、`world_runtime` 86、`game_session` 49、`world_state` 33。
- 顶层双向依赖对 **18 对**。最大者 `script_runtime ↔ world_runtime`（228 / 18）：属「VM 执行 ↔ 世界模拟」核心耦合，反向 18 条集中在 `jass_math`（共享三角/软浮点原语）、`jass_rng`、`stream_vm`/`tick_exec` 宿主桥。其余多属领域契约（`glue ↔ window` 观察者/事件、`audio ↔ glue`、`dialog ↔ glue`、`game_input ↔ input_ring`、`camstate ↔ game_input`、`entity_store ↔ world_entities`、`world_entry ↔ world_state` 等）或可收敛的小反向边（O-5）。
- 分层总体成立：`pe`/`mpq`/`fdf`/数据解析类为下层，UI/渲染/会话在上；例外集中在 O-5 列出的 4 类小反向边。

### 1.4 文档与台账现状

- [`ARCHITECTURE.md`](ARCHITECTURE.md)：正文为 2026-11-25 快照（局部状态句对齐到 12-10 读数），lib.rs 现有 69 个顶层模块中 `cmd_observer`、`devchain`、`math`、`objability`、`objinfo`、`objtxt`、`player_race`、`seqreq`、`world_order` 9 个未出现；12-11 第三轮拆分后的子目录（`render/drawpass`、`render/lightning_strip`、`world_runtime/unit_anim` 等）多数未列；§5 的测试读数（886 条等）已过期。
- [`CODE_AUDIT.md`](CODE_AUDIT.md)：>1000 行台账停在 12-14 第四轮；此后新增 17 个未登记（O-2）。
- [`CONVENTIONS.md`](CONVENTIONS.md) §5「重复点欠账」9 条：2026-12-28 逐条实测**全部仍在案**（见 O-7）。

## 2. 优化候选总表

优先级：P1＝当前直接放大开发/编译/检索成本；P2＝显著但需量测或归属窗配合；P3＝低风险欠账、顺手消化。

| ID | 类别 | 候选 | 优先级 | 状态 |
|---|---|---|---|---|
| O-1 | 文档 | 架构文档漂移（`ARCHITECTURE.md` / `lib.rs` 头注 / `rust-toolchain.toml` 注释） | P1 | 部分处理（本文建档＋指针；正文全量刷新待文档账目窗） |
| O-2 | 代码组织 | 12-28 盘点的 17 个 >1000 行源文件漏登项；3 个第四轮待评估项 | P1 | 部分处理（对局窗口、世界装配、世界状态、地形投影已拆分） |
| O-3 | 测试构建 | 573 个集成测试二进制（每个全链 `war3`）链接扇出 | P2 | 待量测 |
| O-4 | 编译复用 | `#[path]` 双编译核心模块（`compiler.rs`×30、`script_bootstrap.rs`×29、`session_hud.rs`×3） | P1 | 已消案（2026-12-28，`e54096f9af45`） |
| O-5 | 模块分层 | 跨层小反向依赖 4 类（`fdf→glue`、`glue→render`、`camstate→render`、`render/seqreq→script_runtime`） | P2 | 部分处理（2026-12-30 UI 三处已迁移；矩阵/RNG 沿留） |
| O-6 | 测试公共项 | 测试内 `sha256_lf`（46 文件）/本地 `sha256` 副本 → 收口 `tests/common` | P3 | 待归属窗顺手 |
| O-7 | 重复欠账 | `CONVENTIONS.md` §5 九条（实测全部仍在） | P3 | 待归属窗顺手 |
| O-8 | 测试文件 | 巨型单测试文件（最大 10,205 行）迁子模块目录 | P2 | 待归属窗 |
| O-9 | 门禁 | `fontraster`/`win32`/`harness-render` 不在默认门禁（已知边界） | P3 | 维持现状（配方已记） |
| O-10 | 台账防漂移 | 可选：为「超 1000 行登记」「文档引用」加轻量机械校验 | P3 | 待评估 |
| O-11 | 战略项 | 单 crate 按 core/render 拆库（非当前瓶颈） | P3 | 暂不启动（先看 O-3/O-4 效果） |
| O-12 | feature 边界 | `game_input/hotkey_load.rs` 四处无门引用 render 门后的 game_hud 常量 | P2 | 已消案（2026-12-30，共享锚归输入域） |

### O-1 架构文档漂移

- **事实**：`ARCHITECTURE.md` 自述为 2026-11-25 快照；`lib.rs` 头注仍自称「P0 骨架」并逐条描述早期模块状态（如 `script_runtime`「非完整 VM」）；`rust-toolchain.toml` 引用已删除的 CI workflow；本文 §1 是最新实测读数。
- **建议动作**：归属文档账目窗按 §1 刷新 `ARCHITECTURE.md`（补齐 9 个缺失顶层模块与 12-11 后子系统目录；测试读数改为标注日期与来源），`lib.rs` 头注改为指向模块清单文档，`rust-toolchain.toml` 去掉失效 CI 引用。
- **边界**：纯文档，无需行为证据；本次仅新增本文并在 `ARCHITECTURE.md`/`CONVENTIONS.md`/`AGENTS.md`/`README.md` 加指针，未重写正文。

### O-2 超 1000 行文件台账回胀

- **事实**（2026-12-28 实测，`CODE_AUDIT.md` 未登记 17 个）：

| 文件 | 行数 | 初判 |
|---|---:|---|
| `game_input/ability_override/census.rs` | 3,340 | 全谱机械转录表（零行为），倾向登记例外 |
| `bin/game_client/windowed.rs` | 2,109 | 2026-12-30 已拆分，入口 420 行，见 [`CODE_AUDIT.md`](CODE_AUDIT.md) |
| `bin/game_client/world_build.rs` | 1,706 | 2026-12-30 从 1794 行拆至入口 820 行，见 [`CODE_AUDIT.md`](CODE_AUDIT.md) |
| `render/drawpass/q2_lease.rs` | 1,506 | 纯数据消费端形状（零 wgpu），先判表/逻辑 |
| `audio/notif_upstream.rs` | 1,388 | 五体转录纯模型层，先判表/逻辑 |
| `render/terrain_shadow_projection.rs` | 1,374 | 已拆分，入口 568 行，见 [`CODE_AUDIT.md`](CODE_AUDIT.md) |
| `render/drawpass/batch.rs` | 1,250 | 纯数据消费端形状，先判表/逻辑 |
| `game_hud/cmdbar_emit_chain.rs` | 1,237 | 发射链逻辑，可拆 |
| `world_state.rs` | 1,195 | 2026-12-30 已拆分，入口 467 行，见 [`CODE_AUDIT.md`](CODE_AUDIT.md) |
| `render/drawpass/q2_farm.rs` | 1,166 | 纯数据消费端形状，先判表/逻辑 |
| `menuflow/sp_profile.rs` | 1,127 | 屏逻辑，可拆 |
| `game_hud/coccup.rs` | 1,119 | 屏/HUD 逻辑，可拆 |
| `render/model3d/pipeline.rs` | 1,097 | 管线/缓冲/shader 装配，可拆 |
| `glue/loadingpump.rs` | 1,084 | 装载泵逻辑，可拆 |
| `game_input.rs` | 1,043 | 输入域聚合根，可拆 |
| `game_input/ctrlgroup.rs` | 1,039 | 控制组逻辑，可拆 |
| `game_input/selection.rs` | 1,011 | 选择域逻辑，可拆 |

- 另有第四轮登记「待后续空闲窗评估拆分」3 项：`world_runtime/unit_attrs/mod.rs` 1,855、`menuflow/runtime/lan.rs` 1,930、`world_runtime/economy.rs` 1,074。`render/drawpass/` 三文件合计 3,922 行，宜按证据域一次性规划。
- **建议动作**：归属窗按 2026-12-04/12-11 同配方（`CODE_AUDIT.md`「复验口径」＋`.zcode/plans/split-w-20261211.md`：HEAD blob 行区间切出、token 恒等、`pub use` 路径恒定、隔离树验证、定向套件）拆分逻辑主导文件；纯证据表/单函数正身按例外条款登记 `CODE_AUDIT.md`「沿留」，不硬拆。禁止跨窗口改他窗在途文件。

### O-3 测试二进制数膨胀（573 个）

- **事实**：`tests/*.rs` 顶层 573 个自动测试目标；每个目标都单独链接完整 `war3`（默认含 wgpu/winit）；`Cargo.toml` 的 `profile.test` 注释记载 216 个二进制时 PDB 写量与 IO 洪峰已显著（12-16 已降为 line-tables-only），现数量约 2.65 倍。多窗并发下每次 `cargo test` 增量都要重链大量测试二进制。
- **建议动作（先量测后分刀）**：
  1. 量测：在单窗/隔离树记录 `cargo test -p war3 --no-run` 的链接耗时与 target 体积，对比 `--test <name>` 典型耗时。
  2. 候选：对低改动、纯断言型套件按域前缀聚合为目录 harness（`tests/<域>/main.rs` + `mod` 子模块，Cargo 视为单个测试目标）；按 `required-features` 同门归组；大/热点套件保持独立。
  3. 代价：目标内单个文件编译错误会阻塞整组；`cargo test --test <名字>` 粒度变化；须同步 `CONVENTIONS.md` §3 命名与窗口任务记录。未量测前不批量迁移。

### O-4 `#[path]` 双编译核心模块（2026-12-28 已消案）

- **处理结果（提交 `e54096f9af45`）**：
  - `script_runtime::compiler` 晋升 lib 正式模块：`script_runtime.rs` 新增 `pub mod compiler;`；编译器本体与 `compiler/{lexer,expr,stmt}` 保持原位；`war3_game.rs` 与 30 个测试源文件删除 `#[path = ".../script_runtime/compiler.rs"] mod compiler;`，统一改 `war3::script_runtime::compiler`。
  - `script_bootstrap`、`session_hud` 迁入 lib：`bin/game_client/script_bootstrap.rs`（735 行）→ `script_runtime/script_bootstrap.rs`（`pub mod script_bootstrap;`），`bin/game_client/session_hud.rs`（868 行）→ `game_hud/session_hud.rs`（`pub mod session_hud;`）；内部 `war3::` 路径改写为 `crate::`；`game_client`、30 个 `script_bootstrap` 消费测试与 3 个 `session_hud` 消费测试改 lib 路径。三模块 `#[path]` 双编译归零，共迁移 66 个测试源文件。
  - 保留项：`objdata.rs` 的 `#[path]` 是 `tests/objdata_e0229.rs` 钉死的「objdata 零 crate 依赖」契约（`CODE_AUDIT.md` 沿留），未动；`vm_exec.rs` 的 `#[path]`（`jass_vm_exec_e0211.rs`）不在本项清单、未动。
- **历史事实（建档时 2026-12-28 读数）**：编译器合计约 2,285 行经 `#[path]` 被 30 个测试重复编译；`script_bootstrap.rs`（735 行）被 29 个测试 `#[path]` 引入；`session_hud.rs`（868 行）被 3 个测试引入；估算每轮少编译约 9 万行重复副本。
- **验证（定向；全量未跑〔多窗口令〕）**：`cargo check -p war3 --lib --bins` 通过；触碰目标定向 check 通过（4 个既有红目标 `battle_boolexpr_e0211`/`jass_trigger_e0211`/`death_source_e0263`/`trigger_journal_e0211_e0231` 为 HEAD 既有接口漂移，非本项引入）；定向回归 `jass_compiler_e0211` 43、`jass_vm_exec_e0211` 7、`variable_events_e0242` 4、`game_client_script` 7、`game_hud_session_e0255` 7 全部 passed；详情见 `.zcode/plans/arch-opt-o4-20261228.md`。

### O-5 跨层小反向依赖

- **2026-12-30 处理**：`node_f32_prop` 归入 `fdf::tree`，`fit_text_ellipsis` 与私有辅助及原语义测试归入 `font::ellipsis`，`TEXTFRAME_CTOR_VT` 归入 `fdf::cframe::targets`。render/glue 原公开路径均显式再导出，FDF 两个消费方和 glue 控件改用领域单源。三处反向引用已移除，原函数体/常量/测试逐段恒等；定向验证见[任务记录](../.zcode/plans/ui-primitives-o5-20261230.md)。矩阵和 RNG 两类维持待归属状态。
- **建档事实（代码级，2026-12-28 去注释后实测；前两行已按上条处理）**：

| 反向边 | 边数 | 落点 | 处理建议 |
|---|---:|---|---|
| `fdf → glue` | 2 | `fdf/slot55/loading_band_fill.rs` 用 `glue::builders::TEXTFRAME_CTOR_VT`；`fdf/slot55/loading_row_content.rs` 用 `glue::lansession::lmjoin_sel_e0331::fit_text_ellipsis` | 证据常量锚移入 `fdf` 域（或 `framedef`）并由 `glue` re-export；文本省略拟合移入 `font` 文本布局或 `fdf` 布局面。归属窗做，纯路径迁移 |
| `glue → render` | 1 | `glue/widgets.rs::apply_menu_template_style` 内 `use crate::render::frameui::node_f32_prop`（FDF 节点属性读） | 该 helper 属 FDF 树读原语，移入 `fdf::tree`（或 `fdf` 导出）后 `glue` 不再依赖 `render` |
| `camstate → render` | 1 | `camstate/mouse_pan.rs` 用 `render::model3d::Mat4` | 几何矩阵类型下沉到 `math`（render 侧 re-export 兼容），对齐 2026-12-07 R1–R3 软浮点/真模/cvtt 下沉先例 |
| `render` / `seqreq` → `script_runtime` | 2 处 | `render/particle2.rs`、`seqreq.rs` 用 `script_runtime::jass_rng::{TableRng, RNG_TABLE}` | 引擎 RNG 单源（`jass_rng`）下沉 crate 根中立模块（如 `rng` 或 `math/rng`），`script_runtime` re-export 兼容；`world_runtime` 的 `jass_math` 三角原语同理可评估下沉 `math` |

- **已知契约性双向边（不列为欠账，勿当违规处理）**：`script_runtime ↔ world_runtime`（VM 执行 ↔ 世界模拟宿主桥，反向 18 条集中在 `tick_exec`/`stream_vm`/`jass_math`/`jass_rng`）、`glue ↔ window`（观察者/窗口消息 E-0102/E-0115 契约）、`audio ↔ glue`（屏音效消费）、`audio ↔ prefs`（偏好门控）、`dialog ↔ glue`、`game_input ↔ input_ring`、`camstate ↔ game_input`、`entity_store ↔ world_entities`、`world_entry ↔ world_state`、`glue ↔ game_hud`、`glue ↔ game_session`、`font ↔ render`（字形/layout 纹理）等。新增反向边时优先查本表与 O-5，能下沉共享原语就不要新增反向引用。

### O-6 测试公共辅助去重

- **事实**：`tests/common/mod.rs` 已有 `sha256`；仍有 11 个测试文件带本地 `fn sha256`，46 个文件各自定义 3 行包装 `fn sha256_lf`（过滤 `\r` 后调 `common::sha256`），另有 `sha256_hex` 27 文件、`fn repo_root` 78 文件、`fn read_evidence` 23 文件；349 个测试文件已声明 `mod common`。
- **建议动作**：在 `tests/common` 增 `sha256_lf_hex`（或 `sha256_lf`）等共享 helper；归属窗顺手把本地副本替换为 `common::` 调用，保留各测试原始输入、固定期望值与断言（同 `CONVENTIONS.md` §5 测试 SHA-256 条目口径）。

### O-7 `CONVENTIONS.md` §5 重复欠账仍全部在案

2026-12-28 复核（逐条实测仍存在，均继续由归属窗顺手消化，不另立窗）：

1. `Vec3` 别名 ×2：`game_hud/minimap.rs`、`render/terrain_cliff_band.rs`。
2. intern 同名异体 ×4：`fdf/slot55/bind.rs`、`script_runtime/stream_vm.rs`、`script_runtime/vm_exec.rs`、`world_runtime/spell/orders.rs`。
3. `u32_at` ×2：`model/reader.rs`、`model/layer_tracks.rs`。
4. `BitReader` ×2：`mpq/inflate.rs`、`mpq/huffman.rs`。
5. `from_effective_chain`：`font/misc_ui.rs`、`render/selection_circle/config.rs`。
6. statString 编解码：`glue/sp_meta.rs`、`glue/w3gs/stat_string.rs`。
7. 测试 SHA-256 副本：`tests/mpq_e0006.rs`、`tests/menu_lmcreate_widgets_e0325.rs`、`tests/menu_lan_subscreen_e0331.rs`、`tests/menu_chatroom_gamename_e0331.rs`（另见 O-6）。
8. UI 锚点槽装配：`render/atlas.rs`、`render/frameui/layout.rs`。
9. `glue/evtctx.rs` 零消费者：等待接线刀消费（登记面，非删除对象）。

### O-8 巨型测试文件子模块化

- **事实**（2026-12-28）：`tests/menu_chatroom_countdown_e0341.rs` 10,205 行、`battle_wsimsub_e0231.rs` 7,542、`render_splat_strip_e0313.rs` 6,775、`render_terrain_w13_e0300/vectors.rs` 5,625、`battle_hud_e0333.rs` 5,154、`jass_tick_exec_e0211_e0231.rs` 4,035、`attack_chain_e0257_e0247.rs` 3,805、`battle_blight_core_e0278.rs` 3,671、`render_terrain_cliff_shadow/vectors.rs` 3,292、`battle_unit_anim_e0332.rs` 3,124 等。
- **建议动作**：归属窗在新增段落前按既有先例（`tests/render_terrain_w13_e0300/`、`tests/quest_board_e0311/` 等目录＋子模块）拆分；纯搬运，测试名/断言/期望值不变；减少多窗同文件冲突与大文件阅读成本。

### O-9 默认门禁覆盖盲区（已知边界）

- **事实**：默认 `cargo test --workspace` 不编译 `fontraster`、`win32`、`harness-render` 门后代码（`README.md` 与 `ARCHITECTURE.md` §1 已声明）。
- **建议动作**：不做门禁改造（`AGENTS.md` 仅允许测试/编译/打包三个入口，多窗期不跑全量）；触及三门相关面时在任务记录标明并跑定向 `cargo check`/定向套件，例如 `cargo check -p war3 --features fontraster,win32`、`cargo test -p war3 --features harness-render --test <相关套件>`。收刀记录如实写「默认门未覆盖该门」。

### O-10 台账防漂移（可选）

- **事实**：证据索引有 `crates/war3/tests/evidence_index_format.rs` 回归锁；`CODE_AUDIT` 行数台账、`CONVENTIONS` §5 欠账表无机械校验，已出现 17 个 >1000 行文件漏登（O-2）。
- **建议动作**：若后续再出现回胀，可评估新增轻量工程测试（只读源码行数与文档，不锁行为），在 `war3rs.ps1 test` 下提醒补登；在此之前依赖本文候选表与收刀自查。需注意默认门与多窗令的兼容（测试须只读、快速）。

### O-11 单 crate 按 core/render 拆库（战略项，暂不启动）

- **事实**：`war3` 单 crate 467k 行、573 个测试二进制默认全部链接 `render` 依赖（wgpu/winit）；纯解析/数据测试也要为渲染依赖付编译与链接成本。
- **建议动作**：先执行 O-3/O-4 并量测；只有当链接/编译成本仍显著、且跨窗增量体验明显受损时，才评估拆出无渲染 core crate + `war3` 门面 re-export。风险：全 crate `crate::` 路径与证据测试装配面大、多窗并发迁移不可控。当前结论：**不做**。

### O-12 输入/HUD 的 feature 边界

- **事实（2026-12-30，`436aa9449`）**：`cargo check --offline -p war3 --lib --no-default-features` 基线 5 处 E0433，其中 O-5 的 `glue/widgets.rs` 一处已处理；余下 `game_input/hotkey_load.rs` 四处引用 `game_hud::cmdbar_bind::FINDBUTTON_VA` 与 `game_hud::resources::command_bar::{PUSH_FACE_AC790,BAR_SLOT_OFF,BAR_TAIL_TAG_OFF}`。game_input 无 render 门，game_hud 受 render 门控。
- **2026-12-30 处理**：复用 `game_input::layout_anchors::FN_FIND_BUTTON`，将 `PUSH_FACE_AC790`、`BAR_SLOT_OFF`、`BAR_TAIL_TAG_OFF` 原值/类型迁入同模块，HUD 旧路径再导出。hotkey_load 只引用本域单源，热键套件的 HUD join 断言按 render 门控；全部独立钉值与行为向量保留，默认 feature 未变。
- **验证与归档**：无默认 feature 的 lib check 通过、热键套件 16 passed；默认 render 下热键/输入/HUD 四套 69 passed，render+win32 lib check 通过；证据探针 90/90 与 351/351、五文件 rustfmt 与声明范围外非注释源码恒等核对通过。全量未跑（多窗口令）；详情与日志见 [任务记录](../.zcode/plans/input-hud-feature-o12-20261230.md)，认领释放。

## 3. 保持不动（防止未来误统一）

以下为既有规范/契约明确的有意形态，后续窗口**不要**当优化项合并或重排：

- 证据/数据表与单函数正身的行数例外（`jass/native_table.rs`、`framedef/attr_dispatch.rs`、`framedef/layers.rs`、`glue/cases/score_station.rs`、`script_runtime/stream_vm.rs` `dispatch_loop`、`menuflow/runtime/refresh.rs` `refresh`、`menuflow/assemble.rs` 主装配序 等，以 `CODE_AUDIT.md`「沿留判定」为准）——不得为凑行数拆散原版表或单函数转录体。
- 字节读取原语不合并、错误类型不共享、无根级 util/common/prelude、零 serde（`CONVENTIONS.md` §4）。
- `objdata.rs` 的 `#[path]` 双编译契约（`objdata_e0229` 钉死零 crate 依赖）。
- `tests/common` 的零依赖最小 SHA-256（测试间不引依赖；`harness/json` 自带严格子集解析器的同源纪律）。
- `use super::*` 跨文件 impl 拆分形态、目录模块根 `pub use` 再导出约定（`CODE_AUDIT.md`「组织约定补遗」）。
- 审计/台账测试的「不锁总数、只锁已清零族」口径（`native_coverage_audit_e0211`、`melee_closure_audit_e0269` 等）。
- feature 门的默认关语义（`win32`/`fontraster`/`harness-render` 不并入默认构建）。

## 4. 复验口径（按候选类型）

- 纯文档/登记（本文及指针）：无需行为证据、无需跑测试；`git diff --check` 无行尾/空白噪声，提交走 `scripts/window_stage.py commit`。
- 纯搬家/拆分（O-2/O-4/O-5/O-8）：沿 `CODE_AUDIT.md`「复验口径」——`cargo check` 零错＋警告基线不增＋触及面定向套件绿＋触及文件 rustfmt clean；token 恒等核对；多窗期注明「全量未跑（多窗口令）」。
- 测试组织/构建配置（O-3/O-6）：只动测试或构建配置零行为变更；定向套件新旧对拍；优化项须附前后量测读数（注明日期与 commit）。
- 行为相关改动：不在本文范围，按 `AGENTS.md` 证据契约流程另立任务。
