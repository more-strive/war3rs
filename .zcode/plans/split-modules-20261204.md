# 第二轮模块拆分（2026-12-04 下午班）

承接当日拆分系列（`1c7279c7`、`68494a90`、`ae048c23`、`259bcd30`、`dc74e6b8`、`39b90228`），继续把 `crates/war3/src` 下超过 1000 行的源文件按职责拆成目录子模块。范围是纯组织调整：不改任何行为，公开导入路径经 `pub use` 保持不变，行内单测外移为同名目录的 `tests.rs`。

## 证据 ID 与依赖

- 零新取证、零 REA job。本班不读二进制、不写行为代码；各模块文档头登记的证据 ID 及其未决项（E-0211、E-0213、E-0214、E-0216、E-0219、E-0224、E-0231、E-0247、E-0250、E-0252、E-0257、E-0298、E-0300、E-0309、E-0327、E-0328、E-0331 等）原样随代码迁移，未动。
- 基准身份：`War3.exe` SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，`Game.dll` SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，收班时点与 `docs/EVIDENCE.md` 基准表核对一致。
- 本机未启动 War3.exe，未使用任何视觉模型或 OCR。

## 实现范围

29 个源文件，39629 行拆至入口 14659 行，新增 91 个子模块，最长 859 行（非测试子模块最长 720 行）。八笔提交：

| 提交 | 范围 | 源文件（拆分前 → 入口行数） |
|---|---|---|
| `2a09cd58` | script_runtime | `player_trig_geom_natives.rs` 1226 → 230、`vm_exec.rs` 1736 → 521、`spell_natives.rs` 1145 → 902 |
| `0009c235` | world_runtime 批 A | `order_validation.rs` 1531 → 140、`motion_chain.rs` 1444 → 513、`motion_exec.rs` 1495 → 633、`harvest/mod.rs` 1026 → 709、`attack_exec/mod.rs` 1041 → 917 |
| `d655376f` | world_runtime 批 B | `attack_chain.rs` 2066 → 165、`receive_damage.rs` 1325 → 593、`motion_pathfind.rs` 1041 → 113、`spell/order_variants.rs` 1480 → 589 |
| `a432f533` | render 批一 | `terrain_geoset.rs` 1758 → 390、`terrain_cliff_band.rs` 1605 → 441 |
| `98c1809e` | glue 批一 | `w3gs.rs` 1848 → 295、`teamsetup.rs` 1073 → 950、`pageface.rs` 1036 → 925 |
| `288ca113` | glue 批二 | `evtrt.rs` 1521 → 374 |
| `588d9fe4` | render 批二 | `terrain_overlay.rs` 1152 → 118、`frameui.rs` 1136 → 321、`atlas.rs` 1127 → 444 |
| `c1655c4c` | crate 根 | `world_entry.rs` 2111 → 611、`entity_store.rs` 1412 → 654、`replay.rs` 1420 → 388、`camstate.rs` 1339 → 247、`game_hud.rs` 1254 → 646、`hudframes/slot3_events.rs` 1150 → 543、`runtime_host.rs` 1115 → 445、`tick_runtime.rs` 1016 → 842 |

拆分后 `crates/war3/src` 还有 16 个文件超过 1000 行。其中 6 个是结构沿留项：既有登记的 `jass/native_table.rs`、`framedef/attr_dispatch.rs`、`framedef/layers.rs`、`objdata.rs`、`hudframes/slot3.rs`，以及本轮登记的 `script_runtime/stream_vm.rs`（1454 行，单个 755 行 `dispatch_loop` 函数加 222 行证据文档头，按函数不可拆）。其余 10 个归属在途窗口文件面，本班不越面：菜单线六个（`menuflow/runtime.rs` 3400、`menuflow/lan_net.rs` 2549、`menuflow.rs` 2261、`menuflow/window.rs` 1553、`menuflow/assemble.rs` 1478、`menuflow/lan.rs` 1422），以及 `render/particle2.rs` 1709、`script_runtime/item_natives.rs` 1594、`world_runtime/item/shop.rs` 1493、`world_runtime/item/inventory.rs` 1067（ITEM2 域）。

## 方法

