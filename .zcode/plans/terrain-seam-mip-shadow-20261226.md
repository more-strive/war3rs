# 地形接缝修复：地表 BLP mip 链 + 悬崖投影验证（2026-12-26）

## 目标与实现范围

修复 DotA v6.83d 地形接缝的两阶段任务：

1. **第一阶段**：地表 BLP 原始 mip 链从资源读取贯通到 GPU 上传与距离采样——扩展 `TerrainTexturePayload` 保存每级原始 mip 的实际宽高与 RGBA 字节；每级必须经 `assetflow::decode_blp_bytes(data, mip)` 解码，不从 mip0 自行缩放；结构化记录缺失 mip / BLP gate 拒绝 / 尺寸冲突 / 解码错误；地形 geoset GPU 纹理上传全部可用 mip 并设置实际 `mip_level_count`；核对地形 geoset sampler（mip 过滤、mag 过滤、双轴寻址、LOD 范围）；移除地形 geoset 两个片元入口固定 `textureSampleLevel(..., 0.0)`，改用隐式导数采样；保持 alpha-test 阈值与 fog 行为不变。
2. **第二阶段**：在 Phase 1 定向测试通过后，沿已有 `ShadowProjection`/`ShadowTexture`/块级 quad/重放置后处理数据结构补齐最小可验证的投影呈现链；明确投影输入、块坐标、16×16 掩码纹理、颜色源、采样模式、脏区更新与绘制状态，未闭字段保持 `Pending`；法线/光照只在证据闭合后接线；增加地表边界与悬崖边界逐点裂口审计（确定性数据诊断，不以截图判断）；运行期日志区分 `shadow-data-present`、`shadow-presented`、`lighting-consumed`。

证据与边界：不投新 REA job；不启动或附加 War3.exe；不使用视觉模型/OCR/截图推断。现有草地/砖路四角掩码与宽图集 V 坐标修复保持不动。

## 使用的证据 ID / 原始资源 / 哈希

