# 任务记录：SLOT-LOAD-EV4 CTestGameSetup 六臂链＋BN 面板 13 case 映射续取证窗（menu 台账 R407·R406 沿留①②消费·纯取证零码·零 REA job 桥冷零桥）

日期：2026-12-15　模型：GLM-5.3-Flash　窗口身份：war3rs 主目录（main）取证窗（R403/R404/R406 同窗第四棒）

## 目标

消费 menu 台账 R406 沿留①②：①CTestGameSetup 六弟臂逐臂业务名②CBattleNetCustomLoadPanel 13 case 逐 case 业务名（③FUN_6f280690 维持④照录维持）。

## 开工核

- WATCHER 续棒令；fetch＝TLS 瞬态（本地 HEAD=a5412922 含 R406；origin/main=de7e1c02 他窗 AUDIO-SPLAT-W 零交集）；menu 台账末节现读＝R406 零占用＝取号 R407（沿留恰＝本窗自移交·零撞面）。
- 基准哈希：Game.dll `e04d1716…0c3a` 动前核符。

## 定谳（e0287 增补 J 事实㊹㊺）

1. **面①**：CTestGameSetup slot3 六弟臂＝链式观察者协议——case1 FUN_6f2846e0=装载准备臂（FUN_6f284590 [this+0x128] 预载体·0x40090073 键·DAT_6fb69028=2·0x40090081 通知 edx=5·[+0x258]=1）；case2 FUN_6f284550=7d→7e 链臂（edx=3）；case3 FUN_6f285080=7e→7f 链臂（edx=4）；case4 FUN_6f284c30=7f→偏好旗臂（FUN_6f280310·偏好槽 0xd or 0x80/0x40）；case5 FUN_6f2848a0=81→清旗臂（[+0x258]=0）；case0=会话建立臂（R406）＝建立→装载准备→7d→7e→7f→偏好旗→清旗 链式生命周期（0x4009007d/7e/7f/81 四键链＋0x258 装载旗＋DAT_6fb69028 切屏选择器）。
2. **面②**：CBattleNetCustomLoadPanel slot3 13 case 全映射钉（跳表 0x6f2d0c00）——case0=建局臂(0)/case5=过滤臂→建局臂(1)/case1..4,6..8=worker 透传七件/case9=偏好键对→FUN_6f3222b0([this+0x180])/case10=HIDE→FUN_6f2aee60/case11=or [0x6fb662e8],1/case12·ja 默认返 0；worker 业务名沿留。
3. **面③④**：FUN_6f280690 维持＋R392①④＋R405 五项照录核零改。

## 未决项（沿留移交 R408 起）

①CTestGameSetup worker（FUN_6f284590 预载体 0x44c 域）②CBattleNetCustomLoadPanel 13 worker 逐体业务名③DAT_6fb662e8/DAT_6fb69028 写站全谱（切屏选择器域）④FUN_6f280690 维持＋照录维持。

## 实现范围

纯取证零行为码：探针一件入仓（probe_slotload_ev4.py）＋摘要一件（slotload-ev4.txt）＋三共享档增量（e0287 增补 J／menu 台账 R407 节／tr-glue 前沿行 R407）＋本任务记录。工作件留盘 .local/slotload-ev/ 不入仓。

## 验证结果

- 探针 `probe_slotload_ev4.py`：首跑 17/26（自检红 9＝call rel 位/臂带 push eax 前缀两形，修正后）**26/26 PASS**；`--write` 后 `--check` 双跑同哈希 `b746097dcad28dd5fc204fa4725df4e5a18b3ad78293b98c50cd5777e24accab`。
- 基准哈希动前核符；纯取证零 crates（cargo 门不适用）；全量未跑〔多窗口令〕。
