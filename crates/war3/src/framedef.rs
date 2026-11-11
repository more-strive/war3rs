//! 帧定义体系静态五面（Game.dll 冻结档转录，E-0065/0073/0079；让号注记见登记）。
//!
//! 证据：E-0052（两层工厂体系：注册表工厂 IFDFile.cpp × 分配包装 FrameDef.cpp ×
//! 构造族 RTTI 三层映射）、E-0053（INHERITS 施加函数体 33 槽全解：层级树 32 边 +
//! 逐型拷贝集 + helper 语义）、E-0054（四委派边互证）、E-0027/E-0050H（施加分发表
//! `PTR_FUN_6fb66028` 33 槽 + 终哨 0x1bf）、E-0016/E-0030（注册表在库，活档互证锚）。
//!
//! 三层各建一张常量表（槽序=注册序=施加分发表槽序，类型 id 线索 E-0052 事实③）：
//! 1. [`FACTORIES`]——注册表工厂层（IFDFile.cpp）：`Ordinal_401(size,"IFDFile.cpp",line)`
//!    分配 **IFD（帧定义）对象**后调 IFD 构造，判别实参=注册槽位 id；
//! 2. [`WRAPPERS`]——分配包装层（FrameDef.cpp）：25 个，分配**运行时帧对象**，
//!    RTTI 类名与 25 型命名层双射（E-0052 事实⑥）；8 型无包装（运行时创建路径未证）；
//! 3. [`APPLY`]——INHERITS 施加层（FrameHandlers.cpp）：`FUN_6f072f00` 按帧类型 id
//!    分发 `PTR_FUN_6fb66028[id]()`（E-0027），33 槽成单根 BASE 层级树（32 边）。
//!
//! 施加体的三种拷贝机制（E-0053 事实⑤，helper 词汇表）：
//! - 无条件 dword/块拷贝（[`ApplySlot::plain_copies`]，T+off ← S+off）；
//! - 引用计数指针采纳：`FUN_6f0516f0` 守卫读名（引用对象 +0x1c 名字非空）后
//!   `FUN_6f0512e0`（COM 式 AddRef/Release/赋值）——计数登记 [`ApplySlot::adopt_calls`]，
//!   守卫计数 [`ApplySlot::guard_calls`]（两者不必 1:1，如实分开）；
//! - 点设置对 `FUN_6f0758c0`/`FUN_6f075a20`（锚点名+相对名，模板 +0xbc/+0xc0 与
//!   +0xcc/+0xd0 两点对）——计数登记 [`ApplySlot::point_set_calls`]。
//!
//! BASE 槽自身无拷贝对，是 WITHCHILDREN 子帧克隆链宿主（外守卫 `*(T+0x34)!=0`，
//! 遍历模板 +0x44 兄弟链，按名查帧定义→帧型工厂派发（`FUN_6f07a990` 走注册表
//! 33 槽 + 运行时派生表兜底）→挂树 `FUN_6f071cf0`，E-0053 事实⑥）。
//!
//! 第四面：**属性派发静态注册表**（E-0073，消费 E-0066+E-0069）——Frame 语句处理器
//! 属性环（FUN_6f0785b0）逐属性查**每型哈希行**（`DAT_6fbb898c+类型id(+0x2c)×0x430`，
//! 未命中查全局兜底表）；行由惰性初始化器 FUN_6f07ac70 从静态表 [`ATTR_TABLE_VA`]
//! ×170 条建出——`test 帧+0x48掩码, 1<<(bit&31)` 过滤（bit==32 经 shl 截断别名到
//! 位 0）。静态表首条 `{bit=0, token=0x189, fnA=默认工厂}`：**0x6f956ff0 是属性
//! 注册表首条而非 E-0016 所记类型注册表终哨**（类型注册表实止 0x6f956fe8；默认
//! 工厂兼任 0x189 属性 token 的处理器）。字段布局 {bit@+0, token@+4, fnA@+8,
//! valB@+0xc, valC@+0x10}×步进 0x14（E-0066 建表器反汇编：node+0x18=条目+8、
//! 行数组2=条目+0x10、行数组3=条目+0xc、行数组4 恒 0）。
//!
//! 第五面：**属性名映射**（E-0079，消费 E-0069 名单 + E-0086 字典）——
//! [`ATTR_TOKEN_NAMES`] 载 154 个去重属性 token 的关键字名（DFA trie 全接受串
//! 枚举 ∩ .rdata 字典 = 154/154 回环），[`attr_token_name`] 二分查询；字典表
//! [`ATTR_DICT_VA`] 78 条 × 24B × 3 槽 {名, 列值}，**列值 = 词法 token + 1**
//! （E-0079 活档直读勘误 E-0011/E-0086 的 2 槽布局错读），逐条互证见
//! tests/framedef_e0079.rs。
//!
//! 未证处不实现/不解释：IFD→包装桥接调用链（命名层双射不等于创建路径闭合）、
//! `+0x48` 位掩码初始化规则（类型相容判据，不得据此宣称祖先闭包语义）、无包装
//! 8 型运行时创建路径、默认工厂两助手体（FUN_6f07f950/FUN_6f07f860）逐体语义、
//! 未归类 helper（0x6f075990、共享尾块 0x6f08dcd0 族等）逐体语义；属性面的
//! 全局兜底表（DAT_6fbb906c/9074）填充方、数组2/3 消费方与语义、bit==32 六条
//! 的别名注册语义、FUN_6f078700 前置
//! 检查与 FUN_6f07b040 GetOrAdd 体、Frame 语句处理器栈副本（0x101 dword）消费方。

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

// ============================================================================
// 属性派发面（E-0073，消费 E-0066+E-0069：属性环 + 建表器 + 静态注册表全量）
// ============================================================================

/// 属性静态注册表基址（紧随类型注册表（实止 `0x6f956fe8`）之后；
/// E-0066 勘误 E-0016/E-0019/E-0030「终哨 {0,0x189}」——本表首条即
/// `{bit=0, token=0x189, fnA=默认工厂}`）。
pub const ATTR_TABLE_VA: u32 = 0x6f95_6ff0;
/// 静态注册表条数（建表器计数 0xaa，E-0066 反汇编 `[ebp-0x8]=0xaa`）。
pub const ATTR_ENTRY_COUNT: usize = 170;
/// 条目步进（字节）。
pub const ATTR_ENTRY_SIZE: u32 = 0x14;
/// 条目字段偏移：兼容位（`test mask, 1<<(bit&31)`，bit==32 经 shl 截断别名位 0）。
pub const ATTR_BIT_OFF: u32 = 0x0;
/// 条目字段偏移：属性 token（与词法器关键字 token 同域，E-0016 0x101..0x1e9）。
pub const ATTR_TOKEN_OFF: u32 = 0x4;
/// 条目字段偏移：处理器地址（→哈希节点 +0x18；全落 .text）。
pub const ATTR_HANDLER_OFF: u32 = 0x8;
/// 条目字段偏移：valB（→每型行数组3@+0x208；值域 {0,1}，语义未证）。
pub const ATTR_VAL_B_OFF: u32 = 0xc;
/// 条目字段偏移：valC（→每型行数组2@+0x108；本表恒 0，消费方未证）。
pub const ATTR_VAL_C_OFF: u32 = 0x10;

