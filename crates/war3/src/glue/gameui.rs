//! 对局内 UI 宿主 CGameUI（`glue::gameui`，布局级 + 身份判定 + 模态栈机制模型）。
//!
//! 证据：E-0165（ctor `FUN_6f349fa0` 6120B / 单例 `DAT_6fbe6350` / caller 唯一
//! `FUN_6f34f3a0` / 对局内 UI 名→工厂注册表 39 项）+
//! E-0167（惰性带 `FUN_6f352800`：`+0x228` CEscMenu / `+0x230` CSuspendIndicator /
//! `+0x234` CUnresponsiveIndicator）+ E-0177（`+0x22c` CGameOverMenu、模态菜单切换
//! `FUN_6f356ac0`/回退 `FUN_6f356e50`、`+0x1b4`/`+0x1bc`/`+0x1c0` 三域）+
//! E-0213（`+0x254` 镜头管理器 / `+0x24c` quickpos 管理器 / `+0x3bc` 小地图 /
//! `+0x25c`·`+0x260` 暂停旗 / `+0x1ac` ResumeB 读域 / `+0xb4` 帧建锚域 / `+0x84` getter）+
//! E-0084（`+0x22c` 模态控制器定性）+ E-0206（构造相位 TLS 槽 0/13 恒零）。
//!
//! 定位：本模块收拢**宿主对象面**——CGameUI 是谁建的、怎么认、域怎么摆、
//! 模态菜单怎么进怎么退、以及「这局到底算不算在打」的判据。**不重复**
//! [`crate::camstate`]（镜头/暂停命令契约）与 [`crate::glue::cases`]（EscMenu 三面板
//! case 语义）的职责；本模块只钉宿主域与判定口径，两者互为消费方。
//!
//! ```text
//! 单例 DAT_6fbe6350（.data；CGameUI ctor FUN_6f349fa0 内写入）
//!   构造入口：FUN_6f34f3a0（唯一 caller；取/建单例，代码侧通称「取 CGameUI」）
//!   惰性域族：FUN_6f352800 → +0x228/+0x230/+0x234；FUN_6f34f2c0 → +0x22c
//!   身份：vtable[-4] → COL → COL+0xC → TypeDescriptor → +8 名串 == ".?AVCGameUI@@"
//!   模态：FUN_6f356ac0(new,flag) 旧 slot10 onDeactivate → 新 slot8 输入接管
//!         → 新 slot9 onActivate 返 0 则回退 FUN_6f356e50
//! ```
//!
//! 运行期判据（`docs/plans` §12.1 能力表落码）：屏枚举 `0x11` 在对局中 = glue 无屏属
//! **正常**（E-0008 增补），不是装载失败回落；对局成立只看单例非空 + RTTI 身份。
//!
//! **未证处不实现**：ctor 6120B 逐项消费语义（E-0165 未决⑤）、`+0x454` 分配语义
//! （E-0177 未决①）、模态 flag 参数取值族、slot8 输入接管判定体、
//! `FUN_6f34f3a0` 惰性建单例的重入/引用计数细节——一律沿留不猜。
//!
//! 子面 [`cine_state`]（E-0246 批 v 可写刀·menu 台账 R492）：`[+0x180]` 界面态
//! 域机纯状态机——vt[3] id0x1e 臂处理桩转移／SetCinematicScene 通道门／进入链锚。
//!
//! 子面 [`vt3_dispatch`]（E-0246 批 w 可写刀·menu 台账 R493）：vt[3] 事件分发模型层
//! ——事件码→去向路由／id→臂→宿主主表 33 项／宿主整流锚与进入通道 census。
//!
//! 子面 [`replay_panel`]（E-0273 增补·MENU-MAPLIST10/11-EV 可写刀·menu 台账 R516）：
//! CReplayPanel 帧建主体消费面模型层——slot9 帧初装钩契约／装配序计划／观察者九臂
//! 路由／创建路径与帧工厂契约／分态贴图原语／tick 计时与速度标签纯函数。

pub mod cine_state;
pub mod replay_panel;
pub mod vt3_dispatch;

