//! 队伍颜色菜单（CTeamColorMenu）接口契约与结算屏↔面板开合链。
//!
//! 证据：E-0163 事实②③④（95 槽六分组定性/键盘门 `FUN_6f0be360(1)` 位掩码
//! 全含谓词〔`((this+0x1d4)&p)==p`，TeamColorMenu 槽3=键盘激活门测状态字
//! bit0〕/Hilighted 装载表 `0x6f95cbc0` 两记录对+槽63 do-while+`FUN_6f18e490`
//! intern 登记体）+ E-0195 事实①②③（步进器三体/`0x6f95cbf0` 独立 vtable
//! COL 链/槽65=`0x65` Disabled 皮肤态）+ E-0194 事实①②（SS case0xe 触发源
//! =ScoreScreenTeamColorButton/拆除族四内层+`TEAM_COLOR_CURRENT_VA` 当前
//! 面板全局）+ E-0102（[21] TeamColorMenu direct 5 注册对走 `0x4009006b`
//! 通道——[`super::events`] 单一事实源）+ E-0126（SS case0xe 表行/95 槽族
//! vtable 定位）。
//!
//! 证据契约：
//! - 输入：面板对象指针（`DAT_6fbe61ec` 域）、玩家数（SS `this+0x184`）、
//!   键盘门状态字（`this+0x1d4`）；
//! - 前置：面板由结算屏 case0xe 触发源进入（ScoreScreenTeamColorButton
//!   点击——E-0194 事实①归因 E-0163 面；**打开侧切换器调用点未录**，本模块
//!   以 [`TeamColorPanel::switch_to`] 原语承载切换器已证语义，不虚构调用方）；
//! - 预期：开合链只产出「门/切换/清理/拆除」结构结论；皮肤登记表与接口
//!   分组为静态契约；不渲染、不推进世界。
//!
//! 不重复：vtable 主/次表行在 [`super::vtables`]（CTeamColorMenu/
//! CTeamColorItem）；SS 触发源常量在 [`super::cases`]（
//! `SS_TEAM_COLOR_BUTTON` 族——测试跨模块断言钉同源）；行帧数组/行距
//! `0.013125f` 在 [`super::ctrlrt`]（E-0169 勘误口径）。
//!
//! **沿留（E-0195）**：行距 float 常数业务名（归 TeamColorMenu.fdf 语料
//! 对拍）；`0x6f95cba0` 八 dword `[1,2,2,5,8,6,7,8]` 归属（行组索引域）。
//! 运行期选择/命中/数据面行为不实现。

/// 活档锚常量（E-0163②③/E-0195①②/E-0194①②/E-0215①）。
pub mod targets {
    /// 对象 vtable（95 槽；[`super::vtables`] [21] 行同源）。
    pub const VT_VA: u32 = 0x6f97_989c;
    /// 构造簇体域（E-0215 事实①：TeamColorMenu ctor `[0x6f289070,+44)`）。
    pub const CTOR_BODY_VA: u32 = 0x6f28_9070;
    pub const CTOR_BODY_LEN: u32 = 44;
    /// 键盘门谓词体（位掩码全含 `((this+0x1d4)&p)==p`；与可见性传播体
    /// `FUN_6f0be380` 成对：读谓词/写传播——E-0163 事实②）。
    pub const KEYBOARD_GATE_VA: u32 = 0x6f0b_e360;
    /// 键盘门状态字偏移（槽3 激活门测 bit0）。
    pub const STATE_WORD_OFF: u32 = 0x1d4;
    /// 槽63=Hilighted 装载表 do-while 体（i*8 步进、NULL 名指针终止）。
    pub const SKIN_TABLE_LOADER_VA: u32 = 0x6f0b_f210;
    /// 皮肤名→值 intern 登记体（Ordinal_590 取键→GetOrAdd→node[6]=值；
    /// 0x6f18 带，与 E-0149 五孪生 GetOrAdd 同构异带）。
    pub const SKIN_INTERN_VA: u32 = 0x6f18_e490;
    /// 槽65 体（`0x2616` 资源号=`0x65` Disabled 皮肤态 101——E-0195 事实③）。
    pub const SLOT65_VA: u32 = 0x6f0b_e850;
    pub const SLOT65_SKIN_STATE: u32 = 0x65;
    /// 槽68=置位器（`this+0x210=1` 返 1）。
    pub const SLOT68_SETTER_VA: u32 = 0x6f29_8740;
    pub const SLOT68_FIELD_OFF: u32 = 0x210;
    /// 槽73=空桩（return 1）。
    pub const SLOT73_STUB_VA: u32 = 0x6f29_19a0;
    /// 槽76=单字段写 `this+0x218`。
    pub const SLOT76_VA: u32 = 0x6f28_ec50;
    pub const SLOT76_FIELD_OFF: u32 = 0x218;
    /// 槽77=四参组写 `this+0x200/0x204/0x208/0x20c`。
    pub const SLOT77_VA: u32 = 0x6f29_c7e0;
    /// 槽78=单字段写 `this+0x230`。
    pub const SLOT78_VA: u32 = 0x6f29_c840;
    pub const SLOT78_FIELD_OFF: u32 = 0x230;

