# 后续并行开发提示词（2026-11-27 第四批）

用途：用户复制到独立开发窗口。本文件是派工建议，不代表实际认领，不启动窗口或 REA job。启动时必须重新核查最新 HEAD、证据与认领，已完成部分不重做。路径均相对仓库根 `d:\code\GameCode\war3rs`。**快照 HEAD=`2c9644ca`（2026-11-27 11:07），午后 `git fetch` 后 origin/main 与本地相同。**

前件=`parallel-development-prompts-20261126b.md`（第三批）：J＝对局 R36（586723d9）、T1＝对局 R37（5d761364）、T2＝世界渲染 w44⑤（c19bdc26）、T3＝菜单 R56–R58（4b75fe08…3427e040），四窗均已落地。该批未派的 S／B3／A 仍未派，见文末候选池。

## 派工前须知（本节不贴给窗口）

**开窗前必须先做的一件事**

主目录现在有分析窗留下的 5 个未提交文档改动（菜单目测回执：`docs/PROJECT.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`README.md`、`.zcode/plans/menu-parity-ledger.md`；索引格式套件 5/5 绿）。本批四个窗口都要改其中的 TRACKS／EVIDENCE／台账，带着未提交改动开窗，每个窗口都得走「HEAD＋本窗增量」构造，容易出错。开窗前让分析窗提交，或你自己提交。前件 `parallel-development-prompts-20261126b.md` 也还是未跟踪状态。

**为什么是这四个**

- 菜单线两个取证窗。L1 是新开的口子：预览的主菜单不画 Logo，而「等运行期读位置」那条路线已被运行期否掉两次，11-22 登记的「改查界面帧路径」之后没人做。L2 是台账登记的沿留取证（看板臂／相机轨采样／KMTA）。
- 对局线 B4、世界渲染线 W7 都是台账写明的「下一刀=写码」，证据已定稿，纯消费。
- 本批没有菜单写码窗：按纪律取证与写码分窗，Logo 要等 L1 收班后另派一个小写码窗（候选池第一条）。

**并行约束**

- 四窗可以同时开。L1、L2 零 `crates/` 触碰、不构建。
- B4 与 W7 同时在主目录改 `crates/`。cargo 的构建目录锁让构建串行，属正常；但对方的半成品会让你的 `cargo check`／`cargo test` 报不属于自己的错。两窗的正式数（全量 test 与 build）一律在隔离树上取（`git archive` 最新 main＋本窗文件，放 `.local/` 下，约 7 分钟冷编）。想省掉这部分成本，就先开 L1、L2、B4，B4 收班后再开 W7。
- L1、L2 收班时要跑索引格式套件，它同样要编过 `war3` lib；主目录因 B4／W7 在途编不过时，到隔离树上跑这一个套件。
- 共享文档只有 `docs/EVIDENCE.md`、`docs/TRACKS.md` 与各自台账。每窗只改自己那一行、只在台账文末追加；提交前重取 HEAD，冲突就 fetch 后重放。菜单台账的轮号到收班落笔时才取，按当时末节顺延。

**环境**

- REA 共享桥是冷的（2026-11-27 午后 `--status`：驱动未运行、Ghidra 桥冷、队列 11 项——是各窗探针文件，不是真 job）。L1、L2 走零桥通道（capstone＋unicorn 执行台），不依赖桥，不清队列、不 `--stop`。想多一路 Ghidra 伪码可在普通终端 `node D:/tools/rea-snapshots/rea-job.mjs --warm`（约 10 分钟），不预热也能收班。
- 验证基线：HEAD `2c9644ca` 的代码面＝第 58 轮（`3427e040`），台账记载全量门 301 块 3052 passed／0 failed／0 ignored，build EXIT=0。
- 菜单线目测结论已回：用户 2026-11-27 目测第 58 轮包「还是有差距」，已记入菜单台账第 58 节。原版同相位、同宽高比取帧仍未执行。

## 公共纪律（不贴，在记忆里）

每个窗口共同遵守的公共纪律段（身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）是项目记忆 `war3rs-window-common-prompt`。下面每个窗口任务段开头都带一句引用，窗口自己去读那条记忆并照做。要改公共段就改记忆那一条（本机路径 `C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md`）。他机没有这条记忆，拿到他机开的窗口仍需贴全文。

## 第四批（现行；四窗可同时开）

### L1：菜单线·取证（Logo 可见绘制路径复核）

```text
你是 L1 窗：纯取证，菜单线——复核主菜单 Logo 的可见绘制路径。零 crates/ 触碰、零 War3.exe 启动/attach。任务记录=.zcode/plans/menu-logo-framepath-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景（为什么重开这一条）
- 预览程序的主菜单不画 Logo。无窗口跑一遍的装配日志：LOGO-ASSEMBLE ok art=UI\Glues\MainMenu\WarCraftIIILogo_exp\WarCraftIIILogo_exp.mdl geosets=1 verts=4 texture=ReplaceableTextures\WorldEditUI\WarcraftIIIFTLogo.blp sequences=4，下一行就是 LOGO-EMIT-SKIP reason=band-basis-writer-pending（crates/war3/src/menuflow/runtime.rs 约 991–1047 行）。模型与贴图都装好了，缺的只是摆放位置与尺寸的证据。
- 现行说法（docs/evidence/e0295.md「开发解锁判定」第 4 条；docs/evidence/e0297.md 事实⑩与「未决⑤ 终态」）：Logo 的界面帧矩形静态退化、帧路径不可见；可见 Logo 只能来自菜单模型带的条目位姿基，其写方静态找不到，改由运行期读 CSpawn 0x3c 带。
- 这条运行期路线已被否掉两次：e0297.md「增补注记·运行期观察（2026-11-22）」运行期事实①——主菜单态 CSpawn 0x3c 带 count=0/cap=0/band=0，同处写明「未决⑤『Logo 条目平移值』叙事随之失效——Logo 可见绘制归帧树域复核（取证窗），带观察配方就此销案」；「增补注记五（第 49 轮）」——Title/MM 两相位约 374 采样仍是纯零对象。
- 「归帧树域复核」自 11-22 登记后在证据库与菜单台账里没有后续记录。
- 逻辑上：帧路径被判走不通、带又是空的，而按在档证据原版显示 Logo（MainMenu.fdf 声明该 SPRITE；E-0274 菜单 8 模型含 Logo V0/V1；验收档差异报告行 10 记 Title 屏有徽标）——这几件事至少有一件判读不完整。你的任务就是找出是哪一件。

