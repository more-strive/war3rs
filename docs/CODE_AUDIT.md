# 代码组织审计档（规范一致性基线）

建档：2026-11-14（规范一致性重构班）。依据：`docs/PROJECT.md`「Rust 文件组织与代码顺序」（2026-11-14 立档收编）。
性质：**工程维护层**——记录既有代码体量/职责审计结论、拆分动作与沿留判定，供后续窗口新增/扩展模块时对照；不自成行为验收依据（证据事实以 `docs/EVIDENCE.md` 为准）。重构班全部为纯搬家（零行为变更）：公共路径经 `pub use` 再导出恒定，逐刀定向回归+终验全量红集与基线恒等。

## 班次动作（21 刀全落库；20/21 为同日续班）

| # | 文件 | 前→根行数 | 动作 | 提交 |
|---|---|---|---|---|
| 1 | mapload.rs | 1663→477 | 三内联 mod 提升（loadchain/w3e_engine/loadchain_flow+tests）+fmt/w3e/w3i 解析族外迁 | 1f845b96 |
| 2 | fdf/registry.rs | 1430→268 | variant_targets/factory_targets 提升+两域模型层自根迁入+tests 外移 | 132d7a47 |
| 3 | glue/ctrlrt.rs | 1147→670 | 六内联 mod 提升+tests 外移 | 4a123550 |
| 4 | objdata.rs | — | **改判沿留**（见下） | — |
| 5 | hudframes.rs | 2063→62 | frames/slot3/cgameui 三域+re-export | ed1c404e |
| 6 | game_hud.rs | 1089→738 | context/stats 外迁+tests 外移 | eb89f010 |
| 7 | fdf/slot55.rs | 1346→62 | targets/loading_targets 提升+tables/bind 域迁+tests 外移 | 9438db7a |
| 8 | glue/screenmgr.rs | 1248→479 | targets 提升+screens 表/route 域+tests 外移 | 34f07cd3 |
| 9 | mpq/chain.rs | 1066→205 | records 类型族+open/reopen/close 三 impl 族（原缩进整段包装） | 571e1b5e |
| 10 | glue/evtrt.rs | 1542→718 | targets 提升+kbdnav 键盘导航域+tests 外移 | d8c3e325 |
| 11 | netcmd.rs | 1604→23 | tables/wire/stream/sendpaths/pump/pump_statics 六域 | 13fae04a |
| 12 | render/frameui.rs | 1751→501 | text/border/backend 三域（布局+走查+共享类型留根） | 13a5fa4b |
| 13 | font.rs | 2139→783 | gdi_consumers(E-0128 面)/markup(E-0111 面) 外迁 | ab024afa |
| 14 | prefs.rs | 1890→41 | table/runtime/apply 三域（两段被割裂 impl 分域落位） | 00c84005 |
| 15 | fdf/cframe.rs | 1306→523 | targets/residual 提升+build/gateways 域+tests 外移 | 3ea3ccd3 |
| 16 | game_session.rs | 1191→311 | load/objdata_model/command/replay_hook 四域+tests 外移 | 3cef2fd2 |
| 17 | dialog.rs | 1840→1681 | 轻拆：netcmd_observer(E-0178 H3+第十六面) 出栈 | 378e013c |
| 18 | window/pump.rs | 965→405 | prefilter/uidispatch/deliver 三段 | 584a3fad |
| 19 | devchain.rs | 789→38 | anchors/backend/glstate 三簇 | 45507d69 |
| 附 | game_hud.rs | 单行 | 刀7 期警告清理漏提交补卷 | a1bb1c71 |
| 20 | jass.rs | 3652→35 | targets/vm/trigger/compiler/dispatch_node 提升+native_table 外迁（单表例外正身留存）；用户令续拆 | e4ca83a9 |
| 21 | glue/cases.rs | 2362→147 | 八屏/事件域子模块（main_menu/single_player/skirmish/lmjoin_chatroom/replay_saved_score/escmenu/skirmish_play/bnet_main）；用户令续拆 | b0d881a1 |
| 22 | framedef.rs | 2908→61 | layers/attr_dispatch/attr_names 三面拆出（ATTR_ENTRIES 表主导文件留存） | 1b42aa2e |
| 23 | glue/bnet.rs | 1647→61 | classes/cases/semantics+tests 外移 | c9bba46f |
| 24 | save.rs | 1412→51 | anchors/format/read/write 四域 | f54ff9c1 |
| 25 | assetreg.rs | 1381→893 | §⑧→host.rs+§⑥s→semantics.rs（根=§①-⑦c 静态契约） | 055e9802 |
| 26 | fdf/fields.rs | 1077→68 | masks/rcstring/convert 三段（跨段依赖显式化） | 704e642b |
| 27 | glue/gameover.rs | 1024→780 | tests 外移（主体嵌套 mod 分段已承载） | 5905f7d5 |
| 28 | dialog.rs | 1681→51 | 刀17 轻拆升全拆：registry/verify/jass_binding/assembly | 381c9ebb |

