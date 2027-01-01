//! 阴影掩码贴图子系统（引擎类名 `ShadowTexture`／`ShadowPixel`）的数据面——每块 16×16 掩码贴图的
//! 记录／创建／填充／标脏与 GL 上传参数（E-0300 增补九 B2／B5／B7 消费·w44⑧ W9 写码窗；零新 REA job）。
//! 色源与四表 LUT 见 [`crate::render::terrain_fog_lut`]。各式以 `evidence/parsers/e0300-w44g-models.py`
//! 的可执行式为准（增补九 K8）。
//!
//! # 证据契约（判读 asm＋真实字节执行对拍；摘要 `evidence/summaries/e0300-w44g-cliffskirt-probe.txt` B2／B5／B7／D／I2）
//!
//! | 体 | 式 | 本层转录 |
//! |---|---|---|
//! | `FUN_6f72abd0` 记录与创建 | `ctx+0x298=1`→`FUN_6f7217b0` 拆旧→记录数组 `ctx+0x288` **每次调用全量重建**（计数＝块数）→逐块 `rec{+0 col=块+0x30,+4 row=块+0x34,+8 纹理对象,+0xc ctx}`、块 `+0x78=rec`、`FUN_6f0e37e0(16,16,(格式=设置≠0, 旗标 1\|((设置&1)<<5), rec, 0x6f743e80, &rec+8))`→`ctx+0x298=0` | [`MaskSet::rebuild`] |
//! | 创建期上传 | `FUN_6f0e37e0`→设备虚槽 42（GL `FUN_6f0ebab0`：`FUN_6f0e6980` 构造＋登记设备纹理表→槽 14 视口面积门→槽 0 上传）；`ctx+0x298≠0` 使填充体早退 ⇒ **上传暂存区既有内容**（首次为零）；纹理对象 `FUN_6f0e45d0`（0x38 字节）`{需渲旗=1, 脏矩形 0, 宽, 高, 格式, 旗标, 上下文, 回调, …}` | [`MaskSet::rebuild`]·[`MaskTexture`] |
//! | `0x6f743e80` 回调 | stage≠1 即返；1→`FUN_6f727210(ctx,rec,&H,&W)` | [`fill_mask`] |
//! | `FUN_6f727210` 填充 | `texel(x,y)=LUT[B(x,y)+0x100·(ctx+0x21e0≠0 ∧ (A(x,y)&0x10))]`；`A`＝全局 ShadowPixel 字节网格（行距 `4·ctx[0xb4]`）、`B`＝脏窗字节数组（行距 `ctx[0x264]−ctx[0x25c]`、原点 `(ctx[0x25c],ctx[0x258])`）；设置≠0 取 `ctx+0x19dc` 的 u16，否则 `ctx+0x9dc` 的 dword；`ctx+0x298≠0` 早退（仍写行字节 0x20／0x40） | [`fill_mask`] |
//! | 标脏 | `FUN_6f7424c0`：`FUN_6f0e38a0(对象,0,(0,0,0))`→`FUN_6f0e6bc0`（置需渲旗；空矩形⇒整幅 `(0,0,宽,高)`，否则与累积脏矩形取并集）⇒ **块级恒整幅**；`FUN_6f7424e0(块)`、`FUN_6f73ede0(ctx)`（全部块；`ctx+0x21e0` 变更时 `FUN_6f73d8b0`）；`FUN_6f742500(ctx,(x0,y0,x1,y1))`：`_sar16` 界、列 `c0..c1−1`×行 `r0..r1−1` 逐块、块下标 `c·(ctx[0xb4]>>2)+r` | [`dirty_record`]·[`tex_dirty_union`]·[`MaskSet::mark_block`]·[`dirty_blocks_for_rect`] |
//! | `FUN_6f0eb600` GL 上传 | `MAG[flags&3]`、`MIN[flags&3]`；wrap 随扩展位 `[0x6fbc5e94]` 与 bit2／bit3；层数 `1+floor(log2(max(w,h)))`、起始层 `min(层数−1,[dev+0xd4])`、bit4⇒仅起始层；首层尺寸 `w>>base`／`h>>base` 不钳 1；内部格式＝`flags&0x20?格式:0` 经 `IFMT`（能力位门下选择子 0→`GL_RGBA`）；行变换 `FUN_6f0eb9b0` | [`tex_upload_params`]·[`row_convert_rgba8`]·[`row_convert_argb4`] |
//!
//! 掩码贴图的 GL 读数（I2「迷雾贴图创建」）：16×16；旗标 `0x01`（32bpp）／`0x21`（16bpp）⇒ LINEAR／LINEAR、
//! S/T `GL_CLAMP(0x2900)`（无扩展）／`CLAMP_TO_EDGE(0x812f)`、单层；`GL_RGBA`／`UNSIGNED_BYTE`；内部格式
//! 32bpp＝`0x1908`、16bpp＝`0x8056`。`[dev+0xd4]`＝偏好 `miplevel`（设置 id 0x09，E-0127）。
//!
//! # 边界（如实）
//!
//! - **只落数据面**：投影 pass 与回退绘制所用设备状态（混合方程与函数、纹理环境、深度测试／写入、
//!   `FUN_6f0e3710` 辅助纹理级含义）未取证（增补九 I2）——决定掩码贴图在帧内是迷雾叠加还是阴影着色，
//!   **呈现阻塞**，不入合成帧。
//! - 未建模：脏后重传路径（标脏只置旗与矩形；上传由纹理对象槽 14→槽 0 在设备态重载体内执行，I7）、
//!   脏窗字节数组 `ctx+0x280` 的生产（I6）、回退对象 0xa0 槽注册方（I5）、暂存数组的容量增长
//!   （`FUN_6f0d6b50`／`6f0de110`／`6f0e05d0`，只影响行字节数的上游条件）。
//! - 像素矩形→块集对逆序／越界矩形按同一式产出下标（引擎不防护）；下标越出记录数组＝无记录不标。
//! - 脏窗／网格字节下标越界＝引擎 32 位直读的越界读——本层结构化拒（[`FillError`]）。

use std::fmt;

use crate::render::terrain_fog_lut::{FogDepth, CORNER_BOUNDARY_MASK};

