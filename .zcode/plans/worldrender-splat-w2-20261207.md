# SPLAT-W2 任务记录（2026-12-07·世界渲染线纯消费写码窗）

## 目标

消费 `docs/evidence/e0300.md`「增补（SPLAT-EV）」D（刷新走查器 `FUN_6f7414b0`）／E（逐顶点色 `FUN_6f741330`）两节与 `docs/evidence/e0268.md` 增补 A（分派器 17 臂 case→类号映射）／B（帧层 21 站发射序），验收向量＝`evidence/summaries/splat-ev-emu.txt` V8/V9/V10 与 `splat-ev-static.txt` S1/S2/S16/S18，使已具备输入的 0xa0 槽随正常世界渲染帧刷新（脏位消费＋本帧视锥可视位）并按已证站序进帧带提交。影尺寸源／选圈脉冲／Dotted 呈色（e0264 增补 A–D）＝沿留（单位选圈资源与几何沿用 ce621775 已提交输出；帧宿主 world_entry/IdleTick 归帧宿主窗；E-0221 勘误归其窗）。

## 证据 ID 与依赖（查库先行，命中即引）

- **E-0300 增补（SPLAT-EV）D/E 节**（本窗权威面）＋raw 走查器体伪码（`evidence/raw/out-20261123025345-e0300j-drawpins-z3sw.json` batch_decompile 0x6f7414b0，与 D 节文字逐句一致；`FUN_6f6efef0`/`FUN_6f722b10`/`FUN_6f6eff30` 体未在库＝D 节钉级＋V8 行为钉消费）。
- **E-0268 增补 A/B**（分派器 17 臂／帧层站序；S1/S2 钉）。
- **E-0313 增补（SPLAT-EV）A/B**（槽渲染侧字段布局／setter 位映射——SPLAT-W 已落，本窗只读）。
- E-0300 增补十/十一（回退门／类号表／单槽站）＋消费注记十四（SPLAT-W 落码面＝本窗地基）；`fallback_gate`（E-0300 增补十 B 落码）/`fallback_class`（E-0300 增补十）复用不改。
- 验收向量 sha256（开工核对）：emu `75a714f6…407b`、static `4da56f5f…97a4`（在档登记值）。
- **零新 E-ID、零 REA job、零 War3.exe 启动/attach、零运行期探针**（E-0300/E-0268 消费注记登记随本窗）。

## 证据契约（落码式）

### D 节走查器 `FUN_6f7414b0(ecx=宿主, &视域)` ret 4（raw 体伪码逐句）

遍历 `[宿主+0x2c8]` 计数 ×`[宿主+0x2cc]` 数组（步长 0xa0）：

1. bit0（active）失→跳（旗不动）；
2. bit1（可见 0x2）失→`flags &= ~0x4`（0xfffffffb）跳——**含脏槽**（隐藏脏槽不填充、脏位保留）；
3. bit3（脏 0x8）→`FUN_6f740f10(槽)`（顶点填充尾调 bit10 逐顶点色，E 节）→`flags &= ~0x8`；
4. `FUN_6f6efef0(&槽+0x30, &槽+0x3c, &视域)`＝AABB 交叠（视域 {+0 x0,y0; +0xc x1,y1}；读 +0x30..+0x3c 界框，不读 z）假→`flags &= ~0x4`；
5. `FUN_6f722b10(&槽+0xc)` 块号→块记录 `[宿主+0x104]+块号×0x94` 的 `+0x4e` bit0 块可见门假→`flags &= ~0x4`；
6. `FUN_6f6eff30` 六平面视锥（真体未逐面→显式输入谓词）假→`flags &= ~0x4`；真→`flags |= 0x4`（bit2 本帧可视）。

