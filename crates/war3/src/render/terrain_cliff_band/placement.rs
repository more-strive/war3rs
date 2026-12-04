// ── E 节 4：放置 ──

use super::context::rec;
use super::*;

/// `FUN_6f733040`：格 (col,row) 的方位表下标——`FUN_6f72e020` 门＋`FUN_6f726e20` 方位串
/// （角 (x,y+1),(x+1,y+1),(x+1,y),(x,y)）＋方位表 4 字符线性匹配；不中=None（引擎返 0）。
pub fn orientation_index_at(ctx: &CliffBandCtx, col: i32, row: i32) -> Option<usize> {
    let w = ctx.width as usize;
    let cap = ctx.layer_cap as u8;
    if !cell_is_cliff(ctx.records, w, col, row, cap) {
        return None;
    }
    let (x, y) = (col as usize, row as usize);
    let code = [
        corner_char(ctx.records, w, x, y + 1, cap),
        corner_char(ctx.records, w, x + 1, y + 1, cap),
        corner_char(ctx.records, w, x + 1, y, cap),
        corner_char(ctx.records, w, x, y, cap),
    ];
    orientation_index(&code)
}

/// `FUN_6f7262b0(col,row)`：格四角 `(col,row),(col+1,row),(col,row+1),(col+1,row+1)` 的层号
/// min／max。格不在 `[0,W)×[0,H)`＝None（引擎越界读；本层无钳位）。
pub fn cell_layer_range(ctx: &CliffBandCtx, col: i32, row: i32) -> Option<(u32, u32)> {
    if col < 0 || row < 0 || col as u32 >= ctx.w() || row as u32 >= ctx.h() {
        return None;
    }
    let (c, r) = (col as usize, row as usize);
    let l = |dc: usize, dr: usize| record_layer(rec(ctx, r + dr, c + dc));
    let (a, b, c, d) = (l(0, 0), l(1, 0), l(0, 1), l(1, 1));
    Some((a.min(b).min(c).min(d), a.max(b).max(c).max(d)))
}

/// `FUN_6f726380`：矩形 `{r0,c0,r1,c1}` 闭区间逐格 [`cell_layer_range`]。列外环、行内环；
/// min 初值 cap、max 初值 0。**无行列钳位**：越界格＝引擎越界读，返 [`RectOutOfRange`]。
pub fn rect_layer_range(
    ctx: &CliffBandCtx,
    rect: [i32; 4],
    cap: u32,
) -> Result<(u32, u32), RectOutOfRange> {
    let (r_lo, r_hi) = (rect[0].min(rect[2]), rect[0].max(rect[2]));
    let (c_lo, c_hi) = (rect[1].min(rect[3]), rect[1].max(rect[3]));
    let (mut lo, mut hi) = (cap, 0u32);
    for c in c_lo..=c_hi {
        for r in r_lo..=r_hi {
            let cell = cell_layer_range(ctx, c, r).ok_or(RectOutOfRange { col: c, row: r })?;
            lo = lo.min(cell.0);
            hi = hi.max(cell.1);
        }
    }
    Ok((lo, hi))
}

/// 放置体首段：逐节点把 `+0x34` 原始位置拷到 `+0x44`（`+0x30` 个×12 字节）。
fn reset_working(nodes: &mut [CliffGeoset]) {
    for node in nodes {
        let n = node.working.len().min(node.positions.len());
        node.working[..n].copy_from_slice(&node.positions[..n]);
    }
}

/// E 节 5：`FUN_6f73e130`。`Mv`＝恒等→恒等（`FUN_6f729040`，冗余）→平移写入→绕轴旋转
/// （`(0,0,1)`，normalize=1）；顶点逐个 `v·Mv` 就地回写。`normal_flag≠0` 时 `Mn`＝内联恒等
/// →绕轴旋转（无平移），法线 `n·Mn` 就地变换——**无原始副本、累次旋转**；旗=0 不动。
pub fn transform_entry(nodes: &mut [CliffGeoset], pos: Vec3, angle: f32, normal_flag: bool) {
    let mut mv = mat_identity();
    mat_translate(&mut mv, pos);
    mat_rotate_into(&mut mv, angle, PLACE_AXIS, true);
    let mut mn = mat_identity();
    if normal_flag {
        mat_rotate_into(&mut mn, angle, PLACE_AXIS, true);
    }
    for node in nodes {
        for v in &mut node.working {
            *v = mat_transform(&mv, *v);
        }
        if normal_flag {
            for n in &mut node.normals {
                *n = mat_transform(&mn, *n);
            }
        }
    }
}

