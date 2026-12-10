//! 应用分发（E-0127）：EngineProbe/CallArg/EngineCall/ObjectWrite/DispatchRecord/APPLY_ACTIONS/apply_dispatch + Reapply 族 + BATCH_APPLY_ORDER + RuntimePreferences impl ②。
use super::*;

// ============================================================================
// 应用分发（E-0127）：`FUN_6f023310` 逐 id 语义 + 装载/批量/对局重应用三条分发路径
//
// 证据（零桥，全部在库）：
// - `FUN_6f023310` 完整伪码：`evidence/summaries/e0032-prefs-rw.txt`（raw
//   `out-20261110064724-e32-prefs-rw-7sdr.json`）；
// - `FUN_6f023240`（比较/应用单 id 接线）：`evidence/summaries/e0032-prefs-sites.txt`；
// - `FUN_6f026df0`（批量应用序）/ `FUN_6f38e650`（对局差异重应用序）：
//   `evidence/summaries/e0032-prefs-callers.txt`；
// - gamma 换算常量：`evidence/summaries/e0106-gamma-chain.txt` 结论 + 本地字节复核
//   （Game.dll sha256 `e04d1716…`，`.rdata` 0x6f9517b8=100.0f、0x6f9517bc=0.0f、
//   0x6f9517c0=0.0f64——e0032 raw 反编译文本中的 `+ 0.2` 为反编译器伪影，字节
//   相否，见 e0127.md 勘误）。
//
// 建模口径：本模块只还原「分发决策层」——守卫条件、实参变换、消费方调用形状
// （callee VA + 观察实参）与返回值。消费方函数体属其他子系统面（渲染/音频/
// 对局输入），其效果不在本模块冒充。
// ============================================================================

/// 守卫/当前态查询的形状级输入（`FUN_6f023310` 内两处引擎查询的替身）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineProbe {
    /// `FUN_6f0e3350()`（case 0xa）：texcolordepth 当前是否 32 位档。
    pub texcolordepth_32bit: bool,
    /// `FUN_6f34f3a0() != 0`（case 0x27/0x28/0x29/0x2a/0x2b/0x38/0x39/0x3f）：对局对象在场。
    pub gameplay_object_present: bool,
}

/// 消费方实参形状。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CallArg {
    /// 无实参或实参未逐项转录（体级消费方）。
    Bare,
    /// 整型实参（偏好原值或常量 0）。
    Int(i32),
    /// 浮点实参（换算后的应用值）。
    Float(f32),
}

/// 单次消费方调用（形状级；引擎效果不属本模块）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineCall {
    /// 消费方 VA。
    pub callee: u32,
    pub arg: CallArg,
}

/// 对象字段写入的对象来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectSource {
    /// `FUN_6f34f3a0()` 返回的对局对象（case 0x2a/0x2b/0x3f）。
    GameplayQuery,
    /// `FUN_6f34da20()` 返回值（case 0x28）。同 callee 在 case 0x27/0x29 被
    /// 带浮点实参调用且返回值未消费——反编译两处签名形状不一致，如实分列，
    /// 不猜合并。
    ScrollSetter,
}

/// 对象字段写入形状（`*(对象+off) = v`，v 为偏好原值不换算）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectWrite {
    pub source: ObjectSource,
    pub offset: u32,
    pub value: i32,
}

/// 一次音频偏好臂（`FUN_6f023310` 七臂 → `FUN_6f33d2c0`）的可观察实参面。
///
/// 原始字节（`evidence/summaries/e0300-w44g-cliffskirt-probe.txt` 7122–7420 行
/// `FUN_6f023310` 反汇编）：每臂 `mov edx,[ebp+0xc]`（偏好值＝启用态）、
/// `mov ecx,掩码`（0x18→1／0x19→2／0x1a→0x200／0x1c→8／0x1e→0x400／0x1f→0x10／
/// 0x20→0x20）、`push 0`（被包装 `ret 4` 丢弃的栈参）、`call 0x6f33d2c0`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioToggle {
    /// 偏好 id（七键之一）。
    pub pref_id: u32,
    /// 类别位掩码（`ecx`；[`crate::audio::category::PREF_MASKS`] 单源）。
    pub mask: u32,
    /// 启用态（`edx` 非零＝置位、零＝清位）。
    pub enable: bool,
}

/// 一次 `FUN_6f023310` 分发的可观察输出。
#[derive(Debug, Clone, PartialEq)]
pub struct DispatchRecord {
    /// 返回值（1 → true / 0 → false）。
    pub returned: bool,
    /// 按调用序的消费方调用（含守卫查询；最多 5 次 = case 0xb）。
    pub calls: [Option<EngineCall>; 5],
    /// 对象字段写入（最多 1 次）。
    pub write: Option<ObjectWrite>,
    /// 音频类别臂实参面（仅 `ApplyAction::AudioApply` 七键；其余 `None`）。
    pub audio: Option<AudioToggle>,
}

/// gamma 换算（case 5）：`(100 - v) / 100.0f`。v=30（默认）→ 0.7。
///
/// e0032 raw 文本 `+ 0.2` 经字节复核为反编译器伪影：addss 常量
/// `0x6f9517bc = 0.0f`（E-0106 结论 + 本地读档一致）。
fn gamma_scale(value: i32) -> f32 {
    (100i32.wrapping_sub(value)) as f32 / 100.0
}

