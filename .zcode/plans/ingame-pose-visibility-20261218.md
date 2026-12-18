# 对局屏外姿态提交优化

目标是降低 1080p 连续滚屏的慢帧成本。范围为重建端对局窗口独立姿态。验证沿用 DotA v6.83d 离屏测试。Game.dll、War3.exe 的 SHA-256 与证据索引一致。

## 契约与验收

- E-0332 契约 7 及消费注记二。复用 `UnitAnimHost::step`、`render_sample_input`、`entity_render::skin_pose` 与既有顶点编码，动画请求、推进、回绕和序列退回仍使用既有实现。证据来源为 E-0332 静态/执行/语料摘要及 `war3.mpq` 内 Footman MDX 的位级测试。粒子宿主、头顶与其他提交通道沿守现有入口。
- 复用 `render::clip_volume::{Bounds, ClipVolume}`、`model3d::mat_mul` 与 E-0249 放置矩阵。对局相机在场时用同一帧的姿态顶点求保守 AABB，仅在整个盒子离开同一个 wgpu 裁剪面时跳过打包、写缓冲、实例 uniform 和姿态发射。独立状态区分共享顶点、当帧姿态和已剔除姿态，防止剔除后误走共享顶点。无法判定时沿既有路径发射。此为重建端等价优化，没有原版独立姿态裁剪的运行期结论。
- 验收覆盖有骨架的单位在景内、移出、重新入镜并持续推进的连续帧。比较裁剪开关的离屏读回、实际发射数及重新入镜的姿态缓冲；保留 E-0332 两段实例序、共享路径回退和粒子深度 pass。静态模型缓存和分段 GPU 归因不在此轮写入范围。
- 并行悬崖窗口的地形调用块已独立落在 `1463e795`。本轮接线仅触及姿态步进、姿态列表类型与帧提交参数。

## 验证

- `cargo check -p war3 --bin game_client --features render,fontraster,win32` 和定向 release 构建通过。`battle_unit_anim_integrate_e0332` 12/12、`render_frame3d` 13/13、`world_pre2_host_e0326` 8/8、`world_scene_e0249` 5/5、`render_terrain_geoset_e0300` 8/8（过滤已记录的覆盖层基线失败），合计 46 项定向回归。
- E-0332 Footman 回归覆盖屏外无姿态上传/无共享缓冲回退、动画采样时刻推进、重新入镜复用顶点缓冲，以及重新入镜与全程未剔除对照的像素逐字节一致。也用 `WorldModelsGpu` 的同一渲染器映射迭代器生成绘制清单和姿态索引，避免无渲染器的场景模型造成错位。
- 1920×1080 离屏同一 release 诊断构建交叉切换姿态裁剪。近距离横扫 A/B 的姿态上传中位数均为 121 → 12，场景准备均值分别为 6.30 → 4.07、8.65 → 6.05 ms。A 轮两组约 60 FPS，P90 均为 18 ms。B 轮的晚段静止与滚动均明显降速，整组平均 FPS 不用于收益归因。
- Win32 鼠标消息连续横扫补验姿态上传中位数 121 → 1，横扫两组约 60 FPS、P90 均为 18 ms。连续横扫的不同阶段地图区域有差异。三轮均为 Intel Arc 130T Vulkan、窗口 `y=-30000`，按预算退出。原始日志 `.local/edge-fps-offscreen-20261218/pose-1080*.stdout.log`，汇总 `.local/edge-fps-offscreen-20261218/pose-summary.json`。屏内呈现、拥挤团战、原版运行期对拍未验。
- 全量未跑（多窗口令）。
