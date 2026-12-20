# AUDIO-HITCC-EV 任务记录（audio 台账轮 92·2026-12-20）

## 目标

render 台账 R243 沿留移交⑤「hit_cc 声域件」承交兑现（R238② 承交面·R239–R244 五轮承原样续交归声域域窗）：hit_cc 两体 0x6f144440（197B/65）与 0x6f144e00（37B/13）真界 R238② 已闭（ret_cc11·承档引用零重钉），本刀新取证＝两体上游 caller 谱（E8+E9+全节 dword 三通道普查＋站宿主 extent 区间包含核验）＋逐体语义归判＋上游 caller 链业务名（既档 join·业务名不发明）＋停播/注销链归属叙述与沿留移交。

## 证据 ID 与依赖

- 消费既档：E-0291（e0291.md R238② hit_cc 真界／R239② 语义承档／R241② 哨兵编码／R236② 0x6f146130/0x6f1462c0 join／R237③④ 死桩带·占位体）；E-0129（e0129.md 事实④ 屏乐装载停链与 FUN_6f33b670 定时形·⑤ HSOUND 核·⑥ 播放提交·⑧ mss32 包装层 stop_sample）；E-0279（e0279.md:655 FUN_6f33d940 门检查体 0x6f144c10 与九站 caller 族·FUN_6f32f200 按类停）；E-0328（杀柄原语 0x6f057790）；R243 U3（atexit 0x6f77121f）；tr-audio R82（位字原语 clear/raise＝FUN_6f3399d0/6f339a60·AudioDirector.master_flags 已落码模型）。
- 零新 REA job（查库零空洞）；零桥 capstone＋PE 直读；Game.dll sha256 e04d1716…0c3a 动前实跑一致。
- 资源：testdata/WarcraftIIIFrozenThrone/Game.dll（目标唯一二进制）。

## 实现范围（纯取证零码）

1. 三通道普查（E8/E9/全初始化节 dword）：A 体全零静态引用（死体候选带界负结论）；B 体恰一站 E9 尾跳 0x6f33b17c。
2. 站宿主归容（cc 墙回扫＋序言首字节优先＋指令起点对齐＋无缝打包带链式续走）：B 唯一站真宿主 0x6f33b120（lesson 131 假宿主 0x6f33b144 第三度复发机证）。
3. B 上游链闭合＝静音→停播级联产品链：位字原语 clear/raise（0x6f3399d0/0x6f339a60·R82 已落码模型 join·bit0x200 支尾跳）→静音旗门 0x6f339290（[0x6fb6949c]）→判定门 0x6f33a250→音乐停链助手 0x6f33b120（三全局句柄 {0x6fbe61cc/61d0/5b5c}·杀柄 0x6f057790×2·检查体 0x6f144c10）→B→stop_sample 0x6f1712d0（e0129⑧ join）；延迟重试装载臂 0x6f339be0（e0129④ FUN_6f33b670 同族形）定时回调 0x6f3308e0。
4. A 体语义归判＝声效对象链 A 摘挂复合体：esi==0 支挂起链释放（R241② 哨兵同族五行）＋esi!=0∧[+0x1ac]==3 门支成员节点链头插（[edx+4]=edi 回指）＝勘正候选（R239②「全局链摘除惯式」机读精化＝摘除/头插两支并存·历史节原文不回改）。
5. 全局链家族＝双链 {0x6fb66f7c/80/84｜0x6fb66f88/8c/90}＋动态初始化桩×2（0x6f004af0/c20·atexit＋哨兵＝R241② 同族新实例）＋拆卸孪生×2（0x6f944bb0/e80·0x6f146130 join）＋.rdata 五槽函数指针表 0x6f94efe0..eff0（注册表形态·COL 判定负）。
6. 0x6f141760 链 B 流句柄释放体（第二 CS 0x6fbda788）＝0x6f169840 函数指针实参间接频道；按类停族臂 0x6f32f440 四站；链 A 读方五站宿主→0x6f1706f0；关停总装 0x6f33d380（RTTI 三串＋杀柄×4＋Miles shutdown）。

