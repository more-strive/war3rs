//! U-S20 第六批：G1 效果体四类与 AHtb/ANfb 发射面（转录级闭合，E-0310 增补六）。
//!
//! **定位**：`CAbilityDeathCoil`/`CAbilityFrostNova`/`CAbilityThunderClap`/`CAbilityOwlScout`
//! 系（AHtc/AOws 共用）四类 `vt+0x424`/`vt+0x428` 效果体，与 AHtb/ANfb 共用的发射体＋
//! 两薄壳孪生对——BATTLE-TAIL440-EV（battle 台账 R441）七体体级转录的消费落码。弹道核
//! `0x6f56ea20` 仅承载关键站点形（523B 全转录留取证侧，沿留见 e0310 增补六末节）。
//!
//! **证据锚**：
//! - `docs/evidence/e0310.md` 增补六：extent/逐指令文本（`.local/battle-tail440-ev/`
//!   body_*.txt，不入仓）、caller 普查、勘正候选四裁定（发射方向＝壳/发射体→弹道核单向）；
//! - 摘要 `evidence/summaries/battle-tail440-ev.txt`（8,433B，sha256 `1c88359fca6060b8…`
//!   135/135 PASS）；探针源 `evidence/parsers/probe_battle_tail440_ev.py`（extent/sha
//!   全值、站点、判定表钉）；
//! - 查库 join（只引不重证）：`0x6f5c5210`（目标类判定核·[`super::target_kind`]）、
//!   `0x6f3f7410`/`0x6f3f7470`（DataA/DataB 取值·E-0309）、`0x6f3f6920`（Area）、
//!   `0x6f685690`（WidgetDamageData 构造器·E-0240）、`0x6f56a7f0`（AOE 扫圆核·
//!   [`super::aoe_scan`]）、`0x6f5e38f0`（V37–V38）。
//!
//! **转录说明**：动作序＝真字节调用序；被调体结果一律显式输入。BSS 四槽
//! （`0x6fbb81dc/0x6fbb81d8/0x6fbb823c/0x6fbb81d4`）文件无初值＝运行期常量，静态只钉
//! 形态不读假值。**零执行向量**（仅静态转录）。
//!
//! **显式未决**：弹道核 `0x6f56ea20` 全转录（523B/152 条）与其 `0x6f580c90`/`0x6f5cbbc0`/
//! `0x6f770120`/`0x6f66e870`/`0x6f67c450`/`0x6f5c6520` 六新登记面体级；BSS 四槽运行期值
//! 与全链执行向量（运行期他机）；`kind=0` 支（[`death_coil_amount`] 默认臂）无独立向量，
//! 按真字节「不变换」承载。

use crate::math::softfloat::{soft_div, soft_mul};

// ==== extent/sha 钉（探针源 `probe_battle_tail440_ev.py` BODIES 表机械值）====

/// AUdc 死亡缠绕体（`vt+0x424`；`[0x6f5b74b0,0x6f5b76ed)` 573B/165 条·`ret 4`）。
pub const FN_DEATH_COIL: u32 = 0x6F5B_74B0;
/// AUfn 霜冻新星体（`vt+0x424`；`[0x6f56da80,0x6f56db50)` 208B/85 条·`ret 4`）。
pub const FN_FROST_NOVA: u32 = 0x6F56_DA80;
/// AHtc/AOws 共用效果体（`vt+0x428`；`[0x6f56e410,0x6f56e4fb)` 235B/71 条·bare ret）。
pub const FN_THUNDER_CLAP: u32 = 0x6F56_E410;
/// 发射体（AHtb/ANfb `vt+0x424`；`[0x6f56e3f0,0x6f56e40e)` 30B/13 条·`ret 4`）。
pub const FN_MISSILE_LAUNCHER: u32 = 0x6F56_E3F0;
/// 薄壳 A（`[0x6f56e3b0,0x6f56e3c1)` 17B/7 条；与薄壳 B mnemonic/op_str 逐条全同）。
pub const FN_MISSILE_SHELL_A: u32 = 0x6F56_E3B0;
/// 薄壳 B（`[0x6f56e3d0,0x6f56e3e1)` 17B/7 条；字节差仅 rel32）。
pub const FN_MISSILE_SHELL_B: u32 = 0x6F56_E3D0;
/// 弹道核（`[0x6f56ea20,0x6f56ec2b)` 523B/152 条·`ret 8`；全转录留取证侧）。
pub const FN_MISSILE_CORE: u32 = 0x6F56_EA20;

