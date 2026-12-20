# 任务记录：BATTLE-CALLEE72-EV（battle 台账 R627·续棒第 2 次·纯取证零码）

日期：2026-12-21。窗型：battle 线取证窗续棒第 2 次（调度续棒令·GLM-5.3-Flash）。前刀＝本窗 BATTLE-NEWHOST9-EV（R624）＋BATTLE-HOST40-EV（R626）。

## 目标

R626 节沿留移交①兑现＝新登记出站 callee 72 枚 own-body 逐句展开（extent R626 已钉→SEQ/census/机械解展开）；余力②兑现＝纯 slot 表驱动宿主 21 件 vtable slot 归属全表（e0247 COL@[-4] 回扫配方）。零桥 capstone＋PE 直读，零新 REA job，零 crates。

## 开工对账

- 开工 fetch HEAD==origin/main==0e2bb8687（无新笔＝DOMHOST4 R625 仍在途未落库）。
- R625 号位＝DOMHOST4 保号（台账档零节如实注记不代补）；本刀取 **R627**（「## R627」台账/tr-battle 前沿行/e0335 增补名/EVIDENCE token/git log 五处零占用）。
- 件名谱 callee72 零占用。Game.dll sha256 e04d1716…0c3a 动前实跑一致；sentinel clean。
- 查库（python os.walk 逐文件字节检索）：72 靶 own-body SEQ 机读层全库零在档（R626 落库后零消费命中）＝空洞全部成立。

## R626 沿留真身逐字对合

调度令余力写「21 件」＝e0335 HOST40-EV 注记沿留尾段真身「21 件」一致 ✓ 零转写偏差。**勘正发现**：HOST40-EV 面二行「恰 21 件 {硬编码 22 地址清单}」自相矛盾实锤——机读公式名单恰 21 件、硬编码清单多列 0x6f563d20（其 census E8=1＝E8 直调形非 slot 表驱动·R626 PIN 机读）＝本刀 R627 节落勘正段（原文不回改·勘正指针随本节·21 件以本刀探针 S7 slot_hosts 机读名单为准）；R626 收班简报会话外手写「22/16/2」同源手抄错一并勘正（机读真值 21/28/5·分类式含交叉计数非互斥如实）。

## 实现范围（落档不落码）

- 72 靶 extent 复钉 join：全字段对 R626 PIN out2 live join 72/72 True 零漂移。
- 72 枚 own-body：SEQ 合计 3381 条；E8 大站面共享小函数域（0x6f53b860 E8 恰 22/0x6f471600 E8 恰 21/0x6f235360 E8 恰 20/0x6f512980 E8 恰 14/0x6f46f2d0·0x6f326b60 E8 恰 13 等）＝极小体纯转发形 3 件（0x6f10bd40/0x6f4f7ac0/0x6f4f7b70/0x6f53b860 各 4–6B）＝dw 多站 vtable 表成员（0x6f6a10d0 .rdata 恰 71 站大表共享体/0x6f415850 .rdata 14 站/0x6f413110 .rdata 6 站）。
- 余力② 21 宿主 vtable slot 归属全表（COL@[-4] sig=0 回扫→TD+8 内联类名机读·e0247 配方）＝21/21 宿主全站 named：CAbilityQueue/CAbilityAwaken/CAbilityRevive 三族同 slot 镜像（s112/s113/s156/s166/s190/s206/s207/s211）＋0x6f52f3e0 十四站全 slot257 跨 14 类（CAbilityMorph/CAbilityChemicalRage/CAbilityBearForm/CAbilityBurrow 等＝R622 face五 slot208/209 多类共享同谱形）＋工厂/特效/buff 域（CAbilityFactory/CABuffFactory/CEffectFlameStrikeTwo slot3·CBuffDoom s207·CBuffEntanglingRoots s213）＝类名＝RTTI 名串机读事实非域词发明（slot 槽业务语义归域词窗沿留）。
- 三级出站 callee 归容：72 体去重 120 枚＝docs 零命中新登记面恰 33 枚 extent 本刀新钉（登记不展开）＋前刀已钉 join 60 枚＋既档命中引用即闭。

## 未决项（沿留移交·R628 起）

①三级新登记 callee 33 枚 own-body 逐句＝②vtable slot 槽业务语义＝域词窗沿留＝③R622③④⑤＋R623①–④＋R624③④＋R626③④承原样。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_e0335_callee72_ev.py（316022B 纯 LF sha fd96aff9…）：`--write` 双跑同哈希 0afaa165c5eb9429c463c4cbd0dd3a2a58f3eac4ff541a6a405064ec3ad4fdec＝**13/13 SELF-CHECK ALL PASS**；`--check` 复跑 14/14（含摘要哈希对拍）。摘要 evidence/summaries/e0335-callee72-ev.txt 13878B 纯 LF。PIN 自 Game.dll 机械读数＋R626 PIN 机读提取（builder .local/callee72-ev-r627/ 不入仓）。生成期检查侧红两笔（勘正行缺引号括号/S4 锚集同构）全检查侧修正零机器读数改动。
- evidence_index_format 隔离树：见补记（跑后回填）。
- 全量未跑（多窗口令）。

## 验证结果补记（隔离树实测）

- 隔离树 git -c core.autocrlf=false archive HEAD（0e2bb8687）＋本窗六件 overlay·独立 target；`cargo test --workspace --test evidence_index_format`＝**6 passed 0 failed**；跑前跑后 docs 四档 sha256 对拍全等。

## 账目（本窗文件）

- docs/evidence/e0335.md：增补 CALLEE72-EV 节（含勘正段·BLOBFILE 尾追加·blob sha d7f9db72…）。
- .zcode/plans/battle-parity-ledger.md：R627 节（blob sha 6f6fa50a…）。
- docs/tracks/tr-battle.md：前沿 R627 行置顶（动态锚第一条前沿行 1:1 前插·行数 +1·blob sha 4a853c6e…）。
- docs/EVIDENCE.md：E-0335 行增补列尾 token「；CALLEE72（R627）」＝格 128→143≤160·段全≤50·恰一行差恰一格差断言·CR 守恒（blob sha ab5bb363…）。注：上刀 HOST40 token 落库形态无尾随空格（本刀构造时 tok_new 丢尾空格＝上刀源码实录·非他窗改动），本刀锚改用「；HOST40（R626）|」定界形适配。
- evidence/parsers/probe_e0335_callee72_ev.py＋evidence/summaries/e0335-callee72-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录本档。crates 零触碰。工作件留 .local/callee72-ev-r627/ 不入仓。
- 提交基＝0e2bb86873dfaca773d5fd9843b007254b93c051（落库前 fetch 重核·CAS-FAIL 换基重放）。
