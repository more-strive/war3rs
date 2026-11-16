//! Live 相位进入契约（观测门，2026-11-14 会话窗·纯消费零新取证）。
//!
//! 任务面：把 [`crate::game_session::GameSession`] 从 WaitWorld 推进到
//! **有证据约束的 Live 最小状态**。本模块是「Live 进入观测门」：
//! Live 不由模型自行推断，只能凭**外部观测注入**（来源纪律在库）。
//!
//! 证据（全部在库，零新 REA job）：
//! - **进入转移单一源**=[`crate::glue::ingame::Lifecycle::world_start`]：
//!   前置 WaitWorld + 三对象域全在位（`glue::gameui::judge` 的
//!   `objects_ready` 口径：镜头 `CGameUI+0x254`〔E-0184/E-0213 面②同值
//!   双证〕/ 小地图 `+0x3bc` / quickpos `+0x24c`〔E-0193 ctor 域锚〕）。
//! - **引擎在局判据**（观测完备性字段，E-0213 面三 canon=`crate::camstate`）：
//!   状态对象 `+0x610==1`（FUN_6f30e9a0——「全体消费门的在局判定」）；
//!   状态 tag `+0x2288 ∉ {NONE, POOL}`（FUN_6f30e910「对局活」）。
//! - **来源纪律（本刀红线）**：E-0206 末增补——CGameUI 构造完成后世界计时
//!   未启动，断点位于「构造完成 → 世界开始计时」之间，本机只读到断点位置、
//!   读不到断点原因；E-0104 增补——「环翻转=世界推进」判据**证伪**（同跑四
//!   读数全零而环在变，环只反映泵存活），本机能力上限定格「构造级」
//!   （=WaitWorld）。⇒ **Live 只能由他机探针 / 可见对照 / 用户证言置入**；
//!   本机自观测与 headless 模型自身一律拒绝（[`ObservationSource::HeadlessSelf`]）。
//!
//! 边界（勿越）：
//! 1. 本模块是**观测记录面与门**，不是「真实对局进入条件」的充分性声明——
//!    四字段全真是「观测完备」（与引擎自身判据一致），引擎侧完整进入序
//!    （装载核旗标折叠之后到世界时钟启动之间的全部环节）静态未闭、不猜；
//! 2. 不含世界推进内容：Live 之后没有 tick/单位/战斗规则模型（任务禁止
//!    伪造；[`crate::game_session::pending_items`] 在册 Unsupported）；
//! 3. 不把 headless 状态模型宣称为真实游戏运行——Live 置入即「外部观测
//!    记录被接受」，相位与簿记之外零运行期声明。

use crate::camstate;
use crate::glue::ingame::Lifecycle;

/// Live 观测来源（进入纪律：本机自观测不得置 Live——E-0206/E-0104 定谳）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationSource {
    /// 他机只读探针（离屏读数在他机采集；本机探针通道已随 2026-11-13
    /// 禁跑令失效，见 AGENTS.md 时间线）。
    OtherMachineProbe,
    /// 可见对照（窗口可见的真机运行观察；K2 帧面同源通道）。
    VisibleCounterpart,
    /// 用户证言（用户当面确认世界已推进）。
    UserAttestation,
    /// **记录流开战链**（e0231n 取证班廿一）：0x1b GameStart 记录→世界启动
    /// 成功+UI 已建+`[env+0x610]` latch——引擎内真实输入转移，非外部观测
    /// 亦非模型自推断（与 [`ObservationSource::HeadlessSelf`] 判据不同：
    /// 门字段全部来自记录流/世界启动编排，模型不造值）。
    ChainGameStart,
    /// 本机/模型自观测（headless 模型自身或本机离屏探针）——**Live 进入
    /// 拒绝**：本机四读数全零（E-0206/E-0104），「构造完成→世界计时」
    /// 断点原因本机不可读。
    HeadlessSelf,
}

impl ObservationSource {
    /// 是否可作为 Live 进入的观测来源。
    pub fn may_enter_live(self) -> bool {
        !matches!(self, ObservationSource::HeadlessSelf)
    }

