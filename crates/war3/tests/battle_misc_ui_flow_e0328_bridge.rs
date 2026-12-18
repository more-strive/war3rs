//! E-0328 桥级行为验收（2026-12-03 M2-W 首发；同日续作窗对局线 R80 收口）。
//!
//! `world_runtime::misc_ui_flow` 各域经 `TickExecCore::try_call` 的 native 级行为：
//! 实参名序、门控、跨域单一真相（地图旗/游戏速度/队伍/起始位优先级＝`map_host`；
//! 已研究等级＝`tech_levels`；消息区＝`timed_texts`；荒地位＝`player_trig_geom`）、
//! 结构化拒集合。位级向量与机械名表见 `battle_misc_ui_flow_e0328`。
//!
//! 口径：有真字节向量的值按向量钉；桥是纯函数的透传处与纯函数对账；产品近似
//! （荒地圆域，U-M12）只验「桥 ↔ 纯函数」自洽，不冒充证据。

use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, NativeUnsupported, Slot, RUNTIME_STRING_BASE};
use war3::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use war3::world_runtime::misc_ui_flow::{
    flow_save::{self, SaveIoKind},
    world_aux::{self, DEG2RAD_CORPSE, UNIT_FLAG_RESOURCE},
    E0328_NATIVES,
};
use war3::world_runtime::player_trig_geom::PATHING_BIT_BLIGHT;
use war3::world_runtime::softfloat::soft_mul;
use war3::world_runtime::unit_attrs::UnitTypeDataFace;

fn slot(kind: u8, value: i32) -> Slot {
    Slot { kind, value }
}
fn r(v: f32) -> Slot {
    slot(slot_kind::REAL, v.to_bits() as i32)
}
fn i(v: i32) -> Slot {
    slot(slot_kind::INTEGER, v)
}
fn h(v: i32) -> Slot {
    slot(slot_kind::HANDLE, v)
}
fn s(v: i32) -> Slot {
    slot(slot_kind::STRING, v)
}
/// 玩家句柄（`PLAYER_HANDLE_BASE+slot`）。
fn p(slot_no: i32) -> Slot {
    h(PLAYER_HANDLE_BASE + slot_no)
}
fn call(core: &mut TickExecCore, name: &str, args: &[Slot]) -> Slot {
    core.try_call(name, args)
        .unwrap_or_else(|e| panic!("{name}: {}", e.what))
}
fn iv(core: &mut TickExecCore, name: &str, args: &[Slot]) -> i32 {
    call(core, name, args).value
}
fn rv(core: &mut TickExecCore, name: &str, args: &[Slot]) -> f32 {
    f32::from_bits(call(core, name, args).value as u32)
}
fn err(core: &mut TickExecCore, name: &str, args: &[Slot]) -> NativeUnsupported {
    match core.try_call(name, args) {
        Ok(v) => panic!("{name} 应结构化拒，实得 {v:?}"),
        Err(e) => e,
    }
}
fn unit(core: &mut TickExecCore, owner: i32, id: i32) -> i32 {
    iv(
        core,
        "CreateUnit",
        &[p(owner), i(id), r(0.0), r(0.0), r(0.0)],
    )
}
/// 字面量表：id 0＝null 串（`text_arg` 对 0 早退），第 0 位放占位，有效串自 1 起。
fn literals(core: &mut TickExecCore, names: &[&str]) {
    let mut v = vec!["#null".to_string()];
    v.extend(names.iter().map(|n| n.to_string()));
    core.set_literal_strings(&v);
}
const AWRP: i32 = 0x4177_7270;
const HFOO: i32 = 0x6866_6f6f;
const HPAL: i32 = 0x4870_616c;

// ===== 选择 10 名 =====

#[test]
fn selection_bridge() {
    let mut core = TickExecCore::new();
    // EnableDragSelect/EnablePreSelect/EnableSelect 三开关。
    call(&mut core, "EnableDragSelect", &[i(1), i(0)]);
    call(&mut core, "EnablePreSelect", &[i(1), i(0)]);
    call(&mut core, "EnableSelect", &[i(1), i(1)]);
    let sel = &core.misc_ui_flow().selection;
    assert_eq!(
        (
            sel.toggles.drag_state,
            sel.toggles.drag_ui,
            sel.toggles.pre_state,
            sel.toggles.pre_ui,
            sel.toggles.sel_state,
            sel.toggles.sel_ui
        ),
        (1, 0, 1, 0, 1, 1)
    );
    // SelectUnit：可选旗门（`byte[unit+0x20] & 2`）＋12 上限；IsUnitSelected 同步表。
    let mut ids = Vec::new();
    for _ in 0..13 {
        ids.push(unit(&mut core, 0, HFOO));
    }
    call(&mut core, "SelectUnit", &[h(ids[0]), i(0)]);
    assert_eq!(
        iv(&mut core, "IsUnitSelected", &[h(ids[0]), p(0)]),
        0,
        "不可选旗→不入表"
    );
    for (n, &u) in ids.iter().enumerate() {
        // 可选旗注入＝SetSelectable（FUN_6f67a8c0）产品面（2026-12-18 承载域
        // 勘正：byte[unit+0x20] bit1 专字段，旧 class_bits_248 站位退役）。
        core.set_unit_selectable(u, true);
        call(&mut core, "SelectUnit", &[h(u), i(1)]);
        assert_eq!(
            u32::from(n < 12),
            iv(&mut core, "IsUnitSelected", &[h(u), p(0)]) as u32,
            "第 {n} 名"
        );
    }
    // 本地表只在非联机/非录像回落。
    core.misc_ui_flow_mut()
        .selection
        .local
        .entry(0)
        .or_default()
        .add(4242);
    assert_eq!(
        iv(&mut core, "IsUnitSelected", &[i(4242), p(0)]),
        1,
        "单机查本地表"
    );
    core.set_multiplayer(true);
    assert_eq!(
        iv(&mut core, "IsUnitSelected", &[i(4242), p(0)]),
        0,
        "联机不查本地表"
    );
    core.set_multiplayer(false);
    // GroupEnumUnitsSelected：组须在册；含叶 filter＝native 臂内同步嵌套 VM 调用
    // （未接项 U1 的无 VM 面）→结构化拒。旧注「非空 filter＝求值体未取→结构化拒」
    // 作废——E-0211 增补Z C7／Z6：null／不可达／非 bExp 族＝置空全收、无叶复合式
    // 精确求值（验收＝`battle_boolexpr_e0211::filter_stations`）。
    let g = iv(&mut core, "CreateGroup", &[]);
    let stale = iv(&mut core, "CreateGroup", &[]);
    call(&mut core, "GroupEnumUnitsSelected", &[h(g), p(0), i(0)]);
    assert_eq!(core.groups()[&g].members.len(), 12, "同步选表 12 名入组");
    call(&mut core, "SelectUnit", &[h(ids[0]), i(0)]);
    call(&mut core, "GroupEnumUnitsSelected", &[h(g), p(0), i(0)]);
    assert_eq!(core.groups()[&g].members.len(), 11, "清空重建");
    assert!(core.groups()[&stale].members.is_empty(), "未枚举的组不动");
    // `Filter(code)` 同建 CFilterFunc 叶（增补Z Z5）。
    let f = iv(&mut core, "Filter", &[i(0x1000)]);
    let e = err(&mut core, "GroupEnumUnitsSelected", &[h(g), p(0), h(f)]);
    assert_eq!(e.anchor, 0x6f1e_6bf0);
    assert!(e.what.contains("boolexpr"), "{}", e.what);
    // ClearSelection：清本地玩家同步选集。
    call(&mut core, "ClearSelection", &[]);
    assert!(core.misc_ui_flow().selection.selected_units(0).is_empty());
    // SyncSelections：挂起一帧。
    call(&mut core, "SyncSelections", &[]);
    assert_eq!(core.misc_ui_flow().selection.sync_pending_frames, 1);
    // GetPlayerSelectable：bit 6（SetPlayerRaceSelectable 独占写）；null→0。
    assert_eq!(iv(&mut core, "GetPlayerSelectable", &[p(1)]), 0);
    call(&mut core, "SetPlayerRaceSelectable", &[p(1), i(1)]);
    assert_eq!(iv(&mut core, "GetPlayerSelectable", &[p(1)]), 1);
    assert_eq!(iv(&mut core, "GetPlayerSelectable", &[i(0)]), 0, "null→0");
    // ForceCampaignSelectScreen：四域副作用。
    call(&mut core, "ForceCampaignSelectScreen", &[]);
    let st = core.misc_ui_flow();
    assert!(st.selection.campaign_select_forced);
    assert_eq!(
        (st.selection.global_6fb69018, st.selection.global_6fb69028),
        (Some(-1), Some(7))
    );
    assert_eq!(
        st.cine_ui.minimap_filter_buttons,
        [0, 0],
        "禁小地图滤镜按钮"
    );
    assert_eq!(
        st.minimap.ally_color_filter,
        Some(0),
        "复位友军色偏好 0x38=0"
    );
    assert_eq!(st.flow.no_save_replay, 1, "调 DoNotSaveReplay");
}

// ===== 对话/文本 14 名＋电影滤镜/过场 UI =====

