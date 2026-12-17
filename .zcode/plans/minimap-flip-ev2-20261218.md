# MINIMAP-FLIP-EV2 任务记录（2026-12-18·battle 台账 R482·纯取证零码·接棒落库刀）

## 目标

前身窗 sess_b958fc07（MINIMAP-FLIP-EV·任务书判死）完成稿接棒落库：R469 沿留②「CMinimap 祖先链翻转位（+0xc bit3）状态与走查翻译域」证据面闭合入仓。本窗角色＝死窗留盘件消化＋改号落库执行者，不重复取证；零桥 capstone＋PE 直读；零 REA job（桥冷）零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台；不写行为代码。

## 开工对账（关键实录）

- 前身窗 sess_b958fc07（MINIMAP-FLIP-EV）ListSessions＝unknown → ReadSession(summary)＝**needs_attention·runtime_command_138 卡待批执行·非卸出**（记忆 night-session-unload 追加⑦形态）。其成果三件留盘完整：任务记录（5928B）、探针 probe_minimap_flip_ev.py（20790B·83 PASS / 0 FAIL 完成品）、摘要 minimap-flip-ev.txt（2076B 同哈希）＝本窗消化。
- 处置照追加⑦配方：照常推进（调度令已指定接棒）、不 InterruptSession、不代批；本刀落库后 SendToSession 核转通知；收班简报列「该待批卡需用户处置」。
- 取号：任务书快照末节 R480 → fetch 班中 DOTA-CINEGATE-EV9（cdbf2c8c）落库 R480 → DOTA-CINEGATE-EV10（9bf111fa）落库 R481 → **接棒落库取号 R482 零撞号**（前身窗快照三度让号取 R480 后被续落库占用＝接棒窗第四度让号）。
- 盘面陈旧基形态：battle-parity-ledger.md（-208 行）与 tr-battle.md（-24 行）盘面相对 HEAD 纯删除态＝CMDBAR-APPLIER 等姊妹窗在途陈旧盘面＝零触碰零代修；共享档增量一律自 HEAD blob（9bf111fa）真身构造。
- 未跟踪件 `main`（0 字节·盘面归属不明）＝零触碰（避雷清单③）。
- 前身窗 .local/minimap-flip-ev/ 下 ledger_base.md / trbattle_base.md（其落位前一刻基 blob）＝陈旧基点盲区（R481 已落库使其作废）＝不采用，本窗自现 HEAD blob 重构造。

## 证据 ID 与资源依赖（全部引用前身窗成果·零重证）

- 主档：docs/evidence/e0333.md 增补 MINIMAP-FLIP-EV 节（前身窗已写盘面·本窗改号 R480→R482）；既档 join＝EV56②（R381 出生面/写方双形普查/裁定）/EV57①④（248 表 06 条目 SCROLL＋寄存器形普查）/EV64/EV65（FUN_6f0a3c90 归属·本刀勘正候选翻转）/e0313 §D（走查体 410B 站级）/e0313:975·1051·1052（slot48/slot46/slot47 既档）/e0313:602（FUN_6f094dd0 习语助手既档）/e0333 A3（翻译公式）。
- 基准哈希：Game.dll sha256 e04d1716…0c3a 探针 S0 门实跑一致（接棒窗 --check 复跑核实）。

## 实现范围（本窗实际动作）

1. 复验前身窗探针：`python -I evidence/parsers/probe_minimap_flip_ev.py --check`＝**83 PASS / 0 FAIL**（EXIT=0），输出与摘要逐条一致＝留盘成果机械可复验。
2. e0333.md 增补节改号 R480→R482＋取号叙事四度让号＋接棒注记（前身 sess_666a859b NORMBOX 待批卡＋本窗前身 sess_b958fc07 FLIP 待批卡双列）＋沿留 R481 起→R483 起；保持纯 LF（改写后 CR=0·相对 HEAD 纯尾追加）。
3. battle 台账 R482 节（BLOBFILE·自 HEAD blob 9bf111fa 真身纯 LF 构造·6106 行）＋tr-battle.md 前沿行 R482 置顶/R481 降前序（动态锚 1:1 前插·617368B 纯 LF）。
4. 本任务记录新件。

