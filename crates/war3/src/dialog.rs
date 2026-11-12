//! glue 通用对话框族静态面：两大分组 RTTI/vtable 注册表（Game.dll `.rdata`）。
//!
//! 证据：E-0084（静态面全表：脚本域组 17 类 + 对局内组 12 类 + 共享基族 5 类、
//! +0xb4 次 9 槽表 8 对、InstanceGenerator×TInstanceAllocator 10 对、CDialogWar3
//! 装配入口、E-0012 勘误 CAdManager 第二表）、E-0089（本实现 + 活档回归）；
//! 互证锚 E-0052（两层包装体系）、E-0055（构造基族）、E-0059（工厂链就绪门）、
//! E-0070（装配族）。
//!
//! 两大分组（E-0084 事实①）：
//! - **脚本域组**：JASS 可触发对象（CAgent 基类族）——对话框/按钮/计时器/任务/
//!   联盟 + 事件数据族 + 注册族 + 网络命令族；
//! - **对局内组**：帧类直挂——挂起/无响应/结算/聊天族，基类为 CDialog
//!   （FUN_6f0abdc0）/CFrame（FUN_6f0a0b80）/CBackdropFrame（FUN_6f0a4700）。
//!
//! 定位器约定（E-0084 事实②）：RTTI Complete Object Locator 指针存在 vtable
//! **前 4 字节（vt-4）**。`rtti::read_vtable` 的前向扫描停在「表尾指针」时，命中的
//! 其实是**下一张表**的定位器——本模块按 vt-4 回指校验 (COL, vtable) 配对，并以
//! COL→TD 名链、`COL.offset`、槽计数三面互证。
//!
//! 勘误消费（E-0089 登记）：E-0084 详情档事实① 的「CGameOverMenu 0x6f98fb4c」
//! 系沿 matrix 旧值的转录笔误——活档字节与本条自足摘要一致：
//! **CGameOverMenu→vt 0x6f990d20**（COL 0x6fa87c88）、
//! **CChatMode→vt 0x6f98fb4c**（COL 0x6fa87be0）；构造归属（0x6f380880）不变。
//!
//! 未实现（未取证，E-0084 未决①③④）：逐槽语义、运行时行为、FDF 帧装配细节、
//! 网络命令分发序（0x6f2fa030/110 消费链）、CAgent 24 槽 JASS 对象模型全貌。
//! `writers`/`embedded`/生成器工厂是反编译伪码的转录数据，活档只验「VA 落 .text」
//! 与 RTTI 面，不验调用关系（无指令级证据面）。

use crate::pe::PeImage;
use crate::rtti::{read_locator, read_vtable, CompleteObjectLocator};

/// TypeDescriptor 名字读取上限。
const NAME_MAX: usize = 96;

/// 分组（E-0084 事实① 两分组 + 6b 共享基族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// 脚本域组：JASS 可触发对象（CAgent 基类族）。
    Script,
    /// 对局内组：帧类直挂（CDialog/CFrame/CBackdropFrame 基族）。
    InGame,
    /// 共享基族（E-0084 6b：CAgent/CVariableEventReg/RCString/Integer/FloatMini）。
    SharedBase,
}

/// +0xb4 次表（E-0084：对局内组 8 类带次 9 槽表，COL 同名、offset=0xb4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecondaryTable {
    /// 次表 RTTI 定位器 VA（vt-4 处回指）。
    pub col_va: u32,
    /// 次表定位器 offset（本档恒 0xb4）。
    pub col_offset: u32,
    /// 次表 VA。
    pub vt_va: u32,
    /// 次表槽数（本档恒 9）。
    pub slots: usize,
}

/// 一类对话框族成员的静态登记行。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassRow {
    /// 类名（RTTI 反修饰名）。
    pub name: &'static str,
    /// RTTI 修饰名（`.?AV<名>@@`；`CQuestNode` 为 `.?AU` 非多态结构）。
    pub raw_name: &'static str,
    /// 分组。
    pub group: Group,
    /// TypeDescriptor VA（名字在 +8）。
    pub td_va: u32,
    /// RTTI 定位器 VA；0 = 无 COL（非多态，仅 TD 被嵌套引用）。
    pub col_va: u32,
    /// 定位器 offset 期望值（主表 0；由 vt-4 回指与构造存储双证）。
    pub col_offset: u32,
    /// vtable VA；0 = 无 vtable。
    pub vt_va: u32,
    /// 主表槽数。
    pub slots: usize,
    /// +0xb4 次表（对局内组 8 类）。
    pub secondary: Option<SecondaryTable>,
    /// vtable 写入点归属函数 VA（E-0084 e83a 桥步归属；CRT 桩带与共享基族未列）。
    pub writers: &'static [u32],
    /// 内嵌成员 `(对象内偏移, 类型名)`（E-0084 e83b 构造伪码符号）。
    pub embedded: &'static [(u32, &'static str)],
}

