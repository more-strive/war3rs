//! glue 控件族静态契约（E-0108 产品化，摘要 `evidence/summaries/e0108-ctrl-family.txt`）。
//!
//! 八类控件——CGlue{Button,TextButton,CheckBox,PopupMenu,EditBox,ToolTip}War3 +
//! CSimpleGlueFrame + CScreenFrame——逐类静态契约：主/次 vtable（RTTI 三级字节链
//! TD→COL→vt 验证）、对象大小、父类链（基构造体内 vtable 写入点钉死）、覆写槽集、
//! 构造/析构、创建路径（派生表工厂或具名调用点）、行为横切锚（tooltip 串偏移 /
//! 点击音 / 贴图名表 / 缓存全局 / 事件类别键族）。
//!
//! 未取证面不实现（E-0108 未决①-⑦原样保留）：ToolTip/SGF/CScreenFrame 对象大小
//! （嵌入件归宿主类刀，[`ControlContract::size`] = `None` 不猜）；五基类槽位语义
//! 未逐体（仅编类名链+基构造）；PopupMenu/EditBox 内嵌子件构造侧赋值；0x40160064
//! 注册方；0x400b0068 上游；tooltip 助手 FUN_6f29f460/6f292290 内部体；FUN_6f293890
//! 业务身份。运行时行为（事件分发/IME/键盘）不在本表——逐槽语义见摘要 §4，消费侧
//! 接线归后续帧树运行时刀。

use crate::pe::PeImage;

/// 派生表 VA（E-0030/E-0108 双源复读：7 行 × 0x10B `{名串VA, 基名串VA, 工厂VA, 尾0}`）。
pub const DERIVATION_TABLE_VA: u32 = 0x6f95_17e8;
/// 派生表行数。
pub const DERIVATION_ROW_COUNT: usize = 7;
/// 派生表行字节数。
pub const DERIVATION_ROW_SIZE: usize = 0x10;

/// 次表（`@disp 0xb4` 多基形态）槽数（E-0064/E-0108 同构九槽族）。
pub const SUB_TABLE_SLOTS: u32 = 9;

/// 基线锚 vtable（E-0108 事实①，与 E-0074/E-0059/E-0064 全同值）。
pub mod baseline {
    /// CControl 主 vt（68 槽）。
    pub const CCONTROL_VT: u32 = 0x6f95_cbf4;
    pub const CCONTROL_SLOTS: u32 = 68;
    /// CFrame 主 vt（57 槽）。
    pub const CFRAME_VT: u32 = 0x6f95_a760;
    pub const CFRAME_SLOTS: u32 = 57;
    /// CSimpleFrame 主 vt（27 槽）。
    pub const CSIMPLEFRAME_VT: u32 = 0x6f95_c8a4;
    pub const CSIMPLEFRAME_SLOTS: u32 = 27;
    /// CListBoxWar3 主 vt（95 槽）。
    pub const CLISTBOX_VT: u32 = 0x6f97_6390;
    pub const CLISTBOX_SLOTS: u32 = 95;
}

/// 本刀新增事件类别键（E-0108 事实④/§5；编形 `0x40XX00YY`，与 E-0102 家族并集）。
pub mod event_key {
    /// CButtonFrame ctor 自注册键（键 1=键 2=0x40060064，槽2 原语 FUN_6f056af0；
    /// E-0015/E-0070 魔法常对的起源，E-0115 事实④同体）。
    pub const BUTTON_BASE_SELF: u32 = 0x4006_0064;
    /// Button/CheckBox/EditBox 槽3 激活族键。
    pub const CONTROL_ACTIVATE: u32 = 0x4009_0069;
    /// EditBox 载荷通道键（槽3 直存事件+0x24；上游未决⑤）。
    pub const EDITBOX_PAYLOAD: u32 = 0x400b_0068;
    /// PopupMenu 菜单族六键。
    pub const MENU_BASE: u32 = 0x4009_0064;
    pub const MENU_SELECT: u32 = 0x4009_0065;
    pub const MENU_OPEN: u32 = 0x4009_0066;
    pub const MENU_CLOSE: u32 = 0x4009_0067;
    pub const MENU_ITEM: u32 = 0x4009_006a;
    pub const POPUP_4013: u32 = 0x4013_0064;
    /// CScreenFrame 槽11 屏前渲染事件键（FUN_6f0566d0 查询→静态事件件
    /// 0x6fb6651c 组派发；观察者注册方未决④）。
    pub const SCREEN_PRE_RENDER: u32 = 0x4016_0064;
}

