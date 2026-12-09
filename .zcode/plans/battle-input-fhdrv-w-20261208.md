# INPUT-FHDRV-W：对局线·纯消费写码（E-0313 增补 INPUT-FHDRV-EV2 契约 C-EV2-1..C-EV2-5 世界入口帧宿主面）

> **2026-12-09 执行注记（本窗收班时置顶，替代同日早间协调窗「收编注记」的部分结论）**：
> 本档原为 2026-12-08 第一批派工书（预认 R196），被并行协调窗（MENU-EV10，`da3518a2`）
> 判为 INPUT-W5 重复派工「收编留底不再执行」并覆写本档。**本窗系用户 2026-12-09 对本机
> 的直接派工**，文件面＝`crates/war3/src/world_entry/**`＋`world_entry_fxhost_e0231_e0313`
> 套件——与 INPUT-W5（R196，`crates/war3/src/game_input/**` 数据模型面）**分立不重复**：
> 纯核全部引 game_input 既有单一源（零复制零放宽），本窗落帧宿主承载/接线/走查体/日志。
> 班中 HUD-W10（`c797e10b`）先落 R200，本窗按「先落保号/后到让号」顺延实取 **R201**。
> 协调窗在其提交中亦确认本窗 world_entry 码面为「他窗在途件……零触碰零卷入」。

- **日期**：2026-12-09（任务书日 2026-12-08）
- **开工基点**：`HEAD = 6b7b5b01`（对局台账末节 R199；班中 HUD-W10 R200＝`c797e10b`、MENU-EV10 R135＝`da3518a2` 相继先落，本窗让号 R200 实取 R201）
- **窗口性质**：纯消费写码窗——零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断；主目录开发不建 worktree；多窗并发（2026-12-09 本班上限 4 窗），共享 target 串行。
- **文件面边界**：限 `crates/war3/src/world_entry/**`、`crates/war3/tests/world_entry_fxhost_e0231_e0313.rs`、`docs/evidence/e0313.md`（消费注记直列追加）与收尾三共享档（EVIDENCE/TRACKS/对局台账，BLOBFILE 自 HEAD 字节构造）；**本窗零触碰**：`game_input/**`（INPUT-W5 R196 已落面，只读复用）、`render/**`、`game_hud/**`、`menuflow/**`、他窗在途件（menuflow/e0337/e0315/e0334 盘面改动一律不碰）。
- **二进制核对**：War3.exe sha256 `487622df…5e0f2` ✓；Game.dll sha256 `e04d1716…0c3a` ✓（testdata\WarcraftIIIFrozenThrone）。

## 任务书与现承载的两处出入（以现承载为准）

1. 任务书路径 `crates/war3/src/world_runtime/world_entry/**` 不存在——实际模块＝`crates/war3/src/world_entry/**`（world_entry.rs 根＋drive/frame_walk/phase/script/commands 子文件），本窗文件面按实际路径执行。
2. 契约 **C-EV2-2..C-EV2-5 的数据模型面已由 INPUT-W5（R196）落 `game_input/{world_pick,mouse_event,modes,layout_anchors}.rs`**（消费注记十一在档）；本窗按「命中即复用单源」纪律零重复落码——落的是五契约的**世界入口帧宿主面**。C-EV2-1 档内归属注「世界渲染/选圈消费窗」、选圈贴地机制本体已由 SELREFRESH-W（R143）落 `render/selection_circle*`——本窗落其**帧宿主驱动侧**（slot11→FUN_6f368e90→slot104 派发边界），slot104 体内部与渲染实现仍归世界渲染窗（`render/` 零触碰）。

## 目标与证据 ID（查库命中即引，零重复取证）

