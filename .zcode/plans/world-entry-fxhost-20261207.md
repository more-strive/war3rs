# FXHOST-W 纯消费写码窗任务记录（2026-12-07，对局线帧宿主接线刀，台账拟取 R127）

## 目标

消费 E-0313「增补（FXENV-EV2）」B 节帧宿主 `FUN_6f368480` 段与 E-0231 事实G IdleTick
累加链，把 W4 交付的 [`FxEnvState::advance_frame`]（池₁ TextTag→贴花→闪电，已证顺序）
接进正常对局帧链：`WorldEntryChain::frame` 内泵步累计的 `[CGameUI+0x238]`
（IdleTick 载荷累计，产品=`TickConsumers.idle_ui.idle_secs_238`）在帧宿主步交给
fx_env 推进并按帧尾清零字节钉（0x6f368a51）清零。AsyncIdleTick 的 +0x23c 累计、
精灵显式时钟 [0x6fbe3d70]（FUN_6f186d60 写站）与世界时钟各自沿用现有入口，本窗不接线。
零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。

## 证据 ID 与原始依赖

- **E-0313「增补（FXENV-EV2）」B 节**（帧宿主 FUN_6f368480：帧头 `xmm1=[esi+0x23c]`
  取出清零→[+0x390] 累计钟；`call FUN_6f30d610`（游戏毫秒）→`FUN_6f186d60` 写显式
  时间槽 [0x6fbe3d70]（E-0332 S5.2 同站）；中段 `movss xmm0,[esi+0x238]`→
  `FUN_6f26e900(game,dt2)` 推进池₁ TextTag；`call FUN_6f770670(dt)` 环境总推进（含
  pool₂ TextTag/贴花/闪电/天气）；帧尾 `mov [esi+0x238],0` 清零）；摘要
  `evidence/summaries/e0313b-fxenv-ev2-static.txt` §6＋执行台
  `evidence/summaries/e0313b-fxenv-ev2-emu.txt` T4 host 段（`host.todtag-adv`
  ＝调用站 0x6f3688ba E8 钉；`host.dt-clear`＝0x6f368a51 字节钉
  `c7863802000000000000`）。原始依赖＝`evidence/parsers/probe_e0313b_fxenv_ev2_{static,emu}.py`
  双探针（EV2 班零桥产物，raw 面=摘要与探针本体；非 REA job 轮）。
- **E-0231 事实G**（IdleTick handler `FUN_6f34d440`：CGameUI getter
  FUN_6f34f3a0 门→FUN_6f361830([evt+0x14])＝[CGameUI+0x238] += 载荷（秒；
  |ms|×0.001f）→二跳 FUN_6f175cf0()==1→FUN_6f175d00()）；raw
  `evidence/raw/out-20261114140608-e0231n-tickconsumers-9jdy.json`（n 轮）等
  10 job 54 调用（档内 raw 表）；摘要 `evidence/summaries/e0231-tickdownstream.txt`。
- **E-0313 消费注记二 (d)／消费注记三未决4**（advance_frame 调用点零＝帧宿主接线
  归本窗；dt 源 [CGameUI+0x238] IdleTick 累计；pool₂ TextTag/天气不进本入口）。
- 前任记录：`.zcode/plans/battle-fxenv-w4-consume-20261207.md`（R126）、
  `.zcode/plans/battle-fxenv-w-20261206.md`（R120）已读。
- 开工核对：War3.exe sha256 `487622df…5e0f2`、Game.dll sha256 `e04d1716…d0c3a`
  （certutil 实跑，与 E-0313 档头一致）；`python -I scripts/window_stage.py
  sentinel --fix`＝SENTINEL: clean；开工 HEAD=d2a7b45f。

## 证据契约（写码前定稿）

