# COUNTDOWN-W 任务记录（2026-12-12，菜单台账 R205）

## 目标

消费 6b375c82（MENU-EV22，菜单台账 R203）E-0341 定谳面到倒计时显示承载：①屏 11 团队面板 1s tick 链（事实③）按 DOTA-START-W 相位壳承载形接线（EV22 ④ 登记的「相位壳跳过屏 11 tick 面（只登记不改码）」补承，仅证据闭合项）；②语料面承载注记（TIMER_COUNTDOWN∈GlobalStrings.fdf＋ChatroomTimerTick∈UISounds.slk）；③「取消钮」显示面负观察登记不造；④E-0341 九件未决沿留登记不取证。

## 对账（现读为准）

- 基准哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；sentinel clean；开工 HEAD 6b375c82（＝R203 收班点）。
- 台账末节开工实读 R203＝与任务书快照一致零转窗，顺延拟取 R204；**班中收口对账：并行窗 LOADCHAIN-EV5 已先落库取 R204**（88ae39f8，其提交明注本窗 countdown.rs 在途件零触碰零卷入）＋EVIDENCE-INDEX-W8（de03f1ac，已登记 E-0341 索引行；其明注 COUNTDOWN-W 在途 token 勿预登）——按并行窗同号配方（R247/R193 先例）**改号实取 R205**，四处（台账节/前沿行/任务记录/提交头）同步。
- 消费记录核对：EV22 ④「相位壳跳过屏 11 tick 面」无消费记录＝零重复落码，保号补承。

## 证据 ID 与依赖

- 主证据：E-0341 事实③（tick 体 FUN_6f2dd3d0 全形＋分派器 0x6f2d1b70 case 表＋武装 FUN_6f2d3950）、事实④（语料面＋host 呈现路径＋取消钮负观察）；摘要 `evidence/summaries/menu-ev22-countdown-face.txt`（53/53 双跑同哈希 `0ac8e21fe4c8a656…`）。
- 查库复引（零新 REA job 零新 E-ID）：E-0170（tag 即 case 号）、E-0100（FUN_6f7712e0 截断＝cvttss2si_i32 单源）、E-0246（FUN_6f090b00 miss dest 清空面）、E-0325 slot55（ChatTextArea +0x1fc/CancelButton=退房族）、E-0279（click_stations 站 0x6f2d_d4e2＋UISounds 单源 SoundInfoTable）、E-0129（play_click_sound 链）、E-0338 LMLOAD-EV S3/S6（game_type_flags 双形＋两源同交接）、E-0323 C5（(11,0)/(11,1|4) 臂既有承载）、CONVENTIONS §1（softfloat/cvtt 单源）。
- 承载先例：loading_hold.rs（停留泵纯逻辑+显式输入形）、runtime/timers.rs（CaseTimer 域）、assemble.rs（resolve_str 语料单源形）。

## 实现范围（行为改动清单）

