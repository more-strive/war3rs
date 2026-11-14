//! 边框九宫域（E-0223④：BorderPiece 八片+EdgeFile 条带/分文件象限+BackdropFace 属性面+backdrop_border_pieces 发射）。
use super::*;

/// 边框片元键（E-0223④ `FUN_6f0a4cd0` 位门：字节 +0x1B0 位 {0x10,0x20,
/// 0x40,0x80}=四角/{1,2,4,8}=四边；名称面=FDF `BackdropCornerFlags`
/// NAMEVAL 八名，名→位表未 dump（E-0100 枚举七表不含），本模型按名直接
/// 选片，位号不承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderPiece {
    BottomRight,
    TopRight,
    BottomLeft,
    TopLeft,
    Bottom,
    Top,
    Right,
    Left,
}

/// 发射序＝`FUN_6f0a4cd0` 位门 if 序（背景→BR→TR→BL→TL→B→T→R→L）。
pub const BORDER_PIECE_ORDER: [BorderPiece; 8] = [
    BorderPiece::BottomRight,
    BorderPiece::TopRight,
    BorderPiece::BottomLeft,
    BorderPiece::TopLeft,
    BorderPiece::Bottom,
    BorderPiece::Top,
    BorderPiece::Right,
    BorderPiece::Left,
];

impl BorderPiece {
    /// FDF `BackdropCornerFlags` 名字面（E-0069 0x125 NAMEVAL 八名）。
    pub fn flag_name(self) -> &'static str {
        match self {
            BorderPiece::BottomRight => "BR",
            BorderPiece::TopRight => "UR",
            BorderPiece::BottomLeft => "BL",
            BorderPiece::TopLeft => "UL",
            BorderPiece::Bottom => "B",
            BorderPiece::Top => "T",
            BorderPiece::Right => "R",
            BorderPiece::Left => "L",
        }
    }
}

/// EdgeFile 模式 8 等分条带表（E-0223④ 全档常量直证：角条半区
/// [0.5,0.625]/[0.625,0.75]/[0.75,0.875]/[0.875,1.0]＝BR/TR/BL/TL、
/// 边条半区 [0,0.125]/[0.125,0.25]/[0.25,0.375]/[0.375,0.5]＝B/T/R/L，
/// `FUN_6f0a4cd0` 逐位门常量对合）。返回 `[lo,hi]` 带区间。
pub fn edge_file_band(piece: BorderPiece) -> [f32; 2] {
    match piece {
        BorderPiece::BottomRight => [0.5, 0.625],
        BorderPiece::TopRight => [0.625, 0.75],
        BorderPiece::BottomLeft => [0.75, 0.875],
        BorderPiece::TopLeft => [0.875, 1.0],
        BorderPiece::Bottom => [0.0, 0.125],
        BorderPiece::Top => [0.125, 0.25],
        BorderPiece::Right => [0.25, 0.375],
        BorderPiece::Left => [0.375, 0.5],
    }
}

/// 分文件模式边片半条/全条带（E-0223④：B/R 取下半 [0,0.5]、T/L 取上半
/// [0.5,1]，`FUN_6f0a4cd0` ec==0 支常量对合；HalfSides 旗标=+0x1C0）。
/// 角片象限 UV 在 [`backdrop_border_pieces`] 内联（ec==0 支常量）。
pub fn split_file_band(piece: BorderPiece, half_sides: bool) -> [f32; 2] {
    match piece {
        BorderPiece::Bottom | BorderPiece::Right => [0.0, if half_sides { 0.5 } else { 1.0 }],
        BorderPiece::Top | BorderPiece::Left => [if half_sides { 0.5 } else { 0.0 }, 1.0],
        _ => [0.0, 1.0],
    }
}

/// 一个边框片元（几何+UV；顶行在上像素空间）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BorderPieceQuad {
    pub piece: BorderPiece,
    pub dst: [f32; 4],
    pub uv: [f32; 4],
}

