# 任务记录：battle-trigclear-ev2-20261207（对局线 TRIGCLEAR-EV2 纯取证窗，台账号位 R143）

## 目标

TriggerClearActions 执行环沿留清账——e0245.md「消费注记（2026-12-07 TRIGCLEAR-W，R132）」未决移交四件取证定谳，交付落码契约给后续纯消费写码窗：
①U-2（主面）：执行期清空对已排队动作的时序影响（执行环与 +0x44 链引用关系、清链核节点 free 与执行环载荷引用是否相交、引用计数在执行中清空的位级行为）；
②U-1：载荷 vt[0] 析构深体（句柄表注销、triggeraction 包装失效语义）；
③U-3：FUN_6f278690 插入位（沿添加序定谳）；
④U-4：FUN_6f1205ce 节点 free 深体。

## 证据 ID 与资源依赖

- 在库引用（查库先行，命中即引零重复取证）：docs/evidence/e0245.md（增补 JGAP-EV 节 §Q2＋消费注记 TRIGCLEAR-W）＋e0327.md Q3（链头域/RemoveAction 族）＋e0211.md 行 41/178/180/324/325/487/488/866（trigger 域＋执行环在库面）＋e0269.md §2/§3/§4（三侵入链表头哨兵 {self,~self}×3、折算环判空形、域对象运行期填充先例）＋e0178.md 行 47（CAgent slot0 析构链摘录）＋e0053.md 事实⑧（0x6f1205ce=Storm!#403 free 定谳）＋e0239.md 行 30（slot7 tag getter 五类全景）＋e0323/e0336（无关）＋evidence/summaries/jgap-ev-static.txt §Q2（清链核 60 条全录）＋jgap-ev-emu.txt E5（free 实参序）＋e0211i-discovery.txt（四类 vt 全槽 dump）＋e0211p-trigger2.txt 行 40＋e0211m-trigger.txt＋ev-p3-arm_master.txt 行 339（FUN_6f278690 伪码 job a9）＋raw（out-20261112091011-e0211-h-runloop＝6f279d80/6f27a5e0 伪码、out-20261112090646-e0211-f-executor＝6f279d30 伪码、out-20261117142021-ev-p3-arm-a9-attach2＝6f278690 伪码、out-20261113140505-e0211i-c-triggervts＝6f278330/6f0218c0 伪码、out-20261112031234-e0178-b-cagent＝6f0218c0 伪码）。
- 本窗新产（零 REA job、零桥、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰）：
  - 静态直读 evidence/parsers/probe_trigclear_ev2_static.py → evidence/summaries/trigclear-ev2-static.txt（**30/30 PASS**，sha256 `03e57edd0b849fac9a658a45f165b733018539ef7b0cb877efbeec0e0673120d`，--write/--check 双跑同哈希）；
  - 真字节执行对拍 evidence/parsers/probe_trigclear_ev2_emu.py（uc_emu32 通道，配方先例 probe_jgap_ev_emu.py）→ evidence/summaries/trigclear-ev2-emu.txt（**39/39 PASS**，sha256 `e0c0f2c66d49dde64593b1db7457c506df60d83e1d69b68f57f0b30fb8968c25`，--write/--check 三跑同哈希）。

## 四件定谳（详细）

### 链形定谳（T1 emu 位级；U-3 载体）

- CTriggerWar3 动作链＝侵入双链哨兵对：`{+0x40 头游标=最新节点, +0x44 尾游标=最先添加节点}`，空链 `{self, ~self}`（判空=读 +0x44 ≤0，与条件链 +0x34/+0x38、事件带 +0x28/+0x2c 同构=e0269 §2 在库互证）。
- 节点 TriggerActionNode（0xc，tag 0x6fb887e8）＝`{+0 旧向 prev, +4 新向 next（负=~addr 尽头编码；正=差值形双态解码——清链核 0x6f278e45..54 not/sub-add 形）, +8 载荷}`。
- FUN_6f278690（AddAction 核）头插 +0x40 端：`node+0=[trig+0x40]旧值; node+4=[旧+4]; [旧+4]=node; [trig+0x40]=node`（汇编 0x6f27871f..32 四写＋emu T1 两次插入链形逐域位级）。**U-3 定谳：插入位=链头（+0x40 端）→执行序与清空序均沿添加序**（最旧在 +0x44 端先被遍历/先被摘）——产品现状「沿添加序」正确。
- 载荷建立＝AGILE 借出链（FUN_6f27a190→FUN_6f0219f0→FUN_6f038b20(域对象)→FUN_6f1012b0(1)→[+0x54]）取 CTriggerAction 实例 rc 对＋FUN_6f27a320(code)（code→编译函数绑定，e0211 行 40 在库）；alloc＝Ordinal_401(0xc, 0x6fb887e8, -2, 8)（S4 实参序）。分配失败支＝哨兵惰建形（edx=&[trig+0x40] 走既有链迁移段；emu 分配替身不失败＝不触发，伪码歧义如实注记不强行定谳＝沿留）。

### U-2 主面定谳（T3/T4/T6 emu 真字节＋S5 静态锚）

