//! 命令泵→fire 接线运行期（刀D：PUMP_ARMS 68 行+观察者面+PumpMode/GateEnv/CommandPump）。
use super::*;

// ===== 命令泵→fire 接线（刀D，2026-11-13；E-0210 事实②+E-0178 H3+E-0219 定谳② 消费） =====
//
// 分发序（E-0178 H3 定案，E-0210 事实② 扩全）：泵 FUN_6f3086a0（批文法
// E-0219 定谳②：`[发送者键 byte][命令流长 u16 LE][命令流 len 字节]`，键经
// FUN_6f30c590 哈希查出发送者字节——机制未证 e0219 u3）→ 逐命令
// `switch(子码)` → case 体（表2：shim 体内栈构造→读域体→`param_4==0` 门→
// fire 尾；Sync 大对象族=带内 ctor→读域→门→fire→dtor）→ fire 尾（日志带 +
// `[obj+0x15]!=-1` 发送者门 → FUN_6f30ada0）→ 双成员 fire：成员 +0x4 与
// +0x10 各自 `→vt+0x10`（槽4）虚调命令对象，**两成员恒皆调**，返回
// `iVar2!=0 || iVar1!=0`（raw 体级：两调用均求值——E-0178 摘要「||」为
// 返回值语义，非短路）。
//
// 实时门（仅 param_2==0 分支；FUN_6f30e460 体级 raw=job e0210-b-send）：
// 返回 true=弃/false=放（shim `param_4==0` 才 fire）——
// - {0x62,0x68,0x69,0x6a} 恒放；
// - {0x01,0x02,0x06} 仅当 `FUN_6f249330()==0`（[env+0x2a8] 惰门）放；
// - 其余恒弃；
// - 前置支：发送者玩家 `[+0x270]==1 ∧ PLAYER_STATE_OBSERVER==0` → 恒放。
//   `FUN_6f3086a0` 在 0x6f30881e 解析玩家，并于 0x6f30882b 调用实时门。
// 泵内两条强弃带（raw 泵体在档：e0210-a-consume/e0178-d raw；e0210.md
// 事实② 蒸馏未含，差量登记未决）：`env+0x2dd≠-1` → 单位族集
// {0x01,0x10..0x15,0x1d,0x1e} 强弃；`env+0x1c74≠0` → Cheat 带 0x20..=0x32
// 强弃。发送者≥0x0d（玩家域外）恒弃；fire 尾发送者==-1 恒不 fire。
// param_2!=0 分支无实时门（case 0x81/0x82 的 `param_2==1∧发送者==0` 录像
// 捕获带 FUN_6f310b70/0x6f310c70 语义未证沿留）。泵入口门（`param_2!=0 ∨
// DAT_6fbe4238!=0`）与批头探测循环=宿主层，不入本面（未决②关联）。

/// fire 终端（E-0178 H3/E-0210 事实②）：双成员 fire 体
/// （`(*(this+4)→vt+0x10)(obj)`、`(*(this+0x10)→vt+0x10)(obj)` 恒皆调）。
pub const FN_FIRE_TERMINAL: u32 = 0x6f30_ada0;
/// 批头 dword→发送者字节解析（E-0210 事实②：哈希桶记录 +0x36；机制未证
/// e0219 u3——本面以「已解析发送者」为输入）。
pub const FN_SENDER_RESOLVE: u32 = 0x6f30_c590;
/// ParseError 日志体（`"CNetObserver::ParseError (%s)\n"`，E-0178 H3）。
pub const FN_PARSE_ERROR: u32 = 0x6f31_0e40;
/// 玩家域上限（泵 raw：`(byte)发送者 < 0x0d` 门；FUN_6f1c3330 槽表域 0..0xc，
/// E-0109/E-0145 消息码族同锚）。
pub const SENDER_PLAYER_DOMAIN: u8 = 0x0d;
/// 发送者未置位哨兵（fire 尾 `[obj+0x15]!=-1` 玩家门；命令对象 ctor
/// +0x15 初始化为 -1——E-0178 H3 构造体字节定案）。
pub const SENDER_UNSET: u8 = 0xff;
/// 泵内强弃带一（raw 泵体：`env+0x2dd≠-1` 时按下集强弃；业务名未证）。
pub const UNIT_ORDER_SUPPRESS_SET: [u8; 9] = [0x01, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x1d, 0x1e];
/// 泵内强弃带二（raw 泵体：`env+0x1c74≠0` 时 `(子码-0x20)<0x13` 字节域
/// = Cheat 带 0x20..=0x32 强弃；业务名未证）。
pub const CHEAT_SUPPRESS_BAND: std::ops::RangeInclusive<u8> = 0x20..=0x32;

