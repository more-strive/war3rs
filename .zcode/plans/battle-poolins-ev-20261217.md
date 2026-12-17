# BATTLE-POOLINS-EV 任务记录（battle 台账 R463，2026-12-17）

## 目标

续棒令第九刀（R462 落库 cc7a1ee7 后自任接续）：battle 台账末节 R462 沿留①＝**FUN_6f04d150 自由节点池分配器＋FUN_6f0327b0 按值有序链入两体全形**（tween 池/有序链入静态面）。纯取证零码零 REA job（零桥 capstone PE 直读）。

## 对账与取号

- fetch 后 HEAD=origin/main=c7dcf3f0（battle 台账末节仍 R462·姊妹写码窗 DOTA-DEATHFLAG-W 未落账）＝**取号 R463 零撞号**。
- 查库先行：两体全库零在档＝空洞成立＝零桥 capstone 补证。

## 定谳要点（详 docs/evidence/e0213.md 增补八节）

1. **FUN_6f04d150 [0x6f04d150,0x6f04d1ec) 156B·ret 0xc＝自由节点池分配器（精化 R462「摘取」记法·摘取/扩容双支）**＝池描述五域 [esi+0]=条目尺寸/[esi+4]=容量/[esi+8]=已分配计数/[esi+0xc]=空链头/[esi+0x10]=空链头桶——扩容支（[esi+0x10]==0）容量==1→缺省 0x98 cmov／否则 [ebp+0xc]/[ebp+0x10]＝新块尺寸→**FUN_6f120628([esi]*edx+4,块地址,容量,0) 分配原语**＋链表初始化 [esi+0x10]/[esi+0xc]=新块（[esi]*edx 步长链）；摘取支（[esi+0x10]!=0）链头推进＋p1!=0→FUN_6f7716ba(edi,0,[esi]) memset 清零＋[esi+8]++→eax=edi。
2. **FUN_6f0327b0 主路 ret@0x6f032830＝按 [节点+4] 值升序有序链入（精化 R462「链入」记法）**＝前置 FUN_6f032d80(1,0) 容量检查/扩容触发（callee 沿留）→[edi+0x1c]−1≤1（计数≤2）→0x6f032841 简单链入支→否则**二分式游程**（ecx=计数/2 起点→movss [ebx+4] vs [esi+ecx*4]+4 lahf 惯式升序比较→游程搬移 [esi+edx*4]=[esi+ecx*4]→插入 [eax+edx*4]=ebx·eax=[edi+0xc] 节点表基址）——**排序键=[节点+4]＝R462 节点九域 [+4]=p3 值＝按时长/参数值升序**。

## 消费契约

tween 通道/节点静态面：FUN_6f04d150 池分配器五域描述＋FUN_6f0327b0 排序键=[节点+4]（p3 值升序）——深链消费先读本节。

## 未决项

FUN_6f032d80 容量检查/扩容触发 callee 面与 FUN_6f0327b0 简单链入支＝深链窗按需；FUN_6f7716ba memset 体＝按需；FUN_6f0d2370 体级＝R453/R455 沿留③原样；R346⑨b/c 运行期件原样。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。新增件：evidence/parsers/probe_battle_poolins_ev.py、evidence/summaries/battle-poolins-ev.txt、.zcode/plans/battle-poolins-ev-20261217.md（本件）。共享档增量（BLOBFILE 自 HEAD blob c7dcf3f0 纯 LF·显式 --base）：docs/evidence/e0213.md（增补八·+9 行）、.zcode/plans/battle-parity-ledger.md（R463 节·+8 行）、docs/tracks/tr-battle.md（R463 前沿行置顶·+1 行）。工作件留 .local/battle-settleval-ev/ 不入仓。

## 验证结果（实际输出）

- 探针：`python -I evidence/parsers/probe_battle_poolins_ev.py` → **TOTAL 17 checks: 17 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `ff988ce99dd03d35b3fa59c9c2b9b5385dac9edcb8494d92162bf3ac48ff6743`。
- 自检红一轮 2 笔全自身检查式缺陷（extent 窗 ret 三字节跨窗/lahf 站址错位 7F3→7F4）逐笔修正，机器读数为准，钉值零改动。
- cargo 面不适用（纯取证零 crates）；全量未跑（多窗口令）。
- 行尾守恒：三共享档 BLOBFILE 纯 LF 增量（+9/+8/+1），UTF-8 合法＋尾字节完整，显式 --base，提交前重 fetch。
