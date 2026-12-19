# 任务记录：BATTLE-CINEGATE-EV8（battle 台账 R581·纯取证零码·死窗接替落库窗）

## 目标

接替死窗 sess_058a24a0（BATTLE-CINEGATE-EV7 续棒，2026-12-20 05:25 本机额度停跑判死）消化其留盘件并落库：①留盘件 sha256 机械核验＋探针复跑全绿即收编（ev42 探针/摘要两新件＋ev40 两改件重锁）；②盘面 M 四共享档判前身面在途稿→**自现 HEAD 真身重建 blob**（陈旧基回滚防护）＋前身增量改挂重放；③前身任务记录草稿核实并入本记录后删除。前身面＝R578 节沿留移交主面① FUN_6f379b40 组唤回 own-body 543 条全 SEQ＋静态件④⑥⑦⑧⑨（②FUN_6f67dc40 伤害域窗／③0x6f3aa414 运行期他机本棒不取承原样）。

## 证据 ID 与资源/REA 依赖

- 母本：docs/evidence/e0328.md 增补五十三（R578 既钉面）→本刀落增补五十四节；join 档（前身窗引用，全部在库零新取证）＝e0213（路由全表/③命令卡臂/⑥-b 总分派体/kind 表读法）、e0262（组唤回/组号>10 拒/wire 0x18 族）、e0335（预算 0xc/快照构建调用形/Realize）、e0310（0xd0142＝GetIssuedOrderId 空订单哨兵）、e0250（增补二十三 gs×owner 核）、e0245/e0340/e0313/e0129/e0206/e0325/e0341/e0067/e0223/e0070/e0260、slot3-arms 摘要（R394）、tr-battle R578 行、ev40/ev41 摘要、在档 Ghidra 伪码 `_dump/e0260/0x6f379b40.c`。
- 零 REA job（零桥 capstone＋PE 直读）；Game.dll sha256 e04d1716…0c3a 动前实跑一致（本窗 python 实测 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 13187048B）。

## 未决项（沿留移交 R582 起·以台账 R581 节与 e0328 增补五十四沿留行现文为准）

①FUN_6f3752c0 五臂体逐支（FUN_6f375ea0/FUN_6f376020/FUN_6f375100/FUN_6f377a50/FUN_6f377960）＋单遍 caller 谱 ②路由器 0x30064 臂归属双读法裁定 {FUN_6f39f3e0 245B vs FUN_6f375500 396B}（路由器域窗）③FUN_6f160390/FUN_6f161340 逐支（OsCall/OsTcp 域窗）④FUN_6f1577e0/FUN_6f158440 内层锁封装 own-body ⑤FUN_6f0576f0 业务名（E-0129 定时器域窗）⑥q(0) 语义 ⑦FUN_6f46ffc0 own-body ⑧FUN_6f274c60 ⑨FUN_6f78bfc0/回调 0x6f37a7d0/FUN_6f26ff80 三体 **⑩R578 沿留⑤承原样＝OsCall 带六宿主逐支 {FUN_6f159c60 106 条/FUN_6f159b00 110/FUN_6f159730 69/FUN_6f1595c0 49/FUN_6f159dd0 21}（OsCall 模块域窗）**。另 R578 沿留②③承原样。

## 实现范围（纯取证零码·零 crates·零新取证）

前身窗稿消费面（本窗逐项机械核验后收编，取证内容详见 e0328 增补五十四节，本记录不复述钉值）：

