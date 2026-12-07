//! E1 昼夜时间推进与天空模型（E-0313 Q1；`e0313-fx-env-emu.txt` A1–A6 全量对拍）。
//!
//! 关键证据锚：
//! - `Units\MiscData.txt` `[Misc]`：`DayLength=480`、`Dawn=6`、`Dusk=18`、`DayHours=24`、`EffectDeathTime=5`；
//! - `FUN_6f26df90` 重挂钟：`rate = soft_div(soft_mul(scale, DayHours), DayLength)`；
//! - `CGameState::vt+0x0c FUN_6f26b550` 19 键跳表 `0x6f26b5f0[0..15]`；
//! - `FUN_6f266020` 昼夜判别：`eps = [0x6fb5939c] = 0x3c23d70a (0.01f)` 经软浮点加减；
//! - `SetDayNightModels`（光照域 `[+0x338]/[+0x33c]` 惰建复用）vs `SetSkyModel`（先释重建）；
//! - E11 光照回调三条读数（EV2 F 节＋EV3 C 节勘后）：`FUN_6f36ea90`
//!   `out=([light+0x398]×T)÷[light+0x39c]`、`FUN_6f362650`（`[light+0x19c]`→槽 edx=8→
//!   `[rec+0x1c]` 12B）、`FUN_6f36ea70`（`[light+0x18c]` 12B 直拷）——
//!   `read_light_day_blend`/`read_light_colormap_slot`/`read_light_snapshot`。

use crate::world_runtime::softfloat::{soft_add, soft_div, soft_mul, soft_sub};

/// `[0x6fb5939c] = 0x3c23d70a`（约 `0.01f`）昼夜监听滞回带宽。
pub const DAYNIGHT_EPS_BITS: u32 = 0x3C23_D70A;
pub const DAYNIGHT_EPS: f32 = f32::from_bits(DAYNIGHT_EPS_BITS);

/// 24 小时上穿回卷事件键。
pub const EVT_TIME_WRAP: u32 = 0x80262;
/// Dawn/Dusk 触发昼夜重算事件键。
pub const EVT_DAYNIGHT_CHECK: u32 = 0x80263;
/// 切入白昼事件键。
pub const EVT_BECOME_DAY: u32 = 0x80264;
/// 切入黑夜事件键。
pub const EVT_BECOME_NIGHT: u32 = 0x80265;

/// `CGameState::vt+0x0c FUN_6f26b550` 跳表索引（`0x6f26b5f0[0..15]`）。
pub const GAMESTATE_JUMP_TABLE: [u8; 16] = [0, 1, 6, 6, 6, 2, 6, 3, 4, 6, 6, 6, 6, 6, 6, 5];

// ── E11 光照回调读数偏移/门位钉（E-0313 EV2 F 节＋EV3 C 节勘后；`light`＝`[CGameUI+0x3bc]`）──

/// `[light+0x398]`：昼归一插值软乘操作数（装配站沿留＝显式输入）。
pub const LIGHT_BLEND_MUL_OFF: u32 = 0x398;
/// `[light+0x39c]`：昼归一插值软除操作数（装配站沿留＝显式输入）。
pub const LIGHT_BLEND_DIV_OFF: u32 = 0x39c;
/// `[light+0x19c]`：光照色表对象指针（`FUN_6f362650` 链入参；装配沿留＝显式输入）。
pub const LIGHT_COLORMAP_OBJ_OFF: u32 = 0x19c;
/// `[light+0x18c]`：12B 快照直拷源（`FUN_6f36ea70`；装配沿留＝显式输入）。
pub const LIGHT_SNAPSHOT_OFF: u32 = 0x18c;
/// `FUN_6f3431c0` 读 `[obj+0x34]`＝内层取数体上下文（`FUN_6f18e700` 的 ecx）。
pub const LIGHT_SLOT_HOST_OFF: u32 = 0x34;
/// `FUN_6f18e700` 读 `[inner+0x10]`＝槽表基（表项 4B 记录指针）。
pub const LIGHT_SLOT_TABLE_OFF: u32 = 0x10;
/// 槽号＝`edx=8`（`FUN_6f3431c0` 内 `mov edx,8`；push 的 3 不参与选址，EV3 C 节）。
pub const LIGHT_SLOT_INDEX: usize = 8;
/// `[rec+0x0d]` 门字节 bit4＝刷新回调门（置位时读数前分派刷新回调）。
pub const SLOT_GATE_REFRESH: u8 = 0x10;
/// `[rec+0x0d]` 门字节 bit2＝刷新回调臂选择（置＝`vt+8`、清＝`vt+4`；回调体未取证）。
pub const SLOT_GATE_VT8: u8 = 0x04;
/// `[rec+0x1c]`：12B 快照出参（`FUN_6f18e700` 的读数源）。
pub const LIGHT_SLOT_SNAPSHOT_OFF: u32 = 0x1c;

