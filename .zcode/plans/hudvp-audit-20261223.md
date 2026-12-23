# HUDVP-AUDIT-W：对局 HUD 与世界视口验收收口审计（2026-12-23·battle 台账 R657）

任务书直派审计窗：审计「基础 HUD＋世界视口」实现/证据契约/测试向量一致性，只修有证据支持的边界错误，收敛为可独立裁决的 P2 子面。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零新 E-ID、零行为码改动；全量未跑（多窗口令）。

## 目标与基准身份

- War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（与 docs/EVIDENCE.md 基准身份一致；本窗零目标二进制接触）。
- 前刀＝9c594fb5a（E-0333/E-0268 世界帧裁剪与相机拾取对齐）＋e955c9cf3（地形嵌套 MPQ）；开工 fetch 后本地仅多 merge 05ee7c78a，无落后。盘面在途件＝`docs/tracks/tr-battle.md`（R656 行矩阵核修订＝MINIMAP-MATRIX-W 配套·本窗提交保留该行）、`evidence/jobs|raw` 两件 e0304（他窗取证产物·不触碰）、`.zcode/plans/terrain-texture-yellow-20261222.md`（他窗任务记录·不触碰）。

## 证据 ID 与消费

| 证据 | 消费面 |
|---|---|
| E-0333 S6.56（e0333k-hud-ev10-static.txt） | wf(+0x3bc) 两锚站 0x6f34a762/0x6f34a78c：own6/own2↔CGameUI6/2 偏移 (0,+0.13)/(0,−0.02)＝x 偏移均 0 ⇒ 横向全幅 |
| E-0193a/E-0193b/E-0313 FHDRV-EV5 §D（e0333 注记三十一引） | 世界帧矩形→设备层视口入栈/恢复链 |
| E-0268 面③（含 H 6f0f1229..12ae 四 MULSS+cvtt）＋「世界视口消费（12-22）」 | 视口站逐边截断、帧清、UI 正交；本窗追「世界视口消费对账（12-23）」节 |
| E-0295/E-0254/E-0323 | perspective_e0295/look_at/域值投影（game_camera 单源） |
| E-0209 CAM-EV3 ⑦＋语料 | ConsoleUI 九面 ALPHAKEY（hud_console_layout/tex 套件向量） |
| E-0335 Q4/E-0250/E-0328 | 点选谓词/位置投影/可选门（world_pick 链） |
| E-0213 | cam_mouse_pan_e0213 中键拖动/边缘滚屏域 |

## 审计结论（复用符号与差异保留）

- 复用（零改动即一致）：`game_hud::frame_chain::{anchor_point, world_viewport}`（WF_ANCHOR_Y_BITS 0x3e051eb8／0xbca3d70a 位型＋UI_SPACE_W/H 0.8/0.6＋`world_entry::viewport_quad` 除数 0.8/0.6）；`render::viewport_station::{viewport_station, ViewportOutcome::{for_frame, top, apply}}`（`math::cvtt::cvttss2si_i32` 逐边截断）；`render::frame3d::encode_impl`（地形/世界模型/叠层 GPU 三 pass 同矩形，清屏与 HUD 与独立模型全幅）；`bin::game_client::game_camera::{from_state, local_cursor, client_view_proj}`；`world_entry::pick::{project_world_to_screen, pick_script_unit_at}`＋`camstate::unproject_ground`；windowed.rs 三拾取调用点（左键点选/中键拖动/边缘滚屏）同形。
- 五尺寸纵向向量复算逐项相符：800×600→y[20,471)、1280×720→[24,565)、1366×768→[26,602)、1920×1080→[36,847)、2560×1440→[48,1129)；横向两锚 x=0 ⇒ 全幅 [0,W)。
- **任务书向量差审计（不改动）**：任务书「800×600 世界横向 x=200 宽 400」与 S6.56 站表矛盾（两锚 x 偏移 0.0）。该向量实为 `viewport_station::tests::viewport_pixelate_and_ranges` 的半屏像素化单元向量（x1=0.25/x2=0.75→px 200 宽 400），非世界帧范围；既有 render_frame3d 世界测试在 x=625（600 外）断世界像素与全幅一致。改横向裁剪即无证据伪造＝不改；裁定登记于 e0333 消费注记三十二。
- 视口不漂移复核：Frame3d 仅世界三 pass 设 viewport/scissor（encode.rs 三站），HUD pass3 与清屏与独立模型 pass 不设＝全幅；`index_count==0`→Frame3dError::ModelEmpty（validate＋render_frame3d failure_faces:938）与叠层空提交不进 GPU pass（has_splat_gpu 门）两拒契约在位。