/// 锚族（VA / 单例 / 域偏移；全部循档）。
pub mod targets {
    /// CGameUI 单例全局（`.data`；ctor 体内写入，E-0165）。
    pub const SINGLETON_VA: u32 = 0x6fbe_6350;
    /// CGameUI ctor（6120B，`Ordinal_401(0x668,"CGameUI.cpp",0x120)`，E-0165）。
    pub const CTOR_VA: u32 = 0x6f34_9fa0;
    /// 单例取/建入口（ctor 唯一 caller；代码侧通称「取 CGameUI」，E-0165/E-0177）。
    pub const SINGLETON_GETTER_VA: u32 = 0x6f34_f3a0;
    /// EscMenu 系惰性带（`+0x228`/`+0x230`/`+0x234` 三域，E-0167）。
    pub const ESC_LAZY_BAND_VA: u32 = 0x6f35_2800;
    /// CEscMenu ctor（0x28B；Ghidra 符号 `CEscMenu::vftable` 直名，E-0167）。
    pub const ESC_MENU_CTOR_VA: u32 = 0x6f38_0050;
    /// CSuspendIndicator ctor（0x28B，E-0167）。
    pub const SUSPEND_INDICATOR_CTOR_VA: u32 = 0x6f38_4390;
    /// CUnresponsiveIndicator ctor（0x14B，E-0167）。
    pub const UNRESPONSIVE_INDICATOR_CTOR_VA: u32 = 0x6f38_52d0;
    /// CGameOverMenu 惰性 getter（`+0x22c`；唯一 caller = 对局结束 UI 入口，E-0177）。
    pub const GOM_LAZY_GETTER_VA: u32 = 0x6f34_f2c0;
    /// CGameOverMenu ctor（0x18B，E-0177）。
    pub const GOM_CTOR_VA: u32 = 0x6f38_0880;
    /// 模态菜单切换核（`FUN_6f356ac0(new,flag)`，E-0177）。
    pub const MODAL_SET_VA: u32 = 0x6f35_6ac0;
    /// 模态回退/弹栈（`FUN_6f356e50`，E-0177）。
    pub const MODAL_RESTORE_VA: u32 = 0x6f35_6e50;
    /// 对局内 UI 名→工厂注册表基址（39 项 × 0xc `{名,工厂,0}`，E-0165）。
    pub const UI_FACTORY_TABLE_VA: u32 = 0x6fb6_9720;
    /// 注册表项数（E-0165：`0x6fb69720..0x6fb698f4`）。
    pub const UI_FACTORY_COUNT: usize = 39;
    /// 注册表项步进（`{u32 名VA, u32 工厂VA, u32 0}`）。
    pub const UI_FACTORY_STRIDE: u32 = 0xc;
    /// RTTI 类型名（运行期身份判据，E-0177 零桥三重负证的同名串）。
    pub const RTTI_NAME: &str = ".?AVCGameUI@@";
}

/// 宿主域（`CGameUI+off`）。仅收录档内**明确以 `CGameUI+0xNN` 表述**的域；
/// 帧对象的域（如 EscMenuMainPanel `+0x168`、GameResultDialog `+0x16c..0x178`）
/// 不属宿主，不入本表。
pub mod domain {
    /// 未知对象 getter 宿主（`FUN_6f374ae0`；E-0213 平移门链第四门）。
    pub const UNKNOWN_GETTER_HOST: u32 = 0x084;
    /// 帧建锚域（`FUN_6f0bd8a0` 宿主实参；E-0177 slot55 / E-0167 三面板同用）。
    pub const FRAME_ANCHOR: u32 = 0x0b4;
    /// ResumeB 显隐分支读域（与暂停旗成对使用，E-0213）。
    pub const RESUME_VISIBILITY: u32 = 0x1ac;
    /// 当前模态菜单（E-0177）。
    pub const MODAL_CURRENT: u32 = 0x1b4;
    /// 模态菜单计数（E-0177）。
    pub const MODAL_COUNT: u32 = 0x1bc;
    /// 模态菜单栈（E-0177）。
    pub const MODAL_STACK: u32 = 0x1c0;
    /// CEscMenu（0x28B；惰性带 `FUN_6f352800`，E-0167）。
    pub const ESC_MENU: u32 = 0x228;
    /// CGameOverMenu（0x18B；惰性 getter `FUN_6f34f2c0`，E-0177/E-0084）。
    pub const GAME_OVER_MENU: u32 = 0x22c;
    /// CSuspendIndicator（0x28B，E-0167）。
    pub const SUSPEND_INDICATOR: u32 = 0x230;
    /// CUnresponsiveIndicator（0x14B，E-0167）。
    pub const UNRESPONSIVE_INDICATOR: u32 = 0x234;
    /// quickpos 管理器对象（内含环形缓冲 `+0xa0` 头/`+0xac` 容量，E-0213）。
    pub const QUICKPOS: u32 = 0x24c;
    /// 镜头管理器（`FUN_6f34da20` = `[ecx+0x254]` 单字段 getter，E-0184/E-0213）。
    pub const CAMERA: u32 = 0x254;
    /// 暂停旗 A（四暂停入口写 1，E-0213）。
    pub const PAUSE_FLAG_A: u32 = 0x25c;
    /// 暂停旗 B（恢复支双零门之二，E-0213）。
    pub const PAUSE_FLAG_B: u32 = 0x260;
    /// 小地图（`FUN_6f346440` 超界写 `[+0x38c]=1` 脏旗，E-0213）。
    pub const MINIMAP: u32 = 0x3bc;
}

