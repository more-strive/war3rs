//! E-0169 ⑥⑦ + E-0198 ①②③④ 消费刀测试（ctrlrt 追加段，零桥+活档锚）。
//!
//! 断言面（docs/evidence/e0169.md 事实⑤⑥⑦ + 摘要 §7/§8 /
//! docs/evidence/e0198.md 事实①②③④）：
//! - CSimpleTexture::SetTexture 体序（释旧→缓存查找→intern→+0x88→重复
//!   警告体；名空=纯释旧；次表槽60/析构=卸载同形）；
//! - CListBoxWar3 ctor 初始值钉值（0.0125f×4/0.02f 行距/+0x1f8=-1/域B
//!   0x111）与槽72 构建序（扩容/收缩/逐行四步/尾脏标）；
//! - 槽60 覆写焦点联动（父 delta&1 → 逐行 vt[67] 极性）；
//! - 0x40090067 注册对（注册/摘尽四原语一体 + 域B bit3 维护）；
//! - 粘滞字写方带站表（+0x1d8 主站连片四站/+0x1d0 主写方/计数口径）；
//! - 跨模块同址互证（次槽66 矩形 getter ≡ fdf::layout 槽4；fire 本体 ≡
//!   槽60 基体中段；清域B ≡ 域B 清除器原语）；
//! - 活档锚（Game.dll 哈希门）：ctor +0x224/+0x228 写站 disp32 位点、
//!   ctor 区内 0.0125f×4/0.02f×1 立即数、三签名串唯一在场。

mod common;

use std::path::Path;

use common::sha256;
use war3::fdf::layout;
use war3::glue::ctrlrt::{
    domain_a, domain_b, observer, observer_attach, observer_detach, rows, targets, tex, Control,
    CtrlEvent, ObserverEvent, RowEvent, RowFrame, RowFrameArray, SimpleTexture, TexEvent,
};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn load_image() -> (PeImage<'static>, &'static [u8]) {
    let bytes = std::fs::read(Path::new(GAME_DLL)).expect("Game.dll readable");
    let digest = sha256(&bytes);
    let hex_digest: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex_digest, GAME_DLL_SHA256, "Game.dll 哈希门");
    let leaked: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    let image = PeImage::parse(leaked).expect("PE parse");
    (image, leaked)
}

fn read_va(pe: &PeImage, va: u32, len: usize) -> Vec<u8> {
    let rva = pe.va_to_rva(va).expect("va mapped");
    pe.read(rva, len).expect("rva readable").to_vec()
}

fn ctrl(class: &str) -> Control {
    let contract = Control::by_class(class).expect("家族契约在册");
    Control::new(contract)
}

// ─────────────────────────
// 次表薄件（E-0169 ⑥ + E-0198 ①）
// ─────────────────────────

/// SetTexture 体序：全新安装（无旧句柄→免释旧）→ intern → +0x88 → 重复
/// 警告体尾调。
#[test]
fn set_texture_fresh_install() {
    let mut st = SimpleTexture::default();
    let out = st.set_texture(Some("MainMenu.dds"), 0x1234, 7);
    assert_eq!(
        out,
        vec![
            TexEvent::Interned { handle: 0x1234 },
            TexEvent::ParamStored { param: 7 },
            TexEvent::DuplicateCheck { param: 7 },
        ]
    );
    assert_eq!(st.name_handle, 0x1234);
    assert_eq!(st.param, 7);
}

/// 重绑：旧句柄非零 → 缓存查找（FUN_6f0c90d0）→ 释放（Ordinal_403）→
/// 清零 → 再安装。
#[test]
fn set_texture_rebind_releases_old() {
    let mut st = SimpleTexture {
        name_handle: 0x11,
        param: 3,
    };
    let out = st.set_texture(Some("Other.blp"), 0x22, 9);
    assert_eq!(
        out,
        vec![
            TexEvent::OldHandleCacheLookup,
            TexEvent::OldHandleReleased,
            TexEvent::Interned { handle: 0x22 },
            TexEvent::ParamStored { param: 9 },
            TexEvent::DuplicateCheck { param: 9 },
        ]
    );
}

