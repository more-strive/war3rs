# 任务记录：渲染链三接线收口刀（2026-11-16，写码窗·纯消费零新 REA job）

## 目标

P1 渲染与资产消费链的三件在档接线请求收口（全部消费已落码面，零新证据）：

1. **entity_render lib 晋升**——`plan-entity-render-20261116.md` 尾「晋升请求」：
   `render/mod.rs` 增 `pub mod entity_render;`+再导出，模块内 `war3::` 前缀改写
   `crate::`，测试撤 `#[path]` 双编译改正式引用。
2. **menu_preview 提交带审计行**——e0234.md 审计刀消费注记沿留：「审计面消费方
   接线（menu_preview 每帧审计行输出）归呈现窗」。`submit_audit_e0234` 纯函数
   已在 `render/frameui/backend.rs`，零像素路径改动。
3. **menu_preview 纹理 epoch 接线**——E-0216 资源生命周期刀D 沿留：「menu_preview
   接线 epoch 供给与 ensure_format 消费节奏（纹理装载段天然为 epoch 边界）归其
   单写者窗」。`GpuUiRenderer::set_texture_epoch` API 已在，本刀只接线。

## 证据 ID（全部在库只读消费）

- E-0235（刀2/3/4/10·⑤班：model3d/anima/ModelMesh/骨架——entity_render 依赖面）；
- E-0229 增补十二（EntityId 锚）；E-0231/E-0212（tick 时间显式输入纪律）；
- E-0234 k..l 轮（提交带实现面+GL 槽 28 发射形状+`SubmitBandStats` 统计域）
  与审计刀（`submit_audit_e0234` 等价形状派生，含 glFinish 门=设备读数输入位）；
- E-0216 消费注记四（刀D 跨帧 bind group 缓存 epoch 显式契约——`set_texture_epoch`
  /`disable_texture_cache`/`texture_epoch`；违约后果=陈旧绑定）；
- E-0012（`FUN_6f0f0cc0` this+0x504 位 0x20 → wglSwapLayerBuffers : glFinish 双分支
  ——审计行 finish-gate 列的原版语义源）。

## 实现范围（允许文件清单）

- `crates/war3/src/render/mod.rs`（刀1：模块注册+再导出）
- `crates/war3/src/render/entity_render.rs`（刀1：前缀改写，语义零改动）
- `crates/war3/tests/entity_render_e0235.rs`（刀1：撤双编译）
- `crates/war3/Cargo.toml`（刀1：`[[test]]` 注册 required-features=["render"]，循
  frameui_e0216 先例）
- `crates/war3/src/bin/menu_preview.rs`（刀2+3：每帧审计行+epoch 边界接线）

## 刀2 设计要点（SUBMIT-AUDIT 行）

- 每呈现帧对当前屏 `slot.list` 调 `submit_audit_e0234`，输出结构化行：
  `SUBMIT-AUDIT screen=… quads=… textures=… runs=… draws=… prims=… calls=…
  gl-finish-gate=… texture-epoch=…`（stats=+0x5c/+0x60/+0x64 域）。
- **glFinish 门=工程承载输入列**：原版读数源=this+0x504 位 0x20（设备域运行期
  值），wgpu 呈现路径无重建侧读数源——menu_preview 恒传 `false`（位清=门开=
  glFinish 支），行内如实反映该输入，不冒充观测。
- 无视觉槽屏（cur 越界/槽空）零行——与既有 NO-DRAW 行口径一致。
- `--headless` 路径不涉（无 GPU 帧环）——preview_pack_e0216 REPRO 不受影响。

## 刀3 设计要点（epoch 边界）

- 边界=**屏切**（`mgr.current` 变化）：每屏纹理表（`slot.list.textures` +
  `tex_cache[cur]` 上传物）在屏内恒定、跨屏必变；同表长异内容是真实位形
  （epoch 契约的防御目标），故以屏切而非「tex_cache 装载」为边界（重访旧屏
  复用 tex_cache 但 GpuUiRenderer 缓存来自他屏表=陈旧，须清）。
- 接线位：`HookGfx` 初始化+`ensure_format` 之后、`render_list_to_view` 之前；
  `ui_screen != Some(cur)` ⇒ `ui_epoch += 1` → `set_texture_epoch(ui_epoch)`。
- 首屏（None→Some）即启用缓存（epoch=1）；`ensure_format` 换管线自带全清
  （E-0216 刀E 既有面，零触及）。
- 可观测面：审计行 `texture-epoch=` 列（`texture_epoch()` 读数）。

## 验证（写码刀聚焦口径）

- 触及套件：`entity_render_e0235`（晋升后正式引用路径）8/8；
- 同域回归：`render_device_e0106`（审计 API 面）+`frameui_e0216`+
  `preview_pack_e0216`（headless REPRO 不受影响）+`font_atlas_e0224`（默认档）；
- `cargo check -p war3 --all-targets`（默认+fontraster 档）+触及叶 rustfmt；
- 窗口冒烟：`menu_preview --frames 3`（自产程序非 War3.exe）——SUBMIT-AUDIT 行
  逐帧出现+texture-epoch 列接线生效。

## 未决项

- 审计行 glFinish 门列的真实读数源（原版设备域位）无重建侧对应物=工程承载
  输入沿留（登记 e0234.md）。
- model3d 背景渲染器纹理面不走 GpuUiRenderer 缓存（独立 renderer 持有纹理）=
  epoch 面不涉。
