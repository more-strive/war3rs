//! CResourceBar FPS/mem 文本站模型（E-0333 增补（HUD-EV5）§D/契约 E4；
//! HUD-W6 纯消费写码窗 2026-12-07——零 REA job、零 War3.exe 启动/attach、
//! 零运行期探针、零新 E-ID）。
//!
//! 两站正文逐句（真字节；static §2D 站位引证＋emu §7 行为向量）：
//! - **FPS 站 [`FPS_STATION_VA`]（`FUN_6f3b0bc0`，56 条→[bar+0x148] 帧）**：
//!   节流三段＝首调（`[0x6fbe6e4c]==0`）∨ Δ>0x2710 ⇒ 写空串＋记 tick；
//!   Δ≥0xfa ⇒ 计数→正文＋记 tick；Δ<0xfa ⇒ 零写零格式化（不记 tick）。
//!   计数换算＝`FUN_6f0e3510(7)`（通道 7 帧计数，体未转录＝显式输入）→
//!   int→double（**负值 +2^32 修正，f64 表 `0x6f9517c0=[0.0, 4294967296.0]`**）
//!   →float→÷100.0f（`0x6f9517b8`）→`FUN_6f1205d4(buf 0x40,
//!   " FPS: %-4.1f"@0x6f994008, f64)`→`FUN_6f0c1020([bar+0x148])`。
//!   tick 源＝`FUN_6f154d30`（int tick，118 站——体未转录＝显式输入）。
//! - **mem 站 [`MEM_STATION_VA`]（`FUN_6f3b18e0`，78 条→[bar+0x14c] 帧）**：
//!   浮点节流＝`FUN_6f154da0`（x87 浮点时刻，体未转录＝显式输入）Δ=now−
//!   `[0x6fbe6588]`<2.0f ⇒ 全跳（不记时刻）；过门 ⇒ 记时刻＋`FUN_6f819184`
//!   内存块遍历（E8 站恰 2 全在本体内；遍历协议体未转录＝两 int 累加和
//!   显式输入）→各 int→double＋负值 +2^32→float→×2^-20（`0x6f961838`
//!   ＝9.5367431640625e-07）→`FUN_6f1205d4(buf 0x40,
//!   "mem (MB): %5.2f/%5.2f"@0x6f994018, f64, f64)`→
//!   **`FUN_6f0c1020([bar+0x14c], ""@0x6f950d90)＝写帧实参是空串——格式化
//!   缓冲死值（引擎原版怪癖，转录定谳：mem 站正文恒不显示）**。
//!
//! printf 对齐承载：`%-4.1f`＝左对齐宽 4 精度 1（Rust `{:<4.1}`）、`%5.2f`＝
//! 右对齐宽 5 精度 2（Rust `{:>5.2}`）；两者舍入均为十进制正确舍入（二进制
//! 恰半点同取偶）＝同形。缓冲 0x40 有界（`FUN_6f1205d4`）＝模型不裁剪
//! （常规值远小于 64 B——界内行为同形，界外截断面沿留）。
//!
//! 运行期源（tick／帧计数／浮点时刻／内存块遍历）四体未转录＝显式输入；
//! 站间互不共享状态（两槽分立 `0x6fbe6e4c`/`0x6fbe6588`）。`FUN_6f3b0c80`
//! （[bar+0x144] 布防旗唯一动态写站，flag==0 ⇒ FPS/mem 双帧写空串）＝
//! E-0333 §F 在档、不在本模型（布防旗运行期触发面沿留）。
//!
//! **源体转录精化（HUD-EMIT-W3 R350 消费；E-0333「G 消费注记七沿留复
//! 核定谳」节在档转录——命中即引零重证）**：`FUN_6f154d30`＝**GetTickCount
//! 毫秒 thunk**（字节 ff25d8e1946f；IAT 0x6f94e1d8）⇒ **节流窗
//! 0x2710/0xfa 量纲＝毫秒定谳**；`FUN_6f0e3510(n)`＝`FUN_6f0e5b30(
//! [0x6fbc5420], n)`＝**`[device+0x34+4n]` 读原语**（6+4 条全解码，
//! E-0303 通道1=+0x38 互证；FPS 通道 7=+0x50）；`FUN_6f819184`＝
//! Storm!Ordinal_482 thunk（IAT 名铁证）；`FUN_6f154da0`＝E-0271 L162
//! 逐句互证。**计数/遍历的写方（通道计数维护者、遍历协议）仍未转录**
//! ＝值语义维持显式输入非引擎断言。

