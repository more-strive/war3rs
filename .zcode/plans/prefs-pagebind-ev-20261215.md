# PREFS-PAGEBIND-EV 任务记录（2026-12-15，menu 台账 R414，纯取证零码）

## 目标

消费 tr-prefs 前沿行沿留与 menu 台账 R201/R411 沿留里原样照录的一件：CPlayerSlot 十帧 pagebind 绑定面未逐句。任务书给的落点＝E-0287 事实㉓ 所列 `FUN_6f2998f0` 建帧站之后的调用串（`FUN_6f0bf020(0xb,cont,1)`、`FUN_6f0bd8a0(0,cont+0xb4,…)` 及其后同链各站）逐句定谳，并回答「十帧」各由哪一站产生、绑定到哪个对象；先定「pagebind」在原版里对应哪个调用。

## 开工对账

- 调度基点 HEAD `602d85f8`＝fetch 同点；落库前重读＝`9feeb3b0`（班中他窗两提交：8f95344d GameChatroom 排版修复／9feeb3b0 SLOT-DISPATCH-EV 接续刀，均未触及 e0287.md／tr-prefs.md；menu 台账被追加 18 行）。落库基点以提交一刻 HEAD 现读为准。
- 任务面查重：`git log --since=5.days` 按 PAGEBIND／pagebind／6f2998f0 四笔命中（207f04b8／6c842224／afedef6d／800964c2）全为 R201 立面与 R411 沿留照录，无后续闭合提交＝未被消费。
- 取号：台账末节开工时 R411；班中 R412（GameChatroom 排版修复窗）与 R413（SLOT-DISPATCH-EV 接续刀）先落库＝本窗让号取 **R414**；沿留移交号 R415 起；前沿行号同步。
- 基准哈希（certutil 安全形态）：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`＝双符。
- REA：`node D:/tools/rea-snapshots/rea-job.mjs --status`＝驱动未运行、Ghidra 桥冷→按任务书走零桥 capstone 通道，零 REA job，不预热、不动队列。
- 盘面：他窗在途件零触碰（audio-asset／battle-parity／worldrender-parity 三台账与 e0109/e0134/e0169/e0223/e0317/e0321/e0333、tr-audio/tr-battle/tr-storm、menu 台账盘面 M、未跟踪件）。

## 证据 ID / 地址

- 增补节＝`docs/evidence/e0287.md` 增补 L（事实㊾㊿）。
- 引用（不重证）：E-0101 事实②／E-0133／E-0117（事件注册原语族）；E-0102（屏事件表·TeamSetup cases 含 11·未决③）；E-0108 事实④／E-0315／E-0325（0x40130064）；E-0273 L235（case0xb 处理体 `FUN_6f296df0`）；E-0277 ②；E-0321 Q1/Q2；E-0064；E-0059（槽52/53/54/55）；E-0169；E-0224／E-0275（CTextFrame setter 与字体链）；E-0236 事实②；E-0147；E-0223；E-0109／E-0145；E-0096；e0264 增补十；本档增补 F 事实㉓㉔、增补 K 事实㊽；在库 raw `out-20261212013426-menu-ev21f-998f0-asm-9kfn.json`。
- 新钉地址：`FUN_6f2998f0`（392 条·E8 38 站＋间接 8 站）、`FUN_6f28d070`、`FUN_6f0bf020`、`FUN_6f0b4070`、`FUN_6f0bd8a0`／`6f0bd7c0`／`6f0bd960`、`FUN_6f02a2f0`、`FUN_6f324ad0`、`FUN_6f09ce60`、`FUN_6f0a9560`、`FUN_6f09ef40`、`FUN_6f290c90` 十连查 20 站＋注册对 5 站；虚表 0x6f979b94／0x6f979e74／0x6f95b050／0x6f979c7c／0x6f979f5c／0x6f95b164；跳表 0x6f296c70。

## 资源 / REA 依赖

- 只读 `testdata/WarcraftIIIFrozenThrone/Game.dll`；零 MPQ 资源解析（`[FontHeights] ChatroomHeaders` 语料数值本窗未读，引 E-0334 增补 MENU-EV10 普查表「代码请求∩语料含该键」）。
- 零 REA job；零 War3.exe 启动／attach／运行期探针；零视觉判读；零 unicorn／执行台。

## 任务书与证据档的口径冲突（以证据为准）

- 任务书把「十帧产生站」落在 `FUN_6f2998f0` 链上；字节事实＝该体对十帧零生产零查名（查帧 `FUN_6f09ef40` 零站、注册仅 0xb 一站）。十帧全部产生于 CPlayerSlot 槽55 体 `FUN_6f290c90`（产品 `glue/teamsetup/slot.rs` 头注「十连查 FUN_6f09ef40 产物」本就正确）。已作为勘正候选④登记，不翻原文。
- 事实㉓ 称 `FUN_6f0bf020` 为「附着」、释放类型为 `.?AUWEForceData@@`：读字节为事件注册原语、`.?AUTEAM_HEADER@@`。登记为勘正候选①②。

## 实现范围（纯取证零码）

- 定谳①：pagebind＝事件注册原语族（`FUN_6f0bf020`／同形 `FUN_6f0b4070`）；`FUN_6f0bd8a0` 是 SetPoint。
- 定谳②：`FUN_6f2998f0` 建帧后 20 直调站逐站（被调体、实参、站址）＋槽行五站＋标准模式五站＋清除对偶 `FUN_6f28d070`。
- 十帧来源：十连查站／字段写站／注册对五站逐帧表；`FUN_6f2998f0` 零生产。
- 零 crates 触碰；零 EVIDENCE.md／TRACKS.md 触碰。

## 未决项（沿留移交 R415 起）

1. 事件 `+0x14`（case0xb 处理体查表匹配值＝事件源帧）在 fire 链上的填充站未逐（E-0102 事实⑤ fire 链域）；条目 `+0` 行号字段（建帧时写 count−1）的读方未定位；命中后 `FUN_6f28ccb0(…, 条目下标)` 的条目下标与队号的对合（队伍申请链·R396 在库）未逐。〔同班勘误追记后更正，见下节〕
2. TeamSetup 槽55 `FUN_6f29a860` 的 vt+8 十对接收对象语义（E-0102 未决③）。
3. 序段门 `FUN_6f286b80(GS)`→`FUN_6f30e890` 与 `[GS+0xac]`（`FUN_6f282af0`）业务名；`FUN_6f282140` 回退路三体。
4. 数据核 `[+0x3f4]` 字节数组两判的业务名（槽状态域）。
5. 字体旗 `0x200`／`8` 位名；`[FontHeights] ChatroomHeaders` 语料数值。
6. 原沿留照录：`FUN_6f280690` 11603B 逐支（E-0266 未决②）与 R411 沿留①–⑤。

## 验证结果（实际输出）

首落 f2ffa34b 时：`--write` 双跑 `PASS 43 FAIL 0`、`--check` PASS，sha256 `c1bd363991073a87f608e70e3eed264dfba2e73004bf382469440447842ef603`。

勘误追记后（终态）：

- `python -I evidence/parsers/probe_prefs_pagebind_ev.py --write` 双跑：`PASS 44 FAIL 0`，`sha256 4b86463091d938a08fc8e62f98e94ee99bcf4a56ee793b3f456d292533b7c66c`（两次同值）。
- `python -I evidence/parsers/probe_prefs_pagebind_ev.py --check`：`CHECK PASS sha256 4b86463091d938a08fc8e62f98e94ee99bcf4a56ee793b3f456d292533b7c66c`，退出码 0。
- 摘要 `evidence/summaries/prefs-pagebind-ev.txt` 85 行、CR 计数 0；探针 450 行、CR 计数 0。
- 班中自检红七轮共 33 笔：32 笔为自身钉值/检查写法缺陷（多指令钉串誊写漏指令与多字符、取字节数与偏移、类型描述符链多解一次引用、立即数位型误当地址、短跳位移按长跳形取），1 笔为预判翻正（释放标签类型名初按事实㉓钉 `WEForceData`，读字节后为 `TEAM_HEADER`）。修正后全绿。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 勘误追记（同班复核，针对首落 f2ffa34b）

- 首落把 TeamSetup case0xb 处理体 `FUN_6f296df0` 的查表键写成「条目行号」——这是我把 E-0273 L235 的紧缩叙述「`[this+0x180]+4` 起 8 字节步长扫 `[entry]==event+0x14`」自行转述所致，当时没有读这个处理体的字节。
- 读 `FUN_6f296df0`（体 [0x6f296df0,0x6f296e35)）后的事实：站 0x6f296e00 `mov edi,[eax+0x14]`；从表基 +4（条目的帧指针字段）起 8 字节步进 `cmp [eax],edi`；命中以条目下标压栈调 `FUN_6f2917f0`→`FUN_6f28ccb0(…, 条目下标)`；未命中纯返。条目 +0 行号字段在该处理体里没有读方。
- 更正范围：e0287 增补 L 事实㊾ 消费端句与沿留①、menu 台账 R414 节（定谳①／消费入口／沿留①＋勘误追记条）、tr-prefs 前沿行；探针补五钉与一项结构断言（v-ts-case11-key）。
- 教训：引用他档的紧缩叙述之前先读被述体（与「手抄公式须机械对拍」同类）。

## 账目

- `docs/evidence/e0287.md`（增补 L：BLOBFILE 自 HEAD blob 纯 LF 尾追加，显式 `--base`；勘误追记笔＝同档精确串替换）
- `.zcode/plans/menu-parity-ledger.md`（R414 节：BLOBFILE 同口径；勘误追记笔同）
- `docs/tracks/tr-prefs.md`（前沿行 1:1 替换：LF blob；勘误追记笔同。首落后盘面曾留旧前沿行的 CRLF 形，已核「盘面字节==CRLF(基点 blob)」后写 CRLF(HEAD blob) 对齐）
- `evidence/parsers/probe_prefs_pagebind_ev.py`、`evidence/summaries/prefs-pagebind-ev.txt`（新件）
- 本任务记录（新件）
- 工作件（探索器、站字节转储、增量文本、blob 拼装脚本）留 `.local/prefs-pagebind-ev/` 不入仓。
