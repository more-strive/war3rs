# BATTLE-NEXT-EV 任务记录（battle 台账 R422·2026-12-16·纯取证零码）

## 目标

battle 台账 R420 末节沿留移交现读顺延第一未闭件。对账结论：R420 沿留①–④均 E-0323/呈现面/入口域窗（本窗避雷禁取），⑤R419 沿留接转链逐项核＝归他域窗/音频域按需/他机件全不取、三件已由 R419 闭（vt 承载通道/0x6fbe61c4 前置门/薄桩 caller 面）——**沿留移交链掉链件＝R409 沿留④⑤**（R415⑦/R416⑥/R417④ 三度照录接转·R418 只兑现其中产品接线部分·R419/R420 移交清单未复述＝未被消费未闭·原标「＝取证窗按需」）＝本窗取此面：

- ④码→音效标签逐码键控＝FUN_6f34fc10 命令错误提示体 switch 八臂码值字节级补钉（R409 C3「显式输入承载登记未决」证据空洞）。
- ⑤光标 RGB 表 id9..17 字节补钉（R409 C5「ERROR_TINTS_OPEN」沿留）。

## 证据 ID 与查库依赖（零新 REA job·零桥 capstone＋真字节直读）

- R394 SLOT3-ARMS-EV（e0213.md）：FUN_6f34fc10 流级账（283B 码＋两级跳表＋case 值谱 0x3/0x8/0x9/0x11/0xd1/{0x44,0x47}/0x43/0x4d/{0x5a,0x5b}）＝本窗字节级对合基。
- R395/R396 CTARGET-NAMES-EV（e0213.md）：色表基 0x6f98dc24 3B×18＋id4..7 四钉＋id8=ff0a20＋R396「id8→玩家色」注记；R395「0x57→无音效支」负结论。
- e0279:91：0x6f34fd0c 动态站（bc20）join。
- 基准哈希 Game.dll e04d1716…0c3a（探针 S0 断言·sha256 实跑核符）。
- REA 桥开工自核＝冷（驱动未运行）→按任务书走零桥通道，零 job 零预热。

## 实现范围（纯取证零码·crates 零触碰）

1. **定谳④逐码键控字节级闭合**：FUN_6f34fc10 extent [0x6f34fc10,0x6f34fd2b) 283B；byte 索引表 @0x6f34fd54 207B（键=码−3·值 0..9）×dword 跳表 @0x6f34fd2c 10 项（紧随体尾）；八臂码值逐码全闭（0x03→NoFoodSound〔0x6f98d678·显示参←第 3 参+clamp〕/0x08→NoGoldSound/0x09→NoLumberSound/0x11→InventoryFullSound/0xd1→NoManaSound＝bc60 路 @0x6f34fd1d（edx=[ebp+0xc] arg2 原样）/0x43→OffBlightUndead/0x4d→CantRootNightElf＝bc20 路 @0x6f34fd0c/0x44·0x47→CantPlaceSound/0x5a·0x5b→仅显示参臂 0x6f34fc9b/余 196 码+域外→default→FUN_6f33b4f0）；clamp 门 @0x6f34fcaf（∈[1,6] 否则 [0x6fbe4238]→word[+0x28]→FUN_6f1c3330→[+0x260]）＝R394 流级账字节级全对合＋R395 0x57 负结论复证（bt[0x54]=9）＋八串 imm32 全文件恰 1 站。
2. **定谳⑤色表 18 项全钉**：id0..7 四色周期×2＋id8=ff0a20（R395 join）＋**id9..id17 九项全 ffffff（新钉）**；消费体 FUN_6f36d1a0（[0x6f36d1a0,0x6f36d22e) 142B/47 条）＝仅 id8 走玩家色支（cmp edx,8 @0x6f36d1d2→FUN_6f3266b0 链）、其余 id 全走静态表 movzx ×3 站装配 0xFFFFFFrrggbb→FUN_6f18ebc0（edx=5）＝id9..17 真读源非死数据；表基 imm32 恰 1 站 0x6f36d1f1；勘误候选＝R409「id9..17 十项」实为九项（笔误·登记不翻原文）。

## 未决项（沿留移交 R422 起）

- R420 沿留①–④、R419 沿留①–⑥、R418 沿留余项＝域窗/按需/他机件原样接转（E-0323 域、E-0129/E-0151 域窗、音频域按需、e0283 归属窗、E-0178 域窗、对局帧域窗、装配域窗）。
- R409 沿留⑥（kind0x100 两发送体臂选条件与 0xa0010 回落臂分派条件·R396 勘误一沿留③·e0213 域静态可闭）＝下一棒按需可续。
- R409 沿留⑦运行期键名（运行期）。

## 验证结果（只认实际输出）

- 探针 `evidence/parsers/probe_battle_next_ev_r421.py`：**108 PASS / 0 FAIL**（S0 sha 门＋S1 色表 54B 全钉/id 逐项 18 断言/FUN_6f36d1a0 体级 10 钉/表基普查＋S2 体级结构 14 钉＋S3 跳表 40B/byte 表 207B 全钉/八臂站/八串对象/五调用尾/arg2 参形/clamp 门/串基普查＋S4 逐码键控 11 特码+196 default+负结论复证）。
- `--write` 双跑同哈希 sha256 `50ad0b11c698d9d43ed697cab7e9829019f0230a091fc2a8c230cc0733805db9`；`--check` 复跑 same=True（摘要 evidence/summaries/battle-next-ev-r421.txt 纯 LF）。
- 自检红一轮 3 笔全自身钉值缺陷（54B 全表串接 id0/id4 误写 8 位十六进制／表基普查漏算 movzx +1/+2 邻址引用≠基址／head 期望 11B 实传 n=10）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 纯取证零 crates＝cargo 门不适用；evidence_index_format 未跑（EVIDENCE.md/TRACKS.md 索引 token 零触碰）；**全量未跑（多窗口令）**。

## 对账与账目

- 前身 BATTLE-R419-EV sess_f950566f＝ListSessions+ReadSession 核 idle 已收班（R418/R419 在库）零复活撞车、盘面零其未跟踪残留。
- 班中他窗落库＝RENDER-MTX5-EV R128（5834ecaa）／AUDIO-R1BIND3-EV（a052e51a·audio 域 e0281）＝与本窗三档零交集。
- **撞号让号**＝本窗首笔 08ed6afe（R421·基 a052e51a）提交后 push 被拒＝BATTLE-CMDBAND-EV（55c4889d·E-0333 命令卡按钮带 slot23/24 面·与本窗 e0213 ④⑤ 零内容交集）已先落库保号 R421（其 ledger/tr-battle 增量与本窗同档重叠）＝按「先落库保号、后到让号」**改取 R422**＝三共享档 blob 自 55c4889d 真身重建重放（其前沿行落位形态零代修）。
- 账目＝docs/evidence/e0213.md（增补 BATTLE-NEXT-EV R422 节）＋.zcode/plans/battle-parity-ledger.md（R422 节）＋docs/tracks/tr-battle.md（前沿行 R422 置顶）＝三共享档均 BLOBFILE 自 55c4889d HEAD blob 纯 LF、显式 --base、提交前重 fetch；探针/摘要两件＋本任务记录（LF）＝工作件留 .local/battle-next-ev/ 不入仓；crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件（盘面 M）零触碰零代修零卷入。
- 本刀落库即收班不自任接续（额度口径）。
