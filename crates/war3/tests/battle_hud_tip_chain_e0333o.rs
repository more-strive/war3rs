//! battle_hud_tip_chain_e0333o — tip 提示域链消费套件（HUD-TIP-W 写码窗，
//! 2026-12-14；battle 台账 R352）。
//!
//! 权威面＝`docs/evidence/e0333.md` 增补（HUD-TIP-EV63，a098532c）＋摘要
//! `evidence/summaries/e0333o-tip-ev63.txt`（零桥探针
//! `evidence/parsers/probe_e0333o_tip_ev63.py` 82/82 `--write/--check` 双跑
//! 同哈希）；验收向量＝摘要钉值行逐条复读对拍＋模型行为向量。模型来源＝
//! probe 源；产品＝`game_hud::tip_chain`（钉值机械引用／模型逐句转录）。
//! **消费窗零 REA job**（R347 取证域转窗）；期望值全部取自证据摘要/详情档
//! 钉值，绝不取自本实现输出。
//!
//! 摘要 LF 归一 sha256＝`884ef971cb68e902e3af8c2ae03be909be4b5ef9d60bbafb9bf7b7a1f5ca995e`。

#![allow(dead_code)]

#[path = "../src/bin/game_client/session_hud.rs"]
mod session_hud;

mod common;

use std::path::Path;

use session_hud::{EmissionInputs, HudSessionLink};
use war3::fdf::tree::StringDomain;
use war3::game_hud::emission as em;
use war3::game_hud::resources::build_contract as bc;
use war3::game_hud::resources::food_cap;
use war3::game_hud::resources::hover::HoverOp;
use war3::game_hud::resources::tooltip_frame as tf;
use war3::game_hud::resources::tooltip_keys::L10n;
use war3::game_hud::resources::upkeep;
use war3::game_hud::tip_chain as tc;
use war3::render::frameui::{DrawQuad, GlyphProvider};

const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
/// 摘要路径（R347 零桥探针产物）。
const SUMMARY: &str = "summaries/e0333o-tip-ev63.txt";
/// 摘要 LF 归一 sha256 钉（双跑同哈希——R347 台账登记值）。
const SUMMARY_SHA: &str = "884ef971cb68e902e3af8c2ae03be909be4b5ef9d60bbafb9bf7b7a1f5ca995e";
/// 摘要检查计数（82/82）。
const SUMMARY_CHECKS: usize = 82;
/// Game.dll 基准 sha256（探针 S1 身份行）。
const GAME_DLL_SHA: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// UI 单尺度/全局 Y 缩放（E-0005 缺省，e0333f 同值先例）。
const UI_SCALE: f32 = 800.0;
const Y_SCALE: f32 = 1.0;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256(bytes: &[u8]) -> String {
    hex(&common::sha256(bytes))
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    sha256(&lf)
}

fn read_lines(rel: &str) -> Vec<String> {
    let p = Path::new(EVIDENCE).join(rel);
    String::from_utf8(std::fs::read(&p).unwrap_or_else(|e| panic!("读 {p:?}: {e}")))
        .expect("utf8")
        .lines()
        .map(str::to_string)
        .collect()
}

/// 摘要行读取（sha256/计数守卫内联）。
fn summary_lines() -> Vec<String> {
    let raw = std::fs::read(Path::new(EVIDENCE).join(SUMMARY)).expect("摘要在场");
    assert_eq!(sha256_lf(&raw), SUMMARY_SHA, "摘要 sha256 钉（LF 归一）");
    let lines: Vec<String> = String::from_utf8(raw)
        .expect("utf8")
        .lines()
        .map(str::to_string)
        .collect();
    let pass = lines
        .iter()
        .find(|l| l.starts_with("PASS = "))
        .expect("计数行");
    assert!(
        pass.starts_with(&format!("PASS = {SUMMARY_CHECKS}  FAIL = 0")),
        "摘要计数行守卫：{pass}"
    );
    lines
}

/// 摘要钉值行负载（`[PASS] <前缀>` 行尾最后一个 `(...)` 内文；无负载⇒None）。
fn payload(lines: &[String], prefix: &str) -> Option<String> {
    let line = lines
        .iter()
        .find(|l| l.starts_with(&format!("[PASS] {prefix}")))
        .unwrap_or_else(|| panic!("摘要行缺席：{prefix}"));
    let open = line.rfind('(')?;
    let close = line.rfind(')')?;
    Some(line[open + 1..close].to_string())
}

/// 摘要钉值行存在性（无负载行）。
fn has_line(lines: &[String], prefix: &str) -> bool {
    lines
        .iter()
        .any(|l| l.starts_with(&format!("[PASS] {prefix}")))
}

/// 摘要负载里的十六进制目标集文本（`['0x…', '0x…']`→u32 序）。
fn parse_va_list(text: &str) -> Vec<u32> {
    text.split(',')
        .filter_map(|s| {
            let t = s.trim().trim_matches(['[', ']', '\'', ' ']);
            t.strip_prefix("0x")
                .map(|h| u32::from_str_radix(h, 16).expect("VA 解析"))
        })
        .collect()
}