- **主证**：`E-0313` 增补（INPUT-FHDRV-EV2，battle R195，`9813d88d`）§A–§F；摘要 `evidence/summaries/e0313j-fhdrv-ev2-static.txt`（95/95 PASS，LF sha256 `c992dfde…0804`，开工盘面实测全 LF 与钉一致）；探针 `evidence/parsers/probe_e0313j_fhdrv_ev2_static.py`。
- **旁证**（在库复用）：E-0313 增补（FHDRV-EV4，R188，`f2d0c8ea`）§D（FUN_6f0996e0 全体 410B 站级转录＋FUN_6f09be30 头/尾窗）／§E（选圈表驱动定谳＋world_entry 帧走查驱动上游锚补全）；`e0313i-fhdrv-ev4-static.txt`（54/54）§4；E-0170 事实⑤（FUN_6f09be30＝层回调帧率刷新、FUN_6f0996e0 焦点切换）；E-0216①④（渲染根 0x6fbb9d88 槽 9）；E-0295（FUN_6f09be30 全尸）；e0304 事实㉝；e0334（FUN_6f0996e0 命中测试 +0xc 位 1 emu 对照）；E-0324（`0x80208`）；E-0335/E-0335c（路由器三目标/9d8c setter 通知对）。
- **产品现承载**（单一源复用面）：`game_input::world_pick`（HoverTrackState/world_pick_hover_step/world_hover_clear/track_events）；`game_input::modes`（HOVER_MODE_REGISTRATIONS/HoverModeLifecycle）；`game_input::mouse_event`（CMouseEvent/MouseEventMirror/Slot46Kind/Slot48Kind/scale_os_to_ui/clear_layout_out）；`game_input::layout_anchors::{wf_slots, world_render_boundary}`；`game_input::input_targets`（9d8c setter/通知槽偏移锚）；world_entry 既有 frame_walk（R161/R185 面）与 slot11 臂（FXHOST-W R127/EV4-W R136 面）。

## 证据契约与验收输入/预期（行为代码落码前已立）

### C-EV2-1（世界入口帧宿主面：slot11 批量同步驱动链）

- **落码面**（`world_entry/scene_sync.rs` 新建）：`SceneBatchSyncState`（链字段）＝六待刷数组（wf+0x5a4/0x5b4/0x5c4 三路类型已证 Unit/Destr/Item；0x5d4/0x5e4/0x5f4 三路＝消费体 0x6f361f80/0x6f366ac0/0x6f364d40 归世界渲染窗＝收集沿留）＋显式入队 API＋旁路同步 API（事件/位置变更旁路锚 0x6f358580/0x6f3584e0/0x6f358520）＋`run_batch`（槽 11 臂内站序：Unit 队 @0x6f3691db→0x6f36f2c0→FUN_6f370920→slot104 @0x6f370a65；Destr 队 @0x6f3691fe→0x6f362900→FUN_6f36f950→@0x6f36fc69；Item 队 @0x6f36924e→0x6f366d60→FUN_6f370160→@0x6f37026b；循环完毕清零）＋slot104 派发日志（圈槽域事实单一源=layout_anchors::world_render_boundary）。
- **验收预期**：入队 Unit(2)/Destr(1)/Item(1)→`frame()`→帧内日志序＝Unit×2→Destr→Item（站链逐项）→残沿三路计数申报→QueuesCleared；次帧空批；旁路即时派发不入队；收集期日志与帧内日志两域分立。

### C-EV2-2（世界入口帧宿主面：hover 状态承载与步进）

- **落码面**（`world_entry/hover.rs` 新建）：`WorldFrameHoverState`（链字段）＝`HoverTrackState`（单一源）承载＋`pick_step`（包装 `world_pick_hover_step`）＋发射/投递逐条日志（0x1a0066/0x1a0067→当前注册模式 slot3 handler 锚；0x1a006a→CTrackable::slot3 接收锚 vt 0x6f971318）＋`hover_clear`（FUN_6f36c240 纯核包装）。六枚消费体内部行为＝沿留，投递只记 handler 锚不模拟。
- **验收预期**：SpriteHit 首入=单入场+Delivered(CSelectMode 0x6f3775c0)；切换=先离场后入场两 Emitted；Trackable+订阅=TrackableOnTrack{fired.event_id=0x80208}+Delivered(vt 0x6f971318)。

### C-EV2-3（世界入口帧宿主面：模式对称注册注销承载）

