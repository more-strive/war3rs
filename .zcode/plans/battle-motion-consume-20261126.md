# B2 窗任务记录：对局主线·运动执行真值接线（2026-11-26）

- 窗口：B2（第二批派工 `parallel-development-prompts-20261126b.md`「第二轮」）。纯消费写码，零 REA job、零 War3.exe 启动。
- 证据 ID：E-0250（增补四「落码契约 C1..C10」＋事实U..Y＋事实X 供给层体；主班／增补一/二/三为既有消费面）、E-0284（G 清单终态）、E-0231（时钟泵）。
- 资源/REA 依赖：零 job。全部依据=B1 入库的零桥 capstone 产物 `evidence/summaries/e0250e-bodies-asm.txt`（6674 行）与判读摘要 `e0250e-cells-dispatch.txt`，asm 为权威。本窗消费探针（零桥、只读 B1 入库产物、不读 Game.dll）=`evidence/parsers/probe_e0250f_acos_model.py`→`evidence/summaries/e0250f-acos-model.txt`（acos 核独立位级模型，对拍用）。

## 0. 第一次开窗（18:50，前置未到·零码停工，acc9f60f）

开工核对时 B1 尚未收口（其任务记录与认领块 18:53 才进工作树），按纪律停工并交付缺口清单，已推送。要点仍有效的三条：`set_motion_cells` 全 `crates/` 零产品调用方；`motion_exec.rs` 头注预步 callee 句陈旧（E-0284 G4 已落码）；e0231 与 e0250 对 `DAT_6fbb81d4／82d4` 叫法不一（B1 增补四事实U 已定谳为浮点零元／泵步长）。

## 1. 第二次开窗核对（用户告知 B1 已停）

- `git fetch` 后 HEAD=`4f776526`=`origin/main`；B1 交付=`c6ec93ff`（E-0250 增补四）。工作树干净（仅派工文件未跟踪）。
- 目标哈希沿第一次开窗实测（War3.exe `487622df…e0f2`、Game.dll `e04d1716…0c3a`）。
- 认领：`docs/evidence/e0250.md` 文末认领块（B2 写码窗，基 4f776526）。
- 任务书与现状的出入（以证据档与源码为准）：
  1. 任务书写「六个 cell」；B1 定到七个（多 `DAT_6fbb8240`=*p4），按七 cell 消费。
  2. 契约 C5 文字「comp+0xc4／comp+0xc8」与 asm 不符（见 §4 勘正候选①），写码按 asm。
  3. 任务书验收「melee e2e 不手工注入状态」受「产品侧零单位挂接」限制（见 §5 未决①）。

## 2. 查库（写码前）

- 逐体读完 B1 产物中本刀要转录的全部函数：`6f120440／6f1204b0／6f11f9d0／6f11e060／6f11e040／6f1203a0／6f11ef20／6f11e4f0／6f11dfc0／6f11df40／6f11e410／6f11f730／6f11fba0／6f0370f0／6f037140／6f037190／6f0371e0／6f0364c0／6f036530／6f035150／6f1b6f70／6f052db0／6f052f30／6f120320／6f10c690／6f11f460／6f11f480／6f10bf30／6f10ce30／6f10c3c0／6f10cb20／6f10bf00／6f10d790／6f10d7e0／6f108e10／6f108e40／6f108da0／6f1095f0／6f11da90／6f773bf0／6f773b90／6f773bb0／6f6b2480／6f6b6700／6f6afb60／6f6afb50／6f6b4aa0／6f6b36a0／6f6b8b20／6f661060／6f6b3750／6f044150／6f667a80／6f6b2c70`，以及常量窗与两张 acos 表。
- `FUN_6f052b50`：无独立 asm 档，e0211／e0250／e0257 三档一致登记为前导零数，现行 `softfloat::int_to_f32` 已按此转录——沿用。
- `FUN_6f02f150`：伪码档 `_dump/e0250-d1/6f02f150.c` 在库，与现行 `map_domain_clamp` 模型一致。
- `FUN_6f054380`（`FUN_6f10c3c0` 内调）：库内零体——ce30 的「超上限缩放」支登记未闭。
- 源码侧：契约触及的符号（`AngleValue／TrioUnclosed／queue_entry／sched_link／QueueEntry／DeferredMotionState` 等）面外零使用者。

