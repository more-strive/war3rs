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
//! - FXENV-EV4（2026-12-07 取证窗）消费：门位勘误定谳——刷新门＝`[rec+0xd]` bit2
//!   （`0x04`，`test al,4` @0x6f18e70d）、臂选＝bit1（`0x02`，`test al,2`
//!   @0x6f18e712；置→`vt+8`、清→`vt+4`），旧常量 `0x10/0x04` 作废；装配槽生产者
//!   `[+0x398]=config("Misc","ScaledAnimTime")＝60.0`、`[+0x39c]=config("Misc",
//!   "DayHours")＝24.0`（缺键出参默认 `0`，FUN_6f02a4b0(ecx=&out, edx=节,
//!   栈=(键,默认))）；注册原语 `FUN_6f18ecd0`（登记即 `|=0x04` 武装，[+0x10/+0x14/
//!   +0x18]=cbfn/ctx/flag）；刷新派发体＝注册的 cb A/B/C 本体（EV4 D）；帧宿主
//!   读序＝槽7→槽8→天空站边界→槽7 二读→`[+0x18c..0x194]` 12B 直写（EV4 E ②③⑤⑦）。
//! - FXENV-EV6（2026-12-07 取证窗）消费：`FUN_6f18ec20` 宿主槽读改写核（merge-write）
//!   ＝`FUN_6f18ea90(edx=槽号直通)` 读现值→param_2 位 0/1/2＝x/y/z 保留现值旗逐分量
//!   合并→`FUN_6f18e850(3,&vec)` 写回同槽（栈=(&vec,flags)、edx 不可见——Ghidra
//!   渲染「第二参」＝栈参 flags，0x6f368d60 站伪码第二参 0 与字节钉 `mov edx,1`
//!   对勘即证）；`FUN_6f0956b0` 模型设置记录施加体（rec 旗 &4 刻度/&1 槽 7 位写/
//!   &2 度→弧度旋转/[rec+0x2c]==1 槽 8 写 else 双标量；尾 `entry+0xc|=entry+0x10|1`
//!   标旗）↔ e700 `entry+0xd&4` 读门＝**写侧标旗→读侧刷新读写闭环**；55 站 edx
//!   权威表（槽族 {0,1,4,5,7,8} 全谱——EV5「kind 0/1＝唯一已知派发通道」收窄）
//!   与四条 EV5 启发式 edx 勘误照录（0x6f2bada7→4/0x6f3934f4→1/0x6f2d849b→1/
//!   0x6f394093→4）。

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

// ── E11/EV4 光照回调读数偏移/门位钉（E-0313 EV2 F＋EV3 C 勘后＋EV4 门位勘误定谳；
// 光照域＝CGameUI 单例本体，EV4 A 勘误候选——`[CGameUI+0x3bc]`＝事件监听管理器非光照域，
// 产品 `LightDomainState` 独立建模＝承载等价）──

/// `[light+0x398]`：昼归一插值软乘操作数（EV4 B：`config("Misc","ScaledAnimTime")`，
/// ctor 零站 0x6f34a274、值站 0x6f35f624；真档 60.0）。
pub const LIGHT_BLEND_MUL_OFF: u32 = 0x398;
/// `[light+0x39c]`：昼归一插值软除操作数（EV4 B：`config("Misc","DayHours")`，
/// ctor 零站 0x6f34a27e、值站 0x6f35f644；真档 24.0）。
pub const LIGHT_BLEND_DIV_OFF: u32 = 0x39c;
/// `[light+0x19c]`：光照域槽宿主对象（`FUN_6f362650`/帧宿主读链入参；EV4 A：ctor 经
/// `FUN_6f357810→FUN_6f36d530` 挂接，产品承载＝显式输入）。
pub const LIGHT_COLORMAP_OBJ_OFF: u32 = 0x19c;
/// `[light+0x18c]`：12B 快照直拷源（`FUN_6f36ea70`；EV4 B/E：帧宿主每主支帧槽 7 二读
/// 12B 无条件直写 0x6f3687ff..0e，init `FUN_6f343460` @0x6f343568 写 0.0f）。
pub const LIGHT_SNAPSHOT_OFF: u32 = 0x18c;
/// `FUN_6f343150/6f3431c0` 读 `[obj+0x34]`＝内层取数体上下文（`FUN_6f18e700` 的 ecx）。
pub const LIGHT_SLOT_HOST_OFF: u32 = 0x34;
/// `FUN_6f18e700` 读 `[inner+0x10]`＝槽表基（表项 4B 记录指针）。
pub const LIGHT_SLOT_TABLE_OFF: u32 = 0x10;
/// 槽号＝`edx=8`（`FUN_6f3431c0`/`FUN_6f342890` 内 `mov edx,8` @0x6f3431c6/0x6f342896；
/// push 的 3 不参与选址，EV3 C＋EV4 D 定谳）＝回调 B 的读槽。
pub const LIGHT_SLOT_INDEX: usize = 8;
/// 槽号＝`edx=7`（`FUN_6f343150` 内 `mov edx,7` @0x6f343156）＝帧宿主读站②③⑦的
/// 槽（EV4 E；第二读 12B 直写 `[+0x18c..0x194]`＝回调 C 源）。
pub const LIGHT_SLOT_INDEX_SNAPSHOT_SRC: usize = 7;
/// `[rec+0x0d]` 门字节 bit2＝刷新回调门（EV4 D 勘误定谳：`test al,4` @0x6f18e70d；
/// 旧常量 `0x10` 作废）。注册原语 `FUN_6f18ecd0` 登记即 `or byte [rec+0xd],4`
/// （@0x6f18ece8）武装。
pub const SLOT_GATE_REFRESH: u8 = 0x04;
/// `[rec+0x0d]` 门字节 bit1＝刷新回调臂选择（EV4 D 勘误定谳：`test al,2`
/// @0x6f18e712；置＝`vt+8`、清＝`vt+4`；旧常量 `0x04` 作废）。
pub const SLOT_GATE_VT8: u8 = 0x02;
/// `[rec+0x1c]`：12B 快照出参（`FUN_6f18e700` 的读数源）。
pub const LIGHT_SLOT_SNAPSHOT_OFF: u32 = 0x1c;
/// `FUN_6f35efb0` 装配查表节名（`0x6f951b14`＝`'Misc'`，EV4 §7 串钉）。
pub const LIGHT_CONFIG_SECTION: &str = "Misc";
/// `[+0x398]` 装配键名（`0x6f9793b8`＝`'ScaledAnimTime'`，EV4 §7 串钉）。
pub const LIGHT_CONFIG_KEY_SCALED_ANIM_TIME: &str = "ScaledAnimTime";
/// `[+0x39c]` 装配键名（`0x6f974700`＝`'DayHours'`，EV4 §7 串钉）。
pub const LIGHT_CONFIG_KEY_DAY_HOURS: &str = "DayHours";

