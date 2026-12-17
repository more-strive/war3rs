//! U-S20 第七批：增补七 G1 余量六类效果体（AOcl/AEbl/AHwe/AOsf/Ablo/Aply）＋两核
//! 关键形态（转录级闭合，E-0310 增补七）。
//!
//! **定位**：`CAbilityChainLightning`/`CAbilityBlink`/`CAbilityWaterElemental`/
//! `CAbilityFireElemental`/`CAbilityBloodlust`/`CAbilityPolymorph` 六类 `vt+0x424`/
//! `vt+0x418`/`vt+0x3c0` 效果体（BATTLE-TAIL442-EV·battle 台账 R442 12 体转录的消费
//! 落码），＋`0x6f49c530` 通用 GetOrAdd 能力施加原语（Ablo 行同形，[`BUFF_APPLY_MATRIX`]
//! 于 [`super::flag_getters`]）与 `0x6f4f7de0` 'BOsf' fourCC 取值器。AOsh/AUcs 直线波核
//! `0x6f4efba0`（1060B）与跳链核 `0x6f4c4d00`（659B）全转录留取证侧（本模块只承载
//! AOcl 体对跳链核的调用形）。
//!
//! **证据锚**：
//! - `docs/evidence/e0310.md` 增补七：extent/逐指令文本（`.local/battle-tail440-ev/`
//!   body_*.txt，不入仓）、caller 普查（Q13）、勘正候选②（'BOsf' 取值器·清除语义在
//!   调用侧 `0x6f02f230`）③（`0x6f49c530` 语义泛化＝通用 GetOrAdd）④（Ablo 行单向
//!   裁定）；
//! - 摘要 `evidence/summaries/battle-tail442-ev.txt`（12,007B，sha256
//!   `46305c487719061557a01697f9cdb2ace3bc5704c3eaf402aab267084cc68350` 180/180 PASS）；
//!   探针源 `evidence/parsers/probe_battle_tail442_ev.py`（extent/sha 全值）；
//! - 查库 join（只引不重证）：`0x6f634b40` 地形高度采样器＝[`super::terrain_sample`]（已
//!   落码·`0x6f4abe80` 站 `0x6f4abea3` 实证调用）；`0x6f5c5210`/`0x6f46f440`（E-0310）、
//!   `0x6f3f7410`/`0x6f3f7470`/`0x6f3f6920`/`0x6f3f78b0`/`0x6f3f7e30`（E-0309/E-0169
//!   取值族）、`0x6f5e38f0`（IsHero·V37–V38）、`0x6f038ae0`（owner 惰解）、
//!   `0x6f66e870`/`0x6f67c450`（双谓词·增补六）。
//!
//! **转录说明**：动作序＝真字节调用序；被调体结果一律显式输入。BSS 槽
//! （`0x6fbb81d8/0x6fbb81d4`）无文件初值＝运行期常量，静态只钉形态。**零执行向量**
//! （仅静态转录）。
//!
//! **显式未决**：直线波核/跳链核全转录；`0x6f3ea000`（AOcl 前置）/`0x6f6715a0`
//! （AEbl 前置）/`0x6f669be0`/`0x6f417e80`/`0x6f626670`/`0x6f3f6dd0`/`0x6f4b8cc0`/
//! `0x6f482d50`/`0x6f5e3740`/`0x6f5e3730`/`0x6f419c90`/`0x6f417f20`/`0x6f3cdc00`/
//! `0x6f419c90`/`0x6f65d980`/`0x6f3fad70` 等新登记面体级；`0x6f6f02f230` 清除核深链；
//! BSS 运行期值与全链执行向量（运行期他机）；`0x6f4f7de0` 8 站宽复用（Q13）语义。

// ==== extent 尾钉（探针源 `probe_battle_tail442_ev.py` BODIES 机械值）====