/// 每型行尺寸（`DAT_6fbb898c + 类型id(+0x2c) × 0x430`，属性环 FUN_6f0785b0）。
pub const ATTR_ROW_SIZE: u32 = 0x430;
/// 行偏移：已建标志（建表器置 1 后跳过）。
pub const ATTR_ROW_BUILT_OFF: u32 = 0x0;
/// 行偏移：计数（上限 [`ATTR_ROW_CAP`]）。
pub const ATTR_ROW_COUNT_OFF: u32 = 0x4;
/// 行数组容量上限（建表器 `cmp eax, 0x40 jae` 截断）。
pub const ATTR_ROW_CAP: u32 = 0x40;
/// 行偏移：数组1 token[64]。
pub const ATTR_ROW_TOKENS_OFF: u32 = 0x8;
/// 行偏移：数组2 valC 值[64]（条目 +0x10）。
pub const ATTR_ROW_VAL_C_OFF: u32 = 0x108;
/// 行偏移：数组3 valB 值[64]（条目 +0xc）。
pub const ATTR_ROW_VAL_B_OFF: u32 = 0x208;
/// 行偏移：数组4 恒 0[64]。
pub const ATTR_ROW_ZERO_OFF: u32 = 0x308;
/// 行偏移：哈希表头（GetOrAdd 对象，FUN_6f07b040 体未证）。
pub const ATTR_ROW_HASH_OFF: u32 = 0x408;
/// 行偏移：桶数组指针（掩码索引，0xc 步长链）。
pub const ATTR_ROW_BUCKETS_OFF: u32 = 0x424;
/// 行偏移：桶掩码（0xffffffff=空行哨）。
pub const ATTR_ROW_MASK_OFF: u32 = 0x42c;
/// 哈希链节点步长（字节）。
pub const ATTR_HASH_CHAIN_STRIDE: u32 = 0xc;
/// 链节点偏移：token（命中比较键）。
pub const ATTR_NODE_TOKEN_OFF: u32 = 0x0;
/// 链节点偏移：处理器指针（`(*(node+0x18))(param_2, frame, param_5)`）。
pub const ATTR_NODE_HANDLER_OFF: u32 = 0x18;

/// 一条属性静态注册（档内直读转录，E-0066 摘要第四节全量表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttrEntry {
    /// 兼容位（帧 +0x48 掩码测试位；≤31×164 条，==32×6 条别名位 0）。
    pub bit: u32,
    /// 属性 token。
    pub token: u32,
    /// 处理器地址（全 .text）。
    pub handler_va: u32,
    /// 值 B（值域 {0,1}；消费方未证，不作语义解释）。
    pub val_b: u32,
    /// 值 C（本表恒 0；消费方未证）。
    pub val_c: u32,
}

