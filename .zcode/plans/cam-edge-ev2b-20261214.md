# CAM-EDGE-EV2B 边缘滚动域接替取证窗任务记录（2026-12-14，battle 台账 R336；LF）

## 目标（任务书）

消化死窗 CAM-EDGE-EV2（sess_52b376d0，2026-12-14 17:49 idle 零提交＝集体额度暂停批）留盘未跟踪件并接续其原任务面（R335 CAM-EDGE-EV 沿留移交清单），纯取证零码：
a) 解析死窗留盘四 raw（ev59-a-minimap-pipeline/b-cmdbar-present/c-upperbutton/d-healthbar-emit）判断取证面归属；
b) 续 R335 沿留面＝0x6f772xxx 未析簇逐体／FUN_6f366950 屏界换算／速度因子读者域／mgr+0x4fc 零读站与 +0x500 唯一读站 0x6f7a798e 归属／CGameUI ctor 成员创建面／FUN_6f3739e0 后两 caller／+0x88 读方／业务名语料对照；
c) 运行期面零触碰只登记（[0x6fbe4fd0]=1 运行期写方＝他机）；产品侧旧读对齐归产品域窗只登记。
边界：零 War3.exe 启动/attach、零视觉判读、零 unicorn/执行台；不触碰 EVIDENCE.md/TRACKS.md 及他窗在途件。

## 开工对账（现读为准，班中动态重读）

- 基准二进制哈希实测吻合：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- 开工 HEAD＝3a4ca383（MENU-W30）；班中五度前移逐一核对账目零涉本窗触及件：23a76f5d（HUD-PRESENT-EV R337）→f39d683b＋ca4ca4b5（render 线 RENDER-EV-99/99d）→81a2ef04（WSIM-W31 R338）＝**共享档 blob 自 81a2ef04 重造**。
- **号域判定＝预占号 R336 兑现**：前身 CAM-EDGE-EV2 任务书在途预占 R336（盘面留盘任务记录 cam-edge-ev2-20261214.md）；HUD-PRESENT-EV R337 台账节明注「预取 R337＝CAM-EDGE-EV2 并行窗在途预占 R336」；本窗开工台账末节实读 R335→落库前重读 R338＝号位非递增属预占兑现非撞号（WSIM-EV17 R270 在途占号先例同型）。
- **ev59 四 HUD raw 归属判定＝HUD-PRESENT-EV R337（不越域认领）**：任务书第一步解析四 raw＝机械锚核（6f39a680∈minimap-pipeline／6f3afe40∈cmdbar-present／6f356ac0∈upperbutton／healthbar-emit 无本窗锚无本窗锚）＋HUD-PRESENT-EV 自身台账节自认 ev59-a/b/c/d 四 job＝其取证面 A/B/C/D；本窗零触碰零登记（R337 已落库收编四 job 四 raw）。
- **死窗自投 job 收编**：`evidence/jobs/ev59-a-edge-resolve.json`（留盘在库，无 raw）×spool 发现 `out-20261214094859-ev59-a-edge-resolve-5hpo.json`（779291B，17:48 落盘＝job 已完成返回未及拷贝）＝收编入 evidence/raw/；job 面与本窗任务面完全对齐（0x6f7a798c 读站归属/0x6f3a68c6+0x6f3a7078 后两 caller/0x6f3799ad+0x6f3a6ce4+0x6f37c1ad +0x88 读方/速度因子站逐容器）。
- **班中盘面动态（本窗提交前现读）**：死窗 job 件已被同域活体更名为 `ev59e-a-edge-resolve.json`（mtime 17:48:58 保原值、内部 name 字段仍="ev59-a-edge-resolve"、39 调用同表 24 resolve 含 0x6f7a798c/0x6f3a68c6＝**字节同源改名件**）＝CAM-EDGE-EV2 原窗已恢复续作（另投 ev59e-b-edge-bodies2 13 调用 batch_decompile 18:10:20＋REA 驱动已热 pid=41180）；**本窗零触碰其现名件＝job 件不入本窗提交（以 ev59e-a 现名归其窗），raw 保持 spool 原名入库**；同域产品侧窗 CAM-EDGE-W 在途（camstate.rs/game_input.rs M）＝按「先落库保号」本窗落库，其窗落库前重读台账自会核到本窗 R336 并按纪律让号/引证。
- REA 桥：开工读数＝驱动未运行、桥冷、队列计数 1（探针文件＝记忆判读非在途 job）＝**零新投 REA job**（死窗 raw 覆盖 resolve/体档面；空洞走零桥 capstone＝桥冷不阻塞纪律）；提交前复读＝桥热（同域窗预热，本窗未触碰其会话）。
- 共享档行尾核验：五触及档 HEAD blob 均纯 LF（CR=0）；工作区 tr-battle/台账/e0262 形态随班中落库动态变化，落位前以现读为准。
- 哨兵：`python -I scripts/window_stage.py sentinel --fix`（提交前执行）。

## 证据 ID 与资源/REA 依赖

