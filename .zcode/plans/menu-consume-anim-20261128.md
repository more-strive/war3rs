# 菜单 M2（2026-11-28）：动画路径消费——KMTF 翻页轨／TXAN 纹理平移／看板臂＋旗标位 0x40／KMTA 层 alpha——任务记录

日期：2026-11-28。窗口：M2 窗（菜单像素面·纯消费写码；任务书＝`.zcode/plans/parallel-development-prompts-20261128.md`「M2」段）。
零 REA job、零 War3.exe 启动/attach、零视觉模型/OCR/图像生成；像素只做确定性数值统计（menu_preview 为我方自产程序）。

## 目标

把 L2 取证窗（菜单台账第 59／61／62 轮）闭证的五项落进菜单渲染路径，按价值序四刀各自提交：

- 刀① KMTF 层纹理翻页轨（`e0303.md` 契约 10）＋连带一（全局支首键归零，`e0302.md` 第 61 轮修订稿第 5 条）；
- 刀② TXAN 纹理动画矩阵（`e0303.md` 契约 11）＋连带二（层 `+0x24`＝纹理动画号／`+0x28`＝UV 集号读法勘正）；
- 刀③ 看板四臂与旗标位 0x40（`e0302.md` 第 59 轮修订契约 7／9／10＋第 62 轮增补契约 9）；
- 刀④ KMTA 层 alpha（`e0303.md` 契约 8）。

落码后按第 54 轮口径取同口径确定性读数、出新预览包并报用户。不解释读数、不做视觉判读、不调参数。

## 开工核对

- 公共纪律：读项目记忆 `war3rs-window-common-prompt` 并照做；按轨道路由读 `INDEX-menu.md`、`INDEX-worldrender.md`
  与任务书点名的六条记忆（`war3rs-menu-l2-ev59-20261127`、`war3rs-menu-consume58-20261127`、
  `war3rs-hand-copied-formulas-need-mechanical-check`、`war3rs-verification-scope-focused`、`war3rs-e0276-consume-20261118`、
  `war3rs-e0276-animeval-palette-20261118`），另读 `war3rs-wstage-eol-guard-20261124`、`war3rs-window-toolkit`。
- `git fetch` 后 HEAD=`3b38219c`，本地 main 领先 origin/main（`15c8fbcf`）两笔纯文档提交（`5554ec35`、`3b38219c`，
  派工窗 2026-11-28 12:15 入库未推送——非本窗文件面，本窗推送时随之上去）。任务书引用的提交 `f8636c76`／`bdbdb75d`／
  `52129771`／`3427e040`／`c5b2ec3e`／`7b4ad0ab`／`a272dcb9` 均为 HEAD 祖先。`git status --porcelain` 只有他窗未跟踪的派工档
  `.zcode/plans/parallel-development-prompts-20261128.md`（不碰、不提交）⇒ 主目录直做。
- 基准身份：War3.exe `487622df…e5e0f2`、Game.dll `e04d1716…d0c3a`——与 AGENTS／EVIDENCE 逐位一致。
- 验收摘要与探针 sha256 逐个同证据档登记值（`e0303-flipbook-emu.txt` `5161a3d1…3bc14`、`e0303-txan-emu.txt` `b94b9c1b…b244a`、
  `e0303-kmta-emu.txt` `9dd3078b…253f`、`e0302-billboard-emu.txt` `b8e61744…0674`、`e0302-billboard-chain.txt` `b42b2cb5…8ffd`）。
- 进程面：无 cargo／rustc／link／menu_preview／war3 进程。`window_stage.py sentinel --fix` ⇒ clean。
- 装配日志（第 58 轮包 `dist/menu-preview/menu_preview.exe` sha256 `b4521f8e…`、代码面 `3427e040`〔其后 `crates/` 零变化〕，
  `--headless --datadir testdata/WarcraftIIIFrozenThrone --prefs-store memory`，日志 `.local/menu-consume-anim-20261128/headless-before.log`）：
  `MODEL3D-BG ok geosets=18 materials=14 cameras=1 verts=15979 tris_src=47889 parts=18 tex=12 tex_fail=0 idx_expanded=47889 uv_slot_rej=0 line_prim_segs=0`；
  角层 TopLeft `tex=9 tex_fail=0`、TopRight `tex=7 tex_fail=0`——与任务书一致。
- 撞面：B4／W7 截至 2026-11-28 中午未开工（派工档「派工前须知」）；每次提交前重取 HEAD 复核。

## 证据 ID / 资源 / REA 依赖

- **E-0303**（契约 7〔第 52 轮〕、契约 8〔第 56／59 轮〕、契约 10〔第 61 轮〕、契约 11〔第 62 轮〕；事实⑫⑬、㉑–㉝、㉞–㊺）：
  刀①②④的行为证据源。验收向量＝`evidence/summaries/e0303-flipbook-emu.txt` L 节 14 条／D2 节、`e0303-txan-emu.txt` L 节 15 条／K 节、
  `e0303-kmta-emu.txt` G 节 12 条／D 节。
- **E-0302**（第 57 轮修订契约 1–8；第 59 轮修订契约 7／9／10；第 61 轮修订稿契约 5；第 62 轮增补契约 9；事实⑭⑮⑯⑱、㉔–㉘）：
  刀③与连带一的行为证据源。验收向量＝`e0302-billboard-emu.txt` J 节六条（0x08 无键／0x08／0x10／0x20／0x38／0x40）、
  `e0302-billboard-chain.txt` C 节样例 3 条＋D 节 (0,0,−1)。
- 连带只读引用：E-0276 事实①②④、E-0274 事实⑤⑦与勘误段、E-0235 事实⑦⑫⑮㉗与 w44④ 对账回写。
- 资源：`testdata/WarcraftIIIFrozenThrone/` 基准语料（覆盖序沿 E-0130）。
- REA：**零 job**（写码窗纪律；查库命中既有证据）。刀③的 0x40 消费体与行走器全程调色板在摘要里只有随机例
  （`e0302-billboard-emu.txt` E2／I 节）——按任务书许可以**新探针文件**补一节固定向量输出（不改已登记的探针与摘要），入 `evidence/`。

## 证据契约（写码前定稿；地址均为 Game.dll 首选基址；行文「引擎式」＝行向量 12 浮点行主序 3×4，产品 Xform＝列主序列向量，两者互为转置）

### 刀① KMTF 层纹理翻页轨（`e0303.md` 契约 10）

- 解析：层子块 `KMTF`（`0x46544d4b`，读体 `FUN_6f826ed0`→层 `+0xc`）＝键轨模板 dim1，值＝u32 纹理号的位型承载；
  产品存 `FlipbookTrack{global_seq_id, keys:[{time, value:u32}]}`，线型不进记录（记录构造体 `FUN_6f780a70@0x6f780aaa` 恒写 0）。
  层内布局经真档字节核对（`.local/menu-consume-anim-20261128/dump_layers.py`）：`[incl][filter][shading][textureId][+0x24][+0x28][alpha f32]`
  （0x1C）后接 `[KMTF][count][lineType][globalSeqId]`＋`{time, u32}`×count——`_exp` 层 13＝lt0×30、gseq 21、值 18..47。
- 启用：模型任一层 KMTF 键数>0 才启用（预计数体 `FUN_6f775c90`→工厂实参 3→`[动画对象+0xc8]`）；否则全层恒用静态纹理号。
- 采样（每帧、逐层，含没有 KMTF 键的层；`FUN_6f77c700→FUN_6f77d290`）：域内键数 n>1 ⇒ 帧 A 键值；n==1 ⇒ 该键值；
  n==0 ⇒ 0；整条轨无键 ⇒ 不写、沿留上一帧（初值＝层静态纹理号，`FUN_6f13ca00`）。域规则与定位复用 `sampler.rs`
  （整数族只读键时刻；全局轨键时刻先减首键时刻）。已求值旗门＋「不写沿留」⇒ 等价于逐帧直接取上式，不建模旗门。
- 消费：层本帧有效纹理号→模型 TEXS 表取贴图（`FUN_6f12ede0`：`tex＝[节点纹理表+v×4]`，与当前贴图对象不同才换）。
  产品：翻页贴图进 `ModelMesh::texture_paths`（同路径去重），走 `assemble_model_art` 既有装载链；渲染器按「部件×纹理槽」
  建 bind group（布局与第 53 轮相同，不动混合管线段）。
- 越界纹理号：引擎无钳位（H 节合成例「表外读 0」，语料外不立契约）——产品按「无贴图＝灰阶垫」承载，登记。

### 连带一 全局支首键归零（`e0302.md` 第 61 轮修订稿契约 5；事实㉖）

- `locate` 全局支：比较前把键时刻减去该轨首键时刻（首键钉在钟 0）；「首键前回绕」分支在引擎构造的记录上不可达⇒不实现；
  末键后回绕段插值沿第 57 轮契约 3（跨度负则＋节点当前序列长）。菜单语料全局轨 523 条首键时刻全 0 ⇒ 菜单读数不变。

### 刀② TXAN 纹理动画矩阵（`e0303.md` 契约 11）

- 解析侧已在库（`TextureAnimation{rotation:KTAR, scale:KTAS, translation:KTAT}`），按 K／F 节读数对账。
- 采样（矩阵环 `FUN_6f77c730`）：单位阵 → KTAR 有采样 ⇒ `out ← T(−p)·S(q)·T(p)·out` → KTAS 有采样 ⇒ `out ← T(−p)·D(s)·T(p)·out`
  → KTAT 有采样 ⇒ `out ← T(t)·out`，p=(0.5,0.5,0)；旋转与缩放轨的采样规则＝节点轨（`eval_quat`／`eval_vec3`）；全局轨取累加钟；
  每帧重算，无跨帧状态。产品按引擎式 12 浮点行向量代数实现（`S(q)`＝`anima::quat_to_mat3` 的行主序读法，第 57 轮已对拍）。
- 消费（每趟逐层，`FUN_6f13ac00→FUN_6f137cc0`）：层纹理动画号（`+0x24`）≠−1、贴图在、UV 集号（`+0x28`）≠−1、旗标无 bit1
  ⇒ 该层纹理坐标在光栅化前做 `(s', t') = (s·m0 + t·m3 + m9, s·m1 + t·m4 + m10)`（float32；`glTexCoordPointer(2,…)`×
  `glLoadMatrixf` 展开阵）；其余层恒等。产品在顶点缓冲写入处逐顶点施加（CPU，float32）。
- 贴图寻址：现行采样器 u／v 恒 Repeat；三张生效贴图 TEXS 旗标皆 3。其它旗标不建模。

### 连带二 层 `+0x24`／`+0x28` 读法勘正（`e0303.md` 事实㉕㊲㊹；E-0274 事实⑤⑦与勘误段）

