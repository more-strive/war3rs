//! 对局地形 Geoset 的 CPU/GPU 装配，以及悬崖和斜坡模型的审计。

use war3::render::device::BlendModeE0234;
use war3::render::game_frame::TerrainFace;
use war3::render::terrain_art::TerrainTextureAssembly;
use war3::render::terrain_cliff_band::{
    build_cliff_band_observed, entry_geom_lines, geom_text, geom_text_from, CliffBandCtx, GeomStage,
};
use war3::render::terrain_cliff_draw::{
    cliff_face_plan, plan_counts, plan_text, shadow_projection_plan, CliffDrawOp, DrawPass,
    AUDIT_SKIRT, AUDIT_WIRE,
};
use war3::render::terrain_cliff_glstate::{
    alpha_ref, effective_text, fallback_class, projection_effective, PROJECTION_BLEND_MODE,
    PROJECTION_RECORD, PROJECTION_UNIT_MODE,
};
use war3::render::terrain_cliff_model::assemble;
use war3::render::terrain_cliff_shadow::{
    block_origin_from_records, dispatch_bit0, special_cell, Bit0Inputs, Bit0Outcome, ReplaceUpload,
    AUDIT_REPLACE_UPLOAD,
};
use war3::render::terrain_cliff_types::CliffTypesTable;
use war3::render::terrain_geoset::{
    block_grid, build_terrain_geoset, CellTexture, GeosetBlendPlan, GeosetBuildInput,
    GeosetEmission, GeosetRasterView, GroundTileRow, SlotGeoset, TerrainGeoset,
};
use war3::render::terrain_geoset_gpu::{GeosetSampler, TerrainGeosetGpu};
use war3::render::terrain_geoset_source::{corner_grid_from_w3e, tile_table_ids};
use war3::render::terrain_model_load::load_terrain_models;
use war3::render::terrain_normal::{full_z_pass, CornerRecordLoad};
use war3::render::terrain_water_geom::{
    build_water_block_slot, WaterAnimState, WaterBlockSlot, WaterDepthConfig, WaterDepthLut,
};
use war3::render::terrain_water_gpu::TerrainWaterGpu;
use war3::render::terrain_water_table::{
    has_water_corners, water_alpha_to_blend, water_lighting_to_state, WaterSlkTable,
    WATER_HEIGHT_SCALE, WATER_SLK_PATH,
};
use war3::render::wgpu;

/// 层号上限（ctx+0x988 写方不在档=声明入参；w43①——三图域内 cap≥图内
/// 最大层不敏感，探针 e0300-band2-consume-probe 钉值）。
const LAYER_CAP_DECLARED: u8 = 15;

// ---------------------------------------------------------------------------
// 地面游程带（Terrain geoset）装配面（w42 第②轮 W3 入口；E-0300 增补三 J/
// 增补四 O+第①轮逐角坐标真值链；零新 REA job）
// ---------------------------------------------------------------------------

/// Geoset CPU 面（构建体产物+纹理载荷；结构化声明域见各字段注）。
pub(super) struct GeosetFaceCpu {
    /// 游程带构建体（E-0300 增补三 J 转录）。
    pub(super) geoset: TerrainGeoset,
    /// tile 纹理载荷（Terrain.slk dir/file→BLP——E-0252 ①链；槽序=tileset_ids）。
    pub(super) payloads: Vec<war3::render::terrain_art::TerrainTexturePayload>,
    /// 重建审计（w44② 契约 2）：ref 行数+非 0xe 角数（探针钉值对拍面）。
    pub(super) rebuild_refs: usize,
    pub(super) rebuild_corners: usize,
    /// 顶视正交验证面视图（原点=四段序矩阵的显式声明域——帧相机=结构化拒，
    /// 见 frame3d `TerrainLayer::Geoset` 文档）。
    view: GeosetRasterView,
    /// 地面 z 采样器（CAM-RIDE 2026-12-12：九点核采样站 FUN_6f76fab0 的
    /// 产品承接=角网格双线性插值显式声明域；世界链相机经 `set_camera_ground_z`
    /// 供给——tick target z=Σw·h/Σw，e0323 增补节 ⑤）。
    pub(super) ground_z: std::sync::Arc<war3::world_runtime::camera_fog::GroundZFn>,
    block_light_centers: Vec<[f32; 3]>,
}

