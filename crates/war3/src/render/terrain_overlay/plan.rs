//! 桶纹理计划（桶纹理表 FUN_6f703410 逐桶 20 取）、画布装配与不透明预言。

use super::*;

// ── 桶纹理计划（桶纹理表 FUN_6f703410 逐桶 20 取） ──

/// 单桶纹理源（E-0252 事实④ 桶纹理[i]：0..15=tile 槽/0x10..0x13=纯色桶）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayBucketTexture {
    /// tile 纹理槽（下标=桶纹理表槽表序——装载带显式供给）。
    TileSlot(u16),
    /// 纯色特桶（bucket_texture_spec(桶,类)——色/α 表零桥钉值）。
    PureColor { class: u8 },
}

/// 桶纹理计划错误面。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlayPlanError {
    /// 纯色桶类越界（bucket_texture_spec None 面）。
    PureColorInvalid { bucket: u32, class: u8 },
    /// tile 槽下标越界（载荷表长）。
    TileSlotOutOfRange { slot: u16, count: usize },
}

impl std::fmt::Display for OverlayPlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PureColorInvalid { bucket, class } => {
                write!(f, "纯色桶 ({bucket},{class}) 越界（桶<20 ∧ 类<4）")
            }
            Self::TileSlotOutOfRange { slot, count } => {
                write!(f, "tile 槽 {slot} 越界（载荷数 {count}）")
            }
        }
    }
}

impl std::error::Error for OverlayPlanError {}

/// 桶纹理计划（20 桶→纹理源；None=该桶不绑定纹理〔不画〕）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayTexturePlan {
    pub buckets: [Option<OverlayBucketTexture>; OVERLAY_BUCKET_COUNT],
}

impl OverlayTexturePlan {
    pub fn new(buckets: [Option<OverlayBucketTexture>; OVERLAY_BUCKET_COUNT]) -> Self {
        Self { buckets }
    }

    /// 全桶=纯色占位（诊断验证面计划；引擎类实参=未决②——真纹理档未证
    /// 即纯色路径显示，CAM-STAY 2026-12-12 呈现门控的消费判据）。
    pub fn is_pure_color_diagnostic(&self) -> bool {
        self.buckets
            .iter()
            .all(|b| matches!(b, Some(OverlayBucketTexture::PureColor { .. })))
    }

    /// 全空计划（差分测试用）。
    pub fn empty() -> Self {
        Self {
            buckets: [None; OVERLAY_BUCKET_COUNT],
        }
    }

