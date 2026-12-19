# MENU-ARMSEQ3-EV 任务记录（menu 台账 R494·纯取证零码·死窗留盘件收编落库）

窗口：war3rs 仓库（D:\code\GameCode\war3rs，分支 main）menu（glue 域）线取证窗，ZCode 派工体系窗，模型 GLM-5.3-Flash（调度派出，2026-12-19）。ARMSEQ 世系第三窗（前两代判死，留盘件本窗消化）。

## 1 目标

消费 R493 沿留移交（台账 ef24b569a·MENU-ARMHOSTS-W）：
- ①主面＝R493 沿留①首批：各臂宿主 own-body 行为转录（按臂选首批）。
- ②余力＝R493 沿留②：A 段 CGameState 查询族与 SEH 面（FUN_6f351690 真体）。
- 不取：沿留③（FUN_6f33b050 不入表·维持）、⑤ callee 族语义名（按需域窗·本批 own-body 面部分闭合）、⑥运行期（归他机）。

## 2 开工对账（2026-12-19）

- 任务书基点 HEAD=2d6ef4608（R493 落库点）；开工 git fetch 后 HEAD==origin/main==2d6ef4608（零前移，班中亦无新落库撞面）。
- 台账末节现读 **R493**（正则通配 `## R\d+`）＝取 **R494**；撞号 pickaxe（「## R494」／「增补·批 ab」）全库零命中；件名 `probe_e246ab_armseq_ev.py`／`e246ab-armseq.txt` 全库零占用。
- e0246 末增补批现读＝批 aa；批 ab 零在档。**批字母裁定＝取 ab**：任务书提示「死窗留盘件已用批 ab 则顺延取新字母」，但留盘件哈希钉链（探针头注批 ab＋两件 sha256）与沿用料一致性优先——跳过 ab 取 ac 须改名破链不合先例（R516 落新件前 grep 件名在档核查＝零命中即用），记此决议。
- Game.dll sha256 实跑 e04d1716…0c3a＝基线一致（探针 S0 断言同值）。
- 行尾：e0246.md／menu-parity-ledger.md／tr-glue.md 三档 ls-files --eol 均 i/lf w/lf（blob 纯 LF·盘面 LF）。
- 盘面他窗在途件＝零（开工 git status --porcelain 仅本任务面死窗留盘三件；SDBHOST19 系已随 2d6ef4608 落库）。

## 3 前身窗现态核验与死窗留盘件消化

- ListSessions（宽词 ARMSEQ）：本窗 sess_1619e5e9；MENU-ARMSEQ2-EV sess_2927ec1e（updatedAt 06:00Z·status unknown）；MENU-ARMSEQ-EV sess_94f21725（updatedAt 03:36Z·status unknown）。两前身 ReadSession(summary) 均无在跑执行、零落库提交＝判死三证齐（updatedAt 停滞／status unknown 不可达形态／产出未落库）。
- ARMSEQ2 已在前身班内收编 ARMSEQ 留盘件续做至探针 v1 完整态（探针头注自带世系记法）。
- 留盘三件逐件处置：
  1. `evidence/parsers/probe_e246ab_armseq_ev.py`（170035B 纯 LF）＋`evidence/summaries/e246ab-armseq.txt`（132605B 纯 LF 1477 行）＝**收编续用（件名沿用·字节恒等零改）**。本窗复验链：--check 双跑 CHECK SAME 同哈希 a3bbf849fe1c02e9f29b828e03e9cbe26cc3dcaad7bb781c79d4d7e1a18812ae（744/744 PASS）＋--write 复核 SUMMARY EXISTS IDENTICAL exit 0（零覆盖）＋两件 sha256 复算（探针 d512fda5e91d8094a90cd614904d95f7ad0ef05c34f5c5920e59cd915a07c5c1／摘要 59fa4dafb2fefa83c4dd69c7847d2f2d78ec934545f19b3a0eb632ca22f8266c）。拷贝留 .local/menu-armseq3-ev/ 防复活窗清理（追加⑰配方）。
  2. ARMSEQ2 批 ab 节草稿 .local/menu-armseq2-ev/txt_e0246_ab.md（17677B）＝审读抽检后收编为 e0246 增补·批 ab 节底稿（改两处：节头归属改 ARMSEQ3 收编落库；验收行改为本窗复验链。事实①②③④／查库核／勘正候选／沿留移交逐字保留）。抽检：S7 四臂实参／S11 三方互证／S12 汇总（SEQ 六类 215+496+1178+49+6=1944）／S14 U4 补钉与摘要逐句对拍全符；草稿负结论地址两形抽验（0x6f8da1fb／0x6faf5ec0／0x6f354700／0x6f98b480／0x6f18cdd0／0x6f350c20／0x6f34dfa0／0x6f355cf0）：在档命中均为批 u 沿留清单提及形／e0302 名单提及形／本批自件＝own-body 零在档结论成立；阳性对照 6f351690（10 档）／6f354240（13 档）全命中。
  3. 前身任务记录 `.zcode/plans/menu-armseq-ev-20261219.md`（2326B·第一代 ARMSEQ 窗骨架·§4–§7 全部「待填」·零增量信息）＝其目标/对账/世系内容被本记录全量吸收＝**删退**（本窗收尾删除，处置记于此）。