## 未决项／沿留移交

①A 体运行期可达性（三通道全零死体候选·他机/谱域窗）②.rdata 五槽表宿主语义（静态域窗）③0x6f1f81f0 thunk 数据站 0x6f1eed6c 宿主④0x6f33a250/0x6f33c360 own-body（装载链域窗）⑤'.G'/'.I'（运行期他机承原样）。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_audio_hitcc_ev.py：**235/235 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希 sha256 a521feb3c359cc8ae20bbf3e75cedcbb04ac7e555e3a327a2bdfd6ffc584d034（摘要 evidence/summaries/audio-hitcc-ev.txt 9293B 纯 LF；探针 sha256 efcb17c0067332d471bc5fc98ce9d15cf8e6d4727accff024008dd3106b1a40b·62476B）；--check 退出码 0。
- evidence_index_format：E-0291 行触及后实跑（读数见提交前复核）。
- cargo 全量未跑（多窗口令；本刀纯取证零 crates 触及）。
- 班中自检红五笔全检查侧（机器读数为准改检查侧零钉值改动）：wall 对拍 2→3 字节口径／raise 体无 not 指令断言撤／GREF 场址站 containment-only 修正／lesson 131 假宿主＝host_of 补序言优先＋无缝带链式续走／builder token @@ 形撞 MSVC RTTI 名尾＝[[PIN]] 形改。

## 对账与账目

- 开工 fetch HEAD==origin/main==126606e87；台账末节现读轮 91 取轮 92（节头零占用）；「取证注记十五」开工时零命中，落位前现读已被 RENDER-Q2LEASE-EV R244 占（其沿留⑤承原样移交本窗＝零撞车零重叠·本节改挂十六）。
- 班中基点前移多笔（battle R581/R582·render R244·menu R518·补录）全与本面零行为交集；落库前现读终基重建 blob·显式 --base。
- 账目：docs/evidence/e0291.md（取证注记十六·BLOBFILE 尾追加·显式 --base）＋docs/EVIDENCE.md（E-0291 行增补列尾 token·格 155≤160·段 26≤50·CR 守恒 397）＋docs/tracks/tr-audio.md（前沿行 1:1 锚替换＋可写刀⑤挂出·行数守恒）＋evidence/parsers/probe_audio_hitcc_ev.py＋evidence/summaries/audio-hitcc-ev.txt（PATH=blobfile 等号形）＋.zcode/plans/audio-asset-ledger.md（轮 92 节·同款）＋本任务记录＝crates/ 零触碰＝工作件留 .local/audio-hitcc-ev-r92/（recon1-5·gen_probe·probe_template·register）不入仓＝他窗在途件（ctrlgroup/modes/sdbhost20 系）零触碰零卷入。

## 红线自查

零 War3.exe 启动／attach／运行期探针；零视觉判读／OCR／图像生成；零新 REA job（先查库·空洞才投·本刀零投）；零覆盖他窗产出；unicorn/执行台未使用；sentinel --fix clean；提交走 window_stage commit（显式 --base·禁止 git add -A/.）。
## 续棒笔（轮 93·2026-12-20·同会话续棒 1/2）

### 目标

轮 92 沿留移交静态面 ②③④ 兑现（①A 体运行期可达性⑤'.G'/'.I' 承原样不派）：②.rdata 五槽表 0x6f94efe0..f010 表宿主语义（静态域窗）③0x6f1f81f0 thunk 数据站 0x6f1eed6c 宿主（间接频道面）④0x6f33a250 判定门/0x6f33c360 装载臂 own-body（音乐装载链域窗）。

### 证据 ID 与依赖

