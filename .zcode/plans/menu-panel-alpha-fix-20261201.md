# 菜单写码窗 M10 任务记录：面板族帧 alpha 修复（E-0307 事实⑦ 消费刀）

- 开工日期：2026-12-01
- 窗口身份：M10 窗（纯消费写码，零 REA job，零 War3.exe 启动／attach，零视觉判读）
- 开工基点：`HEAD == origin/main == dfc5bccd1894fe0f71abc8085d7816072dd5ae12`（工作树干净，`window_stage.py sentinel --fix` clean）
- 目标二进制哈希核验（`testdata/WarcraftIIIFrozenThrone/`）：
  - `War3.exe` sha256：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（相符）
  - `Game.dll` sha256：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（相符）
- 验证基准：`crates/` 无他窗在途改动，本窗独占写码→主目录直跑全量门 `./war3rs.ps1 test` 与 `./war3rs.ps1 build`（基线：台账第 77 节 319 块 3221 passed / 0 failed / 0 ignored）。

## 目标

消费 `docs/evidence/e0307.md` 事实⑦「修复契约候选」1–4：修复 `Model3dRenderer` 构造期帧 alpha 硬编码 `SEQS[0]`（Death）死锁缓冲、逐帧脏门同序列取样恒假、`set_active_sequence` 未触发全量 alpha 重写三处缺陷（并核对对齐 `menuflow/window.rs::Model3dState::new`/`switch_sequence` 切换当帧写回），使按钮列面板族（G[02]–G[06]/G[08]）及全菜单 3D 层按屏序列件正常显形；落码后出新预览包并按 M9/E-0307 配方回拍，机械测定实测压暗台（≈45 还是 ≈89）以闭 E-0307 未决①，顺手量 G[05]/G[06] 像素域供未决②记录。

## 证据 ID 与资源/REA 依赖

- 主消费证据：`E-0307`（`docs/evidence/e0307.md` 事实①–⑦、未决①–④；摘要 `evidence/summaries/e0307-panel-alpha.txt`、`e0307-panel-pixels.txt`、`e0307-panel-geom.txt`）
- 关联证据：
  - `E-0306`（`docs/evidence/e0306.md` M9 消费注记：`set_active_sequence` 与 `Model3dState::switch_sequence`、屏 2 `MainMenu Birth→Stand` 接续、角层正交域 UI 0.8×0.6）
  - `E-0303`（`docs/evidence/e0303.md` 契约 7/8：`frame_alpha = layer_byte * geoa_byte / (255 * 255)` 与 KMTA `layer_bytes` 更新语义）
  - `E-0234`（`docs/evidence/e0234.md` 事实 n1：混合档 `alpha_ref` 表 `{255, 192, 4, 4, 4, 4}`，档 2 为 `4/255 ≈ 0.015686`）
- 资源依赖：本机 `testdata/WarcraftIIIFrozenThrone/`（`War3Patch.mpq`、`War3xLocal.mpq`、`War3x.mpq`、`war3.mpq`）；语料测试仅在 MPQ 缺席时 skip-with-reason。
- REA 依赖：零新 REA job（纯消费已登记证据；不触碰共享 REA 桥）。

## 证据契约（先于写行为码落笔）

- **C1（逐部件已上传帧 alpha 缓存与首帧一致）**：`Model3dRenderer` 新增逐部件 `uploaded_alpha: Vec<f32>`（与 `layer_bytes` 同生命周期：菜单构造存各部件当前写入 `part_colors[i]` 偏移 12 字节处的 `f32` 值，非菜单构造为空）及 `alpha_dirty: bool`（菜单构造初值 `true`、非菜单 `false`），并暴露只读审计访问器 `part_frame_alphas(&self) -> &[f32]`。构造期维持 `SEQS[0]` 初始写入（兼容直接 `render()` 的既有测试，不改背景模型默认 `SEQS[0]` 语义），首帧 `animate` 因 `alpha_dirty == true` 强制全量与当前活动序列/帧同步，不再把 `SEQS[0]` 死锁在缓冲里。
- **C2（脏门比较对象＝已上传值）**：`Model3dRenderer::animate`（经共享私有方法 `sync_part_alphas`）取消同一 `active_sequence` 内比较 `prev != next` 的旧脏门，改为先保留 E-0303 契约 8 KMTA `layer_bytes` 语义（采样 `Some(b)` 才写 `layer_bytes[i]`，`None` 沿留），再算 `alpha = frame_alpha(self.layer_bytes[i], next)`，在 `alpha_dirty || alpha.to_bits() != self.uploaded_alpha[i].to_bits()` 时写 `part_colors[i]` 偏移 12 并回写 `self.uploaded_alpha[i] = alpha`，最后清 `alpha_dirty = false`。
- **C3（`set_active_sequence` 立即触发全量重写＋`switch_sequence` 当帧对齐）**：`set_active_sequence(seq)` 在 `seq` 合法且 `seq != self.active_sequence` 时更新 `self.active_sequence = seq`、置 `self.alpha_dirty = true` 并立即调用 `sync_part_alphas`（按当前 `anim_frame_ms` 经 `wrap_core` 折进新序列求 `eval_t`，与当前 `anim_globals` 一起全量刷新 `part_colors` 与 `uploaded_alpha`），确保不依赖下次时间变动、即使同一 `frame_t` 或不经 `animate` 立即渲染也刷新 `part_colors`。同步核对 `menuflow/window.rs` 的 `Model3dState::new` 与 `switch_sequence`：移除 `if self.renderer.has_skeleton()` 守卫，使有/无骨架模型在构造与切序当帧均立即跑 `render_animated_in_sequence`/`render_animated` 写回最新序列的帧 alpha、翻页与动画钟（与 `Model3dState::render_animated` 口径一致）。
- **C4（严守范围红线）**：不改背景模型默认 `SEQS[0]` 语义；不改片元着色器 `alpha_ref`；不改 BLP 解码器或 UV 翻转（按当前 v 行序实测压暗台并记录读数定谳未决①，不在本窗擅自翻 v）。