/// 域种类（决定运行期读法：对象指针域按指针解释，旗标/计数域按原值解释）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainKind {
    /// 对象指针（0 = 未构造）。
    Object,
    /// 旗标（0/非 0）。
    Flag,
    /// 计数。
    Count,
    /// 栈/链头。
    Stack,
    /// 锚点/缓冲区（按值域，不按指针判空）。
    Anchor,
}

/// 一条宿主域记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Domain {
    /// 相对 CGameUI 的偏移。
    pub off: u32,
    /// 域语义名（档内名或「未知 getter 宿主」这类如实标注）。
    pub name: &'static str,
    /// 种类。
    pub kind: DomainKind,
    /// 持有方/写入方锚（档内证据链，空串=档内未钉）。
    pub owner: &'static str,
    /// 证据编号。
    pub evidence: &'static str,
}

/// 宿主域全表（按偏移升序；逐项循档）。
pub const DOMAINS: [Domain; 15] = [
    Domain {
        off: domain::UNKNOWN_GETTER_HOST,
        name: "未知 getter 宿主",
        kind: DomainKind::Object,
        owner: "FUN_6f374ae0",
        evidence: "E-0213",
    },
    Domain {
        off: domain::FRAME_ANCHOR,
        name: "帧建锚域",
        kind: DomainKind::Anchor,
        owner: "FUN_6f0bd8a0",
        evidence: "E-0167/E-0177",
    },
    Domain {
        off: domain::RESUME_VISIBILITY,
        name: "ResumeB 显隐读域",
        kind: DomainKind::Flag,
        owner: "ResumeB 支",
        evidence: "E-0213",
    },
    Domain {
        off: domain::MODAL_CURRENT,
        name: "当前模态菜单",
        kind: DomainKind::Object,
        owner: "FUN_6f356ac0",
        evidence: "E-0177",
    },
    Domain {
        off: domain::MODAL_COUNT,
        name: "模态菜单计数",
        kind: DomainKind::Count,
        owner: "FUN_6f356ac0",
        evidence: "E-0177",
    },
    Domain {
        off: domain::MODAL_STACK,
        name: "模态菜单栈",
        kind: DomainKind::Stack,
        owner: "FUN_6f356ac0/FUN_6f356e50",
        evidence: "E-0177",
    },
    Domain {
        off: domain::ESC_MENU,
        name: "CEscMenu",
        kind: DomainKind::Object,
        owner: "FUN_6f352800",
        evidence: "E-0167",
    },
    Domain {
        off: domain::GAME_OVER_MENU,
        name: "CGameOverMenu",
        kind: DomainKind::Object,
        owner: "FUN_6f34f2c0",
        evidence: "E-0177/E-0084",
    },
    Domain {
        off: domain::SUSPEND_INDICATOR,
        name: "CSuspendIndicator",
        kind: DomainKind::Object,
        owner: "FUN_6f352800",
        evidence: "E-0167",
    },
    Domain {
        off: domain::UNRESPONSIVE_INDICATOR,
        name: "CUnresponsiveIndicator",
        kind: DomainKind::Object,
        owner: "FUN_6f352800",
        evidence: "E-0167",
    },
    Domain {
        off: domain::QUICKPOS,
        name: "quickpos 管理器",
        kind: DomainKind::Object,
        owner: "FUN_6f346210（环写）/FUN_6f27d450（环头空门）",
        evidence: "E-0213",
    },
    Domain {
        off: domain::CAMERA,
        name: "镜头管理器",
        kind: DomainKind::Object,
        owner: "FUN_6f34da20",
        evidence: "E-0184/E-0213",
    },
    Domain {
        off: domain::PAUSE_FLAG_A,
        name: "暂停旗 A",
        kind: DomainKind::Flag,
        owner: "四暂停入口",
        evidence: "E-0213",
    },
    Domain {
        off: domain::PAUSE_FLAG_B,
        name: "暂停旗 B",
        kind: DomainKind::Flag,
        owner: "恢复支双零门",
        evidence: "E-0213",
    },
    Domain {
        off: domain::MINIMAP,
        name: "小地图",
        kind: DomainKind::Object,
        owner: "FUN_6f346440（+0x38c 脏旗）",
        evidence: "E-0213",
    },
];