/// 七体 extent 尾（开区间；与上方入口常量一一对应＝探针 `BODIES.end` 机械值）。
pub const EXTENT_ENDS: [(u32, u32); 7] = [
    (FN_DEATH_COIL, 0x6F5B_76ED),
    (FN_FROST_NOVA, 0x6F56_DB50),
    (FN_THUNDER_CLAP, 0x6F56_E4FB),
    (FN_MISSILE_LAUNCHER, 0x6F56_E40E),
    (FN_MISSILE_SHELL_A, 0x6F56_E3C1),
    (FN_MISSILE_SHELL_B, 0x6F56_E3E1),
    (FN_MISSILE_CORE, 0x6F56_EC2B),
];

// ==== 死亡缠绕体（Q4 站序）====

/// 死亡缠绕 dt 位掩码（`mov dword ptr [ebp-0x88], 0x40000` 站 `0x6f5b760e`；位 18·三支共用）。
pub const DEATH_COIL_DT_BITMASK: u32 = 0x4_0000;
/// 软浮点除 `0x6f052af0`（`-1` 支；[`crate::math::softfloat::soft_div`] 同锚）。
pub const FN_SOFT_DIV: u32 = 0x6F05_2AF0;
/// 软浮点乘 `0x6f0527e0`（`+1` 支虚无乘 bonus；[`crate::math::softfloat::soft_mul`] 同锚）。
pub const FN_SOFT_MUL: u32 = 0x6F05_27E0;
/// 除数 BSS 槽（`push 0x6fbb81dc`·无文件初值＝运行期常量；Q3 表「DataA/2.0f」承载位）。
pub const DEATH_COIL_DIVISOR_BSS: u32 = 0x6FBB_81DC;
/// `Misc` 类别串字面槽（`mov edx, 0x6f951b14`）。
pub const KEY_MISC: u32 = 0x6F951_B14;
/// `EtherealHealBonus` 键串字面槽（`push 0x6f9c934c`）。
pub const KEY_ETHEREAL_HEAL_BONUS: u32 = 0x6F9C_934C;
/// 串键取值 `0x6f02a4b0(&out, 'Misc', 'EtherealHealBonus', 0)`。
pub const FN_STR_KEY_VALUE: u32 = 0x6F02_A4B0;
/// WidgetDamageData 槽取值 getter `0x6f3f8930`（栈参 `(&局部, target, 0, 0)`）。
pub const FN_WIDGET_GETTER: u32 = 0x6F3F_8930;
/// 目标引用链入口 `0x6f5c6520`（→`0x6f0219f0`→`[+0x70]`→`0x6f038b20`→`0x6f1012b0(1,-1)`
/// →`[+0x54]`→`[vt+0x1c]`→`0x6f02fbf0` IsDerivedFrom→`inc [+4]`；与弹道核逐段同构）。
pub const FN_TARGET_REF: u32 = 0x6F5C_6520;
/// 施加站 `0x6f5cbbc0(this=引用目标, &局部, owner 侧返回值)`（新登记面）。
pub const FN_APPLY_5CBBC0: u32 = 0x6F5C_BBC0;
/// 栈对象 vtable `0x6f952f7c`（`[ebp-0x98]`；弹道核/直线波核同款）。
pub const STACKOBJ_VTABLE: u32 = 0x6F952_F7C;
/// 栈对象构造 `0x6f051310`／析构 `0x6f050a40`。
pub const FN_STACKOBJ_CTOR: u32 = 0x6F05_1310;
/// 栈对象析构。
pub const FN_STACKOBJ_DTOR: u32 = 0x6F05_0A40;
/// cookie 校验尾调 `0x6f771125`（SEH scope `0x6f91880e`）。
pub const FN_COOKIE_CHECK: u32 = 0x6F77_1125;
/// 死亡缠绕 SEH scope（`push 0x6f91880e` 站 `0x6f5b74b5`）。
pub const DEATH_COIL_SEH_SCOPE: u32 = 0x6F91_880E;

