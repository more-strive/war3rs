# FXENV-EV6：帧宿主派发容器／泵带归属／U-13 权威表——R147 三件待桥 job 清账（对局线取证窗）

- 日期：2026-12-07
- 轨道：对局线（TR-BATTLE）E-0313 续班第六取证窗
- 台账号位：开工 HEAD=dda6e66c 末节=R149（HUD-EV5 已先落保号），本窗初认 R150；班中 R150（JGAP-Q8B-W 0ad73cbe）/R151（UANIM-W5 ab47abdc）/R152（JGAP-Q6-W ab5c6a2e→92a6e3e5 修复复提交）三窗相继先落保号，本窗两轮让号实取 **R153**（追加前重读 HEAD=92a6e3e5 末节=152 核定）

## 目标

消费 docs/evidence/e0313.md 增补（FXENV-EV5，R147，提交 c2388135）文末登记的三件待桥空洞：

1. **U-FH-2 帧宿主派发容器**：FUN_6f368480 的 procedure_references/xrefs＋反编译；`call [reg+0x2c]` 全 .text 26 站清单逐站容器定性收敛（EV5 三通道负结论后的桥级终裁）。
2. **时钟泵带归属**：FUN_6f05d5d0 唯一 E8 调用站 0x6f05e0de 的容器定谳——事实E「世界时钟泵不在引擎环带体内」勘误候选裁决。
3. **U-13 kind 0/1 权威 edx 表＋装载完成链体级**：FUN_6f18ea90 直调 22 站／FUN_6f18ec20 包装 33 站逐站容器反编译，edx 权威表收敛＋装载完成链体级判读。

## 证据 ID 与依赖

- 查库命中即引（零重复取证）：E-0313 全档＋evidence/summaries/e0313e-fxenv-ev5-static.txt（a5f109af…）＋在库容器体 16 件（lightdom/lightdom2/lightdom3/job-lrgw/e94a-event/huddyn-f-round4/e0251_b/e92e/e0223b/e0297b/e0177b/e0209-a/e124a/e0213c/deathsource/e0297p/e0274c/e0300p/scene-chain/e2219e/e215c/e146b/e0220d/e0295ak/p0-vtable7/e0234h/e129a/e0234a 族）＋EV4 raw 五件＋E-0219 raw e2219h。
- REA 依赖：共享桥（开工判活＝冷；用户裁决本窗预热；--warm 后驱动 pid=18936 桥热队列 0）。6 job：job-e0313f-ev6-{resolve,b1,b2,b3,b4,c2}.json，raw 六件 out-2026120713{1359,2711,3751,3758,3802,3942}-e0313f-ev6-*.json。
- 目标二进制：Game.dll sha256 e04d1716…（开工核过）；War3.exe sha256 487622df…。

## 红线遵行

零 crates/ 触碰；零 War3.exe 启动/attach；零运行期探针；阻塞型可执行程序未运行（仅 python 探针、rea-job.mjs 调用）；不写行为代码。

## 本窗文件面

docs/evidence/e0313.md＋evidence/parsers|summaries|jobs|raw 的 e0313f 系件＋三共享文档（BLOBFILE 自 HEAD=92a6e3e5 字节构造）＋本任务记录。他窗在途件零触碰。

## 实现范围（已收口）

- [x] 开工：fetch、HEAD=dda6e66c 核对、二进制哈希核对、桥判活（冷→用户裁决预热→热）
- [x] 零桥 capstone：26 站重扫（恰 26 对拍 EV5）＋0x6f05e0de 边界＋55 站启发式容器＋探针 40/40
- [x] 桥 job×6：resolve（xrefs/references 唯一=vt 槽；26 站容器；0x6f05e0de→FUN_6f05df90；callers）＋b1（55 站 resolve＋8 decomp）＋b2/b3/b4（33 容器 decomp 全 ok）＋c2（boot 两容器＋FUN_6f057210 callers）
- [x] 三件定谳：①派发容器=FUN_6f099210（UI 基类走查体 157 vt；0x6f099446 自派发槽 11→12→13＋子链槽 9 递归；槽 11/12 CGameUI 独占）②泵带=EvtSched 共享带（FUN_6f05df90 EvtSched.cpp 体；thunk FUN_6f057210 三域五 caller 共驱；事实E 维持＋AUEvtContext 读法勘正）③U-13 权威表（ec20=merge-write 核；55 站 edx 表＋EV5 四处启发式勘误；装载完成链=FUN_6f0956b0 施加体标旗↔e700 刷新门读写闭环）
- [x] e0313.md 增补（FXENV-EV6）节（纯 LF 直列 +39 行）＋探针扩展 §6/§7（184/184 双跑同哈希 b12cb157…）
- [x] EVIDENCE E-0313 行 token＋TRACKS R153 段＋台账 R153 节（BLOBFILE 三件 .local/blob_*_ev6.md）
- [x] evidence_index_format＋commit＋push（收尾执行）

## 未决项（沿留，登记于 e0313.md EV6 §D）

1. 帧宿主上游：根 CGameUI 实例槽 9 派发站（`call [reg+0x24]` 普查）。
2. 宿主表基址按接收者分立归属（0x6fbe559c 单例 vs 控件 this vs 精灵）。
3. FUN_6f05df90 寄存器实参装载站；0x6f0571e0 数据引用面。
4. 槽 flags≠0 部分写站（6 站寄存器承载未逐）。
5. 26 站余 18 站容器业务命名（raw 在档）。

## 验证结果

- 探针 probe_e0313f_fxenv_ev6_static.py：**184/184 全过**，双跑同哈希 b12cb15763c6188867263958b3122259b5448488d8479b046293f71d634a0036（摘要 evidence/summaries/e0313f-fxenv-ev6-static.txt，8,600 B）。
- 桥 job：6/6 完成，33 件 batch_decompile 全 status=ok 零 isError；resolve 55+26 站全 found。
- evidence_index_format：隔离树 5/5 EXIT=0（收尾执行，见下）。
- 纯取证窗：零新套件、零行为码；全量未跑（多窗口令 2026-12-05）。
