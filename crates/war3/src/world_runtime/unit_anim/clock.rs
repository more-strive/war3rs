//! CAnim 动画对象时钟（E-0332 落码契约 5／8；事实⑤⑦⑧）。
//!
//! 证据契约（A6–A9／A13 pins；G1–G11 逐帧执行读数）：
//! - **对象布局**（E-0302 事实①）：+0x8 逐序列 0x10 时间记录数组 `{+0 当前时刻,+4 激活字}`、+0xc 序列数、
//!   +0x48 速率、+0x4c 上次钟值、+0x50 本次 delta、+0x54 旗标、+0x58 态字节（＝媒体序列号）。
//! - **装载复位 `FUN_6f7781c0`**：`[+0x4c]`＝帧钟槽当时值、旗 `&= ~0x41`、逐序列记录清零。
//! - **置序体 `FUN_6f77b8e0(序列号, 旗)`**：门 `序列号 < 序列数`；旗含 8 ⇒ `[+0x54] |= 0x20`（该帧 dt=0）；
//!   `[+0x58]＝序列号`、`[+0x54] |= 0x40`；新序列时间记录 +4 加一；收尾清旗 bit0／bit2。
//! - **显式时间推进核 `FUN_6f77a1e0(now)`**：旗 bit0x20 ⇒ dt_f=0 并清位，否则 `dt_f = float32(int32(now−[+0x4c]))×1.0f`；
//!   `[+0x4c]=now`（恒写）；`[+0x54] |= [0x6fbee63c]`（全局 OR 掩码；`FUN_6f77a400(ecx≠0)` 置 bit3）；旗含 bit3 ⇒
//!   delta=0，否则 `r = 速率×dt_f`、**`delta = r>0 ? trunc(r+0.5f) : −trunc(0.5f−r)`**（半数远离零，全程 float32）；
//!   `[+0x50]=delta`；旗含 0x80 ⇒ 推进全局序列钟。
//! - **全局序列钟 `FUN_6f77b8a0(动画对象, delta)`**：`钟[i] = (u32)(钟[i]+delta) % 时长[i]`（无符号除法——负 delta 按
//!   2³² 回绕后取模）；时长 0 ⇒ 不除、写 0。初值 [0,0]；Reset 不清。
//! - **真取模体 `FUN_6f77be00`**：复用 [`crate::math::true_mod::true_mod`]（只引不改；
//!   2026-12-07 架构刀 R3 自 `render::anima_seqclock` 下沉，消 sim→render 反向依赖）。

use crate::math::true_mod::true_mod;

use super::media::UnitMedia;

/// 旗 bit3：delta=0（`FUN_6f12f6e0` 暂停置位；全局 OR 掩码的冻结位同值）。
pub const ANIM_FLAG_PAUSED: u32 = 0x8;
/// 全局 OR 掩码的冻结位（`FUN_6f77a400`：ecx≠0 置位、ecx=0 清除）。
pub const OR_MASK_FREEZE: u32 = ANIM_FLAG_PAUSED;
/// 旗 bit5：本帧 dt_f=0 并清位（置序体第三参含 8／随机起步置时刻体）。
pub const ANIM_FLAG_ZERO_DT: u32 = 0x20;
/// 旗 bit4：保存／恢复体 `FUN_6f134be0`／`FUN_6f1330d0` 的载荷位（E-0336 ⑦；请求旗 bit8／bit9 经初始化体驱动）。
pub const ANIM_FLAG_SAVE_RESTORE: u32 = 0x10;
/// 旗 bit6：已有当前序列（置序体置位；Reset 清）。
pub const ANIM_FLAG_HAS_SEQ: u32 = 0x40;
/// 旗 bit7：推进全局序列钟（构造期常量；本面＝有全局序列即置，G9 口径）。
pub const ANIM_FLAG_HAS_GLOBALS: u32 = 0x80;
/// 时间记录 +4 的 bit31（非循环序列命界停活位；置后首次命界才再回调）。
pub const TIME_WORD_ENDED: u32 = 0x8000_0000;
/// 激活字门掩码：+4 低 31 位为 0 ⇒ 回绕核返 1（不推进）。
pub const TIME_WORD_ACTIVE_MASK: u32 = 0x7fff_ffff;

/// 逐序列时间记录 `{+0 当前时刻（区间起点＋帧内时间）, +4 激活字}`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeqTimeRecord {
    pub time_ms: i32,
    pub word: u32,
}

