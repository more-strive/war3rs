//! 三层施加常量表（E-0052/E-0053/E-0054：FACTORIES[33]/WRAPPERS[25]/APPLY[33]+TYPES_WITHOUT_WRAPPER+工厂/包装/槽查询+ancestor_chain）。

/// 施加分发表基址（`PTR_FUN_6fb66028`，E-0027/E-0050H）。
pub const APPLY_TABLE_VA: u32 = 0x6fb6_6028;
/// 施加分发表槽值终哨（槽 33=`0x1bf`，E-0050H）。
pub const APPLY_TABLE_TERMINATOR: u32 = 0x1bf;
/// 默认/兜底工厂（`0x6f073bc0`，E-0016/E-0052 事实⑤：调两助手后比较 in_ECX==0x189
/// 命中写 [param_2+0x28]，恒返 0xff；完整语义未证）。
pub const DEFAULT_FACTORY_VA: u32 = 0x6f07_3bc0;
/// 注册表工厂层构造带下界（IFD 构造目标全落此带，E-0052 事实①）。
pub const IFD_CTOR_BAND: (u32, u32) = (0x6f06_f000, 0x6f08_e670);
/// 分配包装层构造带（运行时帧对象构造族，E-0052 事实①/第三节表）。
pub const RUNTIME_CTOR_BAND: (u32, u32) = (0x6f0a_2c20, 0x6f0b_c000);

/// 施加边形态（E-0053 事实③；四条尾派发边与 E-0054 独立互证一致）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeShape {
    /// call 直调基类施加体（A 体调用 B 施加 = A 的基类链）。
    Call,
    /// 守卫尾派发 jne（`test edx,edx; je; cmp ecx,edx; jne`，13B 委派包装，零自有拷贝）。
    TailJne,
    /// 自有拷贝后尾跳委派 jmp（LISTBOX 专属形态）。
    TailJmp,
}

/// 注册表工厂层一项（IFDFile.cpp，E-0052 第一节表，槽序=注册序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Factory {
    /// 注册槽位 id（0..32；与 IFD 构造判别实参、施加分发表槽序共用同一 id 空间）。
    pub slot: u32,
    /// 类型名。
    pub name: &'static str,
    /// 工厂函数 VA（注册表主表第二字段，E-0016）。
    pub factory_va: u32,
    /// IFD 对象分配尺寸（`Ordinal_401` 首参）。
    pub ifd_size: u32,
    /// IFDFile.cpp 行号（`Ordinal_401` 第三参；集合恰为 0x155..=0x1b5 步进 3）。
    pub ifd_line: u32,
    /// IFD 构造目标 VA（BUTTON/CONTROL 共享 FUN_6f07fe00，以判别实参区分）。
    pub ctor_va: u32,
    /// IFD 构造判别实参（字面值，== slot；E-0052 事实③断言核过）。
    pub discriminant: u32,
}

/// 分配包装层一项（FrameDef.cpp，E-0052 第二节表 + 第三节 RTTI 归属）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wrapper {
    /// 包装函数 VA。
    pub wrapper_va: u32,
    /// FrameDef.cpp 行号（48..133 步进 3，缺口 54/60/90 为非分配语句）。
    pub line: u32,
    /// 运行时帧对象分配尺寸。
    pub size: u32,
    /// 构造目标 VA（构造族 0x6f0a2c20-0x6f0bbfa0）。
    pub ctor_va: u32,
    /// 主 vtable RTTI 类名（剥 C 前缀 + Frame 后缀后与类型名双射）。
    pub rtti_class: &'static str,
    /// 对应注册类型名。
    pub type_name: &'static str,
}

