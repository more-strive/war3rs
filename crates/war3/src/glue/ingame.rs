//! 对局生命周期时序模型（`glue::ingame`，P2 纵向一刀·窗 1：装载 → CGameUI 构造 → 对局态）。
//!
//! 证据：E-0008（屏枚举 0..16 全表 `0=Title/1=Loading/2=MainMenuFrame/12=ScoreScreenFrame`
//! + `0x11` 无屏哨兵「切屏中态 / 构造初值 / 失败态」+ 增补「对局期枚举 0x11 属正常
//! 终态，对局 UI 归 CGameUI」）、E-0193（CGameUI ctor 消费机制：代码建帧主体 + 39 项
//! 注册表惰性按名建帧）、E-0206（装载链与事件源）、E-0228（装载分派 `FUN_6f2c4c30`
//! 三支与装载核旗标）、E-0177（离场：GOM → `SetScreen(0xc)` ScoreScreenFrame → 主
//! 菜单）、E-0126（SS 退场族内序「音频停 → … → SetScreen → 写 0x11」）、本窗 §13
//! 运行期时间线（离屏只读 45s：`2 → 1 → 0x11`，CGameUI 于 t=2.84s 尚在装载屏期内构造）。
//!
//! 本模块只做**时序结构**：把已落码的四个环节串成一条可断言的相位序列——
//! [`crate::mapload::loadchain_flow`]（装载分派）/ [`super::screenmgr`]（切屏）/
//! [`super::gameui`]（宿主判据，`judge` 单一入口不复制口径）/ [`super::gameover`]
//! （离场与结算屏分叉）。任一次探针采样序列可经 [`Lifecycle::absorb`] 回放进模型。
//!
//! 刀B 增补（2026-11-13）：暂停/恢复命令对（E-0213 面② + [`crate::camstate`]
//! 刀19 编排契约）与 GOM 结算段（E-0177 三 case → 离场链 → 结算屏 / SS 支，
//! [`super::gameover::settle`]）接入相位机——全链「装载 → 对局 → 暂停/恢复 →
//! 退出 → 结算 → 回主菜单」可断言静态时序；世界推进（tick 驱动）仍不在模型内。
//!
//! **边界（勿越）**：
//! 1. 不声称世界推进。§13.2 同跑四读数（`TempReplay.w3g` 尺寸 / CGameUI 区段差分 /
//!    ESC 与方向键 / 51 线程 CPU）全零 ⇒ 本机可验到的最高相位是 [`Phase::WaitWorld`]；
//!    [`Phase::Live`] 只能由他机或可见对照置入，本模块不自行推断。
//! 2. 采样跳步不算错误（20ms 级采样对秒级装载必然漏采），但必须记 [`Step::SkippedLoading`]，
//!    不许把「没采到」当成「没发生」——这是 §10 误判的原型错误。
//! 3. 屏 `0x11` 在对局中是**正常终态**（E-0008 增补），[`Phase::is_failure`] 恒为
//!    `false`；判定只能靠 [`super::gameui::judge`] 的 CGameUI 身份，不能靠屏号。

use crate::mapload::loadchain_flow::Branch;

/// 屏枚举常量（描述符表物理序，E-0008 事实行；此处只取生命周期用到的五项）。
pub mod screen {
    /// 标题屏（`0=Title`）——启动初值。
    pub const TITLE: u32 = 0;
    /// 装载屏（`1=Loading`）；对局装载全期在此屏内完成 CGameUI 构造。
    pub const LOADING: u32 = 1;
    /// 主菜单（`2=MainMenuFrame`）——glue 静置相位。
    pub const MAIN_MENU: u32 = 2;
    /// 结算屏（`12=ScoreScreenFrame`）；离场链第一跳。
    pub const SCORE_SCREEN: u32 = 12;
    /// 无屏哨兵（`0x11`；`setscreen::NO_SCREEN` 同值）——对局期正常终态。
    pub const NO_SCREEN: u32 = crate::glue::setscreen::NO_SCREEN;
}

/// 生命周期相位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// glue 静置：任一 glue 屏在位，CGameUI 未构造。
    Glue,
    /// 装载屏期（`1=Loading`）。CGameUI **可能已构造**——§13 实测 t=2.84s 即在此期
    /// 内构造完成，故本相位允许 `ui_built == true`（见 [`Lifecycle::ui_built_during_loading`]）。
    Loading,
    /// 已入对局：屏 `0x11` + CGameUI 在位，但世界未推进（本机实测上限）。
    WaitWorld,
    /// 世界推进中。**仅他机/可见对照可置入**，本模块不推断。
    Live,
    /// 离场中：GOM 已触发，正朝结算屏走（E-0177 离场链）。
    Ending,
    /// 结算屏（`12=ScoreScreenFrame`）。
    ScoreScreen,
    /// 已回 glue 主菜单（离场链闭环）。
    BackToGlue,
}

