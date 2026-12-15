# SLOT-DISPATCH-EV 自任接续刀（SetPosition 72 站）任务记录（menu 台账 R413，2026-12-15）

窗别：war3rs 仓库 main 分支 menu 线（TR-GLUE 屏族）取证窗，ZCode 派工体系窗。纯取证零码。
本刀＝R410 刀（d4d96d55）落库后的自任接续刀，消费 **R408 沿留③**（R410 沿留移交清单第三项）；开工 ListSessions＋git log 核避让无人认领。

## 目标

0x6f0ab3b0 的 72 个 E8 调用站逐站语境：原语正名、宿主表、notify 分布、域归类。

## 对账（现读为准）

- 本班开工 HEAD `a0d6616d`→R410 刀落库 d4d96d55→班中台账连跳 R409（PREFS-SEMNAME-W 6c842224）／R411（PREFS-LOCKBIT-EV）／R412（GameChatroom 排版修复 8f95344d）＝**落库基点 `8f95344d`**·本刀顺延取 **R413**。
- 同窗工作树未跟踪件 `probe_slot3_arms_ev_bodies.py`＝battle 域 SLOT3-ARMS-EV 在途件（CTargetMode slot3 十臂），与本刀 menu 域零撞面，零触碰零卷入。
- REA 桥冷＝零桥 capstone；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 证据 ID

- **本刀登记**：E-0169 增补八（`docs/evidence/e0169.md`）。
- **引用（不重证）**：E-0325/E-0325f/E-0325h（SetPosition 命名与滚动交互小体族）；E-0315（apply[11] SLIDER）；E-0272/E-0289（偏好→控件初值装载主体）；E-0192（Options per-tab apply 与 CEscMenuOptionsPanel）；E-0122（slot94 全清）；E-0322（选中行对齐/末项置底）；E-0209（CQuestDialog s55）；e0169 本档（slot71 门 join）；E-0127（三滚动项）。

## 资源与 REA 依赖

- `testdata\WarcraftIIIFrozenThrone\Game.dll` sha256 `e04d1716…0c3a`（探针内置门）；War3.exe 哈希核符零启动。

## 实现范围（定谳要点）

- **原语正名**：0x6f0ab3b0＝SetPosition(sb, value, notify)——钳位 [下限+0x1ec, 上限+0x1f0]→写位 +0x1f4→vt+0x108→notify≠0 时 0x6f0ab060→ret 8；106B＋CC 6B；零 .rdata；72 E8 站唯一调用面。**R408 措辞「[this+0x1f0] f32 比较原语」＝勘正候选（登记不翻原文）**，库 E-0325f/E-0325h 早有 SetPosition 命名。
- **48 宿主表**：band 同算法标尺 47 标签−7 处段中假锚（prologue 通道并回真入口：0x6f28e290/0x6f28e690/0x6f295030/0x6f38e650/0x6f38e940/0x6f39db40/0x6f396c90）＋0x6f0b63f0 按 ret 边界（0x6f0b63ef=0xC3）自 0x6f0b63b0 拆分＝无 CC 紧邻 leaf 对「位−行框数／位+行框数」。
- **notify 分布 {0:38, 1:32, edx:1, ebx:1}**；edx/ebx 两站＝slot71 门 SHOW/HIDE 支动态通知。
- **域归类**：CScrollBar 自体族（slot3 ±step／自动重复／两 leaf ±step·全 notify=1）；CTextArea/Chat 六 leaf 小体（notify=1）；0x6f0b6180 滚到底支 3 站（notify=0）；slot55（+0xdc）绑定宿主 14 个＝统一尾段 `[sb+0x1f0]=1.0f→vt+0x108→SetPosition(sb,1.0f,0)`（13 站 1.0f）＋CQuestDialog 例外 3 站 3.0/4.0/3.0；slot71 门双宿主（CBattleNetNewsBox 单表／CListBoxWar3 族 15 表）；slot19 滚轮臂 0x6f297b00＝16 表 +0x4c（R408 四表口径全谱翻正登记）双站 ±step notify=1；slot94 全清复位 1.0f notify=0；列表辅助三体 notify=0；Options/Esc 八宿主；id16/id23 构造装载体复位 0 notify=1；未名五宿主照录不猜名。

## 未决项

本刀无新增未决。沿留移交（R414 起）＝R408 沿留④ 0x6f56b6f0／0x6f573b10 业务名／⑤ World 带宿主（对局线域按需）照录维持＋SLOT-LOAD-EV4 R407 沿留原样。

## 验证结果（实际输出）

```
python -I evidence/parsers/probe_slot_dispatch_ev_setpos72.py --write
[write] evidence\summaries\slot-dispatch-ev-setpos72.txt (11097 bytes)
sha256 07cfd53ecfcce26bace49c9b02f0a9f3493f7b6e73ff2dfd03626f3486b5779e
python -I evidence/parsers/probe_slot_dispatch_ev_setpos72.py --check
[check] IDENTICAL
（--write/--check 双跑同哈希）
```

- 自检：**总计 12 检查，FAIL=0**（exit 0）；摘要 11,097 B、CR 0、纯 LF。
- 首跑 9/12，三红全为自身通道缺陷：①`c[va2off(s)]` 把文件偏移当 .text 切片索引（R408 记忆坑「slice 索引误读」二度踩）→改 `data[va2off(s)]`；②-320 固定窗在 leaf 函数前遇跳表数据解码断流→改 -320/-160/-96 回退链（-96 全 72 站可覆盖）。
- 全量未跑〔多窗口令〕；纯取证零 crates，cargo 门不适用。

## 账目

- `docs/evidence/e0169.md` 增补八（BLOBFILE 自 HEAD blob 纯 LF 尾追加，显式 `--base`）
- `.zcode/plans/menu-parity-ledger.md` R413 节（BLOBFILE 同口径）
- `docs/tracks/tr-glue.md` 前沿行（BLOBFILE，插在首条「已取证」之前）
- `evidence/parsers/probe_slot_dispatch_ev_setpos72.py`、`evidence/summaries/slot-dispatch-ev-setpos72.txt`（新件）
- 本任务记录
- EVIDENCE.md／TRACKS.md 索引 token 归收班窗，零触碰；他窗在途件零触碰零代修零卷入；工作件留 `.local/slot-dispatch-ev/` 不入仓。
