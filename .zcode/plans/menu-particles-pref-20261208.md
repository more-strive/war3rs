# MENU-PARTICLES-PREF-W（第 127 轮）：菜单背景 PRE2 粒子偏好应用时机

## 目标

把 Video 的 Particles 偏好应用到菜单背景 PRE2 发射器。参考基点 main `bd8ce1ab`；`menuflow/window.rs` 已挂载并步进背景 PRE2，`Model3dRenderer::apply_particles_pref` 已存在，正常窗口流程缺偏好应用调用。

## 证据 ID／依赖（纯消费，零新 REA job）

- E-0326 增补一 事实⑥⑦：全局密度 `0x6fb689ec` 初值 `1.0f`；写链 `FUN_6f023310(0x0b) → FUN_6f76f700 → FUN_6f19a2c0`；四档 `0 → 0x3e800000 (0.25f)` / `1 → 0x3f000000 (0.50f)` / `2 → 0x3f666666 (0.90f)` / 其余 `→ 0x3f800000 (1.0f)`；`RIBB` 对 `0x6f199e10`/`0x6fb689ec` 零引用。
- E-0326 消费注记二/三：`prefs::particles_scale`、`Particle2System::density_scale`、`Model3dRenderer::apply_particles_pref` 已落码；`PARTICLE_DENSITY_UNAPPLIED_INIT = 1.0f`。
- E-0272 增补·刀二：Options OK 差异检测体 `FUN_6f28c880` 含 `+0x248 ↔ pref 0xb`，**仅确认且与已存值不同时应用**。
- E-0289 事实⑤：Options 载入 `FUN_6f295030` 的 ListSelect 族对 `0xb` 只调 `FUN_6f0b41a0`（视觉刷新），不应用。
- E-0121 事实④：OK 写集 `{0x1a,0x1b,0x1c,0x1d,0x1e,5,9,10}`、Cancel 回滚集 `{0,1,2,3,5,8,9,10,0x15,0x1a,0x1b,0x1c,0x1d,0x1e}`，`0xb` 均不在其中。
- E-0127 case `0xb` 与批量应用序：`DelayedWrite{screen:3,value:2}` 为 OK/Cancel 两路共同提交尾站；`PrefWritten` 仅 OK 侧，`RollbackRead`/`UiRefreshed` 仅 Cancel 侧。
- E-0315：Options 提交路径（OK/Cancel 事件形状）。
- 回读原始件：`evidence/summaries/e0300-w18-ribb-geoset-probe.txt`（LF sha256 `4f780574…`，97/97）、`evidence/summaries/e0322-pre2-particles.txt` 与对应原始结果（均在库，未新投 job）。
- 基准哈希：War3.exe `487622df…`、Game.dll `e04d1716…`（核符）。

## 时机定谳

| 场景 | 引擎行为 | 产品承载 |
|---|---|---|
| 偏好载入/读取 | 不应用（E-0289⑤） | 只读 `ok_values`/`cached_int`，不改发射率 |
| 弹窗临时改值 | 不应用（弹窗 `case: None`，无 `PrefApplied{0x0b}`） | 无确认边沿，不改 |
| Options OK | 与已存值不同才应用（E-0272 刀二） | `PrefWritten` ＋ `DelayedWrite{3,2}` ＋基线差异判定 |
| Options Cancel | 不应用（E-0121④ 回滚集无 `0xb`） | `RollbackRead`/`UiRefreshed` 侧，尾站双清后零动作 |
| 首挂/surface 重建 | 按最近应用档恢复 | `applied()` 重放；`None` 保持 `1.0f` |

引擎开局批量应用触发点未闭（E-0175 未决⑥）⇒ 契约维持「从未应用 = `1.0f`」，不猜批量档。

## 实现范围（产品写入限 `crates/war3/src/menuflow/window.rs`）

