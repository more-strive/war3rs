# 13 修正已有滚动计量函数的运算顺序和跨调用方回归（2026-12-26，独立窗口）

## 目标、基点与依据
- 目标：修 `crates/war3/src/netcmd/pump_statics.rs::turn_metering::fold_step` 的运算顺序错误（先算加权和再整除 8），同步注释与跨调用方测试断言；不触碰预算、槽路由、命令解析、信用来源、回合数或其他状态。
- 基点：`0615ae9ae`（2026-12-26 策划基点），`python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`，`git status --short` 空。
- 依据：`.zcode/plans/dota-game-ready-e0342s-20261226.md` W6「未决观察点 / 跨窗移交」第 1 项；`docs/evidence/e0231.md` §消费注记（「`[env+0x2258]=(0x2258×7+consumed)>>3` EMA 7/8+1/8」）、`docs/evidence/e0342.md` 增补 B5；`evidence/raw/out-20261112152153-e2219f-host-26iq.json` `FUN_6f310c80` 全文（Ghidra 伪码 `*(uint *)(in_ECX + 0x2258) = *(int *)(in_ECX + 0x2258) * 7 + uVar6 >> 3;`，C 优先级 `*` > `+` > `>>` 即 `(x*7+uVar6)>>3`）；`evidence/summaries/e0231-tickdownstream.txt:65`。
- 依赖/资源：无新 REA job、无运行期、无视觉判读、无仿真 bench；目标哈希按既有登记（`War3.exe=487622df…5e0f2`、`Game.dll=e04d1716…0c3a`），本窗纯静态核对＋无头验证。
- 已读规范：根 `AGENTS.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/CONVENTIONS.md`、`docs/COLLABORATION.md`、`docs/ACCEPTANCE.md`、`docs/tracks/tr-battle.md` 末节及对局台账索引。

## 现有 Rust 合同（修前核实）
- 单源：`crates/war3/src/netcmd/pump_statics.rs:107` `pub const fn fold_step(prev: u32, consumed: u32) -> u32 { prev.wrapping_mul(7).wrapping_add(consumed >> 3) }`。
- 唯一调用点：`crates/war3/src/netcmd/chain.rs:771-772`（`CommandRecordChain::step_gated` 的 `mode_active` 支内，仅当 `record.frame==0x1f && consumed>0` 调用）；`fold_hash` 字段定义 `chain.rs:452`；回放投影 `src/frame_driver/replay_driver.rs:216`；审计引用 `src/game_input/queue.rs:538`、`src/game_input/cmd_dispatch.rs:98`。
- 括号/位宽/环绕/移位：接口入参/返回 `u32`；乘 7 与加 consumed 均按 32 位环绕（`wrapping_mul`/`wrapping_add`），最后逻辑右移 3 位（无符号 `>> 3`，等价于整除 8）；错式仅对新值 `consumed >> 3` 后才加 `prev*7`。初值 `prev=0` 的首步两式同值 `(0*7+c)>>3 == 0+(c>>3)`，故旧测试首步断言掩盖差异。
- 「调用方跳过更新」vs「函数收到零值」：`chain.rs:768` 的 `mode_active`（含 `consumed>0`）在零消费时跳过 `fold_step` 调用，故计量域保原值；纯函数 `fold_step(prev, 0)` 按公式仍衰减为 `(prev*7)>>3`（非恒等），二者语义不同。
- 公共代码复用：命中 `docs/CONVENTIONS.md` §1 证据引用格式与「单源原则」——`fold_step` 已是唯一计量函数，只修单函数本体，无新增实现/副本；§4 有意不合并清单无冲突。

## 独立手算表（期望来源，非实现输出）
正确式 `F(prev, c) = (prev.wrapping_mul(7).wrapping_add(c)) >> 3`；错式 `B(prev, c) = prev.wrapping_mul(7).wrapping_add(c >> 3)`。

