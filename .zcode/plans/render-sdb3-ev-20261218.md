# RENDER-SDB3-EV 任务记录（2026-12-18/19·render worldrender 线纯取证窗 w44 第204轮·零码）

## 目标

SDB 退休世系（SDBTAIL→SDB2→SDB2B/SDB2C→SDBHOST 系四棒全退休）接续新窗，消费 worldrender 台账
R202 节（RENDER-SDB2C-EV af186cc7）沿留移交「新增按需①②③④」＝0x6f6d5220 名查余两站宿主
（0x6f6d0b0c/0x6f6d51eb·宿主走查）＋0x6f6d65a5 宿主（kind 0x20 thunk 上游·无 cc 界走查）＋
FUN_6f6c7a00 校验和体 own-body（R202 extent+census 级→体级）＋死码链 callee own-body
（0x6f6cd980/0x6f6dbc30/0x6f6ca690/0x6f6d3500）。纯取证零码·零桥 capstone＋PE 直读。

## 证据 ID 与资源/REA 依赖

- 主档：docs/evidence/e0300.md 增补七十节（本刀新登记·撞号让号＝原取增补六十九被
  RENDER-SDBHOST3-EV 先落库保号）。
- 既档 join（零重证）：e0281 定谳E/H（FUN_6f6d6530 族×域分派器·域二次表·0x2f→FUN_6f6d0b00
  「域 0x15|0x16 条件+哨兵」·哨兵 FUN_6f6e81f0·族 7 0x30→FUN_6f6d0ab0·走查器 FUN_6f6d5f60）
  ＋e0249（FUN_6f6d0ab0 shadow 域 getter·'none'/'_' 占位门·vt+0xc0=FUN_6f754810 链）＋
  e0314/e0099（cookie 尾）＋R200/R202 既档（0x6f6d5220 名查 callee 站级·caller 谱 5 站·A/B/C
  孪生对·kind 谱）＋0x6f17bc20 0x68a 带（R320 join）。
- 零 REA job（零桥 capstone＋PE 直读）；源数据＝testdata/WarcraftIIIFrozenThrone/Game.dll
  sha256 e04d1716…0c3a（探针 S0 动前实跑一致）。
- 探针 evidence/parsers/probe_render_sdb3_ev.py（本刀新件）＋摘要
  evidence/summaries/render-sdb3-ev.txt（本刀新件）。

## 对账与号位

- 任务书快照 HEAD=14534736·开工 fetch 后现读 6a322831（班中 MENU-SCRIPT2-EV 续棒一 386e14de
  R480＋RENDER-SDBHOST3-EV ad15bd01 R203 两笔前移）。
- 面路由现读 R202 节沿留移交＝本窗面；R203 节（SDBHOST3·R201 沿留①核心域八件 own-body）沿留③
  「R202 新增按需①②④承原样」确认本面未被消费＝零址重叠双自核互列避雷对合。
- 撞号让号：台账 R203 被占→改取 R204；e0300 增补六十九被占→改取增补七十。
- 他窗在途件（BATTLE-CARRY8-EV 族 probe_battle_carry8_ev.py/battle-carry8-ev.txt、
  DOTA-CMDBAR4-W）零触碰零卷入。

## 实现范围（定谳面·e0300.md 增补七十）

1. 站宿主① FUN_6f6d0b00 [0x6f6d0b00,0x6f6d0b4a) 74B own-body＝CUnitDB 域 0x30 处理器
   「域 0x15|0x16 条件+哨兵」（e0281 定谳E join·域号勘正候选 0x2f→机器 0x30）＝名查
   0x6f6d5220(arg1)（站 0x6f6d0b0c）命中∧arg4==0→kind 0x16｜否则 0x15→vt slot5→0x6f6e81f0
   哨兵校验→neg/sbb/inc 布尔化·census E8 恰 1 站 0x6f6d65ec∈6530 域 0x30 分派支＝活面。
2. 无缝前邻 FUN_6f6d0ab0 80B own-body＝shadow 域 getter（e0249 既档 own-body 机器坐实）＝
   vt slot5(objId,9,buf,cap)→'none'/'_' 占位门（0x6fa4adb0/0x6f962b8c 机器读）·census E8 恰
   2 站 {0x6f6d67c3∈6530 族 7 分派支/0x6f754853∈FUN_6f754810}＝双活面 join。
3. 站宿主① FUN_6f6d51e0 [0x6f6d51e0,0x6f6d5220) 64B own-body＝名查命中→0x6f6d3550 分词串门→
   0x6f6ccd40 行柄三元级联＝新钉死码候选（三通道零·0x6f6d5220 五站中唯一无消费上游）。
4. 无缝后邻 0x6f6d5220 本体 23B own-body＝kind 0x2d 名查布尔 getter（vt slot6·R200/R202 站级→
   体级）·五站宿主全归属＝R202 沿留①全闭。