- 工具在外部工作区 `.local/split-modules-20261204/`（`split.py`、`spans.py`、`do.sh`、`warndiff.py` 等，不入仓）。规格文件按行区间引用 HEAD blob，字节级切出；覆盖检查要求原文件每一行恰好落入一个区间或显式丢弃。
- 切分与编译迭代全部在隔离树进行（`git archive HEAD` 加独立 `CARGO_TARGET_DIR`），主目录只在通过后接收成品，共享树不出现半截状态。
- 每个规格对最终文件做忽略空白的 token 流比对，并核恒等式（原文件 token = 各区间 token + 显式丢弃行 token）。允许的差异只有模块声明、再导出、`impl` 包裹、`pub(super)`、`super::super::` 路径修正和 rustfmt 逗号。
- 大 `impl` 块按原有分节注释划族，各子文件自带 `impl X { … }` 包裹，方法体保持原缩进。仅被兄弟文件访问的私有项升 `pub(super)`。
- `#[path]` 双编译模块（`vm_exec`、`tick_runtime`）的子模块用显式路径声明。`game_hud.rs` 是 CRLF blob，入口保持 CRLF，新子模块按兄弟文件用 LF。

## 验证结果

聚焦口径，全量 `./war3rs.ps1 test` 未跑。

- 隔离树：每批 `cargo check -p war3 --all-targets` 退出码 0，诊断集与 `2a09cd58` 基线逐条比对。诊断数均为 82，与基线相同；唯一差异是 `attack_chain.rs` 里 5 条既有 `unused doc comment` 警告随锚表平移到 `attack_chain/supplement_one.rs`（行号偏移吻合，不是新增）。五个自包含子模块不依赖父模块，按 unused 警告去掉了 `use super::*`。
- 已提交状态终检：隔离树按 `c1655c4c` 重置后 `cargo check -p war3 --all-targets` 退出码 0，诊断 83 条。相对基线多出的 1 条是 `tests/battle_item_e0309/remain.rs:178` 的 `variable does not need to be mutable`，出自 ITEM2 窗提交 `f5a03a80`，与本班无关。
- Token 审计：29 个规格的恒等式全部成立，差异块均属允许类。两处需单列：`hudframes/slot3_events.rs` 原有手写格式的枚举变体（rustfmt 漂移），按「rustfmt 触及文件 clean」口径格式化，17 块只涉及尾逗号与换行；`render/frameui/widgets.rs` 模块文档里两条 intra-doc 链接随迁移改为新模块路径。
- 主目录集成套件（每批提升后运行，全部退出码 0）：script_runtime 5 套 49 条；world_runtime 批 A 12 套 154 条；批 B、glue 批一与 render 批一合并 39 套 345 条（批 B 12 套 169、render 11 套 79、glue 16 套 97）；evtrt 13 套 128 条；render 批二 35 套 227 条；crate 根 58 套 557 条。
- 主目录 lib 单测全部通过，外移或所属模块的条数：`order_validation` 12、`motion_chain` 8、`motion_exec` 12、`harvest` 9、`attack_exec` 6、`teamsetup` 10、`pageface` 7、`w3gs` 14、`terrain_geoset` 14、`terrain_cliff_band` 4、`order_variants` 7、`evtrt` 28、`world_entry` 2、`game_hud` 19。每个模块树的 `#[test]` 数拆前拆后一致。
- 日志与规格留在 `.local/split-modules-20261204/`（`audit-*.log`、`iso-*.log`、`main-test-*.log`、`specs/`）；隔离树与隔离 target 已清理。

## 过程教训

- 去缩进曾剥掉多行字符串字面量续行的缩进（`terrain_cliff_band` 的测试数据），会改变字符串内容。token 审计当场拦下，工具改为按词法状态跳过字符串续行；此前提升的测试文件复核为 0 差异。
- 前缀类变换按原始行号定位，行号差一就会把前缀打到相邻行（`entity_store`、`game_hud` 各一次，均被编译或 rustfmt 解析拦下）。定位以 `fn` 所在行为准，不按文档行数推算。
- 套件清单里会混入 `tests/` 子目录的辅助模块和带 `required-features` 的目标。`render` 在默认 feature 集里，只有 `fontraster` 等非默认 feature 的目标会被 `cargo test --workspace` 跳过。
