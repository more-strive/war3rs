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


第二轮（2026-12-04 下午，纯消费零取证）以同口径再拆 29 个源文件，八笔提交（`2a09cd58`、`0009c235`、`d655376f`、`a432f533`、`98c1809e`、`288ca113`、`588d9fe4`、`c1655c4c`）。合计 39629 行拆至入口 14659 行，新增 91 个子模块，最长 859 行（非测试子模块最长 720 行）。拆分后 `crates/war3/src` 有 16 个 Rust 文件超过 1000 行：6 个结构沿留项（既有登记的 `native_table.rs`、`attr_dispatch.rs`、`layers.rs`、`objdata.rs`、`slot3.rs` 与本轮登记的 `stream_vm.rs`）和 10 个归属在途窗口文件面的文件，见下节。[第二轮拆分记录](../.zcode/plans/split-modules-20261204.md)

- `script_runtime`：`player_trig_geom_natives.rs` 1226 → 230（四族分派成文件）；`vm_exec.rs` 1736 → 521（显式 `#[path]` 声明四个子模块，`#[path]` 双编译 harness 照常）；`spell_natives.rs` 1145 → 902（参数解析与运行期门迁出）。
- `world_runtime`：`attack_chain.rs` 2066 → 165（八个子模块）、`order_validation.rs` 1531 → 140、`motion_exec.rs` 1495 → 633、`motion_chain.rs` 1444 → 513、`receive_damage.rs` 1325 → 593、`spell/order_variants.rs` 1480 → 589、`motion_pathfind.rs` 1041 → 113；`harvest`、`attack_exec` 的单测外移。
- `glue`：`w3gs.rs` 1848 → 295；`evtrt.rs` 1521 → 374（`EventRuntime` 的 impl 按方法族分四个文件承载）；`teamsetup.rs`、`pageface.rs` 的单测外移。
- `render`：`terrain_geoset.rs` 1758 → 390、`terrain_cliff_band.rs` 1605 → 441、`terrain_overlay.rs` 1152 → 118、`frameui.rs` 1136 → 321、`atlas.rs` 1127 → 444。
- crate 根：`world_entry.rs` 2111 → 611（`WorldEntryChain` 的 impl 分四个文件，16 字段的 `ChainHostBridge` 随其构造点 `frame` 走）、`entity_store.rs` 1412 → 654、`replay.rs` 1420 → 388、`camstate.rs` 1339 → 247、`game_hud.rs` 1254 → 646、`hudframes/slot3_events.rs` 1150 → 543、`runtime_host.rs` 1115 → 445、`tick_runtime.rs` 1016 → 842。

第三轮（2026-12-11，纯搬家零取证零行为）：自 2026-12-04 后各功能窗又把 `crates/war3/src` 推回 40 个 >1000 行文件。本轮按同配方拆 29 个，三笔提交（`82ec621a` 批 1 menuflow 线 11 文件、`4e18558b` 批 2–5 十六文件、`c14f99c8` 补刀批 `menuflow/lan.rs`+`fx_env/lightning.rs`）；合计 43341+40753 行拆至入口 11715 行，新增 112 个子文件，非测试子文件最长 1356（`menuflow/runtime/refresh.rs`＝单函数正身）。拆分后 `crates/war3/src` >1000 行仅余下节沿留正身与测试外移件。[第三轮拆分记录](../.zcode/plans/split-w-20261211.md)