    /// 来源标签（断言/日志直用）。
    pub fn label(self) -> &'static str {
        match self {
            ObservationSource::OtherMachineProbe => "他机只读探针",
            ObservationSource::VisibleCounterpart => "可见对照",
            ObservationSource::UserAttestation => "用户证言",
            ObservationSource::ChainGameStart => "记录流开战链",
            ObservationSource::HeadlessSelf => "本机/模型自观测",
        }
    }
}

/// Live 进入观测（一次外部观测的完备性记录；字段=引擎自身判据，非充分条件）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveObservation {
    /// 观测时刻（相对冷启毫秒；来源方时基，模型不换算）。
    pub t_ms: u32,
    /// 观测来源（见 [`ObservationSource`]）。
    pub source: ObservationSource,
    /// 三对象域全在位（`glue::gameui::judge` `objects_ready` 口径：
    /// 镜头 `+0x254`/小地图 `+0x3bc`/quickpos `+0x24c` 全非零）。
    pub objects_ready: bool,
    /// 状态对象 `+0x610 == 1`（FUN_6f30e9a0——全体消费门的在局判定，
    /// E-0213 面三；偏移 canon=[`STATE_IN_GAME_OFFSET`]）。
    pub in_game_mode: bool,
    /// 状态 tag 原始 dword（`+0x2288`；经 [`camstate::state_tag_alive`]
    /// 判「对局活」——FUN_6f30e910：`!=NONE ∧ !=POOL`。raw 透出不预判
    /// 业务语义；偏移 canon=[`STATE_TAG_OFFSET`]）。
    pub state_tag: u32,
}

/// 观测域偏移 canon（单一源=[`camstate::state_field`]；此处重导出锚定，
/// camstate 勘误时本模块编译面联动）。
pub const STATE_IN_GAME_OFFSET: u32 = camstate::state_field::IN_GAME;
pub const STATE_TAG_OFFSET: u32 = camstate::state_field::TAG;

/// Live 进入拒因（门级失败；相位机序违例另包 [`LiveEntryError::PhaseMachine`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveEntryError {
    /// 本机/模型自观测不得置 Live（E-0206 断点纪律 + E-0104 环判据证伪）。
    HeadlessSelfSource,
    /// 三对象域未全在位（judge 口径——[`crate::glue::ingame::Violation::ObjectsNotReady`] 同据）。
    ObjectsNotReady,
    /// `+0x610 != 1`：引擎在局判定不成立（FUN_6f30e9a0）。
    NotInGameMode,
    /// `+0x2288 ∈ {NONE, POOL}`：状态 tag 非活（FUN_6f30e910）。
    StateTagNotAlive { tag: u32 },
    /// 相位机序违例（如非 WaitWorld / 已 Live——`world_start` 的
    /// [`crate::glue::ingame::Violation`] reason 透传）。
    PhaseMachine(&'static str),
}

impl LiveEntryError {
    /// 拒因说明（断言消息/日志直用；每条带证据锚）。
    pub fn reason(&self) -> String {
        match self {
            LiveEntryError::HeadlessSelfSource => {
                "本机/模型自观测不得置 Live（E-0206：构造完成→世界计时断点原因\
                 本机不可读；E-0104：环判据证伪，本机上限=构造级）"
                    .into()
            }
            LiveEntryError::ObjectsNotReady => {
                "三对象域未全在位（judge 口径：镜头+0x254/小地图+0x3bc/\
                 quickpos+0x24c）"
                    .into()
            }
            LiveEntryError::NotInGameMode => {
                format!("状态对象 +0x{STATE_IN_GAME_OFFSET:x} != 1（FUN_6f30e9a0 在局判定不成立）")
            }
            LiveEntryError::StateTagNotAlive { tag } => format!(
                "状态 tag +0x{STATE_TAG_OFFSET:x}=0x{tag:08x} ∈ {{NONE, POOL}}\
                 （FUN_6f30e910「对局活」不成立）"
            ),
            LiveEntryError::PhaseMachine(r) => format!("相位机违例：{r}"),
        }
    }
}

/// Live 进入登记（成功后被 [`crate::game_session::GameSession`] 簿记的记录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveEntryRecord {
    /// 观测时刻（透传 [`LiveObservation::t_ms`] / 记录流帧时刻）。
    pub t_ms: u32,
    /// 观测来源。
    pub source: ObservationSource,
    /// 进入时状态 tag 原始 dword（审计面；None=未观测——记录流路 tag 来源
    /// 未证，不造值）。
    pub state_tag: Option<u32>,
}