#[test]
fn dialog_and_text_bridge() {
    let mut core = TickExecCore::new();
    literals(&mut core, &["Ok", "Cancel", "Hello"]);
    let d = iv(&mut core, "DialogCreate", &[]);
    call(&mut core, "DialogAddButton", &[h(d), s(1), i(0)]);
    call(&mut core, "DialogAddButton", &[h(d), s(2), i(0)]);
    assert_eq!(core.dialogs()[&d].buttons.len(), 2);
    call(&mut core, "DialogClear", &[h(d)]);
    assert!(
        core.dialogs()[&d].buttons.is_empty(),
        "清按钮链表，dialog 仍在册"
    );
    call(&mut core, "DialogSetAsync", &[h(d)]);
    assert!(core.misc_ui_flow().dialog_ext.dialogs[&d].async_flag);
    call(&mut core, "DialogDestroy", &[h(d)]);
    assert!(
        core.misc_ui_flow().dialog_ext.dialogs[&d].destroy_requested,
        "延迟销毁请求"
    );
    assert!(core.dialogs().contains_key(&d), "不立即除名（E-0292）");
    call(&mut core, "DialogSetAsync", &[i(0x99)]);
    assert!(
        !core.misc_ui_flow().dialog_ext.dialogs.contains_key(&0x99),
        "解析门 miss 静默"
    );
    // 双事件码门：GetClickedDialog 读 [evt+0x20]、GetClickedButton 读 [evt+0x2c]。
    core.set_event_ctx(0x8025a, 77);
    core.set_event_ctx_field20(0x3000_0001);
    core.set_event_ctx_field2c(0x4000_0001);
    assert_eq!(iv(&mut core, "GetClickedDialog", &[]), 0x3000_0001);
    assert_eq!(iv(&mut core, "GetClickedButton", &[]), 0x4000_0001);
    core.set_event_ctx(0x8025c, 78);
    assert_eq!(
        iv(&mut core, "GetClickedButton", &[]),
        0x4000_0001,
        "第二事件码同门"
    );
    core.set_event_ctx(0x8025b, 79);
    assert_eq!(iv(&mut core, "GetClickedDialog", &[]), 0, "非双码门→0");
    // DisplayTextToPlayer：仅本地玩家（槽 0）投递；时长＝SSE 链（TXT-04：5 字→3.5f）。
    call(
        &mut core,
        "DisplayTextToPlayer",
        &[p(1), r(0.1), r(0.2), s(3)],
    );
    assert!(core.timed_texts().is_empty(), "非本地玩家不投递");
    call(
        &mut core,
        "DisplayTextToPlayer",
        &[p(0), r(0.1), r(0.2), s(3)],
    );
    let t = &core.timed_texts()[0];
    assert_eq!(
        (t.player_slot, t.x, t.y, t.text_id, t.prefix_player_name),
        (0, 0.1, 0.2, 3, false)
    );
    assert_eq!(
        t.duration.to_bits(),
        0x4060_0000,
        "\"Hello\" 5 字：5×0.1f+3.0f＝3.5f"
    );
    call(&mut core, "ClearTextMessages", &[]);
    assert!(core.timed_texts().is_empty());
    assert_eq!(core.misc_ui_flow().dialog_ext.clear_text_count, 1);
    // DisplayLoadDialog：单机非录像门。
    call(&mut core, "DisplayLoadDialog", &[]);
    assert_eq!(core.misc_ui_flow().dialog_ext.load_dialog_requests, 1);
    core.set_replay(true);
    call(&mut core, "DisplayLoadDialog", &[]);
    core.set_replay(false);
    core.set_multiplayer(true);
    call(&mut core, "DisplayLoadDialog", &[]);
    core.set_multiplayer(false);
    assert_eq!(
        core.misc_ui_flow().dialog_ext.load_dialog_requests,
        1,
        "录像/联机门不过"
    );
    // TimerDialog：速度与色值（实参 red,green,blue,alpha → A<<24|R<<16|G<<8|B）。
    let timer = iv(&mut core, "CreateTimer", &[]);
    let td = iv(&mut core, "CreateTimerDialog", &[h(timer)]);
    call(&mut core, "TimerDialogSetSpeed", &[h(td), r(2.5)]);
    call(
        &mut core,
        "TimerDialogSetTimeColor",
        &[h(td), i(0x11), i(0x22), i(0x33), i(0xff)],
    );
    call(
        &mut core,
        "TimerDialogSetTitleColor",
        &[h(td), i(0x44), i(0x55), i(0x66), i(0x80)],
    );
    let ext = core.misc_ui_flow().timer_dialogs[&td];
    assert_eq!(
        (ext.speed, ext.time_color, ext.title_color),
        (2.5, 0xff11_2233, 0x8044_5566)
    );
    assert_eq!(iv(&mut core, "IsTimerDialogDisplayed", &[h(td)]), 0);
    call(&mut core, "TimerDialogDisplay", &[h(td), i(1)]);
    assert_eq!(
        iv(&mut core, "IsTimerDialogDisplayed", &[h(td)]),
        1,
        "读 timer_dialogs 显示旗"
    );
    assert_eq!(
        iv(&mut core, "IsTimerDialogDisplayed", &[i(0x99)]),
        0,
        "解析失败→0"
    );
    call(&mut core, "DestroyTimerDialog", &[h(td)]);
    assert!(core.misc_ui_flow().timer_dialogs[&td].destroy_requested);
    assert!(
        core.timer_dialogs().contains_key(&td),
        "延迟销毁请求，不除名"
    );
}

#[test]
fn cine_filter_and_ui_bridge() {
    let mut core = TickExecCore::new();
    literals(&mut core, &["tex", "key"]);
    // CF-1：blend 0..5 恒等转发；>=6 忽略；负值域外拒。
    for m in 0..6 {
        call(&mut core, "SetCineFilterBlendMode", &[i(m)]);
        assert_eq!(core.misc_ui_flow().cine.blend_mode, Some(m as u32));
    }
    call(&mut core, "SetCineFilterBlendMode", &[i(99)]);
    assert_eq!(core.misc_ui_flow().cine.blend_mode, Some(5));
    assert!(err(&mut core, "SetCineFilterBlendMode", &[i(-1)])
        .what
        .contains("负"));
    // CF-2：texMapFlags 0→1,1→5,2→1,3→5；4 忽略。
    for (f, want) in [(0, 1u32), (1, 5), (2, 1), (3, 5), (4, 5)] {
        call(&mut core, "SetCineFilterTexMapFlags", &[i(f)]);
        assert_eq!(
            core.misc_ui_flow().cine.tex_map_flags,
            Some(want),
            "flags={f}"
        );
    }
    assert!(err(&mut core, "SetCineFilterTexMapFlags", &[i(-1)])
        .what
        .contains("负"));
    // CF-3/4：duration/displayed、UV 排序、颜色 (red,green,blue,alpha)。
    call(&mut core, "SetCineFilterDuration", &[r(4.5)]);
    call(&mut core, "DisplayCineFilter", &[i(0)]);
    assert_eq!(iv(&mut core, "IsCineFilterDisplayed", &[]), 0);
    call(&mut core, "DisplayCineFilter", &[i(1)]);
    assert_eq!(iv(&mut core, "IsCineFilterDisplayed", &[]), 1);
    assert_eq!(core.misc_ui_flow().cine.duration, 4.5);
    call(
        &mut core,
        "SetCineFilterStartUV",
        &[r(0.8), r(0.2), r(0.1), r(0.9)],
    );
    call(
        &mut core,
        "SetCineFilterEndUV",
        &[r(0.0), r(1.0), r(0.5), r(0.25)],
    );
    call(
        &mut core,
        "SetCineFilterStartColor",
        &[i(0x11), i(0x22), i(0x33), i(0xff)],
    );
    call(
        &mut core,
        "SetCineFilterEndColor",
        &[i(1), i(2), i(3), i(4)],
    );
    call(&mut core, "SetCineFilterTexture", &[s(1)]);
    let c = &core.misc_ui_flow().cine;
    assert_eq!(c.start_uv, Some([0.1, 0.2, 0.8, 0.9]));
    assert_eq!(c.end_uv, Some([0.0, 0.25, 0.5, 1.0]));
    assert_eq!(
        (c.start_color, c.end_color),
        (Some(0xff11_2233), Some(0x0401_0203))
    );
    assert_eq!(c.texture_id, Some(1));
    // 过场 UI：[+0x180] 四态、UserControl/UserUI/Subtitles/Occlusion。
    for (flag, fade, want) in [(0, 1.0, 1), (1, 1.0, 2), (0, 0.0, 3), (1, 0.0, 4)] {
        call(&mut core, "ShowInterface", &[i(flag), r(fade)]);
        assert_eq!(
            core.misc_ui_flow().cine_ui.interface_state,
            want,
            "flag={flag} fade={fade}"
        );
    }
    call(&mut core, "EnableUserControl", &[i(1)]);
    call(&mut core, "EnableUserUI", &[i(1)]);
    call(&mut core, "ForceCinematicSubtitles", &[i(1)]);
    call(&mut core, "EnableOcclusion", &[i(1)]);
    call(&mut core, "EnableMinimapFilterButtons", &[i(1), i(0)]);
    let ui = &core.misc_ui_flow().cine_ui;
    assert_eq!(
        (ui.user_control, ui.world_user_control_off, ui.user_ui),
        (1, 0, 1)
    );
    assert_eq!((ui.force_subtitles, ui.occlusion), (1, 1));
    assert_eq!(ui.minimap_filter_buttons, [1, 0]);
    // SetCinematicScene 六实参（portraitUnitId,color,speakerTitle,text,sceneDuration,
    // voiceoverDuration）。
    call(
        &mut core,
        "SetCinematicScene",
        &[i(HPAL), h(5), s(1), s(2), r(4.0), r(7.5)],
    );
    let sc = core.misc_ui_flow().cine_ui.cinematic_scene.unwrap();
    assert_eq!(
        (
            sc.portrait_unit_id,
            sc.player_color,
            sc.speaker_title_id,
            sc.text_id,
            sc.scene_duration,
            sc.voiceover_duration
        ),
        (HPAL, 5, 1, 2, 4.0, 7.5)
    );
    call(&mut core, "EndCinematicScene", &[]);
    assert!(core.misc_ui_flow().cine_ui.cinematic_scene.is_none());
    call(&mut core, "ForceUIKey", &[s(2)]);
    call(&mut core, "ForceUICancel", &[]);
    assert_eq!(core.misc_ui_flow().cine_ui.ui_force_requests.len(), 2);
    call(&mut core, "PlayCinematic", &[s(1)]);
    call(&mut core, "PlayModelCinematic", &[s(2)]);
    call(&mut core, "SetIntroShotModel", &[s(1)]);
    call(&mut core, "SetIntroShotText", &[s(2)]);
    let ui = &core.misc_ui_flow().cine_ui;
    assert_eq!(
        (ui.play_cinematic, ui.play_model_cinematic),
        (Some(1), Some(2))
    );
    assert_eq!(
        (ui.intro_shot_model, ui.intro_shot_text),
        (Some(1), Some(2))
    );
    // DestroyFilter：从 filterfuncs 摘除；重复静默。
    let f = iv(&mut core, "Filter", &[i(0x1000)]);
    assert!(core.filterfuncs().contains_key(&f));
    call(&mut core, "DestroyFilter", &[h(f)]);
    assert!(!core.filterfuncs().contains_key(&f));
    call(&mut core, "DestroyFilter", &[h(f)]);
}

// ===== 世界辅助交互 =====

