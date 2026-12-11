//! E-0315 契约 C5 光标面收口验收套件（M-CARET-W，2026-12-05）。
//!
//! 用户回执「创建游戏输入框的竖线超出输入框高度、且不闪」的定因与验收：原版 `CEditBox`
//! 光标＝内建 `CTextFrame` `+0x258` 以主文字同字体画的 `'|'` 字形帧（E-0334 事实①②），
//! 槽 11 `FUN_6f0afbe0` 每满 0.5 s 翻转一次显隐（E-0108d raw＋基线字节门）。
//!
//! - T1：`Game.dll` 哈希＋闪烁链字节门（ctor 周期/累加/使能三写站、槽 11/15、`FUN_6f0b0260`）。
//! - T2：闪烁状态机定向向量（焦点进入/离开、点击重启、周期边界、双减钳 0）。
//! - T3：闪烁状态机对伪码独立参考模型的随机对拍（LCG 确定性）。
//! - T4：光标帧几何——六求值器 px 域解＝UI 域解；前缀宽＝真测单行宽；裁切；隐藏态。
//! - T5：真语料三屏（8/11/3）叠层：光标帧矩形落在编辑框矩形内、高＝一行行高（旧实心矩形
//!   高 32px＝「超出」读数）；焦点/闪烁隐相不出光标。
//! - T6（`fontraster` 门内）：真字体 `'|'` 字形出字——光标左沿＝正文前缀行尾、格＝正文格。

mod common;

use std::path::Path;