// ── FXENV-EV6 merge-write／标旗协议／55 站权威表（EV6 §C/§D；体级锚＝resolve raw
// FUN_6f18ec20 全形伪码＋b3 raw FUN_6f0956b0/FUN_6f094e00＋b1 raw FUN_6f094dd0 习语
// 助手＋在库 huddyn-f-round4 FUN_6f2baa70 同习语）──

/// `FUN_6f18ec20` param_2 位 0＝x 分量保留现值旗（EV6 §C jobA 反编译：位清＝取实参
/// `param_1[0]`、位置＝保留 `FUN_6f18ea90` 读出现值；伪码三分支序 4→2→1）。
pub const MERGE_FLAG_KEEP_X: u32 = 0x1;
/// 位 1＝y 分量保留现值旗（位清＝取实参 `param_1[1]`）。
pub const MERGE_FLAG_KEEP_Y: u32 = 0x2;
/// 位 2＝z 分量保留现值旗（位清＝取实参 `param_1[2]`）。
pub const MERGE_FLAG_KEEP_Z: u32 = 0x4;

/// `FUN_6f0956b0` 施加体尾段标旗 mark 值＝1（`*(uint*)(edx+0xc) |= *(uint*)(edx+0x10) | 1`）。
pub const ENTRY_FLAG_MARK_APPLY: u32 = 1;
/// 同习语 mark=5 形（`0x6f2baa70` Profile 屏构造站＝`*puVar5 |= *(uint*)(…+0x10) | 5`；
/// 助手 `FUN_6f094dd0` 本体＝`in_ECX+0xc |= in_ECX+0x10 | param_1`＝mark 参数化形）。
pub const ENTRY_FLAG_MARK_IDIOM_FIVE: u32 = 5;

/// EV6 §C 55 站 edx 权威表——直调 `FUN_6f18ea90` 21 站分布（除体内站 0x6f18ec45
/// 全 {7,8}：槽 7×11＋槽 8×10；EV5「edx 7/8 直钉站全数」复验维持）。
pub const SLOT_READ_DIRECT_DISTRIBUTION: [(usize, u32); 2] = [(7, 11), (8, 10)];

/// EV6 §C——包装 `FUN_6f18ec20` 33 站逐站 edx 权威分布。**槽语义（EV6 §C 容器体级
/// 消费面，只注记不建模——产品无臂域）**：槽 0＝UI 全屏 quad 位（{−1,0.8,−1} 形写
/// 站 0x6f2baa70＝Profile 屏构造、0x6f393f70＝同类屏构造；0x6f2d8110 if 支双写）；
/// 槽 1＝Ping/标记位（0x6f393280＝`PingColor`/`PingAttackColor` MiscData 键＋相机界
/// [+0x644..0x650] 钳位＋[+0x5d8]/[+0x5e0] 0x28 步长 16 项环形缓冲；0x6f3be7d0＝
/// `PingWaypointColor` 路径点 Ping 同槽）；槽 4/5＝UI 控件位/尺寸（0x6f094e00＝控件
/// 渲染态施加体：旗域 [this+0]&{0xc,8,0x20,2,0x10,1} 门→eba0 色/ed50 刻度→
/// ec20(this+12/+18,0) 写槽 4/5）；槽 7/8＝精灵绘制锚点读（FUN_6f182300 draw 体
/// FUN_6f133540/U-14 解析→双读→FUN_6f12f0a0 消费；帧宿主经 FUN_6f343150/6f3431c0
/// 落 [CGameUI+0x18c..0x194]）。**EV5「kind 0/1＝模型槽 0/1 唯一已知派发通道」收窄
/// 为槽族 {0,1,4,5,7,8} 全谱**（EV6 §C 勘误语句照录）。
pub const MERGE_WRITE_WRAPPER_SLOT_DISTRIBUTION: [(usize, u32); 6] =
    [(0, 5), (1, 16), (4, 5), (5, 1), (7, 3), (8, 3)];

/// EV5 §7 启发式 kind01 五站四处 edx 勘误（EV6 §C 桥级权威表定谳；启发式把
/// `push 0` 栈参误读为 edx=0，EV5 已标「非断言面」）。
///
/// 节内张力登记（勘误候选候选，不改证据原文归归属窗复核）：0x6f2bada7∈FUN_6f2baa70
/// （b1 resolve 权威容器），该容器唯一 ec20 站＝伪码 {−1,0.8,−1} 形写站，勘误后属
/// 槽 4；而 EV6 §C 槽 0 行引用「0x6f2baa70＝Profile 屏构造」为槽 0 形写站——两说
/// 并存，§C 槽 0 行例证站归属须取证窗复核。
pub const EV5_HEURISTIC_EDX_ERRATA: [(&str, u8); 4] = [
    ("0x6f2bada7", 4),
    ("0x6f3934f4", 1),
    ("0x6f2d849b", 1),
    ("0x6f394093", 4),
];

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