## 先读
docs/evidence/e0295.md 全文（事实①③④⑤⑥⑨⑩⑪⑫、勘误汇总、开发解锁判定、未决①②③、各增补注记的现行未决表）；docs/evidence/e0297.md 全文（事实③⑧⑩⑪、未决⑤ 各状态与终态、运行期注记一至五）；布局侧 E-0143、E-0140、E-0222 的详情档（布局求值瀑布、六求值族、SetPoint 写入方、+0x58/+0x5c 与 +0x60）；E-0209 刀G（simple 族布局施加：0x6f0bd920 直调唯一=FUN_6f0a2730，五触发点）；E-0059、E-0244（+0x108 命中区对象）；E-0166④ 与 E-0124（MainMenu.fdf Logo 声明、CMainMenu 槽55 站序、代码建帧）；e0293.md 第 89 行；验收档 evidence/harness/menu-acceptance-20261119.md 差异报告行 6、行 10 与第三节真机项 5；菜单台账第 37 轮续、第 49 轮。
我方代码（只读）：crates/war3/src/fdf/layout.rs（约 58、168–170、320–326、604–660 行：因子未提供＝该轴不可求值）；crates/war3/src/menuflow/runtime.rs 约 991–1047 行；crates/war3/src/menuflow/assemble.rs 约 825–970 行；crates/war3/src/glue/spritelayers.rs。

## 要回答的问题（按价值序）
Q1 +0x108 这道门。CSpriteFrame 槽11 FUN_6f0a3680 → FUN_6f0a2300「+0x108==0 即整帧中止」，+0x108 是命中区对象指针（E-0059/E-0244 命名对合）。背景层与角层同样是 CSpriteFrame 且确实在画。它们与 Logo 帧的 +0x108 分别由谁创建（E-0295 未决②：候选 FDF 工厂链 FUN_6f09fee0 callers）？Logo 帧在主菜单相位能不能过门？给出写方全集与适用条件。
Q2 尺寸因子 +0x58/+0x5c。构造器 FUN_6f0bc420 写 0（E-0295 事实③）。之后全 .text 里谁写这两个字段——含以 &frame+0x58 传址的 setter、FDF 动作处理、代码建帧站、内容装载 FUN_6f0a38c0→FUN_6f0a3a10→FUN_6f0a2570、槽46/47 FUN_6f0a20f0/6f0a1f80。MainMenu.fdf 的 Logo 帧没有 Width/Height，有没有哪条站在菜单相位给它尺寸（例如按内容范围自动定尺寸）？e0295c（autosize）与 e0295h/i（extent getters/bodies）当时查过这一带：先复读它们的 raw 与 evidence/summaries/e0295-renderwalk.txt（67 条断言），再决定补什么。
Q3 若 Q1/Q2 表明帧路径在原版里能画出 Logo：给出 Logo 帧的矩形怎么来的（锚 SetPoint TOPLEFT MainMenuFrame 0.13,0.04 ＋ 尺寸来源），以及它进入 FUN_6f190000 帧矩形正交支后的视口；模型顶点范围 x∈[−0.1121,+0.1115]、y∈[−0.0582,+0.0533]（e0295.md 事实⑫）在 UI 域（运行期事实③：x∈[0,0.8]×y∈[0,0.6]）里的落位。定稿成一节「Logo 落屏落码契约」。
Q4 若静态仍定不了：写清需要的那一个运行期读点——在主菜单相位按帧名定位 Logo 的 CSpriteFrame 对象，读 +0x108、+0x58/+0x5c/+0x60、+0x44..+0x50（矩形）、+0x140。只写配方（对象定位法、偏移、各读数的对立预期），不执行；执行须用户另行批准并归他机。

