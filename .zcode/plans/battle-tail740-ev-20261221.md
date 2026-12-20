# 任务记录：BATTLE-TAIL740-EV（battle 台账 R636·续棒第 9 次·纯取证零码）

日期：2026-12-21。窗型：battle 线取证窗续棒第 9 次（调度续棒令·GLM-5.3-Flash）。前刀＝本窗递归 callee 展开链 R624/R626/R627/R628/R629/R631/R632/R633/R635 九刀。

## 目标

R635 节沿留移交①兑现＝尾跳靶 0x6f6d0740 own-body 逐句展开（extent R635 PIN tail_jumps 已钉·零新钉基准）。沿留②域词面归域词窗不自取；③承原样不自取。零桥 capstone＋PE 直读，零新 REA job，零 crates。

## 转写偏差第七例登记

调度令面文「92 派生类 +0x340 覆写体（逐能力动作）与『UI 点击→触发码事件注入站』」系 E-0335 主档 L85/L134/R601 系**旧沿留转写**（该面 R601 census/R607 长体 own-body/消费注记十一已大面积闭合）。R635 沿留真身（e0335 CALLEE3-EV 注记尾段机读锚）＝「①尾跳靶 0x6f6d0740 234B/75 own-body 逐句（extent 本刀新钉·docs 零命中）」＝按 SLOT5DEEP 配方（R621 第四例/CUNITSET 第五例/FIREOBS 第六例同谱）**取真身执行**＋偏差登记随 R636 节。

## 开工对账

- 开工 fetch HEAD==origin/main==b3c48475f（后续班中又前移·blob 自落位前一刻现基重构造幂等）。班中基点连环前移＝DOMHOST3 R634＋RENDER-FAM＋DOMHOST4 R630（如落）＋RENDER-HOSTOWN25 等＝各域零触碰。
- 取号＝**R636**（R630 DOMHOST2 已落库 a4eec5642·R634 号位 DOMHOST4 保号·「## R636」台账/tr-battle 前沿行/e0335 增补名/EVIDENCE token/git log 五处零占用）。
- 件名谱 tail740 零占用。Game.dll sha256 e04d1716…0c3a 动前实跑一致；sentinel clean。
- 查库（python os.walk）：0x6f6d0740 own-body SEQ 机读层全库零在档＝空洞成立（唯二命中＝R635 CALLEE3-EV 自登记行非 own-body）。

## R635 沿留真身对合

e0335 CALLEE3-EV 注记尾段机读锚「①尾跳靶 0x6f6d0740 234B/75 own-body 逐句（extent 本刀新钉·docs 零命中）＝②域词面＝域词窗沿留＝③余项承原样」＝本刀取①·②③不自取 ✓。

## 实现范围（落档不落码）

- extent 复钉 join：全字段对 R635 PIN tail_jumps live join True 零漂移（234B/75 ret+cc(6)）。
- own-body 逐句：thiscall（ebx=ecx）＋栈参 3（ret 0xc）＋无帧 cookie 形（cookie [0x6fb6a774]·无 fs:[0] 挂链·尾 GS check）帧 0x110。段谱＝六参 Storm 串调用（0x6fa53174 串指针/0x104 缓冲/call 0x6f1205d4 既档）→[ebx+0x3c] 容器域查读（call 0x6f6de950 新面）→空支建节点（call 0x6f120694/0x6f6d4e60 新面/断言参数 0xad7·0xad8·0x6f9518fc＝R622 body③ 同谱形/0x6f1205ce 既档/0x6f120688/[edi+0x14] 写回）→汇合派发（call 0x6f6d0830 邻体新面 359B/94）→GS check call 0x6f771125（crates hotkey_clear.rs FN_GS_CHECK 单源 join·R606 既档）→ret 0xc。
- census＝**单入口尾跳体实锤**＝E8 恰 0/E9 恰 1（站 0x6f690ad1∈0x6f690ac0 thunk）＋dw 零＝零直调零 vtable＝纯 thunk 专属靶。
- 出站 callee 归容：8 枚去重＝docs 零命中恰 3 枚 extent 本刀新钉（0x6f6d4e60 156B/64·0x6f6de950 114B/50·0x6f6d0830 359B/94 邻体·登记不展开）＋既档 join（0x6f1205ce/0x6f1205d4/0x6f771125）＋docs 命中 extent 未钉面 2 枚（0x6f120688/0x6f120694·沿留）。

## 未决项（沿留移交·R637 起）

①出站新面 3 枚 own-body 逐句＝②0x6f120688/0x6f120694 extent 钉（docs 命中 extent 未钉面）＝③域词面＝域词窗沿留＝④余项承原样。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_e0335_tail740_ev.py（26173B 纯 LF sha 523e4e09…）：`--write` 双跑同哈希 fff8b908c5b8f926a4c5d68833ddbc10d6357124a3a937dc245e439e6592cf23＝**24/24 SELF-CHECK ALL PASS**；`--check` 复跑 25/25（含摘要哈希对拍）。摘要 evidence/summaries/e0335-tail740-ev.txt 4070B 纯 LF。PIN 自 Game.dll 机械读数＋R635 PIN 机读提取（builder .local/tail740-ev-r636/ 不入仓）。生成期检查侧红三笔（thunk_bodies 键缺失/seq 变量重绑定/doms 循环解包）全 builder 侧修正零机器读数改动。
- evidence_index_format 隔离树：见补记。
- 全量未跑（多窗口令）。

## 验证结果补记（隔离树实测）

- 隔离树 git -c core.autocrlf=false archive HEAD（班中现基）＋本窗六件 overlay·独立 target；`cargo test --workspace --test evidence_index_format`＝**6 passed 0 failed**；跑前跑后 docs 四档 sha256 对拍全等。

## 账目（本窗文件）

- docs/evidence/e0335.md：增补 TAIL740-EV 节（BLOBFILE 尾追加·blob sha 28eb6703…）。
- .zcode/plans/battle-parity-ledger.md：R636 节（含转写偏差第七例登记·blob sha e8622719…）。
- docs/tracks/tr-battle.md：前沿 R636 行置顶（动态锚第一条前沿行 1:1 前插·行数 +1·blob sha 70df5a65…）。
- docs/EVIDENCE.md：E-0335 行增补列＝**瘦身迁段一笔**（「HOST40（R626）」整段迁详情档＝格 153+13 超 160·承载 e0335 HOST40-EV 节头＋台账 R626 节头在档机械核）＋尾 token「；TAIL740（R636）」＝格 153→156（含班中他窗加顶后的现基形态）≤160·段全≤50·恰一行差恰一格差断言·CR 守恒（blob sha 587a1856…）。
- evidence/parsers/probe_e0335_tail740_ev.py＋evidence/summaries/e0335-tail740-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录本档。crates 零触碰。工作件留 .local/tail740-ev-r636/ 不入仓。
- 提交基＝班中现读 HEAD（落库前 fetch 重核·CAS-FAIL 换基重放·blob 幂等重跑）。
