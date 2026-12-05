# INPUT-W 窗任务记录：E-0335 对局输入与命令链消费刀（2026-12-06）

- 窗口身份：对局线纯消费写码窗（补位五）。权威契约＝`docs/evidence/e0335.md` 全文（Q1–Q7＋INPUT-EV2 增补 Q1–Q5）。任务书＝`.zcode/plans/parallel-development-prompts-20261205c.md`「预备任务书 › INPUT-W」。
- 开工基线：HEAD=`d5d8787a`（HUD-W 收班段），工作树在途件＝UPRES-W（render/**、e0262/e0310.md、EVIDENCE.md）与他窗 `.zcode/plans/*` 增补——只读不碰。Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（与 e0335 班探针内置一致，零新取证不另跑）。

## 目标（六件，可各自成刀提交）

| 件 | 契约来源 | 落点 |
|---|---|---|
| (a) 鼠标路由分档 | e0335 Q3 鼠标路由全链＋E-0244 事实③ 互证 | `game_input/router_arms.rs`（新） |
| (b) 世界帧输入态机 | e0335 Q3 slot9/10/11/12＋门翻转体 0x6f34ebd0 | `game_input/worldframe.rs`（新） |
| (c) 模式族与框选信号 | e0335 Q2 模式族 vt/slot3 三臂/0x1a0068 布局/c9 主链 | `game_input/modes.rs`（新） |
| (d) 能力按钮事件臂与派发合同 | e0335 增补 Q1（INPUT-EV2） | `game_input/ability_button.rs`（新） |
| (e) 命令分发注册链 | e0335 增补 Q2（INPUT-EV2） | `game_input/cmd_dispatch.rs`（新） |
| (f) 拾取谓词与光标前置门＋布局锚 | e0335 增补 Q4＋Q5 ctor 清单＋Q3 锚 | `game_input/pickup.rs`＋`game_input/layout_anchors.rs`（新） |

新集成套件 `tests/battle_input_e0335.rs`（预期值机械解析两摘要＋探针源，不手抄）。

## 证据 ID 与依赖（只引不重取；零 REA job、零 War3.exe）

- 权威面：E-0335（e0335.md 全文＋INPUT-EV2 增补节）；验收向量＝`evidence/summaries/e0335-input-chain.txt`（54 断言，sha256 `b32e167e604ab27642d647a00ea7ada0a0acc86c647b9e74baffc1c85831eb75`）与 `evidence/summaries/e0335b-input-ev2.txt`（58 断言，sha256 `ab72840ce2d3dc30f5b6796c6f4ddc92d80929d21fd20f5e3db6bc94e85cb2ef`）；探针源 `evidence/parsers/probe_e0335_input_chain.py`／`probe_e0335b_input_ev2.py`（15 项注册表 expect 字典等机器可读值解析源）。
- 上游引证（不重取）：E-0262（事实①–⑦与勘误候选；候选④已翻回＝事实②原文维持）、E-0310 增补二（CCommandBar 记录侧／FindButton／COrderImm 构造体）、E-0244（路由器 CLIO 槽3）、E-0108、E-0210（fire 终端／观察者对／命令域）、E-0250（沿留①）、E-0328（0x6f272c50 可选判定、Enable*Select）、E-0327、E-0193a/d（CGameUI 成员表）。
- **raw 复用（查库，本刀新引证面）**：`evidence/raw/out-20261112000340-e162a-title-trigger-8sm8.json`（FUN_6f09b490 体，E-0244 在档复用件）＋`evidence/raw/out-20261116152411-ev-p1-mousehit-b-keydispatch-wkqx.json`（E-0244 job b：helper 族 14 体）——用于 (a) 臂级逐句转录与三级目标优先序定谳。

## 对拍结论与勘误处置（写码前定谳）

1. **三级鼠标目标优先序＝捕获[0x6fbb9d80]＞活动控件[0x6fbb9d90]＞接管者[0x6fbb9d8c]**（E-0335 口径）。raw 裁定：四个鼠标 helper（FUN_6f09bc10/bc80/bbd0/bd40）逐字同构 `9d80 若非零取之；否则默认 9d8c、9d90≠0 则覆盖` ⇒ 生效序 80＞90＞8c。**E-0244 事实③「80→8c→90」登记勘误候选**（嵌套 if 误读，未翻其档——归 E-0244 归属窗勘正）；`glue::mousehit::TargetChain::resolve`（capture→takeover→active）同波及，**glue/** 本窗不碰只登记**，本刀新模块按 raw 真序承载。
2. route.rs 现模型逐条对拍：页面/会话相位面（E-0094/E-0174/E-0244 消费）与 E-0335 不冲突（五臂目标＝UI 输入目标虚分派，非会话命令——`NOTE_MOUSE_SESSION` 句「无会话命令」口径维持）；route.rs 不动，新分档面落新子模块。
3. 总门 [0x6fb662e8]：键族臂用 `&1`、鼠标族臂（c8/c9/cb/cc/cd）用 `&2`；**ca（mousemove）臂顶层无门**（镜像写无条件后 FUN_6f09bc10 内亦无门）；0x40040064/65 键臂、0x40060068 臂无总门——raw 体逐句转录。
4. ca 臂镜像＝整事件 12 dword（e+4..e+0x30 → 0x6fb6630c..338）＋坐标缓存写（`_DAT_6fbb9e04=*(e+0x24)` 8 字节→e04/e08、`DAT_6fbb9e0c=0x43f9ffdf` 常量）——与 E-0262 事实⑥ 拾取缓存同源对合。
5. c8 臂＝FUN_6f09bb60：守卫 `(e+0x18 & ~e+0x14)==0`；接管激活支 `9d90==0 ∧ e+0x18≠0 ∧ 9d8c≠0 → call [9d8c vt+0x1c](1)`（slot7）；随后目标链→`[vt+0x38]`（slot14）。
6. 键查找链（FUN_6f099b70）＝`9d7c ＞ 9d98 ＞ 9d94 ＞ 9d88`（尾对嵌套 if 同形裁决：默认 9d88、9d94≠0 覆盖）；0x40040064 臂＝FUN_6f0cf660→目标 DAT_6fbb9d88→FUN_6f0996a0 广播（`[vt+0xb4]`（槽45）＋子链 `this[7]`（+0x1c 首链头）→`*(child+8)` 递归）；0x40040065 臂＝目标→`[vt+0x10]`（slot4 fire）。
7. (d)(e)(f) 契约全按 e0335 增补节（摘要 A–G 节有探针断言背书）；FUN_6f373160 比较器体未在档⇒拾取排序稳定性＝显式输入并登记。

## 不在本刀（证据未闭，零占位）

92 派生类的 +0x340/+0x344 覆写体与注入站；热键字符→按钮触发码换算站与聊天互斥门写方；slot5 链各模式注册序；[0x6fbb9d8c] 注册时机；fire 终端观察者对的构造方；FUN_6f373c00 逐句语义（骨架级不落行为码）。

## 文件面与接线

- 新增：`game_input/{router_arms,worldframe,modes,ability_button,cmd_dispatch,pickup,layout_anchors}.rs`、`tests/battle_input_e0335.rs`。
- 修改：`game_input.rs` 仅挂模块声明与 re-export 行。
- 既有套件：不改（跑红且确属被证据推翻才动锚，逐处注明）。
- bin/game_client/{windowed,frame_run,headless}.rs：**零接线改动**（本刀纯核模型无宿主入口需求，如后续需要另行披露）。
- 不碰：game_hud/**、hudframes/**、session_hud.rs（HUD-W）；render/**（UPRES-W）；menuflow/**、render/frameui/**、glue/**、font/**（菜单线）；world_runtime/unit_attrs/**、world_runtime/unit_anim/**；script_runtime/**。

## 验证（定向口径，全量未跑〔多窗口令 2026-12-05〕）

- 新套件先红后绿；预期值机械解析两摘要＋探针源（sha256 身份钉双摘要）。
- 回归清单（任务书点名 16 件，逐项勾对）：input_route_e0094_e0174_e0117、input_mouse_click_e0174_e0244、input_cmdqueue_e0174_e0210_e0219、game_input_e0094_e0213、mousehit_e0244、input_ring_e0174_e0231、input_stamped_tickread_e0174_e0231、client_input_winit_e0174、window_input_e0146、window_input_wndproc_e0174、battle_misc_ui_flow_e0328、battle_misc_ui_flow_e0328_bridge、battle_event_payload_e0328、battle_player_trig_geom_e0327、game_client_script、evidence_index_format；另按触及面 grep 域套件补全。
- `cargo check --workspace --all-targets`；单文件 rustfmt --edition 2021；定向套件与 check 在隔离树取数（git archive HEAD＋本窗文件，独立 target）。

## 实现范围（落码实录）

- 新增 `crates/war3/src/game_input/` 七子模块（各带内嵌单测）：
  - `layout_anchors.rs`——四布局锚常量与 CSelectionWar3 ctor 十三写站清单（结构化 `StationKind`，字节形只进测试断言）、键事件布局、刷新侧链锚；
  - `router_arms.rs`——(a) 路由分档纯核：`InputEventSnapshot`（事件体 12 dword）＋`InputTargets`（三级目标，生效序=80＞90＞8c）＋`route_mouse`（c8/c9/ca/cb/cc/cd 五臂逐句）＋`route_key`/`route_esc_main`（键族与 ESC 族控制流）＋`broadcast_walk`（先序递归）＋`resolve_key_target`；
  - `worldframe.rs`——(b) `WorldFrameInputState`＋`world_pickup_gate`＋`throttle_reset`＋`gate_flip` 两向写站账；
  - `modes.rs`——(c) 四模式 vt/slot3 三臂分派核＋`DragCompleteEvent`（布局域+消费门+`consume`）＋`PressArmShape`＋六宿主清单；
  - `ability_button.rs`——(d) `handle_event` 事件臂合同＋`DisabledDirectFireReadings::gate_open`＋`DirectFireRecord`＋`dispatch_walk` 键表走查＋`refresh_side` 刷新链；
  - `cmd_dispatch.rs`——(e) `REGISTRY_TABLE` 15 项＋`CommandRegistry`（64 桶 register/unregister/find）＋`wire_code`＋`wrapper_thunk`＋`CommandObject`＋`fire_terminal`；
  - `pickup.rs`——(f) `pick_nearest`（dist²＋稳定性显式输入）＋`cursor_class_gates` 前置门链＋CCommandBar 光标读法锚。
- `game_input.rs`：模块声明＋re-export 行（约 +30 行）。
- 新套件 `tests/battle_input_e0335.rs`（S1–S8 十测）。
- bin/game_client/{windowed,frame_run,headless}.rs：**零改动**（披露：本刀纯核模型无宿主入口需求）。
- 既有套件：零改锚。

## 验证结果（收班回填，实际输出）

- **先红后绿实录**：模块开发期主目录 `cargo check -p war3 --lib` 红 3 轮（TsHashTableSpec 缺 derive／tests 兄弟模块 `super::` 层级 E0433×4／E0797 模式入 assert_eq）＋新套件首跑红（4 过 6 红：s1 身份钉未做摘要／FUN_ 裸带 VA 走错解析器／探针行首含 vt 基 token／fromhex 偏移差一／s7 两处索引倒置／s8 行源错拿）——逐处修正后全绿；套件与模块均由「任务记录契约→两摘要/探针机械解析」驱动，未抄实现输出。
- **隔离树**（基 `d968a28c`＋本窗 9 文件，独立 target，junction testdata）：
  - 新套件 `battle_input_e0335` **10/10**（S1–S8 八节）；
  - lib game_input **49/49**；
  - 同域定向回归 **25 套件 228 测试 0 红**（SUITES-EXIT=0）：任务书点名 16 件逐项勾对全在〔input_route 10／input_mouse_click 2／input_cmdqueue 18／game_input_e0094_e0213 23／mousehit 4／input_ring 4／input_stamped_tickread 11／client_input_winit 7／window_input_e0146 4／window_input_wndproc 15／battle_misc_ui_flow 30／bridge 13／battle_event_payload 2／battle_player_trig_geom 6／game_client_script 7／evidence_index_format 5〕＋grep 补全 9 件〔camera_state 15／entry_cmdqueue 5／frame_driver 9／game_host_chain 5／replay_playback 8／save_complete_loop 3／selection_circle 2〔UPRES-W 落库版〕／world_entry 10／battle_input 10〕；
  - `cargo check --workspace --all-targets`＝**EXIT 0 零错**（警告全为他窗在途件既有：attack_chain unused doc comments／session_hud unused vars 等）；
  - 单文件 rustfmt --edition 2021 已跑（本窗 9 文件）。
- **全量未跑（多窗口令 2026-12-05）**。
- 环境红（非本刀回归）：主目录 lib `menuflow::lan_net::tests::host_advertise_and_client_discover_join_chat_over_loopback`＝6112 被占（netstat PID 13836 LISTENING＝在档环境红族）；隔离树未涉该套件。

## 账目清单

e0335.md 文末「消费注记（INPUT-W）」；对局台账新节（开工末节 R108→编码期间 ATTRPUB-W 落库 R109→本刀核号顺延 **R110**）；TRACKS.md TR-BATTLE 挂号句＋台账末节索引对局行＋前沿行⓪句；EVIDENCE.md E-0335 行开发列。收班报告列：已落各件、仍沿留、被改旧行为、定向套件实跑数字、全量未跑。
