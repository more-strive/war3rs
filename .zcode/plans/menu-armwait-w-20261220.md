# 任务记录：MENU-ARMWAIT-W（glue 台账 R521·消费落码·arm_wait 屏绑定 BudgetTimer param 勘正落码）

窗口：war3rs glue/menu 线写码窗（ZCode 派工体系·GLM-5.3-Flash）。调度基点 HEAD=3ef5fb247（开工 fetch 后 HEAD==origin/main==3ef5fb247）。
任务面＝menu 台账 R520 节沿留移交④（「arm_wait 屏绑定接线＋BudgetTimer param 勘正落码·可写刀已挂 tr-glue·写码窗」）＝tr-glue 可写刀行「loadingpump arm_wait 定时器精化落码（R520 新挂）」消费落码。

## 目标

按 docs/evidence/e0271.md 增补·SEQ-EV（R520）把 loadingpump arm_wait 定时器三件落产品面：

1. **ArmTimer/WaitTimerArmed 补 screen 字段**（evtrt::CaseTimer.screen=1 承载合法化——obj 槽即屏）；
2. **BudgetTimer.param_nonzero 勘正**（机读 param=+0xc=0→到期拆支单发；勘正 M-MISC-W1「case1 以 this 为 param⇒恒非零」读法反转）；
3. **case1 双 arm 站语义注记**（0x6f2d5954 正延迟支／0x6f2d5996 零延迟三步链）。

验收入口＝loadingpump 既有套件＋arm_wait 单测扩展＋同域回归＋触及面 cargo check。

## 证据 ID 与依赖（全部在库·零新 REA job）

- **E-0271 增补·SEQ-EV（R520·提交 3ef5fb247）**＝本刀唯一新消费证据节：
  - 屏绑定钉值：arm 站 0x6f2eda0c..0x6f2eda1d 栈构 {push 0/push esi/push 2/push ecx→lea ecx,[esi+0x16c]→movss [esp],xmm1→call FUN_6f7c0480}＝实参 {delay=remaining, tag=2, obj=this=CLoading, param=0}；写域五字段 {+8 obj,+0xc param,+0x10 delay,+0x14 柄,+0x18 tag}（e0287 事实⑮ join）；obj=CLoading（主 vt 0x6f9836d0·RTTI '.?AVCLoading@@'）＝SCREEN_EVENTS[1]＝屏 1；到期 thunk 0x6f7c0560 直投 obj vt+0xc 槽3（[0x6f9836dc]=0x6f2d1f00）无表查。
  - 勘正节：机读 param 槽＝+0xc＝[ebp+0x14]=0（栈构第 4 参 push 0；this 是 obj 槽 +0x8 第 3 参）；到期 thunk `cmp [edx+0xc],0` ==0→FUN_6f7c0420 拆支＝单发定时器；param≠0 才走 FUN_6f7c0500 重布防；受影响＝loadingpump.rs BudgetTimer 注记与 param_nonzero=true 承载。
  - case1 双 arm 站：FUN_6f2d58b0（[0x6f2d58b0,0x6f2d59bf) 271B/81）内 FUN_6f2ed9d0 恰 2 站 {0x6f2d5954 正延迟支（remaining>[0x6f950d84]=0.0f 门 0x6f2d5943 comiss/jbe 后·延迟=xmm0=remaining）｜0x6f2d5996 零延迟支（FUN_6f30e910()==0·[esp]=eax=0·三步激活链执行、定时器不建〔comiss 门 0x6f2eda0a jae〕）}；两站后各自 mov eax,1; ret 4。
  - timer 静态面：ctor FUN_6f7c0290 23B/5；静态事件模板 0x6fb6a964 {vt 0x6fa5d8e0 RTTI .?AVCEventTimerEvent@@＝「CKeyEvent」非正式称谓机读钉·tag=−1}；拆布防 FUN_6f7c0420 52B/13 五字段复位；重布防 FUN_6f7c0500 51B/17 Saved 五域重灌（栈序 {delay,tag,obj,param} 与 arm 站同构）。
