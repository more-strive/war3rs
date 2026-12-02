//! 地形线框索引转换（`ConvPath`）、瘟疫内联叠加层（`InlineEntryBand`）与纹理尺寸变体旗
//! （`TileVariantFlagSource`）（E-0300 增补十四 D 节消费·w44⑱ W19-W；销案 `GEOSET_UNSUPPORTED` 8→5）。
//!
//! 证据摘要：`evidence/summaries/e0300-w18-ribb-geoset-probe.txt`（sha256 `4f780574…`，`PASS=97 / FAIL=0`）。

// ── 地址与常量锚（E-0300 增补十四 D） ──

/// `FUN_6f73de40`（线框门控：`!(ctx+0x970 & 0x8000) && ((ctx+0x970 >> 6) & 1)`）。
pub const FN_WIREFRAME_GATE: u32 = 0x6f73_de40;
/// `FUN_6f705090`（索引绘制分发体：非线框直发+统计，线框转发 `6f705120`）。
pub const FN_INDEXED_DRAW_DISPATCH: u32 = 0x6f70_5090;
/// `FUN_6f705120`（线框索引转换体：mode=3 三角→6/3 线、mode=4 三角带→12/2 线、其余直通）。
pub const FN_WIREFRAME_INDEX_CONV: u32 = 0x6f70_5120;
/// `FUN_6f73cf60`（线框位写方，全 `.text` 0 处直接调用方）。
pub const FN_WIREFRAME_FLAG_WRITER: u32 = 0x6f73_cf60;
/// `FUN_6f705090` 全 `.text` 精确 5 处调用站点 VA。
pub const VA_CONV_5090_CALLERS: [u32; 5] = [
    0x6f73_6d07,
    0x6f73_7585,
    0x6f73_75ee,
    0x6f73_7848, // 地面
    0x6f73_7a39, // 水体（硬编码 wire=0, fwd=-1）
];

/// `FUN_6f73ee20`（瘟疫内联条带槽 `TerrainModel+0x14` 重建体）。
pub const FN_BLIGHT_BAND_BUILD: u32 = 0x6f73_ee20;
/// `FUN_6f73f240` → `FUN_6f6cd4c0` → `FUN_6f73aff0`（`"TileSets"` 查表并装入 `ctx+0x1d4` 与 `ctx+0x1d8=(W>H)`）。
pub const FN_BLIGHT_TEX_LOAD: u32 = 0x6f73_f240;
pub const FN_BLIGHT_TILESETS_LOOKUP: u32 = 0x6f6c_d4c0;
pub const FN_BLIGHT_TEX_SET: u32 = 0x6f73_aff0;
/// `FUN_6f703410`（瘟疫贴图空指针回退：`6f703410(2, 1)`）。
pub const FN_BLIGHT_TEX_FALLBACK: u32 = 0x6f70_3410;
/// `FUN_6f715510`（瘟疫扩展变体映射，80 组真字节对拍）。
pub const FN_BLIGHT_VARIATION_EXPAND: u32 = 0x6f71_5510;
/// `FUN_6f715680` / `FUN_6f73f140`（角记录瘟疫位 `rec+0xc bit2` 写方）。
pub const FN_BLIGHT_CORNER_WRITER_A: u32 = 0x6f71_5680;
pub const FN_BLIGHT_CORNER_WRITER_B: u32 = 0x6f73_f140;

/// `FUN_6f6fe930`（纹理尺寸查询：`EDX = W`，栈出参 `[ebp+8] = H`）。
pub const FN_TEXTURE_GET_DIMS: u32 = 0x6f6f_e930;
/// `FUN_6f6fe930` 全 `.text` 精确 6 处调用站点 VA。
pub const VA_TEX_DIMS_6_CALLERS: [u32; 6] = [
    0x6f6d_17d6,
    0x6f6e_bc7a,
    0x6f6e_cce3,
    0x6f6f_daeb,
    0x6f71_3f2f, // 地面层 tile+0xc
    0x6f73_b033, // 瘟疫层 ctx+0x1d8
];

/// `FUN_6f70c510` 构造 `ctx+0x970` 缺省旗标（bit6=0 线框关，bit10=1 瘟疫层默认开）。
pub const TERRAIN_CTX_DEFAULT_FLAGS: u32 = 0x7d91;
/// `ctx+0x970 bit6`（线框开关）。
pub const TERRAIN_FLAG_WIREFRAME_BIT: u32 = 1 << 6;
/// `ctx+0x970 bit15`（线框抑制屏蔽位）。
pub const TERRAIN_FLAG_WIREFRAME_SUPPRESS_BIT: u32 = 1 << 15;
/// `ctx+0x970 bit10`（瘟疫内联层绘制门，`0x400`）。
pub const TERRAIN_FLAG_BLIGHT_BIT: u32 = 0x0400;

