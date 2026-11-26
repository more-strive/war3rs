//! 几何集动画可见度消费面（GEOA alpha → 帧字节 → 绘制门）。
//!
//! **证据契约（逐环在库，本面只做消费）**：
//! - 解析=`crate::model::GeosetAnimation`（E-0235 刀8：GEOA 无 gen 核，
//!   `[incl][alpha][flags][color][geosetId]`+KGAC/KGAO）。
//! - 采样入口=`FUN_6f77a940(track, 默认 1.0, out)`（E-0276 事实②：可见度/
//!   alpha 族）——**轨返 0=取默认值（静态 alpha）**。
//! - 帧域=**按序列分帧范围**（E-0276 事实②：`[ctx+0xc]+seq*8={首帧,帧数}`，
//!   帧数 0=无轨返 0）：某序列区间内无键 ⇒ 该序列下取静态 alpha；有序列内
//!   键 ⇒ 按序列内键求值。每序列时间存「区间起点+帧内时间」；推进/回绕=
//!   E-0302 落码契约（循环序列帧内 mod 区间长〔真模〕；非循环钳尾停活）；
//!   序列选择=装载不选（态字节清零 ⇒ SEQS[0]，E-0302 事实①②③）。
//! - 量化=E-0235 事实㉗（`FUN_6f77c440` asm：clamp[0,1] → ×255.0+512.0 →
//!   浮点位型 `SHR 0xe` 取低字节；在档实测 0→0/0.25→63/0.5→127/1→255）。
//! - **帧字节写方（E-0303 事实②闭）**：`FUN_6f77c440` 可见度记录环逐记录
//!   采样（`FUN_6f77a940`，无轨缺省 1.0）→量化→写
//!   `[[ctx+0x48]+0x38]+8+rec[+0x1c]`（与消费端 `[node+0x50]+趟+0x1c`
//!   同位）；色基条目缺省=FUN_6f12ae10 恒等白（E-0303 事实①）。
//! - 绘制门=E-0274 事实③④：趟可见性门帧字节≠0、提交门色基 alpha 字节≠0
//!   ——字节 0 的部件整体不进绘制（菜单语料材质全单层=部件级门等价趟级门）。
//!
//! **边界（如实，未证处不外推）**：
//! - 序列→帧范围的装载期构造方未逐（E-0302 未决④）：本面取半开区间
//!   `[start,end)`。键恰落某序列 `end` 时刻的归属未证——菜单语料仅
//!   TopRight 六键属此形（同时是下一序列 `start`，不影响该序列自身取值）。
//! - 全局序列轨（`globalSeqId≠−1`）：全键参与、时间按 GLBS 时长取模
//!   （E-0276 事实②全局支）；尾帧→首帧的回绕插值未建模（同
//!   [`crate::render::anima::sample_track`] 尾帧保持口径；菜单语料 KGAO
//!   零全局轨）。
//! - 0<alpha<1 的半透明施加（帧字节→混合）未消费——菜单语料 KGAO 键值
//!   仅 {0,1}，本面只落二元门。

use crate::model::{KeyFrameF32, KeyTrackF32, MdlxModel};

/// `globalSeqId==0xffffffff`=非全局序列（轨头模板，E-0235 事实⑦）。
pub const GSEQ_NONE: u32 = 0xffff_ffff;

/// 无 GEOA 记录/无轨部件的帧字节缺省（E-0303 事实②：`FUN_6f77c440` 经
/// `FUN_6f77a940` 无轨取缺省 1.0（0x3f800000）→量化 255=恒可见；色基面
/// 同源恒等白=FUN_6f12ae10 dword0/1=0xffffffff）。
pub const FRAME_BYTE_DEFAULT: u8 = 255;

/// 色基 RGB 缺省恒等白（E-0303 事实①：FUN_6f12ae10 dword0=0xffffffff 的
/// RGB 分量；无 GEOA/无色记录部件持此值）。
pub const COLOR_RGB_DEFAULT: [u8; 3] = [255, 255, 255];

/// 色基三分量量化（E-0303 事实①：`FUN_6f77b7a0` 对 KGAC 采样逐分量同式
/// `clamp[0,1]→(v*255+512)>>14`）——与 [`visibility_byte`] 同一公式
/// （引擎共用 FUN_6f77c440 形位型量化）。KGAC 休眠路径用（菜单语料
/// KGAC 全域零轨——消费刀语料锚）。
pub fn quantize_byte(v: f32) -> u8 {
    visibility_byte(v)
}

/// 可见度字节量化（E-0235 事实㉗：`FUN_6f77c440` 位型快速取整）。
/// clamp[0,1] → ×255.0+512.0 → f32 位型右移 14 取低字节；NaN→0。
pub fn visibility_byte(alpha: f32) -> u8 {
    if alpha.is_nan() {
        return 0;
    }
    ((alpha.clamp(0.0, 1.0) * 255.0 + 512.0).to_bits() >> 14) as u8
}

