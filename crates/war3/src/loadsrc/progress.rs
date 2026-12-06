//! 装载进度值生产链（E-0238）：时间片累加 → 补间显示 → 满标度换算。
//!
//! 原版 `CLoading` 的 `LoadingBar` 条值不是每帧直读某个全局百分比，而是三层合成：
//!
//! 1. **目标值累加**（`DAT_6fbe537c`）：装载时序体 [`FN_LOAD_SEQUENCE`] 与
//!    [`FN_SESSION_SWITCH`] 在关键段边界把时间片交给 [`FN_PROGRESS_CALLBACK`]，
//!    后者先过就绪位门（`CMP [0x6fbe5380],0` + `JZ` 直奔收尾，`0x6f2b3594..0x6f2b359c`），
//!    通过才转 [`FN_PROGRESS_PUMP`]。pump 体内 `UCOMISS`+`TEST AH,0x44`+`JNP`
//!    把「片为 0 或 NaN」**只挡在累加之外**（`JNP` 落到 `0x6f2b5009`，帧泵照跑）：
//!    非零时先做高水位同步（`COMISS` 后 `[5378] = [537c]`，`0x6f2b4fec/4ff5`），
//!    再 `target += slice`（`0x6f2b5001`）。
//! 2. **补间显示值**（`DAT_6fbe5378`）：[`FN_PROGRESS_STEP`] 取 `diff = target −
//!    displayed`（`0x6f2c1373/137b`），`COMISS diff, 0.01f` 后 `JBE` 走慢步
//!    `+0.001f`（`0x6f2c139a`），否则快进 `+0.01f`（`0x6f2c1394`）；随后
//!    `COMISS 1.0f, displayed`，**先存显示值**（`0x6f2c13ad`）再按 `JBE`
//!    （`0x6f2c13b5`）二选一：`displayed < 1.0` 走 `满标度 × displayed`，
//!    否则 `满标度 × 1.0f`。故显示值不封顶、封顶只在返回值里。装载态
//!    `this+0x168 == 4` 时 `FLDZ` 直接返 0（`0x6f2c1364..0x6f2c1372`）。
//! 3. **满标度换算与投递**：条值回调体 [`CALLBACK_BODY_VA`] 把补间体返回值
//!    `FSTP [EDX]` 写进调用方出参槽，装载屏对象为空时无条件写 0。回调由装载态
//!    设置体 [`FN_LOADING_STATE_SET`] 的 state 0 支经 [`FN_BAR_VALUE_REGISTER`]
//!    注册，并在同支以 [`FN_BAR_VALUE_QUERY`]（实参 `(1,4)`）取满标度存
//!    `DAT_6fbe56bc`（`0x6f2e734a` 取、`0x6f2e7351` `FSTP` 落）——满标度＝
//!    装载条动画对象当前序列的序列表记录 `+0x14` f32 标量（三重 FLDZ 失败
//!    门；E-0238 增补·MENU-EV3 §L6，[`bar_value_query`] 纯核）。
//!
//! **时间片发放面**（`0x6f1c5bb0` / `0x6f02fcf0` 等宿主）：全 `.text` 内指向
//! [`FN_PROGRESS_CALLBACK`] 的 `CALL` 共 **43 站**，其中 36 站为
//! `PUSH ECX; MOV [ESP],imm32; CALL` 形（[`SLICE_STATIONS`] 表列值域）；36 站里
//! **23 站片值为 0.0**——只重绘、不推进目标（对应上面「零片只挡累加」）。余 7 站
//! 非 imm32 形**已逐站定值**（全常数：0.0×5／0.05×1／0.1×1——
//! [`SLICE_STATIONS_NON_IMM32`]；E-0238 增补·MENU-EV3 §L5）；与 36 站形合并
//! 直方图＝0.0×28／0.01×1／0.02×1／0.05×2／0.1×7／0.2×1／0.25×1／0.28×1／
//! 0.3×1（[`SLICE_STATION_HISTOGRAM`]；0.03 旁路实参不在站内）。
//!
//! **补间推进体** [`FN_FRAME_TICK`]（`0x6f2b5054`，非 pump 体）：就绪位非零则
//! `CALL 补间体; FSTP ST0`（丢弃返回值）再 `CALL 0x6f145880`。全 `.text` 内指向
//! 它的 `CALL`/`E9`/绝对指针引用均为 **0 处**，到达面未定（疑为运行期函数指针
//! 派发），故只登记体形，不据此断言帧节拍。
//!
//! 另有**装载时长预算**（`CLoading+0x1f0`）由槽55 计算：三段装载文本长度和
//! `* 0.1 + 3.0`，上限 300.0——本条为独立量（非条值来源），其消费方未定位，
//! 见 [`budget_seconds`] 注记。
//!
//! 证据：`docs/evidence/e0238.md`；摘要 `evidence/summaries/e0238-progress-*.txt`（9 件）
//! 与 `e0238-anchors.txt`（字节锚直读）；raw `evidence/raw/out-2026111607*.json`（9 件）。
//! 上游消费面（槽11 刷新支/观察者分发）在 E-0193/E-0206 已登记，本模块只承载
//! **值生产与补间语义**。

