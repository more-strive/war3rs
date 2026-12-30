# 开发规范与公共项目录（CONVENTIONS）

建档：2026-12-07（三路全库调查后立档：共享原语与基建扫描＋测试/证据契约套路＋逐屏逐刀骨架对比）。锚点对齐建档时 HEAD `d2a7b45f`，行号为建档锚，漂移时以符号名检索为准。

性质：**工程维护层**。本档回答「写码前先查哪个公共项」「新刀照哪个骨架抄」「哪些东西有意不合并」。不自成行为验收依据（证据事实以 `docs/EVIDENCE.md` 为准）；结构现状对照 `docs/ARCHITECTURE.md`；文件组织与代码顺序以 `docs/PROJECT.md` 对应节与 `docs/CODE_AUDIT.md`「组织约定补遗」为准（本档不重复）。

维护规则：新增收敛公共项、骨架模板变化、欠账消化时更新本档；写码刀命中本档 §1/§2 时必须复用单源，不得另起炉灶；发现新的「有意不合并」事实时登记进 §4 防止误统一。

## 1. 公共原语目录（写码前先查；命中即复用）

| 公共项 | 单源位置 | 适用面 | 消费锚（建档时点） |
|---|---|---|---|
| softfloat 软浮点 | `math/softfloat.rs`：`soft_mul/add/sub/div/rcp/f32_to_i32/frac/fmod/sqrt/int_to_f32`（2026-12-07 R3 自 world_runtime 迁入；旧路径 `world_runtime/softfloat.rs` 为 `pub use` 壳、第二刀删，新代码一律走 `crate::math::softfloat`） | 任何转录原版浮点运算的刀；全 crate 消费（含 render `vstream_station.rs`、game_hud `portrait.rs` re-export） | `script_runtime/jass_math.rs`、`world_runtime/motion_*`、`attack_*` |
| true_mod 软取模 | `math/true_mod.rs`（2026-12-07 R1 自 `render/anima_seqclock.rs` 迁入；旧路径为 `pub use` 壳） | 帧回绕取模；render/sim 两侧一律向下引用 `math` 单源 | `render/anima_seqclock.rs`、`world_runtime/unit_anim/clock.rs` |
| 引擎三角 | `script_runtime/jass_math.rs`：`soft_sin/soft_cos/soft_atan2`（E-0269 位级转录） | script_runtime ↔ world_runtime 双向共享 | `tick_exec/native/math.rs`、`motion_walk_step.rs`、`misc_ui_flow/math_str.rs` |
| TableRng 引擎 RNG | `script_runtime/jass_rng.rs`（头注释即单源声明） | 三个取用方委托单源：JASS 流 `JassRng`、`render::particle2::StormRng`、`seqreq::SpriteRng`（2026-12-07 R2 自 `glue::seqreq` 迁 crate 根）；新增 RNG 消费面一律走此单源 | `world_runtime/fx_env/lightning.rs`、`misc_ui_flow/math_str.rs` |
| cvttss2si / ARGB 打包 | `math/cvtt.rs`：`cvttss2si_i32`（非有限→i32::MIN；2026-12-07 R3 自 fx_env 迁入，旧路径为转发壳）；`pack_argb_unclamped_f32` 仍在 `world_runtime/fx_env/mod.rs` | x86 语义转录；纯算术原语 render/sim 两侧一律向下引用 `math` 单源（2026-12-07 R3 起，原「render 消费 world_runtime 单源」读法作废） | `render/terrain_cliff_fallback/*`、fx_env 各文件 |
| CryptTable | `mpq/crypt.rs`（hash_string/decrypt/table_key） | 任何 MPQ 哈希/解密需求 | mapload、objdb、assetflow、uidref、game_hud、menuflow |
| zlib 段解压 / crc32 | `mpq/inflate.rs`、`save::crc32`（表 0x6fa69168 同源） | 跨域复算复用（replay 先例） | `replay.rs` |
| harness::json | `harness/json.rs`（parse/JsonValue） | workspace 唯一 JSON 实现，刻意零 serde；跨 crate（war3-recorder） | war3-recorder `envinfo/assemble/plan/input` |
| UI 控件状态 | `glue/widgets.rs` 的 `CheckBoxState`、`SliderState`、`PopupMenuState`、`EditBoxState` | 同契约的控件状态与事件原语；调用方提供帧名、字号和页面交互规则 | `menuflow/options_widgets.rs`、`menuflow/lan/teamsetup_ui.rs` |
| FDF 节点浮点属性 | `fdf::tree::node_f32_prop`（2026-12-30 O-5 自 render 迁入；`render::frameui` 保留再导出） | 末声明优先，只解析首个数值字面；缺值/错误类型/解析失败返回 None | `glue::widgets::PopupMenuState::apply_menu_template_style`、frameui、options_widgets |
| UI 截断省略 | `font::ellipsis::fit_text_ellipsis`、`ELLIPSIS`（2026-12-30 O-5 自 glue 迁入；`glue::lansession::lmjoin_sel_e0331` 保留再导出） | E-0331 Q11/GAMENAME-EV；显式 advance 闭包、缓冲上限及三轮 UTF-8 退位；真实字形度量适配沿留 | `fdf::slot55::loading_row_content`、LAN 局名/房主/行文本 |
| 帧构造虚表锚 | `fdf::cframe::targets::TEXTFRAME_CTOR_VT`（E-0334 MENU-EV3 Q6；`glue::builders` 保留再导出） | 装载带帧构造记录与既有构造表共用常量，保留既有名称和证据范围 | `fdf::slot55::loading_band_fill`、menu_misc_ev3_consume2 |
| 命令栏输入/HUD 共享锚 | `game_input::layout_anchors::{FN_FIND_BUTTON,PUSH_FACE_AC790,BAR_SLOT_OFF,BAR_TAIL_TAG_OFF}`（E-0335 INPUT-EV2/HOTKEYTRIG-EV2、E-0333 HUD-EV6 F3；HUD 旧路径保留再导出） | 无 render 的热键模型与 HUD 共用地址和按钮记录槽；`PUSH_FACE_AC790.1` 为槽行数，非体长 | `game_input::hotkey_load`、`game_hud::cmdbar_bind`、`game_hud::resources::command_bar` |
| UI 布局与绘制 | `fdf/layout.rs::SlotQuadEval`、`render::walk_screen_with_widgets_xy` | FDF 锚点求解和通用帧走查；页面负责输入和动态内容 | `menuflow/runtime/refresh.rs`、`game_hud/first_frame.rs` |
| 测试辅助 | `crates/war3/tests/common/` 的 `sha256`、`jass_corpus`、`native_ledger` | 内容身份钉与语料读取、台账取样 | 证据集成测试 |
| FrameArena 帧容器 | `fdf/cframe.rs` | UI 栈帧生命周期 | fdf/instantiate、fdf/cframe/build、dialog/face、game_hud |
| DooPlacement | `mapload.rs` | mapload→world→render 放置数据链 | world_entities、render/entity_binding |
| 证据引用格式 | `E-\d{4}`／`FUN_[0-9a-f]{8}`／`0x6f…`／`DAT_6f…`；证据路径三类（`docs/evidence/eXXXX.md`、`docs/EVIDENCE.md`、`evidence/summaries|raw`），字节表附 sha256 锚 | 全部代码注释与测试钉值统一形态 | 建档时全 src 1.1 万处零漂移 |

