# UANIM-2 任务记录（2026-12-05：E-0332 单位动画链呈现整合——R100 台架挂进对局实体；方案先行再落码）

## 目标

纯消费写码窗（对局线）：把 R100（`ca20d90d`）落好的 `UnitAnim` 台架挂进对局实体——①边界事件 `AnimRequest` 的生产消费方；
②逐实例动画状态与每帧推进（`UnitAnim::draw(g, media, now)`）；③对局实体呈现路的逐实例姿态承载（现为「每模型一份顶点缓冲、
全实例共享一姿」）；④证据已闭的引擎侧请求方在生命周期调用点的接线（建精灵／出生站立）。零 REA job、零 War3.exe 启动、零新 E-ID。

## 开工核对（2026-12-05 20:30→）

- `git log -3 --oneline`＝`94438d9a`（HUD-EV R102）／`3d2a5939`／`8fc54a9c`；`git fetch` 后 `origin/main`＝`4b94aef2`（本地领先 11 笔未推送，与派工档快照一致）。
- 目标二进制：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、
  `Storm.dll` sha256 `f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`（本窗零字节取证，仅核身份）。
- 工作树他窗在途件（不碰）：`docs/evidence/e0334.md`、`evidence/parsers/probe_e0334_menu_text_fonts_emu.py`、
  `evidence/summaries/e0334-menu-text-fonts-emu.txt`（M-TEXT-EV）、`crates/war3/tests/zz_tmp_caret_probe.rs` 与 `crates/war3/src/glue/widgets.rs`
  （缺陷窗）、三份派工档＋`menu-editbox-caret-20261205.md`。`python -I scripts/window_stage.py sentinel --fix`＝clean。
- 台账：对局台账末节＝R102（HUD-EV），现有 HUD-W／INPUT-EV 同挂——本窗收班追加、追加前重读末节、先落保号后到让号。
- 用户令段重读：AGENTS.md「多窗口开发不要全量跑（2026-12-05 用户令）」在册——本窗只跑定向套件＋触及面 `cargo check`。

## 证据 ID 与依赖

| 证据 | 用途 |
|---|---|
| E-0332（事实①–⑫、落码契约 1–9、消费注记：契约落点表／未接项 1–9／勘误候选处置表／本窗新观察 11–16） | 权威契约 |
| 对局台账 R100 节、`.zcode/plans/battle-unit-anim-consume-20261205.md`「未决与未接项」「补充令对账」 | 承接的产品未接项（本刀＝其中第 6 条半边＋第 8 条） |
| `evidence/summaries/e0332-unitanim-emu.txt`（D／G／I 节）、`-corpus.txt`（C10 四模型）、`-static.txt`（S8） | 验收向量（机械解析，不手抄） |
| 上游只引不重取 | E-0306 事实⑲⑳㉑、E-0302 采样族与第 56／57／61 轮修订契约、E-0276、E-0318 ⑨ |

被作废、不作前提的读法：E-0299 事实⑤「态值→kind 表→per-kind 0x8c 表」；E-0318 ④「Rarity 1→旗 0x10」；
E-0302 事实③⑩「选择入口不可达」外推到对局路径。

## 资源／REA 依赖

无 REA 依赖（零 job）。资源依赖：`testdata/WarcraftIIIFrozenThrone` 四 MPQ（语料测试；缺席 skip）。

## 呈现整合方案（落码前定案）

### 现状读数（读码所得，2026-12-05）

- **边界事件队列**（`world_runtime/unit_attrs/mod.rs`：`pub events` 631 行、`push_event` 820 行）在 `crates/war3/src/` 内
  **零读者、零清理方**——`push_event` 只追加；全库读取点只有两个测试文件（`battle_unit_attrs_e0318.rs:1101/1424`、
  `battle_unit_anim_e0332.rs:503/1626`）。对局入口（`bin/game_client`）从不读、不清 ⇒ 生产长局下该队列**只增不减**（既有缺陷，
  全部事件族；本刀只给 `AnimRequest` 一族接消费方，见 (b)）。
- **对局 GPU 路径**（`render/world_scene.rs` `WorldModelsGpu` 652–720、`render/frame3d.rs` 597–650、`render/model3d/draw.rs`）：
  每唯一模型一个 `Model3dRenderer`（一份 `vertex_buffer`＋索引缓冲＋管线＋纹理＋部件绑组）；`WorldModels.anim_ms` 每渲染器
  调一次 `render_animated(t)`（旧整轨 `t mod period`，全实例同姿）；实例间只靠 256B uniform 段（MVP）区分放置；
  `draw_instances`＝逐部件×逐实例 `set_bind_group`＋`draw_indexed`。窗口化每帧 `anim_ms = Some(ts_ms)`（墙钟），无头末帧 `Some(0.0)`。