- 执行环 FUN_6f27a5e0：**ECX=AGILE 借出实例（执行会话）、param_1=trig+0x3c（动作链基游标）**（emu T6A 位级＋静态 S5 汇编站 `lea eax,[ebx+0x3c]; mov ecx,esi; push [ebx+0x78]; push eax; call 0x6f27a5e0` 双证——**e0211 行 41/325、e0211p 行 40「FUN_6f27a5e0(会话+0x3c,…)」读法勘误候选**：实参=trig+0x3c、ECX=借出实例非 trig 非 6f1c3200 惰建对象；param_2=[trig+0x78]=waitOnSleeps、param_3=wait 位（FUN_6f279d80 [ebp+8]））。
- **执行环＝原地遍历 +0x44 链，非快照非拷贝**：TriggerExecute 链（0x6f1f9100→FUN_6f1d1410→FUN_6f279d30〔ctx 压槽2＋[trig+0x58]/[trig+0x5c] 计数++〕→FUN_6f279d80〔[trig+0x60] pending++〔e0211 行 488「[会话+0x60]」勘误候选二〕→借出链取执行会话 rc 对→源 vt 槽2(0x80274,0x80274)〕→FUN_6f27a5e0）；遍历=当前节点从 [trig+0x44]（最旧）起沿 [节点+4] 推进至 ~self 尽头（`test/jg` 判空＝推进后判定），每节点取 [节点+8] 载荷（CTriggerAction）经 vt 槽7（vt+0x1c）同步执行；每迭代分配 TriggerActionNode（0xc）头插会话 +0x5c 链锚、TriggerActionNode[+8] 槽对当前载荷 **rc++（执行先于引用——虚调后才 ++；换载荷无 rc--＝每迭代新节点槽恒零；归还归尾支 FUN_6f27b9a0/27a2f0/279950 真体＝沿留**；尾支 ECX=会话/会话+0x24）。
- **执行中清空时序**（T4 真字节跳板 `mov ecx,trig; mov eax,0x6f278dc0; call eax; ret` 内嵌清链核）：
  1. 清链核 FUN_6f278dc0 与执行环**同端同序**：每轮重读 [trig+0x44]、解链写站 `[edx+4]=[esi+4]` 把 [trig+0x44] 更新为下一节点——**全链摘除**（free 序=[nd1,nd2,nd3] 位级）；
  2. **正在执行的载荷被 dec rc→0 即 vt[0] 析构**（T4 d0stub=1 位级；动作函数尚在栈上＝执行中自析构＝引擎原版真实行为）；
  3. 未执行载荷全链析构（D0 真链 slot7 各 1）；
  4. 执行环返回后对已析构载荷 rc++ 回写（T4 wrp1 rc 终态=1＝析构后写＝UAF 写形）；
  5. 迭代器推进读已 free 节点 [node+4]＝**解链段清零值 0**（0x6f278e5e/e64 `[esi]=0/[esi+4]=0` 写站）→`test/jg` 判负退出＝**后继动作不再执行**（位级安全退出形）；
  6. **UAF 边界登记**：退出值确定的前提=解链清零在 free 前＋节点内存未被 allocator 复用；真 Storm free 复用行为未证（emu 分配替身 no-op free 不复用）＝UAF 面如实登记。
- **产品语义勘正候选**：R132 消费注记「队列分立：TriggerExecute 调用时快照 actions 推入 pending；清链不回收已入队条目」——引擎**无独立队列**（无快照无搬移、执行环原地遍历）且执行中清空时**正在执行与未执行载荷全部被析构**（仅执行环 TriggerActionNode[+8] 槽持的 rc 在清链 dec 后仍存活一轮）——产品 pending 快照模型＝安全近似维持，如实注记。
- FUN_6f279d30 壳级全链（T6B 真字节）：执行序=[wrpG,wrpH] 沿添加序、[trig+0x58]/[trig+0x5c]/[trig+0x60] 各 +1、FUN_6f26b980 栈参=(2,trig)（压槽2）、源 vt 槽2 实参=(0x80274,0x80274)。

### U-1 定谳（S2/S6 静态＋T2 emu）

- 清链核 `call [载荷 vt]`（0x6f278e13/15 站）直达 **slot0=0x6f0218c0＝CAgent 五族共享 deleting-dtor**（e0178 行 47/E-0211i dump 在库值＋本窗 vt 0x6f975188 直读复验）——类特异 slot1=0x6f278330 **不经此路径**。
- D0 体 9 条（S6 全录）：`call [vt+0x1c]`（槽7 tag getter；CTriggerAction='+tac'=0x6f27a2b0）→`FUN_6f0219f0(ECX=tag)`（tag→全局注册节点）→`call [[节点+0x70] vt+4]`（**域对象槽1**，栈参 this）——域对象＝.data 静态类型对象运行期填充（e0269 §4 先例）＝**vtable 静态不可达＝析构真臂（含句柄表注销 Agent2HandleReg 面）在运行期域＝沿留**。emu T2＝D0 真体全链真字节跑通（槽7/域对象槽1 各×2 位级触发）。
- 类特异 slot1=FUN_6f278330（e0211 行 180 在库＋本窗伪码复核；e0211i-bridge 记 888B 与行 180「755B」字数待复核注记）＝`[this+0x24]`（绑定编译函数对象 CJassFunc）rc--→0 时析构→`*this=CAgent::vftable` vt 降级→位0=Ordinal_403 free——**triggeraction 包装失效语义＝[+0x24] 函数引用释放＋句柄域随 D0 链尾失效**（产品 retain(owner != t) 精确摘除协议与之相容）。

