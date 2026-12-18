//! 声音选项类别位字 `DAT_6fb694a4` 证据契约（E-0279 增补⑮/⑯③ × E-0129 事实③④⑦ × E-0127 音频臂）。
//!
//! ① 定位：七条音频偏好（positional/environmental/music/sfx/ambient/movement/unit）
//!    经 `FUN_6f023310` 音频臂折算为类别位掩码，写 `FUN_6f3399d0`（清位）/`FUN_6f339a60`
//!    （置位）两个写站，播放侧各门按位判读。
//! ② 证据锚：
//!    - 位↔偏键跳表与初值：`docs/evidence/e0279.md` 增补⑮（掩码集
//!      `{1,2,8,0x10,0x20,0x200,0x400}`；`0x40/0x80` 无偏好站亦无直接写站）；
//!      摘要 `evidence/summaries/e0279c-audio-ev3.txt` ⑥、
//!      `evidence/summaries/e0279d-audio-ev4.txt`（135/135，sha256 `f129e03f…`）。
//!    - 七臂原始字节：`evidence/summaries/e0300-w44g-cliffskirt-probe.txt` 7122–7420 行
//!      `FUN_6f023310` 反汇编（每臂 `mov edx,[ebp+0xc]`＋`mov ecx,掩码`＋`push 0`＋
//!      `call 0x6f33d2c0`）。
//!    - 写站体与包装：`evidence/parsers/e0279c_static_a.py` `s_catbits`
//!      （`c:clear-primitive`／`c:set-primitive`／`c:wrapper`／`c:file-init-all-on`／
//!      `c:wrapper-callers-13-masks`）。
//!    - 三态联动与消费门真字节：`evidence/parsers/e0279d_bench.py` `t7`（7 掩码 ×
//!      清/置位字终值、差集从动、bit9 双态 `FUN_6f339290` ecx=0/1）、`t8`（bc20/b670/b890）。
//!    - 播放侧门序：`docs/evidence/e0129.md` 事实③（bit3 门→bit8 直配）、
//!      事实④（bit9 门 ∧ `0x6fb6949c`）、事实⑦（通道类位门）。
//!    - 世界启动静音带两体（增补⑯①甲：`FUN_6f1c7fe0` 入口保存体 `FUN_6f1bb270`／
//!      出口恢复体 `FUN_6f1bd9e0`）：`evidence/parsers/e0279d_static.py`
//!      `s1_silence_band`（`1a:*`）；行为面见 [`silence_band`]。
//! ③ 机械转录：`FUN_6f3399d0` 清位 `word &= ~mask`、`FUN_6f339a60` 置位 `word |= mask`，
//!    两体均先算差集 `old ^ new`，零差集早退；非零才写回并触发联动体（清臂三连
//!    `FUN_6f329770`/`FUN_6f3262c0`/`FUN_6f144700`，置臂 `edx=1`＋`FUN_6f329770`）。
//!    包装 `FUN_6f33d2c0(mask=ecx, enable=edx, 栈参 1 个被 `ret 4` 丢弃)`：
//!    `enable != 0` → 置，`enable == 0` → 清。
//! ④ 未决（不补猜）：从动位字（`FUN_6f33fa20`）仅 bit10 臂有钉值 `8`，其余臂只到
//!    执行台位集区间断言；bit3 清时是否掐断正在播的样本、bit9 置是否就地重播当前曲
//!    均无证据（产品只做门与锁存，见 `AudioDirector::apply_category_pref` 文档）；
//!    真实设备输出归 TR-HARNESS。
//! ⑤ 承载（E-0279 消费注记十八④ 裁决·audio 台账轮 82 落码）：位字存储升**进程级
//!    单源** [`WORD`]（引擎 `DAT_6fb694a4`＝`audio::global::MASTER_FLAGS` 进程全局
//!    同形·文件后备初值 [`WORD_INITIAL`]）；[`AudioDirector.master_flags`](super::AudioDirector)
//!    改为零尺寸视图 [`WordView`]，不再逐实例持有副本。

use std::sync::atomic::{AtomicU32, Ordering};

/// 世界启动静音带（增补⑯①甲：入口保存体／出口恢复体的位字级行为面）。
pub mod silence_band;