    /// 桶纹理解析验证（构造期拒绝越界域）。
    pub fn validate(&self, tile_payload_count: usize) -> Result<(), OverlayPlanError> {
        for (b, slot) in self.buckets.iter().enumerate() {
            let Some(tex) = slot else { continue };
            match tex {
                OverlayBucketTexture::TileSlot(s) => {
                    if usize::from(*s) >= tile_payload_count {
                        return Err(OverlayPlanError::TileSlotOutOfRange {
                            slot: *s,
                            count: tile_payload_count,
                        });
                    }
                }
                OverlayBucketTexture::PureColor { class } => {
                    if bucket_texture_spec(b as u32, *class).is_none() {
                        return Err(OverlayPlanError::PureColorInvalid {
                            bucket: b as u32,
                            class: *class,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// 纯色桶纹理 4B（色 dword **LE 三字节**+α——原值直存承载，通道序
    /// 显示解释沿留）。
    pub fn pure_color_rgba(bucket: u32, class: u8) -> Option<[u8; 4]> {
        let spec = bucket_texture_spec(bucket, class)?;
        let d = spec.color_dword.to_le_bytes();
        Some([d[0], d[1], d[2], spec.alpha_byte])
    }
}

/// 桶纹理面错误（画布/计划两源）。
#[derive(Debug, Clone, PartialEq)]
pub enum OverlayCanvasError {
    /// 计划域越界。
    Plan(OverlayPlanError),
    /// 画布装配（terrain_textured 错误面复用）。
    Canvas(TerrainTexturedGpuError),
}

impl std::fmt::Display for OverlayCanvasError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Plan(e) => write!(f, "覆盖层桶纹理计划：{e}"),
            Self::Canvas(e) => write!(f, "覆盖层画布：{e}"),
        }
    }
}

impl std::error::Error for OverlayCanvasError {}

/// 逐桶画布装配（GPU 上传与 CPU oracle 共用单一源）。
///
/// 活动桶按桶序 0..19 汇入画布层表：tile 槽=载荷画布；纯色桶=纯色填充
/// 合成载荷（同尺寸画布）。返回 (画布, 桶→层映射；None=不绑定)。
pub fn overlay_bucket_canvases(
    plan: &OverlayTexturePlan,
    tile_payloads: &[TerrainTexturePayload],
) -> Result<(CanvasAssembly, [Option<u32>; OVERLAY_BUCKET_COUNT]), OverlayCanvasError> {
    plan.validate(tile_payloads.len())
        .map_err(OverlayCanvasError::Plan)?;
    // 目标画布尺寸：tile 载荷最大值（纯色桶全空=1×1）。
    let (mw, mh) = tile_payloads
        .iter()
        .fold((1u32, 1u32), |(a, b), p| (a.max(p.width), b.max(p.height)));
    let mut sources: Vec<TerrainTexturePayload> = Vec::new();
    let mut mapping = [None; OVERLAY_BUCKET_COUNT];
    for (b, slot) in plan.buckets.iter().enumerate() {
        let Some(tex) = slot else { continue };
        let layer = sources.len() as u32;
        match tex {
            OverlayBucketTexture::TileSlot(s) => {
                sources.push(tile_payloads[usize::from(*s)].clone());
            }
            OverlayBucketTexture::PureColor { class } => {
                let rgba = OverlayTexturePlan::pure_color_rgba(b as u32, *class).unwrap_or([0; 4]);
                sources.push(TerrainTexturePayload::single_mip(
                    b,
                    format!("bucket{b}"),
                    String::new(),
                    mw,
                    mh,
                    rgba.repeat(mw as usize * mh as usize),
                ));
            }
        }
        mapping[b] = Some(layer);
    }
    let canvas = payload_canvas_assembly(&sources).map_err(OverlayCanvasError::Canvas)?;
    Ok((canvas, mapping))
}

/// 覆盖层 CPU oracle（逐桶中心纹素采样后按引擎 alpha 色洗混合到透明黑
/// clear——E-0252 ③ 采样契约＋R291/E-0234 混合态承载）。
///
/// 管线混合态：color=SrcAlpha/OneMinusSrcAlpha/Add，alpha=One/OneMinusSrcAlpha/Add；
/// 逐格仅一个活动桶绘制一次，故单层混合结果＝`rgb*c.a/255`、alpha 原值。
/// SKIP/未绑定桶=保持零色（不入组不画；GPU 侧 clear 须传透明黑）。返回
/// None=画布装配失败（结构化错误面归构造侧承载）。
pub fn overlay_opaque_oracle(
    overlay: &TerrainOverlayMesh,
    plan: &OverlayTexturePlan,
    tile_payloads: &[TerrainTexturePayload],
) -> Option<Vec<u8>> {
    let (canvas, mapping) = overlay_bucket_canvases(plan, tile_payloads).ok()?;
    let cells = (overlay.width as usize) * (overlay.height as usize);
    let mut out = vec![0u8; cells * 4];
    let tx = (canvas.width / 2) as usize;
    let ty = (canvas.height / 2) as usize;
    for (idx, &bucket) in overlay.tile_buckets.iter().take(cells).enumerate() {
        if bucket as usize >= OVERLAY_BUCKET_COUNT {
            continue; // BUCKET_SKIP=不入组。
        }
        let Some(layer) = mapping[bucket as usize] else {
            continue;
        };
        let l = canvas.layers.get(layer as usize)?;
        let src = (ty * canvas.width as usize + tx) * 4;
        let px = &l[src..src + 4];
        let a = px[3] as u32;
        let mix = |c: u8| ((c as u32 * a + 127) / 255) as u8;
        out[idx * 4] = mix(px[0]);
        out[idx * 4 + 1] = mix(px[1]);
        out[idx * 4 + 2] = mix(px[2]);
        out[idx * 4 + 3] = px[3];
    }
    Some(out)
}