## 红线
- 不猜位置与尺寸，不拿 FDF 锚点去乘任何假想尺寸。
- 「静态不可达」「恒为空」这类负结论须两个独立通道同时成立才能登记。
- 不改 crates/。fdf/layout.rs 注释里「构造初值未证」与 menuflow/runtime.rs 跳过理由的过时表述，登记为消费侧勘正候选，留给写码窗。
- 验收档差异报告行 6 与第三节真机项 5 仍把「CSpawn 带转储」写成解锁项，与 e0297.md 的 11-22 注记冲突：登记勘正候选（归归属窗裁定），不改该档。

## 方法
查库先行（docs/evidence/ 全文、evidence/summaries/ 与 evidence/ 下各 raw，不能只查 rawindex）。e0295.md 列的在库复读件先读：e216a（FUN_6f099210/6f09be30/6f0bd6b0/6f099150）、e216b（FUN_6f0a3680）、e216d（FUN_6f0a2300）、e134c（FUN_6f0a38c0/6f0a3a10）、e0293b（FUN_6f190000）、e0274c、e0274e，以及 e0295a..n 十四份。空洞才补取。本机桥冷不阻塞：走零桥 capstone 通道（evidence/parsers/zero_disasm_func.py；函数边界沿 probe_e0250e_cells.py 的规则；零站结论用全 .text 字节扫描并留脚本）。判读先 asm 后伪码；浮点常数给位型。读 asm 得出的式子按项目 2026-11-27 立规用 evidence/parsers/uc_emu32.py 跑真实字节对拍（先例 probe_e0302_sampler_emu.py；四个坑见项目记忆 war3rs-unicorn-exec-channel）。脚本入 evidence/parsers/，摘要入 evidence/summaries/，双跑同哈希。桥若被用户预热，再补 Ghidra 伪码与 xrefs（待桥项）。

## 产出
docs/evidence/e0297.md 文末追加「增补注记六·帧树域复核」（Q1/Q2 结论、Q3 契约或 Q4 配方）；docs/evidence/e0295.md 追加注记处置未决①②；docs/EVIDENCE.md 的 E-0295、E-0297 行只改增补列 token；菜单台账追加一节（轮号到收班落笔时按末节顺延）；docs/TRACKS.md 只动两句——TR-GLUE 前沿行①里「Title 装配面…徽标带域」那一句、TR-RENDER 待取证行⑤里「Logo 条目平移值（E-0297⑤）=运行期观察面」那一句。交付写清「可落码分支／仍阻塞分支」与下一向量。

## 撞面
零 crates/ 触碰。菜单残差取证窗（L2）在给 e0302.md、e0303.md 与菜单台账追加节；对局写码窗（B4）与世界渲染写码窗（W7）在改 crates/——都不碰。共享文档提交前重取 HEAD，只在文末追加或只改自己那一句；冲突就 fetch 后重放；菜单台账轮号撞了按先落提交保号、后到让号。

## 验证
零行为代码不跑全量；改了索引行就跑 cargo test --workspace --test evidence_index_format 并须绿（主目录因 B4/W7 在途编不过时，到隔离树上跑这一个套件）。任务记录如实写聚焦口径。
```

### L2：菜单线·取证（动画路径沿留：看板臂／相机轨采样／KMTA）

```text
你是 L2 窗：纯取证，菜单像素面——闭掉 E-0302 第 57 轮未决里仍开着的几项，给下一刀写码窗补证据。零 crates/ 触碰、零 War3.exe 启动/attach。任务记录=.zcode/plans/menu-residual-ev-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
第 58 轮（三刀 7b4ad0ab／a272dcb9／3427e040）把 E-0302 第 57 轮落码契约 1–8 落完了。同口径读数：全帧均对参考 1.42×→1.22×、bright 面占比差 2.9×→2.0×，变化全在底带四格。用户 2026-11-27 目测第 58 轮包「还是有差距」（菜单台账第 58 节回执）。残差（全帧约 1.22× 偏暗、亮区约参考一半、按钮列下段偏亮、中行首格 1.5–1.6×）没有归因证据。本窗不去「解释读数」，只把菜单渲染路径上还没取证的几段补齐；它们与残差有没有关，按证据说。

## 先读
docs/evidence/e0302.md 全文（重点=「未决（第 57 轮现行）」1–6、「适用范围（第 57 轮增补）」、认领块、第 58 轮消费注记各刀的「沿留」）；docs/evidence/e0303.md 全文（重点=落码契约第 8 条 KMTA、第 52 轮未决、第 56/57 轮增补⑯–⑳）；docs/evidence/e0276.md 事实①②（插值基表与采样核结构）；docs/evidence/e0301.md 里「补偿后面板离位」一段；evidence/summaries/ 的 e0302-sampler-emu.txt、e0302-pivot-trs-emu.txt、e0302-corner-death-pose.txt、e0303-keyrange.txt；第 56/57 轮探针 evidence/parsers/probe_e0302_sampler_emu.py、probe_e0302_pivot_trs_emu.py、e0302-probe-seq58-time.py；菜单台账第 56–58 节与任务记录 .zcode/plans/menu-evidence56-20261126.md、menu-consume58-e0302-20261127.md。