- **E-0252**（`docs/evidence/e0252.md`）：事实① tile 纹理装载链（`FUN_6f197ed0` BLP per-mip 回调）；事实③ 默认采样契约 `flags=(Storm!406&0xce)|0x0e`，min LUT[2]=`GL_LINEAR_MIPMAP_NEAREST`、mag LUT[2]=`GL_LINEAR`、双轴 `GL_REPEAT`、`&0x10=0` mip 链开。
- **E-0300**（`docs/evidence/e0300.md`）：增补九 B（掩码贴图子系统 B1–B9）、F（落码契约，投影 pass 数据面、裙边门 0 恒早退）、增补十 A/B/C/D/E（设备态六位差量门、投影 pass record 0 / unit mode 1 / blend mode 2、`FUN_6f0e3710` 材质槽正名、脏后懒重传、块原点与特殊格谓词）、增补十一 C/F（上电设备态、首模板槽）、增补二十三至四十（脏窗数组生产链与渐变缓冲体级闭合）、增补九 I2/I6/I7 残余面（`ShadowPixel` 网格写方沿 E-0249 事实 F / E-0298；运行期 J6 像素面）。
- **E-0046 / E-0051 / E-0112 / E-0135**：BLP1 头字段、mip 门控 `gate==0` 仅单 mip、mip 数 `1+floor(log2(max(w,h)))`（`FUN_6f7bea60`）、上传链与 `validate_mip_chain`。
- **E-0249 事实 F / E-0298**：`FUN_6f713920` 阴影贴印、`FUN_6f713b20` 阴影纹理装载、`FUN_6f72f200` 阴影图装载 + 1 位 alpha 掩码生成；ShadowPixel 网格写方未闭。
- 目标二进制身份：War3.exe SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 资源核验：`.local/terrain-seam-analysis/probe.log`；DotA 地图 SHA-256 `326d7ea8fb2bf20bd540259ebc3e80d398cf1be79fe1827691927c9008107495`，内部 `war3map.w3e` SHA-256 `bdbe648a3df4873e4ffb5677ebf651f4f97420fe83f8a79dd6868defe00ae3e7`。
- DotA 9 张地表 BLP（全部 `mip gate=1`，无地图内同名覆盖）：
  - `Cdrt` `TerrainArt\Felwood\Felwood_Dirt.blp` war3.mpq 512×256 (-？) 10 级，sha256 `d7fe0125746a1862309faa6649c43625bb09fd99340db3d3ee57a490c38e9254`
  - `Cdrd` `TerrainArt\Felwood\Felwood_DirtRough.blp` war3.mpq 512×256 10 级，sha256 `45b17a3c5da5a4a2f6b7b80957aabd1257aa9f6aa217a078caf30de349d02ae7`
  - `Cvin` `TerrainArt\Felwood\Felwood_Vines.blp` war3.mpq 256×256 9 级，sha256 `14e8071d4b04b430a1f09a1f440cdd7683628bf30bfa0cb9faf89b4da857ac19`
  - `Cgrs` `TerrainArt\Felwood\Felwood_Grass.blp` war3.mpq 512×256 10 级，sha256 `9078f92bf78425ffde1199d5a3d43b1c28ae526ad99a9d00f35ddbab0d00e64f`
  - `Clvg` `TerrainArt\Felwood\Felwood_Leaves.blp` war3.mpq 256×256 9 级，sha256 `8347d13965776246f60d22f6a58f24bd53f743bf147e285a9a96d97784e4ddb1`
  - `Zvin` `TerrainArt\Ruins\Ruins_GrassDark.blp` War3x.mpq 256×256 9 级，sha256 `839b6d2ffc2909c103b648c6ad04b40fa6a570053b05cfa09d41c211fbf5f83a`
  - `Zbks` `TerrainArt\Ruins\Ruins_SmallBricks.blp` War3x.mpq 256×256 9 级，sha256 `fd2a55a0fed3b3958f5a191c005a08b5361c516f928d472ff5dea4fceaacd710`
  - `Ndrd` `TerrainArt\Northrend\North_dirtdark.blp` war3.mpq 256×256 9 级，sha256 `a3d7aad6fa9b00f91791295dd39429015c5ddd463cf9a8e8dd75673811e98fa9`
  - `Arck` `TerrainArt\Ashenvale\Ashen_Rock.blp` war3.mpq 512×256 10 级，sha256 `d0f06a93494ebdea9296e8425df39c4985e51f2b3039a7d91e4e500c6e48f93b`
  - 2 张悬崖 BLP：`ReplaceableTextures\Cliff\Cliff0.blp` 256×256 9 级 sha256 `aa0eef267f94241cb99aa07a959afde8606ad6aec7b6874dc07bd94ae95f9a8a`；`Cliff1.blp` 256×256 9 级 sha256 `92d71cade17d86bf653291d8bca3d6071a63702f8da4fbdd595efe45fc17a08a`。
- 采样器验证点：`terrain_blend::terrain_default_flags(0)=0x0e`、`terrain_sampler_descriptor`、`texture::validate_mip_chain`、`mip_level_cap`。
- 现有开发前基线（多窗口令下未跑全量）：`render_terrain_geoset_e0300` 已含砖路四角掩码/宽图 V 坐标用例；`crates/war3/src/render/terrain_geoset/pure_fns.rs` 保持不动。

## 复用符号与路径

- `crates/war3/src/assetflow.rs::decode_blp_bytes`（按 mip 解码）。
- `crates/war3/src/blp/mod.rs::{Header, Mip, BlpError}`（mip 偏移/长度/门控与尺寸）。
- `crates/war3/src/render/texture.rs::{rgba8_payload, validate_mip_chain, mip_level_cap, sampler_semantics, sampler_descriptor}`。
- `crates/war3/src/render/quad.rs::upload_rgba8_mips_checked`（新增借用切片入口后复用其上传循环）。
- `crates/war3/src/render/terrain_art.rs::{TerrainTextureAssembly, TerrainTexturePayload, TerrainTextureError}`。
- `crates/war3/src/render/terrain_geoset_gpu.rs::{TerrainGeosetGpu, GeosetSampler}`；`terrain_geoset_gpu` 现有顶点/索引/纹理上传结构。
- `crates/war3/src/render/terrain_textured.rs::{TerrainTexturedGpu, payload_canvas_assembly}`；`terrain_overlay/plan.rs`、`terrain_geoset/raster_oracle.rs` 为只读消费方。
- `crates/war3/src/render/terrain_cliff_shadow.rs::{shadow_pass_plan, block_quad_positions, block_slot_uv, node_uv, block_rect}`。
- `crates/war3/src/render/terrain_fog_mask.rs::{MaskSet, fill_mask, tex_upload_params, row_convert_rgba8, row_convert_argb4}`；`terrain_fog_lut.rs::{FogLutSet, FogOfWarColors, FogDepth}`。
- `crates/war3/src/render/terrain_cliff_glstate.rs::{DeviceState, projection_station, fallback_class, projection_effective}`。
- `crates/war3/src/bin/game_client/terrain.rs::{build_geoset_cpu, build_cliff_band_audit, append_cliff_faces}`。

