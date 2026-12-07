# 架构重构计划 R1–R5

日期：2026-12-07。基线：当前工作树（多窗在途，未取固定 commit；各刀开工前以本窗 `git status` 圈定文件，提交走 `scripts/window_stage.py commit`）。

性质：**纯工程重构**——零行为语义改动、零新增 E-ID、不伪造行为证据（AGENTS：纯工程面不产出行为证据）。任何一刀若被迫触及行为面（坐标、时序、参数、文本、判定），立即停刀回退，先补证据再议。

边界：不改任何原版契约，不重排证据表，不合并"证据面"与"实现面"（`devchain` 是原版设备链读数，`render` 是 wgpu 实现，两者永久分立）。

## 0. 现状核对（本计划全部事实的可核位置）

| 编号 | 问题 | 关键位置 | 判定方式 |
|---|---|---|---|
| R1 | `render` 名义可选、实际必选 | `glue/evtrt.rs:68` 无门 `pub mod realmselect;`；`glue/evtrt/realmselect.rs:76` 无条件取 `crate::render::frameui::SLOT9_GUARD_VISIBLE_MASK` | 常量定义在 `render/frameui.rs:110`，而 `render` 为 `#[cfg(feature = "render")]`；无 render 时 `crate::render` 不存在 |
| R2 | 下层反向依赖 UI 容器 | `glue/seqreq.rs`（522 行）被 `world_runtime/unit_anim/{media,ring,mod}.rs`、`menuflow/{assemble,cornerseq,runtime}.rs` 消费 | 依赖面：seqreq 只依赖 `model::MdlxModel`、`script_runtime::jass_rng::TableRng`；无反向（jass_rng 仅在文档注释提及 seqreq） |
| R3 | `render` ↔ `world_runtime` 数学互引 | render 取 sim：`vstream_station.rs:17`（softfloat）、`terrain_cliff_fallback/{index_body,vertex_fill,walk}.rs`（`fx_env::cvttss2si_i32`）、`world_scene/pose.rs`（unit_anim 宿主 trait）；sim 取 render：`world_runtime/unit_anim/clock.rs:17`（`anima_seqclock::true_mod`） | 双向 `crate::` 引用计数：render→world_runtime 12 处、world_runtime→render 2 处（其中 1 处为文档注释） |
| R4 | 旧世界接缝与正式世界域并存 | 面：`runtime_host.rs:308`（`trait WorldRuntime`）、`runtime_host.rs:316`（`trait TickConsumer`）、`runtime_host/session.rs:362,367`（`attach_world`/`attach_tick_consumer`）、`runtime_host/session.rs:101`（`world_ticks`）、`runtime_host/world.rs:11`（无参 `world_tick`）、字段 `world_ticks`/`world_frames`（`runtime_host.rs:431,440`） | 全 `crates/` grep：产品调用点 **0**，唯一实现方与调用方均为 `tests/game_host_chain_e0212_e0209.rs`、`tests/runtime_assembly_e0231.rs`；`TickRecord`/`WorldTickError` 亦仅存于 `runtime_host` + 这两套测试 |
| R5 | 单文件规模越线 | 见 §R5 清单（已扣除内联测试） | 每文件 `#[cfg(test)]` 行号切分实测 |

## 边界规则（新增回归口径，各刀同守）

1. 任何非 `#[cfg(feature = "render")]` 模块不得引用 `crate::render::*`（R1 落地后由 `cargo check -p war3 --no-default-features` 机械守）。
2. 分层方向只允许向下：`render`/`menuflow`/`script_runtime`/`world_runtime` 可依赖 `fdf`/`font`/`hudframes`/`mpq`/`model` 等数据层；反方向依赖必须在计划内登记为例外并注明理由。
3. 纯数学/软浮点原语（`true_mod`、`cvttss2si_i32`、`soft_add`/`soft_mul`）只允许存在于顶层 `math`，两侧（渲染、模拟）一律向下引用。
4. 证据常量表（`glue/cases.rs`、`seqreq::GLUE_WORD_TABLE` 等）迁移时保持元素顺序与字节值不变，只改路径不改内容。

---

