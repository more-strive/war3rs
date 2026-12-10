//! 屏 11 `ChatScrollBar` 沿留四项清账 契约验收套件（E-0325 增补六消费
//! 〔MENU-SCROLLBTN-W，2026-12-10，R167；事实⑯–㉑＝定位站/token/自动重复/滚轮键盘臂/
//! step_size 三站〕）。
//!
//! - 权威面：`docs/evidence/e0325.md` 增补六（事实⑯ 增/减钮定位站＝ctor 内建＋
//!   `FUN_6f0abbc0` 轴门 SetPoint 分支；事实⑰ 注册站/fire 体/相位门控；事实⑱ slot3
//!   接收站与按住自动重复；事实⑲ 滚轮投递面与键盘滚动臂；事实⑳ `FUN_6f0b6430/6460`
//!   体转录；事实㉑ step_size 三站与 CTextArea ctor 滚动条段）。
//! - 验收向量：`evidence/summaries/e0325h-scrollbar-ev.txt`（219/219 PASS，20,137 B，
//!   sha256 `6bff7380d31833ff70bc5b401fdf0e1baceb0f3e39c937a1aca417699f0ec111`）LF 归一
//!   身份钉＋V1–V6 纯核向量＋V7 真 MPQ 语料（`GameChatroom.fdf`）。
//! - 探针源：`evidence/parsers/probe_e0325h_scrollbar_ev.py`（sha256 `a149a2e9…5ca9`）。
//! - 声明：钉值机械引用／模型逐句转录；消费窗零 REA job、零 War3.exe 启动/attach、
//!   零视觉判读。
//!
//! 测试结构：
//! - T0：摘要 LF 归一 sha256 身份钉＋`[PASS]` 计数＋V1–V6 向量节标题；
//! - T1：锚段与站址钉（定位站/直调 6 站/token imm 普查 J8–J10/槽位偏移/锚点 id/
//!   域B·域A 掩码/既有单源同址互证）；
//! - T2：C-SB2-3 token 语义（V3 单击恰一步＋V6 相位）＋slot3 分派五臂；
//! - T3：C-SB2-4 自动重复（V4：武装/0.125f 门/余数留存/方向判/基座门/撤武装）；
//! - T4：C-SB2-5 滚轮臂与键盘臂（V5：delta<0 下滚/delta≥0 上滚/六键/no-op 三键）；
//! - T5：㉑ ctor 终态（axis 1/step 1.0 直写站/门限 0.125f/lower-upper-pos/隐藏/宽
//!   0.03）；
//! - T6：V7 真语料发射布点（px 矩形 inc 顶带/dec 底带＋纹理表五件＋发射序）。

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::fdf::dfa::Dfa;
use war3::fdf::tree::{Definitions, FrameTree};
use war3::fdf::value::ValueFaces;
use war3::glue::textarea::{
    button_anchor_rect_ui, ScrollBarPartKind, ScrollBarSlot3Outcome, ScrollBarState, TextAreaState,
    BTN_TOKEN_DEC, BTN_TOKEN_DEC_SITES, BTN_TOKEN_INC, BTN_TOKEN_INC_SITES, BTN_TOKEN_RELEASE,
    BTN_TOKEN_RELEASE_SITES, CHAT_SCROLL_STEP_SIZE, CHAT_SCROLL_STEP_WRITE_SITE,
    CTRL_MASK_DRAG_TRACK, CTRL_MASK_PRESSED, CTRL_MASK_PRESS_FIRE, CTRL_MASK_RELEASE_NOTIFY,
    EVENT_OFF_WHEEL_DELTA, KB_SCROLL_ARM_FN, KB_SCROLL_KEY_BASE, SB_BUTTON_DOMAIN_B,
    SB_CTOR_REPEAT_THRESHOLD, SB_OFF_AXIS, SB_OFF_DEC_BUTTON, SB_OFF_INC_BUTTON,
    SB_OFF_REPEAT_ACCUM, SB_OFF_REPEAT_ARMED, SB_OFF_REPEAT_THRESHOLD, SB_OFF_STEP_SIZE,
    SCROLLBAR_ARM_FN, SCROLLBAR_AXIS_SETTER_FN, SCROLLBAR_DISARM_FN,
    SCROLLBAR_PLACEMENT_CALL_SITES, SCROLLBAR_PLACEMENT_FN, SCROLLBAR_PUMP_FN, SCROLLBAR_REPEAT_FN,
    SCROLLBAR_SLOT3_FN, SCROLL_TO_LOWER_FN, SCROLL_TO_UPPER_FN, SLIDER_CTOR_STEP_SIZE,
    WHEEL_SCROLL_DOWN_FN, WHEEL_SCROLL_UP_FN,
};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;

