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
//!
//! E-0178 增补（2026-11-12 刀B，第十五面）：装配函数族（8 按名绑定+名字带
//! 26 处）/两层包装接线精化（CRT 桩 10 处→IG 全局带）/CAgent 24 槽静态表/
//! 59 槽族同基类判等（CDialog 基表 0x6f95b71c）/网络命令静态表——E-0084
//! 未决②③④⑤收口（勘误三则归归属窗复核，旧段原口径保留不改）。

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

// ---------------------------------------------------------------------------
// 第十五面：E-0178 通用对话框脚本域装配族（刀B，2026-11-12）。
//
// 消费：E-0178 H1（CDialogWar3 装配函数族定案 + 两层包装接线精化）/
// H2（CAgent vt 0x6f950bd0 24 槽逐槽定名，E-0084 未决④ 收口）/H3（网络
// 命令静态表；分发序结论登记，接线面沿留后续刀）/H4（59 槽族同基类判等
// =CDialog 单基类派生，E-0084 未决② 收口）。锚值出处=详情档
// docs/evidence/e0178.md 各节 + 自足摘要 evidence/summaries/e0178-{static,
// bridge}.txt（static §1-§6 / bridge §A1/A2/A4/B/C2/D/E；断言 66/66+51/51）。
//
// 勘误消费（E-0178 勘误候选三则，归归属窗复核处置——本段不代改 E-0084/
// E-0089 旧面）：FUN_6f04d0a0=通用哈希表构造器（全库 3819 个 E8 位点，
// 非脚本对象注册专器）；0x6f28fcf0 非单一装配入口（装配函数族 4 体）；
// 59 槽族=同基类（非平行演化）。上面第十四面之前的旧段（GENERATOR_
// FACTORIES 7 体/「装配入口」单数表述）按 E-0084 原口径保留。
// ---------------------------------------------------------------------------

/// 0x6f28fcf0 体 8 按名绑定对（E-0178 H1：static §D 名字位点 + bridge §A1
/// 伪码 8 连 `FUN_6f09ef40()`（E-0163 名字哈希查找原语）写
/// `in_ECX[99..0x6a]`）。
///
/// 序对齐判据：§A1 伪码写下标升序（99→0x6a，偏移 0x18c→0x1a8）↔ §D 位点
/// 地址升序（间隔恒 0x12），两组同为体内顺序流——逐对（位点，帧名，偏移）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssemblyBind {
    /// `mov ecx,<名串>` 指令位（static §D 扫描形态）。
    pub site_va: u32,
    /// 子帧名（DialogWar3.fdf 帧名）。
    pub name: &'static str,
    /// 查找结果写入宿主的成员偏移（§A1 伪码写下标×4）。
    pub member_offset: u32,
}

/// 0x6f28fcf0 体 8 绑定（H1「8 个按名绑定」；其中 3 名带 Backdrop 后缀）。
pub const CDIALOG_WAR3_BINDS: [AssemblyBind; 8] = [
    AssemblyBind {
        site_va: 0x6f28_fd54,
        name: "DialogText",
        member_offset: 0x18c,
    },
    AssemblyBind {
        site_va: 0x6f28_fd66,
        name: "DialogIcon",
        member_offset: 0x190,
    },
    AssemblyBind {
        site_va: 0x6f28_fd78,
        name: "DialogButtonOK",
        member_offset: 0x194,
    },
    AssemblyBind {
        site_va: 0x6f28_fd8a,
        name: "DialogButtonYes",
        member_offset: 0x198,
    },
    AssemblyBind {
        site_va: 0x6f28_fd9c,
        name: "DialogButtonNo",
        member_offset: 0x19c,
    },
    AssemblyBind {
        site_va: 0x6f28_fdae,
        name: "DialogButtonOKBackdrop",
        member_offset: 0x1a0,
    },
    AssemblyBind {
        site_va: 0x6f28_fdc0,
        name: "DialogButtonYesBackdrop",
        member_offset: 0x1a4,
    },
    AssemblyBind {
        site_va: 0x6f28_fdd2,
        name: "DialogButtonNoBackdrop",
        member_offset: 0x1a8,
    },
];

/// 兄弟装配体 3 具（E-0178 H1：装配函数族非单一入口；job-d resolve
/// 四位点归属实测——bridge §C2）。
pub const ASSEMBLY_SIBLINGS: [u32; 3] = [0x6f28_ff90, 0x6f29_0210, 0x6f29_02c0];

/// job-d resolve 四位点 → 归属装配体（bridge §C2「resolve 名字带位点归属」）。
pub const ASSEMBLY_RESOLVE_SITES: [(u32, u32); 4] = [
    (0x6f28_ff99, 0x6f28_ff90),
    (0x6f29_0215, 0x6f29_0210),
    (0x6f29_0326, 0x6f29_02c0),
    (0x6f29_0450, 0x6f29_02c0),
];

