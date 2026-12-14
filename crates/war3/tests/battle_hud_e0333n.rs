//! 对局 HUD 呈现沿留套件·R343 四档增补消费（E-0333 增补 HUD-EV12＋E-0335
//! 增补二＋E-0209 增补二＋E-0264 增补七；HUD-PRESENT-W2 纯消费写码窗
//! R344，2026-12-14；零 REA job）。
//!
//! 权威面＝四详情档增补节（HEAD blob 63de261b）；验收向量＝
//! `evidence/summaries/e0333n-hud-present-ev2.txt`（LF 归一 sha256 见
//! [`SUMMARY_SHA`]，探针 129/129 双跑同哈希；模型来源＝probe_e0333n＋
//! REA ev59-b/ev60-a..d raw 伪码＋零桥 capstone 对拍）。
//! **钉值机械引用探针摘要／raw 伪码，期望值绝不取自本实现输出**（着色/
//! 内缩向量按公式独立手算）；消费窗零 REA job。覆盖：N1 摘要身份／
//! N2 vt[0] OnRect 勘正＋绑定极性翻正锚／N3 冷却驱动链／N4 CSimpleButton
//! 状态机／N5 装配＋SetText＋FDF 常量／N6 CStatBar 三段着色＋站序／
//! N7 minimap R343 增补／N8 COccupUI 清账／N9 图标装载链。

#![allow(dead_code)]

mod common;

use std::path::Path;

use war3::game_hud::cmdbar_bind::{
    cooldown_build_ops, cooldown_callback, cooldown_drive, on_rect_inset, BindOutcome, BindRec,
    CmdButtonBinding, CMD_BUTTON_CTOR_VA, COOLDOWN_ACTIVE_FLAG, COOLDOWN_BASE_VA,
    COOLDOWN_DRIVE_VA, COOLDOWN_MODEL_KEY, COOLDOWN_SPELL_VA, COOLDOWN_SUPPRESS_FLAG,
    COOLDOWN_TIMER_OFF, CTOR_DEFAULT_SIZE_BITS, DATA_ALLOC_SIZE, INSET_RATIO_BITS, LGA_TAG,
    ONRECT_BASE_VA, ONRECT_OVERRIDE_VA, OUTER_RECT_OFF, SPRITE_FRAME_ALLOC, VALUE_GETTER_VT_OFF,
    VT_COL_PLUS,
};
use war3::game_hud::cmdbar_icon::{
    base_name, disabled_path, load_chain, slot_load, SlotBind, DEFAULT_BUTTON_KEY,
    DISABLED_ART_PATH_KEY, DISABLED_FORMAT, ICON_LOAD_VA, SLOT_DISABLED, SLOT_NORMAL,
};
use war3::game_hud::minimap::update_chain::{
    dtor_release_ops, ping_b_gate, update_tail_ops, CANVAS_SUBMIT_VA, DIRTY_MARK_VA,
    DRAG_EVENT_CODE, DTOR_VA, PING_B_END_OFF, PING_B_SLOT_COUNT, PING_RTTI_ADDR,
    VIEWPORT_MATRIX_OFF, VIEWPORT_UPDATE_VA, VT_WRITE_SITES,
};
use war3::game_hud::simple_button::{
    ButtonState, SimpleButton, CTOR_VA, EVENT_MASK_DEFAULT, HOVER_ENTER_VA, HOVER_LEAVE_VA,
    PRESSED_DX_BITS, PRESSED_DY_BITS, PRESS_VA, RELEASE_VA, SET_STATE_VA, VT,
};
use war3::game_hud::statusbar::{
    dirty_submit, life_segment_color, obj_refresh, occup_update_ops, statbar_ctor_ops,
    statbar_tick, unit_refresh, world_create_ops, StatType, BACKDROP_COLOR, BACKDROP_EXPAND,
    BIND_TEX_VA, BUILD_CLEANUP_VA, CONSTRUCT_GROW_VA, FILL_COLOR_LIFE, FILL_COLOR_MANA,
    FILL_COLOR_XP, FRAME_NAME_TABLE_VA, OCCUP_HIGHLIGHT_COLOR, OCCUP_UI_CTOR_VA, OCCUP_UI_VT,
    POOL_GROW_COCCUP_VA, STATBAR_CTOR_VA, STATBAR_OBJ_REFRESH_VA, STATBAR_TICK_VA,
    STATBAR_UNIT_REFRESH_VA, STATBAR_VT, STAT_PERIOD, STAT_PERIOD_BITS, WORLD_BAR_ANCHOR,
    WORLD_BAR_CREATE_VA, WORLD_BAR_TYPE, XP_FALLBACK_BITS,
};
use war3::game_hud::upper_buttonbar::{
    assemble_buttons, assemble_ops, chat_text_keys, route_upper_button, ASSEMBLE_VA, CHAT_LABEL,
    FDF_SHA256, FDF_SIZE_BYTES, FDF_SOURCE_MPQ, GLOBAL_STRINGS_KEYS, GS_SHA256, GS_SIZE_BYTES,
    GS_SOURCE_MPQ, KEY_CHAT, KEY_LOG, LOG_LABEL, MAIN_VT, SETTEXT_STATION_COUNTS, STATE_SLICES,
    TEMPLATE_HEIGHT, TEMPLATE_WIDTH,
};

