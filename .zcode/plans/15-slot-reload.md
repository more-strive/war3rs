# 15 验证无效槽记录被拒后，重装脚本能否保留有效数据（2026-12-26）

## 目标与基点

- 目标：只验证当前 Rust 接口一致性——`WorldEntryChain::install_slot_record_band` 在核心 `apply_slot_record_band` 拒绝无效槽记录带后，链级缓存与 `install_script_lane` 重装/首次装入能否保留有效数据；不改生产代码、不固化疑似缺陷为正确期望。
- 认领范围：`crates/war3/tests/world_entry_script_e0231.rs` 新增用例 + 必要时 `crates/war3/tests/jass_slot_state_e0342.rs` 核心层边界；只读生产代码/入口测试/上游取证文件；仅本任务记录与 `.local/15-slot-reload/` 临时目录可写。
- 基点：`0615ae9ae`（2026-12-26 策划基点）；开工 HEAD `1bf9e5e64a472bf2c1c0acf399b96661d36b53be`；`python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`；`git diff 0615ae9ae HEAD -- crates/war3/src/world_entry.rs crates/war3/src/world_entry/script.rs crates/war3/src/script_runtime/tick_exec/slot_record_band.rs crates/war3/tests/world_entry_script_e0231.rs crates/war3/tests/jass_slot_state_e0342.rs` 为空。
- 纪律：无 REA job、未启动/attach 原版、未跑仿真 bench、无视觉/OCR/截图判读、无全量 test/build；仅静态核对 + 本任务定向无头验证（全量未跑〔多窗口令〕）。

## 依据与依赖

- 证据与文档：`docs/evidence/e0342.md` 增补 G（及相邻增补 D/F/H）、`docs/EVIDENCE.md` E-0211/E-0231/E-0342 行、`docs/evidence/e0211.md`、`docs/evidence/e0231.md`、`docs/tracks/tr-battle.md`、`.zcode/plans/jass-slot-state-supply-20261226.md`、根 `AGENTS.md`/`PROJECT.md`/`EVIDENCE.md`/`TRACKS.md`/`CONVENTIONS.md`/`COLLABORATION.md`/`ACCEPTANCE.md`。
- 原版口径：`FUN_6f282510`（`0x6f282510..0x6f282957`）头部 gate `active_count==byte[block+0x11] && total_count==dword[block+4]` 任一不等返 0 零玩家写；9B 记录 `SlotRecord9B`（E-0321②）；非空写 `+0x268/+0x26c/+0x264/+0x25c/+0x29c/+0x270=1`，`rec[4]==0x0c` 观察者尾段逆序覆盖 `+0x270=2`/`+0xf0=1`/`+0x31c=0`，EMPTY 只写 `+0x270=0` 并摘旧桶；`handicap=rec[8]*0.01f` 钳 `[0x6fb5939c,0x6fbb8248]`。
- 只读生产代码核对：
  - `crates/war3/src/script_runtime/tick_exec/slot_record_band.rs:151`：gate 不符返回 `SlotRecordBandApply::default()`（`applied=false`）零写；过 gate 后按上述合同投影到 `MapHostState.slot_states/players_state/ai_difficulties`、`PlayerExtStore.handicap/on_score_screen`、`player_observers`，零触碰 `TickExecCore.player_states`。
  - `crates/war3/src/world_entry.rs:1446..1454`：`install_slot_record_band` **忽略** `apply_slot_record_band(&band)` 的返回值，并在 `if let Some(lane)` 之后**无条件** `self.slot_record_band_supply = Some(band)`。
  - `crates/war3/src/world_entry/script.rs:204,238..240`：`install_script_lane` 每次新建 `TickExecDomain`，从 `self.slot_record_band_supply` 重放（同样忽略 `applied`）；`script_exec_mut` 返回当前执行域。
- 结论分离：核心层 gate 拒零写＝已确立合同；链级缓存被无效带覆盖＝现有接口行为，但是否应如此**无确立合同**（原版无「链级缓存」对应概念）。

