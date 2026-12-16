# 任务记录：RENDER-TAIL4-EV（render·worldrender 台账 R124·e0264 域件·纯取证零码）

- **目标**：消费 R123 沿留移交「第 122 轮（RENDER-TAIL3-EV）沿留①–④原样接转」之①②＝bd830 其余 callers 站语境体级＋ca630 池 0x6fbba124 归属域与 0x6f95d448 类名。接棒窗（前身 RENDER-TAIL3-EV sess_7bafd265 R122 后停轮卸出；开工 ListSessions+ReadSession 核现态＝idle 无复活撞车）。
- **证据 ID**：零新 E-ID；增补落 `docs/evidence/e0264.md` 增补十九（同档增补十八基础上的 callers 语境闭面＋池归属域）。查库命中引用＝增补十八／E-0140 事实①（九宫矩阵）／E-0097 勘误②（槽序）／E-0055（FUN_6f04d150 分配器族）／e0223 R97⑤·L900·L902（bd830 三站在档语境）／R120 落码面②。
- **资源/REA 依赖**：零 REA job（零桥 PE 直读＋capstone 全程）；testdata\WarcraftIIIFrozenThrone\Game.dll sha256 e04d1716…0c3a（探针 S0 断言双符）。
- **开工对账**：fetch 后本地 HEAD d8db691d（领先 origin/main f18c261a 一笔＝班中 RENDER-MTX3-EV R123 先落）；台账末节现读第 123 轮＝取号 R124 零撞号；盘面 M 三件（audio-asset-ledger/e0264/tr-audio）＝BLOBFILE 提交陈旧工作树基形态（diff 全为「删除已落库内容」）＝零触碰、读档一律走 HEAD blob；前身窗 sess_7bafd265 idle＝任务面未被消费。
- **实现范围（定谳面）**：
  1. bd830 callers 五站语境体级（9 站总谱余面全闭）：懒建臂三联 FUN_6f2ca570/FUN_6f2d33f0/FUN_6f2dd920（容器 {+0x340/+0x33c/+0x338}→懒建 [this+0x2fc]（0x6f979e58 类·FUN_6f2e1700(frame,0x1a,this,1) 绑定）→bd830(frame+0xb4, slot=6, 0.1f, 0.1f, 1)→bd630(+0xb4,1)）；九宫角选择臂 FUN_6f2e4bd0（this+0xb4 内嵌子对象→x 维 vt+0x18+arg1 comiss 0.8f([0x6f97b49c]) seta bl／y 维 vt+0x1c fsubr arg2 comiss 0.0f([0x6f950d84]) seta al→四分支 {bl,al}→slot {0,6,2,8}＝E-0140 九宫/E-0097 槽序三方对合→FUN_6f0bcb50 条件失效薄体→bd830(角slot, arg1, arg2, 1)）；CInfoBar 构造体 FUN_6f380f40（vt 0x6f99197c·RTTI '.?AVCInfoBar@@'·bd8a0/bd960/bd7c0 相对锚通道→五子对象 0x6f090a60 全局类族→Storm 0x6f120628 分配五站 {0x134/0x148/0x124/0xe8/0xc4}→bd830([edi+0x14c], slot=8, 0.6f, 0.0f, 1)）。
  2. 池归属域与类名闭：0x6f95d448 RTTI＝'.?AVCFramePoint@@'；**勘误候选登记（不翻原文·归 e0264 归属窗）＝增补十八「vtable=0x6f95d45c（CFramePoint 基类）」类名标注反置＝0x6f95d45c 实为 CFramePointAbsolute·0x6f95d448 才是 CFramePoint 再基类**；池 0x6fbba124 落 .data 无文件 backing 区＝运行期 BSS 单例；静态初始化器 FUN_6f09d4d0 四池族（0x6fbba124←eh 0x6fb7cc78 与 ca630 同源）＋薄桩 FUN_6f098940＋尾跳桩 0x6f944030/安装站 0x6f002f50；imm32 引用普查 .text 恰 6 站＝消费面全图；ca5b0 补形（元素尺寸 0x28·删除器标识 0x6f95d480·释放器 0x6f04d1f0）。