- 新增 `BackgroundParticlesPref`（`new/applied/observe`）：以日志游标增量消费 `ActionEvent`；确认/取消两侧互斥置位、`DelayedWrite{screen:3,value:2}` 尾站双清，避免陈旧旗误判；确认支仅在控件值与 `ScreenSwitched{to:3}` 基线快照不同、且不同于已应用档时产出新档。
- `MenuApp` 增字段 `particles_pref`（构造时以当前日志长度起游标）。
- `frame()` 在 `pump_case_timers` 后：读 `ok_values[0x0b]` 或 `prefs.cached_int(0x0b)` → `observe` → 新档时 `Model3dRenderer::apply_particles_pref` 并打审计行 `MENU-PARTICLES-PREF-APPLIED`。
- 渲染器重建支（`attach_particles2` 后）：`applied()` 有值时重放。
- 未触碰：`menuflow/runtime.rs` 与事件路由（屏 4 档案板窗）、角层/对局模型粒子挂载、天气、岸波、PREM、`ribbon.rs`（RIBB 保持原密度行为）。

## 未决项

1. 产品事件流无 `PrefApplied{0x0b}`；见下「交接记录」。
2. 引擎开局批量应用触发点（E-0175 未决⑥）未闭——本窗不造默认批量档。
3. 运行期画面验证（菜单背景粒子疏密视觉对拍）归他机/用户手动配合，本机未跑原版。

## 交接记录（产品接口缺口）

当前产品接口只能读值、不能直接区分「读取」与「应用」：

- `evtrt` OK 分支只发 `PrefWritten`＋写集，写集不含 `0xb`；载入只发初值读取；弹窗提交 `case: None`，不产生 `PrefApplied{0x0b}`。
- 产品 OK 处理器未镜像 E-0272 的 11 对差异检测（`+0x248↔pref 0xb`）。

本窗在 `menuflow/window.rs` 内以事件日志仿真引擎语义：`PrefWritten`（确认侧）＋`DelayedWrite{screen:3,value:2}`（共同尾站）＋`ScreenSwitched{to:3}` 基线差异＝「确认且差异才应用」；`RollbackRead`/`UiRefreshed`（取消侧）不应用。若后续 `evtrt`/runtime 增设 `PrefApplied{0x0b}` 或 OK 差异对表，本状态机可退化为直接消费事件，不改变外部行为。

## 验证结果（实跑）

- `CARGO_TARGET_DIR=.local/menupref-20261208/target cargo test -p war3 --features render --test menu_particles_e0326 --test render_w19_ribb_geoset_prefs --test prefs_apply_e0127 --test menu_options_widgets_e0315`
  - `menu_particles_e0326`：**11 passed / 0 failed**（含新 3 测）
  - `render_w19_ribb_geoset_prefs`：**6 passed**
  - `prefs_apply_e0127`：**17 passed**
  - `menu_options_widgets_e0315`：**6 passed**
  - 注：首跑共享/隔离 target 均遇一次 LNK1104 瞬时锁（无同名进程），原命令重跑全绿。
- `cargo check -p war3 --features render --lib`：EXIT=0（21 warning 全为他窗在途件既有面）。
- `cargo check -p war3 --features "render fontraster win32" --bins`：EXIT=0（19 warning）。
- `cargo test -p war3 --test evidence_index_format`：5/5。
- `rustfmt --edition 2021 --check`：本窗新增段 0 hunk（`window.rs` 余两处 HEAD 既有 import 序偏差，零触碰；测试件 EXIT=0）。
- 行尾：`window.rs`/测试件 CRLF 与 HEAD 同档；`e0326.md` 纯 LF；TRACKS/台账 CR 守恒。

**全量未跑（多窗口令 2026-12-05）。**

## 登记

- `docs/evidence/e0326.md` 消费注记四（工作树直列追加，纯 LF）。
- EVIDENCE E-0326 行：开发列 token「MENU-PARTICLES-PREF-W：菜单背景PRE2偏好接窗口」、增补列 token「消费注记四＝菜单背景PRE2偏好时机接window」（BLOBFILE 自 HEAD `2d4fd2e5` 构造，单行替换）。
- TRACKS 台账末节索引菜单行（126→127）＋ TR-GLUE 前沿 ⓪ 换轮（索引行与前沿行各一处定界替换）。
- `.zcode/plans/menu-parity-ledger.md` 第 127 轮节（CRLF 追加）。
- 本节任务记录。