- 批 1（`82ec621a`，menuflow）：`menuflow.rs` 2847→472（2375 行内联测试外移）；`runtime.rs` 5596→581（`MenuRuntime` impl 按 11 方法族分文件；`refresh` 1341 行单函数整段随迁见沿留节；`walk` 自由函数族成文件）；`window.rs` 2053→357、`lan_net.rs` 2554→341（Host/HostSession/ClientSession 三 impl）、`assemble.rs` 1627→1055（四域＋主装配序单函数留根）、`mouse.rs` 1159→474（hover/click/dialog）、`maplist.rs` 1243→186（五方法族）、`campaign.rs` 1181→561、`options_widgets.rs` 1459→288（四方法族）、`lan/subscreen.rs` 1492→655、`lan/teamsetup_ui.rs` 1354→596（layout/press/popup/composite）。`lan.rs` 拆分期间他窗在途，后于补刀批拆（3154→119，四域＋测试外移）。可见性平移先例：`pub(super)`（原=menuflow 域）下沉一层改 `pub(in crate::menuflow)`；trait impl 的 `fn default` 不参与私有提升。
- 批 2–5（`4e18558b`）：`render/particle2.rs` 1948→205（六域，GPU 通道含 WGSL 原始字符串整段随迁）；`render/splat_pass.rs` 1024→106；`player_trig_geom/blight_core.rs` 2263→247（按 BLIGHT-W2..W5 四证据窗）；`item/shop.rs` 1493→830、`item/inventory.rs` 1067→677（单测外移）；`misc_ui_flow/flow_save.rs` 1299→261（五域，两个常量内联 mod 随 borrow 整段迁）；`fx_env/daynight.rs` 1125→584；`save/content.rs` 1066→117（四域，`prim_va` 单源留根）；`script_runtime/item_natives.rs` 1676→340（core/dispatch，`try_call_item` 巨型 match 整段随迁）；`doodad_audio_natives.rs` 1066→274（两个巨型分派 match 各自成文件）；`tick_exec/native/nested.rs` 1078→651、`native/units.rs` 1026→178（`call_units` 巨型 match 整段，保 `pub(in crate::script_runtime::tick_exec::native)`＝原 `pub(super)` 等价域）；`tick_consumers/mod.rs` 1058→590（`domain.rs`＝TimerDomain impl；`#[path]` 双编译根零新 crate 依赖）；`game_hud/frame_slot14.rs` 1218→309；`game_hud/resources/tooltip_frame.rs` 1089→610；`glue/teamsetup.rs` 1074→541（三域）；`glue/textarea.rs` 1047→378。7 个自包含子文件按 unused 警告摘除 `use super::*`。
- 补刀批（menuflow/lan.rs 3154→119＝join/create/chatroom/common＋测试外移 1403；`fx_env/lightning.rs` 1899→137＝anchors/callbacks/resolver/data/manager 五域；`LightningDataTable` 结构随其 impl 走 data.rs）。
- 单刀补录（2026-12-11 同日，用户令「这个文件还没有拆」）：`render/lightning_strip.rs` 2791→218（根＝`//!` 证据契约档头＋glob 再导出＋`ABSENT_FACES` 缺席登记面留根），+16 子文件按证据面承载＝anchors（地址与常量锚＋回调协议站＋装配体＋25 直呼站表）/callees（callee 谱 18 unique）/gate（六槽惰性恒等填充门序）/identity（恒等基区＋装卸五站）/submit（提交骨架 journal 与入口）/vertex_math（E13f 顶点数学叶体）/slots（E13g 锚＋E13h 六槽消费序）/tex_quad（E13n 除数门＋E13i quad 半宽基）/tail（E13ab 尾段转录）/depth_stack（E13j op 谱＋E13u 深度栈）/draw_submit（E13s 栈参通路）/frame_stat（E13x 累计值读方链）/leaf（E13w 叶体接线）/device_vt（E13o/r＋E13aa 设备 vt 面）/flush_channels（E13p 冲刷链）/family_vt（E13ag–E13ar 八族主表实测界＋类型 ID/生命周期/镜像/对象域注记）；对外路径经 `pub use` glob 再导出零变更；唯一可见性平移＝`identity::fill_slot_identity` 升 `pub(super)`（submit 跨文件调用）；基底＝远端 W9（fd84db69，E13ak–E13ar 消费 +127 行）快进后重拆（首拆 2664 旧基底因同文件远端演进作废，循「pull 冲突拆分刀 --theirs 取壳重拆」配方零冲突消化）；机械核对＝行级恒等（原 2791 行多重集全等＋逐文件分段逐位恒等，重组脚本 `.local/lightning-strip-split-20261211/`）。

第四轮（2026-12-14，纯搬家零取证零行为）：拆分 5 个新增 >1000 行且无在途窗口冲突的源文件（`glue/netglue.rs` 1020→606＋`netglue/{cases,tests}.rs`、`render/world_scene.rs` 1004→727＋`world_scene/{terrain_z,gpu}.rs`、`render/frame3d.rs` 1022→489＋`frame3d/encode.rs`、`render/frameui/backend.rs` 1001→391＋`backend/{shader,geometry,draw,submit_audit}.rs`、`world_runtime/world_sim_sub/request_queue.rs` 1475→503＋`request_queue/{ws29_prov_arms,ws30_threshold_timer,ws31_ws32_joins}.rs`）；合计 5522 行拆至入口 2716 行，新增 12 个子文件（最长 540 行），对外经 `pub use` 零路径变化，5 份规格 token 恒等式全部 OK；联动更新 `tests/battle_wsimsub_e0231.rs` 中 6 处直读 `request_queue.rs` 的红线检查为全树拼接读取。[第四轮拆分记录](../.zcode/plans/split-modules-20261214.md)

