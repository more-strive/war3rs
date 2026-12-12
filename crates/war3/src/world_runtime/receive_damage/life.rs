// ── 生命域（stat 块 +0x78/+0x80/+0x84/+0x4f/+0x64） ─────────────────────

/// 生命 stat 块模型（FUN_6f10e2c0 写终端的字段像；全部显式供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifeStat {
    /// +0x78 当前值。
    pub value_78: f32,
    /// +0x80 下带（夹取下界）。
    pub min_band_80: f32,
    /// +0x84 上带（夹取上界）。
    pub max_band_84: f32,
    /// +0x4f bit0=差报抑制总门（FUN_6f10e820 总门 `[prop+0x4f]&1==0` 才走查）。
    pub diff_suppressed_4f: bool,
    /// +0x64 监听者链计数（链体=watcher 域=G；计数仅审计承载）。
    pub listener_count_64: u32,
}

impl LifeStat {
    /// 生命域（value 显式；min/max 带显式——不预设 0/上限值）。
    pub fn new(value: f32, min_band: f32, max_band: f32) -> Self {
        LifeStat {
            value_78: value,
            min_band_80: min_band,
            max_band_84: max_band,
            diff_suppressed_4f: false,
            listener_count_64: 0,
        }
    }
}

/// 写终端夹取（FUN_6f10e2c0 位形转录）：`min≤v` 才保留 v 否则取 min 带；
/// `max≤v ∧ v≠max` 才夹 max（v==max 原值保留）；NaN 取 min 带。
pub fn clamp_band_6f10e2c0(v: f32, min: f32, max: f32) -> f32 {
    if min <= v {
        if max <= v && v != max {
            max
        } else {
            v
        }
    } else {
        min
    }
}

/// 一次生命写的可观察面（FUN_6f652e30 Heal/FUN_6f67b310 SetLife 契约）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifeWriteOutcome {
    /// 写前值（FUN_6f03adf0 读旧）。
    pub old: f32,
    /// setter 请求值（夹取前）。
    pub requested: f32,
    /// 写终端落账值（夹取后 +0x78）。
    pub written: f32,
    /// 实际应用量（FUN_6f0528b0 软减=written−old；宿主 f32 注册口径）。
    pub actual: f32,
}

/// `CUnit::Heal`（vt+0x128；落血咽喉）转录：new=old+delta（软加=宿主 f32）→
/// 写终端（夹取+落账）→CEvent 0xd01e6 由调用方 journal 承载→actual=written−old。
pub fn life_heal(stat: &mut LifeStat, delta: f32) -> LifeWriteOutcome {
    let old = stat.value_78;
    let requested = old + delta;
    let written = clamp_band_6f10e2c0(requested, stat.min_band_80, stat.max_band_84);
    stat.value_78 = written;
    LifeWriteOutcome {
        old,
        requested,
        written,
        actual: written - old,
    }
}

/// `CUnit::SetLife`（vt+0x124）转录：max(v,0.0)（NaN→0.0）→写终端。
pub fn life_set(stat: &mut LifeStat, value: f32) -> LifeWriteOutcome {
    let old = stat.value_78;
    let requested = if 0.0 < value { value } else { 0.0 };
    let written = clamp_band_6f10e2c0(requested, stat.min_band_80, stat.max_band_84);
    stat.value_78 = written;
    LifeWriteOutcome {
        old,
        requested,
        written,
        actual: written - old,
    }
}

/// float 差报 wire 像（E-0240 §⑤+E-0247 §4 同值布局）：
/// `{tag×3, new, 0, 0, old, 0, 0, −1, −1}`＝E-0240 §⑤ 登记 9 dword 面；
/// 「36B」记法勘正＝报体满写窗 0x2C〔+0..+0x28 共 11 dword，
/// `docs/evidence/e0247.md` 勘误注记一(a)〕；9 dword 像对满写窗的逐 dword
/// 对齐未核＝沿留（消费归后续窗）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloatDiffReport {
    pub new: f32,
    pub old: f32,
}

impl FloatDiffReport {
    /// float 族 tag×3（0x5e70726f/0x6072656c/0x60726c64）。
    pub const TAG: [u32; 3] = [0x5e70_726f, 0x6072_656c, 0x6072_6c64];

    /// 9 dword 全量 wire 像（E-0240 §⑤ 登记面；满写窗勘正 0x2C，见
    /// [`FloatDiffReport`] 注记）。
    pub fn dwords(&self) -> [u32; 9] {
        [
            Self::TAG[0],
            Self::TAG[1],
            Self::TAG[2],
            self.new.to_bits(),
            0,
            0,
            self.old.to_bits(),
            0xffff_ffff,
            0xffff_ffff,
        ]
    }
}
