//! 世界启动静音带（E-0279 增补⑯①甲：世界启动编排 `FUN_6f1c7fe0` 的入口保存体／出口
//! 恢复体）——AUDIO-W5R 对账核转窗 2026-12-11（AUDIO-W4 缺席登记面①条件落码）。
//!
//! ① 定位：世界启动编排入口把类别位字 bit3（[`SFX`]）的旧值存进栈帧局部
//!    `[ebp-0x18]`，随即关 sfx；出口（含异常展开）按存值回写——世界启动全程（含跑
//!    main）音效静音、退出还原。本模块交付**位字级行为面**（入口保存＋出口恢复一对，
//!    与两体一一对应）；宿主接线（世界启动序列的站位与异常路）归接线窗，见 ④。
//! ② 证据锚：`docs/evidence/e0279.md` 增补⑯①（两寄存器掩码站宿主定谳）＋增补⑯③
//!    （`FUN_6f33d2c0` 三态联动执行台）；静态钉 `evidence/parsers/e0279d_static.py`
//!    `s1_silence_band`（`1a:*`：保存体／恢复体／位读取原语／两调用站／异常展开函子／
//!    调用面）；摘要 `evidence/summaries/e0279d-audio-ev4.txt` L1–6、L78–81、L96–98
//!    （135/135，sha256 `f129e03f…`）；清/置原语与包装钉
//!    `evidence/parsers/e0279c_static_a.py` `s_catbits`（`c:clear-primitive`／
//!    `c:set-primitive`／`c:wrapper`）。
//! ③ 机械转录：
//!    - 位读取原语 `FUN_6f33a240(mask)`＝`mov eax,[0x6fb694a4]; and eax,ecx; ret`
//!      ⇒ 返回 `word & mask` **原值**（无布尔归一）——保存值恒为 0 或 8。
//!    - 入口保存体 `FUN_6f1bb270(&local)`＝`mov ecx,8`→`call FUN_6f33a240`→
//!      `xor edx,edx`→`mov [esi],eax`（`local := word & 8`）→`push 0`→
//!      `lea ecx,[edx+8]`→`call FUN_6f33d2c0`（mask=8、enable=0、栈参 0）＝关 sfx。
//!    - 出口恢复体 `FUN_6f1bd9e0(&local)`＝`mov edx,[ecx]`→`mov ecx,8`→`push 0`→
//!      `call FUN_6f33d2c0`；包装 `test edx,edx`（0x6f33d2c3）⇒ `local` 非零置位／
//!      为零清位；同值零差集早退（清/置两原语 `je`）。
//!    - 两体均经 [`apply`]（`FUN_6f33d2c0` 形）改写位字；差集联动面原样返回
//!      （清臂三连／置臂单站、bit3 差集从动位更新请求——沿用 [`CategoryApply`]）。
//! ④ 未决边界（不补猜）：
//!    - **宿主接线**：位字承载形乙（消费注记十八④ 裁决·audio 台账轮 82）落码后，
//!      世界启动接线走进程单源形 [`save_and_mute_global`]／[`restore_global`]＋
//!      [`SilenceBandGuard`]（`bin/game_client/world_build.rs::step_9_world_start_and_finish`
//!      带块：begin_world 成功后入带／4.2 挂载＋相机＋4.5 main 带内／全出口恢复；
//!      开跑站链与 4.3/4.4 相对带界未证＝不入带）。`&mut u32` 局部形保留＝位级
//!      契约承载（引擎单帧局部镜像；既有套件沿守）。
//!    - 带内再次进入（同帧两次保存）与恢复值重复使用无在档向量（引擎保存值为单帧
//!      局部）；bit3 清是否掐断正在播的样本＝[`apply`] 既有未决；bit3 差集从动位级
//!      沿 [`CategoryApply::driver_update`] 既有口径；运行期行为归 TR-HARNESS。

use super::{apply, CategoryApply, SFX};

/// 世界启动编排本体（两调用站宿主；E-0211 J3 正名）。
pub const WORLD_START: u32 = 0x6f1c_7fe0;
/// 位读取原语 `FUN_6f33a240`。
pub const FN_BIT_GETTER: u32 = 0x6f33_a240;
/// 入口保存体 `FUN_6f1bb270`。
pub const FN_SAVE: u32 = 0x6f1b_b270;
/// 出口恢复体 `FUN_6f1bd9e0`。
pub const FN_RESTORE: u32 = 0x6f1b_d9e0;
/// 位字改写包装 `FUN_6f33d2c0`（`test edx,edx`@0x6f33d2c3——两体共用的清/置入口）。
pub const FN_APPLY_WRAPPER: u32 = 0x6f33_d2c0;
/// 保存调用站（世界初始化 `FUN_6f76e960` 之前、`FUN_6f339520(0)` 之后）。
pub const SAVE_CALL_SITE: u32 = 0x6f1c_802e;
/// 恢复调用站（credits 四图检查／跑 main 之后）。
pub const RESTORE_CALL_SITE: u32 = 0x6f1c_83e0;
/// 异常展开函子（`lea ecx,[ebp-0x18]; jmp 0x6f1bd9e0`——异常路亦还原）。
pub const UNWIND_FUNCLET: u32 = 0x6f8b_de40;

