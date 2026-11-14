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

## 刀2：wgpu 地形绘制输入 + 离屏字节级验证（2026-11-14 渲染窗续刀，纯消费零新 REA job）

接管上手刀（其交付面已按用户令入库 7c41605e：terrain.rs/terrain_mesh.rs/
render_terrain_e0212.rs/mod.rs 两行接线），在其结构化绘制输入上建 GPU
执行面。上手刀的 e0212.md 消费注记登记债由本窗一并清偿（见下方「登记
补录」）。

### 目标

把 `TerrainMesh` 升为**证据约束的 wgpu 绘制输入**（顶点 wire format +
u32 索引 + 诊断管线），并以**离屏 WARP 绘制做字节级稳定性验证**。只承载
已证字段（版本/尺寸/tile 六字段经结构层不变量保证）；不猜纹理、光照、
相机、法线。

### 证据（全部在库只读）

- **E-0212 刀15 定谳**：tile 逐字段引擎处置（ground14/rec3/level/
  byte9/byte10）——六字段全量承载过 GPU 传输。
- **E-0135 / ADR-0002 §3+审定点②**：WARP 软件适配器确定性面+字节级口径。
- **S1 合成向量惯例**（render_direct_e0216 program_texture 同源纪律）：
  诊断编码=验证面非地形视觉。

### 实现范围

- **`crates/war3/src/render/terrain_gpu.rs`**（新）：
  - 顶点 wire format：16B LE/顶点（f32×2 格点坐标+u16×2+u8×3 已证属性
    +1B 填充恒 0——wgpu stride 4 对齐）；`terrain_gpu_vertex_layout` 声明
    与 `pack_terrain_vertices(_into)` 打包由测试锁死同源（偏移
    0/8/10/12/13/14）。
  - `validate_terrain_mesh_for_gpu` 纯函数校验（无设备依赖）：格网 0/
    空顶点/空索引/索引越界四失败面（**空地形失败面+越界行为可测试**）；
    `TerrainGpuError`（另含 DrawRangeExceeded/FormatMismatch/MapFailed）。
  - `TerrainGpu`：`new`（校验先行+顶点/索引缓冲+格网尺寸 uniform vec2u）
    +`draw`（范围域校验：终点越界拒、空范围=零 draw 合法空操作）
    +`render_offscreen_rgba8`（诊断目标 2w×h Rgba8Unorm，read back 去
    256B 行填充——render_direct read_target 同款）。
  - 诊断编码（**工程绑定，验证面非地形视觉**）：每格 2 像素宽——左半
    =(ground14 低 8 位, ground14 高 6 位, rec3_flags, level_nibble)、右半
    =(byte9, byte10, 0, 0xFF)；`diagnostic_encode_pixel`=CPU 镜像 oracle。
  - WGSL：NDC 归一化 `x/w×2−1, 1−y/h×2`（顶行在上；**相机/世界比例未证**
    ——不投影不缩放不翻轴）；flat 插值整型属性；无剔除（绕序未证）/
    无深度（Z/高度未证）/无混合。
- **`crates/war3/src/render/mod.rs`**：+3 行（模块声明+注释——共享文件
  最小触碰，terrain/terrain_mesh 既有接线零改动）。
- **`crates/war3/tests/render_terrain_gpu_e0212.rs`**（新，WARP 层）+
  terrain_gpu.rs 内嵌 5 纯测：
  - 精确向量：手构 3×2 六 tile 互异 mesh→离屏帧==oracle 逐字节全等+锚点
    像素手算断言（tile0 左=[0xBC,0x2A,0xC0,0x05]——oracle 自身防呆）。
  - 语料 oracle 对拍：三真实地图全帧 GPU==CPU oracle（传输面〔打包/顶点
    拉取/光栅覆盖/read back〕全链无漂移；BootyBay 386×97/LostTemple
    322×161/DotA 258×129）。
  - 双 run 字节稳定：BootyBay 74,884 顶点/112,326 索引两跑逐位全等。
  - 错误面：绘制范围越界拒/空范围空操作/`new()` 空地形拒/离屏格式失配拒。
  - lib 纯测：打包字节向量+复用无残留/布局声明同源锁/校验门四负例/
    编码向量（14 位拆分域）/目标尺寸锚。

