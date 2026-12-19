# 任务记录：BATTLE-CINEWIRE-EV4（battle 台账 R565·纯取证零码·死窗接替窗）

- **窗口**：BATTLE-CINEWIRE-EV4（ZCode 派工体系窗·GLM-5.3-Flash·2026-12-19）。调度基点 HEAD=5768caa7b。
- **世系**：前身窗 sess_36471fe5（BATTLE-CINEWIRE-W·在途稿称 BATTLE-CINEWIRE-EV3）＝battle R561 落码（4f23437e）＋R562 三帧族消费接线落码（a1199bb5）后续棒取证，侦察完成后停轮。调度按「续跑令两轮两段式零活动零落库·18:11 后无活动」判死派本接替窗。

## 开工对账（死窗接替三件）

- **前身现态实核＝needs_attention·runtime_command_318 待批卡挂起（非卸出）**：ListSessions idle→ReadSession(summary) 见 needs_attention·executionId 在（war3rs-night-session-unload 追加⑦形态＝卡待批执行·零落库但并未卸出，待批卡被放行即续做同面）。处置＝按追加⑦配方照常推进（调度令已指定接棒）；**不 InterruptSession、不代批**；落库后 SendToSession 发核转通知（accepted/queued 即可）；「该待批卡需用户处置」列调度侧待办。
- **留盘三件消化处置**：①任务记录稿 `.zcode/plans/battle-cinewire-ev3-20261219.md`＝内容并档（取号注记/自检红记录/沿留清单全数并入本记录与 e0328 增补四十一节）后删除，世系以本记录为权威；②③探针/摘要 `probe_e0328_smfwrite_ev33.py`＋`e0328-smfwrite-ev33.txt`＝字节收编（见下）。
- **消化验证三件**（追加⑱配方）：①探针 `--check` 复跑＝SAME（4735B）·124 PASS / 0 FAIL（Game.dll sha256 e04d1716…0c3a 动前实跑一致＝前身稿钉值在本机同源字节全数复现）；②勘正候选逐条核源＝E9『R560 断言锚三连→四连』对 e0328 增补三十八节原文 grep 实证（「CGameUI.cpp@0x194 断言锚三连 {0x1dd/0x1e4/0x1f5}B·窗 0x6f34af24/b029/b244」在档·四连由探针四站断言机证·三既录窗不含 0x6f34b163 站）；③产品 join 核实＝`tick_exec/state.rs:616` 与 `dialog_cine.rs:29`『[CGameUI+0x3e8]->0x6f0c2340』注记在档。
- **身份标签定稿修正**（继承稿定稿前机械核标签）：稿内两处「R563」＝前身初取号陈旧标签（取号史 R563→改 R564→本窗再让 R565），修正为 R565＋本窗世系后三跑重锁（124 断言本体零改动）：探针 sha256 fa5c8b6b538311f5ac3fa130470c671c8a9d89ccac1098c984e5f031dc338711（54079B）·摘要 sha256 de1b936ec31ba56e4da57b09ffeada59bd2f90553f11240c99779ae8e0abddda（4769B 纯 LF）。前身稿原哈希（三跑 9b03b550…94bd／探针 e7a6959f…0fcb 53992B）存档于本节备考古。
- **件名谱裁定**：保留前身定名 `smfwrite_ev33`（其记录已载命名理由「cinegate-ev33 已占＝改用 smfwrite-ev33 前缀零冲突」；落新件前 grep 件名：HEAD 全库零命中·跟踪树零占用·与 CINEGATE-EV4 的 cinegate_ev34 零冲突）。
- **取号史（三度让号链）**：前身初取 R563→让给 CINEGATE-EV 续棒三（175a44ae·增补三十九）→改取 R564→CINEGATE-EV4 班中先落库 R564/增补四十（4d3513b21·其提交言明记「在途窗 CINEWIRE-EV3 留盘计划亦声明 R564/增补四十＝先落库保号后到让号·班中未落库」）→本窗接替改取 **R565/增补四十一**（「第565轮」pickaxe 全库零命中·e0328 增补四十一零命中）。
- **班中基点前移**：{744816d2（MENU-MAPLIST-EV·menu R503·与本面零交集）＋4d3513b2/c63ac326（CINEGATE-EV4·battle R564·面=泵深层逐支/slot25-26/6f38c9f0/CBuffIndicator＝与 SMF 写方面互补零交集）}。共享档（台账/e0328/tr-battle/EVIDENCE）与其全交集→按 BIGFAM 先例等其落库后构造（已兑现）。