/// 域表按偏移查（升序表，二分）。
pub fn domain_at(off: u32) -> Option<&'static Domain> {
    DOMAINS
        .binary_search_by_key(&off, |d| d.off)
        .ok()
        .map(|i| &DOMAINS[i])
}

/// 对象指针域是否在位（`Object` 域按指针非零判，其余域恒 `None`
/// ——非对象域谈「在位」没有语义，如实返回 `None` 而不是伪造布尔）。
pub fn object_present(read_u32: impl Fn(u32) -> Option<u32>, off: u32) -> Option<bool> {
    match domain_at(off)?.kind {
        DomainKind::Object => read_u32(off).map(|v| v != 0),
        _ => None,
    }
}

/// 惰性域族：宿主域 → (ctor VA, 对象字节数, 惰性带)。
///
/// 四条同型惰性构造（E-0167 带 + E-0177 getter）：对象**不在 ctor 里建**，
/// 首次访问时分配+核构造+引用计数+存槽。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LazyDomain {
    /// 宿主域偏移。
    pub off: u32,
    /// 类名。
    pub class: &'static str,
    /// ctor VA。
    pub ctor_va: u32,
    /// 对象字节数（`Ordinal_401` 首参）。
    pub object_size: u32,
    /// 惰性创建方。
    pub lazy_by: u32,
}

/// 惰性域全表（E-0167 三面板带 + E-0177 GameOver getter）。
pub const LAZY_DOMAINS: [LazyDomain; 4] = [
    LazyDomain {
        off: domain::ESC_MENU,
        class: "CEscMenu",
        ctor_va: targets::ESC_MENU_CTOR_VA,
        object_size: 0x28b,
        lazy_by: targets::ESC_LAZY_BAND_VA,
    },
    LazyDomain {
        off: domain::SUSPEND_INDICATOR,
        class: "CSuspendIndicator",
        ctor_va: targets::SUSPEND_INDICATOR_CTOR_VA,
        object_size: 0x28b,
        lazy_by: targets::ESC_LAZY_BAND_VA,
    },
    LazyDomain {
        off: domain::UNRESPONSIVE_INDICATOR,
        class: "CUnresponsiveIndicator",
        ctor_va: targets::UNRESPONSIVE_INDICATOR_CTOR_VA,
        object_size: 0x14b,
        lazy_by: targets::ESC_LAZY_BAND_VA,
    },
    LazyDomain {
        off: domain::GAME_OVER_MENU,
        class: "CGameOverMenu",
        ctor_va: targets::GOM_CTOR_VA,
        object_size: 0x18b,
        lazy_by: targets::GOM_LAZY_GETTER_VA,
    },
];

/// 按宿主域取惰性构造记录。
pub fn lazy_at(off: u32) -> Option<&'static LazyDomain> {
    LAZY_DOMAINS.iter().find(|l| l.off == off)
}

/// 模态菜单对象 vtable 槽语义（E-0177：切换序三槽）。
pub mod modal_slot {
    /// 旧菜单失活（切换第一步）。
    pub const DEACTIVATE: usize = 10;
    /// 新菜单输入接管判定（切换第二步）。
    pub const INPUT_TAKEOVER: usize = 8;
    /// 新菜单激活（第三步；返 0 则回退）。
    pub const ACTIVATE: usize = 9;
}

/// 模态切换的一步。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalStep {
    /// 旧菜单 `slot10 onDeactivate`。
    DeactivateOld,
    /// 新菜单 `slot8` 输入接管判定。
    InputTakeover,
    /// 新菜单 `slot9 onActivate`（返值决定成败）。
    ActivateNew,
}

/// 模态切换序（`FUN_6f356ac0` 转录）：无旧菜单时跳过失活步。
pub fn modal_steps(has_old: bool) -> &'static [ModalStep] {
    const WITH_OLD: [ModalStep; 3] = [
        ModalStep::DeactivateOld,
        ModalStep::InputTakeover,
        ModalStep::ActivateNew,
    ];
    const FIRST: [ModalStep; 2] = [ModalStep::InputTakeover, ModalStep::ActivateNew];
    if has_old {
        &WITH_OLD
    } else {
        &FIRST
    }
}

/// 模态切换结局（`slot9` 返值门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalOutcome {
    /// `onActivate` 非 0：切换成立，当前菜单=新菜单。
    Accepted,
    /// `onActivate` 返 0：回退 `FUN_6f356e50`（弹栈回旧菜单）。
    RolledBack,
}

