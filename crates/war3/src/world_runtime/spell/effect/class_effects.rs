//! U-S20 第七批＋第八批：增补七 G1 余量六类效果体（AOcl/AEbl/AHwe/AOsf/Ablo/Aply）＋
//! 两核关键形态＋沿留四体全转录承载（转录级闭合，E-0310 增补七）。
//!
//! **定位**：`CAbilityChainLightning`/`CAbilityBlink`/`CAbilityWaterElemental`/
//! `CAbilityFireElemental`/`CAbilityBloodlust`/`CAbilityPolymorph` 六类 `vt+0x424`/
//! `vt+0x418`/`vt+0x3c0` 效果体（BATTLE-TAIL442-EV·battle 台账 R442 12 体转录的消费
//! 落码），＋`0x6f49c530` 通用 GetOrAdd 能力施加原语（Ablo 行同形，[`BUFF_APPLY_MATRIX`]
//! 于 [`super::flag_getters`]）与 `0x6f4f7de0` 'BOsf' fourCC 取值器。**第八批（R450·
//! DOTA-SPECEFF8-W）**＝沿留四体全转录承载：AOsh/AUcs 直线波核 `0x6f4efba0`（1060B·
//! 五列取值序＋旗字变换＋双 comiss/cmovbe 选择链＋12 栈参 getter＋5 栈参挂 Buff 尾）、
//! 两壳 `0x6f4eda00/0x6f4edac0`（固定参转发/目标点提取转发）、跳链核 `0x6f4c4d00`
//! （659B·跳槽记录补丁＋'lga+' 缺省键解析＋计数自增＋'Misc' 门＋BSS 对选择＋0.25f＋
//! 尾 8 参目标分派）。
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
//! **显式未决**：`0x6f3ea000`（AOcl 前置）/`0x6f6715a0`（AEbl 前置）/`0x6f669be0`/
//! `0x6f417e80`/`0x6f626670`/`0x6f3f6dd0`/`0x6f4b8cc0`/`0x6f482d50`/`0x6f5e3740`/
//! `0x6f5e3730`/`0x6f419c90`/`0x6f417f20`/`0x6f3cdc00`/`0x6f65d980`/`0x6f3fad70` 等第七批
//! 新登记面体级；`0x6f6f02f230` 清除核深链；第八批新登记面（波核/跳链核 callee：
//! `0x6f3f6cc0`/`0x6f3f6c10`/`0x6f10c3c0`/`0x6f76d960`/`0x6f6320b0`/`0x6f03b720`/
//! `0x6f1b9690`/`0x6f3fa4a0`/`0x6f3244a0`/`0x6f4a79b0`）体级；波核外两站
//! `0x6f4eda61/0x6f4edab1` 归属体（邻体 `0x6f4eda20..0x6f4edac0`）；跳链核外站
//! `0x6f4c5474`（邻体 `0x6f4c53e0` AOcl 跳链回调·R442 沿留③）；AOsh/AUcs `vt+0x430`
//! 槽值体 `0x6f4ebaf0/0x6f4a9210` 体级（增补八沿留⑤）；双 comiss 选择链业务语义
//! （转录级选择语义承载）；BSS 运行期值与全链执行向量（运行期他机）；`0x6f4f7de0`
//! 8 站宽复用（Q13）语义。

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

// ==== 直线波核＋AOsh/AUcs 两壳（第八批·E-0310 增补七转录消费·S 站序）====

/// AOsh/AUcs 直线波核（`[0x6f4efba0,0x6f4effc4)` 1060B/326 条·`ret 0xc`＝3 栈参）。
pub const FN_WAVE_CORE: u32 = 0x6F4E_FBA0;
/// AOsh/AUcs 固定参转发薄壳（`vt+0x418`·`[0x6f4eda00,0x6f4eda14)` 20B/8 条·`ret 8`）。
pub const FN_SHELL_FIXED: u32 = 0x6F4E_DA00;
/// AOsh/AUcs 目标点版薄壳（`vt+0x424`·`[0x6f4edac0,0x6f4edb10)` 80B/34 条·`ret 4`）。
pub const FN_SHELL_POINT: u32 = 0x6F4E_DAC0;

/// 第八批四体 extent 尾（开区间；`FN_JUMP_CORE` 复用第七批常量·BATCH8 第四行）。
pub const BATCH8_EXTENTS: [(u32, u32); 4] = [
    (FN_WAVE_CORE, 0x6F4E_FFC4),
    (FN_SHELL_FIXED, 0x6F4E_DA14),
    (FN_SHELL_POINT, 0x6F4E_DB10),
    (FN_JUMP_CORE, 0x6F4C_4F93),
];