/// 光照回调本体三式（EV4 D：**刷新回调即注册的 cb A/B/C 本体**——EV2 F/EV3 C 已档
/// 三体，「回调体未取证」就此闭）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightSlotCallback {
    /// 回调 A `FUN_6f36ea90`：`out = soft_div(soft_mul([+0x398], T), [+0x39c])`
    /// （4B 写入 `*out`；emu L.A 位型钉）。
    DayBlend,
    /// 回调 B `FUN_6f362650`：槽 8 链读 12B 拷 `out`。
    ColormapSlot,
    /// 回调 C `FUN_6f36ea70`：`[+0x18c]` 12B 直拷 `out`。
    Snapshot18c,
}

/// `FUN_6f18ecd0`/`FUN_6f18e700` 槽记录（EV4 C/D 记录结构定谳：`[inner+0x10]` 槽表项
/// 指向；`+0` vt／`+4/+8` 有序链／`+0xc` 类型字节／`+0xd` 门字节（bit0=入列、bit1=臂选、
/// bit2=刷新门）／`+0x10` cbfn／`+0x14` ctx／`+0x18` 旗(float)／`+0x1c..+0x27` 快照 12B）。
///
/// 模型自身槽 0/1 与全局宿主槽 7/8 **各用自己的记录**（EV4 C：注册站全部落在模型上；
/// 帧宿主/Draw 只读全局宿主槽 7/8）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightSlotRecord {
    /// `[rec+0x0d]` 门字节：bit2＝刷新门（`0x04`）、bit1＝臂选（`0x02`）。
    pub gate: u8,
    /// `[rec+0x1c..0x27]` 12B 快照。
    pub snapshot: [f32; 3],
    /// `[rec+0x10]` 已绑定回调（`None`＝引擎 cbfn 0：刷新分派只清门）。
    pub cbfn: Option<LightSlotCallback>,
    /// `[rec+0x18]` 旗（`movss` 按 float 存＝`FUN_6f18ee20` 有序插入优先级；注册站
    /// 全部传 `0.0`）。
    pub flag: f32,
    /// 刷新体宽度＝12B 型（EV4 D：slot1/3 族 `0x6f96476c` 的 `vt+4` 体 `movq`
    /// 预置/提交 12B）；`false`＝4B 型（slot2/7＝槽 7、slot6/8＝槽 8、slot5 族——
    /// raw 伪码 `local_8 = [rec+0x1c]` 4B 预置；提交宽＝vt+0xc setter 写回宽，
    /// E-0336 事实① `[rec+0x1c]←*edx` 4B（644/7a8 族））。
    pub wide_refresh: bool,
    /// 审计：`FUN_6f18ecd0` 注册次数（含重注册；登记即再武装）。
    pub register_count: u32,
    /// 审计：`FUN_6f18ee20` 有序插入次数（EV4 C 插入条件＝门 bit0 ∨ cbfn≠0
    /// 〔E-0336 Q7 定谳〕；产品注册恒 cbfn≠0＝恒插入）。
    pub ordered_inserts: u32,
    /// `[entry+0x0c]` 字节本值（EV6 D.2 entry 结构读法＝旗；EV4 C 槽记录读法＝类型
    /// 字节〔模型 slot0=6/slot1=3〕——同一偏移双读法未裁决＝表基身份沿留，产品承载
    /// 本值不裁定语义归属）。标旗习语 dword 低字节写站。
    pub entry_flag_0c: u8,
    /// `[entry+0x10]` dword 本值（EV6 D.2 读法＝掩码——标旗习语源操作数
    /// `dword[entry+0xc] |= dword[entry+0x10] | mark`；EV4 C 读法＝cbfn。**同一偏移
    /// 双读法冲突**：产品与 `cbfn` 分立承载、互不合并互不回写，裁决归取证窗）。
    /// 引擎 mask 运行期真值未取证＝显式输入（零态缺省 0＝非引擎值，登记）。
    pub entry_mask_10: u32,
}

impl LightSlotRecord {
    /// 写侧标旗（EV6 §C 装载链尾段 idiom 字节形；体级锚＝b3 raw `FUN_6f0956b0` 尾段
    /// `*(uint*)(edx+0xc) |= *(uint*)(edx+0x10) | 1`、b1 raw `FUN_6f094dd0` 助手本体
    /// `in_ECX+0xc |= in_ECX+0x10 | param_1`、在库 huddyn-f-round4 `FUN_6f2baa70`
    /// 同习语 `| 5` 形）。
    ///
    /// dword 语义（+0xc 起 4 字节）：`v = entry_mask_10 | mark` → `[+0xc] |= v 低 8 位`、
    /// `[+0xd]`（读核门字节）`|= v 第 2 字节`、`[+0xe]/[+0xf] |= 第 3/4 字节`
    /// （**产品未承载 +0xe/+0xf**＝读核门域外登记）。读侧对合＝[`DayNightState::
    /// read_host_slot`] 的 `[entry+0xd] & 0x04` 刷新门（EV4 D）——mask 含 `0x400`
    /// 时标旗即武装刷新门＝「装载/设置施加→标旗→下次槽读触发刷新回调」读写闭环
    /// （EV6 §C 定谳；引擎 mask 运行期真值未取证＝显式输入演示）。
    pub fn mark_entry_flags(&mut self, mark: u32) {
        let v = self.entry_mask_10 | mark;
        self.entry_flag_0c |= (v & 0xff) as u8;
        self.gate |= ((v >> 8) & 0xff) as u8;
    }
}