/// 死亡缠绕三支的有符号产出（`[ebp-0x40]` 终值；`xor eax,0x80000000` 取负＝位翻转）。
///
/// `kind`＝[`super::target_kind`] 查 [`super::DEATH_COIL_TABLE`]（`0x6fa17dc4`）：
/// `-1` 支＝`0x6f052af0` 除法 `data_a / divisor`（**无取负**·`divisor`＝BSS
/// `0x6fbb81dc` 运行期常量，Q3 表「DataA/2.0f」的真承载）；`+1` 支＝`vt+0x42c` 非零门
/// 且目标虚无（`[+0x158]>0`）时 `-(data_a × heal_bonus)`（`0x6f02a4b0` 串键→
/// `0x6f0527e0` 乘→`xor` 取负）、否则 `-data_a`（原值取负）；其余 kind（含 `0`）＝
/// `data_a` 原值不变换。`vt42c_value`＝`call [vt+0x42c]` 返值（微体
/// [`crate::world_runtime::spell::effect::flag_getters::AUdc`]＝`0x1`，非零门真值）。
pub fn death_coil_amount(
    kind: i32,
    data_a: f32,
    vt42c_value: u32,
    ethereal: bool,
    heal_bonus: f32,
    divisor: f32,
) -> f32 {
    match kind {
        -1 => soft_div(data_a, divisor),
        1 => {
            let raw = if vt42c_value != 0 && ethereal {
                soft_mul(data_a, heal_bonus)
            } else {
                data_a
            };
            f32::from_bits(raw.to_bits() ^ 0x8000_0000)
        }
        _ => data_a,
    }
}

/// 死亡缠绕体动作序（站址序＝真字节；对照 `.local` body 转录逐句）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathCoilStep {
    /// `0x6f3f7410(abil->+0x50, &局部)` → DataA（站 `0x6f5b74ea`）。
    DataA,
    /// owner 惰解（`[abil+0x30]` 空→`0x6f038ae0`；站 `0x6f5b74f8`）。
    OwnerLazy,
    /// `0x6f5c5210(0x6fa17dc4, owner, target)` 三值判定（站 `0x6f5b7505`）。
    Judge,
    /// `-1` 支：`0x6f052af0(&quot, &DataA, BSS 0x6fbb81dc)`（站 `0x6f5b756c`）。
    Neg1Div,
    /// `+1` 支：`call [vt+0x42c]` 非零门（站 `0x6f5b7518`）。
    OneGateVt42c,
    /// `+1` 支：`[target+0x158] > 0` 虚无位门（站 `0x6f5b7529`）。
    OneEtherealGate,
    /// `+1` 支虚无：串键→`0x6f0527e0` 乘→`xor` 取负（站 `0x6f5b7549`）。
    OneBonusMul,
    /// `+1` 支非虚无（门不过）：DataA 原值取负（站 `0x6f5b755a`）。
    OneRawNeg,
    /// 栈对象 vtable/构造（站 `0x6f5b75cb`/`0x6f5b75e7`）。
    StackObjInit,
    /// `0x6f3f8930(abil, &局部, target, 0, 0)`（站 `0x6f5b7601`）。
    WidgetGetter,
    /// `[ebp-0x80]=值`＋`[ebp-0x88]=0x40000` dt 位掩码（站 `0x6f5b760e`）。
    WddFill,
    /// 目标引用链 `0x6f5c6520`…`inc [+4]`（站 `0x6f5b761f`）。
    TargetRef,
    /// `call [abil→vt+0x348]`＋owner 惰解＋`call [owner→vt+0xec]`（站 `0x6f5b768a`/`0x6f5b7695`）。
    OwnerSlots,
    /// 施加站 `0x6f5cbbc0`（站 `0x6f5b76a5`）。
    Apply,
    /// 引用释放（`dec [+4]`→零则 `call [vt]`）＋栈对象析构＋cookie 校验。
    Tail,
}

/// 真字节动作序。
pub const DEATH_COIL_STEPS: [DeathCoilStep; 14] = [
    DeathCoilStep::DataA,
    DeathCoilStep::OwnerLazy,
    DeathCoilStep::Judge,
    DeathCoilStep::OneGateVt42c,
    DeathCoilStep::OneEtherealGate,
    DeathCoilStep::Neg1Div, // `-1`/`+1` 两支按 kind 独占，站序并列（见 body 转录）
    DeathCoilStep::OneBonusMul,
    DeathCoilStep::OneRawNeg,
    DeathCoilStep::StackObjInit,
    DeathCoilStep::WidgetGetter,
    DeathCoilStep::WddFill,
    DeathCoilStep::TargetRef,
    DeathCoilStep::OwnerSlots,
    DeathCoilStep::Apply,
];

// ==== 霜冻新星体（Q6 站序）====