- 层 `+0x24`＝纹理动画号、层 `+0x28`＝UV 集号（装载期 `FUN_6f13ca00@0x6f13caf0`／`0x6f13cb3d`）。现行 `ModelMesh::build` 与
  `build_menu_pass_table` 把 `+0x24`（字段名 `uv_slot`）当 UV 集号——`MainMenu3d` 层 27（纹理动画号 1）被当越界拒绝、几何集 27
  顶点 UV 落 (0,0)。改读 `MaterialLayer::uv_set_id()`。字段名不改（`terrain_cliff_model.rs` 等字面量构造点用旧名；改名要动
  W7 文件面），保留两个访问器并更新注记，另加 `tex_anim_id()` 访问器。
- 层旗标 bit1 ⇒ UV 集号取 −1 的支：语料无例，UV 流选择保持现状，登记。

### 刀③ 看板臂与旗标位 0x40（`e0302.md` 第 59 轮修订契约 7／9／10、第 62 轮增补契约 9）

- 参考向量：`v = target − eye`（模型根空间；`ctx+0x4c`），`|v|² ≥ 2⁻²²` ⇒ `c = v/|v|`，否则 `c = v`。有 CAMS 取产品每帧算出的相机对
  （`SceneCamera::animated_from` 的 eye／at）；无 CAMS 的界面态 `c = (0,0,−1)`（0 路 eye=(0,0,1)、target=(0,0,0)）。
- 施加序（`FUN_6f77fb40`）：平移体 → 〔位组 0x38 臂〕→ 旋转体 → 〔位组 0x08／0x10／0x20 臂〕→ 缩放体。进入本步的栈顶 `M`（已含平移体）、
  `D = diag(|M行0|,|M行1|,|M行2|)`；结果只换 3×3、平移行保留（`FUN_6f87dce0(栈顶,4)` 取对角长＋`FUN_6f780070` 组合）：
  - `0x08`：`f=normalize(M行0)`、`r=normalize(cross(−c,f))`、`u=cross(f,r)`，`M ← {f;u;r}·D`；
  - `0x10`：`f=normalize(M行1)`，`M ← {u;f;r}·D`；
  - `0x20`：`n=normalize((−c.x,c.y,0))`，`M ← {(n.x,−n.y,0);(n.y,n.x,0);(0,0,1)}·D`；
  - `0x38`：`i=−c`（不归一化）、`o2=normalize((−i.y,i.x,0))`、`o3=cross(i,o2)`，`M ← {i;o2;o3}·D`，且在旋转体之前。
  分派＝节点旗标字节 `&0x38`（跳转表 `@0x6f77fcbc`）；其余（含仅 0x40）无看板。门二支与「不继承」臂不进菜单契约、不落。
- 旗标位 0x40（消费体 `FUN_6f77e210`，类型分派 `FUN_6f77db20` BONE 臂：`T(−P)` 之后、调色板拷贝之前）：先 `b450`
  （栈顶 ← {根单位行}·diag(|栈顶行|)——`FUN_6f77a650` 备份的根矩阵归一化行；契约 10 的写法「normalize(根行)_i×|当前行_i|」
  在根行为单位轴时与之等价，产品菜单路径根矩阵＝恒等），再平移行 `x −= c.x×10`、`y −= c.y×10`、`z = 根平移行z − c.z×10`。
  骨调色板 `palette[bone] = L·T(−P本)·W本`，`W本 = D(s)·[BB]·S(q)·T(t_local)·W父`；多骨组＝组员条目等权平均。
- 节点旗标取文件域 `GenObject::flags` 低字节（运行期旗标字节与文件旗标的装载对应站未逐——按文件域对合承载）。
- 产品承载的前提（未决 12）：模型世界矩阵取恒等（模型根空间）；原版同相位像素对拍未执行。

### 刀④ KMTA 层 alpha（`e0303.md` 契约 8）

- 解析：`KMTA`（`0x41544d4b`，读体 `FUN_6f826dc0`＝与 KGAO 同读体）→ dim1 标量键轨 `{time, 值[, inTan, outTan（线型>1）]}`；
  Logo 两档 Birth 轨 lt3 必须带切线（无切线读法中段帧字节差 130 以上）。
- 每帧（`FUN_6f77c440`）：采样规则同 KGAO（`sample_scalar`，缺省 1.0f）；采样器返 None ⇒ 本帧不写该字节（保持上一帧；初值＝
  `quantize_byte(层静态 alpha)`）；否则 `clamp[0,1]` 后 `visibility_byte` 量化。
- 消费：部件 alpha 的层字节由静态值换成逐帧字节，合成 `out.A = 层字节 × KGAO 字节 / 255` 不变。像素上 Logo 现不出画（LOGO-EMIT-SKIP），
  本刀价值在解析＋采样＋接线＋验收。

## 验收输入／预期（预登记；先写测试后写行为码；预期值由测试直接解析在档摘要，不手抄）

- 刀①：`e0303-flipbook-emu.txt` L 节 14 条（`_exp` 层 13 在 Stand 的 14 个全局钟时刻的纹理号）逐值相同；合成例＝有 KMTF 键的层与
  无键层并存时后者恒取静态纹理号、有键层域内无键取 0、未启用模型恒取静态号；`_exp` 几何集 2 所用材质层的翻页候选贴图
  （`ocean_h.01..30.blp`）进纹理表；装配日志 tex_fail＝0。
- 连带一：`e0303-flipbook-emu.txt` D2 节（键 500／1000／2000、gseq 0 时长 4000：全局钟 0／100／499／500／1499／1500／3999 ⇒ 1／1／1／2／2／3／3）。
- 刀②：`e0303-txan-emu.txt` L 节 15 条（`MainMenu3d` TXAN0／TXAN1、`_exp` TXAN0 各 5 个全局钟时刻的 12 浮点矩阵＋四角 UV 作用）；
  解析对账＝K／F 节读数；连带二＝`MainMenu3d` 几何集 27 顶点 UV 取 UVAS[0] 实值、菜单 8 模型越界拒绝计数全 0。
- 刀③：`e0302-billboard-emu.txt` J 节六条（12 浮点位型，容差 rel／abs 1e-5）；`e0302-billboard-chain.txt` C 节三条样例（eye／target⇒c）
  ＋D 节 (0,0,−1)；0x40 消费体与行走器全程调色板＝新探针固定向量（待产出后入档）。
- 刀④：`e0303-kmta-emu.txt` G 节 12 条（Logo 两档 Birth t=0／100／250／400／499／500 ⇒ 帧字节 0／75／165／228／254／255）。
- 既有向量全保持：`anima_sampler_e0302` 14 测、`anima_seqclock_e0302`、`geoset_anim_e0235`、`menu_bg_material_table_e0303` 的在档读数不改；
  被证据推翻的旧锚只有连带二点名的 `drawpass_e0274::menu8_uv_slot_quirk_counts` 与 `model_mesh_segments_e0285::uv_slot_stream_semantics`
  （及同文件同锚族的 `menu8_mesh_index_counts_no_strip_expansion` 越界计数断言——同一误读的派生，一并改写并注明依据）。

## 不落／边界／未决项（如实）

1. 同层 KTAT＋KMTF 并存的消费序（`e0303.md` 第 62 轮未决 5）；第二通道字段写方（未决 3）；D3D 路径作用式（未决 4）；
   环块槽数 `[实例+0x58]` 写方（未决 2）；绘制期经虚表追加的组记录是否在菜单模型上发生（第 61 轮未决 4）；TEXS 其它 wrap 旗标——
   契约外不填，保持现状。
2. 门二支（`FUN_6f77c7f0／d560`，1.27 静态面不可达）与「不继承」四体不落；相机键轨采样规则不改（带渲染路逐相机体
   `FUN_6f77cdd0` 未做体级对拍，`e0302.md` 第 62 轮未决 13；Stand 内现行承载等价）；非骨类型臂体级、locator 缓存瞬态沿留。
3. 对局实体路径（`entity_render.rs`／`game_frame.rs`／旧组合层）的旧整轨入口行为不变；翻页／纹理平移／KMTA／看板只接菜单路径，
   对局线与世界渲染线要用须另立契约。全局轨首键归零改在 `locate` 共用核上（菜单读数不变；对局线落码时受益）。
   **执行偏差**：刀①提交 `f508821f` 把层动画表建进了通用构造 `ModelMesh::build`（对局路径受波及），刀②提交纠正为
   `build_menu` 专用——详见「验证结果·刀②」。
4. 层旗标 bit1 ⇒ UV 集号 −1 的支（语料无例）；KMTF 记录构造体门「序列数==0 不建」为 asm 读法、摘要无执行断言 ⇒ 不建模
   （菜单语料 SEQS 非零）；KMTF 文件线型>1 的切线域语料零样本（按 dim1 模板读）。
5. 运行期旗标字节与文件旗标的装载对应站未逐——按文件域对合承载。
6. 读数残差（全帧约 1.22× 偏暗、亮区面占比约一半）本窗不解释；五项与残差是否有关按落码后同口径读数说，不归因、不调参。

## 实现范围（文件面）

- `crates/war3/src/model.rs`：`MaterialLayer` 增 `flipbook`／`alpha_track`；整数族键类型；`parse_materials` 接新子模块。
- `crates/war3/src/model/layer_tracks.rs`（新）：层内 KMTA／KMTF 子块解析。
- `crates/war3/src/render/anima/sampler.rs`：整数族定位入口；全局支首键归零；头注边界段改写；节点步拆三施加体（`node_step`）；
  `Skeleton::evaluate_facing`／`bone_palette_band`（带看板臂与 0x40 修正的菜单路径入口；`evaluate_in_sequence`／
  `build_bone_palette_band` 保留为不带看板的形）。
- `crates/war3/src/render/anima/billboard.rs`、`render/anima/texanim.rs`（新）：看板臂／0x40 修正／参考向量；TXAN 矩阵求值。
- `crates/war3/src/render/layer_anim.rs`（新）：逐部件层动画表（翻页／KMTA／纹理矩阵采样，纯数据）。
- `crates/war3/src/render/anima.rs`：只加子模块声明与再导出。
- `crates/war3/src/render/model3d.rs`：`ModelMesh::build_menu`（菜单专用构造：建层动画表并登记翻页贴图；通用 `build` 空表——
  刀②纠正刀①越界）；每帧有效纹理号、UV 纹理矩阵、逐帧层字节接线（层动画表非空才动作；不挂 `animate` 的无骨架提前返回
  之后）；渲染器 `facing` 状态与 `set_facing`（刀③）；不动混合管线段与 bind group 布局。
- `crates/war3/src/render/drawpass.rs`：`build_menu_pass_table` 读 `uv_set_id()`。
- `crates/war3/src/render/mod.rs`：模块声明＋再导出（CRLF blob，格式化后按字节恢复）。
- `crates/war3/src/menuflow/window.rs`：本帧相机对交给渲染器的调用点（`set_facing`；无 CAMS 走缺省参考向量）；相机段注记更正。
- `crates/war3/src/menuflow/assemble.rs`：装配日志如实增列。
- `MaterialLayer` 字面量构造点全仓跟：`render/terrain_cliff_model.rs`（两处，仅加新字段）、`tests/anima_seqclock_e0302.rs`、
  `entity_render_e0235.rs`、`entity_model_binding_e0229_e0235.rs`、`model_mesh_segments_e0285.rs`。