规范立档收编（前置）：b98a3ba7（PROJECT.md 规范节+PROMPT 接线+/target-audit 忽略行）。

## 2026-12-04 拆分记录

| 文件 | 拆分前 → 入口行数 | 职责拆分 | 提交 |
|---|---:|---|---|
| `bin/game_client/main.rs` | 3026 → 956 | 参数解析、客户端宿主、帧记账、无头呈现、窗口呈现、地形装配 | `1c7279c7` |
| `script_runtime/tick_exec.rs` | 6193 → 644 | 状态访问与维护、对象记录、VM 与定时器、事件分发、日志回放、native 分派与各族实现 | `68494a90` |

两次全库测试均停在菜单像素断言，实际 4331，预期 4446。定向回归见 [game_client 验证记录](../.zcode/plans/game-client-modules-20261204.md)和 [TickExec 验证记录](../.zcode/plans/tick-exec-modules-20261204.md)。

`model.rs` 从 2465 行拆至 269 行。容器分派、几何与材质、相机、节点、发射器、事件与声音、键轨、字节读取和错误分别由 `model/` 下的子模块承载，最长 535 行。[MDLX 拆分记录](../.zcode/plans/model-modules-20261204.md)

`render/model3d.rs` 从 2622 行拆至 299 行，新增网格、相机、管线、动画、光照、粒子和绘制提交 7 个子模块，最长 943 行。拆分后 `crates/war3/src` 有 46 个 Rust 文件超过 1000 行，含下节登记的保留项。[模型渲染拆分记录](../.zcode/plans/model3d-modules-20261204.md)

`script_runtime/compiler.rs` 从 2195 行拆至 901 行。词法、表达式和语句分别迁入 266、593 和 452 行的子模块。拆分后 `crates/war3/src` 有 45 个 Rust 文件超过 1000 行，含下节登记的保留项。[JASS 编译器拆分记录](../.zcode/plans/compiler-modules-20261204.md)

`render/anima.rs` 从 1881 行拆至 512 行，插值、蒙皮调色板和单测迁入子模块，最长 784 行。`audio.rs` 从 1733 行拆至 578 行，后端、播放编排、资源池和池化播放迁入子模块，最长 401 行。[动画与音频拆分记录](../.zcode/plans/animation-audio-modules-20261204.md)

## 沿留判定（例外条款成立或阻塞在案）