| # | 事实（在库证据） | 产品落点 | 验收输入→预期 |
|---|---|---|---|
| 1 | IdleTick 累计写站：handler FUN_6f34d440（CGameUI getter 门）→FUN_6f361830＝[CGameUI+0x238] += 载荷秒（E-0231 事实G） | 既有：tick_runtime dispatch_event→`IdleUi.on_idle_tick` 累加 `idle_secs_238`（cgameui_present 门）；零改动 | 门开帧 frame(ts=30)：RATE_TABLE[0]=3 子步 15ms→累计 0.015（15.0f×0.001 机械同式） |
| 2 | 帧宿主中段读 +0x238→池₁ TextTag 推进（调用站 0x6f3688ba E8 钉，EV2 emu host.todtag-adv；dt 源=该累计，EV2 B 节/摘要 §6） | `WorldEntryChain::frame` 泵步后读 `idle_secs_238` 为 dt→`FxEnvState::advance_frame(dt)`（W4 已证顺序=TextTag→贴花→闪电） | 门开帧后 TextTag `age==0.015`（f32 位型）；闪电 `uv_phase==fmod(0.015,2.0)`；贴花相位 tick 前进 |
| 3 | 环境总推进 FUN_6f770670 内序＝贴花链→闪电尾段 0x6f770705（EV2 C/D 节＋W4 (c)） | advance_frame 内序零改动（既有套件锁定） | 同上（贴花+4 前进、闪电 RNG 流步进经 e0313c 既有向量锁） |
| 4 | 帧尾清零：`mov [esi+0x238],0` @0x6f368a51（字节钉 c7863802000000000000，EV2 emu host.dt-clear；清零无条件=帧尾直写） | 推进后 `idle_secs_238=0.0`（读→推进→清零三步，产品=帧内顺序承载） | 下一帧（ts 不变→delta=0→无 turn→无 IdleTick）推进 dt=0.0：age/uv_phase 位型不变＝**无重复消费** |
| 5 | 帧宿主门＝CGameUI vt 派发（EV2 B 节 E8 零调用方＝虚表派发；累加写门同域=CGameUI，E-0231 事实G） | 帧宿主步门=`host.cgameui_present()`（与累加门同一读数域） | 门关帧：零累计零消费（idle 读数恒 0）＝既有 dispatch_event 行为不变 |
| 6 | 退出拒绝：CGameUI 随离场销毁＝帧宿主停摆（结构等价；产品面=frame() 顶部 SessionExited/NotInGame 门，既有） | 退出后 frame()=Err，帧宿主步不达（拒绝路径在步前） | ExitToMenu 后 frame=Err(SessionExited)，fx_env 状态冻结不变 |
| 7 | 无脚本域：fx_env 宿主=TickExecCore（车道件）；引擎侧管理器独立于脚本存在（池₁ 内嵌 CGameState+0x2c8，EV2 B 节）——车道未装=产品无推进目标，清零照跑（帧尾直写无车道分支） | 帧宿主步=读→（车道在则推进）→清零 | 无车道链门开帧：不 panic、每帧后 idle_secs_238==0.0、async_secs_23c 照常累加（0x23c 沿现有入口不清＝未决4 登记） |

### 缺证调用边登记（本窗新登，交付证据已覆盖的接线）

- **U-FH-1**：`FUN_6f368480 → FUN_6f770670` 的实参来源未逐句 byte-pin（同
  `[esi+0x238]` 读数复用或独立读数——EV2 B 节记「call FUN_6f770670(dt)」未定谳
  实参寄存器）。产品按同值承载：清零发生在两推进调用之后（0x6f368a51 尾站），
  若实参确为 +0x238 则严格等价；若为其他源则该边待补证。
- **U-FH-2**：帧宿主（FUN_6f368480）与时钟泵（FUN_6f30ff00）在引擎主循环一帧内
  的相对调用序未证。产品取「泵累计→帧宿主消费清零」同帧序（累计先于消费＝本帧
  IdleTick 进本帧推进；跨帧语义由帧尾清零保证不重不漏）。
- **U-FH-3**：帧宿主在走时门关（GAME_STATE<4）/暂停态是否照跑未证（vt 派发的
  主循环条件未取）。产品=frame() 过顶门（退出/未入局）即跑＝每帧语义；门关帧
  dt 恒 0.0（无 IdleTick 累计），观察面=TextTag age 不进、贴花 2^-8 门不推。
- **U-FH-4**：帧头段 `[+0x23c] 取出清零→[+0x390] 累计钟` 与游戏毫秒→显式时间槽
  [0x6fbe3d70]（FUN_6f186d60 写站 0x6f3684f3 钉）=精灵显式时钟域（E-0332 S5），
  本窗不接线（任务书口径=沿现有入口）；产品 async_secs_23c 维持累加不清，
  +0x390 累计钟无承载——归精灵时钟/待机域窗。

