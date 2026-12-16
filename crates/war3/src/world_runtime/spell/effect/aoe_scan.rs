//! U-S20 首批：AOE 扫圆核 `0x6f56a7f0` 与逐目标枚举回调 `0x6f573b10`（转录级闭合）。
//!
//! **定位**：`CAbilityFrostNova`/`CAbilityThunderClap`/`CAbilityStomp`/
//! `CAbilityCreepThunderClap` 四类 `vt+0x434`（slot269）共用的「自身 AOE 扫圆」helper，
//! 即 E-0310 增补三 Q3 表 `AHtc`/`AOws`（`vt+0x428=0x6f56e410`）与 `AUfn`
//! （`vt+0x424=0x6f56da80`）注记里的「Self AOE / AOE 0x6f56a7f0」被调核。
//!
//! **证据锚**：
//! - E-0169 增补九（`docs/evidence/e0169.md`；ABILITY-HOST-NAMES-EV，R416 定谳②）；
//!   `evidence/summaries/ability-host-names-ev.txt` Q4–Q6＋T2/T3 全转录（78/78 PASS）；
//! - E-0169 增补十（ABILITY-TAIL-EV，R417 定谳③-3 订单受理门 `0x6f654740`、定谳③-4
//!   slot167 取件透传薄壳 `0x6f3ede60`、定谳③-1/③-2 两取值体）；
//!   `evidence/summaries/ability-tail-ev.txt` Q1–Q4（70/70 PASS）；
//! - E-0240 班C（`evidence/summaries/parallel-ev-damage-20261116_master.txt` ③）：
//!   `FUN_6f661060(回调, 记录, 0xb, 半径, x, y, 0x1d, 旗, 源, -1, 0x1f)` 空间枚举请求同形、
//!   尾段 `FUN_6f662780`→`FUN_6f6510a0`（援助通知面）、班B `FUN_6f685690` 构造器实参序。
//!
//! **转录说明**：两体逐句照 T2/T3，动作序＝真字节调用序。被调体结果一律显式输入（宿主
//! 供给），本模块只承载两体自身的整形：记录 0x44B 布局、枚举旗、十一栈参、逐目标分支、
//! 伤害包实参与挂 Buff 门。
//!
//! **显式未决**：`0x6f661060` 十一参逐参语义与跳表各臂（E-0169 R416 沿留①）；
//! `0x6f6ba730`（slot167 透传目标）、`0x6f662780`/`0x6f6510a0` 体级；订单受理门前门两体
//! `0x6f6547c0`/`0x6f654890`；单位 `vt+0x114`(slot69)/`vt+0x11c`(slot71)/`vt+0xec`(slot59)/
//! `vt+0x120`(slot72) 业务名；能力 `vt+0x42c`(slot267) 取值器逐类返回值。**零执行向量**
//! （仅静态转录）；三类各自的 `vt+0x428/0x424` 体与 `vt+0x430` 挂 Buff 体不在本模块。

use crate::world_runtime::damage::{UnitRef, WidgetDamageData};

