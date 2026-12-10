//! E-0264 增补五（HEALTHBAR-EV 2026-12-10）契约 V1–V7 消费验收（HPBAR-W 纯消费写码窗，世界渲染线
//! w44 第54轮——零 REA job、零 War3.exe 启动/attach、零新 E-ID）。
//!
//! 权威面＝`docs/evidence/e0264.md` 增补五 §A–D（HEALTHBAR-EV）＋§D 契约 V1–V7。
//! 预期值一律**机械解析**（不手抄、不取自实现输出）：
//! - `evidence/summaries/e0264e-healthbar-ev.txt`（sha256 LF 钉）：69 条 `[PASS]` 钉值行逐节复读
//!   （每契约测试先复读其摘要行再断言）；
//! - `evidence/parsers/probe_e0264e_healthbar_ev.py`（sha256 钉）：表值字面量（`exp_vt`/
//!   `exp_row1`/`exp_row2`）、原始字节站（B6..B9/E1/I2/J3/J4/G6 rel32）、E8 谱（E2/E5）、
//!   `.text` imm 普查（E4 三全局/E3 四 imm）——全部自探针源解析；
//! - 行为向量域＝增补五 §A1/§A3/§A4 语义句（ctor 域表位型、双钳序、attach 站序、谓词门序
//!   全序、防抖/广播链、池四步、查重/尾插键形）。
//!
//! 字节门口径：`Game.dll` 在场且哈希过基线时跑（语料缺席＝skip-with-reason 早退）。探针的
//! op-string 级钉（D3..D6/F1..F11/H1..H3/I1/I3 等）需反汇编器，本套件不重做——由摘要 sha256
//! 钉锁探针自检（69/69）承载；套件门＝无反汇编依赖的表值/原始字节/E8/imm 面。

#![allow(dead_code)]

mod common;

#[path = "upres_e0264/support.rs"]
mod upres;

use std::path::Path;

use war3::pe::PeImage;
use war3::render::healthbar::{
    installer_register, installer_register_variant, race_letter_in_range, ActiveUnitTable,
    AttachStep, BroadcastJournal, CloneStep, DebounceOutcome, FrameLinks, HitFlashDebounce,
    InstallCall, OverlayRecord, PredicateOutcome, PredicateState, PredicateStation, PredicateView,
    SimpleStatusBar, StatusBarPool, ACTIVE_ARRAY_VA, ACTIVE_COUNT_VA, ACTIVE_TAILPUSH_POOL_VA,
    BROADCAST_KEY, COL_SIMPLE_STATUS_BAR, CTOR_MAX_BITS, CTOR_SITE_1, CTOR_SITE_2, CTOR_SITE_3,
    CTOR_VALUE_BITS, DEBOUNCE_FLAG_BIT, FACTORY_DEFAULT_CB, FACTORY_FOURCC, FACTORY_FOURCC_FN,
    FACTORY_INIT_F38, FACTORY_INIT_F44, FACTORY_INIT_F54_BITS, FACTORY_INIT_F58,
    FACTORY_INIT_PLAYER_MASK, FACTORY_TAG_TABLE_VA, FLAGS_GATE_BIT, FN_ATTACH, FN_BROADCAST,
    FN_BROADCAST_BODY, FN_BROADCAST_KEYDISP, FN_CLONE_BY_NAME, FN_CTOR, FN_FACTORY, FN_GATE1,
    FN_GATE2, FN_GET_RATIO, FN_HIT_DEBOUNCE, FN_INSTALLER, FN_INSTALLER_VARIANT, FN_LIFE_RATIO,
    FN_POOL_GROW, FN_POOL_RECONCILE, FN_PREDICATE, FN_PREDICATE2, FN_REGISTER_PRIM, FN_SAFE_RATIO,
    FN_SET_MIN_MAX_VALUE, FN_UNIT_HOOK, FRAME_NAME_TABLE, FRAME_NAME_TABLE_VA,
    GEAR_SCALEFACTOR_KEY_VA, GEAR_SECTION_SELECTION_VA, HIT_DEBOUNCE_HOST, HIT_DEBOUNCE_HOST_E8,
    INSTALL_REG_CALLSITE, LAYOUT_POOL_F03_VA, LAYOUT_POOL_F100_VA, LAYOUT_POOL_F128_VA, PDB_STR,
    PDB_STR_VA, POOL_ALLOC_COLOR_ARG, POOL_ALLOC_SITE, POOL_ALLOC_TAG_VA, POOL_GROW_E8_SITES,
    POOL_RECONCILE_E8_SITES, POOL_SLOT_SIZE, PROC_ROW1_VA, PROC_ROW2_VA, PROC_ROW_DIFF_SLOTS,
    PROC_SLOT_INSTALLER, RACE_GATE_BASE, RACE_GATE_SPAN, REG_KIND, REG_TAG, REG_TAG_VARIANT,
    SCALE_COEFF_VA, SKIN_DEFAULT_HPBAR_SMALL, TAG_LGA, TD_SIMPLE_STATUS_BAR, THRESH_03_VA,
    THRESH_06_VA, UNIT_HOOK_ONLY_E8, VT_SIMPLE_STATUS_BAR, VT_SLOT_GET_RATIO, VT_SLOT_SET_MIN_MAX,
};

/// 摘要（权威钉值行）。
pub const SUMMARY: &str = "evidence/summaries/e0264e-healthbar-ev.txt";
/// 摘要 sha256（LF 归一；＝增补五登记值）。
pub const SUMMARY_SHA256: &str = "723d7518f8691d704599ccff8acc0a064195294f1fdae9216330f9f5b8d77d3f";
/// 探针（表值/字节站机械源）。
pub const PROBE: &str = "evidence/parsers/probe_e0264e_healthbar_ev.py";
/// 探针 sha256（LF 归一；＝增补五登记值）。
pub const PROBE_SHA256: &str = "f04eecdd2878517e8007e4d5b05535badab2e993cc7faf2638dcf1d2b537d90d";

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

use std::path::PathBuf;

fn read_lf(rel: &str, pin: &str) -> String {
    let bytes = std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    assert_eq!(upres::sha256_lf(&bytes), pin, "{rel} sha256 ≠ 增补五登记值");
    String::from_utf8(lf).unwrap_or_else(|e| panic!("utf8 {rel}: {e}"))
}

static TEXTS: std::sync::OnceLock<(String, String)> = std::sync::OnceLock::new();

fn summary() -> &'static str {
    &TEXTS
        .get_or_init(|| {
            (
                read_lf(SUMMARY, SUMMARY_SHA256),
                read_lf(PROBE, PROBE_SHA256),
            )
        })
        .0
}

fn probe() -> &'static str {
    &TEXTS
        .get_or_init(|| {
            (
                read_lf(SUMMARY, SUMMARY_SHA256),
                read_lf(PROBE, PROBE_SHA256),
            )
        })
        .1
}

