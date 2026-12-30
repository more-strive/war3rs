//! 对局存档捕获与恢复。存档内容通过 `crate::save::content` 编解码。

use crate::netsession::DESCRIPTOR_DWORDS;
use crate::script_runtime::trigger_host::TrigObj;
use crate::tick_consumers::{
    FamilyCallback, TimerDomain, TimerFamilyState, TimerNode, TimerTierChain,
};
use crate::world_entry::WorldEntryChain;

use super::entity_summary;

// ===========================================================================
// 存档捕获/恢复（P2 存档恢复刀面 2026-11-16；wire 面=crate::save::content，
// 证据契约=.zcode/plans/plan-save-restore-20261116.md）
//
// 引擎态⇄wire 面映射单一源。捕获=纯读（`&mut` 仅为复用 `script_exec_mut`
// 访问器——无 world_entry 不可变访问器可用的既成事实）；恢复=对**已装载同图**
// 链应用存档面（原版恢复=重装载+状态应用两段，本模型同构：链 B 先按同源
// 装载/引导，再 [`restore_savegame`] 覆写运行域）。
//
// 不入档（显式）：worldstart 编排对象（boot 产物）、JASS 全局/串堆（Instance
// 逐名面=形状级 Pending）、脚本编译产物（重装载重产）、选择模型（本地
// UI 态）、tick journal（诊断面）。worldstart `GameObject`/`world_started`
// 位在恢复侧不写——链 B 自带其 boot 结果。
// ===========================================================================

/// 恢复拒绝（结构门；模型层门+引擎域宽门）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreError {
    /// 地图不匹配（恢复门模型层：容器名/w3i 版本两键；引擎侧存档-地图匹配
    /// 门体未开档=Pending 注记）。
    MapMismatch {
        /// 档内容器名（lossy 投影）。
        saved_name: String,
        /// 档内 w3i 版本。
        saved_w3i_version: u32,
    },
    /// 槽位数不匹配（档内槽面头 vs 链会话记录表宽）。
    SlotCountMismatch {
        /// 档内槽计数。
        saved: usize,
        /// 链槽计数。
        chain: usize,
    },
    /// 加入描述符宽度不匹配（0x2e dword 定宽——E-0231 事实F）。
    DescriptorWidth {
        /// 档内宽。
        saved: usize,
        /// 引擎定宽。
        engine: usize,
    },
    /// Timer/触发器面非空但脚本车道未装（恢复目标缺位）。
    ScriptLaneMissing,
    /// wire Timer 回调形状值域外（透传 `save::content` 错）。
    TimerCallbackKind(u32),
}

impl RestoreError {
    /// 错误原因（审计面）。
    pub fn reason(&self) -> &'static str {
        match self {
            Self::MapMismatch { .. } => "存档与装载地图不匹配（容器名/w3i 版本门）",
            Self::SlotCountMismatch { .. } => "存档槽位数与链会话记录表宽不符",
            Self::DescriptorWidth { .. } => "加入描述符宽度与引擎定宽不符",
            Self::ScriptLaneMissing => "Timer/触发器面非空但脚本车道未安装",
            Self::TimerCallbackKind(_) => "Timer 回调形状 wire 值域外",
        }
    }
}

/// 恢复报告（应用面审计；非错误面的如实计数）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RestoreReport {
    /// 六字段已应用的触发器数。
    pub triggers_applied: usize,
    /// 句柄在链上缺位（未建/非 Trigger 变体）的触发器数。
    pub triggers_missing: usize,
    /// +0x78 raw 字段承载未应用计数（语义未证——TRIGGER_FIELD_NOTES[5]）。
    pub flag_078_carried: usize,
    /// 实体面=审计摘要，恒不回写（引擎实体序列化面未证）。
    pub entity_face_audit_only: bool,
    /// 会话相位暂停镜像已对齐（true=应用了 pause()/resume()）。
    pub pause_mirror_applied: bool,
}

