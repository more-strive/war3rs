// ── 纯函数转录 ──

use super::*;

/// FUN_6f7433d0：角点地面 tile 号=+8 字节**高 nibble**；==0xe（普通角标记，
/// `FUN_6f741980` 的 `0xe0|低 nibble`）取低 nibble。
pub fn corner_tile_number(tile_byte: u8) -> u8 {
    let hi = tile_byte >> 4;
    if hi != 0xe {
        hi
    } else {
        tile_byte & 0xf
    }
}

/// FUN_6f71e7e0 的层项（`SortableTile{+0 tile 号,+4 角掩码,+8=rec+9&0x1f}`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortableTile {
    /// tile 号（`FUN_6f7433d0` 四角值，升序去重）。
    pub tile: u8,
    /// 角掩码：bit1=TL(c0)、bit0=TR(c1)、bit3=BL(c2)、bit2=BR(c3)。
    pub mask: u8,
    /// 变体位（本格左上角记录 +9 字节 &0x1f）。
    pub variant: u8,
}

/// FUN_6f71e7e0（逐格分层）：四角 tile 号升序选择排序→每个不同号出一层。
///
/// `corners`=角序 (c0,c1,c2,c3)=(TL,TR,BL,BR) 的 [`corner_tile_number`] 值；
/// `variant_bits`=`rec(x,y)+9 & 0x1f`。**首层（最小 tile 号）掩码覆写**：
/// `rec+9 bit0` 置→0xf 全覆盖，否则 0（入表判定用**覆写前**掩码——首层恒
/// 入表；E-0300 J6「首层=底 tile」）。
pub fn cell_layers(corners: [u8; 4], variant_bits: u8) -> Vec<SortableTile> {
    let mut sorted = corners;
    // 交换排序（伪码形：i=0..2、j=i+1..3，a[j]<a[i] 即交换）→升序。
    for i in 0..4 {
        for j in (i + 1)..4 {
            if sorted[j] < sorted[i] {
                sorted.swap(i, j);
            }
        }
    }
    let variant = variant_bits & 0x1f;
    let mut out = Vec::with_capacity(4);
    let mut first = true;
    let mut prev: i32 = -2;
    for &v in &sorted {
        let v = i32::from(v);
        if v == prev {
            continue;
        }
        prev = v;
        let computed = {
            let mut m = 0u8;
            if i32::from(corners[0]) == v {
                m |= 0b0010;
            }
            if i32::from(corners[1]) == v {
                m |= 0b0001;
            }
            // E-0300 J6：0x6f71e859 先读 BR，0x6f71e866 后读 BL，
            // 0x6f71e8de..0x6f71e8eb 按 BL、BR 的顺序分别置 8、4。
            if i32::from(corners[2]) == v {
                m |= 0b1000;
            }
            if i32::from(corners[3]) == v {
                m |= 0b0100;
            }
            m
        };
        if computed == 0 {
            continue;
        }
        let mask = if first {
            first = false;
            if variant & 1 != 0 {
                0xf
            } else {
                0
            }
        } else {
            computed
        };
        out.push(SortableTile {
            tile: v as u8,
            mask,
            variant,
        });
    }
    out
}

/// FUN_6f715510（变体旗装配，tile 表 +0xc≠0 时逐 CellInfo 调用）：`mask`=
/// SortableTile+4，`variant`=SortableTile+8。返回新 F（掩码|旗）。
///
/// F∈{0xf,0}：`v=variant%0x12`——0x10→0xf、0x11→0、其余→`v|0x200`；恒 `|=0x100`。
/// 其余 F（过渡部分掩码）：仅 `|=0x100`。
pub fn apply_variant_flags(mask: u8, variant: u8) -> u32 {
    let f = u32::from(mask);
    let f = if f == 0xf || f == 0 {
        let v = u32::from(variant) % 0x12;
        if v == 0x10 {
            0xf
        } else if v == 0x11 {
            0
        } else {
            v | 0x200
        }
    } else {
        f
    };
    f | 0x100
}

/// 内缩表取值：`T[d+(2·cap+(P==0x40))·2]`——偏移恒偶，表 `{1,−1}`×4 下取值
/// 仅随 d 奇偶（能力位与 P==0x40 特例对本式无影响）。
fn inset(d: i32) -> f32 {
    UV_INSET[(d & 1) as usize]
}

