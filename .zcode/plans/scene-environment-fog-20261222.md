# 三维环境后续接线

基准 War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2、Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 与证据库一致。仅消费已登记证据。

## 地形距离雾写码契约

E-0323 B5.6、E-0300 SPLAT-EV C4 和 E-0304：从当前脚本车道的 TerrainFogState 取五槽，与场景相机同帧传入地面和悬崖主体的 geoset GPU。复用 SceneFog 与 splat 的 RGB 混合核及 clip.w 深度输入。三种模式使用现有 fog 参数布局，alpha 原样保留。无车道或无受支持的雾样式时跳过雾；保留顶视验收入口行为。验收在相同地形、纹理和相机下切换雾参数，检查带内 RGB、alpha 与关闭雾的像素结果，再以真实地图运行两个正式入口。

## 认领范围

环境距离雾的脚本读面、地形着色器和相关定向测试。审核投影阴影、昼夜光源、多层材质、透明排序、脚本特效生命周期的独立接口，不改 HUD 或小地图。

## 多层静态 UV 写码契约

E-0274⑤⑦、E-0303 事实㊲和 E-0285：每个材质层的 +0x28 选择该层 UVAS 流，0xffffffff 取首集，越界沿用零 UV 并审计。材质层由原批次一层一部件提交，保留滤镜、贴图与 GEOA 归属。不同 UV 流复制当层绘制所用顶点和索引，并用同一个 GNDX/MTGC/MATS 解析结果复制蒙皮选择，不改原始几何集的有效基顶点及顺序。验收使用两层不同 UVAS 的三角形，覆盖同层重复索引和调色板同源。

## 实现与复用

- world_entry 的 terrain_fog_state 与 camera_state 读取同一脚本车道。SceneFog::from_terrain_state 只解释已登记三种距离雾模式。terrain_geoset_gpu 将当前值与帧矩阵送入地表和悬崖几何的材质 pass，两个组合入口都接线。terrain geoset 与 splat_gpu 复用原 splat 距离雾 WGSL 计算，只改变 RGB；保留 alpha test 顺序。
- ModelMesh 按每层 +0x28 选择 UVAS。仅与首层 UV 不同的部件追加顶点和索引，复用原有 geoset 三角展开、纹理槽、法线和 GEOA 部件关联。追加蒙皮带引用既有 resolve_vertex_nodes，模型、实体绑定、背景及装载屏统一使用扩展后的顶点映射。

## 其他环境与效果缺口

- 悬崖投影阴影。E-0300 增补九的 mask/LUT 和几何已落；增补十/十一的投影站设备态也已有可消费接口。当前 terrain.rs 只构造审计调用序，缺少活动视域的掩码 texel 输入、脏块重传和投影 pass，实值与像素对拍继续按 J6 记录。此次已呈现的悬崖几何接受距离雾，独立投影阴影仍缺席。
- 昼夜光照。E-0313 Q1 与后续 light-domain 已有 DNC 模型槽和日夜帧回调输入，E-0304 有模型选灯和着色核。世界地表及模型需要共享实际 DNC 计算结果、光向和强度，目前两处缺灯供给。
- 环境雾余项。地图 w3i 覆盖、用户 NoFog、模型与水体消费仍独立待接。战争迷雾状态与本次地形距离雾不同域。
- 模型材质余项。世界 TXAN/KMTA/KMTF 帧更新及 GEOA 非零颜色/alpha 保留待处理。
- 透明排序。E-0274 FUN_6f1378d0 为 q2 主键优先、同键距离²升序，E-0291 的 q2 walker 已登记。现有距离带按渲染器登记序，尚缺场景对象主键与次键供给，不能用单一相机距离代替。
- 特效生命周期。E-0313 E3 的 DestroyEffect 已生成立即销毁、死亡动画、延时终止三类记录；世界渲染尚未消费特效句柄、模型挂点和死亡序列时长。当前开局真图无活动脚本特效，需有事件的验收输入。模型自带 PRE2 走现有通道。

## 验证

- 地形 GPU 回归覆盖线性、EXP、EXP2，按同一 clip.w 执行 SceneFog::factor 数值对拍，逐像素核对 RGB、alpha、清屏区及取消雾后的帧值。多层回归验证首集缺省、第二集、越界和回用首集四种层，同时验证索引和多骨组字段。
- cargo check -p war3 --bin game_client 通过，保留已有未使用项告警。定向实测 44 项通过：battle_camera_fog_e0323 6、menu_texanim_e0303 6、model_mesh_segments_e0285 11、model_palette_e0260 5、render_splat_gpu_e0300 5、render_terrain_geoset_e0300 9、world_scene_threemaps_e0282 2。地形套件的 frame3d_geoset_layer_composite_and_overlay_order 另测失败，未开启雾的纯色覆盖层在 (0,0) 读到地表值 [147,188,48,255]，期望 [0,0,0,64]。该套件首个无覆盖层阶段仍与 CPU oracle 一致。保留失败日志，后续定向合集单独过滤此断言。
- 真实 DotA 直进近卫离屏和天灾窗口均退出 0。两个入口报告 mode 0，start 3000、end 5000、density 0.5、黑色。离屏首末帧驱动预算为 12，呈现 1 帧，编码 447/173 个逐趟带/距离带绘制。窗口实呈现 12 帧，首帧 5,299 候选、143 可提交实例、61/18 个逐趟带/距离带绘制。
- 日志路径 .local/scene-environment-fog。全量未跑（多窗口令），零原版启动/attach/新 REA job。