    /// 步进器查找核（676B；Ordinal_590→桶链走查→比名，E-0195 事实①）。
    pub const STEPPER_FIND_VA: u32 = 0x6f0a_01d0;
    /// 步进器空再造核（683B；stpl.h 释放旧+intern，E-0149 同构）。
    pub const STEPPER_REBUILD_VA: u32 = 0x6f09_ff60;
    /// 步进器 GetOrAdd 编排核（1021B）。
    pub const STEPPER_GETORADD_VA: u32 = 0x6f09_fa70;
    /// 宿主回调双调薄壳（179B；刀W 定案=回调注册三步体）。
    pub const HOST_CALLBACK_THIN_VA: u32 = 0x6f0c_c610;
    /// `0x6f95cbf0` 相邻独立 vtable（COL 回链 `0x6fa6fe08`；槽族含
    /// AddObserver `0x6f056af0`/fire 纯虚 `0x6f056300`——E-0195 事实②）。
    pub const ADJACENT_VTABLE_VA: u32 = 0x6f95_cbf0;
    pub const ADJACENT_COL_VA: u32 = 0x6fa6_fe08;
    /// `0x6f95cba0` 八 dword（`[1,2,2,5,8,6,7,8]`；行组索引域，归属沿留）。
    pub const EIGHT_DWORD_VA: u32 = 0x6f95_cba0;
    pub const EIGHT_DWORD_VALUES: [u32; 8] = [1, 2, 2, 5, 8, 6, 7, 8];

    // ── 结算屏↔面板开合链（E-0194 事实①②）──
    /// 当前面板对象全局（空谓词与切换器共用）。
    pub const PANEL_CURRENT_GLOBAL_VA: u32 = 0x6fbe_61ec;
    /// 当前面板空谓词（66B：`return DAT_6fbe61ec == 0`）。
    pub const PANEL_EMPTY_PRED_VA: u32 = 0x6f33_e1b0;
    /// 当前对象切换器（188B：`in_ECX != 当前` → 写全局+刷新对）。
    pub const PANEL_SWITCHER_VA: u32 = 0x6f31_f1d0;
    /// 切换后刷新对（A/B；切换器体内连调）。
    pub const SWITCH_REFRESH_A_VA: u32 = 0x6f33_50c0;
    pub const SWITCH_REFRESH_B_VA: u32 = 0x6f3c_0880;
    /// 逐玩家清理体（297B：`this+0x20c` 表逐项虚调 `vt+0xf4`）。
    pub const PANEL_PLAYER_CLEAN_VA: u32 = 0x6f2e_13b0;
    /// 逐玩家清理内层首调。
    pub const PLAYER_CLEAN_INNER_VA: u32 = 0x6f2c_1740;
    /// 玩家行表偏移（`+0x20c` 表/`vt+0xf4` 虚调位/调用方 `+0x184` 玩家数）。
    pub const PLAYER_TABLE_OFF: u32 = 0x20c;
    pub const PLAYER_TABLE_VT_SLOT: u32 = 0xf4;
    /// 拆除主（964B：空谓词门+三位清+版本化名解析对+尾体）。
    pub const PANEL_TEARDOWN_MAIN_VA: u32 = 0x6f2e_9e70;
    /// 拆除主三位清体（`FUN_6f0be5a0(1, 0/1/2)`）。
    pub const TEARDOWN_BITCLEAR_VA: u32 = 0x6f0b_e5a0;
    /// 版本化名解析体（拆除主内解析对）。
    pub const TEARDOWN_RESOLVE_VA: u32 = 0x6f32_4ad0;
    /// 拆除主尾体。
    pub const TEARDOWN_TAIL_VA: u32 = 0x6f0a_62a0;
    /// SS case0xe 体（FUN_6f2ef090：四内层调用序；[`super::cases::FN_SS_TEARDOWN`]
    /// 单一事实源）。
    pub const PANEL_CASE_BODY_VA: u32 = 0x6f2e_f090;
}