- **落码面**（同文件）：`hover_install_default_select_mode`（CGameUI ctor 0x6f34b6af/ca 站转录＝显式装配动作）＋`mode_activate/deactivate`（HOVER_MODE_REGISTRATIONS/HoverModeLifecycle 单一源包装）＋`[wf+0x1c4]` 同址双投影接线（lifecycle.wf_f1c4⇔hover.gate_f1c4）。
- **验收预期**：CSelectMode 激活序（ModeRegistered→HoverCleared 门零支→RepickRequested）三行；CTargetMode 激活=SilentGateSet 且 gate_f1c4=true→NoHit 静默清旧无离场发射且门复位；deactivate 对称注销行。

### C-EV2-4（世界入口帧宿主面：FUN_6f0996e0 帧树递归分发体）

- **落码面**（`world_entry/mouse_dispatch.rs` 新建）：`mouse_hit_walk`（EV4 §D 站级转录）：门 `test byte [edi+0xb0],3`≠0→返 0（0x6f099710）；翻转位 ebx；局部变换对象＝`CMouseEvent::new_default()`（0.5f 勘正位型）；翻转支自测块（slot48 0x6f099780→slot10 站① 0x6f09978b 原事件→命中才 FUN_6f097310→slot46 0x6f0997b0→FUN_6f097f10→坐标归一钳 0 0x6f0997c7..7fd）；子链 cmove 实参（0x6f099813／自递归 0x6f099824）；尾自测（bit1 0x6f09983e／翻转跳过／站② 0x6f09984f 恒原事件）。`FrameWalkNode` 扩 `no_self_hit`（[edi+0xc] bit1）与 `scroll_offset`（slot48 出参，Slot48Kind 单一源）两显式输入域。
- **验收预期**：站①原事件→变换归一 x'=max(13−1,0)−10=2/y'=max(28−5,0)−20=3→孙收变换事件；站① miss→子链按 cmove 字面仍传默认 0.5f 变换对象（EV4 §D 字面沿留注记）；门关/bit1/翻转三种跳过面；命中路径与命中早退。
- **沿留注记**：站①未命中分支落点／子容器引擎寻址精化／全伪码＝深体沿留（伪码不在库，EV4 §D 站级在档）。

### C-EV2-5（世界入口帧宿主面：镜像域帧尾驱动与接管者切换）

- **落码面**（同文件＋drive.rs 接线）：`FrameTailMouseState`＝镜像域（MouseEventMirror 单一源）＋接管者 `[0x6fbb9d8c]`（命中帧路径承载）＋点测谓词安装面（显式输入；缺省恒 miss）＋FUN_6f09be30 尾窗站级转录（0x6f09bf36 push→0x6f09bf3b call→返值 test→0x6f09bf44 同/异→FUN_6f09cf40 setter 0x6f09bf4e 通知对 slot35/34 日志零伪造调用／else 支 0x6f09bf65+0x6f09bf6b 清零）。drive.rs `frame()` 在走查（根槽 9）后 cgameui_present 门内接尾窗派发＝EV4 §E「0x6f09bf29 之后的 hit-test 分发臂」上游锚补全；头窗（帧率门/帧数据/种子拷）不造＝沿留（EV6 §D.1 先例）。
- **验收预期**：ca 臂写入/c8 臂零写/atexit 复位（单一源接线核）；帧尾命中→TakeoverSet{old slot35=false,new slot34=true}→taker=命中路径；同帧再命中→TailHitSame；谓词撤除→TakerCleared{old_slot35_notify=true}→taker=None。

### 机械锚测试

- 新增 `EV2J_SUMMARY_SHA` LF 钉（`c992dfde…0804`）＋e0313j 摘要 §1..§5 逐行机械锚（slot104 恰 10 站/slot96 恰 41 站/三队列站链/五路 4CC getter/体界四行/圈槽域/FUN_6f210b30 体级/四事件类 RTTI/slot46 恰 4 种/slot48 恰 2 种/0.5f 勘正/镜像域 13 字段与恰 8 处引用/§5 值域与四路径）＋产品锚对拍。预期值全机械解析自在库证据，不手抄。

## 未决项/沿留