## 验收输入与预期（先于写行为码落笔）

- **T1（单测＋语料锁：`crates/war3/tests/menu_panel_alpha_fix_e0307.rs`）**：
  - T1a（合成例，无语料依赖）：双序列模型（SEQS[0] GEOA=0，SEQS[1] GEOA=1）＋KMTA 轨部件；断言构造后 `part_frame_alphas` 为 `0.0`，`set_active_sequence(1)`（`frame_t` 不变且未调 `animate`）后立刻刷新为 `1.0`，同 `frame_t=0` 首帧 `render_animated_in_sequence(0, &[])` 后仍为 `1.0` 且 WARP 渲染非清屏像素，切回 `set_active_sequence(0)` 后立刻回落 `0.0` 且 WARP 渲染归清屏色；验证 KMTA 轨在同序列及跨序列下沿用 E-0303 契约 8 语义。
  - T1b（语料 `TopRightPanel-Expansion.mdx` 状态锁）：构造后 G[02..=06]/G[08] 上传帧 alpha 为 `0.0`、G[00]/G[01]/G[09..=13]/G[20..=23] 为 `1.0`；`set_active_sequence(5)`（`frame_t` 不变）后 G[02..=06]/G[08] 立刻变为 `1.0`；同 `frame_t=0` 与 `frame_t=1000` 推进后均保持 `1.0`；切回 `set_active_sequence(0)` 后立刻回落 `0.0`。
- **T2（离屏 WARP 逐件渲染回归锁：`crates/war3/tests/menu_panel_alpha_fix_e0307.rs`）**：
  - 参考 E-0307 事实⑤配方：真实语料 `TopRightPanel-Expansion.mdx`＋真实 7 张 BLP 纹理（`decode_blp_bytes`＋`rgba8_payload`）＋真实 `Skeleton`＋`resolve_vertex_nodes`＋`ndc_z_unit_range(&ortho_e0233(0.0, 0.8, 0.0, 0.6, 500.0, -500.0))`＋`set_active_sequence(5)`＋`render_animated_in_sequence(1000, &[])`＋清屏 `(0,0,255,255)`，800×600 逐件回读：
  - 预期：`spec=999` 0 px；`part#2, 3, 4, 5, 6, 8` 全部 `nonclear > 0`（修前全为 0）；`part#7`（Stand 不可见负对照）仍为 0；既有可见件 `part#0, 1, 9, 10, 11, 12, 13` 仍全部 `nonclear > 0`（对账 E-0307 事实⑤读数 7200/7800/2990/1728/1791/3690/4446）。
- **T3（现场回拍与出包，照 M9 / E-0307 事实③配方）**：
  - `CARGO_NET_OFFLINE=true` 跑 `package-milestone` 双跑（run2 REPRO match）；
  - 新包跑 `menu_preview` ＋ `WAR3_EXP_PART_TR`（基线／`=!2`／`=2`／`=2,3,4,5,6,8`／`=999`／`=5`／`=6`）＋`.local/menu-corner-seq-20261201/drive_m9.py` 取 800×600 稳态帧（t≈13 s）；
  - 预期：面板域 `x[557,800] y[98,423]` 基线 vs `=!2` 差分 ≥80 灰阶（修前 max=5）；实测压暗台对照 E-0307 事实②预测值（≈45 不翻转 vs ≈89 翻转）定谳未决①；记录 `=5`/`=6` 像素包围盒供未决②对账。

## 实现范围