/// 放置段的域检查：格四角须在角点域内（引擎越界读处——本层按「不放置」结构化承载）。
fn cell_in_domain(ctx: &CliffBandCtx, row: i32, col: i32) -> Option<(usize, usize)> {
    if row < 0
        || col < 0
        || row as u32 >= ctx.h()
        || col as u32 >= ctx.w()
        || (row as usize + 1) >= ctx.height as usize
        || (col as usize + 1) >= ctx.width as usize
    {
        return None;
    }
    Some((row as usize, col as usize))
}

/// E 节 4：`FUN_6f742080`（H/L 码路）。`FUN_6f733040(col,row,&idx)==0`→不放置即返（None）；
/// 四角层取 min；`pos.x=f32(F8)×128.0+(Xf−98304.0)`、`pos.y=f32(Fc)×128.0+(Yf−98304.0)`、
/// `pos.z=f32(min)×128.0+DAT_6fbede6c`；随后 [`transform_entry`]。吸附由调用方以旗=1 追加。
pub fn place_hl(
    ctx: &CliffBandCtx,
    entry: &mut CliffEntry,
    normal_flag: bool,
) -> Option<Placement> {
    let (row, col) = (entry.rect[0], entry.rect[1]);
    let idx = orientation_index_at(ctx, col, row)?;
    let (row, col) = cell_in_domain(ctx, row, col)?;
    let o = &ORIENTATION_TABLE[idx];
    let corner = |dc: usize, dr: usize| record_layer(rec(ctx, row + dr, col + dc));
    let min_layer = corner(0, 1)
        .min(corner(1, 1))
        .min(corner(1, 0))
        .min(corner(0, 0));
    reset_working(&mut entry.nodes);
    let origin = rec(ctx, row, col);
    let pos = [
        o.place_x as f32 * CELL_UNITS + origin.decode_x(),
        o.place_y as f32 * CELL_UNITS + origin.decode_y(),
        min_layer as f32 * CELL_UNITS + LAYER_ADDENDUM,
    ];
    transform_entry(&mut entry.nodes, pos, PLACE_ANGLE, normal_flag);
    let placed = Placement {
        pos,
        angle: PLACE_ANGLE,
        orient: Some(idx),
        min_layer,
    };
    entry.placement = Some(placed);
    Some(placed)
}

/// E 节 4：`FUN_6f73f610`（字母码路）。矩形＝条目 `{+0,+4,+8,+0xc}`→[`rect_layer_range`]
/// （越界＝结构化拒）；`pos.x=Xf−98304.0`、`pos.y=Yf−98304.0`（**无方位偏移**）、
/// `pos.z=f32(min)×128.0+DAT_6fbede6c`；随后 [`transform_entry`]。
pub fn place_letter(
    ctx: &CliffBandCtx,
    entry: &mut CliffEntry,
    normal_flag: bool,
) -> Result<Placement, RectOutOfRange> {
    let (min_layer, _max) = rect_layer_range(ctx, entry.rect, ctx.layer_cap)?;
    let (row, col) = cell_in_domain(ctx, entry.rect[0], entry.rect[1]).ok_or(RectOutOfRange {
        col: entry.rect[1],
        row: entry.rect[0],
    })?;
    reset_working(&mut entry.nodes);
    let origin = rec(ctx, row, col);
    let pos = [
        origin.decode_x(),
        origin.decode_y(),
        min_layer as f32 * CELL_UNITS + LAYER_ADDENDUM,
    ];
    transform_entry(&mut entry.nodes, pos, PLACE_ANGLE, normal_flag);
    let placed = Placement {
        pos,
        angle: PLACE_ANGLE,
        orient: None,
        min_layer,
    };
    entry.placement = Some(placed);
    Ok(placed)
}

/// `FUN_6f73f750` 的分派：按条目 `+0x10` bit0 选放置体（H/L 码路／字母码路）。
pub fn place_by_kind(
    ctx: &CliffBandCtx,
    entry: &mut CliffEntry,
    normal_flag: bool,
) -> Result<Option<Placement>, RectOutOfRange> {
    if entry.kind.bit0() {
        Ok(place_hl(ctx, entry, normal_flag))
    } else {
        place_letter(ctx, entry, normal_flag).map(Some)
    }
}

// ── E 节 6：吸附 ──