/// 泵 case 分支行（表2 全表：case→shim→类→栈 ctor→读域→fire 尾→dtor）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PumpArm {
    pub subcode: u8,
    /// RTTI 类名（表1/表2 类列）。
    pub class: &'static str,
    /// case 体 VA：64 shim 行=shim 入口；内联 4 行=泵 case 段助体（表2 尾注）。
    pub case_va: u32,
    /// 表2 内联构造 4 分支（0x06/0x81/0x82/0x83——构造+读域+fire 内联于泵体）。
    pub inline_ctor: bool,
    /// Sync 大对象族带内栈 ctor（表2 栈ctor 列；0=无）。
    pub sync_ctor_va: u32,
    /// 读域体（表2 读域列；内联 4 行=0。0x69/0x6a 由 E-0178 H3 补档：
    /// FUN_6f3137f0/0x6f313830 四字段 dword 读——表2 记 "?" 的互补）。
    pub read_body_va: u32,
    /// fire 尾（表2 fire 列；内联 4 行=0）。
    pub fire_tail_va: u32,
    /// dtor（仅 Sync 大对象族 FUN_6f2033xx；0=无）。
    pub dtor_va: u32,
}

/// 表行构造简写（表内专用）。
const fn pa(
    subcode: u8,
    class: &'static str,
    case_va: u32,
    inline_ctor: bool,
    sync_ctor_va: u32,
    read_body_va: u32,
    fire_tail_va: u32,
    dtor_va: u32,
) -> PumpArm {
    PumpArm {
        subcode,
        class,
        case_va,
        inline_ctor,
        sync_ctor_va,
        read_body_va,
        fire_tail_va,
        dtor_va,
    }
}

