//! game_client 会话→HUD 动态面接线（2026-11-17 W2 写码班线F；纯消费零新
//! REA job）。
//!
//! 三腿链（证据 ID 全在库；`game_hud` 既有契约层单源消费不复制）：
//! 1. **会话相位→HUD 动态面**（腿一）：每 HUD 触点
//!    [`HudSessionLink::apply`] 先 [`HudRuntime::update`]——快照相位经层 4
//!    求值（`phase==Ending`⇒GameResultDialog 显示位在身；非 Ending⇒隐藏位）。
//!    Ending 输入态=会话生命周期承载（原版=离场链原子三步，不可驻留）。
//! 2. **资源读数**（腿二，E-0255 §3 读数站模型
//!    [`war3::game_hud::resources::resource_readout`]）：值源=玩家资源域
//!    投影态 [`ResourceProjection`]——两源：
//!    - **脚本车道值表拷出快照**（[`ResourceOrigin::ScriptLaneSnapshot`]）：
//!      W1-B 对接点=`script_runtime::tick_exec::TickExecCore.player_states`
//!      （E-0245 SetPlayerState 写侧 ×10 编码值表；引擎产出前提=车道真跑了
//!      写侧）——只拷消费态 {0,1,2}（结果码/gold/lumber，读域单一源）；
//!    - **显式输入投影态**（[`ResourceOrigin::ExplicitSeed`]）：**W2-D 玩家
//!      资源域未收口**（并行窗交付面）——显式构造值表如实注记，非引擎语义
//!      断言；空表=结构化缺席（不猜 0，`resource_readout` 返 None）。
//! 3. **结果码投影+Ending 链**（腿三，E-0255 §2 层 4c）：读数站触发布尔
//!    `game_over_armed`（结果非零∧观察本 cover——`FUN_6f3ac2c0` 尾段判据）
//!    ⇒ [`HudRuntime::apply_result_code`]（值域 {0,1,2,3} 门+缓存站+GOM
//!    变体链 4b）；域外值=写方收窄沿留①不投不猜。一次性门：同码不重施加
//!    （引擎=GOM 创建期 one-shot，E-0177）；错误/重投时序由调用方看
//!    [`HudWiringReport`]。
//!
//! **显式不猜**（未证域不落行为）：
//! - 投影态的**产生时机**（引擎侧资源初始化写站/胜负布尔置位时机——增补B
//!   观察级不存在统一原语直写；本模型只读投影，不产值不产时机）；
//! - 胜负布尔格（+0xf0）不接行为（读方 44 站逐站语义=E-0255 增补一沿留①′；
//!   锚=AGILE 容器常量族在 `game_hud::resources`）；
//! - 资源读数格式化文案不产（cover 文本帧=代码域零 FDF 帧，数值面透出即止
//!   ——E-0255 沿留④）；
//! - 本机槽/观察槽=显式输入（宿主 +0x28 word 写方未接线）。

use std::collections::BTreeMap;

use war3::game_hud::resources::{resource_readout, ResourceReadout};
use war3::game_hud::{HudRuntime, HudVariantError};
use war3::game_session::GameSession;
use war3::glue::ingame::Phase;
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_entry::WorldEntryChain;

// ─────────────────────────
// 玩家资源域投影态
// ─────────────────────────

/// 消费态集（读数域单一源：state 0=GAME_RESULT 原值读/1=GOLD/2=LUMBER——
/// E-0255 §2/§3；余态消费方按需扩，快照不盲抄全表）。
pub const CONSUMED_STATES: [i32; 3] = [0, 1, 2];

/// 投影态来源（诚实面：值从哪来）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceOrigin {
    /// 脚本车道值表拷出快照（W1-B 对接点；引擎产出的前提=车道真跑了
    /// SetPlayerState 写侧——E-0245）。
    ScriptLaneSnapshot,
    /// 显式输入投影态（W2-D 玩家资源域未收口——显式构造如实注记）。
    #[cfg_attr(not(test), allow(dead_code))]
    ExplicitSeed,
}

impl ResourceOrigin {
    /// 结构化行标（HUD-WIRING 行域）。
    pub fn label(self) -> &'static str {
        match self {
            ResourceOrigin::ScriptLaneSnapshot => "script-lane-snapshot",
            ResourceOrigin::ExplicitSeed => "explicit-seed",
        }
    }
}

/// 玩家资源域投影态（键=(玩家槽, state)→域原值——×10 编码值表的**原值**
/// 面，读侧 /10 由 `resource_readout` 承载）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResourceProjection {
    states: BTreeMap<(i32, i32), i32>,
    origin: Option<ResourceOrigin>,
}

impl ResourceProjection {
    /// 显式输入投影态（W2-D 未收口注记：values=(槽, state, 域原值)）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn explicit(values: &[(i32, i32, i32)]) -> Self {
        let mut p = ResourceProjection {
            states: BTreeMap::new(),
            origin: Some(ResourceOrigin::ExplicitSeed),
        };
        for &(slot, state, value) in values {
            p.states.insert((slot, state), value);
        }
        p
    }

    /// 空投影（结构化缺席——读数 None 不猜 0）。
    pub fn absent() -> Self {
        ResourceProjection::default()
    }

    /// 脚本车道值表拷出快照（W1-B 对接点）：只拷 [`CONSUMED_STATES`]×
    /// `slots`（读域单一源）；缺槽不补零（缺席=结构化缺席）。
    pub fn from_tick_core(core: &TickExecCore, slots: &[i32]) -> Self {
        let mut p = ResourceProjection {
            states: BTreeMap::new(),
            origin: Some(ResourceOrigin::ScriptLaneSnapshot),
        };
        for &slot in slots {
            for state in CONSUMED_STATES {
                if let Some(v) = core.player_state(slot, state) {
                    p.states.insert((slot, state), v);
                }
            }
        }
        p
    }

    /// 域读面（`resource_readout` 的 StateReader 同构）。
    fn get(&self, slot: i32, state: i32) -> Option<i32> {
        self.states.get(&(slot, state)).copied()
    }

    /// 来源（`None`=缺席空投影）。
    pub fn origin(&self) -> Option<ResourceOrigin> {
        self.origin
    }
}