/// `[obj+0x34]` → 槽取数体 `FUN_6f18e700` 上下文（ecx=inner）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightSlotHost {
    /// `[inner+0x10]` 槽表：表项 4B 记录指针（`None`＝空项）；引擎消费面＝槽 7/8
    /// （帧宿主 FUN_6f368480 读站②③⑦与 Draw 侧 FUN_6f182300），其余槽号消费方
    /// 不在本读数面（登记沿留）。
    pub slot_table: Vec<Option<LightSlotRecord>>,
}

/// `[light+0x19c]` 光照域槽宿主对象（`FUN_6f362650` 链入参＋帧宿主读链宿主；
/// EV4 A：CGameUI ctor 经 `FUN_6f357810→FUN_6f36d530` 挂接，产品承载＝显式输入）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightColormapObject {
    /// `[obj+0x34]`（`FUN_6f343150/6f3431c0` 读出转交 `FUN_6f18ea90→FUN_6f18e700`）。
    pub slot_host: Option<LightSlotHost>,
}

/// 光照域模型槽（`[light+0x338]` day、`[+0x33c]` night、`[+0x354]` sky）。
///
/// EV4 C/F：每模型＝CSpriteUber_（工厂 `FUN_6f1850d0(ecx=1)`，ctor `FUN_6f180800`
/// 九记录槽表）；注册目标＝**模型自身槽 0/1**（cb A→槽 0、cb B/C→槽 1），ctor
/// 记录初值＝槽 0 门 `1`（bit0 入列）、槽 1 门 `0`（§5 钉）。模型自身槽 0/1 的
/// 读侧触发体（装载完成链）未逐＝U-13（产品无读路径）。
#[derive(Debug, Clone, PartialEq)]
pub struct LightModelSlot {
    pub object_id: u32,
    pub path: String,
    pub load_requests: u32,
    /// 模型自身槽 0 记录（ctor 门初值 `1`；注册 cb A、type 6）。
    pub slot0: LightSlotRecord,
    /// 模型自身槽 1 记录（ctor 门初值 `0`；注册 cb B/C、type 3）。
    pub slot1: LightSlotRecord,
}

impl LightModelSlot {
    /// 新模型 ctor 形（`FUN_6f180800` 九记录槽表的槽 0/1 两记录；快照初值
    /// slot0/1 未钉＝承载零值非证据，§5 仅钉 slot2/7=1.0f、slot6=0xff、slot8=−1）。
    fn new_model(object_id: u32, path: &str) -> Self {
        Self {
            object_id,
            path: path.to_string(),
            load_requests: 1,
            slot0: LightSlotRecord {
                gate: 1,
                ..LightSlotRecord::default()
            },
            slot1: LightSlotRecord::default(),
        }
    }
}

/// `FUN_6f0956b0` 模型设置记录（`[this+0x98]` rec；EV6 §C 装载完成链体级，b3 raw
/// 反编译全形转录；旗域＝`rec+0` 字节：bit2=刻度臂、bit0=槽 7 位写臂、bit1=旋转臂）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ModelSettingsRecord {
    /// `rec+0` 旗字节（伪码 `**(byte **)(in_ECX+0x98) & 4/1/2` 三臂）。
    pub flags: u8,
    /// `rec+4..+0xc`：槽 7 merge-write 实参 vec3（站 0x6f095705＝edx 7；flags=0
    /// ＝三分量全取）。
    pub slot7_vec: [f32; 3],
    /// `rec+0x10`：旋转角（度）——bit1 臂经 `(deg × 3.1415927) / 180.0`（伪码
    /// 浮点渲染；x87 双舍入 vs SSE f32 链未取证＝产品 f32 链显式口径）。
    pub rotation_degrees: f32,
    /// `rec+0x14..+0x1c`：槽 8 merge-write 实参 vec3（站 0x6f095755＝edx 8）。
    pub slot8_vec: [f32; 3],
    /// `rec+0x20`：else 支第二标量（ed50 依赖接口；伪码序＝先 +0x24 后 +0x20）。
    pub scalar_20: f32,
    /// `rec+0x24`：else 支第一标量。
    pub scalar_24: f32,
    /// `rec+0x28`：刻度标量（bit2 臂 ed50 依赖接口）。
    pub scale_28: f32,
    /// `rec+0x2c`：形态判别（`==1` → 槽 8 merge-write；否则双标量）。
    pub form_2c: i32,
}

/// [`DayNightState::apply_model_settings`] 施加报告（审计面；ed50/fae0/a2570/f1a0
/// 依赖接口只记形不造行为——ed50 刻度/旋转标量臂、fae0/a2570/f1a0 引用计数对＝
/// 引擎内存机制，未逐体＝登记）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ModelSettingsApplyReport {
    /// rec 缺（引擎 `[this+0x98]==0` 早退）＝施加体零效果。
    pub rec_absent: bool,
    /// bit2 刻度臂点火（值＝`[rec+0x28]`；ed50 承载面沿留）。
    pub scale_arm: Option<f32>,
    /// bit0 槽 7 位写（merge-write 合并结果；产品宿主槽表承载）。
    pub slot7_merged: Option<[f32; 3]>,
    /// bit1 旋转臂弧度值（`(deg × 3.1415927) / 180.0`；ed50 承载面沿留）。
    pub rotation_radians: Option<f32>,
    /// `form==1` 槽 8 写（merge-write 合并结果）。
    pub slot8_merged: Option<[f32; 3]>,
    /// `form!=1` 双标量（序＝先 +0x24 后 +0x20）。
    pub scalar_arms: Option<(f32, f32)>,
    /// 尾段标旗已落（mark=1；字节效果见 [`LightSlotRecord::mark_entry_flags`]）。
    pub flag_marked: bool,
}

/// `FUN_6f02a4b0` 装配结果（EV4 B：`[CGameUI+0x398]/[+0x39c]` 两槽）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LightDomainConfig {
    /// `[+0x398]`＝`config("Misc","ScaledAnimTime")`。
    pub scaled_anim_time: f32,
    /// `[+0x39c]`＝`config("Misc","DayHours")`。
    pub day_hours: f32,
}