## Phase 1 契约

- **mip 链载荷**：`TerrainTexturePayload` 保留 mip0（`width/height/rgba`）和后续原始 mip 列表（`mips: Vec<TerrainMipLevel>`，含 level/width/height/rgba），`declared_mip_count` 记录按原版公式应得级数，`mip_issues` 记录每级结构化问题。不得用 mip0 缩放生成任何级。
- **解码**：按 `Header::parse` + `mip_gate` 判定应得级数（gate!=0 → `mip_level_cap(w,h)`，否则 1），逐级调用 `decode_blp_bytes(data, level)`；`BlpError::MipRejected` 按 header 表区分 `MissingMip` / `GateRejected`；`DimMismatch` 记 `DimConflict`；其余记 `Decode`；`rgba8_payload` 失败记 `Upload`。任一后续级问题使 `TerrainTextureAssembly::errors()` 暴露 `TerrainTextureError::MipChain`，`is_complete()` 为 false，`uploadable()` 不产出该槽，绝不静默回退到单级 mip0。
- **GPU 上传**：`TerrainGeosetGpu::new` 校验每槽载荷：mip0 尺寸/字节自洽（保留 `TextureSizeInvalid` 错误形）、后续级连续且尺寸/字节自洽、`declared_mip_count == 实际级数`；否则结构化拒绝 `MipChainIncomplete` / `MipLevelInvalid`。通过后为每个地形纹理创建 `mip_level_count = 1+mips.len()` 的 `Rgba8Unorm` 纹理并逐级写入（256B 行对齐复用 `padded_rgba_rows`/quad 上传范式）。暴露 `texture_mip_level_count(slot)` 供测试。
- **采样器**：生产 `GeosetSampler::Terrain { storm406_bits }` 继续走 `terrain_sampler_descriptor` → `sampler_descriptor`：min=`Linear`、mag=`Linear`、mipmap=`Nearest`、wrap S/T=`Repeat`、`lod_min_clamp=0.0`、`lod_max_clamp=32.0`（等价无 LOD 钳制；E-0252 ③ 契约）。验证面 `VerificationNearest` 保持 `lod_max_clamp=0.0` 以保 CPU oracle 精确性（非原版采样契约）。
- **片元采样**：`terrain_geoset_gpu` 的 `fs` 与 `fs_alpha_test` 改为 `textureSample(tex, samp, in.uv)`；alpha-test 阈值 `bitcast<f32>(0x3c808081u)` 与 `shade`/fog 逻辑不变。`terrain_textured` 的 NDC 验证路径保留显式采样 mip0 以维持 CPU oracle 契约（非生产地形 geoset 路径）；其载荷接受新字段而不改变既有输出。
- **验收输入/预期**：DotA 9 张地表 BLP 装配逐槽 `declared_mip_count`/`mip_count` 为 10×4 + 9×5，逐级宽高为 `max(1,w>>level)`，逐级字节长度为 `w*h*4`，`mip_issues` 空，双跑逐位相等；合成 BLP 调色板多 mip 用例逐级解码正确；GPU 上传级数等于载荷级数；sampler 断言四字段与 LOD 范围；shader 源断言两入口无固定 `textureSampleLevel(...,0.0)`；`cargo check -p war3 --lib --bin game_client`。
- **失败边界**：截断/缺失后续 mip、`gate` 拒绝、尺寸冲突、解码错误不静默；GPU 拒绝级数不一致载荷；不修改 `terrain_textured` oracle 输出、不动 overlay/模型/水体/UI 的上传路径。

## Phase 2 契约

