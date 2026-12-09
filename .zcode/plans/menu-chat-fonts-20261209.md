# MENU-CHAT-FONTS-W 任务记录（菜单线纯消费写码窗：屏 11 聊天输入框接入五档真字体）

- **日期**：2026-12-09
- **轨道 / 角色**：菜单线纯消费写码窗（任务书代号「屏 11 聊天输入框接入五档真字体」，台账号 R147 预认、提交前重读核定），消费已登记证据落码，零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。
- **开工核**：
  - `HEAD`：开工时 `b511928e`（R146 MENU-EV11 取证窗在案；R145/R144 等前序轮次齐）。
  - 目标二进制：`testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（Get-FileHash 核符）；`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（核符）。
  - 台账号位：菜单台账末节第 146 轮（R146＝MENU-EV11 纯取证窗，`72f5f964`）⇒ 本窗认 R147（提交前重读 HEAD 台账末节核定）。
  - 共享桥：零 REA job（本窗纯消费；证据空洞按「查库→登记未决→后续取证窗」处理，不现场投 job）。
  - 工作树：开工 `git status` 干净（快照中的 e0317/e0334/两台账 M 件已由他窗收口入库）。

## 目标

屏 11 `GameChatroom ChatEditBox` 偏好 `0x4e` 五档出字：`face_view_for_font_path` 由「主 face vs CJK face 二选一」扩为五档真 face 路由，1/3/4 档（dffn_b31/tt5500m_/DFHeiMd）不再折入同一 CJK cache；字体身份进图集缓存键，保证不同 face 同码点同字号独立度量、栅格、发射；越界回退沿 `FUN_6f2a1f40` 已证语义（miss→解析原始名→MasterFont→dfst）。

## 证据 ID 与依赖（命中即引，零重复取证）

- **E-0334 增补 MENU-EV9**（R130）：§B `FUN_6f2a1f40` 四支（pref→`ChatFont<N>`→miss 回退 MasterFont）、屏 11 `ChatEditBox`＝`FUN_6f2bcd60`→`FUN_6f2a1f40`＋`FontHeights\ChatroomChatEditBox=0.015`＋`FUN_6f0b0350` 8 帧；契约 MF-2。摘要 `evidence/summaries/menu-ev9-*.txt`。
- **E-0334 增补 MENU-EV10**（R135）：§A 键构造 `%s%u`＝`FUN_6f2a1ee0`、8 支矩阵（pref 0-4 全命中、5/9/0xff miss→回退解析原始名）、`FUN_6f2a1f40` 本体不读 ChatFontEnabled/ChatFontCount；**落码契约①**＝五档映射（0=dfst/1=dffn_b31/2=frizqt/3=tt5500m_/4=DFHeiMd）与越界回退＝解析原始名；§A.8 两件可读面（dffn_b31 4,418,256B `555e8b10…`、DFHeiMd 1,603,592B `c951467a…`）。摘要 `evidence/summaries/menu-ev10-*.txt`。
- **E-0334 增补 MENU-EV11**（R146）：**落码契约①**＝五档语言面向（0=简中/1=繁中 13068/2=纯拉丁/3=繁中无简/4=韩文）；§A.4 war3.mpq 六件全解大小＋sha256 钉（dfst 6,221,576 `da03874d…`、FRIZQT 62,316 `8f798feb…`、tt5500m_ 5,034,348 `105d27eb…`、dffn_b31/DFHeiMd 同 EV10 钉）；§A.5 五档 SFNT/format-4 cmap 全点覆盖（unitsPerEm/numGlyphs/段数/区分码点 gid：dfst 中=715 简 0x7B80=4761 A=37、friz A=36 CJK 0、tt55 中=632 简 0x7B80 无段 A=37、dffn 中=1050 简 0x7B80=notdef A=66、dfheimd 韩 [ac00..d7a3] delta=0x6c70 A=68）。摘要 `evidence/summaries/menu-ev11-static-corpus.txt`（48/48）、`menu-ev11-emu.txt`（10/10）。
- **E-0025**（`crates/war3/src/mpq/explode.rs` PKWARE DCL 产品单源）＋产品 MPQ 栈 0x08 扇区通道（`mpq/mod.rs` 分发表）——war3.mpq 六字体经产品链可读（EV11 双件标定 MATCH 机械证明）。
- **E-0275**②③（skins `[Default]`＝dfst、`DAT_6fbb9ca8` 装配带——CJK 接管面与 `face_view_for_font_path` 既有语义源）；**E-0224**（图集对写映射/键域）；**E-0217/E-0150/E-0236**（栅格带/键形/装载恒等）。

## 实现范围（证据边界内）

