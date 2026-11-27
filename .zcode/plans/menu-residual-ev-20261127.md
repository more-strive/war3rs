# 菜单线·取证（L2）：动画路径沿留——看板臂／相机轨采样／KMTA——任务记录

日期：2026-11-27。窗口：L2 窗（菜单像素面·纯取证；任务书＝`.zcode/plans/parallel-development-prompts-20261127.md`「L2」段）。
零 `crates/` 触碰、零 REA job、零 War3.exe 启动/attach、零视觉判读、不改参数不重打预览包。

## 目标

闭掉 `docs/evidence/e0302.md` 第 57 轮未决里仍开着的几项，给下一刀写码窗补证据（按价值序）：
① 看板臂（节点旗标 `+0xb1` 的 0x38 位组、门 `FUN_6f77c7f0`、`FUN_6f77d560`）；② 相机键轨采样路 `FUN_6f77d460` 与现行旧路径的对拍；
③ 「不继承」臂（`FUN_6f77b4c0／b470／b450／b4a0`、`FUN_6f780200→FUN_6f87dce0`）；④ E-0303 契约 8（KMTA/KMTF）解析侧与消费侧；
⑤ 非骨类型节点矩阵来源 `FUN_6f77db20` 各臂（体级转录与适用范围）；⑥ locator 缓存瞬态／全局支槽初值、E-0301「补偿后面板离位」未复现（有余量）。

## 开工核对

- 公共纪律：读项目记忆 `war3rs-window-common-prompt` 并照做；按轨道路由读 `INDEX-menu.md`、`INDEX-worldrender.md` 与
  `war3rs-unicorn-exec-channel`、`war3rs-zero-bridge-probe-lessons`、`war3rs-hand-copied-formulas-need-mechanical-check`、`war3rs-ghidra-raw-text-kinds`。
- `git fetch` 后 HEAD=origin/main=`2c9644ca`（任务书快照 HEAD 同值）。任务书引用的提交 `7b4ad0ab`／`a272dcb9`／`3427e040`／`4b75fe08`、
  E-0302／E-0303 详情档、四份摘要与三个第 56/57 轮探针在当前 main 可见。
- `git status --porcelain`：他窗在途 5 个未提交文档改动（`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/PROJECT.md`、`README.md`、
  `.zcode/plans/menu-parity-ledger.md`＝菜单目测回执；任务书「派工前须知」点名）与两份未跟踪派工文档——**不碰、不提交**。
  本窗要改的 EVIDENCE／TRACKS／菜单台账都带他窗在途改动 ⇒ 提交一律走「HEAD blob＋本窗增量」构造（`window_stage.py commit 路径=blob文件`）。
- 基准身份（`sha256sum testdata/WarcraftIIIFrozenThrone/`）：War3.exe `487622df…e5e0f2`、Game.dll `e04d1716…09d0c3a`——与 AGENTS／EVIDENCE 逐位一致。
- REA 桥：`node D:/tools/rea-snapshots/rea-job.mjs --status` ⇒ 驱动未运行、Ghidra 桥冷、队列 12 项（各窗探针文件）。按任务书走零桥通道，
  不预热、不清队列、不 `--stop`。`python -I evidence/parsers/uc_emu32.py <Game.dll> --selftest` ⇒ 10/10 PASS。

## 证据 ID / 资源 / REA 依赖

- **E-0302**（第 57 轮未决 1–6、事实⑫⑬、落码契约第 57 轮修订 1–8、第 58 轮消费注记各刀「沿留」）：本窗主承接档；本窗增补事实⑭–㉓。
- **E-0303**（第 56 轮事实⑯–⑳、落码契约第 56 轮更新 7–9、第 57 轮续作、第 58 轮消费注记「契约 8 仍未消费」）：目标④承接档；本窗增补事实㉑–㉕。
- **E-0276** 事实①②⑤与增补注记（相机支、槽 7/8）、**E-0235** 事实㉕（求值链拓扑与「billboard 臂」一行）、**E-0295** 事实⑱⑳㉓（CCamera 布局与转换站）、
  **E-0301** 消费注记二与 2026-11-27 勘正候选注记：只读引用，不改他档；本窗勘正候选写进 `e0302.md`／`e0303.md` 第 59 轮节，归归属窗改。