impl LightDomainConfig {
    /// `FUN_6f35efb0` 装配站转录（EV4 B；值站 0x6f35f624/0x6f35f644，ctor 零站
    /// 0x6f34a274/0x6f34a27e）：按 `FUN_6f02a4b0(ecx=&out, edx=节名, 栈=(键, 默认))`
    /// 参序查 `[Misc]` 两键，**缺节/缺键＝出参默认 `0`（push 0 钉）恒返回不报错不猜**。
    /// 真档（`Units\MiscData.txt`，War3Patch.mpq，sha256 `430bbacf…`）＝`60`/`24`。
    ///
    /// 解析语义＝`[Misc]` 节内 `键 = 值` 行（引擎 INI 键值查表等价面）；值经 f32
    /// 解析，解析失败行同缺键（出参默认）。
    pub fn from_miscdata(text: &str) -> Self {
        let mut out = Self::default();
        let mut in_misc = false;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                in_misc = line[1..line.len() - 1].eq_ignore_ascii_case(LIGHT_CONFIG_SECTION);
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
            if key.eq_ignore_ascii_case(LIGHT_CONFIG_KEY_SCALED_ANIM_TIME) {
                out.scaled_anim_time = val;
            } else if key.eq_ignore_ascii_case(LIGHT_CONFIG_KEY_DAY_HOURS) {
                out.day_hours = val;
            }
        }
        out
    }

    /// 装载缺失面（无文本输入＝查表缺节）：两键出参默认 `0`（同缺键语义）。
    pub fn missing() -> Self {
        Self::default()
    }
}

