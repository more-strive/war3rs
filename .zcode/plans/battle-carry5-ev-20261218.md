# BATTLE-CARRY5-EV 任务记录（battle 台账 R535·2026-12-18·本会话第 1 次续棒）

## 目标

battle 线取证窗续棒（承 R534）。面路由＝R534 节沿留移交第一未闭件①「bit20 域第二写对 {0x6f89fde9/0x6f89fdf7} 宿主语义（0x6f89f 带·AI 域按需）」闭合。纯取证零码：零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates；全量未跑（多窗口令）。

## 对账与取号

- 开工 fetch（TLS 瞬态重试通）：HEAD==origin/main==cec36a15（基点 589bb3da→cec36a15 三笔前移＝MENU-COCFIRE 续棒二 R472＋TERRAIN-CLIFF-DECOR 诊断＋E-0246 索引行订正·与本窗三共享档零交集＝blob 免重建）。
- 台账真身末节现读 R534＝R535 零占＝取 R535。
- 基准哈希：Game.dll sha256 e04d1716…0c3a 动前实跑一致。
- 他窗在途件零触碰（MENU-KEYNAME-EV 留盘伪影件名 mangled 零触碰；BATTLE-GTLNOTE-W 写码窗域零交集——本窗零 crates）。

## 证据 ID 与查库

- 查库先行：0x6f89fde9/0x6f89fdf7 两站全库零在档＝空洞成立。
- bit20 既档面＝e0330:169（FUN_6f89e780 AI 运行门·[world 0x6fbe4238+0x3e0]!=0 时 or 0x100000·读 !(bit20)·A11 阻断语境）——写方活形零重证 join。
- 0x89f 带既档点名：AddProduce @0x6f89fea0（e0330:83）＝微体带尾 join；字段域既档：+0x2a0 alliance_target（e0330:56）/+0x2ac Attack captain（:57）/+0x2e8 enemy_base_searching（:59）/+0x308/30c 敌基地扫描距离（:174）。

## 定谳（四面·详见 e0278.md 增补注记五）

1. **FUN_6f89fde0 own-body 全转录** [0x6f89fde0,0x6f89fe05) 37B/10 条＝bit20（0x100000）thiscall 直传型开关 setter（arg≠0 or／arg==0 and 0xffefffff·双出口无缝续体·第一 ret 假界形态）＝与 FUN_6f8944e0（bit8·R534③）逐条 mnemonic/size 序列恒等（结构性同构·仅 imm 位值异）。
2. **caller 三通道零引用＝死码候选（带界）**＝E8 恰 0/E9 恰 0＋全节 dword 恰 0＝0x894 直传型同构族第二例。
3. **bit20 写方谱全闭**＝or 0x100000 恰 2 {0x6f89e78e 活形＝运行门内·e0330:169 join／0x6f89fde9 死码候选}＋and 0xffefffff 恰 1 {死码候选内}＝**活形逐位清位通道全库零**。
4. **CCompAI ctor 定谳（自检红带出的新面）**＝0x6f8969d0 [0x6f8969d0,0x6f896ef6) 1318B/175 条 SEH 体＝**CCompAI 构造体**（RTTI 全名走查钉：vt 0x6fa6a57c−4→COL sig0→TD→TD+8='.?AVCCompAI@@'·基类 vt 0x6f950bd0='.?AVCAgent@@' 链·域称谓 CAiPlayer/'AI-1' 构造体）＝0x6f896df1 mov [edi+0x2d0],0 构造期清零真源＝**R534④「CAiPlayer::Init＝初值站宿主」叙事精化**（构造期清零真源在 ctor；Init 的 mov 0/or 0x80181 为初始化路径二次写·历史节原文不回改本节正引）＝bit20 静态生命周期闭＝ctor 清零→Init 二次清零＋slot 条件 or 0x80181→运行门一次性置位→逐位谱上无清除站＝一次性旗（运行期整 dword 覆写未证沿留）。

## 资源/REA 依赖

零 REA job（零桥 capstone＋PE 直读）；源数据＝Game.dll 真字节；工具＝capstone（python -I）。

## 实现范围

- 新件：evidence/parsers/probe_battle_carry5_ev.py、evidence/summaries/battle-carry5-ev.txt（4233B 纯 LF）、.zcode/plans/battle-carry5-ev-20261218.md（本记录）。
- 共享档增量（BLOBFILE 自 HEAD 真身 cec36a15·纯 LF 守恒·显式 --base）：e0278.md 增补注记五、台账 R535 节、tr-battle 前沿行 R535 置顶（动态锚「已取证（battle R534」1:1 前插）。
- crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；工作件留 .local/battle-carry4-ev/ 不入仓。

## 验证结果

- probe_battle_carry5_ev.py：**38/38 SELF-CHECK ALL PASS**。--write 双跑＋--check 复跑同哈希 sha256 320d92ec7899c4edb8f6db936b594d0ccfe83479b0b7750bbe67446887fed166（4233 字节纯 LF）。
- 自检红两笔＝全自身面机器读数为准修正：①AI 带 C7 形站实读恰 2 非恰 1（漏 0x6f896df1＝由此带出 CCompAI ctor 定谳·修正型自检红）②同构对拍误含 op_str（je 目标址必然异·改 mnemonic/size 序列对拍）。
- blob 构造脚本一笔红＝锚字节串 str.encode 双重编码（应 bytes 字面量）·自修。
- 纯取证零码＝cargo 门不适用；全量未跑（多窗口令）。

## 未决项（沿留移交 R536 起）

1. 0x89f 微体带（0x6f89fe10-0x6f89fe95 bit0/CAiCaptain+0x6c 微原语群）＋CCompAI ctor own-body 逐句＝AI 域窗按需。
2. FUN_6f8a4580 体级／FUN_6f675d20 体级／FUN_6f5f2f40 caller 面／FUN_6f633860 体级／FUN_6f677ef0 余六 caller 宿主（R533②–⑥承转原样）。
3. 链关支 ai=0 可达性（运行期面·禁自取）。
4. R529 沿留②–⑤原样。
5. bit20 运行期整 dword 覆写可能性（静态未证·如实登记）。
