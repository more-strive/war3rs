# 写码｜屏 11 聊天历史 CTextArea（menu-chat-hist，MENU-CHAT-HIST-W，2026-12-09）

开工 HEAD：`50d1b728`（派工基点同值；`git fetch` 后与 `origin/main` 0/0）。工作树干净，
`sentinel --fix` clean。菜单台账下一节 = **R151**（提交前重读台账末节核定）。

目标哈希核对：`War3.exe` sha256 `487622df…5e0f2`、`Game.dll` sha256 `e04d1716…0c3a` 均核符。

## 目标

消费 `50d1b728` 落库的 E-0325 增补三「交付契约（交屏 11 聊天历史写码窗）」（CHATROOM-TEXTAREA-EV，
R150），把屏 11 `CGameChatroom` 的 `ChatTextArea (+0x1fc)` 聊天历史从屏级直发估值站换成
`CTextArea` 已证模型：

1. face 名来源／字号键／字型落地（C1、C2）；
2. 行高／行距／内缩三槽与 MaxLines（C3）；
3. 行框几何算式（C4）；
4. 追加（单一缓存串）与行解析 ring（C5）。

## 先查库（命中即引用，不重证）

| 面 | 命中 | 引用点 |
|---|---|---|
| 契约本体（事实①–⑧＋C1–C5＋V1–V4＋未决 1–6） | E-0325 增补三 | `docs/evidence/e0325.md`；摘要 `evidence/summaries/e0325e-chatroom-textarea.txt`（98/98，sha256 `8e597359…46a1`）；探针 `evidence/parsers/probe_e0325e_chatroom_textarea.py` |
| `FUN_6f2a1f40` 偏好链（偏好 `0x4e`→`ChatFont<N>`→miss 回退） | E-0334 MENU-EV9 §B／EV10 §A | `font/misc_ui.rs` `resolve_chat_font_6f2a1f40`（已在库） |
| `[FontHeights]` 读原语（缺键＝0.0）与 42 键表 | E-0334 EV10 §B | `font/misc_ui.rs` `MiscUiConfig::font_height` |
| 字体父链分支 2（`+0x34=0`∧柄≠0→`FUN_6f17fb40` 回算高）与句柄创建期像素高量化 | E-0334 事实⑤／MENU-EV9 E2 | `font/chain.rs` `resolve_font_height`、`font/screen_root_chain.rs` `screen_root_quantized_height_ui` |
| SetFont 体序（释旧→建新→写 `+0x30`→`vt+0x7c`） | E-0236② | `font/chain.rs` `set_font_plan` |
| 断点偏好（词首站回退＋站后空白吞除） | E-0224 事实④ | `font/markup.rs` `markup_walk`（单源） |
| **`FUN_6f0bd7c0`＝SetHeight／`FUN_6f0bd960`＝SetWidth**、列表行锚公式同构 | E-0169 增补／E-0331 C2′ | `docs/evidence/e0169.md` L95/L97 |
| **`FUN_6f0a9390(帧, ARGB, &对)`＝影色站**（写 `rt+0x200`＋阴影位移对 `rt+0x210/+0x214`＋旗标块位 4） | E-0275④⑥／E-0224②／E-0317 增补 Q7 | `glue/mapinfo.rs` `COLOR_ROW_TEXT_SHADOW`／`ROW_BADGE_SHADOW_OFFSET_UI` 先例 |
| 行帧 `CTextFrame` ctor 初值（主色 `0xFFFFFFFF`、柄 0／字号 0）与 `+0xc |= +0x10|2` 习语 | E-0334 事实⑥、MENU-EV9 §C | — |

**未命中（本窗新增落码面）**：`FUN_6f0b56e0`（ctor 终态）、`FUN_6f094840`（apply[24] 位表）、
`FUN_6f0b64d0`（MaxLines）、`FUN_6f0b5a40`／`FUN_6f0b6500`（追加／清空＋追加）、`FUN_6f0b5c90`
（行框几何）、`FUN_6f0b6520`（行解析 ring）——`crates/` 全文零引用。屏 11 现承载＝
`menuflow/runtime.rs` 屏级直发站（`line_step = px_h×1.3`、x 内缩 4px、字号硬编码 `0.011`、
无折行、无 ring）＋`LanChatroomState::chat_lines: Vec<String>`（逐行对象，与 C5 相抵）。
⇒ **判定：契约未被消费，开写。**

## 查库交叉命中的对账注记（引用既有 E-ID，不占新证据）