/// 光照域状态（EV4 A 勘误候选：字段归属＝CGameUI 直挂读式——`[CGameUI+0x338/0x33c/
/// 0x354/0x35c/0x398/0x39c/0x19c/0x18c]` 全在 CGameUI 本体上；产品独立建模＝承载等价）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightDomainState {
    pub next_object_id: u32,
    pub day_slot: Option<LightModelSlot>,
    pub night_slot: Option<LightModelSlot>,
    pub sky_slot: Option<LightModelSlot>,
    pub sky_rc_path: Option<String>,
    pub sky_releases: u32,
    /// `[CGameUI+0x398]`＝`config("Misc","ScaledAnimTime")`（ctor 零站＝开局 `0.0`；
    /// 装配站 `FUN_6f35efb0` 值站覆盖；真档 60.0）。
    pub blend_mul_398: f32,
    /// `[CGameUI+0x39c]`＝`config("Misc","DayHours")`（同上；真档 24.0）。
    pub blend_div_39c: f32,
    /// `[CGameUI+0x19c]` 槽宿主对象（EV4 A：ctor 挂接；产品承载＝显式输入）。
    pub colormap_obj_19c: Option<LightColormapObject>,
    /// `[CGameUI+0x18c]` 12B 快照（EV4 B/E：帧宿主每主支帧槽 7 二读直写；init 0.0f）。
    pub snapshot_18c: [f32; 3],
    /// 审计：刷新门（bit2/0x04）置位的槽读分派总次数（含 cbfn 空的仅清门分派）。
    pub slot_refresh_dispatches: u32,
    /// 审计：最近一次刷新分派臂（`Some(4/8)`＝bit1 清/置选 `vt+4`/`vt+8`）。
    pub last_slot_refresh_arm: Option<u32>,
    /// 审计：刷新分派槽号轨迹（环界 256，尾插；帧序断言＝EV4 E ②③ 读序 7→8）。
    pub slot_refresh_log: Vec<usize>,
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

    /// `FUN_6f18ecd0` 注册原语（EV4 C，字节钉 0x6f18ece8/ec/ef/f2）：模型记录面——
    /// 登记＝`gate |= 0x04`（**登记即武装刷新门**）＋`cbfn/flag` 写入＋`FUN_6f18ee20`
    /// 按 flag float 有序插入（插入条件＝门 bit0 ∨ cbfn≠0，E-0336 Q7；产品注册恒
    /// cbfn≠0＝恒插入）；`[rec+4]/[rec+8]` 链缓存清零＝引擎内存链维护（产品无链承载，
    /// 登记不落字段）。注册站值（EV4 C 恰 6 站）：cb A→槽 0（type 6）、cb B/C→槽 1
    /// （type 3），ctx＝CGameUI、flag＝0.0。
    fn register_model_slot(record: &mut LightSlotRecord, cb: LightSlotCallback) {
        record.gate |= SLOT_GATE_REFRESH;
        record.cbfn = Some(cb);
        record.flag = 0.0;
        record.register_count = record.register_count.wrapping_add(1);
        record.ordered_inserts = record.ordered_inserts.wrapping_add(1);
    }

    /// `SetDayNightModels@0x6f1f4940 → FUN_6f366f10`：
    /// CGameUI 为空零动作；非空路径惰建并复用 `[+0x338]/[+0x33c]`；`None`/空串跳过该槽。
    /// 每臂模型体尾段＝**cb A→槽 0（type 6）＋cb B→槽 1（type 3）双注册**（EV4 C
    /// 注册站 0x6f366f65/0x6f366f83〔day〕与 0x6f366ff6/0x6f367014〔night〕）；重用
    /// 路径＝惰建门跳工厂＋**回调重注册（bit2 再武装→下次槽读重算）＋装载请求重发**
    /// （EV4 F 重用分支）。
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
                    self.light.day_slot =
                        Some(LightModelSlot::new_model(self.light.next_object_id, p));
                }
            }
            if let Some(slot) = self.light.day_slot.as_mut() {
                Self::register_model_slot(&mut slot.slot0, LightSlotCallback::DayBlend);
                Self::register_model_slot(&mut slot.slot1, LightSlotCallback::ColormapSlot);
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
                    self.light.night_slot =
                        Some(LightModelSlot::new_model(self.light.next_object_id, p));
                }
            }
            if let Some(slot) = self.light.night_slot.as_mut() {
                Self::register_model_slot(&mut slot.slot0, LightSlotCallback::DayBlend);
                Self::register_model_slot(&mut slot.slot1, LightSlotCallback::ColormapSlot);
            }
        }
    }

    /// `SetSkyModel@0x6f1f6650 → FUN_6f36d620`：
    /// CGameUI 为空零动作；非空每次先释放旧槽再重建（同形建站尾段＝**cb A→槽 0＋
    /// cb C→槽 1 双注册**，EV4 C 注册站 0x6f36d68b/0x6f36d6a9）；`None`（null）释放并清零。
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
                let mut model = LightModelSlot::new_model(self.light.next_object_id, p);
                Self::register_model_slot(&mut model.slot0, LightSlotCallback::DayBlend);
                Self::register_model_slot(&mut model.slot1, LightSlotCallback::Snapshot18c);
                self.light.sky_slot = Some(model);
                self.light.sky_rc_path = Some(p.to_string());
            }
            None => {
                self.light.sky_rc_path = None;
            }
        }
    }

    // ── E11/EV4 光照回调三条读数与槽刷新分派（EV4 D：刷新回调即注册的 cb A/B/C
    // 本体；消费站＝帧宿主 FUN_6f368480 读站②③⑦〔drive.rs 帧宿主步已接〕与
    // Draw 侧 FUN_6f182300〔U-14 渲染线沿留〕）──

    /// `FUN_6f35efb0` 装配值写入（EV4 B 值站 0x6f35f624/0x6f35f644 形）：
    /// `[CGameUI+0x398]＝scaled_anim_time`、`[+0x39c]＝day_hours`。
    /// 产品装配站调用点未建（引擎＝CGameUI 环境装配体；运行期归装载窗）＝显式入口。
    pub fn apply_light_domain_config(&mut self, cfg: LightDomainConfig) {
        self.light.blend_mul_398 = cfg.scaled_anim_time;
        self.light.blend_div_39c = cfg.day_hours;
    }

    /// 光照回调 A `FUN_6f36ea90`（E11 勘后读式，EV3 C 节定谳）：
    /// `out = soft_div(soft_mul([light+0x398], T), [light+0x39c])`。
    ///
    /// 字节流：`soft_mul(ecx=&乘积, edx=&[light+0x398], 栈=&T)`（站 0x6f36ead5）→
    /// `soft_div(ecx=&out, edx=&乘积, 栈=遗留 push &[light+0x39c])`（站 0x6f36eadf）——
    /// EV2 F 节「(T×[+0x39c])÷[+0x398]」两操作数互换勘误（EV3 C 节）。
    /// `T`＝格 2 `TIME_OF_DAY`：引擎取数链 `FUN_6f1c3200([0x6fbe4238])→FUN_6f2676d0(game,2)
    /// →FUN_6f03adf0`，产品以现有 `time_of_day` 入口承载（格 2 同步约定，消费注记一）。
    /// EV4 B：`[+0x398]`＝`config("Misc","ScaledAnimTime")`、`[+0x39c]`＝
    /// `config("Misc","DayHours")`——基线档值＝`(60×T)÷24＝2.5×T`。
    /// 向量：emu L.A1 `0x3eaaaaab`、L.A2 `0x3f955555`、L.A3-t0 `0x00000000`。
    pub fn read_light_day_blend(&self) -> f32 {
        soft_div(
            soft_mul(self.light.blend_mul_398, self.time_of_day),
            self.light.blend_div_39c,
        )
    }

    /// 回调 B 本体执行（`FUN_6f362650`）：槽 8 链读 12B 写入 `tmp`。
    /// 链缺（obj/host/表越界/槽空＝`None`）→ `tmp` 不动（引擎 null 路径未取证＝登记，
    /// 沿消费注记五显式 `None` 口径）。
    fn run_callback_colormap_slot(&mut self, tmp: &mut [f32; 3]) {
        if let Some(v) = self.read_light_colormap_slot() {
            *tmp = v;
        }
    }

    /// 刷新回调执行（EV4 D ②段：`cbfn(ecx=[rec+0x14] ctx=CGameUI, edx=&tmp,
    /// 栈=旗参 0)` @0x6f187537/42；e700 派发栈参恒 0＝字节钉 0x6f18e714）。
    /// 回调 A 4B 写 `tmp[0]`；回调 B/C 12B 写 `tmp`。
    fn run_slot_callback(&mut self, cb: LightSlotCallback, tmp: &mut [f32; 3]) {
        match cb {
            LightSlotCallback::DayBlend => tmp[0] = self.read_light_day_blend(),
            LightSlotCallback::ColormapSlot => self.run_callback_colormap_slot(tmp),
            LightSlotCallback::Snapshot18c => *tmp = self.read_light_snapshot(),
        }
    }

    /// 槽取数体 `FUN_6f18e700`（EV4 D 全式；`FUN_6f343150`/`FUN_6f3431c0` 薄壳链：
    /// 宿主 `[light+0x19c]`→`[obj+0x34]`＝inner→`[inner+0x10][edx]`＝记录）。
    ///
    /// ①刷新门＝`[rec+0xd]&0x04`（`test al,4` @0x6f18e70d）：置位＝读数前分派刷新——
    ///   **vt+4 臂（bit1 清）**＝tmp 预置＝现快照（`movq` @0x6f187521/29）→cbfn→
    ///   `vt+0xc(record,&tmp)` 提交（@0x6f18754c）→`and 0xfb` 只清刷新门
    ///   （@0x6f18754f）；提交宽＝4B 型族仅 `snapshot[0]`（E-0336 setter `[rec+0x1c]←
    ///   *edx`；槽 7/8 族 4B 型）、12B 型族全 12B。
    ///   **vt+8 臂（bit1 置）**＝cbfn→只清门、**无提交**（raw 伪码 0x6f187610/650/
    ///   6e0/720 四体无预置无 `vt+0xc`；E-0336 事实①「槽2＝调回调后不回写」双源互证；
    ///   EV4 D「十体＝三段契约」对 vt+8 半边为过度概括＝勘误候选，归 E-0313 取证窗
    ///   复核 byte-pin）。tmp 照预置（E-0336 形），丢弃不写回。
    ///   cbfn 空＝跳过回调仅清门（两臂同，EV4 D「cbfn=[rec+0x10] 为空→跳过仅清门」；
    ///   raw 伪码 0x6f187420/510 门清在 cbfn 分支外）。
    /// ②出参＝`[rec+0x1c]` movq＋`[rec+0x24]` 尾 4B（@0x6f18e72c/35）＝分派后当前快照。
    /// 缺宿主/缺槽/表越界/槽空＝产品显式 `None`（引擎 null 路径未取证＝登记，沿 U-5
    /// 显式安全口径）。
    pub fn read_host_slot(&mut self, index: usize) -> Option<[f32; 3]> {
        let (gate, cbfn, wide, snapshot) = {
            let slot = self
                .light
                .colormap_obj_19c
                .as_ref()?
                .slot_host
                .as_ref()?
                .slot_table
                .get(index)
                .and_then(|s| s.as_ref())?;
            (slot.gate, slot.cbfn, slot.wide_refresh, slot.snapshot)
        };
        if gate & SLOT_GATE_REFRESH != 0 {
            self.light.slot_refresh_dispatches = self.light.slot_refresh_dispatches.wrapping_add(1);
            self.light.last_slot_refresh_arm = Some(if gate & SLOT_GATE_VT8 != 0 { 8 } else { 4 });
            self.light.slot_refresh_log.push(index);
            if self.light.slot_refresh_log.len() > 256 {
                self.light.slot_refresh_log.remove(0);
            }
            let commit = gate & SLOT_GATE_VT8 == 0; // bit1 清＝vt+4 臂（提交）
            let mut tmp = snapshot;
            if let Some(cb) = cbfn {
                self.run_slot_callback(cb, &mut tmp);
                if commit {
                    let record = self
                        .light
                        .colormap_obj_19c
                        .as_mut()?
                        .slot_host
                        .as_mut()?
                        .slot_table
                        .get_mut(index)?
                        .as_mut()?;
                    if wide {
                        record.snapshot = tmp;
                    } else {
                        record.snapshot[0] = tmp[0];
                    }
                }
            }
            // 只清刷新门 bit2（0xfb 掩码），臂选/入列等其余位保留。
            let record = self
                .light
                .colormap_obj_19c
                .as_mut()?
                .slot_host
                .as_mut()?
                .slot_table
                .get_mut(index)?
                .as_mut()?;
            record.gate &= !SLOT_GATE_REFRESH;
        }
        let snapshot = self
            .light
            .colormap_obj_19c
            .as_ref()?
            .slot_host
            .as_ref()?
            .slot_table
            .get(index)?
            .as_ref()?
            .snapshot;
        Some(snapshot)
    }

    /// 光照回调 B `FUN_6f362650`（EV3 C 节）：`obj=[light+0x19c]` → `FUN_6f3431c0` 读
    /// `[obj+0x34]`、`mov edx,8` → `FUN_6f18ea90` → 槽取数体 [`Self::read_host_slot`]
    /// （槽号＝edx=8，push 的 3 不参与选址；门/分派/出参全式同上）。
    /// 向量：emu L.B 槽 edx=8 `[srec+0x1c]` 12B 透传（合成槽表）。
    ///
    /// 注意：本函数若被绑定为**槽 8 自己的刷新回调**将无限递归（引擎同构：外层分派
    /// 清门在 cbfn 返回之后）——引擎无此绑定站（EV4 C 注册面恰 6 站全在模型上），产品
    /// 不设递归护栏（不造行为），绑定面按已证站形落。
    pub fn read_light_colormap_slot(&mut self) -> Option<[f32; 3]> {
        self.read_host_slot(LIGHT_SLOT_INDEX)
    }

    /// 宿主槽注册原语 [`Self::register_model_slot`] 的全局宿主槽面（EV4 C 原语同体；
    /// **宿主槽 7/8 的 cbfn 绑定站未取证**＝产品显式输入——EV4 C 注册面恰 6 站全在
    /// 模型自身槽 0/1，帧宿主读的 inner 槽 7/8 记录由谁注册未逐＝登记）。
    pub fn register_host_slot_callback(
        &mut self,
        index: usize,
        cb: LightSlotCallback,
        flag: f32,
    ) -> Option<()> {
        let record = self
            .light
            .colormap_obj_19c
            .as_mut()?
            .slot_host
            .as_mut()?
            .slot_table
            .get_mut(index)?
            .as_mut()?;
        record.gate |= SLOT_GATE_REFRESH;
        record.cbfn = Some(cb);
        record.flag = flag;
        record.register_count = record.register_count.wrapping_add(1);
        record.ordered_inserts = record.ordered_inserts.wrapping_add(1);
        Some(())
    }

    /// `FUN_6f18ec20` 宿主槽读改写核（merge-write，EV6 §C 定谳；体级锚＝resolve raw
    /// 反编译全形：local 12B 预置清零→`FUN_6f18ea90(&local_10)`→param_2 &4/&2/&1
    /// 三分支逐分量合并→`FUN_6f18e850(3,&local_1c)` 写回同槽）。
    ///
    /// 调用形状＝(ecx=接收者〔隐藏〕, edx=槽号〔隐藏〕, 栈=(&vec, flags))——**Ghidra
    /// 渲染「第二参」＝栈参 flags 非 edx**（EV6 §C 对勘结论照录：0x6f368d60 站伪码
    /// 第二参 0 与字节钉 `mov edx,1` 对勘即证 edx 藏参；站 0x6f18ec45＝体内 ea90
    /// 直调站＝edx 直通结构证）。产品以 `index` 显式承载 edx、`vec`/`flags` 承载栈参。
    ///
    /// ①读半边＝`FUN_6f18ea90(&local)`（edx 直通）＝读核 e700 全式——武装 bit2 先
    /// 分派刷新再取值（[`Self::read_host_slot`]）；伪码 local 12B 预置清零→ea90 全写
    /// 12B＝本读 `Some` 全 12B 等价。②合并＝flags 位 0/1/2（[MERGE_FLAG_KEEP_X]/
    /// [MERGE_FLAG_KEEP_Y]/[MERGE_FLAG_KEEP_Z]）置位＝保留现值、位清＝取实参分量
    /// （伪码三分支序 4→2→1，逐分量无交互＝序无观察差）。③写半边＝`FUN_6f18e850
    /// (3,&vec)`（"3"＝死栈参同 ea90 习语）＝写侧依赖接口——体未逐（EV6 §C「ec20
    /// 体内唯一槽写站」），产品按 12B 快照写回承载；e850 自身门/宽/链缓存处理未取证
    /// ＝登记。缺链/缺槽＝`None` 零效果（读未发生写亦不发生；沿 U-5 显式安全口径）。
    pub fn merge_write_host_slot(
        &mut self,
        index: usize,
        vec: [f32; 3],
        flags: u32,
    ) -> Option<[f32; 3]> {
        let mut merged = self.read_host_slot(index)?;
        if flags & MERGE_FLAG_KEEP_X == 0 {
            merged[0] = vec[0];
        }
        if flags & MERGE_FLAG_KEEP_Y == 0 {
            merged[1] = vec[1];
        }
        if flags & MERGE_FLAG_KEEP_Z == 0 {
            merged[2] = vec[2];
        }
        let record = self
            .light
            .colormap_obj_19c
            .as_mut()?
            .slot_host
            .as_mut()?
            .slot_table
            .get_mut(index)?
            .as_mut()?;
        record.snapshot = merged;
        Some(merged)
    }

    /// `FUN_6f0956b0` 模型设置记录施加体（EV6 §C 装载完成链体级；b3 raw 反编译全形
    /// 转录）：`rec`＝`[this+0x98]`（`None`＝0 早退零效果）、`entry_index`＝edx 宿主表
    /// 入口（表基身份沿留＝产品按宿主槽表显式承载）。臂序＝伪码顺序：
    /// rec 缺早退 → fae0 acquire（引擎引用计数＝不承载）→ 旗 &4→ed50 刻度 →
    /// &1→槽 7 merge-write（站 0x6f095705＝edx 7，flags=0 三分量全取）→ &2→ed50
    /// 度→弧度（`(deg×3.1415927)/180.0`）→ `[rec+0x2c]==1`→槽 8 merge-write
    /// （站 0x6f095755＝edx 8）else→ed50 双标量（序＝先 +0x24 后 +0x20）→ 尾
    /// `entry+0xc |= entry+0x10 | 1` 标旗（[LightSlotRecord::mark_entry_flags]，
    /// [ENTRY_FLAG_MARK_APPLY]）→ a2570+f1a0 release（不承载）。
    ///
    /// ec20 站隐藏接收者（ecx）未取证＝产品按宿主槽表显式承载（登记）；ed50 标量臂
    /// ＝依赖接口只记值不造槽效果（登记）；同体 `FUN_6f094e00`（控件渲染态施加体，
    /// ec20(this+12/+18,0) 槽 4/5 形＋eba0 色）只注记不建模（臂域归控件窗）。
    /// 标旗站入口缺（entry_index 越界/空项）＝`None`（臂效果已发生——引擎 edx 直接
    /// 解引用无空门＝装载前置约定；产品显式安全边沿 U-5）。
    pub fn apply_model_settings(
        &mut self,
        rec: Option<&ModelSettingsRecord>,
        entry_index: usize,
    ) -> Option<ModelSettingsApplyReport> {
        let Some(rec) = rec else {
            return Some(ModelSettingsApplyReport {
                rec_absent: true,
                ..ModelSettingsApplyReport::default()
            });
        };
        let mut report = ModelSettingsApplyReport::default();
        if rec.flags & 0x4 != 0 {
            report.scale_arm = Some(rec.scale_28);
        }
        if rec.flags & 0x1 != 0 {
            report.slot7_merged =
                self.merge_write_host_slot(LIGHT_SLOT_INDEX_SNAPSHOT_SRC, rec.slot7_vec, 0);
        }
        if rec.flags & 0x2 != 0 {
            report.rotation_radians = Some(rec.rotation_degrees * 3.1415927f32 / 180.0f32);
        }
        if rec.form_2c == 1 {
            report.slot8_merged = self.merge_write_host_slot(LIGHT_SLOT_INDEX, rec.slot8_vec, 0);
        } else {
            report.scalar_arms = Some((rec.scalar_24, rec.scalar_20));
        }
        let entry = self
            .light
            .colormap_obj_19c
            .as_mut()?
            .slot_host
            .as_mut()?
            .slot_table
            .get_mut(entry_index)?
            .as_mut()?;
        entry.mark_entry_flags(ENTRY_FLAG_MARK_APPLY);
        report.flag_marked = true;
        Some(report)
    }

    /// 光照回调 C `FUN_6f36ea70`：`out = [light+0x18c]` 12B 直拷（EV2 F 节＋EV3 C 节
    /// emu L.C；装配沿留＝显式输入）。
    pub fn read_light_snapshot(&self) -> [f32; 3] {
        self.light.snapshot_18c
    }
}
