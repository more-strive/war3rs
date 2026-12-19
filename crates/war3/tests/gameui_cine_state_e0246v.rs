//! E-0246 增补批 v 可写刀「CGameUI [0x180] 电影场景模式域机」契约套件
//! （MENU-CGAMEUI-W 消费写码窗·menu 台账 R492·2026-12-19；消费窗零 REA job
//! 零 War3.exe 启动/attach 零运行期探针 零视觉判读）。
//!
//! 权威面＝`docs/evidence/e0246.md` 增补批 t⑤／u③／v②／w①（S1b·勘正②）／
//! x④＋批 s③乙。验收向量＝`evidence/summaries/e246{v-runaway,w-armhosts,
//! x-hotkeychain,t-domains,u-callees,s-naming}.txt`（LF 归一 sha256 身份钉）
//! ＋探针 SEQ 列表文本（`evidence/parsers/probe_e246{v,w,s,u,x}_*_ev.py`＝
//! 模型来源，机械解析不手抄）＋Game.dll 字节锚（身份门 e04d1716…；语料缺席
//! ＝skip-with-reason）。
//!
//! 产品面＝`war3::glue::gameui::cine_state`（钉值机械引用／模型逐句转录）；
//! 同域既有面对拍＝`game_hud::portrait::busy::load_trigger`（E-0333 同体模型）／
//! `world_runtime::misc_ui_flow::CinematicUiState::show_interface`（E-0328 四态
//! 写方）／`hudframes::cgameui`（E-0193 CinematicPanel ctor 链）。**期望值绝不
//! 取自本实现输出**——桩语义由探针 SEQ 元组机械解码（cmp 立即数／add 基值／
//! 门值／虚调偏移／返回值）后与产品常量、行为逐项对拍。

#![allow(dead_code)]

mod common;

use std::path::Path;
use std::sync::OnceLock;

use common::sha256;
use war3::game_hud::cine_gate::{
    self, ShowInterfaceOp, FRAME_SLOT_400, INTERFACE_STATE_OFF, SHOW_INTERFACE_VA,
};
use war3::game_hud::frame_chain::CGAMEUI_VT as HUD_FRAME_CHAIN_CGAMEUI_VT;
use war3::game_hud::portrait::busy::{
    self, BusyOp, GameUiView, LoadEnv, BRANCH_LOAD_VA, CGAMEUI_BRANCH_SLOT_OFF, CGAMEUI_MODE_OFF,
    CGAMEUI_PORTRAIT_SLOT_OFF, CGAMEUI_PREF_OFF, ORCH_VA, TRIGGER_VA,
};
use war3::game_hud::portrait::Portrait;
use war3::game_input::handler_stack::CGAMEUI_SLOT3_DISPATCH;
use war3::glue::gameui::cine_state::{self, domain, targets, Id30Op, SceneChannel};
use war3::hudframes::{CtorFrameBuildKind, CGAMEUI_CTOR_FRAMES};
use war3::pe::PeImage;
use war3::world_runtime::misc_ui_flow::{
    CinematicUiState, INTERFACE_FADEIN, INTERFACE_FADEOUT, INTERFACE_HIDDEN, INTERFACE_SHOWN,
};

const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// 摘要身份钉（LF 归一 sha256＝`docs/evidence/e0246.md` 各批验收行登记值）。
const SUMMARY_PINS: [(&str, &str); 6] = [
    (
        "summaries/e246v-runaway.txt",
        "d39a5383319b9999b59ff3cae9e7bd294d23250e74b4702c7327a13c4c5e8c79",
    ),
    (
        "summaries/e246w-armhosts.txt",
        "d9c58949a584c5408c7f1c577db175f8fe8f690414cecbb17364a52cc4eb7594",
    ),
    (
        "summaries/e246x-hotkeychain.txt",
        "60d64702a367eff94c14a828a52126103f21cc2b8e5d4c55d6b1f1527c06b3cb",
    ),
    (
        "summaries/e246t-domains.txt",
        "f61599dfa2f2f702d2f14404360414e5983a176174f2180044a09393a883da7c",
    ),
    (
        "summaries/e246u-callees.txt",
        "3e4423ef314e161d3a6de1864b195d10ac5cd0f7ac2234ac6be3acc3da2bc46f",
    ),
    (
        "summaries/e246s-naming.txt",
        "f11cc378e36d64519776c4efca5ec01cade1fde7ebadacd9d492dc5f539e40ae",
    ),
];

// 探针源（SEQ 列表＝模型来源）。
const PROBE_V: &str = "parsers/probe_e246v_runaway_ev.py";
const PROBE_W: &str = "parsers/probe_e246w_armhosts_ev.py";
const PROBE_S: &str = "parsers/probe_e246s_naming_ev.py";
const PROBE_U: &str = "parsers/probe_e246u_callees_ev.py";
const PROBE_X: &str = "parsers/probe_e246x_hotkeychain_ev.py";
/// 详情档（批 t⑤ 值域行注册源）。
const DOC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/evidence/e0246.md");

// 体字节 sha256 整流锚（各批验收行登记值）。
const ID30_STUB_SHA256: &str = "7b447b13ba288ed0f473779f74492cb73d59fa037103f537230dd318937a1636";
const ID0_HOST_SHA256: &str = "a87be4df48ddffc502c445e0242f0b7eadf6713205a964e4228ce6a74571b3e7";
const SCENE_BACKEND_SHA256: &str =
    "fecabe617cd1e3b794ebcc3e02bcd2eca24c5be504c9e29a75efd4da1ddd6977";

// ─────────────────────────
// 证据件读取与解析
// ─────────────────────────

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(b: &[u8]) -> String {
    let mut lf = b.to_vec();
    lf.retain(|&c| c != b'\r');
    hex(&sha256(&lf))
}

fn read(rel: &str) -> Vec<u8> {
    let p = Path::new(EVIDENCE).join(rel);
    std::fs::read(&p)
        .unwrap_or_else(|e| panic!("证据件缺失（语料门不静默绿）：{} — {}", p.display(), e))
}

fn text(rel: &str) -> String {
    String::from_utf8_lossy(&read(rel)).into_owned()
}

fn lines_of(rel: &str) -> Vec<String> {
    text(rel).lines().map(str::to_owned).collect()
}

/// 含 `needle` 的首条 `[PASS]` 行（缺失即 panic＝钉不静默）。
fn pass_line(lines: &[String], needle: &str) -> String {
    lines
        .iter()
        .find(|l| l.starts_with("[PASS] ") && l.contains(needle))
        .cloned()
        .unwrap_or_else(|| panic!("摘要缺 PASS 钉：{needle}"))
}

/// 含 `needle` 的首行（任意段头）。
fn any_line(lines: &[String], needle: &str) -> String {
    lines
        .iter()
        .find(|l| l.contains(needle))
        .cloned()
        .unwrap_or_else(|| panic!("档缺行：{needle}"))
}

fn num(s: &str) -> i64 {
    let s = s.trim();
    if let Some(t) = s.strip_prefix("0x") {
        i64::from_str_radix(t, 16)
    } else {
        i64::from_str_radix(s, 10)
    }
    .unwrap_or_else(|e| panic!("非数值 {s:?}：{e}"))
}