impl Default for Phase {
    /// 冷启初值 = glue 静置。
    fn default() -> Self {
        Phase::Glue
    }
}

impl Phase {
    /// 是否处「对局内」（构造级及以上）。
    pub fn is_in_game(self) -> bool {
        matches!(self, Phase::WaitWorld | Phase::Live)
    }

    /// **恒 `false`**：无屏哨兵 `0x11` 在对局中是正常终态（E-0008 增补），
    /// 相位本身不含失败语义；失败只能由调用方另行判定。
    pub fn is_failure(self) -> bool {
        false
    }

    /// 该相位下 glue 屏是否应为无屏哨兵。
    pub fn expects_absent_glue_screen(self) -> bool {
        matches!(self, Phase::WaitWorld | Phase::Live)
    }
}

/// [`Lifecycle::absorb`] 从采样中派生出的一个推进步。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// 装载屏激活（屏 `1`）。
    EnterLoading,
    /// **跳步**：首次见到的采样已是 CGameUI 在位，装载期未被采到。
    /// 记录而非报错——「没采到」不等于「没发生」。
    SkippedLoading,
    /// CGameUI 构造完成（判据经 [`super::gameui::judge`]）。
    ConstructUi,
    /// glue 转无屏哨兵，进入对局态。
    EnterNoScreen,
    /// 刀B：采样观测到暂停旗置起（judge 口径：`+0x25c`/`+0x260` 任一非 0）。
    PauseObserved,
    /// 刀B：采样观测到暂停旗清零。
    ResumeObserved,
}

/// 显式转移的顺序违例（编程错误，不是采样噪声）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Violation {
    /// 装载屏激活要求当前处于 glue 静置。
    NotGlue,
    /// 装载屏激活要求已记录装载分派（[`Lifecycle::dispatch`]）。
    NoDispatch,
    /// 重复装载分派。
    Dispatched,
    /// CGameUI 构造要求处于装载屏期。
    NotLoading,
    /// 重复构造。
    UiAlreadyBuilt,
    /// 转无屏哨兵要求 CGameUI 已构造（否则 `0x11` 只是切屏中态）。
    UiNotBuilt,
    /// 世界开始要求已入对局（[`Phase::WaitWorld`]）。
    NotWaitWorld,
    /// 世界开始要求镜头 / 小地图 / quickpos 三域全在位（[`super::gameui::judge`] 判据）。
    ObjectsNotReady,
    /// 离场要求已入对局。
    NotInGame,
    /// 进结算屏要求处于离场中。
    NotEnding,
    /// 回主菜单要求处于结算屏。
    NotScoreScreen,
    /// 刀B：暂停/恢复命令对只能在对局相位（WaitWorld/Live）发射。
    PauseNotInGame,
    /// 刀B：已暂停，不得重复发射暂停命令（命令对状态字节 1/2 配对；
    /// 切换钮按 `+0x170` 二选一，不连续同向——写方未证沿留，按配对语义建模）。
    AlreadyPaused,
    /// 刀B：未暂停，无恢复命令可发。
    NotPaused,
    /// 刀B：GOM 事件只能在离场中（Ending）相位接收（end_game 已触发 GOM 模态显）。
    GomNotEnding,
    /// 刀B：未知 GOM 事件码（接收侧消费码全集 = [`super::gameover::event::CONSUMED_CODES`]）。
    UnknownGomCode,
}