/// InstanceGenerator × TInstanceAllocator 两层包装对（E-0084 事实④，E-0052 同款）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeneratorPair {
    /// 被包装类名。
    pub class: &'static str,
    /// `?$InstanceGenerator@V<类>` vtable VA（3 槽）。
    pub gen_vt_va: u32,
    /// 生成器 COL VA（vt-4 回指）。
    pub gen_col_va: u32,
    /// `?$TInstanceAllocator@V<类>` TypeDescriptor VA（无 COL，非多态）。
    pub alloc_td_va: u32,
}

/// InstanceGenerator 工厂 7 函数（E-0084 事实④：全调 FUN_6f04d0a0 哈希插入）。
pub const GENERATOR_FACTORIES: [u32; 7] = [
    0x6f1f_dca0,
    0x6f1f_dd20,
    0x6f1f_dea0,
    0x6f1f_dec0,
    0x6f1f_dee0,
    0x6f1f_df20,
    0x6f1f_df80,
];
/// 工厂共用的注册表插入函数（E-0071 桶夹紧哈希插入族）。
pub const REGISTRY_INSERT_VA: u32 = 0x6f04_d0a0;

/// CDialogWar3 装配入口（E-0084 事实②：真实构造/装配入口，2.1KB）。
pub const CDIALOG_WAR3_ASSEMBLY_VA: u32 = 0x6f28_fcf0;
/// `CDialogWar3.cpp` PDB 串 VA（.text 唯一引用点 0x6f28fe78 归属装配入口）。
pub const CDIALOG_WAR3_PDB_STRING_VA: u32 = 0x6f97_8170;
/// 装配入口关键调用（E-0084 e83b 逐伪码列；FUN_6f09ef40=逐子帧创建、
/// FUN_6f0bd750/FUN_6f0c9a30=E-0070 装配族锚）。
pub const CDIALOG_WAR3_KEY_CALLS: [u32; 10] = [
    0x6f09_ef40,
    0x6f0a_66a0,
    0x6f0a_6e40,
    0x6f0a_6e70,
    0x6f0b_d750,
    0x6f0b_d8a0,
    0x6f0b_f020,
    0x6f0c_9a30,
    0x6f0c_a010,
    0x6f0c_a0f0,
];

/// E-0012 勘误面：0x6f97c508 六槽表实为 **CAdManager 第二 vtable**（E-0084 事实②）。
pub const ADMANAGER_SECOND_VT_VA: u32 = 0x6f97_c508;
/// 其定位器（vt-4 回指；sig=0 off=0，类名 CAdManager）。
pub const ADMANAGER_SECOND_COL_VA: u32 = 0x6fa8_01a0;
/// 六槽内容（表尾 0x6f97c520 起为 `CDialogWar3.h` 路径串——邻接巧合，非归属证据）。
pub const ADMANAGER_SECOND_SLOTS: [u32; 6] = [
    0x6f03_1fb0,
    0x6f2a_d600,
    0x6f05_6af0,
    0x6f2c_f9b0,
    0x6f05_62e0,
    0x6f05_6300,
];

/// 构造基族标注（E-0084 事实③ + E-0055 定案；`writers` 调用面的已定名子集）。
pub const BASE_CTORS: [(u32, &str); 8] = [
    (0x6f05_5c90, "CAgent 基构造"),
    (0x6f05_1310, "内嵌 RCString 构造"),
    (0x6f77_1ab4, "内嵌 Integer 构造"),
    (0x6f25_4e10, "CVariableEventReg 基构造"),
    (0x6f0a_bdc0, "CDialog 构造"),
    (0x6f0a_0b80, "CFrame 构造"),
    (0x6f0a_4700, "CBackdropFrame 构造"),
    (0x6f0a_0f00, "构造基族成员（E-0055；第二构造对的基调用）"),
];