- 查库先行（零重投清单）：任务书全部目标函数的 Ghidra 伪码都已在库——`evidence/raw/out-20261119001228-e235al-pose-trio-vbec.json`
  （c7f0／e650／e830／ea10／e5a0／bb80／b560／b620／e4f0）、`…e235an-pose-helpers-v83u.json`（d460／d560／b4c0／b470／b450／b4a0／db20）、
  `…e235ao-quat-interp-lvo6.json`（780200／780070／d530／d180）、`…e235ap-interp-cores-ealf.json`（87dce0）、
  `out-20261118103814-e0276l-sampler-i153.json`（fb40／db20／c730／b190／b0e0）、`…e0276k-poseinner-92zg.json`（e290／bfe0／a650／c4f0／c440）、
  `…e0276j-posearms-7ymx.json`（cab0／cc30）、`out-20261118103307-e0276h-localcompose-x8qh.json`（12ec90／6f12f3b0）、
  `out-20261115004432-e0234b-bodies-h9ax.json`（12f2f0）、`out-20261115074435-e0231w-tail-bodies-buns.json`（6f1aa2b0）、
  `e0274c`（6f185810／6f2d8110／6f18ec20／6f76f9b0）、`e0251_f`（6f18ea90）、`e0223c`（12ee90／6f12f0a0）、`e0223d`（6f12e900）、
  `e0276g`（6f12f0a0）、`e0276e`（6f12e900）、`e0274e`／`e0276p`（6f7637e0）、`out-20261124114439-e0295ak-spriteuber-draw-88h8.json`（6f182300 Draw 体）、
  `out-20261110024248-p0-vtable7-tcqn.json`（6f2d8110）。**不在库、零桥反汇编补的体**（`dump_raw_body.py` 查无）：
  `FUN_6f7850b0`、`FUN_6f785260`、`FUN_6f786f20`、`FUN_6f12f410`、`FUN_6f13f240`、`FUN_6f775040`；调用站（E8／E9 rel32）一律 `zero_scan_callers.py` 全节扫描。
  参考向量上游链 `6f76f9b0／6f7637e0／6f12f0a0／6f12e900` 的伪码在库，实参序（ECX／EDX／栈）按 asm 钉值复核。**零 REA job。**
- 资源：`testdata/WarcraftIIIFrozenThrone/` 基准语料（哈希见上；覆盖序沿 E-0130）。

## 进度日志

### 1. 查库与调用站（2026-11-27）

- 调用站（`evidence/parsers/zero_scan_callers.py`，E8/E9 rel32 全可执行节）：`c7f0`←唯一站 `0x6f77fc00`（`fb40`）；
  `d560`←唯一站 `0x6f77c879`（`c7f0` 内）；`e650／e830／ea10／e5a0` 各两站（`fb40` 与其精简副本 `0x6f77fd10`）；
  `b4c0`←`0x6f77bc55`（`bb80`）；`b470`←`b620`／`bb80`／`e020`；`b450`←`b560`／`bb80`／`e020`；`b4a0`←`b620`／`bb80`；
  `d460`←唯一站 `0x6f77e51f`（`FUN_6f77e4f0`，在 `c4f0` 记录环里）；`fb40`←唯一站 `0x6f77e352`（`e290`）。

### 2. 目标①③ 看板臂／「不继承」臂（`probe_e0302_billboard_emu.py` 43/43）

- 通道：capstone 逐指令断言（跳转表 @0x6f77fcbc、字节表 @0x6f77fcd0、RTTI 类型名直读、`+0x54` 位操作站全 `.text` 扫描）＋`uc_emu32.py` 真实字节执行；
  独立模型＝`e0302.md` 事实⑭–⑳ 的 Python 转写。每条读 asm 手写的式子都对拍后才入档（`war3rs-hand-copied-formulas-need-mechanical-check`）。
- 首跑 32 条断言 17 红——逐条回核**全是本窗模型／钉值错**（对角阵写成每行 `(|行|,0,0)`、置单位阵误清平移行、`0x08` 臂叉积方向、`0x10` 臂三行次序、
  `FUN_6f77a650` 备份的是归一化行且不动栈顶、看板体入口期望数、钉值地址笔误、capstone span 不足）；引擎读数无一需要改钉值转绿。修正后 43/43，双跑同哈希。
- **本窗向用户报过的错读（已当面向用户更正）**：手算 `and byte [slot+0x24],0xfb` 读成「清 bit1」，据此报「`FUN_6f77c7f0` 恒返回 0、`FUN_6f77d560` 是死代码」；
  执行台首跑在 `0x6f77d571` 进入 `d560` 证伪（`0xfb` 清 bit2）。正确结论＝门一恒关（两通道），`c7f0` 本体在门一开时按槽 bit1 分流。
  第二处：参考向量口头说成「位置−目标」；按 asm 压栈序核实＝`target − eye`。
