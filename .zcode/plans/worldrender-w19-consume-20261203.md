# W19-W 纯消费写码窗任务记录（世界渲染与模型资产线 `worldrender w44⑱`）

- **日期**：2026-12-03
- **窗口类型**：纯消费写码窗（零 REA job、零 War3.exe 启动/attach、零视觉推断）
- **开工基线**：`HEAD == origin/main == ed025d1b0fb57c2ae8be987caeccc246a16f57d7`（含 W18-EV `64be3ff7`）
- **目标二进制**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **权威证据与探针**：
  - `E-0235`（`docs/evidence/e0235.md` 增补·W18-EV 事实㊹–㊻：`RIBB` 全链与五处结构勘误 + `CGxuLight+0x28` `f32` `CPriorityQ` 终裁）
  - `E-0300`（`docs/evidence/e0300.md` 增补十四 A–E：岸波/渲染树四体与两处勘误 + `GEOSET_UNSUPPORTED` 三静态空洞销案 `8→5`）
  - `E-0326`（`docs/evidence/e0326.md` 增补一 事实⑥–⑦：全局粒子密度偏好 `pref_id=11` 映射表与 `PRE2`/`PREM`/天气/`RIBB` 零消费边界）
  - 探针与摘要：`evidence/parsers/e0300_w18_ribb_geoset_probe.py`、`evidence/summaries/e0300-w18-ribb-geoset-probe.txt`（sha256 `4f780574d55ffd697edcd6ef5d77f24632ac74857c02d84b0f4c23a2d8e2f987`，`PASS=97 / FAIL=0`）
- **并行避让**：不触碰 `world_runtime/`、`script_runtime/`、`menuflow/`、`glue/`、`render/frameui*`、`battle-parity-ledger.md`、`menu-parity-ledger.md`、`docs/evidence/{e0213,e0323,e0329,e0257,e0258}.md`。

## 1. 目标

按 W18-EV（`64be3ff7`）闭合的四面契约逐条落地消费代码与确定性对拍测试：
1. **Q1（`E-0235` 事实㊹–㊻）**：修复 `render/ribbon.rs` 五处结构偏差（MDX `0x168` 静态尾与 `KRCO (B,G,R)`、`19b0e0` 实参与 `TSGrowableArray<CGxMat>` 层表、`19ade0` 格 UV、`19c3a0`/`19ae90`/`19b430` 节点 3×4 世界矩阵与三次 Hermite、`19c520` 正号重力与老化 UV、`19c140` 256 字节 alpha 原版 f32 精度怪癖）并修复 `render/scene_lights.rs` `CGxuLight+0x28` `weight: f32` 与 1-based `CPriorityQ`（`type==0` 优先 + `f32 >=`）。
2. **Q2（`E-0300` 增补十四 A–C）**：在 `render/terrain_water_geom/shore_sprite.rs` 落 `FUN_6f77a360→6f77a1e0→6f77ba30` 动画步进（循环欧氏取模/非循环 `bit31` 钳位/回调返 0 早退与三类发射器 `dt_sec` 广播）、`FUN_6f12e120` `T·R·S` 与 `FUN_6f12f0a0`（`cam_eye`/`cam_target` 实参真身）、修正 `ShoreSpriteEntry+0x10 = angle_rad` 与 `0x6fb66e34 = CNullStatus`（按真实 MDX 路径加载），并落 `FUN_6f0e34b0`/`6f0e35b0` 材质脏比对与 13 参顶点流边界（对齐地面/水体/RIBB）。
3. **Q3（`E-0300` 增补十四 D）**：新增 `render/terrain_blight_conv.rs` 落码 `ConvPath`（`6f705090`/`6f705120` 线框模式 3/4/直通与 `6f73de40` `bit6 & !bit15` 门）、`InlineEntryBand`（瘟疫地面叠加层 `tile_id=0xfe`、`TileSets` 纹理装载与回退、`ctx+0x1d8=(W>H)`、`rec+0xc bit2`、`6f715510` 扩展变体映射、双路 `ctx+0x970 & 0x400` 门）、`TileVariantFlagSource`（`6f6fe930` `EDX=W, stack=H` → `(W as i32) > (H as i32)`），并在 `render/terrain_geoset.rs` 销案此 3 项（`GEOSET_UNSUPPORTED` `8 → 5`）。
4. **Q4（`E-0326` 增补一）**：在 `prefs/apply.rs` 公开粒子密度映射与伴随 4 开关（`0→0.25f`、`1→0.50f`、`2→0.90f`、`else→1.00f`、`[0.0,1.0]` 守卫、`+0x970 bit11/12/13` 与 `+0x964` 岸波门、天气密度 `[0x6fb6a73c]` 与脏标），并接入 `render/particle2.rs`（`PRE2`）与 `render/particles.rs`（`PREM`）；**严禁接入 `render/ribbon.rs`**。