/// 脚本域组（E-0084 事实①；17 类，含非多态 CQuestNode）。
pub static SCRIPT_DOMAIN: [ClassRow; 17] = [
    ClassRow {
        name: "CScriptDialogWar3",
        raw_name: ".?AVCScriptDialogWar3@@",
        group: Group::Script,
        td_va: 0x6fb8_38a8,
        col_va: 0x6fa7_7158,
        col_offset: 0,
        vt_va: 0x6f97_0eb8,
        slots: 32,
        secondary: None,
        writers: &[0x6f20_1230, 0x6f20_5730, 0x6f20_8e80],
        embedded: &[],
    },
    ClassRow {
        name: "CDialogButton",
        raw_name: ".?AVCDialogButton@@",
        group: Group::Script,
        td_va: 0x6fb8_388c,
        col_va: 0x6fa7_7100,
        col_offset: 0,
        vt_va: 0x6f97_0e2c,
        slots: 30,
        secondary: None,
        writers: &[0x6f20_01e0],
        embedded: &[(0x24, "RCString")],
    },
    ClassRow {
        name: "CTimerDialogWar3",
        raw_name: ".?AVCTimerDialogWar3@@",
        group: Group::Script,
        td_va: 0x6fb8_396c,
        col_va: 0x6fa7_7d08,
        col_offset: 0,
        vt_va: 0x6f97_1200,
        slots: 31,
        secondary: None,
        writers: &[0x6f20_1580],
        embedded: &[],
    },
    ClassRow {
        name: "CDialogEvent",
        raw_name: ".?AVCDialogEvent@@",
        group: Group::Script,
        td_va: 0x6fb7_d214,
        col_va: 0x6fa6_f0f4,
        col_offset: 0,
        vt_va: 0x6f95_b834,
        slots: 2,
        secondary: None,
        // 写入点 0x6f0abec9 落 CRT 桩带（Ghidra 无函数定义，E-0084 e83a not_in_procedure）。
        writers: &[],
        embedded: &[],
    },
    ClassRow {
        name: "CScriptDialogClickEvent",
        raw_name: ".?AVCScriptDialogClickEvent@@",
        group: Group::Script,
        td_va: 0x6fb8_487c,
        col_va: 0x6fa7_7934,
        col_offset: 0,
        vt_va: 0x6f97_0f3c,
        slots: 2,
        secondary: None,
        writers: &[0x6f20_11d0, 0x6f21_08b0, 0x6f21_09f0],
        embedded: &[],
    },
    ClassRow {
        name: "CDialogButtonEventReg",
        raw_name: ".?AVCDialogButtonEventReg@@",
        group: Group::Script,
        td_va: 0x6fb8_71ec,
        col_va: 0x6fa7_c2f4,
        col_offset: 0,
        vt_va: 0x6f97_3864,
        slots: 30,
        secondary: None,
        writers: &[0x6f25_4cc0, 0x6f25_a310, 0x6f25_ae30],
        embedded: &[],
    },
    ClassRow {
        name: "CDialogEventReg",
        raw_name: ".?AVCDialogEventReg@@",
        group: Group::Script,
        td_va: 0x6fb8_723c,
        col_va: 0x6fa7_c4f8,
        col_offset: 0,
        vt_va: 0x6f97_3964,
        slots: 30,
        secondary: None,
        writers: &[0x6f25_4dc0, 0x6f25_a400, 0x6f25_af10],
        embedded: &[],
    },
    ClassRow {
        name: "CDialogButtonClickEventData",
        raw_name: ".?AVCDialogButtonClickEventData@@",
        group: Group::Script,
        td_va: 0x6fb8_7210,
        col_va: 0x6fa7_c3f8,
        col_offset: 0,
        vt_va: 0x6f97_38f0,
        slots: 24,
        secondary: None,
        writers: &[0x6f25_4c30],
        embedded: &[],
    },
    ClassRow {
        name: "CDialogClickEventData",
        raw_name: ".?AVCDialogClickEventData@@",
        group: Group::Script,
        td_va: 0x6fb8_725c,
        col_va: 0x6fa7_c5fc,
        col_offset: 0,
        vt_va: 0x6f97_39f0,
        slots: 24,
        secondary: None,
        writers: &[0x6f25_4d10],
        embedded: &[],
    },
    ClassRow {
        name: "CNetCommandDialogClick",
        raw_name: ".?AVCNetCommandDialogClick@@",
        group: Group::Script,
        td_va: 0x6fb8_6e68,
        col_va: 0x6fa7_b28c,
        col_offset: 0,
        vt_va: 0x6f97_32c4,
        slots: 2,
        secondary: None,
        // 0x6f2fa110 = 网络命令消费点（E-0084 未决③）；0x6f24fda6 落 CRT 桩带。
        writers: &[0x6f25_2560, 0x6f2f_a110],
        embedded: &[],
    },
    ClassRow {
        name: "CNetCommandDialogButtonClick",
        raw_name: ".?AVCNetCommandDialogButtonClick@@",
        group: Group::Script,
        td_va: 0x6fb8_6e3c,
        col_va: 0x6fa7_b234,
        col_offset: 0,
        vt_va: 0x6f97_32b8,
        slots: 2,
        secondary: None,
        // 0x6f2fa030 = 网络命令消费点；0x6f24fd56 落 CRT 桩带。
        writers: &[0x6f25_2400, 0x6f2f_a030],
        embedded: &[],
    },
    ClassRow {
        name: "CQuest",
        raw_name: ".?AVCQuest@@",
        group: Group::Script,
        td_va: 0x6fb8_36ec,
        col_va: 0x6fa7_6bf0,
        col_offset: 0,
        vt_va: 0x6f97_03c0,
        slots: 30,
        secondary: None,
        writers: &[0x6f20_0e00],
        embedded: &[(0x34, "RCString"), (0x40, "RCString"), (0x4c, "RCString")],
    },
    ClassRow {
        name: "CQuestItem",
        raw_name: ".?AVCQuestItem@@",
        group: Group::Script,
        td_va: 0x6fb8_36b0,
        col_va: 0x6fa7_69ec,
        col_offset: 0,
        vt_va: 0x6f97_02a8,
        slots: 30,
        secondary: None,
        writers: &[0x6f20_0f20],
        embedded: &[(0x28, "RCString")],
    },
    ClassRow {
        name: "CQuestManager",
        raw_name: ".?AVCQuestManager@@",
        group: Group::Script,
        td_va: 0x6fb8_3704,
        col_va: 0x6fa7_6cf0,
        col_offset: 0,
        vt_va: 0x6f97_044c,
        slots: 30,
        secondary: None,
        writers: &[0x6f20_0fd0],
        embedded: &[],
    },
    ClassRow {
        // 非多态：TD 无 COL 引用（仅被嵌套引用），无 vtable（E-0084 §1）。
        name: "CQuestNode",
        raw_name: ".?AUCQuestNode@@",
        group: Group::Script,
        td_va: 0x6fb8_34e4,
        col_va: 0,
        col_offset: 0,
        vt_va: 0,
        slots: 0,
        secondary: None,
        writers: &[],
        embedded: &[],
    },
    ClassRow {
        name: "CAlliances",
        raw_name: ".?AVCAlliances@@",
        group: Group::Script,
        td_va: 0x6fb8_359c,
        col_va: 0x6fa7_630c,
        col_offset: 0,
        vt_va: 0x6f96_fea4,
        slots: 30,
        secondary: None,
        writers: &[0x6f1f_fd80],
        embedded: &[(0x24, "Integer")],
    },
    ClassRow {
        name: "CAllianceEventReg",
        raw_name: ".?AVCAllianceEventReg@@",
        group: Group::Script,
        td_va: 0x6fb8_718c,
        col_va: 0x6fa7_bd9c,
        col_offset: 0,
        vt_va: 0x6f97_369c,
        slots: 32,
        secondary: None,
        writers: &[0x6f25_4b10],
        embedded: &[(0x38, "FloatMini")],
    },
];

