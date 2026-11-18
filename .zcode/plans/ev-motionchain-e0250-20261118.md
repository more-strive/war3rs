# 任务记录：单位移动持续执行链接线刀（ev-motionchain-e0250，2026-11-18）

本窗=单位移动与订单执行窗（w9 worktree）。本刀=纯消费零新 REA job。

## 角色与认领

- 轨道：单位移动与订单执行（TR-P2 支线；前窗=ev-movexec-consume 十七刀停窗）。
- 认领=把已落库部件接成持续执行链：`unit_orders`（接单）/`motion_exec`
  （执行核+泵）/`order_validation`（验证层）/`formation_band`（编队）/
  `pathing`（可走性）互未接线，`UnitCommandRuntime::tick` 仅返 Pending。
- 查库核对：TRACKS 359/361/368 行（执行核/增补二/线C 消费）零在途认领；
  E-0250 增补二（0xd019c 链 asm）已闭合前窗阻塞缺口；哈希开工复核
  War3.exe `487622df…`/Game.dll `e04d1716…0c3a` 吻合基线；开工基 f52984e3。
- 并行窗：w8（tick_exec/world_entry 在途）——共享文件 world_entry 本刀
  只做接线增量，提交前 `git diff HEAD -- <file>` 复核净集。

## 证据依赖（全部在库）

E-0250 主班+增补一/二/三（asm 直读复核：`_dump/e0250-d1|c3|c4|c12`、
`e0250-mov-k|f`、`e0261-a`）；E-0261（下单带/环回退/编队/复位站）；E-0262
（选择域 [player+0x34]）；E-0210（泵/case 表/wire）；E-0231（时钟泵/
AsyncIdle 到期批处理门）；E-0213（暂停域）。本轮新直读校准四件：

1. **装载族 6f6b2c70**（`_dump/e0250-c12/0x6f6b2c70.c`）：下单装载**即时
   直调 FUN_6f6b6700**（读订单记录/现位/vt+0xe4 速度/vt+0x118 混合/
   handle=FUN_6f773bb0() 门）——**首施加=装载即执行，无独立首臂 t 选择**；
   后续由 fba0 尾 re_arm 自续。
2. **预步 6f11f9d0**（`_dump/e0250-d1/asm_6f11f9d0.txt`）：fba0 头 CALL；
   门=[comp+0x1c]（队条目）非空→bf30({−vy,−vx},1)=cb20({0,0})+ce30
   增量→**再锚定（base+=vel·syn）+速度清零**；两 callee 6f11e060/
   6f1203a0 体未档（G4）。
3. **复位站 6f11da90**（`_dump/e0261-a/FUN_6f11da90.c`）：软减 {零元−vel}
   →bf30(…,1) 再锚定+清零；comp+0xc0/+0xc4 清；持有对象 +0x88|=0x100000。
   =停止/复位机制体（触发行为带=G3 未档）。
4. **队选 6f1064a0**（`_dump/e0250-mov-f/0x6f1064a0.c`）：[comp+0x14]
   bit31→mgr+0x110:mgr+0xbc；泵走 mgr+0x68/+0x110+游戏域队（6f02eef0）。

## 证据契约（持续执行链全序）

submit 0x11（world_order 22B）→出站门→outbox→flush_outbox（帧文法）→
chain→frame 内时钟泵信用→命令泵 fire（FUN_6f30ada0 观察者对+4/+0x10）→
**消费带**（产品=MemberA 观察者收集；引擎=FUN_6f216530 读 cmd+0x1c 订单id/
+0x20·+0x24 目标点 f32 位型）→CGroup 广播（FUN_6f2110e0 选择快照逐句柄；
选择域=[player+0x34]，产品=SelectionModel）→多员时编队布点改写
（FUN_6f8ad6e0 布点四连查）→推入原语（FUN_6f680620 掩码门+插队集+记录）→
**装载即时首施加**（6f6b2c70→6f6b6700→6f773bf0 地图域钳制 6f02f150→
fba0）→fba0（预步再锚定清零→步进 6f11ff20→夹取→|v|/角度→吸附臂→快照→
re_arm→速度装位→清位）→provider 双域（位置=base+vel·syn）→
AsyncIdle 到期批处理门（[CGameUI+0x258]==0∧[host+0x3c]==0）→泵
（6f02eef0 量子切分）→walker 弹出到期→延迟体（6f6b2480 族）→再施加→
尾发射 FUN_6f039010(this,0xd019c,id)。到达=门 2 零臂（speed²·D6a48>dist²）
→|v|≈0→吸附写位+vel=0；脱离=吸附+计数归零双门（vt+0xa8 体=G8）。
停止=0xd0005 恒受理不入队+行为带→复位站 6f11da90（vel 清零+再锚定）。