/// FUN_6f743c60（UV·U）。`p`=P（纹素/格单位），`f`=掩码|变体旗，`d`=dx∈{0,1}。
///
/// `U=(d·P + T_u[…] + (F&3)·P + [F&0x200]·4P) / (P·(4 或 F&0x100 时 8))`。
/// 各项=小整数与 2 的幂分母→f32 精确（x87 扩展精度→单次存 f32 同值）。
pub fn uv_u(p: u32, f: u32, d: i32) -> f32 {
    let num = d as f32 * p as f32
        + inset(d)
        + (f & 3) as f32 * p as f32
        + if f & 0x200 != 0 { (p * 4) as f32 } else { 0.0 };
    let columns = if f & 0x100 != 0 { 8 } else { 4 };
    num / (p * columns) as f32
}

/// FUN_6f743d70（UV·V）：`V=(d·P + T_v[…] + ((F>>2)&0x3f)·P) / (4P)`。
/// 宽图的变体位于右半区，两种图集均为四行。
pub fn uv_v(p: u32, f: u32, d: i32) -> f32 {
    let num = d as f32 * p as f32 + inset(d) + ((f >> 2) & 0x3f) as f32 * p as f32;
    num / (p * 4) as f32
}

/// FUN_6f72cf30（4 角悬崖层差判定；增补十一 W12-3 勘正：公式逐位正确，但语义实为
/// 4 角悬崖层差格而非水域格——水域判定见 `FUN_6f72e430` 的 `rec+0xc bit4`）：
/// 本格左上角记录 +0xa 低 nibble（层号）与 (x+1,y)/(x,y+1)/(x+1,y+1) 三邻角任一不等→true。
/// 越界角=无记录（引擎读越界未证——本层不计入比较）。
pub fn cell_is_water(grid: &CornerGrid, x: u32, y: u32) -> bool {
    let Some(base) = grid.level(x, y) else {
        return false;
    };
    WATER_NEIGHBORS.iter().any(|&(dx, dy)| {
        grid.level(x.wrapping_add_signed(dx), y.wrapping_add_signed(dy))
            .is_some_and(|l| l != base)
    })
}

/// FUN_6f725030（块格域）：`[col<<2, col<<2+4)` 钳 `[0, cols−1)`、
/// `[row<<2, row<<2+4)` 钳 `[0, rows−1)`（cols/rows=角点列/行数）。返回
/// `(x0, x1, y0, y1)`（半开区间）。
pub fn block_bounds(cols: u32, rows: u32, col: u32, row: u32) -> (u32, u32, u32, u32) {
    let x0 = col << 2;
    let y0 = row << 2;
    (
        x0,
        (x0 + BLOCK_CELLS).min(cols.saturating_sub(1)),
        y0,
        (y0 + BLOCK_CELLS).min(rows.saturating_sub(1)),
    )
}

/// 块表维：`ceil((cols−1)/4)×ceil((rows−1)/4)`（E-0268 面②`FUN_6f725f80` 行
/// 步长 `((W−2)>>2)+1` 同形）。
pub fn block_grid(cols: u32, rows: u32) -> (u32, u32) {
    (
        (cols - 1).div_ceil(BLOCK_CELLS),
        (rows - 1).div_ceil(BLOCK_CELLS),
    )
}

/// 0x4c 步槽（`AUWEGeoset`，J3 布局）：位置流(+0xc)/法线流(+0x1c)/UV 流(+0x2c)/
/// u16 索引(+0x3c)。
#[derive(Debug, Clone, PartialEq)]
pub struct SlotGeoset {
    /// 位置流（12B/顶点）。
    pub positions: Vec<[f32; 3]>,
    /// 法线流（12B/顶点）。
    pub normals: Vec<[f32; 3]>,
    /// UV 流（8B/顶点）。
    pub uvs: Vec<[f32; 2]>,
    /// u16 索引（`+0x40`=计数）。
    pub indices: Vec<u16>,
}

impl SlotGeoset {
    /// 顶点数（`+0x10`）。
    pub fn vertex_count(&self) -> u32 {
        self.positions.len() as u32
    }

    /// 索引数（`+0x40`）。
    pub fn index_count(&self) -> u32 {
        self.indices.len() as u32
    }