/// 属性静态注册表（注册序=档内序；首条 `{0, 0x189, 默认工厂, 0, 0}`）。
pub const ATTR_ENTRIES: [AttrEntry; ATTR_ENTRY_COUNT] = [
    AttrEntry {
        bit: 0,
        token: 0x189,
        handler_va: 0x6f07_3bc0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 0,
        token: 0x157,
        handler_va: 0x6f07_3b60,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 0,
        token: 0x11f,
        handler_va: 0x6f07_3b60,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x117,
        handler_va: 0x6f07_4570,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x135,
        handler_va: 0x6f07_3c20,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x11c,
        handler_va: 0x6f07_40b0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x169,
        handler_va: 0x6f07_4280,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x1b8,
        handler_va: 0x6f07_4ad0,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x1e0,
        handler_va: 0x6f07_4010,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x180,
        handler_va: 0x6f07_4010,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x191,
        handler_va: 0x6f07_46b0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x17d,
        handler_va: 0x6f07_4590,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x17e,
        handler_va: 0x6f07_4130,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x151,
        handler_va: 0x6f07_4130,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x1db,
        handler_va: 0x6f07_4130,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x18d,
        handler_va: 0x6f07_4130,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x1d6,
        handler_va: 0x6f07_4130,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x1b7,
        handler_va: 0x6f07_3ee0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x1d5,
        handler_va: 0x6f07_3ee0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x1d7,
        handler_va: 0x6f07_3ee0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x152,
        handler_va: 0x6f07_3ee0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x119,
        handler_va: 0x6f07_4f80,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x11a,
        handler_va: 0x6f07_4540,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x120,
        handler_va: 0x6f07_3b30,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 1,
        token: 0x1d4,
        handler_va: 0x6f07_3ee0,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x117,
        handler_va: 0x6f07_4570,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x11c,
        handler_va: 0x6f07_4d90,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x1b8,
        handler_va: 0x6f07_4e30,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x1e0,
        handler_va: 0x6f07_4c80,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x180,
        handler_va: 0x6f07_4c80,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x188,
        handler_va: 0x6f07_4d00,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x1b7,
        handler_va: 0x6f07_4c20,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x152,
        handler_va: 0x6f07_4c20,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x119,
        handler_va: 0x6f07_4f80,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x11a,
        handler_va: 0x6f07_4540,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x120,
        handler_va: 0x6f07_3b30,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x1de,
        handler_va: 0x6f07_4fb0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x1df,
        handler_va: 0x6f07_5030,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 27,
        token: 0x18c,
        handler_va: 0x6f07_4e10,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 2,
        token: 0x145,
        handler_va: 0x6f08_0a80,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 2,
        token: 0x146,
        handler_va: 0x6f08_0c30,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 2,
        token: 0x147,
        handler_va: 0x6f08_0ac0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 2,
        token: 0x148,
        handler_va: 0x6f08_0ac0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 2,
        token: 0x149,
        handler_va: 0x6f08_0ac0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 2,
        token: 0x14a,
        handler_va: 0x6f08_0ac0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 2,
        token: 0x14b,
        handler_va: 0x6f08_0b50,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 2,
        token: 0x14c,
        handler_va: 0x6f08_0b50,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 2,
        token: 0x14d,
        handler_va: 0x6f08_0bb0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 4,
        token: 0x130,
        handler_va: 0x6f08_0f90,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 4,
        token: 0x132,
        handler_va: 0x6f08_1040,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 4,
        token: 0x131,
        handler_va: 0x6f08_0fe0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 8,
        token: 0x133,
        handler_va: 0x6f08_41a0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 8,
        token: 0x134,
        handler_va: 0x6f08_41f0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 6,
        token: 0x16c,
        handler_va: 0x6f08_1a60,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 6,
        token: 0x16e,
        handler_va: 0x6f08_1a60,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 6,
        token: 0x16f,
        handler_va: 0x6f08_1a60,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 6,
        token: 0x173,
        handler_va: 0x6f08_1a60,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 6,
        token: 0x17c,
        handler_va: 0x6f08_1c90,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 6,
        token: 0x16d,
        handler_va: 0x6f08_1c90,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 6,
        token: 0x172,
        handler_va: 0x6f08_1e90,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 6,
        token: 0x174,
        handler_va: 0x6f08_1e90,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 6,
        token: 0x170,
        handler_va: 0x6f08_1d30,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 6,
        token: 0x171,
        handler_va: 0x6f08_1de0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 6,
        token: 0x17b,
        handler_va: 0x6f08_1c30,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 6,
        token: 0x1d8,
        handler_va: 0x6f08_1f50,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 23,
        token: 0x13c,
        handler_va: 0x6f08_cd30,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 23,
        token: 0x13d,
        handler_va: 0x6f08_cd30,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 23,
        token: 0x13e,
        handler_va: 0x6f08_cca0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 23,
        token: 0x13f,
        handler_va: 0x6f08_cca0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 24,
        token: 0x1cc,
        handler_va: 0x6f08_d170,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 24,
        token: 0x1cd,
        handler_va: 0x6f08_d0c0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 24,
        token: 0x1ce,
        handler_va: 0x6f08_d0c0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 24,
        token: 0x1cf,
        handler_va: 0x6f08_d0c0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 24,
        token: 0x1d0,
        handler_va: 0x6f08_d1d0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 25,
        token: 0x140,
        handler_va: 0x6f08_d510,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 9,
        token: 0x141,
        handler_va: 0x6f08_47b0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 9,
        token: 0x142,
        handler_va: 0x6f08_47f0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 9,
        token: 0x143,
        handler_va: 0x6f08_47f0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 10,
        token: 0x158,
        handler_va: 0x6f08_51e0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 10,
        token: 0x15e,
        handler_va: 0x6f08_51e0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 10,
        token: 0x15b,
        handler_va: 0x6f08_4fb0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 10,
        token: 0x159,
        handler_va: 0x6f08_4fb0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 10,
        token: 0x162,
        handler_va: 0x6f08_4fb0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 10,
        token: 0x160,
        handler_va: 0x6f08_4f50,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 10,
        token: 0x161,
        handler_va: 0x6f08_4f50,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 10,
        token: 0x15c,
        handler_va: 0x6f08_5330,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 10,
        token: 0x15d,
        handler_va: 0x6f08_52f0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 10,
        token: 0x15f,
        handler_va: 0x6f08_5270,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 10,
        token: 0x15a,
        handler_va: 0x6f08_52b0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x121,
        handler_va: 0x6f08_37d0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x124,
        handler_va: 0x6f08_37d0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x128,
        handler_va: 0x6f08_37d0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x129,
        handler_va: 0x6f08_37d0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x12a,
        handler_va: 0x6f08_37d0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x12b,
        handler_va: 0x6f08_37d0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x12e,
        handler_va: 0x6f08_37d0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x122,
        handler_va: 0x6f08_3700,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x123,
        handler_va: 0x6f08_3540,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x12c,
        handler_va: 0x6f08_3700,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x12d,
        handler_va: 0x6f08_3700,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x12f,
        handler_va: 0x6f08_3700,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x125,
        handler_va: 0x6f08_3650,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x126,
        handler_va: 0x6f08_36a0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 7,
        token: 0x127,
        handler_va: 0x6f08_35f0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 5,
        token: 0x1a6,
        handler_va: 0x6f08_13e0,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 5,
        token: 0x1a7,
        handler_va: 0x6f08_1380,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 11,
        token: 0x1c4,
        handler_va: 0x6f08_5930,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 11,
        token: 0x1c5,
        handler_va: 0x6f08_5930,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 11,
        token: 0x1c6,
        handler_va: 0x6f08_5930,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 11,
        token: 0x1c7,
        handler_va: 0x6f08_5930,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 11,
        token: 0x1c8,
        handler_va: 0x6f08_5890,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 11,
        token: 0x1c9,
        handler_va: 0x6f08_5890,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 11,
        token: 0x1ca,
        handler_va: 0x6f08_5890,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 11,
        token: 0x1cb,
        handler_va: 0x6f08_5a30,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 11,
        token: 0x1c3,
        handler_va: 0x6f08_5a30,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 12,
        token: 0x1b5,
        handler_va: 0x6f08_5e80,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 12,
        token: 0x1b6,
        handler_va: 0x6f08_5e80,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 13,
        token: 0x1b0,
        handler_va: 0x6f08_64c0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 13,
        token: 0x1b1,
        handler_va: 0x6f08_64c0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 13,
        token: 0x1b2,
        handler_va: 0x6f08_64c0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 13,
        token: 0x1b3,
        handler_va: 0x6f08_64c0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 14,
        token: 0x1b4,
        handler_va: 0x6f08_7a20,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 15,
        token: 0x19e,
        handler_va: 0x6f08_80f0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 15,
        token: 0x19f,
        handler_va: 0x6f08_80f0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 16,
        token: 0x197,
        handler_va: 0x6f08_9870,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 16,
        token: 0x19a,
        handler_va: 0x6f08_9810,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 16,
        token: 0x19b,
        handler_va: 0x6f08_9a40,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 16,
        token: 0x19c,
        handler_va: 0x6f08_99a0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 16,
        token: 0x19d,
        handler_va: 0x6f08_9a00,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 17,
        token: 0x1d1,
        handler_va: 0x6f08_a300,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 17,
        token: 0x1d2,
        handler_va: 0x6f08_a250,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 17,
        token: 0x1d3,
        handler_va: 0x6f08_a290,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 19,
        token: 0x130,
        handler_va: 0x6f08_b0c0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 18,
        token: 0x181,
        handler_va: 0x6f08_ab90,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 18,
        token: 0x182,
        handler_va: 0x6f08_acb0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 18,
        token: 0x183,
        handler_va: 0x6f08_aa40,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 18,
        token: 0x184,
        handler_va: 0x6f08_aae0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 18,
        token: 0x185,
        handler_va: 0x6f08_ac50,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 18,
        token: 0x186,
        handler_va: 0x6f08_ad10,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 18,
        token: 0x187,
        handler_va: 0x6f08_ab40,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 20,
        token: 0x153,
        handler_va: 0x6f08_b690,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 20,
        token: 0x154,
        handler_va: 0x6f08_b690,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 20,
        token: 0x155,
        handler_va: 0x6f08_b690,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 21,
        token: 0x1a0,
        handler_va: 0x6f08_bcf0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 21,
        token: 0x1a2,
        handler_va: 0x6f08_bcf0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 21,
        token: 0x1a3,
        handler_va: 0x6f08_bcf0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 21,
        token: 0x1a4,
        handler_va: 0x6f08_bd80,
        val_b: 1,
        val_c: 0,
    },
    AttrEntry {
        bit: 21,
        token: 0x1a1,
        handler_va: 0x6f08_be70,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 22,
        token: 0x1ac,
        handler_va: 0x6f08_c6f0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 22,
        token: 0x1ad,
        handler_va: 0x6f08_c6f0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 22,
        token: 0x1ae,
        handler_va: 0x6f08_c6f0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 22,
        token: 0x1af,
        handler_va: 0x6f08_c690,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 28,
        token: 0x156,
        handler_va: 0x6f08_d6d0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 28,
        token: 0x17f,
        handler_va: 0x6f08_d720,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 29,
        token: 0x1e2,
        handler_va: 0x6f08_db40,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 29,
        token: 0x1e3,
        handler_va: 0x6f08_db40,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 29,
        token: 0x1e4,
        handler_va: 0x6f08_db40,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 29,
        token: 0x1e7,
        handler_va: 0x6f08_dab0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 29,
        token: 0x1e8,
        handler_va: 0x6f08_dab0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 29,
        token: 0x1e9,
        handler_va: 0x6f08_dab0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 29,
        token: 0x134,
        handler_va: 0x6f08_dbb0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 30,
        token: 0x141,
        handler_va: 0x6f08_dea0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 30,
        token: 0x1e5,
        handler_va: 0x6f08_dee0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 31,
        token: 0x1e6,
        handler_va: 0x6f08_e050,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 32,
        token: 0x1a5,
        handler_va: 0x6f08_e2f0,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 32,
        token: 0x16b,
        handler_va: 0x6f08_e260,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 32,
        token: 0x1d9,
        handler_va: 0x6f08_e580,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 32,
        token: 0x173,
        handler_va: 0x6f08_e400,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 32,
        token: 0x174,
        handler_va: 0x6f08_e510,
        val_b: 0,
        val_c: 0,
    },
    AttrEntry {
        bit: 32,
        token: 0x170,
        handler_va: 0x6f08_e360,
        val_b: 0,
        val_c: 0,
    },
];

/// 以帧 `+0x48` 相容掩码过滤静态注册表——镜像建表器 FUN_6f07ac70 的
/// `test mask, 1<<(bit&31)` 语义（`bit==32` 经 shl 截断别名到位 0，
/// E-0066 反汇编注记）；返回保持注册序。
///
/// 这只是**过滤原语**：每型行由运行时惰性建出（GetOrAdd 去重、cap 64 截断），
/// 本函数不复现哈希行结构，也不解释 valB/valC。
pub fn attr_entries_for_mask(mask: u32) -> impl Iterator<Item = &'static AttrEntry> {
    ATTR_ENTRIES
        .iter()
        .filter(move |e| mask & (1u32 << (e.bit & 31)) != 0)
}

// ---------------------------------------------------------------------------
// 第五面：属性 token → 关键字名映射（E-0079，消费 E-0069 名单 + E-0086 字典）。
// ---------------------------------------------------------------------------