## R1 feature 门穿孔（低风险，先做）

**问题**：`SLOT9_GUARD_VISIBLE_MASK` 与同级 `SLOT9_GUARD_EXTRA_MASK` 是帧体 `flags_c` 的位掩码（UI 数据契约），却定义在 GPU 层 `render/frameui.rs`。非渲染侧有 12 处取值 + 4 处 import（`menuflow/{campaign,lan,lan/subscreen,maplist,options_widgets}.rs`、`glue/evtrt/realmselect.rs`），其中 `glue/evtrt/realmselect.rs:76` 是**非门禁模块里的编译期常量**，使 `render` 从"可选"变成"必选"。

**目标态**：掩码常量落在无门数据层；`render` 真正可关。

**改动清单**：
1. 在 `crates/war3/src/fdf/` 新增位掩码归属（如 `fdf/flags.rs`），迁入两个 mask 常量，附原地址/证据注记随迁（注记内容不改）。
2. `fdf.rs` 导出；`render/frameui.rs` 改为 `pub use crate::fdf::flags::{SLOT9_GUARD_VISIBLE_MASK, SLOT9_GUARD_EXTRA_MASK};` 保留旧路径，15 处调用点本刀不动。
3. 不改 `glue/evtrt/realmselect.rs` 的语义，只让来源变成无门模块。

**验收**：`cargo check -p war3 --no-default-features`（本刀前必失败、本刀后必通过）；`cargo check -p war3` 仍绿；定向套件 `glue_*`、`frameui_e0216`。

**风险**：低。但首次跑 `--no-default-features` 会暴露**其他**同类穿孔，数量未知 —— 因此本刀先只量不改：若暴露 ≤3 处且同型，本刀一并收；超过则登记为 R1b，不在一刀内扩散。

---

## R2 seqreq 落户（低风险）

**问题**：序列抽签/权重/RNG/播放队列逻辑（522 行）落在 `glue`（菜单与屏幕容器）里，消费方却包含模拟层与脚本层，形成"世界层→资源层"的倒流边。

**目标态**：`seqreq` 成为顶层中立模块，依赖只有 `model` 与 `script_runtime::jass_rng`，方向单一。

**改动清单**：
1. 新建 `crates/war3/src/seqreq.rs`（超过 600 行再按 `SpriteRng`/`SequenceQueue`/权重族拆目录），文件头 `//!` 迁原文并补一行"自 `glue/seqreq.rs` 迁入，内容零改动"。
2. `glue/seqreq.rs` 原地改为一版 `pub use crate::seqreq::*;` 兼容别名，消费方本刀零改动。
3. 第二刀（同批次内单独提交）：把 `world_runtime/unit_anim/*`、`menuflow/*` 的 import 改为 `crate::seqreq`，删别名，`glue/mod.rs` 去 `pub mod seqreq`。

**验收**：`cargo check -p war3`；定向套件：cornerseq/unit_anim 相关套件（按实际编排取本域两份）＋ 双跑哈希不变的菜单面套件。

**风险**：中低。`GLUE_WORD_TABLE` 是证据常量表，按边界规则 4 只搬不改；若迁移中发现该表被 `menuflow` 以字面量重复登记，登记未决、不当场合并。

---

## R3 数学原语下沉（中低风险）

**问题**：`render` 与 `world_runtime` 通过三个纯函数互相借用，形成模块级双向依赖，导致两侧无法独立编译与独立测试，也让架构图上"render 只消费世界快照"的定位失真。

**范围（只切数学，不动宿主 trait）**：
- `render/anima_seqclock.rs:84` `true_mod` → `math`
- `world_runtime/fx_env/mod.rs:95` `cvttss2si_i32` → `math`
- `world_runtime/softfloat.rs:162,249` `soft_mul`/`soft_add`（整族）→ `math`
- **不在范围**：`render/world_scene/pose.rs` 对 `unit_anim::present::{AnimUnit, UnitAnimHost}` 的使用是宿主 trait 反转（render 实现 sim 定义的接口），方向正确，保留；`render/entity_render.rs:526` 对 `sample_input` 仅文档链接，本刀不改。