### Pending 登记（证据不足，不添加默认视觉行为）

- **纹理链路**（未决1 既档）：ground 下标→纹理文件→UV——顶点无 UV/
  无纹理槽不占位。
- **相机投影**（未决4 既档）：NDC 归一化=纯工程绑定，非原版投影。
- **法线/光照**：依赖高度域（byte9/byte10 渲染语义未证→顶点无 Z）——
  全未取证，管线无光照、无默认视觉行为。
- **层级/裁剪**（未决2/3 既档）：单 pass 全量绘制，无分层无剔除。

### 验证结果（实际输出）

- `cargo test -p war3 --lib render::terrain` → **9 passed**（旧 4+新 5）。
- `cargo test -p war3 --test render_terrain_e0212` → **5 passed**（上手刀
  回归零漂移）。
- WARP 配方（PATH 剥 Windows Kits，e0107 归因链）`cargo test -p war3
  --test render_terrain_gpu_e0212 -- --nocapture` → **4 passed**：
  - BootyBay sha256=`7ff426875e8726dcc7fad6d3dc9bc7457807b06a031107d8f45ca94387576784`
    （oracle 对拍与双跑稳定两测同值=字节级稳定直接证据）
  - LostTemple sha256=`63fe3d7719ede8e864d2d1f0a2183c5910bb5c10f3529113d7533006d6bea8ea`
  - DotA sha256=`5aab0f2a184d81dd8ab89c5ad8a4b09a6da3c31201dfa0beba3524841c9cb88a`
- WARP 配方 `cargo test -p war3 --test render_direct_e0216` → **17 passed**
  （mod.rs 触碰面回归）。
- `cargo check -p war3 --all-targets` 绿（余警=在档基线族
  devchain_e0106/window_cursor_e0130 等旧面）。
- `rustfmt --edition 2021 --check` 触及三叶 clean（格式化后 lib 纯测
  复跑 9/9）。

### 全量验证收尾（2026-11-14 晚，冻结树隔离配方）

- **共享树 `./war3rs.ps1 test` 被他窗在途挡 lib**：runtime 装配班（台账
  plan-runtime-assembly-20261114.md）在途半成品 `script_runtime/compiler.rs`
  +`tests/jass_compiler_e0211.rs`（672 行插入中）致 `CompileOutput` 缺
  Debug 编译红——非本窗文件（本窗此前同日共享树 check 绿在其落地前），
  按多窗纪律不代修不等待。
- **冻结树单变量全量**（HEAD 7cf73266+本刀 3 代码文件+testdata Junction+
  隔离 target+WARP 配方）`cargo test --workspace --no-fail-fast` →
  **1528 过/2 挂**，与基线（7cf73266 登记：162 套件 1514 过/7 挂）对账
  精确吻合：1514+5（WARP 配方转绿 render_e0135×3+game_host_chain×2）
  +9（本刀新测：lib 5+集成 4）=1528。两挂逐套归属：
  1. `baseline_corpus_audit_e0130` 1=E-0130 语料漂移在档白名单（散文件
     36→33，修复归 E-0130 重登记循环，勿抢改）；
  2. `world_entities_e0229::effective_human01_acceptance` 1=在档并发竞速
     flake（7cf73266 同款记录；冻结树单套复跑 **6/6 绿**复核）。
  ——零可归本窗红。本刀两套件（render_terrain_e0212/render_terrain_gpu_
  e0212）在全量内实跑通过。

### 登记补录（本窗清偿上手刀登记债）

- `docs/evidence/e0212.md` 消费注记：本刀补录**两段**——上手刀（w3e→
  结构化绘制输入，入库 7c41605e）+本刀（GPU 执行面+离屏验证）。
- EVIDENCE 索引行不动：E-0212 行既有「余见档」口径已覆盖消费注记归属，
  索引行纪律（56 字标题等）不受影响。

### 边界声明

不宣称 3D 对局地图渲染完成；交付边界=**证据约束的 wgpu 绘制输入+离屏
验证面**。对局呈现接线（地形 pass 入呈现环）归后续集成窗，前置=纹理
链路取证闭合（本档未决1）。不接管 GameSession/runtime_host/tick_runtime
（零接触）。
