# DOTA-CMDBAR3-W 任务记录（2026-12-18）

## 目标

用户报障前半「没有根据阵容进行重新渲染」续刀（R528 DOTA-CMDBAR2-W 同会话续·沿留①）：酒馆命令卡 12 格真图标源——R528 兑现了呈现（BTNTemp 兜底 quad），本刀把兜底升级为「Art 真图标优先·缺席兜底」。

## 证据与资源依赖（查库先行）

- R528 沿留①登记面＋B4k 兜底链既档 join（`war3skins.txt [Default] DefaultButton=…BTNTemp.blp`）。
- **本窗真档读数（安装根·War3Patch.mpq 生效链覆盖序）**：
  - `Units\HumanUnitFunc.txt`（War3Patch 13,332B）`[Hblm]` `Art=ReplaceableTextures\CommandButtons\BTNHeroBloodElfPrince.blp`
  - `Units\OrcUnitFunc.txt` `[Oshd]` `Art=…BTNShadowHunter.blp`
  - `Units\UndeadUnitFunc.txt` `[Ulic]` `Art=…BTNLichVersion2.blp`（War3Patch 覆盖档压 war3.mpq 基档 BTNHeroLich＝覆盖序生效实证）
  - `Units\NeutralUnitFunc.txt`（War3Patch 88,531B）`[Ntin]` `Art=…BTNHeroTinker.blp`
  - `Units\StandardUnitFunc.txt`＝war3.mpq/War3Patch 两容器 READ-FAIL（不存在，如实）
- 零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围

1. `world_entry.rs`：`txt_tables` 字段（None=未装载如实）＋`set_txt_tables`/`txt_tables()`＋`sell_icon_art_for_entity`（实体→脚本句柄 unit_id→4CC→合并表 `Art`）＋ctor 初始化（script.rs）。
2. `game_hud/selection.rs`：`command_cell_quads` 签名升级 per-cell 纹理下标矢量（序＝Some 格序；长度失配＝空矢量如实）；产品等价声明沿 R528。
3. `world_build.rs` launch_world Ready 臂：六种族档装载 merge（Custom→Human→Orc→NightElf→Undead→Neutral）＋地图包 `Units\NeutralUnitFunc.txt` 后表覆写 merge→`register_sell_tables`＋`set_txt_tables`（`SELL-TABLE bands=N sections_registered=N`；全缺=absent 如实）。装载序＝显式声明承载，真值序＝沿留④（引擎 txt 装载语义取证窗）。
4. `windowed.rs` 发射块：per-cell Art 路径收集（绑定记录 id→合并表 art；缺席=兜底 BTNTemp）→append-only 挂载→per-cell 下标矢量→quads；`CMDBAR-CELLS quads=N true_icons=T fallback=N-T` 行升级。
5. 测试：`objtxt_table_e0323` 新增 `race_band_hero_art_matches_probe_reading`（四键真档读数钉值＋merge 后表保持）；`dota_tavern_select` 清 `host` 未用警告。

## 未决项／沿留（R531 起）

①自定义 id 真图标＝w3u 域（承 R528②）②命令格点击→购买订单上游接线（承 R528③）③hover tooltip（承 R528④）④txt 装载真值序＝引擎 txt 装载语义取证窗（承 R528⑤；本刀显式声明承载）⑤其余标准 id（Hmbr/Hjai/Hmkg/Emoo/Emns/Orkn）Art 值未逐一钉值——装载全域·查取同路径真档值·按需取证钉值窗⑥R529 及更早沿留原样。

## 验证结果（实际输出）

- `objtxt_table_e0323` **5/5**（新四键钉值测试含）·`dota_tavern_select_e0328` **5/5**·`world_pick_projection_e0335` **3/3**。
- `cargo check -p war3 --bins` 绿；lib test-profile 24 红全在 `cmdbar_emit_core.rs`＝R521 自有 HEAD 既有红（定界零代修）。全量未跑（多窗口令）。
- rustfmt 触及 7 件 per-file `--check` 全 CLEAN（`cargo fmt -p` 本机 spawn os error 206 环境坑，per-file 等价核）。

## 账目与对账

- 开工基点 58df308f（RENDER-SIFLD-EV R192）＝班中 fetch 零前移（origin/main==HEAD 核符）＝台账真身末节现读 R529＝本窗取 **R530** 零撞号。
- **他窗在途混入件处置**＝world_build.rs 带界注记 hunk（「已证＝带外 E-0279 消费注记二十①·audio 台账轮 83」·`git log -S --all` 全历史零命中＝纯工作树在途件）→ 本刀 blob 自 HEAD 真身构造剥除（BLOBFILE 通道），工作树保留其编辑零触碰零卷入。
- 共享档（台账/tr-battle）blob 自 HEAD 真身构造·显式 --base·提交前重 fetch；EVIDENCE.md/TRACKS.md 索引 token 零触碰；工作件留 `.local/dota-cmdbar3-w/` 不入仓。
