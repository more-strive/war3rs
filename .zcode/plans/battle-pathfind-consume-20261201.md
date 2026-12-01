# B8-W 窗任务记录：E-0250 增补七「落码契约」C24..C27 消费（2026-12-01）

## 1. 目标与边界

- **窗口身份**：B8-W 写码窗（纯消费，零 REA job、零 War3.exe 启动、零 attach）。
- **开工三核对**：
  - `HEAD = origin/main = 38e59e60118321c4fdc553c1075fb1d214ba9011`（工作树干净）；
  - `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；
  - `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
  - 注：开工时 `main` 已包含 R42（`81e2e6dd`，E-0250 增补八 C28..C32，勘正候选 37..40），晚于派工书引用基线 `dfc5bccd`。本窗严守 C24..C27 写码范围，不越界消费 C28..C32，但在代码注记与字段命名/阈值上对齐已落 main 的 asm 事实（如 `DAT_6fbb81d8 = 1.0`；`[C+0x9c]`/`[P+0x90]` 增补八语义勘正注记；`FUN_6f0f6940` 与足迹 `[rec+0xcc]` 仍保持显式 `Unsupported` 留待 C28..C32 消费窗）。
- **消费范围（仅认 C24..C27）**：
  1. **C25 格网与单格通行**：768×384 格对象（4 字节/格，低 24 位覆盖链表头 `0xffffff`=空，高字节标签 `0x01`/`0x02`）；`cell_passable` 按 `FUN_6f0f5100` 逐位实现 `(val & mask) & 0xff000000 != 0 → 阻`，低 24 位 `== 0xffffff → 放行`，否则显式遍历覆盖链 `[grid+0x78]`（并暴露覆盖链检查接口）。
  2. **C26 A\* 四体整数内核**：`octile_h`（正交 15 / 对角 21，精确镜像 `FUN_6f0f7170` 直线与定点细化两支）、36 字节等价节点 `{x, y, key, g, h, parent}`、`f = g + h` 1-based 最小堆扩展与松弛（`FUN_6f0f7170`/`6f0f6c20`/`6f0f7ec0`/`6f0f7ff0`/`6f0f5460`/`6f0f6cc0`/`6f0f4390`/`6f0f4520`）、预算 `[pf+0x68] = C+0x84 & 0xffff`（缺省 `0x2bc = 700`）与预算耗尽回退最佳节点。
  3. **C27 上下文初值与重算节流**：CLrPath 复位初值（`FUN_6f1127b0`：mask/budget/flags=0x200000/idx=-1/0x19002bc→懒建 0x138802bc）、CPoPos 哨兵（`FUN_6f10b490`：`-128000.5` = `0xc7fa0040`）、移动类型调度表 16×0x70 静态零表与 `FUN_6f114a60` 门接口、`FUN_6f115060` 重算节流槽接口。
  4. **C24 瞄点来源接口**：定义路径层输出 A/B 航点数组结构，供 `motion_walk.rs` 消费；默认不装网格时沿用「下单目标」回退接口（零破坏既有 R40 单测与 `melee_parity_e2e_b8`）；装有网格时按 A/B 航点切瞄点绕障。
  5. **放置链单位支**：仅落已证 `0x2c` 延迟条目记录环（`[0x6fbc6740]`/`0x6fbc6850`）与距离谓词 `FUN_6f11b550`；搜索核 `FUN_6f0f6940` 与足迹数据 `[rec+0xcc]` 保持显式 `Unsupported` 不猜。

## 2. 证据 ID 与资源/REA 依赖

- **主证据**：`E-0250`（`docs/evidence/e0250.md` 增补六 C18/C23、增补七 事实 AN..AR / 勘正候选 34..36 / 落码契约 C24..C27；并核对增补八 勘正候选 37..40）。
- **摘要与探针（在库，零新 REA job）**：
  - `evidence/summaries/e0250i-pathev-emu.txt`（sha256 `98a34208…020d`；`probe_e0250i_pathev_emu.py`，octile 钉值与直行/绕障/穿障三场景真字节父链向量）；
  - `evidence/summaries/e0250i-pathev-asm.txt`（sha256 `426439f8…1eec`；调度表/复位/节流/0x2c 延迟条目与谓词 `FUN_6f11b550` 汇编）；
  - `evidence/summaries/e0250h-walk-asm.txt`（A\* 四体 `FUN_6f0f7170`/`6f0f6c20`/`6f0f7ec0`/`6f0f7ff0`/`6f0f5460`/`6f0f6cc0`/`6f0f4390`/`6f0f4250`/`6f0f4520` 与 `FUN_6f0f5100` 完整汇编）；
  - `.zcode/plans/battle-parity-ledger.md` R40–R42。

## 3. 实现范围与文件面

- 新增源码：`crates/war3/src/world_runtime/motion_pathfind.rs`（若超 500 行则拆子模块 `motion_pathfind/`）；
- 修改源码：
  - `crates/war3/src/world_runtime.rs`（新增 `pub mod motion_pathfind;`）；
  - `crates/war3/src/world_runtime/motion_walk_step.rs`（仅开放 `step_record_with_aim` 供 `motion_walk.rs` 传入 C24 瞄点，不改既有 C18 步进公式）；
  - `crates/war3/src/world_runtime/motion_walk.rs`（开放 `PathGrid` 挂接与 `WaypointPath` A/B 航点瞄点供给接口；无网格时逐位沿用既有回退）；