2026-12-30（O-2）：`bin/game_client/windowed.rs` 从 2236 行拆至 420 行。`windowed/lifecycle.rs`（134 行）承载 winit 生命周期，`windowed/input.rs`（810 行）承载事件和命令分流，`windowed/frame.rs`（925 行）承载节拍、渲染及逐帧呈现。`frame_once` 整段迁入，入口继续承载共享状态和装配。迁移核对及 30 项定向回归见[任务记录](../.zcode/plans/game-client-windowed-modules-20261230.md)。

2026-12-30（O-2）：`bin/game_client/world_build.rs` 从 1794 行拆至 820 行。`world_build/terrain_faces.rs`（219 行）承载阶段 2–5 的地形及附属面，`world_build/scene.rs`（215 行）承载阶段 6–7 的场景定义域、帧驱动和场景物化，`world_build/tests.rs`（587 行）承载原内联测试。入口保留装配调度和既有启动站序。逐段核对与定向验证见[任务记录](../.zcode/plans/game-client-world-build-modules-20261230.md)。

2026-12-30（O-2）：`world_state.rs` 从 1195 行拆至 467 行。`world_state/unit_views.rs`（223 行）承载脚本单位及其状态、属性和能力投影，`world_state/savegame.rs`（431 行）承载存档捕获、恢复及 Timer 域转换，`world_state/tests.rs`（93 行）承载原内联测试。入口保留快照聚合及原公开接口。逐段核对与定向回归见[任务记录](../.zcode/plans/world-state-modules-20261230.md)。

地形投影（O-2）按呈现、接缝审计拆分。`render/terrain_shadow_projection.rs` 从 1473 行拆至入口 568 行，`terrain_shadow_projection/gpu.rs`（725 行）承载 GPU 装配、绘制与回读，`terrain_shadow_projection/seam.rs`（203 行）承载接缝审计。入口保留投影计划、掩码规格及原公开路径。核对见[任务记录](../.zcode/plans/world-scene-light-shadow-colors-20261231.md)。

## 沿留判定（例外条款成立或阻塞在案）

- **objdata.rs 1092（沿留）**：`tests/objdata_e0229.rs` 以 `#[path="../src/objdata.rs"]` 双编译同源，钉死「objdata 零 crate 依赖」契约；目录子模块破坏 `#[path]` 解析（子 mod 会找 src/w3u.rs）。拆分前置=重构该双编译 harness（另立工程刀）；主体本就属单一证据域注册表+一个解析器。
- **例外条款保留（数据域单一/分段命名清楚/测试外置）**：framedef.rs 2908（六面常量表 86%）/glue/bnet.rs 1647（88% 静态表）/save.rs 1412/assetreg.rs 1381（§⑧ 对象模型 23% 超 ~1600 行再拆 host.rs）/fdf/fields.rs 1077/glue/gameover.rs 1024/dialog.rs 1681（超 ~2000 或新增职责再按域续拆）/slot3.rs 1080（ARM_HANDLERS 440 行表主导）/load.rs 536 等拆后子文件同口径。
- **续班拆出（2026-11-14 用户令「还是很多继续拆」）**：jass.rs 3652→35（刀20）——锚带→targets.rs、vm/trigger/compiler/dispatch_node 四内联 mod 提升、native_table.rs 3186 行=**NATIVE_TABLE 单表例外正身**（名序 binary_search 单源不变式，规范「不得为了凑行数拆散同一张原版表」）；glue/cases.rs 2362→147（刀21）——八屏/事件域子模块，「新增内容应优先按域拆成子模块」由约定升为现状（后续新屏直接落 cases/ 子模块，不再续 append 根文件）。
- **二续班拆出（2026-11-14 用户令「还有需要拆的吗」）**：刀 22-28 全落库（framedef/bnet/save/assetreg/fields/gameover/dialog）——**>1000 行 src 文件至此清零**（例外正身清单：native_table.rs 3186=NATIVE_TABLE 单表、framedef/attr_dispatch.rs 1274=ATTR_ENTRIES 单表、framedef/layers.rs 1025=三层一体施加链、glue/bnet/classes.rs 865 以下均入规范带）；非拆硬留仅剩=objdata.rs 1092（#[path] 双编译契约）+bin/menu_preview.rs 1602（黑盒 CLI 等价）+hudframes/slot3.rs 1080（E-0209 槽3 域一体：case 表+ARM_HANDLERS+SimpleLayoutRuntime 同面，超 ~1200 再拆）。
- **bin/menu_preview.rs 1602（沿留·边界登记）**：bin 工程胶水；`preview_pack_e0216` 黑盒消费 CLI 输出，拆 `bin/menu_preview/` 目录模块须保逐字节等价——收益/风险比低；后续新增职责应先入子目录不再续 append（若拆，tests/preview_runtime_e0008_e0094.rs 复刻装配序的注释需同步）。
- **500-999 带**：A/W 类 32 文件维持（单一证据表/单链刀/收益低者）；仅 pump.rs 与 devchain.rs 两个 B 类已拆（刀 18/19）。

