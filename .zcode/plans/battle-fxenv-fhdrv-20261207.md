# FXENV-FHDRV-W 任务记录（2026-12-07 对局线纯消费写码窗：E-0313 增补（FXENV-EV6，R153）帧驱动消费接口——UI 树逐帧走查派发建模）

## 目标

消费 docs/evidence/e0313.md「增补（FXENV-EV6，R153，提交 1130636d）」§A 的走查容器体定谳，
把产品帧宿主步（drive.rs，R127 FXHOST-W 接线／R136 EV4-W 光照读序窄接线）按走查链重锚：
帧宿主 FUN_6f368480 的调用语境＝走查容器 FUN_6f099210（157 vt 共享安装槽 9）对根实例
（CGameUI）槽 11 自派发（站 0x6f099446）＝**非独立入口**；按证据补「槽 12/13 自派发序＋
子链槽 9 递归」模型面；槽语义表注记接入（只注记无臂域不建模）。

## 证据 ID 与资源/REA 依赖（查库命中即引，零重复取证）

- E-0313 增补（FXENV-EV6，R153）§A/§C/§D——docs/evidence/e0313.md（HEAD blob 561–599 行）；
  摘要 evidence/summaries/e0313f-fxenv-ev6-static.txt（sha256 b12cb15763c6188867263958b3122259
  b5448488d8479b046293f71d634a0036，184/184，本窗实读复核同哈希）＋raw 六件＋job 五件（在库）。
- 在库 raw 消费：evidence/raw/out-20261111025442-e94a-event-up1m.json
  （items[7]＝FUN_6f099210 伪码全形 5,323 B——EV6 §A 查库命中表「e94a-event（0x6f099210）」
  即此件；本窗逐行抽读＝走查体机械锚权威）。
- E-0313 增补（FXENV-EV5，R147）§A（CGameUI vt 0x6f98dcd0 槽 11/12/13 全表＋帧宿主可达性
  三通道负结论＋槽 12 FUN_6f3681c0 体 [+0x390] 读站在档）、§C（帧宿主门 FUN_6f0a2300＝
  [esi+0x108] 门、+0x390 AsyncIdle 累计钟）；增补（FXENV-EV4）E 节（槽 7/8 读序已落码面）。
- E-0231 事实G（IdleTick 累计写站 FUN_6f361830；cgameui getter 门同型）——既有 drive.rs 注记在档。
- 槽语义宿主槽族表：daynight.rs `MERGE_WRITE_WRAPPER_SLOT_DISTRIBUTION` 注记（U13-W R157
  已落：槽 0 全屏 quad／槽 1 Ping＝PingColor/PingAttackColor MiscData+0x28 步长 16 项环／
  槽 4/5 控件位尺寸 0x6f094e00／槽 7/8 精灵锚点读）——本窗只做接入注记（指向），不重复不建模。
- 零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID（纯消费窗）。
- 开工核对：War3.exe sha256 487622df…5e0f2 ✓、Game.dll sha256 e04d1716…0c3a ✓（certutil 同值，
  本窗 sha256sum 实测）；双二进制与任务书、EV6 摘要档头一致。

## 证据契约（走查容器体 FUN_6f099210；锚＝e94a raw 伪码逐行＋EV6 摘要 §1/§7）

### F1 门序（e94a raw 伪码机械锚，三行逐字在档）

- 入口门：`if (((in_ECX[0x2c] & 3U) == 0) || ((in_ECX[0x2c] & 0x20U) == 0))` ＝ 体运行条件
  （in_ECX=this，[0x2c] dword＝字节偏移 [this+0xb0]）；**跳过条件＝&3≠0 ∧ &0x20≠0**
  （两条件取反德摩根）。EV6 §A 文字「早退门」与此同形（&3==0 为体入条件之一）。
- 主门：`if (((in_ECX[0x2c] & 4U) != 0) && ((in_ECX[0x2c] & 8U) != 0))` ＝ &4∧&8 全开才入
  取值链/派发/子链/latch；门关＝本帧该实例走查全跳（无半跑）。
- 派发复门：`if ((*(byte *)(in_ECX + 0x2c) & 3) == 0)` ＝ 派发时复读 &3==0 才派
  槽 11/12/13（取值链三 callee 体未转录＝产品不承载其旗域副作用，复读＝同值）。

### F2 派发序（站窗＝EV6 §A 文字＋摘要 §1）

- 槽 11（vt+0x2c）：站 0x6f099446＝`mov ecx,edi; ff 52 2c`（摘要 §1 bytes=ff522c）；
  三实参 `(*param_1, param_1[1], param_1+6)`＝thiscall (p1,p2,p3)+ret 0xc 形（EV5 §C）。
  CGameUI 槽 11＝FUN_6f368480（全镜像 dword 引用恰 1＝独占；EV5 §A vt 表 dump 在档）。
- 槽 12（vt+0x30）：站 0x6f099449/44d＝`call [eax+0x30]`；CGameUI＝FUN_6f3681c0（引用恰 1；
  体未转录＝依赖接口；EV5 §C[+0x390] 前置消费读站 0x6f36842c 在档）。
