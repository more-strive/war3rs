//! game_client 会话→HUD 动态面接线（2026-11-17 W2 写码班线F；纯消费零新
//! REA job；2026-12-05 HUD-W 按 E-0333 K3 改腿三判据；2026-12-07
//! HUD-SESSION-W 接入发射级——R140 沿留接口；同日 HUD-W6 消费 E-0333 增补
//! （HUD-EV5）E4/E6 契约＝FPS/mem 站正文接入〔`resources::fps_mem` 站模型、
//! 运行期源显式输入〕＋成本渲染锚链六站内化〔`cost_rects` 显式输入退役〕＋
//! tooltip bg 描述体实例面〔九宫发射〕）。
//!
//! 三腿链（证据 ID 全在库；`game_hud` 既有契约层单源消费不复制）：
//! 1. **会话相位→HUD 动态面**（腿一）：[`HudSessionLink::apply`] 读会话状态，
//!    [`HudSessionLink::apply_world`] 读帧后的会话、选集与时钟，两者沿用同一相位求值
//!    （`phase==Ending`⇒GameResultDialog 显示位在身；非 Ending⇒隐藏位）。
//!    Ending 输入态=会话生命周期承载（原版=离场链原子三步，不可驻留）。
//! 2. **资源读数**（腿二，E-0255 §3 读数站模型
//!    [`war3::game_hud::resources::resource_readout`]；E-0333 ④／契约 H4
//!    定谳其门）：值源=玩家资源域投影态 [`ResourceProjection`]——两源：
//!    - **脚本车道值表拷出快照**（[`ResourceOrigin::ScriptLaneSnapshot`]）：
//!      W1-B 对接点=`script_runtime::tick_exec::TickExecCore.player_states`
//!      （E-0245 SetPlayerState 写侧 ×10 编码值表；引擎产出前提=车道真跑了
//!      写侧）——只拷消费态 {0,1,2}（结果码/gold/lumber，读域单一源）；
//!    - **显式输入投影态**（[`ResourceOrigin::ExplicitSeed`]）：**W2-D 玩家
//!      资源域未收口**（并行窗交付面）——显式构造值表如实注记，非引擎语义
//!      断言；空表=结构化缺席（不猜 0，`resource_readout` 返 None）。
//!    - 读数站门＝本机容器 OBSERVER 格（state 11，`+0xf0`）：观察槽≠本机槽
//!      时读门（≠0 读观察槽容器、=0 读本机容器）；观察槽＝本机槽时门不读。
//! 3. **结果码投影+Ending 链**（腿三，E-0255 §2 层 4c）：结果码＝本机槽
//!    state 0 原值读（[`game_result_code`]）⇒ [`HudRuntime::apply_result_code`]
//!    （值域 {0,1,2,3} 门+缓存站+GOM 变体链 4b）；域外值=写方收窄沿留①
//!    不投不猜。一次性门：同码不重施加（引擎=GOM 创建期 one-shot，E-0177）；
//!    错误/重投时序由调用方看 [`HudWiringReport`]。
//!    **投影判据＝工程判据**（值域内非零 ∧ 一次性门）：结果码屏上投影时机
//!    未证（E-0209 未决①）。旧判据「读数站触发布尔（结果非零∧观察本
//!    cover——`FUN_6f3ac2c0` 尾段判据）」被 **E-0333 K3 推翻**：读数站门＝
//!    本机容器 OBSERVER 格（与结果码无关）、`FUN_6f3ac2c0`＝tooltip 构建体
//!    （站尾判据＝悬停旗∧悬停盖）——读数字段 `result`／`cover_local`／
//!    `game_over_armed` 已自 [`ResourceReadout`] 撤出，结果码另走本腿读面。
//!
//! **显式不猜**（未证域不落行为）：
//! - 投影态的**产生时机**（引擎侧资源初始化写站/OBSERVER 格置位时机——
//!   增补B 观察级不存在统一原语直写；本模型只读投影，不产值不产时机）；
//! - OBSERVER 格（state 11／`+0xf0`）已入快照拷出面（HUD-EMIT-W2 R344
//!   扩展——读数站门消费）；`tick_exec` 侧该格
//!   的产品承载 `verdict_cell`（旧名「胜负布尔格」，E-0255 增补一沿留①′）
//!   的接线归 E-0255 归属窗（e0333 消费注记未决项）；
//! - 读数站文本/色值写方已落 `war3::game_hud::resources::stations`（E-0333
//!   ④）；屏上发射面已接会话级帧路径（HUD-SESSION-W 2026-12-07 消费＝
//!   E-0333 消费注记五 R140 沿留接口）：[`HudSessionLink::emit`] 按 ctor
//!   链序组合 `game_hud::emission` 八件已验收入口，产 [`SessionEmission`]
//!   quad/op 记录（零像素栅格化——GPU 接线归渲染线消费窗）。发射显式输入
//!   域（字形供给/纹理解析/鼠标读数/宿主矩形屏上锚——R140 逐条登记）未
//!   收口＝[`EmissionInputs::absent()`] 缺省域零发射记录如实；验收向量由
//!   套件（`battle_hud_e0333f`）显式域全供给驱动；
//! - 本机槽/观察槽=显式输入（宿主 +0x28 word 写方未接线）。