## 目标（按价值序）
① 看板臂：节点旗标 +0xb1 的 0x38 位组、门 FUN_6f77c7f0、朝向四元数 FUN_6f77d560。菜单语料有 7 个看板节点；第 41 轮未决④记过「Stand 相位上带 26% 的 Billboarded 面片 geoset[7]」。要答清：哪些节点/几何集走看板臂、朝向四元数怎么算（相对相机还是固定轴）、施加在节点矩阵的哪一步、与枢轴差（契约 6/7）的先后。给出落码契约修订稿与验收向量（引擎真实执行读数）。
② 相机键轨 TRS 记录采样路 FUN_6f77d460。现行相机键轨仍走旧整轨采样（第 58 轮认领块「不落」项）。用执行台对拍：同一时刻，FUN_6f77d460 的结果与现行 Skeleton::evaluate／sample_track 旧路径差多少（带 CAMS 的菜单模型，Stand 序列若干时刻）。差为零就登记「现行承载等价」；不为零就定稿契约。
③ 「不继承」臂：FUN_6f77b4c0／b470／b450／b4a0、FUN_6f780200→FUN_6f87dce0。条件、作用对象、菜单语料是否触及。
④ E-0303 契约 8（KMTA 层的解析与消费）。第 56 轮已定「记录带=CAnimMaterialLayer〔KMTA 层〕、契约 7 维持」。把解析侧（crates/war3/src/model.rs 对 KMTA 的现行读取面，只读）与消费侧（层 alpha／材质层进帧字节）的落码契约写全，列明与契约 7 的关系。
⑤ 非骨类型节点（typeId≠3）所绑几何集的矩阵来源 FUN_6f77db20 各臂。第 58 轮已注明菜单 8 模型矩阵组成员全为 BONE、不触菜单语料——只做体级转录与适用范围登记，不深追。
⑥ locator 缓存瞬态与全局支槽初值（第 57 轮未决 3）、E-0301「补偿后面板离位」未在文件数据域复现（未决 4）。有余量再做；做不了原样登记。

## 红线
- 不把读数当规则；不做任何视觉判读；不改参数、不重打预览包。
- 每条「读 asm 手写的式子」都用 uc_emu32.py 跑真实字节对拍后再入档（两套独立模型；不符回 asm 裁定）。
- 负结论须两个独立通道。位型值由脚本算，不手算。

## 方法
查库先行（docs/evidence/ 全文与 evidence/summaries/，不能只查 rawindex）。桥冷不阻塞：零桥 capstone（evidence/parsers/zero_disasm_func.py；函数边界沿 probe_e0250e_cells.py）＋unicorn 执行台 evidence/parsers/uc_emu32.py（先过 python -I uc_emu32.py <Game.dll> --selftest 的 10 项标定）。脚本入 evidence/parsers/，摘要入 evidence/summaries/，双跑同哈希。

## 产出
docs/evidence/e0302.md 文末追加增补节（事实接编；①②③⑥）并更新「落码契约」修订稿；docs/evidence/e0303.md 文末追加增补节（④）；docs/EVIDENCE.md 的 E-0302、E-0303 行只改增补列 token；菜单台账追加一节（轮号到收班时按末节顺延）；docs/TRACKS.md 只动两句——TR-RENDER 待取证行①里「看板臂…相机键轨 TRS 记录采样路…E-0303 契约 8」那一句、前沿行①里「下一刀=…＋沿留取证」那一句。交付「可落码分支／仍阻塞分支」。

## 撞面
零 crates/ 触碰。Logo 取证窗（L1）在给 e0297.md、e0295.md 与菜单台账追加节，本窗不碰那两档。两窗都会改菜单台账与 TRACKS 的同一行：提交前重取 HEAD，台账只在文末追加，TRACKS 只动自己那一句；冲突就 fetch 后重放；台账轮号撞了按先落提交保号、后到让号。

## 验证
零行为代码不跑全量；改了索引行就跑 cargo test --workspace --test evidence_index_format 并须绿（主目录因 B4/W7 在途编不过时，到隔离树上跑这一个套件）。
```

### B4：对局线·写码（消费 E-0250 增补五 C11..C17：地图域矩形＋适用范围收窄）

```text
你是 B4 窗：纯消费写码，对局线——消费 E-0250 增补五的落码契约 C11..C17：把地图域矩形接到真值，把运动步进核的适用范围改标为弹道/驱动体。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/battle-motion-mapdomain-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
R35（ad0a5eae）落了运动域真值，R36（586723d9）把运动链在世界单位集装配期挂接（world_runtime/motion_wire.rs 的对账式挂接，三站入链）。两轮留了同一个占位：地图域下界 [Agile+0x6c/0x70] 取值来源未证，产品缺省 0，审计行明示「占位」——负坐标目标会被钳到 0（Booty Bay 玩家 0 的单位在负 x 区）。R37（5d761364，e0250.md 增补五）把来源取证闭合了，并给出一条重要的适用范围勘正：现行步进核是弹道/驱动体的运动步进；单位行走进路径带（CLrPath 族），不以该核充当还原口径。

