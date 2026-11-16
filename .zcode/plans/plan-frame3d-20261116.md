# 计划：正式 RenderFrame 数据组合（frame3d）——2026-11-16 写码窗

## 目标

建立正式 RenderFrame 数据组合层：Terrain → Model → HUD **固定绘制序**、
**单一 encoder/单一帧目标**、 adverse 输入全**结构化失败**（CPU 前置检，
失败帧零提交）。本窗只做组合，不做主链状态推进（不持钟/不碰
runtime_host/world_entry/menu_preview）。

## 证据 ID（全部既有，零新取证——写码窗禁投 REA job）

- **E-0212 刀15**（`docs/evidence/e0212.md` 续刀段）：terrain_gpu 结构化
  绘制输入+诊断编码；空地形拒绝门=`TerrainGpu::new` 上游既有面。
- **E-0235 刀2/3/10**（`docs/evidence/e0235.md`）：model3d 静态绑定姿态+
  纹理化（replaceable≠0 灰阶回退=刀3 设计）+CPU 蒙皮动画面
  （render_animated，时间值由调用方供给）。
- **E-0216 事实①④**（`docs/evidence/e0216.md`）：呈现环合成序
  clear→内容→present——组合层三 pass 同形（清屏恒在首 pass）。
- **E-0135 / ADR-0002 §3+审定点②**：WARP 软件适配器离屏验证+双 run
  字节级稳定口径。

## 资源/REA 依赖

零 REA job。GPU 验证=WARP 离屏（`render_terrain_gpu_e0212`/`
render_direct_e0216` 同款 `warp_device` 门+SKIP_ENV 标记）；WARP 激活
配方=PATH 剥 `C:\Program Files (x86)\Windows Kits\10\bin\10.0.19041.0\x64`
（e0107 归因链）。

## 实现范围（允许清单内）

1. **新增 `crates/war3/src/render/frame3d.rs`**：
   - `RenderFrame<'a>`：一帧层输入（terrain `Option<&TerrainGpu>`、
     `ModelSlot`{Absent/Attached/RequiredMissing}、`model_anim_ms:
     Option<f32>`〔时间值调用方供给，本层不持钟〕、hud `&DrawList`+
     纹理表）。
   - `Frame3d`：组合器（持有 `GpuUiRenderer`+深度纹理缓存
     〔Depth24Plus，按目标尺寸重建〕；`encode_frame` 返回
     `(CommandEncoder, FrameOutcome)`，`render_frame`=encode+submit）。
   - 固定序三 pass 同一 encoder/目标视图：①地形（恒 `Clear(clear)`；
     无地形=清屏空 pass）→②模型（`Load`+深度清 1.0，E-0216④同形）→
     ③HUD（`Load`，GpuUiRenderer 直绘）。
   - `Frame3dError` 结构化失败面：`TargetFormatMismatch`/
     `LayerFormatMismatch{layer}`（Terrain/Model/Hud 三层身份）、
     `ModelMissing`（RequiredMissing=帧契约要求模型层而渲染器缺席，
     装载失败上抛面）、`ModelEmpty`（挂接但零部件/零索引）、
     `ModelTextureMissing`（部件纹理槽越界载荷表——**帧级检不静默白贴图
     回退**；renderer 内灰阶仅对 texture_slot=None 的 replaceable 部件）、
     `Hud(FrameRenderError)`（quad 纹理越界前置复检=gpu_ui 绑定面同款）、
     `Terrain(TerrainGpuError)`（draw 面传播位）。
   - 空 terrain 拒绝在 `TerrainGpu::new` 上游门（组合层无从挂接空地形
     ——测试锁链演示）；空 HUD DrawList 合法（清屏帧）。
2. **`crates/war3/src/render/model3d.rs` 增量**：纯加访问面（不改既有
   签名——menu_preview 零破坏）：`format()`/`part_count()`/
   `part_texture_slots()`/`texture_payload_count()`/`draw_vertex_count()`/
   `draw_index_count()`（构造时保留 mesh.parts 槽表/几何计数/纹理数）。
3. **`crates/war3/src/render/terrain_gpu.rs`、`anima.rs`**：预计零改动
   （draw/format/index_count 与 Skeleton::build 既有面足够）。
4. **`render/mod.rs` 最小接线（本窗单独认领）**：仅 `pub mod frame3d;`
   +re-export 两行——模块注册必需，非公共接线改形。
