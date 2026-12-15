# 任务记录：SLOT-LOAD-EV3 会话臂宿主类定谳续取证窗（menu 台账 R406·R404 沿留①②③消费·纯取证零码·零 REA job 桥冷零桥）

日期：2026-12-15　模型：GLM-5.3-Flash　窗口身份：war3rs 主目录（main）取证窗（R403/R404 同窗第三棒）

## 目标

消费 menu 台账 R404 沿留①②③（R405 LIST-PUMP2-EV 让号接转·R405 新五项照录维持不越域）：①FUN_6f284120 业务名②FUN_6f2cc9f0/6f2d0aa0/2dd550 业务名③FUN_6f280690 栈参逐槽数组逐项语义（E-0266 未决②）＋R392①④照录核。

## 开工核

- WATCHER 续棒令；git fetch＝TLS 瞬态失败（本地 HEAD=38f754ea 含 R404）；台账末节现读＝**R405 已被 LIST-PUMP2-EV（d67b1ba7）先落**＝撞号让号配方命中·本窗改取 R406（R405 消费面为 R401 沿留＝零面冲突·其 R406 沿留清单含本窗四项照录）。
- 基准哈希：Game.dll `e04d1716…0c3a` 动前核符。

## 定谳（e0287 增补 I 事实㊶–㊸）

1. **面①**：FUN_6f284120＝CTestGameSetup 成员指针 adjustor thunk（this+0x128→FUN_6f283e00·FUN_6f283e00 唯一 E8 caller）；宿主类链＝vftable 0x6f9756d8（TD `.?AVCTestGameSetup@@`）／ctor=FUN_6f27f020（CRT 静态初始化·唯一 E8 caller 0x6f008615）／dtor=FUN_6f27f530／FUN_6f2844c0=slot3 六路事件分发器（跳表 0x6f284514·case0→adjustor·其余五弟臂沿留）；FUN_6f2821f0=[0x6fbe5358]=CSaveGame 存档会话核 getter（e0109 join）。
2. **面②**：FUN_6f2d0aa0=CBattleNetCustomLoadPanel slot3 事件分发器（vftable 0x6f9805d8·TD `.?AVCBattleNetCustomLoadPanel@@`·前邻帧名 'LoadGameButton'；[event+8] 13 路跳表）；FUN_6f2dd550=过滤臂（[event+0x10]==2 短路）；FUN_6f2cc9f0=建局臂（键 BNET_TOURNAMENT_WARNING/NETERROR_NOGAMENAMESPECIFIED＝建局名缺失报错）。
3. **面③销案＋勘正**：FUN_6f282510 逐槽数组＝[ebp−0x54] 自有局部（FUN_6f2837b0 S6 门→FUN_6f282d40 活跃玩家索引收集＝R403 同体）＝FUN_6f280690 栈参逐项语义伪命题销案（E-0266 未决② 收窄）；**word 站 0x6f2827d1 基址勘正**＝FUN_6f282510 头 ebx=CGameWar3→写 CGameWar3+0x28 word＝本机玩家号镜像＝R403 增补 G 事实㊝「写 GS+0x28」归读勘正（GS+0x28 写站族维持 REBUILD 三站+FUN_6f281ec0 两站）。
4. **面④**：R392①④照录核零改维持。

## 未决项（沿留移交 R407 起）

①CTestGameSetup 六弟臂（0x6f2846e0/0x6f284550/0x6f285080/0x6f284c30/0x6f2848a0）逐臂业务名②CBattleNetCustomLoadPanel 13 case 逐 case 业务名③FUN_6f280690 11603B 其余面（E-0266 未决② 收窄维持）④R392①④＋R405 沿留五项照录维持。

## 实现范围

纯取证零行为码：探针一件入仓（probe_slotload_ev3.py）＋摘要一件（slotload-ev3.txt）＋三共享档增量（e0287 增补 I／menu 台账 R406 节／tr-glue 前沿行 R406）＋本任务记录。工作件留盘 .local/slotload-ev/ 不入仓。

## 验证结果

- 探针 `probe_slotload_ev3.py`：首跑 24/26（自检红 2＝跳表臂距 9B/rel32 位错＋FUN_6f2cc9f0 双 caller 漏记，修正后）**26/26 PASS**；`--write` 后 `--check` 双跑同哈希 `accd00e1330cac2cf3c6efd86f717bf86d62ea3d5bdfc76919e52c8b74312c32`。
- 基准哈希动前核符；纯取证零 crates（cargo 门不适用）；全量未跑〔多窗口令〕。