impl Violation {
    /// 违例说明（供断言消息与探针日志直用）。
    pub fn reason(self) -> &'static str {
        match self {
            Violation::NotGlue => "装载屏激活只能在 glue 静置相位",
            Violation::NoDispatch => "装载屏激活前须先有装载分派（E-0228）",
            Violation::Dispatched => "装载分派重复（每局一次）",
            Violation::NotLoading => "CGameUI 构造发生在装载屏期（§13 实测）",
            Violation::UiAlreadyBuilt => "CGameUI 已构造，不得重复构造",
            Violation::UiNotBuilt => "转 0x11 前 CGameUI 必须已构造，否则 0x11 只是切屏中态",
            Violation::NotWaitWorld => "世界开始只能在 WaitWorld 相位",
            Violation::ObjectsNotReady => "世界开始要求镜头/小地图/quickpos 三域全在位",
            Violation::NotInGame => "离场只能在已入对局相位",
            Violation::NotEnding => "进结算屏只能在离场中相位",
            Violation::NotScoreScreen => "回主菜单只能在结算屏相位",
            Violation::PauseNotInGame => "暂停/恢复命令对只能在对局相位（WaitWorld/Live）发射",
            Violation::AlreadyPaused => "已暂停：命令对状态字节 1/2 配对，不得重复暂停",
            Violation::NotPaused => "未暂停，无恢复命令可发",
            Violation::GomNotEnding => "GOM 事件只能在离场中（Ending）相位接收",
            Violation::UnknownGomCode => "未知 GOM 事件码（接收侧消费码全集 {0,1,2}）",
        }
    }
}

/// 一次探针采样的时序投影（最小时序集：屏号 + CGameUI 在位 + 三域就绪 + 暂停）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    /// 相对冷启的毫秒数。
    pub t_ms: u32,
    /// CGlueMgr 屏枚举（`DAT_6fbe5384+0x180`）。
    pub screen_enum: u32,
    /// CGameUI 是否在位且身份成立（[`super::gameui::judge`] 结论为 `InGame`）。
    pub ui_present: bool,
    /// 三对象域（镜头 `+0x254` / 小地图 `+0x3bc` / quickpos `+0x24c`）是否全在位。
    pub objects_ready: bool,
    /// 任一双零门暂停旗非 0（`+0x25c` / `+0x260`）。
    pub paused: bool,
}

impl Sample {
    /// 由一次只读读数组装；`ui_present`/`objects_ready`/`paused` **一律经
    /// [`super::gameui::judge`] 推出**，不在本模块另立口径。
    pub fn from_reading(t_ms: u32, reading: &super::gameui::InGameReading) -> Self {
        use super::gameui::Verdict;
        match super::gameui::judge(reading) {
            Verdict::InGame {
                paused,
                objects_ready,
                ..
            } => Sample {
                t_ms,
                screen_enum: reading.screen_enum,
                ui_present: true,
                objects_ready,
                paused,
            },
            Verdict::NotInGame { .. } => Sample {
                t_ms,
                screen_enum: reading.screen_enum,
                ui_present: false,
                objects_ready: false,
                paused: false,
            },
        }
    }
}

/// 本机 §13 实测时间线（`instA` + `-window -opengl -loadfile (8)Battleground.w3m`，
/// 离屏只读，20ms 级采样取四次转折点；TSV 在外部工作区不入仓）。
///
/// 关键读数是第三行：**`t=2840ms` 时屏仍是 `1=Loading`，CGameUI 已构造** ——
/// 装载屏与对局 UI 构造重叠，「屏 1 只属 glue 装载」的理解过窄（E-0206 增补①）。
///
/// 三域就绪一栏一律 `false`：本轮只采了单例指针与 RTTI，未同时采三域，
/// **不填未测值**。
pub const OBSERVED_LOAD_TO_GAME: [Sample; 4] = [
    Sample {
        t_ms: 1130,
        screen_enum: screen::MAIN_MENU,
        ui_present: false,
        objects_ready: false,
        paused: false,
    },
    Sample {
        t_ms: 2270,
        screen_enum: screen::LOADING,
        ui_present: false,
        objects_ready: false,
        paused: false,
    },
    Sample {
        t_ms: 2840,
        screen_enum: screen::LOADING,
        ui_present: true,
        objects_ready: false,
        paused: false,
    },
    Sample {
        t_ms: 5120,
        screen_enum: screen::NO_SCREEN,
        ui_present: true,
        objects_ready: false,
        paused: false,
    },
];

/// 对局生命周期（headless 状态机）。
#[derive(Debug, Clone, Default)]
pub struct Lifecycle {
    phase: Phase,
    ui_built: bool,
    objects_ready: bool,
    paused: bool,
    dispatched: Option<Branch>,
    trace: Vec<u32>,
    ui_built_during_loading: bool,
    constructed_at_ms: Option<u32>,
    /// 刀B：入对局时的相位（WaitWorld/Live）——GOM case0 模态回退的目标。
    in_game_phase: Option<Phase>,
    /// 刀B：暂停/恢复命令发射记录（显式 API 路径；采样路径只翻旗不发射）。
    pause_emits: Vec<PauseEmit>,
}