## 2. 证据契约与验收输入/预期

### Q1 `RIBB` 与 `CGxuLight`（`E-0235` 事实㊹–㊻）
- `RibbonConfig::from_mdx_ribbon` 解析 `model::RibbonEmitter`（`0x168` 静态尾：静态色 `(R,G,B)` 打包 `0xAARRGGBB`，`KRCO` 按 `(B,G,R)` 解包调用 `set_color_krco`）。
- `configure`（`19b0e0`）：`emission_rate = emission_rate.ceil()`、`lifespan = lifespan.max(0.25)`、`inv_lifespan = 1.0 / lifespan`、`du = (u1 - u0) / cols`、`dv = (v1 - v0) / rows`、`cap = ((emission_rate * lifespan).ceil() + 2.0) as u32`、材质层表 `Vec<RibbonMaterialLayer>`（每层含 `cgx_mat: [u32; 6]`、`tex_id`、`unshaded: bool`）。
- `set_texture_slot`（`19ade0`）：`rows=2, cols=4, uv=(0.1,0.2,0.9,0.8)` 在 `slot ∈ {0,3,5,7}` 逐位命中 `model_ribb_19ade0`。
- `set_color_krco`（`19c140`）：`256/256` alpha 字节精确复现 `int(f32(f32(f32(a * 255.0) * 255.0) + 0.5)) & 0xff`，63 个 `a>=131` 奇数偏移（含 `255→0x00`）。
- `set_node_matrix`（`19c3a0`）→`prepare_hermite`（`19ae90`）→`emit_edge`（`19b430`）：`mat0/mat1` 逐位命中 `v0=[10.25, 17.2, 28.85]`、`v1=[10.25, 31.6, 36.05]`、`head=1`。
- `update`（`19c520`）：2 帧 `dt=0.1s`、`g=+100.0`、`emission_rate=20`、`lifespan=0.5` 精确命中 `head1=2, z1=10.0, z2=12.0 (dz=+2.0), age2=0.15, u2=0.65`。
- `build_draw_batch`（`19bc20`）：外层循环按 `materials.len()` 绑定 `CGxMat`（`6f0e34b0`）并按 `unshaded` 分流色槽。
- `CgxuLight`（`scene_lights.rs`）：`weight: f32`、`light_type: u32`（`0=Directional`），`LightPriorityQueue` 1-based 二叉堆对 `specs=[P_lo(-1), P_hi(5), D_a(2), P_tie1(5), P_neg2(-2.5), D_inf(+inf)]` 弹出序精确命中 `D_inf, D_a, P_hi, P_tie1, P_lo, P_neg2`。