## 3. 证据契约与产品承载（写码前登记；值全出自 e0250.md 增补四）

| 项 | 证据体 | 产品承载 | 未闭（原样保留） |
|---|---|---|---|
| C1 cell 静态初值 | 事实U：七 thunk（0x6f001a30／1b30／1c20／1cc0／1e20／4650／4690）→Float(int) 0x6f053b90、软除 0x6f052af0 | `motion_values`：thunk 地址与位型常量、`MotionCells::default`／`MotionChainCells::default` 改静态初值 | p5（延迟对象 +0x8c）与 map_lo（[Agile+0x6c/0x70]）=对象/运行期域，不在 C1，保持显式 |
| C2 常量勘正 | 常量窗 0x6fb59390／0x6fb59440 | `WALKER_TOL=0x3556BF95`、`SNAP_EPS=0x3A83126F`、ce30 冲零阈 0x3456BF95、角度门 0x3727C5AC | — |
| C3 角度 | 事实Y.1：fba0 0x6f11fcc6..0x6f11fd16、`6f1b6f70`、`6f052db0`、`6f052f30`＋两表 | `motion_angle`：门（比 \|v\|）→acos 核→2π 折叠；`comp+0x5c` 改数值槽 | — |
| C4 ce30 全式 | `6f10bf30`／`6f10ce30` | `motion_provider::accel_increment`：增量→v²→冲零支（清速＋清节点 bit29）／开方→超限缩放→bit29→flag 通知 | `FUN_6f10c3c0` 内 `FUN_6f054380` 体未档=缩放支登记未闭（cap=FLT_MAX 时不可达） |
| C5 FLT_MAX 三连 | `6f120320`／`6f10c690`／`6f11f460`／`6f11f480` | `MotionProvider` 新域 `cap_88／lim_c4／lim_c8`；撤 `TrioUnclosed`（三写落 provider，见 §4-1） | prov+0x88 构造初值未证（建模流内首个 ce30 之前必经三连写入） |
| C6 vt+0x48 目标体 | `6f120440`＋预步 `6f11f9d0`＋`6f11e060／6f11e040／6f1203a0／6f11e4f0／6f11ef20／6f1204b0` | `motion_dispatch::vt48_dispatch`；链 Fired 臂先过目标体 | 第二支对 'e~jp' 条目（argC=fourCC）的对合未证=登记行，零状态效果 |
| C7 驱动归属 | 事实W 表、`6f037140`、`6f0364c0`、`6f02eef0`／`6f02efc0` | 派发三态门不变；重插臂转录（`FiredReinsertUnclosed`→`FiredReinsert`）；归属注记 | 类型 #1 时同步 0x6f034fd0／堆弹核 0x6f0320d0 逐句未做 |
| C8 条目布局与堆序 | `6f11e410`／`6f11dfc0`／`6f11df40` | `QueueEntry` 增 `interval`（+0x08）／`argc`（+0x1c）／`slot`；comp 两指针槽改 serial 身份 | — |
| C9 comp 字段表与复位站 | 事实V、`6f11f730` | vftable 0x6f960af8 二十槽锚、字段偏移常量、`reset_station_vt0c` | — |
| C10 锚帧同步 | `6f10cb20` 尾 0x6f10cbbd→`6f10d7e0`→`6f108e40`／`6f108da0` | `affine_write` 尾同步 `anchor／frame` ←时钟头快照 | 时钟头 +0x48 速率未建模（产品以绝对时间表示，帧计数恒 0） |
| 供给层（事实X） | `6f773bf0`／`6f773b90`／`6f6b6700`／`6f6b2480`／`6f6afb60`／`6f6b4aa0`／`6f044150`／`6f667a80`／`6f6b8b20`／`6f6b3750`／`6f661060`／`6f6b2c70` | `motion_supply.rs`（独立子模块）：中性命名纯函数，只转录不改承载 | CMissileBounce 角色、X 的类与 X+0xa8 写方、`6f661060` 跳表各臂、`6f6afb60` 主路各 callee |