// ─────────────────────────
// 证据件（模板=battle_hud_e0333m；钉不静默）
// ─────────────────────────

const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const SUMMARY: &str = "summaries/e0333n-hud-present-ev2.txt";
/// 摘要 LF 归一 sha256（实算＝盘面 LF 归一双跑同哈希 `f4c8effb…d15f807`）。
const SUMMARY_SHA: &str = "f4c8effbe4354e1d5271a22ce8a1757ca5f4a24e891fdd89e22926b4ed15f807";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn sha256_lf(b: &[u8]) -> String {
    let mut lf = b.to_vec();
    lf.retain(|&c| c != b'\r');
    hex(&common::sha256(&lf))
}

fn read(rel: &str) -> Vec<u8> {
    let p = Path::new(EVIDENCE).join(rel);
    match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) => panic!("证据件缺失（语料门不静默绿）：{} — {}", p.display(), e),
    }
}

fn summary() -> String {
    String::from_utf8_lossy(&read(SUMMARY)).replace("\r\n", "\n")
}

// ─────────────────────────
// N1 摘要身份＋探针计数
// ─────────────────────────

#[test]
fn n01_summary_identity_and_counts() {
    let raw = read(SUMMARY);
    assert_eq!(
        sha256_lf(&raw),
        SUMMARY_SHA,
        "N01 摘要 LF 归一 sha256（登记钉）"
    );
    let s = summary();
    assert!(
        s.contains("合计 129 断言：129 PASS / 0 FAIL"),
        "N01a 探针计数行（129/129 双跑同哈希）"
    );
    for face in [
        "A. 面 A 小地图绘制管线沿留",
        "B. 面 B 命令卡按钮呈现链沿留",
        "C. 面 C UpperButtonBar 状态贴图/文案写方/FDF 语料",
        "D. 面 D 世界血条 CStatBar 定谳",
    ] {
        assert!(s.contains(face), "N01b 面节缺失：{}", face);
    }
    // 勘正行机械锚（四笔域内硬勘正的摘要面）。
    assert!(s.contains("A4a 勘正 HUD-EV11 A5"), "N01c A5 勘正行");
    assert!(s.contains("B2b 勘正 HUD-EV11 B1"), "N01d vt[0] 勘正行");
    assert!(s.contains("C1c 勘正 HUD-EV11 C1"), "N01e 主表[4] 勘正行");
    assert!(
        s.contains("D4a 勘正 HUD-EV11 D3"),
        "N01f RallyIndicator 勘正行"
    );
}

// ─────────────────────────
// N2 vt[0] OnRect 勘正＋绑定极性翻正锚（B1/B2 摘要行＋行为向量）
// ─────────────────────────

#[test]
fn n02_onrect_override_and_bind_polarity() {
    let s = summary();
    // 摘要锚：vt[0]=OnRect 覆写（非 Record 绑定入口）；vt+0x2dc=冷却余时。
    assert!(
        s.contains("vt[0]=FUN_6f332030 调基 OnRect(0x6f0b99c0)"),
        "N02a OnRect 摘要行"
    );
    assert!(
        s.contains("CAbilitySpell::vt+0x2dc = 0x6f3f72b0"),
        "N02b vt+0x2dc 终裁摘要行"
    );
    // 槽常量（R343 B2 定名；值与 R340 表一致，勘正在语义标签）。
    assert_eq!(VT_COL_PLUS[1], 0x6f332030, "N02c vt[0]=OnRect 覆写址");
    assert_eq!(VT_COL_PLUS[3], 0x6f38a240, "N02d vt[2]=标量删除析构址");
    assert_eq!(VT_COL_PLUS[5], 0x6f0bce10, "N02e vt[4]=矩形 getter 址");
    assert_eq!(ONRECT_OVERRIDE_VA, 0x6f332030);
    assert_eq!(ONRECT_BASE_VA, 0x6f0b99c0);
    assert_eq!(OUTER_RECT_OFF, 0x168);
    assert_eq!(INSET_RATIO_BITS, 0x3ca3d70a);
    // OnRect 内缩行为向量（公式独立手算；mulss/subss 单次舍入＝f32 逐步）。
    let (outer, inner) = on_rect_inset([0.0, 0.0, 1.0, 1.0]);
    assert_eq!(outer, [0.0, 0.0, 1.0, 1.0], "N02f 外框原样");
    assert_eq!(inner, [0.02, 0.02, 0.98, 0.98], "N02g 单位框内缩 2%");
    let (_, inner) = on_rect_inset([0.0, 0.0, 0.85, 0.022]);
    // dx=0.85×0.02=0.017、dy=0.022×0.02≈0.00044（f32 逐步）。
    assert_eq!(inner[0], 0.017f32, "N02h x 内缩=宽×2%");
    assert_eq!(
        inner[1],
        (0.022f32 - 0.0) * 0.02,
        "N02i y 内缩=高×2%（位型复算同源）"
    );
    assert_eq!(inner[2], 0.85f32 - 0.017, "N02j 右缘对称内缩");
    // 绑定极性（asm comiss/jb 勘正的产品面＝m 套件 T03 已翻；本件锚语义链）。
    assert_eq!(VALUE_GETTER_VT_OFF, 0x2dc);
    assert_eq!(COOLDOWN_BASE_VA, 0x6f3f71d0);
    assert_eq!(COOLDOWN_SPELL_VA, 0x6f3f72b0);
    assert_eq!(COOLDOWN_ACTIVE_FLAG, 0x200);
    assert_eq!(COOLDOWN_SUPPRESS_FLAG, 0x400);
    assert_eq!(COOLDOWN_TIMER_OFF, 0xd0);
    // 行为向量：冷却语义＝新记录剩余更短（值更小）才换绑。
    let mut b = CmdButtonBinding::default();
    b.bind(Some(BindRec::new(LGA_TAG, 0, 10)), &|r| r.value, true);
    assert_eq!(
        b.bind(Some(BindRec::new(LGA_TAG, 0, 10)), &|r| r.value, true),
        BindOutcome::Rejected,
        "N02k 等值拒（jb 不跳）"
    );
    assert_eq!(
        b.bind(Some(BindRec::new(LGA_TAG, 0, 4)), &|r| r.value, true),
        BindOutcome::Applied,
        "N02l 冷却更短（4<10）→ 绑"
    );
    assert_eq!(
        b.bind(Some(BindRec::new(LGA_TAG, 0, 6)), &|r| r.value, true),
        BindOutcome::Rejected,
        "N02m 冷却更长（6>4）→ 拒"
    );
}