派生式（D 节钉＋V8 行为钉）：块号＝`(x−x_min)/512` 截断、逐轴钳 `[0,(cols−1)>>2]`，块号＝`by×(((cols−1)>>2)+1)+bx`（V8：cols=16、x_min=−1024、槽位 (10,10)→bx=by=2、idx=10）。AABB 四比较式＝summary 级钉（逐式转录沿留）；V8 行为钉＝界框 (5000..5256)² 对视域 (−2000..2000)² 不交→清 bit2、(10..266)² 交→置 bit2。视域矩形 `[宿主+0x838]` 每帧值＝运行期沿留（显式输入）。

**S4b 单槽站 `FUN_6f7373d0(宿主, idx)`**＝`槽=[宿主+0x2cc]+idx×0xa0 → FUN_6f740f10(槽) → FUN_6f737310(槽)`（无条件强刷＋单槽绘）；唯一调用方＝薄壳 `FUN_6f76f190`，由帧层 21(0x15) 处理器 `FUN_6f363289` 尾调（槽号 `[CGameUI+0x300]`、`[+0x2fc]≠0` 门）。产品承载：强刷半边＝`walk::force_refresh`（调用方侧——帧带只读，见产品映射）；绘半边＝帧带单槽站记录。

### E 节逐顶点色 `FUN_6f741330(ecx=宿主, 槽)` ret 4

色数组头 {+0x80 容,+0x84 数,+0x88 指}（4B/顶点，SetCount 确保顶点数项）：

1. 基色＝`FUN_6f7261d0(宿主,&out,槽)`（非影支 `[槽+0x48]` 直返；影支 `magic_div(edx链载, [宿主+0x2fc] 雾色)`——`constant_color::constant_color` 复用）；
2. 铺底 `色[i]=基色` 逐顶点；
3. bit7（0x80）→`FUN_6f725d90(&雾色,&顶点 pos)`（写 4 字节含 A=0；真体未转录→显式输入）＋`FUN_6f63e110(out, edx=&基色, &雾色)` 四通道 magic 除法覆写＝`色[i]=magic_div_argb(基色, 雾(pos_i))`；
4. bit9∧bit10 同置→`FUN_6f231a0 网格号/FUN_6f727ca0 水深/FUN_6f742f80 深度色 LUT`（三体未转录→显式输入，返 LUT 色）→**仅 A 通道** `A=magic_div_byte(A_基, A_LUT)`，RGB 保持。

触发＝填充体尾段在 bit10（0x400）时调用（直接调用亦同径；V9 经 `FUN_6f740f10` 真流验证）。尾调后 `[+0x84]==[+0x54]` ⇒ 绘制色分支走逐顶点 stride 4（勘误②消费链自动生效）。

### e0268 增补 A（分派器 17 臂 case→(类号,子模式) 叠层臂）

case2=`(0,1)` 影回退 sub1／case3=`(0,2)` 影回退 sub2 水上／case9=`(1,0)` 选圈／case10=`(2,0)`／case11=`(3,0)`／case14→`FUN_6f737400(4,0)` UberSplat（门 `[ctx+0x970]&0x4000`，ctor 0x7d91 位 14 上电置）／case16=`(5,0)`。**case 号≠类号**（勘误候选采纳）。case1=`(1,0,0)` 影投影（非回退）；case16 类 5 无帧层站（S2 序无 16，如实登记不造位）。

### e0268 增补 B（帧层 21 站发射序；S2 钉）

`[0,1,13,19,9,2,3,8,17,14,5,10,12,11,4,7,6,20,15,18,21]`。叠层七站（层号序）＝**19（UberSplat 类 4，门 0x4000）→3（影回退 sub1）→8（类 2）→17（类 3，门 `[esi+0x324]≠0`）→4（影回退 sub2 水上）→7（选圈类 1）→21（单槽站，门 `[esi+0x2fc]≠0` ∧ 槽号 `[esi+0x300]≠−1`）**。站间非叠层站（水 14／第二模型带 11／case5/4/6/8/case0xc 等）产品帧未建模＝登记（进帧时叠层带须分拆插站）。

## 产品映射与帧入口

