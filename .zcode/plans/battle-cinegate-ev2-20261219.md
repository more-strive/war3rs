# 任务记录：BATTLE-CINEGATE-EV 续棒（battle 台账 R560·纯取证零码）

## 目标

R558 节沿留移交四件（调度续棒令）：①timer 域 tick 分派机 ②+0x374 异形通道类名 ③帧族/+0x90/vt 对偶业务名 ④buff 孪生对宿主域。

## 证据 ID 与资源/REA 依赖

- 源档：docs/evidence/e0328.md 增补三十七（R558 本窗前身·沿留母本）＋E-0170（timer 分派机既档·事实①引用即闭）＋E-0209（CAllianceSlot 类面 join）＋E-0129（UI 音状态机域 join）＋R471 两臂既档。
- 本窗新证据：E-0328 增补三十八节；探针 evidence/parsers/probe_e0328_cinegate_ev32.py＋摘要 evidence/summaries/e0328-cinegate-ev32.txt。
- 零 REA job（零桥 capstone＋PE 直读）；Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S0）。

## 开工对账与取号

- fetch 后零前移＝battle 台账末节现读 R558＝取 R560＝「第560轮」pickaxe 全库零命中。
- 班中基点前移六笔＝129d0228（ATKW R559）/9a39100b（CWIRE menu R499）/b021d025（BATCHQ render R225）/faaccf5f0（BIGFAM render R226）/439b0403（Q2WIRE render R227）/04e927ea2＋a50efbe6a（EVIDENCE 修正笔与 render R227 关联）＋4f23437e（**BATTLE-CINEWIRE-W battle R561·可写刀⑥落码·本窗沿留面消费窗**）＝台账末节构造后现读 R561＝R560 空闲保号＝落库序在 R561 后＝EVIDENCE.md 行级不相交（CINEWIRE 动 E-0328 行尾列·本笔勘正并迁）＝blob 全部自班中现 HEAD（4f23437e）真身重建·显式 --base。

## 定谳面

1. **面① timer 分派机对接**：E-0170 事实①引用即闭（主泵 FUN_6f0603b0 326B/113 形 A＋建柄＋泵宿主 FUN_6f05f710 564B/168 join）＋本窗复钉＝到期 thunk FUN_6f7c0560 67B/21 **无序言直落形**（E-0170『72B』含尾垫勘正候选）＋param 门拆/重布防＋obj 槽3 站 0x6f7c0599＋**双 tick slot3 对接**（CFadeTimer@0x6f9899d4/CSimpleFadeTimer@0x6f9899b8）＋**tick 门语义闭合＝thunk 传 &CKeyEvent{+8=tag}→tag==0（ShowInterface 补间族注册值）→proceed**＝R558 沿留② arg1 身份闭合。
2. **面② CSimpleFadeTimer 定谳**：ctor 0x6f318330 217B/47（主 vt 0x6f98993c＋内嵌 +0x124 vt 0x6f9899ac·两 TD·初值 0.02f/2/2·CGameUI.cpp@0x818/0x18cB 断言锚）＝R471 两臂布局对合＋tick 0x6f331fc0 84B/28（slot3·[esi−0x124] 外壳回指）＋求值体 0x6f3224e0 270B/75＝CFadeTimer/CSimpleFadeTimer 两类分立。
3. **面③ 帧族业务名**：CGameUI ctor＝FUN_6f349fa0 6120B/1461 extent 新钉＋七帧存槽站＝+0x428='SimpleConsole'（名串锚）／+0x3e4·0x3f0·0x3ec=CSimpleMessageFrame（ctor 0x6f0c1ac0·CGameUI.cpp@0x194 断言锚三连）／+0x41c·0x424=CFrame（TD .?AVCFrame@@）／+0x374=CSimpleFadeTimer＝勘正候选＝批 u③『FUN_6f34bd40 复位体』称谓→vt[1] 析构族槽函数。
4. **面④ CBuffIndicator 定谳**：arm FUN_6f39fa80 283B/85＝vt 0x6f98f1b8 slot3＝+0x124 内嵌基（COL offset=0x124 机证）＝三 tag 事件臂（tag1→fade-in/tag2→fade-out/tag0→时长臂+0x878 busy 门）＝buff 图标 alpha 渐隐消费域＝**R558 侦察稿 CAllianceSlot 归属勘误**（host_of 伪延伸穿垫·E-0209 join 不变）。

## 未决项

①泵宿主 FUN_6f05f710 内部（E-0170 未决②·timer 域）②+0x90/vt 对偶语义名（帧消费域窗）③FUN_6f38c9f0/6f38f250/6f3af120 业务名（联盟域窗）④CBuffIndicator +0x854/+0x878/+0x99c 三域业务名（buff 域窗）⑤三帧族消费接线（HUD 域窗按需）。

## 验证结果

- 探针 **127 PASS / 0 FAIL**＝--write 双跑＋--check 复跑同哈希 **sha256 5d75a8696697e23d10ed3500df1fca7d7766b19cd0b5e48d3d3fcb43e993695a**（摘要 3536B 纯 LF·探针 sha256 8c55eb4550ac84942f118b7c875ecbda8ff97308fec3dd33de23516dee14e467）。
- 自检红九笔全自身面（**模板 r-字符串转义形全坏**〔`\\x55` 双写进文件＝break 条件失效〕／**`\\0` 单写被 python 解析成真 NUL 进源码**／断言锚窗 20→17B／锚窗起点两组偏移／f-string 变量名／CFrame 名串查找按指令文本）＝机器读数为准钉值零改动＝SEQ 块 builder 机械生成。
- 纯取证零 crates＝cargo 门不适用＝**全量未跑（多窗口令）**。

## 账目与收尾

- e0328.md 增补三十八＋台账 R560 节＋tr-battle 前沿 R560 置顶＋**EVIDENCE.md E-0328 行勘正笔**（R558 提交构建 bug 的表尾列 token 污染迁回增补列＋CINEWIRE R561 同款 token 代迁＋裁两早段瘦身〔e0221.md/e0328 既有承载·零丢失〕＋加 R560 token·增补列 150≤160·CR 守恒 397）＋探针/摘要两新件＋任务记录。
- 沿留移交（R562 起）＝①泵宿主内部②+0x90/vt 对偶语义名③FUN_6f38c9f0 系业务名④CBuffIndicator 三域业务名⑤三帧族消费接线＝**R558 沿留①②③④就此闭合**＝落库即收班不自任接续〔落库即补位制〕。
