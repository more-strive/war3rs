# MENU-FONT-W：菜单线·E-0334 增补（MENU-EV9）纯消费写码（2026-12-08）

## 1. 目标

纯消费 `docs/evidence/e0334.md`「增补（MENU-EV9）」（R130）落码契约三项（MF-1 / MF-2 / MF-3）：
1. **MF-1（屏根继承链字号与 `EditTextHeight` 压倒门）**：承接 `StandardFrameTemplate`／`BattleNetFrameTemplate`（11 本地屏根＋2 BattleNet 屏根）`DecorateFileNames + FrameFont "MasterFont", 0.015, ""` 继承链（`FUN_6f06ea10`→`FUN_6f0959a0`→父链 `FUN_6f0999b0`/`FUN_6f0999d0`）；屏 3 `GamePortEditBox` 与屏 8 `PlayerNameEditBox` 升级为屏根继承链分支 2 量化字号（Y=600 `0x3c75c290` ≈ 0.015f / 15px，Y=768 `0x3c733334` / 19px）；维持屏 4/13/EscSave `EditTextFrame` 0.015；产品层闭环 `EditTextHeight`（apply[10] 位 0x20 先于 `EditTextFrame`、`+0x34 > 0` 在父链分支 1 压倒父链高但柄独立）；缺省档 `0.012f`（`0x3c449ba6`）仅作用于无 `StandardFrameTemplate` 且无代码 `SetFont` 的裸根链（如 `CTitle`）。
2. **MF-2（`UI\MiscUI.txt` 槽 `0xd` 配置源＋`FUN_6f2a1f40` 纯核＋屏 11 换接）**：复用 `profile::parse` 与 `objdb::EffectChain` 建 `UI\MiscUI.txt` 解析纯核（`[Misc] FontTexture`、`[ChatFonts]` 5 档＋`ChatFontCount=5`、`[FontHeights]` 15 核心键，行尾 `//` 注释按引擎浮点读法剥离）；建 `FUN_6f2a1f40`（偏好 `0x4e`→`ChatFont<N>`→miss 回退 `MasterFont`）纯核；屏 11 `GameChatroom ChatEditBox`（`SLASHCHATBOX`）从 R129 缺省档 0.012 换接为 `FUN_6f2a1f40` 链＋`FontHeights\ChatroomChatEditBox = 0.015`（`MaxChars = 254`）；显式登记 HUD 域 `CChatEditBar`/`CChatEditBox`（0.013 / 127）独立映射，不触碰 `game_hud/`。
3. **MF-3（11 站无名代码建帧 dfst 路由＋两记勘误承接＋43/28 普查钉）**：`CMainMenu+0x24c` 版本串等无名代码建帧（类II 5 宿主 9 站＋类III 2 宿主 2 站＝11 站）在产品菜单路径改走 `dfst`（有 `StandardFrameTemplate` 屏根走分支 2 ≈ 0.015f；无模板裸根 `CTitle` 走槽 0 分支 4 = `[Misc] FontTexture` dfst @ 0.012f）；旧证原文不动，在产品注释与纯核承接两记勘误（`DAT_6fbb9ca8 = FUN_6f2b7040` 在 `CGlueMgr` ctor 静态安装、`FUN_6f0280e0` 经 `FUN_6f175f20(0/1)` 覆写全局槽 0/1 为 `Fonts\dfst-m3u.ttf @ 0.012f`）并登记 `43 站 / 28 宿主` 类I/II/III 统计钉；逐处核实既有菜单测试旧锚并附证据依据注记。

## 2. 证据 ID 与资源 / REA 依赖