- **句柄↔实体桥**：`world_state::ScriptUnitFace` 同行带 `handle`（JASS 句柄＝`AnimRequest.unit`）与 `entity: EntityId`
  （＝`SceneInstance.entity`）——消费站经 `ScriptUnitsFace` 关联，不另造映射。
- **帧内现状**（`windowed.rs` `ClientApp::frame`）：`ts_ms` → `scene.update_script_units`（tick **前**）→ `push_frame_audited`
  （脚本 tick 在此跑 ⇒ `AnimRequest` 在此入队）→ HUD → `world_gpu` 建立/`refresh_draws` → `WorldModels` → 呈现。
  无头（`headless.rs`）：固定步循环 → 末帧一次 `update_script_units` → 一次呈现。

### (a) 逐实例姿态承载形——候选与取舍

| 候选 | 顶点流／显存／绘制调用量级 | 对菜单路径 `Model3dRenderer` 的影响 | 取舍 |
|---|---|---|---|
| **A 按单位实例各建渲染器** | 每实例复制纹理（Footman 量级 ≈256 KiB/件）＋管线对象＋着色器模块＋部件绑组＋索引缓冲：N 份全量（百单位≈数十 MiB 纹理＋N 套管线对象）；绘制调用数同现状（部件×N）；CPU 蒙皮每渲染器一次 | 无直接语义改动，但 `WorldModelsGpu.renderers`／`scene_model_map` 语义从「每唯一模型」变「每实例」，`renderers.len()` 类读数与重建成本全变 | **否**：重复纹理与管线对象，重建面大 |
| **B 每实例动态顶点缓冲**（**选用**） | 共享渲染器的管线／索引缓冲／纹理／部件绑组／实例 uniform；每姿态实例增一份顶点缓冲 `V×36B`（Footman 量级数十 KiB；两百单位≈数 MiB）；每帧每姿态实例一次 CPU 蒙皮＋一次上传、绘制调用数不变（部件×N）＋每姿态实例一次 `set_vertex_buffer` | **零**：新增 API 落新子模块 `model3d/instance_pose.rs`，只读渲染器既有字段；`render`／`render_animated*`／`animate`／`write_vertex_buffer` 一行不改；新增字段缺省空 | **选用**：显存与调用量最小、生命周期与实例一一对应、菜单路径零改动 |
| C 实例属性传骨矩阵（GPU 蒙皮） | 每实例骨矩阵缓冲 `节点×64B`（最小显存与上传量）；但须新着色器／新管线族／新顶点布局（绑定姿态流＋逐顶点组下标流＋逐实例 storage buffer） | 须改 `model3d` 公共渲染路径或并立第二管线族；浮点求值移到 GPU ⇒ 与 CPU 采样核（E-0302／H4 位型向量）不再逐位可比 | **否**（本刀）：波及公共渲染路径、失去位级锚；性能需要时另立刀 |
| D 每渲染器一条合并姿态大缓冲（偏移切片） | 同 B，缓冲对象数更少；实例移除时下标漂移须每帧压实 | 同 B | B 的变体；实例增删频繁时压实簿记更重，取 B（缓冲与实例生命周期一一对应） |

**B 的实现要点**：姿态字节＝`Model3dRenderer::pose_vertex_bytes(ctx)`（36B 步长 `{pos3,uv2,light4}`，与本渲染器顶点缓冲同形；
灯项恒 `[1;4]`＝实例路着色关的现行承载）；绘制＝`draw_pose_instance(pass, 顶点缓冲, 实例下标)`（管线／实例绑组／动态偏移沿实例路
既有对象）。`frame3d` 新增 `encode_frame_posed`（`poses`＝与 `wm.draws` 平行同序的 `Option<PoseRef>` 列表）：每渲染器把实例分两段
——无姿态件在前（共享顶点缓冲，`draw_instances` 既有面）、有姿态件在后（逐实例缓冲）；`poses=None` 的既有 `encode_frame`／
`render_frame` 命令流不变。**不**给 `WorldModels`／`RenderFrame`／`WorldModelDraw` 加字段（既有测试与两入口按字面量构造这三型，
加字段＝改既有向量文件）。

### (b) `AnimRequest` 的消费站与帧内时序

- **取用面**：`world_runtime/unit_attrs/mod.rs` 增 `UnitAttrState::take_anim_requests()`——只取走 `AnimRequest` 一族（保序返回
  `(unit, AnimRequest)`），其余事件族**原序留在队列**（既有读取面与测试零影响）。