## 先读
docs/evidence/e0250.md 增补五全文（事实Z 地图域下界、事实AA 世界↔provider 换算、事实AB 挂接输入对照表、事实AD 适用范围、勘正候选 15–19、「落码契约」C11..C17、沿留）与消费注记五（整合窗）；evidence/summaries/e0250g-agile-judgement.txt（判读摘要，逐条指向 e0250g-agile-asm.txt 的产物行号；产物十二节＝验收向量，12.3 缩放支、12.4 换算往返）；任务记录 .zcode/plans/battle-motion-wire-20261126.md（R36）、battle-motion-ev2-20261126.md（R37）、battle-motion-consume-20261126.md（R35 的 §3–§6）；对局台账 R35–R37。
代码：crates/war3/src/world_entry.rs（1932 行；wire_motion_units 约 600 行、运动接口段约 1319–1365 行：set_motion_cells／set_motion_domain_face／unit_position）；world_runtime/motion_wire.rs（535 行，模块头「地图域下界…不填；产品缺省＝占位，审计行明示」）；motion_chain.rs（1338 行；MotionChainCells 约 101 行含 map_lo_x/y，clamp_axis(target, cells.map_lo_x) 约 215 行只钳下界，MotionChainRow::DueTargetUnclosed 约 256/850/855 行，reset_station 约 953 行）；motion_provider.rs（AccelOutcome::ScaleToCapUnclosed 约 50/109 行）；motion_exec.rs（1459 行，模块头「未闭边界」）；motion_dispatch.rs、motion_supply.rs、motion_angle.rs、motion_values.rs；softfloat.rs（soft_mul/add/sub/div 约 162–259 行；soft_rcp 若已在库就复用，不在就按 FUN_6f053ff0 查表转录）；测试 tests/ 下 motion_truth_e0250、motion_chain_e0250、motion_g_e0284、unit_cmdexec_e0250、motion_wire_e0250、melee_parity_e2e_b8。

## 落码范围（只认契约，值全出自增补五）
C11 地图域矩形：{x_min=128·(Xfirst−256), y_min=128·(Yfirst−256), x_max=128·(Xlast−256), y_max=128·(Ylast−256)}，角坐标取地形点表首/末记录 dword0（X=dword0>>23、Y=(dword0>>14)&0x1ff）；钳制 clamp(x, x_min, x_max−32)、clamp(y, y_min, y_max−32)。先查库：产品里地形点表已有读取面（E-0249／E-0268／E-0298；在库锚值 Booty Bay 宽 193 高 97、首角 X=158/Y=206），找到就复用；找不到才在地图装载侧新增最小读取并注明出处。MotionChainCells 现只持下界——上界是钳制的另一半，一并供给。入口：挂接时随同供给（对账式，不新增阶段）。
C12 世界↔provider 换算（位级）：W2P＝软减下界→位型 ≥0x03000000 时指数域减 5，否则冲零；P2W＝指数域非零则位型加 0x02800000→软加下界。
C13 挂接输入对照：位置（输入同源；钳制部分随 C11）、速度（数据同源；不施加运行期钳制）、订单掩码（保持工程承载，注记「引擎创建时为门关」）、死亡旗（bit8 初值 0＝引擎值）、地图域下界（随 C11 供给）。入口审计行由「占位」翻为「已供给 (−12544,−6400)」。
C14 适用范围收窄（文档与注记面，不新增行为码）：motion_exec 模块头、相关测试名、journal 行名与对局台账口径改标「弹道／驱动体运动步进」；单位行走（CLrPath 族）＝待取证。
C15 缩放支：scale_to_cap(v, cap)＝k=soft_mul(cap, soft_rcp(soft_sqrt(soft_add(soft_mul(vx,vx), soft_mul(vy,vy)))))，v'={soft_mul(vx,k), soft_mul(vy,k)}；soft_sqrt 按事实AE.1 逐式（尾数部、整数开方 FUN_6f054340 的 16 轮逐位、指数部奇偶校正 0x3504f3）。软开方与整数开方是新原语，落新子模块并单独对拍。ScaleToCapUnclosed 撤。
C16 'e~jp' 到期消费第二支：清 comp+0x20 槽（条目置抑制位 0x10000）＋以 [entry+0x1c] 为事件码做一次监听者通知（记录八字段按事实AE.2）。DueTargetUnclosed 登记行撤；监听者 vt+0x18 的后续仍标未闭。
C17 motion_chain::reset_station 的 +0xc0／+0xc4 注记改为 provider 字段（行为不改）。