/// 兄弟体名字带 18 处（static §D 其余位点；归属=每体首位点 resolve +
/// H1 正文点名三变体带；0x6f2902c0 体 12 处由 resolve 定界 0x6f290450 内推带）。
/// 元组：`(归属装配体 VA, 位点 VA, 帧名)`。
pub const ASSEMBLY_SIBLING_NAME_SITES: [(u32, u32, &str); 18] = [
    (0x6f28_ff90, 0x6f28_ff99, "ListScrollBar"),
    (0x6f28_ff90, 0x6f29_0069, "MapListScrollBar"),
    (0x6f28_ff90, 0x6f29_0135, "MapPreferenceScrollBar"),
    (0x6f29_0210, 0x6f29_0215, "ConfirmOKButton"),
    (0x6f29_0210, 0x6f29_0227, "ConfirmCancelButton"),
    (0x6f29_0210, 0x6f29_0239, "OptionsTimeoutValue"),
    (0x6f29_02c0, 0x6f29_0326, "GameplayPanel"),
    (0x6f29_02c0, 0x6f29_0338, "MouseScrollSlider"),
    (0x6f29_02c0, 0x6f29_034a, "MouseScrollDisableCheckBox"),
    (0x6f29_02c0, 0x6f29_035c, "KeyScrollSlider"),
    (0x6f29_02c0, 0x6f29_036e, "TooltipsCheckBox"),
    (0x6f29_02c0, 0x6f29_0380, "HealthBarsCheckBox"),
    (0x6f29_02c0, 0x6f29_0392, "SubgroupCheckBox"),
    (0x6f29_02c0, 0x6f29_03a4, "FormationToggleCheckBox"),
    (0x6f29_02c0, 0x6f29_03b6, "CustomKeysCheckBox"),
    (0x6f29_02c0, 0x6f29_03c8, "GamePortEditBox"),
    (0x6f29_02c0, 0x6f29_03da, "ChatSupportMenu"),
    (0x6f29_02c0, 0x6f29_03ec, "AutosaveReplayCheckBox"),
];

/// 名字带合计（E-0178 H1：static §D 26 处 = 8 绑定 + 兄弟 18）。
pub const ASSEMBLY_NAME_BAND_TOTAL: usize =
    CDIALOG_WAR3_BINDS.len() + ASSEMBLY_SIBLING_NAME_SITES.len();

/// 主帧槽（§A1 伪码 `in_ECX[0x62]`，98×4=0x188）。
pub const CDIALOG_WAR3_MAINFRAME_OFFSET: u32 = 0x188;
/// 帧类型码（§A1 `FUN_6f0a66a0(iVar1,0,0x2ed)`；0x2ed=749，0x2ee=CDialog
/// ——E-0070 相邻档）。
pub const CDIALOG_WAR3_FRAME_TYPE: u32 = 0x2ed;
/// 分配尺寸（§A1 `Ordinal_401(0x2a4,"CDialogWar3.cpp",0x14b,0)`=676B）。
pub const CDIALOG_WAR3_ALLOC_SIZE: u32 = 0x2a4;
/// FDF 档名引用锚（E-0178 H1 引用 E-0007 语料行 24：顶层
/// `Frame "DIALOG" "DialogWar3"` Height 0.2 Width 0.35；不重读 MPQ）。
pub const DIALOGWAR3_FDF_PATH: &str = "UI\\FrameDef\\Glue\\DialogWar3.fdf";
/// 0x6f28fcf0 的唯一 dword 引用位（E-0178 H1：E8 直调零，经指针调用——
/// .rdata 0x6f97723c 处唯一 dword 引用；表属与消费方未逐句，**未决①沿留**）。
pub const CDIALOG_WAR3_PTR_REF_VA: u32 = 0x6f97_723c;

// ---- 两层包装接线（E-0178 H1 精化：CRT 桩带 → InstanceGenerator 全局带） ----

/// CRT 桩（static §4 机械解码，66/66 断言含 10×桩三件套）：每桩 16B 形
/// `call FUN_6f04d0a0`→`push <atexit-thunk>`→`mov dword [全局 IG 对象],
/// <IG vftable>`→`call 0x6f77121f`（atexit 注册）→`pop; ret`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IgStub {
    /// 被包装类名（=GENERATOR_PAIRS 同类行，两面互证）。
    pub class: &'static str,
    /// 桩标记位（static §4 `<--` 行口径）：`mov` 指令 imm32(vt) 字段位。
    pub stub_va: u32,
    /// 静态 InstanceGenerator 全局对象 VA（0x6fbe44xx/.data 带）。
    pub global_va: u32,
    /// IG vftable（=GENERATOR_PAIRS.gen_vt_va；3 槽，≠工厂体）。
    pub ig_vt_va: u32,
    /// atexit thunk VA（0x6f946xxx 带，stride 0x10）。
    pub thunk_va: u32,
}