/// 扫圆核入口（四类 `vt+0x434` slot269 共用；extent `[0x6f56a7f0,0x6f56a89e)` 174B，`ret 0xc`）。
pub const FN_AOE_SCAN: u32 = 0x6F56_A7F0;
/// 逐目标回调体（extent `[0x6f573b10,0x6f573c02)` 242B，`ret 8`）。
pub const FN_AOE_TARGET_CALLBACK: u32 = 0x6F57_3B10;
/// 回调适配壳（15B：`push edx; push ecx; mov ecx,[edx]; call 回调; mov eax,1; ret`）。
pub const FN_AOE_CALLBACK_SHELL: u32 = 0x6F57_3C10;
/// Area 取值体（`AbilityDataLevel +0x18`；E-0169 增补十 定谳③-2）。
pub const FN_GET_AREA: u32 = 0x6F3F_6920;
/// DataA 取值体（`+0x20`；E-0169 增补十 定谳③-1）。
pub const FN_GET_DATA_A: u32 = 0x6F3F_7410;
/// vt slot167 取件透传薄壳（extent `[0x6f3ede60,0x6f3ede83)` 35B；定谳③-4）。
pub const FN_SLOT167_FORWARD: u32 = 0x6F3E_DE60;
/// 订单受理门（extent `[0x6f654740,0x6f6547b7)` 119B；定谳③-3）。
pub const FN_ORDER_ACCEPT_GATE: u32 = 0x6F65_4740;
/// 空间枚举请求（E-0250 L471「SEH 通用对象枚举查询」；E-0240 未决⑤）。
pub const FN_ENUMERATE_REQUEST: u32 = 0x6F66_1060;
/// 单位有效性门。
pub const FN_UNIT_GATE: u32 = 0x6F66_7A80;
/// 归属惰解（`[abil+0x30]` 空时的 host-fallback；E-0310 Q1 `+0x30`）。
pub const FN_HOST_FALLBACK: u32 = 0x6F03_8AE0;
/// WidgetDamageData 单一构造源（E-0240；`crate::world_runtime::damage` 单源同锚）。
pub const FN_DAMAGE_DATA_CTOR: u32 = 0x6F68_5690;
/// 尾段掩码汇总（E-0240 班C）。
pub const FN_TAIL_MASK: u32 = 0x6F66_2780;
/// 尾段援助通知面（E-0240 班C「CallForHelp」）。
pub const FN_TAIL_CALL_FOR_HELP: u32 = 0x6F65_10A0;
/// BSS `0.0f`（`0x6fbb81d4`；E-0310 增补三 CRT 静态构造）。
pub const BSS_ZERO_F: u32 = 0x6FBB_81D4;

/// 扫圆记录长度（`memset` 0x44B＝17 dword）：`[0]`＝能力（回调 this），`[1..=16]` 按归因
/// id 存单位（`record[id+1]`）。
pub const AOE_RECORD_LEN: usize = 0x44 / 4;
/// 枚举旗整形：`[abil+0x4c]` 先清 `0xffff0fff` 掩码外四位，再恒置 `0x10000`。
pub const SCAN_TARGS_MASK: u32 = 0xFFFF_0FFF;
/// 枚举旗恒置位（bit16）。
pub const SCAN_FLAG_ALWAYS: u32 = 0x1_0000;
/// 第 3 参非零时另置的枚举旗（bit15）。
pub const SCAN_FLAG_ARG3: u32 = 0x8000;
/// 枚举请求第 3 参（case）。
pub const ENUM_CASE: u32 = 0xB;
/// 枚举请求第 7 参。
pub const ENUM_A7: u32 = 0x1D;
/// 枚举请求第 10 参。
pub const ENUM_A10: u32 = 0xFFFF_FFFF;
/// 枚举请求第 11 参。
pub const ENUM_A11: u32 = 0x1F;
/// 伤害包构造器 flags 的恒置位。
pub const DAMAGE_FLAG_ALWAYS: u32 = 0x40;
/// 伤害包构造器 flags 的缺省支加位。
pub const DAMAGE_FLAG_DEFAULT: u32 = 0x10;

/// 枚举旗：`(targs & 0xffff0fff) | 0x10000 | (arg3 != 0 ? 0x8000 : 0)`
/// （T3 `0x6f56a838`/`0x6f56a840`/`0x6f56a84b`）。
pub fn scan_flags(targs_4c: u32, arg3_nonzero: bool) -> u32 {
    let flags = (targs_4c & SCAN_TARGS_MASK) | SCAN_FLAG_ALWAYS;
    if arg3_nonzero {
        flags | SCAN_FLAG_ARG3
    } else {
        flags
    }
}

/// 归因 id → 记录下标（`record[id+1]`；`id >= 16` 为原版越界写，不建模）。
pub fn record_slot_of(attribution_id: u32) -> Option<usize> {
    let id = attribution_id as usize;
    if id < AOE_RECORD_LEN - 1 {
        Some(id + 1)
    } else {
        None
    }
}