/// 文件镜像初值＝全类别开（`e0279c_static_a` `c:file-init-all-on`：`.data` 偏移
/// `0x104A4` 有文件后备；勘正旧「初值 0x7f」读法＝
/// 邻字段 `0x6fb694a0` 错位）。
pub const WORD_INITIAL: u32 = 0xFFFF_FFFF;

/// bit0 `positional`（偏好 0x18）。
pub const POSITIONAL: u32 = 0x1;
/// bit1 `environmental`（偏好 0x19）。
pub const ENVIRONMENTAL: u32 = 0x2;
/// bit3 `sfx`——**音效总门（置=开、清=禁）**；世界启动编排在入口清位＝世界全程
/// 静音、出口回写还原（E-0279 增补⑯①；行为面见 [`silence_band`]），播放核头部门
/// 同此位（E-0129 事实⑤）。
pub const SFX: u32 = 0x8;
/// bit4 `movement`（偏好 0x1f）。
pub const MOVEMENT: u32 = 0x10;
/// bit5 `unit`（偏好 0x20）。
pub const UNIT: u32 = 0x20;
/// bit6：无偏好站亦无直接写站——初态恒开（增补⑮）。
pub const RESERVED_6: u32 = 0x40;
/// bit7：同上恒开。
pub const RESERVED_7: u32 = 0x80;
/// bit8：点击音直配门（`FUN_6f33bc20` bit8 → `FUN_6f32da10(0,0,0,0,0,0)` 全零参播；
/// E-0129 事实③）——无偏好站，初态恒开。
pub const CLICK_DIRECT: u32 = 0x100;
/// bit9 `music`——屏乐门（置=开）；与独立锁存 [`MUSIC_LATCH`] 两位齐才放行
/// （`FUN_6f33b670`；E-0129 事实④）。
pub const MUSIC: u32 = 0x200;
/// bit10 `ambient`（偏好 0x1e）。
pub const AMBIENT: u32 = 0x400;

/// 七键掩码并集（偏好站可改写的位集；`0x40/0x80/0x100` 不在内）。
pub const PREF_MASK_UNION: u32 =
    POSITIONAL | ENVIRONMENTAL | SFX | MOVEMENT | UNIT | MUSIC | AMBIENT;

/// 一条「偏好键 → 类别位」映射（`FUN_6f023310` 七臂逐条：偏好 id 与 `mov ecx,掩码`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrefMask {
    /// 偏好 id（E-0009/E-0032 表）。
    pub pref_id: u32,
    /// 偏好键名（E-0009 表名）。
    pub name: &'static str,
    /// 类别位掩码（`FUN_6f023310` 该臂 `mov ecx,值`）。
    pub mask: u32,
}

/// 七键映射（单源：`prefs::apply` 音频臂与本模块位字改写共用）。
pub const PREF_MASKS: [PrefMask; 7] = [
    PrefMask {
        pref_id: 0x18,
        name: "positional",
        mask: POSITIONAL,
    },
    PrefMask {
        pref_id: 0x19,
        name: "environmental",
        mask: ENVIRONMENTAL,
    },
    PrefMask {
        pref_id: 0x1a,
        name: "music",
        mask: MUSIC,
    },
    PrefMask {
        pref_id: 0x1c,
        name: "sfx",
        mask: SFX,
    },
    PrefMask {
        pref_id: 0x1e,
        name: "ambient",
        mask: AMBIENT,
    },
    PrefMask {
        pref_id: 0x1f,
        name: "movement",
        mask: MOVEMENT,
    },
    PrefMask {
        pref_id: 0x20,
        name: "unit",
        mask: UNIT,
    },
];

/// 偏好 id → 类别掩码（非音频偏好 → `None`）。
pub fn mask_for_pref(pref_id: u32) -> Option<u32> {
    PREF_MASKS
        .iter()
        .find(|r| r.pref_id == pref_id)
        .map(|r| r.mask)
}