/// 合成语料域（e0333b 同例——FDF StringList 合成装载）。
fn domain(pairs: &[(&str, &str)]) -> StringDomain {
    let body: String = pairs
        .iter()
        .map(|(k, v)| format!("    {k} \"{v}\",\n"))
        .collect();
    let fdf = format!("StringList {{\n{body}}}\n");
    let doc = war3::fdf::parse(&fdf).expect("FDF 解析");
    StringDomain::from_documents(std::iter::once(&doc)).expect("域构建")
}

/// 最小字形供给（e0333f FixedGlyphs 同形先例）。
struct FixedGlyphs;

impl GlyphProvider for FixedGlyphs {
    fn advance(&self, _size: u16, _ch: char) -> Option<f32> {
        Some(4.0)
    }
    fn glyph_quads(&self, _text: &str, _size: u16, _base_rect: [f32; 4]) -> Vec<DrawQuad> {
        Vec::new()
    }
    fn glyph_quad(
        &self,
        _size: u16,
        _ch: char,
        rect_origin: [f32; 2],
        color: [f32; 4],
    ) -> Option<DrawQuad> {
        Some(DrawQuad {
            dst: [
                rect_origin[0],
                rect_origin[1],
                rect_origin[0] + 3.0,
                rect_origin[1] + 5.0,
            ],
            uv: [0.0; 4],
            uv_corners: None,
            texture: 7,
            color,
            frame_alpha: 1.0,
            z: None,
        })
    }
}

// ═══════════════════════════
// T01 摘要身份（S1/S2）＋RTTI 勘正锚
// ═══════════════════════════

#[test]
fn t01_summary_identity() {
    let lines = summary_lines();
    assert_eq!(
        payload(&lines, "S1.Game.dll sha256").as_deref(),
        Some(GAME_DLL_SHA),
        "Game.dll sha256 钉（摘要 S1）"
    );
    assert_eq!(
        payload(&lines, "S2.TD(vt 0x6f98f364)").as_deref(),
        Some(tc::UBER_TD_NAME),
        "uber TD 名（R117 Q3 标签勘正＝CUberToolTipWar3）"
    );
    assert_eq!(
        payload(&lines, "S2.TD(vt 0x6f98f2e4)").as_deref(),
        Some(tc::TIP_TD_NAME),
        "基类 TD 名＝CToolTipWar3"
    );
    assert_eq!(
        payload(&lines, "S2.COL uber").as_deref(),
        Some("0x6fa87a24"),
        "uber COL"
    );
    assert_eq!(tc::UBER_COL, 0x6fa8_7a24);
    assert_eq!(tc::TIP_COL, 0x6fa8_79d4);
    assert_eq!(tc::UBER_TD, 0x6fb8_e288);
    assert_eq!(tc::TIP_TD, 0x6fb8_e26c);
    assert_eq!(tc::UBER_VT, 0x6f98_f364, "VT＝R117 Q3 原址（标签勘正）");
    assert_eq!(tc::BASE_VT, 0x6f98_f2e4);
    assert_eq!(
        payload(&lines, "S2.TD(CUnitTip 0x6f9949a0)").as_deref(),
        Some(tc::UNIT_TIP_TD_NAME),
        "CUnitTip TD 面"
    );
}

// ═══════════════════════════
// T02 getter 孪生 23B 全字节（S3）
// ═══════════════════════════

#[test]
fn t02_getter_twin_bytes() {
    let lines = summary_lines();
    assert_eq!(
        payload(&lines, "S3.FUN_6f399720 全 23B").as_deref(),
        Some(tc::GETTER_NORMAL_BYTES),
        "getter 孪生·普通路 23B（摘要 S3 逐字节）"
    );
    assert_eq!(
        payload(&lines, "S3.FUN_6f3997c0 全 23B").as_deref(),
        Some(tc::GETTER_UBER_BYTES),
        "getter 孪生·uber 路 23B"
    );
    assert!(has_line(&lines, "S3.shell 尾跳 normal"), "尾跳站登记");
    assert!(has_line(&lines, "S3.shell 尾跳 uber"), "尾跳站登记");
    assert!(has_line(&lines, "S3.单例调用"), "单例 FUN_6f34f3a0 调用");
    assert_eq!(tc::GETTER_NORMAL_VA, 0x6f39_9720);
    assert_eq!(tc::GETTER_UBER_VA, 0x6f39_97c0);
    assert_eq!(tc::LAZY_NORMAL_VA, 0x6f34_f820);
    assert_eq!(tc::LAZY_UBER_VA, 0x6f34_f8b0);
}

// ═══════════════════════════
// T03 普通惰取体（S4——门/alloc/ctor/存/返/体 E8/零锚）
// ═══════════════════════════

