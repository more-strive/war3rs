# T2-W 写码窗任务记录：E-0314 地形通行与形变＋Widget 生命与坐标消费刀（T1–T5，2026-12-02）

- **窗口身份**：T2-W（纯消费写码窗；零 REA job、零 War3.exe 启动/attach）
- **开工基线**：`git fetch` 后 `HEAD == origin/main == e8ad6ccf`（`sentinel` clean，工作树干净）
- **目标二进制（开工复算一致）**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **消费证据 ID**：**E-0314**（`docs/evidence/e0314.md` 契约 T1–T5；battle 台账 R51 交出）；查库引用 E-0211（16 native 签名与入口表）、E-0250（`PathGrid` 格网同构与 `softfloat` 核）、E-0240/E-0247/E-0309（Widget 虚槽邻接域）。
- **摘要与参考模型依赖**：
  - `evidence/summaries/e0314-terrain-widget-static.txt`（sha256 `567d53a4f30607e0462edb35b2309ae8672168fd9e697eb060ac955064b526c3`，234/234 PASS）
  - `evidence/summaries/e0314-terrain-widget-emu.txt`（sha256 `68f2acc06ce01ff5c8407f1045c61d9486c58218f5e97756ba1cd0f48ce9d093`，190/190 PASS）
  - `evidence/parsers/e0314_models.py`（sha256 `044af521bdc17db9aba84055e686165c6a166981651bcc58b4815662bdb2a14d`）
  - `evidence/parsers/probe_e0314_terrain_widget_emu.py`（sha256 `92f5bace9fdc4935a1eaf23a7fba8ffbef712ee109bb30c0583837d46ef69a2d`）

## 证据契约与验收输入／预期（先于行为码落笔）

- **T1 地形格读写**（`terrain_tile.rs`）：
  - `corner_key` (`FUN_6f7231a0`)：逻辑右移 31 位符号还原（负值不取负）；`get_terrain_type`/`variance`/`cliff_level` 对 275 点×3=825 项（含原点左侧负 dx、M=32 vs M=0 钳制、非精确软浮点减）逐位全等；
  - `set_terrain_type` (`FUN_6f71bf80`)：20 场景整表 16×12 角点逐 dword 与通知数 `FUN_6f742890(key,4)` 全等（`shape==0` 圆 / 非零方、`'NOTH'` 移 −64 翻 `0x40`、`bit0` 锁、`FUN_6f742d40` 等价跳写、`bit2` 清、`byte+0xb` 保留、`load_flag` 尾段、内联权重表 `weighted_pick` 13 个 rand 与计数门 7/3/0/`0xffffffff`）。
- **T2 通行格网**（`pathing_ops.rs`，直接操作 `motion_pathfind::PathGrid`）：
  - `pathing_mask` 8 项跳表（`0→0xff, 1..7→1<<t, >7→0`）；2304 次 `SetTerrainPathable` 与 1152 次 `IsTerrainPathable` 整格网逐 dword 全等；`IsTerrainPathable` 反转极性（阻挡=true）、越界置 `pf_blocked_d0=true`、低 24 位对象链不阻挡；与 `Pathfinder::find_path` A* 联动（`SetTerrainPathable(false)` 置墙后 A* 即时绕障）。
- **T3 地形形变**（`deform.rs`）：
  - 四高度函数（crater 1352 点 / ripple 4368 点 / wave 1040 点 / random 1134 点，共 7894 点）逐点 f32 位型全等；
  - 管理器初态（句柄从 0 起）、13 条并发 26 帧演化（到期/烘焙时刻精确命中 `h6@716, h0@1966, h3@6098, h12@7148`，终帧 `t=8964ms` 活动集 `[4,5,10,11]`）、`Stop`（未知/duration=0 不重算网格/淡出缩放/重起/槽复用）、`StopAll`（全失活不淡出不烘焙且逐活条发矩形通知）、永久形变淡出途中到期仍烘焙、叠加形变与负时长/负间隔全链逐位命中。
