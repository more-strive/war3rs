# EDITBOX-CJK-W 编辑框缺省档中文出字面（2026-12-08，菜单台账 R129）

## 目标

修用户报障「菜单里面创建游戏进去的输入框（用户名称）输入中文显示的是方框框」：局域网玩家名称输入框（`LocalMultiplayerJoin.fdf` `PlayerNameEditBox`）输入中文后画面出 `.notdef` 方块。纯消费：零新 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 证据（全在库）

- **E-0334 事实①、契约 C1/C4**：`CEditBox` 主文字帧 `+0x254` ctor 终态柄/字号＝0；本地屏 `PlayerNameEditBox`／Options `GamePortEditBox` 语料**无** `EditTextFrame` ⇒ 出字按 C6 父链落**缺省档**。
- **E-0275 事实②/⑦**：`UI\war3skins.txt` `[Default]` 六键（MasterFont / MessageFont / ChatFont / EscMenuTextFont / InfoPanelTextFont / TextTagFont）全部＝`Fonts\dfst-m3u.ttf`；基准语言 zh-CN（`config.txt` `LANGID=0x00000804`）⇒ 缺省档在本语料实际 face＝dfst。
- **用户令 2026-11-19「跟随本机实测行为」**：本机原版编辑框输入中文正常显示（dz_w3_plugin/version.dll 字体面）；既有 `cjk_takeover` 门即该令的机械重建，但门只判「帧字体名非空且 ≠ 主 face 文件」，编辑框无名可判。
- **`font/raster.rs` 头注 7**：缺字（`FT_Get_Char_Index=0`）按 FT2 默认渲染 `.notdef` ⇒ 主 face（FRIZQT，无汉字）出中文字形即方框。

## 根因

产品编辑框出字站一律传 `AtlasGlyphProvider` 主面（FRIZQT）：
- 屏 8/11 局域网直发站（`menuflow/runtime.rs` 屏 8 `PlayerNameEditBox`、屏 11 `ChatEditBox` 正文）；
- 通用控件叠层（屏 3 `GamePortEditBox`、屏 4 `NewProfileEditBox`）：正文 `editbox_main_text_quads`、光标 `editbox_caret_quads_scrolled`、滚动测宽 `resolve_editbox_scroll_shift_px`。

编辑框无名 ⇒ `cjk_takeover` 恒 false ⇒ 汉字取 FRIZQT 的 `.notdef`。

## 实现

- `render/atlas/providers.rs`：新增 `AtlasGlyphProvider::editbox_face_view()`——CJK face 在场 ⇒ `FaceView{cjk=true}`（dfst）；缺席（装载失败降级）⇒ 主 face（豆腐面如实，不造替身）。门语义与 FDF TEXT 帧 `cjk_takeover` 分离。
- `menuflow/runtime.rs`：四处编辑框出字站改用 `provider.editbox_face_view()`（屏 8 正文、屏 11 正文、通用叠层正文、光标＋滚动测宽同面）。
- 不改：`cjk_takeover` 门、FDF TEXT 帧面选择、其它无名字代码建帧（版本串等）、字号链（`EditTextHeight`/缺省 0.012）、栅格与图集打包。

## 验证（定向套件；全量未跑·多窗口令 2026-12-05）

- 新测 `menuflow::lan::tests::e2e_lmjoin_player_name_chinese_glyphs_come_from_cjk_face`（`fontraster` 门内，真档语料）：进屏 8 输入「玩家」→ 断言图集带面标记键（bit31）的「玩」「家」有放置、主 face 同字键无放置。
  - **先红**：临时把屏 8 出字站回退为 `&provider` ⇒ `玩@12: 编辑框字形应由 CJK face 出字（带面标记键有放置）` 失败。
  - **后绿**：恢复后 1/1 通过。
- 回归：`cargo test -p war3 --features fontraster --lib menuflow::` **70/70**；`font_cjk_atlas_e0275` 3/3、`menu_editbox_caret_e0315` 9/9、`menu_text3_e0334` 17/17、`menu_text_e0334` 13/13、`evidence_index_format` 5/5。
- `cargo check -p war3 --features fontraster --lib` EXIT=0（19 warning 全为他窗在途件既有面）。

## 未决 / 沿留

- 编辑框字号未变（屏 8 实测 px_h=12，E-0334 C6 缺省档）——若用户目测字号不符原版，归字号链取证面，非本刀。
- HUD 局内聊天框（`hudframes`）字体面不在本刀。
- 其它无名字代码建帧（版本串等）仍走 FRIZQT——是否同样受 `[Default]` 映射覆盖未逐帧取证（E-0275 事实②「FDF 帧级名在 glue 带安装环覆盖前＝FRIZQT 回退链」）。
- 多窗口在途件（`menuflow/sp_profile.rs`、`render/splat_draw.rs` 等他窗 M/?? 态）零触碰零卷入。

## 登记（恢复断面窗补记，2026-12-08）

- 原窗调度暂停打断于提交前；恢复窗复核在途件完整性（providers/runtime 六 hunk/lan e2e/e0275.md 消费注记/EVIDENCE E-0275 行 token 五件齐、与本记录实现节一致）后按本记录收尾。
- 台账 R129 节＋TRACKS 台账末节索引菜单行（128→129）＋TR-GLUE 前沿 ⓪ 换轮＋EVIDENCE E-0275 行增补 token「缺省档出字面＝dfst（编辑框中文）」（BLOBFILE 自 HEAD 字节构造单行替换；工作树 EVIDENCE 为陈旧基副本、余六行相抵按 HEAD 收敛不携入）。
- 恢复窗复跑验证实数：`menuflow::` lib 过滤（fontraster）80/80〔较原窗 70 增量＝R126 MINIMAP-W 与 SP4-PROFILE-W 落库测试〕、`font_cjk_atlas_e0275` 3/3、`menu_editbox_caret_e0315` 9/9、`menu_text3_e0334` 17/17、`menu_text_e0334` 13/13、`evidence_index_format` 5/5、`cargo check -p war3 --features fontraster --lib` EXIT=0；隔离 `CARGO_TARGET_DIR=.local/editbox-cjk-20261208/target`。全量未跑（多窗口令 2026-12-05）。
- 文件面修正：`docs/evidence/e0334.md` 工作树「消费注记四」系 SP4 面（R128）件、已随 `5d087305` 落库——非本窗面；`menuflow/sp_profile.rs`/`single_player.rs`/`mouse.rs`/`assemble.rs`/`menuflow.rs` 同理（SP4 R128 已提交）；`render/terrain_cliff_fallback/index_body.rs` 他窗在途件零触碰。
