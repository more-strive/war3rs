//! 边框九宫域（E-0223④＋2026-12-01 勘误增补：BorderPiece 八片+EdgeFile 沿 u 轴 8 等分条带
//! ／T·B 90° 旋转 UV／分文件象限+BackdropFace 属性面+backdrop_border_pieces 发射）。
use super::*;

/// `CBackdropFrame` 构造期 `+0x1b8`（`BackdropCornerSize`）缺省值
/// （`0x6f0a4726`：`mov dword ptr [esi + 0x1b8], 0x3ccccccd` = `0.025f`；
/// E-0223 2026-12-01 勘误增补）。
pub const DEFAULT_BACKDROP_CORNER_SIZE: f32 = 0.025;

/// 边框片元键（E-0223 2026-12-01 勘误增补：`FUN_6f0a4cd0` 位门 `+0x1B0`
/// `{0x10,0x20,0x40,0x80}`=四角 `UL/UR/BL/BR`、`{1,2,4,8}`=四边 `L/R/T/B`；
/// 与 `CornerFlags` 串→位表 `@0x6f959db0` 逐项对合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderPiece {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Left,
    Right,
    Top,
    Bottom,
}

/// 发射序＝`FUN_6f0a4cd0` 位门 if 序（背景→UL→UR→BL→BR→L→R→T→B，
/// 对应位 `0x10/0x20/0x40/0x80/0x01/0x02/0x04/0x08`；E-0223 2026-12-01 勘误增补）。
pub const BORDER_PIECE_ORDER: [BorderPiece; 8] = [
    BorderPiece::TopLeft,
    BorderPiece::TopRight,
    BorderPiece::BottomLeft,
    BorderPiece::BottomRight,
    BorderPiece::Left,
    BorderPiece::Right,
    BorderPiece::Top,
    BorderPiece::Bottom,
];

impl BorderPiece {
    /// FDF `BackdropCornerFlags` 名字面（`@0x6f959db0` 八名表）。
    pub fn flag_name(self) -> &'static str {
        match self {
            BorderPiece::TopLeft => "UL",
            BorderPiece::TopRight => "UR",
            BorderPiece::BottomLeft => "BL",
            BorderPiece::BottomRight => "BR",
            BorderPiece::Left => "L",
            BorderPiece::Right => "R",
            BorderPiece::Top => "T",
            BorderPiece::Bottom => "B",
        }
    }
}

/// EdgeFile 模式沿 **u 轴** 8 等分条带表（E-0223 2026-12-01 勘误增补；
/// `FUN_6f0a4cd0` 汇编常量与 `GlueScreen-Button1-BackdropBorder.blp` `256×32`
/// 八条带双印）：
/// `L=[0,0.125]`、`R=[0.125,0.25]`、`T=[0.25,0.375]`、`B=[0.375,0.5]`、
/// `UL=[0.5,0.625]`、`UR=[0.625,0.75]`、`BL=[0.75,0.875]`、`BR=[0.875,1.0]`。
/// 返回 `[u_lo, u_hi]` 条带区间。
pub fn edge_file_band(piece: BorderPiece) -> [f32; 2] {
    match piece {
        BorderPiece::Left => [0.0, 0.125],
        BorderPiece::Right => [0.125, 0.25],
        BorderPiece::Top => [0.25, 0.375],
        BorderPiece::Bottom => [0.375, 0.5],
        BorderPiece::TopLeft => [0.5, 0.625],
        BorderPiece::TopRight => [0.625, 0.75],
        BorderPiece::BottomLeft => [0.75, 0.875],
        BorderPiece::BottomRight => [0.875, 1.0],
    }
}

