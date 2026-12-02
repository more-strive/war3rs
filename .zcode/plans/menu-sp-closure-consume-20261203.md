# M22-W 纯消费写码窗任务记录：单人菜单收官五项尾项闭合（E-0329 C1–C5）

- **日期**：2026-12-03
- **开工基点**：`ed025d1b`（`origin/main` 已含 S7-EV `43403eba` E-0329）
- **目标**：纯消费 E-0329 契约 C1–C5，闭合单人菜单最后五项尾项：
  1. **C1**：`Campaigns.w3p` 纯文本 INI（`CProfile`）读写与 64 位有符号十进制 `%I64d` 往返；
  2. **C2**：`CustomCampaign` 选 `.w3n` 点 OK 进入屏 7 自定义战役任务列表与 Cancel 分叉路由（`(DAT_6fbe5388[0] != 0) * 2 + 4`）；
  3. **C3**：`LoadSaved` (`.w3z`) 与 `ViewReplay` (`.w3g`) 元数据直读填入 `MapInfoPane` 与 `NumPlayersValue`；
  4. **C4**：`war3map.mmp` 二进制解析与 `16×16` BGRA 图标光栅叠加（着染＋严格 `f32` Alpha 混合）；
  5. **C5**：`CPlayerSlot` 5 组控件使能权限矩阵 `FUN_6f282960`（含外层 `[CPlayerSlot+0x190]` 门）。
- **纪律核**：零 REA job、零 War3.exe 启动/attach、零视觉推断；仅触碰菜单/胶合/单人小地图与菜单测试、证据消费注记及本窗任务记录，严禁触碰对局线与世界渲染在途文件（及他窗在途 `docs/evidence/e0213.md`）。
- **消费证据 ID**：`E-0329`（主契约 C1–C5）、`E-0322`（Campaign / `.w3f` / 反向滚动条）、`E-0321`（Skirmish 9B 槽记录带与小地图预览）、`E-0320`（单人四子页共享列表）、`E-0214`/`E-0219`（`.w3g` 容器）、`E-0092`/`E-0160`（`.w3z` / Profile 路径）。
- **资源 / REA 依赖**：
  - 静态摘要 `evidence/summaries/e0329-menu-sp-closure-static.txt`（sha256 `dffd5ac926f739399946fd17272ceac5efcac15cb91aca32e80755e39f87a107`）；
  - 真字节摘要 `evidence/summaries/e0329-menu-sp-closure-emu.txt`（sha256 `24e4502dd8bff6bc87d86f88724fd3b08403862427a9e182497d16c15d5639df`）；
  - 探针 `evidence/parsers/probe_e0329_menu_sp_closure_{static,emu}.py`；
  - `testdata/WarcraftIIIFrozenThrone/`（`War3.exe` `487622df…5e0f2`、`Game.dll` `e04d1716…0c3a`）。

## 证据契约（写码前锁死）

- **C1（`Campaigns.w3p` 纯文本 INI 读写）**：
  - 路径 `Save\Profile%d\Campaigns.w3p`（`FUN_6f20db00` 探测 `1..=99999` 首个空位），与 `Campaigns.w3v`（任务间游戏缓存）独立；
  - 纯文本 `CProfile` 格式：`[%s]\n`、`%s=`，值含逗号 `','` 自动用双引号 `"` 包裹，节尾补 `\n`，无加密无压缩；
  - 磁盘空间不足返回 `"PROFILE_NEEDDISKSPACE"`；
  - 64 位解锁掩码以有符号十进制 `%I64d` 写出、`_atoi64` 读回：
    - `0xC8000000_00000001 → "-4035225266123964415"`
    - `0x08000000_00000000 → "576460752303423488"`
    - `0x00000000_00000000 → "0"`
    - `0xFFFFFFFF_FFFFFFFF → "-1"`
    缺失键返 0。
- **C2（`CustomCampaign` OK 进屏 7 自定义战役任务列表与 Cancel 分叉）**：
  - 屏 6 case 0 空选弹 `"NETERROR_NOCAMPAIGNSELECTED"`；
  - 有效 `.w3n` 选中：读 `.w3f`、按 `"%s_%s"`（`profile_name + "_" + w3n_stem`）查/建 64 位进度、同步 `save_count` 与难度（`DifficultyPanel` 隐/禁默认 1，否则取下标）、写 `DAT_6fbe5388` 与全局哨兵 `[0x6fb69018] = -3 (0xFFFFFFFD)`、切屏 7；
  - 屏 7 自定义战役模式（`FUN_6f2eae90`）：`Name = w3f.name`、`Header = ""`，遍历 `w3f.buttons` 对 `unlocked || (visible & 1) != 0` 插入 `type = 1` 条目 `{chapter, title, map_filename}`，隐藏 `CampaignSelectFrame`、显示 `MissionSelectFrame`；
  - 屏 7 Cancel（case `0x15`）：目标屏 = `(DAT_6fbe5388[0] != 0) * 2 + 4`（自定义战役返屏 6、官方战役返屏 4）。