/// `Units\MiscData.txt` `[Misc]` 昼夜与特效常量。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DayNightConstants {
    pub day_length: f32,
    pub dawn: f32,
    pub dusk: f32,
    pub day_hours: f32,
    pub effect_death_time: f32,
}

impl Default for DayNightConstants {
    fn default() -> Self {
        Self {
            day_length: 480.0,
            dawn: 6.0,
            dusk: 18.0,
            day_hours: 24.0,
            effect_death_time: 5.0,
        }
    }
}

impl DayNightConstants {
    /// 解析 `Units\MiscData.txt` `[Misc]` 段的 5 个键（缺失键回退盘面默认值）。
    pub fn parse_misc_data(text: &str) -> Self {
        let mut out = Self::default();
        let mut in_misc = false;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                in_misc = line[1..line.len() - 1].eq_ignore_ascii_case("Misc");
                continue;
            }
            if !in_misc {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val_s = v.split("//").next().unwrap_or("").trim();
            let Ok(val) = val_s.parse::<f32>() else {
                continue;
            };
            if key.eq_ignore_ascii_case("DayLength") {
                out.day_length = val;
            } else if key.eq_ignore_ascii_case("Dawn") {
                out.dawn = val;
            } else if key.eq_ignore_ascii_case("Dusk") {
                out.dusk = val;
            } else if key.eq_ignore_ascii_case("DayHours") {
                out.day_hours = val;
            } else if key.eq_ignore_ascii_case("EffectDeathTime") {
                out.effect_death_time = val;
            }
        }
        out
    }
}

/// 浮点属性槽（`CGameState+0x5c` 昼夜速率等：`base + vel*eval` 经 `[lo, hi]` 钳制）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloatStatAttr {
    pub base: f32,
    pub vel: f32,
    pub eval: f32,
    pub lo: f32,
    pub hi: f32,
}

impl Default for FloatStatAttr {
    /// 引擎 ctor 三属性初值＝`{base 0, vel −1, eval −1}`（E-0313 增补 E 节 U-8 闭；T4 九站钉），
    /// 但 `FUN_6f10d790` 对 `vel = eval = −1` 的开局求值**未取证**——产品保持 `{1, 0, 0}`
    /// 等价约定不改（按 `base + vel×eval` 算术去读 `{0,−1,−1}` 也得 1.0，那是巧合不是证据；
    /// 开局 `GetTimeOfDayScale` 读数＝消费注记二登记的未决项）。
    fn default() -> Self {
        Self {
            base: 1.0,
            vel: 0.0,
            eval: 0.0,
            lo: -f32::MAX,
            hi: f32::MAX,
        }
    }
}

impl FloatStatAttr {
    /// `FUN_6f03adf0`：软浮点 `base + vel*eval`，后按 `[lo, hi]` 钳制。
    pub fn read_clamped(&self) -> f32 {
        let mut v = soft_add(self.base, soft_mul(self.vel, self.eval));
        if v < self.lo {
            v = self.lo;
        }
        if v > self.hi {
            v = self.hi;
        }
        v
    }

