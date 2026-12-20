# 任务记录：BATTLE-NEWHOST9-EV（battle 台账 R624·纯取证零码）

日期：2026-12-20。窗型：battle 线取证窗（调度派工新窗·GLM-5.3-Flash）。工作区 D:\code\GameCode\war3rs，分支 main。

## 目标

R622 节沿留移交①兑现＝新登记面 9 枚（0x6f247c30/0x6f358c90/0x6f3dcbd0/0x6f3e9a00/0x6f3fc700/0x6f4053a0/0x6f40bfe0/0x6f41d620/0x6f46f270）own-body 逐句取证；收口后余力并沿留②＝体④岛后小体 0x6f408580 own-body 定谳＋尾跳靶 0x6f6bb960 own-body。零桥 capstone＋PE 直读，零新 REA job，零 crates。

## 开工对账

- 开工 fetch HEAD==origin/main==fc8297169（调度基点一致）。
- 台账末节现读 R623（DOMAINW 953ae16dd 后一节）；R622 节沿留移交清单真身逐字对合＝「①新登记面 9 枚 own-body 逐句②体④岛后小体 0x6f408580 own-body 定谳+尾跳靶 0x6f6bb960 own-body③虚调站 22 站宿主 vtable 全表④'Amic' tag/0x2b0 界域域词窗承原样⑤承原样」＝任务书面与真身一致，零转写偏差。
- R623 节沿留④明文「R622 沿留①–⑤承原样」＝本面仍归本窗；R622③④⑤与 R623①–④按令不取。
- 取号核：「## R624」台账/tr-battle 前沿行/e0335 增补名/EVIDENCE token/git log 五处零占用；件名谱 newhost9 零占用。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致；sentinel clean。

## 证据 ID 与依赖

- E-0335（docs/evidence/e0335.md）BIG4SEQ-EV 增补（R622·953ae16dd）：9 枚 callee_heads/known bodies/缝合 SEQ/stub 站/body③ slot7＋RAII 站＝探针 PIN 机读提取（evidence/parsers/probe_battle_big4seq_ev.py），零手抄。
- E-0335 DOMAINW-EV 增补（R623·fc8297169）：0x6f34f3a0/0x6f34e190/0x6f3e4860 join＝probe_e0335_domainw_ev.py PIN 机读提取。
- E-0247：0x6f6bb960 notify 门既档（0xd019f→vt+0x9c∪0xd01c4→FUN_6f0434f0+vt+0x5c；三 .rdata 位 vtable slot3；RTTI CEffectImage/CEffectImagePos/CEffectImageFogged）＋e0336:191 接收端 cmp 站。
- E-0256-d：0x6f247c30 伪码既档（evidence/parsers/_dump/e0256-d/0x6f247c30.c）。
- crates 只读 join：death_guard.rs 消费注释 0x6f3c64c0（零触碰）。

## 实现范围（落档不落码）

- 11 靶 extent 复钉＋全 SEQ（9 枚 head8 对 R622 PIN live join 零漂移；0x6f408580 58B/21 ret+cc(6) sha 89cc29e9…；0x6f6bb960 74B/29 ret+cc(6) sha 64e39d47…新钉）。
- census 三通道 E8/E9/dw：0x6f247c30 E8=22/0x6f358c90 E8=2/0x6f3dcbd0 E8=2/0x6f3e9a00 E8=1/0x6f3fc700 E8=1/0x6f4053a0 E8=1/0x6f40bfe0 E8=6/0x6f41d620 E8=1/0x6f46f270 E8=12/0x6f408580 E8=E9=0＋dw .rdata 2 站/0x6f6bb960 E8=1＋E9=3＋dw .rdata 3 站（＝e0247 slot3 位 join）。
- 52 站窗宿主归容（最外覆盖 PROLOGUE walk＋known 体包含优先＋cc-pad 回退通道〔0x6f400749→0x6f400710 103B/40 非三形头实锤〕）＝40 新宿主 extent 级登记；prev_insn 全由宿主线性 SEQ 取前驱（站址反扫 iretd/retf/into 错位解码伪影根除）。
- 逐枚机械解（域词不猜）：纯索引取取器/单例门转发/双塔 ÷10 校验返回码 {8,9}/SEH＋RAII＋0xd01b5 注册/孪生清理转发对（尾跳双靶 140B/51 孪生）/'lga+' 门数组分发/同模板族无 id 注册变体/[+0x1e8] 空门转发/三态 id 门 {0xd01b4/0xd01b5/缺省}/notify 门 {0xd019f/0xd01c4}。
- 出站 callee docs 全库 grep 归容：docs 零命中新登记面 11 枚 extent 级登记不展开（0x6f045e90/0x6f0461f0/0x6f046470/0x6f34f1a0/0x6f3fb230/0x6f404910/0x6f40c050/0x6f66b260/0x6f65aa20/0x6f405800/0x6f405770）；调用面栈形 ret N 与 push 数逐对平衡。
- 勘误候选登记：R622 摘要 face五「邻接小体 head8 558bec8b45…」与机器读数 558bec8b55088b42 前缀差一格（45 vs 55）＝其 PIN SEQ 与叙事机器读数自洽＝摘要文本笔误候选，不回改（归 R622 摘要归属窗裁定）。