1. 定谳① FUN_6f379b40 组唤回 SelectControlGroup UI 写方 own-body 543 条全 SEQ（真界 1548B 六段·E8 caller 恰 1＝0x6f3768a5）。
2. 定谳② FUN_6f3752c0 总分派体真界三分首钉（主 308B/126＋岛 271B＋邻体 FUN_6f375500 396B/115＝0x30064 命令卡按钮订单派发体）＋kind 映射对拍。
3. 定谳③ FUN_6f39c5b0 深面（FUN_6f3986c0/FUN_6f399230/0xd0142 哨兵 e0310 join）。
4. 定谳④ FUN_6f0576f0＝TLS 线程键 8 桶 sink 注册表查询定谳（FUN_6f05ade0 谓词·业务名待钉维持）。
5. 定谳⑤ FUN_6f157790 其余六站四锁单元消费谱（惰建孪生×2＋计数门孪生×2＋OsTcp 站级）。
6. 定谳⑥ FUN_6f1ccf30＝e0250 既档引用即闭＋复钉。定谳⑦ FUN_6f3a8c00 TSExpl 重分配 319B/117 全钉。定谳⑧ ev40「1490B」笔误勘正重锁。
7. 可写刀⑧挂出（组唤回契约常量与谓词面·模型层先落·接线沿留）→tr-battle 可写刀行〔落码消费已由 R582 窗（BATTLE-CTRLGROUP-W2 续棒）同日承接落码·刀行归其窗·本刀保留 R581 挂出事实与前沿行〕。

### 本窗接棒消化刀（本记录核心增量）

- **死窗核态**：ListSessions 双查（「CINEGATE」/「EV7」谱）前身窗 sess_058a24a0 不在列＝无复活撞车；其留盘件 mtime 与草稿自述一致。
- **sha256 机械核验四件全等其草稿声明**：ev42 探针 9dbe7988…9b80 66032B／ev42 摘要 6285b388…5403 7853B／ev40 探针 22a375e2…0d60 187084B／ev40 摘要 d0135553…76ff 6804B。
- **探针复跑全绿**：ev42 --check 135/0（含摘要哈希对拍 PASS）＋--write 双跑 134/0 同哈希 6285b388…5403；ev40 --check 196/0。与前身草稿声明 134/135/196 完全一致。
- **陈旧基回滚防护**：前身盘面 M 四共享档皆基于 R578 期旧基构造——其稿原样提交将回滚 R580 已落库内容（e0328 消费注记节／台账 R580 节／tr-battle R580 前沿行＋可写刀⑦已落码 token／EVIDENCE CTRLGROUP token）。四 blob 全部自现 HEAD（a8248b8c8）真身重建，前身增量（e0328 增补五十四节／台账 R579→R581 节／R581 前沿行＋⑧ token／E-0328 新 token）逐字提取（机械 rep count==1 断言）改挂重放；builder 脚本与全量断言在 .local/battle-cinegate-ev8-r581/build_blobs.py（不入仓）。
- **本窗修正两笔**：①轮号 R579→R581（R580 先落库占号·前身自述曾取 R579 未落库不占·沿「先落库保号」先例改挂；件名 cinegate_ev42 谱沿快照号不改）；②R578 沿留计账补⑤——前身稿计账句「余②③未取承原样」漏计 R578 沿留⑤ OsCall 带六宿主逐支（其定谳面未覆盖 FUN_6f159c60/159b00/159730/1595c0/159dd0 五体），本窗并入新沿留⑩承原样、计账句改「余②③⑤未取承原样」。
- **R580 节两处 R579 交叉引用**（e0328 消费注记边界句「已由 R579 取证增补五十四闭合」／台账 R580 沿留②「R579 挂出」）按「归属其窗不代修」沿原样保留，由 R581 节头系注与增补五十四节头改挂注记衔接（grep R579 可溯）。
- **EVIDENCE E-0328 行编辑**：增补列顶满需瘦身——R582 窗先删「五件面清账三刀（12-19 R571-573）」「沿留五件清账（12-19 R574）」两段（格→150）；本窗二次瘦身 R575–R577 三 token 合并为「沿留五件清账三刀（12-19 R575-577）」（承载＝e0328.md 增补五十／五十一／五十二节头在档机械核·零丢失），尾加「；下游三体＋sink 谓词＋重锁（12-20 R581）」＝格 150→146≤160·段级 [25,28,29,33,27] 全≤50·恰一行差·CR 397 守恒·他窗 R582 token 存续断言内置。

## 撞号与基点

