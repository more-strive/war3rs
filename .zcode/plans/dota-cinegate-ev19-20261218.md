# DOTA-CINEGATE-EV19 任务记录（2026-12-18 深夜续棒·battle 台账 R495）

## 目标

调度续棒令：R493 沿留自判挑②③＝三站宿主域（0x6f181727/0x6f18555b/0x6f1868aa·④84 站全景不取·①两大体缓启未取）。纯取证零码零 REA job（零桥 capstone＋PE 直读）。

## 开工对账

- fetch 后 HEAD=origin/main=5285c0bc＝台账真身末节现读 R493＝初取 R494；**构造期班中 FRAME-SCROLL2B-EV 他窗先落库 R494**（c9dee2bf·零交集·仅台账/tr-battle/e0333 域件）＝**改号 R495（先落库保号、后到让号）**＝现读台账末节 R494＝取 R495 零撞号；blob 全部自现 HEAD 真身重构造。
- 面路由遵守：e0333/minimap 与 render 各面零触碰；盘面陈旧基 M/未跟踪件全部零触碰。

## 证据 ID 与资源/REA 依赖

- 主体：docs/evidence/e0328.md（本刀增补十九节；R493 定谳面（FUN_6f180060/FUN_6f1837e0/FUN_6f184750）、R476 FUN_6f182ce0/FUN_6f186590、R481 FUN_6f1844b0 既档引用）。
- join（引用不重证）：FUN_6f04d3b0＝e0210 read byte 既档；FUN_6f180060/FUN_6f1837e0/FUN_6f184750＝R493 既档；FUN_6f182ce0＝R476 既钉。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（探针 S0 门核符）。
- REA 桥：零 job（桥冷走零桥 capstone 通道）。

## 实现范围（定谳面）

1. **FUN_6f181700 extent 补钉＝序列头部读+记录数组装载包装体**（[0x6f181700,0x6f181731) 49B/21 裸 ret·push esi/edi 非标序言）＝FUN_6f04d3b0（e0210 read byte join）×3 容器头三 byte 域逐读＋FUN_6f180060 批量装载（站 0x6f181727 复验）；caller E8 恰 1 {0x6f185f98 宿主未档沿留}·E9 0·imm32 0。
2. **FUN_6f185540 own-body＝层记录取值体**（112B/48 ret 4·55 8b ec 标准序言）＝[esi+0x30] 柄零门 fldz→FUN_6f1837e0 层表推进（站 0x6f18555b 复验）→记录头写→FUN_6f182ce0（R476 既钉 join·站 0x6f18557d）候选采集→[+0x24] 权重变基表→fld [+0x14]＝weight x87 f32 返；**三通道静态零引用＝死码候选（CONT 族形态）**。
3. **FUN_6f186820 extent 补钉＝alpha 状态机邻域体**（622B/207 ret 4·大体＝**own-body 逐句沿留另批**）＝ebx 层表域 {+0x34/+0x35/+0x40}＝R476 desc 族对合：站 0x6f1868aa∈域＝FUN_6f1837e0 推进→[esi]=flags&0xfc0/−1 哨兵→FUN_6f183f40 clamp 2 inline grow 站 0x6f1868d8 复验；caller E8 恰 5 {0x6f1f7271/0x6f2bd80a/0x6f2c6b41/0x6f2edfc4/0x6f3b5d65 五带散布·宿主域沿留}·E9 0·imm32 0。

## 未决项（沿留移交·R496 起）

①八站新宿主余量 ×2（FUN_6f182ef0/FUN_6f1830d0 大体对）＋FUN_6f186820 own-body 逐句＝大体族另批 ②FUN_6f181700 唯一站宿主体（0x6f185f98 域）③FUN_6f186820 五站宿主域 own-body ④FUN_6f029dd0/FUN_6f02a6e0 余站宿主域（28/56 站全景）⑤死码候选（包装体族＋append-many 双实例＋FUN_6f185540）运行期间接调用面＝unknown 维持 ⑥e0270 勘正＝归域窗 ⑦R478 原样。

## 验证结果（实际输出）