/// `FUN_6f714520` 近角门（旗≠0 时求值）：`a=(|dx−128|>|dx|)?|dx|:|dx−128|`、`c` 同构
/// （`comiss a1,a0; ja 留 a0`——无序取 a1）；随后 `comiss 4.0,a; jbe→不吸`（`4.0≤a` 或无序
/// 都跳）⇒ snap 当且仅当 `4.0>a ∧ 4.0>c` 的有序比较。**NaN 不吸**。
pub fn near_corner_gate(dx: f32, dy: f32) -> bool {
    let pick = |d: f32| {
        let a1 = (d - CELL_UNITS).abs();
        if a1 > d.abs() {
            d.abs()
        } else {
            a1
        }
    };
    NEAR_GATE > pick(dx) && NEAR_GATE > pick(dy)
}

/// `FUN_6f714520` 回写门：`eps>|新z−旧z|` 不回写（差恰等于 ε 即回写；NaN：comiss 无序→回写）。
pub fn writeback_gate(old_z: f32, new_z: f32) -> bool {
    !(WRITEBACK_EPS > (new_z - old_z).abs())
}

/// `FUN_6f7279d0(rec, 4)`：基面＋附加层（附加层=空集形态恒 0，w43① 口径）。
pub fn corner_height_snap(rec: &CornerRecordLoad) -> f32 {
    rec.decode_z()
}

/// E 节 6：`FUN_6f72c2f0`（线性段＋法线段＝I-S 导出式）。`io={dx,dy,z}` 就地改 z；
/// 门 `−0.001≤u=dx×1/128≤1.001` 且同 v（`comiss+ja`：**NaN 不触发退出**），不过门＝不写。
/// 线性：`io.z=(((((H0−hmin)·w1·w0+hmin)+(H1−hmin)·w1·u)+((H2−hmin)·v)·w0)+((H3−hmin)·v)·u)+io.z`，
/// `hmin=min(H)`、`w1=1−v`、`w0=1−u`；H0=(col,row)、H1=(col+1,row)、H2=(col,row+1)、
/// H3=(col+1,row+1)。`snap≠0` 时法线
/// `X=(N9·v·u)+((N6·v·w0)+((N3·w1·u)+((N0·w1·w0)+0.0)))`，Y／Z 同构（下标 +1／+2），
/// `inv=1.0/F(sqrt_d(D((Y·Y+X·X)+Z·Z)))`，写回 `(X·inv,Y·inv,Z·inv)`。
/// 返回 `(过门, snap 时的法线)`。
pub fn bilinear(
    io: &mut Vec3,
    h: &[f32; 4],
    snap: bool,
    n: &[[f32; 3]; 4],
) -> (bool, Option<Vec3>) {
    let u = io[0] * INV_CELL;
    let v = io[1] * INV_CELL;
    if GATE_LO > u || u > GATE_HI || GATE_LO > v || v > GATE_HI {
        return (false, None);
    }
    let mut hmin = h[0];
    if hmin > h[1] {
        hmin = h[1];
    }
    if hmin > h[2] {
        hmin = h[2];
    }
    if hmin > h[3] {
        hmin = h[3];
    }
    let w1 = 1.0f32 - v;
    let w0 = 1.0f32 - u;
    io[2] = ((((((h[0] - hmin) * w1) * w0 + hmin) + ((h[1] - hmin) * w1) * u)
        + ((h[2] - hmin) * v) * w0)
        + ((h[3] - hmin) * v) * u)
        + io[2];
    if !snap {
        return (true, None);
    }
    let mut out = [0.0f32; 3];
    for (k, o) in out.iter_mut().enumerate() {
        let first = (n[0][k] * w1) * w0 + 0.0;
        let second = (n[1][k] * w1) * u;
        let third = (n[2][k] * v) * w0;
        let last = (n[3][k] * v) * u;
        *o = last + (third + (second + first));
    }
    let [x, y, z] = out;
    let len2 = (y * y + x * x) + (z * z);
    let inv = 1.0f32 / ((len2 as f64).sqrt() as f32);
    (true, Some([x * inv, y * inv, z * inv]))
}

/// `FUN_6f714650` 的角钳位：无符号 `v>上限` 时 `v=(v>=0)?上限:0`。
pub(super) fn clamp_axis(v: i32, limit: u32) -> i32 {
    if (v as u32) > limit {
        if v >= 0 {
            limit as i32
        } else {
            0
        }
    } else {
        v
    }
}