开工 fetch HEAD==origin/main==a8248b8c8（调度简报基点 1df6cc11c 后 menu R516 a8248b8c8 先落库·与本面零交集）＝台账 HEAD 末节现读 R580＝取 R581（「第581轮」pickaxe 全库零命中·`## R581` 零命中·ledger R579 节头零存在）＝e0328「增补五十四」节头零存在（唯一命中＝R580 消费注记交叉引用句）＝件名 cinegate_ev42／battle-cinegate-ev8 谱 ls-files/grep 零占用＝**班中基点前移四笔**＝{ad9db78ac menu R517（E-0341 行 token＋瘦身·与本窗 E-0328 行零交集·E-0328 行字节逐字恒等核）＋126606e87 补录（纯文档单件）＋**3c7bdb91e BATTLE-CTRLGROUP-W2 续棒 R582＝可写刀⑧消费落码＝与本窗同面叠加**（四共享档全交集·其取号让号形·R582 节载「盘面稿已占用 R581＝EV8 稿钉死其号」＝本窗 R581 号经其节预留·调度分工＝刀⑧行归 R582·前沿行归本窗·其消费依据＝本窗盘面稿增补五十四＋ev42 探针/摘要）＋9c40e296a/ef6cc39eb render R244（E-0291 行两列 token＋瘦身·与本窗 E-0328 行零交集）}＝CAS-FAIL 两次后换基重放＝落位前四 blob 终基 ef6cc39eb 现读重建＝盘面他窗在途件（sdbhost20 两 M／.local_q2sub_ledger_tail.txt）零触碰零卷入。

## 验证结果

- 探针复跑：ev42 --check **135 PASS / 0 FAIL**；ev42 --write 双跑 **134 PASS / 0 FAIL** ×2 同哈希 6285b388…5403；ev40 --check **196 PASS / 0 FAIL**。Game.dll sha256 动前实跑一致。
- builder 机械断言全过：前身增量逐 token rep count==1；R580 已落库内容存续断言（消费注记节/R580 前沿行/刀⑦已落码/CTRLGROUP token）；E-0328 恰一行差＋CR 397 守恒＋cell6 136≤160；R579 残留计数 e0328=5/ledger delta=9/tr-battle delta=1（全部为系注/历史对账合法位）。
- evidence_index_format 实跑（E-0328 行编辑触发）：**6 passed / 0 failed** EXIT 0·四基复跑全绿（a8248b8c8→126606e87→3c7bdb91e→ef6cc39eb·每轮基点前移后 blob 重建复跑；日志 .local/battle-cinegate-ev8-r581/eif_test*.log）。
- 全量未跑（多窗口令）；纯取证零 crates。

## 公共代码复用查库（AGENTS「先查再写」）

纯取证消化刀未新增产品代码；新件仅前身 ev42 探针/摘要（与 ev41 探针同形 builder 生成）＋本记录。共享档编辑走 BLOBFILE 自 HEAD blob 重建（本窗 builder）。

## 提交后复核（补录）

- 主刀提交＝3630cef404b9（window_stage commit·显式 --base ef6cc39eb·9 件 493 insertions/3 deletions·git show --stat 核清单全符＝e0328 +15／台账 +6／tr-battle 前沿 +1〔刀行零触碰〕／EVIDENCE 恰一行差／ev42 两新件 +401+12／ev40 两改件各恰一行差／任务记录 +55）。
- 落库读数回验＝8 blobfile 件 committed blob 与 builder 产物逐字节恒等（python 对拍 ALL COMMITTED BLOBS MATCH）＝push attempt 1 rc=0＝ls-remote origin/main==3630cef404b9==本地 HEAD。
- evidence_index_format 终基复跑＝cargo test --workspace --test evidence_index_format EXIT=0·6 passed 0 failed 0 ignored（日志 .local/battle-cinegate-ev8-r581/eif_test4.log）。
- 全量未跑（多窗口令）（纯取证零码刀）。
- 收尾复核＝git status --porcelain 本窗件零残留＝盘面余件全他窗在途零触碰 {menu 台账 M／e0244 M＋EVIDENCE E-0244 行他窗编辑／tr-battle 他窗前沿插行 M／router_arms.rs D＋router_arms/ ?? 他窗重组／sdbhost20 两 M／.local_q2sub_ledger_tail.txt ??}＝调度检索锚：本刀按提交哈希 3630cef404b9 或台账 R581 节「R578 沿留移交＝主面①闭合」句核落库＝本补录提交后收班。