- **投影数据面与设备状态（已闭）**：每块 `block_rect`、块原点、`block_quad_positions`（位置/法线）、`block_slot_uv`（与角序 TL,TR,BL,BR 一一对应）、`node_uv`、每块 16×16 掩码贴图记录（`MaskSet`）、投影 pass 门 `ctx+0x970&0x80 ∧ visible`、record 0 / unit mode 1 / blend mode 2、投影 GL 站 `projection_station`（LIGHTING on / FOG on / LEQUAL / depthMask on / CULL on / MODULATE / SRC_ALPHA/ONE_MINUS_SRC_ALPHA / alpha GEQUAL 4/255）、块级脏更新恒整幅 `(0,0,16,16)`，均引用 E-0300 增补九/十/十一/二十三至四十。
- **未闭与 Pending**：`ShadowPixel` 网格写方（`ctx+0x240` A 网格生产链）未在证据闭合（E-0249 事实 F / E-0298 沿留；E-0300 I6 明记）→ 无真实 A/B 网格来源时掩码内容状态=`Pending(ShadowPixelGridWriterUnclosed)`；`rust` 侧不造默认网格、不假装投影已呈现；运行期 `shadow-presented=no`。`lighting-consumed=no`（地形/悬崖 PTYP=2 法线光照施加站未闭合；E-0252 R-G2；不改着色公式、不让法线进光照）。裙边保持门=0 空操作（`CliffDrawOp::Skirt`，审计 `skirt=gate0`）。
- **可验证呈现链**：新增 `render/terrain_shadow_projection.rs`，由 `CliffBand` + 角记录/法线/z + 显式掩码源（`ShadowMaskSource::Provided` 或 `Pending`）构建投影块计划与 GPU 绘制对象；有显式掩码源时可构建 `ShadowProjectionGpu`（16×16 掩码纹理、块级 quad + 节点流、投影 sampler：flags 0x01/0x21 → LINEAR/LINEAR、单级、ClampToEdge、alpha-test GEQUAL 4/255、blend SrcAlpha/OneMinusSrcAlpha、depth LEQUAL 写开、MODULATE 白）。无显式源时构造返回结构化 `ShadowMaskPending`，不静默画空白。
- **日志**：`SCENE-CLIFFBAND` 扩列并明确区分 `shadow-data-present=yes`、`shadow-presented=no`、`lighting-consumed=no`、`shadow-pending=shadow-pixel-grid-writer`；保留既有 2312 特殊格 / 2233 悬崖主体计数审计。
- **裂口逐点审计**：对每个特殊格四角，取角记录全加成 z（`full_z_pass`）与地表角点世界坐标，与覆盖该格的悬崖条目节点工作顶点（snap/transform 后）按三维最近点匹配；输出确定性逐点诊断（特殊格、角号、地表坐标、最近悬崖顶点、距离、超阈值标记）及汇总；测试钉定坐标/计数/摘要，不以截图判断。
- **第二阶段验收**：DotA 2312 特殊格进入既有特殊路径；悬崖主体提交 2233 保持；`ShadowProjection` 数据面（块数、quad/nodes、UV 角序、mask 记录、dirty 更新）与呈现状态（`Pending`、`shadow-presented=false`）分别有确定性断言；日志三字段明确；测试不得把裙边/光照/未闭设备状态标成已实现；裂口诊断确定性输出。
- **失败边界**：未闭的掩码生产/运行期像素/设备像素实值保持结构化未决；不声称悬崖接缝或原版地形外观已完全还原。

## 验证结果

### 第一阶段（BLP mip 链 + 上传 + 采样）

