# BATTLE-TWEEN-EV 任务记录（battle 台账 R459，2026-12-17）

## 目标

续棒令第五刀（R458 落库 94393a2b 后自任接续）：battle 台账末节 R458 沿留①③＝**FUN_6f10c8c0 剩余值推进/设置核全形（勘正 R457/R458「时长装载/写核」记法）＋FUN_6f1012b0 借出体全形**。纯取证零码零 REA job（零桥 capstone PE 直读）。

## 对账与取号

- fetch 后 HEAD=origin/main=1d63d781（battle 台账末节仍 R458）＝**取号 R459 零撞号**。
- 查库先行：FUN_6f10c8c0 全库零在档＝空洞成立；FUN_6f1012b0 体级全形零在档（通路引用多处）＝空洞补证；软减核 FUN_6f0528b0/FUN_6f0529d0 在档（e0213 §⑥）＝引用不重证。

## 定谳要点（详 docs/evidence/e0213.md 增补四节）

1. **勘正**：FUN_6f10c8c0 非「时长写/时长装载」而是 **tween 剩余值推进/设置核**（R457「时长装载」/R458「时长写核」记法以本节为准·FUN_6f0467d0 注册侧不变·原文不回改）。
2. **FUN_6f10c8c0 全形**＝[0x6f10c8c0,0x6f10c973) 179B·三出口 ret 0xc＝`[esi+0x58]` 当前剩余值槽五臂：臂1 域句柄 [esi+0x1c]==0→直写；臂2 p2!=0→直写；臂3 p3!=0→直写；臂4 阈值门（时长或当前值≥[0x6fb59478] comiss jae 双站）→直写＋**FUN_6f10c440(ecx=esi,&第二参) tween 注册站**；臂5 小值域→**软减推进链 FUN_6f0528b0([域+0xc]+0x40 项,时长)＋FUN_6f0528b0([esi+0x58],结果)＋FUN_6f0529d0**——语义＝每 tick 剩余值软减步长·阈值上域外直写＋注册。
3. **FUN_6f1012b0 借出体全形**＝[0x6f1012b0,0x6f1012e9) 34B·ret 4＝单例 [0x6fbc5fb0]→[+0x10](ecx=请求块,edx=0) 创建→esi!=0→vt+0xc(实例,请求块) 初始化一；[ebp+8]!=0→vt+0x44(实例,请求块) 初始化二＝请求块布局 callee 面沿留。

## 消费契约

相机滚动域产品对拍：FUN_6f10c8c0＝tween 推进核（非时长写）——产品侧若需对拍剩余值推进语义，软减核＝FUN_6f0528b0（在档·§⑥）；阈值常量 [0x6fb59478] 数值域＝运行期按需。

## 未决项

FUN_6f10c440 tween 注册站体级＝同域按需；步长源与阈值常量数值域＝运行期/按需；FUN_6f1012b0 vt+0xc/0x44 callee 面＝深链窗按需；FUN_6f0d2370 体级＝R453/R455 沿留③原样；R346⑨b/c 运行期件原样。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。新增件：evidence/parsers/probe_battle_tween_ev.py、evidence/summaries/battle-tween-ev.txt、.zcode/plans/battle-tween-ev-20261217.md（本件）。共享档增量（BLOBFILE 自 HEAD blob 1d63d781 纯 LF·显式 --base）：docs/evidence/e0213.md（增补四·+10 行）、.zcode/plans/battle-parity-ledger.md（R459 节·+8 行）、docs/tracks/tr-battle.md（R459 前沿行置顶·+1 行）。工作件留 .local/battle-settleval-ev/ 不入仓。

## 验证结果（实际输出）

- 探针：`python -I evidence/parsers/probe_battle_tween_ev.py` → **TOTAL 14 checks: 14 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `1484cbe1d561556d093f5fcc0b444b2314e415e915d2871de677d7b3e5678c2c`。
- 自检红一轮 2 笔全自身检查式缺陷（extent 窗 ret 三字节跨窗复发/检查式定义顺序 NameError）逐笔修正，机器读数为准，钉值零改动。
- cargo 面不适用（纯取证零 crates）；全量未跑（多窗口令）。
- 行尾守恒：三共享档 BLOBFILE 纯 LF 增量（+10/+8/+1），UTF-8 合法＋尾字节完整，显式 --base，提交前重 fetch。