    /// FUN_6f741610 交织上传形：32B/顶点={位置 xyz, 法线 xyz, UV xy}（LE f32）。
    pub fn upload_interleave(&self) -> Vec<u8> {
        debug_assert_eq!(self.positions.len(), self.normals.len());
        debug_assert_eq!(self.positions.len(), self.uvs.len());
        let mut out = Vec::with_capacity(self.positions.len() * GEOSET_VERTEX_STRIDE);
        for ((p, n), uv) in self.positions.iter().zip(&self.normals).zip(&self.uvs) {
            for v in p.iter().chain(n.iter()).chain(uv.iter()) {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        out
    }
}

/// FUN_6f740cb0（条目槽拷贝体，w43① 契约 1 落码）：门=块级槽≠−1∧条目槽
/// ≠−1（本模型槽号恒有=门恒真；引擎 −1 检查保留为文档）；外环 i=count−1..0、
/// 内环 c=3..0——条目槽顶点 `4i+c` ← 块级槽顶点 `4·linear[i]+c`（12B 位置
/// +12B 法线；倒序遍历与正序数据面等价）。返回 `(positions, normals)`。
pub fn entry_slot_copy(block_slot: &SlotGeoset, linear: &[u32]) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
    let n = linear.len();
    let mut positions = vec![[0.0f32; 3]; n * 4];
    let mut normals = vec![[0.0f32; 3]; n * 4];
    for i in (0..n).rev() {
        let src = linear[i] as usize * 4;
        let dst = i * 4;
        positions[dst..dst + 4].copy_from_slice(&block_slot.positions[src..src + 4]);
        normals[dst..dst + 4].copy_from_slice(&block_slot.normals[src..src + 4]);
    }
    (positions, normals)
}

/// FUN_6f740ac0（块级槽位置/法线）：逐格（y 外环 x 内环）×四角（dx/dy 表）→
/// 位置+法线直拷。顶点序=`((y−y0)·w+(x−x0))·4+c`（c=TL,TR,BL,BR；w=x1−x0）。
pub fn block_positions(grid: &CornerGrid, (x0, x1, y0, y1): (u32, u32, u32, u32)) -> SlotGeoset {
    let w = (x1 - x0) as usize;
    let cells = w * (y1 - y0) as usize;
    let mut slot = SlotGeoset {
        positions: Vec::with_capacity(cells * 4),
        normals: Vec::with_capacity(cells * 4),
        uvs: Vec::new(),
        indices: Vec::with_capacity(cells * 6),
    };
    for y in y0..y1 {
        for x in x0..x1 {
            for c in 0..4 {
                let ci = grid
                    .corner(
                        x.wrapping_add_signed(CORNER_DX[c]),
                        y.wrapping_add_signed(CORNER_DY[c]),
                    )
                    .expect("块内角记录在域（block_bounds 已钳 cols−1/rows−1）");
                slot.positions.push(grid.position[ci]);
                slot.normals.push(grid.normal[ci]);
            }
            // FUN_6f72a230 整矩形索引：模式+4×格序（含特殊格——块级槽不筛）。
            let base = (slot.positions.len() - 4) as u16;
            for &k in &INDEX_PATTERN {
                slot.indices.push(base + k);
            }
        }
    }
    slot
}

/// FUN_6f718400 前段（块级 UV+块级索引）：逐格顶点 UV=
/// `(U0,V0),(U1,V0),(U1,V1),(U0,V1)`——**按公式转录**：与位置角序 TL,TR,BL,BR
/// 非一一对应（顶点 2=BL 位得 (U1,V1)、顶点 3=BR 位得 (U0,V1)；E-0300 M⑦）；
/// `U_k=(col+k)·(1/w)·0.9375+0.0390625`、`V_k=(row+k)·(1/h)·0.9375+0.0390625`
/// （`1/w`、`1/h` 先落 f32；乘加在 x87 扩展精度后单次舍入——本层 f64 模拟）。
/// 块级索引仅收**非特殊格**六索引（`FUN_6f72d060==0`）。返回 `(uv, index)`。
pub fn block_level_uv(
    (x0, x1, y0, y1): (u32, u32, u32, u32),
    is_special: &dyn Fn(u32, u32) -> bool,
) -> (Vec<[f32; 2]>, Vec<u16>) {
    let inv_w = 1.0f32 / (x1 - x0) as f32;
    let inv_h = 1.0f32 / (y1 - y0) as f32;
    let coord =
        |k: u32, inv: f32| -> f32 { (f64::from(k) * f64::from(inv) * 0.9375 + 0.039_062_5) as f32 };
    let mut uvs = Vec::new();
    let mut index = Vec::new();
    let mut base = 0u16;
    for (row, y) in (y0..y1).enumerate() {
        let v0 = coord(row as u32, inv_h);
        let v1 = coord(row as u32 + 1, inv_h);
        for (col, x) in (x0..x1).enumerate() {
            let u1 = coord(col as u32 + 1, inv_w);
            let u0 = coord(col as u32, inv_w);
            uvs.push([u0, v0]);
            uvs.push([u1, v0]);
            uvs.push([u1, v1]);
            uvs.push([u0, v1]);
            if !is_special(x, y) {
                index.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 1, base + 3]);
            }
            // 顶点基址逐格恒前进（伪码 local_18 += 4 在谓词之外）。
            base += 4;
        }
    }
    (uvs, index)
}

