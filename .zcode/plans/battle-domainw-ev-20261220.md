# BATTLE-DOMAINW-EV 任务记录（2026-12-20·battle 台账 R623·纯取证零码窗）

## 目标
battle 台账 R621 节沿留移交④兑现＝域词窗四件身份/归属机读定谳（零桥 capstone＋PE 直读·零新 REA job·零 crates）：
①[+0x24c] 峰值域对象身份 ②双 COL 归属（0x6f952160/0x6f95214c）③'Ahrr'·'Agld' 业务名锚 ④0x6f358950 刷新尾身份。
R621 沿留①（二级 callee 27 枚）②（四大体＝姊妹窗 BIG4SEQ 面）③（88 callee 余量）⑤承原样均不取。

## 证据 ID 与资源/REA 依赖（查库先行·既档引用零重证）
- e0335 取证注记十二（R621 SLOT5REG）：沿留移交④真身清单＋面四 tag BE 读形（'Ahrr' 0x41687272/'Agld' 0x41676c64）＋面九 0x6f656750 双「COL 候选」＋面三峰值族 0x6f662900/0x6f662960→0x6f5027d0→0x6f23dac0 链＋0x6f41cfd0/0x6f4c7090 PIN
- e0340 增补二③ D1p（本窗查库命中核心）：「CPlayerWar3+0x24c＝食物占用历史峰值」asm 定名（LEA ECX,[EBX+0x90]×3＝cell idx5）＋FUN_6f23dac0 callers 12 宿主既档＋FUN_6f67b5b0 转移体/FUN_6f652c80 supply 宿主具名；e0340 增补二② morph 链 supply 调整
- e0258 勘正④：'Agld'=CAbilityGoldMine（TD 0x6fa32090）/'Agmb'=CAbilityGoldMineBase＋矿量读核 0x6f668f00/写核 0x6f67bc50＋宿主 0x6f41ab80/0x6f5ac320
- e0256 8.2：0x6f3e4860（0x6f038ae0→0x6f358950→0x6f34f190）UI 收尾链（第三件本窗勘误候选）＋0x6f65a140 落地体
- e0310:131（订单事件 {vt=0x6f952160,…}）＋e0336:126/199（本地事件构造·站 0x6f65c653）＋e0333:1095（TRefCnt TD .?AVTRefCnt@@·哨兵 vt 0x6f95214c）＋e0323:418（TRefCnt::vftable）＋e0328:1094（FUN_6f371760 三 vt 定型＋FUN_6f34f3a0 CGameUI 单例 getter thunk）
- crates 只读引用：economy.rs（FUN_6f23dac0 食物占用峰值面消费注释）/units.rs/owner.rs/ability_button.rs（census 零触碰）
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致）
- 零新 REA job（查库先行空洞复核成立：四件结构机读面全库零在档）

## 实现范围（四件定谳·落档不落码）
1. **[+0x24c] 峰值域对象身份闭面**：0x6f23dac0 R621 PIN live join 零漂移（68B/23 ret+cc(12)）＋E8 caller 站级恰 15 站→宿主级 12 宿主归容谱（e0340 具名宿主全 join＋0x6f652c80 extent 418B/140 本窗补钉＋新归容 0x6f656da4 585B/184·0x6f677ef4 594B/188）＝宿主=CPlayerWar3（e0340 增补二③ 既档定名＋caller 谱 live join）＝R621「对象身份域词 UNPROVEN」闭面；族体 0x6f526a70 SEQ 真字节双臂 join（供给 max 内联形/占用 0x6f23dac0 wrapper 形）
2. **双 COL 归属闭面**：COL 读法机械证伪（self-as-COL signature=slot0=0x6f031fb0∉{0,1}＝R621「COL 候选」读法证伪→vtable 确证）→vt[-4] 真 COL→TD 名串机读 {0x6f952160=CEvent::vftable/0x6f95214c=TRefCnt::vftable（e0333:1095 join）/0x6f956550=CKeyEvent::vftable}＋三 TD head=0x6fa5aa9c＋TRefCnt vt slot4=CEvent COL 相邻布局＋引用站域谱（68/978）＋R621/e0328/e0336 既档站 join＋0x6f65c620 extent 92B/27 本窗 live
3. **'Ahrr'/'Agld' 业务名锚闭面**：全映像 4CC dword census（'Ahrr' 恰 7/'Agld' 恰 9/'Agmb' 恰 10/'lga+' 417 站）＋字节串锚零负观察（五模式零命中＝纯 imm32 形态）＋getter thunk 族 6 件（mov eax,4CC; ret·同 tag 双份同 sha）＋序列件 3 件（mov ecx,4CC; e8）＋E8 census（Ahrr 4 站/Agld 11 站/Agmb 22 站含 e0258 读写核站互证＋死码岛六件 E8 零）＋体内比较站宿主谱（'Ahrr' 三件/0x6f41cfd0 PIN；'Agld' 四件/0x6f41ab80 live/0x6f4c7090 PIN/0x6f5ac320 live）＋Agld/Agmb 站差三对 {0x10/0x10/0x20}
4. **0x6f358950 刷新尾身份闭面**：own-body 新钉 26B/12 ret+cc(6)＝CGameUI 单例门→选中域刷新转发体（SEQ 12 条逐句）＋E8 caller 恰 2 {0x6f470e40 284B/101/0x6f471690 247B/95}＋尾跳 1∈0x6f3e4860（R621 PIN 零漂移）＋下游 0x6f34f3a0 134B/44（e0328 既档真字节闭合·E8 479 站）→0x6f34e190 111B/39（E8 恰 1=0x6f358963＝单链互闭）＝**e0256 链第三件勘误候选**（0x6f34f190 非函数头 mov [0],ecx＋E8 零＋abs refs 零＝「0x6f358950→0x6f34f190」环节机读不成立·原文不回改归 e0256 归属窗）