/// 波核 SEH scope（`push 0x6f902f9e`）；cookie 槽＝[`super::effect_body::CORE_COOKIE_SLOT`]
/// join（`0x6fb6a774`·弹道核同款）。
pub const WAVE_SEH_SCOPE: u32 = 0x6F90_2F9E;
/// widget 位置提供者虚槽（`call [vt+0xb8]`：薄壳目标站 `0x6f4edad9`／波核 owner 站
/// `0x6f4efbe3` 同槽；后随 [`FN_POSITION_EXTRACT`]）。
pub const WIDGET_POS_SLOT: u32 = 0xB8;
/// 位置提取核（薄壳站 `0x6f4edae1`／波核站 `0x6f4efbeb`；12B 栈产物）。
pub const FN_POSITION_EXTRACT: u32 = 0x6F03_B720;
/// DataC 取值体（E-0309 三列取值体族第三列·波核站 `0x6f4efc0b`／跳链核站 `0x6f4c4d5d`）。
pub const FN_GET_DATA_C: u32 = 0x6F3F_74D0;
/// DataD 取值体（E-0309 第四列·**三列取值体族第四列首站**＝波核站 `0x6f4eff20`·增补七）。
pub const FN_GET_DATA_D: u32 = 0x6F3F_7530;
/// 波核五列取值序（真字节站序：前两列在位置段、后三列在 origin 拷贝与旗字变换之后；
/// 各站 `(ecx=abil, 栈=(等级=[abil+0x50], &out))`）。
pub const WAVE_FETCH_ORDER: [(&'static str, u32, u32); 5] = [
    ("DataC", FN_GET_DATA_C, 0x6F4E_FC0B),
    ("Area", super::aoe_scan::FN_GET_AREA, 0x6F4E_FC19),
    ("DataB", super::effect_body::FN_GET_DATA_B, 0x6F4E_FF04),
    ("DataA", super::aoe_scan::FN_GET_DATA_A, 0x6F4E_FF12),
    ("DataD", FN_GET_DATA_D, 0x6F4E_FF20),
];
/// 波核等级参源槽（`push dword ptr [edi+0x50]`·五列取值共用）。
pub const WAVE_LEVEL_OFF: u32 = 0x50;
/// 波核 BSS 参槽（`mov edx, 0x6fbe8c14` 站 `0x6f4efc74`；无文件初值＝运行期·Q15 钉）。
pub const WAVE_BSS_8C14: u32 = 0x6FBE_8C14;
/// 软减核（站 `0x6f4efc28/0x6f4efc39` 波核×2／`0x6f4c4d6e` 跳链核；命名沿
/// `attack_gate_hosts` 先例·E-0250 软浮点群转录级）。
pub const FN_SOFT_SUB: u32 = 0x6F05_28B0;
/// int→float 惯式源（`movd xmm0, [0x6fa4a5d4]`＋`cvtdq2ps` 站 `0x6f4efe00/0x6f4efe0e`；
/// 位型＝增补六登记值·弹道核/AUdc/波核三体共用）。
pub const WAVE_INT2F_ADDR: u32 = 0x6FA4_A5D4;
/// [`WAVE_INT2F_ADDR`] 位值（`cvtdq2ps` 后＝-99999.0f·机械换算非手抄）。
pub const WAVE_INT2F_BITS: u32 = 0xFFFE_7961;
/// 波核旗字源槽（`mov eax, [edi+0x4c]`）。
pub const WAVE_FLAG_WORD_OFF: u32 = 0x4C;
/// 旗字保留掩码（`and eax, 0xffff0fff` 站 `0x6f4efedc`＝清 0x?000 段）。
pub const WAVE_FLAG_KEEP_MASK: u32 = 0xFFFF_0FFF;
/// 旗字置位段（`or eax, 0x10000` 站 `0x6f4efee1`）。
pub const WAVE_FLAG_SET_BITS: u32 = 0x1_0000;
/// 枚举尾核一（站 `0x6f4efe9c`；`(ecx=abil, 栈=(0, &origin, 0, 0))`·新登记面）。
pub const WAVE_ENUM_TAIL_6CC0: u32 = 0x6F3F_6CC0;
/// 枚举尾核二（站 `0x6f4eff3e`；`(ecx=abil, 栈=(float 结果, 0))`·返值进 getter 第 12 参）。
pub const WAVE_ENUM_TAIL_6C10: u32 = 0x6F3F_6C10;
/// 目标虚槽（`call [eax+0x2d0]` 站 `0x6f4eff48`；返值进 getter 第 11 参）。
pub const TARGET_VT2D0_SLOT: u32 = 0x2D0;
/// 位置发射核（双站 `0x6f4efdf8/0x6f4efec0`；`(ecx=-1, edx=0, a1, a2, a3=1)`·`sub esp,8`
/// 两浮点栈参＋前置 `push 1`·x87 `fstp` 落架构对象）。
pub const FN_POS_EMIT_6320B0: u32 = 0x6F63_20B0;
/// 距离杂项核（站 `0x6f4efd78`；`(ecx=&[ebp-0x58], edx=0)`·新登记面）。
pub const FN_DIST_MISC_76D960: u32 = 0x6F76_D960;
/// 紧缩核（双站 `0x6f4efc92/0x6f4efd50`·新登记面）。
pub const FN_COMPACT_10C3C0: u32 = 0x6F10_C3C0;
/// 波核栈对象 init 域（`(ebp 相对偏移, 值)` 六站；vt＝[`super::effect_body::STACKOBJ_VTABLE`]
/// join（弹道核/AUdc 同款）·ctor＝[`super::effect_body::FN_STACKOBJ_CTOR`]（`push 0` 站
/// `0x6f4efe83`）·dtor＝[`super::effect_body::FN_STACKOBJ_DTOR`]（站 `0x6f4effab`））。
pub const WAVE_ARCH_INIT: [(i32, u32); 6] = [
    (-0xD0, 0),
    (-0xC4, 1),
    (-0xC0, 0),
    (-0xB8, super::effect_body::STACKOBJ_VTABLE),
    (-0xB4, 0),
    (-0xB0, 0),
];
/// 波核 SEH 状态字演进（`[ebp-4]`：dword 0 站 `0x6f4efe60`→byte 1 站 `0x6f4efe7f`→
/// dword 2 站 `0x6f4efe92`→dword -1 站 `0x6f4effa4`）。
pub const WAVE_SEH_STATE: [i32; 4] = [0, 1, 2, -1];
/// 波核 `vt+0x42c` getter 调用站（`0x6f4eff77`）与**12 栈参**序
/// （a1=&origin[ebp-0xe4]·a2=&mins[ebp-0x74]·a3=&datac[ebp-0x34]·a4=[ebp+0x10]·a5=旗字
/// [ebp+8]·a6=owner·a7=&area[ebp-0x20]·a8=&datad[ebp-0x64]·a9=&dataa[ebp-0x68]·
/// a10=&datab[ebp-0x60]·a11=`[vt+0x2d0]` 返值·a12=`0x6f3f6c10` 返值；站序 `0x6f4eff43..76`）。
pub const WAVE_GETTER_STACK_ARGS: usize = 12;
/// getter 第 1 参 out（`&origin`）帧偏移（站 `0x6f4eff70`）。
pub const WAVE_GETTER_A1_ORIGIN_EBP: i32 = -0xE4;
/// getter 第 2 参 out（`&mins` 双浮点）帧偏移（站 `0x6f4eff6c`）。
pub const WAVE_GETTER_A2_MINS_EBP: i32 = -0x74;
/// getter 第 3 参 out（`&datac`）帧偏移（站 `0x6f4eff65`）。
pub const WAVE_GETTER_A3_DATAC_EBP: i32 = -0x34;
/// 波核 `vt+0x430` 挂 Buff 调用站（`0x6f4eff98`）与 **5 栈参**帧偏移序
/// （a1=&[ebp-0x2c]·a2=&[ebp-0x1c]·a3=&[ebp-0x34]·a4=&[ebp-0x98]·a5=&[ebp-0x20]；
/// AOsh/AUcs 槽值 `0x6f4ebaf0`/`0x6f4a9210`＝`flag_getters::VT430_SLOT_TABLE` join·
/// 体级留沿留）。
pub const WAVE_BUFF_STACK_EBP: [i32; 5] = [-0x2C, -0x1C, -0x34, -0x98, -0x20];
/// 波核 caller 普查恰 4 站（Q13·前两站落本批两壳体内·后两站落未转录邻体
/// `0x6f4eda20..0x6f4edac0`＝沿留）。
pub const WAVE_CALLER_SITES: [u32; 4] = [0x6F4E_DA0B, 0x6F4E_DA61, 0x6F4E_DAB1, 0x6F4E_DB03];
/// 两壳 vtable 槽站（Q14·`(槽址, 槽值)`：AOsh/AUcs `vt+0x418`＝固定转发、`vt+0x424`＝
/// 目标点版）。
pub const SHELL_VT_SITES: [(u32, u32); 4] = [
    (0x6F9D_CA28, FN_SHELL_FIXED),
    (0x6F9C_5AB0, FN_SHELL_FIXED),
    (0x6F9D_CA34, FN_SHELL_POINT),
    (0x6F9C_5ABC, FN_SHELL_POINT),
];

/// 薄壳固定参转发（站序 `0x6f4eda03 push 0`→`0x6f4eda05/08 push a2/a1`→`0x6f4eda0b call
/// 波核`）：第 3 参恒 0、a1/a2 原样。
pub fn shell_fixed_forward(a1: i32, a2: i32) -> (i32, i32, i32) {
    (a1, a2, 0)
}

/// 薄壳目标点版两臂（站序：null 守卫 `0x6f4edacd/cf`→目标 `[vt+0xb8]`→
/// [`FN_POSITION_EXTRACT`]→12B 拷贝三站 `(-0x18→-0xc/-0x14→-0x8/-0x10→-0x4)`→
/// 波核 `(=&[ebp-0xc],=&[ebp-8],目标)`）：`target==0`→终局（epilogue `0x6f4edb08`·零波核）；
/// 否则 `a1`＝12B 全量视图 `[v0,v1,v2]`、`a2`＝尾 8B 视图 `[v1,v2]`。
pub fn shell_point_forward(target: i32, extracted: [i32; 3]) -> Option<([i32; 3], [i32; 2], i32)> {
    if target == 0 {
        None
    } else {
        Some((
            [extracted[0], extracted[1], extracted[2]],
            [extracted[1], extracted[2]],
            target,
        ))
    }
}

/// 波核旗字变换（站序 `0x6f4efedc and`→`0x6f4efee1 or`→**复用写回 a1 槽 [ebp+8]**·
/// 站 `0x6f4efee6`：向量段早段已消费 a1 后原槽转旗字存储）。
pub fn wave_flag_word(level_flags_4c: u32) -> u32 {
    (level_flags_4c & WAVE_FLAG_KEEP_MASK) | WAVE_FLAG_SET_BITS
}

/// `comiss`＋`cmovbe` 选择原语（真字节惯式·两支均取值）：`lhs <= rhs`（含相等；无序
/// 时 comiss ZF=CF=PF=1 → cmovbe 取 taken 支·Rust `<=` 在 NaN 为 false——模型只承载
/// 有限值域，NaN 行为注记不入模型）→ `taken`，否则 `fallthrough`。
fn sel_cmovbe(lhs: f32, rhs: f32, taken: f32, fallthrough: f32) -> f32 {
    if lhs <= rhs {
        taken
    } else {
        fallthrough
    }
}

/// 波核双选择链（站序·转录级选择语义——**不做 min/max 业务断言**）：
/// 链一＝`sel([ebp-0x4c],[ebp-0x14])→sel(·,[ebp-0x54])`（站 `0x6f4efd85/8e`＋
/// `0x6f4efda1/aa`）；链二＝`sel([ebp-0x50],[ebp-0x10])→sel(·,[ebp-0x58])`（站
/// `0x6f4efdb0/bc`＋`0x6f4efdcf/d3`）。入参序＝`[cand1, init, cand2]`（帧槽名随注）。
pub fn wave_select_pair(a: [f32; 3], b: [f32; 3]) -> (f32, f32) {
    let m1 = sel_cmovbe(a[0], a[1], a[0], a[1]);
    let m1 = sel_cmovbe(m1, a[2], a[2], m1);
    let m2 = sel_cmovbe(b[0], b[1], b[0], b[1]);
    let m2 = sel_cmovbe(m2, b[2], b[2], m2);
    (m1, m2)
}

// ==== 跳链核（第八批·全转录承载·S 站序）====

/// 跳链核 SEH scope（`push 0x6f8ff1c8`）；cookie 槽同 [`super::effect_body::CORE_COOKIE_SLOT`]。
pub const JUMP_SEH_SCOPE: u32 = 0x6F8F_F1C8;
/// 跳链核 SEH 状态字演进（`[ebp-4]`：dword 0 站 `0x6f4c4e21`→byte 2 站 `0x6f4c4ef5`→
/// byte 0 站 `0x6f4c4f5c`→dword -1 站 `0x6f4c4f6b`）。
pub const JUMP_SEH_STATE: [i32; 4] = [0, 2, 0, -1];
/// 跳槽步长（`lea eax,[eax+eax*2]; lea edi,[ebx+eax*4]`＝`abil + 12*跳数`；跳数槽＝
/// [`CHAIN_JUMP_COUNT_OFF`] join·容器槽＝[`CHAIN_COEF_CONTAINER_OFF`] join·
/// `call [esi]` 站 `0x6f4c4d91`）。
pub const JUMP_SLOT_STRIDE: u32 = 12;
/// 跳槽记录两域 abil 相对偏移（`[edi+0x134]/[edi+0x138]`；写站 `0x6f4c4dd2/ddb`／缺省
/// -1/-1 站 `0x6f4c4de3/ed`）。
pub const JUMP_SLOT_FIELD_OFFS: [u32; 2] = [0x134, 0x138];
/// 'lga+' 缺省键 fourCC 位型（`cmp dword ptr [x+0xc], 0x2b61676c` 站 `0x6f4c4dba`·
/// 小端字节序 `lga+`·WSIM 域缺省键对 join）。
pub const LGA_PLUS_TAG: u32 = 0x2B61_676C;
/// 'lga+' tag 比较域偏移（`[handle+0xc]`）。
pub const LGA_TAG_CMP_OFF: u32 = 0x0C;
/// 'lga+' 命中记录两域偏移（`[edx+0x14]/[edx+0x18]`·读站 `0x6f4c4dcf/d8`）。
pub const LGA_FIELD_OFFS: [u32; 2] = [0x14, 0x18];
/// 双表句柄体（站 `0x6f4c4daf`；`(ecx=[arg2+0xc], edx=[arg2+0x10])`·BLIGHT-EV5 已档语义
/// 引用不重证）。
pub const FN_DUAL_TABLE_HANDLE: u32 = 0x6F03_7350;
/// 递增引用核（双站 `0x6f4c4e18/0x6f4c4e7c`·新登记面）。
pub const FN_REF_INC_1B9690: u32 = 0x6F1B_9690;
/// 对象门槽（`cmp dword ptr [eax+0x158], 0 / jle` 站 `0x6f4c4e39/40`；与 AUdc 虚无位门
/// `[target+0x158]` 同槽·E-0310 V35 域）。
pub const OBJ_I158_OFF: u32 = 0x158;
/// 目标新建核（站 `0x6f4c4e73`；`(ecx=abil, 栈=(&out[ebp-0x58], arg2, 0))`·新登记面）。
pub const FN_TARGET_NEW_3FA4A0: u32 = 0x6F3F_A4A0;
/// 槽位分配核（站 `0x6f4c4ec9`；`(ecx=[abil+0x34], edx=sete([arg3]==0))`——edx 参为
/// `sete` 产物（站 `0x6f4c4eb1 cmp`→`0x6f4c4ebc sete dl`）；同址他域名
/// `fx_env::effect::Arm6Lightning0x6f3244a0`（域归属留查））。
pub const FN_SLOT_ALLOC_3244A0: u32 = 0x6F32_44A0;
/// 发射核（站 `0x6f4c4ef9`；`(ecx=&out[ebp+0xc], 栈=(0,0,0))`·SEH 状态 byte 2）。
pub const FN_EMIT_4A79B0: u32 = 0x6F4A_79B0;
/// BSS 选择 A（`vt+0x42c` 返 0 支·＝[`CHAIN_COEF_BSS`] join）。
pub const JUMP_BSS_PICK_A: u32 = CHAIN_COEF_BSS;
/// BSS 选择 B（返非 0 支·＝[`super::effect_body::DEATH_COIL_DIVISOR_BSS`] join）。
pub const JUMP_BSS_PICK_B: u32 = super::effect_body::DEATH_COIL_DIVISOR_BSS;
/// 0.25f 常量槽（`mov eax, [0x6fb593d4]` 站 `0x6f4c4f21`；位型 0x3e800000＝Q15 钉）。
pub const JUMP_DOT25_ADDR: u32 = 0x6FB5_93D4;
/// [`JUMP_DOT25_ADDR`] 位值（0.25f）。
pub const JUMP_DOT25_BITS: u32 = 0x3E80_0000;
/// 体内 `vt+0x42c` 取值器双站（`0x6f4c4e9a/0x6f4c4f02`；与 AOcl 侧 [`JUMP_CORE_SITES`]
/// 〔调用站〕分立）。
pub const JUMP_CORE_VT42C_SITES: [u32; 2] = [0x6F4C_4E9A, 0x6F4C_4F02];
/// 尾目标分派虚槽（`call dword ptr [edi+0xa4]` 站 `0x6f4c4f53`·ecx=目标对象·**8 栈参**序
/// `(&[ebp-0x58], owner==arg1旗, abil, [ebp-0x20], &0.25f, &BSS值, owner, [vt+0x348] 返值)`·
/// push 序站 `0x6f4c4f36..52`）。
pub const JUMP_TARGET_DISPATCH_SLOT: u32 = 0xA4;
/// 能力虚槽（`call dword ptr [eax+0x348]` 站 `0x6f4c4f2d`·返值进尾分派第 8 参）。
pub const JUMP_VT348_SLOT: u32 = 0x348;
/// 'Misc' 串键取值（`mov edx, 0x6f951b14` 站 `0x6f4c4e49`＋`0x6f02a4b0` 站 `0x6f4c4e51`；
/// 栈 `('EtherealHealBonus'=0x6f9c934c, 0)`·三常量 join [`super::effect_body`]）。
/// 挂 Buff 门：`vt+0x430` 站 `0x6f4c4e28` 返≠0 且递增对象≠0 且 `[obj+0x158]>0` 才进入。
pub const JUMP_MISC_GATE_SITES: [u32; 4] = [0x6F4C_4E28, 0x6F4C_4E42, 0x6F4C_4E49, 0x6F4C_4E51];
/// 跳链核 caller 普查外站（Q13 恰 3 站＝AOcl 体 [`JUMP_CORE_SITES`] 双站＋本站＝
/// 邻体 `0x6f4c53e0`（AOcl 跳链回调·在库伪码）关联候选＝R442 沿留③原样）。
pub const JUMP_EXTERNAL_SITE: u32 = 0x6F4C_5474;
/// 引用计数释放惯式三站（`dec [obj+4]; jne +1; mov eax,[obj]; call [eax]`＝
/// `0x6f4c4e8d/0x6f4c4f59/0x6f4c4f76`）。
pub const JUMP_REFCOUNT_SITES: [u32; 3] = [0x6F4C_4E8D, 0x6F4C_4F59, 0x6F4C_4F76];

/// 'lga+' 命中三门（站序：`test esi,esi / je` 站 `0x6f4c4da5/07`→`0x6f037350` 句柄
/// `test eax,eax / je` 站 `0x6f4c4db4/16`→tag 比价 `sete/cmovne/je` 站 `0x6f4c4dc1..cd`）。
pub fn jump_lga_hit(arg2_present: bool, handle_nonzero: bool, tag_matches: bool) -> bool {
    arg2_present && handle_nonzero && tag_matches
}

/// 跳槽记录补丁（真字节序：补丁在计数自增**之前**——槽基址用旧值）：
/// 返回 `(域 A abil 偏移, 域 B abil 偏移, 域 A 值, 域 B 值)`；未命中→两域 -1
/// （站 `0x6f4c4de3/ed`）。计数自增站 `[+0x124]=旧值+1`＝`0x6f4c4dfe`（本模型外）。
pub fn jump_slot_patch(jump_count: u32, lga_fields: Option<(i32, i32)>) -> (u32, u32, i32, i32) {
    let base = JUMP_SLOT_STRIDE * jump_count;
    let (fa, fb) = lga_fields.unwrap_or((-1, -1));
    (
        base + JUMP_SLOT_FIELD_OFFS[0],
        base + JUMP_SLOT_FIELD_OFFS[1],
        fa,
        fb,
    )
}

/// 挂 Buff 门（站序 `je 0x6f4c4e6a` 三连＝`0x6f4c4e2e/0x6f4c4e37/0x6f4c4e40`）：
/// 工厂返≠0 ∧ 递增对象≠0 ∧ `[obj+0x158]>0` → 'Misc' 串键取值支。
pub fn jump_misc_gate(factory_ret: i32, ref_obj: i32, obj_i158: i32) -> bool {
    factory_ret != 0 && ref_obj != 0 && obj_i158 > 0
}

/// `vt+0x42c` 返值选择 BSS 对（站序 `0x6f4c4f0d/12`＋`cmove ecx,eax` 站 `0x6f4c4f17`：
/// 返 **0**→`0x6fbb81d8`、非 0→`0x6fbb81dc`；取 `[BSS]` 值后进尾分派第 6 参）。
pub fn jump_bss_pick(getter_ret: i32) -> u32 {
    if getter_ret == 0 {
        JUMP_BSS_PICK_A
    } else {
        JUMP_BSS_PICK_B
    }
}

/// 取负门（站序 `0x6f4c4e9a call [vt+0x42c]`→`0x6f4c4ea0 test`→`0x6f4c4ea7 xor
/// eax,0x80000000`）：getter 返**非 0** 时累加值取负（位级取负非浮点取反）。
pub fn jump_negate_on_flag(getter_ret: i32, value: i32) -> i32 {
    if getter_ret != 0 {
        value ^ (0x8000_0000u32 as i32)
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_runtime::spell::effect::aoe_scan::{BSS_ZERO_F, FN_GET_AREA, FN_GET_DATA_A};
    use crate::world_runtime::spell::effect::effect_body::{
        DEATH_COIL_DIVISOR_BSS, FN_GET_DATA_B, FN_PRED1, FN_PRED2, FN_STACKOBJ_CTOR,
        FN_STACKOBJ_DTOR, FN_STR_KEY_VALUE, KEY_ETHEREAL_HEAL_BONUS, KEY_MISC, STACKOBJ_VTABLE,
    };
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

    #[test]
    fn batch8_extents_and_fetch_order() {
        // 第八批四体 extent 尾（探针 BODIES 机械值；跳链核复用第七批入口常量）。
        assert_eq!(FN_WAVE_CORE, 0x6F4E_FBA0);
        assert_eq!(FN_SHELL_FIXED, 0x6F4E_DA00);
        assert_eq!(FN_SHELL_POINT, 0x6F4E_DAC0);
        assert_eq!(BATCH8_EXTENTS.len(), 4);
        for (entry, end) in BATCH8_EXTENTS {
            assert_eq!(end - entry, {
                let size = match entry {
                    0x6F4E_FBA0 => 1060,
                    0x6F4E_DA00 => 20,
                    0x6F4E_DAC0 => 80,
                    0x6F4C_4D00 => 659,
                    other => panic!("BATCH8 extent 未知入口 {other:#x}"),
                };
                size
            });
        }
        // 五列取值序（站序·站址与取值体 join）。
        let order: Vec<&str> = WAVE_FETCH_ORDER.iter().map(|(n, _, _)| *n).collect();
        assert_eq!(order, ["DataC", "Area", "DataB", "DataA", "DataD"]);
        assert_eq!(WAVE_FETCH_ORDER[0], ("DataC", 0x6F3F_74D0, 0x6F4E_FC0B));
        assert_eq!(WAVE_FETCH_ORDER[1], ("Area", 0x6F3F_6920, 0x6F4E_FC19));
        assert_eq!(WAVE_FETCH_ORDER[2], ("DataB", 0x6F3F_7470, 0x6F4E_FF04));
        assert_eq!(WAVE_FETCH_ORDER[3], ("DataA", 0x6F3F_7410, 0x6F4E_FF12));
        assert_eq!(WAVE_FETCH_ORDER[4], ("DataD", 0x6F3F_7530, 0x6F4E_FF20));
        assert_eq!(FN_GET_DATA_B, 0x6F3F_7470);
        assert_eq!(FN_GET_AREA, 0x6F3F_6920);
        assert_eq!(FN_GET_DATA_A, 0x6F3F_7410);
    }

    #[test]
    fn shell_models_match_body_transcript() {
        // 固定参转发：push 0 先行（第 3 参恒 0）、a1/a2 原样（站 0x6f4eda03/05/08/0b）。
        assert_eq!(shell_fixed_forward(0x11, 0x22), (0x11, 0x22, 0));
        assert_eq!(shell_fixed_forward(-1, -7), (-1, -7, 0));
        // 目标点版：null 守卫（站 0x6f4edacd/cf → epilogue 0x6f4edb08·零波核）。
        assert_eq!(shell_point_forward(0, [10, 20, 30]), None);
        // 非空：a1＝12B 全量 [v0,v1,v2]（拷贝站 -0x18→-0xc/-0x14→-0x8/-0x10→-0x4）、
        // a2＝尾 8B [v1,v2]、a3＝目标（push 序站 0x6f4edaf6..03）。
        assert_eq!(
            shell_point_forward(0x5A, [10, 20, 30]),
            Some(([10, 20, 30], [20, 30], 0x5A))
        );
        // 两壳 vtable 槽站（Q14 AOsh/AUcs 四行）。
        assert_eq!(SHELL_VT_SITES[0], (0x6F9D_CA28, FN_SHELL_FIXED));
        assert_eq!(SHELL_VT_SITES[1], (0x6F9C_5AB0, FN_SHELL_FIXED));
        assert_eq!(SHELL_VT_SITES[2], (0x6F9D_CA34, FN_SHELL_POINT));
        assert_eq!(SHELL_VT_SITES[3], (0x6F9C_5ABC, FN_SHELL_POINT));
        // 波核 caller 普查 4 站（Q13.wave4）。
        assert_eq!(
            WAVE_CALLER_SITES,
            [0x6F4E_DA0B, 0x6F4E_DA61, 0x6F4E_DAB1, 0x6F4E_DB03]
        );
    }

    #[test]
    fn wave_flag_word_and_select_pair_vectors() {
        // 旗字变换（站 0x6f4efedc and 0xffff0fff → 0x6f4efee1 or 0x10000）：
        // 位 12..15 清零＋位 16 置位。
        assert_eq!(wave_flag_word(0x0002_3000), 0x0003_0000);
        assert_eq!(wave_flag_word(0x0000_0000), 0x0001_0000);
        // 全 1 入参：bit16 已置位＝OR 无变化（机械验算）。
        assert_eq!(wave_flag_word(0xFFFF_FFFF), 0xFFFF_0FFF);
        assert_eq!(WAVE_FLAG_KEEP_MASK, 0xFFFF_0FFF);
        assert_eq!(WAVE_FLAG_SET_BITS, 0x1_0000);
        // int→float 惯式（movd 0xfffe7961 + cvtdq2ps）：机械换算 -99999.0f。
        let bits = WAVE_INT2F_BITS;
        let int_val = bits as i32;
        let float_val = int_val as f32;
        assert_eq!(bits, 0xFFFE_7961);
        assert_eq!(int_val, -99_999);
        assert_eq!(float_val, -99_999.0);
        // 双选择链（站序手推·转录级选择语义）：
        // 链一 [ebp-0x4c]=5.0 vs [ebp-0x14]=7.0 → 取 5.0；5.0 vs [ebp-0x54]=6.0 → 取 6.0。
        // 链二 [ebp-0x50]=3.0 vs [ebp-0x10]=9.0 → 取 3.0；3.0 vs [ebp-0x58]=4.0 → 取 4.0。
        let (m1, m2) = wave_select_pair([5.0, 7.0, 6.0], [3.0, 9.0, 4.0]);
        assert_eq!((m1, m2), (6.0, 4.0));
        // 混合路径：链一第二比较 cand2 < 当前 → 保留当前；链二当前 <= cand2 → 取 cand2。
        let (m1, m2) = wave_select_pair([8.0, 7.0, 6.0], [9.0, 8.0, 9.5]);
        assert_eq!((m1, m2), (7.0, 9.5));
    }

    #[test]
    fn wave_arch_getter_and_buff_shapes() {
        // 栈对象 init 六域（vt join 弹道核同款 0x6f952f7c）。
        assert_eq!(WAVE_ARCH_INIT[3], (-0xB8, STACKOBJ_VTABLE));
        assert_eq!(STACKOBJ_VTABLE, 0x6F952_F7C);
        assert_eq!(FN_STACKOBJ_CTOR, 0x6F05_1310);
        assert_eq!(FN_STACKOBJ_DTOR, 0x6F05_0A40);
        assert_eq!(
            WAVE_ARCH_INIT,
            [
                (-0xD0, 0),
                (-0xC4, 1),
                (-0xC0, 0),
                (-0xB8, 0x6F952_F7C),
                (-0xB4, 0),
                (-0xB0, 0)
            ]
        );
        // SEH 状态字演进（0→1→2→-1）。
        assert_eq!(WAVE_SEH_STATE, [0, 1, 2, -1]);
        // getter 12 栈参＋前三参 out 帧偏移。
        assert_eq!(WAVE_GETTER_STACK_ARGS, 12);
        assert_eq!(WAVE_GETTER_A1_ORIGIN_EBP, -0xE4);
        assert_eq!(WAVE_GETTER_A2_MINS_EBP, -0x74);
        assert_eq!(WAVE_GETTER_A3_DATAC_EBP, -0x34);
        // 挂 Buff 5 栈参帧偏移序（push 反排）。
        assert_eq!(WAVE_BUFF_STACK_EBP, [-0x2C, -0x1C, -0x34, -0x98, -0x20]);
        // AOsh/AUcs vt+0x430 槽值（flag_getters 表 join·体级留沿留）。
        assert_eq!(
            crate::world_runtime::spell::effect::flag_getters::vt430_slot("AOsh"),
            Some(0x6F4E_BAF0)
        );
        assert_eq!(
            crate::world_runtime::spell::effect::flag_getters::vt430_slot("AUcs"),
            Some(0x6F4A_9210)
        );
    }

    #[test]
    fn jump_core_models_match_body_transcript() {
        // 'lga+' 三门（站 0x6f4c4da5/db4/dc1）。
        assert!(jump_lga_hit(true, true, true));
        assert!(!jump_lga_hit(false, true, true));
        assert!(!jump_lga_hit(true, false, true));
        assert!(!jump_lga_hit(true, true, false));
        assert_eq!(LGA_PLUS_TAG, 0x2B61_676C);
        // 位型小端字节序＝'lga+'。
        assert_eq!(LGA_PLUS_TAG.to_le_bytes(), *b"lga+");
        // 槽补丁：基址＝12*跳数（旧值），命中两域 / 未命中 -1/-1（站 0x6f4c4dd2/ddb/de3/ed）。
        assert_eq!(jump_slot_patch(0, None), (0x134, 0x138, -1, -1));
        assert_eq!(jump_slot_patch(2, Some((7, 9))), (0x14C, 0x150, 7, 9));
        assert_eq!(JUMP_SLOT_STRIDE, 12);
        assert_eq!(JUMP_SLOT_FIELD_OFFS, [0x134, 0x138]);
        // 挂 Buff 门三连 je（站 0x6f4c4e2e/37/40）。
        assert!(jump_misc_gate(1, 1, 1));
        assert!(!jump_misc_gate(0, 1, 1));
        assert!(!jump_misc_gate(1, 0, 1));
        assert!(!jump_misc_gate(1, 1, 0));
        assert_eq!(OBJ_I158_OFF, 0x158);
        // BSS 对选择（cmove：返 0→0x6fbb81d8 / 非 0→0x6fbb81dc·join 两单源）。
        assert_eq!(jump_bss_pick(0), 0x6FBB_81D8);
        assert_eq!(jump_bss_pick(0x200), 0x6FBB_81DC);
        assert_eq!(JUMP_BSS_PICK_A, CHAIN_COEF_BSS);
        assert_eq!(JUMP_BSS_PICK_B, DEATH_COIL_DIVISOR_BSS);
        // 取负门（getter 返非 0 → 累加值位级取负·站 0x6f4c4ea7）。
        assert_eq!(jump_negate_on_flag(1, 5), 5 ^ (0x8000_0000u32 as i32));
        assert_eq!(jump_negate_on_flag(0, 5), 5);
        // 0.25f 常量（Q15 钉）。
        assert_eq!(JUMP_DOT25_ADDR, 0x6FB5_93D4);
        assert_eq!(JUMP_DOT25_BITS, 0x3E80_0000);
        assert_eq!(f32::from_bits(JUMP_DOT25_BITS), 0.25);
        // 尾分派与释放惯式站钉。
        assert_eq!(JUMP_TARGET_DISPATCH_SLOT, 0xA4);
        assert_eq!(JUMP_VT348_SLOT, 0x348);
        assert_eq!(JUMP_CORE_VT42C_SITES, [0x6F4C_4E9A, 0x6F4C_4F02]);
        assert_eq!(JUMP_REFCOUNT_SITES, [0x6F4C_4E8D, 0x6F4C_4F59, 0x6F4C_4F76]);
        assert_eq!(JUMP_EXTERNAL_SITE, 0x6F4C_5474);
        assert_eq!(JUMP_SEH_STATE, [0, 2, 0, -1]);
        // 'Misc' 串键 join（effect_body 单源）。
        assert_eq!(KEY_MISC, 0x6F951_B14);
        assert_eq!(KEY_ETHEREAL_HEAL_BONUS, 0x6F9C_934C);
        assert_eq!(FN_STR_KEY_VALUE, 0x6F02_A4B0);
        assert_eq!(
            JUMP_MISC_GATE_SITES,
            [0x6F4C_4E28, 0x6F4C_4E42, 0x6F4C_4E49, 0x6F4C_4E51]
        );
    }
}
