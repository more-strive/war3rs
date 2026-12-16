# 任务记录：RENDER-MTX3-EV（render·worldrender 台账 R121·对账核转＋e0302 勘误候选落定窗）

日期：2026-12-16。分支 main。纯取证/文档窗：零 REA job、零桥未触、零 crates、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。全量未跑（多窗口令；纯文档窗 cargo 门不适用）。

## 目标

任务书面：消费 worldrender 台账 R116 沿留⑦⑧⑨⑩（e0302 域件·限 e0302 域）；前身 RENDER-MTX2-EV（sess_0e236bd0）任务书注记＝「判死·取证完成但零落库即卸出」，本窗接棒并核其现态防复活撞车。

## 对账结论（开工第一步）

- fetch 后 HEAD `84722c83`；origin/main=`8ddfbf57`（差两笔＝用户手开窗 E-0323/E-0328 开局面在途未推，零触碰）。
- 台账末节现读＝**第 120 轮**（COCCUP-W·48c00bff），非调度快照的第 117 轮。
- **任务面四件已被前身 RENDER-MTX2-EV 全额消费闭账**：R119＝`bc224741`（git merge-base --is-ancestor 祖先实证），e0302.md 增补·事实㊵–㊹ 与 ⑨⑩⑦⑧ 一一对合（事实㊵=⑨拷贝体全形／事实㊶㊷=⑩带拓扑与记录布局／事实㊸=⑦17 站回调值／事实㊹=⑧uber 写方）。
- 前身现态：ListSessions＝idle、ReadSession summary＝idle 已收班；其 R119 记忆档自记「bc2247411d6f 已推」。任务书「判死零落库」快照过时＝死窗复活中途落库形态（台账/commit/项目记忆三证对合）；其留盘件 `.local/render-mtx2-ev/`＝设计内留盘不入仓，零消化需求。
- 班中 render 轨道他窗＝零（render 线 ListSessions 全 idle）；避雷清单四窗（AUDIO-OECAL2-EV/BATTLE-ORDREAL-EV/MENU-SCROLLROW-W/MENUSLOT218-EV）全异台账异文件面。
- 盘面现读 M 三件＝MENU-SCROLLROW-W 在途（`crates/war3/src/glue/listscroll.rs`、`crates/war3/tests/menu_de_consume_e0277.rs`、`.zcode/plans/menu-scrollrow-w-20261216.md` ??）＝零触碰零卷入。
- **班中推进**：他窗两笔先落 22283b09（AUDIO-OECAL2-EV 对账核转收班·连带把选集两笔推齐 origin）与 3930401b（MENU-SCROLLROW-W 菜单台账 R432·消化其盘面 M 两件）＝三共享档 `git diff 84722c83..3930401b` 零触碰＝三 blob 自落位前一刻 HEAD `3930401b` 重建；另盘面 BATTLE-ORDREAL-EV 探针/摘要两 ?? 件现盘＝他窗在途零触碰。

按「范围已被并行窗消费」先例转对账核转；同域沿留未覆盖余项＝e0302 在档三件勘误候选（均标「归 e0302 归属窗裁定」）＝本窗自任接续以归属窗身份落定（取号 R121）。

## 证据 ID 与依赖

- E-0302（docs/evidence/e0302.md）：第 112 轮增补（事实㉜–㉟＋裁定与勘误候选节）、第 116 轮对账核转＋增量一/五、第 119 轮增补（事实㊵–㊹＋勘误候选＋未决 119 增量）。零新 E-ID。
- 在档探针（裁定证据基座，复跑复核）：`evidence/parsers/probe_anima_matrix_ev.py`、`evidence/parsers/probe_render_mtx2_ev.py`；摘要 `evidence/summaries/anima-matrix-ev.txt`、`evidence/summaries/render-mtx2-ev.txt`。
- 跨库引用：E-0279 增补⑥/EV3（安装即时形 bit7 门写 [内容体+0xcc]/[+0xd0]）、e0297 L451（执行台 +0x108=1 读数）。
- 零新 REA job（桥态未触）。

## 实现范围（落定面·原文不改）

e0302.md 尾追加「勘误候选落定注记（2026-12-16 RENDER-MTX3-EV·render 台账第 121 轮对账核转窗；原文不改）」节，三件落定：

