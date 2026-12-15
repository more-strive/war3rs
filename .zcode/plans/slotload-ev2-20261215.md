# 任务记录：SLOT-LOAD-EV2 槽域沿留六项续取证窗（menu 台账 R404·R403 沿留①②③④⑤消费·纯取证零码·零 REA job 桥冷零桥）

日期：2026-12-15　模型：GLM-5.3-Flash　窗口身份：war3rs 主目录（main）取证窗（R403 同窗续棒）

## 目标

消费 menu 台账 R403 节沿留移交①②③④⑤（⑥R392①④照录核）：①CGameWar3+0x44 容量门 0xc 重建站②FUN_6f282510 word 站 [ebp−0xc4] 值源③FUN_6f283320 22 站逐容器游戏类型名④FUN_6f1c7fe0 业务名⑤e0109 GS ctor 偏移基勘正笔回写。

## 开工核

- WATCHER 续棒令；git fetch 后 HEAD=ce83e3e2（R403 fcd96bf9 已在 origin；班中他窗 75072712 Codex game_client fix 按消息形态判读零交集）；menu 台账末节现读＝R403 无续落＝取号 R404。
- 基准哈希：Game.dll `e04d1716…0c3a`／War3.exe `487622df…5e0f2` 双符。

## 证据 ID 与查库

- 查库命中：e0338 S2/S3.7（LS/VR/Skirmish 续臂三体＋MM case0x14＋FUN_6f2cc4b0 透传）、e0123 摘要四屏 case 表（Campaign case0xe=FUN_6f2cb1e0／CustomCampaign case3=FUN_6f2cb500／LMCreate Play=FUN_6f2cd000）、e0126⑦（孪生对）、e0273 D1（LMLoad case0=FUN_6f2cd2e0）、e0333（FUN_6f2cd6f0=BN 编排）、e0192 摘要（CEscMenuSaveGamePanel case7=FUN_6f39f510）、e0254/e0211（FUN_6f1c7fe0 直名＋FUN_6f1ef710 caller）、e0102 摘要（census）。空洞零桥＝面①普查＋面②值源站＋FUN_6f1c71c0/FUN_6f283e00/FUN_6f2cc9f0 定名与宿主。

## 定谳（e0287 增补 H 事实㊲–㊵；e0109 勘正笔）

1. **面①销案**：CGameWar3+0x44 四通道写站普查（imm disp8/disp32＋绝对＋寄存器形）＝全域恰 ctor 站 0x6f1bac42 写 0xc、重置站写 0、**无重建站**；寄存器形带内 8 容器全异类（FUN_6f1baf00=**CGameWar3EventHandler ctor** 新类名·+0x44=word 域）；时点语义＝含数据 REBUILD 臂（FUN_6f281770·非 reset-caller）行于 ctor 残留 0xc 门、重置携带链（FUN_6f281330 等）REBUILD=0 门空收集＝开局前态自洽。CGameWar3 vftable slot32=FUN_6f1c7530 纯虚。
2. **面②收口**：word GS+0x28 ← FUN_6f282510 栈参逐槽数组项（站 0x6f28265e 装载/[ebp−0xc4] 缓存/FUN_6f30db40() S6 匹配支/0x6f2827d1 镜像写）；数组供给方=FUN_6f280690（E-0266 未决② 维持）。
3. **面③清账**：14 容器业务名全对号（12 在库 join＋FUN_6f1c71c0=CGameWar3 slot32 事件臂本窗定名＋FUN_6f283e00=NetGlue 臂·FUN_6f2cc9f0 双分发宿主呼叫臂沿留）。
4. **面④清账**：FUN_6f1c7fe0=会话生命周期宿主/世界启动编排本体（字节级 join=FUN_6f1ef710 唯一 caller 0x6f1c8328）。
5. **面⑤**：e0109 勘正笔落档（GS ctor 字段面偏移基漂移；byte 复核 [0xc]=6/[0x30,34,38]=1/+0x44..0xA3=24×0xc/[0xa4]=1；值面全对号、原文不动）。
6. **面⑥**：R392①④照录核零改维持。

## 未决项（沿留移交 R405 起）

①FUN_6f284120 业务名（FUN_6f283e00 宿主·零 E8 虚槽面）②FUN_6f2cc9f0/FUN_6f2d0aa0/FUN_6f2dd550 业务名③FUN_6f280690 栈参逐槽数组逐项语义（E-0266 未决② 维持）④R392①④照录维持。

## 实现范围

纯取证零行为码：探针一件入仓（probe_slotload_ev2.py）＋摘要一件（slotload-ev2.txt）＋四共享档增量（e0287 增补 H／e0109 勘正笔／menu 台账 R404 节／tr-glue 前沿行 R404）＋本任务记录。工作件留盘 .local/slotload-ev/ 不入仓。

## 验证结果

- 探针 `probe_slotload_ev2.py`：首跑 26/27（自检红 1＝[0xa4] disp32 形误钉 disp8，修正后）**27/27 PASS**；`--write` 后 `--check` 双跑同哈希 `e9f94c84b113176ab1f771e93f232c2f07639c90146644d3c4527f7731632867`。
- 基准哈希动前双符；纯取证零 crates（cargo 门不适用）；全量未跑〔多窗口令〕。