/// 进度回调入口 `FUN_6f2b3590`（就绪位门控 → pump）。
pub const FN_PROGRESS_CALLBACK: u32 = 0x2b_3590;
/// 泵体 `FUN_6f2b4fd0`（132 B）：时间片累加 + 高水位同步 + 帧泵/呈现九连 CALL。
///
/// 注：pump 体**不**调补间体，末尾 `0x6f2b5050` 即 `POP EBP; RET 4`。
pub const FN_PROGRESS_PUMP: u32 = 0x2b_4fd0;
/// 补间体 `FUN_6f2c1360`（104 B）：显示值步进 + 满标度换算。
///
/// 返回值消费站 2 处：`0x6f2aec9d`（回调体 `FSTP [EDX]`，真消费）与
/// `0x6f2b505e`（[`FN_FRAME_TICK`] `FSTP ST0`，丢弃）。
pub const FN_PROGRESS_STEP: u32 = 0x2c_1360;
/// 补间推进体 `FUN_6f2b5054`：就绪则推进一帧补间并丢弃返回值。
///
/// 静态引用 0 处（见模块文档），仅登记体形，不据此断言帧节拍。
pub const FN_FRAME_TICK: u32 = 0x2b_5054;
/// `CLoading` 槽55 `FUN_6f2bd430`：绑定 13 帧 + 预算 `+0x1f0` + 清零/置就绪位。
pub const FN_LOADING_SLOT55: u32 = 0x2b_d430;
/// 装载态设置体 `FUN_6f2e72b0`（`this+0x168` 唯一写方；state 0 支注册条值回调）。
pub const FN_LOADING_STATE_SET: u32 = 0x2e_72b0;
/// 条值回调注册原语 `FUN_6f18ed70`（→ `FUN_6f18ecd0(...,6)`）。
pub const FN_BAR_VALUE_REGISTER: u32 = 0x18_ed70;
/// 条值满标度查询 `FUN_6f186590`（实参 `(1,4)`，返回 float）。
///
/// 返回语义已证（E-0238 增补·MENU-EV3 §L6）＝序列表记录 `+0x14` f32 标量
/// （整函数 len 0x28C 钉）；纯核＝[`bar_value_query`]。
pub const FN_BAR_VALUE_QUERY: u32 = 0x18_6590;
/// 对局启动装载时序体 `FUN_6f1c5bb0`（时间片发放站点全集）。
pub const FN_LOAD_SEQUENCE: u32 = 0x1c_5bb0;
/// 会话切换体 `FUN_6f02fcf0`（回调三段 `0.01/0.1/0.03`+装载清单循环）。
pub const FN_SESSION_SWITCH: u32 = 0x2_fcf0;