## 验收（预登记；先写测试后写行为码）
C11：Booty Bay → (−12544,−6400)…(12032,5888)、钳制上界 (12000,5856)；e2e 起点 (−8256,1568) 不被钳制；负坐标目标不再被钳到 0。
C12（产物 12.4，十点往返逐位相等）——x：−8256→0x43060000(134.0)｜12000→0x443FC000(767.0)｜−12544→0｜−12543.5→0x3C800000｜12032→0x44400000(768.0)｜0→0x43C40000(392.0)；y：1568→0x43790000(249.0)｜5856→0x43BF8000(383.0)｜5888→0x43C00000(384.0)｜0→0x43480000(200.0)；边界：0x03000000→0x00800000；0x02FFFFFF／0x00800000／0／0x80000000→0；−4288.0→−134.0(0xC3060000)。
C15（产物 12.3）：(3,4,cap 2.5)→k=0x3EFFFF21、v'=(0x3FBFFF58, 0x3FFFFF21)；(52.2,0,5)→k=0x3DC42B06、v'x=0x409FFFE4；(1,1,1)→k=0x3F3504F5；锚 sqrt(2)=0x3FB504F3、sqrt(25)=0x40A0008C。
C16：通知记录八字段逐一相等。
既有向量全保持：V-M1..V-M8、R35 的 27 个新增向量、motion_wire_e0250 4/4、melee_parity_e2e_b8 4/4（含 b8_motion_position_chain_real_map）。审计行给出「世界里可移动单位数」与「运动链里单位数」两数相等，并给出地图域矩形四个值。位型值以 e0250g-agile-asm.txt 十二节为准，探针的位级模型（probe_e0250g_agile.py 自检 o–r）可复跑对拍，不手算。

## 红线
- 契约外的值一律不填。[Agile+0x7c]／+0x80 语义未判读、'umvs'→类型表项的列映射、+0x1dc/+0x1e0 句柄对的运行期赋值站、放置链邻位搜索与碰撞调整——都保持现状并在任务记录列为未接项。
- C14 是把口径改准，不是给单位行走立还原口径。
- 放置链的邻位搜索／碰撞调整会让引擎改写放置终值（事实AB）——本刀只落钳制部分，其余登记。
- world_entry.rs 是多窗高频共享文件：开工与每次提交前 git diff 看有无他窗在途 hunk，只提交自己的增量。world_entry.rs（1932 行）、motion_chain.rs（1338 行）、motion_exec.rs（1459 行）都已超 1000 行，新增逻辑落子模块。

## 文件面
crates/war3/src/world_entry.rs（只改挂接段与运动接口段）；world_runtime/ 下 motion_chain.rs、motion_provider.rs、motion_dispatch.rs、motion_exec.rs（只改注记）与新增子模块（名称按职责定，如 motion_mapdomain／motion_convert／motion_scale）；softfloat.rs 只加新原语；测试落新文件，既有六个运动相关测试只做必要最小改动（含 C14 改名）。不碰：world_runtime/attack_*.rs 与 e0257.md（攻击域）、render/、menuflow/、bin/game_client/、tick_exec 域里与运动无关的段。

## 验证
定向套件（新测试、motion_truth_e0250、motion_chain_e0250、motion_g_e0284、unit_cmdexec_e0250、motion_wire_e0250、melee_parity_e2e_b8、evidence_index_format）＋cargo check --workspace --all-targets＋单文件 rustfmt。正式数（全量 ./war3rs.ps1 test 与 build）在隔离树上取：世界渲染写码窗（W7）同时在主目录改 crates/，主目录的编译与测试会混入它的半成品——报错先看是不是它的文件，不代修。隔离树＝git archive 最新 main＋本窗文件叠加，放 .local/ 下，testdata 用 Junction，任务记录注明基准。

## 账目
docs/evidence/e0250.md 文末追加消费注记六（C11..C17 逐条落点、验收结果、未接项、勘正候选 15 的文档面落地）；docs/EVIDENCE.md 的 E-0250 行开发列；对局台账追加一节（轮号按收班时末节顺延）；docs/TRACKS.md 的 TR-BATTLE 已落码行、待取证②、前沿行①与「台账末节索引」对局行。菜单线两个取证窗与本窗零文件交集；共享文档提交前重取 HEAD，只动自己那一句。
```

### W7：世界渲染线·写码（消费 E-0300 增补八 E 节：cliff 带／阴影投影带落码）

```text
你是 W7 窗：纯消费写码，世界渲染线——落 cliff 带／阴影投影带的放置·变换·吸附·绘制。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/worldrender-cliffband-draw-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
w44④（a518cb72）落了 cliff/水面带模型的装载链（拼名／变体探测／池→model::parse）与装配体（terrain_model_load／terrain_cliff_model）；放置、变换、吸附、绘制整段没落，当时阻塞在矩阵原语本体不在库。w44⑤（c19bdc26，e0300.md 增补八）用零桥把这一段取证闭合并定稿了落码契约（E 节八步）。本窗只消费 E 节。