/// 泵 68 分支全表（表2；64 shim + 4 内联 = 70 码 − SyncString×2 收侧不派发）。
/// 排版=表2 逐行对照单行形态（rustfmt 数组一致性会炸开长行，跳过格式化）。
#[rustfmt::skip]
pub const PUMP_ARMS: [PumpArm; 68] = [
    pa(0x01, "CNetCommandPause", 0x6f2f_a430, false, 0, 0x6f31_36b0, 0x6f2f_cf10, 0),
    pa(0x02, "CNetCommandUnpause", 0x6f2f_c310, false, 0, 0x6f31_3700, 0x6f2f_d890, 0),
    pa(0x03, "CNetCommandGameSpeed", 0x6f2f_a1f0, false, 0, 0x6f31_3680, 0x6f2f_ce50, 0),
    pa(0x04, "CNetCommandGameSpeedIncrement", 0x6f2f_a370, false, 0, 0x6f31_36a0, 0x6f2f_ced0, 0),
    pa(0x05, "CNetCommandGameSpeedDecrement", 0x6f2f_a2b0, false, 0, 0x6f31_3690, 0x6f2f_ce90, 0),
    pa(0x06, "CNetCommandSave", 0x6f31_36c0, true, 0, 0, 0, 0),
    pa(0x07, "CNetCommandSaveDone", 0x6f2f_a9c0, false, 0, 0x6f31_36f0, 0x6f2f_d110, 0),
    pa(0x10, "CNetCommandUnitOrderBasic", 0x6f2f_b960, false, 0, 0x6f31_4070, 0x6f2f_d5d0, 0),
    pa(0x11, "CNetCommandUnitOrderTargetPoint", 0x6f2f_be30, false, 0, 0x6f31_4190, 0x6f2f_d710, 0),
    pa(0x12, "CNetCommandUnitOrderTargetImage", 0x6f2f_bb30, false, 0, 0x6f31_40e0, 0x6f2f_d650, 0),
    pa(0x13, "CNetCommandUnitOrderTargetImage2", 0x6f2f_ba30, false, 0, 0x6f31_40b0, 0x6f2f_d610, 0),
    pa(0x14, "CNetCommandUnitOrderTargetImageFogged", 0x6f2f_bd30, false, 0, 0x6f31_4140, 0x6f2f_d6d0, 0),
    pa(0x15, "CNetCommandUnitOrderTargetImageFogged2", 0x6f2f_bc20, false, 0, 0x6f31_4110, 0x6f2f_d690, 0),
    pa(0x16, "CNetCommandUnitSelectionModify", 0x6f2f_c230, false, 0, 0x6f31_4250, 0x6f2f_d850, 0),
    pa(0x17, "CNetCommandUnitDefineControlGroup", 0x6f2f_b880, false, 0, 0x6f31_4000, 0x6f2f_d590, 0),
    pa(0x18, "CNetCommandUnitSelectControlGroup", 0x6f2f_bfd0, false, 0, 0x6f31_41d0, 0x6f2f_d790, 0),
    pa(0x19, "CNetCommandUnitSelectSubGroup", 0x6f2f_c090, false, 0, 0x6f31_41f0, 0x6f2f_d7d0, 0),
    pa(0x1a, "CNetCommandUnitRefreshSubGroup", 0x6f2f_bf10, false, 0, 0x6f31_41c0, 0x6f2f_d750, 0),
    pa(0x1b, "CNetCommandUnitSelectionEvent", 0x6f2f_c160, false, 0, 0x6f31_4220, 0x6f2f_d810, 0),
    pa(0x1c, "CNetCommandSelectableSelectionModify", 0x6f2f_aa80, false, 0, 0x6f31_3fa0, 0x6f2f_d150, 0),
    pa(0x1d, "CNetCommandReviveCancel", 0x6f2f_a8f0, false, 0, 0x6f31_3f80, 0x6f2f_d090, 0),
    pa(0x1e, "CNetCommandTrainCancel", 0x6f2f_b6f0, false, 0, 0x6f31_3fd0, 0x6f2f_d510, 0),
    pa(0x20, "CNetCommandCheatCooldown", 0x6f2f_91e0, false, 0, 0x6f31_47c0, 0x6f2f_c910, 0),
    pa(0x21, "CNetCommandCheatCritter", 0x6f2f_92a0, false, 0, 0x6f31_47d0, 0x6f2f_c950, 0),
    pa(0x22, "CNetCommandCheatDefeat", 0x6f2f_9370, false, 0, 0x6f31_47f0, 0x6f2f_c990, 0),
    pa(0x23, "CNetCommandCheatFastBuild", 0x6f2f_9430, false, 0, 0x6f31_4800, 0x6f2f_c9d0, 0),
    pa(0x24, "CNetCommandCheatFastDeath", 0x6f2f_94f0, false, 0, 0x6f31_4810, 0x6f2f_ca10, 0),
    pa(0x25, "CNetCommandCheatFood", 0x6f2f_95b0, false, 0, 0x6f31_4820, 0x6f2f_ca50, 0),
    pa(0x26, "CNetCommandCheatGod", 0x6f2f_9670, false, 0, 0x6f31_4830, 0x6f2f_ca90, 0),
    pa(0x27, "CNetCommandCheatGold", 0x6f2f_9730, false, 0, 0x6f31_4840, 0x6f2f_cad0, 0),
    pa(0x28, "CNetCommandCheatLumber", 0x6f2f_97f0, false, 0, 0x6f31_4860, 0x6f2f_cb10, 0),
    pa(0x29, "CNetCommandCheatMana", 0x6f2f_98b0, false, 0, 0x6f31_4880, 0x6f2f_cb50, 0),
    pa(0x2a, "CNetCommandCheatNoDefeat", 0x6f2f_9970, false, 0, 0x6f31_4890, 0x6f2f_cb90, 0),
    pa(0x2b, "CNetCommandCheatNoVictory", 0x6f2f_9a30, false, 0, 0x6f31_48a0, 0x6f2f_cbd0, 0),
    pa(0x2c, "CNetCommandCheatResearch", 0x6f2f_9af0, false, 0, 0x6f31_48d0, 0x6f2f_cc10, 0),
    pa(0x2d, "CNetCommandCheatResources", 0x6f2f_9bb0, false, 0, 0x6f31_48e0, 0x6f2f_cc50, 0),
    pa(0x2e, "CNetCommandCheatSetTOD", 0x6f2f_9c70, false, 0, 0x6f31_4900, 0x6f2f_cc90, 0),
    pa(0x2f, "CNetCommandCheatShowMap", 0x6f2f_9d30, false, 0, 0x6f31_4910, 0x6f2f_ccd0, 0),
    pa(0x30, "CNetCommandCheatTechTree", 0x6f2f_9df0, false, 0, 0x6f31_4920, 0x6f2f_cd10, 0),
    pa(0x31, "CNetCommandCheatUpgrade", 0x6f2f_9eb0, false, 0, 0x6f31_4930, 0x6f2f_cd50, 0),
    pa(0x32, "CNetCommandCheatVictory", 0x6f2f_9f70, false, 0, 0x6f31_4940, 0x6f2f_cd90, 0),
    pa(0x50, "CNetCommandTeamChangeAlliance", 0x6f2f_b3c0, false, 0, 0x6f31_4b00, 0x6f2f_d410, 0),
    pa(0x51, "CNetCommandTeamTradeResources", 0x6f2f_b480, false, 0, 0x6f31_4b20, 0x6f2f_d450, 0),
    pa(0x60, "CNetCommandPlayerChatMatch", 0x6f2f_a4f0, false, 0, 0x6f31_3870, 0x6f2f_cf50, 0),
    pa(0x61, "CNetCommandPlayerEndCinematic", 0x6f2f_a5e0, false, 0, 0x6f31_38b0, 0x6f2f_cf90, 0),
    pa(0x62, "CNetCommandResumeTriggerExec", 0x6f2f_a820, false, 0, 0x6f31_38c0, 0x6f2f_d050, 0),
    pa(0x63, "CNetCommandTriggerSyncReady", 0x6f2f_b7b0, false, 0, 0x6f31_3b10, 0x6f2f_d550, 0),
    pa(0x64, "CNetCommandTrackableHit", 0x6f2f_b550, false, 0, 0x6f31_3ad0, 0x6f2f_d490, 0),
    pa(0x65, "CNetCommandTrackableTrack", 0x6f2f_b620, false, 0, 0x6f31_3af0, 0x6f2f_d4d0, 0),
    pa(0x66, "CNetCommandShowSkill", 0x6f2f_ab50, false, 0, 0x6f31_38f0, 0x6f2f_d190, 0),
    pa(0x67, "CNetCommandShowSubmenu", 0x6f2f_ac10, false, 0, 0x6f31_3900, 0x6f2f_d1d0, 0),
    pa(0x68, "CNetCommandAllyPing", 0x6f2f_9050, false, 0, 0x6f31_37b0, 0x6f2f_c890, 0),
    pa(0x69, "CNetCommandDialogButtonClick", 0x6f2f_a030, false, 0, 0x6f31_37f0, 0x6f2f_cdd0, 0),
    pa(0x6a, "CNetCommandDialogClick", 0x6f2f_a110, false, 0, 0x6f31_3830, 0x6f2f_ce10, 0),
    pa(0x6b, "CNetCommandSyncStoreInteger", 0x6f2f_b150, false, 0x6f25_0180, 0x6f31_39f0, 0x6f2f_d350, 0x6f20_33f0),
    pa(0x6c, "CNetCommandSyncStoreReal", 0x6f2f_b210, false, 0x6f25_01f0, 0x6f31_3a10, 0x6f2f_d390, 0x6f20_3480),
    pa(0x6d, "CNetCommandSyncStoreBoolean", 0x6f2f_b090, false, 0x6f25_0110, 0x6f31_39d0, 0x6f2f_d310, 0x6f20_3360),
    pa(0x6e, "CNetCommandSyncStoreUnit", 0x6f2f_b2d0, false, 0x6f25_0330, 0x6f31_3a90, 0x6f2f_d3d0, 0x6f20_35a0),
    pa(0x70, "CNetCommandSyncClearInteger", 0x6f2f_adc0, false, 0, 0x6f31_3990, 0x6f2f_d250, 0),
    pa(0x71, "CNetCommandSyncClearReal", 0x6f2f_aeb0, false, 0, 0x6f31_39a0, 0x6f2f_d290, 0),
    pa(0x72, "CNetCommandSyncClearBoolean", 0x6f2f_acd0, false, 0, 0x6f31_3980, 0x6f2f_d210, 0),
    pa(0x73, "CNetCommandSyncClearUnit", 0x6f2f_afa0, false, 0, 0x6f31_39c0, 0x6f2f_d2d0, 0),
    pa(0x75, "CNetCommandArrowKey", 0x6f2f_9120, false, 0, 0x6f31_37e0, 0x6f2f_c8d0, 0),
    pa(0x81, "CNetCommandReplayDataUncompressed", 0x6f31_4c70, true, 0, 0, 0, 0),
    pa(0x82, "CNetCommandReplayDataCompressed", 0x6f31_4c50, true, 0, 0, 0, 0),
    pa(0x83, "CNetCommandReplayDataDone", 0x6f31_4c60, true, 0, 0, 0, 0),
    pa(0x84, "CNetCommandReplayViewSpeedIncrement", 0x6f2f_a760, false, 0, 0x6f31_4c90, 0x6f2f_d010, 0),
    pa(0x85, "CNetCommandReplayViewSpeedDecrement", 0x6f2f_a6a0, false, 0, 0x6f31_4c80, 0x6f2f_cfd0, 0),
];

