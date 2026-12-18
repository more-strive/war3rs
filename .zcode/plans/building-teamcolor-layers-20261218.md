# BUILDING-TEAMCOLOR-LAYERS 任务记录（2026-12-18）

## 目标
用户报「游戏里面建筑盖的颜色没有纹理，只有颜色」：建筑模型盖面只显示队色平色、无真实贴图。
根因＝`ModelMesh::build_impl` 只取材质层0（`m.layers.first()`）：原版建筑两层材质层0=TeamColor
（replaceable 1，filter 0 opaque），层1=真实建筑贴图（replaceable 0，filter 2 blend 或 filter 1
alpha test），旧实现只出层0部件故只见平色。修复＝按 LAYS 层序逐层出部件，所有既有逐部件机制
（管线/绑定组/逐部件 uniform/geoset alpha/绘制相位/动画/实体快照）自动按层生效。

## 证据 ID
- E-0274 事实⑦：材质层循环（层表 0x48 stride、layer+8 TEXS 下标、layer+0x28 UV 集号）
- E-0303 事实⑤：逐层趟记录形状（per-layer pass record）；事实 F：渲染旗映射
- E-0303 契约 4：混合档 `M={0→0,1→1,2→2,3→3,4→3,5→4,>5→0}`（`MenuMaterial::from_layer` 单一源）
- E-0303 契约 10／11：KMTF 翻页／TXAN 纹理平移仅菜单路径（世界路径 `LayerAnimTable` 空表，逐层扩展不改语义）
- E-0285：网格段表（逐部件共享同 geoset 索引区间/顶点窗，段表按 geoset 建一次不变）
- 纯消费既有证据，零新 REA job；未启动/附加 War3.exe；零视觉判读。

## 资源/REA 依赖
- 原版语料：`testdata/WarcraftIIIFrozenThrone/war3.mpq`（`buildings\Human\Farm\Farm.mdx` 锚定件：
  mat2 两层 `[TeamColor(filter0/shading 0x1), House.blp(filter2/shading 0)]`，14 非空 geoset，
  gs0/gs2 双层→16 部件）
- 既有世界启动/DoTA 语料锚：`Buildings\Other\Tavern\Tavern.mdx`、`buildings\NightElf\MoonWell\MoonWell.mdx`、
  `Buildings\Undead\Ziggurat\Ziggurat.mdx`、`buildings\NightElf\HuntersHall\HuntersHall.mdx`
- 全语料扫描（工作件 `.local/teamcolor-debug/scan_models.py`，不入仓）：建筑类模型各层解析 UV 集一致；
  仅 52 个叶模型（CliffDoodad 族、Abilities\Volcano、FreezingBreathTargetArt）存在多层且各层 UV 集不同
  （层 `uv_set_id` 0 vs 1 且 geoset 有 2 套 UVAS）——见沿留①。

## 实现范围
- `crates/war3/src/render/model3d/mesh.rs`：
  - `build_impl` 改为逐 geoset 取全部材质层（无层材质仍单部件回退）；顶点/法线/索引按 geoset 建一次，
    每层推一件 `MeshPart`（`part_geoset`/`part_vertex_range`/`part_layers`/`texture_slot`/
    `texture_wrap`/`filter_mode`/`menu_material` 逐层配对，层序=LAYS 文件序）；UV 集按层0 解析（共享顶点流）。
  - 顶部注释更新：对局路径 `build()` 同逐层静态贴图；`MeshPart`/`ModelMesh` 文档更新。
  - `GeosetAlphaTable::build(model, &part_geoset)` 接收重复 geoset 下标（表逐部件对齐）；
    `LayerAnimTable::build(model, &part_layers, ...)` 菜单单层语义不变。
- `crates/war3/tests/render_team_color_e0279.rs`：三层/两层合成模型断言更新为逐层部件数及逐层槽位
  （[常规, TeamColor, TeamGlow] 三层→3 部件；team-facing 两层→2 部件）；绑定快照逐部件路径断言更新。
