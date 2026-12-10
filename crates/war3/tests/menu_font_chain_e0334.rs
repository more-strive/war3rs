//! E-0334 增补（MENU-EV9，2026-12-08）纯消费写码窗（MENU-FONT-W）集成验收套件。
//!
//! - 权威面：`docs/evidence/e0334.md`「增补（MENU-EV9）」§A/§B/§C/§D（R130）。
//! - 验收向量双摘要（均作 LF 归一 SHA-256 身份钉并机械解析）：
//!   1. `evidence/summaries/menu-ev9-static-corpus.txt`（36/36 PASS，sha256 `b6d2a2db…c509e9b5`）；
//!   2. `evidence/summaries/menu-ev9-emu.txt`（28/28 PASS，sha256 `1fed295e…bf4bd8f3`）。
//! - 探针源：`evidence/parsers/menu-ev9-static-corpus.py`、`evidence/parsers/menu-ev9-emu.py`。
//! - 声明：全部钉值机械引用自双摘要与真 MPQ 语料，消费窗零 REA job、零 War3.exe、零视觉推断。
//!
//! 测试结构：
//! - T1：双摘要 LF 归一 SHA-256 身份钉＋自检计数＋28 宿主 / 43 站清单逐项机械对拍；
//! - T2：MF-1 E1（`FUN_6f2b7040` 三支＋`FUN_6f0959a0` 四门）与 E2（`StandardFrameTemplate`
//!   屏根分支 2 Y=600 `0x3c75c290`/Y=768 `0x3c733334`、`EditTextHeight` 分支 1 压倒、
//!   `apply[10]` 序、裸根分支 4 `0x3c449ba6`）；
//! - T3：MF-2 真 MPQ `EffectChain` 读取 `UI\MiscUI.txt`（`War3Patch.mpq` 6348B sha256 钉＋
//!   `[Misc]`/`[ChatFonts]` 5 档/`[FontHeights]` 15 键）＋`FUN_6f2a1f40` E4 四支＋HUD 划界；
//! - T4：MF-3 两记核心勘误（`DAT_6fbb9ca8 = FUN_6f2b7040`、E3 槽 0/1 覆写）＋无名代码建帧两路分流；
//! - T5：真 FDF 语料端到端（屏 3 `GamePortEditBox` / 屏 8 `PlayerNameEditBox` Y=600 & Y=768 字号＋
//!   `EditTextHeight` 压倒＋屏 11 `ChatEditBox` `FUN_6f2a1f40` 换接＋裸根合成树退落 `0.012f`）；
//! - T6（`#[cfg(feature = "fontraster")]`）：真字体图集出字面验证（版本串 `1.27.0.52240` @ 15px
//!   与 `CTitle` @ 12px 走 dfst `bit31` 槽；屏 11 `ChatEditBox` 偏好 `0x4e=0/9` 走 dfst、`0x4e=2` 走 FRIZQT）。
//! - T7（2026-12-09 MENU-W10 续窗）：屏 9 地图列表行字号绑定链（`MapListBoxItem=0.013`／
//!   `MapListBoxMaxPlayers`——E-0317 补事实④×MENU-EV9 §B.1/EV10 §3 复钉）；
//! - T8（`#[cfg(feature = "fontraster")]`）：屏 9 行类I 显式 Skin 通道 face 路由
//!   （`master_font_skin_face_view`→dfst `bit31` 槽）。
//! - T9/T10（2026-12-09 MENU-CHAT-FONTS-W）：`[ChatFonts]` 五档 face 档位映射＋
//!   生效 MPQ 五档字节面（len+sha256 EV11 §A.4 钉＋format-4 cmap 区分码点 gid
//!   EV11 §A.5 钉——双份标定 MATCH 复钉）；
//! - T11（`#[cfg(feature = "fontraster")]`）：五档真 face 发射键族身份＋同码点五
//!   face 独立度量/栅格＋切档重入不重打包（MENU-EV10 契约①/EV11 契约①——
//!   字体身份入图集缓存键）。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::fdf::{
    self,
    cframe::{def_node_from_tree, FrameArena, FrameId},
    dfa::Dfa,
    layout::LayoutRect,
    tree::{Definitions, FrameTree, TreeCompiler},
    value::ValueFaces,
};
use war3::font::chain::{FontHandle, FontHeightSelection};
use war3::font::face_load::VersionedNameRegistry;
use war3::font::misc_ui::{
    resolve_chat_font_default_skin, resolve_chat_font_from_registry, MiscUiConfig,
    CHAT_FONT_RESOLVE_CALLERS_7, CORPUS_CHAT_FONTS_5, CORPUS_FONT_HEIGHTS_15, CORPUS_FONT_TEXTURE,
    EDITBOX_SET_FONT_8_CALLERS_4, HUD_CHAT_EDITBOX_SPEC, HUD_CHAT_EDIT_BAR_LABEL_COLOR_ARGB,
    HUD_CHAT_EDIT_BAR_VT, HUD_CHAT_EDIT_BOX_VT, MAP_LIST_ROW_ITEM_HEIGHT_KEY,
    MAP_LIST_ROW_ITEM_HEIGHT_UI, MAP_LIST_ROW_MAX_PLAYERS_HEIGHT_KEY, MISCUI_PATCH_LEN,
    MISCUI_PATCH_SHA256, MISCUI_PATH, MISC_SLOT_0D_FILES, SCREEN11_CHAT_EDITBOX_SPEC,
};
use war3::font::screen_root_chain::{
    apply10_editbox_font_resolve, apply_frame_font_6f0959a0, callback_6f2b7040,
    inherits_copy_frame_font, resolve_editbox_font_height, route_unnamed_code_frame,
    screen_inherits_standard_frame_template, screen_root_quantized_height_ui, CodeTextFrameClass,
    DefaultFontSlotsState, FrameFontDef, UnnamedCodeFrameRoute, BARE_ROOT_DEFAULT_HEIGHT_BITS,
    BATTLENET_FRAME_TEMPLATE_ROOTS_2, CTEXTFRAME_CLASS1_HOSTS, CTEXTFRAME_CLASS1_SITES,
    CTEXTFRAME_CLASS2_HOSTS, CTEXTFRAME_CLASS2_SITES, CTEXTFRAME_CLASS3_HOSTS,
    CTEXTFRAME_CLASS3_SITES, CTEXTFRAME_CREATE_HOSTS_28, CTEXTFRAME_CREATE_HOST_COUNT,
    CTEXTFRAME_CREATE_SITE_COUNT, CTEXTFRAME_CTOR_CALLERS_3, CTEXTFRAME_FACTORY_HOSTS,
    CTEXTFRAME_FACTORY_SITES, CTEXTFRAME_UNNAMED_PARENT_CHAIN_SITES,
    EDITBOX_SET_TEXT_HEIGHT_CALLERS_1, ERRATUM1_HOOK_REF_COUNT, ERRATUM1_HOOK_STATICALLY_INSTALLED,
    ERRATUM1_SKIN_CALLBACK_FN, ERRATUM1_SKIN_CALLBACK_SHA256, ERRATUM2_SLOT_LOAD_CALLERS_4,
    FRIZQT_SOLE_EXCEPTION_CALLERS_3, SET_FONT_HEIGHT_CALLERS_11,
    STANDARD_FRAME_TEMPLATE_HEIGHT_BITS, STANDARD_FRAME_TEMPLATE_LOCAL_ROOTS_11,
    STDROOT_HEIGHT_600_BITS, STDROOT_HEIGHT_768_BITS,
};
use war3::font::WAR3SKINS_DFST_PATH;
use war3::glue::widgets::EditBoxState;
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::lan::{LanChatroomState, LanJoinState};
use war3::menuflow::options_widgets::OptionsWidgetsState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::objdb::EffectChain;
use war3::pe::PeImage;
use war3::prefs::RuntimePreferences;
use war3::render::frameui::{
    layout_px_rects_with_widgets, resolve_editbox_font_height_in_tree, WidgetRenderOverlay,
};

const STATIC_SUMMARY_REL: &str = "evidence/summaries/menu-ev9-static-corpus.txt";
const STATIC_SUMMARY_SHA256_LF: &str =
    "b6d2a2db0d70f50b3e6a3b8955ad6b470b0e5fb9318c8d41296c8955c509e9b5";

const EMU_SUMMARY_REL: &str = "evidence/summaries/menu-ev9-emu.txt";
const EMU_SUMMARY_SHA256_LF: &str =
    "1fed295e0c40f219bc4c85269e38d868e9cc7dffe6a2b388bebf525ebf4bd8f3";

const CORPUS_REL: &str = "testdata/WarcraftIIIFrozenThrone";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("repo root")
        .to_path_buf()
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn read_summary_lf(rel: &str) -> String {
    let raw = std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    let lf: Vec<u8> = raw.into_iter().filter(|&b| b != b'\r').collect();
    String::from_utf8(lf).unwrap_or_else(|e| panic!("utf8 {rel}: {e}"))
}

