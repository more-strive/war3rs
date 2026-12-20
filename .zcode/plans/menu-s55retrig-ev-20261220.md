# 任务记录：MENU-S55RETRIG-EV（menu 台账 R527·纯取证零码·2026-12-20·续棒窗）

## 目标

R526 节沿留移交②兑现：槽55（CLoading slot55 0x6f2bd430）重执行触发谱——帧重建/屏重建调用链
（E-0271/E-0206 域窗按需），判定「mid-body 翻转仅发生于槽55 重执行」的实际静态触发谱。

## 证据 ID 与依赖（查库先行·引用即闭清单）

- e0059③ 工厂链（0909c0 就绪门→090750→构建器→095a50→091430→slot55/slot54 三角自洽）
- e0325:920「解析时机＝每帧实例化尾」；e0169:129 两 vcall 站登记（0907c3 主/0604c0 次）
- E-0225② FUN_6f090750 callers 恰四＋+0x100 按型默认包装；E-0063 SetScreen 20 调用方＋ECX 约定＋
  六常量表（SetScreen(1)=载入流两站既档）；E-0008 屏幕状态机＋描述符表 0x6fb69040；e0013 24 薄壳工厂表
  （Loading=CLoading 0x1f8·构造包装 0x6f2a7ac0）；R595 SLOT5DEEP-EV2（FUN_6f284f90 237B/77 extent join）；
  R525（0x6f1577e0 锁原语）；R251/R252（0x6f05f710 'Engine %x' 真宿主）。
- 零新 REA job；目标二进制 Game.dll sha256 e04d1716…0c3a（动前实跑一致）。

## 实现范围（取证面清单）

1. **[reg+0xDC] 虚分派站全谱（机器穷尽）**：call/jmp [reg+0xDC]（mod=10 正位移成员形）全 .text 恰 25 站
   （25 call/0 jmp·宿主全 resolving）＝CLoading 语境唯一站 0x6f0907c3∈FUN_6f090750；余 24 站他类同位移槽。
2. **e0169「次要虚调站 0x6f0604c0」勘误候选**：实字节 ff 55 dc＝`call [ebp-0x24]`（负 disp8 栈槽·dc 字节
   巧合·非成员虚调）；f603b0 另一间接站 0x6f060479＝`call ebx`＝0603b0 从谱中摘出（归属窗复核）。
3. **FUN_6f0603b0 展开**（e0169「登记不展开」空洞闭合）：326B/113/15 call；E8 caller 恰 1＝0x6f05f833∈
   0x6f05f710（'Engine %x' 真宿主·EvtSched 域既档）＝域归属 EvtSched 语境体。
4. **FUN_6f090750 复验**：159B/64·间接 call 恰 2 {slot55/slot54}；E8 callers＝5 站 4 宿主
   {0909c0×1/094510×2/0957b0×1/095cb0×1}＝E-0225「恰四」宿主级 join＋站级 5 本窗补钉。
5. **SetScreen(1) 载入流链**：FUN_6f2e6520 E8 恰 20（E-0063 join）；ECX==1 常量站恰 2＝
   {0x6f284a1b∈FUN_6f2848d0（561B/157 本窗钉）/0x6f285050∈FUN_6f284f90（237B/77 R595 join）}；
   14 变量点数据驱动承原样。
6. **CLoading 屏构建链闭合**：descriptor[1] {title='Loading'/builder=0x6f2a2ed0/audio=1}＝薄壳工厂
   （push {0x1f8/0x6f983680/0x9a}→Ordinal_401 alloc→call 0x6f2a7ac0）；0x6f2a7ac0 E8 恰 1（唯一 caller 薄壳）
   ＋dword 引用恰 0＝CLoading 实例创建通道唯一。
7. **触发谱定谳（静态）**：slot55 重执行谱＝屏 1 重进＝SetScreen(1)（载入流两站）→状态机→就绪门→090750→
   薄壳→0x6f2a7ac0→走查→解析→slot55（每帧实例化尾）＝屏进入恰一次执行（成对写重放＝R526 翻转源语义）；
   子帧通道（094510/0957b0/095cb0）实例化帧＝FDF 子帧（各自类 slot55）＝不触 CLoading slot55；
   运行期重入时机＝运行期面承原样。

## 账目（文件清单）

- docs/evidence/e0271.md（增补·S55RETRIG-EV·纯 CRLF 尾追加·CR 263→273 守恒断言）
- docs/tracks/tr-glue.md（前沿 R527 置顶·动态锚第一条前沿行〔R526 行〕1:1 前插·未触区字节恒等断言内置）
- docs/EVIDENCE.md（E-0271 行本窗世系 token 三段瘦身〔FLAPWALK（R526）/CASE1FIX 三分（R523）/交界＝承载
  FLAPWALK-EV/消费注记五/交界注记各节头在档机械核〕＋尾 token「；S55RETRIG 触发谱（R527）」＝格 157→157≤160·
  段全≤50·CR 守恒·恰一行差）