/// 行为横切锚函数/全局 VA（E-0108 §5）。
pub mod behavior {
    /// 槽34 按下起 tooltip（全库唯一直接构造 CGlueToolTipWar3 的函数，ctor 调用点
    /// 0x6f29f4cc 唯一 xref；内部体未决⑥）。**体内骨架**（E-0325 增补十二事实㊻
    /// A13–A17，2026-12-11 MENU-FOCUS8-W 补注）：242B＝alloc(0x17c, tag
    /// `CGlueToolTipWar3.cpp`, 行 0x4c, 0)→全局查询 `FUN_6f2c0920`→tooltip 创建体
    /// `FUN_6f288840`（alloc 0x1dc→ctor→**slot52 隐藏**→双锚点/`FUN_6f0a62a0`；其
    /// 唯一 caller＝本体）→SetText `FUN_6f0aa130`→虚调 `[vt+0xe4]`→**slot53 显示**
    /// `[vt+0xd4]`；函数级业务名与 tooltip 重建/刷新语境＝增补十二沿留1。
    pub const TOOLTIP_START: u32 = 0x6f29_f460;
    /// 槽35 抬起撤 tooltip。
    pub const TOOLTIP_STOP: u32 = 0x6f29_2290;
    /// Button/TextButton 槽59 点击音（E-0064 同址；E-0129 查找链首体）。
    pub const CLICK_SOUND: u32 = 0x6f33_b500;
    /// CheckBox 槽59 复选音。
    pub const CHECK_SOUND: u32 = 0x6f33_bc20;
    /// 槽2 观察者注册原语（E-0101/E-0115 事实③同体）。
    pub const OBSERVER_REGISTER: u32 = 0x6f05_6af0;
    /// 槽3 事件分发器基线（无覆写转发 this+0x20 对象其表+0xc；与
    /// [`super::overrides::SLOT3_BASELINE_VA`] 同值，E-0064/E-0108 两线）。
    pub const SLOT3_BASELINE: u32 = 0x6f09_b470;
    /// 当前屏全局（CScreenFrame 槽28 登记/槽29、27==this 才清；E-0059 落位）。
    pub const CURRENT_SCREEN_GLOBAL: u32 = 0x6fbb_a11c;
    /// 焦点全局（CheckBox 槽27 拆除失焦/E-0061 同址）。
    pub const FOCUS_GLOBAL: u32 = 0x6fbb_9d98;
    /// 活动 tooltip 引用计数件（ToolTip dtor 释放）。
    pub const ACTIVE_TOOLTIP_GLOBAL: u32 = 0x6fbe_5360;
}

/// 控件父类归族（E-0108 事实②，基构造体体内 vtable 写入点字节证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlParent {
    /// → CButtonFrame（基构造 FUN_6f0aaac0；ctor 即以 0x40060064 自注册进观察者表）。
    ButtonFrame,
    /// → CTextButtonFrame（FUN_6f0b2010）。
    TextButtonFrame,
    /// → CCheckBox（FUN_6f0ac180）。
    CheckBox,
    /// → CPopupMenu（FUN_6f0b37d0）。
    PopupMenu,
    /// → CEditBox（FUN_6f0ae290）。
    EditBox,
    /// → CFrame 直系（FUN_6f0a0b80；ToolTip 第三参=声音槽 0x251c、CScreenFrame=0）。
    Frame,
    /// → CSimpleFrame（FUN_6f0b8c00）。
    SimpleFrame,
}

/// 一条基类链记录（事实②六基类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseClass {
    pub class: &'static str,
    /// 基类主 vt（基构造体体内写入点）。
    pub vtable_va: u32,
    /// 基构造函数 VA。
    pub base_ctor_va: u32,
}

