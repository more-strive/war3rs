# 任务记录：BATTLE-HOST40-EV（battle 台账 R626·续棒·纯取证零码）

日期：2026-12-21。窗型：battle 线取证窗续棒（调度续棒令·GLM-5.3-Flash）。工作区 D:\code\GameCode\war3rs，分支 main。前刀＝本窗 BATTLE-NEWHOST9-EV（a9e308d14＋勘正 b96839bfe·R624）。

## 目标

R624 节沿留移交①兑现＝40 新宿主 own-body 逐句展开（extent R624 已钉→SEQ/census/机械解展开）；余力②兑现＝新登记出站 callee 11 枚 own-body 逐句。零桥 capstone＋PE 直读，零新 REA job，零 crates。

## 开工对账

- 开工 fetch HEAD==origin/main==ae72010f4（较上刀两笔前移＝AUDIO-NEIGHBAND3-EV audio 轮 124＋RENDER-HOST15-EV render R282·audio/render 域与本面零交集）。
- R625 号位＝在途姊妹窗 DOMHOST4 保号（调度令明示），台账档 R625 零节零占用如实注记不代补；本刀取 **R626**（现读「## R626」台账/tr-battle 前沿行/e0335 增补名/EVIDENCE token/git log 五处零占用）。
- 件名谱 host40 零占用。Game.dll sha256 e04d1716…0c3a 动前实跑一致；sentinel clean。
- 查库（python os.walk 逐文件字节检索·grep 假阴坑规避）：51 靶 own-body SEQ 机读层全库零在档＝空洞成立；12 件多档命中逐个核命中行上下文裁定＝引用级/段级既档（0x6f3f0360 e0256 §8.2 五类落点段级/0x6f3e00c0 e0256 门条件段级/0x6f3e4a20 e0308 复活执行体段级/0x6f62e960 e0340 morph 伪码 7116B 在库/0x6f65aa20 e0250 增补二十七可见性联动段级/0x6f89ba40 e0330 CAiPlayer::GetHeroBuildTime 业务名/0x6f3dac10·0x6f3e4c50·0x6f408d70 e0294＋e0333 清单级/0x6f606560·0x6f404b90 e0340＋e0256 引用级/0x6f0461f0 e0309 call 行）＝join 零重证·SEQ 层本刀（STARTORCH-EV 同谱先例）。

## 实现范围（落档不落码）

- 51 靶 extent 复钉 join：40 宿主＋11 callee 全字段对 R624 PIN（probe_e0335_newhost9_ev.py hosts/out_callees 机读提取）51/51 True 零漂移。
- 40 宿主 own-body：SEQ 6761 条全量（含大体积 0x6f3f0360 1418B/380 与 0x6f62e960 1412B/474）；结构谱＝纯 slot 表驱动形（E8=0/E9=0/dw .rdata 恰 1 站）恰 22 件＋E8 直调形 14 件＋E9 形 2 件＋dw 多站例外 0x6f52f3e0（.rdata 恰 14 站）。
- 余力② 11 枚 callee own-body：caller 谱补全（0x6f046470 E8 恰 16/0x6f65aa20 E8 恰 11/0x6f66b260 E8 恰 8/0x6f0461f0 E8 恰 10/0x6f045e90 E8 恰 6/0x6f3fb230·0x6f404910 各 4/0x6f34f1a0·0x6f40c050 各恰 1＝R624 体专属站/0x6f405800·0x6f405770 各 E8 1＋E9 1 尾跳双向）。
- census＋站窗合计（含 callee）机读；宿主解析两级 dict（5 known 体先查＋R624 十一体次查 how=r624body）＋最外覆盖 PROLOGUE walk＋cc-pad 回退＝R624 通道同构。
- 出站 callee 归容：51 体去重 254 枚＝docs 零命中新登记面恰 72 枚（extent 新钉 head8/term 机读·登记不展开）＋R624 join 7 枚＋既档引用即闭。

## 未决项（沿留移交·R627 起）

①新登记出站 callee 72 枚 own-body 逐句＝②纯 slot 表驱动宿主 22 件 vtable slot 归属全表（R622③ 同域承原样）＝③域词面＝④R622③④⑤＋R623①–④＋R624③④承原样。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_e0335_host40_ev.py（410349B 纯 LF sha b1bf7458…）：`--write` 双跑同哈希 6e727433fd0b421e0072068fb1f0a6f40a0387fea5f846253e51dc50718e7708＝**322/322 SELF-CHECK ALL PASS**；`--check` 复跑 323/323（含摘要哈希对拍）。摘要 evidence/summaries/e0335-host40-ev.txt 22268B 纯 LF。PIN 自 Game.dll 机械读数＋R624 PIN 机读提取（builder .local/host40-ev-r626/ 不入仓）。生成期检查侧红三笔（docs_files 未定义/R624 锚集错位/how 标签两级 dict 形差·host/prev/after 机读零差）全检查侧修正。
- evidence_index_format 隔离树：见补记（跑后回填）。
- 全量未跑（多窗口令）。

## 验证结果补记（隔离树实测）

- 隔离树 git -c core.autocrlf=false archive HEAD（ae72010f4）＋本窗六件 overlay·独立 target；`cargo test --workspace --test evidence_index_format`＝**6 passed 0 failed**；跑前跑后 docs 四档 sha256 对拍全等。

## 账目（本窗文件）

- docs/evidence/e0335.md：增补 HOST40-EV 节（BLOBFILE 自 HEAD blob 纯 LF 尾追加·blob sha b7ded193…）。
- .zcode/plans/battle-parity-ledger.md：R626 节（blob sha 37e43178…）。
- docs/tracks/tr-battle.md：前沿 R626 行置顶（动态锚第一条前沿行 1:1 前插·行数 +1·blob sha d731c9b0…）。
- docs/EVIDENCE.md：E-0335 行增补列＝瘦身迁详情档一笔（「HOTKEYTRIG×3＋OVR340＋TAILJUMP＋AFB0（R603–609）」整段迁详情档＝承载 e0335 六节头在档机械核·R266 整段删先例）＋尾 token「；HOST40（R626）」＝格 159→128≤160·段全≤50·恰一行差恰一格差断言·CR 守恒（blob sha f546a417…）。
- evidence/parsers/probe_e0335_host40_ev.py＋evidence/summaries/e0335-host40-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录本档（工作树形）。crates 零触碰。工作件留 .local/host40-ev-r626/ 不入仓。
- 提交基＝ae72010f4（落库前 fetch 重核·CAS-FAIL 换基重放）。
