# UI 公共原语依赖整理（O-5）

## 认领与目标

- 2026-12-30 以 `436aa9449` 为基点认领架构候选 O-5 的 `fdf → glue` 两处和 `glue → render` 一处。范围为 FDF 节点浮点属性读取、帧构造虚表常量及截断省略纯核的归属迁移；保留原公开路径、函数体、常量值及调用顺序。其他 O-5 项归后续窗口。本轮不改原版行为。
- 已读取立项、证据索引、轨道、公共项目录及协作规范。工作树开工干净，主目录使用共享 target，不创建 worktree，不跑全量门。
- 复用 `fdf::tree::Node`/`Value`、既有 `node_f32_prop`、`fit_text_ellipsis` 及其私有辅助函数。字体省略纯核落 `font::ellipsis`，FDF 树读原语落 `fdf::tree`，帧构造常量落 `fdf::cframe::targets`；旧模块显式再导出。

## 证据、依赖与验收契约

- E-0001 基准 SHA-256 实测一致：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- E-0315 控件模板属性保留末声明优先、只读首值、数值解析失败返回 None 的既有语义。E-0334 MENU-EV3 Q6 的构造虚表钉 `0x6f95bcbc` 原样迁移，保留既有命名和证据边界。
- E-0331 Q11/GAMENAME-EV 的 `FUN_6f2a2540`、`FUN_6f050160/190` 与 E-0287 增补二行内容消费共同定义省略核。整串复制、空串、缓冲上限、UTF-8 边界、色码长度与三轮退位行为保持现状；advance 闭包近似及真实字形三元组适配未决沿留。无新资源/REA 依赖，无新 REA job，不运行原版。
- 验收先跑迁移前定向回归，迁移后对拍相同套件；逐函数、常量和原内联测试与基点作字节核对（仅允许文档路径、模块导入/再导出及 rustfmt 差异）。检查触及文件格式，cargo check 覆盖 lib 与 game_client。

## 开工发现与未决

- `cargo check --offline -p war3 --lib --no-default-features` 基线失败 5 处：本任务的 widgets.rs 一处 render 引用，以及 game_input/hotkey_load.rs 四处 game_hud 引用。后四处不在本轮认领范围；本轮不宣称无 render 构建已闭合。
- 当前总体仍处 P1/P2、不可完整游玩。Booty Bay 两入口走时已有定向回归；Lost Temple/DotA 正式开局缺运行期输入。本轮结构整理不改变功能验收状态。

## 实现与验证结果

- 三处迁移完成。`render::frameui::widgets` 显式再导出 `fdf::tree::node_f32_prop`；`glue::builders` 再导出 FDF 的 `TEXTFRAME_CTOR_VT`；`glue::lansession::lmjoin_sel_e0331` 再导出字体域的 `fit_text_ellipsis` 和 `ELLIPSIS`。装载带和行名字消费方改为直接引用下层单源。`font/ellipsis.rs` 为 206 行，原语义表测试随实现迁移。
- `.local/ui-primitives-o5-20261230/verify.py` 核对省略核及全部私有辅助、常量、原语义表测试、FDF 节点读器和虚表常量共 5 组文本（仅 LF 归一），全部恒等。三处反向引用已移除，三处旧路径再导出齐全。10 个触及 Rust 文件 `rustfmt --check --edition 2021 --config skip_children=true` 通过。
- `cargo check --offline -p war3 --lib --bin game_client` 通过，game_client 12 条既有警告。`cargo test --offline -p war3 --lib -- glue::lansession::lmjoin_sel_e0331::tests font::ellipsis::tests` 迁移后 2/2；迁移前原 LAN 模块同样 2/2，lib test 两次均为 6 条同族警告。
- 集成回归使用 `cargo test --offline -p war3` 逐项指定下表七个 `--test` 目标。迁移前后通过数一致，共 75 通过、0 失败、0 忽略；未改测试期望值。

  | 套件 | 迁移前/后通过 |
  |---|---:|
  | `menu_chatroom_gamename_e0331` | 4 / 4 |
  | `menu_lan_subscreen_e0331` | 19 / 19 |
  | `menu_lobby_dropdown_e0321` | 4 / 4 |
  | `menu_misc_ev3_consume2` | 11 / 11 |
  | `menu_options_widgets_e0315` | 7 / 7 |
  | `slot55_band_chain_e0287e` | 7 / 7 |
  | `slot55_loading_band_e0287b` | 23 / 23 |

- 证据复核：既有 `probe_e0331b_mapinfo_layout_stmts.py` 44/44，摘要 SHA-256 `99a18a3a75e588af1ce123117d8a7aab4a7a83b1361d9013dcc5b20c2bba1d84`；既有 `probe_e0334c_menu_ev3_misc.py` 静态字节钉 25/25。后者 `--check` 初次失败（在档 3018B CRLF，对比生成 2982B LF）；`verify_evidence.py` 仅 CRLF→LF 归一后逐字节相同，SHA-256 `b628dfe7596264878b3c79aa0a71e04d1b46eab2f0d645980f09c530fef4d110`，不改在档摘要。
- 无 render 编译复查仍失败，错误数 5→4，剩余均为上述 hotkey_load.rs 既有跨门引用；已登记 O-12，不宣称该门已绿。首轮集成命令曾带不存在的两个测试目标，Cargo 在执行前拒绝；核对实际文件名后按上表七个套件完整重跑。
- 为排除语料测试提前返回，追加 Cargo `--show-output` 复跑两次，均在依赖 `document-features` 的共享 DLL 处遭遇 LNK1104（本任务源码之前）。未终止 IDE/其他进程，未删除共享 target。`check_corpus_output.py` 从本轮成功 Cargo 日志定位四个已编译测试产物，直接执行 `--show-output`，34/34 且无 skip 输出；这是补充产物检查，不记作新一次 Cargo 通过。该环境链接问题未处理，日志为 `corpus-test-output*.log`。
- 公共项目录和 O-5 状态已回写。原版行为、字体度量接线、画面和运行期一致性未新增验收结论。日志、原文件快照和迁移核对脚本保留于 `.local/ui-primitives-o5-20261230/`。全量未跑（多窗口令）。