/// 名空=纯释旧（卸载形）：只走释旧两步，+0x88 原值保留；次表槽60 与析构
/// 同形（FUN_6f0c0190/FUN_6f0bfea0）。
#[test]
fn unload_and_dtor_are_release_only() {
    let mut st = SimpleTexture {
        name_handle: 0x55,
        param: 0x88,
    };
    let expect = vec![TexEvent::OldHandleCacheLookup, TexEvent::OldHandleReleased];
    assert_eq!(st.unload(), expect);
    assert_eq!(st.param, 0x88, "卸载不写 +0x88（名非空分支内落值）");
    assert_eq!(st.name_handle, 0);
    // 已清零态再卸载=零事件（句柄门）。
    assert!(st.unload().is_empty());
    // 析构=同调卸载。
    st.name_handle = 0x66;
    assert_eq!(st.drop_texture(), expect);
    // 空串名与零名同走纯释旧（原体 `name && *name` 门）。
    let mut st2 = SimpleTexture {
        name_handle: 0x77,
        param: 1,
    };
    assert_eq!(st2.set_texture(Some(""), 0x99, 2), expect);
    assert_eq!(st2.name_handle, 0);
    assert_eq!(st2.param, 1, "空名分支不写 param");
}

/// 薄件锚表：E-0198 ① 四体定名 + 三调用方 + 次槽族。
#[test]
fn tex_anchor_table() {
    assert_eq!(tex::SET_TEXTURE, 0x6f0c_0090);
    assert_eq!(tex::SUB_SLOT60_UNLOAD, 0x6f0c_0190);
    assert_eq!(tex::DTOR, 0x6f0b_fea0);
    assert_eq!(tex::DUPLICATE_WARN, 0x6f0c_9060);
    assert_eq!(tex::CACHE_LOOKUP, 0x6f0c_90d0);
    assert_eq!(tex::RELEASE_AND_SIZE, 0x6f0c_0b40);
    assert_eq!(tex::CURSOR_JUMPTABLE, 0x6f09_b830);
    assert_eq!(tex::SUB_SLOT67_SCALE, 0x6f0c_0d90);
    // 三调用方（SetupFrame 装配真安装/析构带/次表槽60）。
    assert_eq!(tex::INSTALL_SITE_SETUPFRAME, 0x6f09_66cb);
    assert_eq!(tex::RELEASE_SITE_DTOR, 0x6f0b_fee9);
    assert_eq!(tex::RELEASE_SITE_UNLOAD, 0x6f0c_0198);
    // 字段/宿主布局（+0x84/+0x88/this+0xb4 起/尺度 ε）。
    assert_eq!(tex::OFF_NAME_HANDLE, 0x84);
    assert_eq!(tex::OFF_TEX_PARAM, 0x88);
    assert_eq!(tex::SUB_HOST_BASE, 0xb4);
    assert_eq!(tex::SCALE_EPSILON, 2.384_185_8e-7);
}

// ─────────────────────────
// 行帧数组（E-0169 ⑦ + E-0198 ②）
// ─────────────────────────

/// ctor 初始值钉值（摘要 §8；位形权威）：+0x200..0x20c 位形 0x3c570a3d
/// （=0.013125f，档内标签 0.0125f 系取整笔误）、行距 0.02f 位形
/// 0x3ca3d70a、+0x1f8=-1、域B 初始 0x111。
#[test]
fn listbox_ctor_init_values() {
    assert_eq!(rows::INIT_FLOAT_QUAD_BITS, rows::INIT_FLOAT_QUAD.to_bits());
    assert_eq!(rows::ROW_PITCH_BITS, rows::ROW_PITCH.to_bits());
    assert_eq!(rows::INIT_FLOAT_QUAD_BITS, 0x3c57_0a3d);
    assert_eq!(rows::INIT_FLOAT_QUAD, 0.013_125_f32);
    assert_eq!(rows::ROW_PITCH, 0.02_f32);
    assert_eq!(rows::ROW_PITCH_BITS, 0x3ca3_d70a);
    assert_eq!(rows::PAGE_SENTINEL, -1);
    assert_eq!(rows::ROW_FRAME_INIT_DOMAIN_B, 0x111);
    let arr = RowFrameArray::new();
    assert!(arr.rows.is_empty(), "+0x224/+0x228 清零");
    assert!(!arr.dirty, "+0x210=0");
}

