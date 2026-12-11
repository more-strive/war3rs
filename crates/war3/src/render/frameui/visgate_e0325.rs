//! `+0xb0` 帧带可见族位级模型（E-0325 增补十一事实㊵ 定谳；MENU-FOCUS6-W
//! R189 消费刀，2026-12-11）。
//!
//! # 证据契约
//!
//! 权威面＝`docs/evidence/e0325.md` 增补十一事实㊵（位0＝**自隐藏位**、位1＝
//! **父隐藏继承位**）＋`evidence/summaries/e0325m-focusres-ev.txt` §A（16 写站
//! 复现／逐站指令形／d2b0 attach 规则／slot52·53 两体／aa40 可见族查询／
//! 099610 子链重写器；**129 PASS / 0 FAIL / 0 SKIP**，39,366 B，sha256
//! `8b23db2f…90e54`）。极性来源＝E-0177「槽52＝隐／槽53＝显」＋slot52/53 子链
//! 传播逻辑＋`FUN_6f09aa40` 三重锁定 ⇒ **E-0059「位0 可见」极性勘正候选采纳**
//! （位0 置位＝隐藏，非可见）。
//!
//! # 与产品现行承载的关系（零行为改动）
//!
//! 槽9 绘制守卫（[`super::walk::FrameWalker`] 内 `flags & SLOT9_GUARD_VISIBLE_MASK
//! != 0` → 跳过整棵子树）读的正是本模块 [`visible_family`] 的补集：`&3 != 0`
//! ＝自隐藏∨父隐藏继承＝隐藏。故本刀**只做位级语义名定谳＋位级断言**，不改
//! 守卫判定值（现值与定谳等价；原「守卫极性未在档」的选型注记按定谳撤销）。
//!
//! 位1 三写方（事实㊵ 全转录）：
//! 1. `FUN_6f09d2b0` attach 规则＝[`attach_inherit_bit1`]（源测父 `+0xb0 & 3`，
//!    `sete/add/xor-trick` ＝ `child.bit1 = ((parent.&3 != 0)) * 2`，站
//!    `0x6f09d30d`／`0x6f09d331`）；
//! 2. `FUN_6f09d3a0` 显式 setter＝[`set_bit1_explicit`]（thiscall arg*2
//!    xor-trick，站 `0x6f09d3b1`）；
//! 3. `FUN_6f099610` 子链重写器＝[`rewrite_child_bit1`]（`child.bit1 = arg*2`
//!    xor-trick 保其余位，站 `0x6f099637`；入参由 slot52/53 尾段按
//!    [`child_rewrite_arg`] 逐子计算）。
//!
//! 位0 写方＝slot52（隐）[`hide_self`]／slot53（显）[`show_self`]：两体皆
//! **已到位即短路**（slot52 `test al,1; jne` 早退；slot53 `test al,1; je` 早退），
//! 故返回值 `Option` 忠实承载「是否发生写」（`None`＝零写＝无级联）。
//!
//! # 不在本模块范围
//!
//! 位2（边界/相交有效，slot46 xor 站）、位3（几何脏，slot47）、位4（键盘焦点
//! 上下位，清 3 站/置 2 站）、位5（已绘制）＝常量登记，行为面沿各自证据域；
//! 位4 的装/卸上下文时序归 E-0061/E-0055 域。

/// 帧带位0：自隐藏位（slot52 隐＝`or eax,1`／slot53 显＝`and eax,~1`；E-0325
/// 增补十一事实㊵ 定谳；**E-0059「位0 可见」极性勘正候选采纳**）。
pub const FRAME_FLAG_SELF_HIDDEN: u32 = 1 << 0;
/// 帧带位1：父隐藏继承位（attach 规则 `child.bit1 = ((parent.&3!=0))*2`；
/// 三写方见模块文档）。
pub const FRAME_FLAG_PARENT_HIDDEN: u32 = 1 << 1;
/// 可见族门掩码（`&3`；`FUN_6f09aa40` 可见族查询＝`(flags&3)==0 → 1`）。
pub const FRAME_FLAG_VISIBLE_FAMILY_MASK: u32 = FRAME_FLAG_SELF_HIDDEN | FRAME_FLAG_PARENT_HIDDEN;

/// 位2：边界/相交有效（slot46 xor 站 `0x6f0a21c2`；事实㊵ 位2 定名）。
pub const FRAME_FLAG_BORDER_VALID: u32 = 1 << 2;
/// 位3：几何脏（slot47 `or [esi+0xb0],8`，`0x6f0a1ff2`）。
pub const FRAME_FLAG_GEOM_DIRTY: u32 = 1 << 3;
/// 位4：键盘焦点上下位（清 3 站／置 2 站；E-0061 域）。
pub const FRAME_FLAG_KEYBOARD_FOCUS: u32 = 1 << 4;
/// 位5：已绘制（E-0059 沿）。
pub const FRAME_FLAG_DRAWN: u32 = 1 << 5;

