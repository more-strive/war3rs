// ── CPU 光栅 oracle ──

use super::*;

/// fmt→E-0234 设备混合档（原版 fmt=0/2 应用侧语义未证——调用方显式声明；同
/// `TerrainLayerPlan` 口径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeosetBlendPlan {
    /// 首条目（底 tile 不透明）档。
    pub fmt0: BlendModeE0234,
    /// 后续游程（过渡层）档。
    pub fmt2: BlendModeE0234,
}

impl GeosetBlendPlan {
    /// 全不透明（oracle 可对拍面）。
    pub fn is_opaque(&self) -> bool {
        self.fmt0 == BlendModeE0234::Opaque && self.fmt2 == BlendModeE0234::Opaque
    }

    /// E-0300 增补四 O 班 fmt=混合档表钉值落码：过渡带实参 fmt={首 0/后续 2}、
    /// cliff 纹理面 fmt=2。fmt=0→`glDisable(GL_BLEND)`≡E-0234 档 0=(ONE,ZERO)
    /// Opaque；fmt=2→`glBlendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)`≡E-0234
    /// 档 1/2=Alpha——O 班 `glBlendFunc` 双表（src={1,0x302,0x302,0x302}/
    /// dst={0,0x303,0x303,0x1}）与 E-0234 m 表 `BLEND_SRC/DST_E0234` **同源
    /// 互证**（同一张 DAT_6fb66c30/48 两次独立取证）。
    pub fn e0300_o() -> Self {
        Self {
            fmt0: BlendModeE0234::Opaque,
            fmt2: BlendModeE0234::Alpha,
        }
    }
}

/// 顶视正交光栅视图（验证面编码）：世界 x/y→像素 `(p−origin)·k/128`
/// （k=每格像素数；y 向下，与 terrain_gpu NDC 约定同形）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeosetRasterView {
    /// 世界原点（像素 (0,0) 对应的世界 xy）。
    pub origin: [f32; 2],
    /// 每格像素数。
    pub pixels_per_cell: u32,
}

impl GeosetRasterView {
    /// 目标尺寸（格数×k）。
    pub fn target_size(&self, geoset: &TerrainGeoset) -> (u32, u32) {
        (
            geoset.cell_cols * self.pixels_per_cell,
            geoset.cell_rows * self.pixels_per_cell,
        )
    }

    /// 与 oracle 同一映射的列主序 clip 矩阵（`clip=M·(x,y,z,1)`；
    /// `clip.x=2·px/W−1`、`clip.y=1−2·py/H`、`clip.z=0`、`clip.w=1`）。
    pub fn view_proj(&self, geoset: &TerrainGeoset) -> [f32; 16] {
        let ex = geoset.cell_cols as f32 * CELL_WORLD_UNITS;
        let ey = geoset.cell_rows as f32 * CELL_WORLD_UNITS;
        let sx = 2.0 / ex;
        let sy = 2.0 / ey;
        let [ox, oy] = self.origin;
        // 列主序：col0=(sx,0,0,0) col1=(0,−sy,0,0) col2=(0,0,0,0)
        //         col3=(−sx·ox−1, 1+sy·oy, 0, 1)。
        [
            sx,
            0.0,
            0.0,
            0.0,
            0.0,
            -sy,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            -(sx * ox) - 1.0,
            1.0 + sy * oy,
            0.0,
            1.0,
        ]
    }

    /// 世界 xy→像素坐标（f64：`(p−origin)·k/128`）。
    fn to_px(&self, p: [f32; 2]) -> [f64; 2] {
        let k = f64::from(self.pixels_per_cell);
        [
            (f64::from(p[0] - self.origin[0]) * k) / 128.0,
            (f64::from(p[1] - self.origin[1]) * k) / 128.0,
        ]
    }
}

/// NEAREST 纹素（行序=载荷行序；REPEAT 回绕）。
fn sample_nearest(payload: &TerrainTexturePayload, uv: [f64; 2]) -> [u8; 4] {
    let w = payload.width as i64;
    let h = payload.height as i64;
    let ix = (uv[0] * w as f64).floor() as i64;
    let iy = (uv[1] * h as f64).floor() as i64;
    let ix = ix.rem_euclid(w) as usize;
    let iy = iy.rem_euclid(h) as usize;
    let at = (iy * payload.width as usize + ix) * 4;
    [
        payload.rgba[at],
        payload.rgba[at + 1],
        payload.rgba[at + 2],
        payload.rgba[at + 3],
    ]
}