/// `slot9 onActivate` 返值 → 结局（0 回退，非 0 成立；E-0177 逐字）。
pub fn modal_outcome(activate_ret: i32) -> ModalOutcome {
    if activate_ret == 0 {
        ModalOutcome::RolledBack
    } else {
        ModalOutcome::Accepted
    }
}

/// 对局内 UI 名→工厂一条（E-0165 表⑤逐项）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiFactory {
    /// 注册名（FDF/代码按名实例化用的键）。
    pub name: &'static str,
    /// 分配包装 VA（`Ordinal_401` + ctor 的薄壳）。
    pub factory_va: u32,
}

/// 39 项注册表全表（E-0165 表⑤逐项；地址序即表序）。
///
/// 消费方：CGameUI ctor `FUN_6f349fa0` 体内 `0x6f34a2f6`（表头）/`0x6f34a315`
/// （tbl+0xf0）两处引用；`GameSaveSplashDialog`=第 [7] 项（E-0165 ⑥ 复核点）。
pub const UI_FACTORY_TABLE: [UiFactory; targets::UI_FACTORY_COUNT] = [
    UiFactory {
        name: "AllianceSlot",
        factory_va: 0x6f34_8c20,
    },
    UiFactory {
        name: "AllianceDialog",
        factory_va: 0x6f34_8cb0,
    },
    UiFactory {
        name: "ChatDialog",
        factory_va: 0x6f34_8720,
    },
    UiFactory {
        name: "LogDialog",
        factory_va: 0x6f34_88a0,
    },
    UiFactory {
        name: "EscMenuMainPanel",
        factory_va: 0x6f34_7e90,
    },
    UiFactory {
        name: "EscMenuOptionsPanel",
        factory_va: 0x6f34_8420,
    },
    UiFactory {
        name: "EscMenuSaveGamePanel",
        factory_va: 0x6f34_89a0,
    },
    UiFactory {
        name: "GameSaveSplashDialog",
        factory_va: 0x6f34_8310,
    },
    UiFactory {
        name: "GameResultDialog",
        factory_va: 0x6f34_8520,
    },
    UiFactory {
        name: "SuspendPlayerSlot",
        factory_va: 0x6f34_8f30,
    },
    UiFactory {
        name: "SuspendDialog",
        factory_va: 0x6f34_8fc0,
    },
    UiFactory {
        name: "UnresponsiveDialog",
        factory_va: 0x6f34_7f90,
    },
    UiFactory {
        name: "QuestDialog",
        factory_va: 0x6f34_8110,
    },
    UiFactory {
        name: "QuestListItem",
        factory_va: 0x6f34_8620,
    },
    UiFactory {
        name: "QuestItemListItem",
        factory_va: 0x6f34_8920,
    },
    UiFactory {
        name: "TimerDialog",
        factory_va: 0x6f34_8190,
    },
    UiFactory {
        name: "Leaderboard",
        factory_va: 0x6f34_7d90,
    },
    UiFactory {
        name: "Multiboard",
        factory_va: 0x6f34_8e30,
    },
    UiFactory {
        name: "CinematicPanel",
        factory_va: 0x6f34_8290,
    },
    UiFactory {
        name: "ScriptDialog",
        factory_va: 0x6f34_8a20,
    },
    UiFactory {
        name: "ConsoleUI",
        factory_va: 0x6f34_7d10,
    },
    UiFactory {
        name: "UpperButtonBarFrame",
        factory_va: 0x6f34_8090,
    },
    UiFactory {
        name: "ResourceBarFrame",
        factory_va: 0x6f34_8db0,
    },
    UiFactory {
        name: "SimpleInfoPanelUnitDetail",
        factory_va: 0x6f34_8aa0,
    },
    UiFactory {
        name: "SimpleInfoPanelBuildingDetail",
        factory_va: 0x6f34_7e10,
    },
    UiFactory {
        name: "SimpleInfoPanelCargoDetail",
        factory_va: 0x6f34_8b20,
    },
    UiFactory {
        name: "SimpleInfoPanelIconDamage",
        factory_va: 0x6f34_8210,
    },
    UiFactory {
        name: "SimpleInfoPanelIconArmor",
        factory_va: 0x6f34_83a0,
    },
    UiFactory {
        name: "SimpleInfoPanelIconRank",
        factory_va: 0x6f34_84a0,
    },
    UiFactory {
        name: "SimpleInfoPanelIconFood",
        factory_va: 0x6f34_85a0,
    },
    UiFactory {
        name: "SimpleInfoPanelIconGold",
        factory_va: 0x6f34_86a0,
    },
    UiFactory {
        name: "SimpleInfoPanelIconHero",
        factory_va: 0x6f34_87a0,
    },
    UiFactory {
        name: "SimpleInfoPanelIconAlly",
        factory_va: 0x6f34_8820,
    },
    UiFactory {
        name: "SimpleInfoPanelItemDetail",
        factory_va: 0x6f34_8ba0,
    },
    UiFactory {
        name: "SimpleInfoPanelDestructableDetail",
        factory_va: 0x6f34_8d30,
    },
    UiFactory {
        name: "SimpleHeroLevelBar",
        factory_va: 0x6f34_7c90,
    },
    UiFactory {
        name: "SimpleProgressIndicator",
        factory_va: 0x6f34_8010,
    },
    UiFactory {
        name: "SimpleBuildTimeIndicator",
        factory_va: 0x6f34_7f10,
    },
    UiFactory {
        name: "SimpleReplayPanel",
        factory_va: 0x6f34_8eb0,
    },
];

