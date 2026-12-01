//! FogOfWar 配色与四表 LUT（E-0300 增补九 B3／B4／B8 消费·w44⑧ W9 写码窗；零新 REA job）——
//! 阴影掩码贴图（[`crate::render::terrain_fog_mask`]）的色源。各式以
//! `evidence/parsers/e0300-w44g-models.py` 的可执行式为准（增补九 K8）。
//!
//! # 证据契约（摘要 `evidence/summaries/e0300-w44g-cliffskirt-probe.txt` B8／D／I1）
//!
//! | 体 | 式 | 本层转录 |
//! |---|---|---|
//! | `FUN_6f729fc0` 色源 | `UI\MiscData.txt` `[FogOfWar]` 节 10 键（本机生效档＝War3Patch.mpq）；`FUN_6f701d50(&out,(键,0),节)`＝`FUN_6f701fb0(节,键,序号)`×4 并把第 1 个值放字节 3、第 4 个放字节 0 ⇒ dword＝`0xAARRGGBB`、INI 元组序 (A,R,G,B) | [`FogOfWarColors::pack`]·[`FogOfWarColors::MISCDATA_LOCAL`] |
//! | 四表 | 表 0＝`[0x6fbeda0c]`→`FoggedTerrain`→掩码地形；表 1＝`BoundaryTerrain`→`FoggedBoundaryTerrain`→掩码地形；表 2＝`[0x6fb6a508]`（盘面 0xffffffff）→`FoggedObject`→掩码物体；表 3＝`BoundaryObject`→`FoggedBoundaryObject`→掩码物体；掩码键随 `ctx+0x21dc≠0` 取 `Dark*` 否则 `Black*` | [`fog_table`] |
//! | `FUN_6f71f040` LUT | 每表 256 项；下标 `0..0x80` 为 A→B、`0x80..0xff` 为 B→C（0x80 项被第二段覆写）；`t=(i−起)/跨度`，每通道 `(int)((止−起)·t+起)`（截断）；32bpp（`FUN_6f71ef30`）项＝四字节原样、表距 0x400；16bpp（`FUN_6f71ede0`）每通道 `<0xf7` 时 +8 取高半字节、`u16=A4\|R4\|G4\|B4`、表距 0x200 | [`fog_lut_rgba`]·[`fog_lut_argb4`] |
//!
//! # 边界（如实）
//!
//! - 表 0 起点色 `[0x6fbeda0c]`＝BSS、全镜像无直接写方（取址仅 `FUN_6f729fc0@0x6f72a099` 一处）
//!   ⇒ 盘面口径 0（透明黑）；经指针或变址的写入未排除（增补九 I3）——作显式入参。
//! - `ctx+0x9a4`＝`0.15`（16bpp）／`1.25`（32bpp）、`ctx+0x9a8`＝`255.0/该值` 同站写入，本层只锚常量、不消费。
//! - 键链表读取 `FUN_6f18aff0→6f1897b0→6f18ac30`（E-0026／E-0055／E-0095 INI 读键族）沿在库面；本层自
//!   装载态取 dword，不重做 INI 解析。`ShadowImageColor` 不为该体所读。

// ── 地址与常量锚 ──

/// `FUN_6f729fc0`（FogOfWar 配色读入＋四表 LUT）。
pub const FN_FOG_COLORS: u32 = 0x6f72_9fc0;
/// `FUN_6f701d50`（配置色读入：键的连续 4 个值打包）。
pub const FN_COLOR_PACK: u32 = 0x6f70_1d50;
/// `FUN_6f71f040`（色 LUT 构建）。
pub const FN_LUT_BUILD: u32 = 0x6f71_f040;
/// `FUN_6f71ef30`（32bpp 渐变段）。
pub const FN_LUT_RGBA: u32 = 0x6f71_ef30;
/// `FUN_6f71ede0`（16bpp 渐变段，ARGB4444）。
pub const FN_LUT_ARGB4: u32 = 0x6f71_ede0;
/// 表 2 起点色 `[0x6fb6a508]`（盘面 0xffffffff；兼辅助纹理级缺省值）。
pub const TABLE2_START_COLOR: u32 = 0xffff_ffff;
/// 表 0 起点色 `[0x6fbeda0c]`：BSS、无直接写方 ⇒ 盘面口径 0（增补九 I3）。
pub const TABLE0_START_COLOR: u32 = 0;
/// `ctx+0x9a4`（16bpp）`@0x6fa4d4d8`＝0.15（`3e19999a`）。
pub const FOG_SCALE_16BPP: f32 = f32::from_bits(0x3e19_99a);
/// `ctx+0x9a4`（32bpp）`@0x6fa59530`＝1.25（`3fa00000`）。
pub const FOG_SCALE_32BPP: f32 = f32::from_bits(0x3fa0_0000);