/// 按子码查泵分支行（缺席子码=None——switch default 退整包语义）。
pub fn pump_arm(sub: u8) -> Option<&'static PumpArm> {
    PUMP_ARMS.iter().find(|arm| arm.subcode == sub)
}

/// 按子码查命令名（COMMANDS 表查询；缺席子码=None）。
pub fn command_name(sub: u8) -> Option<&'static str> {
    COMMANDS.iter().find(|(s, _)| *s == sub).map(|(_, n)| *n)
}

// ---- 观察者面（FUN_6f30ada0 双成员 fire 的产品侧） ----

/// fire 进观察者的命令对象产品面（命令对象布局的值域投影：
/// 子码/+0x08 命令码/+0x15 发送者/读域值——对象偏移面见 [`obj_layout`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct CommandDispatch {
    pub subcode: u8,
    pub name: &'static str,
    /// 命令码 dword（`0x000a0000|子码`）。
    pub code: u32,
    /// 发送者字节（批头解析出的记录发送者）。
    pub sender: u8,
    /// 读域值（[`payload`] 序解码）。
    pub values: Vec<WireValue>,
}

/// 网络命令观察者（FUN_6f30ada0 成员 `→vt+0x10`（槽4）虚调的产品面——
/// CAgent 槽5 fire 公共入口 FUN_6f056300 家族同机制，E-0178/E-0102）。
/// 返回值=handled 位（FUN_6f30ada0 返回 `iVar2||iVar1` 的成员贡献）。
pub trait NetCommandObserver {
    fn on_net_command(&mut self, cmd: &CommandDispatch) -> bool;
}