- 测试（新）：`tests/menu_layer_flipbook_e0303.rs`（刀①＋连带一）、`tests/menu_texanim_e0303.rs`（刀②＋连带二）、
  `tests/anima_billboard_e0302.rs`（刀③）；刀④入翻页套件或单列。
- 证据：`evidence/parsers/probe_e0302_billboard_fixed.py`＋`evidence/summaries/e0302-billboard-fixed.txt`（新，刀③固定向量）。
- 不碰：`render/entity_render.rs` 与 `render/game_frame.rs` 的对局实体求值、`render/terrain_*.rs`（除 `terrain_cliff_model.rs` 两处
  字面量新字段）、`bin/game_client/`、`world_runtime/`、`world_entry.rs`、`menuflow/runtime.rs` 的 LOGO-EMIT 路径。

## 验证结果（逐刀追加；只认命令实际输出）

口径：单刀＝聚焦口径（新套件＋触及域回归套件＋`cargo check --workspace --all-targets`＋单文件 rustfmt＋预览包特性集
check），全量未跑；日志在 `.local/menu-consume-anim-20261128/`。命令族＝`cargo test --workspace --test <套件名>`（经
`.local/…/cargo.sh` 封装：显式导出不带点工具链环境、输出落文件、退出码记日志尾行）。

### 刀① KMTF 翻页轨＋连带一（2026-11-28 15:11–15:28）

- **验收先行**：`crates/war3/tests/menu_layer_flipbook_e0303.rs` 先于行为码写毕；预期值由测试**直接解析在档摘要**
  （`e0303-flipbook-emu.txt` K／K3／L／D2 节、`e0302-gseq-firstkey.txt` 全表），不手抄。
- **连带一的旧锚处置（与任务书「只有两处」不符，如实）**：`anima_sampler_e0302::b2_sampler_acceptance_vectors` 的
  「全局·首键前」向量（键 200／900、全局序列 0、钟 50）原锚 out=`0x4091745d`、槽 (1,0,−150) 是第 57 轮探针在**手造记录**
  （文件绝对时刻）上的读数；`locate` 全局支按第 61 轮修订稿改后，该输入必走「键时刻减首键时刻」⇒ 读数变化。未手算：
  新探针 `evidence/parsers/probe_e0302_gseq_firstkey.py`（v1，sha256 `40f1655c…8ca7`）→ `evidence/summaries/e0302-gseq-firstkey.txt`
  （**5/5**，sha256 `a4ab4541…cdf41`，双跑同哈希）用**真实记录构造体**（层遍历 `FUN_6f776790`→`FUN_6f780270`）建记录、
  **真实标量采样体** `FUN_6f77a940` 采样，给出 6 例 38 行引擎读数；同输入首例＝out `0x3f6db6db`、槽 [0,1,50]。旧锚据此
  改写（测试注释写明依据），其余 28 条输入首键时刻皆 0、读数不变。
- 执行中顺带核得两件（已写入探针头注与摘要 A 节，归 e0302 消费注记）：①记录内键＝`{time−首键时刻, 值}`（首键钉 0）执行确认；
  ②层遍历第二实参「旗」在真实调用站 `0x6f774b47` 是数据段指针（非 0／1／4），构造体 `0x6f780281–0x6f7802ac` 的记录线型
  ＝文件线型（≥4 归 2）；旗=0 时记录线型恒 0——在档各探针以旗=0 调层遍历，其记录全为阶跃形（整数翻页轨与 D2 节 lt0 例不受影响）。
- **新套件 `menu_layer_flipbook_e0303`：9 passed／0 failed**——K 节解析（仅层 13 含 KMTF、gseq 21、30 键逐值同摘要）；
  L 节 14 条逐值相同（经 `model::parse`→`ModelMesh::build_menu`→`LayerAnimTable`〔刀①提交时为通用构造 `build`，刀②纠正，见刀②节〕）；K3 节纹理表（`ocean_h.01..30` 各占一槽、
  表长 12＋30）；30 张翻页贴图按装配链同一解码路全部可解；合成例（启用门／无键层恒静态／域内无键取 0／全局轨）；
  D2 节 7 点；`e0302-gseq-firstkey.txt` 6 例 38 行（槽全等、出参容差 1e-5）；WARP 接线＝无骨架模型逐帧换贴图（t<500 红、
  t≥500 绿、时刻回退再红，回读中心像素逐帧相同）。
- **`anima_sampler_e0302` 14 passed／0 failed**（含改写后的「全局·首键前」）。
- **触及域回归**（一条命令、`--no-fail-fast`）：`--lib`＋新套件＋`anima_sampler_e0302`／`anima_seqclock_e0302`／
  `geoset_anim_e0235`／`menu_bg_material_table_e0303`／`drawpass_e0274`／`model_mesh_segments_e0285`／`model_layer_audit`／
  `model_anim_e0276`／`model_palette_e0260`／`model_coverage_audit`／`model_hole_audit`／`entity_render_e0235`／
  `entity_model_binding_e0229_e0235`／`render_frame3d`／`world_scene_e0249`／`world_scene_threemaps_e0282`／`game_client_menu`／
  `menu_nav_e0270_e0271`／`menu_resource_provenance`／`menu_de_consume_e0277`／`evidence_index_format` ⇒ **23 块 802 passed／
  0 failed／0 ignored**，EXIT=0（`k1-regress-3.log`，15:24:55–15:25:35）；日志内零 `skip-with-reason`。
- `cargo check --workspace --all-targets`：EXIT=0（17.7s）；`cargo check -p war3 --features "win32 fontraster" --bins`：EXIT=0；
  触及文件零 warning（存量 12 条全在他文件）。rustfmt：新文件与 `anima.rs`／`model.rs`／`model3d.rs`／`sampler.rs`／
  `window.rs`／`assemble.rs`／`terrain_cliff_model.rs`／`anima_sampler_e0302.rs` `--check` 过；`render/mod.rs`（rustfmt 会
  递归整棵 render 模块且 HEAD 本就不过——`pub use` 序）与 `model_mesh_segments_e0285.rs`（HEAD 本有 3 处不过）未整文件格式化。
- **装配日志（headless，`cargo build -p war3 --features "render fontraster win32" --bin menu_preview` 后）**：
  `MODEL3D-BG ok geosets=18 materials=14 cameras=1 verts=15979 tris_src=47889 parts=18 tex=42 tex_fail=0 idx_expanded=47889
  uv_slot_rej=0 line_prim_segs=0 flipbook=on flip_tex=30`（tex 12→42、tex_fail 仍 0）；角层两行只多 `flipbook=off flip_tex=0`；
  其余行与开工基线逐行相同（`headless-diff-k1.txt` 空）。

### 刀② TXAN 纹理动画矩阵＋连带二（2026-11-28 15:28–15:58）

- **验收先行**：`crates/war3/tests/menu_texanim_e0303.rs` 先于行为码写毕；预期值直接解析在档摘要（`e0303-txan-emu.txt` K／L 节、
  `e0303-kmta-emu.txt` F 节），不手抄。
- **范围越界与纠正（针对刀①提交 `f508821f`，如实）**：刀①把层动画表建在通用构造 `ModelMesh::build` 里、并把翻页候选贴图登记进
  `texture_paths`——对局实体路径（`entity_render.rs:370`／`game_frame.rs:212` 走 `build`，再经 `frame3d` 调 `render_animated`）
  因此也会多装翻页贴图并逐帧换贴图，违反本记录「不落／边界」第 3 条（层动画只接菜单路径）与任务书红线「对局实体路径的旧整轨
  入口行为不变」。刀①回归清单全绿但清单里没有断言对局模型纹理表／换贴图行为不变的用例，故未红。本刀纠正：`build` 的层动画表
  恒为空表（纹理表回到刀①之前的口径），新增 `ModelMesh::build_menu`（菜单装配 `assemble_model_art` 改用；翻页贴图只追加，静态
  槽号不变）；守卫测试 `menu_texanim_e0303::generic_build_keeps_entity_path_off_layer_anim`（同一合成模型两种构造对比）。
- **连带二的旧锚处置**：任务书点名两处之外，`model_mesh_segments_e0285::menu8_mesh_index_counts_no_strip_expansion` 的越界计数
  断言（MainMenu3d 1→0）是同一误读的派生，一并改写并注明依据（见「验收输入／预期」）。E-0274 勘正候选写入 `e0303.md`
  消费注记（不改 e0274.md）；刀①注记里「对局实体路径不接本表」一句同处补了勘误。
- **新套件 `menu_texanim_e0303`：6 passed／0 failed**——L 节 15 条（`MainMenu3d` TXAN0／TXAN1、`_exp` TXAN0 各 5 个时刻的
  12 浮点矩阵＋四角 UV 作用）直调采样核与经装载链（`build_menu`→`uv_matrix`）两路逐值相同（rel/abs 1e-5）；K 节 3 层
  （纹理动画号／UV 集号／TEXS 旗标）与 F 节 3 条 KTAT 键逐值对账；`MainMenu3d` 几何集 27、`_exp` 几何集 14 等的顶点 UV＝
  UVAS[0] 实值、`uv_slot_rejected`=0、趟面每几何集一趟且 `uv_a`=0；合成条件 7 例；边界守卫；WARP＝无骨架／有骨架两路逐帧
  UV 平移（t<500 红、t≥500 绿、时刻回退再红，回读中心像素）。
- **触及域回归**（一条命令、`--no-fail-fast`）：刀①清单＋`menu_texanim_e0303`＋`render_game_frame` ⇒ **25 块 812 passed／
  0 failed／0 ignored**，EXIT=0（`k2-reg-3.log`，15:54:33–15:55:30）；日志内零 `skip-with-reason`、零 `SKIP_ENV`。
- `cargo check --workspace --all-targets`：EXIT=0（`k2-check-2.log`）；`cargo check -p war3 --features "win32 fontraster" --bins`：
  EXIT=0（`k2-bins-2.log`）；触及文件零 warning。rustfmt：`texanim.rs`／`layer_anim.rs`／`anima.rs`／`model.rs`／`model3d.rs`／
  `assemble.rs`／`menu_texanim_e0303.rs`／`menu_layer_flipbook_e0303.rs` `--check` 过；`drawpass.rs`（1 处）／`drawpass_e0274.rs`
  （1 处）／`model_mesh_segments_e0285.rs`（5 处）的不过行全在 HEAD 既有行，本刀改动行格式干净，未整文件格式化。
- **装配日志（headless）**：与刀①后逐行相同——`MODEL3D-BG ok … tex=42 tex_fail=0 … flipbook=on flip_tex=30`；相对开工基线
  仍只有三条 `MODEL3D-*` 行不同（`headless-diff-k2.txt`）。

### 刀③ 看板四臂＋旗标位 0x40＋参考向量（2026-11-28 16:00–16:36）