/// 音量换算（case 0x1b/0x1d）：`v / 100.0f`。原始式为
/// `((double)(int)v + 修正) / 100.0f`，修正 double `0x6f9517c0 = 0.0`
/// （v ≥ 0 时）；负值域为反编译器惯式伪影，模型直转并登记未决。
fn percent_scale(value: i32) -> f32 {
    value as f32 / 100.0
}

/// `0x6f199e10`（全局粒子密度 getter：`fld dword ptr [0x6fb689ec]`；仅被 PREM×1 + PRE2×2 调用，RIBB 零调用）。
pub const VA_PARTICLE_DENSITY_GETTER: u32 = 0x6f19_9e10;
/// `0x6fb689ec`（全局粒子密度 `.data` 变量，上电初值 `0x3f800000 = 1.0f`）。
pub const VA_PARTICLE_DENSITY_GLOBAL: u32 = 0x6fb6_89ec;
/// `0x6f19a2c0`（全局粒子密度 setter：`[0.0f, 1.0f]` 范围守卫，唯一写方 `0x6f19a2d9`）。
pub const VA_PARTICLE_DENSITY_SETTER: u32 = 0x6f19_a2c0;
/// `0x6fb6a73c`（全局天气发射密度 `.data` 变量，上电初值 `0x3f800000 = 1.0f`）。
pub const VA_WEATHER_DENSITY_GLOBAL: u32 = 0x6fb6_a73c;
/// `0x6fbedffc`（天气密度脏标）。
pub const VA_WEATHER_DIRTY_GLOBAL: u32 = 0x6fbe_dffc;
/// `pref_id = 11 (0x0b)`（`SubKey::Video` `"particles"`）。
pub const PARTICLES_PREF_ID: u32 = 0x0b;
/// 偏好从未应用时的 `.data` 上电初值（`1.0f`，区分应用 `particles=0/1/2` 后的 `0.25/0.50/0.90f`）。
pub const PARTICLE_DENSITY_UNAPPLIED_INIT: f32 = 1.0;

/// 命令行直进对局时的「已应用偏好」输入（E-0326 增补二 事实⑪）。
///
/// 引擎侧偏好 `0xb` 只有三条施加路：Options OK 差异确认、引擎初始化批量应用
/// （`FUN_6f026df0` 第 13 项，精确相位沿留⑥）、以及跨菜单/进对局的**值延续**
/// （`FUN_6f38e650` 7 项不含 0xb＝不重施加）。命令行入口没有前两条事件，因此
/// 必须显式区分：
/// - [`Self::NeverApplied`]＝从未应用（全局上电初值 `1.0f`，不读持久偏好冒充事件）；
/// - [`Self::Applied`]＝调用方显式声明「已应用过该档」（等价于把 OK/初始化批量
///   的生效结果交给入口，值域与 [`particles_scale`] 同源）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticlesAppliedInput {
    /// 从未应用（`.data` 初值 `1.0f`）。
    NeverApplied,
    /// 显式已应用档（`0xb` 原始值）。
    Applied(i32),
}

impl ParticlesAppliedInput {
    /// 已生效密度系数（`NeverApplied`→`1.0f`；`Applied(v)`→[`particles_scale`]）。
    pub fn density(self) -> f32 {
        match self {
            ParticlesAppliedInput::NeverApplied => PARTICLE_DENSITY_UNAPPLIED_INIT,
            ParticlesAppliedInput::Applied(v) => particles_scale(v),
        }
    }

    /// 已应用档（`None`＝从未应用）。
    pub fn pref(self) -> Option<i32> {
        match self {
            ParticlesAppliedInput::NeverApplied => None,
            ParticlesAppliedInput::Applied(v) => Some(v),
        }
    }

    /// 审计行标签（`applied`/`never-applied` 分立）。
    pub fn label(self) -> &'static str {
        match self {
            ParticlesAppliedInput::NeverApplied => "never-applied",
            ParticlesAppliedInput::Applied(_) => "applied",
        }
    }
}

/// particles 档位 → 浮点（case 0xb，E-0326 增补一 事实⑥ 精确 `.rdata` 位形）：
/// `0(Low)→0x3e800000 (0.25f)`、`1(Medium 缺省)→0x3f000000 (0.50f)`、
/// `2(High)→0x3f666666 (0.90f)`、其余（`>=3` 或 `<0`）`→0x3f800000 (1.00f)`。
pub fn particles_scale(value: i32) -> f32 {
    f32::from_bits(match value as u32 {
        0 => 0x3e80_0000,
        1 => 0x3f00_0000,
        2 => 0x3f66_6666,
        _ => 0x3f80_0000,
    })
}

/// `FUN_6f023310 pref_id=11 ("particles")` 伴随 4 枚渲染开关（E-0326 增补一 事实⑥）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParticlesPrefSwitches {
    /// `FUN_6f76f2b0`（`+0x970 bit11`）：无符号 `(val as u32) >= 2` 置位。
    pub high_detail_bit11: bool,
    /// `FUN_6f76f750`（`+0x970 bit13` 天气开关）：`val != 0` 置位。
    pub weather_bit13: bool,
    /// `FUN_6f76f8b0`（`+0x964` 岸波开关）：`val != 0` 置位。
    pub shore_waves_964: bool,
    /// `FUN_6f76f8d0`（`+0x970 bit12`）：`val != 0` 置位。
    pub aux_bit12: bool,
}

