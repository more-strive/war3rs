# 菜单 M13 写码窗：E-0270 `CEventTimer` 真实媒体时长＋墙钟到期消费刀（2026-12-01）

## 一、目标与开工核对

- **窗口身份**：M13 纯消费写码窗（菜单与胶合线，零新 REA job、零 War3.exe 启动/attach、零视觉判读）。
- **开工三核对（2026-12-01）**：
  - `python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`；
  - `git fetch` 后 `HEAD == origin/main == 92644a794a9f142e0c633234732f8d2780b54f9b`（菜单 M12 消费刀，台账第 80 轮，基线全量门 323 块 3248/0/0）；
  - 目标哈希：`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（均与登记一致）；
  - 在途撞面：`git status` 存在 H2-W 他窗在途改动（`script_runtime.rs`、`world_runtime.rs`、`world_runtime/hero*`、`tests/battle_hero_e0308.rs`），且 `script_runtime/hero_natives.rs` 当前暂不可编译——严格不碰、不代修，开发验证与正式全量门一律走隔离树 `.local/m13-iso/`（基线 `92644a79`＋本窗文件叠加，testdata 为 Junction）。
- **核心目标**：
  1. 消费 `docs/evidence/e0270.md` 事实②⑤「消费指引」与 `docs/evidence/e0306.md` 增补二事实㉓，把 `glue/evtrt.rs` 中现行泵批计数承载的 `CaseTimer` 升级为原版真实媒体时长＋墙钟到期驱动；
  2. 在 `menuflow/runtime.rs` 与 `menuflow/window.rs` 将角层序列请求（`SequenceQueue::submit`）返回的真实媒体秒时长喂给对应屏的 timer 布防点，并在窗口主帧循环与 headless 测试入口以显式推进的墙钟调用 `pump_case_timers(now)`；
  3. 核查并按证据处置 M12 记录的 `--features war3/fontraster` 门内存量失败 `tests/game_client_menu.rs::menu_cjk_font_takeover`。

## 二、证据 ID 与资源/REA 依赖

- **权威证据（全部在库，零新取证）**：
  - `E-0270`（`docs/evidence/e0270.md` 事实② `FUN_6f7c0480`、事实③ SP 0x14/0x15/0x16 布防链、事实⑤ w44 R30 真实媒体时长定谳与「消费指引」）；
  - `E-0306` 增补二（`docs/evidence/e0306.md` 事实㉓ 全非联机 8 屏角层请求序列与 33 条真字节时长表、`evidence/summaries/e0306c-screens-seq-emu.txt`）；
  - `E-0286` 增补四（`FUN_6f2ee7a0(-1)` 延迟路 `FUN_6f7c0480((float)(fVar4 + 0.2), 0x13, this, 0)`；`FUN_6f2ce650(-1)` 拆卸支 `FUN_6f7c0480(local_d4c, 0x15, this, 0)`）；
  - `E-0170`（主泵 `FUN_6f0603b0` 到期直调 `obj` 槽 3 `CKeyEvent{+8=tag}`——tag 即 case 号）；
  - `E-0166` / `E-0177`（第 68 轮 `deaf582a` 主菜单 `RealmSelect` 子树 18 帧构造尾隐藏，用于核查 `menu_cjk_font_takeover`）。
- **资源依赖**：本机语料 `testdata/WarcraftIIIFrozenThrone`（`TopLeftPanel-Expansion.mdx` / `TopRightPanel-Expansion.mdx` 与四档 MPQ，语料缺失时 skip-with-reason）。

## 三、证据契约与验收输入/预期（先于改码落笔）

### 证据契约（C1–C5）

- **C1（`CaseTimer` 与 `FUN_6f7c0480` 布防原语，E-0270 事实②⑤）**：
  - `CaseTimer` 扩展为 `{ screen: u8, tag: u32, armed_duration: f32, deadline: f64 }`；
  - `EventRuntime::arm_case_timer(screen, tag, site_va, delay_secs: f32, now_secs: f64) -> bool`：先拆同 `(screen, tag)` 旧柄（`FUN_6f7c0420`）；当 `delay_secs > 0.0` 时建柄存入 `case_timers`（`deadline = now_secs + f64::from(delay_secs)`）并记 `ActionEvent::TimerArmed { screen, tag, site_va, armed_duration, deadline }`，返回 `true`；当 `!(delay_secs > 0.0)`（`0.0`、负数或 `NaN`）时走媒体缺席停摆臂：不建新柄（已拆旧柄），记 `ActionEvent::TimerMediaAbsent { screen, tag, site_va, delay_secs }`，返回 `false`。
- **C2（`0x13` 族显式 `+ 0.2s` 偏移，E-0270 事实⑤ / E-0286 增补四）**：
  - 常量 `TIMER_TAG_013_EXTRA_SECS: f32 = 0.2`；
  - `EventRuntime::arm_case_timer_013(screen, site_va, media_duration_secs: f32, now_secs: f64) -> bool` 显式按 `FUN_6f2ee7a0` 计算 `delay = media_duration_secs + TIMER_TAG_013_EXTRA_SECS` 后转调 `arm_case_timer(screen, 0x13, site_va, delay, now_secs)`；`dispatch_campaign_back(0x00)` 走本路径。
- **C3（墙钟到期泵 `pump_case_timers(now_secs: f64)`，E-0270 事实⑤ / E-0170）**：
  - 更新 `self.timer_clock_secs = now_secs`；仅弹出并派发 `t.deadline <= now_secs` 的条目，未到期条目原样保留；
  - 多个到期条目按 `deadline` 升序（稳定排序，同 `deadline` 保持布防序）依次记录 `ActionEvent::TimerExpired` 并调用 `dispatch_case(t.screen, t.tag, 0)`；派发期间新布防的条目使用当前 `now_secs` 计算 `deadline`，不在本轮误触发。
- **C4（`menuflow` 真实媒体时长与墙钟接线，E-0306 增补二事实㉓ / E-0270 消费指引）**：
  - `MenuRuntime::query_corner_media_duration(layer, ids) -> f32` 通过 `SequenceQueue::submit` 读取已装配角层模型（`TopLeft`/`TopRightPanel-Expansion.mdx`）真实首候选秒时长（模型缺席或零匹配返回 `0.0`）；
  - 切入屏 4（SinglePlayer）时以 `TopRight` `{7,1}`（`SinglePlayer Death` = `0.666s`）喂给 `arm_single_player_entry` 与 `(4, 0x1a)`、以 `{7,1,4}`（`0.666s`）喂给 `(4, 0x1b)`；切入屏 7（Campaign）时以角层 `FUN_6f2e9640(4, {0})`（`Birth` = `0.667s`）喂给 `(7, 0x15)`（`[+0x3d4]` 战役 3D 场景精灵未装配，`(7, 0x13)` 缺席为 `0.0`→`+0.2s` 实效 `0.2s`，显式注释登记）；
  - `MenuRuntime::pump_case_timers(now_secs: f64) -> usize` 对齐 `pump_loading_tick(now)` 先例供 headless 测试与窗口主循环显式传入推进后的墙钟；`window.rs` 在键鼠输入前同步 `timer_clock_secs` 并在主帧循环每帧调用 `self.menu.pump_case_timers(now_secs)`。
- **C5（`menu_cjk_font_takeover` 核查与处置，E-0166 / E-0177 第 68 轮 `deaf582a`）**：
  - 实测隔离树基线 `92644a79` 下 `game_client --headless` 屏 2 输出 `MM-REALM-SELECT-HIDDEN frame=RealmSelect subtree=18 changed=true` 与 `TEXT-EMIT screen=2 frames=6 skipped=6 glyph-quads=76 atlas-pages=1 placements=42 font-named=0 font-fallback=6 font-unverified=0 font-hooked=6`；
  - 精确原因：第 68 轮 `deaf582a` 隐藏 `RealmSelect` 子树 18 帧（含 2 枚按钮文字帧），使屏 2 可见文字帧由 8 降至 6，6/6 全部接管至 `dfst-m3u.ttf` 零行为退化，仅 `game_client_menu.rs:444-448` 门内断言未随第 68 轮同步。按证据注明第 68 轮 `deaf582a` 依据更新断言 `8 → 6`。

### 验收输入/预期（T1–T5，新套件 `crates/war3/tests/menu_timer_wallclock_e0270.rs`）

- **T1**：`delay > 0.0` 未到期不触发→推进 `now == deadline` 精确触发；同 `(screen, tag)` 重布防拆旧替换；
- **T2**：`0x13` 族显式 `+ 0.2s`（`0.667 + 0.2 = 0.867`、媒体缺席 `0.0 + 0.2 = 0.2`、及 `dispatch_case(7, 0x00, 0)` 经 `FUN_6f2ee7a0` 路径）；
- **T3**：媒体缺席 `0.0` / `-0.5` / `NaN` 停摆臂（拆旧柄、不建新柄、记 `TimerMediaAbsent`、推进大 `now` 永不触发）；
- **T4**：多 timer 按 `deadline` 升序独立触发（含跨屏跨 tag 乱序布防、同 `deadline` 保持布防序、回调内新布防不抢跑）；
- **T5**：真实语料 `TopLeftPanel-Expansion.mdx` / `TopRightPanel-Expansion.mdx`（`1.000s` / `0.667s` / `0.666s`）驱动的切屏端到端墙钟测试（直连 `CornerSeqOrchestrator` + `EventRuntime` 覆盖 SP/MainMenu RealmSel/Options Tab/Campaign Back，以及 `menuflow::assemble` 全量装配下的 SP→Skirmish 与 Campaign Back 两跳墙钟端到端）。

## 四、未决项与边界

- 战役屏（屏 7）3D 场景精灵 `[+0x3d4]` 尚未在 `menuflow` 装配：故 `case 0x00`（`FUN_6f2ee7a0(-1)`→tag `0x13`）当前按媒体缺席 `0.0 + 0.2 = 0.2s` 承载，`case 0x13` 拆卸支（`FUN_6f2ce650(-1)`→tag `0x15`）以同体升回角层的 `FUN_6f2e9640(4, {0})`（`Birth` = `0.667s`）承载；待 `[+0x3d4]` 装配后可无缝切换为真实场景精灵媒体时长。
- 联机屏（Battle.net / LAN / `CGameChatroom`）按用户令 P3 后置不接。
- 零新 REA job、零 War3.exe 启动。

## 五、实现范围与文件面

- `crates/war3/src/glue/evtrt.rs`、`crates/war3/src/glue/evtrt/tests.rs`
- `crates/war3/src/menuflow.rs`、`crates/war3/src/menuflow/runtime.rs`（保持 CRLF）、`crates/war3/src/menuflow/window.rs`
- `crates/war3/tests/menu_timer_wallclock_e0270.rs`（新）、`crates/war3/tests/menu_nav_e0270_e0271.rs`、`crates/war3/tests/game_client_menu.rs`
- 账目：`docs/evidence/e0270.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/menu-parity-ledger.md`、本任务记录。

## 六、验证结果（实际输出）

- **先红阶段**（隔离树 `.local/m13-iso/`，落码前）：
  - `cargo test --workspace --test menu_timer_wallclock_e0270` → `RED_EXIT=101`（预期新 API 缺失：`CaseTimer` 字段、`TIMER_TAG_013_EXTRA_SECS`、`arm_case_timer_013`、`pump_case_timers(now_secs)`、`ActionEvent::TimerMediaAbsent`）；日志 `.local/m13-logs/red-phase.log`。
- **编译与格式化**：
  - 单文件 `rustfmt --edition 2021` 格式化全部 8 个触及 Rust 文件；`crates/war3/src/menuflow/runtime.rs` 按字节恢复纯 CRLF（`crlf=1575 total_lf=1575`，与 `i/crlf` 一致）；
  - 隔离树 `cargo check --workspace --all-targets` → `EXIT=0`（触及文件零新警告；日志 `.local/m13-logs/check-all.log`）。
- **定向与同域回归**（隔离树，基线 `92644a79`＋M13）：
  - `cargo test --workspace --lib glue::evtrt` → `EXIT=0`（28 passed / 0 failed / 0 ignored；`.local/m13-logs/lib-evtrt.log`）；
  - `cargo test --workspace --lib menuflow::tests` → `EXIT=0`（28 passed / 0 failed / 0 ignored；`.local/m13-logs/lib-menuflow.log`）；
  - 新套件＋同域 7 套件（`.local/m13-logs/targeted.log`）：`EXIT=0`——`menu_timer_wallclock_e0270` **5/5**、`menu_nav_e0270_e0271` **9/9**、`menu_all_screens_seq_e0306` **5/5**、`menu_corner_seq_e0306` **7/7**、`p1_menu_chain_e0017` **6/6**、`game_client_menu`（默认）**11/11**、`evidence_index_format` **5/5**（更新 `EVIDENCE.md` 后复跑亦 5/5）。
- **`fontraster` 特性门复跑**（`.local/m13-logs/iso9264-fontraster.log`）：
  - `cargo test --workspace --features war3/fontraster --test game_client_menu --test frameui_e0216 --test menu_all_screens_seq_e0306 --test font_cjk_atlas_e0275` → `EXIT=0`，**4 块 27 passed / 0 failed / 0 ignored**（含 `game_client_menu` **13/13**，`menu_cjk_font_takeover` 转绿）。
- **隔离树全量门**（任务书基线 `92644a79`＋M13；主目录因他窗在途按纪律不直跑）：
  - 预热 `cargo test --workspace --no-run` → `EXIT=0`（1 轮即过，无 LNK1104）；
  - `./war3rs.ps1 build` → `EXIT=0`（release 31.55s；`.local/m13-logs/iso9264-build.log`）；
  - `cargo test --workspace --no-fail-fast` → `EXIT=101`，**325 块 3253 passed / 1 failed / 0 ignored**（`.local/m13-logs/iso9264-nofailfast.log`；相对 M12 323 块 3248 增 `45c1a4df` +1 块 +1 测＋本窗 `menu_timer_wallclock_e0270` +1 块 +5 测＝325 块 3254 测）。全仓唯一失败项为上游提交 `45c1a4df`（`TEXS.flags` 四档 wrap 由 Repeat 改为 CLAMP 寻址）引入的既有存量失败 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（`part#13 4331 vs 4446`，本窗零触碰 `render/`，严格不代修）。
  - 另记：期间在 `6ce6e3d4` 叠加试跑全量时亦观测到 H2-W 提交 `3b7ffcd2` 实装 `CachePlayerHeroData` 致对局旧锚 `melee_e0278.rs:297` 报 `Ok`（非 M13 域，严格不代修）。