- 结论（`e0302.md` 事实⑭–⑳）：位组四臂与施加位；参考向量落点 `ctx+0x4c`；`a650` 根矩阵备份；门一恒关／门二分流；旗标位 0x40 消费体 `FUN_6f77e210`；
  「不继承」四体与触发条件；节点类型号 RTTI 与 `db20` 各臂适用范围。
- 语料（K 节，文件数据域）：看板节点 6 个全在 `MainMenu3D_exp`（位组 0x08，只绑 gs7 20 顶点）；位 0x40 节点 1 个＝`MainMenu3d.Elwynn_Poppy_04`（gs19 5 顶点）；
  「不继承」三位在菜单 8 模型零出现。

### 3. 目标② 相机键轨（`probe_e0302_camera_emu.py` 15/15）

- **勘正**：第 58 轮认领块称 `FUN_6f77d460` 为相机键轨采样路；查调用站证实其唯一链＝`c4f0→c730→e4f0→d460`（TXAN 旋转轨）。
- 真实采样链（直呼站逐站唯一）：`FUN_6f12f3b0@0x6f12f401` ← `0x6f12f467`／`0x6f182199`／`0x6f18242b`（Draw）→ `FUN_6f77c1d0` → `FUN_6f77c2f0` → `FUN_6f77c560`（逐相机体）；
  记录带构造体 `FUN_6f7850b0`（0xdc 步；`+0x70←节点+0x50`、`+0xb4←节点+0x98`）；状态槽初值 `FUN_6f786f20@0x6f786f81` 置 1.0f。
- 对拍：`d3d0／d350／d460` 三记录采样体 vs 节点轨规则模型各 1600 例 0 不符；逐相机体 800 例 0 不符（首版 197/600 不符＝模型漏了「KCVS 轨缺席 ⇒ `FUN_6f77a940` 返 0 不写、可见度取状态槽驻留值」与旗门，回 asm 补全）。
- 真档：`MainMenu3d.Camera01`、`MainMenu3D_exp.Camera02good` 在 SEQS[0] 的 8／12 个采样时刻，引擎值＝旧整轨路径（`sample_track`／`SceneCamera::animated_from` 同构模型），
  最大 |Δ| 3.4e-10 ⇒ **登记「Stand 内现行承载等价」**；等价条件＝区间内末键值＝首键值＝零向量。
- 连带：CCamera 轨写站全集（#7／#8 各三站、#5 的运行期写站＝逐相机体）⇒ E-0295 未决「KCRL 绑定轨」闭（轨 #5）。

### 4. 目标④ E-0303 契约 8（`probe_e0303_kmta_emu.py` 12/12）

- 消费侧：追加体 `FUN_6f785260`（200 例）、帧字节写方 `FUN_6f77c440`（800 例，含「旗置位且域内 n≤1 ⇒ 不写」157 例）0 不符。
- 验收向量：Logo 两档 Birth 帧字节 t=0／100／250／400／499／500 → 0／75／165／228／254／255。初版模型把键切线清零得 0／2／31／130／253／255（模型错，引擎读数无误）。
- 连带：TXAN 矩阵环 `FUN_6f77c730` 400 例 0 不符（`e0302.md` 事实㉑的执行佐证）；层 `+0x24`＝纹理动画号（文件域对合）；
  新语料读数——`MainMenu3D_exp` KMTF 层 13（30 键）与 TXAN 1 条。

### 5. 目标⑤ 非骨类型节点矩阵来源（`FUN_6f77db20`）

- 跳转表 @0x6f77def0 七臂逐址钉值＋RTTI 类型名对合；case 1／2／4／5／6／7 只登记适用范围（实例求值族、不写调色板），体级未逐（按任务书「不深追」）。

### 6. 目标⑥ 未做

- locator 缓存瞬态与全局支槽初值、E-0301「补偿后面板离位」未复现：本窗未做（目标①②③④的对拍调错占满窗），在 `e0302.md` 第 59 轮未决 3／4 原样沿留。

## 勘正

- 本窗报错并已当面向用户更正的两处（见进度日志 2）。
- 入档勘正候选（写进 `e0302.md`／`e0303.md` 第 59 轮「勘正候选」，本窗零码不改他档）：`FUN_6f77d460` 误称（第 58 轮认领块、`e0303.md` 第 58 轮消费注记）；
  E-0276 事实⑤ `FUN_6f7637e0(eye, target, …)` 实参序；第 57 轮事实⑬ `b470` 的直觉读法；E-0295 未决②（KCRL→轨 #5）；
  E-0302 事实④全局 OR 掩码值域补为运行期⊆{0,8}；`model.rs` `MaterialLayer` 注记「层 +0x24 域语义未证」→ 纹理动画号；
  E-0235 刀12 验收语料补 `MainMenu3D_exp` TXAN 1 条。
