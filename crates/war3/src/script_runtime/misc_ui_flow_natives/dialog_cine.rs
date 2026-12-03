//! M1 对话/文本 14 名＋电影滤镜/过场 UI 面＋事件取值 `GetClickedButton`＋
//! `DestroyFilter`/`EnableMinimapFilterButtons`/`EnableOcclusion`（E-0328 §2.2/§2.3；
//! 入口 VA 取静态摘要 §1 名表）。
//!
//! 状态体＝[`crate::world_runtime::misc_ui_flow::dialog_text`]；消息区写
//! `tick_exec.timed_texts`（与 `DisplayTimedTextToPlayer` 同存储）。
//! 颜色打包实参序按 common.j 声明 `(red, green, blue, alpha)`，打包式
//! `A<<24|R<<16|G<<8|B`。

use super::{
    bool_arg, handle_arg, handle_slot, int_arg, null_slot, real_arg, text_arg, unsupported,
};
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{TickExecCore, TimedTextRecord};
use crate::world_runtime::misc_ui_flow::dialog_text::{
    self, CinematicSceneRecord, DialogExtState, UiForceRequest,
};

/// `Htexmapflags`/`Hblendmode` 负实参——`>= N` 比较的符号性无向量。
const NEGATIVE_DOMAIN: &str = "类型化实参为负——`>=` 门的比较符号性未取证（值域外不猜）";