## 实现范围（落点）

- `crates/war3/src/world_entry/drive.rs`：`frame()` 泵步后新增**帧宿主步**
  （读 `ticks.consumers.idle_ui.idle_secs_238`→`script` 车道在则
  `lane.domain.core.fx_env_mut().advance_frame(dt)`→清零；门=host.cgameui_present()）。
- `crates/war3/src/tick_consumers.rs`：`IdleUi.idle_secs_238` 字段文档补帧宿主消费
  契约（读→推进→帧尾清零已接线；0x6f368a51 钉）。行为零改动。
- `crates/war3/src/world_runtime/fx_env/mod.rs`：`advance_frame` 文档注释更新
  （调用点已接＝world_entry 帧宿主步；撤「接线不在本刀」句）。行为零改动。
- 新套件 `crates/war3/tests/world_entry_fxhost_e0231_e0313.rs`（帧入口驱动验收）。
- 不动：tick_runtime.rs/worldclock.rs/tick_exec 全域、frame_driver.rs（帧宿主步
  在 chain.frame 内，FrameDriver 零改动随链获得）、render/frame3d 与
  render/terrain_cliff_fallback（世界渲染窗）、E-0221 勘误（证据窗）。

## 验收输入/预期汇总

- 驱动入口：`WorldEntryChain::frame`（主面）＋`FrameDriver::push_frame`（正常
  帧链路径各一测）。
- 观测面：`hud_face().idle.idle_secs_238/async_secs_23c`（既有读数）＋
  `script_exec_mut().core.fx_env()`（TextTag age／闪电 uv_phase／贴花 +4）。
- 断言全部走实际环境状态与既有报告读数，不测 advance_frame 直调。

## 验证结果

- 开工：`python -I scripts/window_stage.py sentinel --fix`＝SENTINEL: clean；开工
  HEAD=d2a7b45f（班中他窗落库两笔纯文档 cbb979dd/4d4cf999 非本窗文件面）；双二进制
  sha256 certutil 实跑＝E-0313 档头一致。
- 新套件 `world_entry_fxhost_e0231_e0313` **6/6**（实际输出 `test result: ok. 6
  passed; 0 failed`；一次绿）：面一累计进推进＋帧尾清零（journal IdleDownstream
  ＝[0.015 位型]；age/uv_phase/贴花 tick 三域位型；hud_face().idle 归零；async
  0.03 留存）／面二 ts 停走帧无重复消费（age2=dt+dt 逐位不变）／面三退出拒绝
  （frame=Err(SessionExited)＋env 冻结）／面四无车道清零照跑＋0x23c 留存／面五
  门关两侧同眠（零 IdleDownstream 边＋fx_env 全零）／面六 FrameDriver 路径同链
  一致。
- 同域回归（定向口径，主目录实跑输出）：tick_runtime_e0231 **25/25**＋
  battle_fx_env_e0313c **6/6**＋world_entry_e0231 **10/10**＋entry_cmdqueue_e0231
  **5/5**；补面 chain_live_e0231 **10/10**＋world_state_e0212_e0229_e0231 **5/5**
  ＋motion_chain_e0250 **3/3**＋motion_wire_e0250 **6/6**；battle_fx_env_e0313b
  **8/8**＋battle_fx_env_e0313 **8/8**（隔离树）。
- `cargo check -p war3` EXIT=0（主树 lib；开工早段他窗 render 面短暂编译红
  ＝`render/terrain_cliff_fallback/walk.rs` 在途件非本窗，当日其窗自愈；此段本窗
  走隔离树保险路径＝git archive HEAD=d2a7b45f＋本窗四文件叠加、独立
  CARGO_TARGET_DIR、testdata Junction，新套件 6/6＋六套件回归同数全绿＋check
  EXIT=0；双路径实跑记录在案）。
- rustfmt 四文件过（--check 先证三 src 零 diff；新套件格式化后隔离树复跑 6/6；
  drive.rs/fx_env mod.rs CRLF 工作树形态保持、tick_consumers.rs 与新套件 LF）。