/// INHERITS 施加层一槽（E-0053 第二/三节，槽序=注册序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplySlot {
    /// 注册槽位 id（== 施加分发表槽序）。
    pub slot: u32,
    /// 类型名。
    pub name: &'static str,
    /// 施加函数 VA（`APPLY_TABLE_VA + slot*4` 槽值）。
    pub fn_va: u32,
    /// 基类施加边（None 仅 BASE 单根）。
    pub parent: Option<(&'static str, EdgeShape)>,
    /// 无条件 dword/块拷贝偏移集（T+off ← S+off；升序）。
    pub plain_copies: &'static [u32],
    /// `FUN_6f0516f0` 守卫读名调用数（与 adopt 不必 1:1）。
    pub guard_calls: usize,
    /// `FUN_6f0512e0` 引用计数采纳调用数。
    pub adopt_calls: usize,
    /// `FUN_6f0758c0`/`FUN_6f075a20` 点设置对调用数。
    pub point_set_calls: usize,
    /// 其余被调计数（克隆链/串初始化族/Storm 桩等，语义未证仅计数）。
    pub other_calls: usize,
}

impl ApplySlot {
    /// 纯委派槽（尾派发、零自有拷贝、零 helper）。
    pub fn is_pure_delegate(&self) -> bool {
        self.plain_copies.is_empty()
            && self.guard_calls == 0
            && self.adopt_calls == 0
            && self.point_set_calls == 0
            && self.other_calls == 0
            && self
                .parent
                .map(|(_, s)| s != EdgeShape::Call)
                .unwrap_or(false)
    }
}