- **第二轮沿留（2026-12-04 下午）**：`script_runtime/stream_vm.rs` 1454 行=单个 755 行 `dispatch_loop` 函数＋222 行证据文档头，按函数不可拆；`menuflow/runtime.rs` 3400、`menuflow/lan_net.rs` 2549、`menuflow.rs` 2261、`menuflow/window.rs` 1553、`menuflow/assemble.rs` 1478、`menuflow/lan.rs` 1422、`render/particle2.rs` 1709、`script_runtime/item_natives.rs` 1594、`world_runtime/item/shop.rs` 1493、`world_runtime/item/inventory.rs` 1067 归属在途窗口文件面（菜单线／RNG-SWAP／ITEM2），本轮不越面，留待归属窗口按同法拆分。——上述十项已由第三轮（2026-12-11）全部拆毕，本条沿留清单销案。

- **第三轮沿留（2026-12-11 拆分后现势，>1000 行 src 全清单）**：
  - 既有结构正身（不动）：`jass/native_table.rs` 3186（NATIVE_TABLE 单表）、`framedef/attr_dispatch.rs` 1274（ATTR_ENTRIES 单表）、`framedef/layers.rs` 1025（三层一体施加链）、`objdata.rs` 1095（`#[path]` 双编译契约）、`hudframes/slot3.rs` 1080（E-0209 槽3 域一体）、`script_runtime/stream_vm.rs` 1612（`dispatch_loop` 单函数不可拆）。
  - 本轮新增判（证据/数据表或组合根性质，与「证据登记表例外」同条款）：`world_runtime/player_trig_geom/blight_core/ev6_contracts.rs` 1253（单 E-ID 契约窗表主导，121 const+5 行为函数）、`glue/cases/score_station.rs` 1555（E-0294 证据站表，cases 域子模块正身）、`bin/game_client/main.rs` 1176（组合根＋579 行 `real_main` 单函数，纯搬家不可拆；`script_bootstrap`/`session_hud` 已于 2026-12-28 O-4 迁入 lib，拆分不再受 `#[path]` 约束）、`world_entry.rs` 1020（已成 10 子模块的类型+薄 impl，行为 <60 行）。〔`render/lightning_strip.rs` 2664 原在本判，已由同日单刀补录拆毕（见上），沿留销案。〕
  - 单函数正身：`menuflow/runtime/refresh.rs` 1356＝单个 1341 行 `refresh` 函数＋15 行壳（同 `stream_vm.rs` `dispatch_loop` 口径，按函数不可拆）；`menuflow/assemble.rs` 1055＝单个 893 行 `assemble_with_display_modes` 主装配序函数＋四域子模块根（同口径）。
  - 测试外移件（回归表豁免）：`menuflow/tests.rs` 2375、`menuflow/lan/tests.rs` 1403、`menuflow/runtime/tests.rs` 595（<1000 不列）。
  - 拆分期间他窗在途跳过件：无余留（`menuflow/lan.rs`、`save/content.rs`、`fx_env/lightning.rs` 均已在其归属窗收口后由补刀批拆毕）。