/// 按 `FUN_6f023310 pref_id=11` 计算 4 枚伴随开关（`Q4_emu_pref11_all_tiers` 真字节对拍）。
pub const fn particles_pref_switches(value: i32) -> ParticlesPrefSwitches {
    let high = (value as u32) >= 2;
    let nz = value != 0;
    ParticlesPrefSwitches {
        high_detail_bit11: high,
        weather_bit13: nz,
        shore_waves_964: nz,
        aux_bit12: nz,
    }
}

/// 全局粒子与天气密度偏好运行态（E-0326 增补一 事实⑥–⑦）。
///
/// 显式区分「偏好从未应用的 `.data` 上电初值 `1.0f`」与「经 `apply_particles_pref` 应用后的档位值」；
/// 仅供给 `PRE2`、`PREM` 与天气系统，**严禁接入 `RIBB` 丝带**。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticlesPrefState {
    /// `[0x6fb689ec]` 全局粒子密度系数（`.data` 初值 `1.0f`）。
    pub density_scale: f32,
    /// `[0x6fb6a73c]` 全局天气密度系数（`.data` 初值 `1.0f`）。
    pub weather_density: f32,
    /// `[0x6fbedffc]` 天气密度脏标。
    pub weather_dirty: bool,
    /// 4 枚伴随开关。
    pub switches: ParticlesPrefSwitches,
    /// 是否已显式应用过 `pref_id=11`。
    pub pref_applied: bool,
}

impl Default for ParticlesPrefState {
    fn default() -> Self {
        Self::new_unapplied()
    }
}

impl ParticlesPrefState {
    /// 上电初态（`.data` 初值 `1.0f`，未应用偏好）。
    pub const fn new_unapplied() -> Self {
        Self {
            density_scale: PARTICLE_DENSITY_UNAPPLIED_INIT,
            weather_density: PARTICLE_DENSITY_UNAPPLIED_INIT,
            weather_dirty: false,
            switches: ParticlesPrefSwitches {
                high_detail_bit11: true,
                weather_bit13: true,
                shore_waves_964: true,
                aux_bit12: true,
            },
            pref_applied: false,
        }
    }

    /// `FUN_6f19a2c0(val)`：范围校验 `0.0f <= val <= 1.0f`，越界返回 `false` 且保留旧值。
    pub fn set_density_checked(&mut self, val: f32) -> bool {
        if !(0.0..=1.0).contains(&val) {
            return false;
        }
        self.density_scale = val;
        true
    }

    /// `FUN_6f76f700(val)`：范围校验 `[0.0f, 1.0f]`，同步写粒子与天气密度并置脏标 `[0x6fbedffc]=1`。
    pub fn set_density_and_weather(&mut self, val: f32) -> bool {
        if !self.set_density_checked(val) {
            return false;
        }
        self.weather_density = val;
        self.weather_dirty = true;
        true
    }

    /// `FUN_6f023310(pref_id=11, pref_val)`：映射粒子密度＋同步写天气＋更新 4 伴随开关。
    pub fn apply_particles_pref(&mut self, pref_val: i32) {
        let scale = particles_scale(pref_val);
        let ok = self.set_density_and_weather(scale);
        debug_assert!(ok);
        self.switches = particles_pref_switches(pref_val);
        self.pref_applied = true;
    }

    /// `FUN_6f766910`/`6f766ad0` 天气发射计数：`weather_bit13` 关返回 `0`，否则 `trunc(1000.0 * weather_density)`。
    pub fn weather_emit_count(&self) -> i32 {
        if !self.switches.weather_bit13 {
            0
        } else {
            (1000.0f32 * self.weather_density) as i32
        }
    }
}