mod structure_shadow;
mod visibility;
pub use structure_shadow::StructureShadow;
pub(crate) use structure_shadow::WorldStructureShadows;

pub(super) const SHADOW_PIXELS_PER_CELL: usize = 4;
const BOUNDARY_BIT: u8 = 0x10;

fn encode_shadow_pixel(low_bits: u8) -> u8 {
    let count = (low_bits & 1) + ((low_bits >> 1) & 7);
    let intensity = if count == 0 {
        0
    } else {
        ((u16::from(count) + 2) << 5).min(0xf0) as u8 & 0xe0
    };
    low_bits & 0x1f | intensity
}

/// 地图装载后的 ShadowPixel 网格（E-0298，`ctx+0x240`）。
#[derive(Debug, Clone)]
pub struct MapShadowPixels {
    width: usize,
    height: usize,
    bytes: Vec<u8>,
    loaded: bool,
}

impl MapShadowPixels {
    /// `FUN_6f72f340` 的装载效果。角点行距使用 W3E 宽度，网格行距使用格宽的四倍。
    pub(crate) fn from_shd(
        corner_width: u32,
        corner_height: u32,
        shd: Option<&[u8]>,
        mut corner_flags: impl FnMut(usize) -> u16,
    ) -> Self {
        let cell_width = corner_width.saturating_sub(1) as usize;
        let cell_height = corner_height.saturating_sub(1) as usize;
        let width = cell_width * SHADOW_PIXELS_PER_CELL;
        let height = cell_height * SHADOW_PIXELS_PER_CELL;
        let mut bytes = vec![0; width * height];
        let Some(shd) = shd.filter(|shd| shd.len() == bytes.len()) else {
            return Self {
                width,
                height,
                bytes,
                loaded: false,
            };
        };
        for (pixel, &raw) in bytes.iter_mut().zip(shd) {
            *pixel = encode_shadow_pixel(u8::from(raw != 0));
        }

        // FUN_6f742280 的全图分支。该格外的一像素裙边只延伸到图内邻格。
        for row in 0..cell_height {
            for col in 0..cell_width {
                let index = row * corner_width as usize + col;
                if u32::from(corner_flags(index)) & CORNER_BOUNDARY_MASK == 0 {
                    continue;
                }
                let x = col * SHADOW_PIXELS_PER_CELL;
                let y = row * SHADOW_PIXELS_PER_CELL;
                let x0 = x.saturating_sub(1);
                let y0 = y.saturating_sub(1);
                let x1 = (x + SHADOW_PIXELS_PER_CELL + 1).min(width);
                let y1 = (y + SHADOW_PIXELS_PER_CELL + 1).min(height);
                for y in y0..y1 {
                    for pixel in &mut bytes[y * width + x0..y * width + x1] {
                        *pixel |= BOUNDARY_BIT;
                    }
                }
            }
        }
        Self {
            width,
            height,
            bytes,
            loaded: true,
        }
    }

    /// 样点尺寸（宽、高）。
    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// 全局影字节，按行排列。
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// 地图的影档存在且尺寸匹配。
    pub fn loaded(&self) -> bool {
        self.loaded
    }

    /// E-0300 `FUN_6f71e670` 与 `FUN_6f715ae0`，合成完整活动窗并羽化其块边界。
    /// 矩形为 `[x0, y0, x1, y1]`（半开），输入与输出均按行排列。
    pub fn compose_window(&self, rect: [usize; 4], active: &[u8]) -> Option<Vec<u8>> {
        let [x0, y0, _, _] = rect;
        let (width, height) = self.window_size(rect)?;
        if active.len() != width * height {
            return None;
        }
        let mut combined = active.to_vec();
        for (y, row) in combined.chunks_exact_mut(width).enumerate() {
            let start = (y0 + y) * self.width + x0;
            for (dst, &global) in row.iter_mut().zip(&self.bytes[start..start + width]) {
                *dst = dst.saturating_add(global);
            }
        }

        let average = |a: u8, b: u8| ((u16::from(a) + u16::from(b)) >> 1) as u8;
        for y in (16..height).step_by(16) {
            let (lower, upper) = combined.split_at_mut(y * width);
            let row_below = &mut lower[(y - 1) * width..];
            let row_above = &mut upper[..width];
            for (a, b) in row_below.iter_mut().zip(row_above) {
                let m = average(*a, *b);
                *a = m;
                *b = m;
            }
        }
        for row in combined.chunks_exact_mut(width) {
            for x in (16..width).step_by(16) {
                let m = average(row[x - 1], row[x]);
                row[x - 1] = m;
                row[x] = m;
            }
        }
        Some(combined)
    }

    fn window_size(&self, [x0, y0, x1, y1]: [usize; 4]) -> Option<(usize, usize)> {
        (x0 < x1 && y0 < y1 && x1 <= self.width && y1 <= self.height).then(|| (x1 - x0, y1 - y0))
    }
}

#[cfg(test)]
mod compose_tests {
    use super::*;

    #[test]
    fn composes_and_feathers_a_non_square_window_in_fill_mask_order() {
        const MAP_WIDTH: usize = 40;
        const WINDOW_WIDTH: usize = 32;
        let mut shd = vec![0; MAP_WIDTH * 40];
        shd[18 * MAP_WIDTH + 18] = 1;
        let grid = MapShadowPixels::from_shd(11, 11, Some(&shd), |_| 0);
        let mut active = vec![0; WINDOW_WIDTH * 20];
        active[6 * WINDOW_WIDTH + 14] = 200;
        active[15 * WINDOW_WIDTH + 16] = 1;
        active[16 * WINDOW_WIDTH + 15] = 2;
        active[16 * WINDOW_WIDTH + 16] = 5;

        let rect = [4, 12, 36, 32];
        assert!(grid.compose_window([16, 12, 48, 32], &active).is_none());
        assert!(grid.compose_window(rect, &active[..16]).is_none());
        let window = grid.compose_window(rect, &active).unwrap();
        assert_eq!(window[6 * WINDOW_WIDTH + 14], 255);
        for y in [15, 16] {
            assert_eq!(
                &window[y * WINDOW_WIDTH + 15..y * WINDOW_WIDTH + 17],
                &[2, 2]
            );
        }
        let lut: Vec<u32> = (0..512).collect();
        let result = fill_mask(
            FogDepth::Rgba8,
            &lut,
            &[0; 512],
            grid.bytes(),
            &window,
            10,
            (4, 12, 36, 32),
            (1, 1),
            false,
            false,
        )
        .unwrap();
        let pixels = result.pixels.unwrap();
        let at = |x: usize, y: usize| pixels[(y * 16 + x) * 4];
        assert_eq!(at(2, 2), 255);
        assert_eq!(at(3, 11), 2);
    }
}