- 槽 13（vt+0x34）：站 0x6f099450/454＝`call [eax+0x34]`；CGameUI＝FUN_6f0a2270（引用恰 156
  ＝基类共享；体未转录＝依赖接口）。

### F3 子链递归（e94a raw 伪码机械锚）

- `for (iVar5 = in_ECX[7]; 0 < iVar5; iVar5 = *(int *)(iVar5 + 8))`＝[this+0x1c] 链表头，
  节点 +8＝next；`(**(code **)(**(int **)(iVar5 + 0xc) + 0x24))(param_1)`＝节点 +0xc＝子
  对象、子 vt+0x24＝槽 9 递归派发（站 0x6f09947a；EV6 §A「子链＝0x6f099474 环」同形）。
- 子链走查在派发复门**之外**（复门关＝自派发三槽跳、子链照走）；子实例=同一走查体
  （157 vt 共享）＝门序逐级重入。

### F4 块 dt 递减与首走 latch（e94a raw 伪码机械锚）

- `param_1[1] = (float)param_1[1] - DAT_6fbb9e18;`＝自派发后、子链前（各级递减级联——
  param_1 同块指针逐级下传）；DAT_6fbb9e18 写方未证＝**显式输入**（缺省 0.0＝产品约定，
  不作引擎值主张）。
- 尾 latch：`if ((in_ECX[0x2c] & 0x20U) == 0) { in_ECX[0x2c] |= 0x20; vt+0x78(); }`＝首走
  latch（位 5 置位持久＋槽 30 派发注册；槽 30 体未转录＝依赖接口）。

### F5 取值链（注册不建模）

- 体序：`vt+0xb8(&local_58,param_1)`（槽 46）→`vt+0xbc(&local_48,&local_58,param_1)`（槽 47）
  →位 `[this+0xc]>>3&1`→位通则 `vt+0xc0(&local_20)`（槽 48）；两侧交换块（param_1[2..5]/
  param_1[6..9]/param_1[0xb] 与局部互换＋FUN_6f098690/6f78a1d0/6f0e3980 剪裁推弹）＝登记
  形状（语义判读=剪裁保存/恢复＝解释性，不落行为）。

### F6 家族计数（EV6 摘要 §7 机械锁）

- FUN_6f099210 全镜像 dword 引用恰 157＝157 个 UI 类 vt 共享安装槽 9；FUN_6f0a2270 恰 156；
  FUN_6f368480/FUN_6f3681c0 均恰 1＝CGameUI 独占覆写；CGameUI vt 槽 9＝0x6f98dcf4 在 157 集内。

## 产品模型（显式输入域与产品约定；不猜不冒充）

- `FrameWalkNode { flags_b0, children }`／`FrameWalkState { root, dt_consumed_6fbb9e18,
  block_dt_seed, journal }`＝显式输入域（世界_entry 契约型，world_entry.rs 根）。
- **缺省旗域 0x2C（&4|&8|&0x20，&3==0）＝产品约定投影**：已证的每帧槽 11 派发面（EV4 E
  帧宿主体逐站、EV2 B 帧尾清零）要求稳态满足 F1 三门；引擎旗域写方（&3/&4/&8，除 walker
  尾段 |=0x20 外）沿留未证——缺省值只作「使已证派发发生」的产品投影，不作引擎值主张
  （模块头注记＋消费注记照录）。缺省可被 `frame_walk_state()` 显式改写。
- 槽 11 产品臂＝既有帧宿主体（FXHOST-W/R136 面原样：[+0x238] 读→光照读序→环境推进→
  帧尾清零 0x6f368a51）——**清零随臂走**（EV5 §C「清零站只在主支内」）：派发不发生帧不清
  零（较旧承载更贴证据；缺省投影下既有行为不变）。
- 子控件槽 11/12/13＝类覆写未入档＝仅注册事件（不调臂）；上游根实例槽 9 派发站＝EV6 §D.1
  沿留（产品=cgameui_present 门内直接入走查体，不造根派发站）。
- 块 dt 种子 param_1[1] 来源＝根槽 9 派发站（沿留）＝显式输入（缺省 0.0）；p2→[+0x13c]
  存储面（EV5 §C）不建模（沿留）。

## 验收输入/预期（fxhost 套件扩展面八~十一）

- 面八（缺省派发序）：缺省态 frame→journal=[GetterChainRegistered, Slot11Dispatched,
  Slot12Dispatched, Slot13Dispatched, BlockDtDecremented{0.0,0.0}]；臂效果（TextTag age/
  闪电 uv_phase/贴花 tick）与帧尾清零＝面一同值；FrameDriver push_frame 同链。
- 面九（门序三闭）：
  - 入口门关（flags=0x23）：journal=[EntryGateClosed]；臂不达、累加器不清（帧内新累计保留）。
  - 主门关（flags=0x20）：journal=[MainGateClosed]；同上。
  - 复门关＋latch（flags=0x0F＝&3≠0∧&4∧&8∧无 0x20）：journal=[GetterChainRegistered,
    DispatchGateClosed, BlockDtDecremented, FirstWalkLatch{true}]；旗域持久 0x2F；
    次帧=[EntryGateClosed]（latch 跨帧持久）。
