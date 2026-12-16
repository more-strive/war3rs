//! E-0327 玩家族（24 名）分派体与世界点迷雾遮蔽判定位。

use super::*;

pub(super) fn dispatch_player(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        "GetPlayerHandicap" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => core.player_trig_geom.players.get_handicap(s),
                None => 1.0,
            };
            real_slot(v)
        }
        "GetPlayerHandicapXP" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => core.player_trig_geom.players.get_handicap_xp(s),
                None => 1.0,
            };
            real_slot(v)
        }
        "SetPlayerHandicap" => {
            if let Some(s) = player_slot(int_arg(args, 0)) {
                core.player_trig_geom
                    .players
                    .set_handicap(s, real_arg(args, 1));
            }
            null_slot()
        }
        "SetPlayerHandicapXP" => {
            if let Some(s) = player_slot(int_arg(args, 0)) {
                core.player_trig_geom
                    .players
                    .set_handicap_xp(s, real_arg(args, 1));
            }
            null_slot()
        }
        "GetPlayerStartLocationX" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => {
                    let idx = core
                        .map_host
                        .players_state
                        .get(&s)
                        .map_or(0, |r| r.start_location);
                    core.map_host
                        .start_locations
                        .get(&idx)
                        .map_or(0.0, |sl| sl.x)
                }
                None => 0.0,
            };
            real_slot(v)
        }
        "GetPlayerStartLocationY" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => {
                    let idx = core
                        .map_host
                        .players_state
                        .get(&s)
                        .map_or(0, |r| r.start_location);
                    core.map_host
                        .start_locations
                        .get(&idx)
                        .map_or(0.0, |sl| sl.y)
                }
                None => 0.0,
            };
            real_slot(v)
        }
        "ForcePlayerStartLocation" => {
            if let Some(s) = player_slot(int_arg(args, 0)) {
                let loc = int_arg(args, 1);
                core.map_host
                    .players_state
                    .entry(s)
                    .or_default()
                    .assign_start_location(loc);
                core.player_trig_geom.players.force_start_location(s, loc);
            }
            null_slot()
        }
        "GetPlayerTaxRate" => {
            let v = match (player_slot(int_arg(args, 0)), player_slot(int_arg(args, 1))) {
                (Some(src), Some(dst)) => {
                    core.player_trig_geom
                        .players
                        .get_tax_rate(src, dst, int_arg(args, 2))
                }
                _ => 0,
            };
            int_slot(v)
        }
        "SetPlayerTaxRate" => {
            if let (Some(src), Some(dst)) =
                (player_slot(int_arg(args, 0)), player_slot(int_arg(args, 1)))
            {
                let flags = core.map_host.map_flags.unwrap_or(0);
                core.player_trig_geom.players.set_tax_rate(
                    src,
                    dst,
                    int_arg(args, 2),
                    int_arg(args, 3),
                    flags,
                );
            }
            null_slot()
        }
        "GetPlayerColor" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => core.map_host.players_state.get(&s).map_or(0, |r| r.color),
                None => 0,
            };
            handle_slot(v)
        }
        "GetPlayerTeam" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => core
                    .map_host
                    .players_state
                    .get(&s)
                    .and_then(|r| r.team)
                    .unwrap_or(0),
                None => 0,
            };
            int_slot(v)
        }
        "GetPlayers" => int_slot(core.map_host.players.unwrap_or(0)),
        "SetPlayerName" => {
            if let Some(s) = player_slot(int_arg(args, 0)) {
                let (txt, id) = match text_arg(core, name, args, 1) {
                    Ok(v) => v,
                    Err(e) => return Some(Err(e)),
                };
                // E-0327 A5：+0x24 同一姓名供 UI 文本与 GetPlayerName 串 ID 读取。
                core.player_trig_geom.players.slot_mut(s).name = txt;
                core.player_names.insert(s, id);
            }
            null_slot()
        }
        "SetPlayerOnScoreScreen" => {
            if let Some(s) = player_slot(int_arg(args, 0)) {
                core.player_trig_geom.players.slot_mut(s).on_score_screen = bool_arg(args, 1);
            }
            null_slot()
        }
        "IsPlayerRacePrefSet" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => {
                    let flags = core
                        .map_host
                        .players_state
                        .get(&s)
                        .map_or(0, |r| r.race_flags);
                    is_race_pref_set(flags, int_arg(args, 1) as u32)
                }
                None => false,
            };
            bool_slot(v)
        }
        "IsPlayerAlly" => {
            let v = match (player_slot(int_arg(args, 0)), player_slot(int_arg(args, 1))) {
                (Some(src), Some(dst)) => (core.alliance_mask(src, 0) & (1u32 << (dst & 31))) != 0,
                _ => false,
            };
            bool_slot(v)
        }
        "IsPlayerEnemy" => {
            let v = match (player_slot(int_arg(args, 0)), player_slot(int_arg(args, 1))) {
                (Some(src), Some(dst)) => (core.alliance_mask(src, 0) & (1u32 << (dst & 31))) == 0,
                _ => false,
            };
            bool_slot(v)
        }
        "GetFilterPlayer" => {
            handle_slot(core.player_trig_geom.triggers.event_ctx.slot8_filter_player)
        }
        // GetWinningPlayer 0x6f1e67e0：门 ==0x80200（slot6==0）取槽 3——三态同步
        // （E-0211 增补Z-2 C12，2026-12-06）：空槽=0／已压=该值；来源未定＝结构化
        // 拒（红线：禁静默 0——GetTriggerPlayer 同策；锚=读方原生体）。
        "GetWinningPlayer" => match core.ctx_slot3 {
            crate::script_runtime::tick_exec::CtxSlot3::Undetermined => {
                return Some(Err(unsupported(
                    name,
                    "ctx 槽 3 来源未定（fire 核/PEVT 压槽 3 形状在档 Z-2§5、该窗值面未钉——禁静默 0；锚 0x6f1e67e0）",
                )));
            }
            state => handle_slot(
                core.player_trig_geom
                    .triggers
                    .event_ctx
                    .get_winning_player(core.ctx_event_key, state.resolved()),
            ),
        },
        "GetTournamentFinishNowPlayer" => {
            let h = core
                .player_trig_geom
                .triggers
                .event_ctx
                .get_tournament_finish_now_player_slot(core.ctx_event_key)
                .map_or(0, |s| PLAYER_HANDLE_BASE.wrapping_add(s));
            handle_slot(h)
        }
        "GetPlayerScore" => {
            let v = match player_slot(int_arg(args, 0)) {
                Some(s) => core.player_trig_geom.players.get_score(s, int_arg(args, 1)),
                None => 0,
            };
            int_slot(v)
        }
        "ForceEnumPlayersCounted" => {
            let f = int_arg(args, 0);
            let filter = int_arg(args, 1);
            let limit = int_arg(args, 2);
            // 过滤式经 is-a `bExp` 门（E-0211 增补Z C7／Z6——核 `0x6f211290` 首段
            // 「以 'bExp' 校验」；R99 未接项 U5）：null／不可达／非 bExp 族＝置空全
            // 过；无叶复合式臂内精确求值（假＝掩码 0／计数 0——逐候选皆出局）；含叶
            // ＝须逐候选压槽 8 同步调 JASS 过滤函数——VM 在场走逐候选续体（E-0211
            // 增补Z U1 闭合；力门先行）、不在场＝结构化拒、零副作用（旧注「非空即
            // 拒」作废）。
            match core.filter_in_arm(filter) {
                FilterVerdict::Blocked(e) => return Some(Err(unsupported(name, e.what))),
                FilterVerdict::PerCandidate => {
                    // 力门先行（句柄不解析→静默、过滤式零调用——同核外壳次序；
                    // F5.fe1）。核入口三清（掩码/计数清零＋'bExp' 校验并持久化
                    // filter 至 [force+0x38]——E-0328 核逐句 #1；逐候选活读承载，
                    // Z-2§4 F5.livefilter）。
                    if !core.forces.contains_key(&f) {
                        return Some(Ok(null_slot()));
                    }
                    let persisted = if filter != 0 && core.host.boolexpr_node(filter).is_some() {
                        Some(filter)
                    } else {
                        None
                    };
                    if let Some(rec) = core.forces.get_mut(&f) {
                        rec.mask = 0;
                        rec.filter = persisted;
                    }
                    core.player_trig_geom.players.force_counts.insert(f, 0);
                    return Some(core.enum_start_in_arm(
                        Box::new(ForceEnumStation::new(
                            "ForceEnumPlayersCounted",
                            crate::jass::native(name).map_or(0, |e| e.fn_va),
                            f,
                            ForceFinish::Counted {
                                limit: limit as u32,
                            },
                        )),
                        filter,
                        (0..12).collect(),
                    ));
                }
                FilterVerdict::Once(pass) => {
                    let (mask, cnt) = if pass {
                        force_enum_players_counted(&core.map_host.slot_states, limit)
                    } else {
                        (0, 0)
                    };
                    if let Some(rec) = core.forces.get_mut(&f) {
                        rec.mask = mask;
                        rec.filter = if filter != 0 && core.host.boolexpr_node(filter).is_some() {
                            Some(filter)
                        } else {
                            None
                        };
                        core.player_trig_geom.players.force_counts.insert(f, cnt);
                    }
                    null_slot()
                }
            }
        }
        "IsMaskedToPlayer" => {
            let x = real_arg(args, 0);
            let y = real_arg(args, 1);
            let v = is_world_point_masked(core, x, y, int_arg(args, 2));
            bool_slot(v)
        }
        "IsLocationMaskedToPlayer" => {
            let loc_h = int_arg(args, 0);
            let p_h = int_arg(args, 1);
            let v = match core.locations.get(&loc_h).copied() {
                Some(loc) => is_world_point_masked(core, loc.x, loc.y, p_h),
                None => false,
            };
            bool_slot(v)
        }
        _ => return None,
    };
    Some(Ok(slot))
}

fn is_world_point_masked(core: &TickExecCore, x: f32, y: f32, player_handle: i32) -> bool {
    let Some(slot) = player_slot(player_handle) else {
        return false;
    };
    // 0x6f1ce680：槽 >= 12（中立槽 12..15）返 0
    if !(0..12).contains(&slot) {
        return false;
    }
    let dom = core.terrain_widget.terrain.domain();
    let (cx, cy) = dom.clamp_xy(x, y);
    core.camera_fog.fog_map.is_masked_to_player(cx, cy, slot)
}
