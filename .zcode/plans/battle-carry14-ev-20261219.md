# BATTLE-CARRY14-EV 任务记录（2026-12-19·battle 台账 R552·死窗接替消化窗）

## 世系注记（节头）

- 本窗＝BATTLE-CARRY14-EV（sess_db8ed9d7·GLM-5.3-Flash·轮询调度派出的接替窗·ZCode 派工体系窗）。前身窗＝sess_7a8c9de5-e672-4650-a06f-8942917939ea（BATTLE-CARRY13-EV 续棒二·R551 落库 cb3df4ea9 之后的续棒）＝任务书判死；本窗开工 ListSessions＋ReadSession(summary) 现态＝**needs_attention·executionId runtime_command_178 待批卡挂起**（updatedAt 2026-12-18T23:30:23Z 停滞·追加⑦形态＝非卸出·未 InterruptSession·不代批）。
- 前身留盘稿＝evidence/parsers/probe_battle_carry13b_ev.py（866 行·07:22）＋evidence/summaries/battle-carry13b-ev.txt（3566B·07:22）＋.local/battle-carry13-ev/{e0278,ledger,trbattle,rec13}_552.blob（07:24·构建基 cb3df4ea9）＝其续棒二（R552）完成稿·未写提交消息即停滞。
- 处置＝按死窗留盘件消化规程：预检三件全过后按读数收编落库（件名沿 carry13b 谱）；本窗另做独立查库对账（ChkL-1..5 改写其台账/注记文本）＋增量段 X2..X6；落库后 SendToSession 核转通知（零触碰收班令）。

## 目标与身份

- 任务书面＝battle 台账 R551 节沿留移交（R552 起）①C1 census 新见 callee own-body 族 13 址 ②C4 census 新见 callee 族 5 址 ③C2 caller 4 站宿主定谳（非 55 序言形·线性包含＋extent 区间包含）；余力④[0x6fbb828c] imm 形 3 站修值方宿主＋push[mem] 形 4 新站宿主 ⑤0x6fbb82bc 全局槽域语义精化（写方普查）⑥IsTowered 4 参 cdecl 栈参去向。
- 本窗＝纯取证零码（零桥 capstone＋PE 直读·零新 REA job）。

## 开工对账与取号

- fetch 后首读 origin/main==HEAD==30edceb20（调度基点同值）；班中前移两笔 17a9713ef（RENDER-SDBHOST10-EV 续棒二·render R215）＋feafeb1e4（同窗勘正笔）＝本地 HEAD 同步前移至 feafeb1e4＝对 battle 四档（e0278／台账／tr-battle／carry13 记录）`git diff 30edceb20..feafeb1e4` 零行＝零交集。
- 台账末节现读 R551（正则 `^## (R\d+)` 末节断言）零占取 R552＝R552 撞号 pickaxe（`git log --all -S '## R552'` 台账）全库零命中＝两新件名 `git log --all` 零历史。
- Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（探针 P0 断言·构建器构建期断言·双次实跑一致）。
- 盘面他窗在途件＝probe_render_sdbhost15_ev.py（render 域）零触碰（班中已由 render 窗自行落库 17a9713ef）。

## 前身留盘稿预检三件（消化闸门·全过）

1. probe_battle_carry13b_ev.py --check 复跑＝checks=220 fail=0 SELF-CHECK ALL PASS EXIT=0；--write 双跑同哈希 sha256 1772206d5eb325de32c1fb7e15aea52ce0cc161d8fd729ba5e8579f1e2b48df0＝与盘面摘要逐字节恒等（3566B 纯 LF）。
2. 四 b-blob 对现 HEAD（30edceb20）blob 核验＝e0278 +9213B／台账 +5058B／carry13 记录 +5895B 纯追加（前缀恒等）＋tr-battle 前沿行 R552 于第 7 行 1:1 前插（删插行后与 HEAD 恒等·现顶行 R551）＝.local/battle-carry14-ev/precheck.py 机械断言。
3. 台账面零冲突＝R551 现顶零占；盘面三共享档 `git status --porcelain` 空＝无陈旧基伪影。
- 稿面发现两处生成器瑕疵（不涉读数）＝头注「非话序言」笔误＋尾部 SUM_* 定义重复块＋X-C.host_sha 仅前缀钉（被禁用的手抄全 sha 与机器读数不符）＝本窗生成器 build_probe14.py 一并修正。