fn find_check_line<'a>(summary: &'a str, tag: &str) -> &'a str {
    let needle = format!("[PASS] {tag}：");
    summary
        .lines()
        .find(|l| l.trim_start().starts_with(&needle))
        .unwrap_or_else(|| panic!("摘要缺少检查行 {needle}"))
}

fn extract_hex_u32_after(line: &str, marker: &str) -> u32 {
    let pos = line
        .find(marker)
        .unwrap_or_else(|| panic!("行内缺标记 {marker:?}: {line}"));
    let rest = &line[pos + marker.len()..];
    let rest = rest
        .strip_prefix("0x")
        .or_else(|| rest.strip_prefix("0X"))
        .unwrap_or(rest);
    let digits: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    assert!(!digits.is_empty(), "标记 {marker:?} 后无十六进制数: {line}");
    u32::from_str_radix(&digits, 16)
        .unwrap_or_else(|e| panic!("解析 0x{digits} 失败 ({line}): {e}"))
}

fn extract_single_quoted<'a>(line: &'a str, after: &str) -> &'a str {
    let pos = line
        .find(after)
        .unwrap_or_else(|| panic!("行内缺标记 {after:?}: {line}"));
    let rest = &line[pos + after.len()..];
    let q0 = rest
        .find('\'')
        .unwrap_or_else(|| panic!("缺开单引号: {line}"));
    let inner = &rest[q0 + 1..];
    let q1 = inner
        .find('\'')
        .unwrap_or_else(|| panic!("缺闭单引号: {line}"));
    &inner[..q1]
}

fn unescape_python_repr_single_backslash(s: &str) -> String {
    s.replace("\\\\", "\\")
}

// ─────────────────────────────────────────────────────────────────────────────
// T1：双摘要 LF 归一 SHA-256 身份钉＋自检计数＋28 宿主 / 43 站清单逐项对拍
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t1_dual_summaries_sha256_and_28_hosts_43_sites_census() {
    let static_txt = read_summary_lf(STATIC_SUMMARY_REL);
    assert_eq!(
        hex(&sha256(static_txt.as_bytes())),
        STATIC_SUMMARY_SHA256_LF,
        "menu-ev9-static-corpus.txt LF 归一 sha256 钉"
    );
    let static_pass = static_txt
        .lines()
        .filter(|l| l.trim_start().starts_with("[PASS] "))
        .count();
    let static_fail = static_txt
        .lines()
        .filter(|l| l.trim_start().starts_with("[FAIL] "))
        .count();
    assert_eq!(static_pass, 36);
    assert_eq!(static_fail, 0);
    assert!(static_txt.contains("-- 自检 36/36 PASS"));

    let emu_txt = read_summary_lf(EMU_SUMMARY_REL);
    assert_eq!(
        hex(&sha256(emu_txt.as_bytes())),
        EMU_SUMMARY_SHA256_LF,
        "menu-ev9-emu.txt LF 归一 sha256 钉"
    );
    let emu_pass = emu_txt
        .lines()
        .filter(|l| l.trim_start().starts_with("[PASS] "))
        .count();
    let emu_fail = emu_txt
        .lines()
        .filter(|l| l.trim_start().starts_with("[FAIL] "))
        .count();
    assert_eq!(emu_pass, 28);
    assert_eq!(emu_fail, 0);
    assert!(emu_txt.contains("-- 自检 28/28 PASS"));

    // 机械解析静态摘要尾部 28 宿主 43 站分类明细表，与产品常量 CTEXTFRAME_CREATE_HOSTS_28 逐行对拍
    let table_marker = "### 全 .text FUN_6f0a9560 28 宿主 43 站分类明细";
    let table_start = static_txt
        .find(table_marker)
        .expect("摘要含 28 宿主 43 站分类明细表");
    let mut parsed_hosts: Vec<(u32, CodeTextFrameClass, Vec<u32>)> = Vec::new();
    for line in static_txt[table_start + table_marker.len()..].lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("--") {
            continue;
        }
        let va_str = trimmed
            .strip_prefix("0x")
            .and_then(|s| s.split_whitespace().next())
            .unwrap_or_else(|| panic!("非法宿主行: {trimmed}"));
        let host_va = u32::from_str_radix(va_str, 16).expect("host va hex");
        let b0 = trimmed.find('[').expect("[");
        let b1 = trimmed.find(']').expect("]");
        let class = match &trimmed[b0 + 1..b1] {
            "类I-显式Skin" => CodeTextFrameClass::Class1ExplicitSkin,
            "类II-控件内建父链" => CodeTextFrameClass::Class2WidgetInnerParentChain,
            "类III-裸建帧父链" => CodeTextFrameClass::Class3BareHostParentChain,
            "工厂壳" => CodeTextFrameClass::FactoryShell,
            other => panic!("未知分类标签: {other}"),
        };
        let colon = trimmed.find(": ").expect(": ");
        let sites: Vec<u32> = trimmed[colon + 2..]
            .split(", ")
            .map(|tok| {
                let hex_part = tok
                    .strip_prefix("0x")
                    .and_then(|s| s.split('(').next())
                    .unwrap_or_else(|| panic!("非法站点 token: {tok}"));
                u32::from_str_radix(hex_part, 16).expect("site va hex")
            })
            .collect();
        parsed_hosts.push((host_va, class, sites));
    }
    assert_eq!(parsed_hosts.len(), CTEXTFRAME_CREATE_HOST_COUNT);
    assert_eq!(parsed_hosts.len(), CTEXTFRAME_CREATE_HOSTS_28.len());
    let mut total_sites = 0usize;
    for (parsed, entry) in parsed_hosts.iter().zip(CTEXTFRAME_CREATE_HOSTS_28.iter()) {
        assert_eq!(parsed.0, entry.host_va, "宿主 VA 逐项对拍");
        assert_eq!(parsed.1, entry.class, "宿主分类逐项对拍 0x{:08x}", parsed.0);
        assert_eq!(
            parsed.2.as_slice(),
            entry.sites,
            "宿主站址逐项对拍 0x{:08x}",
            parsed.0
        );
        total_sites += parsed.2.len();
    }
    assert_eq!(total_sites, CTEXTFRAME_CREATE_SITE_COUNT);
    assert_eq!(
        CTEXTFRAME_CLASS1_HOSTS
            + CTEXTFRAME_CLASS2_HOSTS
            + CTEXTFRAME_CLASS3_HOSTS
            + CTEXTFRAME_FACTORY_HOSTS,
        28
    );
    assert_eq!(
        CTEXTFRAME_CLASS1_SITES
            + CTEXTFRAME_CLASS2_SITES
            + CTEXTFRAME_CLASS3_SITES
            + CTEXTFRAME_FACTORY_SITES,
        43
    );
    assert_eq!(
        CTEXTFRAME_CLASS2_SITES + CTEXTFRAME_CLASS3_SITES,
        CTEXTFRAME_UNNAMED_PARENT_CHAIN_SITES
    );
    assert_eq!(CTEXTFRAME_CTOR_CALLERS_3.len(), 3);
}