/// 入口保存体产物：进入时的 `word & SFX`（栈帧局部 `[ebp-0x18]`）。**原值承载**
/// （`mov [esi],eax` 无布尔归一）——取值恒为 0 或 8。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedSfxBit {
    /// `word & SFX`。
    raw: u32,
}

impl SavedSfxBit {
    /// 位读取原语 `FUN_6f33a240(SFX)`＝`word & 8`。
    pub fn read(word: u32) -> Self {
        Self { raw: word & SFX }
    }

    /// 保存原值（0 或 8；恢复体 `mov edx,[ecx]` 的 `edx` 实参）。
    pub fn raw(self) -> u32 {
        self.raw
    }

    /// 保存值非零＝进入时 sfx 开（包装 `test edx,edx`）。
    pub fn was_enabled(self) -> bool {
        self.raw != 0
    }
}

/// 入口保存体 `FUN_6f1bb270(&local)`：先存 `word & SFX`，再经 [`apply`]
/// （`FUN_6f33d2c0(8, 0, 0)`）关 sfx。返回（保存值，清位的差集联动面）。
pub fn save_and_mute(word: &mut u32) -> (SavedSfxBit, CategoryApply) {
    let saved = SavedSfxBit::read(*word);
    let applied = apply(word, SFX, false);
    (saved, applied)
}

/// 出口恢复体 `FUN_6f1bd9e0(&local)`：以保存值为 `enable` 经 [`apply`] 回写 bit3——
/// 进入时 sfx 开则置位、已关则清位（同值零差集不写回）；带内其他位不受影响。
pub fn restore(word: &mut u32, saved: SavedSfxBit) -> CategoryApply {
    apply(word, SFX, saved.was_enabled())
}

// ---------------------------------------------------------------------------
// 进程单源形（承载形乙·E-0279 消费注记十八④ 裁决·audio 台账轮 82 接线面）
// ---------------------------------------------------------------------------

/// 入口保存体对进程单源（[`save_and_mute`] 同形，位字为 [`super::word`]）。
pub fn save_and_mute_global() -> (SavedSfxBit, CategoryApply) {
    let mut w = super::word();
    let out = save_and_mute(&mut w);
    super::set_word(w);
    out
}

/// 出口恢复体对进程单源（[`restore`] 同形）。
pub fn restore_global(saved: SavedSfxBit) -> CategoryApply {
    let mut w = super::word();
    let out = restore(&mut w, saved);
    super::set_word(w);
    out
}

/// 世界启动静音带守卫（全出口恢复承载＝异常展开函子 [`UNWIND_FUNCLET`] 的产品
/// 对位）：[`SilenceBandGuard::enter`]＝保存站（存 `word & SFX` 原值＋清 bit3），
/// `Drop`＝恢复站（按保存值回写 bit3，同值零差集早退）——正常块尾／`return`
/// 早退／panic 展开三路各恰好一次恢复＝引擎「全出口还原 bit3」形态（消费注记
/// 十八①：恢复站 0x6f1c83e0＋展开函子 0x6f8bde40 尾跳恢复体）。
#[derive(Debug)]
pub struct SilenceBandGuard {
    saved: Option<SavedSfxBit>,
}

impl SilenceBandGuard {
    /// 入带（保存站 [`FN_SAVE`] 产品对位）。
    pub fn enter() -> Self {
        let (saved, _applied) = save_and_mute_global();
        Self { saved: Some(saved) }
    }
}

impl Drop for SilenceBandGuard {
    fn drop(&mut self) {
        if let Some(saved) = self.saved.take() {
            let _applied = restore_global(saved);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_value_is_raw_masked_bit_not_boolean() {
        assert_eq!(SavedSfxBit::read(0xffff_ffff).raw(), 0x8);
        assert_eq!(SavedSfxBit::read(0xffff_fff7).raw(), 0x0);
        assert_eq!(SavedSfxBit::read(0xffff_fff7 | 0x8).raw(), 0x8);
    }

    #[test]
    fn mute_then_restore_round_trips_bit3_only() {
        let mut word = 0xffff_ffff;
        let (saved, muted) = save_and_mute(&mut word);
        assert!(saved.was_enabled());
        assert_eq!((muted.cleared, muted.raised, word), (0x8, 0, 0xffff_fff7));
        let restored = restore(&mut word, saved);
        assert_eq!(
            (restored.cleared, restored.raised, word),
            (0, 0x8, 0xffff_ffff)
        );
    }

    #[test]
    fn already_muted_entry_is_noop_and_stays_muted() {
        let mut word = 0xffff_fff7;
        let (saved, muted) = save_and_mute(&mut word);
        assert_eq!(saved.raw(), 0);
        assert!(!muted.changed());
        let restored = restore(&mut word, saved);
        assert!(!restored.changed());
        assert_eq!(word, 0xffff_fff7);
    }
}