## 未决项／移交

- **跨窗移交（不代修）**：`--bin game_client` 的 world_build::dota_menu_play_submits_twelve_taverns_to_the_scene 红＝command_card.rs:293 `assert_eq!(bound,0)` 实 6。R655 CMD-CARD-W（87556423c）`bind` 通用化（无销售能力不再早退）后开局快照即绑六格；该窗验证清单（isolated check＋15 套件）未重跑 bin 测试。归 CMD-CARD-W 域裁决「开局零选中命令卡期望 vs 通用绑定行为」，本窗只登记。
- 验收层级：L1 本子面定向绿；L2（K2 对拍）/L3（真机）/L4（像素阈值表·参考样本未冻结）/C6（复验）全缺＝「对局 HUD」裁决维持未通过，ACCEPTANCE 只动 L1 格。
- e0333 沿留原样（信息图标帧父域/肖像 3D 外观/Detail 文本屏上发射/小地图矩阵真实供给等＝各注记移交域）。

## 验证结果（实际输出摘录）

- `cargo check -p war3 --lib`：Finished dev 23.73s（0 红）；`cargo check -p war3 --bin game_client`：Finished（12 条既有 unused 告警）。
- 定向套件（cargo test -p war3，TMP/TEMP=项目子目录 `.local/hudvp-audit-tmp`）：viewport_station(lib) 3/3；render_frame3d 14/14；hud_console_layout_e0209_e0333 6/6；hud_console_tex_e0209 5/5；hud_minimap_click_r351 5/5；world_pick_projection_e0335 3/3；hud_minimap_normbox_supply_r469 8/8；cam_mouse_pan_e0213 6/6；game_hud_e0209 8/8；hud_minimap_runtime_r652 6/6；hud_minimap_content_r656 8/8；battle_hud_e0333 30/30；battle_hud_e0333b 12/12；hud_selection_state_e0333 3/3；battle_hud_selinfo_e0333 13/13；battle_hud_portrait_face_r654 12/12；battle_hud_e0333m 16/16；battle_hud_e0333n 9/9；bin game_camera::world_viewport_edges_and_camera_input 1/1（另 bin camera 过滤 2/2）。合计 19 套件 154 测 0 红。
- headless 短跑：`target/debug/game_client.exe --headless --open-gate --frames 60 --datadir testdata/WarcraftIIIFrozenThrone --map "testdata/DotA v6.83d.w3x"`＝exit 0；SUMMARY frames=60 presented=1 live_violations=0 exit=budget-frames；CAMERA-GAME aspect=1.7738；WATER-PX 顶行 000000ff 起＝黑清色承接在位。
- bin 全量（含 tavern）：28 过 1 红＝上移交项（非本窗面）。
- 全量未跑（多窗口令）。未启动原版，未作运行时逐帧比对、未作视觉判读。

## 文档账目

- docs/evidence/e0333.md：追消费注记三十二（LF 尾追加·单脚本原子）。
- docs/evidence/e0268.md：追「世界视口消费对账（2026-12-23）」节（CRLF 尾追加）。
- docs/ACCEPTANCE.md：「对局 HUD」行 L1 格改「部分（基础 HUD＋世界视口 L1 定向绿〔12-23 R657 审计窗〕；其余 HUD 面 L1 未全跑〔多窗令〕）」·裁决维持未通过（LF 恰一行差）；台账末节＝battle-parity-ledger.md R657 节同笔登记（账目两处同步）。
- docs/tracks/tr-battle.md：顶部流水插 R657 行（R656 在途行保留）＋前沿行 1:1 替换（R656→R657）。
- `.zcode/plans/hud-world-viewport-20261222.md`：追「审计对账（2026-12-23）」节。
- docs/EVIDENCE.md 索引不在本窗范围＝零触碰（注记在档，索引 token 留归属/账目窗）。