/// Geoset CPU 面装配（w3e→角网格→构建体→纹理）。
///
/// 声明输入（注册表口径，E-0300 增补六后）：特殊格=`FUN_6f72d060` 四路谓词
/// 真算（[`special_cell`]；E-0300 增补十 E／增补十一 B——悬崖层差/斜坡匹配格
/// 不入地面 geoset，由 cliff 带模型呈现）、变体旗=载荷宽>高〔w43① 契约 5：比较式
/// `(out_EDX>out_stack)` 布尔面；出参数值命名沿留——宽/高假说，推断标注〕、
/// P=64（uv_shift=0）〔`UvParamRuntime` 运行期值未证〕、tile 表=双路径装载
/// 〔w43① 契约 3：flag==0 字母路径收集序+自动判选+对合断言；≠0 逐 id 序〕、
/// layer_cap=15〔ctx+0x988 写方不在档=显式入参；三图域内不敏感〕。cliff/water
/// 角高 nibble=FUN_6f741980 重建（w44② 契约 2 定稿：CliffTypes ref 行
/// 〔+0x1c=groundTile/+0x20=upperTile 槽〕+查插；`CliffWaterNibbleRebuild`
/// 销案——注册表移除）。组合纹理路径的注册表覆盖支=声明不实现。
pub(super) fn build_geoset_cpu(
    terrain: &TerrainFace,
    water_layer_height: Option<f32>,
    read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
) -> Result<GeosetFaceCpu, String> {
    let data = &terrain.data;
    let (a, b) = data.tail10.ok_or("w3e v<11 原点缺席")?;
    let origin = (f32::from_bits(a), f32::from_bits(b));
    // tile 表（w43① 契约 3：FUN_6f733230 双路径）。
    let slk = read(war3::render::terrain_art::TERRAIN_SLK_PATH)
        .map_err(|e| format!("Terrain.slk 读取失败：{e}"))?;
    let mut table_ids = tile_table_ids(
        data.tileset_flag,
        data.tileset_letter,
        &data.tileset_ids,
        &slk,
    )
    .map_err(|e| format!("tile table: {e}"))?;
    // ref 行（w44② 契约 2：FUN_6f733230 v>6 装载 w3e ref_ids→FUN_6f725520
    // 行获取=CliffTypes 行序）。
    let cslk = read(war3::render::terrain_cliff_types::CLIFF_TYPES_SLK_PATH)
        .map_err(|e| format!("CliffTypes.slk 读取失败：{e}"))?;
    let cliff_types = war3::render::terrain_cliff_types::CliffTypesTable::parse(&cslk)
        .map_err(|e| format!("CliffTypes 解析：{e}"))?;
    let refs = cliff_types
        .ref_rows(&data.ref_ids)
        .map_err(|e| format!("ref 行解析：{e}"))?;
    let grid = corner_grid_from_w3e(
        data.width,
        data.height,
        origin,
        data.tileset_ids.len(),
        &data.tiles,
        LAYER_CAP_DECLARED,
        &refs,
        &mut table_ids,
    )
    .map_err(|e| format!("corner grid: {e}"))?;
    let asm = TerrainTextureAssembly::from_ids(&table_ids, read);
    let errs = asm.errors();
    if !errs.is_empty() {
        return Err(format!("tile textures incomplete: {errs:?}"));
    }
    let payloads = asm.uploadable();
    // 变体旗（w43① 契约 5）：出参数值命名沿留——按载荷宽>高推导（推断
    // 标注：tile 纹理 512×256 宽>高 ⇒ 两出参互比为真）。
    let tiles: Vec<GroundTileRow> = table_ids
        .iter()
        .enumerate()
        .map(|(i, &id)| GroundTileRow {
            id,
            variant_flag: payloads
                .iter()
                .find(|p| p.slot == i)
                .is_some_and(|p| p.width > p.height),
        })
        .collect();
    // 特殊格谓词（E-0300 增补十 E／增补十一 B：FUN_6f72d060 四路真算）：
    // `[rec+0xc]&8`（CELL_SPECIAL_BIT）／斜坡 4 角字符匹配／4 角层差。谓词为真
    // 之格不入块级槽与格级 tile quad——悬崖/斜坡由 cliff 带模型呈现；若全
    // false，则悬崖格被拉伸的地面 tile quad 覆盖（沟壑绘制错）。
    let records = data
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, data.width, t, origin))
        .collect::<Vec<_>>();
    let cells_x = (data.width - 1) as usize;
    let cells_y = (data.height - 1) as usize;
    let mut special_cells = Vec::with_capacity(cells_x * cells_y);
    for row in 0..cells_y {
        for col in 0..cells_x {
            special_cells.push(special_cell(
                &records,
                data.width as usize,
                col as u32,
                row as u32,
                LAYER_CAP_DECLARED,
            ));
        }
    }
    let geoset = build_terrain_geoset(&GeosetBuildInput {
        grid: &grid,
        tiles: &tiles,
        special_cells: &special_cells,
        uv_shift: 0,
    })
    .map_err(|e| format!("geoset build: {e}"))?;
    use war3::render::terrain_block_bounds::{block_sphere, block_z_bounds};
    let block_light_centers = geoset.blocks.iter().map(|block| {
        let bounds = block_z_bounds(
            &records,
            geoset.cell_cols,
            geoset.cell_rows,
            block.col,
            block.row,
            LAYER_CAP_DECLARED,
            u32::from(water_layer_height.is_some()),
            water_layer_height.unwrap_or(0.0),
            f32::INFINITY,
            f32::NEG_INFINITY,
        );
        let [x, y, _] = geoset.slots[block.slot as usize].positions[0];
        block_sphere([x, y], bounds.z_min, bounds.z_max, bounds.sphere_radius).center
    }).collect();
    let rebuild_corners = grid.tile_byte.iter().filter(|b| **b >> 4 != 14).count();
    let ground_z = ground_z_sampler(&grid);
    Ok(GeosetFaceCpu {
        rebuild_refs: refs.len(),
        rebuild_corners,
        view: GeosetRasterView {
            origin: [origin.0, origin.1],
            pixels_per_cell: 16,
        },
        geoset,
        payloads,
        ground_z,
        block_light_centers,
    })
}