- **E-0271 事实⑮／E-0287 事实⑮**＝CEventTimer 族六体既有承载（loadingpump.rs 常量组既档，零改动）。
- **E-0238⑦**＝预算初值算式（budget_from_texts 既档，零改动）。
- **在库探针锚**＝evidence/parsers/probe_e0271c_menu_seq_ev.py（277/277 SELF-CHECK PASS·摘要 evidence/summaries/e0271c-menu-seq-ev.txt sha256 778e75ee…6179 28767B 纯 LF）＝本刀钉值源（消费窗机械转录，零手抄新值）。
- **Game.dll sha256 e04d1716…0c3a**＝在库探针动前实跑锚（本窗零启动零 attach——纯静态消费）。
- **单源 join**：`glue::events::SCREEN_EVENTS[1]`＝{index:1, class:"CLoading", slot3_va:0x6f2d_1f00}（crates/war3/src/glue/events.rs:199-206 既档）＝屏绑定机读链同值 join；`glue::evtrt::CaseTimer{screen,tag,armed_duration,deadline}`＝screen 同名位单源（crates/war3/src/glue/evtrt.rs:382-391）。

## 证据契约（写码前钉定）

1. `ArmTimer` 局部三字段形 {tag, armed_duration, deadline} 升格四字段 {screen, tag, armed_duration, deadline}——`screen: u8`=1（=evtrt CaseTimer 字段序同名位；屏绑定＝obj 槽即屏：obj=CLoading＝SCREEN_EVENTS[1]，到期 thunk 直投 obj vt+0xc 槽3 无表查→screen=1 承载合法化）。字段序对齐 evtrt::CaseTimer。
2. `WaitTimerArmed` 事件补 `screen: u8`（取数记录同步）。
3. `BudgetTimer.param_nonzero` 承载勘正：case1 机读 param=+0xc=0 ⇒ 两处构造 `true`→`false`；doc 改读「到期 thunk cmp [edx+0xc],0：==0→FUN_6f7c0420 拆支＝单发；param≠0→FUN_6f7c0500 重布防」；历史节原文不回改（勘正候选节在档 e0271 SEQ-EV）。
4. `budget_timer_expired` 到期路勘正：param_nonzero=false→**不产 TimerRearmed**；改产 `TimerDisarmed`（thunk 拆支＝FUN_6f7c0420）于 KeyEventDelivered 之前；随后完成体 pump_case2 内既有 TimerDisarmed（产品链一致：case2 完成体亦先 FUN_6f7c0420＝双拆幂等）。
5. case1 双 arm 站语义注记＝常量钉（CASE1_ARM_SITE_POSITIVE_DELAY/CASE1_ARM_SITE_ZERO_DELAY/CASE1_REMAINING_GATE_ADDR/ARM_STATION_WINDOW/CLOADING_MAIN_VT/CLOADING_SLOT3_VT_CELL/ARM_WAIT_SCREEN）＋arm_wait doc 注记；**pump_case1 分支结构零改动**（双 arm 站＝语义注记面，会话结束支行为改写不在本刀范围——R520 证据未逐支转录 case1 全体）。
6. 新常量零重证：全部值自 e0271 SEQ-EV 节机械转录；SCREEN_EVENTS[1] join 用现有单源断言（events.rs 既档）。

## 验收向量（开写前钉定）

- V1：`arm_wait(true,1,5.0,100.0)`＝{steps 3 条依序, timer=Some(ArmTimer{screen:1, tag:2, armed_duration:5.0, deadline:105.0})}。
- V2：零延迟承载形（0x6f2d5996 支）：`arm_wait(true,1,0.0,now)`＝steps 3 条、timer=None（comiss 门 jae 不建柄）；负延迟同形。
- V3：pump_case1 等待支（remaining>0）：log 含 WaitTimerArmed{screen:1, tag:2, armed_duration, deadline}；budget_timer=Some(BudgetTimer{tag:2, armed_duration, deadline, param_nonzero:false})。
- V4：budget_timer_expired（case1 形 param_nonzero=false）：序＝TimerDisarmed（thunk 拆支）→KeyEventDelivered{tag,delay}→TimerDisarmed（完成体）→FullScaleSubmitted（装载中）→Completed；全程零 TimerRearmed。
- V5：常量钉值：CASE1_ARM_SITE_POSITIVE_DELAY=0x6f2d5954／CASE1_ARM_SITE_ZERO_DELAY=0x6f2d5996／CASE1_REMAINING_GATE_ADDR=0x6f950d84／ARM_STATION_WINDOW=(0x6f2eda0c,0x6f2eda1d)／CLOADING_MAIN_VT=0x6f9836d0／CLOADING_SLOT3_VT_CELL=0x6f9836dc／ARM_WAIT_SCREEN=1；CLOADING_SLOT3_VT_CELL 值经 SCREEN_EVENTS[1].slot3_va（0x6f2d1f00）跨源对合断言（[vt+0xc 槽3]＝SCREEN_EVENTS[1].slot3_va 同值）。
- V6：既有套件 join：menu_misc_ev3_consume1 l3_arm_wait_pure_core（ArmTimer 字面量补 screen:1）；slot55_loading_band_e0287b timer pins 扩展（新常量＋t.screen==1）。