## 目标与面

R562 沿留移交⑤「三帧族内容写方域（CSimpleMessageFrame 文本写方未取证）」（台账 R562 节原文核符）。范围边界守任务书：R562 沿留②（+0x90/vt+0x68-64 对偶语义名·已由 CINEGATE-EV4 R564 闭合）与⑥（SimpleConsole/CFrame 显隐映射·无锚不推断承原样）不取；引擎主循环深层=CINEGATE 面不碰；SMF vt slot25/26 业务语义名=R563/R564 既档 join。纯取证零码·零桥 capstone＋PE 直读·零 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates。

## 证据产出（E-0328 增补四十一·探针 124 PASS / 0 FAIL 三跑同哈希）

全量定谳见 `docs/evidence/e0328.md` 增补四十一节（此处只列面目）：

1. SMF ctor own-body 全转录 [0x6f0c1ac0,0x6f0c1bf3) 307B/39 ret 4（基类 0x6f0b8c00 446B＋vt 写站＋零初始化域＋{+0x13c}=1/[+0x14c]=3.0f/[+0x170]=1）＝caller E8 恰 4。
2. vt 0x6f95cf38＝28 槽：slot0 排版渲染 510B/118／slot2 析构 43B/18／slot13 消息退场体 374B/110（vt-only）／slot27 AddMessage 27 条 ret 0x10＝容器域 {+0x174 容量,+0x178 计数,+0x17c 数组基}·消息项 0x10B。
3. ClearMessages 0x6f0c2340 两段（计数环＋释放环＋三域清零）＝caller 指向 [0x3e4]/[0x3f0] 两包装＋跳板。
4. 写方信封 0x6f357690＝CGameUI::DisplayTimedText 278B/95（玩家名 ARGB 着色 fmt 两支 sprintf·[ebp+0x18] 门→[esi+0x3e8] vt+0x6c）＝caller E8 恰 4。
5. native 写方链＝DisplayTimedTextToPlayer 0x6f1dfe70→0x6f34f3a0→0x6f357640 包装→信封；ClearTextMessages native 0x6f1db520 五条→跳板 0x6f34e0f0 {mov ecx,[ecx+0x3e8]; jmp 0x6f0c2340}＝产品注记机器坐实（state.rs:616＋dialog_cine.rs:29 join）。
6. 三包装体＋聊天体＝四帧写方分工：[0x3e8]=信封追加式／[0x3f0]=聊天替换式／[0x3e4]=局域包装替换式／[0x3ec]=沿留（四帧唯此无写方站）。
7. slot 普查 8 槽站数＋vt[3] 分派体臂 0x6f351c70 210B/49＝[+0xac] alpha 字节读站第二消费站（R558 写面读侧 join）。
8. **勘正（历史节原文不回改）**：R560『CGameUI.cpp@0x194 断言锚三连』→SMF 实例实为**四连**（第四实例 [esi+0x3e8] 存槽站 0x6f34b16c·建帧窗 0x6f34b12f 区漏钉）＝四实例 {[0x3e4]@0x6f34af61/[0x3f0]@0x6f34b060/[0x3e8]@0x6f34b16c/[0x3ec]@0x6f34b27b}＝R558 journal 三帧组不含 [0x3e8]＝消息帧不参与 ShowInterface 显隐＝实例域定谳。

## 自检红记录（承前身稿·全检查侧·机器读数为准钉值零改动）

builder 写盘 GBK 编码（漏 encoding='utf-8'）／seq_check 元组对齐（ev32 同款教训再现）／clearmsg 两段 jmp 断隔（三域站在第二段）／CTM native 五条漏 mov ecx,eax／跳板 rel32 手算错（e94542d7ff 机器读数为准）。本窗标签修正自检红零笔（两锚各恰 1 命中后替换·R563 残留断言零）。

## 未决项（沿留移交 R566 起·按需域窗）

①[0x3ec] 槽写方（四帧唯此无写方站）②slot13 消息退场触发方（vt-only·CGameUI 域内零间接站）③0x6f2b 区重建迁移链（0x6f2be8xx 四槽写站族）业务名④0x6f392990 own-body 深面⑤信封三 caller 宿主业务名⑥0x6f350ac0/0x6f3bec10/0x6f33bc20 小面 extent。R562 沿留⑥承原样（无锚不推断）。R563 沿留①②③④＝CINEGATE-EV4 R564 已域窗闭合（既档）。未挂「可写刀」＝四帧写方分工承接面需与 CGameUI 帧装配/消息流消费语境合流，留域窗按需开刀。