#[test]
fn t03_lazy_normal_body() {
    let lines = summary_lines();
    // 门站字节（增补③直读 `83bec801000000`＝cmp [esi+0x1c8],0；摘要行为
    // 无负载登记行——has_line 锚＋产品常量对增补硬钉值断言）。
    assert!(has_line(&lines, "S4.门站 cmp [esi+0x1c8],0"), "门站登记");
    assert_eq!(
        tc::LAZY_NORMAL_GATE_BYTES,
        "83bec801000000",
        "门站字节（增补③直读）"
    );
    assert_eq!(
        payload(&lines, "S4.alloc 链 (0,0x18ee,CGameUI.cpp,0x180)").as_deref(),
        Some("0,0x18ee,CGameUI.cpp,0x180"),
        "alloc 链四元组"
    );
    assert_eq!(tc::LAZY_NORMAL_ALLOC, 0x180, "分配块 0x180B");
    assert_eq!(tc::LAZY_NORMAL_ALLOC_LINE, 0x18ee, "CGameUI.cpp 行");
    assert_eq!(tc::LAZY_NORMAL_RANGE.0, 0x6f34_f820, "体界起（增补③）");
    assert_eq!(tc::LAZY_NORMAL_RANGE.1, 0x6f34_f8a2, "体界止（131B）");
    assert_eq!(tc::BASE_CTOR_VA, 0x6f38_4770, "基 ctor");
    assert!(
        has_line(&lines, "S4.基构 FUN_6f384770 调站"),
        "基 ctor 调站登记（站 0x6f34f87e＝增补③）"
    );
    assert!(has_line(&lines, "S4.存站 [esi+0x1c8]"), "存站登记");
    assert_eq!(
        tc::LAZY_NORMAL_STORE_BYTES,
        "8986c8010000",
        "存站字节（增补③直读）"
    );
    assert!(has_line(&lines, "S4.返读 [esi+0x1c8]"), "返读站登记");
    let body_e8 = parse_va_list(&payload(&lines, "S4.体 E8 目标集={alloc,基构}").expect("体 E8"));
    assert_eq!(
        body_e8,
        tc::LAZY_NORMAL_BODY_E8,
        "体 E8 恰 {{alloc, 基 ctor}}"
    );
    assert!(
        has_line(&lines, "S4.体零锚站(无 FUN_6f0bd8a0)"),
        "零锚站结构化事实"
    );
}

// ═══════════════════════════
// T04 uber 孪生锚站（S5）＋y=0.1625f 位型
// ═══════════════════════════

#[test]
fn t04_uber_anchor_stations() {
    let lines = summary_lines();
    // 孪生锚站三行（摘要无负载登记；字节自增补③直读：站 0x6f34f92f/40/48）。
    assert!(has_line(&lines, "S5.y=0.1625f imm"), "y 立即数站登记");
    assert_eq!(
        tc::UBER_ANCHOR_Y_BYTES,
        "c74424046666263e",
        "y=0.1625f 立即数字节（增补③直读）"
    );
    assert!(has_line(&lines, "S5.锚 rel=[esi+0x428]"), "锚 rel 站登记");
    assert_eq!(
        tc::UBER_ANCHOR_REL_BYTES,
        "ffb628040000",
        "锚 rel=[esi+0x428] 字节（增补③直读）"
    );
    assert!(
        has_line(&lines, "S5.锚站 call FUN_6f0bd8a0"),
        "锚 call 站登记"
    );
    assert_eq!(
        tc::UBER_ANCHOR_CALL_BYTES,
        "e853dfd6ff",
        "锚 call 字节（增补③直读）"
    );
    // imm32 小端位型交叉核：立即数字节 `6666263e`（LE）→ 0x3e266666 ＝
    // LAZY_ANCHOR_Y 0.1625f 位型。
    assert_eq!(tf::LAZY_ANCHOR_Y.to_bits(), 0x3e26_6666, "0.1625f 位型");
    assert_eq!(&tc::UBER_ANCHOR_Y_BYTES[8..], "6666263e", "imm32 小端面");
    assert_eq!(tf::CGAMEUI_ANCHOR_REL_OFF, 0x428);
    assert_eq!(tf::LAZY_ANCHOR, (8, 8, 0.0, 1), "惰取锚 own8↔id8");
}

// ═══════════════════════════
// T05 离开体（S6——簿记/getter 分派/隐/vt/清）
// ═══════════════════════════