/// 对局内组（E-0084 事实①；12 类，8 类带 +0xb4 次 9 槽表）。
pub static IN_GAME: [ClassRow; 12] = [
    ClassRow {
        name: "CSuspendDialog",
        raw_name: ".?AVCSuspendDialog@@",
        group: Group::InGame,
        td_va: 0x6fb8_ec04,
        col_va: 0x6fa8_9570,
        col_offset: 0,
        vt_va: 0x6f99_4314,
        slots: 59,
        secondary: Some(SecondaryTable {
            col_va: 0x6fa8_95d0,
            col_offset: 0xb4,
            vt_va: 0x6f99_4404,
            slots: 9,
        }),
        writers: &[0x6f38_4360],
        embedded: &[],
    },
    ClassRow {
        name: "CSuspendIndicator",
        raw_name: ".?AVCSuspendIndicator@@",
        group: Group::InGame,
        td_va: 0x6fb8_e34c,
        col_va: 0x6fa8_7cdc,
        col_offset: 0,
        vt_va: 0x6f99_44bc,
        slots: 11,
        secondary: None,
        writers: &[0x6f38_4390],
        embedded: &[],
    },
    ClassRow {
        name: "CUnresponsiveDialog",
        raw_name: ".?AVCUnresponsiveDialog@@",
        group: Group::InGame,
        td_va: 0x6fb8_ec58,
        col_va: 0x6fa8_96a4,
        col_offset: 0,
        vt_va: 0x6f99_4a90,
        slots: 59,
        secondary: Some(SecondaryTable {
            col_va: 0x6fa8_9704,
            col_offset: 0xb4,
            vt_va: 0x6f99_4b80,
            slots: 9,
        }),
        writers: &[0x6f38_52a0],
        embedded: &[],
    },
    ClassRow {
        name: "CUnresponsiveIndicator",
        raw_name: ".?AVCUnresponsiveIndicator@@",
        group: Group::InGame,
        td_va: 0x6fb8_e36c,
        col_va: 0x6fa8_7d30,
        col_offset: 0,
        vt_va: 0x6f99_4be0,
        slots: 11,
        secondary: None,
        writers: &[0x6f38_52d0],
        embedded: &[],
    },
    ClassRow {
        name: "CSuspendPlayerSlot",
        raw_name: ".?AVCSuspendPlayerSlot@@",
        group: Group::InGame,
        td_va: 0x6fb8_ebe0,
        col_va: 0x6fa8_9500,
        col_offset: 0,
        vt_va: 0x6f99_4204,
        slots: 57,
        secondary: Some(SecondaryTable {
            col_va: 0x6fa8_955c,
            col_offset: 0xb4,
            vt_va: 0x6f99_42ec,
            slots: 9,
        }),
        writers: &[0x6f38_43e0, 0x6f38_87d0],
        embedded: &[],
    },
    ClassRow {
        // vt 勘误（E-0089）：0x6f98fb4c 属 CChatMode；本类真表 0x6f990d20。
        name: "CGameOverMenu",
        raw_name: ".?AVCGameOverMenu@@",
        group: Group::InGame,
        td_va: 0x6fb8_e330,
        col_va: 0x6fa8_7c88,
        col_offset: 0,
        vt_va: 0x6f99_0d20,
        slots: 11,
        secondary: None,
        writers: &[0x6f38_0880],
        embedded: &[],
    },
    ClassRow {
        name: "CGameResultDialog",
        raw_name: ".?AVCGameResultDialog@@",
        group: Group::InGame,
        td_va: 0x6fb8_e740,
        col_va: 0x6fa8_87d0,
        col_offset: 0,
        vt_va: 0x6f99_0c08,
        slots: 59,
        secondary: Some(SecondaryTable {
            col_va: 0x6fa8_8830,
            col_offset: 0xb4,
            vt_va: 0x6f99_0cf8,
            slots: 9,
        }),
        writers: &[0x6f38_0910],
        embedded: &[],
    },
    ClassRow {
        name: "CChatDialog",
        raw_name: ".?AVCChatDialog@@",
        group: Group::InGame,
        td_va: 0x6fb8_e5ac,
        col_va: 0x6fa8_838c,
        col_offset: 0,
        vt_va: 0x6f98_f864,
        slots: 57,
        secondary: Some(SecondaryTable {
            col_va: 0x6fa8_83e8,
            col_offset: 0xb4,
            vt_va: 0x6f98_f94c,
            slots: 9,
        }),
        writers: &[0x6f37_f280],
        embedded: &[],
    },
    ClassRow {
        name: "CLogDialog",
        raw_name: ".?AVCLogDialog@@",
        group: Group::InGame,
        td_va: 0x6fb8_e5c8,
        col_va: 0x6fa8_83fc,
        col_offset: 0,
        vt_va: 0x6f98_fa34,
        slots: 59,
        secondary: Some(SecondaryTable {
            col_va: 0x6fa8_8458,
            col_offset: 0xb4,
            vt_va: 0x6f98_fb24,
            slots: 9,
        }),
        writers: &[0x6f38_20d0],
        embedded: &[],
    },
    ClassRow {
        name: "CChatEditBar",
        raw_name: ".?AVCChatEditBar@@",
        group: Group::InGame,
        td_va: 0x6fb8_e424,
        col_va: 0x6fa8_7f80,
        col_offset: 0,
        vt_va: 0x6f98_fcbc,
        slots: 62,
        secondary: Some(SecondaryTable {
            col_va: 0x6fa8_7fe4,
            col_offset: 0xb4,
            vt_va: 0x6f98_fdb8,
            slots: 9,
        }),
        // 0x6f37f380 基类=CBackdropFrame（FUN_6f0a4700）；0x6f386540 为第二构造。
        writers: &[0x6f37_f380, 0x6f38_6540],
        embedded: &[],
    },
    ClassRow {
        name: "CChatEditBox",
        raw_name: ".?AVCChatEditBox@@",
        group: Group::InGame,
        td_va: 0x6fb8_e5e4,
        col_va: 0x6fa8_846c,
        col_offset: 0,
        vt_va: 0x6f98_fb7c,
        slots: 69,
        secondary: Some(SecondaryTable {
            col_va: 0x6fa8_84d8,
            col_offset: 0xb4,
            vt_va: 0x6f98_fc94,
            slots: 9,
        }),
        writers: &[0x6f37_f790],
        embedded: &[],
    },
    ClassRow {
        name: "CChatMode",
        raw_name: ".?AVCChatMode@@",
        group: Group::InGame,
        td_va: 0x6fb8_e300,
        col_va: 0x6fa8_7be0,
        col_offset: 0,
        vt_va: 0x6f98_fb4c,
        slots: 11,
        secondary: None,
        writers: &[0x6f37_f7c0],
        embedded: &[],
    },
];

