# ANIMA-MATRIX-EV 任务记录（render 台账 w44 第 112 轮·2026-12-16）

## 目标

任务书面＝消费 render 线沿留 `docs/evidence/e0302.md` 第 57 轮未决 1–3（看板臂／「不继承」臂与非骨类型矩阵来源取证，tr-render 第 58 轮写码沿留指名）。开工对账核转＝**该任务面已被第 59 轮增补（menu-residual-ev-20261127）整体消费**（e0302.md「未决（第 59 轮现行；替换第 57 轮未决 1–4）」；看板臂＝事实⑭、「不继承」臂＝事实⑲、类型分派与非骨类型面＝事实⑳）＝按「范围已被并行窗消费」先例转对账核转；按任务书预置分流顺延取 **e0302 未决 13 非采样残面**（第 62 轮现行）＝带渲染路 `FUN_6f77c280`／`FUN_6f77cdd0` 链的记录带身份与回调语义裁定。排除条款内不取：未决 13 (a)「cdd0 与 c560 采样同规则对拍」（相机键轨 TRS 采样对拍面）、未决 12（运行期真档采样值＋原版同相位像素对拍）、未决 14（精灵路宿主矩阵生产体执行）、第 61 轮未决 9（归对局线）、R111 沿留①（FUN_6f570190 留下一棒）、R110 沿留①（FUN_6f6c5a20 归对局线计时域）。

## 证据 ID 与资源/REA 依赖

- 消费（命中即引零重证）：**E-0279** 增补⑥／EV3 摘要 `evidence/summaries/e0279c-audio-ev3.txt` 执行台③（cdd0 事件分派链执行级全闭：安装 `FUN_6f12f960`→`FUN_6f7782c0` bit7 门、调用 ECX=记录+0x58 交码／EDX=&位置／压参 [ctx+0xd0]、门序、分派器族 `6f765130`／`0x6f76c6f0` 'SND' 掩码路由）＋`e0279b-sndx-deathchain.txt`；**E-0282**（cdd0＝世界对象动画施加体）；**E-0303** 第 59 轮增补节（`FUN_6f77bfe0` ctx 布局）；**E-0313** 沿留（「环境子系统推进体 `FUN_6f7668e0`/`6f766ad0` 归型」）；**E-0300**（`FUN_6f770670` 八步体 call 序）；**E-0302** 第 59／62 轮（事实⑭⑲⑳㉗–㉚、未决列表、落码契约 9–12）。
- 新取证（零桥）：本窗事实㉜–㉟（见 e0302.md 增补节）。
- REA：零 job（桥冷＝驱动未运行，走零桥 capstone 通道；`rea-job.mjs --status` 开工自核在案）。
- 基准：War3.exe sha256 `487622df…5e0f2`／Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（sha256sum 实跑双符；探针逐跑断言同值）。

## 对账与号位

- fetch 后 HEAD `5f1a331f`＝调度基点同点（本窗全程零前移）。
- 前棒 RENDER-MATRIX-EV（sess_ff434e05，任务书判死）：ListSessions＝unknown、ReadSession summary 无产出、git log 本面零落库＝零复活撞车；其零留盘未跟踪件（本面零残件）。
- 台账末节 HEAD blob 现读＝第 111 轮（RENDER-STUB3-EV）＝顺延取 **第 112 轮**（工作树台账呈 M 形＝BLOBFILE 陈旧基先例，动档以 HEAD blob 真身重建·显式 --base）。
- 行尾口径实测：e0302.md／台账 `i/lf w/crlf`（blob 纯 LF）；tr-render.md `i/lf w/lf`（14 行 CR=0）。

## 取证定谳（详见 docs/evidence/e0302.md 增补节·事实㉜–㉟）