use std::collections::BTreeMap;

use war3::game_hud::emission as emission_face;
use war3::game_hud::emission::{CoverHover, TipEmission, TipQuadEnv};
use war3::game_hud::resources::food_cap;
use war3::game_hud::resources::fps_mem::{FpsStation, MemStation};
use war3::game_hud::resources::hover::{self, HoverEnv, HoverOp};
use war3::game_hud::resources::stations;
use war3::game_hud::resources::tooltip::{self, Cover, TooltipEnv};
use war3::game_hud::resources::tooltip_frame::{self as tf, TipFrame};
use war3::game_hud::resources::tooltip_keys::L10n;
use war3::game_hud::resources::upkeep;
use war3::game_hud::resources::{game_result_code, resource_readout, ResourceReadout, ResultCode};
use war3::game_hud::tip_chain;
use war3::game_hud::{HudDelta, HudRuntime, HudVariantError};
use war3::game_session::GameSession;
use war3::glue::ingame::Phase;
use war3::glue::mousehit::HitRect;
use war3::render::frameui::{DrawQuad, GlyphProvider};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_entry::WorldEntryChain;
use war3::world_prelude::EntitySnapshot;
use war3::world_state::WorldStateSnapshot;

// ─────────────────────────
// 玩家资源域投影态
// ─────────────────────────

/// 消费态集（读数域单一源：state 0=GAME_RESULT 原值读/1=GOLD/2=LUMBER——
/// E-0255 §2/§3；HUD-EMIT-W2 R344 扩展＝4/5/6（FOOD_CAP/FOOD_USED/
/// FOOD_CAP_CEILING——
/// Supply 帧真值域，E-0255 §3 读数站）＋11（OBSERVER 格——读数站门，
/// E-0333 ④；车道 SetPlayerState 写侧在档 E-0245，缺席=结构化缺席如实）。
/// 余态消费方按需扩，快照不盲抄全表。
pub const CONSUMED_STATES: [i32; 7] = [0, 1, 2, 4, 5, 6, 11];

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
    observers: BTreeMap<i32, bool>,
    origin: Option<ResourceOrigin>,
}

impl ResourceProjection {
    /// 显式输入投影态（W2-D 未收口注记：values=(槽, state, 域原值)）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn explicit(values: &[(i32, i32, i32)]) -> Self {
        let mut p = ResourceProjection {
            observers: BTreeMap::new(),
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
            observers: BTreeMap::new(),
            states: BTreeMap::new(),
            origin: Some(ResourceOrigin::ScriptLaneSnapshot),
        };
        for &slot in slots {
            p.observers.insert(slot, core.player_observer(slot));
            for state in CONSUMED_STATES {
                if let Some(v) = core.player_state(slot, state) {
                    p.states.insert((slot, state), v);
                }
            }
        }
        p
    }

    /// E-0245 / E-0333. A live local player can have readable attributes
    /// before the first SetPlayerState. Ask the actual JASS getter for those
    /// cells only. Keep sparse snapshots and absent/remote lanes unchanged.
    fn read_local_stations(&mut self, core: &mut TickExecCore, slots: &[i32]) {
        use war3::game_hud::resources::read_chain::*;
        use war3::script_runtime::stream_vm::{NativeBridge, Slot};
        let Some(slot) = core.map_host().local_slot.filter(|s| slots.contains(s)) else {return};
        let integer = |value| Slot { kind: war3::jass::slot_kind::INTEGER, value };
        let mut player = None;
        for state in [PS_GOLD, PS_LUMBER, PS_FOOD_CAP, PS_FOOD_USED, PS_FOOD_CAP_CEILING] {
            if self.states.contains_key(&(slot,state)) {continue}
            let Some(handle) = *player.get_or_insert_with(|| core.try_call("Player", &[integer(slot)]).ok()) else {return};
            if let Ok(v) = core.try_call("GetPlayerState", &[handle, integer(state)]) {
                let raw = match state {
                    PS_GOLD | PS_LUMBER => v.value.wrapping_mul(10),
                    _ => v.value,
                };
                self.states.insert((slot,state),raw);
            }
        }
    }

    /// 域读面（`resource_readout` 的 StateReader 同构）。
    fn get(&self, slot: i32, state: i32) -> Option<i32> {
        self.states.get(&(slot, state)).copied()
    }

    /// 公开域读面（HUD-EMIT-W2 R344 命中域/读数站全链——windowed 站面
    /// `cells` 闭包消费；StateReader 同构 `(slot,state)→域原值`）。
    pub fn state_value(&self, slot: i32, state: i32) -> Option<i32> {
        self.get(slot, state)
    }

    /// E-0333 H4 和 E-0269 的观察者门都读 player+0xf0。直接格在场时
    /// 保留原值，缺格时才取同槽 IsPlayerObserver 输入。原始快照不补值。
    pub fn station_value(&self, slot: i32, state: i32) -> Option<i32> {
        self.state_value(slot, state).or_else(|| {
            if state == war3::game_hud::resources::read_chain::PS_OBSERVER {
                self.observers.get(&slot).copied().map(i32::from)
            } else {
                None
            }
        })
    }

    pub fn station_frames(
        &self, local_slot:i32, row_selector:i32,
        misc:&war3::game_hud::resources::misc_sources::HudMiscSources,
        strings:Option<&war3::glue::getstr::GetStringTables>,
    )->stations::FrameReadout {
                let cells = |state: i32| self.station_value(local_slot, state);
                let texts = |key: war3::game_hud::resources::upkeep::TextKey| {
                    let name = war3::game_hud::resources::tooltip_keys::key_name(key);
                    strings?.get(&name, 256)
                };
                let mut table = war3::game_hud::resources::upkeep::TableCache::new();
                let mut food_cache = war3::game_hud::resources::food_cap::Cache::new();
                let mut env = war3::game_hud::resources::stations::Env {
                    table: &mut table,
                    // R355：Q-C 契约安装档探测值（War3x.mpq 在 ⇒ 1＝TFT
                    // 行；显式 0 先例升级——回放闸接线沿留照录）。
                    row_selector: row_selector,
                    sources: misc.upkeep_sources(),
                    food: &mut food_cache,
                    food_source: misc.food_source(),
                    texts: &texts,
                    observer_name: "",
                    name_size: 256,
                };
                war3::game_hud::resources::stations::read_frames(&cells, None, &mut env)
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
    /// 结果码原值读（腿三输入；本机槽 state 0 原值——None=域缺席不猜 0）。
    pub result_code: Option<i32>,
    /// 结果码投影（腿三；None=未触发——域外/零/已施加/域缺席）。
    /// `Err`=施加侧错误外显（写方收窄沿留①）。
    pub result_projection: Option<Result<i32, HudVariantError>>,
    /// 投影态来源。
    pub domain_origin: Option<ResourceOrigin>,
}