## 4. 勘正候选（asm 权威；归 e0250.md 归属窗裁定）

1. **C5 文字「comp+0xc4=FLT_MAX；comp+0xc8=FLT_MAX」**：`FUN_6f120320` 0x6f12034a／0x6f120356 两次 `mov ecx,ebx`，`ebx`=0x6f120329 `FUN_6f11ef20` 返回的 provider；`6f11f460`／`6f11f480` 写的是 **prov+0xc4／prov+0xc8**。旁证：`FUN_6f11da90`（this=provider）清 `this+0xc4`。事实V 字段表「comp +0xc4/+0xc8 上限」同受影响。
2. **现行 `motion_chain::reset_station` 注记**把 `FUN_6f11da90` 的 +0xc0/+0xc4 记为 comp 快照槽：asm 显示该体 `this`=provider（`lea esi,[ebx+0x80]` 取速度、`bf30(ECX=ebx)`）。本刀不改其行为，仅登记。
3. **ce30 非冲零支的 bit29**：`cap ≤ 零元` 时走 0x6f10cecc **清** bit29（摘要五.3 只写了「cap>零元 置位」一支）。按 asm 落。
4. **provider 域单位**：`FUN_6f773bf0` 给 fba0 的五参全经 `clamp_bits`（÷2⁵ 指数域缩放），目标先减 `[Agile+0x6c/0x70]`；臂 1 映射=`*p1=clamp(order.x)`、`*p2=clamp(speed)`、`p3={clamp(x−h6c), clamp(y−h70), clamp(speed′)}`。时间量对整体缩放不变，现行链以世界单位显式供给直入（E-0284 G1 既定口径）不动；provider 域是否为世界单位÷32、与 GetUnitX 的关系=未证。
5. **事实Y.2「`|v|>cap` 才清速」／判读摘要五.2「`FUN_6f10bf30(prov,{0,0},0)`（清速度）」**：asm 0x6f10c6f1..0x6f10c704 是零增量 bf30（cb20 再锚定＋ce30(delta={零元,零元})），不写零速；超限速度由 ce30 的 `speed>cap` 支交给 `FUN_6f10c3c0`（未闭）。产品命名随之用 `CapExceeded`／`cap_exceeded`，不用「cleared」。
6. **事实U 表 *p4 指针槽表内序号 55→56**：`0x6f94ec34`−`0x6f94eb54`=0xE0 ⇒ 56；机器产物「自本项向后含 1944 项」⇒ 2000−1944=56。
7. **契约 C1 验收 `step_compose({3,4,0},5,1,cells)`→「OUT_A={−20,+20}」为理想值**：OUT_A[0]=t·speed·inv 经软开方与 rcp 插值得 −19.999733，OUT_A[1]=20.0 精确；测试按 1e-3 容差断言。

以上归档=e0250.md 消费注记四「勘正候选 10..14」。

## 5. 未决项

