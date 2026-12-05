//! 单位媒体记录（E-0332 落码契约 2；事实③「媒体记录」）。
//!
//! 证据契约：模型装载时媒体构造体 `FUN_6f1a16d0` 为 SEQS 每序列建一条 0x1c 步记录——
//! +0x10 旗（位 0＝SEQS nonLooping）、+0x14 时长（float，秒＝`(end−start)` 按 u32 回绕后 /1000 的
//! 正确舍入）、+0x18 权重（`FUN_6f7852b0` 运行时换算 `1.0f / (float)pow(2.0, rarity)`）、候选 id 集＝
//! 媒体侧分词所得（升序）。验收＝真实构造体 × 生效语料 742 件 5131 条逐条对拍（emu C1–C4）。

use crate::glue::seqreq::rarity_to_weight;
use crate::model::MdlxModel;

use super::wordtable::media_id_set;

/// 单条媒体序列记录。
#[derive(Debug, Clone, PartialEq)]
pub struct UnitSeqMeta {
    /// 候选标签 id 集（媒体侧分词；升序；空集＝整名首词即表外——永不命中）。
    pub ids: Vec<u32>,
    /// SEQS nonLooping 位 0。
    pub non_looping: bool,
    /// SEQS 区间起点（毫秒）。
    pub start_ms: u32,
    /// SEQS 区间终点（毫秒）。
    pub end_ms: u32,
    /// 权重 `1.0f / (float)pow(2.0, rarity)`。
    pub weight: f32,
}

impl UnitSeqMeta {
    /// 由 SEQS 一条记录构造（装载期口径：id 集＝媒体侧分词、权重＝`2^-rarity`）。
    pub fn new(name: &str, start_ms: u32, end_ms: u32, non_looping: bool, rarity: f32) -> Self {
        Self {
            ids: media_id_set(name).ids,
            non_looping,
            start_ms,
            end_ms,
            weight: rarity_to_weight(rarity),
        }
    }

    /// 区间长 `end − start`（毫秒；按 u32 回绕）。
    pub const fn len_ms(&self) -> u32 {
        self.end_ms.wrapping_sub(self.start_ms)
    }

    /// 区间长（i32 域；回绕核 `FUN_6f77ba30` 的 `sub ecx,[区间+0]` 语义）。
    pub const fn len_i32(&self) -> i32 {
        (self.end_ms as i32).wrapping_sub(self.start_ms as i32)
    }

    /// 时长秒＝`(end−start)` u32 回绕后 /1000 的正确舍入 float32（记录 +0x14）。
    ///
    /// f64 商再折 f32：对一切 u32 被除数与除数 1000 恒等于单次正确舍入（n/1000 是 f32 中位点当且仅当
    /// 125 | n，此时值可精确表示）。
    pub fn duration_sec(&self) -> f32 {
        (f64::from(self.len_ms()) / 1000.0) as f32
    }

    /// 循环序列（nonLooping 位清）。
    pub const fn looping(&self) -> bool {
        !self.non_looping
    }
}

/// 单位模型的媒体记录表（下标＝媒体序列号）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UnitMedia {
    pub seqs: Vec<UnitSeqMeta>,
    /// GLBS 全局序列时长表（毫秒；动画对象的全局序列钟与全局轨的时长源）。
    pub global_durs: Vec<u32>,
}

impl UnitMedia {
    /// 由已解析的 `MdlxModel` 构造（每序列一条记录＋GLBS 时长表）。
    pub fn from_model(model: &MdlxModel) -> Self {
        Self {
            seqs: model
                .sequences
                .iter()
                .map(|s| {
                    UnitSeqMeta::new(
                        &s.name,
                        s.interval.0,
                        s.interval.1,
                        s.non_looping != 0,
                        s.rarity,
                    )
                })
                .collect(),
            global_durs: model.global_sequences.clone(),
        }
    }

    /// 序列数。
    pub fn len(&self) -> usize {
        self.seqs.len()
    }

    /// 空媒体（请求体对空媒体返 0.0）。
    pub fn is_empty(&self) -> bool {
        self.seqs.is_empty()
    }

    /// 逐序列权重（选序体 `FUN_6f1a2f40` 的下标域＝媒体序列号）。
    pub fn weights(&self) -> Vec<f32> {
        self.seqs.iter().map(|s| s.weight).collect()
    }

    /// 逐序列候选 id 集（匹配核的输入形）。
    pub fn id_sets(&self) -> Vec<Option<Vec<u32>>> {
        self.seqs.iter().map(|s| Some(s.ids.clone())).collect()
    }

    /// 取一条记录（越界 `None`）。
    pub fn get(&self, seq: usize) -> Option<&UnitSeqMeta> {
        self.seqs.get(seq)
    }

    /// GLBS 全局序列时长表。
    pub fn global_durs(&self) -> &[u32] {
        &self.global_durs
    }
}
