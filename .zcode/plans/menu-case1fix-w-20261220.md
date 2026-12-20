# MENU-CASE1FIX-W 任务记录（glue 台账 menu R523·消费落码窗 2026-12-20）

模型 GLM-5.3-Flash·ZCode 派工窗。调度基点 c3af9145f，开工 fetch 后 HEAD==origin/main==c1cc36b83（BATTLE-INPUTEV4 R589 已落库，与本面零交集）。台账末节现读 R522，本刀取 **R523**（「## R523」menu 台账零占用·件名谱 case1fix git grep 零命中）。

## 对账

- 任务面＝tr-glue 可写刀「loadingpump pump_case1 三分失效路勘正落码（待落码·R522 MENU-CASE1SEQ-EV 挂刀）」，R522（c3af9145f/1301562e0 同文案两笔）落库后无人认领（前沿行现读仍「待落码」），无判死前身。
- 盘面他窗在途件开工现读与避雷清单吻合（cam_follow/cam_followhit/e0335 系/regchain/sdbhost20/hitcc/q2sub 残留）——零触碰零卷入。
- **班中基点前移六笔**：87a391073（FOLLOWHIT-W2 battle R590）→43a3d2a5a（LEASEDEEP3 render R250）→426f7f20（补录）→b0431438d（REGCHAIN audio 轮 95）→35bb49869（INPUTEV5 battle R591·E-0335 行＝与本面 E-0271 行行级不相交）→462e54197（**CALLERHOST-EV menu R524·本地落库未推**：e0271 增补节/tr-glue 前沿/EVIDENCE E-0271 行/menu 台账 R524 节＝同档顺序落库；其消费 R522⑤ 余量面＝本窗沿留③面就此闭合；其提交明记 R523 本窗占谱让号改取 R524）。四共享档 blob 先建 b0431438d 后全量重建于 462e54197；E-0271 行增补格遇 160 顶按纪律先早段瘦身（「SEQ-EV 出口语义七体＋arm 屏绑定（R520）」删·承载=增补·SEQ-EV 节头 R520 在档机械核）再尾 token 追加（格 153≤160）。push 随带无害（形态⑱先例）。

## 目标

消费 R522·SEQ-EV2 机读三分裁定落码：pump_case1 else 支「≤0 或会话结束→无条件满标度直投+完成体（双投机械形）」勘正为三分失效路；pump_case2 双投注记同步勘正为两段条件门（装载门→mode 门）；模块头注记同步。

## 证据 ID 与资源依赖（全部在库，零新 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **docs/evidence/e0271.md 增补·SEQ-EV2 节**（R522·MENU-CASE1SEQ-EV）：三分裁定（§232）＋问句机读两半（§230）＋满标度支位置钉死（§231）＋armwait 门失败尾注记（§234）＋受影响面点名（§233）。
- **evidence/summaries/e0271d-case1seq-ev.txt**（12921B 纯 LF·sha256 e4791115…9180）：case1 81 条/armwait 30 条逐条真址 SEQ＋10 jcc 分支表＋census——本刀期望值源（机读，零手抄）。
- **docs/evidence/e0271.md 既有节 L75-76**：完成体门两段既档原文（`+0x1e4!=0∧FUN_6f30e910()!=0→FUN_6f2e72b0(2)`＋`FUN_6f30ecf0`）＝pump_case2 门谓词既档 join。
- Game.dll sha256 e04d1716…0c3a（在库探针锚口径；本刀纯静态消费零启动）。

## 机器分支结构（摘要件 branch table 逐条落位，写码依据）

```
注销 0x6f30fa20 → [esi+0x168]==4? je 0x6f2d59b5 合流尾 ret 1（早退支）
→ 媒体预滚（+0x18c 非零→0x6f18ed50(1.0)+0x6f184f00(0,0)）
→ 主链：[esi+0x1e4]==0? je 0x6f2d59a5（块 D·三分 c）        @0x6f2d5919/5933
   mode 读① 0x6f30e910 @0x6f2d5935 → ==0? je 0x6f2d5963     @0x6f2d593c
   remaining>0 门 comiss [0x6f950d84] @0x6f2d5943 → ≤0? jbe 0x6f2d5963
   → 正延迟 arm 站 0x6f2d5954 FUN_6f2ed9d0(remaining) → ret 1
复核段一 @0x6f2d5963：[+0x1e4]==0? je 0x6f2d59a5（块 D）
   mode 读② @0x6f2d596c → ==0? je 0x6f2d597e
   comiss 反序(0.0 vs remaining) @0x6f2d5978 → remaining≤0? jae 0x6f2d59ae 完成体直调（三分 b）
复核段二 @0x6f2d597e：[+0x1e4]==0? je 0x6f2d59a5（块 D）
   mode 读③ @0x6f2d5987 → !=0? jne 0x6f2d59a5（块 D·mode 复活）
   → 零延迟 arm 站 0x6f2d5996 [esp]=eax=0 FUN_6f2ed9d0(0) → ret 1（三分 a）
块 D @0x6f2d59a5：push 2 → call 0x6f2e72b0 站 0x6f2d59a9（直投(2)）
   → mov ecx,esi @0x6f2d59ae → call 0x6f2cdba0 站 0x6f2d59b0（完成体）→ 合流尾 ret 1
arm_wait 内（FUN_6f2ed9d0）：门 [+0x1e4]!=0∧[+0x168]!=4 → push 1(6a01) call 0x6f2e72b0
   ＝fullscale(1) 音频（≠满标度 2）→ 0x6f09c6f0 → vt 槽7(1) → comiss 0x6f2eda0a
   jae（delay≤0）→ 不建 timer
```

