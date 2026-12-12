# BRIDGE-FIX-W2：bridge 同源欠账第二棒同步窗（两套件期望＋src 注释级残迹）2026-12-12

## 目标

BRIDGE-FIX-W（2059a382）移交欠账清算第二棒：12dc7972（gameclient-string-heap，串堆迁 core，`RUNTIME_STRING_BASE=0x7000_0000` 返值形漂移）未同步的两套件期望同步＋两处 src 注释级残迹修复。基线同步性质窗：零新 REA job、零新 E-ID、零产品行为改动（套件只动测试期望；src 只动注释/文档文本）。

## 开工对账

- 同步配方现读：`.zcode/plans/bridge-fix-w-20261212.md`（前棒移交节）。
- `git log 2059a382..HEAD` 对四触及文件零触碰＝欠账未被处置；开工 HEAD 即 2059a382。
- 修复前两套件实跑红读数（`.local/bridge-fix-w2-run-cache-pre.log`／`…audit-pre.log`），与移交注记逐字一致：
  1. `battle_cache_hashtable_e0319` 17 过 1 红：`h3_scalar_four_tables_flushes_and_string_domain`＝`LoadStr("not_in_literals")` `unwrap_err()` on `Ok(Slot { kind: 6, value: 1879048192 })`（`battle_cache_hashtable_e0319.rs:608:10`）＝测试前提「串池 intern 通道未达桥」被 12dc7972 `cache_hashtable_natives.rs` `string_result` intern 臂关闭。
  2. `native_coverage_audit_e0211` 14 过 1 红：`misc_ui_flow_e0328_six_families_classification`＝armed 148≠145（`native_coverage_audit_e0211.rs:893:5`，`classified()` 活跑 `try_call` 非快照同漂移必红）。
- 基准哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。

## 逐红清单与同步依据

**① `crates/war3/tests/battle_cache_hashtable_e0319.rs`（+12/−8 含 use 行）**：

- use 行添 `RUNTIME_STRING_BASE`（原 `{NativeBridge, Slot}`）。
- 原 L601 注释「非字面量内容经 LoadStr 读回须结构化拒（串池 intern 通道未达桥）」改新契约注记（12dc7972 `string_result` intern 臂闭拒面）。
- 原 L606-613 `err2 = …unwrap_err()`＋`contains("字面量串表")` 改：`v = try_call("LoadStr",…).unwrap().value`；断言 `v == RUNTIME_STRING_BASE`（堆首 id，与修复前红读数实测值 1879048192 全等）＋`c.strings.get(v) == Some("not_in_literals")`（堆 id 读回内容）。
- 同函数 L592-596 null 串 SaveStr→`slot_s(0)` 与 L597-600 `SaveStr slot_s(999)`→「运行期串」拒**零改动**（按前棒配方：id 999 双域皆未命中，`text_arg` 拒面保留；修复前实跑已过该段证实）。

**② `crates/war3/tests/native_coverage_audit_e0211.rs`（+13/−11）**：

- doc 注记：空参口径头 146 Ok／7 ArmedReject 改 148 Ok／5 ArmedReject（三名 reject 逐名化：宿主无存档盘面三名＋`VersionSupported`＋`PreloadGenStart`）；史后追加 12dc7972 漂移段（产串三名空参产非空缺省串入 core 堆 intern `RUNTIME_STRING_BASE` 起 id，ArmedReject→ArmedOk，145→148，BRIDGE-FIX-W2 期望同步）。
- L874 行内注释 146/7/0→148/5/0。
- armed 断言 145→148＋消息补 12dc7972 段。
- reject vec 删 `I2S`/`R2S`/`R2SW`（剩五名 `PreloadGenStart`/`RemoveSaveDirectory`/`RenameSaveDirectory`/`SaveGameExists`/`VersionSupported`）＋注记「产串三名 12dc7972 起 intern 转 ArmedOk」。

**③ src 注释级残迹两处（零行为）**：

