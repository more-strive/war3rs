# FRAME-SCROLL-EV 任务记录（2026-12-18·battle 台账 R486·纯取证零码·续棒刀二）

## 目标

R484 沿留②③闭合：②FUN_6f0a71b0 第二滚动族 ctor own-body 全形＋③FUN_6f09d2b0 目标指针交接体 own-body 全形（bit6 使能臂域语义定谳）。零桥 capstone＋PE 直读；零 REA job（桥冷）零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台；不写行为代码。

## 开工对账（关键实录）

- 取号：调度令快照末节 R484 → fetch 后 origin/main=48104559 → 台账末节 R484 → 初取 R485 → 提交前重 fetch 班中 RENDER-SKIRT15-EV（ca32ff27·R171）＋DOTA-CINEGATE-EV12（R485）叠加落库 → **让号改取 R486 零撞号**。
- 查库先行：两目标 own-body 全库零在档；callee 既档盘点（FUN_6f0a0b80/e0017·FUN_6f09c840/6f098390/6f098780/e0017·FUN_6f09ca50/e0029·FUN_6f0984e0/e0313·0x6fbb9e18/e0059·0x6f95b010/e0052·FUN_6f08ed40/e0015 journal·FUN_6f0a7ef0/e0096·FUN_6f09c880/e0094·FUN_6f2e8e60/e0118·FUN_6f2eac70/6f2eae90/6f2eb500/e0160）；新钉名三（0x6f95b034 分配标签·FUN_6f0b3df0/FUN_6f0b4280 宿主）＝空洞成立。

## 证据 ID 与资源依赖

- 主档：docs/evidence/e0333.md 增补 FRAME-SCROLL-EV 节（R486）；既档 join＝R482（站表 16 站/slot48 getter/vt 0x6f95af28/bit3 语义/走查体旗门形）＋R484（沿留读数勘正）＋上列既档 E-ID。
- 基准哈希：Game.dll sha256 e04d1716…0c3a 探针 S0 门实跑一致。
- 零桥工具：capstone 5 单遍线性解码＋三通道宿主归属（55 8b ec 锚 0x12000 窗／6a ff 68 锚 0x6000 窗／cc 回溯 0x6000 窗）。

## 定谳摘要（详见 e0333 增补节）

1. **勘正一笔**：R484 沿留②读数「FUN_6f0a71b0 78 条/397B」＝397B 手抄错＝机器读数 **359B**（78 条不变）。
2. **②FUN_6f0a71b0 全形（R484 沿留②闭合）**：[0x6f0a71b0,0x6f0a7317) 359B/78 条 ret 0xc＝第二滚动族 ctor＝基链 FUN_6f0a0b80（与 CScrollFrame 同基派生 join）＋主 vt 0x6f95af28 复验＋嵌入 vt 0x6f95b010 直写形＋两 8B Storm 分配 (8,0x6f95b034,0x122/0x123,0) 存滚动偏移槽 [+0x168/0x16c]（slot48 getter 同域 join）＋0.005f@[+0x170]＋五组自指指针/非指针对容器头（stride 0xc·容量 {0x18,0x20,0x28,0x10,0x10}）＋尾习语站 0x6f0a730d 站表复验。
3. **③FUN_6f09d2b0 全形（R484 沿留③闭合·bit6 域语义）**：[0x6f09d2b0,0x6f09d39b) 235B/81 条三出口 ret 0xc＝目标指针交接体（引用计数 set）＝[esi+0x20] 目标槽旧减新加/零释放 vt slot0＋新目标 [+0xac]→FUN_6f09ca50＋[+0xb0]&3 门→本帧位 1 条件翻转＋**新目标 bit3 门→bit6 置位臂 [esi+0x10]|0x40（站 0x6f09d35c 复验）/清形 0xffffffbf 支**＝bit6 为「目标滚动变换帧」适配位（读侧走查翻转门对合·R482「使能臂」表述精化）。
4. **caller 谱**：②E8 恰 2；③E8 恰 24（R482 复验·E9 全零）；九站宿主定谳（FUN_6f08ed40/6f0a7ef0/6f09c880/6f2e8e60/6f2eac70/6f2eae90/6f2eb500 既档 join＋6f0b3df0/6f0b4280 cc 法新钉）；17 站宿主三通道未决（负结论带界）。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_frame_scroll_ev.py`：首跑 99/4（自身面）→二跑 104/1（站址写混残留）→**三跑起 104 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `a5812e9b3d7b99c07f2f9bfee37077add0694c174fa94d5228a9244897fcbc12`（摘要 3890B 纯 LF）。自检红两轮全自身面（extent 手抄勘正 397→359／体界窗 0x18D 越界跨 cc〔capstone 解 int3 继续走＝体界窗须用真界 0x167〕／站址 0x6f0a7298 期望串写混／摘要文本 397B 残留勘正一轮）。机器读数为准钉值修正。
- 构造核验：e0333.md 相对 HEAD 纯尾追加 +7512B（CR=0·startswith True）；台账 blob 含 R486；tr-battle ROW6=R486/ROW7=R484。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 未决项与沿留（R487 起）

①FUN_6f0ae290 后段全形（0x6f0ae533..0x6f0ae858·R484 沿留①承继）②0x6f0bd240 连接体 own-body（25 条/50B·R482 沿留⑤承继）与宿主链③FUN_6f09d2b0 17 站宿主三通道未决面（巨函数域窗/桥热窗）④六宿主 own-body 内业⑤R484 沿留①/R482 沿留③④原样——均＝按需。

## 账目

docs/evidence/e0333.md（增补 FRAME-SCROLL-EV 节·盘面 w/lf 直追加）＋battle 台账 R486 节（BLOBFILE·显式 --base 48104559）＋docs/tracks/tr-battle.md 前沿行 R486 置顶（BLOBFILE·动态锚 1:1 前插）＋探针/摘要两新件＋本任务记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝crates/ 零触碰＝e0328/render/storm 面零触碰＝他窗在途件（含未跟踪件 main）零触碰零代修零卷入＝工作件留 .local/minimap-flip-ev2/（dump_r485/host 普查件）不入仓。
