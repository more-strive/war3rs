# 修复 JASS CreateUnit 测试的旧可选位预期（写码窗，2026-12-26）

## 目标

复核 `jass_tick_exec_e0211_e0231::unit_faces_and_unit_event_registration` 的既有失败（整记录期望 `UnitRecord.flags_20=0`、实得 `2`）；只消费已登记证据，确认是否为 R525 创建期可选旗供给后的旧测试期望，并在有依据的范围内更新该断言的可选位，同时保留整记录比对、域外拒绝、四 setter 与事件注册边界。

## 开工核对

- 工作区 `D:/code/GameCode/war3rs` 主目录；`python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`。
- 原版哈希实测与基准一致：`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 开工重跑单例 `cargo test -p war3 --test jass_tick_exec_e0211_e0231 unit_faces_and_unit_event_registration -- --exact`：`test result: FAILED. 0 passed; 1 failed; 0 ignored; 39 filtered out`（第 1333 行，`left.flags_20=2` vs `right.flags_20=0`），其他窗口未修；日志 `.local/p2-jass-createunit-w/before-single.log`。
- 盘面他窗在途改动（`e0343-evidence-checklist-20261226.md` 等）零触碰；本窗只改 `crates/war3/tests/jass_tick_exec_e0211_e0231.rs` 与本任务记录。

## 证据 ID / 资源与 REA 依赖

- `docs/evidence/e0328.md` §2.1 选择族读位 `byte[unit+0x20] & 2`（`SelectUnit 0x6f1f3d10`，读位站 `test byte ptr [esi+0x20],2` @0x6f1f3d6e）。
- `docs/evidence/e0328.md`「消费注记（2026-12-18 MOUSE-SELECT-W）」：`UnitRecord.flags_20` 承接 `byte[unit+0x20]` bit1，`create_unit_world` 尾段在 `flags_5c&4==0 ∧ &0x100==0` 门下置位（`FUN_6f88e130` 尾段→`FUN_6f6608c0`）；`set_unit_selectable`＝`SetSelectable FUN_6f67a8c0` 产品面（`or 2` @0x6f67a8cc／`and ~2` @0x6f67a8d5）。
- `docs/evidence/e0278.md` R529 定谳①②③④（battle 台账 R529 节）：`FUN_6f6608c0(unit,1)` 写域为订单记录链 CAbility 族实例 `+0x20` bit1（非单位本体/非可选旗域）；单位可选旗写方为 CUnit vt slot40 `FUN_6f67a8c0`；**定谳④ 创建链净效果置位＝引擎 no-op**（构造器句柄对 −1/−1 @0x6f643998/0x6f6439a2→掩码 −1→链关 je 出口），R525「净效果置位＝引擎等价」主张退役。
- `.zcode/plans/p2-script-w.md` R661（battle 台账 R661 节）：同一 R525 供给导致 `world_entry_script_e0231` 加选拒负例改经 `set_unit_selectable` 显式置 false；旧「缺省 0 被拒」面已退役。
- 产品对照 `crates/war3/src/script_runtime/tick_exec/state.rs` `create_unit_world`（L128–142）：注释明示为**产品显式缺省承载**（非引擎等价；真供给机制＝R529 沿留⑤未取证）；`records.rs` `UnitRecord::flags_20` 字段注（L162–175）同口径。
- 资源/REA 依赖：无新 REA job、无新资源解析；静态读取既有证据与产品代码，未启动原版程序、未 attach、未用探针、无视觉判读。
- 查过并复用：`tests/common/` 无新增公共辅助件需求；断言复用 `UnitRecord::default()` 整记录对拍形态。

## 原版锚点 → 输入 / 期望 / 失败 / 副作用

- 原版锚点：`SelectUnit 0x6f1f3d10` 加选门读 `byte[unit+0x20]&2`；写方 `SetSelectable FUN_6f67a8c0`（CUnit vt slot40）`or/and` bit1；创建链尾站 `FUN_6f6608c0(unit,1)` 走订单记录链为 no-op（R529 定谳④），引擎创建期不置可选旗。
- 输入：`CreateUnit(p0, 'ngns'=0x6e676e73, 2.0, 3.0, 90.0)`（玩家域内）与域外玩家 `0x12345678`；随后四 setter 与 `TriggerRegisterUnitEvent` 域内/域外序列。
- 期望（产品订正后）：域内返回 `UNIT_HANDLE_BASE` 且记录 `owner=0/unit_id/x/y/face`＋`flags_20=2`（产品显式缺省承载），其余字段为 `UnitRecord::default()`；域外玩家返 0 不建记录；四 setter 域内写入/域外静默/`SetUnitState <4` 门；事件注册域内返非 0、值域外静默 0。
- 失败（修前）：整记录比对第 1333 行 `flags_20` 期望 0、实得 2。
- 副作用：本刀仅测试面断言更新，零生产行为改动；创建期供给门与 `set_unit_selectable` 行为未动。

## 实现范围

- `crates/war3/tests/jass_tick_exec_e0211_e0231.rs`：`unit_faces_and_unit_event_registration` 的 `UnitRecord` 期望补 `flags_20: 2`，并注 R525/E-0328 供给与 E-0278 R529 定谳④口径（产品显式缺省承载，非引擎创建链等价）；保留整记录对拍、域外拒绝（返 0 非错）、四 setter 断言与 `TriggerRegisterUnitEvent` 值域/单位域边界断言，未改生产代码。
- 新增本任务记录 `.zcode/plans/jass-createunit-flags-20261226.md`。

## 验证结果（定向；全量未跑〔多窗口令〕）

环境：`TEMP=TMP=D:\code\GameCode\war3rs\.local\p2-jass-createunit-w\tmp`（反斜杠形）；`CARGO_PROFILE_TEST_DEBUG=0`。

- 修前单例：`cargo test -p war3 --test jass_tick_exec_e0211_e0231 unit_faces_and_unit_event_registration -- --exact` → `0 passed; 1 failed; 0 ignored; 39 filtered out`（exit 101）。
- 修后单例（同命令）：`test unit_faces_and_unit_event_registration ... ok`／`1 passed; 0 failed; 0 ignored; 39 filtered out`（exit 0；日志 `.local/p2-jass-createunit-w/after-single.log`）。
- 完整套件：`cargo test -p war3 --test jass_tick_exec_e0211_e0231` → `running 40 tests`／`40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`（exit 0；日志 `.local/p2-jass-createunit-w/after-suite.log`）。
- `cargo check -p war3 --test jass_tick_exec_e0211_e0231` → `Finished dev profile ... in 6.18s`（exit 0；日志 `.local/p2-jass-createunit-w/check.log`）。
- `rustfmt --edition 2021 --check crates/war3/tests/jass_tick_exec_e0211_e0231.rs`：仅报既有第 1459 行格式差（`GetPlayerState` 读取调用，非本刀行），本刀新增注释与 `flags_20: 2` 行无格式差；未顺手重排他处。
- **全量未跑（多窗口令）**。

## 未决项 / W5 前存问题结论

- **W5 前存问题结论（闭合）**：W5（`dota-game-ready-e0342s-20261226.md` 续写码窗 W5 验证结果）与槽状态窗（`jass-slot-state-supply-20261226.md` 未决项）所记 `jass_tick_exec_e0211_e0231::unit_faces_and_unit_event_registration` 既有基线红＝确认系 R525 创建期可选旗供给（`flags_20|=2`）落地后测试仍锚 `UnitRecord::default()` 的旧期望；本刀按有依据的可选位更新后单例与整套件转绿（40/40），该前存失败就此闭合。
- **产品口径**：`flags_20|=2` 为产品显式缺省承载（引擎创建链 `FUN_6f6608c0(unit,1)` 经 R529 定谳④ 证实 no-op，引擎创建期不置可选旗）；真供给链（类型表装载期／运行期 slot40 触发语境）仍为 R529 沿留⑤未取证，换装归其取证窗；本测试记录产品现状，不宣称引擎等价。
- 该测试文件既有第 1459 行 `rustfmt` 差为前存面（非本刀引入），未触碰。
- 生产面未发现新不符，无新增证据差异登记。

## 提交与留痕

- 本窗提交仅含：`crates/war3/tests/jass_tick_exec_e0211_e0231.rs`、`.zcode/plans/jass-createunit-flags-20261226.md`。
