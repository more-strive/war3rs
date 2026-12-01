//! 几何集动画可见度消费面（GEOA alpha → 部件可见度字节 → 绘制门）。
//!
//! **证据契约（逐环在库，本面只做消费）**：
//! - 解析=`crate::model::GeosetAnimation`（E-0235 刀8：GEOA 无 gen 核，
//!   `[incl][alpha][flags][color][geosetId]`+KGAC/KGAO）。
//! - **KGAO 采样＝标量族采样核**（E-0302 第 57 轮落码契约 3／5；采样体
//!   `FUN_6f77a940(track, 1.0, out)`→`FUN_6f789eb0`→`FUN_6f77a720`；2026-11-27
//!   菜单第 58 轮刀②消费 [`crate::render::anima::sample_scalar`]）：帧范围＝游标
//!   单调闭区间（契约 1）；域内无键 ⇒ 缺省 **1.0f**（非 GEOA 静态值——菜单语料
//!   GEOA 静态 alpha 全 1，两读法同值）；末键后回绕首键插值；全局轨取累加钟
//!   time_g、回绕跨度负则＋当前序列长（非全局时长）。零键轨／无轨 ⇒ 引擎不写
//!   （本面保持 GEOA 静态 alpha）。此前为半开区间＋尾保持的工程承载。
//! - 每序列时间存「区间起点+帧内时间」；推进/回绕=E-0302 落码契约（循环序列帧内
//!   mod 区间长〔真模〕；非循环钳尾停活）；序列选择=装载不选（态字节清零 ⇒
//!   SEQS[0]，E-0302 事实①②③）——**范围经 E-0306 增补节勘正收窄：限背景
//!   模型**；角层模型的序列由胶合代码按屏请求（`FUN_6f186590` 旗 0 替换/旗 1
//!   入队，E-0306 事实⑧⑩⑭），活动序列＝请求队列头（`set_active_sequence`，
//!   2026-12-01 M9 消费刀）。
//! - 量化=E-0235 事实㉗（`FUN_6f77c440` 位型式：clamp[0,1] → ×255.0+512.0 → 浮点
//!   位型 `SHR 0xe` 取低字节；在档实测 0→0/0.25→63/0.5→127/1→255）。
//!   **引证更正（2026-11-27）**：`FUN_6f77c440` 本体＝KMTA 层 alpha→帧字节写方
//!   （E-0303 第 56 轮事实⑱），不是 KGAO 通道；KGAO 的引擎消费端＝色基条目 +3
//!   （E-0303 第 52 轮契约 7）。本面「KGAO 采样→字节→部件绘制门」是第 44 轮消费刀
//!   的工程接线，量化沿同一公式。
//! - 绘制门=E-0274 事实③④：帧字节≠0——字节 0 的部件整体不进绘制（菜单语料材质
//!   全单层=部件级门等价趟级门）。
//!
//! **边界（如实，未证处不外推）**：
//! - 菜单语料生效面：8 模型 SEQS[0] 内 KGAO 零端点键、零全局轨（e0302.md 第 56 轮
//!   语料对合 (b)）⇒ 闭区间／回绕／累加钟三项读法差在菜单态不显现。
//! - 0<alpha<1 的半透明施加（帧字节→混合）未消费——菜单语料 KGAO 键值仅 {0,1}，
//!   本面只落二元门。

use crate::model::{KeyTrackF32, MdlxModel};
use crate::render::anima::{frame_ranges, sample_scalar, SeqTime, TrackRange};

/// `globalSeqId==0xffffffff`=非全局序列（轨头模板，E-0235 事实⑦）。
pub const GSEQ_NONE: u32 = 0xffff_ffff;

/// KGAO 路采样缺省（E-0302 第 57 轮契约 3：`FUN_6f77a940` 实参 1.0f——非 GEOA
/// 静态值）。
pub const KGAO_SAMPLE_DEFAULT: f32 = 1.0;

/// 无 GEOA 记录/无轨部件的帧字节缺省（E-0303 事实②：无轨取缺省 1.0
/// （0x3f800000）→量化 255=恒可见；色基面同源恒等白=FUN_6f12ae10 dword0/1=
/// 0xffffffff）。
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
    /// SEQS 逐条区间 `(start,end)`（帧范围构造的序列表）。
    intervals: Vec<(u32, u32)>,
    /// 逐部件 KGAO 轨的逐序列帧范围（E-0302 契约 1，装载期构造；无轨／全局轨=None）。
    ranges: Vec<Option<Vec<TrackRange>>>,
    /// GLBS 全局序列时长表（毫秒）。
    global_sequences: Vec<u32>,
}