#[test]
fn t05_button_leave_body() {
    let lines = summary_lines();
    // 六站登记行（摘要无负载；字节自增补④直读）。
    assert!(has_line(&lines, "S6.簿记读 [esi+0x188]"), "簿记读站登记");
    assert_eq!(
        tc::BUTTON_LEAVE_BOOKKEEPING_BYTES,
        "8b8688010000",
        "簿记读站字节（增补④直读）"
    );
    assert!(
        has_line(&lines, "S6.call FUN_6f399720(类 1)"),
        "普通 getter 调站登记（站 0x6f39a522＝增补④）"
    );
    assert!(
        has_line(&lines, "S6.call FUN_6f3997c0(类 2)"),
        "uber getter 调站登记（站 0x6f39a52e＝增补④）"
    );
    assert!(has_line(&lines, "S6.[tip+0x90]=0"), "隐站登记");
    assert_eq!(
        tc::BUTTON_LEAVE_HIDE_BYTES,
        "c7819000000000",
        "隐站字节（增补④直读）"
    );
    assert!(has_line(&lines, "S6.call [vt+0x64] 隐"), "vt 隐调登记");
    assert_eq!(
        tc::BUTTON_LEAVE_VT_CALL_BYTES,
        "ff5064",
        "vt 隐调字节（增补④直读）"
    );
    assert!(has_line(&lines, "S6.簿记清 [esi+0x188]=0"), "簿记清站登记");
    assert_eq!(
        tc::BUTTON_LEAVE_CLEAR_BYTES,
        "c7868801000000000000",
        "簿记清站字节（增补④直读）"
    );
    assert_eq!(tc::BUTTON_LEAVE_VA, 0x6f39_a510);
    assert_eq!(
        tc::BUTTON_LEAVE_RANGE,
        (0x6f39_a510, 0x6f39_a553),
        "68B 体界"
    );
    assert_eq!(tc::BUTTON_BOOKKEEPING_OFF, 0x188);
    assert_eq!(tc::BUTTON_UBER_GATE_OFF, 0x1b4);
}

// ═══════════════════════════
// T06 getter 分支（S7）＋行为向量
// ═══════════════════════════

#[test]
fn t06_getter_branch() {
    let lines = summary_lines();
    assert!(has_line(&lines, "S7.cmp [esi+0x1b4]"), "按钮 uber 门比较站");
    assert!(has_line(&lines, "S7.cmp [eax+0x1d0]"), "偏好缓存比较站");
    assert!(
        has_line(&lines, "S7.uber getter 调站"),
        "uber getter 调站登记（站 0x6f3b5047＝增补⑩(d)/S12 E8 谱）"
    );
    assert!(has_line(&lines, "S7.tip vt+0x74 调站"), "vt+0x74 调站登记");
    assert!(
        has_line(&lines, "S7.包装 FUN_6f3aec00 调站"),
        "包装调站登记"
    );
    assert_eq!(tc::BUTTON_TRIGGER_VA, 0x6f3b_5010);
    assert_eq!(tc::SLOT23_BODY_VA, 0x6f3a_2270);
    assert_eq!(tc::SLOT24_BODY_VA, 0x6f3a_2900);
    // 行为向量（增补⑩(d) 分支语义）：gate==0 ∧ pref≠0 → uber；其余普通。
    assert_eq!(tc::getter_branch(0, 1), tc::TipKind::Uber);
    assert_eq!(tc::getter_branch(0, 0), tc::TipKind::Normal);
    assert_eq!(tc::getter_branch(1, 1), tc::TipKind::Normal);
    assert_eq!(tc::getter_branch(1, 0), tc::TipKind::Normal);
}

// ═══════════════════════════
// T07 偏好缓存（S8——ctor 写站/键 push/0x3f 续写）
// ═══════════════════════════

#[test]
fn t07_pref_cache_station() {
    let lines = summary_lines();
    // 写站/键 push（摘要无负载；字节自增补⑥直读：站 0x6f34b712/0x6f34b705）。
    assert!(
        has_line(&lines, "S8.[edi+0x1d0]=eax 站"),
        "ctor 偏好缓存写站登记"
    );
    assert_eq!(
        tc::PREF_CACHE_STORE_BYTES,
        "8987d0010000",
        "ctor 偏好缓存写站字节（增补⑥直读）"
    );
    assert!(has_line(&lines, "S8.键 0x2a push"), "键 push 登记");
    assert_eq!(tc::PREF_KEY_PUSH_BYTES, "6a2a", "键 push 字节（增补⑥直读）");
    assert!(has_line(&lines, "S8.FUN_6f023e00 调站"), "偏好原语调站");
    assert!(
        has_line(&lines, "S8.FUN_6f023ed0 调站(键 0x2a)"),
        "偏好读体调站"
    );
    assert!(
        has_line(&lines, "S8.[edi+0x1d4]=eax 站(键 0x3f)"),
        "0x3f 续写站"
    );
    assert!(
        has_line(&lines, "S8.宿主=CGameUI ctor 体界"),
        "宿主 resolve（ev63-d）"
    );
    assert_eq!(tc::CGAMEUI_PREF_CACHE_OFF, 0x1d0);
    assert_eq!(tc::CGAMEUI_PREF_CACHE_3F_OFF, 0x1d4);
    assert_eq!(tc::PREFERENCE_ID, 0x2a);
    assert_eq!(tc::CGAMEUI_NORMAL_TIP_OFF, 0x1c8);
    assert_eq!(tc::CGAMEUI_UBER_TIP_OFF, 0x1cc);
}

