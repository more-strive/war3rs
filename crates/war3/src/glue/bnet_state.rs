//! BN 静态状态机行为序（E-0273 事实④「C4 BN 静态状态机全支路（E-0121 未决③
//! 闭）」；2026-12-19 MENU-CSCREENS-W 消费落码——纯消费零新 job）。
//!
//! 与 [`super::bnet`] 的分域：彼件＝E-0118 BN 屏幕族**静态表**（33 类 RTTI/
//! 101 case 语义名/注册对），本件＝E-0273 事实④的**行为序**（MM case1 init
//! 全体 `FUN_6f2c8120`＋case0x1b 状态机 `FUN_6f2cc4d0` 全支路＋BN Main 槽55
//! 字段绑定面锚）。
//!
//! 承载边界：
//! - init 体 `vt+0x148()` 查询结果 **==-1 支的续链未转录**（事实④只录缺省
//!   网关串构造形）——纯核对该支返 `DefaultGateway`（含构造步骤序）止，
//!   不派生后续行为；else 支（选中 realm 解析）续链按原文箭头序全录。
//! - case0x1b 的 **esi+0x168 写方**＝事实④沿留②（三面零写负结论双通道，
//!   P3 网络回调带候选）——本件不实现写方，读点锚照录。
//! - BN Main 槽55 体级字段绑定（五钮注册/面板域 {+0x1f8..+0x260}/取串文案）
//!   事实④只录**面级清单**，钮文本串键未取证——本件落锚常量＋钮清单，
//!   不派生文案。
//! - `FUN_6f09c700`（init 尾站）/`FUN_6f2b4370` 三门/`FUN_6f2b44f0` 的体语义
//!   未转录——按调用形状承载（步骤表登记），不宣称副作用。

// ─────────────────────────
// 锚 VA（事实④原文地址直转录）
// ─────────────────────────