    /// `FUN_6f03afb0` 写核行为面（E-0313 增补 E 节）：引擎**不直接回写 `base/vel/eval`**——
    /// 钳制后发差报给 `FUN_6f10e2c0`（下游回写方未逐＝U-12）。产品保持「`base = target`、
    /// `vel = eval = 0`」的无状态等价约定（本产品无差报消费链），并在注记登记约定差异。
    ///
    /// `diff` 方向：A1 执行台向量七行全为**新−旧**（如当前 1 → 写 2.5 得 diff=1.5；
    /// 当前 0.05 → 2.45），本函数与既有套件按 A1 对拍＝`target − cur`；增补 E 节文字
    /// 「软减(当前值, v)＝旧−新」与向量相反，勘误候选归 E-0313 归属窗（行为面以机器向量为准）。
    pub fn write_diff(&mut self, target: f32) -> f32 {
        let cur = self.read_clamped();
        let diff = soft_sub(target, cur);
        self.base = target;
        self.vel = 0.0;
        self.eval = 0.0;
        diff
    }
}

/// 推进器令牌（`CGameState+0x70`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeDriverToken {
    pub rate: f32,
    pub refcount: u32,
}

/// 阈值监听器令牌（`+0x74` 回卷 / `+0x78` Dawn / `+0x7c` Dusk）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeThresholdMonitor {
    /// `1`＝上穿（`>= limit`），`0`＝下穿（`<= limit`）。
    pub direction: u32,
    pub limit: f32,
    pub event_key: u32,
}

/// `CGameState::vt+0x0c FUN_6f26b550` 跳表命中臂。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStateDispatchArm {
    Wrap,
    DayNight,
    ArmB3f0,
    ArmDe20,
    ArmB620,
    ArmB540,
    Ret1,
}

/// 昼夜变化事件记录（`FUN_6f266020` 发出的 `0x80264`/`0x80265`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayNightTransitionEvent {
    pub event_key: u32,
    pub is_day: bool,
    pub callback_va: u32,
}

/// 光照域模型槽（`[light+0x338]` day、`[+0x33c]` night、`[+0x354]` sky）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LightModelSlot {
    pub object_id: u32,
    pub path: String,
    pub load_requests: u32,
}

/// `FUN_6f18e700` 槽记录（`[inner+0x10]` 槽表项指向的记录）。
#[derive(Debug, Clone, PartialEq)]
pub struct LightSlotRecord {
    /// `[rec+0x0d]` 门字节：bit4 刷新回调门、bit2 臂选择。
    pub gate: u8,
    /// `[rec+0x1c]` 12B 快照出参（快照装配沿留＝显式输入）。
    pub snapshot: [f32; 3],
}

/// `[obj+0x34]` → 槽取数体 `FUN_6f18e700` 上下文（ecx=inner）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightSlotHost {
    /// `[inner+0x10]` 槽表：表项 4B 记录指针（`None`＝空项）；本读数仅消费槽 8，
    /// 其余槽号的其他引擎消费方不在本读数面（登记沿留）。
    pub slot_table: Vec<Option<LightSlotRecord>>,
}

/// `[light+0x19c]` 光照色表对象（`FUN_6f362650` 链入参；装配沿留＝显式输入）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightColormapObject {
    /// `[obj+0x34]`（`FUN_6f3431c0` 读出转交 `FUN_6f18ea90→FUN_6f18e700`）。
    pub slot_host: Option<LightSlotHost>,
}