/// 瘟疫层 tile ID（`0xfe`）。
pub const BLIGHT_TILE_ID: u8 = 0xfe;
/// 角记录 `+0x0c bit2`（瘟疫标记位）。
pub const BLIGHT_CORNER_BIT: u8 = 1 << 2;
/// 排序路跳过哨兵字节（`byte[+0x18] == 0xf0`）。
pub const BLIGHT_SORTED_SKIP_SENTINEL: u8 = 0xf0;
/// 瘟疫空贴图回退参数（`FUN_6f703410(2, 1)`）。
pub const BLIGHT_FALLBACK_ARGS: (u32, u32) = (2, 1);
/// 非排序路瘟疫层混合实参（`blend_arg = 2`）。
pub const BLIGHT_UNSORTED_BLEND_ARG: u32 = 2;
/// `"TileSets"` SLK/INI 段名（`0x6fa52e60`）。
pub const BLIGHT_TILESETS_SECTION: &str = "TileSets";
/// 线框输出图元模式（`1` = `LINES`）。
pub const DRAW_MODE_LINES: u32 = 1;
/// 三角形列表模式（`3` = `TRIANGLES`）。
pub const DRAW_MODE_TRIANGLES: u32 = 3;
/// 三角形带模式（`4` = `TRIANGLE_STRIP`）。
pub const DRAW_MODE_TRIANGLE_STRIP: u32 = 4;

// ── 1. ConvPath：线框门控与索引转换（FUN_6f73de40 / 6f705090 / 6f705120） ──

/// `FUN_6f73de40(ctx)`：线框模式门控。
///
/// 若 `ctx_flags & 0x8000` 置位返回 `false`，否则返回 `(ctx_flags >> 6) & 1 != 0`。
pub const fn wireframe_gate(ctx_flags: u32) -> bool {
    if ctx_flags & TERRAIN_FLAG_WIREFRAME_SUPPRESS_BIT != 0 {
        false
    } else {
        (ctx_flags & TERRAIN_FLAG_WIREFRAME_BIT) != 0
    }
}

/// `FUN_6f705120(mode, indices)`：线框索引转换核（`Q3_emu_705120_conv_modes` 三臂逐索引对拍）。
///
/// - `mode == 3`（三角形列表）：每 3 索引 `(a,b,c)` → 6 线段索引 `[a, b, b, c, c, a]`，输出模式 `1`；
/// - `mode == 4`（三角带）：每相邻 2 步 `(v0,v1,v2,v3)`（`((n-3)>>1)+1` 组）→
///   12 线段索引 `[v0,v1, v1,v2, v2,v0, v2,v1, v1,v3, v3,v2]`，输出模式 `1`；
/// - 其余 `mode`：原样直通。
pub fn convert_wireframe_indices(mode: u32, indices: &[u16]) -> (u32, Vec<u16>) {
    let n = indices.len();
    match mode {
        DRAW_MODE_TRIANGLES => {
            let tris = n / 3;
            let mut out = Vec::with_capacity(tris * 6);
            for i in (0..tris * 3).step_by(3) {
                let (a, b, c) = (indices[i], indices[i + 1], indices[i + 2]);
                out.extend_from_slice(&[a, b, b, c, c, a]);
            }
            (DRAW_MODE_LINES, out)
        }
        DRAW_MODE_TRIANGLE_STRIP => {
            let mut out = Vec::new();
            if n > 2 {
                let pairs = ((n - 3) >> 1) + 1;
                out.reserve(pairs * 12);
                for k in 0..pairs {
                    let base = k * 2;
                    if base + 3 < n {
                        let (v0, v1, v2, v3) = (
                            indices[base],
                            indices[base + 1],
                            indices[base + 2],
                            indices[base + 3],
                        );
                        out.extend_from_slice(&[v0, v1, v1, v2, v2, v0, v2, v1, v1, v3, v3, v2]);
                    }
                }
            }
            (DRAW_MODE_LINES, out)
        }
        _ => (mode, indices.to_vec()),
    }
}

/// `FUN_6f70a260(mode, idx_cnt)` 图元计数助手。
pub const fn primitive_count_for_mode(mode: u32, idx_cnt: usize) -> usize {
    match mode {
        DRAW_MODE_LINES => idx_cnt / 2,
        DRAW_MODE_TRIANGLES => idx_cnt / 3,
        DRAW_MODE_TRIANGLE_STRIP => idx_cnt.saturating_sub(2),
        _ => 0,
    }
}