/// 注册表工厂层 33 项（IFDFile.cpp；E-0052 第一节表转录）。
pub const FACTORIES: [Factory; 33] = [
    Factory {
        slot: 0,
        name: "BASE",
        factory_va: 0x6f07_75a0,
        ifd_size: 0x50,
        ifd_line: 0x155,
        ctor_va: 0x6f06_f570,
        discriminant: 0x0,
    },
    Factory {
        slot: 1,
        name: "FRAME",
        factory_va: 0x6f07_7620,
        ifd_size: 0x104,
        ifd_line: 0x158,
        ctor_va: 0x6f06_f750,
        discriminant: 0x1,
    },
    Factory {
        slot: 2,
        name: "CONTROL",
        factory_va: 0x6f07_76a0,
        ifd_size: 0x190,
        ifd_line: 0x15b,
        ctor_va: 0x6f07_fe00,
        discriminant: 0x2,
    },
    Factory {
        slot: 3,
        name: "BUTTON",
        factory_va: 0x6f07_7720,
        ifd_size: 0x190,
        ifd_line: 0x15e,
        ctor_va: 0x6f07_fe00,
        discriminant: 0x3,
    },
    Factory {
        slot: 4,
        name: "SPRITE",
        factory_va: 0x6f07_6820,
        ifd_size: 0x11c,
        ifd_line: 0x167,
        ctor_va: 0x6f08_0e50,
        discriminant: 0x4,
    },
    Factory {
        slot: 5,
        name: "MESSAGE",
        factory_va: 0x6f07_7830,
        ifd_size: 0x110,
        ifd_line: 0x164,
        ctor_va: 0x6f08_1200,
        discriminant: 0x5,
    },
    Factory {
        slot: 6,
        name: "TEXT",
        factory_va: 0x6f07_77b0,
        ifd_size: 0x1fc,
        ifd_line: 0x161,
        ctor_va: 0x6f08_1530,
        discriminant: 0x6,
    },
    Factory {
        slot: 7,
        name: "BACKDROP",
        factory_va: 0x6f07_68a0,
        ifd_size: 0x194,
        ifd_line: 0x16a,
        ctor_va: 0x6f08_2490,
        discriminant: 0x7,
    },
    Factory {
        slot: 8,
        name: "TEXTBUTTON",
        factory_va: 0x6f07_6920,
        ifd_size: 0x1a8,
        ifd_line: 0x16d,
        ctor_va: 0x6f08_3ed0,
        discriminant: 0x8,
    },
    Factory {
        slot: 9,
        name: "CHECKBOX",
        factory_va: 0x6f07_69a0,
        ifd_size: 0x1b4,
        ifd_line: 0x170,
        ctor_va: 0x6f08_4340,
        discriminant: 0x9,
    },
    Factory {
        slot: 10,
        name: "EDITBOX",
        factory_va: 0x6f07_6a20,
        ifd_size: 0x1f4,
        ifd_line: 0x173,
        ctor_va: 0x6f08_48f0,
        discriminant: 0xa,
    },
    Factory {
        slot: 11,
        name: "SLIDER",
        factory_va: 0x6f07_6aa0,
        ifd_size: 0x1c8,
        ifd_line: 0x176,
        ctor_va: 0x6f08_5530,
        discriminant: 0xb,
    },
    Factory {
        slot: 12,
        name: "SCROLL",
        factory_va: 0x6f07_6b20,
        ifd_size: 0x118,
        ifd_line: 0x179,
        ctor_va: 0x6f08_5e10,
        discriminant: 0xc,
    },
    Factory {
        slot: 13,
        name: "SCROLLBAR",
        factory_va: 0x6f07_6ba0,
        ifd_size: 0x200,
        ifd_line: 0x17c,
        ctor_va: 0x6f08_6110,
        discriminant: 0xd,
    },
    Factory {
        slot: 14,
        name: "RADIOGROUP",
        factory_va: 0x6f07_6c20,
        ifd_size: 0x1b8,
        ifd_line: 0x17f,
        ctor_va: 0x6f08_6930,
        discriminant: 0xe,
    },
    Factory {
        slot: 15,
        name: "LISTBOXITEM",
        factory_va: 0x6f07_6ca0,
        ifd_size: 0x220,
        ifd_line: 0x182,
        ctor_va: 0x6f08_7ee0,
        discriminant: 0xf,
    },
    Factory {
        slot: 16,
        name: "LISTBOX",
        factory_va: 0x6f07_6da0,
        ifd_size: 0x1d8,
        ifd_line: 0x188,
        ctor_va: 0x6f08_8380,
        discriminant: 0x10,
    },
    Factory {
        slot: 17,
        name: "STATUSBAR",
        factory_va: 0x6f07_6d20,
        ifd_size: 0x138,
        ifd_line: 0x185,
        ctor_va: 0x6f08_9ff0,
        discriminant: 0x11,
    },
    Factory {
        slot: 18,
        name: "HIGHLIGHT",
        factory_va: 0x6f07_6e20,
        ifd_size: 0x138,
        ifd_line: 0x18b,
        ctor_va: 0x6f08_a540,
        discriminant: 0x12,
    },
    Factory {
        slot: 19,
        name: "MODEL",
        factory_va: 0x6f07_6ea0,
        ifd_size: 0x110,
        ifd_line: 0x18e,
        ctor_va: 0x6f08_af40,
        discriminant: 0x13,
    },
    Factory {
        slot: 20,
        name: "DIALOG",
        factory_va: 0x6f07_6f20,
        ifd_size: 0x134,
        ifd_line: 0x191,
        ctor_va: 0x6f08_b1a0,
        discriminant: 0x14,
    },
    Factory {
        slot: 21,
        name: "MENU",
        factory_va: 0x6f07_6fa0,
        ifd_size: 0x1c0,
        ifd_line: 0x194,
        ctor_va: 0x6f08_b7d0,
        discriminant: 0x15,
    },
    Factory {
        slot: 22,
        name: "POPUPMENU",
        factory_va: 0x6f07_7020,
        ifd_size: 0x1c8,
        ifd_line: 0x197,
        ctor_va: 0x6f08_c150,
        discriminant: 0x16,
    },
    Factory {
        slot: 23,
        name: "CHATDISPLAY",
        factory_va: 0x6f07_70a0,
        ifd_size: 0x1bc,
        ifd_line: 0x19a,
        ctor_va: 0x6f08_c810,
        discriminant: 0x17,
    },
    Factory {
        slot: 24,
        name: "TEXTAREA",
        factory_va: 0x6f07_7120,
        ifd_size: 0x1b4,
        ifd_line: 0x19d,
        ctor_va: 0x6f08_ce40,
        discriminant: 0x18,
    },
    Factory {
        slot: 25,
        name: "LISTBUTTON",
        factory_va: 0x6f07_71a0,
        ifd_size: 0x198,
        ifd_line: 0x1a0,
        ctor_va: 0x6f08_d420,
        discriminant: 0x19,
    },
    Factory {
        slot: 26,
        name: "SIMPLETOP",
        factory_va: 0x6f07_7220,
        ifd_size: 0x104,
        ifd_line: 0x1a3,
        ctor_va: 0x6f08_d5a0,
        discriminant: 0x1a,
    },
    Factory {
        slot: 27,
        name: "SIMPLEFRAME",
        factory_va: 0x6f07_72a0,
        ifd_size: 0x130,
        ifd_line: 0x1a6,
        ctor_va: 0x6f06_fbf0,
        discriminant: 0x1b,
    },
    Factory {
        slot: 28,
        name: "SIMPLEGRID",
        factory_va: 0x6f07_7320,
        ifd_size: 0x148,
        ifd_line: 0x1a9,
        ctor_va: 0x6f08_d630,
        discriminant: 0x1c,
    },
    Factory {
        slot: 29,
        name: "SIMPLEBUTTON",
        factory_va: 0x6f07_73a0,
        ifd_size: 0x150,
        ifd_line: 0x1ac,
        ctor_va: 0x6f08_d7e0,
        discriminant: 0x1d,
    },
    Factory {
        slot: 30,
        name: "SIMPLECHECKBOX",
        factory_va: 0x6f07_7420,
        ifd_size: 0x158,
        ifd_line: 0x1af,
        ctor_va: 0x6f08_ddb0,
        discriminant: 0x1e,
    },
    Factory {
        slot: 31,
        name: "SIMPLESTATUSBAR",
        factory_va: 0x6f07_74a0,
        ifd_size: 0x134,
        ifd_line: 0x1b2,
        ctor_va: 0x6f08_df70,
        discriminant: 0x1f,
    },
    Factory {
        slot: 32,
        name: "SIMPLEMESSAGEFRAME",
        factory_va: 0x6f07_7520,
        ifd_size: 0x164,
        ifd_line: 0x1b5,
        ctor_va: 0x6f08_e0d0,
        discriminant: 0x20,
    },
];