/// 共享基族（E-0084 §6b；writers 未列——基类巨型引用面无摘录价值）。
pub static SHARED_BASES: [ClassRow; 5] = [
    ClassRow {
        name: "CAgent",
        raw_name: ".?AVCAgent@@",
        group: Group::SharedBase,
        td_va: 0x6fb7_9e9c,
        col_va: 0x6fa6_afd4,
        col_offset: 0,
        vt_va: 0x6f95_0bd0,
        slots: 24,
        secondary: None,
        writers: &[],
        embedded: &[],
    },
    ClassRow {
        name: "CVariableEventReg",
        raw_name: ".?AVCVariableEventReg@@",
        group: Group::SharedBase,
        td_va: 0x6fb8_712c,
        col_va: 0x6fa7_ba84,
        col_offset: 0,
        vt_va: 0x6f97_34e8,
        slots: 31,
        secondary: None,
        writers: &[],
        embedded: &[],
    },
    ClassRow {
        name: "RCString",
        raw_name: ".?AVRCString@@",
        group: Group::SharedBase,
        td_va: 0x6fb7_b514,
        col_va: 0x6fa6_cd20,
        col_offset: 0,
        vt_va: 0x6f95_2f7c,
        slots: 2,
        secondary: None,
        writers: &[],
        embedded: &[],
    },
    ClassRow {
        name: "Integer",
        raw_name: ".?AVInteger@@",
        group: Group::SharedBase,
        td_va: 0x6fb8_3cd4,
        col_va: 0x6fa7_5f88,
        col_offset: 0,
        vt_va: 0x6f96_fd88,
        slots: 6,
        secondary: None,
        writers: &[],
        embedded: &[],
    },
    ClassRow {
        name: "FloatMini",
        raw_name: ".?AVFloatMini@@",
        group: Group::SharedBase,
        td_va: 0x6fb8_33a8,
        col_va: 0x6fa7_5e04,
        col_offset: 0,
        vt_va: 0x6f96_fd80,
        slots: 1,
        secondary: None,
        writers: &[],
        embedded: &[],
    },
];