/// FUN_6f718400 尾段（cliff 节点 UV）：`(pos−块原点)/DAT_6fb6a674·0.9375+0.0390625`
/// （U 取 pos.x、V 取 pos.y；`1/512`）。`block_origin`=TerrainModel+0x38/+0x3c。
pub fn cliff_node_uv(pos: [f32; 3], block_origin: [f32; 2]) -> [f32; 2] {
    const INV_512: f32 = 1.0 / 512.0;
    [
        (pos[0] - block_origin[0]) * INV_512 * 0.9375 + 0.039_062_5,
        (pos[1] - block_origin[1]) * INV_512 * 0.9375 + 0.039_062_5,
    ]
}

// ── CellInfo 收集与排序 ──

/// CellInfo（0x18：`{+0 层序,+4 字节 tile 号,+8 纹理对象,+0xc x,+0x10 y,
/// +0x14 掩码|旗}`；RTTI "AUCellInfo"）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellInfo {
    /// 层序（FUN_6f71e7e0 出表序：0=底 tile）。
    pub layer: u32,
    /// tile 号字节（越界=0xff）。
    pub tile_no: u8,
    /// 纹理对象。
    pub texture: CellTexture,
    /// 格 x。
    pub x: u32,
    /// 格 y。
    pub y: u32,
    /// 掩码|变体旗（F）。
    pub flags: u32,
}

/// FUN_6f7431c0（qsort 比较体）：五 dword 无符号字典序
/// 层序→tile 号→纹理→x→y（全键唯一⇒排序结果与 qsort 不稳定性无关）。
pub fn compare_cell_info(a: &CellInfo, b: &CellInfo) -> std::cmp::Ordering {
    a.layer
        .cmp(&b.layer)
        .then_with(|| a.tile_no.cmp(&b.tile_no))
        .then_with(|| texture_key(a.texture).cmp(&texture_key(b.texture)))
        .then_with(|| a.x.cmp(&b.x))
        .then_with(|| a.y.cmp(&b.y))
}

/// FUN_6f729b80（4×4 窗 CellInfo 收集；y 外环 x 内环）：非特殊格逐层出
/// CellInfo；tile 在表→tile 号+行纹理（变体旗置→`FUN_6f715510`）；越界→
/// 纯色+0xff。窗内越界格（`x≥cols−1 ∨ y≥rows−1`）不入收集（工程绑定）。
pub fn collect_cell_infos(
    grid: &CornerGrid,
    tiles: &[GroundTileRow],
    is_special: &dyn Fn(u32, u32) -> bool,
    x0: u32,
    y0: u32,
) -> Vec<CellInfo> {
    let mut out = Vec::new();
    for y in y0..y0 + BLOCK_CELLS {
        for x in x0..x0 + BLOCK_CELLS {
            if x + 1 >= grid.cols || y + 1 >= grid.rows || is_special(x, y) {
                continue;
            }
            let corners = [
                corner_tile_number(grid.tile_byte[grid.corner(x, y).expect("域内")]),
                corner_tile_number(grid.tile_byte[grid.corner(x + 1, y).expect("域内")]),
                corner_tile_number(grid.tile_byte[grid.corner(x, y + 1).expect("域内")]),
                corner_tile_number(grid.tile_byte[grid.corner(x + 1, y + 1).expect("域内")]),
            ];
            let variant = grid.variant_byte[grid.corner(x, y).expect("域内")];
            for (layer, t) in cell_layers(corners, variant).into_iter().enumerate() {
                let (texture, tile_no, flags) = match tiles.get(usize::from(t.tile)) {
                    Some(row) => {
                        let f = if row.variant_flag {
                            apply_variant_flags(t.mask, t.variant)
                        } else {
                            u32::from(t.mask)
                        };
                        (CellTexture::Tile(u16::from(t.tile)), t.tile, f)
                    }
                    None => (CellTexture::PureColor, 0xff, u32::from(t.mask)),
                };
                out.push(CellInfo {
                    layer: layer as u32,
                    tile_no,
                    texture,
                    x,
                    y,
                    flags,
                });
            }
        }
    }
    out
}