// ─────────────────────────────────────────────────────────────────────────────
// T2：MF-1 E1（回调/四门）与 E2（屏根分支 2 / EditTextHeight 压倒 / 裸根 0.012f）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t2_mf1_screen_root_inheritance_and_edittextheight_override() {
    let static_txt = read_summary_lf(STATIC_SUMMARY_REL);
    let emu_txt = read_summary_lf(EMU_SUMMARY_REL);

    // 机械解析 E1/E2 预期值
    let e1_inst = find_check_line(&emu_txt, "E1.install_9ca8");
    let installed_fn = extract_hex_u32_after(e1_inst, "[0x6fbb9ca8]=");
    assert_eq!(installed_fn, ERRATUM1_SKIN_CALLBACK_FN);

    let e1_hit = find_check_line(&emu_txt, "E1.cb_hit");
    let expected_dfst =
        unescape_python_repr_single_backslash(extract_single_quoted(e1_hit, "命中："));
    assert_eq!(expected_dfst, WAR3SKINS_DFST_PATH);

    let e2_600 = find_check_line(&emu_txt, "E2.chain_600_stdroot");
    let bits_600 = extract_hex_u32_after(e2_600, "0.6f)=");
    assert_eq!(bits_600, STDROOT_HEIGHT_600_BITS);

    let e2_768 = find_check_line(&emu_txt, "E2.chain_768_quantized");
    let bits_768 = extract_hex_u32_after(e2_768, "(0x");
    assert_eq!(bits_768, STDROOT_HEIGHT_768_BITS);

    let e2_eth = find_check_line(&emu_txt, "E2.eth_override");
    let bits_eth = extract_hex_u32_after(e2_eth, "0.018f (");
    assert_eq!(bits_eth, 0.018f32.to_bits());

    let e2_bare = find_check_line(&emu_txt, "E2.bare_root_012");
    let bits_bare = extract_hex_u32_after(e2_bare, "0.012f (");
    assert_eq!(bits_bare, BARE_ROOT_DEFAULT_HEIGHT_BITS);

    // E1 回调三支＋四门组合对拍
    let mut skin = VersionedNameRegistry::new();
    skin.insert_main("MasterFont", &expected_dfst);
    assert_eq!(
        callback_6f2b7040("MasterFont", &skin),
        (expected_dfst.clone(), true)
    );
    assert_eq!(
        callback_6f2b7040("MissingKey", &skin),
        (String::new(), true)
    );
    assert_eq!(callback_6f2b7040("", &skin), (String::new(), false));

    let tpl = FrameFontDef::standard_frame_template();
    let root_def = inherits_copy_frame_font(&tpl);
    let dec1_ff1 = apply_frame_font_6f0959a0(&root_def, true, &skin).expect("dec1_ff1");
    assert_eq!(dec1_ff1.font_name, expected_dfst);
    assert_eq!(
        dec1_ff1.height_ui.to_bits(),
        STANDARD_FRAME_TEMPLATE_HEIGHT_BITS
    );
    assert!(dec1_ff1.used_skin_callback);

    let mut dec0 = root_def.clone();
    dec0.decorate_file_names = false;
    let dec0_ff1 = apply_frame_font_6f0959a0(&dec0, true, &skin).expect("dec0_ff1");
    assert_eq!(dec0_ff1.font_name, "MasterFont");
    assert!(!dec0_ff1.used_skin_callback);

    let mut ff0 = root_def.clone();
    ff0.has_frame_font = false;
    assert!(apply_frame_font_6f0959a0(&ff0, true, &skin).is_none());

    let cb0 = apply_frame_font_6f0959a0(&root_def, false, &skin).expect("cb0");
    assert_eq!(cb0.font_name, "MasterFont");
    assert!(!cb0.used_skin_callback);

    // E2 场景 A (Y=600) / A' (Y=768) / D (EditTextHeight=0.018 压倒) / C (裸根 0.012f)
    let (px600, h600) = screen_root_quantized_height_ui(0.015, 600.0);
    assert_eq!(px600, 15);
    assert_eq!(h600.to_bits(), bits_600);

    let (px768, h768) = screen_root_quantized_height_ui(0.015, 768.0);
    assert_eq!(px768, 19);
    assert_eq!(h768.to_bits(), bits_768);
    assert_ne!(h768.to_bits(), 0.015f32.to_bits());

    let (sel_600, got_600) = resolve_editbox_font_height(0.0, Some(0.015), 600.0);
    assert_eq!(
        sel_600,
        FontHeightSelection::FromHandle {
            handle: FontHandle::new(1),
            height: h600,
        }
    );
    assert_eq!(got_600.to_bits(), bits_600);

    let (sel_eth, got_eth) = resolve_editbox_font_height(0.018, Some(0.015), 768.0);
    assert_eq!(sel_eth, FontHeightSelection::OwnFrame(0.018));
    assert_eq!(got_eth.to_bits(), bits_eth);

    // apply[10] 序：bit 0x20 EditTextHeight 先于 EditTextFrame；EditTextFrame 不覆写 +0x34
    let (s34, own_hdl_req, sel_apply10) =
        apply10_editbox_font_resolve(Some(0.018), Some(0.015), None, Some(0.015), 600.0);
    assert_eq!(s34.to_bits(), bits_eth);
    assert_eq!(own_hdl_req, Some(0.015));
    assert_eq!(sel_apply10, FontHeightSelection::OwnFrame(0.018));

    let (sel_bare, got_bare) = resolve_editbox_font_height(0.0, None, 600.0);
    assert_eq!(sel_bare, FontHeightSelection::DefaultSlot { height: 0.012 });
    assert_eq!(got_bare.to_bits(), bits_bare);

    // S1 静态计数钉
    let _ = find_check_line(&static_txt, "S1.std_roots_11");
    assert_eq!(STANDARD_FRAME_TEMPLATE_LOCAL_ROOTS_11.len(), 11);
    assert_eq!(BATTLENET_FRAME_TEMPLATE_ROOTS_2.len(), 2);
    assert_eq!(EDITBOX_SET_TEXT_HEIGHT_CALLERS_1, [0x6f09_3965]);
    assert_eq!(SET_FONT_HEIGHT_CALLERS_11.len(), 11);
    assert_eq!(EDITBOX_SET_FONT_8_CALLERS_4.len(), 4);
    assert!(screen_inherits_standard_frame_template(2));
    assert!(screen_inherits_standard_frame_template(3));
    assert!(screen_inherits_standard_frame_template(8));
    assert!(!screen_inherits_standard_frame_template(0));
    assert!(!screen_inherits_standard_frame_template(11));
}