5. **测试 `crates/war3/tests/render_frame3d.rs`**（WARP 离屏）：
   - **序=字节判别**：T+M==M-only（模型全覆盖——模型在地形后）；
     T+M+H==H-only（HUD 全覆盖——HUD 最后）；T+H 半屏直检（左半=HUD
     纯色字节、右半=地形诊断右半编码——手工字节）。
   - **地形过组合层==CPU oracle**：1×1 格网、目标=2×1 诊断尺寸，
     全帧==`diagnostic_encode_pixel`。
   - **双 run 字节稳定**（WARP 确定性）：全栈两跑逐位全等+sha256。
   - **动画面经组合层**：合成 MdlxModel 骨架（1 骨 KGTR 位移 0→2000ms），
     t=0 vs t=2000 帧字节互异、同 t 双跑全等、outcome.anim_applied=Some。
   - **失败面**：ModelMissing/ModelEmpty/ModelTextureMissing/Hud
     TextureMissing/LayerFormatMismatch(terrain·model)/TargetFormat
     Mismatch/空地形上游门（TerrainGpu::new Err 链演示）。
   - **合法空帧**：三层全空+空 DrawList → Ok、全帧=clear 字节、outcome
     全 false。
6. **Pending（未证不实现，沿各层登记沿留——不添加默认行为）**：相机
   投影/fov 逐域语义、光照、剔除/绕序、材质混合（AlphaMode 方程）、
   地形纹理链路/分层/裁剪。诊断编码色=验证面编码，**不是原版地形/模型
   外观**。

## 不做

- 不改 runtime_host.rs / world_entry.rs / menu_preview.rs / gpu_ui.rs /
  frameui 域；不改 Model3dRenderer 既有构造签名（menu_preview 零破坏）。
- 不宣称 3D 对局/菜单呈现完成（交付边界=证据约束的组合层+离屏验证面）。
- 不投 REA job；发现证据空洞→登记未决退场。

## 未决项（本窗登记）

- 相机/光照/剔除/材质混合语义（上 Pending 段，归后续取证刀）。
- 呈现环接线（surface 集成/present 门）归后续集成窗——本层 `render_frame`
  的 submit 面即预留接缝。
- HUD 层 sRGB 变体（gpu_ui 限制 2 同款边界）在组合层的回环验证归
  TR-HARNESS 面。

## 验证结果（收班回填，2026-11-16）

**验证环境**：主树联测被他窗未跟踪在途件 `crates/war3/src/bin/game_client.rs`
（帧驱动窗半成品，编译红）挡住全部联测目标的 bin 编译面——按既有配方走
**冻结 worktree 隔离验证**（`89c10fd4` + 本班四面文件 + testdata Junction +
隔离 `CARGO_TARGET_DIR`；验证毕 Junction 以 cmd rmdir 拆除、树已清）。

- `cargo check -p war3 --all-targets`（冻结树）：**零错误**；余警=
  devchain/tick_runtime/glue_bnet 在档基线族（他窗面），**本班文件零警告**
  （model3d.rs 既有死字段警随本班收口：`vertex_stride` 删除、`uniforms`
  加资源持有注记）。
- **`render_frame3d` 8/8 WARP 真跑**（PATH 剥 Windows Kits 配方，exit=0）：
  - 序=字节判别三测过（T+M==M-only / T+M+H==H-only / T+H 半屏全手工字节）；
  - 地形过组合层==CPU oracle 逐字节（2×1 目标）；
  - 双 run 逐位全等，全栈 16×16 **sha256=
    `4bdda4935b5b85b6db3aaad34ab60d953346e9824cb742b1b36ecf0e19f28999`**；
  - 动画面：t=0 与 t=1000 互异+同 t 双跑全等+`anim_applied=Some(t)`；
  - 失败面八例全拒（ModelMissing/ModelEmpty/ModelTextureMissing/
    HudTextureMissing/LayerFormatMismatch×2/TargetFormatMismatch/
    空地形上游门）；
  - 合法空帧=清屏字节 [51,102,153,255] 全帧。
- 同域回归（WARP 配方）：`render_direct_e0216` **20/20**（mod.rs 触碰面）、
  `render_terrain_gpu_e0212` **4/4**（三图 sha256 与 e0212 在档锚全值复现：
  7ff42687…/63fe3d77…/5aab0f2a…）、lib `render::` 单测 **13/13**。
- rustfmt 触及四文件 clean。
- **实现中途缺陷披露**：`RequiredMissing→ModelMissing` 前置检首版漏写
  （validate 只写了 Attached 臂），`failure_faces` WARP 首跑即抓（Ok 而非
  Err）——当场修复后 8/8；结构化失败面测试先行的价值实证一例。
- 全量 `war3rs.ps1 test` 未跑：主树 game_client.rs 在途挡；触及面+同域
  回归+check 全绿为本班验收口径（他窗半成品挡 lib 先例沿用）。