// ── 地址与静态表锚 ──

/// `FUN_6f72abd0`（ShadowTexture 数组构建）。
pub const FN_MASK_SET_BUILD: u32 = 0x6f72_abd0;
/// `FUN_6f7217b0`（ShadowTexture 数组拆卸：延迟释放纹理对象）。
pub const FN_MASK_SET_TEARDOWN: u32 = 0x6f72_17b0;
/// `0x6f743e80`（纹理回调：stage 1→`FUN_6f727210`）。
pub const FN_TEXTURE_CALLBACK: u32 = 0x6f74_3e80;
/// `FUN_6f727210`（掩码填充体）。
pub const FN_MASK_FILL: u32 = 0x6f72_7210;
/// `FUN_6f7424c0`（记录标脏）。
pub const FN_DIRTY_RECORD: u32 = 0x6f74_24c0;
/// `FUN_6f7424e0`（块标脏）。
pub const FN_DIRTY_BLOCK: u32 = 0x6f74_24e0;
/// `FUN_6f73ede0`（全部块标脏）。
pub const FN_DIRTY_ALL: u32 = 0x6f73_ede0;
/// `FUN_6f742500`（脏矩形→块集逐块标脏）。
pub const FN_DIRTY_RECT: u32 = 0x6f74_2500;
/// `FUN_6f0e6bc0`（纹理对象脏矩形并集＋需渲旗）。
pub const FN_TEX_DIRTY_UNION: u32 = 0x6f0e_6bc0;
/// `FUN_6f0eb600`（GL 槽 0：上传）。
pub const FN_TEX_UPLOAD: u32 = 0x6f0e_b600;
/// `FUN_6f0e5580`（上传尾：清需渲旗／脏矩形，`ctx+0x6c` 重传计数 +1）。
pub const FN_TEX_RETRANSFER_CLEAR: u32 = 0x6f0e_5580;
/// `FUN_6f0eb9b0`（GL 行变换）。
pub const FN_ROW_CONVERT: u32 = 0x6f0e_b9b0;
/// `FUN_6f0e45d0`（纹理对象构造）。
pub const FN_TEXTURE_CTOR: u32 = 0x6f0e_45d0;
/// `FUN_6f0e37e0`（创建纹理：ECX=宽, EDX=高, (格式, 旗标, 上下文, 回调, &出参)→设备 vt+0xa8）。
pub const FN_CREATE_TEXTURE: u32 = 0x6f0e_37e0;

/// 掩码贴图边长（texel）。
pub const MASK_SIZE: u32 = 16;
/// `ShadowTexture` 记录步长（字节）。
pub const MASK_STRIDE_RECORD: usize = 0x10;
/// 纹理对象大小（`FUN_6f0e45d0`，字节）。
pub const TEXTURE_OBJECT_BYTES: usize = 0x38;
/// GL 采样参数表 MAG `@0x6f95fa30`（下标 `flags&3`）。
pub const MAG_TABLE: [u32; 4] = [0x2600, 0x2601, 0x2601, 0x2601];
/// GL 采样参数表 MIN `@0x6f95fa20`（下标 `flags&3`）。
pub const MIN_TABLE: [u32; 4] = [0x2600, 0x2601, 0x2701, 0x2703];
/// GL 内部格式表 `@0x6f95fa40`（下标＝选择子 `flags&0x20 ? 格式 : 0`）。
pub const IFMT_TABLE: [u32; 4] = [0x8058, 0x8056, 0x8057, 0x8050];
/// `GL_NEAREST`。
pub const GL_NEAREST: u32 = 0x2600;
/// `GL_LINEAR`。
pub const GL_LINEAR: u32 = 0x2601;
/// `GL_CLAMP`。
pub const GL_CLAMP: u32 = 0x2900;
/// `GL_REPEAT`。
pub const GL_REPEAT: u32 = 0x2901;
/// `GL_CLAMP_TO_EDGE`。
pub const GL_CLAMP_TO_EDGE: u32 = 0x812f;
/// `GL_RGBA`。
pub const GL_RGBA: u32 = 0x1908;
/// `GL_UNSIGNED_BYTE`。
pub const GL_UNSIGNED_BYTE: u32 = 0x1401;
/// `FUN_6f72f180`（ShadowTexture 创建站宿主之一；2 个调用站，宿主 `FUN_6f76e960`）。
pub const FN_MASK_HOST_INIT: u32 = 0x6f72_f180;
/// `FUN_6f73d850`（`ctx+0x21e4` 色深设置→LUT 与 ShadowTexture 重建）。
pub const FN_DEPTH_SETTING: u32 = 0x6f73_d850;
/// `FUN_6f73d8b0`（`ctx+0x21e0` 边界旗变更→全部块标脏）。
pub const FN_BOUNDARY_SETTING: u32 = 0x6f73_d8b0;
/// 两链有静态引用的创建站 `(宿主, 调用站)`：`FUN_6f72f180@0x6f72f1be`、`FUN_6f73d850@0x6f73d877`
///（宿主 `FUN_6f76f240`←设置分派＝偏好 `texquality`〔id 0x08〕：`v==0` ⇒ 16bpp）。
pub const MASK_CREATE_SITES: [(u32, u32); 2] = [
    (FN_MASK_HOST_INIT, 0x6f72_f1be),
    (FN_DEPTH_SETTING, 0x6f73_d877),
];
/// 另两处创建站 `(宿主, 调用站, 宿主的调用方)`——两通道零引用（增补九 I8，未排除运行期计算的引用），
/// **登记不落**：`FUN_6f729260@0x6f72967b`（地图装载后初始化，内含 `ctx+0x970|=8`；调用方未知＝0）、
/// `FUN_6f7395c0@0x6f739760`（宿主 `FUN_6f738ed0`）。
pub const MASK_CREATE_SITES_UNREFERENCED: [(u32, u32, u32); 2] = [
    (0x6f72_9260, 0x6f72_967b, 0),
    (0x6f73_95c0, 0x6f73_9760, 0x6f73_8ed0),
];

