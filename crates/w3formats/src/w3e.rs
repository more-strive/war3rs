//! war3map.w3e —— 地形/环境数据
//!
//! 规格（格式版本 11，经典 TFT）：`W3E!` + 版本 + 基础地块 + 地块表 + 悬崖表 +
//! 宽+1 × 高+1 个 7 字节 tilepoint。行从南到北、列从西到东。
//!
//! 世界坐标换算：tilepoint(c, r) 的世界位置 ≈ (left + c·128, bottom + r·128)；
//! 地面高度 z = (原始值 − 8192)/4 + (层高 − 2)×128 世界单位（三源定案，
//! 见 [`TilePoint::z_world`]）；水面高度 = (低 14 位 − 8192)/4（无层项）。

use crate::{FormatError, Reader, Result};

/// 地块(tile)对应的世界单位数
pub const TILE_SIZE: f32 = 128.0;
/// 零高度基准值
pub const ZERO_HEIGHT: i16 = 0x2000;
/// 一个层高单位的世界单位数（= 一级悬崖的立面高度，与地块边长同量级）
pub const LAYER_Z: f32 = 128.0;

/// tilepoint 标志（存于「地面纹理与标志」字节的高 4 位）
pub mod tp_flag {
    pub const RAMP: u8 = 0x10;
    pub const BLIGHT: u8 = 0x20;
    pub const WATER: u8 = 0x40;
    pub const BOUNDARY: u8 = 0x80;
}

/// 单个 tilepoint（原始字节 + 解码访问器）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TilePoint {
    /// 地面高度原始值（8192 = 0 层）
    pub ground_height: i16,
    /// 水面高度（低 14 位）+ 视野边缘标志（0x4000）
    pub water_raw: u16,
    /// 低 4 位：地块纹理索引；高 4 位：tp_flag 标志
    pub texture_flags: u8,
    /// 低 5 位：地面变体；高 3 位：悬崖变体
    pub variations: u8,
    /// 低 4 位：层高；高 4 位：悬崖纹理索引
    pub layer_cliff: u8,
}

impl TilePoint {
    pub fn ground_texture(&self) -> u8 {
        self.texture_flags & 0x0F
    }
    pub fn flags(&self) -> u8 {
        self.texture_flags & 0xF0
    }
    pub fn is_ramp(&self) -> bool {
        self.flags() & tp_flag::RAMP != 0
    }
    pub fn is_blight(&self) -> bool {
        self.flags() & tp_flag::BLIGHT != 0
    }
    pub fn is_water(&self) -> bool {
        self.flags() & tp_flag::WATER != 0
    }
    pub fn is_boundary(&self) -> bool {
        self.flags() & tp_flag::BOUNDARY != 0
    }
    pub fn ground_variation(&self) -> u8 {
        self.variations & 0x1F
    }
    pub fn cliff_variation(&self) -> u8 {
        (self.variations & 0xE0) >> 5
    }
    pub fn layer_height(&self) -> u8 {
        self.layer_cliff & 0x0F
    }
    pub fn cliff_texture(&self) -> u8 {
        (self.layer_cliff & 0xF0) >> 4
    }
    /// 水面高度原始值（与地面高度同标度）
    pub fn water_height(&self) -> u16 {
        self.water_raw & 0x3FFF
    }
    pub fn has_view_edge(&self) -> bool {
        self.water_raw & 0x4000 != 0
    }
    /// 地面高度（世界单位）——**三源定案**（2026-11-07，S6 地形支柱第一刀）：
    ///
    /// ```text
    /// z = (ground_raw − 0x2000)/4 + (layer_height − 2) × 128
    /// ```
    ///
    /// 旧口径 `(raw − 0x2000)/32` 且层项缺席，把 DotA 6.83d 的 6 级悬崖
    /// 结构（层 8..14）压成 17 wu 的视觉平板——R4「DotA 无陡壁」结论即
    /// 由此误判（已勘误）。证据三源：
    /// 1. HiveWE（与游戏同规渲染的编辑器）`terrain.ixx`：
    ///    `corner_height=(raw−8192)/512`、`final=corner_height+layer−2`，
    ///    高度单位 ×128 进世界单位——与本式逐项一致；
    /// 2. W3X 规范公式 `(raw − 0x2000 + (cliffLevel−2)×0x0200)/4` 同票；
    /// 3. 真图自洽：DotA 水位 0x3000 → 1024 wu 恰与主地面（层 10）的
    ///    1024 wu 齐平成岸线；650 处 |Δlayer|≥2 且非坡道的相邻边
    ///    **100%** 落在 war3map.wpm 不可走格（全图不可走仅 23%）。
    ///
    /// 坡道 tile 的低位角另有 +64 wu（半层）剖面修正——需 tile 级四角
    /// 上下文，见 [`Terrain::z_world_at`]；逐角点调用本式已含层项。
    pub fn z_world(&self) -> f32 {
        (self.ground_height as f32 - f32::from(ZERO_HEIGHT)) / 4.0
            + (f32::from(self.layer_height()) - 2.0) * LAYER_Z
    }
    /// 水面高度（世界单位），无水时无意义。与地面同式取 `/4`（无层项：
    /// 水面是统一水位，不随悬崖分层——HiveWE 同规）
    pub fn water_z_world(&self) -> f32 {
        (self.water_height() as f32 - f32::from(ZERO_HEIGHT)) / 4.0
    }
}