/// FogOfWar 四表（`FUN_6f729fc0` 的表号）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FogTable {
    /// 表 0：起点色→`FoggedTerrain`→掩码地形。
    Terrain,
    /// 表 1：`BoundaryTerrain`→`FoggedBoundaryTerrain`→掩码地形。
    BoundaryTerrain,
    /// 表 2：`0xffffffff`→`FoggedObject`→掩码物体。
    Object,
    /// 表 3：`BoundaryObject`→`FoggedBoundaryObject`→掩码物体。
    BoundaryObject,
}

impl FogTable {
    /// 全部四表（表号序）。
    pub const ALL: [Self; 4] = [
        Self::Terrain,
        Self::BoundaryTerrain,
        Self::Object,
        Self::BoundaryObject,
    ];

    /// 表号→表。
    pub const fn from_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(Self::Terrain),
            1 => Some(Self::BoundaryTerrain),
            2 => Some(Self::Object),
            3 => Some(Self::BoundaryObject),
            _ => None,
        }
    }

    /// 表号。
    pub const fn index(self) -> u8 {
        self as u8
    }
}

/// `UI\MiscData.txt` `[FogOfWar]` 的 10 键 dword（`0xAARRGGBB`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FogOfWarColors {
    /// `FoggedTerrain`。
    pub fogged_terrain: u32,
    /// `BoundaryTerrain`。
    pub boundary_terrain: u32,
    /// `FoggedBoundaryTerrain`。
    pub fogged_boundary_terrain: u32,
    /// `FoggedObject`。
    pub fogged_object: u32,
    /// `BoundaryObject`。
    pub boundary_object: u32,
    /// `FoggedBoundaryObject`。
    pub fogged_boundary_object: u32,
    /// `DarkMaskedTerrain`。
    pub dark_masked_terrain: u32,
    /// `DarkMaskedObject`。
    pub dark_masked_object: u32,
    /// `BlackMaskedTerrain`。
    pub black_masked_terrain: u32,
    /// `BlackMaskedObject`。
    pub black_masked_object: u32,
}

impl FogOfWarColors {
    /// 本机 `UI\MiscData.txt`〔War3Patch.mpq，9954B，sha256 `d097d3cb…7d9b516`〕`[FogOfWar]`
    /// 生效档值（摘要 I1／D）。
    pub const MISCDATA_LOCAL: Self = Self {
        fogged_terrain: 0xaa10_1020,
        boundary_terrain: 0xe600_0000,
        fogged_boundary_terrain: 0xaa10_1020,
        fogged_object: 0xff40_4060,
        boundary_object: 0xff00_0000,
        fogged_boundary_object: 0xff40_4060,
        dark_masked_terrain: 0xe600_0000,
        dark_masked_object: 0xff20_2030,
        black_masked_terrain: 0xff00_0000,
        black_masked_object: 0xff00_0000,
    };

    /// `FUN_6f701d50`：键的连续 4 个值（序号 0..3）各取低字节（`movzx`），第 1 个值落字节 3、第 4 个
    /// 落字节 0 ⇒ `0xAARRGGBB`，INI 元组序 (A,R,G,B)。
    pub const fn pack(values: [u32; 4]) -> u32 {
        (values[0] & 0xff) << 24
            | (values[1] & 0xff) << 16
            | (values[2] & 0xff) << 8
            | (values[3] & 0xff)
    }

    /// 一表的三元组 (起, 中, 止)；`masked_dark`＝`ctx+0x21dc≠0` 取 `Dark*` 否则 `Black*`，
    /// `table0_start`＝`[0x6fbeda0c]` 当前值。
    pub fn table(&self, table: FogTable, masked_dark: bool, table0_start: u32) -> [u32; 3] {
        fog_table(self, table, masked_dark, table0_start)
    }
}

/// 表号→三元组 (起, 中, 止)。
pub fn fog_table(
    colors: &FogOfWarColors,
    table: FogTable,
    masked_dark: bool,
    table0_start: u32,
) -> [u32; 3] {
    let masked_terrain = if masked_dark {
        colors.dark_masked_terrain
    } else {
        colors.black_masked_terrain
    };
    let masked_object = if masked_dark {
        colors.dark_masked_object
    } else {
        colors.black_masked_object
    };
    match table {
        FogTable::Terrain => [table0_start, colors.fogged_terrain, masked_terrain],
        FogTable::BoundaryTerrain => [
            colors.boundary_terrain,
            colors.fogged_boundary_terrain,
            masked_terrain,
        ],
        FogTable::Object => [TABLE2_START_COLOR, colors.fogged_object, masked_object],
        FogTable::BoundaryObject => [
            colors.boundary_object,
            colors.fogged_boundary_object,
            masked_object,
        ],
    }
}

