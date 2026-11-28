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
4. 层旗标 bit1 ⇒ UV 集号 −1 的支（语料无例）；KMTF 记录构造体门「序列数==0 不建」为 asm 读法、摘要无执行断言 ⇒ 不建模
   （菜单语料 SEQS 非零）；KMTF 文件线型>1 的切线域语料零样本（按 dim1 模板读）。
5. 运行期旗标字节与文件旗标的装载对应站未逐——按文件域对合承载。
6. 读数残差（全帧约 1.22× 偏暗、亮区面占比约一半）本窗不解释；五项与残差是否有关按落码后同口径读数说，不归因、不调参。

## 实现范围（文件面）

- `crates/war3/src/model.rs`：`MaterialLayer` 增 `flipbook`／`alpha_track`；整数族键类型；`parse_materials` 接新子模块。
- `crates/war3/src/model/layer_tracks.rs`（新）：层内 KMTA／KMTF 子块解析。
- `crates/war3/src/render/anima/sampler.rs`：整数族定位入口；全局支首键归零；头注边界段改写；节点步拆三施加体。
- `crates/war3/src/render/anima/billboard.rs`、`render/anima/texanim.rs`（新）：看板臂／0x40 修正／参考向量；TXAN 矩阵求值。
- `crates/war3/src/render/layer_anim.rs`（新）：逐部件层动画表（翻页／KMTA／纹理矩阵采样，纯数据）。
- `crates/war3/src/render/anima.rs`：只加子模块声明与再导出。
- `crates/war3/src/render/model3d.rs`：每帧有效纹理号、UV 纹理矩阵、逐帧层字节接线（菜单路径门内；不挂 `animate` 的无骨架
  提前返回之后）；不动混合管线段与 bind group 布局。
- `crates/war3/src/render/drawpass.rs`：`build_menu_pass_table` 读 `uv_set_id()`。
- `crates/war3/src/render/mod.rs`：模块声明＋再导出（CRLF blob，格式化后按字节恢复）。
- `crates/war3/src/menuflow/window.rs`：本帧相机对交给渲染器的调用点；相机段注记更正。
- `crates/war3/src/menuflow/assemble.rs`：装配日志如实增列。
- `MaterialLayer` 字面量构造点全仓跟：`render/terrain_cliff_model.rs`（两处，仅加新字段）、`tests/anima_seqclock_e0302.rs`、
  `entity_render_e0235.rs`、`entity_model_binding_e0229_e0235.rs`、`model_mesh_segments_e0285.rs`。
- 测试（新）：`tests/menu_layer_flipbook_e0303.rs`（刀①＋连带一）、`tests/menu_texanim_e0303.rs`（刀②＋连带二）、
  `tests/anima_billboard_e0302.rs`（刀③）；刀④入翻页套件或单列。
- 证据：`evidence/parsers/probe_e0302_billboard_fixed.py`＋`evidence/summaries/e0302-billboard-fixed.txt`（新，刀③固定向量）。
- 不碰：`render/entity_render.rs` 与 `render/game_frame.rs` 的对局实体求值、`render/terrain_*.rs`（除 `terrain_cliff_model.rs` 两处
  字面量新字段）、`bin/game_client/`、`world_runtime/`、`world_entry.rs`、`menuflow/runtime.rs` 的 LOGO-EMIT 路径。

## 验证结果（逐刀追加；只认命令实际输出）

（待填）

## 落码后同口径读数与新预览包（第 54 轮口径；只做确定性数值统计）

（待填）

## 收班全量门（正式验证数）

（待填）

## 坑实录

（逐刀追加）

## 提交清单

（逐刀追加）

## 收尾

（待填）
