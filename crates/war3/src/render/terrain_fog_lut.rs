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
//! - 键链表读取 `FUN_6f18aff0→6f1897b0→6f18ac30`（E-0026／E-0055／E-0095 INI 读键族）
//!   复用 Profile 解析器。`ShadowImageColor` 不为该体所读。

use crate::profile;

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
/// `ctx+0x9a4`（16bpp）`@0x6fa4d4d8`＝0.15（`0x3e19_999a`；摘要 `e0300-w44g-cliffskirt-probe.txt`
/// L1354/L9263/L9346 原值 `u32=0x3e19999a`，E-0300 增补十五 §D.3 核修旧字面量缺位 `0x3e19_99a`）。
pub const FOG_SCALE_16BPP: f32 = f32::from_bits(0x3e19_999a);
/// `ctx+0x9a4`（32bpp）`@0x6fa59530`＝1.25（`3fa00000`）。
pub const FOG_SCALE_32BPP: f32 = f32::from_bits(0x3fa0_0000);
/// `FUN_6f725d90`（逐顶点 FOW LUT 查色体，73 条；E-0300 增补十五 §C4b／E8）。
pub const FN_FOW_VERTEX_COLOR: u32 = 0x6f72_5d90;
/// `FUN_6f725e80`（FOW 格查询体，84 条：位置减 64.0f → `6f7231a0` → 位 9 与边界判定）。
pub const FN_FOW_CELL_LOOKUP: u32 = 0x6f72_5e80;
/// `FUN_6f7231a0`（世界位→格角点索引，`+0.5f` + `65536.0f` 定点折返＋`shr 31` 负格折叠）。
pub const FN_FOW_CORNER_INDEX: u32 = 0x6f72_31a0;
/// `FUN_6f742ac0`（`([terrain+0x970] >> 9) & 1` 迷雾查色位 9 开关）。
pub const FN_FOW_BIT9_CHECK: u32 = 0x6f74_2ac0;
/// `FUN_6f725e80` 坐标偏置 `[0x6fb6a670]`＝`64.0f`（半格）。
pub const FOW_LOOKUP_OFFSET: f32 = 64.0;
/// 地形 `[CTerrain+0x970]` 迷雾查色使能位 9（`0x200`）。
pub const TERRAIN_FLAG_FOW_ENABLE: u32 = 0x200;
/// 角点记录 `+0x0c` 边界位掩码（`test byte ptr [corner+0xc], 0xc0`）。
pub const CORNER_BOUNDARY_MASK: u32 = 0xc0;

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
    /// 由生效的 `UI\MiscData.txt` 读取两种掩码模式的颜色。缺键或缺序号的通道为 0
    /// （E-0300 `FUN_6f701fb0` 出参初值）。
    pub fn from_miscdata(bytes: &[u8]) -> Self {
        let doc = profile::parse(bytes);
        let section = doc.section("FogOfWar");
        let color = |key| {
            Self::pack(std::array::from_fn(|index| {
                section
                    .and_then(|section| section.value(key, index))
                    .map_or(0, |value| profile::int_value(value) as u32)
            }))
        };
        Self {
            fogged_terrain: color("FoggedTerrain"),
            boundary_terrain: color("BoundaryTerrain"),
            fogged_boundary_terrain: color("FoggedBoundaryTerrain"),
            fogged_object: color("FoggedObject"),
            boundary_object: color("BoundaryObject"),
            fogged_boundary_object: color("FoggedBoundaryObject"),
            dark_masked_terrain: color("DarkMaskedTerrain"),
            dark_masked_object: color("DarkMaskedObject"),
            black_masked_terrain: color("BlackMaskedTerrain"),
            black_masked_object: color("BlackMaskedObject"),
        }
    }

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

/// `FUN_6f7231a0` 单轴格换算（`0x6f7231aa..0x6f72325d` 逐指令转录）：
/// `v = (coord - origin) * 0.0078125 + 0.5`，取符号位 `sign = v.bits >> 31`（`shr ecx, 0x1f`
/// 非算术右移——保留原版负格折叠怪癖，E-0300 增补十五 §C4b/§F），经 `+65536.0f` 定点折返后
/// `(raw ^ sign) - sign` 符号扩展 16 位。
#[inline]
pub fn fow_axis_index(coord: f32, origin: f32) -> i32 {
    let v = (coord - origin) * 0.0078_125_f32 + 0.5_f32;
    let sign = (v.to_bits() >> 31) as i32;
    let abs_plus = v.abs() + 65_536.0_f32;
    let raw = ((abs_plus.to_bits() as i32) >> 7) & 0x7fff;
    let folded = (raw ^ sign).wrapping_sub(sign);
    (folded as u16) as i16 as i32
}

