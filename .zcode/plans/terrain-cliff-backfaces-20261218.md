# 对局悬崖背面剔除（2026-12-18）

目标是让对局透视相机下的悬崖主体采用明确的正反面状态。依赖前序 `terrain-cliff-render-analysis-20261218.md` 核对的 War3.exe、Game.dll 和资源身份。E-0300 事实①与增补十 A/B 提供悬崖纹理绑定 state 0、`GL_CULL_FACE` 基态与翻转位。沿用现有世界相机的 XY 投影、地形顶点流和索引。剔除限定为透视世界路径的悬崖主体，顶视平面验证、普通地面和水体遵循各自原有契约。

验收输入为合成的同一斜面及其反向索引，使用现有世界相机矩阵与 GPU 读回。前面着色、反面露出清屏色，普通地面在反向索引下仍可绘制。真实地图的模型装载、几何摘要和发射计数继续由当前同域套件验证。

逐块光照输入和阴影掩码的运行时数据仍待接线。本轮不使用猜测的光源或掩码填充值。

## 变更与验证

- 复用 `TerrainGeosetGpu` 的顶点、纹理、深度和绘制清单。`append_cliff_faces` 标明悬崖主体，`game_client` 的窗口与无窗口入口通过 `write_world_view_proj` 启用背面剔除，管线按混合档和背面状态选择。同一混合档可以在两种背面状态间切换。未添加资产或子命令。
- 复核 `War3.exe`、`Game.dll` 的 SHA-256 与基准完全一致。复用前序 `e0300-w44d-model-probe.py` 的 MPQ/MDX 读取器检查已登记的 100 个模型。1500 个面几何绕序与该面顶点法线合向量同向，1 个反向。GPU 回归用合成斜坡与真实世界相机数学验证 CCW 正面及反向索引。
- `game_client` 15/15，`render_terrain_cliff_band` 8/8（包括三图与 Booty Bay 入口，修正旧日志后缀断言）。`render_terrain_geoset_e0300` 8/9，新斜坡 GPU 用例通过，原有 `frame3d_geoset_layer_composite_and_overlay_order` 仍为相同像素断言失败。临时目录放在 `.local` 下，测试结束后清理。全量未跑（多窗口令）。
- 最后一次格式调整后，`cargo check -p war3 --lib --bins` 和单独复跑斜坡 GPU 用例均退出 0，`git diff --check -- crates/war3` 通过。
- 光照沿留对应 `world_runtime/fx_env/daynight.rs::set_day_night_models` 暴露的装载请求。对局渲染目前没有按块提交到 `scene_lights::submit_block_center_lights` 的有效帧灯输入。投影沿留对应 `terrain_fog_mask::fill_mask` 所需的运行期 ShadowPixel 和脏窗字节。两项均没有以临时数据接入。窗态实景与原版像素对照仍未执行。本轮零新 REA job，零 War3.exe 启动或附加。
