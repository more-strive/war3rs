# W2 写码班线E 整合验收刀：世界帧+HUD 帧合帧出图（2026-11-17）

## 目标

W1-D 两窗（纹理原语+显式矩阵 GPU 接口）已收口（cec8d969）→本线按任务书改
「整合验收刀」：E-0252 纹理面与 E-0254 显式相机矩阵经 Frame3d 组合层合帧出
图，验收=三图全帧 GPU==CPU oracle 扩展到合帧纹理面（908d13c1 口径）+矩阵数
值 oracle 钉值；哈希对拍，禁截图观感验收。

## 证据 ID（纯消费零新取证零新 REA job）

- E-0252（纹理面：装载链/桶/采样/重映射/纹理化管线——消费注记一落码面）
- E-0254（显式相机矩阵：compose/modelview/projection 原语+TerrainCameraFrame
  两态门——线D D1 落码面）
- E-0216①④（呈现环 clear→内容序）+908d13c1 口径（三图全帧 GPU==CPU 逐字节
  +双跑哈希）
- E-0249（场景纵向链，按 E-0252/E-0254 勘正后口径引用）

## 实现范围

1. `render/frame3d.rs`：地形层槽三态 `TerrainLayer{None/Diagnostic/Textured}`
   ——E-0252 `TerrainTexturedGpu`（纹理化管线）经 pass1 进组合层；新失败面
   `TerrainTexturedCameraUnsupported`（纹理化层+帧相机，结构化拒）；纹理化
   层格式失配复用 `LayerFormatMismatch{Terrain}`；`FrameOutcome.terrain_
   textured` 观察位；pass1 分派+outcome 记账。
2. `render/terrain_textured.rs`：**单槽 D2Array 视图缺陷修复**（工程胶水非
   证据面——1 层数组纹理默认视图降维 D2 与 BGL 失配崩，本刀失败面测试暴露；
   显式 `TextureViewDimension::D2Array`，多槽默认本为同值，零语义变化）。
3. `render/terrain_gpu.rs`：文档勘正——W1-D 撤除后残留的
   `camview::AssembledView::view_proj` 陈旧引用改为显式 camview 原语链表述
   （AssembledView 已不存在）。
4. 构造点改接 26 处：game_client/main.rs×2、render_frame3d×14、
   render_camview_e0254×3、render_game_frame×5、render/mod.rs 再导出、
   Cargo.toml [[test]] 注册。
5. `tests/render_world_hud_combined.rs` 新套件 4 测：
   - 三图纹理+HUD 合帧 GPU==CPU oracle（真档链 AssetFlow→Terrain.slk→BLP→
     钳制+重映射→wildcard 不透明单层；底面=textured_opaque_oracle+上层=HUD
     实色 quad 像素中心覆写，声明 quad 独立求预期不读 GPU 输出）
   - BootyBay 合帧双跑位级稳定+sha256
   - 相机显式矩阵合帧 oracle（载承矩阵诊断相机管线+HUD 半屏，逐 tile 诊断
     oracle+覆写——矩阵数值 oracle 组合级复演）
   - 纹理化层失败面（相机拒/格式失配两支）

## 验证结果（实际输出；冻结树单变量）

冻结 worktree `D:/Temp/war3rs-frozen-w2e`（基 HEAD a6c39e7b+本刀文件；
CARGO_TARGET_DIR 隔离；WARP 配方=PATH 剥 Windows Kits）。共享树他窗在途
（session_hud=W2 线F/world_entities=E-0253 窗/anima 族=呈现消费窗）不代修
不代跑。

- `cargo check -p war3 --all-targets`：零 error（余警=在档基线未使用项族）。
- 新套件 `render_world_hud_combined` 4/4：
  - COMBINED-ORACLE-REPRO booty 193×97 slots=6 frame_sha256=
    `125e917664dadd646b640f08484530ec5a86a5c61c34ff3eccb416ac017a518c`
  - COMBINED-DOUBLE-RUN-REPRO booty 同哈希（双跑==oracle 三重同值）
  - COMBINED-ORACLE-REPRO losttemple 161×161 slots=9 frame_sha256=
    `c66713e88de7658a46e4644b5288bc24d2768d0dcb4cba60281849f3c622d30f`
  - COMBINED-ORACLE-REPRO dota 129×129 slots=9 frame_sha256=
    `7dab192397d9034a5d23ca7970c5549a3b9376ee96bf67c216e6208712e73499`
  - COMBINED-CAM-REPRO 4×2 frame_sha256=
    `9829aca6c5ba5a3c656fd361320157b649682b781509fb09c5df53346189300a`
- 回归全绿：render_frame3d 8/render_camview_e0254 3/render_game_frame 4/
  render_terrain_gpu_e0212 4/render_terrain_texture_e0212 5/
  render_terrain_texture_e0252 4/render_terrain_e0212 5/render_direct_e0216
  20/render_e0131 9/render_e0135 8（WARP 实跑零 SKIP）/frameui_e0216 5/
  entity_render_e0235 9/model_mdlx_e0235 19/lib 334/game_client_entry 7/
  game_client_menu 4/game_client_script 7。
- 触及文件 rustfmt clean。

## 未决/边界

- **不宣称原版地形/相机视觉还原**：纹理化管线=NDC 逐 tile 一像素验证编码
  （原版逐 tile UV=R-G1 沿留）；诊断编码色=验证面编码；HUD=合成实色 quad
  （生产面=frameui 域）。
- 对局入口（game_client）呈现面维持诊断地形——纹理面入对局呈现前置=R-G1
  （tile 地面 pass 绑定站）闭合；本刀只在组合层交付，入口切换=独立刀。
- 域→基矩阵/投影值生产方未证=E-0254 未决①③沿留；缩放积乘序=
  ProjectionPending 沿留；合帧层只消费显式 `TerrainCameraFrame`。
- E-0252 R-G1..R-G5 全部沿留；勘误候选（桶判别 dword 版行）归归属窗（档文
  已登记）。
- 共享树混排：main.rs 三 hunk 为本刀（import+两构造点），session_hud 系
  hunks 归 W2 线F 窗——提交时外科式暂存分离。

## 登记

- docs/evidence/e0252.md 消费注记二；docs/evidence/e0254.md 消费注记二；
  docs/EVIDENCE.md E-0252/E-0254 索引行开发列更新；docs/TRACKS.md TR-RENDER
  刀行。