## 实现范围（触及面）

- `crates/war3/src/glue/loadingpump.rs`：常量组补钉＋ArmTimer/WaitTimerArmed 补 screen＋BudgetTimer 勘正（doc+两处构造值）＋budget_timer_expired 到期路勘正＋arm_wait doc 注记＋lib 内建测扩展/改写。
- `crates/war3/tests/menu_misc_ev3_consume1.rs`：ArmTimer 字面量补 screen:1（机械 join）。
- `crates/war3/tests/slot55_loading_band_e0287b.rs`：timer pins 扩展新常量钉。
- 其余 crates 零触碰；evtrt.rs 零改动（CaseTimer 单源原样）。

## 验证口径（多窗口令）

定向套件：lib loadingpump 内建测＋menu_misc_ev3_consume1＋slot55_loading_band_e0287b／_d／slot55_band_chain_e0287e＋loadchain_e0338＋menu_lmload_savedgame_e0338＋loading_screen_e0165_e0238_e0338＋menu_nav_e0270_e0271＋menu_timer_wallclock_e0270；触及面 `cargo check -p war3 --lib`；rustfmt 三触及件。**全量未跑（多窗口令）**。

## 未决项

- pump_case1 会话结束支是否应改走零延迟 arm（FUN_6f2ed9d0(0)）再满标度——R520 证据只钉双 arm 站、未逐支转录 case1 全体（0x6f2d59bf 界内满标度支位置未钉），本刀按注记承载不改分支；余面归取证窗（case1 全体逐支 SEQ 归域窗沿留）。
- timer 静态面补钉（ctor/模板/拆布防/重布防 own-body 值域）随 R520 在档，本刀只承 CKeyEvent→CEventTimerEvent 非正式称谓注记，不改常量名（改名归域窗勘正笔）。

## 验证结果

- lib loadingpump 内建测 **8/8**（新增 arm_wait_screen_binding_and_dual_arm_sites；budget_timer_expiry_case2 改写后绿；budget_tick_branches 更新断言后绿）。
- menu_misc_ev3_consume1 **11/11**（l3_arm_wait_pure_core ArmTimer 字面量补 screen:1）。
- slot55_loading_band_e0287b **23/23**（timer pins 扩展七常量钉＋SCREEN_EVENTS[1] 跨源对合；c5_case2_expiry_chain 勘正改写＝旧「case1 以 this 为 param⇒恒非零形」断言反转）。
- 同域七套 **59/0**：slot55_loading_band_e0287d 17＋slot55_band_chain_e0287e 7＋loadchain_e0338 10＋menu_lmload_savedgame_e0338 6＋loading_screen_e0165_e0238_e0338 5＋menu_nav_e0270_e0271 9＋menu_timer_wallclock_e0270 5。
- `cargo check -p war3 --lib` EXIT 0 零警告；rustfmt 三触及件 CLEAN（--check 复核过）。
- `cargo test -p war3 --test evidence_index_format` **6 passed**（受保护 swap 跑法：备份→swap 入 ev.blob→跑→恢复→sha256 对拍 IDENTICAL·盘面零触碰）。
- 全量未跑（多窗口令）。
- 期中红三笔全自身（机器读数零改动）：①slot55 新 assert 消息串含字面 `{}`（「实参 {delay,…}」）＝格式串花括号须转义坑——消息串改写去花括号；②c5_case2_expiry_chain 旧读法断言红＝勘正对象即本刀（按 R520 勘正节改写）；③e0287b import 手工分组超宽＝rustfmt 重排后 CLEAN。
- 共享档 blob 构造断言全过：台账 R521 节头零占用＋纯尾追加；e0271 纯 LF 尾追加；tr-glue 刀行标记恰 1 处＋前沿锚恰 1 行＋未触区逐行恒等断言；EVIDENCE index-row 恰一行差＋CR 总数 397 守恒＋新行继承 CRLF 终止。