## 2. 逐刀标准骨架（照证据开新刀的模板）

1. **文件头 `//!` 证据契约四段式**：①一句话定位 ②证据锚列表（E-ID＋FUN_ 地址＋证据文件路径）③机械/语义转录说明 ④显式未决/UNPROVEN 边界声明。先例：`slk.rs`、`objdata.rs`、`render/entity_model_source.rs`。
2. **glue case 静态表三段式**：`CaseEntry` 词表＋`fdf()/direct()/nonfdf()` const 构造器（`glue/cases.rs`）→VA 锚常量段→`[CaseEntry; N]` 全表逐行转录（口径「不升级不降级」）→查表 accessor `<screen>_case(code)`。新屏按域落 `glue/cases/` 子模块，不再续 append 根文件（CODE_AUDIT 刀 21 定案）；跨表事实 const join 单源化（先例 `glue/cases/bnet_main.rs`）。
3. **Record/Manager 双层运行期**：Record 字段带 `+0xNN` 原版偏移注记＋`dirty` 置脏位＋`*_log` 审计字段；Manager 持池＋置脏门/清脏站＋命名统一 `advance(dt)`；聚合层显式 `advance_frame(dt)` 逐帧入口，内序对齐原版调用链。先例：`world_runtime/fx_env/lightning.rs`、`weather.rs`、`sound.rs`、`terrain_widget/deform.rs`。
4. **配置装载 `from_miscdata` 文法**：节→配置 struct；缺节/缺键＝引擎「出参预置」缺省语义恒返回不报错不猜；生效档选档走 `objdb::EffectChain` 首命中。先例：`render/selection_circle/config.rs`、`render/terrain_water_geom/lut_anim.rs`、`render/model_shading.rs`、`render/terrain_fog_lut.rs`。
5. **显式拒绝面**：空洞用 `Pending`/`Unsupported`/`UnimplementedScreen`/结构化错误承载，不得静默补默认行为。先例：`glue/pageface.rs`（FaceState）、`glue/screenmgr.rs`；上层守则见 ARCHITECTURE.md §6。
6. **单源原则**：跨表事实不复制——另一表已有正身时以 const join 叠语义（bnet_main 先例）或从单源派生（pageface「屏枚举/FDF 名不复制」先例），并以 closure 测试钉死。

## 3. 测试件标准模板