- `cargo check -p war3 --lib --bin game_client`：EXIT=0（仅有既有告警）。
- `cargo test -p war3 --lib render::terrain_`：88 passed / 0 failed。
- 新套件 `render_terrain_mipchain_e0300`：6/6 通过：
  - 合成调色板 3 级 mip：mip0/1/2 尺寸 4×4/2×2/1×1、字节数与双跑一致；
  - 缺失末级段（len=0）→ `TerrainMipIssue::MissingMip{level:2}` 结构化记录，mips 仅 1 级；`gate=0` → `declared=1`、无后续级、非错误；
  - 9 张 DotA 地表 BLP 真档装配：Cdrt/Cdrd/Cgrs/Arck 512×256→10 级，Cvin/Clvg/Zvin/Zbks/Ndrd 256×256→9 级；逐级宽高 `max(1,w>>level)`、逐级字节长 `w*h*4`、`mip_issues` 空、双跑逐位相等；文件 SHA-256 与 `Cdrt/Cgrs/Clvg` 原始 mip1 段 SHA-256 钉值命中；
  - 缺段注入（Cdrt mip2 段长清零）→ `TerrainTextureError::MipChain`，`is_complete=false`，`uploadable()` 空（不静默回退 mip0）；
  - GPU：3 级载荷 `texture_mip_level_count(0)==3`；声明级数≠实际级数 / `mip_issues` 非空 / 次级 mip 字节长错 → 结构化 `TerrainGeosetGpuError::MipChainInvalid`；
  - 采样器：生产 `min=Linear`、`mag=Linear`、`mipmap=Nearest`、双轴 `Repeat`、LOD 0..32（与 `terrain_sampler_descriptor` 一致）；验证面 NEAREST 保持 LOD 0；shader 两入口 `textureSample(tex, samp, in.uv)` 恰 2 处且不含 `textureSampleLevel(tex, samp, in.uv, 0.0)`，alpha-test `0x3c808081` 与 `fog_rgb` 保留。
- 既有定向回归：
  - `render_terrain_texture_e0212` 5/5；`render_terrain_texture_e0252` 4/4；`render_terrain_geoset_e0300` 12/12（含 `dota_brick_edge_uses_left_column_mask_over_wide_grass`：砖路四角掩码与宽图集 V 坐标未回退）；`render_terrain_geoset_source` 5/5；`render_world_hud_combined` 4/4；`render_upload_mips_e0135b` 9/9。
- 说明：
  - `render_terrain_overlay_e0282` 7/8，`gpu_oracle_parity_and_determinism` 失败为既有失败（纯色桶 GPU 像素 `[0,0,192,192]` vs oracle `[0,0,255,192]`，位于未改动的 `terrain_overlay/gpu.rs` 纯色桶路径；本任务只把 overlay 载荷构造改为 `single_mip`，输出不变）。
  - `render_terrain_model_load` 4/5，`game_client_entry_audit_lines` 的 `SCENE-GEOSET` 钉值缺 `ground_textures=6` 为 HEAD 既有陈旧断言（`world_build.rs` 已带该字段而测试串未含；与本任务零交集）。
  - 全量测试未跑（多窗口令）。
- 共享上传复用：新增 `render::quad::write_rgba8_mips`（借用切片逐级写入、256B 行对齐），`upload_rgba8_mips_checked` 与 `TerrainGeosetGpu` 共用该写入循环；`texture::validate_mip_chain_refs` 为借用形校验，`validate_mip_chain` 转调不变。
- 合成载荷调用方改动（均行为不变）：`terrain_textured` 单测、`terrain_overlay/plan.rs` 纯色桶、`game_client/terrain.rs` cliff 贴图、`render_terrain_{geoset_e0300,overlay_e0282,texture_e0212}`、`render_world_hud_combined` 改用 `TerrainTexturePayload::single_mip`。

### 第二阶段（悬崖投影验证 + 裂口审计）

- 新增 `render/terrain_shadow_projection.rs`（注册于 `render/mod.rs`）：
  - `build_shadow_projection_plan`：复用 `block_rect`/`block_origin_from_records`/`block_quad_positions`/`block_slot_uv`/`node_uv`/`special_cell`/`MaskSet::rebuild`/`shadow_pass_plan`；未放置条目（`placement=None`）不入计划；
  - `ShadowProjectionStatus`：`data_present`/`presented`/`lighting_consumed`/`pending`，`audit_fields()` 输出四字段；
  - `ShadowMaskSource::{Provided,Pending}`；`Pending` 下 `ShadowProjectionGpu::new` 结构化返回 `ShadowProjectionError::MaskPending`，不造默认掩码；
  - 显式掩码验证链 `ShadowProjectionGpu`：16×16 RGBA8 掩码纹理、投影 sampler（LINEAR/LINEAR、ClampToEdge、LOD 0）、alpha-test `0x3c808081`、blend `SrcAlpha/OneMinusSrcAlpha`、depth `LEQUAL` 写开、`cull Back`、共享 `fog_rgb`；`ProjectionGlStateSpec::from_tables()` 值全部取自 `terrain_cliff_glstate` 表（blend mode 2、`(0x302,0x303)`、unit 1、alpha 4、六位生效 `[true;6]`）；
  - `seam_audit`：遍历特殊格四角，地表 `[decode_x, decode_y, z_full]` 与邻近格悬崖节点 `working` 顶点三维最近点匹配，输出逐点 `SeamPoint`/规范行/摘要/sha256；
  - `fill_mask_block`：用已登记 `fill_mask` + `FogLutSet` 内联 512 项表从显式 A/B 网格生成 16×16 RGBA8（16bpp 走 `row_convert_argb4`）。
