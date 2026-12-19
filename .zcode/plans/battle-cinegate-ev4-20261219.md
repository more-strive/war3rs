# BATTLE-CINEGATE-EV4 任务记录（battle 台账 R564·纯取证零码）

## 目标
battle 台账 R563 沿留移交四件（R564 起·按需域窗·E-0328 域）：
1. ① 引擎主循环深层逐支：FUN_6f05f710 own-body 564B/168 既档（R563），本件铺泵带 callee own-body 面（FUN_6f05fca0/FUN_6f05fd10/FUN_6f05b080/FUN_6f05fc10/FUN_6f05fcd0）与主循环深层分支结构。
2. ② 帧 slot25/26 业务语义名：SMF vt {slot25=0x6f0b96b0/slot26=0x6f0ba100}·CFrame vt {slot25=0x6f09baf0/slot26=0x6f09b960}，铺四体 own-body 与业务语义名（业务名以既档行为读数承载，不发明）。
3. ③ FUN_6f38c9f0 容器管理器业务名：铺自身与 FUN_6f38f250/FUN_6f3a9190/FUN_6f3af120 带的业务名（RTTI/COL 走查＋CGameUI+0x404 帧类定谳）。
4. ④ CBuffIndicator +0x854 延迟构造域与 +0x134 匹配键业务名：铺 +0x854 写站与延迟构造站、+0x134 键源与语义。

## 证据 ID / 资源依赖
- 母本：E-0328（e0328.md 增补三十九＝R563 节·沿留母本）、台账 R563 节。
- 既档 join：E-0176（FUN_6f05f710=引擎主循环/FUN_6f059b00 第二泵/FUN_6f09cca0 BN 安装带）、E-0170（泵宿主）、e0231 L51（引擎线程帧内序：fca0/b080/fc10/fcd0/fb10 语义）、e0304 L261（FUN_6f05fc10 生产体全语义）、e0326 L341（FUN_6f05fca0 启动/FUN_6f05fb10 完成泵）、e0333 L768/L847/L438（SMF slot25/26=52/42 条·挂 top 槽体/离层·thunk 0x6f0ba0f0）、e0325 L749/L982（FUN_6f09b960 拆除助手·焦点移交·槽位归属沿留→R563 已定谳 slot26）、e0223 L436（SetTop：[+0x90]=0→slot25/＝1→slot26 配对）、e0335 L294（SMF 主表 [25]/[26]）、e0337（FUN_6f0b33e0 展开前置 call FUN_6f09baf0）、e0139（0x6f037350 双表句柄查）、e019（0x6f34f3a0 单例访问器）、E-0333（CBuffIndicator 主 vt 0x6f98f148/slot23·24）。
- 目标二进制：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（testdata/WarcraftIIIFrozenThrone/）。
- 通道：零桥 capstone＋PE 直读；零 REA job。

## 对账（开工）
- fetch 后 HEAD==origin/main==3709dd571（调度基点同）＝零前移。
- 台账末节现读 R563＝「第564轮」pickaxe 全库零命中＝取 R564。
- 在途窗 CINEWIRE-EV3（sess_36471fe5·SMF 文本写方面＝R562 沿留⑤）留盘计划文件已声明取 R564＋e0328 增补四十——与本窗面（R563 沿留四件）互补零冲突；按「先落库保号、后到让号」：本窗推进，提交前重 fetch 现读台账末节，若其先落 R564/增补四十则本窗让号改 R565＋增补四十一。
- 盘面他窗件零触碰：幻影 M 四件（e0273.md/tr-glue.md/probe_render_sdbhost20_ev.py/render-sdbhost20-ev.txt）＋未跟踪三件（battle-cinewire-ev3-20261219.md/probe_e0328_smfwrite_ev33.py/e0328-smfwrite-ev33.txt）。

## 未决项（开工时点）
- 泵带五体 own-body SEQ 是否在档未核（语义面已在档 e0231/e0304/e0326）。
- slot25/26 四体 own-body SEQ 未钉（SMF 两体条数/首门已在档 e0333/R563）。
- 容器管理器（FUN_6f38c9f0 this·[+0x154] 属主）类名未定谳。
- +0x854 写站、+0x134 键写方与键源未取证。

