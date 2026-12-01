# 后续并行开发提示词（2026-11-28 第五批）

用途：用户复制到独立开发窗口。本文件是派工建议，不代表实际认领，不启动窗口或 REA job。启动时必须重新核查最新 HEAD、证据与认领，已完成部分不重做。路径均相对仓库根 `d:\code\GameCode\war3rs`。**快照：origin/main=`15c8fbcf`；本机 main=`3b38219c`，多两笔纯文档提交（`5554ec35` 菜单目测回执代收、`3b38219c` 第三、四批派工档入库，2026-11-28 12:15，未推送）。代码面＝第 58 轮 `3427e040`，其后 `crates/` 零变化。**

前件=`parallel-development-prompts-20261127.md`（第四批）：L1＝菜单 R60（dc3013ba）、L2＝菜单 R59／R61／R62（f8636c76／bdbdb75d／52129771）已落地；B4、W7 两窗截至 2026-11-28 中午未开工（本目录无任务记录，fetch 后远端无对应提交），任务段仍在第四批文件里。

## 派工前须知（本节不贴给窗口）

**开窗前先做的一件事：推送。** 本机 main 比 origin/main 多两笔文档提交（见上）。在本机主目录开窗不受影响；拿到他机开窗要先推送，否则那边 fetch 后看不到。本文件写完时也还没入库。

**为什么先开这一窗**

- 它是菜单像素面唯一已经定稿、可以写的下一刀。L2 三批取证（R59／R61／R62）把五项都闭到了「可落码」，菜单台账第 62 节的下一窗入口就是写码。
- 预览的读数屏（主菜单，screen 2）只装配一个背景模型，就是 `MainMenu3D_exp`（装配日志 `MODEL3D-BG ok geosets=18 materials=14 … verts=15979`）。所以这一窗落完后，读数屏上有文件域实存差异的是三处：几何集 2 的海面翻页（5285 顶点，约占背景顶点三分之一，首帧贴图就变）、几何集 7 的看板朝向（首帧就变）、几何集 14 的天空漂移（首帧矩阵是单位阵，稳态相位才变）。像素后果要落码后读同口径读数才知道，不能保证缩小现在约 1.22× 的偏暗差距；任务书里也是这么写给窗口的。
- `MainMenu3d`（基档）当前不在预览的装配面上。它的三项（两条 TXAN 轨、`Elwynn_Poppy_04` 的 0x40、几何集 27 的 UV 读法）在预览里看不出变化，靠套件向量验收。
- 写这份任务书时对账代码发现一处旧误读，已写进任务书的连带项：层 +0x24 是纹理动画号、+0x28 才是 UV 集号（E-0303 事实㉕／㊲／㊹，11-27 入档），而菜单网格与趟面仍把 +0x24 当 UV 集号用。按现行代码，`MainMenu3d` 的层 27（纹理动画号 1）会被当成越界拒绝，几何集 27 的全部顶点 UV 落成 (0,0)；E-0274 记的「原版数据怪癖」其实是这个误读。因为 `MainMenu3d` 不上屏，现在没有画面后果。

**并行约束**

- 与 B4（对局写码窗）零文件交集，可以同时开。
- 与 W7（世界渲染写码窗）：它不碰 `anima.rs`、`model3d.rs` 的混合管线段、`menuflow/`，但可能同时改 `render/mod.rs` 和 `model.rs`。同开时两窗的正式数都走隔离树；想省这部分成本，等本窗收班再开 W7。
- Logo 落屏写码窗建议排在本窗之后：本窗刀④ 落的 KMTA 层 alpha 是 Logo Birth 淡入的前置。

**环境**

- 纯消费写码，不需要 REA 桥。
- 读数脚手架都在本机：`.local/menu-readout54-20261126/readout54.py`，`.local/menu-consume58-20261127/`（取帧封装、收班门脚本、第 58 轮包的 14 帧与读数）。
- 验证基线：代码面 `3427e040`，全量门 301 块 3052 passed／0 failed／0 ignored、build EXIT=0（第 58 轮任务记录）。

## 公共纪律（不贴，在记忆里）

同第四批：公共段是项目记忆 `war3rs-window-common-prompt`，窗口任务段开头带一句引用。他机没有这条记忆，拿到他机开的窗口仍需贴全文。