/// 掩码贴图色深（`ctx+0x21e4`：偏好 `texquality`==0 ⇒ 16bpp；值变更时重建 LUT 与 ShadowTexture）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FogDepth {
    /// 32bpp：项＝四字节原样（行字节 0x40）。
    Rgba8,
    /// 16bpp：项＝ARGB4444（行字节 0x20）。
    Argb4,
}

impl FogDepth {
    /// `ctx+0x21e4` 设置值≠0 ⇒ 16bpp。
    pub const fn from_setting(setting: u32) -> Self {
        if setting != 0 {
            Self::Argb4
        } else {
            Self::Rgba8
        }
    }

    /// 是否 16bpp。
    pub const fn is_16bpp(self) -> bool {
        matches!(self, Self::Argb4)
    }

    /// 行字节数（16 texel）。
    pub const fn row_bytes(self) -> u32 {
        if self.is_16bpp() {
            0x20
        } else {
            0x40
        }
    }

    /// 掩码贴图旗标 `1|((设置&1)<<5)`。
    pub const fn texture_flags(self) -> u32 {
        if self.is_16bpp() {
            0x21
        } else {
            0x01
        }
    }

    /// 每项字节数。
    pub const fn entry_bytes(self) -> usize {
        if self.is_16bpp() {
            2
        } else {
            4
        }
    }
}

/// dword 的内存序字节 0..3。
fn channel_bytes(color: u32) -> [i32; 4] {
    [
        (color & 0xff) as i32,
        ((color >> 8) & 0xff) as i32,
        ((color >> 16) & 0xff) as i32,
        ((color >> 24) & 0xff) as i32,
    ]
}

/// 两段渐变（`_ramp`）：第一段覆盖下标 `[0, 0x80]`（A→B，`t=k/0x80`），第二段 `[0x80, 0xff]`
/// （B→C，`t=(i−0x80)/0x7f`；0x80 项被覆写）；每通道 `v=(int)((止−起)·t+起)` 截断后 `&0xff`。
fn ramp(a: u32, b: u32, c: u32, mut pack: impl FnMut([i32; 4]) -> u32) -> [u32; 256] {
    let (pa, pb, pc) = (channel_bytes(a), channel_bytes(b), channel_bytes(c));
    let mut out = [0u32; 256];
    for (lo, hi, p, q) in [(0usize, 0x80usize, pa, pb), (0x80, 0xff, pb, pc)] {
        let span = (hi - lo) as f32;
        for (i, slot) in out.iter_mut().enumerate().take(hi + 1).skip(lo) {
            let t = (i - lo) as f32 / span;
            let mut ch = [0i32; 4];
            for k in 0..4 {
                ch[k] = ((q[k] - p[k]) as f32 * t + p[k] as f32) as i32 & 0xff;
            }
            *slot = pack(ch);
        }
    }
    out
}

/// `FUN_6f71ef30`：32bpp 表——项＝四字节原样（内存序 字节 0..3）。
pub fn fog_lut_rgba(a: u32, b: u32, c: u32) -> [u32; 256] {
    ramp(a, b, c, |ch| {
        (ch[0] | ch[1] << 8 | ch[2] << 16 | ch[3] << 24) as u32
    })
}

/// `FUN_6f71ede0`：16bpp 表——每通道 `<0xf7` 时 +8 取高半字节，`u16=A4|R4|G4|B4`。
pub fn fog_lut_argb4(a: u32, b: u32, c: u32) -> [u16; 256] {
    let mut out = [0u16; 256];
    let packed = ramp(a, b, c, |ch| {
        let nib: [i32; 4] = std::array::from_fn(|k| {
            if ch[k] < 0xf7 {
                ((ch[k] + 8) & 0xff) >> 4
            } else {
                ch[k] >> 4
            }
        });
        (nib[3] << 12 | nib[2] << 8 | nib[1] << 4 | nib[0]) as u32
    });
    for (slot, v) in out.iter_mut().zip(packed) {
        *slot = v as u16;
    }
    out
}

