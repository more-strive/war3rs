# BRIDGE-FIX-W：bridge 测试期望同步窗（12dc7972 串堆返值形漂移欠账清算）2026-12-12

## 目标

AUDIO-W6（c9cf43e5）移交欠账清算：同步 12dc7972（render: split lightning strip and wire runtime fixes 内 gameclient-string-heap 面）运行期串堆 0x70000000 返值形漂移未同步的三 bridge 套件期望＝`math_and_string_bridge`／`world_aux_bridge`／`empty_args_classification`（三者为 `crates/war3/tests/battle_misc_ui_flow_e0328_bridge.rs` 内 `#[test]`，AUDIO-W6 提交信息「bridge 其余 3 测红」按测计）。基线同步性质窗：零新 REA job、零新 E-ID、零产品行为改动（只动测试期望与注记）。

## 漂移契约语义（12dc7972 现读定谳；开工对账第一动作已核）

**源段**（git show 12dc7972 现读）：

- `stream_vm.rs`：`RUNTIME_STRING_BASE=0x7000_0000`（现文 L497）；`NativeBridge` 新增必选法 `intern_string`／`runtime_string_text`；`VmSession` 卸 `strings` 字段（构造点 5 处随减）；`StringHeap` 宿主迁 `TickExecCore`（进程单例 `DAT_6fbb8748` 同形）＋derive Debug；拼接 0x20 臂改走桥 intern。
- `tick_exec.rs`：`TickExecCore` 新增 `pub strings: StringHeap`＋`pub(crate) player_names`。
- `tick_exec/native.rs`：桥两法实现（`self.strings.intern/get`）。
- `tick_exec/runtime.rs`＋`boolexpr_eval.rs`：`TickExecDomain`/`CoreRealm` 卸 `strings`（族1 活核换入换出舞步随减；`string_text` 读 core 堆）。
- 七族串门双域化：`misc_ui_flow_natives`（out_string/text_arg）、`cache_hashtable_natives`（string_result/text_arg/ht_load_scalar/gc_get）、`camera_fog_natives`、`doodad_audio_natives`、`player_trig_geom_natives`、`quest_board_natives`、`unit_attrs_natives`——`text_arg` 添 core 堆读兜底；`string_result`/`out_string` 添堆 intern 兜底且签名 `&TickExecCore`→`&mut`；死常量 `STR_RESULT`×4／`STR_OUT_UNREACHABLE`×1 删除。

**契约变化**：产串 native（`out_string`/`string_result` 用户）从「非字面量内容→结构化拒（`STR_OUT_UNREACHABLE`＝『产出串不在字面量表』／`STR_RESULT`＝『native 返回串不在字面量串表』）」变为「字面量域优先、未命中入 core 堆取 `RUNTIME_STRING_BASE` 起 id（首条＝0x70000000＝1879048192，Slot{kind:6 STRING}）」；串实参读侧双域可读（`text_arg` 堆域兜底；非 STRING 型槽仍 `STR_UNREACHABLE`『…运行期串堆…』拒＝消息保留未变）。受影响面＝misc_ui_flow 产串五名（I2S/R2S/R2SW/SubString/StringCase）＋GetObjectName＋cache_hashtable `LoadStr`/`GetStored*` 族＋其余五族串门。

**对账**：`git log 12dc7972..HEAD` 对该测试文件零触碰＝欠账未被任何后继窗处置；c9cf43e5 提交信息移交注记在档；该漂移窗任务书 `.zcode/plans/gameclient-string-heap-20261211.md` 在档（纯消费零新证口径）。

## 逐红清单与同步依据（修复前实跑红读数＝`.local/bridge-fix-w-run1.log`）

bridge 文件 14 测＝11 过 3 红（其余 11 测零漂移）：

1. **math_and_string_bridge**：`I2S 应结构化拒，实得 Slot { kind: 6, value: 1879048192 }`（L1418 经 `err` 助手 L54 panic）。
   同步＝产串首验改 `call`＋断言 `== RUNTIME_STRING_BASE`＋`core.strings.get(v)==Some("5")`（堆内容读回）；后续字面量命中断言（ids 1..11）零改动（字面量域优先未变）。依据＝12dc7972 `misc_ui_flow_natives/math_str.rs` 头注（产串五名改 E-0211 增补R 内容寻址）＋`mod.rs` `out_string` intern 臂 diff。
2. **world_aux_bridge**：`GetObjectName 应结构化拒，实得 Slot { kind: 6, value: 1879048192 }`（L563）。
   同步＝`err` 改 `call`＋断言 `== RUNTIME_STRING_BASE`＋`core.strings.get(v)==Some("Paladin")`；null→0／字面量命中 2／3 断言零改动。依据＝12dc7972 `misc_ui_flow_natives/world_aux.rs` GetObjectName 臂走 `out_string` intern 臂（E-0328 §3.4 查名面不动只通返回通道——该漂移窗任务书自述）。