/// 六基类链（五控件基类 + CSimpleFrame）。
pub const BASE_CLASSES: [BaseClass; 6] = [
    BaseClass {
        class: "CButtonFrame",
        vtable_va: 0x6f95_b318,
        base_ctor_va: 0x6f0a_aac0,
    },
    BaseClass {
        class: "CTextButtonFrame",
        vtable_va: 0x6f95_bf60,
        base_ctor_va: 0x6f0b_2010,
    },
    BaseClass {
        class: "CCheckBox",
        vtable_va: 0x6f95_b884,
        base_ctor_va: 0x6f0a_c180,
    },
    BaseClass {
        class: "CPopupMenu",
        vtable_va: 0x6f95_c358,
        base_ctor_va: 0x6f0b_37d0,
    },
    BaseClass {
        class: "CEditBox",
        vtable_va: 0x6f95_bcbc,
        base_ctor_va: 0x6f0a_e290,
    },
    BaseClass {
        class: "CSimpleFrame",
        vtable_va: baseline::CSIMPLEFRAME_VT,
        base_ctor_va: 0x6f0b_8c00,
    },
];

impl ControlParent {
    /// 归族基类记录（`Frame` 归族无六基类表成员——CFrame 直系，基线锚见 [`baseline`]）。
    pub fn base_class(&self) -> Option<BaseClass> {
        let idx = match self {
            ControlParent::ButtonFrame => 0,
            ControlParent::TextButtonFrame => 1,
            ControlParent::CheckBox => 2,
            ControlParent::PopupMenu => 3,
            ControlParent::EditBox => 4,
            ControlParent::SimpleFrame => 5,
            ControlParent::Frame => return None,
        };
        Some(BASE_CLASSES[idx])
    }
}

/// 创建路径（E-0108 事实⑤）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Creation {
    /// 派生表工厂行（FDF `GLUE*` 类型经主表基型+派生表兜底通道，E-0030/E-0053 事实⑥）；
    /// ctor 全库唯一调用点=工厂内。
    Derivation { row: usize, factory: u32 },
    /// 派生表工厂行 + 工厂外第二创建点（Button：0x6f2938eb ∈ FUN_6f293890，业务身份未决⑦）。
    DerivationPlus {
        row: usize,
        factory: u32,
        second_caller: u32,
    },
    /// 无派生表行，具名调用点列表（ToolTip/SGF/CScreenFrame）。
    Callers(&'static [u32]),
}

/// 一类控件的静态契约（E-0108 事实①②③④⑤）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlContract {
    /// RTTI 类名（主表表尾 COL 链剥出）。
    pub class: &'static str,
    /// RTTI 原始修饰名（`.?AV…@@`）。
    pub rtti: &'static str,
    /// 主 vtable VA。
    pub main_vt: u32,
    /// 主表槽数。
    pub main_slots: u32,
    /// 次表 VA（`@disp 0xb4` 多基九槽族）；`None` = 无次表（SGF 单继承 CSimpleFrame 形）。
    pub sub_vt: Option<u32>,
    /// 对象大小（工厂分配尺寸）；`None` = 未决①（嵌入件归宿主类刀）。
    pub size: Option<u32>,
    /// 父类归族。
    pub parent: ControlParent,
    /// 覆写槽集（对正确父表；E-0108 事实③全表）。**比较基精化**（E-0325 增补
    /// 十二事实㊾⑤ 对账，2026-12-11 MENU-FOCUS8-W 活档核）：Button/TextButton/
    /// CheckBox 三行的集＝对 **CControl 基表** `0x6f95cbf4`（68 槽域内）的差分，
    /// 含基类级槽（Button 行 `{1,3,10,34,35,59,62,63,66}`＝CButtonFrame 级
    /// `{3,62,63,66}`∪胶合级 `{1,10,34,35,59}`）；对各自父类表
    /// （CButtonFrame `0x6f95b318` 等）的差分＝胶合级子集——CGlueButtonWar3 对
    /// CButtonFrame 恰 `{1,10,34,35,59}`（`menu_focus8_e0325` 活档钉）。
    pub overrides: &'static [u32],
    /// 本类构造函数 VA。
    pub ctor_va: u32,
    /// 本类析构函数 VA（槽1 删壳的被调体）。
    pub dtor_va: u32,
    /// 创建路径。
    pub creation: Creation,
    /// 槽34 tooltip 串字段偏移（按下挂接；`None` = 该控件无此行为面）。
    pub tooltip_str_off: Option<u32>,
    /// 槽59 点击/复选音 FUN VA。
    pub click_sound: Option<u32>,
    /// 槽63 贴图名表 VA（`None` = 无共享贴图槽对面）。
    pub texture_name_table: Option<u32>,
    /// 槽62 懒取共享贴图缓存全局 VA。
    pub texture_cache_global: Option<u32>,
    /// 槽3 分发类别键族。
    pub event_keys: &'static [u32],
}

