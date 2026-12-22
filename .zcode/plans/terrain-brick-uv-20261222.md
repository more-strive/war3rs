# 台阶与砖路的地面过渡（2026-12-22）

## 目标与证据契约

定位地面选砖破碎与纹理比例错误。War3.exe 与 Game.dll SHA-256 分别为 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。重读 E-0300 增补三 J6 原始 g/h/i/k，勘误见详情。复用 terrain_geoset 的 cell_layers、apply_variant_flags、uv_u/uv_v 与 build_terrain_geoset，保留首层覆写、变体选择、角序及内缩。行序四角单独出现应分别选 2、1、8、4，P=64 时 F=0x305 应取 U=321..383 /512、V=65..127 /256。悬崖几何、块级投影、相机与光照不在本次范围。

## 资源与验收输入

- E-0212 本机地图 `testdata/DotA v6.83d.w3x` SHA-256 `326d7ea8fb2bf20bd540259ebc3e80d398cf1be79fe1827691927c9008107495`，以内部 `war3map.w3e` 哈希 `bdbe648a3df4873e4ffb5677ebf651f4f97420fe83f8a79dd6868defe00ae3e7` 锁地形。war3 0.1.0 的 MapArchive、parse_w3e_terrain 与 TerrainTextureAssembly 按 E-0252、E-0130、E-0305 读档。Patch → Local → X → 基础，TerrainArt\Terrain.slk 来自 Patch。格 (63,9) 的 (flag_byte,byte9,byte10) 为 (6,6,250)、(3,16,10)、(6,9,250)、(3,49,10)。Zbks 为 War3x.mpq 中 TerrainArt\Ruins\Ruins_SmallBricks.blp，256×256，SHA-256 `fd2a55a0fed3b3958f5a191c005a08b5361c516f928d472ff5dea4fceaacd710`。Cgrs 为 war3.mpq 中 TerrainArt\Felwood\Felwood_Grass.blp，512×256，SHA-256 `9078f92bf78425ffde1199d5a3d43b1c28ae526ad99a9d00f35ddbab0d00e64f`。过渡砖层应取 0xa，草底层按入口宽图旗取 0x306。
- 三图声明输入 A 的校验值在修改前独立计算。只用原图角字节和解码载荷，每格取四角钳制后最大 tile（全不透明计划最后一层），单材质格按 byte9 bit0 选 0/15，余按 J6 取掩码。4 像素/格最近点的局部 U 偏移为 (35,97,159,221)/4，V 反序。旧角位表复现旧三哈希，换成 2/1/8/4 后得到测试内新值。此验收不调用产品分层、UV、几何或光栅函数。
- 修改前 render_terrain_geoset_e0300 为 9 过 1 失败，覆盖层用例在 (0,0) 预期不透明覆写，实际为 [147,188,48,255]。按 E-0299 的 FUN_6f12a6a0 档 2 和 terrain_overlay/gpu.rs 既有源 Alpha 混合验证，黑色 64/255 应保留目标 RGB 的 191/255，Alpha 应为源加目标剩余量。只校正同套件断言。

## 实现与验证结果

- 修改 `crates/war3/src/render/terrain_geoset/pure_fns.rs` 的 cell_layers、uv_u、uv_v，复用 inset 与既有分层和变体流程。单测在同目录 tests.rs，集成测试复用 render_terrain_geoset_e0300.rs 的 load_terrain、asset_flow、declared_grid、declared_tiles、declared_build 与 tests/common::sha256。render_terrain_geoset_source.rs 三图哈希用上述独立过程计算。新增 DotA 用例在旧实现观察到草层 V=63.5/256 和砖层 V=127/256，修改后对应顶点为 127/256 和 191/256。
- 另用 game_client/terrain.rs 的 build_geoset_cpu 与 TerrainFace::from_map_file 实测同格两层四角，在正式特殊格筛选与重建路径下符合预期。整图 2312 格由特殊格路径处理，21755 个地面分层四边形的 UV 跨度均为 62×62 纹素（P=64、两端各内缩 1）。14004 个使用宽图。599 个砖路层中 297 个的下一行两角砖路归属不同，受掩码修正影响。保留诊断与日志于 `.local/terrain-uv-1222/`。
- `cargo check -p war3 --lib --bin game_client` 通过，客户端已有告警。定向 cargo test -p war3 的 lib render::terrain_geoset:: 15/15，render_terrain_geoset_e0300 11/11，render_terrain_geoset_source 5/5，render_terrain_geoset_band2 8/8，render_terrain_texture_e0252 4/4，evidence_index_format 6/6，bin game_client 的 dota_scene_entry_parity 1/1。三图 WARP 读回与独立计算一致，DotA 直入和菜单入口均成功装配。全量未跑（多窗口令）。
- 未投新 REA job，未启动或附加原版。入口的宽高比较与 P=64 沿用既有声明。未做同机位原版实景对拍，不能据此判断所有台阶几何与光照一致。