use common::sha256;
use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{AnchorBinding, LayoutRect, SlotQuadEval, ANCHOR_SLOT_COUNT};
use war3::fdf::tree::{Definitions, FrameTree, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::screenmgr::GlueMgr;
use war3::glue::widgets::{
    EditBoxState, EDITBOX_CARET_BLINK_PERIOD_SECS, EDITBOX_PREFIX_MEASURE_FLAGS,
    EDITBOX_TEXT_FONT_FLAGS, EDITBOX_TEXT_FONT_HEIGHT_UI,
};
use war3::menuflow::lan::{LanChatroomState, LanJoinState};
use war3::menuflow::options_widgets::OptionsWidgetsState;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::prefs::RuntimePreferences;
use war3::render::frameui::{
    caret_frame_rect_px, editbox_caret_quads, editbox_cursor_color, layout_px_rects_with_widgets,
    text_single_line_width_px, DrawQuad, EditBoxCaretOverlay, GlyphEmitSlot, GlyphProvider,
    WidgetRenderOverlay,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const UI_SCALE: f32 = 1000.0;
/// `[c0, c1, c2, c3]`＝各轴低侧/左/高侧/右（800×600 宿主）。
fn host_rect() -> LayoutRect {
    LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-3
}

fn load_fdf_corpus() -> Option<(Dfa, ValueFaces, TreeCompiler)> {
    let dll_path = Path::new(CORPUS).join("Game.dll");
    let mpq_path = Path::new(CORPUS).join("war3.mpq");
    if !dll_path.is_file() || !mpq_path.is_file() {
        return None;
    }
    let game = std::fs::read(&dll_path).ok()?;
    assert_eq!(hex(&sha256(&game)), GAME_DLL_SHA256);
    let pe = PeImage::parse(&game).expect("Game.dll PE");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&mpq_path).expect("war3.mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc");
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .expect("TOC UTF-8")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("FDF defs");
    let compiler = defs.compiler().expect("FDF compiler");
    Some((dfa, faces, compiler))
}

fn build_screen(
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
    screen_index: u8,
) -> (FrameArena, FrameTree, FrameId) {
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    let name = war3::glue::builders::builder(screen_index as usize)
        .map(|b| b.frame_def)
        .unwrap();
    let tree = compiler.build(name, dfa, faces).expect("build screen tree");
    let node = def_node_from_tree(&tree, tree.root());
    let root = mgr
        .build_screen(screen_index, Some(&node))
        .expect("build_screen");
    mgr.set_screen(screen_index, 0).expect("set_screen");
    (mgr.arena, tree, FrameId(root))
}

fn rect_of(arena: &FrameArena, rects: &[(FrameId, [f32; 4])], name: &str) -> Option<[f32; 4]> {
    rects
        .iter()
        .rev()
        .find(|(fid, _)| arena.body(*fid).fdf_name.as_deref() == Some(name))
        .map(|(_, r)| *r)
}

// ─────────────────────────
// T1 字节门
// ─────────────────────────

#[test]
fn t1_game_dll_blink_chain_byte_gates() {
    let dll_path = Path::new(CORPUS).join("Game.dll");
    if !dll_path.is_file() {
        println!("SKIP t1: corpus missing");
        return;
    }
    let raw = std::fs::read(&dll_path).expect("read Game.dll");
    assert_eq!(hex(&sha256(&raw)), GAME_DLL_SHA256);
    let pe = PeImage::parse(&raw).expect("parse Game.dll");
    let gates: [(u32, &str, &[u8]); 19] = [
        // ctor FUN_6f0ae290：[this+0x240]=0x3f000000（周期 0.5f）／[+0x244]=0／[+0x248]=0
        (
            0x6f0a_e3a4,
            "ctor period",
            &[0xC7, 0x86, 0x40, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3F],
        ),
        (
            0x6f0a_e3ae,
            "ctor acc",
            &[0xC7, 0x86, 0x44, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        ),
        (
            0x6f0a_e3b8,
            "ctor enable",
            &[0xC7, 0x86, 0x48, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        ),
        // 槽 11 FUN_6f0afbe0：入口；基 FUN_6f0a3680 返 0 → 直接返回（不在更新面不推进）
        (
            0x6f0a_fbe0,
            "slot11 entry",
            &[
                0x55, 0x8B, 0xEC, 0xF3, 0x0F, 0x10, 0x45, 0x0C, 0x56, 0xFF, 0x75, 0x10, 0x8B, 0xF1,
                0x83, 0xEC,
            ],
        ),
        (
            0x6f0a_fc01,
            "slot11 base gate",
            &[
                0xE8, 0x7A, 0x3A, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0x05, 0x5E, 0x5D, 0xC2, 0x0C, 0x00,
            ],
        ),
        // 使能门 cmp [esi+0x248],0 → je；累加 [+0x244] += dt；comiss 周期,累加
        (
            0x6f0a_fc0f,
            "slot11 enable gate",
            &[
                0x83, 0xBE, 0x48, 0x02, 0x00, 0x00, 0x00, 0x74, 0x64, 0xF3, 0x0F, 0x10, 0x86, 0x44,
                0x02, 0x00, 0x00,
            ],
        ),
        (
            0x6f0a_fc20,
            "slot11 acc+dt",
            &[
                0xF3, 0x0F, 0x58, 0x45, 0x08, 0xF3, 0x0F, 0x10, 0x8E, 0x40, 0x02, 0x00, 0x00, 0x0F,
                0x2F, 0xC8,
            ],
        ),
        (
            0x6f0a_fc30,
            "slot11 store/ja",
            &[0xF3, 0x0F, 0x11, 0x86, 0x44, 0x02, 0x00, 0x00, 0x77, 0x42],
        ),
        // 累加回写→减周期→再比较→jb 直去翻转／否则钳 0→取光标帧 [esi+0x258]→test [ecx+0xb0],3
        (
            0x6f0a_fc3a,
            "slot11 sub/clamp/caret",
            &[
                0xF3, 0x0F, 0x5C, 0xC1, 0x0F, 0x2F, 0xC1, 0xF3, 0x0F, 0x11, 0x86, 0x44, 0x02, 0x00,
                0x00, 0x72, 0x0A, 0xC7, 0x86, 0x44, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B,
                0x8E, 0x58, 0x02, 0x00, 0x00, 0xF6, 0x81, 0xB0, 0x00, 0x00, 0x00, 0x03,
            ],
        ),
        // 可见（&3==0）→ vt+0xd0 隐并返 1；隐藏（jne）→ vt+0xd4 显并返 1
        (
            0x6f0a_fc62,
            "slot11 hide",
            &[
                0x8B, 0x01, 0x75, 0x10, 0xFF, 0x90, 0xD0, 0x00, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00,
                0x00, 0x5E, 0x5D, 0xC2, 0x0C, 0x00,
            ],
        ),
        (
            0x6f0a_fc76,
            "slot11 show",
            &[
                0xFF, 0x90, 0xD4, 0x00, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5E, 0x5D, 0xC2,
                0x0C, 0x00,
            ],
        ),
        // 槽 15 FUN_6f0afac0：取光标帧 [edi+0x258] → vt+0xd4 显
        (
            0x6f0a_fac0,
            "slot15 entry",
            &[
                0x55, 0x8B, 0xEC, 0x56, 0x8B, 0x75, 0x08, 0x57, 0x56, 0x8B, 0xF9, 0xE8, 0x20, 0xF3,
                0x00, 0x00,
            ],
        ),
        (
            0x6f0a_fad0,
            "slot15 caret show",
            &[
                0x8B, 0x8F, 0x58, 0x02, 0x00, 0x00, 0x8B, 0x46, 0x24, 0x89, 0x87, 0xFC, 0x01, 0x00,
                0x00, 0xC7, 0x87, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x01, 0xFF,
                0x90, 0xD4, 0x00, 0x00, 0x00,
            ],
        ),
        // 槽 15 尾：[+0x244]=0；comiss 周期,0 → seta → [+0x248]
        (
            0x6f0a_faf1,
            "slot15 acc/enable",
            &[
                0xF3, 0x0F, 0x10, 0x8F, 0x40, 0x02, 0x00, 0x00, 0x33, 0xC0, 0x0F, 0x57, 0xC0, 0xC7,
                0x87, 0x44, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0F, 0x2F, 0xC8, 0x0F, 0x97,
                0xC0, 0x89, 0x87,
            ],
        ),
        // 焦点 FUN_6f0b0260(on)：域 A 置 0x20 → (vt+0x20)(1) → 光标帧 vt+0xd4 显
        (
            0x6f0b_0260,
            "focus entry",
            &[
                0x55, 0x8B, 0xEC, 0x83, 0x7D, 0x08, 0x00, 0x56, 0x8B, 0xF1, 0x74, 0x46, 0x6A, 0x20,
                0xE8, 0x5D, 0xE0, 0x00, 0x00,
            ],
        ),
        (
            0x6f0b_0273,
            "focus slot8+caret show",
            &[
                0x8B, 0x06, 0x8B, 0xCE, 0x6A, 0x01, 0xFF, 0x50, 0x20, 0x8B, 0x8E, 0x58, 0x02, 0x00,
                0x00, 0x8B, 0x01, 0xFF, 0x90, 0xD4, 0x00, 0x00, 0x00,
            ],
        ),
        // 焦点尾(on)：[+0x244]=0；seta → [+0x248]
        (
            0x6f0b_028a,
            "focus acc/enable",
            &[
                0xF3, 0x0F, 0x10, 0x8E, 0x40, 0x02, 0x00, 0x00, 0x33, 0xC0, 0x0F, 0x57, 0xC0, 0xC7,
                0x86, 0x44, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0F, 0x2F, 0xC8, 0x0F, 0x97,
                0xC0, 0x89, 0x86, 0x48, 0x02, 0x00, 0x00,
            ],
        ),
        // 失焦尾(off)：清域 A 位 2／0x20 → 光标帧 vt+0xd0 隐 → [+0x248]=0
        (
            0x6f0b_02b2,
            "blur flags",
            &[
                0x6A, 0x02, 0xE8, 0x37, 0xF0, 0x00, 0x00, 0x6A, 0x20, 0x8B, 0xCE, 0xE8, 0x2E, 0xF0,
                0x00, 0x00,
            ],
        ),
        (
            0x6f0b_02c2,
            "blur caret hide",
            &[
                0x8B, 0x8E, 0x58, 0x02, 0x00, 0x00, 0x8B, 0x01, 0xFF, 0x90, 0xD0, 0x00, 0x00, 0x00,
                0xC7, 0x86, 0x48, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            ],
        ),
    ];
    for (va, what, want) in gates {
        let rva = pe
            .va_to_rva(va)
            .unwrap_or_else(|| panic!("{what} VA {va:#x} below image base"));
        let got = pe
            .read(rva, want.len())
            .unwrap_or_else(|| panic!("{what} RVA {rva:#x} unmapped"));
        assert_eq!(hex(got), hex(want), "{what} @ {va:#x}");
    }
    assert_eq!(EDITBOX_CARET_BLINK_PERIOD_SECS.to_bits(), 0x3f00_0000);
    assert_eq!(EDITBOX_CARET_BLINK_PERIOD_SECS, 0.5);
}

// ─────────────────────────
// T2 定向向量
// ─────────────────────────

#[test]
fn t2_blink_state_machine_vectors() {
    let mut eb = EditBoxState::default();
    // ctor 终态：光标隐藏、累加 0、使能 0；未使能时 tick 不动。
    assert!(!eb.caret_visible && !eb.blink_enabled && !eb.focused);
    assert!(eb.blink_acc.to_bits() == 0);
    assert!(!eb.tick(1.0));
    assert!(!eb.caret_visible && eb.blink_acc.to_bits() == 0);

    // 焦点进入 FUN_6f0b0260(1)：光标立显、累加清零、使能＝周期>0。
    eb.set_focused(true);
    assert!(eb.focused && eb.caret_visible && eb.blink_enabled);
    assert!(eb.blink_acc.to_bits() == 0);

    // 槽 11：累加未满周期不翻转。
    assert!(!eb.tick(0.25));
    assert!(eb.caret_visible && eb.blink_acc == 0.25);
    // 恰满周期（周期 <= 累加）翻转一次；累加＝累加−周期＝0。
    assert!(eb.tick(0.25));
    assert!(!eb.caret_visible && eb.blink_acc.to_bits() == 0);
    assert!(eb.tick(0.5));
    assert!(eb.caret_visible && eb.blink_acc.to_bits() == 0);

    // 大步长 1.2 s：减一次周期仍满 → 钳 0；只翻转一次（不连翻）。
    assert!(eb.tick(1.2));
    assert!(!eb.caret_visible && eb.blink_acc.to_bits() == 0);
    // 步长 0.9 s：减一次周期后 0.4 < 周期 → 累加留 0.4。
    assert!(eb.tick(0.9));
    assert!(eb.caret_visible);
    assert!((eb.blink_acc - 0.4).abs() < 1e-6, "{}", eb.blink_acc);
    assert!(!eb.tick(0.09));
    assert!(eb.caret_visible);

    // 抬起点击槽 15：光标立显、相位归零、使能＝周期>0；此后 0.3 s 未满周期不翻转。
    eb.caret_visible = false;
    eb.blink_acc = 0.47;
    eb.caret_click();
    assert!(eb.caret_visible && eb.blink_acc.to_bits() == 0 && eb.blink_enabled);
    assert!(!eb.tick(0.3));
    assert!(eb.caret_visible && (eb.blink_acc - 0.3).abs() < 1e-6);

    // 失焦 FUN_6f0b0260(0)：光标隐、使能清零、累加器不动；此后 tick 不动。
    let acc_before = eb.blink_acc;
    eb.set_focused(false);
    assert!(!eb.focused && !eb.caret_visible && !eb.blink_enabled);
    assert_eq!(eb.blink_acc, acc_before);
    assert!(!eb.tick(10.0));
    assert!(!eb.caret_visible && eb.blink_acc == acc_before);
}

// ─────────────────────────
// T3 伪码参考模型随机对拍
// ─────────────────────────

/// 槽 11 `FUN_6f0afbe0` / 槽 15 `FUN_6f0afac0` / `FUN_6f0b0260` 的伪码直译参考模型
/// （字段＝原版偏移；与产品 `EditBoxState` 分立实现）。
#[derive(Default, Clone, Copy)]
struct Raw {
    acc: f32,        // +0x244
    enable: u32,     // +0x248
    hidden: u32,     // 光标帧 +0xb0 & 3
    focus_flag: u32, // 域 A 0x20
}
const PERIOD: f32 = f32::from_bits(0x3f00_0000);

impl Raw {
    fn slot_11(&mut self, dt: f32) {
        if self.enable != 0 {
            let sum = self.acc + dt;
            self.acc = sum;
            if PERIOD <= sum {
                self.acc = sum - PERIOD;
                if PERIOD <= self.acc {
                    self.acc = 0.0;
                }
                if self.hidden == 0 {
                    self.hidden = 2; // vt+0xd0 隐
                } else {
                    self.hidden = 0; // vt+0xd4 显
                }
            }
        }
    }
    fn slot_15(&mut self) {
        self.hidden = 0;
        self.acc = 0.0;
        self.enable = (0.0 < PERIOD) as u32;
    }
    fn focus(&mut self, on: bool) {
        if on {
            self.focus_flag |= 0x20;
            self.hidden = 0;
            self.acc = 0.0;
            self.enable = (0.0 < PERIOD) as u32;
        } else {
            self.focus_flag &= !0x22;
            self.hidden = 2;
            self.enable = 0;
        }
    }
}

#[test]
fn t3_blink_state_machine_matches_pseudocode_model_random() {
    // ctor 终态：累加/使能/焦点旗标全 0，光标帧 `+0x258` 隐藏（E-0334 事实②：ctor 后
    // `+0xb0` 位 1 置）。
    let mut raw = Raw {
        hidden: 2,
        ..Raw::default()
    };
    let mut eb = EditBoxState::default();
    // 确定性 LCG（`std::num::Wrapping` 乘加）。
    let mut seed: u32 = 0x5eed_0315;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        seed
    };
    let mut toggles = 0usize;
    for step in 0..20_000 {
        let (acc_before, vis_before) = (eb.blink_acc, eb.caret_visible);
        let op = next() % 4;
        match op {
            0 => {
                let dt = (next() % 2001) as f32 / 1000.0; // 0.000..=2.000
                let toggled = eb.tick(dt);
                raw.slot_11(dt);
                assert_eq!(toggled, vis_before != eb.caret_visible, "step {step}");
                assert_eq!(
                    toggled,
                    eb.blink_enabled && acc_before + dt >= PERIOD,
                    "step {step}"
                );
                toggles += usize::from(toggled);
            }
            1 => {
                eb.caret_click();
                raw.slot_15();
            }
            2 => {
                eb.set_focused(true);
                raw.focus(true);
            }
            _ => {
                eb.set_focused(false);
                raw.focus(false);
            }
        }
        assert_eq!(eb.blink_acc.to_bits(), raw.acc.to_bits(), "step {step} acc");
        assert_eq!(eb.blink_enabled, raw.enable != 0, "step {step} enable");
        assert_eq!(!eb.caret_visible, raw.hidden != 0, "step {step} visible");
        assert_eq!(eb.focused, raw.focus_flag & 0x20 != 0, "step {step} focus");
    }
    assert!(toggles > 1000, "随机序列应覆盖到大量翻转：{toggles}");
}

// ─────────────────────────
// T4 几何（假字体）
// ─────────────────────────

/// 定宽假字体：`|` 步进 2px/位图宽 1px，其余步进 6px/位图宽 5px；位图高＝字号。
/// UV 域按 GLYPHBITMAPDATA 四域语义给（`[+0x48,+0x4c,+0x50,+0x54]`＝`v1,u0,v0,u1`）。
#[derive(Debug, Clone, Copy)]
struct FixedFont;
impl GlyphProvider for FixedFont {
    fn advance(&self, _size: u16, ch: char) -> Option<f32> {
        Some(if ch == '|' { 2.0 } else { 6.0 })
    }
    fn glyph_quads(&self, _text: &str, _size: u16, _base_rect: [f32; 4]) -> Vec<DrawQuad> {
        Vec::new()
    }
    fn glyph_emit_slot(&self, size: u16, ch: char) -> Option<GlyphEmitSlot> {
        let w = if ch == '|' { 1.0 } else { 5.0 };
        let h = size as f32;
        Some(GlyphEmitSlot {
            uv_domains: [h / 64.0, 0.0, 0.0, w / 64.0],
            texture: 7,
            dst: [0.0, -h, w, 0.0],
        })
    }
}

#[test]
fn t4_caret_frame_geometry_from_six_evaluators() {
    let font = FixedFont;
    let container = [100.0, 200.0, 500.0, 240.0];
    // 前缀宽＝单行不折行真测宽（"ab" → 2×6）。
    assert_eq!(text_single_line_width_px("ab", 12, 0, 0.0, &font), 12.0);
    assert_eq!(text_single_line_width_px("|", 12, 0, 0.0, &font), 2.0);

    // 光标帧：左＝容器左＋前缀宽；纵向以容器中线（220）居中，高＝行高 12。
    let rect = caret_frame_rect_px(container, 12.0, 2.0, 12.0).expect("可解");
    assert_eq!(rect, [112.0, 214.0, 114.0, 226.0]);
    // 非对称容器：中线＝(上沿+下沿)/2，与容器高无关。
    let rect2 = caret_frame_rect_px([100.0, 201.0, 500.0, 240.0], 0.0, 2.0, 12.0).expect("可解");
    assert_eq!(rect2, [100.0, 214.5, 102.0, 226.5]);

    // 等价性：`caret_frame_rect_px` 以 scale=1、像素偏移/尺寸求解；与「相对矩形同在
    // 输出域、偏移与尺寸因子取 UI 单位、scale=像素/UI」同解（引擎契约：`anchor_x/y`
    // 只对偏移乘 scale，`extent` 只对因子乘 scale）。
    for scale in [600.0f32, 1000.0, 1350.0, 1800.0] {
        let ui = |px: f32| px / scale; // 像素 → UI 相对单位
        let mut slots = [const { None }; ANCHOR_SLOT_COUNT];
        slots[3] = Some(AnchorBinding {
            anchor: 3,
            offset: [ui(12.0), 0.0],
            relative: Some(LayoutRect {
                c: [200.0, 100.0, 240.0, 500.0],
            }),
        });
        let solved = SlotQuadEval {
            slots,
            width_factor: Some(ui(2.0)),
            height_factor: Some(ui(12.0)),
            scale,
        }
        .solve()
        .expect("UI 域可解");
        let px = [solved.c[1], solved.c[0], solved.c[3], solved.c[2]];
        let want = [112.0, 214.0, 114.0, 226.0];
        for (a, b) in px.iter().zip(want) {
            assert!(approx(*a, b), "scale={scale}: {px:?} vs {want:?}");
        }
    }
    // 零尺寸帧（edge_synth 的 s==0 支）不可解。
    assert!(caret_frame_rect_px(container, 12.0, 0.0, 12.0).is_none());
    assert!(caret_frame_rect_px(container, 12.0, 2.0, 0.0).is_none());
}

#[test]
fn t4_caret_quads_follow_prefix_end_and_clip_to_container() {
    let font = FixedFont;
    let mk = |prefix: &str, container: [f32; 4]| EditBoxCaretOverlay {
        prefix: prefix.to_string(),
        container_px: container,
        font_height_ui: EDITBOX_TEXT_FONT_HEIGHT_UI,
        color: [1.0; 4],
    };
    // 光标帧可见位：隐藏 → None。
    assert!(EditBoxCaretOverlay::new(false, "", [0.0; 4], 0.012, [1.0; 4]).is_none());
    assert!(EditBoxCaretOverlay::new(true, "", [0.0; 4], 0.012, [1.0; 4]).is_some());

    // 空前缀：光标贴容器左沿；一个字形 quad，格＝行高（12px），落在容器中线居中。
    let q = editbox_caret_quads(&mk("", [100.0, 200.0, 500.0, 240.0]), UI_SCALE, 1.0, &font);
    assert_eq!(q.len(), 1);
    assert_eq!(q[0].texture, 7);
    assert_eq!(q[0].dst, [100.0, 214.0, 101.0, 226.0]);
    assert_eq!(q[0].uv, [0.0, 0.0, 1.0 / 64.0, 12.0 / 64.0]);
    assert_eq!(q[0].color, [1.0; 4]);

    // 前缀 "ab"：左沿＝容器左＋12。
    let q = editbox_caret_quads(
        &mk("ab", [100.0, 200.0, 500.0, 240.0]),
        UI_SCALE,
        1.0,
        &font,
    );
    assert_eq!(q.len(), 1);
    assert_eq!(q[0].dst, [112.0, 214.0, 113.0, 226.0]);

    // 旗标：前缀测宽取槽 66 的 0xC000（禁色＋禁行断 ⇒ 色码按字面 `|` 计宽）。
    assert_eq!(EDITBOX_PREFIX_MEASURE_FLAGS, 0x3000);
    assert_eq!(EDITBOX_TEXT_FONT_FLAGS, 0x3008);
    let literal =
        text_single_line_width_px("|cFF0000AB", 12, EDITBOX_PREFIX_MEASURE_FLAGS, 0.0, &font);
    assert_eq!(literal, 2.0 + 9.0 * 6.0, "旗标 0x3000：10 字全按字面计宽");
    let coded = text_single_line_width_px("|cFF0000AB", 12, 0, 0.0, &font);
    assert_eq!(
        coded, 0.0,
        "旗标 0：`|c`＋8 位十六进制整串是色码，零字形（E-0334 向量 0/0/10）"
    );

    // 裁切：光标字形跨容器右沿 → quad 取交、UV 按比例收缩；全在容器外 → 无 quad。
    let q = editbox_caret_quads(
        &mk("ab", [100.0, 200.0, 112.5, 240.0]),
        UI_SCALE,
        1.0,
        &font,
    );
    assert_eq!(q.len(), 1);
    assert_eq!(q[0].dst, [112.0, 214.0, 112.5, 226.0]);
    assert_eq!(q[0].uv, [0.0, 0.0, 0.5 / 64.0, 12.0 / 64.0]);
    let q = editbox_caret_quads(
        &mk("ab", [100.0, 200.0, 112.0, 240.0]),
        UI_SCALE,
        1.0,
        &font,
    );
    assert!(q.is_empty());
}

// ─────────────────────────
// T5 真语料叠层
// ─────────────────────────

/// 「不超出输入框」＋光标帧几何四条（容器中线居中／高＝一行行高／前缀宽推进／容器＝
/// `UpdateTextInset` 内缩）。旧实心矩形读数（任务记录）：屏 8 为 1.5×32px、上下各只缩 4px。
fn assert_caret_geometry(
    caret: &EditBoxCaretOverlay,
    eb: &EditBoxState,
    editbox: [f32; 4],
    frame_name: &str,
    ui_scale: f32,
) -> f32 {
    // 菜单 Y 缩放＝1.0（`menuflow::MENU_Y_SCALE`，crate 内常量；本面同值直给）。
    let px_h = war3::font::metrics::pixel_height_e0236(caret.font_height_ui * ui_scale, 1.0) as f32;
    let line_h = war3::font::markup_line_height(px_h, 1.0);
    let font = FixedFont;
    let prefix_w = text_single_line_width_px(
        &caret.prefix,
        px_h as u16,
        EDITBOX_PREFIX_MEASURE_FLAGS,
        0.0,
        &font,
    );
    let bar = text_single_line_width_px("|", px_h as u16, EDITBOX_PREFIX_MEASURE_FLAGS, 0.0, &font);
    let rect = caret_frame_rect_px(caret.container_px, prefix_w, bar, line_h)
        .unwrap_or_else(|| panic!("{frame_name} 光标帧可解"));
    let mid = (caret.container_px[1] + caret.container_px[3]) * 0.5;
    assert_eq!(
        rect,
        [
            caret.container_px[0] + prefix_w,
            mid - line_h * 0.5,
            caret.container_px[0] + prefix_w + bar,
            mid + line_h * 0.5,
        ],
        "{frame_name} 光标帧"
    );
    // 光标帧四沿全部落在编辑框矩形内。
    assert!(
        rect[0] >= editbox[0] && rect[2] <= editbox[2],
        "{frame_name} 横向 {rect:?} ⊄ {editbox:?}"
    );
    assert!(
        rect[1] >= editbox[1] && rect[3] <= editbox[3],
        "{frame_name} 纵向 {rect:?} ⊄ {editbox:?}"
    );
    // 光标高＝一行行高（字体度量），不足编辑框高之半。
    assert_eq!(rect[3] - rect[1], line_h);
    assert!(
        line_h < (editbox[3] - editbox[1]) * 0.5,
        "{frame_name}: 行高 {line_h} 应不足编辑框高之半"
    );
    // 容器＝`UpdateTextInset` 两站（边框宽＋文字偏移内缩）。
    let want = eb.container_rect_px(editbox, ui_scale);
    for (g, w) in caret.container_px.iter().zip(want) {
        assert!(
            approx(*g, w),
            "{frame_name} 容器 {:?} ≠ {want:?}",
            caret.container_px
        );
    }
    line_h
}

#[test]
fn t5_real_corpus_overlays_lan_join_and_chatroom() {
    let Some((dfa, faces, compiler)) = load_fdf_corpus() else {
        println!("SKIP t5: corpus missing");
        return;
    };
    for ui_scale in [1000.0f32, 1350.0] {
        let host = LayoutRect {
            c: [
                0.0,
                0.0,
                600.0 * ui_scale / 1000.0,
                800.0 * ui_scale / 1000.0,
            ],
        };
        // 屏 8 PlayerNameEditBox。
        let (arena, tree, root) = build_screen(&compiler, &dfa, &faces, 8);
        let mut lj = LanJoinState::default();
        for ch in "Thrall".chars() {
            assert!(lj.handle_char(ch));
        }
        let base = WidgetRenderOverlay::adaptive(None);
        let rects = layout_px_rects_with_widgets(&arena, &tree, root, host, ui_scale, &base);
        let eb_rect = rect_of(&arena, &rects, "PlayerNameEditBox").expect("PlayerNameEditBox 可见");
        let ov = lj.build_render_overlay(&arena, &tree, root, host, ui_scale);
        let caret = ov.editbox_caret.as_ref().expect("聚焦 ⇒ 光标帧可见");
        assert_eq!(caret.prefix, "Thrall");
        // 旧锚核实（2026-12-08 MENU-FONT-W，E-0334 增补 MENU-EV9 §A / E2.chain_600_stdroot）：
        // `LocalMultiplayerJoin` 继承 `StandardFrameTemplate`（`FrameFont "MasterFont", 0.015`）
        // ⇒ `PlayerNameEditBox` 走屏根继承链分支 2 句柄量化回算高（替代旧缺省档 0.012 / 12px；
        // Y=600 为 `0x3c75c290` / 15px，Y=810 为 20px）。
        let viewport_y = host.c[2] - host.c[0];
        let (want_px, want_h_ui) =
            war3::font::screen_root_chain::screen_root_quantized_height_ui(0.015, viewport_y);
        assert_eq!(caret.font_height_ui.to_bits(), want_h_ui.to_bits());
        assert_eq!(caret.color, [1.0; 4], "FDF EditCursorColor 1.0 1.0 1.0");
        let line_h = assert_caret_geometry(
            caret,
            &lj.player_name,
            eb_rect,
            "PlayerNameEditBox",
            ui_scale,
        );
        if ui_scale == 1000.0 {
            // 编辑框矩形与容器回归锚（0.009 边框内缩＝9px）；行高 15px（MENU-EV9 分支 2）对旧实心矩形 32px。
            for (g, w) in eb_rect.iter().zip([26.25, 88.0, 396.25, 128.0]) {
                assert!(approx(*g, w), "PlayerNameEditBox {eb_rect:?}");
            }
            for (g, w) in caret.container_px.iter().zip([35.25, 97.0, 387.25, 119.0]) {
                assert!(approx(*g, w), "容器 {:?}", caret.container_px);
            }
            assert_eq!(want_px, 15);
            assert_eq!(caret.font_height_ui.to_bits(), 0x3c75_c290);
            assert_eq!(line_h, 15.0);
        }

        // 闪烁隐相（槽 11）→ 无光标；再翻回 → 有。
        assert!(lj.player_name.tick(EDITBOX_CARET_BLINK_PERIOD_SECS));
        let ov = lj.build_render_overlay(&arena, &tree, root, host, ui_scale);
        assert!(ov.editbox_caret.is_none(), "闪烁隐相不出光标");
        assert!(lj.player_name.tick(EDITBOX_CARET_BLINK_PERIOD_SECS));
        let ov = lj.build_render_overlay(&arena, &tree, root, host, ui_scale);
        assert!(ov.editbox_caret.is_some());

        // 失焦（点击编辑框外）→ 无光标；泵不推进。
        let _ = lj.handle_mouse_press(
            &arena,
            &tree,
            root,
            host,
            ui_scale,
            eb_rect[2] - 1.0,
            eb_rect[3] + 200.0,
        );
        assert!(
            !lj.player_name.focused
                && !lj.player_name.caret_visible
                && !lj.player_name.blink_enabled
        );
        let ov = lj.build_render_overlay(&arena, &tree, root, host, ui_scale);
        assert!(ov.editbox_caret.is_none());
        assert!(!lj.player_name.tick(10.0));
        // 点回编辑框 → 聚焦、光标立显、相位归零（按下槽 14 → FUN_6f0b0260(1)）。
        assert!(lj.handle_mouse_press(
            &arena,
            &tree,
            root,
            host,
            ui_scale,
            eb_rect[0] + 5.0,
            (eb_rect[1] + eb_rect[3]) * 0.5,
        ));
        let eb = &lj.player_name;
        assert!(eb.focused && eb.caret_visible && eb.blink_enabled && eb.blink_acc.to_bits() == 0);

        // 屏 11 ChatEditBox。
        let (arena, tree, root) = build_screen(&compiler, &dfa, &faces, 11);
        let mut chat = LanChatroomState::default();
        for ch in "gl hf".chars() {
            assert!(chat.handle_char(ch));
        }
        let rects = layout_px_rects_with_widgets(&arena, &tree, root, host, ui_scale, &base);
        let eb_rect = rect_of(&arena, &rects, "ChatEditBox").expect("ChatEditBox 可见");
        let ov = chat.build_render_overlay(&arena, &tree, root, host, ui_scale);
        let caret = ov.editbox_caret.as_ref().expect("聊天框聚焦 ⇒ 光标帧可见");
        assert_eq!(caret.prefix, "gl hf");
        assert_caret_geometry(caret, &chat.chat_input, eb_rect, "ChatEditBox", ui_scale);
    }
}

/// 选项屏语料（`menu_options_widgets_e0315` 同法：安装根 MPQ 链 → `OptionsMenu` 树）。
fn load_options_screen_corpus() -> Option<(FrameArena, FrameTree, FrameId)> {
    use war3::loader::installroot::open_install_root_default;
    use war3::mpq::chain::{ArchiveChain, OpenedFile};

    let root_dir = Path::new(CORPUS);
    if !root_dir.is_dir() {
        return None;
    }
    let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = Path::new(opened.root.base());
    let mut read_mpq = |name: &str| -> Vec<u8> {
        let OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        } = chain
            .open_file(name.as_bytes(), 0, gamedir)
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
    let game_dll_bytes = std::fs::read(gamedir.join("Game.dll")).expect("read Game.dll");
    assert_eq!(hex(&sha256(&game_dll_bytes)), GAME_DLL_SHA256);
    let game_dll = PeImage::parse(&game_dll_bytes).expect("parse Game.dll");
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
    let defs = Definitions::load(paths, |p| Ok::<Vec<u8>, std::io::Error>(read_mpq(&p)))
        .expect("Definitions::load");
    let compiler = defs.compiler().expect("Definitions::compiler");
    let tree = compiler
        .build("OptionsMenu", &dfa, &faces)
        .expect("build OptionsMenu");
    let dnode = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&dnode);
    arena.register_child_name("OptionsMenu", root);
    Some((arena, tree, root))
}

#[test]
fn t5_real_corpus_overlay_options_port_editbox() {
    let Some((mut arena, tree, root)) = load_options_screen_corpus() else {
        println!("SKIP t5 options: corpus missing");
        return;
    };
    let resolve = |k: &str| k.to_string();
    let mut prefs = RuntimePreferences::new();
    let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve, None);
    let host = host_rect();
    // 未聚焦 → 无光标（三面板逐一验证）。
    for tab in 0..3 {
        ow.sync_panel_visibility(&mut arena, tab);
        let ov = ow.build_render_overlay(&arena, &tree, root, host, UI_SCALE);
        assert!(ov.editbox_caret.is_none(), "tab {tab} 未聚焦不出光标");
    }
    // GameplayPanel（tab 0）的 GamePortEditBox：点击获焦 → 光标帧可见、落在编辑框矩形内。
    ow.sync_panel_visibility(&mut arena, 0);
    let probe = ow.build_render_overlay(&arena, &tree, root, host, UI_SCALE);
    let rects = layout_px_rects_with_widgets(&arena, &tree, root, host, UI_SCALE, &probe);
    let fid = arena
        .find_child("GamePortEditBox")
        .expect("GamePortEditBox");
    let eb_rect = rect_of(&arena, &rects, "GamePortEditBox").expect("GamePortEditBox 可见");
    let eb_expect = ow.editboxes.get(&fid).expect("端口框状态").2.clone();
    ow.handle_mouse_press(
        &arena,
        &tree,
        root,
        host,
        UI_SCALE,
        (eb_rect[0] + eb_rect[2]) * 0.5,
        (eb_rect[1] + eb_rect[3]) * 0.5,
        0.0,
    )
    .expect("编辑框命中应消费点击");
    let ov = ow.build_render_overlay(&arena, &tree, root, host, UI_SCALE);
    let caret = ov.editbox_caret.as_ref().expect("端口框聚焦 ⇒ 光标帧可见");
    assert_eq!(caret.prefix, eb_expect.text);
    assert_caret_geometry(caret, &eb_expect, eb_rect, "GamePortEditBox", UI_SCALE);
    // ESC 失焦（槽 21 → FUN_6f0b0260(0)）→ 无光标。
    assert!(ow.handle_edit_key(0x200).is_some());
    let ov = ow.build_render_overlay(&arena, &tree, root, host, UI_SCALE);
    assert!(ov.editbox_caret.is_none());
}

