//! PRE2 粒子·dt 生产轨录（E-0326 增补三 事实⑭＝`FUN_6f77a1e0` CAnim::Update；
//! 2026-12-11 自 `particle2.rs` 外移）。

// ---------------------------------------------------------------------------
// dt 生产轨录（E-0326 增补三 事实⑭＝`FUN_6f77a1e0` CAnim::Update；写码契约
// R-EV3-1。分支序按 2026-12-10 PRE2DT-W 窗 `.local/pre2dt/a1e0_full.txt` 线性
// 反汇编 110 条机械对拍转录；对增补三公式读法的勘误候选五件见任务记录）
// ---------------------------------------------------------------------------

/// `0x6f956678` = `0.001f`（写带门旗 bit7 内 ms→s 系数；位型 `0x3a83126f`，
/// 摘要 `Q3_const_0x001`）。
pub const DT_MS_TO_SECS_E0326: f32 = f32::from_bits(0x3a83_126f);
/// `[0x6fb6a7a0]` 时间缩放（`.data` 上电初值 `1.0f`，`Q3_const_scale_1f32`；
/// setter `FUN_6f77a430` callers={`0x6f35ebf3`,`0x6f36027a`}＝世界帧域、getter
/// `6f77a3a0`←`0x6f35ebe3`）。产品显式入参，未接线面恒本值。
pub const TIME_SCALE_E0326: f32 = 1.0;
/// CAnim 旗域 `[anim+0x54]` bit5＝squirt 帧位（`0x6f77a1f6 test al,0x20`；
/// 一次性——dt 产零支同时自清，`0x6f77a1fa and eax,0xffffffdf`）。
pub const ANIM_FLAG_SQUIRT: u32 = 0x20;
/// bit3＝步门（`0x6f77a22a test al,8`；dt=0 且序列位 `[anim+0x50]` 清零）。
pub const ANIM_FLAG_STEP_GATE: u32 = 0x8;
/// bit7＝写带门旗（`0x6f77a2bd`；三带 dt 写与 `FUN_6f77b8a0` 全局钟推共用门；
/// CAnimComplex_ ctor `FUN_6f7811a0` `push 0x80` 独占承载＝PRE2 宿主恒在位，
/// 增补三 事实⑬⑭）。
pub const ANIM_FLAG_DT_BAND: u32 = 0x80;

/// dt 一次生产输出（审计面齐备：带值、门前原始毫秒、序列位、带写与否）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimDtSample {
    /// 入带 dt（秒；带门内 `raw×0.001f`；门清/squirt/bit3 支＝`0.0`）。
    pub dt_secs: f32,
    /// 门前原始 dt（毫秒·已乘 scale，`0x6f77a211`；squirt 支＝0；bit3 支保留
    /// 原值不入带〔引擎 `[ebp+8]` 暂存态〕）。
    pub raw_ms: f32,
    /// `[anim+0x50]` 序列位（bit3 支＝0；否则 `round_half_away([anim+0x48]×dt)`，
    /// `0x6f77a242..a26e`）。
    pub seq_pos: u32,
    /// 写带门旗 bit7 在位与否（`0x6f77a2bd` 读 `[anim+0x54]` 原域；`false`＝三带
    /// 不写〔简单动画无带；PRE2 宿主恒 `true`〕）。
    pub band_written: bool,
    /// squirt 帧位自清与否（`0x6f77a1fa..a200`；一次性消费位型）。
    pub squirt_consumed: bool,
}