**改动清单**：新建 `crates/war3/src/math/`（`true_mod.rs`、`cvtt.rs`、`softfloat.rs`），原位置各留 `pub use` 兼容一版；第二刀删兼容（未做）。

**落地（刀 4，2026-12-07）**：
- `true_mod` 已在刀 1 下沉（`math/true_mod.rs`）。
- `softfloat.rs` 整族（544 行）→ `math/softfloat.rs`，**内容逐字不变**；原位置收缩为 `pub use crate::math::softfloat::*` 壳，43 个消费方文件（53 处字样）的 `world_runtime::softfloat::*` 零改动。
- `cvttss2si_i32` → `math/cvtt.rs`（子模块名取 `cvtt` 而非计划里的 `cvttss2si`，与 `softfloat`/`true_mod` 的短名风格一致）；`fx_env/mod.rs` 改 `pub use` 转发，其内部 `super::cvttss2si_i32` 与旧路径消费（fx_env 4 子文件＋mod 转发＋4 测试文件，共 27 处字样）零改动。
- render 侧 4 文件改指 `crate::math`：`vstream_station.rs`（`soft_add`/`soft_mul`）、`terrain_cliff_fallback/{index_body,vertex_fill,walk}.rs`（`cvttss2si_i32`）。
- 额外一处：`index_body.rs` 的 intra-doc 链接（原指 `world_runtime::fx_env::image_splat::ImageRecord::calc_subdiv`）降为代码字体——doc link 也会在 rustdoc 面形成跨层依赖，验收②按字面执行。
- **兼容壳未删**（第二刀）：53 处（43 文件）`softfloat` 字样 + 27 处（9 文件）`cvttss2si` 旧路径仍在用壳（2026-12-07 复核实测，原记「49＋8」无口径），属账目化的收尾项，不影响分层正确性（真身已在 `math`）。

**验收**：`cargo check -p war3` 与 `--no-default-features` 双面绿；`grep` 断言：`world_runtime/` 内不再出现 `crate::render`，`render/` 内不再出现 `crate::world_runtime::{softfloat,fx_env,anima_seqclock}`。软浮点原语必须有既有回归套件在跑（`battle_fmod_e0330` 等），数值不得变化。

**风险**：中。软浮点属原版数值契约，搬文件不改实现；任何一处算法改动即为越界，停刀。

---

## R4 旧世界接缝销账（中风险，需一次做完）

**问题**：`runtime_host` 同时持有"正式世界域"（`WorldRuntime`+`TickRuntime`，`world_tick_frame` 单泵）与"旧世界接缝"（`dyn WorldRuntime` + 无参 `world_tick` + `world_ticks` 计数）。文档自认接缝为"零原版语义承载的预留面"，且两者"并存不互通"。产品侧零调用，只有两套测试在维护它 —— 这是会随时间恶化的债务：每加一处世界接线都要判断走哪条路。

**目标态**：宿主只有一条世界驱动路径（正式单泵），接缝面整段删除。

**改动清单**：
1. 删 `runtime_host.rs:308` `trait WorldRuntime`、`:316` `trait TickConsumer`。
2. 删 `runtime_host/session.rs:362,367` 两个 attach、`:101` `world_ticks()`、字段 `world_ticks`；`runtime_host/world.rs:11` 无参 `world_tick` 整段删。
3. `TickRecord` / `WorldTickError` 随删（已核：仅 `runtime_host` 内部与两套测试引用）。
   - **落地更正（刀 3 实测）**：`TickOutcome` **不能删**——正式帧 `world_tick_frame` 复用它做 `HostEvent::WorldTick`/`WorldBlocked` 的载荷，且 `HostEvent` 变体集被既有套件穷举锁定。实际保留了 `TickOutcome`，语义注释改为正式域（门关/无 GameTick=Idle，Playing 且有 GameTick=Advanced）。
4. 两套测试改写：`game_host_chain_e0212_e0209.rs` 的接缝段（约 737–811）与 `runtime_assembly_e0231.rs`（约 483–484、556–574）改为断言正式链路（未接世界=`NotInGame`/`NoWorld` 的同义结构化拒绝，由 `world_tick_frame` 面表达），或整段删除并保留一条"旧接缝已销账"的注记。
5. 文档同步：`docs/ARCHITECTURE.md:104` 的"旧世界接缝预留面"句改为正式表述；`runtime_host.rs` 模块头 §"世界接缝"整节删除。