/// 会话→HUD 动态面接线链（三腿序：相位快照→资源读数→结果码投影；幂等面=
/// `result_applied` 一次性门）。发射级跨帧态同链承载（HUD-SESSION-W）。
pub struct HudSessionLink {
    /// 本机槽（显式输入——宿主 +0x28 word 写方未接线）。
    local_slot: i32,
    /// 观察槽覆盖（None=本机槽缺省——玩家切换广播 `FUN_6f3b2860` 未接线）。
    observed_slot: Option<i32>,
    /// 已施加结果码（一次性门：同码不重施加；Err 域外码也记——污染码不
    /// 逐帧重投，重投语义=调用方显式重置）。
    result_applied: Option<i32>,
    /// 发射面：盖命中序（emission::CoverHover——命中变化才派发离/进，
    /// [`emission_face::cover_hit_step`] 跨帧态）。
    cover_hover: CoverHover,
    /// 发射面：四盖绑定态（`cover_bindings(handler)` 一次性绑定——H9
    /// `FUN_6f3b4720` 建帧期序；None=未绑＝命中环不派发）。
    covers: Option<[hover::ResourceCover; 4]>,
    /// 发射面：悬停环境（偏好/CGameUI `+0x1ac`/观察者门/tooltip 帧/资源条
    /// 悬停旗——CGameUI 域持久槽的模型承载；缺省全零＝门全静如实——运行期
    /// 来源未接线＝显式输入，[`Self::hover_env_mut`] 供给门）。
    hover_env: HoverEnv,
    /// FPS 站（`FUN_6f3b0bc0`，E4——跨帧态 `[0x6fbe6e4c]` 模型承载）。
    fps_station: FpsStation,
    /// mem 站（`FUN_6f3b18e0`，E4——跨帧态 `[0x6fbe6588]` 模型承载）。
    mem_station: MemStation,
    /// tip 链 CGameUI 槽面（HUD-TIP-W R352——`+0x1c8`/`+0x1cc`/`+0x1d0`
    /// 偏好缓存；运行期源显式输入，[`Self::tip_face_mut`] 供给门）。
    tip_face: tip_chain::CGameUITipFace,
    /// tip 链惰取产物（uber 路跨帧态——资源盖链取用 `FUN_6f34f8b0` 在档
    /// tooltip.rs 头注；普通路惰取＝[`tip_chain::lazy_get_normal`] 模型面，
    /// 命令按钮链集成＝E-0244 域沿留）。
    tip_frame: Option<TipFrame>,
}

impl HudSessionLink {
    /// 新接线链（本机槽=显式输入）。
    pub fn new(local_slot: i32) -> Self {
        HudSessionLink {
            local_slot,
            observed_slot: None,
            result_applied: None,
            cover_hover: CoverHover::default(),
            covers: None,
            hover_env: HoverEnv::default(),
            fps_station: FpsStation::new(),
            mem_station: MemStation::new(),
            tip_face: tip_chain::CGameUITipFace::default(),
            tip_frame: None,
        }
    }