- **验收先行**：`crates/war3/tests/anima_billboard_e0302.rs` 先于行为码写毕；预期值直接解析在档摘要（`e0302-billboard-emu.txt`
  J／K 节、`e0302-billboard-chain.txt` C／D 节、新摘要 `e0302-billboard-fixed.txt` B–E 节），不手抄。
- **固定向量探针**（任务书许可的新文件，不改已登记探针与摘要）：`evidence/parsers/probe_e0302_billboard_fixed.py` v1
  （sha256 `04dfddee…397ec1`）→ `evidence/summaries/e0302-billboard-fixed.txt`（**7/7**，sha256 `091a07f7…5ceb2`，双跑同哈希）。
  模型原样复用 `probe_e0302_billboard_emu.py`，每条固定向量与引擎真实字节执行对拍：B 节 `FUN_6f77e210` 单步 4 条、
  C 节 `FUN_6f77fb40` 单步 7 条（起始矩阵三行长度互异）、D 节行走器全程·单节点骨 32 条、E 节行走器全程·父子两层 8 条。
  顺带按 asm 直读钉了行走器序（`FUN_6f77e290`：`fb40` → 先递归子节点 → 子走完才 `db20` → 退层）：子以父的 `fb40` 终值为基，
  `T(−P)` 与 0x40 修正只进本节点层的调色板。
- **契约 10 文字的一处读法差**：`b450` 是矩阵积 `{根单位行}·D`——行 i 的 j 分量＝normalize(根行)_i[j]×|栈顶行 j|；契约文字
  「normalize(根行)_i×|当前行_i|」在根行非轴对齐时与之不同（B2／B3 固定向量可区分）。按执行读数落码；菜单路径根矩阵恒等、
  两种读法重合。已作勘正候选写入 `e0302.md` 消费注记。
- **落码**：`render/anima/billboard.rs`（新：`Facing`／`reference_vector`／`billboard_arm`／`lock_z_fix`／`Row34` 互转）、
  `render/anima/sampler.rs`（`node_step` 拆三施加体、`Skeleton::evaluate_facing`、`Skeleton::bone_palette_band`、`node_flags`／
  `node_name`；`evaluate_in_sequence` 与 `build_bone_palette_band` 保留为不带看板的形）、`render/model3d.rs`（`facing` 状态＋
  `set_facing`；菜单路径求值与调色板改走带 `facing` 的入口，对局实体路径 `render_animated`→`Skeleton::evaluate` 不动）、
  `menuflow/window.rs`（背景每帧交入相机对；相机段注记按事实㉑㉒更正）。
- **新套件 `anima_billboard_e0302`：8 passed／0 failed**——J 节六条；固定向量 B 4／C 7／D 32／E 8 逐值相同（rel/abs 1e-5）；
  chain C 节三条样例（eye／target 按 4 位有效数字打印 ⇒ 输入带舍入，按舍入区间核对；公式逐值另对固定向量 `C_REF`，1e-6）＋
  D 节 (0,0,−1)；语料接线面（`MainMenu3D_exp`：K 节节点名／id／父／旗标对合、`evaluate_facing` 相对 `evaluate_in_sequence`
  只变 6 个看板节点的世界矩阵与 gs7 的调色板条目、其余逐位相同；`MainMenu3d`：世界矩阵逐位相同、只 gs19 条目经 0x40 修正
  ＝3×3 单位、平移 −10·c）；WARP（Billboarded 骨＋相机参考向量 ⇒ 朝向相机；缺省参考向量／无位组 ⇒ 侧棱）。
- **触及域回归**（一条命令、`--no-fail-fast`）：刀②清单＋新套件 ⇒ **26 块 820 passed／0 failed／0 ignored**，EXIT=0
  （`k3-reg-2.log`，16:33:34–16:34:37）；日志内零 `skip-with-reason`、零 `SKIP_ENV`。
- `cargo check --workspace --all-targets`：EXIT=0（`k3-check-1.log`）；`cargo check -p war3 --features "win32 fontraster" --bins`：
  EXIT=0（`k3-bins-1.log`）；触及文件零 warning。rustfmt：`anima.rs`（含 `billboard.rs`／`sampler.rs`／`texanim.rs`）、
  `model3d.rs`、`window.rs`、`anima_billboard_e0302.rs` `--check` 过。
- **装配日志（headless）**：与刀②后逐行相同（`headless-diff-k3.txt` 空——装配日志不打印姿态）。

### 刀④ KMTA 层 alpha（2026-11-28 16:38–16:46）

- **验收先行**：`crates/war3/tests/menu_layer_alpha_e0303.rs` 先于行为码写毕；预期值直接解析在档摘要
  （`e0303-kmta-emu.txt` D／G 节），不手抄。
- **落码**：`model/layer_tracks.rs`（层子块分派增 `KMTA`→`MaterialLayer::alpha_track`，与 KMTF 同一遍扫描）、
  `render/layer_anim.rs`（逐部件层 alpha 源＋`layer_alpha`：`sample_scalar` 返 `None` 不写、否则 `visibility_byte`）、
  `render/model3d.rs`（渲染器层字节改状态 `layer_bytes`，`animate` 的 GEOA 门循环里逐部件采样，层字节或 GEOA 字节变了才写
  部件 alpha）；`MaterialLayer` 字面量构造点全仓跟（`terrain_cliff_model` 两处、七个测试文件，仅加字段）。
- **新套件 `menu_layer_alpha_e0303`：4 passed／0 failed**——Logo 两档解析（lt3×7、键与切线＝摘要 D 节／事实㉓）＋G 节 12 条
  帧字节逐值相同（0／75／165／228／254／255）；合成例（阶跃、域内无键取缺省 255、钳位、零键轨／无轨不写、线性、全局轨）；
  WARP（α 混合层逐帧层字节写入，无骨架／有骨架两路，时刻回退再现）。
- **触及域回归**（一条命令、`--no-fail-fast`）：刀③清单＋新套件 ⇒ **27 块 824 passed／0 failed／0 ignored**，EXIT=0
  （`k4-reg-1.log`，16:43:52–16:45:02）；日志内零 `skip-with-reason`、零 `SKIP_ENV`。
- `cargo check --workspace --all-targets`：EXIT=0（`k4-check-1.log`）；`cargo check -p war3 --features "win32 fontraster" --bins`：
  EXIT=0（`k4-bins-1.log`）；触及文件零 warning。rustfmt：`model.rs`（含 `layer_tracks.rs`）、`layer_anim.rs`、`model3d.rs`、
  `terrain_cliff_model.rs` 与八个测试文件 `--check` 过（`model_mesh_segments_e0285.rs`／`anima_seqclock_e0302.rs` 只加了字段行，
  前者 HEAD 既有 5 处不过未整文件格式化）。
- **装配日志（headless）**：与刀②后逐行相同（`headless-diff-k4.txt` 空）。Logo 像素面仍 `LOGO-EMIT-SKIP`——本刀对现行菜单
  画面零影响（语料带 KMTA 的层只在 Logo 两档）。

- **收班全量门**：见下「收班全量门（正式验证数）」——test EXIT=0（302 块 3079/0/0）、build EXIT=0。

## 落码后同口径读数与新预览包（第 54 轮口径；只做确定性数值统计）

- 口径出处＝第 58 轮任务记录同节（脚本 `.local/menu-readout54-20261126/readout54.py` 逐字节未改，sha256 `0027e9bf429eae86…e4e56e`；
  取帧封装＝第 58 轮脚本改输出目录的副本 `.local/menu-consume-anim-20261128/captureM2.sh`／`capture-offsetM2.sh`，原脚本未动；命令行同
  第 39/40 轮：`--datadir … --dump-frame <前缀> --frames 5`，余皆缺省，窗口 800×600）。
- 预览包（HEAD `a0fe6bdf`＝末刀已提交、`crates/` 无在途改动 ⇒ 主目录出包）：`war3rs.ps1 package-milestone` run1 **EXIT=1**（与旧基线
  哈希不一致，预期；war3 lib release 重编 25.6s）→ run2 **EXIT=0** `REPRO … result=match`（0 行 Compiling＝空比对，不构成实质可复现验证）；
  `dist/menu-preview/menu_preview.exe` 9,534,976B，sha256 `a1f7af6928ccb1f86e08d6d52f683766fab4daba9b5f5ae6f14122f6e3bb76de`，manifest
  `source-commit=a0fe6bdfc247e3e2800115ac7c5f2e8061a9952b`、`features=render, fontraster, win32`、`build-profile=release`；dist 产物与
  `target/release/menu_preview.exe` 哈希一致。副本 `readout/pkgM2-a0fe6bdf.exe`；日志 `pkg-run{1,2}.log`。
- 对照＝第 58 轮包的帧 `.local/menu-consume58-20261127/readout/post58{1..10}.s2`、`post58o50000{1,2}.s2`、`post58o667{1,2}.s2` 与读数
  `readout58*.txt`；原版参考值取台账在档。
- 取帧：新包 10 跑 EXIT=0×10；`WINDOW ok 800x600 … Intel(R) Arc(TM) 130T GPU … surface=Bgra8Unorm alpha-mode=Opaque`、
  `SUBMIT-AUDIT screen=2 quads=165 textures=9 runs=27 draws=1`、`DUMP-CAM t=0.0ms eye=(4204.58,506.31,414.76) at=(-1802.13,349.02,940.46)
  fov=1.04656 near=331.0` 十跑全同且与对照同；**帧文件 10/10 逐位相同**（sha256 `a41639ef432311e6628fa0c5b96ae5534815b2cd2533d1db56d170c0b3d5671b`）。
  `--time-offset 50000`／`667` 各 2 跑，各自逐位相同（`1a62341b…f3bf40`／`0ed9b0da…a1aeb4`；`DUMP-CAM t=16667.0ms`／`667.0ms`）。运行日志相对
  第 58 轮包只差 `MODEL3D-*` 三行（`tex=42 flipbook=on flip_tex=30`，`tex_fail=0`）。
- 读数表（真 RGB 序；`readout/readoutM2.txt`、`readoutM2-offset.txt`、`cells4x3-M2-vs-58-{t0,o50000,o667}.txt`〔本窗自产 4×3 宏格统计脚本
  `cells4x3.py`：逐格 luma601／均 RGB／bright／像素差〕）：

| 读数 | **新包 HEAD a0fe6bdf**（10 帧） | 对照：第 58 轮包帧（3427e040） | 原版参考图（台账在档） |
|---|---|---|---|
| 上带 y0–200 三格 luma601 | 88.8 / 95.6 / 71.9 | 88.8 / 95.6 / 71.9 | 135.3 / 173.4 / 140.9 |
| 中行首格 RGB | (89.8, 97.2, 111.3) | (89.8, 97.2, 111.3) | (153, 153, 176) |
| 全帧均 RGB | **(74.1, 81.0, 97.0)** | (83.5, 88.9, 103.2) | (102.5, 106.8, 126.8) |
| bright（601>140，纵横各隔 1） | **18,065** | 25,118 | 238,508 |
| （附）按钮列 x529–785 全高 luma | 61.3 | 63.5 | 53.3 |
| （附）按钮列三行分带 r0/r1/r2 | 61.4 / 43.6 / **78.9** | 61.4 / 43.6 / 85.4 | 78.6 / 35.4 / 45.9 |
| （附）alpha==0 像素数 | 0 | 0 | — |
| （附）组内两两逐像素差 | 0.00%（45 对） | 0.00% | — |