/// CRT 桩 10 处 ↔ 10 类型静态 InstanceGenerator 全局对象（static §4 表）。
pub const IG_CRT_STUBS: [IgStub; 10] = [
    IgStub {
        class: "CAlliances",
        stub_va: 0x6f00_68bc,
        global_va: 0x6fbe_44c8,
        ig_vt_va: 0x6f96_fe94,
        thunk_va: 0x6f94_6190,
    },
    IgStub {
        class: "CDialogButton",
        stub_va: 0x6f00_6949,
        global_va: 0x6fbe_46b0,
        ig_vt_va: 0x6f97_0e1c,
        thunk_va: 0x6f94_61c0,
    },
    IgStub {
        class: "CQuestItem",
        stub_va: 0x6f00_6b89,
        global_va: 0x6fbe_4650,
        ig_vt_va: 0x6f97_0298,
        thunk_va: 0x6f94_6280,
    },
    IgStub {
        class: "CQuestManager",
        stub_va: 0x6f00_6bb9,
        global_va: 0x6fbe_4638,
        ig_vt_va: 0x6f97_043c,
        thunk_va: 0x6f94_6290,
    },
    IgStub {
        class: "CQuest",
        stub_va: 0x6f00_6be9,
        global_va: 0x6fbe_4680,
        ig_vt_va: 0x6f97_03b0,
        thunk_va: 0x6f94_62a0,
    },
    IgStub {
        class: "CScriptDialogWar3",
        stub_va: 0x6f00_6c49,
        global_va: 0x6fbe_46c8,
        ig_vt_va: 0x6f97_0ea8,
        thunk_va: 0x6f94_62c0,
    },
    IgStub {
        class: "CTimerDialogWar3",
        stub_va: 0x6f00_6cd9,
        global_va: 0x6fbe_4714,
        ig_vt_va: 0x6f97_11f0,
        thunk_va: 0x6f94_62f0,
    },
    IgStub {
        class: "CAllianceEventReg",
        stub_va: 0x6f00_7ab9,
        global_va: 0x6fbe_4c00,
        ig_vt_va: 0x6f97_368c,
        thunk_va: 0x6f94_6830,
    },
    IgStub {
        class: "CDialogButtonEventReg",
        stub_va: 0x6f00_7b79,
        global_va: 0x6fbe_4c48,
        ig_vt_va: 0x6f97_3854,
        thunk_va: 0x6f94_6870,
    },
    IgStub {
        class: "CDialogEventReg",
        stub_va: 0x6f00_7bd9,
        global_va: 0x6fbe_4c78,
        ig_vt_va: 0x6f97_3954,
        thunk_va: 0x6f94_6890,
    },
];

/// atexit 注册族函数（static §4：10 桩尾 `call 0x6f77121f`）。
pub const ATEXIT_REGISTER_VA: u32 = 0x6f77_121f;
/// atexit thunk 带首址（E-0178 H1：0x6f946190 起，stride 0x10；
/// 形=`mov ecx,<全局+4>`+`jmp <IG 析构>`——析构内嵌哈希表子对象）。
pub const ATEXIT_THUNK_BAND_BASE: u32 = 0x6f94_6190;
/// thunk 跳转的 IG 析构体（static §4b 首例 `jmp 0x6f04d0e0`）。
pub const IG_THUNK_DESTRUCTOR_VA: u32 = 0x6f04_d0e0;
/// FUN_6f04d0a0 全 .text E8 调用位点数（static §5：3819 处——E-0178 精化
/// 判读：通用哈希表构造器〔E-0071 桶夹紧 min(4,arg1)/min(1,arg2)〕，
/// 非脚本对象注册专器）。
pub const HASH_CTOR_E8_SITE_COUNT: usize = 3819;

/// InstanceGenerator thiscall 构造器独立副本（bridge §A2 10 体伪码：
/// `FUN_6f04d0a0(imm,param_1)` + `*in_ECX=InstanceGenerator<T>::vftable`；
/// 静态调用方=[]且全库 dword 引用零——未被桩调用，零静态引用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IgFactory {
    pub class: &'static str,
    /// 函数体 VA（前 7 体=E-0084 事实④ GENERATOR_FACTORIES；后 3 体=E-0178
    /// H1 增补 0x6f254330/0x6f2543b0/0x6f2543f0）。
    pub va: u32,
    /// `FUN_6f04d0a0` 首参 imm（§A2 伪码逐体转录；E-0178 H1 对 CAlliances
    /// 0xd8 判读：min(4,imm)=4 桶——10 体 imm 均≥4，桶夹紧后同 4 桶×1 上限）。
    pub ctor_imm: u32,
}

