# 任务记录：主菜单页面内容接缝刀（feat: close evidence-backed menu page content）

日期：2026-11-15；窗口=写码窗（零新 REA job，纯消费已登记 case 表/机制档；导航路由基=54c28573）；基=共享树（多窗在途：world_entry*/tick_runtime/spritelayers_e0233/netcmd 域他窗在途挡全量编译，本窗只动自己刀面五文件）。

## 目标

在导航路由（54c28573 五键全链）已闭合的基础上，补齐已有证据支持的主菜单页面内容与返回路径接缝：找出仍输出 FRAMEDEF-MISSING/UNIMPLEMENTED-SCREEN/DEFERRED 的页面并核对证据闭合面；覆盖确认框（CDialog 双门机制）、取消、返回主菜单与音频过渡；未闭合页面继续显式 Pending/Unimplemented；不改渲染后端与全屏背景层。

## 侦察结论（页面向现状，实测为准）

- **FRAMEDEF-MISSING：零**。15 支持屏（0..9,11..15）真档 FDF 全部装配成功（menu_preview --headless 实跑：SCREEN-BUILT 14 行+NO-DRAW Title；SCREENSET built=[1,2,3,4,5,6,7,8,9,11,12,13,14,15]）。
- **UNSUPPORTED-SCREEN：9 屏**（10/16..23）装配期显式行保持——逐屏未扩理由在 `screenmgr::UNSUPPORTED_SCREENS` 注记（缺 case 语义表或返回路径锚，非证据空白），本刀不扩入（任务项 4：未闭合页面显式 Pending 原样）。
- **DEFERRED：一处** `BNET-GATEWAYS-DEFERRED screen=2 value=0xf`（E-0121② 链体=MessageBox+FUN_6f2e64c0/FUN_6f2b44a0 体未投）——沿留不实现，显式行保持。
- 实际内容接缝四处（本刀刀面）：bin 激活路由门漏 BN Main(15)；evtrt Recorded 审计对扩屏十屏携假「未覆盖」注记；Options SUSPEND 行（0x10/0x14）与 tab 相位 case（0x0f/0x11/0x12）未接执行面；MainMenu case1 BN 初始化 SUSPEND 未执行面；确认框 slot3 双门缺（E-0170③）。

## 证据 ID 与查库先行（全部既有档消费，零新取证）

- **E-0121**（raw 摘要 `evidence/summaries/e0114-screen-event-semantics.txt` A/B 节直读）：Options case 0x10/0x14=共体 inline「SUSPEND|=1; return 1」【定】；MainMenu case1=FUN_6f2c8120 BN 连接初始化（BNET_CONNECT_INIT 串+注册链+**SUSPEND|=1**+FUN_6f09c700）【定】。
- **E-0167**（事实②⑤）：tab 三段切换序的相位即 slot3 case（淡出 tag0xf 到期→case 0xf 隐旧+布防 0x12→case 0x12→case 0x11 显新+入场 tag0x10）——`OptionsTabs::timer` 相位机既有产品面接线；slot3 evt≠0=FUN_6f0ac020 共享体（=QuickReplayConfirmDialog s3 同体）。
- **E-0170**（事实③）：共享双门体键 0x40120064（确认）→FUN_6f0abfc0 / 0x40120065（取消）→FUN_6f0abf80；确认→观察者查询→全局对→槽4 fire⇒宿主 case 0x21 链闭环；CBattleNetPatchDialog 双 vtable 0x6f983948/0x6f983a38。
- **E-0162**（事实⑤，经 E-0170 互证引用）：BN patch 对话框开窗链 case 0x1b(event+0x18==0x10)→FUN_6f2f1190（建帧存 +0x5f8+FUN_6f0ac090(0x21,this,1) 注册+显示++0x5d8=1）；确认链 case 0x21→FUN_6f2ce350 读 mode 三分支；**mode 写方静态零直写=运行期赋值**（E-0179 事实②定案）→分支选择不实现不猜。
- **E-0118/E-0123/E-0125/E-0126**（cases 表产品面）：BN Main 26 case join 表+VR/LS/SS/Skirmish 族 case 表——`cases_note` 消费源与 bin 路由门依据（`ROUTE_SCREENS`=EXTENDED 9 ∪ BN Main 15）。
- **E-0169⑤/E-0121③**（既有面零改动）：槽67 极性/槽21 分流输入宿主态沿留口径不变。

## 实现范围（5 文件）

