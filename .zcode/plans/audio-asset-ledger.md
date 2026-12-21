# 音频与资产装载驱动窗台账（w24）

- 领面（2026-11-18）：主域 audio.rs/资产装载域；全库最低撞面窗。
- 起点：①D1 取证（小班 1~2 job）→ ②D1 消费 ∥ ③D3 消费 → ④D2 → ⑤D5 验收。
- DoD：
  - D1 FUN_6f3327a0 拼装体取证（E-0237 沿留/E-0129 绑定声明①）→ audio 消费
  - D2 单位音效变体枚举取证→消费（E-0129 绑定声明②）
  - D3 光标 skin 消费面半条（E-0130 未决⑤ 余七体在库未逐体，消费其已证面）
  - D4 E-0151 运行期=外部阻塞面，只登记不领，不阻塞判停
  - D5 验收：真档语料锚（PeasantDeath 等）解码→池→播放链路 headless 全绿
- 环境基线：主树 68ce72b9；w24 worktree 同基+testdata Junction；CARGO_TARGET_DIR 独立（w24-target）。
- REA：共享桥热（pid 31348，队列 0）；先查库后取证已完成（e0129/e0237/e0265/e0130/e0155/e0157 grep 在案）。

## 轮次记录
> 早期区段（轮89..129＋H3 轮1..88 早期记录 轮次节及区段内附节）已归档至 `audio-asset-ledger-archive.md`（2026-12-21 拆分；逐行字节原样搬迁）。
## DoD 判停（2026-11-18）

- D1 ✓：E-0280 取证（abe26c36）+消费（d2906229）。
- D2 ✓：E-0279 取证（abe26c36）+消费+验收（本刀）。
- D3 ✓：E-0130 面二半条消费（a1acecec）。
- D4 ✓：E-0151 运行期=外部阻塞面只登记不领（TRACKS TR-AUDIO 待取证行在案：+0x10e 队列生产者、负缓存活插入路径消费端；认领行注记「只登记不领」）。
- D5 ✓：真档语料锚 解码→池→播放 headless 全绿（soundinfo_e0279_e0280::d5_label_to_play_full_chain）。
- 未决新增沿留：E-0280①（da10 +0x70 asm 裁决）/E-0279①..④（旗标映射体/主表遍历体/.slk 拼接体/死亡音单位数据域）。

> 早期区段（轮89..129＋H3 轮1..88 早期记录 轮次节及区段内附节）已归档至 `audio-asset-ledger-archive.md`（2026-12-21 拆分；逐行字节原样搬迁）。
## 轮 130（2026-12-21 AUDIO-CHDFIELD-EV 续棒取证窗·GLM-5.3-Flash·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach/运行期探针·零视觉判读·零 crates·全量未跑〔多窗口令〕·轮 129 节沿留移交①②③兑现＝域窗机读定谳＝e0291 取证注记九十一〔号现读最大九十＝STORMDEEP 先落库保号·让号改取九十一·九十一零占用现读核〕）

- 目标：轮 129 节沿留移交①「CHD 树业务语义深化（各域字段级）」②「各表业务语义」③「slot15/16 成对业务配对语义」兑现（DOMAINW/轮 128 先例同谱）；证据锚＝e0291 注记八十八（CHD 走链 pchd/num）＋probe_audio_caller8_ev 模块级 import 零手抄＋注记七十（a010 调用壳）＋轮 122 BAND a010 row＋e0328/e0278 L1355/L1286/轮 126 HOST15（构造体四靶既档）；查库先行＝①②③域窗面全库零在档＝空洞成立本窗执行＝构造体四 call 靶既档引用级引用即闭零重证。