## 第五批（现行）

### M2：菜单线·写码（动画路径消费：翻页轨／纹理平移／看板臂／KMTA）

```text
你是 M2 窗：纯消费写码，菜单像素面——把 L2 取证窗（菜单台账第 59／61／62 轮）闭证的五项落进菜单渲染路径：KMTF 层纹理翻页轨、TXAN 纹理平移、看板 0x08 臂、旗标位 0x40 修正、KMTA 层 alpha；连带勘正层 +0x24／+0x28 的读法。零 REA job、零 War3.exe 启动（menu_preview 是我方自产程序，可以运行）。任务记录=.zcode/plans/menu-consume-anim-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
菜单像素面 D2 未过：用户 2026-11-27 目测第 58 轮包「还是有差距」，同口径读数全帧均对参考约 1.22× 偏暗、亮区面占比约为参考的一半，残差没有归因证据。本窗不解释读数，只把已经取证闭合、产品还没做的几段补上；它们与残差有没有关，按落码后的同口径读数说。

- 翻页轨：MainMenu3D_exp 的层 13 带一条 30 键的 KMTF 轨（全局序列 21，1290ms 一圈）。原版这一面逐帧取 ocean_h.01..30.blp，从不取静态纹理号；这一层是材质 13 的唯一层，被几何集 2（5285 顶点，全模型最大）使用。产品现在恒取静态纹理号（Iceberg_New.blp）。
- 纹理平移：带 TXAN 的层共 3 层——MainMenu3d 层 3、27（cloudstile2.blp）与 MainMenu3D_exp 层 12（SKY2.blp）。原版有沿 −u 方向的慢漂移，贴图双轴 wrap；产品现在不应用纹理矩阵。首帧（全局钟 0）的矩阵是单位阵，漂移要到稳态相位才看得出。
- 看板与 0x40：MainMenu3D_exp 有 6 个看板节点（Dummy01 与 Plane26／27／01／28／32，全绑几何集 7，20 顶点）；MainMenu3d 有 1 个旗标位 0x40 的节点（Elwynn_Poppy_04，绑几何集 19，5 顶点）。产品都没建模，第 58 轮的验收对拍也不覆盖这部分。
- KMTA：带 KMTA 的层只在 Logo 两档（各 1 层），预览装配的背景与角层模型里是 0；生效面是 Logo 的 Birth 淡入，而 Logo 现在还不出画。本窗把它落成「解析＋采样＋接线＋验收」，像素上看不出变化，价值在给 Logo 写码窗铺路。
- 装配面：预览的读数屏（主菜单，screen 2）只装配 MainMenu3D_exp 一个背景模型（装配日志 MODEL3D-BG ok geosets=18 materials=14 cameras=1 verts=15979 … tex=12）。MainMenu3d 不上屏，它的三项（两条 TXAN 轨、Elwynn_Poppy_04 的 0x40、几何集 27 的 UV 读法）靠套件向量验收。开工时先用 --headless 跑一遍装配日志，核对这些数。

现行代码形状（第 58 轮留下的）见 docs/evidence/e0302.md「消费注记（菜单第 58 轮）」：菜单路径求值入口是 Skeleton::evaluate_in_sequence（render/anima/sampler.rs），采样核是 frame_ranges／locate／sample_scalar，骨调色板是 build_bone_palette_band。旧整轨入口 Skeleton::evaluate 与 anima::sample_track 服务对局实体路径与相机键轨，本窗不改它们的行为。

## 先读
证据档（只认这些段落；冲突处以轮次靠后的为准）：
- docs/evidence/e0303.md：「落码契约（第 52 轮定稿）」第 7 条；第 56 轮更新的第 8 条；「增补·契约 8（KMTA→帧字节）消费侧执行对拍」全节（事实㉑–㉕、第 59 轮落码契约、可直接落码清单、勘正候选）；「增补·契约 10（KMTF 层纹理翻页轨）消费链执行对拍」全节（事实㉖–㉝、第 61 轮落码契约、可直接落码清单、未决项、坑实录）；「增补·契约 11（TXAN 纹理动画矩阵消费端）真实字节执行对拍」全节（事实㉞–㊺、第 62 轮落码契约、可直接落码清单、勘正候选、未决项、坑实录）。
- docs/evidence/e0302.md：「落码契约（第 57 轮修订）」；「消费注记（菜单第 58 轮）」；「增补·节点旗标臂（看板／不继承）＋相机键轨运行期采样路」全节（事实⑭–㉓、第 59 轮修订契约、勘正候选、未决）；「增补·采样核补证」里的第 61 轮修订稿与勘正候选；「增补·看板参考向量上游实参序跨函数执行对拍」里的第 62 轮增补、勘正候选、未决 12–14。
- 连带：docs/evidence/e0276.md 事实①②④；docs/evidence/e0274.md 事实⑤⑦与勘误段（趟记录的 UV 集号、「原版数据怪癖」一条）；docs/evidence/e0235.md 事实⑦（键轨模板）、⑫（几何集材质索引）、⑮（TXAN 读体）、㉗（可见度量化式）。

摘要（验收向量的唯一来源，不手抄）：
- evidence/summaries/e0303-flipbook-emu.txt：L 节 14 条、D2 节、K／K3 节
- evidence/summaries/e0303-txan-emu.txt：L 节 15 条、K 节
- evidence/summaries/e0303-kmta-emu.txt：G 节 12 条、D 节
- evidence/summaries/e0302-billboard-emu.txt：J 节 9 条、E2／I 节
- evidence/summaries/e0302-billboard-chain.txt：C 节样例 3 条、D 节
- 探针（复跑取值用）：evidence/parsers/probe_e0303_flipbook_emu.py、probe_e0303_txan_emu.py、probe_e0303_kmta_emu.py、probe_e0302_billboard_emu.py、probe_e0302_billboard_chain.py，执行台 uc_emu32.py（先过 python -I uc_emu32.py <Game.dll> --selftest）。

台账与任务记录：菜单台账 .zcode/plans/menu-parity-ledger.md 第 58–62 节；.zcode/plans/menu-residual-ev-20261127.md（L2 取证实录）；.zcode/plans/menu-consume58-e0302-20261127.md（第 58 轮写码窗：同口径读数、出包、坑实录，本窗照它的做法走）；.zcode/plans/menu-readout54-e0302-20261126.md（读数口径出处）。

项目记忆（与公共纪律同一目录）：war3rs-menu-l2-ev59-20261127（可落码清单与未决路由）、war3rs-menu-consume58-20261127（代码形状、验收方法、读数坑）、war3rs-hand-copied-formulas-need-mechanical-check、war3rs-verification-scope-focused、war3rs-e0276-consume-20261118、war3rs-e0276-animeval-palette-20261118。

代码（动手前先读；行数是 2026-11-28 的约数）：
- crates/war3/src/render/anima/sampler.rs 全文（439 行）：采样核、node_local_sampled、Skeleton::evaluate_in_sequence、build_bone_palette_band。现行节点求值是「逐节点 T·R·S 再乘父矩阵」；看板臂作用在累计矩阵上，三施加体的次序要拆开。
- crates/war3/src/render/anima.rs：Skeleton::build（约 465 行起，帧范围在这里建）、quat_to_mat3（约 333 行）。文件已 1870 行，新逻辑不往里加。
- crates/war3/src/model.rs：MaterialLayer（约 284–319 行，头注写了 +0x24／+0x28 的对账结论）、parse_materials（约 1297–1345 行，现在只读定长六字段，其余按 incl 跳段）、TextureAnimation 与 parse_texture_animations（约 580、2240–2295 行，TXAN 三轨已在库）。文件已 2428 行。
- crates/war3/src/render/model3d.rs：ModelMesh::build（约 165–281 行）、frame_alpha（约 701 行）、animate（约 1307–1389 行，每帧重写顶点缓冲与部件 alpha）、render（约 1434 行起）、采样器创建（约 1019–1020 行，u／v 恒 Repeat）。
- crates/war3/src/render/drawpass.rs：build_menu_pass_table（约 432–476 行）。
- crates/war3/src/render/geoset_anim.rs：visibility_byte（约 60 行）、alpha_at／byte_at。
- crates/war3/src/menuflow/window.rs 约 462–530 行（背景模型每帧：推钟、采样相机、set_camera、推进动画、绘制）；crates/war3/src/menuflow/assemble.rs 的 assemble_model_art（约 294–360 行，贴图装载与失败垫）。

## 落码范围（只认契约，按价值序分四刀，各自提交）

### 刀① KMTF 翻页轨（e0303.md 契约 10）
1. 解析：MaterialLayer 增翻页轨（键＝{时刻, u32 纹理号}，带全局序列号；线型不进记录）。KMTF 的值是 u32 的位型承载，读出来按位重解释，不要当浮点用。
2. 启用：模型里任一层的 KMTF 键数大于 0 才启用；否则全层恒用静态纹理号。
3. 采样（每帧、逐层，含没有 KMTF 键的层）：域内键数大于 1 取帧 A 键值；等于 1 取该键值；等于 0 取 0；整条轨没有键则不写、沿留上一帧。全局轨的键时刻先减去该轨首键时刻。域规则与定位复用 sampler.rs。
4. 消费：层本帧的有效纹理号，按模型 TEXS 表取贴图。翻页用到的贴图要进纹理表并走 assemble_model_art 现有的装载链；装载失败照旧记 MODEL3D-TEX-FAIL 并垫白，数量如实进装配日志。
契约明说：已求值旗门与「不写沿留」合起来等价于逐帧直接取上式，不必建模旗门。

### 刀② TXAN 纹理平移（e0303.md 契约 11）
1. 解析侧已在库，先对账；不一致按证据落码并登记勘正候选。
2. 采样：纹理动画号 i 的 3×4 矩阵——从单位阵起，KTAR 有采样则乘 T(−p)·S(q)·T(p)，KTAS 有采样则乘 T(−p)·D(s)·T(p)，KTAT 有采样则乘 T(t)，p=(0.5,0.5,0)；全局轨取累加钟；每帧重算，无跨帧状态。旋转与缩放轨的采样规则和节点轨相同。
3. 消费：层的纹理动画号不是 −1、贴图在、UV 集号不是 −1、旗标没有 bit1 时，该层纹理坐标在光栅化前做 (s', t') = (s·m0 + t·m3 + m9, s·m1 + t·m4 + m10)，float32；其余层恒等。
4. 贴图寻址：现行采样器 u／v 恒 Repeat，三张生效贴图的 TEXS 旗标都是 3（双轴 wrap），不用改。其它旗标的 wrap 模式没有证据，不建模，记为未决。

### 刀③ 看板臂与旗标位 0x40（e0302.md 第 59 轮修订契约 7／9／10＋第 62 轮增补）
1. 参考向量：c = normalize(target − eye)，模型根空间；|v|² < 2⁻²² 时保持差值、不归一化。相机对取产品自己每帧算出的那一对（menuflow/window.rs 里 SceneCamera::animated_from 的 eye 与 at）。没有 CAMS 的模型（角层）c = (0, 0, −1)。
2. 看板臂：按节点旗标字节的 0x38 位组分派，四臂公式与施加位逐字照契约 9。施加次序是平移体之后、缩放体之前；0x08／0x10／0x20 三臂在旋转体之后，0x38 臂在旋转体之前；只换 3×3，平移行保留。菜单语料只出现 0x08；四臂都落，用 J 节向量逐臂对拍。
3. 旗标位 0x40：在 T(−P) 之后、写入调色板之前，按契约 10 改写。骨调色板的合成式见修订后的契约 7。
4. 节点旗标用文件域 GenObject::flags 的低字节（MainMenu3D_exp 的 Dummy01 是 0x8、五个 Plane 是 0x108；MainMenu3d 的 Elwynn_Poppy_04 是 0x140）。运行期旗标字节与文件旗标的装载对应站在证据档里记为未逐，任务记录照实写「按文件域对合承载」。

### 刀④ KMTA 层 alpha（e0303.md 契约 8）
1. 解析：KMTA（0x41544d4b）读成 dim1 标量键轨 {time, 值[, inTan, outTan]}；线型大于 1 必须带切线（Logo 的 Birth 轨是线型 3，不带切线时中段帧字节差 130 以上）。
2. 每帧：采样规则与 KGAO 相同，直接用 sample_scalar；采样器返 None 则本帧不写这个字节；否则钳到 [0,1] 后用 geoset_anim::visibility_byte 量化（与引擎 FUN_6f77c440 同式）。
3. 消费：部件 alpha 里的层字节由静态值换成这个逐帧字节，合成式 out.A = 层字节 × KGAO 字节 / 255 不变。

### 连带一（随刀① 落）：全局支首键归零
sampler.rs::locate 的全局支现在按文件绝对时刻比较。按 e0302.md 第 61 轮修订稿第 5 条改成「比较前把键时刻减去首键时刻」，头注的边界段同步改。菜单语料全局轨首键时刻全是 0，读数不变。

### 连带二（随刀② 落）：层 +0x24／+0x28 读法勘正
层 +0x24 是纹理动画号，层 +0x28 才是 UV 集号（e0303.md 事实㉕、㊲、㊹；model.rs 的 MaterialLayer 头注记了 w44④ 的 asm 对账）。现行代码把 +0x24（字段名 uv_slot）当 UV 集号用：ModelMesh::build 约 184–195 行、build_menu_pass_table 约 448–464 行。后果是 MainMenu3d 的层 27（纹理动画号 1）被当成越界拒绝，几何集 27 的全部顶点 UV 落成 (0,0)；E-0274 记的「原版数据怪癖」其实是这个误读。改读 uv_set_id()。字段名改不改由你定：改正名就全仓改调用点，不改就保留两个访问器并更新注记。层旗标 bit1 时 UV 集号取 −1 的支，语料无例，保持现状并登记。

## 验收（预登记；先写测试后写行为码；预期值取摘要，不手抄）
- 刀①：L 节 14 条（MainMenu3D_exp 层 13 在 Stand 序列 14 个全局钟时刻的纹理号）逐值相同。合成例：有 KMTF 键的层与没有键的层并存时，后者恒取静态纹理号。装配日志：MODEL3D-BG 的 tex_fail 仍为 0。
- 刀②：L 节 15 条——MainMenu3d TXAN0／TXAN1 与 MainMenu3D_exp TXAN0 三条轨各 5 个全局钟时刻的 12 浮点矩阵，加四角 UV 作用读数。连带二：MainMenu3d 几何集 27 的顶点 UV 取 UVAS[0] 的实值，菜单 8 模型的越界拒绝计数全为 0。
- 刀③：J 节里旗标 0x08 无键、0x08、0x10、0x20、0x38、0x40 六条的 12 浮点位型（容差 rel／abs 1e-5；输入取自 probe_e0302_billboard_emu.py 的 J 节）。另外三条（0x09／0x06／0x07）含「不继承」臂，不在菜单契约，不对拍。参考向量用 e0302-billboard-chain.txt C 节三条样例与 D 节的 (0,0,−1)。0x40 消费体和行走器全程调色板在摘要里只有随机例（E2／I 节）：复跑探针按固定种子取若干例，或给探针加一节固定向量输出；新增的探针与摘要按纪律入 evidence/，摘要双跑同哈希。
- 刀④：G 节 12 条（Logo 两档 Birth 的 t=0／100／250／400／499／500，帧字节 0／75／165／228／254／255）。
- 连带一：D2 节（全局钟 0／100／499／500／1499／1500／3999 对应 1／1／1／2／2／3／3）。
- 既有向量全保持：tests/anima_sampler_e0302.rs 14 测、anima_seqclock_e0302、geoset_anim_e0235、menu_bg_material_table_e0303 的在档读数一个不改。被证据直接推翻的旧锚只有连带二点名的两处——drawpass_e0274 的 menu8_uv_slot_quirk_counts 与 model_mesh_segments_e0285 的 uv_slot_stream_semantics——改写时在测试注释里写明依据。

## 落码后同口径读数与新预览包
四刀落完做一次。做法照 .zcode/plans/menu-consume58-e0302-20261127.md「落码后同口径读数」一节：
- 构建：「HEAD＝本窗末刀已提交」且 crates/ 无在途改动时在主目录做；有他窗在途就用隔离树，报告里写明。
- 出包：./war3rs.ps1 package-milestone 跑两次。第一次因与旧基线哈希不一致以 EXIT=1 结束，属预期；第二次应 EXIT=0。核 dist/menu-preview/manifest.txt 的 source-commit。
- 取帧：bash .local/menu-consume58-20261127/capture58.sh <帧前缀标签> dist/menu-preview/menu_preview.exe 10。输出目录在脚本里写死为 .local/menu-consume58-20261127/readout/，要换目录就复制一份脚本再改，别改原脚本。稳态相位用同目录 capture-offset58.sh <帧前缀标签> <exe 路径> <跑数> <time-offset 毫秒>，50000 与 667 各 2 跑。
- 读数：python -I .local/menu-readout54-20261126/readout54.py --group 标签=帧1[,帧2…] [--log 标签=日志1[,日志2…]]，脚本逐字节不改。
- 对照：第 58 轮包的帧在 .local/menu-consume58-20261127/readout/（post58{1..10}.s2、post58o50000{1,2}.s2、post58o667{1,2}.s2）与读数 readout58*.txt；原版参考值取台账在档。
- 报数规则：bright 只比面占比（参考图 1999×1125、我方 800×600，计数比含 4.69 倍分辨率因子）；参考图是 16:9 且相位未定，上带与中行首格只比方向。只报数和变化方向，不做归因，不调参数。首帧 10 跑应仍逐位相同，不同就如实报。
- 立即向用户报告：预览包路径与运行命令（dist/menu-preview/menu_preview.exe --datadir testdata/WarcraftIIIFrozenThrone）、读数表、相对第 58 轮包的变化。

## 红线
- 契约外的值一律不填。下面这些在证据档里是未决，保持现状并登记，不猜：同层 KTAT 与 KMTF 并存的消费序；第二通道字段；D3D 路径的作用式；环块槽数的写方；绘制期经虚表追加的组记录是否在菜单模型上发生（e0303.md 第 61 轮未决 4）；TEXS 其它 wrap 旗标。
- 「不继承」臂与门二支不进菜单契约，不落。相机键轨的采样规则不改（带渲染路的逐相机体未做体级对拍）。对局实体路径的旧整轨入口行为不变。
- 不解释读数、不做视觉判读。animate 在无骨架或无绑定表时提前返回，每帧的 UV 矩阵与有效纹理号不要挂在这个提前返回之后。
- 遇到证据空洞：在任务记录登记具体地址与所需输入输出，继续做能独立完成的部分；不投 job。

## 文件面
- crates/war3/src/model.rs：MaterialLayer 增字段、KMTA／KMTF 解析。文件已超 1000 行，解析逻辑落新子模块。MaterialLayer 的字面量构造点全仓要跟（已知 render/terrain_cliff_model.rs 约 498、674 行）。
- crates/war3/src/render/anima/sampler.rs 与 render/anima/ 下的新子模块：看板臂、0x40 修正、全局支首键归零。anima.rs 只留必要的调用点。
- crates/war3/src/render/model3d.rs：每帧有效纹理号、UV 纹理矩阵、逐帧层字节的接线。不动混合管线段与 bind group（第 53 轮成果）。
- crates/war3/src/render/drawpass.rs、render/geoset_anim.rs：读法勘正与共用的量化／帧字节。
- crates/war3/src/menuflow/window.rs（把本帧相机对交给渲染器的调用点）、menuflow/assemble.rs（翻页贴图进纹理表）。
- 这三个文件的 HEAD blob 是 CRLF：render/model3d.rs、render/mod.rs、menuflow/runtime.rs。rustfmt 会把它们写成 LF，格式化后按字节恢复 CRLF，否则提交被行尾守卫拒绝。
- 不碰：render/entity_render.rs 与 render/game_frame.rs 的对局实体求值；render/terrain_*.rs 与 bin/game_client/（世界渲染写码窗 W7 的文件面）；world_runtime/ 与 world_entry.rs（对局写码窗 B4）；menuflow/runtime.rs 的 LOGO-EMIT 路径（Logo 写码窗）。
- 测试落新文件；既有套件只做必要最小改动（签名变化只改调用点，不改断言）。
- 本窗触及的文件里，证据档勘正候选点名的过时注记随刀改写：sampler.rs 头注的边界段、MaterialLayer 注记、menuflow/window.rs 相机段注记里「TRS 记录采样路未做执行对拍」一句。

## 验证
- 每刀：新套件＋触及域回归＋cargo check --workspace --all-targets＋单文件 rustfmt。回归清单：anima_sampler_e0302、anima_seqclock_e0302、geoset_anim_e0235、menu_bg_material_table_e0303、drawpass_e0274、model_mesh_segments_e0285、model_layer_audit、model_anim_e0276、model_palette_e0260、model_coverage_audit、model_hole_audit，以及凡引用 ModelMesh::build、build_menu_pass_table 或 MaterialLayer 字面量的套件（grep 取全，已知还有 entity_render_e0235、entity_model_binding_e0229_e0235、render_frame3d）。多套件一条命令跑带 --no-fail-fast；别带 preview_pack_e0216（要 fontraster 特性，默认特性下直接报错）。
- 预览包特性集只有这一门覆盖：cargo check -p war3 --features "win32 fontraster" --bins。
- 收班正式数：./war3rs.ps1 test 与 ./war3rs.ps1 build，日志放 .local/<任务名>/，输出重定向写文件、不接管道。基线：代码面 3427e040，301 块 3052 passed／0 failed／0 ignored、build EXIT=0。收班门的驱动脚本可照 .local/menu-consume58-20261127/gate.sh 复制一份改输出目录。
- 改了 docs/EVIDENCE.md 索引行就跑 evidence_index_format，须绿。

## 账目
- docs/evidence/e0303.md 文末追加消费注记（逐刀落点、验收结果、连带勘正、未接项）；docs/evidence/e0302.md 文末追加消费注记。不改 e0274.md，那条勘正候选写进 e0303.md 的消费注记。
- docs/EVIDENCE.md 的 E-0302、E-0303 行只改开发列。docs/TRACKS.md：TR-RENDER 的可写刀行、待取证①、前沿行①里「下一刀＝写码」那几句，TR-HARNESS 行，以及「台账末节索引」的菜单行（现停在第 58 轮，按末节重写）。
- 菜单台账追加一节，轮号到收班落笔时按末节顺延；README 的菜单像素面一段只按实测读数改。

## 撞面
- B4（对局写码窗）不碰 render/ 与 menuflow/，零文件交集。
- W7（世界渲染写码窗）不碰 anima.rs、model3d.rs 的混合管线段、menuflow/；可能同时改 render/mod.rs（各加一行 mod 声明）与 model.rs（各自动自己的段）。主目录有它们在途时，正式数到隔离树上取；报错先看是不是它们的文件，不代修。
- 共享文档只有 docs/EVIDENCE.md、docs/TRACKS.md 与菜单台账：提交前重取 HEAD，只改自己那一句、只在台账文末追加；冲突就 fetch 后重放。
```