- 登记阶段自查改掉本窗增补节内两处交叉引用（认领块「见事实⑳」→㉑；契约「新增 9／10」→ 9–12）。

## 未决项

- `e0302.md` 第 59 轮未决 1–8：看板参考向量运行期取值与宿主矩阵来源；看板／0x40 位对菜单残差的像素后果（落码后同口径读数判定）；locator 槽初值；
  E-0301 面板离位未复现；非骨类型臂体级；`FUN_6f12f3b0` 三站实参矩阵与 0 路语义；第 56 轮未决①②③沿留；相机轨 Stand 之外的差异与 KCVS 有键语料零样本。
- `e0303.md` 第 59 轮未决 1–5：KMTF 消费体（契约 10 阻塞）；TXAN 矩阵对 UV 的作用方式（契约 11 阻塞）；层 `+0x24` 装载站直接转录；
  `FUN_6f13c890` 第二循环执行对拍；第 56 轮未决 2／3／4 沿留。
- `docs/TRACKS.md` 第 52 行「台账末节索引」菜单行仍指第 58 轮（任务书未要求改；归菜单驱动窗）。

## 实现范围

纯取证：新增三探针与三摘要（`evidence/parsers/`、`evidence/summaries/`），`docs/evidence/e0302.md`／`e0303.md` 文末增补节，
`docs/EVIDENCE.md` 两行增补 token、`docs/TRACKS.md` 两句、菜单台账追加第 59 节。零 `crates/` 触碰。

## 验证结果

- 三探针双跑同 sha256（断言 43/43、15/15、12/12；每跑断言 Game.dll sha256）；`uc_emu32.py --selftest` 10/10。
- `cargo test --workspace --test evidence_index_format`（主目录；工作区 `docs/EVIDENCE.md` 含本窗两 token 与他窗第 16 行在途改动）
  **EXIT=0，5 passed／0 failed**（19:48:51–19:48:52，热态 0.28s）。提交用的 EVIDENCE blob＝HEAD＋本窗两 token，与工作区的差异只有他窗那一行（表外）。
- 零行为代码不跑全量（聚焦口径）。

## 提交清单

- **`f8636c76`**（`window_stage.py commit`，临时 index＋CAS；基点 `2c9644ca`＝origin/main，收班前 `git fetch` 无上游移动）：
  - 新增：`evidence/parsers/probe_e0302_billboard_emu.py`、`probe_e0302_camera_emu.py`、`probe_e0303_kmta_emu.py`；
    `evidence/summaries/e0302-billboard-emu.txt`、`e0302-camera-emu.txt`、`e0303-kmta-emu.txt`；本任务记录。
  - 共享文档走「`git show HEAD:path`＋本窗增量」构造 blob（`路径=blob文件`）：`docs/evidence/e0302.md`（＋142 行）、
    `docs/evidence/e0303.md`（＋73 行）、`docs/EVIDENCE.md`（第 333／334 行增补列各加一段 token）、
    `docs/TRACKS.md`（第 140 行待取证①一句、第 142 行前沿①一句）、`.zcode/plans/menu-parity-ledger.md`（文末第 59 节，18 行）。
  - 提交后 `git show --stat`＝12 files、2853 insertions／4 deletions；共享文件相对基点的改动块逐个核过只含本窗行。
    工具对五个 blob 路径均报 `SKIP-WORKTREE-SYNC`（盘面含他窗在途行）⇒ 他窗在途改动原样留在工作区
    （`docs/EVIDENCE.md` 第 16 行、`docs/TRACKS.md` 第 43／142／201／203 行、台账第 58 节内 1 行），未卷入、未覆盖。
  - 不碰：`README.md`、`docs/PROJECT.md`、两份未跟踪派工文档。
- 已推送：`git push origin main`（`2c9644ca..f8636c76`），`git ls-remote origin main` 与本地 HEAD 逐位一致。
- `.local/menu-residual-ev-20261127/`：本窗可再生中间文件（asm 转储、双跑日志、增补节源文本、blob、提交消息）收班时整目录清理；
  耐久内容全部在库（两增补节、三摘要、三探针、本记录）。