/// 按名查注册表项（FDF/代码按名实例化的静态对应）。
pub fn factory_by_name(name: &str) -> Option<&'static UiFactory> {
    UI_FACTORY_TABLE.iter().find(|f| f.name == name)
}

/// RTTI 身份判定失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityError {
    /// 对象指针为空（未构造）。
    NoObject,
    /// vtable 指针读不出。
    NoVtable,
    /// `vtable-4` 的 COL 指针读不出。
    NoCompleteObjectLocator,
    /// `COL+0xC` 的 TypeDescriptor 指针读不出。
    NoTypeDescriptor,
    /// `TD+8` 名串读不出。
    NoName,
}

/// 按 MSVC RTTI 三级链取对象类型名：`obj → vt → vt-4=COL → COL+0xC=TD → TD+8=名串`。
///
/// 与运行期只读探针（`ingame_evidence.rtti_name`）同一读法，落码为纯函数以便单测。
/// `read_u32(addr)` 读 4 字节小端，`read_name(td)` 读 TypeDescriptor 名串
/// （调用方按需限制长度；MSVC 名串以 `.?AV` 起）。
pub fn type_name<U, N>(obj: u32, read_u32: U, read_name: N) -> Result<String, IdentityError>
where
    U: Fn(u32) -> Option<u32>,
    N: Fn(u32) -> Option<String>,
{
    if obj == 0 {
        return Err(IdentityError::NoObject);
    }
    let vt = read_u32(obj).ok_or(IdentityError::NoVtable)?;
    if vt < 4 {
        return Err(IdentityError::NoCompleteObjectLocator);
    }
    let col = read_u32(vt - 4).ok_or(IdentityError::NoCompleteObjectLocator)?;
    if col == 0 {
        return Err(IdentityError::NoCompleteObjectLocator);
    }
    let td = read_u32(col + 0xC).ok_or(IdentityError::NoTypeDescriptor)?;
    if td == 0 {
        return Err(IdentityError::NoTypeDescriptor);
    }
    read_name(td).ok_or(IdentityError::NoName)
}

/// 是否 CGameUI（RTTI 名逐字比对 `.?AVCGameUI@@`）。
pub fn is_cgameui(name: &str) -> bool {
    name == targets::RTTI_NAME
}

/// 一局「在不在打」的运行期读数（探针一次采样可得的最小集）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InGameReading {
    /// CGlueMgr 屏枚举（`DAT_6fbe5384+0x180`）。
    pub screen_enum: u32,
    /// 单例值（`DAT_6fbe6350`）。
    pub cgameui: u32,
    /// RTTI 名（[`type_name`] 结果；读不出为 `None`）。
    pub rtti: Option<String>,
    /// 镜头管理器（`+0x254`）。
    pub camera: u32,
    /// 小地图（`+0x3bc`）。
    pub minimap: u32,
    /// quickpos 管理器（`+0x24c`）。
    pub quickpos: u32,
    /// 暂停旗 A（`+0x25c`）。
    pub pause_a: u32,
    /// 暂停旗 B（`+0x260`）。
    pub pause_b: u32,
}

/// 判据结论。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// 对局成立。
    InGame {
        /// glue 屏枚举为 `0x11`（无屏）——在对局中属**正常**（E-0008 增补）。
        glue_screen_absent: bool,
        /// 任一双零门旗非 0 即判暂停（E-0213 暂停支）。
        paused: bool,
        /// 三个对象域（镜头/小地图/quickpos）是否全部在位。
        objects_ready: bool,
    },
    /// 未入局。
    NotInGame {
        /// 不成立的第一因。
        reason: &'static str,
    },
}