/// .rdata token→显示名字典表基址（E-0079 活档直读定案：78 条 × 24B，每条
/// **三个** `{名指针@+j*8, 列值@+j*8+4}` 对（j=0..2），共 234 槽，列值域
/// 0x101..0x1ea 严格连续 +1；**列值 = 词法 token + 1**（154 属性名 + 抽查锚
/// 全体均匀 +1 互证）——勘误 E-0011「{名1,token,名2}/名2=token+1/每条+3」与
/// E-0086「存值 T=名2 的 token、名1=T−1」的 2 槽错读：彼等口径恰好把 +1 位移
/// 抵消回词法域，token 结论不受影响、布局描述失效。条目 0 为三标签行
/// 'Literal Long/Float/String'（列值 0x101..0x103 = 词法字面量类显示名）。
pub const ATTR_DICT_VA: u32 = 0x6f95_8634;
/// 字典条目步进（字节）。
pub const ATTR_DICT_STRIDE: u32 = 24;
/// 字典条目数（每条 3 槽，见 [`ATTR_DICT_SLOTS`]）。
pub const ATTR_DICT_COUNT: u32 = 78;
/// 字典总槽位（名↔列值对），= 列值域宽度 0x101..0x1ea。
pub const ATTR_DICT_SLOTS: u32 = 234;

/// 154 个去重属性 token 的关键字名，按 token 升序（二分查询前提，测试另有
/// 严格升序断言）。
///
/// 名单源 E-0069：DFA trie 全接受串枚举 ∩ .rdata 字典 = 154/154 回环；
/// [`ATTR_ENTRIES`] 170 条共 154 个去重 token，全员有名（无名=零）。机械提取自
/// evidence/summaries/e0069-named-attr-map.txt 第三节（非手录），与冻结
/// Game.dll 字典表逐条活档互证见 tests/framedef_e0079.rs。
pub const ATTR_TOKEN_NAMES: &[(u32, &str)] = &[
    (0x117, "Frame"),
    (0x119, "Texture"),
    (0x11a, "String"),
    (0x11c, "Alpha"),
    (0x11f, "UseActiveContext"),
    (0x120, "Backdrop"),
    (0x121, "BackdropBackground"),
    (0x122, "BackdropTileBackground"),
    (0x123, "BackdropBackgroundInsets"),
    (0x124, "BackdropCornerFile"),
    (0x125, "BackdropCornerFlags"),
    (0x126, "BackdropCornerSize"),
    (0x127, "BackdropBackgroundSize"),
    (0x128, "BackdropLeftFile"),
    (0x129, "BackdropTopFile"),
    (0x12a, "BackdropRightFile"),
    (0x12b, "BackdropBottomFile"),
    (0x12c, "BackdropHalfSides"),
    (0x12d, "BackdropBlendAll"),
    (0x12e, "BackdropEdgeFile"),
    (0x12f, "BackdropMirrored"),
    (0x130, "BackgroundArt"),
    (0x131, "SpriteCamera"),
    (0x132, "SpriteScale"),
    (0x133, "ButtonText"),
    (0x134, "ButtonPushedTextOffset"),
    (0x135, "Camera"),
    (0x13c, "ChatDisplayScrollBar"),
    (0x13d, "ChatDisplayEditBox"),
    (0x13e, "ChatDisplayLineHeight"),
    (0x13f, "ChatDisplayBorderSize"),
    (0x140, "ListButtonBorderSize"),
    (0x141, "Checked"),
    (0x142, "CheckBoxCheckHighlight"),
    (0x143, "CheckBoxDisabledCheckHighlight"),
    (0x145, "ControlArt"),
    (0x146, "ControlStyle"),
    (0x147, "ControlBackdrop"),
    (0x148, "ControlPushedBackdrop"),
    (0x149, "ControlDisabledBackdrop"),
    (0x14a, "ControlDisabledPushedBackdrop"),
    (0x14b, "ControlFocusHighlight"),
    (0x14c, "ControlMouseOverHighlight"),
    (0x14d, "ControlShortcutKey"),
    (0x151, "CursorSprite"),
    (0x152, "DecorateFileNames"),
    (0x153, "DialogBackdrop"),
    (0x154, "DialogOkButton"),
    (0x155, "DialogCancelButton"),
    (0x156, "Dimensions"),
    (0x157, "DoNotRegisterName"),
    (0x158, "EditBorderSize"),
    (0x159, "EditCursorColor"),
    (0x15a, "EditText"),
    (0x15b, "EditTextColor"),
    (0x15c, "EditTextOffset"),
    (0x15d, "EditTextFrame"),
    (0x15e, "EditTextHeight"),
    (0x15f, "EditMaxChars"),
    (0x160, "EditSetFocus"),
    (0x161, "EditHighlightInitial"),
    (0x162, "EditHighlightColor"),
    (0x169, "FogList"),
    (0x16b, "Font"),
    (0x16c, "FontColor"),
    (0x16d, "FontHeight"),
    (0x16e, "FontHighlightColor"),
    (0x16f, "FontDisabledColor"),
    (0x170, "FontJustificationH"),
    (0x171, "FontJustificationV"),
    (0x172, "FontJustificationOffset"),
    (0x173, "FontShadowColor"),
    (0x174, "FontShadowOffset"),
    (0x17b, "FontFlags"),
    (0x17c, "FontCharSpacing"),
    (0x17d, "FrameFont"),
    (0x17e, "FrameStyle"),
    (0x17f, "GridInsets"),
    (0x180, "Height"),
    (0x181, "HighlightColor"),
    (0x182, "HighlightType"),
    (0x183, "HighlightAlphaFile"),
    (0x184, "HighlightAlphaMode"),
    (0x185, "HighlightOutlineOffset"),
    (0x186, "HighlightZPos"),
    (0x187, "HighlightBorderSize"),
    (0x188, "HitRectInsets"),
    (0x189, "ID"),
    (0x18c, "Layer"),
    (0x18d, "LayerStyle"),
    (0x191, "LightList"),
    (0x197, "ListBoxItem"),
    (0x19a, "ListBoxBorder"),
    (0x19b, "ListBoxStyle"),
    (0x19c, "ListBoxItemHeight"),
    (0x19d, "ListBoxScrollBar"),
    (0x19e, "SelectedColor"),
    (0x19f, "FocusColor"),
    (0x1a0, "MenuItemHeight"),
    (0x1a1, "MenuTextHighlightColor"),
    (0x1a2, "MenuFontHeight"),
    (0x1a3, "MenuBorder"),
    (0x1a4, "MenuItem"),
    (0x1a5, "MessageFrameInsets"),
    (0x1a6, "MessageFrameStyle"),
    (0x1a7, "MessageFrameGap"),
    (0x1ac, "PopupTitleFrame"),
    (0x1ad, "PopupArrowFrame"),
    (0x1ae, "PopupMenuFrame"),
    (0x1af, "PopupButtonInset"),
    (0x1b0, "ScrollBarIncButtonArt"),
    (0x1b1, "ScrollBarIncButtonFrame"),
    (0x1b2, "ScrollBarDecButtonArt"),
    (0x1b3, "ScrollBarDecButtonFrame"),
    (0x1b4, "RadioItem"),
    (0x1b5, "MaxScroll"),
    (0x1b6, "MinScroll"),
    (0x1b7, "SetAllPoints"),
    (0x1b8, "SetPoint"),
    (0x1c3, "SliderThumbButtonArt"),
    (0x1c4, "SliderMinValue"),
    (0x1c5, "SliderMaxValue"),
    (0x1c6, "SliderStepSize"),
    (0x1c7, "SliderInitialValue"),
    (0x1c8, "SliderLayoutHorizontal"),
    (0x1c9, "SliderLayoutVertical"),
    (0x1ca, "SliderIsContinuous"),
    (0x1cb, "SliderThumbButtonFrame"),
    (0x1cc, "TextAreaScrollBar"),
    (0x1cd, "TextAreaLineHeight"),
    (0x1ce, "TextAreaLineGap"),
    (0x1cf, "TextAreaInset"),
    (0x1d0, "TextAreaMaxLines"),
    (0x1d1, "Values"),
    (0x1d2, "StatusBarSprite"),
    (0x1d3, "TextMode"),
    (0x1d4, "TabFocusPush"),
    (0x1d5, "TabFocusDefault"),
    (0x1d6, "TabFocusNext"),
    (0x1d7, "TabFocusCurrent"),
    (0x1d8, "Text"),
    (0x1d9, "TextLength"),
    (0x1db, "ToolTip"),
    (0x1de, "UseBackdrop"),
    (0x1df, "UseHighlight"),
    (0x1e0, "Width"),
    (0x1e2, "DisabledTexture"),
    (0x1e3, "NormalTexture"),
    (0x1e4, "PushedTexture"),
    (0x1e5, "CheckedTexture"),
    (0x1e6, "BarTexture"),
    (0x1e7, "DisabledText"),
    (0x1e8, "NormalText"),
    (0x1e9, "HighlightText"),
];