**前置确认**：`world_tick_frame` 是唯一正式路径 —— 现有断言 `runtime_assembly_e0231.rs:483` 已证明两计数分立，本刀把这个事实变成唯一事实。

**验收**：定向套件 `game_host_chain_e0212_e0209`、`runtime_assembly_e0231` 绿；`game_client` / `menu_preview` / `war3_game` 三入口编译通过；`grep -rn "attach_world\|world_ticks(" crates/` 结果为空。

**风险**：中。公开 API 删除不可半途（删一半会留下编译不过的中间态），必须一刀闭合；若发现任何产品调用点（当前 grep 为 0，但多窗在途可能变更），立即停刀并在任务记录登记冲突。

---

## R5 单文件规模（长期，逐刀）

**口径更正（2026-12-07）**：上一轮把 `menuflow.rs` 的 2344 行整体判为"逻辑超线"，实测 `#[cfg(test)]` 起于第 456 行，本体 456 行（含 62 行模块文档），内联测试 1888 行 —— **不构成红线违规，撤回该结论**。内联测试模块属项目既有惯例（测试置于文件尾），本计划不动。

**真越线清单（代码行，已扣除内联测试）**：

| 文件 | 代码行 | 内联测试 | 备注 |
|---|---|---|---|
| `menuflow/runtime.rs` | 3675 | 112 | `impl MenuRuntime` 占 337–3109；其中 `refresh` 单方法 2022–3089 ≈ **1068 行** |
| `menuflow/lan_net.rs` | 2265 | 285 | 局域网网络面 |
| `render/particle2.rs` | 1709 | 0 | PRE2 粒子 |
| `script_runtime/item_natives.rs` | 1676 | 0 | 物品类 native 实现族 |
| `script_runtime/stream_vm.rs` | 1567 | 0 | 指令流解释器 |
| `menuflow/window.rs` | 1522 | 45 | 在窗运行 |
| `menuflow/lan.rs` | 1146 | 593 | |

**拆法（沿用项目既有的"分文件 impl"约定，参照 `glue/evtrt/{register,dispatch,timers,options}.rs`）**：

1. `menuflow/runtime.rs`：按方法族把 `impl MenuRuntime` 迁出为同目录分文件 impl —— 宿主与度量（`ui_scale`/`resize_host`）、装载泵（`loading_*`）、选项与偏好（`edit_option_control`/`stored_int`/`apply_options_widget_effects`/`feed_options_*`/`save_prefs`）、按键面（`feed_face`）、定时器与光标（`pump_case_timers`/`pump_editbox_caret`/`caret_*`）、文件列表（`file_list_*`/`trigger_file_list_activate`）、LAN 屏泵（`pump_lan_*`）、刷新与发射（`refresh`/`dialog_visible`/`print_audio_calls`）。
2. **`refresh` 必须先内部再分**：1068 行的单方法按"帧树重走 / 槽9 守卫 / 纹理重映射"三段切出私有函数，再谈迁文件 —— 只搬文件不改复杂度等于把问题挪了个位置。
3. `particle2.rs`、`item_natives.rs`、`stream_vm.rs`：按数据域/指令族切，不借机改任何行为参数。
4. 每切一刀独立提交，提交信息附"纯位移，零行为改动"声明。

**验收**：每刀只跑同域定向套件（渲染粒子套件、native 审计套件、菜单面双跑套件），多窗期不跑全量并注明"全量未跑（多窗口令）"；渲染/菜单面用既有双跑哈希口径确认字节不变。

**风险**：中高。纯位移也可能引入可见回归，故逐刀提交、每刀可独立回滚；`refresh` 的切片若发现三段耦合过深（共享可变状态），登记未决后停在"先切私有函数"这一层，不强行拆模块。

---

## 批次与顺序