## 先读
docs/evidence/e0300.md 增补八全文（A 矩阵原语、B 放置·变换·吸附·绘制全链、C/D、E 节落码契约与「仍缺」、F 未决、G 验证；称谓：H/L 码路＝cliff 条目，字母码路＝斜坡条目，见勘正候选 D-7）与消费注记六（w44④ 的对账表与阻塞清单）；evidence/summaries/e0300-w44e-matrix-probe.txt（6086 行，位型锚在 I-N 节）与 e0300-w44e-sweep78.txt；任务记录 .zcode/plans/worldrender-w44e-matrix-ev-20261126.md（取证窗实录与坑）、worldrender-w44d-cliffband-20261126.md 的「后续消费接口」一节；世界渲染台账 w44①–⑤。
代码：crates/war3/src/render/terrain_cliff_types.rs（537 行）、terrain_model_load.rs（967 行：cliff_model_name／ramp_model_name／load_terrain_models／变体探测）、terrain_cliff_model.rs（762 行：CliffModel／DrawGroup／CliffGeoset／assemble／纹理槽解析）、terrain_geoset.rs（1738 行：头注「未闭合面」、GEOSET_UNSUPPORTED 注册表约 225 行现 12 项、计数断言约 1506 行、build_terrain_geoset 约 911 行）、terrain_geoset_gpu.rs、terrain_geoset_source.rs；bin/game_client/main.rs（2778 行）对局入口 Geoset 主路径段（build_geoset_cpu 约 1064 行、build_geoset_gpu 约 1148 行、模型装载与装配约 1242–1270 行）。render/ 里既有的矩阵与顶点流设施先查再复用（model3d.rs 的投影/基矩阵、quad.rs、drawpass.rs）。
探针（验收向量的来源，只读复跑）：evidence/parsers/e0300-w44e-matrix-probe.py（--check；--mode sweep78 --check）、e0300-w44e-zero.py、e0300-w44e-f32model.py、e0300-w44e-symexec.py、e0300-w44e-probe-facts.py、e0300-w44e-probe-model.py。
测试先例：tests/render_terrain_geoset_e0300.rs、render_terrain_geoset_band2.rs、render_terrain_model_load.rs、render_terrain_cliff_types.rs、render_terrain_gpu_e0212.rs、render_terrain_geoset_source.rs。

## 落码范围（只认 E 节 1–8）
总则：全部单精度 f32，逐运算「双精度无穷精确结果舍入到 f32 一次」；sin/cos/sqrt 走双精度 libm 后转 f32；乘加次序、括号与 A／B 节各式逐字相同。
1 格记录解码（rec(i)=ctx[0xe4]+0x1c·i；x/y/z 位型式、层号、格键、法线载荷）。
2 世界→格 FUN_6f722900。
3 条目生成（门与拼名逐字照录；H/L 码路与字母码路两路）。w44④ 的拼名／变体探测已在库——先对账，一致就复用，不一致按 asm 落码并登记勘正候选。
4 放置原语（pos 与角；z=f32(最小层)×128.0+DAT_6fbede6c，DAT_6fbede6c=−256.0）。
5 变换（Mv=T(pos)·R(角,(0,0,1))，顶点含平移；法线旗≠0 时 Mn=R）。A 节矩阵约定：16 个 f32 行向量，平移在下标 12/13/14；FUN_6f1ab770 使 B 先作用；FUN_6f1ad590＝this:=R·this（先旋转后平移）。
6 吸附（世界→格→四角→近角门 a<4 ∧ c<4→双线性 z→法线混合归一→回写门 ε=2⁻²²）。
7 重放置生命周期（脏位 bit0 → 法线流刷新 → 选放置体（旗=0）→ 后处理四体）。后处理四体在「仍缺」③里——本步只落前三段，后处理登记阻塞。
8 绘制：cliff 纹理面＝逐节点逐纹理槽绑定后发射顶点流、画该节点全部组；阴影投影 pass＝块级 quad＋全部 CliffModel 节点（UV=node+0x64），统计桶 −1。格式 (0,2)、位置／法线步长 12、UV 步长 8、mode＝组 +0（阴影 pass 的 quad 为 3）。
接进 game_client 对局入口的 Geoset 主路径；GEOSET_UNSUPPORTED 里被本刀闭合的项销案，断言同步（现 12 项）。
「仍缺」八项（裙边体 FUN_6f736d50、阴影贴图子系统、重放置后处理四体、门与取值体八件、设备层原语内部、FUN_6f705120 与 ctx+0x95c、(类型号&~0x2e)|0x11、缺省纯色桶通道命名）是阻塞：涉及它们的分支登记为结构化 Unsupported 并写明缺的是哪个体，不猜、不投 job。吃不下就整段登记为下一刀，不半落。

## 验收（预登记；先写测试后写行为码）
预期值全部由探针机械生成（复跑 e0300-w44e-matrix-probe.py 取 I-N 节位型锚与语料对合读数；新探针入 evidence/parsers/，双跑同哈希），不手抄。语料＝三图（Booty Bay／Lost Temple／DotA v6.83d）真档的 CliffTypes 与 cliff/水面 .mdx。放置形位型锚（角 bfc90fdb、R 阵、z(L)=128·L−256）逐位相等。既有钉值除非被本刀证据直接推翻否则保持：w41 三图帧哈希、BootyBay flat 10313、oracle hash 14a5b31f…、w44② rebuild=refs2／nonE 4265／4360／25 角、w44④ 三图 100 模型装配规范串哈希。GPU 套件与合帧 oracle 保持；Booty Bay headless smoke 的 SCENE-GEOSET 审计行对上探针钉值。