/// BN 状态机锚体 VA（事实④＋消费注记一沿留②读点）。
pub mod bnet_state_va {
    /// MM case1 BN init 全体（事实④）。
    pub const INIT_BODY: u32 = 0x6f2c_8120;
    /// case0x1b 状态机体（事实④；switch event+0x18）。
    pub const STATE_MACHINE_BODY: u32 = 0x6f2c_c4d0;
    /// realm 选择器查询虚槽（vt+0x148；事实④ init 序首）。
    pub const SELECTOR_QUERY_SLOT: u32 = 0x148;
    /// 网关查询体（FUN_6f2c07c0；事实④ init 序）。
    pub const GATEWAY_QUERY: u32 = 0x6f2c_07c0;
    /// 网关序号判定体（FUN_6f2ebbd0；事实④ init 序——==-1 支触发）。
    pub const GATEWAY_INDEX_CHECK: u32 = 0x6f2e_bbd0;
    /// 缺省网关串构造三件（FUN_6f156270/FUN_6f2b6df0/FUN_6f2c10a0；事实④）。
    pub const DEFAULT_GW_FORMAT: u32 = 0x6f15_6270;
    pub const DEFAULT_GW_CONCAT: u32 = 0x6f2b_6df0;
    pub const GW_STORE: u32 = 0x6f2c_10a0;
    /// 选中 realm 解析体（FUN_6f2e9350；事实④ else 支）。
    pub const REALM_RESOLVE: u32 = 0x6f2e_9350;
    /// 连接消息发送体（FUN_6f2f0470；事实④ else 支——"BNET_CONNECT_INIT"）。
    pub const CONNECT_SEND: u32 = 0x6f2f_0470;
    /// 会话生成对（FUN_6f30eda0(this,0)+FUN_6f30e610；事实④——同 LAN 会话
    /// 生成尾，[`crate::glue::lansession`] 同原语域）。
    pub const SESSION_GEN_A: u32 = 0x6f30_eda0;
    pub const SESSION_GEN_B: u32 = 0x6f30_e610;
    /// 对话框栈 push 体（FUN_6f2b3110；事实④——与 E-0273 事实②同原语）。
    pub const DIALOG_STACK_PUSH: u32 = 0x6f2b_3110;
    /// init 尾站（FUN_6f09c700；事实④——调用形状，体语义未转录）。
    pub const INIT_TAIL: u32 = 0x6f09_c700;
    /// case1 网关解析体（FUN_6f2e92f0；事实④——存 FUN_6f2c07c0()+0x11c/+0x1c）。
    pub const GW_CONFIG_PARSE: u32 = 0x6f2e_92f0;
    /// case1 三门体（FUN_6f2b4370(1/2/8)；事实④）。
    pub const GW_TRIPLE_GATE: u32 = 0x6f2b_4370;
    /// case1 尾站（FUN_6f2b44f0→+0x5ec+位4；事实④）。
    pub const GW_CONFIG_TAIL: u32 = 0x6f2b_44f0;
    /// gateway 对话框体（FUN_6f2f1190；事实④ case0x10——E-0273 刀二① 同体，
    /// 行为序在 [`crate::glue::evtrt::realm_mode`]）。
    pub const GATEWAY_DIALOG_BODY: u32 = 0x6f2f_1190;
    /// 错误文案构造代取体（FUN_6f2c1850(0x80)；事实④ case0x14/0x15/0x17）。
    pub const ERROR_TEXT_ALLOC: u32 = 0x6f2c_1850;
    // Ordinal_503（拼接）原文只给序号无 VA——不设 VA 常量，步骤表按序号
    // 文字承载（Storm!#503 IAT 槽 0x6f94_e684 归 E-0331 域在档，跨档 join
    // 待其域窗核定，不在本刀钉）。
    /// 失败回退族四件（FUN_6f2b2c80/FUN_6f2b2e00/FUN_6f30d6f0/FUN_6f2b46c0；
    /// 事实④ default 支）。
    pub const FALLBACK_CHAIN: [u32; 4] = [0x6f2b_2c80, 0x6f2b_2e00, 0x6f30_d6f0, 0x6f2b_46c0];
    /// 失败回退弹窗（FUN_6f29e8f0(0,0,0,4,1)；事实④——连接失败回退路径定谳；
    /// 弹窗原语域 [`crate::glue::popupface`]）。
    pub const FALLBACK_POPUP: u32 = 0x6f29_e8f0;
    /// BN Main 槽55 字段绑定初始化体（FUN_6f2b9d60，12378B；事实④面级清单）。
    pub const BN_MAIN_SLOT55: u32 = 0x6f2b_9d60;
    /// BN Main 槽55 五钮注册体（FUN_6f2c3590；事实④）。
    pub const BN_MAIN_SLOT55_BTN: u32 = 0x6f2c_3590;
    /// 取串原语（FUN_6f090b00(0x200)；事实④ BN Main 文案）。
    pub const GET_STR_0X200: u32 = 0x6f09_0b00;
    /// esi+0x168 读点（E-0063 0x2d0ff4 case0x19 SetScreen 实参；事实④沿留②
    /// ——写方 P3 沿留，本件只录读点）。
    pub const FIELD_168_READSITE: u32 = 0x2d0_ff4;
}