### Q2 岸波四体与设备流边界（`E-0300` 增补十四 A–C）
- `step_model_anim`（`6f77a360→6f77a1e0→6f77ba30`）：循环 `[1000,2000]` `1800+500→1300` 且 `RIBB dt_sec = 0.5f` 返 `true`；非循环 `1800+500→2000` 置 `bit31 (0x80000001)`、回调返 `false` 早退返 `false` 且不写 `RIBB dt_sec`。
- `build_sprite_trs_matrix`（`6f12e120`）：`|1e-7| < 2^-22` 跳过旋转、`π/2` 绕 Z＋缩放 `2.0` 命中 `Col0=(0,2,0), Col1=(-2,0,0), Col2=(0,0,2), Pos=(10,20,30)`；`apply_sprite_xform`（`6f12f0a0`）以 `|scale-1.0| >= 2^-20` 置/清 `bit2`，字段正名为 `cam_eye` / `cam_target`。
- 勘误修复：`ShoreSpriteEntry.angle_rad`（`+0x10`）；`CNULL_STATUS_GLOBAL_VA = 0x6fb66e34`（虚表 `0x6f96176c`），`ShoreSpriteCreation` 记录真实 `model_path` 与 `null_status_va`。
- 设备边界：`GxMatShadowState::apply`（`6f0e34b0`/`6f0e5840`）相同 6 dword 置脏 `0`、改第 6 dword 置脏 `1`；`build_vertex_stream_submit`（`6f0e35b0`/`6f0f17a0`）对空指针清零步幅、自增批计数、填缺省哨兵 `(0,1,0)` / `0xffffffff`，对齐地面/水体/RIBB 三路。

### Q3 `GEOSET_UNSUPPORTED` 8→5 销案（`E-0300` 增补十四 D）
- `ConvPath`：`wireframe_gate(ctx_flags)` 精确判定 `(flags & 0x8000) == 0 && (flags & 0x40) != 0`；`convert_wireframe_indices`（`6f705120`）精确命中 `mode=3 [10,20,30]→[10,20,20,30,30,10]`、`mode=4 [0,1,2,3]→[0,1,1,2,2,0,2,1,1,3,3,2]`、`mode=1 [5,6,7,8]→直通`。
- `InlineEntryBand`：`blight_variation_expand`（`6f715510`）对 `v ∈ {0,1,7,15} × seed ∈ 0..20` 共 80 组向量 100% 命中；`build_blight_inline_band` 检查 `rec+0xc bit2`、`ctx+0x1d8=(W>H)`、`ctx+0x970 & 0x400` 门与 `tile_id=0xfe` / 回退 `6f703410(2,1)`。
- `TileVariantFlagSource`：`tile_variant_flag_from_dims(w, h)` 对 `512×256→true`、`256×256→false`（`EDX=W > stack=H`）。
- 注册表：`GEOSET_UNSUPPORTED.len() == 5`，仅保留 `NoGroundGateWriter`、`UvParamRuntime`、`SortedListPath`、`ShadowProjection`、`VisibilityOrder`。

### Q4 全局粒子密度偏好（`E-0326` 增补一）
- `particles_scale`：`0→0x3e800000 (0.25)`、`1→0x3f000000 (0.50)`、`2→0x3f666666 (0.90)`、`3/-1→0x3f800000 (1.00)`；4 伴随开关 `bit11=(val as u32 >= 2)`、`bit13/shore/bit12=(val != 0)`。
- `ParticlesPrefState`：未应用态初值 `1.0f`；`set_density_checked`（`6f19a2c0`）对 `-0.1` / `1.1` 返回 `false` 且保旧值，对 `0.75` 返回 `true` 且写回；`apply_particles_pref` 同步写天气密度与脏标。
- 跨发射器边界：`Particle2Emitter`（`PRE2`）与 `PremRing`（`PREM`）在发射路径乘 `density_scale`（缺省 `1.0f` 保既有回归零漂移）；`RibbonEmitter`（`RIBB`）零消费 `density_scale`。

## 3. 未决项（沿留，不猜）

- `GEOSET_UNSUPPORTED` 剩余 5 项均属运行期/非静态边界（`NoGroundGateWriter`、`UvParamRuntime`、`SortedListPath`、`ShadowProjection` J6 他机像素、`VisibilityOrder`），原样保留；
- `E-0326` 未决②（角层与对局单位模型 `PRE2` 接入）沿留后续消费窗；
- `FUN_6f77b8a0`（全局序列取模）在 `step_model_anim` 中以显式可选回调/全局序列切片承载，不猜测未取证宿主态。