    /// 观察槽显式覆盖（玩家切换域沿留——默认 None）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn with_observed_slot(mut self, slot: i32) -> Self {
        self.observed_slot = Some(slot);
        self
    }

    /// 只有会话状态时施加相位、资源和结果码。
    pub fn apply(
        &mut self,
        hud: &mut HudRuntime,
        session: &GameSession,
        domain: &ResourceProjection,
    ) -> HudWiringReport {
        // 腿一：会话相位→HUD 动态面（层 4 求值——Ending 显隐位）。
        hud.update(session);
        self.apply_domain(hud, session.phase(), domain)
    }

    /// 将同一世界帧的选集、时钟和会话状态施加到 HUD，再处理资源和结果码。
    pub fn apply_world(
        &mut self,
        hud: &mut HudRuntime,
        snapshot: &WorldStateSnapshot,
        entities: Option<&EntitySnapshot>,
        domain: &ResourceProjection,
    ) -> (HudWiringReport, HudDelta) {
        let delta = hud.apply_world(snapshot, entities);
        let report = self.apply_domain(hud, snapshot.hud.phase, domain);
        (report, delta)
    }

    fn apply_domain(
        &mut self,
        hud: &mut HudRuntime,
        phase: Phase,
        domain: &ResourceProjection,
    ) -> HudWiringReport {
        let read = |slot: i32, state: i32| domain.get(slot, state);
        // 腿二：资源读数（E-0255 §3 读数站模型；门＝OBSERVER 格——E-0333 ④；
        // 值源=投影态）。
        let readout = resource_readout(self.local_slot, self.observed_slot, &read);
        // 腿三：结果码投影+Ending 链——**工程判据**（投影时机未证 E-0209
        // 未决①）：本机槽 state 0 原值读 → 值域 {0,1,2,3} 内非零（域外=写方
        // 收窄沿留①不投）∧ 一次性门（同码不重施加）。E-0333 K3：旧判据
        // 「读数站触发布尔」推翻（读数站门与结果码无关）。
        let result_code = game_result_code(self.local_slot, &read);
        let mut result_projection = None;
        if let Some(code) =
            result_code.filter(|c| ResultCode::of(*c).is_some_and(ResultCode::decided))
        {
            if self.result_applied != Some(code) {
                let outcome = hud.apply_result_code(code);
                self.result_applied = Some(code);
                result_projection = Some(outcome.map(|_| code));
            }
        }
        HudWiringReport {
            phase,
            readout,
            result_code,
            result_projection,
            domain_origin: domain.origin(),
        }
    }

    /// 已施加结果码（幂等门读面）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn result_applied(&self) -> Option<i32> {
        self.result_applied
    }

    // ─────────────────────
    // 发射级（HUD-SESSION-W；R140 沿留接口——emission 八件已验收入口逐件
    // 接线，零新行为语义）
    // ─────────────────────

    /// 四盖绑定（H9 建帧期一次性序：`cover_bindings(handler)`——进入码 5/
    /// 离开码 6/处理器＝`[bar+0x160]` 槽值＝显式输入）。未绑＝命中环不派发。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn bind_covers(&mut self, handler: u32) {
        self.covers = Some(emission_face::cover_bindings(handler));
    }

    /// 悬停环境供给门（CGameUI 域持久槽——偏好 0x2a/`+0x1ac`/观察者门/
    /// tooltip 帧/资源条悬停旗的运行期来源未接线＝显式输入）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hover_env_mut(&mut self) -> &mut HoverEnv {
        &mut self.hover_env
    }

    /// tip 链槽面供给门（HUD-TIP-W R352——`+0x1c8`/`+0x1cc` 槽与 `+0x1d0`
    /// 偏好缓存的运行期来源未接线＝显式输入；先例 [`Self::hover_env_mut`]）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn tip_face_mut(&mut self) -> &mut tip_chain::CGameUITipFace {
        &mut self.tip_face
    }

    /// tip 链展示帧读面（show_flag≠0 门＝vt+0x68 显示门首项 `[+0x90]≠0`
    /// 在档 tooltip_frame.rs；父帧/自身 `+0x94` 两合取帧模型承载沿留——
    /// `None`＝未构建/已隐＝tip 发射缺席如实）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn tip_display_frame(&self) -> Option<&TipFrame> {
        self.tip_frame.as_ref().filter(|f| f.show_flag != 0)
    }

    /// 会话级发射组合器（ctor 链序承载；各域段前置全在场才跑，域缺席＝
    /// 零发射记录如实——gaps 只承接已验收入口自身缺口登记面）：
    /// ①几何域（host_px）：`string_frame_rects`（语料锚）→`cover_rects`；
    /// ②文本域（texts∧colours∧provider∧host_px）：`resource_bar_text_quads`
    ///   ＋FPS/mem 站支（E4：源在场→站 step→正文；provider∧host_px；
    ///   mem 写帧实参恒空串＝怪癖承载）；
    /// ③命中域（mouse∧盖矩形∧已绑盖）：`cover_hit_step`（先离后进、槽序
    ///   首中——R140 口径沿守）→hover_ops；
    /// ④tip 域（tip∧host_428_px∧texture_of∧provider）：`TipQuadEnv` 组装
    ///   →`tip_quads`（成本渲染矩形＝E6 六站内化——R140 显式输入退役）。
    pub fn emit(&mut self, inputs: &EmissionInputs<'_>) -> SessionEmission {
        self.emit_layout(inputs, inputs.ui_scale)
    }

    /// E-0235. Windowed HUD supplies a vertical scale in pixels per UI unit.
    pub fn emit_xy(&mut self, inputs: &EmissionInputs<'_>) -> SessionEmission {
        self.emit_layout(inputs, inputs.y_scale)
    }

    fn emit_layout(&mut self, inputs: &EmissionInputs<'_>, sy: f32) -> SessionEmission {
        let mut out = SessionEmission {
            string_rects: None,
            text_quads: Vec::new(),
            fps_quads: Vec::new(),
            cover_rects: None,
            hover_ops: Vec::new(),
            cover_hit: None,
            tip: None,
            gaps: Vec::new(),
        };
        // ① 几何域（资源条宿主矩形＝显式输入——屏上锚未取证，R140 登记）。
        let string_rects = inputs
            .host_px
            .map(|host| emission_face::string_frame_rects_xy(host, inputs.ui_scale, sy));
        let cover_px = string_rects
            .as_ref()
            .map(|r| emission_face::cover_rects_xy(r, inputs.ui_scale, sy));
        out.string_rects = string_rects;
        out.cover_rects = cover_px;
        // ② 文本域（字形供给＝显式输入——栅格域归 fontraster 门）。
        if let (Some(texts), Some(colours), Some(provider), Some(rects)) = (
            inputs.texts.as_ref(),
            inputs.colours.as_ref(),
            inputs.provider,
            string_rects.as_ref(),
        ) {
            out.text_quads = emission_face::resource_text_at(
                texts,
                colours,
                rects,
                inputs.ui_scale,
                sy,
                inputs.y_scale,
                provider,
            );
        }
        // ②文本域 FPS/mem 支（E4 站产出驱动——运行期源显式输入；站模型=链上
        // 持久态）：FPS 站 step→正文；mem 站 step→**写帧实参恒空串（引擎
        // 原版怪癖：格式化缓冲死值——mem 正文恒不显示）**。
        let fps_text = inputs.fps_source.and_then(|src| {
            self.fps_station
                .step(src.now_tick, src.frame_count)
                .text_written
        });
        let mem_text = inputs
            .mem_source
            .and_then(|src| self.mem_station.step(src.now, src.sum_a, src.sum_b))
            .map(|w| w.frame_text);
        if let (Some(provider), Some(host)) = (inputs.provider, inputs.host_px) {
            out.fps_quads = emission_face::fps_mem_text_quads(
                fps_text.as_deref(),
                mem_text,
                host,
                inputs.ui_scale,
                inputs.y_scale,
                provider,
            );
        }
        // ③ 前置惰取承载（HUD-TIP-W R352）：资源盖链取用＝uber 路
        // （`FUN_6f34f8b0`＝tooltip.rs TIP_GET_VA 在档）——`[CGameUI+0x1cc]`
        // 空 ⇒ alloc 0x188B→派生 ctor→锚（slot8↔+0x428 y=0.1625）→存槽。
        // 门序＝处理器 V6 三门（观察者→偏好 0x2a→惰取空）：门败不惰取如实；
        // 槽值面不建模（在场旗承载），ctor parent=0＝句柄值缺席面非引擎
        // 语义断言。
        if !self.hover_env.observer && self.hover_env.pref_on && self.tip_face.uber_slot.is_none() {
            let mut cface = tf::CGameUIFace {
                tip_slot: None,
                anchor_rel: 0,
            };
            if let Some((frame, _ops)) = tf::lazy_get(&mut cface, 0, 1) {
                self.tip_frame = Some(frame);
                self.tip_face.uber_slot = cface.tip_slot;
            }
        }
        self.hover_env.tooltip_frame = u32::from(self.tip_face.uber_slot.is_some());
        // ③ 命中域（离开先于进入＝R140 工程承载沿守；悬停环境＝链上持久态）。
        if let (Some(mouse), Some(rects), Some(covers)) =
            (inputs.mouse, out.cover_rects.as_ref(), self.covers.as_ref())
        {
            emission_face::cover_hit_step(
                mouse,
                rects,
                covers,
                &mut self.cover_hover,
                &mut self.hover_env,
                &mut out.hover_ops,
            );
            out.cover_hit = self.cover_hover.hovered;
        } else if let (Some(old), Some(covers)) = (self.cover_hover.hovered.take(), &self.covers) {
            // Modal entry, window leave and lost focus have no cursor position.
            war3::game_hud::resources::hover::leave(&covers[old], &mut self.hover_env, &mut out.hover_ops);
        }
        // ③' 构建体路由承载（HUD-TIP-W R352）：HoverOp::Tooltip（码 5）→
        // 构建体 `FUN_6f3ac2c0`（tooltip::build 单源）＋行集回放（TipShow→
        // `[tip+0x90]=1`）；HoverOp::HideTooltip（码 6）→`[tip+0x90]=0`
        // （FUN_6f39a510 隐站镜像——hover::handle 已清 env 旗族）。帧内
        // 事件序＝尾事件定终态（引擎逐事件处理器调用序）。
        // upkeep 盖输入缺席（税表 BSS 0x6fbb80e8/0x6fbb8110＋上限
        // `FUN_6f029ec0` 缓存值未 dump＝显式输入沿留）⇒该盖构建跳过＋缺口
        // 登记（不猜补）；构建输入域整体缺席 ⇒ 路由不跑＋缺口登记。
        // A leave and a new enter can share one frame. Clear the old rows'
        // visibility before building, even if a required new field is absent.
        if out.hover_ops.contains(&HoverOp::HideTooltip) {
            if let Some(frame) = self.tip_frame.as_mut() {
                frame.show_flag = 0;
            }
        }
        let last_tip_op = out
            .hover_ops
            .iter()
            .rev()
            .find(|op| matches!(op, HoverOp::Tooltip | HoverOp::HideTooltip));
        match (inputs.tip_build.as_ref(), self.cover_hover.hovered) {
            (Some(build), Some(idx)) if matches!(last_tip_op, Some(HoverOp::Tooltip)) => {
                let cover = build.covers[idx];
                let upkeep_inputs_absent = build.taxes.is_none() || build.ceiling.is_none();
                if tooltip::cover_branch(&build.covers, cover) == Some(Cover::Upkeep)
                    && upkeep_inputs_absent
                {
                    out.gaps.push("upkeep_tip_inputs_absent");
                } else if let Some(frame) = self.tip_frame.as_mut() {
                    let mut table = upkeep::TableCache::new();
                    let mut food = food_cap::Cache::new();
                    let (tax_gold, tax_lumber, tax_mult) =
                        build.taxes.unwrap_or(([0.0; 10], [0.0; 10], 0.0));
                    let mut env = TooltipEnv {
                        table: &mut table,
                        row_selector: build.row_selector,
                        sources: build.sources,
                        food: &mut food,
                        food_source: build.food_source,
                        l10n: build.l10n,
                        local_record: Some(build.cells),
                        observed: None,
                        observer_name: build.observer_name,
                        name_size: build.name_size,
                        // The food branch also uses the global ceiling (H2).
                        ceiling: build.ceiling.unwrap_or_else(|| food_cap::global_ceiling(build.row_selector, build.food_source)),
                        tax_gold,
                        tax_lumber,
                        tax_mult,
                        tip_frame: Some(1),
                    };
                    let mut ops: Vec<tooltip::TooltipOp> = Vec::new();
                    let mut log = Vec::new();
                    tooltip::build(
                        build.bar,
                        &build.covers,
                        cover,
                        &mut env,
                        &mut log,
                        &mut ops,
                    );
                    tf::replay_build(&ops, frame, &mut self.hover_env.bar_hover);
                }
            }
            (None, Some(_)) => {
                if matches!(last_tip_op, Some(HoverOp::Tooltip)) {
                    out.gaps.push("tip_build_inputs_absent");
                }
            }
            _ => {}
        }
        // ④ tip 域（HUD-TIP-W R352：显式输入＝链上帧回填〔show_flag≠0 门〕
        // ＋host_428_px＋texture_of；域不齐＝零 tip 如实）。
        if let (Some(tip), Some(host428), Some(texture_of), Some(provider)) = (
            inputs.tip.or_else(|| self.tip_display_frame()),
            inputs.host_428_px,
            inputs.texture_of,
            inputs.provider,
        ) {
            let env = TipQuadEnv {
                host_428_px: host428,
                ui_scale: inputs.ui_scale,
                y_scale: inputs.y_scale,
                provider,
                texture_of,
            };
            out.tip = Some(emission_face::tip_quads(tip, &env));
        }
        out
    }
}

