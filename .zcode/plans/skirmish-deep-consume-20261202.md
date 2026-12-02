# M20 纯消费写码窗任务记录：Skirmish 深层三子面板全链消费（E-0321）

- **日期**：2026-12-02
- **开工基点**：`1816dfb3`（E-0321 S5 纯取证窗提交后）
- **目标**：纯消费 E-0321 契约 C1–C4，落地 `AdvancedOptionsState` 状态机与 Skirmish case 9/10 面板切换、精化 `TeamSetup`/`PlayerSlot` 9B 槽记录带解码与 setter/观战门、以真实生效 MPQ 链 `UI\WorldEditData.txt` + `UI\WorldEditGameStrings.txt` 替换 M18 手写 `map_size_label`/`tileset_label`、并落地 `MinimapImage` 预览加载优先级与贴图叠层。零新取证、零 REA job、零 War3.exe 启动。
- **消费证据 ID**：`E-0321`（主契约 C1–C4）、`E-0277`（TeamSetup/PlayerSlot 框架）、`E-0317`（Skirmish 列表与 MapInfoPane）、`E-0130`（MPQ 覆盖序）。
- **资源 / REA 依赖**：复用 `testdata/WarcraftIIIFrozenThrone/` 生效 MPQ 链读取 `UI\WorldEditData.txt`、`UI\WorldEditGameStrings.txt` 与 `Skirmish.fdf`；真图 `.w3x/.w3m` 预览流测试。

## 证据契约（写码前锁死）

- **C1（`AdvancedOptionsState` 与 Skirmish case 9/10 面板切换）**：
  - `ADV_OPT_PAIRS` 7 对精确帧名（`LockTeams`/`TeamsTogether`/`AdvSharedControl`/`RandomRaces`/`RandomHero`/`Observers`/`MapVisibility`）；
  - 默认旗标常量 `ADV_OPT_DEFAULT_FLAGS = 0x648`（`0x600 | 0x40 | 0x8`），Skirmish 初始化禁用 idx 3（`RandomRaces`）与 idx 5（`Observers`）；
  - `pack_flags()` 精确复现 `FUN_6f2c1510`（5 CheckBox 位 `0x600/0x40/0x10000/0x40000/0x20000` + `ObserversMenu 0/1/2 → 0x30/0x20/0x400000` + `MapVisibilityMenu 0/1/2/3 → 0x8/0x1/0x2/0x4`）；
  - `SkirmishPanelMode`：`MapInfo = 0`（初始态，隐 `AdvancedOptionsPanel`）／`AdvancedOptions = 1`；case 9 (`AdvancedOptionsButton`) 切回 `MapInfo(0)`、case 10 (`MapInfoButton`) 切到 `AdvancedOptions(1)`，同步驱动 `FrameArena` 显隐与 `Play` 旗标。
- **C2（`TeamSetup` 9B 槽记录带解码与 setter 精化＋观战门）**：
  - `SlotRecord9B::decode(bytes: [u8; 9])` 完整解析 `[player_id, download_percent, status, is_computer, team, color, race, ai_difficulty, handicap]`；
  - 精化三 setter：`format_download_progress(u8)`（`0xff→FILEPROGRESS_UNKNOWN`, `0xfe→FILEPROGRESS_ERROR`, `<100→"%u"`, `>=100→""`）、`format_team_label(team, team_count, is_referee)`（`team==0x0c → REFEREE/OBSERVER`，`<team_count → "TEAM <team+1>"`）、`is_valid_color(color)`（`<12`）；精化 `handicap_menu_index(v)`（`100→0, 90..=99→1, 80..=89→2, 70..=79→3, 60..=69→4, _→5`）；
  - `SlotRecord9B::is_observer_slot()`（`team == 0x0c` 走观战清隐三连：Race=`REFEREE`/`OBSERVER`、Handicap=`NA`）；
  - `team_popup_entries(team_count, has_obs, is_referee)` 复现 `FUN_6f29eac0`。
- **C3（`WorldEditData.txt` + `WorldEditGameStrings.txt` 真实配置表替换手写表）**：
  - `WorldEditLookupTable::parse(world_edit_data_txt, world_edit_game_strings_txt)` 按 `FUN_6f701fe0`/`FUN_6f702230`/`FUN_6f7002c0` 解析 `[MapSizes]`（`NumSizes` + `Size%02d = threshold,WESTRING_*`）与 `[TileSets]`（`<ch> = WESTRING_*`）并在 `[WorldEditStrings]` 中展开 `WESTRING_*`；
  - 替换 `glue/mapinfo.rs` 中的手写 `map_size_label`/`tileset_label`（保留纯数据驱动接口，无表时回退 `WESTRING_UNKNOWN`），`MenuRuntime` 装配期从生效 MPQ 链装载 `UI\WorldEditData.txt` 与 `UI\WorldEditGameStrings.txt` 喂入 `SkirmishMapListState`。