- 面貌数：**①BCD 继承布局 walk＝32 类全链**＝x86 BCD 前 4 dword {pTD, 二dw, pdisp, vdisp}＝**全行 vdisp −1＝无虚基形机读；根行 CLinkedNode pdisp 4＝位差机读；其余行 pdisp 0**＝第二 dword 链序数形（numBase−1 递减＝深度序数机读·语义 UNPROVEN）＝CPresenceTagged 链 3 行／CAgentBaseAbs 链 6 行＝轮 129 CHD 树布局层数机读互证＝**②a010 十三站宿主挂载表谱＝slot16(+0x40) 十三表全图＝slot_off 64 统一**＝六既档表＋CAgentBaseAbs＋**四新类发现＝CPoFlag 26/CPoLink 23/CPoPos 43/CPoReal 33 槽＝仅挂 slot16 转储体不挂 slot15 校验和体＝成对谱族非对称补全机读**＝slot16 平行谱族 13 表全图闭合＝**③0x6f033890 构造体四 call 靶全既档 join＝容器对象归属定谳**＝{0x6f120628 单例 getter→0x6f02d4d0 共用句柄层 ctor→0x6f02e3c0 析构→0x6f1205ce Storm!#403 typed free 四靶全既档 join＋8935 写 [slot]}＝容器对象＝共用句柄层单例＝jcc 零承轮 126。

- 验证：探针 evidence/parsers/probe_audio_chdfield_ev.py **462/462 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 dd35f8d4292d0671e49be36bfaa21fc987e2d943592b42ab144aa1cd3a0274c5（摘要 evidence/summaries/audio-chdfield-ev.txt 2785B 纯 LF·探针 sha256 4df0a4773fda4ae92d382a286fa6f0d190f864e7f8f50bb7e4a6d0e4139b9be2 30495B）＝recon9→facts9→gen_probe6 自 Game.dll 机械读数注入零手抄＝生成期检查侧红五笔（facts8 路径/BCD 行键名/pchd 键路径/td int 形/根行 pdisp 4 分形）全检查侧＝机器读数零改动＝docs/EVIDENCE.md 触及加跑 evidence_index_format（隔离树）。

- 对账：续棒令受理＝开工 fetch HEAD==origin/main==31610fefd＝**班中基点前移五笔** {1fabf890b（RENDER-STORMDEEP-EV render R293 续棒＝注记九十＝同号撞车先落库保号＝本窗让号改取九十一·E-0291 行按其版重造〔形态⑰〕）→d5e68ed84（BATTLE-DOMTAIL3-EV battle R637＝E-0291 异行零交集）→6aac4511d（RENDER-DOWN6-EV 核转收班＝单件零共享档触碰）→248f05889（BATTLE-HOST3-EV battle R638＝E-0335 行·E-0291 行零触碰）→7229b76b8（RENDER-STORMDEEP 勘正笔＝worldrender 台账/tr-render 修复＝本窗四档零触碰）}＝共享档 blob 自落位前一刻 HEAD blob（7229b76b8）现读重建·显式 --base〔形态⑰⑱〕＝台账末节现读轮 129＝取轮 130＝「## 轮 130」台账/tr-audio 前沿行/证据档注记号头（九十一）/git log 四处零占用＝班中复验在其落库新 HEAD 仍零占用＝件名谱 chdfield 零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 账目：docs/evidence/e0291.md（取证注记九十一·BLOBFILE 自 HEAD blob（7229b76b8）纯 LF 尾追加·显式 --base·六十二至九十/消费注记十三/十四节在基零触碰）＋.zcode/plans/audio-asset-ledger.md（轮 130 节·同款·轮 120–129 节在基零触碰）＋docs/tracks/tr-audio.md（前沿轮 130 置顶·动态锚第一条前沿行〔轮 129 行〕1:1 前插·行数 33→34·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝**撞号后按 STORMDEEP 版行基重造＝audio 拆二＋CHDFIELD 尾加段＋FAM4DOM 迁档**〔s0 audio quad 拆二→「NEIGHBAND3＋HOSTBAND7（124–125）」＋「A0HOST＋CALLER8＋MODFAM＋CHDWALK＋CHDFIELD（126–130）」（注记七十四/七十六/七十九/八十一/八十四/九十一节头承载）＋「FAM4DOM（R292）」整段迁详情档＝承载 e0291 注记八十九节头＋worldrender 台账 R292 节头在档机械核＝STORMDEEP 加顶格超瘦身迁段先例形〕＝格 152→159≤160〔脚本实测回填〕·段 [29/47/27/37/15] 全≤50·该行 CRLF 终止保留·CR 总数守恒 397·恰一行差恰一格差断言）＋evidence/parsers/probe_audio_chdfield_ev.py＋evidence/summaries/audio-chdfield-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/audio-chdfield-ev-20261221.md（工作树形）＝crates 零触碰＝工作件留 .local/audio-chdfield-ev-r130/ 不入仓＝沿留移交（轮 131 起·按需域窗）＝①BCD 第二 dword 语义＝UNPROVEN 域窗沿留＝②各 Po 系类业务语义＝域窗沿留＝③slot15/16 成对业务配对语义＝域窗沿留承轮 127＝④容器双单例对象归属＝池/句柄域窗沿留承轮 128＝⑤0x6f036194 双候选权威裁决＝REA 通道沿留承轮 129＝⑥运行期＝他机承原样＝⑦轮 129 沿留④⑤⑥⑦承原样＝**轮 129 沿留移交①②③就此闭合（BCD 布局 walk 32 类＋slot16 十三表全图＋四新类发现＋构造体四靶既档 join 落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账轮 130 节「BCD 布局与 slot16 全图就此闭合」句核落库＝提交后收班。
## 轮 131（2026-12-21 AUDIO-BCDD2-EV 续棒取证窗·GLM-5.3-Flash·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach/运行期探针·零视觉判读·零 crates·全量未跑〔多窗口令〕·轮 130 节沿留移交①兑现＝BCD 第二 dword 语义机读定谳＝e0291 取证注记九十五〔让号改取九十五＝九十四被 RENDER-EHFUNINF-EV 先落库保号〔㊱ 让号先例同谱〕·九十五零占用现读核〕）

- 目标：轮 130 节沿留移交①「BCD 第二 dword 语义＝UNPROVEN 域窗沿留」兑现；证据锚＝e0291 注记九十一（BCD 4 dword walk）＋注记八十八（CHD 走链 facts8 chains/pchd）＋**e0313 RTTI 结构口径既档（BCD 6 dword＋第 7 dword 规则＝骨架引用零重证零复claim）**＋facts9 a010 十三站 col（新走素材）；查库先行＝os.walk 全库检索 mdisp/numContainedBases＝e0313 命中＝空洞＝audio 域 175 行全量对拍＋共享谱/位差谱/第 7 dword 兑现四新面。

- 面貌数：**①36 类 175 行全量对拍**＝32 类 facts8 链复走 151 行＋ext 4 类 col 新走 24 行（四新类 N=6 线性同根）＝canonical 形 f4=−1×175/f5=0×175/f6=0x40×175＝join e0313 零漂移＝**②第二 dword＝ncb 槽位**＝序数形 ×175 零违例＋**deep3 共享 BCD 同指针 36 类跨 (N,i) f2 恒值＝位差无关机读实锤**＝轮 130「链序数形」精化＝ncb·线性域同值＝**③mdisp 位差谱 {0×(N−1),4}×36 零异常＝CPresence {vfptr@0, 节点基座@4} 布局＝轮 129 {+0x14,+0x18} 定理对合＋e0313 全零 mdisp 多态链对偶**＝**④第 7 dword 175/175 可映射＝pClassDescriptor＋self==CHD 32/32**＝**⑤BCD 共享谱 unique38/shared13**＝COL/vtable 独立而 BCD 部分共享对合。

- 验证：探针 evidence/parsers/probe_audio_bcdd2_ev.py **39/39 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 58d84d151afdb1ee0e507a14bba9cfb898378ecbd0cb40e91af838b20c5fc115（摘要 1249B 纯 LF·探针 sha256 f55457e57662103f6164129779db40b1210b063684dbef0fcb71c5894a3bf6aa 30918B）＝recon10→facts10→gen_probe7 自 Game.dll 机械读数注入零手抄＝生成期检查侧红两笔（模板 brace/行结构）全检查侧＝机器读数零改动＝docs/EVIDENCE.md 触及加跑 evidence_index_format（隔离树）。

- 对账：续跑令受理（卸载截停中断处续做）＝开工 fetch HEAD==origin/main==1cef737f＝**班中基点前移两笔** {863331a7（RENDER-STORMGATE render R295 续棒＝e0291 注记九十三先落库＝E-0291 行按其版行基重造〔形态⑰〕）→ca06247c（RENDER-EHFUNINF render R296 续棒＝注记九十四先落库保号＝本窗让号改取九十五·E-0291 行再按其版重造〔形态⑰〕·格 139）}＝与本面零行为交集＝台账末节现读轮 130＝取轮 131＝「## 轮 131」台账/tr-audio 前沿行/证据档注记号头（九十四）/件名谱 bcdd2/git log 五处零占用＝班中复验在其落库新 HEAD 仍零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 账目：docs/evidence/e0291.md（取证注记九十五·BLOBFILE 自 HEAD blob（ca06247c）纯 LF 尾追加·显式 --base·九十三/九十四节在基零触碰）＋.zcode/plans/audio-asset-ledger.md（轮 131 节·同款·轮 120–130 节在基零触碰）＋docs/tracks/tr-audio.md（前沿轮 131 置顶·动态锚第一条前沿行〔轮 130 行〕1:1 前插·行数 34→35·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝audio 段扩 BCDD2 token〔「A0HOST＋CALLER8＋CHDFIELD＋BCDD2（126–131）」＝EHFUNINF 版行基·注记七十九/八十一/九十一/九十五节头承载〕＝格 139→145≤160〔脚本实测回填〕·段 [38/45/15/13/15/14] 全≤50·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_audio_bcdd2_ev.py＋evidence/summaries/audio-bcdd2-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/audio-bcdd2-ev-20261221.md（工作树形）＝crates 零触碰＝工作件留 .local/audio-bcdd2-ev-r131/ 不入仓＝沿留移交（轮 132 起·按需域窗）＝①attrs 0x40 位语义＝域窗沿留＝②节点成员边界＝域窗沿留＝③DAG 判别样本＝他域另刀＝④轮 130 沿留②③④⑤⑥⑦承原样＝**轮 130 节沿留移交①就此闭合（BCD 第二 dword＝ncb 槽位·线性域取值同序数·共享位差无关机读实锤·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账轮 131 节「BCD 第二 dword 语义就此闭合」句核落库＝提交后收班。
## 轮 132（2026-12-21 AUDIO-NODEBND-EV 续棒取证窗·GLM-5.3-Flash·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach/运行期探针·零视觉判读·零 crates·全量未跑〔多窗口令〕·轮 131 节沿留移交①②兑现＝attrs 0x40 位语义全域 census＋节点成员边界＝e0291 取证注记九十六〔九十六零占用现读核〕）

- 目标：轮 131 节沿留移交①「attrs 0x40 位语义（join e0313 口径·域词不猜）」②「节点成员边界（next/prev 8B/12B 形与 value 指针位）」兑现；证据锚＝e0291 注记九十五（BCD census）＋注记九十一（BCD 布局）＋e0313 口径既档＋轮 129 {+0x14,+0x18} 定理＋轮 126 两级委托既档；查库先行＝os.walk＝既档骨架零重证＝①census 根族关联②拆除体/校验和/转储字段谱＝新面（0x6fbc5fb0＝BSS 勘正登记·靶改 slot1 拆除体）。

- 面貌数：**①attrs census 精化形 16076 行/3384 CHD＝二形 {0x40×14984, 0x4d×1092}**＝0x40↔第 7 dword 规则全域兑现（f7 全映射）＋pdisp≥0 零行＋self 全 0x40＝**②0x4d＝内存管理族根机读关联**＝0x4d 行全叶×1092＋根基座恰 6 族（CDataAllocator 1076/CDataRecycler 11/TSHashTable×3/ULibrary 1）＋对照 0x40 roots 284 族（TRefCnt 1426…）＝**③节点成员边界机读定谳**＝slot1 拆除体两类同形（writes {4:2, 8:2, 0, 0x14, 0x18}／reads {−4,4,8,0x14}）＝节点域 {next@4, prev@8}＋{0x14 读/0x18 写} 计数调整＝**八体零 +0xc 触站＝8B 形成立＝value 位不存在机读**＝校验和谱链域零触＝**④两级委托 join＋init 站 991＋{+0x1c} 邻域新见**。

- 验证：探针 evidence/parsers/probe_audio_nodebnd_ev.py **25/25 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 49e3e5c798e48807256eb0c1514221a35226753f1dc152477e9831fd153e991f（摘要 1360B 纯 LF·探针 sha256 035a50856233bc3e29708c920a8d8bbc0b4b139c77b860d4185564f2d001bf41 12964B）＝recon11/12→facts11/12/14→gen_probe8 自 Game.dll 机械读数注入零手抄＝生成期检查侧红多笔全检查侧＝机器读数零改动＝docs/EVIDENCE.md 触及加跑 evidence_index_format（隔离树）。

- 对账：续棒令受理＝开工 fetch HEAD==origin/main==67f3fa6db＝**班中基点前移一笔** {ec0e6ada（RENDER-Q2TEARDOWN-W render R297 写码窗＝worldrender 台账面＝本面四档零触碰）}＝与本面零行为交集＝台账末节现读轮 131＝取轮 132＝「## 轮 132」台账/tr-audio 前沿行/证据档注记号头（九十六）/件名谱 nodebnd/git log 五处零占用＝班中复验在其落库新 HEAD 仍零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 账目：docs/evidence/e0291.md（取证注记九十六·BLOBFILE 自 HEAD blob（ec0e6ada）纯 LF 尾追加·显式 --base·九十四/九十五节在基零触碰）＋.zcode/plans/audio-asset-ledger.md（轮 132 节·同款·轮 120–131 节在基零触碰）＋docs/tracks/tr-audio.md（前沿轮 132 置顶·动态锚第一条前沿行〔轮 131 行〕1:1 前插·行数 35→36·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝audio 段扩 NODEBND token〔「A0HOST＋CALLER8＋CHDFIELD＋BCDD2＋NODEBND（126–132）」＝ec0e6ada 版行基·注记七十九/八十一/九十一/九十五/九十六节头承载〕＝格 145→153≤160〔脚本实测回填〕·段 [46/45/15/13/15/14] 全≤50·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_audio_nodebnd_ev.py＋evidence/summaries/audio-nodebnd-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/audio-nodebnd-ev-20261221.md（工作树形）＝crates 零触碰＝工作件留 .local/audio-bcdd2-ev-r131/ 不入仓＝沿留移交（轮 133 起·按需域窗）＝①attrs 其他位语义＝域窗沿留＝②+0x1c 第三成员＝域窗沿留＝③插入体正向全 SEQ＝域窗沿留＝④轮 131 沿留③④承原样＝**轮 131 节沿留移交①②就此闭合（attrs 0x40 位全域兑现＋0x4d 内存管理族关联＋节点 8B 形＝value 位不存在机读·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账轮 132 节「attrs 位语义与节点成员边界就此闭合」句核落库＝提交后收班。
## 轮 133（2026-12-21 AUDIO-NODELST-EV 续棒取证窗·GLM-5.3-Flash·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach/运行期探针·零视觉判读·零 crates·全量未跑〔多窗口令〕·轮 132 节沿留移交①②③兑现＝e0291 取证注记九十八〔让号改取九十八＝九十七被 RENDER-STORMBODY-EV 先落库保号〔㊱ 同谱〕·九十八零占用现读核〕）

- 目标：轮 132 节沿留移交①「attrs 其他位语义」②「+0x1c 第三成员机读定谳」③「插入体正向全 SEQ（+0xc 正证收口）」兑现；证据锚＝e0291 注记九十六（八体零 +0xc 负证）＋注记九十五（census）＋e0313 口径＋轮 129 定理＋e0017/e0055（CDataAllocator::Allocate 既档）＋轮 125 gslot reader 既档；查库先行＝空洞＝①f3 交叉/COL 多态性关联②+0x1c 定谳③插入体全 SEQ＝新面。

- 面貌数：**①attrs 末行 f3 交叉＝{0x40: 0×2149+4×143; 0x4d: 0×1092}**＝0x4d 根全多态-0 形＋**root COL census＝CDataAllocator 0 COL 非多态根／CLinkedNode 0 COL 非多态基座（mdisp 4 对合）**＝位名域词不猜＝**②+0x1c＝单调 push 计数器机读定谳**（push inc 0x18+0x1c 同步×991 域／拆除体 dec 0x18＋零 0x1c＝tail 形排除）＝**③插入体/拆除体正向全 SEQ 六体**＝owner {freelist@0x14, live@0x18, counter@0x1c}＋CDataAllocator 块 {next@−4} freelist 全解码＋payload vptr 0x6f960cbc/0x6f960bac（a010 族表 join）＋+0xc/+0x10 magic tag 四组（{0x5e6c6973,0x6066636c}／{0x5e6d6f64,0x6066706d}／{0x5e70726f,0x606c6e6b}／{0x6c5e7379,0x6c5e7379}）＝链摘除 next.prev/prev.next 双修＋freelist push lea ecx,[esi−4]＝**+0xc 数据 tag 正证＝8B 节点形正负双闭**。

- 验证：探针 evidence/parsers/probe_audio_nodelst_ev.py **13/13 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 cd0dbbcc20a490b6bed93370c07830f97c4252c5ce742f0f4cf26b8ca6a26083（摘要 1175B 纯 LF·探针 sha256 0d0ca1b08372cc3b92de29df4e44f08bb42ee55401720afb10745389106ad2fe 15605B）＝recon13/14→facts15/16→gen_probe9 自 Game.dll 机械读数注入零手抄＝生成期检查侧红多笔全检查侧＝机器读数零改动＝docs/EVIDENCE.md 触及加跑 evidence_index_format（隔离树）。

- 对账：续棒令受理＝开工 fetch HEAD==origin/main==7a0a5d1fc＝**班中基点前移两笔** {d47d6d06（RENDER-STORMBODY-EV render R298 续棒＝e0291 注记九十七先落库＝E-0291 行按其版行基重造〔形态⑰〕）→7bc9c954（BATTLE-VTDOM-EV battle R640＝E-0335 异行零交集）}＝与本面零行为交集＝台账末节现读轮 132＝取轮 133＝「## 轮 133」台账/tr-audio 前沿行/证据档注记号头（九十八）/件名谱 nodelst/git log 五处零占用＝班中复验在其落库新 HEAD 仍零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 账目：docs/evidence/e0291.md（取证注记九十八·BLOBFILE 自 HEAD blob（7bc9c954）纯 LF 尾追加·显式 --base·九十六/九十七节在基零触碰）＋.zcode/plans/audio-asset-ledger.md（轮 133 节·同款·轮 120–132 节在基零触碰）＋docs/tracks/tr-audio.md（前沿轮 133 置顶·动态锚第一条前沿行〔轮 132 行〕1:1 前插·行数 36→37·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝**迁档瘦身一笔＋NODELST 尾加段**〔「；FAM4DOM（R292）」token 迁出（承载注记八十九节头＋worldrender 台账 R292 节头在档机械核·R130 迁档先例同谱）＋尾加「；NODELST（133）」〕＝格 155→160≤160〔脚本实测回填〕·段 [46/37/46/15/12] 全≤50·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_audio_nodelst_ev.py＋evidence/summaries/audio-nodelst-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/audio-nodelst-ev-20261221.md（工作树形）＝crates 零触碰＝工作件留 .local/audio-bcdd2-ev-r131/ 不入仓＝沿留移交（轮 134 起·按需域窗）＝①attrs 位名＝域窗沿留＝②双计数器业务区分＝域窗沿留＝③轮 132 余项承原样＝④轮 131 沿留③④承原样＝**轮 132 节沿留移交①②③就此闭合（attrs 关联增补＋+0x1c 单调计数器＋插入/拆除正向全 SEQ＝+0xc 正证 8B 双闭·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账轮 133 节「attrs 关联增补与链栈机制就此闭合」句核落库＝提交后收班。
## 轮 134（2026-12-21 AUDIO-ATTRBIT-EV 续棒取证窗·GLM-5.3-Flash·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach/运行期探针·零视觉判读·零 crates·全量未跑〔多窗口令〕·轮 133 节沿留移交①②兑现＝e0291 取证注记一百〔让号改取一百＝九十九被 RENDER-STORMTARG-EV 先落库保号〔㊱ 同谱〕·一百零占用现读核〕）

- 目标：轮 133 节沿留移交①「attrs 位名机读定谳」②「双计数器业务区分」兑现；证据锚＝e0291 注记九十八（链栈机制）＋注记九十六（拆除体谱）＋注记九十五（census）＋e0313 口径＝骨架引用零重证；查库先行＝空洞＝raw 全形根分区＋0x49 细读＋COL 交叉＋读者分类/delta 搜＝新面。

- 面貌数：**①attrs raw 全形根分区＝{0x40×284 roots, 0x49×1 root＝TRefCnt 唯一根, 0x4d×6 roots（allocator 族）}＝0x49 链恰 7 全 CHD attr=1（MI 形·self 含 CSimpleFadeTimer/CUpperButtonBar/CHeroBar）＝0x04 位＝线性/MI 结构关联机读＝COL 交叉 {0x40: col1×225+col0×59; 0x49: col1; 0x4d: col1×5+col0×1}＝**位名 {0x1,0x4,0x8} 负证如实登记（不可机器判读·三关联已登记）＝**②双计数器读者分类＝only1c_read×1234／only18_read×11／only1c_write×11／双读站×463／delta 全域零站＝+0x18 占用计数（inc/dec 对偶）＋0x1c 单调 push 计数（仅 inc）＝机读形定谳·业务名域词沿留**。

- 验证：探针 evidence/parsers/probe_audio_attrbit_ev.py **12/12 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 313ee2444a840c11bb40828c2b9b43a357e350ef33277ea5e874da1bb95172ad（摘要 977B 纯 LF·探针 sha256 1ec08ec04c0607d25bf391fd8719a9e7130ccf0060e6e2751bd854b4d16eebf7 11578B）＝recon15/16→facts17/18→gen_probe10 自 Game.dll 机械读数注入零手抄＝生成期检查侧红多笔全检查侧＝机器读数零改动＝docs/EVIDENCE.md 触及加跑 evidence_index_format（隔离树）。

- 对账：续棒令受理＝开工 fetch HEAD==origin/main==f3ad6f53＝**班中基点前移一笔** {4cfe7953（RENDER-STORMTARG-EV render R299 续棒＝注记九十九先落库保号＝本窗让号改取一百·E-0291 行按其版行基重造〔形态⑰〕）}＝与本面零行为交集＝台账末节现读轮 133＝取轮 134＝「## 轮 134」台账/tr-audio 前沿行/证据档注记号头（九十九）/件名谱 attrbit/git log 五处零占用＝班中复验在其落库新 HEAD 仍零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 账目：docs/evidence/e0291.md（取证注记一百·BLOBFILE 自 HEAD blob（4cfe7953）纯 LF 尾追加·显式 --base·九十八/九十九节在基零触碰）＋.zcode/plans/audio-asset-ledger.md（轮 134 节·同款·轮 120–133 节在基零触碰）＋docs/tracks/tr-audio.md（前沿轮 134 置顶·动态锚第一条前沿行〔轮 133 行〕1:1 前插·行数 37→38·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝**ATTRBIT 尾加段**〔NODELST（133）行内后插「；ATTRBIT（134）」＝STORMTARG 版行基·audio 轮 126–132 段已被其窗迁出承原照抄〕＝格 129→142≤160〔脚本实测回填〕·段 [37/46/15/12/12/15] 全≤50·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_audio_attrbit_ev.py＋evidence/summaries/audio-attrbit-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/audio-attrbit-ev-20261221.md（工作树形）＝crates 零触碰＝工作件留 .local/audio-bcdd2-ev-r131/ 不入仓＝沿留移交（轮 135 起·按需域窗）＝①attrs 位名官方语义＝域窗沿留＝②双计数器业务名＝域窗沿留＝③轮 133 余项承原样＝④轮 131/132 沿留③④承原样＝**轮 133 节沿留移交①②就此闭合（attrs 三形根分区＋0x49＝TRefCnt MI 链形＋0x04 位＝线性/MI 关联＋双计数器占用/单调形定谳·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账轮 134 节「attrs 位分区与双计数器形就此闭合」句核落库＝提交后收班。
## 轮 135（2026-12-21 AUDIO-BITFORM-EV 续棒取证窗·GLM-5.3-Flash·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach/运行期探针·零视觉判读·零 crates·全量未跑〔多窗口令〕·轮 134 节沿留移交①②兑现＝e0291 取证注记一百零二〔让号改取一百零二＝一百零一被 RENDER-FUNCDOM-EV 先落库保号〔㊱ 同谱〕·一百零二零占用现读核〕）

- 目标：轮 134 节沿留移交①「attrs 位名官方语义机读定谳」②「双计数器业务名」兑现；证据锚＝e0291 注记一百（raw 三形根分区）＋注记九十八（push/unlink SEQ）＋e0313 口径＝骨架引用零重证；查库先行＝空洞＝①位级分解图②push/unlink 形全域站 census＝新面。

- 面貌数：**①attrs 位形全域分解图＝行级恰三形 {0x40×19490, 0x4d×2177, 0x49×7}＝位级 {0x01×2184＝0x08×2184 恒对·0x04×2177⊂组·0x02/0x10/0x20/0x80 全域零}＝根级 {0x40×284, 0x49×1＝TRefCnt（COL 1 多态）, 0x4d×6}＝位名负证形式化收口＝**②push/unlink 形全域站 census＝inc[+0x1c] 40 站／dec[+0x18] 121 站＝push 形 24 站（inc1c∧inc18）／unlink 形 121 站（dec18∧零 1c）＝对偶样本 join（0x6f0fd690/0x6f03a590 轮 133 既档）＝占用/单调形全域印证**。

- 验证：探针 evidence/parsers/probe_audio_bitform_ev.py **13/13 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 5eee6cf7cc3031f1c2dc70b3551f9b527fd9195eadfb414badaef2cb9ee2cbfc（摘要 867B 纯 LF·探针 sha256 6f4db66669d9583fd82d5ee294500ad7fd29584924307c12403896eec975e2ef 9549B）＝recon17→facts19→gen_probe11 自 Game.dll 机械读数注入零手抄＝生成期检查侧红多笔全检查侧＝机器读数零改动＝docs/EVIDENCE.md 触及加跑 evidence_index_format（隔离树）。

- 对账：续棒令受理＝开工 fetch HEAD==origin/main==f3ad6f53 后 FUNCDOM R300 落库＝**班中基点前移一笔** {56bd4d40（RENDER-FUNCDOM-EV render R300 续棒＝e0291 注记一百零一先落库保号＝本窗让号改取一百零二·E-0291 行按其版行基重造〔形态⑰〕·与本面零行为交集）}＝与本面零行为交集＝台账末节现读轮 134＝取轮 135＝「## 轮 135」台账/tr-audio 前沿行/证据档注记号头（一百零二）/件名谱 bitform/git log 五处零占用＝班中复验在其落库新 HEAD 仍零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 账目：docs/evidence/e0291.md（取证注记一百零二·BLOBFILE 自 HEAD blob（56bd4d40）纯 LF 尾追加·显式 --base·一百/一百零一节在基零触碰）＋.zcode/plans/audio-asset-ledger.md（轮 135 节·同款·轮 120–134 节在基零触碰）＋docs/tracks/tr-audio.md（前沿轮 135 置顶·动态锚第一条前沿行〔轮 134 行〕1:1 前插·行数 38→39·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝**迁档瘦身一笔＋BITFORM 尾加段**〔「；NODELST（133）」token 迁出（承载注记九十八节头）＋尾加「；BITFORM（135）」〕＝格 156→156≤160〔脚本实测回填·NODELST 迁出 −13＋BITFORM 尾加 +13＝净零〕·段 [37/46/15/15/12/13/12] 全≤50·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_audio_bitform_ev.py＋evidence/summaries/audio-bitform-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/audio-bitform-ev-20261221.md（工作树形）＝crates 零触碰＝工作件留 .local/audio-bcdd2-ev-r131/ 不入仓＝沿留移交（轮 136 起·按需域窗）＝①attrs 位名官方语义＝域窗沿留＝②双计数器业务名＝域窗沿留＝③轮 134 余项承原样＝④轮 131/132/133 沿留③④承原样＝**轮 134 节沿留移交①②就此闭合（attrs 位形全域分解图＋push/unlink 形全域站 census＝机制规模机读·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账轮 135 节「attrs 位形全域图与机制规模就此闭合」句核落库＝提交后收班。
## 轮 136（2026-12-21 AUDIO-BITNAME-EV 续棒取证窗·GLM-5.3-Flash·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach/运行期探针·零视觉判读·零 crates·全量未跑〔多窗口令〕·轮 135 节沿留移交①②兑现＝e0291 取证注记一百零四〔让号改取一百零四＝一百零三被 FUNCDOM2 先落库保号〕）

- 目标：轮 135 节沿留移交①「attrs 位名官方语义机读定谳」②「双计数器业务名」兑现；证据锚＝e0291 注记一百零二（位形全域图）＋注记一百（raw 分区）＋e0313 口径＝骨架引用零重证；查库先行＝空洞＝①符号承载搜索（RSDS/PDB）②owner 锚定读者全 SEQ＝新面。

- 面貌数：**①位名承载搜索＝RSDS CodeView 载荷在档（偏移 live==PIN）＋PDB 文件名串 {Bin/Game.pdb}＋构建机路径串 {work-git/warcraft3-repository} 在档＝符号承载唯一下游在档而 PDB 数据缺席＝不可机读负证形式化补全＋RTTI 结构名串全域零＝位名域窗沿留**＝**②owner 锚定 reader 体 0x6f04ac90 全 SEQ（59 行）＝{lea ecx,[esi+4]（节点基座 join 轮 131）＋mov [esi+0x10],0（数据域写零承 8B 形）＋cmp [esi+0x18],edi＋jbe（占用计数循环界行为学正证）}＝空检站 census 221 live==PIN**。

- 验证：探针 evidence/parsers/probe_audio_bitname_ev.py **14/14 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 602a75a9c74df94fe8c78e317640fb62bc0f7618011c7b2bfd73cf9ba4ab8012（摘要 900B 纯 LF·探针 sha256 abb9e6874160ee0e40e78d74b1987ee14ab2c1385b85928b19e244cb6231d01f 10844B）＝recon18→facts20→gen_probe12 自 Game.dll 机械读数注入零手抄＝生成期检查侧红多笔全检查侧＝机器读数零改动＝docs/EVIDENCE.md 触及加跑 evidence_index_format（隔离树）。

- 对账：续棒令受理＝开工 fetch HEAD==origin/main==6e1726cea＝**班中基点前移一笔** {ebe183a4（BATTLE-VTDOM3-EV battle R642 续棒＝E-0335 行＝E-0291 零触碰）}＝与本面零行为交集＝台账末节现读轮 135＝取轮 136＝「## 轮 136」台账/tr-audio 前沿行/证据档注记号头（一百零四）/件名谱 bitname/git log 五处零占用＝班中复验在其落库新 HEAD 仍零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 账目：docs/evidence/e0291.md（取证注记一百零三·BLOBFILE 自 HEAD blob（ebe183a4）纯 LF 尾追加·显式 --base·一百零一/一百零二节在基零触碰）＋.zcode/plans/audio-asset-ledger.md（轮 136 节·同款·轮 120–135 节在基零触碰）＋docs/tracks/tr-audio.md（前沿轮 136 置顶·动态锚第一条前沿行〔轮 135 行〕1:1 前插·行数 39→40·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝**迁档瘦身一笔＋BITNAME 尾加段**〔「；ATTRBIT（134）」token 迁出（承载注记一百节头）＋尾加「；BITNAME（136）」〕＝格 133→146≤160〔脚本实测回填·承 FUNCDOM2 版行基〕·段 [46/15/15/12/13/12/14/12] 全≤50·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_audio_bitname_ev.py＋evidence/summaries/audio-bitname-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/audio-bitname-ev-20261221.md（工作树形）＝crates 零触碰＝工作件留 .local/audio-bcdd2-ev-r131/ 不入仓＝沿留移交（轮 137 起·按需域窗）＝①attrs 位名官方语义＝域窗沿留＝②双计数器业务名＝域窗沿留＝③轮 135 余项承原样＝④轮 131/132/133/134 沿留③④承原样＝**轮 135 节沿留移交①②就此闭合（RSDS 承载在档＋walk 体行为学正证＝8B 节点形三重收口·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账轮 136 节「位名承载搜索与读者形就此闭合」句核落库＝提交后收班。
## 轮 137（2026-12-21 AUDIO-NEGCLOSE-EV 收面笔·GLM-5.3-Flash·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach/运行期探针·零视觉判读·零 crates·全量未跑〔多窗口令〕·轮 136 节沿留移交①②兑现＝收面笔＝e0291 取证注记一百零五〔一百零五零占用现读核〕）

- 目标：轮 136 节沿留移交①「attrs 位名官方语义机读定谳」②「双计数器业务名」收面（调度令「零可解按负证汇总收面·不重复空转」授权）；证据锚＝e0291 注记一百零四（RSDS/walk 体）＋一百零二（位形全域图）＋一百（raw 分区）＋e0313 口径＝骨架引用零重证；查库先行＝负证形式化 PIN 三合一＝新面。

- 面貌数：**①位名负证形式化三合一 PIN＝位形三态 live==PIN（0x40×2292, 0x4d×1092 精化形末行）＋RTTI 结构名五针全域零＋RSDS/PDB 在档而 PDB 本体不在语料**＝**②cmp [reg+0x1c] 全域站 160 live==PIN＝push 计数有阈值检查消费形**＝**③读者全本体 walk 14 行含 END live==PIN**＝收面判据＝位形空间零新态＋承载零新发现＋消费形已有正证＝不重复空转。

- 验证：探针 evidence/parsers/probe_audio_negclose_ev.py **7/7 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 bf92702e4db2bdbd958fe33ba8b52a36e45cdfb19ab7e1c73f0cc84ca4a82d95（摘要 715B 纯 LF·探针 sha256 11cdaac8e0a9d03ec66ba497b6b15f086752fb6403b68b2e0e3e6e017aaef565 7639B）＝recon19→facts21→gen_probe13 自 Game.dll 机械读数注入零手抄＝生成期检查侧红多笔全检查侧＝机器读数零改动＝docs/EVIDENCE.md 触及加跑 evidence_index_format（隔离树）。

- 对账：续棒令受理＝开工 fetch HEAD==origin/main==50550ed43＝**班中基点前移零笔（构建时现读复核）**＝台账末节现读轮 136＝取轮 137＝「## 轮 137」台账/tr-audio 前沿行/证据档注记号头（一百零五）/件名谱 negclose/git log 五处零占用＝班中复验在其落库新 HEAD 仍零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 账目：docs/evidence/e0291.md（取证注记一百零五·BLOBFILE 自 HEAD blob（50550ed43）纯 LF 尾追加·显式 --base·一百零三/一百零四节在基零触碰）＋.zcode/plans/audio-asset-ledger.md（轮 137 节·同款·轮 120–136 节在基零触碰）＋docs/tracks/tr-audio.md（前沿轮 137 置顶·动态锚第一条前沿行〔轮 136 行〕1:1 前插·行数 40→41·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝**NEGCLOSE 尾加段**〔NODELST（133）行内后插「；NEGCLOSE（137）」〕＝格 146→160≤160〔脚本实测回填·恰顶〕·段 [46/15/15/12/13/12/14/12/13] 全≤50·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_audio_negclose_ev.py＋evidence/summaries/audio-negclose-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/audio-negclose-ev-20261221.md（工作树形）＝crates 零触碰＝工作件留 .local/audio-bcdd2-ev-r131/ 不入仓＝沿留移交（轮 138 起·按需域窗）＝①attrs 位名官方语义＝域窗沿留（负证形式化收口）＝②双计数器业务名＝域窗沿留＝③轮 136 余项承原样＝④轮 131–135 沿留③④承原样＝**轮 136 节沿留移交①②就此收面（位名/业务名负证形式化收口·落档不落码·不重复空转）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账轮 137 节「位名/业务名负证收面」句核落库＝提交后收班。