/// 查属性 token 的关键字名（154 去重 token 全员有名）。语句级关键字
/// （INHERITS/WITHCHILDREN 等）不在属性注册表，本表不载——它们的字典裁决
/// 锚见 tests/framedef_e0079.rs。
pub fn attr_token_name(token: u32) -> Option<&'static str> {
    ATTR_TOKEN_NAMES
        .binary_search_by_key(&token, |&(t, _)| t)
        .ok()
        .map(|i| ATTR_TOKEN_NAMES[i].1)
}

// ---------------------------------------------------------------------------
// 第六面：属性值读法族（E-0103，消费 E-0083 + E-0085 + E-0100 + E-0097）。
// ---------------------------------------------------------------------------

/// 属性值读法族——「每属性名 → 值读法」映射的族维度（E-0103）。
///
/// 分类判据全部机械可溯（tests/framedef_e0103.rs 以 E-0085 §五处理器→被调联表
/// 的被调集逐条复算对合）：
/// - 读取原语集（E-0085 事实①值读取五族）：`EXPECT`(f860/f890)、`RD_FLOAT`(f8b0：
///   0x101 浮点直采/0x100 整转浮)、`RD_STRING`(f9c0：0x102)、`RD_RAW`(f950→f910，
///   E-0100 事实①：仅整型字面量 0x100)、`NEXT`(fcf0 语句值读取原语，探测用)；
/// - 文法锚被调：`COLRD`(0x6f087fa0 颜色四值读取)、`ANCHOR`(0x6f0729c0 锚点槽扫)、
///   `ENUMTBL`（token 键 0x6f0812d0/0x6f081900/0x6f0819d0/0x6f088c60，名键
///   0x6f08a1e0/0x6f08a6e0/0x6f08a7a0——152 行表「名查表 Ordinal_508」）、
///   `ITEM_TEX`/`ITEM_TEX_AM`(0x6f07e000/0x6f07e240 纹理条目)、四块体
///   `BLOCK_{TEX,FONT,SPRITE,LAYER}`(b2c0/b770/c990/c640)、`INHERIT_APPLY`
///   (0x6f07c2b0)、`MENUHASH`(0x6f08ba30)、`SCOPE_CHK`(0x6f086e30/0x6f088990)；
/// - 存储元数（E-0085 setter 家族 SET2/MASK_SET2=2 值、SET4/MASK_SET4=4 值；
///   E-0083 §二形状列「存 [...] ×N」）定 Floats2/Floats4。
///
/// 两行以内联语句 case 文法为锚（E-0085 §三 b770 case 同名定案，处理器自身无
/// 表调被调）：0x6f08e400（t32 FontShadowColor 0x173，同名 case=颜色文法）→
/// Color；0x6f08e360（t32 FontJustificationH 0x170，同名 case=JustH token 枚举）
/// → EnumByToken。其余 104 行纯被调集机械派生。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AttrReadFamily {
    /// 无值旗标：被调仅 `EXPECT`（E-0083 事实③旗标类恒置 1；属性出现即置位）。
    Flag,
    /// 无型约束原始读取：`RD_RAW` 独占（f950→f910；E-0100 事实①仅整型字面量
    /// 0x100，语料面必须整数——语料断言见 tests/framedef_e0103.rs）。
    Raw,
    /// 单浮点：`RD_FLOAT` 独占且单值存储（0x101 浮点/0x100 整转浮，E-0085 f8b0）。
    Float,
    /// 两浮点：`RD_FLOAT` + 二值存储（SET2/MASK_SET2 或 E-0083 存×2）。
    Floats2,
    /// 四浮点：`RD_FLOAT` + 四值存储（SET4/MASK_SET4 或 E-0083 存×4；insets 形）。
    Floats4,
    /// 颜色文法 `R,G,B[,A]`（E-0085 事实②：3×ReadFloat+探测非','才消费第 4 值、
    /// A 缺省 1.0、逐字节 ARGB 包）。判据：`COLRD` 调用（E-0100 ⑦唯一调用点）
    /// 或 `RD_FLOAT`+`NEXT`+四值存储组合，或同名 b770 case 颜色锚（0x6f08e400）。
    Color,
    /// SetPoint 文法（E-0085 事实②；E-0097 raw 裁决五值 `锚, "帧名", 锚, x, y`、
    /// 锚经 ANCHOR 槽扫）。判据：`ANCHOR`(0x6f0729c0) 调用。
    SetPoint,
    /// 单串：`RD_STRING` 独占（0x102 字面量）。
    Str,
    /// 串+height 浮点（Font 文法；E-0085 §三 b770 case 0x16b「串+height」、
    /// 『Error, font name needed!』）。判据：`RD_FLOAT`+`RD_STRING` 组合且无
    /// ANCHOR/RD_RAW（成员：0x16b Font(t32)——文法定案锚；0x17d FrameFont(t1)——
    /// 同读取原语集，其 STRSET_FLAG 三参存储的其余参数语义未决，见详情档）。
    Font,
    /// 名查枚举：`RD_STRING` + 名比对表（E-0100 事实⑤：TextMode
    /// NONE/TOOLTIPONLY/PERMANENT、HighlightAlphaMode 六名、HighlightType 三名；
    /// 152 行表「名查表 Ordinal_508」）。
    EnumByName,
    /// token 查枚举：`NEXT` 直读 token + {token→值} 表（E-0100 事实⑤：
    /// MessageFrameStyle 0→0x1a8/1→0x1a9/2→0x1aa、JustH 0x178/0x179/0x17a→0/1/2、
    /// JustV 0x175/0x176/0x177→0/1/2）或 NEXT-only 内联比对（0x6f08e360，
    /// 同名 b770 case 0x170 锚；内联分支值未 dump，未决）。
    EnumByToken,
    /// 纹理条目文法 `[0x1ab 名] 串[,串]`（E-0085 §三：条目名 intern、串 scope
    /// 查命中复用/未中新对象）。判据：`ITEM_TEX`(e000)/`ITEM_TEX_AM`(e240) 调用
    /// （AM 变体含 DISABLE/BLEND/ALPHAKEY/ADD alpha 试探）。
    TexEntry,
    /// 块语句文法：处理器含四块体之一（E-0085 §三：b2c0 Backdrop/b770 Font+Text/
    /// c990 Sprite/c640 Layer）。成员：Backdrop(t1/t27)→b2c0、String(t1/t27)→b770、
    /// Layer(t27)→c640、Texture(t1/t27)→c990（E-0097 语料仲裁 corpus
    /// Texture→c990、String→b770 与被调集一致；b2c0 输入种属语料未现）。
    Block,
    /// INHERITS 模板施加（E-0085 §三 INHERIT_APPLY 0x6f07c2b0；Frame t1/t27）。
    Inherit,
    /// ListBoxItem 复合文法（E-0100 事实⑤：串+ADDEND(0x198)→-2/ADDBEGINNING
    /// (0x199)→-1/缺省 0 + SCOPE_CHK scope 引用）。专属 0x6f089870。
    ListItem,
    /// MenuItem 复合文法（E-0085 §四 MENUHASH：8B 节点 {Ordinal_507 intern 串, 值}
    /// + RD_RAW/RD_STRING）。专属 0x6f08bd80。
    MenuItem,
    /// 复合文法（多读取原语组合且逐体分段文法未在 E-0085/E-0100 定案——
    /// Camera 0x6f073c20/FogList 0x6f074280/LightList 0x6f0746b0 三体，未决项）。
    Compound,
}

