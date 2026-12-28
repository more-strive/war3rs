# 全量门编译/测试漂移清理（2026-12-28）

## 任务与基线

- 用户先要求「可以全量测试下」；官方 `./war3rs.ps1 test` 暴露既有编译/测试漂移后，用户确认「需要」修复漂移并重跑全量；随后许可本窗跑全量。
- 工作区 `D:/code/GameCode/war3rs`，基线 HEAD `6aa75899a`（O-4 收尾文档之后）。开工前工作树已有 O-4 遗留文档/测试改动之外的本窗前序漂移修复；最终提交只包含本窗 23 个路径（22 个既有修改文件＋本任务记录，`docs/DOTA_STATUS.md` 含全量复测修订）。
- 未投新 REA job、未启动原版 War3.exe、未使用视觉模型/OCR/截图；未新增业务或调试子命令。纯编译/测试漂移修复与文档同步，无新证据依赖。

## 修复范围

- **编译接口漂移**：`jass_stream_e0211.rs`、`battle_boolexpr_e0211/shell.rs`、`jass_trigger_e0211.rs` 补齐 `StringHeap` 接入；`death_source_e0263.rs`、`trigger_journal_e0211_e0231.rs` 补 `TriggerJournalOp::PlayerStateWritten` 匹配臂；`screenmgr_bnet_e0118.rs`、`preview_runtime_e0008_e0094.rs` 补 `DefNode.tree_id`、`master_flags: WordView` 与音频导入。
- **陈旧测试契约更新**：`cmdbar_cards.rs` 四字符列表空段计数 1→0；`audio_silence_band_e0279_r82.rs` 源文本换行归一及旧记录 token 改 `game_ready_record()`；`battle_wsimsub_e0231.rs` 证据改指已轮转的 `battle-parity-ledger-archive.md`／`docs/tracks/tr-battle-flow.md`；`menu_chatroom_gamename_e0331.rs` 摘要哈希对工作树 CRLF 归一；`motion_pathfind_e0250.rs` TGA 描述符自检改 `0x28`；`render_terrain_model_load.rs` SCENE-GEOSET 针补 `ground_textures=6`；`quest_board_e0311/bridge.rs` 字符串域边界改为运行期串槽语义；`jass_enum_rng_e0269.rs` IsUnitType 拒绝臂改等级值并补 DEAD/killer 断言。
- **渲染契约与验证设施**：`render/terrain_overlay/plan.rs` oracle 按 R291 的 SrcAlpha/OneMinusSrcAlpha 混合模型输出直通 alpha 结果；`render_terrain_overlay_block_e0299.rs` 期望按逐层 alpha 混合重算（含第二趟绿块覆盖与带序）；`render_camview_e0254.rs`、`render_terrain_gpu_e0212.rs` 创建并挂载 Depth24Plus 深度附件，修 wgpu 校验失败。
- **TimerStart/TimerEvent 实参修复后的读数重钉**：`dota_trig_callbacks_e0211.rs` 与 `dota_neutral_spawn_e0330.rs` 按 `252e43467` 后 24 帧短窗重写断言；修复前 timeout 读 0 导致的 15s/1s 触发器各 6,501 次、16M 级动作/条件、窗口新增 470 中立单位均系伪读数。重钉后：TimerStart 通路 1 次（MarkGameStarted）、TimerEvent 48 次（合法 0.02s 周期 VP2 32 次，15s/1s 的 S1I/G7O 零触发）、条件 14 次、动作 2 条、零结构化拒、零单位新增（122→122）；36 类型创建站锚保留，逐帧活性仅 n00L 基线 1，GetCreepCamp 四臂样本改用会话活性单位。`docs/DOTA_STATUS.md` 同步当前状态与 §8 复测数字，旧读数作废。
- **运行残留隔离**：`testdata/WarcraftIIIFrozenThrone/Replay/LastReplay.w3g` 移至 `.local/arch-opt-20261228/corpus-LastReplay.w3g.bak`（`testdata/` 不入库）；`replay_e0214` 缺失语料时跳过，11/0。

## 验证结果

- 内存护栏：跑前 `FreeVirtualMemoryGB=20.98`（官方门前）／`21.44`（no-fail-fast 前），均高于 10GB 阈值。
- 官方 `./war3rs.ps1 test`：EXIT=101，停在既有已知红 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（part#13 4331≠4446，bbox `x[693,798] y[519,599]`；既有文档已登记「重钉待用户裁决、照实留红」，本窗未代修）。日志 `.local/arch-opt-20261228/full_test_official_after_fixes.log`。
- `cargo test --workspace --no-fail-fast`：EXIT=101，**575 块，6654 passed／1 failed／4 ignored**；唯一失败同上既有菜单 WARP 项，无新增红。修复前基线 6630 passed／25 failed（15 目标）已清零。日志 `.local/arch-opt-20261228/full_test_all_nff_after_fixes.log`。
- 定向套件修复后复跑：cmdbar_cards 5/0、audio_silence_band 9/0、battle_boolexpr 93/0、battle_quest_board 13/0、battle_wsimsub 100/0、death_source 6/0、dota_trig_callbacks 5/0、dota_neutral_spawn 3/0、dota_tick 1/0、dota_lane_spawn 3/0、jass_enum_rng 19/0、jass_stream 19/0、jass_trigger 9/0、menu_chatroom_gamename 4/0、motion_pathfind 9/0、preview_runtime 7/0、render_camview 3/0、render_terrain_gpu 4/0、render_terrain_model_load 5/0、render_terrain_overlay_block 12/0、render_terrain_overlay 8/0、render_terrain_overlay_wpm 8/0、replay 11/0、screenmgr_bnet 4/0、trigger_journal 5/0；修改的 21 个 `.rs` 文件 `rustfmt --check` EXIT=0。

## 未决项与交接

- 唯一已知红 `menu_panel_alpha_fix_e0307` 维持原状（菜单线裁决项，上游 `45c1a4df` TEXS wrap 变更导致 4446→4331），不得在无裁决下改断言。
- DotA 长周期定时器（15s/1s/60s）窗口外到期、首波 OL 到期世界态、IsUnitInRegion/IsUnitType 条件结构化拒仍为已登记缺口，未在本窗扩范围验证。
- 本任务只做漂移清理与按证据重钉，未改变产品行为、未扩大跑道；全量门仅因用户明确许可执行。
