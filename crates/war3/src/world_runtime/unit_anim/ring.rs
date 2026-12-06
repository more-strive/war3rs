//! 序列请求的旗位、环记录与候选解析（E-0332 落码契约 3；事实③④）。
//!
//! 证据契约（S7 pins、A12 pins；E1–E9、D 节执行）：
//! - **旗位**（入口 `旗 &= 0xffffff`）：bit0／bit1 `(旗&3)==0`＝替换当前记录、`≠0`＝排队入队（bit1 另使记录在
//!   「入队前环尾记录为循环」时仍保留）；bit2 精确门；bit3 只留首候选；bit4／bit5 极端权重过滤（留最大／留最小；
//!   同给先最大后最小）；bit6 随机起步；bit7 初始化后通知 `vt[0x2c](1.0f)`；bit8／bit9 初始化时经 CAnim 旗 0x10
//!   保存／恢复（E-0336 ⑦：入口保存、置序前实参 `bit8 ∧ ¬bit9`、置序后实参＝保存值≠0）；bit10 队尾：非循环播完时
//!   即使队深 ≤1 也弹头；bit11 置精灵旗标 0x800；bit12 替换路的保队换头支（E-0336 ⑦ 定谳：换头、保头旗、保尾；
//!   无 bit12＝截到深 1）。
//! - **排队判据**（E-0336 ⑦ 定谳）＝入队前环尾记录首候选的循环性（非循环 ⇒ 保留新记录；循环且无 bit1 ⇒ 新记录当场弹出）。
//! - **环记录**（0x1c 步）：+0 旗＝`旗 & 0xfc0`（低两位与 bit2／3／4／5 不入记录）、+4 请求首词 id（按索引请求为 −2）、
//!   +0xc 候选数、+0x10 候选数组指针（**媒体序列号**，非词 id）。
//! - **候选**＝E-0306 事实⑲ 匹配核（有序位图 `(mask,−extra)` 最大化＋主词必中门＋精确门＋同分同词过滤）在单位词表上的
//!   复核（`glue::seqreq::match_candidates`，只引不改）＋极端权重过滤（`FUN_6f1a2300`）＋首候选截断（A12 bit3）。

pub use crate::glue::seqreq::{
    FLAG_EXACT, FLAG_MAX_WEIGHT, FLAG_MIN_WEIGHT, RECORD_FLAG_COMPLETED_HOLD, RECORD_FLAG_MASK,
};

/// 入口掩码：`旗 &= 0xffffff`（bit24 及以上不入请求语义）。
pub const REQUEST_FLAG_MASK: u32 = 0x00ff_ffff;
/// 排队判据位：`(旗 & 3) == 0` 替换、`≠0` 入队。
pub const FLAG_QUEUE_BITS: u32 = 0x3;
/// 请求旗 bit1：入队前环尾记录为循环时仍保留记录（E6／E7：旗 1 被弃、旗 2 恒入队）。
pub const FLAG_FORCE_LOOP_ENQUEUE: u32 = 0x2;
/// 请求旗 bit3：只留首候选（向量截到 1）。
pub const FLAG_FIRST_CANDIDATE_ONLY: u32 = 0x8;
/// 请求旗 bit6：随机起步（初始化时置序列时刻，`FUN_6f77a370`；G5）。
pub const FLAG_RANDOM_START: u32 = 0x40;
/// 请求旗 bit7：初始化后通知 `vt[0x2c](1.0f)`（速率通知）。
pub const FLAG_RATE_NOTIFY: u32 = 0x80;
/// 请求旗 bit8：初始化时经 CAnim 旗 0x10 保存（`FUN_6f134be0`；E-0336 ⑦——置序前恢复实参＝bit8 ∧ ¬bit9）。
pub const FLAG_SAVE_0X100: u32 = 0x100;
/// 请求旗 bit9：初始化时经 CAnim 旗 0x10 恢复（`FUN_6f1330d0`；置序后恢复实参＝保存值≠0）。
pub const FLAG_RESTORE_0X200: u32 = 0x200;
/// 请求旗 bit10：队尾——非循环播完时即使队深 ≤1 也弹头（否则打滞留标）。
pub const FLAG_POP_AT_END: u32 = 0x400;
/// 请求旗 bit11：初始化时置精灵旗标 0x800。
pub const FLAG_SPRITE_0X800: u32 = 0x800;
/// 请求旗 bit12：替换路的**保队换头**支（E-0336 ⑦ 定谳）——环头内容换为新请求、环头旗保持旧值、尾保留；
/// 无 bit12 的替换路＝截到深 1（旧头弃、新记录独占）。切换重发体 `FUN_6f677dd0` 以此旗重发主标签。
pub const FLAG_KEEP_TAIL_0X1000: u32 = 0x1000;
/// 序列初始化体收尾清除的记录旗掩码（`and ecx, 0xfffff53f`）。
pub const INIT_CLEARED_FLAGS: u32 = 0xac0;
/// 按索引请求的环记录首 id（`−2`；替换路不通知——与未初始化序列字 0xfffe 同值）。
pub const BY_INDEX_FIRST_ID: i32 = -2;
/// 序列字：待初始化（装载终化、替换请求、队尾推进后）。
pub const SEQ_WORD_PENDING: u16 = 0xfffe;
/// 序列字：环空（初始化体见环深 0 时置，并置 SEQS[0]）。
pub const SEQ_WORD_EMPTY: u16 = 0xffff;

/// 一条环记录（事实④布局）：`flags`（含 `0xfc0` 位与 `0x1000000` 滞留标）、`first_id`（+4＝槽 8 的通知值）、
/// 候选媒体序列号列表（升序）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingRecord {
    pub flags: u32,
    pub first_id: i32,
    pub candidates: Vec<usize>,
}

/// 候选解析＝匹配核＋极端权重过滤＋首候选截断；零匹配＝空表（环不变、返 0.0——引擎在深队列上另有
/// `(旗&3)==0 ∧ 深>1 ⇒ 弹尾至深 1` 支，未落，见模头）。
pub fn resolve_candidates(media: &super::media::UnitMedia, ids: &[u32], flag: u32) -> Vec<usize> {
    let mut cands =
        crate::glue::seqreq::match_candidates(&media.id_sets(), ids, flag & FLAG_EXACT != 0);
    if cands.is_empty() {
        return cands;
    }
    if flag & (FLAG_MAX_WEIGHT | FLAG_MIN_WEIGHT) != 0 {
        let weights = media.weights();
        crate::glue::seqreq::filter_by_weight_flag(&mut cands, &weights, flag);
    }
    if flag & FLAG_FIRST_CANDIDATE_ONLY != 0 {
        cands.truncate(1);
    }
    cands
}
