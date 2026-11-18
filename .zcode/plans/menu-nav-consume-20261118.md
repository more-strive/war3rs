# 菜单导航解锁刀：E-0270/E-0271 消费（SP 定时器回投+LAN 会话链+装载路+LMLoad 表）

- 窗口：war3rs-w19（写码窗，纯消费零新 REA job）
- 基：0c78a63b
- 日期：2026-11-18

## 目标

menuflow 交付窗沿留 §5 A1/A2/A3 + D1 消费：SP 五模式屏自然进入（case0x1a
定时器回投链）、MM case3 LAN 会话链最小模型（会话生成体域+失败投递 {5}+kind
分发）、通用装载原语尾接（FUN_6f2d8880→FUN_6f30e610 同尾）、LMLoad 八 case
表接入 cases/screenmgr/pageflow/pageface。

## 证据 ID 与依赖（全部在库，零新 job）

- **E-0270**（e0270.md）：事实② CEventTimer 布防原语 FUN_6f7c0480{+8 obj/
  +0x18 tag}、E-0170 泵到期直调 obj 槽3 CKeyEvent{+8=tag}；事实③ 布防站=SP
  case0x15（FUN_6f2c8e30）/case0x16（FUN_6f2c8d60）arm tag 0x1a、case0x14
  （FUN_6f2d94a0）arm tag 0x1b；模式钮只写 +0x2c0，切换由 0x1a 到期执行。
- **E-0271**（e0271.md）：事实① MM case3 三段（FUN_6f2b3110 对话框栈 push
  {+0x4c4 深度++、首入清离场旗 bit0}+FUN_6f30eda0 注册+FUN_6f30e610 LAN 会话
  生成体{BLIZ/IX86/0x1b、"unknown" +0x22c8、"Warcraft III" 双串、
  Maps\Download 回调对；FUN_6f840080==1→挂接，else→FUN_6f2fda50(1,{5},1)
  失败投递}）；后继=网络泵→MM case 族{0x15 kind 0/5→取串 0x100+弹窗回退；
  0x1c kind==1→延迟切屏 8}；kind=event+0x14。事实② FUN_6f2d8880 通用装载
  原语（9 参载荷对象写+尾接 FUN_6f30eda0+FUN_6f30e610 同一会话生成尾）；
  事实③ CLoading 槽3 三分支 {0=FUN_6f2da460,1=FUN_6f2d58b0,2=FUN_6f2cdba0}；
  事实④ +0x1f0=装载时间预算、槽3 case1 扣减消费。
- **E-0273**（e0273.md 事实⑥ D1——任务书归 e0271 域、实据在 0273 档，以档内
  实据为准）：LMLoad 槽3（0x6f2d22f0）八 case 全表；case1=FUN_6f2e4410(8)
  延迟切屏回 LMJoin；case7=离场旗|=1+SetScreen（E-0063 CALLERS 0x6f2d23a1
  行 [esi+0x178] 字段驱动）。
- 零桥复用：E-0122（SP 27 case 表/MODE_IDS）、E-0114/E-0121（MM 34 case 表/
  kind 分流/popupface 站点）、E-0102/E-0136（events[10] 注册对 OK/Cancel
  {0,1}⊆8-case 集）、E-0064（槽21 N 表 LMLoad=8/CANCEL_TARGETS 在库）、
  E-0063（CALLERS）、E-0008（屏枚举）、E-0124（LocalMultiplayerLoad.fdf 在档）。

## 证据契约（先于代码）

1. **timer 回投臂**（evtrt）：`arm_case_timer(screen,tag,site)`=FUN_6f7c0480
   模型（同 tag 重布防=拆旧替换）；`pump_case_timers`=E-0170 泵模型（到期→
   obj 槽3 CKeyEvent{+8=tag}→`dispatch_case(screen,tag)`）。delay 数值=
   FUN_6f2e9660 媒体时长运行期值未证——**不建模墙钟**，到期=pump 步显式承载。