| 批次 | 内容 | 前置 | 说明 |
|---|---|---|---|
| A | R1、R2 | 无 | 低风险、互不重叠，可在同一窗顺序做 |
| B | R3 | R2 落地 | R2 先把 seqreq 移出 glue，R3 的边界判断更干净 |
| C | R4 | 确认产品侧无接缝调用点 | 一次做完，不留半删状态 |
| D | R5 | 无 | 长期逐刀，可与 C 并行；每刀单独提交 |

## 明确不做

- 不合并 `devchain` 与 `render`（证据面 vs 实现面，永久分立）。
- 不动 `Pending`/`Unsupported` 契约，不把未闭合面改成默认值。
- 不为重构新增或改写 E-ID，不改任何原版行为参数、坐标、时序、文本。
- 不重排证据常量表内容。
- 不借重构顺手"优化"渲染/菜单的可见效果。
- 不动内联测试的组织方式（测试留文件尾是惯例）。

## 验证口径

- 纯工程面 → 不需要新行为证据；每刀：触及面 `cargo check -p war3` + 同域定向套件实际输出。
- R1 追加 `cargo check -p war3 --no-default-features`，此后该命令成为常规门。
- 多窗期一律不跑 `./war3rs.ps1 test`/`build` 全量，任务记录如实写"全量未跑（多窗口令）"。
- **2026-12-07 起多窗令解除**（其余窗口停止开发，用户确认）：R1–R4 已跑全量收口，见「刀 5」。全量门＝`./war3rs.ps1 test`（=`cargo test --workspace`）；为拿完整失败清单可加 `--no-fail-fast`（cargo 默认 fail-fast，lib 一红即停，后面 300 多个套件根本不会跑）。

## 未决项

- R1：`--no-default-features` 下可能另有同类穿孔，数量未知，首刀只量。
- R3：**已销账（刀 4）**。`grep` 双断言实测为空：`world_runtime/` 内无 `crate::render`；`render/` 内无 `crate::world_runtime::{softfloat,fx_env,anima_seqclock}`（含 doc link；按验收原文 `crate::` 前缀口径——`index_body.rs:10` 注释尚有 `world_runtime::fx_env::…` 纯文本残留，非链接、R3 起自注不走 intra-doc）。宿主 trait 反转（`world_scene/pose.rs` → `unit_anim::present`）按计划保留。
- R4：**已销账（刀 3）**。落地前重查 `attach_world|attach_tick_consumer|world_ticks(` 全仓产品调用点仍为 0，未见他窗新接入。
- R5：`refresh` 三段是否可切成无共享状态的纯函数，需看帧树走查的可测性后定。

## 进展（逐刀回填）

### 刀 1——2026-12-07，提交 `a2b61aa0`（19 文件，零卷入他窗）

- **实测开口比预估少**：`cargo check -p war3 --no-default-features` 开工前恰 2 处 `E0433`（`glue/evtrt/realmselect.rs:76`、`world_runtime/unit_anim/clock.rs:17`），未发现更多同类穿孔。
- **R1 完成**：新增 `fdf/frameflags.rs`（无门层，值 3／0x20 与原证据注记随迁）；`render/frameui.rs` 改 `pub use` 保留旧路径；`glue/evtrt/realmselect.rs` 常量与文档链接改指无门路径。
- **R2 首刀完成**：`glue/seqreq.rs`（522 行）迁 `crates/war3/src/seqreq.rs`（内容零改动），原路径收缩为 `pub use crate::seqreq::*` 兼容别名；源码消费方 6 文件改指 `crate::seqreq`。第二刀见刀 2。
- **R3 首批完成**：`true_mod` 下沉 `math/true_mod.rs`（算法逐字不变），`render/anima_seqclock.rs` 保留 `pub use`，`world_runtime/unit_anim/clock.rs` 改指 `crate::math`——sim→render 反向依赖已消除。**剩余未做**：`softfloat` 族与 `cvttss2si_i32`（他窗当时在改 `world_runtime/softfloat.rs`，避让）。
- **验证**：`cargo check -p war3` 与 `--no-default-features` 双双 Finished；定向套件 6 份 57 例全绿（`anima_seqclock_e0302` 14／`battle_unit_anim_e0332` 19／`menu_corner_seq_e0306` 7／`menu_realmselect_e0166` 4／`menu_all_screens_seq_e0306` 5／`menu_lan_e0325` 8）。全量未跑（多窗口令 2026-12-05）。
- **门禁状态**：`cargo check -p war3 --no-default-features` 自本刀起可作为常规门（此前必红）。
- **下一步建议**：R2 第二刀（删别名）→ R3 剩余（等 `softfloat.rs` 静默）→ R4 销账 → R5 逐刀。

