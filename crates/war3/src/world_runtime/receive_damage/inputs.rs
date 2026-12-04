// ── 管线输入域（显式供给） ──────────────────────────────────────────────

use super::*;

/// 单位承伤域像（班H 伪码字段×宿主供给；旗标位语义见 [`gates`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitDamageState {
    /// +0x5c 旗标 dword（0x100 死亡位/bit4 反击/bit13 0x2000/bit25 stats）。
    pub flags_0x5c: u32,
    /// +0x20 byte bit8（零量组合门）。
    pub byte_20_bit8: bool,
    /// +0x158 计数（bVar2 豁免/Ethereal 门）。
    pub counter_158: i32,
    /// +0x15c 计数（bVar1 豁免）。
    pub counter_15c: i32,
    /// vt+0x11c 查询结果（模型无 vtable——bool 显式供给）。
    pub vt_11c_hit: bool,
    /// +0xE0 护甲值（FUN_6f64fbf0 实参）。
    pub armor_e0: f32,
    /// +0xE4 护甲类（DamageBonus armor_idx；logging 模式恒 4）。
    pub armor_class_e4: i32,
    /// +0x1dc 掩码 A（链使能：A&B≠全一才走查）。
    pub mask_1dc: u32,
    /// +0x1e0 掩码 B。
    pub mask_1e0: u32,
    /// +0x94/+0x95 观察者归因对（双 −1 或链空→归因写+复位支）。
    pub obs_pair_94_95: (i32, i32),
    /// 观察者链空（FUN_6f044150()==0；模型层 bool 供给）。
    pub observer_chain_empty: bool,
    /// 生命域。
    pub life: LifeStat,
}

impl UnitDamageState {
    /// 在世单位域（flags/计数/掩码全显式；生命域显式）。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        flags_0x5c: u32,
        counter_158: i32,
        counter_15c: i32,
        armor_e0: f32,
        armor_class_e4: i32,
        mask_1dc: u32,
        mask_1e0: u32,
        life: LifeStat,
    ) -> Self {
        UnitDamageState {
            flags_0x5c,
            byte_20_bit8: false,
            counter_158,
            counter_15c,
            vt_11c_hit: false,
            armor_e0,
            armor_class_e4,
            mask_1dc,
            mask_1e0,
            obs_pair_94_95: (-1, -1),
            observer_chain_empty: true,
            life,
        }
    }
}

/// 运行期全局域（值全部显式供给——静态镜像全零不可伪造=E-0240 未决②）。
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeGlobals {
    /// 夹取上限 DAT_6fbb81d8（运行期值）。
    pub cap_6fbb81d8: f32,
    /// 友伤域乘数 DAT_6fbb8248（分支触发时必须已供给）。
    pub friendly_mult_6fbb8248: Option<f32>,
    /// 负护甲表 DAT_6fbec2f8[0..21]（负支触发时必须已供给）。
    pub negative_armor_table: Option<[f32; 21]>,
    /// DamageBonus/Ethereal 惰初始化缓存（FUN_6f64d7f0 一次性旗形）。
    pub bonus: BonusCache,
}

impl RuntimeGlobals {
    /// 全显式构造（无缺省成功面）。
    pub fn new(cap_6fbb81d8: f32) -> Self {
        RuntimeGlobals {
            cap_6fbb81d8,
            friendly_mult_6fbb8248: None,
            negative_armor_table: None,
            bonus: BonusCache::default(),
        }
    }
}

/// 逐调用查询/旗标输入（体未逐域逐锚命名供给——不假定通过）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReceiveDamageInputs {
    /// FUN_6f66ea60(1)≠0（logging 门联因子）。
    pub q_66ea60_nonzero: bool,
    /// FUN_6f02a380(0)≠0（dt 分类配置门）。
    pub q_02a380_nonzero: bool,
    /// FUN_6f695270()≠0（配置路径 bVar1 因子）。
    pub q_6f695270_nonzero: bool,
    /// FUN_6f6952a0()≠0（bVar1 因子）。
    pub q_6f6952a0_nonzero: bool,
    /// FUN_6f6952b0()≠0（bVar2 因子）。
    pub q_6f6952b0_nonzero: bool,
    /// FUN_6f695300()≠0（bVar2 因子）。
    pub q_6f695300_nonzero: bool,
    /// FUN_6f66e630(unit)≠0（通知域/Ethereal 门因子）。
    pub q_66e630_nonzero: bool,
    /// 会话门（FUN_6f04efb0→[mgr+0x10]≠0 ∧ byte+4&2≠0——归因域切换前置）。
    pub session_gate_04efb0_record_flag2: bool,
    /// FUN_6f668890()+0x268 第一读（调用序 a；身份开放点 R-RD-3）。
    pub record_flag_a_268: u32,
    /// FUN_6f668890()+0x268 第二读（调用序 b）。
    pub record_flag_b_268: u32,
    /// 0x80234 在册（FUN_6f0566d0 门——false=事件域静默）。
    pub event_80234_registered: bool,
    /// 阻死观察者（守卫再检体 FUN_6f470310 ≥1 支——E-0247）。
    pub resist_watcher: bool,
    /// vt+0x120 param_3 attack 旗。
    pub attack_flag: bool,
    /// vt+0x120 param_4 附加 float（归因写回退源；入口站点恒 0.0）。
    pub extra: f32,
}

impl ReceiveDamageInputs {
    /// 查询全 false 基形（=「全部未供给」的显式起点；免疫路径按门如实拒）。
    pub fn none() -> Self {
        ReceiveDamageInputs {
            q_66ea60_nonzero: false,
            q_02a380_nonzero: false,
            q_6f695270_nonzero: false,
            q_6f6952a0_nonzero: false,
            q_6f6952b0_nonzero: false,
            q_6f695300_nonzero: false,
            q_66e630_nonzero: false,
            session_gate_04efb0_record_flag2: false,
            record_flag_a_268: 0,
            record_flag_b_268: 0,
            event_80234_registered: false,
            resist_watcher: false,
            attack_flag: false,
            extra: 0.0,
        }
    }
}

/// 修正器节点（vt+0xf8/vt+0xfc 双槽宿主像；切片序=侵入链走查序，切片尾=链尾）。
pub trait DamageModifier {
    /// vt+0xf8 类别（0=跳过；1=一轮即时臂；2..8=二轮位；>8 位域越出 1..9 不进二轮）。
    fn category(&self) -> u32;
    /// vt+0xfc 原地改包（一轮/二轮同形）。
    fn apply(&self, packet: &mut WidgetDamageData);
}