## 验证与账目

- 探针 124 PASS / 0 FAIL＝--write 双跑＋--check 复跑同哈希 sha256 de1b936ec31ba56e4da57b09ffeada59bd2f90553f11240c99779ae8e0abddda（摘要 4769B 纯 LF·探针 sha256 fa5c8b6b…8711 54079B）＝SEQ 块 builder 机械生成零手抄（前身 gen_seq.py→seq.json→build_probe33.py·工作件 .local/battle-cinewire-ev3-r563/ 不入仓）＝纯取证零 crates（cargo 门不适用）＝全量未跑〔多窗口令〕。
- 对账：调度基点 5768caa7b＝班中前移三笔（见上）＝「第565轮」pickaxe 全库零命中＝Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S0）＝sentinel clean＝盘面他窗在途件（sdbhost20 两幻影 M）零触碰零卷入。
- 账目：docs/evidence/e0328.md（增补四十一节·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋台账 R565 节（同款）＋docs/tracks/tr-battle.md（前沿 R565 置顶·动态锚第一条前沿行 1:1 前插·未触区字节恒等断言内置）＋docs/EVIDENCE.md（E-0328 行增补列尾加 token「；三帧族写方域闭合（12-19 R565）」＋早段瘦身〔『；补间链五面闭合（12-19 R558）』删＝承载=e0328 增补三十七节 R558「ShowInterface 补间链五面」句在档机械核·零丢失〕·整格≤160·单段≤50 断言内置·混合行尾档逐字节行级替换·该行 CRLF 终止保留·CR 总数守恒）＋probe/摘要两新件（PATH=blobfile 等号形·前身留盘稿字节收编）＋本记录（工作树形）＝crates/ 零触碰＝工作件留 .local/battle-cinewire-ev4-r565/（fix_headers.py）不入仓。
- 调度侧待办：①前身窗 sess_36471fe5 待批卡（runtime_command_318）需用户处置——放行后其拾取本窗核转通知即零触碰收班；②本窗核转通知落库后送达。


## 续笔二：R569 续棒（R565 沿留移交六件域窗清账·2026-12-19 晚）

- **续棒令对账**：调度续棒令（R565 沿留移交六件·名额取证·调度基点 cdde8ddb5）＝班中基点前移五笔（render/menu 多笔＋**270371c80＝CINEGATE-EV4 续棒二 battle R568/增补四十三＝R567 沿留五件·与本刀六件面零交集·先落库保号＝本刀让号改取 R569/增补四十四**）＝「第569轮」pickaxe 全库零命中＝六件面 virgin 复核（R567/R568 两节零触碰本面 token）。
- **查库先行大丰收**：六件面语义大半既档——e0246 批 s 事实③（甲乙丙 own-body 全转录＝⑤全闭＋④丙体）、e0255/e0278（0x6f350ac0 观察者门）、e0333（0x6f3bec10 文案体）、e0317⑤（CMapInfoPane 14 帧绑定）、e0320④/e0325/e0243（CCampaignMenu）、e0287 增补 S（全图 disp32 普查 0x3ec 恰 21）、e0129（0x6f33bc20 复选音门）＝引用即闭＋机读复钉。
- **侦察读数**（recon1-7·.local/battle-cinewire-ev4-r568/）：0x3ec 写形普查恰 5 站（CGameUI 写方唯 ctor 0x6f34b27b＝①闭合机证）＋0x6f2b 两簇＝CCampaignMenu::slot55（0x6f2bc760 195 条）/CMapInfoPane::slot55（0x6f2be7a0 101 条·e0317⑤ 14 帧逐位对合）＝③『重建迁移链』标签勘正＋slot13 体 110 条全语义（渐隐带 dt 驱动 ÷3.0f×255.0f）＝静态派发面零可达定谳（vt 单表绑定＋28 站普查＋宿主零帧带 mov 形＋前向 0＋CSimpleFrame 级联链三零死码候选＋签名二分 ret4/ret0）＝②静态面闭合＋无缝 thunk [0x6f3a4a10,0x6f3a4a1b) 双入口（e0246『真入口沿留』闭合）＋三小面 extent（0x6f3bec10 真界勘正 442B/163→吞表）＝⑥闭合。
- **验证**：探针 evidence/parsers/probe_e0328_smfwrite_ev34.py **129 PASS / 0 FAIL** 三跑同哈希（摘要 d1db9210…6354·5928B 纯 LF·探针 1b5af8d0…2248·55643B）＝SEQ 全元组对拍 {C1 195/C2 101/S13 110/CF13 23/CASCADE 37/GATE 11/AC0 12/CHK 24/TXT 139/THUNK 3/BODY_B 24}＝生成期自检红四笔全检查侧（dtor 站 FF 10=2B/vt+0xd0 disp32 形 6B/裸 ret 尾空格〔lesson 131 家族〕/TXT 尾体起点 12cc 计数——机器读数为准改钉）＝探针/摘要身份标签 R568→R569 定稿修正（让号史两处保留）＝纯取证零 crates＝全量未跑〔多窗口令〕。
- **账目**：e0328 增补四十四节＋台账 R569 节＋tr-battle 前沿 R569 置顶＋EVIDENCE E-0328 行（token「；SMF 写方纵深六件清账（12-19 R569）」＋瘦身『沿留四件域面闭合（12-19 R563）』＝承载增补三十九 header 机械核）＋probe/摘要两新件（PATH=blobfile）＝首笔 dab197484af0 六件＋本续笔二笔＝落库即收班不自任接续。
- **沿留移交（R570 起）**：①slot13 运行期触发通道②0x6f2a81b0 接收类名③thunk 双宿主业务名④CCampaignMenu::slot55 深面⑤28 站派发谱逐站归判。


