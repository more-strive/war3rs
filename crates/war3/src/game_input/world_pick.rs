//! 世界射线拾取与 Hover 三路实体分流（E-0313 增补 INPUT-FHDRV-EV2 C-EV2-2 消费；
//! 纯核状态机——业务名翻案 `SpriteHit`/`TerrainHit`/`NoHit`＋`[wf+0x1c4]` 静默清旧门＋
//! 三路实体分流＋`CTrackable::OnTrack` 勘正＋`FUN_6f36c240` 清旧 hover 纯核）。
//!
//! # 证据链（E-0313 增补 INPUT-FHDRV-EV2 §B/§E/§F/§G；摘要 `e0313j-fhdrv-ev2-static.txt` §2/§5）
//!
//! - **`FUN_6f3655d0` 返回值装配尾段 `[0x6f3667c1, 0x6f36683a)`**：严格值域 `{0, 1, 2}`
//!   （无 `3`，勘正 E-0333 HUD-EV7）；仅 `result==1`（`dec ecx; jne` @0x6f36681c）写
//!   `[cursor_info+8]`。
//! - **`FUN_6f36ec40` 三分支真实业务名（重磅翻案）**：推翻 E-0335/R188 旧标签「命令卡按钮/
//!   世界拖选」与 R188「u/v 零哨兵」——`result==1`＝`SpriteHit`（3D 世界实体命中）、
//!   `result==2`＝`TerrainHit`（3D 地面命中）、`else/0`＝`NoHit`（未命中世界）。
//! - **`[wf+0x1c4]` 静默清旧门**：`NoHit` 分支旧非空或 `[wf+0x1c4]!=0` 时清旧，且仅当
//!   `[wf+0x1c4]==0` 才置 `leave=1`（`sete bl` @0x6f36ef3f；门翻转后首次无命中静默清旧不
//!   重发离场）。
//! - **三路实体分流**（先离场 `+0x34=0` 后入场 `+0x34=1`）：
//!   1. `FUN_6f1fdaa0`（4CC `'+wgh'` `0x2b776768` = `CGhostImage`）→ `0x1a0067`
//!      `CGhostSpriteTrackEvent` (`ctor 0x6f35ee00`, `vt 0x6f98de10`) 经 `wf->slot4` fire；
//!   2. `FUN_6f1d5020`（4CC `'+trk'` `0x2b74726b` = `CTrackable`）→ 仅 `enter` 时 `0x1a006a`
//!      `CTrackableTrackEvent` (`ctor 0x6f35ef60`, `vt 0x6f98de1c`) → 调 `FUN_6f210b30`
//!      （`CTrackable::OnTrack`，勘正 R188「事件 ctor D」；入场门 `[arg0+0x34]!=0` → 订阅门
//!      `FUN_6f0566d0(0x80208)` → 栈 `CEvent` `vt=0x6f952160, +8=0x80208` → `slot4 fire`）；
//!   3. 其他世界实体（单位/物品/可破坏物等）→ `0x1a0066` `CSpriteTrackEvent`
//!      (`ctor 0x6f35eea0`, `vt 0x6f98de04`) 经 `wf->slot4` fire。
//! - **泛用事件 ctor `0x6f35edb0`（70 B）唯一站宿主**：全镜像 E8 恰 1 站 = `0x6f367f6e`
//!   ∈ `CWorldFrameWar3::slot14` (`FUN_6f367c70`)，构造 `0x1a0065` `CGhostSpriteClickEvent`
//!   (`vt 0x6f98ddf8`)。
//! - **`FUN_6f36c240` 清旧 hover 纯核**：清当前 hover 并发离场 `0x1a0066`（`[+0x34]=0`）。
//!
//! # 边界（未证不实现）
//!
//! - `CSelectMode`/`CTargetMode`/`CBuildMode` 六枚 `0x1a0066`/`0x1a0067` 消费体内部高亮/提示
//!   行为逐句未逐（INPUT-FHDRV-EV2 §H 未决①）——本模块只发射事件记录，不模拟消费体内部效果。
//! - 3D 射线相交几何计算（`FUN_6f3655d0` 射线体）不在本刀；调用方显式供给拾取结果。