1. **`render/atlas/providers.rs`**：新增 `ChatFontFace` 五档 face 身份（档位映射＝EV10 契约①）＋图集键面标记表（**既有双面键值不变**：FRIZQT 主面=0、dfst CJK=bit31——2026-11-28 追刀⑤ 键值兼容；新三档 bit30/bit29 组合 0x4000_0000/0xC000_0000/0x2000_0000，与既有两族零碰撞，size 域限 ≤0x1FFF）；`AtlasGlyphProvider` 增三档扩展 cache 槽＋`with_chat_cache` 声明；`FaceView.cjk: bool` → `face: ChatFontFace`（既有构造站全走 Main/Dfst 双值映射，行为不变）；`face_view_for_font_path` 扩五档路由＋缺档可用性降级链（扩展档缺→dfst 若在场→主 face；降级语义沿留登记）。
2. **`menuflow/runtime.rs`**：`FontRuntime` 增 `chat_extra` 三档 cache 槽；refresh() 屏 8/11 直发站（~2787 provider）与控件叠层站（~3818 provider）挂三档 cache（屏 11 出字两 provider 源）；`face_view_for_font_path` 两消费站（~3034 直发＋~3849 叠层）随路由升级自动五档化。
3. **`menuflow/assemble.rs`**：`assemble_font` 装载三档扩展 face（`chain_read` 产品 MPQ 链、长度门＝EV11 §A.4 钉；装载失败=结构化缺档行，沿 CJK-FACE-MISS 先例）。
4. **定向测试**：`menu_font_chain_e0334.rs` 增 T9（默认门：五档路径→face 映射＋键标记表兼容不变式＋真语料 `[ChatFonts]` 五键）与 T10（fontraster 门：war3.mpq 五档读件 len+sha256 钉、format-4 cmap 区分码点 gid 机械解析、五档发射图集键身份＋同码点五 face 独立缓存＋切档重入不重打包）；`menuflow/lan` e2e 增 pref 1/3/4 切档出字键断言。

## 边界与不触碰面

- HUD 聊天框（`CChatEditBar` 0.013）、CTimerTextFrame、FontHeights 全站普查、加载玩家槽＝各自域，本窗零触碰。
- E-0337 下拉数据源由其现有实现持有（零触碰）。
- ChatTextArea（屏 11 聊天区）零触碰（其 face 面未在本窗范围）。
- 生产代码不新增 sha256 依赖：装配面长度门（dfst 先例），哈希/cmap 核验归测试件（EV11 §A.4/§A.5 钉）。

## 未决项（收班态）

1. **扩展档缺档可用性降级链（推定承载，沿留登记）**：三档扩展 face 缺档时降级 `Dfst`（再降主 face）——依据＝MENU-EV9 §C.4「`GameChatroom` 无 `StandardFrameTemplate`，编辑框 8 帧无自有字体时父链落槽 0 缺省 dfst」的结构推定；引擎对字体文件**装载失败**的运行期真值未取证（归后续取证窗）。
2. **屏 11 `ChatTextArea` 聊天区 face 面未在消费范围**：仍走既有承载（其 face 源未在本窗证据链内，零触碰）。
3. **生产装配面长度门**：`assemble_font` 三档扩展 face 只做长度门（dfst 先例）；sha256/cmap 核验归测试件（EV11 §A.4/§A.5 钉），产品不新增 sha256 依赖——有意边界非缺口。

## 号位与验证结果

- **号位**：开工台账末节第 146 轮预认 R147；班中 battle 窗落 R205（对局台账，菜单台账不动）；提交前重读 HEAD=`8b99f23c` 菜单台账末节仍 146→本窗实取 **R147**。
- **验证结果（定向实跑输出；全量未跑〔多窗口令 2026-12-05〕）**：
  - `cargo test -p war3 --features "render fontraster win32" --test menu_font_chain_e0334 --test font_cjk_atlas_e0275`＝**11 passed; 0 failed**＋**3 passed; 0 failed** EXIT=0（新 T9/T10 默认门＋T11 fontraster 门；T10 含 EV11 §A.4 sha256 钉＋§A.5 区分码点 gid 机械解析＋双份标定 MATCH 复钉）；
  - `cargo test -p war3 --features "render fontraster win32" --lib menuflow::lan`＝**24 passed; 0 failed** EXIT=0（含新 e2e_screen11_chat_font_tiers_1_3_4_and_reentry）；
  - 同域十套件全绿 EXIT=0：menu_text_e0334 13/13·menu_text3_e0334 17/17·menu_editbox_caret_e0315 9/9·game_client_menu 13/13·font_emit_e0224 21/21·font_cellplace_e0150 7/7·fontraster_e0217 4/4·menu_lan_e0325 8/8·menu_lan_subscreen_e0331 19/19·menu_all_screens_seq_e0306 5/5；
  - `cargo check -p war3 --features "render fontraster win32" --bin menu_preview --bin game_client` EXIT=0（23 警告全为既有基线，触及件零新警告）；
  - `evidence_index_format` 5/5（改后 EVIDENCE 实跑）；
  - 触及七件 rustfmt 双跑幂等（哈希比对）＋CRLF 检出形恢复 CRLF；
  - 中途修正两处测试自身缺陷（非产品缺陷）：T10 cmap 探针 idRangeOffset 域 glyphId=0 应判 notdef（Some(0)）而非无段（None）——与 EV11 §A.5 dffn 简 0x7B80=notdef 钉对齐；T11「他族零放置」断言未考虑前序档合法放置，改「本档发射只新增自有键族」两段式。
- **零**：零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR、零 crates/ 外域触碰（他窗 5 文件＋battle 台账 M 零触碰零卷入）。
