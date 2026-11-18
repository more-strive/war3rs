//! QuickReplay/Confirm 模态创建族与观看最近回放触发链最小模型
//! （`glue::qrmodal`，E-0277 消费刀·事实①）。
//!
//! 证据（evidence/e0277.md 事实①）：
//! - **构造唯一性（零桥双证）**：CQuickReplayDialog vtable 0x6f983a60 全映像
//!   恰一次立即数引用=0x6f2a83a4（构造包装 FUN_6f2a8390 内）；Confirm
//!   0x6f983b78 恰一次=0x6f2a8334（FUN_6f2a8320 内）；两包装 xrefs 唯一＝
//!   builders 0x6f2a33e0/0x6f2a3660；builders 代码 xrefs=空（仅描述符表
//!   0x6fb69040 数据引用）。
//! - **真入场=模态创建体**：FUN_6f2b2600（QuickReplayDialog）：FUN_6f0a66a0
//!   基构→宿主+0x364；布局 FUN_6f0bd750(+0xb4,1)+FUN_6f0a6e70(2)+
//!   FUN_6f0a6e40(0xaa000000)+flags 合并（+0xc&~2|+0x10）→FUN_6f0909c0
//!   按名建 "QuickReplayDialog" 帧→宿主+0x368→锚点 FUN_6f0bd8a0
//!   (4,+0xb4,4,0,0,1)→事件注册对 FUN_6f0ac090(**8**)/FUN_6f0ac0d0(**9**)→
//!   显示 vt+0xd4→尾 FUN_6f0998e0/FUN_6f09dd80。FUN_6f2b2480（Confirm）
//!   同构：帧存 +0x36c，事件对 **0xa/0xb**，另四参文本装配——与 E-0273 刀二
//!   BattleNet PatchDialog（+0x5f4/+0x5f8）同形**模态创建族**。
//! - **触发链**：FUN_6f2b2600 唯一 caller=FUN_6f2da7a0（薄壳 return 1）；
//!   FUN_6f2b2480 唯一 caller=FUN_6f2da7f0＝观看最近回放路：
//!   FUN_6f153f60→Ordinal_503(buf,"Replay\LastReplay.w3g",0x7fffffff)→
//!   FUN_6f30eab0 门（0→FUN_6f18cb00）→FUN_6f30e360/6f283400 双门→
//!   +0x254 名拷+**+0x358/+0x35c/+0x360=1** 域初始化（FUN_6f2c1280/19b0/
//!   16c0 三查询回填）→FUN_6f2b3030→FUN_6f30e860→**版本门 {0x1b,0x17ab}
//!   （build 27/6059）**→过门→FUN_6f2b2480 建确认链（E-0114 MM case8）。
//! - **0x11 哨兵命名空间定谳（无冲突）**：glue 带 imm=17/18 的 C7 字段写
//!   全数 21 站复核消解——**零站为屏枚举目标**；17..23 对话框族不经
//!   SetScreen 入场（SetScreen 六常量∈{1,2,0xc}+14 变量字段构造侧零
//!   imm17/18 写）。
//!
//! 建模边界：宿主类归属（+0x364/+0x368/+0x36c 域）=未决⑥（CMainMenu 对局
//! 后域候选，无 RTTI 直证）——宿主槽位常量承载不归名；FUN_6f2c1280/19b0/
//! 16c0 三查询回填细节=回放元数据域（shape 级）。