## 证据契约（写码前置）

- **C1 pump_case1 三分失效路**（SEQ-EV2 §232 三分＋§230/231 机读）：前置序不变（注销→早退→预滚）。else 支按单读数输入三分——①装载中∧会话结束（mode==0 稳定）＝零延迟 arm 承载：`arm_wait(装载中,slot168,0,now)`＝fullscale(1)+三步激活链·无 timer·无直投(2)·无完成体（块 C 机读）；②装载中∧会话活∧remaining≤0＝完成体直调（跳过 case1 直投(2)），投递(2)由完成体条件门承载一次；③非装载中＝case1 直投(2)＋完成体（完成体装载门关＝拆布防后直尾·不二次投递不通知）。正延迟支（装载中∧会话活∧remaining>0）与状态4 早退支不变。
- **C2 pump_case2 完成体门序**（e0271 L75-76 既档＋R522 tcomplete 门序 join）：FUN_6f2cdba0＝拆布防→装载门（+0x1e4）→mode 门（FUN_6f30e910()!=0）→投递(2)→通知（FUN_6f30ecf0）。两门皆过＝投递(2)+通知；门关＝拆布防后直尾：不投递、不通知（R522 三分 c「不二次投递不通知」机读）、完成态仍置位（本体已执行）。`session_loading`＝完成体执行时刻读数＝显式输入（case1 路传本臂读数；case2 到期路传到期时刻读数）。双投机械形注记撤销＝三路各单投。
- **C3 复用**（查库留痕）：ArmTimer/WaitTimerArmed screen 承载与 evtrt::CaseTimer 四字段形（R521 已落）原样复用；`arm_wait` 纯核签名/行为不变（consume1 l3_arm_wait_pure_core 依赖面零触碰）；LoadingEvent 枚举零增删（BudgetWait 文档域扩为双 arm 站·承载 remaining_ms=0 零延迟形）。CONVENTIONS 公共项目录检索 loadingpump/timer/装载＝零命中，无公共项可并，本刀域内独立实现。

## 验收向量（期望值源＝摘要件＋SEQ-EV2；全部模型级对拍）

- **V1 三分 a 会话结束**：budget=300·loading_active=true·pump_case1(0.0,false,0)→log=[BudgetUnregister, BudgetWait{remaining_ms:0}]；FullScaleSubmitted=0·WaitTimerArmed=0·Completed=0·completed=false·budget_timer=None。
- **V2 三分 b remaining≤0 会话活**：budget=10·last_time=0·loading_active=true·pump_case1(11.0,true,0)→log=[BudgetUnregister,TimerDisarmed,FullScaleSubmitted,Completed]；FullScaleSubmitted=1（单投）·completed=true·budget_timer=None。
- **V3 三分 c 非装载中**：budget=3·loading_active=false·pump_case1(1.0,true,0)→log=[BudgetUnregister,FullScaleSubmitted,TimerDisarmed]（直投序在完成体前·块 D 站序）；FullScaleSubmitted=1（完成体门关不复投）·Completed=0（不通知）·completed=true·budget_timer=None。
- **V4 正延迟支不变**：budget=10·last_time=0·loading_active=true·pump_case1(4.0,true,0)→[BudgetUnregister,BudgetWait{6000},WaitTimerArmed{screen:1,tag:2,armed_duration:6.0,..}]；budget_timer=Some{tag:2,armed_duration:6.0,deadline:10.0,param_nonzero:false}·completed=false。
- **V5 完成体门序·到期路（门开）**：V4 后 budget_timer_expired(true)→追加 [TimerDisarmed( thunk 拆支),KeyEventDelivered{tag:2,delay:6.0},TimerDisarmed(完成体拆布防),FullScaleSubmitted,Completed]；TimerDisarmed=2·TimerRearmed=0·FullScaleSubmitted=1（case2 直达单投）。
- **V6 完成体门关·到期路（mode 门关）**：同 V4 起 timer 后 budget_timer_expired(false)→TimerDisarmed=2·KeyEventDelivered=1·FullScaleSubmitted=0·Completed=0·completed=true（门谓词 mode 腿钉）。
- **V7 case2 直达·门开**：loading_active=true·pump_case2(true)→[TimerDisarmed,FullScaleSubmitted,Completed]·fs2=1。
- **V8 case2 直达·门关**：loading_active=false·pump_case2(true)→[TimerDisarmed]·fs2=0·Completed=0·completed=true。