- 项目记忆：新写 `war3rs-menu-l2-ev59-20261127.md`（指针行进 `INDEX-menu.md`「菜单像素面·取证轮次与窗口呈现」小节最前）；
  既有两条各补一段——`war3rs-hand-copied-formulas-need-mechanical-check`（负结论未对拍不报）、`war3rs-unicorn-exec-channel`（坑⑤⑥）。
- 收班复核：`git status --porcelain` 无本窗文件残留（余下＝他窗在途：`README.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md` 第 16 行、
  `docs/TRACKS.md` 第 43／142／201／203 行、菜单台账第 58 节内 1 行、两份未跟踪派工文档）。

## 续班（2026-11-27 晚；用户令「继续」）

拆两次提交推送：第一批＝KMTF 翻页轨消费链（契约 10）＋采样核补证（本节 7／8 两段）；第二批＝TXAN 消费端（契约 11）／E-0301 面板离位未复现／看板参考向量跨函数对拍（后续追加）。零 REA job（`--status`：驱动未运行、桥冷、队列 14＝各窗探针文件，不动）、零 War3.exe 启动/attach、零 `crates/` 触碰、零视觉判读、不改参数不重打预览包。基点：HEAD=origin/main=`53066fe6`。

### 7. KMTF 翻页轨消费链（`probe_e0303_flipbook_emu.py` 50/50，双跑同 sha256）

- 查库：目标函数里 `FUN_6f77c360／c700／d290`、`FUN_6f789eb0`、`FUN_6f12ede0／e8b0／e7b0／e820／e890`、`FUN_6f04f200／1a0／1e0`、`FUN_6f197840` 的伪码在库；`FUN_6f776790`、`FUN_6f775c90`、`FUN_6f785db0`、`FUN_6f786020`、`FUN_6f780a70`、`FUN_6f781b00`、`FUN_6f7874f0／75e0／7820`、`FUN_6f77cf60／d330`、`FUN_6f04f220`、`FUN_6f13ca00`、`FUN_6f780270`、`FUN_6f77b8e0`、`FUN_6f7898c0／960` 零桥反汇编补（`dump_raw_body.py` 逐个核过）。Ghidra 伪码隐 ECX／EDX 隐参处回 asm。
- 链路（地址全入 `e0303.md` 事实㉖–㉜）：启用门（预计数体→工厂实参 3→`[动画对象+0xc8]`）→ 层遍历逐层追加 `CAnimFlipbookObj` 记录 → 每帧记录环 `FUN_6f77c360` 采样进节点更新的临时 int 块（全局 int 栈）→ `FUN_6f12ede0` 逐层换贴图；装载期 `FUN_6f13ca00` 逐层建组记录（初始贴图＝层静态纹理号）。
- 执行对拍：采样器 7200 帧两模型 0 不符；换贴图体 600 帧 1333 次实换 0 不符；端到端 40 帧 0 不符；逐指令断言 487 条。
- 语料：`MainMenu3D_exp` 层 13 翻页轨验收向量 14 条（L 节）；波及面＝几何集 2（5285 顶点）使用材质 13；静态纹理号 0＝`Iceberg_New.blp`、翻页键值 18..47＝`ocean_h.01..30.blp`。
- 首跑 46 条 6 红、其后逐轮补断言，红因全在本窗：合成 KMTA 键步长按 8 字节造（引擎标量族键恒 16 字节）、槽比较没按无符号、全局单键漏旗门、扫描掩码写窄、期望地址序写错、`K.chunks()` 生成器二次遍历、全局序列大数组没重新接线、LITE 定长头尺寸猜错两次（136→144）。引擎读数无一需要改钉值转绿。

### 8. 采样核三条补证（同一探针 B／D2／E／E2／E3／K2 节；`e0302.md` 事实㉔–㉖）

- 置序列体 `FUN_6f77b8e0` 执行＋写站普查：清已求值旗的两处（Reset、置序列体）；序列号 byte 四个写站 ⇒ 换序列必经置序列体。
- 定位体 `FUN_6f789eb0／9830／98c0／9960` 逐指令转写（模型一）与第 57 轮无状态规则（模型二）在引擎不变量协议下均 0 不符；反例演示旧域槽沿用只在绕过置序列体时发生。
- 记录族构造体对全局轨减首键时刻：标量构造体 `FUN_6f780270` 真实执行读数；九个构造体同式钉值；语料普查菜单全局轨 523 条首键全 0。契约 5 修订稿与契约 2／3 前提注记入 `e0302.md`。

### 勘正（续班）