/// 条值回调体 `LAB_6f2aec90`（`CLoading` 空 → 写 0，否则 `CALL 补间体; FSTP [EDX]`）。
pub const CALLBACK_BODY_VA: u32 = 0x6f2a_ec90;
/// 目标值全局 `DAT_6fbe537c`。
pub const VA_PROGRESS_TARGET: u32 = 0x6fbe_537c;
/// 显示值全局 `DAT_6fbe5378`。
pub const VA_PROGRESS_DISPLAYED: u32 = 0x6fbe_5378;
/// 装载屏就绪位 `DAT_6fbe5380`（槽55 尾部唯一写方）。
pub const VA_LOADING_READY: u32 = 0x6fbe_5380;
/// 条值满标度 `DAT_6fbe56bc`（装载态 state 0 支写入）。
pub const VA_BAR_FULL_SCALE: u32 = 0x6fbe_56bc;
/// 快进步长常量 `0x6f95be1c` = 0.01f。
pub const VA_STEP_FAST: u32 = 0x6f95_be1c;
/// 慢速步长常量 `0x6f956678` = 0.001f。
pub const VA_STEP_SLOW: u32 = 0x6f95_6678;
/// 封顶常量 `0x6f950d8c` = 1.0f。
pub const VA_PROGRESS_FULL: u32 = 0x6f95_0d8c;

/// 步进：目标与显示差 `> 0.01` 时的步长。
pub const STEP_FAST: f32 = 0.01;
/// 步进：差 `<= 0.01` 时的收敛步长（装载停顿时条仍以每帧 0.001 缓慢爬行）。
pub const STEP_SLOW: f32 = 0.001;
/// 显示值换算封顶。
pub const PROGRESS_FULL: f32 = 1.0;

/// 装载起始时间片（`0x3c23d70a` = 0.01f，`FUN_6f1c5bb0` 首个 pump）。
pub const SLICE_START: f32 = 0.01;
/// 站形实测小片（`0x3ca3d70a` = 0.02f，1 站）。
pub const SLICE_002: f32 = 0.02;
/// 站形实测小片（`0x3d4ccccd` = 0.05f；站形 1 站＋非站形 `0x6f1cd184` 一站
/// ＝合并 2 站——E-0238 增补·MENU-EV3 §L5 直方图）。
pub const SLICE_005: f32 = 0.05;
/// 常规段边界时间片（`0x3dcccccd` = 0.1f；站形 6 站＋非站形 `0x6f1cd32e`
/// 一站＝合并 7 站——E-0238 增补·MENU-EV3 §L5 直方图）。
pub const SLICE_STEP: f32 = 0.1;
/// 站形实测中片（`0x3e4ccccd` = 0.2f，1 站）。
pub const SLICE_020: f32 = 0.2;
/// 地图档装载段时间片（`0x3e800000` = 0.25f，紧随 `war3map` 开档后）。
pub const SLICE_MAP: f32 = 0.25;
/// 站形实测中片（`0x3e8f5c29` = 0.28f，1 站）。
pub const SLICE_028: f32 = 0.28;
/// 站形实测大片（`0x3e99999a` = 0.3f，1 站）。
pub const SLICE_030: f32 = 0.3;
/// 会话切换体尾段时间片（`0x3cf5c28f` = 0.03f；不在站形扫描内，单列）。
pub const SLICE_TAIL: f32 = 0.03;

/// 装载时长预算基数（`CLoading+0x1f0 = Σlen*0.1 + 3.0`）。
pub const BUDGET_BASE: f32 = 3.0;
/// 每字符预算系数。
pub const BUDGET_PER_CHAR: f32 = 0.1;
/// 预算上限（对照常量 `0x42 96 00 00` = 300.0f）。
pub const BUDGET_CAP: f32 = 300.0;