/// 地面 z 双线性采样器（CAM-RIDE：九点核采样站 `FUN_6f76fab0` 的产品承接
/// ——引擎实现=x87 采样器全局 `ECX=[0x6fa53908]`；本面=角网格双线性插值
/// 显式声明域。网格均匀步=`corner_grid_from_w3e` 原点 128 对齐断言；域外=
/// 边缘钳制〔引擎采样器域外行为不在档=沿留，钳制为声明形〕；退化网格
/// （<2 角）=首角常值）。
fn ground_z_sampler(
    grid: &war3::render::terrain_geoset::CornerGrid,
) -> std::sync::Arc<war3::world_runtime::camera_fog::GroundZFn> {
    let cols = grid.cols as usize;
    let rows = grid.rows as usize;
    let x0 = grid.position[0][0];
    let y0 = grid.position[0][1];
    let step_x = if cols > 1 {
        grid.position[1][0] - grid.position[0][0]
    } else {
        128.0
    };
    let step_y = if rows > 1 {
        grid.position[cols][1] - grid.position[0][1]
    } else {
        128.0
    };
    let z: Vec<f32> = grid.position.iter().map(|p| p[2]).collect();
    let z0 = z.first().copied().unwrap_or(0.0);
    std::sync::Arc::new(move |px: f32, py: f32| -> f32 {
        if cols < 2 || rows < 2 {
            return z0;
        }
        let fx = ((px - x0) / step_x).clamp(0.0, (cols - 1) as f32);
        let fy = ((py - y0) / step_y).clamp(0.0, (rows - 1) as f32);
        let ix = (fx.floor() as usize).min(cols - 2);
        let iy = (fy.floor() as usize).min(rows - 2);
        let tx = fx - ix as f32;
        let ty = fy - iy as f32;
        let z00 = z[iy * cols + ix];
        let z10 = z[iy * cols + ix + 1];
        let z01 = z[(iy + 1) * cols + ix];
        let z11 = z[(iy + 1) * cols + ix + 1];
        z00 * (1.0 - tx) * (1.0 - ty)
            + z10 * tx * (1.0 - ty)
            + z01 * (1.0 - tx) * ty
            + z11 * tx * ty
    })
}

/// Geoset GPU 面构建（格式绑定；混合档=`GeosetBlendPlan::e0300_o`〔增补四 O
/// 表钉值〕；采样器=生产契约 `storm406_bits=0x4e`〔入口既有声明先例，
/// E-0252 ③公式显式入参〕；矩阵=顶视正交验证面）。
pub(super) fn build_geoset_gpu(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
    face: &GeosetFaceCpu,
) -> Result<TerrainGeosetGpu, String> {
    let vp = face.view.view_proj(&face.geoset);
    let mut gpu = TerrainGeosetGpu::new(
        device,
        queue,
        &face.geoset,
        format,
        &face.payloads,
        &GeosetBlendPlan::e0300_o(),
        GeosetSampler::Terrain {
            storm406_bits: 0x4e,
        },
        &vp,
    )
    .map_err(|e| format!("geoset gpu: {e}"))?;
    gpu.set_block_light_centers(&face.block_light_centers);
    Ok(gpu)
}

// ---------------------------------------------------------------------------
// splat 条带桥面（E-0300 增补十六 §D/§E 消费·SPLAT-W5b；零新 REA job）
// ---------------------------------------------------------------------------

/// splat 条带桥面（渲染侧块划分与真档锚；`splat_host::TerrainSplatStrip` 输入）。
///
/// 网格本体（`vertex_fill::TerrainGrid`）在装配内构建即校验（`from_corner_records`
/// 的尺寸/角数断言＝真档机械验证面），行为验收归 `render_splat_e0300` 套件；
/// 离线入口相机域缺席＝走查器消费沿留（增补十六 §4「无相机＝不调」），网格值
/// 不出装配面（不携死载荷）。
pub(super) struct SplatStripFace {
    /// 块列数＝`(w−1)>>2`（摘要 F7 块划分锚）。
    pub(super) block_cols: u32,
    /// 块行数＝`(h−1)>>2`。
    pub(super) block_rows: u32,
    /// 真档机械锚行（SCENE-SPLATGRID 打印面：x_min/y_min/z 域角数）。
    pub(super) anchor_line: String,
}

/// splat 条带桥装配（w3e→角记录→渲染网格；SPLAT-W5b）。
pub(super) fn build_splat_strip_face(terrain: &TerrainFace) -> Result<SplatStripFace, String> {
    use war3::render::terrain_cliff_fallback::vertex_fill;
    let data = &terrain.data;
    let (a, b) = data.tail10.ok_or("w3e v<11 原点缺席")?;
    let origin = (f32::from_bits(a), f32::from_bits(b));
    let records = data
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, data.width, t, origin))
        .collect::<Vec<_>>();
    // 渲染网格（构建即校验：角数/宽高断言＝增补十六 §D 机械锚）。
    let grid = vertex_fill::TerrainGrid::from_corner_records(
        data.width,
        data.height,
        origin.0,
        origin.1,
        &records,
        LAYER_CAP_DECLARED,
    );
    // 基面 z 域（摘要 F5 锚同式：z=h14×0.25−2048）。
    let (mut zmin, mut zmax) = (f32::INFINITY, f32::NEG_INFINITY);
    for rec in &records {
        let z = rec.decode_z();
        zmin = zmin.min(z);
        zmax = zmax.max(z);
    }
    let anchor_line = format!(
        "x_min={origin0:.1} y_min={origin1:.1} z=[{zmin:.2},{zmax:.2}] corners={} cols={} rows={}",
        records.len(),
        grid.cols,
        grid.rows,
        origin0 = origin.0,
        origin1 = origin.1
    );
    Ok(SplatStripFace {
        block_cols: (data.width - 1) >> 2,
        block_rows: (data.height - 1) >> 2,
        anchor_line,
    })
}