- **当面向用户更正**：中途播报「已求值旗只在 Reset 清、切序列后定位缓存沿用旧槽」，查全 `+0x54` AND 站后作废（置序列体收尾也清）。
- `e0302.md` 勘正候选：`render/anima/sampler.rs` 全局支须对键时刻减首键时刻（菜单无影响、对局线落码时修）；第 57 轮④表述改读。
- `e0303.md` 勘正候选：第 59 轮契约 10 阻塞解除；第 52 轮未决②销案。

### 未决项（续班）

- `e0303.md` 第 61 轮未决 1–6：TXAN 消费端；层 +0x24 装载站；`FUN_6f13c890` 执行对拍；绘制期虚表追加组记录与槽位对齐；翻页换贴图像素后果；第 56 轮未决 2／3／4。
- `e0302.md` 第 61 轮未决 9–11：对局线全局轨波及面；节点姿态槽带清零；置序列体 +0x70 数组语义。
- 第二批未开工：TXAN 消费端、E-0301 面板离位未复现、看板参考向量跨函数对拍。

### 实现范围（续班）

纯取证：新增 `evidence/parsers/probe_e0303_flipbook_emu.py` 与 `evidence/summaries/e0303-flipbook-emu.txt`；`docs/evidence/e0303.md`／`e0302.md` 文末增补节；`docs/EVIDENCE.md` 两行增补 token；`docs/TRACKS.md` 两句；菜单台账第 61 节；本记录续班节。零 `crates/` 触碰。

### 验证结果（续班）

- 探针 50/50，双跑同 sha256（探针 `7e6fa1074f7eeb964b7bc54c14c8940bbe114942ab20c3443264f81bc82f0006`；摘要 `5161a3d19ca5b9d2669b3302658a1ddd09e87b81751c48b0834ef93a7853bc14`）；每跑断言 Game.dll sha256；`uc_emu32` 自检 10/10。
- `cargo test --workspace --test evidence_index_format`：见提交清单节的实际输出。

### 提交清单（续班第一批）

- **`bdbdb75d`**（`window_stage.py commit`，临时 index＋CAS；基点 `3c2701ec`＝origin/main——他窗 L1 的 R60 两笔提交在前，本班轮号顺延为第 61 轮，源文本重编号后探针／摘要重跑、哈希更新）：
  - 新增：`evidence/parsers/probe_e0303_flipbook_emu.py`、`evidence/summaries/e0303-flipbook-emu.txt`。
  - 共享文档走「`git show HEAD:path`＋本窗增量」构造 blob：`docs/evidence/e0303.md`（＋97 行）、`docs/evidence/e0302.md`（＋49 行）、
    `docs/EVIDENCE.md`（第 333／334 行增补列各加一段 token）、`docs/TRACKS.md`（第 140 行待取证①、第 142 行前沿①各一句）、
    `.zcode/plans/menu-parity-ledger.md`（文末第 61 节）；任务记录续班节。
  - 提交后 `git show --stat`＝8 files、1884 insertions／5 deletions；共享文件相对基点的改动块逐个核过只含本窗行。工具对五个 blob 路径均报
    `SKIP-WORKTREE-SYNC` ⇒ 他窗在途改动原样留在工作区（`docs/EVIDENCE.md` 第 16 行、`docs/TRACKS.md` 第 43／142／201／203 行、台账第 58 节内 1 行）。
  - 不碰：`README.md`、`docs/PROJECT.md`、两份未跟踪派工文档。
- 推送：代理对 GitHub 报 TLS 断开，改 `git -c http.proxy= -c https.proxy=` 直连 `push`（`3c2701ec..bdbdb75d`，非强推）；直连 `ls-remote` 与本地 HEAD 逐位一致。
- 验证：`cargo test --workspace --test evidence_index_format`（主目录，工作区 `docs/EVIDENCE.md` 含本窗两 token）**EXIT=0，5 passed／0 failed**（21:45:15，热态）。
- 勘正补记：`e0302.md`／`e0303.md` 认领行与本记录里残留的「菜单台账第 60 节」改为第 61 节（随收尾补记提交）。

## 续班第二批（2026-11-27 深夜；用户令「继续」）

范围＝第一批拆分所留三项：TXAN 消费端（E-0303 契约 11）、E-0301「补偿后面板离位」未复现、看板参考向量跨函数对拍＋宿主矩阵来源。零 REA job（桥冷走零桥：capstone 钉值＋`uc_emu32.py` 真实字节执行）、零 War3.exe 启动/attach、零 `crates/` 触碰、零视觉判读、不改参数不重打预览包。基点：HEAD=origin/main=`2d2a7c71`。