// ─────────────────────────
// 会话→HUD 接线链
// ─────────────────────────

/// 接线报告（单次 [`HudSessionLink::apply`] 的可观察面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudWiringReport {
    /// 本帧会话相位（腿一输入）。
    pub phase: Phase,
    /// 资源读数（腿二；None=域缺席——不猜 0）。
    pub readout: Option<ResourceReadout>,
    /// 结果码投影（腿三；None=未触发——判据不成立/已施加/域外）。
    /// `Err`=值域门外显（写方收窄沿留①）。
    pub result_projection: Option<Result<i32, HudVariantError>>,
    /// 投影态来源。
    pub domain_origin: Option<ResourceOrigin>,
}

/// 会话→HUD 动态面接线链（三腿序=引擎语义序：相位快照→资源读数→结果码
/// 投影；幂等面=`result_applied` 一次性门）。
pub struct HudSessionLink {
    /// 本机槽（显式输入——宿主 +0x28 word 写方未接线）。
    local_slot: i32,
    /// 观察槽覆盖（None=本机槽缺省——玩家切换广播 `FUN_6f3b2860` 未接线）。
    observed_slot: Option<i32>,
    /// 已施加结果码（一次性门：同码不重施加；Err 域外码也记——污染码不
    /// 逐帧重投，重投语义=调用方显式重置）。
    result_applied: Option<i32>,
}

impl HudSessionLink {
    /// 新接线链（本机槽=显式输入）。
    pub fn new(local_slot: i32) -> Self {
        HudSessionLink {
            local_slot,
            observed_slot: None,
            result_applied: None,
        }
    }

    /// 观察槽显式覆盖（玩家切换域沿留——默认 None）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn with_observed_slot(mut self, slot: i32) -> Self {
        self.observed_slot = Some(slot);
        self
    }

    /// 单帧三腿（调用点=HUD 触点：headless 末帧/finish_run/窗口化逐帧）。
    pub fn apply(
        &mut self,
        hud: &mut HudRuntime,
        session: &GameSession,
        domain: &ResourceProjection,
    ) -> HudWiringReport {
        // 腿一：会话相位→HUD 动态面（层 4 求值——Ending 显隐位）。
        hud.update(session);
        let phase = session.phase();
        // 腿二：资源读数（E-0255 §3 读数站模型；值源=投影态）。
        let readout = resource_readout(self.local_slot, self.observed_slot, &|slot, state| {
            domain.get(slot, state)
        });
        // 腿三：结果码投影+Ending 链——判据=读数站触发布尔∧值域内非零
        // （域外=写方收窄沿留①不投）∧一次性门（同码不重施加）。
        let mut result_projection = None;
        if let Some(r) = &readout {
            let in_domain_nonzero =
                war3::game_hud::resources::ResultCode::of(r.result).is_some_and(|c| c.decided());
            if r.game_over_armed && in_domain_nonzero && self.result_applied != Some(r.result) {
                let outcome = hud.apply_result_code(r.result);
                self.result_applied = Some(r.result);
                result_projection = Some(outcome.map(|_| r.result));
            }
        }
        HudWiringReport {
            phase,
            readout,
            result_projection,
            domain_origin: domain.origin(),
        }
    }

    /// 已施加结果码（幂等门读面）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn result_applied(&self) -> Option<i32> {
        self.result_applied
    }
}

// ─────────────────────────
// 域快照供给（接线点共用）
// ─────────────────────────

/// 接线域槽集（本机槽+显式观察槽覆盖——快照拷贝面）。
pub fn domain_slots(local_slot: i32, observed_slot: Option<i32>) -> Vec<i32> {
    match observed_slot {
        Some(s) if s != local_slot => vec![local_slot, s],
        _ => vec![local_slot],
    }
}

/// 域快照供给（接线点单一源）：车道在场=值表拷出快照（W1-B 对接点）；
/// 缺车道=显式空投影（结构化缺席不猜 0——W2-D 未收口注记见模块头）。
pub fn domain_snapshot(chain: &mut WorldEntryChain, slots: &[i32]) -> ResourceProjection {
    chain
        .script_exec_mut()
        .map(|d| ResourceProjection::from_tick_core(&d.core, slots))
        .unwrap_or_else(ResourceProjection::absent)
}

// ─────────────────────────
// 结构化行
// ─────────────────────────

/// 接线报告结构化单行（HUD-WIRING；对齐 entry 既有行风格）。
pub fn wiring_line(report: &HudWiringReport) -> String {
    let readout = match &report.readout {
        Some(r) => format!(
            "gold={} lumber={} result={} armed={} cover-local={}",
            r.gold, r.lumber, r.result, r.game_over_armed, r.cover_local
        ),
        None => "absent".to_string(),
    };
    let projection = match &report.result_projection {
        Some(Ok(code)) => format!("applied({code})"),
        Some(Err(e)) => format!("rejected({e})"),
        None => "none".to_string(),
    };
    format!(
        "HUD-WIRING phase={:?} domain={} readout[{}] result-code-projection={}",
        report.phase,
        report
            .domain_origin
            .map(ResourceOrigin::label)
            .unwrap_or("absent"),
        readout,
        projection,
    )
}