## 实现范围（班中回填）
四件面全闭合（纯取证零码·零 REA job·零桥 capstone＋PE 直读）：
1. 面①泵带五体 own-body SEQ 全钉：FCA0 40B/14（bit0 一次性门→edx=7）/FD10 49B/21（拼接＋[+0x2c]==1 门→edx=6）/B080 **[0x6f05b080,0x6f05b1dd) 349B/127 真界**（SEH 0x6f8b1188＋0x57 abort×2→FUN_6f120622＋侵入链解链段＋逐节点 FUN_6f05ae90(edx=[node+0xc],payload=node+0x10)＋FUN_6f05baa0＋出口合并尾 [b19e,b1dc)＝FUN_6f05bfd0 列拆除＋fs:[0] 恢复＝lesson 180 再证）/FC10 136B/47（GetTickCount→无符号转双精度修正表 [0x6f9517c0] 新钉→×0.001f→bit1 置 bit4→载荷 {float dt,dword now}→edx=5＝e0304 join）/FCD0 62B/26（bit4 清→edx=0x11）＝FC10↔FCD0 bit4 置/清配对＋消息族 {7,6,5,0x11}；主循环 FUN_6f05f710 ev33 既档 564B/168 复验＋jcc 目标全∈extent（深层分支闭包）＋泵带四站复钉。
2. 面②slot25/26 四体 own-body SEQ＋业务语义名（既档行为名承载零发明）：SMF slot25 FUN_6f0b96b0 114B/42＝离层（出层）回调（e0333 42 条对合）/slot26 FUN_6f0ba100 154B/52＝进层（挂接）回调（e0333 52 条对合·[+0x90] 首门 R563 读方锚）＋thunk 0x6f0ba0f0 15B；CFrame slot25 FUN_6f09baf0 47B/17＝键盘焦点上下文安装回调（FUN_6f09c170 e0325 join＋bit4 置位）/slot26 FUN_6f09b960 58B/19＝键盘焦点上下文拆除回调（FUN_6f09cca0 失焦移交＋FUN_6f09bf80 e0325 join＋清位）。**勘正①**：站 0x6f09bb11/0x6f09bb16 真宿主＝FUN_6f09baf0（e0325 记 6f09bb60/L982 勘正候选记 6f09ba80 两读法均不含＝extent 包含裁定·BA80=9B thunk/BB60 [bb60,bbc3) 99B/38）。
3. 面③容器管理器＝**CBuffBar 定谳**（vt 0x6f98f1e8→COL 0x6fa87648 sig0→TD 0x6fb8e170 内联名 .?AVCBuffBar@@；CBuffIndicator 两 vt 共用 TD 0x6fb8e440＝COL+TD 结构面双证）；CBuffBar ctor FUN_6f37e860 [0x6f37e860,0x6f37eae5) 645B/190（主 vt 写站 mov [ebx],0x6f98f1e8＋FUN_6f120628(0x9A0B,tag0x4d,vt 0x6f98f270)→CBuffIndicator ctor 站→FUN_6f0ba730 挂链·float {0.12f,0.015f}·E8 恰 2 {0x6f384c32,0x6f3965f2}）；A190 FUN_6f3a9190 350B/115＝[CGameUI+0x404] 安装/清除站（'lga+' 门 0x2b61676c→mov [CGameUI+0x404],edi 站 0x6f3a91fc/清 0 站 0x6f3a9211·E8 恰 4+E9 恰 1）；CDB0 FUN_6f34cdb0 120B/42＝CGameUI→CBuffBar 记录键选择带壳（[+0x404] 优先→FUN_6f1c3330 槽取值〔e0165 join〕+0x34→FUN_6f272380 查记录〔e0213 join〕==arg2 门→C9F0 尾呼；CFG 全闭含 jne 跳入洞 cmp edi,[ebx+0x3b8]；唯一 caller∈journal 壳 0x6f358430 31B/16←E9∈0x6f5153b0 25B 上游槽体）；F250 66B/24（对齐垫指令含于体＝R563 24 条 join）；AF120 FUN_6f3af120 225B/81＝持引用槽赋值/释放体（dec [ecx+4]→slot0 析构/inc [ebx+4]/写站 mov [edi+0x978],esi 站 0x6f3af173＋FUN_6f7c0480 timer 重注册〔R558 join〕＋'FadeBuffMinDuration'/'Misc' 命名锚实读→FUN_6f3b59a0 渐隐臂）；C9F0 既档站级补钉（匹配命中回存键 mov [edi+0x134],ebx 站 0x6f38cb40 新钉）；KEY-SETTER 0x6f3af270 16B/6 零直呼零 dword 引用；FINDER 0x6f38f5d0 57B/20（唯一 caller∈0x6f3b1d83 102B/33）。
4. 面④+0x854≡+0x978 视图恒等（arm 体 esi=内嵌基·0x854+0x124=0x978＝R563 既档持引用槽）＋band census（[reg+0x854] 恰 3 站全读方∈arm 体 85 条复验；全 .text 写站 6 站全带外＝**无 CBuffIndicator 域写站**）＝**R563「+0x854 延迟构造」读法精化＝持引用协议（唯写站=AF120）非独立延迟构造站**；+0x134＝记录键域（ctor 清/C9F0 比较+回存/KEY-SETTER/getter 微体 0x6f398740/0x6f398810/FINDER 三站；键源=CDB0 arg+0x34＝FUN_6f272380 查记录键同构＝e0213 registry+0x34 join）。**勘正②（读法精化）**：e0333 slot26 sha16 ff53e709850991dd vs 本窗 [0x6f0ba100,0x6f0ba19a) 154B 实读 c08b661e6c592e8b＝字节窗读法精化候选（条数 52 对合·历史节原文不回改）。
可写刀裁定：本窗面无端到端闭合的独立实现入口（CBuffBar belt 上游事件源 0x6f5153b0 槽体与 arg+0x34 载荷生产方未闭），不挂可写刀，沿留移交上游域窗。