| prev | consumed | 手算中间值（u32 环绕） | 正确期望 F | 修前错式 B | 差异 |
|---|---|---|---|---|---|
| 0 | 40 | 0+40=40 | 5 | 5 | 首步同值 |
| 1 | 31 | 7+31=38 | 4 | 10 | 暴露 |
| 3 | 100 | 21+100=121 | 15 | 33 | 暴露 |
| 0 | 7 | 0+7=7 | 0 | 0 | 首步同值 |
| 2 | 24 | 14+24=38 | 4 | 17 | 暴露 |
| 0xFFFFFFFF | 8 | (0xFFFFFFF9+8) mod 2^32=1 | 0 | 0xFFFFFFFA | 上界环绕暴露 |
| 0x80000000 | 8 | (0x80000000+8)=0x80000008 | 0x10000001 | 0x80000001 | 高位环绕暴露 |
| 8 | 0 | 56+0=56 | 7 | 8 | 零值入函数≠恒等 |
| 0 | 1 | 0+1=1 | 0 | 0 | 首步同值 |
| 0 | 8 | 0+8=8 | 1 | 1 | 首步同值 |
| 0 | 32 | 0+32=32 | 4 | 4 | 首步同值 |

连续非零样本逐步递推（手算，每步以上一步正确值为 prev）：
`prev=0 →F(0,40)=5 →F(5,31)=(35+31)>>3=8 →F(8,100)=(56+100)>>3=19 →F(19,7)=(133+7)>>3=17 →F(17,8)=(119+8)>>3=15`。

录制回放汇总逐步/汇总分开计算（合成流两份有效 0x1f 输入 consumed=14、15；中间 0x1e 非计量记录跳过）：
- 记录 1（0x1f，consumed=14）：`F(0,14)=(0+14)>>3=1`（首步两式同值）。
- 记录 2（0x1e，consumed=4）：非计量记录，调用方跳过更新 → 仍为 1。
- 记录 3（0x1f，consumed=15）：`F(1,15)=(7+15)>>3=22>>3=2`（错式 `7+(15>>3)=8`）。
- 汇总 `summary.fold_hash=2`；`round_count=3`、`credit_slot0=14+4+15=33` 不变。

入口端到端两次消费（32、43）与中间空帧：
- 帧 1（0x1f，32B）：`F(0,32)=4`（首步两式同值）。
- 帧 2（空帧，无 0x1f 记录）：调用方跳过更新 → 仍为 4；信用/回合/预算保留。
- 帧 3（0x1f，43B）：`F(4,43)=(28+43)>>3=71>>3=8`（错式 `28+(43>>3)=33`）；`round_count=2`、`credit_of(0)=75` 不变。

## 改动范围
- `crates/war3/src/netcmd/pump_statics.rs`：仅 `turn_metering::fold_step` 本体与两处注释。
- `crates/war3/src/netcmd/chain.rs`：仅两处对应注释（不触碰任何行为代码）。
- `crates/war3/tests/netcmd_pump_slots_e0210.rs`、`replay_playback_e0214.rs`、`entry_cmdqueue_e0231.rs`：仅相关断言与紧邻注释。
- 本任务记录 `.zcode/plans/13-metering.md` 及临时目录 `.local/13-metering/`。
- 隔离：不改入口/脚本/上游生产者/时钟/他人持有的记录链行为、预算、槽路由、命令解析、信用来源或其他状态；不改 `docs/EVIDENCE.md`、`docs/ACCEPTANCE.md` 或其他窗口在途文件。