### 刀 2——2026-12-07，R2 第二刀（删兼容别名）

- **实测引用面比预估宽**：`war3::glue::seqreq` 的测试引用共 **6 份**（计划原估 4 份），多出 `menu_lan_e0325`、`menu_timer_wallclock_e0270`；`battle_unit_anim_e0332` 另有 3 处内联全路径调用（`rarity_to_weight` ×1、`match_candidates` ×2）。
- **改动**：6 份测试 import 改指 `war3::seqreq`（按字母序重排位置，非简单同位置替换）；删除 `crates/war3/src/glue/seqreq.rs`；`glue/mod.rs` 去 `pub mod seqreq` 声明（原 E-0306 注记改为迁移说明）；`seqreq.rs` 头文档去掉"下一刀删除"表述。
- **验证**：`cargo check -p war3` Finished（15.74s）、`--no-default-features` Finished（3m07s）；定向套件 6 份 **59 例全绿**（`battle_unit_anim_e0332` 19／`jass_rng_core_e0253` 15／`menu_all_screens_seq_e0306` 5／`menu_corner_seq_e0306` 7／`menu_lan_e0325` 8／`menu_timer_wallclock_e0270` 5）。首轮链接遇 `LNK1104`（多窗共用 target 占用），原样重试即过。全量未跑（多窗口令）。
- **R2 收口**：世界层／脚本层→`glue` 的倒流边已彻底消失（`glue` 内不再有 seqreq，`seqreq` 只依赖 `model` 与 `script_runtime::jass_rng`）。
- **观察项（未改）**：`menu_lan_e0325.rs` 仍从 `war3::render::frameui` 取 `SLOT9_GUARD_VISIBLE_MASK` 并 `use` render 面——R1 保留了 re-export 故能过，测试侧是否统一切到 `fdf::frameflags` 属于测试整洁度，不列入本刀。
- **下一步建议**：R3 剩余（等 `softfloat.rs` 静默）→ R4 销账 → R5 逐刀。

### 刀 3——2026-12-07，R4 旧世界接缝整体销账

- **删除面**（公开 API 一刀闭合）：`runtime_host.rs` 的 `trait WorldRuntime`、`trait TickConsumer`、`struct TickRecord`、`enum WorldTickError`、`HostEvent::WorldTick/WorldBlocked`（接缝语义）；`session.rs` 的 `attach_world`、`attach_tick_consumer`、`world_attached()`、`world_ticks()` 及字段 `world`/`tick_consumer`/`world_ticks`；`world.rs` 的无参 `world_tick()` 整段；`resume_menu` 里 `world`/`tick_consumer` 的释放位（`world_released` 改由 `world_rt` 单判）。
- **保留面**：`TickOutcome` 保留（正式帧 `world_tick_frame` 用它做 `HostEvent` 载荷，变体集被既有套件穷举锁定），注释改述为正式域语义。
- **测试改写**：`game_host_chain_e0212_e0209.rs` 删「⑤ 世界接缝预留面」整段（伪实现 `ScriptedWorld`/`RecordingConsumer` 一并删），文件尾留迁移注记；`runtime_assembly_e0231.rs` 删接缝并存段与 `Rc`/`RefCell` 依赖，断言 `world_frames()` 单调；两套 import 清单同步精简。
- **文档同步**：`runtime_host.rs` 模块头「世界接缝（预留面）」整节删除、并存表述改写；`docs/ARCHITECTURE.md` 的"与旧世界接缝预留面"句改为单泵表述。
- **验证**：`cargo check -p war3` Finished、`--no-default-features` Finished；`game_host_chain_e0212_e0209` **4 passed**、`runtime_assembly_e0231` **4 passed**。全量未跑（多窗口令）。
- **事故（记入台账）**：验证期 rustc 报 `0xc0000409`，事后由事件日志定性为**系统资源耗尽**（`dwm.exe` 4 次 `0xc00001ad`=STATUS_INSUFFICIENT_RESOURCES），非代码缺陷。之后改 `CARGO_BUILD_JOBS=4` + 严格串行（一次一个 cargo、A/B 分两次跑）即通过。
- **踩坑**：删测试函数时遗留了没有对应 item 的 `///` 文件尾注释，rustc 报 `expected item after doc comment`——改 `//` 即过。删函数时要把它的 doc comment 一起处理。