### 9. TXAN 消费端（`probe_e0303_txan_emu.py` 22/22，双跑同 sha256）

- 查库：E-0274 已记 `FUN_6f137cc0` 门与两支、`FUN_6f139060` 查表式、`FUN_6f13a9b0` 首调快照（沿用地址、以执行核定细节）；环分配、标签体、计数体、逐层装载体、层记录构造体、两后端槽 23 零桥补。
- 链路（地址全入 `e0303.md` 事实㉞–㊺）：每帧求值体 `FUN_6f12e900` 分配环块→`[基+0xa0]`、矩阵 i 写环块第 i 槽；每趟 `FUN_6f13ac00`（三调用站）→`FUN_6f137cc0`（标签≥12 取 `FUN_6f139060` 表项）→`FUN_6f0e3950`→设备槽 23（GL `FUN_6f0f1150`／D3D `FUN_6f0ed840`）。
- 执行对拍：环分配 600 次、计数 16 组合、标签 24 组合、GL 装载链 367 例（真设备表、OPENGL32 与两扩展过程指针截获）、复位体 5 门型、合成材质 7 层装载期→逐层装载、GL 作用式 200 例、D3D 槽 23 原样读数 100 例；逐指令断言 672 条；调用站扫描全中。
- 勘正：第 59 轮「运行期索引＝0xc+号」与 E-0274 同句——`0xc` 是标签比较值（事实㊱㊲）；E-0274「趟记录写方＝未决②」销案；第 56 轮未决 2（趟记录 +0x24 消费站）销案。
- 语料：带纹理动画的层共 3 层（`MainMenu3d` 层 3／27＝`cloudstile2.blp`、`MainMenu3D_exp` 层 12＝`SKY2.blp`），UV 集号皆 0；验收向量 15 条。KTAT＝纹理坐标平移（判读闭）。
- 首跑 6 红，红因全在本窗：合成基把环块号写进 `+0x9c`（应 `+0xa0`）、复位体条件方向手读反、D3D 矩阵行排布手读错、事件条数按 3 数（实 4）；其后又修一处语料文案（`_exp` 的 TXAN 层是 12 不是 13）。引擎读数无一需要改钉值转绿。D3D 侧只记原样读数、不立论。

### 10. E-0301「补偿后面板离位」复核（`probe_e0301_pivot_panel.py` 7/7，双跑同 sha256）

- 角层四模型全部序列逐 100ms：回滚试验式对引擎真式的可见顶点偏差最大 0.024 ⇒ 不是传送离位。
- 审计口径复算：wxyz 读＝360／996.52、172／2.77（E-0301 所记逐数复现）；xyzw 读＝TopRight 两档 0、TopLeft 两档 304／997.04——来源＝4 个单键绕 y 180° 节点（枢轴 z≈498.5），其几何集无补偿对原位 997.04、补偿后 0.02，菜单态不可见。
- 现行读法对引擎真式：菜单态七序列 TopLeft 两档 0、TopRight 两档 <1.7；RealmSelection／Battlenet*／其他界面态 TopLeft 两档 997（可见顶点 76）。
- ⇒ 第 57／59 轮未决「原因未逐」改写为原因已逐（`e0301.md` 勘正注记二）；像素对拍本身归写码后。

### 11. 看板参考向量上游跨函数对拍＋相机宿主来源（`probe_e0302_billboard_chain.py` 12/12，双跑同 sha256）

- 查库：伪码在库（e0276i／e0302b／e0302d／e0276h／e0274c／e0251_f）；不以伪码立论，整条上游按真实字节执行。
- 非 0 路 48 例＋反向对照 12 例：相机轨 #8→target、#7→eye；三站实参＝两出参原指针；帧带 +0x30／+0x34；看板体实读＝normalize(target−eye)；骨调色板与直调行走器逐位相同；尺度′＝1.0／1.5。
- 0 路 12 例：控制器两个局部向量 eye=(0,0,1)、target=(0,0,0) ⇒ c=(0,0,−1)（勘正第 59 轮「两对象指针、无几何意义」）。
- 宿主：精灵路 `FUN_6f12f3b0`（60 例执行＋生产体钉值；`FUN_6f12f410` 不可达）、带渲染路 `FUN_6f12f7e0`（30 例）。新登未决：带渲染路逐相机体 `FUN_6f77cdd0` 与第 59 轮对拍的 `FUN_6f77c560` 是两个体（菜单背景相机在用前者）。
- 首跑 9/12，红因全在本窗：调用站按终端换行分组误归属、`Rig` 预挂的 `FUN_6f12f0a0` 替身截断链路、调用站点读 `[esp]`（帧带由被调方入栈，应读 EDX）、自己挂的 `FUN_6f12f7e0` 替身挡住后节、虚表基址多加了 0xc。

