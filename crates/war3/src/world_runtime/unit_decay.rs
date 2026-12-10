//! 尸体腐化触发链（E-0264 面⑤ 消费；纯消费零新取证，2026-11-18）。
//!
//! 可执行转录（e0264.md 面⑤/摘要 t27..t35）：腐化触发体
//! [`decay_trigger`]（FUN_6f67e8c0 全式：就绪门→位清理→组表→模型态→
//! 时长读数→音效→双门→腐化中位→DecayTime 常量→布防）×腐化布防
//! [`decay_arm`]（FUN_6f67eee0：清旧+**内部键 0xd019d 计时监视布风**
//! 〔E-0250 0xd019c 运动键邻位〕+比率除法+布防旗）。
//!
//! 未闭边界（结构化，不猜不吞）：
//! - `unit+0x5c&0x200` 就绪位**写方**（死亡处理器侧置位面）=E-0247 域
//!   沿留——本模型位读数=显式输入；
//! - DecayTime 常量**值**（注册表/Profile 双源 FUN_6f02a4b0——运行期取值
//!   未证）=显式输入（三域名 DecayTime/BoneDecayTime/StructureDecayTime）；
//! - FUN_6f64c440 组表实参语义（id 0x1b 组域）、FUN_6f6a0ad0/6f18ed50
//!   比率消费体、渲染 ctx+4&8 门、DAT_6fbb8214=体级在档语义未逐；
//! - 0xd019d 到期侧（监视键 fire 面）=E-0250 0xd019c 同族沿留。

// ===== 常量锚（e0264.md 面⑤） =====

/// 腐化触发体（FUN_6f67e8c0）。
pub const FN_DECAY_TRIGGER: u32 = 0x6f67_e8c0;
/// 腐化布防体（FUN_6f67eee0）。
pub const FN_DECAY_ARM: u32 = 0x6f67_eee0;
/// 腐化计时监视内部键（FUN_6f043700(param_1,0xd019d,unit,0,0)——
/// E-0250 0xd019c 运动键邻位新键）。
pub const KEY_DECAY_TIMER: u32 = 0xd019d;
/// `unit+0x5c` 位：腐化就绪（门位）。
#[allow(non_upper_case_globals)] // 位名随原版位号字面
pub const FLAG_READY_0x200: u32 = 0x200;
/// `unit+0x5c` 位：腐化中（触发置位）。
#[allow(non_upper_case_globals)] // 同上
pub const FLAG_DECAYING_0x400: u32 = 0x400;
/// `unit+0x5c` 位 0（触发清位）。
pub const FLAG_LIVE_BIT0: u32 = 0x1;
/// `unit+0x280` 位：布防旗（FUN_6f67eee0 尾 `|=0x40`）。
#[allow(non_upper_case_globals)] // 同上
pub const FLAG_ARMED_0x40: u32 = 0x40;
/// 组表插入 id（FUN_6f64c440(0x1b)——E-0247 死亡处理器同族组表原语）。
pub const GROUP_ID_DECAY: u32 = 0x1b;
/// 模型态 2（vt+0x8c(2,0,0)——FUN_6f630f20 造尸 0x502/vt+0x8c(4,0,0) 邻位）。
pub const MODEL_STATE_DECAY: u32 = 2;
/// DecayTime 常量域键（FUN_6f02a4b0("DecayTime",0)——注册表/Profile 双源）。
pub const CONST_DECAY_TIME: &str = "DecayTime";
/// BoneDecayTime 常量域键（三域名族）。
pub const CONST_BONE_DECAY_TIME: &str = "BoneDecayTime";
/// StructureDecayTime 常量域键。
pub const CONST_STRUCTURE_DECAY_TIME: &str = "StructureDecayTime";

/// 单位腐化域状态（unit+0x5c/+0x2d4/+0x280/+0x114/+0x158 读数面）。
#[derive(Debug, Clone, PartialEq)]
pub struct DecayUnitState {
    /// `unit+0x5c` 旗域（bit 0x200 就绪/bit 0x400 腐化中/bit0 活位）。
    pub flags_5c: u32,
    /// `unit+0x2d4` 腐化时长读数（float；vt+0x10c getter 消费域对合）。
    pub duration_2d4: f32,
    /// `unit+0x280` 旗域（bit 0x40 布防）。
    pub flags_280: u32,
    /// `unit+0x114` 门读数（==0 臂）。
    pub field_114: i32,
    /// `unit+0x158` 门读数（<1 臂）。
    pub field_158: f32,
    /// 组 id 0x1b 表（FUN_6f64c440 插入——cap 6 幂等，E-0247 同族原语）。
    pub group_1b: Vec<u32>,
}