/// FPS 站体 `FUN_6f3b0bc0`。
pub const FPS_STATION_VA: u32 = 0x6f3b_0bc0;
/// mem 站体 `FUN_6f3b18e0`。
pub const MEM_STATION_VA: u32 = 0x6f3b_18e0;
/// FPS 站上次 tick 槽 `0x6fbe6e4c`。
pub const FPS_LAST_TICK_ADDR: u32 = 0x6fbe_6e4c;
/// mem 站上次时刻槽 `0x6fbe6588`。
pub const MEM_LAST_TIME_ADDR: u32 = 0x6fbe_6588;
/// tick 源 `FUN_6f154d30`（int tick；118 站——GetTickCount 毫秒 thunk，
/// G 节转录定谳；R350 消费）。
pub const TICK_SOURCE_VA: u32 = 0x6f15_4d30;
/// 通道 7 帧计数 `FUN_6f0e3510(7)`（读原语=[device+0x34+0x50] G 节转录；
/// 计数写方未转录＝值语义显式输入）。
pub const FRAME_COUNTER_VA: u32 = 0x6f0e_3510;
/// 帧计数通道号（`FUN_6f0e3510` 实参）。
pub const FRAME_COUNTER_CHANNEL: i32 = 7;
/// 浮点时刻源 `FUN_6f154da0`（x87 返回；体未转录）。
pub const TIME_SOURCE_VA: u32 = 0x6f15_4da0;
/// 内存块遍历 `FUN_6f819184`（E8 站恰 2 全在 mem 站体内；体未转录）。
pub const BLOCK_ITER_VA: u32 = 0x6f81_9184;
/// 有界格式化 `FUN_6f1205d4`。
pub const FMT_BODY_VA: u32 = 0x6f12_05d4;
/// 站文本写体 `FUN_6f0c1020`。
pub const TEXT_WRITE_VA: u32 = 0x6f0c_1020;
/// 格式化缓冲容量 0x40。
pub const BUF_CAP: usize = 0x40;
/// 空串站 `0x6f950d90`（两站空串写/写帧实参共用）。
pub const EMPTY_STR_ADDR: u32 = 0x6f95_0d90;
/// FPS 帧槽 `[bar+0x148]`。
pub const FPS_FRAME_OFF: usize = 0x148;
/// mem 帧槽 `[bar+0x14c]`。
pub const MEM_FRAME_OFF: usize = 0x14c;
/// FPS 长窗重置阈 0x2710（10000 tick）。
pub const FPS_RESET_DELTA: u32 = 0x2710;
/// FPS 正文门阈 0xfa（250 tick）。
pub const FPS_BODY_DELTA: u32 = 0xfa;
/// mem 节流窗 2.0f（位型 0x40000000，`0x6f95ad98`）。
pub const MEM_THROTTLE_WINDOW: f32 = 2.0;
/// FPS ÷100.0f 位型（`0x6f9517b8`）。
pub const FPS_DIV_BITS: u32 = 0x42c8_0000;
/// mem ×2^-20 位型（`0x6f961838`＝9.5367431640625e-07）。
pub const MEM_MUL_BITS: u32 = 0x3580_0000;
/// 负值 +2^32 修正 f64 表 `0x6f9517c0=[0.0, 4294967296.0]`。
pub const F64_CORRECTION_TABLE: [f64; 2] = [0.0, 4294967296.0];
/// FPS 格式串 `" FPS: %-4.1f"`（`0x6f994008`）。
pub const FPS_FMT: &str = " FPS: %-4.1f";
/// mem 格式串 `"mem (MB): %5.2f/%5.2f"`（`0x6f994018`）。
pub const MEM_FMT: &str = "mem (MB): %5.2f/%5.2f";

/// FPS 站计数换算核（cvtdq2pd→负值 +2^32→cvtpd2ps→÷100.0f 位型链）。
pub fn fps_value(frame_count: i32) -> f32 {
    let mut d = frame_count as f64; // cvtdq2pd
    if frame_count < 0 {
        d += F64_CORRECTION_TABLE[1]; // addsd [eax*8+0x6f9517c0]
    }
    let f = d as f32; // cvtpd2ps
    f / f32::from_bits(FPS_DIV_BITS) // divss 100.0f
}

/// mem 站单累加器换算核（int→double＋负值 +2^32→float→×2^-20 位型链）。
pub fn mem_mb_value(sum: i32) -> f32 {
    let mut d = sum as f64;
    if sum < 0 {
        d += F64_CORRECTION_TABLE[1];
    }
    (d as f32) * f32::from_bits(MEM_MUL_BITS) // mulss 2^-20
}

/// FPS 站单步写面（`FUN_6f0c1020` 调用序：空串重置在前、正文在后——
/// emu 7A 首调双写序）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FpsWrite {
    /// 空串写（首调/长窗臂：`FUN_6f0c1020(frame, ""@0x6f950d90)`）。
    pub reset_written: bool,
    /// 正文写（Δ≥0xfa 臂；格式化产物——空串臂不写正文）。
    pub text_written: Option<String>,
}