3. **empty_args_classification**：`assertion left == right failed: …145 名空参 ArmedOk…left: 148 right: 145`（L1537，红态 reject vec 断言未及执行）。
   同步＝计数 145→148＋reject vec 删 `I2S`/`R2S`/`R2SW`（产串三名空参产非空缺省串→堆 intern→ArmedOk）＋断言注记两处更新＋节头注释 141 Ok／7 ArmedReject／5 TableUnsupported→148／5／0。依据＝12dc7972 `out_string` intern 臂（`mod.rs` diff）。
4. `use` 行添 `RUNTIME_STRING_BASE`（L12）。

红态下三测 panic 点后段断言（此前未执行到的尾部）经 run2 全量复跑证实零隐藏漂移。

## 同域回归（script_runtime/bridge 系批量实跑；`.local/bridge-fix-w-reg-*.log`）

**绿 8 套件**：battle_misc_ui_flow_e0328 35/35、battle_event_payload_e0328 2/2、battle_doodad_audio_e0324 4/4、battle_unit_attrs_e0318 7/7、battle_player_trig_geom_e0327 7/7、jass_tick_exec_e0211_e0231 40/40、tick_runtime_e0231 33/33、battle_state_e0211_e0231 11/11。＝本窗零回归。

**红 2 套件＝12dc7972 同源继承红（非本窗引入；文件不在本窗圈定域，登记移交）**：

- `battle_cache_hashtable_e0319` 17 过 1 红：`h3_scalar_four_tables_flushes_and_string_domain`＝`LoadStr("not_in_literals")` `unwrap_err()` on `Ok(Slot { kind: 6, value: 1879048192 })`（`battle_cache_hashtable_e0319.rs:608`）——测试前提注释「串池 intern 通道未达桥」恰被 12dc7972 `cache_hashtable_natives.rs` `string_result` intern 臂关闭。
- `native_coverage_audit_e0211` 14 过 1 红：`misc_ui_flow_e0328_six_families_classification`＝armed 148≠145（`native_coverage_audit_e0211.rs:893`）＋reject vec 含产串三名（L900-913）——`classified()` 为活跑 `try_call` 非快照，同漂移必红。

## 未决项（移交）

1. `battle_cache_hashtable_e0319.rs` 期望同步（同性质纯期望级）：`h3_scalar…` L604-612 期望改 `LoadStr` 非字面量内容 `== RUNTIME_STRING_BASE`＋`strings.get` 读回 `"not_in_literals"`；L600 注释前提改新契约；同套件 L597-599 `SaveStr` `s(999)`→「运行期串」拒不受影响（text_arg 非串型槽拒面保留）。归其域窗。
2. `native_coverage_audit_e0211.rs` 期望同步：L893 armed 145→148；L900-913 reject vec 删产串三名＋注记更新；L817-835／L873 doc 注记（146→145 史后追加 12dc7972 漂移行）。归其域窗。
3. src 注释级残迹（`crates/war3/src/` 本窗零触碰，登记归 E-0328/script_runtime 域窗）：`misc_ui_flow_natives/mod.rs:20-27` 模块头「空参 141 Ok／7 ArmedReject／5 TableUnsupported＋运行期串堆不达桥（→ArmedReject）：产串三名」陈旧；`hero_natives.rs:91` 引用已删 const 名 `cache_hashtable_natives::STR_RESULT`（rustdoc intra-doc 断链警级，cargo check 不红）。
4. gameclient-string-heap 窗任务书遗留未决原样（GetPlayerName 读侧链尾调体 6f1ea930/6f1ea4x 未逐等）——非本窗面原样沿留。

## 验证结果

- 修复前红读数：bridge 文件 11 过 3 红（run1，EXIT=101，红详情见上）。
- 同步后：bridge 文件全量 **14/14 EXIT=0**（run2）；rustfmt 后三测过滤复跑 **3/3 EXIT=0**（run3，11 filtered out）。
- 同域回归批 10 套件实跑：8 绿＋2 继承红（读数见上节；继承红红点与本窗触及件零交集，本窗改动为纯测试期望不触产品路径）。
- `cargo check -p war3 --lib` EXIT=0。
- rustfmt 触及件二跑收敛幂等（sha256 双跑一致）；行尾守恒＝触及件纯 LF（`git ls-files --eol`＝i/lf w/lf 前后一致）。
- 全量未跑（多窗口令 2026-12-05）。
- 基准哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。

## 账目

- `crates/war3/tests/battle_misc_ui_flow_e0328_bridge.rs`（唯一触及件，+21/−14 含 rustfmt 归位）。
- `.zcode/plans/bridge-fix-w-20261212.md`（本件，新件）。
- 零 `crates/war3/src/` 触碰、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn。
- EVIDENCE.md／TRACKS.md 不在本窗文件域（索引 token 归收班窗，R186/R189/R224 先例）。
- 他窗在途件（WSIM-W8 域、MENU-EV20 域、PROBE-E0247-W 域、audio/**、tick_exec 系、tests/common/native_ledger.rs 等 M 件）零触碰零卷入。
- 测试执行通道＝本机 target 内禁执行测试 exe（CreateProcess 拒）→ `cargo test --no-run` → 拷用户 Temp 执行（`.local/run_test_temp.sh` 同配方；构建日志 `.local/bridge-fix-w-build*.json/.log`、运行读数 `.local/bridge-fix-w-run*.log`）。
