# BATTLE-THETA2-EV 任务记录（battle 台账 R457，2026-12-17）

## 目标

续棒令第三刀（R456 落库 24d5d96e 后自任接续）：battle 台账末节 R456 沿留①＝**axis 弧度角装配源取证**（键盘臂站宿主体 axis 实参来源）。纯取证零码零 REA job（零桥 capstone PE 直读）。

## 对账与取号

- fetch 后 HEAD=origin/main=c0f0e588（battle 台账末节仍 R456）＝**取号 R457 零撞号**。
- 查库先行：R339 增补② FUN_6f342730 297B 体级在档（e0213 §②·双轴原语调用形字面 {0,1}）＋R346③ 键盘臂四站址在档＝引用不重证；空洞＝四站 call 形字节细读对合＋FUN_6f03e6e0/FUN_6f0466d0 两体全形（R346⑥ 对 FUN_6f03e6e0 只在档初值面）。

## 定谳要点（详 docs/evidence/e0213.md 增补二节）

1. **键盘臂四站 call 形**＝0x204→push 4／0x205→push 1／0x206→push 8／0x207→push 2（0x207 站第五参 push eax=0）＋pressed=ebx＋speed=[cam+0x500] 栈参覆写——**装配层只传 dir/pressed/speed/0，axis 由 FUN_6f342730 内部字面 0/1 分派产生＝axis∈{0,1} 二值**。
2. **勘正（R456 定谳③收窄）**：「引擎 axis 是弧度角域」表述过强——维持 θ=axis 原值作弧度（字节级）；收窄 axis 值域＝{0,1}＝**θ∈{0,1 弧度} 二值域**；axis=0→sin 分量恒零/cos=−v 非零；axis=1→sin≈0.8415v/cos≈0.5403v；θ 二值域 sin/cos 真值＝确定数学常量（R346⑨b 残余必要性只剩速度因子与偏置运行期值）；产品「轴语义分量显式承载」决策正当性维持。R456 增补③句以本节为准原文不回改。
3. **FUN_6f03e6e0 118B 全形**（[0x6f03e6e0,0x6f03e756)·ret 0x10）＝vt+0x14 上下文→Ordinal_401(0x10,0x6f9529d8,0xc7) 分配→初值 [0]=vt/[+4]=0/[+8]=-1/[+0xc]=-1→p2/p3/p4 透传 FUN_6f0466d0→out+引用。
4. **FUN_6f0466d0 114B 全形**（[0x6f0466d0,0x6f046742)·ret 0x14）＝p3 经 FUN_6f037350 tag 解析＝**p2/p3 为 AGILE 槽址引用面**→符号位×2→FUN_6f0464f0 施加核→p4==DAT→时长缺省 [0x6fb59730]（cmovne lafh 惯式）→FUN_6f0467f0 登记（与 R456 清槽臂同函数双用）。
5. **登记观察未决（不猜）**：FUN_6f347970 传栈 float 暂存址 vs FUN_6f0466d0 按 AGILE 槽址解析 p3 的张力＝float 位型过 tag 门行为归 MovementModifier 深链窗/运行期他机。

## 消费契约

产品 key_scroll 若后续要做引擎式 θ 对拍：θ∈{0,1 弧度} 二值域＋真值常量（sin(1.0)≈0.8415/cos(1.0)≈0.5403）已静态可算；产品「轴语义分量显式承载」维持。

## 未决项

FUN_6f0464f0 施加核体级＝MovementModifier 深链窗按需；FUN_6f0467d0 时长装载＝同域按需；p2/p3 槽址张力＝运行期他机/深链窗；FUN_6f0d2370 体级＝R453/R455 沿留③原样。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。新增件：evidence/parsers/probe_battle_theta2_ev.py、evidence/summaries/battle-theta2-ev.txt、.zcode/plans/battle-theta2-ev-20261217.md（本件）。共享档增量（BLOBFILE 自 HEAD blob c0f0e588 纯 LF·显式 --base）：docs/evidence/e0213.md（增补二·+11 行）、.zcode/plans/battle-parity-ledger.md（R457 节·+8 行）、docs/tracks/tr-battle.md（R457 前沿行置顶·+1 行）。工作件留 .local/battle-settleval-ev/（recon_kb/build_blobs4）不入仓。

## 验证结果（实际输出）

- 探针：`python -I evidence/parsers/probe_battle_theta2_ev.py` → **TOTAL 22 checks: 22 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `5d0769f1941800d3e09c8869b1f5ece2c166fcefc875480354846e66fa09344f`。
- 自检红一轮 2 笔全自身检查式缺陷（extent 窗 ret 三字节跨窗/e0213 盘面陈旧基误读→改 HEAD blob 权威面读）逐笔修正，机器读数为准，钉值零改动。
- cargo 面不适用（纯取证零 crates）；全量未跑（多窗口令）。
- 行尾守恒：三共享档 BLOBFILE 纯 LF 增量（+11/+8/+1），UTF-8 合法＋尾字节完整，显式 --base，提交前重 fetch。