/// QuickReplayDialog vtable（全映像恰一次立即数引用 0x6f2a83a4）。
pub const QR_DIALOG_VTABLE: u32 = 0x6f98_3a60;
/// ConfirmDialog vtable（恰一次引用 0x6f2a8334）。
pub const CONFIRM_VTABLE: u32 = 0x6f98_3b78;
/// QuickReplayDialog 模态创建体（FUN_6f2b2600）。
pub const FN_QR_CREATE: u32 = 0x6f2b_2600;
/// Confirm 模态创建体（FUN_6f2b2480）。
pub const FN_CONFIRM_CREATE: u32 = 0x6f2b_2480;
/// QR 唯一 caller 薄壳（FUN_6f2da7a0；`return 1`）。
pub const FN_QR_ENTRY_SHELL: u32 = 0x6f2d_a7a0;
/// 观看最近回放触发链体（FUN_6f2da7f0）。
pub const FN_WATCH_LAST_REPLAY: u32 = 0x6f2d_a7f0;
/// 观看最近回放读档名（Ordinal_503 第 2 参；反斜杠字面）。
pub const LAST_REPLAY_PATH: &str = "Replay\\LastReplay.w3g";
/// 版本门 {game=0x1b, build=0x17ab}（build 27/6059——27 值直录）。
pub const VERSION_GATE: (u32, u32) = (0x1b, 0x17ab);
/// QR 帧名（FUN_6f0909c0 按名建帧实参）。
pub const QR_FRAME_NAME: &str = "QuickReplayDialog";
/// 宿主域槽位：QR 基构对象 +0x364 / QR 帧 +0x368 / Confirm 帧 +0x36c
/// （宿主类归属=未决⑥）。
pub const HOST_SLOT_QR_OBJ: u32 = 0x364;
pub const HOST_SLOT_QR_FRAME: u32 = 0x368;
pub const HOST_SLOT_CONFIRM_FRAME: u32 = 0x36c;
/// QR 事件注册对（FUN_6f0ac090(8)/FUN_6f0ac0d0(9)）。
pub const QR_EVENT_PAIR: (u32, u32) = (8, 9);
/// Confirm 事件注册对（0xa/0xb）。
pub const CONFIRM_EVENT_PAIR: (u32, u32) = (0xa, 0xb);
/// 锚点调用五参（FUN_6f0bd8a0(4,+0xb4,4,0,0,1)——首参 4=锚点数，
/// +0xb4=父帧布局域）。
pub const QR_ANCHOR_ARGS: (u32, u32, u32, u32, u32, u32) = (4, 0xb4, 4, 0, 0, 1);

/// 模态创建族成员（与 BattleNet PatchDialog +0x5f4/+0x5f8 同形族——
/// E-0273 刀二在库；本表=E-0277 新锚两员）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalKind {
    QuickReplayDialog,
    Confirm,
}

impl ModalKind {
    /// 宿主帧槽位（+0x368/+0x36c）。
    pub fn host_frame_slot(self) -> u32 {
        match self {
            ModalKind::QuickReplayDialog => HOST_SLOT_QR_FRAME,
            ModalKind::Confirm => HOST_SLOT_CONFIRM_FRAME,
        }
    }

    /// 事件注册对。
    pub fn event_pair(self) -> (u32, u32) {
        match self {
            ModalKind::QuickReplayDialog => QR_EVENT_PAIR,
            ModalKind::Confirm => CONFIRM_EVENT_PAIR,
        }
    }
}

/// 观看最近回放触发链门集（显式输入：三查询回填与版本对——回放档在场与
/// 版本是环境事实，模型不内建判定；Default=全关（菜单相位无回放档挂接））。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WatchReplayGates {
    /// 回放档可读（Ordinal_503 成功）。
    pub replay_present: bool,
    /// 会话/重放双门（FUN_6f30e360/6f283400）。
    pub session_gates: bool,
    /// 版本对（game, build）——须等于 {0x1b,0x17ab}。
    pub version: (u32, u32),
}

/// 触发链结果（FUN_6f2da7f0 体级序消费端）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatchReplayOutcome {
    /// 回放缺席（FUN_6f30eab0 门 0 支→FUN_6f18cb00）。
    ReplayAbsent,
    /// 双门未过。
    SessionGatesClosed,
    /// 版本门未过（build≠27/6059）。
    VersionMismatch(u32, u32),
    /// 过门→FUN_6f2b2480 建确认链（域初始化 +0x358/+0x35c/+0x360=1 完成）。
    ConfirmChainBuilt,
}

/// 域初始化三槽（+0x358/+0x35c/+0x360=1——FUN_6f2c1280/19b0/16c0 三查询
/// 回填后统一置 1）。
pub const WATCH_DOMAIN_TRIPLE: [u32; 3] = [0x358, 0x35c, 0x360];

