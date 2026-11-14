//! 对话框族注册表（E-0084：Group/SecondaryTable/ClassRow/GeneratorPair 类型+GENERATOR_FACTORIES+锚常量+SCRIPT_DOMAIN[17]/IN_GAME[12]/SHARED_BASES[5]/GENERATOR_PAIRS[10] 四表）。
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