- **主消费证据**：`E-0334`（增补 MENU-EV9，R130，权威档 `docs/evidence/e0334.md` L315–343）。
- **关联互证证据**：`E-0275`（R129 消费注记与事实②③⑦、`docs/evidence/e0275.md`）、`E-0096`（② 槽初始化勘误二关联）、`E-0130`（4-MPQ 生效覆盖序基线）、`E-0166`（④ `CMainMenu+0x24c` 版本串）、`E-0236`（字体度量链/名源三通道）、`E-0315`（编辑框光标与选项控件）、`E-0325`（局域网四屏 8/9/10/11）、`E-0333`（HUD 聊天框划界）。
- **目标二进制锚**（只做静态身份引用，零 REA job）：
  - `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **双摘要验收源**（机械解析＋LF 归一 sha256 钉）：
  - `evidence/summaries/menu-ev9-static-corpus.txt`（36/36 PASS，7609B，sha256 `b6d2a2db0d70f50b3e6a3b8955ad6b470b0e5fb9318c8d41296c8955c509e9b5`）
  - `evidence/summaries/menu-ev9-emu.txt`（28/28 PASS，4579B，sha256 `1fed295e0c40f219bc4c85269e38d868e9cc7dffe6a2b388bebf525ebf4bd8f3`）
- **真 MPQ 语料锚**（E-0130 生效链 `War3Patch.mpq > War3xLocal.mpq > War3x.mpq > war3.mpq`）：
  - `UI\MiscUI.txt` 生效源 `War3Patch.mpq` 6348B sha256 `d9ed958d99793d9cf54b85bc234dff6bbde7ed2bc4686e2d61642ebc24696f3b`（`War3xLocal.mpq` 6345B / `war3.mpq` 5843B）。
- **纪律声明**：纯消费窗——零 REA job（共享桥冷态勿动）、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉模型/OCR/截图推断、不建 Git worktree。

## 3. 契约与验收输入 / 预期

### 3.1 MF-1：屏根继承链与 `EditTextHeight` 压倒门
- **新纯核模块**：`crates/war3/src/font/screen_root_chain.rs`（导出至 `crate::font::screen_root_chain`）。
  - 常量钉：`FN_PARSE_EDIT_TEXT_HEIGHT=0x6f08_54e0`、`FN_PARSE_FONT_HEIGHT=0x6f08_2000`、`FN_PARSE_FRAME_FONT=0x6f07_5cb0`、`INHERITS_COPY_TABLE_VA=0x6fb6_6028`（`[1]=0x6f06_ea10`, `[10]=0x6f08_4bf0`）、`FN_APPLY_EDITBOX=0x6f09_37d0`、`FN_EDITBOX_SET_TEXT_HEIGHT=0x6f0b_0500`（唯一调用站 `0x6f09_3965`）、`SET_FONT_HEIGHT_CALLERS_11`（11 站全在控件/apply 带、零屏幕槽 55）、`FN_EDITBOX_SET_FONT_HANDLE_DEAD=0x6f0b_02e0`；11 个 `StandardFrameTemplate` 本地屏根表＋2 个 `BattleNetFrameTemplate` 屏根表。
  - 纯核：`inherits_copy_frame_font`（`FUN_6f06ea10`）、`callback_6f2b7040`（3 支：命中/未命中/空键）、`apply_frame_font_6f0959a0`（4 门组合 E1）、`screen_root_quantized_height_ui(req_ui, viewport_y)`（Y=600→`15px / 0x3c75c290`、Y=768→`19px / 0x3c733334`）、`resolve_editbox_font_height`（分支 1 `EditTextHeight > 0` 压倒父链高但柄独立、分支 2 屏根句柄回算高、分支 4 裸根 `0.012f / 0x3c449ba6`）、`apply10_editbox_font_resolve`（apply[10] 位 0x20 先于 `EditTextFrame`）。
- **产品接线**：
  - `render/frameui/widgets.rs`：新增 `resolve_editbox_font_height_in_tree(eb, tree, frame_name, viewport_y)`（分支 1 `eb.text_height > 0.0` → 沿 FDF 树祖先链查找 `FrameFont` 按分支 2 量化回算 → 裸根分支 4 缺省 `0.012f`）；`WidgetRenderOverlay` 增 `pub editbox_font_path: Option<String>`（缺省 `None`）。
  - `menuflow/options_widgets.rs`：屏 3 `GamePortEditBox` 正文与光标叠层均走 `resolve_editbox_font_height_in_tree`（Y=600 得 `0x3c75c290` / 15px，Y=768 得 `0x3c733334` / 19px；若设 `EditTextHeight` 如 0.018f 则分支 1 压倒返回 0.018f）。
  - `menuflow/lan.rs`＋`menuflow/runtime.rs`：屏 8 `PlayerNameEditBox` 光标、滚动携出面与 runtime 直发站均改走 `resolve_editbox_font_height_in_tree`（屏根 `LocalMultiplayerJoin INHERITS StandardFrameTemplate` → 分支 2 15px@Y=600 / 19px@Y=768）。
  - 屏 4（`NewProfileEditBox`）继续维持 R128 `EditTextFrame` 0.015f；屏 13 / EscSave 静态通道维持 `EditTextFrame` 0.015f。
- **验收预期**：
  - E1 4 门组合＋E2 6 场景（含 `0x3c75c290`、`0x3c733334`、`0x3c9374bc`、`0x3c449ba6` 位型全等）；
  - 屏 3 `GamePortEditBox` / 屏 8 `PlayerNameEditBox` 在真 FDF 语料下 Y=600 出 `0x3c75c290` (15px)、Y=768 出 `0x3c733334` (19px)；置 `EditTextHeight=0.018` 后压倒为 `0x3c9374bc`；裸根合成树退落 `0x3c449ba6` (0.012f)。

### 3.2 MF-2：`UI\MiscUI.txt` 槽 `0xd`＋`FUN_6f2a1f40`＋屏 11 换接
- **新纯核模块**：`crates/war3/src/font/misc_ui.rs`（导出至 `crate::font::misc_ui`）。
  - 遵循 `docs/CONVENTIONS.md` §2.4 `from_miscdata` / `objdb::EffectChain` 单源文法：`MiscUiConfig::from_miscdata(&[u8])` 复用 `profile::parse`（剥离行尾 `//` 注释），`MiscUiConfig::from_effective_chain(&mut EffectChain)` 按生效序首命中读取 `UI\MiscUI.txt`。
  - 承载 `[Misc] FontTexture`、`[ChatFonts]`（`ChatFontEnabled`、`ChatFontCount=5`、`ChatFont0..4`、`ChatFontDisplayName0..4`）与 `[FontHeights]` 全部键（含 15 个核心钉值常量表）。
  - 纯核 `resolve_chat_font_6f2a1f40(pref_4e, misc_ui, master_font_path)` 严格对拍 E4 四支：`0→Fonts\dfst-m3u.ttf (fallback=false)`、`2→Fonts\frizqt__.ttf (false)`、`3→Fonts\tt5500m_.ttf (false)`、`9→Fonts\dfst-m3u.ttf (true)`。
  - 显式常量与边界注记登记 HUD 域 `CChatEditBar` (`0x6f98fcbc` / `FUN_6f37f380`) / `CChatEditBox` (`0x6f98fb7c` / `FUN_6f37f790`, `FontHeights\ChatEditBar=0.013`, `MaxChars=127`, 标签 `ChatFont` 色 `0xffccac12` `JustV=1`) 与 `WorldFrameChatMessage` (`0.013`) / `ChatHistory` (`0.011`)，**不触碰 `crates/war3/src/game_hud/`**。