// ─────────────────────────────────────────────────────────────────────────────
// T3：MF-2 `UI\MiscUI.txt` 真 MPQ 生效链读＋`FUN_6f2a1f40` E4 四支＋HUD 划界
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t3_mf2_miscui_effective_chain_and_fun_6f2a1f40_and_hud_boundary() {
    let static_txt = read_summary_lf(STATIC_SUMMARY_REL);
    let emu_txt = read_summary_lf(EMU_SUMMARY_REL);

    // 1. 机械核静态摘要 S2.miscui_sha 与 E4 四支预期
    let s2_sha_line = find_check_line(&static_txt, "S2.miscui_sha");
    let sha_pos = s2_sha_line.find("sha=").expect("sha=");
    let pinned_miscui_sha = &s2_sha_line[sha_pos + 4..sha_pos + 4 + 64];
    assert_eq!(pinned_miscui_sha, MISCUI_PATCH_SHA256);
    assert_eq!(MISC_SLOT_0D_FILES[2], MISCUI_PATH);
    assert_eq!(CHAT_FONT_RESOLVE_CALLERS_7.len(), 7);

    // 2. HUD 与屏 11 双域划界（机械对拍 E5）
    let e5_vt = find_check_line(&emu_txt, "E5.bar_and_box_vt");
    assert_eq!(
        extract_hex_u32_after(e5_vt, "bar vt="),
        HUD_CHAT_EDIT_BAR_VT
    );
    assert_eq!(
        extract_hex_u32_after(e5_vt, "[+0x1e0] vt="),
        HUD_CHAT_EDIT_BOX_VT
    );
    let e5_props = find_check_line(&emu_txt, "E5.box_s34_zero_and_props");
    assert_eq!(
        extract_hex_u32_after(e5_props, "标签色 "),
        HUD_CHAT_EDIT_BAR_LABEL_COLOR_ARGB
    );
    assert_eq!(SCREEN11_CHAT_EDITBOX_SPEC.corpus_height_ui, 0.015);
    assert_eq!(SCREEN11_CHAT_EDITBOX_SPEC.max_chars, 254);
    assert_eq!(HUD_CHAT_EDITBOX_SPEC.corpus_height_ui, 0.013);
    assert_eq!(HUD_CHAT_EDITBOX_SPEC.max_chars, 127);

    // 3. 真 MPQ 语料 `EffectChain` 读取 `UI\MiscUI.txt`（缺语料 skip-with-reason）
    let corpus_dir = repo_root().join(CORPUS_REL);
    if !corpus_dir.is_dir() {
        eprintln!("SKIP t3 corpus: {} missing", corpus_dir.display());
        return;
    }
    let mut chain = EffectChain::open(&corpus_dir).expect("EffectChain::open");
    let hit = chain
        .read_effective(MISCUI_PATH.as_bytes())
        .expect("UI\\MiscUI.txt in effective chain");
    assert_eq!(hit.winner, 0, "生效源必须为 War3Patch.mpq (winner=0)");
    assert_eq!(hit.bytes.len(), MISCUI_PATCH_LEN);
    assert_eq!(hex(&sha256(&hit.bytes)), pinned_miscui_sha);

    let (winner, cfg) = MiscUiConfig::from_effective_chain(&mut chain);
    assert_eq!(winner, Some(0));
    assert_eq!(cfg.font_texture.as_deref(), Some(CORPUS_FONT_TEXTURE));
    assert_eq!(
        cfg.font_texture_path().as_deref(),
        Some(WAR3SKINS_DFST_PATH)
    );
    assert!(cfg.chat_font_enabled);
    assert_eq!(cfg.chat_font_count, 5);
    for (idx, want) in CORPUS_CHAT_FONTS_5.iter().enumerate() {
        assert_eq!(
            cfg.chat_font(idx as u32),
            Some(*want),
            "[ChatFonts] ChatFont{idx}"
        );
    }
    for &(key, want) in &CORPUS_FONT_HEIGHTS_15 {
        let got = cfg
            .font_height(key)
            .unwrap_or_else(|| panic!("[FontHeights] 缺键 {key}"));
        assert!(
            (got - want).abs() < 1e-7,
            "[FontHeights] {key}: got={got} want={want}"
        );
    }
    assert_eq!(cfg.chatroom_editbox_height(), 0.015);
    assert_eq!(cfg.hud_chat_edit_bar_height(), 0.013);

    // 4. 机械解析 E4 四支并逐支对拍 `resolve_chat_font_6f2a1f40`
    let mut reg = VersionedNameRegistry::new();
    reg.insert_main("MasterFont", WAR3SKINS_DFST_PATH);
    for (idx, tag) in [
        (0u32, "E4.pref_0"),
        (2, "E4.pref_2"),
        (3, "E4.pref_3"),
        (9, "E4.pref_9"),
    ] {
        let line = find_check_line(&emu_txt, tag);
        let want_path = unescape_python_repr_single_backslash(extract_single_quoted(line, "→ "));
        let want_fb = line.contains("回退 MasterFont=True");
        let got_default = resolve_chat_font_default_skin(idx, &cfg);
        assert_eq!(got_default.path, want_path, "{tag} path");
        assert_eq!(got_default.used_master_fallback, want_fb, "{tag} fallback");
        let got_reg = resolve_chat_font_from_registry(idx, &cfg, &reg);
        assert_eq!(got_reg, got_default, "{tag} registry bridge");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// T4：MF-3 两记核心勘误（E1/E3）＋无名代码建帧两路分流（MainMenu 版本串 vs CTitle）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t4_mf3_two_errata_and_unnamed_code_frame_routing() {
    let static_txt = read_summary_lf(STATIC_SUMMARY_REL);
    let emu_txt = read_summary_lf(EMU_SUMMARY_REL);

    // 勘误一：DAT_6fbb9ca8 36 处引用、唯一写站 0x6f090bc0 ← CGlueMgr ctor 0x6f2a7951 ← FUN_6f2b7040
    let s3_cnt = find_check_line(&static_txt, "S3.errata_9ca8_count");
    assert!(s3_cnt.contains("36 处引用"));
    assert_eq!(ERRATUM1_HOOK_REF_COUNT, 36);
    assert!(ERRATUM1_HOOK_STATICALLY_INSTALLED);
    let s3_cb = find_check_line(&static_txt, "S3.cb_6f2b7040");
    assert!(s3_cb.contains(&ERRATUM1_SKIN_CALLBACK_SHA256[..16]));
    assert_eq!(ERRATUM2_SLOT_LOAD_CALLERS_4.len(), 4);
    assert_eq!(FRIZQT_SOLE_EXCEPTION_CALLERS_3.len(), 3);

    // 勘误二：E3 初装 FRIZQT 0/1 → [Misc] FontTexture 覆写为 Fonts\dfst-m3u.ttf @ 0.012f
    let e3_frizqt = find_check_line(&emu_txt, "E3.fmt_frizqt");
    let e3_dfst = find_check_line(&emu_txt, "E3.fmt_dfst");
    let want_frizqt =
        unescape_python_repr_single_backslash(extract_single_quoted(e3_frizqt, "拼装："));
    let want_dfst = unescape_python_repr_single_backslash(extract_single_quoted(e3_dfst, "拼装："));
    let mut slots = DefaultFontSlotsState::init_frizqt();
    assert_eq!(slots.slot(0).map(|t| t.1), Some(want_frizqt.as_str()));
    assert_eq!(slots.slot(1).map(|t| t.1), Some(want_frizqt.as_str()));
    assert!(slots.overwrite_from_font_texture(Some(CORPUS_FONT_TEXTURE)));
    assert_eq!(slots.released_handles, vec![0xaa00_0001, 0xaa00_0002]);
    assert_eq!(
        slots.slot(0),
        Some((0xbb00_0001, want_dfst.as_str(), 0.012))
    );
    assert_eq!(
        slots.slot(1),
        Some((0xbb00_0002, want_dfst.as_str(), 0.012))
    );

    // 无名代码建帧两路分流：MainMenu 版本串（分支 2） vs CTitle（槽 0 分支 4）
    let cfg = MiscUiConfig::from_miscdata(b"[Misc]\nFontTexture=dfst-m3u.ttf\n");
    let ver_600 = route_unnamed_code_frame(true, Some(&cfg), 600.0);
    assert_eq!(
        ver_600,
        UnnamedCodeFrameRoute::StandardRootBranch2 {
            font_path: WAR3SKINS_DFST_PATH.to_owned(),
            px_height: 15,
            height_ui: f32::from_bits(STDROOT_HEIGHT_600_BITS),
        }
    );
    let ver_768 = route_unnamed_code_frame(true, Some(&cfg), 768.0);
    assert_eq!(
        ver_768,
        UnnamedCodeFrameRoute::StandardRootBranch2 {
            font_path: WAR3SKINS_DFST_PATH.to_owned(),
            px_height: 19,
            height_ui: f32::from_bits(STDROOT_HEIGHT_768_BITS),
        }
    );
    let title = route_unnamed_code_frame(false, Some(&cfg), 600.0);
    assert_eq!(
        title,
        UnnamedCodeFrameRoute::BareRootSlot0Branch4 {
            font_path: WAR3SKINS_DFST_PATH.to_owned(),
            height_ui: f32::from_bits(BARE_ROOT_DEFAULT_HEIGHT_BITS),
        }
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// T5：真 FDF 语料端到端（屏 3/8/11 字号升级＋EditTextHeight 压倒＋裸根退落 0.012f）
// ─────────────────────────────────────────────────────────────────────────────

fn load_fdf_and_miscui() -> Option<(Dfa, ValueFaces, TreeCompiler, MiscUiConfig)> {
    let root_dir = repo_root().join(CORPUS_REL);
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
    let dll_bytes = std::fs::read(gamedir.join("Game.dll")).expect("read Game.dll");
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
    let defs = Definitions::load(paths, |p| Ok::<Vec<u8>, std::io::Error>(read_mpq(&p)))
        .expect("Definitions::load");
    let compiler = defs.compiler().expect("Definitions::compiler");
    let misc_ui = MiscUiConfig::from_miscdata(&read_mpq(MISCUI_PATH));
    Some((dfa, faces, compiler, misc_ui))
}

fn build_fdf_screen(
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
    root_name: &str,
) -> (FrameArena, FrameTree, FrameId) {
    let tree = compiler
        .build(root_name, dfa, faces)
        .unwrap_or_else(|e| panic!("build {root_name}: {e:?}"));
    let dnode = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&dnode);
    arena.register_child_name(root_name, root);
    (arena, tree, root)
}

#[test]
fn t5_real_fdf_screens_3_8_11_heights_and_edittextheight_override() {
    let Some((dfa, faces, compiler, misc_ui)) = load_fdf_and_miscui() else {
        eprintln!("SKIP t5: corpus missing");
        return;
    };
    let host_600 = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let host_768 = LayoutRect {
        c: [0.0, 0.0, 768.0, 1024.0],
    };

    // 1. 屏 3 OptionsMenu GamePortEditBox（StandardFrameTemplate 分支 2＋EditTextHeight 压倒）
    let (mut arena3, tree3, root3) = build_fdf_screen(&compiler, &dfa, &faces, "OptionsMenu");
    let resolve = |k: &str| k.to_string();
    let mut prefs = RuntimePreferences::new();
    let mut ow = OptionsWidgetsState::assemble(&mut arena3, &tree3, &mut prefs, &resolve, None);
    ow.sync_panel_visibility(&mut arena3, 0);
    let fid3 = arena3
        .find_child("GamePortEditBox")
        .expect("GamePortEditBox");
    ow.focused_editbox = Some(fid3);
    if let Some((_, _, eb)) = ow.editboxes.get_mut(&fid3) {
        eb.set_focused(true);
    }

    let ov3_600 = ow.build_render_overlay(&arena3, &tree3, root3, host_600, 1000.0);
    assert_eq!(
        ov3_600
            .editbox_text
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        STDROOT_HEIGHT_600_BITS,
        "屏 3 GamePortEditBox Y=600 正文字号＝分支 2 0x3c75c290 (15px)"
    );
    assert_eq!(
        ov3_600
            .editbox_caret
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        STDROOT_HEIGHT_600_BITS,
        "屏 3 GamePortEditBox Y=600 光标字号＝分支 2 0x3c75c290 (15px)"
    );

    let ov3_768 = ow.build_render_overlay(&arena3, &tree3, root3, host_768, 1280.0);
    assert_eq!(
        ov3_768
            .editbox_text
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        STDROOT_HEIGHT_768_BITS,
        "屏 3 GamePortEditBox Y=768 正文字号＝分支 2 0x3c733334 (19px)"
    );
    assert_eq!(
        ov3_768
            .editbox_caret
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        STDROOT_HEIGHT_768_BITS,
        "屏 3 GamePortEditBox Y=768 光标字号＝分支 2 0x3c733334 (19px)"
    );

    // EditTextHeight=0.018 分支 1 压倒父链高
    if let Some((_, _, eb)) = ow.editboxes.get_mut(&fid3) {
        assert!(eb.set_text_height(0.018));
    }
    let ov3_eth = ow.build_render_overlay(&arena3, &tree3, root3, host_768, 1280.0);
    assert_eq!(
        ov3_eth
            .editbox_text
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        0.018f32.to_bits(),
        "EditTextHeight=0.018 分支 1 压倒父链"
    );
    assert_eq!(
        ov3_eth
            .editbox_caret
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        0.018f32.to_bits(),
        "光标与正文同走 EditTextHeight 压倒"
    );

    // 2. 屏 8 LocalMultiplayerJoin PlayerNameEditBox（StandardFrameTemplate 分支 2）
    let (arena8, tree8, root8) = build_fdf_screen(&compiler, &dfa, &faces, "LocalMultiplayerJoin");
    let mut lj = LanJoinState::default();
    lj.player_name.set_text("Thrall");
    let ov8_600 = lj.build_render_overlay(&arena8, &tree8, root8, host_600, 1000.0);
    assert_eq!(
        ov8_600
            .editbox_caret
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        STDROOT_HEIGHT_600_BITS
    );
    assert_eq!(
        ov8_600
            .editbox_scroll
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        STDROOT_HEIGHT_600_BITS
    );
    let ov8_768 = lj.build_render_overlay(&arena8, &tree8, root8, host_768, 1280.0);
    assert_eq!(
        ov8_768
            .editbox_caret
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        STDROOT_HEIGHT_768_BITS
    );
    assert_eq!(
        ov8_768
            .editbox_scroll
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        STDROOT_HEIGHT_768_BITS
    );

    // 3. 屏 11 GameChatroom ChatEditBox（FUN_6f2a1f40＋FontHeights\ChatroomChatEditBox=0.015）
    let (arena11, tree11, root11) = build_fdf_screen(&compiler, &dfa, &faces, "GameChatroom");
    let mut chat = LanChatroomState::default();
    assert_eq!(chat.chat_input.max_chars, 254);
    chat.sync_chat_font(0, &misc_ui, WAR3SKINS_DFST_PATH);
    let ov11_0 = chat.build_render_overlay(&arena11, &tree11, root11, host_600, 1000.0);
    assert_eq!(
        ov11_0.editbox_font_path.as_deref(),
        Some("Fonts\\dfst-m3u.ttf")
    );
    assert_eq!(
        ov11_0
            .editbox_caret
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        STDROOT_HEIGHT_600_BITS
    );
    assert_eq!(
        ov11_0
            .editbox_scroll
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        STDROOT_HEIGHT_600_BITS
    );

    chat.sync_chat_font(2, &misc_ui, WAR3SKINS_DFST_PATH);
    let ov11_2 = chat.build_render_overlay(&arena11, &tree11, root11, host_768, 1280.0);
    assert_eq!(
        ov11_2.editbox_font_path.as_deref(),
        Some("Fonts\\frizqt__.ttf")
    );
    assert_eq!(
        ov11_2
            .editbox_caret
            .as_ref()
            .unwrap()
            .font_height_ui
            .to_bits(),
        STDROOT_HEIGHT_768_BITS
    );

    chat.sync_chat_font(9, &misc_ui, WAR3SKINS_DFST_PATH);
    assert_eq!(
        chat.chat_font_path, WAR3SKINS_DFST_PATH,
        "偏好 9 回退 MasterFont"
    );

    // 4. 裸根合成树（无 StandardFrameTemplate）：退落分支 4 缺省档 0.012f (0x3c449ba6)
    let bare_doc = fdf::parse(
        "Frame \"FRAME\" \"BareRoot\" {\n\
         \x20 Frame \"EDITBOX\" \"BareEditBox\" {\n\
         \x20 }\n\
         }\n",
    )
    .expect("parse bare fdf");
    let bare_tc = TreeCompiler::new(vec![bare_doc]).expect("bare compiler");
    let bare_tree = bare_tc
        .build("BareRoot", &dfa, &faces)
        .expect("build BareRoot");
    let bare_eb = EditBoxState::default();
    let bare_h = resolve_editbox_font_height_in_tree(&bare_eb, &bare_tree, "BareEditBox", 600.0);
    assert_eq!(
        bare_h.to_bits(),
        BARE_ROOT_DEFAULT_HEIGHT_BITS,
        "无 StandardFrameTemplate 裸根退落缺省槽 0 0.012f"
    );
    let _ = layout_px_rects_with_widgets(
        &arena8,
        &tree8,
        root8,
        host_600,
        1000.0,
        &WidgetRenderOverlay::adaptive(None),
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// T7（2026-12-09 MENU-W10 续窗）：屏 9 地图列表行字号绑定链消费——E-0317 增补
// 补事实④（`CListBoxItemWar3` 显示名 `+0x1ec` 字体键串 `MapListBoxItem`@`0x6f9788cc`
// ／角标 `+0x200` `MapListBoxMaxPlayers`@`0x6f9788b4`；`FUN_6f02a2f0` 读站
// `0x6f29457f`/`0x6f2944a4 ∈ FUN_6f294260`）× MENU-EV9 §B.1／EV10 §3 生效值复钉
// （`MapListBoxItem=0.013`），收口 E-0317 消费注记二「字号绑定链未消费」沿留。
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t7_maplist_row_font_height_binding_chain() {
    // 1. 键串／钉值常量机械锚（E-0317 补事实④＋EV10 §3 `S3.patch_core_vals`）
    assert_eq!(MAP_LIST_ROW_ITEM_HEIGHT_KEY, "MapListBoxItem");
    assert_eq!(MAP_LIST_ROW_ITEM_HEIGHT_UI, 0.013);
    assert_eq!(MAP_LIST_ROW_MAX_PLAYERS_HEIGHT_KEY, "MapListBoxMaxPlayers");

    // 2. 缺省态（语料缺席）＝`None` 不冒充：原版 `FUN_6f02a2f0` 缺键落 `[ebp-4]=0`
    //    缺省（EV10 §B.4 位型钉）→ 高 0 → 父链；本承载无父链分支故 `None` 由发射站
    //    如实退行高派生旧承载。
    let empty = MiscUiConfig::default();
    assert_eq!(empty.map_list_row_item_height(), None);
    assert_eq!(empty.map_list_row_max_players_height(), None);

    // 3. 生效语料（War3Patch 版）真值：显示名键＝0.013 复钉；角标键在档且为正；
    //    键查表 ASCII 大小写不敏感（`profile::Section` 同语义）。
    let Some((_, _, _, misc_ui)) = load_fdf_and_miscui() else {
        eprintln!("SKIP t7: corpus missing");
        return;
    };
    assert_eq!(
        misc_ui.map_list_row_item_height(),
        Some(MAP_LIST_ROW_ITEM_HEIGHT_UI),
        "生效 [FontHeights] MapListBoxItem＝0.013（EV9 §B.1／EV10 §3 复钉）"
    );
    let badge = misc_ui.map_list_row_max_players_height();
    assert!(
        badge.is_some_and(|h| h > 0.0),
        "角标键 MapListBoxMaxPlayers 在档且为正（生效值不单独钉死，按语料读）"
    );
    assert_eq!(
        misc_ui.font_height("maplistboxitem"),
        Some(MAP_LIST_ROW_ITEM_HEIGHT_UI),
        "键查表 ASCII 大小写不敏感"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// T9（MENU-CHAT-FONTS-W，2026-12-09）：`[ChatFonts]` 五档 face 档位映射与键标记
// （MENU-EV10 契约①／MENU-EV11 契约①消费——`FUN_6f2a1f40` 产物路径→face）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t9_chat_five_tier_face_mapping_and_corpus_keys() {
    use war3::font::misc_ui::ChatFontFace;
    // 1. 语料五档钉值（EV9 §B.1 复钉）逐档映射：0=dfst/1=dffn_b31/2=frizqt/
    //    3=tt5500m_/4=DFHeiMd（MENU-EV10 契约①／MENU-EV11 契约①语言面向）。
    let expected_tiers = [
        ChatFontFace::Dfst,
        ChatFontFace::DffnB31,
        ChatFontFace::Frizqt,
        ChatFontFace::Tt5500m,
        ChatFontFace::DfHeiMd,
    ];
    for (i, path) in CORPUS_CHAT_FONTS_5.iter().enumerate() {
        assert_eq!(
            ChatFontFace::from_resolved_font_path(path),
            expected_tiers[i],
            "[ChatFonts] 档 {i}（{path}）应映射自有 face"
        );
    }
    // 2. basename 大小写不敏感（FRIZQT 语料内路径大写形）。
    assert_eq!(
        ChatFontFace::from_resolved_font_path("Fonts\\FRIZQT__.TTF"),
        ChatFontFace::Frizqt
    );
    // 3. 越界/未知名＝回退解析原始名 MasterFont→skins [Default]→dfst 的同终点
    //    （E-0275②；MENU-EV10 §A.4——FUN_6f2a1f40 本体不读 ChatFontCount，纯查
    //    表 miss；pref 9 路径级四支已由 T3 E4 钉死，此处钉 face 侧落点）。
    assert_eq!(
        ChatFontFace::from_resolved_font_path("Fonts\\not-a-corpus.ttf"),
        ChatFontFace::Dfst,
        "未知名落 Dfst（MasterFont 回退同终点）"
    );
    assert_eq!(
        ChatFontFace::from_resolved_font_path(""),
        ChatFontFace::Dfst
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// T10（MENU-CHAT-FONTS-W）：生效 MPQ 五档字体字节面——len+sha256 钉（EV11 §A.4）
// ＋format-4 cmap 区分码点 gid 机械解析（EV11 §A.5／EV10 §A.8 钉）
// ─────────────────────────────────────────────────────────────────────────────

/// 生效链五档来源：(MPQ 文件名, 档内路径, 字节数, sha256)。dfst/frizqt/tt5500m_
/// 仅 war3.mpq 在档；dffn_b31/DFHeiMd 生效源＝War3Patch.mpq（EV10 §A.7）。
const TIER_BYTE_ROWS_5: [(&str, &str, usize, &str); 5] = [
    (
        "war3.mpq",
        "Fonts\\dfst-m3u.ttf",
        6_221_576,
        "da03874db48b05256fe961f56783f388bd37617eaf1791981fcfb3bbcd73aafb",
    ),
    (
        "War3Patch.mpq",
        "Fonts\\dffn_b31.ttf",
        4_418_256,
        "555e8b10d6f99a7c55d5a3f7114130311fe2efbbb82627bce7c968bf218e0d74",
    ),
    (
        "war3.mpq",
        "Fonts\\FRIZQT__.TTF",
        62_316,
        "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c",
    ),
    (
        "war3.mpq",
        "Fonts\\tt5500m_.ttf",
        5_034_348,
        "105d27ebb933e5aed4894a17b21d6828d5b0cd04b79742d00cba836a010bb3ad",
    ),
    (
        "War3Patch.mpq",
        "Fonts\\DFHeiMd.ttf",
        1_603_592,
        "c951467a2a283faa5d593714386aba5c4551e9501c14967c5f959f058677156c",
    ),
];

fn be16(b: &[u8], off: usize) -> u32 {
    u16::from_be_bytes([b[off], b[off + 1]]) as u32
}

fn be16_signed(b: &[u8], off: usize) -> i32 {
    i16::from_be_bytes([b[off], b[off + 1]]) as i32
}

fn be32(b: &[u8], off: usize) -> u32 {
    u32::from_be_bytes(b[off..off + 4].try_into().expect("u32 滑窗"))
}

fn sfnt_table_offset(b: &[u8], tag: &[u8; 4]) -> Option<usize> {
    let n = be16(b, 4) as usize;
    for i in 0..n {
        let rec = 12 + i * 16;
        if b[rec..rec + 4] == *tag {
            return Some(be32(b, rec + 8) as usize);
        }
    }
    None
}

/// format-4 gid（EV11 §A.5 基址口径＝`&idRangeOffset[k]`；映射到 0＝Some(0)
/// notdef、无段＝None——简 0x7B80 在 dffn=notdef 与 tt55=无段 的钉值区分面）。
fn cmap4_gid(b: &[u8], sub: usize, cp: u32) -> Option<u32> {
    assert_eq!(be16(b, sub), 4, "format 4 子表");
    let seg_x2 = be16(b, sub + 6) as usize;
    let seg = seg_x2 / 2;
    let end_base = sub + 14;
    let start_base = end_base + seg_x2 + 2;
    let delta_base = start_base + seg_x2;
    let ro_base = delta_base + seg_x2;
    for i in 0..seg {
        if cp > be16(b, end_base + i * 2) {
            continue;
        }
        let start = be16(b, start_base + i * 2);
        if cp < start {
            return None;
        }
        let delta = be16_signed(b, delta_base + i * 2);
        let ro = be16(b, ro_base + i * 2);
        if ro == 0 {
            return Some(((cp as i32 + delta) & 0xFFFF) as u32);
        }
        let g = be16(
            b,
            ro_base + i * 2 + ro as usize + ((cp - start) as usize) * 2,
        );
        if g == 0 {
            // idRangeOffset 域 glyphId=0＝映射到 glyph 0＝notdef（EV11 §A.5
            // dffn 简 0x7B80=notdef 的机械面）——与「无段」None 区分。
            return Some(0);
        }
        return Some(((g as i32 + delta) & 0xFFFF) as u32);
    }
    None
}

#[test]
fn t10_five_tier_font_bytes_sha256_and_cmap_markers() {
    let corpus = repo_root().join(CORPUS_REL);
    let war3 = corpus.join("war3.mpq");
    let patch = corpus.join("War3Patch.mpq");
    if !war3.exists() || !patch.exists() {
        eprintln!("SKIP t10: corpus missing ({})", corpus.display());
        return;
    }
    use war3::mpq::{crypt::CryptTable, Archive};
    let crypt = CryptTable::new();
    let mut war3_arch = Archive::open(&war3).expect("open war3.mpq");
    let mut patch_arch = Archive::open(&patch).expect("open War3Patch.mpq");

    // 1. 生效链五档读件＋len/sha256 钉（EV11 §A.4 六件全解复钉；EV10 §A.7 两件
    //    War3Patch 直读钉）。
    let mut bytes_5: [Vec<u8>; 5] = [Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for (tier, (arc, path, len, sha)) in TIER_BYTE_ROWS_5.iter().enumerate() {
        let arch = match *arc {
            "war3.mpq" => &mut war3_arch,
            _ => &mut patch_arch,
        };
        let data = arch
            .read_file(&crypt, path.as_bytes())
            .unwrap_or_else(|e| panic!("档 {tier} {path} 读件 {e:?}"));
        assert_eq!(data.len(), *len, "档 {tier} {path} 解出长度");
        assert_eq!(
            hex(&common::sha256(&data)),
            *sha,
            "档 {tier} {path} SHA-256"
        );
        bytes_5[tier] = data;
    }

    // 2. dffn_b31/DFHeiMd 双份标定（EV11 §A.3：war3.mpq 解出件与 War3Patch 直读件
    //    逐字节一致——DCL 通道正确性机械证明的复钉）。
    for (path, tier) in [("Fonts\\dffn_b31.ttf", 1usize), ("Fonts\\DFHeiMd.ttf", 4)] {
        let base = war3_arch
            .read_file(&crypt, path.as_bytes())
            .unwrap_or_else(|e| panic!("war3.mpq {path} 读件 {e:?}"));
        assert_eq!(
            hex(&common::sha256(&base)),
            hex(&common::sha256(&bytes_5[tier])),
            "{path} 双份标定 MATCH（EV11 §A.3 复钉）"
        );
    }

    // 3. SFNT/cmap 标记（EV11 §A.5／EV10 §A.8 钉）：unitsPerEm/numGlyphs/(3,1)
    //    段数＋区分码点 gid——中 0x4E2D（简繁两档 gid 互异＝两不同繁中 face 的
    //    机械区分）、简 0x7B80（dfst 有/dffn notdef/tt55 无段）、韩 0xAC00
    //    （DFHeiMd 独有；EV10 delta=0x6c70 → gid=(0xAC00+0x6C70)&0xFFFF=0x1870）、
    //    A 0x41（五档全 95/95 覆盖的代表码点）。
    const TIER_NAMES: [&str; 5] = ["dfst-m3u", "dffn_b31", "FRIZQT__", "tt5500m_", "DFHeiMd"];
    const UPEM_5: [u32; 5] = [1000, 1024, 1000, 2048, 1024];
    const NUM_GLYPHS_5: [u32; 5] = [30_844, 14_496, 252, 7_563, 18_556];
    const SEG_COUNT_5: [u32; 5] = [3_632, 104, 41, 1_333, 175];
    const GID_A_5: [Option<u32>; 5] = [Some(37), Some(66), Some(36), Some(37), Some(68)];
    const GID_ZHONG_5: [Option<u32>; 5] = [Some(715), Some(1050), None, Some(632), None];
    const GID_JIAN_5: [Option<u32>; 5] = [Some(4761), Some(0), None, None, None];
    const GID_HANGUL_5: [Option<u32>; 5] = [None, None, None, None, Some(0x1870)];
    for tier in 0..5 {
        let b = &bytes_5[tier];
        let head = sfnt_table_offset(b, b"head").expect("head 表");
        let maxp = sfnt_table_offset(b, b"maxp").expect("maxp 表");
        let cmap = sfnt_table_offset(b, b"cmap").expect("cmap 表");
        assert_eq!(
            be16(b, head + 18),
            UPEM_5[tier],
            "{:?} unitsPerEm",
            TIER_NAMES[tier]
        );
        assert_eq!(
            be16(b, maxp + 4),
            NUM_GLYPHS_5[tier],
            "{:?} numGlyphs",
            TIER_NAMES[tier]
        );
        let n_sub = be16(b, cmap + 2) as usize;
        let mut sub31 = None;
        for k in 0..n_sub {
            let rec = cmap + 4 + k * 8;
            let (pid, eid) = (be16(b, rec), be16(b, rec + 2));
            if (pid, eid) == (3, 1) {
                sub31 = Some(cmap + be32(b, rec + 4) as usize);
            }
        }
        let sub = sub31.expect("(3,1) Unicode 子表");
        assert_eq!(
            be16(b, sub + 6) / 2,
            SEG_COUNT_5[tier],
            "{:?} (3,1) 段数",
            TIER_NAMES[tier]
        );
        for (cp, pin, label) in [
            (0x41u32, GID_A_5[tier], "A"),
            (0x4E2D, GID_ZHONG_5[tier], "中"),
            (0x7B80, GID_JIAN_5[tier], "简"),
            (0xAC00, GID_HANGUL_5[tier], "가"),
        ] {
            assert_eq!(
                cmap4_gid(b, sub, cp),
                pin,
                "{:?} 区分码点 {label} U+{cp:04X} gid",
                TIER_NAMES[tier]
            );
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// T6（fontraster 门内）：版本串 / CTitle / 屏 11 ChatEditBox 真字体图集面验收
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(feature = "fontraster")]
mod gated {
    use super::*;
    use std::cell::RefCell;

    use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::render::frameui::{text_markup_quads_e0224_anchored, MarkupVAlign};
    use war3::render::{glyph_cache_key, AtlasGlyphProvider, GlyphProvider};

    const CJK_BIT: u32 = 1 << 31;

    fn make_provider() -> Option<(AtlasGlyphProvider<'static>, &'static RefCell<GlyphAtlas>)> {
        let mpq = repo_root().join(CORPUS_REL).join("war3.mpq");
        if !mpq.exists() {
            eprintln!("SKIP t6 fontraster: {} missing", mpq.display());
            return None;
        }
        let crypt = CryptTable::new();
        let mut arch = Archive::open(&mpq).expect("open war3.mpq");
        let frizqt = arch
            .read_file(&crypt, b"Fonts\\FRIZQT__.TTF")
            .expect("FRIZQT");
        let dfst = arch
            .read_file(&crypt, b"Fonts\\dfst-m3u.ttf")
            .expect("dfst-m3u");
        let lib = Box::leak(Box::new(FreetypeLibrary::init().expect("FT init")));
        let main = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(frizqt).expect("frizqt face"),
        ))));
        let cjk = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(dfst).expect("dfst face"),
        ))));
        let atlas: &'static RefCell<GlyphAtlas> =
            Box::leak(Box::new(RefCell::new(GlyphAtlas::new(512))));
        let provider = AtlasGlyphProvider::new(main, atlas, 0)
            .with_cjk_cache(cjk)
            .with_font_file("Fonts\\FRIZQT__.TTF");
        Some((provider, atlas))
    }

    #[test]
    fn t6_version_string_and_ctitle_emit_from_dfst_and_screen11_switches_face() {
        let Some((provider, atlas)) = make_provider() else {
            return;
        };

        // 1. 版本串 `1.27.0.52240`（MainMenuFrame 分支 2 @ 15px）经 unnamed_code_frame_face_view → dfst (bit31)
        let ver_quads = text_markup_quads_e0224_anchored(
            "1.27.0.52240",
            15,
            0,
            war3::font::MarkupAlign::Right,
            MarkupVAlign::Top,
            200.0,
            [1.0; 4],
            [591.8, 585.0, 791.8, 600.0],
            15.0,
            1.0,
            0.0,
            &provider.unnamed_code_frame_face_view(),
        );
        assert_eq!(ver_quads.len(), 12, "版本串 12 字符全出 quad");
        {
            let a = atlas.borrow();
            for ch in ['1', '2', '7', '.'] {
                assert!(
                    a.placement(glyph_cache_key(15, ch) | CJK_BIT).is_some(),
                    "版本串 {ch}@15 应由 dfst (bit31) 出字"
                );
                assert!(
                    a.placement(glyph_cache_key(15, ch)).is_none(),
                    "版本串 {ch}@15 不应走 FRIZQT 主面"
                );
            }
        }

        // 2. CTitle `"Warcraft III"`（裸根槽 0 分支 4 @ 12px）同样落 dfst (bit31)
        let title_quads = text_markup_quads_e0224_anchored(
            "Warcraft III",
            12,
            0,
            war3::font::MarkupAlign::Center,
            MarkupVAlign::Middle,
            300.0,
            [1.0; 4],
            [250.0, 290.0, 550.0, 310.0],
            12.0,
            1.0,
            0.0,
            &provider.unnamed_code_frame_face_view(),
        );
        assert!(!title_quads.is_empty());
        assert!(
            atlas
                .borrow()
                .placement(glyph_cache_key(12, 'W') | CJK_BIT)
                .is_some(),
            "CTitle W@12 应由槽 0 覆写后的 dfst (bit31) 出字"
        );

        // 3. 屏 11 ChatEditBox：`face_view_for_font_path` 对 pref 0x4e=0 (dfst) vs pref 0x4e=2 (frizqt) 分流
        let chat_dfst_quads = text_markup_quads_e0224_anchored(
            "你好",
            15,
            0x3008,
            war3::font::MarkupAlign::Left,
            MarkupVAlign::Middle,
            300.0,
            [1.0; 4],
            [20.0, 520.0, 320.0, 540.0],
            15.0,
            1.0,
            0.0,
            &provider.face_view_for_font_path("Fonts\\dfst-m3u.ttf"),
        );
        assert_eq!(chat_dfst_quads.len(), 2);
        {
            let a = atlas.borrow();
            for ch in ['你', '好'] {
                assert!(a.placement(glyph_cache_key(15, ch) | CJK_BIT).is_some());
                assert!(a.placement(glyph_cache_key(15, ch)).is_none());
            }
        }

        let chat_frizqt_quads = text_markup_quads_e0224_anchored(
            "gg",
            15,
            0x3008,
            war3::font::MarkupAlign::Left,
            MarkupVAlign::Middle,
            300.0,
            [1.0; 4],
            [20.0, 520.0, 320.0, 540.0],
            15.0,
            1.0,
            0.0,
            &provider.face_view_for_font_path("Fonts\\frizqt__.ttf"),
        );
        assert_eq!(chat_frizqt_quads.len(), 2);
        {
            let a = atlas.borrow();
            assert!(
                a.placement(glyph_cache_key(15, 'g')).is_some(),
                "偏好 0x4e=2 (ChatFont2=frizqt__.ttf) 应走 FRIZQT 主面"
            );
            assert!(
                a.placement(glyph_cache_key(15, 'g') | CJK_BIT).is_none(),
                "偏好 0x4e=2 不应走 CJK bit31 槽"
            );
        }
    }

    // T8（2026-12-09 MENU-W10 续窗）：屏 9 地图列表行类I 显式 Skin 通道 face 路由
    // （E-0317 补事实④ `FUN_6f324ad0("MasterFont")`＋MENU-EV9 §C.3 类I 宿主——
    // `MapList`/`ListBox` 两宿主均显式 Skin，`[Default] MasterFont`＝dfst）。
    #[test]
    fn t8_maplist_row_master_font_skin_face_routes_dfst() {
        let Some((provider, atlas)) = make_provider() else {
            return;
        };
        let row_quads = text_markup_quads_e0224_anchored(
            "死亡回旋 4",
            15,
            0,
            war3::font::MarkupAlign::Left,
            MarkupVAlign::Middle,
            300.0,
            [1.0; 4],
            [40.0, 300.0, 340.0, 320.0],
            15.0,
            1.0,
            0.0,
            &provider.master_font_skin_face_view(),
        );
        assert!(!row_quads.is_empty(), "行文字 quads 非空");
        {
            let a = atlas.borrow();
            for ch in ['死', '4'] {
                assert!(
                    a.placement(glyph_cache_key(15, ch) | CJK_BIT).is_some(),
                    "行文字 {ch}@15 应由 MasterFont→dfst (bit31) 出字"
                );
                assert!(
                    a.placement(glyph_cache_key(15, ch)).is_none(),
                    "行文字 {ch}@15 不应走 FRIZQT 主面"
                );
            }
        }
    }

    // T11（2026-12-09 MENU-CHAT-FONTS-W）：五档真 face 发射身份＋同码点五 face
    // 独立度量/栅格＋切档重入不重打包不重栅格（MENU-EV10 契约①／MENU-EV11
    // 契约①消费——字体身份入图集缓存键）。
    struct FiveFaceRt {
        provider: AtlasGlyphProvider<'static>,
        atlas: &'static RefCell<GlyphAtlas>,
        /// cache 槽序＝档位 0..4（dfst/dffn/frizqt/tt5500/dfheimd）。
        caches: [&'static RefCell<GlyphCache<'static>>; 5],
    }

    fn make_five_face_runtime() -> Option<FiveFaceRt> {
        use war3::font::misc_ui::ChatFontFace;
        let mpq = repo_root().join(CORPUS_REL).join("war3.mpq");
        if !mpq.exists() {
            eprintln!("SKIP t11 fontraster: {} missing", mpq.display());
            return None;
        }
        let crypt = CryptTable::new();
        let mut arch = Archive::open(&mpq).expect("open war3.mpq");
        let mut read = |path: &str| -> Vec<u8> {
            arch.read_file(&crypt, path.as_bytes())
                .unwrap_or_else(|e| panic!("{path} 读件 {e:?}"))
        };
        let frizqt = read("Fonts\\FRIZQT__.TTF");
        let dfst = read("Fonts\\dfst-m3u.ttf");
        let dffn = read("Fonts\\dffn_b31.ttf");
        let tt5500 = read("Fonts\\tt5500m_.ttf");
        let dfheimd = read("Fonts\\DFHeiMd.ttf");
        let lib: &'static FreetypeLibrary =
            Box::leak(Box::new(FreetypeLibrary::init().expect("FT init")));
        let face_cache =
            |bytes: Vec<u8>, label: &'static str| -> &'static RefCell<GlyphCache<'static>> {
                Box::leak(Box::new(RefCell::new(GlyphCache::new(
                    lib.new_memory_face(bytes)
                        .unwrap_or_else(|e| panic!("{label} face {e:?}")),
                ))))
            };
        let c_dfst = face_cache(dfst, "dfst");
        let c_dffn = face_cache(dffn, "dffn");
        let c_friz = face_cache(frizqt, "frizqt");
        let c_tt5500 = face_cache(tt5500, "tt5500m");
        let c_dfheimd = face_cache(dfheimd, "dfheimd");
        let atlas: &'static RefCell<GlyphAtlas> =
            Box::leak(Box::new(RefCell::new(GlyphAtlas::new(512))));
        let provider = AtlasGlyphProvider::new(c_friz, atlas, 0)
            .with_cjk_cache(c_dfst)
            .with_chat_cache(ChatFontFace::DffnB31, c_dffn)
            .with_chat_cache(ChatFontFace::Tt5500m, c_tt5500)
            .with_chat_cache(ChatFontFace::DfHeiMd, c_dfheimd)
            .with_font_file("Fonts\\FRIZQT__.TTF");
        Some(FiveFaceRt {
            provider,
            atlas,
            caches: [c_dfst, c_dffn, c_friz, c_tt5500, c_dfheimd],
        })
    }

    #[test]
    fn t11_five_tier_emit_cache_identity_and_switch_reentry() {
        use war3::font::misc_ui::{ChatFontFace, CORPUS_CHAT_FONTS_5};
        let Some(rt) = make_five_face_runtime() else {
            return;
        };
        let faces = [
            ChatFontFace::Dfst,
            ChatFontFace::DffnB31,
            ChatFontFace::Frizqt,
            ChatFontFace::Tt5500m,
            ChatFontFace::DfHeiMd,
        ];

        // 1a. 同 ASCII 码点 'A'@15 五档逐档发射：各档字形落自有键族（face 标记），
        //     且本档发射只允许在自有键族**新增**放置（他族同码点键只能来自前序
        //     档的合法放置）——字体身份进缓存键的机械面（五档 ASCII 95/95 全覆盖，
        //     MENU-EV11 §A.5）。
        for (tier, face) in faces.iter().enumerate() {
            let path = CORPUS_CHAT_FONTS_5[tier];
            let fv = rt.provider.face_view_for_font_path(path);
            let key = glyph_cache_key(15, 'A') | face.atlas_key_tag();
            assert!(
                rt.atlas.borrow().placement(key).is_none(),
                "前置：档 {tier} A@15 键尚未放置"
            );
            let before: Vec<bool> = faces
                .iter()
                .map(|f| {
                    rt.atlas
                        .borrow()
                        .placement(glyph_cache_key(15, 'A') | f.atlas_key_tag())
                        .is_some()
                })
                .collect();
            fv.glyph_emit_slot(15, 'A')
                .unwrap_or_else(|| panic!("档 {tier}（{path}）A@15 槽"));
            assert!(
                rt.atlas.borrow().placement(key).is_some(),
                "档 {tier}（{path}）A@15 应落自有键族（tag={:08x}）",
                face.atlas_key_tag()
            );
            for (other_tier, other) in faces.iter().enumerate() {
                if other_tier != tier {
                    assert!(
                        !before[other_tier]
                            || rt
                                .atlas
                                .borrow()
                                .placement(glyph_cache_key(15, 'A') | other.atlas_key_tag())
                                .is_some(),
                        "档 {tier} 发射 A@15 不应清掉档 {other_tier} 既有放置"
                    );
                    if !before[other_tier] {
                        assert!(
                            rt.atlas
                                .borrow()
                                .placement(glyph_cache_key(15, 'A') | other.atlas_key_tag())
                                .is_none(),
                            "档 {tier} 发射 A@15 不应新增档 {other_tier} 键族放置"
                        );
                    }
                }
            }
        }

        // 1b. 汉字 '中'@15：档 0/1/3（dfst gid715／dffn gid1050／tt55 gid632——
        //     两个不同繁中 face 的机械区分，MENU-EV11 §A.5）严格键族；档 2/4
        //     （FRIZQT CJK 0／DFHeiMd 汉字 0）＝.notdef 边界（raster.rs 注记7：
        //     FT_Get_Char_Index=0 → .notdef）——槽存在时仍须落自有键族。
        let zhong_tiers_strict = [0usize, 1, 3];
        for tier in zhong_tiers_strict {
            let face = faces[tier];
            let fv = rt
                .provider
                .face_view_for_font_path(CORPUS_CHAT_FONTS_5[tier]);
            let key = glyph_cache_key(15, '中') | face.atlas_key_tag();
            fv.glyph_emit_slot(15, '中')
                .unwrap_or_else(|| panic!("档 {tier} 中@15 槽"));
            assert!(
                rt.atlas.borrow().placement(key).is_some(),
                "档 {tier} 中@15 应落自有键族（tag={:08x}）",
                face.atlas_key_tag()
            );
        }
        for tier in [2usize, 4] {
            let face = faces[tier];
            let fv = rt
                .provider
                .face_view_for_font_path(CORPUS_CHAT_FONTS_5[tier]);
            if let Some(_) = fv.glyph_emit_slot(15, '中') {
                assert!(
                    rt.atlas
                        .borrow()
                        .placement(glyph_cache_key(15, '中') | face.atlas_key_tag())
                        .is_some(),
                    "档 {tier} 中@15 槽存在时须落自有键族（.notdef 亦然）"
                );
            }
        }

        // 2. 同码点同字号五 face 独立度量/栅格：五 cache 各自独立不串缓存。
        //     **E-0217⑦ 勘正（2026-12-10 FONT-W）**：档 2（frizqt）对 '中' 缺字
        //     （charmap 索引 0）——cache 只含 'A' 一条目、miss 一次（缺字不栅格
        //     不插缓存）；有字形档仍含 A/中 两条目。
        for (tier, cache) in rt.caches.iter().enumerate() {
            if tier == 2 || tier == 4 {
                // 宽松组（原 zhong_tiers_strict=[0,1,3] 之余）：face 对 '中' 缺字
                // （frizqt 拉丁面；DFHeiMd 语料面无 U+4E2D——charmap 索引 0）。
                assert_eq!(
                    cache.borrow().len(),
                    1,
                    "档 {tier} cache 只含 A 条目（'中' 缺字不插缓存＝E-0217⑦）"
                );
                assert_eq!(
                    cache.borrow().misses(),
                    2,
                    "档 {tier} cache miss 两次＝A 栅格+缺字探查（E-0217⑦）"
                );
            } else {
                assert_eq!(
                    cache.borrow().len(),
                    2,
                    "档 {tier} cache 应含 A/中 两独立条目"
                );
                assert_eq!(
                    cache.borrow().misses(),
                    2,
                    "档 {tier} cache 各自栅格 A/中 各一次"
                );
            }
        }

        // 3. 切档重入：档 0（dfst）重发 A@15——命中不重打包（atlas.len 不变）、
        //     五 cache miss 全不增（不重栅格）；放置复用同槽。
        let len0 = rt.atlas.borrow().len();
        let misses0: Vec<u64> = rt.caches.iter().map(|c| c.borrow().misses()).collect();
        let fv0 = rt.provider.face_view_for_font_path(CORPUS_CHAT_FONTS_5[0]);
        fv0.glyph_emit_slot(15, 'A').expect("档 0 A@15 重入槽");
        assert_eq!(rt.atlas.borrow().len(), len0, "切档重入命中不重打包");
        for (tier, cache) in rt.caches.iter().enumerate() {
            assert_eq!(
                cache.borrow().misses(),
                misses0[tier],
                "档 {tier} 重入不重栅格"
            );
        }
        assert!(
            rt.atlas
                .borrow()
                .placement(glyph_cache_key(15, 'A') | faces[0].atlas_key_tag())
                .is_some(),
            "档 0 A@15 重入后放置仍在（同槽复用）"
        );

        // 4. 未知名（越界回退面）路由 dfst 键族（miss→解析原始名 MasterFont→
        //     dfst，E-0275②/MENU-EV10 §A.4）：发射即命中既有 dfst A@15 放置
        //     （零新增零重栅格）。
        let fv_unknown = rt
            .provider
            .face_view_for_font_path("Fonts\\not-a-corpus.ttf");
        fv_unknown.glyph_emit_slot(15, 'A').expect("未知名路径槽");
        assert_eq!(
            rt.atlas.borrow().len(),
            len0,
            "未知名路由 dfst 键族＝既有放置命中（零新增）"
        );
        assert_eq!(
            rt.caches[0].borrow().misses(),
            misses0[0],
            "未知名路由不重栅格（dfst cache 命中）"
        );
    }
}