## 验证结果（班中回填；多窗口令：全量未跑如实注明）
- 探针 evidence/parsers/probe_e0328_cinegate_ev34.py **336 PASS / 0 FAIL**（S0 sha 门＋E1 泵带五体 SEQ/站级/主循环闭包＋E2 四体 SEQ/语义站/勘正裁定＋E3 CBuffBar RTTI 走查/五体 SEQ/A190·CDB0·AF120 站级＋E4 视图恒等/census＋E5 九档 HEAD blob provenance join）。
- --write 双跑＋--check 复跑三跑同哈希 sha256 **580c9971a90c167bb10525074d26e7b62969d5a460dabfcc586fbd13e7edf9ce**（摘要 5909B 纯 LF 9 行）；探针 sha256 3f503185d9468f38540a0676a668edb8af910cd04b0ab3856f06006add76afe4（63846B）；SEQ 块 builder 机械生成零手抄（生成期自检红四笔全自身侧：双逗号语法/走查规则两版/主泵站址 831→833/fs 渲染形——机器读数为准改钉）。
- 生成期走查规则定谳一笔：B080 回跳停假界 [b080,b19e) 286B/101 vs 线性真界 [b080,b1dd) 349B/127（ret@b1dc+int3 垫·出口合并尾 b19e..b1dc＝FUN_6f05bfd0 列拆除）＝lesson 180 出口合并尾新证例；ev33 线性惯例全窗统一。
- 纯取证零 crates（cargo 门不适用）；evidence_index_format 触 EVIDENCE.md 随跑（班中执行）。
- 班中基点前移一笔 {5768caa7b（RENDER-Q2REC-W render R230·面零交集·其提交点名避让本窗）}；「第564轮」/「增补四十」pickaxe 全库零命中维持＝先落库保号成立。

## 收班
- 提交 **4d3513b21df0**（2026-12-19 19:05:56＋0800）已推远端：七件 {e0328.md 增补四十·台账 R564 节·tr-battle 前沿 R564 置顶·EVIDENCE.md E-0328 行 token＋R560 token 瘦身迁档·探针·摘要·任务记录}；提交后回读六共享/新件与构造 blob 逐件 cmp 恒等＋任务记录核符；git ls-remote 复核 origin/main==4d3513b21df0。
- evidence_index_format 提交后复跑 **6 passed 0 failed**（EVIDENCE.md 增补列整格 149≤160·单段 35≤50）。
- 收尾 git status --porcelain 复核：零本窗残留（余下两 M＝sdbhost20 幻影＋三 ??＝CINEWIRE-EV3 在途件·均他窗件零触碰）；e0273.md/tr-glue.md 两幻影 M 已被 MENU-MAPLIST-EV 提交消化（其 blobfile 落位清账·非本窗动作）。
- 工作件留 .local/battle-cinegate-ev4-r564/ 不入仓；本刀落库即收班不自任接续〔落库即补位制〕。