1. **落定一**（第 112 轮裁定节三件全落定·归属窗盖章）：①第 62 轮事实㉚「cdd0＝逐相机体·CAMS 在用带渲染路」不成立裁定维持（带渲染路派发模型事件·相机带归精灵路 c1d0→c2f0→c560）；②勘正候选④「事实㉒ 漏 cdd0 间接回调写站」撤回维持；③第 62 轮「CCamera=[动画对象+0xd0]」读法候选成立（[内容体+0xd0]＝事件回调安装期压参·分派站 push 站 0x6f77cf1f·非 CCamera）。
2. **落定二**（第 119 轮事实㊶候选成立＝第 116 轮增量一宿主张冠李戴勘误）：正名映射＝相机带（0xdc·元素 ctor FUN_6f781010）＝分配器 FUN_6f786e30·容器 [数据段+0x78]/[+0x7c]·call 站 0x6f7856ed；附件带＝事件带（0xdc·元素 ctor FUN_6f781a30·数组头计数）＝分配器 FUN_6f787300·容器 [数据段+0x80]/[+0x84]·call 站 0x6f785652；FUN_6f7879b0(0x7c)/FUN_6f787c20(0x38) 实挂 [动画对象+0x80]/[+0x78]（第 116 轮引站 0x6f7857b3/0x6f78587e 实为计数写站）；「两带分立」结论维持、「带归属第三证」论据弱化成立。
3. **落定三**（第 119 轮事实㊹登记成立＝第 116 轮增量五盲区修正）：普查区域 [0x6f181000,0x6f188000) 排除 ctor 页＝uber +0xc0/+0x108 写方字节级全在 ctor（+0xc0 清零 2 站 0x6f18097e/0x6f1809a4；+0x108＝FUN_6f180270 十二站 3×3 单位矩阵＝唯一写方；运行期五通道 0 命中；e0297 L451「+0x108=1」＝首元观察非运行期写）；「运行期间接通道」非负结论口径维持沿留。

配套账目：台账 R121 节（BLOBFILE 尾追加）、tr-render 前沿行第 121 轮置顶＋第 120 轮降前序（BLOBFILE）、本任务记录。

## 验证结果（实际输出）

纯文档窗，cargo 门不适用。裁定证据基座＝在档两探针本窗复跑（--check 各两跑）：

- `python -I evidence/parsers/probe_render_mtx2_ev.py --check` ×2 → `PASS=298 FAIL=0`（两跑一致）。
- `python -I evidence/parsers/probe_anima_matrix_ev.py --check` ×2 → `PASS 127/127`＋`summary sha256 1faf4e3bb3a4df242474a1167122db283b062b67107a14d9caf427066a8582c3`（两跑同哈希；＝--write 口径 126/126＋--check 模式多一枚 summary_hash 检，与第 112 轮登记计数一致·摘要哈希与登记同值）。
- `probe_render_mtx2_ev.py` 摘要 sha256 `89d843d4…4065` 与第 119 轮登记同值＝基座零漂移。
- Game.dll sha256 `e04d1716…0c3a` 探针逐跑内置断言通过。
- blob 构建：e0302 737→747 行（+10·CR=0）；台账 2006→2014（+8·CR=0）；tr-render 14→14 newline 守恒（15 条目·CR=0·L12 降前序拼接字符级复核过）。

## 未决项

- e0302 未决 12（相机轨运行期真档采样与原版同相位像素对拍）＝运行期他机，维持。
- R119 沿留①–⑤（全标按需）与 R120 沿留①–⑧（e0264 域·U-1 归取证窗·⑧归消费刀）原样接转＝本窗零新增沿留。
- 相机/附件带 8 子类族业务名＝对象/资产域按需（归属裁定维持）。

## 收尾

- `python -I scripts/window_stage.py sentinel --fix` 后以 `window_stage.py commit -F .local/render-mtx3-ev/msg.txt --base <落位前一刻现读 HEAD> docs/evidence/e0302.md=.local/render-mtx3-ev/e0302.blob .zcode/plans/worldrender-parity-ledger.md=.local/render-mtx3-ev/ledger.blob docs/tracks/tr-render.md=.local/render-mtx3-ev/tr-render.blob .zcode/plans/render-mtx3-ev-20261216.md` 提交；提交前重 fetch 核基点。
- 工作件（增量文本/blob/build_blobs.py/msg）留 `.local/render-mtx3-ev/` 不入仓。
- 项目记忆 war3rs-render-mtx3-ev-r121-20261216.md＋INDEX-worldrender.md 指针行。