impl Default for DecayUnitState {
    fn default() -> Self {
        Self {
            flags_5c: 0,
            duration_2d4: 0.0,
            flags_280: 0,
            field_114: 0,
            field_158: 0.0,
            group_1b: Vec::new(),
        }
    }
}

/// 腐化触发 journal 行。
#[derive(Debug, Clone, PartialEq)]
pub enum DecayOp {
    /// 就绪门挡（bit 0x200 清→零动作）。
    NotReady,
    /// 组表插入（FUN_6f64c440(0x1b)；满 6=拒面）。
    GroupInserted {
        id: u32,
    },
    GroupFull,
    /// 模型态 2（vt+0x8c(2,0,0)）。
    ModelStateSet(u32),
    /// 腐化音效（FUN_6f186fc0；`+0x114==0∧+0x158<1` 补 FUN_6f186fa0(0)）。
    DecaySound {
        extra_sound: bool,
    },
    /// 腐化中位置位（+0x5c|=0x400）。
    DecayingBitSet,
    /// DecayTime 常量读（FUN_6f02a4b0）。
    ConstRead {
        name: &'static str,
        value: f32,
    },
    /// 布防（FUN_6f67eee0）。
    Armed(DecayArmReport),
}

/// 布防产出（FUN_6f67eee0：清旧+0xd019d 布防+比率+旗）。
#[derive(Debug, Clone, PartialEq)]
pub struct DecayArmReport {
    /// 内部键 0xd019d 布防（FUN_6f043700(param_1,0xd019d,unit,0,0)）。
    pub timer_key_armed: bool,
    /// 比率除法结果（param_2/=*param_1——÷DecayTime；双非零门）。
    pub ratio: Option<f32>,
    /// 布防旗（unit+0x280|=0x40）。
    pub armed_flag: bool,
}

/// 腐化触发（FUN_6f67e8c0 全式）。
///
/// 序：`+0x5c&0x200` 门（清→零动作）→`+0x5c&=~1`→组表插入 0x1b→
/// `vt+0x8c(2,0,0)` 模型态→时长读数 `+0x2d4`→音效（`+0x114==0∧+0x158<1`
/// 补发）→`+0x5c|=0x400`→DecayTime 常量读→布防 [`decay_arm`]。
/// `decay_time_value`=常量运行期值（双源 getter 值未证→显式输入）。
pub fn decay_trigger(
    unit: &mut DecayUnitState,
    decay_time_value: f32,
    vt_8c_return: f32,
    journal: &mut Vec<DecayOp>,
) -> bool {
    if unit.flags_5c & FLAG_READY_0x200 == 0 {
        journal.push(DecayOp::NotReady);
        return false;
    }
    unit.flags_5c &= !FLAG_LIVE_BIT0;
    // 组表插入（FUN_6f64c440——cap 6 幂等）。
    if !unit.group_1b.contains(&GROUP_ID_DECAY) {
        if unit.group_1b.len() < 6 {
            unit.group_1b.push(GROUP_ID_DECAY);
            journal.push(DecayOp::GroupInserted { id: GROUP_ID_DECAY });
        } else {
            journal.push(DecayOp::GroupFull);
        }
    }
    journal.push(DecayOp::ModelStateSet(MODEL_STATE_DECAY));
    let extra = unit.field_114 == 0 && unit.field_158 < 1.0;
    journal.push(DecayOp::DecaySound { extra_sound: extra });
    unit.flags_5c |= FLAG_DECAYING_0x400;
    journal.push(DecayOp::DecayingBitSet);
    journal.push(DecayOp::ConstRead {
        name: CONST_DECAY_TIME,
        value: decay_time_value,
    });
    let arm = decay_arm(unit, decay_time_value, vt_8c_return);
    journal.push(DecayOp::Armed(arm));
    true
}