- 变化方向（对参考的差距＝参考/我方）：

| 读数 | 变化 | 对参考的差距：前 → 后 | 方向 |
|---|---|---|---|
| 上带 c0/c1/c2、中行首格 | 0（上带、中带 8 个宏格逐位同对照） | 1.52× / 1.81× / 1.96×；1.70/1.57/1.58× | 不变 |
| 全帧均 R/G/B | −11.3% / −8.9% / −6.0% | 1.23/1.20/1.23× → **1.38/1.32/1.31×** | 背离 |
| **bright** | **−28.1%**（25,118 → 18,065） | 面占比 **2.02× → 2.81×**（原始计数比 9.50×→13.20×——参考图 1999×1125 的采样数是我方 800×600 的 4.69 倍，计数比含分辨率因子、不代表面占比差距；参考 42.4%、我方 20.9%→15.1%） | 背离 |
| 按钮列 r2 luma | −7.6%（85.4 → 78.9） | 我方/参考 1.86× → 1.72× | 靠拢 |

- 宏格差（4×3，对照→新包，首帧）：像素差 37,775/480,000（7.87%），**全部在底带四格**——bright c0 −1203（5033→3830）、c1 −3282
  （5078→1796）、c2 −2471（4933→2462）、c3 −97（2791→2694）；底带 luma 115.83→99.69、126.58→80.58、121.50→87.18、85.16→83.75；
  上带四格、中带四格逐位相同。
- `--time-offset` 对照（各 2 跑）：50000 相位（t=16667ms）——上带 88.8/95.6/71.9→**78.3/86.8/60.4**；中行首格 (94.1,102.0,117.1)→
  (101.7,109.9,124.7)；全帧均 (86.9,92.5,107.2)→(76.0,83.1,99.6)〔对参考 1.18/1.16/1.18×→1.35/1.29/1.27×〕；bright 26,860→20,539
  〔面占比 22.4%→17.1%，差 1.89×→2.48×〕；像素差 62.94%（12 格皆有，>8 差 57.72%）。667 相位（角层 Death 播完）——上带→86.7/95.2/72.1；
  中行首格 (94.0,101.9,117.0)；全帧均 (86.9,92.6,107.2)→(77.0,84.2,100.6)〔→1.33/1.27/1.26×〕；bright 27,045→19,472〔−28.0%；面占比
  22.5%→16.2%，差 1.88×→2.61×〕；像素差 57.42%。
- **判读（按数字如实）**：五项落码后，首帧全帧均与 bright **低于**第 58 轮包、离参考更远（第 58 轮为靠拢）；首帧变化全在底带四格；
  稳态相位两包差异遍布各宏格。残差（全帧约 1.3–1.4×、bright 面占比约 2.5–2.8×、上带与中行首格不变）无归因证据；本窗按任务书
  不解释读数、不做视觉判读、不调参。是否原版同相位应有须由原版同相位、同宽高比机械对拍裁定（他机／用户手动）。
- **报用户**：2026-11-28 16:50 已在会话中即时报告（预览包路径、运行命令 `dist/menu-preview/menu_preview.exe --datadir
  testdata/WarcraftIIIFrozenThrone`、读数表、相对第 58 轮包的变化）；用户对新包的目测回执未到。
- 产物：`.local/menu-consume-anim-20261128/readout/`（帧 `postM2{1..10}.s2`、`postM2o50000{1,2}.s2`、`postM2o667{1,2}.s2`＋`.log/.meta/.exit`、
  读数、包副本与 manifest）。

## 收班全量门（正式验证数）

- 主目录执行（HEAD=`a0fe6bdf`＝末刀已提交；`crates/` 无在途改动；无他窗在途改动 ⇒ 不用隔离树），`.local/menu-consume-anim-20261128/gate.sh`
  （=第 58 轮 gate.sh 改输出目录；工具链环境显式导出不带点值）。16:52:09–16:58:03。
- 预热 `cargo test --workspace --no-run`：1 轮即 rc=0（无 LNK1104；16:52:09–16:53:28）。
- `./war3rs.ps1 test`：**EXIT=0，302 块 3079 passed／0 failed／0 ignored**（`gate-test.log`；日志内零 `skip-with`、零 `SKIP_ENV`）。
  含新套件 `menu_layer_flipbook_e0303` 9/0、`menu_texanim_e0303` 6/0、`anima_billboard_e0302` 8/0、`menu_layer_alpha_e0303` 4/0、
  `evidence_index_format` 5/5、`anima_sampler_e0302` 14/0。
- `./war3rs.ps1 build`：**EXIT=0**（release 40.09s；`gate-build.log`）。
- 基线对照（任务书给数＝代码面 `3427e040`：301 块 3052/0/0）：本窗以同一数法（日志内 `test result:` 行）数第 58 轮门日志
  `.local/menu-consume58-20261127/gate-test.log`＝298 块 3052/0/0（其记录口径写 301 块——数法不同，passed 数相同）；本轮 302 块
  3079/0/0，差＝本窗四个新套件（+4 块、+27 passed），其余套件 passed 数不变。

## 坑实录

- **会话 shell 的工具链环境变量是旧的带点路径**（`CARGO_HOME=D:\c-migrated\.cargo`、`RUSTUP_HOME=D:\c-migrated\.rustup`；注册表
  HKCU 已是不带点的新值，本会话宿主进程继承的是切换前的旧值）。首次 `cargo check` 只补了 PATH、没按公共纪律显式设这两个变量
  ⇒ rustup 代理对带点 `.rustup` 里 11-26 遗留的半装工具链（141MB 残骸）触发「恢复安装」（删其旧组件、开始下载新版），卡在网络上
  10 分钟后被我中止。核实：不带点的正式工具链当日零文件被改、完好；被动的是带点旧目录里的残骸（rustup 自己报 partially installed）。
  处置：此后每条 cargo 命令经 `.local/…/cargo.sh` 显式导出 `CARGO_HOME=/d/c-migrated/cargo RUSTUP_HOME=/d/c-migrated/rustup`；
  带点目录在仓外且属用户已清理的旧环境，本窗不擅自删，收尾报告点名。
- **「解析失败＝skip-with-reason 早退」让新套件空转通过**：`layer_tracks.rs` 首版读完 KMTF tag 后游标没前移 4 字节，
  `MainMenu3D_exp.mdx` 解析报错；本窗语料加载函数沿用了 58 轮套件的惯例（解析失败打印 skip 后返回 None），于是 K／K3／L／
  解码链四条语料向量测试**全绿空转**，WARP 与合成例照常过。真 bug 由回归清单里的 `menuflow::tests::assemble_builds_supported_
  screen_domain`（背景模型装载）与 `game_client_menu`（`MODEL3D-BG ok` 行）抓出。修法：bug 修正＋本窗测试的语料加载改成
  「只有 MPQ 缺席才 skip，开档／提取／解析失败硬红」＋回归日志里 `grep -c skip-with` 须为 0。教训：带 skip 的语料测试，
  首轮全绿时要先确认它真的跑了。
- `git ls-files --eol` 的 i/ 列要复核：开工首查时 `e0303.md` 报 `i/lf`，追加认领块后复核报 `i/crlf`，`git show HEAD:` 字节计数
  ＝纯 CRLF（与记忆条 `war3rs-wstage-eol-guard-20261124` 所列一致）。判行尾以字节计数为准；我的追加工具 v1 把分隔符恒写成
  裸 LF，拼出了混合行尾，v2 改为按基点／盘面自身形态拼接（`.local/…/append_doc.py`）。
- rustfmt 对 `render/mod.rs` 会递归整棵 render 模块（记忆条有先例）；MSYS 的 `sed`／`cat -A` 会吞 CR，看行尾别信它们。
- heredoc 里做含反斜杠的字面量替换被吃转义（老坑再犯一次）：`"Textures\\\\red.blp"` 的批改把 `\r`、`\t` 写成了真转义；
  含转义的内容一律 Edit／Write。
- **刀①把「只接菜单路径」写成了「所有构造都接」**：`LayerAnimTable::build` 挂在 `ModelMesh::build` 上，而对局实体路径
  （`entity_render`／`game_frame`）与菜单装配用的是同一个构造函数；自己的证据契约里写着「对局路径不接」，e0303.md 刀①注记
  也这么写了，代码却不是。刀②写 TXAN 接线时复核 `animate` 的调用方才发现。教训：契约里每一条「不接／不变」都要在代码里
  找到对应的**门**（专用构造或显式旗标），没有门的边界只是注释。
- **摘要里的「样例」行按 4 位有效数字打印**（`e0302-billboard-chain.txt` C 节 eye／target）：拿打印值按 1e-5 复算对不上引擎读数
  （第一分量差 0.003——差值向量模长约 2.2、输入舍入 0.005 量级即放大到此）。处置：按打印舍入区间核对（每输入取 `%.4g` 末位一半作
  半步长、传播到 `v` 与 `|v|` 的区间），公式的逐值对拍另走固定向量（9 位有效数字的 EYE／TGT／C_REF）。
- **循环里取 rustfmt 退出码取错**：`rustfmt --check …; echo "$(basename $f) rc=$?"` 打印的是 `basename` 的退出码（命令替换先跑），
  一轮全显示 rc=0。取退出码须紧跟命令 `rc=$?`，别和命令替换写在同一条 echo 里。
- Python 的 bytes 字面量只能含 ASCII（`b'…→…'` 直接 SyntaxError）；含非 ASCII 的串用 `'…'.encode('utf-8')`。带反斜杠的内容一律走
  Write／Edit 工具或脚本文件，不走 heredoc（老坑：`'\\'` 被吃成 `'\'`）。
- 在档文档的 CRLF blob（`e0303.md`、`model3d.rs`）就地改写：`.local/…/edit_doc.py`（HEAD 路与工作树路各按自身行尾形态替换、两路结果
  须字节相同，产出 blob 文件走 `路径=blob文件`）；追加用 `append_doc.py` v2。
- 手读 asm 自摆乌龙一次：读 `FUN_6f780270` 的线型分派时把 `sub eax,2 / je` 的分支错配成「2↔3 对调」，逐条重走
  `dec eax; je`／`sub eax,2; je` 的落点后确认是无对调（0→0、1→1、2→2、3→3、≥4→2），探针执行读数同此。

## 追刀⑤ CJK 接管的像素面修正（用户 2026-11-28 回执「中文文字还是方块」）

### 回执与根因