1. **增补三未决 2 可对账收口**：`FUN_6f0a9390` 第 3/4 参＝**阴影拷贝位移对**（E-0275⑥：
   `rt+0x210/+0x214`＝阴影拷贝位移，名效倒挂），首参 `0xff000000`＝**影色**（E-0275④：
   `FUN_6f0a9390`→`rt+0x200`）；行帧主色＝`CTextFrame` ctor 缺省白（E-0334 事实⑥）。故 C4
   「行框文字色 `0xff000000`」按库内证据读作「影色 `0xff000000`＋影偏 `(+0.001, −0.001)`」。
2. **`FUN_6f0cef10` 读法相抵（登记勘误候选，本窗不裁）**：增补三事实⑦记「测宽
   `FUN_6f0cef10`（`|c` 色码不计宽）」；E-0168 事实②／E-0188 事实③记「`|c` 末色探针（扫全串、
   记最后未闭合 `|c` 色、返回 1；E8 恰 1 caller＝`0x6f0b66cd`）」。本窗按后者只取「续行携色」
   语义，测宽一律归断行引擎。
3. **行框尺寸 setter 字段归属**：增补三未决 1 记「`FUN_6f0bd7c0`→`[+0x5c]`／`FUN_6f0bd960`→
   `[+0x58]` 宽/高归属静态不能自洽」；E-0169 已钉 `FUN_6f0bd7c0`＝SetHeight、`FUN_6f0bd960`＝
   SetWidth ⇒ 行框＝`SetHeight(行高 +0x210)`＋`SetWidth(第二实参)`。第二实参取值（增补三读作
   「可用高」）与行预算除数槽同属未决 1，仍不裁定。

## 证据 ID 与依赖

- E-0325 增补三（主契约）；E-0325 ⑤（`slot55` 绑定、`case 5` 回显格式串）。
- E-0334（MENU-EV9 §B／EV10 §A·§B／事实⑤）；E-0236②；E-0224 事实④；E-0275④⑥；
  E-0169／E-0331 C2′；E-0317 增补 Q7；E-0168②／E-0188③。
- 语料：`UI\FrameDef\Glue\GameChatroom.fdf`（仅 `War3xLocal.mpq`，`ChatTextArea` 块）；
  `UI\MiscUI.txt`（`War3Patch.mpq` 生效，`[FontHeights] ChatroomTextArea=0.011`）。
- REA：零 job（纯消费）。资源解析走产品既有 MPQ 链与 FDF 编译器（`ArchiveChain`＋
  `Definitions::load`）。

## 未决项（证据洞，本窗不猜）

| # | 洞 | 产品承载 | 归属 |
|---|---|---|---|
| U1 | 增补三未决 1：`FUN_6f0b5c90` 行预算除数槽 `[ebp-8]`＝`e2−e0`（字面 40 行／语义 4 行两读）＋行框第二尺寸实参 | 模型出 `row_budget(divisor, step)` 纯核（两读各钉一向量，不选边）；**可见行数沿旧几何估值承载并显式标 UNPROVEN** | 执行台跑 ctor＋apply＋`FUN_6f0b5c90` 直读 `+0x200` 与行框矩形 |
| U2 | 增补三未决 6：`FUN_6f0b6180` 滚到底支谓词（`+0x21c`）与 ring 槽→行框映射 | ring 只落存储序／写位／计数；**行框↔行的底锚映射沿旧承载并显式标 UNPROVEN** | `FUN_6f0b6180` 逐句 |
| U3 | 增补三未决 3：`FUN_6f0bd7c0`／`FUN_6f0bd960` 后 `FUN_6f0bd630` 重算链（`+0x58/+0x5c`→`+0x44` 矩形） | 行框矩形由几何纯核直出，不经重算链 | 同上 |
| U4 | 增补三未决 5：`ChatScrollBar` 滚动态字段「谁读来画」层 | 本窗不触滚动条 | 取证窗 |
| U5 | 行串成串体的字节级细节（`FUN_6f0ceea0`／`FUN_6f120634`／`FUN_6f0cef10` 组合） | 行串＝断行单源行的源切片＋首字色前缀（工程等价形，标注） | `FUN_6f0b6520` 逐句 |
| U6 | 缺键路径：`[FontHeights] ChatroomTextArea` 缺键读 0.0 后 `FUN_6f099ac0(name,0,0)` 的柄像素高 | 显式拒绝（`FontHeightUnresolved`，不出字），不编缺省 | 执行台 |

## 实现范围（收尾实况；与开工计划的差异随条注明）

1. `crates/war3/src/glue/textarea.rs`（新，无 feature 门）：`CTextArea` 运行期对象 `TextAreaState`
   （ctor 终态／apply[24] 体序／`FUN_6f0b64d0`／追加 `FUN_6f0b5a40`／清空＋追加 `FUN_6f0b6500`／
   行解析 `FUN_6f0b6520` ring／`set_font`＝`font::chain::set_font_plan` 单源／父链分支 2 回算高）。
   **差异**：开工计划为单文件，落码后 821 行超行数带——按职责拆出下列两件常量/纯核子模块
   （`glue/textarea.rs` 573 行＋子模块）。