/// 槽72 构建序（扩容路）：Grown → 逐行 Created/Wired/Anchored/Shown →
/// 尾 DirtyMarked；行帧域B 初始 0x111 由构建体落值。
#[test]
fn rebuild_grow_sequence() {
    let mut arr = RowFrameArray::new();
    let out = arr.rebuild(2, || RowFrame::default());
    assert_eq!(
        out,
        vec![
            RowEvent::Grown { target: 2 },
            RowEvent::RowCreated { index: 0 },
            RowEvent::RowWired { index: 0 },
            RowEvent::RowAnchored { index: 0 },
            RowEvent::RowShown { index: 0 },
            RowEvent::RowCreated { index: 1 },
            RowEvent::RowWired { index: 1 },
            RowEvent::RowAnchored { index: 1 },
            RowEvent::RowShown { index: 1 },
            RowEvent::DirtyMarked,
        ]
    );
    assert!(arr.dirty, "尾 +0x210=1");
    assert!(arr.rows.iter().all(|r| r.domain.test_b(0x111)));
    // 满槽再构建（目标=计数）：只补尾脏标，行不重建。
    let out = arr.rebuild(2, || panic!("满槽不走工厂"));
    assert_eq!(out, vec![RowEvent::DirtyMarked]);
}

/// 槽72 构建序（收缩路）：逐超出行卸载（E-0101 槽54 同形）→ 收缩 → 尾
/// 脏标；迭代方向未证——断言按集合语义。
#[test]
fn rebuild_shrink_set_semantics() {
    let mut arr = RowFrameArray::new();
    arr.rebuild(3, || RowFrame::default());
    let out = arr.rebuild(1, || panic!("收缩不走工厂"));
    let unloaded: Vec<usize> = out
        .iter()
        .filter_map(|e| match e {
            RowEvent::RowUnloaded { index } => Some(*index),
            _ => None,
        })
        .collect();
    let mut expect = vec![1, 2];
    expect.sort_unstable();
    assert_eq!(unloaded.len(), 2, "恰两超出行各卸载一次");
    let mut unloaded_sorted = unloaded.clone();
    unloaded_sorted.sort_unstable();
    assert_eq!(unloaded_sorted, expect);
    assert_eq!(out.last(), Some(&RowEvent::DirtyMarked));
    assert!(out.contains(&RowEvent::ShrinkTrimmed { target: 1 }));
    assert_eq!(arr.rows.len(), 1);
}

/// 行帧锚表：E-0198 ② 扩容薄壳两内体 + 行帧工厂实名（Ordinal_401
/// 0x1f8/CListBoxWar3.cpp:0x104 + 尾体）+ 数据面槽位。
#[test]
fn rows_anchor_table() {
    assert_eq!(rows::LISTBOXWAR3_CTOR, 0x6f28_8a90);
    assert_eq!(rows::CONTROL_BASE_CTOR, 0x6f0b_ddc0);
    assert_eq!(rows::SLOT72_REBUILD, 0x6f28_df10);
    assert_eq!(rows::GROW_SHELL, 0x6f29_c320);
    assert_eq!(rows::GROW_INNER_A, 0x6f28_cb70);
    assert_eq!(rows::GROW_INNER_B, 0x6f29_a1a0);
    assert_eq!(rows::ROW_FACTORY, 0x6f28_d830);
    assert_eq!(rows::ROW_FACTORY_ALLOC_SIZE, 0x1f8);
    assert_eq!(rows::ROW_FACTORY_LINE, 0x104);
    assert_eq!(rows::ROW_FACTORY_TAIL, 0x6f28_8a20);
    assert_eq!(rows::WIRE_KEY3, 0x6f29_a8f0);
    assert_eq!(rows::WIRE_KEY4, 0x6f29_a950);
    assert_eq!(rows::WIRE_KEY5, 0x6f0b_f290);
    assert_eq!(rows::MOUNT, 0x6f0b_ea20);
    assert_eq!(rows::ANCHOR_A, 0x6f0b_d7c0);
    assert_eq!(rows::ANCHOR_B, 0x6f0b_d960);
    assert_eq!(rows::ANCHOR_C, 0x6f0b_d8a0);
    assert_eq!(rows::FLOAT_TO_INT64, 0x6f77_12e0);
    assert_eq!(rows::LISTBOX_FOCUS_OVERRIDE, 0x6f29_8bb0);
    assert_eq!(rows::SLOT85_DESELECT_ALL, 0x6f28_d060);
    assert_eq!(rows::SLOT86_TRUE_INSERT, 0x6f28_be80);
    assert_eq!(rows::SLOT87, 0x6f28_be60);
    assert_eq!(rows::SLOT88_DATA_CTOR, 0x6f28_c0c0);
    assert_eq!(rows::SLOT90_SET_DATA, 0x6f2a_0e80);
    assert_eq!(rows::ROW_FRAME_CTOR, 0x6f0a_c870);
    // 行帧三创建点恰 3（FrameDef 工厂/InsertItem/AddItem）。
    assert_eq!(rows::ROW_FRAME_CREATE_SITES.len(), 3);
    let sites: Vec<u32> = rows::ROW_FRAME_CREATE_SITES
        .iter()
        .map(|&(va, _)| va)
        .collect();
    assert_eq!(sites, vec![0x6f08_eb00, 0x6f0a_d240, 0x6f0b_2f70]);
}

