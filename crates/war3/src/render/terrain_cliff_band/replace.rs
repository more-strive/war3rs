// ── E 节 7：重放置 ──

use super::*;

/// `FUN_6f741770` 的数据段：块格矩形 `(x0,x1,y0,y1)`（半开）覆盖的角点 `[x0..=x1]×[y0..=y1]`
/// 法线重算（`FUN_6f73cd30`→`FUN_6f71f570`；装载尾部刷新环的矩形形，边界角跳过）。返回
/// 重算角数。级联上传段 `FUN_6f740ac0(块,1)`＝设备侧，不在本函数内。
/// 矩形实参为显式输入（`FUN_6f741770` 本体未在增补八；增补三 J5 为伪码级读法）。
pub fn refresh_block_normals(
    records: &[CornerRecordLoad],
    width: usize,
    height: usize,
    layer_cap: u8,
    normals: &mut [Vec3],
    rect: (u32, u32, u32, u32),
) -> usize {
    let z_full = full_z_pass(records, width, layer_cap);
    let at = |c: usize, r: usize| r * width + c;
    let mut n = 0usize;
    for y in rect.2..=rect.3 {
        for x in rect.0..=rect.1 {
            let (c, r) = (x as usize, y as usize);
            if c == 0 || r == 0 || c + 1 >= width || r + 1 >= height {
                continue;
            }
            normals[at(c, r)] = corner_normal(
                records,
                at(c, r),
                at(c - 1, r),
                at(c + 1, r),
                at(c, r + 1),
                at(c, r - 1),
                &z_full,
            );
            n += 1;
        }
    }
    n
}

/// `FUN_6f73f750` 的环：逐条目按 `+0x10` bit0 选放置体、旗=0（位置自 `+0x34` 重置、重变换、
/// 重吸附；法线不动）。尾调的后处理 `FUN_6f73f580(this,块)`：`ctx+0x150≡0` ⇒ 不上传
/// （`terrain_cliff_shadow::ReplaceUpload::Off`；审计 `replace-upload=off`）。
/// 返回重放置条目数。
pub fn replace_block(
    ctx: &CliffBandCtx,
    entries: &mut [CliffEntry],
) -> Result<u32, RectOutOfRange> {
    let mut n = 0u32;
    for entry in entries {
        place_by_kind(ctx, entry, false)?;
        snap_entry(ctx, entry, false);
        n += 1;
    }
    Ok(n)
}

/// `FUN_6f721a50` bit0 支的处置结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirtyBit0 {
    /// 入口门不过（块 +0x4e bit1=0），或脏位 bit0 未置位：无动作。
    Inactive,
    /// 字 +0x4c 的 0x8000 位置位⇒整体重建支（`FUN_6f721680`／`6f717820`／`6f72f1e0`）——
    /// 另体，不在本函数域。
    FullRebuild,
    /// 前三段已落（法线流刷新→旗=0 重放置）；**本函数不清脏位**——后处理（`FUN_6f718400`→
    /// `6f7160f0`→`6f7178d0`）与清 bit0 见 `terrain_cliff_shadow::dispatch_bit0`。
    Done {
        /// 重算法线角数。
        refreshed_normals: usize,
        /// 重放置条目数。
        replaced: u32,
    },
}

/// E 节 7：`FUN_6f721a50` bit0 支——脏位 bit0 → 法线流刷新（`FUN_6f741770` 数据段）→ 按条目
/// `+0x10` bit0 选放置体（旗=0）。**段级件**：只落前三段、不清脏位；bit0 支全序（含后处理与
/// 清位）＝`terrain_cliff_shadow::dispatch_bit0`。
pub fn dispatch_dirty_bit0(
    records: &[CornerRecordLoad],
    normals: &mut [Vec3],
    width: usize,
    height: usize,
    origin: (f32, f32),
    layer_cap: u8,
    block: &mut CliffBlock,
) -> Result<DirtyBit0, DirtyDispatchError> {
    if block.gate & 2 == 0 {
        return Ok(DirtyBit0::Inactive);
    }
    if block.dirty & 0x8000 != 0 {
        return Ok(DirtyBit0::FullRebuild);
    }
    if block.dirty & 1 == 0 {
        return Ok(DirtyBit0::Inactive);
    }
    // 域维先按 ctx 口径校验（法线流刷新按块界重算，随后以同一 ctx 重放置）。
    CliffBandCtx::new(
        records,
        normals,
        width as u32,
        height as u32,
        origin,
        u32::from(layer_cap),
    )
    .map_err(DirtyDispatchError::Ctx)?;
    let refreshed = refresh_block_normals(records, width, height, layer_cap, normals, block.bounds);
    let ctx = CliffBandCtx {
        records,
        normals,
        width: width as u32,
        height: height as u32,
        origin,
        layer_cap: u32::from(layer_cap),
    };
    let replaced = replace_block(&ctx, &mut block.entries).map_err(DirtyDispatchError::Rect)?;
    Ok(DirtyBit0::Done {
        refreshed_normals: refreshed,
        replaced,
    })
}

/// bit0 支处置失败面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirtyDispatchError {
    /// ctx 域维不符（记录／法线数≠宽×高）。
    Ctx(BandCtxError),
    /// 字母码路矩形层号越界（引擎越界读处）。
    Rect(RectOutOfRange),
}

impl fmt::Display for DirtyDispatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ctx(e) => write!(f, "重放置 ctx：{e}"),
            Self::Rect(e) => write!(f, "重放置：{e}"),
        }
    }
}

impl std::error::Error for DirtyDispatchError {}