## 命令与实际输出
- 修前失败例（先把三套件断言改成独立手算期望，此时 `fold_step` 未改）：
  - `cargo test -p war3 --test netcmd_pump_slots_e0210 -- --nocapture`：`turn_metering_and_upstream_gates` FAILED，`crates\war3\tests\netcmd_pump_slots_e0210.rs:349`：`(7+31)>>3=4（旧式 10）` → `left: 10, right: 4`；5 passed / 1 failed。
  - `cargo test -p war3 --test replay_playback_e0214 -- --nocapture`：`playback_full_cycle_synthetic` FAILED，`crates\war3\tests\replay_playback_e0214.rs:597` → `left: 8, right: 2`（样本 14/15 汇总）；7 passed / 1 failed。
  - `cargo test -p war3 --test entry_cmdqueue_e0231`（三套件合并命令首止于此）：`local_0x1f_record_credit_drives_turn_and_continuation` FAILED，`crates\war3\tests\entry_cmdqueue_e0231.rs:968`：`第二次消费 43B：(4*7+43)>>3=71>>3=8（旧式 28+(43>>3)=33）` → `left: 33, right: 8`；8 passed / 1 failed。
  - 首步 `(0,40)`/`(0,7)`/`(0,1)`/`(0,8)`/`(0,32)` 与零消费在修前修后同值，不暴露差异。
- 修后（单函数 `fold_step` 改为 `prev.wrapping_mul(7).wrapping_add(consumed) >> 3`）：
  - `cargo check -p war3 --lib`：EXIT=0（Finished `dev` profile in 9.50s，既有 warnings 未新增）。
  - `cargo test -p war3 --test netcmd_pump_slots_e0210 --test replay_playback_e0214 --test entry_cmdqueue_e0231`：entry_cmdqueue 9 passed / 0 failed；netcmd_pump_slots 6 passed / 0 failed；replay_playback 8 passed / 0 failed；0 ignored。
  - `cargo test -p war3 --test input_cmdqueue_e0174_e0210_e0219 --test chain_live_e0231`：input_cmdqueue 18 passed / 0 failed；chain_live 10 passed / 0 failed（跨调用方回归绿）。
  - `rustfmt --edition 2021 --check`：pump_statics.rs / chain.rs / netcmd_pump_slots_e0210.rs / replay_playback_e0214.rs 四文件 clean；entry_cmdqueue_e0231.rs 现存 11 处 `Diff in` 均为既有无关格式差异（行 643/723/769/785/801/822/844/851/867/923/990，W6 提交既有），本窗新增行无格式差异，按要求保留无关差异。
- 未改变的计量字段：零消费 0x1f 记录 `fold_hash=0`、`local_turn_tail_fires=0`、预算草稿不变（但 `round_count` 照推）、非计量 `0x1e` 帧跳过 fold 更新、`credit_of(0)` / `round_count` / `credit_slot0` / `local_turn_tail_fires` / `save_budget_after` 全守原断言；`diagnostic_host_credit_lane_is_distinct_from_record_credit` 中诊断钩信用不写 0x1f 计量不变。
- **全量未跑（多窗口令）**：仅跑上述 `cargo check` 与定向套件，未跑 `./war3rs.ps1 test`/`build` 或 `cargo test --workspace`。

## 跳过 / 未决 / 交接
- 跳过：未投 REA、未启动或 attach 原版、未跑仿真 bench、未用视觉模型/OCR/截图、未改验收裁决与证据档、未改其他窗口在途文件；无共享文件并行编辑阻塞。
- 未决/沿留：W6 其余移交项（`0x225c` 冲销未接线、本地 0x1f provider 生产面缺、0x2258 工作负载名注记、`FUN_6f30ade0` 校验和未承载）与本窗无关，保持原状；其他模块注释中的旧式写法（如 `src/game_input/queue.rs:538`、`src/game_input/cmd_dispatch.rs:98` 的域串注记）越本窗文件认领，留给对应归属窗同步。
- 交接：本窗仅闭合 W6「未决观察点」第 1 项（fold_step 运算顺序与两旧测试、chain.rs 对应注释）。**不得把此修复记作本地开局已通**；产品正式路径仍停 `WorldInitialized`/`GAME_STATE_NONE`，无原版一致性验收结论。