/// `op_str` 末段立即数（`"eax, 3"`／`"dl, 0xff"`）。
fn last_imm(op: &str) -> i64 {
    num(op.rsplit(", ").next().unwrap())
}

/// `op_str` 内 `[reg + 0xNN]` 的位移。
fn disp_of(op: &str) -> i64 {
    let p = op.find("+ 0x").unwrap_or_else(|| panic!("无位移：{op}"));
    let q = op[p..].find(']').unwrap() + p;
    num(&op[p + 2..q])
}

/// 探针源内行首 `NAME = [` 的 `("mn", "op"),` 元组列表机械解析。
fn parse_seq(src: &str, name: &str) -> Vec<(String, String)> {
    let head = format!("\n{name} = ");
    let at = src
        .find(&head)
        .unwrap_or_else(|| panic!("探针缺 SEQ 列表 {name}"));
    let open = src[at..].find('[').unwrap() + at;
    let close = src[open..].find("\n]").unwrap() + open;
    src[open + 1..close]
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            if !l.starts_with("(\"") {
                return None;
            }
            let l = l.trim_end_matches(',').trim_end_matches(')');
            let l = &l["(\"".len()..];
            let (m, o) = l.split_once("\", \"").unwrap();
            Some((m.to_string(), o.trim_end_matches('"').to_string()))
        })
        .collect()
}