#[test]
fn world_aux_bridge() {
    let mut core = TickExecCore::new();
    literals(&mut core, &["icon", "Footman", "Default string"]);
    // 小地图：PingMinimap 缺省色未知（None）；PingMinimapEx(x,y,dur,r,g,b,extra)。
    call(
        &mut core,
        "PingMinimapEx",
        &[r(1.0), r(2.0), r(5.0), i(0x11), i(0x22), i(0x33), i(1)],
    );
    call(&mut core, "PingMinimap", &[r(3.0), r(4.0), r(7.0)]);
    let ring = &core.misc_ui_flow().minimap.ring;
    assert_eq!(ring.len(), 2);
    assert_eq!(
        (
            ring[0].x,
            ring[0].y,
            ring[0].duration,
            ring[0].color,
            ring[0].extra_effects
        ),
        (1.0, 2.0, 5.0, Some(0xff11_2233), true)
    );
    assert_eq!(
        (ring[1].x, ring[1].duration, ring[1].color),
        (3.0, 7.0, None)
    );
    for k in 0..20 {
        call(&mut core, "PingMinimap", &[r(k as f32), r(0.0), r(1.0)]);
    }
    assert_eq!(core.misc_ui_flow().minimap.ring.len(), 16, "16 槽环");
    assert_eq!(core.misc_ui_flow().minimap.ring[15].x, 19.0, "最新在尾");
    // 偏好 0x38（Get 返回型 I，读侧 val!=0）／0x39（B）。
    assert_eq!(iv(&mut core, "GetAllyColorFilterState", &[]), 0, "未置");
    call(&mut core, "SetAllyColorFilterState", &[i(3)]);
    assert_eq!(
        core.misc_ui_flow().minimap.ally_color_filter,
        Some(3),
        "原样存"
    );
    assert_eq!(
        iv(&mut core, "GetAllyColorFilterState", &[]),
        1,
        "读侧归一化"
    );
    call(&mut core, "SetAllyColorFilterState", &[i(0)]);
    assert_eq!(iv(&mut core, "GetAllyColorFilterState", &[]), 0);
    call(&mut core, "SetCreepCampFilterState", &[i(1)]);
    assert_eq!(iv(&mut core, "GetCreepCampFilterState", &[]), 1);
    // SetAltMinimapIcon 16px 门（宽度未解析＝放行注记；宿主给了非 16 即拒）。
    call(&mut core, "SetAltMinimapIcon", &[s(1)]);
    assert_eq!(core.misc_ui_flow().minimap.alt_icon, Some(1));
    core.misc_ui_flow_mut().world.alt_icon_width = Some(32);
    call(&mut core, "SetAltMinimapIcon", &[s(1)]);
    assert_eq!(core.misc_ui_flow().minimap.alt_icon_rejected, 1);
    // 人口占用：unit_attrs 类型数据（+0x60 made／+0x5c used）。
    core.unit_attrs_mut().register_type_data(
        HFOO,
        UnitTypeDataFace {
            food_made: 2,
            food_used: 3,
            ..UnitTypeDataFace::default()
        },
    );
    assert_eq!(iv(&mut core, "GetFoodMade", &[i(HFOO)]), 2);
    assert_eq!(iv(&mut core, "GetFoodUsed", &[i(HFOO)]), 3);
    assert_eq!(iv(&mut core, "GetFoodUsed", &[i(0x1234)]), 0, "未登记→0");
    // GetTeams／GetStartLocPrio*：读 map_host 既有存储。
    call(&mut core, "SetTeams", &[i(5)]);
    assert_eq!(iv(&mut core, "GetTeams", &[]), 5);
    call(&mut core, "DefineStartLocation", &[i(0), r(-64.0), r(64.0)]);
    call(&mut core, "SetStartLocPrio", &[i(0), i(1), i(3), i(2)]);
    assert_eq!(iv(&mut core, "GetStartLocPrio", &[i(0), i(1)]), 2);
    assert_eq!(iv(&mut core, "GetStartLocPrioSlot", &[i(0), i(1)]), 3);
    assert_eq!(iv(&mut core, "GetStartLocPrio", &[i(0), i(0)]), 0, "缺项→0");
    assert_eq!(
        iv(&mut core, "GetStartLocPrioSlot", &[i(12), i(0)]),
        0,
        "界检 i<12"
    );
    // 密度。
    assert_eq!(iv(&mut core, "GetCreatureDensity", &[]), 0, "未写读 0");
    call(&mut core, "SetCreatureDensity", &[i(75)]);
    call(&mut core, "SetResourceDensity", &[i(-3)]);
    assert_eq!(
        (
            iv(&mut core, "GetCreatureDensity", &[]),
            iv(&mut core, "GetResourceDensity", &[])
        ),
        (75, -3)
    );
    // GetResearched：键 0x80223..25 读 [evt+0x44]，0x80248..4a 读 [evt+0x2c]。
    core.set_event_ctx(0x80224, 0);
    core.set_event_ctx_field44(0x5268_6d65);
    core.set_event_ctx_field2c(0x5268_6d66);
    assert_eq!(iv(&mut core, "GetResearched", &[]), 0x5268_6d65);
    core.set_event_ctx(0x8024a, 0);
    assert_eq!(iv(&mut core, "GetResearched", &[]), 0x5268_6d66);
    core.set_event_ctx(0x80226, 0);
    assert_eq!(iv(&mut core, "GetResearched", &[]), 0, "失配→0");
    // IsSuspendedXP 四态（XP-1）。
    let footman = unit(&mut core, 0, HFOO);
    let paladin = unit(&mut core, 0, HPAL);
    assert_eq!(iv(&mut core, "IsSuspendedXP", &[i(0)]), 1, "null→1");
    assert_eq!(iv(&mut core, "IsSuspendedXP", &[h(footman)]), 1, "非英雄→1");
    assert_eq!(
        iv(&mut core, "IsSuspendedXP", &[h(paladin)]),
        0,
        "真英雄→下钻值"
    );
    call(&mut core, "SuspendHeroXP", &[h(paladin), i(1)]);
    assert_eq!(
        iv(&mut core, "IsSuspendedXP", &[h(paladin)]),
        1,
        "真英雄挂起"
    );
    call(&mut core, "SuspendHeroXP", &[h(paladin), i(0)]);
    core.set_unit_flags_5c(paladin, 0x4000_0000);
    assert_eq!(iv(&mut core, "IsSuspendedXP", &[h(paladin)]), 1, "幻象→1");
    // GetObjectName：null 入口→null 串；缺失回退 "Default string"；产串＝字面量
    // 域优先、未命中入 core 串堆（12dc7972 2026-12-11 串堆迁 core：stream_vm.rs
    // RUNTIME_STRING_BASE=0x7000_0000 起内容寻址＋misc_ui_flow_natives/mod.rs
    // out_string intern 臂——原「产出串不在字面量表」结构化拒面闭）。
    assert_eq!(call(&mut core, "GetObjectName", &[i(0)]).value, 0);
    assert_eq!(call(&mut core, "GetObjectName", &[i(0x1234)]).value, 3);
    core.unit_attrs_mut()
        .id_to_string
        .insert(HFOO, "Footman".into());
    assert_eq!(call(&mut core, "GetObjectName", &[i(HFOO)]).value, 2);
    core.unit_attrs_mut()
        .id_to_string
        .insert(HPAL, "Paladin".into());
    let v = call(&mut core, "GetObjectName", &[i(HPAL)]).value;
    assert_eq!(
        v, RUNTIME_STRING_BASE,
        "字面量未命中→堆首 id（内容寻址，不静默返 null）"
    );
    assert_eq!(core.strings.get(v), Some("Paladin"), "堆 id 可读回内容");
    // 荒地位（共享寻路格高字节 bit 0x20）：SetBlightPoint 单格写/清；IsPointBlighted。
    // 格下标＝产品近似 `blight_cell_of`（U-M12，非原版判式）——此处只验桥 ↔ 域存储一致。
    // BLIGHT-W2 R160 C-B3：SetBlightPoint 格量化=对齐形（FUN_6f472320 先
    // ±64/128 对齐再 0x6f1ce680 换算）——输入 (100,300)→align(100)=128、
    // align(300)=256＝写格 (1,2)（世界 [128,256)×[256,384)＝原 floor 直接
    // 量化点的东格——对齐形差 {0,1} 面锁定）；IsPointBlighted 查询点取写格
    // 世界域内 (200,300)（寻路格 (38,33)∈写区）。
    let (c, row) =
        war3::world_runtime::terrain_widget::pathing_cell_of(200.0, 300.0, -1024.0, -768.0);
    let mask = u32::from(PATHING_BIT_BLIGHT) << 24;
    let before = core.terrain_widget().pathing.get_cell(c as u32, row as u32);
    call(
        &mut core,
        "SetBlightPoint",
        &[p(0), r(100.0), r(300.0), i(1)],
    );
    assert_eq!(iv(&mut core, "IsPointBlighted", &[r(200.0), r(300.0)]), 1);
    assert_eq!(iv(&mut core, "IsPointBlighted", &[r(60.0), r(300.0)]), 0);
    assert!(core
        .player_trig_geom()
        .geom
        .blight_cells
        .contains_key(&(1, 2)));
    let after = core.terrain_widget().pathing.get_cell(c as u32, row as u32);
    assert_eq!(
        after.map(|v| v & !mask),
        before.map(|v| v & !mask),
        "只动荒地位"
    );
    assert_eq!(
        after.map(|v| v & mask),
        Some(mask),
        "寻路子格高字节 bit 0x20"
    );
    // 清除输入点=写清同格 (1,2)（对齐形对称——(200,300) 会对齐到东格
    // (2,2)＝清他格）。
    call(
        &mut core,
        "SetBlightPoint",
        &[p(0), r(100.0), r(300.0), i(0)],
    );
    assert_eq!(
        iv(&mut core, "IsPointBlighted", &[r(200.0), r(300.0)]),
        0,
        "清除"
    );
    // SetBlight 圆域：产品近似 blight_disc_cells（U-M12）——桥落格集与纯函数一致。
    call(
        &mut core,
        "SetBlight",
        &[p(0), r(0.0), r(0.0), r(200.0), i(1)],
    );
    // BLIGHT-W2 R160 C-B1：radius 200→r'=256→esi=2 十字盘五矩形，中心
    // (0,0) 格 (0,0) 的负偏移角被刷写原语 0x6f473a70 负→0 钳＝引擎忠实形
    // 6 格（机械直列：矩形1→行0 x∈{0,1,2}／矩形2→{0,1}／矩形3→行1 {0,1}／
    // 矩形4→(0,0)／矩形5→(0,2)）；U-M12 近似面退役（esi≤2 定谳矩形）。
    let expect: std::collections::BTreeSet<(i32, i32)> =
        [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (0, 2)]
            .into_iter()
            .collect();
    let got: std::collections::BTreeSet<(i32, i32)> = core
        .player_trig_geom()
        .geom
        .blight_cells
        .keys()
        .copied()
        .collect();
    assert_eq!(
        got, expect,
        "桥落格集＝tile 核 esi 分段形（BLIGHT-W2 R160）"
    );
    assert!(got.contains(&(0, 0)) && got.len() > 1);
    let n = got.len();
    call(
        &mut core,
        "SetBlight",
        &[i(0), r(0.0), r(0.0), r(200.0), i(1)],
    );
    call(
        &mut core,
        "SetBlightPoint",
        &[i(0), r(500.0), r(500.0), i(1)],
    );
    assert_eq!(
        core.player_trig_geom().geom.blight_cells.len(),
        n,
        "玩家解析失败→不动"
    );
    call(
        &mut core,
        "SetBlight",
        &[p(1), r(0.0), r(0.0), r(200.0), i(0)],
    );
    assert!(
        core.player_trig_geom().geom.blight_cells.is_empty(),
        "圆域清除"
    );
    // Waygate：'Awrp' 能力在册＋槽句柄合法才生效。
    let gate = unit(&mut core, 0, HFOO);
    assert_eq!(iv(&mut core, "WaygateGetDestinationX", &[h(gate)]), 0);
    call(&mut core, "UnitAddAbility", &[h(gate), i(AWRP)]);
    call(
        &mut core,
        "WaygateSetDestination",
        &[h(gate), r(10.9), r(20.1)],
    );
    assert_eq!(
        rv(&mut core, "WaygateGetDestinationX", &[h(gate)]),
        0.0,
        "无槽句柄→0.0f"
    );
    core.set_waygate_slot(gate, 3);
    call(
        &mut core,
        "WaygateSetDestination",
        &[h(gate), r(10.9), r(20.1)],
    );
    assert_eq!(
        (
            rv(&mut core, "WaygateGetDestinationX", &[h(gate)]),
            rv(&mut core, "WaygateGetDestinationY", &[h(gate)])
        ),
        (10.5, 20.5),
        "WG-XY1：floor 存、+0.5f 格心"
    );
    assert_eq!(iv(&mut core, "WaygateIsActive", &[h(gate)]), 0);
    call(&mut core, "WaygateActivate", &[h(gate), i(1)]);
    assert_eq!(iv(&mut core, "WaygateIsActive", &[h(gate)]), 1);
    assert_eq!(
        core.units()[&gate].flags_5c & (1 << 0xb),
        1 << 0xb,
        "能力 bit 0xb 同步"
    );
    call(&mut core, "WaygateActivate", &[h(gate), i(0)]);
    assert_eq!(
        (
            iv(&mut core, "WaygateIsActive", &[h(gate)]),
            core.units()[&gate].flags_5c & (1 << 0xb)
        ),
        (0, 0)
    );
    // 资源/指示器/尸体/守卫位。
    let mine = unit(&mut core, 1, HFOO);
    call(&mut core, "AddResourceAmount", &[h(mine), i(50)]);
    assert_eq!(core.units()[&mine].resource_amount, None, "无资源旗不动");
    core.set_unit_flags_5c(mine, UNIT_FLAG_RESOURCE);
    call(&mut core, "AddResourceAmount", &[h(mine), i(50)]);
    call(&mut core, "AddResourceAmount", &[h(mine), i(7)]);
    assert_eq!(core.units()[&mine].resource_amount, Some(57));
    for k in 0..9 {
        call(
            &mut core,
            "AddIndicator",
            &[h(k), i(k), i(2), i(3), i(0xff)],
        );
    }
    let ind = &core.misc_ui_flow().world.indicators;
    assert_eq!(
        (ind.len(), ind[7].widget, ind[7].argb),
        (8, 8, 0xff08_0203),
        "8 槽滑窗"
    );
    // CreateCorpse：朝向＝软浮点乘（增补一 CORPSE-01..11）。
    let corpse = call(
        &mut core,
        "CreateCorpse",
        &[p(0), i(HFOO), r(10.0), r(20.0), r(270.0)],
    )
    .value;
    assert_ne!(corpse, 0);
    let rec = core.misc_ui_flow().world.corpses[0];
    assert_eq!(
        (rec.handle, rec.player_slot, rec.unit_id, rec.x, rec.y),
        (corpse, Some(0), HFOO, 10.0, 20.0)
    );
    assert_eq!(rec.facing_rad.to_bits(), 0x4096_cbe3, "CORPSE-04");
    assert_eq!(
        rec.facing_rad.to_bits(),
        soft_mul(270.0, DEG2RAD_CORPSE).to_bits()
    );
    call(&mut core, "RemoveGuardPosition", &[h(mine)]);
    call(&mut core, "RemoveAllGuardPositions", &[p(1)]);
    assert_eq!(
        core.misc_ui_flow().world.guard_positions_removed,
        vec![mine, -2]
    );
    call(&mut core, "ChooseRandomCreep", &[i(2)]);
    assert_eq!(iv(&mut core, "ChooseRandomCreep", &[i(2)]), 0, "空池→0");
    core.misc_ui_flow_mut().world.creep_pool = vec![(HFOO, 2), (0x6e6b_6e63, 2), (HPAL, 2)];
    let pick = iv(&mut core, "ChooseRandomCreep", &[i(2)]);
    assert!(pick == HFOO || pick == 0x6e6b_6e63, "英雄首字节候选被滤");
    let dom = core.terrain_widget().terrain.domain();
    let wb = iv(&mut core, "GetWorldBounds", &[]);
    let rect = core.rects()[&wb];
    assert_eq!(
        (rect.min_x, rect.min_y, rect.max_x, rect.max_y),
        (dom.min_x, dom.min_y, dom.max_x, dom.max_y)
    );
}