/// `0x6f661060` 十一栈参（调用实参序：左起第 1 个最后压栈）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumerateRequest {
    /// 第 1 参：回调适配壳 [`FN_AOE_CALLBACK_SHELL`]。
    pub callback: u32,
    /// 第 4 参：Area 位型。
    pub radius_bits: u32,
    /// 第 5 参：`[arg1]` 位型。
    pub x_bits: u32,
    /// 第 6 参：`[arg2]` 位型。
    pub y_bits: u32,
    /// 第 8 参：[`scan_flags`] 产物。
    pub flags: u32,
    /// 第 9 参：施法者单位。
    pub source: u32,
}

impl EnumerateRequest {
    /// 展开成十一栈参数组（第 4 参＝记录地址，由宿主给）。
    pub fn stack_args(&self, record_ptr: u32) -> [u32; 11] {
        [
            self.callback,
            record_ptr,
            ENUM_CASE,
            self.radius_bits,
            self.x_bits,
            self.y_bits,
            ENUM_A7,
            self.flags,
            self.source,
            ENUM_A10,
            ENUM_A11,
        ]
    }
}

/// 扫圆核输入（被调体结果由宿主显式供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AoeScanInput {
    /// `esi`＝能力对象（`this`）。
    pub ability: u32,
    /// `[abil+0x30]`（空则走 host-fallback）。
    pub owner_30: u32,
    /// `0x6f038ae0` 返回值（仅 `owner_30 == 0` 时被读）。
    pub host_fallback: u32,
    /// `[abil+0x50]`（传给 Area 取值体的等级）。
    pub level_50: u32,
    /// `0x6f3f6920` 写出的 Area（`[ebp-4]`）。
    pub area: f32,
    /// `[abil+0x4c]`。
    pub targs_4c: u32,
    /// 第 1 参所指之值 `[arg1]`。
    pub x: f32,
    /// 第 2 参所指之值 `[arg2]`。
    pub y: f32,
    /// 第 3 参 `[ebp+0x10] != 0`。
    pub arg3_nonzero: bool,
    /// `vt+0x29c`(slot167, 0) 返回值（`0x6f3ede60` 体内；0 则不转发）。
    pub slot167_item: u32,
}

/// 扫圆核动作（顺序＝真字节调用序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AoeScanStep {
    /// `0x6f3f6920(abil, &area, [abil+0x50])`。
    ReadArea {
        /// `[abil+0x50]`。
        level: u32,
    },
    /// `vt+0x29c(abil, 0)` 返回 item 后 `0x6f6ba730(arg1, arg2, item, 0)`。
    ForwardSlot167 {
        /// slot167 取件。
        item: u32,
    },
    /// `memset(record, 0, 0x44)`。
    ClearRecord,
    /// `0x6f661060(十一参)`。
    Enumerate,
    /// `0x6f662780(caster, &record[1], &0.0f)`。
    TailMask,
    /// `0x6f6510a0(caster, &record[1], arg1, arg2, &area)`。
    TailCallForHelp,
}

/// 扫圆核整形产物。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AoeScanPlan {
    /// `edi`＝施法者单位。
    pub caster: u32,
    /// Area 位型（`[ebp-4]`）。
    pub area_bits: u32,
    /// 枚举前的记录初态（`[0]`＝能力，余 0）。
    pub record: [u32; AOE_RECORD_LEN],
    /// 枚举旗。
    pub flags: u32,
    /// 十一栈参（记录地址除外）。
    pub request: EnumerateRequest,
}