### U-4 定谳（S1 静态）

- FUN_6f1205ce＝**Storm.dll!#403 free 导入桩**（e0053 事实⑧已在库定谳＋本窗 S1 字节直读复验：FF 25 disp32=IAT 槽 VA，槽落节内）——**深体=Storm.dll 域，Game.dll 侧仅 6 字节桩**＝「节点 free 深体」命题在 Game.dll 内闭合为桩形态＋Storm 域外部依赖沿留（真 allocator 复用行为未证＝U-2 UAF 边界关联）。调用形 free(node, 0x6fb887e8, -2, 0) 四参（jgap-ev-emu E5 先例＋T2 复验实参序位级）。

## 勘误候选汇总（归归属窗）

1. e0211 行 41/325、e0211p-trigger2 行 40「FUN_6f279d80→FUN_6f27a5e0(会话+0x3c,…)」→实参=trig+0x3c、ECX=借出实例（emu T6A＋静态 S5 双证）。
2. e0211 行 488「[会话+0x60]++」→[trig+0x60] pending 计数（FUN_6f279d80 in_ECX=trig）。
3. 本档消费注记 TRIGCLEAR-W「FUN_6f279d30/6f279d80 动作环与 +0x44 链的引用关系无体级证据」→已闭（本窗 U-2 定谳）。
4. 产品侧「清链不回收已入队条目（产品现状）」与引擎形（原地遍历＋执行中自析构＋全链摘除）语义差＝安全近似维持、注记登记。

## 未决项（沿留登记）

- 尾支 FUN_6f27b9a0/27a2f0/279950 真体（环引用归还＋TriggerActionNode 链回收语义）＝沿留（emu 桩 no-op；T3 断言已钉「每遍历载荷 rc++ 无归还」桩态）。
- FUN_6f278690 分配失败支（哨兵惰建/既有链迁移段）＝emu 不触发，伪码歧义注记。
- D0 域对象槽1 真臂（AGILE 运行期 vtable＝句柄注销面）＝沿留（运行期 dump 归他机/探针窗）。
- Storm free 复用行为（UAF 边界的真实域）＝沿留。
- e0211i-bridge 行 68「info 0x6f278330 888B」与 e0211 行 180「755B」字数差＝待复核注记（伪码面一致）。

## 落码契约（交后续纯消费写码窗）

- 产品 TriggerClearActions 现形（clear_trigger_actions drain actions＋包装 retain 摘除）保留；引擎差分如实注记：①执行序沿添加序＝已一致；②「执行中清空」产品按队列分立（已入队条目存活）≠引擎（全链析构＋执行中自析构）——若后续刀要对齐引擎形，需在 tick_exec 动作环引入「清空登记→当前 tick 环终止＋载荷失效」语义（非本窗，登记接口）。
- TriggerAction 包装失效语义＝函数引用释放＋句柄失效——产品 sync_legacy_clear_actions retain 协议已相容，无需改动。
- U-2 勘误候选落 e0211 归属窗：行 41/325/488、e0211p 行 40 四处读法订正（本窗不改旧证原文，纪律同 e0327 勘误候选先例）。

## 验证结果

- 纯取证窗：零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零 REA job（共享桥未用＝零桥 capstone＋uc_emu32 通道）、零新 E-ID（增补 E-0245）。
- emu 探针 39/39 PASS（三跑 --check 同哈希）；静态探针 30/30 PASS（双跑 --check 同哈希）；evidence_index_format 套件随提交门跑（见下）。
- 全量未跑（多窗口令 2026-12-05；纯取证窗零行为码）。

## 号位史与账目

- 开工 fetch 后 HEAD=3d048bbc（UANIM-EV4 已收班 R141；任务书所记 R140/d1c8ceb5 已过时），台账末节=R142（HUD-SESSION-W 已入库；开窗初判 R141 系 grep 截断误读，追加前重读核定）→本窗先认 R142 撞号，按先落保号让至 **R143**（追加前重读 HEAD 末节核定）。
- 账目＝docs/evidence/e0245.md 增补（TRIGCLEAR-EV2）节（工作树 CRLF 直列追加）＋docs/EVIDENCE.md E-0245 行增补 token＋docs/TRACKS.md TR-BATTLE R142 段＋.zcode/plans/battle-parity-ledger.md R142 节（共享三文档 BLOBFILE 自 HEAD=3d048bbc 字节构造）＋本任务记录（工作树直列）。只提交本窗文件（python -I scripts/window_stage.py commit）。
