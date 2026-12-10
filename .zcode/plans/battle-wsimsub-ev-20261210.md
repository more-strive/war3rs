# 任务档：WSIM-EV 世界模拟本体·订阅面取证窗（对局台账 R219）

- 日期：2026-12-10。开工基线 HEAD `1f70609b`（台账末节 R218）；全库零 R219 认领、
  E-0231 班次零 WSIM 占用（开工 grep 核定）。基准哈希实测与 EVIDENCE 一致：
  - War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- 性质：**纯取证窗**（零 crates/ 行为码、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
  通道=零桥 capstone 静态（R217/E-0250g 先例）；如需大体重伪码再评估热桥投递（spool 开工时空）。
- 工作树他窗在途零触碰：SPLAT-W5b 后续（render/frameui 系＋worldrender 台账）、
  MENU 系（glue/textarea.rs）。

## 目标（E-0231 未决① 残面＝沿留 3「族2/3/4 业务与订阅对象族」）

世界模拟本体=GameTick 引擎侧唯一消费域（Ipse 调度域）的**订阅面**：谁把 CSiRequest
订上四族队列＝引擎 per-tick 更新的订阅注册表。四件：

1. **订阅 callers 全表**：订阅原语 `FUN_6f0437e0` 全镜像 E8/E9 callers 站定界宿主函数＋
   通道分类（JASS TimerStart/ResumeTimer 在档通道〔E-0211/E-0327〕vs 引擎内建订阅者）
   ＋容器实参来源（显式 `FUN_6f037ca0` 源包装 vs 缺省 this[2]）。
2. **族2/3 派发槽 vt+0x48 实现类普查**：全镜像 vftable 扫描（RTTI COL/TD 直读＋purecall
   门）→ 可订阅周期更新类全集（在档锚：`CBhPoProjectile` vt 0x6f960af8／基 `CPrBehavior`
   0x6f9601e4 +0x44=purecall／兄弟 `CBhPoBehavior` 0x6f960a98——E-0250 增补六）。
3. **族4 业务一跳**：直调回调 `FUN_6f0fa7b0`（24 位句柄链实体通知，班十七轮廓）的
   8 位 tag 双值分派 callee 定名＋节点 extra 域消费＋`FUN_6f0fa210` 访问器体。
4. **族1 载体定谳**：`[0x6fbb82fc]`（Agile mgr+0x40 指针槽）写站全表＋目标对象身份×
   `FUN_6f103d60`（Ipse 0x978B ctor，班十九 301L）五队列构造实参对合
   （族2=+0x14／族2l=+0x68／族3=+0xBC／族3l=+0x110／族4=+0x164，步长 0xA8——班十七+E-0250）。

## 查库先行（命中即引，零重复取证）

- E-0231 班十六..二十（`e0231-family-identity/family4-business/agile-sched/family-names/
  template-lattice` 五摘要）：订阅原语体（vt 槽2 虚调）、族基址布局、族4 分发器轮廓、
  族名终局（Relation/Relation(l)/Behavior/Behavior(l)）、Si×Pr×Tempest 格架、Ipse ctor 五队列。
- E-0250 增补五/六（`e0250g-agile-*`）：节点类 `CSiRequest<CPrBehavior,J>`、派发对
  （FUN_6f037140↔mgr+0xBC/0x110；FUN_6f037190↔mgr+0x14/0x68）、vt+0x48 协议、重插臂
  6f0364c0/6f036530、驱动归属（GameTick 门体 vs AsyncIdle 泵 FUN_6f02eef0）、
  CBhPoProjectile comp 全链（ctor 0x6f0fbc40/vt+0x48 目标 FUN_6f120440）。
- E-0253（Ipse 会话管理器创建链 0x6f031ce0→0x6f0337f0→ctor/写站四处）；
- E-0327（ResumeTimer 重订通道 0x6f0437e0 在档）；E-0267（CProximityMap=PrMaps 域，
  6f0fa210 复检在档、注册侧未逐沿留）；E-0330（`JassRegisterNative` 域邻接）；E-0211 勘误段
  （[0x6fbc5fb0]+0x10 借出通路）。

## 产出（计划）

- `evidence/parsers/probe_e0231ae_wsimsub_ev_static.py`（零桥 capstone；自检 a.. 全过才 --write）
- `evidence/summaries/e0231ae-wsimsub-ev-static.txt`（确定性输出，双跑同哈希）
- `docs/evidence/e0231.md` 增补（WSIM-EV）节＋本档
- EVIDENCE.md E-0231 行增补 token（BLOBFILE，字数纪律）＋tr-battle.md 待取证行＋台账 R219 节

## 验证结果（实际输出；全量未跑——多窗口令）

- 探针自检 **a..i 全 PASS（0 fail）**：0 目标 sha256/1 基址/a TimerStart 站恰一/b TimerStart 宿主在集/c 订阅原语体形/d 0x6f0430d0 容器归属/e CBhPoProjectile 槽18 锚/f CPrBehavior purecall/g 族4 两体非空/h 门体重钉/i 五构造站恰 5＋名字串全抽。
- 摘要 `evidence/summaries/e0231-wsimsub-ev-static.txt` **双跑同哈希** `c6dd16c8…b52ca`（521,872 B；探针 sha256 `63ca5921…f5c9f`）。
- 索引增补列整格校验＝ **ALL PASS: 336 rows**（E-0231 增补列超 160 → TIMER-EV2/TIMER-W3 两 token 迁档后过）。
- 零 crates/ 触碰＝零 cargo 动作；零 War3.exe 启动/attach；零运行期探针；零 REA job（spool 开工空、全程未投）。

## 未决与沿留

1. 族1 载体对象身份与写方（寄存器形写站——disp32 扫描不可达；FUN_6f02cf00 50 条内无 [+0x40] 直写）。
2. CAgentTimer plain 族容器槽2 订阅体逐类（ability/buff 节点 callback 载体与落族归属）。
3. CBhPoBehavior slot18 体 0x6f102770 与其 comp 创建链。
4. `?$CSiDispatch@VCAgentTimer@@K@@` vtable 0x6f952360 完整槽表。
5. 族4 巡检×E-0267 rect→空间写接缝。
6. 0x6fbb82fc 寄存器形全谱。
班十九/班二十族名映射勘误候选（族2=Relation main／族4=PrMaps Optimizer）归 E-0231 归属窗（本窗已在增补节登记；主字节为准）。