1. **产品侧零单位挂接**：`attach_unit／set_unit_speed／set_motion_domain_face` 全 `src/` 零调用方，真实对局里运动链为空。装配期挂接（doo／脚本单位位置＋objdb umvs 速度＋订单掩码初值＋地图域下界）=world_entry 接线，**登记给整合窗**。本刀 e2e 以公开 API 挂真实单位（真图脚本单位位置＋对象库速度），不注 cell。
2. `'e~jp'` 后续请求条目到期消费站未证（B1 沿留）：产品登记行 `DueTargetUnclosed`、零状态效果。
3. `FUN_6f054380` 体、`FUN_6f10c3c0` 缩放支未闭（产品 `ScaleToCapUnclosed` 登记、不写缩放后速度；cap=FLT_MAX 时对有限速度不可达）。
4. acos 核数值：**本刀已转录**——两表逐词锁＋格点位型＋独立位级模型 2001 点逐位相等（沿留首项闭）；Ghidra 伪码与 xrefs 待桥（非阻塞）。
5. 时钟头（mgr+0x14／+0x68）在产品中以绝对时间单钟承载（E-0284 G11 单队列注记同源）；bit31 置位的 AsyncIdle 域不建模。类型 #1 时同步 0x6f034fd0／堆弹核 0x6f0320d0 逐句未做。
6. **地图域下界 `[Agile+0x6c/0x70]` 未供给**（不在增补四契约内，产品缺省 0）：Booty Bay 玩家 0 单位在负 x 区，任何负坐标目标被钳到 x=0——产品占位位形，不是引擎值；e2e 照实走这条被钳的链。供给=与未决①同一接线面。
7. `FUN_6f11da90` 的调用站与 this 身份：asm 显示 this=provider（+0x80 速度、bf30(ECX=ebx)），现行 `motion_chain::reset_station` 注记把其 +0xc0／+0xc4 记为 comp 快照槽——本刀不改行为，待取证裁定（e0250.md 勘正候选 14）。
8. 产品承载近似三条（非引擎接线，`motion_chain.rs` 模块头有注记）：定时条目到期后的再施加节拍、单一 `drive` 承载 GameTick 门体与 AsyncIdle 泵两类驱动、再施加以延迟体承载。
9. 账目读数出入（只登记）：台账 R33／TRACKS 旧文记「melee_parity_e2e_b8 5/5」，该文件自 25c72b1c 起恒 3 个 `#[test]`；本窗读数 4/4（3＋新增 1），TRACKS 前沿行已改为 4/4，R33 台账原文未动。

## 6. 验收输入／预期（预登记）

**既有向量**：V-M1..V-M8（motion_chain_e0250 3 测、模块内 motion_exec 12 测＋motion_chain 8 测、unit_cmdexec_e0250 6 测、motion_g_e0284 10 测）全保持，断言语义零改动（motion_g_e0284 只随 `QueueEntry`／comp 槽位改型同步夹具）。

**新增向量**（新文件 `tests/motion_truth_e0250.rs`＋链内用例）：