## 续棒 R567（原取 R565→两度让号改 R567）
- 续棒令面＝R564 沿留移交五件（①B080 节点环②0x6f5153b0 上游③CBuffBar 构造宿主④KEY-SETTER/FINDER 上游⑤ctor 两 float）·取证名额·同会话续做。
- 对账＝调度基点 c63ac3269＝fetch 后零前移＝初取 R565＝**班中 BATTLE-CINEWIRE-EV4（sess_67e71314·SMF 内容写方＝R562 沿留⑤·与本窗五件面零交集）先落库 fb6ef6cb7 取 R565/增补四十一＝本窗让号改 R566**；再现读发现 R565 节沿留指针预占「R566 起」＝按 R293/R308 先例避指针预占＝**二度让号改取 R567/增补四十二**（「第567轮」「增补四十二」pickaxe 全库零命中·新基复核维持）。
- 五件面全闭合（探针 probe_e0328_cinegate_ev35.py **212 PASS / 0 FAIL**·三跑同哈希 sha256 e5ea095141c9944f848951e3db22836507a4947e1bfd75ff74ae5d46163079f1·摘要 5110B 纯 LF·探针 sha256 23665a146ac58ad1c41db0c879eefe954b321d58800eff1171df72c5c607b4ab 35640B）：
  1. 面①＝泵带队列族五体 own-body SEQ（BAA0 12B/4 回收薄壳/BCD0 117B/53 节点回收体＝tag 0x6fb7b7cc＋CDataRecycler 回收 e0092 join＋满溢 vt+0x10/BA80 25B/8 分配薄壳/BFD0 67B/29 摘链清零体/C620 462B/90 ctx ctor＝队列 init 站/B2B0 172B/66 入队体）＝**临界区对 join＝FUN_6f1577e0/6f158440＝Enter/LeaveCS（e0055/e0092）＝R564『拼接』读法精化**。
  2. 面②＝**0x6f5153b0＝CBuff 类族 vt slot114（vt+0x1C8）共享转发槽＝124 张表全装**（全 COL 验证）＝arg 载荷生产方＝buff 本体（[buff+0x30] 记录键+[buff+0x34] 匹配键）＝slot114 派发站恰 4（0x6f514320 编排/FUN_6f660ba0 批派机 492B/173/FUN_6f67c4d0 e0264 既档 show 体）＝链闭环至 C9F0。
  3. 面③＝**HOST-4770＝CToolTipWar3 装配体**（1312B/341·vt/PDB×6/名串六枚/ctor 站 0x6f384c32）＋**HOST-6490＝CInfoPanelUnitDetail vt slot9**（1552B/350·RTTI/PDB×2/ctor 站 0x6f3965f2）＝R564 两回扫碎片真宿主定谳。
  4. 面④＝FUN_6f3b1d80 105B/37＝e0264 既档『每帧池对账体』（caller 谱三站全对合）＝**勘正＝R564 d83 体回扫误起点＋FINDER 域归属精化＝池域逐槽着色体（非 CBuffIndicator 键查找）**＋KEY-SETTER 零引用孤体域归属未定谳。
  5. 面⑤＝FUN_6f0bd960/bd7c0＝单字段装配原语对（[ecx+0x58]/[+0x5c]:=f32→尾跳 FUN_6f0bd630 重排队族＝E-0070/E-0140/e0015 join）＝CBuffBar 0.12f/0.015f 字段机读承载。
- 生成期自检红笔全自身面：slot114 派发站数 2→4 全 .text 重census/PDB push 5→6/站址 0x6f67c4ce→0x6f67c54e 手抄换算错/host→FUN_6f67c4d0/f32 位型断言形/e0124 token 串形/E6 既档原文 token（R565 起＝历史节原文不回改）——机器读数为准改钉。
- 班中基点前移四笔 {fb6ef6cb7（CINEWIRE-EV4 R565·让号源）/fc1e9f7f3（Q2PREC R232）/cdde8ddb5（MAPLIST2 R504）/2658f8d9+509d7007（Q2BAND R231+追续·其文明记避让本窗在飞件）}＝全部与本窗面零交集。
- 账目＝e0328.md 增补四十二节＋台账 R567 节＋tr-battle 前沿 R567 置顶＋EVIDENCE.md E-0328 行 token「；沿留五件域窗清账（12-19 R567）」＋瘦身『显隐发射链落码（12-19 R561）』（承载=台账 R561 节+tr-battle R561 行在档机械核）＋探针/摘要两新件。evidence_index_format 6/0（落盘后跑）。

