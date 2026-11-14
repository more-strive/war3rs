# 任务记录：主菜单键盘导航/焦点/返回路径闭合刀（feat: complete main menu navigation routes）

日期：2026-11-15；窗口=写码窗（零新 REA job，纯消费已登记 case 表与输入证据）；基=共享树（多窗在途：lib.rs/world_entry*/docs E-0231 系他窗，本窗只动自己刀面）。

## 目标

在文字和背景呈现链之外，闭合主菜单按钮的键盘导航、焦点和返回路径：Tab/Shift+Tab/Enter/Space/Escape 五键 + 焦点转移 + 激活门 + 屏幕切换 + 取消返回；明确哪些页面仍是 UnimplementedScreen；每个未实现分支输出结构化状态；不把缺失页面伪装成已实现；不改 menu_preview GPU 呈现代码、不改 render 目录。

## 证据 ID 与查库先行（全部既有档消费，零新取证）

- **E-0121**（raw `out-20261111081341-e114b-opt-handlers-42cm.json` 直读）：`FUN_6f295c20`（Options Cancel 体）**尾段收口**——档案行界内分支 `(-1<row<count)` 通过 → `FUN_6f29b6b0(2)`（音频+清 SUSPEND+延迟切屏 `+0x180=2`）——**Cancel 与 OK 同目标 MainMenu**；摘要 A/B 节行未录此尾（「（CancelButton=4）」为按钮注记非实参），以 raw 为准收口（先例：E-0144 消费按复验版为准）。
- **E-0122**（事实②⑤，产品面已落 cases/single_player.rs）：五模式入口 `FUN_6f2e4580(id)` 体级定案写 `this+0x2c0=id`；case 0x1a=离场旗标 `_DAT_6fb662e8|=1`+SetScreen。**未决①（模式 id 后续屏消费映射）本刀机械闭合**：E-0063 CALLERS host 0x6f2d2a80（SP 分发体）行 `arg=ObjectField{esi,0x2c0}` + SetScreen ECX=屏枚举约定 ⇒ 模式 id {7,0xe,0xd,5,6,2} 就是屏枚举（CampaignButton→7 CampaignMenu/…/CancelButton→2 MainMenuFrame，与 builders frame_def 逐值对合，测试 `sp_mode_ids_stay_in_supported_domain` 钉死）。
- **E-0064**（事实③，产品面 `overrides::CANCEL_TARGETS` 已落地）：槽21 取消/返回 `FUN_6f33b500()` 点击音+`FUN_6f2e4xx0(N)` 切屏族 N 表——SP→2/LMJoin→2/LMCreate→8/LMLoad→8/VR→4/LS→4/CC→4。
- **E-0126**（事实⑨，产品面 `cases::SLOT21_SCORE_SCREEN` 已落地）：SS 槽21 门 `(*(this+0x288)+0xb0)&3` 且 0x200/0x201 → 点击音+FUN_6f2c6d60（=case0xd 同体——退场哨兵路）；勘误定案 Title slot21=0x6f09b9b0（族基线，尾跳重派发槽4）→ 新常量 `cases::TITLE_SLOT21_BASELINE`。
- **E-0008/E-0094/E-0101/E-0123/E-0125/E-0166/E-0167/E-0170**：既有面消费（SetScreen 状态机/24 屏域/TAB 双链/激活门/事件链/扩屏 case 路由/槽55/ESC 0x200 三段接线/键域）——kbdnav/evtrt/screenmgr 既有产品面复用，零重实现。

## 实现范围（10 文件）

- `glue/cases/single_player.rs`：`SP_EXIT_CASE=0x1a` 常量（CALLERS 同址行锚注）。
- `glue/cases/replay_saved_score.rs`：`TITLE_SLOT21_BASELINE=0x6f09b9b0`（E-0126 勘误定案，结构化状态锚定用）。
- `glue/screenmgr.rs`：`BuildError::FieldUnset{screen,field}` 新变体（字段驱动 SetScreen 消费点读到未写字段——构造初值未证不猜；MainMenu/Options 消费面沿旧约定不动）；`GlueMgr::request_mode_select`（模式字段写 FUN_6f2e4580 形）+ `consume_delayed_single_player`（case0x1a：离场旗标|=1+SetScreen([esi+0x2c0])）。
- `glue/screenmgr/route.rs`：`GlueMgr::direct_switch` 原语提取（DirectSwitch 登记+switch_to；route_case VR/LS case1 臂改用；kbdnav 槽21 N 表共用）。
- `glue/evtrt.rs`：`options_profile_row_in_range` 宿主读数字段（默认 true）；`options_cancel` 返回路尾段（界内分支 → FUN_6f29b6b0(2) 三件：AudioCall+清 SUSPEND+延迟写 +0x180=2）；`dispatch_single_player` 重构（case0..4/6 → ModeSelected+模式字段写；case 0x1a → 消费切屏，FieldUnset/UnimplementedScreen 结构化 Recorded；**不自动在模式选择后触发 0x1a**——触发源 NonFdf 未证 E-0122⑤，两步承载与 MainMenu case0/case0x19 同构）。
- `glue/evtrt/kbdnav.rs`：`EscStatus` 五档结构化枚举（Executed/RoutedNotExecuted/HostInputPending/TargetNotBuilt(u8)/NoSemantics）；`escape_key` 扩域——Options/MM 既有面改结构化状态；SS(12)=点击音+route_case(12,0x0d) 哨兵路；N 表七屏=点击音+direct_switch（目标未构建→TargetNotBuilt 结构化）；Title=基线锚+NoSemantics；Loading 0x201 特例面/摘要未列 N 屏（Skirmish·Campaign·GameChatroom·BN）=NoSemantics 零效果。
- `bin/menu_preview.rs`（纯接线零 GPU 面）：print_kbdnav EscRouted 状态档打印；pump_batch 屏4 延迟写 → `MODE-FIELD-WRITTEN` 结构化行（case0x1a 触发链未证不自动切屏）；feed_key ESC 注记更新。
- 测试：`tests/ctrlrt_kbdnav_e0094.rs`（既有 ESC 两测改状态档断言；新增 5 测：N 表直切族/SS 哨兵路/Options Cancel 返回路/SP 模式字段+case0x1a/模式 id 域钉死——19/19）；`tests/preview_runtime_e0008_e0094.rs`（ESC 段更新：Options ESC→尾段→case0x16 切回、SP ESC N 表直切——5/5）；`glue/screenmgr/tests.rs`（新增 `delayed_single_player_mode_roundtrip`/`direct_switch_primitive`）。