/// `FUN_6f023310` 逐 id 分发语义表（79 项与偏好 id 对齐）。
///
/// 分支集合与 E-0032 定案一致：仅
/// `{5,6,8,9,0xa,0xb,0xc,0xe,0xf,0x15,0x16,0x18,0x19,0x1a,0x1b,0x1c,0x1d,0x1e,
/// 0x1f,0x20,0x27,0x28,0x29,0x2a,0x2b,0x30,0x38,0x39,0x3f}`（29 项）有分支，
/// 其余 50 项（含全部 12 项字符串型）返回 0。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyAction {
    /// switch 无该 id 分支：返回 0，无任何调用。
    NoBranch,
    /// 5 `gamma`：`FUN_6f0e3310((100-v)/100.0f)`（E-0106 gamma 公开 thunk）。
    Gamma,
    /// 6 `modeldetail`：守卫 `(u32)v < 3` → `FUN_6f021140()`；否则返回 0。
    ModelDetail,
    /// 8 `texquality`：`FUN_6f76f820()` + `FUN_6f76f240()`。
    TexQuality,
    /// 9 `miplevel`：`FUN_6f0e3280()`。
    MipLevel,
    /// 0xa `texcolordepth`：`v ∈ {0x10, 0x20}` 才有效；当前态 `FUN_6f0e3350()`
    /// 已是目标档返回 1，否则 `FUN_6f0e3330()` 后返回 1。
    TexColorDepth,
    /// 0xb `particles`：档位浮点（见 [`particles_scale`]）→ `FUN_6f76f700(f)`
    /// + `FUN_6f76f2b0`/`FUN_6f76f750`/`FUN_6f76f8b0`/`FUN_6f76f8d0` 四连。
    Particles,
    /// 0xc `lights`：v 三值同形 `FUN_6f0cc9a0()`。
    Lights,
    /// 0xe `unitshadows`：`FUN_6f76f6c0()`。
    UnitShadows,
    /// 0xf `occlusion`：`FUN_6f76db30()`。
    Occlusion,
    /// 0x15 `spellfilter`：`FUN_6f41db70()`。
    SpellFilter,
    /// 0x16 `maxfps`：`FUN_6f7714c1()` + `FUN_6f057b80()`。
    MaxFps,
    /// 0x18/0x19/0x1a/0x1c/0x1e/0x1f/0x20（`positional`/`environmental`/`music`/
    /// `sfx`/`ambient`/`movement`/`unit`）：同形 `FUN_6f33d2c0(ecx=掩码, edx=偏好值,
    /// push 0)`——掩码见 [`crate::audio::category::PREF_MASKS`]（旧记法
    /// 「`FUN_6f33d2c0(0)`」只录了被 `ret 4` 丢弃的栈参，2026-12-10 按反汇编改述）。
    AudioApply,
    /// 0x1b `musicvolume`：`FUN_6f33cec0(v/100.0f)`。
    MusicVolume,
    /// 0x1d `sfxvolume`：`FUN_6f33cef0(v/100.0f)`。
    SfxVolume,
    /// 0x27 `mousescroll`：守卫对局对象 → `f = v/100.0f`，
    /// `FUN_6f34da20(f)` + `FUN_6f3461e0(f)`。
    MouseScroll,
    /// 0x28 `mousescrolldisable`：守卫 → `FUN_6f34da20()` 返回对象，`+0x30` 写 v。
    MouseScrollDisable,
    /// 0x29 `keyscroll`：守卫 → `FUN_6f34da20(f)` + `FUN_6f3461b0(f)`。
    KeyScroll,
    /// 0x2a `tooltips`：守卫 → 对局对象 `+0x1d0` 写 v。
    Tooltips,
    /// 0x2b `healthbars`：守卫 → 对局对象 `+0x1d8` 写 v。
    HealthBars,
    /// 0x30 `inputsprocket`：恒返回 1，无任何调用。
    InputSprocket,
    /// 0x38 `allyFilter`：守卫 → `FUN_6f34d480(v)`，但**返回 0**（调用后仍报 0）。
    AllyFilter,
    /// 0x39 `creepFilter`：守卫 → `FUN_6f34d4d0(v)`，返回 0。
    CreepFilter,
    /// 0x3f `autosaveReplay`：守卫 → 对局对象 `+0x1d4` 写 v。
    AutosaveReplay,
}

/// `FUN_6f023310` 各 case 消费方 VA（按调用序；与 e0127.md 逐 id 表对合）。
pub const VA_GAMMA_THUNK: u32 = 0x6f0e_3310;
pub const VA_MODELDETAIL_APPLY: u32 = 0x6f02_1140;
pub const VA_TEXQUALITY_A: u32 = 0x6f76_f820;
pub const VA_TEXQUALITY_B: u32 = 0x6f76_f240;
pub const VA_MIPLEVEL_APPLY: u32 = 0x6f0e_3280;
pub const VA_TEXDEPTH_QUERY: u32 = 0x6f0e_3350;
pub const VA_TEXDEPTH_APPLY: u32 = 0x6f0e_3330;
pub const VA_PARTICLES_SET: u32 = 0x6f76_f700;
pub const VA_PARTICLES_B: u32 = 0x6f76_f2b0;
pub const VA_PARTICLES_C: u32 = 0x6f76_f750;
pub const VA_PARTICLES_D: u32 = 0x6f76_f8b0;
pub const VA_PARTICLES_E: u32 = 0x6f76_f8d0;
pub const VA_LIGHTS_APPLY: u32 = 0x6f0c_c9a0;
pub const VA_UNITSHADOWS_APPLY: u32 = 0x6f76_f6c0;
pub const VA_OCCLUSION_APPLY: u32 = 0x6f76_db30;
pub const VA_SPELLFILTER_APPLY: u32 = 0x6f41_db70;
pub const VA_MAXFPS_A: u32 = 0x6f77_14c1;
pub const VA_MAXFPS_B: u32 = 0x6f05_7b80;
pub const VA_AUDIO_TOGGLE: u32 = 0x6f33_d2c0;
pub const VA_MUSICVOLUME_SET: u32 = 0x6f33_cec0;
pub const VA_SFXVOLUME_SET: u32 = 0x6f33_cef0;
pub const VA_GAMEPLAY_QUERY: u32 = 0x6f34_f3a0;
pub const VA_SCROLL_SETTER: u32 = 0x6f34_da20;
pub const VA_MOUSESCROLL_APPLY: u32 = 0x6f34_61e0;
pub const VA_KEYSCROLL_APPLY: u32 = 0x6f34_61b0;
pub const VA_ALLYFILTER_APPLY: u32 = 0x6f34_d480;
pub const VA_CREEPFILTER_APPLY: u32 = 0x6f34_d4d0;

