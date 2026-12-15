# EVT-SCHED-W AUEvtContext 域对合消费刀（menu 台账 R374·无限开发循环轮训窗自任开发·第十九轮）

- 日期：2026-12-15。模型：GLM-5.3-Flash〔GLM-5.4 声明由宿主轮触发解析·本会话不可自切如实注明〕。
- 性质：纯查库对合消费零码·零 REA job（桥冷＝零桥通道·本窗连零桥也未投）·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台。全量未跑〔多窗口令〕。

## 目标

消费 R372 沿留①＝`0x6f850ab0` 尾段 **EvtSched 分发投递**（EV50 订正现文）与 e0206 域（AUEvtContext 事件调度域）**对合**：a) 查库对合（`0x6f0578d0` 键匹配语义 vs EV49 尾段调用形逐项对拍，结论落 e0341/e0206 双档注记）；b) 产品承载普查；c) 若可落码先写证据契约；d) 证据空洞登记沿留不猜补。

## 开工对账

- git fetch 后 HEAD 现读＝`e8dcc053`（R373 已落库：失败支＝CDataRecycler 回收转发定谳·消费 R372 沿留②）。**任务书所引「顺延取号 R373」已被前身窗占用**——按撞号配方（先落库保号、后到让号）本窗让号取 **R374**。
- 本窗任务面（R372 沿留①＝EvtSched 域窗对合）**未被前身窗消费**，范围有效。
- menu 台账末节现读 R373；tr-glue 前沿行现读 R373。行尾现读（git ls-files --eol）：e0341 i/lf w/lf；e0206 i/lf w/**crlf**；menu 台账 i/lf w/lf（任务书「CRLF 检出」旧口径过时，此班 w/lf——INDEX-menu 先例「逐班现读为准」）；tr-glue i/lf w/lf。四件 blob 均 LF，增量一律走 BLOBFILE 自 HEAD blob。

## 证据 ID 与查库命中

- 消费：e0341 EV49（L1659-1663 零桥全形）/EV50（L1665-1669 判读勘正）/EV51（L1671-1674 失败支回收转发）；e0341 **L1085-1086（E10 域·R225 窗）同体同站先例登记**（本窗对合第一优先命中——edx=0x18/push 0x14 形对合 R225 已录，EV50 为其复述）；e0206 L72（AUEvtContext 族全链·查询体语义）；e0206 L51（FUN_6f0579b0 全局桶链走查先例）；e0325 L138（键 0x12 站·同体异键互证）；e0325 L444（R98 链·0x14B/观察者集合旧读法）；E-0231 L51/L536/L544（EvtSched 线程名/配额仲裁/mgr 0x6fbb82bc 域边界）；e0092 L92（CDataRecycler 0x6f78a5c0 回收 join＋「耗尽起 vtable+0x10 释放」）；e0193 事实 I（锁 A 对）；E-0204 L27/L46（FUN_6f027700 EvtSched 分发条件沿留在档）。
- 产品承载（b 项）：`crates/war3/src/glue/evtctx.rs`（439 行·R371 落码＝lookup_notify 模型：bucket_index=key&7/walk_until_key 全局桶头 0x6fbb8880 直址/三分门 Miss·Dispatch·Done/DISPATCH_VA 锚；L99 宿主形 +0x80 桶组/+0x20 锁组；L168 param_1/param_2 直通注释级）；`menuflow/runtime/lan.rs` L1416（R225 消费落注：0x6f850ab0 体级＋「失败支 851150 即时分派」旧读法）；`tick_consumers/anchors.rs` L268＋`world_runtime/world_sim_sub/request_queue/ws30_threshold_timer.rs` L284（E-0231 EvtSched 域承载＝族布局锚＋子系统单例 [0x6fbb82bc]）。
- grep 全证据域「6f0578d0」共 6 档命中（e0206/e0204/e0325×2/e0341×3）——查库闭环，无空洞新钉。

## 对合结论（EV52 落 e0341；e0206 落对合注记节）

五项对拍（EV49 尾段调用形 vs e0206 L72＋evtctx.rs 转录）：

1. **EDX=0x18＝键参 ✅**：bucket_index=key&7→桶 0（evtctx.rs 在库模型）；e0325 L138 键 0x12 同体异键站（MAPCHECK 域）互证键参随事件域变值。
2. **push 栈结构＝20B 事件记录 ✅**：时戳+码+三出参＝Dispatch 分支直通参（evtctx.rs L168「param_1/param_2 直通」在档）。
3. **push 0x14＝记录尺寸 ✅**：4+4+12=20B 自洽；e0325 L444「0x14B」孤例＝旧读法伪影候选（域外档只登记；R225 L1085 已裁 0x14 形对合）。
4. **ECX=[esi+0x14]＝查询体 this ⚠**：this 形=宿主（+0x80 桶组/+0x20 锁组）；全局桶头直址走查不经过 this（evtctx.rs L111/L139＋e0206 L51 先例）——[esi+0x14] 槽值身份（AUEvtContext 单例 0x6fbb8800 指针 vs 内嵌同构上下文）＝空洞沿留；R225「调度队列」vs EV50「AUEvtContext 上下文句柄」＝同一槽双标签张力，0x6f0578d0 非入队体→「上下文句柄」读法贴签名，「队列」＝措辞勘正候选。
5. **eax 门 ⚠**：0 返回→回收支（EV51 CDataRecycler）；Miss→0 读法与「未命中无投递目标→回收」自洽＝候选；evtctx.rs 三态不承载返回值＝模型缺口沿留（0x6f0578d0 体级返回值映射未逐）。

**域标签勘正**：EV50「EvtSched 分发投递」中「EvtSched」＝E-0231 引擎调度线程名借用（FUN_6f05e410『Engine %x』线程·mgr 0x6fbb82bc 定时器族域）；0x6f0578d0 本体域＝AUEvtContext（e0206 L72 RTTI 名签定谳·单例 0x6fbb8800）；两域单例（0x6fbb82bc vs 0x6fbb8800）零交叉证据；E-0231 L51 泵并列先例（FUN_6f05dce0 配额仲裁＋FUN_6f05fb10 AUEvtContext 状态泵同跑 EvtSched 线程）＝「域≠线程」区分锚。净读法＝0x6f850ab0 尾段＝**AUEvtContext 域键 0x18 查询投递**（运行于 EvtSched 引擎线程语境）；EV50「归 EvtSched 域」措辞＝勘正候选（原文不回改）。

**失败支旧读法融合**：e0325 L444「观察者集合 +0x664 vt+0x10(记录,长)」vs EV51「+0x664 CDataRecycler 回收器」——融合候选＝+0x664 成员＝CDataRecycler 对象；e0092 L92「耗尽起 vtable+0x10 释放」＝旧读法「vt+0x10」来源（回收器内部释放被误挂为观察者分派）；R225 L1086「+0x664 观察者集合」同勘正候选（域外档/旧注记只登记）。

## 实现范围（b/c 项裁决）

- **产品承载已存在**（evtctx.rs lookup_notify＝0x6f0578d0 模型）＝无承载缺口。
- **模型缺口属体级沿留**（三参调用形/返回门未承载；0x6f05b2b0 分发体未取＝e0206 沿留）——体级未闭不动模型，**零行为落码**（c 项不触发）。
- **lan.rs L1416 注记两处旧读法**（「调度队列→EvtSched」域标签＋「失败支即时分派」）与 EV50/EV51 勘正未对齐——**本窗不改 lan.rs**（任务书面＝双档注记；注记勘正消费登记移交）。

## 验证结果

- 纯注记对合＝cargo 门不适用（零 crates 触及）。全量未跑〔多窗口令〕。
- 对拍机械性自查：EV49 全形（e0341 L1085/L1661 两窗两通道读数一致：edx=0x18、push 0x14、[esi+0x14] ECX、失败支 eax==0→851150）；键桶映射 0x18&7=0／0x12&7=2（evtctx.rs 模型公式在库）；20B=4+4+12 算术自洽。

## 未决项（沿留移交 R375 起）

1. [esi+0x14] 槽值身份定谳（写方站普查 or 0x6f0578d0 头块桶头寻址形态零桥）。
2. 0x6f05b2b0 分发体＋0x6f0578d0 eax 门返回值映射（e0206 沿留续）。
3. lan.rs L1416 注记 EV50/EV51 勘正消费（域标签＋失败支回收转发两处）。
4. e0325 L444「0x14B」旧读法候选域窗裁定（域外档）。
5. E-0204 FUN_6f027700 EvtSched 分发条件沿留（在档不动）。
6. MINIMAP-NORMBOX-EV2 在途照录；EV22 余项照录。

## 提交清单

- docs/evidence/e0341.md（增补 EV52，BLOBFILE 自 HEAD blob）
- docs/evidence/e0206.md（增补对合注记节，BLOBFILE 自 HEAD blob）
- .zcode/plans/menu-parity-ledger.md（R374 节，BLOBFILE 自 HEAD blob）
- docs/tracks/tr-glue.md（前沿「已取证」行 R373→R374 整行替换，BLOBFILE 自 HEAD blob）
- .zcode/plans/evt-sched-w-20261215.md（本记录）
- EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；盘面 M 七件（MINIMAP-NORMBOX-EV 过夜在途）＋logo.png 零触碰零卷入。