- 回执：用户目测重编包（`2209f66a…`）约 21 秒后报「中文文字还是方块」（主菜单停屏、无点击；日志无报错、`CJK-FACE ok`、
  `font-hooked=8`）。
- 根因（代码与 `git blame` 为据，非观感推断）：`render/atlas.rs::AtlasGlyphProvider::slot_of` 的图集 miss 支——
  `let mut cache = self.cache.borrow_mut(); atlas.ensure_glyph(&mut cache, size, ch)`——
  (a) 传的是**主 face**（FRIZQT）缓存：`GlyphAtlas::ensure_glyph` 内按 `cache.get_or_render(size, ch)` 栅格，汉字在 FRIZQT 取到的是
  缺字字形；(b) `ensure_glyph` 只按不带面标记的键 `glyph_cache_key(size, ch)` 登记放置，而 CJK 查面用的键带 bit31 ⇒ 带标记键永不命中，
  每次发射都走打包支（返回的是主 face 的放置）。度量（advance／轴承／宽高）取自 `cell_for(cjk)`＝dfst ⇒ 「dfst 的字宽＋FRIZQT 的缺字像素」。
  这几行属 `0984e29a3`（2026-11-13，单 face 时代）；接管提交 `61ccc79d`（2026-11-19）加了 `cjk` 形参、bit31 标记与度量路由，未动打包支。
- 既有验收为何未拦：`game_client_menu::menu_cjk_font_takeover` 只断言日志行（`CJK-FACE ok … width=`、`font-hooked=8`）；探针
  `layout_line("单人模式",16,..)` 只核 `width > 0`——度量面，不触像素。

### 证据契约（写码前定稿）

- **依据**：`docs/evidence/e0275.md`「基准裁决注记（2026-11-19 用户令『跟随本机实测行为』——刀11 消费）」——本安装运行期字体钩就字体面
  作为还原依据；机械重建＝FontRuntime 增 cjk_cache（`Fonts\dfst-m3u.ttf`）＋AtlasGlyphProvider 双 face **共享图集**（字形键 bit31
  面 tagging）＋`FaceView` 帧级路由＋接管门 `cjk_takeover`。⇒ 接管帧的中文字形**像素**须取自 dfst face（与度量同源）。
- **修复**：`slot_of` 图集 miss 支按 face 单元路由取缓存（`cell_for(cjk)`），并以带面标记的键登记放置——`GlyphAtlas` 增
  `ensure_glyph_keyed(key, cache, size, ch)`，`ensure_glyph` 保持旧签名（键＝原式）。非 CJK 路径的键与缓存都不变 ⇒ 既有向量不变。
- **测试接缝**：`AtlasGlyphProvider::face_view(cjk) -> FaceView` 公开构造（`FaceView` 本就是 pub 类型、字段私有）。
- **不动**：接管门语义、字体选择链、字形栅格（FreeType 包装带）、atlas 页尺寸与 shelf 打包、日志行格式。

### 验收（预登记；先红后绿）

- 新套件 `crates/war3/tests/font_cjk_atlas_e0275.rs`（`#[cfg(feature = "fontraster")]` 门内；真档 FRIZQT__／dfst-m3u 按 E-0105／E-0040 锚，
  语料在场时开档／提取失败硬红）：
  1. CJK 路由槽的图集像素逐像素＝dfst 位图，且≠FRIZQT 对同字的位图（先核两者确不相同、皆非空）；
  2. 槽的 dst＝dfst 度量（轴承／宽高）；
  3. 带面标记的键有放置记录；再查＝同槽，图集条目数、两缓存 miss 计数皆不增；
  4. 主 face 对同 `(size, 字)` 的槽不变（＝FRIZQT 位图），与 CJK 槽的放置记录不同键；
  5. 两 face 对同一 ASCII 字各自成槽、像素各同其 face。
- 既有套件全保持：`font_atlas_e0224`、`font_emit_e0224`、`fontraster_e0217`、`font_kern_e0234`、`font_markup_e0111`、`font_pixels_e0235`、
  `font_shadow_e0234`、`font_menusel_e0275`、`font_chain_e0236`、`font_e0105`、`game_client_menu`（fontraster 门内）。
- 落码后：重出包，同口径取帧与读数（只报数与方向），交用户目测。

### 实现范围

- `crates/war3/src/render/atlas.rs`（`slot_of` miss 支；`face_view` 构造）、`crates/war3/src/font/raster.rs`（`ensure_glyph_keyed`）、
  新套件。零 REA job、零 War3.exe 启动。

### 验证结果（只认命令实际输出；日志 `.local/menu-consume-anim-20261128/`）

- **新套件 `font_cjk_atlas_e0275` 先红后绿**：修复前 0/3（`k5-red-2.log`）——`单`@16 的 CJK 槽在图集里的像素矩形为 **(7,12)**
  ＝FRIZQT 缺字位图的尺寸，dfst 位图为 **(16,17)**（方块被拉伸进 dfst 的落位框）；带面标记的键无放置记录；ASCII `A` 的 CJK face
  槽像素≠dfst 位图。修复后 **3/3**（`k5-run-1.log`）。
- **fontraster 门内回归**（一条命令、`--no-fail-fast`；这一层此前不在默认门内）：`font_cjk_atlas_e0275` 3＋`font_atlas_e0224` 11＋
  `font_emit_e0224` 21＋`font_kern_e0234` 10＋`font_markup_e0111` 13＋`font_pixels_e0235` 3＋`font_shadow_e0234` 4＋`fontraster_e0217` 4＋
  `font_menusel_e0275` 22＋`font_chain_e0236` 15＋`font_e0105` 5＋`game_client_menu` 11（含 `menu_cjk_font_takeover`）＋
  `menu_nav_e0270_e0271` 9＋`menu_de_consume_e0277` 6 ⇒ **14 块 137 passed／0 failed／0 ignored**，EXIT=0，零 skip（`k5-feat-reg-1.log`）。
- **默认特性回归**：M2 清单（27 块）**824 passed／0 failed／0 ignored**，EXIT=0，零 skip（`k5-reg-default.log`）——改动在 `fontraster` 门内，
  默认构建不受影响。
- `cargo check --workspace --all-targets`（默认）EXIT=0；同命令加 `--features war3/fontraster` EXIT=0；
  `cargo check -p war3 --features "win32 fontraster" --bins` EXIT=0；触及文件零 warning。rustfmt：`atlas.rs`、`raster.rs`（盘面保持
  纯 CRLF）、`font_cjk_atlas_e0275.rs` `--check` 过（两源文件 HEAD 本就干净）。
- **出包**：`package-milestone` run1 `Compiling war3` → release 23.34s、EXIT=1（`double-run hash mismatch previous=2209f66a…
  current=ed7034ac…`）；run2 EXIT=0（空比对）。headless 装配日志与上一包**零差异**（`headless-diff-k5.txt` 空）——图集条目数、页数、
  `font-hooked` 等计数都不变：每个字原本也占一个图集位置，只是内容是方块；日志面看不出这次修复。
- **同口径取帧**（首帧 10/10 逐位相同 `dcb9dc20…`；offset 50000／667 各 2 跑逐位相同 `c3732eee…`／`98704857…`；`DUMP-CAM` 同前）。
  相对上一包（修复前）：
  - 首帧变化像素 **4,730／480,000（0.99%）**，外接框 x[61,719] y[137,526]，集中在按钮列（4×3 宏格 c3：992／2374／589；c0 r1 285、
    c1 r1 294、底带三格 58–103；其余四格 0）。上带三格不变（88.8／95.6／71.9）；中行首格 (89.8,97.2,111.3)→(89.7,97.2,111.2)；
    全帧均 (74.1,81.0,97.0)→**(73.9,80.9,97.0)**；bright 18,065→**18,073**；按钮列全高 luma 61.3→**61.0**（r0 61.4→61.1、r1 43.6→43.0、
    r2 78.9→78.8）。
  - offset 50000：变化像素 4,732（0.99%）；全帧均 (76.0,83.1,99.6)→(75.8,82.9,99.6)；bright 20,539→20,547；按钮列全高 64.1→63.7。
    offset 667：全帧均 (77.0,84.2,100.6)→(76.9,84.1,100.7)；bright 19,472→19,480；按钮列全高 63.9→63.6。
- 辅助特征（自产 `period.py`；只作旁证、不作结论依据）：按钮标签墨迹横移 13 px（一个字宽）的重合度最大值，修复前四个标签 21–38%
  → 修复后 13–21%——「同一形状逐字重复」的结构减弱。另：我最初设计的「部分填充行占比」特征经核对不具判别力（修复前取值即不符
  合对空心方块的预想），弃用、不报。
- 结论以像素级验收（新套件）为准；画面是否已是汉字，须用户目测。

## 追刀⑥ 提交带归属与刷新序（用户 2026-11-28 回执「天空把水面罩住了了」）

### 回执与数据判定（确定性数值；不凭观感归因）

- 产品绘制序（代码事实）：`Model3dRenderer::render` 按**部件（几何集）登记序**逐件画；菜单部件深度态＝E-0303 契约 8——
  非加色无 shading 位件 `DepthFunc=ALWAYS`＋`DepthMask` 关 ⇒ 重叠处后画件必然覆盖先画件。
- 消融取帧（自产 `menu_preview`，`WAR3_EXP_PART` 白／黑名单；角层压掉 `WAR3_EXP_PART_TL/TR=999`，UI 四边形照画；
  脚本 `.local/menu-consume-anim-20261128/abl.sh`、`ablan.py`，帧与读数 `readout/abl/`、`readout/ablan-*.txt`；首帧 t=0 逐位确定）。
  当前包 `ed7034ac…`：
  - 水面（部件 2，`ocean_h` 翻页）自身画到 **140,873 px**（行 411–599）；最终帧留存 **39,470 px**（28%）——`!2` 消融帧与全帧
    只差这 39,470 px；行 **411–489 水面零留存**，水面自行 490 起才露出。
  - 水面×天穹（部件 14，`SKY2`）都画到的像素 **63,973**：最终留存＝天穹 **30,784**／其他后画件 **33,189**／水面 **0**。
    天穹自身足迹 341,886 px（71.3%，行 0–496）。
- CPU 光栅（产品求值链、同相机 MVP、近面裁剪；临时测试件，不入库）：水面足迹 149,652 px、被后画件盖 105,746 px；两两重叠
  （先画 a、后画 b）a=2 b=14 **54,576**、a=2 b=16 30,012、a=2 b=3 27,252、a=2 b=4 27,160、a=14 b=16 50,766、
  a=6 b=14 35,885、a=7 b=14 21,516（6／7＝加色件先画、被天穹覆写）。