/// 装载态取值域（`FUN_6f2e72b0` switch 0..4）。
pub const LOADING_STATE_MAX: i32 = 4;
/// 装载态 4：条值恒 0（补间体早退支）。
pub const STATE_BAR_ZERO: i32 = 4;
/// 装载态 0：注册条值回调并取满标度（其余态清回调）。
pub const STATE_BAR_INSTALL: i32 = 0;

/// 装载进度状态机：目标/显示双值 + 就绪位 + 装载态 + 满标度。
///
/// 原版五量为四个全局 + 装载屏 `+0x168`；此处收成一个值对象，字段语义与写站
/// 一一对应（见模块文档）。`displayed` 不封顶、封顶只作用于 [`step`] 返回值。
#[derive(Debug, Clone, PartialEq)]
pub struct LoadingProgress {
    ready: bool,
    state: i32,
    target: f32,
    displayed: f32,
    full_scale: f32,
}

impl LoadingProgress {
    /// 新建：`target`/`displayed` 归零（槽55 尾部清零对），满标度由调用方给
    /// （原版取自 `FUN_6f186590(1,4)`＝装载条动画对象当前序列的序列表记录
    /// `+0x14` 标量〔[`bar_value_query`]；E-0238 增补·MENU-EV3〕，未取到前
    /// 为 0）。
    pub fn new(full_scale: f32) -> Self {
        Self {
            ready: false,
            state: STATE_BAR_INSTALL,
            target: 0.0,
            displayed: 0.0,
            full_scale,
        }
    }

    /// 就绪位（`DAT_6fbe5380`）：只有装载屏在场时才允许累加目标值。
    pub fn set_ready(&mut self, ready: bool) {
        self.ready = ready;
    }

    /// 装载态（`CLoading+0x168`）：0 装回调、4 出 0。
    pub fn set_state(&mut self, state: i32) {
        self.state = state;
    }

    /// 满标度（`DAT_6fbe56bc`）：装载态 0 支由条宽查询写入。
    pub fn set_full_scale(&mut self, full_scale: f32) {
        self.full_scale = full_scale;
    }

    /// 槽55 尾段清零对（`DAT_6fbe5378 = 0; DAT_6fbe537c = 0;`）。
    pub fn reset(&mut self) {
        self.target = 0.0;
        self.displayed = 0.0;
    }

    /// 目标值 / 显示值只读视图（测试与诊断用）。
    pub fn raw(&self) -> (f32, f32) {
        (self.target, self.displayed)
    }

    /// 时间片泵（`FUN_6f2b3590` → `FUN_6f2b4fd0`）。
    ///
    /// 就绪位为空：原版在 gate 体内即 `JZ` 收尾，等价于整体丢弃。时间片为 0：
    /// 原版只把累加跳过（`JNP` 落到 `0x6f2b5008`），帧泵/呈现照常——本值对象
    /// 只建模值面，故此处同样表现为「不改变状态」。非零时先把落后于目标的显示
    /// 值抬到目标，再累加目标——**注意**这使「显示值」在段边界处跳变到位，之后
    /// 的补间只在同一段内平滑。
    pub fn pump(&mut self, slice: f32) {
        if !self.ready || slice == 0.0 {
            return;
        }
        if self.displayed < self.target {
            self.displayed = self.target;
        }
        self.target += slice;
    }

    /// 补间一步并给出条值（`FUN_6f2c1360`；返回值即回调体写进出参槽的量）。
    ///
    /// 装载态 4 直接给 0（`FLDZ`）；否则显示值按差量步进（差 `>0.01` → `+0.01`，
    /// 否则 `+0.001`），返回值 = `满标度 * min(显示值, 1.0)`。显示值本身继续增长。
    /// 就绪位**不在**此体内判（由 [`FN_PROGRESS_CALLBACK`]/[`FN_FRAME_TICK`] 判）。
    pub fn step(&mut self) -> f32 {
        if self.state == STATE_BAR_ZERO {
            return 0.0;
        }
        if self.target - self.displayed <= STEP_FAST {
            self.displayed += STEP_SLOW;
        } else {
            self.displayed += STEP_FAST;
        }
        let capped = if self.displayed < PROGRESS_FULL {
            self.displayed
        } else {
            PROGRESS_FULL
        };
        self.full_scale * capped
    }

