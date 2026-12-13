# CAM-WATERWIRE-W 任务记录（2026-12-13，水体入局接线窗，battle 台账 **R318**〔开工实读前沿 R317＝CAM-OWNERTEAM-W 2d4d7122 本班顺延零撞号〕）

## 目标

E-0300 增补十二水体全链（w44⑭ 落码 terrain_water_geom）从未接线的库内模块接入 game_client 呈现链——DotA 河道呈现。补录循环＝消费中发现 LUT 四色源空洞→查库→投 ev49-a..d 四 job→e0300 增补二十登记→回写码（AGENTS.md 补录同循环条款）。

## 证据 ID / 依赖（查库先行＋ev49 补录）

- E-0300 增补十一/十二（Water.slk 装载/几何/LUT/绘制链）＋增补八（矩阵原语）；terrain_water_geom/terrain_water_table 既有落码面。
- **ev49-a..d（本窗新登记＝e0300 增补二十）**：LUT 四色源＝`FUN_6f727df0` 行对象 +0x170..+0x17c＝CWaterDB Water.slk 列 28–43（Smin/Smax/Dmin/Dmax × A,R,G,B）按 `FUN_6f6cd9a0` 打包 `0xAARRGGBB`；`FUN_6f719230` 行装载全尸；49 列名表 PE 直读。

## 落码

1. `terrain_water_table.rs`：WaterSlkRow 增四色列（s/s_max、d/d_max_argb）＋`pack_argb`＋`texture_name0()`（首帧路径；裸名→.blp 回退=引擎名字解析承载）。
2. `terrain_water_gpu.rs`（新件）：TerrainWaterGpu——逐块槽几何上传/单管线（blend_state_e0234 同源）/view uniform/纹理或回退纯色 0x400000c0（RGBA 字节序修正）/逐槽 draw_indexed（FUN_6f737960 序直译）＋write_view_proj。
3. `frame3d.rs`：TerrainLayer::Geoset 增 water 槽（校验格式失配；地面→覆盖层→水体同 pass 发射序）。
4. 客户端：`terrain.rs` WaterFaceCpu＋build_water_face（角记录→4×4 块槽；**cell 域=角点−1**）＋build_water_gpu；world_build 装配＋SCENE-WATER 锚行；windowed/headless 穿线＋WATER-PX 数值锚行。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕）

- render_terrain_water_e0300 **10/10**（+3 新锚：pack_argb 形/LUT 逐字节段填充/真档 Water.slk 四色列解析）；world_scene_owner_team_e0264 2/2；cargo check --lib/--bins EXIT=0；rustfmt --check CLEAN。
- **DotA 真档锚（headless 生产链）**：`SCENE-WATER blocks=120 quads=1133 cells=2 tex=1`（Water00.blp 装载）＋`WATER-PX water_px=40686 coverage=459514`（蓝通道主导像元=河道呈现数值面）＋PRESENTED terrain=1 world_instances=4932。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读（通道算术统计面）。

## 班中实录（自检红先核自己钉值先例延续）

1. cell 域错置（data.width=角点 129 误作格数 128→full_z_at idx OOB panic）——SCENE-TERRAIN w=129 锚行勘正。
2. WATER-PX 通道向反（BGRA byte0=B 误读 byte2）——直方图对拍揭 40686 vs 82。
3. 回退色字节序（ARGB 0x400000c0 误落 BGR）＋u8 加法溢出＋首跑陈旧 exe＋纹理裸名 .blp 回退。
4. headless 无界首跑 9GB 即杀（R317 班实录延续）——本班全部 --frames 有界。

## 沿留移交（R319 起）

1. 水行 id 的 w3i 源（ev49 沿留；产品维持 lookup_with_fallback 声明面）。
2. 岸波帧动画接线（terrain_water_geom 侧已落码）＋水体 pass 深度交互（pass1 无深度面）＋多水层。
3. 帧动画步进接线（step_water_anim 逐帧 UV/Z——GPU 顶点缓冲重写）。
4. R317 沿留①③④原样（关系色域链/doo 时序声明面/Blight 变体＋R279 清单余项）。