/// w3e 解析结果
#[derive(Debug, Clone)]
pub struct Terrain {
    pub format_version: u32,
    /// 基础地块类型字符（'A' 亚塞谷…）
    pub base_tileset: u8,
    pub custom_tileset: bool,
    /// 地面地块 rawcode 列表（如 "Adrt"）
    pub ground_tilesets: Vec<[u8; 4]>,
    /// 悬崖地块 rawcode 列表
    pub cliff_tilesets: Vec<[u8; 4]>,
    /// tilepoint 网格宽（= 地块数 + 1）
    pub width: usize,
    /// tilepoint 网格高（= 地块数 + 1）
    pub height: usize,
    /// 地图左边界相对世界原点的偏移
    pub offset_left: f32,
    /// 地图下边界相对世界原点的偏移
    pub offset_bottom: f32,
    /// 行主序（行 0 = 最南行）tilepoint
    pub cells: Vec<TilePoint>,
}

impl Terrain {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        r.expect_magic(b"W3E!", "W3E!")?;
        let format_version = r.u32()?;
        if format_version != 11 {
            // 经典 TFT 一律为 11；其余（含 1.32+ 的实验版本）暂不接
            return Err(FormatError::UnsupportedVersion(
                format_version,
                "w3e 仅支持版本 11（经典 TFT）",
            ));
        }
        let base_tileset = r.u8()?;
        let custom_tileset = r.u32()? != 0;
        let n_ground = r.count("地面地块", 16)?;
        let ground_tilesets = (0..n_ground).map(|_| r.fourcc()).collect::<Result<_>>()?;
        let n_cliff = r.count("悬崖地块", 14)?;
        let cliff_tilesets = (0..n_cliff).map(|_| r.fourcc()).collect::<Result<_>>()?;
        let width = r.u32()? as usize;
        let height = r.u32()? as usize;
        let offset_left = r.f32()?;
        let offset_bottom = r.f32()?;
        if width == 0 || height == 0 || width > 1024 || height > 1024 {
            return Err(FormatError::Invalid(format!(
                "地形尺寸非法: {width}×{height}"
            )));
        }
        let n = width
            .checked_mul(height)
            .ok_or_else(|| FormatError::Invalid("tilepoint 数溢出".into()))?;
        let mut cells = Vec::with_capacity(n);
        for _ in 0..n {
            cells.push(TilePoint {
                ground_height: r.i16()?,
                water_raw: r.u16()?,
                texture_flags: r.u8()?,
                variations: r.u8()?,
                layer_cliff: r.u8()?,
            });
        }
        Ok(Self {
            format_version,
            base_tileset,
            custom_tileset,
            ground_tilesets,
            cliff_tilesets,
            width,
            height,
            offset_left,
            offset_bottom,
            cells,
        })
    }

    /// 行主序取 tilepoint；(0,0) = 西南角
    pub fn cell(&self, col: usize, row: usize) -> &TilePoint {
        &self.cells[row * self.width + col]
    }

    /// 地块数（= tilepoint − 1）
    pub fn tile_width(&self) -> usize {
        self.width - 1
    }
    pub fn tile_height(&self) -> usize {
        self.height - 1
    }

    /// tilepoint 的世界坐标
    pub fn world_xy(&self, col: usize, row: usize) -> (f32, f32) {
        (
            self.offset_left + col as f32 * TILE_SIZE,
            self.offset_bottom + row as f32 * TILE_SIZE,
        )
    }

    /// 坡道修正后的角点地面高度（世界单位）：
    /// [`TilePoint::z_world`] + 坡道 tile 低位角 **+64**（半层）。
    ///
    /// HiveWE `update_ground_heights` 同规：四角**全部**带坡道标志、且
    /// 层型**非对角同对**（`bl==tr && tl==br` 不成立——即南北/东西走向
    /// 的正坡道：低侧行/列同层、高侧同层）时，四个角中层高最小的
    /// （坡面下半侧）抬半层，坡面才横穿 tile 连续，坡道口不呈 128 wu
    /// 台阶；对角型坡道（对角同对成立）不抬。同一角被多个坡道 tile
    /// 命中只抬一次（幂等，非叠加——HiveWE 赋值语义同款）。
    ///
    /// 为什么放 tile 级：坡道判据要四角上下文，角点自身无法表达——
    /// 逐角点几何/采样消费者应取本方法而非 `cell().z_world()`
    pub fn z_world_at(&self, col: usize, row: usize) -> f32 {
        let me = self.cell(col, row);
        let mut z = me.z_world();
        let my_layer = me.layer_height();
        // 该角是至多 4 个 tile 的角：逐一判坡道抬升（任一命中即 +64）
        for dc in 0..2usize {
            for dr in 0..2usize {
                // tile 的西南角 = (col−(1−dc), row−(1−dr))，本角是其四角之一
                let (Some(c0), Some(r0)) = (col.checked_sub(1 - dc), row.checked_sub(1 - dr))
                else {
                    continue;
                };
                if c0 + 1 >= self.width || r0 + 1 >= self.height {
                    continue;
                }
                let corners = [
                    self.cell(c0, r0),
                    self.cell(c0 + 1, r0),
                    self.cell(c0, r0 + 1),
                    self.cell(c0 + 1, r0 + 1),
                ];
                if !corners.iter().all(|c| c.is_ramp()) {
                    continue;
                }
                let layers = corners.map(|c| c.layer_height());
                // 对角同层（bl==tr 且 tl==br）= 非对角坡面，不抬
                if layers[0] == layers[3] && layers[1] == layers[2] {
                    continue;
                }
                let Some(base) = layers.iter().copied().min() else {
                    continue;
                };
                if my_layer == base {
                    z += LAYER_Z * 0.5;
                }
            }
        }
        z
    }

    /// 世界坐标 → tilepoint 网格（floor：点落在哪个地块，答其西南角 tilepoint）。
    ///
    /// 图外钳到边界 tilepoint（假设档：引擎图外行为未证。DotA 的 `-terrain`
    /// 扫描步进恰与 129×129 网格边缘重合，采不到图外——假设不影响真图）。
    pub fn grid_at(&self, x: f32, y: f32) -> (usize, usize) {
        let col = ((x - self.offset_left) / TILE_SIZE).floor() as isize;
        let row = ((y - self.offset_bottom) / TILE_SIZE).floor() as isize;
        (
            col.clamp(0, self.width as isize - 1) as usize,
            row.clamp(0, self.height as isize - 1) as usize,
        )
    }

    /// `GetTerrainType(x,y)` 语义：纹理索引（**0 基**，实证见下）→
    /// `ground_tilesets` 槽位 → 4CC 整数（大端）。
    ///
    /// 0 基实证：6.83d 观测索引分布 0..7 共 8 值，脚本地形皮肤函数 VV2
    /// 恰好按 8 个 4CC 分支（Cdrt/Cdrd/Cvin/Cgrs/Clvg/Zvin/Zbks/Ndrd），
    /// 列表第 9 项 Arck 未用——一一对应；渲染层 TileArt 同序（视觉验收过）。
    /// 索引越界（合成地形的无语义 flags）答 0。
    pub fn terrain_type_at(&self, x: f32, y: f32) -> i32 {
        let (col, row) = self.grid_at(x, y);
        let tex = self.cell(col, row).ground_texture() as usize;
        self.ground_tilesets
            .get(tex)
            .map_or(0, |code| i32::from_be_bytes(*code))
    }

    /// `GetTerrainVariance(x,y)` 语义：地面变体（低 5 位，0..=31）
    pub fn terrain_variance_at(&self, x: f32, y: f32) -> i32 {
        let (col, row) = self.grid_at(x, y);
        self.cell(col, row).ground_variation() as i32
    }

    /// `IsPointBlighted(x,y)` 语义：荒芜标志。只读图初值——`SetBlight`
    /// 的动态蔓延是后续刀，接上后本查询改走动态台账。
    pub fn blight_at(&self, x: f32, y: f32) -> bool {
        let (col, row) = self.grid_at(x, y);
        self.cell(col, row).is_blight()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build() -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(b"W3E!");
        b.extend_from_slice(&11u32.to_le_bytes());
        b.push(b'A'); // 基础地块
        b.extend_from_slice(&0u32.to_le_bytes()); // 非自定义
        b.extend_from_slice(&2u32.to_le_bytes()); // 2 个地面地块
        b.extend_from_slice(b"Adrt");
        b.extend_from_slice(b"Adrd");
        b.extend_from_slice(&1u32.to_le_bytes()); // 1 个悬崖
        b.extend_from_slice(b"CLdi");
        b.extend_from_slice(&3u32.to_le_bytes()); // 宽+1 = 3
        b.extend_from_slice(&2u32.to_le_bytes()); // 高+1 = 2
        b.extend_from_slice(&(-512.0f32).to_le_bytes());
        b.extend_from_slice(&(-1024.0f32).to_le_bytes());
        // 3×2 tilepoints，手工构造含各种标志
        let mk = |h: i16, w: u16, tex: u8, var: u8, lc: u8| -> Vec<u8> {
            let mut v = Vec::with_capacity(7);
            v.extend_from_slice(&h.to_le_bytes());
            v.extend_from_slice(&w.to_le_bytes());
            v.push(tex);
            v.push(var);
            v.push(lc);
            v
        };
        b.extend(mk(8192, 0, 0x01, 0, 0)); // 平地
        b.extend(mk(8192 + 512, 0, 0x41, 0, 0)); // 水 + 纹理 1
        b.extend(mk(8192 + 1024, (0x3FFF & 8192) + 256, 0x11, 0x25, 0x21)); // 坡道
        b.extend(mk(8192, 0, 0x81, 0, 0)); // 边界
        b.extend(mk(8192, 0x4000 | 9000, 0x21, 0, 0)); // 荒芜 + 边缘标志
        b.extend(mk(0, 0, 0, 0, 0)); // 最低
        b
    }

    #[test]
    fn parse_and_decode() {
        let t = Terrain::parse(&build()).unwrap();
        assert_eq!(t.base_tileset, b'A');
        assert_eq!(t.ground_tilesets.len(), 2);
        assert_eq!(&t.ground_tilesets[0], b"Adrt");
        assert_eq!(&t.cliff_tilesets[0], b"CLdi");
        assert_eq!((t.width, t.height), (3, 2));
        assert_eq!(t.tile_width(), 2);

        let c = t.cell(0, 0);
        // 层 0：raw 基线 + (0−2)×128 = −256（层项以 2 为零层基准）
        assert_eq!(c.z_world(), -256.0);
        assert!(!c.is_water());

        let w = t.cell(1, 0);
        assert!(w.is_water());
        assert_eq!(w.ground_texture(), 1);
        // 512/4 + (0−2)×128 = 128 − 256
        assert_eq!(w.z_world(), -128.0);

        let ramp = t.cell(2, 0);
        assert!(ramp.is_ramp());
        // 1024/4 + (1−2)×128 = 256 − 128
        assert_eq!(ramp.z_world(), 128.0);
        assert_eq!(ramp.ground_variation(), 5);
        assert_eq!(ramp.cliff_variation(), 1);
        assert_eq!(ramp.layer_height(), 1);
        assert_eq!(ramp.cliff_texture(), 2);

        assert!(t.cell(0, 1).is_boundary());
        let blight = t.cell(1, 1);
        assert!(blight.is_blight());
        assert!(blight.has_view_edge());

        assert_eq!(t.world_xy(0, 0), (-512.0, -1024.0));
        assert_eq!(t.world_xy(2, 1), (-256.0, -896.0));
    }

    #[test]
    fn rejects_bad_magic_and_version() {
        assert!(Terrain::parse(b"XXXX").is_err());
        let mut b = build();
        b[4..8].copy_from_slice(&10u32.to_le_bytes());
        assert!(Terrain::parse(&b).is_err());
    }

    /// 引擎地形查询三件套（GetTerrainType/Variance、IsPointBlighted）的
    /// 坐标换算与取值。fixture：offset(-512,-1024)、3×2、tilesets=[Adrt,Adrd]
    #[test]
    fn engine_terrain_queries() {
        let t = Terrain::parse(&build()).unwrap();
        let (x20, y20) = t.world_xy(2, 0);
        let (x11, y11) = t.world_xy(1, 1);
        let (x21, y21) = t.world_xy(2, 1);

        // floor 语义：tilepoint 坐标恰好落在自身格点上
        assert_eq!(t.grid_at(-512.0, -1024.0), (0, 0));
        assert_eq!(t.grid_at(x21, y21), (2, 1));
        // 块内点 → 西南角 tilepoint
        assert_eq!(t.grid_at(-400.0, -1000.0), (0, 0));
        // 图外钳边界
        assert_eq!(t.grid_at(-9999.0, 0.0), (0, 1));
        assert_eq!(t.grid_at(9999.0, 9999.0), (2, 1));

        // 纹理索引 0 基取列表：cell(0,0) tex=1 → Adrd；cell(2,1) tex=0 → Adrt
        assert_eq!(
            t.terrain_type_at(-512.0, -1024.0),
            i32::from_be_bytes(*b"Adrd")
        );
        assert_eq!(t.terrain_type_at(x21, y21), i32::from_be_bytes(*b"Adrt"));
        // 标志位不影响纹理：cell(2,0) 是坡道但 tex=1
        assert_eq!(t.terrain_type_at(x20, y20), i32::from_be_bytes(*b"Adrd"));

        // 变体：cell(2,0) 低 5 位 = 5（0x25）
        assert_eq!(t.terrain_variance_at(x20, y20), 5);

        // 荒地：cell(1,1) 带荒芜标志
        assert!(t.blight_at(x11, y11));
        assert!(!t.blight_at(-512.0, -1024.0));
    }

    /// 索引越界（合成地形的无语义 flags，如 arena 的 7 配 1 项列表）答 0
    #[test]
    fn terrain_type_out_of_list_is_zero() {
        let t = Terrain {
            format_version: 11,
            base_tileset: b'L',
            custom_tileset: false,
            ground_tilesets: vec![*b"Ldrt"],
            cliff_tilesets: vec![],
            width: 2,
            height: 2,
            offset_left: 0.0,
            offset_bottom: 0.0,
            cells: vec![
                TilePoint {
                    ground_height: 0x2000,
                    water_raw: 0,
                    texture_flags: 7, // arena 合成值：索引 7 越界（列表长 1）
                    variations: 0,
                    layer_cliff: 0,
                };
                4
            ],
        };
        assert_eq!(t.terrain_type_at(64.0, 64.0), 0);
        assert_eq!(t.terrain_variance_at(64.0, 64.0), 0);
        assert!(!t.blight_at(64.0, 64.0));
    }

    /// 三源定案的新高程：raw 项 `/4` + 层项 `(layer−2)×128`（两级悬崖
    /// = 256 wu）；水同式 `/4` 无层项
    #[test]
    fn layer_term_quarter_scale_and_water() {
        // raw 基线 +1024（旧口径会读成 1024/32=32）+ 层 4 → 256 + 256 = 512
        let tp = TilePoint {
            ground_height: ZERO_HEIGHT + 1024,
            water_raw: 0,
            texture_flags: 0,
            variations: 0,
            layer_cliff: 4,
        };
        assert_eq!(tp.z_world(), 1024.0 / 4.0 + (4.0 - 2.0) * 128.0);
        // 层差 2（一级悬崖）恰 256 wu——旧口径整列缺席的主结构
        let higher = TilePoint {
            layer_cliff: 6,
            ..tp
        };
        assert_eq!(higher.z_world() - tp.z_world(), 256.0);
        // 水：同零点同 /4，无层项（统一水位）
        let water = TilePoint {
            water_raw: 0x3000,
            ..tp
        };
        assert_eq!(water.water_z_world(), (0x3000 - 0x2000) as f32 / 4.0);
    }

    /// 坡道半层抬升（tile 级）：南北走向坡道（低侧行同层）低位角 +64、
    /// 高位角不动；对角型坡道（bl==tr 且 tl==br）不抬；非坡道角不受
    /// tile 级查询影响
    #[test]
    fn ramp_half_level_lift_is_directional() {
        // 3×3 角点、raw 全基线、水全 0：高程纯由层项与抬升表达。
        // rows[行][列] = (层, 坡道旗标)；行 0 = 南
        fn grid(rows: [[(u8, bool); 3]; 3]) -> Vec<u8> {
            let mut b = Vec::new();
            b.extend_from_slice(b"W3E!");
            b.extend_from_slice(&11u32.to_le_bytes());
            b.push(b'A');
            b.extend_from_slice(&0u32.to_le_bytes());
            b.extend_from_slice(&1u32.to_le_bytes());
            b.extend_from_slice(b"Adrt");
            b.extend_from_slice(&1u32.to_le_bytes());
            b.extend_from_slice(b"CLdi");
            b.extend_from_slice(&3u32.to_le_bytes());
            b.extend_from_slice(&3u32.to_le_bytes());
            b.extend_from_slice(&0.0f32.to_le_bytes());
            b.extend_from_slice(&0.0f32.to_le_bytes());
            for row in rows {
                for (layer, ramp) in row {
                    b.extend_from_slice(&ZERO_HEIGHT.to_le_bytes());
                    b.extend_from_slice(&0u16.to_le_bytes());
                    b.push(if ramp { tp_flag::RAMP } else { 0 });
                    b.push(0);
                    b.push(layer);
                }
            }
            b
        }
        // 南北坡道：tile(1,1) 四角全 ramp，南侧 (1,1)/(2,1)=10、北侧
        // (1,2)/(2,2)=12——非对角同对 → 低位角抬 +64
        let ns = grid([
            [(10, false), (10, false), (10, false)],
            [(10, false), (10, true), (10, true)],
            [(12, false), (12, true), (12, true)],
        ]);
        let t = Terrain::parse(&ns).unwrap();
        let low = (10.0 - 2.0) * 128.0;
        let high = (12.0 - 2.0) * 128.0;
        assert_eq!(t.z_world_at(1, 1), low + 64.0, "坡道低位角抬半层");
        assert_eq!(t.z_world_at(2, 1), low + 64.0);
        assert_eq!(t.z_world_at(1, 2), high, "高位角不动");
        assert_eq!(t.z_world_at(2, 2), high);
        assert_eq!(t.z_world_at(0, 0), low, "非坡道角 = 角点式原值");
        assert_eq!(t.z_world_at(0, 1), low);

        // 对角型：tile(1,1) bl=12/tr=12、tl=10/br=10（对角同对）→ 不抬
        let diag = grid([
            [(10, false), (10, false), (10, false)],
            [(10, false), (12, true), (10, true)],
            [(12, false), (10, true), (12, true)],
        ]);
        let t = Terrain::parse(&diag).unwrap();
        assert_eq!(
            t.z_world_at(1, 1),
            (12.0 - 2.0) * 128.0,
            "对角型坡道不抬（HiveWE 同规）"
        );
        assert_eq!(t.z_world_at(2, 1), (10.0 - 2.0) * 128.0);
    }
}