/// 探针源内行首 `NAME = [...]` 的单行字符串列表机械解析（单/双引号形）。
fn parse_str_list(src: &str, name: &str) -> Vec<String> {
    let head = format!("\n{name} = [");
    let at = src
        .find(&head)
        .unwrap_or_else(|| panic!("探针缺字符串列表 {name}"));
    let open = src[at..].find('[').unwrap() + at;
    let close = src[open..].find(']').unwrap() + open;
    src[open + 1..close]
        .split(',')
        .map(|t| t.trim().trim_matches(|c| c == '\'' || c == '"').to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

/// 行内 `0x6f356503/5cd/7a3/86a` 形简写地址展开（后项取首项高位；全按
/// 十六进制读——简写段无 `0x` 前缀）。
fn expand_short(s: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let mut base = 0u32;
    for (i, part) in s.split('/').enumerate() {
        let v = u32::from_str_radix(part.trim().trim_start_matches("0x"), 16)
            .unwrap_or_else(|e| panic!("简写地址 {part:?}：{e}"));
        if i == 0 {
            base = v;
            out.push(v);
        } else {
            out.push((base & !0xfff) | (v & 0xfff));
        }
    }
    out
}

/// 行内全部 `0x` 前缀地址（按出现序）。
fn addrs_of(line: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let b = line.as_bytes();
    let mut i = 0;
    while i + 2 <= b.len() {
        if b[i] == b'0' && b[i + 1] == b'x' {
            let mut j = i + 2;
            while j < b.len() && b[j].is_ascii_hexdigit() {
                j += 1;
            }
            if j > i + 2 {
                out.push(u32::from_str_radix(&line[i + 2..j], 16).unwrap());
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

// ─────────────────────────
// Game.dll（身份门；缺席＝skip-with-reason）
// ─────────────────────────

static DLL: OnceLock<Option<&'static [u8]>> = OnceLock::new();

fn game_dll() -> Option<&'static [u8]> {
    *DLL.get_or_init(|| {
        let p = Path::new(GAME_DLL);
        if !p.exists() {
            return None;
        }
        let data = std::fs::read(p).expect("Game.dll 读取失败");
        assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 身份门");
        Some(Box::leak(data.into_boxed_slice()))
    })
}

fn image() -> Option<PeImage<'static>> {
    let data = game_dll()?;
    Some(PeImage::parse(data).expect("Game.dll PE 解析"))
}

fn read_at(pe: &PeImage<'_>, va: u32, len: usize) -> Vec<u8> {
    let rva = pe
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 无映射"));
    pe.read(rva, len)
        .unwrap_or_else(|| panic!("读 {va:#x}+{len:#x} 失败"))
        .to_vec()
}

fn u32_at(pe: &PeImage<'_>, va: u32) -> u32 {
    let b = read_at(pe, va, 4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn text_span(pe: &PeImage<'_>) -> (u32, Vec<u8>) {
    let t = pe.section(".text").expect(".text 节");
    let va = pe.image_base() + t.virtual_address;
    let bytes = pe
        .read(t.virtual_address, t.raw_size as usize)
        .expect(".text 可读")
        .to_vec();
    (va, bytes)
}

/// 全 .text 字节扫 `opcode rel32 → target` 的站表（与探针 e8/e9_census 同法）。
fn rel32_sites(text: &[u8], text_va: u32, opcode: u8, target: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for i in 0..text.len().saturating_sub(4) {
        if text[i] != opcode {
            continue;
        }
        let rel = i32::from_le_bytes([text[i + 1], text[i + 2], text[i + 3], text[i + 4]]);
        let site = text_va + i as u32;
        if (site + 5) as i64 + rel as i64 == target as i64 {
            out.push(site);
        }
    }
    out
}

// ─────────────────────────
// §1 摘要身份钉＋PASS 行钉 ↔ 产品锚
// ─────────────────────────

#[test]
fn summary_identity_pins() {
    for (rel, want) in SUMMARY_PINS {
        assert_eq!(sha256_lf(&read(rel)), want, "摘要身份钉 {rel}");
    }
}

#[test]
fn pass_lines_carry_product_anchors() {
    let w = lines_of("summaries/e246w-armhosts.txt");
    let v = lines_of("summaries/e246v-runaway.txt");
    let x = lines_of("summaries/e246x-hotkeychain.txt");
    let u = lines_of("summaries/e246u-callees.txt");
    let s = lines_of("summaries/e246s-naming.txt");
    let t = lines_of("summaries/e246t-domains.txt");

    // 批 w S1b：三站归属精化至桩。
    let l = pass_line(&w, "三站 0x6f351982/98a/99c∈桩");
    let seg = l.split("三站 ").nth(1).unwrap();
    let seg = seg.split('∈').next().unwrap();
    assert_eq!(
        expand_short(seg),
        vec![
            targets::MODE_CMP_SITE,
            targets::PANEL_LOAD_SITE,
            targets::MODE_WRITE_SITE
        ],
        "S1b 三站 ↔ targets（批 w 勘正②）"
    );
    // 批 w S1：id30 臂＝桩唯一进入通道。
    let l = pass_line(&w, "E9→0x6f351980 恰 1 站 0x6f351a05");
    let a = addrs_of(&l);
    assert_eq!(
        a,
        vec![targets::ID30_STUB, targets::ID30_ARM_JMP_SITE],
        "S1 id30 臂 E9 站"
    );
    assert!(
        pass_line(&w, "E8→0x6f351980 恰 0").contains("零直调进入"),
        "S1 桩 E8 恰 0"
    );
    // 批 w S1b：桩界/条数/尾/垫。
    let l = pass_line(&w, "id0x1e 处理桩 [0x6f351980,0x6f3519ba) SEQ 16 条");
    assert_eq!(
        addrs_of(l.split("处理桩 ").nth(1).unwrap()),
        vec![targets::ID30_STUB, targets::ID30_STUB_END],
        "S1b 桩 extent"
    );
    let l = pass_line(&w, "桩尾 ret 4@0x6f3519b7");
    assert_eq!(
        addrs_of(&l),
        vec![targets::ID30_STUB_RET_SITE, targets::VT3_DISPATCHER],
        "S1b 桩尾 ret 4／垫后分发体"
    );
    // 批 v S2：vt 槽值表（vt3）与入臂前零 ECX 写。
    let l = pass_line(&v, "CGameUI 主 vt 0x6f98c3ec 槽值表");
    assert!(
        l.contains(&format!("vt3={:#x}", targets::VT3_DISPATCHER))
            && l.contains(&format!("{:#x}", targets::CGAMEUI_VT)),
        "S2 vt[3] 槽值"
    );
    assert!(
        pass_line(&v, "入臂前 44 条零 ECX 写站").contains("ECX=this 全程保持"),
        "S2 ECX=this 保持"
    );
    // 批 v S2b：三站语义原文（合并读数时代的站钉＝批 w 精化后站址不变）。
    assert!(pass_line(&v, "写站 0x6f35199c").contains("[ecx+0x180],eax"));
    assert!(pass_line(&v, "读站 0x6f351982").contains("[ecx+0x180],2"));
    assert!(pass_line(&v, "读站 0x6f35198a").contains("[ecx+0x400]"));
    // 批 x S4：模式门站与值域全谱。
    let l = pass_line(&x, "读站 0x6f355ef6＋cmp 1@0x6f355efc＋cmp 3@0x6f355f01");
    assert_eq!(
        addrs_of(l.split("读站 ").nth(1).unwrap()),
        vec![
            targets::SCENE_MODE_LOAD_SITE,
            targets::SCENE_MODE_CMP1_SITE,
            targets::SCENE_MODE_CMP3_SITE
        ],
        "S4 模式门三站"
    );
    assert!(
        pass_line(&x, "id30 桩 [ecx+0x180]==2 门＋写域 {3,4}")
            .contains("[CGameUI+0x180] 值域全谱 {1,2,3,4}"),
        "S4 值域全谱"
    );
    // 批 u S3：ShowInterface 四写站。
    let l = pass_line(&u, "写站四站 {0x6f356503/5cd/7a3/86a}");
    let seg = l.split("写站四站 {").nth(1).unwrap();
    let seg = seg.split('}').next().unwrap();
    assert_eq!(
        expand_short(seg),
        targets::SHOW_INTERFACE_WRITE_SITES
            .iter()
            .map(|&(s, _)| s)
            .collect::<Vec<_>>(),
        "S3 ShowInterface 四写站"
    );
    // 批 s S3-乙：后端通道锚。
    assert!(pass_line(&s, "写通道甲载站").contains("0x6f3afd10"));
    assert!(pass_line(&s, "写通道乙载站").contains("0x6f3b3370"));
    let l = pass_line(&s, "E8 恰 1 站 0x6f1f48a9");
    assert_eq!(
        addrs_of(&l),
        vec![targets::SCENE_BACKEND_CALL_SITE],
        "S3-乙 后端 E8 caller 恰 1"
    );
    assert_eq!(
        l.split("∈").nth(1).unwrap(),
        format!("FUN_{:08x}", targets::SCENE_WRAPPER),
        "S3-乙 caller＝JASS wrapper 体内"
    );
    assert_eq!(
        addrs_of(&pass_line(&s, "限时文本站 0x6f355f74→0x6f357690"))[..2].to_vec(),
        vec![0x6f35_5f74, targets::SCENE_TAIL],
        "S3-乙 壳尾段站"
    );
    // 批 t S5：ctor 清零站与 [+0x400] 建帧写站。
    assert!(pass_line(&t, "[CGameUI+0x180] ctor 清零站").contains("mov [edi+0x180],0"));
    assert!(pass_line(&t, "[CGameUI+0x400] ctor 旁路字幕帧写站").contains("0x6f0909c0()"));
}

// ─────────────────────────
// §2 id0x1e 处理桩 16 条＝机器解码 ↔ 产品常量／行为（EC2·V1–V3）
// ─────────────────────────

#[test]
fn id30_stub_seq_decodes_to_product() {
    let seq = parse_seq(&text(PROBE_W), "STUB_SEQ");
    assert_eq!(seq.len(), 16, "批 w S1b：桩 SEQ 16 条");

    // 指令形逐条钉（探针元组＝模型来源）。
    let f = |i: usize| (seq[i].0.as_str(), seq[i].1.as_str());
    assert_eq!(f(0), ("xor", "eax, eax"), "0x6f351980 序言-less 直落");
    assert_eq!(f(1).0, "cmp");
    assert_eq!(f(2), ("push", "esi"));
    assert_eq!(f(4), ("sete", "al"), "0x6f351990 相等置 1");
    assert_eq!(f(9).0, "jae");
    assert_eq!(f(10), ("mov", "eax, dword ptr [esi]"));
    assert_eq!(f(11), ("mov", "ecx, esi"));
    assert_eq!(f(14), ("pop", "esi"));
    assert_eq!(f(15), ("ret", "4"), "0x6f3519b7 ret 4");

    // 机器解码（期望值来源）。
    let mode_off = disp_of(&seq[1].1);
    let cmp_v = last_imm(&seq[1].1);
    let panel_off = disp_of(&seq[3].1);
    let base = last_imm(&seq[5].1);
    let gate_off = disp_of(&seq[6].1);
    let gate_v = last_imm(&seq[8].1);
    let vt_off = disp_of(&seq[12].1);
    let ret_v = last_imm(&seq[13].1);
    let jae_target = num(&seq[9].1);

    assert_eq!(mode_off, domain::MODE as i64, "读门位移 [ecx+0x180]");
    assert_eq!(panel_off, domain::PANEL as i64, "帧槽位移 [ecx+0x400]");
    assert_eq!(
        gate_off,
        domain::PANEL_GATE_BYTE as i64,
        "门字节 [esi+0xac]"
    );
    assert_eq!(gate_v, domain::PANEL_GATE_DISABLE as i64, "门值 0xff");
    assert_eq!(vt_off, domain::PANEL_HIDE_VT_OFF as i64, "虚调 vt+0xd0");
    assert_eq!(
        domain::PANEL_HIDE_VT_OFF as usize,
        domain::PANEL_HIDE_SLOT * 4,
        "槽52＝0xd0/4"
    );
    assert_eq!(ret_v, cine_state::ID30_RET as i64, "两支恒返 1");
    assert_eq!(
        jae_target,
        targets::ID30_RET_ONE_SITE as i64,
        "jae 合并点 mov eax,1"
    );
    assert_eq!(seq[7].1, "dword ptr [ecx + 0x180], eax", "写回站形");
    assert_eq!(
        disp_of(&seq[7].1),
        mode_off,
        "写回与读门同域（[ecx+0x180]）"
    );
    // 值域：基值＝HIDDEN，相等支＝SHOWN（批 x④ 值域全谱 {1,2,3,4}）。
    assert_eq!(cmp_v, INTERFACE_FADEIN as i64, "cmp 立即数＝态 2");
    assert_eq!(base, INTERFACE_HIDDEN as i64, "add 基值＝态 3");
    assert_eq!(base + 1, INTERFACE_SHOWN as i64, "sete 置 1 支＝态 4");

    // 行为对拍：转移核／门／全效应（期望＝机器解码值）。
    for mode in [-1i32, 0, 1, 2, 3, 4, 5, 100] {
        let want = if i64::from(mode) == cmp_v {
            base + 1
        } else {
            base
        };
        assert_eq!(
            i64::from(cine_state::id30_next_mode(mode)),
            want,
            "id30 转移 mode={mode}（cmp [ecx+0x180],{cmp_v}; sete al; add eax,{base}）"
        );
    }
    for b in [0u8, 1, 0x7f, 0x80, 0xfe, 0xff] {
        assert_eq!(
            cine_state::panel_gate(b),
            b as i64 != gate_v,
            "panel_gate byte={b:#04x}（cmp dl,{gate_v:#x}; jae）"
        );
    }
}

#[test]
fn id30_arm_vectors() {
    // V1–V3：输入→（写回态，槽52 是否施，journal，返回值）。期望取自
    // `xor eax,eax; cmp [ecx+0x180],2; sete al; add eax,3` 与 `cmp dl,0xff; jae`。
    let vectors: [(i32, u8, i32, bool); 14] = [
        (0, 0x00, 3, true),
        (0, 0xff, 3, false),
        (1, 0x00, 3, true),
        (1, 0xfe, 3, true),
        (2, 0x00, 4, true),
        (2, 0xff, 4, false),
        (3, 0x00, 3, true),
        (3, 0xff, 3, false),
        (4, 0x00, 3, true),
        (4, 0x80, 3, true),
        (-1, 0x00, 3, true),
        (5, 0xff, 3, false),
        (INTERFACE_FADEIN, 0x01, INTERFACE_SHOWN, true),
        (INTERFACE_FADEOUT, 0x01, INTERFACE_HIDDEN, true),
    ];
    for (mode, gate, want_new, want_hide) in vectors {
        let mut m = mode;
        let mut out = Vec::new();
        let ret = cine_state::id30_arm(&mut m, gate, &mut out);
        let mut want_ops = vec![Id30Op::ModeWrite {
            old: mode,
            new: want_new,
        }];
        if want_hide {
            want_ops.push(Id30Op::PanelHide);
        }
        assert_eq!(m, want_new, "V1 写回态 mode={mode} gate={gate:#04x}");
        assert_eq!(out, want_ops, "V3 journal 序 mode={mode} gate={gate:#04x}");
        assert_eq!(ret, 1, "V3 返回值两支恒 1（mov eax,1@0x6f3519b1）");
    }
    // 门 0x00..=0xff 全域：仅 0xff 不施。
    let applied: Vec<u8> = (0u16..=0xff)
        .filter(|b| cine_state::panel_gate(*b as u8))
        .map(|b| b as u8)
        .collect();
    assert_eq!(applied.len(), 0xff, "门字节 255/256 施槽52");
    assert!(!applied.contains(&0xff));
}

// ─────────────────────────
// §3 vt[3] 分发进入链（EC1·V5）
// ─────────────────────────

#[test]
fn dispatch_entry_chain_reaches_id30() {
    let sv = text(PROBE_V);
    let sw = text(PROBE_W);
    let disp = parse_seq(&sv, "DISP_6f3519c0_P1");
    assert_eq!(disp.len(), 176, "批 v S2：分发体 P1 176 条");
    assert_eq!(disp[0], ("push".into(), "ebp".into()));
    assert_eq!(disp[1], ("mov".into(), "ebp, esp".into()));
    assert_eq!(
        disp[2],
        ("mov".into(), "edx, dword ptr [ebp + 8]".into()),
        "arg1＝事件指针"
    );
    assert_eq!(
        disp[3],
        ("mov".into(), "eax, dword ptr [edx + 8]".into()),
        "事件 id＝[evt+8]"
    );
    assert_eq!(last_imm(&disp[4].1), 0x1_0065);
    assert_eq!(last_imm(&disp[6].1), 0x1_0064);
    // 跳表域界检与跳转表基。
    assert_eq!(disp[8], ("cmp".into(), "eax, 0x20".into()));
    assert_eq!(
        last_imm(&disp[8].1) as u32,
        targets::VT3_JUMP_TABLE_MAX_ID,
        "界检上界"
    );
    assert_eq!(
        disp_of(&disp[10].1) as u32,
        targets::VT3_JUMP_TABLE,
        "jmp [eax*4+表基]"
    );
    // 跳表项与臂靶主表（批 v JUMPTBL／批 w ARM_TGT）：臂块按地址序排布
    // （stride 9B），P1 元组序＝地址序——id k 的臂块下标由 tbl[k] 对臂块首址
    // 的位移定，不由 k 定。
    let k = targets::ID30_TABLE_INDEX;
    let jt = parse_str_list(&sv, "JUMPTBL");
    let at = parse_str_list(&sw, "ARM_TGT");
    assert_eq!(jt.len(), 33);
    assert_eq!(at.len(), 33);
    let arm0 = jt.iter().map(|s| num(s) as u32).min().unwrap();
    let block = |k: usize| ((num(&jt[k]) as u32 - arm0) / 9) as usize;
    for id in 0..33 {
        let i = 11 + 3 * block(id);
        assert_eq!(
            disp[i],
            ("mov".into(), "dword ptr [ebp + 8], edx".into()),
            "臂块首条 id={id}"
        );
        assert_eq!(disp[i + 1], ("pop".into(), "ebp".into()));
        assert_eq!(
            (disp[i + 2].0.as_str(), num(&disp[i + 2].1) as u32),
            ("jmp", num(&at[id]) as u32),
            "臂尾跳靶 id={id}"
        );
    }
    // id30 臂＝`mov [ebp+8],edx; pop ebp; jmp 0x6f351980`。
    let arm = 11 + 3 * block(k);
    assert_eq!(
        num(&disp[arm + 2].1) as u32,
        targets::ID30_STUB,
        "id30 臂尾跳靶"
    );
    // 入臂前零 ECX 写（批 v S2「入臂前 44 条」口径＝序言＋界检＋10 臂块）。
    assert!(
        !disp[..44].iter().any(|(_, o)| o.starts_with("ecx, ")),
        "入臂前 44 条零 ECX 写（ECX=this 保持）"
    );
    assert_eq!(k as u32, targets::ID30_EVENT_ID, "id 0x1e＝跳表第 30 项");
    assert_eq!(num(&jt[k]) as u32, targets::ID30_ARM, "tbl[30]");
    assert_eq!(num(&at[k]) as u32, targets::ID30_STUB, "id30 臂靶");
    assert_eq!(
        (num(&at[0]) as u32, num(&at[28]) as u32),
        (targets::ID0_ARM_HOST, 0x6f35_1c70),
        "邻项 id0→FUN_6f351690／id28→P3"
    );
    // V5：进入判据。
    for (id, want) in [
        (0x1e_u32, true),
        (0, false),
        (0x1d, false),
        (0x1f, false),
        (0x20, false),
        (0x21, false),
        (0x10064, false),
        (0x10065, false),
        (0x40060064, false),
        (u32::MAX, false),
    ] {
        assert_eq!(
            cine_state::reaches_id30(id),
            want,
            "V5 reaches_id30 id={id:#x}"
        );
    }
}

// ─────────────────────────
// §4 id0 臂宿主归属精化（EC3）：真体零 [+0x180] 访问＋合并读数分解
// ─────────────────────────

#[test]
fn id0_host_true_body_has_no_mode_access() {
    let seq = parse_seq(&text(PROBE_W), "F690_SEQ");
    assert_eq!(seq.len(), 215, "批 w S1b：真体 215 条");
    assert!(
        !seq.iter().any(|(_, o)| o.contains("+ 0x180]")),
        "FUN_6f351690 真体零 [+0x180] 访问（三站在桩）"
    );
    // this 承载：ebx=ecx（vt 派发 ECX=this）；读域自洽。
    assert_eq!(seq[16], ("mov".into(), "ebx, ecx".into()));
    assert!(seq.iter().any(|(_, o)| o == "ecx, dword ptr [ebx + 0x3fc]"));
    assert!(seq.iter().any(|(_, o)| o == "ecx, dword ptr [ebx + 0x23c]"));
    assert_eq!(
        targets::ID0_ARM_HOST_END - targets::ID0_ARM_HOST,
        0x2e4,
        "真体 0x2E4"
    );
    // 合并读数分解恒等：0x32A/243＝0x2E4/215＋12cc 垫（12 条 int3）＋0x3A/16。
    let stub = parse_seq(&text(PROBE_W), "STUB_SEQ");
    assert_eq!(215 + 12 + stub.len(), 243, "条数分解");
    assert_eq!(
        (targets::ID0_ARM_HOST_END - targets::ID0_ARM_HOST)
            + 12
            + (targets::ID30_STUB_END - targets::ID30_STUB),
        0x32a,
        "字节分解"
    );
    assert_eq!(targets::ID0_ARM_HOST_END + 12, targets::ID30_STUB, "垫界");
    // 批 v S2b 合并读数原文在档（历史节不回改·批 w 勘正②为准）。
    let v = lines_of("summaries/e246v-runaway.txt");
    assert!(pass_line(&v, "extent=0x32A/243 条").contains("0x32A/243"));
    let w = lines_of("summaries/e246w-armhosts.txt");
    assert!(pass_line(&w, "0x32A=0x2E4+12+0x3A 合并分解恒等").contains("真尾垫 12cc"));
}

// ─────────────────────────
// §5 SetCinematicScene 后端通道门（EC5·V4·V6）
// ─────────────────────────

#[test]
fn scene_channel_decodes_from_backend_seq() {
    // 两份在档转录（批 s SEQ_6f355ef0／批 x F55EF0_SEQ）恒等＝两形互证。
    let a = parse_seq(&text(PROBE_S), "SEQ_6f355ef0");
    let b = parse_seq(&text(PROBE_X), "F55EF0_SEQ");
    assert_eq!(a.len(), 61, "61 条");
    assert_eq!(a, b, "批 s／批 x 两份 61 条转录逐元组恒等");
    assert_eq!(a[3], ("mov".into(), "esi, ecx".into()), "this=esi");

    // 模式门：载站→cmp 1/je→cmp 3/je→同一旁路臂。
    assert_eq!(disp_of(&a[4].1), domain::MODE as i64, "mov eax,[esi+0x180]");
    let gate_vals = [last_imm(&a[5].1), last_imm(&a[7].1)];
    let je_targets = [num(&a[6].1), num(&a[8].1)];
    assert_eq!(a[6].0, "je");
    assert_eq!(a[8].0, "je");
    assert_eq!(je_targets[0], je_targets[1], "双 je 同靶");
    assert_eq!(
        je_targets[0] as u32,
        targets::SCENE_BYPASS_ARM,
        "旁路臂入口"
    );
    assert_eq!(
        gate_vals.map(|v| v as i32),
        [INTERFACE_FADEOUT, INTERFACE_HIDDEN],
        "模式门值域 {{1,3}}"
    );

    // 旁路臂：this=[esi+0x400]→FUN_6f3b3370。
    let arm = a
        .iter()
        .position(|t| t.1 == "0x6f3b3370")
        .unwrap_or_else(|| panic!("缺旁路尾调"));
    assert_eq!(num(&a[arm].1) as u32, targets::SCENE_BYPASS_TARGET);
    let load = a[..arm]
        .iter()
        .rposition(|t| t.1.starts_with("ecx, dword ptr [esi + "))
        .unwrap();
    assert_eq!(
        disp_of(&a[load].1) as u32,
        domain::PANEL,
        "旁路臂 this=[CGameUI+0x400]"
    );
    assert!(arm > 8 && load > 8, "旁路臂在模式门之后");
    // 常路：[esi+0x3f4]→FUN_6f3afd10→[esi+0x28c] 惰读 0x21→FUN_6f357690。
    let org = a
        .iter()
        .position(|t| t.1 == "0x6f3afd10")
        .unwrap_or_else(|| panic!("缺常路编排调用"));
    let pload = a[..org]
        .iter()
        .rposition(|t| t.1.starts_with("ecx, dword ptr [esi + "))
        .unwrap();
    assert_eq!(
        disp_of(&a[pload].1) as u32,
        domain::SCENE_PORTRAIT_SLOT,
        "常路 this=[CGameUI+0x3f4]"
    );
    assert_eq!(
        num(&a[org].1) as u32,
        targets::SCENE_NORMAL_TARGET,
        "写通道甲"
    );
    let cach = org
        + a[org..]
            .iter()
            .position(|t| t.1.starts_with("eax, dword ptr [esi + "))
            .unwrap();
    assert_eq!(disp_of(&a[cach].1) as u32, domain::SCENE_PREF_CACHE);
    assert_eq!(org + 1, cach, "编排调用后紧邻惰读缓存载站");
    assert!(a.iter().any(|t| t.1 == "0x21"), "push 0x21");
    assert_eq!(targets::SCENE_PREF_ID, 0x21);
    let tail = a
        .iter()
        .position(|t| t.1 == "0x6f357690")
        .unwrap_or_else(|| panic!("缺壳尾段"));
    assert_eq!(num(&a[tail].1) as u32, targets::SCENE_TAIL);
    assert_eq!(a[tail + 3], ("ret".into(), "0x18".into()), "常路 ret 0x18");
    // 旁路臂入口＝跳表 je 靶：常路 ret 之后的首条即 `movss xmm0,[ebp+0x1c]`。
    assert_eq!(
        a[tail + 4],
        ("movss".into(), "xmm0, dword ptr [ebp + 0x1c]".into()),
        "旁路臂首条"
    );
    assert_eq!(a.len(), tail + 19, "旁路臂 15 条＝体尾");
    assert_eq!(a[60], ("ret".into(), "0x18".into()), "旁路臂尾 ret 0x18");

    // V4：通道门＝机器解码门值。
    for mode in -1i32..=6 {
        let want = if gate_vals.contains(&i64::from(mode)) {
            SceneChannel::Bypass
        } else {
            SceneChannel::Normal
        };
        assert_eq!(
            cine_state::scene_channel(mode),
            want,
            "V4 scene_channel mode={mode}"
        );
    }
}

fn env() -> LoadEnv {
    LoadEnv {
        path: 0x6f96_0000,
        model_frame: 0,
        portrait_id: 0x1001_0700,
        cgameui: 0x1001_0000,
    }
}

fn portrait() -> Portrait {
    Portrait {
        busy: 0,
        object: 0,
        type_key: 0,
        hp_frame: 0,
        mp_frame: 0,
        hp_cache: (0, 0),
        mp_cache: (0, 0),
        mgr: 0,
        pending_1e4: 0,
        pending_200: 0,
        pending_21c: 0,
    }
}

// ─────────────────────────
// §6 既有产品面对拍（V6）：E-0333 `busy::load_trigger`／E-0328 四态写方
// ─────────────────────────

#[test]
fn scene_channel_matches_busy_load_trigger() {
    for mode in -1i32..=6 {
        let mut p = portrait();
        let mut out = Vec::new();
        busy::load_trigger(
            &mut p,
            None,
            &GameUiView {
                mode: mode as u32,
                pref_cached: Some(0x55),
            },
            0x5aa5,
            0,
            1.0,
            2.0,
            &env(),
            &mut out,
        );
        let bypass = matches!(out.first(), Some(BusyOp::BranchLoad));
        assert_eq!(
            bypass,
            cine_state::scene_channel(mode) == SceneChannel::Bypass,
            "V6 busy::load_trigger 首 op ⟺ scene_channel（mode={mode}）"
        );
        if bypass {
            assert_eq!(out.len(), 1, "旁路＝无编排无壳尾段（E-0333 O9）");
            assert_eq!(p.busy, 0);
        } else {
            assert_eq!(out.last(), Some(&BusyOp::ShellTail), "常路壳尾段");
        }
    }
}

#[test]
fn value_domain_single_source_with_e0328() {
    // 批 u SEQ_6f356480：入口门 {1,2}＋四写站值序 [2,4,1,3]。
    let seq = parse_seq(&text(PROBE_U), "SEQ_6f356480");
    assert_eq!(seq.len(), 262, "批 u S3：262 条");
    assert_eq!(seq[3], ("mov".into(), "esi, ecx".into()), "this=esi");
    assert_eq!(disp_of(&seq[4].1), domain::MODE as i64);
    let gate = [last_imm(&seq[5].1), last_imm(&seq[7].1)];
    assert_eq!(seq[6].0, "je");
    assert_eq!(seq[8].0, "jne");
    assert_eq!(
        gate.map(|v| v as i32),
        [INTERFACE_FADEOUT, INTERFACE_FADEIN],
        "ShowInterface 入口补间取消门 {{1,2}}"
    );
    for mode in -1i32..=6 {
        let mut ui = CinematicUiState::default();
        ui.interface_state = mode;
        let want = gate.contains(&i64::from(mode));
        assert_eq!(
            matches!(
                cine_gate::show_interface_ops(&ui, true, 0.0).first(),
                Some(ShowInterfaceOp::TweenCancelPreGate)
            ),
            want,
            "cine_gate TweenCancelPreGate ⟺ 门（mode={mode}）"
        );
        assert_eq!(
            cine_state::show_interface_tween_cancel_gate(mode),
            want,
            "show_interface_tween_cancel_gate（mode={mode}）"
        );
    }
    let writes: Vec<i32> = seq
        .iter()
        .filter(|(m, o)| m == "mov" && o.starts_with("dword ptr [esi + 0x180], "))
        .map(|(_, o)| last_imm(o) as i32)
        .collect();
    assert_eq!(writes, [2, 4, 1, 3], "四写站值序（升址＝SEQ 序）");
    assert_eq!(
        targets::SHOW_INTERFACE_WRITE_SITES
            .iter()
            .map(|&(_, v)| v)
            .collect::<Vec<_>>(),
        writes,
        "产品写站表值序"
    );
    // E-0328 写方模型四组合＝四写站值。
    for (flag, fade, want) in [
        (false, 1.0, INTERFACE_FADEOUT),
        (true, 1.0, INTERFACE_FADEIN),
        (false, 0.0, INTERFACE_HIDDEN),
        (true, 0.0, INTERFACE_SHOWN),
    ] {
        let mut ui = CinematicUiState::default();
        ui.show_interface(flag, fade);
        assert_eq!(
            ui.interface_state, want,
            "CinematicUiState::show_interface({flag},{fade})"
        );
        assert!(writes.contains(&want), "E-0328 写方值 ∈ 批 u 四写站值域");
    }
    // 批 t S5 ctor 清零站：[edi+0x180]=0（值域第五元 0＝未设）。
    let t = text("parsers/probe_e246t_domains_ev.py");
    let l = any_line(
        &t.lines().map(str::to_owned).collect::<Vec<_>>(),
        "[CGameUI+0x180] ctor 清零站",
    );
    assert_eq!(addrs_of(&l)[0], targets::CTOR_MODE_ZERO_SITE, "ctor 清零站");
    assert!(
        l.contains("\"c7878001000000000000\""),
        "mov [edi+0x180],0 字节钉"
    );

    // 机器真值登记（批 u SEQ·支持勘正候选）：态 4 块内 [+0x400] 虚调＝0xd0，
    // 态 3 块内＝0xd4——CinematicPanel 在接口显示态被隐、隐藏态被显。
    let idx = |v: &str| {
        seq.iter()
            .position(|t| t.1 == format!("dword ptr [esi + 0x180], {v}"))
            .unwrap()
    };
    let (i4, i1, i3) = (idx("4"), idx("1"), idx("3"));
    assert!(i4 < i1 && i1 < i3);
    let panel_vt = |from: usize, to: usize| -> Vec<i64> {
        let mut out = Vec::new();
        for i in from..to {
            if seq[i].1 != "ecx, dword ptr [esi + 0x400]" {
                continue;
            }
            for j in i + 1..(i + 4).min(to) {
                if seq[j].0 == "call" && seq[j].1.starts_with("dword ptr [eax + 0x") {
                    out.push(disp_of(&seq[j].1));
                }
            }
        }
        out
    };
    assert_eq!(
        panel_vt(i4, i1),
        [0xd0],
        "态 4（显示支）对 [+0x400] 施 vt+0xd0"
    );
    assert_eq!(
        panel_vt(i3, seq.len()),
        [0xd4],
        "态 3（隐藏支）对 [+0x400] 施 vt+0xd4"
    );
    // 既有 journal：隐藏支已含 [+0x400] vt+0xd4（E-0328 原文同向）。
    let mut ui = CinematicUiState::default();
    ui.interface_state = INTERFACE_HIDDEN;
    assert!(
        cine_gate::show_interface_ops(&ui, false, 0.0).contains(&ShowInterfaceOp::FrameVt {
            slot_off: FRAME_SLOT_400,
            vt_off: 0xd4,
        })
    );

    // U1 观察钉（候选·不升格）：两 fade 支各以 esi=CGameUI 为观察者对帧
    // [+0x400] 注册 0x1e 号事件。
    let sites: Vec<usize> = (0..seq.len())
        .filter(|&i| seq[i] == ("push".into(), "0x1e".into()))
        .collect();
    assert_eq!(sites.len(), 2, "push 0x1e 恰两站");
    for &i in &sites {
        assert_eq!(seq[i + 1].1, "esi", "观察者 esi＝CGameUI");
        assert_eq!(seq[i + 2].1, "ecx");
        assert_eq!(
            seq[i + 5].1,
            "dword ptr [esi + 0x400]",
            "事件挂帧＝[+0x400] CinematicPanel"
        );
        assert_eq!(seq[i + 6].0, "call", "注册原语调用");
    }
}

// ─────────────────────────
// §7 CinematicPanel 身份（EC6）＋单源漂移钉
// ─────────────────────────

#[test]
fn panel_identity_and_single_source_pins() {
    // E-0193：slot 0x100＝'CinematicPanel' 按名建帧＝批 t⑤ [+0x400] 写站同体。
    let row = CGAMEUI_CTOR_FRAMES
        .iter()
        .find(|f| f.slot as u32 * 4 == domain::PANEL)
        .unwrap_or_else(|| panic!("ctor 帧表缺 slot {:#x}", domain::PANEL));
    assert_eq!(row.name, "CinematicPanel");
    assert_eq!(
        row.kind,
        CtorFrameBuildKind::ByName(targets::PANEL_NAME_VA, targets::PANEL_BUILD_CALL_SITE),
        "建帧名串站／调用站"
    );
    // 同一事实在 battle 域三处既有锚＝与本模块 const join 单源逐值恒等。
    assert_eq!(targets::CGAMEUI_VT, war3::cmd_observer::va::CGAMEUI_VTABLE);
    assert_eq!(targets::CGAMEUI_VT, HUD_FRAME_CHAIN_CGAMEUI_VT);
    assert_eq!(
        targets::VT3_DISPATCHER,
        war3::cmd_observer::va::FN_KEY_DISPATCHER
    );
    assert_eq!(targets::VT3_DISPATCHER, CGAMEUI_SLOT3_DISPATCH);
    assert_eq!(domain::MODE, INTERFACE_STATE_OFF);
    assert_eq!(domain::MODE as usize, CGAMEUI_MODE_OFF);
    assert_eq!(domain::PANEL, FRAME_SLOT_400);
    assert_eq!(domain::PANEL as usize, CGAMEUI_BRANCH_SLOT_OFF);
    assert_eq!(
        domain::SCENE_PORTRAIT_SLOT as usize,
        CGAMEUI_PORTRAIT_SLOT_OFF
    );
    assert_eq!(domain::SCENE_PREF_CACHE as usize, CGAMEUI_PREF_OFF);
    assert_eq!(targets::SCENE_BACKEND, TRIGGER_VA);
    assert_eq!(targets::SCENE_BYPASS_TARGET, BRANCH_LOAD_VA);
    assert_eq!(targets::SCENE_NORMAL_TARGET, ORCH_VA);
    assert_eq!(targets::SHOW_INTERFACE, SHOW_INTERFACE_VA);
    assert_eq!(targets::SCENE_PREF_ID, busy::TRIGGER_PREF_ID);
}

// ─────────────────────────
// §8 Game.dll 字节锚（V7；语料缺席＝skip-with-reason）
// ─────────────────────────

#[test]
fn game_dll_id30_stub_bytes() {
    let Some(pe) = image() else {
        eprintln!("skip-with-reason: 语料缺失 Game.dll");
        return;
    };
    // 桩体 sha256 整流锚＋三站字节钉（批 w S1b／批 x S4 同钉）。
    let body = read_at(
        &pe,
        targets::ID30_STUB,
        (targets::ID30_STUB_END - targets::ID30_STUB) as usize,
    );
    assert_eq!(body.len(), 0x3a, "桩 0x3A");
    assert_eq!(hex(&sha256(&body)), ID30_STUB_SHA256, "桩体字节整流锚");
    assert_eq!(
        read_at(&pe, targets::MODE_CMP_SITE, 7),
        vec![0x83, 0xb9, 0x80, 0x01, 0x00, 0x00, 0x02],
        "cmp dword [ecx+0x180],2"
    );
    assert_eq!(
        read_at(&pe, targets::PANEL_LOAD_SITE, 6),
        vec![0x8b, 0xb1, 0x00, 0x04, 0x00, 0x00],
        "mov esi,[ecx+0x400]"
    );
    assert_eq!(
        read_at(&pe, targets::MODE_WRITE_SITE, 6),
        vec![0x89, 0x81, 0x80, 0x01, 0x00, 0x00],
        "mov [ecx+0x180],eax"
    );
    // sete al／add eax,3／门／槽52 虚调／返回 1。
    assert_eq!(
        read_at(&pe, targets::MODE_CMP_SITE + 14, 3),
        vec![0x0f, 0x94, 0xc0],
        "sete al"
    );
    assert_eq!(
        read_at(&pe, targets::MODE_CMP_SITE + 17, 3),
        vec![0x83, 0xc0, 0x03],
        "add eax,3"
    );
    assert_eq!(
        read_at(&pe, targets::PANEL_HIDE_CALL_SITE, 6),
        vec![0xff, 0x90, domain::PANEL_HIDE_VT_OFF as u8, 0, 0, 0],
        "call dword [eax+0xd0]"
    );
    assert_eq!(
        read_at(&pe, targets::ID30_RET_ONE_SITE, 5),
        vec![0xb8, 0x01, 0x00, 0x00, 0x00],
        "mov eax,1"
    );
    assert_eq!(
        read_at(&pe, targets::ID30_STUB_RET_SITE, 3),
        vec![0xc2, 0x04, 0x00],
        "ret 4"
    );
    assert!(
        read_at(&pe, targets::ID30_STUB_END, 6)
            .iter()
            .all(|&b| b == 0xcc),
        "桩后垫 6cc"
    );
    // `jae` 合并点：桩内唯一 rel8 jcc 且靶＝mov eax,1；位于写站之后、虚调之前。
    let jae: Vec<usize> = (0..body.len().saturating_sub(2))
        .filter(|&i| {
            body[i] == 0x73
                && targets::ID30_STUB + (i as u32) + 2 + body[i + 1] as u32
                    == targets::ID30_RET_ONE_SITE
        })
        .collect();
    assert_eq!(jae.len(), 1, "jae 恰一站");
    let jae = targets::ID30_STUB + jae[0] as u32;
    assert!(jae > targets::MODE_WRITE_SITE && jae < targets::PANEL_HIDE_CALL_SITE);

    // id0 臂宿主真体整流锚＋尾垫 12cc（三站不在真体内）。
    let host = read_at(
        &pe,
        targets::ID0_ARM_HOST,
        (targets::ID0_ARM_HOST_END - targets::ID0_ARM_HOST) as usize,
    );
    assert_eq!(hex(&sha256(&host)), ID0_HOST_SHA256, "真体字节整流锚");
    assert!(
        read_at(&pe, targets::ID0_ARM_HOST_END, 12)
            .iter()
            .all(|&b| b == 0xcc),
        "真尾垫 12cc"
    );
}

#[test]
fn game_dll_dispatch_chain_bytes() {
    let Some(pe) = image() else {
        eprintln!("skip-with-reason: 语料缺失 Game.dll");
        return;
    };
    // vt[0..5] 槽值表（批 v S2）。
    let vt: Vec<u32> = (0..5)
        .map(|k| u32_at(&pe, targets::CGAMEUI_VT + 4 * k))
        .collect();
    assert_eq!(
        vt,
        vec![
            0x6f03_1fb0,
            0x6f34_cbc0,
            0x6f05_6af0,
            targets::VT3_DISPATCHER,
            0x6f09_91f0
        ],
        "CGameUI vt 槽值表"
    );
    assert_eq!(
        read_at(&pe, targets::VT3_DISPATCHER, 3),
        vec![0x55, 0x8b, 0xec],
        "分发体序言 push ebp; mov ebp,esp"
    );
    // 跳表 33 项全为臂形 `mov [ebp+8],edx; pop ebp; jmp rel32`；id30 项靶＝桩。
    let mut id30_targets = Vec::new();
    for k in 0..=targets::VT3_JUMP_TABLE_MAX_ID {
        let arm = u32_at(&pe, targets::VT3_JUMP_TABLE + 4 * k);
        let b = read_at(&pe, arm, 9);
        assert_eq!(
            &b[..5],
            &[0x89, 0x55, 0x08, 0x5d, 0xe9],
            "臂形 k={k} @ {arm:#x}"
        );
        if k == targets::ID30_EVENT_ID {
            assert_eq!(arm, targets::ID30_ARM, "tbl[30]");
            assert_eq!(arm + 4, targets::ID30_ARM_JMP_SITE, "E9 站");
            let rel = i32::from_le_bytes([b[5], b[6], b[7], b[8]]);
            id30_targets.push((arm as i64 + 9 + rel as i64) as u32);
        }
    }
    assert_eq!(id30_targets, vec![targets::ID30_STUB], "id30 臂尾跳靶");
    // 进入通道 census：全 .text E9→桩恰 1（id30 臂）／E8→桩恰 0。
    let (tva, tbytes) = text_span(&pe);
    assert_eq!(
        rel32_sites(&tbytes, tva, 0xe9, targets::ID30_STUB),
        vec![targets::ID30_ARM_JMP_SITE],
        "全 .text E9→0x6f351980 恰 1 站"
    );
    assert!(
        rel32_sites(&tbytes, tva, 0xe8, targets::ID30_STUB).is_empty(),
        "全 .text E8→0x6f351980 恰 0"
    );
}

#[test]
fn game_dll_scene_backend_and_ctor_bytes() {
    let Some(pe) = image() else {
        eprintln!("skip-with-reason: 语料缺失 Game.dll");
        return;
    };
    let body = read_at(&pe, targets::SCENE_BACKEND, 0xca);
    assert_eq!(
        hex(&sha256(&body)),
        SCENE_BACKEND_SHA256,
        "后端体字节整流锚"
    );
    assert_eq!(
        read_at(&pe, targets::SCENE_MODE_LOAD_SITE, 6),
        vec![0x8b, 0x86, 0x80, 0x01, 0x00, 0x00],
        "mov eax,[esi+0x180]"
    );
    for (site, imm) in [
        (targets::SCENE_MODE_CMP1_SITE, 1u8),
        (targets::SCENE_MODE_CMP3_SITE, 3),
    ] {
        assert_eq!(
            read_at(&pe, site, 3),
            vec![0x83, 0xf8, imm],
            "cmp eax,{imm}"
        );
        let je = read_at(&pe, site + 3, 2);
        assert_eq!(je[0], 0x74, "je rel8 @{:#x}", site + 3);
        assert_eq!(
            site + 5 + je[1] as u32,
            targets::SCENE_BYPASS_ARM,
            "je 靶＝旁路臂"
        );
    }
    assert_eq!(
        read_at(&pe, targets::SCENE_BYPASS_ARM + 8, 6),
        vec![0x8b, 0x8e, 0x00, 0x04, 0x00, 0x00],
        "旁路臂 mov ecx,[esi+0x400]"
    );
    assert_eq!(
        read_at(&pe, 0x6f35_5f15, 6),
        vec![
            0x8b,
            0x8e,
            domain::SCENE_PORTRAIT_SLOT as u8,
            0x03,
            0x00,
            0x00
        ],
        "常路 mov ecx,[esi+0x3f4]"
    );
    assert_eq!(
        read_at(&pe, 0x6f35_5f34, 6),
        vec![0x8b, 0x86, domain::SCENE_PREF_CACHE as u8, 0x02, 0x00, 0x00],
        "常路 mov eax,[esi+0x28c]"
    );
    assert_eq!(
        read_at(&pe, 0x6f35_5fb7, 3),
        vec![0xc2, 0x18, 0x00],
        "真尾 ret 0x18"
    );
    // 后端 E8 caller 恰 1＝JASS wrapper 站。
    let (tva, tbytes) = text_span(&pe);
    assert_eq!(
        rel32_sites(&tbytes, tva, 0xe8, targets::SCENE_BACKEND),
        vec![targets::SCENE_BACKEND_CALL_SITE],
        "后端 E8 census"
    );

    // ctor：界面态清零站＋CinematicPanel 建帧链（E-0193＝批 t S5 同站）。
    assert_eq!(
        read_at(&pe, targets::CTOR_MODE_ZERO_SITE, 10),
        vec![0xc7, 0x87, 0x80, 0x01, 0x00, 0x00, 0, 0, 0, 0],
        "mov [edi+0x180],0"
    );
    assert_eq!(
        read_at(&pe, targets::PANEL_BUILD_CALL_SITE - 5, 5),
        vec![0xb9, 0x18, 0xb6, 0x98, 0x6f],
        "mov ecx,'CinematicPanel'"
    );
    assert_eq!(
        u32_at(&pe, targets::PANEL_BUILD_CALL_SITE - 5 + 1),
        targets::PANEL_NAME_VA
    );
    let name = read_at(&pe, targets::PANEL_NAME_VA, "CinematicPanel".len());
    assert_eq!(name, b"CinematicPanel".to_vec(), "名串");
    assert_eq!(
        read_at(
            &pe,
            targets::PANEL_NAME_VA + "CinematicPanel".len() as u32,
            1
        ),
        vec![0],
        "名串 NUL 终止"
    );
    let e8 = read_at(&pe, targets::PANEL_BUILD_CALL_SITE, 5);
    assert_eq!(e8[0], 0xe8);
    let rel = i32::from_le_bytes([e8[1], e8[2], e8[3], e8[4]]);
    assert_eq!(
        (targets::PANEL_BUILD_CALL_SITE as i64 + 5 + rel as i64) as u32,
        0x6f09_09c0,
        "call FUN_6f0909c0 按名建帧"
    );
    assert_eq!(
        read_at(&pe, targets::PANEL_STORE_SITE, 6),
        vec![0x89, 0x87, 0x00, 0x04, 0x00, 0x00],
        "mov [edi+0x400],eax"
    );
}