/// 106 个唯一属性处理器 → 值读法族（按 fnA 升序，二分查询前提）。
///
/// 数据源：E-0085 §五处理器→被调联表（106 行全量）逐行判读 + E-0083 §二形状列
/// （存 ×N）+ E-0100 事实⑤（枚举七表键型）+ E-0085 §三（颜色/锚点/SetPoint/
/// 纹理条目/四块体文法）。每行注释载被调集判据；逐行机械复算对合见
/// tests/framedef_e0103.rs（E-0085 被调集位编解码 → 派生规则 → 与本表对合）。
///
/// 族直方图（处理器级 106）：Flag 8/Raw 9/Float 18/Floats2 7/Floats4 4/Color 6/
/// Str 28/Font 2/EnumByName 3/EnumByToken 4/TexEntry 5/SetPoint 2/Block 4/
/// Inherit 1/ListItem 1/MenuItem 1/Compound 3。按 [`ATTR_ENTRIES`] 170 条 join 的
/// 条目级直方图：Flag 20/Raw 9/Float 30/Floats2 9/Floats4 4/Color 12/Str 52/
/// Font 2/EnumByName 3/EnumByToken 4/TexEntry 9/SetPoint 2/Block 7/Inherit 2/
/// ListItem 1/MenuItem 1/Compound 3。
pub const ATTR_HANDLER_READ_FAMILIES: &[(u32, AttrReadFamily)] = &[
    // Backdrop t1/t27：[SET1, BLOCK_TEX b2c0]——Backdrop 块文法（E-0085 §三）。
    (0x6f07_3b30, AttrReadFamily::Block),
    // DoNotRegisterName/UseActiveContext：[EXPECT]——旗标（E-0083 事实③）。
    (0x6f07_3b60, AttrReadFamily::Flag),
    // ID：[EXPECT, RD_RAW]——无型原始读取（E-0100 ①仅整型字面量）。
    (0x6f07_3bc0, AttrReadFamily::Raw),
    // Camera：[EVENTREG, EXPECT, RD_FLOAT, NEXT, ERR_DUP]——复合分段文法未定案（未决）。
    (0x6f07_3c20, AttrReadFamily::Compound),
    // SetAllPoints/TabFocusDefault/TabFocusCurrent/DecorateFileNames/TabFocusPush：
    // [EXPECT]——token-switch 五条目旗标恒置 1（E-0083 事实③）。
    (0x6f07_3ee0, AttrReadFamily::Flag),
    // Width/Height t1：[MASK_SET1×2, EXPECT, RD_FLOAT]——单浮点。
    (0x6f07_4010, AttrReadFamily::Float),
    // Alpha t1：[MASK_SET1, EXPECT, RD_RAW]。
    (0x6f07_40b0, AttrReadFamily::Raw),
    // FrameStyle/CursorSprite/ToolTip/LayerStyle/TabFocusNext：[NAMEVAL×2, STRSET×3,
    // EXPECT, RD_STRING]——读取面仅串。
    (0x6f07_4130, AttrReadFamily::Str),
    // FogList：[TMPL_GET, INTERN, HASHLOOK, EXPECT×2, RD_FLOAT, RD_RAW, RD_STRING,
    // NEXT]——三读取原语复合，分段文法未定案（未决）。
    (0x6f07_4280, AttrReadFamily::Compound),
    // String t1/t27：[ARRPUSH, BLOCK_FONT b770]——String 块文法（E-0097 语料仲裁
    // corpus String→b770）。
    (0x6f07_4540, AttrReadFamily::Block),
    // Frame t1/t27：[INHERIT_APPLY 0x6f07c2b0]——INHERITS 施加（E-0085 §三）。
    (0x6f07_4570, AttrReadFamily::Inherit),
    // FrameFont t1：[NAMEVAL, STRSET_FLAG, EXPECT, RD_FLOAT, RD_STRING]——串+浮点
    // （Font 文法族；三参存储其余参数未决）。
    (0x6f07_4590, AttrReadFamily::Font),
    // LightList：[ARRLIGHT, EXPECT, RD_FLOAT, RD_RAW, NEXT]——复合（未决）。
    (0x6f07_46b0, AttrReadFamily::Compound),
    // SetPoint t1：[NODE_NEW, ANCHOR 0x6f0729c0, EXPECT, RD_FLOAT, RD_STRING, NEXT]
    // ——SetPoint 文法（E-0097 五值裁决）。
    (0x6f07_4ad0, AttrReadFamily::SetPoint),
    // SetAllPoints/DecorateFileNames t27：[EXPECT]——旗标。
    (0x6f07_4c20, AttrReadFamily::Flag),
    // Width/Height t27：[SET1×2, EXPECT, RD_FLOAT]。
    (0x6f07_4c80, AttrReadFamily::Float),
    // HitRectInsets t27：[SET4, EXPECT, RD_FLOAT]——四浮点。
    (0x6f07_4d00, AttrReadFamily::Floats4),
    // Alpha t27：[SET1, EXPECT, RD_RAW]。
    (0x6f07_4d90, AttrReadFamily::Raw),
    // Layer t27：[BLOCK_LAYER c640]——Layer 值文法 INT0..4|名 + 块语句（E-0085 §三）。
    (0x6f07_4e10, AttrReadFamily::Block),
    // SetPoint t27：[NODE_NEW, ANCHOR, EXPECT, RD_FLOAT, RD_STRING, NEXT]。
    (0x6f07_4e30, AttrReadFamily::SetPoint),
    // Texture t1/t27：[ARRPUSH, BLOCK_SPRITE c990]——Sprite 块文法（E-0097 语料
    // 仲裁 corpus Texture→c990）。
    (0x6f07_4f80, AttrReadFamily::Block),
    // UseBackdrop t27：[SET1, INHERIT_RESOLVE, EXPECT, RD_STRING]——读取面仅串
    // （INHERIT_RESOLVE 为模板名解析消费面，非读取原语）。
    (0x6f07_4fb0, AttrReadFamily::Str),
    // UseHighlight t27：[TEXHASH, ITEM_TEX_AM e240]——纹理条目文法（带 alpha 变体）。
    (0x6f07_5030, AttrReadFamily::TexEntry),
    // ControlArt t2：[EXPECT, RD_STRING, STRSET_CLEAR]。
    (0x6f08_0a80, AttrReadFamily::Str),
    // ControlBackdrop 族四条目：[EXPECT, RD_STRING, STRSET_CLEAR×4]。
    (0x6f08_0ac0, AttrReadFamily::Str),
    // ControlFocusHighlight/ControlMouseOverHighlight：[EXPECT, RD_STRING, STRSET_CLEAR×2]。
    (0x6f08_0b50, AttrReadFamily::Str),
    // ControlShortcutKey：[EXPECT, RD_STRING]。
    (0x6f08_0bb0, AttrReadFamily::Str),
    // ControlStyle：[EXPECT, RD_STRING, NAMEVAL(AUTODOWN 校验面)]。
    (0x6f08_0c30, AttrReadFamily::Str),
    // BackgroundArt t4：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_0f90, AttrReadFamily::Str),
    // SpriteCamera t4：[EXPECT, RD_RAW]。
    (0x6f08_0fe0, AttrReadFamily::Raw),
    // SpriteScale t4：[EXPECT, RD_FLOAT]。
    (0x6f08_1040, AttrReadFamily::Float),
    // MessageFrameGap t5：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_1380, AttrReadFamily::Float),
    // MessageFrameStyle t5：[EXPECT, ERRLIC, NEXT, ENUMTBL 0x6f0812d0 token 键,
    // MASK_SET1]——token 查枚举（E-0100 ⑤：0→0x1a8/1→0x1a9/2→0x1aa）。
    (0x6f08_13e0, AttrReadFamily::EnumByToken),
    // FontColor/FontHighlightColor/FontDisabledColor/FontShadowColor t6：
    // [EXPECT, RD_FLOAT, NEXT, MASK_SET4×4]——颜色文法（探测第 4 值）。
    (0x6f08_1a60, AttrReadFamily::Color),
    // FontFlags t6：[EXPECT, RD_STRING, NAMEVAL(FIXEDSIZE 校验面)]。
    (0x6f08_1c30, AttrReadFamily::Str),
    // FontCharSpacing/FontHeight t6：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_1c90, AttrReadFamily::Float),
    // FontJustificationH t6：[EXPECT, ERRLIC, NEXT, ENUMTBL 0x6f081900 token 键,
    // MASK_SET1]——token 查枚举（E-0100 ⑤：0x178/0x179/0x17a→0/1/2）。
    (0x6f08_1d30, AttrReadFamily::EnumByToken),
    // FontJustificationV t6：[EXPECT, ERRLIC, NEXT, ENUMTBL 0x6f0819d0, MASK_SET1]
    // ——token 查枚举（0x175/0x176/0x177→0/1/2）。
    (0x6f08_1de0, AttrReadFamily::EnumByToken),
    // FontJustificationOffset/FontShadowOffset t6：[EXPECT, RD_FLOAT, MASK_SET2×2]
    // ——两浮点。
    (0x6f08_1e90, AttrReadFamily::Floats2),
    // Text t6：[EXPECT, RD_STRING, INTERN]。
    (0x6f08_1f50, AttrReadFamily::Str),
    // BackdropBackgroundInsets t7：[EXPECT, RD_FLOAT, SET4]——四浮点。
    (0x6f08_3540, AttrReadFamily::Floats4),
    // BackdropBackgroundSize t7：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_35f0, AttrReadFamily::Float),
    // BackdropCornerFlags t7：[EXPECT, RD_STRING, NAMEVAL(角旗 8 名校验面)]。
    (0x6f08_3650, AttrReadFamily::Str),
    // BackdropCornerSize t7：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_36a0, AttrReadFamily::Float),
    // BackdropTileBackground/HalfSides/BlendAll/Mirrored t7：[EXPECT]——旗标。
    (0x6f08_3700, AttrReadFamily::Flag),
    // BackdropBackground/CornerFile/LeftFile/TopFile/RightFile/BottomFile/EdgeFile
    // t7：[EXPECT, RD_STRING, STRSET_CLEAR, STRSET_FLAG, STRSET_CLEAR×2, STRSET_FLAG×3]。
    (0x6f08_37d0, AttrReadFamily::Str),
    // ButtonText t8：[RCASSIGN, EXPECT, RD_STRING]。
    (0x6f08_41a0, AttrReadFamily::Str),
    // ButtonPushedTextOffset t8：[EXPECT, RD_FLOAT, SET2]——两浮点。
    (0x6f08_41f0, AttrReadFamily::Floats2),
    // Checked t9：[EXPECT]——旗标（thin 形状，E-0083 §二）。
    (0x6f08_47b0, AttrReadFamily::Flag),
    // CheckBoxCheckHighlight/DisabledCheckHighlight：[EXPECT, RD_STRING, STRSET_CLEAR×2]。
    (0x6f08_47f0, AttrReadFamily::Str),
    // EditSetFocus/EditHighlightInitial：[EXPECT]——旗标。
    (0x6f08_4f50, AttrReadFamily::Flag),
    // EditTextColor/EditCursorColor/EditHighlightColor t10：[EXPECT, RD_FLOAT, NEXT,
    // MASK_SET4×3]——颜色文法（E-0085 事实④「三组颜色四元组」值域互证）。
    (0x6f08_4fb0, AttrReadFamily::Color),
    // EditBorderSize/EditTextHeight t10：[EXPECT, RD_FLOAT, MASK_SET1×2]。
    (0x6f08_51e0, AttrReadFamily::Float),
    // EditMaxChars t10：[EXPECT, RD_RAW, MASK_SET1]。
    (0x6f08_5270, AttrReadFamily::Raw),
    // EditText t10：[EXPECT, RD_STRING, INTERN]。
    (0x6f08_52b0, AttrReadFamily::Str),
    // EditTextFrame t10：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_52f0, AttrReadFamily::Str),
    // EditTextOffset t10：[EXPECT, RD_FLOAT, MASK_SET2]——两浮点。
    (0x6f08_5330, AttrReadFamily::Floats2),
    // SliderLayoutHorizontal/Vertical/IsContinuous t11：[EXPECT]——旗标。
    (0x6f08_5890, AttrReadFamily::Flag),
    // SliderMinValue/MaxValue/StepSize/InitialValue t11：[EXPECT, RD_FLOAT, MASK_SET1×4]。
    (0x6f08_5930, AttrReadFamily::Float),
    // SliderThumbButtonFrame/ThumbButtonArt t11：[EXPECT, RD_STRING, STRSET×2]。
    (0x6f08_5a30, AttrReadFamily::Str),
    // MaxScroll/MinScroll t12：[EXPECT, RD_FLOAT, MASK_SET2×2]——两浮点。
    (0x6f08_5e80, AttrReadFamily::Floats2),
    // ScrollBarInc/DecButtonArt/Frame 四条目 t13：[EXPECT, RD_STRING, STRSET×4]。
    (0x6f08_64c0, AttrReadFamily::Str),
    // RadioItem t14：[EXPECT, RD_STRING, ERRLIC, SCOPE_CHK]——读取面仅串。
    (0x6f08_7a20, AttrReadFamily::Str),
    // SelectedColor/FocusColor t15：[COLRD 0x6f087fa0, MASK_SET4×2]——颜色文法
    // 显式调用（E-0100 ⑦唯一调用点 0x6f088125；门控位恒 0 防御位）。
    (0x6f08_80f0, AttrReadFamily::Color),
    // ListBoxBorder t16：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_9810, AttrReadFamily::Float),
    // ListBoxItem t16：[EXPECT, RD_STRING, ERRLIC, NEXT, SCOPE_CHK, ENUMTBL 0x6f088c60]
    // ——复文法：串+ADDEND/ADDBEGINNING token+scope（E-0100 ⑤：0x198→-2/0x199→-1）。
    (0x6f08_9870, AttrReadFamily::ListItem),
    // ListBoxItemHeight t16：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_99a0, AttrReadFamily::Float),
    // ListBoxScrollBar t16：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_9a00, AttrReadFamily::Str),
    // ListBoxStyle t16：[EXPECT, RD_STRING, NAMEVAL(MULTISELECT 校验面)]。
    (0x6f08_9a40, AttrReadFamily::Str),
    // StatusBarSprite t17：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_a250, AttrReadFamily::Str),
    // TextMode t17：[EXPECT, RD_STRING, ENUMTBL 0x6f08a1e0 名键, MASK_SET1]——名查
    // 枚举（E-0100 ⑤：NONE/TOOLTIPONLY/PERMANENT→0/1/2）。
    (0x6f08_a290, AttrReadFamily::EnumByName),
    // Values t17：[EXPECT, RD_FLOAT, MASK_SET2]——两浮点。
    (0x6f08_a300, AttrReadFamily::Floats2),
    // HighlightAlphaFile t18：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_aa40, AttrReadFamily::Str),
    // HighlightAlphaMode t18：[EXPECT, RD_STRING, ENUMTBL 0x6f08a6e0 名键, SET1]
    // ——名查枚举（E-0100 ⑤六名全表 DISABLE..MODULATE2X→0..5）。
    (0x6f08_aae0, AttrReadFamily::EnumByName),
    // HighlightBorderSize t18：[EXPECT, RD_RAW, MASK_SET1]。
    (0x6f08_ab40, AttrReadFamily::Raw),
    // HighlightColor t18：[EXPECT, RD_FLOAT, NEXT, MASK_SET4]——颜色文法。
    (0x6f08_ab90, AttrReadFamily::Color),
    // HighlightOutlineOffset t18：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_ac50, AttrReadFamily::Float),
    // HighlightType t18：[EXPECT, RD_STRING, ENUMTBL 0x6f08a7a0 名键, SET1]——名查
    // 枚举（OUTLINE/SHADE/FILETEXTURE→1/2/3）。
    (0x6f08_acb0, AttrReadFamily::EnumByName),
    // HighlightZPos t18：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_ad10, AttrReadFamily::Float),
    // BackgroundArt t19：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_b0c0, AttrReadFamily::Str),
    // DialogBackdrop/DialogOkButton/DialogCancelButton t20：[EXPECT, RD_STRING,
    // STRSET_CLEAR×3]。
    (0x6f08_b690, AttrReadFamily::Str),
    // MenuItemHeight/MenuFontHeight/MenuBorder t21：[EXPECT, RD_FLOAT, MASK_SET1×3]。
    (0x6f08_bcf0, AttrReadFamily::Float),
    // MenuItem t21：[EXPECT, RD_RAW, RD_STRING, MENUHASH 0x6f08ba30]——复文法
    // （8B 节点 {intern 串, 值}，E-0085 §四 MENUHASH）。
    (0x6f08_bd80, AttrReadFamily::MenuItem),
    // MenuTextHighlightColor t21：[EXPECT, RD_FLOAT, NEXT, MASK_SET4]——颜色文法。
    (0x6f08_be70, AttrReadFamily::Color),
    // PopupButtonInset t22：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_c690, AttrReadFamily::Float),
    // PopupTitleFrame/PopupArrowFrame/PopupMenuFrame t22：[EXPECT, RD_STRING, STRSET×3]。
    (0x6f08_c6f0, AttrReadFamily::Str),
    // ChatDisplayLineHeight/BorderSize t23：[EXPECT, RD_FLOAT, MASK_SET1×2]。
    (0x6f08_cca0, AttrReadFamily::Float),
    // ChatDisplayScrollBar/ChatDisplayEditBox t23：[EXPECT, RD_STRING, STRSET×2]。
    (0x6f08_cd30, AttrReadFamily::Str),
    // TextAreaLineHeight/LineGap/Inset t24：[EXPECT, RD_FLOAT, MASK_SET1×3]。
    (0x6f08_d0c0, AttrReadFamily::Float),
    // TextAreaScrollBar t24：[EXPECT, RD_STRING, STRSET]。
    (0x6f08_d170, AttrReadFamily::Str),
    // TextAreaMaxLines t24：[EXPECT, RD_RAW, MASK_SET1]。
    (0x6f08_d1d0, AttrReadFamily::Raw),
    // ListButtonBorderSize t25：[EXPECT, RD_FLOAT, MASK_SET1]。
    (0x6f08_d510, AttrReadFamily::Float),
    // Dimensions t28：[EXPECT, RD_RAW]——无型原始读取（E-0083 存 [0x130,0x134]×2）。
    (0x6f08_d6d0, AttrReadFamily::Raw),
    // GridInsets t28：[EXPECT, RD_FLOAT]——四浮点（E-0083 存 [0x138,0x13c,0x140,0x144]×4）。
    (0x6f08_d720, AttrReadFamily::Floats4),
    // DisabledText/NormalText/HighlightText t29：[ITEM_TEX e000, ERRLIC]——纹理条目
    // 文法（E-0085 §三：[0x1ab 名] 串[,串]）。
    (0x6f08_dab0, AttrReadFamily::TexEntry),
    // DisabledTexture/NormalTexture/PushedTexture t29：[ITEM_TEX_AM e240]——纹理
    // 条目文法（带 alpha 变体）。
    (0x6f08_db40, AttrReadFamily::TexEntry),
    // ButtonPushedTextOffset t29：[EXPECT, RD_FLOAT]——两浮点（E-0083 存
    // [0x148,0x14c]×2）。
    (0x6f08_dbb0, AttrReadFamily::Floats2),
    // Checked t30：[EXPECT]——旗标。
    (0x6f08_dea0, AttrReadFamily::Flag),
    // CheckedTexture t30：[ITEM_TEX_AM]——纹理条目文法。
    (0x6f08_dee0, AttrReadFamily::TexEntry),
    // BarTexture t31：[ITEM_TEX_AM]——纹理条目文法。
    (0x6f08_e050, AttrReadFamily::TexEntry),
    // Font t32：[RCASSIGN, EXPECT, RD_FLOAT, RD_STRING, ERRLIC]——串+height
    // （E-0085 §三 b770 case 0x16b 文法定案锚 + E-0079 ④ 0x16b=Font）。
    (0x6f08_e260, AttrReadFamily::Font),
    // MessageFrameInsets t32：[EXPECT, RD_FLOAT]——四浮点（E-0083 存
    // [0x130,0x134,0x138,0x13c]×4）。
    (0x6f08_e2f0, AttrReadFamily::Floats4),
    // FontJustificationH t32：[EXPECT, ERRLIC, NEXT]——NEXT-only 内联 token 枚举
    // （同名 b770 case 0x170 JustH 锚；E-0083 存 [0x160]×4=分支写同槽；内联分支值未 dump，未决）。
    (0x6f08_e360, AttrReadFamily::EnumByToken),
    // FontShadowColor t32：[EXPECT, RD_FLOAT, NEXT]——颜色文法（同名 b770 case
    // 0x173 颜色锚；E-0083 存 [0x154]×1=ARGB 包式单槽，E-0085 事实②包式互证）。
    (0x6f08_e400, AttrReadFamily::Color),
    // FontShadowOffset t32：[EXPECT, RD_FLOAT]——两浮点（E-0083 存 [0x158,0x15c]×2）。
    (0x6f08_e510, AttrReadFamily::Floats2),
    // TextLength t32：[EXPECT, RD_RAW]——无型原始读取（E-0085 事实①b770 case
    // 0x1d9 消费实证；E-0100 ①仅整型字面量）。
    (0x6f08_e580, AttrReadFamily::Raw),
];

/// 查处理器的值读法族（106 唯一处理器全量在表）。
pub fn attr_read_family(handler_va: u32) -> Option<AttrReadFamily> {
    ATTR_HANDLER_READ_FAMILIES
        .binary_search_by_key(&handler_va, |&(va, _)| va)
        .ok()
        .map(|i| ATTR_HANDLER_READ_FAMILIES[i].1)
}

/// 按属性名查读法族（154 得名属性全员可解）。
///
/// 同名属性可在多型注册（如 Width 于 t1/t27 各一条，处理器互异）；同名各注册的
/// 读法族在证据面一致（E-0083 表三同名行 join 本表逐名无冲突——tests/
/// framedef_e0103.rs 断言）。冲突（证据面不允许）返回 None。
pub fn attr_name_read_family(name: &str) -> Option<AttrReadFamily> {
    let token = ATTR_TOKEN_NAMES.iter().find(|(_, n)| *n == name)?.0;
    let mut family = None;
    for entry in ATTR_ENTRIES.iter().filter(|e| e.token == token) {
        let f = attr_read_family(entry.handler_va)?;
        match family {
            None => family = Some(f),
            Some(prev) if prev == f => {}
            _ => return None,
        }
    }
    family
}