/// 腐化布防（FUN_6f67eee0：FUN_6f660a00 清旧+FUN_6f043700
/// (param_1,0xd019d,unit,0,0)+`*param_1≠0∧param_2≠0`→param_2/=*param_1
/// →比率双消费体（FUN_6f6a0ad0/6f18ed50——消费体未逐不推导下游）+
/// `unit+0x280|=0x40`）。
///
/// `param_1`=DecayTime 常量值（&实参）；`param_2`=触发体传入的 vt+0x8c
/// 返值域（模型态族读数——显式输入）。
pub fn decay_arm(unit: &mut DecayUnitState, param_1: f32, param_2: f32) -> DecayArmReport {
    let ratio = if param_1 != 0.0 && param_2 != 0.0 {
        Some(param_2 / param_1)
    } else {
        None
    };
    let armed_flag = ratio.is_some();
    if armed_flag {
        unit.flags_280 |= FLAG_ARMED_0x40;
    }
    DecayArmReport {
        timer_key_armed: true,
        ratio,
        armed_flag,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decay_trigger_full_sequence() {
        // 就绪门挡：bit 0x200 清→零动作。
        let mut u = DecayUnitState::default();
        let mut j = Vec::new();
        assert!(!decay_trigger(&mut u, 2.0, 1.0, &mut j));
        assert_eq!(j, vec![DecayOp::NotReady]);

        // 就绪→全序：清 bit0/组表/模型态/音效/腐化位/常量读/布防。
        let mut u = DecayUnitState {
            flags_5c: FLAG_READY_0x200 | FLAG_LIVE_BIT0,
            duration_2d4: 5.5,
            ..Default::default()
        };
        let mut j = Vec::new();
        assert!(decay_trigger(&mut u, 2.0, 1.0, &mut j));
        assert_eq!(u.flags_5c & FLAG_LIVE_BIT0, 0, "bit0 清位");
        assert_eq!(u.group_1b, vec![GROUP_ID_DECAY]);
        assert_eq!(u.flags_5c & FLAG_DECAYING_0x400, FLAG_DECAYING_0x400);
        assert_eq!(u.flags_280 & FLAG_ARMED_0x40, FLAG_ARMED_0x40, "布防旗");
        // journal 序钉值。
        assert!(matches!(
            j[0],
            DecayOp::GroupInserted { id: GROUP_ID_DECAY }
        ));
        assert_eq!(j[1], DecayOp::ModelStateSet(MODEL_STATE_DECAY));
        assert_eq!(j[2], DecayOp::DecaySound { extra_sound: true });
        assert_eq!(j[3], DecayOp::DecayingBitSet);
        assert_eq!(
            j[4],
            DecayOp::ConstRead {
                name: CONST_DECAY_TIME,
                value: 2.0
            }
        );
        match &j[5] {
            DecayOp::Armed(r) => {
                assert_eq!(r.ratio, Some(0.5), "比率=param_2/param_1（÷DecayTime）");
                assert!(r.timer_key_armed && r.armed_flag);
            }
            other => panic!("布防行：{other:?}"),
        }
        // 幂等：组表已含→零重复插入行。
        let mut j2 = Vec::new();
        let mut u2 = u.clone();
        u2.flags_5c |= FLAG_READY_0x200;
        assert!(decay_trigger(&mut u2, 2.0, 1.0, &mut j2));
        assert!(!j2
            .iter()
            .any(|op| matches!(op, DecayOp::GroupInserted { .. })));
    }

    #[test]
    fn decay_sound_gate_and_group_cap() {
        // 补发音效门：+0x114≠0→无补发。
        let mut u = DecayUnitState {
            flags_5c: FLAG_READY_0x200,
            field_114: 1,
            field_158: 0.0,
            ..Default::default()
        };
        let mut j = Vec::new();
        decay_trigger(&mut u, 1.0, 1.0, &mut j);
        assert_eq!(j[2], DecayOp::DecaySound { extra_sound: false });
        // +0x158≥1→无补发。
        let mut u = DecayUnitState {
            flags_5c: FLAG_READY_0x200,
            field_114: 0,
            field_158: 2.0,
            ..Default::default()
        };
        let mut j = Vec::new();
        decay_trigger(&mut u, 1.0, 1.0, &mut j);
        assert_eq!(j[2], DecayOp::DecaySound { extra_sound: false });
        // 组表满 6：拒面行。
        let mut u = DecayUnitState {
            flags_5c: FLAG_READY_0x200,
            group_1b: vec![1, 2, 3, 4, 5, 6],
            ..Default::default()
        };
        let mut j = Vec::new();
        decay_trigger(&mut u, 1.0, 1.0, &mut j);
        assert!(j.iter().any(|op| matches!(op, DecayOp::GroupFull)));
    }

    #[test]
    fn constants_and_keys_pinned() {
        // 三域名族+0xd019d 邻位键（E-0250 0xd019c 相邻）。
        assert_eq!(CONST_DECAY_TIME, "DecayTime");
        assert_eq!(CONST_BONE_DECAY_TIME, "BoneDecayTime");
        assert_eq!(CONST_STRUCTURE_DECAY_TIME, "StructureDecayTime");
        assert_eq!(KEY_DECAY_TIMER, 0xd019d);
        assert_eq!(KEY_DECAY_TIMER - 1, 0xd019c, "E-0250 运动键邻位");
        assert_eq!(FN_DECAY_TRIGGER, 0x6f67_e8c0);
        assert_eq!(FN_DECAY_ARM, 0x6f67_eee0);
    }
}