/// AOcl 连锁闪电体（`vt+0x424`；`[0x6f4ac2e0,0x6f4ac37e)` 158B/57 条·`ret 4`）。
pub const FN_CHAIN_LIGHTNING: u32 = 0x6F4A_C2E0;
/// AEbl 闪烁体（`vt+0x418`；`[0x6f4abe80,0x6f4abf0b)` 139B/52 条·`ret 8`）。
pub const FN_BLINK: u32 = 0x6F4A_BE80;
/// AHwe 水元素召唤体（`vt+0x3c0`；`[0x6f56f460,0x6f56f56f)` 271B/99 条·bare ret）。
pub const FN_SUMMON_WATER: u32 = 0x6F56_F460;
/// AOsf 火元素召唤体（`vt+0x3c0`；`[0x6f4efa60,0x6f4efb9f)` 319B/115 条·bare ret）。
pub const FN_SUMMON_FIRE: u32 = 0x6F4E_FA60;
/// Ablo 嗜血体（`vt+0x424`；`[0x6f4ac020,0x6f4ac0d8)` 184B/72 条·`ret 4`）。
pub const FN_BLOODLUST: u32 = 0x6F4A_C020;
/// Aply 政变体（`vt+0x424`；`[0x6f612f50,0x6f613025)` 213B/84 条·`ret 4`）。
pub const FN_POLYMORPH: u32 = 0x6F61_2F50;
/// 'BOsf' fourCC 取值器（`[0x6f4f7de0,0x6f4f7de6)` 6B/2 条·bare ret）。
pub const FN_BOSF_FOURCC: u32 = 0x6F4F_7DE0;
/// 通用 GetOrAdd 能力施加原语 `ablo_apply`（`[0x6f49c530,0x6f49c5a8)` 120B/51 条·
/// `ret 0x14`＝5 栈参；`ecx=target`/`edx=&record`）。
pub const FN_APPLY_PRIMITIVE: u32 = 0x6F49_C530;

/// 八体 extent 尾（开区间；与入口常量一一对应）。
pub const EXTENT_ENDS: [(u32, u32); 8] = [
    (FN_CHAIN_LIGHTNING, 0x6F4A_C37E),
    (FN_BLINK, 0x6F4A_BF0B),
    (FN_SUMMON_WATER, 0x6F56_F56F),
    (FN_SUMMON_FIRE, 0x6F4E_FB9F),
    (FN_BLOODLUST, 0x6F4A_C0D8),
    (FN_POLYMORPH, 0x6F61_3025),
    (FN_BOSF_FOURCC, 0x6F4F_7DE6),
    (FN_APPLY_PRIMITIVE, 0x6F49_C5A8),
];

// ==== AOcl 连锁闪电体（S 站序）====

/// AOcl 前置体（站 `0x6f4ac2e8`；新登记面）。
pub const FN_PRECHAIN: u32 = 0x6F3E_A000;
/// 跳数槽偏移（`mov dword ptr [esi+0x124], 0` 站 `0x6f4ac2f3`＝**跳数清零**·Q3 表「[+0x124]=跳序」承载）。
pub const CHAIN_JUMP_COUNT_OFF: u32 = 0x124;
/// 系数容器槽偏移（`lea ecx, [esi+0x128]`；容器方法栈参 `(BSS 0x6fbb81d8, 1)`＝系数
/// 初始化·Q3 表「初值 1.0f」承载）。
pub const CHAIN_COEF_CONTAINER_OFF: u32 = 0x128;
/// 系数 BSS 槽（无文件初值＝运行期）。
pub const CHAIN_COEF_BSS: u32 = 0x6FBB_81D8;
/// `[abil+0x20]` bit19（`or/and ..., 0x80000`·双谓词门）。
pub const CHAIN_BIT19: u32 = 0x8_0000;
/// `[abil+0x20]` bit20（`or/and ..., 0x100000`·`[target+0xec]>0` 门；与 Ablo 取值器
/// [`super::flag_getters::ABLO_BIT20_MASK`] 同位）。
pub const CHAIN_BIT20: u32 = 0x10_0000;
/// 目标位门偏移（`cmp dword ptr [edi+0xec], 0`）。
pub const CHAIN_TARGET_GATE_OFF: u32 = 0xEC;
/// 跳链核 `0x6f4c4d00`（659B/215 条·全转录留取证侧；体两站单走（真字节
/// `0x6f4ac359`/`0x6f4ac372`·实参 `(abil, owner, target, 1)`））。
pub const FN_JUMP_CORE: u32 = 0x6F4C_4D00;
/// 跳链核调用双站（bit20 置支/清支）。
pub const JUMP_CORE_SITES: [u32; 2] = [0x6F4A_C359, 0x6F4A_C372];