/// 分文件模式边片半条/全条带（E-0223 2026-12-01 勘误增补，`FUN_6f0a4cd0`
/// `ec==0` 支：`L/T` 取前/上半 `[0, 0.5]`、`R/B` 取后/下半 `[0.5, 1.0]`；
/// `HalfSides` 旗标=+0x1C0）。角片象限 UV 在 [`backdrop_border_pieces`] 内联。
pub fn split_file_band(piece: BorderPiece, half_sides: bool) -> [f32; 2] {
    match piece {
        BorderPiece::Left | BorderPiece::Top => [0.0, if half_sides { 0.5 } else { 1.0 }],
        BorderPiece::Right | BorderPiece::Bottom => [if half_sides { 0.5 } else { 0.0 }, 1.0],
        _ => [0.0, 1.0],
    }
}

/// 一个边框片元（几何+UV；顶行在上像素空间）。
///
/// `uv_corners` 为屏空间 `[TL, TR, BR, BL]` 四角独立 `(u, v)`：仅在需要旋转
/// UV 时为 `Some`（`EdgeFile` 模式 `Top`/`Bottom` 边 90° 旋转，使 `v` 沿横向
/// 平铺而不跨 u 轴条带串格；`FUN_6f0a4cd0` `0x6f0a5d10`/`0x6f0a5f73`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BorderPieceQuad {
    pub piece: BorderPiece,
    pub dst: [f32; 4],
    pub uv: [f32; 4],
    pub uv_corners: Option<[[f32; 2]; 4]>,
}

/// 边框九宫片元表（E-0223 2026-12-01 勘误增补：`FUN_6f0a4cd0` 汇编逐片转录）。
///
/// - `frame_dst`＝帧全矩形（顶行在上像素空间 `[x0,y0,x1,y1]`）；
/// - `size_px`＝边角尺寸（`BackdropCornerSize × scale`，`+0x1b8`，默认 `0.025 × scale`）；
/// - `edge_file`＝true EdgeFile 单贴图沿 u 轴 8 等分模式 / false 分文件模式。
/// - 几何：四角=size 方块贴帧四角；`L`/`R` 竖边纵轴两端内缩 `0.95×size`
///   （`@0x6f95ad94`）；`T`/`B` 横边横轴两端内缩 `1.0×size`。
/// - UV（顶行在上屏空间）：
///   - `EdgeFile` 模式：四角 `u=[lo,hi], v=[0,1]`；`L`/`R` `u=[lo,hi], v=[0,m_y]`；
///     `T`/`B` 90° 旋转 `uv_corners = [[lo, m_x], [lo, 0], [hi, 0], [hi, m_x]]`
///     （`u` 跨厚度 top→bottom、`v` 沿横向 left→right `m_x→0` 平铺）。
///   - 分文件模式：四角象限（`UL=(0,0,.5,.5)`/`UR=(.5,0,1,.5)`/`BL=(0,.5,.5,1)`/
///     `BR=(.5,.5,1,1)`）；`L`/`R` `u=band, v=[0,m_y]`；`T`/`B` `u=[0,m_x], v=band`。
pub fn backdrop_border_pieces(
    frame_dst: [f32; 4],
    size_px: f32,
    edge_file: bool,
    half_sides: bool,
) -> Vec<BorderPieceQuad> {
    backdrop_border_pieces_xy(frame_dst, size_px, size_px, edge_file, half_sides)
}

