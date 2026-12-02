# M16 菜单纯消费写码窗任务记录：Skirmish 地图列表全链落地（E-0316 C1–C5，2026-12-02）

- **目标**：纯消费 E-0316 契约 C1–C5，完成第二站核心面——Skirmish 屏地图列表（目录下行、FS 枚举、四档过滤、点选回选、信息面板联动、Play→Loading）。
- **消费证据 ID**：**E-0316**（`docs/evidence/e0316.md` 契约 C1–C5；探针 44/44 PASS 双跑同哈希）；联用 E-0229（Play→装载链）/E-0277（滚动泵）/E-0289（偏好读写）。零新 REA job、零启动 War3.exe。
- **开工基线**：`HEAD = 0f051499`（E-0316 取证提交），`sentinel` clean。

## 证据契约与验收输入／预期（先于行为码落笔）

- **T1（C1/C2 装载链）**：临时目录合成树 `Maps/FrozenThrone/(4)LostTemple.w3x`＋杂文件，`load_dir("Maps\\FrozenThrone\\(4)LostTemple.w3x")` 后——目录链含 `Maps`/`FrozenThrone` 两个 type=5 条目；文件链含 `(4)LostTemple.w3x`（type 缺省 0）不含杂文件（mode0 过滤）。
- **T2（C3 四档过滤）**：mode1 仅 `.w3z`（版本门 6059 形→M16 最小门=扩展名＋存在）、mode2 仅 `.w3g`、mode3 仅 `.w3n`；目录 `.` 前缀跳过；mode>3 早退；mode0 走地图档校验门（M16 最小门=`.w3m/.w3x` 扩展名，`FUN_6f702cd0` 本体沿留）。
- **T3（C4 回选＋偏好回写）**：按全路径回选命中→选中项路径返回；`pref_id < 0x4f` 时写回偏好（memory store 记账）；无选中返 None。
- **T4（C4 滚动三支）**：`max=100, visible=10`——line=2 → SetValue(98)；line=15 → SetValue(94)；line=5 → 零调用；两支均清脏标。
- **T5（C5 menuflow 装配）**：Skirmish 屏（屏 5）构建后浏览器就绪（`MAPLIST-READY` 行）；目录/文件条目数结构化行；点选条目（headless 直调）→ 选中变化 + MapInfoPane 文本更新位。

## 实现范围

1. `crates/war3/src/glue/maplist.rs`（＋`glue/mod.rs`）：`SkirmishMapBrowser`（条目 {type,name,alt,size}、目录/文件双链、`load_dir`/`enumerate_fs`/`filter_accept`/`select_by_path`/`selected_path`/`write_back_pref`/`scroll_align`）。
2. `crates/war3/src/menuflow/skirmish_maplist.rs`＋`menuflow/{mod,assemble}.rs`：Skirmish 屏装配浏览器（`MAPLIST-READY`/`MAPLIST-ENTRIES` 结构化行）＋点选联动。
3. `crates/war3/tests/menu_maplist_e0315.rs`→新套件 `menu_maplist_e0316`：T1–T5（合成目录树真 FS 枚举）。

## 验证计划

- 新套件 `menu_maplist_e0316`；同域回归：`menu_options_widgets_e0315`、`menu_nav_e0270_e0271`、`glue_cases_skirmish_e0229`、`evidence_index_format`
- `cargo check --workspace --all-targets`、`./war3rs.ps1 build`

## 验证实测结果（2026-12-02）

- 新验收套件 `menu_maplist_e0316`：**5 passed / 0 failed / 0 ignored**
- 同域回归（`menu_options_widgets_e0315`/`menu_nav_e0270_e0271`/`glue_cases_skirmish_e0229`/`game_client_menu`/`menu_all_screens_seq_e0306`/`menu_timer_wallclock_e0270`/`evidence_index_format`）：**57 passed / 0 failed**
- `cargo check --workspace --all-targets`：EXIT=0
- `./war3rs.ps1 build`：**EXIT=0**（release 30.80s）
- 落码范围：`glue/maplist.rs`（新模块）＋`glue/mod.rs` 挂载；验收 T1–T5 全过（C5 menuflow UI 呈现接线随 Skirmish 视觉刀沿留——状态机与验收就绪）

## M17 增补（同日第二刀：C5 接线）

- 落码：`menuflow/maplist.rs`（新）＋`MenuRuntime.map_list`＋assemble 构造＋refresh 懒装载收口点＋Play 链行承载。
- 验证：`menuflow::tests::skirmish_maplist_pref_load_and_play_carries_map` 绿（29/29 全模块）；同域 `menu_maplist_e0316` 5/5、`evidence_index_format` 5/5；check EXIT=0；build EXIT=0（release 52.84s）。
- 坑实录：SP→Skirmish 走 case0x1a 回投经 set_screen 直切（switch_with_audio 钩子不命中）→懒装载迁 refresh() 单一收口点；rustfmt mod 根递归重排 menuflow 树＋LF 翻转→按行尾守卫配方恢复 CRLF，diff 收敛到功能改动。
- 沿留：MapListBox 行渲染/点击行映射（行帧动态创建面）、`FUN_6f702cd0` 本体、MPQ 内地图枚举（真机归 TR-HARNESS）。
