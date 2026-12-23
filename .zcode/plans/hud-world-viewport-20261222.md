# HUD 世界视口修复 2026-12-22

目标为对局上沿与底部中、右面板透明区恢复世界帧边界。只消费已有证据，未启动原版。已核对 War3.exe SHA256 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2，Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。

## 写前契约与验收

- E-0193a 6f349fa0 的 6f34a737..78c，E-0246，E-0333 S6.56。CGameUI+3bc 世界帧左下锚点 6 偏移 (0,+0.13)，右上锚点 2 偏移 (0,-0.02)，根高 0.6。E-0193b 6f35efb0 旗位、E-0313 FHDRV-EV5 §D 与 6f099210 的 6f78a1d0 / 6f0e3980 视口压入与恢复。
- E-0268 H 6f0f1229..12ae 四次独立 MULSS 后经 6f7712e0 向零截断，再作差。E-0297 X1、E-0100 交叉。glViewport 与 glScissor 同矩形。E-0254 / E-0295 透视按帧宽高。输入按同一矩形换算属产品配套，原版鼠标反投影全链沿留。
- E-0130 / E-0209，AssetFlow 按 War3Patch→War3xLocal→War3x→war3 从 war3.mpq 读 UI\Console\NightElf\NightElfUITile02.blp、03.blp，SHA256 各 e14d6432b2dcb3106de3de4235d7df1f83c154957abe0c5502787b5f9fc9fc42、e9502fab70bdb9f8a969a5711d41c5b6f2e3333b6ad3d9cb5e0e39ce09d5f34d。war3@7848f027 的 decode_blp_bytes mip0 / rgba8_payload，512²，800×600 宿主平铺原点 (256,344)/(512,344)，局部坐标乘 2。中 (400,540) 右 (625,490)/(627,535)/(650,560) alpha 均 0，四族同点一致，修正 console-final-audit 的全不透明判断。E-0223/0234 ALPHAKEY 不改，透出 E-0142⑦/E-0216/E-0303 黑清色。
- 验收 800×600 全屏站 800×600，水平 1/4..3/4 为 x=200 宽 400。世界 y 向下 [20,471)，19 与 471 清黑，20 与 470 有世界，HUD 跨界保持全幅。高 720/768/1080/1440 的世界 y 为 [24,565)/[26,602)/[36,847)/[48,1129)。相机目标投影落世界帧中心，拾取与取点同域。未决为未给出定位的上方独立装饰是否还有差异。

## 实现与复用

- game_hud/frame_chain.rs 复用 anchor_point、minimap::normbox_supply::WF_ANCHOR_Y_BITS、fdf::layout::UI_SPACE_W/H、world_entry/frame_walk.rs::viewport_quad。原版上沿直接取 0xbca3d70a。修正 render/viewport_station.rs，复用 math::cvtt::cvttss2si_i32 处理有限像素域。render/frame3d/encode.rs 与 splat_pass/gpu.rs 对地形、水、世界模型、粒子和叠层使用同一世界视口，清屏、独立模型、HUD 保持全幅。未修改 FDF、UV、透明度或贴图。
- bin/game_client 窗口与离屏使用同一归一化矩形。game_camera 复用 perspective_e0295，输入复用 world_entry::pick、camstate::unproject_ground。中键拖动和边缘滚屏共用客户区光标，故中键通过 clip Y 换算，点击直接换到世界帧局部坐标。相机宽高比采用像素化后的世界帧宽高。未改过场显隐与独立顶栏组件。
- 已查 tests/common、render::frameui、glue::widgets。tests/render_frame3d.rs 复用本套件 WARP 与读回件，HudRuntime::first_frame、read_texture_bytes、decode_blp_bytes、rgba8_payload 与 upload_rgba8_mips 使用生产路径。新增显式清色参数保留旧诊断场用例。

## 验证结果

- cargo check -p war3 --lib --bin game_client 通过，已有 12 条未使用告警。cargo test -p war3 --lib viewport_station 3/3。game_client 定向 game_camera::tests、dota_scene_entry_parity、top_hud_dota_play 3/3。五种尺寸边界和相机投影、拾取反算均通过。
- cargo test -p war3 定向 cam_mouse_pan_e0213 6/6、evidence_index_format 6/6、hud_console_layout_e0209_e0333 6/6、hud_console_tex_e0209 5/5、render_frame3d 14/14、render_splat_gpu_e0300 5/5、render_terrain_geoset_e0300 11/11。WARP 实跑四族皮肤，800×600 世界逐行检查、上下区间与纯 HUD 输出逐字节一致，顶带中缝 (405,19) 黑、(405,20) 世界，底部中右四点均 [0,0,0,255]。
- world_entry_frame_host_gate_e0313 初跑 12/13，ev6_evidence_anchors_parse_from_library 要求 LF，Windows 工作区 CRLF。核对 e0313l-fhdrv-ev6-static.txt 转 LF 与 HEAD 原字节相等且 SHA256 为 31878a55…c67b2。以 HEAD 原字节复测 13/13，已恢复原工作区 CRLF。未改断言和证据。
- 自产 target/debug/game_client.exe 带 --headless --open-gate --frames 60 对 DotA v6.83d 槽 1、7 分别运行，均正常退出，aspect=1.7738，presented=1，live_violations=0。仅末帧离屏呈现。全量未跑（多窗口令），未启动原版，未作运行时逐帧比对。

## 审计对账（2026-12-23 HUDVP-AUDIT-W·battle 台账 R657）

- 审计窗零码改动复跑本页全部验收向量：五尺寸纵向 [20,471)/[24,565)/[26,602)/[36,847)/[48,1129) 与相机目标投影落世界帧中心、拾取反算互逆、HUD 跨界全幅逐项相符；定向十九套件 154 测全绿＋headless 60 帧 exit 0（aspect=1.7738/live_violations=0）。
- **向量差裁定**：任务书「800×600 世界横向 x=200 宽 400」与本页契约矛盾——S6.56 站表两锚 x 偏移均 0.0＝横向全幅为正身；该向量实为 viewport_station 半屏像素化单元向量（x1=0.25..0.75→px 200 宽 400）误作世界帧范围。不改实现，登记于 e0333 消费注记三十二。
- 验收层级：L1 本子面绿（ACCEPTANCE L1 格改「部分」）；L2/L3/L4/C6 缺＝裁决维持未通过。