/// 分轴定标边框九宫片元表（`size_x_px = corner_ui * scale.x`，`size_y_px = corner_ui * scale.y`）：
/// 原版 `CBackdropFrame`（`FUN_6f0a4cd0`）在 UI `[0,0.8]×[0,0.6]` 域内完成九宫几何与 repeat
/// 计算后经 `ortho(0,0.8,0,0.6)` 投影到 `W×H` 视口，故横向角宽/内缩/平铺按 `size_x_px`、
/// 纵向角高/内缩/平铺按 `size_y_px`；`size_x_px == size_y_px` 时与 [`backdrop_border_pieces`] 逐位等价。
pub fn backdrop_border_pieces_xy(
    frame_dst: [f32; 4],
    size_x_px: f32,
    size_y_px: f32,
    edge_file: bool,
    half_sides: bool,
) -> Vec<BorderPieceQuad> {
    let [x0, y0, x1, y1] = frame_dst;
    let sx = size_x_px;
    let sy = size_y_px;
    let inset_v = 0.95 * sy;
    let long_x = (x0 + sx, x1 - sx); // T/B 横边长轴（1.0*sx 内缩）
    let long_y = (y0 + inset_v, y1 - inset_v); // L/R 竖边长轴（0.95*sy 内缩）
    let m_x = ((x1 - x0) / sx - 2.0).max(0.0); // T/B repeat 倍数（[ebp-0x108]）
    let m_y = ((y1 - y0) / sy - 2.0).max(0.0); // L/R repeat 倍数（[ebp-0x10c]）
    BORDER_PIECE_ORDER
        .iter()
        .copied()
        .map(|piece| {
            let (dst, uv, uv_corners) = match piece {
                BorderPiece::TopLeft => {
                    let d = [x0, y0, x0 + sx, y0 + sy];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [lo, 0.0, hi, 1.0]
                    } else {
                        [0.0, 0.0, 0.5, 0.5]
                    };
                    (d, uv, None)
                }
                BorderPiece::TopRight => {
                    let d = [x1 - sx, y0, x1, y0 + sy];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [lo, 0.0, hi, 1.0]
                    } else {
                        [0.5, 0.0, 1.0, 0.5]
                    };
                    (d, uv, None)
                }
                BorderPiece::BottomLeft => {
                    let d = [x0, y1 - sy, x0 + sx, y1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [lo, 0.0, hi, 1.0]
                    } else {
                        [0.0, 0.5, 0.5, 1.0]
                    };
                    (d, uv, None)
                }
                BorderPiece::BottomRight => {
                    let d = [x1 - sx, y1 - sy, x1, y1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [lo, 0.0, hi, 1.0]
                    } else {
                        [0.5, 0.5, 1.0, 1.0]
                    };
                    (d, uv, None)
                }
                BorderPiece::Left => {
                    let d = [x0, long_y.0, x0 + sx, long_y.1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [lo, 0.0, hi, m_y]
                    } else {
                        let [lo, hi] = split_file_band(piece, half_sides);
                        [lo, 0.0, hi, m_y]
                    };
                    (d, uv, None)
                }
                BorderPiece::Right => {
                    let d = [x1 - sx, long_y.0, x1, long_y.1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [lo, 0.0, hi, m_y]
                    } else {
                        let [lo, hi] = split_file_band(piece, half_sides);
                        [lo, 0.0, hi, m_y]
                    };
                    (d, uv, None)
                }
                BorderPiece::Top => {
                    let d = [long_x.0, y0, long_x.1, y0 + sy];
                    if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        let corners = [[lo, m_x], [lo, 0.0], [hi, 0.0], [hi, m_x]];
                        (d, [lo, 0.0, hi, m_x], Some(corners))
                    } else {
                        let [lo, hi] = split_file_band(piece, half_sides);
                        (d, [0.0, lo, m_x, hi], None)
                    }
                }
                BorderPiece::Bottom => {
                    let d = [long_x.0, y1 - sy, long_x.1, y1];
                    if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        let corners = [[lo, m_x], [lo, 0.0], [hi, 0.0], [hi, m_x]];
                        (d, [lo, 0.0, hi, m_x], Some(corners))
                    } else {
                        let [lo, hi] = split_file_band(piece, half_sides);
                        (d, [0.0, lo, m_x, hi], None)
                    }
                }
            };
            BorderPieceQuad {
                piece,
                dst,
                uv,
                uv_corners,
            }
        })
        .collect()
}