/// `FUN_6f725d90` 16bpp ARGB4444 → 32bpp `0xAARRGGBB` 逐半字节复制展开（`nibble * 0x11`；
/// E8：`0xA5C3 → 0xAA55CC33`）。
#[inline]
pub const fn expand_argb4444_to_argb8(w: u16) -> u32 {
    let a = (((w >> 12) & 0xf) as u32) * 0x11;
    let r = (((w >> 8) & 0xf) as u32) * 0x11;
    let g = (((w >> 4) & 0xf) as u32) * 0x11;
    let b = ((w & 0xf) as u32) * 0x11;
    (a << 24) | (r << 16) | (g << 8) | b
}

/// 逐顶点 FOW LUT 查色宿主输入（`FUN_6f725d90`→`FUN_6f725e80`→`FUN_6f7231a0`；
/// E-0300 增补十五 §C4b／E8）。
#[derive(Debug, Clone, PartialEq)]
pub struct FowLookupGrid {
    /// `+0xb4` 格列数。
    pub cols: u32,
    /// `+0xb8` 格行数。
    pub rows: u32,
    /// `+0xc8` 世界 x_min。
    pub x_min: f32,
    /// `+0xc4` 世界 y_min。
    pub y_min: f32,
    /// 角点记录 `+0x04` 低 18 位（`& 0x3ffff`，长 `(cols+1)*(rows+1)`；通常等于自身角点下标）。
    pub corner_word4: Vec<u32>,
    /// 角点记录 `+0x0c` 旗标字节（边界掩码 `0xc0`，长 `(cols+1)*(rows+1)`）。
    pub corner_flags: Vec<u32>,
    /// `[+0x9c4]` 每格 FOW 字节（长 `cols * rows`）。
    pub fog_grid: Vec<u8>,
    /// `[+0x970] & 0x200`（`FUN_6f742ac0` 迷雾查色位 9 开关）。
    pub fow_enabled: bool,
    /// `[+0x21e0] != 0`（边界位检查开关）。
    pub boundary_check_enabled: bool,
    /// `[+0x21e4]` 色深（32bpp 读表 2/3 `rgba`；16bpp 读表 2/3 `argb4` 并 nibble 展开）。
    pub depth: FogDepth,
    /// `[+0x9dc + 2*0x400]` 表 2（物体 32bpp）。
    pub table2_rgba: [u32; 256],
    /// `[+0x9dc + 3*0x400]` 表 3（边界物体 32bpp）。
    pub table3_rgba: [u32; 256],
    /// `[+0x19dc + 2*0x200]` 表 2（物体 16bpp ARGB4444）。
    pub table2_argb4: [u16; 256],
    /// `[+0x19dc + 3*0x200]` 表 3（边界物体 16bpp ARGB4444）。
    pub table3_argb4: [u16; 256],
}

impl FowLookupGrid {
    /// 由 [`FogLutSet`] 构建查色表（表 2/3 取 `masked_dark` 对应变体；角点 word4 预填恒等下标）。
    pub fn from_lut_set(
        cols: u32,
        rows: u32,
        x_min: f32,
        y_min: f32,
        luts: &FogLutSet,
        masked_dark: bool,
        depth: FogDepth,
    ) -> Self {
        let base = if masked_dark { 4 } else { 0 };
        let corners_n = (cols as usize + 1) * (rows as usize + 1);
        let cells_n = (cols as usize) * (rows as usize);
        Self {
            cols,
            rows,
            x_min,
            y_min,
            corner_word4: (0..corners_n as u32).collect(),
            corner_flags: vec![0; corners_n],
            fog_grid: vec![0; cells_n],
            fow_enabled: true,
            boundary_check_enabled: true,
            depth,
            table2_rgba: *luts.rgba(base + FogTable::Object.index() as usize),
            table3_rgba: *luts.rgba(base + FogTable::BoundaryObject.index() as usize),
            table2_argb4: *luts.argb4(base + FogTable::Object.index() as usize),
            table3_argb4: *luts.argb4(base + FogTable::BoundaryObject.index() as usize),
        }
    }

    /// `FUN_6f7231a0`：世界坐标 → `[corner+4] & 0x3ffff`；越界（无符号 `col > cols || row > rows`）返 `None`。
    pub fn corner_index(&self, pos: [f32; 3]) -> Option<u32> {
        let col = fow_axis_index(pos[0], self.x_min);
        let row = fow_axis_index(pos[1], self.y_min);
        if (col as u32) > self.cols || (row as u32) > self.rows {
            return None;
        }
        let idx = (row as usize) * (self.cols as usize + 1) + (col as usize);
        self.corner_word4.get(idx).map(|&w| w & 0x3ffff)
    }