2. `crates/war3/src/glue/textarea/anchors.rs`（新）：VA 锚／运行期与定义侧字段偏移／apply[24] 位表
   `APPLY24_FIELDS`／ctor 与几何常量／行框常量。
3. `crates/war3/src/glue/textarea/geometry.rs`（新）：`geometry`／`row_budget`／`row_anchor_offset`／
   `row_flags_c` 纯核（f32 同序；`row_budget` 用 `math::cvtt::cvttss2si_i32` 单源）。
4. `crates/war3/src/glue/mod.rs`：声明新模块。
5. `crates/war3/src/font/misc_ui.rs`：`SCREEN11_TEXTAREA_HEIGHT_KEY`／`chatroom_textarea_height()`。
6. `crates/war3/src/font/markup.rs`：`markup_walk` 行产物补源切片面（`MarkupRow.source`＝
   `MarkupRowSource{start,end,lead_color}`；**宽断续行携色**；断行决策零改动）＋
   `markup_row_sources`（行串成串单源）。**差异**：开工计划只写「补源切片面」；首跑套件暴露
   续行丢色（行框各自独立、无共享色态），按 E-0168② `|c` 末色探针补「续行携色」——
   TEXTBLOCK 每行基色重启（`MarkupRowChar.color`）不变。
7. `crates/war3/src/menuflow/lan.rs`：`chat_lines` 退役→`chat_area: TextAreaState`＋
   `chat_face_handles`（`(face, 请求字号)` 键形句柄表）＋`sync_chat_font` 两框同源／分键＋
   `apply_fdf_text_area`＋回显与接收追加同走 `append`＋入屏 `reset_rows`＋`chat_lines_in_order`。
8. `crates/war3/src/menuflow/lan/chat_area.rs`（新，无 feature 门；行发射需 `MENU_Y_SCALE` 故作
   显式入参）：`emit_chat_area_rows`（待解析则按文本宽断行入 ring，再按行几何发射末 N 行；
   字体未解＝`ChatAreaEmitRefusal::FontUnresolved` 显式拒绝）＋`legacy_visible_rows`
   （**UNPROVEN** 几何容量估值）。
9. `crates/war3/src/menuflow/assemble.rs`：装配期 FDF apply（屏 11 槽树）。
10. `crates/war3/src/menuflow/runtime.rs`：屏 11 旧直发估值站撤销，改调 `chat_area`（fontraster 门内）。
11. `crates/war3/tests/menu_chat_hist_e0325.rs`（新）：T0–T8。
12. 同域旧断言三处随承载更新：`crates/war3/tests/menu_lan_e0325.rs` t5、`menuflow::lan` 单测
    `lan_create_speed_and_chatroom_format` 与 `e2e_t5_chatroom_chat_echo_start_and_escape`
    （后者＝活 `MenuRuntime` 在 fontraster 档下 refresh 发射站已解析并释放缓存，断言改两表示归一比较）。

## 验证结果（定向口径；全量未跑〔多窗口令 2026-12-05〕）

跑在主目录工作树（HEAD 班中前移 `50d1b728`→`619841c3`→`1b9a9202`，含他窗在途 `crates/` 改动；
日志 `.local/menu-chat-hist-20261209/`）。工具链真身前置 PATH（`D:\c-migrated\rustup\toolchains\
stable-x86_64-pc-windows-msvc\bin`）。

| 项 | 命令 | 结果 |
|---|---|---|
| 新套件（fontraster 档） | `cargo test -p war3 --features fontraster --test menu_chat_hist_e0325` | **9 passed; 0 failed**（3.07s）EXIT=0（`t_new8.log`） |
| 新套件（默认档） | 同上去 `--features fontraster` | **8 passed; 0 failed**（T8 门内不编译） |
| 同域回归（fontraster 档 24 套件） | `cargo test --no-fail-fast -p war3 --features fontraster --test …` | **225 过／1 红**（`regress_fr2.log`）；唯一红 `font_pixels_e0235::menu_tree_text_scale_bands`＝HEAD 存量 |
| 同域回归（默认档 14 套件） | `cargo test --no-fail-fast -p war3 --test …` | **133 过／0 红** EXIT=0（`regress_default.log`；lib 重编 1 次，无整库重编） |
| lib 单测 | `cargo test -p war3 --features fontraster --lib -- menuflow::lan:: glue::textarea menuflow::lan::chat_area` | **25 passed; 0 failed**（14.39s）EXIT=0（`lib_fr2.log`） |
| check（默认档） | `cargo check -p war3 --all-targets` | **EXIT=0**（24.90s）（`check_all_default.log`） |
| check（fontraster 档） | `cargo check -p war3 --features fontraster --all-targets` | **EXIT=0**（27.73s）（`check_all_fr.log`） |
| rustfmt | `rustfmt --edition 2021 <单文件>` 二跑 `--check` | 触及 12 件 0 差异；CRLF 检出形逐件恢复（CR＝LF） |