/// 槽60 覆写焦点联动（FUN_6f298bb0：父 delta&1 门 → 逐行 vt[67] 极性
/// param≠0→set(1)/param=0→clear(1)；E-0169 ⑤）。
#[test]
fn focus_delta_polarity_per_row() {
    let mut arr = RowFrameArray::new();
    arr.rebuild(2, || RowFrame::default());
    // 父 delta 无 bit0 → 不遍历。
    assert!(arr.focus_delta(0x200, 1).is_empty());
    // 置焦：逐行 set(1)。
    let out = arr.focus_delta(1, 1);
    assert_eq!(out.len(), 4, "每行 DomainASet+Slot67Focus 两事件");
    assert!(out.contains(&CtrlEvent::Slot67Focus {
        param: 1,
        set: true
    }));
    assert!(arr.rows.iter().all(|r| r.domain.test_a(domain_a::FOCUS)));
    // 失焦：逐行 clear(1)。
    let out = arr.focus_delta(1, 0);
    assert!(out.contains(&CtrlEvent::Slot67Focus {
        param: 0,
        set: false
    }));
    assert!(arr.rows.iter().all(|r| !r.domain.test_a(domain_a::FOCUS)));
}

// ─────────────────────────
// 观察者注册对 + 粘滞字写方带（E-0198 ③④）
// ─────────────────────────

/// 注册对（FUN_6f0bf060 四原语一体）：挂=vt+8 三参注册+set(8)；摘尽=
/// 注销+clear(8)；未挂接摘除=无操作。
#[test]
fn observer_attach_detach_cycle() {
    let mut c = ctrl("CGlueButtonWar3");
    let out = observer_attach(&mut c, 0x40, 0x50);
    assert_eq!(
        out,
        vec![
            ObserverEvent::Registered {
                key: 0x4009_0067,
                p1: 0x40,
                p2: 0x50,
            },
            ObserverEvent::DomainBSet {
                mask: domain_b::OBSERVER_ATTACHED,
                changed: true,
            },
        ]
    );
    assert!(c.state.test_b(domain_b::OBSERVER_ATTACHED), "域B bit3 置位");
    assert!(c.observer_attached);
    let out = observer_detach(&mut c);
    assert_eq!(
        out,
        vec![
            ObserverEvent::Unregistered,
            ObserverEvent::DomainBCleared {
                mask: domain_b::OBSERVER_ATTACHED,
                changed: true,
            },
        ]
    );
    assert!(!c.state.test_b(domain_b::OBSERVER_ATTACHED));
    // 未挂接再摘=零事件（重复摘除语义未证不猜）。
    assert!(observer_detach(&mut c).is_empty());
}