/// 家族总表（E-0108 事实①；顺序=摘要 §1）。
pub const CONTROL_FAMILY: [ControlContract; 8] = [
    // CGlueButtonWar3
    ControlContract {
        class: "CGlueButtonWar3",
        rtti: ".?AVCGlueButtonWar3@@",
        main_vt: 0x6f97_5d40,
        main_slots: 68,
        sub_vt: Some(0x6f97_5e54),
        size: Some(0x1e8),
        parent: ControlParent::ButtonFrame,
        overrides: &[1, 3, 10, 34, 35, 59, 62, 63, 66],
        ctor_va: 0x6f28_8700,
        dtor_va: 0x6f28_9930,
        creation: Creation::DerivationPlus {
            row: 0,
            factory: 0x6f02_5f10,
            second_caller: 0x6f29_3890,
        },
        tooltip_str_off: Some(0x1e4),
        click_sound: Some(behavior::CLICK_SOUND),
        texture_name_table: Some(0x6f95_b2f4),
        texture_cache_global: Some(0x6fbb_9eb8),
        event_keys: &[event_key::BUTTON_BASE_SELF, event_key::CONTROL_ACTIVATE],
    },
    // CGlueTextButtonWar3
    ControlContract {
        class: "CGlueTextButtonWar3",
        rtti: ".?AVCGlueTextButtonWar3@@",
        main_vt: 0x6f97_5e7c,
        main_slots: 68,
        sub_vt: Some(0x6f97_5f90),
        size: Some(0x1fc),
        parent: ControlParent::TextButtonFrame,
        overrides: &[1, 3, 10, 34, 35, 59, 60, 62, 63, 66],
        ctor_va: 0x6f28_8800,
        dtor_va: 0x6f28_9a30,
        creation: Creation::Derivation {
            row: 1,
            factory: 0x6f02_5f90,
        },
        tooltip_str_off: Some(0x1f8),
        click_sound: Some(behavior::CLICK_SOUND),
        texture_name_table: Some(0x6f95_b2f4),
        texture_cache_global: Some(0x6fbb_9eb8),
        event_keys: &[event_key::BUTTON_BASE_SELF, event_key::CONTROL_ACTIVATE],
    },
    // CGlueCheckBoxWar3
    ControlContract {
        class: "CGlueCheckBoxWar3",
        rtti: ".?AVCGlueCheckBoxWar3@@",
        main_vt: 0x6f97_7a44,
        main_slots: 68,
        sub_vt: Some(0x6f97_7b58),
        size: Some(0x1f0),
        parent: ControlParent::CheckBox,
        overrides: &[1, 3, 27, 34, 35, 59, 62, 63, 66],
        ctor_va: 0x6f28_8740,
        dtor_va: 0x6f28_9970,
        creation: Creation::Derivation {
            row: 2,
            factory: 0x6f02_6010,
        },
        tooltip_str_off: Some(0x1ec),
        click_sound: Some(behavior::CHECK_SOUND),
        texture_name_table: Some(0x6f95_b848),
        texture_cache_global: Some(0x6fbb_9ebc),
        event_keys: &[event_key::BUTTON_BASE_SELF, event_key::CONTROL_ACTIVATE],
    },
    // CGluePopupMenuWar3
    ControlContract {
        class: "CGluePopupMenuWar3",
        rtti: ".?AVCGluePopupMenuWar3@@",
        main_vt: 0x6f97_5fb8,
        main_slots: 68,
        sub_vt: Some(0x6f97_60cc),
        size: Some(0x1fc),
        parent: ControlParent::PopupMenu,
        overrides: &[1, 3, 14, 21, 26, 27, 34, 35, 50, 60, 66],
        ctor_va: 0x6f28_87c0,
        dtor_va: 0x6f28_99f0,
        creation: Creation::Derivation {
            row: 3,
            factory: 0x6f02_6090,
        },
        tooltip_str_off: Some(0x1f8),
        click_sound: None,
        texture_name_table: None,
        texture_cache_global: None,
        event_keys: &[
            event_key::MENU_BASE,
            event_key::MENU_SELECT,
            event_key::MENU_OPEN,
            event_key::MENU_CLOSE,
            event_key::MENU_ITEM,
            event_key::POPUP_4013,
        ],
    },
    // CGlueEditBoxWar3（69 槽=68+扩展槽68）
    ControlContract {
        class: "CGlueEditBoxWar3",
        rtti: ".?AVCGlueEditBoxWar3@@",
        main_vt: 0x6f97_60f4,
        main_slots: 69,
        sub_vt: Some(0x6f97_620c),
        size: Some(0x278),
        parent: ControlParent::EditBox,
        overrides: &[
            1, 3, 11, 14, 15, 16, 20, 21, 22, 24, 25, 26, 27, 34, 35, 39, 40, 43, 44, 49, 60, 66,
            68,
        ],
        ctor_va: 0x6f28_8780,
        dtor_va: 0x6f28_99b0,
        creation: Creation::Derivation {
            row: 4,
            factory: 0x6f02_6110,
        },
        tooltip_str_off: Some(0x274),
        click_sound: None,
        texture_name_table: None,
        texture_cache_global: None,
        event_keys: &[event_key::CONTROL_ACTIVATE, event_key::EDITBOX_PAYLOAD],
    },
    // CGlueToolTipWar3（58 槽=57+扩展槽57；CFrame 直系非 CControl）
    ControlContract {
        class: "CGlueToolTipWar3",
        rtti: ".?AVCGlueToolTipWar3@@",
        main_vt: 0x6f97_73b8,
        main_slots: 58,
        sub_vt: Some(0x6f97_74a4),
        size: None,
        parent: ControlParent::Frame,
        overrides: &[1, 25, 57],
        ctor_va: 0x6f28_8840,
        dtor_va: 0x6f28_9a70,
        creation: Creation::Callers(&[behavior::TOOLTIP_START]),
        tooltip_str_off: None,
        click_sound: None,
        texture_name_table: None,
        texture_cache_global: None,
        event_keys: &[],
    },
    // CSimpleGlueFrame（27 槽；无次表）
    ControlContract {
        class: "CSimpleGlueFrame",
        rtti: ".?AVCSimpleGlueFrame@@",
        main_vt: 0x6f95_ce64,
        main_slots: 27,
        sub_vt: None,
        size: None,
        parent: ControlParent::SimpleFrame,
        overrides: &[0, 2, 5, 14, 20, 21, 23, 24, 25, 26],
        ctor_va: 0x6f0c_1730,
        dtor_va: 0x6f0c_17d0,
        creation: Creation::Callers(&[0x6f09_5cb0, 0x6f39_00a0, 0x6f39_01d0, 0x6f39_3530]),
        tooltip_str_off: None,
        click_sound: None,
        texture_name_table: None,
        texture_cache_global: None,
        event_keys: &[],
    },
    // CScreenFrame（57 槽；CGlueMgr 的基类子对象）
    ControlContract {
        class: "CScreenFrame",
        rtti: ".?AVCScreenFrame@@",
        main_vt: 0x6f95_d2e4,
        main_slots: 57,
        sub_vt: Some(0x6f95_d3cc),
        size: None,
        parent: ControlParent::Frame,
        overrides: &[1, 11, 27, 28, 29],
        ctor_va: 0x6f0c_9bf0,
        dtor_va: 0x6f0c_9d20,
        creation: Creation::Callers(&[0x6f2a_78c0, 0x6f0c_9fa0, 0x6f34_9fa0]),
        tooltip_str_off: None,
        click_sound: None,
        texture_name_table: None,
        texture_cache_global: None,
        event_keys: &[event_key::SCREEN_PRE_RENDER],
    },
];