const SUMMARY_REL: &str = "evidence/summaries/e0325h-scrollbar-ev.txt";
const SUMMARY_SHA256_LF: &str = "6bff7380d31833ff70bc5b401fdf0e1baceb0f3e39c937a1aca417699f0ec111";
const SUMMARY_LEN: usize = 20_137;
const CORPUS_REL: &str = "testdata/WarcraftIIIFrozenThrone";
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const FDF_CHATROOM_SHA256: &str =
    "7e804da84514766625f0f36898dedf21e30ed899a793907a208d3e465521a3fd";
/// 屏 11 `ChatTextArea` 布局矩形（px，y-down；与 e0325h 套件同值）。
const TA_PX: [f32; 4] = [14.375, 453.125, 476.25, 547.5];
const UI_SCALE: f32 = 1000.0;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ─────────────────────────
// T0：摘要身份钉
// ─────────────────────────

#[test]
fn t0_summary_sha256_pin() {
    let raw = std::fs::read(repo_root().join(SUMMARY_REL)).expect("e0325h 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_LEN, "摘要 20,137 B");
    let lf: Vec<u8> = raw.into_iter().filter(|&b| b != b'\r').collect();
    assert_eq!(
        hex(&sha256(&lf)),
        SUMMARY_SHA256_LF,
        "E-0325 增补六摘要 LF 归一 sha256"
    );
    let text = String::from_utf8(lf).expect("摘要 UTF-8");
    assert_eq!(text.matches("[PASS]").count(), 219, "219/219 PASS");
    assert!(text.contains("PASS=219 FAIL=0 SKIP=0"), "尾计数行在档");
    assert!(
        text.contains("## C. FUN_6f0abbc0＝增/减钮定位站（①定谳）"),
        "C 节（事实⑯ 定位站）标题在档"
    );
    assert!(
        text.contains("## G. CScrollBar slot3 接收站 FUN_6f0aba60 与自动重复站"),
        "G 节（事实⑱）标题在档"
    );
    assert!(
        text.contains("## K. 验收向量（交写码窗；期望全部源自本摘要字节钉，零运行期）"),
        "K 节（V1–V6 向量）标题在档"
    );
}

// ─────────────────────────
// T1：锚段与站址钉（事实⑯⑰；B/D/E/J 节机械摘录）
// ─────────────────────────

#[test]
fn t1_anchor_stations_and_census_pins() {
    // 定位站与全库直调恰 6 站（C13）。
    assert_eq!(SCROLLBAR_PLACEMENT_FN, 0x6f0a_bbc0, "定位站 FUN_6f0abbc0");
    let mut sites = SCROLLBAR_PLACEMENT_CALL_SITES;
    sites.sort_unstable();
    assert_eq!(
        sites,
        [
            0x6f09_3dd7,
            0x6f09_54cf,
            0x6f0a_b7cc,
            0x6f0a_cec7,
            0x6f0b_4484,
            0x6f0b_5836
        ],
        "直调恰 6＝ctor/apply13/轴set/CTextArea ctor/两沿留站（C13）"
    );
    assert_eq!(SCROLLBAR_AXIS_SETTER_FN, 0x6f09_54c0, "轴 setter（C10）");
    // CScrollBar 对象槽位偏移（B10/B20/B4/B5/B6/C3/I16）。
    assert_eq!(SB_OFF_INC_BUTTON, 0x1fc, "钮 A/inc 落 [+0x1fc]（B10）");
    assert_eq!(SB_OFF_DEC_BUTTON, 0x200, "钮 B/dec 落 [+0x200]（B20）");
    assert_eq!(SB_OFF_REPEAT_ACCUM, 0x204, "重复累计（B4）");
    assert_eq!(SB_OFF_REPEAT_THRESHOLD, 0x208, "重复门限（B5）");
    assert_eq!(SB_OFF_REPEAT_ARMED, 0x20c, "武装旗（B6）");
    assert_eq!(SB_OFF_AXIS, 0x1e4, "轴门（C3）");
    assert_eq!(SB_OFF_STEP_SIZE, 0x1f8, "step_size（I16）");
    // token 族与 imm32 全库普查站（J1–J10：fire 侧零写站）。
    assert_eq!(BTN_TOKEN_INC, 0x4011_0064);
    assert_eq!(BTN_TOKEN_DEC, 0x4011_0065);
    assert_eq!(
        BTN_TOKEN_RELEASE, 0x4011_0066,
        "撤武装/释放通知共用（B16/B23）"
    );
    let mut inc = BTN_TOKEN_INC_SITES;
    inc.sort_unstable();
    assert_eq!(
        inc,
        [0x6f0a_b6d1, 0x6f0a_ba7a],
        "imm 0x40110064 恰 2 站（J8）"
    );
    let mut dec = BTN_TOKEN_DEC_SITES;
    dec.sort_unstable();
    assert_eq!(
        dec,
        [0x6f0a_b768, 0x6f0a_ba6d],
        "imm 0x40110065 恰 2 站（J9）"
    );
    let mut rel = BTN_TOKEN_RELEASE_SITES;
    rel.sort_unstable();
    assert_eq!(
        rel,
        [0x6f0a_b71a, 0x6f0a_b7b1, 0x6f0a_baf3],
        "imm 0x40110066 恰 3 站（J10）"
    );
    // 相位掩码（B13–B15＋F2/F8/F11＋G22–G24）。
    assert_eq!(CTRL_MASK_PRESS_FIRE, 2, "域B bit1＝按下即触发（F2）");
    assert_eq!(CTRL_MASK_RELEASE_NOTIFY, 4, "域B bit2＝释放通知（F8）");
    assert_eq!(CTRL_MASK_DRAG_TRACK, 8, "域B bit3＝拖跟（E-0244）");
    assert_eq!(
        SB_BUTTON_DOMAIN_B, 0x86,
        "增/减钮域B＝2|4|0x80 ⇒ 单击恰一步（V6）"
    );
    assert_eq!(CTRL_MASK_PRESSED, 4, "域A bit2＝pressed（G23 方向判谓词）");
    // 既有单源同址互证（不另写第二式）：注册原语/槽14–16/fire 体/桶键。
    assert_eq!(
        war3::glue::evtchain::targets::FAMILY_ROUTER,
        0x6f0b_f020,
        "注册原语 FUN_6f0bf020＝evtchain 家族路由同址（E1）"
    );
    assert_eq!(
        war3::glue::mousehit::CCONTROL_SLOT14_PRESS,
        0x6f0b_ec20,
        "槽14 按下（E-0244 单源）"
    );
    assert_eq!(war3::glue::mousehit::CCONTROL_SLOT15_CLICK, 0x6f0b_edf0);
    assert_eq!(war3::glue::mousehit::CCONTROL_SLOT16_DRAG, 0x6f0b_edb0);
    assert_eq!(
        war3::glue::mousehit::FN_FIRE_CLICK,
        0x6f0b_e3a0,
        "fire 0x40090064（E11/E12）"
    );
    assert_eq!(war3::glue::mousehit::FN_NOTIFY_RELEASE, 0x6f0b_e470);
    assert_eq!(war3::glue::mousehit::FN_DRAG_EVENT, 0x6f0b_e3e0);
    assert_eq!(war3::glue::mousehit::EVENT_CLICK, 0x4009_0064);
    assert_eq!(war3::glue::mousehit::EVENT_RELEASE_NOTIFY, 0x4009_0065);
    assert_eq!(war3::glue::mousehit::EVENT_DRAG, 0x4009_0067);
    // 键盘伴生锚（B29/F16–F18）与滚轮 delta 域（H5/E16）。
    assert_eq!(war3::glue::textarea::BUTTON_KEY_EVENT, 0x4006_0064);
    assert_eq!(war3::glue::textarea::BUTTON_ACTIVATE_EVENT, 0x4009_0069);
    assert_eq!(EVENT_OFF_WHEEL_DELTA, 0x2c);
    // 定位/接收/自动重复三体与滚动小体站址。
    assert_eq!(SCROLLBAR_SLOT3_FN, 0x6f0a_ba60);
    assert_eq!(SCROLLBAR_ARM_FN, 0x6f0a_bd00);
    assert_eq!(SCROLLBAR_REPEAT_FN, 0x6f0a_bd20);
    assert_eq!(SCROLLBAR_DISARM_FN, 0x6f0a_b860);
    assert_eq!(SCROLLBAR_PUMP_FN, 0x6f0a_bb20);
    assert_eq!(WHEEL_SCROLL_DOWN_FN, 0x6f0b_6430);
    assert_eq!(WHEEL_SCROLL_UP_FN, 0x6f0b_6460);
    assert_eq!(KB_SCROLL_ARM_FN, 0x6f0b_6070);
    assert_eq!(
        KB_SCROLL_KEY_BASE, 0x205,
        "键码基−0x205（H25；与编辑框族错一位）"
    );
    assert_eq!(SCROLL_TO_LOWER_FN, 0x6f0b_6490);
    assert_eq!(SCROLL_TO_UPPER_FN, 0x6f0b_64b0);
}

// ─────────────────────────
// T2：C-SB2-3 token 语义（V3/V6）
// ─────────────────────────

#[test]
fn t2_slot3_token_semantics_v3_v6() {
    let mut ta = TextAreaState::new();
    ta.scrollbar.upper = 4.0; // ctor 1.0 → 放宽便于步进观察（SetPosition 钳 [lower,upper]）
    ta.scrollbar.pos = 1.0;
    ta.log.clear();
    // V3 inc：SetPosition(+step, notify=1)＝+1.0＋武装（G3/G8–G10/G12）。
    assert_eq!(
        ta.scrollbar_slot3(BTN_TOKEN_INC),
        ScrollBarSlot3Outcome::StepInc
    );
    assert_eq!(ta.scrollbar.pos.to_bits(), 2.0f32.to_bits());
    assert!(ta.scrollbar.armed, "武装 [+0x20c]=1（G15）");
    assert_eq!(
        ta.scrollbar.repeat_accum.to_bits(),
        0.0f32.to_bits(),
        "武装累计清零（G16）"
    );
    assert_eq!(
        ta.log.len(),
        2,
        "notify=1 ⇒ SB-SETPOSITION＋0x40100064 重填两条审计（FUN_6f0ab060→FUN_6f0b6000）"
    );
    // V3 dec：−step＋武装（G1/G11/G13）。
    assert_eq!(
        ta.scrollbar_slot3(BTN_TOKEN_DEC),
        ScrollBarSlot3Outcome::StepDec
    );
    assert_eq!(ta.scrollbar.pos.to_bits(), 1.0f32.to_bits());
    assert!(ta.scrollbar.armed);
    // 释放 0x40110066：撤武装（G14/G28/G29）——tick(0.0) 恒不过门，位不步进。
    assert_eq!(
        ta.scrollbar_slot3(BTN_TOKEN_RELEASE),
        ScrollBarSlot3Outcome::ReleaseNotify
    );
    assert!(!ta.scrollbar.armed);
    assert_eq!(ta.scrollbar.pos.to_bits(), 1.0f32.to_bits());
    // 事件号 0：WheelForward（G4/G5）——转发归 runtime 通道，模型零状态副作用。
    assert_eq!(ta.scrollbar_slot3(0), ScrollBarSlot3Outcome::WheelForward);
    assert_eq!(ta.scrollbar.pos.to_bits(), 1.0f32.to_bits());
    // default：拇指拖拽尾跳（G7）。
    assert_eq!(
        ta.scrollbar_slot3(0xdead_c0de),
        ScrollBarSlot3Outcome::ThumbDrag
    );
}

// ─────────────────────────
// T3：C-SB2-4 自动重复（V4）
// ─────────────────────────

#[test]
fn t3_auto_repeat_v4() {
    let mut ta = TextAreaState::new();
    ta.scrollbar.upper = 10.0;
    ta.scrollbar.pos = 0.0;
    ta.log.clear();
    // 未武装：泵零效果（G17 早退）。
    assert!(!ta.scrollbar_repeat_pump(1.0, true, true));
    assert_eq!(ta.scrollbar.pos.to_bits(), 0.0f32.to_bits());
    // 单击 inc：一步＋武装（V3/V6——单击恰一步）。
    ta.scrollbar_slot3(BTN_TOKEN_INC);
    assert_eq!(ta.scrollbar.pos.to_bits(), 1.0f32.to_bits());
    // 0.06s：acc=0.06 ≤ 0.125 门限早退（G19/G20）。
    assert!(!ta.scrollbar_repeat_pump(0.06, true, true));
    assert_eq!(ta.scrollbar.pos.to_bits(), 1.0f32.to_bits());
    // 累计 0.13 > 0.125：步进（方向＝钮 A 域A bit2 仍按住 → +step，G22–G27）、余数留存。
    assert!(ta.scrollbar_repeat_pump(0.07, true, true));
    assert_eq!(ta.scrollbar.pos.to_bits(), 2.0f32.to_bits());
    assert!(
        (ta.scrollbar.repeat_accum - 0.005).abs() < 1e-6,
        "acc−=门限余数留存（G21）：got {}",
        ta.scrollbar.repeat_accum
    );
    // 方向翻转（inc 释放 → 域A bit2 假 → −step，G25/G26 对称支）。
    assert!(ta.scrollbar_repeat_pump(0.13, true, false));
    assert_eq!(ta.scrollbar.pos.to_bits(), 1.0f32.to_bits());
    // 基座门假：泵零效果（G30——slot11 基座 FUN_6f0a3680 门）。
    assert!(!ta.scrollbar_repeat_pump(1.0, false, true));
    // 撤武装（释放通知）：tick(0.0) 不过门不步进＋armed=0；其后泵恒零效果。
    ta.scrollbar_slot3(BTN_TOKEN_RELEASE);
    assert!(!ta.scrollbar.armed);
    assert_eq!(ta.scrollbar.pos.to_bits(), 1.0f32.to_bits());
    assert!(!ta.scrollbar_repeat_pump(5.0, true, true));
}

// ─────────────────────────
// T4：C-SB2-5 滚轮臂与键盘臂（V5）——键盘臂＝纯转录面验收；屏 11 静态不可达已由
// 增补七事实㉒㉓定谳（MENU-EV13 R170；焦点恒达 ChatEditBox，转录面保留不接线，
// MENU-ORDER-W R172 落注）。
// ─────────────────────────

#[test]
fn t4_wheel_and_keyboard_arms_v5() {
    // 滚轮：delta<0 → −step 下滚一行；delta≥0（含 0）→ +step 上滚（H6/H7；
    // FUN_6f0b6430/6460＝SetPosition(∓step,1)，H8–H15）。
    let mut ta = TextAreaState::new();
    ta.scrollbar.upper = 4.0;
    ta.scrollbar.pos = 2.0;
    ta.log.clear();
    ta.wheel_scroll(-120);
    assert_eq!(ta.scrollbar.pos.to_bits(), 1.0f32.to_bits(), "delta<0 下滚");
    ta.wheel_scroll(120);
    assert_eq!(ta.scrollbar.pos.to_bits(), 2.0f32.to_bits(), "delta>0 上滚");
    ta.wheel_scroll(0);
    assert_eq!(
        ta.scrollbar.pos.to_bits(),
        3.0f32.to_bits(),
        "delta==0 走 ≥0 臂（H7）"
    );
    assert!(!ta.log.is_empty(), "notify=1 审计在档");
    // 键盘臂（H27–H35）：↑/↓ 一行、Home=上限、End=下限、PgUp/PgDn=±行框数、
    // 0x206/0x208/0x209 与跳表外＝ret 0。
    let mut ta = TextAreaState::new();
    ta.scrollbar.upper = 10.0;
    ta.scrollbar.lower = 0.0;
    ta.scrollbar.pos = 5.0;
    ta.row_frame_count = 3;
    ta.log.clear();
    assert!(ta.keyboard_scroll(0x205), "↑ 臂命中");
    assert_eq!(ta.scrollbar.pos.to_bits(), 6.0f32.to_bits());
    assert!(ta.keyboard_scroll(0x207), "↓ 臂命中");
    assert_eq!(ta.scrollbar.pos.to_bits(), 5.0f32.to_bits());
    assert!(ta.keyboard_scroll(0x20a), "Home 臂命中");
    assert_eq!(
        ta.scrollbar.pos.to_bits(),
        10.0f32.to_bits(),
        "Home＝位取上限（顶/最旧，H29）"
    );
    assert!(ta.keyboard_scroll(0x20b), "End 臂命中");
    assert_eq!(
        ta.scrollbar.pos.to_bits(),
        0.0f32.to_bits(),
        "End＝位取下限（底/最新，H30）"
    );
    assert!(ta.keyboard_scroll(0x20c), "PgUp 臂命中");
    assert_eq!(
        ta.scrollbar.pos.to_bits(),
        3.0f32.to_bits(),
        "PgUp＝位+行框数（H31）"
    );
    assert!(ta.keyboard_scroll(0x20d), "PgDn 臂命中");
    assert_eq!(
        ta.scrollbar.pos.to_bits(),
        0.0f32.to_bits(),
        "PgDn＝位−行框数（钳 [0,10] 落下限，H32）"
    );
    for key in [0x206u32, 0x208, 0x209, 0x204, 0x300] {
        assert!(!ta.keyboard_scroll(key), "键 {key:#x} 跳表未命中＝ret 0");
        assert_eq!(ta.scrollbar.pos.to_bits(), 0.0f32.to_bits(), "no-op 位不变");
    }
}

// ─────────────────────────
// T5：㉑ ctor 终态（step_size 三站）
// ─────────────────────────

#[test]
fn t5_ctor_terminal_state_step_size() {
    let sb = ScrollBarState::new();
    assert_eq!(sb.axis, 1, "axis=1 垂直（I9 站 0x6f0b582c）");
    assert_eq!(
        sb.step_size.to_bits(),
        CHAT_SCROLL_STEP_SIZE.to_bits(),
        "step=1.0f 直写站 0x6f0b58ae（I16）⇒ 一步一行"
    );
    assert_eq!(
        CHAT_SCROLL_STEP_WRITE_SITE, 0x6f0b_58ae,
        "step 直写站与 SetPosition(1.0,1)（写 +0x1f4）站两分（④勘误候选落定）"
    );
    assert_eq!(
        sb.repeat_threshold.to_bits(),
        SB_CTOR_REPEAT_THRESHOLD.to_bits(),
        "门限 0.125f（B5 位型 0x3e000000）"
    );
    assert_eq!(SB_CTOR_REPEAT_THRESHOLD.to_bits(), 0x3e00_0000);
    assert_eq!(sb.repeat_accum.to_bits(), 0.0f32.to_bits(), "B4");
    assert!(!sb.armed, "B6");
    assert_eq!(sb.lower.to_bits(), 0.0f32.to_bits(), "I13");
    assert_eq!(sb.upper.to_bits(), 1.0f32.to_bits(), "I14");
    assert_eq!(sb.pos.to_bits(), 1.0f32.to_bits(), "I15 SetPosition(1.0,1)");
    assert!(!sb.visible, "I20 构造即隐藏");
    assert_eq!(
        sb.width_factor.to_bits(),
        0x3cf5_c28f,
        "I12 宽因子 ctor 0.03（模板施加前）"
    );
    // CSlider ctor 缺省 step（I4 位型 0x3c23d70a；apply[11] bit2 经 xorps 0x80000000
    // abs 写入〔D23/D24〕）。
    assert_eq!(SLIDER_CTOR_STEP_SIZE.to_bits(), 0x3c23_d70a);
}

// ─────────────────────────
// T6：V7 真语料发射布点（GameChatroom.fdf 真档）
// ─────────────────────────

struct Corpus {
    tree: FrameTree,
    fdf_sha: String,
}

fn load_corpus() -> Option<Corpus> {
    use war3::fdf::cframe::def_node_from_tree;
    use war3::font::misc_ui::{MiscUiConfig, MISCUI_PATH};
    use war3::loader::installroot::open_install_root_default;

    let root_dir = repo_root().join(CORPUS_REL);
    if !root_dir.is_dir() {
        return None;
    }
    let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = PathBuf::from(opened.root.base());
    let mut read_mpq = |name: &str| -> Vec<u8> {
        let OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        } = chain
            .open_file(name.as_bytes(), 0, &gamedir)
            .expect("open_file")
        else {
            panic!("missing archive file {name}");
        };
        let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
        let mut buf = vec![0u8; size];
        let mut done = 0;
        while done < size {
            let n = chain
                .read_file_rec(fid, done as u64, &mut buf[done..])
                .unwrap();
            assert!(n > 0);
            done += n;
        }
        buf
    };
    let dll_bytes = std::fs::read(gamedir.join("Game.dll")).expect("read Game.dll");
    assert_eq!(
        hex(&sha256(&dll_bytes)),
        GAME_DLL_SHA256,
        "Game.dll 基准身份"
    );
    let game_dll = PeImage::parse(&dll_bytes).expect("parse Game.dll");
    let dfa = Dfa::from_pe(&game_dll).expect("dfa");
    let faces = ValueFaces::from_pe(&game_dll).expect("faces");
    let toc = String::from_utf8_lossy(&read_mpq("UI\\FrameDef\\FrameDef.toc")).into_owned();
    let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
    for extra in [
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
    ] {
        paths.push(extra.to_string());
    }
    let defs = Definitions::load(paths, |p: &str| Ok::<Vec<u8>, std::io::Error>(read_mpq(p)))
        .expect("Definitions::load");
    let _misc_ui = MiscUiConfig::from_miscdata(&read_mpq(MISCUI_PATH));
    let fdf_sha = hex(&sha256(&read_mpq("UI\\FrameDef\\Glue\\GameChatroom.fdf")));
    let compiler = defs.compiler().expect("Definitions::compiler");
    let tree = compiler
        .build("GameChatroom", &dfa, &faces)
        .expect("build GameChatroom");
    let _ = def_node_from_tree(&tree, tree.root()); // 展开路径健全性（不建帧）
    Some(Corpus { tree, fdf_sha })
}