/// 单个动画对象的时钟（CAnim 的消费面形）。
#[derive(Debug, Clone, PartialEq)]
pub struct AnimClock {
    /// `[+0x48]` 播放速率。
    pub rate: f32,
    /// `[+0x4c]` 上次钟值。
    pub last_ms: i32,
    /// `[+0x50]` 本次 delta。
    pub delta_ms: i32,
    /// `[+0x54]` 旗标。
    pub flags: u32,
    /// `[+0x58]` 态字节＝媒体序列号。
    pub seq: u8,
    /// `[+8]` 逐序列时间记录。
    pub times: Vec<SeqTimeRecord>,
    /// GLBS 全局序列时长表（数据段 +0x20）。
    pub global_durs: Vec<u32>,
    /// `[+0x5c]` 全局序列时间数组（每对象一份）。
    pub global_times: Vec<u32>,
}

impl AnimClock {
    /// 装载复位 `FUN_6f7781c0`：`[+0x4c]＝load_clock_ms`（帧钟槽当时值）、旗清（含 0x80 仅当有全局序列——G9 口径）、
    /// 逐序列记录清零、态字节 0。
    pub fn reset(media_len: usize, global_durs: &[u32], load_clock_ms: i32) -> Self {
        Self {
            rate: 1.0,
            last_ms: load_clock_ms,
            delta_ms: 0,
            flags: if global_durs.is_empty() {
                0
            } else {
                ANIM_FLAG_HAS_GLOBALS
            },
            seq: 0,
            times: vec![
                SeqTimeRecord {
                    time_ms: 0,
                    word: 0
                };
                media_len
            ],
            global_durs: global_durs.to_vec(),
            global_times: vec![0; global_durs.len()],
        }
    }

    /// 当前媒体序列号（态字节 `[+0x58]`）。
    pub fn seq(&self) -> usize {
        usize::from(self.seq)
    }

    /// 当前序列时间记录的绝对时刻。
    pub fn time_ms(&self) -> Option<i32> {
        self.times.get(self.seq()).map(|r| r.time_ms)
    }

    /// 当前序列时间记录的激活字。
    pub fn word(&self) -> Option<u32> {
        self.times.get(self.seq()).map(|r| r.word)
    }

    /// 速率写体 `FUN_6f77a500`（经 `FUN_6f12fb80` 自 `[精灵+0x190]`）。
    pub fn set_rate(&mut self, rate: f32) {
        self.rate = rate;
    }

    /// 暂停开关 `FUN_6f77a420`（`FUN_6f12f6e0(edx≠0)` 置 CAnim 旗 bit8 ⇒ delta=0；`[+0x4c]` 仍取当前毫秒）。
    pub fn set_paused(&mut self, on: bool) {
        if on {
            self.flags |= ANIM_FLAG_PAUSED;
        } else {
            self.flags &= !ANIM_FLAG_PAUSED;
        }
    }

    /// 旗 0x10 保存体 `FUN_6f134be0(模型)`（E-0336 ⑦；G5）：读动画对象旗 `[+0x54]&0x10`
    /// （模型不在 ⇒ 0——产品恒有动画对象）。
    pub fn save_flag_0x10(&self) -> u32 {
        self.flags & ANIM_FLAG_SAVE_RESTORE
    }

    /// 旗 0x10 恢复体 `FUN_6f1330d0(模型, edx)`（E-0336 ⑦；G5）：门 `[+0x54]&0x80` 清 ⇒ 返 0、不动旗；
    /// 门开 ⇒ edx≠0 置 0x10（另搬运旁数据 +0x64..+0x74——不在本面）、edx==0 清 0x10（另清旁数据），返 1。
    pub fn restore_flag_0x10(&mut self, set: bool) -> u32 {
        if self.flags & ANIM_FLAG_HAS_GLOBALS == 0 {
            return 0;
        }
        if set {
            self.flags |= ANIM_FLAG_SAVE_RESTORE;
        } else {
            self.flags &= !ANIM_FLAG_SAVE_RESTORE;
        }
        1
    }