    /// 条值回调体（`LAB_6f2aec90`）：装载屏对象不在场时无条件 0，否则取 [`step`]。
    pub fn value(&mut self, screen_present: bool) -> f32 {
        if !screen_present {
            return 0.0;
        }
        self.step()
    }
}

/// 装载时长预算（`CLoading+0x1f0`）：三段装载文本长度和 `*0.1 + 3.0`，上限 300.0。
///
/// 原版算式中和号来自三处 `Ordinal_506`（= strlen，E-0217③）结果；本函数只承载
/// 算式与封顶。**未决**：该量的消费方未定位（槽55 写入后无已证读站），故不参与
/// 条值计算，也不作为超时语义。
pub fn budget_seconds(lengths: &[usize]) -> f32 {
    let total: usize = lengths.iter().sum();
    let raw = total as f32 * BUDGET_PER_CHAR + BUDGET_BASE;
    raw.min(BUDGET_CAP)
}

/// 装载时序发放的时间片值域（36 站站形 + 7 站其它形的实参实测集合）。
///
/// 升序：`0.0 → 0.01 → 0.02 → 0.05 → 0.1 → 0.2 → 0.25 → 0.28 → 0.3`。其中
/// **0.0 占 23/36 站**（只重绘、不推进目标）；0.03 属会话切换体
/// [`FN_SESSION_SWITCH`] 的旁路实参，未进站形扫描，单列 [`SLICE_TAIL`]。
pub const SLICE_STATIONS: [f32; 9] = [
    0.0,
    SLICE_START,
    SLICE_002,
    SLICE_005,
    SLICE_STEP,
    SLICE_020,
    SLICE_MAP,
    SLICE_028,
    SLICE_030,
];

/// 七站非 imm32 形实参定值（E-0238 增补·MENU-EV3 §L5；站址→位型；站址沿用
/// 本档无 `0x6f` 前缀的模块内偏移形）。全常数、无动态片值：0.0×5／0.05×1
/// （`0x3d4ccccd`）／0.1×1（`0x3dcccccd`）；`0x6f1cc90c`＝`push ecx;mov
/// [esp],ecx` 形，该支 ecx=`0x6f1cc8e3 xor` 清零 ⇒ 片=0.0（jne 0x6f1ccc99
/// 静态不可达）。
pub const SLICE_STATIONS_NON_IMM32: [(u32, u32); 7] = [
    (0x1c_d10f, 0x0000_0000), // 0.00
    (0x1c_d184, 0x3d4c_cccd), // 0.05
    (0x1c_d201, 0x0000_0000), // 0.00
    (0x1c_d32e, 0x3dcc_cccd), // 0.10
    (0x1c_d342, 0x0000_0000), // 0.00
    (0x22_65bf, 0x0000_0000), // 0.00
    (0x1c_c90c, 0x0000_0000), // push ecx 形；该支 ecx 清零 ⇒ 0.0
];

/// 时间片值合并直方图（36 站形＋7 站非站形；E-0238 增补·MENU-EV3 §L5 合并
/// 行——值→站数，合计 43；0.03 属 [`FN_SESSION_SWITCH`] 旁路实参不在站内）。
pub const SLICE_STATION_HISTOGRAM: [(f32, u32); 9] = [
    (0.0, 28),
    (SLICE_START, 1),
    (SLICE_002, 1),
    (SLICE_005, 2),
    (SLICE_STEP, 7),
    (SLICE_020, 1),
    (SLICE_MAP, 1),
    (SLICE_028, 1),
    (SLICE_030, 1),
];