// ═══════════════════════════
// T08 E8 普查钉（S12——六体站表）
// ═══════════════════════════

#[test]
fn t08_e8_census() {
    let lines = summary_lines();
    let leave = parse_va_list(&payload(&lines, "S12.E8 6f39a510 恰 1 站").expect("S12 负载"));
    assert_eq!(leave, [tc::BUTTON_LEAVE_E8_SITE], "离开体唯一直连");
    let trig = parse_va_list(&payload(&lines, "S12.E8 6f3b5010 恰 1 站").expect("S12 负载"));
    assert_eq!(trig, [tc::BUTTON_TRIGGER_E8_SITE], "触发体唯一直连");
    let hand = parse_va_list(&payload(&lines, "S12.E8 6f3a7400 恰 1 站").expect("S12 负载"));
    assert_eq!(hand, [tc::HANDLER_E8_SITE], "处理器唯一直连");
    let disp = parse_va_list(&payload(&lines, "S12.E8 6f3a07d0 恰 0 站").expect("S12 负载"));
    assert!(disp.is_empty(), "分发体 E8=0（双通道负＝指针/虚表派发）");
    assert_eq!(tc::DISPATCH_BODY_VA, 0x6f3a_07d0);
    let g1 = parse_va_list(&payload(&lines, "S12.E8 6f399720 恰 3 站").expect("S12 负载"));
    assert_eq!(g1, tc::GETTER_NORMAL_E8_SITES, "getter 普通路恰 3 站");
    let g2 = parse_va_list(&payload(&lines, "S12.E8 6f3997c0 恰 3 站").expect("S12 负载"));
    assert_eq!(g2, tc::GETTER_UBER_E8_SITES, "getter uber 路恰 3 站");
    // 惰取 caller 族计数（14/21 站＝增补⑤）。
    assert_eq!(
        parse_va_list(&payload(&lines, "S12.E8 FUN_6f34f820 恰 14 站").expect("S12 负载")).len(),
        14
    );
    assert_eq!(
        parse_va_list(&payload(&lines, "S12.E8 FUN_6f34f8b0 恰 21 站").expect("S12 负载")).len(),
        21
    );
}

// ═══════════════════════════
// T09 语料表（S13——11 键全表＋覆盖序）
// ═══════════════════════════

#[test]
fn t09_war3skins_corpus() {
    let lines = summary_lines();
    assert!(
        has_line(&lines, "S13.War3Patch war3skins.txt 720 行"),
        "生效档行数"
    );
    assert_eq!(tc::WAR3SKINS_COVERING_MPQ, "War3Patch.mpq");
    assert_eq!(tc::WAR3SKINS_LEGACY_MPQ, "war3.mpq");
    assert_eq!(tc::WAR3SKINS_DEFAULT.len(), 11, "[Default] ToolTip 键恰 11");
    let keys: Vec<String> = payload(&lines, "S13.[Default] ToolTip 键恰 11")
        .expect("键集负载")
        .split(',')
        .map(|s| s.trim().trim_matches(['[', ']', '\'', ' ']).to_string())
        .collect();
    for (k, v) in tc::WAR3SKINS_DEFAULT {
        assert!(keys.contains(&k.to_string()), "键 {k} 在摘要键集");
        assert_eq!(tc::skin_texture_path(k), Some(v), "键 {k} 查表直返");
    }
    // 覆盖序语义：War3Patch 11 键生效；旧版 7 键子集被覆盖（行存在性）。
    assert!(
        has_line(&lines, "S13.war3.mpq [Default] ToolTip 键集(旧版 7 键)"),
        "旧版子集行"
    );
    assert_eq!(
        tc::skin_texture_path("ToolTipBackground"),
        Some("UI\\Widgets\\ToolTips\\Human\\human-tooltip-background.blp")
    );
    assert_eq!(
        tc::skin_texture_path("ToolTipBorder"),
        Some("UI\\Widgets\\ToolTips\\Human\\human-tooltip-border.blp")
    );
    assert_eq!(
        tc::skin_texture_path("UnitTipBackground"),
        Some("UI\\Widgets\\ToolTips\\Human\\human-tooltip-background2.blp")
    );
    assert_eq!(
        tc::skin_texture_path("ToolTipStonesIcon"),
        Some("UI\\Widgets\\ToolTips\\Human\\ToolTipStonesIcon.blp")
    );
    assert_eq!(tc::skin_texture_path("NoSuchTextureKey"), None);
}

// ═══════════════════════════
// T10 模型链：普通惰取＋离开面（增补③④行为向量）
// ═══════════════════════════