- .local 两代工作目录（menu-armseq-ev：recon_ab/recon_callees/recon_f690/gen_ab 首版等；menu-armseq2-ev：gen_ab/gen_ab_part2/labelfix/tagfix 生成器、probe_run1..13 迭代读数、e0246.head.md／ledger.head.md／tr-glue.head.md 三档头、txt_e0246_ab.md 节草稿）＝原样留置不入仓备考古（越任务面草稿不接手）。

## 4 证据 ID / 资源 / REA 依赖

- 证据：E-0246（增补批 w 为任务面直接上游：B_NN 30 组 SEQ／四体 741 条／F690_SEQ 215／DISP_6f3519c0_P3 49；批 v JUMPTBL／P3；批 u③ 合并读数；批 x id10/11 直调方；join 档 E-0255/e0231/e0213/e0340/E-0109/E-0234/e0210/e0211/E-0102/e0002/e0122/e0255/e0333/E-0213/E-0328/E-0248/E-0294/E-0245/E-0329/E-0263/E-0313/e0083/e0209/E-0177/E-0311/e0328/E-0340/E-0278 等·详见批 ab 节查库核与事实行）。
- 资源：testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a）零桥 capstone＋PE 直读。
- REA：**零 job**（红线）；R493 登记表 hosts.rs 与批 w 探针源作三方互证第二/第三方（S11）。

## 5 实现范围（纯取证零 crates）

- e0246.md 增补·批 ab 节（批 ab 四事实①–④＋勘正候选四笔＋验收＋沿留移交）；事实①＝FUN_6f351690 真体 215 条逐句＋SEH 面（R493 沿留②闭合＋沿留④前半补钉 ret 站 0x6f3518f6）；事实②＝直接 callee own-body 35 体 1178 条（32 新钉＋3 引用即闭；斜杠命令名表 0x6f98b480＋跳表 0x6f3549a4）；事实③＝臂宿主首批 24 体 496 条三方互证＋行为面新钉四族（R493 沿留①首批）；事实④＝id28 P3 逐句 49 条＋第二入口/取值器＋63 主体界三通道（沿留④后半补钉）；勘正候选＝批 w①②机读坐实／e0333⑦ 区间尾记法／R493 任务记录 U4 读法精化／站钉注记口径。
- 两新件收编入库（字节恒等）；台账 R494 节；tr-glue 前沿 R494 置顶行；本任务记录。
- crates/ 零触碰；EVIDENCE.md 零触碰（E-0246 开发行不动·取证窗先例 R491 同）。

## 6 未决项／沿留移交

（=e0246 批 ab 沿留移交，R495 起按需域窗）①臂宿主余批 6 体语义站钉与结构面（id {1,2,6,13,15,25}＝415 条）②语义名待钉族（getter 0x6f399630/0x6f399430·谓词 0x6f350af0·发送 0x6f34dfa0·回显 0x6f355cf0·事件 0x6f241ea0·位测 0x6f1c4fb0·臂体 callee 六件）③二级 callee own-body 按需（0x6f30f2f0 等）④特支/域臂四体 741 条语义站钉⑤X 面七体 SEQ 转录＋P3 两 callee（0x6f356bf0/0x6f356900 extent 未钉）⑥第二入口调用方 0x6f02842e 宿主语义＋全局 0x6fb689cc 业务名⑦运行期（归他机）；承原样＝R493 沿留③维持。

## 7 验证结果

