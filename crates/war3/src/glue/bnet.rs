//! F-GLUE-BNET Battle.net 屏幕族静态面（E-0118 两轮取证的产品面）。
//!
//! 证据：E-0118（事实①-③+二轮 case 逐语义；摘要
//! `evidence/summaries/e0118-bnet-family.txt` §1 类表活档、
//! `evidence/summaries/e0118-case-semantics.txt` 101 case 全表）、
//! E-0102（下行注册对直闭：[15] Main regs=10/[16] Chatroom regs=0）、
//! E-0094（上冒族 34/35→父 52/53——Chatroom 零控件注册的机制面）、
//! E-0052（FUN_6f318130=CFadeTimer 勘误互证）、E-0008（弹窗原语 FUN_6f090b00）。
//!
//! 只做**静态表**：33 类 RTTI 双表（主表 off=0 + 次 9 槽接口表 off=0xb4，
//! +0xb4=dword[0x2d] 实证——ctor 内次表写点）、槽数分层、屏板头 6 槽基座、
//! 三屏 slot3 case 全表 101 路（Main 26/Chatroom 8+3 空消费/ChatPanel 67）、
//! Chatroom 入场门、注册对交叉锚。未取证面不实现：case 分发/面板装入/网络面
//! 的**运行时行为**。
//!
//! ChatPanel 67 路深语义名表 [`CHATPANEL_CASE_SEMANTICS`]
//! （E-0118 case 语义摘要消费，2026-11-12 消费窗线三②）：串锚/实名消费锚
//! 落业务名（BNET_* 搜索族、/w /f 命令族、CLAN_RANK、CControlSet 挂接体
//! FUN_6f7c0e00=E-0070 ③、FUN_6f291d50=E-0160 选中 getter、FUN_6f098390=
//! AddChild=E-0017）；不可证处 `name: None` 形状级。E-0118 二轮未决①
//! 「约 40 路深语义名」就此按摘要可证面落名，运行期面仍沿留。
//!
//! 勘误锚（E-0118 自 record）：FUN_6f318130 = CFadeTimer 构造（[0xc]=0.01、
//! [0xd]=2），非"网络面注册"——Main/Chatroom ctor 内嵌渐隐计时器成员。

/// 次接口表偏移（COL off=0xb4=+0xb4=dword[0x2d]；E-0118 事实①全族化）。
pub const SUB_TABLE_OFFSET: u32 = 0xb4;
/// 次接口表槽数（全族统一 9 槽）。
pub const SUB_TABLE_SLOTS: u32 = 9;

// ---------------------------------------------------------------------------
// 屏板头 6 槽基座（E-0118 事实②；与 NetGlue 屏的差异锚：slot4）
// ---------------------------------------------------------------------------

/// slot0 标量删除 shim。
pub const SLOT0_SCALAR_DELETE: u32 = 0x6f03_1fb0;
/// slot2 观察者注册（E-0101 体系）。
pub const SLOT2_OBSERVER_REG: u32 = 0x6f05_6af0;
/// slot4 = host-set 包装（**0x6f0991f0，CGlueMgr 同款**——与 NetGlue 屏的
/// 直中转 0x6f0562e0 不同；E-0118 事实②）。
pub const SLOT4_HOST_SET: u32 = 0x6f09_91f0;
/// slot5 fire 守卫（FUN_6f056300，E-0102 事实⑤ fire 公共入口）。
pub const SLOT5_FIRE_GUARD: u32 = 0x6f05_6300;

// ---------------------------------------------------------------------------
// 33 类 RTTI 双表（E-0118 事实①；槽数分层：屏 57/板 61·59/Pane 68/
// ListBox 95/Item 73·69/Data·InfoEvent 2）
// ---------------------------------------------------------------------------

/// 一个 Battle.net 族类的静态面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BnetClass {
    pub name: &'static str,
    /// Type Descriptor VA。
    pub td: u32,
    /// 主表 COL（off=0）。
    pub col: u32,
    /// 主 vtable VA。
    pub vtable: u32,
    /// 主表槽数。
    pub slot_count: u32,
    /// 次 9 槽接口表 vtable（Some=有次表；COL off=0xb4）。
    pub sub_vtable: Option<u32>,
    /// 主表逐槽值（屏板/对话框 9 类全量转录；控件族探针 64 槽截断仅类头，
    /// 此处为空切片——槽数以 `slot_count` 为准）。
    pub slots: &'static [u32],
}