// ─────────────────────────
// 会话级发射面（显式输入域＋产物记录）
// ─────────────────────────

/// tip 构建体输入域（HUD-TIP-W R352；构建体 `FUN_6f3ac2c0`＝tooltip::build
/// 单源消费的显式输入束——`None`＝路由不跑＋缺口登记如实）。
#[derive(Clone)]
pub struct TipBuildInputs<'a> {
    /// 资源条帧句柄（`bar`——句柄值面未建模＝显式选择非引擎语义断言）。
    pub bar: u32,
    /// 四盖句柄值（`[bar+0x134..+0x140]` 值面未建模＝显式选择；分派序
    /// 黄金/木材/维护/食物＝build_contract COVER_SLOTS 在档）。
    pub covers: [u32; 4],
    /// 维护阈值表行选择子（缺省表行＝显式输入，R344 先例 row_selector=0）。
    pub row_selector: i32,
    /// 阈值表两源（注册表源未接线＝[`upkeep::Sources::EMPTY`] 先例）。
    pub sources: upkeep::Sources<'a>,
    /// 地图 Misc `FoodCeiling` 源（接线沿留＝[`food_cap::Source::Absent`]
    /// 先例 R344）。
    pub food_source: food_cap::Source<'a>,
    /// 本地化双表域（A 优先 B 回退——[`L10n`]）。
    pub l10n: L10n<'a>,
    /// 本机槽记录闭包（门记录；`None` ⇒ 全静——`Some` 形必需）。
    pub cells: &'a dyn Fn(i32) -> Option<i32>,
    /// 观察者路观察槽玩家名（惰建输入面）。
    pub observer_name: &'a str,
    /// 观察者路缓冲容量。
    pub name_size: usize,
    /// 全局食物上限 `FUN_6f029ec0` 缓存值（维护环 m 项；**未 dump＝None
    /// ＝upkeep 盖构建缺席登记**）。
    pub ceiling: Option<i32>,
    /// 税率十元缓存对＋乘数（`FUN_6f02a9e0`/`6f02aaf0`/`[0x6fbb8248]`；
    /// **BSS 缺省表 0x6fbb80e8/0x6fbb8110 未 dump＝None＝upkeep 盖构建缺席
    /// 登记**）。
    pub taxes: Option<([f32; 10], [f32; 10], f32)>,
}