5. 站宿主② FUN_6f6d6530 [0x6f6d6530,0x6f6d684f) 799B code＋跳表数据区∈extent＝族×域分派器
   拆段走查＝三表机器读（族表 10 项/索引表 7 项/域字节表 31B·机器域映射＝e0281 定谳E 域号
   0x26/0x27/0x2e/0x2f 与机器读 0x22/0x23/0x2f/0x30 有差＝勘正候选·机器读数为准）＋站
   0x6f6d65a5＝域 0x1e→kind 0x20 thunk 分派坐实（R202 沿留②闭）＋'_' 哨兵清零尾 ret 0x18＋
   census E8 恰 1 站 0x6f6d5ff9∈FUN_6f6d5f60＝活面·拆段刀形余段（族 3..9 分支）沿留。
6. ③FUN_6f6c7a00 112B own-body 全形＝变更校验和体（rol3 滚动·脏旗门）·census 复钉
   0x6f68a9a7＝R202 既档零漂移。
7. ④死码链四 callee own-body＝0x6f6cd980 19B kind 0x29 vt+0x1c／0x6f6dbc30 23B kind 0x2c／
   0x6f6ca690 23B kind 0x07（孪生同构）／0x6f6d3500 70B 双出口三次级联探测（**首 ret 假界勘正
   59B→70B＝R202 教训「extent 助手恒真尾巴＝首 ret 假界」族新例**）＝R202 D3e caller 断言零
   漂移·kind 谱扩认 {0x07/0x29/0x2c/0x2d}。
8. 新 callee 三件 extent＝0x6f6d3330 117B 首字符探测谓词（E8 恰 7 站·三连站∈d3500＋四站
   0x6f6d34xx 带沿留）/0x6f6d3550 164B 分词比对谓词（E8 恰 2 站）/0x6f6ccd40 20B＝d51e0 唯一
   下游＝死码链上游延伸候选＝业务串机器读 0x6fa4ad34/0x6f9b7c08（语义语境锚·业务名归其域窗）。

## 未决项

- e0281 定谳E 族 0 段域号勘正候选（0x26/0x27/0x2e/0x2f vs 机器 0x22/0x23/0x2f/0x30）——
  机器读数为准·归属 e0281 档窗·原文不回改。
- 0x6f6d3500 extent 首 ret 假界勘正（59B→70B）——本刀新钉自勘·教训族新例。
- 沿留移交（第 205 轮起）：①0x6f6d34xx 带 0x6f6d3330 余四站宿主②0x6f6d570b 宿主③0x6f6ccd40
  体级④0x6f6d3330/0x6f6d3550 体级⑤FUN_6f6d6530 余段（族 3..9 分支·另批成段）⑥0x6fa4ad34/
  0x6f9b7c08 业务名定名⑦R203 沿留①②（cabe0 谱十二件＋新宿主五件·域窗）＋R202/R194/R192/
  R193/R191/R190/E-0229/+0xb7/R200①④ 承原样。

## 验证结果

- 探针 evidence/parsers/probe_render_sdb3_ev.py **43/43 PASS**（零 REA job 零 War3.exe 启动/
  attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates）。
- --write 双跑＋--check 复跑同哈希 sha256 `78cf5a109579ca8fcae10a24138d4b00272f5752a6ff56885d8b707044fc03f0`
  （摘要 27486B 纯 LF）。
- SEQ 九段 capstone 机器解码零手抄（36+32+31+11+90+31+9+11+11+33+20 条·关键站钉值 110+ 笔断言）。
- 自检红十三笔全自身面机器读数为准修正（S1 ret 偏移三笔 0x45→0x47/0x37→0x3D〔补早退出口〕/
  0x12→0x14·条数七笔 34→36/33→32/25→31/13→11/33→31/11→9/12→11·D1 尾段 neg/sbb/inc 形机器
  坐实〔侦察 pins 误写 neg/sbb/neg〕·垫数 hex 字符-字节混淆 cc*12→cc*6/cc*18→cc*9/cc*22→
  cc*11＋cc*24→cc*12）。
- 同域回归九支 --check 全 SAME（sdbhost 2617bd61…／sdbhost2 35a0d616…／sdbhost3 b8d2f9cf…／
  sdb2 50d11697…／sdb2b cad3089c…／sdbtail 01a8c545…／sifld 12902bfa…／sifld2 23248ca4…／
  sifld3 f0994e70…＝零污染）。
- 纯取证零码＝cargo 门不适用；EVIDENCE.md/TRACKS.md 索引 token 零触碰＝evidence_index_format
  不适用。**全量未跑（多窗口令）**。
- 共享档账目：e0300.md 增补七十节（BLOBFILE 自 6a322831 HEAD blob 纯 CRLF 尾追加·CR 守恒
  4542+34=4576·尾终止符完整断言内置·显式 --base）＋台账 R204 节（blob 纯 LF·尾追加）＋
  docs/tracks/tr-render.md（前沿行第 204 轮置顶·第 203 轮降前序·动态锚 1:1 前插·blob 纯 LF）。
