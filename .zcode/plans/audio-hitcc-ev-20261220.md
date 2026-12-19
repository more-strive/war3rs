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