/// AOcl 体前置段结论（真字节：跳数清零＋系数初始化恒执行；位旗由双门决定；跳链核
/// 两支都调·差异只 bit20 置/清）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainLightningPlan {
    /// bit19＝双谓词门（pred1 非零且 pred2 零→置·否则清；站 `0x6f4ac333`/`0x6f4ac33c`）。
    pub bit19_set: bool,
    /// bit20＝`[target+0xec]>0` 门（置/清；站 `0x6f4ac34c`/`0x6f4ac365`）。
    pub bit20_set: bool,
    /// 跳链核必调（两支单走一站）。
    pub core_called: bool,
}

/// AOcl 体位旗门（`pred1`/`pred2`＝`effect_body::FN_PRED1`/`FN_PRED2` 显式输入·`target_ec`＝
/// `[target+0xec]` 值）。
pub fn chain_lightning_plan(
    pred1_nonzero: bool,
    pred2_zero: bool,
    target_ec: i32,
) -> ChainLightningPlan {
    ChainLightningPlan {
        bit19_set: pred1_nonzero && pred2_zero,
        bit20_set: target_ec > 0,
        core_called: true,
    }
}

// ==== AEbl 闪烁体（S 站序）====

/// AEbl 前置体（站 `0x6f4abebc`；新登记面）。
pub const FN_PREBLINK: u32 = 0x6F67_15A0;
/// 目标点槽偏移（`[abil+0xf8]`＝x、`[abil+0x100]`＝y·点目标两 dword）。
pub const BLINK_POINT_X_OFF: u32 = 0xF8;
/// y 槽偏移。
pub const BLINK_POINT_Y_OFF: u32 = 0x100;
/// owner 瞬移虚槽（`call dword ptr [edx + 0x180]` 站 `0x6f4abedc`；大栈参十参）。
pub const TELEPORT_SLOT: u32 = 0x180;
/// `[owner+0x20]` bit23（`or/and ..., 0x800000`·瞬移窗置/清·Q3 表对上）。
pub const BLINK_BIT23: u32 = 0x80_0000;
/// 瞬移后刷新体一（站 `0x6f4abeef`；栈参 `(-1, -1)`）。
pub const FN_REFRESH_38E0: u32 = 0x6F63_38E0;
/// 瞬移后刷新体二（站 `0f6f4abefd`；Q3 表「刷新视野与脱选」承载）。
pub const FN_REFRESH_3980: u32 = 0x6F63_3980;

/// `vt+0x180` 瞬移十参形态（真字节 push 序反排）：`(a1=&x, a2=&y, a3=1, a4=1, a5=采样高,
/// a6=0, a7=0, a8=0, a9=-1, a10=0)`；`a5`＝`terrain_sample::FN_TERRAIN_HEIGHT_SAMPLE` 返回值（站
/// `0x6f4abea3`·[`super::terrain_sample`] join）。
pub const TELEPORT_STACK_SHAPE: [i32; 10] = [0, 0, 1, 1, 0, 0, 0, 0, -1, 0];

/// AEbl 体瞬移栈参形态校验（第 3/4 参恒 1、第 9 参 -1、其余 0——`a5` 采样高显式注入）。
pub fn teleport_stack_args(sampled_height: i32) -> [i32; 10] {
    let mut args = TELEPORT_STACK_SHAPE;
    args[4] = sampled_height;
    args
}

// ==== AHwe/AOsf 召唤双体（S 站序）====

