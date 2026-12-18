# BATTLE-REALCAST-W 任务记录（2026-12-18）——battle 台账写码窗·JASS 整数字面量赋 real 位型转换消费刀＝对账核转（任务面已被 R91 消费）

## 目标

任务书：battle 台账 R87 停点盘点派刀第②件——`crates/war3/src/script_runtime/compiler.rs` 三处整数字面量赋 `real` 未做位型转换（任务书行号 `:1013–1017`／`:1378–1399`／`:1790–1798`），按 E-0211 增补K⑥ `FUN_6f7ebc30` 赋值矩阵落 IEEE754 位型转换＋新套件锁三站；纯写码窗、零 REA job。任务书条款：开工第一步对账，已被他窗消费即转对账核转窗，零可做则零行为改动收班并如实写明。

## 结论

**任务面已被消费，零行为对账收班。** 同一任务面（同证据、同三站行号）由 **R91 JASS-REALINT-W（提交 `b9335194`，2026-12-04 14:22 +0800）** 落码，R92 停点复测确认读数清零；本窗在现 HEAD 复核源码、套件在档并实跑全绿。任务书来源是 `docs/tracks/tr-battle.md` 归档行「停点盘点派刀输入（battle R87，2026-12-04，STOPMAP-W 只测窗…）」②的陈旧快照——R87 与 R91 同日，归档行未随 R91 更新，仍标「可写刀」。

## 开工对账

- fetch 后 HEAD＝origin/main＝`15b9d59d`（2026-12-18 09:04:59 +0800）。任务书「现顶 R512」已过时：R513（CMDBAR-APPLIER-EV `9abb3375`）／R514（MINIMAP-FLIP-RECON `271ce7e7`）／R515（DOTA-CINEGATE-EV30 `b7b4939f`）已先后落库；台账 HEAD blob 末节现读 R515（纯 LF、6389 行、`## R` 节 466 个），本窗拟取 R516；落库前多次重 fetch：HEAD 依次前移 `73d7c42d`（STORM-590 域）→ `18447b46`（DOTA-CINEGATE-EV20 续棒七先落库 R516）→ `44004189`（DOTA-CMDBAR-W）等——按「先落库保号、后到让号」本窗改号 **R517**；各基间 `crates/` 对 `15b9d59d` 零差异＝套件读数沿用（落库基＝本提交父提交）。
- 目标哈希核对一致：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（`testdata\WarcraftIIIFrozenThrone\`）。
- 盘面 M/?? 件均为他窗在途（audio／menu／worldrender 台账、e0213/e0224/e0288/e0294/e0331、tr-audio/tr-glue/tr-render、`probe_render_skirt22b_ev.py`、ev20h／storm590 spectrum 等），零触碰；`crates/` 与 `script_runtime/` 无他窗在途改动。
- git log：`b9335194`＝fix(jass) real←int 整数字面量三入口位型转换——STOPMAP-W R87 派刀输入 2 落码（`compiler.rs` +107／`jass_compiler_e0211.rs` +596／`game_client_script.rs`、`world_entry_script_e0231.rs` 钉值／e0211.md 消费注记／台账 R91）。

## 证据 ID 与依赖（全消费在档，零新取证）

- E-0211 增补K⑥（`FUN_6f7ebc30` Set 矩阵 `real←{4 插转换,5}`；`FUN_6f7e9510` NodeCast 发射原位 `0x17`；解释器 case `0x17`＝`FUN_6f053b90`＋槽型置 5）——R91 发射链条核读已引 raw `e0211k6-c-chain`／`e0211k-c-codegen`／`e0211j-e-interp`／`e0211s-op17`，本窗引用不重证。
- E-0250／E-0328 I2R（`FUN_6f053b90` 截断式 i32→f32）互证——R91 引用在档。
- 台账 R87（停点盘点·实现错误登记①）／R91（落码）／R92（停点复测）；`docs/evidence/e0211.md` 消费注记「2026-12-04 JASS-REALINT-W 写码修正刀——real←integer 赋值矩阵三入口落码；纯消费零新 job」（HEAD blob 第 659 行）。
- REA 依赖：无（零 REA job、零新 E-ID、零 War3.exe 启动/attach/运行期探针、零视觉判读）。

## 消费链核对（引用即闭）

1. **R91**（JASS-REALINT-W，`b9335194`）：`int_to_f32_bits`（FUN_6f053b90 自持同形——`#[path]` 零依赖双编译不能引 `softfloat`）＋`parse_rhs_expr`——目标型 KIND_REAL 且右值恰为「整数字面量＋一元负＋纯括号」完整表达式时编译期逐位折叠 `0x0c{b=5,imm=bits}`；四写入端口（局部初值／set 标量／set 数组元素〔含 real array〕／全局 `<init>`）；非字面量右值、二元表达式操作数、integer/real 原生字面量、null 矩阵零触碰。新增三测，`jass_compiler_e0211` 39/39。
2. **R92**（STOPMAP-G12-W）：已提交基线（隔离树 `git archive b9335194`）复测——读数异常 6 行/跑→0（R87「journal 实数字段位型为小整数 4 键」＝24 行清零）、subnormal due 0 行、`due=120.0` 补货定时器首现帧=4799（R87 为帧 0 误 fire）。R92 节记「R87 派刀输入全表：…2=R91 落」。
3. **后续漂移**：`dc74e6b8`（2026-12-04 16:03）把 compiler 拆成 `compiler/{lexer,expr,stmt}.rs`——任务书行号自此失效；`252e4346`（2026-12-17 15:23:58）另落实参语境（real 形参：整数字面量折叠＋非字面量 push 站 `0x17`＋共享 VM `0x17` 臂 `stream_vm.rs`／`vm_exec/interpreter.rs`）＝R91 沿留①「call 语境」部分已落（e0211.md 第 1404 行 DOTA-TAVERN-W 登记的消费侧）。