// ---------------------------------------------------------------------------
// cliff 过渡/水面斜坡模型装载链＋装配审计（w44④；E-0300 增补二 H/五 R·S/六 Q/七 T
// ×E-0235 对账消费；零新 REA job）
// ---------------------------------------------------------------------------

/// cliff/斜坡模型链审计计数。
pub(super) struct CliffModelAudit {
    /// cliff 过渡放置请求数（复杂门/方位表不中后）。
    cliff: u32,
    /// 水面斜坡放置请求数。
    ramp: u32,
    /// 复杂 cliff 跳过数（`FUN_6f732fa0`）。
    complex: u32,
    /// 方位串不在表（`FUN_6f733040` 返 0）。
    orient: u32,
    /// 越界类结构化拒数（引擎不设防处）。
    issues: usize,
    /// 池条目数（`.mdl` 请求名去重）。
    pool: usize,
    /// 池内装载成功/失败数。
    loaded: usize,
    failed: usize,
    /// 装配（`FUN_6f749c10` 模型对象侧契约）成功/结构化拒数。
    assembled: usize,
    asm_failed: usize,
}

impl CliffModelAudit {
    pub(super) fn line(&self) -> String {
        format!(
            "requests=cliff{},ramp{} skips=complex{},orient{} issues={} pool={} loaded={} failed={} asm-ok={} asm-fail={} band=see-SCENE-CLIFFBAND",
            self.cliff,
            self.ramp,
            self.complex,
            self.orient,
            self.issues,
            self.pool,
            self.loaded,
            self.failed,
            self.assembled,
            self.asm_failed
        )
    }
}

/// cliff/斜坡模型链审计（w44④；只到「请求名＋池内解析产物＋模型对象侧契约」）。
///
/// 装载链=格枚举 `FUN_6f715ff0`→cliff 放置拼名 `FUN_6f713700`/斜坡拼名
/// `FUN_6f725990`→变体探测 `FUN_6f726570`→池 `FUN_6f748610`→仲裁 `FUN_6f81ab30`
/// （`.mdl`→`.mdx`）→装载头 `FUN_6f819a80`（=`model::parse`）；装配=`FUN_6f749c10`。
/// 本审计行本身不产带几何；放置·变换·吸附·发射序自 w44⑥ 起由 `build_cliff_band_audit`
/// （`SCENE-CLIFFBAND` 行）承载（E-0300 增补八 E 节）。声明输入同 Geoset 面（layer_cap=15）。
pub(super) fn build_cliff_model_audit(
    terrain: &TerrainFace,
    read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
) -> Result<CliffModelAudit, String> {
    let data = &terrain.data;
    let (a, b) = data.tail10.ok_or("w3e v<11 原点缺席")?;
    let origin = (f32::from_bits(a), f32::from_bits(b));
    let cslk = read(war3::render::terrain_cliff_types::CLIFF_TYPES_SLK_PATH)
        .map_err(|e| format!("CliffTypes.slk 读取失败：{e}"))?;
    let cliff_types = CliffTypesTable::parse(&cslk).map_err(|e| format!("CliffTypes 解析：{e}"))?;
    let refs = cliff_types
        .ref_rows(&data.ref_ids)
        .map_err(|e| format!("ref 行解析：{e}"))?;
    let records = data
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, data.width, t, origin))
        .collect::<Vec<_>>();
    let (scan, pool, _cache) = load_terrain_models(
        &records,
        data.width,
        data.height,
        &refs,
        LAYER_CAP_DECLARED,
        read,
    );
    let mut audit = CliffModelAudit {
        cliff: scan.stats.cliff_cells - scan.stats.complex_skips - scan.stats.orient_unmatched,
        ramp: scan.stats.ramp_cells - scan.stats.ramp_gate_skips - scan.stats.no_model_skips,
        complex: scan.stats.complex_skips,
        orient: scan.stats.orient_unmatched,
        issues: scan.issues.len(),
        pool: pool.len(),
        loaded: 0,
        failed: 0,
        assembled: 0,
        asm_failed: 0,
    };
    for (name, entry) in pool.iter() {
        match entry.model() {
            Some(model) => match assemble(model, name) {
                Ok(_) => audit.assembled += 1,
                Err(_) => audit.asm_failed += 1,
            },
            None => audit.failed += 1,
        }
    }
    audit.loaded = audit.pool - audit.failed;
    Ok(audit)
}