- probe_e246ab_armseq_ev.py 744/744 PASS＝--check 双跑 CHECK SAME 同哈希 a3bbf849…12ae＋--write 复核 SUMMARY EXISTS IDENTICAL exit 0（摘要 132605B 纯 LF 1477 行 sha256 59fa4daf…66c·探针源 170035B 纯 LF sha256 d512fda5…5c1）＝本窗复验链全绿。
- 三共享档由构造脚本增量生成（BLOBFILE·显式 --base 2d6ef4608）：e0246.md CR 守恒（blob 纯 LF·插位消费注记·批 v 之前·锚唯一断言）／台账尾追加 R494 节／tr-glue 动态锚第一条前沿行 1:1 前插＋未触区字节恒等断言。
- cargo 面不适用（纯取证零码·索引 token 零触碰·EVIDENCE.md 零触碰）；evidence_index_format 未跑（未改索引）。
- 全量未跑（多窗口令）。

## 8 续棒 R495（2026-12-19·R494 沿留①主面＋⑤闭合·纯取证零码）

### 8.1 目标与对账

- 调度续棒令：主面＝R494 沿留①「臂宿主余批 6 体 own-body（id {1,2,6,13,15,25} 415 条）」；余力⑤「X 面七体 SEQ 转录＋P3 两 callee 0x6f356bf0/0x6f356900 own-body」。两件全做，落批 ac。
- 开工 fetch 后 HEAD==origin/main==5bee52f933（R494 落库点·本窗前刀）零前移；台账末节现读 R494（**行首锚 `^## R\d+（` 读末节**——本窗 R494 节内含「## R494」引用串，通配 `## R\d+` 末位匹配会撞节内引用串＝教训一笔：台账末节读取锚必须行首＋全角括号）；取 R495；撞号 pickaxe（「## R495」／「增补·批 ac」）全库零命中；件名 probe_e246ac_armseq5_ev.py／e246ac-armseq5.txt 全库零占用；批字母顺延 ab→ac（本批自产新件·无收编命名约束）。
- 避让窗核态：BATTLE-CARRY18-EV（sess_b5bbb454／sess_7edfa96e idle）盘面在途件 ?? probe_battle_carry18_ev.py；RENDER-SDBHOST14-EV（sess_54cc3dbc unknown）盘面在途件 ?? probe_render_sdbhost20_ev.py＋?? evidence/summaries/render-sdbhost20-ev.txt——四件零触碰零卷入。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S0 同值）。

### 8.2 查库先行

- 6 臂：extent＋census 批 w 事实②既档（e0246.md:495 行含六臂全形）；SEQ 元组＝批 w 探针源 B_NN 既档（机械解析 30 列表）；id1 行注 join（e0335＋0x6f1c3330 e0256 同族＋事件载荷 [+0x15]/[+0x18] 读站）在档可机读坐实。
- P3 两 callee：e0311 身份 join 既档（SetMultiboard@0x6f356bf0／SetLeaderboard@0x6f356900·[gui+0x3ac]/[+0x3a8]）；caller join e0246:386（TimerDialogDisplay 刷新对）＋e0335:45（总分发尾段）＋e0311:136/222（MultiboardDisplay 链）＝own-body SEQ／extent 零在档空洞成立。
- X 七体：extent＋E8 站表＝批 ab 探针 EXT 既档（机械解析 7 行）；own-body SEQ 零在档（R494 沿留⑤正是本面）。
- 阳性对照 6f351690（10 档）／6f354240（13 档）全命中。

### 8.3 实现范围（纯取证零 crates）

- 探针 `evidence/parsers/probe_e246ac_armseq5_ev.py`（120380B·生成器机械产出）＋摘要 `evidence/summaries/e246ac-armseq5.txt`（15947B 纯 LF）＝S0 身份／S1 六臂三方互证／S2 P3 两 callee（extent 新钉＋join 机读坐实）／S3 X 七体转录＋EXT 逐条对拍／S4 语义站钉（id1 join＋六臂 call 站表＋25 枚标签）／S5 15 主体界三通道／S6 汇总。
- 流水线（留 .local/menu-armseq3-ev-r495/ 不入仓）：explore5.py（侦察：P3 真界 ret 后垫＋次序言形判定·X 早退形识别）→ recon5.py（15 体 BODIES/BOUND/SEM 全机械产出→recon_out5.json 109429B 双跑同哈希 0766bdb2…9a7）→ gen5.py（pprint 注入模板→探针）。
- e0246.md 增补·批 ac 节＋台账 R495 节＋tr-glue 前沿 R495 置顶行＋本记录续笔。

### 8.4 关键读数