#[test]
fn t10_lazy_normal_and_leave_models() {
    // 普通惰取：槽空建帧（alloc 0x180/基 ctor parent=0/存槽 op 序）＋零锚。
    let mut face = tc::CGameUITipFace::default();
    let (frame, ops) = tc::lazy_get_normal(&mut face).expect("缺席路建帧");
    assert_eq!(face.normal_slot, Some(1), "槽置位（[CGameUI+0x1c8]）");
    assert_eq!(ops[0], "alloc_0x180B_line_0x18ee");
    assert_eq!(ops[1], "base_ctor_FUN_6f384770(tip,0,1)_parent0");
    assert_eq!(*ops.last().expect("尾 op"), "store_0x1c8");
    assert!(
        !frame
            .ctor_anchors
            .iter()
            .any(|a| a.target == "tip" && a.rel == "cgameui_0x428"),
        "普通路零锚站（vs uber 惰取锚 slot8↔+0x428）"
    );
    assert_eq!(frame.utip_flag, 0, "派生 prep 旗清承载（基对象无 +0x184）");
    assert!(tc::lazy_get_normal(&mut face).is_none(), "命中路 None");
    assert!(face.uber_slot.is_none(), "普通惰取不写 uber 槽（槽面分立）");
    // 离开面向量：槽空 face（getter 未惰取）⇒ getter 槽读 None ⇒ 无隐（仅清）。
    let empty_face = tc::CGameUITipFace::default();
    let (ops0, bk0) = tc::button_tip_leave(1, &empty_face, None);
    assert!(ops0.contains(&tc::LeaveOp::GetNormal));
    assert!(
        !ops0.contains(&tc::LeaveOp::HideTip),
        "tip 槽空 ⇒ 无隐（槽面读）"
    );
    assert!(ops0.contains(&tc::LeaveOp::ClearBookkeeping));
    assert_eq!(bk0, 0);
    // 槽非空 face：簿记 1→普通槽 getter＋隐；2→uber；他值仅清。
    let (ops1, bk1) = tc::button_tip_leave(1, &face, None);
    assert!(ops1.contains(&tc::LeaveOp::GetNormal));
    assert!(
        ops1.contains(&tc::LeaveOp::HideTip),
        "tip 槽非零 ⇒ 隐（门过）"
    );
    assert!(ops1.contains(&tc::LeaveOp::ClearBookkeeping));
    assert_eq!(bk1, 0);
    let (ops2, _) = tc::button_tip_leave(2, &face, None);
    assert!(ops2.contains(&tc::LeaveOp::GetUber));
    assert!(
        !ops2.contains(&tc::LeaveOp::HideTip),
        "uber 槽空 ⇒ 无隐（槽面读——槽面分立）"
    );
    let (ops7, _) = tc::button_tip_leave(7, &face, None);
    assert!(
        !ops7.iter().any(|o| matches!(
            o,
            tc::LeaveOp::GetNormal | tc::LeaveOp::GetUber | tc::LeaveOp::HideTip
        )),
        "他值仅清簿记"
    );
    // 帧在场支：show_flag 清零（[tip+0x90]=0 隐站镜像）——独立 face 建。
    let mut face3 = tc::CGameUITipFace::default();
    let (mut frame2, _) = tc::lazy_get_normal(&mut face3).expect("独立 face 建帧");
    frame2.show_flag = 1;
    let (ops3, _) = tc::button_tip_leave(1, &face3, Some(&mut frame2));
    assert!(ops3.contains(&tc::LeaveOp::HideTip));
    assert_eq!(frame2.show_flag, 0, "隐站语义落帧");
}

// ═══════════════════════════
// T11 链承载·惰取开门（会话级；门供给→惰取帧在场→展示读面 show_flag 门）
// ═══════════════════════════

#[test]
fn t11_link_lazy_carrier() {
    let mut link = HudSessionLink::new(0);
    link.bind_covers(bc::HANDLER_ALLOC);
    {
        let env = link.hover_env_mut();
        env.pref_on = true;
        env.cui_field_nonzero = true;
        env.observer = false;
    }
    // 缺席域 emit：惰取承载前置跑（门过＋uber 槽空 ⇒ FUN_6f34f8b0 建 uber 帧）。
    let inputs = EmissionInputs::absent();
    let out = link.emit(&inputs);
    assert!(out.tip.is_none(), "tip 输入缺席 ⇒ 发射缺席如实");
    // 展示读面：show_flag=0（ctor 态）⇒ None＝发射门如实。
    assert!(
        link.tip_display_frame().is_none(),
        "show_flag=0 ⇒ 读面 None"
    );
}

// ═══════════════════════════
// T12 链承载·构建体路由＋回填发射（命中→Tooltip→build→show_flag→tip quad）
// ═══════════════════════════