/// 工厂 10 体（bridge §A2）。
pub const IG_FACTORIES: [IgFactory; 10] = [
    IgFactory {
        class: "CAlliances",
        va: 0x6f1f_dca0,
        ctor_imm: 0xd8,
    },
    IgFactory {
        class: "CDialogButton",
        va: 0x6f1f_dd20,
        ctor_imm: 0x3c,
    },
    IgFactory {
        class: "CQuest",
        va: 0x6f1f_dea0,
        ctor_imm: 0x58,
    },
    IgFactory {
        class: "CQuestItem",
        va: 0x6f1f_dec0,
        ctor_imm: 0x34,
    },
    IgFactory {
        class: "CQuestManager",
        va: 0x6f1f_dee0,
        ctor_imm: 0x3c,
    },
    IgFactory {
        class: "CScriptDialogWar3",
        va: 0x6f1f_df20,
        ctor_imm: 0x40,
    },
    IgFactory {
        class: "CTimerDialogWar3",
        va: 0x6f1f_df80,
        ctor_imm: 0x3c,
    },
    IgFactory {
        class: "CAllianceEventReg",
        va: 0x6f25_4330,
        ctor_imm: 0x54,
    },
    IgFactory {
        class: "CDialogButtonEventReg",
        va: 0x6f25_43b0,
        ctor_imm: 0x38,
    },
    IgFactory {
        class: "CDialogEventReg",
        va: 0x6f25_43f0,
        ctor_imm: 0x38,
    },
];

/// IG vtable 3 槽样本（E-0178 H1「IG vtable 3 槽≠工厂」static 外快验：
/// IG<CAlliances> vt 0x6f96fe94 槽值——与工厂体地址无一是同一函数）。
pub const IG_VT_CALLIANCES_SLOTS: [u32; 3] = [0x6f21_2a50, 0x6f20_e940, 0x6f20_c400];

// ---- CAgent vt 0x6f950bd0 24 槽（E-0178 H2，E-0084 未决④ 收口） ----

/// CAgent 单槽（槽值 + 形状级定名；定名=伪码+互证锚，逐句语义未证——
/// 槽 6/14/15/20/21/23 内层按未决③续刀）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentSlot {
    pub va: u32,
    pub name: &'static str,
}

/// CAgent 24 槽静态表（E-0178 H2 表；槽值=static §1 零桥直读）。
pub const CAGENT_VT_SLOTS: [AgentSlot; 24] = [
    AgentSlot {
        va: 0x6f02_18c0,
        name: "析构链（虚调槽7→全局 FUN_6f0219f0→+0x70 对象虚调槽1）",
    },
    AgentSlot {
        va: 0x6f02_1630,
        name: "标量删除析构",
    },
    AgentSlot {
        va: 0x6f05_6af0,
        name: "观察者桶注册/注销（CObserver 系通用；CAdManager 第二表槽2 同函数）",
    },
    AgentSlot {
        va: 0x6f02_1bb0,
        name: "空体（return 0）",
    },
    AgentSlot {
        va: 0x6f05_62e0,
        name: "事件转发壳（事件+8 载荷→虚调槽5；CAdManager 第二表槽4 同函数）",
    },
    AgentSlot {
        va: 0x6f05_6300,
        name: "fire 公共入口（E-0102 CControl 槽4 同函数）",
    },
    AgentSlot {
        va: 0x6f03_8eb0,
        name: "JASS 方法分发器（0x2b61676c 门+param_1 四字符码 switch）",
    },
    AgentSlot {
        va: 0x6f03_8b90,
        name: "类型 ID getter（return 0x2b616761）",
    },
    AgentSlot {
        va: 0x6f03_85c0,
        name: "空体（return 0）",
    },
    AgentSlot {
        va: 0x6f03_84d0,
        name: "转发壳（→虚调槽10）",
    },
    AgentSlot {
        va: 0x6f03_84f0,
        name: "空体（return 0）",
    },
    AgentSlot {
        va: 0x6f03_8bb0,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f03_8ba0,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f03_8610,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f03_90d0,
        name: "重销毁带（虚调槽18+引用释放）",
    },
    AgentSlot {
        va: 0x6f03_8c60,
        name: "广播遍历带（虚调槽19+嵌套计数循环）",
    },
    AgentSlot {
        va: 0x6f02_1bc0,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f02_17a0,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f02_1ce0,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f02_1b20,
        name: "空体（return）",
    },
    AgentSlot {
        va: 0x6f03_9300,
        name: "注册/注销带",
    },
    AgentSlot {
        va: 0x6f03_8da0,
        name: "观察者链遍历广播",
    },
    AgentSlot {
        va: 0x6f02_19b0,
        name: "类型名 getter（return \"CAgent\"，自证）",
    },
    AgentSlot {
        va: 0x6f03_85d0,
        name: "JASS 状态查询/重建（0x2b61676c 门+帧计数 +0x50）",
    },
];

/// 空体槽 10 个（E-0178 H2：3/8/10/11/12/13/16/17/18/19；实质槽 14 个）。
pub const CAGENT_EMPTY_SLOTS: [usize; 10] = [3, 8, 10, 11, 12, 13, 16, 17, 18, 19];

/// 槽6 分发器四字符码 case 域（bridge §B slot6 伪码：param_1 switch；
/// 语义名未证——与 0x2b616761/0x2b61676c 同属 JASS 类型 ID 命名空间，
/// **未决③沿留**）。
pub const CAGENT_DISPATCH_CASES: [u32; 5] = [
    0x6370_2661,
    0x6370_2662,
    0x6070_656f,
    0x6070_6965,
    0x6072_746c,
];