- V-C1 七位型逐一相等；thunk 复现 `int_to_f32(0x12b／0x20／0x3c／1／−4)` 与 `soft_div(1,100)`；`step_gate ≠ 0x3C23D70A`。
- V-C1b `step_compose({52.2,0,0},522,p5)`：引擎乘子→零臂；乘子取 0x3C23D70A→非零臂。中间位型对拍 `soft_mul`：`g2=0x452A4D71／0x452A4D70`、`d2=0x452A4D70`。
- V-C1c `step_compose({3,4,0},5,1)`→OUT_A≈{−20,+20}（旧缺省 {0,0}）；契约值 {−20,+20} 为理想值，产品 [−19.999733, 20.0]（§4-7）。
- V-C1d 泵 t=300→量子 1 轮＋尾段；t=200→零量子轮。
- V-C1e `clamp_step(5,3.0)`=2.0（减 1.0）；p4=60 不夹。
- V-C2 walker：due=1.0、carry=5 ulp（5.96e-7）→冲零；carry=8 ulp（9.54e-7）→不冲零。吸附：`|v|≈9.9e-4`→吸附；`1.05e-3`→不吸附。
- V-C3 角度：(0,0)→0；acos(0) 位型 0x3FC90FDA（表锚 T1[0]=0x3243F6A8·2⁻²⁹）；acos(1)=0；acos(−1)=π 位型 0x40490FDB；(2e-5,2e-5)→π/4 支（\|v\|>1e-5 过门；按 v² 不过）；(3e-5,0)→0（r 过门）；(0,−1e-3)→2π−π/2；(−3,4) 与 (3,−4) 不等；全表域对 IEEE acos 绝对误差上界。
- V-C4 ce30：增量清零→`vel={0,0}`＋节点 bit29 清＋flag=1 记一条 vt+0x50 通知；非冲零→bit29 随 cap；超限→缩放未闭行。
- V-C5 三连：`cap_88／lim_c4／lim_c8`=0x7F7FFFFF；journal 无 `TrioUnclosed`。
- V-C6 目标体：定时条目→预步（旧条目置抑制位、`comp+0x1c` 清、速度清零、惰建后续请求 due=last+1e-4／argc='e~jp'）；非定时条目→摘对象 +0x20 条目＋一次监听者通知；'e~jp' 条目→未证行。
- V-C7 重插臂：`due′=last+interval`、`flags=(flags&~0x10000)|0x20000`。
- C10：仿射写后 `anchor／frame` =时钟头快照。
- 供给层：臂 1／臂 2 实参装配位型；`6f773b90` comp 解析门；`6f6afb60` 路由门；`6f6b4aa0`／`6f044150`／`6f667a80`／`6f6b8b20`／`6f6b3750` 各支。
- 链级：缺省 cell（零 `set_cells`）直线「下令→逐帧→到达」，到达点=订单点减地图域余量 (32,32)。

**melee e2e 位置链**（melee_parity_e2e_b8.rs 新增用例）：Booty Bay 真图 B8 式全链（编译→〈init〉/config→begin_world→main 码 1→开跑站）→脚本创建的真实单位（位置=放置事实，速度=对象库 `umvs`）经公开 API 挂入→单选→0x11 正式提交→出站→帧驱动→逐帧位置=起点+速度·t→到达→冻结。不调 `set_motion_cells`、不调 `apply_step`、不写位置／速度。

## 7. 实现范围

**新子模块**（`crates/war3/src/world_runtime/`，声明行在 `world_runtime.rs`）：

- `motion_values.rs`：七 thunk 地址、写入位型、`_initterm` 表区间与指针槽常量；C2 常量位型；`thunk_float`／`thunk_step_gate`。
- `motion_angle.rs`：`ACOS_TABLE_1`（1025 字）／`ACOS_TABLE_3`（138 字，算法可达下标）、`fixed_trunc`、`soft_acos`、`angle_of`（四参：x、y、|v|、零元）；模块内 7 测。
- `motion_provider.rs`：`MotionProvider` 带原语 `accel_increment`（ce30）／`reanchor_accel`（bf30）／`set_cap_6c690`／`install_velocity`（120320 三连）；`AccelOutcome{FlushedToZero,WithinCap,ScaleToCapUnclosed}`。
- `motion_dispatch.rs`：CBhPoProjectile vtable 二十槽与字段偏移常量、队列模板族／管理器／门体地址锚；`state_4f0`／`detach_sched_e040`／`ensure_follow_up_3a0`／`prestep_f9d0`／`vt48_dispatch`；`MotionQueue::{entry_by_serial,re_arm_timer,request_follow_up,reinsert_364c0}`；`reset_station_vt0c`。
- `motion_supply.rs`：事实X 供给层纯函数（更新路由／目标解析／订单记录／包装有效性／挂接／closer-wins／枚举查询／comp 解析／`dispatch_plan` 两臂实参装配）。

**既有模块改写**：

