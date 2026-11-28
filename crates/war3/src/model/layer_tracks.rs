//! LAYS 层内子块解析（E-0235 事实⑧ 层读体 `FUN_6f828c60`；E-0303 第 56 轮事实⑯、第 59 轮契约 8、
//! 第 61 轮事实㉗与落码契约 10）。`model.rs` 已超 1000 行——层内解析落本子模块。
//!
//! 层＝`[incl][filterMode][shadingFlags][textureId][+0x24][+0x28][alpha f32]`（定长
//! 0x1C）后接子块族到 incl 耗尽，按 tag 分派：
//! - `KMTF`（`0x46544d4b`，读体 `FUN_6f826ed0`→层 `+0xc` 轨）＝键轨模板 dim1：
//!   `[count][lineType][globalSeqId]`＋`{time u32, 值 u32}`×count——值＝TEXS 纹理号
//!   的位型承载（按位重解释，不当浮点用）；线型>1 时按通用模板带切线域（语料零样本），
//!   线型不进记录（引擎记录构造体 `FUN_6f780a70` 恒写 0）。
//! - `KMTA`（`0x41544d4b`，读体 `FUN_6f826dc0`→层 `+0x2c` 轨；与 KGAO／KCVS／KLAV 同一
//!   标量轨读体）＝键轨模板 dim1：`{time, 值[, inTan, outTan（线型>1）]}`，线型 0..3 同通用轨
//!   （E-0303 契约 8 解析侧；记录构造体在真实调用站取文件线型——Logo 两档 lt3 带切线的 Bezier）。
//! - 其它子块＝未知跳段（`FUN_6f81e7f0`：`[tag][incl]`，跳 incl−4 截余量；语料零样本）。
//!
//! 真档字节核对（2026-11-28 M2 窗，`.local` 转储）：`MainMenu3D_exp` 层 13＝
//! `KMTF` lt0×30、gseq 21、值 18..47；`WarCraftIIILogo(_exp)` 层 0＝`KMTA` lt3×7。

use super::{read_key_track, FlipbookKey, FlipbookTrack, KeyTrackF32, MdlxError};

/// 层定长头字节数（incl 起，到 alpha f32 止）。
const LAYER_FIXED: usize = 0x1c;
const KMTF: u32 = 0x4654_4d4b;
const KMTA: u32 = 0x4154_4d4b;

fn u32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// 解析一层定长头之后的子块族，取 `(KMTF 翻页轨, KMTA 层 alpha 轨)`。`head`＝层起点
/// （incl 字段），`incl`＝层 incl；`section`＝MTLS 节载荷。同 tag 多块取末块（语料零样本）。
pub(super) fn parse_tracks(
    section: &[u8],
    head: usize,
    incl: usize,
) -> Result<(Option<FlipbookTrack>, Option<KeyTrackF32>), MdlxError> {
    let mut flipbook = None;
    let mut alpha_track = None;
    let end = head
        .checked_add(incl)
        .filter(|&e| e <= section.len())
        .unwrap_or(section.len());
    let mut p = head.saturating_add(LAYER_FIXED);
    while p + 4 <= end {
        let tag = u32_at(section, p).unwrap_or(0);
        if tag == KMTF || tag == KMTA {
            p += 4;
            let mut consumed = 0usize;
            let track = read_key_track(section, &mut p, &mut consumed, 1, tag)?;
            if tag == KMTF {
                flipbook = Some(FlipbookTrack {
                    global_seq_id: track.global_seq_id,
                    keys: track
                        .frames
                        .iter()
                        .map(|f| FlipbookKey {
                            time: f.time,
                            value: f.values.first().copied().unwrap_or(0.0).to_bits(),
                        })
                        .collect(),
                });
            } else {
                alpha_track = Some(track);
            }
        } else {
            // 未知子块跳段：[tag][incl]，incl 自其字段起算 ⇒ 自 tag 起推进 incl+4（截余量）。
            let len = u32_at(section, p + 4).unwrap_or(4).max(4) as usize;
            p = p.saturating_add(len + 4).min(end);
        }
    }
    Ok((flipbook, alpha_track))
}