/// 记录流开战链的 Live 门读数（e0231n；字段全部来自引擎内真实输入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainObservation {
    /// 世界启动请求所在帧时间戳（ms，显式输入）。
    pub t_ms: u32,
    /// 世界启动编排已过终门（FUN_6f1c5bb0——`WorldRuntime::world_started`）。
    pub world_initialized: bool,
    /// CGameUI 构造域已建（glue 相位机 `ui_built`；E-0193 ctor 时序）。
    pub ui_built: bool,
    /// `[env+0x610]`（0x10/0x15 段 B latch 写方 0x6f309c07）。
    pub in_game_0610: i32,
    /// 状态 tag `[env+0x2288]`（None=未观测——不参与门）。
    pub state_tag: Option<u32>,
}

/// 记录流 Live 门拒因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainLiveError {
    /// 世界启动编排未过终门。
    WorldNotInitialized,
    /// CGameUI 构造域未建（ui_built=false）。
    UiNotBuilt,
    /// `[env+0x610] != 1`（latch 未置/未在局）。
    NotInGameMode { value: i32 },
    /// tag 已观测且 ∈ {NONE, POOL}（FUN_6f30e910 不成立）。
    StateTagNotAlive { tag: u32 },
    /// 相位机序违例（非 WaitWorld/已 Live——`world_start` 透传）。
    PhaseMachine(&'static str),
}

impl ChainLiveError {
    /// 拒因说明（断言消息/日志直用；每条带证据锚）。
    pub fn reason(&self) -> String {
        match self {
            ChainLiveError::WorldNotInitialized => {
                "世界启动编排未过终门（FUN_6f1c5bb0 十三段——WorldRuntime::world_started=false）"
                    .into()
            }
            ChainLiveError::UiNotBuilt => {
                "CGameUI 构造域未建（glue ui_built=false——E-0193 ctor 时序）".into()
            }
            ChainLiveError::NotInGameMode { value } => format!(
                "状态对象 +0x{STATE_IN_GAME_OFFSET:x}={value} != 1（latch 未置；\
                 0x6f309c07 写方未触发）"
            ),
            ChainLiveError::StateTagNotAlive { tag } => format!(
                "状态 tag +0x{STATE_TAG_OFFSET:x}=0x{tag:08x} ∈ {{NONE, POOL}}\
                 （FUN_6f30e910「对局活」不成立）"
            ),
            ChainLiveError::PhaseMachine(r) => format!("相位机违例：{r}"),
        }
    }
}

/// 纯门求值（无副作用；先判来源，再判三个引擎判据字段——
/// 检查序即报告序，测试按此真值表）。
pub fn evaluate(obs: &LiveObservation) -> Result<(), LiveEntryError> {
    if !obs.source.may_enter_live() {
        return Err(LiveEntryError::HeadlessSelfSource);
    }
    if !obs.objects_ready {
        return Err(LiveEntryError::ObjectsNotReady);
    }
    if !obs.in_game_mode {
        return Err(LiveEntryError::NotInGameMode);
    }
    if !camstate::state_tag_alive(obs.state_tag) {
        return Err(LiveEntryError::StateTagNotAlive { tag: obs.state_tag });
    }
    Ok(())
}

/// 对一台相位机执行 Live 进入（门求值 → `mark_objects_ready` →
/// [`Lifecycle::world_start`]——转移单一源，不并轨第二实现）。
///
/// 门通过即以观测值置 `objects_ready` 后走 `world_start`；相位机前置
/// （WaitWorld）由 `world_start` 自带校验兜底，违例包成
/// [`LiveEntryError::PhaseMachine`]。
pub fn enter_live(
    lifecycle: &mut Lifecycle,
    obs: LiveObservation,
) -> Result<LiveEntryRecord, LiveEntryError> {
    evaluate(&obs)?;
    lifecycle.mark_objects_ready(obs.objects_ready);
    lifecycle
        .world_start()
        .map_err(|v| LiveEntryError::PhaseMachine(v.reason()))?;
    Ok(LiveEntryRecord {
        t_ms: obs.t_ms,
        source: obs.source,
        state_tag: Some(obs.state_tag),
    })
}