## 红线
- 文本 .mdl 不实现（消费域是二进制 .mdx，走 model::parse，不写第二套读取器）。
- 称谓：函数与模块命名按 E 节的「H/L 码路／字母码路」，不沿用与 CliffTypes 列名相反的旧称谓（勘正候选 D-7 归归属窗裁定，代码注记写明对应关系）。
- 未证层不猜；原版行为对不上以 asm 为准并登记勘正候选。

## 文件面
新增 render/terrain_cliff_band.rs（放置·变换·吸附）与绘制形／顶点流模块（名称按职责定）；terrain_geoset.rs 只改注册表与调用点；render/mod.rs 只加 mod 声明（该文件曾被整文件翻过行尾，按它既有行尾写）；bin/game_client/main.rs 只改对局入口装配段；terrain_cliff_types.rs／terrain_model_load.rs／terrain_cliff_model.rs 只允许对账出来的直接补丁且每处有出处。不碰：render/anima.rs、model3d.rs 的混合管线段、menuflow/（菜单线在途）、world_runtime/ 与 world_entry.rs（对局写码窗 B4 在途）、model.rs 除直接补丁外不动。测试落新文件。

## 验证
定向套件（新测试、render_terrain_geoset_e0300、render_terrain_geoset_band2、render_terrain_model_load、render_terrain_cliff_types、render_terrain_gpu_e0212、render_terrain_geoset_source、evidence_index_format）＋cargo check --workspace --all-targets＋单文件 rustfmt。正式数（全量 ./war3rs.ps1 test 与 build）在隔离树上取：对局写码窗（B4）同时在主目录改 crates/，主目录的编译与测试会混入它的半成品——报错先看是不是它的文件，不代修。隔离树＝git archive 最新 main＋本窗文件叠加，放 .local/ 下，testdata 用 Junction，任务记录注明基准。

## 账目
docs/evidence/e0300.md 文末追加消费注记七（逐步落点、对账结果、销案清单、仍阻塞清单、勘正候选）；docs/EVIDENCE.md 的 E-0300 行开发列；世界渲染台账新一轮（轮号按收班时末节顺延）；docs/TRACKS.md 的 TR-RENDER 可写刀行里 w44⑤ 那一句、前沿行②与「台账末节索引」世界渲染行。共享文档提交前重取 HEAD，只动自己那一句。
```

## 候选池（不同时铺开，按需取用）

- **Logo 落屏写码窗**（等 L1 收班）：L1 若交出「Logo 落屏落码契约」，紧接着派一个小写码窗把 menuflow/runtime.rs 的 LOGO-EMIT 路径接上；若 L1 只交出运行期读点配方，先由用户决定是否安排他机单点。
- **主菜单元素清单对账窗**（新提议，零码零构建）：以 MainMenu.fdf 生效档逐帧 × CMainMenu 槽55 代码建帧 × 预览程序无窗口装配日志为底，产出「元素—证据 ID—预览状态—缺口类型—下一向量」表，回答 Logo 之外还缺什么。起点：`dist/menu-preview/menu_preview.exe --datadir testdata/WarcraftIIIFrozenThrone --headless --frames 5` 的日志（一份在 `.local/verdict-recd-20261127/preview-inventory.log`），其中主菜单行是 `TEXT-EMIT screen=2 frames=8 skipped=10`——被跳过的 10 个文本帧尚未逐个定性。
- **菜单同宽高比读数窗**（诊断参数，小写码）：预览写死 800×600、纵横比在三处写死为 800/600（render/model3d.rs 约 403／990／1633 行），参考图是 16:9。注意界面在非 800×600 下的布局没有证据，读数只能取背景为主的格。
- **S**（melee 停点图盘点，只加测试与盘点文档）：前置「运动链接进真实对局」已由 R36 满足。任务段见 `parallel-development-prompts-20261126b.md`。
- **B3**（对局攻击域沿留取证）与 **A**（AI 脚本域首班，前置 S）：同上前件。
- **对局线下一取证面**：路径带 CLrPath 族每帧步进体（单位行走；入口候选 FUN_6f118500／6f1163a0／6f1164b0／6f1186c0／6f118740），B4 收班后派。
- **世界渲染下一取证班**：裙边体与阴影贴图子系统（e0300.md 增补八 F 节 2）。

## 总验收

- 取证窗（L1、L2）交付「可落码分支＋仍阻塞分支」，每条结论带地址或实值出处；查库记录里要有 docs/evidence/ 全文一路；手写式子有执行台对拍记录。
- 写码窗（B4、W7）交付实际 API、证据向量、行为边界与真实 test/build 输出；正式数出自隔离树并注明基准。
- 总控核对：Pending 没被抹掉、测试输入不靠人工越过入口门、共享文档没有回退他窗的行、菜单台账没有重号。
- 本文件未授权提交他窗内容或跨窗代提交；用户复制并下达的任务提示词才构成对应窗口的任务。