## 复用公共符号与改动范围

- 复用：`SlotRecord9B::{decode, encode, is_observer_slot}`、`SlotRecordBand`、`TickExecCore::apply_slot_record_band`、`SlotRecordBandApply::default()`、`WorldEntryChain::{install_slot_record_band, slot_record_band, install_script_lane, script_exec_mut}`、`mk_chain`/`compile`、`clamp_handicap`、`PLAYER_HANDLE_BASE`；读域 native `GetPlayerSlotState`/`GetPlayerController`/`GetPlayerTeam`/`GetPlayerColor`/`GetAIDifficulty`/`GetPlayerHandicap`/`IsPlayerObserver`。查过 `crates/war3/tests/common/`，无新增通用辅助件需求。
- 改动（仅两件测试文件，生产代码零改）：
  - `crates/war3/tests/world_entry_script_e0231.rs`：新增 3 用例 `slot_record_band_reinstall_replays_latest_valid_supply`（A→A、A→有效新值 C、重装）、`slot_record_band_gate_rejection_preserves_current_domain`（A→B_count / A→B_slot 的当前执行域零写）、`slot_record_band_interleaved_sessions_stay_isolated`（两条独立会话交错）；配套 A/C/B 构造器与读值断言 helper；原 `slot_record_band_supply_replays_with_script_lane` 保留未改。
  - `crates/war3/tests/jass_slot_state_e0342.rs`：新增核心层边界 `slot_record_band_gate_rejection_after_valid_apply_writes_nothing`（先 A 后仅改一处 gate 字段的 B，核 `applied=false` 与 A 读值零改动、资源表零溢写）。

## A、B 输入与有依据的期望

| 输入 | 与 A 的差异 | 有依据的期望（已确立合同） |
|---|---|---|
| A（复用旧测有效样本） | `records=[[1,0xff,2,0,1,5,1,0,85],[2,0xff,2,1,0x0c,2,1,1,100]]`，`slots=[0,1]`，`active=capacity=band_count=2`，`lookup={1→0}` | 过 gate `applied=true`；slot0 人 PLAYING：`controller=0/color=5/team=1/race=1/ai=0/handicap=clamp(85*0.01)`；slot1 观察者：尾覆盖 LEFT(2)/`IsPlayerObserver=1`/`controller=1/color=2/ai=1/team=0`；slot2..11 未覆盖，无写入合同 |
| C（有效新值） | A 的已覆盖槽改 `rec0=[1,0xff,2,0,2,9,2,1,70]`、`rec1=[2,0xff,2,1,0x0c,6,1,2,100]` | `applied=true`；当前执行域与重装后均读 C（slot0 `team=2/color=9/handicap=clamp(70*0.01)`；slot1 `color=6/ai=2`），不残留 A |
| B_count | 仅 `band_count: 2→3`（`dword[band+4]`≠记录数） | 核心 gate 拒 `applied=false`、全字段零写；当前执行域保持 A；**链级缓存是否保留 A 无合同** |
| B_slot | 仅 `slots[1]: 1→12`（槽 12 越出 `0..12`） | 同上，失败原因唯一（槽序越界） |

- 不得由玩家数、会话状态、`script_local_player_slot` 或会话控制器补默认值；未覆盖槽在新建执行域为缺省（`GetPlayerSlotState=0`、`GetPlayerController=5`），在原地施加下无清空合同。

## 临时诊断复现与观察表（诊断文件已删除，未提交）

观测列：`core applied`（同输入在独立 `TickExecCore` 上调用 `apply_slot_record_band`）、`cache`（`slot_record_band()` 与 A/B 逐字段比对）、`当前执行域`（`s0/c0/col0/h0`＝slot0 槽态/控制器/颜色/handicap 位；`s1/obs1/col1`＝slot1 槽态/观察者/颜色；`s2`＝未覆盖槽态）。`h0=0x3f599999`＝A 的 `clamp(85*0.01)`，`0x3f333333`＝C 的 `clamp(70*0.01)`，`0x3f800000`＝缺省 1.0。