// ── 掩码贴图对象与记录 ──

/// 纹理对象（`FUN_6f0e45d0`，0x38 字节）的带消费域。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaskTexture {
    /// `+0` 需渲旗。
    pub needs_render: bool,
    /// `+4..+0x10` 脏矩形（空＝`None`）。
    pub dirty: Option<[i32; 4]>,
    /// `+0x14` 宽。
    pub width: u32,
    /// `+0x18` 高。
    pub height: u32,
    /// `+0x1c` 格式（＝设置≠0）。
    pub format: u32,
    /// `+0x20` 旗标（`1|((设置&1)<<5)`；未初始化局部的 ≥6 位不为本体消费）。
    pub flags: u32,
    /// `+0x28` 回调。
    pub callback: u32,
    /// 创建期上传的是空白（暂存区为零）——首次创建为真；其后重建沿暂存区既有内容。
    pub created_blank: bool,
}

/// 懒重传交付物（`FUN_6f0eb600` 的选择面）：`rect=None` 走整幅 `glTexImage2D`（创建期脏矩形域为
/// 空）；`Some` 走 `glTexSubImage2D` 子矩形（块级标脏恒为整幅 `(0,0,16,16)`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaskUpload {
    /// 脏矩形。
    pub rect: Option<[i32; 4]>,
}

impl MaskUpload {
    /// 是否整幅上传（`glTexImage2D`）。
    pub fn is_full(&self) -> bool {
        self.rect.is_none()
    }
}

/// `ShadowTexture` 记录 `{+0 col, +4 row, +8 纹理对象, +0xc ctx}`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaskRecord {
    /// 块列（`块+0x30`）。
    pub col: u32,
    /// 块行（`块+0x34`）。
    pub row: u32,
    /// 纹理对象。
    pub texture: MaskTexture,
}

/// ShadowTexture 记录数组（`ctx+0x288` 宿主）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaskSet {
    /// 记录（序＝块表序）。
    pub records: Vec<MaskRecord>,
    /// 构建旗 `ctx+0x298`。
    pub building: bool,
    /// 暂存区是否仍为零（首次非创建期填充前）。
    staging_zero: bool,
    /// 最近一次重建的块表（`ctx+0x104` 块数 `ctx+0x100`）。
    blocks: Vec<(u32, u32)>,
    /// `ctx+0x21e4` 色深设置（0＝32bpp；≠0＝16bpp）。
    pub depth_setting: u32,
    /// `ctx+0x6c` 重传计数（`FUN_6f0e5580` 每次 +1）。
    pub uploads: u32,
}

impl Default for MaskSet {
    fn default() -> Self {
        Self::new()
    }
}

impl MaskSet {
    /// 空集。
    pub fn new() -> Self {
        Self {
            records: Vec::new(),
            building: false,
            staging_zero: true,
            blocks: Vec::new(),
            depth_setting: 0,
            uploads: 0,
        }
    }

    /// 记录数。
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// 空判定。
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// `FUN_6f72abd0(ctx)`：`ctx+0x298=1`→拆卸（`FUN_6f7217b0`：逐记录释放纹理对象入设备延迟释放
    /// 队列、清 `块+0x78`、释放记录数组）→记录数组**全量重建**（计数＝块数）→逐块
    /// `{col,row,纹理对象,ctx}`＋`FUN_6f0e37e0(16,16,(格式, 旗标, 记录, 0x6f743e80))`→`ctx+0x298=0`。
    /// 创建期经设备槽 42 构造→登记→槽 14 视口门→槽 0 上传：填充体因构建旗早退，上传的是暂存区
    /// 既有内容（首次为零），尾清需渲旗。`depth_setting`＝`ctx+0x21e4`。
    pub fn rebuild(&mut self, blocks: &[(u32, u32)], depth_setting: u32) {
        self.building = true;
        self.depth_setting = depth_setting;
        self.blocks.clear();
        self.blocks.extend_from_slice(blocks);
        self.records.clear();
        let depth = FogDepth::from_setting(depth_setting);
        for &(col, row) in blocks {
            self.records.push(MaskRecord {
                col,
                row,
                texture: MaskTexture {
                    needs_render: false,
                    dirty: None,
                    width: MASK_SIZE,
                    height: MASK_SIZE,
                    format: u32::from(depth_setting != 0),
                    flags: depth.texture_flags(),
                    callback: FN_TEXTURE_CALLBACK,
                    created_blank: self.staging_zero,
                },
            });
        }
        self.building = false;
    }

    /// `FUN_6f73d850(ctx,(v))`：`ctx+0x21e4` 不同才写；值变更时重建 LUT（`FUN_6f729fc0`——两色深
    /// 的表已在 [`FogLutSet`] 内，无须重算）并在块数 `ctx+0x28c>0` 时重建 ShadowTexture
    /// （`FUN_6f72abd0`）。返回是否变更。
    pub fn set_depth_setting(&mut self, setting: u32) -> bool {
        if self.depth_setting == setting {
            return false;
        }
        self.depth_setting = setting;
        if !self.records.is_empty() {
            let blocks = self.blocks.clone();
            self.rebuild(&blocks, setting);
        }
        true
    }

    /// `FUN_6f73d8b0(ctx,(v))`：`ctx+0x21e0`（边界旗）不同才写并全部块标脏（`FUN_6f73ede0`）。
    /// 返回是否变更。
    pub fn set_boundary_flag(&mut self, current: &mut i32, new: i32) -> bool {
        if *current == new {
            return false;
        }
        *current = new;
        self.mark_all();
        true
    }

    /// 记一次非创建期填充后的暂存区状态（此后重建上传的是既有内容而非空白）。
    pub fn note_staging_filled(&mut self) {
        self.staging_zero = false;
    }