// ─────────────────────────
// N3 冷却遮罩驱动链（B4 摘要行＋站模型向量）
// ─────────────────────────

#[test]
fn n03_cooldown_drive_chain() {
    let s = summary();
    for line in [
        "B4d 冷却驱动 FUN_6f3b5810 懒调 FUN_6f3901d0 构冷却子帧",
        "B4e FUN_6f3b5810 注册冷却进度回调 0x6f38fdd0",
        "B4f 冷却回调 FUN_6f38fdd0 调 FUN_6f398b30 读进度，归零调 FUN_6f39a4c0 隐藏",
        "B4g FUN_6f3901d0 载入模型键 'CommandButtonCooldown'",
    ] {
        assert!(s.contains(line), "N03a 摘要行缺失：{}", line);
    }
    assert_eq!(COOLDOWN_DRIVE_VA, 0x6f3b5810);
    assert_eq!(COOLDOWN_MODEL_KEY, "CommandButtonCooldown");
    assert_eq!(SPRITE_FRAME_ALLOC, 0x1b0);
    assert_eq!(CMD_BUTTON_CTOR_VA, 0x6f37fe10);
    assert_eq!(CTOR_DEFAULT_SIZE_BITS, 0x3d1ba5e3);
    assert_eq!(DATA_ALLOC_SIZE, 0x6d8);
    assert_eq!(
        cooldown_build_ops(),
        [
            "alloc_sprite_frame_0x1b0",
            "ctor_sprite_frame",
            "store_0x19c",
            "set_model_cooldown",
            "anchor_full",
            "flags_or_bit1",
            "wrap_glue_frame_0x128_scale_1a4",
        ],
        "N03b 懒建站序（FUN_6f3901d0 伪码逐句）"
    );
    // 驱动向量①：记录门 0 → 体首直返（无隐站）。
    let out = cooldown_drive(None, Some(1), true, true, 2.0, false, false);
    assert!(!out.hid_old && !out.unbound, "N03c 记录门 0 直返");
    // ②：门败（解析空/标签外/忙）→ 隐旧＋解绑。
    let out = cooldown_drive(Some(1), None, true, true, 2.0, false, false);
    assert!(out.hid_old && out.unbound, "N03d 解析败 → 隐＋解绑");
    let out = cooldown_drive(Some(1), Some(1), false, true, 2.0, false, false);
    assert!(out.unbound, "N03e 标签外 → 解绑");
    let out = cooldown_drive(Some(1), Some(1), true, false, 2.0, false, false);
    assert!(out.unbound, "N03f 忙 → 解绑");
    // ③：冷却非零 → 懒建＋回调＋Show；读数已记。
    let out = cooldown_drive(Some(1), Some(1), true, true, 3.5, false, true);
    assert!(out.hid_old && !out.unbound, "N03g 门过不绑");
    assert_eq!(out.cooldown, Some(3.5), "N03h vt+0x2dc 读数");
    assert!(out.lazy_built, "N03i [+0x19c]==0 → 懒建");
    assert!(out.callback_registered && out.wrap_shown, "N03j 回调＋Show");
    // ④：帧已在 → 零懒建。
    let out = cooldown_drive(Some(1), Some(1), true, true, 1.0, true, true);
    assert!(!out.lazy_built, "N03k 帧在场零懒建");
    // ⑤：读数 0.0f → 仅隐不绑不 Show（伪码 goto 尾；档面「归零解绑」收窄）。
    let out = cooldown_drive(Some(1), Some(1), true, true, 0.0, true, true);
    assert!(out.hid_old && !out.unbound, "N03l 归零仅隐不绑（收窄注记）");
    assert!(!out.wrap_shown, "N03m 归零不 Show");
    // 回调向量：this==0 → (0,false)；进度 0 → 隐。
    assert_eq!(cooldown_callback(false, 0.7), (0.0, false), "N03n this 空");
    assert_eq!(
        cooldown_callback(true, 0.0),
        (0.0, true),
        "N03o 进度归零 → 隐"
    );
    assert_eq!(cooldown_callback(true, 0.5), (0.5, false), "N03p 进度透传");
}