// ─── 有意偏离豁免：按钮边框暗槽去除（2026-12-19 用户令「完全去掉按钮暗槽」；e0223 消费注记七） ───
// 原版边框贴图（`GlueScreen-Button1-*BackdropBorder*.blp`）四边带（u<0.5 半区）厚度向
// 原画自带近黑槽行——T 带亮唇缘（u2-3 灰）与亮蓝线（u10）之间的暗/淡蓝行程（u4-9，
// lum 4.5-30）＝按钮缘「细细的黑边」。2026-12-18 原版大厅对拍定谳：原版同样渲染
// （忠实非缺陷）；用户令完全去除＝**有意偏离原版渲染的登记豁免项**（沿本档消费注记六
// 先例：偏离入档、不冒充还原）。
// 机制＝装载期**仅 u<0.5 半区行扫**的短暗行程渐变回填：亮度 < [`DARK_SEAM_LUM`] 的连
// 续行程（长度 ≤ [`MAX_SEAM_RUN`]、texel alpha>0）且**双端邻接亮 texel**
// （> [`SEAM_BOUNDARY_LUM`]）时，以两端边界 texel RGB 线性渐变回填——槽行消融为唇缘→
// 亮线的平滑过渡。约束的取舍（2026-12-19 模拟三迭代实测）：单端亮回填会把角片半区
// （u≥0.5）灰框内部阴影与暗体洗成灰团（`seam_sim_v2/v3.png`）＝否决；列扫同效否决；
// 终形＝行扫×半区×双端亮，角片与长暗行程（按钮深蓝体内文 20+ texel）原样保留。
// 滤镜只在装载层（[`load_cache_misses`]），`assetflow` 解码面保持证据保真。作用于含
// "BackdropBorder" 的 EdgeFile 族（Bordered/非 Bordered 两变体；TinyBorder/SmallBorder/
// bnet 系不在域）。

/// 暗槽判亮度下限（低于此值视为槽行候选；按钮深蓝体 lum 2.5-9、槽行 4.5-30、
/// 唇缘/亮线 97-126——取 35 分离槽行与亮边界）。
pub const DARK_SEAM_LUM: i32 = 35;
/// 行程端「亮边界」判亮度下限。
pub const SEAM_BOUNDARY_LUM: i32 = 60;
/// 可回填行程长度上限（按钮深蓝体行程 20+ texel 不入域）。
pub const MAX_SEAM_RUN: usize = 8;

/// 边框贴图暗槽去除（就地改写 RGB；alpha 恒不动）。仅 u<0.5 半区行扫，判定用快照
/// 亮度（单趟结果与遍历序无关）。
pub fn strip_dark_seams_rgba(rgba: &mut [u8], w: usize, h: usize) {
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return;
    }
    let half = w / 2;
    if half == 0 {
        return;
    }
    let n = w * h;
    let lums: Vec<i32> = (0..n)
        .map(|i| {
            let b = &rgba[i * 4..i * 4 + 3];
            (b[0] as i32 * 299 + b[1] as i32 * 587 + b[2] as i32 * 114) / 1000
        })
        .collect();
    let alphas: Vec<u8> = (0..n).map(|i| rgba[i * 4 + 3]).collect();
    let out = rgba.to_vec();
    let bright = |i: usize| lums[i] > SEAM_BOUNDARY_LUM;
    for y in 0..h {
        let row = y * w;
        let mut i = 0;
        while i < half {
            let idx = row + i;
            if lums[idx] >= DARK_SEAM_LUM || alphas[idx] == 0 {
                i += 1;
                continue;
            }
            let mut j = i;
            while j + 1 < half && lums[row + j + 1] < DARK_SEAM_LUM && alphas[row + j + 1] != 0 {
                j += 1;
            }
            let run_len = j - i + 1;
            let lo = i.checked_sub(1).map(|k| row + k);
            let hi = (j + 1 < half).then(|| row + j + 1);
            if run_len <= MAX_SEAM_RUN && lo.map_or(false, bright) && hi.map_or(false, bright) {
                let (a, b) = (lo.unwrap(), hi.unwrap());
                let span = (j - i + 2) as f32;
                for (k, ci) in (idx..=row + j).enumerate() {
                    let t = (k + 1) as f32 / span;
                    let ca = &out[a * 4..a * 4 + 3];
                    let cb = &out[b * 4..b * 4 + 3];
                    let o = &mut rgba[ci * 4..ci * 4 + 3];
                    for ch in 0..3 {
                        o[ch] = (ca[ch] as f32 * (1.0 - t) + cb[ch] as f32 * t).round() as u8;
                    }
                }
            }
            i = j + 1;
        }
    }
}