    /// 懒重传（增补十 D）：下次绑定走 `FUN_6f0eb600`——`texobj+0` 需渲旗=0 早退；否则交付脏矩形
    /// （`None`＝整幅 `glTexImage2D`，`Some`＝`glTexSubImage2D`），尾 `FUN_6f0e5580` 清旗／矩形并
    /// 令 `ctx+0x6c` 计数 +1。越界＝无记录，`None`。
    pub fn upload(&mut self, block: usize) -> Option<MaskUpload> {
        let rec = self.records.get_mut(block)?;
        if !rec.texture.needs_render {
            return None;
        }
        let rect = rec.texture.dirty;
        rec.texture.needs_render = false;
        rec.texture.dirty = None;
        self.uploads += 1;
        Some(MaskUpload { rect })
    }

    /// `FUN_6f7424e0(块)`：`[块+0x78]`→`FUN_6f7424c0`（下标越出记录数组＝无记录，不标）。
    pub fn mark_block(&mut self, block: usize) {
        if let Some(rec) = self.records.get_mut(block) {
            dirty_record(&mut rec.texture);
        }
    }

    /// `FUN_6f73ede0(ctx)`：全部块标脏（`ctx+0x21e0` 变更时，`FUN_6f73d8b0`）。
    pub fn mark_all(&mut self) {
        for rec in &mut self.records {
            dirty_record(&mut rec.texture);
        }
    }

    /// `FUN_6f742500(ctx,(x0,y0,x1,y1))`：像素矩形→块集逐块标脏；返回标脏块下标序。记录数为 0 即返。
    /// 下标越出记录数组（含负值）＝无记录，不标。
    pub fn mark_rect(&mut self, rect: [i32; 4], width_cells: u32) -> Vec<i32> {
        if self.records.is_empty() {
            return Vec::new();
        }
        let hit = dirty_blocks_for_rect(rect, width_cells);
        for b in &hit {
            if let Ok(b) = usize::try_from(*b) {
                self.mark_block(b);
            }
        }
        hit
    }
}

/// `FUN_6f7424c0(记录)`：`FUN_6f0e38a0(对象, 0, (0,0,0))`→`FUN_6f0e6bc0`——矩形 `(0,0,0,0)` 为空 ⇒
/// 整幅 `(0,0,宽,高)`＋需渲旗。**块级标脏恒为整幅**。
pub fn dirty_record(texture: &mut MaskTexture) {
    let state = tex_dirty_union(
        tex_state(texture.dirty),
        Some([0, 0, 0, 0]),
        (texture.width as i32, texture.height as i32),
    );
    texture.dirty = Some([state[1], state[2], state[3], state[4]]);
    texture.needs_render = state[0] != 0;
}

fn tex_state(dirty: Option<[i32; 4]>) -> [i32; 5] {
    match dirty {
        Some([x0, y0, x1, y1]) => [1, x0, y0, x1, y1],
        None => [0, 0, 0, 0, 0],
    }
}

/// `FUN_6f0e6bc0`：置需渲旗；矩形非空（`a<c ∧ b<d`）⇒ 与累积脏矩形取并集，否则整幅 `(0,0,宽,高)`。
/// `state`＝`(需渲旗, x0, y0, x1, y1)`。
pub fn tex_dirty_union(state: [i32; 5], rect: Option<[i32; 4]>, size: (i32, i32)) -> [i32; 5] {
    match rect {
        Some([a, b, c, d]) if a < c && b < d => [
            1,
            a.min(state[1]),
            b.min(state[2]),
            c.max(state[3]),
            d.max(state[4]),
        ],
        _ => [1, 0, 0, size.0, size.1],
    }
}

/// `_sar16(v)`：编译器对有符号数 `>>4` 的惯用式 `(v+(v<0?15:0))>>4`（向零取整到 16 的倍数）。
fn sar16(v: i32) -> i32 {
    v.wrapping_add(if v < 0 { 15 } else { 0 }) >> 4
}

/// `FUN_6f742500`：`c0=_sar16(x0)`、`r0=_sar16(y0)`、`c1=_sar16(x1+15)`、`r1=_sar16(y1+15)`；列
/// `c0..c1−1`（外环）×行 `r0..r1−1`（内环）逐块，块指针＝`ctx[0x104]+(c·(ctx[0xb4]>>2)+r)·0x94`——
/// 32 位有符号乘加（`imul`），返回其中的块下标 `c·bw+r`（`i32` 回绕；可为负）。逆序／越界矩形按
/// 同一式产出下标（引擎不防护）。
pub fn dirty_blocks_for_rect(rect: [i32; 4], width_cells: u32) -> Vec<i32> {
    let (x0, y0, x1, y1) = (rect[0], rect[1], rect[2], rect[3]);
    let (c0, r0, c1, r1) = (
        sar16(x0),
        sar16(y0),
        sar16(x1.wrapping_add(15)),
        sar16(y1.wrapping_add(15)),
    );
    let bw = (width_cells >> 2) as i32;
    let mut out = Vec::new();
    for c in c0..c1 {
        for r in r0..r1 {
            out.push(c.wrapping_mul(bw).wrapping_add(r));
        }
    }
    out
}

// ── 填充体 FUN_6f727210 ──

/// 填充结果（回调 `0x6f743e80` stage 1 的出参 `*W`／`*H`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FillResult {
    /// 行字节数（32bpp 0x40／16bpp 0x20；构建期早退照写）。
    pub row_bytes: u32,
    /// 暂存区像素（16×16 项，行主序）；构建期早退＝`None`（暂存区不动）。
    pub pixels: Option<Vec<u8>>,
}

impl FillResult {
    /// 创建期上传内容：暂存区为 reserve 后的零（全零 1024B／512B）。
    pub fn blank_pixels(depth: FogDepth) -> Vec<u8> {
        vec![0; 256 * depth.entry_bytes()]
    }
}

/// 填充失败面（引擎按 32 位下标直读——越界＝引擎越界读，本层结构化拒）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FillError {
    /// LUT 项数不足 0x200（表 0∥表 1）。
    LutTooShort { rgba: usize, argb4: usize },
    /// 全局 ShadowPixel 网格字节越界。
    GridIndex {
        x: u32,
        y: u32,
        index: i64,
        len: usize,
    },
    /// 脏窗字节数组越界。
    WindowIndex {
        x: u32,
        y: u32,
        index: i64,
        len: usize,
    },
}