/// CAgent 基类链（static §1 COL+0x10 CHD 解析：CAgent←CObserver←TRefCnt
/// ——E-0017 构造层链另一支；CAgent 无 CLayer/CFrame，非帧类）。
pub const CAGENT_BASE_CHAIN: [&str; 3] = [".?AVCAgent@@", ".?AVCObserver@@", ".?AVTRefCnt@@"];

// ---- 59 槽族同基类判等（E-0178 H4，E-0084 未决② 收口） ----

/// 基类 vtable 登记行（static §2 正向链；非 34 类注册表成员，独立登记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseVtRow {
    pub name: &'static str,
    pub raw_name: &'static str,
    pub td_va: u32,
    pub col_va: u32,
    pub vt_va: u32,
    pub slots: usize,
}

/// CDialog 基表（TD 0x6fb7d230→COL 0x6fa6f144 off=0→vt 0x6f95b71c，59 槽）。
pub const CDIALOG_BASE: BaseVtRow = BaseVtRow {
    name: "CDialog",
    raw_name: ".?AVCDialog@@",
    td_va: 0x6fb7_d230,
    col_va: 0x6fa6_f144,
    vt_va: 0x6f95_b71c,
    slots: 59,
};

/// CFrame 基表（TD 0x6fb7cf98→COL 0x6fa6eb34 off=0→vt 0x6f95a760，57 槽）。
pub const CFRAME_BASE: BaseVtRow = BaseVtRow {
    name: "CFrame",
    raw_name: ".?AVCFrame@@",
    td_va: 0x6fb7_cf98,
    col_va: 0x6fa6_eb34,
    vt_va: 0x6f95_a760,
    slots: 57,
};

/// CFrame→CDialog 增量恰三槽（static §2 末行：前 57 槽同值 54/57）：
/// `(槽, CFrame 值, CDialog 值)`——「族共享槽3/27」的真身=CDialog 基类
/// 对 CFrame 的覆写（E-0165/E-0070「族共享」表述的机制根）。
pub const CFRAME_TO_CDELTA_DELTAS: [(usize, u32, u32); 3] = [
    (1, 0x6f0a_11a0, 0x6f0a_bf00),  // 析构对
    (3, 0x6f09_b470, 0x6f0a_c020),  // 0x40120064/65 二分支族分发器
    (27, 0x6f0a_1f40, 0x6f0a_c050), // E-0102 QuickReplay s3=0x6f0ac020 cases=0 相邻带
];

/// 59 槽族一行（static §2 差分全表：主/次表 VA、vs CDialog 基表差分槽位、
/// 次表槽2 adjustor thunk）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Family59Row {
    pub name: &'static str,
    /// 主表 VA（59 槽）。
    pub main_vt_va: u32,
    /// +0xb4 次表 VA（9 槽）。
    pub secondary_vt_va: u32,
    /// vs CDialog 基表差分槽位 `(槽, 覆写值)`。
    pub overrides: &'static [(usize, u32)],
    /// 次表槽2（adjustor thunk `sub ecx,0xb4; jmp <本类析构>`）。
    pub secondary_thunk2: u32,
}

/// 六类 59 槽族（static §2；判等定案=非差分槽 57 个全与 CDialog 基表一致
/// →**CDialog 单基类派生，非平行演化**）。E-0070「QuickReplay 覆写 4 处
/// {1,3,27,55}」对合：槽3/27 本就是 CDialog 基表值（对 57 屏族基线才显为覆写）。
pub const FAMILY_59: [Family59Row; 6] = [
    Family59Row {
        name: "CGameResultDialog",
        main_vt_va: 0x6f99_0c08,
        secondary_vt_va: 0x6f99_0cf8,
        overrides: &[(1, 0x6f38_a3c0), (3, 0x6f3a_01b0), (55, 0x6f39_5940)],
        secondary_thunk2: 0x6f38_9962,
    },
    Family59Row {
        name: "CGameSaveSplashDialog",
        main_vt_va: 0x6f99_03e8,
        secondary_vt_va: 0x6f99_04d8,
        overrides: &[(1, 0x6f38_a3f0), (55, 0x6f39_5a50)],
        secondary_thunk2: 0x6f38_996d,
    },
    Family59Row {
        name: "CQuickReplayConfirmDialog",
        main_vt_va: 0x6f98_3b78,
        secondary_vt_va: 0x6f98_3c68,
        overrides: &[(1, 0x6f2a_e450), (55, 0x6f2b_e960)],
        secondary_thunk2: 0x6f2a_d011,
    },
    Family59Row {
        name: "CQuickReplayDialog",
        main_vt_va: 0x6f98_3a60,
        secondary_vt_va: 0x6f98_3b50,
        overrides: &[(1, 0x6f2a_e480), (55, 0x6f2b_ea50)],
        secondary_thunk2: 0x6f2a_d01c,
    },
    Family59Row {
        name: "CSuspendDialog",
        main_vt_va: 0x6f99_4314,
        secondary_vt_va: 0x6f99_4404,
        overrides: &[(1, 0x6f38_b390), (55, 0x6f39_8010)],
        secondary_thunk2: 0x6f38_9a3e,
    },
    Family59Row {
        name: "CUnresponsiveDialog",
        main_vt_va: 0x6f99_4a90,
        secondary_vt_va: 0x6f99_4b80,
        overrides: &[(1, 0x6f38_b6a0), (55, 0x6f39_82a0)],
        secondary_thunk2: 0x6f38_9a75,
    },
];

