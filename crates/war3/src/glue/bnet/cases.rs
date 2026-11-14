//! 三屏 slot3 case 表（E-0118：CaseEntry+MAIN_CASES 26/CHATROOM_CASES 8/CHATPANEL_CASES 67+分发体锚+入场门/注册对交叉/CFadeTimer 勘误锚）。
/// 一路 case：case 号 → handler VA。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaseEntry {
    pub case_id: u32,
    pub handler: u32,
}

/// Main 分发体 VA（E-0118 事实②：108 行 switch，26 路）。
pub const MAIN_SLOT3: u32 = 0x6f2d_0db0;
/// Chatroom 分发体 VA（case0..8 有 handler；case 9/0xa/0xb 空消费 return 1
/// ——与 E-0064「槽3 事件 0-8」对合）。
pub const CHATROOM_SLOT3: u32 = 0x6f2d_0270;
/// Chatroom 空消费 case 号（return 1，无 handler）。
pub const CHATROOM_EMPTY_CASES: [u32; 3] = [9, 0xa, 0xb];
/// ChatPanel 分发体 VA（267 行，聊天命令面 67 路）。
pub const CHATPANEL_SLOT3: u32 = 0x6f2c_fbc0;
/// SubPanel 槽3 = CControl 通用（E-0101 活档同值）。
pub const SUBPANEL_SLOT3: u32 = 0x6f09_b470;
/// HelpDialog 槽3 = 对话框族共享。
pub const HELPDIALOG_SLOT3: u32 = 0x6f0a_c020;
pub const MAIN_CASES: [CaseEntry; 26] = [
    CaseEntry {
        case_id: 0x0,
        handler: 0x6f2d_ca70,
    },
    CaseEntry {
        case_id: 0x1,
        handler: 0x6f2d_9940,
    },
    CaseEntry {
        case_id: 0x2,
        handler: 0x6f2d_9d30,
    },
    CaseEntry {
        case_id: 0x3,
        handler: 0x6f2c_9100,
    },
    CaseEntry {
        case_id: 0x4,
        handler: 0x6f2c_90a0,
    },
    CaseEntry {
        case_id: 0x5,
        handler: 0x6f2d_c710,
    },
    CaseEntry {
        case_id: 0x6,
        handler: 0x6f2d_9160,
    },
    CaseEntry {
        case_id: 0x7,
        handler: 0x6f2d_caf0,
    },
    CaseEntry {
        case_id: 0x8,
        handler: 0x6f2d_ca90,
    },
    CaseEntry {
        case_id: 0x9,
        handler: 0x6f2d_cad0,
    },
    CaseEntry {
        case_id: 0xa,
        handler: 0x6f2c_cc30,
    },
    CaseEntry {
        case_id: 0xb,
        handler: 0x6f2c_8e90,
    },
    CaseEntry {
        case_id: 0xc,
        handler: 0x6f2c_e290,
    },
    CaseEntry {
        case_id: 0xd,
        handler: 0x6f2c_b1a0,
    },
    CaseEntry {
        case_id: 0xe,
        handler: 0x6f2c_f640,
    },
    CaseEntry {
        case_id: 0xf,
        handler: 0x6f2c_f880,
    },
    CaseEntry {
        case_id: 0x10,
        handler: 0x6f2d_9ae0,
    },
    CaseEntry {
        case_id: 0x11,
        handler: 0x6f2c_8b10,
    },
    CaseEntry {
        case_id: 0x12,
        handler: 0x6f2c_8370,
    },
    CaseEntry {
        case_id: 0x13,
        handler: 0x6f2d_d710,
    },
    CaseEntry {
        case_id: 0x14,
        handler: 0x6f7c_0e00,
    },
    CaseEntry {
        case_id: 0x15,
        handler: 0x6f2e_8470,
    },
    CaseEntry {
        case_id: 0x16,
        handler: 0x6f2a_eeb0,
    },
    CaseEntry {
        case_id: 0x17,
        handler: 0x6f0a_edf0,
    },
    CaseEntry {
        case_id: 0x18,
        handler: 0x6f2e_9790,
    },
    CaseEntry {
        case_id: 0x19,
        handler: 0x6f2e_6520,
    },
];

pub const CHATROOM_CASES: [CaseEntry; 8] = [
    CaseEntry {
        case_id: 0x0,
        handler: 0x6f2c_e1f0,
    },
    CaseEntry {
        case_id: 0x1,
        handler: 0x6f2d_a5c0,
    },
    CaseEntry {
        case_id: 0x2,
        handler: 0x6f2d_b2b0,
    },
    CaseEntry {
        case_id: 0x3,
        handler: 0x6f2d_b2a0,
    },
    CaseEntry {
        case_id: 0x4,
        handler: 0x6f2c_f550,
    },
    CaseEntry {
        case_id: 0x6,
        handler: 0x6f2c_82e0,
    },
    CaseEntry {
        case_id: 0x7,
        handler: 0x6f2c_82f0,
    },
    CaseEntry {
        case_id: 0x8,
        handler: 0x6f2d_afd0,
    },
];