- 六臂：id1 0xC9/67（E8 10·间接 0）／id2 0xCA/61（4/1）／id6 0xE0/66（6/1）／id13 0x96/55（6/0）／id15 0x55/33（4/0）／id25 0x1DA/133（13/3）＝415 条；进入通道 E9 站 {0x6f351a56/0x6f351a5f/0x6f351a68/0x6f351ac2/0x6f351b01/0x6f351a32}；A2/A6 零垫直接邻体（A2 next3=8b ff 热补丁垫形／A6 next3=55 8b ec）。
- P3 两 callee：PLB 0x6f356900 [0x6f356900,0x6f356a3d) 0x13D/99 条·ret 4@0x6f356a3a·垫 3cc·次序言 0x6f356a40；PMB 0x6f356bf0 [0x6f356bf0,0x6f356d63) 0x173/114 条·ret 4@0x6f356d60·垫 13cc·次序言 0x6f356d70；PMB 尾段 E8 0x6f356d56→PLB；PLB 进入 E8 5 站／E9 1 站 0x6f22bdd7；PMB 进入 E8 7 站／E9 0。
- X 七体 859 条；早退形三体 ret 恰 2（X_2a2300 {0x6f2a233a/0x6f2a23c4}／X_392060 {0x6f3920c6/0x6f392133}／X_356ac0 {0x6f356bde/0x6f356be7}）。
- 三通道全 15 体：外入 E8/E9/jcc 体内中段 0·条件外跳 0·无条件外跳 0·尾指令全 ret。

### 8.5 验证结果

- probe 95/95 PASS（S0 1＋S1 14＋S2 12＋S3 23＋S4 9＋S5 33＋S6 3）＝--write 双跑（WRITTEN→EXISTS IDENTICAL）＋--check 双跑 CHECK SAME 同哈希 4eb177c5…a135＝SEQ 合计 1487 条全元组机读复钉。
- 首跑红两笔全模板侧类型错（S3 EXT 行 e[6] int 对未 hex 化／S4 e8_tgts int 集用 hex 串比较）＝修 gen5 模板重出后全绿；产品证据零改动。
- capstone 版本坑一笔：`Instruction.bytes` 为属性非方法（`i.bytes()` TypeError）；ret imm16 长度算术＝ret4=3B 非 +2（extent 右界）。
- cargo 面/evidence_index_format 不适用（索引 token 零触碰）；全量未跑（多窗口令）。

### 8.6 未决项／沿留移交

＝e0246 批 ac 沿留移交（R496 起·按需域窗）：①六臂语义名族＋待钉 11 靶＋名沿留 0x6f7716ba②六臂间接 call 槽语义③A25 六面板位形 &0x200（E-0328 域窗）④P3 callee/X 体二级 call 靶 own-body 按需＋PLB e9in 宿主 0x6f22bdd7 所在体⑤X 七体逐句语义转录⑥特支/域臂四体 741 条语义站钉（承原样）⑦运行期（归他机）＝承原样＝R494 沿留②③④⑥。**R494 沿留①⑤就此闭合**。

## 9 续棒二 R496（2026-12-19·R495 沿留①主面＋②闭合·纯取证零码）

### 9.1 目标与对账

- 调度续棒令：主面＝R495 沿留①「六臂语义名族（id2/id6/id13/id15/id25 行为语义＋待钉 11 靶＋名沿留 0x6f7716ba）」；②「六臂间接 call 槽语义 {A2 [eax+0x6c]／A6 [edx+0x6c]／A25 [edx+0x74]×2＋[eax+0x68]}」。两件全做，落批 ad。
- 开工 fetch 后 HEAD==origin/main==5e7bbe309（班中前移两笔 ee2f87d52 battle 双派通报笔＋5e7bbe309 render R221＝四目标档零交集核证＋两基点 blob 恒等核验＝blob 自 5e7bbe309 重建·显式 --base）；台账末节现读 R495＝取 R496；撞号 pickaxe（「## R496」／「增补·批 ad」）零命中；件名 probe_e246ad_armseq6_ev.py／e246ad-armseq6.txt 零占用；批字母顺延 ac→ad（自产新件）。
- 并派写码窗 BATTLE-CINEGATEPOL-W（game_hud 系·裁定落 e0328）＝e0246 归本窗独占编辑（未涉 e0328）；盘面 render-sdbhost20 M×2＝SDBHOST14 autocrlf 幻影态（其 R221 已注明）零触碰。
- Game.dll sha256 e04d1716…0c3a 动前一致。

### 9.2 查库先行