/// 光照域 `[CGameUI+0x3bc]` 模型状态（A6 渲染提交边界＋E11 三条读数源）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightDomainState {
    pub next_object_id: u32,
    pub day_slot: Option<LightModelSlot>,
    pub night_slot: Option<LightModelSlot>,
    pub sky_slot: Option<LightModelSlot>,
    pub sky_rc_path: Option<String>,
    pub sky_releases: u32,
    /// `[light+0x398]` 昼归一插值软乘操作数（装配站沿留＝显式输入；EV2 F 节）。
    pub blend_mul_398: f32,
    /// `[light+0x39c]` 昼归一插值软除操作数（装配站沿留＝显式输入）。
    pub blend_div_39c: f32,
    /// `[light+0x19c]` 光照色表对象（装配沿留＝显式输入；`None`＝未装）。
    pub colormap_obj_19c: Option<LightColormapObject>,
    /// `[light+0x18c]` 12B 快照（装配沿留＝显式输入）。
    pub snapshot_18c: [f32; 3],
    /// 审计：读色表槽时 bit4 置位的刷新回调分派次数（回调体未取证＝不造重算）。
    pub colormap_refresh_dispatches: u32,
    /// 审计：最近一次刷新回调臂（`Some(4/8)`＝bit2 清/置选 `vt+4`/`vt+8`）。
    pub last_colormap_refresh_arm: Option<u32>,
}

/// `CGameState` 昼夜时钟＋天空状态机（E1）。
#[derive(Debug, Clone)]
pub struct DayNightState {
    pub constants: DayNightConstants,
    /// `+0x28`：`GAME_STATE_TIME_OF_DAY`（格 2）。
    pub time_of_day: f32,
    /// `+0x5c`：昼夜速率属性。
    pub scale_attr: FloatStatAttr,
    /// `+0x6c`：暂停位域（bit0=`SuspendTimeOfDay`）。
    pub suspend_flags: u32,
    /// `+0x70`：推进器令牌。
    pub driver_token: Option<TimeDriverToken>,
    /// `+0x74`：24h 回卷监听器。
    pub wrap_monitor: Option<TimeThresholdMonitor>,
    /// `+0x78`：Dawn 监听器。
    pub dawn_monitor: Option<TimeThresholdMonitor>,
    /// `+0x7c`：Dusk 监听器。
    pub dusk_monitor: Option<TimeThresholdMonitor>,
    /// `+0x80`：白昼标志（`1`=昼、`0`=夜）。
    pub is_day: i32,
    /// CGameUI 单例在场门（`SetDayNightModels`/`SetSkyModel`）。
    pub game_ui_alive: bool,
    /// 光照域 `[CGameUI+0x3bc]` 模型槽状态。
    pub light: LightDomainState,
    /// 审计计数：重挂钟 `FUN_6f26df90` 调用次数。
    pub rearm_count: u32,
    /// 审计计数：最近一次 `SuspendTimeOfDay(true)` 令牌虚调用序（`8`=Release，`0`=Dtor）。
    pub last_token_vcalls: Vec<u32>,
    /// 最近一次差报值（`SetTimeOfDayScale` 或 `0x80262` 回卷）。
    pub last_diff_bits: u32,
    /// 最近一次 `classify_day_night` 发射的事件记录。
    pub last_transitions: Vec<DayNightTransitionEvent>,
}

impl Default for DayNightState {
    fn default() -> Self {
        Self::new()
    }
}

impl DayNightState {
    /// 构造昼夜状态（开局初值＝E-0313 增补 E 节 ctor 钉值，U-8 已闭）。
    ///
    /// `CGameState` ctor `FUN_6f262a60`（emu T4 九站）：`TIME_OF_DAY` 格元素
    /// `{base 0.0, vel −1, eval −1}`、`+0x5c` 速率属性对象与 `+0x80` is_day 属性对象同形
    /// `{0, −1, −1}`——**TIME_OF_DAY 开局 0.0、is_day 开局 0，与产品零初始化一致**
    /// （`vel/eval = −1` 的初值语义属引擎属性系统内域，产品模型无对应槽；
    /// 开局 `GetTimeOfDayScale` 读数未取证＝消费注记二登记的未决项）。
    pub fn new() -> Self {
        Self {
            constants: DayNightConstants::default(),
            time_of_day: 0.0,
            scale_attr: FloatStatAttr::default(),
            suspend_flags: 0,
            driver_token: None,
            wrap_monitor: None,
            dawn_monitor: None,
            dusk_monitor: None,
            is_day: 0,
            game_ui_alive: true,
            light: LightDomainState::default(),
            rearm_count: 0,
            last_token_vcalls: Vec::new(),
            last_diff_bits: 0,
            last_transitions: Vec::new(),
        }
    }