/// FDF Backdrop 属性面（E-0069 0x120..0x12f 块域语句→E-0085 值文法；
/// 属性字面全保留在 `Node::properties`，本面只读）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BackdropFace {
    /// `BackdropTileBackground`（0x122，[EXPECT] 旗标；+0x1B4 平铺镜像的
    /// FDF 面）。
    pub tile: bool,
    /// `BackdropCornerSize`（0x126，EXPECT+RD_FLOAT+MASK_SET1 单值；
    /// `SetupFromFDF` 写 `+0x1b8`，默认 `0.025`，驱动边框九宫厚度与边片 repeat；
    /// E-0223 2026-12-01 勘误增补）。
    pub corner_size: Option<f64>,
    /// `BackdropBackgroundSize`（0x127，EXPECT+RD_FLOAT+MASK_SET1 单值；
    /// `SetupFromFDF` 写 `+0x1bc`，仅驱动背景平铺 UV，为 0 时回落 `corner_size`）。
    pub background_size: Option<f64>,
    /// `BackdropBackgroundInsets`（0x123，SET4 四值；`0x6f083540→0x6f0935ce`
    /// 定谳 FDF 字面序=`[Right, Top, Bottom, Left]`，E-0223 2026-12-01 勘误增补）。
    pub background_insets: Option<[f64; 4]>,
    /// `BackdropEdgeFile`（0x12e，STR；+0x17C≠0=EdgeFile 模式选择子）。
    pub edge_file: Option<String>,
    /// `BackdropCornerFile`（0x124，STR；分文件模式角贴图）。
    pub corner_file: Option<String>,
    /// `BackdropLeftFile/TopFile/RightFile/BottomFile`（0x128..0x12b，STR）。
    pub left_file: Option<String>,
    pub top_file: Option<String>,
    pub right_file: Option<String>,
    pub bottom_file: Option<String>,
    /// `BackdropHalfSides`（0x12c，[EXPECT] 旗标；分文件边半条门 +0x1C0）。
    pub half_sides: bool,
    /// `BackdropMirrored`（0x12f，[EXPECT] 旗标；非平铺背景 UV 水平翻转门 +0x1C4）。
    pub mirrored: bool,
    /// `BackdropCornerFlags`（0x125，RD_STRING+NAMEVAL 八名）→ 启用片元名集；
    /// 缺省=None＝全八片启用（`@0x6f959db0` 名→位表已证）。
    pub corner_flags: Option<Vec<String>>,
}

fn prop_str(node: &Node, name: &str) -> Option<String> {
    node.properties
        .iter()
        .find(|p| p.name == name)
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => Some(s.clone()),
            _ => None,
        })
}

fn prop_num(node: &Node, name: &str) -> Option<f64> {
    node.properties
        .iter()
        .find(|p| p.name == name)
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Num(s) => s.parse::<f64>().ok(),
            _ => None,
        })
}

fn prop_nums4(node: &Node, name: &str) -> Option<[f64; 4]> {
    let p = node.properties.iter().find(|p| p.name == name)?;
    let mut out = [0.0f64; 4];
    for (i, v) in p.values.iter().take(4).enumerate() {
        out[i] = match v {
            crate::fdf::Value::Num(s) => s.parse::<f64>().ok()?,
            _ => return None,
        };
    }
    if p.values.len() < 4 {
        return None;
    }
    Some(out)
}