/// cliff 带（H/L 码路）／字母码路带的放置·变换·吸附·发射序审计（w44⑥；E-0300 增补八
/// E 节 1–8 纯消费；w44⑧ 增补九 F 节扩列）。
///
/// 条目生成（装载链同上）→放置（`FUN_6f742080`／`6f73f610`，旗=1）→变换（`FUN_6f73e130`）
/// →吸附（`FUN_6f714650`）→类型纹理（`FUN_6f725bc0`／`6f748380`）→发射序（`FUN_6f736c20`
/// cliff 纹理面／`FUN_6f737500` 阴影投影节点段）。规范串 sha256 取前 8 位；预期值=探针
/// `evidence/parsers/e0300-w44f-cliffband-probe.py`（三图双跑 ALL-MATCH）。**GL 站已落**
/// （E-0300 增补十 A/B：`gl=` 字段报投影 pass 与回退类 4 的 record／unit／blend／alpha／
/// 六位生效）；帧面合成仍归 J6 运行期（他机）。w44⑧ 扩列四值（增补九 F 节审计）：`skirt=gate0,calls<N>`
/// ＝裙边体调用数（门 `[0x6fb6a5f0]` 恒 0 ⇒ 每条目恒早退、零设备事件）；`replace-upload=off`＝重放置
/// bit0 支全序（`terrain_cliff_shadow::dispatch_bit0`）逐块跑过且上传段 `FUN_6f73f580` 恒不上传
/// （`ctx+0x150≡0`）；`wire=unreachable`＝线框路（conv≡0）；`mask-tex=<N>`＝掩码贴图记录数
/// （`FUN_6f72abd0` 每块一条；块表＝`block_grid`）。`pending`=近角吸附法线取到边界角占位载荷的
/// 顶点数（继承未决：E-0298 六期 T 边界支）。声明输入：layer_cap=15；块原点由装载记录
/// `block_origin_from_records`（`FUN_6f73d9f0` 式）逐块真值供给；特殊格谓词的位 3 写方未取证
/// （增补十 E），仍以 `false` 声明形供值。
pub(super) fn build_cliff_band_audit(
    terrain: &TerrainFace,
    read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ground: Option<&mut GeosetFaceCpu>,
) -> Result<String, String> {
    let data = &terrain.data;
    let (a, b) = data.tail10.ok_or("w3e v<11 原点缺席")?;
    let origin = (f32::from_bits(a), f32::from_bits(b));
    let cslk = read(war3::render::terrain_cliff_types::CLIFF_TYPES_SLK_PATH)
        .map_err(|e| format!("CliffTypes.slk 读取失败：{e}"))?;
    let cliff_types = CliffTypesTable::parse(&cslk).map_err(|e| format!("CliffTypes 解析：{e}"))?;
    let refs = cliff_types
        .ref_rows(&data.ref_ids)
        .map_err(|e| format!("ref 行解析：{e}"))?;
    let width = data.width as usize;
    let records = data
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, data.width, t, origin))
        .collect::<Vec<_>>();
    // 角点法线载荷（rec+0x10；装载尾部刷新环 FUN_6f73cd30，边界角=零初值占位）。
    let normals = war3::render::terrain_normal::loadtail_normal_pass(
        &records,
        width,
        data.height as usize,
        LAYER_CAP_DECLARED,
    );
    let ctx = CliffBandCtx::new(
        &records,
        &normals,
        data.width,
        data.height,
        origin,
        u32::from(LAYER_CAP_DECLARED),
    )
    .map_err(|e| format!("cliff band ctx：{e}"))?;
    let (scan, pool, _cache) = load_terrain_models(
        &records,
        data.width,
        data.height,
        &refs,
        LAYER_CAP_DECLARED,
        read,
    );
    // 变换后、吸附前的逐条目快照（观察器）——与吸附后、发射序共三份规范串入哈希。
    let mut per_entry: Vec<Vec<String>> = Vec::new();
    let band = build_cliff_band_observed(&ctx, &scan, &pool, &refs, read, |ei, entry| {
        per_entry.push(entry_geom_lines(entry, ei, GeomStage::PostTransform))
    });
    let sha8 = |text: &str| {
        use war3::loader::installroot::Sha256;
        let mut h = Sha256::new();
        h.update(text.as_bytes());
        h.finalize()
            .iter()
            .take(4)
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let face = cliff_face_plan(&band);
    let face_counts = plan_counts(&face);
    let shadow = shadow_projection_plan(&band);
    let shadow_counts = plan_counts(&shadow);
    // w44⑧ 审计四值（E-0300 增补九 F 节）。
    // ①裙边：门 [0x6fb6a5f0] 恒 0 ⇒ 每条目一次调用、恒早退（零设备事件）。
    let skirt_calls = face
        .iter()
        .filter(|op| matches!(op, CliffDrawOp::Skirt { gate: 0, .. }))
        .count();
    let skirt = if skirt_calls == band.entries().count() {
        format!("{AUDIT_SKIRT},calls{skirt_calls}")
    } else {
        format!("mismatch,calls{skirt_calls}")
    };
    // ②重放置 bit0 支全序：逐块置脏后跑全序，上传段恒 off、bit0 清零。
    let z_full = full_z_pass(&records, width, LAYER_CAP_DECLARED);
    let mut repost = band.clone();
    let mut normals2 = normals.clone();
    let mut uploads_ok = true;
    for block in &mut repost.blocks {
        block.dirty |= 1;
        block.gate |= 2;
        let block_origin = block_origin_from_records(&records, data.width, block.col, block.row)
            .unwrap_or([0.0, 0.0]);
        let outcome = dispatch_bit0(
            &records,
            &mut normals2,
            width,
            data.height as usize,
            origin,
            LAYER_CAP_DECLARED,
            block,
            Bit0Inputs {
                z_full: &z_full,
                is_special: &|_, _| false,
                block_origin,
                run_entry_slots: &[],
                inline_slot: None,
            },
        );
        uploads_ok &= matches!(
            outcome,
            Ok(Bit0Outcome::Done(ref post))
                if post.upload == ReplaceUpload::Off && post.dirty_after & 1 == 0
        );
    }
    let replace_upload = if uploads_ok {
        AUDIT_REPLACE_UPLOAD
    } else {
        "n/a"
    };
    // ③掩码贴图记录数＝块表（FUN_6f72abd0 每块一条 16×16）。
    let grid = block_grid(data.width, data.height);
    let st = &band.stats;
    // ④GL 站读数（增补十 A/B）：投影 pass（record 0／unit mode 1／blend 2）＋回退类 4 的
    // 类号表选态（bit9=0）；六位生效由 base 0x7f 差量门机位给出。
    let fb4 = fallback_class(4, 0).ok_or("回退类 4 越类号表")?;
    let alpha = alpha_ref(PROJECTION_BLEND_MODE).ok_or("投影混合档 2 越 alpha 表")?;
    let gl = format!(
        "proj(rec{PROJECTION_RECORD},unit{PROJECTION_UNIT_MODE},blend{PROJECTION_BLEND_MODE},\
         alpha{alpha},eff{})+fb(class4,rec{},fmt{},eff{})",
        effective_text(projection_effective()),
        fb4.state,
        fb4.fmt,
        effective_text(fb4.bits),
    );
    // 阴影投影数据面与呈现状态（E-0300 增补九 F／十 B：掩码像素源未闭 ⇒
    // `shadow-data-present=yes shadow-presented=no`；法线光照未闭 ⇒ `lighting-consumed=no`）。
    let shadow_plan = war3::render::terrain_shadow_projection::build_shadow_projection_plan(
        &band,
        &records,
        &z_full,
        &normals,
        data.width,
        LAYER_CAP_DECLARED,
        war3::render::terrain_cliff_shadow::CTX_FLAGS_CTOR,
        0,
    )
    .ok();
    let shadow_status = war3::render::terrain_shadow_projection::ShadowProjectionStatus::from_plan(
        shadow_plan.as_ref(),
    );
    let shadow_audit = shadow_status.audit_fields();
    let seam = war3::render::terrain_shadow_projection::seam_audit(
        &band,
        &records,
        &z_full,
        data.width,
        LAYER_CAP_DECLARED,
        4.0,
    );
    let seam_summary = seam.summary();
    let submitted = ground.map_or(0, |ground| append_cliff_faces(ground, &band, read));
    Ok(format!(
        "blocks={} entries=hl{},letter{} nodes={} vertices={} snap=near{},write{},gate{},oob{},pending{} \
         type-tex=R{},D{} face=ops{},binds{},emits{},draws{} shadow=nodes{},draws{} geom-post={} geom={} \
         face-sha={} shadow-sha={} skirt={} replace-upload={} wire={} mask-tex={} gl={} body-draws={} \
         {} {}",
        st.blocks_with_entries,
        st.hl,
        st.letter,
        st.nodes,
        st.vertices,
        st.near,
        st.written,
        st.gate_miss,
        st.out_of_range,
        st.boundary_payload,
        st.type_resolved,
        st.type_defaulted,
        face_counts.ops,
        face_counts.binds,
        face_counts.emits,
        face_counts.draws,
        shadow_counts.emits,
        shadow_counts.draws,
        sha8(&geom_text_from(&band, &per_entry)),
        sha8(&geom_text(&band, GeomStage::Final)),
        sha8(&plan_text(&face, DrawPass::CliffFace)),
        sha8(&plan_text(&shadow, DrawPass::ShadowProjection)),
        skirt,
        replace_upload,
        AUDIT_WIRE,
        grid.0 * grid.1,
        gl,
        submitted,
        shadow_audit,
        seam_summary,
    ))
}