- 走查器＝帧前更新（引擎 `FUN_6f714d10`→`FUN_6f7414b0` 在每帧地形更新内、帧宿主 FUN_6f3681c0 之前）：调用方持 `&mut FallbackRegistry` 跑 `walk::refresh`；帧带只读。
- 帧带＝`RenderFrame.splats: Option<SplatFrame>`（frame3d 新层；组合序＝terrain→world_models→model→**splats**→hud）：每站 `iter_gate`（复用 `fallback_gate` 五门含 `f&4`）出槽清单，站序+槽清单入 `FrameOutcome::splat_stations`（同帧绘制序验收面）。无 GPU 栅格化管线（带不入呈现＝沿 cliff 埦旧口径）；设备提交表示复用 `fallback_calls`/`fallback_pass_calls`（`DeviceCall` 流，测试可独立再导出）。
- 单槽站强刷半边调用方侧执行（`walk::force_refresh`）——引擎在层 21 站内填充；产品帧带只读，同帧同地形输入下填充确定性一致（登记为产品映射）。

## 验收向量（V8–V10＋E-0268 站序；机械解析摘要，不手抄）

- **V8**：三槽 class1、flags 1|2|8、pos(10,10,0)、origin(0,0)、size(100,64)、预建索引；s1 清脏、s2 预置 bit2；预设界框 s0/s2=(10,10)-(266,266)、s1=(5000,5000)-(5256,5256)；视域 (−2000,−2000)-(2000,2000)；块 10 可见余不可见；视锥替身放行。走查后 **f0=0x7、f1=0x3、f2=0x7、s0 首顶点 z=3.0**（摘要机械解析）。
- **V8-P 产品扩向量**（走查器体伪码路径钉，探针未单列）：预置 bit2＋界框视外→走查后 `1|2`（可见转不可见）；隐藏＋脏→旗不动（不填充不清脏）；脏＋视外→填充发生（positions 更新）且 bit2 清。
- **V9**：flags 2|8|0x80|0x400、色 0xFF203040、雾替身 0x60402020→全顶点 `0x60080608`（摘要 want 机械解析）；`color_count==vertex_count`、`fallback_calls` 色步长 4。
- **V10**：flags 2|8|0x200|0x400、LUT 替身 0x80102030→全顶点 `0x80203040`（仅 A 通道乘）。
- **站序**：`FRAME_STATION_ORDER==S2` 21 站机械解析；七站槽清单（registry 五类槽各一，全过门）＝[19→3→8→17→4→7] 序＋类 3 门关跳站＋单槽站尾接；frame3d 组合帧 `outcome.splat_stations` 同序。

## 文件面

- `render/terrain_cliff_fallback/walk.rs`（新：D 节走查器＋块号＋AABB＋单槽强刷＋站常量）
- `render/terrain_cliff_fallback/vertex_color.rs`（新：E 节逐顶点色）
- `render/terrain_cliff_fallback/vertex_fill.rs`（尾调接入＋签名加 `Option<&ColorInputs>`）
- `render/terrain_cliff_fallback.rs`（mod/再导出/文档/`iter_slots_mut`）
- `render/frame_splat.rs`（新：e0268 站序＋SplatFrame 帧 band＋分派臂表）
- `render/frame3d.rs`（RenderFrame.splats＋encode 记站＋FrameOutcome.splat_stations）
- `render/mod.rs`（导出）；`bin/game_client/{headless,windowed}.rs`（组合点 `splats: None` 两行——该入口无叠层池＝登记）
- 套件：`tests/render_splat_w_e0300.rs`（增 V8/V9/V10/站序/产品扩向量；既有 4 处 fill 调用点适配）、`tests/render_frame3d.rs`（FrameOutcome 字面适配＋同帧站序 WARP 测试）、`tests/model_palette_e0260.rs`（FrameOutcome 字面适配）

## 未决项（登记）