- `crates/war3/src/script_runtime/misc_ui_flow_natives/mod.rs`（+12/−11，模块头 doc）：「空参 141 Ok／7 ArmedReject／5 TableUnsupported」陈旧分类块整段更新＝148 Ok／5 ArmedReject／0 TableUnsupported＋史演进三段（R94 落臂 141→146、12-07 钟未注入 146→145、12dc7972 产串三名转 Ok 145→148）；「实现体未取证→TableUnsupported」旧 bullet（R94 后已闭）删；「运行期串堆不达桥」bullet 改串域新契约注记（字面量域优先、堆 intern 兜底；非 STRING 型槽仍拒）；宿主无存档盘面/输入未接线两 bullet 逐名化。纯 `//!` 文本。
- `crates/war3/src/script_runtime/hero_natives.rs:90-91`（+5/−2，`string_result` doc）：原「同 `cache_hashtable_natives::STR_RESULT` 先例」引用 12dc7972 已删死常量（rustdoc intra-doc 断链警级）改指现形 `cache_hashtable_natives::string_result`，并如实注记本面（GetHeroProperName）未随七族迁移、仍字面量外拒。函数体零改动。

## 验证结果

- 修复前红读数：cache 套件 17 过 1 红（EXIT=101）／audit 套件 14 过 1 红（EXIT=101），红点见上（`.local/bridge-fix-w2-run-{cache,audit}-pre.log`）。
- 同步后两套件全量：**battle_cache_hashtable_e0319 18/18 EXIT=0**＋**native_coverage_audit_e0211 15/15 EXIT=0**（`.local/bridge-fix-w2-run-{cache,audit}-post.log`）。
- 同域回归：**battle_misc_ui_flow_e0328_bridge 14/14 EXIT=0**（含 empty_args_classification 148 计数与两套件零矛盾；`.local/bridge-fix-w2-run-bridge-post.log`）。
- rustfmt 后两红点过滤复跑 1/1＋1/1 EXIT=0（17/14 filtered out；`.local/bridge-fix-w2-run-{cache,audit}-fmt.log`）。
- `cargo test -p war3 --test evidence_index_format` 6/6 EXIT=0（触及 tests 保险）。
- `cargo check -p war3 --lib` EXIT=0 零新警。
- rustfmt 触及件二跑收敛幂等（四件 sha256 双跑一致）。
- 行尾守恒：触及件 i/lf 全部；盘面 hero_natives.rs／两 tests＝纯 LF、misc_ui_flow_natives/mod.rs＝纯 CRLF（209/209）编辑前后一致；diff 全为小块注释/期望级（5/2、12/11、12/8、13/11）无整文件行尾翻转。
- 全量未跑（多窗口令 2026-12-05）。
- 测试执行通道＝本机 target 内禁执行测试 exe→`cargo test --no-run`→拷 Temp 执行（`.local/run_test_temp.sh` 同前棒配方）。

## 未决项（移交）

1. **hero_natives 串返回域未随 12dc7972 七族迁移**（本窗零行为改动，登记归其域窗裁决）：`hero_natives::string_result`（GetHeroProperName 返回串）仍「字面量外→结构化拒」，而 `cache_hashtable_natives::string_result` 等 12dc7972 已改字面量未命中入 core 堆 intern。是否属产品证据下的应迁面（GetHeroProperName 返回串域 E-0328/E-0211 增补R 内容寻址对合）待其域窗核证；注释已如实注记分歧（`hero_natives.rs:90-94`）。非红（无测试断言该面）。
2. gameclient-string-heap 窗任务书遗留未决原样沿留（GetPlayerName 读侧链尾调体 6f1ea930/6f1ea4x 未逐等）——非本窗面。

## 账目

- `crates/war3/tests/battle_cache_hashtable_e0319.rs`（期望同步，+12/−8）。
- `crates/war3/tests/native_coverage_audit_e0211.rs`（期望同步，+13/−11）。
- `crates/war3/src/script_runtime/misc_ui_flow_natives/mod.rs`（仅模块头 doc，+12/−11）。
- `crates/war3/src/script_runtime/hero_natives.rs`（仅 `string_result` doc，+5/−2）。
- `.zcode/plans/bridge-fix-w2-20261212.md`（本件，新件）。
- 零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn。
- EVIDENCE.md／TRACKS.md 不在本窗文件域（索引 token 归收班窗，R186/R189/R224 先例）。
- 他窗在途件（WSIM-W8 域 world_sim_sub/**、audio/** 四件、tests/common/native_ledger.rs、battle_wsimsub_e0231.rs、plan-sess_30216a08）零触碰零卷入。
