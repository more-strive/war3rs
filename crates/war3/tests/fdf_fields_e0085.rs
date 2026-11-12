//! E-0085+E-0100 证据检查：FDF 值→帧对象字段写面（fdf::fields）× 契约常量 ×
//! APPLY 拷贝集对齐（未决⑧收口）× 冻结档字节锚。
//!
//! 期望值全部取自已登记证据，转录错位即红、不跳过：
//! - `evidence/summaries/e0085-value-semantics.txt`（E-0085：§四 152 行 setter
//!   分类表 mask 标记列逐体、事实④三套位掩码面与值域、串 setter 三态、
//!   FUN_6f051310 RCASSIGN 本体语义）
//! - `evidence/summaries/e0100-value-tail.txt`（E-0100 事实②：FUN_6f7712e0
//!   CRT float→int64 转换体——0x433 魔数、向零取整、NaN/溢出走 FUN_6f77147d；
//!   ARGB 包式字节=C 强转截断语义）
//! - `crates/war3/src/framedef.rs`（E-0065 静态面：FACTORIES[33] 含 ifd_size、
//!   APPLY[33] 施加拷贝集——未决⑧「位掩码对象↔拷贝集对齐」的写码侧核查面）
//!
//! 对齐口径（E-0085 未决⑧收口）：每条 mask setter 行 → 归属型 ifd_size 边界核查 +
//! 旗标字/值槽 ∈ 该型 APPLY `plain_copies` 核查；差集**如实转录断言**（四元组续槽
//! =块拷贝假设域、intern 句柄=引用采纳面、SCROLL 旗标字=真例外——不硬掰）。

mod common;

use common::sha256;
use std::collections::BTreeSet;
use std::path::Path;
use war3::fdf::dfa::Dfa;
use war3::fdf::fields::{
    color_argb_dword, float_to_byte_crt, float_to_i64_crt, mask_face, mask_setter,
    str_setter_apply, FieldError, FieldStore, HandleCell, MaskSetter, RcPool, SetterKind,
    StrSetterMode, CRT_MAGIC_PACK_VA, FLOAT_FALLBACK_VA, FLOAT_TO_I64_VA, MASK_FACES, MASK_SETTERS,
    RC_ASSIGN_VA,
};
use war3::fdf::value::{parse_color, ColorValue};
use war3::fdf::Value;
use war3::framedef::{factory, APPLY};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn load_game_pe() -> PeImage<'static> {
    let data: &'static [u8] = Box::leak(
        std::fs::read(Path::new(GAME_DLL))
            .unwrap_or_else(|e| panic!("读不到 {GAME_DLL}: {e}"))
            .into_boxed_slice(),
    );
    assert_eq!(hex(&sha256(data)), GAME_DLL_SHA256, "Game.dll sha256 基线");
    PeImage::parse(data).expect("Game.dll PE 解析失败")
}