/// 分配包装层 25 项（FrameDef.cpp；E-0052 第二/三节表转录，行序）。
pub const WRAPPERS: [Wrapper; 25] = [
    Wrapper {
        wrapper_va: 0x6f08_e670,
        line: 48,
        size: 0x1e4,
        ctor_va: 0x6f0a_aac0,
        rtti_class: "CButtonFrame",
        type_name: "BUTTON",
    },
    Wrapper {
        wrapper_va: 0x6f08_e700,
        line: 51,
        size: 0x1dc,
        ctor_va: 0x6f0a_4700,
        rtti_class: "CBackdropFrame",
        type_name: "BACKDROP",
    },
    Wrapper {
        wrapper_va: 0x6f08_e7a0,
        line: 57,
        size: 0x1ec,
        ctor_va: 0x6f0a_c180,
        rtti_class: "CCheckBox",
        type_name: "CHECKBOX",
    },
    Wrapper {
        wrapper_va: 0x6f08_e8c0,
        line: 63,
        size: 0x1fc,
        ctor_va: 0x6f0a_ae90,
        rtti_class: "CSlider",
        type_name: "SLIDER",
    },
    Wrapper {
        wrapper_va: 0x6f08_e950,
        line: 66,
        size: 0x180,
        ctor_va: 0x6f0a_3c20,
        rtti_class: "CScrollFrame",
        type_name: "SCROLL",
    },
    Wrapper {
        wrapper_va: 0x6f08_e9e0,
        line: 69,
        size: 0x210,
        ctor_va: 0x6f0a_b630,
        rtti_class: "CScrollBar",
        type_name: "SCROLLBAR",
    },
    Wrapper {
        wrapper_va: 0x6f08_ea70,
        line: 72,
        size: 0x1f4,
        ctor_va: 0x6f0_b12e0,
        rtti_class: "CRadioGroup",
        type_name: "RADIOGROUP",
    },
    Wrapper {
        wrapper_va: 0x6f08_eb00,
        line: 75,
        size: 0x250,
        ctor_va: 0x6f0a_c870,
        rtti_class: "CListBoxItem",
        type_name: "LISTBOXITEM",
    },
    Wrapper {
        wrapper_va: 0x6f08_eb90,
        line: 78,
        size: 0x204,
        ctor_va: 0x6f0a_cdf0,
        rtti_class: "CListBox",
        type_name: "LISTBOX",
    },
    Wrapper {
        wrapper_va: 0x6f08_ec20,
        line: 81,
        size: 0x1c4,
        ctor_va: 0x6f0a_a500,
        rtti_class: "CStatusBar",
        type_name: "STATUSBAR",
    },
    Wrapper {
        wrapper_va: 0x6f08_ecb0,
        line: 84,
        size: 0x1b0,
        ctor_va: 0x6f0a_2c20,
        rtti_class: "CSpriteFrame",
        type_name: "SPRITE",
    },
    Wrapper {
        wrapper_va: 0x6f08_ed40,
        line: 87,
        size: 0x1b4,
        ctor_va: 0x6f0a_71b0,
        rtti_class: "CMessageFrame",
        type_name: "MESSAGE",
    },
    Wrapper {
        wrapper_va: 0x6f08_ede0,
        line: 93,
        size: 0x178,
        ctor_va: 0x6f0a_3de0,
        rtti_class: "CModelFrame",
        type_name: "MODEL",
    },
    Wrapper {
        wrapper_va: 0x6f08_ef00,
        line: 99,
        size: 0x16c,
        ctor_va: 0x6f0a_bdc0,
        rtti_class: "CDialog",
        type_name: "DIALOG",
    },
    Wrapper {
        wrapper_va: 0x6f08_ef90,
        line: 102,
        size: 0x210,
        ctor_va: 0x6f0_b2dc0,
        rtti_class: "CMenu",
        type_name: "MENU",
    },
    Wrapper {
        wrapper_va: 0x6f08_f020,
        line: 105,
        size: 0x1f8,
        ctor_va: 0x6f0_b37d0,
        rtti_class: "CPopupMenu",
        type_name: "POPUPMENU",
    },
    Wrapper {
        wrapper_va: 0x6f08_f0b0,
        line: 108,
        size: 0x224,
        ctor_va: 0x6f0_b4350,
        rtti_class: "CChatDisplay",
        type_name: "CHATDISPLAY",
    },
    Wrapper {
        wrapper_va: 0x6f08_f140,
        line: 111,
        size: 0x234,
        ctor_va: 0x6f0_b56e0,
        rtti_class: "CTextArea",
        type_name: "TEXTAREA",
    },
    Wrapper {
        wrapper_va: 0x6f08_f1d0,
        line: 114,
        size: 0x1fc,
        ctor_va: 0x6f0_b24e0,
        rtti_class: "CListButton",
        type_name: "LISTBUTTON",
    },
    Wrapper {
        wrapper_va: 0x6f08_f260,
        line: 117,
        size: 0x8fc,
        ctor_va: 0x6f0_b6a00,
        rtti_class: "CSimpleTop",
        type_name: "SIMPLETOP",
    },
    Wrapper {
        wrapper_va: 0x6f08_f2f0,
        line: 121,
        size: 0x124,
        ctor_va: 0x6f0_b8c00,
        rtti_class: "CSimpleFrame",
        type_name: "SIMPLEFRAME",
    },
    Wrapper {
        wrapper_va: 0x6f08_f370,
        line: 124,
        size: 0x15c,
        ctor_va: 0x6f0_ba4d0,
        rtti_class: "CSimpleGrid",
        type_name: "SIMPLEGRID",
    },
    Wrapper {
        wrapper_va: 0x6f08_f3f0,
        line: 127,
        size: 0x168,
        ctor_va: 0x6f0_bb2a0,
        rtti_class: "CSimpleButton",
        type_name: "SIMPLEBUTTON",
    },
    Wrapper {
        wrapper_va: 0x6f08_f470,
        line: 130,
        size: 0x170,
        ctor_va: 0x6f0_bbd20,
        rtti_class: "CSimpleCheckbox",
        type_name: "SIMPLECHECKBOX",
    },
    Wrapper {
        wrapper_va: 0x6f08_f4f0,
        line: 133,
        size: 0x138,
        ctor_va: 0x6f0_bbfa0,
        rtti_class: "CSimpleStatusBar",
        type_name: "SIMPLESTATUSBAR",
    },
];