1. 产品帧入口仍缺：**叠层池**（0xa0 槽的建站调用点——选圈/影/标记建站体 `6f76d5f0/6f76d6d0/6f76d4f0/6f74da00` 未接产品域）、**可走旗调用点**（每帧地形更新处 `walk::refresh` 无调用方——归帧宿主窗 world_entry/IdleTick 面）、**高度来源**（`TerrainGrid` 角记录活源＝w3e 域接线）、**视域矩形**（`[宿主+0x838]` 每帧值＝运行期）、**块可见门源**（`[宿主+0x104]` 块记录 +0x4e bit0 生产方）、视锥谓词（`FUN_6f6eff30` 真体）。bin 组合点 `splats: None`＝显式缺席，不造缺省。
2. 沿留（e0300 增补 J 节原样）：`FUN_6f6eff30` 六平面逐面式、`FUN_6f714d10` 全体、纹理 wrap/clamp 装载侧、运行期实值（0xa0 注册时序、视域矩形）；AABB 四比较逐式转录（D 节钉 summary＋V8 行为钉，本窗以标准交叠形承载并行为对拍）；块号除式形态（`/512` 截断 vs `×0.0078125` 移位——向量语域等价，逐指令形态沿留）。
3. 雾体 `FUN_6f725d90`／水链 `FUN_6f231a0/6f727ca0/6f742f80` 真体未转录＝显式输入替身口径（不把替身语义当引擎语义，沿 vertex_fill 高度采样先例）。
4. e0264 影尺寸源/选圈脉冲/Dotted 呈色/建站实参勘误＝沿留（另窗）；e0279 队色纹理槽＝TEAMCOLOR-W。
5. 水带（14）与第二模型带（11）进帧时叠层带须分拆插站（8/17 站前移于 14 前、4/7 站后移于 11 后——e0268 增补 B 已证插点，登记待接）。
6. case16（类 5）无帧层站（S2 序无 16）——如实不造位。
7. 真实帧面对拍（他机）＝沿留（既有口径）。

## 验证结果

- **定向 18 套件全绿（主目录实跑，逐套件 test result 行）**：
  - 新面：`render_splat_w_e0300` **16/16**（原 10 测保持＋新增 6 测＝walker_anchors〔FN_WALKER/单槽站三锚/S4 站解析/S4b 行/S16·S18 token〕、walk_v8〔f0/f1/f2/z0 摘要机械解析＋块号 idx10/钳界/AABB 行为钉〕、walk_transition_vectors〔可见转不可见／隐藏脏槽旗不动不填充／脏+pos 视外填充后位2 清〕、vertex_color_v9_v10〔want 0x60080608/0x80203040 摘要解析＋stride 4 联动＋RGB 保持/A=0x80 分解〕、frame_station_order〔S2 21 站逐项＋S1 四臂值序＋产品表＋七站发射清单＋门关缺席〕、force_refresh〔非脏强刷 z 表锚＋空槽 false＋bit10 尾调〕）、`render_frame3d` **10/10**（原 9 测保持＋新增 splat_band_station_order_in_outcome：`outcome.splat_stations` 七站序〔含空站；类 3 门关整站缺席〕＋None=空表；WARP 实跑）。
  - 同域回归：`render_world_hud_combined` 4/4、`render_terrain_cliff_stategl` 4/4、`render_terrain_w13_e0300` 7/7、`render_terrain_cliff_shadow` 16/16、`render_terrain_water_e0300` 7/7、`render_terrain_cliff_band` 8/8、`render_terrain_cliff_types` 6/6、`model_palette_e0260` 5/5、`battle_unit_anim_integrate_e0332` 12/12、`world_scene_threemaps_e0282` 2/2、`world_entry_fxhost_e0231_e0313` 6/6、`render_game_frame` 4/4、`render_terrain_geoset_e0300` 6/6、`world_scene_e0249` 5/5、`render_camview_e0254` 3/3、`render_terrain_overlay_wpm_e0298` 8/8。
