# 任务记录：FRAME-SCROLL3-EV（battle 台账 R490 后·纯取证零码·接棒落库窗）

- **目标**：R490 沿留②③接续取证；开工对账发现前身窗 R497 完成稿留盘未落库＝本窗按死窗完成稿接棒配方消化落库为第一交付。
- **身份与基点**：battle 线取证窗·轮询调度派出·GLM-5.3-Flash；调度基点 HEAD=af0e500e；fetch 后 HEAD=origin/main=af0e500e＝台账真身末节现读 R496。
- **前身窗核态**：sess_1e274aa2（FRAME-SCROLL2 世系＝R490〔4d1cfbd3〕/R494〔c9dee2bf〕/R496〔8c796212〕三刀已落库推远）＝ListSessions idle／ReadSession **needs_attention·executionId runtime_command_226 挂起**（卡待批执行·非卸出·按项目记忆 night-session-unload 追加⑦：不打断、不代批、落库后发核转通知）＝其 updatedAt 04:24:44+0800 与留盘三件 mtime（04:22–04:24+0800）对齐＝留盘件归属前身窗世系确证。
- **证据 ID（引用）**：E-0333 世系（R484 定谳③六宿主名与两站 0x6f28878f/0x6f288fd4 既钉；R490 FUN_6f0ae290 own-body 全形既档体；R494/R496 caller 世系）、e0108/e0325/e0064（四 vt 值 0x6f9760f4/0x6f97620c/0x6f977278/0x6f977390 既档 join）、e0166/e0192（FUN_6f0b01b0 既档 callee）、e0169（邻码 0x400b0068 既档对合）、e0334（FUN_6f37f790 宿主既档）。本刀新钉＝0x400b006a 事件码、新钉宿主三（FUN_6f026110/FUN_6f025e00/FUN_6f2a5f00）、[esi+0x274] 族域清零站。
- **资源/REA 依赖**：testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a 探针 S0 门核符）；零桥 capstone 直读，零 REA job。
- **实现范围**（接棒落库·零新取证零行为代码）：①机械复核前身窗完成稿＝探针 `--check` 复跑 **73 PASS / 0 FAIL**（EXIT=0）＋摘要 sha256 `f977a1a9d675a5236c714e3db72f36282d1d0a00e8c13428628265f63a346d9d` 与其任务记录声称值全等＋e0333.md 盘面＝HEAD blob 纯前缀＋R497 节（+5182B·CR 0）＝前身窗稿零字节改动。②补齐未落库账目＝battle 台账 R497 节＋docs/tracks/tr-battle.md 前沿行 R497 置顶（R496 降前序·第一条前沿行动态锚 1:1 前插）＝BLOBFILE 自 HEAD blob af0e500e 真身纯 LF 构造·显式 --base。③提交前身窗三新件（探针/摘要/任务记录）＋e0333.md（盘面直追加·LF）＋本记录。
- **勘误注记**：前身窗稿 e0333 R497 节沿留⑥「四新钉宿主」计数笔误＝实为三（FUN_6f026110/FUN_6f025e00/FUN_6f2a5f00；FUN_6f37f790＝e0334 既档非新钉）＝按「历史节原文不回改」先例留其稿原文，本台账节与本记录用三。
- **未决项（沿留移交 R498 起）**：①FUN_6f09d2b0 17 站宿主面（巨函数域窗/桥热窗）②六宿主余量四件 own-body（FUN_6f08eb90 131B/FUN_6f08e830 136B/FUN_6f090630 137B 中体族＋FUN_6f0b4350 516B 大体）③FUN_6f0ae8e0 own-body 逐句（584B/149 条·IME 面·R490 沿留③末件）④72/139 站宿主谱归容⑤E-0118「音频族」称谓裁定⑥新钉宿主三 own-body⑦R482 沿留③④原样。
- **验证结果**（实际输出）：`python -I evidence/parsers/probe_frame_scroll2d_ev.py --check`＝**RESULT: 73 PASS / 0 FAIL·EXIT=0**（首跑零红·机器读数为准钉值零改动）；摘要 sha256 复算全等；e0333.md CR 0／台账与 tr-battle blob CR 0 断言。全量未跑（多窗口令）·纯取证零 crates（cargo 门不适用）。
- **行尾守恒**：e0333.md 盘面 LF 直尾追加（前身窗已就位·本窗核 HEAD 前缀＋CR 0）；台账/tr-battle BLOBFILE 自 HEAD blob（af0e500e）真身纯 LF 构造·显式 --base·提交前重 fetch。