/// 存活谓词一 `0x6f66e870(owner, target)`（新登记面）。
pub const FN_PRED1: u32 = 0x6F66_E870;
/// 存活谓词二 `0x6f67c450(owner, target)`（新登记面；AOcl/跳链核同款）。
pub const FN_PRED2: u32 = 0x6F67_C450;
/// DataB 取值 `0x6f3f7470(abil->+0x50, &栈参1)`（E-0309 同锚；**返回值被丢弃**，值写
/// `&[ebp+8]` 槽＝构造器第 1 参的所指）。
pub const FN_GET_DATA_B: u32 = 0x6F3F_7470;
/// `vt+0x42c` 调用的旗参（`push 0x40`·勘正⑤：微体不读栈参＝**被忽略**）。
pub const FROST_NOVA_VT42C_FLAG_ARG: u32 = 0x40;
/// AUfn `vt+0x42c` 返值＝构造器第 2 参 dt 位掩码（`mov eax,0x200` 微体·勘正⑤）。
pub const FROST_NOVA_DT_BITMASK: u32 = 0x200;
/// 目标施加槽 `vt+0x120`（`call dword ptr [eax + 0x120]` 站 `0x6f56db41`；
/// 实参 `(&WidgetDamageData, 0, 0)`·`lea ecx` 死代码残留被 `mov ecx,ebx` 覆盖）。
pub const TARGET_APPLY_SLOT: u32 = 0x120;

/// 扫圆计数门：`pred1` 非零且 `pred2` 为零 → `1`，否则 `0`
/// （真字节 `je/ jne → xor ecx,ecx` ／ `lea ecx,[eax+1]`＝0+1；站序 `0x6f56dacd..0x6f56dae2`）。
pub fn frost_nova_count(pred1_nonzero: bool, pred2_zero: bool) -> u32 {
    if pred1_nonzero && pred2_zero {
        1
    } else {
        0
    }
}

// ==== 震荡波/战鼓共用体（Q5 站序）====

/// 大栈参调用 `0x6f770120`（新登记面；`ecx`＝位置核 `0x6f03b720` 返回值透传、
/// `edx=0x12c` 寄存器参钉值）。
pub const FN_BIG_STACK_CALL: u32 = 0x6F77_0120;
/// `edx` 寄存器参（`mov edx, 0x12c` 站 `0x6f56e454`）。
pub const THUNDER_CLAP_EDX_CONST: u32 = 0x12C;
/// 三 BSS 常量槽（`0x6fbb81dc/0x6fbb81d8/0x6fbb823c`；无文件初值＝运行期）。
pub const TC_BSS_1: u32 = 0x6FBB_81DC;
/// BSS 槽二。
pub const TC_BSS_2: u32 = 0x6FBB_81D8;
/// BSS 槽三（`xor eax,0x80000000` 取负后作第 2 栈参）。
pub const TC_BSS_3: u32 = 0x6FBB_823C;
/// 1.0f 字面（`mov dword ptr [esp+8], 0x3f800000`）。
pub const TC_ONE_F_BITS: u32 = 0x3F80_0000;
/// 扫圆计数恒 1（`push 1` 站 `0x6f56e4e6`；区别于 AUfn 谓词计数门）。
pub const THUNDER_CLAP_SCAN_COUNT: u32 = 1;

/// 大栈参 7 参形态（按 push/sub 组合的最终栈序）：`(Area, −BSS3, BSS2, BSS1, BSS1, 1.0f, 1)`。
///
/// 载荷语义（镜头/特效常量）不在本体承载——BSS 槽无文件初值，静态只钉形态。
pub fn thunder_clap_stack_args(area: f32, bss1: f32, bss2: f32, bss3: f32) -> [f32; 7] {
    let neg_bss3 = f32::from_bits(bss3.to_bits() ^ 0x8000_0000);
    [
        area,
        neg_bss3,
        bss2,
        bss1,
        bss1,
        f32::from_bits(TC_ONE_F_BITS),
        1.0,
    ]
}

// ==== 发射体与薄壳对（Q1–Q3）====

