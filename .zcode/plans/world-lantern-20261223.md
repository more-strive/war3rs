# 对局灯柱闪烁 2026-12-23

目标为修正放置装饰的灯晕跟随与缩放。用户未指定地图，沿近期地形报障取 DotA v6.83d.w3x 326d7ea8fb2bf20bd540259ebc3e80d398cf1be79fe1827691927c9008107495 复核。实算 War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2、Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 与登记一致。

## 写前契约

E-0229、E-0281、E-0130。地图优先，再按 Patch/Local/X/基础查档。war3@b05685c8 的 dota_scene_entry_parity 经 ModelFace、parse_mdlx 核对 LOlp 两件，坐标 (-2890.0225,-615.7953,1024)、(-2732.3801,-5.258688,1024)，Doodads\LordaeronSummer\Props\LanternPost\LanternPost0.mdx，war3.mpq 10730 B，SHA-256 c6fd6dbdb38653ad1673608effc3642a1ae17c5c279cf22f43ba28f828fc033d（e0130-mpq-effective.txt）。E-0304⑧，Omni01 强度 11，无 KLAI，KLAV 在 0 为 1、4667 为 0。PRE2 空。E-0235，Plane03/04/05 父为 Lantern(4)，旗 0x108，枢轴 (-7.39852,29.4638,91.947)，两层材质 Yellow_Glow3、lensflare1Ax 无 alpha 轨。不改亮度。

E-0302 事实 69、65、⑭及契约 5–10，E-0276④。复读 e0276j/k、e0302b 归一结果及 render-mtx7/8-ev 字节钉、e0302-billboard-fixed。FUN_6f775b60→6f775d10 将文件 8 映射到 +b1 的 0x38，FUN_6f77cc30→6f77e290→6f77fb40 在放置根与父姿态上按镜头取向，骨调色板撤回本枢轴。FUN_6f77a1e0→6f77b8a0 独立推进 GLBS。验收输入为展示序列 Stand 0..3333，0/467/867/1067/1967 ms 各层缩放在原键取 1 或 0.816793，3333 ms 时全局钟仍为 132 和 1366。检查转向、两个实例、隐藏与重入、无脚本单位。未决为原版实际启动相位、场景点光照地与用户具体位置。零新 REA job。

## 实现与复用

- crates/war3/src/render/anima/billboard.rs 的 Skeleton::build_world 在 Skeleton::build 后处理文件位优先级与 GEOA 位，game_frame.rs 仅世界入口采用。菜单保留原路径。world_scene.rs 建实例时检查顶点调色板及父链并登记 DooDoodad、DooMapObject 槽位。
- world_scene/billboard.rs 复用 anima 的 SeqClock::reset_at_phase_with_globals、SeqTime、Skeleton::evaluate_facing、bone_palette_band 和 entity_render::skin_pose 抽出的 skin_palette。选序沿用世界展示序列。放置实例独有旋转、缩放和当前镜头朝向，故求值后撤回根变换，再走实例 MVP。无序列或零尺度不生成此姿态。未改材质、灯强、地形照明和粒子。
- world_scene/pose.rs 的 step_world 在无脚本宿主时也推进装饰，upload_pose 共用 ClipVolume、缓冲与提交顺序。bin/game_client 的 windowed 和 headless 接入。E-0295⑮、E-0323、E-0333，gpu.rs 复用视图第三行。独立相机回归原来依赖窗口父模块，mat4_inverse 原式移至 game_camera.rs 共用，测试按世界视口 800×451 复核前向与投影。未调相机参数。
- tests/world_scene_e0249.rs 复用真图加载及 tests/common 的 sha256、WARP 测试设施。两个实例各两视向验三层贴片，含 3332→3333、四周期后缩放、隐藏重入、无脚本、LOth/LOtz 与灯柱中心窗口提交。见 .local/lantern-1223 的 inventory.log、m66.txt、red.log、regress.log。

## 验证结果

在多窗工作树执行。修前 dota_map_doodad_models 报缺逐实例朝向。修后 cargo check -p war3 --lib --bin game_client 通过（12 个现有告警）。定向共 99 项通过。
- cargo test -p war3 指定集成套件 anima_billboard_e0302 8、anima_sampler_e0302 14、anima_seqclock_e0302 14、battle_unit_anim_integrate_e0332 12、entity_render_e0235 9、game_camera_render_e0323 4、render_frame3d 14、world_pre2_host_e0326 8、world_scene_e0249 6、world_scene_threemaps_e0282 2。另跑 evidence_index_format 6、lib 的 world_node_flag_priority 1、game_client 的 game_camera::tests 1。全量未跑（多窗口令）。
- 自产 game_client --headless，DotA v6.83d，--frames 135 --local-slot 1。WARP 离屏，闭门和 --open-gate 均退出 0，各呈现末帧一次，3350 ms、5299 可绘实例、122 单位和 80 装饰姿态。闭门 game_ticks=0、live_violations=0。开门 game_ticks=402、live_violations=135，均为 session_phase=Live。frame_run.rs 仍要求 WaitWorld，与 59497c29 的自然启动链另行核对，本次不改审计。未运行原版。用户所指场景与原版起始相位待核。
