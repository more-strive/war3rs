# DOTA-CINEGATE-W 任务记录（2026-12-17·battle 台账 R468·续棒写码窗＝tr-battle 可写刀第二件）

## 目标

续棒令：tr-battle 可写刀行第二件「HUD 显隐四态发射门」（E-0328 增补四③·ShowInterface/EnableUserUI·状态 CinematicUiState）消费落码。纯消费零 REA job。勿取面＝可写刀③ NormBox（DOTA-NORMBOX-W 新窗在办·e0333 域零触碰）/render/menu 台账。

## 查库（未消费面核实）

- `git grep ShowInterface|EnableUserUI|CinematicUiState|show_interface` crates/＝记录面 `world_runtime/misc_ui_flow/dialog_text.rs::CinematicUiState`（show_interface/enable_user_control/enable_user_ui 只写 interface_state/user_control/user_ui）＋native_table/dialog_cine 桥面——**game_hud/game_client 零消费命中**（e0328 增补四③⑥ 既核「全 crates 无 HUD 消费」）＝可写刀②空洞成立。
- 证据面全在档引用不重证：e0328 增补四③（ShowInterface `FUN_6f356480` 体级：入口 `[+0x180]∈{1,2}` 补间取消门/隐藏支/显示支/`FUN_6f34ebd0` 控制权面/alpha/帧槽站）＋增补四⑥（产品链路现状：windowed 首帧/first_frame/ctor 隐藏面）＋状态矩阵⑤。

## 实现范围（产品三件）

1. **新件 `crates/war3/src/game_hud/cine_gate.rs`**：①`show_interface_ops(ui, flag, fade)` 四支帧面 journal（EV3 逐站——入口补间取消前置门；隐藏支聊天条门/控制权面/CMinimap +0x624=0·+0x61c=1/[+0x3f4] vt+0xd0/三帧 +0x90=0·vt+0x64/fade>0 态 1 补间臂/fade≤0 态 3＋alpha 0＋FUN_6f09ca50＋[+0x400] vt+0xd4＋[+0x428]；显示支 FUN_6f34e0c0/ebd0(1,1,1)/FUN_6f392740/fade>0 态 2 补间臂后返回〔恢复完成站待核〕/fade≤0 态 4＋alpha 0xff＋CMinimap 恢复＋FUN_6f354fc0＋三帧计数承载）；②`gate_first_frame(interface_state)` 四态首帧发射门（0→Unset〔引擎默认未证〕/1,2→Unchanged〔完成站待核〕/3→Suppress/4→Emit）；③证据边界＝帧槽偏移到帧名映射未证（EV3 明令不得由偏移推断）＝journal 偏移承载不映射帧名、产品消费只落唯一已证映射显隐面（CinematicPanel·E-0193 ctor 隐藏成员）。
2. **`crates/war3/src/game_hud.rs`**（CRLF 异类·python 字节级保形双插）：+1 mod 行＋`HudRuntime::apply_interface_state_gate(&ui)`＝按门驱动 CinematicPanel 显隐面（E-0177 极性既有 `apply_cinematic_visibility`）——CinematicUiState 记录面 HUD 消费缺口（增补四③⑥）翻面。
3. **新套件 `crates/war3/tests/battle_hud_cine_gate_r468.rs`** 5 测：S0 摘要 sha 锚（e0328-dota-opening-hud.txt `3620d925…`——git show HEAD blob 权威面读＝skip-worktree 陈旧基盲区沿守）；S1 隐藏支两 fade 形逐站钉值；S2 显示支两形＋入口补间取消门；S3 四态决策；S4 HudRuntime 端到端（shown→面板显/hidden→隐/fadein·unset 维持 ctor 隐藏形；语料门先例 game_hud_e0209 bind 形）。

## 未决项

- 状态矩阵⑤未决维持：引擎 ctor 默认四态/控制权、首个可操作帧动态观察值＝他机/用户手动构造；CinematicPanel 触发源（FUN_6f392740 是否过场使能）；补间体四体（U-H3 raw MISSING）；fadein 小地图恢复完成站。
- 宿主运行期接线（windowed 每帧把 CinematicUiState 供入门面）＝触发源未证不自动接线（显式输入域维持）——域层消费面已落。
- 可写刀③＝DOTA-NORMBOX-W 新窗在办零触碰。

## 验证结果（实际输出）

- `cargo check -p war3` EXIT=0。
- 新套件 `battle_hud_cine_gate_r468`：**test result: ok. 5 passed; 0 failed**（EXIT=0）。
- 同域回归：`game_hud_e0209` 8/0、`battle_misc_ui_flow_e0328` 35/0 全 EXIT=0；lib 内建（cargo test --workspace --lib game_hud::cine_gate）3/0 EXIT=0。
- rustfmt --edition 2021 --check（cine_gate.rs/套件）CLEAN；game_hud.rs 双插 CRLF 平衡核（\r==\n）通过。
- 自检红三轮全自身面（套件误从 cine_gate 引私有 use 常量＝改 misc_ui_flow 源引用/内建断言自相矛盾〔state 3∉{1,2} 不命中前置门·ops[0]=ChatBarClearGate〕/bytes 字面量禁非 ASCII＝str+encode）＝机器读数为准钉值零改动。
- **全量未跑（多窗口令）**。

## 对账与取号

- fetch 后本地 HEAD=b35451a9（含远端 26d838d3·render R155 未推笔随带）＝battle 台账真身末节现读 **R467**＝取号 **R468** 零撞号。
- e0333.md 零触碰（DOTA-NORMBOX-W 并行窗在办域）；盘面 M 件＝他窗在途/BLOBFILE 伪影零触碰；共享档增量全走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。