/// CGameResultDialog 槽3 覆写体（bridge §A4：`event+8==0 → FUN_6f3a5940();
/// else → FUN_6f0ac020()`——零码事件本类处理、非零码落族共享；59 槽族内
/// 唯一非 {1,55} 覆写）。
pub const GAMERESULT_SLOT3_VA: u32 = 0x6f3a_01b0;
/// 槽3 零码事件处理体（体未逐句，**未决⑥沿留**）。
pub const GAMERESULT_SLOT3_ZERO_EVENT_VA: u32 = 0x6f3a_5940;
/// CGameResultDialog 槽55 覆写体（§A4：4 按名绑定 +0x16c/+0x170/+0x174/
/// +0x178+守卫+FUN_6f0be300(0x80)×3+FUN_6f0ac110(+0x178)+FUN_6f0bf020 注册
/// +FUN_6f0ac160(+0x170)；四帧名与 GameResultDialog.fdf 对表=未决⑥）。
pub const GAMERESULT_SLOT55_VA: u32 = 0x6f39_5940;
/// CGameResultDialog 构造体（§A4：CDialog 基构造 FUN_6f0abdc0+双 vtable 写，
/// 与 Splash 同构）。
pub const GAMERESULT_CTOR_VA: u32 = 0x6f38_0910;

/// 六类 59 槽族主表活档判等（static §2 差分复现）：读 CDialog 基表 59 槽，
/// 每类主表逐槽比对——覆写槽==登记值、其余槽==基表。返回通过类数（6）。
///
/// 任一非覆写槽偏离基表即判失败（同基类判等的机械内容）。
pub fn verify_fifty_nine_family(pe: &PeImage<'_>) -> Result<usize, DialogVerifyError> {
    let base = read_vtable(pe, CDIALOG_BASE.vt_va)
        .map_err(|_| unreadable("CDialog", "base_vtable", CDIALOG_BASE.vt_va))?;
    if base.slots.len() != CDIALOG_BASE.slots {
        return Err(mismatch(
            "CDialog",
            "base_vtable",
            format!("{} 槽", CDIALOG_BASE.slots),
            format!("{} 槽", base.slots.len()),
        ));
    }
    for row in FAMILY_59.iter() {
        let vt = read_vtable(pe, row.main_vt_va)
            .map_err(|_| unreadable(row.name, "main_vtable", row.main_vt_va))?;
        if vt.slots.len() != CDIALOG_BASE.slots {
            return Err(mismatch(
                row.name,
                "main_vtable",
                format!("{} 槽", CDIALOG_BASE.slots),
                format!("{} 槽", vt.slots.len()),
            ));
        }
        for (i, &actual) in vt.slots.iter().enumerate() {
            let expect = base.slots[i];
            match row.overrides.iter().find(|(s, _)| *s == i) {
                Some(&(_, over)) if over == actual => {}
                Some(&(_, over)) => {
                    return Err(mismatch(
                        row.name,
                        "override",
                        format!("槽{i}={over:#x}"),
                        format!("{actual:#x}"),
                    ));
                }
                None if expect == actual => {}
                None => {
                    return Err(mismatch(
                        row.name,
                        "same_base",
                        format!("槽{i}={expect:#x}（CDialog 基表）"),
                        format!("{actual:#x}"),
                    ));
                }
            }
        }
    }
    Ok(FAMILY_59.len())
}

/// 六类次表（9 槽）互差分活档复现（static §2：以 CQuickReplayDialog 次表
/// 为基，各类次表仅槽2 异==登记 adjustor thunk，其余 8 槽全等）。
/// 返回通过类数（6）。
pub fn verify_fifty_nine_secondary(pe: &PeImage<'_>) -> Result<usize, DialogVerifyError> {
    let base_row = FAMILY_59
        .iter()
        .find(|r| r.name == "CQuickReplayDialog")
        .expect("QuickReplay 基行");
    let base = read_vtable(pe, base_row.secondary_vt_va)
        .map_err(|_| unreadable(base_row.name, "secondary", base_row.secondary_vt_va))?;
    if base.slots.len() != 9 {
        return Err(mismatch(
            base_row.name,
            "secondary",
            "9 槽",
            format!("{} 槽", base.slots.len()),
        ));
    }
    for row in FAMILY_59.iter() {
        let vt = read_vtable(pe, row.secondary_vt_va)
            .map_err(|_| unreadable(row.name, "secondary", row.secondary_vt_va))?;
        if vt.slots.len() != 9 {
            return Err(mismatch(
                row.name,
                "secondary",
                "9 槽",
                format!("{} 槽", vt.slots.len()),
            ));
        }
        if vt.slots[2] != row.secondary_thunk2 {
            return Err(mismatch(
                row.name,
                "secondary_thunk2",
                format!("{:#x}", row.secondary_thunk2),
                format!("{:#x}", vt.slots[2]),
            ));
        }
        for i in 0..9 {
            if i != 2 && vt.slots[i] != base.slots[i] {
                return Err(mismatch(
                    row.name,
                    "secondary",
                    format!("槽{i}={:#x}（QuickReplay 基）", base.slots[i]),
                    format!("{:#x}", vt.slots[i]),
                ));
            }
        }
    }
    Ok(FAMILY_59.len())
}