impl GeosetAlphaTable {
    /// 以模型建（`part_geosets`=逐部件 geoset 下标，`ModelMesh::part_geoset`）。
    pub fn build(model: &MdlxModel, part_geosets: &[u32]) -> Self {
        let intervals: Vec<(u32, u32)> = model.sequences.iter().map(|s| s.interval).collect();
        let parts: Vec<Option<GeosetAlpha>> = part_geosets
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
        // 非全局 KGAO 轨的逐序列帧范围（E-0302 契约 1）；全局轨不建。
        let ranges = parts
            .iter()
            .map(|p| {
                p.as_ref()
                    .and_then(|src| src.track.as_ref())
                    .filter(|k| k.global_seq_id == GSEQ_NONE)
                    .map(|k| frame_ranges(&k.frames, &intervals))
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
            intervals,
            ranges,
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
        self.sequences.get(seq).map(|&(start, end, _)| (start, end))
    }

    /// 序列区间与循环位（E-0302 时钟契约的钟参数源——[`super::SeqClock`] 的
    /// 区间输入；采样语义见 [`Self::alpha_at`]，本访问器只读）；越界=None。
    pub fn sequence_span(&self, seq: usize) -> Option<super::SequenceSpan> {
        self.sequences
            .get(seq)
            .map(|&(start, end, looping)| super::SequenceSpan::new(start, end, looping))
    }

    /// GLBS 全局序列时长表（毫秒；[`super::SeqClock::reset_at_phase_with_globals`]
    /// 的构造输入）。
    pub fn global_sequences(&self) -> &[u32] {
        &self.global_sequences
    }

    /// 序列帧内时间（E-0302 落码契约）：循环=真模回绕 `t mod len`
    /// （len=0 → 0）；非循环=钳尾（停活）；无该序列=None。
    pub fn sequence_frame_time(&self, seq: usize, t_ms: f32) -> Option<f32> {
        Some(self.frame_time(seq, t_ms as i64)? as f32)
    }

    /// [`Self::sequence_frame_time`] 的整数毫秒域形。
    fn frame_time(&self, seq: usize, t_ms: i64) -> Option<i64> {
        let &(_, _, looping) = self.sequences.get(seq)?;
        let (start, end) = self.sequence_interval(seq)?;
        let len = i64::from(end.saturating_sub(start));
        Some(if looping {
            t_ms.rem_euclid(len.max(1))
        } else {
            t_ms.clamp(0, len)
        })
    }

    /// 部件在序列 `seq`、帧内时刻 `frame_ms`（该序列帧内毫秒）的 GEOA alpha；
    /// `global_times`＝逐全局序列累加钟 time_g（[`super::SeqClock::global_times`]，
    /// 与 [`Self::global_sequences`] 同序）。None=无 alpha 源（恒可见）；采样口径见
    /// 模块头证据契约（E-0302 第 57 轮契约 1／3／5）。
    pub fn alpha_at(
        &self,
        part: usize,
        seq: usize,
        frame_ms: i64,
        global_times: &[u32],
    ) -> Option<f32> {
        let src = self.parts.get(part)?.as_ref()?;
        let Some(track) = &src.track else {
            // 无轨：引擎不采样（不写）——保持 GEOA 静态 alpha。
            return Some(src.static_alpha);
        };
        if track.frames.is_empty() {
            // 零键轨：采样体返 0 不写——保持静态值。
            return Some(src.static_alpha);
        }
        let (seq_idx, t_abs) = match self.sequences.get(seq) {
            Some(&(start, _, _)) => (seq, i64::from(start) + self.frame_time(seq, frame_ms)?),
            None => {
                // 无序列表：伪范围全键、裸时间采样（语料外形态的结构化承载）。
                (0, frame_ms)
            }
        };
        let empty: &[TrackRange] = &[];
        let ranges = self
            .ranges
            .get(part)
            .and_then(Option::as_deref)
            .unwrap_or(empty);
        sample_scalar(
            track,
            ranges,
            &self.intervals,
            &SeqTime {
                seq: seq_idx,
                t_abs,
                global_durs: &self.global_sequences,
                global_times,
            },
            KGAO_SAMPLE_DEFAULT,
        )
    }

    /// 可见度字节（E-0235 事实㉗量化）；无 alpha 源=None。
    pub fn byte_at(
        &self,
        part: usize,
        seq: usize,
        frame_ms: i64,
        global_times: &[u32],
    ) -> Option<u8> {
        self.alpha_at(part, seq, frame_ms, global_times)
            .map(visibility_byte)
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
    pub fn visible(&self, part: usize, seq: usize, frame_ms: i64, global_times: &[u32]) -> bool {
        self.byte_at(part, seq, frame_ms, global_times)
            .unwrap_or(FRAME_BYTE_DEFAULT)
            != 0
    }

    /// 当前不可绘部件下标表（审计/诊断面）。
    pub fn hidden_parts(&self, seq: usize, frame_ms: i64, global_times: &[u32]) -> Vec<usize> {
        (0..self.parts.len())
            .filter(|&i| !self.visible(i, seq, frame_ms, global_times))
            .collect()
    }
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