/// 观看最近回放触发链（FUN_6f2da7f0）：门序=回放在场→双门→（名拷+域
/// 初始化）→版本门→Confirm 创建。返回终态+执行序。
pub fn watch_last_replay(gates: &WatchReplayGates) -> (WatchReplayOutcome, Vec<String>) {
    let mut steps = vec![
        "FUN_6f153f60".to_string(),
        format!("Ordinal_503({LAST_REPLAY_PATH})"),
    ];
    if !gates.replay_present {
        steps.push("FUN_6f30eab0=0→FUN_6f18cb00".into());
        return (WatchReplayOutcome::ReplayAbsent, steps);
    }
    if !gates.session_gates {
        steps.push("双门 FUN_6f30e360/6f283400 未过".into());
        return (WatchReplayOutcome::SessionGatesClosed, steps);
    }
    steps.push("+0x254 名拷".into());
    steps.push("+0x358/+0x35c/+0x360=1 域初始化".into());
    steps.push("FUN_6f2b3030→FUN_6f30e860".into());
    if gates.version != VERSION_GATE {
        steps.push(format!(
            "版本门 {:#x},{:#x}≠{:#x},{:#x}",
            gates.version.0, gates.version.1, VERSION_GATE.0, VERSION_GATE.1
        ));
        return (
            WatchReplayOutcome::VersionMismatch(gates.version.0, gates.version.1),
            steps,
        );
    }
    steps.push("FUN_6f2b2480 Confirm 建链".into());
    (WatchReplayOutcome::ConfirmChainBuilt, steps)
}

/// 0x11 哨兵命名空间消解结论（E-0277 事实①：21 站复核零屏枚举目标——
/// 17..23 对话框族不经 SetScreen 入场；CEventTimer tag 0x11/0x12 与
/// CBattleNetChatActionMenu 行令牌 {0xe..0x16} 均非屏枚举）。以谓词承载
/// 供 case 分发门复核：**case 号 17/18 不构成 SetScreen 目标**。
pub fn screen_enum_conflicts_with_dialog_namespace(_screen: u32) -> bool {
    // 定谳：零冲突（全站消解）——恒 false 承载结论，调用方引用即注记。
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gates() -> WatchReplayGates {
        WatchReplayGates {
            replay_present: true,
            session_gates: true,
            version: VERSION_GATE,
        }
    }

    /// 触发链四终态+执行序。
    #[test]
    fn watch_replay_gates() {
        let (ok, steps) = watch_last_replay(&gates());
        assert_eq!(ok, WatchReplayOutcome::ConfirmChainBuilt);
        assert_eq!(steps.last().unwrap(), "FUN_6f2b2480 Confirm 建链");

        let mut g = gates();
        g.replay_present = false;
        let (r, s) = watch_last_replay(&g);
        assert_eq!(r, WatchReplayOutcome::ReplayAbsent);
        assert_eq!(s.last().unwrap(), "FUN_6f30eab0=0→FUN_6f18cb00");

        g = gates();
        g.session_gates = false;
        assert_eq!(
            watch_last_replay(&g).0,
            WatchReplayOutcome::SessionGatesClosed
        );

        g = gates();
        g.version = (0x1c, 0x17ab);
        assert_eq!(
            watch_last_replay(&g).0,
            WatchReplayOutcome::VersionMismatch(0x1c, 0x17ab)
        );
    }

    /// 模态族槽位/事件对。
    #[test]
    fn modal_family_anchors() {
        assert_eq!(ModalKind::QuickReplayDialog.host_frame_slot(), 0x368);
        assert_eq!(ModalKind::Confirm.host_frame_slot(), 0x36c);
        assert_eq!(ModalKind::QuickReplayDialog.event_pair(), (8, 9));
        assert_eq!(ModalKind::Confirm.event_pair(), (0xa, 0xb));
        assert_eq!(QR_ANCHOR_ARGS, (4, 0xb4, 4, 0, 0, 1));
        assert_eq!(VERSION_GATE, (0x1b, 0x17ab));
        assert_eq!(LAST_REPLAY_PATH, "Replay\\LastReplay.w3g");
        assert_eq!(WATCH_DOMAIN_TRIPLE, [0x358, 0x35c, 0x360]);
    }

    /// 0x11 命名空间零冲突定谳。
    #[test]
    fn namespace_no_conflict() {
        for screen in [0u32, 2, 8, 17, 18, 23] {
            assert!(!screen_enum_conflicts_with_dialog_namespace(screen));
        }
    }
}