// ---- 网络命令静态表（E-0178 H3；接线面沿留后续刀） ----
//
// 分发序结论（登记不落码）：命令泵 FUN_6f3086a0（4185B/116 块，唯一
// caller=0x6f310c80）CDataStore 流解析循环内，命令码 0xa6a/0xa69 两 case
// 直调 0x6f2fa110/0x6f2fa030（位点 0x6f3091cd/0x6f30919e）→读出对称四字段
// （FUN_6f3137f0/0x6f313830 ↔ 发送侧 FUN_6f313ba0/0x6f313be0 序列化）→日志带
// （FUN_6f2fcdd0/0x6f2fce10 "War3Net: (INFO): turn %u: %s from %u"）→FUN_6f30ada0
// 对命令对象 +4/+0x10 两成员 fire（+0x10 虚调=观察者 fire 链，与 CAgent 槽5
// FUN_6f056300 家族同机制）。泵上游 0x6f310c80 体与 switch 全序=未决⑤。

/// CNetCommandDialogClick vt 0x6f9732c4 两槽（static §3：槽0=TRefCnt 引用
/// 计数释放壳、槽1=TRefCnt 标量析构——「纯虚壳」实为基类默认对，无业务槽）。
pub const NETCMD_CLICK_VT_SLOTS: [u32; 2] = [0x6f03_1fb0, 0x6f25_0a20];
/// CNetCommandDialogButtonClick vt 0x6f9732b8 两槽（static §3）。
pub const NETCMD_BUTTONCLICK_VT_SLOTS: [u32; 2] = [0x6f03_1fb0, 0x6f25_09f0];
/// 基类链五层（static §3：CNetCommandDialogClick←CNetCommandBase←
/// CNetEventBase←CEvent←TRefCnt）。
pub const NETCMD_BASE_CHAIN: [&str; 5] = [
    ".?AVCNetCommandDialogClick@@",
    ".?AVCNetCommandBase@@",
    ".?AVCNetEventBase@@",
    ".?AVCEvent@@",
    ".?AVTRefCnt@@",
];

/// CNetCommand 构造体（E-0178 H3 零桥字节定案，E-0084 未决⑤ 收口：裸
/// thiscall 构造体，E8 调用方零——经寄存器/内联构造，**未决④沿留**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetCmdCtor {
    /// 标注名（登记辅助，非 RTTI 证据）。
    pub label: &'static str,
    /// 构造体 VA。
    pub body_va: u32,
    /// 写入的 vtable VA；0=未证（第三构造体）。
    pub vt_va: u32,
    /// `mov dword [ecx+8],<命令码>` 的 imm32 活档真值（static §3 字节带小端
    /// 直读：0x000a0069/0x000a006a/0x000a0060；e0178.md H3 速记 0xa69/0xa6a/
    /// 0xa60=其中的 0a/6x 字节对——命令码解码语义未证，不猜）。
    pub cmd_code: u32,
    /// `mov word [ecx+0x14],<子码>`（0x69/0x6a）；0=未证（第三构造体）。
    pub sub_code: u16,
}

/// 三构造体（static §3 无定义带字节带：+0x18..+0x24 四字段清 -1）。
/// 第三体「邻族」非同构：活档 -1 带用 byte mov（c6 41 …）而非前两体的
/// dword mov（c7 41 …）——H3 仅登记其命令码 0xa60，其余形态未逐句不猜。
pub const NETCMD_CTORS: [NetCmdCtor; 3] = [
    NetCmdCtor {
        label: "CNetCommandDialogButtonClick",
        body_va: 0x6f24_fd30,
        vt_va: 0x6f97_32b8,
        cmd_code: 0x000a_0069,
        sub_code: 0x69,
    },
    NetCmdCtor {
        label: "CNetCommandDialogClick",
        body_va: 0x6f24_fd80,
        vt_va: 0x6f97_32c4,
        cmd_code: 0x000a_006a,
        sub_code: 0x6a,
    },
    NetCmdCtor {
        label: "第三构造体（邻族）",
        body_va: 0x6f24_fdd0,
        vt_va: 0,
        cmd_code: 0x000a_0060,
        sub_code: 0,
    },
];

/// CNetCommandDialogClick vt 的 .text 引用三处（static §3：构造体/发送构造/
/// 消费点各一）。
pub const NETCMD_CLICK_VT_REFS: [u32; 3] = [0x6f24_fda6, 0x6f25_25b1, 0x6f2f_a155];
/// CNetCommandDialogButtonClick vt 的 .text 引用三处（static §3）。
pub const NETCMD_BUTTONCLICK_VT_REFS: [u32; 3] = [0x6f24_fd56, 0x6f25_2451, 0x6f2f_a075];