- `python -I evidence/parsers/probe_e0328_cinegate_ev19.py --write`：首跑 **63 PASS / 2 FAIL**（capstone fldz 裸助记符尾空格 ×2＝同族坑五度）→修正后 `--write` 双跑＋`--check` 复跑均 **65 PASS / 0 FAIL**。
- 摘要 evidence/summaries/e0328-cinegate-ev19.txt＝1938B 纯 LF，sha256 `e389d28e3a30272638971f43f2c6f4e0a211bfe34a445bc4d5389a235359bc48`。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 账目

- docs/evidence/e0328.md 增补十九节（盘面 w/lf 直追加·改号重建核符·193207→198648B）
- .zcode/plans/battle-parity-ledger.md R495 节（BLOBFILE 自 HEAD blob c9dee2bf 真身纯 LF 构造·显式 --base·提交前重 fetch）
- docs/tracks/tr-battle.md 前沿行 R495 置顶·R494（FRAME-SCROLL2B）降前序（BLOBFILE·动态锚 1:1 前插）
- evidence/parsers/probe_e0328_cinegate_ev19.py＋evidence/summaries/e0328-cinegate-ev19.txt 两新件
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；e0333/minimap/render/storm 面零触碰；他窗在途件零触碰零代修零卷入
- 工作件留 .local/dota-cinegate-ev14/ 不入仓

## 收班

R493 沿留②③就此闭合。落库即收班不自任接续（深夜拆小批照旧；额度紧）。

## 续跑令对账注记（2026-12-18·81fcaeb8 后调度续跑令达）