/// 皮肤状态名→值登记表（E-0163 事实③：表头 `0x6f95cbc0` 起 8B 记录对
/// `{名指针, 值}`，NULL 名指针终止；装载=槽63 do-while→`FUN_6f18e490`
/// intern 进 0x6f18 带名→值注册表）。
pub const SKIN_REGISTRY: [(&str, u32, u32); 2] = [
    // (名, 登记值, 名串 VA)
    ("Hilighted", 0x64, 0x6f95_cbd8),
    ("Disabled", 0x65, 0x6f95_cbe4),
];

/// 皮肤登记表头 VA（xref `0x6f95cbc4` 全库唯一=槽63 体内——矩阵行 58 的
/// `0x6f95cbc4` 即首记录名指针位，表头在前 4 字节）。
pub const SKIN_TABLE_VA: u32 = 0x6f95_cbc0;

/// 接口六分组定性（E-0070 事实③④/E-0163 事实②；95 槽覆写 26+扩展 38 位
/// 全谱在档——本表只承载分组槽号，逐槽体不复制）。
pub mod interface {
    /// 选择面。
    pub const SELECTION_SLOTS: [usize; 4] = [82, 83, 93, 92];
    /// 命中面（`69·70` 对）。
    pub const HIT_SLOTS: [usize; 3] = [84, 69, 70];
    /// 布局面（行距 float 族；常数业务名沿留）。
    pub const LAYOUT_SLOTS: [usize; 2] = [71, 72];
    /// 数据面（`+0x200..0x234` 字段组：槽77 四参组/槽76 `0x218`/槽78 `0x230`）。
    pub const DATA_SLOTS: [usize; 6] = [85, 86, 87, 88, 89, 90];
    pub const DATA_SLOTS_EXT: [usize; 7] = [75, 76, 77, 78, 79, 80, 81];
    /// 事件面（3=键盘门〔`FUN_6f0be360(1)`〕；余为通知/传播族）。
    pub const EVENT_SLOTS: [usize; 10] = [3, 14, 15, 19, 21, 34, 35, 38, 42, 66];
    /// 数据面字段组偏移（槽77 四参组 `0x200..0x20c`）。
    pub const DATA_FIELD_GROUP: [u32; 4] = [0x200, 0x204, 0x208, 0x20c];
}

/// 面板开合链运行期事件（断言面；全序逐边承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelEvent {
    /// 空谓词门（`FUN_6f33e1b0` 返回值；true=当前无面板）。
    EmptyGate(bool),
    /// 切换器写（旧值→新值；相等零效果按体形如实）。
    Switched { from: Option<u32>, to: Option<u32> },
    /// 切换后刷新对（`FUN_6f3350c0`+`FUN_6f3c0880`）。
    RefreshPair,
    /// 逐玩家清理（`+0x20c` 表逐项 `vt+0xf4` 虚调）。
    PlayerCleaned { index: u32 },
    /// 拆除主三位清（`FUN_6f0be5a0(1, 0/1/2)`）。
    TeardownBitsCleared,
    /// 版本化名解析对+尾体（`FUN_6f324ad0`+`FUN_6f0a62a0`）。
    TeardownResolvePair,
    /// SS case0xe 路由（触发源=ScoreScreenTeamColorButton；
    /// 关闭族内层序入口）。
    CaseRoutedFromScoreScreen,
}

/// 结算屏侧 TeamColor 面板链最小模型（全局 `DAT_6fbe61ec` 承载）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TeamColorPanel {
    /// 当前面板对象（None=`DAT_6fbe61ec==0` 空态）。
    pub current: Option<u32>,
    /// 审计日志。
    pub log: Vec<PanelEvent>,
}

impl TeamColorPanel {
    pub fn new() -> Self {
        Self::default()
    }

    /// 空谓词（`FUN_6f33e1b0`：`return DAT_6fbe61ec == 0`；纯查询，不落日志
    /// ——门事件由调用侧承载）。
    pub fn is_empty(&self) -> bool {
        self.current.is_none()
    }

    /// 空谓词门事件形（读数+落档一体；`close_from_score_screen` 首步）。
    fn gate(&mut self) -> bool {
        let empty = self.current.is_none();
        self.log.push(PanelEvent::EmptyGate(empty));
        empty
    }