/// 可见族查询（`FUN_6f09aa40` `test byte [ecx+0xb0],3` → `==0` 返 1）：
/// `true`＝本帧既未自隐藏、也未继承父隐藏。
pub fn visible_family(flags: u32) -> bool {
    flags & FRAME_FLAG_VISIBLE_FAMILY_MASK == 0
}

/// 自隐藏位（位0）。
pub fn self_hidden(flags: u32) -> bool {
    flags & FRAME_FLAG_SELF_HIDDEN != 0
}

/// 父隐藏继承位（位1）。
pub fn parent_hidden(flags: u32) -> bool {
    flags & FRAME_FLAG_PARENT_HIDDEN != 0
}

/// attach 规则位1 值（`FUN_6f09d2b0` 站 `0x6f09d30d` 起）：父 `&3` 非零 ⇒ 子
/// 位1 置（值 2），否则清。
pub fn attach_inherit_bit1(parent_flags: u32) -> u32 {
    if parent_flags & FRAME_FLAG_VISIBLE_FAMILY_MASK != 0 {
        FRAME_FLAG_PARENT_HIDDEN
    } else {
        0
    }
}

/// 显式 setter 位1 值（`FUN_6f09d3a0`；thiscall arg*2 xor-trick）＝`arg != 0`
/// 时置位1。
pub fn set_bit1_explicit(arg: u32) -> u32 {
    (arg << 1) & FRAME_FLAG_PARENT_HIDDEN
}

/// 子链重写入参（slot52/53 尾段：`call 6f09aa40(self)` → `neg/sbb/inc` 取反
/// → 传 `FUN_6f099610(child, arg)`）＝本帧不可见族 ⇒ `1`，否则 `0`。
pub fn child_rewrite_arg(self_flags: u32) -> u32 {
    u32::from(!visible_family(self_flags))
}

/// 子链位1 重写（`FUN_6f099610` 站点 `0x6f099637` xor-trick）：`child.bit1 =
/// arg*2`，其余位原样。
pub fn rewrite_child_bit1(child_flags: u32, arg: u32) -> u32 {
    (child_flags & !FRAME_FLAG_PARENT_HIDDEN) | set_bit1_explicit(arg)
}

/// slot52（隐）位0 写：位0 已置＝短路零写（`None`）；否则写位0。
pub fn hide_self(flags: u32) -> Option<u32> {
    if self_hidden(flags) {
        None
    } else {
        Some(flags | FRAME_FLAG_SELF_HIDDEN)
    }
}

