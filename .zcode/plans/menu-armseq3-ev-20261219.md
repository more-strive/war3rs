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