## 现 HEAD 机械复核

- 源（`grep -n parse_rhs_expr crates/war3/src/script_runtime/compiler*.rs crates/war3/src/script_runtime/compiler/*.rs`，调用站恰 5）：`compiler/expr.rs:89` 定义（`:24` `int_to_f32_bits`）；`compiler/stmt.rs:77` 局部初值／`:163` set 数组元素／`:221` set 标量；`compiler.rs:636` 全局 `<init>`；`compiler/expr.rs:572` 实参语境。
- 套件在档 `crates/war3/tests/jass_compiler_e0211.rs`：`real_assignment_int_literal_three_entries_emission_and_run`（:2097）／`real_assignment_int_literal_negative_and_precision_boundaries`（:2281）／`corpus_effective_melee_real_constants_and_events`（:2407）／`integer_expression_argument_to_real_uses_truncating_cast`（:2044）。

## 实现范围

零行为：`crates/` 零触碰、零新套件（三站已由 R91 新测试锁定）。文档增量三件：本任务记录新件；battle 台账 R517 对账节；`docs/tracks/tr-battle.md` 第 310 行归档行②由「可写刀」改记「已闭」（消除陈旧派工源；事实保留，仅去「可写刀」标签）。EVIDENCE.md／TRACKS.md 零触碰。

## 验证结果（实际输出）

定向套件（现 HEAD `15b9d59d`；命令 `cargo test --workspace --test jass_compiler_e0211`；日志 `.local/battle-realcast-w/test-jass-compiler-e0211.log`）：

```
   Compiling war3 v0.1.0 (D:\code\GameCode\war3rs\crates\war3)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 8.38s
test integer_expression_argument_to_real_uses_truncating_cast ... ok
test real_assignment_int_literal_three_entries_emission_and_run ... ok
test real_assignment_int_literal_negative_and_precision_boundaries ... ok
test corpus_effective_melee_real_constants_and_events ... ok
test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s
EXIT=0
```

- STOPMAP 停点套件未重跑（本窗零改动；R92 已在提交基线复测清零，引用）。
- 全量未跑（多窗口令；零行为刀不适用）；cargo check 不适用（零源码改动）。

## 未决项

本刀面零未决。沿留（均非本刀面，原样）：

- R91 沿留①余量：return／二元语境的非常量 int→real 隐式转换是否仍需落码——本窗未核（call 语境已由 `252e4346` 落）；归指令格式属主窗。
- R91 沿留②：`FUN_6f7e87b0` 插体未转录（K⑥ §7③）——取证窗。
- R91 沿留③：blizzard.j 负整→real 两处源行未逐条指认（informational）。
- R87 派刀输入③（`GetPlayerController` 读序缺省待裁决）／④（登记面文案）原样沿留。

## 账目

- `.zcode/plans/battle-realcast-w-20261218.md`（本件，新）。
- `.zcode/plans/battle-parity-ledger.md`（R517 对账节尾追加；BLOBFILE 自落位前一刻 HEAD blob 纯 LF 构造，显式 `--base`）。
- `docs/tracks/tr-battle.md`（第 310 行归档行②闭合注记；同法构造）。
- 工作件 `.local/battle-realcast-w/`（脚本、日志、blob 构造件）不入仓。

## 调度侧注记

本任务书由 tr-battle 归档行的陈旧「可写刀」标签派生（R87 当日 R91 即落码）。本窗已把该行②改为「已闭」，后续请勿再按此行派工；派工前对「可写刀」标签行核台账与 git log（本条即「任务书范围可能已被并行窗消费」形态）。