pub const CLASSES: [BnetClass; 33] = [
    // ── 33 类主表（摘要 §1 逐类；全槽转录=屏板/对话框 9 类，控件族仅类头〔探针 64 槽截断〕）──
    BnetClass {
        name: "CBattleNetMain",
        td: 0x6fb8_a3d8,
        col: 0x6fa8_0f8c,
        vtable: 0x6f98_09e4,
        slot_count: 57,
        sub_vtable: Some(0x6f98_0acc),
        slots: &[
            0x6f03_1fb0,
            0x6f2a_db10,
            0x6f05_6af0,
            0x6f2d_0db0,
            0x6f09_91f0,
            0x6f05_6300,
            0x6f09_ca30,
            0x6f09_d000,
            0x6f09_cf10,
            0x6f09_9210,
            0x6f0a_22b0,
            0x6f0a_2300,
            0x6f09_bac0,
            0x6f0a_2270,
            0x6f09_ba20,
            0x6f09_ba70,
            0x6f09_ba40,
            0x6f09_ba50,
            0x6f09_ba30,
            0x6f09_ba80,
            0x6f09_b7e0,
            0x6f2d_7580,
            0x6f09_b9c0,
            0x6f09_b9d0,
            0x6f09_b9a0,
            0x6f09_baf0,
            0x6f09_b960,
            0x6f2d_6fc0,
            0x6f09_b7c0,
            0x6f09_b890,
            0x6f2d_7be0,
            0x6f09_b8b0,
            0x6f09_b8e0,
            0x6f09_b7f0,
            0x6f09_b830,
            0x6f09_b860,
            0x6f09_ba00,
            0x6f09_ba10,
            0x6f09_ba90,
            0x6f09_b9e0,
            0x6f09_b9f0,
            0x6f09_b7d0,
            0x6f09_bae0,
            0x6f09_bad0,
            0x6f09_bb30,
            0x6f09_bb50,
            0x6f0a_20f0,
            0x6f0a_1f80,
            0x6f09_b940,
            0x6f09_85e0,
            0x6f09_aa20,
            0x6f09_9a50,
            0x6f09_a320,
            0x6f09_d450,
            0x6f0a_1870,
            0x6f2b_9d60,
            0x6f0a_2040,
        ],
    },
    BnetClass {
        name: "CBattleNetChatroom",
        td: 0x6fb8_9ff4,
        col: 0x6fa8_0498,
        vtable: 0x6f97_d1a0,
        slot_count: 57,
        sub_vtable: Some(0x6f97_d288),
        slots: &[
            0x6f03_1fb0,
            0x6f2a_d750,
            0x6f05_6af0,
            0x6f2d_0270,
            0x6f09_91f0,
            0x6f05_6300,
            0x6f09_ca30,
            0x6f09_d000,
            0x6f09_cf10,
            0x6f09_9210,
            0x6f0a_22b0,
            0x6f0a_2300,
            0x6f09_bac0,
            0x6f0a_2270,
            0x6f09_ba20,
            0x6f09_ba70,
            0x6f09_ba40,
            0x6f09_ba50,
            0x6f09_ba30,
            0x6f09_ba80,
            0x6f09_b7e0,
            0x6f09_b9b0,
            0x6f09_b9c0,
            0x6f09_b9d0,
            0x6f09_b9a0,
            0x6f09_baf0,
            0x6f09_b960,
            0x6f2d_6e00,
            0x6f09_b7c0,
            0x6f09_b890,
            0x6f2d_7b60,
            0x6f09_b8b0,
            0x6f09_b8e0,
            0x6f09_b7f0,
            0x6f09_b830,
            0x6f09_b860,
            0x6f09_ba00,
            0x6f09_ba10,
            0x6f09_ba90,
            0x6f09_b9e0,
            0x6f09_b9f0,
            0x6f09_b7d0,
            0x6f09_bae0,
            0x6f09_bad0,
            0x6f09_bb30,
            0x6f09_bb50,
            0x6f0a_20f0,
            0x6f0a_1f80,
            0x6f09_b940,
            0x6f09_85e0,
            0x6f09_aa20,
            0x6f09_9a50,
            0x6f09_a320,
            0x6f09_d450,
            0x6f0a_1870,
            0x6f2b_85a0,
            0x6f0a_2040,
        ],
    },
    BnetClass {
        name: "CBattleNetSubPanel",
        td: 0x6fb8_9fac,
        col: 0x6fa8_03b4,
        vtable: 0x6f97_d30c,
        slot_count: 61,
        sub_vtable: Some(0x6f97_d404),
        slots: &[
            0x6f03_1fb0,
            0x6f2a_dc70,
            0x6f05_6af0,
            0x6f09_b470,
            0x6f09_91f0,
            0x6f05_6300,
            0x6f09_ca30,
            0x6f09_d000,
            0x6f09_cf10,
            0x6f09_9210,
            0x6f0a_22b0,
            0x6f0a_2300,
            0x6f09_bac0,
            0x6f0a_2270,
            0x6f09_ba20,
            0x6f09_ba70,
            0x6f09_ba40,
            0x6f09_ba50,
            0x6f09_ba30,
            0x6f09_ba80,
            0x6f09_b7e0,
            0x6f09_b9b0,
            0x6f09_b9c0,
            0x6f09_b9d0,
            0x6f09_b9a0,
            0x6f09_baf0,
            0x6f09_b960,
            0x6f0a_1f40,
            0x6f09_b7c0,
            0x6f09_b890,
            0x6f09_bab0,
            0x6f09_b8b0,
            0x6f09_b8e0,
            0x6f09_b7f0,
            0x6f09_b830,
            0x6f09_b860,
            0x6f09_ba00,
            0x6f09_ba10,
            0x6f09_ba90,
            0x6f09_b9e0,
            0x6f09_b9f0,
            0x6f09_b7d0,
            0x6f09_bae0,
            0x6f09_bad0,
            0x6f09_bb30,
            0x6f09_bb50,
            0x6f0a_20f0,
            0x6f0a_1f80,
            0x6f09_b940,
            0x6f09_85e0,
            0x6f09_aa20,
            0x6f09_9a50,
            0x6f09_a320,
            0x6f09_d450,
            0x6f0a_1870,
            0x6f0a_1960,
            0x6f0a_2040,
            0x6f2c_6f00,
            0x6f2c_dd40,
            0x6f2d_b3f0,
            0x6f2e_6080,
        ],
    },
    BnetClass {
        name: "CBattleNetChatPanel",
        td: 0x6fb8_9fd0,
        col: 0x6fa8_0424,
        vtable: 0x6f97_e340,
        slot_count: 61,
        sub_vtable: Some(0x6f97_e438),
        slots: &[
            0x6f03_1fb0,
            0x6f2a_d720,
            0x6f05_6af0,
            0x6f2c_fbc0,
            0x6f09_91f0,
            0x6f05_6300,
            0x6f09_ca30,
            0x6f09_d000,
            0x6f09_cf10,
            0x6f09_9210,
            0x6f0a_22b0,
            0x6f0a_2300,
            0x6f09_bac0,
            0x6f0a_2270,
            0x6f09_ba20,
            0x6f09_ba70,
            0x6f09_ba40,
            0x6f09_ba50,
            0x6f09_ba30,
            0x6f09_ba80,
            0x6f09_b7e0,
            0x6f2d_7410,
            0x6f09_b9c0,
            0x6f09_b9d0,
            0x6f09_b9a0,
            0x6f09_baf0,
            0x6f09_b960,
            0x6f2d_6cd0,
            0x6f09_b7c0,
            0x6f09_b890,
            0x6f09_bab0,
            0x6f09_b8b0,
            0x6f09_b8e0,
            0x6f09_b7f0,
            0x6f09_b830,
            0x6f09_b860,
            0x6f09_ba00,
            0x6f09_ba10,
            0x6f09_ba90,
            0x6f09_b9e0,
            0x6f09_b9f0,
            0x6f09_b7d0,
            0x6f09_bae0,
            0x6f09_bad0,
            0x6f09_bb30,
            0x6f09_bb50,
            0x6f0a_20f0,
            0x6f0a_1f80,
            0x6f09_b940,
            0x6f09_85e0,
            0x6f09_aa20,
            0x6f09_9a50,
            0x6f09_a320,
            0x6f09_d450,
            0x6f0a_1870,
            0x6f2b_7560,
            0x6f0a_2040,
            0x6f2c_6e00,
            0x6f2c_dc20,
            0x6f2d_b390,
            0x6f2e_6080,
        ],
    },
    BnetClass {
        name: "CBattleNetChatActionMenu",
        td: 0x6fb8_a064,
        col: 0x6fa8_05a4,
        vtable: 0x6f97_d544,
        slot_count: 95,
        sub_vtable: Some(0x6f97_d6c4),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetHelpDialog",
        td: 0x6fb8_a190,
        col: 0x6fa8_0930,
        vtable: 0x6f97_e080,
        slot_count: 59,
        sub_vtable: Some(0x6f97_e170),
        slots: &[
            0x6f03_1fb0,
            0x6f2a_da50,
            0x6f05_6af0,
            0x6f0a_c020,
            0x6f09_91f0,
            0x6f05_6300,
            0x6f09_ca30,
            0x6f09_d000,
            0x6f09_cf10,
            0x6f09_9210,
            0x6f0a_22b0,
            0x6f0a_2300,
            0x6f09_bac0,
            0x6f0a_2270,
            0x6f09_ba20,
            0x6f09_ba70,
            0x6f09_ba40,
            0x6f09_ba50,
            0x6f09_ba30,
            0x6f09_ba80,
            0x6f09_b7e0,
            0x6f2d_7540,
            0x6f09_b9c0,
            0x6f09_b9d0,
            0x6f09_b9a0,
            0x6f2d_7ee0,
            0x6f09_b960,
            0x6f0a_c050,
            0x6f09_b7c0,
            0x6f09_b890,
            0x6f09_bab0,
            0x6f09_b8b0,
            0x6f09_b8e0,
            0x6f09_b7f0,
            0x6f09_b830,
            0x6f09_b860,
            0x6f09_ba00,
            0x6f09_ba10,
            0x6f09_ba90,
            0x6f09_b9e0,
            0x6f09_b9f0,
            0x6f09_b7d0,
            0x6f09_bae0,
            0x6f09_bad0,
            0x6f09_bb30,
            0x6f09_bb50,
            0x6f0a_20f0,
            0x6f0a_1f80,
            0x6f09_b940,
            0x6f09_85e0,
            0x6f2c_3d50,
            0x6f09_9a50,
            0x6f09_a320,
            0x6f09_d450,
            0x6f0a_1870,
            0x6f2b_9990,
            0x6f0a_2040,
            0x6f0a_c000,
            0x6f0a_c010,
        ],
    },
    BnetClass {
        name: "CBattleNetTeamInvitation",
        td: 0x6fb8_a0cc,
        col: 0x6fa8_06ec,
        vtable: 0x6f97_d8a4,
        slot_count: 57,
        sub_vtable: Some(0x6f97_d98c),
        slots: &[
            0x6f03_1fb0,
            0x6f2a_dca0,
            0x6f05_6af0,
            0x6f2d_13f0,
            0x6f09_91f0,
            0x6f05_6300,
            0x6f09_ca30,
            0x6f09_d000,
            0x6f09_cf10,
            0x6f09_9210,
            0x6f0a_22b0,
            0x6f0a_2300,
            0x6f09_bac0,
            0x6f0a_2270,
            0x6f09_ba20,
            0x6f09_ba70,
            0x6f09_ba40,
            0x6f09_ba50,
            0x6f09_ba30,
            0x6f09_ba80,
            0x6f09_b7e0,
            0x6f09_b9b0,
            0x6f09_b9c0,
            0x6f09_b9d0,
            0x6f09_b9a0,
            0x6f09_baf0,
            0x6f09_b960,
            0x6f2d_70b0,
            0x6f09_b7c0,
            0x6f09_b890,
            0x6f09_bab0,
            0x6f09_b8b0,
            0x6f09_b8e0,
            0x6f09_b7f0,
            0x6f09_b830,
            0x6f09_b860,
            0x6f09_ba00,
            0x6f09_ba10,
            0x6f09_ba90,
            0x6f09_b9e0,
            0x6f09_b9f0,
            0x6f09_b7d0,
            0x6f09_bae0,
            0x6f09_bad0,
            0x6f09_bb30,
            0x6f09_bb50,
            0x6f0a_20f0,
            0x6f0a_1f80,
            0x6f09_b940,
            0x6f09_85e0,
            0x6f09_aa20,
            0x6f09_9a50,
            0x6f09_a320,
            0x6f09_d450,
            0x6f0a_1870,
            0x6f2b_baf0,
            0x6f0a_2040,
        ],
    },
    BnetClass {
        name: "CBattleNetClanInvitation",
        td: 0x6fb8_a168,
        col: 0x6fa8_08c0,
        vtable: 0x6f97_df10,
        slot_count: 57,
        sub_vtable: Some(0x6f97_dff8),
        slots: &[
            0x6f03_1fb0,
            0x6f2a_d7e0,
            0x6f05_6af0,
            0x6f2d_0310,
            0x6f09_91f0,
            0x6f05_6300,
            0x6f09_ca30,
            0x6f09_d000,
            0x6f09_cf10,
            0x6f09_9210,
            0x6f0a_22b0,
            0x6f0a_2300,
            0x6f09_bac0,
            0x6f0a_2270,
            0x6f09_ba20,
            0x6f09_ba70,
            0x6f09_ba40,
            0x6f09_ba50,
            0x6f09_ba30,
            0x6f09_ba80,
            0x6f09_b7e0,
            0x6f09_b9b0,
            0x6f09_b9c0,
            0x6f09_b9d0,
            0x6f09_b9a0,
            0x6f09_baf0,
            0x6f09_b960,
            0x6f2d_6e30,
            0x6f09_b7c0,
            0x6f09_b890,
            0x6f09_bab0,
            0x6f09_b8b0,
            0x6f09_b8e0,
            0x6f09_b7f0,
            0x6f09_b830,
            0x6f09_b860,
            0x6f09_ba00,
            0x6f09_ba10,
            0x6f09_ba90,
            0x6f09_b9e0,
            0x6f09_b9f0,
            0x6f09_b7d0,
            0x6f09_bae0,
            0x6f09_bad0,
            0x6f09_bb30,
            0x6f09_bb50,
            0x6f0a_20f0,
            0x6f0a_1f80,
            0x6f09_b940,
            0x6f09_85e0,
            0x6f09_aa20,
            0x6f09_9a50,
            0x6f09_a320,
            0x6f09_d450,
            0x6f0a_1870,
            0x6f2b_85b0,
            0x6f0a_2040,
        ],
    },
    BnetClass {
        name: "CBattleNetClanInviteDialog",
        td: 0x6fb8_a13c,
        col: 0x6fa8_084c,
        vtable: 0x6f97_dc60,
        slot_count: 59,
        sub_vtable: Some(0x6f97_dd50),
        slots: &[
            0x6f03_1fb0,
            0x6f2a_d810,
            0x6f05_6af0,
            0x6f2d_0350,
            0x6f09_91f0,
            0x6f05_6300,
            0x6f09_ca30,
            0x6f09_d000,
            0x6f09_cf10,
            0x6f09_9210,
            0x6f0a_22b0,
            0x6f0a_2300,
            0x6f09_bac0,
            0x6f0a_2270,
            0x6f09_ba20,
            0x6f09_ba70,
            0x6f09_ba40,
            0x6f09_ba50,
            0x6f09_ba30,
            0x6f09_ba80,
            0x6f09_b7e0,
            0x6f09_b9b0,
            0x6f09_b9c0,
            0x6f09_b9d0,
            0x6f09_b9a0,
            0x6f09_baf0,
            0x6f09_b960,
            0x6f2d_6e40,
            0x6f09_b7c0,
            0x6f09_b890,
            0x6f09_bab0,
            0x6f09_b8b0,
            0x6f09_b8e0,
            0x6f09_b7f0,
            0x6f09_b830,
            0x6f09_b860,
            0x6f09_ba00,
            0x6f09_ba10,
            0x6f09_ba90,
            0x6f09_b9e0,
            0x6f09_b9f0,
            0x6f09_b7d0,
            0x6f09_bae0,
            0x6f09_bad0,
            0x6f09_bb30,
            0x6f09_bb50,
            0x6f0a_20f0,
            0x6f0a_1f80,
            0x6f09_b940,
            0x6f09_85e0,
            0x6f09_aa20,
            0x6f09_9a50,
            0x6f09_a320,
            0x6f09_d450,
            0x6f0a_1870,
            0x6f2b_8690,
            0x6f0a_2040,
            0x6f2c_e010,
            0x6f2c_e160,
        ],
    },
    BnetClass {
        name: "CBattleNetFriendsPane",
        td: 0x6fb8_a0f4,
        col: 0x6fa8_075c,
        vtable: 0x6f97_da70,
        slot_count: 68,
        sub_vtable: Some(0x6f97_db84),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetClanPane",
        td: 0x6fb8_a118,
        col: 0x6fa8_07d4,
        vtable: 0x6f97_ddd4,
        slot_count: 68,
        sub_vtable: Some(0x6f97_dee8),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetScheduledGame",
        td: 0x6fb8_9f84,
        col: 0x6fa8_0340,
        vtable: 0x6f97_d028,
        slot_count: 59,
        sub_vtable: Some(0x6f97_d118),
        slots: &[
            0x6f03_1fb0,
            0x6f2a_dc10,
            0x6f05_6af0,
            0x6f2d_1250,
            0x6f09_91f0,
            0x6f05_6300,
            0x6f09_ca30,
            0x6f09_d000,
            0x6f09_cf10,
            0x6f09_9210,
            0x6f0a_22b0,
            0x6f0a_2300,
            0x6f09_bac0,
            0x6f0a_2270,
            0x6f09_ba20,
            0x6f09_ba70,
            0x6f09_ba40,
            0x6f09_ba50,
            0x6f09_ba30,
            0x6f09_ba80,
            0x6f09_b7e0,
            0x6f09_b9b0,
            0x6f09_b9c0,
            0x6f09_b9d0,
            0x6f09_b9a0,
            0x6f09_baf0,
            0x6f09_b960,
            0x6f2d_7050,
            0x6f09_b7c0,
            0x6f09_b890,
            0x6f09_bab0,
            0x6f09_b8b0,
            0x6f09_b8e0,
            0x6f09_b7f0,
            0x6f09_b830,
            0x6f09_b860,
            0x6f09_ba00,
            0x6f09_ba10,
            0x6f09_ba90,
            0x6f09_b9e0,
            0x6f09_b9f0,
            0x6f09_b7d0,
            0x6f09_bae0,
            0x6f09_bad0,
            0x6f09_bb30,
            0x6f09_bb50,
            0x6f0a_20f0,
            0x6f0a_1f80,
            0x6f09_b940,
            0x6f2a_fbc0,
            0x6f2c_3d60,
            0x6f09_9a50,
            0x6f09_a320,
            0x6f09_d450,
            0x6f0a_1870,
            0x6f2b_b3b0,
            0x6f0a_2040,
            0x6f2c_e100,
            0x6f2c_e190,
        ],
    },
    BnetClass {
        name: "CBattleNetInfoEvent",
        td: 0x6fb8_a218,
        col: 0x6fa8_0ac4,
        vtable: 0x6f97_e47c,
        slot_count: 2,
        sub_vtable: None,
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetUserListBox",
        td: 0x6fb8_93f8,
        col: 0x6fa7_ed48,
        vtable: 0x6f97_66a0,
        slot_count: 95,
        sub_vtable: Some(0x6f97_6820),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetUserListBoxData",
        td: 0x6fb8_93d0,
        col: 0x6fa7_ecf8,
        vtable: 0x6f97_6544,
        slot_count: 2,
        sub_vtable: None,
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetUserListBoxItem",
        td: 0x6fb8_9324,
        col: 0x6fa7_eaec,
        vtable: 0x6f97_6550,
        slot_count: 73,
        sub_vtable: Some(0x6f97_6678),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetNewsBox",
        td: 0x6fb8_9464,
        col: 0x6fa7_ee90,
        vtable: 0x6f97_69a4,
        slot_count: 95,
        sub_vtable: Some(0x6f97_6b24),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetNewsBoxData",
        td: 0x6fb8_941c,
        col: 0x6fa7_edc4,
        vtable: 0x6f97_6848,
        slot_count: 2,
        sub_vtable: None,
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetNewsBoxItem",
        td: 0x6fb8_9440,
        col: 0x6fa7_ee14,
        vtable: 0x6f97_6854,
        slot_count: 73,
        sub_vtable: Some(0x6f97_697c),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetFriendsListBox",
        td: 0x6fb8_9484,
        col: 0x6fa7_ef0c,
        vtable: 0x6f97_6ca8,
        slot_count: 95,
        sub_vtable: Some(0x6f97_6e28),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetFriendsListBoxData",
        td: 0x6fb8_94ac,
        col: 0x6fa7_ef88,
        vtable: 0x6f97_6b4c,
        slot_count: 2,
        sub_vtable: None,
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetFriendsListBoxItem",
        td: 0x6fb8_94d8,
        col: 0x6fa7_efd8,
        vtable: 0x6f97_6b58,
        slot_count: 73,
        sub_vtable: Some(0x6f97_6c80),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetClanMateListBox",
        td: 0x6fb8_9504,
        col: 0x6fa7_f054,
        vtable: 0x6f97_6fac,
        slot_count: 95,
        sub_vtable: Some(0x6f97_712c),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetClanMateListBoxData",
        td: 0x6fb8_952c,
        col: 0x6fa7_f0d0,
        vtable: 0x6f97_6e50,
        slot_count: 2,
        sub_vtable: None,
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetClanMateListBoxItem",
        td: 0x6fb8_9558,
        col: 0x6fa7_f120,
        vtable: 0x6f97_6e5c,
        slot_count: 73,
        sub_vtable: Some(0x6f97_6f84),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetProfileListBox",
        td: 0x6fb8_99a4,
        col: 0x6fa7_ffe0,
        vtable: 0x6f97_afd0,
        slot_count: 95,
        sub_vtable: Some(0x6f97_b150),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetProfileListBoxData",
        td: 0x6fb8_9930,
        col: 0x6fa7_fe9c,
        vtable: 0x6f97_ad38,
        slot_count: 2,
        sub_vtable: None,
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetProfileListBoxItem",
        td: 0x6fb8_9978,
        col: 0x6fa7_ff64,
        vtable: 0x6f97_ae80,
        slot_count: 73,
        sub_vtable: Some(0x6f97_afa8),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetIconSelectBox",
        td: 0x6fb8_9908,
        col: 0x6fa7_fe24,
        vtable: 0x6f97_ab28,
        slot_count: 68,
        sub_vtable: Some(0x6f97_ac3c),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetIconSelectBoxData",
        td: 0x6fb8_9228,
        col: 0x6fa7_fd60,
        vtable: 0x6f97_a9dc,
        slot_count: 2,
        sub_vtable: None,
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetIconSelectBoxItem",
        td: 0x6fb8_98dc,
        col: 0x6fa7_fdac,
        vtable: 0x6f97_a9e8,
        slot_count: 69,
        sub_vtable: Some(0x6f97_ab00),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetStatusBox",
        td: 0x6fb8_95fc,
        col: 0x6fa7_f358,
        vtable: 0x6f97_a29c,
        slot_count: 68,
        sub_vtable: Some(0x6f97_a3b0),
        slots: &[],
    },
    BnetClass {
        name: "CBattleNetChatEditBox",
        td: 0x6fb8_a1b4,
        col: 0x6fa8_09a4,
        vtable: 0x6f97_e1f4,
        slot_count: 69,
        sub_vtable: Some(0x6f97_e30c),
        slots: &[],
    },
];