impl Lifecycle {
    /// 冷启初态：glue 静置、未分派。
    pub fn new() -> Self {
        Lifecycle {
            phase: Phase::Glue,
            ..Default::default()
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn ui_built(&self) -> bool {
        self.ui_built
    }

    pub fn objects_ready(&self) -> bool {
        self.objects_ready
    }

    pub fn paused(&self) -> bool {
        self.paused
    }

    /// 装载分派支（`None`=尚未分派；[`Branch::Idle`] 为合法分派结果=不起装载）。
    pub fn dispatched(&self) -> Option<Branch> {
        self.dispatched
    }

    /// 见过的 glue 屏序列（相邻去重，保序）。
    pub fn trace(&self) -> &[u32] {
        &self.trace
    }

    /// CGameUI 是否**在装载屏期内**构造完成（§13 实测形态；`false` 表示采样漏掉装载期）。
    pub fn ui_built_during_loading(&self) -> bool {
        self.ui_built_during_loading
    }

    /// 构造时刻（毫秒；仅采样路径能填）。
    pub fn constructed_at_ms(&self) -> Option<u32> {
        self.constructed_at_ms
    }

    fn record(&mut self, screen_enum: u32) {
        if self.trace.last() != Some(&screen_enum) {
            self.trace.push(screen_enum);
        }
    }

    /// 装载分派（`FUN_6f2c4c30` 三支，E-0228）。每局一次。
    pub fn dispatch(&mut self, branch: Branch) -> Result<(), Violation> {
        if self.phase != Phase::Glue {
            return Err(Violation::NotGlue);
        }
        if self.dispatched.is_some() {
            return Err(Violation::Dispatched);
        }
        self.dispatched = Some(branch);
        Ok(())
    }

    /// 装载屏激活（屏 `1=Loading`）。
    pub fn enter_loading(&mut self) -> Result<(), Violation> {
        if self.phase != Phase::Glue {
            return Err(Violation::NotGlue);
        }
        if matches!(self.dispatched, None | Some(Branch::Idle)) {
            return Err(Violation::NoDispatch);
        }
        self.phase = Phase::Loading;
        self.record(screen::LOADING);
        Ok(())
    }

    /// CGameUI 构造完成（`FUN_6f349fa0`；E-0193 消费机制 = 代码建帧主体 + 39 项
    /// 注册表惰性按名建帧）。要求处于装载屏期——这是 §13 实测的时序，不是推断。
    pub fn construct_ui(&mut self) -> Result<(), Violation> {
        if self.phase != Phase::Loading {
            return Err(Violation::NotLoading);
        }
        if self.ui_built {
            return Err(Violation::UiAlreadyBuilt);
        }
        self.ui_built = true;
        self.ui_built_during_loading = true;
        Ok(())
    }

    /// 三对象域就绪（由 [`Sample::objects_ready`] 或显式探针结论置入）。
    pub fn mark_objects_ready(&mut self, ready: bool) {
        self.objects_ready = ready;
    }

    /// glue 转无屏哨兵 `0x11`，入对局。
    ///
    /// 前置：CGameUI 已构造——否则 `0x11` 只是 E-0008 记的「切屏中态 / 构造初值 /
    /// 失败态」之一，不能当入局。
    pub fn enter_no_screen(&mut self) -> Result<(), Violation> {
        if !self.ui_built {
            return Err(Violation::UiNotBuilt);
        }
        if self.phase != Phase::Loading {
            return Err(Violation::NotLoading);
        }
        self.phase = Phase::WaitWorld;
        self.in_game_phase = Some(Phase::WaitWorld); // 刀B：GOM 模态回退目标
        self.record(screen::NO_SCREEN);
        Ok(())
    }

    /// 世界开始（装载核旗标折叠 + 世界启动旗，E-0228）。
    ///
    /// 要求三域全在位——`gameui::judge` 的 `objects_ready` 口径，不另判。
    pub fn world_start(&mut self) -> Result<(), Violation> {
        if self.phase != Phase::WaitWorld {
            return Err(Violation::NotWaitWorld);
        }
        if !self.objects_ready {
            return Err(Violation::ObjectsNotReady);
        }
        self.phase = Phase::Live;
        self.in_game_phase = Some(Phase::Live); // 刀B：GOM 模态回退目标
        Ok(())
    }

    /// 离场触发（GOM 模态显，E-0177 触发链 `FUN_6f1c2a10 → FUN_6f1c2a90`）。
    ///
    /// 录像路不分叉出结果框，直 `SetScreen` + 拆卸（E-0177）；
    /// 本模型只走「有 GOM」这一支。
    pub fn end_game(&mut self) -> Result<(), Violation> {
        if !self.phase.is_in_game() {
            return Err(Violation::NotInGame);
        }
        self.phase = Phase::Ending;
        Ok(())
    }

    /// 结算屏（`SetScreen(ECX=0xc)`，E-0177 离场链 asm 定案）。
    pub fn enter_score_screen(&mut self) -> Result<(), Violation> {
        if self.phase != Phase::Ending {
            return Err(Violation::NotEnding);
        }
        self.phase = Phase::ScoreScreen;
        self.record(screen::SCORE_SCREEN);
        Ok(())
    }

    /// 回 glue 主菜单（SS 退场族收尾：音频停 → … → SetScreen → 写 `0x11`，E-0126）。
    pub fn return_to_menu(&mut self) -> Result<(), Violation> {
        if self.phase != Phase::ScoreScreen {
            return Err(Violation::NotScoreScreen);
        }
        self.phase = Phase::BackToGlue;
        self.record(screen::MAIN_MENU);
        Ok(())
    }

    /// 把一次采样吸进模型，返回从这次采样里派生出的推进步。
    ///
    /// 只做**采样可支撑**的推进；跳步不报错但记 [`Step::SkippedLoading`]。
    /// 刀B：对局相位内暂停旗翻转（judge 口径）派生 [`Step::PauseObserved`]/
    /// [`Step::ResumeObserved`]——观测步不发射命令（发射=显式 API 专属）。
    pub fn absorb(&mut self, s: &Sample) -> Vec<Step> {
        let mut steps = Vec::new();
        let was_paused = self.paused;
        self.paused = s.paused;

        // 阶段一：屏相位推进（glue 静置 → 装载屏期）。
        if self.phase == Phase::Glue {
            self.record(s.screen_enum);
            if !s.ui_present && s.screen_enum == screen::LOADING {
                self.phase = Phase::Loading;
                steps.push(Step::EnterLoading);
            } else if s.ui_present {
                // 装载期未被采到：直接推进到 Loading 并标记跳步。
                self.phase = Phase::Loading;
                steps.push(Step::SkippedLoading);
            }
        }

        // 阶段二：装载屏期内的构造与转无屏（含上面跳步进来的情形）。
        if self.phase == Phase::Loading {
            if s.ui_present && !self.ui_built {
                let skipped = steps.contains(&Step::SkippedLoading);
                if self.construct_ui().is_ok() {
                    // 跳步路径下没观测到「屏仍在装载」的样本，不得声称重叠。
                    if skipped {
                        self.ui_built_during_loading = false;
                    }
                    self.constructed_at_ms = Some(s.t_ms);
                    steps.push(Step::ConstructUi);
                }
            }
            if s.ui_present {
                self.objects_ready = s.objects_ready;
            }
            if self.ui_built && s.screen_enum == screen::NO_SCREEN {
                self.record(s.screen_enum);
                if self.enter_no_screen().is_ok() {
                    steps.push(Step::EnterNoScreen);
                }
            }
        }

        // 阶段三：对局内（无屏哨兵属正常终态，只更新对象域与迹）。
        if self.phase.is_in_game() {
            if s.ui_present {
                self.objects_ready |= s.objects_ready;
            }
            self.record(s.screen_enum);
        }

        // 离场三相位只由显式 API 推进（采样不带离场信号）。
        // 刀B：对局相位内的暂停旗翻转观测（非对局相位不判——judge 的 paused
        // 口径只在 InGame 结论下有意义）。
        if self.phase.is_in_game() {
            if !was_paused && self.paused {
                steps.push(Step::PauseObserved);
            } else if was_paused && !self.paused {
                steps.push(Step::ResumeObserved);
            }
        }
        steps
    }
}

/// 回放 §13 实测时间线，返回终态与全部派生步。
pub fn replay_observed() -> (Lifecycle, Vec<Step>) {
    let mut lc = Lifecycle::new();
    let mut all = Vec::new();
    for s in OBSERVED_LOAD_TO_GAME.iter() {
        all.extend(lc.absorb(s));
    }
    (lc, all)
}

// ───────── 刀B 追加段（2026-11-13）：暂停/恢复 + GOM 结算段接线 ─────────
//
// 证据（在库，零新取证）：
// - **E-0213 面②/面四**：暂停-恢复命令对 `CNetCommandPause/Unpause` 命令码
//   **0xa0001/0xa0002**（FUN_6f3a53b0 汇编定案）、构造形状 `+8=命令码、
//   +0x14=状态字节（1=暂停/2=恢复）`、发送核 FUN_6f27df60/FUN_6f3496b0、
//   四暂停入口写 `CGameUI+0x25c=1`、引擎旗标 `+0x22bc` 翻转形（FUN_6f30eb20）；
//   刀19 编排契约（[`crate::camstate`]：HostModel 12 站=暂停四+会话带二+
//   恢复四+中枢+切换钮，发送核/写站全表）；暂停冻结=平移 tick 全链门静态锚
//   （E-0213 面四）——运行期逐帧行为未证，本段不建 tick 模型。
// - **E-0167/E-0192**（ESC 三 Panel 状态机）：对局内暂停 UI 入口 =
//   EscMenuMainPanel case0 `PauseButton` → `FUN_6f3a53b0` 切换钮
//   （[`crate::glue::cases::ESC_MAIN_CASES`] 首行；`+0x170` 翻转二选一）。
// - **E-0177/E-0196/E-0126**（结算段）：GOM 三 case → 离场链 →
//   `SetScreen(0xc)` 结算屏 / SS 退场族 + `0x11` 哨兵 → 主菜单——
//   步序与终局投影单一源 = [`super::gameover::settle`]。
//
// 边界（勿越）：
// 1. 暂停宿主门极性业务语义（E-0213 未决——`6f30e9a0()` 等活门哪支触发
//    未定谳）不猜：本段只录命令对发射与可观测旗（judge 的 `+0x25c`/`+0x260`
//    口径），不声称分支条件；
// 2. case1 通道通知后的离场投递方未证（E-0177 未决①）——模型停在
//    [`SettleResult::Held`]，离场只经显式 case2 驱动（接收侧在档）；
// 3. 世界推进（Live 相位 tick）不在本段——暂停冻结只登记静态锚。

/// 暂停/恢复命令发射记录（E-0213 面② 定案：`+8=命令码`、`+0x14=状态字节`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PauseEmit {
    /// 命令码（`camstate::CMD_PAUSE`=0xa0001 / `camstate::CMD_UNPAUSE`=0xa0002）。
    pub cmd: u32,
    /// 状态字节（1=暂停 / 2=恢复；FUN_6f3a53b0 栈构定案）。
    pub state_byte: u8,
    /// 发送核 VA（暂停 `FUN_6f27df60` / 恢复 `FUN_6f3496b0`）。
    pub send_core_va: u32,
}

/// 暂停命令发射（canon；常量单一源 = [`crate::camstate`]）。
pub const PAUSE_EMIT: PauseEmit = PauseEmit {
    cmd: crate::camstate::CMD_PAUSE,
    state_byte: crate::camstate::PAUSE_STATE_PAUSE,
    send_core_va: crate::camstate::pause_vtables::FN_SEND_PAUSE,
};

/// 恢复命令发射（canon）。
pub const RESUME_EMIT: PauseEmit = PauseEmit {
    cmd: crate::camstate::CMD_UNPAUSE,
    state_byte: crate::camstate::PAUSE_STATE_RESUME,
    send_core_va: crate::camstate::pause_vtables::FN_SEND_UNPAUSE,
};

/// GOM 结算段的相位投影结果（步序单一源 = [`super::gameover::settle`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleResult {
    /// 离场链 `SetScreen(0xc)` 支：已入结算屏。
    ScoreScreen,
    /// 离场链 SS 退场族支（`exit_flag==0`）：已直收回主菜单（不经结算屏）。
    BackToGlue,
    /// case0 模态回退：弹模态栈回对局（返回原对局相位）。
    RestoredToGame(Phase),
    /// 相位保持：NoAction（档内无附加动作）或通道通知后续未证（E-0177 未决①）。
    /// 载荷为保持说明（[`super::gameover::HELD_*`]）。
    Held(&'static str),
}

impl Lifecycle {
    /// 刀B：暂停/恢复命令发射记录（显式 API 路径全录，保序）。
    pub fn pause_emits(&self) -> &[PauseEmit] {
        &self.pause_emits
    }