- 在库引用（查库先行零重证）：E-0213（本档 R335 增补＝沿留清单源）、E-0250 增补十二③（勘误裁定）、E-0262/E-0335（B/C/D 面契约）、E-0340 增补二十六（C/D 面）、**E-0127（偏好分发表＝业务名语料 join 钥匙：case 0x27=mousescroll/0x28=mousescrolldisable/0x29=keyscroll＋FUN_6f38e650 对局重应用三滚动项＋v/100 除数 0x6f9517b8 勘误口径）**、E-0165（CGameUI ctor 6120B/150 块＋Ordinal_401(0x668,"CGameUI.cpp",0x120)）、E-0151/E-0130/E-0155（ctor 皮肤键读点＋光标语料双层口径）、e0333（0x10065 消费体 FUN_6f3a0250）、e0130 未决⑥（CursorMode/CCursorFrame 枚举域）。
- 新收编：`evidence/jobs/ev59-a-edge-resolve.json`＋`evidence/raw/out-20261214094859-ev59-a-edge-resolve-5hpo.json`（39 调用＝37 正结论＋2 isError）。
- 新探针：`evidence/parsers/probe_cam_edge_ev2b_static.py` v2（S0 PE/S1 十二站指令复读/S2 死窗 23 地址直读/S3 FUN_6f7a77a0 双段/S4 写站常量/S5+S5b ctor 面/S6 FF25 跳板表/S7+S7b 全形重扫+常量/S8 FUN_6f366950/S9 census）→`evidence/summaries/cam-edge-ev2b-20261214.txt` **50/50 双跑同哈希 sha256 `243f0f5cbf85b3ec2d89018948b5546ad3503b3edc1a3c1585360ee7ade4e532`**（首跑 6 红全探针自身钉值＝「自检红先核自己钉值」先例延续）。

## 实现范围（登记面，零行为代码）

- e0213.md 增补（R336）：①速度因子归属定谳 mgr=CGameUI 本体②setter 链字节级+e0127 join（业务名对照闭合）③真指令级重扫勘正（+0x4fc 读站谱翻正/+0x500 0x6f7a798e 异类勘正）④CGameUI 域读者族（FUN_6f343dd0 消息分派体定谳+零直调双通道）⑤0x6f772 簇 FF25 销案⑥ctor +0x24c/250/254 创建面⑦使能链上游首现+FUN_6f366950 屏界面⑧沿留移交。
- e0340.md 增补二十七（R336）：C⑪ 后两 caller 容器（FUN_6f3a62a0/6f3a6af0=CSignalMode 事件臂）C⑫ +0x88 读方负结论闭合（三 EBP 局部巧合）C⑬ FUN_6f374ae0=7B getter（callers 5 双通道一致）C⑭ FUN_6f379560 census 7 站 C⑮ FUN_6f37c520 唯一 caller。
- e0262.md 增补（R336）：kind 语料面域勘正（功能光标枚举域≠war3skins 皮肤域，两轴分立）。
- tr-battle.md R336 前沿行插入＋battle 台账 R336 节（BLOBFILE 自 HEAD 81a2ef04）。
- 零 crates/ 触碰；零 EVIDENCE.md/TRACKS.md 触碰（索引 token 归收班窗）。

## 未决项（沿留移交，R339 起）

1. FUN_6f343dd0 全 case 表逐臂消费（raw 体档在库：伪码 11KB/asm 17KB，工作件留 .local/cam-edge-ev2b/bodies/）＝滚动态消息臂即边缘滚动消费链语义面。
2. FUN_6f1c1f00 上游 caller census（使能链第二层；R335 ⑤ [0x6fbe4fd0]=1 运行期写方他机维持）。
3. CGameUI ctor line 0x1dd 0x194B 第三对象存站与类身份。
4. FUN_6f363020 kind 0..0x15 业务名语料（语料域已勘正=CursorMode/CCursorFrame 枚举域，e0130 未决⑥ P2 面）。
5. FUN_6f3a62a0/FUN_6f3a6af0 两容器体级（ev59-a 仅 resolve 无体档）。
6. FUN_6f3437d0/FUN_6f344dc0 零直调仅 E8 单通道（Ghidra callers 待桥双通道补证）。

## 验证结果

纯取证零 crates/＝cargo 门不适用；全量未跑〔多窗口令 2026-12-05〕。
探针验证＝`python -I evidence/parsers/probe_cam_edge_ev2b_static.py --write` 双跑＝50/50 PASS/0 FAIL，双跑同哈希＝盘面文件哈希＝`243f0f5c…e532`（首版差异源=DIGEST 计算位次（标记行前后）已修正为全文覆盖）。

## 账目

- docs/evidence/e0213.md（增补，BLOBFILE 自 81a2ef04）
- docs/evidence/e0340.md（增补二十七，BLOBFILE 自 81a2ef04）
- docs/evidence/e0262.md（增补，BLOBFILE 自 81a2ef04）
- docs/tracks/tr-battle.md（前沿行 R336 插入，BLOBFILE 自 81a2ef04）
- .zcode/plans/battle-parity-ledger.md（R336 节，BLOBFILE 自 81a2ef04）
- evidence/raw/out-20261214094859-ev59-a-edge-resolve-5hpo.json（spool 收编；job 定义件＝同域活体窗已更名 ev59e-a-edge-resolve.json 现名在盘零触碰归其窗，字节同源已核）
- evidence/parsers/probe_cam_edge_ev2b_static.py＋evidence/summaries/cam-edge-ev2b-20261214.txt（新件）
- .zcode/plans/cam-edge-ev2b-20261214.md（本记录，LF）
- 工作件（raw 解析 digest/bodies 转录/构造脚本）留 .local/cam-edge-ev2b/ 不入仓
- 他窗在途件零触碰零卷入：camstate.rs/game_input.rs（CAM-EDGE-W 产品侧窗在途 M）、ev59e-a/ev59e-b job 两件（CAM-EDGE-EV2 恢复窗现名在途件）、logo.png（非项目产物）、render-ev99c/wsim-w31 死窗任务记录（wsim-w31 已随 R338 落库）
