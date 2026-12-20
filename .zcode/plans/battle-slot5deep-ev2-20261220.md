# BATTLE-SLOT5DEEP-EV2 任务记录（battle 台账 R595·2026-12-20·纯取证零码续棒窗）

## 目标

调度续棒令：R593 节沿留移交②③兑现——②30ed20 host=None 2 站归容（0x6f25397e/0x6f28506f）；③0x6f3119c0 own-body 全 SEQ（e0338「96 指令」既档述·extent 未钉）。对账：ABILACT R592 已落库（3206023d9·领 R591①②＝与本②③零交集）；R594＝姊妹窗续棒谱调度预留（未落库），本刀按令取 **R595**（R594/R595 构建时全库零占用）。

## 证据 ID 与资源/REA 依赖

- 主档：docs/evidence/e0335.md（本窗增补 SLOT5DEEP-EV2 节；上游 INPUT-EV2/EV3/EV4/EV5/SLOT5DEEP-EV 与 e0231:185/e0338/R591-R593 既档＝引用即闭）；探针 probe_e0335_slot5deep_ev.py（R593）机读复用零重取。
- 零新 REA job；Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 动前实跑一致。

## 实现范围（纯取证零码·零 crates）

- **②归容闭**＝站 0x6f25397e∈**FUN_6f2537d0**（436B/136 ret+cc(12) sha f5fe3ee1…·cc 墙前置·非标序言 `6a 00 6a 00 ba`＝R593 host_of 漏检机理收口）＝帧键装卸注册壳（30ed60×2 {0x73→0x6f251b10}/{0x74→0x6f251ad0}＋30ed20 站 {0x4009008f→0x6f251ce0}＝e0231:185 帧键族第四键新钉）；caller E8 恰 1 站 0x6f1cd141∈**FUN_6f1cd100**（727B/199 ret+cc(9) sha 5c76bcfa…＝EV4 toggle-caller 族 join）。站 0x6f28506f∈**FUN_6f284f90**（237B/77 ret+cc(3) sha bf8b3841…·站为 walk 指令起点＝containment 完整）；**0x6f285041＝体内分支标签伪宿主裁定**（jne 0x6f28502b 汇入·标签自 walk 60B/17 同尾＝R254 伪宿主族第二变体）；进入通道判据＝E8 0＋入向跳转分支 0＋全节区 imm32 dword 3 站全非指令起点＝零静态进入通道候选。**30ed20 caller 表终态＝25 站 16 宿主零 unresolved；勘正 R593 档面「25 站 22 宿主」宿主数手误（实为 14＋本窗 2＝16·原文不回改）**。
- **③体级闭**＝0x6f3119c0 own-body [0x6f3119c0,0x6f311ad5) 277B/**96** ret+cc(11) sha ed4abb4f…＝e0338「96 指令」恒等 join＝包装节点查建体逐句（0x6f30c180 查表→命中臂 [found+0x18] 就地改→miss 臂 0x6f04d150 TD 名 tag 池分配 ecx=[record+0x1c]→0x6f055c90 基构＋vt=0x6f986ff4 覆写→{+0 prev,+0xc next} 桶链→+0x10 键/+0x14 值/+0x18 载荷 EV2 三域 join→**尾段 call [record+4 vt+8]＝slot2=0x6f056af0 注册体 this=record+4＝EV2「入 entry+4 链表」精确机读形＝包装节点终入 record+4 walk host 键表**）；caller E8 恰 1 站 0x6f30ed4a∈30ed20。注册链 30ed20→3119c0→6f056af0 三层全 machine-read。

## 未决项（沿留移交 R596 起）

①0x6f284f90 零静态进入通道（活注册壳·间接驱动候选＝域窗）②FUN_6f2537d0/0x6f1cd100 两体逐句语义③0x4009008f handler 0x6f251ce0 own-body④0xa0073/0xa0074 handlers {0x6f251b10/0x6f251ad0}⑤R593 沿留①④⑤⑥⑦承原样。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_e0335_slot5deep2_ev.py：`--write` 第一跑 **18 PASS / 0 FAIL**；`--write` 第二跑 **18 PASS / 0 FAIL**；`--check` **19 PASS / 0 FAIL**。摘要 evidence/summaries/e0335-slot5deep2-ev.txt 落盘 sha256 041d52bf2800a5ed6f54a6ecd2135748be725e208fac38d464a90f6d488193ac（双跑同哈希）；探针 sha256 9b4ebe48091b87f8fef4626cb3ac978fd72ed8c0430d301188d78fda62b650c7 34446B。
- evidence_index_format（触及 docs/EVIDENCE.md·受保护 swap 跑法）：**6 passed 0 failed**（restore sha256 对拍 IDENTICAL）。
- **全量未跑（多窗口令）**。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 对账与基点：开工 fetch HEAD==origin/main==bd954bc96；班中基点前移五笔（881ef0f84 render R253／3206023d9 ABILACT R592／14d2f6646 audio 轮 96／39ee216c7 render R254／042f7fd8 FOLLOWHIT-W 核转＝均与本面零行为交集）；blob 构建基＝042f7fd8 现读。

## 账目

docs/evidence/e0335.md（增补 SLOT5DEEP-EV2 节·BLOBFILE 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R595 节·同款）＋docs/tracks/tr-battle.md（前沿 R595 置顶·动态锚第一条前沿行〔R592 行〕1:1 前插·未触区字节恒等断言内置）＋docs/EVIDENCE.md（E-0335 行本窗段合并瘦身「；SLOT5DEEP-EV：挂接站内联＋读站域＋判零（12-20）」→「；SLOT5DEEP-EV/2：三面＋归容体级（12-20 R593/595）」＝格 143→149≤160·承载=SLOT5DEEP-EV/EV2 两增补节头在档·CR 397 守恒·恰一行差·ABILACT 尾段零触碰）＋probe/摘要两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）。工作件留 .local/battle-slot5deep-ev-r593/ 不入仓。