/// 单部件 GEOA alpha 源（静态值+可选 KGAO 轨）+色基 RGB 源。
#[derive(Debug, Clone, PartialEq)]
pub struct GeosetAlpha {
    pub static_alpha: f32,
    pub track: Option<KeyTrackF32>,
    /// 色基 RGB 源（E-0303 运行期注记：静态色施加实测——flags&0x2 色记录
    /// 形 ⇒ Some(逐分量量化)；无色记录=None=缺省白）。A 不入此（基.A 走
    /// 缺省 1.0 单路施加政策）。
    pub base_rgb: Option<[u8; 3]>,
}

/// 模型级可见度表（部件序=`ModelMesh::parts` 序）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GeosetAlphaTable {
    /// 逐部件 alpha 源；None=该 geoset 无 GEOA 记录（恒可见）。
    parts: Vec<Option<GeosetAlpha>>,
    /// SEQS 逐条 `(区间起点, 区间终点, 循环)`——循环=nonLooping 位清。
    sequences: Vec<(u32, u32, bool)>,
    /// GLBS 全局序列时长表（毫秒）。
    global_sequences: Vec<u32>,
}

impl GeosetAlphaTable {
    /// 以模型建（`part_geosets`=逐部件 geoset 下标，`ModelMesh::part_geoset`）。
    pub fn build(model: &MdlxModel, part_geosets: &[u32]) -> Self {
        let parts = part_geosets
            .iter()
            .map(|&gs| {
                model
                    .geoset_animations
                    .iter()
                    .find(|a| a.geoset_id == gs)
                    .map(|a| GeosetAlpha {
                        static_alpha: a.alpha,
                        track: a.alpha_track.clone(),
                        base_rgb: if a.flags & 0x2 != 0 {
                            Some([
                                quantize_byte(a.color[0]),
                                quantize_byte(a.color[1]),
                                quantize_byte(a.color[2]),
                            ])
                        } else {
                            None
                        },
                    })
            })
            .collect();
        let sequences = model
            .sequences
            .iter()
            .map(|s| (s.interval.0, s.interval.1, s.non_looping == 0))
            .collect();
        Self {
            parts,
            sequences,
            global_sequences: model.global_sequences.clone(),
        }
    }

    /// 部件数。
    pub fn len(&self) -> usize {
        self.parts.len()
    }

    /// 是否为空表（零部件）。
    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    /// 序列数。
    pub fn sequence_count(&self) -> usize {
        self.sequences.len()
    }

    /// 序列区间 `(start, end)`；越界=None。
    pub fn sequence_interval(&self, seq: usize) -> Option<(u32, u32)> {
        self.sequences
            .get(seq)
            .map(|&(start, end, _)| (start, end))
    }

    /// 序列区间与循环位（E-0302 时钟契约的钟参数源——[`super::SeqClock`] 的
    /// 区间输入；采样语义仍走 [`Self::sequence_frame_time`]，本访问器只读）；
    /// 越界=None。
    pub fn sequence_span(&self, seq: usize) -> Option<super::SequenceSpan> {
        self.sequences
            .get(seq)
            .map(|&(start, end, looping)| super::SequenceSpan::new(start, end, looping))
    }

    /// 序列帧内时间（E-0302 落码契约）：循环=真模回绕 `t mod len`
    /// （len=0 → 0）；非循环=钳尾（停活）；无该序列=None。
    pub fn sequence_frame_time(&self, seq: usize, t_ms: f32) -> Option<f32> {
        let &(_, _, looping) = self.sequences.get(seq)?;
        let (start, end) = self.sequence_interval(seq)?;
        let len = end.saturating_sub(start) as f32;
        Some(if looping {
            t_ms.rem_euclid(len.max(1.0))
        } else {
            t_ms.clamp(0.0, len)
        })
    }

    /// 部件在序列 `seq`、时刻 `t_ms`（该序列帧内毫秒）的 GEOA alpha。
    /// None=无 alpha 源（恒可见）；评估口径见模块头证据契约。
    pub fn alpha_at(&self, part: usize, seq: usize, t_ms: f32) -> Option<f32> {
        let src = self.parts.get(part)?.as_ref()?;
        let Some(track) = &src.track else {
            return Some(src.static_alpha);
        };
        let frames = &track.frames;
        if frames.is_empty() {
            // 轨计数 0=读体返 0 → 默认值（E-0276 事实②「帧数 0=无轨返 0」）。
            return Some(src.static_alpha);
        }
        if track.global_seq_id != GSEQ_NONE {
            let dur = self
                .global_sequences
                .get(track.global_seq_id as usize)
                .copied()
                .unwrap_or(0)
                .max(1) as f32;
            return Some(sample_scalar(track.line_type, frames, t_ms.rem_euclid(dur)));
        }
        let Some((start, end)) = self.sequence_interval(seq) else {
            // 无序列表：全键参与、裸时间采样（语料外形态的结构化承载）。
            return Some(sample_scalar(track.line_type, frames, t_ms));
        };
        let Some(frame_t) = self.sequence_frame_time(seq, t_ms) else {
            return Some(src.static_alpha);
        };
        // 序列内键范围 [start,end)：帧时升序（引擎前向扫描同前提）。
        let lo = frames.partition_point(|f| f.time < start);
        let hi = lo + frames[lo..].partition_point(|f| f.time < end);
        if lo == hi {
            // 序列内无键 → 轨返 0 → 取默认值。
            return Some(src.static_alpha);
        }
        Some(sample_scalar(
            track.line_type,
            &frames[lo..hi],
            start as f32 + frame_t,
        ))
    }