// ─────────────────────────
// N4 CSimpleButton 状态机（C3 摘要行＋行为向量）
// ─────────────────────────

#[test]
fn n04_simple_button_state_machine() {
    let s = summary();
    for line in [
        "C3b CSimpleButton vt[20/21] = 按下(0x6f0bb6c0)/释放(0x6f0bb760)",
        "C3d CSimpleButton vt[27/28] = 触发点击事件(0x6f0bb560)/状态切换 SetState(0x6f0bb860)",
        "C3e CSimpleButton ctor 默认按下文案偏移 ±0.001f (0x3a83126f / 0xba83126f)",
    ] {
        assert!(s.contains(line), "N04a 摘要行缺失：{}", line);
    }
    assert_eq!(VT, 0x6f95c9a4);
    assert_eq!(CTOR_VA, 0x6f0bb2a0);
    assert_eq!(SET_STATE_VA, 0x6f0bb860);
    assert_eq!(PRESS_VA, 0x6f0bb6c0);
    assert_eq!(RELEASE_VA, 0x6f0bb760);
    assert_eq!(HOVER_ENTER_VA, 0x6f0bb5e0);
    assert_eq!(HOVER_LEAVE_VA, 0x6f0bb650);
    assert_eq!(PRESSED_DX_BITS, 0x3a83126f);
    assert_eq!(PRESSED_DY_BITS, 0xba83126f);
    assert_eq!(EVENT_MASK_DEFAULT, 0x10);
    // ctor 域。
    let mut sb = SimpleButton::new();
    assert_eq!(sb.state, 1, "N04b FUN_6f0bb4e0(1) 初始 Normal");
    assert_eq!(sb.event_mask, 0x10, "N04c 事件掩码 0x10");
    // SetState：三态贴图切换（新槽非零 → 显；尾写 [+0x138]）。
    sb.textures = [0x11, 0x22, 0x33];
    sb.set_state(ButtonState::Pushed.raw(), 0, true);
    assert_eq!(sb.state, 2, "N04d 切 Pushed");
    assert_eq!(sb.texture_current, 0x33, "N04e [+0x164]=新槽贴图");
    assert!(sb.ops.contains(&"texture_show_new"), "N04f 显新 op");
    sb.set_state(ButtonState::Pushed.raw(), 0, true);
    assert_eq!(
        sb.ops.iter().filter(|o| **o == "texture_show_new").count(),
        1,
        "N04g 同态 no-op（new==cur 不切）"
    );
    // SetState flag 槽先行（[+0x13c]=flag 恒写）。
    let mut sb2 = SimpleButton::new();
    sb2.set_state(ButtonState::Normal.raw(), 7, false);
    assert_eq!(sb2.state_flag, 7, "N04h [+0x13c]=flag 恒写");
    assert!(!sb2.ops.contains(&"texture_show_new"), "N04i 同态零贴图 op");
    // 按下：非禁用门 → 掩码 btn|btn<<4 → 命中 → 发事件＋切 Pushed。
    // 掩码两半（asm 0x6f0bb6c0）：btn 平位＝按下发事件位、btn<<4＝释放发
    // 事件位。ctor 默认掩码 0x10：button=0x10 → 发+推；button=1 → 只推
    // （平位不在掩码，fire 支不触发）。
    let mut sb3 = SimpleButton::new();
    let (fire, push, ret) = sb3.press(0x10, true);
    assert!(fire && push && ret == 1, "N04j 命中 → 发事件＋切 Pushed");
    assert_eq!(sb3.state, 2, "N04k 态=2");
    let mut sb3b = SimpleButton::new();
    let (fire, push, ret) = sb3b.press(1, true);
    assert!(!fire && push && ret == 1, "N04j2 平位缺 → 只推不发");
    let (fire0, _, ret0) = SimpleButton::new().press(0x10, false);
    assert!(!fire0 && ret0 == 0, "N04l 未命中 → 返 0");
    // 禁用态按下零动作。
    let mut sb4 = SimpleButton::new();
    sb4.state = 0;
    assert_eq!(sb4.press(1, true), (false, false, 0), "N04m 禁用零动作");
    // 掩码 btn<<4 支：释放臂专用高半掩码。
    let mut sb5 = SimpleButton::new();
    sb5.state = 2;
    let rel = sb5.release(1, true);
    assert!(rel, "N04n 原态 2 → 处理并返 true");
    assert_eq!(sb5.state, 1, "N04o 释放恢复 Normal");
    assert_eq!(
        SimpleButton::new().release(1, true),
        false,
        "N04p 原态 1 → false"
    );
    // Hover：显隐高亮子帧＋事件 id。
    let mut sb6 = SimpleButton::new();
    sb6.highlight_child = true;
    let id = sb6.hover_enter(0x130, true);
    assert_eq!(id, Some(0x130), "N04q 进事件 id=[+0x130]");
    assert!(sb6.highlight_shown && sb6.hover_flag, "N04r 高亮显＋旗置");
    let id = sb6.hover_leave(0x134, true);
    assert_eq!(id, Some(0x134), "N04s 离事件 id=[+0x134]");
    assert!(!sb6.highlight_shown && !sb6.hover_flag, "N04t 高亮隐＋旗清");
    assert_eq!(ButtonState::from_raw(3), None, "N04u 界外态 None");
}