- **C3（`LoadSaved` `.w3z` 与 `ViewReplay` `.w3g` 元数据直读填入 `MapInfoPane`）**：
  - `ViewReplay`（屏 13 case 2 `FUN_6f2dc0a0`）：无效选中清空 `MapInfoPane` 且 `NumPlayersValue = ""`；有效选中解 `.w3g` 提取地图路径传 `MapInfoPane::SetMapPath` 并将玩家数格式化为 `"%d"` 写入 `NumPlayersValue`；
  - `LoadSaved`（屏 14 case 2 `FUN_6f2dbb90`）：无效选中清空；有效选中解 `.w3z` 提取存档摘要、地图路径（传 `MapInfoPane::SetMapPath`）与 6×u32 版本字段；解析失败标记需刷新列表；
  - `CMapInfoPane::SetMapPath (FUN_6f2e74c0)`：非空路径拷贝上限 `0x104-1`、写脏标 `dirty = true`、在 `now <= prev + 200` 时刷新时间戳 `last_set_ms = now`。
- **C4（`war3map.mmp` 图标坐标叠加到小地图纹理）**：
  - 二进制格式：`u32 version`（忽略）、`i32 count`（`<= 0` 空）、`count × 16B {u32 icon_type, i32 x, i32 y, u32 bgra_color}`；
  - `WorldEditArt` 5 键映射：`MinimapIconGold` / `MinimapIconNeutralBuilding` / `MinimapIconStartLoc` / `MinimapIconCreepCampSmall` / `MinimapIconCreepCampLarge`（`> 4` 跳过）；
  - `bgra_color != 0xFFFFFFFF` 逐通道 `(icon_ch * color_ch) / 255` 着染；
  - `dx0 = clamp(x - 8, 0, w)`、`dy0 = clamp(y - 8, 0, h)`，遍历 `16×16` 对界内像素按严格 `f32` 计算 `a = f32(src.A) / 255.0f32`、`inv_a = 1.0f32 - a`、`dst.B/G/R = (u8)(i32)(f32(src_c) * a + f32(dst_c) * inv_a)`，目标 `dst.A` 不变。
- **C5（`CPlayerSlot` 5 组控件使能权限矩阵 `FUN_6f282960`）**：
  - 外层门 `[CPlayerSlot+0x190] != 0`（为 0 时 Name/Team/Color/Handicap 强制禁用，仅 Race 仍查询）；
  - 前置门 `valid && slot_idx < slot_count`；
  - 5 组布尔公式完全复现跳表 `0x6f282a98`（`allow_edit` 总门控、`is_comp = status==2 && is_computer!=0`、`can_edit = is_local || (is_host && is_comp)`、`slot_fixed_player = is_custom_forces && fixed_flag`、`is_obs = team==0x0C`、`race_sel = ((race>>6)&1)!=0`）。

## 验收矩阵（先于改码锁死）

- **T0（摘要锚）**：验证 `e0329-menu-sp-closure-static.txt` 与 `e0329-menu-sp-closure-emu.txt` SHA-256 与登记值逐字节一致。
- **T1（C1 `Campaigns.w3p` INI）**：验证 4 组 64 位有符号十进制往返、含逗号自动双引号包裹、`Profile%d` 1..=99999 空位扫描、`PROFILE_NEEDDISKSPACE` 磁盘门、与 `CampaignProgress` 整档案往返。
- **T2（C2 `CustomCampaign` OK→屏 7→Cancel）**：验证空选弹 `NETERROR_NOCAMPAIGNSELECTED`；选中 `.w3n` 写 `DAT_6fbe5388` 与 `-3` 哨兵、`%s_%s` 进度键、`unlocked || (visible & 1)` 任务列表构造、切屏 7 显 `MissionSelectFrame` 隐 `CampaignSelectFrame`；Cancel 分叉（自定义战役返屏 6、官方战役返屏 4）。
- **T3（C3 `.w3z` / `.w3g` 直读填 `MapInfoPane`）**：验证屏 13 选中有效 `.w3g` 填地图路径与 `NumPlayersValue="%d"`、无效清空；屏 14 选中有效 `.w3z` 填摘要＋地图路径＋6×u32 版本字段、无效清空；验证 `SetMapPath` 脏标与 200ms 时间戳更新。
- **T4（C4 `war3map.mmp` 12 组真字节像素向量）**：4 组 `tint_bgra_u32` + 8 组 `overlay_mmp_icons_bgra`（32×32 BGRA、完全同款 5 图标生成算式）输出 SHA-256 前 16 hex 逐字节命中 E-0329 Q4 摘要值。
- **T5（C5 `FUN_6f282960` 1,600 组穷举权限矩阵）**：穷举 `5 × 2 × 2 × 5 × 2 × 2 × 2 × 2 = 1,600` 组合＋外层门 `[+0x190]==0`＋越界/invalid 门，逐位与 E-0329 Q5 规则完全一致。