## 4. 实现范围

- 更新：`crates/war3/src/render/ribbon.rs`
- 更新：`crates/war3/src/render/scene_lights.rs`
- 更新：`crates/war3/src/render/terrain_water_geom/shore_sprite.rs`、`crates/war3/src/render/terrain_water_geom.rs`；新增：`crates/war3/src/render/terrain_water_geom/anim_device.rs`
- 新增：`crates/war3/src/render/terrain_blight_conv.rs`
- 更新：`crates/war3/src/render/terrain_geoset.rs`、`crates/war3/src/render/mod.rs`
- 更新：`crates/war3/src/prefs/apply.rs`、`crates/war3/src/render/particle2.rs`、`crates/war3/src/render/particles.rs`
- 新增：`crates/war3/tests/render_w19_ribb_geoset_prefs.rs`
- 同步既有世界渲染测试：`crates/war3/tests/{scene_lights_e0235,render_shore_light_ribb_w17,render_terrain_water_e0300,render_terrain_w13_e0300,render_terrain_cliff_shadow,render_terrain_cliff_band,render_terrain_geoset_source}.rs`
- 文档同步：`docs/evidence/{e0235,e0300,e0326}.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/worldrender-parity-ledger.md`。

## 5. 验证结果

- **口径声明**：聚焦口径，全量未跑（遵循 `war3rs-verification-scope-focused`）。因主目录存在并发窗口在途修改，所有编译与回归验收均在基于 `HEAD=0bb441c2` 仅叠入 W19 26 个文件的纯净隔离树 `.local/w19-iso/` 完成，验毕已安全拆除 `testdata` Junction 并清理目录。
- **格式与行尾检查**：
  - 18 个 W19 Rust 叶子文件 `rustfmt --edition 2021 --check`：**EXIT=0**（未触碰 `render/mod.rs` 避免递归格式化邻模块）；
  - 全部 26 个文件行尾核对与 `HEAD` 逐档一致（`render/mod.rs`、`docs/evidence/e0300.md` 保持纯 CRLF，其余 24 档纯 LF）。
- **全目标静态编译**：`cargo check --workspace --all-targets`：**EXIT=0**（W19 零新增编译告警）。
- **库内单测（W19 域）**：`cargo test --workspace --lib -- render::ribbon:: render::scene_lights:: render::terrain_water_geom:: render::terrain_blight_conv:: render::terrain_geoset::tests::unsupported_registry_pinned prefs::apply::`：**11 passed / 0 failed**。
- **13 套聚焦集成测试（合计 98 passed / 0 failed）**：
  - `render_w19_ribb_geoset_prefs`：**6 passed / 0 failed**（W18 摘要 sha256 与 `PASS=97`、Q1 RIBB 5 勘误 + 256 alpha 怪癖 + `CGxuLight` f32 堆、Q2 动画步进/TRS/两勘误/GX 包装、Q3 `GEOSET_UNSUPPORTED` 8→5 + 线框 + 80 组瘟疫向量 + W>H、Q4 四档密度 + 4 伴随开关 + PRE2/PREM + RIBB 零消费）
  - `render_shore_light_ribb_w17`：**5 passed / 0 failed**
  - `scene_lights_e0235`：**3 passed / 0 failed**（含手算笔误 `14.0 -> 14.75` 修正）
  - `render_terrain_water_e0300`：**7 passed / 0 failed**
  - `render_terrain_w13_e0300`：**7 passed / 0 failed**
  - `render_terrain_cliff_shadow`：**16 passed / 0 failed**
  - `render_terrain_cliff_stategl`：**4 passed / 0 failed**
  - `render_terrain_cliff_band`：**8 passed / 0 failed**
  - `render_terrain_geoset_source`：**5 passed / 0 failed**
  - `menu_particles_e0326`：**8 passed / 0 failed**
  - `particles_e0235`：**7 passed / 0 failed**
  - `prefs_apply_e0127`：**17 passed / 0 failed**
  - `evidence_index_format`：**5 passed / 0 failed**