- **产品接线**：
  - `menuflow/runtime.rs`＋`menuflow/assemble.rs`：`MenuRuntime` 持有 `misc_ui: MiscUiConfig`（装配期从生效链读 `UI\MiscUI.txt`）；装配及切入屏 11 时同步 `LanChatroomState::sync_chat_font(pref_4e, &misc_ui, WAR3SKINS_DFST_PATH)`。
  - `menuflow/lan.rs`＋`menuflow/runtime.rs`：屏 11 `GameChatroom ChatEditBox`（`MaxChars=254`）字号改为 `misc_ui.chatroom_editbox_height()`（`0.015f` 经分支 2 量化：Y=600 `0x3c75c290` / 15px，Y=768 `0x3c733334` / 19px），字体面走 `AtlasGlyphProvider::face_view_for_font_path(&chat.chat_font_path)`（经 `WidgetRenderOverlay.editbox_font_path` 统一光标、滚动测宽与直发正文三站——`pref 0x4e=0` 落 dfst，`pref 0x4e=2` 落 FRIZQT）。

### 3.3 MF-3：11 站无名代码建帧 dfst 路由＋两记勘误承接＋43/28 普查钉
- **纯核与注释承接**（`font/screen_root_chain.rs`＋`font.rs`/`font/chain.rs`/`font/face_load.rs` 勘误互指注记，旧证原文及既测旧常量不破坏）：
  - 勘误一：`DAT_6fbb9ca8`（36 处引用）唯一写站 `0x6f090bc0`←`CGlueMgr` ctor `0x6f2a7951` 安装 `FUN_6f2b7040`（len `0x3b`, sha256 `37c7625a…741932c`）三支纯核。
  - 勘误二：`FUN_6f175f20` 全镜像恰 4 站（`FUN_6f175e20` FRIZQT 0/1 后被 `FUN_6f0280e0` 读 `[Misc] FontTexture` 覆写槽 0/1 为 `Fonts\dfst-m3u.ttf @ 0.012f`），`DefaultFontSlots` 状态机对拍 E3 释放旧柄＋写入新柄。
  - 43 站 / 28 宿主普查静态表（类I 20 宿主 31 站 / 类II 5 宿主 9 站 / 类III 2 宿主 2 站 / 工厂壳 1 宿主 1 站；`FUN_6f0a9000` 3 站；`FRIZQT__.TTF` 仅 2 引用、`FUN_6f0ca1d0` 仅 3 控制台调用站）。
  - 无名建帧路由 `route_unnamed_code_frame(has_standard_frame_root, misc_ui, viewport_y)`：有 `StandardFrameTemplate`（如 `CMainMenu+0x24c` 版本串）→ 分支 2 `Fonts\dfst-m3u.ttf @ ~0.015f`；裸根（如 `CTitle` `"Warcraft III"`）→ 槽 0 分支 4 `[Misc] FontTexture` `Fonts\dfst-m3u.ttf @ 0.012f` (`0x3c449ba6`)。