- **T4 / T5 Widget 生命与坐标**（`widget.rs`）：
  - 句柄 0 / 未登记句柄三 Get 返 0.0f、Set 静默；CWidget 基槽 Get=0.0f、Set 无事件；
  - CUnit Get 夹取与 Set delta 写链（无 0.4 致死门；事件序 `[Scale,Scale,Reset,Diff,Event]`）；
  - CDestructable/CItem `FloatMiniB` 夹取＋**0.4f + 0.001f 致死门且旧值 >0.4f**（dstr 5 例触发数 `[9,9,9,2,9]`、item 4 例触发数 `[5,5,4,1]` 且 item 不发 `event`、NaN 在 item 保留）；
  - 坐标链 `GetWidgetX/Y`（36 对象×5 域原点=180 组逐位相等，指数域非零才 ×32）。
- **JASS 桥**（`terrain_widget_natives.rs`）：全部 16 名 E-0314 native 接入 `TickExecCore`（无空参 panic，null 门/极性/返回值类型符合签名）。

## 实现范围

1. 新增 `crates/war3/src/world_runtime/terrain_widget/{mod,terrain_tile,pathing_ops,deform,widget}.rs`
2. 新增 `crates/war3/src/script_runtime/terrain_widget_natives.rs`
3. 最小接线 `crates/war3/src/world_runtime.rs`、`crates/war3/src/script_runtime.rs`、`crates/war3/src/script_runtime/tick_exec.rs`
4. 新增验收套件 `crates/war3/tests/battle_terrain_widget_e0314.rs`（含子模块 `tests/terrain_widget_e0314/`）与 `tests/native_coverage_audit_e0211.rs` 族级断言
5. 文档登记：`docs/evidence/e0314.md` 消费注记一、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md`、`.zcode/plans/battle-parity-ledger.md`（R57）

## 边界与未决项

- **K-1 边界**：本窗在 `terrain_widget` 内严格按 E-0314 真字节执行 `0.4f + 0.001f` 致死门；**不越界修改 `docs/evidence/e0247.md` 及 `entity_store.rs`/`receive_damage.rs`/`trigger_events.rs` 的既有 `0.1f`**（沿留专门勘误刀裁决）。
- **U-1..U-6**：沿用 `docs/evidence/e0314.md` 未决（默认变化权重表运行期内容由宿主显式供给；`load_flag` 运行期默认 0；烘焙 `or` 未掩码按 U-4 真字节复刻；CUnit 修正链默认 `scale=1.0` 可显式供给）。

## 验证结果

- `cargo check --workspace --all-targets`：EXIT=0（本窗新建/触及模块零 warning）
- `cargo test --workspace --test battle_terrain_widget_e0314 --test motion_pathfind_e0250 --test native_coverage_audit_e0211 --test jass_tick_exec_e0211_e0231 --test evidence_index_format`：EXIT=0，共 **45/45 passed, 0 failed, 0 ignored**：
  - `battle_terrain_widget_e0314`：7/7 passed（四份证据 LF 归一化 SHA-256＋Q1 825 读/20 刷涂＋Q2 2304 Set/1152 Is/共享 `PathGrid` A\* 实时绕障＋Q3 四高度函数/13 条 26 帧终态/Stop·StopAll·淡出烘焙·叠加负时长负间隔＋Q4 四类生命致死门/180 坐标＋16 native JASS 桥）
  - `motion_pathfind_e0250`：9/9 passed
  - `native_coverage_audit_e0211`：6/6 passed（新增 `terrain_widget_family_armed_16` 锁；地形族 `14｜12｜2`、血条族 `4｜4｜0`、全表有臂 `411/1291`）
  - `jass_tick_exec_e0211_e0231`：18/18 passed
  - `evidence_index_format`：5/5 passed
- `rustfmt --edition 2021`：本窗 12 个新建/触及 Rust 文件全部对齐，零混合行尾。
- 说明：按聚焦验证口径（`war3rs-verification-scope-focused.md`）跑齐触及套件＋同域回归＋全仓 `--all-targets` check＋索引门禁，全量 `./war3rs.ps1 test` 留待本批两窗（T2-W + E2-W）收班或验收级执行。