- 新增测试：`crates/war3/tests/motion_pathfind_e0250.rs`（先写测试后写行为码，期望值机械解析自 `e0250i-pathev-emu.txt`）；
- 不碰清单：`motion_exec.rs`、`world_entry.rs`、`attack_*.rs`、`render/`、`menuflow/`、`glue/`；
- 账目文档：`docs/evidence/e0250.md`（认领块＋消费注记八）、`docs/EVIDENCE.md`（E-0250 开发列）、`.zcode/plans/battle-parity-ledger.md`（R43）、`docs/TRACKS.md`（TR-BATTLE）。

## 4. 未决项与红线登记

- 搜索核 `FUN_6f0f6940` 与足迹数据 `[rec+0xcc]` 在本刀保持显式 `Unsupported`（已在 R42 增补八 C28/C29 静态闭合，留待下一消费窗统一消费 C28..C32）；
- 禁止用真图运行期猜测值填充调度表或 `[P+0x90]`；
- 查询对象 B (`[mgr+0x250]`) 真图距离场态与 `FUN_6f10f060` 距离查询以显式接口供给（他机 2 项未决之一）；
- `slot_cat > 0`（`FUN_6f0f8110`/`8240`/`8370` 大碰撞半径 8 邻扩展）留显式边界，本刀 A\* 内核覆盖已证 `slot_cat == 0`（`FUN_6f0f7ff0` + `FUN_6f0f5460`）；
- **中间航点推进阈 `min(radius, 0.5)` 为工程承载（非引擎值）**：引擎航点推进体 `FUN_6f112230`→`FUN_6f1123b0`→`FUN_6f1137c0`/`FUN_6f112890` 汇编在库但尚未立成契约与向量；`motion_walk.rs::advance` 用 `min(radius, 0.5)` 驱动 `WaypointPath::advance_for_position` 仅作 C24 接口的工程承载，待后续取证立契替换；
- **预算耗尽回退支无真字节向量**：`FUN_6f0f4860` (`0x6f0f4902..0x6f0f4930`) 对 `best_node != start` 调 `FUN_6f0f4520` 沿父链压入多点（以最佳节点格心替换 `A[0]`），增补六 事实AI 简述「取最佳节点格心再压入」对应此调用形；产品按汇编实现，尚缺 `uc_emu32` 预算耗尽真字节向量对拍。

## 5. 验证结果

- **先写测试后写行为码（先红后绿）**：
  - 首跑 `motion_pathfind_e0250` 7/9 通过，场景 B/C 全部 `(cell, g, h)` 命中但节点下标差 1（`324 vs 323`、`133 vs 132`）；盘面只读复核 `FUN_6f0f4b50`（入堆 `new.f <= parent.f` 上滤）与 `FUN_6f0f49a0`（出堆 `right.f <= left.f` 选右子）后修正，复跑 **9/9 通过（0.00s）**，三场景全部 `(idx, cell, key, g, h, parent)` 及 `f7ec0`/`f5100` 计数 100% 逐位吻合 `e0250i-pathev-emu.txt`。
- **定向回归（主目录）**：12 套全绿——`motion_pathfind_e0250` 9/0、`motion_walk_e0250` 8/0、`motion_wire_e0250` 6/0、`motion_mapdomain_e0250` 11/0、`motion_chain_e0250` 3/0、`motion_truth_e0250` 19/0、`motion_g_e0284` 10/0、`unit_cmdexec_e0250` 6/0、`melee_parity_e2e_b8` 4/0、`evidence_index_format` 5/0、`movement_pathing_e0212` 6/0、`pathing_e0212_e0210` 7/0。
- **格式与检查**：`rustfmt --edition 2021` 单文件格式化＋纯 LF 字节校验；`cargo check --workspace --all-targets` 通过（本窗新增/修改文件零告警）。
- **正式全量门（隔离树）**：因他窗（`worldrender-w13-zbounds-consume-20261201`）在主目录 `crates/war3/src/render/` 在途写码，按协作纪律以 `git archive 38e59e60`＋仅叠加本窗 7 文件＋`testdata` Junction 于 `.local/b8w-iso/` 独立验证（验后已卸载 Junction 并移除隔离树），日志留存 `.local/battle-pathfind-consume-20261201/`：
  - `cargo test --workspace --no-run`：1 轮 `EXIT=0`（无 LNK1104）；
  - `./war3rs.ps1 test`（默认 feature=`render`）：**`EXIT=0`，321 块，3233 passed / 0 failed / 0 ignored / 0 SKIP_ENV**（对比基线 `dfc5bccd` 319 块 3221/0/0＋M10 +1 块 +3＋本窗 +1 块 +9）；
  - `./war3rs.ps1 build`：**`EXIT=0`**（release 1m 11s）。
- 零 War3.exe 启动、零 attach、零 REA job。
