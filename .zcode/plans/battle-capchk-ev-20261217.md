# BATTLE-CAPCHK-EV 任务记录（battle 台账 R465，2026-12-17）

## 目标

续棒令第十刀（R464 姊妹写码窗落库后自任接续）：battle 台账末节 R463 沿留①②＝**FUN_6f032d80 容量检查/扩容触发核全形＋FUN_6f7716ba memset 导入桩销案**（tween 池容量核静态面）。纯取证零码零 REA job（零桥 capstone PE 直读）。

## 对账与取号

- fetch 后 HEAD=origin/main=2a2af67c（battle 台账末节现读 R464＝姊妹写码窗已落账）＝**取号 R465 零撞号**。
- 查库先行：FUN_6f032d80 全库零在档＝空洞成立；**FUN_6f1a7430 全库零在档＝本刀新发现 callee（realloc 候选·E-0231 域沿留非在档引用）**；FUN_6f120628 在档（R463 增补八·引用不重证）。

## 定谳要点（详 docs/evidence/e0213.md 增补九节）

1. **FUN_6f032d80 [0x6f032d80,0x6f032e08) 136B·ret 8＝容量检查/扩容触发核**（ecx=池描述·p1=新节点指针可零·p2=容量增量）：p2==0→返 eax=增量+1 免扩容；容量门＝[esi+0x1c]+增量 vs [esi+0x18]（jbe→直加支）；超域→[esi+0x14]==0 返 0 扩容失败；否则 ebx=max([esi+0x14],余量+增量)→新容量字节＝([esi+0x18]+ebx)×4→**FUN_6f1a7430＝零在档新发现 callee（realloc 候选·E-0231 域沿留）**→直加支＝[esi+0x1c]+=增量＋节点指针写节点表游程→eax=1 成功。
2. **FUN_6f7716ba＝memset 导入桩销案**＝jmp [0x6f94e470]（IAT 0xb55884＝msvcrt memset 外部地址）＝「memset 体级」不存在于 Game.dll＝按需件销案（邻接 0x6f7716c0＝CRT init 段不混同）。

## 消费契约

tween 池容量核静态面：FUN_6f032d80 五域描述＋FUN_6f1a7430 realloc 候选（E-0231 域沿留）——深链消费先读本节。

## 未决项

FUN_6f1a7430 realloc 候选体级＝E-0231 域窗按需；FUN_6f032d80 直加支节点表游程语义＝深链窗按需；FUN_6f0d2370 体级＝R453/R455 沿留③原样；R346⑨b/c 运行期件原样。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。新增件：evidence/parsers/probe_battle_capchk_ev.py、evidence/summaries/battle-capchk-ev.txt、.zcode/plans/battle-capchk-ev-20261217.md（本件）。共享档增量（BLOBFILE 自 HEAD blob 2a2af67c 纯 LF·显式 --base）：docs/evidence/e0213.md（增补九·+9 行）、.zcode/plans/battle-parity-ledger.md（R465 节·+8 行）、docs/tracks/tr-battle.md（R465 前沿行置顶·+1 行）。工作件留 .local/battle-settleval-ev/ 不入仓。

## 验证结果（实际输出）

- 探针：`python -I evidence/parsers/probe_battle_capchk_ev.py` → **TOTAL 13 checks: 13 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `a403382c3ca430eef5bd34f8494ba81ac42b0ad257c8148a16b863106263d272`。
- 自检红一轮 3 笔全自身检查式缺陷（extent 窗 ret 三字节跨窗五度复发＝窗=体长+3 恒等式/xor eax,eax 站址错位 DCA→DCC/J.realloc 断言方向反转＝FUN_6f1a7430 全库零在档＝新发现 callee 非在档引用）逐笔修正，机器读数为准，钉值零改动。
- cargo 面不适用（纯取证零 crates）；全量未跑（多窗口令）。
- 行尾守恒：三共享档 BLOBFILE 纯 LF 增量（+9/+8/+1），UTF-8 合法＋尾字节完整，显式 --base，提交前重 fetch。