1. **新模块 `menuflow/lan/countdown.rs`**：`ChatroomCountdownState`（+0x1bc 计数域 f32＋武装位；arm/tick/reset）＋`CountdownTickOutcome`（remaining_rounded=cvttss2si_i32(remaining+0.5f)；at_three=3.0f/at_two=2.0f；completed=remaining≤0 完成支〔jc 0x6f2dd418 fall-through 形〕）＋`PendingChatroomStart`（Host{game_type_flags}/Client）＋`format_countdown_line`（首 %d 替换；miss=空串）＋常量族五 f32 位型钉（6.0/1.0/0.5/3.0/2.0）；浮点全走 math::softfloat＋math::cvtt 单源；文件内 5 单测。
2. **`(11,0)` 臂重写**（runtime/lan.rs）：StartGame 点击→case6 武装面（countdown.arm＋tag2 1.0f 布防 CaseTimer (11,2)＋COUNTDOWN-ARM 行）→屏 11 保持不即切；下游四段（loading_gate_pending→切屏 1→loading_request_chain→PLAY-REQUEST-REGISTERED 两源同交接）整体移挂完成支新 `finish_chatroom_start`；多人 host_start_game 点击即时（事实① 0x0A/0x0B 瞬时过场）。
3. **新增 `(11,2)` tick 臂**：armed 门（杂散派发＝拆防登记）→tick→完成支（COUNTDOWN-DONE＋finish_chatroom_start）／tick 支（TIMER_COUNTDOWN 格式化→chat_area.append〔FUN_6f0b5a40 形〕→play_click_sound("ChatroomTimerTick")〔FUN_6f33bc20 形〕→COUNTDOWN-TICK 行→at3/at2 登记行〔未决⑤/⑧ 不承载〕→tag2 自重臂）。
4. **客机 `GameStarting` 臂同形**（pump_lan_net）：屏 11 在场→武装＋pending Client→完成支切屏 1（事实④ 全员同链）；非屏 11 语境既有即切面保持。
5. **退房族 `(11,1|4)` 清防**：tag2 拆防（arm_case_timer delay≤0＝FUN_6f7c0420 拆柄形）＋pending 撤销＋承载态 reset——原版拆除站未逐＝未决④⑥，产品工程清防声明。
6. **`MenuRuntime::pump_case_timers` 补 LAN 屏（8..=11）到期派发消费窗**：帧循环/headless/测试三驱动路直达该泵不经 pump_batch，泵内补跑 pump_lan_screens(timer_since)；pump_batch 路自带消费窗窗口序互斥零重复。
7. **语料面**：assemble 期 `TIMER_COUNTDOWN` resolve 入 `countdown_format`（miss＝空串＋COUNTDOWN-FORMAT-MISS 行）；`ChatroomTimerTick` 播音＝AudioDirector::play_click_sound；UISounds.slk 测试读取走 SoundInfoTable 语料域单源。
8. **case 表勘正**（glue/cases/lmjoin_chatroom.rs）：case2/6/3 三行语义按事实③ 改写（旧读「确认族弹窗/聊天网络/注销族」作废；VA 与 Confidence 不变零行为差）＋倒计时三体＋观察者接口表 slot4/首槽五 VA 常量（cases 根 pub use 既有形）。
9. **取消钮负观察**：不造取消钮（未决⑥ 原样）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `cargo check -p war3 --lib` EXIT=0 零警；lib `menuflow::` **148/148**；lib `glue::` **222/222**（含 `menuflow::lan` **29/29**＝e2e_t11 新测＋countdown 模块 5 测＋24 原测零回归）。
- 新套件 `menu_chatroom_countdown_e0341` **5/5**（T1 tick 体字节锚五钉＋常量族位型对合／T2 注册表锚＋case join／T3 tick 链向量／T4 语料面 GlobalStrings 行＋SoundInfoTable File/Dir/Volume／T5 格式化 miss 面）。
- 同域九套件零回归：menu_lan_e0325 8／screenmgr_ext_e0008 11／menu_tabring_e0325 6／menu_focusvis_e0325 5／menu_focus8_e0325 13／menu_lmload_savedgame_e0338 6／menu_lmload_e0338 5／menu_lan_ingame_e0325 5（四 StartGame 驱动点改「武装保持屏 11＋drive_countdown_to_loading 12 步＝6.0f 全链」形）。
- 测试 exe 拷 `%TEMP%\countdown-w-20261212\` 通道执行（cwd=项目根）；rustfmt 触及件落盘后 --check 幂等（runtime.rs 纯 CRLF 经 python CRLF-safe 落盘保形后 --check 零 diff）；行尾守恒（触及件 LF 保持／runtime.rs CRLF 保持）；git diff --numstat 增量方向零异常删除。
- 班中自检红五笔全自身修正：COUNTDOWN_TICK_CASE 常量落域错位（glue→countdown）／resolve 返回 &str 未 owned／`*cd` 误解引用／t4 War3Patch 无 UISounds.slk（改 war3.mpq）／slk 行查找改 SoundInfoTable entry 形。
- 已知在途波及（他窗域，登记不代修）：tick_exec state.rs 在途件使 death_source_e0263／variable_events_e0242／battle_boolexpr_e0211 三测试目标编译红＝归 tick_exec 域窗；本窗定向面全部绕开零受涉。

## 未决项

- E-0341 九件全谱原样接转（未决①-⑨ 归下一取证窗；未决④＝FUN_6f852150 体、未决⑥＝倒计时专用取消站与本窗承载面直接相关）。
- 产品侧新增沿留：①UISounds Volume=80 音量映射未逐（播音满幅 1.0＝play_click_sound 既有形）；②原版 chatroom→装载触发站（case3/FUN_6f852150 会话退出族体未逐＝未决④ 域）——产品完成支挂载为工程承载声明，不冒充原版站；③tag3 6.0f 保险定时器与 case3 超时支不承载（同未决④）；④FUN_6f28d4d0 广播面与 FUN_6f30e890 条件臂登记不承载（未决⑧）；⑤headless 脚本驱动进 StartGame 需 ≥240 帧（25ms×6s）方达交接（既有短脚本零波及）。

## 账目

crates/war3/src/menuflow/lan/countdown.rs（新件）＋lan.rs（mod 声明）＋lan/chatroom.rs（两字段＋复位）＋runtime/lan.rs（臂重写＋新臂＋清防＋finish）＋runtime/timers.rs（消费窗）＋runtime.rs（pending 字段＝python CRLF-safe）＋assemble.rs（解析＋初始化）＋glue/cases/lmjoin_chatroom.rs（勘正＋常量）＋lan/tests.rs（helper＋四驱动点＋e2e_t11）＋tests/menu_chatroom_countdown_e0341.rs（新套件）＋docs/evidence/e0341.md（消费注记）＋.zcode/plans/menu-parity-ledger.md（R205 节）＋docs/tracks/tr-glue.md（前沿行前置 R205）＋本任务记录；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰。

零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；他窗在途件（render walk·mod、tick_exec state M／evidence bstat× jobs 未跟踪件＝他窗取证域／pkg-fix 窗域）零触碰零卷入。