/// INHERITS 施加层 33 槽（FrameHandlers.cpp；E-0053 第二/三节转录，槽序=注册序）。
///
/// 拷贝集口径：`plain_copies` 为施加体自有无条件 dword/块拷贝偏移（T+off ← S+off，
/// 基类链拷贝不在内——施加体先 call 基类施加再拷自有）。计数字段为该体被调形态
/// 计数（E-0053 摘要「调用」行转录），语义解释见模块文档，不作越界推断。
pub const APPLY: [ApplySlot; 33] = [
    ApplySlot {
        slot: 0,
        name: "BASE",
        fn_va: 0x6f06_e990,
        parent: None,
        plain_copies: &[],
        guard_calls: 1,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 4,
    },
    ApplySlot {
        slot: 1,
        name: "FRAME",
        fn_va: 0x6f06_ea10,
        parent: Some(("BASE", EdgeShape::Call)),
        plain_copies: &[
            0x50, 0x54, 0x58, 0x80, 0x84, 0x88, 0x8c, 0x90, 0x94, 0x9c, 0xc4, 0xd4,
        ],
        guard_calls: 0,
        adopt_calls: 3,
        point_set_calls: 2,
        other_calls: 3,
    },
    ApplySlot {
        slot: 2,
        name: "CONTROL",
        fn_va: 0x6f08_0100,
        parent: Some(("SPRITE", EdgeShape::Call)),
        plain_copies: &[0x18c],
        guard_calls: 7,
        adopt_calls: 7,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 3,
        name: "BUTTON",
        fn_va: 0x6f08_0e30,
        parent: Some(("CONTROL", EdgeShape::TailJne)),
        plain_copies: &[],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 4,
        name: "SPRITE",
        fn_va: 0x6f08_10c0,
        parent: Some(("FRAME", EdgeShape::Call)),
        plain_copies: &[0x110, 0x114, 0x118],
        guard_calls: 2,
        adopt_calls: 1,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 5,
        name: "MESSAGE",
        fn_va: 0x6f08_12f0,
        parent: Some(("FRAME", EdgeShape::Call)),
        plain_copies: &[0x104, 0x108, 0x10c],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 6,
        name: "TEXT",
        fn_va: 0x6f08_2160,
        parent: Some(("FRAME", EdgeShape::Call)),
        plain_copies: &[
            0x190, 0x194, 0x198, 0x1a8, 0x1b8, 0x1c8, 0x1d8, 0x1dc, 0x1e0, 0x1e4, 0x1ec, 0x1f0,
            0x1f4, 0x1f8,
        ],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 2,
    },
    ApplySlot {
        slot: 7,
        name: "BACKDROP",
        fn_va: 0x6f08_29f0,
        parent: Some(("MODEL", EdgeShape::Call)),
        plain_copies: &[
            0x110, 0x114, 0x118, 0x11c, 0x120, 0x124, 0x188, 0x18c, 0x190,
        ],
        guard_calls: 0,
        adopt_calls: 7,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 8,
        name: "TEXTBUTTON",
        fn_va: 0x6f08_4280,
        parent: Some(("BUTTON", EdgeShape::Call)),
        plain_copies: &[0x19c, 0x1a0],
        guard_calls: 0,
        adopt_calls: 1,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 9,
        name: "CHECKBOX",
        fn_va: 0x6f08_4520,
        parent: Some(("CONTROL", EdgeShape::Call)),
        plain_copies: &[0x190],
        guard_calls: 2,
        adopt_calls: 2,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 10,
        name: "EDITBOX",
        fn_va: 0x6f08_4bf0,
        parent: Some(("CONTROL", EdgeShape::Call)),
        plain_copies: &[
            0x190, 0x198, 0x19c, 0x1a0, 0x1a4, 0x1b4, 0x1c4, 0x1d4, 0x1d8, 0x1e8, 0x1ec,
        ],
        guard_calls: 0,
        adopt_calls: 1,
        point_set_calls: 0,
        other_calls: 2,
    },
    ApplySlot {
        slot: 11,
        name: "SLIDER",
        fn_va: 0x6f08_5b00,
        parent: Some(("CONTROL", EdgeShape::Call)),
        plain_copies: &[0x1ac, 0x1b0, 0x1b4, 0x1b8, 0x1bc, 0x1c0, 0x1c4],
        guard_calls: 0,
        adopt_calls: 2,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 12,
        name: "SCROLL",
        fn_va: 0x6f08_5fc0,
        parent: Some(("FRAME", EdgeShape::Call)),
        plain_copies: &[0x104, 0x108, 0x10c, 0x110],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 13,
        name: "SCROLLBAR",
        fn_va: 0x6f08_6550,
        parent: Some(("SLIDER", EdgeShape::Call)),
        plain_copies: &[],
        guard_calls: 0,
        adopt_calls: 4,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 14,
        name: "RADIOGROUP",
        fn_va: 0x6f08_79c0,
        parent: Some(("CONTROL", EdgeShape::TailJne)),
        plain_copies: &[],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 15,
        name: "LISTBOXITEM",
        fn_va: 0x6f08_8050,
        parent: Some(("TEXT", EdgeShape::Call)),
        plain_copies: &[0x1fc, 0x20c, 0x21c],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 16,
        name: "LISTBOX",
        fn_va: 0x6f08_9210,
        parent: Some(("CONTROL", EdgeShape::TailJmp)),
        plain_copies: &[0x1b8, 0x1bc, 0x1c0, 0x1c4],
        guard_calls: 0,
        adopt_calls: 1,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 17,
        name: "STATUSBAR",
        fn_va: 0x6f08_a380,
        parent: Some(("SPRITE", EdgeShape::Call)),
        plain_copies: &[0x11c, 0x120, 0x124, 0x128],
        guard_calls: 0,
        adopt_calls: 1,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 18,
        name: "HIGHLIGHT",
        fn_va: 0x6f08_a890,
        parent: Some(("FRAME", EdgeShape::Call)),
        plain_copies: &[0x104, 0x108, 0x118, 0x11c, 0x120, 0x124, 0x134],
        guard_calls: 2,
        adopt_calls: 1,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 19,
        name: "MODEL",
        fn_va: 0x6f08_b050,
        parent: Some(("FRAME", EdgeShape::Call)),
        plain_copies: &[],
        guard_calls: 0,
        adopt_calls: 1,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 20,
        name: "DIALOG",
        fn_va: 0x6f08_b3d0,
        parent: Some(("FRAME", EdgeShape::Call)),
        plain_copies: &[],
        guard_calls: 0,
        adopt_calls: 3,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 21,
        name: "MENU",
        fn_va: 0x6f08_bb30,
        parent: Some(("CONTROL", EdgeShape::Call)),
        plain_copies: &[0x190, 0x1a0, 0x1a4, 0x1a8, 0x1b8, 0x1bc],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 1,
    },
    ApplySlot {
        slot: 22,
        name: "POPUPMENU",
        fn_va: 0x6f08_c540,
        parent: Some(("CONTROL", EdgeShape::Call)),
        plain_copies: &[0x190, 0x1c4],
        guard_calls: 0,
        adopt_calls: 3,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 23,
        name: "CHATDISPLAY",
        fn_va: 0x6f08_ca00,
        parent: Some(("CONTROL", EdgeShape::Call)),
        plain_copies: &[0x1b0, 0x1b4, 0x1b8],
        guard_calls: 0,
        adopt_calls: 2,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 24,
        name: "TEXTAREA",
        fn_va: 0x6f08_d2e0,
        parent: Some(("CONTROL", EdgeShape::Call)),
        plain_copies: &[0x1a0, 0x1a4, 0x1a8, 0x1ac, 0x1b0],
        guard_calls: 0,
        adopt_calls: 1,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 25,
        name: "LISTBUTTON",
        fn_va: 0x6f08_d4a0,
        parent: Some(("CONTROL", EdgeShape::Call)),
        plain_copies: &[0x190, 0x194],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 26,
        name: "SIMPLETOP",
        fn_va: 0x6f08_d610,
        parent: Some(("FRAME", EdgeShape::TailJne)),
        plain_copies: &[],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 27,
        name: "SIMPLEFRAME",
        fn_va: 0x6f06_eb80,
        parent: Some(("BASE", EdgeShape::Call)),
        plain_copies: &[0x50, 0x54, 0x58, 0x5c, 0x60, 0x70, 0x84],
        guard_calls: 0,
        adopt_calls: 2,
        point_set_calls: 2,
        other_calls: 14,
    },
    ApplySlot {
        slot: 28,
        name: "SIMPLEGRID",
        fn_va: 0x6f08_d790,
        parent: Some(("SIMPLEFRAME", EdgeShape::Call)),
        plain_copies: &[0x130, 0x134, 0x138],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 29,
        name: "SIMPLEBUTTON",
        fn_va: 0x6f08_dc20,
        parent: Some(("SIMPLEFRAME", EdgeShape::Call)),
        plain_copies: &[0x148, 0x14c],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 6,
    },
    ApplySlot {
        slot: 30,
        name: "SIMPLECHECKBOX",
        fn_va: 0x6f08_df20,
        parent: Some(("SIMPLEBUTTON", EdgeShape::Call)),
        plain_copies: &[0x150],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 31,
        name: "SIMPLESTATUSBAR",
        fn_va: 0x6f08_e090,
        parent: Some(("SIMPLEFRAME", EdgeShape::Call)),
        plain_copies: &[],
        guard_calls: 0,
        adopt_calls: 0,
        point_set_calls: 0,
        other_calls: 0,
    },
    ApplySlot {
        slot: 32,
        name: "SIMPLEMESSAGEFRAME",
        fn_va: 0x6f08_e5c0,
        parent: Some(("SIMPLEFRAME", EdgeShape::Call)),
        plain_copies: &[0x130, 0x14c, 0x150, 0x154, 0x158, 0x15c, 0x160],
        guard_calls: 0,
        adopt_calls: 1,
        point_set_calls: 0,
        other_calls: 1,
    },
];