## 实现范围

1. `world_runtime/motion_exec.rs` 增补：apply_step 头部预步（asm_6f11f9d0
   主体转录；callee 两体未档=G4）+journal PreStep 行。
2. `world_runtime/motion_chain.rs` 新模块：`UnitCommandRuntime` 升级迁入
   （接单模型保留 unit_orders 纯函数；MotionProvider/MotionComp 替换旧
   PositionProvider/MovementComponent 占位）+MotionChainCells（MotionCells
   +p4(BSS 8240)+p5(延迟对象+0x8c)+地图域 Agile+0x6c/+0x70+余量 8238）
   +地图域钳制 6f02f150+装载首施加+驱动（泵/walker/帧原点/延迟体/0xd019c）
   +复位站+移除+暂停门+位置单一源（provider 对解）。
3. `world_runtime/unit_orders.rs`：UnitCommandRuntime/PositionProvider/
   MovementComponent 迁出（→motion_chain）；接单纯函数/记录/常量保留。
4. `world_entry.rs` 接线增量：`unit_commands` 域+MemberA 消费带观察者
   （0x11 收集）+帧尾排空（选择广播→接单→装载）+AsyncIdle 到期批处理钩。
5. `tick_runtime.rs` 增量：WorldTickHost 新缺省钩 `motion_due_batch`
   （AsyncIdle 批处理门开时调用；引擎=FUN_6f02eef0 AsyncIdle 下游）。
6. 编队/验证接线：广播多员→formation_band::group_member_order（Oracle=
   产品可走性格面供给，FUN_6f10ef30 内部=Oracle 边界禁伪造）；接单后装载前
   环回退目标修正（order_validation::ring_fallback+WalkabilityProbe）。
7. 测试 `tests/motion_chain_e0250.rs`+模块内嵌。

## 验收向量（逐帧预期；cells 显式供给）

- V-M1 直线：(0,0) speed100→(300,400)（dist500/OUT_C=5s；p4=1s 重施加）：
  逐帧位置=100·t·(3/5,4/5)；t=5 吸附落 (300,400)、vel=0、ArrivalDetached；
  0xd019c 事件序=每施加一发。
- V-M2 障碍：格面阻挡带→环回退修正目标→朝修正点逐帧移动。
- V-M3 不可达：目标全域阻挡→预算耗尽放弃站→journal CantPath 行（发射面
  =G 沿留⑭ 不伪造事件）。
- V-M4 重下令：中途新点单→记录覆写+旧条目 |=0x10000 抑制（journal
  SuppressedOld）→转向新目标。
- V-M5 停止：中途 0xd0005→恒受理+复位站（vel=0+再锚定）→位置冻结；
  记录不清（恒受理不入队=asm 直证；记录清空=G3）。
- V-M6 暂停恢复：queue+0x4c bit0→drive 零点火零位移；清位恢复。
- V-M7 移除：复位+条目移除+后续 drive 零效；位置=最后值。
- V-M8 e2e 正式入口（真图 Booty Bay）：select→submit 0x11→flush→frame→
  泵 fire→消费带→广播→接单→装载→逐帧驱动→位置链=V-M1 形；不直调
  apply_step、不手工注入状态。

## 取证缺口清单（交独立取证窗）

- G1 6f773bf0 两臂 fba0 实参装配五连 clamp（0xfd000000/0xfd800000 位域族
  ≈v/32 或 0；槽位映射未钉）0x6f773c2d..0x6f773d78——产品以显式供给直入。
- G2 6f11fde0 p3={cur_x,cur_y,*p4} 语义（XY 目标=现位？Z 域路径？）+handle
  选择位 [obj+0x20]&0x8。