fn prop_flag(node: &Node, name: &str) -> bool {
    node.properties.iter().any(|p| p.name == name)
}

impl BackdropFace {
    /// 定义树节点 → Backdrop 属性面（属性字面直读；缺省=`Default`）。
    pub fn of(node: &Node) -> Self {
        Self {
            tile: prop_flag(node, "BackdropTileBackground"),
            corner_size: prop_num(node, "BackdropCornerSize"),
            background_size: prop_num(node, "BackdropBackgroundSize"),
            background_insets: prop_nums4(node, "BackdropBackgroundInsets"),
            edge_file: prop_str(node, "BackdropEdgeFile"),
            corner_file: prop_str(node, "BackdropCornerFile"),
            left_file: prop_str(node, "BackdropLeftFile"),
            top_file: prop_str(node, "BackdropTopFile"),
            right_file: prop_str(node, "BackdropRightFile"),
            bottom_file: prop_str(node, "BackdropBottomFile"),
            half_sides: prop_flag(node, "BackdropHalfSides"),
            mirrored: prop_flag(node, "BackdropMirrored"),
            corner_flags: prop_str(node, "BackdropCornerFlags").map(|s| {
                s.split('|')
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .map(str::to_owned)
                    .collect()
            }),
        }
    }

    /// 边框模式：EdgeFile 单贴图（E-0223④ ec=1）/分文件（ec=0）/无发射。
    pub fn border_mode(&self) -> Option<bool> {
        if self.edge_file.is_some() {
            Some(true)
        } else if self.corner_file.is_some()
            || self.left_file.is_some()
            || self.top_file.is_some()
            || self.right_file.is_some()
            || self.bottom_file.is_some()
        {
            Some(false)
        } else {
            None
        }
    }

    /// 分文件模式片元→贴图路径（角=CornerFile、B/T/R/L=Bottom/Top/Right/
    /// LeftFile；缺文件=该片不发射——句柄组生产端未逐体＝E-0223 未决④，
    /// 缺省跳过承载）。
    pub fn split_file_path(&self, piece: BorderPiece) -> Option<&str> {
        match piece {
            BorderPiece::BottomRight
            | BorderPiece::TopRight
            | BorderPiece::BottomLeft
            | BorderPiece::TopLeft => self.corner_file.as_deref(),
            BorderPiece::Bottom => self.bottom_file.as_deref(),
            BorderPiece::Top => self.top_file.as_deref(),
            BorderPiece::Right => self.right_file.as_deref(),
            BorderPiece::Left => self.left_file.as_deref(),
        }
    }

    /// 片元是否启用（`BackdropCornerFlags` 名集；缺省全启用）。
    pub fn piece_enabled(&self, piece: BorderPiece) -> bool {
        match &self.corner_flags {
            None => true,
            Some(names) => names.iter().any(|n| n == piece.flag_name()),
        }
    }

    /// Insets 四值 → 像素 `[左, 上, 右, 下]`（×ui_scale；FDF 序=`[右, 上, 下, 左]`，
    /// `0x6f083540→0x6f0935ce` 定谳；缺席=零内缩）。
    pub fn insets_px(&self, scale: f32) -> [f32; 4] {
        self.insets_px_xy(UiScale::uniform(scale))
    }

    /// 分轴 Insets 四值 → 像素 `[左, 上, 右, 下]`（左右乘 `scale.x`、上下乘 `scale.y`）。
    pub fn insets_px_xy(&self, scale: UiScale) -> [f32; 4] {
        self.background_insets
            .map(|v| {
                [
                    v[3] as f32 * scale.x, // Left  (+0x130 -> +0x1d0)
                    v[1] as f32 * scale.y, // Top   (+0x128 -> +0x1c8)
                    v[0] as f32 * scale.x, // Right (+0x124 -> +0x1d4)
                    v[2] as f32 * scale.y, // Bottom(+0x12c -> +0x1cc)
                ]
            })
            .unwrap_or([0.0; 4])
    }
}