/// 地面游程带 CPU oracle（FUN_6f7377b0 逐发射：批发射顶点流→NEAREST 纹素→
/// 发射序后写覆写）。**仅全 Opaque 计划成立**（否则 None——α 档像素值=设备
/// 读回面，不做未证 CPU 模拟）；引用纯色纹理（`FUN_6f703b80` 实参未证）亦
/// None。`textures[i]`=`slot==i` 的 tile 载荷；`range`=发射下标范围（隔离对拍
/// 用）；`clear`=起始帧色。
pub fn geoset_opaque_oracle(
    geoset: &TerrainGeoset,
    textures: &[TerrainTexturePayload],
    plan: &GeosetBlendPlan,
    view: &GeosetRasterView,
    range: std::ops::Range<usize>,
    clear: [u8; 4],
) -> Option<Vec<u8>> {
    if !plan.is_opaque() || range.end > geoset.emissions.len() {
        return None;
    }
    let (width, height) = view.target_size(geoset);
    let mut out = vec![0u8; width as usize * height as usize * 4];
    for px in out.chunks_exact_mut(4) {
        px.copy_from_slice(&clear);
    }
    for &e in &geoset.emissions[range.clone()] {
        let payload = match e.texture {
            // 按 `slot==表下标` 查找（与 GPU 层同一解析规则）。
            CellTexture::Tile(t) => textures.iter().find(|p| p.slot == usize::from(t))?,
            CellTexture::PureColor => return None,
        };
        let slot = &geoset.slots[e.slot as usize];
        for cell in 0..(e.vertex_count / 4) as usize {
            let b = cell * 4;
            let tl = view.to_px([slot.positions[b][0], slot.positions[b][1]]);
            let tr = view.to_px([slot.positions[b + 1][0], slot.positions[b + 1][1]]);
            let bl = view.to_px([slot.positions[b + 2][0], slot.positions[b + 2][1]]);
            let br = view.to_px([slot.positions[b + 3][0], slot.positions[b + 3][1]]);
            // 轴对齐格矩形（顶视正交）：左上填充规则=含左/上边、不含右/下边。
            let (px0, px1) = (
                tl[0].min(tr[0]).min(bl[0]).min(br[0]),
                tl[0].max(tr[0]).max(bl[0]).max(br[0]),
            );
            let (py0, py1) = (
                tl[1].min(tr[1]).min(bl[1]).min(br[1]),
                tl[1].max(tr[1]).max(bl[1]).max(br[1]),
            );
            let col0 = (px0 - 0.5).ceil() as i64;
            let col1 = (px1 - 0.5).ceil() as i64;
            let row0 = (py0 - 0.5).ceil() as i64;
            let row1 = (py1 - 0.5).ceil() as i64;
            for row in row0.max(0)..row1.min(height as i64) {
                for col in col0.max(0)..col1.min(width as i64) {
                    let fx = (col as f64 + 0.5 - px0) / (px1 - px0);
                    let fy = (row as f64 + 0.5 - py0) / (py1 - py0);
                    // 仿射（四角 UV 对格坐标线性）：双线性四角重组。
                    let uv = [
                        (1.0 - fx) * (1.0 - fy) * f64::from(slot.uvs[b][0])
                            + fx * (1.0 - fy) * f64::from(slot.uvs[b + 1][0])
                            + (1.0 - fx) * fy * f64::from(slot.uvs[b + 2][0])
                            + fx * fy * f64::from(slot.uvs[b + 3][0]),
                        (1.0 - fx) * (1.0 - fy) * f64::from(slot.uvs[b][1])
                            + fx * (1.0 - fy) * f64::from(slot.uvs[b + 1][1])
                            + (1.0 - fx) * fy * f64::from(slot.uvs[b + 2][1])
                            + fx * fy * f64::from(slot.uvs[b + 3][1]),
                    ];
                    let at = (row as usize * width as usize + col as usize) * 4;
                    out[at..at + 4].copy_from_slice(&sample_nearest(payload, uv));
                }
            }
        }
    }
    Some(out)
}
