# 规范一致性重构班台账 2026-11-14（按 PROJECT.md「Rust 文件组织与代码顺序」修改已有开发）

## 目标

用户令：现在没有窗口在开发；按项目开发规范（docs/PROJECT.md「Rust 文件组织与代码顺序」，2026-11-14 收编立档 b98a3ba7）修改已有开发代码。纯工程面重构（零行为变更、零新取证、不伪造行为证据）。

## 证据 ID / 资源依赖

纯消费工程面：无新 REA job；各文件保留原有证据链头注（//! E-xxx 段全量随迁，不改写）。验证只认 `./war3rs.ps1 test`/`cargo test --workspace` 实际输出+拆分前后红集恒等。

## 审计结论（五路只读侦查汇总，2026-11-14）

**保留（例外条款成立：单一证据/数据域、分段命名清楚、测试外置可控）：**
jass.rs 3652（NATIVE_TABLE 一表 3074 行）/framedef.rs 2908（六面常量表 86%）/glue/cases.rs 2362（规范点名例外）/glue/bnet.rs 1647（88% 静态表）/save.rs 1412（202 常量单存档链）/assetreg.rs 1381（弱 A，§⑧ 对象模型 23% 可选后拆）/fdf/fields.rs 1077（540 行主表）/glue/gameover.rs 1024（嵌套 mod 分段）+500-999 带全部 A/W（26 A/6 W）。

**拆分队列（混合职责或表+行为混装）：**
| # | 文件 | 行数 | 分类 | 拆分边界 |
|---|---|---|---|---|
| 1 | mapload.rs | 1663 | C | 内联 mod 提升：loadchain/w3e_engine/loadchain_flow(+其测试)→同名文件，路径零变 |
| 2 | fdf/registry.rs | 1430 | C | variant_targets/factory_targets 内联 mod 提升 |
| 3 | glue/ctrlrt.rs | 1147 | C | 六内联 mod（targets/domain_a/domain_b/tex/rows/observer）提升+tests 外移 |
| 4 | objdata.rs | 1092 | C | §⑦ 内嵌 w3u 解析器（~250 行）→objdata/w3u.rs |
| 5 | hudframes.rs | 2063 | C偏B | {frames(表)/slot3(case+运行期)/cgameui(E-0193 面)} |
| 6 | game_hud.rs | 1089 | B | {context/bind/first_frame(+merge,count)/dynamic}，src 零引用 |
| 7 | fdf/slot55.rs | 1346 | C | {tables(三屏表+loading_targets)/bind(绑定机制)/skin(SkinRegistry)} |
| 8 | glue/screenmgr.rs | 1248 | C | {screens(屏域算术表)/build/route} |
| 9 | mpq/chain.rs | 1066 | C | {open/reopen/close+read} impl 分文件 |
| 10 | glue/evtrt.rs | 1542 | B | {targets 提升/runtime(注册→fire)/kbdnav(键盘导航 impl②)+tests 外移} |
| 11 | netcmd.rs | 1604 | B | {tables/wire/stream/sendpaths/pump(+pump_statics)} |
| 12 | render/frameui.rs | 1751 | B | {text/border/layout/walk/batch/pipeline} |
| 13 | font.rs | 2139 | B | {markup(解析器+行内 tests)/gdi_consumers(E-0128 面)}，主文件留装载序+FontFlags |
| 14 | prefs.rs | 1890 | B | {table/runtime/apply}，合并被割裂的两段 impl RuntimePreferences |
| 15 | fdf/cframe.rs | 1306 | B | {targets 提升/arena/build/gateways(+residual)} |
| 16 | game_session.rs | 1191 | B | {load/objdata_model/command/replay_hook} |
| 17 | dialog.rs | 1840 | C | 轻拆：observer(第十六面)+netcmd 静态表出栈，注册表主体留 |
| 18 | window/pump.rs | 965 | B | 泵循环/预滤/UI 键路由/投递基体四段 |
| 19 | devchain.rs | 789 | B | 链锚表/后端枚举/匹配纯函数三簇 |

**沿留（边界登记不拆）：** bin/menu_preview.rs 1602（bin 工程胶水；黑盒 CLI 逐字节等价约束，preview_pack_e0216 消费；后续新增职责先入子目录）；assetreg §⑧、fields 三段、gameover settle/grd（超阈值再拆）；500-999 W 类（loader/dispatch/camstate/loadsrc/slk 收益低）。

## 拆分不变式（每刀硬门）

1. 公共路径零变：`crate::X::项` 经子模块+`pub use` 保持（glob 冲突时逐项）。
2. 行为零变：只做代码搬家+use/可见性胶水；不改逻辑/常量值/测试断言。
3. 每刀后 `cargo check -p war3 --all-targets` 零新错+触及模块定向测试绿；收刀 rustfmt 触及文件。
4. 终验：全量 `cargo test --workspace --no-fail-fast` 红集与基线恒等（基线含已知白名单：baseline_corpus_audit_e0130 33≠36 语料漂移）。