| 场景 | core applied | cache | 当前执行域 | 重装/首次装入后读值 |
|---|---|---|---|---|
| A→A→重装 | A=true | A | `s0=1 c0=0 col0=5 h0=0x3f599999; s1=2 obs1=1 col1=2; s2=0` | 同 A |
| A→C→重装 | C=true | C | `s0=1 c0=0 col0=9 h0=0x3f333333; s1=2 obs1=1 col1=6; s2=0` | 同 C |
| 车道在场 A→B_count→重装 | B_count=false | **B_count** | `s0=1 c0=0 col0=5 h0=0x3f599999; s1=2 obs1=1 col1=2`（A 零写保留） | `s0=0 c0=5 col0=0 h0=0x3f800000; s1=0 obs1=0 col1=0`（**A 丢失**） |
| 车道在场 A→B_slot→重装 | B_slot=false | **B_slot** | 同上（A 零写保留） | 同上（**A 丢失**） |
| 无车道 A→B_count→首次装入 | B_count=false | **B_count** | 无车道 | `s0=0 c0=5 col0=0 h0=0x3f800000; s1=0 obs1=0 col1=0`（**A 丢失**） |
| 无车道 A→B_slot→首次装入 | B_slot=false | **B_slot** | 无车道 | 同上（**A 丢失**） |

## 确认的接口冲突、最小失败例与影响范围

- **最小失败例**：`mk_chain` → `install_script_lane` → `install_slot_record_band(A)` → `install_slot_record_band(SlotRecordBand { band_count: 3, ..A })` → `install_script_lane`；重装后 slot0 `GetPlayerSlotState` 由 1 跌回 0、`GetPlayerController` 由 0 跌回 5、`GetPlayerColor` 由 5 跌回 0，slot1 `GetPlayerSlotState` 由 2 跌回 0、`IsPlayerObserver` 由 1 跌回 0。无车道时把首个 `install_script_lane` 移到最后即复现同样跌落。
- **根因**：`world_entry.rs:1451` 丢弃 `apply_slot_record_band` 的 `applied`，`1453` 无条件覆盖 `slot_record_band_supply`；`world_entry/script.rs:238..240` 重装只从该缓存重放 B（被 gate 拒，零写），新建 `TickExecDomain` 因此回到缺省。
- **影响范围**：仅经 `WorldEntryChain::install_slot_record_band` 供给、且之后发生 `install_script_lane` 重装或首次装入的路径（核心 `TickExecCore::apply_slot_record_band` 与运行中当前执行域零写合同均成立、无缺陷）。正式入口 `game_client/world_build.rs` 尚未接真实 9B 槽记录上游（见增补 G），当前实际影响限于显式供给路径；上游窗口一旦按增补 G 交接条件接入，该接口冲突会直接决定「运行中有效、重装后清空」。
- **选择所需依据（移交脚本接口维护者裁定）**：需明确无效带下链级缓存策略——①拒收时保留上一次有效带 A 并在重装重放 A；②拒收时清空链级缓存（显式表达无有效供给）；③维持当前「无效带覆盖缓存、重装回落缺省」。原版 `FUN_6f282510` 仅定义单次带施加与 gate 拒零写，无产品「链级缓存」概念，故不能把③的现状固化为正确期望，也未把①/②写成会失败的断言。

## 交付与交接

- **运行中**：A→B（仅计数或仅槽下标错）→当前执行域保持 A（核心 gate 零写已由 `jass_slot_state_e0342` 两套件覆盖）；A→C 合法覆盖为 C。
- **重装时**：A→A、A→C 与两条独立会话交错均有独立断言回归；A→B→重装/首次装入的有效数据丢失为**未决接口冲突**，交脚本接口维护者按上节三选一裁定后再改生产代码与补断言。
- **真实槽数据来源**：仍由上游窗口按 E-0342 增补 G 交接条件处理，本窗未接 `PlayHandoff`/`LoadSession`/`world_build.rs`。