- `crates/war3/tests/model_layer_audit.rs`：文档注释更新；新增 `farm_building_multi_layer_parts` 语料锚
  （Farm 双层材质→16 部件；part0 层0 unshaded/TeamColor 槽、part1 层1 House.blp 槽/filter2/blend2/
  render_flags&0x8 关深度写；共享索引区间与顶点窗；无队色时层1 仍绑定贴图；`geoset_alpha.len()==16`）。
- `crates/war3/src/bin/game_client/world_build.rs`（仅本窗测试断言增量）：`dota_world_display_sequence_gates_geoa_hidden_parts`
  部件数/隐藏部件按逐层扩展更新（Tavern 5→7 hidden [0,1]；MoonWell 3→4 hidden [3]；Ziggurat 10→12
  hidden [0,4..11]；HuntersHall 7→8 hidden [4,5,6,7]）。该共享文件含他窗在途 SilenceBand 改动，
  提交时自 HEAD blob 构造仅含本窗增量的 BLOBFILE，工作树他窗改动零触碰。
  注：该文件本窗测试断言增量已被他窗提交 c9361ce8（AUDIO-W13-SILENCE-W）顺带收录；核 HEAD 内容
  与本窗增量全等、无剩余差异，按协作纪律不重复提交、不回滚（其余三文件本窗自理提交）。

## 验证结果
- `cargo check -p war3`：EXIT=0（无 warning）。
- 定向套件（全部通过）：
  - `cargo test -p war3 --test render_team_color_e0279 --test model_layer_audit --test model_mesh_segments_e0285`：
    25/25＋3/3（含新 Farm 锚）＋10/10。
  - `cargo test -p war3 --bin game_client dota_world_display_sequence_gates_geoa_hidden_parts`：1/1。
  - 同域回归：`render_game_frame` 4/4（本机 `D:\Temp` 写限下用仓内 `.local/tmp` 设 TEMP 运行）、
    `entity_render_e0235` 9/9、`geoset_anim_e0235` 6/6、`model_hole_audit` 4/4。
  - 菜单/动画同域回归：`anima_billboard_e0302` 8/8、`anima_sampler_e0302` 14/14、
    `anima_seqclock_e0302` 14/14、`menu_bg_material_table_e0303` 3/3、`menu_cull_e0303` 5/5、
    `menu_layer_alpha_e0303` 4/4、`menu_layer_flipbook_e0303` 9/9、`menu_particles_e0326` 11/11、
    `menu_shading_e0304` 10/10、`menu_teamcolor_geom_e0287` 6/6、`menu_texanim_e0303` 6/6、
    `menu_texs_wrap_e0303` 1/1。
- `rustfmt --check`：`mesh.rs` CLEAN；`model_layer_audit.rs` 本窗新增断言已格式化（余 1 处既有
  import 排序非本窗）；`render_team_color_e0279.rs` 既有 import 排序非本窗。
- **全量未跑（多窗口令）**；本机未跑游戏目视验证（视觉判读禁止——修复依据为原版层表契约与测试锚）。

## 沿留
①多层且各层 UV 集不同的 52 个叶模型（CliffDoodad 族/Volcano/FreezingBreathTargetArt）当前各层共享层0 UV 顶点流
  （需逐层独立顶点流/UV 属性才能完全还原；建筑/单位语料各层 UV 集一致不受影响）。
②`part_of_vertex` 对共享顶点窗取最后部件（世界路径层动画空表、菜单单层，无实际影响；若未来世界接
  TXAN 逐层 UV 动画须按层重建顶点缓冲）。
③对局世界路径 `menu_materials=false` 时逐部件层 alpha 固定 1.0（`layer_alpha` 仅菜单路径消费）；建筑语料
  各层 `alpha=1.0` 不触发，非建筑多层渐变 alpha 若需还原另立契约。