## 进度

- [x] 规范立档收编（b98a3ba7，三文件）
- [x] 基线全量 no-fail-fast：红集={baseline_corpus_audit_e0130（33≠36 语料漂移白名单）, render_e0135×3（本机无 WARP 白名单）}，145 ok/2 FAILED 套件
- [x] 拆分 18 刀全落库+objdata 改判沿留：mapload 1f845b96/registry 132d7a47/ctrlrt 4a123550/hudframes ed1c404e/game_hud eb89f010/slot55 9438db7a/screenmgr 34f07cd3/chain 571e1b5e/evtrt d8c3e325/netcmd 13fae04a/frameui 13a5fa4b/font ab024afa/prefs 00c84005/cframe 3ea3ccd3/game_session 3cef2fd2/dialog 378e013c/pump 584a3fad/devchain 45507d69/漏提交单行 a1bb1c71
- [x] docs/CODE_AUDIT.md 审计档
- [x] 终验全量红集恒等复验（见下）

## 终验

- 每刀硬门兑现：cargo check 零错+12 警告=基线族恒等+触及面定向套件全绿+rustfmt 触及文件 clean（cargo fmt --check 过）。
- 收尾全量 `cargo test --workspace --no-fail-fast`：红集与基线恒等（e0130+render_e0135×3，零新红）——输出 /d/Temp/war3rs-final-full.log。
- evidence_index_format 复验含于全量（规范提交 b98a3ba7 预告项兑现）。

## 续班（2026-11-14 同日，用户令「jass/cases 还是很多继续拆」）

- [x] 刀 20 jass.rs 3652→35（e4ca83a9）：targets/vm/trigger/compiler/dispatch_node 提升+native_table.rs 3186=单表例外正身（名序 binary_search 单源不拆）。
- [x] 刀 21 glue/cases.rs 2362→147（b0d881a1）：八屏/事件域子模块；外部 160 项引用面路径零变；15 消费套件+lib 全绿。
- [x] 续班终验全量 no-fail-fast 红集与基线恒等（/d/Temp/war3rs-final2-full.log）。
- 事故一例=cases 拆分驱动首版域边界预计算被前切位移打爆（根未写坏，懒计算版重跑一次过）——与刀 8 promote/range 顺序教训同族，已固化「内容锚懒计算」为驱动标准形。

## 二续班（2026-11-14 同日，用户令「还有需要拆的吗」）

- [x] 刀 22 framedef 2908→61（1b42aa2e：layers/attr_dispatch/attr_names 三面）
- [x] 刀 23 bnet 1647→61（c9bba46f：classes/cases/semantics+tests）
- [x] 刀 24 save 1412→51（f54ff9c1：anchors/format/read/write）
- [x] 刀 25 assetreg 1381→893（055e9802：host/semantics；根=§①-⑦c 静态契约）
- [x] 刀 26 fields 1077→68（704e642b：masks/rcstring/convert）
- [x] 刀 27 gameover 1024→780（5905f7d5：tests 外移）
- [x] 刀 28 dialog 1681→51（381c9ebb：registry/verify/jass_binding/assembly 全拆）
- **>1000 行 src 文件清零**（例外正身：native_table/attr_dispatch/layers 等单表或一体域文件，阈值在 CODE_AUDIT.md）
- [x] 二续班终验=冻结 worktree（HEAD=381c9ebb+testdata Junction+独立 CARGO_TARGET_DIR）全量 no-fail-fast 红集与基线恒等——主树同期有并行取证/写码窗在途（plan-gamehost/plan-world-run+E-0229/E-0211j/E-0231 job 与 objdata/gpu_ui/render mod 编辑中），主树全量不可得干净口径，冻结树单变量收口（COLLABORATION 既有配方）。
- 事故二例（驱动锚生命周期）：dialog 刀域序先切 assembly 毁 jass 终点锚+assembly 终点吞根尾接线块——均根未写坏原地重跑（预定位+按位自下而上切+以根内 wiring 注记为终点锚）。

## 未决项（移交后续窗口）

- objdata.rs 拆分前置=重构 tests/objdata_e0229.rs 的 #[path] 双编译 harness（拆分方案已备：§⑦ w3u 解析器 640-926 → objdata/w3u.rs+re-export，见刀 4 回滚记录）。
- bin/menu_preview.rs 1602 沿留（黑盒 CLI 逐字节等价约束；新增职责先入子目录）。
- 例外保留文件的续拆阈值见 docs/CODE_AUDIT.md 沿留判定节。