/// E-0300 E.8: place the cliff face stations after the ground tile stations,
/// retaining the original block, entry, texture slot and primitive order.
fn append_cliff_faces(
    ground: &mut GeosetFaceCpu,
    band: &war3::render::terrain_cliff_band::CliffBand,
    read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
) -> usize {
    use std::collections::HashMap;
    use war3::render::terrain_art::TerrainTexturePayload;
    use war3::render::terrain_cliff_model::TextureKey;

    let start = ground.geoset.emissions.len();
    let mut next_texture = ground
        .payloads
        .iter()
        .map(|p| p.slot + 1)
        .max()
        .unwrap_or(0);
    let placed_nodes = band.blocks.iter().enumerate().flat_map(|(block, value)| {
        value
            .entries
            .iter()
            .enumerate()
            .filter(|(_, item)| item.placement.is_some())
            .flat_map(move |(entry, item)| item.nodes.iter().map(move |node| (block, entry, node)))
    });
    let textured_nodes = placed_nodes.flat_map(|(block, entry, node)| {
        node.textures
            .iter()
            .map(move |texture| (block, entry, node, texture))
    });

    let mut textures = HashMap::new();
    for (block, entry, node, texture) in textured_nodes {
        let (path, color) = match &texture.key {
            TextureKey::Path(path) | TextureKey::Resolved(path) => (path.as_str(), None),
            TextureKey::DefaultBucket => (
                "",
                Some(war3::render::terrain_cliff_band::DEFAULT_BUCKET_COLOR),
            ),
        };
        let tile = *textures.entry(path.to_owned()).or_insert_with(|| {
            let tile = u16::try_from(next_texture).ok()?;
            let (width, height, rgba) = if let Some(bgra) = color {
                let [b, g, r, a] = bgra.to_le_bytes();
                (1, 1, vec![r, g, b, a])
            } else {
                let loaded = read(path)
                    .ok()
                    .and_then(|bytes| war3::assetflow::decode_blp_bytes(&bytes, 0).ok());
                let Some(surface) = loaded else {
                    eprintln!("CLIFF-TEXTURE-UNRESOLVED path={path}");
                    return None;
                };
                let rgba = war3::render::texture::rgba8_payload(&surface.pixels, 0).ok()?;
                (surface.width, surface.height, rgba)
            };
            ground.payloads.push(TerrainTexturePayload::single_mip(
                next_texture,
                String::new(),
                path.to_owned(),
                width,
                height,
                rgba,
            ));
            next_texture += 1;
            Some(CellTexture::Tile(tile))
        });
        let Some(tile) = tile else { continue };
        for group in &node.groups {
            let indices = match group.mode {
                3 => group.indices.clone(),
                4 => group
                    .indices
                    .windows(3)
                    .enumerate()
                    .flat_map(|(i, t)| {
                        if i % 2 == 0 {
                            [t[0], t[1], t[2]]
                        } else {
                            [t[1], t[0], t[2]]
                        }
                    })
                    .collect(),
                _ => continue,
            };
            if indices.is_empty() {
                continue;
            }
            let slot = ground.geoset.slots.len() as u32;
            let geometry = SlotGeoset {
                positions: node.working.clone(),
                normals: node.normals.clone(),
                uvs: texture.uvs.clone(),
                indices,
            };
            ground.geoset.emissions.push(GeosetEmission {
                block: block as u32,
                entry: entry as u32,
                slot,
                fmt: 2,
                cull_back_faces_in_world: true,
                mode: 3,
                stat: 0,
                texture: tile,
                vertex_count: geometry.vertex_count(),
                index_count: geometry.index_count(),
            });
            ground.geoset.slots.push(geometry);
        }
    }
    ground.geoset.emissions.len() - start
}