/// 按类名查。
pub fn find_class(name: &str) -> Option<&'static BnetClass> {
    CLASSES.iter().find(|c| c.name == name)
}

// ---------------------------------------------------------------------------
// 三屏 slot3 case 全表（E-0118 事实②+二轮；分发体 switch(*(event+8))）
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// ChatPanel 67 路深语义名表（E-0118 case 语义摘要逐 case 消费；2026-11-12
// 消费窗线三认领块②）。`CHATPANEL_CASES` 是 case→handler VA 机械表，本表
// 是并行语义表：`name: Some` = 摘要内可证业务名（串锚/原语消费锚直映），
// `name: None` = 形状级（定性=摘要「调」带转录，不冒充实名）。
// ---------------------------------------------------------------------------

/// 一路 ChatPanel case 的深语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChatPanelCaseSemantics {
    /// case 号（与 [`CHATPANEL_CASES`] 同号空间）。
    pub case_id: u32,
    /// 业务名（摘要内串锚/实名消费锚可证；不可证=None）。
    pub name: Option<&'static str>,
    /// 形状/语义注记（E-0118 case 语义摘要逐行转录）。
    pub shape: &'static str,
}

const fn named(case_id: u32, name: &'static str, shape: &'static str) -> ChatPanelCaseSemantics {
    ChatPanelCaseSemantics {
        case_id,
        name: Some(name),
        shape,
    }
}