/// 发射显式输入域（逐字段证据锚；缺席域 [`EmissionInputs::absent`]＝产品
/// 路径缺省——四域收口前零发射记录如实，非引擎语义断言）。
#[derive(Clone)]
pub struct EmissionInputs<'a> {
    /// 资源条宿主矩形（屏上锚未取证＝显式输入，R140 登记；None＝几何域
    /// 缺席——rects 域段零记录）。
    pub host_px: Option<[f32; 4]>,
    /// UI 单尺度（像素/相对值；E-0005 缺省 800 单尺度沿 frameui 选型 6）。
    pub ui_scale: f32,
    /// 全局 Y 缩放（`DAT_6fbbd358` 写方未接线＝显式输入，R140 登记）。
    pub y_scale: f32,
    /// 字形供给（GlyphProvider——栅格域归 fontraster 门＝显式输入）。
    pub provider: Option<&'a dyn GlyphProvider>,
    /// 四帧文本（Gold/Lumber/Upkeep/Supply 槽序——H4 站面组合源＝
    /// [`station_texts`]；None＝文本域缺席）。
    pub texts: Option<[Option<&'a str>; 4]>,
    /// 四帧色（站面文本色未钉域＝调用方显式；None＝文本域缺席）。
    pub colours: Option<[u32; 4]>,
    /// FPS 站运行期源（E4：now_tick＝`FUN_6f154d30` 读数＝GetTickCount 毫秒
    /// thunk〔e0333 消费注记七 G 节：IAT 直跳在档〕、frame_count＝
    /// `FUN_6f0e3510(7)` 读数＝`[device+0x34+4n]` 通道 n 计数〔R350 G 节
    /// 沿留复核定谳——读原语在档转录〕；**计数/遍历写方仍未转录**＝值语义
    /// 显式输入非引擎断言；None＝站不 step、FPS 文本缺席）。
    pub fps_source: Option<FpsSource>,
    /// mem 站运行期源（E4：now＝`FUN_6f154da0` 浮点时刻、sum_a/sum_b＝
    /// `FUN_6f819184` 遍历两 int 累加和——遍历协议体未转录＝显式输入；
    /// None＝站不 step。**站写帧实参恒空串＝mem 恒零 quad（引擎原版怪癖
    /// 承载）**）。
    pub mem_source: Option<MemSource>,
    /// 命中测试输入（None＝本帧无鼠标读数——winit 光标域未接线）。
    pub mouse: Option<[f32; 2]>,
    /// 纹理解析（皮肤名→调用方纹理表下标；None＝tip 域不齐零 tip）。
    pub texture_of: Option<&'a dyn Fn(&str) -> Option<u32>>,
    /// tooltip 已构建面（`tf::lazy_get`＋`replay_build` 已验收入口产物；
    /// HUD-TIP-W R352 起＝链上帧显式回填面〔`HudSessionLink::
    /// tip_display_frame` show_flag 门读面〕——调用方克隆回填）。
    pub tip: Option<&'a TipFrame>,
    /// CGameUI+0x428 锚相对帧像素矩形（tip 惰取锚 rel＝显式输入；契约 (a)
    /// ＝ctor 填满全屏客户区——windowed 供 [0,0,ctx_w,ctx_h]）。
    pub host_428_px: Option<[f32; 4]>,
    /// tip 构建体输入束（HUD-TIP-W R352；None＝路由不跑＋缺口登记）。
    pub tip_build: Option<TipBuildInputs<'a>>,
}