/// 注册对/写方带锚表：fire 本体与槽60 中段同址、fire 全局落值、粘滞字
/// 主站连片四站（指令起点，2026-12-03 勘正）与计数口径。
#[test]
fn observer_and_sticky_anchor_table() {
    assert_eq!(observer::ATTACH_BODY, 0x6f0b_f060);
    assert_eq!(observer::KEY_OBSERVER, 0x4009_0067);
    assert_eq!(observer::UNREGISTER, 0x6f05_6e00);
    // +0x1d8 主站指令起点：FUN_6f0932b0 带连片四站（E-0169 增补① 勘正——
    // 旧址 0x6f093612/2e/4d/6c 为 disp32 字段位点，非指令起点）。
    assert_eq!(
        observer::STICKY_A_MAIN_SITES,
        [0x6f09_3610, 0x6f09_362c, 0x6f09_364b, 0x6f09_366a]
    );
    assert_eq!(observer::STICKY_COPY_BAND, 0x6f09_35ec);
    assert_eq!(observer::STICKY_HOST, 0x6f09_32b0);
    assert_eq!(observer::STICKY_A_SITES_TOTAL, 22);
    assert_eq!(observer::STICKY_B_SITES_TOTAL, 14);
    // 连片性：主站四站相邻同带（步进 ≤0x40 窗）。
    for w in observer::STICKY_A_MAIN_SITES.windows(2) {
        assert!(w[1] - w[0] <= 0x40, "主站连片: {:#x}-{:#x}", w[0], w[1]);
    }
}

// ─────────────────────────
// 跨模块同址互证
// ─────────────────────────

/// 次槽66 矩形 getter ≡ fdf::layout 槽4（E-0140 CLayoutFace 同构）；
/// fire 本体 ≡ 槽60 基体中段；注册对清域B ≡ 域B 清除器原语；观察者位
/// ≡ 域B bit3。
#[test]
fn cross_module_identity() {
    assert_eq!(tex::SUB_SLOT66_RECT, layout::LAYOUTFRAME_VTABLE[4]);
    assert_eq!(observer::SLOT60_FIRE_BODY, targets::SLOT60_MID);
    assert_eq!(observer::SLOT60_FIRE_GLOBAL, 0x6fb6_64c4);
    assert_eq!(observer::SLOT60_FIRE_BODY, 0x6f0b_e4f0);
    // E-0198 ③ 清域B 用 FUN_6f0bf320(8) = 既有域B 清除器锚。
    assert_eq!(targets::DOM_B_CLEAR, 0x6f0b_f320);
    assert_eq!(domain_b::OBSERVER_ATTACHED, 8);
}

// ─────────────────────────
// 活档锚（Game.dll）
// ─────────────────────────

/// ctor +0x224/+0x228 写站 disp32 位点（摘要 §8 站表：0x6f288b39/
/// 0x6f288b43——零初始化写站）。
#[test]
fn ctor_write_station_disp32() {
    let (pe, _) = load_image();
    let w224 = read_va(&pe, 0x6f28_8b39, 4);
    assert_eq!(w224, 0x224u32.to_le_bytes(), "+0x224 写站 disp32");
    let w228 = read_va(&pe, 0x6f28_8b43, 4);
    assert_eq!(w228, 0x228u32.to_le_bytes(), "+0x228 写站 disp32");
}

/// ctor 区内立即数：0x3c570a3d×4（+0x200..0x20c 四写=0.013125f）与
/// 0x3ca3d70a×1（+0x230 行距 0.02f）。
#[test]
fn ctor_float_immediates() {
    let (pe, _) = load_image();
    let win = read_va(&pe, rows::LISTBOXWAR3_CTOR, 0x400);
    let quad = rows::INIT_FLOAT_QUAD_BITS.to_le_bytes();
    let pitch = rows::ROW_PITCH_BITS.to_le_bytes();
    assert_eq!(
        win.windows(4).filter(|w| *w == quad).count(),
        4,
        "0x3c570a3d 立即数恰四次"
    );
    assert_eq!(
        win.windows(4).filter(|w| *w == pitch).count(),
        1,
        "0.02f 行距立即数恰一次"
    );
}

/// 签名串唯一在场：重复纹理警告串（E-0198 ①）、RCString 文件签名
/// （CSimpleRender.cpp）、行帧工厂分配文件签名（CListBoxWar3.cpp）。
#[test]
fn signature_strings_present_once() {
    let (_, bytes) = load_image();
    let warn = b"Warning, trying to add duplicate texture";
    assert_eq!(
        bytes.windows(warn.len()).filter(|w| *w == warn).count(),
        1,
        "重复纹理警告串唯一"
    );
    for tag in [tex::FILE_TAG.as_bytes(), b"CListBoxWar3.cpp"] {
        assert_eq!(
            bytes.windows(tag.len()).filter(|w| *w == tag).count(),
            1,
            "签名串唯一: {}",
            String::from_utf8_lossy(tag)
        );
    }
}