/// FPS 站（`FUN_6f3b0bc0`；跨帧态＝`[0x6fbe6e4c]` 上次 tick，构造清零面
/// ＝首调门承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FpsStation {
    last_tick: u32,
}

impl Default for FpsStation {
    fn default() -> Self {
        Self::new()
    }
}

impl FpsStation {
    /// 新站（`[0x6fbe6e4c]` 构造清零面＝首调门成立）。
    pub fn new() -> Self {
        FpsStation { last_tick: 0 }
    }

    /// 上次 tick 槽读面。
    pub fn last_tick(&self) -> u32 {
        self.last_tick
    }

    /// 单步（now_tick＝`FUN_6f154d30` 读数、frame_count＝`FUN_6f0e3510(7)`
    /// 读数——两源显式输入）：节流三段序＝首调 ∨ Δ>0x2710 ⇒ 空串＋记
    /// tick；Δ≥0xfa ⇒ 正文＋记 tick；Δ<0xfa ⇒ 零写零格式化不记 tick
    /// （emu 7A–7E）。Δ＝wrapping 减（引擎 dword 减法＋无符号比较）。
    pub fn step(&mut self, now_tick: u32, frame_count: i32) -> FpsWrite {
        let delta = now_tick.wrapping_sub(self.last_tick);
        let mut w = FpsWrite {
            reset_written: false,
            text_written: None,
        };
        // 首调门（test ecx,ecx）∨ 长窗门（cmp esi,0x2710；ja）：空串＋记 tick。
        if self.last_tick == 0 || delta > FPS_RESET_DELTA {
            w.reset_written = true;
            self.last_tick = now_tick;
        }
        // 正文门（cmp esi,0xfa）：格式化→写正文→记 tick（正文路亦记）。
        if delta >= FPS_BODY_DELTA {
            let fps = fps_value(frame_count);
            // %-4.1f：左对齐宽 4 精度 1。
            w.text_written = Some(format!(" FPS: {:<4.1}", fps));
            self.last_tick = now_tick;
        }
        w
    }
}

/// mem 站单步写面（emu 7F：格式化恰 1 次、文本写恰 1 次——**写帧实参＝
/// 空串 0x6f950d90，格式化缓冲死值＝引擎原版怪癖转录定谳：mem 正文恒
/// 不显示**）。
#[derive(Debug, Clone, PartialEq)]
pub struct MemWrite {
    /// 格式化缓冲产物（死值观察面——引擎 `FUN_6f1205d4` 产物，不再消费）。
    pub formatted_buffer: String,
    /// 写帧实参（恒空串——`[bar+0x14c]` 帧文本永不显示）。
    pub frame_text: &'static str,
}

/// mem 站（`FUN_6f3b18e0`；跨帧态＝`[0x6fbe6588]` 上次浮点时刻，构造清零
/// 面承载——BSS 初值未钉＝0.0 如实登记）。
#[derive(Debug, Clone, PartialEq)]
pub struct MemStation {
    last_time: f32,
}

impl Default for MemStation {
    fn default() -> Self {
        Self::new()
    }
}

impl MemStation {
    /// 新站（`[0x6fbe6588]` 构造清零面）。
    pub fn new() -> Self {
        MemStation { last_time: 0.0 }
    }

    /// 上次时刻槽读面。
    pub fn last_time(&self) -> f32 {
        self.last_time
    }

    /// 单步（now＝`FUN_6f154da0` 浮点时刻、sum_a/sum_b＝`FUN_6f819184`
    /// 遍历两 int 累加和（块[+0x118]/[+0x128]——遍历协议显式输入））：
    /// Δ<2.0f ⇒ 全跳不记时刻（返 None，emu 7G）；过门 ⇒ 记时刻＋双累加
    /// 换算＋格式化＋空串写帧（emu 7F/7H）。Δ 门＝`ja`（2.0>Δ 才跳）——
    /// Δ==2.0/NaN 落穿（comiss 无序不过门）同形。
    pub fn step(&mut self, now: f32, sum_a: i32, sum_b: i32) -> Option<MemWrite> {
        let delta = now - self.last_time;
        if delta < MEM_THROTTLE_WINDOW {
            return None;
        }
        self.last_time = now;
        let formatted = format!(
            "mem (MB): {:>5.2}/{:>5.2}",
            mem_mb_value(sum_a),
            mem_mb_value(sum_b)
        );
        Some(MemWrite {
            formatted_buffer: formatted,
            frame_text: "",
        })
    }
}