- 消费既档：R243 U3（__doexit/atexit/init 表 1999 项）；e0291:683（R235② CS/池/SOUNDIDHASH 注册桩既档）；e0324（common.j native 表 StopMusic=0x6f1f81f0/ResumeMusic=0x6f1f32d0 既档）；e0279:659/681（FUN_6f339be0 收尾体既档＋沿留② 门源挂号）；e0129④/未决①（屏乐装载停止链＋0x6f33c360 挂号）；e0213:573（0x6f329be0/0x6f33e1c0 门桩）；轮 92 取证注记十六（本窗前笔）。
- 零新 REA job；零桥 capstone＋PE 直读；Game.dll sha256 e04d1716…0c3a 动前实跑一致。

### 实现范围（纯取证零码）

1. init 表界定谳：__doexit 双 _initterm 实参机读＝动态初始化表 [0x6f94eb54,0x6f950a94) 2000 槽（0x6f77267c）＋4 槽小表 [0x6f950a98,0x6f950aa8)（0x6f772682）；轮 92 五槽→二十槽 0x6f94efc0..f010 全落大表＝CRT 动态初始化表音频段。
2. 二十桩全谱类装订：哨兵链桩×7（七链家族·轮 92 双链扩容）/CS 注册桩×4（**第四 CS 0x6fbda7a0 新钉＝R235② 三 CS 补遗**）/池 ctor 桩×2/SOUNDIDHASH 桩/裸拆卸桩/哈希表桩×2/表桩×5＝每桩 atexit→拆卸体整链。
3. native 注册体正名：0x6f1eed6c 宿主＝0x6f1ee8f4（3214B/648·160 行注册体）＝**轮 92 勘正候选成立＝0x6f1f81f0＝StopMusic native**（名串/签名 '(B)V' 字节级机读）＝间接频道闭合；注册原语 0x6f7e3710（370B/125）。
4. 判定门 0x6f33a250（28B/10·主句柄∧检查体谓词·E8 恰 7 站宿主全归容）＋装载臂 0x6f33c360（182B/49·旗门→屏乐装载/播放提交/定时重布防·E9 恰 4 站含 ResumeMusic native）＋停后重装臂 0x6f339af0（51B·停止链原语对→尾跳装载臂）＝e0279:681 沿留②与 e0129 未决① 挂号清账。

### 未决项／沿留移交

①A 体运行期可达性（承原样）②注册体 0x6f1ee8f4 自身可达通道③0x6f7e3710 深层④0x6f339c60 own-body⑤0x6f13f750/0x6f13f7d0/0x6f78a330 own-body（表域窗）⑥'.G'/'.I'（运行期他机承原样）。

### 验证结果（实际输出）

- 探针 evidence/parsers/probe_audio_hitcc2_ev.py：**223/223 SELF-CHECK ALL PASS**；--write 双跑＋--check 同哈希 sha256 37d0d330df3dd2209d9acc2b8fa1880e03816c0013467ed712259d8e9903e58a（摘要 evidence/summaries/audio-hitcc2-ev.txt 6146B 纯 LF；探针 sha256 6086b9e9c3bff0227a72140f579c1bc45ce36f2b6328b4466991c37dc294d67e·50171B）。
- evidence_index_format：E-0291 行触及后实跑（读数见提交前复核）。
- 全量未跑（多窗口令；纯取证零 crates 触及）。
- **班中事故一笔（如实登记）**：模板 SUMMARY_REL 沿用轮 92 路径致首跑 --write 误覆已落库轮 92 摘要件＝当场 `git show HEAD:` 字节复原（a521feb3…9293B 逐位恒等回验）＋SUMMARY_REL 改 audio-hitcc2-ev.txt 后重走验收＝已落库件零损伤。
- 班中自检红 15 笔全检查侧（seg.values() 槽址域误查／S1 四笔＋S2 三笔元组位 [1]→[0]／S5 d840 行址 0x6f33c3ff→0x6f33c400／builder u32 缺席／callers_of 三元组解包——机器读数为准改检查侧零钉值改动）。

### 对账与账目