- **未决项（沿留移交·第 125 轮起）**：R122 沿留③④原样接转（消费注记十沿留②–⑦＝U-2..U-8＋U-8 产品侧接线归消费刀）；本窗新增五件＝CInfoBar 初始化两体（FUN_6f381530/FUN_6f381bf0）与 [edi+0x150] 锚面链被调／站④内嵌子对象接口三方法体（vt+0x10/0x18/0x1c）与 FUN_6f0bcca0 前置体／池域三邻函数（0x6f04d0a0/d0e0/d1f0）与 0x6f77121f 安装器·0x6f944030 桩族运行期语义（他机）／ca5b0 元素尺寸 0x28 与删除器标识 0x6f95d480 类归属／三臂宿主大 this 类身份与 0x6f979e58 RTTI 名空洞——全按需。e0302 域余件归 MTX3 系窗原样。
- **验证结果**：探针 `evidence/parsers/probe_render_tail4_ev.py` **141/141 PASS**（S0 sha 门＋S1 五站宿主定位＋S2 同构三联＋S3 九宫角臂＋S4 CInfoBar 构造＋S5 RTTI 四枚＋S6 池归属域＋S7 float 常量族＋S8 callers E8+E9 双码恰 9 站/dword 零引用）；`--write` 双跑＋`--check` 双跑同哈希 sha256 `93ef9747c9a9a4b1ab15c559de4a630e8bd82c68aaa262d879a8376e64b8a6ea`；摘要 `evidence/summaries/render-tail4-ev.txt` 纯 LF。自检红一轮＝S3 站窗宽度两笔（14→12→11 条·窗头落分支尾）逐笔真字节修正＝「自检红先核自己钉值」先例续证。纯取证零 crates＝cargo 门不适用；全量未跑（多窗口令）。
- **账目**：docs/evidence/e0264.md（增补十九·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/worldrender-parity-ledger.md（R124 节·同口径）＋docs/tracks/tr-render.md（前沿行第 124 轮置顶·第 123 轮降前序·同口径）＋探针/摘要两新件＋本任务记录新件（LF）＝工作件留 .local/render-tail4-ev/（recon1–3 脚本/五站 dump/池域 dump/blob 件）不入仓＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝crates/ 零触碰＝他窗在途件零触碰零代修零卷入＝本刀落库即收班不自任接续。

## R125（第二刀·同窗自任接续）

- **目标**：R124 落库后避让核过（ListSessions＋git log＝render 线全 idle 无窗在做 e0264 域）同域沿留静态可闭四件＝消费注记十沿留 U-2/U-4/U-5/U-6（R122 沿留③份额）。落位基点 b116ff17＝取号 R125 零撞号。
- **证据 ID**：零新 E-ID；增补落 `docs/evidence/e0264.md` 增补二十。查库命中引用＝e0223:763（CLayoutFrame 次基 PMD=(180,−1,0)）＋e0264 增补九 A/B（'Adro'＝CAbilityCargoDrop vt 0x6fa1365c）＋E-0310 Q2（FUN_6f3f6920 能力数据取值族）＋e0231:1626/e0250:45/671/852/920（FUN_6f03d790 多面在档）＋E0281-ANIMHLP-EV（FUN_6f6ebeb0 同构对合）。
- **实现范围（定谳面）**：
  1. **U-2 全闭**：CWorldFrameWar3 +0xb4 副基类名＝**CLayoutFrame 次基**（COL 0x6fa86c34→CHD {n=6}→BCD 链 {CWorldFrameWar3, CFrame, CLayer, CObserver, TRefCnt, CLayoutFrame@where=180}＝e0223:763 同构对合）；副表 0x6f98ddb8 9 槽逐槽体全形（slot0 rect 全局带广播 {0x6fb66358/0x6fb66360=2.1250238f/0x6fb66368..77}/slot2 MI thunk（sub ecx,0xb4+jmp 0x6f361130）/slot3 [+0x54] 旗写两支（bit6 门→FUN_6f0a1600 或置 1）/slot4 rect getter（[+0x54] 门→movdqu [+0x44] 16B）/slot5 +0x60 变化传播臂（eps=2.3841858e-07）/slot6/7 [+0x60]×[+0x58]/[+0x5c] 薄积/slot8 主对象 bit3 位读）；**rect [+0x44] 16B 写方＝FUN_6f0bd920**（22 条·旗站 [+0x54]=1＋movdqu 写站 0x6f0bd93e＋[+0x64] 脏门→0x6f0bc8d0）＝slot4 getter 配对（子对象邻域写站零负结论通道）。**勘误候选＝消费注记十「CTextArea」暂称正名 CLayoutFrame 次基**（与 R124 站④九宫角臂内嵌子对象同类）。
  2. **U-4 全闭**：vt+0x3cc/0x3d0 两薄 getter 全形（`*out=[ecx+0xf8]`/`[ecx+0x100]`）；**[Adro+0xf8]/[+0x100] 写方＝基 ctor FUN_6f3cc960 两站（0x6f3cc9af/0x6f3cc9c4）初值 [0x6fbb81d4]（BSS 空句柄全局）＝双句柄对形态 {+0xf4,+0xf8}/{+0xfc,+0x100}＝「卸在 Adro 目标点坐标」读法存疑勘误候选（不翻原文）**；**[cargo+0x50] 写方＝ctor 链层 2 FUN_6f3cac90 站 0x6f3cacfb 初值 0**＝「能力数据主字段号」槽（ctor 缺省 0→运行期装载链写实际字段号〔静态闭包外·负结论双通道〕→FUN_6f3f6920/FUN_6f3f7410/FUN_6f3f78b0 按号取值族）；ctor 链全图 FUN_6f555200→6f3cc960→6f3cca20→6f3cac90→6f3cd9a0。
  3. **U-5 闭**：FUN_6f38e220 全形 21 条＝2 幂上取整体（n&(n−1) 迭代·<1→cmovb 1）＋≥0x40 支 [pool+0xc]=0x40 上限写＝与 FUN_6f6ebeb0 同构对合。
  4. **U-6 销案**：FUN_6f03d790 e0231/e0250 多面在档＝「未在档」沿留陈旧·查库核转零新取证（FUN_6f03b720 位置拷贝读法维持）。
