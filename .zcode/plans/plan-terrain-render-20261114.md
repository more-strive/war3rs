# 任务记录：w3e → 结构化地形绘制输入（2026-11-14，纯消费刀）

## 目标

把已解析的 war3map.w3e 地形数据转换成可供渲染器消费的结构；不使用占位
地图、不用纯色方块冒充原版地形。交付边界＝**「w3e→结构化地形绘制输入」**
，不宣称 3D 对局渲染完成。

## 证据 ID（全部在库只读消费，零新 REA job）

- **E-0212 刀15 定谳**（`docs/evidence/e0212.md` 增补段；raw
  `e0212d15b..e` + 摘要 `e0212d15-w3e-w3i.txt`）：w3e 引擎读法——
  版本门 `[3,11]`（FUN_6f72ee70 无符号回绕）、v≥6 tileset 字母+装载旗、
  tileset id 表、v>6 引用表、宽/高（引擎存 w-1/h-1）、v>10 双 u32
  （UNPROVEN raw）、v≥11 tile=7B（FUN_6f743820 读序 2+2+1+1+1）与逐字段
  引擎处置（short_a 低 14 位→rec[0]、short_b<<18→rec[1]、bit14→rec[3]
  0x80、flag 低 4 位=level nibble、bit4..7→rec[3] 0x2/0x4/0x10/0x40、
  byte9/byte10 直存）、六图尺寸等式 tiles_off+7×w×h==文件长。
- **E-0212 事实A9 × E-0231 事实A**：世界初始化 FUN_6f76e960（worldstart
  十三段编排的世界初始化站）内 .w3e 走查 FUN_6f72f180——地形数据进入
  引擎的消费时点，本刀为其渲染消费侧结构面。
- 查库结论：e0231.md 零 w3e/地形命中（消费时点证据在 e0212 A9）；
  EVIDENCE 索引无独立地形渲染面——行/列映射在档状态「消费端问题
  UNPROVEN」，纹理链路仅到「引擎装载路径入参」粒度（FUN_6f72f640 字母
  路径/FUN_6f713e40 逐 id 装载）。

## 资源/REA 依赖

- 解析产品：`war3::mapload::{parse_w3e_terrain, W3eTerrain, W3eTileV11}`
  （E-0212 刀15 落码，零改动）。
- 语料：war3.mpq `(2)BootyBay.w3m`、War3x.mpq `(4)LostTemple.w3x`、
  testdata `DotA v6.83d.w3x`（与 mapload_e0212 六图采样同源；提取全程
  内存，资产不入库）。选图判别面：BootyBay 193×97 非方阵＝行/列绑定
  判别、LostTemple 161×161＝u32 索引域论证、DotA 129×129＝tileset_flag=1
  逐 id 装载支在档。

## 实现范围（允许文件清单内）

- **`crates/war3/src/render/terrain.rs`**（新）：结构层
  `TerrainRenderData`（原始字段+来源透传：version/宽高/tileset
  字母·旗·id 表·引用表/tail10 raw/tile 簇/tiles_offset/source_len/
  consumed）+ 不变量校验 `from_w3e`（版本门/非零 dims/v≥11 tile 数=
  w×h/尺寸等式/全文件精确消费；v<11 三校验不施加＝旧版 stride
  UNPROVEN 不伪造）+ `engine_rec3_flags`（rec[3] 逐位机械重构）+
  错误面 `TerrainDataError`（Display/Error）。
- **`crates/war3/src/render/terrain_mesh.rs`**（新）：网格层——
  证据闭合绘制子集＝v≥11 tile 格网拓扑+每 tile 证据闭合属性
  （ground14/rec3_flags/level nibble 钳前/byte9/byte10）；
  `build_terrain_mesh`（确定性，每 tile 四顶点+六索引，u32 索引）+
  `TileLayout`（行/列主序＝**调用方显式声明的工程绑定**，引擎映射
  UNPROVEN 不默认）+ `cell_of_index` + 错误面（v<11 显式拒绝
  `VersionBelowV11`）。**无 UV/无纹理 id/无颜色/无 Z**——链路未证
  不占位（不用纯色方块冒充地形）。