- 旧包同法：第 58 轮包（`pkg58-3427e040.exe`，本窗四刀之前）足迹 140,920／留存 39,502／天穹留存 274,394——**覆盖在本窗之前
  已存在**；该几何集当时贴静态 0 号贴图 `Iceberg_New`（单画均 RGB (139.6,156.0,166.1)），刀①换上翻页贴图（(20.1,55.8,87.1)）
  后才显形为「天空盖住水面」。再往前：第 53 轮包 `pkg54-89722cbd.exe`（契约 8 落码）该几何集留存 **25／35,755**；
  第 44 轮包 `ctrl-dist-ef81d3f8.exe`（深度测试管线）**4,034／35,755** ⇒ **覆盖自第 53 轮起**（落了「ALWAYS＋不写深度」，
  没落配套的排序绘制路）。

### 证据复读（查库；零 REA job，raw 在库）

- E-0274 事实④＋E-0303 事实⑲（raw `out-20261118102644-e0274d-submit-sort-zb0y.json`／`out-20261118100813-e0276a3-palsrc-full-o82w.json`／
  `out-20261117115916-e0265m-walkers-7zkb.json`／`out-20261118103414-e0276i-poseeval-ckvm.json` 复读）：
  1. 提交体 `FUN_6f1375c0`：子项门 `[child+0x10]==0 ∧ 色基 alpha 字节≠0` → 门体 `FUN_6f1387e0`＝取首层材质、逐趟找**首个帧字节≠0
     的趟**，返 `[槽条目+0x18]（fmt）< 2`；返 0（fmt≥2）→ 距离带（`FUN_6f137af0`，整件一条）；否则 → 逐趟带（每可见趟一条）。
  2. 刷新 `FUN_6f139800`：`FUN_6f13a9b0 → FUN_6f1380a0（逐趟带 walker）→ FUN_6f138210（距离带 walker）→ FUN_6f13a9b0 → 计数清零`
     ⇒ **同一次刷新里 fmt<2 的件全部画完，才画 fmt≥2 的件**。
  3. 逐趟带 walker `FUN_6f1380a0`：指针表 `qsort(FUN_6f1378b0→FUN_6f137d50)`；比较器（单可见趟件组）＝**槽条目 +0x10 纹理对象指针
     升序** → 槽条目 +4 起 0x14 字节逐字节 → `[child+0xc]` 渲染对象指针升序；走查时相邻记录槽条目相同则不重发材质态
     （排序目的＝合批）。距离带 walker：`qsort(FUN_6f1378d0)`＝键 `[渲染对象+0x120]` 升序 → 视距²升序。
  4. 翻页换贴图体 `FUN_6f12ede0`：逐帧写槽条目 +0x1c 句柄与 **+0x10 纹理对象** ⇒ 含 KMTF 的件在逐趟带里的排序键逐帧在 30 个
     纹理对象间切换。
- 运行期对合（在档）：第 49 轮 MM 相位逐趟带计数 **13**＝`_exp` 的 fmt<2 件数；加色 5 件不在该带。
- E-0303 事实⑭原文：「菜单背景深度测试语义＝ALWAYS＋排序路（q1 逐趟排序）自洽」——第 53 轮只落了前半。

### 证据契约（写码前定稿）

- **闭合①带归属**：部件设备混合档 fmt（＝M(层 filter_mode)，契约 4）<2 → 逐趟带；≥2 → 距离带。
- **闭合②刷新序**：先画逐趟带全部件，再画距离带全部件。
- **门**：只给主菜单背景模型渲染器开启（运行期实证该模型走提交带；角层模型的带路径未证、对局实体路径不走）。
- **不落（证据不闭合，如实登记）**：
  - 逐趟带**带内序**：比较器主键＝纹理对象指针（运行期堆地址，静态不可得）⇒ 带内保持登记序（几何集序）。
    **天穹与水面谁先画正落在这一项**——用户回执所指现象不会被本刀改变。
  - 距离带带内序：键 `[渲染对象+0x120]` 产品未承载 ⇒ 保持登记序；语料域内距离带全是档 3 加色件、深度态恒过 ⇒ 绘制可交换，
    对结果无影响。

### 验收（预登记；先红后绿）

- 新套件 `crates/war3/tests/menu_queue_bands_e0303.rs`：
  1. 纯函数 `drawpass::submit_band(fmt)`：0/1 → 逐趟带，2/3/4 → 距离带；
  2. 语料锚：`MainMenu3D_exp` 经 `ModelMesh::build_menu` 的逐趟带件＝[0,1,2,3,4,5,9,10,11,14,15,16,17]（13 件＝第 49 轮运行期计数）、
     距离带件＝[6,7,8,12,13]；
  3. 纯函数绘制序 `drawpass::draw_order_bands`：给定档表与隐藏表，开启＝逐趟带件（登记序）接距离带件（登记序）；关闭＝登记序；
  4. WARP 接线：合成模型几何集 0＝加色（filter 3）、几何集 1＝不透明（filter 0）——缺省渲染器中心像素＝不透明色（加色件被
    后画的不透明件整片盖掉）；`set_queue_bands(true)` 后＝不透明色＋加色贡献；
  5. 守卫：几何集 0＝不透明、1＝加色时带序开关不改变结果；构造缺省 `queue_bands()==false`。
- 既有套件保持：`drawpass_e0274`、`render_frame3d`、`menu_texanim_e0303`、`menu_layer_flipbook_e0303`、`menu_layer_alpha_e0303`、
  `menu_bg_material_table_e0303`、`model_mesh_segments_e0285`、`game_client_menu`（fontraster 门内）。
### 实现范围

- `crates/war3/src/render/drawpass.rs`：`SubmitBand`／`submit_band(fmt)`／`draw_order_bands(档表, 隐藏表, 开关)`；
  `q1_compare` 按 raw 复读勘正（纹理对象指针先于逐字节比较、非 bit1 组终判渲染对象指针；单测 `q1_ordering` 旧三例保持、新增四例）。
- `crates/war3/src/render/model3d.rs`：`queue_bands` 字段（构造缺省关）、`set_queue_bands`／`queue_bands`、`render` 经
  `draw_order_bands` 取绘制序（GEOA 门与诊断钩子只管「画不画」，并进同一张隐藏表）。
- `crates/war3/src/menuflow/window.rs`：只给主菜单背景模型渲染器 `set_queue_bands(true)`（角层渲染器不动）。
- 新套件 `crates/war3/tests/menu_queue_bands_e0303.rs`。零 REA job、零 War3.exe 启动。

### 验证结果（只认命令实际输出；日志 `.local/menu-consume-anim-20261128/`）

- **新套件先红后绿**：接线前 `k6-red-3.log` **4 passed／1 failed**——失败项＝预登记的接线断言「带序开启：中心 [64, 0, 0] 应含加色
  贡献 200」（登记序下加色件被后画的不透明件整片盖掉）；缺省断言（中心＝不透明色）与纯函数三项、守卫项在接线前即绿。接线后
  `k6-run-1.log` **5/5**。（前两次红 `k6-red-1/2.log` 是测试自身接线错：合成模型未设 `textures` 致载荷槽为空、守卫例误断言
  「两条贴图路径」——改测试，未动行为码。）
- **默认特性回归**（一条命令、`--no-fail-fast`）：lib 657＋`anima_billboard_e0302` 8＋`anima_seqclock_e0302` 14＋`drawpass_e0274` 5＋
  `menu_bg_material_table_e0303` 3＋`menu_layer_alpha_e0303` 4＋`menu_layer_flipbook_e0303` 9＋`menu_queue_bands_e0303` 5＋
  `menu_texanim_e0303` 6＋`model_coverage_audit` 3＋`model_mesh_segments_e0285` 10＋`render_e0295` 10＋`render_frame3d` 9 ⇒
  **13 块 743 passed／0 failed／0 ignored**，EXIT=0，零 skip（`k6-reg-default.log`）。聚焦口径，全量门未跑。
- **fontraster 门内**（`window.rs` 触及菜单窗口）：`game_client_menu` 11＋`game_client_menu_mouse` 9＋`menu_nav_e0270_e0271` 9＋
  `preview_runtime_e0008_e0094` 7 ⇒ **4 块 36 passed／0 failed／0 ignored**，EXIT=0，零 skip（`k6-feat-menu-1.log`）。
- `cargo check --workspace --all-targets`（默认）EXIT=0；同命令加 `--features war3/fontraster` EXIT=0；
  `cargo check -p war3 --features "win32 fontraster" --bins` EXIT=0；触及文件零 warning。
- rustfmt：四个文件 `--check` 过。**坑**：这次 `rustfmt`（1.11）把 `drawpass.rs`／`model3d.rs` 的盘面行尾从 CRLF 改成了 LF
  （`model3d.rs` 的 HEAD blob 是纯 CRLF，直接提交会整文件翻行尾）——提交前按字节把 `\n` 还原成 `\r\n`，
  `git diff --stat` 回到 48／107 行。

### 落码后出包与同口径读数（第 54 轮口径；只做确定性数值统计）

- **出包**：`package-milestone` run1 `Compiling war3` → release 21.62s、EXIT=1（`double-run hash mismatch previous=ed7034ac…
  current=697a1ad7…`）；run2 EXIT=0（`REPRO … result=match`）。`dist/menu-preview/menu_preview.exe` 9,536,000B，sha256
  `697a1ad73c2915b7153beed9616aab6cf8e327932d3f5510088b21bacbf28173`，manifest `source-commit=eb946421…`。headless 装配日志
  （`--prefs-store memory`，与上一包同参）零差异（`headless-diff-k6.txt` 空）。副本 `readout/pkgK6-eb946421.exe`。
- **同口径取帧**：首帧 10/10 逐位相同（`8cf77f82…`）；offset 50000／667 各 2 跑逐位相同（`df0ca6ce…`／`fabfb1f5…`）。
  相对上一包 `ed7034ac…`（`readout/readout-K6-vs-prev.txt`、`cells4x3-K6-vs-prev-{t0,o50000,o667}.txt`）：
  - 首帧：上带 88.8／95.6／71.9→**88.9／98.1／72.2**；中行首格 (89.7,97.2,111.2) 不变；全帧均 (73.9,80.9,97.0)→**(74.1,81.1,98.8)**
    〔对参考 (102.5,106.8,126.8) 差距 1.39／1.32／1.31×→1.38／1.32／1.28×〕；bright 18,073→**18,261**〔面占比 15.1%→15.2%，
    对参考 42.4% 差距 2.81×→2.79×〕；alpha==0 像素 0。
  - 变化像素 51,800／480,000（10.79%；>8 差 18,251）：宏格 c1 r0 24,949（luma 95.6→98.1、B 111.5→123.5、bright 951→1045）、
    c1 r1 21,533（luma 84.0→85.3、B 100.4→109.5）、c2 r0 3,846、c0 r0 1,078（>8 差 0）、c0 r1 48、c2 r1 346；
    **底带四格与 c3 r0／r1 为 0**。
  - offset 50000：变化 60,222（12.55%），全帧均 (75.8,82.9,99.6)→(76.0,83.1,101.6)，bright 20,547→20,745；
    offset 667：65,423（13.63%），(76.9,84.1,100.7)→(77.0,84.3,102.8)，19,480→19,679。