/// 捕获存档内容（纯读映射；触发器枚举源=事件注册表——**未注册触发器不入
/// 档**，枚举完备性 Pending 见 `save::content::SAVEGAME_PENDING`）。
pub fn capture_savegame(chain: &mut WorldEntryChain) -> crate::save::SavegameContent {
    use crate::save as s;
    let world = chain.world();
    let clock = &world.clock;
    let map_face = s::MapSessionFace {
        map_name: chain.session().metadata().container_name.clone(),
        w3i_version: chain.session().metadata().w3i_version,
        declared_player_slots: chain.session().metadata().hm3w_player_slots,
        session_paused: chain.session().lifecycle().paused(),
    };
    let clock_face = s::ClockFace {
        state_0278: clock.state_0278,
        sub_state_0614: clock.sub_state_0614,
        paused_22bc: clock.paused_22bc,
        first_frame_2248: clock.first_frame_2248,
        prev_ts_224c: clock.prev_ts_224c,
        budget_2250: clock.budget_2250,
        speed_22b0: clock.speed_22b0,
        speed_num_22b4: clock.speed_num_22b4,
        speed_den_22b8: clock.speed_den_22b8,
        adaptive_2258: clock.adaptive_2258,
        adapt_a_225c: clock.adapt_a_225c,
        cmd_buffer_0284: clock.cmd_buffer_0284,
        rate_idx_22a8: clock.rate_idx_22a8,
        rate_scale_22ac: clock.rate_scale_22ac,
        game_ms_1c70: clock.game_ms_1c70,
        sub_counter_22c0: clock.sub_counter_22c0,
        dispatch_mode_1c6c: clock.dispatch_mode_1c6c,
        busy_a_02ec: clock.busy_a_02ec,
        busy_b_02f4: clock.busy_b_02f4,
        busy_counters: clock.busy_counters,
    };
    let slots = world
        .session
        .records
        .iter()
        .map(|rec| s::SlotRecordFace {
            state_0278: rec.state_0278,
            prev_state_027c: rec.prev_state_027c,
            cmd_buffer_0284: rec.cmd_buffer_0284,
            joined_0288: rec.joined_0288,
            flag_028c: rec.flag_028c,
            net_slot_02dc: rec.net_slot_02dc,
            pauser_02dd: rec.pauser_02dd,
            save_budget_02e0: rec.save_budget_02e0,
            resume_after_save_02e4: rec.resume_after_save_02e4,
            descriptor_013c: rec.descriptor_013c.to_vec(),
        })
        .collect::<Vec<_>>();
    let local_slot_0610 = world.session.local_slot_0610;
    let entities = match chain.prelude() {
        Some(p) => {
            let s = entity_summary(p);
            s::EntityAuditFace {
                doo_present: s.doo_header_present,
                placed: s.placed as u32,
                rejected: s.rejected as u32,
                anomalies: s.anomalies.len() as u32,
            }
        }
        None => s::EntityAuditFace::default(),
    };
    // Timer/触发器面（脚本车道缺位=空面——如实承载）。
    let mut timers = s::TimerDomainFace::default();
    let mut triggers = Vec::new();
    if let Some(domain) = chain.script_exec_mut() {
        timers = timer_face_of(&domain.core.timer_domain);
        let mut handles: Vec<i32> = domain
            .core
            .registry
            .registrations()
            .iter()
            .map(|r| r.trigger)
            .collect();
        handles.sort_unstable();
        handles.dedup();
        for h in handles {
            if let Some(TrigObj::Trigger {
                flag_020,
                eval_count_058,
                exec_count_05c,
                pending_060,
                last_result_074,
                ..
            }) = domain.core.host.object(h)
            {
                triggers.push(s::TriggerSaveFace {
                    handle: h,
                    fields: [
                        *flag_020 as u32,
                        *eval_count_058,
                        *exec_count_05c,
                        *pending_060 as u32,
                        *last_result_074 as u32,
                        0, // +0x78 raw：引擎侧未建模——承载 0，恢复侧不应用。
                    ],
                });
            }
        }
    }
    s::SavegameContent {
        map: map_face,
        clock: clock_face,
        slots,
        local_slot_0610,
        entities,
        timers,
        triggers,
    }
}

/// Timer 域→wire 面（堆序原样；族身份→wire 0/1/2；差分供给暂态+分层链态
/// 承载——TIMER-EV2 ①⑥）。
fn timer_face_of(domain: &TimerDomain) -> crate::save::TimerDomainFace {
    let families = domain
        .families
        .iter()
        .enumerate()
        .map(|(idx, f)| crate::save::TimerFamilyFace {
            now_040: f.now_040,
            tick_count_044: f.tick_count_044,
            last_refresh_048: domain.last_refresh_048[idx],
            nodes: f
                .heap
                .iter()
                .map(|n| crate::save::TimerNodeFace {
                    due_04: n.due_04,
                    flags_010: n.flags_010,
                    enabled_012: n.enabled_012,
                    seq_014: n.seq_014,
                    callback_kind: match n.callback {
                        FamilyCallback::DispatchStation => 0,
                        FamilyCallback::VtSlot18 => 1,
                        FamilyCallback::Direct => 2,
                    },
                    period: n.period,
                    tier: n.tier.map(|t| crate::save::TimerTierFace {
                        base_014: t.base_014,
                        remaining_016: t.remaining_016,
                        mod_018: t.mod_018,
                        armed_bit4: t.armed_bit4,
                    }),
                })
                .collect(),
        })
        .collect();
    crate::save::TimerDomainFace {
        families,
        free_list_count: domain.free_list_count,
        fires: domain.fires,
    }
}