## 续棒二 R568（R567 沿留五件·本会话续棒第 2 次）
- 续棒令面＝R567 沿留移交五件（①分配体/C620 深面②0x6f514320 29 callers 域谱与 slot113/114 语义名③三 caller 体业务名④[+0x58]/[+0x5c] 消费方⑤KEY-SETTER 域归属）。
- 对账＝调度侧现读 fb83d2486＝fetch 后零前移＝台账末节现读 R567＝取 R568（「第568轮」零命中·终核维持）＝e0328 增补节现读四十二＝取增补四十三（零命中）＝班中基点前移两笔 {3a78ff62（RENDER-Q2BAND 对账核转·零交集）＋6866789a（MENU-MAPLIST3 R505·menu 域零交集）}。
- 五件面闭合（探针 probe_e0328_cinegate_ev36.py **134 PASS / 0 FAIL**·三跑同哈希 sha256 070b4581dd2b9ffdbb6e09c1453523e939bfe598db36418eb3366dd84e51d752·摘要 3798B 纯 LF·探针 sha256 42f5bb2e714e25d35dd95ad1fcbcca86c7568762d37cca1a0ae24d0141e3de12 33192B）：
  1. 面①＝FUN_6f05ace0 [0x6f05ace0,0x6f05ad5f) 127B/52＝节点分配体（tag 0x6fb7b7cc＋容量门→FUN_6f78a4a0 CDataRecycler 查询〔e0092〕→vt+0xc 批分配/vt+0x8 扩容支）＝唯一 caller＝BA80 薄壳站（R567 join·分配侧闭环）；C620 callee 域谱 join＝FUN_6f157040 初始化基＋FUN_6f771ab4 桶表原语〔e0341〕＋FUN_6f154d30＋FUN_6f04ef50 TLS 访问（零在档新钉）＋次表 0x6f9565fc。
  2. 面②＝slot113（vt+0x1b4）＝**键读取转发 thunk 0x6f5149d0 8B/2**（mov ecx,[ecx+0x34]→尾跳 FUN_6f359a60）＝FUN_6f359a60 26B/12 转发靶（CGameUI 取器 e019→e0177 join＋FUN_6f355210·E9 恰 1·dword 零＝vt-only 镜像形态）＝CBuff/CBuffAura 两表 slot113 同函数＝slot113/114 语义对＝键读取转发↔HUD 选择带转发；0x6f514320 29 callers 域谱＝{4c:1,4f:1,50:3,51:9,54:3,5d:6,62:6}。
  3. 面③＝三 caller 体 PDB 锚直证＝0x6f34f820＝CGameUI.cpp 域 CToolTipWar3 构造体（131B/41·E8 恰 13+E9 恰 1 含 D8B0 尾站＝tooltip 工厂入口）/0x6f380d60＝CHeroLevelBar.cpp 域装配体（257B/78·唯一 caller 0x6f347cdf）/0x6f384d50＝CToolTipWar3.cpp 域装配体二（370B/96·唯一 caller 0x6f34f912∈F820 邻体）＝三体均以 HOST-4770 为大装配靶。
  4. 面④＝FUN_6f0bd630 [0x6f0bd630,0x6f0bd6a5) 117B/44＝重排队体 own-body（arg==0 门→vt+4→全局带 [0x6fb66418]/[0x6fb6641c] 双向摘链+链头插＝E-0140『装配/重排队族』机读坐实）；[+0x58]/[+0x5c] band census＝恰 10 站四族形＝E-0152 多类共享偏移＝CBuffBar 实例专属消费方未定谳沿留（域窗）。
  5. 面⑤＝KEY-SETTER 邻体谱＝字符串字段族三连（AF240 42B/15＝[+0x178] 串 setter 0x400/AF270 16B/6＝[+0x134] dword setter/AF280 39B/15＝[+0x138] 串 setter 0x40）＝非池管理器（[+0x138] dword cmp 语义冲突）非 CBuffIndicator＝E-0152 再证（第三类字符串字段族）＝cc 垛独立函数形＋零直呼零 dword＝静态死码候选·域归属不裁（R567『未定谳』收窄）。
- 生成期自检红族全自身面（slot114 census 截断漏看/PDB push 计数/站址手抄换算/f32 位型形/e0124 token 串形/e019.md 档名不存在→e0177/SUMMARY 常量继承未换覆盖 ev35 摘要两度→checkout 恢复/模板 NUL 字节＝heredoc 吞反斜杠再犯——机器读数为准改钉）＝**ev35 摘要文件两度被覆盖均 git checkout HEAD 恢复＝HEAD 恒等复核**。
- 班中基点前移两笔（同上对账）＝全部与本窗面零交集。
- 账目＝e0328.md 增补四十三节＋台账 R568 节＋tr-battle 前沿 R568 置顶＋EVIDENCE.md E-0328 行 token「；沿留五件域窗清账（12-19 R568）」＋瘦身一笔＋探针/摘要两新件。evidence_index_format 6/0（落盘后跑）。
- 勘正登记＝增补四十二沿留指针『R567 起』＝改号连带未顺延＝自指针笔误（本窗 R568 即其沿留消费窗·语义不受损·历史节原文不回改·增补四十三随带登记）。