/// 观察者成员位（FUN_6f30ada0 的 +0x4/+0x10 两成员）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObserverSlot {
    /// 成员一（this+0x4）。
    MemberA,
    /// 成员二（this+0x10）。
    MemberB,
}

/// 观察者对（FUN_6f30ada0 的双成员宿主；两成员**恒皆调**、无短路——
/// raw 体级两调用均求值，返回或）。成员缺位=产品侧未注册（引擎成员恒在），
/// 该成员按未处理（false）计。
#[derive(Default)]
pub struct ObserverPair {
    member_a: Option<Box<dyn NetCommandObserver>>,
    member_b: Option<Box<dyn NetCommandObserver>>,
}

impl ObserverPair {
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册成员（顶替旧者并返回）。
    pub fn subscribe(
        &mut self,
        slot: ObserverSlot,
        observer: Box<dyn NetCommandObserver>,
    ) -> Option<Box<dyn NetCommandObserver>> {
        let cell = match slot {
            ObserverSlot::MemberA => &mut self.member_a,
            ObserverSlot::MemberB => &mut self.member_b,
        };
        cell.replace(observer)
    }

    pub fn is_subscribed(&self, slot: ObserverSlot) -> bool {
        match slot {
            ObserverSlot::MemberA => self.member_a.is_some(),
            ObserverSlot::MemberB => self.member_b.is_some(),
        }
    }

