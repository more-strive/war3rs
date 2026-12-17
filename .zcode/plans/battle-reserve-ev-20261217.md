# BATTLE-RESERVE-EV 任务记录（battle 台账 R466，2026-12-17）

## 目标

续棒令第十一刀（R465 落库 0ec9a121 后自任接续）：battle 台账末节 R465 沿留①＝**FUN_6f1a7430 缓冲区 reserve/commit 双制管理核全形**（精化 R465「realloc 候选」记法）。纯取证零码零 REA job（零桥 capstone PE 直读）。

## 对账与取号

- fetch 后 HEAD=origin/main=b8cf8c48（battle 台账末节仍 R465）＝**取号 R466 零撞号**。
- 查库先行：FUN_6f1a7430 全库零在档＝空洞成立；FUN_6f120628 分配原语（R463 增补八）＋FUN_6f1205ce 释放站（R459 增补三 §E1）在档＝引用不重证。

## 定谳要点（详 docs/evidence/e0213.md 增补十节）

**FUN_6f1a7430 [0x6f1a7430,0x6f1a74cc) 156B·ret 8＝缓冲区 reserve/commit 双制管理核（精化 R465「realloc 候选」记法——reserve 量/commit 量分离的双参缓冲管理）**＝缓冲描述四域 [esi+4] 提交基址/[esi+8] 保留尾/[esi+0xc] 提交尾址/[esi+0x10] 保留量：保留量==新总量→尾段免操作；新总量==0→释放支 FUN_6f1205ce＋[esi+4]=−1；非零→扩容支 FUN_6f1a7410/FUN_6f1a73f0 对（页对齐）→[esi+4]==−1→FUN_6f120628 首分/否则 FUN_6f12062e 重分配（新 callee）→[esi+4]=新基址；尾段三写＋**p2==0→FUN_6f1a75c0(提交基址,0,保留量)＝新区域 memset 清零**（新 callee 沿留）→eax=1。**调用形对合＝FUN_6f032d80（R465 §E1）传 (请求块,新容量字节)＝请求块缓冲 reserve 扩容**。

## 未决项

FUN_6f1a7410/FUN_6f1a73f0 页对齐对与 FUN_6f12062e 重分配体＝深链窗按需；FUN_6f1a75c0 memset 包装候选体＝按需；FUN_6f0d2370 体级＝R453/R455 沿留③原样；R346⑨b/c 运行期件原样。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。新增件：evidence/parsers/probe_battle_reserve_ev.py、evidence/summaries/battle-reserve-ev.txt、.zcode/plans/battle-reserve-ev-20261217.md（本件）。共享档增量（BLOBFILE 自 HEAD blob b8cf8c48 纯 LF·显式 --base）：docs/evidence/e0213.md（增补十·+9 行）、.zcode/plans/battle-parity-ledger.md（R466 节·+8 行）、docs/tracks/tr-battle.md（R466 前沿行置顶·+1 行）。工作件留 .local/battle-settleval-ev/ 不入仓。

## 验证结果（实际输出）

- 探针：`python -I evidence/parsers/probe_battle_reserve_ev.py` → **TOTAL 13 checks: 13 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `d4cec2a0f30dd264e9a6dd8f379f2d25dc624ab4fbf11d4740cdcd42da1ee6a1`。
- 自检红一轮 1 笔自身检查式缺陷（辅助函数定义顺序 NameError）修正，机器读数为准，钉值零改动。
- cargo 面不适用（纯取证零 crates）；全量未跑（多窗口令）。
- 行尾守恒：三共享档 BLOBFILE 纯 LF 增量（+9/+8/+1），UTF-8 合法＋尾字节完整，显式 --base，提交前重 fetch。
