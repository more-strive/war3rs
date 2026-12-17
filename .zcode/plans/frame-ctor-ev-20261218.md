# FRAME-CTOR-EV 任务记录（2026-12-18·battle 台账 R484·纯取证零码·续棒刀）

## 目标

R482 沿留①②闭合：①FUN_6f0acdf0 own-body 全形宿主身份定谳（ctor E8 恰 3 第三站 0x6f0acfe9 宿主）＋②FUN_6f0ae290 编辑框族构造体 extent 新钉＋前段静态面。零桥 capstone＋PE 直读；零 REA job（桥冷）零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台；不写行为代码。

## 开工对账（关键实录）

- 取号：调度令快照末节 R482 → 初取 R483 → 提交前重 fetch 班中 RENDER-SKIRT13-EV（53f118c2·R169）与 DOTA-CINEGATE-EV11（R483）叠加落库 → **让号改取 R484 零撞号**。
- 三共享档交集核：班中两落库对 e0333.md diff 空零触碰实证＝本窗盘面增量（R482 节已入库＋R484 节新追加）始终合法；台账/tr-battle blob 自 53f118c2 新 HEAD 重构造（显式 --base）。
- 查库先行：两目标 own-body 全库零在档（仅 R482 定谳③ caller 面提及）；callee 15 名既档盘点（e0055/e0015/e0178/e0052/e0166/e0315/e0074/e0325/e0122/e0169 join）；vt 值七名（0x6f95bb40/0x6f95bc54/0x6f95bc90/0x6f95bdd4/0x6f95bdf8/0x6f95a2f8/0x6f956d90）全库零在档＝vt 域新钉空洞成立。
- 五体 extent 侦察（自判拆段依据）：①FUN_6f0acdf0 134 条/550B 中件＝全形一批；②FUN_6f0ae290 367 条/1480B 大件＝前段拆批；③FUN_6f0a71b0 78 条/397B；④FUN_6f09d2b0 81 条/235B；⑤FUN_6f0bd240 25 条/50B——③④⑤留沿留（侦察读数已入档便于下窗直用）。

## 证据 ID 与资源依赖

- 主档：docs/evidence/e0333.md 增补 FRAME-CTOR-EV 节（R484）；既档 join＝R482 定谳①③（ctor 尾双 or 站/E8 恰 3 站表/习语 16 站站表）＋e0055（FUN_6f0bddc0 基链）＋e0015（FUN_6f0bd8a0/FUN_6f0bd960/FUN_6f0aa130＋FUN_6f08eb90/6f08e830/6f090630 FrameDef 处理器族索引）＋e0178（FUN_6f0a66a0/FUN_6f0a6e70/FUN_6f0a6e40）＋e0052（FUN_6f0a9560 TEXT ctor）＋e0166（FUN_6f0a93e0）＋e0315（FUN_6f0aa2b0＋FUN_6f288780）＋e0074（FUN_6f0bf320）＋e0325（FUN_6f0abbc0＋FUN_6f0b4350）＋e0122（FUN_6f0ab3b0）＋e0169（FUN_6f0ab340/FUN_6f0ab630）＋e0334（FUN_6f288fa0）。
- 基准哈希：Game.dll sha256 e04d1716…0c3a 探针 S0 门实跑一致。
- 零桥工具：capstone 5 单遍线性解码＋序言锚回溯宿主归属（cc 边界法失效站用 55 8b ec 锚回溯＋线性解码可达验证双通道）。

## 定谳摘要（详见 e0333 增补节）

1. **①FUN_6f0acdf0 宿主身份闭合**：[0x6f0acdf0,0x6f0ad016) 550B/134 条 ret 0xc＝三嵌套 UI 容器构造器＝主 vt 0x6f95bb40＋嵌入子对象 vt 0x6f95bc54@[+0xb4]＋域组清零＋Storm 分配一 (0x210,0x6f95bc90,0x20,0)→子指针[+0x1f8]→FUN_6f0bd8a0 双站→…→Storm 分配二 (0x180,0x6f95bc90,0x2d,0)→CScrollFrame ctor 站 call 0x6f0a3c20@0x6f0acfe9→子帧存[+0x1f4]（站既钉复验＝宿主闭合）。
2. **②extent 新钉＋前段**：FUN_6f0ae290 [0x6f0ae290,0x6f0ae858) 1480B/367 条 ret 0x10（新钉）；前段窗 [..,0x6f0ae533)＝嵌入 vt 0x6f95bdd4 直写形＋0x1e4..0x24c 域组 28 dword 全形（0x1f0=0xffffff00 颜色初值/0x204=1/0x20c=1/0x240=0.5f）＋两 Storm 分配＋CScrollFrame@[+0x250]/TEXT@[+0x254/0x258]/新子对象@[+0x264]（新域补钉）＋习语三站 0x6f0ae415/0x6f0ae44d/0x6f0ae4d2 复验＋与①共同基类 FUN_6f0bddc0 双宿主 join。
3. **caller 六站宿主 join**：FUN_6f0acdf0 E8 恰 1 {0x6f08ebe6∈FUN_6f08eb90}；FUN_6f0ae290 E8 恰 5 {FUN_6f08e830/FUN_6f090630/FUN_6f0b4350/FUN_6f288780/FUN_6f288fa0}；E9 全零；三宿主 FrameDef 处理器族（e0015 索引既档）＝CScrollFrame 消费面全落 UI 装载域。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_frame_ctor_ev.py`：**首跑 119 PASS / 0 FAIL 零红**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `bd409dff39e4d0f9130edae44f45d090a9d5fbe877183f3b878cb3277474baf7`（摘要 3510B 纯 LF）。
- 构造核验：e0333.md 相对 HEAD 纯尾追加 +7471B（CR=0·startswith_head True）；台账 blob 6126 行含 R484；tr-battle ROW6=R484/ROW7=R483。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 未决项与沿留（R485 起）

①FUN_6f0ae290 后段全形（0x6f0ae533..0x6f0ae858）②FUN_6f0a71b0 第二滚动族 ctor own-body（78 条/397B 中件）③FUN_6f09d2b0 bit6 使能臂 own-body（81 条/235B·E8 恰 24 caller）域语义④0x6f0bd240 连接体 own-body（25 条/50B）与宿主链⑤六宿主 own-body 内业——均＝按需⑥R482 沿留③④⑤原样。

## 账目

docs/evidence/e0333.md（增补 FRAME-CTOR-EV 节·盘面 w/lf 直追加）＋battle 台账 R484 节（BLOBFILE·显式 --base 53f118c2）＋docs/tracks/tr-battle.md 前沿行 R484 置顶（BLOBFILE·动态锚 1:1 前插）＋探针/摘要两新件＋本任务记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝crates/ 零触碰＝e0328/render/storm 面零触碰＝他窗在途件（含未跟踪件 main）零触碰零代修零卷入＝工作件留 .local/minimap-flip-ev2/（recon/dump/host/build_blobs3）不入仓。