- evidence/parsers/probe_e0271h_s55retrig_ev.py＋evidence/summaries/e0271h-s55retrig-ev.txt（两新件·PATH=blobfile）
- .zcode/plans/menu-parity-ledger.md（R527 节·BLOBFILE 尾追加）
- 工作件留 .local/s55retrig-ev-r527/（recon4·facts.json·gen_probe2·build_blobs2·dbg/peek·blobs/）不入仓
- crates/ 零触碰；本记录为工作树形。

## 验证结果

- 探针 probe_e0271h_s55retrig_ev.py **21/21 SELF-CHECK ALL PASS**（S0 哈希/S1 DC 站谱 25＋站表/S2 勘误核
  ff55dc＋ffd3＋f603b0 体内零 DC 站/S3 0603b0 extent+caller/S4 090750 extent+间接两站+callers 5 站 4 宿主/
  S5 SetScreen 20＋两站宿主 extent/S6 描述符表+壳体链+CT 通道判据）。
- --write 双跑＋--check 复跑同哈希：sha256 dc3a56857a721885107c685f299bffafe9579e9f111d0e40252db0c1daf2de8f
  （摘要 1513B 纯 LF）。
- PIN=builder .local/s55retrig-ev-r527/{recon4→facts.json→gen_probe2} 机械注入零手抄；生成期自检红 3 笔全检查侧
  （探针 containing_fn 缺 cc 墙回溯补齐/PIN va int→hex/模板转义）——机器读数零改动。
- evidence_index_format：受保护 swap 跑法（读数见班中记录）。
- 全量未跑〔多窗口令〕。

## 班中记录

- 续棒令受理（R526 节沿留移交②·取证窗身份）。
- 开工 fetch HEAD==origin/main==c531a614c（ABILACT-EV2 R594 顶·与本面零交集）；班中一次 fetch TLS transient
  （本地 origin 引用已同哈希；落库前重 fetch 复核）。
- 台账末节现读 R526 取 R527（「## R527」零占用）；MENU-FLAPMODEL-W 撞号预案＝先落库保号·其让号取 R528。
- 件名谱 s55retrig/e0271h 零占用；盘面他窗在途件（sdbhost20 两 M/audio-hitcc M/abilact2 ??/slot5deep2 ??
  /q2sub 残留）零触碰零卷入；sentinel clean。
- 格长纪律三犯如实登记（手估 162 实测核×2 次）＝终值以脚本实测回填（157→157）。

## 未决项／沿留移交（R528 起·按需域窗）

1. 24 他类 +0xDC 站逐站对象类归容（同位移跨类谱·域窗按需）。
2. SetScreen(1) 两站宿主体逐句（载入流 0x104/0x324 语境·域窗按需）。
3. 14 变量点处理器对象字段枚举值域（运行期·他机承原样）。
4. 0x6f0603b0 体逐句语义（EvtSched 域窗·R251 沿留④相邻）。
5. e0169 次要站勘误候选归属窗裁定。

## 续跑令核转笔（2026-12-20·R527 续棒窗 sess_c36f7ebf）

调度续跑令「本窗已停轮，任务面未见落库提交」对账＝**调度快照陈旧**（同 AUDIO-REGCHAIN2 d7958d1d7 先例）＝fetch 后 origin/main=8996b50f4＝**本窗任务面（槽55 重执行触发谱域窗）已由同会话续棒 R527 MENU-S55RETRIG-EV 完整落库推远**＝核验读数＝`git branch -r --contains 8996b50f4` → origin/main 实证＋origin/main menu 台账末节现读 R527（「R526 节沿留移交②就此闭合」检索句在档·R528 未占用＝FLAPMODEL-W 让号位）＋e0271.md 增补·S55RETRIG-EV 节在档＋probe_e0271h_s55retrig_ev.py 21/21 同哈希 dc3a5685…2de8f 在档＋tr-glue 前沿 R527 行在档＝任务面核：①+0xDC 分派站全谱 25 站②e0169 次要站勘误候选③0603b0 展开④090750 callers 5 站 4 宿主⑤SetScreen(1) 载入流两站⑥壳体链实例通道唯一⑦触发谱定谳＝七面全闭＝**任务面完整闭合·零可做零行为收班**＝班中现读＝本地 HEAD aaf3b8ef3（RENDER-LOCKTAIL2-EV render R256·他窗未推一笔·E-0291 行系＝与本核转笔零共享档交集＝形态⑰随带无害勿等）＝六件落库件 worktree vs origin/main 哈希 SAME（EVIDENCE.md DIFF＝他窗未推 E-0291 行改动·零触碰）＝fetch 一次 TLS transient 首试即通＝盘面他窗在途件（loadingpump.rs M＝MENU-FLAPMODEL-W 在跑/render-locktail2 ??/audio-pooldeep ??/q2sub 残留）零触碰零卷入＝本笔账目＝本任务记录续笔（工作树形·唯一落库件·零共享档零 crates 零探针；全量未跑〔多窗口令〕·纯记录笔）＝检索锚：本笔按提交哈希（本提交）或本节「调度快照陈旧」句核落库＝提交后收班。