- `crates/war3/src/render/model3d.rs`（注意 CRLF 行尾：单文件 `rustfmt --edition 2021` 后按字节恢复 CRLF）
- `crates/war3/src/menuflow/window.rs`（`Model3dState::new` / `switch_sequence` 去除 `has_skeleton` 守卫以对齐当帧写回）
- 新增 `crates/war3/tests/menu_panel_alpha_fix_e0307.rs`
- 账目回写：`docs/evidence/e0307.md`、`docs/EVIDENCE.md`（仅 E-0307 行）、`.zcode/plans/menu-parity-ledger.md`（第 78 轮）、`docs/TRACKS.md`（台账末节索引菜单行＋TR-RENDER 前沿①）
- 红线不碰：`render/terrain_*`、`world_runtime/`、`world_entry.rs`、`blp/`、`glue/`。

## 未决项（收尾实测回填）

- E-0307 未决①：**已闭（定谳＝非翻转 v 档，≈45）**——暴露 G[02] 域（`only2 vs 999 >8` 且 `luma(none)>=40`，n=33,629 px）衰减比 `only2/none` 为 `p10=0.2641 / median=0.2659 / p90=0.2791` ⇒ 实效 alpha `0.7341`（与事实②不翻转 v 恒定 alpha `187/255 = 0.7333` 逐位吻合，否决翻转 v 的 mean 0.4767 档）；背景 luma ∈ `[150,190]`（n=22,677 px）实测 `171.98 → 47.12`（`base=38.26`），折合背景 170 处 **`46.58`**（对照预测：45.3 不翻转 vs 89.0 翻转）。
- E-0307 未决②：**像素抽查完成**——现场（`x>=500, y<150`，`thr>8`）`G[05]` 贡献 `7,815 px` `bbox=x[564,728] y[0,103]`、`G[06]` 贡献 `1,975 px` `bbox=x[590,705] y[0,74]`，与 WARP 离屏（7,952 / 1,993 px，同包围盒）逐像素对齐，落在面板上方顶挂链域；`e0307-panel-geom.txt` 的 `tail-x` 穿越系该测试调用不含 `T(−P)` 枢轴补偿的旧 `Skeleton::evaluate`＋`skin_vertex` 所致。
- E-0307 未决③：G[09]/G[10] `e0307-panel-geom.txt` tail 域与像素面矛盾——沿留（同上归因候选，未动既有 `menu_panel_geom_e0307.rs`）。
- E-0307 未决④：**已闭**——本窗已按事实⑦ 1–4 落码并通过单测／WARP／现场三面验收。

## 验证结果

- 工具链：rustc `1.100.0 (0ef1bc386 2026-11-09)`（真身目录 `D:\c-migrated\rustup\toolchains\stable-x86_64-pc-windows-msvc\bin` 前置 PATH）；首次 `cargo test --workspace --test menu_panel_alpha_fix_e0307` 编译依赖 96 块（日志 `.local/menu-panel-alpha-fix-20261201/red.log`）。
- 先红后绿：`menu_panel_alpha_fix_e0307` 改码前 `RED2_EXIT=101`（仅缺 `part_frame_alphas`，`.local/menu-panel-alpha-fix-20261201/red2.log`）→ 改码后 `GREEN_EXIT=0` **3/3**（`.local/menu-panel-alpha-fix-20261201/green.log`，1.03s）：
  - WARP 离屏 800×600：`spec=999` 0 px；`part#2` 78,975 px `x[557,799] y[98,422]`、`part#3` 6,000 px `x[542,561] y[108,407]`、`part#4` 10,383 px `x[542,799] y[85,432]`、`part#5` 7,952 px `x[564,728] y[0,103]`、`part#6` 1,993 px `x[590,705] y[0,74]`、`part#8` 546 px `x[552,614] y[396,427]`；负对照 `part#7` 0 px；既有可见件 `part#0/#1/#9–13` 7200/7800/2990/1728/1791/3690/4446 px。
- 定向回归（15 套件＝新套件＋E-0307 双语料锁＋菜单同域 12 套件）：**EXIT=0，15 块 98 passed / 0 failed / 0 ignored**（`.local/menu-panel-alpha-fix-20261201/focused.log`）；`cargo check --workspace --all-targets` **EXIT=0**（触及三文件零警告，`.local/menu-panel-alpha-fix-20261201/check.log`）；单文件 `rustfmt --edition 2021` 已跑并按字节恢复 `model3d.rs` CRLF（`cr=2432 lf=2432`）。
- 索引格式锁：`cargo test --workspace --test evidence_index_format` **EXIT=0，5/5**（`.local/menu-panel-alpha-fix-20261201/indexfmt.log`）。
- 主目录全量门（`crates/` 仅本窗 3 文件改动，独占写码）：
  - 预热 `cargo test --workspace --no-run` **EXIT=0**（1 轮无 LNK1104，`.local/menu-panel-alpha-fix-20261201/preheat.log`）；
  - `./war3rs.ps1 test` **EXIT=0，320 块 3224 passed / 0 failed / 0 ignored**（`.local/menu-panel-alpha-fix-20261201/war3rs-test.log`；等价 `cargo test --workspace` 同数 `.local/menu-panel-alpha-fix-20261201/gate-cargo.log`；相对基线 319 块 3221 恰 +1 块 +3 测；默认特性 `render`，不涉字体/出字面，无 skip）；
  - `./war3rs.ps1 build` **EXIT=0**（release 28.03s，`.local/menu-panel-alpha-fix-20261201/war3rs-build.log`）。