- `motion_exec.rs`：`MotionCells::default`＝静态初值；`WALKER_TOL`／`SNAP_EPS` 改位型常量；`MotionProvider` 增 `cap_88／lim_c4／lim_c8／node_flags_40／listener_present／通知计数`，`affine_write` 尾同步锚帧（C10）；`QueueEntry` 增 `interval／argc／slot`（`EntrySlot{Timer,Sched}`），`MotionQueue::re_arm` 经 `enqueue(comp,t,argc,slot)`；comp 两指针槽改 `timer_entry／sched_entry: Option<u32>`（条目 serial）；`apply_step` 接预步体→角度主臂→`install_velocity`；`ApplyStep` 增 `PreStep／StateOn／StateOff／LimitsInstalled／CapExceeded／VelocityInstalled／VelocityNotify`，撤 `TrioUnclosed`；`DispatchOutcome::FiredReinsertUnclosed`→`FiredReinsert`；头注「未闭边界」按增补四逐项改写。
- `motion_chain.rs`：`MotionChainCells::default` 补 `p4=Float(60)`／`map_margin=Float(32)`；`process_fired` 点火臂先过 `vt48_dispatch`，重插走 `reinsert_364c0`；journal 增 `DueTargetPrestep／DueTargetUnclosed`；`detach` 只撤定时槽条目；撤 `provider.anchor=fire_t` 手工同步；头注补驱动归属与产品承载注记。

**测试**：新 `tests/motion_truth_e0250.rs` 19 测；`melee_parity_e2e_b8.rs` 抽出 `b8_open`（行为不变）＋新增 `b8_motion_position_chain_real_map`；`motion_g_e0284.rs` 仅夹具随类型同步。

**未改**：`tick_exec.rs`、`world_entry.rs` 入口段（接线项见 §5-1／§5-6，登记给整合窗）。

## 8. 验证结果（只认 `./war3rs.ps1 test`／`build` 实际输出；日志在 `.local/battle-motion-consume-20261126/`）

- **全量 test 门**（`war3rs.ps1 test`＝`cargo test --workspace`）跑了三次，读数相同：**exit 0，296 结果块全 ok，3026 passed／0 failed／0 ignored**，零 LNK1104，Doc-tests war3 块 ok（0/0/0）。
  1. 21:51–21:54 `full-test.log`：代码终态、账目未写。
  2. 22:00–22:04 `final-test.log`：账目四件写入后。
  3. 22:05–22:08 `final2-test.log`：**待提交树**（e2e 文件四处 rustfmt 格式修正后；此后只回填本节）。
- **全量 build 门**（`war3rs.ps1 build`＝`cargo build --workspace --release`）：**exit 0**，`Finished release … in 25.32s`（`full-build.log`，21:54）。其后唯一代码改动＝测试文件纯空白格式，`src/` 未变，未重跑。
- **本窗套件读数**（final2）：motion_truth_e0250 19/0、melee_parity_e2e_b8 4/0、motion_chain_e0250 3/0、motion_g_e0284 10/0、unit_cmdexec_e0250 6/0、evidence_index_format 5/0、lib 649/0（motion_angle 7 测在内）。较 HEAD 新增 27 测 1 结果块（19＋7＋1）。
- **e2e 实测**（待提交树上 `--nocapture` 复跑，`e2e_motion_nocapture.log`）：`frames=1739 t=43.4735 dist=8256.1 speed=190 max_err=0.1074 arrival=[0.0, 1536.0]`。
- **环境与佐证**：主目录直跑、无他窗在途；每道门前后 `git status --porcelain` 除本窗文件外零差异（`status_before_full.txt`／`status_before_final.txt`／`status_before_final2.txt`）；HEAD 全程 5895ed3f＝origin/main。LNK1104：`--no-run` 预热 61 轮收敛（累计 242 次，`no_run_summary.txt`），门内 0 次。
- **静态检查**：`cargo check --workspace --all-targets` exit 0、0 error；rustfmt `--check` 本窗 11 个 Rust 文件全部干净（`world_runtime.rs` 在 HEAD 不干净、本窗改写后干净）。
- 零 REA job、零 War3.exe 启动、零 attach。
- **边界**：以上证明的是「按增补四转录的产品代码在既有与新增向量上自洽」，不是原版功能完成——真实对局里运动链为空（§5-1），沿留见 §5。
