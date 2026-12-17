# DOTA-CINEGATE-EV4 任务记录（2026-12-17·battle 台账 R475·续棒取证窗＝R474 沿留⑤①②）

## 目标

续棒令：主刀＝R474 沿留⑤「e0340 71→72 勘正候选裁定＝勘正窗」（纯档小笔）；顺带①FUN_6f3a78d0 own-body／②0x6f3b34b9 站级支内语境。零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（勘正位序列核）

- e0340 勘正位编号序列＝④⑤在档（e0340 L934/L939 两节）·**⑥空号**＝本刀落点。
- 「71 站」原文＝e0340「chunk1（0x6f29f620/62a）」节「E8/E9 入站 **71 站**跨 0x6f28..0x6f7c 屏/会话域」（L55 语境）＝HEAD blob 权威面在档。
- R472 套件钉值＋R474 探针双跑＝E8 62＋E9 10＝72 机器读数在档。

## 取证范围（探针四段）

1. **E1 勘正裁定**：FUN_6f7c0420 入站 E8 62/E9 10/合计 72 三跑复验＋imm32 零（口径与 e0340「E8/E9 入站」双码对齐）＋e0340 原文「71 站」HEAD blob 在档断言＋勘正位⑤在档/⑥空号断言＝**勘正位⑥落档**。
2. **E2 FUN_6f3a78d0 own-body** [0x6f3a78d0,0x6f3a7912) 66B/25 条 ret＝[+0x1a8] 槽门（零→lea eax,[ecx+4]）→FRAME_FETCH（FUN_6f0a3300）→FUN_6f185aa0（新 callee）→cmove ecx,4＝CinematicPanel [+0x1a8] 槽 getter/校验面；caller＝E8 恰 1＝0x6f3afbe6∈FUN_6f3afbb0 自身（递归内调面）。
3. **E3 0x6f3b34b9 站级支内语境**＝SetCineScene 分派体「参数装配→复位」支：[edi+0x1b8]=[ebp+0xc] 写站＋duration 上钳两段 comiss/ja＋seta al 门→六参 call 6f3afbb0→站后 [edi+0x16c] 链＝复位发生在场景参数装配完成之后；containment 复钉。

## 定谳

①勘正位⑥落 e0340（71→72 记法·原文不改·追加式形态照勘正位⑤先例）＝R474 沿留⑤闭合；②[+0x1a8] 槽 getter/校验面 own-body（caller 恰 1 递归内调）＝沿留①闭合；③复位发生在场景参数装配完成之后＝沿留②闭合。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev4.py`：**25 PASS / 0 FAIL**。
- `--write` 双跑同哈希 sha256 `6bdc0a0de933abfd2fc0abbae78bf9e0715ced4fa7756366b229cbafea06ad7d`（摘要 649B 纯 LF）；`--check` PASS 25 FAIL 0。
- 自检红一轮全自身面（ev4 漏 extent_of 定义）。机器读数为准钉值零改动。
- 纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- fetch 后 HEAD=origin/main＝台账末节现读 **R474**＝本窗取 **R475** 零撞号。
- crates/ 零触碰；e0333.md 零触碰；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0340.md（勘正位⑥节·盘面 w/lf 直追加）＋docs/evidence/e0328.md（增补四节·盘面 w/lf 直追加）＋battle 台账 R475 节＋docs/tracks/tr-battle.md（前沿行 R475 置顶）＋evidence/parsers/probe_e0328_cinegate_ev4.py＋evidence/summaries/e0328-cinegate-ev4.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev4/ 不入仓。