### 刀 4——2026-12-07，R3 剩余（softfloat 族＋cvtt 下沉）

- **前置**：他窗停止开发，留 21 个在途条目；本窗先代收尾为三笔（`0cae1c8c`/`739b4d39`/`fabe8322`），并回退两处误删（`docs/evidence/e0313.md` 的「消费注记四」134 行、`battle-parity-ledger.md` 的 R131+R132 两整段——均在 HEAD 里有账、无迁移去向）。`softfloat.rs` 落定后才动它。
- **softfloat**：`world_runtime/softfloat.rs`（544 行，零 `crate::` 依赖）整体搬 `math/softfloat.rs`，内容逐字不变（仅新增 5 行迁移头注）；原位置变 `pub use` 壳。43 个消费方文件（53 处字样）零改动。
- **cvtt**：`cvttss2si_i32` 从 `fx_env/mod.rs` 提取到新模块 `math/cvtt.rs`（新增 1 例位形锚：±0／向零截断／NaN/±Inf/2^31 越界→`i32::MIN`；−2^31 属下界内正常转换、与越界形同值）。`fx_env` 改转发，内部 `super::` 用法零改动。
- **render 侧 4 文件改指 `crate::math`**：`vstream_station.rs`、`terrain_cliff_fallback/{index_body,vertex_fill,walk}.rs`。
- **验收实测**：`world_runtime/` 内 `crate::render` 为空；`render/` 内 `crate::world_runtime::{softfloat,fx_env,anima_seqclock}` 为空（含 doc link——`index_body.rs` 那处原为 intra-doc 链接，已降为代码字体；该行注释仍存 `world_runtime::fx_env::…` 纯文本，非链接、不计断言）。
- **验证**：`cargo check -p war3 --all-targets` EXIT=0；`--no-default-features` EXIT=0；`lib math::` 9 passed；渲染侧 5 套件 56 passed（render_frame3d 11／render_splat_w_e0300 18／render_terrain_cliff_shadow 16／render_terrain_cliff_stategl 4／render_terrain_w13_e0300 7）；FX/HUD 5 套件 66 passed（battle_fx_env_e0313b 8／e0313c 6／e0313d 6／battle_hud_e0333 28／e0333d 18）；计划点名的 `battle_fmod_e0330` 9 passed。全量未跑（沿定向口径）。
- **遗留**：兼容壳未删（第二刀），53＋27 处旧路径仍走壳（43＋9 文件）；不影响分层正确性。

### 刀 5——2026-12-07，全量收口（R1–R4 无回归）

