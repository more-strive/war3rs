# M12 任务记录：全非联机屏角层序列编排＋`seqreq` 完整核＋屏 7 `DecorateFileNames` 皮肤键消费（2026-12-01）

## 目标

纯消费写码窗（菜单与胶合线），严格消费 `docs/evidence/e0306.md` 增补二「全非联机屏角层序列编排消费契约（定稿）」1–3：
1. 升级 `crates/war3/src/glue/seqreq.rs`：`sequence_id_set` 首遇词表外词止环保留已解前缀并按无符号 32 位升序排序（勘正 F1）；匹配核实现 `FUN_6f1828e0`/`FUN_6f182ce0`/`FUN_6f1818b0`（有序优先位图 `(mask,-extra)` 最大化＋主词 `req[0]` 必中门＋`exact=flag&4`＋同非高位词表过滤）；权重换算 `1.0f / (float)pow(2.0, rarity)`、全局 RNG（CRT 种子 `0x53705269` `"SpRi"`，初态 `[0x53705269, 0x387c2070]`，查表 `0x6f964e48`）与 `FUN_6f1a2f40`（`r∈[0,sum)` 严格 `weight>r`、全 0 落尾）＋`flag&0x30` 极端权重过滤与 `flag&8` 单候选截断，彻底消除 `SeqMatch::Ambiguous` 占位；`SequenceQueue` 实现非循环 `depth<=1` 播完置 `0x1000000` 滞留标不弹空、`flag&3` 入队见标自动弹旧切新、循环队头下 `flag=1` 拒入/`flag&2` 放行、返回首候选时长。
2. 扩展 `crates/war3/src/menuflow/cornerseq.rs`（＋子模块）＋`crates/war3/src/glue/screenmgr.rs`＋`crates/war3/src/menuflow/window.rs`：按事实㉒ 校准层号 `0=Background / 1=TopLeft / 2=TopRight / 4=TL+TR`（显隐体层 4＝全三层 `0..2`）；按事实㉓ 状态机表接通全部 8 个非联机核心屏（`MainMenu(2)`、`Options(3)`、`SinglePlayer(4)`、`Skirmish(5)`、`CustomCampaign(6)`、`Campaign(7)`、`ViewReplay(13)`、`LoadSaved(14)`）的入场、子面板切换与退场（含离开屏 2 层 2 `{6,1}`、Campaign 收放角层与三层显隐）；落实 `CGlueMgr` 接续门（`cont == current_screen_obj ∧ screen_id == current_screen_id ∧ != 0x11` → 播完投 `case == tag`，`SetScreen`/清屏立即复位防过期触发）。
3. 消费事实㉔ `DecorateFileNames` 皮肤键解析（`crates/war3/src/render/frameui.rs`＋`crates/war3/src/menuflow/{assemble,runtime}.rs`）：当 `DecorateFileNames` 置位且皮肤表在场时，先经 `war3skins.txt` 解析 `BackdropBackground`/`BackdropEdgeFile`，消除屏 7 `CampaignMenu` `CampaignDifficultyBackdrop` 的 `EscMenuEditBoxBackground`/`EscMenuEditBoxBorder` `TEXTURE-LOADING-MISS`。

## 证据 ID 与资源/REA 依赖

- **主证据**：`E-0306` 增补二（事实⑲–㉕、勘误汇总 1–4、定稿消费契约 1–3），`docs/evidence/e0306.md`；
- **机械验收向量来源**：`evidence/summaries/e0306c-screens-seq-emu.txt`（74/74 PASS，sha256 `24f6a790c965f9f5854740c27f4b4fa343d76629a2a8c8dd5a8f904472f29d69`）与探针 `evidence/parsers/probe_e0306c_screens_seq_emu.py` / `probe_e0306c_sections.py`；
- **关联证据**：`E-0223`、`E-0233`、`E-0246`、`E-0302`、`E-0306` 原文与增补节；
- **目标二进制核对**（开工三核对）：
  - `HEAD == origin/main == 998d0f819becbae79b2b8ec61ebbbd3c9c76b535`，工作树干净（独占写码窗）；
  - `Game.dll` sha256：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（基准吻合）；
  - RNG 查表 `Game.dll@0x6f964e48`（256 B，sha256 `ab809fa11d38d2f59a23157edec2c1cea21e74e2ae53b2f1fc0b76c9aaba129f`）机械直提，不手抄；