## 验证结果（定向；全量未跑〔多窗口令〕）

- `cargo check -p war3 --test world_entry_script_e0231 --test jass_slot_state_e0342` → `Finished dev profile [unoptimized + debuginfo] target(s) in 1.61s`，EXIT=0。
- `cargo test -p war3 --test jass_slot_state_e0342 --test world_entry_script_e0231` → `jass_slot_state_e0342` **7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out**；`world_entry_script_e0231` **14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out**；合计 21 真实用例，0 跳过（`#[ignore]`/`SKIP_ENV` 均 0）。
- 按文件 rustfmt：`rustfmt --edition 2021 --check crates/war3/tests/world_entry_script_e0231.rs` 全净；`jass_slot_state_e0342.rs` 余 10 处差异均为既有无关差异（新增段已对齐，未格式化旧行）。
- 临时诊断 `crates/war3/tests/tmp_15_slot_diag.rs` 已删除；`.local/15-slot-reload/` 只保留本记录提交所需 `commit.txt`。

## 提交清单

仅提交：`crates/war3/tests/world_entry_script_e0231.rs`、`crates/war3/tests/jass_slot_state_e0342.rs`、`.zcode/plans/15-slot-reload.md`；通过 `python -I scripts/window_stage.py commit -F .local/15-slot-reload/commit.txt <清单>`，不裸提交、不批量暂存。

## 追加（2026-12-26 16:26）：A→B→重装/首次装入路径补进 E-0342 断言

- 用户裁定断言口径：**只断已确立合同**。在 `crates/war3/tests/jass_slot_state_e0342.rs` 新增 1 用例 `slot_record_band_chain_reinstall_after_gate_rejection_preserves_current_domain`，对 `B_count`/`B_slot` × `重装`/`首次装入` 四组路径，断言：①A 的 9B 投影读值（含 `GetPlayerHandicap` 位型）；②B 在同输入独立核 `applied=false`、`SlotRecordBandApply::default()` 与 A 读值零改动；③A→B 后运行中当前执行域保持 A；④重装/首次装入后资源数值表零溢写。链级缓存内容与重装/首次装入后的读值仅由 `observe_core_reads` 观察记录、对照上表，**不写固定期望**（未确立合同，不固化现状也不提交故意失败测试）。
- 复用：本文件已有 `compile`/`rec`/`int`/`real_bits`/`player`/`clamp_handicap`；新增 `chain_host`（Booty Bay 真档会话，与 `world_entry_script_e0231::booty_path` 同法，`tests/common/` 无对应公共 helper）、`valid_band_a`、`assert_valid_a_core_reads`、`observe_core_reads`。未覆盖槽 slot2..11 不推定清空；未从玩家数/会话状态补默认值。生产代码零改。
- 验证（定向；全量未跑〔多窗口令〕）：
  - `cargo check -p war3 --test world_entry_script_e0231 --test jass_slot_state_e0342` → `Finished dev profile ... in 1.02s`，EXIT=0。
  - `cargo test -p war3 --test jass_slot_state_e0342 --test world_entry_script_e0231` → `jass_slot_state_e0342` **8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out**；`world_entry_script_e0231` **14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out**；合计 22 真实用例，0 跳过。
  - rustfmt 按文件：`world_entry_script_e0231.rs` 全净；`jass_slot_state_e0342.rs` 新增段 464–602 对齐，余 10 处既有无关差异（原行号随新增段整体位移，新增段零差异）。
- 未决与交接不变：链级缓存策略仍待脚本接口维护者三选一裁定；裁定后生产代码改动与重装/首次装入后读值断言同步补齐。真实槽数据来源仍归上游窗口。