/// 四事件类 RTTI 与 ctor/tag 锚（连排 vt：0x6f98ddf8..0x6f98de1c）。
pub mod track_events {
    /// `0x1a0065` `CGhostSpriteClickEvent`（ctor `0x6f35edb0`，唯一 E8 站 `0x6f367f6e` ∈ `slot14`）。
    pub const TAG_GHOST_SPRITE_CLICK: u32 = 0x1a_0065;
    pub const VT_GHOST_SPRITE_CLICK: u32 = 0x6f98_ddf8;
    pub const CTOR_GHOST_SPRITE_CLICK: u32 = 0x6f35_edb0;
    pub const SITE_GHOST_SPRITE_CLICK_SLOT14: u32 = 0x6f36_7f6e;

    /// `0x1a0066` `CSpriteTrackEvent`（ctor `0x6f35eea0`）。
    pub const TAG_SPRITE_TRACK: u32 = 0x1a_0066;
    pub const VT_SPRITE_TRACK: u32 = 0x6f98_de04;
    pub const CTOR_SPRITE_TRACK: u32 = 0x6f35_eea0;

    /// `0x1a0067` `CGhostSpriteTrackEvent`（ctor `0x6f35ee00`）。
    pub const TAG_GHOST_SPRITE_TRACK: u32 = 0x1a_0067;
    pub const VT_GHOST_SPRITE_TRACK: u32 = 0x6f98_de10;
    pub const CTOR_GHOST_SPRITE_TRACK: u32 = 0x6f35_ee00;

    /// `0x1a006a` `CTrackableTrackEvent`（ctor `0x6f35ef60`）。
    pub const TAG_TRACKABLE_TRACK: u32 = 0x1a_006a;
    pub const VT_TRACKABLE_TRACK: u32 = 0x6f98_de1c;
    pub const CTOR_TRACKABLE_TRACK: u32 = 0x6f35_ef60;

    /// `CTrackable::OnTrack` 转发器（`FUN_6f210b30`，127 B；勘正 R188「事件 ctor D」）。
    pub const FN_TRACKABLE_ON_TRACK: u32 = 0x6f21_0b30;
    /// `FUN_6f210b30` 全镜像 E8 唯二站：`FUN_6f36ec40` 与 `CTrackable::slot3` (`FUN_6f2226f0`)。
    pub const TRACKABLE_ON_TRACK_SITES: [u32; 2] = [0x6f36_f0f4, 0x6f22_2712];
    /// `CTrackable` 虚表（`slot3` = `FUN_6f2226f0`）。
    pub const VT_CTRACKABLE: u32 = 0x6f97_1318;
    /// `EVENT_GAME_TRACKABLE_TRACK` 事件码（`0x80208`，互证 E-0324）。
    pub const EVENT_GAME_TRACKABLE_TRACK: u32 = 0x0008_0208;
    /// 订阅门函数（`FUN_6f0566d0`）。
    pub const FN_EVENT_SUBSCRIBED: u32 = 0x6f05_66d0;
    /// 栈 `CEvent` 虚表（`.?AVCEvent@@` = `0x6f952160`）。
    pub const VT_CEVENT: u32 = 0x6f95_2160;

    /// 动态类型转换体与 4CC：`'+wgh'` (`CGhostImage`) / `'+trk'` (`CTrackable`)。
    pub const FN_CAST_GHOST_IMAGE: u32 = 0x6f1f_daa0;
    pub const FOURCC_GHOST_IMAGE: u32 = 0x2b77_6768;
    pub const FN_CAST_TRACKABLE: u32 = 0x6f1d_5020;
    pub const FOURCC_TRACKABLE: u32 = 0x2b74_726b;

    /// 清旧 hover 并发离场 `0x1a0066` 助手（`FUN_6f36c240`）。
    pub const FN_HOVER_CLEAR: u32 = 0x6f36_c240;
}

/// `FUN_6f3655d0` 尾段返回值（严格值域 `{0, 1, 2}`，无 `3`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum WorldPickResult {
    /// `0`：未命中世界（视口外 / `y>=0.577` / 门关 / 无交点）。
    NoHit = 0,
    /// `1`：3D 世界精灵/实体命中（仅此值写 `[cursor_info+8]`）。
    SpriteHit = 1,
    /// `2`：3D 世界地形/地面命中。
    TerrainHit = 2,
}