impl fmt::Display for FillError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LutTooShort { rgba, argb4 } => {
                write!(f, "LUT 项数 rgba={rgba} argb4={argb4} < 0x200")
            }
            Self::GridIndex { x, y, index, len } => {
                write!(
                    f,
                    "ShadowPixel 网格 ({x},{y}) 下标 {index} 越界（长度 {len}）"
                )
            }
            Self::WindowIndex { x, y, index, len } => {
                write!(f, "脏窗字节数组 ({x},{y}) 下标 {index} 越界（长度 {len}）")
            }
        }
    }
}

impl std::error::Error for FillError {}

/// `FUN_6f727210`（回调 stage 1）：16×16 `texel(x,y)=LUT[B(x,y)+0x100·(ctx+0x21e0≠0 ∧ (A(x,y)&0x10))]`。
/// `A`＝全局 ShadowPixel 字节网格（行距 `4·width_cells`）、`B`＝脏窗字节数组（行距 `wx1−wx0`、
/// 原点 `(wx0,wy0)`＝`(ctx[0x25c],ctx[0x258])`）；`lut_rgba`＝`ctx+0x9dc` 的 512 个 dword、
/// `lut_argb4`＝`ctx+0x19dc` 的 512 个 u16（+0x100 项＝表 1）。`boundary`＝`ctx+0x21e0≠0`；
/// `building`＝`ctx+0x298≠0`（只报行字节、不填）。
#[allow(clippy::too_many_arguments)]
pub fn fill_mask(
    depth: FogDepth,
    lut_rgba: &[u32],
    lut_argb4: &[u16],
    grid: &[u8],
    dirty_window: &[u8],
    width_cells: u32,
    window: (i32, i32, i32, i32),
    block: (u32, u32),
    boundary: bool,
    building: bool,
) -> Result<FillResult, FillError> {
    if lut_rgba.len() < 0x200 || lut_argb4.len() < 0x200 {
        return Err(FillError::LutTooShort {
            rgba: lut_rgba.len(),
            argb4: lut_argb4.len(),
        });
    }
    let row_bytes = depth.row_bytes();
    if building {
        return Ok(FillResult {
            row_bytes,
            pixels: None,
        });
    }
    let (wx0, wy0, wx1, _wy1) = (
        i64::from(window.0),
        i64::from(window.1),
        i64::from(window.2),
        i64::from(window.3),
    );
    let pitch = wx1 - wx0;
    let (col, row) = (i64::from(block.0), i64::from(block.1));
    let pitch_a = i64::from(width_cells) * 4;
    let mut out = Vec::with_capacity(256 * depth.entry_bytes());
    for y in 0..16i64 {
        for x in 0..16i64 {
            let ia = (row * 16 + y) * pitch_a + col * 16 + x;
            let ib = (row * 16 + y - wy0) * pitch - wx0 + col * 16 + x;
            let a = *grid.get(ia as usize).ok_or(FillError::GridIndex {
                x: x as u32,
                y: y as u32,
                index: ia,
                len: grid.len(),
            })?;
            let b = *dirty_window
                .get(ib as usize)
                .ok_or(FillError::WindowIndex {
                    x: x as u32,
                    y: y as u32,
                    index: ib,
                    len: dirty_window.len(),
                })?;
            let k = usize::from(b) + usize::from(boundary && (a & 0x10 != 0)) * 0x100;
            match depth {
                FogDepth::Rgba8 => out.extend_from_slice(&lut_rgba[k].to_le_bytes()),
                FogDepth::Argb4 => out.extend_from_slice(&lut_argb4[k].to_le_bytes()),
            }
        }
    }
    Ok(FillResult {
        row_bytes,
        pixels: Some(out),
    })
}

// ── GL 上传参数 FUN_6f0eb600 ──

/// 一个上传层（`glTexImage2D` 一次）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TexLevel {
    /// GL 层号（相对起始层）。
    pub level: u32,
    /// 内部格式。
    pub internal: u32,
    /// 宽（起始层不钳 1）。
    pub width: u32,
    /// 高（起始层不钳 1）。
    pub height: u32,
}

/// `FUN_6f0eb600` 的采样参数与层链。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TexUploadParams {
    /// `GL_TEXTURE_MAG_FILTER`＝`MAG[flags&3]`。
    pub mag: u32,
    /// `GL_TEXTURE_MIN_FILTER`＝`MIN[flags&3]`。
    pub min: u32,
    /// `GL_TEXTURE_WRAP_S`。
    pub wrap_s: u32,
    /// `GL_TEXTURE_WRAP_T`。
    pub wrap_t: u32,
    /// 层链（起始层起）。
    pub levels: Vec<TexLevel>,
    /// 逐层 `GL_UNPACK_ROW_LENGTH`（像素）＝行字节数 `>>2`（32bpp）／`>>1`（16bpp 源）。
    pub row_length: Vec<u32>,
}

/// 上传参数失败面（引擎读表越界／`bsr 0`——结构化拒）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TexParamError {
    /// 宽或高为 0（层数式 `1+floor(log2(max(w,h)))` 无定义）。
    EmptyDims,
    /// 内部格式选择子超出 4 项表。
    SelectorOutOfRange { selector: u32 },
}

impl fmt::Display for TexParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDims => write!(f, "纹理宽或高为 0"),
            Self::SelectorOutOfRange { selector } => {
                write!(f, "内部格式选择子 {selector} 越出 4 项表")
            }
        }
    }
}

impl std::error::Error for TexParamError {}