impl ApplyAction {
    /// 该动作按调用序的消费方 VA（守卫查询含内；`NoBranch` 为空）。
    pub fn callee_vas(&self) -> &'static [u32] {
        match self {
            Self::NoBranch | Self::InputSprocket => &[],
            Self::Gamma => &[VA_GAMMA_THUNK],
            Self::ModelDetail => &[VA_MODELDETAIL_APPLY],
            Self::TexQuality => &[VA_TEXQUALITY_A, VA_TEXQUALITY_B],
            Self::MipLevel => &[VA_MIPLEVEL_APPLY],
            Self::TexColorDepth => &[VA_TEXDEPTH_QUERY, VA_TEXDEPTH_APPLY],
            Self::Particles => &[
                VA_PARTICLES_SET,
                VA_PARTICLES_B,
                VA_PARTICLES_C,
                VA_PARTICLES_D,
                VA_PARTICLES_E,
            ],
            Self::Lights => &[VA_LIGHTS_APPLY],
            Self::UnitShadows => &[VA_UNITSHADOWS_APPLY],
            Self::Occlusion => &[VA_OCCLUSION_APPLY],
            Self::SpellFilter => &[VA_SPELLFILTER_APPLY],
            Self::MaxFps => &[VA_MAXFPS_A, VA_MAXFPS_B],
            Self::AudioApply => &[VA_AUDIO_TOGGLE],
            Self::MusicVolume => &[VA_MUSICVOLUME_SET],
            Self::SfxVolume => &[VA_SFXVOLUME_SET],
            Self::MouseScroll => &[VA_GAMEPLAY_QUERY, VA_SCROLL_SETTER, VA_MOUSESCROLL_APPLY],
            Self::MouseScrollDisable => &[VA_GAMEPLAY_QUERY, VA_SCROLL_SETTER],
            Self::KeyScroll => &[VA_GAMEPLAY_QUERY, VA_SCROLL_SETTER, VA_KEYSCROLL_APPLY],
            Self::Tooltips | Self::HealthBars | Self::AutosaveReplay => &[VA_GAMEPLAY_QUERY],
            Self::AllyFilter => &[VA_GAMEPLAY_QUERY, VA_ALLYFILTER_APPLY],
            Self::CreepFilter => &[VA_GAMEPLAY_QUERY, VA_CREEPFILTER_APPLY],
        }
    }

    /// 守卫是否依赖对局对象在场（case 0x27/0x28/0x29/0x2a/0x2b/0x38/0x39/0x3f）。
    pub fn needs_gameplay_object(&self) -> bool {
        matches!(
            self,
            Self::MouseScroll
                | Self::MouseScrollDisable
                | Self::KeyScroll
                | Self::Tooltips
                | Self::HealthBars
                | Self::AllyFilter
                | Self::CreepFilter
                | Self::AutosaveReplay
        )
    }
}

/// 79 项逐 id 分发语义表（下标即偏好 id）。
pub const APPLY_ACTIONS: [ApplyAction; ENTRY_COUNT] = {
    let mut table = [ApplyAction::NoBranch; ENTRY_COUNT];
    table[0x05] = ApplyAction::Gamma;
    table[0x06] = ApplyAction::ModelDetail;
    table[0x08] = ApplyAction::TexQuality;
    table[0x09] = ApplyAction::MipLevel;
    table[0x0a] = ApplyAction::TexColorDepth;
    table[0x0b] = ApplyAction::Particles;
    table[0x0c] = ApplyAction::Lights;
    table[0x0e] = ApplyAction::UnitShadows;
    table[0x0f] = ApplyAction::Occlusion;
    table[0x15] = ApplyAction::SpellFilter;
    table[0x16] = ApplyAction::MaxFps;
    table[0x1b] = ApplyAction::MusicVolume;
    table[0x1d] = ApplyAction::SfxVolume;
    let mut audio = 0;
    while audio < crate::audio::category::PREF_MASKS.len() {
        table[crate::audio::category::PREF_MASKS[audio].pref_id as usize] = ApplyAction::AudioApply;
        audio += 1;
    }
    table[0x27] = ApplyAction::MouseScroll;
    table[0x28] = ApplyAction::MouseScrollDisable;
    table[0x29] = ApplyAction::KeyScroll;
    table[0x2a] = ApplyAction::Tooltips;
    table[0x2b] = ApplyAction::HealthBars;
    table[0x30] = ApplyAction::InputSprocket;
    table[0x38] = ApplyAction::AllyFilter;
    table[0x39] = ApplyAction::CreepFilter;
    table[0x3f] = ApplyAction::AutosaveReplay;
    table
};

/// 按 id 取分发语义（越界 `None`；注意 `FUN_6f023310` 对负 id 同样返回 0）。
pub fn apply_action(id: u32) -> Option<&'static ApplyAction> {
    APPLY_ACTIONS.get(id as usize)
}