/// dt 生产轨录（`FUN_6f77a1e0`＝CAnim::Update 转录，E-0326 增补三 事实⑭·R-EV3-1）。
///
/// 引擎每帧（复杂渲染对象门 `FUN_6f12ee90`：`test [ro+0x94],0x10` jne 才走）把同一
/// dt 写满三带全部槽——PRE2 `[anim+0x9c]` 步 `0x8c` dt@`+0x88`／PREM `[+0x94]` 步
/// `0x80` dt@`+0x7c`／RIBB `[+0xa4]` 步 `0x74` dt@`+0x70`（db20 case5 读站
/// `[ctx0+0x9c]+[node+0xac]*0x8c+0x88` 与写带同源，`node+0xac`=槽位号）。产品每实体
/// 派生克隆自持一份（事实⑬ W2），同值喂全部 PRE2 发射器＝「写满带槽」的等价承载。
///
/// 沿留（不猜不补，注记承载）：`[anim+0x48]` 序列步写站＝序列域；序列步
/// `FUN_6f77ba30` 联动（每帧无条件执行 `0x6f77a283..a2a7`，返 0＝带不写早退
/// `0x6f77a2ac..b5`）与 `FUN_6f77b8a0` 全局钟推（bit7 门 `0x6f77a270`）属序列激活
/// 面＝R-EV3-2（产品载体 `world_runtime::unit_anim::clock::{wrap_frame,
/// round_half_away}` 在档）；`[0x6fbee63c]` BSS 旗 or 面（`0x6f77a21c`）＝运行期域
/// 不承载（`Q3_flags_0x6fbee63c_bss`）。
#[derive(Debug, Clone, PartialEq)]
pub struct AnimDtProducer {
    /// `[anim+0x4c]` 上一帧引擎 tick（now=`[0x6fbdabe4]`，getter `FUN_6f154930`；
    /// ctor 初值未钉＝沿留，产品取 0——首帧 raw=now，由发射器 `dt∈[0,0.5]` 钳制吸收）。
    pub last_now_ms: u32,
    /// `[anim+0x54]` 旗域（位见 [`ANIM_FLAG_SQUIRT`]／[`ANIM_FLAG_STEP_GATE`]／
    /// [`ANIM_FLAG_DT_BAND`]；PRE2 宿主初态＝复杂体 `0x80`）。
    pub flags: u32,
    /// `[anim+0x48]` 序列步载体（与帧 dt 相乘得序列位增量；写站＝序列域沿留；
    /// 产品无激活输入面恒 `0.0`）。
    pub seq_step: f32,
}

impl AnimDtProducer {
    /// 复杂动画初态（`FUN_6f7811a0` `push 0x80`＝写带门旗独占承载，事实⑬）。
    pub fn new_complex() -> Self {
        Self {
            last_now_ms: 0,
            flags: ANIM_FLAG_DT_BAND,
            seq_step: 0.0,
        }
    }

    /// 生产一帧 dt（分支序按 `FUN_6f77a1e0` 线性转录；`scale`＝`[0x6fb6a7a0]`）。
    pub fn produce(&mut self, now_ms: u32, scale: f32) -> AnimDtSample {
        // 0x6f77a1f6..a203：bit5 squirt → dt=0 且自清（一次性消费）
        let squirt = self.flags & ANIM_FLAG_SQUIRT != 0;
        if squirt {
            self.flags &= !ANIM_FLAG_SQUIRT;
        }
        // 0x6f77a205..a211（非 squirt）：(now−last)（32 位 tick 差）→ f32 ×scale
        let raw_ms = if squirt {
            0.0
        } else {
            (now_ms.wrapping_sub(self.last_now_ms)) as f32 * scale
        };
        // 0x6f77a227：[anim+0x4c]=now（squirt/非 squirt 两支同走）
        self.last_now_ms = now_ms;
        // 0x6f77a22a..a238：bit3 步门 → dt=0 且序列位清零
        let step_gated = self.flags & ANIM_FLAG_STEP_GATE != 0;
        // 0x6f77a23d..a26e（bit3 清）：序列位=round_half_away([anim+0x48]×dt)
        //   （0x6f7712e0=cvttss2si 助手 ±0.5 偏置；单源=unit_anim::clock::round_half_away）
        let seq_pos = if step_gated {
            0
        } else {
            crate::world_runtime::unit_anim::clock::round_half_away(self.seq_step * raw_ms) as u32
        };
        // 0x6f77a2bd：写带门旗 bit7（读 [anim+0x54] 原域，非 BSS or 面）
        let band_written = self.flags & ANIM_FLAG_DT_BAND != 0;
        // 0x6f77a2c9：门内 ×0.001f（ms→s）才入带（squirt/bit3 支 dt=0 同乘）
        let dt_ms = if squirt || step_gated { 0.0 } else { raw_ms };
        let dt_secs = if band_written {
            dt_ms * DT_MS_TO_SECS_E0326
        } else {
            0.0
        };
        AnimDtSample {
            dt_secs,
            raw_ms,
            seq_pos,
            band_written,
            squirt_consumed: squirt,
        }
    }
}
