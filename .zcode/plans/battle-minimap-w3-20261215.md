# 任务记录：BATTLE-MINIMAP-W3 对局小地图域 R381 沿留续取证窗（battle 台账 R382）

- 日期：2026-12-15；模型 GLM-5.3-Flash；分支 main；开工 HEAD 97e66abc→落库基点 5453e7e6（班中 RENDER-COCCUP-W 先落库 render R103＝避雷清单在途窗兑现·零触及本窗三件·dump 哈希前后一致核过）。
- 前窗现态：sess_a6145732（R381）ReadSession trusted-scope 拒＝ListSessions 标题搜零命中（会话已卸载）＋落库 commit cef72d87 在 HEAD 链＝已收班接棒（任务书预判一致）。
- 目标：消费 battle 台账 R381 节「沿留移交（R382 起）」五项＝①248 表 06 条目 FDF 型名②0.577 门操作数 param_2 精确单位域③CGameUI 根帧矩形供给方（E-0143 未决①③域·全空锚推导行为）④运行期函数指针形 +0xc 写站⑤EV22 余项照录。纯取证零码。

## 证据 ID 与资源依赖

- 在库消费（零重复取证）：e0333 增补〔MINIMAP-NORMBOX-EV2〕（R365·锚点系/M(+0x72c) 契约/os_pkt×(0.8,0.6) 链）、e0333 EV54/EV55/EV56（R379/R380/R381）、e0333:738-739（HUD-EV7 ⑤⑥·fdf 注册表/缺省表沿留原文）、e0050（INHERITS 表/33 型注册序互证）、E-0016/E-0019/E-0030（主表 33 型/走表注册/计数勘误）、E-0143/E-0222（布局求值瀑布/锚槽表）、e0335:106（0.577 前置门）、e0313:967（NoHit 臂）、e0340:902/908（三态分类/沿留⑧）、R284（WSIM-EV22）沿留移交原文＋R291/R295/R300/R302/R309 接转清单。
- 本窗新增取证＝零桥 capstone 探针五批（只读 testdata/WarcraftIIIFrozenThrone/Game.dll，sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a certutil 动前实跑一致；War3.exe 487622df… 同核）：probe_r382.py（主表 33 型 dump＋缺省表区 dump＋wrapper 体＋0.577 门站＋callers＋两 vt 槽表＋bd240 callers＋+0xc imm 普查）／probe_r382b.py（装载体 30 条目 wrapper→alloc/vt/ctor 逐条＋wrapper 全体＋查找器＋常量＋caller 站上下文＋slot1 体＋RTTI 批）／probe_r382c.py（miss 分支索引基＋RTTI 名解＋模板/缩放体/slot3＋原语体＋投影体＋int3 回溯）／probe_r382d.py（查找键串/轴缩放常数/0.577 邻域＋两查找器全体＋0x6f98e000 读者普查＋int3 回溯 11 站＋slot3 完整体）／probe_r382e.py（rect 写回终验＋FUN_6f0516f0＋前区 dump＋desc+0x2c 写者普查＋④宿主全体）。探针与输出/反汇编全文留 .local/battle-minimap-w3/ 不入仓。
- 零 REA job〔桥冷＝驱动未运行·队列 5 项他窗遗留不动·纪律不单开冷桥〕；零 War3.exe 启动/attach/运行期探针；零视觉判读零 OCR；零 unicorn/执行台；零 crates 触碰。

## 五项定谳（细节＝e0333 增补 EV57＋台账 R382 节）