/// 实现体未取证的 5 名（`TableUnsupported`：措辞含「实现体未取证」、锚＝入口 VA）。
#[test]
fn table_unsupported_set() {
    // **R94（E-0328 增补二 M6–M7 消费）**：原 5 名「实现体未取证」具名拒已按真字节
    // 契约落臂——空参/无效参不再结构化拒，改为零副作用返回（M6 读 0、M7 早退）。
    // 入口 VA 仍须与名表一致（本锁改为「锚表同名表」对拍）。
    let mut core = TickExecCore::new();
    for (name, va) in [
        ("ForceEnumAllies", 0x6f1e_0d10u32),
        ("ForceEnumEnemies", 0x6f1e_0d50),
        ("GetAttacker", 0x6f1e_16b0),
        ("GetRescuer", 0x6f1e_4630),
        ("GetConstructedStructure", 0x6f1e_1d90),
    ] {
        assert_eq!(
            war3::jass::native(name).map(|n| n.fn_va),
            Some(va),
            "{name} 入口 VA 与名表一致"
        );
        // 无效参零副作用：force/player 无效 → M7 早退；键缺席 → M6 读 0。
        assert_eq!(iv(&mut core, name, &[i(0), i(0)]), 0, "{name} 无效参返 0");
    }
}

// ===== 科技升级 4 名 =====

#[test]
fn tech_bridge() {
    let mut core = TickExecCore::new();
    let tech = 0x5268_6d65;
    // TECH-2：flags spec=0x10／all=0x18；等级单一真相＝tech_levels。
    call(&mut core, "AddPlayerTechResearched", &[p(0), i(tech), i(2)]);
    assert_eq!(
        iv(&mut core, "GetPlayerTechCount", &[p(0), i(tech), i(1)]),
        2
    );
    assert_eq!(
        iv(&mut core, "GetPlayerTechCount", &[p(0), i(tech), i(0)]),
        2
    );
    assert_eq!(
        iv(&mut core, "GetPlayerTechCount", &[p(1), i(tech), i(0)]),
        0,
        "按玩家分键"
    );
    assert_eq!(
        call(&mut core, "GetPlayerTechResearched", &[p(0), i(tech)]).value,
        1,
        "读侧同表"
    );
    // Set：单调递增，不支持降级。
    call(&mut core, "SetPlayerTechResearched", &[p(0), i(tech), i(1)]);
    assert_eq!(
        iv(&mut core, "GetPlayerTechCount", &[p(0), i(tech), i(1)]),
        2
    );
    call(&mut core, "SetPlayerTechResearched", &[p(0), i(tech), i(5)]);
    assert_eq!(
        iv(&mut core, "GetPlayerTechCount", &[p(0), i(tech), i(1)]),
        5
    );
    // 子项递归计数（依赖表宿主注入）。
    core.typed_children_register(tech, &[0x5268_6d66]);
    call(
        &mut core,
        "AddPlayerTechResearched",
        &[p(0), i(0x5268_6d66), i(1)],
    );
    assert_eq!(
        iv(&mut core, "GetPlayerTechCount", &[p(0), i(tech), i(1)]),
        6,
        "含子项"
    );
    call(
        &mut core,
        "AddPlayerTechResearched",
        &[i(0x99), i(tech), i(9)],
    );
    assert_eq!(
        iv(&mut core, "GetPlayerTechCount", &[p(0), i(tech), i(1)]),
        6,
        "玩家解析失败→不动"
    );
    // TECH-1：K-6 无符号钳位；单位解析门。
    let u = unit(&mut core, 0, HFOO);
    for (pct, want) in [(-5, 100), (0, 0), (42, 42), (100, 100), (150, 100)] {
        call(&mut core, "UnitSetUpgradeProgress", &[h(u), i(pct)]);
        assert_eq!(
            core.misc_ui_flow().tech.upgrade_progress[&u],
            want,
            "pct={pct}"
        );
    }
    call(&mut core, "UnitSetUpgradeProgress", &[i(0x99), i(9)]);
    assert_eq!(
        core.misc_ui_flow().tech.upgrade_progress.len(),
        1,
        "未登记单位不建项"
    );
}

// ===== 对局流程 / 版本 / 地图标志 / 存读档 =====

#[test]
fn flow_version_and_map_flag_bridge() {
    let mut core = TickExecCore::new();
    call(&mut core, "PauseGame", &[i(1)]);
    call(&mut core, "EndGame", &[i(0)]);
    call(&mut core, "RestartGame", &[i(1)]);
    call(&mut core, "RestartGame", &[i(0)]);
    core.set_multiplayer(true);
    call(&mut core, "ReloadGame", &[]);
    core.set_multiplayer(false);
    call(&mut core, "ReloadGame", &[]);
    call(&mut core, "DisableRestartMission", &[i(1)]);
    call(&mut core, "DoNotSaveReplay", &[]);
    let f = &core.misc_ui_flow().flow;
    assert_eq!((f.paused, f.end_game_score), (Some(true), Some(false)));
    assert_eq!(f.restart_requests, vec![true, false]);
    assert_eq!(
        (
            f.reload_requests,
            f.restart_mission_disabled,
            f.no_save_replay
        ),
        (1, Some(true), 1)
    );
    // 地图旗/游戏速度单一真相＝map_host；MAP_LOCK_SPEED 拒不动速度。
    call(&mut core, "SetMapFlag", &[i(0x4000), i(1)]);
    assert_eq!(call(&mut core, "IsMapFlagSet", &[i(0x4000)]).value, 1);
    call(&mut core, "SetGameSpeed", &[i(2)]);
    assert_eq!(
        (
            core.map_host().game_speed,
            core.misc_ui_flow().flow.speed_lock_rejects
        ),
        (None, 1)
    );
    call(&mut core, "SetMapFlag", &[i(0x4000), i(0)]);
    assert_eq!(
        call(&mut core, "IsMapFlagSet", &[i(0x4000)]).value,
        0,
        "MAPF-1 clr→0"
    );
    call(&mut core, "SetGameSpeed", &[i(9)]);
    assert_eq!(iv(&mut core, "GetGameSpeed", &[]), 2, "钳 0..=2");
    // 难度/放置/类型支持。
    assert_eq!(iv(&mut core, "GetGameDifficulty", &[]), 0, "未写读 0");
    call(&mut core, "SetGameDifficulty", &[i(2)]);
    call(&mut core, "SetGamePlacement", &[i(1)]);
    call(&mut core, "SetGameTypeSupported", &[i(0x10), i(1)]);
    assert_eq!(
        (
            iv(&mut core, "GetGameDifficulty", &[]),
            iv(&mut core, "GetGamePlacement", &[])
        ),
        (2, 1)
    );
    assert_eq!(iv(&mut core, "IsGameTypeSupported", &[i(0x10)]), 1);
    assert_eq!(iv(&mut core, "IsGameTypeSupported", &[i(0x20)]), 0);
    // 版本：矩阵对照 map_host.version；VersionSupported 显式注入表优先
    // （会话初始化推导见 version_supported_init_bridge）。
    core.map_host_mut().version = Some(0);
    assert_eq!(iv(&mut core, "VersionCompatible", &[i(0)]), 1);
    assert_eq!(iv(&mut core, "VersionCompatible", &[i(1)]), 0);
    core.map_host_mut().version = Some(1);
    assert_eq!(iv(&mut core, "VersionCompatible", &[i(0)]), 1);
    assert_eq!(iv(&mut core, "VersionCompatible", &[i(1)]), 1);
    let e = err(&mut core, "VersionCompatible", &[i(2)]);
    assert!(e.what.contains("超出 {0,1}"), "矩阵外读未取证：结构化拒");
    assert_eq!(e.anchor, 0x6f1f_b6c0);
    // 无显式表且会话版本缺失（map_host.version 已被上面 Some(1) 注入→先清回）。
    core.map_host_mut().version = None;
    let e = err(&mut core, "VersionSupported", &[i(0)]);
    assert!(
        e.what.contains("会话运行版本缺失"),
        "初始化输入缺失：结构化拒"
    );
    assert_eq!(e.anchor, 0x6f1f_b6e0);
    core.map_host_mut().version_supported = Some([1, 0]);
    assert_eq!(iv(&mut core, "VersionSupported", &[i(0)]), 1);
    assert_eq!(iv(&mut core, "VersionSupported", &[i(1)]), 0);
    assert!(err(&mut core, "VersionSupported", &[i(-1)])
        .what
        .contains("超出 {0,1}"));
}

