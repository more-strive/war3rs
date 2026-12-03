# UNIT-QB-K1-W 纯消费写码窗任务记录：E-0318 增补一 V1–V6 ＋ E-0311 Q7 ＋ E-0247 K-1（2026-12-03）

## 窗口身份与开工核对

- **轨道**：`TR-BATTLE`
- **性质**：纯消费写码窗（`UNIT-QB-K1-W`；零 REA job、零新 E-ID、零 `War3.exe` 启动/attach）
- **开工基线**：`HEAD = c21d28a2`（核对后实测一致）
- **证据依赖**：
  - `E-0318` 增补一（V1–V6 真字节精度修正与深层体闭合）：`docs/evidence/e0318.md` L179–239
  - `E-0311` 增补一（契约 Q7 四名 TRIGSTR ＋ 多面板卸载/行数负值拒）：`docs/evidence/e0311.md` L212–227
  - `E-0247` 增补三（K-1 勘误契约 0.4f + 0.005f 容差带）：`docs/evidence/e0247.md` L185–235
- **摘要锚**：
  - `evidence/summaries/e0318-deep-static.txt`（`4448c6b2975e23e1`，74/74）
  - `evidence/summaries/e0318-deep-emu.txt`（`a5bdba2e8c3fc5ef`，130/130）
  - `evidence/summaries/e0311-e0309-closure-static.txt`（`2d7a362b7ce894eb`）
  - `evidence/summaries/e0311-e0309-closure-emu.txt`（`a27aaba5bc1d7a97`，Q1 32 组）
  - `evidence/summaries/e0310-e0309-e0308-e0247-closure.txt`（`e4e6ebd4a6824976`，Q4 28 项）

## 实现范围（独占文件面）

- `crates/war3/src/world_runtime/unit_attrs/*`（mod/appearance/predicates/pool_events/state/damage 等）
- `crates/war3/src/script_runtime/unit_attrs_natives/*`（mod/q4/q5_q6）
- `crates/war3/src/world_runtime/quest_board/*`、`crates/war3/src/script_runtime/quest_board_natives.rs`
- `crates/war3/src/entity_store.rs`、`crates/war3/src/world_runtime/receive_damage.rs`、`crates/war3/src/script_runtime/trigger_events.rs`
- 测试：`tests/battle_unit_attrs_e0318.rs`、`tests/battle_quest_board_e0311.rs`（含 `quest_board_e0311/*`）、受 K-1 影响的 `receive_damage_e0240.rs`、`death_source_e0263.rs`、`battle_state_e0211_e0231.rs`、`jass_tick_exec_e0211_e0231.rs`

## 契约与落码要点

### V1 等级域（`appearance.rs`）
- 英雄体门槛：`byte[+0x33] ∈ 'A'..='Z'` **且** `[+0x5c] & 0x40000000 == 0`。
- `[+0x1f0] != 0` → AGILE(`[+0x1f0]+0x6c`) + 1；`==0` → 体内回退夹取体（base_level 兜底）。
- `UnitRecord` 无 `+0x33` → 由 `(unit_id >> 24) as u8` 派生，`UnitAttrRecord` 增 `main_class_byte: Option<u8>` 覆盖。

### V2 联盟域（`predicates.rs` / `q5_q6.rs`）
- `is_unit_ally` 恒取 type0 槽：`mask = whichPlayer 域根[+0x38]+0x78`；判据 `(1u32 << (ownerId & 31)) & mask != 0`（停用 `default_ally_type` 分流与相等短路）。
- `is_unit_masked`：掩码取 `1 << byte[player+0x30]`。
- `is_unit_detected`：实参 `(unit, byte, -1)`（探针核 `0x6f66e3b0`）。
- `is_unit_id_type` 改真分派（arity 门保留：`args.len() < 2 → Err`，保 `native_coverage_audit_e0211` 拒单）。

### V3 枚举/过滤域（`pool_events.rs` / `q5_q6.rs`）
- `GetFilterUnit` 直取 ctx 槽 7 顶（去除 `filter_unit` 独立槽）。
- `*Counted` 序：先判上限（cap!=0 且 count>=cap → 停；limit 0/-1 不限）→ 压槽 7 → filter → 组 contains 去重 → inc → pop(flag=1)。

### V4 伤害域（`state.rs`）
- `UnitDamageTarget` 包 `+0x14 = 1<<(pid&31)`、`+0x20` 回填伤害类型。
- `UnitDamagePoint` 仅 `delay > 0` 延迟；**NaN 经 COMISS 无序也走延迟**（真字节证据，修正 e0318.md 散文 L199/L217 的「NaN 即时」表述，登记消费注记）。

### V5 显示/集结域（`appearance.rs` / `pool_events.rs` / `q4.rs` / `mod.rs`）
- `ShowUnit` 两趟：收集 `0x6f634510` → vt+0xd0(1)×N → vt+0x80 → vt+0xd0(0)×N；隐藏仅 vt+0x84。
- `GetUnitRallyUnit` 走 ctx 对象表注册（不得借槽 7），None → `Ok(0)`。
- `RestoreUnit` 五实参（`0x6f227cf0`）。