// ─────────────────────────
// N5 装配＋SetText＋FDF 四态切片（C1/C2/C4/C5 摘要行＋常量对拍）
// ─────────────────────────

#[test]
fn n05_assembly_settext_and_fdf_slices() {
    let s = summary();
    for line in [
        "C1d CUpperButtonBar 主表[9] = 0x6f398340 (四子按钮装配 + KEY_CHAT/KEY_LOG 文案写方)",
        "C2c FUN_6f398340 初始禁用 Quests 按钮 (FUN_6f0bb4e0(0))",
        "C2d FUN_6f398340 调 FUN_6f0bbc10/6f0bb9f0/6f0bb950 写 Normal/Highlight/Disabled 文案",
        "C5a MPQ 覆盖链 UpperButtonBar.fdf 生效=War3Patch.mpq 2916B",
        "C5g GlobalStrings.fdf 生效=War3Patch.mpq 69972B",
    ] {
        assert!(s.contains(line), "N05a 摘要行缺失：{}", line);
    }
    assert_eq!(ASSEMBLE_VA, 0x6f398340);
    assert_eq!(MAIN_VT[9], 0x6f398340, "N05b 主表[9]=装配体");
    let (frames, slots) = assemble_buttons();
    assert_eq!(
        frames,
        [
            "UpperButtonBarMenuButton",
            "UpperButtonBarAlliesButton",
            "UpperButtonBarQuestsButton",
            "UpperButtonBarChatButton",
        ],
        "N05c 四帧名（0x6f994c20..74 装配序）"
    );
    assert_eq!(slots, [0x130, 0x134, 0x138, 0x160], "N05d 四槽");
    assert_eq!(
        assemble_ops()
            .iter()
            .filter(|o| **o == "bind_hover_4_5")
            .count(),
        4,
        "N05e 悬停 (4,5)×4 站（探针 C2b＝FUN_6f0bb830 恰 4）"
    );
    assert_eq!(
        assemble_ops()
            .iter()
            .filter(|o| o.starts_with("bind_click_"))
            .count(),
        4,
        "N05e2 点击路由 0..3×4 站（探针 C2a）"
    );
    assert!(
        assemble_ops().contains(&"disable_quests"),
        "N05f Quests 默认禁用站"
    );
    // SetText：多人 KEY_CHAT/CHAT；单人 KEY_LOG/LOG。
    assert_eq!(chat_text_keys(true), ("KEY_CHAT", "CHAT"), "N05g 多人分支");
    assert_eq!(chat_text_keys(false), ("KEY_LOG", "LOG"), "N05h 单人分支");
    assert_eq!(
        SETTEXT_STATION_COUNTS,
        (2, 2, 1),
        "N05i 写站计数（探针 C2d）"
    );
    assert_eq!(
        route_upper_button(4),
        Some(war3::game_hud::upper_buttonbar::UpperRoute::EventC45)
    );
    // FDF 四态切片（摘要 C5fdf TexCoord 行逐值对拍）。
    for (i, (l, r, t, b)) in STATE_SLICES.iter().enumerate() {
        let expect = format!(
            "TexCoord {}, {}, {}, {},",
            fmt_fdf(*l),
            fmt_fdf(*r),
            fmt_fdf(*t),
            fmt_fdf(*b)
        );
        assert_eq!(
            s.matches(&expect).count() >= 1,
            true,
            "N05j 切片 {i} 摘要行缺失：{expect}"
        );
    }
    // 行几何单调（步长 0.25＝行高 0.171875＋间隔）。
    assert_eq!(STATE_SLICES[3].2, 0.75, "N05k Highlight 行顶=0.75");
    assert_eq!(TEMPLATE_WIDTH, 0.085);
    assert_eq!(TEMPLATE_HEIGHT, 0.022);
    assert_eq!(FDF_SOURCE_MPQ, "War3Patch.mpq");
    assert_eq!(FDF_SIZE_BYTES, 2916);
    assert_eq!(GS_SOURCE_MPQ, "War3Patch.mpq");
    assert_eq!(GS_SIZE_BYTES, 69972);
    // sha256 摘要行前缀对拍（C5a/C5g 行内 16 位前缀）。
    assert!(s.contains(&FDF_SHA256[..16]), "N05l FDF sha 前缀");
    assert!(s.contains(&GS_SHA256[..16]), "N05m GS sha 前缀");
    assert_eq!(FDF_SHA256.len(), 64, "N05n sha256 全长");
    assert_eq!(GS_SHA256.len(), 64, "N05o sha256 全长");
    for k in GLOBAL_STRINGS_KEYS {
        assert!(
            s.contains(&format!("C5gs-{k} GlobalStrings.fdf 含键 {k}")),
            "N05p GS 键 {k}"
        );
    }
    assert_eq!(KEY_CHAT, "KEY_CHAT");
    assert_eq!(KEY_LOG, "KEY_LOG");
    assert_eq!(CHAT_LABEL, "CHAT");
    assert_eq!(LOG_LABEL, "LOG");
}