/// 复读摘要钉值行（`[PASS] <tag>` 起首唯一行；前缀含 tag 前段即可）。
fn pin_line(tag_prefix: &str) -> String {
    let hits: Vec<&str> = summary()
        .lines()
        .filter(|l| l.starts_with("[PASS]") && l.contains(tag_prefix))
        .collect();
    assert_eq!(hits.len(), 1, "摘要行不唯一或缺失：{tag_prefix} → {hits:?}");
    hits[0].to_string()
}

/// 探针源里 `name = [` ... `]` 的整数列表字面量（0x 十六进制/十进制）。
fn py_int_list(src: &str, name: &str) -> Vec<u32> {
    let head = format!("{name} = [");
    let s = src.find(&head).unwrap_or_else(|| panic!("探针缺 `{head}`"));
    let body_start = s + head.len();
    let e = src[body_start..].find(']').expect("列表未闭合") + body_start;
    parse_int_tokens(&src[body_start..e])
}

/// 探针源里 `marker == [` ... `]` 的整数列表字面量（E4 三全局普查表）。
fn py_cmp_list(src: &str, marker: &str) -> Vec<u32> {
    let head = format!("{marker} == [");
    let s = src.find(&head).unwrap_or_else(|| panic!("探针缺 `{head}`"));
    let body_start = s + head.len();
    let e = src[body_start..].find(']').expect("列表未闭合") + body_start;
    parse_int_tokens(&src[body_start..e])
}

/// 逗号分隔整数 token（0x 十六进制/十进制/空白跨行）。
fn parse_int_tokens(body: &str) -> Vec<u32> {
    body.split(',')
        .map(|t| t.trim())
        .filter(|t| !t.is_empty())
        .map(|t| {
            if let Some(h) = t.strip_prefix("0x") {
                u32::from_str_radix(h, 16).unwrap_or_else(|err| panic!("{t}: {err}"))
            } else {
                t.parse().unwrap_or_else(|err| panic!("{t}: {err}"))
            }
        })
        .collect()
}

// ── Game.dll 字节门本地 helper（无反汇编依赖） ──

/// `.text` 内 E8 rel32 指向 `target` 的站（E8-only；探针 `e8_callers` 同口径）。
fn e8_callers(img: &PeImage, target: u32) -> Vec<u32> {
    let base = img.image_base();
    let text = img.section(".text").expect("无 .text");
    let tva = base + text.virtual_address;
    let buf = img
        .read(
            text.virtual_address,
            text.virtual_size.min(text.raw_size) as usize,
        )
        .expect("读 .text");
    let mut out = Vec::new();
    for p in 0..buf.len().saturating_sub(5) {
        if buf[p] != 0xE8 {
            continue;
        }
        let rel = i32::from_le_bytes([buf[p + 1], buf[p + 2], buf[p + 3], buf[p + 4]]);
        if (tva + p as u32).wrapping_add(5).wrapping_add(rel as u32) == target {
            out.push(tva + p as u32);
        }
    }
    out
}

/// `.text` 原始数据内等于 `needle` 的 LE dword 位置（探针 `text_imm_refs` 同口径）。
fn text_imm_refs(img: &PeImage, needle: u32) -> Vec<u32> {
    let base = img.image_base();
    let text = img.section(".text").expect("无 .text");
    let len = text.virtual_size.min(text.raw_size) as usize;
    let buf = img.read(text.virtual_address, len).expect("读 .text");
    let key = needle.to_le_bytes();
    (0..buf.len().saturating_sub(3))
        .filter(|&i| &buf[i..i + 4] == &key[..])
        .map(|i| base + text.virtual_address + i as u32)
        .collect()
}

/// `[va, va+len)` 原始字节内是否含 LE dword `needle`（imm 在函数带内；非指令解码级）。
fn imm_in_span(img: &PeImage, va: u32, len: usize, needle: u32) -> bool {
    let buf = upres::bytes_at(img, va, len);
    let key = needle.to_le_bytes();
    buf.windows(4).any(|w| w == &key[..])
}

/// `[va..]` 原始字节 == hex 串（原始字节站门）。
fn bytes_eq(img: &PeImage, va: u32, hex: &str) -> bool {
    let want: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|k| u8::from_str_radix(&hex[k..k + 2], 16).unwrap())
        .collect();
    upres::bytes_at(img, va, want.len()) == want.as_slice()
}

/// `[va, va+len)` 内 E8 rel32 指向 `target` 的站（E8-only span 普查；call rel32 无绝对 imm）。
fn e8_in_span(img: &PeImage, va: u32, len: usize, target: u32) -> bool {
    let buf = upres::bytes_at(img, va, len);
    for p in 0..buf.len().saturating_sub(5) {
        if buf[p] != 0xE8 {
            continue;
        }
        let rel = i32::from_le_bytes([buf[p + 1], buf[p + 2], buf[p + 3], buf[p + 4]]);
        if (va + p as u32).wrapping_add(5).wrapping_add(rel as u32) == target {
            return true;
        }
    }
    false
}