    /// 刀B：入对局时的相位（WaitWorld/Live；GOM case0 模态回退目标）。
    pub fn in_game_phase(&self) -> Option<Phase> {
        self.in_game_phase
    }

    /// 刀B：暂停（发射 `CNetCommandPause` 0xa0001 / 状态字节 1）。
    ///
    /// 前置：对局相位（WaitWorld/Live——[`Phase::is_in_game`]）；未暂停。
    /// 重复暂停拒绝：命令对状态字节 1/2 配对 + 切换钮按 `+0x170` 二选一
    /// 不连续同向（写方未证沿留——按配对语义建模，见 Violation::AlreadyPaused）。
    /// 效果面登记（不判分支条件）：四暂停入口支内「发暂停 + `CGameUI+0x25c=1`」、
    /// 引擎旗标 `+0x22bc` 翻转形（[`crate::camstate::pause_flag_flip`]）。
    pub fn pause(&mut self) -> Result<PauseEmit, Violation> {
        if !self.phase.is_in_game() {
            return Err(Violation::PauseNotInGame);
        }
        if self.paused {
            return Err(Violation::AlreadyPaused);
        }
        self.paused = true;
        self.pause_emits.push(PAUSE_EMIT);
        Ok(PAUSE_EMIT)
    }

    /// 刀B：恢复（发射 `CNetCommandUnpause` 0xa0002 / 状态字节 2）。
    ///
    /// 前置：已暂停。观测口径与 judge 一致（旗清零即恢复）。
    pub fn resume(&mut self) -> Result<PauseEmit, Violation> {
        if !self.paused {
            return Err(Violation::NotPaused);
        }
        self.paused = false;
        self.pause_emits.push(RESUME_EMIT);
        Ok(RESUME_EMIT)
    }