- 登记面走 BLOBFILE（五份共享/详档文件盘面均 autocrlf 检出形＋ledger 混合行尾，
  按 2026-11-24 行尾守卫纪律自 `git show HEAD:` 字节重建：e0231.md/e0313.md/
  台账纯追加、EVIDENCE.md 两行四 token、TRACKS.md TR-BATTLE 行头插 R127 段；
  每个替换锚在 HEAD 字节恰命中 1 次预验通过）。`evidence_index_format` 隔离树
  （blob 叠置）见收班节。
- **全量未跑（多窗口令 2026-12-05）**。零 REA job、零 War3.exe 启动/attach、零
  运行期探针、零新 E-ID（EVIDENCE 末号不变）。

## 未决项

1. **U-FH-1**：`FUN_6f368480 → FUN_6f770670` 实参同源未逐句 byte-pin（EV2 B 节
   「call FUN_6f770670(dt)」实参寄存器未定谳）；产品按同值承载（清零在两推进后，
   若实参确为 +0x238 严格等价）——归 E-0313 取证归属窗补证。
2. **U-FH-2**：帧宿主与时钟泵主循环一帧内相对调用序未证；产品取「泵累计→帧宿主
   消费清零」同帧序（本帧 IdleTick 进本帧推进）。
3. **U-FH-3**：走时门关/暂停态帧宿主是否照跑未证（vt 派发主循环条件未取）；产品
   =frame() 过顶门即跑，门关帧 dt 恒 0（TextTag age 不进、贴花 2^-8 门不推）。
4. **U-FH-4**：帧头段 +0x23c 取出清零→[+0x390] 累计钟与显式时间槽 [0x6fbe3d70]
   （FUN_6f186d60 写站）＝精灵显式时钟域不接线——产品 async_secs_23c 维持累加
   不清、+0x390 无承载，归精灵时钟/待机域窗。
5. pool₂ TextTag／天气逐帧推进不进 advance_frame（W4 注记沿留，另窗）；E13 贴花
   复用表弹压半边、E11 光照读数接线各归对应任务。
6. 帧宿主步在 frame() 内站位＝泵后、帧尾排空前——与观察者/站路由排空的相对序
   属 U-FH-2 同域缺证（登记不猜）。

## 收班

- **提交**：6dab1c9e294f（files changed=10 回读核对＝5 直列〔drive.rs +25／
  tick_consumers.rs +6−1／fx_env mod.rs +8−4／新套件 525 行／任务记录 141 行〕＋
  5 BLOBFILE〔e0313.md +39／e0231.md +13／台账 R127 节 +8／EVIDENCE 两行四
  token／TRACKS TR-BATTLE 行头插 R127〕，零卷入他窗件）。共享五文档
  SKIP-WORKTREE-SYNC 五条＝盘面 autocrlf/他窗在途不回写（EVIDENCE/TRACKS 盘面
  留他窗在途行零损失；committed==blob 逐份核对全等）。提交信息存储字节
  cat-file 实核＝规范 UTF-8（终端 GBK 显示伪影无涉）。
- **验证终数**：world_entry_fxhost_e0231_e0313 **6/6**（主树一次绿；隔离树
  rustfmt 后复跑同 6/6）；tick_runtime_e0231 **25/25**；battle_fx_env_e0313c
  **6/6**；battle_fx_env_e0313b **8/8**（隔离树）；battle_fx_env_e0313 **8/8**
  （隔离树）；world_entry_e0231 **10/10**；entry_cmdqueue_e0231 **5/5**；
  chain_live_e0231 **10/10**；world_state_e0212_e0229_e0231 **5/5**；
  motion_chain_e0250 **3/3**；motion_wire_e0250 **6/6**；`cargo check -p war3`
  主树 EXIT=0；rustfmt 四文件过；`evidence_index_format` 隔离树（blob 叠置）
  **5/5 EXIT=0**。**全量未跑（多窗口令 2026-12-05）**。
- **号位**：**R127**（追加前重读台账末节＝R126 核定；班中落库两窗均纯文档非
  对局轮次）。
- **收尾清理**：隔离树 testdata Junction 先摘→tree＋独立 target 删除；
  `.local/fxhost-w/` 留小档（build_blobs.py／commit-msg.txt／五份 blob）作账目
  复现记录。零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。
