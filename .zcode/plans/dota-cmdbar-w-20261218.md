# DOTA-CMDBAR-W 任务记录（battle 线写码窗；2026-12-18）

## 目标

调度任务书＝tr-battle 可写刀行第①件「命令卡产品接线＋装配骨架」（消费 E-0333 增补 CMD-BAR-EV2–7；
落码域 game_hud）。开工第一步对账后发现任务面已被 R467 消费（见下节）＝按「范围已被并行窗消费」
先例转对账核转；随后按任务书收尾条款（「本刀落库后看可写刀行…无他窗在做且额度足可自任接续
一刀」）自任接续一刀＝可写刀新件④「命令卡帧侧消费发射链」（E-0333 增补 CMD-BAR-EV8/9）。

## 开工对账（任务面①＝已被 R467 消费＝零行为）

- 开工 fetch 后 HEAD=origin/main=15b9d59d；battle 台账末节现读 R515（DOTA-CINEGATE-EV30）。
- 任务面①逐项核：
  - 台账 **R467**（270f3da8，2026-12-17 22:12，DOTA-CMDBAR-W）＝同题同面消费落码＝新件
    `crates/war3/src/game_hud/cmdbar_assembly.rs`（EV3 ctor 12 格 journal／EV5 相位骨架＋P4 agent
    纪律／EV6 sink 有序表／EV7 脏计数三原语＋轮询消费）＋纯核消费接线（重算臂每键消费
    `cmdbar_bind`/`cmdbar_icon`＝R348「纯核零消费方」翻面）＋新套件 `battle_hud_cmdbar_assembly_r467`
    5/5；R467 节原文＝「tr-battle 可写刀第一件就此闭合」。
  - `git grep CMD-BAR-EV crates/`＝cmdbar_assembly.rs／selection.rs／r467 套件三件＝已消费面；
    详情档 e0333 消费注记二十（R467）在档。
  - 续棒件②HUD 显隐四态发射门＝**R468**（f22b354e，DOTA-CINEGATE-W）已落码；③小地图点击
    NormBox/m72c 真供给＝**R469**（ccc5970b，DOTA-NORMBOX-W）已落码＝tr-battle 前沿行第 52–54 行
    三条「已落码」在档。
- 会话面核：ListSessions「CMDBAR」仅命中本窗（sess_e8c8f1a2）＝无他窗在本面。
- 结论＝任务书范围零可做＝零行为对账（不重做、不重证、不占台账轮号）。

## 根因＝tr-battle「可写刀」标签行陈旧

- 该行由 79fb6e1c（BATTLE-WRITABLE-KNIFE）重建，三件均标「未消费」；pickaxe 核＝此后仅此一笔
  改过该行（R467/R468/R469 三窗落码时只加了前沿「已落码」行、未回写标签行）。
- 调度摘要只读 HEAD 的「可写刀」标签行（每件带「未消费」）＝调度见三件仍未消费→重复派工
  （本窗即第一次重复派工，由对账拦下）。
- 勘正＝本窗首笔改写该行：①②③标已落码（R467/R468/R469）＋登记新件④并标注认领在办。

## 接续刀裁定依据（新件④＝证据已闭、未落码）

- R467 沿留①「四帧侧消费体体级」→ **R470**（CMDBAR-CONSUMER-EV＝e0333 增补 CMD-BAR-EV8：
  FUN_6f4a12b0 309B/115 条·FUN_6f528cb0 276B/104 条·包装体 FUN_6f4a15f0 98B/37 条；6f570190/
  6f4af640 两体 e0264 增补十四/十六既档）→ **R513**（CMDBAR-APPLIER-EV＝增补 CMD-BAR-EV9：
  FUN_6f41bd50 76B/29 条第三转发壳＋FUN_6f545390 38B/15 条槽选择器）＝「EV7 沿留①下游链面全闭」。
- `git grep` crates 对五体地址与 EV8/EV9＝仅 cmdbar_assembly.rs 头注一句提及＝零落码。
- 发射核 FUN_6f3dc4d0（e0264 增补十五②既档 449B）crates 零命中＝本刀留显式输入（不越域）。
- 用户令 2026-12-17「对局界面写码优先于纵深取证——证据已闭合的界面件先转写码」。

## 证据 ID

- E-0333 增补 CMD-BAR-EV2–7（R423–R428）＝任务面①契约基（R467 已消费）。
- E-0333 增补 CMD-BAR-EV8（R470）/ CMD-BAR-EV9（R513）＝接续刀契约基。
- 摘要锚：`evidence/summaries/e0333-cmdbar-consumers-r470.txt`
  sha256 3e5322ce55cb41d3f4a073a4c2dfaceab06809f5ff79957e0416138ba086b448；
  `evidence/summaries/cmdbar-applier-r474.txt`
  sha256 f5d3a9401a2020d16cbc5c3acb75c186b38d8e88cabd1e2b66f93288898e6964。
- 基准哈希：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
  （本窗纯消费零取证，不读二进制；哈希值沿两摘要所记）。

## 资源/REA 依赖

零 REA job（桥状态不影响＝纯消费已登记证据）；零 War3.exe 启动/attach/运行期探针；零视觉判读；
零 unicorn/执行台。

## 实现范围

（接续刀落码后补记于下节。）

## 未决项

（接续刀收尾时补记。）

## 验证结果

（只写实际输出；接续刀收尾时补记。全量未跑〔多窗口令〕。）
