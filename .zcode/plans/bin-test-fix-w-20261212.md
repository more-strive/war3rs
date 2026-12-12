# BIN-TEST-FIX-W 任务记录（2026-12-12）

## 目标

PHASE-REG-W（20b007a6）移交欠账补偿：bin `game_client` cfg(test) 编译红一行修复——E0425 cannot find value `USAGE`，产品面零红已证，仅 test 块受影响。零产品行为改动、零新 REA job、零新 E-ID。

## 红因（现读为准）

- e18adccc 重构删了 main.rs 顶层 `use self::cli::{...}` 中的 `USAGE` 项，而 test 块 `exit_code_table_is_structured`（main.rs:679）留引 `assert!(USAGE.contains("Exit codes"))`。
- test 块 `use super::*` 只传播父模块现存导入绑定；`USAGE` 从顶层 use 移除后即失引。
- 开工对账实跑：`cargo test -p war3 --bin game_client --no-run` → `main.rs:679:17 E0425 cannot find value USAGE in this scope`，1 error，rustc 修复建议即模块内导入。
- `git log 20b007a6..HEAD -- crates/war3/src/bin/`＝空（含 main.rs），欠账自移交起未处置，与移交记录一致。

## 修法（PHASE-REG-W 在档首选：test 模块内 use 导入，最小面）

`main.rs` mod tests 内新增一行 `use super::cli::USAGE;`（cli.rs:12 `pub(super) const USAGE`，对本 bin 根可见，子模块可达）。
- 初排 `use super::*;` 之后被 rustfmt --check 红出（命名导入须排在 glob 前），交换两行顺序后幂等。
- 使用正身：USAGE 断言在 `tests::exit_code_table_is_structured`（退出码结构化失败面回归锚）。

## ④普查结论（同类缺引）

test 块（main.rs:576-681 全读）引用符号逐一核对：`Args`（顶层 use 101 行在位）、`print_ignored_args`(:396)、`jass_gate_from_source`(:182)、`jass_gate_effective`(:209)、`install_root_missing`(:368)、`EXIT_OK..EXIT_WORLD` 七常量(:128-134)——全部在位。**唯一缺引＝USAGE**，无同类缺引需一并修。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 基线核验：动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；哨兵 clean。
- 修复前红读数：E0425（见上）。
- 修复后（终态含 rustfmt 行序调整，重编译重跑）：
  - `cargo test -p war3 --bin game_client --no-run` EXIT=0（2.50s；5 warnings 全为 session_hud.rs 既有 dead_code 面，非本刀引入，零触碰）。
  - 测试 exe（target\debug\build\war3/cc3e0758b5cb1c09\out\，按通道硬约束拷 %LOCALAPPDATA%\Temp\bin-test-fix-w-20261212\、cwd=项目根）实跑：**9 passed 0 failed**＝`tests::exit_code_table_is_structured`（修红面）＋`phase::tests::window_source_reuses_handle_or_creates`（PHASE-REG-W 随红顺延执行欠账，本窗闭环）＋cli/phase/windowed/headless 各模块既有单测全绿。
  - `cargo check -p war3 --lib` EXIT=0（8.18s）；`cargo check -p war3 --bin game_client` EXIT=0（1.14s）。
  - `rustfmt --check main.rs` EXIT=0 幂等（rustc 1.100.0 工具链 D:/c-migrated 口径）。
  - 行尾守恒：终态 worktree 全 LF（bare_LF=682，CRLF=0／bare_CR=0），`ls-files --eol` i/lf w/lf 保持；diff＝1 insertion 零删除。
- 多窗并行域（menuflow/e0341/evidence 系等 M 件）零触碰零卷入。

## 账目

- `crates/war3/src/bin/game_client/main.rs`：+1 行（mod tests 内 `use super::cli::USAGE;`）。
- `.zcode/plans/bin-test-fix-w-20261212.md`：本任务记录新件（LF）。
- 日志留 `.local/bin-test-fix-w-20261212/`（red-before/build-after/build-final/test-run/check-lib/check-bin/fmt-check），可再生成，不入仓。

## 未决项

- 零新增未决。移交欠账 3（e18adccc ③运行期实跑验收 drive_dota.py 配方与倒计时 UI/装载屏呈现面）不在本窗范围，按其记录「交接」节原样接转。