- **零 REA job、零 War3.exe 启动／attach**（`menu_preview` 自产程序可运行做稳态复核）。

## 证据契约（写行为码前定稿）

- **C1（分词与排序，事实⑲ B1）**：`sequence_id_set` 按 `b" \t\r\n\",;"` 分词、大小写不敏感查 `GLUE_WORD_TABLE`，首遇词表外词即止环并保留已解前缀（前缀空返 `None`），对已解前缀按无符号 32 位升序排序（`FUN_6f1a1f70`）。
- **C2（匹配核，事实⑲ B1–B3）**：`score_sequence` 对 `req_ids[j]` 置位 `mask |= 1 << (n-1-j)`，未命中且 `bit31==0` 计 `extra`；`match_candidates` 按 `(mask, -extra)` 字典序最大化收集候选→主词必中门 `best_mask & (1<<(n-1)) != 0`→精确门 `exact => best_mask == (1<<n)-1 && best_extra == 0`→以 `out[0]` 为基准调 `same_nonhi_words`（`FUN_6f1818b0`）swap-remove 剔除异词候选。
- **C3（权重、RNG 与选序，事实⑳ C1–C5）**：`rarity_to_weight(r) = 1.0f / (2.0_f64.powf(r as f64) as f32)`；`SpriteRng` 以种子 `0x53705269` 初始化 `[0x53705269, 0x387c2070]`，查表 `0x6f964e48`（256 B），`FUN_6f1b8600` 取低 23 位拼 `[1,2)` 减 `1.0f` 乘 `sum` 得 `r`；`FUN_6f1a2f40` 顺序遍历候选首遇 `weight > r` 返回，全 0 落尾；`flag & 0x30` 经 `FUN_6f1a2300`（`0x10` 取 max、`0x20` 取 min，初值 `1.0f`）；`flag & 8` 截断为首候选；移除 `SeqMatch::Ambiguous` 与 `SubmitOutcome::Ambiguous`。
- **C4（队列终态与循环对照，事实㉑ D1–D3）**：非循环队头播完且 `depth > 1` 弹旧置待初始化；`depth <= 1` 不弹空，队头 flags 置位 `0x1000000` 滞留标保持当前序列；下次 `flag & 3 != 0` 入队见旧队头 `0x1000000` 自动弹旧接管；循环队头播完置待初始化重抽，旧队尾循环下 `flag=1` 拒入、`flag & 2` 放行；请求返回时长恒取首候选 `cands[0]` 时长。
- **C5（层号、接续门与 8 屏状态机，事实㉒㉓ E1–E7）**：层号 `0=Background / 1=TopLeft / 2=TopRight / 4=TL+TR`（显隐体层 4＝全三层 `0..=2`）；`GlueMgr` 持 `current_screen_obj` 与 `seq_continuation {cont_obj, screen_id, tag}`，`SetScreen` 与清屏立清复位；`FUN_6f2aebe0` 过门 `cont_obj == current_screen_obj && screen_id != 0x11 && Some(screen_id) == current` 投 `case == tag`（触发支清 `cont_obj/tag`，拒支三字段清 `{None, 0x11, 0}`）；全部 8 个非联机核心屏（2/3/4/5/6/7/13/14）33 条唯一请求、入场/子面板/退场与 Campaign 显隐逐表落实。
- **C6（`DecorateFileNames` 皮肤键解析，事实㉔ F1–F4）**：`frameui.rs` 识别 `DecorateFileNames` 标志，当皮肤回调在场时对 `BackdropBackground`/`BackdropEdgeFile` 先查 `war3skins.txt`（未命中空串跳过）；`menuflow/assemble.rs` 提前创建 `PatchResolver` 并在装配期与 `runtime.rs` 刷新期传入皮肤查找，消除屏 7 `CampaignDifficultyBackdrop` 两贴图 `TEXTURE-LOADING-MISS`。