/// 单位类型取值虚槽（AHwe：`call [abil→vt+0x3e8]` 站 `0x6f56f47d`；Q3 表对上）。
pub const UNIT_TYPE_SLOT_HWE: u32 = 0x3E8;
/// AHwe 单位类型核（0x6f3fad70 的 AHwe 侧同锚；AOsf 直接调本体站 `0x6f4efa94`）。
pub const FN_UNIT_TYPE_DEF: u32 = 0x6F3F_AD70;
/// Dur 取值体（E-0169 增补十同锚；站 `0x6f56f491`/`0x6f4efaa5`）。
pub const FN_GET_DUR: u32 = 0x6F3F_78B0;
/// HeroDur 取值体（E-0310 已档引用；站 `0x6f4ac066`/`0x6f612fb5`）。
pub const FN_GET_HERO_DUR: u32 = 0x6F3F_7E30;
/// Dur 附加槽偏移（`[abil+0x9c]`；与弹道核晕眩源同槽·软加成 `Dur+[+0x9c]`）。
pub const DUR_EXTRA_OFF: u32 = 0x9C;
/// 软浮点加 `0x6f0529d0`（[`crate::math::softfloat::soft_add`] 同锚；站
/// `0x6f56f4ae`/`0x6f4efac2`/`0x6f4ac08e`/`0x6f612fdd`＝四体共用）。
pub const FN_SOFT_ADD: u32 = 0x6F05_29D0;
/// f32→i32 向零截断（[`crate::math::softfloat::soft_f32_to_i32`] 同锚）。
pub const FN_SOFT_F32_TO_I32: u32 = 0x6F05_2F30;
/// owner 放置虚槽（`call [owner→vt+0xec]`·站 `0x6f56f517`/`0x6f4efb44`）。
pub const OWNER_PLACE_SLOT: u32 = 0xEC;
/// 单位创建核（站 `0x6f56f522`/`0x6f4efb50`；`(ecx=unit_id, edx=owner, 栈=放置返回值)`）。
pub const FN_UNIT_CREATE: u32 = 0x6F5E_3740;
/// owner 侧登记核（站 `0x6f56f539`/`0x6f4efb67`）。
pub const FN_OWNER_REGISTER: u32 = 0x6F5E_3730;
/// 限时生命虚槽（`call [abil→vt+0x3e4]`·站 `0x6f56f547`/`0x6f4efb7a`）。
pub const TIMED_LIFE_SLOT: u32 = 0x3E4;
/// 收尾核（站 `0x6f56f550`/`0x6f4efb83`）。
pub const FN_SUMMON_FINALIZE: u32 = 0x6F65_D980;
/// AHwe 能力侧挂接核（站 `0x6f56f530`）。
pub const FN_ATTACH_HWE: u32 = 0x6F41_9C90;
/// AOsf 能力侧挂接核（站 `0x6f4efb5e`·**与 AHwe 差一位对拍**：0x6f417f20 vs 0x6f419c90）。
pub const FN_ATTACH_OSF: u32 = 0x6F41_7F20;
/// AOsf 记录准备核（站 `0x6f4efaf2`/Ablo 站 `0x6f4ac0a1` 共用；`ecx=&局部记录`·
/// 栈 `(abil, 0)`——AOsf `vt+0x3e4` 第 2 参＝&记录（AHwe 无·**参差一位对拍**））。
pub const FN_RECORD_PREP: u32 = 0x6F3C_DC00;
/// 召唤动画 A（限时生命==0.0f 支；`mov eax, 0x502`）。
pub const SUMMON_ANIM_A: u32 = 0x502;
/// 召唤动画 B（`!=0` 支；`mov edx, 2`）。
pub const SUMMON_ANIM_B: u32 = 2;

/// 召唤动画等值惯式（AHwe/AOsf 同款：`ucomiss [0x6fbb81d4](0.0f BSS)`＋`lahf`/
/// `test ah,0x44`/`jnp`＋`cmovne eax, edx(2)`——限时生命==0.0f → `0x502`，否则 `2`）。
pub fn summon_anim_pick(timed_life_eq_zero: bool) -> u32 {
    if timed_life_eq_zero {
        SUMMON_ANIM_A
    } else {
        SUMMON_ANIM_B
    }
}

// ==== 'BOsf' 取值器（勘正候选②消费）====

/// 'BOsf' fourCC 位型（`mov eax, 0x424f7366`）。
pub const BOSF_FOURCC_BITS: u32 = 0x424F_7366;
/// AOsf 清旧狼执行核（站 `0x6f4efa7a`；`(ecx='BOsf', edx=0x6f509560 函数指针, 栈=(abil, 0))`
/// ——清除语义在调用侧·勘正候选②：`0x6f4f7de0` 本体系常量取值器非清除体）。
pub const FN_CLEAR_OLD: u32 = 0x6F02_F230;
/// 清除回调函数指针（站 `0x6f4efa73`；落 `.text`＝函数指针非数据·Q15 钉）。
pub const CLEAR_OLD_FN: u32 = 0x6F50_9560;