/// InstanceGenerator × TInstanceAllocator 两层包装对（E-0084 事实④；10 对）。
pub static GENERATOR_PAIRS: [GeneratorPair; 10] = [
    GeneratorPair {
        class: "CDialogButton",
        gen_vt_va: 0x6f97_0e1c,
        gen_col_va: 0x6fa7_77e4,
        alloc_td_va: 0x6fb8_47d8,
    },
    GeneratorPair {
        class: "CScriptDialogWar3",
        gen_vt_va: 0x6f97_0ea8,
        gen_col_va: 0x6fa7_788c,
        alloc_td_va: 0x6fb8_4844,
    },
    GeneratorPair {
        class: "CTimerDialogWar3",
        gen_vt_va: 0x6f97_11f0,
        gen_col_va: 0x6fa7_7d60,
        alloc_td_va: 0x6fb8_4ad4,
    },
    GeneratorPair {
        class: "CQuest",
        gen_vt_va: 0x6f97_03b0,
        gen_col_va: 0x6fa7_6c48,
        alloc_td_va: 0x6fb8_42f0,
    },
    GeneratorPair {
        class: "CQuestItem",
        gen_vt_va: 0x6f97_0298,
        gen_col_va: 0x6fa7_6a44,
        alloc_td_va: 0x6fb8_4220,
    },
    GeneratorPair {
        class: "CQuestManager",
        gen_vt_va: 0x6f97_043c,
        gen_col_va: 0x6fa7_6d48,
        alloc_td_va: 0x6fb8_4354,
    },
    GeneratorPair {
        class: "CAlliances",
        gen_vt_va: 0x6f96_fe94,
        gen_col_va: 0x6fa7_6404,
        alloc_td_va: 0x6fb8_3fbc,
    },
    GeneratorPair {
        class: "CAllianceEventReg",
        gen_vt_va: 0x6f97_368c,
        gen_col_va: 0x6fa7_be04,
        alloc_td_va: 0x6fb8_76f8,
    },
    GeneratorPair {
        class: "CDialogButtonEventReg",
        gen_vt_va: 0x6f97_3854,
        gen_col_va: 0x6fa7_c350,
        alloc_td_va: 0x6fb8_7848,
    },
    GeneratorPair {
        class: "CDialogEventReg",
        gen_vt_va: 0x6f97_3954,
        gen_col_va: 0x6fa7_c554,
        alloc_td_va: 0x6fb8_794c,
    },
];

/// 活档校验失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogVerifyError {
    /// 期望值与活档字节不符（`class`/`field` 定位，值为十六进制或原串）。
    Mismatch {
        class: &'static str,
        field: &'static str,
        expected: String,
        found: String,
    },
    /// 结构不可读（TD/COL/vtable 越界或非法）。
    Unreadable {
        class: &'static str,
        field: &'static str,
        va: u32,
    },
}

fn mismatch(
    class: &'static str,
    field: &'static str,
    expected: impl Into<String>,
    found: impl Into<String>,
) -> DialogVerifyError {
    DialogVerifyError::Mismatch {
        class,
        field,
        expected: expected.into(),
        found: found.into(),
    }
}

fn unreadable(class: &'static str, field: &'static str, va: u32) -> DialogVerifyError {
    DialogVerifyError::Unreadable { class, field, va }
}

fn read_u32_va(pe: &PeImage<'_>, va: u32) -> Option<u32> {
    pe.read_u32(pe.va_to_rva(va)?)
}

/// 读 vtable 前 4 字节处的 RTTI 定位器（E-0084 vt-4 约定）。
pub fn locator_before<'a>(pe: &PeImage<'a>, vt_va: u32) -> Option<CompleteObjectLocator<'a>> {
    if vt_va < 4 {
        return None;
    }
    read_locator(pe, read_u32_va(pe, vt_va - 4)?)
}

/// TD 名（TypeDescriptor +8 处 C 串）。
fn td_name<'a>(pe: &PeImage<'a>, td_va: u32) -> Option<&'a str> {
    pe.cstr(pe.va_to_rva(td_va.checked_add(8)?)?, NAME_MAX)
}