const fn shape(case_id: u32, shape: &'static str) -> ChatPanelCaseSemantics {
    ChatPanelCaseSemantics {
        case_id,
        name: None,
        shape,
    }
}

/// ChatPanel 67 路语义全表（序=case 号升序，与摘要行序一致；每行可追溯到
/// `evidence/summaries/e0118-case-semantics.txt` ChatPanel 节）。
pub const CHATPANEL_CASE_SEMANTICS: [ChatPanelCaseSemantics; 67] = [
    shape(0x00, "FUN_6f2e3c40 回调族（8 行）"),
    named(0x01, "弹窗+连接门族", "FUN_6f090b00+FUN_6f29e8f0+GlueData+FUN_6f2ee230"),
    named(0x02, "弹窗+连接门族", "FUN_6f090b00+FUN_6f29e8f0+GlueData+FUN_6f2e3c40"),
    shape(0x03, "FUN_6f2e3c40 回调族（8 行）"),
    named(0x04, "偏好读+硬件探测弹窗族", "FUN_6f023e00/6f023ed0+FUN_6f025a70 硬件首配播种（E-0161）+弹窗"),
    named(0x07, "偏好读+硬件探测弹窗族", "同 case4 带形（FUN_6f025a70 消费实证）"),
    named(0x08, "GlueData 挂件族", "FUN_6f2c07c0+FUN_6f2c1880+FUN_6f2e3c40"),
    shape(0x0a, "FUN_6f2e8380 回调族（8 行）"),
    shape(0x0b, "FUN_6f2e8380 回调族（8 行）"),
    named(0x0c, "弹窗+连接门族", "FUN_6f090b00+FUN_6f29e8f0+GlueData+FUN_6f2e3c40"),
    shape(0x0d, "FUN_6f2ebda0 回调族（8 行）"),
    named(0x0e, "弹窗+查名带族", "FUN_6f090b00+FUN_6f2a2300+FUN_6f2c4180+FUN_6f2e8380+Ordinal_查名带"),
    shape(0x0f, "FUN_6f2e8380 回调族（15 行）"),
    named(
        0x10,
        "BNET_STATUS_ANONSEARCH_CANCEL",
        "匿名搜索取消（串锚；FUN_6f29c040/6f29c0c0+FUN_6f30d990+FUN_6f791b10）",
    ),
    shape(0x11, "GlueData+FUN_6f2c1e30/6f2c2040 消费带（40 行）"),
    named(
        0x12,
        "列表盒选中项消费",
        "FUN_6f291d50=E-0160 选中项 getter 实消费+FUN_6f0b0450",
    ),
    shape(0x13, "13 行薄体（无外调记录）"),
    named(
        0x14,
        "动态 UI 装入族",
        "FUN_6f0573d0+FUN_6f0909c0（E-0059 工厂链）+FDF 帧创建族+FUN_6f291650",
    ),
    shape(0x15, "FUN_6f291650+FUN_6f2c4150 消费带（20 行）"),
    named(0x16, "动态 UI 装入族", "同 case14 带形+FUN_6f2c12c0+FUN_6f2ec430"),
    shape(0x17, "FUN_6f2c12c0+FUN_6f2c4150 消费带（20 行）"),
    named(0x18, "动态 UI 装入族", "同 case14 带形+FUN_6f2c1880"),
    shape(0x19, "FUN_6f291650+FUN_6f2c1880 消费带（23 行）"),
    named(
        0x1a,
        "私聊/屏蔽命令族",
        "串锚 \"/w %s %s\"+\"/squelch %s\"+\"/unsquelch %s\"（103 行+Ordinal_578 查名）",
    ),
    named(0x1b, "好友添加命令", "串锚 \"/f a %s\"（FUN_6f0aeda0+FUN_6f2e9b90）"),
    shape(0x1c, "FUN_6f2c25b0 消费带（9 行）"),
    shape(0x1d, "FUN_6f2c5b30+FUN_6f2b0270/6f2b3530 消费带（25 行）"),
    named(0x1e, "收尾组合体", "尾调 case0xf/0x1a/0xc 同族+FUN_6f33b500 点击音"),
    named(0x1f, "私聊命令族", "串锚 \"/w %s %s\"（57 行；FUN_6f2c19c0/6f2c19d0+FUN_6f291e20）"),
    named(
        0x20,
        "通道注册族",
        "FUN_6f30eda0 通道消费（E-0109 原语实证）+FUN_6f283a90",
    ),
    named(0x21, "CLAN_RANK_%d", "氏族阶串锚（FUN_6f2e9a90+FUN_6f840f40）"),
    named(
        0x22,
        "BNET_ANON_FIND_TITLE_SCHEDULED",
        "预约游戏搜索（串锚 99 行）+FUN_6f30eda0 通道注册（E-0109 原语消费）",
    ),
    named(0x23, "BNET_STATUS_ANONSEARCH_FOUND", "串锚（67 行；FUN_6f790960/6f790cc0）"),
    named(0x24, "BNET_STATUS_ANONSEARCH_JOINWAIT", "串锚（50 行薄体）"),
    shape(0x25, "FUN_6f2a22d0+FUN_6f2c21b0 消费带（17 行）"),
    shape(0x26, "FUN_6f2a22d0+FUN_6f2c21b0 消费带（17 行）"),
    named(0x27, "好友添加命令", "串锚 \"/f a %s\"（FUN_6f2b0270）"),
    named(0x28, "收尾组合体", "尾调 case1/2/0xc 同族三连"),
    shape(0x29, "FUN_6f2b0810 消费带（13 行）"),
    named(0x2a, "弹窗+查名带族", "FUN_6f090b00+FUN_6f28c3a0+SetText（Ordinal_578）"),
    named(0x2b, "网络注册族", "GlueData+FUN_6f30fa20（net 注册）"),
    shape(0x2c, "FUN_6f29c860/6f2aeaa0/6f2b3530/6f2d6650/6f2e1d50/6f2f10b0 六调带（43 行）"),
    named(0x2d, "弹窗+音带族", "FUN_6f090b00+FUN_6f0b5a40+FUN_6f2c3e70+FUN_6f2eaac0+FUN_6f33bc20（屏乐变体枚举）"),
    shape(0x2e, "FUN_6f0b5170+FUN_6f2eaac0 消费带（50 行）"),
    shape(0x2f, "FUN_6f2e9a90 消费带（13 行）"),
    named(0x30, "弹窗+音带族", "同 case2d 带形+FUN_6f2ea160+FUN_6f30d990"),
    named(0x31, "弹窗+音带族", "同 case30 带形（姊妹体）"),
    named(0x32, "网络注册族", "FUN_6f2e9b90+FUN_6f30fa20"),
    named(0x33, "CLAN_RANK_%d", "氏族阶串锚×2（弹窗带 32 行）"),
    named(
        0x34,
        "BNET_ANON_FIND_TITLE_SCHEDULED 搜索带",
        "串锚 +FORFEIT+BNET_STATUS_ANONSEARCH_SEARCH_SCHED（99 行；FUN_6f291f20/6f29bf80/6f29c040/6f29c0c0/6f29c120）",
    ),
    named(
        0x35,
        "BNET_STATUS_ANONSEARCH_FOUND 宿主带",
        "串锚（67 行）+FUN_6f14d670/14d910/14df10=E-0094 消息宿主族交互",
    ),
    named(
        0x36,
        "BNET_STATUS_ANONSEARCH_JOINWAIT 宿主带",
        "串锚（50 行）+FUN_6f30eda0 通道+FUN_6f2eeac0",
    ),
    shape(0x37, "GlueData+FUN_6f2dd1d0+FUN_6f30e9c0/6f30ecd0 网络带（56 行弹窗）"),
    named(0x38, "网络注册族", "FUN_6f29c4e0+FUN_6f2b10a0+GlueData+FUN_6f30fa20"),
    named(0x39, "弹窗+连接门族", "FUN_6f29c4e0+FUN_6f2b45e0+FUN_6f2eeac0+FUN_6f30fa20（弹窗）"),
    shape(0x3a, "FUN_6f09ca50 帧带（17 行）"),
    named(0x3b, "子帧追加带", "FUN_6f098390=AddChild（E-0017）+FUN_6f0984e0/6f098780/6f09c840（50 行）"),
    named(0x3c, "CControlSet 挂接体", "FUN_6f7c0e00=E-0070 ③定名（42 行）"),
    named(0x3d, "装配带", "FUN_6f09d2b0+FUN_6f0bd750=E-0140 装配体消费（30 行）"),
    shape(0x3e, "偏好/查询带：FUN_6f021fb0/6f022010/6f022250/6f04efb0/6f18b030/6f18b1a0（26 行）"),
    shape(0x3f, "FUN_6f2b4b40→FUN_6f2e3d90 转发（8 行）"),
    named(0x40, "CControlSet 挂接体", "FUN_6f7c0e00（同 case3c）"),
    named(0x41, "CControlSet 挂接体", "FUN_6f7c0e00（同 case3c）"),
    named(0x42, "定时器布防族", "FUN_6f2e9660+FUN_6f7c0480 布防原语（E-0162）+FUN_6f771125"),
    shape(0x43, "FUN_6f09ca50 帧带（同 case3a）"),
    named(0x44, "CControlSet 挂接体", "FUN_6f7c0e00（同 case3c）"),
    named(0x45, "定时器布防族", "同 case42 带形（姊妹体）"),
];