/// rel32（E8/E9 站 `site` 处的位移解码）。
fn rel32_at(img: &PeImage, site: u32) -> i32 {
    let b = upres::bytes_at(img, site + 1, 4);
    i32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

// ── T0：摘要身份钉 ──

#[test]
fn t0_summary_identity_pin() {
    // 复读装载即核两件 sha256（read_lf 断言）与摘要 69/69 形态
    let s = summary();
    let _ = probe();
    assert!(s.contains("# 断言 69/69 PASS"), "摘要头计数行缺失");
    assert_eq!(
        s.lines().filter(|l| l.starts_with("[PASS]")).count(),
        69,
        "[PASS] 行数≠69"
    );
    assert!(
        !s.lines().any(|l| l.starts_with("[FAIL]")),
        "摘要含 [FAIL] 行"
    );
    // A1 行＝dll 基线（与 upres 底座同基）
    let a1 = pin_line("A1 dll sha256");
    assert!(a1.contains("e04d1716603c075e"), "A1 行基线异常：{a1}");
}

// ── V1：ctor 域表／类锚字节门 ──

#[test]
fn v1_ctor_domain_and_class_anchors() {
    // 复读摘要钉值行（D1/D2/C3/C4）
    assert!(pin_line("D1 CSimpleStatusBar vt").contains("6f0b99c0 6f0bc080"));
    assert!(pin_line("D2 COL=vt-4").contains("0x6fb7d66c"));
    assert!(pin_line("C3 布局浮点池").contains("0.3/128.0/1.0"));
    assert!(pin_line("C4 PDB 串").contains("CSimpleStatusBar.cpp"));

    // 产品 ctor 域表（FUN_6f0bbfa0：+0x124=0/+0x128=0/+0x12c=100.0f/+0x130=50.0f/+0x134=0）
    assert_eq!(CTOR_MAX_BITS, 0x42c8_0000);
    assert_eq!(CTOR_VALUE_BITS, 0x4248_0000);
    let bar = SimpleStatusBar::new();
    assert_eq!(
        (bar.dirty, bar.min.to_bits(), bar.frame),
        (0, 0u32, None),
        "ctor 域表（+0x124/+0x128/+0x134）"
    );
    assert_eq!(bar.max.to_bits(), CTOR_MAX_BITS, "+0x12c max 位型");
    assert_eq!(bar.value.to_bits(), CTOR_VALUE_BITS, "+0x130 现值位型");
    // 类锚常量＝探针钉值（D1/D2/C4 语义）
    assert_eq!(VT_SIMPLE_STATUS_BAR, 0x6f95_cabc);
    assert_eq!(
        COL_SIMPLE_STATUS_BAR, 0x6fa6_fb14,
        "COL＝[vt−4] 所存指针值（非 vt−4 地址）"
    );
    assert_eq!(TD_SIMPLE_STATUS_BAR, 0x6fb7_d66c);
    assert_eq!(PDB_STR_VA, 0x6f95_cb30);
    assert_eq!(PDB_STR, "CSimpleStatusBar.cpp");

    // Game.dll 字节门：vt 29 槽逐 dword（探针 exp_vt 机械解析）＋COL/TD/PDB/浮点池
    let Some(data) = upres::game_dll() else {
        return;
    };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    let exp_vt = py_int_list(probe(), "exp_vt");
    assert_eq!(exp_vt.len(), 29, "exp_vt 槽数");
    let got_vt: Vec<u32> = (0..29)
        .map(|k| upres::u32_at(&img, VT_SIMPLE_STATUS_BAR + 4 * k as u32))
        .collect();
    assert_eq!(got_vt, exp_vt, "D1 vt 29 槽逐 dword");
    // 槽位交叉：vt+27/vt+28＝产品方法锚
    assert_eq!(got_vt[VT_SLOT_SET_MIN_MAX], FN_SET_MIN_MAX_VALUE, "vt+27");
    assert_eq!(got_vt[VT_SLOT_GET_RATIO], FN_GET_RATIO, "vt+28");
    // D2：[vt−4]=COL 且 COL+12=TD
    assert_eq!(
        upres::u32_at(&img, VT_SIMPLE_STATUS_BAR - 4),
        COL_SIMPLE_STATUS_BAR,
        "D2 [vt−4]=COL"
    );
    assert_eq!(
        upres::u32_at(&img, COL_SIMPLE_STATUS_BAR + 12),
        TD_SIMPLE_STATUS_BAR,
        "D2 COL+12=TD"
    );
    // C4：PDB 串逐字节
    assert_eq!(upres::cstr_va(&img, PDB_STR_VA), PDB_STR, "C4 PDB 串");
    // C3：布局浮点池三位型
    assert_eq!(
        upres::u32_at(&img, LAYOUT_POOL_F03_VA),
        0x3E99_999A,
        "C3 0.3f"
    );
    assert_eq!(
        upres::u32_at(&img, LAYOUT_POOL_F128_VA),
        0x4300_0000,
        "C3 128.0f"
    );
    assert_eq!(
        upres::u32_at(&img, LAYOUT_POOL_F100_VA),
        0x3F80_0000,
        "C3 1.0f"
    );
    // 方法锚常量（D3..D6 宿主）
    assert_eq!(FN_CTOR, 0x6f0b_bfa0);
    assert_eq!(FN_SET_MIN_MAX_VALUE, 0x6f0b_c2e0);
    assert_eq!(FN_GET_RATIO, 0x6f0b_c080);
    assert_eq!(FN_ATTACH, 0x6f0b_c220);
    assert_eq!(FN_CLONE_BY_NAME, 0x6f0b_c130);
}

// ── V1：SetMinMaxValue 双钳序／GetRatio 行为向量 ──

#[test]
fn v1_set_min_max_value_clamp_and_ratio() {
    // 复读摘要钉值行（D4/D5）
    assert!(pin_line("D4 vt+27").contains("+0x130"));
    assert!(pin_line("D5 vt+28").contains("(cur-min)/(max-min)"));

    // 双钳序：低于取 min／介于取 v／高于取 max；每次写 +0x130＋脏旗
    let mut b = SimpleStatusBar::new();
    b.set_min_max_value(-5.0);
    assert_eq!(b.value, 0.0, "低于 min→取 min（=+0x128）");
    assert_eq!(b.dirty, 1, "写后 [+0x124]=1");
    b.set_min_max_value(37.5);
    assert_eq!(b.value, 37.5, "介于→取 v");
    b.set_min_max_value(250.0);
    assert_eq!(b.value, 100.0, "高于 max→取 max（=+0x12c）");
    // 边界等值：v==min / v==max 属「介于」（comiss 非严格）
    b.set_min_max_value(0.0);
    assert_eq!(b.value, 0.0);
    b.set_min_max_value(100.0);
    assert_eq!(b.value, 100.0);

    // GetRatio＝(cur−min)/(max−min)
    let mut c = SimpleStatusBar::new();
    assert_eq!(c.get_ratio(), 0.5, "ctor 域（50−0)/100");
    c.set_min_max_value(25.0);
    assert_eq!(c.get_ratio(), 0.25, "25/100");
    c.min = -10.0;
    c.max = 10.0;
    c.value = 0.0;
    assert_eq!(c.get_ratio(), 0.5, "(0−(−10))/20＝10/20");
    // divss IEEE 形：0/0→QNaN（引擎 divss 同语义）
    let mut d = SimpleStatusBar::new();
    d.min = 5.0;
    d.max = 5.0;
    d.value = 5.0;
    assert!(d.get_ratio().is_nan(), "min==max＝0/0→divss QNaN");
}

// ── V2：attach 解绑/绑序（FUN_6f0bc220） ──

#[test]
fn v2_attach_unbind_bind_order() {
    // 复读摘要钉值行（D6）
    assert!(pin_line("D6 FUN_6f0bc220 attach").contains("[this+0x134]=frame"));

    // 旧帧在：解绑→绑定→[帧+0xe4]=1→[+0x134]=帧＋脏旗（站序＝增补五 §A1）
    let mut b = SimpleStatusBar::new();
    let mut links = FrameLinks::default();
    let steps_old = b.attach(0x1111, &mut links);
    assert_eq!(
        steps_old,
        vec![
            AttachStep::Bind(0x1111),
            AttachStep::SetBoundFlag(0x1111),
            AttachStep::StoreField(0x1111),
            AttachStep::MarkDirty,
        ],
        "无旧帧＝四步"
    );
    assert_eq!(b.frame, Some(0x1111));
    assert_eq!(b.dirty, 1);
    assert_eq!(links.flag_of(0x1111), 1, "[帧+0xe4]=1");
    // 二次 attach：旧帧 vt+8(1) 解绑在绑前
    let steps = b.attach(0x2222, &mut links);
    assert_eq!(
        steps,
        vec![
            AttachStep::UnbindOld(0x1111),
            AttachStep::Bind(0x2222),
            AttachStep::SetBoundFlag(0x2222),
            AttachStep::StoreField(0x2222),
            AttachStep::MarkDirty,
        ],
        "解绑在绑前（V2 绑序）"
    );
    assert_eq!(b.frame, Some(0x2222), "[+0x134]=新帧");
    assert_eq!(links.flag_of(0x1111), 0, "旧帧解绑");
    assert_eq!(links.flag_of(0x2222), 1, "[新帧+0xe4]=1");
    assert_eq!(b.dirty, 1);
}

// ── V6：按名克隆（FUN_6f0bc130）＋池增容（FUN_6f3b1630） ──

struct FoundRegistry(&'static str);

impl war3::render::healthbar::FrameRegistry for FoundRegistry {
    fn find(&self, name: &str) -> Option<u32> {
        (name == self.0).then_some(0x5157)
    }
}

struct MissRegistry;

impl war3::render::healthbar::FrameRegistry for MissRegistry {
    fn find(&self, _name: &str) -> Option<u32> {
        None
    }
}

#[test]
fn v6_clone_by_name_paths() {
    // 复读摘要钉值行（C1/C2）
    assert!(pin_line("C1 五帧名串逐字节") == "[PASS] C1 五帧名串逐字节");
    assert!(
        pin_line("C2 名指针表").contains("6f98e6a8 6f98e6c0 6f98e6d4 6f98e3bc 6f98e6e8 6f98e3bc")
    );

    // (a) [+0x134]≠0 短路返 1（journal 空）
    let mut b = SimpleStatusBar::new();
    b.frame = Some(0x42);
    let mut links = FrameLinks::default();
    let (ok, steps) = b.clone_by_name(
        "SimpleHpBarConsole",
        &FoundRegistry("SimpleHpBarConsole"),
        &mut links,
    );
    assert!(ok, "短路返 1");
    assert!(steps.is_empty(), "短路＝零站");
    assert_eq!(b.frame, Some(0x42), "挂帧不动");

    // (b) 查名命中：分配→构造→查→init→attach
    let mut c = SimpleStatusBar::new();
    let (ok, steps) = c.clone_by_name(
        SKIN_DEFAULT_HPBAR_SMALL,
        &FoundRegistry(SKIN_DEFAULT_HPBAR_SMALL),
        &mut links,
    );
    assert!(ok);
    assert_eq!(
        steps,
        vec![
            CloneStep::Alloc,
            CloneStep::Construct,
            CloneStep::LookupFound,
            CloneStep::InitFromDef,
            CloneStep::Attach,
        ],
        "克隆站序（0xe8B→构造→查名→FUN_6f0bd750→FUN_6f0bc220）"
    );
    assert_eq!(c.frame, Some(0x5157), "attach 落 [+0x134]");
    assert_eq!(c.dirty, 1);
    assert_eq!(links.flag_of(0x5157), 1);

    // (c) 查名败：分配→构造→查名败→释放、返 0
    let mut d = SimpleStatusBar::new();
    let (ok, steps) = d.clone_by_name("Nope", &MissRegistry, &mut links);
    assert!(!ok, "查名败返 0");
    assert_eq!(
        steps,
        vec![
            CloneStep::Alloc,
            CloneStep::Construct,
            CloneStep::LookupMiss,
            CloneStep::Release
        ],
        "败支站序（vt+8(1) 释放）"
    );
    assert_eq!(d.frame, None, "不挂帧");

    // Game.dll 字节门：C2 名指针表六项逐 dword＝产品转录；E1 池分配站 push 序
    let Some(data) = upres::game_dll() else {
        return;
    };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    for (i, (va, name)) in FRAME_NAME_TABLE.iter().enumerate() {
        let got = upres::u32_at(&img, FRAME_NAME_TABLE_VA + 4 * i as u32);
        assert_eq!(&got, va, "C2 表[{i}] dword");
        assert_eq!(upres::cstr_va(&img, got), *name, "C1 表[{i}] 名串");
    }
    assert_eq!(
        FRAME_NAME_TABLE
            .iter()
            .filter(|(v, _)| *v == 0x6f98_e3bc)
            .count(),
        2,
        "C2 SimpleHpBarConsoleSmall 两槽同指"
    );
    assert!(
        bytes_eq(&img, POOL_ALLOC_SITE, "6a006a3f685030996f6838010000"),
        "E1 池分配站 push 序（0/0x3f/tag/0x138）"
    );
    assert_eq!(POOL_SLOT_SIZE, 0x138);
    assert_eq!(POOL_ALLOC_TAG_VA, 0x6f993_050);
    assert_eq!(POOL_ALLOC_COLOR_ARG, 0x3f);
    assert_eq!(war3::render::healthbar::CLONE_ALLOC_SIZE, 0xe8);
}

#[test]
fn v6_pool_growth_four_step() {
    // 复读摘要钉值行（E5 池宿主谱）
    assert!(!pin_line("E5 走查宿主 E8 谱").is_empty());

    let mut pool = StatusBarPool::default();
    let mut links = FrameLinks::default();
    let steps = pool.grow_to(
        2,
        None,
        &FoundRegistry(SKIN_DEFAULT_HPBAR_SMALL),
        &mut links,
    );
    assert_eq!(steps.len(), 8, "两槽×四步");
    for k in 0..2 {
        let s = &steps[k * 4..k * 4 + 4];
        assert_eq!(
            s[0],
            PoolGrowStepShortcut::alloc(),
            "槽{k} 步1 分配（0x138/tag/0x3f/0）"
        );
        assert_eq!(
            s[1],
            PoolGrowStepShortcut::ctor(),
            "槽{k} 步2 ctor（100.0f/50.0f 位型）"
        );
        assert_eq!(
            s[2],
            PoolGrowStepShortcut::skin(SKIN_DEFAULT_HPBAR_SMALL),
            "槽{k} 步3 皮肤基名（缺省 SimpleHpBarConsoleSmall）"
        );
        assert_eq!(
            s[3],
            PoolGrowStepShortcut::clone_by(SKIN_DEFAULT_HPBAR_SMALL),
            "槽{k} 步4 按名克隆"
        );
    }
    assert_eq!(pool.slots.len(), 2, "[+0x134] 现数");
    for slot in &pool.slots {
        assert_eq!(slot.max.to_bits(), CTOR_MAX_BITS);
        assert_eq!(slot.value.to_bits(), CTOR_VALUE_BITS);
    }
    // 覆写名（CustomSkin 注入面＝显式输入）
    let mut pool2 = StatusBarPool::default();
    let steps2 = pool2.grow_to(
        1,
        Some("CustomSkin"),
        &FoundRegistry("CustomSkin"),
        &mut links,
    );
    assert_eq!(
        steps2[2],
        PoolGrowStepShortcut::skin("CustomSkin"),
        "皮肤覆写名入步3"
    );
    // 目标数 ≤ 现数＝零操作
    let steps3 = pool2.grow_to(1, None, &MissRegistry, &mut links);
    assert!(steps3.is_empty(), "n≤现数＝零步");

    // Game.dll 字节门：E5 E8 谱（池增容/对账/走查四宿主）＋E6 死支零引用
    let Some(data) = upres::game_dll() else {
        return;
    };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    assert_eq!(
        e8_callers(&img, FN_POOL_GROW),
        POOL_GROW_E8_SITES,
        "E5 池增容 E8 谱"
    );
    assert_eq!(
        e8_callers(&img, FN_POOL_RECONCILE),
        POOL_RECONCILE_E8_SITES,
        "E5 池对账 E8 谱"
    );
    assert_eq!(
        e8_callers(&img, 0x6f3a_c130),
        vec![0x6f36_8950],
        "E5 FUN_6f3ac130 唯一 E8（healthbars 键旗带）"
    );
    assert_eq!(
        e8_callers(&img, 0x6f39_90c0),
        vec![0x6f67_c6c5],
        "E5 FUN_6f3990c0"
    );
    assert_eq!(
        e8_callers(&img, 0x6f39_1530),
        vec![0x6f1c_202f, 0x6f1c_2be8],
        "E5 FUN_6f391530 对"
    );
    assert_eq!(
        upres::dword_refs(&img, 0x6f3a_7d10),
        Vec::<u32>::new(),
        "E6 FUN_6f3a7d10 全镜像零引用"
    );
}

/// 池步断言捷径（保测试行宽）。
mod PoolGrowStepShortcut {
    use war3::render::healthbar::PoolGrowStep;
    pub fn alloc() -> PoolGrowStep {
        PoolGrowStep::Alloc {
            size: 0x138,
            tag: 0x6f993_050,
        }
    }
    pub fn ctor() -> PoolGrowStep {
        PoolGrowStep::Ctor {
            max_bits: 0x42c8_0000,
            value_bits: 0x4248_0000,
        }
    }
    pub fn skin(name: &str) -> PoolGrowStep {
        PoolGrowStep::SkinBaseName(name.to_string())
    }
    pub fn clone_by(name: &str) -> PoolGrowStep {
        PoolGrowStep::CloneByName(name.to_string())
    }
}

// ── V7：活动总表查重/尾插键形 ──

#[test]
fn v7_active_table_dedup_tailpush() {
    // 复读摘要钉值行（E2/E4）
    assert!(pin_line("E2 FUN_6f3b37f0").contains("唯一 E8=0x6f67c6d7"));

    // 键形：[esi+0x124]==unit 线性查重；未命中且扫尽→尾插
    let mut t = ActiveUnitTable::default();
    assert!(t.insert_unique(0xA), "首插 A");
    assert!(!t.insert_unique(0xA), "A 已在＝查重命中不重插");
    assert!(t.insert_unique(0xB));
    assert!(t.insert_unique(0xC));
    assert_eq!(t.count, 3, "计数");
    assert_eq!(t.keys, vec![0xA, 0xB, 0xC], "尾插序");
    assert!(!t.insert_unique(0xB));
    assert_eq!(t.keys, vec![0xA, 0xB, 0xC], "命中不追加");
    // 扫描域＝count（数组长于计数段不参与）
    t.keys.push(0xD);
    assert_eq!(t.scanned_len(), 3, "扫描域=[+count]");
    assert!(!t.insert_unique(0xA), "count 段查重命中");

    // Game.dll 字节门：E2 唯一 E8＋E3 imm 带＋E4 三全局普查表
    let Some(data) = upres::game_dll() else {
        return;
    };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    assert_eq!(
        e8_callers(&img, FN_UNIT_HOOK),
        vec![UNIT_HOOK_ONLY_E8],
        "E2"
    );
    // E3：'lga+' tag＋GEAR 两串＋scale 系数 imm 在 FUN_6f3b37f0 带（0x180B，探针同跨度）
    assert!(imm_in_span(&img, FN_UNIT_HOOK, 0x180, TAG_LGA), "E3 'lga+'");
    assert!(
        imm_in_span(&img, FN_UNIT_HOOK, 0x180, GEAR_SCALEFACTOR_KEY_VA),
        "E3 'ScaleFactor' 串"
    );
    assert!(
        imm_in_span(&img, FN_UNIT_HOOK, 0x180, GEAR_SECTION_SELECTION_VA),
        "E3 'SelectionCircle' 节串"
    );
    assert!(
        imm_in_span(&img, FN_UNIT_HOOK, 0x180, SCALE_COEFF_VA),
        "E3 系数池"
    );
    // E4：三全局 .text imm 普查表（探针机械解析）
    let p = probe();
    assert_eq!(
        text_imm_refs(&img, ACTIVE_COUNT_VA),
        py_cmp_list(p, "img.text_imm_refs(0x6FBE6DD8)"),
        "E4 计数全局 11 站"
    );
    assert_eq!(
        text_imm_refs(&img, ACTIVE_ARRAY_VA),
        py_cmp_list(p, "img.text_imm_refs(0x6FBE6DDC)"),
        "E4 数组全局 8 站"
    );
    assert_eq!(
        text_imm_refs(&img, ACTIVE_TAILPUSH_POOL_VA),
        py_cmp_list(p, "img.text_imm_refs(0x6FBE6DD4)"),
        "E4 尾插池全局 7 站"
    );
}

// ── V3：谓词门序全序（FUN_6f5f3680） ──

/// 全过基线视图（gates 过/race 'A'/旗清/safe 高）。
fn view_base(life: f32, safe: f32) -> PredicateView {
    PredicateView {
        gate1_nonzero: false,
        gate2_nonzero: true,
        life_ratio: life,
        race_byte: b'A',
        flags5c: 0,
        safe_ratio: safe,
    }
}

#[test]
fn v3_predicate_station_order_and_gates() {
    // 复读摘要钉值行（F5/F6/F7/F8/F10）
    assert!(pin_line("F5 阈值常量").contains("0x6fb593f4/0x6fb593d8"));
    assert!(pin_line("F6 三帧防抖").contains("cmp 3"));
    assert!(pin_line("F7 race 字母门").contains("cmp 0x19"));
    assert!(pin_line("F8 0x40000000 门") == "[PASS] F8 0x40000000 门");
    assert!(pin_line("F10 显旗").contains("[esi+0x10]=1"));

    // 门1≠0：[+0xc]=1＋返 1
    let mut st = PredicateState::default();
    st.threshold = 0.55;
    let mut j = Vec::new();
    let v = PredicateView {
        gate1_nonzero: true,
        ..view_base(0.5, 1.0)
    };
    assert_eq!(
        st.predicate_6f5f3680(&v, &mut j),
        PredicateOutcome::Return1Gate1
    );
    assert_eq!(j, vec![PredicateStation::Gate1]);
    assert_eq!(st.gate1_flag, 1, "[+0xc]=1");
    assert_eq!(st.display_flag, 0);

    // 门2==0：返 1；门1旗无清站＝保持
    let mut j = Vec::new();
    let v = PredicateView {
        gate1_nonzero: false,
        gate2_nonzero: false,
        ..view_base(0.5, 1.0)
    };
    assert_eq!(
        st.predicate_6f5f3680(&v, &mut j),
        PredicateOutcome::Return1Gate2
    );
    assert_eq!(j, vec![PredicateStation::Gate1, PredicateStation::Gate2]);
    assert_eq!(st.gate1_flag, 1, "门1旗保持（无清站在档）");
    assert_eq!(st.debounce, 0, "低于 0.6 前防抖计不动");

    // 三帧防抖：life=0.2（<0.6 计数；≤0.3 落安全比、safe<阈值＝帧1/2 返 1 不置显旗），
    // 帧3 ==3 短路返 0 且显旗仍 0（==3 支不置显旗的字段级观察面）；
    // （U-HP5：≥0.6 不复位＝帧4 计 4 续行）
    let mut st2 = PredicateState::default();
    st2.threshold = 0.55;
    let v = view_base(0.2, 0.4);
    let mut j = Vec::new();
    assert_eq!(
        st2.predicate_6f5f3680(&v, &mut j),
        PredicateOutcome::Return1SafeBelow,
        "帧1：debounce 0→1，0.2≤0.3→安全比<阈值返 1"
    );
    assert_eq!(st2.debounce, 1);
    let mut j = Vec::new();
    assert_eq!(
        st2.predicate_6f5f3680(&v, &mut j),
        PredicateOutcome::Return1SafeBelow,
        "帧2：1→2"
    );
    assert_eq!(st2.debounce, 2);
    let mut j = Vec::new();
    assert_eq!(
        st2.predicate_6f5f3680(&v, &mut j),
        PredicateOutcome::Return0Debounce,
        "帧3：==3 短路返 0"
    );
    assert_eq!(
        j,
        vec![
            PredicateStation::Gate1,
            PredicateStation::Gate2,
            PredicateStation::Ratio06Debounce
        ]
    );
    assert_eq!(st2.display_flag, 0, "==3 支不置显旗");
    let mut j = Vec::new();
    assert_eq!(
        st2.predicate_6f5f3680(&v, &mut j),
        PredicateOutcome::Return1SafeBelow,
        "帧4：计 4（==3 等值判不再短路）→续行至安全比支"
    );
    assert_eq!(st2.debounce, 4);

    // race 门：'A'..'Z' 在域（0x41..0x5A）；出域（'1'/'a'/'['/0x40）＝门败返 1（U-HP1 承载）
    assert!(race_letter_in_range(b'A'));
    assert!(
        race_letter_in_range(b'Z'),
        "0x5A−0x41=0x19 恰在域（cmp 0x19 边界含）"
    );
    assert!(!race_letter_in_range(b'['), "0x5B−0x41=0x1A 出域");
    assert!(!race_letter_in_range(b'a'), "小写出域（仅 'A'..'Z' 收窄）");
    assert!(!race_letter_in_range(b'1'));
    assert!(!race_letter_in_range(0x40), "0x40−0x41 回绕出域");
    let mut st3 = PredicateState::default();
    st3.threshold = 0.55;
    let mut j = Vec::new();
    let v = PredicateView {
        race_byte: b'1',
        ..view_base(0.2, 1.0)
    };
    assert_eq!(
        st3.predicate_6f5f3680(&v, &mut j),
        PredicateOutcome::Return1RaceGate
    );
    assert_eq!(
        j,
        vec![
            PredicateStation::Gate1,
            PredicateStation::Gate2,
            PredicateStation::Ratio06Debounce,
            PredicateStation::RaceGate,
        ]
    );
    assert_eq!(st3.debounce, 1, "race 前防抖已计");

    // 0x40000000 门：置位＝门败返 1（U-HP2 承载）
    let mut st4 = PredicateState::default();
    st4.threshold = 0.55;
    let mut j = Vec::new();
    let v = PredicateView {
        flags5c: FLAGS_GATE_BIT,
        ..view_base(0.2, 1.0)
    };
    assert_eq!(
        st4.predicate_6f5f3680(&v, &mut j),
        PredicateOutcome::Return1FlagsGate
    );
    assert_eq!(
        j,
        vec![
            PredicateStation::Gate1,
            PredicateStation::Gate2,
            PredicateStation::Ratio06Debounce,
            PredicateStation::RaceGate,
            PredicateStation::FlagsGate,
        ]
    );

    // 0.3 站：life>0.3→显支（增补五字面读法，U-HP3）；life≤0.3→落安全比站
    let mut st5 = PredicateState::default();
    st5.threshold = 0.55;
    let mut j = Vec::new();
    let v = view_base(0.2, 1.0);
    assert_eq!(
        st5.predicate_6f5f3680(&v, &mut j),
        PredicateOutcome::Return0Display,
        "0.2≤0.3→安全比支"
    );
    // 全序八站（V3 契约全序）
    assert_eq!(
        j,
        vec![
            PredicateStation::Gate1,
            PredicateStation::Gate2,
            PredicateStation::Ratio06Debounce,
            PredicateStation::RaceGate,
            PredicateStation::FlagsGate,
            PredicateStation::Ratio03,
            PredicateStation::SafeRatio,
            PredicateStation::Display,
        ],
        "门序全序＝门1→门2→0.6→race→0x40000000→0.3→安全比→显支"
    );
    assert_eq!(st5.display_flag, 1, "显支 [+0x10]=1");

    // 安全比 jb（<阈值）→返 1；≥阈值→显支
    let mut st6 = PredicateState::default();
    st6.threshold = 0.55;
    let mut j = Vec::new();
    let v = view_base(0.2, 0.4);
    assert_eq!(
        st6.predicate_6f5f3680(&v, &mut j),
        PredicateOutcome::Return1SafeBelow,
        "0.4<0.55→返 1"
    );
    assert_eq!(
        j.last(),
        Some(&PredicateStation::SafeRatio),
        "显支不入 journal"
    );
    assert_eq!(st6.display_flag, 0);

    // 阈值常量位型（[0x6fb593f4]=0.6f／[0x6fb593d8]=0.3f）
    assert_eq!(f32::from_bits(0x3f19_999a), 0.6);
    assert_eq!(f32::from_bits(0x3e99_999a), 0.3);
    assert_eq!(THRESH_06_VA, 0x6fb5_93f4);
    assert_eq!(THRESH_03_VA, 0x6fb5_93d8);
    assert_eq!(FN_PREDICATE, 0x6f5f_3680);
    assert_eq!(FN_PREDICATE2, 0x6f5e_b390);
    assert_eq!(FN_GATE1, 0x6f66_e630);
    assert_eq!(FN_GATE2, 0x6f67_c450);
    assert_eq!(FN_LIFE_RATIO, 0x6f39_8ff0);
    assert_eq!(FN_SAFE_RATIO, 0x6f05_28b0);
    assert_eq!(RACE_GATE_BASE, 0x41);
    assert_eq!(RACE_GATE_SPAN, 0x19);

    // Game.dll 字节门：F5 两阈值池位型＋谓词带 imm
    let Some(data) = upres::game_dll() else {
        return;
    };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    assert_eq!(
        upres::u32_at(&img, THRESH_06_VA),
        0x3f19_999a,
        "F5 [0x6fb593f4]=0.6f"
    );
    assert_eq!(
        upres::u32_at(&img, THRESH_03_VA),
        0x3e99_999a,
        "F5 [0x6fb593d8]=0.3f"
    );
    assert!(
        imm_in_span(&img, FN_PREDICATE, 0x200, THRESH_06_VA)
            && imm_in_span(&img, FN_PREDICATE, 0x200, THRESH_03_VA),
        "F5 两常量 imm 在谓词带"
    );
}

// ── V4：安装体注册七参形（FUN_6f5e61b0）＋两处理器表 ──

#[test]
fn v4_installer_call_shape_and_proc_rows() {
    // 复读摘要钉值行（G6/B3/B4）
    assert!(pin_line("G6 注册形").contains("0x1f)→FUN_6f661060"));
    assert!(pin_line("B3 槽9") == "[PASS] B3 槽9=安装体两行同值");
    assert!(pin_line("B4 差异槽集").contains("{0,10,11,12,13,14,16}"));

    // 七参注册形：(cb=0x6f5f3680, 0xb, &ctx, arg1, *arg2, *arg3, 0x1f)
    let call: InstallCall = installer_register(0xAA, 0x11, 0x22, 0x33);
    assert_eq!(
        call.pushes,
        [FN_PREDICATE, REG_KIND, 0xAA, 0x11, 0x22, 0x33, REG_TAG],
        "七参 push 序"
    );
    assert_eq!(call.call_target, FN_FACTORY, "调用目标＝FUN_6f661060");
    assert_eq!((REG_KIND, REG_TAG, REG_TAG_VARIANT), (0xb, 0x1f, 0x1d));
    // 变体形：cb=FUN_6f5eb390/tag 0x1d
    let call2 = installer_register_variant(0xAA, 0x11, 0x22, -1);
    assert_eq!(
        call2.pushes,
        [
            FN_PREDICATE2,
            REG_KIND,
            0xAA,
            0x11,
            0x22,
            0xffff_ffff,
            REG_TAG_VARIANT
        ],
        "变体七参形"
    );
    assert_eq!(call2.call_target, FN_FACTORY);
    // 工厂记录初形（探针 J2 钉域）
    let rec = OverlayRecord::initial(FN_PREDICATE, REG_KIND);
    assert_eq!(
        (
            rec.cb,
            rec.kind,
            rec.f08,
            rec.player_mask,
            rec.f30,
            rec.f34,
            rec.f38,
            rec.f44,
            rec.f54_bits,
            rec.f58
        ),
        (
            FN_PREDICATE,
            0xb,
            -1,
            FACTORY_INIT_PLAYER_MASK,
            -1,
            0,
            FACTORY_INIT_F38,
            FACTORY_INIT_F44,
            FACTORY_INIT_F54_BITS,
            FACTORY_INIT_F58,
        ),
        "记录初形（[esi+0]=cb/[+0xc]=0xffff/[+0x38]=0x118/[+0x44]=-1/[+0x58]=0x80）"
    );
    assert_eq!(FACTORY_INIT_PLAYER_MASK, 0xffff);
    assert_eq!(FACTORY_INIT_F38, 0x118);
    assert_eq!(FACTORY_INIT_F44, 0xffff_ffff);
    assert_eq!(FACTORY_INIT_F58, 0x80);
    assert_eq!(FACTORY_INIT_F54_BITS, 0x7f80_0000, "FLT_MAX");
    assert_eq!(FACTORY_DEFAULT_CB, 0x6f67_1fb0, "J1 缺省回调");

    // Game.dll 字节门：B1/B2 两行 20 槽逐 dword（探针机械解析）＋B5/B6..B9/G6/G7/J3/J4
    let Some(data) = upres::game_dll() else {
        return;
    };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    let p = probe();
    let exp_row1 = py_int_list(p, "exp_row1");
    let exp_row2 = py_int_list(p, "exp_row2");
    let got1: Vec<u32> = (0..20)
        .map(|k| upres::u32_at(&img, PROC_ROW1_VA + 4 * k as u32))
        .collect();
    let got2: Vec<u32> = (0..20)
        .map(|k| upres::u32_at(&img, PROC_ROW2_VA + 4 * k as u32))
        .collect();
    assert_eq!(got1, exp_row1, "B1 row1");
    assert_eq!(got2, exp_row2, "B2 row2");
    assert_eq!(
        got1[PROC_SLOT_INSTALLER], FN_INSTALLER,
        "B3 row1 槽9=安装体"
    );
    assert_eq!(
        got2[PROC_SLOT_INSTALLER], FN_INSTALLER,
        "B3 row2 槽9=安装体"
    );
    let diff: Vec<usize> = (0..20).filter(|&k| got1[k] != got2[k]).collect();
    assert_eq!(diff, PROC_ROW_DIFF_SLOTS, "B4 差异槽集");
    assert_eq!(PROC_ROW_DIFF_SLOTS, [0, 10, 11, 12, 13, 14, 16]);
    assert!(
        upres::dword_refs(&img, PROC_ROW1_VA).is_empty(),
        "B5 row1 零 dword 引用"
    );
    assert!(
        upres::dword_refs(&img, PROC_ROW2_VA).is_empty(),
        "B5 row2 零 dword 引用"
    );
    assert!(
        bytes_eq(&img, CTOR_SITE_1, "c70668b7a06f"),
        "B6 构造站1 [esi]=0x6fa0b768"
    );
    assert!(
        bytes_eq(&img, CTOR_SITE_2, "c70664b3a06f"),
        "B7 构造站2 [esi]=0x6fa0b364"
    );
    assert!(
        bytes_eq(&img, CTOR_SITE_3, "c70664aba06f"),
        "B8 构造站3 [esi]=0x6fa0ab64"
    );
    // B9 构造站同形前置：push 0xc8（imm32）＋E8→FUN_6f04d0a0
    assert!(bytes_eq(&img, 0x6f55_2ad9, "68c8000000"), "B9 push 0xc8");
    assert_eq!(upres::bytes_at(&img, 0x6f55_2ae1, 1), &[0xe8], "B9 E8");
    assert_eq!(
        rel32_at(&img, 0x6f55_2ae1),
        (0x6f04_d0a0u32.wrapping_sub(0x6f55_2ae1 + 5)) as i32,
        "B9 call→FUN_6f04d0a0"
    );
    // G6：安装体内注册 E8 站 rel32→FUN_6f661060；G7 零 E8 caller
    assert_eq!(
        upres::bytes_at(&img, INSTALL_REG_CALLSITE, 1),
        &[0xe8],
        "G6 E8"
    );
    assert_eq!(
        rel32_at(&img, INSTALL_REG_CALLSITE),
        (FN_FACTORY.wrapping_sub(INSTALL_REG_CALLSITE + 5)) as i32,
        "G6 rel32→FUN_6f661060"
    );
    assert!(e8_callers(&img, FN_INSTALLER).is_empty(), "G7 零 E8 调用站");
    // J3：tag 跳表 32 项全落体尾内＋两端点
    let jt: Vec<u32> = (0..32)
        .map(|k| upres::u32_at(&img, FACTORY_TAG_TABLE_VA + 4 * k as u32))
        .collect();
    assert!(
        jt.iter().all(|&v| (0x6f66_1173..0x6f66_1bf0).contains(&v)),
        "J3 全落体尾内"
    );
    assert_eq!(jt[31], 0x6f66_13de, "J3 jt[31]");
    assert_eq!(jt[11], 0x6f66_1191, "J3 jt[11]");
    // J4：'u3w+' 常量体字节
    assert!(
        bytes_eq(&img, FACTORY_FOURCC_FN, "b87533772bc3"),
        "J4 mov eax,0x2b773375; ret"
    );
    assert_eq!(FACTORY_FOURCC, 0x2b77_3375);
    assert_eq!(FN_FACTORY, 0x6f66_1060);
    assert_eq!(FN_INSTALLER, 0x6f5e_61b0);
    assert_eq!(FN_INSTALLER_VARIANT, 0x6f5e_60b0);
    assert_eq!(FN_REGISTER_PRIM, 0x6f02_f230);
    assert_eq!(INSTALL_REG_CALLSITE, 0x6f5e_6268);
    assert_eq!(PROC_ROW1_VA, 0x6fa0_ab38);
    assert_eq!(PROC_ROW2_VA, 0x6fa0_b338);
}

// ── V5：受击暂显防抖（FUN_6f5e3e10）→0xd0006 广播（FUN_6f662bc0） ──

#[test]
fn v5_debounce_and_broadcast_chain() {
    // 复读摘要钉值行（I2）
    assert!(pin_line("I2 事件键").contains("0xd01bf"));

    // 门关（+0x20&0x1000==0）：零操作
    let mut d = HitFlashDebounce {
        flags_20: 0,
        unit_30: Some(7),
        counter_158: 0,
    };
    assert_eq!(d.step(true), None, "门关零操作");
    assert_eq!(d.step(false), None);
    // 门开：FUN_6f5e60b0≠0→清 0；否则 inc
    let mut d = HitFlashDebounce {
        flags_20: DEBOUNCE_FLAG_BIT,
        unit_30: Some(7),
        counter_158: 0,
    };
    assert_eq!(
        d.step(true),
        Some(DebounceOutcome::CounterReset),
        "变体≠0→[+0x158]=0"
    );
    assert_eq!(d.counter_158, 0);
    assert_eq!(d.step(false), Some(DebounceOutcome::CounterInc(1)));
    assert_eq!(d.step(false), Some(DebounceOutcome::CounterInc(2)));
    // ≥3：FUN_6f0434f0(&[+0x184])＋FUN_6f662bc0(unit,1)
    match d.step(false) {
        Some(DebounceOutcome::Triggered(bj)) => {
            assert_eq!(
                bj,
                BroadcastJournal {
                    unit: 7,
                    flag: 1,
                    key: BROADCAST_KEY,
                    chain: (FN_BROADCAST_KEYDISP, FN_BROADCAST_BODY),
                },
                "广播链 journal（unit/flag=1/0xd0006/两链体）"
            );
        }
        other => panic!("≥3 应触发广播：{other:?}"),
    }
    assert_eq!(d.counter_158, 3, "计数恰 3");
    assert_eq!(DEBOUNCE_FLAG_BIT, 0x1000);
    assert_eq!(BROADCAST_KEY, 0xd0006);
    assert_eq!(FN_BROADCAST, 0x6f66_2bc0);
    assert_eq!(FN_BROADCAST_KEYDISP, 0x6f67_3200);
    assert_eq!(FN_BROADCAST_BODY, 0x6f66_2bf0);
    assert_eq!(FN_HIT_DEBOUNCE, 0x6f5e_3e10);
    assert_eq!(HIT_DEBOUNCE_HOST, 0x6f4c_5ca0);
    assert_eq!(HIT_DEBOUNCE_HOST_E8, 0x6f4c_5cb8);

    // Game.dll 字节门：I2 守卫字节＋唯一 E8；广播键 imm 在 FUN_6f662bc0 带
    let Some(data) = upres::game_dll() else {
        return;
    };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    assert!(
        bytes_eq(&img, 0x6f4c_5ca6, "817808bf010d00"),
        "I2 守卫字节 cmp [eax+8],0xd01bf"
    );
    assert_eq!(
        e8_callers(&img, FN_HIT_DEBOUNCE),
        vec![HIT_DEBOUNCE_HOST_E8],
        "I2 唯一 E8"
    );
    assert!(
        imm_in_span(&img, FN_BROADCAST, 0x60, BROADCAST_KEY),
        "I3 广播键 0xd0006 imm（mov ecx,0xd0006）在 FUN_6f662bc0 带"
    );
    assert!(
        e8_in_span(&img, FN_BROADCAST, 0x60, FN_BROADCAST_KEYDISP)
            && e8_in_span(&img, FN_BROADCAST, 0x60, FN_BROADCAST_BODY),
        "I3 call→FUN_6f673200／FUN_6f662bf0（rel32）"
    );
    assert!(
        e8_in_span(&img, FN_HIT_DEBOUNCE, 0x200, FN_INSTALLER_VARIANT),
        "I1 call→FUN_6f5e60b0（rel32）"
    );
    assert!(
        e8_in_span(&img, FN_HIT_DEBOUNCE, 0x200, FN_BROADCAST),
        "I1 call→FUN_6f662bc0"
    );
    assert!(
        e8_in_span(&img, FN_HIT_DEBOUNCE, 0x200, 0x6f04_34f0),
        "I1 call→FUN_6f0434f0"
    );
}