#[test]
fn t6_real_corpus_button_placement_v7() {
    let Some(c) = load_corpus() else {
        eprintln!("SKIP t6: 语料根缺席 ({CORPUS_REL})");
        return;
    };
    assert_eq!(c.fdf_sha, FDF_CHATROOM_SHA256, "GameChatroom.fdf 身份");
    let scale = war3::fdf::layout::UiScale::uniform(UI_SCALE);

    // (a) 短历史：ctor 隐藏 ⇒ 零发射（布点只在可见路径）。
    let mut ta = TextAreaState::new();
    ta.apply_def(&war3::glue::textarea::TextAreaDef {
        scrollbar_name: Some("ChatScrollBar".to_owned()),
        scrollbar_subframe: Some(war3::glue::textarea::ScrollBarSubDef {
            width: Some(0.0165),
        }),
        line_height: Some(0.01),
        line_gap: Some(0.0015),
        inset: Some(0.0),
        max_lines: Some(128),
    });
    let emit =
        war3::menuflow::lan::chat_area::emit_chat_scrollbar_parts(&ta, &c.tree, TA_PX, scale);
    assert!(!emit.visible, "短历史隐藏");
    assert!(emit.list.quads.is_empty(), "隐藏＝子件零发射");
    assert!(emit.buttons.is_empty());

    // (b) 溢出显示：12 行 → `+0x20c` 显示 ⇒ 背景 9＋两钮 2＋滑块 1＝12 quad。
    // 段闭包＝按 `\n` 硬切的最小断行替身（断行引擎本体归字体域单源——本测只驱动
    // 行解析门序与 ring 行数）。
    for i in 1..=12 {
        ta.append(&format!("msg {i}"));
    }
    ta.frame_update(
        Some([-0.5475, 0.014375, -0.453125, 0.47625]),
        &mut |cache, _| {
            cache
                .split('\n')
                .map(|row| war3::glue::textarea::RowSegment {
                    bytes: row.to_owned(),
                    lead: None,
                })
                .collect()
        },
    );
    assert!(ta.scrollbar.visible, "溢出起步显示");
    let emit =
        war3::menuflow::lan::chat_area::emit_chat_scrollbar_parts(&ta, &c.tree, TA_PX, scale);
    assert!(emit.visible);
    assert_eq!(
        emit.list.quads.len(),
        12,
        "背景 9＋滑块 1＋dec/inc 2（发射序＝背板→拇指→inc→dec，增补七事实㉔）"
    );
    // 布点矩形（UI y-up）：垂直 inc＝顶带、dec＝底带（V1；x=宿主中心 0.468±0.0075）。
    // 列表序＝发射序 inc→dec（增补七事实㉔ 创建序拇指→inc→dec；R167 dec→inc 勘正）。
    let want_dec_ui = [-0.547_5_f32, 0.460_5, -0.532_5, 0.475_5];
    let want_inc_ui = [-0.468_125_f32, 0.460_5, -0.453_125, 0.475_5];
    assert_eq!(emit.buttons.len(), 2, "布点两钮");
    assert_eq!(emit.buttons[0].0, ScrollBarPartKind::IncButton, "先 inc");
    for i in 0..4 {
        assert!(
            (emit.buttons[0].1[i] - want_inc_ui[i]).abs() < 1e-9,
            "inc UI 矩形轴 {i}：{:?}",
            emit.buttons[0].1
        );
    }
    assert_eq!(emit.buttons[1].0, ScrollBarPartKind::DecButton, "后 dec");
    for i in 0..4 {
        assert!(
            (emit.buttons[1].1[i] - want_dec_ui[i]).abs() < 1e-9,
            "dec UI 矩形轴 {i}：{:?}",
            emit.buttons[1].1
        );
    }
    // 定位纯核同值复算（单源对合）。
    let s = emit.scroll_rect_ui.expect("矩形可求值");
    assert_eq!(
        button_anchor_rect_ui(s, true, ScrollBarPartKind::DecButton, 0.015, 0.015),
        Some(want_dec_ui)
    );
    assert_eq!(
        button_anchor_rect_ui(s, true, ScrollBarPartKind::IncButton, 0.015, 0.015),
        Some(want_inc_ui)
    );
    // px 面（y-down）：inc 顶带 [460.5, 453.125, 475.5, 468.125]、dec 底带
    // [460.5, 532.5, 475.5, 547.5]；宿主 [459.75, 453.125, 476.25, 547.5] 内。
    let want_dec_px = [460.5_f32, 532.5, 475.5, 547.5];
    let want_inc_px = [460.5_f32, 453.125, 475.5, 468.125];
    // quad[9]=拇指（创建序首位先画，增补七事实㉔）；quad[10]=inc、quad[11]=dec 末件。
    let want_thumb = [463.0_f32, 537.5, 473.0, 547.5];
    assert_eq!(emit.list.quads[9].texture, 2, "quad[9]=拇指（Knob）");
    for i in 0..4 {
        assert!(
            (emit.list.quads[9].dst[i] - want_thumb[i]).abs() < 1e-3,
            "拇指 px 轴 {i}"
        );
    }
    assert_eq!(emit.list.quads[10].texture, 3, "quad[10]=inc（UpArrow）");
    for i in 0..4 {
        assert!(
            (emit.list.quads[10].dst[i] - want_inc_px[i]).abs() < 1e-3,
            "inc px 轴 {i}"
        );
    }
    assert_eq!(
        emit.list.quads[11].texture, 4,
        "quad[11]=dec（DownArrow 末件）"
    );
    for i in 0..4 {
        assert!(
            (emit.list.quads[11].dst[i] - want_dec_px[i]).abs() < 1e-3,
            "dec px 轴 {i}"
        );
    }
    // 纹理表：背板背景→边框→滑块→UpArrow→DownArrow（去重入表序＝发射序）。
    let tex: Vec<&str> = emit.list.textures.iter().map(String::as_str).collect();
    assert_eq!(
        tex,
        vec![
            "UI\\Widgets\\Glues\\GlueScreen-Scrollbar-BackdropBackground.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Scrollbar-BackdropBorder.blp",
            "UI\\Widgets\\Glues\\SinglePlayerSkirmish-ScrollBarKnob.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Scrollbar-UpArrow.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Scrollbar-DownArrow.blp",
        ],
        "纹理表五件（V7）"
    );
    // slot66 分工边界：值变化/滚动后两钮矩形不变（重算 emit 同值）；pos 在底（0）故
    // 走 inc 一步上移（dec 钳下限不动）。
    ta.scrollbar_slot3(BTN_TOKEN_INC);
    let emit2 =
        war3::menuflow::lan::chat_area::emit_chat_scrollbar_parts(&ta, &c.tree, TA_PX, scale);
    assert_eq!(emit2.buttons, emit.buttons, "滚动/值变化不触碰两钮（A10）");
    assert_ne!(
        emit2.thumb_rect_ui, emit.thumb_rect_ui,
        "拇指随值重排（FUN_6f0ab550）"
    );
}