/// 边框九宫片元表（E-0223④ 直发轨 `FUN_6f0a4cd0` 体转录）。
///
/// - `frame_dst`＝帧全矩形（像素空间）；`size_px`＝边厚（BackdropBackground
///   Size×尺度，E-0223③ 定谳：边框片元 Width/Height）；`edge_file`＝true
///   EdgeFile 单贴图 8 等分模式 / false 分文件模式。
/// - 几何：角片=size 方块贴四角；边片长轴两端各内缩 `0.95×size`
///   （`FUN_6f0a4cd0` `fVar3 = 尺寸×0.95`）。
/// - UV（`[u0,v0,u1,v1]` 角形矩形，u↔dst-x、v↔dst-y）：带区落在片元**厚度
///   轴**、repeat 倍数落在**长轴**——B/T 边带区在 v、L/R 边带区在 u（片元
///   相对原体逐边旋转的承载形；`FUN_6f0a65e0`（发射前 UV 修正体）未逐体，
///   逐边镜像/轴序残余未证＝E-0223 未决⑥ 邻面沿留）。repeat 倍数
///   M=max(0, 帧宽/尺寸−2)、M2=max(0, 帧高/尺寸−2)（`local_110/local_10c`
///   钳 0）。角片带区在 v、对轴全距 [0,1]（「角片 u 全高」）。
/// - 分文件模式：角=象限（BR=(0,0)-(0.5,0.5) 族）；边=半条/全条
///   （[`split_file_band`]）。
pub fn backdrop_border_pieces(
    frame_dst: [f32; 4],
    size_px: f32,
    edge_file: bool,
    half_sides: bool,
) -> Vec<BorderPieceQuad> {
    let [x0, y0, x1, y1] = frame_dst;
    let s = size_px;
    let inset = 0.95 * s;
    let long_x = (x0 + inset, x1 - inset); // B/T 边长轴带
    let long_y = (y0 + inset, y1 - inset); // L/R 边长轴带
    let m_x = ((x1 - x0) / s - 2.0).max(0.0); // B/T repeat 倍数
    let m_y = ((y1 - y0) / s - 2.0).max(0.0); // L/R repeat 倍数
    BORDER_PIECE_ORDER
        .iter()
        .copied()
        .map(|piece| {
            let (dst, uv) = match piece {
                BorderPiece::BottomRight => {
                    let d = [x1 - s, y1 - s, x1, y1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [0.0, lo, 1.0, hi]
                    } else {
                        [0.0, 0.0, 0.5, 0.5]
                    };
                    (d, uv)
                }
                BorderPiece::TopRight => {
                    let d = [x1 - s, y0, x1, y0 + s];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [0.0, lo, 1.0, hi]
                    } else {
                        [0.5, 0.0, 1.0, 0.5]
                    };
                    (d, uv)
                }
                BorderPiece::BottomLeft => {
                    let d = [x0, y1 - s, x0 + s, y1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [0.0, lo, 1.0, hi]
                    } else {
                        [0.0, 0.5, 0.5, 1.0]
                    };
                    (d, uv)
                }
                BorderPiece::TopLeft => {
                    let d = [x0, y0, x0 + s, y0 + s];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [0.0, lo, 1.0, hi]
                    } else {
                        [0.5, 0.5, 1.0, 1.0]
                    };
                    (d, uv)
                }
                // 边族：带区在厚度轴、repeat 倍数在长轴（模块文档注记）。
                BorderPiece::Bottom => {
                    let d = [long_x.0, y1 - s, long_x.1, y1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [0.0, lo, m_x, hi]
                    } else {
                        let [lo, hi] = split_file_band(piece, half_sides);
                        [0.0, lo, m_x, hi]
                    };
                    (d, uv)
                }
                BorderPiece::Top => {
                    let d = [long_x.0, y0, long_x.1, y0 + s];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [0.0, lo, m_x, hi]
                    } else {
                        let [lo, hi] = split_file_band(piece, half_sides);
                        [0.0, lo, m_x, hi]
                    };
                    (d, uv)
                }
                BorderPiece::Right => {
                    let d = [x1 - s, long_y.0, x1, long_y.1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [lo, 0.0, hi, m_y]
                    } else {
                        let [lo, hi] = split_file_band(piece, half_sides);
                        [lo, 0.0, hi, m_y]
                    };
                    (d, uv)
                }
                BorderPiece::Left => {
                    let d = [x0, long_y.0, x0 + s, long_y.1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [lo, 0.0, hi, m_y]
                    } else {
                        let [lo, hi] = split_file_band(piece, half_sides);
                        [lo, 0.0, hi, m_y]
                    };
                    (d, uv)
                }
            };
            BorderPieceQuad { piece, dst, uv }
        })
        .collect()
}

/// FDF Backdrop 属性面（E-0069 0x120..0x12f 块域语句→E-0085 值文法；
/// 属性字面全保留在 `Node::properties`，本面只读）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BackdropFace {
    /// `BackdropTileBackground`（0x122，[EXPECT] 旗标；+0x1B4 平铺镜像的
    /// FDF 面）。
    pub tile: bool,
    /// `BackdropBackgroundSize`（0x127，EXPECT+RD_FLOAT+MASK_SET1 单值；
    /// E-0223③ 定谳=边框片元宽高/平铺基准，非背景 UV 子矩形）。
    pub background_size: Option<f64>,
    /// `BackdropBackgroundInsets`（0x123，SET4 四值；装配侧 config+0x40..0x4C
    /// 四 insets 重排，序未逐体＝E-0223 未决⑦ 沿留，模型按 [左,上,右,下]
    /// 承载——语料对称值下无差）。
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
    /// `BackdropCornerFlags`（0x125，RD_STRING+NAMEVAL 八名）→ 启用片元名集；
    /// 缺省=None＝全八片启用（位门生产端 +0x1B0 写方未证＝E-0223 未决④，
    /// 常见档形全八名的宽松缺省，登记沿留）。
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
            background_size: prop_num(node, "BackdropBackgroundSize"),
            background_insets: prop_nums4(node, "BackdropBackgroundInsets"),
            edge_file: prop_str(node, "BackdropEdgeFile"),
            corner_file: prop_str(node, "BackdropCornerFile"),
            left_file: prop_str(node, "BackdropLeftFile"),
            top_file: prop_str(node, "BackdropTopFile"),
            right_file: prop_str(node, "BackdropRightFile"),
            bottom_file: prop_str(node, "BackdropBottomFile"),
            half_sides: prop_flag(node, "BackdropHalfSides"),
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

    /// Insets 四值 → 像素（×ui_scale；缺省/值缺席=零内缩）。
    pub fn insets_px(&self, scale: f32) -> [f32; 4] {
        self.background_insets
            .map(|v| {
                [
                    v[0] as f32 * scale,
                    v[1] as f32 * scale,
                    v[2] as f32 * scale,
                    v[3] as f32 * scale,
                ]
            })
            .unwrap_or([0.0; 4])
    }
}