- **第四轮沿留（2026-12-14 拆分后现势，>1000 行 src 全清单）**：
  - 既有结构/单表/单函数沿留正身（11 个，不动）：`jass/native_table.rs` 3186、`script_runtime/stream_vm.rs` 1623、`glue/cases/score_station.rs` 1555、`menuflow/runtime/refresh.rs` 1371、`framedef/attr_dispatch.rs` 1274、`world_runtime/player_trig_geom/blight_core/ev6_contracts.rs` 1253、`objdata.rs` 1095、`world_entry.rs` 1084、`hudframes/slot3.rs` 1080、`menuflow/assemble.rs` 1077、`framedef/layers.rs` 1025（原沿留 `bin/game_client/main.rs` 已降至 684 行销案）。
  - 待后续空闲窗评估拆分（3 个，本轮因热区/刚落库未越面）：`world_runtime/unit_attrs/mod.rs` 1825、`menuflow/runtime/lan.rs` 1781、`world_runtime/economy.rs` 1042。
  - 测试外移件（回归表豁免）：`menuflow/tests.rs` 2414、`menuflow/lan/tests.rs` 1585。
## 组织约定补遗（本班固化）

- 目录模块根文件布局：`//!` doc → `use` 组 → 「子模块」注记块（`pub mod` 声明+`pub use` 再导出）→ 域内容；内联 mod 提升位点的原段位声明保留（历史段注可考）。
- 子文件对父层共享类型经 `use super::*` 承载；自包含子文件不挂（避免 unused 警告）。跨两层引用用 `super::super::X`（原 `super::X` 指父父层时）。
- 行内 `#[cfg(test)] mod tests` 外移为同名目录 `tests.rs`（`use super::*` 语义不变；若原赖父层 use 项则子文件补显式 import）。
- 跨文件 impl（同 struct 多 impl 块分域文件）合法承载；被跨文件访问的私有字段/方法升 `pub(crate)`（prefs::RuntimePreferences 字段、game_session::GameSession 字段、mpq::chain copy_cap/volume_of/pooled、mapload FmtCursor 读原语）。

- 第二轮补遗（大 `impl` 块分文件）：各子文件自带 `impl X { … }` 包裹，方法体保持原缩进零重排；仅被兄弟文件访问的私有项升 `pub(super)`，跨两层引用写 `super::super::X`；随构造点走的私有桥类型不外移（`world_entry/drive.rs` 的 `ChainHostBridge`）。
- `#[path]` 双编译模块的子模块一律用显式路径声明（`vm_exec`、`tick_runtime` 先例）；CRLF blob 源文件拆分后入口保持 CRLF、新子模块按兄弟文件行尾（`game_hud` 先例）；自包含子文件不挂 `use super::*`（以 unused 警告判定后移除）。
- 纯搬家的机械核对：按行区间从 HEAD blob 字节级切出，对最终文件做忽略空白的 token 流比对并核恒等式（原文件 token = 各区间 token + 显式丢弃行 token）；允许的差异只有模块声明、再导出、`impl` 包裹、`pub(super)`、路径修正与 rustfmt 逗号。去缩进不得触及多行字符串字面量的续行。
## 复验口径

每刀=cargo check 零错+12 警告基线族恒等+触及面定向套件绿+rustfmt 触及文件 clean；终验=全量 `cargo test --workspace --no-fail-fast` 红集与班前基线**恒等**（基线红=e0130 语料漂移 33≠36 白名单+render_e0135×3 本机无 WARP 白名单；终验 145 ok/2 FAILED 套件与基线逐套件对账零新红）。台账=.zcode/plans/plan-spec-refactor-20261114.md。

**观察（非本班引入，未处置）**：`cargo fmt -p war3 --check` 现存 27 处漂移 hunk，分布于既往窗口提交的约 6 文件（objdata.rs/gpu_ui.rs/render/mod.rs/tests/{objdata_e0229,game_session_objdata_e0229,render_direct_e0216,screenmgr_bnet_e0118}.rs 等）——属各归属窗收刀时未跑 rustfmt 的存量；本班触及文件全部 clean、越界两处试探性格式化已回退（不跨刀面代处置）；后续窗口按规范「收刀前 rustfmt 触及文件」逐步消化即可，勿批量重排。