- **前提**：其余开发窗口已停止，多窗口令（2026-12-05）解除，本窗可跑全量。
- **命令**：`./war3rs.ps1 test`（`cargo test --workspace`）＋ `cargo test --workspace --no-fail-fast`（取完整失败清单）。
- **结果**：**395 个测试目标、4413 例**——4409 例通过，**4 例挂**（集中在 2 个目标：lib 与 `menu_panel_alpha_fix_e0307`）。目标构成（2026-12-07 复核钉口径）：393 个集成测试文件 − 4 个非默认特性门控（`harness_consumer_e0107`［harness］、`fontraster_e0217`［fontraster］、`preview_pack_e0216`／`font_pixels_e0235`［render+fontraster］）＝389 可跑集成＋5 个 lib/bin 单元目标＋1 个 Doc-tests＝395。
- **4 挂全部为既有，与本计划四刀无因果关系**：
  1. `fdf::fields::listboxitem_apply` 3 例（`pack_chain_and_shift_map`／`apply23_body_order`／`predicate_short_circuit`）——来自 `1d12f15c`（12-06 M-MISC-W2），该窗只跑了 `lib glue::` 过滤、未跑 `lib` 全量。三处均为**断言与自身输入不自洽**：①`chans=[1.0,0,0,1.0]` 只有两个 255，不可能只落低 16 位却期望 `0x0000FFFF`（`map_b` 是 `map_a` 的镜像，结果同为 `0xFF0000FF`）；②`gate=6`＝bit1+bit2 同置，实现写两站，断言写 `len==1` 且取 `WRITE2`；③`arg=1`⇒键 `0xaa`，而 `exists` 闭包只认 `0xa8`，返回 1 才是正确的，断言写 0。产品实现与函数文档语义一致。
  2. `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`——part#13 实测 4331 ≠ 基线 4446。**既有红有档案**：`ca20d90d`（12-05）、`81752543`（12-05）记为「e0307 既有红 1」；`c697240b`（12-06）记作「part#9 2991≠2990——纯 HEAD 基线复跑同值＝HEAD 既有非本刀，R100 在档实案」。现 part#9 已对齐 2990、红点漂到 part#13。单套件连跑两次确定性复现 4331；同套件 12 个既有部件的像素数（7200/7800/2990/1728/1791/3690 等）**逐一对齐**——全局渲染改动不可能只让一个部件偏离，四刀亦全为等值搬移（R3 对渲染文件只改 `use` 路径，实现逐字复制）。
- **结论**：R1–R4 收口成立，无回归引入。
- **踩坑（两条，均已规避）**：
  1. **cargo 默认 fail-fast**：`./war3rs.ps1 test` 在 lib 一红即终止，389 个可跑集成套件根本没跑（393 个集成文件中 4 个被 harness/fontraster 门控；2026-12-07 复核订正，原记「406」无口径支撑），只看首轮输出会误判"全量已跑"。取全貌必须 `--no-fail-fast`。
  2. **`Start-Process` 代理变量大小写冲突**：本会话进程环境里 `HTTPS_PROXY` 与 `https_proxy` 并存（Windows 不区分大小写），`war3rs.ps1` 的 `Start-Process` 构环境字典直接抛 `已添加项`；需在同一 PowerShell 进程内反复 `SetEnvironmentVariable(null)` 清干净再设回单套大写，然后立即调用脚本（清理不能跨调用，每次新进程都会重新继承双份）。
- **内存纪律**：全量以 `CARGO_BUILD_JOBS=3` 跑（31.5 GB 机器，可用仅约 3.6 GB）；耗时：首轮编译+lib 约 10m25s，`--no-fail-fast` 全量 11m40s。
- **口径订正（2026-12-07 复核，纯文档笔）**：①本节与刀 4 的「49 个消费方／8 处外部旧路径／406 个集成套件」三个计数无可复现口径，已按实测订正（softfloat 旧路径 53 处/43 文件＝`grep -rn world_runtime::softfloat crates/war3/{src,tests}`；cvtt 旧路径 27 处/9 文件＝同法排除 `math/cvtt.rs` 与已改指 `crate::math` 的 render 直引；fail-fast 首轮未跑的可跑集成套件 389 个）；②未决项 R3 与刀 4 验收记录补回验收原文的 `crate::` 前缀（`index_body.rs:10` 注释纯文本残留非链接，不计断言）；③收口提交（16:42）后他窗仍落两笔纯文档提交（`f03f9ccc`/`c89f28e8`，SELVIS-EV 收班回填），代码基线未动，收口结论不受影响——「其余窗口已停止」按「已停止落码」口径理解；同窗 `docs/CONVENTIONS.md` §1 公共项表三行改指 math/seqreq 新单源并补 `true_mod` 行（R2/R3 迁移未同步的活文档）。
- **待办（不属本计划）**：上述 4 例需另开一刀处置——3 例是测试断言笔误（改断言即可，需附证据链）；e0307 的 part#13 属像素基线漂移，要先判定是渲染实现偏差还是基线过期（`E-0307` 事实⑤读数），不可直接改期望值。