/// wire 面→Timer 域（整堆回填不重排；值域门）。
fn timer_domain_from(face: &crate::save::TimerDomainFace) -> Result<TimerDomain, RestoreError> {
    let mut families = Vec::with_capacity(4);
    let mut last_refresh = [None; 4];
    for (idx, f) in face.families.iter().enumerate() {
        let mut heap = Vec::with_capacity(f.nodes.len());
        for n in &f.nodes {
            let callback = match n.callback_kind {
                0 => FamilyCallback::DispatchStation,
                1 => FamilyCallback::VtSlot18,
                2 => FamilyCallback::Direct,
                got => return Err(RestoreError::TimerCallbackKind(got)),
            };
            heap.push(TimerNode {
                due_04: n.due_04,
                flags_010: n.flags_010,
                enabled_012: n.enabled_012,
                seq_014: n.seq_014,
                callback,
                period: n.period,
                tier: n.tier.map(|t| TimerTierChain {
                    base_014: t.base_014,
                    remaining_016: t.remaining_016,
                    mod_018: t.mod_018,
                    armed_bit4: t.armed_bit4,
                }),
            });
        }
        if idx < 4 {
            last_refresh[idx] = f.last_refresh_048;
        }
        families.push(TimerFamilyState {
            heap,
            now_040: f.now_040,
            tick_count_044: f.tick_count_044,
        });
    }
    let arr: [TimerFamilyState; 4] = match families.try_into() {
        Ok(a) => a,
        Err(_) => return Err(RestoreError::TimerCallbackKind(u32::MAX)), // 不可达：decode 族计数门=4
    };
    Ok(TimerDomain {
        families: arr,
        free_list_count: face.free_list_count,
        fires: face.fires,
        // 差分供给暂态随存档承载（TIMER-EV2 ⑨定谳沿注：产品自建观测面非引擎
        // 字段——弹出基=cand 语义下锁步精确续跑的承载，TIMER-W2 登记面升级）。
        last_refresh_048: last_refresh,
    })
}