impl WorldPickResult {
    /// 原始 u32 编码（0 / 1 / 2）。
    pub const fn as_u32(self) -> u32 {
        self as u32
    }

    /// `FUN_6f3655d0` 尾段 `[0x6f3667c1, 0x6f36683a)` 四路装配纯核。
    ///
    /// - `req_sprite`：`cursor_info[0] & 1 != 0`（`[esp+0x70]`）
    /// - `req_terrain`：`cursor_info[0] & 2 != 0`（`[esp+0x7c]`）
    /// - `any_hit`：`edi != 0 || edx != 0`（双请求路径命中标记）
    /// - `pick_terrain`：`ecx != 0`（最终胜出为地形=true / 精灵=false）
    pub const fn assemble(
        req_sprite: bool,
        req_terrain: bool,
        any_hit: bool,
        pick_terrain: bool,
    ) -> Self {
        if req_sprite {
            if req_terrain {
                // 路径①/②：双请求
                if !any_hit {
                    Self::NoHit
                } else if pick_terrain {
                    Self::TerrainHit
                } else {
                    Self::SpriteHit
                }
            } else {
                // 路径③：仅请求 Sprite（@0x6f366801..0x6f366808）
                if !pick_terrain {
                    Self::SpriteHit
                } else {
                    Self::NoHit
                }
            }
        } else if req_terrain {
            // 路径④：仅请求 Terrain（@0x6f36680a..0x6f366817）
            if pick_terrain {
                Self::TerrainHit
            } else {
                Self::NoHit
            }
        } else {
            Self::NoHit
        }
    }

    /// 仅 `SpriteHit`（`dec ecx; jne` @0x6f36681c）写 `[cursor_info+8]`。
    pub const fn writes_cursor_entity(self) -> bool {
        matches!(self, Self::SpriteHit)
    }
}

/// 三路世界实体动态类型分流（`FUN_6f1fdaa0` / `FUN_6f1d5020` / 其余）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickEntityKind {
    /// 4CC `'+wgh'` (`CGhostImage`) → `0x1a0067` `CGhostSpriteTrackEvent`。
    GhostImage,
    /// 4CC `'+trk'` (`CTrackable`) → `enter` 时 `0x1a006a` → `CTrackable::OnTrack` → `0x80208`。
    Trackable,
    /// 其他世界实体（单位/物品/可破坏物等）→ `0x1a0066` `CSpriteTrackEvent`。
    Sprite,
}

/// 被悬停的世界实体句柄（句柄 ID＋动态类型）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HoveredEntity {
    pub handle: u32,
    pub kind: PickEntityKind,
}

/// `FUN_6f36ec40` 输入（`FUN_6f3655d0` 拾取结果＋命中实体）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldPickInput {
    NoHit,
    SpriteHit(HoveredEntity),
    TerrainHit,
}

impl WorldPickInput {
    pub const fn result_code(self) -> WorldPickResult {
        match self {
            Self::NoHit => WorldPickResult::NoHit,
            Self::SpriteHit(_) => WorldPickResult::SpriteHit,
            Self::TerrainHit => WorldPickResult::TerrainHit,
        }
    }
}

/// `CTrackable::OnTrack`（`FUN_6f210b30`）构造并经 `slot4` 触发的栈 `CEvent`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackableFireEvent {
    pub vt: u32,
    pub ref_count: u32,
    pub event_id: u32,
    pub source: u32,
}

/// `CTrackable::OnTrack`（`FUN_6f210b30`，127 B）纯核。
///
/// 序：①入场门 `[arg0+0x34]!=0`（`@0x6f210b5b`）；②订阅门 `FUN_6f0566d0(0x80208)!=0`
/// （`@0x6f210b61/66`）；③构造栈 `CEvent{vt=0x6f952160, +4=0, +8=0x80208, +0xc=0}` → `slot4 fire`。
pub const fn trackable_on_track(enter: bool, subscribed_80208: bool) -> Option<TrackableFireEvent> {
    if !enter || !subscribed_80208 {
        return None;
    }
    Some(TrackableFireEvent {
        vt: track_events::VT_CEVENT,
        ref_count: 0,
        event_id: track_events::EVENT_GAME_TRACKABLE_TRACK,
        source: 0,
    })
}