- 开工 fetch HEAD==origin/main==de1634a86（Q2LEASE-EV2 R245 落库·取证注记十七占号＝本节顺延十八·零重叠）；台账末节轮 92 取轮 93；件名谱 audio-hitcc2 零占用。
- 账目：docs/evidence/e0291.md（取证注记十八·BLOBFILE 尾追加·显式 --base）＋docs/EVIDENCE.md（E-0291 行增补列锚前插 token「；hit_cc 续静态三面（轮 93）」·格 149≤160·段 18≤50·CR 守恒 397）＋docs/tracks/tr-audio.md（前沿行 1:1 锚替换·行数守恒）＋evidence/parsers/probe_audio_hitcc2_ev.py＋evidence/summaries/audio-hitcc2-ev.txt（PATH=blobfile 等号形）＋.zcode/plans/audio-asset-ledger.md（轮 93 节）＋本任务记录续笔＝crates/ 零触碰＝工作件留 .local/audio-hitcc2-ev-r93/ 不入仓＝他窗在途件（RENDER-LEASETASK-W drawpass 系·sdbhost20 系）零触碰零卷入。

### 红线自查

零 War3.exe 启动/attach/运行期探针；零视觉判读；零新 REA job（查库先行三面既档 join 全中＝零空洞）；零覆盖他窗产出（轮 92 摘要误覆事故已当场复原并登记）；sentinel --fix clean；提交走 window_stage commit（显式 --base）。
## 续棒笔二（轮 94·2026-12-20·同会话续棒 2/2 到限交棒）

### 目标

轮 93 沿留移交静态面 ②③④⑤ 兑现（①A 体运行期可达性⑥'.G'/'.I' 承原样不派）：②注册体 0x6f1ee8f4 自身可达通道③0x6f7e3710 深层④0x6f339c60 own-body⑤0x6f13f750/0x6f13f7d0/0x6f78a330 own-body（表域窗）。

### 证据 ID 与依赖

- 消费既档：轮 92/93 本窗前笔（e0291 取证注记十六/十八）；e0324（common.j native 表）；e0213/e0328（TLS 原语 0x6f04efb0）；e0291:683（SOUNDIDHASH 既档）；R243 U3（atexit）；round93 S10（0x6f0296f0 关停 thunk）；e0231（0x6f2b3590 装载屏）；tr-audio（0x6f339520 UI 忙位）。
- 零新 REA job；零桥 capstone＋PE 直读；Game.dll sha256 e04d1716…0c3a 动前实跑一致。

### 实现范围（纯取证零码）

1. ②注册体真入口定谳：0x6f1ee8f4＝假起点（首字节 E9 垃圾跳＋站前 CC＝mov edx,0x6f96e9cc 行 imm 首字节·walk 穿外部 E9 再同步＝伪 extent 3214B/648/伪 rows 160 复现机证）＝**轮 93 extent 勘正候选成立**；真入口 0x6f1e9a30（E9→0x6f7e2e40 TLS 支援带首链 37B/12·0x6f04efb0 既档 join）＝片段 [0x6f1e9a30,0x6f1ef582)＝行块 1167 站＋StopMusic 行 16B 复钉＝**E8 callers 恰 3 站** {0x6f027700（171B/44·CSynchronousData delete 串带）/0x6f1c1f20（710B/200）/0x6f1c5bb0（1249B/324·war3map 串带＋0x6f339520＋0x6f2b3590 既档 join＋直调行块头）}＝地图装载序列被调 worker＝**round93「E8 零」勘正候选成立**。
2. ③注册原语 0x6f7e3710 own-body 全 SEQ（370B/125 ret_true_pad）＝签名串解析原语（0x6f7e2d20 哈希查名 40B/18＋逐字符扫描＋[edx+0x20] 参数计数＋类型跳表 [0x6f7e3884]/LUT [0x6f7e38a4] extent 外紧邻＋Storm!#501 0x6f1205d4＋尾 cookie 守卫）＝caller 域框架 2582 站/107 宿主（E9 零·抽样 10 站 live 复核）。
3. ④0x6f339c60 own-body（82B/21 ret_cc14）＝判定门→0x6f145a20（49B/16 新钉·Miles shutdown 邻域）→延时参数化重布防同族形（esi 变体）＝E8/E9/dw 三通道全零＝死体候选带界负结论。
4. ⑤表域三 ctor own-body：0x6f13f750/0x6f13f7d0（118B/30 ret_cc10 孪生·caller 恰 1 私有 ctor 桩）＋0x6f78a330（70B/21 ret_cc10·E8 恰 34 站/32 宿主跨域＝audio 五表桩＋跨域 27 站）＋vt COL 走查（lesson 142 配方）＝五表 vt 0x6f961e7c→TD `.?AV?$TExtraInstanceRecycler@UMilesMemoryBlock@@@@`（Miles 内存块回收器×5）＋SOUNDIDHASH vt 0x6f961e40→`.?AV?$TAllocatorHashTable@USOUNDIDHASH@@VHASHKEY_NONE@@$0IA@@@`（e0291:683 COL 级正名）。

