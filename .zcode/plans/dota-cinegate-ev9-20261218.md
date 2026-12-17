# DOTA-CINEGATE-EV9 任务记录（2026-12-18·battle 台账 R480·续棒取证窗＝R479 沿留①②闭合）

## 目标

续棒令（深夜拆小批）：R479 沿留①FUN_6f1828a0 own-body＋②FUN_6f184750 caller 0x6f1800ae 宿主域两件组合。零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（空洞判定）

- ①FUN_6f1828a0 own-body 全库零在档（仅 R479 摘要调用面提及）＝空洞成立。
- ②FUN_6f180060 own-body 全库零在档（0x6f1800 域 desc 族宿主）＝空洞成立＝零桥 capstone 补证。

## 取证范围（探针两段）

1. **E1 FUN_6f1828a0 own-body＝round-up-to-power-of-2 倍率体** [0x6f1828a0,0x6f1828d2) 50B/20 条 ret 4＝`mov eax,[ebp+8]` 入参→**`cmp eax,9; jae` ≥9 钳位门**（≥9→mov eax,9 恒返 9）→**pow2 收敛环两轮**（lea [eax-1]; and ecx,eax; je 收敛→递归→lea; and; jne 环）→**cmovb eax,ecx 下钳 1**＝**EV3 增补④ FUN_6f361a00（CMP 0x40 版）同款 pow2 工具族**（钳位值差 9 vs 0x40·倍率域 1..9）；caller＝E8 恰 2 {0x6f18434d（0x6f184 域另一宿主）/0x6f184770（FUN_6f184750 倍率站）}＝扩容/倍率域双宿主。
2. **E2 FUN_6f180060 own-body＝desc 族另一宿主** extent [0x6f180060,0x6f180xxx)＝**mov eax,0xffff0 缺省容量字面→cmove edi,eax 缺省门**（[ebx+4] 零→0xffff0＝1048560）＋**FUN_6f04d4f0 池分配既档族**（E-0250e join）＋[esi+0x10]/[esi+0x14] 容量/用量门→[esi+0x14]=[ecx+1] 用量写站→call FUN_6f184750（0x6f1800ae 站复钉）＝desc 族（CEventTimer 池）宿主 own-body extent 补钉；caller＝E8 恰 1＝0x6f181727。

## 定谳

①pow2 倍率体 own-body（EV3 pow2 族同款·钳位差 9 vs 0x40）＝R479 沿留①闭合；②desc 族另一宿主 own-body extent 补钉（0xffff0 缺省容量）＝R479 沿留②闭合。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev9.py`：**22 PASS / 0 FAIL**。
- `--write` 双跑同哈希 sha256 `bf2945dbb6e4e22beb57367a3ca9f3cdcfd6705684b9ba75cc6204acdfd60602`（摘要 647B 纯 LF）；`--check` PASS 22 FAIL 0。
- 自检红两轮全自身面（第一轮＝caller 恰 1→恰 2＝0x6f18434d 另一宿主补录；第二轮＝摘要叙述「恰 1」与 E1 机器读数恰 2 不一致勘正换哈希）。机器读数为准钉值零改动。
- 纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- fetch 后 HEAD=origin/main＝台账末节现读 **R479**＝本窗取 **R480** 零撞号。
- crates/ 零触碰；e0333.md 零触碰；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0328.md（增补九节·盘面 w/lf 直追加）＋battle 台账 R480 节＋docs/tracks/tr-battle.md（前沿行 R480 置顶）＋evidence/parsers/probe_e0328_cinegate_ev9.py＋evidence/summaries/e0328-cinegate-ev9.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev9/ 不入仓。