/// `FUN_6f023310` 逐 id 分发（E-0127 伪码直译）。
///
/// - `id` 为原始形参（int）：`id > 0x4e`（含负 id 的无符号视图）→ 返回 0，
///   与原始两段检查（`0x4e < id`、`(u32)(id-5) >= 0x3b`）返回值等价；
/// - `value` 为偏好原值（arg2）。
pub fn apply_dispatch(probe: &EngineProbe, id: i32, value: i32) -> DispatchRecord {
    let mut calls: Vec<EngineCall> = Vec::new();
    let mut write: Option<ObjectWrite> = None;
    let mut audio: Option<AudioToggle> = None;
    let mut returned = false;

    if (id as u32) <= MAX_ID {
        match APPLY_ACTIONS[id as usize] {
            ApplyAction::NoBranch => {}
            ApplyAction::Gamma => {
                calls.push(EngineCall {
                    callee: VA_GAMMA_THUNK,
                    arg: CallArg::Float(gamma_scale(value)),
                });
                returned = true;
            }
            ApplyAction::ModelDetail => {
                // 反编译 `param_2 < 3` 为无符号比较。
                if (value as u32) < 3 {
                    calls.push(EngineCall {
                        callee: VA_MODELDETAIL_APPLY,
                        arg: CallArg::Bare,
                    });
                    returned = true;
                }
            }
            ApplyAction::TexQuality => {
                calls.push(EngineCall {
                    callee: VA_TEXQUALITY_A,
                    arg: CallArg::Bare,
                });
                calls.push(EngineCall {
                    callee: VA_TEXQUALITY_B,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::MipLevel => {
                calls.push(EngineCall {
                    callee: VA_MIPLEVEL_APPLY,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::TexColorDepth => {
                if value == 0x10 || value == 0x20 {
                    let want_32bit = value == 0x20;
                    calls.push(EngineCall {
                        callee: VA_TEXDEPTH_QUERY,
                        arg: CallArg::Bare,
                    });
                    if probe.texcolordepth_32bit != want_32bit {
                        calls.push(EngineCall {
                            callee: VA_TEXDEPTH_APPLY,
                            arg: CallArg::Bare,
                        });
                    }
                    returned = true;
                }
            }
            ApplyAction::Particles => {
                let f = particles_scale(value);
                for callee in [
                    VA_PARTICLES_SET,
                    VA_PARTICLES_B,
                    VA_PARTICLES_C,
                    VA_PARTICLES_D,
                    VA_PARTICLES_E,
                ] {
                    calls.push(EngineCall {
                        callee,
                        arg: if callee == VA_PARTICLES_SET {
                            CallArg::Float(f)
                        } else {
                            CallArg::Bare
                        },
                    });
                }
                returned = true;
            }
            ApplyAction::Lights => {
                calls.push(EngineCall {
                    callee: VA_LIGHTS_APPLY,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::UnitShadows => {
                calls.push(EngineCall {
                    callee: VA_UNITSHADOWS_APPLY,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::Occlusion => {
                calls.push(EngineCall {
                    callee: VA_OCCLUSION_APPLY,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::SpellFilter => {
                calls.push(EngineCall {
                    callee: VA_SPELLFILTER_APPLY,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::MaxFps => {
                calls.push(EngineCall {
                    callee: VA_MAXFPS_A,
                    arg: CallArg::Bare,
                });
                calls.push(EngineCall {
                    callee: VA_MAXFPS_B,
                    arg: CallArg::Bare,
                });
                returned = true;
            }
            ApplyAction::AudioApply => {
                // 七臂：`mov edx,偏好值` + `mov ecx,类别掩码` + `push 0` →
                // `FUN_6f33d2c0`（掩码单源 = `audio::category`）。
                let mask = crate::audio::category::mask_for_pref(id as u32)
                    .expect("AudioApply 由 PREF_MASKS 生成");
                calls.push(EngineCall {
                    callee: VA_AUDIO_TOGGLE,
                    arg: CallArg::Int(0),
                });
                audio = Some(AudioToggle {
                    pref_id: id as u32,
                    mask,
                    enable: value != 0,
                });
                returned = true;
            }
            ApplyAction::MusicVolume => {
                calls.push(EngineCall {
                    callee: VA_MUSICVOLUME_SET,
                    arg: CallArg::Float(percent_scale(value)),
                });
                returned = true;
            }
            ApplyAction::SfxVolume => {
                calls.push(EngineCall {
                    callee: VA_SFXVOLUME_SET,
                    arg: CallArg::Float(percent_scale(value)),
                });
                returned = true;
            }
            ApplyAction::MouseScroll => {
                calls.push(EngineCall {
                    callee: VA_GAMEPLAY_QUERY,
                    arg: CallArg::Bare,
                });
                if probe.gameplay_object_present {
                    let f = percent_scale(value);
                    calls.push(EngineCall {
                        callee: VA_SCROLL_SETTER,
                        arg: CallArg::Float(f),
                    });
                    calls.push(EngineCall {
                        callee: VA_MOUSESCROLL_APPLY,
                        arg: CallArg::Float(f),
                    });
                    returned = true;
                }
            }
            ApplyAction::MouseScrollDisable => {
                calls.push(EngineCall {
                    callee: VA_GAMEPLAY_QUERY,
                    arg: CallArg::Bare,
                });
                if probe.gameplay_object_present {
                    calls.push(EngineCall {
                        callee: VA_SCROLL_SETTER,
                        arg: CallArg::Bare,
                    });
                    write = Some(ObjectWrite {
                        source: ObjectSource::ScrollSetter,
                        offset: 0x30,
                        value,
                    });
                    returned = true;
                }
            }
            ApplyAction::KeyScroll => {
                calls.push(EngineCall {
                    callee: VA_GAMEPLAY_QUERY,
                    arg: CallArg::Bare,
                });
                if probe.gameplay_object_present {
                    let f = percent_scale(value);
                    calls.push(EngineCall {
                        callee: VA_SCROLL_SETTER,
                        arg: CallArg::Float(f),
                    });
                    calls.push(EngineCall {
                        callee: VA_KEYSCROLL_APPLY,
                        arg: CallArg::Float(f),
                    });
                    returned = true;
                }
            }
            ApplyAction::Tooltips | ApplyAction::HealthBars | ApplyAction::AutosaveReplay => {
                calls.push(EngineCall {
                    callee: VA_GAMEPLAY_QUERY,
                    arg: CallArg::Bare,
                });
                if probe.gameplay_object_present {
                    let offset = match APPLY_ACTIONS[id as usize] {
                        ApplyAction::Tooltips => 0x1d0,
                        ApplyAction::HealthBars => 0x1d8,
                        _ => 0x1d4,
                    };
                    write = Some(ObjectWrite {
                        source: ObjectSource::GameplayQuery,
                        offset,
                        value,
                    });
                    returned = true;
                }
            }
            ApplyAction::InputSprocket => {
                // 恒返回 1，无调用。
                returned = true;
            }
            ApplyAction::AllyFilter | ApplyAction::CreepFilter => {
                calls.push(EngineCall {
                    callee: VA_GAMEPLAY_QUERY,
                    arg: CallArg::Bare,
                });
                if probe.gameplay_object_present {
                    let callee = if id == 0x38 {
                        VA_ALLYFILTER_APPLY
                    } else {
                        VA_CREEPFILTER_APPLY
                    };
                    calls.push(EngineCall {
                        callee,
                        arg: CallArg::Int(value),
                    });
                    // 伪码：调用后仍 `return 0`。
                    returned = false;
                }
            }
        }
    }

    let mut arr = [None; 5];
    for (i, call) in calls.into_iter().take(5).enumerate() {
        arr[i] = Some(call);
    }
    DispatchRecord {
        returned,
        calls: arr,
        write,
        audio,
    }
}

/// 分发过程中的调用/写入收集器。
///
/// 形状级登记的**未追踪调用**（函数体未取证，不猜语义）：
/// - `FUN_6f771125`：`FUN_6f023240` 每条路径（含 id 越界、读失败）的恒触发尾调；
/// - `FUN_6f023e00`：`FUN_6f026df0`/`FUN_6f38e650` 的前置调用；
/// - `FUN_6f0ab3b0`：`FUN_6f38e650` 前置 `FUN_6f0ab3b0(byte(宿主+0x16c), 1)`
///   （宿主字节不属偏好面，未建模；差异修正的 `FUN_6f0ab3b0(v, 0)` 在
///   [`ApplySink::calls`] 按形状登记）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ApplySink {
    pub calls: Vec<EngineCall>,
    pub writes: Vec<ObjectWrite>,
    pub untraced: Vec<u32>,
}

/// 未追踪调用 VA。
pub const VA_FUN_6F771125: u32 = 0x6f77_1125;
pub const VA_FUN_6F023E00: u32 = 0x6f02_3e00;
pub const VA_FUN_6F0AB3B0: u32 = 0x6f0a_b3b0;
pub const VA_FUN_6F0BF2F0: u32 = 0x6f0b_f2f0;
pub const VA_FUN_6F0BE2D0: u32 = 0x6f0b_e2d0;

/// `FUN_6f023240` 产出的单 id 应用结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ApplyOutcome {
    /// 消费方分派返回值；`None` = id 越界或缓存读失败（未分发）。
    pub dispatched: Option<bool>,
    /// 音频类别应用参数。
    pub audio: Option<AudioToggle>,
}

/// `FUN_6f38e650` 差异重应用的比较来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReapplyCompare {
    /// `FUN_6f7712e0()`：滚动速度实时值。
    ScrollSpeed,
    /// `FUN_6f0be360(0x20)`：对局标志位实时值。
    GameplayFlag,
}

/// `FUN_6f38e650` 差异重应用序（7 项，调用序即表序；E-0032 伪码）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReapplySpec {
    pub id: u32,
    pub compare: ReapplyCompare,
}

pub const GAMEPLAY_REAPPLY_ORDER: [ReapplySpec; 7] = [
    ReapplySpec {
        id: 0x27,
        compare: ReapplyCompare::ScrollSpeed,
    },
    ReapplySpec {
        id: 0x28,
        compare: ReapplyCompare::GameplayFlag,
    },
    ReapplySpec {
        id: 0x29,
        compare: ReapplyCompare::ScrollSpeed,
    },
    ReapplySpec {
        id: 0x2a,
        compare: ReapplyCompare::GameplayFlag,
    },
    ReapplySpec {
        id: 0x2b,
        compare: ReapplyCompare::GameplayFlag,
    },
    ReapplySpec {
        id: 0x3b,
        compare: ReapplyCompare::GameplayFlag,
    },
    ReapplySpec {
        id: 0x2d,
        compare: ReapplyCompare::GameplayFlag,
    },
];

/// `FUN_6f38e650` 重应用循环的实时值来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveValues {
    /// `FUN_6f7712e0()`。
    pub scroll_speed: i32,
    /// `FUN_6f0be360(0x20)`。
    pub gameplay_flag: i32,
}

/// 单项差异重应用结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReapplyOutcome {
    pub id: u32,
    /// 缓存值与实时值是否不同（不同才触发 `FUN_6f023240`）。
    pub differed: bool,
    /// 触发时的分派返回值；未触发为 `None`。
    pub dispatched: Option<bool>,
}

impl RuntimePreferences {
    /// `FUN_6f023240`（比较/应用单 id）：按值类型读缓存后分发。
    ///
    /// - 整型：读缓存（未命中物化默认值）→ `FUN_6f023310(id, v)`；
    /// - 字符串：读缓存 → `FUN_6f023300`（恒返回 0，无应用动作，E-0032/E-0036）；
    /// - id 越界：不分发；
    /// - `FUN_6f771125()` 尾调每条路径恒触发（sink.untraced 登记）。
    pub fn apply_loaded(
        &mut self,
        probe: &EngineProbe,
        id: i32,
        sink: &mut ApplySink,
    ) -> Option<ApplyOutcome> {
        sink.untraced.push(VA_FUN_6F771125);
        if id < 0 || id as u32 > MAX_ID {
            return None;
        }
        let id = id as u32;
        let (dispatched, audio) = match ENTRY_DATA[id as usize].kind {
            ValueKind::Int => {
                let value = self.read_int(id);
                let record = apply_dispatch(probe, id as i32, value);
                sink.calls.extend(record.calls.iter().flatten());
                sink.writes.extend(record.write);
                (Some(record.returned), record.audio)
            }
            ValueKind::Text => {
                // 读成功才走 `FUN_6f023300`；id 域内读取恒成功。
                (self.read_text(id).map(|_| false), None)
            }
        };
        Some(ApplyOutcome { dispatched, audio })
    }

    /// `FUN_6f026df0`（批量应用入口）：前置 `FUN_6f023e00()`（未追踪）后
    /// 按 [`BATCH_APPLY_ORDER`] 逐个 `FUN_6f023240`。
    pub fn apply_batch(&mut self, probe: &EngineProbe, sink: &mut ApplySink) -> Vec<ApplyOutcome> {
        sink.untraced.push(VA_FUN_6F023E00);
        BATCH_APPLY_ORDER
            .iter()
            .map(|&id| {
                self.apply_loaded(probe, id as i32, sink)
                    .unwrap_or(ApplyOutcome {
                        dispatched: None,
                        audio: None,
                    })
            })
            .collect()
    }

    /// `FUN_6f38e650`（对局差异重应用）：守卫对局对象在场后，按
    /// [`GAMEPLAY_REAPPLY_ORDER`] 逐项「缓存值 ≠ 实时值 → `FUN_6f023240` + 修正形状」。
    ///
    /// 修正形状（E-0032 伪码）：
    /// - 滚动速度项（0x27/0x29）：`FUN_6f0ab3b0(缓存值 as f32, 0)`（**不**除 100）；
    /// - 标志项（0x28/0x2a/0x2b/0x3b/0x2d）：缓存值 0 → `FUN_6f0bf2f0(0x20)`，
    ///   非 0 → `FUN_6f0be2d0(0x20)`（差异守卫保证原内层条件成立）。
    /// 0x3b/0x2d 不在 `FUN_6f023310` switch 内——分派恒 0、无引擎调用，
    /// 只有标志修正生效。
    pub fn apply_gameplay_reapply(
        &mut self,
        probe: &EngineProbe,
        live: &LiveValues,
        sink: &mut ApplySink,
    ) -> Vec<ReapplyOutcome> {
        let mut out = Vec::new();
        if !probe.gameplay_object_present {
            return out;
        }
        sink.untraced.push(VA_FUN_6F023E00);
        sink.untraced.push(VA_FUN_6F0AB3B0);
        for spec in GAMEPLAY_REAPPLY_ORDER {
            let cached = self.read_int(spec.id);
            let live_value = match spec.compare {
                ReapplyCompare::ScrollSpeed => live.scroll_speed,
                ReapplyCompare::GameplayFlag => live.gameplay_flag,
            };
            if cached == live_value {
                out.push(ReapplyOutcome {
                    id: spec.id,
                    differed: false,
                    dispatched: None,
                });
                continue;
            }
            let dispatched = self
                .apply_loaded(probe, spec.id as i32, sink)
                .and_then(|o| o.dispatched);
            match spec.compare {
                ReapplyCompare::ScrollSpeed => sink.calls.push(EngineCall {
                    callee: VA_FUN_6F0AB3B0,
                    arg: CallArg::Float(cached as f32),
                }),
                ReapplyCompare::GameplayFlag => {
                    let callee = if cached == 0 {
                        VA_FUN_6F0BF2F0
                    } else {
                        VA_FUN_6F0BE2D0
                    };
                    sink.calls.push(EngineCall {
                        callee,
                        arg: CallArg::Int(0x20),
                    });
                }
            }
            out.push(ReapplyOutcome {
                id: spec.id,
                differed: true,
                dispatched,
            });
        }
        out
    }
}

/// `FUN_6f026df0` 批量应用序（16 项，调用序即表序；E-0032 伪码）。
pub const BATCH_APPLY_ORDER: [u32; 16] = [
    0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x18, 0x19, 0x05, 0x09, 0x0a, 0x0b, 0x15, 0x16, 0x30,
];