/// [`bar_value_query`] 输入（三重门的读数与序列表记录标量——值面＝运行期
/// 序列态，**显式输入不设默认值**）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarValueQueryInput {
    /// `[this+0x30]` 序列表对象在位（非空）。
    pub seq_table_present: bool,
    /// `desc+0xc` 描述表在位（非空；desc=`FUN_6f1837e0(&this+0x34)`）。
    pub desc_present: bool,
    /// `[this+0x34]` 序列计数域（≤1 且 arg2&3==0 → 0.0）。
    pub seq_count: u32,
    /// 第二栈参（调用站 0x6f2e734a 形＝4；4&3==0）。
    pub arg2: u32,
    /// 序列表记录 `+0x14` f32 标量（索引＝`7×[[desc+0x10]→[0]]+0x14` 的运行
    /// 期序列定位结果——记录标量直接显式输入，不建模索引解引用）。
    pub record_scalar: f32,
}

/// 条值满标度查询纯核（`FUN_6f186590(ecx=this, edx=&out, 1, 4)`；E-0238
/// 增补·MENU-EV3 §L6，整函数 len 0x28C 钉）：返回＝序列表记录 `+0x14`
/// f32 标量。三重 FLDZ 失败门**逐条判、按原序**：`[this+0x30]` 空→0.0；
/// `desc+0xc` 空→0.0；`[this+0x34]≤1 且 arg2&3==0`→0.0。
pub fn bar_value_query(inp: &BarValueQueryInput) -> f32 {
    if !inp.seq_table_present {
        return 0.0; // 门1：FLDZ
    }
    if !inp.desc_present {
        return 0.0; // 门2：FLDZ
    }
    if inp.seq_count <= 1 && (inp.arg2 & 3) == 0 {
        return 0.0; // 门3：FLDZ
    }
    inp.record_scalar
}

#[cfg(test)]
mod tests {
    use super::*;

    fn progress() -> LoadingProgress {
        let mut p = LoadingProgress::new(1.0);
        p.set_ready(true);
        p
    }

    #[test]
    fn slice_constants_match_bit_patterns() {
        assert_eq!(SLICE_START.to_bits(), 0x3c23_d70a);
        assert_eq!(SLICE_STEP.to_bits(), 0x3dcc_cccd);
        assert_eq!(SLICE_MAP.to_bits(), 0x3e80_0000);
        assert_eq!(SLICE_TAIL.to_bits(), 0x3cf5_c28f);
        assert_eq!(STEP_FAST.to_bits(), 0x3c23_d70a);
        assert_eq!(STEP_SLOW.to_bits(), 0x3a83_126f);
        assert_eq!(PROGRESS_FULL.to_bits(), 0x3f80_0000);
    }

    #[test]
    fn station_values_match_measured_imm32() {
        // 站形实参逐值（e0238-anchors.txt C 节 imm 分布）
        let expect = [
            0x0000_0000,
            0x3c23_d70a,
            0x3ca3_d70a,
            0x3d4c_cccd,
            0x3dcc_cccd,
            0x3e4c_cccd,
            0x3e80_0000,
            0x3e8f_5c29,
            0x3e99_999a,
        ];
        assert_eq!(SLICE_STATIONS.len(), expect.len());
        for (got, want) in SLICE_STATIONS.iter().zip(expect) {
            assert_eq!(got.to_bits(), want, "站值位形 {want:#010x}");
        }
        assert_eq!(SLICE_002.to_bits(), 0x3ca3_d70a);
        assert_eq!(SLICE_005.to_bits(), 0x3d4c_cccd);
        assert_eq!(SLICE_020.to_bits(), 0x3e4c_cccd);
        assert_eq!(SLICE_028.to_bits(), 0x3e8f_5c29);
        assert_eq!(SLICE_030.to_bits(), 0x3e99_999a);
    }