- `glue/evtrt.rs`：
  - `cases_note` 扩屏十屏表消费（5..9/11..15 → 各 `cases::*_case` 查表；与 `ROUTE_SCREENS` 查表域同源）——Recorded 审计携真 handler VA+summary，「屏级语义表未覆盖」陈旧注记消口；路由执行面分工仍归 `GlueMgr::route_case` 不变。
  - `dispatch_options`：`0x0f|0x11|0x12` → `tab_seq.timer(case)` 相位接线（E-0167② 相位即 case；E-0170① tag→槽3 &CKeyEvent{+8=tag} 定案 tag=case 号）；`0x10|0x14` → SUSPEND|=1（共体 inline「return 1」口径；FALLTHROUGH_OPTIONS_MENU (0x10→0x11) 表记录不动，0x11 相位续跑不自动执行——沿留注记）。
  - `dispatch_main_menu`：`0x01` → SUSPEND|=1 执行面 + Recorded（串/格式化/注册链形状级沿留，handler_va=0x6f2c8120 如实）。
- `dialog/confirm.rs`：`ConfirmDialog::slot3(evt)` 双支（evt0→tick 倒计时体；evt≠0→共享双门体：0x40120064→DIALOG_CONFIRM+Echoed CONFIRM / 0x40120065→DIALOG_CLOSE+Echoed CANCEL / 余键 NoEffect）；`ConfirmEvent::Slot3Routed` 新变体；`patch_dialog` 锚族（E-0170③/E-0162⑤：双 vtable/开窗链 FUN_6f2f1190/宿主注册 FUN_6f0ac090/确认链 FUN_6f2ce350=case 0x21 handler 跨表同源断言/mode 字段 +0x16c 运行期赋值注记）；档头互证节补 E-0170。
- `bin/menu_preview.rs`（纯接线零 GPU/背景面）：`after_activation` 路由门 `EXTENDED_BATCH`→`ROUTE_SCREENS`（BN Main 15 激活分发接 route_case 出 CaseRouted/退场武装——此前漏 15 的内容接缝本体）；headless 脚本扩至九键（补 OptionsButton 步进→Enter 过渡入 Options→ESC=Cancel 同体→延迟尾段→pump 过渡切回 MM；覆盖取消/返回主菜单/音频过渡三面冒烟）。
- `glue/evtrt/tests.rs`：新增 4 测（options_suspend_rows/options_tab_phases_case_driven/main_menu_case1_bn_init_suspend/extended_cases_note_carries_table_semantics）。
- `tests/preview_runtime_e0008_e0094.rs`：新增 2 测（⑥ preview_bnet_main_activation_routes_cases：真激活链→Dispatched 16→route_case→CaseRouted join 表单源+case 0x19 退场武装 esi+0x168+ESC NoSemantics；⑦ preview_options_cancel_returns_to_main_menu_with_audio：ESC→Cancel 尾段延迟写→preview_pump→AUDIO-LEFT 3/AUDIO-ENTERED 2+SUSPEND|=1 前置断言）。

## 未决项（沿留不猜）

- BNET-GATEWAYS-DEFERRED 链体（E-0121② MessageBox+FUN_6f2e64c0/FUN_6f2b44a0 体未投）。
- Options 0x10→0x11 相位续跑执行（FALLTHROUGH_OPTIONS_MENU 表记录 vs raw「return 1」口径张力——按 raw 不自动执行，归 E-0121 归属窗复核）。
- BN patch 对话框 mode 三分支执行面（mode 运行期赋值 E-0179；kbdnav RealmRelaunch 维持 RoutedNotExecuted）。
- 确认框触发链（OptionsConfirm 倒计时初值写入方未证——`arm` 显式输入承载不变；开窗链=BN 状态机运行期数据不可达）。
- SP case0x1a 触发源链/MainMenu 槽21 四路宿主态/N 表七屏体 VA（54c28573 沿留口径原样）。

## 验证结果（实际输出）

- `cargo test -p war3 --test ctrlrt_kbdnav_e0094` → 19 passed。
- `cargo test -p war3 --test screenmgr_ext_e0008` → 11 passed。
- `cargo test -p war3 --test screenmgr_bnet_e0118` → 4 passed。
- `cargo test -p war3 --test preview_runtime_e0008_e0094` → 7 passed（5 既有+2 新）。
- `cargo check -p war3 --bin menu_preview --features render,fontraster` → Finished 无错。
- `cargo test -p war3 --lib` → 203 passed（199+4 新）。
- 邻接回归：glue_cases_e0144 23/p0_pages 5/dialog_e0089 9/dialog_assembly_e0178 12/gameover_e0177 10/screenmgr_closure 7/screenmgr_loading 6/glue_cases_esc_e0192 7 全绿。
- headless 冒烟实跑：MM→SP→ESC 回 MM→Options→ESC Cancel 尾段→回 MM 全链 SCREEN-SWITCHED/AUDIO-LEFT/AUDIO-ENTERED 序在案；final-current=2。
- 全量 `cargo test -p war3` 被共享树他窗在途件挡编译（spritelayers_e0233/world_entry 域 E0596/E0716/E0432 移动面，非本刀文件）；收口归他窗落库后，本刀面定向+邻接 12 套件全绿。