    /// 软浮点推进率：`rate = soft_div(soft_mul(scale, DayHours), DayLength)`（A3 12/12 逐位）。
    pub fn compute_rate(scale: f32, day_hours: f32, day_length: f32) -> f32 {
        soft_div(soft_mul(scale, day_hours), day_length)
    }

    /// `GetTimeOfDayScale@0x6f1e5a50`。
    pub fn get_time_of_day_scale(&self) -> f32 {
        self.scale_attr.read_clamped()
    }

    /// `SetTimeOfDayScale@0x6f1f7060`：差报；仅 `suspend_flags == 0` 时经 suspend/resume 重挂。
    pub fn set_time_of_day_scale(&mut self, scale: f32) -> f32 {
        let diff = self.scale_attr.write_diff(scale);
        self.last_diff_bits = diff.to_bits();
        if self.suspend_flags == 0 {
            self.suspend_time_of_day(true);
            self.suspend_time_of_day(false);
        }
        diff
    }

    /// `SuspendTimeOfDay@0x6f1f8870`（A2 全分支精确镜像）。
    pub fn suspend_time_of_day(&mut self, flag: bool) {
        self.last_token_vcalls.clear();
        if flag {
            self.suspend_flags |= 1;
            if let Some(mut tok) = self.driver_token.take() {
                self.last_token_vcalls.push(8); // vt+8 Release
                tok.refcount = tok.refcount.saturating_sub(1);
                if tok.refcount == 0 {
                    self.last_token_vcalls.push(0); // vt+0 Dtor
                }
            }
        } else {
            self.suspend_flags &= !1;
            if self.suspend_flags == 0 {
                self.rearm_clock();
            }
        }
    }

    /// `FUN_6f26df90` 重挂钟（门① 推进器 / 门② 上穿 `DayHours` 监听器独立检查）。
    pub fn rearm_clock(&mut self) {
        self.rearm_count = self.rearm_count.wrapping_add(1);
        if self.driver_token.is_none() {
            let scale = self.scale_attr.read_clamped();
            let rate =
                Self::compute_rate(scale, self.constants.day_hours, self.constants.day_length);
            self.driver_token = Some(TimeDriverToken { rate, refcount: 1 });
        }
        if self.wrap_monitor.is_none() {
            self.wrap_monitor = Some(TimeThresholdMonitor {
                direction: 1,
                limit: self.constants.day_hours,
                event_key: EVT_TIME_WRAP,
            });
        }
    }

    /// `CGameState::vt+0x0c FUN_6f26b550` 19 键跳表分派（A4）。
    pub fn classify_event_key(event_key: u32) -> GameStateDispatchArm {
        let idx = event_key.wrapping_sub(EVT_TIME_WRAP);
        if idx >= 16 {
            return GameStateDispatchArm::Ret1;
        }
        match GAMESTATE_JUMP_TABLE[idx as usize] {
            0 => GameStateDispatchArm::Wrap,
            1 => GameStateDispatchArm::DayNight,
            2 => GameStateDispatchArm::ArmB3f0,
            3 => GameStateDispatchArm::ArmDe20,
            4 => GameStateDispatchArm::ArmB620,
            5 => GameStateDispatchArm::ArmB540,
            _ => GameStateDispatchArm::Ret1,
        }
    }

    /// 分派事件键并执行 `Wrap (0x80262)` / `DayNight (0x80263)` 本体。
    pub fn dispatch_event(&mut self, event_key: u32) -> GameStateDispatchArm {
        let arm = Self::classify_event_key(event_key);
        match arm {
            GameStateDispatchArm::Wrap => {
                // 向格 2 发负差报，把 TIME_OF_DAY 归 0.0
                let diff = soft_sub(0.0, self.time_of_day);
                self.last_diff_bits = diff.to_bits();
                self.time_of_day = 0.0;
            }
            GameStateDispatchArm::DayNight => {
                self.classify_day_night();
            }
            _ => {}
        }
        arm
    }