    #[test]
    fn ready_gate_blocks_accumulation() {
        let mut p = LoadingProgress::new(1.0);
        p.pump(SLICE_STEP);
        assert_eq!(p.raw(), (0.0, 0.0));
        p.set_ready(true);
        p.pump(SLICE_STEP);
        assert_eq!(p.raw(), (SLICE_STEP, 0.0));
    }

    #[test]
    fn zero_slice_is_dropped() {
        let mut p = progress();
        p.pump(0.0);
        assert_eq!(p.raw(), (0.0, 0.0));
    }

    #[test]
    fn pump_lifts_lagging_display_to_target() {
        let mut p = progress();
        p.pump(SLICE_STEP);
        p.step();
        let (target, displayed) = p.raw();
        assert!(displayed < target);
        p.pump(SLICE_STEP);
        let (target2, displayed2) = p.raw();
        assert_eq!(displayed2, target, "高水位同步");
        assert_eq!(target2, target + SLICE_STEP);
    }

    #[test]
    fn step_is_fast_when_far_and_slow_when_close() {
        // 泵在累加前做高水位同步，故「新目标 − 显示 = 本片大小」，片大小即判据输入。
        let mut far = progress();
        far.pump(SLICE_STEP); // 差 0.1 > 0.01 → 快进
        far.step();
        assert_eq!(far.raw().1, STEP_FAST);

        let mut near = progress();
        near.pump(STEP_SLOW * 5.0); // 差 0.005 <= 0.01 → 慢步
        near.step();
        assert_eq!(near.raw().1, STEP_SLOW, "差 <=0.01 走慢步");
    }

    #[test]
    fn display_creeps_without_any_slice() {
        // 装载停顿时条仍以每帧 0.001 缓慢爬行（差值恒 0 <= 0.01）
        let mut p = progress();
        for _ in 0..10 {
            p.step();
        }
        assert!((p.raw().1 - 10.0 * STEP_SLOW).abs() < 1e-6);
    }

    #[test]
    fn output_is_capped_at_full_scale() {
        let mut p = LoadingProgress::new(100.0);
        p.set_ready(true);
        // 十个段边界片：每泵把显示抬到旧目标后再累加 0.5，显示值线性走高
        for _ in 0..10 {
            p.pump(0.5);
        }
        for _ in 0..120 {
            p.step();
        }
        let (_, displayed) = p.raw();
        assert!(displayed > PROGRESS_FULL, "显示值不封顶");
        assert_eq!(p.step(), 100.0, "换算封顶在满标度");
    }

    #[test]
    fn state_four_reports_zero_and_keeps_display() {
        let mut p = progress();
        p.pump(0.3);
        let before = p.raw().1;
        p.set_state(STATE_BAR_ZERO);
        assert_eq!(p.step(), 0.0);
        assert_eq!(p.raw().1, before, "早退支不推进显示值");
    }

    #[test]
    fn absent_screen_reports_zero() {
        let mut p = progress();
        p.pump(0.5);
        let before = p.raw().1;
        assert_eq!(p.value(false), 0.0);
        assert_eq!(p.raw().1, before);
        assert!(p.value(true) > 0.0);
    }

    #[test]
    fn reset_clears_pair_only() {
        let mut p = progress();
        p.pump(0.2);
        p.set_full_scale(42.0);
        p.reset();
        assert_eq!(p.raw(), (0.0, 0.0));
        assert_eq!(p.step(), 42.0 * STEP_SLOW);
    }

    #[test]
    fn budget_formula_and_cap() {
        assert_eq!(budget_seconds(&[]), BUDGET_BASE);
        assert!((budget_seconds(&[10, 20, 30]) - (3.0 + 6.0)).abs() < 1e-5);
        assert_eq!(budget_seconds(&[100_000]), BUDGET_CAP);
        assert_eq!(
            budget_seconds(&[2990]),
            300.0,
            "299*0.1+3.0 = 302.0 → cap 300"
        );
    }
}