## 验收输入与预期（新套件 `crates/war3/tests/menu_all_screens_seq_e0306.rs`）

1. `b2_b3_matching_kernel_and_10_synthetic_vectors`：B2 语料 6 请求单命中（含 `{2,4}→[1]`）＋`[24,2,4]→[8]` 回退＋B3 10 条合成辨别向量 10/10 一致＋`sequence_id_set` 前缀止环与升序排序；
2. `c3_c5_weight_rng_48_draws_and_mainmenu3d`：C3 初态 `[0x53705269, 0x387c2070]`＋C4 三组×16 共 48 抽与真字节参考序列逐次一致＋`flag & 0x30` 滤波＋C5 语料 `MainMenu3d.mdx` `{2}` 双候选 `[0,1]` 抽取；
3. `d2_d3_queue_completed_hold_and_looping_control`：D2 非循环 `0x1000000` 滞留标与 `flag=1` 自动弹旧接管＋D3 循环对照 `flag=1` 拒入/`flag=3` 放行＋返回首候选时长；
4. `e4_e7_all_8_non_online_screens_and_continuation_gate`：E6 全部 33 条唯一请求在两角层语料上单命中且同号同长＋8 个非联机屏状态机（入场/子面板/退场/Campaign 显隐）＋E7 离开屏 2 层 2 `{6,1}`→`tag=0x19`→`SetScreen` 触发支与 `SetScreen` 切屏防过期清门支；
5. `f1_f4_campaign_menu_decorate_file_names_zero_miss`：F1–F4 屏 7 `CampaignMenu` `CampaignDifficultyBackdrop` 经 `DecorateFileNames` 解析命中 `editbox-background.blp` / `editbox-border.blp`，`payload-ok` 零 miss，且未知皮肤键返回空不误补 `.blp`。

## 未决项与显式边界

- 联机屏（Battle.net / LAN / `CGameChatroom`）按用户令与契约注记保持 P3 后置不接；
- `CEventTimer` 真实秒墙钟驱动按契约注记维持显式边界（状态机动作返回媒体秒时长与 timer tag，不猜测与现行 `evtrt` 同步步进泵的墙钟耦合）。

## 实现范围

- `crates/war3/src/glue/seqreq.rs`
- `crates/war3/src/glue/screenmgr.rs`、`crates/war3/src/glue/mod.rs`
- `crates/war3/src/menuflow/cornerseq.rs`、`crates/war3/src/menuflow/window.rs`、`crates/war3/src/menuflow/assemble.rs`、`crates/war3/src/menuflow/runtime.rs`
- `crates/war3/src/render/frameui.rs`
- `crates/war3/tests/menu_all_screens_seq_e0306.rs`（新）与 `crates/war3/tests/menu_corner_seq_e0306.rs`（更新被事实⑲⑳推翻的旧锚）

## 验证结果