2. **SP 导航**：dispatch_single_player 增 0x14/0x15/0x16 布防臂（arm 0x1b/
   0x1a/0x1a；隐藏对象步骤=Recorded 形状）；menuflow SP 入场（MM 延迟写 4
   边沿）→入场编排直达布防 0x1a（case0x16 布防体为承载；**0x15/0x16 分发
   触发序=运行期未证〔E-0270 未决①〕——入场步直达布防终态，结构化注记不
   猜中间连锁**）→pump 到期→case0x1a→`consume_delayed_single_player`→
   SetScreen([+0x2c0])。
3. **LAN 最小模型**（glue::lansession 新模块）：会话生成体域常量+结构
   （platform 标识/缺省名/挂接三字段/下载回调对）；`generate(attached)`→
   Attached|FailedDelivered{case 0x15, kind 5}；失败投递表 (channel 1,
   payload {5}, count 1)；kind 分发=MM case 族既有臂（0x15 kind 0/5→
   request_popup+Recorded 取串；0x1c kind==1→延迟 8 既有）。**逐网络消息→
   事件号/kind 映射=P3 未证面，Pending 如实**（同步内联合成回投=网络泵异步
   性的模型承载注记）。FUN_6f840080 门语义未证（E-0271 未决③）——outcome
   =显式输入（menuflow 菜单相位无网络栈→false 承载声明）。
4. **装载路**：FUN_6f2d8880 9 参载荷形状+尾接会话生成=lansession 常量域；
   CLoading 槽3 三分支+预算公式=常量登记（执行面=装载帧泵未建模，归
   loading/game_session 既有域，不在本刀扩）。
5. **LMLoad 表**：LM_LOAD_CASES 八行 handler VA 与 e0273 D1/raw 伪码逐行
   同址（0x6f2cd2e0/0x6f2e4410/0x6f2dbf20/0x6f2d4120/inline/0x6f2af140/
   inline/SetScreen）；屏域 15→16（LM_LOAD_BATCH）、ROUTE +10；case1=延迟写
   +0x178=8（写体=FUN_6f2e4xx0 家族形，消费点=case7 CALLERS 行——**FUN_6f2e4410
   体未投，写域=机械闭合注记**）；case7=离场旗|=1+消费 +0x178→switch；
   case4=离场旗|=1；pageflow 10 号臂（延迟字段屏形态）/pageface 双表加行。

## 验收预期

- 集成测 `menu_nav_e0270_e0271.rs`（真档 headless）：
  1. SP→Skirmish 全链：MM 点 SinglePlayerButton→入 SP+TimerArmed{4,0x1a}→
     点 SkirmishButton（+0x2c0=5）→pump→TimerExpired→Dispatched{4,0x1a}→
     ScreenSwitched 4→5（current==5）。
  2. SP 无点击到期：入 SP→pump→case0x1a→FieldUnset 结构化跳过（current==4）。
  3. LAN 失败支：MM 点 LocalAreaNetworkButton→case3→DialogStackPushed{首入
     清 bit0}+LanSessionGen{false}+投递 {5}→Dispatched{2,0x15}+PopupRequested
     （buffer 0x100）→current==2 不切屏。
  4. LMLoad 路由：route_case(10,1)→DelayedWrite{10,0x178,8}；route_case(10,7)
     →LeaveFlagSet+switch→current==8；handler VA 逐行同址断言。
  5. SP 布防臂：dispatch 0x15/0x16→TimerArmed 0x1a；0x14→0x1b；重布防替换。
- 既有面回归：closure 16/8 算术、ext 批次和、pageface/pageflow 闭合、
  pages_vertical SP 两步承载、menuflow 装配域 16 屏全绿；全量 `war3rs.ps1
  test`+`build` 零红零新警。

## 实现范围（改面锁死）

`crates/war3/src/glue/evtrt.rs`（timer 臂+SP 布防臂+MM case3/0x15 臂）、
`glue/lansession.rs`（新）、`glue/mod.rs`（注册）、`glue/cases.rs`+
`glue/cases/lm_load.rs`（新）、`glue/screenmgr/screens.rs`+`route.rs`+
`screenmgr.rs`（LMLoad 延迟消费+对话框栈域）、`glue/pageflow.rs`、
`glue/pageface.rs`、`menuflow/runtime.rs`（SP 入场+pump 联动）、
`crates/war3/tests/menu_nav_e0270_e0271.rs`（新）+波及测试数值更新
（closure/ext）。禁触他窗域。