    /// 置序体 `FUN_6f77b8e0(序列号, 旗)`（经模型置序体 `FUN_6f77a4a0` 的单位路径；媒体序列号恒等映射）。
    ///
    /// 新序列记录 +4 加一。旧记录减一以「已有当前序列（旧旗含 0x40）」为门：首选（含自构造态 0 选中 SEQS[0]）只加不减
    /// ——G4 首选 SEQS[0] 的计数字读数为 1；无门或「新旧异号才减」两种读法在「选 k≠0 后再选 SEQS[0]」下使其计数归 0
    /// 而冻结，与 E-0302 事实㉔「旧旗含 0x40」同门，不取。相位携带（两序列 0x8c 记录旗 bit1 同置）与旗 0x80 的
    /// 覆盖值数组写入不在本面。
    pub fn set_sequence(&mut self, media: &UnitMedia, seq: usize, flags: u32) {
        if seq >= media.len() || seq >= self.times.len() {
            return;
        }
        if flags & 0x8 != 0 {
            self.flags |= ANIM_FLAG_ZERO_DT;
        }
        let old = self.seq();
        self.seq = seq as u8;
        let had_current = self.flags & ANIM_FLAG_HAS_SEQ != 0;
        self.flags |= ANIM_FLAG_HAS_SEQ;
        self.times[seq].word = self.times[seq].word.wrapping_add(1);
        if had_current && old < self.times.len() {
            self.times[old].word = self.times[old].word.wrapping_sub(1);
        }
        self.times[seq].time_ms = media.seqs[seq].start_ms as i32;
        // 收尾 `and [+0x54], 0xfffffffa`（清 bit0 已求值旗与 bit2）。
        self.flags &= !0x5;
    }

    /// 置序列时刻体 `FUN_6f77a370(序列号, 计数)`（随机起步）：旗 `|= 0x20`（置位帧不推进）、该序列时间记录＝区间起点＋计数。
    pub fn set_sequence_time(&mut self, media: &UnitMedia, seq: usize, offset_ms: i32) {
        if seq >= media.len() || seq >= self.times.len() {
            return;
        }
        self.flags |= ANIM_FLAG_ZERO_DT;
        self.times[seq].time_ms = (media.seqs[seq].start_ms as i32).wrapping_add(offset_ms);
    }

    /// 全局序列钟推进体 `FUN_6f77b8a0(动画对象, delta)`：`钟[i] = (u32)(钟[i]+delta) % 时长[i]`；时长 0 ⇒ 写 0。
    pub fn advance_global_clocks(&mut self, delta_ms: i32) {
        for (t, &dur) in self.global_times.iter_mut().zip(&self.global_durs) {
            *t = global_clock_step(*t, delta_ms, dur);
        }
    }
}

/// 全局钟一步（无符号除法语义）。
pub fn global_clock_step(time_ms: u32, delta_ms: i32, dur_ms: u32) -> u32 {
    if dur_ms == 0 {
        0
    } else {
        time_ms.wrapping_add(delta_ms as u32) % dur_ms
    }
}

/// x87 `fisttp`（`FUN_6f7712e0` 的向零截断换算）：越界／NaN ⇒ 0x80000000（整数不定值）。
fn cvttss2si(x: f32) -> i32 {
    if x.is_nan() || x.trunc() >= 2147483648.0 {
        i32::MIN
    } else {
        x.trunc() as i32
    }
}

/// 推进核的速率取整：`x>0 ⇒ trunc(x+0.5f)`；否则 `−trunc(0.5f−x)`（四舍五入、半数远离零；全程 float32）。
pub fn round_half_away(x: f32) -> i32 {
    if x > 0.0 {
        cvttss2si(x + 0.5)
    } else {
        // `neg eax`（整数值取负；溢出位型同引擎 0x80000000）。
        cvttss2si(0.5 - x).wrapping_neg()
    }
}

/// 回绕核 `FUN_6f77ba30` 的帧内时间折算（i32 域）。
///
/// 返回 `(帧内时间, 是否命界)`：向前播放（速率 ≥0）`t ≥ len` 命界、反向 `t < 0` 命界；非循环 ⇒ 钳 `[0, len]`；
/// 循环 ⇒ [`true_mod`]（`len==0 ⇒ 0`；负的整倍数得 `len`，下一次推进再折回）。
pub fn wrap_frame(t_ms: i32, len_ms: i32, looping: bool, forward: bool) -> (i32, bool) {
    let hit = if forward { t_ms >= len_ms } else { t_ms < 0 };
    let frame = if looping {
        true_mod(i64::from(t_ms), i64::from(len_ms)) as i32
    } else if t_ms < 0 {
        0
    } else if t_ms > len_ms {
        len_ms
    } else {
        t_ms
    };
    (frame, hit)
}