- **消融复测**（`readout/ablan-K6.txt`、`additive-owners-K5-vs-K6.txt`）：「全不画」帧与 18 张逐部件单画帧同上一包**逐位相同**
  （部件自身的画法未变）；三件加色件的最终帧贡献 **0／0／0 → 42,849／11,761／145 px**（逐通道均差 6.61／3.97／33.50）；
  水面读数**不变**（画到 140,873／留存 39,470；行 411–489 零留存）——与「带内序未落」的预登记一致。
- 判读边界：读数只报数与方向；是否更接近原版须同相位对拍与用户目测。本刀不改变天穹与水面的先后。
- 过程坑：第一次给上一包补拍 `!6`／`!7`／`!8` 时用的是 `dist/menu-preview/menu_preview.exe`——出包后该路径已是新包，
  得到的「对照」实为新包；改用留存副本 `readout/pkgK5-ed7034ac.exe` 重拍后才得到「修前三件加色件零贡献」。

## 提交清单

- `0078f93e` docs：开工——任务记录＋E-0302／E-0303 认领块（21 文件外另计）。
- `f508821f` render：刀① KMTF 层纹理翻页轨＋E-0302 第 61 轮修订稿契约 5 全局轨首键归零（21 文件）。
- `9e884fd3` render：刀② TXAN 纹理动画矩阵＋连带二 层 `+0x24`／`+0x28` 读法勘正＋刀①越界纠正（`ModelMesh::build_menu`）（13 文件）。
- `6e51769a` render：刀③ 看板四臂＋旗标位 0x40＋参考向量＋固定向量探针（10 文件）。
- `a0fe6bdf` render：刀④ KMTA 层 alpha（15 文件）。
- 收班账目提交（含本记录的任务记录收尾、`docs/EVIDENCE.md` 开发列、`docs/TRACKS.md`、菜单台账第 63 节、README 菜单像素面段）。
- 推送：本提交之后 `git push origin main`（连同派工窗 2026-11-28 的两笔纯文档提交 `5554ec35`／`3b38219c`）；结果见会话收尾报告。
- `bc58490d` docs：第①项了结（带点旧目录按用户裁决删除）。
- `f81937d1` docs：重编新包补记（`2209f66a…`／source `bc58490d`）。
- `da7a5c5e` render+font：追刀⑤ CJK 接管的图集打包支修正＋新套件 `font_cjk_atlas_e0275`（4 文件；含本记录追刀⑤节）。
- 追刀⑤账目提交：`e0275.md` 消费注记补、菜单台账第 63 节（用户回执＋修正＋修正后出包）、`docs/TRACKS.md`（TR-FONT 两行、TR-HARNESS 两行、
  台账末节索引菜单行）。
- `eb946421` render：追刀⑥ 提交带刷新序＋`q1_compare` 勘正＋新套件 `menu_queue_bands_e0303`（7 文件；含本记录追刀⑥节、
  `e0303.md`／`e0274.md` 消费注记）。
- 追刀⑥账目提交：菜单台账第 64 节、`docs/EVIDENCE.md` 三行（E-0274／E-0291／E-0303）、`docs/TRACKS.md`（台账索引行、
  TR-RENDER 三行、TR-HARNESS 两行）、本记录读数与收尾补记。

## 收尾

- 账目：`e0303.md`／`e0302.md` 消费注记随各刀提交（刀①②③④各一节；E-0274 勘正候选与契约 10 文字读法差均记入档，不改 e0274.md）；
  `docs/EVIDENCE.md` E-0302／E-0303 行只改开发列（`落码待验（第55–62轮契约全落；详见档）`／`落码待验（契约4/7/8/10/11已落码；详见档）`）；
  `docs/TRACKS.md`（台账末节索引菜单行按末节重写、TR-RENDER 可写刀／待取证①／前沿行①、TR-HARNESS 待取证／前沿行的包基线）；
  菜单台账追加第 63 节；README 菜单像素面段只按实测读数补一句。改 `EVIDENCE.md` 后重跑 `evidence_index_format`（见验证输出）。
- 项目记忆：新条 `war3rs-menu-m2-consume-anim-20261128`（代码门＝`ModelMesh::build_menu`／`evaluate_facing`／`set_facing`；取证与验收坑四条；
  同口径读数）；`war3rs-toolchain-migrated-d-c-migrated` 追加 2026-11-28 实测补充（会话 shell 仍继承带点旧值、带点目录残骸与 rustup
  「恢复安装」事件）；指针行入 `INDEX-menu.md` 小节顶（菜单线 45→46 条），`MEMORY.md` 两行同步。
- 需用户知悉／裁决：①带点旧工具链目录 `D:\c-migrated\.rustup`（141MB）与 `.cargo`（4K）仍在，本窗一次误用后 rustup 代理对残骸触发了
  「恢复安装」（已中止；残骸里多了 4 个 1.100.1 组件与两个 `.partial` 下载；不带点正式工具链零文件被改）——是否删除归用户；
  ②刀①提交把层动画表建进了通用构造、波及对局实体路径，已在刀②纠正（如实登记）；③被证据推翻而改写的旧锚实为四处（任务书点名两处
  ＋`anima_sampler_e0302`「全局·首键前」＋`menu8_mesh_index_counts_no_strip_expansion` 越界计数）；④新包首帧读数低于第 58 轮包、离参考更远，
  未归因、未调参，待原版同相位对拍与用户目测。
- **第①项已了结（用户 2026-11-28 裁决「可以删除」；17:05 执行）**：已删 `D:\c-migrated\.rustup`（140.4 MB、89 文件）与
  `D:\c-migrated\.cargo`（空目录）。删前核对：两目录自身与内部零重解析点；不带点 `cargo`／`rustup` 内无指向带点路径的链接
  （`cargo\bin` 的 13 个符号链接皆指向同目录 `rustup.exe`）；HKCU 登记值早已是不带点。删除＝`rmdir /S /Q`（不跟随 junction，经
  Python subprocess 调用避开 MSYS 路径改写）rc=0、无残留。删后验证：`cargo`／`rustc` 1.100.0、`rustup show`＝
  `stable-x86_64-pc-windows-msvc (active, default)`、`cargo check --workspace --all-targets` EXIT=0
  （`toolchain-after-delete-check.log`），带点路径未被重建。仍在的风险：已开进程（含本会话 shell——`CARGO_HOME`／`RUSTUP_HOME`／
  PATH 仍是带点旧值）不显式导出就跑 cargo 的话，rustup 代理会在带点路径重建目录并联网装工具链；须重启相关进程后才自然消解。
- **重编新包（用户 2026-11-28 17:08 令「那可以编译新包看看」）**：代码面自 `a0fe6bdf` 起未变，直接重跑出包命令时 cargo 会判「已最新」
  一行不编（且收班全量门的不带特性 release 构建因 `required-features` 跳过 `menu_preview`，`target/release` 里仍是 16:48 那份）——故先刷新
  `crates/war3/src/lib.rs` 的修改时间（内容未动、git 状态不变）强制真重编，再 `package-milestone` 双跑：run1 `Compiling war3` → release
  59.75s、**EXIT=1**（`double-run hash mismatch previous=a1f7af69… current=2209f66a…`——同源重链接的已知现象）；run2 **EXIT=0**
  `REPRO … result=match`（空比对）。新包 `dist/menu-preview/menu_preview.exe` 9,534,976B，sha256
  `2209f66af7ce640f6b6395ca04cfd8303ecf7507176f277ac0fe255ab9f67392`，manifest `source-commit=bc58490d279a…`；与 16:48 包逐字节比只差
  24 字节（偏移 257…8,301,824）。行为对合：headless 装配日志与 16:48 包零差异；同口径取帧——首帧×3（`a41639ef…d5671b`）、offset 50000
  （`1a62341b…`）、667（`0ed9b0da…`）全部与 `postM2*` 帧逐位相同，`readout54` 读数逐项相同（`readout/readout-rebuild.txt`）。全程带点路径
  未被重建。刷新源文件修改时间会让共享 `target/` 的调试侧整体重编，已替后续窗口先做掉：`cargo test --workspace --no-run` 1 轮 rc=0
  （71s，无 LNK1104），再跑零编译。副本 `readout/pkgM2-bc58490d.exe`。
- **追刀⑤（用户 2026-11-28 回执「中文文字还是方块」；提交 `da7a5c5e`）**：根因、证据契约、验收与读数见上「追刀⑤」节。需用户知悉：
  ①该缺陷自 2026-11-19 接管提交 `61ccc79d` 起即存在——此前的包里中文一直是「dfst 的字宽＋FRIZQT 的缺字方块」；②`fontraster` 门内的
  字体套件不在默认门内（在档已知缺口「默认门禁不覆盖预览包特性集」的一例）——涉及字体／出字的改动须另带
  `--features war3/fontraster` 跑；③修正后包 `ed7034ac…`（source `da7a5c5e`）已为用户打开，复看回执未到；④原「需用户知悉／裁决」第④项
  （新包读数低于第 58 轮包）不因本刀改变——修正只动了文字像素（首帧变化 0.99%）。

- **追刀⑥（用户 2026-11-28 回执「天空把水面罩住了了」；提交 `eb946421`）**：根因、证据契约、验收与读数见上「追刀⑥」节。
  需用户知悉／裁决：①用户回执所指现象（天穹盖住水面上部）**本刀未改变**——它落在逐趟带的**带内序**上，比较器主键是运行期
  堆地址（槽条目 +0x10 纹理对象指针），本机静态不可得、本机不许启动 War3.exe。闭合它需要下列之一：
  (a) 他机第 49 轮跑 3 的原始采样文件拷到本机（`D:/tools/war3-runtime-ws/out/menu49-run3*`、`.local/menu-probe49-20261125/`）——
  若含逐条纹理对象指针即可免新启动；(b) 他机主菜单相位只读探针一次（读排序后指针表 `DAT_6fbc6be8`，规格在 `e0303.md`
  消费注记追刀⑥；须用户按 AGENTS 口径批准）；(c) 原版同相位帧一张（4:3、进菜单首帧）——可先做确定性区域统计对拍，判定
  天穹与水面谁在上，再定是否值得投 (a)／(b)。②本刀落的是同一证据链里已闭合的那一半（带间刷新序）：修前三件加色件
  （Blue_Glow2／lensflare／Ice_Ice）在最终帧**零贡献**（自第 53 轮起被天穹整片覆写），修后全量贡献；画面上方中部变亮
  （宏格 c1 r0／r1），底带零变化。③覆盖现象自第 53 轮存在（契约 8 落了「深度恒过＋不写深度」而没落排序路），非本窗四刀
  引入；本窗刀①换上水面翻页贴图后才显形。④新包 `697a1ad7…`（source `eb946421`）已为用户打开，复看回执未到；
  上一包的 CJK 修正文字回执亦未到。⑤`e0274.md` 本次新增「消费注记（2026-11-28 M2 追刀⑥）」一节（事实④ 比较器勘正）——
  与上条「不改 e0274.md」的差别：前四刀的 E-0274 勘正候选仍只记在 `e0303.md`。