/// 校验一行主表（或次表）的 (COL, vtable) 配对四件套：
/// vt-4 回指、COL→TD 名链、`COL.offset`、槽计数。
fn verify_table(
    pe: &PeImage<'_>,
    class: &'static str,
    field: &'static str,
    td_va: u32,
    raw_name: &str,
    col_va: u32,
    col_offset: u32,
    vt_va: u32,
    slots: usize,
) -> Result<(), DialogVerifyError> {
    let back = read_u32_va(pe, vt_va.wrapping_sub(4))
        .ok_or_else(|| unreadable(class, field, vt_va - 4))?;
    if back != col_va {
        return Err(mismatch(
            class,
            field,
            format!("{col_va:#x}"),
            format!("{back:#x}"),
        ));
    }
    let col = read_locator(pe, col_va).ok_or_else(|| unreadable(class, field, col_va))?;
    if col.type_descriptor.va != td_va {
        return Err(mismatch(
            class,
            field,
            format!("COL.td={td_va:#x}"),
            format!("COL.td={:#x}", col.type_descriptor.va),
        ));
    }
    if col.type_descriptor.raw_name != raw_name {
        return Err(mismatch(
            class,
            field,
            raw_name,
            col.type_descriptor.raw_name,
        ));
    }
    if col.offset != col_offset {
        return Err(mismatch(
            class,
            field,
            format!("{col_offset:#x}"),
            format!("{:#x}", col.offset),
        ));
    }
    let vt = read_vtable(pe, vt_va).map_err(|_| unreadable(class, field, vt_va))?;
    if vt.len() != slots {
        return Err(mismatch(
            class,
            field,
            format!("{slots} 槽"),
            format!("{} 槽", vt.len()),
        ));
    }
    Ok(())
}

/// 活档校验一行类登记：TD 名 → （多态时）主表四件套 → 次表四件套。
///
/// 非多态行（`col_va == 0`，如 CQuestNode）只验 TD 名。
pub fn verify_row(pe: &PeImage<'_>, row: &ClassRow) -> Result<(), DialogVerifyError> {
    let name = td_name(pe, row.td_va).ok_or_else(|| unreadable(row.name, "td_name", row.td_va))?;
    if name != row.raw_name {
        return Err(mismatch(row.name, "td_name", row.raw_name, name));
    }
    if row.col_va == 0 {
        // 非多态：登记行不允许再挂 vtable。
        debug_assert!(row.vt_va == 0 && row.secondary.is_none());
        return Ok(());
    }
    verify_table(
        pe,
        row.name,
        "vtable",
        row.td_va,
        row.raw_name,
        row.col_va,
        row.col_offset,
        row.vt_va,
        row.slots,
    )?;
    if let Some(sec) = row.secondary {
        verify_table(
            pe,
            row.name,
            "secondary",
            row.td_va,
            row.raw_name,
            sec.col_va,
            sec.col_offset,
            sec.vt_va,
            sec.slots,
        )?;
    }
    Ok(())
}

/// 活档校验一行生成器对：3 槽表四件套 + 两个模板修饰名。
///
/// 模板名 = E-0084 摘要名 `InstanceGenerator@V<T>`/`TInstanceAllocator@V<T>` 的
/// 标准 MSVC 修饰：`.?AV?$InstanceGenerator@V<T>@@@@` / `.?AV?$TInstanceAllocator@V<T>@@@@`。
pub fn verify_generator(pe: &PeImage<'_>, pair: &GeneratorPair) -> Result<(), DialogVerifyError> {
    let gen_raw = format!(".?AV?$InstanceGenerator@V{}@@@@", pair.class);
    let alloc_raw = format!(".?AV?$TInstanceAllocator@V{}@@@@", pair.class);
    // 分配器 TD 名（无 COL，非多态）。
    let name = td_name(pe, pair.alloc_td_va)
        .ok_or_else(|| unreadable(pair.class, "alloc_td_name", pair.alloc_td_va))?;
    if name != alloc_raw {
        return Err(mismatch(pair.class, "alloc_td_name", alloc_raw, name));
    }
    // 生成器表：vt-4 回指 + COL→TD 名链（TD VA 由链路取得，不单独登记）。
    let back = read_u32_va(pe, pair.gen_vt_va - 4)
        .ok_or_else(|| unreadable(pair.class, "generator", pair.gen_vt_va - 4))?;
    if back != pair.gen_col_va {
        return Err(mismatch(
            pair.class,
            "generator",
            format!("{:#x}", pair.gen_col_va),
            format!("{back:#x}"),
        ));
    }
    let col = read_locator(pe, pair.gen_col_va)
        .ok_or_else(|| unreadable(pair.class, "generator", pair.gen_col_va))?;
    if col.type_descriptor.raw_name != gen_raw {
        return Err(mismatch(
            pair.class,
            "generator",
            gen_raw,
            col.type_descriptor.raw_name,
        ));
    }
    let vt = read_vtable(pe, pair.gen_vt_va)
        .map_err(|_| unreadable(pair.class, "generator", pair.gen_vt_va))?;
    if vt.len() != 3 {
        return Err(mismatch(
            pair.class,
            "generator",
            "3 槽",
            format!("{} 槽", vt.len()),
        ));
    }
    Ok(())
}

