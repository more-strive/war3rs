# 屏 11 `GameChatroom` 选项补齐（`TeamSetup`/`PlayerSlot` 真控件＋`.w3i`/`war3map.wts` `TRIGSTR_` 展开＋小地图真图＋CJK 直发出字，2026-12-08）

## 1. 目标

补齐用户指出的菜单创房进入屏 11（`GameChatroom`）四项未做完/错位能力：
1. `TeamSetup` / `PlayerSlot` 真 FDF 控件排布与 5 组交互菜单（`NameMenu` / `RaceMenu` / `TeamButton` / `ColorButton` / `HandicapMenu`、自定义势力金色标题、`FUN_6f282960` 权限矩阵、房主/客机 `lan_net` 槽位同步）；
2. `war3map.wts` 状态机解析与 `.w3i` `TRIGSTR_` 展开（消除地图列表 / `MapInfoPane` / `TeamSetup` 中的 `TRIGSTR_50000` 与势力名未展开问题）；
3. 屏 11 `MinimapImage` 归档真图解码与 `.mmp` 图标叠加（复用 R126 屏 9 同源 `MinimapImageSource` 链）；
4. 屏 8/11 局域网直发出字切到 `dfst-m3u.ttf` CJK 字体面，消除中文局名/玩家名/聊天行的方块 `□`（屏 11 `ChatEditBox` `0.015` 字号链与并行窗 `MENU-FONT-W` 叠加共存、零冲突）。

## 2. 证据 ID 与资源 / REA 依赖

- **主证据**：
  - `E-0321`（含本窗新增补 **TEAMSETUP-EV**，见 `docs/evidence/e0321.md` 与 `docs/EVIDENCE.md`）：零桥 PE32 + Capstone + Unicorn 真字节探针 `evidence/parsers/probe_e0321b_teamsetup_ui.py` → `evidence/summaries/e0321b-teamsetup-ui.txt`（14/14 PASS，2,136 B，sha256 `b6b26f05d1f23123f11a8e5bb0e11c553d753da48e49f33f283c0393fb9cfad6`，`--check` MATCH）。
  - 既有互证：`E-0211` 增补 V（`TRIGSTR_` 索引解析单源）、`E-0212` A11（`FUN_6f6d7e70` `.wts` 解析）、`E-0264`③（`ReplaceableTextures\TeamColor\TeamColor{:02}.blp`）、`E-0275`②⑦ + `E-0334` MENU-EV9（`dfst-m3u.ttf` 与 `ChatroomChatEditBox=0.015`）、`E-0277`②、`E-0325`、`E-0329`④⑤、`E-0331`。
- **目标二进制锚**（零 REA job，纯零桥静态+Unicorn 验证）：
  - `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **纪律声明**：零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉推断/OCR、不建 Git worktree。

## 3. 实现范围

- **取证登记**：
  - `evidence/parsers/probe_e0321b_teamsetup_ui.py`
  - `evidence/summaries/e0321b-teamsetup-ui.txt`
  - `docs/evidence/e0321.md`（新增 TEAMSETUP-EV 增补节 Q1–Q4 + 契约 C5–C7）
  - `docs/EVIDENCE.md`（E-0321 索引行增补 token）
- **代码落点**：
  - `crates/war3/src/mapload/wts.rs`、`crates/war3/src/mapload.rs`：`WtsTable::parse` 与 `expand_in_place`（单源复用 `world_runtime::quest_board::trigstr_index`）。
  - `crates/war3/src/glue/mapinfo.rs`：`parse_map_info_from_w3i_and_wts`、`MapLobbyMeta`、`parse_map_lobby_meta`。
  - `crates/war3/src/menuflow/maplist.rs`：接入 `war3map.wts` 展开（`load_map_info_with` / `extracted_row_title`），新增 `load_lobby_meta_for` 与 `resolve_minimap_for`。
  - `crates/war3/src/glue/teamsetup.rs`：新增 Q1–Q3 常量表与纯核（`NAME_MENU_KEYS`、`RACE_MENU_KEYS`、`HANDICAP_MENU_LABELS`、`name_menu_decode`/`encode`、`slot_controls_visible`、`team_color_texture_path`）。
  - `crates/war3/src/menuflow/lan_net.rs`：新增 `client_request_slot_change(flag, value)`（涵盖 Race/Team/Color/Handicap 四类客机变更）。
  - `crates/war3/src/menuflow/lan/teamsetup_ui.rs`：屏 11 `TeamSetup`/`PlayerSlot` 真 FDF 控件模板编译（含 `DownloadValue` 行高补齐与内嵌菜单子帧隐藏）、双路排布、5 组控件弹窗与 `FUN_6f29eac0` 翻向、悬停、`FUN_6f282960` 权限门、队色 BLP 渲染与合成。
  - `crates/war3/src/menuflow/lan.rs`、`assemble.rs`、`mouse.rs`、`runtime.rs`：装配期编译 `PlayerSlot` 模板与串表；创房/入房同步 `MapLobbyMeta`（初始槽位与自定义势力名）与 `MinimapImageSource`；鼠标点击/移动接入弹窗与 `lan_net` 同步；屏 8/11 直发文本切到 `provider.editbox_face_view()`（`dfst` CJK 面）；刷新期合成屏 11 小地图真图与 `TeamSetup` 真控件。
  - `crates/war3/tests/menu_chatroom_teamsetup_e0321.rs`：6 例端到端验收测试（T1–T6）。

## 4. 未决项

- `TeamSetup` 超过容器可视高度时的独立滚动条（12 槽 + 多自定义势力标题场景）暂未单独取证接线；常规 2–12 槽均完整渲染。
- 主目录内存在其他并行窗（宽屏 `UiScale` `_xy`）在途未闭合改动，因此本轮定向验证在隔离基线树（`git archive HEAD`＋本窗与 `MENU-FONT-W` 字体件）实跑并通过，未碰他窗文件。
- 未提交/推送、未重新打 `dist/menu-preview/menu_preview.exe` 包（待用户确认是否提交或重打包）。

## 5. 验证结果

- `python -I evidence/parsers/probe_e0321b_teamsetup_ui.py --check` → `CHECK MATCH (2136 B, sha256=b6b26f05…fad6)`
- 定向套件（隔离基线树，合计 **79/79 passed，0 failed**）：
  - `menu_chatroom_teamsetup_e0321`（新套件）：**6/6 passed**
  - `cargo test --lib mapload::wts`：**1/1 passed**
  - `cargo test --lib glue::teamsetup`：**10/10 passed**
  - `cargo test --lib menuflow::lan::`：**20/20 passed**
  - `menu_lan_e0325`：**8/8 passed**
  - `menu_lan_subscreen_e0331`：**19/19 passed**
  - `menu_skirmish_deep_e0321`：**4/4 passed**
  - `menu_sp_closure_e0329`：**6/6 passed**
  - `evidence_index_format`：**5/5 passed**
- `cargo check -p war3 --features "render fontraster win32" --bin menu_preview`：**EXIT 0**
- 全量未跑（多窗口令 2026-12-05）。