/// `FUN_6f36ec40` / `FUN_6f36c240` 发射的单条 hover 事件记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoverEmit {
    /// `wf->slot4` fire：`0x1a0066` (`CSpriteTrackEvent`) 或 `0x1a0067` (`CGhostSpriteTrackEvent`)。
    WorldFrameFire {
        tag: u32,
        entity: HoveredEntity,
        /// `[ev+0x34]`：`false=0`（离场）／`true=1`（入场）。
        enter: bool,
    },
    /// `0x1a006a` (`CTrackableTrackEvent`) → `CTrackable::OnTrack` (`FUN_6f210b30`)。
    TrackableOnTrack {
        tag: u32,
        entity: HoveredEntity,
        enter: bool,
        fired: Option<TrackableFireEvent>,
    },
}

/// 世界帧 hover 追踪状态（`[wf+0x244]` 悬停实体＋`[wf+0x1c4]` 静默清旧门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HoverTrackState {
    /// `[wf+0x244]` 当前悬停实体。
    pub hovered: Option<HoveredEntity>,
    /// `[wf+0x1c4]` 静默清旧门（非零时首次 `NoHit` 静默清旧不发离场）。
    pub gate_f1c4: bool,
}

/// `FUN_6f36ec40` 单步输出。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldPickOutcome {
    /// 函数返回值：`SpriteHit`/`TerrainHit` 为 `1`，`NoHit` 为 `0`。
    pub ret: u32,
    /// 是否触发变更（离场或入场）。
    pub changed: bool,
    /// 按原版顺序发射的事件（先离场 `+0x34=0`，后入场 `+0x34=1`）。
    pub emits: Vec<HoverEmit>,
}

fn emit_for_entity(
    entity: HoveredEntity,
    enter: bool,
    trackable_subscribed_80208: bool,
) -> Option<HoverEmit> {
    match entity.kind {
        PickEntityKind::GhostImage => Some(HoverEmit::WorldFrameFire {
            tag: track_events::TAG_GHOST_SPRITE_TRACK,
            entity,
            enter,
        }),
        PickEntityKind::Trackable => {
            if enter {
                Some(HoverEmit::TrackableOnTrack {
                    tag: track_events::TAG_TRACKABLE_TRACK,
                    entity,
                    enter: true,
                    fired: trackable_on_track(true, trackable_subscribed_80208),
                })
            } else {
                // `CTrackable::OnTrack` 入场门 `[arg0+0x34]==0` 退；`FUN_6f36ec40` 仅 enter 时直调。
                None
            }
        }
        PickEntityKind::Sprite => Some(HoverEmit::WorldFrameFire {
            tag: track_events::TAG_SPRITE_TRACK,
            entity,
            enter,
        }),
    }
}

/// `FUN_6f36ec40` 世界拾取 hover 状态机纯核。
pub fn world_pick_hover_step(
    state: &mut HoverTrackState,
    input: WorldPickInput,
    trackable_subscribed_80208: bool,
) -> WorldPickOutcome {
    let mut emits = Vec::with_capacity(2);
    match input {
        WorldPickInput::SpriteHit(new_ent) => {
            if state.hovered == Some(new_ent) {
                return WorldPickOutcome {
                    ret: 1,
                    changed: false,
                    emits,
                };
            }
            if let Some(old_ent) = state.hovered {
                if let Some(ev) = emit_for_entity(old_ent, false, trackable_subscribed_80208) {
                    emits.push(ev);
                }
            }
            state.hovered = Some(new_ent);
            if let Some(ev) = emit_for_entity(new_ent, true, trackable_subscribed_80208) {
                emits.push(ev);
            }
            WorldPickOutcome {
                ret: 1,
                changed: true,
                emits,
            }
        }
        WorldPickInput::TerrainHit => {
            let mut changed = false;
            if let Some(old_ent) = state.hovered.take() {
                changed = true;
                if let Some(ev) = emit_for_entity(old_ent, false, trackable_subscribed_80208) {
                    emits.push(ev);
                }
            }
            WorldPickOutcome {
                ret: 1,
                changed,
                emits,
            }
        }
        WorldPickInput::NoHit => {
            let mut changed = false;
            if state.hovered.is_some() || state.gate_f1c4 {
                let old = state.hovered.take();
                let silent = state.gate_f1c4;
                state.gate_f1c4 = false;
                if !silent {
                    if let Some(old_ent) = old {
                        changed = true;
                        if let Some(ev) =
                            emit_for_entity(old_ent, false, trackable_subscribed_80208)
                        {
                            emits.push(ev);
                        }
                    }
                } else {
                    changed = old.is_some();
                }
            }
            WorldPickOutcome {
                ret: 0,
                changed,
                emits,
            }
        }
    }
}