## 前身窗成果摘要（落库内容·定谳五节）

1. **归属张力解**：FUN_6f0a3c20（CScrollFrame ctor）[0x6f0a3c20,0x6f0a3c99) 25 条＝尾双 or 站 0x6f0a3c8c（[esi+0x10],8）＋0x6f0a3c90（[esi+0xc],8）→0x6f0a3c90∈体界＝EV64/EV65「独立微体/静态孤儿」＝**体中点伪函数勘正候选**；EV65「置位方另找」改判撤销＝EV56「ctor 体内」原判维持。
2. **写方全编码形普查**（.text 3,879,863 条单遍·EV56 83/81 盲区补全）：80/66/xor/and 清/C6/66C7/imm≠8 全零；or8_dword 恰 {0x6f0a3c90}；mov8_dword 410 站帧带零；or_reg 帧带恰 16＝全习语族传播形 `or [+0xc],([+0x10]|param)`＝bit3 只经 [+0x10] 传播。
3. **caller 三通道矩阵**：FUN_6f0a3ce0（11B 使能原语＋尾跳 0x6f0bd240）与 FUN_6f094dd0 双真静态孤儿；ctor E8 恰 3＝{FUN_6f08e950 SCROLL wrapper/FUN_6f0acdf0/FUN_6f0ae290 编辑框族}。
4. **语义终形（R469 沿留②闭合）**：bit3＝CScrollFrame 出生旗（ctor 尾双写·习语幂等重申）；非 CScrollFrame 帧静态不可达；CMinimap 祖先链 bit3 全零→走查翻转支不触发→M(+0x72c) 直收屏幕 UI 域。
5. **走查翻译域既档 join 复钉＋新细节三笔**：FUN_6f0996e0 [..,0x6f09987a) bit3 门全支站级；bit3 置位帧永不成为 hit 目标；slot48 getter FUN_6f0a3d00 32B＝[+0x168/+0x16c] 双值；slot10/slot48 纯 vt 承载；vt 复钉 slot46=0x6f0a20f0/slot47=0x6f0a1f80。

## 验证结果（实际输出）

- 接棒窗复验：`python -I evidence/parsers/probe_minimap_flip_ev.py --check`＝**83 PASS / 0 FAIL**（TOTAL 83 PASS / 0 FAIL·EXIT=0）＝同哈希 sha256 `59a607fa48f0eb0c0f8c4f3c87a390c2f8ee88de25bab7ae740f2e074957795f`（与前身窗 --write 双跑声明一致；摘要 2076B 纯 LF）。
- 构造核验：e0333.md 相对 HEAD＝+12 行纯尾追加（work.startswith(head) True·CR=0）；台账 blob 6106 行末节 R482；tr-battle blob ROW6=R482/ROW7=R481；两 blob CR=0。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 未决项与沿留（R483 起）

①FUN_6f0acdf0 宿主身份②FUN_6f0ae290 编辑框族构造体全形（vt 0x6f95bcbc）③FUN_6f0a71b0 第二滚动族 ctor（vt 0x6f95af28）④FUN_6f09d2b0 bit6 使能臂域语义⑤0x6f0a3cf0 尾跳 0x6f0bd240 连接体宿主链——均＝按需⑥R481/R480 及更早沿留原样。前身窗 sess_b958fc07 与 sess_666a859b 两张 runtime_command 待批卡＝调度侧待办（需用户处置）。

## 账目

docs/evidence/e0333.md（增补 MINIMAP-FLIP-EV 节改号 R482·盘面 w/lf 直追加）＋battle 台账 R482 节（BLOBFILE·显式 --base 9bf111fa）＋docs/tracks/tr-battle.md 前沿行 R482 置顶（BLOBFILE·动态锚 1:1 前插）＋探针/摘要两新件（前身窗留盘消化）＋任务记录两件（前身窗 minimap-flip-ev-20261218.md＋本窗 minimap-flip-ev2-20261218.md）＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝crates/ 零触碰＝e0328/render/storm 面零触碰＝他窗在途件零触碰零代修零卷入＝工作件留 .local/minimap-flip-ev2/（build_blobs2.py＋blob 产物）不入仓。