- **未决项（沿留移交·第 126 轮起）**：R122 沿留③余项（U-3/U-7/U-8 全运行期面）原样接转；本刀按需微项七件（FUN_6f0a1600 全形/FUN_6f0bd310 数学臂/FUN_6f0bc8d0 脏传播/FUN_6f0bd7e0 setter/FUN_6f0bc910 门体与 [0x6fbba120]/0x6fbb81d4 空句柄全局语义〔运行期〕/[cargo+0x50] 运行期装载链写方〔装载域窗/他机〕）；增补二十 B「双句柄对」与增补十九「CFramePointAbsolute」两勘误候选归 e0264 归属窗裁定；e0302 域余件归 MTX3 系窗原样。同域余面全为运行期/按需微项＝无下一件可独立闭合＝本刀落库即收班。
- **验证结果**：探针 `evidence/parsers/probe_render_tail4b_ev.py` **60/60 PASS**（T1 六链/T2 副表 9 槽/T3 旗写与 rect 写方/T4 粒度体/T5 vt 槽体/T6 ctor 链）；`--write` 双跑＋`--check` 双跑同哈希 sha256 `5adc22469ea278867c34d8ed731673fa21ac8ccf2bd8c9ff7cda7e6acc421dff`；摘要 `evidence/summaries/render-tail4b-ev.txt` 纯 LF。自检红一轮四笔全自身钉值缺陷（thunk imm32 形 81e9b4000000 非 ff 形/capstone bare ret 尾空格 strip）＝「自检红先核自己钉值」先例续证。纯取证零 crates＝cargo 门不适用；全量未跑（多窗口令）。
- **账目**：docs/evidence/e0264.md（增补二十·BLOBFILE 自 HEAD blob b116ff17 纯 LF 尾追加·显式 --base）＋台账 R125 节（同口径）＋tr-render 前沿行第 125 轮置顶·第 124 轮降前序（同口径）＋探针/摘要两新件＋本记录追记 R125 节＝工作件留 .local/render-tail4-ev/ 不入仓＝零触碰他窗面。

## R127（第三刀·续棒令接续·纯文档核转窗）