    /// 刀B：GOM 事件驱动的结算段（E-0177 §G1 三 case → 离场链 → 终局）。
    ///
    /// 前置：[`Phase::Ending`]（[`Lifecycle::end_game`] 已触发 GOM 模态显）。
    /// 步序/分叉/终局 = [`super::gameover::settle`]（判据单一源）；
    /// 相位投影：离场链 `exit_flag!=0` → 结算屏（记 0xc）；`==0` → SS 退场族
    /// 直收回主菜单（记主菜单屏，不经 0xc）；case0 模态回退 → 回
    /// [`Lifecycle::in_game_phase`]（GOM 属对局内模态，不经 SetScreen——
    /// Ending 相位不记屏迹，回退亦不新增迹项）。
    ///
    /// 暂停旗随离场链清零（模型簿记：离场链含 glue 复位 `FUN_6f2c0920(0)`，
    /// 离场后对局旗域不可再读——非引擎时序断言）。
    pub fn gom_event(
        &mut self,
        code: u32,
        decided: bool,
        exit_flag: u32,
    ) -> Result<SettleResult, Violation> {
        use super::gameover::{self, SettleTerminal};
        if self.phase != Phase::Ending {
            return Err(Violation::GomNotEnding);
        }
        let s = gameover::settle(code, decided, exit_flag).ok_or(Violation::UnknownGomCode)?;
        match s.terminal {
            SettleTerminal::ScoreScreen => {
                self.phase = Phase::ScoreScreen;
                self.record(screen::SCORE_SCREEN);
                self.paused = false;
                Ok(SettleResult::ScoreScreen)
            }
            SettleTerminal::BackToGlue => {
                self.phase = Phase::BackToGlue;
                self.record(screen::MAIN_MENU);
                self.paused = false;
                Ok(SettleResult::BackToGlue)
            }
            SettleTerminal::RestoreToGame => {
                let back = self.in_game_phase.unwrap_or(Phase::WaitWorld);
                self.phase = back;
                Ok(SettleResult::RestoredToGame(back))
            }
            SettleTerminal::HoldNoAction => Ok(SettleResult::Held(gameover::HELD_NO_ACTION)),
            SettleTerminal::HoldChannelNotify => {
                Ok(SettleResult::Held(gameover::HELD_CHANNEL_NOTIFY))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observed_timeline_lands_on_wait_world() {
        let (lc, steps) = replay_observed();
        assert_eq!(lc.phase(), Phase::WaitWorld);
        assert!(lc.ui_built());
        // 第三行（屏仍是 Loading、CGameUI 已在位）= 装载屏与构造重叠的实证。
        assert!(lc.ui_built_during_loading());
        assert_eq!(lc.constructed_at_ms(), Some(2840));
        assert_eq!(
            lc.trace(),
            &[screen::MAIN_MENU, screen::LOADING, screen::NO_SCREEN]
        );
        assert_eq!(
            steps,
            vec![Step::EnterLoading, Step::ConstructUi, Step::EnterNoScreen]
        );
    }

    #[test]
    fn sampling_gap_is_recorded_not_error() {
        // 首采即 CGameUI 在位：装载期漏采 → 记跳步，不报错。
        let mut lc = Lifecycle::new();
        let s = Sample {
            t_ms: 40,
            screen_enum: screen::NO_SCREEN,
            ui_present: true,
            objects_ready: false,
            paused: false,
        };
        let steps = lc.absorb(&s);
        assert_eq!(steps[0], Step::SkippedLoading);
        assert!(!lc.ui_built_during_loading());
        assert_eq!(lc.phase(), Phase::WaitWorld);
    }

    #[test]
    fn no_screen_requires_ui_built() {
        // 0x11 在切屏中态也出现，无 CGameUI 时不得当入局。
        let mut lc = Lifecycle::new();
        lc.dispatch(Branch::Map).unwrap();
        lc.enter_loading().unwrap();
        assert_eq!(lc.enter_no_screen(), Err(Violation::UiNotBuilt));
        assert_eq!(lc.phase(), Phase::Loading);
    }

    #[test]
    fn construct_requires_loading_phase() {
        let mut lc = Lifecycle::new();
        assert_eq!(lc.construct_ui(), Err(Violation::NotLoading));
        lc.dispatch(Branch::Map).unwrap();
        assert_eq!(lc.construct_ui(), Err(Violation::NotLoading));
        lc.enter_loading().unwrap();
        assert!(lc.construct_ui().is_ok());
        assert_eq!(lc.construct_ui(), Err(Violation::UiAlreadyBuilt));
    }

    #[test]
    fn loading_requires_dispatch() {
        let mut lc = Lifecycle::new();
        assert_eq!(lc.enter_loading(), Err(Violation::NoDispatch));
        lc.dispatch(Branch::Idle).unwrap();
        assert_eq!(lc.enter_loading(), Err(Violation::NoDispatch));
        assert_eq!(lc.dispatch(Branch::Map), Err(Violation::Dispatched));
    }

    #[test]
    fn world_start_requires_objects() {
        let (mut lc, _) = replay_observed();
        assert_eq!(lc.phase(), Phase::WaitWorld);
        // §13.2 四读数全零 ⇒ 本机不得自行置 Live。
        assert_eq!(lc.world_start(), Err(Violation::ObjectsNotReady));
        lc.mark_objects_ready(true);
        assert!(lc.world_start().is_ok());
        assert_eq!(lc.phase(), Phase::Live);
    }

    #[test]
    fn exit_chain_order_is_enforced() {
        let (mut lc, _) = replay_observed();
        assert_eq!(lc.enter_score_screen(), Err(Violation::NotEnding));
        assert_eq!(lc.return_to_menu(), Err(Violation::NotScoreScreen));
        lc.end_game().unwrap();
        assert_eq!(lc.phase(), Phase::Ending);
        lc.enter_score_screen().unwrap();
        assert_eq!(lc.phase(), Phase::ScoreScreen);
        lc.return_to_menu().unwrap();
        assert_eq!(lc.phase(), Phase::BackToGlue);
        assert_eq!(lc.trace().last(), Some(&screen::MAIN_MENU));
    }

    #[test]
    fn absent_glue_screen_is_never_a_failure() {
        // E-0008 增补：0x11 在对局期属正常终态。
        for p in [Phase::WaitWorld, Phase::Live, Phase::Loading, Phase::Glue] {
            assert!(!p.is_failure(), "{p:?} 不应被判失败");
        }
        assert!(Phase::WaitWorld.expects_absent_glue_screen());
        assert!(!Phase::Loading.expects_absent_glue_screen());
    }

    #[test]
    fn sample_from_reading_uses_judge_single_entry() {
        // 与 gameui::judge 同口径：单例空 → 不在位；RTTI 不符 → 不在位。
        let mut r = super::super::gameui::InGameReading {
            screen_enum: screen::NO_SCREEN,
            cgameui: 0,
            rtti: None,
            camera: 0,
            minimap: 0,
            quickpos: 0,
            pause_a: 0,
            pause_b: 0,
        };
        let s = Sample::from_reading(1, &r);
        assert!(!s.ui_present);
        r.cgameui = 0x1d4a_0c88;
        r.rtti = Some(".?AVCFrame@@".to_string());
        assert!(!Sample::from_reading(2, &r).ui_present);
        r.rtti = Some(super::super::gameui::targets::RTTI_NAME.to_string());
        let s = Sample::from_reading(3, &r);
        assert!(s.ui_present);
        assert!(!s.objects_ready, "三域全零不得判就绪");
        r.camera = 1;
        r.minimap = 1;
        r.quickpos = 1;
        r.pause_a = 1;
        let s = Sample::from_reading(4, &r);
        assert!(s.objects_ready);
        assert!(s.paused);
    }
}
