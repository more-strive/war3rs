# PREFS-ERRARCH-EV（menu 台账 R436·纯文档对账零码）任务记录 2026-12-16

- **目标**：menu 台账 R425 沿留⑤（R426 沿留①接转）＝E-0287 域勘误候选⑧⑨⑩⑪⑫五件逐件归档裁定（成立/不成立/降级沿留三态），裁定写回各自域档（R419 GSFIELDS/R420 数据核/R403 NGS 域档各归其窗），纯文档对账零取证零探针零 crates。
- **开工对账**：fetch 后 HEAD=b116ff17（=origin/main 同点；调度基点 d8db691d 班中已多笔落库）。台账末节现读 R435（MENU-SYNCW-W·67eae6d8）顺延取号 R436 零撞号。任务面消费状态核＝消费注记六（R429 SLOTREBUILD-W）已按候选⑨⑩⑪⑫成立方向落码承载（`SlotBand.count_mirror` 域名／NGS 槽域／建模裁定③「校验段属装载会话路径·REBUILD 产物不经校验体」）但证据档侧「归档裁定」环未落＝本窗补裁定环，非重复取证；消费注记七（R430）零触及五件。盘面 M 五件（audio/worldrender 域）＝他窗在途零触碰。
- **证据 ID 与依赖**（裁定依据全部来自既档，零新取证零 REA job 零探针）：e0287.md 增补 S2/S5/S9（R424 登记⑧⑨⑩）／增补 T1/T2/T4/T5（R425 登记⑪⑫＋带首纯读恰 0＋工厂存槽直证）／增补 U2/U3/U5（R426 候选⑫成立闭合主证）／增补 O2/O5/N4/N5/G㉜（勘误对象域）／R423 定谳③／R429 建模裁定互证。
- **实现范围（裁定结果·落 e0287.md 增补 V）**：五件全裁定成立，各勘误对象原文零改动（「登记不翻原文」纪律维持，五件转已裁定态）：
  1. 候选⑧＝成立·归 O2（R420）：「槽记录集校验体」措辞升格「装载+校验体」（S2：127B 纯读·体头站 0x6f2834c3 call FUN_6f842fd0 装载驱动·E8 caller 六站＝slot15 唯一带基＋五栈集装载·R429 建模裁定③同向）。
  2. 候选⑨＝成立·归 O2（R420）：「+0x3ec flag(dword)」域名正名「记录数镜像（count mirror·写值域 {0,count}·带内未消费字段）」（S5 带首写值=count 值域 1..15＋T1 封闭集 26 体带首纯读恰 0·清零写恰 2 站 0x6f282300/0x6f282b83·R429 count_mirror 承载）。
  3. 候选⑩＝成立·归 O5（R420）：「GS+0x18 flag」域名连带同裁＋归属名精化「GS+0x18」→「[0x6fbe4fe0]+0x18（NGS 带）」（S9 三体 count 写·R426 U2 GS=NGS）。
  4. 候选⑪＝成立·归 N4/N5（R419）：「GS 方法集」归名精化「[0x6fbe4fe0]（CNetGlueGameSetup·NGS）方法集」＋R419「GS 域」措辞连带同裁（T5 工厂存槽直证站 0x6f2814e4 真身 8935e04fbe6f＋FUN_6f282b40 宿主=NGS getter R423 定谳③·R426 U2 体内宿主全 NGS）。
  5. 候选⑫＝成立·归 G㉜（R403）/N（R419）/O（R420）三域：「GS」＝[0x6fbe4fe0]（CNetGlueGameSetup/NGS）同对象·归名统一 NGS·带实例定谳三＝R423「NGS+0x18 第四实例」表观重逢翻案成立（T4 三体直证＋R426 U2 体头站序 0x6f299926/0x6f29992b ebx=NGS 非 this·this=CTeamSetup 三路交叉钉死）。
  裁定边界：只及五件登记面不外溢——T5 同段「站 0x6f2872cd [NGS+0x29] cap 读站翻案销案候选」属沿留维持原样；R424 沿留③「随裁」就此随裁闭合；本窗面外既有候选（增补 N 候选⑤⑥·O3 候选⑦·e0109 候选⑥等）维持各自在档状态不动。
- **账目**：docs/evidence/e0287.md（增补 V·BLOBFILE 自 b116ff17 HEAD blob 纯 LF 尾追加）＋.zcode/plans/menu-parity-ledger.md（R436 节·同口径）＋docs/tracks/tr-prefs.md（前沿行 R436 1:1 替换·同口径）＋本任务记录新件。提交 5a41dc6b（显式 --base b116ff17）已推 origin/main。
- **验证结果**：纯文档对账刀＝无 cargo 面无探针，cargo 门不适用；evidence_index_format 未跑（EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰）；全量未跑（多窗口令）。落库后核验：git show HEAD 三档 blob＝e0287 251465B CR=0／台账 1460451B CR=0／tr-prefs 3097B CR=0（三档 HEAD blob 均纯 LF·增量零 CR 引入·增补 V 与消费注记七单 \n 分隔对齐增补节惯例·R436 节空行分隔对齐 R435 惯例·前沿行 1:1 替换 12 行结构保持）；SKIP-WORKTREE-SYNC 提示 tr-prefs 盘面偏离＝BLOBFILE 不回写已知正常态，已核工作树=父提交 blob 的 CRLF 检出形（无他窗内容）后 `git checkout HEAD --` 同步，git status 复核本窗文件面零残留（剩余 M 全他窗在途：audio/worldrender/unit_ack/battle 域）。
- **未决项（沿留移交 R437 起）**：R426 沿留②③④⑤原样接转（FUN_6f29a520 this 上层＝0x6f2bd 体 +0x1f8 持槽宿主类/Play 面 +0x2e4 持槽/0x6f296cdd thunk 虚表槽号／数据核 vt 槽 {+0xd0,+0xd4,+0x1c} 三槽函数体级／R425 沿留②③④＝[核+0] 已闭销案·体 0x6f2872a0 全形·FUN_6f2822d0 eax 语义／R425 沿留⑥⑦⑧⑨）。勘误候选五件裁定环就此闭合。
- **工作件**：.local/prefs-errarch-ev/（三份产出文本件/blob 件/构造脚本）不入仓。