/// 按号查 ChatPanel 深语义行。
pub fn chatpanel_case_semantics(case_id: u32) -> Option<&'static ChatPanelCaseSemantics> {
    CHATPANEL_CASE_SEMANTICS
        .iter()
        .find(|c| c.case_id == case_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_table_invariants() {
        for c in CLASSES.iter() {
            if !c.slots.is_empty() {
                assert_eq!(
                    c.slot_count as usize,
                    c.slots.len(),
                    "{} 全槽类槽数=slots 长度",
                    c.name
                );
            }
        }
        // 槽数分层锚（E-0118 事实①）。
        assert_eq!(find_class("CBattleNetMain").unwrap().slot_count, 57);
        assert_eq!(find_class("CBattleNetChatroom").unwrap().slot_count, 57);
        assert_eq!(find_class("CBattleNetSubPanel").unwrap().slot_count, 61);
        assert_eq!(find_class("CBattleNetChatPanel").unwrap().slot_count, 61);
        assert_eq!(find_class("CBattleNetFriendsPane").unwrap().slot_count, 68);
        assert_eq!(find_class("CBattleNetUserListBox").unwrap().slot_count, 95);
        assert_eq!(
            find_class("CBattleNetUserListBoxItem").unwrap().slot_count,
            73
        );
        assert_eq!(find_class("CBattleNetInfoEvent").unwrap().slot_count, 2);
        assert_eq!(find_class("CBattleNetInfoEvent").unwrap().sub_vtable, None);
        // 有次表的类共 26（33 类中 Data/InfoEvent 等 2 槽类无次表）。
        assert_eq!(
            CLASSES.iter().filter(|c| c.sub_vtable.is_some()).count(),
            26
        );
    }

    #[test]
    fn screen_head_base_slots() {
        // Main/Chatroom 头 6 槽基座（slot1=逐类 dtor 不在基座常量）。
        for name in ["CBattleNetMain", "CBattleNetChatroom"] {
            let c = find_class(name).unwrap();
            assert_eq!(c.slots[0], SLOT0_SCALAR_DELETE, "{name} slot0");
            assert_eq!(c.slots[2], SLOT2_OBSERVER_REG, "{name} slot2");
            assert_eq!(c.slots[4], SLOT4_HOST_SET, "{name} slot4=host-set");
            assert_eq!(c.slots[5], SLOT5_FIRE_GUARD, "{name} slot5");
        }
        let main = find_class("CBattleNetMain").unwrap();
        assert_eq!(main.slots[3], MAIN_SLOT3, "Main slot3 分发体");
        let chatroom = find_class("CBattleNetChatroom").unwrap();
        assert_eq!(chatroom.slots[3], CHATROOM_SLOT3, "Chatroom slot3 分发体");
        // slot4 与 NetGlue 屏差异（host-set 包装 vs 直中转）。
        assert_ne!(SLOT4_HOST_SET, 0x6f05_62e0);
    }

    #[test]
    fn case_tables_invariants() {
        assert_eq!(MAIN_CASES.len(), 26);
        assert_eq!(CHATROOM_CASES.len(), 8);
        assert_eq!(CHATPANEL_CASES.len(), 67);
        let tables: [&[CaseEntry]; 3] = [&MAIN_CASES, &CHATROOM_CASES, &CHATPANEL_CASES];
        for table in tables {
            let ids: Vec<u32> = table.iter().map(|c| c.case_id).collect();
            let mut sorted = ids.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), ids.len(), "case 号唯一");
        }
        // Main 九按钮注册对直映锚（E-0118 二轮：case0-5/8/9/0x10/0x11）。
        let main_ids: Vec<u32> = MAIN_CASES.iter().map(|c| c.case_id).collect();
        for id in [0u32, 1, 3, 4, 5, 8, 9, 0x10, 0x11] {
            assert!(main_ids.contains(&id), "Main case {id:#x} 注册对直映在表");
        }
        // Chatroom 空消费 case 与表互斥。
        for e in CHATROOM_EMPTY_CASES {
            assert!(
                !CHATROOM_CASES.iter().any(|c| c.case_id == e),
                "空 case {e:#x} 不应有 handler"
            );
        }
    }

    #[test]
    fn enter_gate_and_erratum() {
        assert_eq!(CHATROOM_ENTER_VT78, 0x6f2d_7b60);
        assert_eq!(POPUP_PRIMITIVE_0X200, 0x200);
        assert_eq!(MAIN_REG_COUNT, 10);
        assert_eq!(CHATROOM_REG_COUNT, 0, "Chatroom 零控件注册（上冒族）");
        assert_eq!(FADE_TIMER_RATE, 0.01);
        assert_eq!(FADE_TIMER_CTOR, 0x6f31_8130);
    }

    #[test]
    fn chatpanel_semantics_cover_all_cases() {
        // 语义表与 VA 机械表同号空间：全覆盖、一一对应、handler 一致性由集成
        // 测试对摘要活档断言（此处守表结构不变量）。
        assert_eq!(CHATPANEL_CASE_SEMANTICS.len(), CHATPANEL_CASES.len());
        for (sem, entry) in CHATPANEL_CASE_SEMANTICS.iter().zip(CHATPANEL_CASES.iter()) {
            assert_eq!(sem.case_id, entry.case_id, "case 号同序");
        }
        // 具名行抽样（串锚/消费锚直映；余由集成测试对摘要逐行互证）。
        assert_eq!(
            chatpanel_case_semantics(0x10).unwrap().name,
            Some("BNET_STATUS_ANONSEARCH_CANCEL")
        );
        assert_eq!(
            chatpanel_case_semantics(0x1a).unwrap().name,
            Some("私聊/屏蔽命令族")
        );
        assert_eq!(
            chatpanel_case_semantics(0x21).unwrap().name,
            Some("CLAN_RANK_%d")
        );
        assert_eq!(
            chatpanel_case_semantics(0x3c).unwrap().name,
            Some("CControlSet 挂接体")
        );
        assert_eq!(
            chatpanel_case_semantics(0x03).unwrap().name,
            None,
            "不可证=形状级"
        );
        assert!(chatpanel_case_semantics(0x50).is_none(), "越界=None");
    }
}