/// 光标色：节点无 `EditCursorColor`＝ctor 白；语料 `PlayerNameEditBox` 声明 `1.0 1.0 1.0`。
#[test]
fn t5_cursor_color_default_and_corpus() {
    assert_eq!(editbox_cursor_color(None), [1.0; 4]);
    let Some((dfa, faces, compiler)) = load_fdf_corpus() else {
        println!("SKIP t5 color: corpus missing");
        return;
    };
    let (_arena, tree, _root) = build_screen(&compiler, &dfa, &faces, 8);
    let node = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some("PlayerNameEditBox"))
        .expect("PlayerNameEditBox 节点");
    assert_eq!(editbox_cursor_color(Some(node)), [1.0; 4]);
}

// ─────────────────────────
// T6 真字体出字（fontraster 门内）
// ─────────────────────────

#[cfg(feature = "fontraster")]
mod gated {
    use super::*;
    use std::cell::RefCell;

    use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::render::frameui::{text_markup_quads_e0224_anchored, MarkupVAlign};
    use war3::render::AtlasGlyphProvider;

    /// (MPQ 内路径, 字节数, sha256)——`menu_text_emission_e0315` 同锚。
    type FontRow = (&'static str, usize, &'static str);
    const FRIZQT: FontRow = (
        "Fonts\\FRIZQT__.TTF",
        62_316,
        "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c",
    );
    const DFST: FontRow = (
        "Fonts\\dfst-m3u.ttf",
        6_221_576,
        "da03874db48b05256fe961f56783f388bd37617eaf1791981fcfb3bbcd73aafb",
    );