    /// 双成员 fire（FUN_6f30ada0 体级语义：A 先 B 后恒皆调，返回 `B||A`）。
    pub fn fire(&mut self, cmd: &CommandDispatch) -> bool {
        let a = self
            .member_a
            .as_mut()
            .map(|o| o.on_net_command(cmd))
            .unwrap_or(false);
        let b = self
            .member_b
            .as_mut()
            .map(|o| o.on_net_command(cmd))
            .unwrap_or(false);
        b || a
    }
}

/// 共享句柄观察者（产品侧注册形态：同一观察者多处持柄——引擎无此面，纯 API）。
pub struct SharedObserver<T: NetCommandObserver + ?Sized>(pub std::rc::Rc<std::cell::RefCell<T>>);

impl<T: NetCommandObserver> NetCommandObserver for SharedObserver<T> {
    fn on_net_command(&mut self, cmd: &CommandDispatch) -> bool {
        self.0.borrow_mut().on_net_command(cmd)
    }
}

// ---- 泵运行期模型 ----

/// 泵模式（FUN_6f3086a0 param_2 契约）。E-0210 刀G 定谳②（未决② 收口）：
/// param_2=**玩家槽位透传**（FUN_6f310c80(store,slot,mode)→FUN_6f3086a0
/// (param_1,param_2)，实参二源 {0, env+0x610 本机槽}，无第三源）——原
/// 「三模式（0=门控/1=录像捕获/其他=全通）」重定性为**按槽行为**：槽 0=
/// 门控带、非零槽=全通（槽 1 的 case 0x81/0x82 录像捕获带为正向捕获支，
/// 见 [`replay_capture_band`]）。兼容映射：[`PumpMode::Gated`]=槽 0、
/// [`PumpMode::PassThrough`]=非零槽（槽值未承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PumpMode {
    /// param_2==0（槽 0）：实时门控（FUN_6f30e460 + 泵内强弃带 + 玩家域门）。
    /// ≡ [`PumpMode::Slot`]`(0)`。
    Gated,
    /// param_2!=0（非零槽，槽值未承载）：无实时门（槽 1 的 0x81/0x82 录像
    /// 捕获带语义见 [`replay_capture_band`] 静态契约）。
    PassThrough,
    /// 玩家槽位透传形态（E-0210 刀G 追加）：`Slot(0)`≡Gated、`Slot(n≠0)`
    /// ≡PassThrough——[`CommandPump::admit`] 判序不变，按槽值归并两带。
    Slot(u8),
}

