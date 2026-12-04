// ===== E-0257 增补一（2026-11-20 w43 R2：case dump 判读+e0257g 六批） =====

/// 效果 case→能力施加槽表（FUN_6f662xxx 六体同构唯一差异——case dump
/// 直证；每体=能力带 0x1b..0x29 迭代〔vt+0x138 kind 匹配→vt+槽
/// 施加(param_1,param_2)〕，FUN_6f044150 能力对象遍历+obj[10]&obj[9]
/// 失效检测；与 caseD_1 应用门 FUN_6f6620e0 的 vt+0x154 同族七槽）。
pub const EFFECT_CASE_SLOTS: &[(i32, u32)] = &[
    (2, 0x150), // FUN_6f6624a0
    (3, 0x140), // FUN_6f662220
    (5, 0x14c), // FUN_6f662400
    (6, 0x148), // FUN_6f6622c0
    (7, 0x144), // FUN_6f662360
    (8, 0x13c), // FUN_6f662180
];

/// caseD_1 应用门槽（FUN_6f6620e0——第七槽；e0278e 定谳能力带查询派发）。
pub const APPLY_GATE_SLOT_154: u32 = 0x154;

/// 效果 case 槽查询（表未含=非效果 case）。
pub fn effect_case_slot(wtype: i32) -> Option<u32> {
    EFFECT_CASE_SLOTS
        .iter()
        .find(|(w, _)| *w == wtype)
        .map(|(_, s)| *s)
}

/// 属性加成换算名表（FUN_6f50afe0 族五体——E-0257 沿留①勘正：非计时
/// 通道换算，=英雄属性→战斗数值加成；名串引擎原文）。
pub const ATTR_BONUS_KEYS: &[(&str, u32, &[&str])] = &[
    /// FUN_6f50afe0（"StrAttackBonus"——力量→攻击加成；FUN_6f50b4c0
    /// 中间体）。
    ("力量→攻击", 0x6f50_afe0, &["StrAttackBonus"]),
    /// FUN_6f50b030（敏捷→攻击速度加成；域 [this+0xe4]→FUN_6f039860
    /// 代理解析）。
    ("敏捷→攻速", 0x6f50_b030, &["AgiAttackSpeedBonus"]),
    /// FUN_6f50b0b0（敏捷→防御=基础+加成两名串连读）。
    (
        "敏捷→防御",
        0x6f50_b0b0,
        &["AgiDefenseBase", "AgiDefenseBonus"],
    ),
    /// FUN_6f50b3c0（敏捷→移动加成）。
    ("敏捷→移动", 0x6f50_b3c0, &["AgiMoveBonus"]),
    /// FUN_6f50b2a0（智力→魔法加成；域 [this+0xdc] 双读）。
    ("智力→魔法", 0x6f50_b2a0, &["IntManaBonus"]),
];

/// 属性加成名→体锚查询（换算骨架：按名查=FUN_6f02a4b0 Profile 域，
/// 数值=运行期面显式供给——不伪造）。
pub fn attr_bonus_anchor(name: &str) -> Option<u32> {
    ATTR_BONUS_KEYS
        .iter()
        .find(|(_, _, names)| names.contains(&name))
        .map(|(_, va, _)| *va)
}

/// Execute 上游两站（procedure_callers 直证）。
pub const EXECUTE_CALLERS: &[u32] = &[0x6f47_ce80, 0x6f4e_ded0];