## 实现范围

- crates/war3/src/glue/loadingpump.rs：pump_case1 三分重构＋pump_case2(session_loading) 门序勘正＋budget_timer_expired(session_loading) 线程＋模块头/事件文档/常量注记同步（模块头 case1/case2 两 bullet＋BudgetWait/FullScaleSubmitted/Completed 事件文档＋CASE1_ARM_SITE_ZERO_DELAY 注记＋arm_wait 接线注记）。
- crates/war3/src/menuflow/runtime/loading.rs：loading_budget_timer_expired(+session_loading)／loading_complete(+session_loading) 签名线程＋文档同步（触及面编译强制）。
- crates/war3/src/menuflow/loading_hold.rs：到期调用传 !world_ready（沿 hold 泵既档承载「装配未完成＝装载中」）＋模块头 case1/case2 描述同步＋**wait_arm 测试勘正**（见基线发现）。
- crates/war3/src/menuflow/tests.rs：loading_complete(true)（⑤）＋③/1839 处注释同步。
- crates/war3/tests/slot55_loading_band_e0287b.rs：c5_case2_expiry_chain 改 budget_timer_expired(true)（对拍）。

## 基线发现（本窗登记·同域勘正）

- **wait_arm_arms_timer_then_expires_into_completion 在 HEAD 已红**（预存，与本刀改动无关）：R520·SEQ-EV 勘正（机读 param=+0xc=0＝单发·零重布防）落码窗改了 lib 测试（budget_timer_expiry_case2/c5_case2_expiry_chain 已勘正）但漏改 menuflow/loading_hold.rs 同域测试——其仍 rposition 期望 `TimerRearmed`。本机语料在库实跑复现：`panicked at loading_hold.rs:229 重布防记录（param≠0）`（2 passed; 1 failed 基线读数）。本刀因签名线程触及该文件，一并勘正为单发形（TimerDisarmed thunk 拆支＋KeyEventDelivered·零 TimerRearmed）并在此登记成因。

## 未决项（承 R522 沿留·本刀不取）

- ①mode 复活/复核段非装载中 flap 微路（块 D 四入口中 entries 2/3/4＝mid-body 值翻转）：模型单读数显式输入不可表达逐站翻转；稳定路（任务书三分）已闭，flap 路沿留域窗（需逐站读数输入面）。
- ②armwait 门失败尾返回值未置（R522 §234 机读注记）：模型 arm_wait 门失败返 None 已承载语义；寄存器残留面＝落档不落码。
- ③R522⑤ 余量面（FUN_6f0572e0 三站宿主域）＝班中由 R524 CALLERHOST-EV 闭合（三站宿主域全谱·在库）＝本窗沿留③就此消账。
- ④运行期接线（arm_wait 到期真机时序/完成通知生产值源）＝运行期他机承原样；⑤preview_runtime_e0008_e0094 预存破编译欠账＋jass_vm_exec_e0211 欠账＝他窗域债·归属窗收口。

## 验证结果

- **lib 侧定向**：`cargo test --workspace --lib loading`＝**28 passed 0 failed**（含 glue::loadingpump 8/8〔budget_tick_branches/budget_timer_expiry_case2 重构改写＋余六测〕·menuflow::loading_hold 3/3〔含 wait_arm 勘正后转绿〕·menuflow::tests 装载两测＋同 filter 域 loading_band_fill/loading_visual/ingame/lansession 族）。
- **集成定向**：slot55_loading_band_e0287b **23/0**（c5_case2_expiry_chain 对拍）＋menu_misc_ev3_consume1 **11/0**＋loadchain_e0338 **10/0**（pump_case1 早退路同域）。
- **cargo check -p war3 --all-targets**：本刀五触及文件**零警告零错误**（lib test 6 警告全既档他域·opttabs 等，与 FOLLOWHIT-W2 窗读数同族）；EXIT 101 唯一阻断＝`preview_runtime_e0008_e0094` **预存破编译欠账**（E0308 master_flags WordView＋E0063 DefNode.tree_id 缺——自 e9df2f937 R268 CAM-CONSOLE 刀引入，其任务记录已登记同族欠账〔jass_vm_exec_e0211〕不代修；班中前移四笔 c1cc36b83..b0431438d 触及面核零交集）。**全量未跑〔多窗口令〕**。
- **rustfmt**：五触及文件 --edition 2021 幂等 CLEAN（loadingpump.rs 首查 DIFF＝本刀新增块格式，应用后复跑 CLEAN·行尾守恒 CR 0 纯 LF·33 hunks 全在本刀编辑域）。
- **rustfmt 后复跑**：lib loadingpump 8/8 绿。