- G3 行为带 6f651920 未逐句（stop→复位站调用边+订单记录清空写方）。
- G4 预步 callee 6f11e060/6f1203a0 体未档。
- G5 锚/帧更新写方（⑲沿留）——产品=驱动侧帧原点记账。
- G6 观察者注册站（⑱沿留）——产品=MemberA 订阅（观察者对两成员位形）。
- G7 0xd019c 下游消费面（FUN_6f039010→[vt+8](0x40190065,键,id)）。
- G8 延迟对象 [obj+0xb4] 计数初值/终局 vt+0xa8 体——到达脱离=产品承载。
- G9 装载 setup FUN_6f6b1280/6f6b8a40 体未档。
- G10 vt+0xe4 速度 getter/vt+0x118 混合体未逐——产品=单位速度域显式供给。
- G11 [comp+0x14] bit31 队选位写方（mgr+0xbc:mgr+0x110）——单队列模型承载。
- G12 0x10 UnitOrderBasic wire 四域语义（UNPROVEN）——消费带不接 0x10。

## 进度

- [x] 开工核对（哈希/认领/查库/w8 他窗在途隔离；后另有经济窗短暂进驻
      w9——其文件自行撤离，本刀全程未触其内容）
- [x] 证据直读（四件新校准+全链 asm 复核）
- [x] motion_exec 预步增补（+snapped 位+re_arm Vec 模型加固〔池节点
      语义：越界/异源下标不标记〕）
- [x] motion_chain 新模块（含 hold 无点族复位站承载/零速保持〔R-UM-1〕/
      退化 quantum 守卫〔默认 cell 位形防死循环——tick_handler_lifecycle
      回归暴露后修复〕/域面环回退+编队布点/消费带收集器）
- [x] world_entry/tick_runtime/netcmd 接线（MemberA 订阅+帧内排空广播+
      motion_due_batch 钩+泵槽位带 set_slot_band〔E-0210 刀G 槽位透传——
      0x11 经本机槽全通带〕）
- [x] 验收测试（模块 20+unit_cmdexec 升级 6+e2e 3）
- [x] 登记（e0250.md 消费注记三+TRACKS 行+EVIDENCE 开发列）

## 实现中发现与勘正（链内口径）

- **槽位带缺口**：产品泵固定 Gated 致 0x11 被实时门抑制（realtime_admit
  集外）——E-0210 刀G「param_2=槽位透传」证据复用：链步进按记录槽位
  `set_slot_band`（本机槽=全通）。
- **格面编码口径**：自由格=0x00ffffff（低 24 链 id 0xffffff=无链；链 0=
  有链→Undetermined 非_PASS）——测试格面值修正。
- **到达时刻**：到期施加按软浮点累加可差 1 ulp 落后一帧（位置外插本身
  精确落点）；吸附施加收敛累积漂移（≈2e-3/5s 量级）到精确目标。
- **帧内序=引擎序**（e2e 实测确认）：turn 环信用→泵 fire→消费带（本刀=
  AsyncIdle 钩内排空）→装载即时首施加→AsyncIdle 到期批处理。

## 验证结果（2026-11-18 冻结核对树 w9f=HEAD f52984e3+本刀文件）

- 聚焦：`--lib world_runtime::motion` **20/20**；`--test motion_chain_e0250`
  **3/3**（正式入口真图/域面/编队）；`--test unit_cmdexec_e0250` **6/6**
  （升级版）。
- 同域回归：entry_cmdqueue_e0231 15/15、camera_state_e0213 5/5、
  netcmd_e0210 10/10、world_entry_e0231 10/10（量子守卫修复后）。
- 全量 `./war3rs.ps1 test`（w9f）：见下方终态记录。
- `./war3rs.ps1 build`：见下方终态记录。

## 终态

- 全量 `./war3rs.ps1 test`（冻结核对树 w9f=HEAD f52984e3+本刀 14 文件）：
  **exit 0，253 套件 ok，2487 passed / 0 failed**（首轮跑 render_terrain
  两测 DotA 临时档瞬态挂、单套件复跑 5/5、复跑全量净绿）。
- `./war3rs.ps1 build`：exit 0（workspace release Finished 2m28s；余警=
  在档基线族，本刀零新警）。
- 提交基=worktree w9（detached f52984e3）私有 index；落 main=rebase
  当前 main 后 CAS。