/// E-0319 增补 JGAP-EV Q8 消费（2026-12-07）：`VersionSupported` 表初始化写门
/// （`FUN_6f029960`，写站 `0x6f029a37`）经正常 native 入口的会话接线——
/// 未初始化会话结构化拒（原因分列）、RoC `[0,0]`、TFT `[1,0]`、门输入不过
/// 跳写保持零、显式注入表优先、查询域外（`-1`/`2`）拒。纯函数向量见
/// `battle_misc_ui_flow_e0328::version_supported_init_station_vectors`。
#[test]
fn version_supported_init_bridge() {
    let mut core = TickExecCore::new();
    // 未初始化会话：版本与门输入双缺→拒（原因＝会话运行版本缺失）。
    let e = err(&mut core, "VersionSupported", &[i(0)]);
    assert!(e.what.contains("会话运行版本缺失"), "双缺先报版本缺失");
    assert_eq!(e.anchor, 0x6f1f_b6e0);
    // 仅版本（TFT）缺门输入→拒（原因＝门输入缺失）。
    core.map_host_mut().version = Some(1);
    let e = err(&mut core, "VersionSupported", &[i(0)]);
    assert!(e.what.contains("两槽门输入缺失"), "门输入缺失分列");
    // 仅门输入缺版本→拒（原因＝会话运行版本缺失）。
    core.map_host_mut().version = None;
    core.map_host_mut().version_supported_gates = Some(
        [flow_save::VersionSupportedSlotGates {
            record_hit: true,
            version_string_match: true,
        }; 2],
    );
    let e = err(&mut core, "VersionSupported", &[i(0)]);
    assert!(e.what.contains("会话运行版本缺失"), "版本缺失分列");

    // RoC 会话（版本=0、已证初始化条件）：零表起步→[0,0]——两合法槽布尔回执
    // 均 false（写门 `jae` 全跳写）。
    core.map_host_mut().version = Some(0);
    assert_eq!(iv(&mut core, "VersionSupported", &[i(0)]), 0, "RoC slot0");
    assert_eq!(iv(&mut core, "VersionSupported", &[i(1)]), 0, "RoC slot1");

    // TFT 会话（版本=1、已证初始化条件）：slot0 过门写 1→true；slot1 `jae` 跳写
    // 保持零→false（版本号<表项数的槽位恒不可达，E7 定谳）。
    core.map_host_mut().version = Some(1);
    assert_eq!(
        iv(&mut core, "VersionSupported", &[i(0)]),
        1,
        "TFT slot0 写 1"
    );
    assert_eq!(
        iv(&mut core, "VersionSupported", &[i(1)]),
        0,
        "TFT slot1 跳写保持 BSS"
    );

    // 门输入不过的会话（slot0 记录未命中）：slot0 跳写保持零→false。
    core.map_host_mut().version_supported_gates = Some([
        flow_save::VersionSupportedSlotGates {
            record_hit: false,
            version_string_match: true,
        },
        flow_save::VersionSupportedSlotGates {
            record_hit: true,
            version_string_match: true,
        },
    ]);
    assert_eq!(
        iv(&mut core, "VersionSupported", &[i(0)]),
        0,
        "记录未命中 slot0 跳写保持零"
    );
    assert_eq!(iv(&mut core, "VersionSupported", &[i(1)]), 0);

    // 显式注入表优先（调用方单源；推导面不参与）：[1,1] 的 slot1=true 是推导面
    // 无法产生的值（证明直读显式表）。
    core.map_host_mut().version_supported = Some([1, 1]);
    assert_eq!(iv(&mut core, "VersionSupported", &[i(0)]), 1);
    assert_eq!(
        iv(&mut core, "VersionSupported", &[i(1)]),
        1,
        "显式表 slot1 直读"
    );
    // 显式表在场时会话输入缺失也不拒（推导面不参与）。
    core.map_host_mut().version = None;
    core.map_host_mut().version_supported_gates = None;
    assert_eq!(
        iv(&mut core, "VersionSupported", &[i(1)]),
        1,
        "显式表在场无需会话输入"
    );

    // 查询域外（-1、2）：直读面之外结构化拒。
    core.map_host_mut().version_supported = None;
    core.map_host_mut().version = Some(1);
    core.map_host_mut().version_supported_gates = Some(
        [flow_save::VersionSupportedSlotGates {
            record_hit: true,
            version_string_match: true,
        }; 2],
    );
    assert!(
        err(&mut core, "VersionSupported", &[i(-1)])
            .what
            .contains("超出 {0,1}"),
        "查询 -1 域外拒"
    );
    assert!(
        err(&mut core, "VersionSupported", &[i(2)])
            .what
            .contains("超出 {0,1}"),
        "查询 2 域外拒"
    );
}

#[test]
fn save_load_bridge() {
    let mut core = TickExecCore::new();
    // 1=save\a.w3z  2=save\b.w3z  3=save\game1  4=..\evil（不安全）  5=C:\abs（不安全）
    literals(
        &mut core,
        &[
            "save\\a.w3z",
            "save\\b.w3z",
            "save\\game1",
            "..\\evil",
            "C:\\abs",
        ],
    );
    let (a, b, evil) = (s(1), s(2), s(4));
    let io = |core: &TickExecCore| core.misc_ui_flow().save_io.clone();
    // SaveGame（无返回值；Q8B-EV2 A5 内序＝门→串解析空串站→危险串预检→重入锁→置锁
    // →路径检查死支沿注）：resolved null/空串双站（0x6f1f36fd/0x6f1f3701）置锁前拒
    // （翻面：旧「空串安全，受理」）。
    call(&mut core, "SaveGame", &[i(0)]);
    let ev = io(&core)[0].clone();
    assert_eq!((ev.kind, ev.flag), (SaveIoKind::Save, None));
    assert!(
        ev.gate_reject.as_deref().unwrap().contains("空串站"),
        "空串站拒且不置锁"
    );
    assert!(!core.misc_ui_flow().flow.save_lock, "空串拒不置锁");
    call(&mut core, "SaveGame", &[a]);
    assert!(io(&core)[1].gate_reject.is_none(), "安全路径受理置锁");
    assert!(core.misc_ui_flow().flow.save_lock);
    call(&mut core, "SaveGame", &[a]);
    assert!(
        io(&core)[2]
            .gate_reject
            .as_deref()
            .unwrap()
            .contains("重入锁"),
        "重入拒"
    );
    core.misc_ui_flow_mut().flow.release_save_lock();
    call(&mut core, "SaveGame", &[evil]);
    assert!(
        io(&core)[3]
            .gate_reject
            .as_deref()
            .unwrap()
            .contains("危险串预检"),
        "预检 FUN_6f81915a 命中拒且不置锁（E-0328 并叙勘正＝预检非路径检查器）"
    );
    assert!(!core.misc_ui_flow().flow.save_lock);
    call(&mut core, "SaveGame", &[a]);
    assert!(io(&core)[4].gate_reject.is_none());
    core.misc_ui_flow_mut().flow.release_save_lock();
    core.set_replay(true);
    call(&mut core, "SaveGame", &[a]);
    core.set_replay(false);
    core.set_multiplayer(true);
    call(&mut core, "SaveGame", &[a]);
    core.set_multiplayer(false);
    assert!(io(&core)[5]
        .gate_reject
        .as_deref()
        .unwrap()
        .contains("单机非录像"));
    assert!(io(&core)[6]
        .gate_reject
        .as_deref()
        .unwrap()
        .contains("单机非录像"));
    assert!(!core.misc_ui_flow().flow.save_lock, "门拒不置锁");
    // LoadGame(saveFileName, doScoreScreen)（无返回值）：门 +0x1e 近入口坐实
    // （Q8B-EV2 A5＝E-0328「无已证门」勘误消费）→串解析→路径安全。
    call(&mut core, "LoadGame", &[a, i(1)]);
    call(&mut core, "LoadGame", &[evil, i(0)]);
    let ev = io(&core);
    assert!(
        ev[7].gate_reject.is_none() && ev[7].flag == Some(true) && ev[7].kind == SaveIoKind::Load
    );
    assert!(
        ev[8].gate_reject.as_deref().unwrap().contains("路径安全") && ev[8].flag == Some(false),
        "路径不安全：拒且不触盘"
    );
    // 带布尔返回值三名：路径不安全→原版拒 false；安全→宿主无盘，结构化拒。
    assert_eq!(call(&mut core, "SaveGameExists", &[evil]).value, 0);
    assert_eq!(call(&mut core, "RemoveSaveDirectory", &[s(5)]).value, 0);
    assert_eq!(call(&mut core, "RenameSaveDirectory", &[a, evil]).value, 0);
    assert_eq!(
        call(&mut core, "RenameSaveDirectory", &[evil, b]).value,
        0,
        "第二路径不安全同拒"
    );
    for name in [
        "SaveGameExists",
        "RemoveSaveDirectory",
        "RenameSaveDirectory",
    ] {
        let e = err(&mut core, name, &[a, b]);
        assert!(e.what.contains("宿主无存档盘面"), "{name}");
    }
    // CopySaveGame（Q8B-EV2 A5 盘门居首逐字节）：门→事件窗→计数门→**计数站 inc+写回
    // （0x6f1dba49-4a）**→路径检查×2——gate-reject（门/窗/计数门）不计数、路径失败
    // 也已计数（翻面：旧「盘门居末＋路径不安全不计数」）。
    assert_eq!(
        call(&mut core, "CopySaveGame", &[a, b]).value,
        0,
        "窗外→false"
    );
    assert_eq!(core.misc_ui_flow().flow.copy_save_count, 0, "窗拒不计数");
    core.set_event_ctx(0x80303, 0);
    assert_eq!(
        call(&mut core, "CopySaveGame", &[a, evil]).value,
        0,
        "路径不安全→false"
    );
    assert_eq!(
        core.misc_ui_flow().flow.copy_save_count,
        1,
        "计数站先于路径检查——路径失败也已计数"
    );
    for _ in 0..15 {
        assert!(err(&mut core, "CopySaveGame", &[a, b])
            .what
            .contains("宿主无存档盘面"));
    }
    assert_eq!(core.misc_ui_flow().flow.copy_save_count, 16);
    assert_eq!(
        call(&mut core, "CopySaveGame", &[a, b]).value,
        0,
        "满 16→false"
    );
    // GetSaveBasicFilename：门控事件 0x80303；读事件路径去扩展名。
    core.set_event_ctx(0x80300, 0);
    assert_eq!(
        call(&mut core, "GetSaveBasicFilename", &[]).value,
        0,
        "第二码不读路径"
    );
    core.set_event_ctx(0x80304, 0);
    assert_eq!(
        call(&mut core, "GetSaveBasicFilename", &[]).value,
        0,
        "窗外→null 串"
    );
    core.set_event_ctx(0x80303, 0);
    assert_eq!(
        call(&mut core, "GetSaveBasicFilename", &[]).value,
        0,
        "路径未注入→null 串"
    );
    core.misc_ui_flow_mut().world.save_event_path = Some("save\\game1.w3z".into());
    assert_eq!(
        call(&mut core, "GetSaveBasicFilename", &[]).value,
        3,
        "save\\game1"
    );
    // ChangeLevel(name, doScoreScreen)。
    call(&mut core, "ChangeLevel", &[a, i(1)]);
    assert_eq!(
        core.misc_ui_flow().flow.change_level,
        Some(("save\\a.w3z".into(), true))
    );
    // ===== Q8B（E-0319 增补 JGAP-EV Q8 消费 R148＋Q8B-EV2 §③ 消费）：磁盘 I/O 共享门
    // FUN_6f1da950 门拒臂——单机门（FUN_6f30e910≠0＝multiplayer）与在局门
    // （FUN_6f30e9a0≠0＝replay 承载；原「录像门」标签收窄——录像回放∈会话内）
    // 任一非零→不可写盘：LoadGame void 静默（事件照录）、B 名返 false、Copy 盘门居首
    // （门→事件窗→计数门，gate-reject 不计数）。 =====
    core.misc_ui_flow_mut().flow.copy_save_count = 0;
    core.set_replay(true);
    call(&mut core, "LoadGame", &[a, i(1)]);
    assert_eq!(
        call(&mut core, "SaveGameExists", &[a]).value,
        0,
        "在局门不过→false 不触盘"
    );
    core.set_event_ctx(0x80303, 0);
    assert_eq!(
        call(&mut core, "CopySaveGame", &[a, b]).value,
        0,
        "盘门居首拒（门先于事件窗/计数门/路径检查）"
    );
    core.set_event_ctx(0x80304, 0);
    core.set_multiplayer(true);
    call(&mut core, "LoadGame", &[a, i(0)]);
    core.set_multiplayer(false);
    core.set_replay(false);
    let tail = io(&core);
    let n = tail.len();
    assert_eq!(
        n, 38,
        "SaveGame7（空串拒＋受理＋重入拒＋预检拒＋受理＋两门拒）＋Load2＋三名 evil/安全 4＋三名循环 3＋Copy 18（窗外1＋路径拒1＋盘面15＋满拒1）＋本段 4 门拒臂（replay 三支＋multiplayer LoadGame 一支）"
    );
    for ev_tail in &tail[n - 3..] {
        assert!(
            ev_tail
                .gate_reject
                .as_deref()
                .unwrap()
                .contains("单机非录像"),
            "门拒原因（FUN_6f1da950）：{:?}",
            ev_tail
        );
    }
    assert_eq!(
        tail[n - 1].kind,
        SaveIoKind::Load,
        "末臂＝LoadGame 联机门拒"
    );
    assert_eq!(
        tail[n - 2].kind,
        SaveIoKind::Copy,
        "Copy 盘门居首拒（在局门）"
    );
    assert_eq!(
        tail[n - 3].kind,
        SaveIoKind::Exists,
        "SaveGameExists 在局门拒"
    );
    assert_eq!(core.misc_ui_flow().flow.copy_save_count, 0, "盘门拒不计数");
}