- 待钉 11 靶：9 靶 own-body/extent 零在档（空洞成立·本批新钉）；0x6f1206e2＝Storm!#506（e0221）／0x6f7716ba＝MSVCR120!memset（e0133/e0169）＝IAT 机读复核不入新钉；0x6f34f8b0（e0196①＋e0333②）／0x6f34f820（e0333③）／0x6f3b3f40／0x6f3b3de0（e0333:276/436＋e0211:1298 HUD 域 [reg+0x78] 接收族）＝身份 join 在档·own-body 不取。
- 六臂语义 join 在档点：e0231 L144-146（case1/case2）＋e0325f L163-164（case7 码表）＋e0223ev86（0x6f391010 fp=0x188 R/W）＝id2 全语义已在档可机读坐实。

### 9.3 实现范围与关键读数

- 探针 `evidence/parsers/probe_e246ad_armseq6_ev.py`（74766B）＋摘要 `evidence/summaries/e246ad-armseq6.txt`（11211B 纯 LF）＝S0/S1 七体 own-body/S2 串表＋IAT＋双表/S3 六臂语义站钉/S4 间接槽/S5 体界三通道/S6 勘正候选。
- 流水线（.local/menu-armseq3-ev-r496/）：dump_arms.py（五臂 SEQ）→explore6.py（七 callee 侦察·无缝拆分发现）→recon6.py（recon_out6.json 双跑同哈希 ab920696…530）→gen6.py。
- 六臂语义：id2 类型化消息臂（码表三支机读＝4→改名前缀＋成文／{5,6,0xa,0x12,0x13,0x17}→成文／余→退）·id6 延迟带公告臂（四串名直读）·id13 [CGameUI+0x230] 槽表重建臂（0x6f39bd90 追加体＝{槽,值+毫秒时标 0x6f154d30}）·id15 单点移除臂（0x6f391010·arg2 未读）·id25 五 tooltip 切换臂（五能力槽＋{…}×{_UBER} 十串直读·[CGameUI+0x1d0] UBER 门·tooltip 惰取对/行装填对 e0333 join）·id1 补遗（0x6f33bc20 声音播放/Storm!#506/memset）。
- 真界勘正：0x6f2a1ba0 raw walk 268 条＝缝合假界（穿跳表数据区＋FUN_6f2a1ec0 序言）→真体 [.,0x6f2a1e88) 0x2E8/231（5×ret 0x10）＋跳表 8＋字节表 20 数据区＋FUN_6f2a1ec0 [0x6f2a1ec0,0x6f2a1ed9) 0x19/10 独立体（3 外部 E8 入口）＝截断判据「体内 jmp [e*x*4+imm] 操作数落 extent 内」（R553 缝合假界族新变体）。
- 七 callee own-body：0x6f39bd90 0x7C/53／0x6f391010 0xC6/82／0x6f38d130 0x13/8（0x6f38d030 包装）／0x6f29c860 0x27/15（[+0x274] 名串 setter·Storm!#501 cap 0x30）／0x6f2a1ba0／0x6f2a1ec0／0x6f30db40 复钉↔批 ab SEQ 恒等（读法精化＝(ecx=槽)→0x304 stride +0x2dc byte）。

### 9.4 验证结果

- probe 77/77 PASS（S0 1＋S1 16＋S2 21＋S3 18＋S4 4＋S5 16＋S6 1）＝--write 双跑＋--check 双跑 CHECK SAME 同哈希 535b3b8c…f412；SEQ 合计 414 条。
- 首跑红两笔全模板侧：批 ab K_30db40 seq 提取正则败（op_str 含 `]`＝括号配平提取法）／CODEMAP JSON 键 str×%x 格式。
- 勘正候选 4 笔（e0231 码集缺 0x0a／e0231「媒体停」vs e0129／ac 0x6f30db40 join 读法精化／ac「A25 六面板位形」叙述误读＝五能力槽）。
- cargo/evidence_index_format 不适用；全量未跑（多窗口令）。

### 9.5 未决项／沿留移交

＝e0246 批 ad 沿留移交（R497 起）：①0x6f2a1ba0 成文引擎 case 八臂逐句②0x6f30e020/0x6f04efb0 单例查询族 own-body③[CGameUI+0x230] 处理器槽对象业务名＋五 helpers own-body④五能力命令 id 装载方＋UBER 门写方⑤e0231 勘正候选①②裁定⑥特支/域臂四体语义站钉（承原样）⑦运行期（归他机）＝承原样＝R495 沿留③余件④⑤⑥⑦。**R495 沿留①②就此闭合**。