/// 全注册表活档校验；返回通过的行数（34）。
pub fn verify_registry(pe: &PeImage<'_>) -> Result<usize, DialogVerifyError> {
    let mut n = 0;
    for row in all_rows() {
        verify_row(pe, row)?;
        n += 1;
    }
    Ok(n)
}

/// 全生成器对活档校验；返回通过对数（10）。
pub fn verify_generators(pe: &PeImage<'_>) -> Result<usize, DialogVerifyError> {
    let mut n = 0;
    for pair in GENERATOR_PAIRS.iter() {
        verify_generator(pe, pair)?;
        n += 1;
    }
    Ok(n)
}

/// 全部登记行（脚本域 17 + 对局内 12 + 共享基族 5）。
pub fn all_rows() -> impl Iterator<Item = &'static ClassRow> {
    SCRIPT_DOMAIN
        .iter()
        .chain(IN_GAME.iter())
        .chain(SHARED_BASES.iter())
}

/// 按类名查登记行。
pub fn find(name: &str) -> Option<&'static ClassRow> {
    all_rows().find(|row| row.name == name)
}

// ---------------------------------------------------------------------------
// 第十四面：JASS 类型 ID 码域→语料对合（E-0178 H2/E-0197 事实③ 消费 +
// E-0191 签名串族 + 语料侧 common.j（E-0130 生效档清单登记
// `Scripts\common.j`，War3Patch.mpq 166690B sha256 9cb04da1…），
// 2026-11-12 消费窗线三④）。
//
// 码域事实（E-0178 H2）：CAgent vt 0x6f950bd0 槽 7=类型 ID getter（return
// 0x2b616761）、槽 6=JASS 方法分发器（0x2b61676c 门 + param_1 四字符码
// switch）；E-0197 事实③：码域=JASS 类型 ID 命名空间（域级定案）。
// **解码规则未证**：码→语料类型名的映射规则不在库（'aga+'/'lga+' 与
// common.j 类型名的逐码对合=登记未决，不猜）；本面只承载码域常量 +
// **可证的签名串侧对合**（E-0191 句柄记号 ↔ 语料 type 声明，互证测试在
// tests/dialog_jass_corpus_e0197.rs 活档三向）。
// ---------------------------------------------------------------------------

/// CAgent 类型 ID（'aga+'，小端字节 `61 67 61 2b`；E-0178 H2 槽7 全体）。
pub const JASS_TYPE_ID_CAGENT: u32 = 0x2b61_6761;

/// JASS 方法分发器门码（'lga+'；E-0178 H2 槽6/E-0197 事实③ 同域）。
pub const JASS_DISPATCH_GATE: u32 = 0x2b61_676c;

/// 签名串句柄类型记号前缀（E-0191 串普查口径：`(I)Haidifficulty;`/
/// `(Hgamedifficulty;)V` 中 `H+类型名` = 句柄类型参数/返回记法）。
pub const SIG_HANDLE_PREFIX: u8 = b'H';

/// 签名串侧可证对合行：Game.dll 签名串记号（E-0191 串普查在档）↔ 语料
/// common.j `type` 声明名。对合判据=记号去 `H` 前缀后恰为语料类型名。
pub const SIG_ALIGNED_TYPES: [(&str, &str); 2] = [
    ("Haidifficulty", "aidifficulty"),
    ("Hgamedifficulty", "gamedifficulty"),
];

/// 签名串锚全文（E-0191 串普查原样；字节级复现见互证测试）。
pub const SIG_STRING_ANCHORS: [&str; 2] = ["(I)Haidifficulty;", "(Hgamedifficulty;)V"];

/// JASS 原语族名（E-0191 串普查 SetGameDifficulty/GetGameDifficulty/
/// GetDefaultDifficulty/SetDefaultDifficulty/GetAIDifficulty/
/// ConvertAIDifficulty/ConvertGameDifficulty；语料侧声明在 common.j，
/// 语料↔二进制逐名对合=互证测试）。
pub const JASS_DIFFICULTY_NATIVES: [&str; 7] = [
    "SetGameDifficulty",
    "GetGameDifficulty",
    "GetDefaultDifficulty",
    "SetDefaultDifficulty",
    "GetAIDifficulty",
    "ConvertAIDifficulty",
    "ConvertGameDifficulty",
];

/// 按签名记号查语料类型名（去 `H` 前缀判据；未登记记号返回 None——
/// 码域其余部分保持码域级，不猜）。
pub fn sig_aligned_type(sig: &str) -> Option<&'static str> {
    SIG_ALIGNED_TYPES
        .iter()
        .find(|(s, _)| *s == sig)
        .map(|(_, ty)| *ty)
}