#[test]
fn t12_link_build_route_and_feed() {
    let mut link = HudSessionLink::new(0);
    link.bind_covers(bc::HANDLER_ALLOC);
    {
        let env = link.hover_env_mut();
        env.pref_on = true;
        env.cui_field_nonzero = true;
        env.observer = false;
    }
    // oracle 基（e0333f T5 同形）：四帧矩形→盖0 内点。
    let host = [0.0f32, 0.0, 270.625, 17.44];
    let rects = em::string_frame_rects(host, UI_SCALE);
    let cover_w = bc::COVER_WIDTH * UI_SCALE;
    let cover_h = bc::COVER_HEIGHT * UI_SCALE;
    let tr0 = em::anchor_point_px(2, 0.0, 0.0, rects[0]);
    let cover0 = em::rect_from_point(2, tr0, cover_w, cover_h);
    // 构建体输入束：黄金盖支（cells=PS_GOLD 550→/10；l10n 两键合成域）。
    let dom = domain(&[
        ("COLON_GOLD", "Gold:"),
        ("RESOURCE_UBERTIP_GOLD", "Gold mined"),
    ]);
    let empty = domain(&[]);
    let cells = |state: i32| {
        Some(match state {
            1 => 550, // PS_GOLD 域原值（×10 编码表；读侧 /10 截断＝构建体支）
            _ => 0,
        })
    };
    let l10n = L10n { a: &dom, b: &empty };
    // 首发发射：命中盖0 → Tooltip → 构建（黄金支）→ TipShow。
    let inputs = EmissionInputs {
        host_px: Some(host),
        ui_scale: UI_SCALE,
        y_scale: Y_SCALE,
        provider: Some(&FixedGlyphs),
        texts: None,
        colours: None,
        fps_source: None,
        mem_source: None,
        mouse: Some([cover0[0] + 5.0, cover0[1] + 5.0]),
        texture_of: None,
        tip: None,
        host_428_px: None,
        tip_build: Some(session_hud::TipBuildInputs {
            bar: 1,
            covers: [0, 1, 2, 3],
            row_selector: 0,
            sources: upkeep::Sources::EMPTY,
            food_source: food_cap::Source::Absent,
            l10n,
            cells: &cells,
            observer_name: "",
            name_size: 256,
            ceiling: None,
            taxes: None,
        }),
    };
    let out = link.emit(&inputs);
    assert_eq!(
        out.hover_ops,
        vec![HoverOp::Deliver { code: 5 }, HoverOp::Tooltip],
        "命中环 op 序（进入码 5→构建路由）"
    );
    assert!(
        !out.gaps.contains(&"tip_build_inputs_absent"),
        "构建输入在场 ⇒ 路由跑（黄金支无缺席缺口）"
    );
    // 链帧展示读面：TipShow ⇒ show_flag=1 ⇒ Some。
    let shown = link.tip_display_frame().expect("构建后展示读面在场");
    assert_eq!(shown.show_flag, 1, "TipShow→[tip+0x90]=1");
    assert!(
        !shown.render1.text().unwrap_or_default().is_empty(),
        "行集装载落帧（黄金行文本）"
    );
    // 回填发射：链帧克隆→inputs.tip（windowed 同形）＋tip 域全供给 ⇒ tip quad。
    let chain_tip = link.tip_display_frame().cloned().expect("链帧在场");
    let feed = EmissionInputs {
        tip: Some(&chain_tip),
        host_428_px: Some([0.0, 0.0, 800.0, 600.0]),
        texture_of: Some(&|_| Some(0)),
        provider: Some(&FixedGlyphs),
        ..EmissionInputs::absent()
    };
    let out2 = link.emit(&feed);
    let tip_em = out2.tip.as_ref().expect("tip 发射在场（show_flag 门过）");
    assert!(!tip_em.quads.is_empty(), "tip quad 非空（bg 面）");
    // upkeep 盖输入缺席登记（taxes/ceiling=None）——维护盖悬停支。
    let mouse_upkeep = {
        let tr2 = em::anchor_point_px(2, 0.0, 0.0, rects[2]);
        em::rect_from_point(2, tr2, cover_w, cover_h)
    };
    let cells2 = |state: i32| {
        Some(match state {
            1 => 550,
            2 => 250,
            _ => 0,
        })
    };
    let dom2 = domain(&[
        ("COLON_GOLD", "Gold:"),
        ("COLON_LUMBER", "Lumber:"),
        ("RESOURCE_UBERTIP_GOLD", "Gold mined"),
        ("RESOURCE_UBERTIP_LUMBER", "Lumber harvested"),
    ]);
    let l10n2 = L10n {
        a: &dom2,
        b: &empty,
    };
    let inputs3 = EmissionInputs {
        host_px: Some(host),
        ui_scale: UI_SCALE,
        y_scale: Y_SCALE,
        provider: Some(&FixedGlyphs),
        texts: None,
        colours: None,
        fps_source: None,
        mem_source: None,
        mouse: Some([mouse_upkeep[0] + 5.0, mouse_upkeep[1] + 5.0]),
        texture_of: None,
        tip: None,
        host_428_px: None,
        tip_build: Some(session_hud::TipBuildInputs {
            bar: 1,
            covers: [0, 1, 2, 3],
            row_selector: 0,
            sources: upkeep::Sources::EMPTY,
            food_source: food_cap::Source::Absent,
            l10n: l10n2,
            cells: &cells2,
            observer_name: "",
            name_size: 256,
            ceiling: None,
            taxes: None,
        }),
    };
    let out3 = link.emit(&inputs3);
    assert!(
        out3.gaps.contains(&"upkeep_tip_inputs_absent"),
        "维护盖税表/上限缺席 ⇒ 缺口登记（不猜补）"
    );
    // 隐面：离开（mouse 界外）→ HideTooltip → show_flag=0 ⇒ 展示读面 None。
    let inputs4 = EmissionInputs {
        host_px: Some(host),
        ui_scale: UI_SCALE,
        y_scale: Y_SCALE,
        provider: Some(&FixedGlyphs),
        mouse: Some([-1000.0, -1000.0]),
        ..EmissionInputs::absent()
    };
    let out4 = link.emit(&inputs4);
    assert!(
        out4.hover_ops.contains(&HoverOp::HideTooltip),
        "离开支 op（码 6）"
    );
    assert!(link.tip_display_frame().is_none(), "隐后展示读面 None");
}