/// 攻击到期发射体（E-0257 增补二定谳：[this+0x30] owner 惰建→
/// [owner+0x1e8]≠0 门→FUN_6f479450 武器槽选择→槽<3→
/// Execute(p1,slot,**1**,0,0,0)——param_3=1=远程 flags 0x180 支）。
pub const FN_ATK_DUE_LAUNCHER: u32 = 0x6f4e_ded0;
/// 订单 id 分发器（FUN_6f47cec0：[param_1+8]∈0xd0002..0xd02a4→
/// 30+ 臂各处理器返 1/default 返 0；**callers=[]**=间接调用〔vt/生成
/// 器——E-0256 12 事件类同判〕；上游沿留）。
pub const FN_ORDER_DISPATCH: u32 = 0x6f47_cec0;
/// 分发器攻击臂（0xd01b1→FUN_6f47ce80〔远程位判定〕→Execute——
/// 与 FN_ATK_DUE_LAUNCHER 并立的双进入路径之一；0xd0196 运动键
/// 〔E-0250/E-0284 G7〕→FUN_6f47bbe0(1) 邻臂互证）。
pub const ORDER_DISPATCH_ATK_ARM: u32 = 0xd01b1;
/// 武器槽选择体（E-0257 增补三全式——行为落码 2026-11-23 R27：
/// [`atk::weapon_slot_select`]：两槽迭代〔E-0269 FUN_6f47c060 有效体
/// [`atk::weapon_slot_valid`]〕+TFT 版本门 DAT_6fb592f0+自目标双旗〔目标
/// vt+0x1c==FUN_6f667470→+0x15c/+0x158〕→武器卡≠1→FUN_6f68aa30 门→选中返
/// {slot,0}；失败码族 0xdd/0x36/0xbc+门体返码；R29 asm 勘正=门 ECX 取位组装
/// 〔ECX=目标〕返值、EDX=武器卡，复查门 EDX=归一化 OR 累积）。
pub const FN_WEAPON_SLOT_SELECT: u32 = 0x6f47_9450;
/// 效果装配公共尾（行为落码 [`effect_tail`]：owner 解析→四虚槽序 vt+0x2d0()→
/// vt+0x2cc(r1)→vt+0x2c4/vt+0x2c8〔栈弹跳出参区〕→FUN_6f3ff2e0〔六参
/// {owner,owner,B1,A1,r2,r1}——R33 增补六 C2 对位真算〕；四槽目标体
/// `0x6f47b870/b4d0/b4a0/b4f0`+三查表体 6f3256c0/670/6f0 转录=``attack_tail_slots``）。
pub const FN_EFFECT_TAIL: u32 = 0x6f3f_6cc0;
/// 装配族两基体（六 case 收敛——增补三定谳：FUN_6f3f8930 承
/// case2/5/6/7〔case5=直通/case6·7=+0x7c..0x88 前缀〕；
/// FUN_6f3f6a50·6f6a00 承 case3/8〔case8=+0x94..0x9c 三零元，
/// a/b=Execute 内 0x200 位分流对〕；6f6a00 已转录=R31 [`effect_base_b_prime`]）。
pub const EFFECT_ASSEMBLY_BASES: &[u32; 3] = &[0x6f3f_8930, 0x6f3f_6a50, 0x6f3f_6a00];
/// 效果发布体（行为落码 [`effect_publish`]）。
pub const FN_EFFECT_PUBLISH: u32 = 0x6f3f_f2e0;
/// 攻击允许位掩码瀑布门（E-0257 增补四：FUN_6f68aa30——行为落码
/// [`atk::attack_gate`]：ECX=位掩码〔寄存器参，Ghidra 渲染不可见〕→
/// FUN_6f68c7b0 归一化交→位段缺→返回码；全过=0；增补五 asm〔R29〕：归一化实参=
/// EDX 旗、交值=掩码∧n(旗)、`RET 0x10` 四栈参）。
pub const FN_ATTACK_GATE_WATERFALL: u32 = 0x6f68_aa30;
/// 攻击条件位组装体（FUN_6f691240——行为落码 [`atk::attack_bits_assemble`]：
/// 对象为单位〔vt+0x1c==0x2b773375〕大位串——`byte[+0x20]&8`/`[+0x5c]&0x100`/
/// `[+0x248]` 低字节 bit5/bit3/bit7 三位段/`byte[+0x33]` 两支（'Z' 分界）+
/// `[+0x24c]` 整字；否则 vt+0x114/+0x13c 小位串。R33 增补六 E 面 asm 全式
/// 复核：`byte[+0x33]` 只分两支且 `'A'..='Z'→0x400000`、其余→0x800000 维持
/// R27 判——**增补六摘要「≤'Z'→0x800000」极性与 asm 反向**（CMOVNZ 语义同
/// 段内 bit5/3/7 三处），勘正候选归 e0257.md 注记八）。
pub const FN_BITS_ASSEMBLER: u32 = 0x6f69_1240;
/// 瀑布门**可达**字面返回码族（raw e0257m #5 asm 直算——**增补五勘正 2026-11-24
/// R29**：归一化实参=EDX 旗，交值=掩码∧n(旗)，段空臂的变体值全部可达；R27
/// `ATTACK_GATE_DEAD_VARIANTS` 表撤销并入本表）。段 24-25 缺→0x98/0x74；20-21 缺→
/// 0x5c/0x96；26-27 缺→0x9c/0x9b；22-23 缺→0x72/0x97；28-29 缺→0x5c/0x9d；30-31
/// 缺→0x5c/0x9e（基码/原始掩码判定位在时的变体）；`[param_2+0x60]` 旗+
/// FUN_6f470a60≠0∧n(旗)&0x400000==0→0xcd；无能力位→0xdd；全过→0。另两臂直通
/// FUN_6f68a650/FUN_6f690dd0 返值（体在库未转录）。param_1 改写值 0xf、槽选择体码
/// 0x36/0xbc 非本门返回码。
pub const ATTACK_GATE_CODES: &[u32] = &[
    0x00, 0x5c, 0x72, 0x74, 0x96, 0x97, 0x98, 0x9b, 0x9c, 0x9d, 0x9e, 0xcd, 0xdd,
];