- **`crates/war3/tests/render_terrain_e0212.rs`**（新）：5 测——
  语料锚（三图 version/字母/旗/dims/tiles_offset/tile0 7B/尺寸等式/
  rec[3] 语义抽值 0xC0/0xD0/0x80）、校验门负例（版本门外/dims 0/
  tile 数失配/等式破裂/源未全消费/v9 结构层接受）、语料全量拓扑与
  属性保真扫描（61,283 单元逐一角序+属性+索引模板+双构建恒等）、
  布局绑定显式性+u32 域论证（LostTemple 103,684 顶点>u16::MAX）、
  v<11 网格拒绝。
- **`crates/war3/src/render/mod.rs`**：仅两行模块声明接线
  （menu_preview.rs/gpu_ui.rs 零改动——与 GPU UI 分离，纯数据零
  wgpu 依赖）。

## 坐标转换证据状态（任务项 1 的结论）

| 面 | 状态 | 依据 |
|---|---|---|
| 版本 | 闭合 [3,11]，六图恒 11 | E-0212 刀15 定谳 |
| 尺寸 | 闭合：宽高 u32 读侧原值（引擎存 w-1/h-1） | 同上 |
| tileset | 字段闭合（字母/旗/id 表/引用表）；**纹理解析未证** | 同上 |
| tile 记录 | v≥11 7B 逐字段闭合（引擎处置面）；v<11 stride UNPROVEN | 同上 |
| 线性 idx→(行,列) | **UNPROVEN**（引擎仅 rec[1] 低 18 位打 idx）→ `TileLayout` 调用方显式声明 | 同上（明示消费端问题） |
| 格点→世界单位/轴向/相机 | **UNPROVEN** → 坐标停在 tile 格点单位，不缩放不翻轴 | 无证据 |

## 未决项（沿留，均不阻塞本刀结构面）

1. **纹理**：ground 下标→纹理文件→UV 链路（tileset 字母路径
   FUN_6f72f640/逐 id 装载 FUN_6f713e40 仅装载路径入参粒度；Tileset
   .slk/地形 BLP 族未取证）——取证面候选：tileset 装载体全伪码+地形
   纹理消费方。
2. **层级**：ground/cliff/water 分层渲染组织（cliff=short_b 域俗说
   未证；water 未取证）。
3. **裁剪**：地形可见性裁剪/视口剔除（引擎地形绘制回调未取证）。
4. **坐标**：行/列映射、格点→世界比例、轴朝向、相机投影（地形绘制
   消费端整体 UNPROVEN）。
5. tail10 双 u32 语义、byte9/byte10 渲染语义、level nibble 运行期
   钳制上限（ctx+0xf0）、v<11 旧版 stride（E-0212 沿留原样）。

## HUD 叠加接口交接（任务项 8）

地形网格与 GPU UI（`GpuUiRenderer`/DrawList 路径）**分离**：本刀零
接线、零 DrawList 改动。后续 HUD 叠加消费建议路径＝呈现层在 UI pass
之外先绘 terrain pass（同 clear→内容→present 序内插段），接口面=
`TerrainMesh{layout,width,height,vertices,indices}` + 前置条件＝纹理
未决项 1 取证闭合（在此之前不接 GPU 绘制——「只有证据闭合的字段才能
进入 GPU 绘制」）。接线请求归后续集成窗。

## 验证结果（实际输出；口径=用户令「只跑自己修改的部分」，全量未跑）

- `cargo test -p war3 --test render_terrain_e0212` → **5 passed; 0 failed**
- `cargo test -p war3 --lib render::terrain` → **4 passed; 0 failed**
- `cargo test -p war3 --test mapload_e0212`（同域回归）→ **11 passed; 0 failed**
- `cargo check -p war3 --all-targets` → 绿；三新文件 touch 后零警告
  （余警=既有基线族：devchain_e0106/netcmd_e0210/p1_menu_chain_e0017/
  window_cursor_e0130/glue_bnet_e0118/mapload_e0212 刀7 unused imports，
  均旧面在档）
- `rustfmt --edition 2021 --check` 三新叶 clean

## 收刀注记

- e0212.md 消费注记/EVIDENCE 索引行增补**不在本刀允许文件清单**，沿留
  给文档窗按两级制登记循环补录（本档即交接素材）。
- 套件内多测并行临时文件竞速（jass_stream_e0211 同款坑）以原子序号
  临时名收口。
