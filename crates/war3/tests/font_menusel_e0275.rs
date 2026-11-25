//! E-0275 消费验收：菜单字体装载内层（face_load）/ 逐控件选择链 / 文字状态颜色
//! （statecolor）/ APPLY `&2` 主色支勘误（text_apply）。
//!
//! 依据 `docs/evidence/e0275.md` 事实①..⑦ 与摘要
//! `evidence/summaries/e0275-fontsel-colors.txt`（30/30）+
//! `e0275-fontres.txt`（4/4）。静态断言零真档依赖；语料锚段读真档 MPQ
//! （config.txt/war3skins.txt/Fonts\ 六件）——语料缺失=红不跳过、不造档。
//!
//! E-0294 消费段（九..十一，2026-11-25 字体线消费刀·纯消费零新 job）：色值
//! 表勘正（DAT_6fb69420/24/28 三色族+两色对）/SS 站带装配环八站静态形/站体
//! 产串链（截断+省略号+显隐+零按名取串负结论）。

use std::path::Path;

mod common;
use common::sha256;

use war3::fdf::fields::text_apply::text_apply_sequence;
use war3::font::chain::{FontHandle, FontInventory, SetFontStep};
use war3::font::face_load::{
    self as fl, ControlFontDescriptor, FaceLoadOutcome, FaceLoadStep, FaceNameRegistry,
    MenuTextFontFace, ScreenbandNameSource, ScreenbandPrebuildStep, SkinFontTable,
    VersionedNameRegistry, VersionedNameSource, CORPUS_BN_LANGID, CORPUS_FONTS_FILES,
    CORPUS_LANGID, CSCREENFRAME_SETFONT_HEIGHT_BITS, CSCREENFRAME_SETFONT_HEIGHT_F32,
    NAME_HOOK_READ_SITE_COUNT, NAME_HOOK_STATIC_INSTALLER_EXISTS, NAME_HOOK_WRITE_FORMS_SCANNED,
};
use war3::font::statecolor::{
    self as sc, pack_argb, select_state_color, ColorApplyOutcome, SetAlphaAction,
    StateColorSelection, TextRuntimeColors, DOMAIN_B_CUSTOM_COLOR_PRESENT, FLAG_DISABLED_APPLIED,
    FLAG_HIGHLIGHT_ON_MOUSEOVER,
};
use war3::font::{locale_flag, WAR3SKINS_DFST_PATH, WAR3SKINS_FONT_KEYS};
use war3::glue::ctrlrt::domain_a::{ACTIVE, HOVER, PRESSED};
use war3::mpq::{crypt::CryptTable, Archive};

// ─────────────────────────────────────────────────────────────────────────────
// 一、face 装载带内层（事实①）
// ─────────────────────────────────────────────────────────────────────────────

/// 内层三支步骤序：空名守卫即返 / 档 miss 关档 / 命中全链。
#[test]
fn face_load_inner_chain_steps() {
    // 空名：守卫+查表即止（不开档）。
    assert_eq!(
        fl::face_load_steps("", true),
        vec![FaceLoadStep::NameGuard, FaceLoadStep::CacheLookup]
    );
    // miss：开档→Storm!280 关档（不建节点）。
    assert_eq!(
        fl::face_load_steps("MasterFont", false),
        vec![
            FaceLoadStep::NameGuard,
            FaceLoadStep::CacheLookup,
            FaceLoadStep::OpenArchiveRead,
            FaceLoadStep::OpenFailedClose,
        ]
    );
    // 命中：开档→New_Memory_Face→'unic'→HFACE 池→ctor→同名注册→入池。
    assert_eq!(
        fl::face_load_steps("Fonts\\dfst-m3u.ttf", true),
        vec![
            FaceLoadStep::NameGuard,
            FaceLoadStep::CacheLookup,
            FaceLoadStep::OpenArchiveRead,
            FaceLoadStep::NewMemoryFace,
            FaceLoadStep::SelectCharmapUnic,
            FaceLoadStep::PoolAlloc,
            FaceLoadStep::Ctor,
            FaceLoadStep::RegisterName,
            FaceLoadStep::PoolRegister,
        ]
    );
    // 锚：Storm!279/280 thunk 体 + 'unic' 立即数。
    assert_eq!(fl::STORM_OPEN_READ_THUNK_FN, 0x6f12_069a);
    assert_eq!(fl::STORM_CLOSE_THUNK_FN, 0x6f12_06a6);
    assert_eq!(fl::FT_CHARMAP_UNIC_TAG, 0x756e_6963);
}

/// 名键 face 注册表（DAT_6fbc53f8 惰性面）：空名/miss/建/命中四态，失败不入表。
#[test]
fn face_name_registry_lazy_states() {
    let mut reg = FaceNameRegistry::new();
    assert_eq!(reg.resolve("", true), FaceLoadOutcome::EmptyName);
    assert_eq!(
        reg.resolve("MasterFont", false),
        FaceLoadOutcome::NotInArchive
    );
    assert_eq!(reg.len(), 0, "失败不入表");
    let created = reg.resolve("Fonts\\dfst-m3u.ttf", true);
    let FaceLoadOutcome::Created(h) = created else {
        panic!("首次装载应 Created，实得 {created:?}")
    };
    assert!(h.is_valid());
    assert_eq!(
        reg.resolve("Fonts\\dfst-m3u.ttf", true),
        FaceLoadOutcome::CacheHit(h)
    );
    assert_eq!(reg.len(), 1);
    // miss 键不占缓存位（下次同键仍 miss）。
    assert_eq!(
        reg.resolve("MasterFont", false),
        FaceLoadOutcome::NotInArchive
    );
    assert_eq!(reg.len(), 1);
}

// ─────────────────────────────────────────────────────────────────────────────
// 二、版本化名注册表 + war3skins [Default]（事实②）
// ─────────────────────────────────────────────────────────────────────────────