- **C4（`MinimapImage` 预览解析优先级与叠层）**：
  - `MINIMAP_UNKNOWN_TEX = r"UI\Widgets\Glues\Minimap-Unknown.blp"`；
  - `MinimapPreviewSource`：`Cleared`（`path=None`）／`UnknownPlaceholder`（`flags & 1 != 0` 隐藏旗标或 `force_unknown` 或双档皆无）／`MapArchiveEntry(&'static str)`（按 `war3mapPreview.tga` > `war3mapPreview.blp` > `war3mapMap.blp` > `war3mapMap.tga` 优先级命中）；
  - `MapInfoPaneState` 同步产出 `minimap_tex`，在 `SkirmishMapListState::build_render_overlay` 对 `MinimapImage` 矩形发射贴图叠层。

## 验收矩阵（先于改码锁死）

- **T1（C1 `AdvancedOptionsState` & 面板切换）**：默认旗标 `0x648`、Skirmish 禁用 3/5、5 CheckBox + 3 Observers + 4 Visibility 逐位打包对拍 E-0321 Q1；Skirmish 屏 case 10 切 `AdvancedOptionsPanel` 可见 / `MapInfoPanel` 隐藏，case 9 切回。
- **T2（C2 `SlotRecord9B` & 三 setter & 观战门）**：普通 9B 槽解包＋观战槽 `team==0x0c` 清隐三连＋`format_download_progress`/`format_team_label`/`handicap_menu_index`/`team_popup_entries` 全量对拍 E-0321 Q2。
- **T3（C3 真实 `WorldEditData.txt` + `WorldEditGameStrings.txt`）**：读取真实安装目录 MPQ 链 `UI\WorldEditData.txt` 与 `UI\WorldEditGameStrings.txt`，验证 `[MapSizes]` 全部面积分级（64×64..256×256 及超界 `WESTRING_UNKNOWN`）与 `[TileSets]` 全部地形字母（`L/A/F/W/N/C/Y/V/O/K/J/I/Z/G/D/X/B`）解析结果非空且来自真实配置档。
- **T4（C4 `MinimapImage` 优先级与叠层）**：覆盖 `path=None` 清空、`MAP_HIDE_MINIMAP(flags&1)` 强制落 `Minimap-Unknown.blp`、`war3mapPreview.tga` 优先于 `war3mapMap.blp`、无图落占位贴图，并验证真语料 `Skirmish.fdf` 发射 `MinimapImage` overlay quad。
- **T5（端到端 `menuflow`）**：Skirmish 屏 case 10 → AdvancedOptionsPanel 显隐切换 → case 9 切回 MapInfoPanel + 真实 `WorldEditLookupTable` 驱动 `MapInfoPane` 显示。

## 未决项（沿留 E-0321）

- ① `war3map.mmp` 图标叠加到小地图纹理的逐像素光栅合成细节；
- ② `FUN_6f282960` 多人/房主权限使能全表。

## 实现范围

- `crates/war3/src/glue/mapinfo.rs`（C3 `WorldEditLookupTable` 真实配置表替换手写表 ＋ C4 `MinimapPreviewSource` 预览优先级）
- `crates/war3/src/glue/teamsetup.rs`（C1 `AdvancedOptionsState` / `SkirmishPanelMode` ＋ C2 `SlotRecord9B` / 三 setter 精化 / 观战门下拉）
- `crates/war3/src/menuflow/{maplist,assemble,runtime}.rs`＋`menuflow.rs`（C1 case 9/10 面板显隐切换、C3 生效 MPQ 配置表装配、C4 `MinimapImage` 叠层发射与端到端测试）
- `crates/war3/tests/menu_skirmish_deep_e0321.rs`（新验收套件 T1–T4）＋`crates/war3/tests/menu_maplist_ui_e0317.rs`（适配真实 `WorldEditLookupTable`）

## 验证结果（2026-12-02 实跑全绿）

- `menu_skirmish_deep_e0321`：**4/4**（T1–T4 全过，含真实生效 MPQ 链 `UI\WorldEditData.txt`＋`UI\WorldEditGameStrings.txt` 全量 `[MapSizes]`/`[TileSets]` 展开与 `Skirmish.fdf` `Minimap-Unknown.blp` 叠层 quad）
- `menuflow::tests`：**32/32**（含 `skirmish_deep_panels_worldedit_table_and_adv_options`）
- `glue::teamsetup::tests`：**10/10**
- 同域回归：`menu_maplist_ui_e0317` 5/5、`menu_sp_pages_e0320` 4/4、`menu_maplist_e0316` 5/5、`menu_de_consume_e0277` 6/6、`menu_options_widgets_e0315` 6/6、`menu_nav_e0270_e0271` 9/9、`glue_cases_skirmish_e0229` 16/16、`game_client_menu` 11/11、`menu_all_screens_seq_e0306` 5/5、`menu_timer_wallclock_e0270` 5/5、`evidence_index_format` 5/5
- `cargo check --workspace --lib --bins` EXIT=0；`cargo check -p war3 --features fontraster --lib --bins` EXIT=0；`./war3rs.ps1 build` EXIT=0（release 32.93s）。