- `game_client/terrain.rs` `SCENE-CLIFFBAND` 扩列：
  - `shadow-data-present=yes shadow-presented=no lighting-consumed=no shadow-pending=shadow-pixel-grid-writer`；
  - `seam-special=2433 seam-points=9732 seam-unmatched=0 seam-over=0 seam-max=0.000 seam-sha=e14b0b38…`（Booty Bay）。
- 新套件 `render_terrain_shadow_projection_e0300`：4/4 通过：
  - DotA 特殊格 2312、悬崖主体 `cliff_face_plan` draws/emits 2233、块数 387、裙边门 0 条目数；
  - 投影计划 387 块、`mask_count=1024`、`pass.runs=true`、`fallback=Some((0,0))`；逐块矩形/quad 顶点/UV 对应/非特殊格六索引/16×16 掩码记录 `flags=0x01`；节点 UV/法线长度对齐；`MaskSet` 标脏恒整幅 `(0,0,16,16)`、像素矩形→块集；
  - 状态分离：`data_present=true`、`presented=false`、`lighting_consumed=false`、`pending=ShadowPixelGridWriter`；Pending 构造 GPU 返回 `MaskPending`；
  - 显式掩码 GPU 构建 + 离屏 RGBA8 双跑逐位确定；`ProjectionGlStateSpec`、掩码 sampler/上传参数（32bpp/16bpp 均 LINEAR/LINEAR 单层）、`fill_mask_block` 32bpp/16bpp 均产 16×16×4；
  - `seam_audit` 双跑全等、`special_cells=2312`、`points=2312*4`、`unmatched=0`、逐点距离与坐标一致、摘要 sha256 64 位。
- 日志钉值更新：`render_terrain_cliff_band.rs::BOOTY_AUDIT` 增列四审计字段与 seam 摘要；`render_terrain_cliff_band` 8/8；`render_terrain_cliff_shadow` 16/16；`render_terrain_cliff_stategl` 4/4。
- `cargo test -p war3 --bin game_client`：32/32（含 `dota_menu_play_submits_twelve_taverns_to_the_scene` 断言 2312 特殊格与 2233 悬崖主体）。
- 全量测试未跑（多窗口令）。

### 剩余未决项（不得宣称接缝已完全还原）

1. **`ShadowPixel` 全局网格（`ctx+0x240`）写方未闭**：E-0300 增补九 I6 与增补二十三～四十闭合了脏窗数组生产链与渐变缓冲，但 A 网格生产链仍未逐；生产运行期 `shadow-presented=no`、`shadow-pending=shadow-pixel-grid-writer`，显式掩码仅作验证链。
2. **投影运行期像素/设备实值**：E-0300 增补九 I2 / J6 归他机（本机不启动 War3.exe）；本机 GPU 验证为显式掩码下的验证面，不等同原版帧像素。
3. **地形/悬崖法线光照施加站未闭**（E-0252 R-G2）：`lighting-consumed=no`，本任务不启用任何光照公式；法线仅上传与数据面保存。
4. **裂口审计阈值 4.0 世界单位**为诊断参数（检测用），非原版阈值；DotA 当前 `seam-unmatched=0`、`seam-max=0.000` 只表示特殊格角点与最近悬崖节点顶点在三维上最近匹配距离为 0，不等于悬崖几何/轮廓或光照已还原。
5. 第二阶段未提交投影 GPU pass 进入 `Frame3d` 对局渲染路径（掩码源未闭，不静默画空白/默认网格）。