pub const CHATPANEL_CASES: [CaseEntry; 67] = [
    CaseEntry {
        case_id: 0x0,
        handler: 0x6f2d_c560,
    },
    CaseEntry {
        case_id: 0x1,
        handler: 0x6f2d_aa20,
    },
    CaseEntry {
        case_id: 0x2,
        handler: 0x6f2d_cc00,
    },
    CaseEntry {
        case_id: 0x3,
        handler: 0x6f2c_db90,
    },
    CaseEntry {
        case_id: 0x4,
        handler: 0x6f2d_d650,
    },
    CaseEntry {
        case_id: 0x7,
        handler: 0x6f2d_6a80,
    },
    CaseEntry {
        case_id: 0x8,
        handler: 0x6f2d_a5d0,
    },
    CaseEntry {
        case_id: 0xa,
        handler: 0x6f2c_9160,
    },
    CaseEntry {
        case_id: 0xb,
        handler: 0x6f2c_f540,
    },
    CaseEntry {
        case_id: 0xc,
        handler: 0x6f2d_aab0,
    },
    CaseEntry {
        case_id: 0xd,
        handler: 0x6f2d_59d0,
    },
    CaseEntry {
        case_id: 0xe,
        handler: 0x6f2d_6800,
    },
    CaseEntry {
        case_id: 0xf,
        handler: 0x6f2c_80c0,
    },
    CaseEntry {
        case_id: 0x10,
        handler: 0x6f2c_7170,
    },
    CaseEntry {
        case_id: 0x11,
        handler: 0x6f2d_a250,
    },
    CaseEntry {
        case_id: 0x12,
        handler: 0x6f2c_91f0,
    },
    CaseEntry {
        case_id: 0x13,
        handler: 0x6f2c_9220,
    },
    CaseEntry {
        case_id: 0x14,
        handler: 0x6f2d_d920,
    },
    CaseEntry {
        case_id: 0x15,
        handler: 0x6f2d_da50,
    },
    CaseEntry {
        case_id: 0x16,
        handler: 0x6f2d_33f0,
    },
    CaseEntry {
        case_id: 0x17,
        handler: 0x6f2d_3510,
    },
    CaseEntry {
        case_id: 0x18,
        handler: 0x6f2c_a570,
    },
    CaseEntry {
        case_id: 0x19,
        handler: 0x6f2c_a6a0,
    },
    CaseEntry {
        case_id: 0x1a,
        handler: 0x6f2c_9380,
    },
    CaseEntry {
        case_id: 0x1b,
        handler: 0x6f2d_cb80,
    },
    CaseEntry {
        case_id: 0x1c,
        handler: 0x6f2d_59e0,
    },
    CaseEntry {
        case_id: 0x1d,
        handler: 0x6f2d_c1e0,
    },
    CaseEntry {
        case_id: 0x1e,
        handler: 0x6f2c_f7c0,
    },
    CaseEntry {
        case_id: 0x1f,
        handler: 0x6f2c_f3c0,
    },
    CaseEntry {
        case_id: 0x20,
        handler: 0x6f2d_d190,
    },
    CaseEntry {
        case_id: 0x21,
        handler: 0x6f2d_d1d0,
    },
    CaseEntry {
        case_id: 0x22,
        handler: 0x6f2c_a410,
    },
    CaseEntry {
        case_id: 0x23,
        handler: 0x6f2c_a4d0,
    },
    CaseEntry {
        case_id: 0x24,
        handler: 0x6f2d_dae0,
    },
    CaseEntry {
        case_id: 0x25,
        handler: 0x6f2d_6ba0,
    },
    CaseEntry {
        case_id: 0x26,
        handler: 0x6f2d_d600,
    },
    CaseEntry {
        case_id: 0x27,
        handler: 0x6f2d_32a0,
    },
    CaseEntry {
        case_id: 0x28,
        handler: 0x6f2d_d590,
    },
    CaseEntry {
        case_id: 0x29,
        handler: 0x6f2c_9e30,
    },
    CaseEntry {
        case_id: 0x2a,
        handler: 0x6f2d_99f0,
    },
    CaseEntry {
        case_id: 0x2b,
        handler: 0x6f2c_9170,
    },
    CaseEntry {
        case_id: 0x2c,
        handler: 0x6f2c_9780,
    },
    CaseEntry {
        case_id: 0x2d,
        handler: 0x6f2d_ce30,
    },
    CaseEntry {
        case_id: 0x2e,
        handler: 0x6f2d_cfe0,
    },
    CaseEntry {
        case_id: 0x2f,
        handler: 0x6f2d_cfb0,
    },
    CaseEntry {
        case_id: 0x30,
        handler: 0x6f2c_aa60,
    },
    CaseEntry {
        case_id: 0x31,
        handler: 0x6f2c_9f20,
    },
    CaseEntry {
        case_id: 0x32,
        handler: 0x6f2c_9930,
    },
    CaseEntry {
        case_id: 0x33,
        handler: 0x6f2c_99e0,
    },
    CaseEntry {
        case_id: 0x34,
        handler: 0x6f2c_71b0,
    },
    CaseEntry {
        case_id: 0x35,
        handler: 0x6f2c_77b0,
    },
    CaseEntry {
        case_id: 0x36,
        handler: 0x6f2d_49d0,
    },
    CaseEntry {
        case_id: 0x37,
        handler: 0x6f2d_cc90,
    },
    CaseEntry {
        case_id: 0x38,
        handler: 0x6f2d_3870,
    },
    CaseEntry {
        case_id: 0x39,
        handler: 0x6f2d_4e80,
    },
    CaseEntry {
        case_id: 0x3a,
        handler: 0x6f09_ca50,
    },
    CaseEntry {
        case_id: 0x3b,
        handler: 0x6f09_d2b0,
    },
    CaseEntry {
        case_id: 0x3c,
        handler: 0x6f7c_0e00,
    },
    CaseEntry {
        case_id: 0x3d,
        handler: 0x6f2e_8e60,
    },
    CaseEntry {
        case_id: 0x3e,
        handler: 0x6f02_a2f0,
    },
    CaseEntry {
        case_id: 0x3f,
        handler: 0x6f2b_4b40,
    },
    CaseEntry {
        case_id: 0x40,
        handler: 0x6f7c_0e00,
    },
    CaseEntry {
        case_id: 0x41,
        handler: 0x6f7c_0e00,
    },
    CaseEntry {
        case_id: 0x42,
        handler: 0x6f2a_f7b0,
    },
    CaseEntry {
        case_id: 0x43,
        handler: 0x6f09_ca50,
    },
    CaseEntry {
        case_id: 0x44,
        handler: 0x6f7c_0e00,
    },
    CaseEntry {
        case_id: 0x45,
        handler: 0x6f2a_f7b0,
    },
];