## 未决项（消费中发现，登记退场）

- U-NAV-1：SP 0x15/0x16 分发触发序（入场连锁 0x14-0x16/点击后是否重布防）
  =E-0270 未决①原样沿留——menuflow 以入场直达布防承载，中间连锁不建模。
- U-NAV-2：FUN_6f2e4410 体未投——case1 写 +0x178 为家族形机械闭合（消费点
  CALLERS 行实锚）；补证归后续取证窗。
- U-NAV-3：逐网络消息→事件号/kind 映射=P3（E-0271 未决①）；FUN_6f840080
  门三体细面=未决③；FUN_6f2ed9d0/FUN_6f154da0=未决④。
- U-NAV-4：CLoading 槽3 三分支/预算执行面=装载帧泵未建模（常量登记），
  归 loading/game_session 域后续刀。
- U-NAV-5：LMLoad 槽55 字段域未对表（E-0243 八屏表无 10 号）——名绑定承载，
  同 BN Main 15 口径。

## 验证结果（收刀时填）

- 触及套件（隔离 CARGO_TARGET_DIR 实际输出）：menu_nav_e0270_e0271 **9/9**；
  menuflow lib **21/21**（含本刀三新测：SP→Skirmish 真档鼠标全链/入场零点击
  到期停留/LAN 失败支）；war3 lib **492/492**；screenmgr_closure **6/6**（16/8
  算术改）+screenmgr_ext **11/11**+screenmgr_loading **6/6**+p1_page_flow
  **9/9**+pages_vertical 4+glue_cases 23+p0_pages 5+screenmgr_bnet 4+
  ctrlrt_kbdnav 6+slot55_ext 6+dialog_replay 3+loading_vertical 6+
  p1_menu_chain 6+preview_runtime **7/7**（不支持样本 10→16 随屏域扩张改）。
- 波及测试勘正清单（屏域 15→16 联动，均为本刀合法改面）：closure 三处
  （15/9→16/8+route expected+号集 extra 4→3 屏+语义表 13→14 张）、ext 两处
  （批次和+EXPECT 名册）、p1_page_flow 一处（不支持样本 10→17）、
  preview_runtime 一处（三面门样本 10→16）、screenmgr_loading 一处
  （支持面计数）、screenmgr/tests 一处（未扩屏样本 10→16/17+陈旧注释勘正）。
- 全量 `war3rs.ps1 test`：第二轮 **258 套件 2593/0、exit 0**（首轮红=
  screenmgr_loading 计数+preview_runtime 样本两处屏域联动，修后复跑全绿）。
- `war3rs.ps1 build`：**exit 0**。menu_preview 特性编译（render+fontraster+
  win32 --bin menu_preview）：exit 0。
- 零新警（触及面 cargo check 5 警告全为既有他窗命名/dead_code 面）。

## 落刀记录

- 提交：8c9f41b2（rebase 后哈希；rebase 前本窗原提交 b7946799 基于 0c78a63b）。
- 竞速实录：commit 后 CAS 前验拦截——main 已被他窗推进至 db0661a5（E-0276
  anima 消费刀+E-0275 font 补记三提交）；`merge-base --is-ancestor` 先验
  失败即止（未误落）。撞面=仅 docs/EVIDENCE.md+docs/TRACKS.md 共享文档
  （不同行段，rebase 自动合并零冲突）；`git rebase refs/heads/main` 后
  合体树复验（menu_nav 9/9+menuflow 21/21+lib 496/496——他窗 anima/font
  四测并入）再落。CAS：BEFORE=db0661a5→main=8c9f41b2，status 残留=0
  （孤儿树 index 复位铁证）。
- 全量验证均在隔离 CARGO_TARGET_DIR（D:/code/GameCode/war3rs-w19-target）
  执行；主树零触碰。