impl<'a> EmissionInputs<'a> {
    /// 显式缺席域（几何/文本/命中/tip 四域全缺席；尺度值不参与计算——
    /// 各域段前置全在场才跑）。
    pub fn absent() -> Self {
        EmissionInputs {
            host_px: None,
            ui_scale: 800.0,
            y_scale: 1.0,
            provider: None,
            texts: None,
            colours: None,
            fps_source: None,
            mem_source: None,
            mouse: None,
            texture_of: None,
            tip: None,
            host_428_px: None,
            tip_build: None,
        }
    }
}

/// FPS 站运行期源（E4——`FUN_6f154d30`/`FUN_6f0e3510(7)` 读数对）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FpsSource {
    /// tick 源读数（`FUN_6f154d30`）。
    pub now_tick: u32,
    /// 通道 7 帧计数读数（`FUN_6f0e3510(7)`）。
    pub frame_count: i32,
}

/// mem 站运行期源（E4——`FUN_6f154da0` 时刻＋`FUN_6f819184` 双累加和）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MemSource {
    /// 浮点时刻读数（`FUN_6f154da0`）。
    pub now: f32,
    /// 块[+0x128] 尺寸累加和（esi 累加器）。
    pub sum_a: i32,
    /// 块[+0x118] 尺寸累加和（edi 累加器）。
    pub sum_b: i32,
}