/// 命令泵体内消费点直调位点（static §5：`(消费点, E8 位点)` 各恰一处——
/// 0x6f2fa030/0x6f2fa110 是 FUN_6f3086a0 的 case 分支，非独立入口的调用方）。
pub const NETCMD_CONSUME_CALL_SITES: [(u32, u32); 2] =
    [(0x6f2f_a030, 0x6f30_919e), (0x6f2f_a110, 0x6f30_91cd)];

// ---------------------------------------------------------------------------
// 第十六面：网络命令消费点观察者接线（刀D，2026-11-13）。
//
// 消费：E-0178 H3 分发序定案（泵 FUN_6f3086a0 → 消费点 0x6f2fa030/0x6f2fa110
// 〔=泵 case 0x69/0x6a 分支〕→ 读域四字段 → fire 尾 → FUN_6f30ada0 双成员
// fire 进观察者）+ E-0210 事实②（fire 终端/泵 case 全表）。第十五面
// 「接线面沿留后续刀」的收口段：对话框 JASS 域作为网络命令的**消费点观察者**
// 挂进 netcmd 泵——观察者机制=CAgent 槽5 fire 公共入口（FUN_6f056300，见上
// CAGENT_VT_SLOTS 槽5 行）家族的网络侧入口（E-0101/E-0102 fire 链）。
//
// 泵侧运行期模型（门/退包/观察者对）在 crate::netcmd 刀D 段；本面只承载
// 对话框域的观察者实现与接线常量。
// ---------------------------------------------------------------------------

/// 消费点→读域体（E-0178 H3：`FUN_6f3137f0/0x6f313830` 命令对象
/// +0x18..+0x24 四字段 dword 读出（FUN_6f04d4f0）——与发送侧
/// FUN_6f313ba0/0x6f313be0 序列化对称；e0210 表2 读域列记 "?" 的补档）。
pub const NETCMD_CONSUME_READ_BODIES: [(u32, u32); 2] =
    [(0x6f2f_a030, 0x6f31_37f0), (0x6f2f_a110, 0x6f31_3830)];

/// 消费点→fire 尾（E-0178 H3：FUN_6f2fcdd0/0x6f2fce10=日志带+发送者≠-1
/// 门→FUN_6f30ada0 双成员 fire）。
pub const NETCMD_CONSUME_FIRE_TAILS: [(u32, u32); 2] =
    [(0x6f2f_a030, 0x6f2f_cdd0), (0x6f2f_a110, 0x6f2f_ce10)];

/// fire 带日志格式串原文锚（E-0178 H3 桥伪码字面：turn=env+0x1c68 逐记录
/// 计数〔E-0219 事实①〕、%s=类名带、from=发送者字节）。
pub const NETCMD_FIRE_LOG_FORMAT: &str = "War3Net: (INFO): turn %u: %s from %u\n";

/// 对话框命令对事件（消费点观察者收到的高层事件）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogClickEvent {
    /// 0x69=DialogButtonClick / 0x6a=DialogClick。
    pub subcode: u8,
    /// 发送者字节（命令对象 +0x15）。
    pub sender: u8,
}

/// 对话框域消费点观察者：消费命令对 {0x69, 0x6a}（E-0178 H3 两消费站的
/// 产品面），其余子码不处理（返回 false——观察者对的另一成员可接）。
#[derive(Debug, Default)]
pub struct DialogNetObserver {
    clicks: Vec<DialogClickEvent>,
}

impl DialogNetObserver {
    pub fn new() -> Self {
        Self::default()
    }

    /// 已收对话框命令对（流序）。
    pub fn clicks(&self) -> &[DialogClickEvent] {
        &self.clicks
    }
}

impl crate::netcmd::NetCommandObserver for DialogNetObserver {
    fn on_net_command(&mut self, cmd: &crate::netcmd::CommandDispatch) -> bool {
        match cmd.subcode {
            0x69 | 0x6a => {
                self.clicks.push(DialogClickEvent {
                    subcode: cmd.subcode,
                    sender: cmd.sender,
                });
                true
            }
            _ => false,
        }
    }
}

/// 接线：把对话框观察者注册进泵观察者对成员 A（this+0x4 位——产品决策，
/// 引擎双成员的注册方未证），返回共享柄供消费方读取事件。
pub fn wire_dialog_observer(
    pump: &mut crate::netcmd::CommandPump,
) -> std::rc::Rc<std::cell::RefCell<DialogNetObserver>> {
    let shared = std::rc::Rc::new(std::cell::RefCell::new(DialogNetObserver::new()));
    pump.observers_mut().subscribe(
        crate::netcmd::ObserverSlot::MemberA,
        Box::new(crate::netcmd::SharedObserver(std::rc::Rc::clone(&shared))),
    );
    shared
}