/// 等级记录取值核 `0x6f5e38f0`（E-0310 V37–V38 已档；发射体以其返回值作弹道核第 1 参）。
pub const FN_LEVEL_RECORD: u32 = 0x6F5E_38F0;
/// 弹道核 SEH scope（`push 0x6f91090e`）。
pub const CORE_SEH_SCOPE: u32 = 0x6F91_090E;
/// 弹道核 cookie 槽（`mov eax, [0x6fb6a774]`）。
pub const CORE_COOKIE_SLOT: u32 = 0x6FB6_A774;
/// 弹道核 `call [vt+0x42c]` 取值器站（`0x6f56eb0f`）。
pub const CORE_VT42C_SITE: u32 = 0x6F56_EB0F;
/// 晕眩时长源偏移（`mov ecx, [edi+0x9c]`；Q3 表「Dur+[+0x9c]」承载）。
pub const CORE_STUN_OFF: u32 = 0x9C;
/// 尾六参发射站 `0x6f580c90(owner, [edi+0x34], edi, &a, &b, &c)`（站 `0x6f56ebe3`·
/// push 序 `0x6f56ebca..0x6f56ebe2`；新登记面）。
pub const FN_LAUNCH_580C90: u32 = 0x6F58_0C90;

/// 弹道核的全部 E8 直调站（恰 3 站＝两薄壳＋发射体内部；外部零直调·caller 普查）。
pub const CORE_E8_SITES: [u32; 3] = [0x6F56_E3B8, 0x6F56_E3D8, 0x6F56_E404];

/// 发射体动作序（13 条）：`0x6f5e38f0(栈参1)`→`push eax`＋`push [ebp+8]`→`0x6f56ea20`。
/// 薄壳对＝`push 0; push [ebp+8]; call 0x6f56ea20`（等级记录置 0）。
///
/// 勘正候选四裁定（登记于 e0310 增补六）：调用方向＝薄壳对/发射体→弹道核**单向**；
/// 在库 raw `procedure_callees(0x6f56ea20)={e3b0,e3d0,e3f0}` 与真字节相抵（成因留查）。
pub const LAUNCHER_CALLS_CORE: bool = true;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn death_coil_branches_match_body_transcript() {
        // `-1` 支：DataA/除数（软除·无取负）——站 0x6f5b7561..0x6f5b7571。
        assert_eq!(death_coil_amount(-1, 400.0, 1, false, 1.66, 2.0), 200.0);
        // `+1` 支非虚无：原值取负（站 0x6f5b7557..0x6f5b755f）。
        assert_eq!(death_coil_amount(1, 400.0, 1, false, 1.66, 2.0), -400.0);
        // `+1` 支虚无（vt42c 非零门＋[+0x158]>0 双门过）：乘 bonus 后取负
        // （站 0x6f5b752b..0x6f5b7555）。bonus=2.0 走软乘指数合成臂＝精确 800。
        assert_eq!(death_coil_amount(1, 400.0, 1, true, 2.0, 2.0), -800.0);
        // `+1` 支 vt42c 零（门不过）：原值取负（站 0x6f5b7520→0x6f5b7557）。
        assert_eq!(death_coil_amount(1, 400.0, 0, true, 1.66, 2.0), -400.0);
        // 其余 kind（含 0）：原值不变换（jne 0x6f5b7576 直落）。
        assert_eq!(death_coil_amount(0, 400.0, 1, false, 1.66, 2.0), 400.0);
        // 取负是位翻转（−0.0 形态保持）。
        assert_eq!(
            death_coil_amount(1, 0.0, 1, false, 1.66, 2.0).to_bits(),
            0x8000_0000
        );
    }

    #[test]
    fn frost_nova_count_matches_predicate_gate() {
        // je/jne 双门：pred1 非零且 pred2 零 → lea ecx,[eax+1]=1。
        assert_eq!(frost_nova_count(true, true), 1);
        // pred1 零 → xor ecx,ecx。
        assert_eq!(frost_nova_count(false, true), 0);
        // pred2 非零 → xor ecx,ecx。
        assert_eq!(frost_nova_count(true, false), 0);
        assert_eq!(frost_nova_count(false, false), 0);
    }

    #[test]
    fn thunder_clap_stack_args_shape() {
        // 7 栈参形态：(Area, −BSS3, BSS2, BSS1, BSS1, 1.0f, 1)。
        let args = thunder_clap_stack_args(300.0, 2.5, 1.5, 0.75);
        assert_eq!(args[0], 300.0);
        assert_eq!(args[1].to_bits(), (-0.75f32).to_bits());
        assert_eq!(args[2], 1.5);
        assert_eq!(args[3], 2.5);
        assert_eq!(args[4], 2.5);
        assert_eq!(args[5].to_bits(), TC_ONE_F_BITS);
        assert_eq!(args[6], 1.0);
    }
}