- **消费站**：呈现侧 `world_runtime::unit_anim::present::UnitAnimHost`（进程一份＝引擎进程级槽位的承载：`UnitAnimGlobals`
  ＋逐实例 `UnitAnim``＋未挂接请求的暂存）。每帧一步 `step(活性集, attrs, now)`＝对账挂接 → 取用并施加 → 逐实例 `draw(now)`。
- **帧内时序**（取用点在「本帧脚本 tick 之后、绘制清单之前」）：窗口化＝`push_frame_audited` 与退出判定之后、GPU 世界模型
  面建立之后（姿态缓冲要渲染器下标）、`WorldModels` 装配之前；无头＝末帧 `update_script_units` 之后、唯一一次呈现之前
  （＝各实例首绘一次）。
- **次序保持**：建精灵（S8.1–S8.2）在挂接时先发；**挂接前已入队的请求**（同 tick 内 `CreateUnit` 后紧跟的动画 native——场景要到
  下一帧 tick 前的 `update_script_units` 才见该单位，既有「单位下一帧入景」延迟**不改**）暂存于宿主，挂接时紧随建精灵之后按序施加；
  媒体缺席（模型未解析／装载失败）或单位已移除的请求**取走即弃**（≙引擎漏斗 `FUN_6f6a0ae0`：精灵空媒体 ⇒ 返 0.0、不入环）。
  被否：把 `update_script_units` 挪到 tick 之后消除该帧延迟——超出「接线行」，改既有呈现延迟语义。

### (c) 每帧 `now` 的来源与单位（工程承载声明）

- 引擎侧：单位精灵每帧以**显式时间槽** `[0x6fbe3d70]`（对局毫秒，int32）作 `now` 调推进核；槽的写体 `FUN_6f186d60` 三站宿主中
  两站同时取游戏毫秒读取体 `FUN_6f30d610` 的值；**写站时序（是否每逻辑帧一写）未取证＝E-0332 未决 4**。
- 产品承载：`now`＝**本呈现帧的入口时间戳** `FrameInput::ts_ms`（窗口化＝会话起点墙钟毫秒；无头＝帧序×25ms 算术序列）——
  对局域唯一显式钟，与 `--timer-clock ts` 供给策略同源。**不断言**引擎写站时序；宿主 API 保持显式输入形（`step(…, now_ms: i32)`）。
- **装载钟**（`UnitAnim::new(media, load_clock_ms)`：装载复位把 `[+0x4c]` 置为帧钟槽当时值 ⇒ 首绘 dt＝对局毫秒−装载帧钟，
  两槽异域、运行期值未取＝未决 4）：宿主取 `LoadClock` 策略——缺省 `AtAttach`（装载钟＝挂接站的 `now` ⇒ 首绘 dt＝0），
  `Fixed(i32)` 为显式入口（测试以 G0 台架值复现摘要向量）。首帧 delta 的引擎真值沿留未决。
- **暂停**：引擎冻结通道＝全局 OR 掩码 bit3（`FUN_6f77a400`），其调用方未取证——不接「暂停⇒冻结」，`set_freeze_all` 仅作显式输入。

### (d) 与菜单路径的隔离

`ModelMesh::build_menu`／`Model3dRenderer::with_menu_skeleton`／`render`／`render_animated_in_sequence`／`animate`／
`write_vertex_buffer`／`set_active_sequence`／菜单角层／Logo：**零代码改动**。新增面只有：`model3d/instance_pose.rs`（只读既有
字段）、`frame3d` 的平行入口、`entity_render.rs` 把契约 7 蒙皮核抽成 `skin_pose`（表达式与次序原样抽出，`snapshot_ctx` 改调它
——逐位不变，由 `entity_render_e0235`＋`battle_unit_anim_e0332` 既有向量守）。未触发「须改公共渲染路径且波及菜单像素面」条款。

### (e) 被否方案

1. 候选 A／C／D（上表）。
2. 给 `WorldModels`／`RenderFrame`／`WorldModelDraw` 加字段——既有测试按字面量构造，加字段＝动既有向量文件。
3. 脚本域直接持有媒体同步解析请求——破坏 R100「模型无关面产载荷、媒体在场侧解析」的边界，且须动 `script_runtime/**`。
4. 单位继续走 `render_animated(ts)` 整轨取模——即被替换的「全实例共享一姿」。
5. 单位姿态用菜单核 `evaluate_facing`＋看板臂——R100 契约 7 落地入口是 `evaluate_in_sequence`（不带看板）；对局宿主朝向半边＝未决 6。
6. 消费站整体清空边界事件队列——会动其余事件族的既有读取面（测试按序读 `events`）。

### 实例放置矩阵（沿用在库承载）

`WorldScene::unit_transform`（E-0264 vt+0xe0：z＝地形采样、朝向＝度×π/180、缩放 1）与 256B 实例 uniform 段不动；
**对局宿主矩阵段与带基的单位位置／朝向／缩放对拍（E-0332 未决 6）不在本刀**。

## 证据契约（写码前先定；预期一律自摘要机械解析或取在库已锚核）

1. **事件取用面**：`take_anim_requests` 只取 `AnimRequest`、保序、其余事件原序保留、二次取用为空。验收＝脚本域 native 调用序对拍。
2. **挂接＝建精灵**（S8.1–S8.2：`+0x8c(0,0,0)` 后 `+0x90(4,0,0)`）：挂接后环＝`UnitAnim::build_sprite` 直调（R100 已锚 S8 字节门）
   的环；Footman 上＝D 节 `SetUnitAnimation('stand')` 行的环读数 `(0,4,3,[0,1,3])`（摘要机械解析）。
3. **消费站逐帧推进＝契约 5／6**：宿主实例经「native→事件→取用→`draw(now)`」后的逐帧读数（序列字／环深／序列号／delta／时刻／
   计数字／全局钟）＝G 节逐帧读数（`now=` 行机械解析；装载钟取 G0 台架值、首绘 `now`＝F1／G 节首绘毫秒）。
4. **请求次序**：挂接前入队的请求在挂接后紧随建精灵按序施加；媒体缺席／已移除的请求取走即弃；暂存不泄漏。
5. **出生站立＝显式入口**（S8.22–S8.23 两路 `BirthStandSecond` 显式选择，运行期选择条件不猜）：宿主实例上的环＝
   `UnitAnim::request_birth_stand` 直调的环。
6. **姿态字节＝契约 7 有状态采样核**：`Model3dRenderer::pose_vertex_bytes(ctx)` 的位置＝`EntityRenderRegistry::snapshot_at`
   同上下文顶点逐位相同（R100 已锚入口）。
7. **逐实例姿态绘制**：无位组、无 0x40 旗标节点的模型上，逐实例姿态路径的帧字节＝共享缓冲走
   `render_animated_in_sequence`（菜单路径采样核，`sampler.rs` 文档契约：此类模型两核逐位相同）后 `draw_instances` 的帧字节。
8. **两段实例序**：同渲染器「无姿态件＋有姿态件」并存时实例计数入 outcome、两者都到达像素，且与绘制清单里姿态件先后无关。

## 未决与未接项（登记，不猜）

- **行走↔站立切换的触发**（kind 8 事件面、`cur` 语义、速度分量判据）——`SwitchInputs` 仍为显式输入，不拿产品订单态冒充 `cur`。
- **死亡·腐朽·消散四站的生命周期调用点**（`FUN_6f672d60` 站 `0x6f672e65/e98/ea9/ecb` 条件未逐）——宿主只提供模型级请求入口
  （`request(handle, |anim, media| …)` 通用形），不插调用点。
- **出生站立两路的运行期选择条件**（S8.23／S8.30）——宿主提供 `birth_stand(handle, BirthStandSecond)` 显式入口，不自动调用。
- **换模型**（S8.3–S8.4，实参已闭）——场景无换模型路径，不接线；`UnitAnim::change_model` 原语在库。
- **保持门登记方**（未决 1）、**精灵旗标 0x4000000 与 animProps 装载来源**（未决 2）、**深队列等未执行向量**（未决 5）、
  **首帧 delta／显式时间槽写站时序／请求时 RNG 状态**（未决 4）、**对局宿主矩阵与带基**（未决 6）——沿留。
- **暂停⇒全局冻结**（`FUN_6f77a400` 调用方未取证）——不接。
- **对局实例路的 GEOA 绘制门**（部件可见度逐实例求值）——现实例路本就不施 GEOA 门（既有承载），本刀不改、不新增。
- **边界事件队列的其余事件族**在生产长局下仍只增不减（既有缺陷，非本刀面）——登记给账目窗／整合窗。
- **看板臂／节点旗标 0x40 的对局宿主朝向输入**（未决 6 半边）——单位姿态不带看板。

## 文件面出入披露

- `world_entry/drive.rs`（`impl WorldEntryChain` 分文件）：增一个只读用途的 `pub fn unit_attrs_mut()` 访问器——`game_client` 是独立
  bin crate，`WorldEntryChain.script` 为私有字段且无现成访问器；事件取用面须从帧循环触达 `UnitAttrState`。任务书文件面未列此文件，
  属「确需才动、先披露」（沿 HUD-W `world_aux.rs` 同款条款）；同文件无他窗在途。
- `render/world_scene/pose.rs`（新子模块）：任务书文件面列的是 `render/world_scene.rs`；按「超千行文件新增逻辑落子模块」
  把 `UnitPoseLayer` 落到子模块，`world_scene.rs` 只加 `mod pose; pub use …` 与四个只读访问器（`draw_instances`／`instance_of`／
  `model_face`／`WorldModelsGpu::renderer_of_model`）。同理 `render/model3d/instance_pose.rs`（`render/model3d/**` 面内；
  `model3d.rs` 只加两行声明）。
- `world_runtime/unit_anim/mod.rs` 增只读面 `UnitAnim::render_sample_input()`（面内；R100 台架文件的新增面，既有行为不改——
  由测试抓出，见「验证结果·本窗自纠」）。
- `Cargo.toml` 不动（新测试走自动发现）。

## 实现范围（落码后回填）

四件全部接通；拒接／未接见上「未决与未接项」。改动词数＝`git diff --numstat`（`crates/` 内本窗 9 个改动文件＋4 个新文件）：

| 文件 | 改动 |
|---|---|
| `crates/war3/src/world_runtime/unit_attrs/mod.rs`（+15） | ① 事件取用面 `UnitAttrState::take_anim_requests()`：只取走 `AnimRequest` 一族（保序返回 `(unit, AnimRequest)`），其余事件族原序留队 |
| `crates/war3/src/world_runtime/unit_anim/present.rs`（新，303 行） | ①②④ `UnitAnimHost`（进程一份）：`UnitAnimGlobals`＋逐实例 `UnitAnimInstance{entity, media: Rc<UnitMedia>, anim: UnitAnim, load_clock_ms, last_ret}`；`sync`（对账活性集：离场销毁／到场挂接＝`UnitAnim::new`＋`build_sprite`＋紧随施加其暂存请求）；`take_requests`（已挂接 ⇒ 按 R100 桥映射施加；媒体缺席 ⇒ 弃；未入活性集 ⇒ 暂存，`PENDING_MAX_AGE_STEPS=2` 步有界）；`advance`（句柄升序逐实例 `UnitAnim::draw(g, media, now)`）；`step`＝三步合一；`request` 通用模型级入口；`birth_stand` 显式选路入口；`LoadClock::{AtAttach, Fixed}`（缺省 `AtAttach`）；`HostCounts` 审计计数 |
| `crates/war3/src/world_runtime/unit_anim/mod.rs`（+17） | `pub mod present;`；只读面 `render_sample_input()`（序列取 `AnimClock::seq`） |
| `crates/war3/src/render/entity_render.rs`（+50／−30） | ③ `snapshot_ctx` 的契约 7 蒙皮核原样抽成自由函数 `skin_pose(skeleton, vertex_nodes, vertices, ctx) -> (Vec<Xform>, Vec<[f32; 3]>)`，`snapshot_ctx` 改调它；`snapshot_at`／`snapshot` 输出逐位不变（`entity_render_e0235`＋`battle_unit_anim_e0332` 既有向量守） |
| `crates/war3/src/render/model3d/instance_pose.rs`（新，79 行）＋`model3d.rs`（+2） | ③ `POSE_VERTEX_STRIDE`；`Model3dRenderer::pose_vertex_len()`／`pose_vertex_bytes(ctx)`（`skin_pose` 位置＋绑定姿态 UV＋灯项 `[1;4]`；无骨架／着色开／层纹理动画／序列号越界 ⇒ `None`）／`draw_pose_instance(pass, 顶点缓冲, 实例)`（复用管线／索引缓冲／部件绑组，实例段动态偏移） |
| `crates/war3/src/render/frame3d.rs`（+86／−8） | ③ `PoseRef{renderer, buffer}`；`encode_frame`→`encode_impl(.., None)`，新 `encode_frame_posed`／`render_frame_posed`（`poses: &[Option<PoseRef>]` 与 `wm.draws` 平行同序）；每渲染器实例分两段（无姿态件在前走 `draw_instances`、有姿态件在后走 `draw_pose_instance`）；`poses` 空则命令流不变；不给 `WorldModels`／`RenderFrame`／`WorldModelDraw` 加字段 |
| `crates/war3/src/render/world_scene.rs`（+27／−2）＋`world_scene/pose.rs`（新，210 行） | ③ 访问器四件（`draws()` 改由 `draw_instances` 投影）；`UnitPoseLayer`（持 `UnitAnimHost`＋设备／队列＋姿态缓冲表 `BTreeMap<EntityId, PoseBuffer>`＋媒体缓存＋帧戳）：`step(gpu, scene, face, attrs, now_ms) -> PoseStep`（喂活性集 → `anim.step` → 对每个有采样输入的绘制项算姿态字节并写／建顶点缓冲 → 帧戳回收）、`pose_refs(gpu, scene)`（与绘制清单同序）、`pose_of`／`pose_len` |
| `crates/war3/src/world_entry/drive.rs`（+10） | `WorldEntryChain::unit_attrs_mut()` 访问器（文件面外，见上「文件面出入披露」） |
| `crates/war3/src/bin/game_client/windowed.rs`（+36／−3，接线行） | 字段 `unit_face: ScriptUnitsFace`／`unit_pose: Option<UnitPoseLayer>`；tick 前 `update_script_units` 所用的面快照留存；tick 后、`refresh_draws` 之后 `layer.step(g, scene, &unit_face, attrs, ts_ms)`；`WorldModels` 装配前取 `pose_refs`；呈现分岔 `render_frame`／`render_frame_posed`；`exiting` 释放层 |
| `crates/war3/src/bin/game_client/headless.rs`（+47／−5，接线行） | 末帧 `update_script_units` 后留存面快照；GPU 面建立后一次 `layer.step(…, last_ts)`（`last_ts`＝末帧的入口时间戳）；`encode_frame`／`encode_frame_posed` 分岔；PRESENTED 行增 `unit_poses=N` |
| `crates/war3/tests/battle_unit_anim_integrate_e0332.rs`（新，2300 行，12 例） | 验收套件，逐例见「验证结果」 |

零触碰（核对）：`script_runtime/**`、`render/anima/**`、`render/anima_seqclock.rs`、`glue/seqreq.rs`、`render/game_frame.rs`（未需改动）、
`tests/battle_unit_anim_e0332.rs`、任务书禁碰清单全部文件、`Cargo.toml`。

## 验证清单（任务书「验证」段原样抄；终态重跑清单与此做集合差）

- **R100 的 27 个二进制**：battle_unit_anim_e0332、battle_unit_attrs_e0318、entity_render_e0235、entity_model_binding_e0229_e0235、
  anima_seqclock_e0302、anima_sampler_e0302、anima_billboard_e0302、model_palette_e0260、jass_rng_core_e0253、
  native_coverage_audit_e0211、battle_player_trig_geom_e0327、battle_misc_ui_flow_e0328_bridge、game_client_ai_g12_e0330、
  game_host_chain_e0212_e0209、menu_all_screens_seq_e0306、menu_corner_seq_e0306、menu_texanim_e0303、menu_lan_e0325、
  menu_timer_wallclock_e0270、evidence_index_format、menu_panel_alpha_fix_e0307（既有红 1 例：
  warp_top_right_panel_parts_render_nonzero_at_stand，照实留红不改）、menu_layer_flipbook_e0303、menu_layer_alpha_e0303、
  world_scene_e0249、world_scene_e0281、world_scene_threemaps_e0282、melee_stopmap_e0269。
- **因触及 render/model3d、frame3d、game_frame 而必跑**：render_frame3d、render_game_frame、render_world_hud_combined、
  menu_shading_e0304、menu_logo_e0297、menu_cull_e0303、menu_queue_bands_e0303、menu_realmselect_e0166。
- **其余 menu_\* 与 game_client_\* 套件**（`tests/` 下 grep 取全）。
- 停点表：只设 `STOPMAP_OUT`、勿设 `STOPMAP_FRAMES`；以开工 HEAD 纯隔离树取基线再比本窗差。
- `cargo check --workspace --all-targets`；单文件 `rustfmt --edition 2021`；CRLF 文件按既有行尾写并按字节核。
- 全量 `./war3rs.ps1 test`／`build`、`cargo test --workspace`：**不跑**（多窗口令）。

## 验证结果（隔离树取数）

**口径**：2026-12-05 用户令「多窗口开发不要全量跑」——`./war3rs.ps1 test`／`build`、`cargo test --workspace` **全量未跑（多窗口令）**；
只跑定向套件＋触及面 `cargo check`，全部在隔离树（`git archive`＋`testdata` Junction＋本窗文件单向同步、独立 `CARGO_TARGET_DIR`、
只设 `STOPMAP_OUT`）取数。日志 `.local/uanim2-20261205/`（不入库）。

**两基**：基 A＝开工 HEAD `94438d9a`＋本窗文件；基 B＝换基 `e4eac14d`＋本窗文件——收班前 HEAD 中途前移：其间
`2343135f`／`3b159791`／`810ef8b8`／`3b0ec476` 四笔纯文档，`e4eac14d`（22:22，菜单编辑框光标缺陷窗）带 `menuflow`／
`render/frameui`／`glue/widgets.rs` 改动与 `menu_editbox_caret_e0315` 入库，与本窗文件面零交集。换基后机械核对隔离树＝
HEAD＋本窗 9 个改动文件＋4 个新文件，无其他差。

| 读数 | 基 A（`94438d9a`） | 基 B（`e4eac14d`） |
|---|---|---|
| 新套件 `battle_unit_anim_integrate_e0332` | **12/12** | **12/12** |
| 同域定向二进制数／过／红 | **60／413／1** | **61／420／2** |
| 纯 HEAD 基线（未叠加本窗文件） | 59／401／1（对基 A 逐二进制差＝仅新套件） | 未另取（对基 A 逐二进制差＝新增 `menu_editbox_caret_e0315` 8 过＋下述环境红 1 例） |
| 产品红 | `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（part#9 像素数 2991≠2990，既有红照留不改） | 同左（唯一产品红） |
| 环境红 | — | `evidence_index_format::链接_格式与详情档在档`（报「E-0334 详情档缺失」＝本窗换基时只把索引取到新 HEAD、`docs/evidence/e0334.md` 等非 crates 文件未同步进隔离树；补齐后复跑 5/5，终稿账目再跑 5/5〔`index-rerun.log`／`index-final.log`〕） |
| 停点表 `melee_stopmap_e0269` | 4/4；`stops.tsv`×4 与 `stopmap_aggregate.tsv` 对纯 HEAD 基线逐字节相同（61 件中差仅 `frames.tsv` 墙钟列、`meta.txt` 墙钟毫秒、`stopmap.md` 计时格与输出目录名） | 同左 |
| `cargo check --workspace --all-targets` | 零错（2m27s） | 零错（1m14s） |
| 单文件 `rustfmt --edition 2021 --check` | 13 个触及文件 diff 0；行尾形保持（CRLF 盘面件 CR==LF、LF 件 CR=0） | 同 |
| clippy（触及面定向） | 本窗新增／改动行零命中；触及文件内既有告警 3 处为 HEAD 旧代码行 | 同 |
| R100 套件 `battle_unit_anim_e0332` | 19/19（文件零触碰，逐位不变） | 19/19 |
| native 覆盖审计 | 零变化（本刀零 native 改动） | 同 |

- **先红后绿**：新套件先于实现落盘——`red-before-impl.log` 红读数＝35 处编译错（引用当时尚不存在的接口）；实现落盘后
  `t1–t4.log` 转绿、`final.log`／`final2.log` 12/12。
- **清单集合差**（任务书原样清单 vs 实跑）：并集 60（基 A）＝点名 27 ∪ 必跑 8 ∪ 在库 `menu_*`／`game_client_*` 38 件 ∪ 新套件，
  差集空；基 A 时 `menu_editbox_caret_e0315` 为他窗在途未入库件（不在 HEAD、未跑），基 B 并入＝61。
- **本窗自纠（测试抓出，如实记档）**：① c6 首跑红「now=103033 无采样输入」——R100 `UnitAnim::sample_input` 读请求环侧序列字，
  回绕／弹头帧（序列字回置 0xfffe）返回空，直接用于呈现则每次循环回绕丢一帧；按 G 节 `sw=fffe` 帧行 `idx`（动画对象
  `[+0x58]` 态字节，摘要 `e0332-unitanim-emu.txt` 第 97／101／103／107 行等）增只读面 `render_sample_input`（`AnimClock::seq` 域），
  登记新观察 17（推断级）。② c7 着色开反证臂撤除——`set_scene_shading` 对无法线合成网格 panic（`render/model3d/shading.rs`，
  既有产品行为），姿态面对着色开渲染器不产姿态字节；保留无骨架反证。③ c2 用例自身时间笔误（在 12346 推进却按 12345 判），
  改用例不改产品。
- **产品入口无头实跑**（基 B 自产 `game_client.exe`，Booty Bay 8 帧，`headless-probe.log`）：
  `PRESENTED quads=18 textures=4 coverage=450533/480000 terrain=1 model=0 anim=0 world_instances=2011 unit_poses=59`、EXIT=0——
  呈现步在产品入口上真有姿态产出（59 个脚本单位实例走逐实例姿态缓冲，其余绘制实例沿共享缓冲）。
- **未做的验证（如实）**：窗口化入口 `windowed.rs` 的接线只经 `cargo check`／clippy／rustfmt，未做运行期执行（任务书
  「本刀不产屏上截图、不跑 menu_preview」）；屏上像素对拍不在本刀面（E-0332 未决 6）；零 War3.exe 启动／attach、零 REA job。

逐套件读数（`p/f`＝过／败；基 A＝`final.summary.txt`、基 B＝`final2.summary.txt`，`evidence_index_format` 基 B 主跑 4/1 后复跑 5/0）：

```
binary                              base A  base B
anima_billboard_e0302               A 8/0     B 8/0   
anima_sampler_e0302                 A 14/0    B 14/0  
anima_seqclock_e0302                A 14/0    B 14/0  
battle_misc_ui_flow_e0328_bridge    A 13/0    B 13/0  
battle_player_trig_geom_e0327       A 6/0     B 6/0   
battle_unit_anim_e0332              A 19/0    B 19/0  
battle_unit_anim_integrate_e0332    A 12/0    B 12/0     <- new suite
battle_unit_attrs_e0318             A 7/0     B 7/0   
entity_model_binding_e0229_e0235    A 9/0     B 9/0   
entity_render_e0235                 A 9/0     B 9/0   
evidence_index_format               A 5/0     B 4/1      <- base B main run 4/1 (env red); rerun 5/0
game_client_ai_g12_e0330            A 11/0    B 11/0  
game_client_entry                   A 8/0     B 8/0   
game_client_menu                    A 11/0    B 11/0  
game_client_menu_mouse              A 9/0     B 9/0   
game_client_script                  A 7/0     B 7/0   
game_host_chain_e0212_e0209         A 5/0     B 5/0   
jass_rng_core_e0253                 A 15/0    B 15/0  
melee_stopmap_e0269                 A 4/0     B 4/0   
menu_all_screens_seq_e0306          A 5/0     B 5/0   
menu_band_order_e0274               A 11/0    B 11/0  
menu_bg_material_table_e0303        A 3/0     B 3/0   
menu_campaign_scroll_e0322          A 5/0     B 5/0   
menu_corner_layers_e0306            A 3/0     B 3/0   
menu_corner_seq_e0306               A 7/0     B 7/0   
menu_cull_e0303                     A 5/0     B 5/0   
menu_de_consume_e0277               A 6/0     B 6/0   
menu_editbox_caret_e0315            A -       B 8/0   
menu_lan_e0325                      A 8/0     B 8/0   
menu_lan_ingame_e0325               A 5/0     B 5/0   
menu_lan_subscreen_e0331            A 19/0    B 19/0  
menu_layer_alpha_e0303              A 4/0     B 4/0   
menu_layer_flipbook_e0303           A 9/0     B 9/0   
menu_logo_e0297                     A 4/0     B 4/0   
menu_maplist_e0316                  A 5/0     B 5/0   
menu_maplist_ui_e0317               A 5/0     B 5/0   
menu_nav_e0270_e0271                A 9/0     B 9/0   
menu_options_widgets_e0315          A 6/0     B 6/0   
menu_panel_alpha_e0307              A 1/0     B 1/0   
menu_panel_alpha_fix_e0307          A 2/1     B 2/1      <- known red (part#9 2991!=2990)
menu_panel_geom_e0307               A 1/0     B 1/0   
menu_particles_e0326                A 8/0     B 8/0   
menu_queue_bands_e0303              A 5/0     B 5/0   
menu_realmselect_e0166              A 4/0     B 4/0   
menu_resource_provenance            A 1/0     B 1/0   
menu_shading_e0304                  A 10/0    B 10/0  
menu_skirmish_deep_e0321            A 4/0     B 4/0   
menu_sp_closure_e0329               A 6/0     B 6/0   
menu_sp_pages_e0320                 A 4/0     B 4/0   
menu_texanim_e0303                  A 6/0     B 6/0   
menu_texs_wrap_e0303                A 1/0     B 1/0   
menu_text_emission_e0315            A 2/0     B 2/0   
menu_timer_wallclock_e0270          A 5/0     B 5/0   
model_palette_e0260                 A 5/0     B 5/0   
native_coverage_audit_e0211         A 15/0    B 15/0  
render_frame3d                      A 9/0     B 9/0   
render_game_frame                   A 4/0     B 4/0   
render_world_hud_combined           A 4/0     B 4/0   
world_scene_e0249                   A 5/0     B 5/0   
world_scene_e0281                   A 4/0     B 4/0   
world_scene_threemaps_e0282         A 2/0     B 2/0   
```

## 账目（收班回填）

| 档 | 落点 |
|---|---|
| `docs/evidence/e0332.md` | 文末追加「消费注记二」：四件逐项落点表／两入口接线／方案取舍／有意口径六条／未接项沿留／本窗自纠／新观察 17／验证（两基） |
| `docs/EVIDENCE.md` | E-0332 行：开发列增「呈现整合已接」、增补列增 token「消费注记二＝呈现整合（AnimRequest消费站＋逐实例姿态）」（`evidence_index_format` 5/5） |
| `.zcode/plans/battle-parity-ledger.md` | 追加 R104 节（号位顺延自 R103；追加前重读末节） |
| `docs/TRACKS.md` | 四处：TR-BATTLE 节 R100「已落码」条未接项句／R98 条对应句／「台账末节索引」对局行末节句（句首插入本窗一条、旧文保留）／「前沿与下一入口」行句首⓪（同）；提交走 HEAD 重建 blob（盘面有他窗在途行） |
| `docs/matrix.md` | 「动画求值带重定位…」行：证据列增呈现接线落码、未决列收窄（状态列未动——该行 U-C 仍沿留，沿 R100 口径） |
| `README.md` | 对局线句：「对局实体呈现接线未落」→已落码待验（R104）＋沿留项改写 |
| 本任务记录 | 「实现范围」「验证结果」「账目」三节回填＋「文件面出入披露」补两条 |

**提交与提交后自纠（如实记档）**：代码＋账目首笔 `81752543`（父 `e4eac14d`，20 文件）。自查发现该笔的 `docs/TRACKS.md`——
共享文档 blob 自 HEAD 重建——在「前沿与下一入口」行 R104 句里留有两个读数占位符 `{NB}`／`{PB}`（盘面一直是实数 61／420；
blob 生成路径未走占位符替换；`git show HEAD:<档> | grep '{NB}\|{PB}'` 七份入库文档仅此一处）——已补纯文档修正提交
`47076e40`（TRACKS 一行）。教训：共享文档走「HEAD＋替换串」生成时，替换串里的占位符必须在生成路径上替换，并在入库前对
HEAD blob 复核一遍。