- **命名**：`<域>_<子域>_eXXXX[批次字母].rs`；同 E-ID 增补窗加 b/c/d；多 E-ID 合并刀下划线连号（先例 `attack_chain_e0257_e0247.rs`）。
- **头注释契约**：E-ID＋增补名＋写码窗代号＋日期；权威面＝详情档具体节；验收向量＝摘要文件并抄录检查计数；模型来源＝probe 源；声明「钉值机械引用／模型逐句转录」「消费窗零 REA job」。
- **取证链**：`evidence/parsers/probe_eXXXX*.py` 自检全 PASS 才 `--write` 确定性摘要（双跑同哈希）→详情档登记→测试消费；**期望值绝不取自本实现输出**。
- **文件骨架**：`#![allow(dead_code)]`→`mod common;`→常量区（向量参数／摘要路径＋LF 归一 sha256 钉）→helper（`repo_root`／`read_evidence`／`load_pinned`／语料缺失 `SKIP_ENV` skip-with-reason）→每证据节一个横幅＋一个 `#[test]`：先复读摘要钉值行，再对产品做位型断言（hex `to_bits()`／裸字节），assert 消息带向量标签与原版地址，计数行三方交叉核。
- **feature 门**：render 依赖加 Cargo.toml `[[test]]` `required-features`；真字体栅格段用文件内 `#[cfg(feature = "fontraster")]` 段门；默认门禁 `./war3rs.ps1 test`。范本：`tests/battle_fx_env_e0313c.rs`（执行台域）、`tests/selection_circle_e0264.rs`（语料机械解析域）、`tests/prefs_e0032.rs`（字节直读域）。

## 4. 有意不合并清单（防止误统一；各条有证据语义理由）

1. **字节读取原语不合并**：mapload `FmtCursor`（镜像 FUN_6f04d310 边界检查＋EOF 软缺省语义）、save `WireReader`、objdata 私有 Cursor、model 自由函数 `u32_at` 族、blp/tga/slk 内联 `from_le_bytes`、mpq inflate/huffman 双 `BitReader`——各解析器逐 FUN_ 转录引擎读原语，软缺省与显式错误语义不同，合并即丢语义。
2. **错误类型不共享**：每模块自定义域前缀 `*Error`（建档时点约 106 个），惯例一致（域前缀＋Error、impl `std::error::Error`）但类型零共享；公共统一 Error 会抹平「同族错误软缺省 vs 显式错误」的引擎语义（`mapload/fmt.rs` 头注先例）。
3. **零 serde**：JSON 只走 `harness::json` 单源，不引 serde_json（harness 零依赖门，E-0103/E-0107）。
4. **无根级 util/common/prelude**：公共项以「领域模块导出＋他域直接 use」承载，每模块证据头自足；`world_prelude.rs` 是对局前置快照领域内容，不是 import prelude。

## 5. 重复点欠账（可收敛；归属窗顺手消化，不另立窗）

| 欠账 | 位置 | 收敛方向 |
|---|---|---|
| `Vec3` 类型别名 ×2 | `game_hud/minimap.rs`、`render/terrain_cliff_band.rs` | 归属窗二选一单源 |
| intern 同名异体 ×4 | `fdf/slot55/bind.rs`、`script_runtime/stream_vm.rs`、`script_runtime/vm_exec.rs`、`world_runtime/spell/orders.rs` | 评估统一或转登记 §4 有意不合并 |
| `u32_at` ×2（同 crate 内） | `model/reader.rs`、`model/layer_tracks.rs` | model 域内单源 |
| `BitReader` ×2 | `mpq/inflate.rs`、`mpq/huffman.rs` | 核对位序语义后单源或转 §4 |
| 生效链选档 | `render/selection_circle/config.rs`、`font/misc_ui.rs` 各有 `from_effective_chain` | 已共用 `objdb::EffectChain::read_effective` 首命中规则。评估是否可复用读档后的封装，保留各配置缺省和转换规则 |
| statString 字节编解码 | `glue/sp_meta.rs`（W3G）、`glue/w3gs/stat_string.rs`（LAN） | 解码函数体相同，编码共用同一掩码规则。归属窗可复用字节编解码，保留各自的明文字段、校验与对外接口 |
| 测试 SHA-256 副本 | `tests/mpq_e0006.rs`、`tests/menu_lmcreate_widgets_e0325.rs`、`tests/menu_lan_subscreen_e0331.rs`、`tests/menu_chatroom_gamename_e0331.rs` | 归属窗改用 `tests/common::sha256`，保留各测试原始输入、固定期望值和断言 |
| UI 锚点槽装配 | `render/atlas.rs`、`render/frameui/layout.rs` | 评估共用 `SetAllPoints` 与 `SetPoint` 的装配段，保留附加 `Anchor`、隐式控件锚点及文字度量的路径差异 |
| evtctx 零消费者 | `glue/evtctx.rs`（零桥写码窗自包含转录产品） | 等接线刀消费（登记面，非删除对象） |

## 6. 与既有规范的关系

- 文件组织／行数带／代码顺序／rustfmt：`docs/PROJECT.md`「Rust 文件组织与代码顺序」＋`docs/CODE_AUDIT.md`「组织约定补遗」。
- 证据登记：`docs/EVIDENCE.md`「登记格式」两级制＋`evidence_index_format.rs` 回归锁。
- 多窗与提交：`docs/COLLABORATION.md`；验收：`docs/ACCEPTANCE.md`；结构现状：`docs/ARCHITECTURE.md`；架构复查与优化候选（含本档 §5 欠账在案状态）：`docs/ARCHITECTURE_OPTIMIZATION.md`。