/// FUN_6f324ad0 支序：CustomSkin 优先 → 主注册表 → Miss。
#[test]
fn versioned_name_resolution_priority() {
    let mut reg = VersionedNameRegistry::new();
    assert_eq!(reg.resolve("MasterFont"), VersionedNameSource::Miss);
    reg.insert_main("MasterFont", "Fonts\\dfst-m3u.ttf");
    assert_eq!(
        reg.resolve("MasterFont"),
        VersionedNameSource::MainRegistry("Fonts\\dfst-m3u.ttf".into())
    );
    // CustomSkin 域优先覆盖主注册表同名键。
    reg.insert_custom_skin("MasterFont", "Fonts\\tt5500m_.ttf");
    assert_eq!(
        reg.resolve("MasterFont"),
        VersionedNameSource::CustomSkin("Fonts\\tt5500m_.ttf".into())
    );
    assert_eq!(fl::VERSIONED_NAME_RESOLVER_FN, 0x6f32_4ad0);
}

/// `[Default]` 节解析：六键 .ttf 行入表，其余节/非字体行忽略。
#[test]
fn skin_font_table_parses_default_section_only() {
    let text = "[Skins]\r\nSkins=Orc,Human,NightElf,Undead\r\n\
                [Human]\r\nMasterFont=Fonts\\frizqt__.ttf\r\n\
                [Default]\r\n\
                MasterFont=Fonts\\dfst-m3u.ttf\r\n\
                MessageFont=Fonts\\dfst-m3u.ttf\r\n\
                ChatFont=Fonts\\dfst-m3u.ttf\r\n\
                EscMenuTextFont=Fonts\\dfst-m3u.ttf\r\n\
                InfoPanelTextFont=Fonts\\dfst-m3u.ttf\r\n\
                TextTagFont=Fonts\\dfst-m3u.ttf\r\n\
                SomeOtherKey=NotAFont\r\n";
    let table = SkinFontTable::parse_default_section(text);
    assert_eq!(table.entries().len(), 6, "仅 [Default] 六键入表");
    for key in WAR3SKINS_FONT_KEYS {
        assert_eq!(table.get(key), Some("Fonts\\dfst-m3u.ttf"), "{key}");
    }
    assert_eq!(table.get("SomeOtherKey"), None);
    // 表→主注册表填充（语料侧取值）。
    let mut reg = VersionedNameRegistry::new();
    table.fill_main_registry(&mut reg);
    assert_eq!(
        reg.resolve("MasterFont"),
        VersionedNameSource::MainRegistry("Fonts\\dfst-m3u.ttf".into())
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 三、名→实文件双真路（事实②）
// ─────────────────────────────────────────────────────────────────────────────

/// glue 带解析生效 vs FDF 帧级恒等开档 miss→父链回退。
#[test]
fn masterfont_dual_path() {
    let mut reg = VersionedNameRegistry::new();
    SkinFontTable::parse_default_section("[Default]\nMasterFont=Fonts\\dfst-m3u.ttf\n")
        .fill_main_registry(&mut reg);

    // glue 路：注册表解析实名后 SetFont 生效。
    let glue = fl::glue_band_set_font_name("MasterFont", &reg);
    assert_eq!(
        glue,
        VersionedNameSource::MainRegistry("Fonts\\dfst-m3u.ttf".into())
    );

    // FDF 路：帧级名恒等开档——语料档内无 "MasterFont" 文件 → miss → 父链。
    let files: [&str; 6] = CORPUS_FONTS_FILES.map(|(n, _)| n);
    let inventory = FontInventory::new(&files);
    assert_eq!(
        fl::fdf_frame_font_face("MasterFont", &inventory),
        MenuTextFontFace::FallbackChain {
            missed: "MasterFont".into()
        }
    );
    // 帧级名恰为档内文件（FRIZQT）→ 恒等开档成功。
    assert_eq!(
        fl::fdf_frame_font_face("Fonts\\FRIZQT__.TTF", &inventory),
        MenuTextFontFace::FrameIdentity {
            file: "Fonts\\FRIZQT__.TTF".into()
        }
    );
    // 大小写不敏感（档名哈希/E-0006 + 509 比对面）。
    assert!(matches!(
        fl::fdf_frame_font_face("fonts\\frizqt__.ttf", &inventory),
        MenuTextFontFace::FrameIdentity { .. }
    ));
}

/// CScreenFrame SetFont 高实参勘正候选：0x3c75c28f＝0.015f（非 1/64）。
#[test]
fn cscreenframe_height_bits_is_015f_not_one_64th() {
    assert_eq!(
        f32::from_bits(CSCREENFRAME_SETFONT_HEIGHT_BITS),
        CSCREENFRAME_SETFONT_HEIGHT_F32
    );
    assert_ne!(
        f32::from_bits(CSCREENFRAME_SETFONT_HEIGHT_BITS),
        1.0 / 64.0,
        "1/64 位型=0x3c800000，与 0x3c75c28f 不等（e0275.md 原口径勘正）"
    );
    assert_eq!(f32::to_bits(1.0f32 / 64.0), 0x3c80_0000);
}

// ─────────────────────────────────────────────────────────────────────────────
// 四、逐控件选择链（事实②：安装环）
// ─────────────────────────────────────────────────────────────────────────────

/// 安装环逐控件：解析实名入 SetFont 步序；Miss＝键名+柄 0（仍通知）。
#[test]
fn control_install_ring_setfont_plans() {
    let mut reg = VersionedNameRegistry::new();
    SkinFontTable::parse_default_section("[Default]\nMasterFont=Fonts\\dfst-m3u.ttf\n")
        .fill_main_registry(&mut reg);
    let handle = FontHandle::new(7);
    let installs = fl::control_install_ring(
        &[
            ControlFontDescriptor {
                key: "MasterFont",
                height: 0.015,
                handle: Some(handle),
            },
            ControlFontDescriptor {
                key: "NoSuchFontKey",
                height: 0.012,
                handle: None,
            },
        ],
        &reg,
    );
    assert_eq!(installs.len(), 2);

    let ok = &installs[0];
    assert_eq!(
        ok.resolved,
        VersionedNameSource::MainRegistry("Fonts\\dfst-m3u.ttf".into())
    );
    // SetFont 名实参＝解析实名（非键名）。
    assert_eq!(
        ok.set_font[0],
        SetFontStep::ResolveName("Fonts\\dfst-m3u.ttf".into())
    );
    assert_eq!(ok.set_font[1], SetFontStep::WriteHandle(handle));
    assert_eq!(ok.set_font[2], SetFontStep::NotifyFontChanged);

    let miss = &installs[1];
    assert_eq!(miss.resolved, VersionedNameSource::Miss);
    assert_eq!(
        miss.set_font[0],
        SetFontStep::ResolveName("NoSuchFontKey".into()),
        "Miss 支名实参=键名原样"
    );
    assert_eq!(
        miss.set_font[1],
        SetFontStep::WriteHandle(FontHandle::INVALID)
    );
    assert_eq!(miss.set_font[2], SetFontStep::NotifyFontChanged);
    // 锚：安装环（e0294 勘正＝CScoreScreen 站带，八站静态形）/代表体/callers。
    assert_eq!(fl::CONTROL_INSTALL_RING_FN, 0x6f2b_52a0);
    assert_eq!(fl::CONTROL_INSTALL_RING_CALLERS, [0x6f2e_7ed0, 0x6f2e_fb20]);
    // e0294 勘正：FUN_6f288840＝CGlueToolTipWar3 ctor（e0275②「CLoading 域
    // 代表体」读法作废——vftable 直证）。
    assert_eq!(fl::GLUETOOLTIP_WAR3_CTOR_FN, 0x6f28_8840);
    assert_eq!(fl::MASTERFONT_REF_SITE_COUNT, 63);
}

// ─────────────────────────────────────────────────────────────────────────────
// 五、屏带预建与名缓冲（事实②）
// ─────────────────────────────────────────────────────────────────────────────

/// 名缓冲两支：ChatFont%u 键命中 / 失败回退（解析值原样，语料无键）。
#[test]
fn screenband_name_buffer_paths() {
    let mut reg = VersionedNameRegistry::new();
    SkinFontTable::parse_default_section("[Default]\nMasterFont=Fonts\\dfst-m3u.ttf\n")
        .fill_main_registry(&mut reg);

    // 偏好 0x4e 序号 3 → "ChatFont3" 命中。
    assert_eq!(
        fl::screenband_name_buffer(
            Some(3),
            |k| { (k == "ChatFont3").then(|| "Fonts\\tt5500m_.ttf".to_owned()) },
            &reg
        ),
        ScreenbandNameSource::ChatFontIndexed {
            key: "ChatFont3".into(),
            value: "Fonts\\tt5500m_.ttf".into()
        }
    );
    // 语料无该键 → 失败回退＝FUN_6f324ad0 解析值原样。
    assert_eq!(
        fl::screenband_name_buffer(Some(1), |_| None, &reg),
        ScreenbandNameSource::FallbackResolved {
            value: "Fonts\\dfst-m3u.ttf".into()
        }
    );
    // 偏好缺省 → 同回退。
    assert_eq!(
        fl::screenband_name_buffer(None, |_| None, &reg),
        ScreenbandNameSource::FallbackResolved {
            value: "Fonts\\dfst-m3u.ttf".into()
        }
    );
}

/// 屏带预建：509 比较（大小写不敏感）相同→不建；不同→以**缓冲名**建 0.01f。
#[test]
fn screenband_prebuild_steps() {
    // 相同（含大小写差）→ 关旧+解析+比较，三步止。
    assert_eq!(
        fl::screenband_prebuild("Fonts\\DFST-M3U.TTF", "Fonts\\dfst-m3u.ttf"),
        vec![
            ScreenbandPrebuildStep::CloseOld,
            ScreenbandPrebuildStep::ResolveMasterFont,
            ScreenbandPrebuildStep::CompareNameBuffer,
        ]
    );
    // 不同 → CreateFromBuffer(**缓冲名**) + Store。
    assert_eq!(
        fl::screenband_prebuild("Fonts\\tt5500m_.ttf", "Fonts\\dfst-m3u.ttf"),
        vec![
            ScreenbandPrebuildStep::CloseOld,
            ScreenbandPrebuildStep::ResolveMasterFont,
            ScreenbandPrebuildStep::CompareNameBuffer,
            ScreenbandPrebuildStep::CreateFromBuffer {
                name: "Fonts\\tt5500m_.ttf".into()
            },
            ScreenbandPrebuildStep::Store,
        ]
    );
    assert_eq!(fl::SCREENBAND_PREBUILD_SCALE, 0.01);
    assert_eq!(fl::SCREENBAND_FONT_SLOT_ADDR, 0x6fbe_55a0);
    assert_eq!(fl::STORM_COMPARE_509_THUNK_FN, 0x6f12_0682);
}

// ─────────────────────────────────────────────────────────────────────────────
// 六、名钩负结论（事实③）
// ─────────────────────────────────────────────────────────────────────────────

/// DAT_6fbb9ca8 静态无安装方：读位 36 站、写形六形全零——死支。
#[test]
fn name_hook_negative_conclusion() {
    assert!(!NAME_HOOK_STATIC_INSTALLER_EXISTS);
    assert_eq!(NAME_HOOK_READ_SITE_COUNT, 36);
    assert_eq!(NAME_HOOK_WRITE_FORMS_SCANNED.len(), 6);
}

// ─────────────────────────────────────────────────────────────────────────────
// 七、文字状态颜色（事实④⑤）
// ─────────────────────────────────────────────────────────────────────────────

/// APPLY 四色 setter 副作用差异：主色变值才写无域B；高亮/禁用置域B bit1；
/// 禁用另置旗标 0x80。
#[test]
fn apply_color_setters_side_effects() {
    let mut colors = TextRuntimeColors::new();
    assert_eq!(colors.color, u32::MAX, "ctor 缺省 -1=白");

    let argb = pack_argb(1.0, 0.5, 0.0, 1.0);
    // 变值 → 写+脏，无域B 位、无旗标位。
    assert_eq!(
        sc::apply_color(&mut colors, argb),
        ColorApplyOutcome {
            written: true,
            domain_b_custom_present: false,
            flag_disabled_applied: false,
            dirty: true,
        }
    );
    assert_eq!(colors.color, argb);
    // 同值 → 完全无副作用。
    assert_eq!(
        sc::apply_color(&mut colors, argb),
        ColorApplyOutcome {
            written: false,
            domain_b_custom_present: false,
            flag_disabled_applied: false,
            dirty: false,
        }
    );

    let hl = pack_argb(1.0, 1.0, 0.5, 1.0);
    assert_eq!(
        sc::apply_highlight(&mut colors, hl),
        ColorApplyOutcome {
            written: true,
            domain_b_custom_present: true,
            flag_disabled_applied: false,
            dirty: true,
        }
    );
    let dis = pack_argb(0.5, 0.5, 0.5, 1.0);
    assert_eq!(
        sc::apply_disabled(&mut colors, dis),
        ColorApplyOutcome {
            written: true,
            domain_b_custom_present: true,
            flag_disabled_applied: true,
            dirty: true,
        }
    );
    assert_eq!(sc::SET_COLOR_FN, 0x6f0a_a210);
    assert_eq!(sc::SET_HIGHLIGHT_FN, 0x6f0a_a280);
    assert_eq!(sc::SET_DISABLED_FN, 0x6f0a_a240);
}

/// ARGB 打包钉值（四 float×255 &0xff → R<<24|G<<16|B<<8|A）。
#[test]
fn pack_argb_pinned_values() {
    assert_eq!(pack_argb(1.0, 1.0, 1.0, 1.0), 0xFFFF_FFFF);
    assert_eq!(pack_argb(0.5, 0.0, 0.0, 1.0), 0x7F00_00FF);
    assert_eq!(pack_argb(0.0, 0.5, 0.0, 0.5), 0x007F_007F);
    assert_eq!(pack_argb(0.0, 0.0, 0.0, 0.0), 0x0);
    // (int) 截断语义：0.4999*255=127.47 → 127。
    assert_eq!(pack_argb(0.4999, 0.0, 0.0, 1.0), 0x7F00_00FF);
}

/// 灰化钉值：亮度式 (R·28+G·151+B·77)>>8 写 RGB 保 A。
#[test]
fn gray_out_pinned_values() {
    // 白→白（255·256>>8=255）。
    assert_eq!(sc::gray_out(0xFFFF_FFFF), 0xFFFF_FFFF);
    // 纯红：255·28>>8=27=0x1B。
    assert_eq!(sc::gray_out(0xFF00_00FF), 0x1B1B_1BFF);
    // 纯绿：255·151>>8=150=0x96。
    assert_eq!(sc::gray_out(0x00FF_00FF), 0x9696_96FF);
    // 纯蓝：255·77>>8=76=0x4C。
    assert_eq!(sc::gray_out(0x0000_FFFF), 0x4C4C_4CFF);
    // 中灰不动。
    assert_eq!(sc::gray_out(0x8080_80FF), 0x8080_80FF);
    // A 通道保留。
    assert_eq!(sc::gray_out(0xFF00_0080), 0x1B1B_1B80);
    assert_eq!(sc::GRAY_OUT_FN, 0x6f0a_9700);
}

/// 槽66 三态挑选真值表（事实⑤ 全组合）。
#[test]
fn state_color_truth_table() {
    let colors = TextRuntimeColors {
        color: 0xFF00_00FF,     // 主色=纯红
        highlight: 0x00FF_00FF, // 高亮=纯绿
        disabled: 0x0000_FFFF,  // 禁用=纯蓝
    };

    // —— 非激活（域A bit1=0）——
    // 旗标 0x80 → 禁用色。
    assert_eq!(
        select_state_color(0, 0, FLAG_DISABLED_APPLIED, &colors),
        StateColorSelection::Disabled { argb: 0x0000_FFFF }
    );
    // 无 0x80 → 主色灰化。
    assert_eq!(
        select_state_color(0, 0, 0, &colors),
        StateColorSelection::Grayed { argb: 0x1B1B_1BFF }
    );

    // —— 激活（域A bit1=1）——
    let a = ACTIVE;
    // 无条件 → 主色。
    assert_eq!(
        select_state_color(a, 0, 0, &colors),
        StateColorSelection::Normal { argb: 0xFF00_00FF }
    );
    // 悬停但无 HIGHLIGHTONMOUSEOVER 旗标 → 主色。
    assert_eq!(
        select_state_color(a | HOVER, 0, 0, &colors),
        StateColorSelection::Normal { argb: 0xFF00_00FF }
    );
    // 旗标+悬停 → 高亮。
    assert_eq!(
        select_state_color(a | HOVER, 0, FLAG_HIGHLIGHT_ON_MOUSEOVER, &colors),
        StateColorSelection::Highlight { argb: 0x00FF_00FF }
    );
    // 旗标无悬停 → 主色。
    assert_eq!(
        select_state_color(a, 0, FLAG_HIGHLIGHT_ON_MOUSEOVER, &colors),
        StateColorSelection::Normal { argb: 0xFF00_00FF }
    );
    // 域B bit1+按下 → 高亮（无需旗标）。
    assert_eq!(
        select_state_color(a | PRESSED, DOMAIN_B_CUSTOM_COLOR_PRESENT, 0, &colors),
        StateColorSelection::Highlight { argb: 0x00FF_00FF }
    );
    // 域B bit1 无按下 → 主色。
    assert_eq!(
        select_state_color(a, DOMAIN_B_CUSTOM_COLOR_PRESENT, 0, &colors),
        StateColorSelection::Normal { argb: 0xFF00_00FF }
    );
    // 按下无域B bit1 → 主色。
    assert_eq!(
        select_state_color(a | PRESSED, 0, 0, &colors),
        StateColorSelection::Normal { argb: 0xFF00_00FF }
    );
    // 两条件并存 → 高亮。
    assert_eq!(
        select_state_color(
            a | HOVER | PRESSED,
            DOMAIN_B_CUSTOM_COLOR_PRESENT,
            FLAG_HIGHLIGHT_ON_MOUSEOVER,
            &colors
        ),
        StateColorSelection::Highlight { argb: 0x00FF_00FF }
    );
    assert_eq!(sc::SLOT66_COLOR_PICK_FN, 0x6f0a_a2d0);
    assert_eq!(DOMAIN_B_CUSTOM_COLOR_PRESENT, 0x2);
    assert_eq!(FLAG_HIGHLIGHT_ON_MOUSEOVER, 0x200);
    assert_eq!(FLAG_DISABLED_APPLIED, 0x80);
}

/// 帧 alpha 字节（SetAlpha FUN_6f09ca50）：门=propagate∨变值；序=写→通知→子链。
#[test]
fn frame_alpha_setalpha_gate_and_replacement() {
    // 同值+不传播 → 完全无操作。
    assert!(sc::set_alpha(0x80, false, 0x80).is_empty());
    // 变值 → 写→通知→子链递归。
    assert_eq!(
        sc::set_alpha(0x40, false, 0x80),
        vec![
            SetAlphaAction::Write { byte: 0x40 },
            SetAlphaAction::Notify,
            SetAlphaAction::PropagateChildren,
        ]
    );
    // 传播=真（同值也走全序——门即序）。
    assert_eq!(
        sc::set_alpha(0x80, true, 0x80),
        vec![
            SetAlphaAction::Write { byte: 0x80 },
            SetAlphaAction::Notify,
            SetAlphaAction::PropagateChildren,
        ]
    );
    // 色低字节＝替换非乘法。
    assert_eq!(sc::apply_frame_alpha(0xFFFF_FFFF, 0x80), 0xFFFF_FF80);
    assert_eq!(sc::apply_frame_alpha(0xFF00_0000, 0x40), 0xFF00_0040);
    assert_eq!(sc::FRAME_ALPHA_OFF, 0xac);
    assert_eq!(sc::SET_ALPHA_FN, 0x6f09_ca50);
    assert_eq!(sc::NOTIFY_ALPHA_CHANGED_SLOT, 0xa4);
    assert_eq!(sc::ALPHA_CHILD_CHAIN_OFF, 0x1c);
}

/// APPLY 门联动：掩码仅 &2 → 恰应用 FontColor（E-0275④ 勘误落的可执行面）。
#[test]
fn apply_gate_font_color_only() {
    use war3::fdf::fields::text_apply::TextDefWrite;
    let seq: Vec<&str> = text_apply_sequence(TextDefWrite {
        mask: 0x2,
        ..TextDefWrite::default()
    })
    .iter()
    .map(|r| r.attr)
    .collect();
    assert_eq!(seq, ["FontColor"]);
}

// ─────────────────────────────────────────────────────────────────────────────
// 八、语料锚（事实⑦ + 资源探针 e0275-fontres；真档缺失=红不跳过）
// ─────────────────────────────────────────────────────────────────────────────

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// `config.txt`（war3.mpq）sha256 锚（e0275-fontres §4）。
const CONFIG_SHA256: &str = "c062b15128ea6f3732fa5f5faae28109d28ca91f1a1a7f17bb94cf73b5dc9286";
/// `UI\war3skins.txt`（war3.mpq）sha256 锚（e0275-fontres §3；与 E-0040 同值互证）。
const WAR3SKINS_SHA256: &str = "f5d6a21259d178023172c0c3f1055cac4c01a39e26d2408b0317658c717e83e4";
/// `Fonts\dfst-m3u.ttf` sha256 锚（E-0040 勘误后候选，font_e0105 同值）。
const DFST_SHA256: &str = "da03874db48b05256fe961f56783f388bd37617eaf1791981fcfb3bbcd73aafb";

fn archive_path(name: &str) -> std::path::PathBuf {
    Path::new(INSTALL).join(name)
}

fn sha_hex(bytes: &[u8]) -> String {
    sha256(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// zh-CN 基准：config.txt LANGID=0x804 + BN 'zhCN' → locale 旗标 1。
#[test]
fn corpus_config_langid_zh_cn() {
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&archive_path("war3.mpq")).expect("war3.mpq 打开失败");
    let config = arch
        .read_file(&crypt, b"config.txt")
        .expect("config.txt 抽取失败");
    assert_eq!(sha_hex(&config), CONFIG_SHA256);
    let text = String::from_utf8(config).expect("config.txt 非 UTF-8");

    // 逐节找 [Game]/[Battle.net] 的 LANGID 行。
    let mut section = String::new();
    let mut game_langid = None;
    let mut bn_langid = None;
    for raw in text.lines() {
        let line = raw.trim_end_matches('\r').trim();
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_owned();
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == "LANGID" {
                match section.as_str() {
                    "Game" => game_langid = Some(v.trim().to_owned()),
                    "Battle.net" => bn_langid = Some(v.trim().to_owned()),
                    _ => {}
                }
            }
        }
    }
    assert_eq!(
        game_langid.as_deref(),
        Some("0x00000804"),
        "[Game] LANGID 钉值（e0275-fontres §4）"
    );
    assert_eq!(bn_langid.as_deref(), Some("'zhCN'"));
    // 基准判定：zh-CN ∈ CJK 集 → locale 旗标 1（不切字体文件，E-0096 终裁①）。
    assert_eq!(CORPUS_LANGID, 0x0804);
    assert_eq!(CORPUS_BN_LANGID, "zhCN");
    assert!(fl::corpus_is_cjk());
    assert!(locale_flag(0x0804));
}

/// war3skins `[Default]` 六键真档锚：全＝Fonts\dfst-m3u.ttf（语料侧注册表取值）。
#[test]
fn corpus_war3skins_default_six_keys() {
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&archive_path("war3.mpq")).expect("war3.mpq 打开失败");
    let skins = arch
        .read_file(&crypt, b"UI\\war3skins.txt")
        .expect("war3skins.txt 抽取失败");
    assert_eq!(sha_hex(&skins), WAR3SKINS_SHA256);
    let text = String::from_utf8(skins).expect("war3skins.txt 非 UTF-8");

    let table = SkinFontTable::parse_default_section(&text);
    assert_eq!(table.entries().len(), 6);
    for key in WAR3SKINS_FONT_KEYS {
        assert_eq!(
            table.get(key),
            Some(WAR3SKINS_DFST_PATH),
            "[Default] {key} 六键同指 dfst（e0275-fontres §3）"
        );
    }
    // 语料侧取值→注册表→MasterFont 双真路 glue 支闭环。
    let mut reg = VersionedNameRegistry::new();
    table.fill_main_registry(&mut reg);
    assert_eq!(
        fl::glue_band_set_font_name("MasterFont", &reg),
        VersionedNameSource::MainRegistry(WAR3SKINS_DFST_PATH.into())
    );
}

/// Fonts\ 六件真档锚：覆盖序来源+长度逐件对合（e0275-fontres §1/§2）+
/// dfst SHA-256（E-0040 互证）+ FDF 名面零在档（恒等开档必 miss）。
#[test]
fn corpus_fonts_six_files_and_identity_miss() {
    let crypt = CryptTable::new();
    let mut war3 = Archive::open(&archive_path("war3.mpq")).expect("war3.mpq 打开失败");
    let mut patch = Archive::open(&archive_path("War3Patch.mpq")).expect("War3Patch.mpq 打开失败");

    // 覆盖序来源（§2）：patch 覆盖 DFHeiMd/dffn_b31；余四件 war3.mpq。
    let from_patch = ["Fonts\\DFHeiMd.ttf", "Fonts\\dffn_b31.ttf"];
    let mut inventory_files: Vec<&str> = Vec::new();
    for (name, len) in CORPUS_FONTS_FILES {
        let arch: &mut Archive = if from_patch.contains(&name) {
            &mut patch
        } else {
            &mut war3
        };
        let data = arch
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{name} 抽取失败: {e:?}"));
        assert_eq!(
            data.len() as u64,
            len,
            "{name} 解出长度对合 e0275-fontres §2"
        );
        if name == "Fonts\\dfst-m3u.ttf" {
            assert_eq!(sha_hex(&data), DFST_SHA256, "dfst SHA-256 对合 E-0040");
        }
        inventory_files.push(name);
    }
    assert_eq!(inventory_files.len(), 6);

    // FDF/config 名面四名零在档 → 恒等开档必 miss（§1 断言③）。
    let inventory = FontInventory::new(&inventory_files);
    for name in [
        "MasterFont",
        "EscMenuTextFont",
        "InfoPanelTextFont",
        "ChatFont",
    ] {
        assert!(
            !inventory.contains(name),
            "{name} 不得在 Fonts\\ 档面（恒等开档 miss 前提）"
        );
        assert_eq!(
            fl::fdf_frame_font_face(name, &inventory),
            MenuTextFontFace::FallbackChain {
                missed: name.into()
            }
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 九、E-0294 事实①：色值表勘正（DAT_6fb69420/24/28＝FontColor 三色族+两色对）
// ─────────────────────────────────────────────────────────────────────────────

/// 三色族定值+分量解码（R<<24|G<<16|B<<8|A——E-0275④ 字节序）+两色对选择。
#[test]
fn ss_fontcolor_family_and_pairs_e0294() {
    use war3::glue::cases::replay_saved_score as rss;

    assert_eq!(
        sc::SS_FONTCOLOR_TABLE_ADDR,
        0x6fb6_9420,
        "表基=e0275② 曾读「安装环键名表」址（e0294 勘正）"
    );
    // 定值（read_bytes，e0294a/b）。
    assert_eq!(sc::SS_FONTCOLOR_WHITE, 0xFFFF_FFFF);
    assert_eq!(sc::SS_FONTCOLOR_WARM_WHITE, 0xFFEE_CC48);
    assert_eq!(sc::SS_FONTCOLOR_GOLD, 0xFFFF_DB47);
    // 分量解码（摘要行口径：白 R255 G255 B255 A255／暖白 R255 G238 B204
    // A72／金 R255 G255 B219 A71——e0294.md 金行组件注记勘正候选见其
    // 消费注记）。
    let comps = |v: u32| [v >> 24, v >> 16 & 0xff, v >> 8 & 0xff, v & 0xff];
    assert_eq!(comps(sc::SS_FONTCOLOR_WHITE), [0xff, 0xff, 0xff, 0xff]);
    assert_eq!(
        comps(sc::SS_FONTCOLOR_WARM_WHITE),
        [0xff, 0xee, 0xcc, 0x48],
        "暖白 A=72 半透明"
    );
    assert_eq!(
        comps(sc::SS_FONTCOLOR_GOLD),
        [0xff, 0xff, 0xdb, 0x47],
        "金 A=71（摘要行 R=0xff G=0xff B=0xdb A=0x47）"
    );
    // 白＝APPLY 打包式（E-0275④）全 1 输出对合——同格式族。
    assert_eq!(pack_argb(1.0, 1.0, 1.0, 1.0), sc::SS_FONTCOLOR_WHITE);
    // 安装环选中对（事实①：bVar2→金 : 白）。
    assert_eq!(sc::ss_install_ring_color(true), sc::SS_FONTCOLOR_GOLD);
    assert_eq!(sc::ss_install_ring_color(false), sc::SS_FONTCOLOR_WHITE);
    // 站体常态对（事实①：station+0x2c==0→白 : 暖白）。
    assert_eq!(sc::ss_station_body_color(true), sc::SS_FONTCOLOR_WHITE);
    assert_eq!(
        sc::ss_station_body_color(false),
        sc::SS_FONTCOLOR_WARM_WHITE
    );
    // 环体/站体域锚对合（face_load 同体）。
    assert_eq!(rss::SS_STATION_RING_FN, fl::CONTROL_INSTALL_RING_FN);
}

// ─────────────────────────────────────────────────────────────────────────────
// 十、E-0294 事实②：SS 站带装配环（FUN_6f2b52a0 八站静态形+双环步序）
// ─────────────────────────────────────────────────────────────────────────────

/// 八站静态表+站记录消费面域+装配步序（首环 max+八站安装+四色站+尾设字）。
#[test]
fn ss_station_ring_static_shape_e0294() {
    use war3::glue::cases::replay_saved_score as rss;
    use war3::glue::cases::replay_saved_score::SsRingStep;

    // 环体/站取器锚：与 face_load 安装环同体；站取器与 E-0194 拆除族逐玩家
    // 清理同体（一体两消费）。
    assert_eq!(rss::SS_STATION_RING_FN, 0x6f2b_52a0);
    assert_eq!(rss::SS_RING_BODY_SPAN, 0x538, "1336B/32 块");
    assert_eq!(
        rss::SS_STATION_ACCESSOR_FN,
        war3::glue::teamcolor::targets::PLAYER_CLEAN_INNER_VA,
        "站取器=拆除族逐玩家清理同体（idx*0x6c+*(this+0x1a4)）"
    );
    // 站记录消费面域（0x6cB 带四域；全布局未取=e0294 未决③）。
    assert_eq!(rss::SS_STATION_RECORD_STRIDE, 0x6c);
    assert_eq!(rss::SS_STATION_TABLE_OFF, 0x1a4);
    assert_eq!(rss::SS_STATION_DESC_ID_OFF, 0x0);
    assert_eq!(rss::SS_STATION_INDEX_OFF, 0x10);
    assert_eq!(rss::SS_STATION_COLOR_GATE_OFF, 0x2c);
    assert_eq!(rss::SS_STATION_FRAMES_OFF, 0x5c);
    assert_eq!(rss::SS_STATION_FRAME_SLOTS, 5);
    assert_eq!(rss::SS_HOST_TABLE_OFFS, [0x1b0, 0x230, 0x23c, 0x248]);

    // 八站 MasterFont 站址逐值；色站恰 4（第 2/4/6/8 站后随，0 基 1/3/5/7）。
    let sites: [u32; 8] = rss::SS_RING_STATIONS.map(|s| s.masterfont_site);
    assert_eq!(
        sites,
        [
            0x6f2b_5442,
            0x6f2b_549b,
            0x6f2b_5524,
            0x6f2b_557e,
            0x6f2b_5607,
            0x6f2b_5661,
            0x6f2b_56da,
            0x6f2b_5730,
        ]
    );
    let color_stations: Vec<usize> = rss::SS_RING_STATIONS
        .iter()
        .filter(|s| s.color_push_sites.is_some())
        .map(|s| s.index)
        .collect();
    assert_eq!(color_stations, [1, 3, 5, 7]);
    // 金/白 PUSH 站址对（首/末对逐值）。
    assert_eq!(
        rss::SS_RING_STATIONS[1].color_push_sites,
        Some([0x6f2b_547e, 0x6f2b_54d8])
    );
    assert_eq!(
        rss::SS_RING_STATIONS[7].color_push_sites,
        Some([0x6f2b_5713, 0x6f2b_5769])
    );
    // 静态计数：配置高×16（每站双读）/缩放×8/站取器×2（双环）/尾设字×1。
    assert_eq!(rss::SS_RING_CONFIG_HEIGHT_READS, 16);
    assert_eq!(rss::SS_RING_SCALE_CALLS, 8);
    assert_eq!(rss::SS_RING_ACCESSOR_CALLS, 2);
    assert_eq!(rss::SS_RING_TAIL_SETTEXT_SITE, 0x6f2b_577f);

    // 装配步序：首环 max+八站安装+四色站（金/白按 selected）+尾设字×1。
    let plan = rss::ss_station_ring_static_plan(&[true, false, false, true], Some(3));
    assert!(matches!(plan.first(), Some(SsRingStep::MaxTrackDomains)));
    let installs: Vec<usize> = plan
        .iter()
        .filter_map(|s| match s {
            SsRingStep::StationFontInstall { station } => Some(*station),
            _ => None,
        })
        .collect();
    assert_eq!(installs, [0, 1, 2, 3, 4, 5, 6, 7]);
    let colors: Vec<u32> = plan
        .iter()
        .filter_map(|s| match s {
            SsRingStep::ColorApply { argb } => Some(*argb),
            _ => None,
        })
        .collect();
    assert_eq!(
        colors,
        [
            sc::SS_FONTCOLOR_GOLD,
            sc::SS_FONTCOLOR_WHITE,
            sc::SS_FONTCOLOR_WHITE,
            sc::SS_FONTCOLOR_GOLD,
        ],
        "四色站金/白=selected 逐站择一"
    );
    assert_eq!(plan.len(), 1 + 8 + 4 + 1);
    assert!(matches!(
        plan.last(),
        Some(SsRingStep::TailIndexSetText { slot: 3 })
    ));
    // 首槽 i==0 无设字（文本在建帧期已有——e0294 未决④）。
    let plan0 = rss::ss_station_ring_static_plan(&[], None);
    assert!(plan0
        .iter()
        .all(|s| !matches!(s, SsRingStep::TailIndexSetText { .. })));
}

// ─────────────────────────────────────────────────────────────────────────────
// 十一、E-0294 事实③：站体产串链（FUN_6f2a2540 截断+省略号+显隐+负结论）
// ─────────────────────────────────────────────────────────────────────────────

/// 站体产串链锚+文本面三态（门/钳制/截断环/省略号）+显隐+零按名取串负结论。
#[test]
fn ss_station_text_produce_e0294() {
    use war3::glue::cases::replay_saved_score as rss;
    use war3::glue::cases::replay_saved_score::{
        ss_station_text_produce, ss_station_visibility, SsStationText, SsStationVisibility,
    };

    // 域锚：站体=安装环 caller 之二；产串链族。
    assert_eq!(rss::SS_STATION_BODY_FN, 0x6f2e_fb20);
    assert_eq!(
        fl::CONTROL_INSTALL_RING_CALLERS,
        [0x6f2e_7ed0, rss::SS_STATION_BODY_FN]
    );
    assert_eq!(rss::SS_TEXT_PRODUCE_FN, 0x6f2a_2540);
    assert_eq!(
        rss::SS_TEXT_PRODUCE_PARAM_BITS,
        0x3dee_147b,
        "≈0.465f 未决①"
    );
    assert_eq!(rss::SS_TEXT_PRODUCE_BUF_CAP, 0x104);
    assert_eq!(rss::SS_LINE_WRAP_FN, 0x6f2a_2300);
    assert_eq!(rss::SS_MEASURE_WIDTH_FN, 0x6f17_fa90);
    assert_eq!(rss::SS_ELLIPSIS_LITERAL_VA, 0x6f97_4f6c);
    assert_eq!(rss::SS_ELLIPSIS, "...");
    assert_eq!(rss::SS_TRUNCATION_MAX_STEPS, 3);
    assert_eq!(rss::SS_PLAYER_ROW_NAME_FORMAT, "ScoreScreenPlayer%s");
    assert_eq!(rss::CTEXTFRAME_GETTEXT_INTERN_FN, 0x6f0a_99a0);
    assert!(
        !rss::SS_DOMAIN_USES_GETSTR_PRIMITIVE,
        "SS 域零 FUN_6f090b00 负结论（安装环/站体/tab 体）"
    );

    // —— 文本面三态（体序转录；测宽核未决①=显式输入）——
    // 空名门/测宽零/游标终值 0 → Empty。
    assert_eq!(
        ss_station_text_produce("", 9, 5, 9, 0x104, &[]),
        SsStationText::Empty
    );
    assert_eq!(
        ss_station_text_produce("Player", 0, 5, 9, 0x104, &[]),
        SsStationText::Empty
    );
    assert_eq!(
        ss_station_text_produce("Player", 9, 0, 9, 0x104, &[]),
        SsStationText::Empty
    );
    // 格式化长 ≤ 游标终值 → EmptyByClamp（Ordinal_501 空串支）。
    assert_eq!(
        ss_station_text_produce("Player", 9, 9, 9, 0x104, &[]),
        SsStationText::EmptyByClamp
    );
    // 基本拷贝：游标 5 < 名长 → 5 字节+省略号（拷贝源=原始名）。
    assert_eq!(
        ss_station_text_produce("PlayerName", 9, 5, 10, 0x104, &[]),
        SsStationText::Truncated {
            bytes: b"Playe...".to_vec()
        }
    );
    // 容量钳制：capacity(4) <= 游标(9) → copy capacity-1=3。
    assert_eq!(
        ss_station_text_produce("PlayerName", 9, 9, 10, 4, &[]),
        SsStationText::Truncated {
            bytes: b"Pla...".to_vec()
        }
    );
    // copy_len==1 → 截断环不入（入环条件 copy_len>1）。
    assert_eq!(
        ss_station_text_produce("PlayerName", 9, 1, 10, 0x104, &[0]),
        SsStationText::Truncated {
            bytes: b"P...".to_vec()
        }
    );
    // 截断环：回退位清零（C 串 NUL 语义=最前清零位生效）。
    assert_eq!(
        ss_station_text_produce("PlayerName", 9, 8, 10, 0x104, &[6]),
        SsStationText::Truncated {
            bytes: b"Player...".to_vec()
        }
    );
    assert_eq!(
        ss_station_text_produce("PlayerName", 9, 8, 10, 0x104, &[7, 6, 5]),
        SsStationText::Truncated {
            bytes: b"Playe...".to_vec()
        },
        "三位回退 [7,6,5] → 最前位 5 生效"
    );
    assert_eq!(
        ss_station_text_produce("PlayerName", 9, 8, 10, 0x104, &[6, 1, 5]),
        SsStationText::Truncated {
            bytes: b"P...".to_vec()
        },
        "位≤1 即断：位 1 已清零后停（≤3 位内）"
    );

    // —— 显隐+序号设字（station+0x10 门）——
    assert_eq!(ss_station_visibility(-1), SsStationVisibility::Hidden);
    assert_eq!(
        ss_station_visibility(2),
        SsStationVisibility::Shown {
            slot_text: "3".into()
        },
        "设字=+0x10+1（「%d」纯数字序号）"
    );
    assert_eq!(
        ss_station_visibility(0),
        SsStationVisibility::Shown {
            slot_text: "1".into()
        }
    );
}