调度令引「本窗停滞且任务面未见落库提交」＝**快照陈旧误判**：本窗世系六刀已全部落库已推＝a508aca8（R488·R487 沿留②④）/4ad6332e（R489·R488 沿留②③）/1d1f0ad6（R491·R488 沿留①子集·撞号改号）/62b6c983（R492·R491 沿留②③）/5285c0bc（R493·R492 沿留②）/**81fcaeb8（R495·R493 沿留②③＝本令所引任务面主体）**；ev19 任务记录 4332B 在 origin/main 机械核符。

续跑令面逐项核：
- ②FUN_6f180060 唯一站宿主体（0x6f181727 域）＝**已被本窗 R495 消费**（EV19 定谳① FUN_6f181700 extent 补钉 49B/21＋站落域复验＋caller E8 恰 1 {0x6f185f98 宿主未档沿留}）＝引用即闭零重做。
- ③FUN_6f1837e0 三站宿主域＝**已被本窗 R495 消费**（EV19 定谳② FUN_6f185540 own-body 112B/48·死码候选三通道＋定谳③ FUN_6f186820 extent 补钉 622B/207·caller E8 恰 5 五带散布·own-body 逐句沿留另批）＝引用即闭零重做。
- ④FUN_6f029dd0/FUN_6f02a6e0 余站宿主域（28/56 站全景）＝历刀（R489/R491/R492/R493/R495）沿留自判**不值未取**（84 站普查超深夜小批体量·单站小刀已覆盖其 0x6f1a22bf/0x6f1a22db 两站宿主 FUN_6f1a21f0）＝按令「按需件全判不值＝零行为对账收班」如实写明维持。

本地 HEAD 班中前移 312f8b98（RENDER-SKIRT20-EV·render R176 他窗本地落库未推）＝零触碰零卷入。本注记＝最小交付（单文件任务记录·零共享档·零 crates·全量未跑〔多窗口令〕）＝提交后收班。

## 续跑令对账注记二（2026-12-18·第二次同文案续跑令达）

第二次令仍引「停滞且任务面仍未见落库提交」＝**第一笔对账笔已机械核符在 origin/main**：90badfa9（对账注记 4332→5986B·含上节逐项核）随 push 落远端＝`git log origin/main` 可见 90badfa9「DOTA-CINEGATE-EV19 续跑令对账笔」行。台账真身（origin/main blob）末节现读已至 **R496**（FRAME-SCROLL2C-EV 他窗 8c796212）＝台账与本窗产出持续前进中。

**调度检索锚（疑根因＝刀名世系不匹配）**：本窗会话世系刀名谱＝EV14（R488·a508aca8）→EV15（R489·4ad6332e）→EV16（R491·1d1f0ad6）→EV17（R492·62b6c983）→EV18（R493·5285c0bc）→EV19（R495·81fcaeb8）→对账笔（90badfa9）＝调度若按「EV18」单名 grep 台账末节找落库，R493 之后的节属 FRAME-SCROLL2B（R494）/EV19（R495）/FRAME-SCROLL2C（R496）刀名＝单名检索假阴性；请按提交哈希或「R493 沿留②③就此闭合」句核 R495 节（81fcaeb8）。

令引面结论不变（机械证据同上节）：②③已被本窗 R495 消费＝引用即闭；④余站宿主域历刀自判不值＝维持未取。本注记二＝零行为最小交付（单文件任务记录·零共享档·零 crates·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读；全量未跑〔多窗口令〕）＝提交后收班。

## 续跑令对账注记三（2026-12-18·第三次同文案续跑令达·新派窗收令）

第三次令由调度新派窗收令（本节追记窗·非前身复活），基点仍引 62b6c983 陈旧快照。机械核符三件：
- 本窗世系三笔提交均 origin/main 祖先（merge-base --is-ancestor 三过）＝EV19 R495 81fcaeb8＋对账笔一 90badfa9＋对账笔二 19c75cf2；
- 台账真身（origin/main blob）末节现读 **R496**（FRAME-SCROLL2C-EV 他窗 8c796212；其沿留移交指针已指 R497 起）＝台账与本窗产出持续前进中；
- 本任务记录真身 7411B 纯 LF，已含对账注记一、二两节。

前身窗 sess_1497f7f1 现态核＝**idle**（updatedAt 04:21+0800·产出已落库）＝收班后正常态，非死窗复活、无撞车；判死三证之「产出未落库」不成立。render 世系同款误判令同夜再现＝9c25362e（RENDER-SKIRT19-EV 续跑令对账笔·04:26:06 落库）＝调度陈旧快照重发为跨世系系统性现象，非本世系特有。

**调度检索锚（三度重申）**：按提交哈希 81fcaeb8 或台账 R495 节（「R493 沿留②③就此闭合」句）核落库；世系刀名谱＝EV14（R488·a508aca8）→EV15（R489·4ad6332e）→EV16（R491·1d1f0ad6）→EV17（R492·62b6c983）→EV18（R493·5285c0bc）→EV19（R495·81fcaeb8）→对账笔一/二/三（90badfa9/19c75cf2/本笔）；台账末节轮号（现读 R496）＞令基点 R492＝按「末节轮号≥基点即停发」判据即应停发。

令引面结论不变（机械证据同注记一）：②FUN_6f180060 唯一站宿主体／③FUN_6f1837e0 三站宿主域已被 R495 消费＝引用即闭零重做；④余站宿主域历刀自判不值＝维持未取。本注记三＝零行为最小交付（单文件任务记录·零共享档·零 crates·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读；全量未跑〔多窗口令〕）＝提交后收班。
## 续刀节（2026-12-18·DOTA-CINEGATE-EV20＝battle 台账 R498＝R495 沿留②闭合·让号 R497→R498）

**续棒注记判读**＝调度自称「对账笔已阅（af0e500e·世系核符）」但所引 R492 沿留②③仍为已被 R495 消费 faces 的陈旧快照逐字重发（0x6f181727 域＝EV19 定谳①；FUN_6f1837e0 三站域＝EV19 定谳②③）＝按令自身条款「先查库对账已被他窗消费就顺延」＝顺延至台账末节真未消费件＝自判挑 **R495 沿留②（FUN_6f181700 唯一站宿主体·0x6f185f98 域）** 同形唯一站宿主小刀一件（①另批缓启/③五站散布大体族超小批/④历刀五度判不值/⑤⑥不自取＝未挑）。

**目标**＝0x6f185f98 宿主裁定＋extent 补钉＋caller 谱。
**证据 ID**＝E-0328 增补二十＋battle 台账 R498＋tr-battle 前沿行 R498；join＝E-0213（CSpriteUber 反序列化/装侧·vt slot15 0x6f6bd4a0）/E-0279（序列化对）/E-0295（模型装载体称谓）/E-0281（事实⑳ 21 站）/E-0169（cookie 校验）＋EV19 既档（FUN_6f181700 ABI·0x6f185f98 沿留句）。
**资源/REA 依赖**＝零 REA job（桥冷·零桥 capstone＋PE 直读）；Game.dll sha256 e04d1716…0c3a（探针 S0 门）。
**实现范围**＝纯取证零码零 crates：宿主 FUN_6f185d80 extent [0x6f185d80,0x6f1860ff) 895B/230 ret 0x10 补钉＋站语境 SEQ（前置站 0x6f185f8c call FUN_6f186a90＋ABI join 站 0x6f185f98）＋caller E8 恰 2 两宿主归容（FUN_6f6a1020 新钉/FUN_6f6bd4a0 vt slot15 join）＋E9/imm32 恰 0＋邻体 FUN_6f186a90 21 站机器复验。
**验证结果**＝探针 evidence/parsers/probe_e0328_cinegate_ev20.py **32 PASS / 0 FAIL**（首跑 31/1＝J1 期望串与 e0328 实际「宿主 0x6f185f98 体未档＝沿留」措辞差＝机器读数为准钉值修正后全绿；二跑改号 R497→R498 换哈希重跑同值）＝--write 双跑＋--check 复跑同哈希 sha256 95684046ab4cc48091742266b95a6a24f4c323be8c43bccc67e48a89c3afe711（摘要 2011B 纯 LF）＝全量未跑〔多窗口令·纯取证零 crates cargo 门不适用〕。
**未决项**＝①FUN_6f185d80 own-body 逐句（895B 大体）＝另批②FUN_6f186820 五站宿主域＋own-body 逐句（R495 沿留③承继）＝按需③FUN_6f6a1020 own-body（102B 小体新钉）＝按需④⑤⑥⑦承 R495 沿留④⑤⑥⑦原样。
## 续跑令对账注记四（2026-12-18·第五次同文案续跑令达·「主刀面未见落库」判读勘正）

第五次令仍判「本窗停滞且主刀面未见落库提交（对账笔 af0e500e 已阅＝非主刀）」＝**调度快照仍冻结 R492 时代**：本班次内真主刀已由本窗自续棒完成并落库已推＝**R498 ef57d2ae（DOTA-CINEGATE-EV20＝R495 沿留②闭合＝FUN_6f181700 唯一站宿主（0x6f185f98 域）裁定 join 刀＝FUN_6f185d80 extent 补钉 895B/230＝CSpriteUber 反序列化/装侧四档既档 join）**＝台账真身（origin/main blob）末节现读 **R498**＝本节即其主刀登记。机械核符三件：①merge-base --is-ancestor ef57d2ae origin/main 过②台账末节现读 R498③本任务记录真身（origin/main blob）含续刀节（11720B 纯 LF）。

令引面结论不变（同注记一二三）：R492/R493 沿留②③（FUN_6f180060 唯一站宿主体／FUN_6f1837e0 三站宿主域）已被 R495（81fcaeb8 EV19）消费＝引用即闭零重做＝按令「只做原任务书范围」＝原范围零可做＝零行为对账收班。

**调度检索锚（四度重申·新增主刀锚）**：主刀按提交哈希 **ef57d2ae** 或台账 R498 节核落库；世系落库谱＝R488–R495（a508aca8..81fcaeb8）→对账笔一/二/三（90badfa9/19c75cf2/af0e500e）→主刀 R498（ef57d2ae）→本注记四；台账末节轮号（现读 R498）＞令引基点 R492＝按「末节轮号≥基点即停发」判据即应停发。本注记四＝零行为最小交付（单文件任务记录·零共享档·零 crates·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读；全量未跑〔多窗口令〕）＝提交后收班。
## 续跑令对账注记五（2026-12-18·第六次同文案续跑令达〔本窗第二次〕）

第六次令仍判「主刀面仍未见落库提交（对账笔 af0e500e 非主刀）」＝同注记四判读勘正不变：**本班次真主刀 R498 ef57d2ae 已落库已推**（机械核符三件复验：①merge-base --is-ancestor ef57d2ae origin/main 过②台账真身（origin/main blob）末节现读 R498③本任务记录真身含续刀节＋注记四）。令引面结论不变（同注记一二三四）：R492/R493 沿留②③（FUN_6f180060 唯一站宿主体／FUN_6f1837e0 三站宿主域）已被 R495（81fcaeb8 EV19）消费＝引用即闭零重做＝按令「只做原任务书范围」原范围零可做。

**调度检索锚（五度重申）**：主刀按提交哈希 **ef57d2ae** 或台账 R498 节核落库；世系落库谱＝R488–R495（a508aca8..81fcaeb8）→对账笔一二三四（90badfa9/19c75cf2/af0e500e/0a2be1c9）→主刀 R498（ef57d2ae）→注记五；台账末节轮号（现读 R498）＞令引基点 R492＝按「末节轮号≥基点即停发」判据即应停发。本注记五＝零行为最小交付（单文件任务记录·零共享档·零 crates·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读；全量未跑〔多窗口令〕）＝提交后收班。
## 续棒节二（2026-12-18·DOTA-CINEGATE-EV20 续棒＝battle 台账 R500＝R499 沿留①闭合）

**续棒令判读**＝调度自勘六例同文案假阳性（刀名世系换名＋git log 形态假空双根因）并致歉＝检索面恢复正常＝真面接续 **R499 沿留①（FUN_6f185d80 own-body 逐句·895B/230 大体）**·勿取沿留④（FUN_6f038da0＝EV21 续棒窗在办）与②③（FUN_6f186820 留后续批次）。

**目标**＝FUN_6f185d80 own-body 逐句全形（CSpriteUber 反序列化/装侧）。
**证据 ID**＝E-0328 增补二十二＋battle 台账 R500＋tr-battle 前沿行 R500；引用基＝R498 定谳① extent＋R499 沿留行；join＝E-0210（read byte）/E-0213（S4＋get 族落字段带）/E-0279（FUN_6f1330d0 callers 谱第三成员实站）/E-0281（事实⑩/⑪ 池分支键＋事实⑳）/E-0169（cookie）＋EV19（FUN_6f181700 ABI）＋R499（FUN_6f6a1020 caller 体·其④站复验）。
**资源/REA 依赖**＝零 REA job（桥冷·零桥 capstone＋PE 直读）；Game.dll sha256 e04d1716…0c3a（探针 S0 门）。
**实现范围**＝纯取证零码零 crates：230 行一次探针全转录（SEQ 钉值表）＋相形分段 A..K＋callee census 34 站/27 callee 种全钉＋数据引用 4 项＋caller 三通道复验。
**验证结果**＝探针 evidence/parsers/probe_e0328_cinegate_ev20b.py **279 PASS / 0 FAIL**（首跑 276/3＝手抄 call 站 28→机器读数 34 勘正＋两既档串措辞差＝机器读数为准钉值修正后全绿）＝--write 双跑＋--check 复跑同哈希 sha256 4d98ed696cf32d3e7f285d84d26c98ca517d7a8cda9b2575d86504116ad1179f（摘要 3564B 纯 LF）＝全量未跑〔多窗口令·纯取证零 crates cargo 门不适用〕。
**未决项**＝①FUN_6f186820 五站宿主域＋own-body 逐句（R495 沿留③承继）＝按需/另批②FUN_6f038da0＝EV21 续棒窗在办③FUN_6f6a1170/13 caller 宿主谱＝按需/另批④R498 沿留⑤⑥⑦原样。
**勘正（同日）**＝续棒节二验证 bullet 件名误用 ev21＝撞 EV21 R499 既档件名＝已复原 EV21 原件并改挂 ev20b（内容与摘要哈希不变）＝上 bullet 件名与摘要件名同步勘正。
## 续棒节三（2026-12-18·DOTA-CINEGATE-EV20 续棒二＝battle 台账 R502＝R500 沿留②闭合）

**续棒令判读**＝接续 R500 沿留②（FUN_6f186820 own-body 逐句·622B 大体）·勿取沿留①（五站宿主域＝下轮另派）/④（FUN_6f6a1170＝留后续）·③FUN_6f038da0 已由 EV22/R501 闭合＝**件名空间核查执行（R500 撞名教训）**＝cinegate 族 ev20/ev20b/ev21/ev22 全被占＝本刀改挂 ev20c。

**目标**＝FUN_6f186820 own-body 逐句全形（alpha 状态机邻域推进体）。
**证据 ID**＝E-0328 增补二十四＋battle 台账 R502＋tr-battle 前沿行 R502；引用基＝EV19 定谳③ extent＋R500 沿留行；join＝EV19（FUN_6f1837e0/6f183f40 站复验＋域族对合）/R481（FUN_6f184260）/e0281（FUN_6f12f630 animctx）/e0328·e0238（FUN_6f1816a0）/e0221·e0018（0x6f9517c0）/e0221·e0175（0x6f95668c 1000.0f）/R476（FUN_6f186590 alpha 状态机孪生对拍面）/R500（FUN_6f12f610 census 既档名）。
**资源/REA 依赖**＝零 REA job（桥冷·零桥 capstone＋PE 直读）；Game.dll sha256 e04d1716…0c3a（探针 S0 门）。
**实现范围**＝纯取证零码零 crates：207 行一次探针全转录（SEQ 钉值表）＋相形分段 A..H＋callee census 10 站/8 callee 种全钉＋数据引用双既档 join＋caller 三通道复验。
**验证结果**＝探针 evidence/parsers/probe_e0328_cinegate_ev20c.py **237 PASS / 0 FAIL**（首跑零红）＝--write 双跑＋--check 复跑同哈希 sha256 3cf62b04955b0764921933b36a219a3c2624f5c4e099def4db3d74749d04c5f2（摘要 4146B 纯 LF）＝全量未跑〔多窗口令·纯取证零 crates cargo 门不适用〕。
**未决项**＝①FUN_6f186820 五站宿主域 own-body＝下轮另派②FUN_6f6a1170＝留后续③FUN_6f1816a0/FUN_6f12f630 own-body＝按需④13 caller 宿主谱＝另批⑤R500 沿留①④⑥＋R498 沿留⑤⑥⑦原样。
## 续棒节四（2026-12-18·DOTA-CINEGATE-EV20 续棒三＝battle 台账 R504＝R503 沿留①闭合）

**续棒令判读**＝R503 沿留①（五站宿主域 own-body＝调度另派落实）·勿取②FUN_6f1816a0（EV22 在办）/③⑤留后续＝**件名空间核查**＝cinegate 族至 ev23 全被占＝本刀改挂 ev20d。

**目标**＝FUN_6f186820 五站宿主域 own-body（五带散布·R495 沿留③承继老件归容）。
**证据 ID**＝E-0328 增补二十六＋battle 台账 R504＋tr-battle 前沿行 R504；join＝e0318（SetUnitAnimationByIndex native）/e0125（CLoading vt slot55）/e0297（ZFog）/e0333（CPortraitButton 双件）/e0240/e0257（双查链）/e0238/e0177（上溯宿主）/EV19（extent＋五站）/R476（FUN_6f186590）/R481/R500/R502（既档名）。
**资源/REA 依赖**＝零 REA job（桥冷·零桥 capstone＋PE 直读）；Game.dll sha256 e04d1716…0c3a（探针 S0 门）。
**实现范围**＝纯取证零码零 crates：五宿主 extent 补钉＋真起点定谳（0x6f2bd70d 假候选判假＝全域重扫 cc 起点滤除）＋三小宿主 122 行全转录＋站语境/arg2 模式族＋五宿主 caller 谱（含 native 注册原语站解码）。
**验证结果**＝探针 evidence/parsers/probe_e0328_cinegate_ev20d.py **169 PASS / 0 FAIL**（首跑 162/7＝裸 ret/lahf 尾空格坑六度＋清单 strip 副作用＝机器读数为准钉值修正后全绿）＝--write 双跑＋--check 复跑同哈希 sha256 b35341eb13fd5394984e1e8fed1e400afb147973b719d17e5bcfe0979c433534（摘要 3059B 纯 LF）＝全量未跑〔多窗口令·纯取证零 crates cargo 门不适用〕。
**未决项**＝①FUN_6f2bd430/FUN_6f2edd80 own-body 逐句＝另批②FUN_6f1816a0＝EV22 在办③三上溯宿主＋五新见 callee own-body＝按需④R501/R502 沿留余项原样。
## 续棒节五（2026-12-18·DOTA-CINEGATE-EV20 续棒四＝battle 台账 R505＝R504 沿留②闭合）

**续棒令判读**＝接续 R504 沿留②（FUN_6f2edd80 own-body 逐句·659B 一批可完）·勿取沿留⑤（新见 callee 五体＝EV24 在办）/①（FUN_6f2bd430 1629B＝留后续单独成刀）＝**件名空间核查**＝本刀改挂 ev20e。

**目标**＝FUN_6f2edd80 own-body 逐句全形（ZFog 雾幕安装体·e0297 既档业务名）。
**证据 ID**＝E-0328 增补二十七＋battle 台账 R505＋tr-battle 前沿行 R505；join＝e0297（ZFog＋双串锚＋vt+0xe8）/R504（FUN_6f2c6b00 域族闭环＋FUN_6f2e91e0＋FUN_6f2aec70）/EV19（FUN_6f185540 兄弟域）/R474（FUN_6f1206e2）/R475（FUN_6f184f00）/R476·R502（alpha 族三形态）/e0281（FRAME_FETCH）/e0177（caller CLoading 域）。
**资源/REA 依赖**＝零 REA job（桥冷·零桥 capstone＋PE 直读）；Game.dll sha256 e04d1716…0c3a（探针 S0 门）。
**实现范围**＝纯取证零码零 crates：182 行一次探针全转录（SEQ 钉值表）＋相形分段 A..K＋callee census 33 站/27 callee 种全钉＋数据引用（双串锚既档＋模板五键新钉）＋caller 三通道复验＋**档引勘正注记**（R504 三处 FRAME_FETCH 档引 e0281→实为 e0233 族·历史节原文不回改）。
**验证结果**＝探针 evidence/parsers/probe_e0328_cinegate_ev20e.py **233 PASS / 0 FAIL**（首跑 231/1＋二跑 232/1＝内嵌双引号闭合字符串＋FRAME_FETCH 档引 e0281 判错＋e0328 反引号锚差＝机器读数为准钉值修正后全绿）＝--write 双跑＋--check 复跑同哈希 sha256 528415105991ae67ec49428ae33f6fc016a9f4e1e4ae7cc9bbb2e2cd68b6c961（摘要 3682B 纯 LF）＝全量未跑〔多窗口令·纯取证零 crates cargo 门不适用〕。
**未决项**＝①FUN_6f2bd430 own-body 逐句＝另批②FUN_6f186520 own-body＝按需③本刀新见 callee 十六种 own-body＝按需④模板五键数据面＝按需⑤R504 沿留①④⑤⑥原样。
## 续棒节六（2026-12-18·DOTA-CINEGATE-EV20 续棒五＝battle 台账 R507＝R505 沿留①拆段一闭合）

**续棒令判读**＝接续 R505 沿留①（FUN_6f2bd430 own-body 逐句·1629B 大体＝拆段推进先取前段 1–2 段·余段沿留）·勿取沿留③（EV24 在办）/②④留后续＝**件名空间核查**＝本刀改挂 ev20f。

**目标**＝FUN_6f2bd430 own-body 逐句段一（CLoading vt slot55 装载屏推进体·e0125 既档）。
**证据 ID**＝E-0328 增补二十九＋battle 台账 R507＋tr-battle 前沿行 R507；join＝e0125（CLoading slot55）/e0111（FUN_6f0aa130 SetText 族）/e0328（R504 extent＋R505 拆段基＋EV19/R502 FUN_6f186820）/e0233 族（FRAME_FETCH·R505 档引勘正承袭）/R474（FUN_6f1206e2）/e0168·e0134（FUN_6f120634）/R505（0x6f9517c0）。
**资源/REA 依赖**＝零 REA job（桥冷·零桥 capstone＋PE 直读）；Game.dll sha256 e04d1716…0c3a（探针 S0 门）。
**实现范围**＝纯取证零码零 crates：段一 238 行一次探针全转录（SEQ 钉值表）＋相形分段 A..K＋callee census 66 站/38 callee 种全钉＋数据引用（控件名表 17 键＋进度常量三新钉）＋caller 三通道 vt-only 复验；余段 [0x6f2bd847,0x6f2bda8d) 176 行沿留。
**验证结果**＝探针 evidence/parsers/probe_e0328_cinegate_ev20f.py **298 PASS / 0 FAIL**（首跑 297/1＝E4 行缺闭括号语法红＋SetText 既档档引 e0264 判错改 e0111＝机器读数为准钉值修正后全绿）＝--write 双跑＋--check 复跑同哈希 sha256 dd9a162aab4e2745cc9db4b386a5ec4d2ee5f81137072fcd23144806d76772bf（摘要 3679B 纯 LF）＝全量未跑〔多窗口令·纯取证零 crates cargo 门不适用〕。
**未决项**＝①FUN_6f2bd430 余段 176 行逐句＝另批成段②本刀新见 callee 十四种 own-body＝按需③控件名表 17 键串数据面＝按需④R505 沿留②③④原样。
## 续棒节七（2026-12-18·DOTA-CINEGATE-EV20 续棒六＝battle 台账 R510＝R507 沿留①闭合·连环让号 R508→R510）

**续棒令判读**＝接续 R507 沿留①（FUN_6f2bd430 余段 176 行逐句＝拆段二收尾）·勿取 R506 沿留①②（EV25 在办）/R507 沿留②③（留后续）＝**件名空间核查**＝本刀改挂 ev20g。

**目标**＝FUN_6f2bd430 余段逐句＋extent 真值定谳。
**证据 ID**＝E-0328 增补三十二＋battle 台账 R510＋tr-battle 前沿行 R510；join＝e0287（CLoadingPlayerSlot 槽55）/e0278（种族位跳表）/e0125（CLoading 槽55）/e0147（FUN_6f1c3330·档引勘正）/e0165/e0126/e0215/e0124/e0094（新见 callee 既档域）/e0328（R507 拆段基）。
**资源/REA 依赖**＝零 REA job（桥冷·零桥 capstone＋PE 直读）；Game.dll sha256 e04d1716…0c3a（探针 S0 门）。
**实现范围**＝纯取证零码零 crates：段二 176 行一次探针全转录（SEQ 钉值表）＋extent 勘正（真尾 0x6f2bd9d5/1448B/344 条·跳表数据面读数）＋FUN_6f2bda00 machine 复验（141B/43 双出口）＋段二 census 25 站/20 callee 种全钉＋caller 谱双 vt-only。
**验证结果**＝探针 evidence/parsers/probe_e0328_cinegate_ev20g.py **226 PASS / 0 FAIL**（首跑 219/7＝两处判界循环先追加后 break 多收边界后指令＋真体条数 335 手抄换算错改机器读数 344＋段二站总数 24 算术漏改 25＋FUN_6f1c3330 档引 e0270 判错改 e0147＝机器读数为准钉值修正后全绿）＝--write 双跑＋--check 复跑同哈希 sha256 7ec089f63f1d4dc0ce6381b5ca58a418922edbca4fb76a31dc7937e7cce5d15b（摘要 3515B 纯 LF）＝全量未跑〔多窗口令·纯取证零 crates cargo 门不适用〕。
**未决项**＝①e0287 95 槽族既档域零重复②本刀新见 callee own-body＝按需③控件名表 17＋4 键数据面＝按需④R507 沿留②③与 R501/R502 沿留余项原样。
## 续棒节八（2026-12-18·DOTA-CINEGATE-EV20 续棒七＝battle 台账 R516＝R510 沿留③闭合·连环让号 R513→R516）

**续棒令判读**＝接续 R510 沿留③（控件名表 17＋4 键串数据面）·勿取沿留①④（裁定留后续）/②（下一批再派）·R509 沿留④⑤ EV27 在办勿碰＝**件名空间核查**＝本刀改挂 ev20h。

**目标**＝控件名表数据面（FUN_6f09ef40 名字键族串文全转录＋键↔域映射业务名落位）。
**证据 ID**＝E-0328 增补三十六＋battle 台账 R516＋tr-battle 前沿行 R515；join＝e0017（FUN_6f09ef40 名字纯查原语）/e0287（CLoadingPlayerSlot 槽55）/e0328（R507/R508 段基域族）。
**资源/REA 依赖**＝零 REA job（桥冷·零桥 capstone＋PE 直读）；Game.dll sha256 e04d1716…0c3a（探针 S0 门）。
**实现范围**＝纯取证零码零 crates：19 键内联 C 串字节级全转录（键址＝串起点非指针·内联形态机器钉）＋键↔域映射表（[ebx+0x188..0x1b8] 十三域＋[edi+0x168..0x174] 四子帧域＋FUN_6f324ad0 双名参）＋映射站十七对复验。
**验证结果**＝探针 evidence/parsers/probe_e0328_cinegate_ev20h.py **46 PASS / 0 FAIL**（首跑 45/1＝E2 第三钉首四字节手误＝机器读数为准钉值修正后全绿）＝--write 双跑＋--check 复跑同哈希 sha256 3e49224de623803ffa8eac2e0cf364779b823fd974b164de2aeff605782cf75d（摘要 1656B 纯 LF）＝全量未跑〔多窗口令·纯取证零 crates cargo 门不适用〕。
**未决项**＝①FUN_6f09ef40 own-body＝按需②FrameDef 装载屏资源＝跨域不取③R510 沿留①④裁定与 R507 沿留②③原样。