## 续笔三：R570 续棒二（R569 沿留移交②③④⑤域窗清账·2026-12-19 深夜）

- **续棒令二对账**：R569 沿留②③④⑤（①slot13 运行期触发承原样不自取）＝调度基点 cdde8ddb5＝班中基点前移六笔（RENDER-Q2BAND-EV2 线 R231/追续/R233/R234 等＝零交集）＝初取 R570 时空闲（CINEGATE-EV5 sess_18a017e2 在跑未落库＝撞号预案在）＝本刀落库 R570/增补四十五。
- **四件面读数**（recon8/8b·gen_seq9·全机读）：②0x6f2a81b0＝**CModelCinematic::ctor**（e0004/e0124/e0125 join·vt 双写新钉 0x6f984bbc/0x6f984cac·COL 双表 .?AVCModelCinematic@@·站 0x6f2a8281=[esi+0x3e8]=~&this[0x3e4] 自指取反哨兵＝+0x3e4/+0x3e8 侵入链哨兵对·异类同偏定谳）；③thunk 双宿主＝e0192 事实④ SaveGamePanel case 表 join（E8＝case3 臂站 0x6f3a007d·E9＝0x6f39f920 微分派体 [ecx+0x730]==2 尾跳·case6 臂 7 条 DeleteFileA 机读坐实）；④slot55 深面＝e0320④/e0315④/e0322/e0191 既档全闭＋0x6f0b41a0 68 条 CPopupMenu 设选中包装新钉（C1 难度链四站复钉·diff==2→HARD 对合）；⑤28 站宿主类普查＝3/28 vt 绑定 {COsStaticText slot6/CNetGlueGameSetup slot3/Net::NetProviderLOOP slot25}＋25 无绑定＝SMF 零接收者结论不变。
- **验证**：探针 evidence/parsers/probe_e0328_smfwrite_ev35.py **41 PASS / 0 FAIL** 三跑同哈希（摘要 7fa63d54…c884·3204B·探针 f2c9492d…777a·21671B）＝SEQ {MCC 58/MINISEL 9/SETIDX 68/case6 7}＝生成期自检红零笔＝纯取证零 crates＝全量未跑〔多窗口令〕。
- **账目**：e0328 增补四十五节＋台账 R570 节＋tr-battle 前沿 R570 置顶＋EVIDENCE E-0328 行（token「；SMF 纵深②③④⑤清账（12-19 R570）」＋瘦身『沿留四件域窗清账＋CBuffBar 定谳（12-19 R564）』＝承载增补四十 header 机械核·cells[5] 147≤160）＋probe/摘要两新件＝主笔 d7e6772abd67 六件＋本续笔三笔＝落库即收班不自任接续。
- **沿留移交（R571 起）**：①28 站接收者类名深归属②FUN_6f2e7a00 入场包装深面③0x6f39f920 [ecx+0x730] 域语义④0x6f0bf4f0 尾跳靶/0x6f0b4230 禁用态。