    /// `FUN_6f266020` 昼夜判别（A5 16/16 逐位对拍）。
    pub fn classify_day_night(&mut self) -> Option<DayNightTransitionEvent> {
        self.dawn_monitor = None;
        self.dusk_monitor = None;
        self.last_transitions.clear();

        let t = self.time_of_day;
        let dawn = self.constants.dawn;
        let dusk = self.constants.dusk;
        let new_is_day = if t < dawn {
            self.dawn_monitor = Some(TimeThresholdMonitor {
                direction: 1,
                limit: soft_add(dawn, DAYNIGHT_EPS),
                event_key: EVT_DAYNIGHT_CHECK,
            });
            0
        } else if t < dusk {
            self.dawn_monitor = Some(TimeThresholdMonitor {
                direction: 0,
                limit: soft_sub(dawn, DAYNIGHT_EPS),
                event_key: EVT_DAYNIGHT_CHECK,
            });
            self.dusk_monitor = Some(TimeThresholdMonitor {
                direction: 1,
                limit: soft_add(dusk, DAYNIGHT_EPS),
                event_key: EVT_DAYNIGHT_CHECK,
            });
            1
        } else {
            self.dusk_monitor = Some(TimeThresholdMonitor {
                direction: 0,
                limit: soft_sub(dusk, DAYNIGHT_EPS),
                event_key: EVT_DAYNIGHT_CHECK,
            });
            0
        };

        if new_is_day != self.is_day {
            self.is_day = new_is_day;
            let ev = DayNightTransitionEvent {
                event_key: if new_is_day != 0 {
                    EVT_BECOME_DAY
                } else {
                    EVT_BECOME_NIGHT
                },
                is_day: new_is_day != 0,
                callback_va: 0x6F26_6010,
            };
            self.last_transitions.push(ev);
            Some(ev)
        } else {
            None
        }
    }

    /// `SetDayNightModels@0x6f1f4940 → FUN_6f366f10`：
    /// CGameUI 为空零动作；非空路径惰建并复用 `[+0x338]/[+0x33c]`；`None`/空串跳过该槽。
    pub fn set_day_night_models(&mut self, day: Option<&str>, night: Option<&str>) {
        if !self.game_ui_alive {
            return;
        }
        if let Some(p) = day.filter(|s| !s.is_empty()) {
            match &mut self.light.day_slot {
                Some(slot) => {
                    slot.path = p.to_string();
                    slot.load_requests += 1;
                }
                None => {
                    self.light.next_object_id += 1;
                    self.light.day_slot = Some(LightModelSlot {
                        object_id: self.light.next_object_id,
                        path: p.to_string(),
                        load_requests: 1,
                    });
                }
            }
        }
        if let Some(p) = night.filter(|s| !s.is_empty()) {
            match &mut self.light.night_slot {
                Some(slot) => {
                    slot.path = p.to_string();
                    slot.load_requests += 1;
                }
                None => {
                    self.light.next_object_id += 1;
                    self.light.night_slot = Some(LightModelSlot {
                        object_id: self.light.next_object_id,
                        path: p.to_string(),
                        load_requests: 1,
                    });
                }
            }
        }
    }

    /// `SetSkyModel@0x6f1f6650 → FUN_6f36d620`：
    /// CGameUI 为空零动作；非空每次先释放旧槽再重建；`None`（null）释放并清零。
    pub fn set_sky_model(&mut self, sky: Option<&str>) {
        if !self.game_ui_alive {
            return;
        }
        if self.light.sky_slot.take().is_some() {
            self.light.sky_releases += 1;
        }
        match sky.filter(|s| !s.is_empty()) {
            Some(p) => {
                self.light.next_object_id += 1;
                self.light.sky_slot = Some(LightModelSlot {
                    object_id: self.light.next_object_id,
                    path: p.to_string(),
                    load_requests: 1,
                });
                self.light.sky_rc_path = Some(p.to_string());
            }
            None => {
                self.light.sky_rc_path = None;
            }
        }
    }