/// 记录流 Live 门纯求值（检查序=报告序；tag 仅在已观测时参与）。
pub fn evaluate_chain(obs: &ChainObservation) -> Result<(), ChainLiveError> {
    if !obs.world_initialized {
        return Err(ChainLiveError::WorldNotInitialized);
    }
    if !obs.ui_built {
        return Err(ChainLiveError::UiNotBuilt);
    }
    if obs.in_game_0610 != 1 {
        return Err(ChainLiveError::NotInGameMode {
            value: obs.in_game_0610,
        });
    }
    if let Some(tag) = obs.state_tag {
        if !camstate::state_tag_alive(tag) {
            return Err(ChainLiveError::StateTagNotAlive { tag });
        }
    }
    Ok(())
}

/// 记录流开战链 Live 进入：门求值 → `mark_objects_ready(true)`（CGameUI
/// 构造域=ui_built 已过门）→ [`Lifecycle::world_start`]（转移单一源）。
pub fn enter_live_from_chain(
    lifecycle: &mut Lifecycle,
    obs: ChainObservation,
) -> Result<LiveEntryRecord, ChainLiveError> {
    evaluate_chain(&obs)?;
    lifecycle.mark_objects_ready(true);
    lifecycle
        .world_start()
        .map_err(|v| ChainLiveError::PhaseMachine(v.reason()))?;
    Ok(LiveEntryRecord {
        t_ms: obs.t_ms,
        source: ObservationSource::ChainGameStart,
        state_tag: obs.state_tag,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glue::ingame::Phase;

    fn ok_obs() -> LiveObservation {
        LiveObservation {
            t_ms: 6000,
            source: ObservationSource::OtherMachineProbe,
            objects_ready: true,
            in_game_mode: true,
            state_tag: 0, // 非 NONE/POOL 即活（0 合法：域未写≠拆除态）
        }
    }

    fn wait_world() -> Lifecycle {
        // §13 实测时间线回放终点=WaitWorld（glue::ingame 既有单测同源）。
        let (lc, _) = crate::glue::ingame::replay_observed();
        assert_eq!(lc.phase(), Phase::WaitWorld);
        lc
    }

    #[test]
    fn source_discipline() {
        assert!(ObservationSource::OtherMachineProbe.may_enter_live());
        assert!(ObservationSource::VisibleCounterpart.may_enter_live());
        assert!(ObservationSource::UserAttestation.may_enter_live());
        assert!(!ObservationSource::HeadlessSelf.may_enter_live());
        assert_eq!(ObservationSource::HeadlessSelf.label(), "本机/模型自观测");
    }

    #[test]
    fn gate_truth_table() {
        // 来源优先：HeadlessSelf 一票否决（其余字段真也不进）。
        let mut obs = ok_obs();
        obs.source = ObservationSource::HeadlessSelf;
        assert_eq!(evaluate(&obs), Err(LiveEntryError::HeadlessSelfSource));
        // 三判据逐一独立拒。
        let mut obs = ok_obs();
        obs.objects_ready = false;
        assert_eq!(evaluate(&obs), Err(LiveEntryError::ObjectsNotReady));
        let mut obs = ok_obs();
        obs.in_game_mode = false;
        assert_eq!(evaluate(&obs), Err(LiveEntryError::NotInGameMode));
        for tag in [camstate::STATE_TAG_NONE, camstate::STATE_TAG_POOL] {
            let mut obs = ok_obs();
            obs.state_tag = tag;
            assert_eq!(
                evaluate(&obs),
                Err(LiveEntryError::StateTagNotAlive { tag }),
                "tag 0x{tag:08x} 应拒"
            );
        }
        // 全真过门；拒因说明带锚可读。
        assert!(evaluate(&ok_obs()).is_ok());
        assert!(LiveEntryError::HeadlessSelfSource
            .reason()
            .contains("E-0206"));
        assert!(LiveEntryError::StateTagNotAlive {
            tag: camstate::STATE_TAG_NONE
        }
        .reason()
        .contains("FUN_6f30e910"));
    }

    #[test]
    fn enter_live_happy_and_phase_gate() {
        let mut lc = wait_world();
        let rec = enter_live(&mut lc, ok_obs()).expect("合法观测应进入 Live");
        assert_eq!(rec.source, ObservationSource::OtherMachineProbe);
        assert_eq!(rec.t_ms, 6000);
        assert_eq!(lc.phase(), Phase::Live);
        // 已 Live：world_start 二调=NotWaitWorld 违例透传。
        let err = enter_live(&mut lc, ok_obs()).unwrap_err();
        assert!(matches!(err, LiveEntryError::PhaseMachine(_)));
        assert!(err.reason().contains("WaitWorld"));
    }

    #[test]
    fn enter_live_requires_wait_world() {
        // 装载屏期（未入对局）：门字段全真也拒——相位机前置兜底。
        let mut lc = Lifecycle::new();
        use crate::mapload::loadchain_flow::Branch;
        lc.dispatch(Branch::Map).unwrap();
        lc.enter_loading().unwrap();
        assert_eq!(lc.phase(), Phase::Loading);
        let err = enter_live(&mut lc, ok_obs()).unwrap_err();
        assert!(matches!(err, LiveEntryError::PhaseMachine(_)));
        assert_eq!(lc.phase(), Phase::Loading, "拒后相位不变");
    }

    #[test]
    fn canon_offsets_pinned() {
        // camstate canon 钉值（漂移即红）：+0x610 在局门 / +0x2288 状态 tag。
        assert_eq!(STATE_IN_GAME_OFFSET, 0x610);
        assert_eq!(STATE_TAG_OFFSET, 0x2288);
        assert!(!camstate::state_tag_alive(camstate::STATE_TAG_NONE));
        assert!(!camstate::state_tag_alive(camstate::STATE_TAG_POOL));
        assert!(camstate::state_tag_alive(0));
    }

    fn ok_chain() -> ChainObservation {
        ChainObservation {
            t_ms: 800,
            world_initialized: true,
            ui_built: true,
            in_game_0610: 1,
            state_tag: None,
        }
    }

    #[test]
    fn chain_gate_truth_table() {
        assert!(evaluate_chain(&ok_chain()).is_ok());
        let mut obs = ok_chain();
        obs.world_initialized = false;
        assert_eq!(
            evaluate_chain(&obs),
            Err(ChainLiveError::WorldNotInitialized)
        );
        let mut obs = ok_chain();
        obs.ui_built = false;
        assert_eq!(evaluate_chain(&obs), Err(ChainLiveError::UiNotBuilt));
        let mut obs = ok_chain();
        obs.in_game_0610 = 0;
        assert_eq!(
            evaluate_chain(&obs),
            Err(ChainLiveError::NotInGameMode { value: 0 })
        );
        // tag 已观测才参与；NONE/POOL 拒，其他活。
        for tag in [camstate::STATE_TAG_NONE, camstate::STATE_TAG_POOL] {
            let mut obs = ok_chain();
            obs.state_tag = Some(tag);
            assert_eq!(
                evaluate_chain(&obs),
                Err(ChainLiveError::StateTagNotAlive { tag })
            );
        }
        let mut obs = ok_chain();
        obs.state_tag = Some(0x47414c46);
        assert!(evaluate_chain(&obs).is_ok());
        assert_eq!(ObservationSource::ChainGameStart.label(), "记录流开战链");
        assert!(ObservationSource::ChainGameStart.may_enter_live());
    }

    #[test]
    fn chain_enter_live_happy_and_second_call() {
        let mut lc = wait_world();
        let rec = enter_live_from_chain(&mut lc, ok_chain()).expect("合法链门应进 Live");
        assert_eq!(rec.source, ObservationSource::ChainGameStart);
        assert_eq!(rec.t_ms, 800);
        assert_eq!(rec.state_tag, None, "tag 未观测不造值");
        assert_eq!(lc.phase(), Phase::Live);
        let err = enter_live_from_chain(&mut lc, ok_chain()).unwrap_err();
        assert!(matches!(err, ChainLiveError::PhaseMachine(_)));
        assert!(err.reason().contains("WaitWorld"));
    }
}