### 未决项／沿留移交

①A 体运行期可达性（承原样）②注册体真入口前链（TLS 支援带 0x6f7e2e70 缝接余段＝JASS 脚本系统域）＋三 caller 宿主 own-body 谱③107 注册宿主域谱④0x6f145a20 深层＋0x6f339c60 运行期间接通道⑤'.G'/'.I'（运行期他机承原样）。

### 验证结果（实际输出）

- 探针 evidence/parsers/probe_audio_hitcc3_ev.py：**92/92 SELF-CHECK ALL PASS**；--write 双跑＋--check 同哈希 sha256 7564da49d80681b489e24cc36245b46a2b1bf0079effa5093ba87dd37074e43e（摘要 evidence/summaries/audio-hitcc3-ev.txt 4653B 纯 LF；探针 sha256 f63c26ed129a483d72cbea56e69b03ca9cf910488a8619fa52b81547721eef2c·71415B）。
- evidence_index_format：E-0291 行触及后实跑（读数见提交前复核）。
- 全量未跑（多窗口令；纯取证零 crates 触及）。
- SUMMARY_REL 教训沿守：摘要路径改 audio-hitcc3-ev.txt 后首跑＝轮 93 误覆事故不复现（三轮摘要哈希互证 {a521feb3/37d0d330/7564da49} 全恒等）。
- 自检红若干笔全检查侧（S1/S2 元组位 [1]→[0]／抽样 11 形改 ≥10／S5 行址邻行 0x6f33c3ff→0x6f33c400／builder u32 缺席／callers_of 三元组解包／gen_facts 站址手推两笔 0x6f1ee8ee→0x6f1ee8f2＝ba 操作码机读定位——机器读数为准改检查侧零钉值改动）。

### 对账与账目

- 开工 fetch HEAD==origin/main==5f0412bb9；台账末节轮 93 取轮 94；件名谱 audio-hitcc3 零占用；「取证注记十九」落位前现读已被 RENDER-LEASETASK-W2 R247 占＝本节顺延二十（零重叠）；班中基点前移多笔 {audio 轮 93 两笔→R246→R247} 全与本面零行为交集·落库前现读终基重建 blob·显式 --base。
- 账目：docs/evidence/e0291.md（取证注记二十·BLOBFILE 尾追加·显式 --base）＋docs/EVIDENCE.md（E-0291 行增补列锚前插 token「；hit_cc 到限四面（轮 94）」·CR 守恒 397）＋docs/tracks/tr-audio.md（前沿行 1:1 锚替换·行数守恒）＋evidence/parsers/probe_audio_hitcc3_ev.py＋evidence/summaries/audio-hitcc3-ev.txt（PATH=blobfile 等号形）＋.zcode/plans/audio-asset-ledger.md（轮 94 节）＋本任务记录续笔＝crates/ 零触碰＝工作件留 .local/audio-hitcc2-ev-r93/ 不入仓＝他窗在途件零触碰零卷入。

### 红线自查

零 War3.exe 启动/attach/运行期探针；零视觉判读；零新 REA job（查库先行四目标库外零在档＝零空洞）；零覆盖他窗产出（SUMMARY_REL 教训沿守·三轮摘要互证）；sentinel --fix clean；提交走 window_stage commit（显式 --base）。