1. **FUN_6f77c280＝事件带迭代器**（81B/32 条）：bfe0 三栈参 ctx 构造（ctx+0=动画对象/+4=数据段/+0x44=实例）→迭代 `[数据段+0x80]` 基址×`[数据段+0x84]` 计数、0xdc 步、逐记录 call cdd0→尾调 cf40＝`or [ecx+0x54],4; ret`（5B 尾置位体）。
2. **FUN_6f77cdd0＝事件施加体**（356B/104 条）：门序五道（回调非空／内容体 bit3 清／[0x6fb6a7a4] 门控节点旗 bit31／目标节点非空／6f789eb0+6f789c60 过）→骨矩阵 `[内容体+0xb4]+[记录+0xac]×0x40`→世界变换（6f1aaaf0·[0x6fbee648] 栈顶）→+骨平移 [+0x34/38/3c]→分派 `call [内容体+0xcc]`（ECX=记录+0x58 内联事件名、EDX=&3 浮点位置、压参 [内容体+0xd0]）站 0x6f77cf2b。体调用目标集恰 {6f789eb0, 6f789c60, 6f1aaaf0}＋1 间接＝零轨采样调用＝与 E-0279 EV3 执行级读数逐门逐站对合（补钉＝门3 节点旗支／骨矩阵 0x40 步／平移加站／cf40）。
3. **相机带与事件带分立**：c2f0 相机环＝相机表 `[[[ctx+0x48]+8]+i×4]`×`[[ctx+0x48]+4]`＋相机带 `[数据段+0x78]`+i×0xdc（指针解引）＋状态槽 `[动画对象+0xac]+i×0x38`→c560；事件带基址/计数在 `[数据段+0x80/0x84]`（c280→cdd0）。
4. **FUN_6f7668e0＝带渲染入口薄包装**（0 路同形第三入口）：`(ECX=&eye, EDX=&target, 栈=尺度)`→6f766840 CSpawn 懒建→6f7637e0 残留三实参；唯一调用站 0x6f7706ce∈FUN_6f770670（宿主自身 (ECX,EDX,dt) 直通）←E8 恰 2 站同容器 FUN_6f368480（eye←FUN_6f343150 站 0x6f368785、target←FUN_6f3431c0 站 0x6f368797）。

## 裁定（登记不翻原文，归 e0302 归属窗）

- 第 62 轮事实㉚「cdd0＝逐相机体·CAMS 在用带渲染路」**不成立**＝勘误候选（带渲染路派发模型事件；相机带归事实㉒ 精灵路链；与 E-0279 执行级互证）。
- 第 62 轮勘正候选④「事实㉒ 漏 cdd0 间接回调写站」**撤回候选**（[内容体+0xcc]＝事件分派回调非 CCamera 轨写站；事实㉒ 轨写站全集维持三站）。
- 「CCamera=[动画对象+0xd0]」**勘误候选**（+0xd0＝回调安装期参数，E-0279 EV3）。
- 未决 13 (a) **溶解**（cdd0 零轨采样、无对拍对象）；(b)(c)(d) **闭**；E-0313 沿留「668e0 环境子系统推进体」归型句半边勘误候选（归 e0313 域）。

## 未决项（移交）

- e0302 未决 12（运行期真档采样值／像素对拍＝运行期他机）、14（精灵路宿主矩阵生产体执行）、第 61 轮 9–11（9 归对局线）现态维持。
- R111 沿留①（FUN_6f570190 全形与业务名）待下一棒；本窗新增按需面＝FUN_6f76ef80／FUN_6f343150／FUN_6f3431c0 三体语义（FUN_6f368480 容器内）；FUN_6f766ad0 归型归 e0313 域。
- R110 沿留与 R109 沿留其余项原样接转。

## 实现范围

纯取证零码。账目＝`docs/evidence/e0302.md`（增补·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋`.zcode/plans/worldrender-parity-ledger.md`（R112 节·BLOBFILE 同口径）＋`docs/tracks/tr-render.md`（前沿行第 112 轮置顶·第 111 轮降前序）＋`evidence/parsers/probe_anima_matrix_ev.py`＋`evidence/summaries/anima-matrix-ev.txt`（两新件）＋本记录（新件 LF）。工作件（scout.py／五体反汇编全文／blob 基点）留 `.local/anima-matrix-ev/` 不入仓。`crates/` 零触碰；EVIDENCE.md／TRACKS.md 索引 token 归收班窗零触碰；他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。

## 验证结果

- 探针 `evidence/parsers/probe_anima_matrix_ev.py`：`--write` **126/126 PASS**、`--check` **127/127 PASS**，双跑同哈希 sha256 `1faf4e3bb3a4df242474a1167122db283b062b67107a14d9caf427066a8582c3`（摘要 `evidence/summaries/anima-matrix-ev.txt` 同值）。
- 自检红 2 笔（首跑）全自身钉值缺陷：c280 this 钉按指令索引未按地址；bfe0 零清带 disp8 切片 h[4:6] 误取 h[4:8]——逐笔对照真字节修正后绿＝「自检红先核自己钉值」先例续证。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）；evidence_index_format 未跑（EVIDENCE.md／TRACKS.md 索引 token 零触碰）。