- **产品接线**：
  - `render/atlas/providers.rs`：新增 `AtlasGlyphProvider::unnamed_code_frame_face_view()` 与 `AtlasGlyphProvider::face_view_for_font_path(&str)`；更新 `editbox_face_view()` 档注补齐 MENU-EV9 二进制实证。
  - `menuflow/runtime.rs`：屏 2 `CMainMenu+0x24c` 版本串 `"1.27.0.52240"`（与同机制 FPS 帧）出字由 `&provider`（FRIZQT）改走 `&provider.unnamed_code_frame_face_view()`（dfst）并按 `route_unnamed_code_frame` 量化字号（800×600 保持 `px_h=15`、`quads=12`、`right=791.8`）；`CTitle`（屏 0 裸根）路由由 `route_unnamed_code_frame(false, ...)` 单源表达（保留 `NO-DRAW screen=0 reason=pure-code-title` 装配契约不破既有测试）。

### 3.4 既有测试旧锚核实清单
- `crates/war3/tests/menu_editbox_caret_e0315.rs`：
  - `t5_real_corpus_overlays_lan_join_and_chatroom`（L696–716）：屏 8 `PlayerNameEditBox` 旧锚断言 `0.012` / `line_h == 12.0` → 依 MENU-EV9 §A（`E2.chain_600_stdroot`）升级为 `StandardFrameTemplate` 分支 2 量化字号（Y=600 `0x3c75c290` / `line_h == 15.0`；Y=810 `20.0`），并附依据注记。
  - `t6_real_font_caret_sits_at_prefix_end_in_text_cell`（L979–984）：同因屏 8 正文行高自 `12.0` 升为 `15.0`（`caret.font_height_ui` 同源），附依据注记。
- `crates/war3/src/menuflow/lan.rs`：
  - `e2e_lmjoin_player_name_chinese_glyphs_come_from_cjk_face`（L1766–1769）：屏 8 字号从 `EDITBOX_TEXT_FONT_HEIGHT_UI` (12px) 改按屏根继承链分支 2（15px），同时验证图集带面标记键 `玩@15`/`家@15` 来自 dfst 且主 face 无放置，附依据注记。