// ---------------------------------------------------------------------------
// 水体桥面（R318 WATERWIRE：E-0300 增补十一/十二消费·ev49-a..d 颜色源补证；
// 零新 REA job——本段纯消费已登记证据）
// ---------------------------------------------------------------------------

/// 水体 CPU 桥面（槽几何+帧纹理+混合档——GPU 上传输入）。
pub(super) struct WaterFaceCpu {
    /// 第 0 水层基高，地形块球心与水网格共用。
    pub(super) layer_height: Option<f32>,
    /// 逐块槽几何（`FUN_6f718a70` 产物；空=无水角/无行）。
    pub(super) slots: Vec<WaterBlockSlot>,
    /// Indices into the terrain block grid, in lit water slot order.
    lit_blocks: Vec<usize>,
    /// 逐帧纹理 RGBA8 字节+尺寸（`"%s%02d"` 全帧；空=引擎回退纯色
    /// `0x400000c0`）。
    pub(super) textures: Vec<(Vec<u8>, u32, u32)>,
    /// 帧动画参数+状态（`FUN_6f715270` 单源；None=无行/无动画列）。
    pub(super) anim: Option<(
        war3::render::terrain_water_geom::WaterAnimParams,
        WaterAnimState,
    )>,
    /// E-0234 混合档（`water_alpha_to_blend(alphaMode)` 映射）。
    pub(super) blend: BlendModeE0234,
    /// SCENE-WATER 锚行（机器可核对）。
    pub(super) anchor: String,
}