/// `FUN_6f0eb600(obj)` 的参数面（E-0112 在库面的逐位细化）：
/// `MAG`／`MIN` 取 `flags&3`；wrap：扩展位≠0 ⇒ `flags&4`／`flags&8` 置位取 `GL_REPEAT` 否则
/// `CLAMP_TO_EDGE`，扩展位＝0 ⇒ 置位取 `GL_REPEAT` 否则 `GL_CLAMP`；层数 `1+floor(log2(max(w,h)))`；
/// `(flags&3)∈{0,1} ∧ !(flags&0x10)` ⇒ 单层，否则起始层 `base=min(层数−1,lod)`、bit4 ⇒ 仅起始层；
/// 首层尺寸 `w>>base`／`h>>base` **不钳 1**（其后各层钳 ≥1）；内部格式：选择子 `flags&0x20 ? 格式 : 0`，
/// `cap16`（`[dev+0xdc]≠0 ∧ [dev+0xa4]>0x10`）且选择子 0 ⇒ `GL_RGBA`，否则 `IFMT[选择子]`。
/// `ext`＝`[0x6fbc5e94]≠0`；`lod`＝`[dev+0xd4]`（偏好 `miplevel`）。
pub fn tex_upload_params(
    flags: u32,
    w: u32,
    h: u32,
    format: u32,
    ext: bool,
    cap16: bool,
    lod: u32,
) -> Result<TexUploadParams, TexParamError> {
    if w == 0 || h == 0 {
        return Err(TexParamError::EmptyDims);
    }
    let k = (flags & 3) as usize;
    let wrap = |bit: u32| {
        if flags & bit != 0 {
            GL_REPEAT
        } else if ext {
            GL_CLAMP_TO_EDGE
        } else {
            GL_CLAMP
        }
    };
    let levels = 1 + (31 - w.max(h).leading_zeros());
    let single_layer = k <= 1 && flags & 0x10 == 0;
    let base = if single_layer {
        0
    } else {
        (levels - 1).min(lod)
    };
    let top = if single_layer {
        1
    } else if flags & 0x10 != 0 {
        base + 1
    } else {
        levels
    };
    let selector = if flags & 0x20 != 0 { format } else { 0 };
    let internal = if cap16 && selector == 0 {
        GL_RGBA
    } else {
        *IFMT_TABLE
            .get(selector as usize)
            .ok_or(TexParamError::SelectorOutOfRange { selector })?
    };
    // 行长像素：行字节 >>2（32bpp 源）／>>1（16bpp 源）。
    let shift = if selector != 0 { 1 } else { 2 };
    let (mut ww, mut hh) = (w >> base, h >> base);
    let mut out = Vec::new();
    let mut row_length = Vec::new();
    for lv in base..top {
        out.push(TexLevel {
            level: lv - base,
            internal,
            width: ww,
            height: hh,
        });
        row_length.push((ww * 4) >> shift);
        ww = (ww >> 1).max(1);
        hh = (hh >> 1).max(1);
    }
    Ok(TexUploadParams {
        mag: MAG_TABLE[k],
        min: MIN_TABLE[k],
        wrap_s: wrap(4),
        wrap_t: wrap(8),
        levels: out,
        row_length,
    })
}

/// `FUN_6f0eb9b0`（EDX=0）：逐像素交换字节 0 与 2（BGRA→RGBA）；`pitch`＝行距像素。
/// 源缓冲须容纳 `((h−1)·pitch+w)·4` 字节。
pub fn row_convert_rgba8(src: &[u8], w: usize, h: usize, pitch: usize) -> Vec<u8> {
    let mut out = vec![0u8; h * w * 4];
    for y in 0..h {
        for x in 0..w {
            let s = (y * pitch + x) * 4;
            let d = (y * w + x) * 4;
            out[d..d + 4].copy_from_slice(&[src[s + 2], src[s + 1], src[s], src[s + 3]]);
        }
    }
    out
}