/// 扫圆核 `0x6f56a7f0(abil, arg1, arg2, arg3)`：逐句照 T3。
pub fn aoe_scan(input: &AoeScanInput) -> (AoeScanPlan, Vec<AoeScanStep>) {
    let mut steps = Vec::new();
    // 0x6f56a7fb：edi=[esi+0x30]，空则 0x6f038ae0 惰解。
    let caster = if input.owner_30 != 0 {
        input.owner_30
    } else {
        input.host_fallback
    };
    // 0x6f56a812：Area 取值体。
    steps.push(AoeScanStep::ReadArea {
        level: input.level_50,
    });
    let area_bits = input.area.to_bits();
    // 0x6f56a820：slot167 取件透传薄壳。
    if input.slot167_item != 0 {
        steps.push(AoeScanStep::ForwardSlot167 {
            item: input.slot167_item,
        });
    }
    // 0x6f56a82d：记录清零；0x6f56a83d：record[0]=esi。
    steps.push(AoeScanStep::ClearRecord);
    let mut record = [0u32; AOE_RECORD_LEN];
    record[0] = input.ability;
    // 0x6f56a832..0x6f56a84b：枚举旗整形。
    let flags = scan_flags(input.targs_4c, input.arg3_nonzero);
    let request = EnumerateRequest {
        callback: FN_AOE_CALLBACK_SHELL,
        radius_bits: area_bits,
        x_bits: input.x.to_bits(),
        y_bits: input.y.to_bits(),
        flags,
        source: caster,
    };
    // 0x6f56a86d：空间枚举请求；0x6f56a880/0x6f56a890：尾段两调。
    steps.push(AoeScanStep::Enumerate);
    steps.push(AoeScanStep::TailMask);
    steps.push(AoeScanStep::TailCallForHelp);
    (
        AoeScanPlan {
            caster,
            area_bits,
            record,
            flags,
            request,
        },
        steps,
    )
}

/// 逐目标回调输入（`this`＝能力，第 1 参＝被枚举单位；被调体结果由宿主显式供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AoeTargetInput {
    /// `unit->vt+0x11c`(slot71) 返回值（非零 → 缺省支）。
    pub unit_slot71: u32,
    /// `abil->vt+0x308`(slot194) 返回的订单名。
    pub order_name: u32,
    /// `0x6f654740(unit; 订单名, abil)` 返回值（非零 → 缺省支）。
    pub order_gate: u32,
    /// `[abil+0x50]`（传给 DataA 取值体的等级）。
    pub level_50: u32,
    /// `0x6f3f7410(abil, &out, [abil+0x50])` 写出的 DataA（仅有效支被调）。
    pub data_a: f32,
    /// `[abil+0x30]`（空则 host-fallback）。
    pub owner_30: u32,
    /// `0x6f038ae0` 返回值（仅 `owner_30 == 0` 时被调）。
    pub host_fallback: u32,
    /// `abil->vt+0x42c`(slot267) 返回值（伤害包 dt 位掩码位）。
    pub slot267_value: u32,
    /// `0x6f667a80(unit)` 返回值（0 → 到此为止）。
    pub unit_gate: u32,
    /// `unit->vt+0xec`(slot59) 归因 id。
    pub unit_slot59: u32,
    /// `unit->vt+0x114`(slot69) 返回的 al。
    pub unit_slot69_al: u8,
}

/// 逐目标回调动作（顺序＝真字节调用序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AoeTargetStep {
    /// `vt+0x11c(unit)`（slot71）。
    FilterSlot71,
    /// `vt+0x308(abil, abil)`（slot194）取订单名 → `0x6f654740(unit; 订单名, abil)`。
    OrderGate {
        /// slot194 返回的订单名。
        order_name: u32,
    },
    /// `0x6f3f7410(abil, &out, [abil+0x50])`（有效支）。
    ReadDataA {
        /// `[abil+0x50]`。
        level: u32,
    },
    /// 量取 `[0x6fbb81d4]`＝0.0f（缺省支）。
    DefaultAmount,
    /// `[abil+0x30]` 空时 `0x6f038ae0(abil)`。
    HostFallback,
    /// `vt+0x42c(abil, owner, flags, 0)`（slot267）。
    QuerySlot267 {
        /// 源单位。
        owner: u32,
        /// 构造器 flags。
        flags: u32,
    },
    /// `0x6f685690(&packet, &amount, slot267 值, owner, flags, 0)`。
    BuildDamage,
    /// `vt+0x120(unit, &out, &packet, 0, 0)`（slot72 承伤）。
    ApplyDamage,
    /// `0x6f667a80(unit)` 门后 `vt+0xec(unit)`（slot59）→ `record[id+1]=unit`。
    RecordUnit {
        /// slot59 归因 id。
        attribution_id: u32,
        /// 门后单位。
        unit: u32,
    },
    /// `vt+0x114(unit)`（slot69）`al & 8` 过滤。
    FilterSlot69,
    /// `vt+0x430(abil, unit)`（slot268 挂 Buff；仅有效支）。
    HangBuff,
}