/// 无包装对应的 8 型（E-0052 事实⑥；运行时创建路径未证，仅登记名单）。
pub const TYPES_WITHOUT_WRAPPER: [&str; 8] = [
    "BASE",
    "CONTROL",
    "EDITBOX",
    "FRAME",
    "HIGHLIGHT",
    "SIMPLEMESSAGEFRAME",
    "TEXT",
    "TEXTBUTTON",
];

/// 按类型名查注册工厂（精确匹配，注册序）。
pub fn factory(name: &str) -> Option<&'static Factory> {
    FACTORIES.iter().find(|f| f.name == name)
}

/// 按类型名查分配包装（RTTI 命名层双射的型侧入口）。
pub fn wrapper_for(name: &str) -> Option<&'static Wrapper> {
    WRAPPERS.iter().find(|w| w.type_name == name)
}

/// 按类型名查施加槽。
pub fn apply_slot(name: &str) -> Option<&'static ApplySlot> {
    APPLY.iter().find(|a| a.name == name)
}

/// 类型自基链（自身 → BASE，含两端；树自证无环故上限 33 步）。
///
/// 施加顺序语义：施加体先调基类施加再拷自有（E-0053 各槽「调用」行首call），
/// 故执行序为链的**逆序**（BASE 最先）。
pub fn ancestor_chain(name: &str) -> Option<Vec<&'static str>> {
    let mut chain = Vec::with_capacity(8);
    let mut cur = apply_slot(name)?;
    chain.push(cur.name);
    while let Some((p, _)) = cur.parent {
        cur = apply_slot(p)?;
        chain.push(cur.name);
    }
    Some(chain)
}