1. **①248[06] FDF 型名＝SCROLL（主表 id12）**：06 条目 0x6fb66260＝wrapper 0x6f08e950＝alloc FUN_6f120628(0x180,vt 0x6f95a488,0x42,0)→call 0x6f0a3c20（CScrollFrame ctor·R381 bit3 宿主）直调；26 非零条目 wrapper→ctor 身份逐型全录；缺省表索引基＝desc+0x2c 数值键（finder1 `[esi*4+0x6fb66230]`/finder2 `[esi*4+0x6fb66248]` miss 站双坐实）；T1 raw id 0..5／T2 id−6 0..20。
2. **②param_2 单位域**：[ebp+0xc]＝evt v＝CMouseEvent+0x28＝×0.6(os_pkt_y)＝局部 UI 画布域（根帧矩形互证）；阈值 0x3f13b646=0.57700001f 非 tan30°；全 .text 唯一读者 0x6f3669fc；10 E8 callers 含入函数表。
3. **③根帧矩形供给方**：布局 vt slot1 FUN_6f0ca2a0（vt-only）＝模板 (0,0,1,1)×(0.8,0.6)→(y0,x0,y1,x1)=(0,0,0.6,0.8)→slot3 0x6f0a2730（CGameUI+0xc bit6 门）→0x6f0bd920 `movdqu [layout+0x44],xmm0` 写站 0x6f0bd93e＋0x6f0bc8d0 失效＝全空锚推导行为＝根帧零锚参与（静态模板×缩放常量；屏基 CScreenFrame 专用通道非 bd240 瀑布＝E-0143/E-0222 指针域外收口；bd240 第五 caller 0x6f0b6050 E9 尾跳形补全）。
4. **④+0xc 函数指针形普查**：C7 /0 disp8 3789 站全分类（disp32=0）＝旗值 3410/虚表形 6（AGILE_DATA+TAllocatorHashTable 对偶、CFloatMini vt RTTI ×4、0x6f950d90 空串常量）/栈串假阳 3（"revo" [ebp+0xc]）/真函数指针 1 族 0x6f7c4749（16B 回调表 {+4,+8,+0xc} 全 IAT 包装·0x6f7c CEventTimerEvent 域）；寄存器形 R381 在库 102 站维持。
5. **⑤EV22 余项照录**：181 宿主已闭@R302、callee 已闭@R284+R291；余八项 R309 口径接转（118 槽五表批注/e0294 6f2b7160/布点簇项旗/0xa9-0xaa 他机/blighted/D2 他机/OnWheel CAM 域/tmHA 系按需）；registry/factory 四对＝R309 不再单列。
- 勘正候选两笔（不翻原文）：e0333:739「[0x6fb66230]（实测空表）」＝实测 T1 六条目非空；e0333:1199「≈tan30°」＝常数实值 0.57700001f。

## 未决项（沿留移交 R383 起）

①os_pkt 上游坐标定义（他机运行期·R365 A 节在册沿留维持）＋0.577 边界分区语义（0.577/0.6=96.17% 画布高的分区归属·窄沿留）②T2 id−6 折算位置（desc+0x2c 写侧·341 站普查噪声未收）③id6 TEXT 尾跳真身 0x6f0a9560＋slot3 前置门 0x6f0a1600 体级④尾段五条目（0x6fb662b4..c4）型名归属⑤EV22 余八项维持。

## 实现范围

纯取证登记零码：docs/evidence/e0333.md（增补 EV57·BLOBFILE 自 HEAD blob 5453e7e6 纯 LF）＋docs/tracks/tr-battle.md（前沿行 R382 整行插入·BLOBFILE）＋.zcode/plans/battle-parity-ledger.md（R382 节·BLOBFILE）＋本记录（新件）。EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；盘面他窗在途件（worldrender 台账/e0223 M 件等）零触碰零卷入。

## 验证结果

纯取证零 crates＝cargo 门不适用（多窗口令全量未跑）。零桥探针五批机械读数即证据本体：主表 33 型名序、缺省表 33+5 条目 dump、wrapper→ctor 30 条目、门站/写站/索引站反汇编、RTTI 八解（CGameUI/CScreenFrame/CScrollFrame/AGILE_DATA/TAllocatorHashTable/FloatMini/COL 链）、常数四读（0.8f/0.6f/0.57700001f/模板 16B）——全部 capstone/PE 直读双通道以内自洽，跨档对合（e0050 槽序/E-0030 主表/R365 矩形区/E-0143③ 类名族）零冲突；两处与在档描述相异（T1 非空/常数非 tan30°）按勘正候选登记不翻原文。

## R383 追加段（同窗自任续轮·同日）

消费 R382 沿留③④静态面三件全闭（零桥探针 probe_r383.py＋三补读；细节＝e0333 增补 EV58＋台账 R383 节）：①TEXT 尾跳真身 0x6f0a9560＝alloc(0x240,类描述符 0x6f95b188,line 0x1bc)→ctor 0x6f0a9000 写 vt 0x6f95b050→RTTI .?AVCTextFrame@@＝TEXT 型缺省帧类 CTextFrame；②slot3 前置门 0x6f0a1600 全体 0x3c 字节（0x6f0ca010 门→父链布局 vt slot4(&零16B)→ret·零 rect 写站＝写回唯 0x6f0bd920 站维持）；③尾段五条目 RTTI＝CSimpleFrame/CSimpleGrid/CSimpleButton/CSimpleCheckbox/CSimpleStatusBar（SimpleMessageFrame 缺席＝六缺一）＋派生族排除（E-0030 派生表七名全读＝GLUE×5+SLASHCHATBOX+TIMERTEXT）＋负结论＝尾段基全 .text disp32 零读者＝消费站窄沿留。精化勘正候选：FUN_6f120628 第 2 参＝类描述符指针非 vtable（EV57①「vt」措辞精化）。验证＝零桥 capstone（纯取证零 crates）；全量未跑〔多窗口令〕。落库＝e0333 EV58＋台账 R383 节＋前沿行 R383（BLOBFILE 自 HEAD 24007587 blob）＋本段。