/// 缺省网关串格式（事实④原文逐字：`"%s.WAR3.battle.net;%s"`）。
pub const DEFAULT_GATEWAY_FMT: &str = "%s.WAR3.battle.net;%s";
/// case1 连接消息串（事实④：`BNET_CONNECT_DOWNLOAD`）。
pub const BNET_CONNECT_DOWNLOAD: &str = "BNET_CONNECT_DOWNLOAD";
/// else 支连接消息串（事实④：`BNET_CONNECT_INIT`）。
pub const BNET_CONNECT_INIT: &str = "BNET_CONNECT_INIT";
/// case1 MessageBox 标题/正文串（事实④原文逐字）。
pub const GW_MESSAGEBOX_TITLE: &str = "Warcraft III";
pub const GW_MESSAGEBOX_BODY: &str = "Battle.net Gateways";
/// case1 状态写站字段（事实④：+0x5dc=0xb／+0x5d4=0；+0x5ec+位4）。
pub const GW_STATE_FIELD_5DC: u32 = 0x5dc;
pub const GW_STATE_FIELD_5D4: u32 = 0x5d4;
pub const GW_STATE_FIELD_5EC: u32 = 0x5ec;
pub const GW_STATE_5DC_VALUE: u32 = 0xb;
/// case1 三门实参（事实④：FUN_6f2b4370(1/2/8)）。
pub const GW_TRIPLE_GATE_ARGS: [u32; 3] = [1, 2, 8];
/// case1 尾站位 4（事实④：FUN_6f2b44f0→+0x5ec+位4）。
pub const GW_TAIL_BIT: u32 = 4;
/// case0x1b 的 switch 字段（事实④：switch event+0x18）。
pub const STATE_MACHINE_SWITCH_FIELD: u32 = 0x18;
/// 空支 case 集（事实④：case 0xb/0x11/0x13/0x16）。
pub const EMPTY_CASES: [u32; 4] = [0xb, 0x11, 0x13, 0x16];
/// 错误文案构造支 case 集（事实④：case0x14/0x15/0x17）。
pub const ERROR_TEXT_CASES: [u32; 3] = [0x14, 0x15, 0x17];
/// gateway 配置支 case 号（事实④：case1）。
pub const GW_CONFIG_CASE: u32 = 1;
/// gateway 对话框支 case 号（事实④：case0x10）。
pub const GW_DIALOG_CASE: u32 = 0x10;
/// 错误文案构造代取尺寸（事实④：FUN_6f2c1850(0x80)）。
pub const ERROR_TEXT_ALLOC_SIZE: u32 = 0x80;
/// 取串尺寸（事实④：取串 0x200 族）。
pub const GET_STR_SIZE: u32 = 0x200;
/// init 尾 SUSPEND 置位（事实④：SUSPEND|=1——位 0 同步切屏挂起旗，
/// [`crate::glue::cases::SUSPEND_FLAG_VA`] 同址域）。
pub const INIT_SUSPEND_BIT: u32 = 1;
/// BN Main 槽55 五钮清单（事实④面级：TOS/NewAccount/ChangePassword/
/// ChangeEmail/Logon——FUN_6f2c3590 同体注册）。
pub const BN_MAIN_SLOT55_BUTTONS: [&str; 5] = [
    "TOS",
    "NewAccount",
    "ChangePassword",
    "ChangeEmail",
    "Logon",
];
/// BN Main 槽55 面板域（事实④：{+0x1f8..+0x260}）。
pub const BN_MAIN_PANEL_FIELD_RANGE: (u32, u32) = (0x1f8, 0x260);

// ─────────────────────────
// MM case1 init（FUN_6f2c8120）
// ─────────────────────────

/// init 体分派结果（事实④两支——==-1 支续链未转录止于缺省网关串）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BnInitOutcome {
    /// ==-1 支：缺省网关串构造（[`DEFAULT_GATEWAY_FMT`] 经
    /// [`bnet_state_va::DEFAULT_GW_FORMAT`]＋[`bnet_state_va::DEFAULT_GW_CONCAT`]＋
    /// [`bnet_state_va::GW_STORE`]）；**续链未转录**（事实④原文止于串构造）。
    DefaultGateway,
    /// else 支：选中 realm 解析→"BNET_CONNECT_INIT"→会话生成尾→对话框
    /// push→SUSPEND|=1→尾站（事实④箭头链全序）。
    ConnectInit { realm_index: i32 },
}

/// init 体纯核（事实④：vt+0x148 查询→`FUN_6f2c07c0()+FUN_6f2ebbd0()`→
/// ==-1 门）。
///
/// `gateway_index`＝两体调用的结果值；两支续序见 [`BnInitOutcome`]。
pub fn bn_init_case(gateway_index: i32) -> BnInitOutcome {
    if gateway_index == -1 {
        BnInitOutcome::DefaultGateway
    } else {
        BnInitOutcome::ConnectInit {
            realm_index: gateway_index,
        }
    }
}

/// else 支续链步骤序（事实④箭头链逐字；审计面——站体 VA 对
/// [`bnet_state_va`]）。
pub const INIT_CONNECT_STEPS: [&str; 6] = [
    "realm_resolve(FUN_6f2e9350+FUN_6f2c10a0)",
    "connect_send(FUN_6f2f0470 \"BNET_CONNECT_INIT\")",
    "session_gen(FUN_6f30eda0(this,0)+FUN_6f30e610)",
    "dialog_push(FUN_6f2b3110)",
    "suspend|=1",
    "tail(FUN_6f09c700)",
];

// ─────────────────────────
// case0x1b 状态机（FUN_6f2cc4d0；switch event+0x18）
// ─────────────────────────

/// case0x1b 支路分类（事实④全支路逐支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BnStateMachineCase {
    /// case 1＝gateway 配置（解析+MessageBox+状态写站+三门+尾站）。
    GatewayConfig,
    /// case 0x10＝gateway 对话框（MessageBox+FUN_6f2b2e00+FUN_6f2f1190）。
    GatewayDialog,
    /// case 0xb/0x11/0x13/0x16＝空支。
    Empty,
    /// case 0x14/0x15/0x17＝错误文案构造。
    ErrorText,
    /// default/失败回退族。
    Fallback,
}