// ═══════════════════════════
// T13 模态/失焦形（mouse:None＋tip:None）：旧悬停清、tooltip 不残留
// （2026-12-21 顶部 HUD 测试补强窗；E-0333 H 系模态拦截＋离开面）
// ═══════════════════════════

#[test]
fn t13_link_mouse_none_tip_none_clears_hover_without_residue() {
    let mut link = HudSessionLink::new(0);
    link.bind_covers(bc::HANDLER_ALLOC);
    {
        let env = link.hover_env_mut();
        env.pref_on = true;
        env.cui_field_nonzero = true;
        env.observer = false;
    }
    // 先进悬停并建 tooltip（同 T12 首发形：命中盖 0 → Tooltip → show_flag=1）。
    let host = [0.0f32, 0.0, 270.625, 17.44];
    let rects = em::string_frame_rects(host, UI_SCALE);
    let tr0 = em::anchor_point_px(2, 0.0, 0.0, rects[0]);
    let cover0 = em::rect_from_point(
        2,
        tr0,
        bc::COVER_WIDTH * UI_SCALE,
        bc::COVER_HEIGHT * UI_SCALE,
    );
    let dom = domain(&[
        ("COLON_GOLD", "Gold:"),
        ("RESOURCE_UBERTIP_GOLD", "Gold mined"),
    ]);
    let empty = domain(&[]);
    let cells = |state: i32| Some(if state == 1 { 550 } else { 0 });
    let l10n = L10n { a: &dom, b: &empty };
    let inputs = EmissionInputs {
        host_px: Some(host),
        ui_scale: UI_SCALE,
        y_scale: Y_SCALE,
        provider: Some(&FixedGlyphs),
        mouse: Some([cover0[0] + 5.0, cover0[1] + 5.0]),
        tip_build: Some(session_hud::TipBuildInputs {
            bar: 1,
            covers: [0, 1, 2, 3],
            row_selector: 0,
            sources: upkeep::Sources::EMPTY,
            food_source: food_cap::Source::Absent,
            l10n,
            cells: &cells,
            observer_name: "",
            name_size: 256,
            ceiling: None,
            taxes: None,
        }),
        ..EmissionInputs::absent()
    };
    let out = link.emit(&inputs);
    assert!(
        out.hover_ops.contains(&HoverOp::Tooltip),
        "前置：命中建 tooltip（op 序含码 5 构建）"
    );
    assert_eq!(
        link.tip_display_frame()
            .expect("构建后展示读面在场")
            .show_flag,
        1
    );
    // 模态/失焦形：mouse=None＋tip=None（模态路径显式输入）⇒ 旧悬停经
    // 离开支清除（Deliver 码 6＋HideTooltip），show_flag 清零、tip 发射缺席。
    let out2 = link.emit_xy(&EmissionInputs::absent());
    assert_eq!(
        out2.hover_ops,
        vec![HoverOp::Deliver { code: 6 }, HoverOp::HideTooltip],
        "mouse:None ⇒ 离开支投递码 6＋隐 tooltip（先离后进序的离开半边）"
    );
    assert!(out2.cover_hit.is_none(), "无光标 ⇒ 命中读数 None");
    assert!(out2.tip.is_none(), "tip 输入缺席 ⇒ 发射缺席如实");
    assert!(
        !out2.gaps.contains(&"tip_build_inputs_absent"),
        "无悬停 ⇒ 构建路由不跑（无缺席缺口误报）"
    );
    assert!(
        link.tip_display_frame().is_none(),
        "show_flag 清零 ⇒ 读面 None（tooltip 不残留）"
    );
}