/// 门输入（泵环境槽的产品面；各槽业务名未证，按 raw 偏移登记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GateEnv {
    /// `[env+0x2a8]==0`（FUN_6f249330 纯 getter）——{0x01,0x02,0x06} 惰门
    /// 输入。E-0210 刀G 定谳⑤（未决⑤ 收窄）：0x2a8=**封锁许可位**——非零
    /// =封锁 Pause/Unpause/Save 发射（泵门 FUN_6f30e460 case1/2/6 惰门+
    /// 发送门 FUN_6f251820）与聊天/装载/菜单许可（11 消费站形状定性）；
    /// 写站未定位沿留（直接 [env+0x2a8] 写不经 getter 带），业务名不猜。
    /// 字段名 idle=刀D 历史名保留（true ⟺ [env+0x2a8]==0）。
    pub idle: bool,
    /// e460 前置全放行的显式读数。正式对局按当前发送者另供玩家状态。
    pub admit_all: bool,
    /// `env+0x2dd != -1` → 单位族强弃带（业务名未证）。
    pub unit_order_block: bool,
    /// `env+0x1c74 != 0` → Cheat 带强弃（业务名未证）。
    pub cheat_block: bool,
}

/// 门抑制原因（结果分类：对象构造+读域已完成，未 fire）。
/// `PartialOrd/Ord`=抑制计数表（BTreeMap 键，回放结算摘要）排序用——
/// 序=变体声明序，非引擎域语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SuppressReason {
    /// 实时门丢弃（FUN_6f30e460 不放行——其余子码全部丢弃）。
    RealtimeGate,
    /// 发送者≥0x0d（玩家域外，泵 raw sender 门）。
    SenderDomain,
    /// 发送者==-1（fire 尾玩家门 `[obj+0x15]!=-1`）。
    SenderUnset,
    /// 单位族强弃带（env+0x2dd）。
    UnitOrderBand,
    /// Cheat 带强弃（env+0x1c74）。
    CheatBand,
}

/// 单命令分发事件。
#[derive(Debug, Clone, PartialEq)]
pub enum DispatchEvent {
    /// fire 进观察者对（双成员 fire 已执行）。
    Fired(CommandDispatch),
    /// 门抑制：构造+读域完成，未 fire（param_4!=0）。
    Suppressed {
        subcode: u8,
        name: &'static str,
        reason: SuppressReason,
    },
}

/// 泵错误（流/解码层包装；前缀已派发差异沿留——引擎 ParseError 前缀已
/// fire，本面沿刀9 解析面整错返回）。
#[derive(Debug, Clone, PartialEq)]
pub enum PumpError {
    Stream(StreamError),
    /// 解码层（解析面保证定长精确，正常不可达——防御面）。
    Decode(WireError),
}

/// 一次记录的分发结果。
#[derive(Debug, Clone, PartialEq)]
pub struct PumpOutcome {
    /// 逐命令事件（流序）。
    pub events: Vec<DispatchEvent>,
    /// 终止原因（刀9 [`StreamStop`] 透传：Exhausted/DefaultExit=缺席退整包）。
    pub stop: StreamStop,
}

/// 命令泵（FUN_6f3086a0 单记录处理的产品侧：批文法输入为已解析发送者+
/// 命令流；批头哈希机制〔FUN_6f30c590〕未证不入）。
pub struct CommandPump {
    mode: PumpMode,
    env: GateEnv,
    observers: ObserverPair,
}

impl CommandPump {
    pub fn new(mode: PumpMode) -> Self {
        CommandPump {
            mode,
            env: GateEnv::default(),
            observers: ObserverPair::new(),
        }
    }

    pub fn mode(&self) -> PumpMode {
        self.mode
    }

    /// 带门输入构造（builder 形态）。
    pub fn with_gate_env(mut self, env: GateEnv) -> Self {
        self.env = env;
        self
    }

    pub fn gate_env(&self) -> &GateEnv {
        &self.env
    }

    /// 槽位带切换（E-0210 刀G param_2=槽位透传：槽 0=门控带、非零槽=全通；
    /// 调用方=记录链步进按记录槽位设置——FUN_6f310c80(store,slot,mode)→
    /// FUN_6f3086a0(param_1,slot) 每调用实参）。
    pub fn set_slot_band(&mut self, slot: u8) {
        self.mode = PumpMode::Slot(slot);
    }