fontraster 档 24 套件逐件：`evidence_index_format` 5／`font_atlas_e0224` 11／`font_cellplace_e0150` 7／
`font_cjk_atlas_e0275` 3／`font_emit_e0224` 21／`font_kern_e0234` 10／`font_markup_e0111` 13／
`font_pixels_e0235` 2 过 1 红／`font_shadow_e0234` 4／`fontraster_e0217` 4／`game_client_menu` 13／
`menu_all_screens_seq_e0306` 5／`menu_chatroom_teamsetup_e0321` 6／`menu_editbox_caret_e0315` 9／
`menu_font_chain_e0334` 11／`menu_lan_e0325` 8／`menu_lan_subscreen_e0331` 19／
`menu_lmcreate_widgets_e0325` 7／`menu_popup_items_e0334` 5／`menu_s9rows_consume_e0169` 7／
`menu_text3_e0334` 17／`menu_text_e0334` 13／`menu_text_emission_e0315` 8／`slot55_loading_band_e0287d` 17。

默认档 14 套件逐件：`evidence_index_format` 5／`font_cellplace_e0150` 2／`font_emit_e0224` 19／
`font_markup_e0111` 12／`menu_chat_hist_e0325` 8／`menu_chatroom_teamsetup_e0321` 6／
`menu_editbox_caret_e0315` 8／`menu_font_chain_e0334` 8／`menu_lan_e0325` 8／`menu_lan_subscreen_e0331` 19／
`menu_lmcreate_widgets_e0325` 6／`menu_text3_e0334` 17／`menu_text_e0334` 13／`menu_text_emission_e0315` 2。

**存量红归因**：`font_pixels_e0235::menu_tree_text_scale_bands`（主菜单树字形均高 8.9<9.0）——
`.zcode/plans/options-align-20261204.md` 未决③定因＝zh-CN 语料＋该测试 provider 无 CJK 接管；
LMCREATE-W（2026-12-06）任务记录载「在纯 HEAD 树复现同读数」，归 font_pixels 归属窗。其路径
（`emit_screen_text_quads`×`MainMenuFrame` 树）不经过本刀改动的决策面。

**他窗在途阻断（不代修）**：班中主目录两度因对局线在途件破编译 EXIT=101
（`tick_exec/native/blight_goldmine.rs:160` 引用的 `haunted_mine_base` 未同步进 `records.rs`；随后
`tick_exec/native/units.rs:668` 语法错）——等其收口后原命令重跑即得上表读数。

**原版一致性未验收。** 可见行数（U1）与行↔行框映射（U2）＝UNPROVEN 承载。并行取证窗
CHAT-LAYOUT-EV2（E-0325 增补四，`evidence/parsers/e0325f_chat_layout_rig.py` 在途未入库）正在
执行台上跑真 `FUN_6f0b5c90`；其读数登记后可据 `row_budget` 纯核直接换接 `legacy_visible_rows`。

## 未决项（收尾状态）

| # | 洞 | 状态 |
|---|---|---|
| U1 | 增补三未决 1 行预算除数槽 | 维持；产品可见行数＝几何容量估值（UNPROVEN） |
| U2 | 增补三未决 6 滚到底行映射 | 维持；产品沿「末 N 行、自上而下」（UNPROVEN） |
| U3 | 增补三未决 3 `FUN_6f0bd630` 重算链 | 维持 |
| U4 | 增补三未决 5 `ChatScrollBar` | 维持（未决 4 接收追加格式化沿既有承载） |
| U5 | 行串成串体字节级细节 | 维持；产品＝源切片＋首字符色前缀 |
| U6 | 缺键路径柄像素高 | 维持；产品显式未解不出字 |
| U7 | `FUN_6f0b5b10` 体／`+0x228` 清除站／尺寸变化重断行／断行 CJK 路径／客机入屏清历史 | 新登记五条 |

**勘误候选（归归属窗）**：①增补三事实⑦ `FUN_6f0cef10`「测宽」与 E-0168②／E-0188③「`|c` 末色探针」
读法相抵；②`fdf/fields/masks.rs` TextArea 面 attr 标签 LineHeight／Inset 名位对调。