/// FDF TexCoord 值的原文格式（.fdf 十进制直书：整值带一位小数 `0.0`，
/// 分数值最短形 `0.6640625`）。
fn fmt_fdf(v: f32) -> String {
    if v.fract() == 0.0 {
        format!("{:.1}", v)
    } else {
        format!("{}", v)
    }
}

// ─────────────────────────
// N6 CStatBar 三段着色＋站序（D1/D2/D3 摘要行＋公式独立向量）
// ─────────────────────────

#[test]
fn n06_statbar_three_segment_color() {
    let s = summary();
    for line in [
        "D1c CStatBar vt[13](+0x34) = 0x6f3a49c0 (每帧轮询更新体)",
        "D3a CStatBar::slot13 FUN_6f3a49c0 每帧调 FUN_6f0bc0c0 + 0.25s 倒计时归零调 vt+0x78",
        "D3b CStatBar::slot29 FUN_6f3bd490 读生命比(6f398ff0)/法力比(6f399060) + 三段着色写 FUN_6f0bfa30 + 调 vt+0x6c SetMinMaxValue",
        "D2d CStatBar ctor 设刷新周期 [+0x150]=0.25f (0x3e800000)",
    ] {
        assert!(s.contains(line), "N06a 摘要行缺失：{}", line);
    }
    assert_eq!(STATBAR_VT, 0x6f98f52c);
    assert_eq!(STATBAR_CTOR_VA, 0x6f383f60);
    assert_eq!(STATBAR_TICK_VA, 0x6f3a49c0);
    assert_eq!(STATBAR_UNIT_REFRESH_VA, 0x6f3bd490);
    assert_eq!(STATBAR_OBJ_REFRESH_VA, 0x6f3be9a0);
    assert_eq!(STAT_PERIOD_BITS, 0x3e800000);
    assert_eq!(STAT_PERIOD, 0.25);
    assert_eq!(FRAME_NAME_TABLE_VA, 0x6f98e328);
    assert_eq!(BACKDROP_COLOR, 0xff000000);
    assert_eq!(BACKDROP_EXPAND, 0.001);
    assert_eq!(WORLD_BAR_CREATE_VA, 0x6f374e60);
    assert_eq!(WORLD_BAR_TYPE, 5);
    assert_eq!(WORLD_BAR_ANCHOR, 0.3);
    // 三段着色向量（asm 0x6f3bd51a..0x6f3bd59f 公式独立手算）：
    // r=0.7（>0.6）→ R=(u8)(int)(255−(0.2)·510)=153=0x99 → 0xff99ff00。
    assert_eq!(life_segment_color(0.7), 0xff99_ff00, "N06b 高段绿→黄");
    // r=0.6（≤0.6 且 >0.3）→ G=(u8)(int)(1.0·255)=255 → 0xffffff00（黄）。
    assert_eq!(life_segment_color(0.6), 0xffff_ff00, "N06c 界 0.6 归中段");
    // r=0.45 → G=(u8)(int)(0.75·255)=191=0xbf → 0xffffbf00。
    assert_eq!(life_segment_color(0.45), 0xffff_bf00, "N06d 中段黄");
    // r=0.3（≤0.3）→ G=(u8)(int)(0.375·255)=95=0x5f → 0xffff5f00。
    assert_eq!(life_segment_color(0.3), 0xffff_5f00, "N06e 界 0.3 归低段");
    // r=0.2 → G=(u8)(int)(0.25·255)=63=0x3f → 0xffff3f00（暗红段）。
    assert_eq!(life_segment_color(0.2), 0xffff_3f00, "N06f 低段暗红");
    // 类型表色（ctor 初始填充色）。
    assert_eq!(StatType::Mana0.initial_color(), FILL_COLOR_MANA);
    assert_eq!(StatType::Life1.initial_color(), FILL_COLOR_LIFE);
    assert_eq!(StatType::Xp2.initial_color(), FILL_COLOR_XP);
    assert!(StatType::Life5.is_life() && !StatType::Mana4.is_life());
    assert_eq!(StatType::from_raw(6), None, "N06g 界外型 None");
    // 单位刷新出口：生命族带色；法力族直通；经验族兜底 100.0f。
    let out = unit_refresh(StatType::Life3, 0.45, false);
    assert_eq!(out.color, Some(0xffff_bf00), "N06h 生命族色随 r");
    assert_eq!(out.ratio, 0.45, "N06i vt+0x6c 比率=r");
    let out = unit_refresh(StatType::Mana0, 0.5, false);
    assert_eq!(out.color, None, "N06j 法力族无色写支");
    let out = unit_refresh(StatType::Xp2, 0.0, true);
    assert_eq!(
        out.ratio,
        f32::from_bits(XP_FALLBACK_BITS),
        "N06k xp 兜底 100.0f"
    );
    // 通用刷新分派：单位支转 vt+0x74；非单位生命族直算；他型 0.0。
    let (fwd, c, r) = obj_refresh(StatType::Life1, true, 0.8);
    assert!(fwd && c.is_none(), "N06l 单位支转发 vt+0x74");
    let (fwd, c, r) = obj_refresh(StatType::Life1, false, 0.8);
    assert!(
        !fwd && c == Some(life_segment_color(0.8)) && r == 0.8,
        "N06m 非单位生命直算"
    );
    let (fwd, c, r) = obj_refresh(StatType::Mana0, false, 0.9);
    assert!(!fwd && c.is_none() && r == 0.0, "N06n 非单位他型比率 0.0");
    // 轮询：≤0 复位 0.25f。
    assert_eq!(statbar_tick(0.25, 0.1), (0.15, false), "N06o 周期递减");
    assert_eq!(
        statbar_tick(0.1, 0.2),
        (STAT_PERIOD, true),
        "N06p 归零复位+触发"
    );
    assert_eq!(statbar_ctor_ops().len(), 10, "N06q ctor 站序长度");
    assert_eq!(world_create_ops().len(), 8, "N06r 世界创建站序长度");
    assert_eq!(dirty_submit(true).len(), 2, "N06s 置脏双站");
}