/// case0x1b 支路分类纯核（事实④逐支；switch 字段＝event+0x18）。
pub fn bn_state_machine_case(code: u32) -> BnStateMachineCase {
    match code {
        GW_CONFIG_CASE => BnStateMachineCase::GatewayConfig,
        GW_DIALOG_CASE => BnStateMachineCase::GatewayDialog,
        0xb | 0x11 | 0x13 | 0x16 => BnStateMachineCase::Empty,
        0x14 | 0x15 | 0x17 => BnStateMachineCase::ErrorText,
        _ => BnStateMachineCase::Fallback,
    }
}

/// case1 gateway 配置支步骤序（事实④逐站顺序）。
pub const GW_CONFIG_STEPS: [&str; 9] = [
    "connect_download(BNET_CONNECT_DOWNLOAD)",
    "ord_508",
    "ord_590",
    "gw_parse(FUN_6f2e92f0→存 FUN_6f2c07c0()+0x11c/+0x1c)",
    "messagebox(\"Warcraft III\",\"Battle.net Gateways\")",
    "state(+0x5dc=0xb, +0x5d4=0)",
    "triple_gate(FUN_6f2b4370(1/2/8))",
    "tail(FUN_6f2b44f0→+0x5ec+位4)",
    "on_fail: get_str 0x200",
];

/// case1 gateway 配置支状态写回（事实④写站逐字）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GwConfigState {
    /// +0x5dc（=0xb）。
    pub field_5dc: u32,
    /// +0x5d4（=0）。
    pub field_5d4: u32,
    /// +0x5ec（尾站 +位4）。
    pub field_5ec: u32,
}

/// case1 状态写回纯核（事实④：+0x5dc=0xb／+0x5d4=0／尾站 +0x5ec+位4）。
pub fn gw_config_apply(state: &mut GwConfigState) {
    state.field_5dc = GW_STATE_5DC_VALUE;
    state.field_5d4 = 0;
    state.field_5ec |= 1 << GW_TAIL_BIT;
}

/// case0x10 gateway 对话框支步骤序（事实④逐站）。
pub const GW_DIALOG_STEPS: [&str; 3] = [
    "messagebox",
    "fmt_dialog(FUN_6f2b2e00)",
    "gateway_dialog_body(FUN_6f2f1190(param))",
];

/// 错误文案构造支步骤序（事实④：FUN_6f2c1850(0x80) 代+" (%s)"+取串
/// 0x200×2..3+Ordinal_503 拼接；**取串键未取证**——步骤表只录形状）。
pub const ERROR_TEXT_STEPS: [&str; 4] = [
    "alloc(FUN_6f2c1850(0x80))",
    "append \" (%s)\"",
    "get_str 0x200 ×2..3",
    "append(Ordinal_503)",
];

/// 错误文案构造支取串次数界（事实④「×2..3」原文逐字）。
pub const ERROR_TEXT_GETSTR_RANGE: (u32, u32) = (2, 3);

/// default/失败回退族步骤序（事实④逐站；尾=弹窗 (0,0,0,4,1)——
/// 连接失败回退路径定谳）。
pub const FALLBACK_STEPS: [&str; 5] = [
    "get_str 0x200",
    "FUN_6f2b2c80",
    "FUN_6f2b2e00",
    "FUN_6f30d6f0",
    "FUN_6f2b46c0 → popup(FUN_6f29e8f0(0,0,0,4,1))",
];

#[cfg(test)]
mod tests {
    use super::*;

    /// case0x1b 支路分类全表（事实④逐支；空支/错误支/配置支/对话框支/default）。
    #[test]
    fn state_machine_case_table() {
        assert_eq!(bn_state_machine_case(1), BnStateMachineCase::GatewayConfig);
        assert_eq!(
            bn_state_machine_case(0x10),
            BnStateMachineCase::GatewayDialog
        );
        for c in EMPTY_CASES {
            assert_eq!(
                bn_state_machine_case(c),
                BnStateMachineCase::Empty,
                "case {c:#x}"
            );
        }
        for c in ERROR_TEXT_CASES {
            assert_eq!(
                bn_state_machine_case(c),
                BnStateMachineCase::ErrorText,
                "case {c:#x}"
            );
        }
        assert_eq!(bn_state_machine_case(0), BnStateMachineCase::Fallback);
        assert_eq!(bn_state_machine_case(2), BnStateMachineCase::Fallback);
        assert_eq!(bn_state_machine_case(0x19), BnStateMachineCase::Fallback);
    }

