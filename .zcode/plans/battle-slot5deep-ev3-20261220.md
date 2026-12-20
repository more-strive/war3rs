# BATTLE-SLOT5DEEP-EV3 任务记录（battle 台账 R597·2026-12-20·纯取证零码续棒窗）

## 目标

调度续棒令：R595 节沿留移交①兑现——0x6f284f90 零静态进入通道域窗（活注册壳·间接驱动候选）。对账：R596 已被 FOLLOWHIT-W 核转笔占用（e0eca5eca）→本刀顺延取 **R597**（R597/R598 构建时全库零占用）。

## 查库先行（本刀主收获）

按调度令 grep 全库后**五档既档命中**＝驱动通道主体引用即闭（R595 时未复查此址＝本刀查库欠账补课）：
- e0229 §⑥：FUN_6f2856d0 尾部注册面板「键 0x4009007e 按 param_2 二选一送 FUN_6f284f90（≠0）或 FUN_6f2848d0（==0）」＋FUN_6f2847f0 就绪门开篇体面板。
- e0229 增补七 K-1：284f90 面板 handler 体语义（门链+双路发送/失败尾）。
- e0266：网侧终局链全链（280690 仲裁唯一 caller 0x6f285022、SetScreen、1c7fe0 会话生命周期）。
- e0250：1c7fe0 双启宿主（←284f90）；e0323：世界初始化调用站 0x6f28505b∈284f90 先经进度 FUN_6f2b3590(0)；e0063：载入流 2848d0/284f90→SetScreen(1) Loading。

## 证据 ID 与资源/REA 依赖

docs/evidence/e0335.md（本窗增补 SLOT5DEEP-EV3 节）＋上列五档既档；零新 REA job；Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 动前实跑一致。

## 实现范围（纯取证零码·零 crates）

- **进入通道 operand 级实钉**＝FUN_6f2856d0（806B/218 ret+cc(10) sha 35bcc537…）esi≠0 臂 0x6f285982 `mov edx,0x6f284f90`＋jmp L2 0x6f285987→键 0x4009007e 站 0x6f2859b2（esi==0 臂送 0x6f2848d0）；注册站 census 恰 6 {81/79/7a×3/7e}＝e0229 §⑥ join。
- **退出通道**＝FUN_6f2847f0（161B/43 ret+cc(12) sha 4539f892…）注销面板四连 30f9a0 {7a/81/79/**7e 284f90 站 0x6f284836**}＋==0 臂 GAME_STATE 门 [0x6fbe4238]→0x6f1c2a10/0x6f1c2330→0x6f1c1cb0→0x6f2e2790。
- **体内自引**＝284f90 失败尾 0x6f28500b 自注销（键 0x4009007e）；**级联注册**＝键 **0x4009007f→0x6f284b10**（站 0x6f28506f＝R593②站语义正名＝面板级联 7e→7f）。
- **回调体全 SEQ operand 级复核**＝门链四站→GAME_STATE (0x10,[edi+0x10])→失败尾→280690 仲裁→SetScreen(4)/2e6520(1)＋1c7fe0 站 0x6f28505b／GAME_STATE (7)。
- **勘正（R595 原文不回改）**＝「3 站全操作数巧合形」判读翻案：三命中 {0x6f284837∈2847f0·0x6f28500c∈284f90·0x6f285983∈2856d0} 全为 imm32 operand 字段真引用（同形 `mov edx,0x6f284f90` 三站）＝「非指令起点」只证非起点不证非引用＝imm32 operand 位于指令中部为常态＝勘正机理。
- **结论**＝R595「零静态进入通道」闭＝**非死码实锤＝通道注册驱动**（键 0x4009007e 函数指针经 EV2/EV3 注册链间接驱动＝静态 E8/E9/分支/数据表全零的机理收口）。

## 未决项（沿留移交 R598 起）

①0x6f284b10（级联 0x4009007f handler）own-body②2856d0 806B 逐句③2847f0 就绪族 callees {0x6f281680/0x6f2816b0}④2848d0 本地对应体 own-body⑤R593 沿留①④⑤⑥⑦承原样。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_e0335_slot5deep3_ev.py：`--write` 双跑 **13 PASS / 0 FAIL**×2；`--check` **14 PASS / 0 FAIL**。摘要 e0335-slot5deep3-ev.txt 落盘 sha256 569c6d1c7b149d07781c6ca1aed32566ffb06dc4285094b85a160f8b5421ed7f（双跑同哈希）；探针 sha256 f398cb3ac8b8661d8183e8793504763163b5948fb3dd7fd578c4060205cc96cc 17328B。
- evidence_index_format（受保护 swap 跑法）：**6 passed 0 failed**（restore IDENTICAL）。
- **全量未跑（多窗口令）**。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 对账与基点：开工 fetch HEAD==1dc136b8f；班中基点前移五笔（6d86e2c53 audio 轮 98／e0eca5eca R596／d7958d1d7 audio 核转笔／c531a614c ABILACT R594／61073e85b render R255 核转）零行为交集；blob 基＝61073e85b 现读。

## 账目

docs/evidence/e0335.md（增补 SLOT5DEEP-EV3 节·BLOBFILE 纯 LF 尾追加·显式 --base）＋battle 台账（R597 节）＋tr-battle（前沿 R597 置顶·动态锚前插）＋EVIDENCE.md（E-0335 行段合并瘦身「SLOT5DEEP-EV/2：三面＋归容体级（12-20 R593/595）」→「SLOT5DEEP-EV/23：三面＋归容＋驱动通道（R593/595/597）」＝承载三增补节头在档·CR 397 守恒·恰一行差）＋probe/摘要两新件＋本任务记录。工作件留 .local/battle-slot5deep-ev-r593/ 不入仓。