## 候选池（不同时铺开，按需取用）

- **Logo 落屏写码窗**：L1 已交出「Logo 落屏落码契约」（e0297.md 增补注记六 12 条），取证侧已解锁。排在 M2 之后更顺（M2 刀④ 落 KMTA）。前置仍在：内容模型文件身份（`MainMenuLogo_V%d` 版本化名解析）与贴图要先由资产窗定档，基档贴图 `Textures\WarcraftIII-logo-alpha.blp` 在取证探针里 MPQ 解压失败（e0297.md 增补注记六未决 1、2）。
- **B4、W7**：任务段在 `parallel-development-prompts-20261127.md`，未开工。
- **主菜单元素清单对账窗**、**菜单同宽高比读数窗**、**S／B3／A**、**对局线下一取证面（路径带 CLrPath 族步进体）**、**世界渲染下一取证班（裙边体与阴影贴图子系统）**：同第四批候选池，任务段在前件文件。
- **菜单取证侧**：带渲染路逐相机体 `FUN_6f77cdd0` 对拍（菜单背景相机在用体；e0302.md 第 62 轮未决 13）。

## 总验收

- M2 交付：五项契约各自的落点与验收向量对拍结果、连带勘正的改动清单、落码后的同口径读数表与新预览包、真实 test／build 输出。正式数出自主目录还是隔离树要注明基准。
- 总控核对：既有向量没有被改绿；被改写的旧锚只有连带二点名的两处且注释写明依据；共享文档没有回退他窗的行；菜单台账没有重号；Pending 没被抹掉。
- 本文件未授权提交他窗内容或跨窗代提交；用户复制并下达的任务提示词才构成对应窗口的任务。
