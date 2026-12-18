# 对局渲染可见性与帧耗时

目标：压低 1080p 对局渲染耗时，向 60 FPS 的 16.7 ms 帧预算推进。基准 Game.dll 与 War3.exe 已静态验 SHA-256 并与 EVIDENCE 一致。用重建端 DotA v6.83d 的 800×600、1920×1080 离屏分段数据作性能基线。

## 实现契约

- E-0268 面②、E-0300 增补十一/十二/十六 B。原版 `FUN_6f721b70` 逐块经 `FUN_6f726430` AABB、`FUN_6f6efef0` 粗筛及 `FUN_6f6eff30` 六面门生产 `ctx+0x110/+0x114`，地面按原块内游程顺序发射，水体消费可见块表并用 `FUN_6f726500` 球界提交。复用 `render::terrain_block_bounds::block_aabb` 和既有地面、水面 GPU 发射。当前 wgpu 接线只剔除能用实际提交顶点和本帧矩阵证明完全在裁剪面外的项。原版缓存驻留、可见对象分派和排序另有既有证据及沿留。
- 世界共享网格继续按既有序列更新。局部包围盒取实际共享顶点，保守排除在同一裁剪面外的无姿态实例，保留两相及各相原序。未携带顶点包围盒的独立姿态和粒子仍按既有契约提交。该筛选是重建渲染器的等价优化。E-0249 场景放置矩阵、E-0332 消费注记二的姿态引用与原清单仍一一对应。
- E-0274 ③④、E-0326 增补二。部件只在所属绘制相读取现有 GEOA 门；无需粒子且从未创建宿主的实体省去用于粒子对账的矩阵和条目。已有宿主仍进入对账，空模板清除及已有发射器步进语义沿用。
- 验收输入包含 wgpu 近远裁剪界、贴边、跨面、无有效包围盒、相机变化，要求只剔除完全在同一面外的几何。离屏合帧对照对同一相机比较筛选前后的数值读回并核对发射数量或世界实例数。性能测试复用原离屏条件。

## 验证结果

- `cargo check -p war3 --bin game_client --features render,fontraster,win32`、同特性的定向 release 构建通过。
- `render_terrain_geoset_e0300` 7/7 通过，跳过 `docs/INGAME_FPS_ANALYSIS.md` 已记录的覆盖层像素基线失败。其中 `windowed_visibility_keeps_ground_and_water_pixels` 在两处镜头下门开/关读回逐字节相同，水面像素在场。世界模型的 `gpu_world_models_frame_oracle` 覆盖裁剪后读回与提交计数。
- `cargo test --lib` 入口受现有 `game_hud/cmdbar_emit_core.rs` 测试编译错误阻塞。使用独立 `rustc --test` 直接编译同一个 `clip_volume.rs`，透视裁剪和边界单测 2/2 通过。
- `battle_unit_anim_integrate_e0332` 12/12、`render_frame3d` 13/13、`render_terrain_water_e0300` 11/11、`world_pre2_host_e0326` 8/8、`world_scene_e0249` 5/5。首轮 `D:\Temp` 写入被拒，改为项目 `.local/edge-fps-offscreen-20261218/test-tmp` 后全绿。
- 第一轮 1920×1080 离屏 A/B，在同一个诊断版切换裁剪开关。节流日志阶段的横扫平均 48.27 → 59.68 FPS，P90 帧间隔 24 → 19 ms，世界模型实例中位数 5053 → 231.5，编码及提交均值 11.35 → 6.51 ms。两轮均为 Intel Arc 130T Vulkan，窗口位于 `y=-30000`，未启动原版。原始日志为 `.local/edge-fps-offscreen-20261218/visibility-1080*.stdout.log`。屏幕内桌面合成与拥挤团战未验。
- 最终代码反序横扫（`visibility-final-1080.stdout.log`）平均 60.90 FPS、P90 18 ms，静止平均 58.68 FPS。子进程正常按预算退场，外部脚本末次投递与 HWND 销毁竞态报 WinError 1400，完整逐帧数据和 `SUMMARY exit=budget` 在册。诊断脚本已消化此竞态。
- 全量未跑（多窗口令）。
