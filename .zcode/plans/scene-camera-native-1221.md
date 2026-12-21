# 真实地图场景与脚本镜头
目标为两入口共享的世界相机。War3.exe 487622df…5e0f2、Game.dll e04d1716…0c3a 与立项一致，testdata/DotA v6.83d.w3x f7bbaad8…c2140c。
E-0253 6f1f4200、E-0323/E-0340 cam-ev3-b1（evidence/raw/out-20261212101949-cam-ev3-b1-umh3.json）6f346440 清控制器并提交 x,y,0。验收为已有带 Z 平移及跟随时直写覆盖目标，Quick 不扰动，后续 Pan 仍可覆盖。保留 UI 门与记录。监听器阈值、变换域和插值器不扩推。
## 实施与验收
- world_build 第 0 步分别从 MENU_PLAY / LoadFile 建会话，第 7 步传 local_slot，第 8 步引导，第 9 步起点在 main 之前。E-0323 opening-camera-a.txt L98244–98284 槽 1/7 对应起点 0/5 同坐标，纠正了测试最初的不同坐标假设。main 不直接执行 SetCameraPosition，不能据此宣称此次改变 DotA 首帧。
- script_runtime/tick_exec/native/presentation.rs 复用 world_runtime/camera_fog/camera.rs 的 clear_controller，保留原生调用次序。不调用 camstate::GameCamera::set_position（不同状态域且需阈值输入），不制造 pan_events。小地图可读 WorldEntryChain::camera_state、CameraState::boundary/render_target_position/render_eye_position。E-0328 GetWorldBounds 使用 terrain_widget().terrain.domain()，与实际 W3E 全图范围同一性未证，不把镜头边界当世界边界。
- world_build.rs 仅新增测试，复用 launch_world、game_camera::from_state、WorldScene::update_script_units/draw_instances。四次 CPU 目标 [-6990,6840,1024]，800×600 与 1280×720 视图一致投影变化，3871 可破坏物、1061 装饰、121 脚本单位。E-0268/E-0300 同域已有测试覆盖悬崖、12 酒馆、GEOA。E-0335 输入未改。
- 266 个 MapObject 在 render/world_scene.rs::push_doo_instance 无模型。E-0212 dfil 和 E-0229 增补十二不足以覆盖 w3d 变体辅对、WTS 和整条覆盖链。待补证。GPU 上传与裁剪、纹理混合及队色、灯雾水影、透明材质、骨骼粒子飘带、失焦暂停输入、实际 resize 和性能未完成验收。
- WAR3_REQUIRE_DOTA_CORPUS=1 cargo test --offline -p war3 --test melee_world_units_e0253 --test battle_opening_camera_e0323 --bin game_client -- dota bridge_native_faces_e0253：3+2+1 通过。cargo check --offline -p war3 --bin game_client 通过，8 项既有警告。使用 D:/c-migrated/.rustup 下 1.100.1，默认 rustup 自恢复下载未作为验收。全量未跑（多窗口令）。
## 第二批 · 自定义装饰
E-0229 W-1/X-1、事实G 在库门与 E-0281 事实C 6f6cf930。实际解析 war3map.doo 和 war3map.w3d（parse_object_file_auto / parse_doo_file，地图哈希同上），War3Patch 首命中 Doodads\DoodadMetaData.slk、Doodads\Doodads.slk（StdBand）。ZPsh→D00B 227 条仅 dvr1/dvg1/dvb1=vertR/G/B；NOfl→D000 18 条仅 dptx=pathTex。契约为基础及自定义修改均无模型列覆盖、每个字段可识别时按基础行 file/numVar 走现有变体门。dfil=file、dvar=numVar 改写或未知字段不得用基模代替。AObd→D009 17 条及 AOnt→D001 4 条有 .mdl 写入，暂不推断扩展名与数字拼接。验收为双入口两阵营新增 245 个可绘制对象，保留地图对象身份及放置变换，不声称顶点色已施加。


## 实现与验证（第二批）
- 实现：`crates/war3/src/render/entity_model_source.rs` 的 `DoodadModelTable::bind_map_models` 仅接收经 `Doodads\DoodadMetaData.slk` 核对为 DoodadData 且字段仅 `vertR/vertG/vertB/pathTex` 的地图装饰修改，记录自定义类型到基础行的继承映射；未知字段或 `dfil/dvar` 修改直接阻断，不回退基础行。`crates/war3/src/render/world_scene.rs` 将 `.w3d` 自定义装饰纳入 `DooDoodad` 解析路径并标记为 `DooMapObject`，仅当地图记录基础行与继承基础一致时取模型；`crates/war3/src/bin/game_client/world_build.rs` 在 `.w3d` 会话存在时加载 `DoodadMetaData.slk` 并绑定地图模型表。
- 验证：`cargo test --offline -p war3 --lib doodad_map_inherits_only_verified_model_fields` 通过；`TEMP=<可写临时目录> WAR3_REQUIRE_DOTA_CORPUS=1 cargo test --offline -p war3 --test world_scene_e0249` 6/6 通过（含 `dota_map_doodad_models`，如实输出 `DotA WARP custom instances=245`，CPU 计数 `[227,18,21]`）；`cargo test --offline -p war3 --bin game_client` 24/24 通过（含 `dota_scene_entry_parity` `counts[2]==245`）；`cargo check --offline -p war3 --bin game_client` 及 `--features fontraster` 通过。全量未跑（多窗口令）。
- 未决：`AObd`/`AOnt` 共 21 条自定义 `.mdl` 扩展名与数字拼接未推断；顶点色修改未宣称已施加；变体随机域、WTS/完整覆盖链、GPU 上传与裁剪、纹理混合及队色、灯雾水影、透明材质、骨骼粒子飘带、失焦暂停、实际 resize 与性能仍未完成验收，待补证。