    pub fn set_gate_env(&mut self, env: GateEnv) {
        self.env = env;
    }

    pub fn observers_mut(&mut self) -> &mut ObserverPair {
        &mut self.observers
    }

    /// 门判定（纯谓词）：Ok(())=放行（fire），Err=抑制原因。
    /// 判序沿泵 raw：发送者门 → e460（含 admit_all 前置）→ 单位族带 →
    /// Cheat 带；非零槽（PassThrough/Slot(n≠0)，E-0210 刀G param_2!=0 分支
    /// 无实时门）仅发送者==-1 门（fire 尾）。槽 1 的 0x81/0x82 录像捕获带
    /// 为正向捕获支（非抑制），不入本判定（[`replay_capture_band`]）。
    pub fn admit(&self, sub: u8, sender: u8) -> Result<(), SuppressReason> {
        self.admit_with_player_state(sub, sender, false)
    }

    fn admit_with_player_state(
        &self,
        sub: u8,
        sender: u8,
        active_player: bool,
    ) -> Result<(), SuppressReason> {
        if sender == SENDER_UNSET {
            return Err(SuppressReason::SenderUnset);
        }
        if !self.mode.is_gated_band() {
            return Ok(());
        }
        if sender >= SENDER_PLAYER_DOMAIN {
            return Err(SuppressReason::SenderDomain);
        }
        let e460_admit = self.env.admit_all
            || active_player
            || match realtime_admit(sub) {
                Some(RealtimeAdmit::Always) => true,
                Some(RealtimeAdmit::WhenIdle) => self.env.idle,
                None => false,
            };
        if !e460_admit {
            return Err(SuppressReason::RealtimeGate);
        }
        if self.env.unit_order_block && UNIT_ORDER_SUPPRESS_SET.contains(&sub) {
            return Err(SuppressReason::UnitOrderBand);
        }
        if self.env.cheat_block && CHEAT_SUPPRESS_BAND.contains(&sub) {
            return Err(SuppressReason::CheatBand);
        }
        Ok(())
    }

    /// 泵一条记录：`sender`=批头解析出的发送者字节；`len`=记录头
    /// `>>8&0xffff` 的 16 位命令流长；`data`=命令流（`len` 字节起）。
    /// len==0 不入循环（引擎 local_95c 门=整记录跳过，非错误——刀9
    /// 解析面 EmptyRecord 为流层契约，泵层按引擎语义回为空结果）。
    pub fn pump_record(
        &mut self,
        sender: u8,
        len: u16,
        data: &[u8],
    ) -> Result<PumpOutcome, PumpError> {
        self.pump_record_with_player_state(sender, len, data, false)
    }

    pub(super) fn pump_record_with_player_state(
        &mut self,
        sender: u8,
        len: u16,
        data: &[u8],
        active_player: bool,
    ) -> Result<PumpOutcome, PumpError> {
        if len == 0 {
            return Ok(PumpOutcome {
                events: Vec::new(),
                stop: StreamStop::Exhausted,
            });
        }
        let (cmds, stop) = parse_command_stream(len, data).map_err(PumpError::Stream)?;
        let mut events = Vec::with_capacity(cmds.len());
        for cmd in cmds {
            let values = decode_payload(cmd.subcode, &cmd.payload).map_err(PumpError::Decode)?;
            let name = command_name(cmd.subcode).expect("非缺席子码必有命令名（case 表互补性）");
            match self.admit_with_player_state(cmd.subcode, sender, active_player) {
                Ok(()) => {
                    let dispatch = CommandDispatch {
                        subcode: cmd.subcode,
                        name,
                        code: code(cmd.subcode),
                        sender,
                        values,
                    };
                    self.observers.fire(&dispatch);
                    events.push(DispatchEvent::Fired(dispatch));
                }
                Err(reason) => events.push(DispatchEvent::Suppressed {
                    subcode: cmd.subcode,
                    name,
                    reason,
                }),
            }
        }
        Ok(PumpOutcome { events, stop })
    }
}