- `crates/war3/tests/menu_text_e0334.rs`（L944, L1234）：测试裸父链分支 4 与 `EDITBOX_TEXT_FONT_HEIGHT_UI` 常量位型 `0x3C44_9BA6`——依然成立，无需改动。
- `crates/war3/tests/game_client_menu.rs`（L407–420）：断言 `VERSION-EMIT screen=2 text=1.27.0.52240 quads=12`、`right=791.8`、`px_h=15`——升级后仍保持完全一致。

## 4. 实现范围与协作边界

- **允许触碰文件面**：
  - 新增：`crates/war3/src/font/misc_ui.rs`、`crates/war3/src/font/screen_root_chain.rs`、`crates/war3/tests/menu_font_chain_e0334.rs`、本任务记录 `.zcode/plans/menu-font-w-20261208.md`。
  - 修改：`crates/war3/src/font.rs`、`crates/war3/src/font/chain.rs`、`crates/war3/src/font/face_load.rs`、`crates/war3/src/glue/widgets.rs`、`crates/war3/src/render/atlas/providers.rs`、`crates/war3/src/render/frameui/widgets.rs`、`crates/war3/src/menuflow/options_widgets.rs`、`crates/war3/src/menuflow/lan.rs`、`crates/war3/src/menuflow/assemble.rs`、`crates/war3/src/menuflow/runtime.rs`、`crates/war3/tests/menu_editbox_caret_e0315.rs`、`docs/evidence/e0334.md`、`docs/evidence/e0275.md`。
  - 共享文档（仅经 `PATH=BLOBFILE` 提交，不覆盖工作树盘面）：`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/menu-parity-ledger.md`。
- **严禁触碰**：`crates/war3/src/render/mod.rs`、`frame3d.rs`、`frame_splat.rs`、`splat_draw.rs`、`terrain_*`、`game_hud/`、`game_input/`、`world_runtime/`、`script_runtime/`。

## 5. 未决项（沿留，不越界不猜测）

1. `[ChatFonts]` 5 档中 `ChatFont1/3/4`（`dffn_b31.ttf` / `tt5500m_.ttf` / `DFHeiMd.ttf`）在偏好 `0x4e=1/3/4` 下的 `FUN_6f17f870` 真实装载与 FreeType glyph 探针沿留（MENU-EV9 §D 未决①）：当前 `FontRuntime` 仅装载已核哈希的 `FRIZQT__.TTF` 与 `dfst-m3u.ttf`，`pref 0x4e=2` 命中 FRIZQT、`0/9` 命中 dfst、`1/3/4` 在 `LanChatroomState.chat_font_path` 记录真实路径并在图集侧降级复用 CJK face（缺席回退主 face）。
2. `[FontHeights]` 除 15 个核心钉值键外的其余 ~20 键消费方未逐键取证（MENU-EV9 §D 未决②），解析器完整收纳供后续窗按需消费。
3. HUD 域 `CChatEditBar`/`CChatEditBox`（0.013 / 127）、`WorldFrameChatMessage`（0.013）、`ChatHistory`（0.011）接线归 `game_hud/` 归属窗，本窗仅在 `font::misc_ui` 登记纯核与锚点。
4. `CTitle`（屏 0）当前产品装配按既有契约走 `NO-DRAW screen=0 reason=pure-code-title`，无实际绘制槽；其槽 0 分支 4（`[Misc] FontTexture` dfst @ 0.012f）已在纯核与菜单路由单源落定，待 Title 绘制启用窗直接接线。
5. `CTimerTextFrame` 与 `[Default]` 节其余四键消费者沿留（MENU-EV9 §D 未决③⑤）。

## 6. 验证结果

本窗停笔未回填，由收尾窗代跑（2026-12-08，用户令合并代收，ff6bdc06）：cargo check 三特性 lib+tests EXIT=0；新套件 menu_font_chain_e0334 6/6（t2 摘要解析标记 "("→"(0x" 修正）；menu_editbox_caret_e0315 8/8；game_client_menu 13/13（VERSION-EMIT quads=12/right=791.8/px_h=15 保锚）；menu_lan_e0325/menu_lan_subscreen_e0331/menu_lmcreate_widgets_e0325/menu_text_e0334/menu_text3_e0334 同域全绿；lib 过滤族 329/329；全量未跑（多窗口令）。§5 未决①～⑤按原样沿留。