## 消化窗独立查库对账勘正 ChkL（.local/battle-carry14-ev/libsearch.py／ctx.py／linecheck*.py／ids.py）

- 复核范围＝18 址两形（0x＋0f 简写）＋FUN_ 形全文检索 docs/evidence/ 与 evidence/summaries/＋D 系 callee 族＋XH/槽面新见地址＋五订单 id hex/十进制两形（docs/evidence／evidence/summaries／crates/war3/src／crates/war3/tests）。
- **引用即闭九件原稿档位逐条复核成立**（e0278:1666 E1/E2/E3／e0278:1652 C3／e0278:1090 G2／e0264:588 soft_sub／e0264:660 ④距离量／e0310-e0309-e0308-e0247-closure.txt:6155 Ability_OwnerUnit〔原稿引「e0310 L6155」＝该摘要件行号·本窗写全名〕／e0250g-agile-asm.txt:2034／:7253 body／e0318:277 事实④）。
- **ChkL-1**＝D4 FUN_6f479450 全库 FUN_ 形命中 e0257.md:211/231/310＋e0257h/i/k 摘要＝**e0257 增补三『武器槽选择体全式』**（e0257i-atk-slotselect.txt 伪码全式＋e0257k-atk-asm.txt『asm 全解 R27 契约 G6 寄存器面定谳』＋e0257.md:310 attack_chain.rs weapon_slot_select 既落码）＝原稿「空洞成立九件」含单名假阴性→八件＋D4 归既档名 join（SEQ 字节级机器复钉有效）；返回码族 {0/0xdd/0x36/0xbc} e0257i:34 既档＝原稿沿留③「D4 三失败码域语义」销案。
- **ChkL-2**＝原稿沿留①「D2/D4 census 新见 callee own-body 族 8 件」反转七件既档＝0x6f1d5720（e0213:668 换算体／battle-setter-ev-r437:93 S9／parallel-ev-damage c-apply:1406 伪码全转储）／0x6f691240（e0257j 攻击条件位组装体）／0x6f47c060（E-0269 武器槽有效体）／0x6f68c7b0（e0257j 位掩码归一化体）／0x6f68aa30（e0257j/k 攻击允许位掩码瀑布门）／0x6f695270＋0x6f6952b0（e0257j 自目标双旗判定体）＝六者 e0257.md:310 已随 attack_chain.rs 落码（伪码级既档·SEQ 字节级未在档＝按需复钉）＝余 0x6f5dd920 一件真空洞。
- **ChkL-3**＝D3「0x6f47c060 新见」＝E-0269 既档；D2「0x6f1d5720 新见」＝既档换算体（摘要 S-D2/S-D3 行改写）。
- **ChkL-4**＝0x6fbb82bc＝**AGILE_DATA 单例指针槽**（e0264:586 增补十 B：RTTI .?AUAGILE_DATA@@·vt 0x6f95221c·创建体 FUN_6f02fb10 [0x6f02fb10,0x6f02fbdd) 205B/58·A3 写站 0x6f02fb67·c705 清零形 0x6f02f200；e0231:186 xrefs 233；e0213:256 E-0250 事实Z；e0206:128／e0211:1294／e0223:889 引用语境）＝原稿沿留⑤「写方普查」引用即闭＋本窗 X5 机器复钉。
- **ChkL-5**＝0x6f661060＝**通用对象枚举查询体**（e0250:471『SEH 通用对象枚举查询』＋e0250:714『跳表 [0x6f661bf0,0x6f661c70) 32 项全转录』＋e0264:320 tag 跳表全录＋e0333:922『0x1f＝终结 tag』＋e0264:120 委托注册体 E8 调用站 124）＝R550④「0x17 号订单业务语义＋订单发送核 (rec,0x11) 参数位差」读法勘正候选（0x17＝tag 码非订单号）＝落库历史节原文不回改·R552 节正引。
- 另核＝[0x6fbb828c] 初始化通道既档先例（e0134:175 动态初始化通道／e0245:168／e0231:807／e0253:749／e0264:587）＋e0330:110『IsTowered 1200.0 (0x4b0)』＋e0340:552 FUN_6f8ace50 调用形＋e0330:94/134/151 GetNextExpansion 0x6f890110＋e0264:120/e0333:172 FUN_6f8a0ec0＋e0264:53 FUN_6f660a00 腐蚀布防旗清除＋e0250:840 CUnit vt+0xec＝[this+0x58]。