- 提交前出包与现场回拍（`CARGO_NET_OFFLINE=true`）：
  - `package-milestone` run1 EXIT=1（对盘面旧包失配，预期）→ run2 EXIT=0 `REPRO match`（工作包 `99ade40ae426bbb4103d1ce3282aeaf5d28600e51a68a836e24d05d08911cc96`）；
  - `.local/menu-corner-seq-20261201/drive_m9.py` 离屏 7 跑（`.local/menu-panel-alpha-fix-20261201/probe/{base,no2,only2,fam,none,only5,only6}.t13_00.bgr`，800×600，t=13.0 s 稳态）：
    - 面板域 `x[557,800) y[98,423)`：`base vs !2` **mean=39.76 / max=150 / 越阈 32,028/78,975 (40.6%)**；`only2 vs 999` **mean=53.28 / max=150 / 越阈 34,540/78,975 (43.7%)**；`fam vs 999` 整帧 **50,768 px (10.58%) `x[542,799] y[0,432]`**；`base t13.0 vs t13.5` max=2 / 越阈 0；
    - 四条按钮间隙（`gaps_m9.py`）：luma `92.8/93.6/98.1/111.0 → 29.3/31.0/32.9/28.4`（极差 4.5、chroma 9.5/3.4/3.4/3.8）；
    - 全帧均 RGB `(111.0,115.1,136.7)`（bright 50.1%）→ `(100.9,104.8,125.1)`（bright 206,767＝43.1%）；
    - 未决①定谳＝非翻转 v 档（实效 alpha 0.7341 vs 预测 0.7333，折合 bg170 实测 46.58 vs 预测 45.3／89.0）；未决② G[05] `x[564,728] y[0,103]` / G[06] `x[590,705] y[0,74]`。
- 提交与终包回填：
  - 主提交：`2a8120cd0d9dea11a557651de5f5698cb8f76b7d`（8 文件 +835/-59；共享文档自 HEAD 增量构造，零卷入他窗 B8 `81e2e6dd`／W12 `35e43243`）；推送 `35e43243..2a8120cd`；
  - 提交后终包（`CARGO_NET_OFFLINE=true`，`war3rs.ps1 package-milestone` 两跑）：run1 EXIT=0 → run2 EXIT=0 `REPRO previous=99ade40ae426bbb4103d1ce3282aeaf5d28600e51a68a836e24d05d08911cc96 current=99ade40ae426bbb4103d1ce3282aeaf5d28600e51a68a836e24d05d08911cc96 result=match`；
  - 终包路径：`dist/menu-preview/menu_preview.exe`（sha256 `99ade40ae426bbb4103d1ce3282aeaf5d28600e51a68a836e24d05d08911cc96`，与提交前工作包逐字节相同，全部 7 跑现场读数直接有效）；`dist/menu-preview/manifest.txt` `source-commit=2a8120cd0d9dea11a557651de5f5698cb8f76b7d`。

## 2026-12-29 WARP 回归复核

- 目标为修复 E-0307 顶右面板回归中沿用的部件像素断言。语料与采样契约见 E-0307、E-0303 和菜单像素台账第 103 轮（`.zcode/plans/menu-parity-ledger-archive.md`）。复用套件的真 MDX/BLP/Skeleton 与 WARP 离屏渲染入口。
- part#9–11 允许台账中已记录的单像素差。part#13 以模型自带的双轴 Clamp 渲染，测得 4,331 像素，边界 `x[693,798] y[519,599]`；同一适配器强制双轴 Repeat 后为 4,446 像素、顶边 y=518。断言锁定 UV 回绕增加的 115 像素与顶边位置。
- `cargo test -p war3 --test menu_panel_alpha_fix_e0307 --test menu_texs_wrap_e0303 -- --nocapture` 实际执行 WARP，两套件分别 3/3、1/1；同两目标的 `cargo check` 和单文件 rustfmt 检查通过。全量未跑（多窗口令）。
- 生产渲染代码未改。原版可见帧待按 `evidence/harness/reference/capture-procedure.md` 在其他机器采集，届时执行像素对拍。