/// 应用存档内容到**已装载同图**链（结构门→时钟/槽记录回写→Timer 域回填→
/// 触发器六字段覆写→暂停镜像对齐）。
///
/// 门（拒即零变更）：同图匹配（容器名+w3i 版本）/槽位宽/描述符宽；Timer·
/// 触发器面非空时要求脚本车道在场。恢复后 [`WorldEntryChain::frame`] 照常
/// 驱动（走时门读 slot0 GAME_STATE=已恢复值——「继续 GameTick」面）。
pub fn restore_savegame(
    chain: &mut WorldEntryChain,
    content: &crate::save::SavegameContent,
) -> Result<RestoreReport, RestoreError> {
    // 门 1：同图匹配。
    let meta = chain.session().metadata();
    if content.map.map_name != meta.container_name || content.map.w3i_version != meta.w3i_version {
        return Err(RestoreError::MapMismatch {
            saved_name: String::from_utf8_lossy(&content.map.map_name).into_owned(),
            saved_w3i_version: content.map.w3i_version,
        });
    }
    // 门 2：槽位宽。
    let chain_slots = chain.world().session.records.len();
    if content.slots.len() != chain_slots {
        return Err(RestoreError::SlotCountMismatch {
            saved: content.slots.len(),
            chain: chain_slots,
        });
    }
    // 门 3：描述符宽（先验全槽，零变更纪律）。
    for s_face in &content.slots {
        if s_face.descriptor_013c.len() != DESCRIPTOR_DWORDS {
            return Err(RestoreError::DescriptorWidth {
                saved: s_face.descriptor_013c.len(),
                engine: DESCRIPTOR_DWORDS,
            });
        }
    }
    // 门 4：脚本车道在场性（Timer/触发器面有任何实质状态才要求）。
    let timers_carry_state = content.timers.fires != 0
        || content.timers.free_list_count != 0
        || content
            .timers
            .families
            .iter()
            .any(|f| !f.nodes.is_empty() || f.now_040 != 0.0 || f.tick_count_044 != 0);
    let lane_needed = timers_carry_state || !content.triggers.is_empty();
    if lane_needed && chain.script_exec_mut().is_none() {
        return Err(RestoreError::ScriptLaneMissing);
    }
    // Timer 域先转换（值域错误在零变更段抛出——decode 已门，此处双保险）。
    let timer_domain = timer_domain_from(&content.timers)?;
    let mut report = RestoreReport {
        entity_face_audit_only: true,
        ..RestoreReport::default()
    };
    // 时钟面回写（别名域 local_slot 以槽面头为单一源）。
    {
        let world = chain.world_mut();
        let k = &content.clock;
        let clock = &mut world.clock;
        clock.state_0278 = k.state_0278;
        clock.sub_state_0614 = k.sub_state_0614;
        clock.paused_22bc = k.paused_22bc;
        clock.first_frame_2248 = k.first_frame_2248;
        clock.prev_ts_224c = k.prev_ts_224c;
        clock.budget_2250 = k.budget_2250;
        clock.speed_22b0 = k.speed_22b0;
        clock.speed_num_22b4 = k.speed_num_22b4;
        clock.speed_den_22b8 = k.speed_den_22b8;
        clock.adaptive_2258 = k.adaptive_2258;
        clock.adapt_a_225c = k.adapt_a_225c;
        clock.cmd_buffer_0284 = k.cmd_buffer_0284;
        clock.rate_idx_22a8 = k.rate_idx_22a8;
        clock.rate_scale_22ac = k.rate_scale_22ac;
        clock.game_ms_1c70 = k.game_ms_1c70;
        clock.sub_counter_22c0 = k.sub_counter_22c0;
        clock.dispatch_mode_1c6c = k.dispatch_mode_1c6c;
        clock.busy_a_02ec = k.busy_a_02ec;
        clock.busy_b_02f4 = k.busy_b_02f4;
        clock.busy_counters = k.busy_counters;
        // 槽记录回写（九域 raw；GAME_STATE 别名同步=回写同一 dword 语义）。
        for (rec, face) in world.session.records.iter_mut().zip(&content.slots) {
            rec.state_0278 = face.state_0278;
            rec.prev_state_027c = face.prev_state_027c;
            rec.cmd_buffer_0284 = face.cmd_buffer_0284;
            rec.joined_0288 = face.joined_0288;
            rec.flag_028c = face.flag_028c;
            rec.net_slot_02dc = face.net_slot_02dc;
            rec.pauser_02dd = face.pauser_02dd;
            rec.save_budget_02e0 = face.save_budget_02e0;
            rec.resume_after_save_02e4 = face.resume_after_save_02e4;
            for (d, v) in rec
                .descriptor_013c
                .iter_mut()
                .zip(face.descriptor_013c.iter())
            {
                *d = *v;
            }
        }
        world.session.local_slot_0610 = content.local_slot_0610;
        clock.local_slot_0610 = content.local_slot_0610;
    }
    // Timer 域+触发器六字段（车道面）。
    if let Some(domain) = chain.script_exec_mut() {
        domain.core.timer_domain = timer_domain;
        for t in &content.triggers {
            let fields = t.fields;
            match domain.core.host.trigger_mut(t.handle) {
                Some(TrigObj::Trigger {
                    flag_020,
                    eval_count_058,
                    exec_count_05c,
                    pending_060,
                    last_result_074,
                    ..
                }) => {
                    *flag_020 = fields[0] as i32;
                    *eval_count_058 = fields[1];
                    *exec_count_05c = fields[2];
                    *pending_060 = fields[3] as i32;
                    *last_result_074 = fields[4] as i32;
                    report.triggers_applied += 1;
                    if fields[5] != 0 {
                        report.flag_078_carried += 1;
                    }
                }
                _ => report.triggers_missing += 1,
            }
        }
    }
    // 暂停镜像对齐（glue judge 口径；违反前置=如实计数不升级为错误）。
    let want_paused = content.map.session_paused;
    let session = chain.session_mut();
    let aligned_by_pause =
        want_paused && !session.lifecycle.paused() && session.lifecycle.pause().is_ok();
    let aligned_by_resume =
        !want_paused && session.lifecycle.paused() && session.lifecycle.resume().is_ok();
    if aligned_by_pause || aligned_by_resume {
        report.pause_mirror_applied = true;
    }
    Ok(report)
}