## 证据 ID 与资源/REA 依赖

- 消费既档：E-0278（R545..R551 全谱·本日注记增补）＋E-0257（增补三/四/五·e0257g/h/i/j/k 摘要）＋E-0264（:53／:120／:320／:588／:660／:586 增补十）＋E-0250（:301／:439／:471／:714／:840／e0250g-agile-asm）＋E-0231（:186／:807）＋E-0213（:256／:668）＋E-0211（:1294）＋E-0134（:175）＋E-0310（closure 摘要:6155）＋E-0318（:277）＋E-0330（:94／:110／:134／:151）＋E-0333（:172／:922）＋E-0340（:552／L635）＋E-0269（武器槽有效体）＋E-0263（:85）＋battle-setter-ev-r437／parallel-ev-damage c-apply／e0333-portrait-static／e0264b-static 摘要。
- 资源＝testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a）；零 REA job；零桥 capstone＋PE 直读。

## 实现范围（定谳摘要·零行为代码）

- **收编原稿读数（探针前 220 断言）**＝新转录八件（D1/D2/D3/D5/D6/D7/D8/D9＝74B/362B/173B/25B/126B/52B/27B/22B）＋D4 449B/155 SEQ（ChkL-1 后＝武器槽选择体机器复钉）＋引用即闭九件＋COL 九址 dword 全零＋caller containment 125 站＋C2 caller 四站真宿主 FUN_6f479a60 extent。
- **增量 X2**＝FUN_6f479a60 own-body [0x6f479a60,0x6f479aed) 141B/46 条全转录（sha abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160·push esi 序言·[ecx+0x30] owner 惰取→C2 FUN_6f67ef60 当前订单对象解析→[订单对象+0x30] 五值分派 {0xd016a→0／0xd0169、0xd0168→0x6f673b30／0xd0163→0x6f660a00＋0x6f673b30／0xd016f→1}·census E8 恰 2·caller 宿主 FUN_6f476cc0 699B/234（e0340 L635 尾链 join·其 caller 0x6f480c3e∈K3）＋FUN_6f47fb50 555B/172 新钉·callee 新钉 0x6f673b30 244B/76＋0x6f660a00 39B/11）。
- **增量 X3**＝IsTowered FUN_6f8912e0 236B/82 全转录＋栈参去向机器定谳（四枚先行 push→call [eax+0xec]（FUN_6f668670 `mov eax,[ecx+0x58]; ret` 零清栈）→五枚 push→call 0x6f661060→add esp,0x24＝9 参 cdecl·实参序 (cb,&h,2,0x17,owner,8,range,&pos,0x1f)·tag 跳表 {0x17→0x6f66131d／8→0x6f66117a／0x1f→0x6f6613de}）。
- **增量 X4**＝[0x6fbb828c] 八场址（唯一修值方＝CRT 初始化 thunk 0x6f001a90 `mov edx,0x4b0; mov ecx,0x6fbb828c; jmp 0x6f053b90`＝运行期初值 1200.0f·两 byref 读站·五 push [槽] 站宿主七体 extent/sha 钉）。
- **增量 X5**＝0x6fbb82bc 读写分类（239 场·写站恰 2·读站 237 全 mov reg,[槽]·零未解形）。
- **增量 X6**＝CRT 初始化 thunk 族三件形扫描 61 支（e0134:175 通道 join）。

## 未决项（沿留移交·R553 起·按需域窗）

