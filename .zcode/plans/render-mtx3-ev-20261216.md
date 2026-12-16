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


---

# 续刀：R123（2026-12-16 同窗续棒令接续）

## 目标（R122）

调度续棒令＝台账末节现读顺延第一未闭件（e0302 域优先）：消费第 119 轮沿留①（附件记录中间区 [+0x59,+0xa8) 写入体）顺带⑤（FUN_6f781dc0 与基类 7 子类 ctor 体级）＋②（+0x24/+0x40 未清域闭包负结论）。预取 R122 遇班中 RENDER-TAIL3-EV 先落第 122 轮（e0264 域 U-1·与本窗 e0302 面零交集）＝按「先落库保号、后到让号」让号改取 R123；落位基点重 fetch 复核 f18c261a＝e0302.md 现读仍 747 行＝本窗 R121 版零触碰。

## 证据 ID 与依赖

E-0302（第 112/116/119 轮增补节引用即闭）＋旧轮 +0x58 态字节普查（CAnim 族与记录族锚分立）。零 REA job、零新 E-ID、零 crates。

## 定谳（登记面＝e0302.md 增补·事实㊺–㊼）

1. **事实㊺（任务①）**：附件记录族中间区 [+0x59,+0xa8) 静态写方＝零，双通道（闭包 16 体站级；带区间 [0x6f76f000,0x6f790000) 真流扫描 17 区段零真站）。真站全属他对象族＝相机族中段「有写」（ctor 十二站＋填充体 FUN_6f7850b0 三站）对照附件族「零写」（恒 malloc 初值·唯基类构造清锚字节 [+0x58]=0 站 0x6f782012）。**勘误候选登记（不翻原文·归归属窗）＝「ECX=记录+0x58 内联事件名」读法失去写方支撑**（cdd0 站 0x6f77cef6 mov ecx,[ebp-0x10]＋0x6f77cef9 add ecx,0x58 定谳 ECX=记录+0x58；候选读法＝预留/未用参数区）。非负结论口径＝记录带基址他读者通道静态未穷尽。
2. **事实㊻（任务⑤）**：记录族子类全图＝基类 E8 恰 8 子类站全指基类本体；子类型码 {0=H 0x6f784cc0 纯 thunk,1=E,2=F,3=A,4=C,5=B,6=G,7=D=附件}；vt 表九值；子类自有域全 ≥+0xc4＝八族中段全零写；FUN_6f781dc0＝33 条 bare ret 31 清站（word@+0x24 站 0x6f781e00）；dtor 删除器农场旁证＝相机删器 FUN_6f782550/附件删器 FUN_6f782670 各 {dtor fn, 0xdc}＝0xdc 元素尺寸正名旁证；vt 三表各单槽 thunk＝无虚写通道。
3. **事实㊼（任务②证据面）**：FUN_6f789eb0＝定位槽只读体（this=&rec+0xc4 全程只读 +0x14/+0x4/+0xc；七站写全部经 esi=[ebp+8]＝cdd0 传入 ebx+0x28 骨槽＝写序号时窗值非写记录）＝定位块消费侧写方＝无；+0x24/+0x40 与相机记录 [+0x24..+0x6f) 闭包内写方零＝恒 malloc 初值。

## 验证结果（实际输出）

`python -I evidence/parsers/probe_render_mtx3_ev.py --write` ×2＝`PASS 107/107`；`--check` ×2＝`PASS 108/108`（含 summary_hash 检）；四跑同哈希 sha256 `6ba4f0d2aacc4fb74295e39e03bb8e6cd4e9d751d1db0ad155dd1cc9ef67f99c`。Game.dll sha256 探针逐跑断言通过。自检红两轮＝期望计数（0x58 锚排除后 19/8·S5 31 清站）与 stub H 端点/子类型站＝「自检红先核自己钉值」先例续证。方法学登记＝字节模式启发式假阳（jne 操作数字节 0x75·删器农场 push 序错位解码）＝真流验证为必要精筛。

## 未决项（R123 后）

第 119 轮沿留③（slot1 vt 0x6f96476c 全 16 槽族与 +0xc0 间接写方）④（FUN_6f7841e0/FUN_6f785920 拷贝编排两体与 dtor 侧四体）＋相机/附件带基址他读者通道（记录可达性旁路）＋RENDER-TAIL3-EV 第 122 轮沿留①–④（e0264 域）＝全按需接转（第 124 轮起）。

## 收尾（R122）

三共享档 BLOBFILE（e0302 尾追加/台账尾追加 R122 节/tr-render 前沿行第 122 轮置顶·第 121 轮降前序）＋探针/摘要两新件＋本记录追加；显式 --base＝提交一刻现读 HEAD。