    /// init 体两支（==-1 门）＋续链步骤序全录。
    #[test]
    fn init_two_branches() {
        assert_eq!(bn_init_case(-1), BnInitOutcome::DefaultGateway);
        assert_eq!(
            bn_init_case(0),
            BnInitOutcome::ConnectInit { realm_index: 0 }
        );
        assert_eq!(
            bn_init_case(3),
            BnInitOutcome::ConnectInit { realm_index: 3 }
        );
        assert_eq!(INIT_CONNECT_STEPS.len(), 6);
        assert_eq!(
            INIT_CONNECT_STEPS[1],
            "connect_send(FUN_6f2f0470 \"BNET_CONNECT_INIT\")"
        );
        assert_eq!(INIT_CONNECT_STEPS[4], "suspend|=1");
    }

    /// case1 状态写回逐字（+0x5dc=0xb/+0x5d4=0/+0x5ec+位4）＋三门实参。
    #[test]
    fn gw_config_state_writes() {
        let mut st = GwConfigState {
            field_5ec: 0,
            ..Default::default()
        };
        gw_config_apply(&mut st);
        assert_eq!(st.field_5dc, 0xb);
        assert_eq!(st.field_5d4, 0);
        assert_eq!(st.field_5ec, 1 << 4);
        // 位 4 幂等（尾站 |形）。
        gw_config_apply(&mut st);
        assert_eq!(st.field_5ec, 1 << 4);
        assert_eq!(GW_TRIPLE_GATE_ARGS, [1, 2, 8]);
        assert_eq!(GW_CONFIG_STEPS.len(), 9);
    }

    /// 步骤表/串常量逐字（事实④原文串）。
    #[test]
    fn step_tables_and_strings() {
        assert_eq!(DEFAULT_GATEWAY_FMT, "%s.WAR3.battle.net;%s");
        assert_eq!(BNET_CONNECT_INIT, "BNET_CONNECT_INIT");
        assert_eq!(BNET_CONNECT_DOWNLOAD, "BNET_CONNECT_DOWNLOAD");
        assert_eq!(GW_MESSAGEBOX_TITLE, "Warcraft III");
        assert_eq!(GW_MESSAGEBOX_BODY, "Battle.net Gateways");
        assert_eq!(EMPTY_CASES, [0xb, 0x11, 0x13, 0x16]);
        assert_eq!(ERROR_TEXT_CASES, [0x14, 0x15, 0x17]);
        assert_eq!(ERROR_TEXT_ALLOC_SIZE, 0x80);
        assert_eq!(ERROR_TEXT_GETSTR_RANGE, (2, 3));
        assert_eq!(FALLBACK_STEPS.len(), 5);
        assert_eq!(GW_DIALOG_STEPS.len(), 3);
        assert_eq!(ERROR_TEXT_STEPS.len(), 4);
        assert_eq!(STATE_MACHINE_SWITCH_FIELD, 0x18);
    }

    /// BN Main 槽55 面级清单（五钮/面板域/取串尺寸）＋锚常量。
    #[test]
    fn bn_main_slot55_face() {
        assert_eq!(
            BN_MAIN_SLOT55_BUTTONS,
            [
                "TOS",
                "NewAccount",
                "ChangePassword",
                "ChangeEmail",
                "Logon"
            ]
        );
        assert_eq!(BN_MAIN_PANEL_FIELD_RANGE, (0x1f8, 0x260));
        assert_eq!(GET_STR_SIZE, 0x200);
        assert_eq!(INIT_SUSPEND_BIT, 1);
        assert_eq!(bnet_state_va::INIT_BODY, 0x6f2c_8120);
        assert_eq!(bnet_state_va::STATE_MACHINE_BODY, 0x6f2c_c4d0);
        assert_eq!(bnet_state_va::GATEWAY_DIALOG_BODY, 0x6f2f_1190);
        assert_eq!(bnet_state_va::BN_MAIN_SLOT55, 0x6f2b_9d60);
        assert_eq!(bnet_state_va::FALLBACK_CHAIN.len(), 4);
        assert_eq!(bnet_state_va::FALLBACK_POPUP, 0x6f29_e8f0);
        assert_eq!(bnet_state_va::FIELD_168_READSITE, 0x2d0_ff4);
    }
}