#[test]
fn preload_cheat_and_campaign_bridge() {
    let mut core = TickExecCore::new();
    // 1=a.mdx 2=b.tga 3=c.txt 4=out.txt 5=greedisgood
    literals(
        &mut core,
        &["a.mdx", "b.tga", "c.txt", "out.txt", "greedisgood"],
    );
    call(&mut core, "Preload", &[s(1)]);
    call(&mut core, "Preload", &[s(2)]);
    call(&mut core, "Preload", &[s(3)]);
    call(&mut core, "PreloadStart", &[]);
    assert_eq!(
        core.misc_ui_flow().preload.timeout_ms,
        Some(0x3a98),
        "Start：立即数 15000"
    );
    call(&mut core, "PreloadEnd", &[r(0.029)]);
    assert_eq!(
        core.misc_ui_flow().preload.timeout_ms,
        Some(29),
        "PRE-05：SSE 乘，覆盖同槽"
    );
    call(&mut core, "PreloadEnd", &[r(3.3)]);
    assert_eq!(core.misc_ui_flow().preload.timeout_ms, Some(3300), "PRE-11");
    call(&mut core, "PreloadEndEx", &[]);
    call(&mut core, "PreloadRefresh", &[]);
    // E-0221（2026-12-07 增补）PreloadGen 面：注入钟未接线→非空名结构化拒；空名门
    // 先于取时站（0x6f212632 在写支体内）——空名早退不需钟；接线后全文件字节。
    err(&mut core, "PreloadGenStart", &[]);
    call(&mut core, "PreloadGenEnd", &[s(0)]);
    {
        let p = &core.misc_ui_flow().preload;
        assert_eq!(p.gen_empty_name_rejects, 1, "空名两道门早退计数");
        assert!(p.generated_script.is_none(), "空名不建文件不写");
        assert!(p.gen_filename.is_none());
    }
    core.set_preload_clock_ms(1500);
    call(&mut core, "PreloadGenEnd", &[s(4)]);
    let p = &core.misc_ui_flow().preload;
    assert_eq!(p.requests, vec!["a.mdx", "b.tga"]);
    assert_eq!(p.rejected, 1, "c.txt 后缀门拒");
    assert_eq!(p.timeout_ms, Some(0), "Ex 清零写同一槽");
    assert_eq!(p.refresh_passed, Some(4));
    assert_eq!(p.gen_filename.as_deref(), Some("out.txt"));
    assert_eq!(
        p.generated_script.as_deref(),
        Some(concat!(
            "function PreloadFiles takes nothing returns nothing\n\r\n",
            "\tcall Preload( \"a.mdx\" )\r\n",
            "\tcall Preload( \"b.tga\" )\r\n",
            "\tcall PreloadEnd( 1.5 )\r\n",
            "\nendfunction\n\n\r\n",
        )),
        "E-0221 增补 S5 组成（无 Start→数值=now/1000）"
    );
    call(&mut core, "PreloadGenClear", &[]);
    assert!(core.misc_ui_flow().preload.requests.is_empty());
    // Start 存 [mgr+0xC]；空表骨架 End：delta=Start→End 注入差。
    core.set_preload_clock_ms(3000);
    call(&mut core, "PreloadGenStart", &[]);
    core.set_preload_clock_ms(3500);
    call(&mut core, "PreloadGenEnd", &[s(4)]);
    {
        let p = &core.misc_ui_flow().preload;
        assert_eq!(p.gen_start_tick, 3000, "Start 取时站存钟");
        assert_eq!(
            p.generated_script.as_deref(),
            Some(concat!(
                "function PreloadFiles takes nothing returns nothing\n\r\n",
                "\tcall PreloadEnd( 0.5 )\r\n",
                "\nendfunction\n\n\r\n",
            )),
            "空表仍写骨架（[mgr+8]≤0 跳条目循环）"
        );
    }
    // Cheat："=" 复用上一条；命令表＝宿主显式已知集合。
    core.register_cheat_command("greedisgood");
    call(&mut core, "Cheat", &[s(5)]);
    call(&mut core, "Cheat", &[i(0)]);
    assert_eq!(
        (
            core.misc_ui_flow().cheat.dispatched,
            core.misc_ui_flow().cheat.unmatched
        ),
        (1, 1),
        "\"\" 非已知"
    );
    // 战役解锁与偏好。
    call(&mut core, "SetCampaignAvailable", &[i(2), i(1)]);
    call(&mut core, "SetMissionAvailable", &[i(2), i(5), i(1)]);
    call(&mut core, "SetOpCinematicAvailable", &[i(2), i(1)]);
    call(&mut core, "SetEdCinematicAvailable", &[i(2), i(0)]);
    assert_eq!(
        core.misc_ui_flow().campaign.campaigns[&2],
        flow_save::BIT_CAMPAIGN_UNLOCKED | flow_save::BIT_OP_CINEMATIC | (1 << 5)
    );
    assert_eq!(
        iv(&mut core, "GetDefaultDifficulty", &[]),
        1,
        "新档案初值 NORMAL"
    );
    call(&mut core, "SetDefaultDifficulty", &[i(3)]);
    call(&mut core, "SetTutorialCleared", &[i(1)]);
    assert_eq!(
        (
            iv(&mut core, "GetDefaultDifficulty", &[]),
            core.misc_ui_flow().campaign.tutorial_cleared
        ),
        (3, true)
    );
    // SetCampaignMenuRace：仅 RoC 生效并 ORC↔UNDEAD 互换。
    core.map_host_mut().version = Some(1);
    call(&mut core, "SetCampaignMenuRace", &[i(2)]);
    assert!(
        core.misc_ui_flow().campaign.menu_race_requests.is_empty(),
        "TFT 静默"
    );
    core.map_host_mut().version = Some(0);
    call(&mut core, "SetCampaignMenuRace", &[i(2)]);
    assert_eq!(
        core.misc_ui_flow().campaign.menu_race_requests,
        vec![3],
        "CAMP-1：2→3"
    );
    call(&mut core, "SetCampaignMenuRaceEx", &[i(2)]);
    assert_eq!(
        core.misc_ui_flow().campaign.menu_race_requests,
        vec![3, 2],
        "Ex 无版本门不互换"
    );
}

// ===== 数学 / 串 / 转换 =====

