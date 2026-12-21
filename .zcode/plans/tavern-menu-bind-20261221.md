# 菜单进图点选酒馆后显示英雄头像（2026-12-21）

- 目标：修复从窗口菜单 Play 进入地图，点击已显示酒馆后没有英雄头像。不打包。
- 基准：War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2，Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。地图由测试按 f7bbaad8…2140c 严格核验。
- 契约：E-0323 OPENING-A（evidence/summaries/e0323-opening-camera-a.txt L130–141 十二座酒馆 Sellunits 顺序），E-0335 Q4 和 E-0328 可选单位，E-0333 命令栏十二格和切换清空，E-0256 售表，E-0338 分阶段装载。复用 R525/R528/R530/R532 已有实现和地图内 Units/*UnitFunc.txt 覆盖档，不投 REA，不改地图和购买规则。
- 验收输入与预期：窗口 phase.rs 同一 WorldAssemblyStepper 分段运行至 Ready，取真实相机与地面高度投影酒馆，点选后同帧匹配地图可售记录、图标、命中格和纹理。n008 应有 12 格，换 n0GJ 应剩 8 格，清空后无英雄格。复测同步入口及同域回归。
- 复用范围：world_build.rs 的定义档合并、WorldEntryChain::register_sell_tables、world_entry::pick、HudRuntime::apply_world、bind_command_cells、command_cell_quads、frame_run::HudTextureCache。继续沿用当前拾取半径、Art 取值和未证的覆盖顺序边界。

## 定位与实现

- 基点 6660433f8。菜单窗口使用 phase.rs 的逐阶段装载，在 Ready 直接取走 WorldLaunch。原售表只在 launch_world 同步包装返回时登记。旧测试也走同步包装，改用真实分阶段装载后先复现 n008 售表缺失。
- 在 world_build.rs 第九阶段完成脚本 main 后，两个入口统一调用 command_card::install_sell_tables，沿用 objtxt::parse_txt_object_table、objdb::EffectChain、mapload::MapArchive 和原先覆盖序。实测 11 个定义档，登记 38 个可售实体。windowed.rs 在 HudSessionLink::apply_world 清空旧命令后才绑定新售表，command_card::append_icons 仅按已绑定格顺序追加图标。
- 纹理补验先后暴露 H00S 的 BTNStorm.blp 及 UC01 的 BTNBlueDemoness.tga 降级到 1×1 透明。frame_run.rs 复用 E-0098/E-0130 嵌套地图覆盖和 E-0252 FUN_6f6fe6d0 的 render::terrain_model_load::resolve_texture_path（.tga→.blp），按实际命中后缀分别交 tga::decode + render::bgra_to_rgba 或 assetflow::decode_blp_bytes + render::rgba8_payload。范围限单位定义表 Art 路径，其他 HUD 资源读取保持不变。地图档和缓存随 WorldLaunch 交给当局窗口。
- 测试在 world_build::tests::dota_menu_play_submits_twelve_taverns_to_the_scene 中复用真实地图、地形、相机和 HUD，command_card::check_tavern_cards 读取 E-0323 摘要 L130–141 独立预期，逐座投影到 800×600 客户区整数像素，经过 pick_script_unit_at、select_entity、apply_world 和命令卡绘制。12 座按 12/8/12/8/12/6/12/5/12/9/12/4 顺序换选。核对全部 112 格的英雄 ID、命中、Art 绑定、绘制数、解码尺寸和非全透明，清选后零命中。

## 验证结果

- 严格语料 WAR3_REQUIRE_DOTA_CORPUS=1，TMP/TEMP 指向仓库 .local。cargo test --locked -p war3 定向共 41 通过、0 失败、0 忽略。game_client 15、cmdbar_sell_art_r532 3、dota_purchase_e0256_e0328 4、dota_tavern_select_e0328 5、game_hud_world_e0209 3、hud_selection_state_e0333 3、objtxt_table_e0323 5、world_pick_projection_e0335 3。
- cargo check --locked -p war3 --bin game_client --features "render fontraster win32" 通过。既有音频常量命名告警两处。全量未跑（多窗口令），未打包。
- 未决：以上为窗口消费路径的结构化测试，没有启动原版、附加进程、截屏判读或实机逐像素验收。只验证投影点附近拾取，未扩大拾取范围。英雄登记、技能、实际购买后的控制权及地图脚本回调缺口不在本次头像显示修复范围。