// ---------------------------------------------------------------------------
// 入场门/注册对交叉/勘误锚（E-0118 事实②+二轮）
// ---------------------------------------------------------------------------

/// Chatroom 入场（slot30/+0x78）GlueData 单例门：getter
/// FUN_6f2c07c0()[+0xc]==0（未连接）→ 弹窗 FUN_6f090b00(0x200)+回退切屏
/// FUN_6f29e8f0；已连接→FUN_6f2e3410 正常入场（E-0118 事实②/E-0004b 同款）。
pub const CHATROOM_ENTER_VT78: u32 = 0x6f2d_7b60;
pub const GLUEDATA_SINGLETON_GETTER: u32 = 0x6f2c_07c0;
pub const GLUEDATA_CONNECTED_FIELD: u32 = 0xc;
pub const POPUP_PRIMITIVE_0X200: u32 = 0x200;
pub const ENTER_FALLBACK_SCREEN: u32 = 0x6f29_e8f0;
pub const ENTER_CONNECTED_PATH: u32 = 0x6f2e_3410;
/// Main slot30（+0x78）入场体。
pub const MAIN_ENTER_VT78: u32 = 0x6f2d_7be0;

/// 注册对交叉（E-0118 二轮查库直闭，源=E-0102 表）：Main regs=10
/// （九按钮+直发 2）；Chatroom regs=**0**——其 slot3 事件来自子面板上冒/广播族
/// （E-0094 34/35→父 52/53 链），非控件通道。
pub const MAIN_REG_COUNT: u32 = 10;
pub const CHATROOM_REG_COUNT: u32 = 0;

/// 勘误锚：FUN_6f318130 = CFadeTimer 构造（*in_ECX=CFadeTimer::vftable、
/// [0xc]=0.01f、[0xd]=2；E-0052 raw 实证）——第一刀认领块"网络面注册"误读。
pub const FADE_TIMER_CTOR: u32 = 0x6f31_8130;
pub const FADE_TIMER_RATE: f32 = 0.01;