pub(super) fn dispatch(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        // ===== 对话/文本 14 =====
        // [CGameUI+0x3e8]->0x6f0c2340 清空消息区。
        "ClearTextMessages" => {
            core.timed_texts_clear();
            core.misc_ui_flow.dialog_ext.clear_text_count += 1;
            null_slot()
        }
        // 解析门→销毁请求（延迟请求登记，E-0292）。
        "DestroyTimerDialog" => {
            let h = handle_arg(args, 0);
            if core.timer_dialogs().contains_key(&h) {
                core.misc_ui_flow
                    .timer_dialogs
                    .entry(h)
                    .or_default()
                    .destroy_requested = true;
            }
            null_slot()
        }
        // 解析门→FUN_6f20bed0：UI 清＋清按钮链表。
        "DialogClear" => {
            let d = handle_arg(args, 0);
            core.dialog_clear_buttons(d);
            null_slot()
        }
        // 解析门→vt+0x5c（延迟解除请求登记槽）。
        "DialogDestroy" => {
            let d = handle_arg(args, 0);
            let present = core.dialogs().contains_key(&d);
            core.misc_ui_flow.dialog_ext.destroy(present, d);
            null_slot()
        }
        // 解析门→[dialog+0x34]=1。
        "DialogSetAsync" => {
            let d = handle_arg(args, 0);
            if core.dialogs().contains_key(&d) {
                core.misc_ui_flow.dialog_ext.set_async(d);
            }
            null_slot()
        }
        // 单机非录像门（0x6f30e9a0==0 && 0x6f30e910==0）→弹读档框（呈现层）。
        "DisplayLoadDialog" => {
            if core.session_not_replay() && core.session_not_networked() {
                core.misc_ui_flow.dialog_ext.load_dialog_requests += 1;
            }
            null_slot()
        }
        // player 解析→本地玩家门（0x6f249300：本地槽==player 槽）→消息区写，
        // 时长 len*0.1f+3.0f，色 0xffffffff。
        "DisplayTextToPlayer" => {
            let (text, text_id) = match text_arg(core, name, args, 3) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            if let Some(slot) = super::player_slot(handle_arg(args, 0)) {
                if slot == super::local_slot(core) {
                    let rec = TimedTextRecord {
                        player_slot: slot,
                        x: real_arg(args, 1),
                        y: real_arg(args, 2),
                        duration: dialog_text::auto_text_duration(text.len()),
                        text_id,
                        prefix_player_name: false,
                    };
                    core.timed_text_push(rec);
                }
            }
            null_slot()
        }
        // 双事件码 0x8025a/0x8025c → [evt+0x20]。
        "GetClickedDialog" => {
            let (key, _) = core.event_ctx_pair();
            let f20 = core.event_ctx_field20();
            handle_slot(DialogExtState::get_clicked_dialog(key, f20))
        }
        // 同双码门，读 0x6f25ba90(evt)＝[evt+0x2c]。
        "GetClickedButton" => {
            let (key, _) = core.event_ctx_pair();
            let f2c = core.event_ctx_field2c();
            handle_slot(DialogExtState::get_clicked_button(key, f2c))
        }
        // 扫描 [CGameUI+0x39c/+0x3a0]——读 timer_dialogs 显示旗。
        "IsTimerDialogDisplayed" => {
            let disp = core
                .timer_dialog_displayed(handle_arg(args, 0))
                .unwrap_or(false);
            super::bool_slot(disp)
        }
        // 写 [CCineFilter+0x10] texture。
        "SetCineFilterTexture" => {
            let (_text, id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            core.misc_ui_flow.cine.set_texture(id);
            null_slot()
        }
        // 写 [[CGameState+0x30]+0x4c]。
        "SetIntroShotText" => {
            let (_text, id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            core.misc_ui_flow.cine_ui.intro_shot_text = Some(id);
            null_slot()
        }
        // 写 [td+0x190]。
        "TimerDialogSetSpeed" => {
            let h = handle_arg(args, 0);
            let v = real_arg(args, 1);
            if core.timer_dialogs().contains_key(&h) {
                core.misc_ui_flow.timer_dialogs.entry(h).or_default().speed = v;
            }
            null_slot()
        }
        // 打包 A<<24|R<<16|G<<8|B 至 [td+0x170]（实参 red,green,blue,alpha）。
        "TimerDialogSetTimeColor" => {
            let h = handle_arg(args, 0);
            let packed = pack_rgba(args, 1);
            if core.timer_dialogs().contains_key(&h) {
                core.misc_ui_flow
                    .timer_dialogs
                    .entry(h)
                    .or_default()
                    .time_color = packed;
            }
            null_slot()
        }
        // 打包至 [td+0x16c]。
        "TimerDialogSetTitleColor" => {
            let h = handle_arg(args, 0);
            let packed = pack_rgba(args, 1);
            if core.timer_dialogs().contains_key(&h) {
                core.misc_ui_flow
                    .timer_dialogs
                    .entry(h)
                    .or_default()
                    .title_color = packed;
            }
            null_slot()
        }
        // ===== 电影滤镜 / 过场 UI =====
        "DisplayCineFilter" => {
            core.misc_ui_flow.cine.set_displayed(bool_arg(args, 0));
            null_slot()
        }
        "IsCineFilterDisplayed" => super::bool_slot(core.misc_ui_flow.cine.displayed),
        "SetCineFilterDuration" => {
            core.misc_ui_flow.cine.set_duration(real_arg(args, 0));
            null_slot()
        }
        "SetCineFilterStartUV" => {
            core.misc_ui_flow.cine.set_start_uv(
                real_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
            );
            null_slot()
        }
        "SetCineFilterEndUV" => {
            core.misc_ui_flow.cine.set_end_uv(
                real_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
            );
            null_slot()
        }
        "SetCineFilterStartColor" => {
            core.misc_ui_flow.cine.start_color = Some(pack_rgba(args, 0));
            null_slot()
        }
        "SetCineFilterEndColor" => {
            core.misc_ui_flow.cine.end_color = Some(pack_rgba(args, 0));
            null_slot()
        }
        // >=6 静默忽略；0 默认传 0；1..5 跳表恒等。
        "SetCineFilterBlendMode" => {
            let mode = int_arg(args, 0);
            if mode < 0 {
                return Some(Err(unsupported(name, NEGATIVE_DOMAIN)));
            }
            core.misc_ui_flow.cine.set_blend_mode(mode);
            null_slot()
        }
        // >=4 忽略；否则位变换。
        "SetCineFilterTexMapFlags" => {
            let flags = int_arg(args, 0);
            if flags < 0 {
                return Some(Err(unsupported(name, NEGATIVE_DOMAIN)));
            }
            core.misc_ui_flow.cine.set_tex_map_flags(flags);
            null_slot()
        }
        // 依 flag 与 fade>0 写 [CGameUI+0x180] 四态。
        "ShowInterface" => {
            core.misc_ui_flow
                .cine_ui
                .show_interface(bool_arg(args, 0), real_arg(args, 1));
            null_slot()
        }
        // 依 [+0x180] ∈ {1,3} 分派（3D 肖像归 U-M5）——只落六实参记录
        // （`portraitUnitId, color, speakerTitle, text, sceneDuration, voiceoverDuration`）。
        "SetCinematicScene" => {
            let (_title, title_id) = match text_arg(core, name, args, 2) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let (_text, text_id) = match text_arg(core, name, args, 3) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            core.misc_ui_flow.cine_ui.cinematic_scene = Some(CinematicSceneRecord {
                portrait_unit_id: int_arg(args, 0),
                player_color: handle_arg(args, 1),
                speaker_title_id: title_id,
                text_id,
                scene_duration: real_arg(args, 4),
                voiceover_duration: real_arg(args, 5),
            });
            null_slot()
        }
        "EndCinematicScene" => {
            core.misc_ui_flow.cine_ui.cinematic_scene = None;
            null_slot()
        }
        // 写 [+0x1ac] 与 [CWorldFrame+0x1c0]=!flag。
        "EnableUserControl" => {
            core.misc_ui_flow
                .cine_ui
                .enable_user_control(bool_arg(args, 0));
            null_slot()
        }
        "EnableUserUI" => {
            core.misc_ui_flow.cine_ui.enable_user_ui(bool_arg(args, 0));
            null_slot()
        }
        "ForceCinematicSubtitles" => {
            core.misc_ui_flow
                .cine_ui
                .force_cinematic_subtitles(bool_arg(args, 0));
            null_slot()
        }
        "ForceUICancel" => {
            core.misc_ui_flow
                .cine_ui
                .ui_force_requests
                .push(UiForceRequest::Cancel);
            null_slot()
        }
        "ForceUIKey" => {
            let (_key, id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            core.misc_ui_flow
                .cine_ui
                .ui_force_requests
                .push(UiForceRequest::Key(id));
            null_slot()
        }
        "PlayCinematic" => {
            let (_t, id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            core.misc_ui_flow.cine_ui.play_cinematic = Some(id);
            null_slot()
        }
        "PlayModelCinematic" => {
            let (_t, id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            core.misc_ui_flow.cine_ui.play_model_cinematic = Some(id);
            null_slot()
        }
        "SetIntroShotModel" => {
            let (_t, id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            core.misc_ui_flow.cine_ui.intro_shot_model = Some(id);
            null_slot()
        }
        // 写 [CWorldFrame+0x324]=flag。
        "EnableOcclusion" => {
            core.misc_ui_flow
                .cine_ui
                .enable_occlusion(bool_arg(args, 0));
            null_slot()
        }
        // 显隐 [CGameUI+0x410/+0x414] 两按钮（两实参分写）。
        "EnableMinimapFilterButtons" => {
            core.misc_ui_flow
                .cine_ui
                .enable_minimap_filter_buttons(bool_arg(args, 0), bool_arg(args, 1));
            null_slot()
        }
        // 0x6f26c5f0：从 VM ctx 的 codeId→包装 缓存表摘除并释放（E-0327 §
        // DestroyCondition 同体）——产品＝filterfuncs 除名，miss 静默。
        "DestroyFilter" => {
            core.filterfunc_remove(handle_arg(args, 0));
            null_slot()
        }
        _ => return None,
    };
    Some(Ok(slot))
}

/// common.j `(red, green, blue, alpha)` 四实参（自 `base` 起）打包 `A<<24|R<<16|G<<8|B`。
fn pack_rgba(args: &[Slot], base: usize) -> u32 {
    dialog_text::pack_argb(
        int_arg(args, base + 3),
        int_arg(args, base),
        int_arg(args, base + 1),
        int_arg(args, base + 2),
    )
}