## 未决项（沿留移交 R624 起·按需域窗）
①'Ahrr' 0x6f454eb0 超大函数（'Agld' 站 0x6f456467 宿主·decode-fail 域）站域细面＝域窗沿留
②'Ahrr' 体内站三宿主（0x6f60b440/0x6f614030/0x6f62efb0）＋'Agld' 站宿主四件 own-body 逐句＝另刀按需
③新归容宿主 0x6f656da4/0x6f677ef4/0x6f470e40/0x6f471690 own-body 逐句＝域窗沿留
④R621①②③⑤＋R622 沿留①–⑤承原样
⑤e0256 8.2「0x6f358950→0x6f34f190」链环节勘误候选＝归 e0256 归属窗裁定（本窗不代修）
⑥语义域词不猜：'Ahrr' 业务语义/CEvent-CKeyEvent 派生链语义＝只登记字符串锚/vt 布局机读事实

## 账目
- docs/evidence/e0335.md：取证注记十四（BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base·注记序位十三 BIG4SEQ 节在基零触碰）——注记号让号：调度预期十三被姊妹窗 BATTLE-BIG4SEQ-EV 先落库保号（953ae16dd＝R622 节）＝本窗让号改取十四
- .zcode/plans/battle-parity-ledger.md：R623 节（同款·R622/R621 节在基零触碰）——R622 号位按 CUNITSET 0c7a2b843 避让先例跳过、本窗取 R623（姊妹窗占 R622 后零冲突）
- docs/tracks/tr-battle.md：前沿 R623 置顶（动态锚第一条前沿行〔R622 行〕1:1 前插·行数 435→436·未触区逐行字节恒等断言内置）
- docs/EVIDENCE.md：E-0335 行增补列＝瘦身迁详情档一笔（「PANELDEEP/STARTORCH（R598/599）；」整段迁详情档＝承载台账 R598/R599 节头在档机械核〔R266 整段删先例·R560/R562 迁档配方〕）＋尾 token「；DOMAINW（R623）」＝格 160→144·段全≤50（maxseg 43 脚本实测）·CR 总数守恒 397·恰一行差恰一格差断言·BIG4SEQ token 在基零触碰
- evidence/parsers/probe_e0335_domainw_ev.py＋evidence/summaries/e0335-domainw-ev.txt 两新件（PATH=blobfile 等号形）
- 本任务记录（工作树形）

## 验证结果（实际输出）
- 探针 SELF-CHECK：**70/70 PASS / 0 FAIL**（首跑生成期检查侧红零笔·修正三笔全断言组装侧：host_map 混入非 dac0 站/160·14c 站归属窗修正/e0336 站址差 4 站窗化——机器读数零改动）
- --write 双跑同哈希：probe sha256 58ecc4a60f78b3e1f40a717cb5e08cee2e43a95a2f6e52f28a7430f2ab2eaecd 47475B
- --check 复跑：71/71（含摘要哈希对拍 PASS）＝摘要 sha256 8df0421d4c321f63e047cf46ee1355e161723845a18274ba3014beaf608c6178（evidence/summaries/e0335-domainw-ev.txt 10028B 纯 LF）
- evidence_index_format 隔离树：**6 passed 0 failed**（git archive 953ae16dd 隔离树＋本窗四 blob overlay·独立 target·跑前跑后 docs 四档 sha256 对拍 IDENTICAL）
- 全量未跑〔多窗口令〕（纯取证零码刀·触及 docs/EVIDENCE.md 加跑 evidence_index_format 已跑）

## 对账与班中基点
- 开工 fetch HEAD==origin/main==9db186888（调度基点一致）＝sentinel clean
- 班中基点前移一笔：953ae16dd（姊妹窗 BATTLE-BIG4SEQ-EV 先落库＝R622 节＋e0335 增补序位十三＋E-0335 行 BIG4SEQ token＋tr-battle 前沿 R622＝与本面同档异节/异行零触碰·其沿留清单四件与本面四件零重叠机械核）＝注记号让号改取十四＋台账 R623 维持＝四 blob 全部自 953ae16dd 基点现读重建＋落库前 fetch 直连重核（代理 TLS 瞬态按配方换路）HEAD==origin/main==953ae16dd
- 盘面他窗在途件（sdbhost20 系 M/audio-hitcc M/q2sub 残留/AUDIO-NOTIFBAND11 与 RENDER-BANDHOST 探针摘要 ??）零触碰零卷入
- 工作件留 .local/domainw-ev-r623/（recon1–5·facts1–5·pin·note13/r623 文本·blob×4·isotree·target-iso）不入仓