### V6 池/雾域
- `PlaceRandomUnit`：池 `[+0x24]` count / `[+0x28]` stride 8（weight+4）→ 软加总 → 阈值 `GetRandomReal(0,total)` → 首个 cum 严格 > 阈值（-1 回退首项）。
- 迷雾核：`hi = 0xf000 | cellB`、`lo = cellA & 0xfff`、三态 `==1` 为真。
- `IsUnitMasked` 用玩家字节掩码。

### Q7（`quest_board_natives.rs` / `quest_board/mod.rs` / `multiboard.rs`）
- 四名补接 `resolve_trigstr`：`LeaderboardAddItem` / `LeaderboardSetLabel` / `MultiboardSetItemsValue` / `MultiboardSetItemsIcon`。
- `MultiboardDisplay(false)` 显式走 `SetMultiboard(None)` 卸载（`DestroyMultiboard` 不改写 `[proxy+0x28]`）。
- `SetRowCount` 显式拒负计数（`rows < 0 → false`，防 `0xFFFFFFFF` 扩张）。
- `PlayerSetLeaderboard(null)` 不解绑（保留既有正确行为）。

### K-1（`entity_store.rs` / `trigger_events.rs` / `receive_damage.rs`）
- 常数位型：`L = 0x3ECC_CCCD (0.4f)`、`eps = 0x3BA3_D70A (0.005f)`；上沿 `0x3ECF_5C29 (0.405f)`。
- `near(x) = |x − L| < eps`；`fire = (near(old) ? armed : old > L) && (near(new) || new < L)`。
- 消费侧 armed 前提＝「上一生命值 > 上沿 `0x3ECF_5C29`」（未决⑦ armed 写方未证，按契约显式标注）。
- 严禁改 `world_runtime/terrain_widget/widget.rs`（对象不同，0.4f+0.001f 各自成立）。

## 未决项

1. **V4 NaN 散文冲突**：e0318.md L199/L217「NaN 即时」与 `e0318-deep-emu` E08 真字节（COMISS 无序 → jb 走延迟）相反；以真字节为准，登记消费注记。
2. **K-1 armed 写方未证（未决⑦）**：消费侧按「old > 上沿」前提落码并标注滞回未实现。
3. **IsUnitIdType cat 2..8**：未证区间 → `false`（不猜）。
4. **IsUnitInTransport / IsUnitInRegion**：深层体仍留 `NativeUnsupported`（本窗不展开）。

## 验证计划

- `./war3rs.ps1 test` 聚焦：`battle_unit_attrs_e0318`、`battle_quest_board_e0311`、`receive_damage_e0240`、`death_source_e0263`、`battle_state_e0211_e0231`、`jass_tick_exec_e0211_e0231`、`battle_terrain_widget_e0314`、`evidence_index_format`
- `cargo check --workspace --all-targets`
- 单文件 `rustfmt --edition 2021 --check`
- 结果：见文末（收尾回填）。

## 验证结果

**主树阻塞说明**：主树 `crates/war3/src/audio.rs` 于 2026-12-03 15:08 起处于他窗半途编辑态
（`pub enum DynamicSite { site: u32, ... }` 语法错，L528–529），`war3` lib 无法编译；该文件
在本窗禁止触碰清单内，未做任何改动。为完成本窗验收，建立隔离副本 `.local/k1-check/`
（`crates/war3` 全量拷贝，唯一差异＝`src/audio.rs` 取 `git show HEAD:` 版本；
`docs/`、`evidence/`、`testdata/` 为 junction 指回主树），在其上执行全部验收：

| 项 | 结果 |
|---|---|
| `battle_unit_attrs_e0318` | ok，7 passed（含新 `v1_to_v6_precision_contracts`） |
| `battle_quest_board_e0311` | ok，13 passed（含新 `q7_consumption_contracts`） |
| `receive_damage_e0240` | ok，19 passed |
| `death_source_e0263` | ok，6 passed（含新 `k1_band_vectors_lock` 16 向量） |
| `battle_state_e0211_e0231` | ok，11 passed |
| `jass_tick_exec_e0211_e0231` | ok，18 passed |
| `battle_terrain_widget_e0314` | ok，7 passed（核清 L188 `0.1f32` 为坐标、非 K-1 锚，零改动） |
| `evidence_index_format` | ok，5 passed |
| `cargo check --workspace --all-targets` | 0 error（scratch 副本） |
| 单文件 `rustfmt --edition 2021 --check` | 20 个触碰文件全部干净 |

**落码期间自查修正**（均在独占面内）：

1. `pool_events::place_random_select` 补空池守卫（`entries.is_empty() → 0`，与桥层空池返 0 一致）。
2. 测试侧补齐 `enable_trace()`（u5 池段、V2 侦测段、V4 伤害段、V5 显示段）——`trace` 缺省 `None`，
   不开启则 `take_trace` 恒空。
3. `UnitDamagePoint` 即时分支事件恒记 `delay=0`（负延迟事件字段不保留原值），断言改为
   「即时计数=2」；`ShowUnit`/隐藏步迹首条为通用 `gate_tag` 前置门，期望序补入。

**遗留**：主树 `./war3rs.ps1 test` 全量重跑待他窗修复 `audio.rs` 后执行（本窗无法解除）；
隔离副本验证已覆盖本窗全部收口面。