- 面十（首走 latch＝派发态）：flags=0x0C：帧 1 journal 含 FirstWalkLatch{true} 且派发三槽
  齐、臂达；旗域→0x2C；帧 2 无 latch 事件、派发照常。
- 面十一（子链递归＋dt 级联）：根 0x2C＋子 A 0x2C＋子 B 0x23；dt_consumed=0.005、种子
  0.015：journal=[GetterChain, Slot11, Slot12, Slot13, BlockDt{0.015→0.010}, ChildWalk{1,0},
  GetterChain, Slot11, Slot12, Slot13, BlockDt{0.010→0.005}, ChildWalk{1,1}, EntryGateClosed]；
  臂恰一次（根）；入口门关子树零下钻。
- 证据机械锚测试：解析 EV6 摘要 §1 行（0x6f099446 bytes=ff522c）与 §7 计数行（157/156/1/1
  ＋0x6f98dcf4∈集）＋e94a raw items[7]（address=0x6f099210）伪码锚行逐字在档（F1 三门两行、
  槽 11 三实参行、槽 12/13 行、子链 for 行、递减行、latch 行）＋摘要 sha256 钉
  b12cb157…0036。预期值全部机械解析自在库证据，不手抄。

## 未决项/沿留（登记，不阻塞本窗）

1. 上游根实例槽 9 派发站（谁对单例 DAT_6fbe6350 派槽 9）＝EV6 §D.1 沿留（产品不造）。
2. 旗域 [this+0xb0] 的 &3/&4/&8 写方（除尾段 |=0x20）＝未证沿留（缺省=产品约定投影）。
3. 槽 12 FUN_6f3681c0／槽 13 FUN_6f0a2270／槽 46/47/48／槽 30 体＝未转录沿留（依赖接口注册）。
4. 取值链交换块与剪裁推弹（FUN_6f098690/6f78a1d0/6f0e3980）语义＝登记形状不落行为。
5. DAT_6fbb9e18 写方与 param_1[1] 种子来源＝沿留（显式输入缺省 0.0）。
6. p2→[+0x13c] 存储面、[+0x390] AsyncIdle 累计钟产品接线＝沿现有入口（U-FH-4 沿守）。

## 实现范围（本窗文件面）

- crates/war3/src/world_entry.rs：契约型 FrameWalkNode/FrameWalkState/FrameWalkEvent＋
  vt 槽/旗域常量＋链字段 frame_walk＋构造初始化＋mod 声明。
- crates/war3/src/world_entry/frame_walk.rs（新）：走查体 walk_tree＋FrameWalkState::run＋
  链访问器＋模块头（走查模型文档＋③槽语义表接入注记）。
- crates/war3/src/world_entry/drive.rs：帧宿主步重锚（走查派发语境；臂体原样内移）。
- crates/war3/tests/world_entry_fxhost_e0231_e0313.rs：面八~十一＋证据机械锚测试。
- 回归面：world_entry_e0231／entry_cmdqueue_e0231（同域，chain.frame 路径隐含走缺省投影）。

## 验证结果（聚焦口径；多窗口令 2026-12-05 全量未跑）

- `cargo test --workspace --test world_entry_fxhost_e0231_e0313`：**13 passed / 0 failed**
  （既有七面全绿＋新六面：walk_default_convention…／walk_entry_and_main_gate_closed…／
  walk_dispatch_gate_closed_children_still_walk_and_latch_persists／
  walk_first_walk_latch_fires_once_on_dispatching_flags／
  walk_child_chain_recurses_with_cascading_block_dt／
  walk_container_evidence_anchors_parse_from_library）。
- 同域回归：`world_entry_e0231` 5/5、`entry_cmdqueue_e0231` 10/10、`world_entry_script_e0231`
  8/8（world_entry_script 同域加跑——chain.frame 路径同面）。
- `cargo check -p war3 --all-targets` EXIT=0（触及件零新警告；残面告警=他窗在途件
  unit_decay/production/menuflow/unit_anim lifecycle 等既有面，零触碰）。
- rustfmt 五触及件幂等（world_entry.rs／frame_walk.rs／drive.rs／script.rs／
  world_entry_fxhost_e0231_e0313.rs；纯 LF 保持——git ls-files --eol i/lf w/lf，
  frame_walk.rs 字节级 CRLF=0 复验）。
- rustfmt 后四套件复跑全绿（--no-run 两轮收敛 LNK1104 共享 target 风暴）。
- 首跑自纠两笔（self-BCI 如实）：①证据锚测试切片被 procedure 内层 "address" 字段
  截断（slice len=65）——改从 pseudocode 标记起切、下一 item address 止；②
  `let mut parse_ref_count` 闭包 unused-mut 告警——去 mut。
- 主目录共享 target 多窗并发实录：班中他窗在途件一度半成品（boolexpr/mod.rs 声明
  slot8_band 而文件未落）挡 lib 编译一轮——按纪律零触碰，对方窗口补文件后自愈；
  全量未跑（多窗口令 2026-12-05）。