/// `FUN_6f705090` 索引绘制分发结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexedDrawDispatch {
    /// 送入 `FUN_6f0e3520` 的图元模式。
    pub out_mode: u32,
    /// 送入 `FUN_6f0e3520` 的索引切片。
    pub out_indices: Vec<u16>,
    /// 线框支且 `fwd_mat != -1` 时先绑定的线框纯色材质 ID（`6f703b80(fwd_mat, 2)→6f704950`）。
    pub bound_wire_mat: Option<i32>,
    /// 非线框支且 `stat_bucket != -1` 时累加的 `(bucket, draw_calls_inc=1, prim_count)`。
    pub stat_update: Option<(i32, usize, usize)>,
}

/// `FUN_6f705090(mode, indices, stat_bucket, wire_flag, fwd_mat)` 分发体。
pub fn dispatch_indexed_draw(
    mode: u32,
    indices: &[u16],
    stat_bucket: i32,
    wire_flag: bool,
    fwd_mat: i32,
) -> IndexedDrawDispatch {
    if !wire_flag {
        let stat_update = if stat_bucket != -1 {
            Some((
                stat_bucket,
                1,
                primitive_count_for_mode(mode, indices.len()),
            ))
        } else {
            None
        };
        IndexedDrawDispatch {
            out_mode: mode,
            out_indices: indices.to_vec(),
            bound_wire_mat: None,
            stat_update,
        }
    } else {
        let (out_mode, out_indices) = convert_wireframe_indices(mode, indices);
        IndexedDrawDispatch {
            out_mode,
            out_indices,
            bound_wire_mat: if fwd_mat != -1 { Some(fwd_mat) } else { None },
            stat_update: None,
        }
    }
}

// ── 2. TileVariantFlagSource：FUN_6f6fe930 纹理尺寸 W/H 判定 ──

/// `FUN_6f6fe930` 纹理尺寸比较（`EDX = W, stack = H`；`cmp W, H; setg cl` 有符号比较）。
///
/// 地面层 `tile+0xc`（`0x6f713f39..44`）与瘟疫层 `ctx+0x1d8`（`0x6f73b03d..4b`）共用同一公式。
pub const fn tile_variant_flag_from_dims(width: u32, height: u32) -> bool {
    (width as i32) > (height as i32)
}

/// 从 TGA 18 B 头读取 `(width, height)`（`FUN_6f195b50`：`+0x0c=u16 W, +0x0e=u16 H`）。
pub fn tga_header_dims(header: &[u8]) -> Option<(u32, u32)> {
    if header.len() < 16 {
        return None;
    }
    let w = u16::from_le_bytes([header[0x0c], header[0x0d]]) as u32;
    let h = u16::from_le_bytes([header[0x0e], header[0x0f]]) as u32;
    Some((w, h))
}

/// 从 BLP1/BLP2 头读取 `(width, height)`（`FUN_6f1957a0`：`+0x0c=u32 W, +0x10=u32 H`）。
pub fn blp_header_dims(header: &[u8]) -> Option<(u32, u32)> {
    if header.len() < 20 {
        return None;
    }
    let w = u32::from_le_bytes([header[0x0c], header[0x0d], header[0x0e], header[0x0f]]);
    let h = u32::from_le_bytes([header[0x10], header[0x11], header[0x12], header[0x13]]);
    Some((w, h))
}

// ── 3. InlineEntryBand：瘟疫地面叠加层 TerrainModel+0x14 全链 ──

/// `FUN_6f715510(&var, seed)`：瘟疫扩展变体映射（`Q3_emu_715510_blight_variation` 80 组逐位对拍）。
///
/// - `v ∉ {0, 15}` → `v | 0x100`；
/// - `v ∈ {0, 15}` 按 `rem = seed % 18`：`16 → 0x10f`、`17 → 0x100`、`0..15 → rem | 0x300`。
pub const fn blight_variation_expand(v: u32, seed: u32) -> u32 {
    if v != 0 && v != 15 {
        return v | 0x100;
    }
    let rem = seed % 18;
    if rem == 16 {
        0x10f
    } else if rem == 17 {
        0x100
    } else {
        rem | 0x300
    }
}

/// 由单格四角 `rec+0x0c` 字节计算 4-bit 瘟疫掩码（`bit2 = 0x04`）。
pub const fn blight_cell_mask(corner_flags_0c: [u8; 4]) -> u8 {
    let mut mask = 0u8;
    if corner_flags_0c[0] & BLIGHT_CORNER_BIT != 0 {
        mask |= 1;
    }
    if corner_flags_0c[1] & BLIGHT_CORNER_BIT != 0 {
        mask |= 2;
    }
    if corner_flags_0c[2] & BLIGHT_CORNER_BIT != 0 {
        mask |= 4;
    }
    if corner_flags_0c[3] & BLIGHT_CORNER_BIT != 0 {
        mask |= 8;
    }
    mask
}