    /// 当前对象切换器（`FUN_6f31f1d0` 形：`in_ECX != 当前` → 写全局+
    /// 刷新对；相等零效果——体形如实，无刷新无写）。
    ///
    /// **打开侧 caller 未证**（E-0194 事实①归因 E-0163 面、切换器写方调用
    /// 点未录）：调用方以本原语表达「以对象 X 进入」，不虚构调用点。
    pub fn switch_to(&mut self, obj: Option<u32>) {
        if self.current == obj {
            return;
        }
        let from = self.current;
        self.current = obj;
        self.log.push(PanelEvent::Switched { from, to: obj });
        self.log.push(PanelEvent::RefreshPair);
    }

    /// SS case0xe 拆除族（E-0194 事实②：体 `FUN_6f2ef090` 四内层序）：
    /// 空谓词门 → 切换器（清当前——**实参未证**，按关闭族收敛形承载）→
    /// 逐玩家清理 `×玩家数` → 拆除主（三位清+解析对）。
    ///
    /// 空态早退：门=true 时 case 体不走内层（拆除主体首步同门）。
    pub fn close_from_score_screen(&mut self, player_count: u32) {
        self.log.push(PanelEvent::CaseRoutedFromScoreScreen);
        if self.gate() {
            return;
        }
        self.switch_to(None);
        for i in 0..player_count {
            self.log.push(PanelEvent::PlayerCleaned { index: i });
        }
        self.log.push(PanelEvent::TeardownBitsCleared);
        self.log.push(PanelEvent::TeardownResolvePair);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_registry_matches_evidence() {
        // E-0163 事实③钉值：Hilighted→0x64/Disabled→0x65；表头 0x6f95cbc0。
        assert_eq!(SKIN_REGISTRY[0], ("Hilighted", 0x64, 0x6f95_cbd8));
        assert_eq!(SKIN_REGISTRY[1], ("Disabled", 0x65, 0x6f95_cbe4));
        assert_eq!(SKIN_TABLE_VA, 0x6f95_cbc0);
        assert_eq!(targets::SLOT65_SKIN_STATE, SKIN_REGISTRY[1].1);
    }

    #[test]
    fn interface_groups_are_disjoint() {
        // 六分组槽号互不重叠（E-0070③④ 分组定性自洽面）。
        let mut all: Vec<usize> = interface::SELECTION_SLOTS
            .iter()
            .chain(&interface::HIT_SLOTS)
            .chain(&interface::LAYOUT_SLOTS)
            .chain(&interface::DATA_SLOTS)
            .chain(&interface::DATA_SLOTS_EXT)
            .chain(&interface::EVENT_SLOTS)
            .copied()
            .collect();
        let total = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), total, "接口分组槽号重叠");
        assert!(all.iter().all(|&s| s < 95));
    }

    #[test]
    fn panel_open_switch_and_close_chain() {
        // 开：切换器原语（caller 未证——以原语表达进入）。
        let mut p = TeamColorPanel::new();
        assert!(p.is_empty());
        p.switch_to(Some(0x1234_5678));
        assert_eq!(p.current, Some(0x1234_5678));
        assert!(!p.is_empty());
        // 切换器相等零效果（体形：!= 才写+刷新）。
        let log_len = p.log.len();
        p.switch_to(Some(0x1234_5678));
        assert_eq!(p.log.len(), log_len);
        // 关：SS case0xe 拆除族全序（空门→切换清→逐玩家→三位清→解析对）。
        p.close_from_score_screen(12);
        assert!(p.current.is_none());
        let seq: Vec<&PanelEvent> = p
            .log
            .iter()
            .filter(|e| !matches!(e, PanelEvent::EmptyGate(_)))
            .collect();
        assert!(matches!(seq[0], PanelEvent::Switched { .. }));
        assert!(matches!(seq[1], PanelEvent::RefreshPair));
        assert!(matches!(seq[2], PanelEvent::CaseRoutedFromScoreScreen));
        assert_eq!(
            seq.iter()
                .filter(|e| matches!(e, PanelEvent::PlayerCleaned { .. }))
                .count(),
            12
        );
        assert!(matches!(
            seq[seq.len() - 2],
            PanelEvent::TeardownBitsCleared
        ));
        assert!(matches!(
            seq[seq.len() - 1],
            PanelEvent::TeardownResolvePair
        ));
    }

    #[test]
    fn close_on_empty_panel_early_exits() {
        // 空态门=true：case 体不走内层（拆除主体首步同门）。
        let mut p = TeamColorPanel::new();
        p.close_from_score_screen(4);
        assert!(p.log.iter().all(|e| !matches!(
            e,
            PanelEvent::PlayerCleaned { .. } | PanelEvent::TeardownBitsCleared
        )));
    }
}
