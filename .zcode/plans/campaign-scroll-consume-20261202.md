# M21 纯消费写码窗任务记录：E-0322 C1–C4 消费（Campaign 战役表/64 位解锁位/难度回写、CustomCampaign `.w3f` 信息面板与 `CListBoxWar3` 滚轮滚动；2026-12-02）

- **窗口性质**：菜单线纯消费写码窗 M21（纯消费已登记证据 `E-0322` C1–C4，零新取证、零 REA job、零 War3.exe 启动/attach）。
- **开工基点**：`HEAD = 83c58f6df23c97cdb6761bbf3d91a84c5578433b`（S6 纯取证窗 E-0322 闭合提交，第 93 轮，已推 `origin/main`）。
- **消费证据 ID**：`E-0322`（事实①–④、契约 C1–C4，主锚）；衔接既有 `E-0123` / `E-0160` / `E-0191` / `E-0243` / `E-0277` / `E-0316` / `E-0317` / `E-0320` / `E-0321`。
- **他窗在途（不碰不卷入）**：`crates/war3/src/world_runtime.rs`、`crates/war3/src/world_runtime/cache_hashtable/`、`crates/war3/src/script_runtime/cache_hashtable_natives.rs`、`docs/evidence/e0235.md` 等。

## 证据契约与实现范围（先于改码锁死）

1. **C1（Campaign 屏 7 战役表装载、64 位解锁位与难度回写 → 新子模块 `crates/war3/src/glue/campaign.rs`）**：
   - `parse_war3_skins_kv` 解析 `UI\War3Skins.txt` 取 `CampaignFile_V0`/`CampaignFile_V1` 与 `<Background>_V<ver>`；
   - `CampaignCatalog::parse(text)` 解析真实 `UI\CampaignStrings.txt` / `UI\CampaignStrings_exp.txt`：`[Index] CampaignList` 保留原序空串槽并同时维护跳过空串的紧凑索引表（复现 `FUN_6f2b0110`/`FUN_6f2b0070` 忽略大小写反查）、`DefaultOpen`、`Header`/`Name`/`Background`/雾与环境音 6 键、`IntroCinematic`/`OpenCinematic`/`EndCinematic`、`Mission%d`（索引 0..3，第 4 值 `default_unlocked`，路径尾 `.mdl`/`.mdx` 忽略大小写判 `type=4` 否则 `type=1`）；
   - `CampaignProgress` 精确实现 64 位位掩码读写（`FUN_6f2199e0` 新档案初值 `default_open!=0 → 0xC8000000_00000001`、`==0 → 0x08000000_00000000`、`ShowScreen=0`/`TutorialCleared=0`/`Difficulty=1`；`bits 0..=58` 任务解锁、`>=64` 恒 0、`bit 59` Mission0 自动、`bit 60` OpenCinematic 已播、`bit 61` EndCinematic 可见、`bit 62` OpenCinematic 可见、`bit 63` 战役解锁；节名 `Campaign`/`Campaign1`）；
   - `resolve_campaign_difficulty(custom_path, popup_idx)` 精确复现 `FUN_6f2c09e0`（官方战役 `{0→1, 1→2, 2→3, _→1}` 回写 `"Difficulty"`；`custom_path` 非空走自定义战役读）；
   - `CampaignListBoxView`（两级列表：`Campaigns` 复现 `FUN_6f2eac70` 含空串分隔符与 bit 63 门；`Missions(section)` 复现 `FUN_6f2eb500` 含 Intro/Open(bit62)/Mission%d(auto-unlock+bit i+.mdl/.mdx)/End(bit61)）。
2. **C2（CustomCampaign 屏 6 `.w3f` 二进制解析与 `CampaignInfoPane` → 新子模块 `crates/war3/src/glue/w3f.rs`）**：
   - `parse_w3f_bytes(raw, detail_level)` 精确复现 `FUN_6f706cb0`（`version ∈ {0,1}`、`version > 1` 拒绝、`save_count`/`editor_version`、4 定长截断 NUL 串 `0x6d`/`0x31`/`0x61`/`0x301`、`flags` bit0/bit2、`bg`/`minimap`/`ambient`、`v1` 雾参数 6 项或 `v0` 回退 `fog_style=-1, cursor_race=0`、`detail>=1` 按钮数组、`detail>=2` 地图数组）；
   - `CampaignInfoDisplay::from_w3f(w3f, is_blizzard_signed, resolve_str)` 复现 `FUN_6f2db540`：`AuthIcon`（`Icon-Map-Blizzard.blp` vs `Icon-Map-Authenticated.blp`）、`flags&1` 难度显示 `"VARIABLE"` 并置 `show_difficulty_panel=true, difficulty_select_idx=1`，否则显示固定难度串并隐藏面板；`minimap_source` 区分 `flags&4`（嵌套地图 MPQ 预览）与直接贴图路径（空落 `Minimap-Unknown.blp`）；
   - 接入屏 6 `CustomCampaignMenu`：选中 `.w3n` 时尝试从 MPQ 内读 `war3campaign.w3f` 填充 `CampaignInfoDisplay` 与 `DifficultyPanel` 显隐，缺失/解析失败回退空/默认占位。