/// `ctx+0x970 & 0x400` 瘟疫内联层绘制门（非排序路 `0x6f7378a6` 与排序路 `0x6f73dee9` 同门）。
pub const fn blight_render_enabled(ctx_flags: u32) -> bool {
    (ctx_flags & TERRAIN_FLAG_BLIGHT_BIT) != 0
}

/// 瘟疫纹理绑定状态（`ctx+0x1d4` 纹理句柄 + `ctx+0x1d8` 扩展旗）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlightTextureState {
    /// `ctx+0x1d4`：已加载纹理句柄（`None` 时 `FUN_6f73ee20` 回退至 `FUN_6f703410(2, 1)`）。
    pub texture_id: Option<u32>,
    /// `ctx+0x1d8`：扩展纹理旗标 `tile_variant_flag_from_dims(W, H)`。
    pub extended_atlas: bool,
}

impl BlightTextureState {
    /// 由纹理句柄与尺寸构造（对应 `FUN_6f73aff0`）。
    pub const fn from_loaded(texture_id: u32, width: u32, height: u32) -> Self {
        Self {
            texture_id: Some(texture_id),
            extended_atlas: tile_variant_flag_from_dims(width, height),
        }
    }

    /// 空贴图态（触发回退 `6f703410(2, 1)`）。
    pub const fn fallback() -> Self {
        Self {
            texture_id: None,
            extended_atlas: false,
        }
    }

    /// 若 `texture_id` 为 `None` 则返回回退调用参数 `(2, 1)`。
    pub const fn fallback_args(&self) -> Option<(u32, u32)> {
        if self.texture_id.is_none() {
            Some(BLIGHT_FALLBACK_ARGS)
        } else {
            None
        }
    }
}

/// `TerrainModel+0x14` 瘟疫内联条带中的单格记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlightCellEntry {
    pub col: u32,
    pub row: u32,
    /// 四角原始 4-bit 瘟疫掩码（`1..=15`；0 格无瘟疫不入带）。
    pub mask: u8,
    /// 当 `extended_atlas` 为 `true` 时经 `FUN_6f715510` 扩展后的变体码，否则等于 `mask as u32`。
    pub variation_code: u32,
}

/// `TerrainModel+0x14` 瘟疫内联条带重建产物（`FUN_6f73ee20`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlightInlineBand {
    /// 固定 `tile_id = 0xfe`。
    pub tile_id: u8,
    /// 使用的纹理状态（含是否触发 `6f703410(2, 1)` 回退）。
    pub texture: BlightTextureState,
    /// `TerrainModel+0x18` 排序哨兵字节（空带写 `0xf0` 供排序路跳过，有格写 `0xfe`）。
    pub sentinel_byte: u8,
    /// 块内有效瘟疫格列表。
    pub cells: Vec<BlightCellEntry>,
}

/// `FUN_6f73ee20`：按块内各格四角 `rec+0x0c` 标志重建 `TerrainModel+0x14` 瘟疫内联条带。
///
/// `seed_fn(col, row)` 提供格随机种子（在 `extended_atlas == true` 时传给 `FUN_6f715510`）。
pub fn build_blight_inline_band(
    texture: BlightTextureState,
    cell_corners: &[(u32, u32, [u8; 4])],
    mut seed_fn: impl FnMut(u32, u32) -> u32,
) -> BlightInlineBand {
    let mut cells = Vec::new();
    for &(col, row, flags_0c) in cell_corners {
        let mask = blight_cell_mask(flags_0c);
        if mask == 0 {
            continue;
        }
        let variation_code = if texture.extended_atlas {
            blight_variation_expand(mask as u32, seed_fn(col, row))
        } else {
            mask as u32
        };
        cells.push(BlightCellEntry {
            col,
            row,
            mask,
            variation_code,
        });
    }
    let sentinel_byte = if cells.is_empty() {
        BLIGHT_SORTED_SKIP_SENTINEL
    } else {
        BLIGHT_TILE_ID
    };
    BlightInlineBand {
        tile_id: BLIGHT_TILE_ID,
        texture,
        sentinel_byte,
        cells,
    }
}

/// `FUN_6f737860`（非排序路）与 `FUN_6f73de70`（排序路）对 `&model+0x14` 的绘制消费门判定。
pub fn should_draw_blight_inline_band(
    ctx_flags: u32,
    band: &BlightInlineBand,
    sorted_path: bool,
) -> bool {
    if !blight_render_enabled(ctx_flags) || band.cells.is_empty() {
        return false;
    }
    if sorted_path && band.sentinel_byte == BLIGHT_SORTED_SKIP_SENTINEL {
        return false;
    }
    true
}