/// `FUN_6f0eb9b0`（EDX≠0）：ARGB4444 → RGBA8（各半字节左移 4）。
pub fn row_convert_argb4(src: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = vec![0u8; h * w * 4];
    for i in 0..h * w {
        let u = u16::from_le_bytes([src[2 * i], src[2 * i + 1]]);
        out[4 * i..4 * i + 4].copy_from_slice(&[
            ((u >> 4) & 0xf0) as u8,
            (u & 0xf0) as u8,
            ((u << 4) & 0xf0) as u8,
            ((u >> 12) << 4) as u8,
        ]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_shadow_load_encodes_shd_and_expands_w3e_boundary() {
        let mut shd = [0; 96];
        shd[0] = 1;
        shd[5] = 255;
        shd[95] = 127;
        let mut flags = [0; 12];
        flags[0] = 0x40;
        flags[6] = 0x80;
        // The final column and row provide corners beyond the last cell.
        flags[3] = 0x80;
        flags[10] = 0x40;
        let shadow = MapShadowPixels::from_shd(4, 3, Some(&shd), |i| flags[i]);
        assert!(shadow.loaded());
        assert_eq!(shadow.dimensions(), (12, 8));
        for (y, row) in shadow.bytes().chunks_exact(12).enumerate() {
            for (x, &pixel) in row.iter().enumerate() {
                let static_bit = if shd[y * 12 + x] == 0 { 0 } else { 0x61 };
                let boundary = if (x <= 4 && y <= 4) || (x >= 7 && y >= 3) {
                    0x10
                } else {
                    0
                };
                assert_eq!(pixel, static_bit | boundary, "({x}, {y})");
            }
        }
    }

    #[test]
    fn map_shadow_load_leaves_grid_clear_for_missing_or_wrong_length() {
        for shd in [None, Some(&[255; 15][..]), Some(&[255; 17][..])] {
            let shadow = MapShadowPixels::from_shd(2, 2, shd, |_| panic!("no boundary pass"));
            assert!(!shadow.loaded());
            assert_eq!(shadow.dimensions(), (4, 4));
            assert_eq!(shadow.bytes(), &[0; 16]);
        }
    }

    /// 地址锚与静态表（摘要 D／E 节）。
    #[test]
    fn anchors() {
        assert_eq!(FN_MASK_SET_BUILD, 0x6f72abd0);
        assert_eq!(FN_MASK_SET_TEARDOWN, 0x6f7217b0);
        assert_eq!(FN_TEXTURE_CALLBACK, 0x6f743e80);
        assert_eq!(FN_MASK_FILL, 0x6f727210);
        assert_eq!(FN_DIRTY_RECORD, 0x6f7424c0);
        assert_eq!(FN_DIRTY_BLOCK, 0x6f7424e0);
        assert_eq!(FN_DIRTY_ALL, 0x6f73ede0);
        assert_eq!(FN_DIRTY_RECT, 0x6f742500);
        assert_eq!(FN_TEX_DIRTY_UNION, 0x6f0e6bc0);
        assert_eq!(FN_TEX_UPLOAD, 0x6f0eb600);
        assert_eq!(FN_TEX_RETRANSFER_CLEAR, 0x6f0e5580);
        assert_eq!(FN_ROW_CONVERT, 0x6f0eb9b0);
        assert_eq!(MASK_STRIDE_RECORD, 0x10);
        assert_eq!(TEXTURE_OBJECT_BYTES, 0x38);
        assert_eq!(MAG_TABLE, [0x2600, 0x2601, 0x2601, 0x2601]);
        assert_eq!(MIN_TABLE, [0x2600, 0x2601, 0x2701, 0x2703]);
        assert_eq!(IFMT_TABLE, [0x8058, 0x8056, 0x8057, 0x8050]);
        assert_eq!(
            (GL_CLAMP, GL_CLAMP_TO_EDGE, GL_REPEAT),
            (0x2900, 0x812f, 0x2901)
        );
    }

    /// 懒重传：需渲旗早退／整幅与子矩形选择／清旗与 `ctx+0x6c` 计数。
    #[test]
    fn lazy_retransfer() {
        let mut set = MaskSet::new();
        set.rebuild(&[(0, 0), (1, 0)], 0);
        assert_eq!(set.upload(0), None, "未标脏＝无重传");
        set.mark_block(0);
        assert_eq!(
            set.upload(0),
            Some(MaskUpload {
                rect: Some([0, 0, 16, 16])
            })
        );
        assert_eq!(set.uploads, 1);
        assert_eq!(set.upload(0), None, "清旗后不重复上传");
        set.records[1].texture.needs_render = true;
        assert!(
            set.upload(1).unwrap().is_full(),
            "脏矩形域空＝整幅 glTexImage2D"
        );
        assert_eq!(set.uploads, 2);
        assert_eq!(set.upload(9), None, "越界＝无记录");
    }

    /// 脏块遍历取点（已登记模型 `dirty_blocks` 查询读数——外部查询，非手算）。
    #[test]
    fn dirty_blocks_samples() {
        assert_eq!(dirty_blocks_for_rect([0, 0, 15, 15], 16), vec![0]);
        assert_eq!(
            dirty_blocks_for_rect([16, 32, 48, 64], 64),
            vec![18, 19, 34, 35]
        );
        assert_eq!(dirty_blocks_for_rect([767, 767, 768, 768], 193), vec![2303]);
        assert_eq!(
            dirty_blocks_for_rect([17, 1, 33, 47], 193),
            vec![48, 49, 50, 96, 97, 98]
        );
    }

    /// 上传参数取点（已登记模型 `tex_params` 查询读数）与失败面。
    #[test]
    fn tex_params_samples() {
        let p = tex_upload_params(0x11, 512, 256, 0, false, false, 0).expect("参数");
        assert_eq!(
            (p.mag, p.min, p.wrap_s, p.wrap_t),
            (0x2601, 0x2601, 0x2900, 0x2900)
        );
        assert_eq!(
            (
                p.levels[0].level,
                p.levels[0].internal,
                p.levels[0].width,
                p.levels[0].height
            ),
            (0, 0x8058, 512, 256)
        );
        assert_eq!(p.levels.len(), 1);
        let p = tex_upload_params(0x03, 16, 16, 0, false, false, 0).expect("参数");
        assert_eq!(
            (p.mag, p.min),
            (0x2601, 0x2703),
            "MIN[3]=LINEAR_MIPMAP_LINEAR"
        );
        assert_eq!(p.levels.len(), 5);
        let p = tex_upload_params(0x2a, 16, 16, 1, true, true, 2).expect("参数");
        assert_eq!(
            (p.mag, p.min, p.wrap_s, p.wrap_t),
            (0x2601, 0x2701, 0x812f, 0x2901)
        );
        assert_eq!(
            p.levels
                .iter()
                .map(|l| (l.level, l.internal, l.width, l.height))
                .collect::<Vec<_>>(),
            [(0, 0x8056, 4, 4), (1, 0x8056, 2, 2), (2, 0x8056, 1, 1)]
        );
        assert_eq!(
            tex_upload_params(0x21, 16, 16, 7, false, false, 0),
            Err(TexParamError::SelectorOutOfRange { selector: 7 })
        );
        assert_eq!(
            tex_upload_params(1, 0, 16, 0, false, false, 0),
            Err(TexParamError::EmptyDims)
        );
        assert_eq!(row_convert_rgba8(&[1, 2, 3, 4], 1, 1, 1), vec![3, 2, 1, 4]);
        assert_eq!(
            row_convert_argb4(&[0x21, 0x84], 1, 1),
            vec![0x40, 0x20, 0x10, 0x80]
        );
    }

    /// 创建站（F2）与色深／边界旗设置体（FUN_6f73d850／6f73d8b0 asm）。
    #[test]
    fn create_sites_and_settings() {
        assert_eq!(FN_MASK_HOST_INIT, 0x6f72f180);
        assert_eq!(FN_DEPTH_SETTING, 0x6f73d850);
        assert_eq!(FN_BOUNDARY_SETTING, 0x6f73d8b0);
        assert_eq!(
            MASK_CREATE_SITES,
            [(0x6f72_f180, 0x6f72_f1be), (0x6f73_d850, 0x6f73_d877)]
        );
        assert_eq!(
            MASK_CREATE_SITES_UNREFERENCED,
            [
                (0x6f72_9260, 0x6f72_967b, 0),
                (0x6f73_95c0, 0x6f73_9760, 0x6f73_8ed0)
            ]
        );
        let mut set = MaskSet::new();
        // 记录数为 0：只写设置，不重建。
        assert!(set.set_depth_setting(1));
        assert!(set.is_empty());
        assert!(!set.set_depth_setting(1), "同值不写");
        set.rebuild(&[(0, 0), (1, 0)], 0);
        assert_eq!(set.records[0].texture.flags, 0x01);
        assert!(set.set_depth_setting(1));
        assert_eq!(set.records.len(), 2);
        assert_eq!(set.records[1].texture.flags, 0x21, "值变更⇒按新色深重建");
        let mut flag = 0i32;
        set.mark_block(0);
        set.records[0].texture.needs_render = false;
        assert!(!set.set_boundary_flag(&mut flag, 0), "同值不标");
        assert!(!set.records[1].texture.needs_render);
        assert!(set.set_boundary_flag(&mut flag, 1));
        assert!(
            set.records.iter().all(|r| r.texture.needs_render),
            "变更⇒全部标脏"
        );
    }
}