/// 逐目标回调结论。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AoeTargetOutcome {
    /// `ebx`：缺省支（slot71 非零或订单受理门拒）。
    pub default_branch: bool,
    /// 伤害包量值（有效支＝DataA；缺省支＝0.0f）。
    pub amount: f32,
    /// 构造器第 4 栈参：`0x40 | (缺省支 ? 0x10 : 0)`。
    pub flags: u32,
    /// 构造器第 3 栈参（源＝归属单位）。
    pub source: u32,
    /// 构造器产物（weapontype/attacktype 两位恒 0）。
    pub packet: WidgetDamageData,
    /// `record[id+1]` 的下标（`id >= 16` 越界不建模 → `None`）。
    pub record_slot: Option<usize>,
    /// 写入记录的单位（门后单位）。
    pub recorded_unit: Option<u32>,
    /// 是否走到 `vt+0x430`。
    pub hang_buff: bool,
}

/// 逐目标回调 `0x6f573b10(abil; unit, &record)`：逐句照 T2。
pub fn aoe_target_apply(input: &AoeTargetInput) -> (Vec<AoeTargetStep>, AoeTargetOutcome) {
    let mut steps = vec![AoeTargetStep::FilterSlot71];
    // 0x6f573b22：slot71 非零 → 缺省支。
    let default_branch = if input.unit_slot71 != 0 {
        true
    } else {
        // 0x6f573b31..0x6f573b41：slot194 → 订单受理门，非零 → 缺省支。
        steps.push(AoeTargetStep::OrderGate {
            order_name: input.order_name,
        });
        input.order_gate != 0
    };
    // 0x6f573b43..0x6f573b5c（有效支取 DataA）／0x6f573b5e..（缺省支取 0.0f）。
    let amount = if default_branch {
        steps.push(AoeTargetStep::DefaultAmount);
        0.0
    } else {
        steps.push(AoeTargetStep::ReadDataA {
            level: input.level_50,
        });
        input.data_a
    };
    // 0x6f573b74..0x6f573b7d：归属单位（空则惰解）。
    let owner = if input.owner_30 != 0 {
        input.owner_30
    } else {
        steps.push(AoeTargetStep::HostFallback);
        input.host_fallback
    };
    // 0x6f573b82..0x6f573b8b：flags = 0x40 | (ebx != 0 ? 0x10 : 0)。
    let flags = if default_branch {
        DAMAGE_FLAG_ALWAYS | DAMAGE_FLAG_DEFAULT
    } else {
        DAMAGE_FLAG_ALWAYS
    };
    // 0x6f573b94：slot267 → dt 位掩码位。
    steps.push(AoeTargetStep::QuerySlot267 { owner, flags });
    // 0x6f573ba1：伤害包构造（amount 指针、dt 位掩码、源、flags、weapontype=0）。
    let packet = WidgetDamageData::new(
        UnitRef::new(owner),
        0,
        flags,
        amount,
        input.slot267_value,
        0,
    );
    steps.push(AoeTargetStep::BuildDamage);
    // 0x6f573bb6：承伤槽（out=&amount 槽、包、attack 旗 0、附加 0）。
    steps.push(AoeTargetStep::ApplyDamage);
    let mut record_slot = None;
    let mut recorded_unit = None;
    let mut hang_buff = false;
    // 0x6f573bbe：门 0 → 到此为止。
    if input.unit_gate != 0 {
        // 0x6f573bcd..0x6f573bd6：归因 id → record[id+1]=unit。
        steps.push(AoeTargetStep::RecordUnit {
            attribution_id: input.unit_slot59,
            unit: input.unit_gate,
        });
        record_slot = record_slot_of(input.unit_slot59);
        recorded_unit = Some(input.unit_gate);
        // 0x6f573bde：slot69 al&8 → 到此为止。
        steps.push(AoeTargetStep::FilterSlot69);
        if input.unit_slot69_al & 8 == 0 && !default_branch {
            // 0x6f573bf3：仅有效支挂 Buff。
            steps.push(AoeTargetStep::HangBuff);
            hang_buff = true;
        }
    }
    (
        steps,
        AoeTargetOutcome {
            default_branch,
            amount,
            flags,
            source: owner,
            packet,
            record_slot,
            recorded_unit,
            hang_buff,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const ABIL: u32 = 0x1000_0000;
    const CASTER: u32 = 0x2000_0000;

    fn scan(arg3: bool, owner: u32) -> (AoeScanPlan, Vec<AoeScanStep>) {
        aoe_scan(&AoeScanInput {
            ability: ABIL,
            owner_30: owner,
            host_fallback: CASTER,
            level_50: 2,
            area: 250.0,
            targs_4c: 0xABCD_FFFF,
            x: 1200.0,
            y: 800.0,
            arg3_nonzero: arg3,
            slot167_item: 0,
        })
    }

    #[test]
    fn scan_flags_follow_t3_sites() {
        // 0x6f56a838 and 0xffff0fff → 清 bit12..15；0x6f56a840 or 0x10000；0x6f56a84b or 0x8000。
        assert_eq!(scan_flags(0xFFFF_FFFF, false), 0xFFFF_0FFF | 0x1_0000);
        assert_eq!(
            scan_flags(0xFFFF_FFFF, true),
            0xFFFF_0FFF | 0x1_0000 | 0x8000
        );
        assert_eq!(scan_flags(0, false), 0x1_0000);
        // bit15 原置位被掩码清掉后只由第 3 参决定。
        assert_eq!(scan_flags(0x8000, false), 0x1_0000);
        assert_eq!(scan_flags(0x8000, true), 0x1_8000);
    }

    #[test]
    fn scan_request_order_and_record_layout() {
        let (plan, steps) = scan(true, 0);
        assert_eq!(plan.caster, CASTER, "[abil+0x30] 空走惰解");
        assert_eq!(plan.area_bits, 250.0f32.to_bits());
        assert_eq!(plan.record[0], ABIL);
        assert!(plan.record[1..].iter().all(|&w| w == 0));
        assert_eq!(plan.record.len(), AOE_RECORD_LEN);
        let args = plan.request.stack_args(0x3000_0000);
        assert_eq!(
            args,
            [
                FN_AOE_CALLBACK_SHELL,
                0x3000_0000,
                0xB,
                250.0f32.to_bits(),
                1200.0f32.to_bits(),
                800.0f32.to_bits(),
                0x1D,
                plan.flags,
                CASTER,
                0xFFFF_FFFF,
                0x1F,
            ]
        );
        assert_eq!(
            steps,
            vec![
                AoeScanStep::ReadArea { level: 2 },
                AoeScanStep::ClearRecord,
                AoeScanStep::Enumerate,
                AoeScanStep::TailMask,
                AoeScanStep::TailCallForHelp,
            ]
        );
        // slot167 取件非零才多一步转发。
        let mut inp = AoeScanInput {
            ability: ABIL,
            owner_30: CASTER,
            host_fallback: 0,
            level_50: 0,
            area: 0.0,
            targs_4c: 0,
            x: 0.0,
            y: 0.0,
            arg3_nonzero: false,
            slot167_item: 0x77,
        };
        let (_, steps) = aoe_scan(&inp);
        assert_eq!(steps[1], AoeScanStep::ForwardSlot167 { item: 0x77 });
        inp.slot167_item = 0;
        let (plan, _) = aoe_scan(&inp);
        assert_eq!(plan.flags, 0x1_0000);
    }

    #[test]
    fn record_slot_bounds() {
        assert_eq!(record_slot_of(0), Some(1));
        assert_eq!(record_slot_of(15), Some(16));
        assert_eq!(record_slot_of(16), None, "越界＝原版越界写，不建模");
        assert_eq!(record_slot_of(0xFFFF_FFFF), None);
    }

    fn target() -> AoeTargetInput {
        AoeTargetInput {
            unit_slot71: 0,
            order_name: 0xD00_66,
            order_gate: 0,
            level_50: 1,
            data_a: 175.0,
            owner_30: CASTER,
            host_fallback: 0,
            slot267_value: 0x2000,
            unit_gate: 0x4000_0000,
            unit_slot59: 3,
            unit_slot69_al: 0,
        }
    }

    #[test]
    fn target_valid_branch_applies_and_hangs_buff() {
        let (steps, out) = aoe_target_apply(&target());
        assert!(!out.default_branch);
        assert_eq!(out.amount, 175.0);
        assert_eq!(out.flags, 0x40);
        assert_eq!(out.source, CASTER);
        assert_eq!(out.packet.dt_bitmask, 0x2000);
        assert_eq!(out.packet.weapon_type, 0);
        assert_eq!(out.packet.attack_type, 0);
        assert_eq!(
            (out.record_slot, out.recorded_unit),
            (Some(4), Some(0x4000_0000))
        );
        assert!(out.hang_buff);
        assert_eq!(
            steps,
            vec![
                AoeTargetStep::FilterSlot71,
                AoeTargetStep::OrderGate {
                    order_name: 0xD00_66
                },
                AoeTargetStep::ReadDataA { level: 1 },
                AoeTargetStep::QuerySlot267 {
                    owner: CASTER,
                    flags: 0x40,
                },
                AoeTargetStep::BuildDamage,
                AoeTargetStep::ApplyDamage,
                AoeTargetStep::RecordUnit {
                    attribution_id: 3,
                    unit: 0x4000_0000,
                },
                AoeTargetStep::FilterSlot69,
                AoeTargetStep::HangBuff,
            ]
        );
    }

    #[test]
    fn target_default_branches_add_flag_and_skip_buff() {
        // slot71 非零 → 缺省支（不再查订单受理门）。
        let mut inp = target();
        inp.unit_slot71 = 1;
        let (steps, out) = aoe_target_apply(&inp);
        assert!(out.default_branch);
        assert_eq!((out.amount, out.flags), (0.0, 0x50));
        assert!(!out.hang_buff);
        assert_eq!(steps[1], AoeTargetStep::DefaultAmount);
        // 订单受理门拒 → 缺省支（slot71 门后才查）。
        let mut inp = target();
        inp.order_gate = 0xDD;
        let (steps, out) = aoe_target_apply(&inp);
        assert!(out.default_branch);
        assert_eq!(
            steps[1],
            AoeTargetStep::OrderGate {
                order_name: 0xD00_66
            }
        );
        assert_eq!(steps[2], AoeTargetStep::DefaultAmount);
        assert!(!out.hang_buff, "缺省支不挂 Buff");
        // 缺省支仍施 0 量伤害包并记录单位。
        assert_eq!(out.record_slot, Some(4));
    }

    #[test]
    fn target_tail_gates() {
        // 门 0 → 承伤后到此为止。
        let mut inp = target();
        inp.unit_gate = 0;
        let (steps, out) = aoe_target_apply(&inp);
        assert_eq!(steps.last(), Some(&AoeTargetStep::ApplyDamage));
        assert_eq!((out.record_slot, out.hang_buff), (None, false));
        // slot69 al&8 → 记录后不挂 Buff。
        let mut inp = target();
        inp.unit_slot69_al = 0x08;
        let (steps, out) = aoe_target_apply(&inp);
        assert_eq!(steps.last(), Some(&AoeTargetStep::FilterSlot69));
        assert!(!out.hang_buff);
        // 归因 id 越界 → 记录下标不建模，挂 Buff 仍走。
        let mut inp = target();
        inp.unit_slot59 = 16;
        let (_, out) = aoe_target_apply(&inp);
        assert_eq!((out.record_slot, out.hang_buff), (None, true));
        // [abil+0x30] 空 → 惰解归属。
        let mut inp = target();
        inp.owner_30 = 0;
        inp.host_fallback = 0x5000_0000;
        let (steps, out) = aoe_target_apply(&inp);
        assert!(steps.contains(&AoeTargetStep::HostFallback));
        assert_eq!(out.source, 0x5000_0000);
    }
}