#[test]
fn math_and_string_bridge() {
    use war3::world_runtime::misc_ui_flow::math_str;
    let mut core = TickExecCore::new();
    // 产串五名：字面量域优先、未命中入 core 串堆（12dc7972 2026-12-11 串堆迁
    // core：RUNTIME_STRING_BASE 起内容寻址——原「产出串不在字面量表」结构化拒
    // 面闭）；在表→串 id。
    let v = call(&mut core, "I2S", &[i(5)]).value;
    assert_eq!(v, RUNTIME_STRING_BASE, "空字面量表→堆首 id");
    assert_eq!(core.strings.get(v), Some("5"), "堆 id 可读回内容");
    // 1=5 2=-3 3=1.500 4=12.5;99 5=bcd 6=ABC 7=abc 8=runme 9=cd 10=a 11=12.500
    literals(
        &mut core,
        &[
            "5", "-3", "1.500", "12.5;99", "bcd", "ABC", "abc", "runme", "cd", "a", "12.500",
        ],
    );
    assert_eq!(call(&mut core, "I2S", &[i(5)]).value, 1);
    assert_eq!(call(&mut core, "I2S", &[i(-3)]).value, 2);
    assert_eq!(call(&mut core, "R2S", &[r(1.5)]).value, 3);
    assert_eq!(
        call(&mut core, "R2SW", &[r(12.5), i(0), i(3)]).value,
        11,
        "R2SW(12.5,0,3)=\"12.500\""
    );
    assert_eq!(
        call(&mut core, "SubString", &[s(5), i(1), i(4)]).value,
        9,
        "SubString(\"bcd\",1,4)=\"cd\""
    );
    assert_eq!(
        call(&mut core, "SubString", &[s(5), i(0), i(0)]).value,
        0,
        "空串→null 串"
    );
    assert_eq!(
        call(&mut core, "StringCase", &[s(6), i(0)]).value,
        7,
        "ABC→abc"
    );
    assert_eq!(call(&mut core, "StringCase", &[s(7), i(1)]).value, 6);
    assert_eq!(call(&mut core, "StringLength", &[s(6)]).value, 3);
    // 串实参非 STRING 型→不达桥。
    assert!(err(&mut core, "StringLength", &[i(3)])
        .what
        .contains("运行期串堆"));
    // 转换：S2R 用在档向量输入（"12.5;99"→0x41480001）；其余与纯函数对账。
    assert_eq!(
        call(&mut core, "S2R", &[s(4)]).value,
        0x4148_0001_u32 as i32
    );
    assert_eq!(call(&mut core, "S2I", &[s(1)]).value, 5);
    assert_eq!(call(&mut core, "S2I", &[s(3)]).value, 1, "atoi(\"1.500\")");
    assert_eq!(
        call(&mut core, "StringHash", &[s(10)]).value as u32,
        0xa161_4b4d,
        "SH-EQ1：\"a\""
    );
    // 数学：桥＝纯函数透传（位级向量见 battle_misc_ui_flow_e0328）。
    assert_eq!(
        rv(&mut core, "Deg2Rad", &[r(90.0)]).to_bits(),
        math_str::deg2rad(90.0).to_bits()
    );
    assert_eq!(
        rv(&mut core, "Rad2Deg", &[r(1.0)]).to_bits(),
        math_str::rad2deg(1.0).to_bits()
    );
    assert_eq!(
        rv(&mut core, "Acos", &[r(0.5)]).to_bits(),
        math_str::acos(0.5).to_bits()
    );
    assert_eq!(
        rv(&mut core, "Asin", &[r(0.5)]).to_bits(),
        math_str::asin(0.5).to_bits()
    );
    assert_eq!(
        rv(&mut core, "Atan", &[r(1.0)]).to_bits(),
        math_str::atan(1.0).to_bits()
    );
    assert_eq!(
        rv(&mut core, "Tan", &[r(0.5)]).to_bits(),
        math_str::tan(0.5).to_bits()
    );
    assert_eq!(
        rv(&mut core, "Pow", &[r(2.0), r(10.0)]).to_bits(),
        math_str::pow(2.0, 10.0).to_bits()
    );
    assert_eq!(
        rv(&mut core, "I2R", &[i(-123456)]).to_bits(),
        math_str::i2r(-123456).to_bits()
    );
    assert_eq!(
        call(&mut core, "R2I", &[r(-3.9)]).value,
        math_str::r2i(-3.9)
    );
    // SetRandomSeed：JASS 流调后＝init(12345) 步进一次（首抽另用）——
    // E-0253 增补二·5；执行 E7：{a04d0406, 78b82040}。
    call(&mut core, "SetRandomSeed", &[i(12345)]);
    assert_eq!(core.rng_debug_value(), 0xa04d_0406_u32 as i32);
    assert_eq!(core.rng_debug_index_word(), 0x78b8_2040);
    // ExecuteFunc：桥只登记请求。
    call(&mut core, "ExecuteFunc", &[s(8)]);
    assert_eq!(core.misc_ui_flow().execute_func_requests, vec!["runme"]);
    call(&mut core, "ExecuteFunc", &[i(0)]);
    assert_eq!(
        core.misc_ui_flow().execute_func_requests.len(),
        1,
        "null 串不登记"
    );
}

// ===== 空参分类：148 Ok／5 ArmedReject／0 TableUnsupported =====

#[test]
fn empty_args_classification() {
    let mut rejects = std::collections::BTreeMap::new();
    let mut ok = 0usize;
    for spec in E0328_NATIVES {
        let mut core = TickExecCore::new();
        match core.try_call(spec.name, &[]) {
            Ok(_) => ok += 1,
            Err(e) => {
                assert_eq!(e.anchor, spec.fn_va, "{} 锚＝入口 VA", spec.name);
                rejects.insert(spec.name, e.what.contains("实现体未取证"));
            }
        }
    }
    assert_eq!(
        ok, 148,
        "R94 后六族 153 名中 148 名空参 ArmedOk（12-07 消费窗：`PreloadGenStart` 未注入钟改 ArmedReject；12dc7972 2026-12-11 串堆迁 core 后产串三名转 ArmedOk）"
    );
    let unsupported: Vec<&str> = rejects
        .iter()
        .filter(|(_, t)| **t)
        .map(|(n, _)| *n)
        .collect();
    assert!(
        unsupported.is_empty(),
        "R94 后零 TableUnsupported（M6/M7 五名已落臂）：{unsupported:?}"
    );
    let reject: Vec<&str> = rejects
        .iter()
        .filter(|(_, t)| !**t)
        .map(|(n, _)| *n)
        .collect();
    assert_eq!(
        reject,
        vec![
            "PreloadGenStart",
            "RemoveSaveDirectory",
            "RenameSaveDirectory",
            "SaveGameExists",
            "VersionSupported"
        ],
        "ArmedReject＝宿主无盘三名＋版本表未注入＋PreloadGen 注入钟未接线（12-07 消费窗）；产串三名（I2S/R2S/R2SW）12dc7972 2026-12-11 串堆迁 core（misc_ui_flow_natives/math_str.rs 五名走 out_string intern 臂）后转 ArmedOk"
    );
}

// ===== M6 事件读取三名（E-0328 增补二 Q1；2026-12-04 REMAIN7-W 消费窗） =====

/// 玩家级/单位级键集选择（`GetAttacker`/`GetRescuer` 共读体）。
fn set_interaction(
    core: &mut TickExecCore,
    key: u32,
    target: i32,
    player_pair: Option<(i32, i32)>,
    unit_pair: Option<(i32, i32)>,
) {
    core.set_event_ctx(key, target);
    if let Some((lo, hi)) = player_pair {
        core.set_event_ctx_agent_38(lo, hi);
    }
    if let Some((lo, hi)) = unit_pair {
        core.set_event_ctx_agent_2c(lo, hi);
    }
}

/// `GetAttacker`/`GetRescuer`/`GetConstructedStructure` 读侧全向量
/// （E-0328 增补二 Q1 真字节 `A1..A11`／`R1..R7`／`C1..C7`）：
///
/// - 槽 4 门＝产品面 ctx 键在场（`0x6f1e5db0`）；键缺席/不匹配 → `0`；
/// - 玩家级键读 `[+0x38/+0x3c]`、单位级键读 `[+0x2c/+0x30]`；
/// - 哨兵 `(lo & hi) == -1`、未登记句柄、已销毁（`removed`）→ `0`；
/// - `GetConstructedStructure` **无槽 4 门**（仅判键集读 ctx 槽 0 栈顶），
///   命中键 `0x8021c`/`0x80241`，其余键 → `0`。
#[test]
fn m6_event_read_three_natives_q1_vectors() {
    let mut core = TickExecCore::new();
    let attacker = unit(&mut core, 0, HFOO);
    let rescuer = unit(&mut core, 1, HFOO);
    let building = unit(&mut core, 0, HPAL);
    assert!(attacker != 0 && rescuer != 0 && building != 0);

    // A1 空上下文：三名皆 0。
    for name in ["GetAttacker", "GetRescuer", "GetConstructedStructure"] {
        assert_eq!(iv(&mut core, name, &[]), 0, "A1 空上下文 {name} 必 0");
    }

    // A2/A3/R2/R3/C2/C3 键不匹配。
    core.set_event_ctx(0x80213, building);
    assert_eq!(iv(&mut core, "GetAttacker", &[]), 0, "A3 键 0x80213 不匹配");
    core.set_event_ctx(0x8021c, building);
    assert_eq!(iv(&mut core, "GetAttacker", &[]), 0, "A4 键 0x8021c 不匹配");
    assert_eq!(iv(&mut core, "GetRescuer", &[]), 0, "R3 键不匹配");
    core.set_event_ctx(0x8021a, building);
    assert_eq!(
        iv(&mut core, "GetConstructedStructure", &[]),
        0,
        "C2 键 0x8021a（GetConstructingStructure 面）不匹配"
    );
    core.set_event_ctx(0x8021b, building);
    assert_eq!(
        iv(&mut core, "GetConstructedStructure", &[]),
        0,
        "C3 键 0x8021b（GetCancelledStructure 面）不匹配"
    );

    // A5 玩家级键 0x80212 读 +0x38（攻击者）。
    let mut core = TickExecCore::new();
    let (attacker, _rescuer, _building) = (
        unit(&mut core, 0, HFOO),
        unit(&mut core, 1, HFOO),
        unit(&mut core, 0, HPAL),
    );
    set_interaction(
        &mut core,
        0x80212,
        attacker,
        Some((attacker, attacker)),
        None,
    );
    assert_eq!(
        iv(&mut core, "GetAttacker", &[]),
        attacker,
        "A5 玩家级 +0x38 读攻击者"
    );

    // A6 单位级键 0x8023e 读 +0x2c。
    core.set_event_ctx(0x8023e, attacker);
    core.set_event_ctx_agent_2c(attacker, attacker);
    assert_eq!(
        iv(&mut core, "GetAttacker", &[]),
        attacker,
        "A6 单位级 +0x2c 读攻击者"
    );
    // 单位级键下玩家级对不参与（清空后仍取 +0x2c）。
    core.clear_event_ctx();
    core.set_event_ctx(0x8023e, attacker);
    core.set_event_ctx_agent_2c(attacker, attacker);
    assert_eq!(iv(&mut core, "GetAttacker", &[]), attacker);

    // A7 玩家级哨兵 (-1,-1) → 0。
    core.set_event_ctx(0x80212, attacker);
    core.set_event_ctx_agent_38(-1, -1);
    assert_eq!(iv(&mut core, "GetAttacker", &[]), 0, "A7 玩家级哨兵");
    // A8 单位级哨兵 (-1,-1) → 0。
    core.set_event_ctx(0x8023e, attacker);
    core.set_event_ctx_agent_2c(-1, -1);
    assert_eq!(iv(&mut core, "GetAttacker", &[]), 0, "A8 单位级哨兵");
    // 非哨兵杂对（(lo & hi) != -1）→ 仍解析 lo。
    core.set_event_ctx(0x8023e, attacker);
    core.set_event_ctx_agent_2c(attacker, 0);
    assert_eq!(
        iv(&mut core, "GetAttacker", &[]),
        attacker,
        "非哨兵对解析 lo"
    );

    // A9/A10 载荷指向已销毁单位 → 0。
    let doomed = unit(&mut core, 2, HFOO);
    call(&mut core, "RemoveUnit", &[h(doomed)]);
    core.set_event_ctx(0x80212, attacker);
    core.set_event_ctx_agent_38(doomed, doomed);
    assert_eq!(
        iv(&mut core, "GetAttacker", &[]),
        0,
        "A9/A10 已销毁单位载荷"
    );

    // A11 载荷指向未登记句柄 → 0。
    core.set_event_ctx(0x80212, attacker);
    core.set_event_ctx_agent_38(0x00AB_CDEF, 0x00AB_CDEF);
    assert_eq!(iv(&mut core, "GetAttacker", &[]), 0, "A11 未登记句柄");

    // R1..R7：GetRescuer 完全对称（玩家级 0x80213 / 单位级 0x8023f）。
    let mut core = TickExecCore::new();
    let (attacker, rescuer, _building) = (
        unit(&mut core, 0, HFOO),
        unit(&mut core, 1, HFOO),
        unit(&mut core, 0, HPAL),
    );
    assert_eq!(iv(&mut core, "GetRescuer", &[]), 0, "R1 空上下文");
    set_interaction(&mut core, 0x80213, rescuer, Some((rescuer, rescuer)), None);
    assert_eq!(
        iv(&mut core, "GetRescuer", &[]),
        rescuer,
        "R4 玩家级 +0x38 读救援者"
    );
    assert_eq!(
        iv(&mut core, "GetAttacker", &[]),
        0,
        "R4 同一窗口 GetAttacker 键不匹配"
    );
    core.set_event_ctx(0x8023f, rescuer);
    core.set_event_ctx_agent_2c(rescuer, rescuer);
    assert_eq!(
        iv(&mut core, "GetRescuer", &[]),
        rescuer,
        "R5 单位级 +0x2c 读救援者"
    );
    core.set_event_ctx(0x80213, rescuer);
    core.set_event_ctx_agent_38(-1, -1);
    assert_eq!(iv(&mut core, "GetRescuer", &[]), 0, "R6 玩家级哨兵");
    core.set_event_ctx(0x8023f, rescuer);
    core.set_event_ctx_agent_2c(-1, -1);
    assert_eq!(iv(&mut core, "GetRescuer", &[]), 0, "R7 单位级哨兵");
    // 攻击键不得串到救援读（键集分立）。
    core.set_event_ctx(0x80212, attacker);
    core.set_event_ctx_agent_38(attacker, attacker);
    assert_eq!(iv(&mut core, "GetRescuer", &[]), 0, "R 键集分立");

    // C1 槽 0 空（无处可读）→ 0。
    core.set_event_ctx(0x8021c, 0);
    assert_eq!(
        iv(&mut core, "GetConstructedStructure", &[]),
        0,
        "C1/C7 槽 0 为 0 → 0"
    );

    // C4 键 0x8021c、**无需槽 4/5**（无槽 4 门）→ 建筑句柄。
    let mut core = TickExecCore::new();
    let building = unit(&mut core, 0, HPAL);
    core.set_event_ctx(0x8021c, building);
    assert_eq!(
        iv(&mut core, "GetConstructedStructure", &[]),
        building,
        "C4 无槽 4 门直接读槽 0"
    );
    // C5 键 0x80241 取栈顶（LIFO——后压者胜）。
    let other = unit(&mut core, 1, HPAL);
    core.set_event_ctx(0x80241, other);
    assert_eq!(
        iv(&mut core, "GetConstructedStructure", &[]),
        other,
        "C5 槽 0 栈顶 LIFO"
    );
    // 键 0x80241 之后压回 0x8021c 仍读当前栈顶。
    core.set_event_ctx(0x8021c, building);
    assert_eq!(iv(&mut core, "GetConstructedStructure", &[]), building);
    // C6 空栈 → 0。
    core.clear_event_ctx();
    assert_eq!(iv(&mut core, "GetConstructedStructure", &[]), 0, "C6 空栈");

    // 回归：`[+0x2c]` 单字读面（`GetResearched`/`GetClickedButton`）不受对承载影响。
    core.set_event_ctx(0x80249, 0);
    core.set_event_ctx_field2c(0x4148_7065);
    assert_eq!(
        iv(&mut core, "GetResearched", &[]),
        0x4148_7065,
        "GetResearched 0x80248..4a 臂读 +0x2c 单字面"
    );
    // 对注入后单字面同值（单一真相）。
    core.set_event_ctx(0x80249, 0);
    core.set_event_ctx_agent_2c(0x4148_7065, 0x4148_7065);
    assert_eq!(iv(&mut core, "GetResearched", &[]), 0x4148_7065);
}