fn va_bytes(pe: &PeImage<'static>, va: u32, len: usize) -> &'static [u8] {
    let rva = pe
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 不可达"));
    pe.read(rva, len)
        .unwrap_or_else(|| panic!("VA {va:#x} 读失败"))
}

// ---------------------------------------------------------------------------
// 一、三套位掩码面与 152 行表 mask 标记列转录核对。
// ---------------------------------------------------------------------------

#[test]
fn mask_faces_and_setters_transcribed() {
    // 三套主面（E-0085 事实④原文钉值）。
    let backdrop = mask_face("Backdrop").expect("Backdrop 面");
    assert_eq!((backdrop.type_name, backdrop.flag_off), ("FRAME", 0x50));
    assert_eq!(backdrop.mask_bits, &[1, 2, 4, 8]);

    let text = mask_face("TextFrame").expect("TextFrame 面");
    assert_eq!((text.type_name, text.flag_off), ("TEXT", 0x190));
    assert_eq!(
        text.mask_bits,
        &[1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x100],
        "TextFrame 面九位掩码（事实④）"
    );

    let edit = mask_face("EditBox").expect("EditBox 面");
    assert_eq!((edit.type_name, edit.flag_off), ("EDITBOX", 0x190));
    assert_eq!(
        edit.mask_bits,
        &[1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80],
        "EditBox 同掩码复用（0x100 未现于 EditBox 行集）"
    );

    // 其余小对象面（事实④列举 + 152 行表 mask 列归并的 +0x190/+0x194 自有旗标字）。
    for (name, type_name, flag_off) in [
        ("Message", "MESSAGE", 0x104),
        ("Highlight", "HIGHLIGHT", 0x104),
        ("BackdropSize", "BACKDROP", 0x110),
        ("BackdropFiles", "BACKDROP", 0x114),
        ("ScrollBar", "SCROLL", 0x114),
        ("StatusBar", "STATUSBAR", 0x11c),
        ("Slider", "SLIDER", 0x1ac),
        ("TextArea", "TEXTAREA", 0x1b0),
        ("ListBox", "LISTBOX", 0x1b8),
        ("ChatDisplay", "CHATDISPLAY", 0x1b8),
        ("Menu", "MENU", 0x190),
        ("PopupMenu", "POPUPMENU", 0x190),
        ("ListBoxItem", "LISTBOXITEM", 0x21c),
        ("ListButton", "LISTBUTTON", 0x194),
    ] {
        let f = mask_face(name).unwrap_or_else(|| panic!("缺面 {name}"));
        assert_eq!(
            (f.type_name, f.flag_off),
            (type_name, flag_off),
            "面 {name} 归属/旗标偏移"
        );
    }
    assert_eq!(MASK_FACES.len(), 17, "面数（三主面 + 14 小对象面）");

    // setter 表形状：58 体、VA 严格升序唯一、家族计数（E-0085 §四家族计数：
    // MASK_SET1×34/MASK_SET2×6/MASK_SET4×11/STRSET_FLAG×5 + 面相关 INTERN×2）。
    assert_eq!(MASK_SETTERS.len(), 58, "mask 标记列行数");
    let mut count1 = 0;
    let mut count2 = 0;
    let mut count4 = 0;
    let mut count_flag = 0;
    let mut count_intern = 0;
    for w in MASK_SETTERS.windows(2) {
        assert!(w[0].va < w[1].va, "setter VA 需严格升序: {w:?}");
    }
    for s in MASK_SETTERS {
        match s.kind {
            SetterKind::MaskSet1 => count1 += 1,
            SetterKind::MaskSet2 => count2 += 1,
            SetterKind::MaskSet4 => count4 += 1,
            SetterKind::StrSetFlag => count_flag += 1,
            SetterKind::Intern => count_intern += 1,
        }
        // 一致性：面存在、位 ∈ 面位集（INTERN 无位体除外）、值槽数=家族元数。
        let face = mask_face(s.face).unwrap_or_else(|| panic!("{} 面缺失", s.face));
        if s.bit != 0 {
            assert!(
                face.mask_bits.contains(&s.bit),
                "{:#x} 位 {:#x} 不在面 {} 位集",
                s.va,
                s.bit,
                s.face
            );
        }
        let arity = match s.kind {
            SetterKind::MaskSet1 => 1,
            SetterKind::MaskSet2 => 2,
            SetterKind::MaskSet4 => 4,
            SetterKind::StrSetFlag | SetterKind::Intern => s.value_offs.len(),
        };
        assert_eq!(
            s.value_offs.len(),
            arity,
            "{:#x} 值槽数与家族元数不符",
            s.va
        );
        assert!(
            s.value_offs.windows(2).all(|w| w[0] < w[1]),
            "{:#x} 值槽需升序",
            s.va
        );
    }
    assert_eq!(
        (count1, count2, count4, count_flag, count_intern),
        (34, 6, 11, 5, 2)
    );

    // 逐体抽查（152 行表原文转录锚）。
    let spot = |va: u32| mask_setter(va).unwrap_or_else(|| panic!("缺 setter {va:#x}"));
    let s = spot(0x6f07_5cb0);
    assert_eq!(
        (s.kind, s.face, s.bit, s.value_offs),
        (SetterKind::StrSetFlag, "Backdrop", 4, &[0x8cu32, 0x94][..]),
        "FrameFont 三参存储 +0x8c/+0x94"
    );
    let s = spot(0x6f08_20e0);
    assert_eq!(
        (s.kind, s.face, s.bit, s.value_offs),
        (SetterKind::Intern, "TextFrame", 0, &[0x1e8][..]),
        "Text intern → +0x1e8（TextFrameHandlers.cpp:0x25a）"
    );
    let s = spot(0x6f08_5430);
    assert_eq!(
        (s.kind, s.face, s.bit, s.bit_conditional, s.value_offs),
        (SetterKind::Intern, "EditBox", 0x10, true, &[0x194][..]),
        "EditText intern → +0x194，param!=0 时 |=0x10"
    );
    let s = spot(0x6f08_d580);
    assert_eq!(
        (s.face, s.bit, s.value_offs),
        ("ListButton", 1, &[0x190][..]),
        "ListButtonBorderSize：+0x194|=1；+0x190=param（倒置面）"
    );
    let s = spot(0x6f08_c0f0);
    assert_eq!(
        (s.face, s.bit, s.value_offs),
        ("Menu", 3, &[0x1b8][..]),
        "MENU 组合位 |=3"
    );
    // 三套主面值域抽查（事实④值域描述）。
    let text_quad_starts: Vec<u32> = war3::fdf::fields::mask_setters_of("TextFrame")
        .filter(|s| s.kind == SetterKind::MaskSet4)
        .map(|s| s.value_offs[0])
        .collect();
    assert_eq!(
        text_quad_starts,
        &[0x198, 0x1b8, 0x1a8, 0x1c8],
        "TextFrame 四组颜色四元组起点（注册序）"
    );
}

// ---------------------------------------------------------------------------
// 二、RCString 句柄族三态模型（FUN_6f051310 本体 + 守卫直赋/先清后赋/赋值+位）。
// ---------------------------------------------------------------------------

#[test]
fn rcstring_three_state_model() {
    // 本体：释旧→查/建计数节点（+0x4 递增）→挂新。
    let mut pool = RcPool::default();
    let mut cell = HandleCell::default();
    pool.rc_assign(&mut cell, 7);
    assert_eq!((cell.cur, pool.count(7)), (7, 1), "挂新 + 计数 1");
    let mut cell2 = HandleCell::default();
    pool.rc_assign(&mut cell2, 7);
    assert_eq!(pool.count(7), 2, "第二槽共享 → 计数 2");
    pool.rc_assign(&mut cell, 9);
    assert_eq!(
        (cell.cur, pool.count(7), pool.count(9)),
        (9, 1, 1),
        "换新：旧 7 释（2→1）、新 9 建（1）"
    );
    pool.rc_assign(&mut cell2, 0);
    assert_eq!(
        (cell2.cur, pool.count(7), pool.node_count()),
        (0, 0, 1),
        "清句柄：7 归零撤节点（仅 9 在池）"
    );

    // 三态一：守卫直赋（空串守卫→不落新值）。
    let mut pool = RcPool::default();
    let mut cell = HandleCell::default();
    assert!(!str_setter_apply(
        &mut pool,
        &mut cell,
        StrSetterMode::GuardedAssign,
        None,
        None
    ));
    assert_eq!(cell.cur, 0, "空串守卫：句柄不动");
    assert!(str_setter_apply(
        &mut pool,
        &mut cell,
        StrSetterMode::GuardedAssign,
        Some(3),
        None
    ));
    assert_eq!(cell.cur, 3);

    // 三态二：先清后赋（先清步无条件，空串仍先清）。
    let mut pool = RcPool::default();
    let mut seed = HandleCell::default();
    pool.rc_assign(&mut seed, 5); // 池内 5 计数=1
    let mut cell = HandleCell { cur: 5 };
    assert!(!str_setter_apply(
        &mut pool,
        &mut cell,
        StrSetterMode::ClearAssign,
        None,
        None
    ));
    assert_eq!(cell.cur, 0, "先清后赋：空串也先清旧句柄");
    assert_eq!(pool.count(5), 0, "先清步把 5 计数释尽撤节点");
    assert!(str_setter_apply(
        &mut pool,
        &mut cell,
        StrSetterMode::ClearAssign,
        Some(6),
        None
    ));
    assert_eq!(cell.cur, 6);
    assert_eq!(pool.count(6), 1);

    // 三态三：赋值+位旗标（旗标字 |= 位）。
    let mut pool = RcPool::default();
    let mut cell = HandleCell::default();
    let mut word = 0u32;
    assert!(str_setter_apply(
        &mut pool,
        &mut cell,
        StrSetterMode::AssignFlag,
        Some(2),
        Some((&mut word, 4))
    ));
    assert_eq!((cell.cur, word), (2, 4), "挂新 + 旗标 |=4");
}

// ---------------------------------------------------------------------------
// 三、float→byte 钳位性质（E-0100 事实②：向零取整 + C 强转截断 + NaN/溢出回退）。
// ---------------------------------------------------------------------------

#[test]
fn float_to_byte_crt_properties() {
    // 向零取整（cvtt 面与 trunc 一致）。
    assert_eq!(float_to_i64_crt(0.5), Some(0));
    assert_eq!(float_to_i64_crt(1.9), Some(1));
    assert_eq!(float_to_i64_crt(-0.5), Some(0), "-0.5 向零 → 0");
    assert_eq!(float_to_i64_crt(-1.9), Some(-1));
    assert_eq!(float_to_i64_crt(255.75), Some(255));

    // C 强转截断（低 8 位，非 saturate）。
    assert_eq!(float_to_byte_crt(255.0), Some(0xFF));
    assert_eq!(float_to_byte_crt(256.0), Some(0x00), "256 截断回绕");
    assert_eq!(float_to_byte_crt(300.0), Some(44), "300 & 0xFF = 0x2C");
    assert_eq!(
        float_to_byte_crt(511.5),
        Some(0xFF),
        "511 向零 → 511 → 0xFF"
    );
    assert_eq!(float_to_byte_crt(-1.0), Some(0xFF), "-1 → 0xFF（回绕）");
    assert_eq!(float_to_byte_crt(-256.0), Some(0x00));
    assert_eq!(float_to_byte_crt(0.0), Some(0));
    assert_eq!(float_to_byte_crt(-0.0), Some(0));

    // NaN/溢出 → 回退路径 FUN_6f77147d（返回值未取证 → None，不猜测）。
    assert_eq!(float_to_i64_crt(f32::NAN), None);
    assert_eq!(float_to_i64_crt(f32::INFINITY), None);
    assert_eq!(float_to_i64_crt(f32::NEG_INFINITY), None);
    assert_eq!(float_to_byte_crt(f32::NAN), None);
    assert_eq!(float_to_i64_crt(1e30), None, "超 int64 → 回退");
    assert_eq!(float_to_i64_crt(-1e30), None);

    // ±2^63 域边界（f32 恰可表示 ±2^63；正向上界即溢出）。
    assert_eq!(
        float_to_i64_crt(-9_223_372_036_854_775_808.0f32),
        Some(i64::MIN)
    );
    assert_eq!(float_to_i64_crt(9_223_372_036_854_775_808.0f32), None);
    assert_eq!(
        float_to_i64_crt(9_223_372_000_000_000_000.0f32),
        None,
        "≈9.223e18 上取整到 2^63 → 回退"
    );

    // 与 Rust saturating `as` 语义的可分辨性（防实现退化为 `as`）。
    let big: u8 = 300.0f32 as u8; // saturate → 255
    assert_eq!(big, 0xFF);
    assert_eq!(float_to_byte_crt(300.0), Some(44), "CRT 语义 ≠ saturate");
}

#[test]
fn color_argb_seam_with_grammar_layer() {
    // 文法层（E-0097）→ 写侧接缝：parse_color 补 A 缺省 1.0 → 钳位包式。
    let pe = load_game_pe();
    let dfa = Dfa::from_pe(&pe).expect("DFA 装载");
    let vals = [
        Value::Num("1.0".into()),
        Value::Num("0.5".into()),
        Value::Num("0".into()),
    ];
    let c = parse_color(&dfa, &vals).expect("三值颜色（A 缺省 1.0）");
    assert_eq!((c.a, c.g), (1.0, 0.5));
    // r=1.0→0x01、g=0.5→0x00（向零取整）、b=0、a=1.0→0x01。
    assert_eq!(color_argb_dword(&c), Some(0x0100_0001));
    let rgba: Vec<Value> = vals
        .into_iter()
        .chain([Value::Num("0.25".into())])
        .collect();
    let c4 = parse_color(&dfa, &rgba).expect("四值颜色");
    assert_eq!(color_argb_dword(&c4), Some(0x0100_0000), "a=0.25 向零 → 0");

    // 与 pack_argb（字节入参包式）恒等：分量经 float_to_byte_crt 后复包。
    let c = ColorValue {
        r: 0.9,
        g: 1.0,
        b: 0.0039,
        a: 1.0,
    };
    assert_eq!(
        color_argb_dword(&c),
        Some(war3::fdf::value::pack_argb(
            float_to_byte_crt(0.9).unwrap(),
            float_to_byte_crt(1.0).unwrap(),
            float_to_byte_crt(0.0039).unwrap(),
            float_to_byte_crt(1.0).unwrap(),
        ))
    );
    // NaN 分量 → 整体回退路径（不落字段）。
    let bad = ColorValue {
        r: f64::NAN,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    assert_eq!(color_argb_dword(&bad), None);
}

// ---------------------------------------------------------------------------
// 四、值→字段应用面（FieldStore 汇合 ①-④）。
// ---------------------------------------------------------------------------

#[test]
fn field_store_apply_surface() {
    let mut store = FieldStore::new();

    // MASK_SET1：FontHeight（0x6f082000）+0x190|=1、+0x194 落值。
    let font_height = mask_setter(0x6f08_2000).unwrap();
    store.apply_float_to_dword(font_height, 0.008).unwrap();
    assert_eq!(store.dword(0x190), 1, "TextFrame 旗标 |=1");
    assert_eq!(store.dword(0x194), 0, "0.008 向零 → 0");

    // MASK_SET4：FontColor（0x6f081fb0）+0x190|=2、四连槽直存。
    let font_color = mask_setter(0x6f08_1fb0).unwrap();
    store
        .apply_mask_values(font_color, &[0x11, 0x22, 0x33, 0x44])
        .unwrap();
    assert_eq!(store.dword(0x190), 1 | 2);
    for (off, v) in [
        (0x198u32, 0x11u32),
        (0x19c, 0x22),
        (0x1a0, 0x33),
        (0x1a4, 0x44),
    ] {
        assert_eq!(store.dword(off), v);
    }
    // 元数错误面。
    assert_eq!(
        store.apply_mask_values(font_color, &[1, 2, 3]),
        Err(FieldError::Arity {
            setter_va: font_color.va,
            expected: 4,
            got: 3
        })
    );

    // INTERN 条件位：EditText（0x6f085430）param!=0 → |=0x10，param=0 不置。
    let edit_text = mask_setter(0x6f08_5430).unwrap();
    let mut store2 = FieldStore::new();
    store2.apply_intern(edit_text, 1, 42);
    assert_eq!(store2.dword(0x190), 0x10, "param!=0 → EditBox |=0x10");
    assert_eq!(store2.handle(0x194).cur, 42, "intern 句柄照挂");
    assert_eq!(store2.pool().count(42), 1);
    let mut store3 = FieldStore::new();
    store3.apply_intern(edit_text, 0, 42);
    assert_eq!(store3.dword(0x190), 0, "param=0 不置条件位");
    assert_eq!(store3.handle(0x194).cur, 42);

    // INTERN 无位体：Text（0x6f0820e0）→ +0x1e8 句柄，不置位。
    let text_i = mask_setter(0x6f08_20e0).unwrap();
    store3.apply_intern(text_i, 0, 50);
    assert_eq!((store3.dword(0x190), store3.handle(0x1e8).cur), (0, 50));
    assert_eq!(store3.pool().count(50), 1);

    // STRSET_FLAG：Backdrop 边串族（0x6f083b30）→ BackdropFiles |=1。
    let bfile = mask_setter(0x6f08_3b30).unwrap();
    assert!(store3.apply_strset_flag(bfile, 0x9c, Some(9)));
    assert_eq!(store3.dword(0x114), 1, "BACKDROP +0x114 |=1");
    assert_eq!(store3.handle(0x9c).cur, 9);
    assert!(!store3.apply_strset_flag(bfile, 0x9c, None), "空串守卫");

    // 颜色 ARGB dword 单槽落值（块文法面——b770 +0x4c 形）。
    store.apply_color_dword(0x4c, 0x0100_0001);
    assert_eq!(store.dword(0x4c), 0x0100_0001);

    // NaN 浮点 → FloatFallback，不落字段。
    let mut store4 = FieldStore::new();
    assert_eq!(
        store4.apply_float_to_dword(font_height, f32::NAN),
        Err(FieldError::FloatFallback {
            setter_va: font_height.va,
            index: 0
        })
    );
    assert_eq!(store4.dword(0x190), 0, "回退路径不置位");
}

// ---------------------------------------------------------------------------
// 五、E-0085 未决⑧收口：位掩码面 ↔ framedef APPLY 拷贝集对齐核查。
// ---------------------------------------------------------------------------

/// 施加拷贝集（plain_copies）命中的差集期望——**如实转录**（对不上的差异不硬掰）：
/// - 四元组续槽（块拷贝假设域：E-0053「dword/块拷贝」转录只记块起点，块长未记；
///   四起点等距 0x10 的观察见本测试尾段）；
/// - intern 句柄槽（非 dword 拷贝面：TEXT +0x1e8 adopt_calls=0=真缺口；
///   EDITBOX +0x194 adopt_calls=1=与引用采纳机制一致，采纳偏移映射未取证）；
/// - SCROLL 旗标字 +0x114（真例外：MaxScroll/MinScroll 旗标不随 INHERITS 拷贝）。
const EXPECTED_COPY_MISSES: &[(&str, u32)] = &[
    // TextFrame 四组颜色四元组续槽（81fb0/82020/81fd0/82090）
    ("TEXT", 0x19c),
    ("TEXT", 0x1a0),
    ("TEXT", 0x1a4),
    ("TEXT", 0x1ac),
    ("TEXT", 0x1b0),
    ("TEXT", 0x1b4),
    ("TEXT", 0x1bc),
    ("TEXT", 0x1c0),
    ("TEXT", 0x1c4),
    ("TEXT", 0x1cc),
    ("TEXT", 0x1d0),
    ("TEXT", 0x1d4),
    // EditBox 三组颜色四元组续槽（85490/853d0/853f0）
    ("EDITBOX", 0x1a8),
    ("EDITBOX", 0x1ac),
    ("EDITBOX", 0x1b0),
    ("EDITBOX", 0x1b8),
    ("EDITBOX", 0x1bc),
    ("EDITBOX", 0x1c0),
    ("EDITBOX", 0x1c8),
    ("EDITBOX", 0x1cc),
    ("EDITBOX", 0x1d0),
    // Highlight 颜色四元组续槽（8add0）
    ("HIGHLIGHT", 0x10c),
    ("HIGHLIGHT", 0x110),
    ("HIGHLIGHT", 0x114),
    // ListBoxItem 颜色四元组续槽（88190/88170）
    ("LISTBOXITEM", 0x200),
    ("LISTBOXITEM", 0x204),
    ("LISTBOXITEM", 0x208),
    ("LISTBOXITEM", 0x210),
    ("LISTBOXITEM", 0x214),
    ("LISTBOXITEM", 0x218),
    // Menu 颜色四元组续槽（8c130）
    ("MENU", 0x1ac),
    ("MENU", 0x1b0),
    ("MENU", 0x1b4),
    // intern 句柄槽（引用采纳面）
    ("TEXT", 0x1e8),
    ("EDITBOX", 0x194),
    // 旗标字真例外
    ("SCROLL", 0x114),
];

#[test]
fn align_mask_faces_with_apply_copies() {
    let mut misses: BTreeSet<(&'static str, u32)> = BTreeSet::new();
    let mut face_hits = 0usize;
    let mut setter_rows = 0usize;

    for s in MASK_SETTERS {
        setter_rows += 1;
        let face = mask_face(s.face).expect("face 必在表");
        let fac = factory(face.type_name)
            .unwrap_or_else(|| panic!("面 {} 的型 {} 不在 FACTORIES", s.face, face.type_name));
        let slot = APPLY
            .iter()
            .find(|a| a.name == face.type_name)
            .unwrap_or_else(|| panic!("型 {} 不在 APPLY", face.type_name));
        let copies: BTreeSet<u32> = slot.plain_copies.iter().copied().collect();

        // 核查 ①：旗标字 + 全部值槽落在该型 IFD 尺寸内。
        for off in std::iter::once(face.flag_off).chain(s.value_offs.iter().copied()) {
            assert!(
                off + 4 <= fac.ifd_size,
                "{:#x}（{} 面 {}）偏移 {:#x} 越界 ifd_size {:#x}",
                s.va,
                s.face,
                face.type_name,
                off,
                fac.ifd_size
            );
            // 核查 ②：旗标字/值槽 ∈ 施加拷贝集（差集如实登记）。
            if !copies.contains(&off) {
                misses.insert((face.type_name, off));
            } else {
                face_hits += 1;
            }
        }
    }

    assert_eq!(setter_rows, 58);
    assert_eq!(
        face_hits, 115,
        "拷贝集命中数（152 检查 - 37 次未命中；SCROLL 旗标字由 860b0/860e0 两行\
         重复核查 → 36 唯一差集成员）"
    );
    let expect: BTreeSet<(&str, u32)> = EXPECTED_COPY_MISSES.iter().copied().collect();
    assert_eq!(
        misses, expect,
        "拷贝集差集与转录期望不符（新增差异=对齐结论变化，须回到证据核查）"
    );

    // 观察锚（不作块覆盖断言，登记结论）：颜色四元组块起点等距 0x10 且全部在拷贝集
    // ——与 E-0053「dword/块拷贝」的块拷贝假设一致（块长未转录，覆盖面不定案）。
    for (face_name, type_name) in [("TextFrame", "TEXT"), ("EditBox", "EDITBOX")] {
        let mut starts: Vec<u32> = war3::fdf::fields::mask_setters_of(face_name)
            .filter(|s: &&MaskSetter| s.kind == SetterKind::MaskSet4)
            .map(|s| s.value_offs[0])
            .collect();
        starts.sort_unstable();
        let slot = APPLY.iter().find(|a| a.name == type_name).unwrap();
        for w in starts.windows(2) {
            assert_eq!(w[1] - w[0], 0x10, "{face_name} 四元组起点需等距 0x10");
        }
        assert!(
            starts.iter().all(|o| slot.plain_copies.contains(o)),
            "{face_name} 四元组起点须全在 {type_name} 拷贝集"
        );
    }

    // intern 句柄面的采纳计数互证（E-0053 helper 计数）：EDITBOX adopt=1（+0x194
    // 走引用采纳一致）、TEXT adopt=0（+0x1e8 真缺口——INHERITS 不拷该名句柄）。
    let edit = APPLY.iter().find(|a| a.name == "EDITBOX").unwrap();
    let text = APPLY.iter().find(|a| a.name == "TEXT").unwrap();
    assert_eq!(edit.adopt_calls, 1);
    assert_eq!(text.adopt_calls, 0);
}

// ---------------------------------------------------------------------------
// 六、冻结档字节锚（Game.dll 哈希门 + FUN_6f051310/FUN_6f7712e0 体在档字节）。
// ---------------------------------------------------------------------------

#[test]
fn binary_anchors_rcassign_and_crt() {
    let pe = load_game_pe();

    // FUN_6f051310（RCASSIGN 本体）：
    // - prologue：push ebp; mov ebp,esp; push esi; push edi; mov edi,[ebp+8]; mov esi,ecx
    // - 释旧链：mov ecx,[esi+8]; test ecx,ecx; jz+5; mov eax,[ecx]; call [eax+8]
    //   （E-0085 §四「释旧(in_ECX+8 vtable[+8])」逐字节）
    // - ret 4（单参 stdcall）
    let body = va_bytes(&pe, RC_ASSIGN_VA, 0x60);
    assert!(
        body.starts_with(&[0x55, 0x8b, 0xec, 0x56, 0x57, 0x8b, 0x7d, 0x08, 0x8b, 0xf1]),
        "RCASSIGN prologue 失配: {}",
        hex(&body[..16])
    );
    let release_chain: &[u8] = &[
        0x8b, 0x4e, 0x08, 0x85, 0xc9, 0x74, 0x05, 0x8b, 0x01, 0xff, 0x50, 0x08,
    ];
    assert!(
        body.windows(release_chain.len())
            .any(|w| w == release_chain),
        "释旧链（+8 句柄→vtable[+8]）字节锚缺失"
    );
    assert!(
        body.windows(3).any(|w| w == [0xc2, 0x04, 0x00]),
        "ret 4 锚缺失"
    );

    // FUN_6f7712e0（CRT float→int64 转换体）：
    // - cvttss2sd xmm0,xmm0（向零取整面——cvtt* 截断语义）
    // - NaN/Inf 门：movd eax,xmm*; and eax,0x7fffffff; cmp eax,0x7f800000; jae 慢路径
    // - 魔数包 movd xmm5,[0x6fa5ab10]；psrlq xmm1,52（0x433 魔数移位面）
    // - jae 目标 = 慢路径尾块（FUN_6f77147d 前邻）
    let crt = va_bytes(&pe, FLOAT_TO_I64_VA, 0x1a0);
    assert!(
        crt.windows(4).any(|w| w == [0xf3, 0x0f, 0x5a, 0xc0]),
        "cvttss2sd 锚缺失"
    );
    let gate: &[u8] = &[
        0x25, 0xff, 0xff, 0xff, 0x7f, 0x3d, 0x00, 0x00, 0x80, 0x7f, 0x0f, 0x83,
    ];
    assert!(
        crt.windows(gate.len()).any(|w| w == gate),
        "NaN/Inf 门（and 0x7fffffff/cmp 0x7f800000/jae）锚缺失"
    );
    let magic_load: &[u8] = &[0x66, 0x0f, 0x6e, 0x2d, 0x10, 0xab, 0xa5, 0x6f];
    assert!(
        crt.windows(magic_load.len()).any(|w| w == magic_load),
        "movd xmm5,[0x6fa5ab10] 魔数包装载锚缺失"
    );
    assert!(
        crt.windows(5).any(|w| w == [0x66, 0x0f, 0x73, 0xd1, 0x34]),
        "psrlq xmm1,52（魔数尾数移位）锚缺失"
    );
    // jae 目标解码 → 慢路径（FUN_6f77147d 所在尾区前邻 0x6f77146b）。
    let pos = crt
        .windows(2)
        .position(|w| w == [0x0f, 0x83])
        .expect("jae 定位失败");
    let rel = i32::from_le_bytes(crt[pos + 2..pos + 6].try_into().unwrap());
    let target = FLOAT_TO_I64_VA + (pos as u32) + 6 + rel as u32;
    assert_eq!(target, 0x6f77_146b, "jae 慢路径目标");
    assert!(
        target <= FLOAT_FALLBACK_VA && FLOAT_FALLBACK_VA - target <= 0x20,
        "慢路径目标须落在 FUN_6f77147d 前邻尾区"
    );

    // 魔数包表在档字节：{0x433, 0x43f} 双 dword（E-0100「0x433 魔数」直锚）。
    let pack = va_bytes(&pe, CRT_MAGIC_PACK_VA, 8);
    assert_eq!(
        u64::from_le_bytes(pack.try_into().unwrap()),
        0x0000_043f_0000_0433,
        "0x6fa5ab10 魔数包 {{0x433,0x43f}}"
    );
    // ±2^63/2^64 域常量（模式分派头装载）。
    let c63 = va_bytes(&pe, 0x6fa5_aad8, 8);
    assert_eq!(
        u64::from_le_bytes(c63.try_into().unwrap()),
        0x43e0_0000_0000_0000,
        "2^63 域常量"
    );
    let c64 = va_bytes(&pe, 0x6fa5_aae0, 8);
    assert_eq!(
        u64::from_le_bytes(c64.try_into().unwrap()),
        0x43f0_0000_0000_0000,
        "2^64 域常量"
    );
}