- **objdata.rs 1092（沿留）**：`tests/objdata_e0229.rs` 以 `#[path="../src/objdata.rs"]` 双编译同源，钉死「objdata 零 crate 依赖」契约；目录子模块破坏 `#[path]` 解析（子 mod 会找 src/w3u.rs）。拆分前置=重构该双编译 harness（另立工程刀）；主体本就属单一证据域注册表+一个解析器。
- **例外条款保留（数据域单一/分段命名清楚/测试外置）**：framedef.rs 2908（六面常量表 86%）/glue/bnet.rs 1647（88% 静态表）/save.rs 1412/assetreg.rs 1381（§⑧ 对象模型 23% 超 ~1600 行再拆 host.rs）/fdf/fields.rs 1077/glue/gameover.rs 1024/dialog.rs 1681（超 ~2000 或新增职责再按域续拆）/slot3.rs 1080（ARM_HANDLERS 440 行表主导）/load.rs 536 等拆后子文件同口径。
- **续班拆出（2026-11-14 用户令「还是很多继续拆」）**：jass.rs 3652→35（刀20）——锚带→targets.rs、vm/trigger/compiler/dispatch_node 四内联 mod 提升、native_table.rs 3186 行=**NATIVE_TABLE 单表例外正身**（名序 binary_search 单源不变式，规范「不得为了凑行数拆散同一张原版表」）；glue/cases.rs 2362→147（刀21）——八屏/事件域子模块，「新增内容应优先按域拆成子模块」由约定升为现状（后续新屏直接落 cases/ 子模块，不再续 append 根文件）。
- **二续班拆出（2026-11-14 用户令「还有需要拆的吗」）**：刀 22-28 全落库（framedef/bnet/save/assetreg/fields/gameover/dialog）——**>1000 行 src 文件至此清零**（例外正身清单：native_table.rs 3186=NATIVE_TABLE 单表、framedef/attr_dispatch.rs 1274=ATTR_ENTRIES 单表、framedef/layers.rs 1025=三层一体施加链、glue/bnet/classes.rs 865 以下均入规范带）；非拆硬留仅剩=objdata.rs 1092（#[path] 双编译契约）+bin/menu_preview.rs 1602（黑盒 CLI 等价）+hudframes/slot3.rs 1080（E-0209 槽3 域一体：case 表+ARM_HANDLERS+SimpleLayoutRuntime 同面，超 ~1200 再拆）。
- **bin/menu_preview.rs 1602（沿留·边界登记）**：bin 工程胶水；`preview_pack_e0216` 黑盒消费 CLI 输出，拆 `bin/menu_preview/` 目录模块须保逐字节等价——收益/风险比低；后续新增职责应先入子目录不再续 append（若拆，tests/preview_runtime_e0008_e0094.rs 复刻装配序的注释需同步）。
- **500-999 带**：A/W 类 32 文件维持（单一证据表/单链刀/收益低者）；仅 pump.rs 与 devchain.rs 两个 B 类已拆（刀 18/19）。

## 组织约定补遗（本班固化）

- 目录模块根文件布局：`//!` doc → `use` 组 → 「子模块」注记块（`pub mod` 声明+`pub use` 再导出）→ 域内容；内联 mod 提升位点的原段位声明保留（历史段注可考）。
- 子文件对父层共享类型经 `use super::*` 承载；自包含子文件不挂（避免 unused 警告）。跨两层引用用 `super::super::X`（原 `super::X` 指父父层时）。
- 行内 `#[cfg(test)] mod tests` 外移为同名目录 `tests.rs`（`use super::*` 语义不变；若原赖父层 use 项则子文件补显式 import）。
- 跨文件 impl（同 struct 多 impl 块分域文件）合法承载；被跨文件访问的私有字段/方法升 `pub(crate)`（prefs::RuntimePreferences 字段、game_session::GameSession 字段、mpq::chain copy_cap/volume_of/pooled、mapload FmtCursor 读原语）。

## 复验口径

每刀=cargo check 零错+12 警告基线族恒等+触及面定向套件绿+rustfmt 触及文件 clean；终验=全量 `cargo test --workspace --no-fail-fast` 红集与班前基线**恒等**（基线红=e0130 语料漂移 33≠36 白名单+render_e0135×3 本机无 WARP 白名单；终验 145 ok/2 FAILED 套件与基线逐套件对账零新红）。台账=.zcode/plans/plan-spec-refactor-20261114.md。

**观察（非本班引入，未处置）**：`cargo fmt -p war3 --check` 现存 27 处漂移 hunk，分布于既往窗口提交的约 6 文件（objdata.rs/gpu_ui.rs/render/mod.rs/tests/{objdata_e0229,game_session_objdata_e0229,render_direct_e0216,screenmgr_bnet_e0118}.rs 等）——属各归属窗收刀时未跑 rustfmt 的存量；本班触及文件全部 clean、越界两处试探性格式化已回退（不跨刀面代处置）；后续窗口按规范「收刀前 rustfmt 触及文件」逐步消化即可，勿批量重排。
