# AUDIO-TAIL78-EV 任务记录（audio 台账轮 78·2026-12-17·续棒窗）

## 目标
消费轮 77 沿留①＝释放体 4950/4980（BL/CL 条目引用计数 Release）caller 六站宿主体级与业务归属销案。纯取证零码·零桥 capstone＋PE 直读。

## 对账
- 调度基点 2d921653 现读＝开工 fetch 后 HEAD=24d5d96e（班中 63239a39 MENU-MEASURE R449／f23e8e78 RENDER-MTX17 R145／24d5d96e BATTLE-THETA-EV R456 先落·menu/render/battle 域零交集）＝audio 台账 blob 未变·末节仍轮 77＝取号轮 78 零撞号。
- 任务面零被消费；盘面 audio 台账/tr-audio 两 M＝轮 77 BLOBFILE 不回写伪影（权威面走 HEAD blob）；他窗在途件零触碰。

## 证据 ID 与资源/REA 依赖
- 消费既档：E-0281 轮 74 事实㊼（4950/4980 extents/语义/E8 恰 3 census）＋轮 72 事实㊲（0x6fbe4054=CLinkList 表/0x6fbe407c=CBoneList 表）＋e0223ev85 摘要（FUN_6f1811e0 fp=0x194 记载）＝零重证；零新 REA job／零新 raw／零新 E-ID（e0281 增补节内新事实编号 57–58）。
- 桥未用＝全程零桥 capstone＋PE 直读·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台。

## 定谳（e0281.md 增补节·事实 57–58）
**事实 57 释放体 caller 宿主面＝CSpriteUber_ 析构/槽写族**：六站归属五宿主＝
1. FUN_6f1811e0 [0x6f1811e0,0x6f181537) 855B（机器扫 extent）＝**CSpriteUber_ 基础 dtor**：段序＝[+0x80] 子对象环清→[+0x64] call 4980（CL 条目 Release·表 0x6fbe4054）→清零／[+0x68] call 4950（BL 条目 Release·表 0x6fbe407c）→清零→批量成员链框摘链 walk（每成员 **vt 切 CBaseManaged 0x6f964634 后摘链清零＝「先切基类再摘链」析构序**）；
2. **RTTI＝vt 0x6f9647bc→.?AVCSpriteUber_@@（TD 0x6fb81790）·0x6f964634→.?AVCBaseManaged@@（TD 0x6fb81818）**＝caller 面业务归属＝精灵 Uber 类（COL/TD 绝对 VA 形态·本镜像无 reloc·TD 在 .data）；
3. FUN_6f181e50＝vt+0 槽 scalar deleting dtor（call base dtor→flag&1∧this→#403 "delete" 经 0x6f1205ce＝deleting→base 二级形）；
4. FUN_6f184610/6f184830（19B 空守卫包装·call 4950/4980）＋FUN_6f184630/6f184850（29B 槽 setter·[this+0x68]=BL 条目/[this+0x64]=CL 条目 旧值 Release 后换新）＝**四微体＝在役虚方法**（初判「编译复写孤儿」被 dword 通道推翻·机器读数为准）：E8/E9 零＋dword＝.rdata 虚表槽在役 {610∈{46dc,4754,4934}·630∈{481c,48bc}·830∈{46d8,4750,4930}·850∈{4818,48b8}}＝成对双槽对 {+0=830,+4=610}/{+0=850,+4=630} ×五类虚表（含 CSpriteUber_ vt+7/+8）＝派生树多类共槽虚分派（**轮 77 孤儿判读不外推**＝三微体 dword 真零维持分立）；
5. caller 面＝1811e0 E8 恰 2 {0x6f181ae6∈FUN_6f181ae0·0x6f181e56∈vt+0 dtor}＋E9 1 {0x6f180cb0 尾跳别名}＋dword 0。

**事实 58 +0x64/+0x68 槽写站全库面**：CSpriteUber_ 槽写站恰＝1811e0 清零两站＋setter 四体＝静态面完备（0x6f107xxx 等同偏移写站不伴随 4950/4980＝异类同偏移注记）；4950/4980 extent/caller 复钉零漂移＝释放面闭环。**勘正候选**＝e0223ev85「fp=0x194」extent 偏小（机器扫 0x357B）＝归 e0223 域裁定。

## 实现范围
evidence/parsers/probe_audio_tail78_ev.py＋evidence/summaries/audio-tail78-ev.txt 两新件＋docs/evidence/e0281.md 增补节（BLOBFILE 自 HEAD blob 24d5d96e 纯 LF 尾追加·显式 --base）＋台账轮 78 节（同口径）＋docs/tracks/tr-audio.md 前沿行 1:1 锚替换（11 行守恒）＋本任务记录新件；EVIDENCE.md/TRACKS.md 索引 token 零触碰；evidence_index_format 未跑＝索引表零触碰；crates/ 零触碰；工作件留 .local/audio-tail76-ev/（recon7–9/build_blobs78/增量文本）不入仓。

## 验证结果（定向；全量未跑〔多窗口令〕；纯取证零 crates 无 cargo 门）
探针 37/37〔首跑 9 红全自身钉值缺陷/判读修正＝四微体 extents 尾字节手数错×4／raw tail c9 误写 5d／dword 通道推翻四 setter「编译复写孤儿」初判＝改判在役虚方法（.rdata 虚表槽清单全钉）〕＝机器读数为准逐笔修正钉值零改动＝--write 双跑同哈希 sha256 `c3a37ea924f6788ab46eb2fbb577be64e401752233257709a9b5ae7f17820d18`＋--check 复跑 38/38（含 summary_hash）；S0 sha 门＝基准哈希核符。

## 未决项（沿留移交·轮 79 起）
①FUN_6f181ae0/0x6f180cb0 两 caller 宿主体级与 CSpriteUber_ 全方法族（vt+1..+11）＝模型域按需；②uc sim1 干净复跑＝内存富余窗；③轮 69/70 沿留接转＝e0336/e0250 归属窗；④孤体子图运行期判别＝运行期他机。

## 适用范围
Game.dll e04d1716…0c3a 静态字节；RTTI 走链配方＝COL/TD 绝对 VA＋TD 在 .data；CSpriteUber_ 全方法族体级＝本刀未逐＝按需。