/// 会话级发射记录（quad/op 记录承载——零像素栅格化，SPLAT-W2 FrameOutcome
/// 观察面同族；GPU 呈现接线归渲染线消费窗）。
#[derive(Debug, Clone, PartialEq)]
pub struct SessionEmission {
    /// 四 String 帧矩形（语料锚解出；None＝几何域缺席）。
    pub string_rects: Option<[[f32; 4]; 4]>,
    /// 资源条四帧字形 quad（帧序 Upkeep CENTER 余 RIGHT＝语料）。
    pub text_quads: Vec<DrawQuad>,
    /// FPS/mem 两渲染字形 quad。
    pub fps_quads: Vec<DrawQuad>,
    /// 四盖矩形（None＝几何域缺席）。
    pub cover_rects: Option<[HitRect; 4]>,
    /// 命中环派发记录（离 6/进 5→处理器门面——H9）。
    pub hover_ops: Vec<HoverOp>,
    /// 本帧命中盖序（None＝界外/命中域缺席）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub cover_hit: Option<usize>,
    /// tooltip 发射（None＝tip 域缺席/域不齐）。
    pub tip: Option<TipEmission>,
    /// 结构化缺口（已验收入口自身缺口登记面透传）。
    pub gaps: Vec<&'static str>,
}

impl SessionEmission {
    /// 结构性零发射判定（几何/文本/命中/tip 四域全零——缺席域如实面）。
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_empty(&self) -> bool {
        self.string_rects.is_none()
            && self.text_quads.is_empty()
            && self.fps_quads.is_empty()
            && self.cover_rects.is_none()
            && self.hover_ops.is_empty()
            && self.tip.is_none()
    }
}

/// H4 站面文本组合（腿二数值面→Gold/Lumber 两帧真值；HUD-EMIT-W2 R344
/// 起 Upkeep/Supply 真值由 [`stations::read_frames`] 承载——本函数保留为
/// 数值面单帧组合（R342 前形态，`battle_hud_e0333` 套件锚）。
#[cfg_attr(not(test), allow(dead_code))]
pub fn station_texts(readout: &ResourceReadout) -> [Option<String>; 4] {
    [
        Some(stations::format_u32(readout.gold)),
        Some(stations::format_u32(readout.lumber)),
        None,
        None,
    ]
}

/// 发射记录结构化单行（HUD-EMISSION；变化才打印由调用方承载——同
/// HUD-WIRING 抑制口径）。
pub fn emission_line(em: &SessionEmission) -> String {
    let rects = if em.string_rects.is_some() {
        "on"
    } else {
        "absent"
    };
    let covers = if em.cover_rects.is_some() {
        "on"
    } else {
        "absent"
    };
    let tip = if em.tip.is_some() { "on" } else { "absent" };
    format!(
        "HUD-EMISSION rects={} text_quads={} fps_quads={} covers={} hover={} tip={} gaps={}",
        rects,
        em.text_quads.len(),
        em.fps_quads.len(),
        covers,
        em.hover_ops.len(),
        tip,
        em.gaps.len(),
    )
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
        .map(|d| {
            let mut projection = ResourceProjection::from_tick_core(&d.core, slots);
            projection.read_local_stations(&mut d.core, slots);
            projection
        })
        .unwrap_or_else(ResourceProjection::absent)
}

// ─────────────────────────
// 结构化行
// ─────────────────────────

/// 接线报告结构化单行（HUD-WIRING；对齐 entry 既有行风格）。读数段
/// `observer=on|off|n/a`＝读数站门（n/a＝观察槽＝本机槽，门不读）。
pub fn wiring_line(report: &HudWiringReport) -> String {
    let readout = match &report.readout {
        Some(r) => {
            let observer = match r.observer {
                None => "n/a",
                Some(true) => "on",
                Some(false) => "off",
            };
            format!("gold={} lumber={} observer={}", r.gold, r.lumber, observer)
        }
        None => "absent".to_string(),
    };
    let result = match report.result_code {
        Some(code) => code.to_string(),
        None => "absent".to_string(),
    };
    let projection = match &report.result_projection {
        Some(Ok(code)) => format!("applied({code})"),
        Some(Err(e)) => format!("rejected({e})"),
        None => "none".to_string(),
    };
    format!(
        "HUD-WIRING phase={:?} domain={} readout[{}] result={} result-code-projection={}",
        report.phase,
        report
            .domain_origin
            .map(ResourceOrigin::label)
            .unwrap_or("absent"),
        readout,
        result,
        projection,
    )
}