## 未决项（沿留 E-0329）

- ① 真实玩家磁盘 `Save\Profile%d` 目录切换与 `Campaigns.w3v` 游戏缓存任务间 hero 持久化 I/O（待对局存档链联调）；
- ② `FUN_6f2ce650` 自定义战役 3D 背景与雾覆盖参数在渲染层的实景消费验收。

## 实现范围

- `crates/war3/src/glue/campaign_profile.rs`（新模块，C1 `Campaigns.w3p` 纯文本 INI 与 `%I64d` 往返）
- `crates/war3/src/glue/campaign.rs`（C2 自定义战役进度键/任务列表构造/Cancel 分叉 ＋ C1 re-export）
- `crates/war3/src/glue/mmp.rs`（新模块，C4 `war3map.mmp` 解析＋着染＋16×16 `f32` BGRA 叠加）
- `crates/war3/src/glue/slot_perm.rs`（新模块，C5 `CPlayerSlot` 5 组权限矩阵 `FUN_6f282960` 与外层门）
- `crates/war3/src/glue/sp_meta.rs`（新模块，C3 `.w3g`/`.w3z` 元数据直读解析）
- `crates/war3/src/glue/{mod,mapinfo,teamsetup}.rs` 与 `crates/war3/src/glue/screenmgr.rs`、`crates/war3/src/glue/screenmgr/route.rs`（C1–C5 导出、哨兵、Cancel 分叉与 `MapInfoPaneState` 扩展）
- `crates/war3/src/menuflow/{campaign,maplist,runtime}.rs`（C2 屏 6 OK→屏 7 接线、C3 屏 13/14 选中元数据直读）
- `crates/war3/tests/menu_sp_closure_e0329.rs`（新验收套件 T0–T5）

## 验证结果（2026-12-03 实跑全绿；聚焦验证口径，全量 `war3rs.ps1 test` 未跑）

- `menu_sp_closure_e0329`：**6/6 PASS**（T0 摘要 SHA-256 锚 `dffd5ac9…f87a107`/`24e4502d…d5639df`；T1 `Campaigns.w3p` 4 组 `%I64d` 往返＋逗号双引号＋磁盘门＋磁盘读写往返；T2 CustomCampaign 进度键/哨兵/任务列表/Cancel 分叉；T3 `.w3g`/`.w3z` 元数据直读填入 `MapInfoPane` 与 `NumPlayersValue`；T4 `war3map.mmp` 12 组真字节像素向量逐字节一致且 `dst.A` 不变；T5 `FUN_6f282960` 1,600 组穷举权限矩阵逐位一致＋外层门）
- `menuflow::` 全量单测：**45/45 PASS**（含 `menuflow_custom_campaign_ok_enters_screen7_and_cancel_forks` 真实语料端到端）
- `campaign_profile::tests`：**2/2 PASS**；`glue::teamsetup::tests`：**10/10 PASS**
- 同域菜单＋索引回归 14 套件：**92/92 PASS**（`evidence_index_format` 5/5、`game_client_menu` 11/11、`glue_cases_skirmish_e0229` 16/16、`menu_all_screens_seq_e0306` 5/5、`menu_campaign_scroll_e0322` 5/5、`menu_de_consume_e0277` 6/6、`menu_maplist_e0316` 5/5、`menu_maplist_ui_e0317` 5/5、`menu_nav_e0270_e0271` 9/9、`menu_options_widgets_e0315` 6/6、`menu_skirmish_deep_e0321` 4/4、`menu_sp_closure_e0329` 6/6、`menu_sp_pages_e0320` 4/4、`menu_timer_wallclock_e0270` 5/5）
- `--features war3/fontraster --test game_client_menu`：**13/13 PASS**
- `cargo check --workspace --all-targets`：EXIT=0；`cargo check -p war3 --features fontraster --lib --bins`：EXIT=0
- `./war3rs.ps1 build`：EXIT=0（release 39.43s）；日志留存 `.local/menu-sp-closure-20261203/`。