// ─────────────────────────
// N7 minimap R343 增补（A1/A2/A4 摘要行＋站模型）
// ─────────────────────────

#[test]
fn n07_minimap_dtor_ping_b_tail() {
    let s = summary();
    for line in [
        "A1a 0x6f387dfb 落于 FUN_6f387dd0 (~CMinimap 636B 析构体)",
        "A1c 0x6fb8df0c RTTI 串 = .?AUPing@@",
        "A5e FUN_6f3a2fa0 拖拽臂内联填事件码 0x10065",
        "A4a 勘正 HUD-EV11 A5：FUN_6f0e38a0 唯一 E8 = 0x6f0e38be→0x6f0e3890",
    ] {
        assert!(s.contains(line), "N07a 摘要行缺失：{}", line);
    }
    assert_eq!(VT_WRITE_SITES, [0x6f382178, 0x6f387dfb]);
    assert_eq!(DTOR_VA, 0x6f387dd0);
    assert_eq!(PING_RTTI_ADDR, 0x6fb8df0c);
    assert_eq!(PING_B_END_OFF, 0x2800);
    assert_eq!(PING_B_SLOT_COUNT, 256);
    assert_eq!(DRAG_EVENT_CODE, 0x1_0065);
    assert_eq!(CANVAS_SUBMIT_VA, 0x6f0e38a0);
    assert_eq!(DIRTY_MARK_VA, 0x6f0e3890);
    assert_eq!(VIEWPORT_UPDATE_VA, 0x6f3b89f0);
    assert_eq!(VIEWPORT_MATRIX_OFF, 0x750);
    // B 表三非零门。
    assert!(ping_b_gate(1, 1, 1), "N07b 三非零 → 步");
    assert!(
        !ping_b_gate(0, 1, 1) && !ping_b_gate(1, 0, 1) && !ping_b_gate(1, 1, 0),
        "N07c 任一零 → 跳"
    );
    assert_eq!(
        dtor_release_ops(),
        [
            "vt_primary_secondary_reset",
            "release_resources",
            "ping_tables_item_release_stride_0x28",
            "ordinal_403_ping_a",
            "ordinal_403_ping_b",
        ],
        "N07d 析构释放序"
    );
    assert_eq!(
        update_tail_ops(true, true, false),
        vec!["viewport_update"],
        "N07e 模式查询 0 → 视口更新（旗位不涉）"
    );
    assert_eq!(
        update_tail_ops(false, false, true),
        vec!["viewport_update", "canvas_submit_dirty"],
        "N07f 旗位 0 → 视口更新＋标脏"
    );
    assert_eq!(
        update_tail_ops(false, true, false),
        Vec::<&str>::new(),
        "N07g 双门不中 → 静"
    );
}

// ─────────────────────────
// N8 COccupUI 清账（D3/D5 摘要行＋站序）
// ─────────────────────────