    /// 可见度字节（E-0235 事实㉗量化）；无 alpha 源=None。
    pub fn byte_at(&self, part: usize, seq: usize, t_ms: f32) -> Option<u8> {
        self.alpha_at(part, seq, t_ms).map(visibility_byte)
    }

    /// 部件色基 RGB（E-0303 运行期注记：静态色施加实测——flags&0x2 色记录
    /// 逐分量量化；无源/无色记录=[`COLOR_RGB_DEFAULT`] 恒等白）。
    pub fn base_color_at(&self, part: usize) -> [u8; 3] {
        match self.parts.get(part) {
            Some(Some(src)) => src.base_rgb.unwrap_or(COLOR_RGB_DEFAULT),
            _ => COLOR_RGB_DEFAULT,
        }
    }

    /// 绘制门（E-0274 事实③④：帧字节≠0）。无 alpha 源=[`FRAME_BYTE_DEFAULT`]
    /// （255=恒可见，E-0303 事实②）。
    pub fn visible(&self, part: usize, seq: usize, t_ms: f32) -> bool {
        self.byte_at(part, seq, t_ms).unwrap_or(FRAME_BYTE_DEFAULT) != 0
    }

    /// 当前不可绘部件下标表（审计/诊断面）。
    pub fn hidden_parts(&self, seq: usize, t_ms: f32) -> Vec<usize> {
        (0..self.parts.len())
            .filter(|&i| !self.visible(i, seq, t_ms))
            .collect()
    }
}

/// 标量轨切片采样（帧对定位→[`crate::render::anima::eval_pair`] 分派，
/// E-0276 事实①基表求值；边界=帧值直取——循环路达尾即停的尾帧保持）。
/// **保持型线型（0/默认/>3）的帧 A=时刻 ≤ t 的末帧**（E-0276 事实②前向
/// 扫描 `t(i+1)≤time` 即推进帧对——键时刻上取该键自身值，非前一帧）。
/// 调用前提：`frames` 非空、帧时升序、首分量=alpha。
fn sample_scalar(line_type: u32, frames: &[KeyFrameF32], t: f32) -> f32 {
    debug_assert!(!frames.is_empty());
    let first = || frames[0].values.first().copied().unwrap_or(0.0);
    if frames.len() == 1 || t <= frames[0].time as f32 {
        return first();
    }
    let last = &frames[frames.len() - 1];
    if t >= last.time as f32 {
        return last.values.first().copied().unwrap_or(0.0);
    }
    if !matches!(line_type, 1..=3) {
        let idx = frames.partition_point(|f| f.time as f32 <= t);
        return frames[idx.saturating_sub(1)]
            .values
            .first()
            .copied()
            .unwrap_or(0.0);
    }
    for w in frames.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if t >= a.time as f32 && t <= b.time as f32 {
            let span = (b.time - a.time) as f32;
            let f = if span > 0.0 {
                (t - a.time as f32) / span
            } else {
                0.0
            };
            return crate::render::anima::eval_pair(line_type, a, b, f)
                .first()
                .copied()
                .unwrap_or(0.0);
        }
    }
    last.values.first().copied().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E-0235 事实㉗在档实测值：0→0/0.25→63/0.5→127/1→255。
    #[test]
    fn visibility_byte_anchors() {
        assert_eq!(visibility_byte(0.0), 0);
        assert_eq!(visibility_byte(0.25), 63);
        assert_eq!(visibility_byte(0.5), 127);
        assert_eq!(visibility_byte(1.0), 255);
        assert_eq!(visibility_byte(-1.0), 0, "负值 clamp 到 0");
        assert_eq!(visibility_byte(2.0), 255, "超界 clamp 到 1");
        assert_eq!(visibility_byte(f32::NAN), 0);
        // floor 级：不足 1/255 的 alpha 量化为 0 ⇒ 不可见；0.01→2（2.55→2）。
        assert_eq!(visibility_byte(0.001), 0);
        assert_eq!(visibility_byte(0.01), 2);
        assert_eq!(visibility_byte(0.75), 191);
    }
}