/// `FUN_6f36c240` 清当前 hover 并发离场 `0x1a0066`（`[+0x34]=0`）纯核。
pub fn world_hover_clear(state: &mut HoverTrackState) -> Option<HoverEmit> {
    let old_ent = state.hovered.take()?;
    Some(HoverEmit::WorldFrameFire {
        tag: track_events::TAG_SPRITE_TRACK,
        entity: old_ent,
        enter: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_result_tail_strict_range_0_1_2() {
        assert_eq!(
            WorldPickResult::assemble(true, true, false, false),
            WorldPickResult::NoHit
        );
        assert_eq!(
            WorldPickResult::assemble(true, true, true, false),
            WorldPickResult::SpriteHit
        );
        assert_eq!(
            WorldPickResult::assemble(true, true, true, true),
            WorldPickResult::TerrainHit
        );
        assert_eq!(
            WorldPickResult::assemble(true, false, false, false),
            WorldPickResult::SpriteHit
        );
        assert_eq!(
            WorldPickResult::assemble(true, false, false, true),
            WorldPickResult::NoHit
        );
        assert_eq!(
            WorldPickResult::assemble(false, true, false, true),
            WorldPickResult::TerrainHit
        );
        assert_eq!(
            WorldPickResult::assemble(false, true, false, false),
            WorldPickResult::NoHit
        );
        assert!(WorldPickResult::SpriteHit.writes_cursor_entity());
        assert!(!WorldPickResult::TerrainHit.writes_cursor_entity());
        assert!(!WorldPickResult::NoHit.writes_cursor_entity());
    }

    #[test]
    fn hover_leave_before_enter_and_silent_clear() {
        let mut st = HoverTrackState::default();
        let u1 = HoveredEntity {
            handle: 10,
            kind: PickEntityKind::Sprite,
        };
        let g1 = HoveredEntity {
            handle: 20,
            kind: PickEntityKind::GhostImage,
        };
        let out1 = world_pick_hover_step(&mut st, WorldPickInput::SpriteHit(u1), false);
        assert_eq!(out1.ret, 1);
        assert_eq!(out1.emits.len(), 1);

        let out2 = world_pick_hover_step(&mut st, WorldPickInput::SpriteHit(g1), false);
        assert_eq!(out2.emits.len(), 2);
        assert_eq!(
            out2.emits[0],
            HoverEmit::WorldFrameFire {
                tag: track_events::TAG_SPRITE_TRACK,
                entity: u1,
                enter: false,
            }
        );
        assert_eq!(
            out2.emits[1],
            HoverEmit::WorldFrameFire {
                tag: track_events::TAG_GHOST_SPRITE_TRACK,
                entity: g1,
                enter: true,
            }
        );

        // 门翻转后首次 NoHit 静默清旧不重发离场。
        st.gate_f1c4 = true;
        let out3 = world_pick_hover_step(&mut st, WorldPickInput::NoHit, false);
        assert_eq!(out3.ret, 0);
        assert!(out3.emits.is_empty());
        assert!(st.hovered.is_none());
        assert!(!st.gate_f1c4);
    }

    #[test]
    fn trackable_on_track_gates() {
        assert_eq!(trackable_on_track(false, true), None);
        assert_eq!(trackable_on_track(true, false), None);
        let ev = trackable_on_track(true, true).expect("入场且已订阅");
        assert_eq!(ev.vt, track_events::VT_CEVENT);
        assert_eq!(ev.event_id, track_events::EVENT_GAME_TRACKABLE_TRACK);
    }
}