1. 六枚模式 hover 消费体内部行为＝沿留（§H.1；INPUT-W5 同沿留）。
2. FUN_6f368e90 另三路消费体与 CUnit::slot104 尾段＝世界渲染/选圈窗（§H.2）；slot104 体内部＝SELREFRESH-W R143 已落 render/selection_circle*，本窗零触碰。
3. CMouseEvent 五枚透传字段上游 WndProc 填充语义＝窗口输入窗（§H.3）。
4. FUN_6f0996e0 站①未命中分支落点／子容器寻址精化／全伪码＝深体沿留。
5. FUN_6f09be30 头窗产品承载＝沿留（生产链＝呈现线已档面；产品 cgameui_present 门内直接入体先例维持）。
6. [wf+0x1c4] 三模型分立投影（worldframe f1c4／HoverTrackState.gate_f1c4／HoverModeLifecycle.wf_f1c4）＝同一引擎字段分立承载；本窗接线后两者，worldframe 面保持 game_input 域不动。
7. 9d8c 接管者注册时机＝维持显式输入（router_arms 沿留）；本窗只落帧尾切换面。

## 实现范围

- `crates/war3/src/world_entry/scene_sync.rs`（新建，C-EV2-1）
- `crates/war3/src/world_entry/hover.rs`（新建，C-EV2-2/3）
- `crates/war3/src/world_entry/mouse_dispatch.rs`（新建，C-EV2-4/5）
- `crates/war3/src/world_entry.rs`（FrameWalkNode 扩两域；链三新字段；mod/pub use）
- `crates/war3/src/world_entry/drive.rs`（臂内批同步站序＋走查后尾窗派发接线）
- `crates/war3/src/world_entry/script.rs`（构造器三新字段初值）
- `crates/war3/tests/world_entry_fxhost_e0231_e0313.rs`（面十八~廿二）
- `docs/evidence/e0313.md`（消费注记十二，直列追加）

## 验证结果（实际输出；聚焦口径，全量未跑——多窗口令 2026-12-05）

- `world_entry_fxhost_e0231_e0313`：**23 passed; 0 failed**（18 既有＋5 新增；格式化后复跑 run7 EXIT=0）。
- 同域回归：`battle_input_e0335` **16/16**、`battle_input_fhdrv_e0313` **4/4**（INPUT-W5 套件，摘要钉共面）、`game_client_entry` **8/8**、`world_entry_e0231` **10/10**、`world_entry_script_e0231` **8/8**（EXIT=0）。
- `cargo test -p war3 --lib world_entry::`：**2 passed; 0 failed**。
- `cargo check -p war3 --all-targets`：EXIT=0 零错（班中他窗 menuflow 在途件两度暂破 lib 编译＝run1/lib 首跑挂测归因，本窗零触碰、愈合后复跑全绿）。
- 触及件单文件 `rustfmt --edition 2021 --check` 七件全过；fxhost 套件 rustfmt 翻 LF 后按行尾守卫配方恢复 CRLF（工作树原态）。
- 开工盘面复核：INPUT-W5 所记 fxhost 17/18 与 battle_input_e0335 15/16 挂测（「HEAD 既有摘要 CRLF 哈希钉」）在本窗开工时实测不存在（18/18 与 16/16 全绿）＝其当时工作树态，非 HEAD 常态。

## 撞号与任务书事故史（如实登记）

1. **号位**：开工预认 R200（末节 R199）；班中 HUD-W10（`c797e10b`）先落 R200，本窗让号实取 **R201**（提交前重读 HEAD 末节=R200 核定）。
2. **任务书收编事故**：本档（原 2026-12-08 派工书）被协调窗判为 INPUT-W5 重复派工「收编留底不再执行」，本窗早间所写任务记录被覆写为原派工书＋收编注记（随 `da3518a2` 入库）。本窗收班时以用户直接派工与两窗分面事实（INPUT-W5＝game_input 数据模型面；本窗＝world_entry 帧宿主面，纯核零复制）恢复本档为真实任务记录，置顶执行注记说明原委；协调窗同名档的「收编注记」结论对本窗（帧宿主面）不成立，对「game_input 面不重复落码」一事本窗全部遵行。
3. **编译暂破归因**：班中 `menuflow/options_widgets.rs`（合并收尾窗在途件）两度 unclosed delimiter 暂破 lib 编译——按纪律不代修不归因，愈合后复跑全绿。
