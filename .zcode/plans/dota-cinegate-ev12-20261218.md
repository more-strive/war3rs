# DOTA-CINEGATE-EV12 任务记录（2026-12-18·battle 台账 R485·续棒取证窗＝R483 沿留③闭合＋④余站宿主域八站普查）

## 目标

续棒令（深夜拆小批·自判挑 1–2 件）：③0x6f680 域尾体 own-body（FUN_6f184650）＋④FUN_6f182820/FUN_6f182860 余站宿主域八站普查（extent 级）。**撞号让号注记：构造期班中 FRAME-CTOR-EV 他窗先落库 R484（e0328 零交集）＝本刀改号 R485（先落库保号、后到让号）·e0328 盘面按 HEAD blob 幂等重建改号。**零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（空洞判定）

- ③FUN_6f184650 own-body：全库零在档＝空洞成立；其 callee FUN_6f183eb0＝e0313 既档（CSpriteUber_ ctor 槽表建造·CDataMgr 形）＝跨域 join。
- ④八站：全库仅 R483 本窗叙述提及＝空洞成立。

## 取证范围（探针两段）

1. **E1 FUN_6f184650 own-body＝resize/clear 包装体（CSpriteUber_ 槽表域）** [0x6f184650,0x6f1846a1) 81B/32 ret 4＝no-op 门（==现用量早退）→零判：**零→free 0x6f1205ce（tag 0x6fb817d0·新 thunk 钉·Storm free 族）＋三清 [esi]/[esi+4]/[esi+8]**／非零→`call FUN_6f183eb0` 槽表建造（e0313 既档 join）＋尾写 [esi+4]；caller＝E8/E9/imm32 三通道零引用＝**死码候选**＝R483 沿留③闭合。
2. **E2 八站宿主普查**＝既档 join ×2（FUN_6f182ce0 526B/195 ret 0x10·站 0x6f182d58·R478 复验／FUN_6f1a2300 246B/93·站 0x6f1a23bc·R481 复验）＋**FUN_6f1a2400 246B/93 ret 8＝FUN_6f1a2300 精确孪生**（1.0f 初值 [0x6f950d8c] 同·站 0x6f1a24bc＝grain FUN_6f182860 版）＋新宿主 ×5（FUN_6f17ffa0 185B/81 裸 ret·caller 恰 1 {0x6f1816ec}／0x6f181fc0 104B/49 ret 8／0x6f182030 104B/49 ret 8 孪生对〔站 0x6f18204a grain＝**FUN_6f182860 机器读数**〕／0x6f182ef0 465B/173 ret 0x10／0x6f1830d0 440B/166 ret 0x10 大体对）＝own-body 逐句沿留按需＝R483 沿留④闭合。

## 定谳

③FUN_6f184650 resize/clear 包装体 own-body 全形（死码候选）＝R483 沿留③闭合；④八站宿主普查闭合（2 既档 join＋孪生 1＋新宿主 5）＝R483 沿留④闭合。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev12.py`：**43 PASS / 0 FAIL**。
- `--write` 双跑同哈希 sha256 137973abd59fb82cc0259b2a38d947bfcb303fa65545a71c64699c2b35a09acd（摘要 1070B 纯 LF 5 行）；`--check` PASS 43 FAIL 0。
- 自检红一轮全自身面（E2f 站 0x6f18204a grain 机器读数＝FUN_6f182860·勘误我方 6f182820 错配）。机器读数为准钉值修正一笔。
- 纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- fetch 后 HEAD=53f118c2（台账末节现读 **R483**）＝初取 R484；构造期班中 FRAME-CTOR-EV 他窗先落库 R484（48104559·e0328 零交集）＝**改号 R485**＝现读台账末节 R484＝取 R485 零撞号。
- crates/ 零触碰；e0333/minimap 零触碰；render/storm 面零触碰；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0328.md（增补十二节·盘面 w/lf 直追加）＋battle 台账 R485 节＋docs/tracks/tr-battle.md（前沿行 R485 置顶）＋evidence/parsers/probe_e0328_cinegate_ev12.py＋evidence/summaries/e0328-cinegate-ev12.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev12/ 不入仓。
