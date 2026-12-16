# 任务记录：AUDIO-R1TAIL-EV（audio 台账轮 64·R1 尾段＝FUN_6f186a90 全体级字节形窗）

## 目标

audio 台账轮 63（AUDIO-R1BIND3-EV·a052e51a）沿留移交（轮 64 起）第一未闭件＝**①FUN_6f186a90 全体级（edx 串消费后段与四标签内业）＝精灵/模型态域**。纯取证零码窗：零桥 capstone＋PE 直读，零 REA job、零新 raw、零新 E-ID、零 crates；R1 挂接链（三刀 轮 61/62/63）之后的尾段收口刀。

## 身份与对账

- war3rs 仓库 D:\code\GameCode\war3rs，分支 main；本窗＝ZCode 派工接棒窗（模型 GLM-5.3-Flash）。
- 前身 AUDIO-R1BIND3-EV sess_af593b99：开工 ListSessions 核＝idle 已收班（轮 61/62/63 三刀已落库），零复活撞车；其 .local/audio-r1bind-ev/ 工作件为收班留盘非死窗残留，未触碰。
- 开工 fetch：本地 HEAD 5130259e→origin/main **fc21599e**（班中 BATTLE-CMDBAR-EV2 R423 先落·battle 域 e0333，与本窗 e0281/audio 台账/tr-audio 零交集）；台账真身末节现读轮 63＝取号轮 64 零撞号。
- 盘面 M 件（audio-asset-ledger.md/tr-audio.md/e0213/e0264/e0302/e0323/e0333/tr-battle/tr-render 等）＝他窗在途与 BLOBFILE 提交不回写的陈旧检出形，零触碰；三共享档增量一律从落位前一刻 HEAD blob（origin/main 真身）构造。
- 基准哈希 Game.dll＝e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（探针 S0 断言过）。

## 证据 ID 与查库先行（零 REA job·命中即引用）

- e0235 L24/L27：FUN_6f186a90 三门 guard＋callers 恰 18 容器＋job-1f94 全尸伪码在库。
- e0297 L206（中段半读）/L233（事实⑭ 后段逐句）/L393（FUN_6f133580 勘正＝记录基实例表枚举门）。
- e0306b 摘要 B6：词表 [ebp+8] 原样压 FUN_6f1a2e60（执行台 8 断言在档）。
- e0279 L661（FUN_6f18cab0＝SysMessage 消息派发体 72B·callers 含 0x6f186a90）/L237（FUN_6f12fa50 通用安装臂 edx=0x6f183970·登记站恰 3）；e0332 L130（FUN_6f183970＝队尾推进体）。
- e0304 L274（序列字 [+0x2c]=0xfffe 未初始化值）；e0297 事实⑭（FUN_6f1a5f90/6f1a5eb0＝SprLinkTable 孪生 getter＋stpl.h 断言族）；e0279 增补㉔（0x6f120688=Storm!#507 strdup thunk）。
- 真空洞＝extent 字节形/逐站钉/FUN_6f1a0e00 体/param_4 去向/E8 站级全谱，全库零在档＝本窗铺面。

## 实现（定谳）范围

四件定谳（e0281.md 增补注记 2026-12-16 E0281-R1TAIL-EV 节）：