    // ── E11 光照回调三条读数（渲染提交边界只记读数；消费站＝帧宿主 FUN_6f368480 内
    // day/night 模型推进 FUN_6f184f00 与光照链——接线归帧宿主窗/渲染窗，本域只交付
    // 可调用读数边界）──

    /// 光照回调 A `FUN_6f36ea90`（E11 勘后读式，EV3 C 节定谳）：
    /// `out = soft_div(soft_mul([light+0x398], T), [light+0x39c])`。
    ///
    /// 字节流：`soft_mul(ecx=&乘积, edx=&[light+0x398], 栈=&T)`（站 0x6f36ead5）→
    /// `soft_div(ecx=&out, edx=&乘积, 栈=遗留 push &[light+0x39c])`（站 0x6f36eadf）——
    /// EV2 F 节「(T×[+0x39c])÷[+0x398]」两操作数互换勘误（EV3 C 节）。
    /// `T`＝格 2 `TIME_OF_DAY`：引擎取数链 `FUN_6f1c3200([0x6fbe4238])→FUN_6f2676d0(game,2)
    /// →FUN_6f03adf0`，产品以现有 `time_of_day` 入口承载（格 2 同步约定，消费注记一）。
    /// 向量：emu L.A1 `0x3eaaaaab`、L.A2 `0x3f955555`、L.A3-t0 `0x00000000`。
    pub fn read_light_day_blend(&self) -> f32 {
        soft_div(
            soft_mul(self.light.blend_mul_398, self.time_of_day),
            self.light.blend_div_39c,
        )
    }

    /// 光照回调 B `FUN_6f362650`（EV3 C 节）：`obj=[light+0x19c]` → `FUN_6f3431c0` 读
    /// `[obj+0x34]`、`mov edx,8` → `FUN_6f18ea90` → 槽取数体 `FUN_6f18e700`：
    /// 槽表 `[inner+0x10]`、槽号＝edx=8（push 的 3 不参与选址）、门 `[rec+0x0d]`、
    /// 出参 `[rec+0x1c]` 12B 快照。
    ///
    /// bit4 置位＝读数前分派刷新回调（bit2 选 `vt+8`、清＝`vt+4`）——**回调体未取证**，
    /// 产品只登记分派审计（[`LightDomainState::colormap_refresh_dispatches`]/
    /// [`LightDomainState::last_colormap_refresh_arm`]），不造快照重算（快照维持显式输入）。
    /// obj/host 缺、表越界、槽空的引擎 null 路径未取证＝产品显式 `None`（安全边，登记）。
    /// 向量：emu L.B 槽 edx=8 `[srec+0x1c]` 12B 透传（合成槽表）。
    pub fn read_light_colormap_slot(&mut self) -> Option<[f32; 3]> {
        let (gate, snapshot) = {
            let slot = self
                .light
                .colormap_obj_19c
                .as_ref()?
                .slot_host
                .as_ref()?
                .slot_table
                .get(LIGHT_SLOT_INDEX)
                .and_then(|s| s.as_ref())?;
            (slot.gate, slot.snapshot)
        };
        if gate & SLOT_GATE_REFRESH != 0 {
            self.light.colormap_refresh_dispatches =
                self.light.colormap_refresh_dispatches.wrapping_add(1);
            self.light.last_colormap_refresh_arm =
                Some(if gate & SLOT_GATE_VT8 != 0 { 8 } else { 4 });
        }
        Some(snapshot)
    }

    /// 光照回调 C `FUN_6f36ea70`：`out = [light+0x18c]` 12B 直拷（EV2 F 节＋EV3 C 节
    /// emu L.C；装配沿留＝显式输入）。
    pub fn read_light_snapshot(&self) -> [f32; 3] {
        self.light.snapshot_18c
    }
}