#[test]
fn n08_occupui_closure() {
    let s = summary();
    for line in [
        "D5a FUN_6f383240 为 COccupUI ctor (写 vt 0x6f992fd8)",
        "D5d 池增容三 caller = FUN_6f3ad9e0(清理置 0) / FUN_6f3b1d80(占用数高亮) / FUN_6f3b37f0(绑定单位并扩容)",
        "D5e FUN_6f3b1d80 占用格高亮色 DAT_6fb69bb0 = 0xFFFFF010 (亮黄 ARGB)",
        "D5f FUN_6f0bc130(tex, param_2) 懒建 0xe8B CSimpleTexture 并把 param_2 原样透传给 FUN_6f0bc220(tex, param_2)",
    ] {
        assert!(s.contains(line), "N08a 摘要行缺失：{}", line);
    }
    assert_eq!(OCCUP_UI_CTOR_VA, 0x6f383240);
    assert_eq!(OCCUP_UI_VT, 0x6f992fd8);
    assert_eq!(POOL_GROW_COCCUP_VA, 0x6f3a85d0);
    assert_eq!(CONSTRUCT_GROW_VA, 0x6f3a8990);
    assert_eq!(BUILD_CLEANUP_VA, 0x6f3ad8e0);
    assert_eq!(BIND_TEX_VA, 0x6f0bc130);
    assert_eq!(OCCUP_HIGHLIGHT_COLOR, 0xFFFF_F010);
    // 占用格更新站序：增容门＋记账门。
    let ops = occup_update_ops(5, 3, 3);
    assert_eq!(
        ops,
        [
            "pool_grow",
            "refresh_reset",
            "highlight_active_slots_yellow"
        ],
        "N08b 增容+记账双门"
    );
    let ops = occup_update_ops(3, 5, 3);
    assert_eq!(ops, ["", "", ""], "N08c occ≤count 且 ==last → 静");
}

// ─────────────────────────
// N9 图标装载链（B4k/l 摘要行＋路径构造向量）
// ─────────────────────────

#[test]
fn n09_icon_load_chain() {
    let s = summary();
    for line in [
        "B4k 图标装载器 FUN_6f336dd0 键串完整（正常槽 0x15 + DIS 禁用槽 0x16 + DefaultButton 兜底）",
        "B4l FUN_6f336dd0 体内直引 CommandButtonDisabledArtPath 与 %sDIS%s",
    ] {
        assert!(s.contains(line), "N09a 摘要行缺失：{}", line);
    }
    assert_eq!(ICON_LOAD_VA, 0x6f336dd0);
    assert_eq!(SLOT_NORMAL, 0x15);
    assert_eq!(SLOT_DISABLED, 0x16);
    assert_eq!(DEFAULT_BUTTON_KEY, "DefaultButton");
    assert_eq!(DISABLED_ART_PATH_KEY, "CommandButtonDisabledArtPath");
    assert_eq!(DISABLED_FORMAT, "%sDIS%s");
    // 基名截取（先 '\\' 后 '/'；全败全路径）。
    assert_eq!(
        base_name(r"UI\CommandBtn\axe.blp"),
        "axe.blp",
        "N09b 反斜杠截取"
    );
    assert_eq!(
        base_name("ReplaceableTextures/axe.blp"),
        "axe.blp",
        "N09c 斜杠截取"
    );
    assert_eq!(base_name("axe.blp"), "axe.blp", "N09d 无分隔符全路径");
    // DISBTN 拼接（%sDIS%s，(dir, base) 序）。
    assert_eq!(
        disabled_path("CommandBtnArt\\", "axe.blp"),
        "CommandBtnArt\\DISaxe.blp",
        "N09e DISBTN 拼接"
    );
    // 双槽决策链：主路败 → 兜底；双败 → 跳槽。
    let (n, d, dp) = load_chain(
        r"UI\Cmd\axe.blp",
        "CommandBtnArt\\",
        &war3::game_hud::cmdbar_icon::IconLoadInputs {
            normal_handle: None,
            normal_fallback_handle: Some(0xa1),
            disabled_handle: Some(0xb2),
            disabled_fallback_handle: None,
        },
    );
    assert_eq!(n, SlotBind::Bound(0xa1), "N09f 主败兜底成");
    assert_eq!(d, SlotBind::Bound(0xb2), "N09g 禁用主路成");
    assert_eq!(dp, "CommandBtnArt\\DISaxe.blp", "N09h 拼接面");
    let (n, d, _) = load_chain(
        "axe.blp",
        "dir\\",
        &war3::game_hud::cmdbar_icon::IconLoadInputs {
            normal_handle: None,
            normal_fallback_handle: None,
            disabled_handle: None,
            disabled_fallback_handle: None,
        },
    );
    assert_eq!(n, SlotBind::Skipped, "N09i 双败跳正常槽");
    assert_eq!(d, SlotBind::Skipped, "N09j 双败跳禁用槽");
    assert_eq!(
        slot_load(Some(7), Some(9), 0x15),
        SlotBind::Bound(7),
        "N09k 主路优先"
    );
}