/// 清臂联动体（差集非零，按调用序）：`FUN_6f329770` → `FUN_6f3262c0` → `FUN_6f144700`。
const CLEAR_FOLLOWERS: [(u32, Option<i32>); 3] = [
    (0x6f32_9770, None),
    (0x6f32_62c0, None),
    (0x6f14_4700, None),
];
/// 置臂联动体（`mov edx,1` 后单站）。
const SET_FOLLOWERS: [(u32, Option<i32>); 1] = [(0x6f32_9770, Some(1))];
/// 差集从动位字更新体（bit3/bit4/bit5/bit10 差集触发）。
pub const DRIVER_UPDATE: u32 = 0x6f33_fa20;
/// 从动触发位集（`0x438`）。
const DRIVER_BITS: u32 = SFX | MOVEMENT | UNIT | AMBIENT;
/// bit10 臂从动级钉值（执行台 `t7:fromdrv-bit10-value`：`or 8`）。
const DRIVER_AMBIENT_LEVEL: i32 = 8;
/// 音乐停/重建链入口（`FUN_6f339290(ecx=0/1)`；bit9 差集双态）。
pub const MUSIC_ENTRY: u32 = 0x6f33_9290;
/// 屏乐独立锁存 `0x6fb6949c`（`FUN_6f339290` 写；与 bit9 两位齐才放行）。
pub use super::global::MASTER_ALT_GATE as MUSIC_LATCH;

/// 从动位字更新请求（[`DRIVER_UPDATE`] 的实参面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverUpdate {
    /// 命中 [`DRIVER_BITS`] 的差集位。
    pub bits: u32,
    /// 从动级实参：仅 bit10 单臂有钉值（[`DRIVER_AMBIENT_LEVEL`]）；其余臂
    /// 只到执行台位集区间断言 ⇒ `None`＝未逐值取证（不补猜，见模块头 ④）。
    pub level: Option<i32>,
}

/// 音乐链入口请求（[`MUSIC_ENTRY`] 的 `ecx`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MusicEntry {
    /// `true`＝置位臂（`ecx=1`，重建链）；`false`＝清位臂（`ecx=0`，停链）。
    pub rebuild: bool,
}

/// 一次位字改写的可观察面（差集 + 联动）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CategoryApply {
    /// 改写前的位字。
    pub before: u32,
    /// 改写后的位字。
    pub after: u32,
    /// 差集：由 1 变 0 的位。
    pub cleared: u32,
    /// 差集：由 0 变 1 的位。
    pub raised: u32,
}

impl CategoryApply {
    /// 差集是否非零（零＝同值重写：不写回、不触发联动）。
    pub fn changed(&self) -> bool {
        self.cleared != 0 || self.raised != 0
    }

    /// 顶层联动体（差集非零才触发；清臂三连／置臂单站带 `edx=1`）。
    pub fn followers(&self) -> &'static [(u32, Option<i32>)] {
        if !self.changed() {
            return &[];
        }
        if self.cleared != 0 {
            &CLEAR_FOLLOWERS
        } else {
            &SET_FOLLOWERS
        }
    }

    /// t7 已核实的清位从动调用。positional/environmental 清位调用的从动字为 0。
    pub fn driver_update(&self) -> Option<DriverUpdate> {
        let bits = self.cleared & DRIVER_BITS;
        let level = match bits {
            AMBIENT => Some(DRIVER_AMBIENT_LEVEL),
            0 if self.cleared & (POSITIONAL | ENVIRONMENTAL) != 0 => Some(0),
            0 => return None,
            _ => None,
        };
        Some(DriverUpdate { bits, level })
    }

    /// 音乐链入口（bit9 差集双态；清臂停、置臂重建）。
    pub fn music_entry(&self) -> Option<MusicEntry> {
        if self.cleared & MUSIC != 0 {
            Some(MusicEntry { rebuild: false })
        } else if self.raised & MUSIC != 0 {
            Some(MusicEntry { rebuild: true })
        } else {
            None
        }
    }
}

/// 位字改写（`FUN_6f33d2c0` 形）：`enable` 非零 → `word |= mask`；为零 → `word &= !mask`。
///
/// 零差集时不写回（清/置两体均 `test`/`je` 早退），返回面 `cleared/raised` 全零
/// ⇒ [`CategoryApply::followers`] 空。`mask == 0` 同理零效果。
pub fn apply(word: &mut u32, mask: u32, enable: bool) -> CategoryApply {
    let before = *word;
    let after = if enable {
        before | mask
    } else {
        before & !mask
    };
    let cleared = before & !after;
    let raised = after & !before;
    if cleared != 0 || raised != 0 {
        *word = after;
    }
    CategoryApply {
        before,
        after: *word,
        cleared,
        raised,
    }
}

// ---------------------------------------------------------------------------
// 类别位字进程单源（E-0279 消费注记十八④ 承载形乙·audio 台账轮 82）
// ---------------------------------------------------------------------------