/// 派生表一行（E-0108 §2；前五行=GLUE 五控件工厂，后两行非本刀八类——如实编入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DerivationRow {
    /// FDF 派生类型名。
    pub name: &'static str,
    /// 基类型名。
    pub base: &'static str,
    /// 工厂 VA。
    pub factory: u32,
    /// 工厂分配大小（`Ordinal_401(大小,"…Glue/<类>.h",行)`；SLASHCHATBOX/TIMERTEXT 同式）。
    pub size: u32,
    /// 工厂内构造调用目标 VA。
    pub ctor_va: u32,
}

/// 派生表 0x6f9517e8 七行（E-0030 数据面复读一致，E-0108 §2 补「工厂→ctor→类」闭环）。
pub const DERIVATION_ROWS: [DerivationRow; DERIVATION_ROW_COUNT] = [
    DerivationRow {
        name: "GLUEBUTTON",
        base: "BUTTON",
        factory: 0x6f02_5f10,
        size: 0x1e8,
        ctor_va: 0x6f28_8700,
    },
    DerivationRow {
        name: "GLUETEXTBUTTON",
        base: "TEXTBUTTON",
        factory: 0x6f02_5f90,
        size: 0x1fc,
        ctor_va: 0x6f28_8800,
    },
    DerivationRow {
        name: "GLUECHECKBOX",
        base: "CHECKBOX",
        factory: 0x6f02_6010,
        size: 0x1f0,
        ctor_va: 0x6f28_8740,
    },
    DerivationRow {
        name: "GLUEPOPUPMENU",
        base: "POPUPMENU",
        factory: 0x6f02_6090,
        size: 0x1fc,
        ctor_va: 0x6f28_87c0,
    },
    DerivationRow {
        name: "GLUEEDITBOX",
        base: "EDITBOX",
        factory: 0x6f02_6110,
        size: 0x278,
        ctor_va: 0x6f28_8780,
    },
    DerivationRow {
        name: "SLASHCHATBOX",
        base: "EDITBOX",
        factory: 0x6f02_5e00,
        size: 0x2a4,
        ctor_va: 0x6f28_8fa0,
    },
    DerivationRow {
        name: "TIMERTEXT",
        base: "TEXT",
        factory: 0x6f02_5e90,
        size: 0x278,
        ctor_va: 0x6f28_9140,
    },
];