// ===== M7 枚举包装两名（E-0328 增补二 Q2；2026-12-04 REMAIN7-W 消费窗） =====

/// 非对称联盟图（真字节 `Q2-Allies/Enemies-*` 图）：P0 视 `{0,1,3,12}`、
/// P2 单向视 `{0,2}`、P3 仅视 `{3,12}`；P4 EMPTY、P5 LEFT、P6 无自位。
fn seed_alliance_graph(core: &mut TickExecCore) {
    for (slot, state) in [
        (0, 1),
        (1, 1),
        (2, 1),
        (3, 1),
        (4, 0),
        (5, 2),
        (6, 1),
        (7, 0),
        (8, 0),
        (9, 0),
        (10, 0),
        (11, 0),
    ] {
        core.map_host_mut().slot_states.insert(slot, state);
    }
    let ally = |core: &mut TickExecCore, src: i32, targets: &[i32]| {
        for &dst in targets {
            call(core, "SetPlayerAlliance", &[p(src), p(dst), i(0), i(1)]);
        }
    };
    // 判定方向＝`IsPlayerAlly(cand, whichPlayer)`：**候选者**的掩码测参考玩家位。
    ally(core, 0, &[0, 1, 3, 12]);
    ally(core, 1, &[0, 1]);
    ally(core, 2, &[0, 2]);
    ally(core, 3, &[3, 12]);
    // P5（LEFT）与 P6 都不含 P0/P6 位——单向判定的反例面。
    ally(core, 5, &[5]);
    ally(core, 6, &[1]);
    assert_eq!(core.alliance_mask(0, 0), 0x100B, "P0 盟位 {{0,1,3,12}}");
    assert_eq!(core.alliance_mask(1, 0), 0x0003, "P1 盟位 {{0,1}}");
}

/// `ForceEnumAllies`/`ForceEnumEnemies`（E-0328 增补二 Q2，真字节 15/15）：
///
/// - 外壳三步：force 无效→直接返回；player 无效→**早退不清掩码、零 filter**；
///   过滤式经 is-a `bExp` 门——null／不可达／非 bExp 族置空全过、无叶复合式臂内
///   精确求值、含叶＝结构化拒（无 VM 面；E-0211 增补Z C7）零副作用；
/// - 核 `0x6f211290`：清掩码/计数→槽 `0..11` 升序、`EMPTY` 跳过（不压槽 8）、
///   先 filter 后判 `IsPlayerAlly(cand, whichPlayer)`（**单向**）→命中置位＋计数；
/// - 嵌套：调用前槽 8 有值，调用后复原。
#[test]
fn m7_force_enum_allies_enemies_q2_vectors() {
    use war3::script_runtime::tick_exec::PLAYER_HANDLE_BASE as PB;

    let mut core = TickExecCore::new();
    seed_alliance_graph(&mut core);
    let force = call(&mut core, "CreateForce", &[]).value;
    assert!(force != 0, "CreateForce 产句柄");

    let mask_of = |core: &mut TickExecCore| -> u32 {
        let mut mask = 0u32;
        for cand in 0..16 {
            if iv(core, "IsPlayerInForce", &[h(PB + cand), h(force)]) != 0 {
                mask |= 1u32 << cand;
            }
        }
        mask
    };

    // Q2-Allies-P0-nullflt：Allies(P0)=0x0007 {0,1,2}（含单向 P2、不含 P3/中立）。
    call(&mut core, "ForceEnumAllies", &[h(force), h(0), p(0)]);
    assert_eq!(mask_of(&mut core), 0x0007, "Allies(P0) 位集");
    assert_eq!(
        core.player_trig_geom()
            .players
            .force_counts
            .get(&force)
            .copied(),
        Some(3),
        "[force+0x40] 计数=3"
    );

    // Q2-Enemies-P0-nullflt：Enemies(P0)=0x0068 {3,5,6}。
    call(&mut core, "ForceEnumEnemies", &[h(force), h(0), p(0)]);
    assert_eq!(mask_of(&mut core), 0x0068, "Enemies(P0) 位集");

    // Q2-Allies-P6 / Enemies-P6（无自位、P6 未被任何人视盟）。
    call(&mut core, "ForceEnumAllies", &[h(force), h(0), p(6)]);
    assert_eq!(mask_of(&mut core), 0x0000, "Allies(P6) 空集");
    call(&mut core, "ForceEnumEnemies", &[h(force), h(0), p(6)]);
    assert_eq!(mask_of(&mut core), 0x006F, "Enemies(P6) 位集");

    // Q2-Allies-P12 / Enemies-P12（参考玩家在 12..15 可作 whichPlayer，但候选
    // 只枚举 0..11）。
    call(&mut core, "ForceEnumAllies", &[h(force), h(0), p(12)]);
    assert_eq!(mask_of(&mut core), 0x0009, "Allies(P12) {{0,3}}");
    call(&mut core, "ForceEnumEnemies", &[h(force), h(0), p(12)]);
    assert_eq!(mask_of(&mut core), 0x0066, "Enemies(P12) {{1,2,5,6}}");

    // Q2-*-null-player：无效应**早退**——掩码与计数原样（不清理）。
    call(&mut core, "ForceEnumAllies", &[h(force), h(0), p(0)]);
    let before = mask_of(&mut core);
    call(
        &mut core,
        "ForceEnumEnemies",
        &[h(force), h(0), h(0xDEAD_BEEFu32 as i32)],
    );
    assert_eq!(mask_of(&mut core), before, "无效 player 不清掩码");
    call(&mut core, "ForceEnumEnemies", &[h(force), h(0), h(0)]);

    // Q2-*-null-force：句柄不在 force 表 → 直接返回，零副作用（不 panic）。
    call(
        &mut core,
        "ForceEnumAllies",
        &[h(0x7FFF_0000i32), h(0), p(0)],
    );
    call(&mut core, "ForceEnumEnemies", &[h(0), h(0), p(0)]);
    assert_eq!(mask_of(&mut core), before, "无效 force 零副作用");

    // 含叶 filter（`Filter(code)` 建 CFilterFunc 叶）：native 臂内同步嵌套 VM 调用
    // （无 VM 在场）＝结构化拒，掩码不动。旧锚「非空 filter（裸句柄 0x1234）即拒」
    // 作废——E-0211 增补Z C7：不可达／非 bExp 族＝置空全过（见下）。
    let flt = iv(&mut core, "Filter", &[i(0x1000)]);
    let e = err(&mut core, "ForceEnumAllies", &[h(force), h(flt), p(0)]);
    assert!(e.what.contains("boolexpr"), "{}", e.what);
    assert_eq!(mask_of(&mut core), before, "filter 拒零副作用");
    let e = err(&mut core, "ForceEnumEnemies", &[h(force), h(flt), p(0)]);
    assert!(e.what.contains("boolexpr"), "{}", e.what);
    assert_eq!(mask_of(&mut core), before, "filter 拒零副作用");

    // 不可达 filter 句柄＝null 同效（增补Z C7 首段 is-a 'bExp' 门置空）：照常枚举。
    call(&mut core, "ForceEnumAllies", &[h(force), h(0x1234), p(0)]);
    assert_eq!(mask_of(&mut core), 0x0007, "不可达 filter＝置空全过");
    call(&mut core, "ForceEnumEnemies", &[h(force), h(0x1234), p(0)]);
    assert_eq!(
        mask_of(&mut core),
        0x0068,
        "不可达 filter＝置空全过（Enemies）"
    );

    // 嵌套过滤恢复：调用前槽 8 有值，调用后原值复原。
    core.set_ctx_slot11(0x0000_0007); // 无关槽位不参与
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot8_filter_player = 0x5157_0001;
    call(&mut core, "ForceEnumAllies", &[h(force), h(0), p(0)]);
    assert_eq!(
        iv(&mut core, "GetFilterPlayer", &[]),
        0x5157_0001,
        "槽 8 嵌套恢复（弹回原值）"
    );

    // 计数独立面：Enemies(P0) 计数=3；重枚举后计数随位集重建。
    call(&mut core, "ForceEnumEnemies", &[h(force), h(0), p(0)]);
    assert_eq!(
        core.player_trig_geom()
            .players
            .force_counts
            .get(&force)
            .copied(),
        Some(3),
        "Enemies(P0) 计数"
    );
}