3. **C3（`CListBoxWar3` 反向滚动条与滚轮全链 → 新子模块 `crates/war3/src/glue/scroll.rs` + 接线 `menuflow/maplist.rs`, `menuflow/mouse.rs`, `menuflow/window.rs`）**：
   - `ListScrollState` 精确复现 `FUN_6f291b10`（`first_visible = max - cur`，隐藏/禁用返 0）、`FUN_6f297b00`（滚轮 `delta > 0` 加 `step(1.0)` 上滚、`<= 0` 减 `step` 下滚并经 `FUN_6f0ab3b0` 钳制至 `[0, max]`）、槽 71 动态显隐与 `max = (total - visible)` 联动（含已显重设 `max` 时保持 `first_visible` 不跳）、`FUN_6f29b710` 选中行对齐与 `FUN_6f29b7a0` 末项置底；
   - 接入 `SkirmishMapListState`：渲染行窗口偏移从 `scroll.first_visible()` 取起点，命中测试 `handle_click` 同步使用 `first_visible()`，选中变更时自动调 `align_selected`，并新增 `handle_wheel(delta)` 供 `menuflow/mouse.rs` 与 `menuflow/window.rs` 路由 WM_MOUSEWHEEL / `MouseWheel` 到屏 5/6/13/14 列表。
4. **C4（屏 7 列表、难度回写与 3D 背景路径联动 → `menuflow/{assemble,runtime,maplist}.rs` 最小桥接）**：
   - 装配期从生效 MPQ 链读取 `UI\War3Skins.txt` 与对应 `CampaignStrings_exp.txt`（V1）初始化屏 7 `CampaignRuntimeState`（目录、新档案 64 位进度、两级列表、难度回写与 3D 背景路径/雾参数解析），暴露查询与交互方法给 `menuflow` 与集成测试。

## 验收输入与预期（新套件 `crates/war3/tests/menu_campaign_scroll_e0322.rs`）

- **T1（真实 MPQ `War3Skins.txt` + `CampaignStrings.txt` / `CampaignStrings_exp.txt` 装载与紧凑下标）**：读取 `testdata/WarcraftIIIFrozenThrone` 生效 MPQ 链，断言 `CampaignFile_V0/V1`、TFT 9 项含空串紧凑索引 `0..3 = [NightElf, Human, Undead, Orc]`、`FUN_6f2b0070` 忽略大小写反查、TFT 4 战役 3D 背景模型路径与雾参数、及 `[Orc] Mission1` `,1` 和 `[Undead] Mission13` `.mdl` 识别。
- **T2（64 位解锁位掩码、新档案初值、`FUN_6f2eac70`/`FUN_6f2eb500` 两级列表与 `FUN_6f2c09e0` 难度回写）**：验证 `DefaultOpen` 初值 `0xC8000000_00000001` / `0x08000000_00000000`、位 0..58/59/60/61/62/63 读写与越界 64→0、任务列表自动解锁 `Orc Mission1` 与 `.mdl → type 4`、`DifficultySelect {0,1,2,99} → {1,2,3,1}` 回写 `"Difficulty"` 与 `TutorialCleared`。
- **T3（`.w3f` 二进制解析器 v0/v1/v2 拒与 `CampaignInfoPane` 字段联动）**：喂入与 Unicorn 探针同构的 v1/v0/v2 二进制样本，逐字段校验 header/4 串/flags/雾参数/按钮数组/地图数组、`flags&1` 触发 `"VARIABLE"` 与 `DifficultyPanel` 显示+`DifficultySelect=1`、`AuthIcon` Blizzard vs Authenticated、`flags&4` 小地图分支。
- **T4（`CListBoxWar3` 反向滚动条、滚轮步进、选中行对齐与末项置底）**：对标 Unicorn Q4-E2..E5 逐值验收（`total=25, vis=15 → max=10`；顶=10→first=0、滚轮下 3 次→cur=7/first=3、上 1 次→cur=8/first=2、顶部上滚钳制、禁用返 0、选中行越界上/下对齐、末项置底 cur=0/first=10）。
- **T5（`menuflow` 端到端集成：屏 7 战役/任务切换＋背景模型路径、屏 5/6/13/14 滚轮滚动与行命中偏移、屏 6 `.w3f` 信息面板）**：在真实 MPQ 语料构建的 `MenuFlow` 中验证屏 7 装配与背景路径查询、屏 5 多地图列表滚轮下滚后渲染行窗口与点击命中行索引偏移一致、屏 6 注入 `.w3f` 字节更新 `CampaignInfoDisplay` 与 `DifficultyPanel` 可见位。

## 验证结果（实测全绿）

- `cargo test -p war3 --test menu_campaign_scroll_e0322`：**5/5 PASS**（T1–T5 全过）
- 新增 lib 单测：`scroll_matches_unicorn_q4_e2_to_e5` + `parse_w3f_v1_v0_and_reject_v2` + `menuflow_assemble_wires_campaign_rt_and_feed_wheel`：**3/3 PASS**
- 同域菜单＋索引回归 12 套件（`evidence_index_format` 5/5、`game_client_menu` 11/11、`glue_cases_skirmish_e0229` 16/16、`menu_all_screens_seq_e0306` 5/5、`menu_de_consume_e0277` 6/6、`menu_maplist_e0316` 5/5、`menu_maplist_ui_e0317` 5/5、`menu_nav_e0270_e0271` 9/9、`menu_options_widgets_e0315` 6/6、`menu_skirmish_deep_e0321` 4/4、`menu_sp_pages_e0320` 4/4、`menu_timer_wallclock_e0270` 5/5）：**81/81 PASS**
- `cargo test -p war3 --features fontraster --test game_client_menu`：**13/13 PASS**
- `cargo check --workspace --lib --bins`、`cargo check --workspace --lib --bins --features war3/fontraster`、`cargo check --workspace --all-targets`：均 **EXIT=0**（M21 新增模块 0 warning）
- `./war3rs.ps1 build`：**EXIT=0**（release 37.14s）