// ==== Ablo 嗜血体＋通用施加原语（S 站序）====

/// 缩放取值虚槽（`call [abil→vt+0x2b8]` 站 `0x6f4ac04d`；Q3 表对上）。
pub const SCALE_SLOT: u32 = 0x2B8;
/// IsHero 核（站 `0x6f4ac056`/`0x6f612fa5`；E-0310 V37–V38 已档引用）。
pub const FN_IS_HERO: u32 = 0x6F5E_38F0;
/// Ablo 七参施加站（`call 0x6f49c530` 站 `0x6f4ac0cb`）。
pub const APPLY_SITE: u32 = 0x6F4A_C0CB;
/// 施加原语 ID 工厂（站 `0x6f49c541`；参 `(ecx=target, edx=&record, 栈=(0, 0, 1, 1))`）。
pub const FN_ID_FACTORY_BLO: u32 = 0x6F4B_8CC0;
/// 施加原语新造核（站 `0x6f49c56d`）。
pub const FN_ABILITY_NEW: u32 = 0x6F48_2D50;
/// 施加原语注册核（站 `0x6f49c59c`；`(ecx=target, 栈=新能力)`）。
pub const FN_REGISTER_ABILITY: u32 = 0x6F46_E090;
/// 既有路径虚槽（`call [abil→vt+0x358]` 站 `0x6f49c560`；栈参 `(a1=&record, a2=[ebp+8],
/// a3=[ebp+0x10], a4=[ebp+0x14])`＝**缺第 2 栈参 [ebp+0xc]**）。
pub const APPLY_EXISTING_SLOT: u32 = 0x358;
/// 新造路径虚槽（`call [new→vt+0x35c]` 站 `0x6f49c593`；栈参 `(a1=target, a2..a6=[ebp+8..0x18]
/// 六栈参全传)`）。
pub const APPLY_NEW_SLOT: u32 = 0x35C;
/// 新造首调虚槽（`call [new→vt+0x324]` 站 `0x6f49c579`；栈参 `(&record)`）。
pub const APPLY_NEW_STAGE1_SLOT: u32 = 0x324;

/// 施加原语两臂（真字节：既有/新造栈参形不同——既有缺 `a2`、新造全传）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyPrimitivePath {
    /// 既有：`vt+0x358(abil, &record, a1, a3, a4)`。
    Existing,
    /// 新造：`0x6f482d50` → `vt+0x324(new, &record)` → `vt+0x35c(new, target, a1..a5)` →
    /// `0x6f46e090(target, new)`。
    New,
}

/// 施加原语路由（FindAbility 显式输入）。
pub fn ablo_apply_path(has_existing: bool) -> ApplyPrimitivePath {
    if has_existing {
        ApplyPrimitivePath::Existing
    } else {
        ApplyPrimitivePath::New
    }
}

// ==== Aply 政变体（S 站序）====

/// 幻象位（`test [target+0x5c], 0x40000000` 站 `0x6f612f5f`·bit30·Q3 表对上）。
pub const ILLUSION_BIT30: u32 = 0x4000_0000;
/// 瞬杀虚槽（`call [target→vt+0x124]` 站 `0x6f612f6f`；栈参 `(0x6fbb81d4 BSS=0.0f)`·
/// Q3 表「vt+0x124(0.0f) 瞬杀」承载）。
pub const KILL_SLOT: u32 = 0x124;
/// Aply 前置提取核（站 `0x6f612f88`；栈参 `(&out, 1, -1, 0)`）。
pub const FN_PREPOLY: u32 = 0x6F66_9BE0;
/// 三出参提取核（站 `0x6f612f9b`；`(ecx=abil, 栈=(&a, &b, &c))`）。
pub const FN_TRIEXTRACT: u32 = 0x6F41_7E80;
/// 时长查取核（站 `0x6f612ff3`；`(ecx=abil, a1=def, a2=[target+0x1fc])`）。
pub const FN_DURATION_LOOKUP: u32 = 0x6F62_6670;
/// target 时长源槽偏移（`push dword ptr [edi+0x1fc]`）。
pub const POLY_TARGET_SRC_OFF: u32 = 0x1FC;
/// 变形前置核（站 `0x6f613003`；`(ecx=abil, a1=&out, a2=def)`）。
pub const FN_PRETRANSFORM: u32 = 0x6F3F_6DD0;
/// 变形虚槽（`call [abil→vt+0x43c]` 站 `0x6f613016`；栈参 `(a1=target, a2=&时长,
/// a3=时长查取返回值, a4=&变形前置出参)`·Q3 表对上）。
pub const TRANSFORM_SLOT: u32 = 0x43C;