- **先红后绿**：改码前 `cargo test --workspace --test menu_all_screens_seq_e0306 --no-run` 编译失败（`RED_EXIT=101`，50 处缺新 API/字段）；改码后 `menu_all_screens_seq_e0306` **5/5**、`menu_corner_seq_e0306` **7/7**（`EXIT=0`）。
- **真字节二次核验**：对更新的旧锚（`[25]→[15]`、`[24,0,2]→[7]`）与 `FUN_6f1a2300`（`0x10`/`0x20` 极端权重过滤）经 `uc_emu32` 在 `Game.dll` 真实字节上对拍全部一致。
- **同域回归（14 套件 90/90 绿，`FOCUSED_EXIT=0`）**：`menu_all_screens_seq_e0306` (5)、`menu_corner_seq_e0306` (7)、`menu_corner_layers_e0306` (3)、`menu_panel_alpha_fix_e0307` (3)、`menu_panel_alpha_e0307` (1)、`frameui_texture_e0223` (9)、`frameui_e0216` (6)、`game_client_menu` (11)、`game_client_menu_mouse` (9)、`p1_menu_chain_e0017` (6)、`evidence_index_format` (5)、`screenmgr_closure_e0008` (8)、`screenmgr_ext_e0008` (11)、`screenmgr_loading_e0008` (6)。
- **全 15 屏装配闭包**：`menuflow::tests::assemble_builds_supported_screen_domain` 实测 `SCREEN-BUILT index=7 ... payload-ok=4/4`（fontraster 门开 `5/5`），全部 15 屏 `SCREEN-CLOSURE` `textures_missing=0`。
- **静态检查与格式**：单文件 `rustfmt --edition 2021` 完成（`menuflow/runtime.rs` 保持纯 CRLF）；`cargo check --workspace --all-targets` `EXIT=0`。
- **正式全量门与构建（本窗独占写码，主目录直跑；基准 `998d0f81`，期间并发提交 `a9835c5f` 仅纯取证文档零 `crates/` 改动）**：
  - `cargo test --workspace --no-run` 预热 1 轮 `PREWARM_EXIT=0`；
  - `cargo test --workspace` `CARGO_TEST_EXIT=0`，**323 块 3248 passed / 0 failed / 0 ignored**（`.local/m12-20261201/gate-cargo.log`）；
  - `./war3rs.ps1 test` `PS1_TEST_EXIT=0`；
  - `./war3rs.ps1 build` `PS1_BUILD_EXIT=0`；
  - `fontraster` 特性门：`frameui_e0216` 6/6、`menu_all_screens_seq_e0306` 5/5、`game_client_menu` 12/13（仅既有 `menu_cjk_font_takeover` 断言屏 2 `frames=8` vs 实际 `6`，属第 68 轮 `deaf582a` 隐藏 RealmSelect 子面两按钮文字帧的存量过时断言，与本窗无关，不越界代修）。
- **工作包与主菜单稳态帧复核**：
  - `CARGO_NET_OFFLINE=true` 下 `package-milestone` 两跑：run1 `EXIT=1`（旧包替换预期）→ run2 `EXIT=0` `REPRO match`，sha256 `5cb5f858e2bcd621eb297793c29c28139ab9272ef56b932cfd21f7b674ef611e`；
  - 离屏 `drive_m9.py` 800×600（t=13.0/13.5 s）：日志含 `SEQ-REQUEST screen=2 stage=screen-enter tl=Some(4) tr=Some(4)`、`SEQ-CONTINUE layer=TopLeft/TopRight from=Some(4) to=Some(5) depth=1`、`SCREEN-CLOSURE screen=7 ... textures_ok=5 textures_missing=0`；按钮间隙 `gap1..4` luma `28.2 / 31.0 / 32.9 / 28.4`（chroma `3.7 / 3.4 / 3.4 / 3.8`），全帧均 RGB `(101.0,104.9,124.9)`，与 M10 稳态零退化。
- **提交后终包复核**：重放提交于 `aeb4b845`（含 `45c1a4df` 左下角面板顶边黑线修复与 `aeb4b845` E-0309 增补一）之上并经 `evidence_index_format` 5/5、`menu_all_screens_seq_e0306` 5/5、`menu_corner_seq_e0306` 7/7、`menu_texs_wrap_e0303` 1/1、`render_frame3d` 9/9 全绿复验；终包（同时包含 `998d0f81` 按钮背板修复、`45c1a4df` 左下角黑线修复与本窗 M12 改造）双跑 `REPRO match` 与哈希见收尾汇报。