/// 单表 256 项的内存序字节串（32bpp 1024B／16bpp 512B）。
pub fn fog_lut_bytes(depth: FogDepth, a: u32, b: u32, c: u32) -> Vec<u8> {
    match depth {
        FogDepth::Rgba8 => fog_lut_rgba(a, b, c)
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect(),
        FogDepth::Argb4 => fog_lut_argb4(a, b, c)
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect(),
    }
}

/// 四表 LUT 集合（两色深；下标＝`变体×4+表号`：Black 变体 0..3、Dark 变体 4..7）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FogLutSet {
    rgba: [[u32; 256]; 8],
    argb4: [[u16; 256]; 8],
}

impl FogLutSet {
    /// `FUN_6f729fc0`：四表 × 两掩码变体 × 两色深。
    pub fn build(colors: &FogOfWarColors, table0_start: u32) -> Self {
        let mut rgba = [[0u32; 256]; 8];
        let mut argb4 = [[0u16; 256]; 8];
        for (variant, masked_dark) in [(0usize, false), (4, true)] {
            for table in FogTable::ALL {
                let [a, b, c] = fog_table(colors, table, masked_dark, table0_start);
                rgba[variant + table.index() as usize] = fog_lut_rgba(a, b, c);
                argb4[variant + table.index() as usize] = fog_lut_argb4(a, b, c);
            }
        }
        Self { rgba, argb4 }
    }

    /// 32bpp 表（下标＝`变体×4+表号`）。
    pub fn rgba(&self, table: usize) -> &[u32; 256] {
        &self.rgba[table]
    }

    /// 16bpp 表（下标＝`变体×4+表号`）。
    pub fn argb4(&self, table: usize) -> &[u16; 256] {
        &self.argb4[table]
    }

    /// 内联于 ctx 的 512 项（`ctx+0x9dc`）：表 0 ∥ 表 1（Black 变体）——填充体所读。
    pub fn inline_rgba(&self) -> Vec<u32> {
        self.rgba[0].iter().chain(&self.rgba[1]).copied().collect()
    }

    /// 内联于 ctx 的 512 项（`ctx+0x19dc`）：表 0 ∥ 表 1（Black 变体）。
    pub fn inline_argb4(&self) -> Vec<u16> {
        self.argb4[0]
            .iter()
            .chain(&self.argb4[1])
            .copied()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 地址锚与常量位型（摘要 B8／D）。
    #[test]
    fn anchors() {
        assert_eq!(FN_FOG_COLORS, 0x6f729fc0);
        assert_eq!(FN_COLOR_PACK, 0x6f701d50);
        assert_eq!(FN_LUT_BUILD, 0x6f71f040);
        assert_eq!(FN_LUT_RGBA, 0x6f71ef30);
        assert_eq!(FN_LUT_ARGB4, 0x6f71ede0);
        assert_eq!(TABLE2_START_COLOR, 0xffff_ffff);
        assert_eq!(TABLE0_START_COLOR, 0);
        assert_eq!(FogOfWarColors::MISCDATA_LOCAL.fogged_terrain, 0xaa10_1020);
        assert_eq!(
            FogOfWarColors::MISCDATA_LOCAL.dark_masked_object,
            0xff20_2030
        );
        assert_eq!(FogTable::from_index(3), Some(FogTable::BoundaryObject));
        assert_eq!(FogTable::from_index(4), None);
        assert_eq!(FogDepth::from_setting(1), FogDepth::Argb4);
        assert_eq!(FogDepth::from_setting(0), FogDepth::Rgba8);
        assert_eq!(FOG_SCALE_16BPP.to_bits(), 0x3e19_99a);
        assert_eq!(FOG_SCALE_32BPP.to_bits(), 0x3fa0_0000);
    }

    /// LUT 取点（读数＝已登记模型 `e0300-w44g-models.py` 的 `lut_rgba`／`lut_u16` 对
    /// (0xffffffff, 0xaa101020, 0xff000000)——外部查询，非手算）。
    #[test]
    fn lut_endpoints() {
        let t = fog_lut_rgba(0xffff_ffff, 0xaa10_1020, 0xff00_0000);
        assert_eq!(
            (t[0], t[0x40], t[0x80], t[0xc0], t[0xff]),
            (
                0xffff_ffff,
                0xd487_878f,
                0xaa10_1020,
                0xd407_070f,
                0xff00_0000
            )
        );
        let u = fog_lut_argb4(0xffff_ffff, 0xaa10_1020, 0xff00_0000);
        assert_eq!(
            (u[0], u[0x40], u[0x80], u[0xc0], u[0xff]),
            (0xffff, 0xd889, 0xb112, 0xd001, 0xf000)
        );
    }
}