- **目标**：调度续棒令（R125 沿留现读顺延第一未闭件）＝R126 已被 RENDER-MTX4-EV（e0302 域·35ae86bb）取走＝本窗面路由维持 e0264 域＝R125 沿留②七件微项逐件查库＝**五件在档命中即引（核转闭账·零新取证）**＝刀形纯文档核转（零探针零 REA job·PREFS-ERRARCH-EV 同形）。落位基点 35ae86bb＝取号 R127 零撞号。
- **查库命中（五件核转）**：FUN_6f0bc910＝e0116:66「四分量瀑布求解体」；FUN_6f0bd310＝e0140:24 槽0「矩形提交+位掩码失效分发」全形（＝增补二十 slot0 广播链 join 闭·R125「数学臂」欠精确名按在档语义正名·登记不翻原文）；FUN_6f0bd7e0＝e0223:30「尺度 setter」；FUN_6f0a1600＝e0223:71「宿主矩形钳制」；[0x6fbba120]＝e0116/e0140「求值失败哨兵 DAT_6fbba120」。＝沿留陈旧二度实锤（继 U-6）。
- **归属精化**：FUN_6f0bc8d0 体级空洞归 **E-0140 域窗**（e0140:56 定性＋e0209:147 移交链在档＝非 e0264 份额·零重证零代取）。
- **维持项**：0x6fbb81d4 语义与 [cargo+0x50] 装载链＝运行期面原样；三勘误候选（CFramePointAbsolute/CTextArea 正名/Adro 双句柄对）照录归对账窗裁定（字节级证据已在档＝输入完备）。
- **验证结果**：纯文档核转窗零码零探针＝cargo 门不适用·无新套件；R124/R125 两探针不受影响（钉字节不钉文档措辞）；查库引用行号（e0116:66/e0140:16·24·27·43·56/e0223:30·71/e0209:87·126·147/e0139）在档可溯。全量未跑（多窗口令）。
- **账目**：docs/evidence/e0264.md（消费注记十一·BLOBFILE 自 35ae86bb HEAD blob 纯 LF 尾追加·显式 --base）＋台账 R127 节（同口径）＋tr-render 前沿行第 127 轮置顶·第 126 轮降前序（保形拼接＝MTX4 的「前序 **世界渲染线」变形行零改写接续）＋本记录追记＝工作件留 .local/render-tail4-ev/ 不入仓＝零触碰他窗面。
- **沿留移交（第 128 轮起）**：U-3/U-7/U-8 运行期面＋FUN_6f0bc8d0 归 E-0140＋运行期两件他机＋e0302 余项归 MTX3 系（R126 沿留①–⑤原样）＝**e0264 域沿留就此全数闭账或归属清晰**＝本刀落库即收班不自任接续。

## 收口确认（调度零行为核转收班令·2026-12-16）

- **触发**：调度续跑令（worldrender 台账已推进 R128＝RENDER-MTX5-EV·e0302 域）＝要求确认 e0264 域无未闭件后零行为核转收班落库任务记录。
- **现读核验（fetch 后 origin/main=5834ecaa）**：台账末三节 [126, 127, 128]＝R127（本窗第三刀·301ee600）在仓且 R127 后无新增 e0264 域定谳节；301ee600 在 origin/main 祖先链（merge-base --is-ancestor 通过）；R128＝e0302 域（MTX5·本窗面路由勿取项）。
- **闭账裁定（账目清单照录·引用 R127 沿留移交在档文本）**：e0264 域余面全部归属清晰＝①U-3 g1 两旗业务名/U-7 feb0 产品承载（归接线窗）/U-8 drop_one 运行期含义＝全运行期面（本机静态不可闭·他机/运行期窗份额）；②FUN_6f0bc8d0 体级空洞＝归 E-0140 域窗（e0209:147 移交链在档）；③0x6fbb81d4 空句柄全局语义与 [cargo+0x50] 运行期装载链写方＝运行期面（他机/装载域窗）；④三勘误候选（增补十九「CFramePointAbsolute」/增补二十 A「CTextArea 暂称正名」/增补二十 B「Adro 双句柄对」）＝照录维持「登记不翻原文·归对账窗裁定」（字节级证据已在档＝裁定输入完备）；⑤e0302 域余项＝归 MTX3/MTX5 系窗（R126 沿留①–⑤原样）。＝**无静态可闭件遗留＝零行为核转收班成立**。
- **本窗三刀终账**：R124 `b116ff17`（bd830 callers 五站语境＋池归属域·探针 141/141）＋R125 `eac5d9e4`（U-2/U-4/U-5/U-6 四件全闭·探针 60/60）＋R127 `301ee600`（沿留②查库核转闭账·零新取证）——均推 origin/main；e0264.md 增补十九/二十＋消费注记十一、台账 R124/R125/R127 节、tr-render 前沿行三轮置顶、两探针两摘要均在仓。
- **零行为声明**：本节为纯文档收口注记（零取证零码零探针零 crates·共享档零触碰＝仅本任务记录追加）；调度后续勿再派 e0264 域续棒（面枯竭＝余项全为运行期/归属清晰件）。