/// Aply 两臂（真字节：bit30 命中＝瞬杀早退·否则变形链）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolymorphOutcome {
    /// 幻象目标：`vt+0x124(0.0f)` 瞬杀早退（站 `0x6f612f6f`）。
    InstantKill,
    /// 非幻象：三出参提取→时长两路→变形 `vt+0x43c` 四参（站 `0x6f613016`）。
    Transform,
}

/// Aply 分支（`target_flags_5c`＝`[target+0x5c]` 位域）。
pub fn polymorph_outcome(target_flags_5c: u32) -> PolymorphOutcome {
    if target_flags_5c & ILLUSION_BIT30 != 0 {
        PolymorphOutcome::InstantKill
    } else {
        PolymorphOutcome::Transform
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_runtime::spell::effect::aoe_scan::{BSS_ZERO_F, FN_GET_AREA, FN_GET_DATA_A};
    use crate::world_runtime::spell::effect::effect_body::{FN_GET_DATA_B, FN_PRED1, FN_PRED2};
    use crate::world_runtime::spell::effect::terrain_sample::FN_TERRAIN_HEIGHT_SAMPLE;

    #[test]
    fn chain_lightning_gates_match_body_transcript() {
        // 双谓词门：pred1 非零且 pred2 零 → or bit19（站 0x6f4ac333）。
        assert!(chain_lightning_plan(true, true, 0).bit19_set);
        // pred1 零 → and 清（站 0x6f4ac33c）。
        assert!(!chain_lightning_plan(false, true, 0).bit19_set);
        // pred2 非零 → 落清支。
        assert!(!chain_lightning_plan(true, false, 0).bit19_set);
        // [target+0xec]>0 → or bit20（站 0x6f4ac34c）；≤0 → and 清（站 0x6f4ac365）。
        assert!(chain_lightning_plan(true, true, 1).bit20_set);
        assert!(!chain_lightning_plan(true, true, 0).bit20_set);
        assert!(!chain_lightning_plan(true, true, -1).bit20_set);
        // 两支都调跳链核。
        for plan in [
            chain_lightning_plan(true, true, 1),
            chain_lightning_plan(false, false, -1),
        ] {
            assert!(plan.core_called);
        }
        assert_eq!(JUMP_CORE_SITES, [0x6F4A_C359, 0x6F4A_C372]);
        assert_eq!(CHAIN_BIT19, 0x8_0000);
        assert_eq!(CHAIN_BIT20, 0x10_0000);
    }

    #[test]
    fn teleport_stack_shape_matches_body_transcript() {
        // 十参形态 (a1=&x, a2=&y, 1, 1, h, 0, 0, 0, -1, 0)。
        assert_eq!(teleport_stack_args(7), [0, 0, 1, 1, 7, 0, 0, 0, -1, 0]);
        assert_eq!(teleport_stack_args(0), TELEPORT_STACK_SHAPE);
    }

    #[test]
    fn summon_anim_idiom_and_off_by_one_pair() {
        // ucomiss 等值惯式：限时生命==0.0f → 0x502；!=0 → 2。
        assert_eq!(summon_anim_pick(true), SUMMON_ANIM_A);
        assert_eq!(summon_anim_pick(false), SUMMON_ANIM_B);
        assert_eq!(SUMMON_ANIM_A, 0x502);
        assert_eq!(SUMMON_ANIM_B, 2);
        // 能力侧挂接核差一位对拍（AHwe 0x6f419c90 vs AOsf 0x6f417f20）。
        assert_ne!(FN_ATTACH_HWE, FN_ATTACH_OSF);
        assert_eq!(FN_ATTACH_HWE, 0x6F41_9C90);
        assert_eq!(FN_ATTACH_OSF, 0x6F41_7F20);
        // 'BOsf' 取值器位型（6B：b8 66 73 4f 42 c3）。
        assert_eq!(BOSF_FOURCC_BITS, 0x424F_7366);
    }

    #[test]
    fn apply_primitive_paths_match_body_transcript() {
        // FindAbility 命中 → 既有（缺 a2）；未命中 → 新造（全传）。
        assert_eq!(ablo_apply_path(true), ApplyPrimitivePath::Existing);
        assert_eq!(ablo_apply_path(false), ApplyPrimitivePath::New);
        // 槽位与第六批 BUFF_APPLY_MATRIX Ablo 行对合。
        assert_eq!(APPLY_EXISTING_SLOT, 0x358);
        assert_eq!(APPLY_NEW_SLOT, 0x35C);
        assert_eq!(APPLY_NEW_STAGE1_SLOT, 0x324);
        let matrix = super::super::flag_getters::BUFF_APPLY_MATRIX;
        assert_eq!(
            matrix[3],
            (
                "Ablo",
                FN_ID_FACTORY_BLO,
                0x358,
                FN_ABILITY_NEW,
                0x35C,
                FN_REGISTER_ABILITY
            )
        );
    }

    #[test]
    fn polymorph_branch_matches_body_transcript() {
        // bit30 幻象 → 瞬杀早退（站 0x6f612f6f）。
        assert_eq!(
            polymorph_outcome(0x4000_0000),
            PolymorphOutcome::InstantKill
        );
        assert_eq!(
            polymorph_outcome(0x4001_0000),
            PolymorphOutcome::InstantKill
        );
        // 非幻象 → 变形链。
        assert_eq!(polymorph_outcome(0), PolymorphOutcome::Transform);
        assert_eq!(polymorph_outcome(0x100), PolymorphOutcome::Transform);
        // 位/槽常量 join。
        assert_eq!(ILLUSION_BIT30, 0x4000_0000);
        assert_eq!(KILL_SLOT, 0x124);
        assert_eq!(TRANSFORM_SLOT, 0x43C);
    }

    #[test]
    fn extent_ends_match_probe_bodies() {
        // 八体 extent 尾（探针源 BODIES 机械值）。
        assert_eq!(EXTENT_ENDS.len(), 8);
        assert_eq!(FN_CHAIN_LIGHTNING, 0x6F4A_C2E0);
        assert_eq!(FN_BLINK, 0x6F4A_BE80);
        assert_eq!(FN_SUMMON_WATER, 0x6F56_F460);
        assert_eq!(FN_SUMMON_FIRE, 0x6F4E_FA60);
        assert_eq!(FN_BLOODLUST, 0x6F4A_C020);
        assert_eq!(FN_POLYMORPH, 0x6F61_2F50);
        assert_eq!(FN_BOSF_FOURCC, 0x6F4F_7DE0);
        assert_eq!(FN_APPLY_PRIMITIVE, 0x6F49_C530);
    }

    #[test]
    fn shared_primitives_join_existing_modules() {
        // 查库 join 断言（跨子模块复用单源·不重证）。
        assert_eq!(
            FN_TERRAIN_HEIGHT_SAMPLE, 0x6F63_4B40,
            "AEbl 站 0x6f4abea3 所引核"
        );
        assert_eq!(FN_PRED1, 0x6F66_E870);
        assert_eq!(FN_PRED2, 0x6F67_C450);
        assert_eq!(FN_GET_DATA_B, 0x6F3F_7470, "AOsf DataB 召唤数");
        assert_eq!(FN_GET_DATA_A, 0x6F3F_7410, "AHwe DataA 召唤数");
        assert_eq!(FN_GET_AREA, 0x6F3F_6920);
        assert_eq!(BSS_ZERO_F, 0x6FBB_81D4, "召唤/瞬杀 0.0f BSS");
        assert_eq!(FN_SOFT_ADD, 0x6F05_29D0, "Dur+[+0x9c] 软加·四体共用");
        assert_eq!(DUR_EXTRA_OFF, 0x9C);
    }
}