    fn provider() -> Option<AtlasGlyphProvider<'static>> {
        let path = Path::new(CORPUS).join("war3.mpq");
        if !path.exists() {
            eprintln!("skip-with-reason: corpus missing: {}", path.display());
            return None;
        }
        let crypt = CryptTable::new();
        let mut arch = Archive::open(&path).expect("war3.mpq open");
        let mut read = |(inner, len, sha): FontRow| -> Vec<u8> {
            let data = arch
                .read_file(&crypt, inner.as_bytes())
                .unwrap_or_else(|e| panic!("read {inner}: {e:?}"));
            assert_eq!(data.len(), len, "{inner} 字节数锚");
            assert_eq!(hex(&sha256(&data)), sha, "{inner} sha256 锚");
            data
        };
        let frizqt = read(FRIZQT);
        let dfst = read(DFST);
        let lib = Box::leak(Box::new(FreetypeLibrary::init().expect("FT init")));
        let cache = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(frizqt).expect("frizqt face"),
        ))));
        let cjk = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(dfst).expect("dfst face"),
        ))));
        let atlas = Box::leak(Box::new(RefCell::new(GlyphAtlas::new(512))));
        Some(
            AtlasGlyphProvider::new(cache, atlas, 0)
                .with_cjk_cache(cjk)
                .with_font_file(FRIZQT.0),
        )
    }

    /// 真字体：屏 8 光标 `'|'` 恰一个字形 quad；左沿＝正文 "Thrall" 的行尾；
    /// 格（上下沿）＝正文行格；全部落在编辑框矩形内。
    #[test]
    fn t6_real_font_caret_sits_at_prefix_end_in_text_cell() {
        let Some(p) = provider() else {
            return;
        };
        let Some((dfa, faces, compiler)) = load_fdf_corpus() else {
            panic!("字体在而语料缺席");
        };
        let host = host_rect();
        let (arena, tree, root) = build_screen(&compiler, &dfa, &faces, 8);
        let mut lj = LanJoinState::default();
        for ch in "Thrall".chars() {
            assert!(lj.handle_char(ch));
        }
        let ov = lj.build_render_overlay(&arena, &tree, root, host, UI_SCALE);
        let caret = ov.editbox_caret.as_ref().expect("光标帧可见");
        let quads = editbox_caret_quads(caret, UI_SCALE, 1.0, &p);
        assert_eq!(quads.len(), 1, "'|' 恰一 quad");
        let bar = &quads[0];

        // 正文按产品同式发射（`runtime::editbox_text_emit_args` 同参）：行高、容器、旗标 0x3008。
        // 旧锚核实（2026-12-08 MENU-FONT-W，E-0334 增补 MENU-EV9 §A / E2.chain_600_stdroot）：
        // 屏 8 `LocalMultiplayerJoin` 继承 `StandardFrameTemplate` ⇒ 字号走分支 2 量化高 `0x3c75c290` / 15px（替代旧 12px）。
        let px_h = f32::from(war3::font::metrics::pixel_height_e0236(
            caret.font_height_ui * UI_SCALE,
            1.0,
        ));
        assert_eq!(caret.font_height_ui.to_bits(), 0x3c75_c290);
        assert_eq!(px_h, 15.0);
        let text = text_markup_quads_e0224_anchored(
            &lj.player_name.text,
            px_h as u16,
            EDITBOX_TEXT_FONT_FLAGS,
            war3::font::MarkupAlign::Left,
            MarkupVAlign::Middle,
            caret.container_px[2] - caret.container_px[0],
            [1.0; 4],
            caret.container_px,
            px_h,
            1.0,
            0.0,
            &p,
        );
        assert_eq!(text.len(), "Thrall".len());
        // 前缀推进源独立复算：逐字 advance 经非斜体截断（`glyph_advance_e0224`，间距 0）累加
        // 得正文各字笔位；每字位图左沿＝笔位＋该字左承载（槽 dst[0]）。
        let mut pen = caret.container_px[0];
        let mut expect_left = Vec::new();
        for c in lj.player_name.text.chars() {
            let bearing = p.glyph_emit_slot(px_h as u16, c).expect("字形槽").dst[0];
            expect_left.push(pen + bearing);
            pen += (p.advance(px_h as u16, c).unwrap_or(0.0) as i32) as f32;
        }
        for (i, (q, want)) in text.iter().zip(&expect_left).enumerate() {
            assert!(
                approx(q.dst[0], *want),
                "第 {i} 字 {:?} vs 笔位 {want}",
                q.dst
            );
        }
        let run_end = pen; // 正文行尾笔位
                           // 槽 66 测宽＝同一推进源：前缀单行宽＝行尾笔位−容器左沿。
        let prefix_w = text_single_line_width_px(
            &caret.prefix,
            px_h as u16,
            EDITBOX_PREFIX_MEASURE_FLAGS,
            0.0,
            &p,
        );
        assert!(
            approx(caret.container_px[0] + prefix_w, run_end),
            "{prefix_w}"
        );
        // 光标帧左沿＝正文行尾笔位；`|` 位图＝帧左沿＋`|` 左承载（字形在自身格内落笔，
        // 与原版「文字帧 `'|'` 按字体度量出字」同构）。
        let bar_slot = p.glyph_emit_slot(px_h as u16, '|').expect("'|' 字形槽");
        let frame =
            caret_frame_rect_px(caret.container_px, prefix_w, bar.dst[2] - bar.dst[0], px_h)
                .expect("可解");
        assert!(approx(frame[0], run_end), "{frame:?} vs {run_end}");
        assert!(
            approx(bar.dst[0], frame[0] + bar_slot.dst[0]),
            "{:?}",
            bar.dst
        );
        // 光标帧格＝容器中线±行高/2；`|` 位图落在格内。
        let mid = (caret.container_px[1] + caret.container_px[3]) * 0.5;
        assert!(approx(frame[1], mid - px_h * 0.5) && approx(frame[3], mid + px_h * 0.5));
        assert!(
            bar.dst[1] >= frame[1] - 1.0 && bar.dst[3] <= frame[3] + 1.0,
            "{:?} ⊄ {frame:?}",
            bar.dst
        );
        assert!(
            bar.dst[3] - bar.dst[1] >= px_h * 0.5,
            "{:?} 竖条应占行格大半",
            bar.dst
        );
        // 与正文同格：正文各字位图纵向落在同一行格内。
        for q in &text {
            assert!(
                q.dst[1] >= frame[1] - 1.0 && q.dst[3] <= frame[3] + 1.0,
                "{:?} ⊄ {frame:?}",
                q.dst
            );
        }
        // 整体落在编辑框矩形内（替代旧 1.5×32px 实心矩形）。
        let base = WidgetRenderOverlay::adaptive(None);
        let rects = layout_px_rects_with_widgets(&arena, &tree, root, host, UI_SCALE, &base);
        let eb = rect_of(&arena, &rects, "PlayerNameEditBox").unwrap();
        assert!(
            bar.dst[0] >= eb[0]
                && bar.dst[2] <= eb[2]
                && bar.dst[1] >= eb[1]
                && bar.dst[3] <= eb[3]
        );
        assert!(
            bar.dst[3] - bar.dst[1] < (eb[3] - eb[1]) * 0.75,
            "{:?}",
            bar.dst
        );
        assert_eq!(bar.color, [1.0; 4], "光标帧主色白");
    }
}