1. 0x6f5dd920 own-body（D5 转发目标·R549 沿留成员·全库零在档）。
2. XH 五订单 id 值域 {0xd0163/0xd0168/0xd0169/0xd016a/0xd016f} 业务名（E-0310 Q4 注册表 348 对外·hex/十进制两形全库零命中＝订单名域窗）。
3. FUN_6f47fb50 555B/172 SEH 帧 SEQ（E8 17 站）＋FUN_6f476cc0 699B/234 SEQ（extent/sha 本刀新钉·caller 三站中 0x6f4763c2/0x6f4769ce 宿主未核）。
4. 0x6f673b30 244B/76 SEQ（当前订单处置语义候选）＋0x6f660a00 39B/11 SEQ。
5. D2/T1/T2 byref 受方读侧推定未逐句（0x6f03ee40 e0263:85 既档／0x6f0527e0 soft_mul）。
6. [0x6fbb828c] 五站枚举查询回调体 {0x6f88eae0/0x6f89ac30/0x6f8a5ab0/0x6f8a5e90（H2 0x6f88dc20 R550 既录）} 与 tag 臂语义（e0250:714 全转录在档·消费时 join）。
7. FUN_6f8a58c0 491B/140 own-body（T6 宿主·全库零在档）＋T1/T2 宿主语义（FUN_6f34d500／FUN_6f5e94a0）。
8. 原稿 D8 [obj+0x200] 槽域语义＋D1/D8 bit29 旗语义（按需）；D7 owner+0x164 槽消费语境（按需）。
9. 承原样＝R550②⑤⑥（⑤邻域带槽族·[0x6fbf1860] 本刀 join＝GetNextExpansion 扩张点邻域计数槽）＋R549①⑤＋R545③。

## 验证结果（实际输出）

- probe_battle_carry13b_ev.py：--check／--write／--write／--check 四跑均 `checks=322 fail=0`＋`SELF-CHECK ALL PASS`＋EXIT=0；摘要四跑同哈希 sha256 500f9158df0733c0ca1507dc37380e44462d3a6dc0b6ab94f696e7600db34612（evidence/summaries/battle-carry13b-ev.txt 8980B 纯 LF）；探针 sha256 821b0f1904ea38b506f6daf2b17e7b9c5b7a7adfe486379984404e2e7a63e07f（76309B 纯 LF）。
- 首跑自检红 11 笔＝全期望值侧（手推/生成器）修正·零二进制事实改动：XH.HC1_callers 三度（0x6f4763c2/0x6f480c3e 手比 extent 归属错→0x6f480c3e∈K3 [0x6f480a00,0x6f480c70)）／XH.C2_head 字节长 21→22 含尾 ret／IT.stack_account ff35 push[mem] 截 2 字符漏计／IT.og_census int-hex 型／IT.tag_table tag 0x17 误按十进制 17 读臂（0x6f661286→0x6f66131d）／X4.ctor 10→9 字节／X4.t2_call 11→10 字节／X4.writer·X5.w_forms op_str 不含助记符。
- 构建器构建期断言全过（recon14d 十五体 sha/尾垫/前垫复核·[0x6fbb828c] 八场＝全节字段序·0x6fbb82bc W=2/R=237/U=0·thunk 族 61）。
- 纯取证零码：crates/ 零触碰·零 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台·cargo 门不适用·**全量未跑（多窗口令）**。

## 账目

- docs/evidence/e0278.md（注记增补·BLOBFILE 自 feafeb1e4 HEAD blob 纯 LF 尾追加·CR 守恒断言内置·显式 --base）＋台账 R552 节（同款）＋docs/tracks/tr-battle.md（前沿 R552 置顶·R551 降次位·动态锚第一条前沿行 1:1 前插·未触区字节恒等断言内置）＋evidence/parsers/probe_battle_carry13b_ev.py＋evidence/summaries/battle-carry13b-ev.txt 两新件（前身稿收编＋消化窗增量段）＋本任务记录新件＋battle-carry13-ev-20261219.md 消化注记续笔＝crates/ 零触碰＝他窗在途件零触碰零卷入＝工作件留 .local/battle-carry14-ev/（pred/ 前身稿备份·recon14*/build_probe14/build_blobs14/各 blob）不入仓。