## 未决项（沿留移交·R625 起）

①40 新宿主 own-body 逐句＝②新登记出站 callee 11 枚 own-body 逐句＝③0x6f408580/0x6f6bb960 五 .rdata 位 vtable 全表归属（R622 沿留③同域承原样）＝④域词面（+0x2b4/+0x1e8/+0x164/0xd01b4/0xd01b5/0xd019f/0xd01c4 等 id 与域语义）＝⑤R622 沿留③④⑤＋R623 沿留①–④承原样。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_e0335_newhost9_ev.py：`--write` 双跑＋`--check` 复跑＝**230/230 SELF-CHECK ALL PASS（0 FAIL）**，--check 含摘要哈希对拍 231/231；--write 双跑同哈希 sha256 1651419ac33ba4355a8eb6634802cae09b5cfbd4eaaa79575faa4819fa8a8cab；摘要 evidence/summaries/e0335-newhost9-ev.txt 17651B 纯 LF；探针 sha256 0a23d378ee9629402c597c8bb6a7bbe00f70af10626b978facdac7705d085d80 92746B 纯 LF。PIN 全量自 Game.dll 机械读数注入（builder .local/newhost9-ev-r624/：recon1–3→facts.json→gen_probe.py→pin.json→tmpl_head/tmpl_body→gen2.py）＋join 值自 R622/R623 探针 PIN 机读提取，零手抄。生成期检查侧红五笔（host_sites 结构形/diff_pairs 配对形/hex(str) 形/anchor null/RAII 寄存器差两处）全检查侧修正，机器读数零改动。
- evidence_index_format 隔离树：见下节补记（跑后回填）。
- 全量未跑（多窗口令）。纯取证零码刀无 cargo 行为面；触及 docs/EVIDENCE.md 故加跑 evidence_index_format（隔离树）。

## 验证结果补记（隔离树实测）

- 隔离树 git -c core.autocrlf=false archive HEAD（fc8297169）＋本窗六件 overlay（四 blob＋探针＋摘要）·独立 CARGO_TARGET_DIR=.local/newhost9-ev-r624/isotarget；`cargo test --workspace --test evidence_index_format`＝**6 passed 0 failed**；跑前跑后 docs 四档 sha256 对拍全等（测试只读）。

## 账目（本窗文件）

- docs/evidence/e0335.md：增补 NEWHOST9-EV 节（BLOBFILE 自 HEAD blob 纯 LF 尾追加·DOMAINW 节在基零触碰·blob sha 1f10ae4b…）。
- .zcode/plans/battle-parity-ledger.md：R624 节（同款·R623 节在基零触碰·blob sha 4d0e5f8f…）。
- docs/tracks/tr-battle.md：前沿 R624 行置顶（动态锚第一条前沿行〔R623 行〕1:1 前插·行数 435→436·blob sha 900bab17…）。
- docs/EVIDENCE.md：E-0335 行增补列尾 token「；NEWHOST9（R624）」（格 144→159≤160·段全≤50·行级字节替换·该行 CRLF 终止保留·CR 总数守恒 397·恰一行差恰一格差断言·blob sha ae1fe59e…）。
- evidence/parsers/probe_e0335_newhost9_ev.py＋evidence/summaries/e0335-newhost9-ev.txt 两新件（PATH=blobfile 等号形）。
- 任务记录本档（工作树形）。crates 其余零触碰。工作件留 .local/newhost9-ev-r624/（recon1–3·facts·pin·gen_probe·tmpl×2·gen2·build_docs·blob×4·iso 树/target/日志）不入仓。
- 盘面他窗在途件（M probe_render_sdbhost20_ev.py/M audio-hitcc-ev.txt/M render-sdbhost20-ev.txt/?? .local_q2sub_ledger_tail.txt）零触碰零卷入。

## 班中基点

开工基点 fc8297169＝提交时点现读核（落库前 fetch 重核，CAS-FAIL 按配方换基重放）。

## 勘正笔（2026-12-20 班末追续）

- 提交消息与上节补记中「git -c core.autocrlf=false archive HEAD fc8297169 隔离树」系笔误：隔离树 archive 实跑时本机 HEAD 已为 4a3aec380（班中姊妹窗 AUDIO-E2B0SEQ-EV 本地落库先于 build_docs——实据＝首次 build_docs 的 evidence 旧基 blob 123483B＝4a3aec380 基长度，fc8297169 基为 123502B）。对证据效力零影响：e0335/ledger/tr-battle 三档在两基间字节零漂移（已机械核），EVIDENCE.md 两基差仅 E-0291 行（音频窗瘦身），非格式测试对象。复现隔离树验证时按 4a3aec380 archive 即可。
- 班中基点对账修正：本窗实际提交基＝4a3aec380（非开工基 fc8297169）；blob_evidence 首建即在新基（blob 旧基哈希反推实证），非事后重建。