    /// `FUN_6f725e80`：坐标双轴减 `64.0f` → `6f7231a0` → 边界位判定＋位 9 开关 → `(fog_byte, is_boundary)`。
    pub fn sample_cell(&self, pos: [f32; 3]) -> (u8, bool) {
        let shifted = [
            pos[0] - FOW_LOOKUP_OFFSET,
            pos[1] - FOW_LOOKUP_OFFSET,
            pos[2],
        ];
        let Some(corner_idx) = self.corner_index(shifted) else {
            return (0xff, false);
        };
        let stride = self.cols + 1;
        let row = corner_idx / stride;
        let col = corner_idx % stride;
        if col >= self.cols || row >= self.rows {
            return (0xff, false);
        }
        let is_boundary = self.boundary_check_enabled
            && self
                .corner_flags
                .get(corner_idx as usize)
                .is_some_and(|&f| (f & CORNER_BOUNDARY_MASK) != 0);
        if !self.fow_enabled && !is_boundary {
            return (0x00, is_boundary);
        }
        let cell = (row as usize) * (self.cols as usize) + (col as usize);
        let fog_byte = self.fog_grid.get(cell).copied().unwrap_or(0xff);
        (fog_byte, is_boundary)
    }

    /// `FUN_6f725d90`：查询逐顶点 FOW 颜色（`0xAARRGGBB`）；供 bit7 逐顶点色体 `ColorInputs::fog_at` 直连。
    pub fn vertex_color(&self, pos: [f32; 3]) -> u32 {
        fow_vertex_color(self, pos)
    }
}

/// `FUN_6f725d90` 自由函数入口：根据 `sample_cell` 选表 2/3 与 32bpp/16bpp LUT 返 `0xAARRGGBB`。
pub fn fow_vertex_color(grid: &FowLookupGrid, pos: [f32; 3]) -> u32 {
    let (fog_byte, is_boundary) = grid.sample_cell(pos);
    let idx = fog_byte as usize;
    match grid.depth {
        FogDepth::Rgba8 => {
            if is_boundary {
                grid.table3_rgba[idx]
            } else {
                grid.table2_rgba[idx]
            }
        }
        FogDepth::Argb4 => {
            let w = if is_boundary {
                grid.table3_argb4[idx]
            } else {
                grid.table2_argb4[idx]
            };
            expand_argb4444_to_argb8(w)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 地址锚与常量位型（摘要 B8／D ＋ E-0300 增补十五 §D.3 核修 `0x3e19_999a`）。
    #[test]
    fn anchors() {
        assert_eq!(FN_FOG_COLORS, 0x6f729fc0);
        assert_eq!(FN_COLOR_PACK, 0x6f701d50);
        assert_eq!(FN_LUT_BUILD, 0x6f71f040);
        assert_eq!(FN_LUT_RGBA, 0x6f71ef30);
        assert_eq!(FN_LUT_ARGB4, 0x6f71ede0);
        assert_eq!(FN_FOW_VERTEX_COLOR, 0x6f72_5d90);
        assert_eq!(FN_FOW_CELL_LOOKUP, 0x6f72_5e80);
        assert_eq!(FN_FOW_CORNER_INDEX, 0x6f72_31a0);
        assert_eq!(FN_FOW_BIT9_CHECK, 0x6f74_2ac0);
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
        // E-0300 增补十五 §D.3 核修：原版 0x6fa4d4d8 = 0x3e19999a (0.15f)，
        // 见 e0300-w44g-cliffskirt-probe.txt L1354/L9263/L9346（旧值 0x3e19_99a 漏 1 位）。
        assert_eq!(FOG_SCALE_16BPP.to_bits(), 0x3e19_999a);
        assert_eq!(FOG_SCALE_32BPP.to_bits(), 0x3fa0_0000);
    }

    /// E8 五景对拍（`FUN_6f725d90`→`6f725e80`→`6f7231a0`）。
    #[test]
    fn fow_vertex_color_e8_five_cases() {
        let luts = FogLutSet::build(&FogOfWarColors::MISCDATA_LOCAL, TABLE0_START_COLOR);
        let mut g = FowLookupGrid::from_lut_set(4, 4, 0.0, 0.0, &luts, false, FogDepth::Rgba8);
        g.corner_flags[1 * 5 + 2] = 0x40;
        g.fog_grid[1 * 4 + 1] = 0x80;
        g.fog_grid[1 * 4 + 2] = 0x40;
        g.table3_rgba[0x40] = 0xff20_2030;
        g.table2_argb4[0x80] = 0xa5c3;

        let c1 = fow_vertex_color(&g, [192.0, 192.0, 0.0]);
        let c2 = fow_vertex_color(&g, [320.0, 192.0, 0.0]);
        g.fow_enabled = false;
        let c3 = fow_vertex_color(&g, [192.0, 192.0, 0.0]);
        g.fow_enabled = true;
        g.depth = FogDepth::Argb4;
        let c4 = fow_vertex_color(&g, [192.0, 192.0, 0.0]);
        g.depth = FogDepth::Rgba8;
        let c5 = fow_vertex_color(&g, [9999.0, 9999.0, 0.0]);
        assert_eq!(
            (c1, c2, c3, c4, c5),
            (
                0xff40_4060,
                0xff20_2030,
                0xffff_ffff,
                0xaa55_cc33,
                0xff00_0000
            )
        );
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