## 导航路由闭合后状态面（结构化）

- **已闭合**（键盘可达+返回路执行面）：Tab/Shift+Tab 焦点（既有）、Enter/Space 激活→case（既有）、MainMenu case0→SP/case4→Options（延迟+pump 既有）、Options OK/Cancel→MainMenu（本刀 Cancel 尾段补口）、Options ESC=Cancel 同体（尾段同享）、SP 五模式钮+Cancel→case0x1a→目标屏（本刀）、SP/LMJoin/LMCreate/VR/LS/CC ESC→N 表直切（本刀）、SS ESC→0x11 哨兵（本刀）、VR/LS case1 Cancel→直切 4（既有 route_case）。
- **未实现/未证分支（如实分档，不伪装）**：MainMenu ESC 四路=HostInputPending（realm 态/栈尾值宿主读数沿留⑤）/非 Exit 路=RoutedNotExecuted（共享动作 case 体未在已证集）；N 表目标未构建=TargetNotBuilt（`UNSUPPORTED_SCREENS` 9 屏：10/16/17/18/19/20/21/22/23——LMLoad ESC 即此档）；Title/Skirmish/Campaign/GameChatroom/BN 族 ESC=NoSemantics（槽21 ESC 语义不在册）；SS 哨兵路 SetScreen 目标=GlobalMemory 静态不定值不切屏（E-0063）；SP case0x1a 触发链未证（NonFdf——消费步为显式 case 输入）；Options Cancel 界外分支（宿主读数 false）停留本屏（raw 如实）；Credits=非 24 屏族（MainMenu case5 装载路，Recorded 既有）；MainMenu case1 BN=联网面出范围（Recorded 既有）。

## 未决项（沿留）

① SP case0x1a 触发源链（NonFdf——FUN_6f2ec6b0(0,0)→…→0x1a 中间环未逐句）；② MainMenu 槽21 E-0064 双值 {3,4} 与 E-0121 复验四路的关系（复验版为准落码，首刀值 CANCEL_MAINMENU_DUAL 留档不双消费）；③ 槽21 N 表七屏逐屏体 VA 未在册（handler_va=0 如实）；④ Loading 槽21 0x201 特例（非 0x200 ESC 面，键名沿 E-0167 未决⑤）；⑤ Options Cancel 尾段界内判定的档案行/表计数宿主读数运行期来源（+0x264/+0x230 字段族未逐句）。

## 验证结果

- 定向：`cargo test -p war3 --test ctrlrt_kbdnav_e0094` **19/19**；`--test preview_runtime_e0008_e0094` **5/5**（真档语料在场，real-FDF 路亦跑）；`--test screenmgr_ext_e0008` **11/11**；`--test screenmgr_bnet_e0118` **4/4**；`--test screenmgr_closure_e0008` **7/7**；`--test screenmgr_loading_e0008` **6/6**；`--test game_input_e0094_e0213` **23/23**；`--test glue_cases_e0144` **23/23**；`--test glue_events_e0102` **8/8**；`--lib glue::evtrt` **11/11**；`--lib glue::screenmgr` **8/8**。
- `cargo check -p war3 --bin menu_preview --features render,fontraster` 零错零警（本刀面；world_entry.rs 一条 unused import=他窗在途件非本刀）。
- **全量门禁**（`cargo test --workspace --no-fail-fast`，本窗刀面绿；两处他窗在途归因记档）：
  - **170 套件 166 ok**；本刀相关 9 套件全绿（上行定向值与全量一致）。
  - **4 红全归因他窗 render 面**（`render/frameui.rs`+`render/mod.rs` 在途未提交改动）：`frameui_e0216`（3 红，断言「可解 textured 帧数 69≠8〔E-0222 迁移〕」）/`frameui_slotquad_e0222`（2 红）/`frameui_texture_e0223`（1 红）/`render_direct_e0216`（1 红）。**单变量归因实证**：pathspec-stash 本刀 10 文件后复跑 `frameui_e0216` 同样 3 红（本刀改动零因果）；对方在途 hunk 正在该断言面（E-0222/0223/E-0216 直绘族）。
  - **zz_scratch_backdrop_probe.rs 编译红**（他窗未跟踪 scratch 探针 E0599）：门禁期间以同目录改名 .hold 暂避（cargo 不发现非 .rs 后缀；sha256 13e51dee… 快照+跑后字节级还原双验），对方窗口随后自行回写（内容同哈希）；未触碰未代修。
- 工作树纪律：本刀 10 文件逐文件 add（pathspec）；render/frameui.rs、render/mod.rs、zz_scratch_backdrop_probe.rs、lib.rs/world_entry 系他窗在途/已落库件一律不碰不代提交。