### 勘正（续班第二批）

- `e0303.md`：第 59 轮事实㉕「运行期索引＝0xc+号」、第 61 轮未决 2 同句 → 不成立（事实㊱㊲）；E-0274「基+0x24+通道×4」的「基」＝0x2c 步趟记录。
- `e0302.md`：第 59 轮事实⑮末句／E-0274 事实⑥「0 路…无几何意义」→ 事实㉘；事实⑯「宿主三处调用站」→ 在用两站＋带渲染路宿主；事实㉒「CCamera 轨写站全集」漏 `FUN_6f77cdd0` 的间接回调写站。
- `e0301.md`：勘正候选注记（T3）「该锚量到的是分量序缺陷」→ 只对 TopRight 两档成立（TopLeft 两档另有来源）。

### 未决项（续班第二批）

- `e0303.md` 第 62 轮未决 1–7；`e0302.md` 第 62 轮未决 12–14。

### 实现范围（续班第二批）

纯取证：新增 `evidence/parsers/probe_e0303_txan_emu.py`、`probe_e0302_billboard_chain.py`、`probe_e0301_pivot_panel.py` 与三份摘要；`docs/evidence/e0303.md`／`e0302.md`／`e0301.md` 文末增补节；`docs/EVIDENCE.md` 三行增补 token；`docs/TRACKS.md` 两句；菜单台账第 62 节；本记录续班第二批节。零 `crates/` 触碰。

### 验证结果（续班第二批）

- 三探针双跑同 sha256：`e0303-txan-emu.txt` 22/22（`b94b9c1b4f0405ca965a0b12551a5f7109271e3dc81e6aedeab9f91ddebb244a`）、`e0302-billboard-chain.txt` 12/12（`b42b2cb5ee7f2ca6c612f9ea57832b271b7c610db41a57809d8e3244cb348ffd`）、`e0301-pivot-panel.txt` 7/7（`17cd6b05abd6a2c53c4225a407bbdfe2474eb64dcf3e2e4bb17543960c7ae4a7`）；每跑断言 Game.dll sha256。
- `cargo test --workspace --test evidence_index_format`：见提交清单节的实际输出。

### 提交清单（续班第二批）

- **`52129771`**（`window_stage.py commit`，临时 index＋CAS；基点 `2d2a7c71`＝origin/main，提交前复核 HEAD 与台账末节〔第 61 轮〕未变）：
  - 新增：`evidence/parsers/probe_e0303_txan_emu.py`、`probe_e0302_billboard_chain.py`、`probe_e0301_pivot_panel.py` 与三份摘要。
  - 本窗独占文档按盘面路径入库（行尾守卫把 `e0301.md`／`e0302.md` 的 autocrlf 检出形归一为 LF）：`docs/evidence/e0303.md`（＋122 行）、
    `e0302.md`（＋71 行）、`e0301.md`（＋14 行）、任务记录续班第二批节（＋47 行）。
  - 共享文档走「`git show HEAD:path`＋本窗增量」构造 blob：`docs/EVIDENCE.md`（E-0301／0302／0303 三行增补 token，E-0303 开发列改
    「部分（契约4/7/8已落码；10/11可落码）」）、`docs/TRACKS.md`（第 140 行待取证①、第 142 行前沿①）、菜单台账（文末第 62 节，＋15 行）；
    同样的增量也写进了工作区副本（盘面＝新 HEAD＋他窗在途）。
  - 提交后 `git show --stat`＝13 files、3164 insertions／5 deletions；三 blob 路径 `SKIP-WORKTREE-SYNC`（他窗在途：`docs/EVIDENCE.md` 第 16 行、
    `docs/TRACKS.md` 四行、台账第 58 节内 1 行）原样留在工作区；`README.md`、`docs/PROJECT.md`、两份未跟踪派工文档不碰。
- 推送：代理路由 `push` 一次通（`2d2a7c71..52129771`，非强推）；`ls-remote` 与本地 HEAD 逐位一致。
- 验证：`cargo test --workspace --test evidence_index_format`（主目录，工作区 `docs/EVIDENCE.md` 含本窗三 token）**EXIT=0，5 passed／0 failed**（23:12:53，热态）。
- 收尾复核：`git status --porcelain` 无本窗文件残留（余下＝他窗在途五项）；`.local/menu-l2b-20261127/` 草稿目录已清理。
