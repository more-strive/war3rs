# CMDBAR-GATE3-EV 任务记录（2026-12-18·battle 台账 R524·纯取证零码）

## 目标
R523 节沿留移交①②两体 own-body 取证：①FUN_6f68edf0 own-body（建档/查取体·R523 定谳①新 callee 沿留·查库零 own-body 在档）；②FUN_6f3df6e0 own-body 全转录（169B/64 条·尾段发射站 0x6f3df75d 后未逐·R523 定谳④第三簇能力发射编排体）。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 REA job（零桥 capstone PE 直读）。

## 开工对账
- fetch 后 HEAD=origin/main=8809fff7（与调度基点一致·零未推提交）；台账末节现读 R523＝取 R524 零撞号。
- 任务面未被并行窗消费（本批并行窗：MENU-BTNKEY-EV/AUDIO-OPENCHAIN-EV/RENDER-TXTNORM-EV/STORM-HOSTSWEEP-EV＝各自台账与证据档零触碰；用户窗与 Codex render perf 三笔零卷入）。

## 证据 ID 与查库（查库先行）
- **FUN_6f68edf0**：两形＋族搜 8 档命中——e0257 R32 三步链摘要「`FUN_6f68edf0=FUN_6f17a710(哈希)→FUN_6f696560(查/建)==0→FUN_6f689d70()`」（「引擎域写不展开」记法）＋e0310 业务义「CAbilityDefData* 惰性缓存（空时调 0x6f68edf0([+0x34],0) 查表）」＋e0169/e0309 三列取值体惰建站＋e0333 EV12 R523 站 join。**own-body 零在档**＝真空洞投零桥探针。
- **FUN_6f3df6e0**：仅 R523 首录壳（e0333 EV12＋evidence/summaries/cmdbar-gate2-r523.txt）＝尾段真空洞。
- 既档 join 面：FUN_6f17a710（22 处既档）／FUN_6f04f160（R520 沿留② DB 解析记名）／FUN_6f68fe20（e0309 软浮点转整）／FUN_6f3fac30（e0257 88b0 两表）／FUN_6f4a12b0 extent 下界（R470 站 0x6f4a12bc join）。

## 资源/REA 依赖
- testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a＝探针 S0 断言核符）。
- 零桥 capstone（python -I 本机 capstone）·零 REA job（桥冷·零桥通道优先）。

## 实现范围（定谳三件）
1. **FUN_6f68edf0 own-body 全转录**＝〔0x6f68edf0,0x6f68ee20) 48B/21 条 bare ret＝键槽→FUN_6f17a710 哈希→FUN_6f696560(ecx=0x6fbecd28·.data 静态零值惰建容器槽) 查/建→零→FUN_6f689d70 建档→bare ret eax；e0257 R32 三步链摘要 own-body 逐站坐实＋e0310 业务义互证＋e0257 双参记法精化（edx=0 死参残留·双例）＝caller 恰 63 站全表（既档宿主 join 7 站·余 56 站域窗沿留）。
2. **FUN_6f3df6e0 own-body 尾段全转录**＝全 64 条复验逐站＋尾段十九站新钉（0x6f3df73e..0x6f3df780）＝vt+0x458 发射站（站 0x6f3df762·thiscall 4 参＝构基址/&构[1]/1/&arg1·id 写出通道）→读回 arg1（发射写回通道兑现）→0xdd 拒→vt+0x42c 换 id 槽（站 0x6f3df777）→返 edi＝返回语义闭环；caller 恰 2 站＝宿主非 FUN_6f4a12b0 负证（R520「∈…域」域窗措辞精确化）。
3. **副产品**＝0x6f68ee20 紧邻体首录壳〔0x6f68ee20,0x6f68ee68) 72B/31 条查表布尔查询体（own-body 全转录沿留）＋FUN_6f3fac30 extent 勘定〔0x6f3fac30,0x6f3fac5b) 43B/18 条＋惰建形字节恒等对拍。

## 未决项（沿留 R525 起）
①FUN_6f696560/FUN_6f689d70 own-body（零 own-body·e0257 R32 摘要义）②0x6f68ee20 紧邻体 own-body 全转录 ③FUN_6f68edf0 caller 谱域分布（56 站宿主逐一体级）④FUN_6f3df6e0 caller 前置邻体 own-body（0x6f4a0f4f/0x6f4a117f 宿主·R520 沿留⑥同域）⑤vt+0x458/0x42c 槽语义（归能力域窗）⑥R523 沿留③–⑨原样。

## 验证结果（实际输出）
- 探针 `evidence/parsers/probe_e0333_gate3_r524.py` **107/107 PASS**＝`--write` 双跑＋`--check` 复跑同哈希 sha256 `535257169c49a1ef2e964e5ea9851217c72a352e2af8053c66214e42b6ace639`。
- 自检红两轮 5 笔全自身钉值缺陷（pin 期望串长度配比两笔〔8B 写 15 hex／5B 写 18 hex〕·条数 17→18 漏尾 bare ret·尾垫 cc×8→cc×5 尾桩不定·caller 全表漏抄 0x6f3f76c9 一站＝恒等断言当场抓）＝机器读数为准修正钉值零改动。
- 同域回归 probe_e0333_cmdbar_gate_r520／probe_cmdbar_pkt_ev_r518／probe_e0333_cmdbar_consumers_r470／probe_e0333_gate2_r523 四支 `--check` 全 SAME。
- 本刀纯取证零 crates＝cargo 门不适用；**全量未跑（多窗口令）**。

## 登记面（落库清单）
- docs/evidence/e0333.md（增补 CMD-BAR-EV13 节·BLOBFILE 自 HEAD blob 纯 LF 增量）
- .zcode/plans/battle-parity-ledger.md（R524 节·同上）
- docs/tracks/tr-battle.md（前沿行 R524 置顶·R523 降前序＋可写刀行追加⑤第三簇能力发射编排〔已取证 R524·cmdbar_emit_chain.rs 同构扩展〕）
- evidence/parsers/probe_e0333_gate3_r524.py（新件）＋evidence/summaries/cmdbar-gate3-r524.txt（新件·双跑同哈希）
- 本记录新件。EVIDENCE.md/TRACKS.md 索引 token 零触碰＝crates/ 零触碰＝他窗在途件零触碰零代修零卷入＝工作件留 .local/cmdbar-gate3-ev/ 不入仓。