- `cargo check -p war3 --all-targets` **EXIT=0**；`cargo check -p war3 --features render` **EXIT=0**。
- rustfmt：触及 20 文件逐一写模式过＋8 核心文件 `--check` 复核稳定；CRLF 工作树件（terrain_cliff_fallback.rs/vertex_fill.rs/mod.rs）rustfmt 后恢复 CRLF 形（frame3d.rs index 本为 LF＝LF 保持）。
- `evidence_index_format`：隔离树（git archive HEAD＋本窗 EVIDENCE blob 置入＋e0300/e0268 工作树件置入、独立 CARGO_TARGET_DIR、testdata Junction）实跑 **5/5 EXIT=0**（列数/行序/标题56状态枚举/开发增补单段上限/链接五测全过）。
- 过程事实（如实）：①新增测试首轮 3 红＝测试侧错非产品码——S16/S18 摘要行无独立值段（`[PASS] S16 FUN_6f741330：…` 形）误用带两空格值锚的 pass_line、S1 类号臂列表是带引号 repr 串（`contains "push 1,"` 不匹配 `'push 1',`）、transition 向量「脏+视外」用例初版误设 pos 在视内（走查器序＝先填充后 AABB，填充重算界框入视内则位2 合法置位——产品行为正确，用例改 pos 视外后按引擎语义红转绿）；②渲染域出现他窗在途 rustfmt 形改动（terrain_cliff_{shadow,glstate,fog_mask,normal}.rs 纯格式零语义）＝归属他窗，本窗提交圈定不卷入。
- **全量未跑（多窗口令 2026-12-05）**。

## 收班（提交后回填）

- 主提交 **9342eaf64f1f**（`feat(worldrender): SPLAT-W2 纯消费写码落库…`，基 965f5569〔提交前 HEAD 终核；班中他窗两笔落库＝FXHOST-W 6dab1c9e/965f5569 均非本窗文件面〕）。files changed=**26** 回读核对＝码/套件 20 件（walk.rs 168 行／vertex_color.rs 70 行／frame_splat.rs 149 行新三件＋fallback.rs 21±／vertex_fill.rs 22±／frame3d.rs 23±／mod.rs 12±／bin 两点各 1±／splat_w 套件 +501-12／frame3d 套件 +98／八套件字面适配 1–5±＋任务记录）＋共享/详档文档 6 件（e0300 +13 直列纯追加／e0268 +6／台账 +6／EVIDENCE 4±〔两行各开发/增补一 token〕／TRACKS 6±〔TR-RENDER token＋台账索引㉗前置＋前沿⓪㉗替换〕）；**committed==blob 六份逐字节全等核过**；零卷入他窗在途件（他窗四 render 文件 rustfmt 形改动、glue/**、menuflow/**、e0221/e0231/e0313、battle-parity 台账全数未触碰）。
- SKIP-WORKTREE-SYNC 六条＝盘面 CRLF 检出形/他窗在途不回写（共享基归各窗 BLOBFILE 重建；盘面 autocrlf 归一后 git status 视 e0268/台账/两码件为净＝检出形与 LF blob 同内容）。
- 行尾守卫实案：EVIDENCE.md/TRACKS.md 盘面混他窗在途编辑走 BLOBFILE（HEAD 字节＋仅本窗增量，四处/三处替换锚唯一预验）；e0268.md/台账/terrain_cliff_fallback.rs/vertex_fill.rs i/lf 检出 CRLF 走 BLOBFILE 保 LF 基；e0300.md i/crlf 工作树直列；frame3d.rs/mod.rs/bin/测试件盘面=index 形直列。
- evidence_index_format：隔离树（blob 叠置）**5/5 EXIT=0**（见验证节）。
- 收尾清理：隔离树 testdata Junction 先摘核实零残留→isotree＋独立 iso-target 删除；`.local/splat-w2-20261207/` 留六 blob＋commit-msg 作账目复现记录。
- 全量未跑（多窗口令 2026-12-05）；零 REA job；零 War3.exe 启动/attach；零运行期探针；零新 E-ID。