/// 水体桥面装配（w3e 角记录→逐 4×4 块槽；`FUN_6f71a0f0`/`6f718a70`
/// 契约消费）。
pub(super) fn build_water_face(
    terrain: &TerrainFace,
    read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
) -> WaterFaceCpu {
    let data = &terrain.data;
    let origin = match data.tail10 {
        Some((a, b)) => (f32::from_bits(a), f32::from_bits(b)),
        None => {
            return WaterFaceCpu {
                slots: Vec::new(),
                lit_blocks: Vec::new(),
                textures: Vec::new(),
                anim: None,
                layer_height: None,
                blend: BlendModeE0234::Alpha,
                anchor: "SCENE-WATER unresolved reason=no-origin".into(),
            }
        }
    };
    let records: Vec<CornerRecordLoad> = data
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, data.width, t, origin))
        .collect();
    if !has_water_corners(&records) {
        return WaterFaceCpu {
            slots: Vec::new(),
            lit_blocks: Vec::new(),
            textures: Vec::new(),
            anim: None,
            layer_height: None,
            blend: BlendModeE0234::Alpha,
            anchor: "SCENE-WATER none=0 quads=0 reason=no-water-corners".into(),
        };
    }
    // Water.slk 行（tileset 回退面=w44⑫ 声明形）。
    let row = match read(WATER_SLK_PATH)
        .map_err(|e| e.to_string())
        .and_then(|b| WaterSlkTable::parse(&b).map_err(|e| e.to_string()))
        .ok()
        .and_then(|t| t.lookup_with_fallback(data.tileset_letter, 0).cloned())
    {
        Some(r) => r,
        None => {
            return WaterFaceCpu {
                slots: Vec::new(),
                lit_blocks: Vec::new(),
                textures: Vec::new(),
                anim: None,
                layer_height: None,
                blend: BlendModeE0234::Alpha,
                anchor: "SCENE-WATER unresolved reason=no-water-row".into(),
            }
        }
    };
    let layer_height = row.height * WATER_HEIGHT_SCALE;
    // MiscData [Water] 深度三标（FUN_6f72b270 读形——缺键显式拒绝不猜）。
    let cfg = match read("UI\\MiscData.txt")
        .map_err(|e| e.to_string())
        .and_then(|t| WaterDepthConfig::from_miscdata(&t))
    {
        Ok(c) => c,
        Err(e) => {
            return WaterFaceCpu {
                slots: Vec::new(),
                lit_blocks: Vec::new(),
                textures: Vec::new(),
                anim: None,
                layer_height: Some(layer_height),
                blend: BlendModeE0234::Alpha,
                anchor: format!("SCENE-WATER unresolved reason=miscdata {e}"),
            }
        }
    };
    // 深度色 LUT（FUN_6f72b270+6f71ef30：四色列=ev49-c/d 装载形 0xAARRGGBB）。
    let lut = WaterDepthLut::build(
        cfg,
        row.s_min_argb,
        row.s_max_argb,
        row.d_min_argb,
        row.d_max_argb,
    );
    // 格域换算：TerrainRenderData.width=角点列数（SCENE-TERRAIN w=129）——
    // 水格谓词域=cell 数=角点−1（FUN_6f71a0f0 col∈[0,cell)）。
    let width_cells = data.width.saturating_sub(1);
    let height_cells = data.height.saturating_sub(1);
    let block_cols = width_cells.div_ceil(4);
    let block_rows = height_cells.div_ceil(4);
    let mut slots = Vec::new();
    let mut lit_blocks = Vec::new();
    let lighting_enabled = water_lighting_to_state(row.lighting) == 8;
    let mut quads = 0usize;
    for brow in 0..block_rows {
        for bcol in 0..block_cols {
            if let Some(s) = build_water_block_slot(
                &records,
                width_cells,
                height_cells,
                bcol,
                brow,
                LAYER_CAP_DECLARED,
                1,
                0,
                layer_height,
                row.cells,
                &lut,
            ) {
                quads += s.indices.len() / 6;
                slots.push(s);
                if lighting_enabled {
                    lit_blocks.push((brow * block_cols + bcol) as usize);
                }
            }
        }
    }
    // 帧纹理：`"%s%02d"` 首帧（装载失败=引擎回退纯色面，如实记审计）。
    let slots_len = slots.len();
    // 帧纹理：`"%s%02d"` 逐帧装载（FUN_6f743420 帧序列形；裸名→.blp 回退
    // =引擎名字解析承载；单帧失败即停=如实回退纯色面）。
    let mut textures = Vec::new();
    if !row.tex_file.is_empty() {
        for i in 0..row.num_tex {
            let base = format!("{}{i:02}", row.tex_file);
            let Some(b) = read(&base).or_else(|_| read(&format!("{base}.blp"))).ok() else {
                break;
            };
            let Some(surface) = war3::assetflow::decode_blp_bytes(&b, 0).ok() else {
                break;
            };
            textures.push((surface.bytes().to_vec(), surface.width, surface.height));
        }
    }
    // 帧动画（FUN_6f715270 单源参数＋初始态 0/±1——FUN_6f743420 态初装形）。
    let anim = {
        let params = row.water_anim_params();
        let state = WaterAnimState {
            u_off: 0.0,
            v_off: 0.0,
            z_off: 0.0,
            dir_x: 1,
            dir_y: 1,
            dir_z: 1,
            time_acc: 0.0,
            tex_idx: 0,
        };
        Some((params, state))
    };
    let tex_note = if textures.is_empty() {
        format!(
            "tex=0(fallback) tex_path={}",
            row.texture_name0().unwrap_or_else(|| "<none>".into())
        )
    } else {
        format!("tex={}of{}", textures.len(), row.num_tex)
    };
    // 行身份＋动画参数锚（数值面——行驱动结果如实）。
    let anim_note = format!(
        " row={}.{} rate=({:.6},{:.6},{:.6}) tex_rate={:.3} rev=({},{})",
        row.water_id[0] as char,
        row.water_id[1] as char,
        row.rate_xyz[0],
        row.rate_xyz[1],
        row.rate_xyz[2],
        row.tex_rate,
        row.rev_x as u8,
        row.rev_y as u8,
    );
    WaterFaceCpu {
        layer_height: Some(layer_height),
        slots,
        lit_blocks,
        textures,
        anim,
        blend: match water_alpha_to_blend(row.alpha_mode) {
            3 => BlendModeE0234::AdditiveAlpha,
            4 => BlendModeE0234::ModulateDst,
            5 => BlendModeE0234::DstSrcColor,
            1 | 2 => BlendModeE0234::Alpha,
            _ => BlendModeE0234::Opaque,
        },
        anchor: format!(
            "SCENE-WATER blocks={blocks} quads={quads} cells={cells} lighting={lighting} {tex_note}{anim_note}",
            blocks = slots_len,
            cells = row.cells,
            lighting = u8::from(lighting_enabled),
        ),
    }
}

/// 水体 GPU 装配（E-0300 增补十二 D 消费：顶视正交验证面矩阵同源=geoset
/// `face.view.view_proj`；混合档=CPU 面已映射 E-0234 档）。
pub(super) fn build_water_gpu(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
    water: &WaterFaceCpu,
    geoset: &GeosetFaceCpu,
) -> Result<TerrainWaterGpu, String> {
    let vp = geoset.view.view_proj(&geoset.geoset);
    let tex_refs: Vec<(&[u8], u32, u32)> = water
        .textures
        .iter()
        .map(|(b, w, h)| (b.as_slice(), *w, *h))
        .collect();
    let mut gpu = TerrainWaterGpu::new(
        device,
        queue,
        &vp,
        format,
        &water.slots,
        water.blend,
        &tex_refs,
        water.anim.clone(),
    )
    .map_err(|e| format!("water gpu: {e}"))?;
    if !water.lit_blocks.is_empty() {
        let centers: Vec<_> = water
            .lit_blocks
            .iter()
            .map(|&block| geoset.block_light_centers[block])
            .collect();
        gpu.enable_lighting(&centers);
    }
    Ok(gpu)
}