1. **事实⑱ FUN_6f186a90 全体级字节形**＝[0x6f186a90,0x6f186cd8) 168 条·SEH handler 0x6f8bb9b0·cookie 0x6fb6a774·ret 0x10（四栈参 {词表, kind, sub, seq}）＝七段全形：头门态步进三门＋FUN_6f12f940＋`and [ebx+0x28],0x8fffffff`（清 bit28..30，非清 bit22）＋[ebx+0x74]=-1／FUN_6f183290 重建＋名串空门／FUN_6f1a0e00 条目取→[ebx+0x60]／CModelStatus 栈块（vt 0x6f964840，RTTI 走链 COL 0x6fa74508→TD 0x6fb819c8→`.?AVCModelStatus@@`＝e0297 L206 伪码读法字节级坐实）＋参数块 [ebp-0x50]=seq|0x10＋六零带→FUN_6f12a3c0→[ebx+0x20]=渲染对象（param_4 槽复用环序号）／FUN_6f18cab0 消息派发＋FUN_6f133580 两站枚举门＋环逐项 FUN_6f12fa70(项,0,0)＋FUN_6f130a10×2／FUN_6f12fa50(edx=0x6f183970，站 0x6f186c35＝e0332⑥ 登记站字节 join)＋FUN_6f1a2e60(名,渲染对象,词表)（e0306b B6 join）＋FUN_6f1a2060 旧释放＋[ebx+0x30]=esi＋bit22 复测门／双标签支 FUN_6f1a5f90→vt+0x5c、FUN_6f1a5eb0→vt+0x60＋双旗写／尾段 word [ebx+0x2c]=0xfffe（e0304 join）＋vt+0x20(-1)＋FUN_6f04f2b0 栈块析构。edx 串三消费站 {FUN_6f1a0e00/FUN_6f12a3c0/FUN_6f1a2e60}；四标签内业闭。
2. **事实⑲ FUN_6f1a0e00＝HSTRINGREF 按名条目取用体**＝111B [0x6f1a0e00,0x6f1a0e6f) 41 条：查全局表 0x6fbe3fec（.data 零填充尾区＝运行期表柄·盘面读零注记）经 FUN_6f1a0a40→miss 支 Storm!#590 哈希（thunk 0x6f120694＝jmp [0x6f94e6c0]）＋FUN_6f1a0660＋[条目+8]=哈希／替换支 Ordinal_403＋Storm!#507 strdup（stpl.h 行 2775/2776＝e0297 事实⑭ join）→[条目+0x1c]；尾 jmp 0x6f04f1c0(ecx=条目, edx=0x6f964d7c)＝**"HSTRINGREF" 12B 标签检验**（R129 0x6f04f1c0 族同形·edx=标签串非 vt＝新形态注记）＝[精灵+0x60] 承载定谳。
3. **事实⑳ E8 直调普查＝21 站 16 容器**（E9 零）＝与 e0235「callers 恰 18 容器」对合＝18−槽58 间接（FUN_6f0a38c0）−垫片（FUN_6f0bf350）＝16 直调容器；e0235 容器账拆出站级。
4. **勘误候选一件**＝e0297 L206「FUN_6f18cab0+FUN_6f133580 相机枚举环」措辞（e0279 L661 已正名 SysMessage 派发体＋e0297 L393 已自勘 FUN_6f133580）＝登记不翻原文，归 e0297 域窗裁定。

## 资源/REA 依赖

- 零 REA job、零桥（桥状态未核＝全程零桥 capstone＋PE 直读，不依赖桥）。
- testdata\WarcraftIIIFrozenThrone\Game.dll（基准哈希已核）；零桥助手 evidence/parsers/zero_disasm_func.py；侦察件 .local/audio-r1tail-ev/（recon1_body.txt/recon2_rtti_e8.txt/recon3_1a0e00.txt·不入仓）。

## 未决项（沿留移交·轮 65 起）

①FUN_6f1a0a40/FUN_6f1a0660 两表原语体级＋0x6fbe3fec 全局表柄运行期装载链＝串/表域按需；②FUN_6f12f940/FUN_6f183290 体级＝精灵/模型态域；③FUN_6f12a3c0 参数块 [ebp-0x50] {seq|0x10+六零带} 布局正名＝模型态域按需；④FUN_6f133580 出参组 [ebp-0x34] 块布局与环项身份＝枚举域；⑤0x6f04f1c0 类型标签检验族（edx=标签串/vt 双形态·R129 join）＝族窗按需；⑥勘误候选一件（e0297 L206·域窗）＋轮 61 勘误候选三件（e0336/e0250·归属窗）原样；⑦轮 63 沿留②–⑤与轮 61/62/60 接转原样。

## 验证结果（定向；全量未跑〔多窗口令〕）

- 探针 `evidence/parsers/probe_e0281_r1tail_ev.py`：--write 双跑 **120/120**（0 红）同哈希 sha256 `467088e300e62625c96c25549864c95cbb3a837174e15928aa077577f118044e`；--check 复跑 121/121（含 summary_hash 检）同哈希。摘要 `evidence/summaries/e0281-r1tail-ev.txt` 51 行纯 LF。
- 自检红一轮 2 笔全自身钉值缺陷（0x6f186b05 站实为 `mov [ebp-0x18],eax`＝lea 在 0x6f186b02；FUN_6f1a0e00 窗内实 41 条＝侦察脚本越窗计数 63），逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 纯取证零 crates（cargo 门不适用）；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 账目与行尾

- 共享档：docs/evidence/e0281.md（尾追加 E0281-R1TAIL-EV 节·BLOBFILE 自 origin/main 真身纯 LF·显式 --base）＋.zcode/plans/audio-asset-ledger.md（尾追加轮 64 节·同口径）＋docs/tracks/tr-audio.md（前沿行 1:1 锚替换·11 行守恒）。blob 均纯 LF；提交前重 fetch。
- 新件：evidence/parsers/probe_e0281_r1tail_ev.py、evidence/summaries/e0281-r1tail-ev.txt、本任务记录（均纯 LF）。
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零代修零卷入。