/// 派生表活档读取失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlsError {
    /// 派生表不在文件映射内。
    DerivationTableOutOfRange,
    /// 第 row 行字段读不出。
    DerivationRowOutOfRange(usize),
    /// 第 row 行名串/基名串读不出。
    DerivationStringBroken(usize),
}

/// 派生表一行的活档读出（名/基名借映像字节，工厂/尾为值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DerivationRead<'a> {
    pub name: &'a str,
    pub base: &'a str,
    pub factory: u32,
    /// 行尾字段（恒 0，E-0030/E-0108 双源）。
    pub tail: u32,
}

const CSTR_MAX: usize = 32;

/// 活档读派生表七行（`{名串VA, 基名串VA, 工厂VA, 尾}`）。
pub fn read_derivation_table<'a>(
    image: &PeImage<'a>,
) -> Result<Vec<DerivationRead<'a>>, ControlsError> {
    let table_rva = image
        .va_to_rva(DERIVATION_TABLE_VA)
        .ok_or(ControlsError::DerivationTableOutOfRange)?;
    let mut rows = Vec::with_capacity(DERIVATION_ROW_COUNT);
    for row in 0..DERIVATION_ROW_COUNT {
        let base = table_rva + (row * DERIVATION_ROW_SIZE) as u32;
        let read_u32 = |off: u32| {
            image
                .read_u32(base + off)
                .ok_or(ControlsError::DerivationRowOutOfRange(row))
        };
        let read_str = |va: u32| {
            let rva = image
                .va_to_rva(va)
                .ok_or(ControlsError::DerivationStringBroken(row))?;
            image
                .cstr(rva, CSTR_MAX)
                .ok_or(ControlsError::DerivationStringBroken(row))
        };
        let name = read_str(read_u32(0)?)?;
        let base_name = read_str(read_u32(4)?)?;
        let factory = read_u32(8)?;
        let tail = read_u32(12)?;
        rows.push(DerivationRead {
            name,
            base: base_name,
            factory,
            tail,
        });
    }
    Ok(rows)
}