/// 对局判据（单一入口，供探针/测试共用——避免脚本与文档两套口径）。
///
/// 口径（E-0008 增补 + §12.1 能力表）：
/// 1. 单例为 0 → 未构造，未入局；
/// 2. RTTI 名不等于 `.?AVCGameUI@@` → 身份不符，未入局（防读到复用内存）；
/// 3. 否则成立；屏 `0x11` 不构成否定，只作为 `glue_screen_absent` 如实上报。
pub fn judge(reading: &InGameReading) -> Verdict {
    if reading.cgameui == 0 {
        return Verdict::NotInGame {
            reason: "CGameUI 单例为空（未构造）",
        };
    }
    match reading.rtti.as_deref() {
        None => {
            return Verdict::NotInGame {
                reason: "RTTI 名读不出（身份不可判）",
            }
        }
        Some(name) if !is_cgameui(name) => {
            return Verdict::NotInGame {
                reason: "RTTI 身份不符（非 CGameUI）",
            }
        }
        Some(_) => {}
    }
    Verdict::InGame {
        glue_screen_absent: reading.screen_enum == 0x11,
        paused: reading.pause_a != 0 || reading.pause_b != 0,
        objects_ready: reading.camera != 0 && reading.minimap != 0 && reading.quickpos != 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_table_sorted_and_unique() {
        // 升序表（domain_at 二分依赖）+ 偏移唯一。
        let mut prev = 0u32;
        for (i, d) in DOMAINS.iter().enumerate() {
            if i > 0 {
                assert!(d.off > prev, "域表未严格升序: {:x}", d.off);
            }
            prev = d.off;
            assert_eq!(domain_at(d.off), Some(d), "二分查找失配 {:x}", d.off);
        }
    }

    #[test]
    fn domain_lookup_hits_anchor_offsets() {
        // 档内明确表述的宿主域（E-0177 / E-0213 / E-0167）。
        assert_eq!(domain_at(0x254).unwrap().name, "镜头管理器");
        assert_eq!(domain_at(0x3bc).unwrap().name, "小地图");
        assert_eq!(domain_at(0x24c).unwrap().name, "quickpos 管理器");
        assert_eq!(domain_at(0x22c).unwrap().name, "CGameOverMenu");
        assert_eq!(domain_at(0x1b4).unwrap().name, "当前模态菜单");
        assert_eq!(domain_at(0x25c).unwrap().kind, DomainKind::Flag);
        assert_eq!(domain_at(0x1bc).unwrap().kind, DomainKind::Count);
        assert_eq!(domain_at(0x1c0).unwrap().kind, DomainKind::Stack);
        // 帧对象的域不入宿主表（EscMenuMainPanel +0x168 / GameResultDialog +0x16c）。
        assert!(domain_at(0x168).is_none());
        assert!(domain_at(0x16c).is_none());
    }

    #[test]
    fn object_present_only_for_object_domains() {
        let read = |_off: u32| Some(0x1234);
        assert_eq!(object_present(read, domain::CAMERA), Some(true));
        assert_eq!(object_present(|_| Some(0), domain::MINIMAP), Some(false));
        // 旗标/计数域谈「在位」无意义 —— 如实 None。
        assert_eq!(object_present(read, domain::PAUSE_FLAG_A), None);
        assert_eq!(object_present(read, domain::MODAL_COUNT), None);
        // 未登记偏移。
        assert_eq!(object_present(read, 0x168), None);
    }

    #[test]
    fn lazy_domains_cover_four_singletons() {
        // E-0167 三面板同带 + E-0177 GameOver 独立 getter。
        assert_eq!(LAZY_DOMAINS.len(), 4);
        assert_eq!(lazy_at(domain::ESC_MENU).unwrap().class, "CEscMenu");
        assert_eq!(
            lazy_at(domain::GAME_OVER_MENU).unwrap().lazy_by,
            targets::GOM_LAZY_GETTER_VA
        );
        assert_eq!(
            lazy_at(domain::SUSPEND_INDICATOR).unwrap().lazy_by,
            targets::ESC_LAZY_BAND_VA
        );
        // 对象字节数（Ordinal_401 首参，档内定值）。
        assert_eq!(lazy_at(domain::ESC_MENU).unwrap().object_size, 0x28b);
        // 未登记偏移如实 None（+0x168 属 EscMenuMainPanel 帧对象，不在宿主域表）。
        assert!(lazy_at(0x168).is_none());
    }

    #[test]
    fn modal_step_sequence_transcript() {
        use ModalStep::*;
        assert_eq!(
            modal_steps(true),
            &[DeactivateOld, InputTakeover, ActivateNew]
        );
        assert_eq!(modal_steps(false), &[InputTakeover, ActivateNew]);
        // 槽号（E-0177：旧 slot10 / 新 slot8 输入接管 / 新 slot9 激活）。
        assert_eq!(modal_slot::DEACTIVATE, 10);
        assert_eq!(modal_slot::INPUT_TAKEOVER, 8);
        assert_eq!(modal_slot::ACTIVATE, 9);
    }

    #[test]
    fn modal_outcome_zero_rolls_back() {
        assert_eq!(modal_outcome(0), ModalOutcome::RolledBack);
        assert_eq!(modal_outcome(1), ModalOutcome::Accepted);
        assert_eq!(modal_outcome(-1), ModalOutcome::Accepted);
    }

    #[test]
    fn type_name_chain_walks_three_levels() {
        // 造一条 RTTI 链：obj=0x1000 → vt=0x2000；vt-4=0x1ffc → col=0x3000；
        // col+0xC=0x300c → td=0x4000；td+8 名串 = RTTI_NAME。
        let words: [(u32, u32); 3] = [(0x1000, 0x2000), (0x1ffc, 0x3000), (0x300c, 0x4000)];
        let read_u32 = |a: u32| words.iter().find(|(k, _)| *k == a).map(|(_, v)| *v);
        let read_name = |td: u32| {
            if td == 0x4000 {
                Some(targets::RTTI_NAME.to_string())
            } else {
                None
            }
        };
        assert_eq!(
            type_name(0x1000, read_u32, read_name).unwrap(),
            targets::RTTI_NAME
        );
        assert!(is_cgameui(&type_name(0x1000, read_u32, read_name).unwrap()));
        // 空对象 / 断链各自归因。
        assert_eq!(
            type_name(0, read_u32, read_name),
            Err(IdentityError::NoObject)
        );
        assert_eq!(
            type_name(0x9999, read_u32, read_name),
            Err(IdentityError::NoVtable)
        );
        let read_u32_no_col = |a: u32| {
            if a == 0x1000 {
                Some(0x2000)
            } else {
                None
            }
        };
        assert_eq!(
            type_name(0x1000, read_u32_no_col, read_name),
            Err(IdentityError::NoCompleteObjectLocator)
        );
    }

    #[test]
    fn judge_requires_identity_not_screen() {
        let base = InGameReading {
            screen_enum: 0x11,
            cgameui: 0x7a72_1234,
            rtti: Some(targets::RTTI_NAME.to_string()),
            camera: 0x100,
            minimap: 0x200,
            quickpos: 0x300,
            pause_a: 0,
            pause_b: 0,
        };
        // 屏 0x11 在对局中属正常 —— 不构成否定（E-0008 增补）。
        assert_eq!(
            judge(&base),
            Verdict::InGame {
                glue_screen_absent: true,
                paused: false,
                objects_ready: true
            }
        );
        // 单例空 → 未构造。
        let mut r = base.clone();
        r.cgameui = 0;
        assert_eq!(
            judge(&r),
            Verdict::NotInGame {
                reason: "CGameUI 单例为空（未构造）"
            }
        );
        // 单例非空但身份不符（复用内存/竞态）→ 未入局。
        let mut r2 = base.clone();
        r2.rtti = Some(".?AVCGlueMgr@@".to_string());
        assert_eq!(
            judge(&r2),
            Verdict::NotInGame {
                reason: "RTTI 身份不符（非 CGameUI）"
            }
        );
        let mut r3 = base.clone();
        r3.rtti = None;
        assert!(matches!(judge(&r3), Verdict::NotInGame { .. }));
        // 暂停旗任一非零即判暂停；对象域缺一即 objects_ready=false。
        let mut r4 = base;
        r4.pause_b = 1;
        r4.minimap = 0;
        assert_eq!(
            judge(&r4),
            Verdict::InGame {
                glue_screen_absent: true,
                paused: true,
                objects_ready: false
            }
        );
    }

    #[test]
    fn factory_table_shape_and_lookup() {
        assert_eq!(UI_FACTORY_TABLE.len(), targets::UI_FACTORY_COUNT);
        // E-0165 ⑥ 复核点：GameSaveSplashDialog = 第 [7] 项。
        assert_eq!(UI_FACTORY_TABLE[7].name, "GameSaveSplashDialog");
        assert_eq!(UI_FACTORY_TABLE[7].factory_va, 0x6f34_8310);
        assert_eq!(
            factory_by_name("GameResultDialog").unwrap().factory_va,
            0x6f34_8520
        );
        assert_eq!(
            factory_by_name("EscMenuMainPanel").unwrap().factory_va,
            0x6f34_7e90
        );
        assert!(factory_by_name("NoSuchDialog").is_none());
    }
}