/// slot53（显）位0 写：位0 已清＝短路零写（`None`）；否则清位0（父继承位
/// 位1 原样保留——清位后子链趟按 [`child_rewrite_arg`] 重新计算子位1）。
pub fn show_self(flags: u32) -> Option<u32> {
    if self_hidden(flags) {
        Some(flags & !FRAME_FLAG_SELF_HIDDEN)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_family_gate_masks_low_two_bits_only() {
        // 事实㊵：`&3==0`＝可见族门；高位（位2/3/4/5）不参与。
        assert!(visible_family(0), "零值＝可见族");
        assert!(!visible_family(0b01), "位0 置＝自隐藏");
        assert!(!visible_family(0b10), "位1 置＝父隐藏继承");
        assert!(!visible_family(0b11), "两位同置");
        assert!(
            visible_family(0x0C | 0x10 | 0x20),
            "位2/3/4/5 置不影响可见族门"
        );
        // 守卫判定等价：产品槽9 守卫「&3 != 0 → 跳过」＝可见族的补集。
        for flags in 0u32..=0xFF {
            assert_eq!(
                flags & FRAME_FLAG_VISIBLE_FAMILY_MASK != 0,
                !visible_family(flags),
                "flags={flags:#x}：守卫掩码判定＝可见族补集"
            );
        }
        // 极性定谳（E-0059 勘正候选采纳）：位0 置位＝隐藏，非可见。
        assert!(!visible_family(FRAME_FLAG_SELF_HIDDEN), "位0 置＝隐藏");
        assert!(visible_family(0), "位0 清＝未自隐藏");
    }

    #[test]
    fn attach_inherit_is_parent_family_or_two() {
        // d2b0：child.bit1 = ((parent&3!=0))*2。
        assert_eq!(attach_inherit_bit1(0), 0, "父可见族⇒子位1 清");
        assert_eq!(attach_inherit_bit1(0x0C), 0, "父高位置仍可见族⇒子位1 清");
        for p in 1u32..=3 {
            assert_eq!(attach_inherit_bit1(p), 2, "父 p={p:#x} 不可见族⇒子位1 置");
        }
        assert_eq!(attach_inherit_bit1(0xFF), 2, "父全置⇒子位1 置");
        // 与重写原语一致（同为 bit1=arg*2 形）。
        for p in 0u32..=0xFF {
            assert_eq!(
                attach_inherit_bit1(p),
                set_bit1_explicit(u32::from(p & FRAME_FLAG_VISIBLE_FAMILY_MASK != 0)),
                "attach 规则＝setter 形（p={p:#x}）"
            );
        }
    }

    #[test]
    fn child_bit1_rewrite_preserves_other_bits() {
        // 099610 xor-trick：只动位1。
        assert_eq!(rewrite_child_bit1(0, 1), 2, "arg=1⇒位1 置");
        assert_eq!(rewrite_child_bit1(0, 0), 0, "arg=0⇒位1 清");
        assert_eq!(rewrite_child_bit1(0b10, 0), 0, "旧位1 置被清");
        assert_eq!(rewrite_child_bit1(0b11, 0), 0b01, "位0 原样保留");
        assert_eq!(rewrite_child_bit1(0b01, 1), 0b11, "位0 保留＋位1 置");
        assert_eq!(
            rewrite_child_bit1(0x0C | 0x10 | 0x20, 1),
            0x0C | 0x10 | 0x20 | 2,
            "位2/3/4/5 全程不动"
        );
        // 子链入参＝本帧可见族取反（aa40 → neg/sbb/inc）。
        assert_eq!(child_rewrite_arg(0), 0, "本帧可见⇒子位1 清");
        assert_eq!(
            child_rewrite_arg(FRAME_FLAG_SELF_HIDDEN),
            1,
            "自隐藏⇒子位1 置"
        );
        assert_eq!(
            child_rewrite_arg(FRAME_FLAG_PARENT_HIDDEN),
            1,
            "父继承隐藏⇒孙位1 置（链式）"
        );
    }

    #[test]
    fn slot52_53_early_return_semantics() {
        // slot52 隐：位0 已置＝零写；否则置位。
        assert_eq!(hide_self(0), Some(1), "未隐藏⇒置位0");
        assert_eq!(hide_self(2), Some(3), "仅父继承⇒置位0");
        assert_eq!(hide_self(1), None, "已自隐藏⇒短路零写");
        assert_eq!(hide_self(3), None, "两位同置⇒短路零写");
        // slot53 显：位0 已清＝零写；否则清位0（位1 原样）。
        assert_eq!(show_self(1), Some(0), "自隐藏⇒清位0");
        assert_eq!(show_self(3), Some(2), "清位0 后位1 保留（子链趟再算）");
        assert_eq!(show_self(0), None, "未自隐藏⇒短路零写");
        assert_eq!(show_self(2), None, "仅父继承⇒短路零写（显不越级）");
        // 幂等：两次 hide 第二次零写；hide→show 回原值（位1 通路）。
        let once = hide_self(0x0C).expect("首写");
        assert_eq!(hide_self(once), None, "hide 幂等");
        assert_eq!(show_self(once), Some(0x0C), "hide→show 复原");
    }

    #[test]
    fn ctor_init_window_matches_layer_ctor() {
        // CLayer ctor 0x6f0971ae-1c7：(父.b0 & 0xffffffcc) | 0xC
        // ＝清位0/1/4/5，力置位2/3（0xC）。
        let parent = 0x37u32; // 位0/1/2/4/5 杂置
        let init = (parent
            & !(FRAME_FLAG_SELF_HIDDEN
                | FRAME_FLAG_PARENT_HIDDEN
                | FRAME_FLAG_KEYBOARD_FOCUS
                | FRAME_FLAG_DRAWN))
            | FRAME_FLAG_BORDER_VALID
            | FRAME_FLAG_GEOM_DIRTY;
        assert_eq!(init, 0x0C, "ctor 初始化＝位0/1/4/5 清＋位2/3 置");
        assert!(
            visible_family(init),
            "ctor 后入可见族（待 d2b0 继承改写位1）"
        );
        // ctor 尾调 d2b0(child, 父, 1, 1) ⇒ 父隐藏族时位1 由 attach 规则置。
        let child_after = rewrite_child_bit1(init, u32::from(attach_inherit_bit1(parent) != 0));
        assert_eq!(child_after, 0x0E, "父隐藏族⇒子位1 置（0x0C|0x2）");
        assert!(!visible_family(child_after), "继承后子帧不入可见族绘制");
    }
}