/// 类别位字进程级单源：引擎侧清/置原语（`FUN_6f3399d0`/`FUN_6f339a60`）、位读取
/// 原语（`FUN_6f33a240`）与静音带两体全部读写同一进程全局 `DAT_6fb694a4`
/// （`audio::global::MASTER_FLAGS`；文件后备初值 [`WORD_INITIAL`]＝全类别开）；
/// 产品侧单源对位（消费注记十八③ 结构事实的反面：`AudioDirector` 逐实例字段
/// 不可从世界装配触达）。序序取 `Relaxed`＝单字布尔门语义（引擎单线程进程，
/// 无跨字不变量）。
static WORD: AtomicU32 = AtomicU32::new(WORD_INITIAL);

/// 位字读（`FUN_6f33a240` 存储面：`mov eax,[0x6fb694a4]`）。
pub fn word() -> u32 {
    WORD.load(Ordering::Relaxed)
}

/// 位字直写（引擎无对应站＝进程映像加载初值之外的直写；语义改写走
/// [`apply_global`]）。测试装配与套件串行闸配套使用。
pub fn set_word(v: u32) {
    WORD.store(v, Ordering::Relaxed);
}

/// 复位到文件后备初值（进程启动映像形；测试装配对齐用）。
pub fn reset_to_initial() {
    WORD.store(WORD_INITIAL, Ordering::Relaxed);
}

/// 位字改写（`FUN_6f33d2c0` 形对进程单源）：读→[`apply`]→差集非零写回。
pub fn apply_global(mask: u32, enable: bool) -> CategoryApply {
    let mut w = word();
    let out = apply(&mut w, mask, enable);
    set_word(w);
    out
}

/// 类别位字视图（承载形乙）：[`AudioDirector.master_flags`](super::AudioDirector)
/// 的字段类型——零尺寸柄，读写全部落到进程单源 [`WORD`]。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WordView;

impl WordView {
    /// 位字读（[`word`]）。
    pub fn get(self) -> u32 {
        word()
    }

    /// 位字直写（[`set_word`]）。
    pub fn set(self, v: u32) {
        set_word(v)
    }

    /// 位字改写（[`apply_global`]，`FUN_6f33d2c0` 形）。
    pub fn apply(self, mask: u32, enable: bool) -> CategoryApply {
        apply_global(mask, enable)
    }

    /// 清位原语（`FUN_6f3399d0` 形：`word &= !mask`，零差集早退）。
    pub fn clear(self, mask: u32) -> CategoryApply {
        apply_global(mask, false)
    }

    /// 置位原语（`FUN_6f339a60` 形：`word |= mask`，零差集早退）。
    pub fn raise(self, mask: u32) -> CategoryApply {
        apply_global(mask, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_word_is_all_open_and_pref_bits_subset() {
        assert_eq!(WORD_INITIAL, 0xFFFF_FFFF);
        // 七键并集＝1|2|8|0x10|0x20|0x200|0x400（增补⑮常量掩码集，movement=0x10 在内）。
        // 旧钉 0x62b 漏 0x10 自 24bd6035 起即红，AUDIO-W5R 对账核转窗 2026-12-11 勘正。
        assert_eq!(PREF_MASK_UNION, 0x63b);
        // 三位恒开位不在七键并集内。
        assert_eq!(
            PREF_MASK_UNION & (RESERVED_6 | RESERVED_7 | CLICK_DIRECT),
            0
        );
        // 七键掩码唯一且并集全盖。
        let mut union = 0;
        for r in PREF_MASKS {
            assert_eq!(union & r.mask, 0, "掩码重复 {}", r.name);
            union |= r.mask;
        }
        assert_eq!(union, PREF_MASK_UNION);
    }

    #[test]
    fn same_value_rewrite_is_noop() {
        let mut w = WORD_INITIAL;
        let a = apply(&mut w, MUSIC, true);
        assert!(!a.changed());
        assert_eq!(a.after, WORD_INITIAL);
        assert!(a.followers().is_empty());
        assert!(a.driver_update().is_none());
        assert!(a.music_entry().is_none());
        let mut w = WORD_INITIAL & !MUSIC;
        let a = apply(&mut w, MUSIC, false);
        assert!(!a.changed());
        assert_eq!(w, WORD_INITIAL & !MUSIC);
    }
}
