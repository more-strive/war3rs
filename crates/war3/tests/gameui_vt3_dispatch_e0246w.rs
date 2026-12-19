//! E-0246 增补批 w 可写刀「CGameUI vt[3] 键事件分发 33 臂宿主全谱模型层」契约套件
//! （MENU-ARMHOSTS-W 消费写码窗·menu 台账 R493·2026-12-19；消费窗零 REA job
//! 零 War3.exe 启动/attach 零运行期探针 零视觉判读）。
//!
//! 权威面＝`docs/evidence/e0246.md` 增补批 v 事实②／批 w 事实①②④＋勘正候选四笔／
//! 批 x S2／批 y S1。验收向量＝`evidence/summaries/e246{v-runaway,w-armhosts,
//! x-hotkeychain,y-frontline2}.txt`（LF 归一 sha256 身份钉）＋探针源
//! （`evidence/parsers/probe_e246{v,w}_*_ev.py`：SEQ 元组列表／`JUMPTBL`／
//! `ARM_TGT`／`B_NN_*`／`C_*`／`F690_E8`＝模型来源，机械解析不手抄）＋Game.dll
//! 字节锚（身份门 e04d1716…；语料缺席＝skip-with-reason）。
//!
//! 产品面＝`war3::glue::gameui::vt3_dispatch`（登记表机械产出／路由逐句转录）。
//! **期望值绝不取自本实现输出**——路由由「分发体 P1 176 元组 ↔ Game.dll 字节逐条
//! 对拍所得站址表」上的 SEQ 解释器给出（cmp/jcc 取无符号语义＝ISA 定义）；登记表由
//! 探针源列表与 Game.dll 字节（体 sha256／int3 垫／E8 rel32 靶／ret 字节／全 .text
//! 进入通道 census）双向对拍；转发门块与 E-0335 既有 `handler_stack::slot3_gate`
//! 等价对拍。受限解码器只覆盖分发体 P1 的指令形，以总长 0x22C／176 条与 E-0335
//! 四站独立锚校验（`gamemain::insn_len` 为 `pub(crate)` 且不覆盖 `3D/2D` 形＝未命中）。

#![allow(dead_code)]

mod common;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::OnceLock;

use common::sha256;
use war3::audio::click_stations::STATIC_STATIONS;
use war3::camstate::HUB;
use war3::cmd_observer::va::FN_DISPATCH_BODY;
use war3::game_input::handler_stack::{
    self, DispatchOutcome, GameUiState, CGAMEUI_1A0065_CMP_SITE, CGAMEUI_ENABLED_FIELD,
    CGAMEUI_HANDLER_FIELD, CGAMEUI_KEY_DISPATCH_ARM, CGAMEUI_SLOT3_DISPATCH, ENABLE_GATE_SITE,
    FORWARD_READ_SITE, FORWARD_TAILJMP_SITE,
};
use war3::glue::gameui;
use war3::glue::gameui::cine_state::{self, targets as cine};
use war3::glue::gameui::vt3_dispatch::{
    self, code, gate, targets, Vt3Route, ARMS, HOST_BODIES, ID0_HOST_CALLS, SPECIAL_HOSTS,
};
use war3::pe::PeImage;

const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// 摘要身份钉（LF 归一 sha256＝`docs/evidence/e0246.md` 各批验收行登记值）。
const SUMMARY_PINS: [(&str, &str); 4] = [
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
        "summaries/e246y-frontline2.txt",
        "a827f00233bf9e6f13821a703e126cad747ba9dbfc553ee45d7268f6df748a8d",
    ),
];

// 探针源（SEQ 列表／census 列表＝模型来源）。
const PROBE_V: &str = "parsers/probe_e246v_runaway_ev.py";
const PROBE_W: &str = "parsers/probe_e246w_armhosts_ev.py";
/// 详情档。
const DOC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/evidence/e0246.md");

// 体字节 sha256 整流锚（各批验收行／S1b 行登记值）。
const ID30_STUB_SHA256: &str = "7b447b13ba288ed0f473779f74492cb73d59fa037103f537230dd318937a1636";
const ID0_HOST_SHA256: &str = "a87be4df48ddffc502c445e0242f0b7eadf6713205a964e4228ce6a74571b3e7";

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

fn num(s: &str) -> u64 {
    let s = s.trim();
    if let Some(t) = s.strip_prefix("0x") {
        u64::from_str_radix(t, 16)
    } else {
        u64::from_str_radix(s, 10)
    }
    .unwrap_or_else(|e| panic!("非数值 {s:?}：{e}"))
}

/// `op_str` 末段立即数（`"eax, 0x10065"`）。
fn last_imm(op: &str) -> u32 {
    num(op.rsplit(", ").next().unwrap()) as u32
}

/// 探针源内 `NAME = [\n    ("mn", "op"),\n…]` 的 SEQ 元组列表机械解析。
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

/// 探针源内行首 `NAME = ['0xa', …]` 的单行字符串列表机械解析。
fn parse_str_list(src: &str, name: &str) -> Vec<String> {
    let head = format!("\n{name} = [");
    let at = src
        .find(&head)
        .unwrap_or_else(|| panic!("探针缺字符串列表 {name}"));
    let open = at + head.len() - 1;
    let close = src[open..].find(']').unwrap() + open;
    src[open + 1..close]
        .split(',')
        .map(|t| t.trim().trim_matches(|c| c == '\'' || c == '"').to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

fn parse_addrs(src: &str, name: &str) -> Vec<u32> {
    parse_str_list(src, name)
        .iter()
        .map(|s| num(s) as u32)
        .collect()
}

/// 去两侧引号（探针列表项 `'0x…'`／`"0x…"` 两形）。
fn unquote(v: &str) -> &str {
    v.trim().trim_matches(|c: char| c == '\'' || c == '"')
}

/// 探针源内行首 `NAME = [('0xa', '0xb'), …]` 的单行元组列表机械解析。
fn parse_pair_list(src: &str, name: &str) -> Vec<(u32, u32)> {
    let head = format!("\n{name} = [");
    let at = src
        .find(&head)
        .unwrap_or_else(|| panic!("探针缺元组列表 {name}"));
    let open = at + head.len() - 1;
    let close = src[open..].find('\n').unwrap() + open;
    let body = src[open + 1..close].trim().trim_end_matches(']').trim();
    if body.is_empty() {
        return Vec::new();
    }
    body.split("), (")
        .map(|item| {
            let item = item.trim().trim_start_matches('(').trim_end_matches(')');
            let (a, b) = item.split_once(',').unwrap();

            (num(unquote(a)) as u32, num(unquote(b)) as u32)
        })
        .collect()
}

/// 探针源按 `# --- … ---` 注记行切段（段尾＝下一 `# --- ` 或 `# ====` 行）。
fn section<'a>(src: &'a str, marker: &str) -> &'a str {
    let at = src
        .find(marker)
        .unwrap_or_else(|| panic!("探针缺段 {marker}"));
    let rest = &src[at..];
    let mut end = rest.len();
    for stop in ["\n# --- ", "\n# ============"] {
        if let Some(i) = rest[1..].find(stop) {
            end = end.min(i + 1);
        }
    }
    &rest[..end]
}

/// 段内 `ins = walk_range(0xA, 0xB)`。
fn walk_range(sec: &str) -> (u32, u32) {
    let needle = "walk_range(0x";
    let at = sec.find(needle).unwrap();
    let rest = &sec[at + needle.len()..];
    let close = rest.find(')').unwrap();
    let (a, b) = rest[..close].split_once(", 0x").unwrap();
    (
        u32::from_str_radix(a, 16).unwrap(),
        u32::from_str_radix(b, 16).unwrap(),
    )
}

/// 段内 `seg_sha(ins) == "<64 hex>"`。
fn seg_sha(sec: &str) -> &str {
    let needle = "seg_sha(ins) == \"";
    let at = sec.find(needle).unwrap();
    &sec[at + needle.len()..at + needle.len() + 64]
}

/// 段内尾垫 int3 条数（`rdva(…, N) == bytes([0xCC]) * N`；无此形＝PASS 标签「尾垫 0cc」）。
fn pad_cc(sec: &str) -> u8 {
    let needle = ") == bytes([0xCC]) * ";
    match sec.find(needle) {
        Some(i) => {
            let d = &sec[i + needle.len()..];
            d[..d.find(',').unwrap()].parse().unwrap()
        }
        None => {
            assert!(sec.contains("尾垫 0cc"), "段内无尾垫钉");
            0
        }
    }
}

/// 行内 `{0x6f351806/8ac/90b/928}` 形简写地址展开（后项取首项高位；全按十六进制读）。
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

/// 语料缺席时的统一 skip（打印原因后返回）。
macro_rules! need_dll {
    ($pe:expr) => {
        match $pe {
            Some(pe) => pe,
            None => {
                eprintln!("SKIP: Game.dll 语料缺席（testdata/WarcraftIIIFrozenThrone/Game.dll）");
                return;
            }
        }
    };
}

// ─────────────────────────
// 受限解码器（只覆盖分发体 P1 的指令形；未覆盖形＝panic，不猜长度）
// ─────────────────────────

/// capstone 风格数值渲染（<10 十进制；否则 `0x` 十六进制）。
fn cs_num(v: u32) -> String {
    if v < 10 {
        v.to_string()
    } else {
        format!("{v:#x}")
    }
}

const REGS: [&str; 8] = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"];
const JCC: [&str; 8] = ["jo", "jno", "jb", "jae", "je", "jne", "jbe", "ja"];

struct Dec {
    len: usize,
    mn: &'static str,
    op: String,
}

/// `mov r32, r/m32`（opcode 0x8B）与 `mov r/m32, r32`（0x89）共用的 ModRM 操作数：
/// 返回 (ModRM+disp 字节数, 操作数文本)。仅 P1 出现的形（无 SIP/SIB 形）。
fn mem_operand(t: &[u8]) -> (usize, String) {
    let m = t[0];
    let (md, rm) = (m >> 6, m & 7);
    match md {
        3 => (1, REGS[rm as usize].to_string()),
        1 => (
            2,
            format!(
                "dword ptr [{} + {}]",
                REGS[rm as usize],
                cs_num(t[1] as u32)
            ),
        ),
        0 if rm == 5 => panic!("disp32 绝对寻址形不在 P1"),
        0 => (1, format!("dword ptr [{}]", REGS[rm as usize])),
        2 => {
            let d = u32::from_le_bytes([t[1], t[2], t[3], t[4]]);
            (
                5,
                format!("dword ptr [{} + {}]", REGS[rm as usize], cs_num(d)),
            )
        }
        _ => unreachable!(),
    }
}

fn decode(t: &[u8], va: u32) -> Dec {
    let rel32 = |i: usize, insn_len: usize| -> u32 {
        let rel = i32::from_le_bytes([t[i], t[i + 1], t[i + 2], t[i + 3]]);
        va.wrapping_add(insn_len as u32).wrapping_add(rel as u32)
    };
    match t[0] {
        0x55 => Dec {
            len: 1,
            mn: "push",
            op: "ebp".into(),
        },
        0x5d => Dec {
            len: 1,
            mn: "pop",
            op: "ebp".into(),
        },
        0x48 => Dec {
            len: 1,
            mn: "dec",
            op: "eax".into(),
        },
        0x8b | 0x89 => {
            let (n, mem) = mem_operand(&t[1..]);
            let m = t[1];
            let reg = REGS[((m >> 3) & 7) as usize];
            let op = if t[0] == 0x8b {
                format!("{reg}, {mem}")
            } else {
                format!("{mem}, {reg}")
            };
            Dec {
                len: 1 + n,
                mn: "mov",
                op,
            }
        }
        0x3d => Dec {
            len: 5,
            mn: "cmp",
            op: format!(
                "eax, {}",
                cs_num(u32::from_le_bytes([t[1], t[2], t[3], t[4]]))
            ),
        },
        0x2d => Dec {
            len: 5,
            mn: "sub",
            op: format!(
                "eax, {}",
                cs_num(u32::from_le_bytes([t[1], t[2], t[3], t[4]]))
            ),
        },
        0xb8 => Dec {
            len: 5,
            mn: "mov",
            op: format!(
                "eax, {}",
                cs_num(u32::from_le_bytes([t[1], t[2], t[3], t[4]]))
            ),
        },
        0xc2 => Dec {
            len: 3,
            mn: "ret",
            op: format!("{}", u16::from_le_bytes([t[1], t[2]])),
        },
        0x33 if t[1] == 0xc0 => Dec {
            len: 2,
            mn: "xor",
            op: "eax, eax".into(),
        },
        0x85 if t[1] == 0xc9 => Dec {
            len: 2,
            mn: "test",
            op: "ecx, ecx".into(),
        },
        0x83 => {
            // `/7 cmp r/m32, imm8`（reg 字段＝7）。
            assert_eq!((t[1] >> 3) & 7, 7, "0x83 仅 cmp /7 形");
            let (n, mem) = mem_operand(&t[1..]);
            let imm = t[1 + n] as u32;
            Dec {
                len: 2 + n,
                mn: "cmp",
                op: format!("{mem}, {}", cs_num(imm)),
            }
        }
        0x0f if (0x80..=0x8f).contains(&t[1]) => Dec {
            len: 6,
            mn: JCC[(t[1] & 7) as usize],
            op: format!("{:#x}", rel32(2, 6)),
        },
        0x70..=0x7f => {
            let target = va.wrapping_add(2).wrapping_add(t[1] as i8 as i32 as u32);
            Dec {
                len: 2,
                mn: JCC[(t[0] & 7) as usize],
                op: format!("{target:#x}"),
            }
        }
        0xe9 => Dec {
            len: 5,
            mn: "jmp",
            op: format!("{:#x}", rel32(1, 5)),
        },
        0xff if t[1] == 0x24 && t[2] == 0x85 => {
            let d = u32::from_le_bytes([t[3], t[4], t[5], t[6]]);
            Dec {
                len: 7,
                mn: "jmp",
                op: format!("dword ptr [eax*4 + {}]", cs_num(d)),
            }
        }
        0xff if t[1] == 0x60 && t[2] == 0x0c => Dec {
            len: 3,
            mn: "jmp",
            op: "dword ptr [eax + 0xc]".into(),
        },
        other => panic!("未覆盖指令形 {other:#02x} @ {va:#x}（受限解码器不猜长度）"),
    }
}

// ─────────────────────────
// 分发体 P1：元组 ↔ Game.dll 字节逐条对拍＋站址表
// ─────────────────────────

/// 自 `DISPATCHER` 逐条解码，与 P1 SEQ 元组逐条对拍；返回 (站址表, .text 起 VA,
/// .text 字节)。
fn dispatcher_walk(pe: &PeImage<'_>, seq: &[(String, String)]) -> (Vec<u32>, u32, Vec<u8>) {
    let (tva, text) = text_span(pe);
    let mut va = targets::DISPATCHER;
    let mut addr = Vec::with_capacity(seq.len());
    for (i, (mn, op)) in seq.iter().enumerate() {
        let off = (va - tva) as usize;
        let d = decode(&text[off..], va);
        assert_eq!(
            (d.mn, d.op.as_str()),
            (mn.as_str(), op.as_str()),
            "P1 元组 {i} @ {va:#x}"
        );
        addr.push(va);
        va += d.len as u32;
    }
    (addr, tva, text)
}

/// 全 .text 单趟 census：`opcode rel32 → target`（target ∈ targets）的站表（升址；
/// 与探针 e8/e9_census 同法＝字节扫，不按指令界）。
fn census(text: &[u8], tva: u32, opcode: u8, targets: &HashSet<u32>) -> HashMap<u32, Vec<u32>> {
    let mut out: HashMap<u32, Vec<u32>> = HashMap::new();
    for i in 0..text.len().saturating_sub(4) {
        if text[i] != opcode {
            continue;
        }
        let rel = i32::from_le_bytes([text[i + 1], text[i + 2], text[i + 3], text[i + 4]]);
        let site = tva + i as u32;
        let target = (i64::from(site) + 5 + i64::from(rel)) as u32;
        if targets.contains(&target) {
            out.entry(target).or_default().push(site);
        }
    }
    out
}

/// 全体被登记宿主（33 臂宿主＋四体＋分发体）的 E8／E9 进入通道 census。
fn host_census(text: &[u8], tva: u32) -> (HashMap<u32, Vec<u32>>, HashMap<u32, Vec<u32>>) {
    let mut set: HashSet<u32> = ARMS.iter().map(|a| a.host).collect();
    set.extend(SPECIAL_HOSTS.iter().map(|s| s.host));
    set.insert(targets::DISPATCHER);
    (census(text, tva, 0xE8, &set), census(text, tva, 0xE9, &set))
}

/// 解释器结局：尾跳宿主／`ret 4` 返回值／经 handler vtable 间接尾跳。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Jump(u32),
    Ret(u32),
    Forward,
}

fn cond(mn: &str, cf: bool, zf: bool) -> bool {
    match mn {
        "ja" => !cf && !zf,
        "jae" => !cf,
        "jb" => cf,
        "jbe" => cf || zf,
        "je" => zf,
        "jne" => !zf,
        other => panic!("未覆盖 jcc {other}"),
    }
}

/// P1 SEQ 解释器：在站址表 `addr` 上按元组序执行（eax＝事件码起；cmp/test/sub/dec
/// 取无符号标志语义），直到尾跳或 `ret`。门块读域由 (enabled, handler) 给定。
fn interpret(
    seq: &[(String, String)],
    addr: &[u32],
    pe: &PeImage<'_>,
    code: u32,
    enabled: bool,
    handler: Option<u32>,
) -> Outcome {
    let idx_of = |t: u32| {
        addr.iter()
            .position(|&a| a == t)
            .unwrap_or_else(|| panic!("跳转靶 {t:#x} 非 P1 指令起点"))
    };
    let mut pc = 0usize;
    let mut eax = code; // `mov eax,[edx+8]`＝事件码
    let mut ecx = 0u32;
    let mut zf = false;
    let mut cf = false;
    for _ in 0..512 {
        let (mn, op) = (&seq[pc].0, &seq[pc].1);
        match mn.as_str() {
            "cmp" if op.starts_with("eax, ") => {
                let imm = last_imm(op);
                cf = eax < imm;
                zf = eax == imm;
                pc += 1;
            }
            "cmp" => {
                // `cmp dword ptr [ecx + 0x1ac], 0`（使能门读域）。
                assert_eq!(op, "dword ptr [ecx + 0x1ac], 0", "未覆盖 cmp {op}");
                assert_eq!(gate::ENABLED_FIELD, 0x1ac);
                zf = !enabled;
                cf = false;
                pc += 1;
            }
            "test" => {
                assert_eq!(op, "ecx, ecx");
                zf = ecx == 0;
                cf = false;
                pc += 1;
            }
            "sub" => {
                let imm = last_imm(op);
                cf = eax < imm;
                eax = eax.wrapping_sub(imm);
                zf = eax == 0;
                pc += 1;
            }
            "dec" => {
                eax = eax.wrapping_sub(1);
                zf = eax == 0;
                pc += 1;
            }
            "xor" => {
                assert_eq!(op, "eax, eax");
                eax = 0;
                zf = true;
                cf = false;
                pc += 1;
            }
            "mov" => {
                match op.as_str() {
                    "eax, 1" => eax = 1,
                    "ecx, dword ptr [ecx + 0x1b4]" => ecx = handler.unwrap_or(0),
                    // `mov eax,[ecx]`＝handler vtable 读（对结局无关）；其余＝栈帧/
                    // 实参回写，不改解释器状态。
                    _ => {}
                }
                pc += 1;
            }
            "ret" => {
                assert_eq!(op, "4", "ret 4");
                return Outcome::Ret(eax);
            }
            "jmp" => {
                if let Some(d) = op.strip_prefix("dword ptr [eax*4 + ") {
                    // 跳表项取自 Game.dll 字节。
                    assert_eq!(
                        d.trim_end_matches(']'),
                        format!("{:#x}", targets::JUMP_TABLE)
                    );
                    assert!(eax <= code::TABLE_MAX, "跳表域内（eax={eax:#x}）");
                    let entry = u32_at(pe, targets::JUMP_TABLE + 4 * eax);
                    pc = idx_of(entry);
                } else if op == "dword ptr [eax + 0xc]" {
                    return Outcome::Forward;
                } else {
                    return Outcome::Jump(num(op) as u32);
                }
            }
            "push" | "pop" => pc += 1,
            other if other.starts_with('j') => {
                pc = if cond(other, cf, zf) {
                    idx_of(num(op) as u32)
                } else {
                    pc + 1
                };
            }
            other => panic!("未覆盖元组 {other} {op}"),
        }
    }
    panic!("解释器未终止（code={code:#x}）");
}

/// 待测事件码集：P1 全部 cmp/sub 立即数 ±2、相邻立即数中点与两端、33 个 id 与 0x21、
/// u32 边界、LCG 伪随机 4096 个——决策树的每个叶区至少取内点一点＋两侧边界。
fn probe_codes(seq: &[(String, String)]) -> BTreeSet<u32> {
    let mut imms: Vec<u32> = seq
        .iter()
        .filter(|(m, _)| m == "cmp" || m == "sub")
        .filter(|(_, o)| o.starts_with("eax, "))
        .map(|(_, o)| last_imm(o))
        .collect();
    imms.sort_unstable();
    imms.dedup();
    assert_eq!(imms.len(), 17, "P1 对 eax 的立即数个数（16 cmp＋1 sub）");
    let mut set: BTreeSet<u32> = BTreeSet::new();
    for &v in &imms {
        for d in [0u32, 1, 2] {
            set.insert(v.wrapping_sub(d));
            set.insert(v.wrapping_add(d));
        }
    }
    let mut prev = 0u32;
    for &v in &imms {
        if v > prev {
            set.insert(prev + (v - prev) / 2);
        }
        prev = v;
    }
    set.insert(u32::MAX);
    set.insert(u32::MAX - 1);
    set.insert(0x8000_0000);
    set.insert(0x7fff_ffff);
    set.extend(0..=0x21u32);
    // LCG（Numerical Recipes 常数；确定性）。
    let mut x = 0x6f35_19c0u32;
    for _ in 0..4096 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        set.insert(x);
    }
    set
}

// ─────────────────────────
// §1 摘要身份钉
// ─────────────────────────

#[test]
fn summary_identity_pins() {
    for (rel, want) in SUMMARY_PINS {
        assert_eq!(sha256_lf(&read(rel)), want, "摘要身份钉 {rel}");
    }
}

// ─────────────────────────
// §2 分发体 P1：176 元组 ↔ Game.dll 字节逐条（V2）＋站址独立锚（V3）
// ─────────────────────────

#[test]
fn dispatcher_p1_seq_matches_game_dll() {
    let pe = need_dll!(image());
    let sv = text(PROBE_V);
    let seq = parse_seq(&sv, "DISP_6f3519c0_P1");
    assert_eq!(seq.len(), 176, "批 v S2：分发体 P1 176 条");
    let (addr, tva, text) = dispatcher_walk(&pe, &seq);
    let span = |a: u32, b: u32| text[(a - tva) as usize..(b - tva) as usize].to_vec();
    assert_eq!(targets::JUMP_TABLE - targets::DISPATCHER, 0x22c, "P1 0x22C");
    assert_eq!(
        addr[175] + 5,
        targets::JUMP_TABLE,
        "P1 段尾（末臂 jmp 尾）＝跳表基 0x6f351bec"
    );
    assert_eq!(
        hex(&sha256(&span(targets::DISPATCHER, targets::JUMP_TABLE))),
        targets::P1_SHA256,
        "P1 体字节 sha256 整流锚"
    );

    // 进入序（EC2）：事件指针→事件码→界检三档→间接跳。
    let t = |i: usize| (seq[i].0.as_str(), seq[i].1.as_str());
    assert_eq!(t(0), ("push", "ebp"));
    assert_eq!(t(1), ("mov", "ebp, esp"));
    assert_eq!(t(2), ("mov", "edx, dword ptr [ebp + 8]"), "arg1＝事件指针");
    assert_eq!(t(3), ("mov", "eax, dword ptr [edx + 8]"), "事件码＝[evt+8]");
    assert_eq!(t(4), ("cmp", "eax, 0x10065"));
    assert_eq!(
        (t(5).0, num(t(5).1) as u32),
        ("ja", targets::DOMAIN_SEGMENT)
    );
    assert_eq!(t(6), ("cmp", "eax, 0x10064"));
    assert_eq!((t(7).0, num(t(7).1) as u32), ("jae", targets::GATE_BLOCK));
    assert_eq!(t(8), ("cmp", "eax, 0x20"));
    assert_eq!(
        (t(9).0, num(t(9).1) as u32),
        ("ja", targets::RETURN_ONE_SITE)
    );
    assert_eq!(
        t(10),
        (
            "jmp",
            format!("dword ptr [eax*4 + {:#x}]", targets::JUMP_TABLE).as_str()
        )
    );
    assert_eq!(code::GATE_RANGE_HI, 0x1_0065);
    assert_eq!(code::GATE_RANGE_LO, 0x1_0064);
    assert_eq!(code::TABLE_MAX, 0x20);

    // 站址独立锚：E-0335 Q1 `handler_stack` 四站（另一证据线）＝本站址表。
    let idx_of_op = |op: &str| seq.iter().position(|(_, o)| o == op).unwrap();
    assert_eq!(addr[idx_of_op("eax, 0x1a0065")], CGAMEUI_1A0065_CMP_SITE);
    assert_eq!(
        addr[idx_of_op("dword ptr [ecx + 0x1ac], 0")],
        ENABLE_GATE_SITE
    );
    assert_eq!(targets::GATE_BLOCK, ENABLE_GATE_SITE);
    assert_eq!(
        addr[idx_of_op("ecx, dword ptr [ecx + 0x1b4]")],
        FORWARD_READ_SITE
    );
    assert_eq!(targets::FORWARD_READ_SITE, FORWARD_READ_SITE);
    assert_eq!(
        addr[idx_of_op("dword ptr [eax + 0xc]")],
        FORWARD_TAILJMP_SITE
    );
    assert_eq!(targets::FORWARD_TAILJMP_SITE, FORWARD_TAILJMP_SITE);
    // 兜底块站＝`mov eax, 1`。
    let ret1 = addr
        .iter()
        .position(|&a| a == targets::RETURN_ONE_SITE)
        .unwrap();
    assert_eq!(t(ret1), ("mov", "eax, 1"));
    assert_eq!(t(ret1 + 1), ("pop", "ebp"));
    assert_eq!(t(ret1 + 2), ("ret", "4"));
    // 转发门块尾跳前序：handler 空门→取 vtable→实参回写事件指针→弹帧→尾跳。
    let tail = idx_of_op("dword ptr [eax + 0xc]");
    assert_eq!(t(tail - 5), ("test", "ecx, ecx"));
    assert_eq!(t(tail - 3), ("mov", "eax, dword ptr [ecx]"));
    assert_eq!(t(tail - 2), ("mov", "dword ptr [ebp + 8], edx"));
    assert_eq!(t(tail - 1), ("pop", "ebp"));
    // 使能门关支：`xor eax,eax; pop ebp; ret 4`（返 0）。
    let gate = idx_of_op("dword ptr [ecx + 0x1ac], 0");
    assert_eq!(t(gate + 2), ("xor", "eax, eax"));
    assert_eq!(t(gate + 4), ("ret", "4"));

    // 臂块：idx 11..109＝33×(mov/pop/jmp)，E9 站＝臂起+4；臂块尾＝域臂段起。
    for i in 11..110 {
        match (i - 11) % 3 {
            0 => assert_eq!(t(i), ("mov", "dword ptr [ebp + 8], edx")),
            1 => {
                assert_eq!(t(i), ("pop", "ebp"));
                assert_eq!(addr[i + 1], addr[i - 1] + 4, "E9 站＝臂起+4");
            }
            _ => assert_eq!(t(i).0, "jmp"),
        }
    }
    assert_eq!(addr[110], targets::DOMAIN_SEGMENT);
    assert_eq!(
        targets::ARM_BLOCK_FIRST + 33 * targets::ARM_STRIDE,
        targets::DOMAIN_SEGMENT,
        "臂块 33×9B 恰抵域臂段起"
    );
    assert_eq!(t(110), ("cmp", "eax, 0x1a0068"));
    assert_eq!(addr[11], targets::ARM_BLOCK_FIRST);
    // 入臂前 44 条零 ECX 写（ECX=this 保持）。
    assert!(
        !seq[..44].iter().any(|(_, o)| o.starts_with("ecx, ")),
        "入臂前 44 条零 ECX 写"
    );

    // P3：49 条·体 sha256·P3 块起＝跳表尾＝id28 臂宿主。
    let p3 = parse_seq(&sv, "DISP_6f3519c0_P3");
    assert_eq!(p3.len(), 49, "批 v S2：P3 49 条");
    assert_eq!(u32::from(ARMS[28].insns), 49);
    assert_eq!(ARMS[28].host, targets::P3_BLOCK);
    assert_eq!(
        hex(&sha256(&span(targets::P3_BLOCK, targets::P3_END))),
        targets::P3_SHA256,
        "P3 体字节 sha256 整流锚"
    );
    assert_eq!(targets::P3_END - targets::P3_BLOCK, 0xd2);

    // 分发体直接 E8 callers 全零（纯 vt[3] 虚调间接面）。
    let only = HashSet::from([targets::DISPATCHER]);
    assert!(
        census(&text, tva, 0xE8, &only)
            .get(&targets::DISPATCHER)
            .is_none(),
        "分发体 E8 callers 全零"
    );

    // vt[3] 槽值直落（Game.dll 字节）＋三处既有锚常量同值。
    assert_eq!(u32_at(&pe, targets::CGAMEUI_VT + 12), targets::DISPATCHER);
    assert_eq!(targets::CGAMEUI_VT, war3::cmd_observer::va::CGAMEUI_VTABLE);
    assert_eq!(
        targets::DISPATCHER,
        war3::cmd_observer::va::FN_KEY_DISPATCHER
    );
    assert_eq!(targets::DISPATCHER, CGAMEUI_SLOT3_DISPATCH);
    assert_eq!(targets::DISPATCHER, cine::VT3_DISPATCHER);
    assert_eq!(targets::JUMP_TABLE, cine::VT3_JUMP_TABLE);
    // RTTI 走查（产品 `gameui::type_name` 读 Game.dll 字节）：vt→COL→TD→'.?AVCGameUI@@'。
    let fake_obj = 0x7fff_0000u32;
    let read_u32 = |a: u32| -> Option<u32> {
        if a == fake_obj {
            return Some(targets::CGAMEUI_VT);
        }
        pe.va_to_rva(a)
            .and_then(|r| pe.read(r, 4))
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let read_name = |td: u32| -> Option<String> {
        let b = pe.va_to_rva(td + 8).and_then(|r| pe.read(r, 32))?;
        let n = b.iter().position(|&c| c == 0)?;
        Some(String::from_utf8_lossy(&b[..n]).into_owned())
    };
    let name = gameui::type_name(fake_obj, read_u32, read_name).unwrap();
    assert_eq!(name, gameui::targets::RTTI_NAME);
    assert!(gameui::is_cgameui(&name));
}

// ─────────────────────────
// §3 跳表 33 项与 33 臂 ↔ Game.dll 字节 ↔ 登记表（V4）
// ─────────────────────────

#[test]
fn jump_table_and_arms_match_binary() {
    let pe = need_dll!(image());
    let (tva, tb) = text_span(&pe);
    let sv = text(PROBE_V);
    let sw = text(PROBE_W);
    let jt = parse_addrs(&sv, "JUMPTBL");
    let at = parse_addrs(&sw, "ARM_TGT");
    assert_eq!(jt.len(), 33);
    assert_eq!(at.len(), 33);
    assert_eq!(ARMS.len(), 33);
    let mut hosts = HashSet::new();
    let mut arms = HashSet::new();
    for id in 0..33u32 {
        let a = vt3_dispatch::arm(id).unwrap();
        assert_eq!(u32::from(a.id), id);
        // 跳表项（Game.dll dword）＝JUMPTBL＝登记臂起。
        assert_eq!(
            u32_at(&pe, targets::JUMP_TABLE + 4 * id),
            jt[id as usize],
            "跳表项 id={id}"
        );
        assert_eq!(jt[id as usize], a.arm, "ARMS[{id}].arm");
        // 臂 9B 字节形 `89 55 08 5D E9 rel32`；E9 靶＝ARM_TGT＝登记宿主。
        let off = (a.arm - tva) as usize;
        let b = &tb[off..off + 9];
        assert_eq!(&b[..5], &[0x89, 0x55, 0x08, 0x5d, 0xe9], "臂字节形 id={id}");
        let rel = i32::from_le_bytes([b[5], b[6], b[7], b[8]]);
        let tgt = (i64::from(a.arm) + 9 + i64::from(rel)) as u32;
        assert_eq!(tgt, at[id as usize], "臂尾 E9 靶（探针 ARM_TGT）id={id}");
        assert_eq!(tgt, a.host, "ARMS[{id}].host");
        assert_eq!(a.jmp_site(), a.arm + 4);
        assert!(hosts.insert(a.host), "33 靶全唯一");
        assert!(arms.insert(a.arm), "33 臂全异");
        assert_eq!(
            vt3_dispatch::arm_block_index(id),
            Some(((a.arm - targets::ARM_BLOCK_FIRST) / targets::ARM_STRIDE) as usize)
        );
        assert!(vt3_dispatch::arm_of_host(a.host).is_some());
    }
    // 跳表＝臂块起点集双射（地址序）。
    let mut sorted = jt.clone();
    sorted.sort_unstable();
    let block: Vec<u32> = (0..33)
        .map(|k| targets::ARM_BLOCK_FIRST + k * targets::ARM_STRIDE)
        .collect();
    assert_eq!(sorted, block);
    assert_eq!(sorted[0], 0x6f35_19ef);
    assert_eq!(sorted[32], 0x6f35_1b0f);
    // 臂块序双射：33 个 id 落 33 个不同臂块。
    let mut blocks: Vec<usize> = (0..33)
        .map(|id| vt3_dispatch::arm_block_index(id).unwrap())
        .collect();
    blocks.sort_unstable();
    assert_eq!(blocks, (0..33).collect::<Vec<_>>());
    // 臂块按地址序≠id 序（例：id28＝首块、id0＝第 10 块）。
    assert_eq!(vt3_dispatch::arm_block_index(28), Some(0));
    assert_eq!(vt3_dispatch::arm_block_index(0), Some(10));
    // tbl[33] 位非代码指针＝表恰 33 项（批 v S2）。
    let after = u32_at(&pe, targets::JUMP_TABLE + 33 * 4);
    assert!(
        !(0x6f00_1000..0x6f95_0000).contains(&after),
        "tbl[33]={after:#x}"
    );
    assert_eq!(targets::JUMP_TABLE + 33 * 4, targets::P3_BLOCK);
    assert!(vt3_dispatch::arm(33).is_none());
    assert_eq!(vt3_dispatch::arm(u32::MAX), None);

    // 进入通道 census：id0 恰 1 站 0x6f351a4d；id30 恰 1 站 0x6f351a05 且 E8 恰 0。
    let (e8, e9) = host_census(&tb, tva);
    assert_eq!(e9[&ARMS[0].host], vec![ARMS[0].jmp_site()]);
    assert_eq!(e9[&ARMS[0].host], vec![0x6f35_1a4d]);
    assert_eq!(e9[&ARMS[30].host], vec![ARMS[30].jmp_site()]);
    assert_eq!(e9[&ARMS[30].host], vec![cine::ID30_ARM_JMP_SITE]);
    assert!(e8.get(&ARMS[30].host).is_none(), "id30 桩 E8 恰 0");
    assert!(e9[&ARMS[28].host].contains(&ARMS[28].jmp_site()));
    assert_eq!(ARMS[28].jmp_site(), 0x6f35_19f3);
}

// ─────────────────────────
// §4 路由决策树 ↔ P1 SEQ 解释器（V5）
// ─────────────────────────

#[test]
fn route_matches_seq_interpreter() {
    let pe = need_dll!(image());
    let seq = parse_seq(&text(PROBE_V), "DISP_6f3519c0_P1");
    let (addr, _, _) = dispatcher_walk(&pe, &seq);
    let codes = probe_codes(&seq);
    assert!(codes.len() > 4000, "待测码数 {}", codes.len());

    let states = [
        (false, None),
        (false, Some(0x6f99_0001u32)),
        (true, None),
        (true, Some(0x6f99_0001u32)),
    ];
    let mut gate_codes = 0usize;
    for &c in &codes {
        let outs: Vec<Outcome> = states
            .iter()
            .map(|&(en, h)| interpret(&seq, &addr, &pe, c, en, h))
            .collect();
        let route = vt3_dispatch::route(c);
        let tail = vt3_dispatch::tail_target(route);
        match outs[3] {
            // 使能＋handler 在位态：结局＝产品去向。
            Outcome::Jump(h) => {
                assert_eq!(tail, Some(h), "尾跳靶 code={c:#x}");
                for o in &outs {
                    assert_eq!(*o, Outcome::Jump(h), "状态无关 code={c:#x}");
                }
                if c <= code::TABLE_MAX {
                    assert_eq!(route, Vt3Route::Arm(c as u8), "跳表臂 code={c:#x}");
                    assert_eq!(h, ARMS[c as usize].host);
                } else {
                    let s = vt3_dispatch::special_host(c).unwrap();
                    assert_eq!(s.host, h, "特支/域臂宿主 code={c:#x}");
                    assert!(
                        matches!(
                            route,
                            Vt3Route::Hub40040065
                                | Vt3Route::KeyDispatch40060064
                                | Vt3Route::Domain40060066
                                | Vt3Route::Domain40060067
                        ),
                        "非跳表尾跳码必为四体之一 code={c:#x}"
                    );
                }
                assert_eq!(vt3_dispatch::forwards_to_handler(c), false);
            }
            Outcome::Ret(1) => {
                assert_eq!(route, Vt3Route::ReturnOne, "兜底 code={c:#x}");
                assert_eq!(tail, None);
                for o in &outs {
                    assert_eq!(*o, Outcome::Ret(1), "状态无关 code={c:#x}");
                }
                assert_eq!(vt3_dispatch::forwards_to_handler(c), false);
            }
            Outcome::Forward => {
                assert_eq!(route, Vt3Route::HandlerForward, "门块 code={c:#x}");
                assert_eq!(tail, None);
                assert_eq!(vt3_dispatch::forwards_to_handler(c), true);
                gate_codes += 1;
                assert!(
                    code::HANDLER_FORWARD_RANGES
                        .iter()
                        .any(|&(lo, hi)| lo <= c && c <= hi),
                    "码段表覆盖 code={c:#x}"
                );
            }
            other => panic!("使能＋handler 态下的意外结局 {other:?} code={c:#x}"),
        }
    }
    // 码段表每段至少被探到一个码；段外紧邻码必非门块。
    for &(lo, hi) in &code::HANDLER_FORWARD_RANGES {
        assert!(
            codes.contains(&lo) && codes.contains(&hi),
            "码段 {lo:#x}..={hi:#x}"
        );
        assert!(vt3_dispatch::forwards_to_handler(lo) && vt3_dispatch::forwards_to_handler(hi));
        if lo > 0 {
            assert!(!vt3_dispatch::forwards_to_handler(lo - 1));
        }
        assert!(!vt3_dispatch::forwards_to_handler(hi.wrapping_add(1)));
    }
    assert!(gate_codes >= 8);

    // 定点：33 个 id 全走跳表臂；四体码；批 v「特支」两码与 0x400500c9 入门块。
    for id in 0..=0x20u32 {
        assert_eq!(vt3_dispatch::route(id), Vt3Route::Arm(id as u8));
    }
    assert_eq!(vt3_dispatch::route(0x21), Vt3Route::ReturnOne);
    assert_eq!(vt3_dispatch::route(0x10063), Vt3Route::ReturnOne);
    assert_eq!(
        vt3_dispatch::route(code::GATE_RANGE_LO),
        Vt3Route::HandlerForward
    );
    assert_eq!(
        vt3_dispatch::route(code::GATE_RANGE_HI),
        Vt3Route::HandlerForward
    );
    assert_eq!(vt3_dispatch::route(0x10066), Vt3Route::ReturnOne);
    assert_eq!(vt3_dispatch::route(code::HUB), Vt3Route::Hub40040065);
    assert_eq!(
        vt3_dispatch::route(code::KEY_DISPATCH),
        Vt3Route::KeyDispatch40060064
    );
    assert_eq!(
        vt3_dispatch::route(code::DOMAIN_0066),
        Vt3Route::Domain40060066
    );
    assert_eq!(
        vt3_dispatch::route(code::DOMAIN_0067),
        Vt3Route::Domain40060067
    );
    assert_eq!(vt3_dispatch::route(0x4005_00c9), Vt3Route::HandlerForward);
    assert_eq!(vt3_dispatch::route(0x4006_0068), Vt3Route::ReturnOne);
    assert_eq!(vt3_dispatch::route(u32::MAX), Vt3Route::ReturnOne);
    // 四体码的尾跳靶＝登记宿主。
    assert_eq!(
        vt3_dispatch::tail_target(Vt3Route::Hub40040065),
        Some(SPECIAL_HOSTS[0].host)
    );
    assert_eq!(
        vt3_dispatch::tail_target(Vt3Route::KeyDispatch40060064),
        Some(SPECIAL_HOSTS[1].host)
    );
    assert_eq!(
        vt3_dispatch::tail_target(Vt3Route::Domain40060066),
        Some(SPECIAL_HOSTS[2].host)
    );
    assert_eq!(
        vt3_dispatch::tail_target(Vt3Route::Domain40060067),
        Some(SPECIAL_HOSTS[3].host)
    );
    assert_eq!(
        vt3_dispatch::tail_target(Vt3Route::Arm(30)),
        Some(cine::ID30_STUB)
    );
    // 与 R492 进入链判据等价：reaches_id30 ⟺ route＝Arm(30)。
    for &c in &codes {
        assert_eq!(
            cine_state::reaches_id30(c),
            vt3_dispatch::route(c) == Vt3Route::Arm(30),
            "reaches_id30 ⟺ Arm(30) code={c:#x}"
        );
    }
}

// ─────────────────────────
// §5 转发门块 ↔ E-0335 `handler_stack::slot3_gate` 等价（V6）
// ─────────────────────────

#[test]
fn handler_forward_equals_slot3_gate() {
    let pe = need_dll!(image());
    let seq = parse_seq(&text(PROBE_V), "DISP_6f3519c0_P1");
    let (addr, _, _) = dispatcher_walk(&pe, &seq);
    // 读域与站锚：两证据线同字段同站（单域双名）。
    assert_eq!(gate::ENABLED_FIELD, CGAMEUI_ENABLED_FIELD);
    assert_eq!(gate::HANDLER_FIELD, CGAMEUI_HANDLER_FIELD);
    assert_eq!(gate::ENABLED_FIELD, 0x1ac);
    assert_eq!(gate::HANDLER_FIELD, 0x1b4);
    assert_eq!(
        handler_stack::FORWARD_TAILJMP_SITE - handler_stack::FORWARD_READ_SITE,
        0x10
    );
    assert_eq!(
        gameui::domain_at(gate::ENABLED_FIELD).unwrap().name,
        "ResumeB 显隐读域"
    );
    assert_eq!(
        gameui::domain_at(gate::HANDLER_FIELD).unwrap().name,
        "当前模态菜单"
    );

    let handler = 0x6f99_0001u32;
    let mut checked = 0usize;
    for &c in &probe_codes(&seq) {
        if !vt3_dispatch::forwards_to_handler(c) {
            continue;
        }
        checked += 1;
        for (enabled, has_handler, state) in [
            (false, false, GameUiState::default()),
            (
                false,
                true,
                GameUiState {
                    handler: Some(handler),
                    ..GameUiState::default()
                },
            ),
            (
                true,
                false,
                GameUiState {
                    ui_enabled: true,
                    ..GameUiState::default()
                },
            ),
            (
                true,
                true,
                GameUiState {
                    ui_enabled: true,
                    handler: Some(handler),
                    ..GameUiState::default()
                },
            ),
        ] {
            let out = interpret(
                &seq,
                &addr,
                &pe,
                c,
                enabled,
                if has_handler { Some(handler) } else { None },
            );
            let want = match handler_stack::slot3_gate(&state) {
                DispatchOutcome::Disabled => Outcome::Ret(gate::DISABLED_RET),
                DispatchOutcome::NoHandler => Outcome::Ret(gate::NO_HANDLER_RET),
                DispatchOutcome::Forwarded { handler: h } => {
                    assert_eq!(h, handler);
                    Outcome::Forward
                }
            };
            assert_eq!(
                out, want,
                "门块四状态等价 code={c:#x} enabled={enabled} handler={has_handler}"
            );
        }
    }
    assert!(checked >= 8, "门块码被探到 {checked} 个");
}

// ─────────────────────────
// §6 30 体 own-body ↔ 探针六件 ↔ PASS 行 ↔ Game.dll 字节（V7）
// ─────────────────────────

/// 含 `a` 与 `b` 的首条 `[PASS]` 行。
fn pass_line_with(lines: &[String], a: &str, b: &str) -> String {
    lines
        .iter()
        .find(|l| l.starts_with("[PASS] ") && l.contains(a) && l.contains(b))
        .cloned()
        .unwrap_or_else(|| panic!("摘要缺 PASS 钉：{a} ∧ {b}"))
}

/// 一段 own-body 的二进制侧核对：体字节 sha256／int3 尾垫／体内 E8 站字节与
/// rel32 靶／ret 站首字节（`C3` 或 `C2 imm16`）。
fn check_body(
    tva: u32,
    text: &[u8],
    host: u32,
    end: u32,
    sha: &str,
    pad: u8,
    rets: &[u32],
    calls: &[(u32, u32)],
    what: &str,
) {
    let off = (host - tva) as usize;
    let body = &text[off..off + (end - host) as usize];
    assert_eq!(hex(&sha256(body)), sha, "{what} 体字节 sha256");
    for (i, &b) in text[off + body.len()..off + body.len() + usize::from(pad)]
        .iter()
        .enumerate()
    {
        assert_eq!(b, 0xcc, "{what} 尾垫 int3 #{i}");
    }
    for &(site, target) in calls {
        assert!(
            site >= host && site < end,
            "{what} E8 站 {site:#x} 须在体内"
        );
        let s = (site - tva) as usize;
        assert_eq!(text[s], 0xe8, "{what} E8 字节 @{site:#x}");
        let rel = i32::from_le_bytes([text[s + 1], text[s + 2], text[s + 3], text[s + 4]]);
        assert_eq!(
            (i64::from(site) + 5 + i64::from(rel)) as u32,
            target,
            "{what} E8 rel32 靶 @{site:#x}"
        );
    }
    for &site in rets {
        assert!(
            site >= host && site < end,
            "{what} ret 站 {site:#x} 须在体内"
        );
        let s = (site - tva) as usize;
        assert!(
            matches!(text[s], 0xc3 | 0xc2),
            "{what} ret 字节 @{site:#x}＝{:02x}",
            text[s]
        );
    }
}

#[test]
fn host_bodies_match_probe_and_binary() {
    let pe = need_dll!(image());
    let (tva, tb) = text_span(&pe);
    let (e8, e9) = host_census(&tb, tva);
    let sw = text(PROBE_W);
    let w = lines_of("summaries/e246w-armhosts.txt");
    let x = lines_of("summaries/e246x-hotkeychain.txt");
    assert_eq!(HOST_BODIES.len(), 30);
    let mut sum = 0u32;
    for b in HOST_BODIES.iter() {
        let id = u32::from(b.id);
        let a = &ARMS[id as usize];
        let name = format!("B_{id:02}");
        let sec = section(&sw, &format!("# --- id{id} 臂宿主 {:#x} ---", a.host));
        // 探针源六件（模型来源）。
        assert_eq!(walk_range(sec), (a.host, a.end), "id{id} extent");
        assert_eq!(
            parse_seq(sec, &name).len(),
            usize::from(a.insns),
            "id{id} SEQ 条数"
        );
        assert_eq!(seg_sha(sec), a.body_sha256, "id{id} 体 sha256");
        assert_eq!(
            u32::from(pad_cc(sec)),
            u32::from(a.tail_pad_cc),
            "id{id} 尾垫"
        );
        assert_eq!(
            parse_pair_list(sec, &format!("{name}_E8")),
            b.calls,
            "id{id} E8 census"
        );
        assert_eq!(
            parse_addrs(sec, &format!("{name}_RETS")),
            b.ret_sites,
            "id{id} ret 站表"
        );
        let e8c: Vec<u32> = b.direct_callers.iter().map(|&(s, _, _)| s).collect();
        assert_eq!(
            parse_addrs(sec, &format!("{name}_E8C")),
            e8c,
            "id{id} 进入通道 E8 census"
        );
        assert_eq!(
            parse_addrs(sec, &format!("{name}_E9C")),
            vec![a.jmp_site()],
            "id{id} 进入通道 E9 census＝自身臂站"
        );
        // PASS 行 ↔ 登记（extent／条数／ret 站数／E8 站数）。
        let l = pass_line(&w, &format!("S2 id{id} {:#x} own-body extent", a.host));
        assert!(
            l.contains(&format!(
                "[{:#x},{:#x}) 0x{:X}/{} 条",
                a.host,
                a.end,
                a.size(),
                a.insns
            )),
            "{l}"
        );
        assert!(pass_line(&w, &format!("S2 id{id} ret 站表恒等"))
            .contains(&format!("（{} 站）", b.ret_sites.len())));
        assert!(pass_line(&w, &format!("S2 id{id} E8 census 恒等"))
            .contains(&format!("（{} 站）", b.calls.len())));
        // Game.dll 字节。
        check_body(
            tva,
            &tb,
            a.host,
            a.end,
            a.body_sha256,
            a.tail_pad_cc,
            b.ret_sites,
            b.calls,
            &format!("id{id}"),
        );
        assert_eq!(
            e8.get(&a.host).cloned().unwrap_or_default(),
            e8c,
            "id{id} 全 .tb E8 进入通道 census"
        );
        assert_eq!(e9[&a.host], vec![a.jmp_site()], "id{id} 全 .tb E9 census");
        // 直调方宿主 containment（批 x S2 直调包装对）。
        for &(site, host, host_end) in b.direct_callers {
            assert!(
                host <= site && site < host_end,
                "id{id} 直调站宿主 containment"
            );
            assert_ne!(host, a.host, "直调方＝另一体");
            let ext = pass_line(&x, &format!("S2 id{id} 直调方 "));
            assert!(
                ext.contains(&format!(" own-body extent [0x{:x},0x{:x})", host, host_end)),
                "{ext}"
            );
            let join = pass_line_with(
                &x,
                &format!("S2 id{id} 直调方 "),
                &format!("唯一 call＝0x{site:x}→0x{:x}", a.host),
            );
            assert!(join.contains("直调包装"), "{join}");
        }
        assert_eq!(vt3_dispatch::host_body(id), Some(b));
        sum += u32::from(a.insns);
    }
    assert_eq!(sum, 911, "30 体合计 911 条（批 w 事实②）");
    // 28/30 纯跳表派发；直调方恰 id10／id11 各 1。
    assert_eq!(vt3_dispatch::pure_jump_table_arms().len(), 28);
    assert_eq!(vt3_dispatch::arms_with_direct_callers(), vec![10, 11]);
    assert_eq!(
        HOST_BODIES[9].direct_callers,
        &[(0x6f35_00c9, 0x6f35_0070, 0x6f35_00dd)][..]
    );
    assert_eq!(
        HOST_BODIES[10].direct_callers,
        &[(0x6f34_e5a9, 0x6f34_e550, 0x6f34_e5bd)][..]
    );
    assert!(vt3_dispatch::host_body(0).is_none());
    assert!(vt3_dispatch::host_body(28).is_none());
    assert!(vt3_dispatch::host_body(30).is_none());
    assert!(vt3_dispatch::host_body(33).is_none());
}

// ─────────────────────────
// §7 特支/域臂四体 ↔ 探针 ↔ PASS 行 ↔ Game.dll 字节（V8）
// ─────────────────────────

#[test]
fn special_hosts_match_probe_and_binary() {
    let pe = need_dll!(image());
    let (tva, tb) = text_span(&pe);
    let (e8, e9) = host_census(&tb, tva);
    let sw = text(PROBE_W);
    let w = lines_of("summaries/e246w-armhosts.txt");
    let y = lines_of("summaries/e246y-frontline2.txt");
    assert_eq!(SPECIAL_HOSTS.len(), 4);
    let mut sum = 0u32;
    for s in SPECIAL_HOSTS.iter() {
        let kind = if matches!(s.code, code::HUB | code::KEY_DISPATCH) {
            "特支"
        } else {
            "域臂"
        };
        let name = format!("C_{:x}", s.code);
        let sec = section(
            &sw,
            &format!("# --- {kind}0x{:x} 臂宿主 {:#x} ---", s.code, s.host),
        );
        assert_eq!(walk_range(sec), (s.host, s.end), "{name} extent");
        assert_eq!(
            parse_seq(sec, &name).len(),
            usize::from(s.insns),
            "{name} SEQ 条数"
        );
        assert_eq!(seg_sha(sec), s.body_sha256, "{name} 体 sha256");
        assert_eq!(
            u32::from(pad_cc(sec)),
            u32::from(s.tail_pad_cc),
            "{name} 尾垫"
        );
        assert_eq!(
            parse_pair_list(sec, &format!("{name}_E8")),
            s.calls,
            "{name} E8 census"
        );
        assert_eq!(
            parse_addrs(sec, &format!("{name}_RETS")),
            s.ret_sites,
            "{name} ret 站表"
        );
        let l = pass_line(
            &w,
            &format!("S3 {kind}0x{:x} {:#x} own-body extent", s.code, s.host),
        );
        assert!(
            l.contains(&format!(
                "[{:#x},{:#x}) 0x{:X}/{} 条",
                s.host,
                s.end,
                s.size(),
                s.insns
            )),
            "{l}"
        );
        check_body(
            tva,
            &tb,
            s.host,
            s.end,
            s.body_sha256,
            s.tail_pad_cc,
            s.ret_sites,
            s.calls,
            &name,
        );
        // 分发体域臂段尾跳站：E9 rel32→宿主；全 .tb E9 census 含该站。
        let js = (s.jmp_site - tva) as usize;
        assert_eq!(tb[js], 0xe9, "{name} 尾跳站字节 @{:#x}", s.jmp_site);
        let rel = i32::from_le_bytes([tb[js + 1], tb[js + 2], tb[js + 3], tb[js + 4]]);
        assert_eq!(
            (i64::from(s.jmp_site) + 5 + i64::from(rel)) as u32,
            s.host,
            "{name} 尾跳靶"
        );
        assert!(
            e9[&s.host].contains(&s.jmp_site),
            "{name} 全 .tb E9 census 含分发体尾跳站"
        );
        assert_eq!(vt3_dispatch::special_host(s.code), Some(s));
        assert_eq!(
            vt3_dispatch::tail_target(vt3_dispatch::route(s.code)),
            Some(s.host)
        );
        sum += u32::from(s.insns);
    }
    assert_eq!(sum, 741, "四体合计 741 条（批 w 事实④）");
    // 定点读数（批 w 事实④／EC7）。
    let f = |i: usize| {
        (
            SPECIAL_HOSTS[i].host,
            SPECIAL_HOSTS[i].size(),
            u32::from(SPECIAL_HOSTS[i].insns),
            SPECIAL_HOSTS[i].ret_sites.len(),
            SPECIAL_HOSTS[i].calls.len(),
            u32::from(SPECIAL_HOSTS[i].tail_pad_cc),
        )
    };
    assert_eq!(f(0), (0x6f35_1d50, 0x16f, 113, 2, 17, 1));
    assert_eq!(f(1), (0x6f35_20f0, 0x65d, 462, 18, 53, 0));
    assert_eq!(f(2), (0x6f35_2790, 0x6d, 43, 2, 2, 3));
    assert_eq!(f(3), (0x6f35_12d0, 0x1ad, 123, 4, 14, 0));
    // 批 y S1：0x6f352790 进入通道＝E8 恰 0＋E9 恰 1 站 0x6f351be7。
    assert_eq!(SPECIAL_HOSTS[2].jmp_site, 0x6f35_1be7);
    assert_eq!(e9[&0x6f35_2790], vec![0x6f35_1be7]);
    assert!(e8.get(&0x6f35_2790).is_none(), "0x6f352790 E8 恰 0");
    let l = pass_line(&y, "E9 恰 1 站 0x6f351be7");
    assert!(l.contains("E8 恰 0") && l.contains("0x40060066"), "{l}");
    // 批 w 勘正候选③／④注记面：两 e0333g 站宿主与 e0210d18 四站在本体机读。
    assert!(vt3_dispatch::host_body(4)
        .unwrap()
        .calls
        .contains(&(0x6f35_3543, 0x6f35_4240)));
    assert!(vt3_dispatch::host_body(5)
        .unwrap()
        .calls
        .contains(&(0x6f35_335c, 0x6f35_4240)));
    for site in [0x6f35_1368u32, 0x6f35_13b5, 0x6f35_140c, 0x6f35_144f] {
        assert!(SPECIAL_HOSTS[3].calls.iter().any(|&(s, _)| s == site));
    }
    assert!(vt3_dispatch::special_host(0x4006_0065).is_none());
    assert!(vt3_dispatch::special_host(0x4004_0064).is_none());
}

// ─────────────────────────
// §8 已闭三臂（id0／id28／id30）↔ cine_state 单源 ↔ Game.dll（V9）
// ─────────────────────────

#[test]
fn closed_arms_join_cine_state_and_binary() {
    let pe = need_dll!(image());
    let (tva, tb) = text_span(&pe);
    let sw = text(PROBE_W);
    let sv = text(PROBE_V);
    let w = lines_of("summaries/e246w-armhosts.txt");
    let v = lines_of("summaries/e246v-runaway.txt");

    // id0：FUN_6f351690 真体界（批 w 勘正候选①）。
    let a0 = &ARMS[0];
    assert_eq!(
        (a0.host, a0.end),
        (cine::ID0_ARM_HOST, cine::ID0_ARM_HOST_END)
    );
    assert_eq!(
        (a0.size(), u32::from(a0.insns), u32::from(a0.tail_pad_cc)),
        (0x2e4, 215, 12)
    );
    assert_eq!(a0.body_sha256, ID0_HOST_SHA256);
    assert_eq!(parse_seq(&sw, "F690_SEQ").len(), 215);
    assert_eq!(ID0_HOST_CALLS.to_vec(), parse_pair_list(&sw, "F690_E8"));
    check_body(
        tva,
        &tb,
        a0.host,
        a0.end,
        a0.body_sha256,
        a0.tail_pad_cc,
        &[],
        &ID0_HOST_CALLS,
        "id0",
    );
    let sites = |t: u32| -> Vec<u32> {
        ID0_HOST_CALLS
            .iter()
            .filter(|&&(_, x)| x == t)
            .map(|&(s, _)| s)
            .collect()
    };
    assert_eq!(
        sites(0x6f1c_3330),
        vec![0x6f35_1806, 0x6f35_18ac, 0x6f35_190b, 0x6f35_1928],
        "call 0x6f1c3330 恰 4 站（e0256 join）"
    );
    assert!(ID0_HOST_CALLS.contains(&(0x6f35_18d1, 0x6f39_2060)));
    let l = pass_line(&w, "call 0x6f1c3330 恰 4 站");
    let set = l.split('{').nth(1).unwrap().split('}').next().unwrap();
    assert_eq!(expand_short(set), sites(0x6f1c_3330), "{l}");
    assert!(pass_line(&w, "call 0x6f392060 站 0x6f3518d1").contains("0x6f3518d1"));
    // 真体零 [+0x180] 访问（三站在 id30 桩＝批 w 勘正②，R492 已消费）。
    assert!(!parse_seq(&sw, "F690_SEQ")
        .iter()
        .any(|(_, o)| o.contains("+ 0x180]")));
    // 合并读数分解恒等：0x32A＝0x2E4＋12cc 垫＋0x3A。
    let a30 = &ARMS[30];
    assert_eq!((a0.end - a0.host) + 12 + (a30.end - a30.host), 0x32a);
    assert_eq!(a0.end + 12, a30.host, "12cc 垫后＝id30 桩");

    // id30：处理桩（R492 `cine_state::targets` 单源）。
    assert_eq!(
        (a30.arm, a30.jmp_site(), a30.host, a30.end),
        (
            cine::ID30_ARM,
            cine::ID30_ARM_JMP_SITE,
            cine::ID30_STUB,
            cine::ID30_STUB_END
        )
    );
    assert_eq!(
        (a30.size(), u32::from(a30.insns), u32::from(a30.tail_pad_cc)),
        (0x3a, 16, 6)
    );
    assert_eq!(a30.body_sha256, ID30_STUB_SHA256);
    assert_eq!(parse_seq(&sw, "STUB_SEQ").len(), 16);
    check_body(
        tva,
        &tb,
        a30.host,
        a30.end,
        a30.body_sha256,
        a30.tail_pad_cc,
        &[cine::ID30_STUB_RET_SITE],
        &[],
        "id30",
    );
    assert!(pass_line(&w, "桩尾 ret 4@0x6f3519b7").contains("垫 6cc"));
    assert_eq!(a30.end + 6, targets::DISPATCHER, "6cc 垫后＝分发体");

    // id28：P3 处理块（批 v S2）。
    let a28 = &ARMS[28];
    assert_eq!(
        (a28.arm, a28.jmp_site(), a28.host, a28.end),
        (0x6f35_19ef, 0x6f35_19f3, targets::P3_BLOCK, targets::P3_END)
    );
    assert_eq!(
        (a28.size(), u32::from(a28.insns), u32::from(a28.tail_pad_cc)),
        (0xd2, 49, 14)
    );
    assert_eq!(a28.body_sha256, targets::P3_SHA256);
    assert_eq!(parse_seq(&sv, "DISP_6f3519c0_P3").len(), 49);
    check_body(
        tva,
        &tb,
        a28.host,
        a28.end,
        a28.body_sha256,
        a28.tail_pad_cc,
        &[],
        &[],
        "id28",
    );
    assert!(pass_line(&v, "P3 尾垫 14cc").contains(&format!(
        "[{:#x},{:#x})",
        a28.end,
        a28.end + 14
    )));
    assert_eq!(
        a28.end + 14,
        SPECIAL_HOSTS[0].host,
        "14cc 垫后＝0x40040065 宿主"
    );
}

// ─────────────────────────
// §9 汇总恒等（V10）
// ─────────────────────────

#[test]
fn table_totals_match_probe_counts() {
    let sw = text(PROBE_W);
    let w = lines_of("summaries/e246w-armhosts.txt");
    let doc = std::fs::read_to_string(DOC).expect("e0246.md 可读");
    // 30 体 SEQ 合计＝登记条数合计＝911。
    let seq30: usize = HOST_BODIES
        .iter()
        .map(|b| parse_seq(&sw, &format!("B_{:02}", b.id)).len())
        .sum();
    let reg30: u32 = HOST_BODIES
        .iter()
        .map(|b| u32::from(ARMS[usize::from(b.id)].insns))
        .sum();
    assert_eq!((seq30, reg30), (911, 911));
    // 四体 SEQ 合计＝登记条数合计＝741（113＋462＋43＋123）。
    let seq4: usize = SPECIAL_HOSTS
        .iter()
        .map(|s| parse_seq(&sw, &format!("C_{:x}", s.code)).len())
        .sum();
    let reg4: Vec<usize> = SPECIAL_HOSTS.iter().map(|s| usize::from(s.insns)).collect();
    assert_eq!((seq4, reg4.clone()), (741, vec![113, 462, 43, 123]));
    assert_eq!(reg4.into_iter().sum::<usize>(), 741);
    // 30 体 E8 census 合计 102 站；id0 30 站；四体 86 站。
    assert_eq!(
        HOST_BODIES.iter().map(|b| b.calls.len()).sum::<usize>(),
        102
    );
    assert_eq!(ID0_HOST_CALLS.len(), 30);
    assert_eq!(
        SPECIAL_HOSTS.iter().map(|s| s.calls.len()).sum::<usize>(),
        86
    );
    // SEQ 五段 215+16+911+741+71=1954（批 w 验收行）。
    let five = parse_seq(&sw, "F690_SEQ").len()
        + parse_seq(&sw, "STUB_SEQ").len()
        + seq30
        + seq4
        + parse_seq(&sw, "F3_SEQ").len();
    assert_eq!(five, 1954);
    assert!(
        doc.contains("SEQ 五段 215+16+911+741+71=1954"),
        "详情档五段恒等行"
    );
    // PASS 计数 282 与摘要内嵌 digest。
    assert_eq!(w.iter().filter(|l| l.starts_with("[PASS] ")).count(), 282);
    assert!(doc.contains("282/282 PASS"));
    assert!(doc.contains("28/30 体 E8 直调恰 0＝纯跳表派发面"));
    assert!(doc.contains("四体合计 741 条全元组对拍"));
    assert!(doc.contains("30 体合计 911 条全元组对拍"));
    let raw = read("summaries/e246w-armhosts.txt");
    let digest_line = b"\n\nsummary sha256: ";
    let at = raw
        .windows(digest_line.len())
        .rposition(|win| win == digest_line)
        .expect("摘要尾 digest 行");
    assert_eq!(
        hex(&sha256(&raw[..at])),
        "ea758430f2187905f57b1801601ed14075da32564743609ae7d2760d984602a2",
        "摘要 summary digest（探针内嵌）"
    );
    assert!(doc.contains("ea758430f2187905f57b1801601ed14075da32564743609ae7d2760d984602a2"));
}

// ─────────────────────────
// §10 跨表 join（V11）：既有产品面 ↔ 本登记表
// ─────────────────────────

#[test]
fn cross_table_joins_with_existing_models() {
    let w = lines_of("summaries/e246w-armhosts.txt");
    // E-0231／`cmd_observer` 头注：跳表 case 3/0xc/5/4 四臂调分发体 FUN_6f354240。
    assert_eq!(
        vt3_dispatch::arms_calling(FN_DISPATCH_BODY),
        vec![3, 4, 5, 12]
    );
    assert_eq!(
        (ARMS[3].host, ARMS[12].host, ARMS[5].host, ARMS[4].host),
        (0x6f35_3180, 0x6f35_31b0, 0x6f35_3330, 0x6f35_3530)
    );
    for (id, site, tgt) in [
        (3u8, 0x6f35_3193u32, 0x6f35_4240u32),
        (4, 0x6f35_3543, 0x6f35_4240),
        (5, 0x6f35_335c, 0x6f35_4240),
        (12, 0x6f35_31e1, 0x6f35_4240),
    ] {
        let l = pass_line(&w, &format!("S2 id{id} join：e0333g"));
        assert!(l.contains(&format!("站 {site:#x}→{tgt:#x}")), "{l}");
        assert!(vt3_dispatch::host_body(u32::from(id))
            .unwrap()
            .calls
            .contains(&(site, tgt)));
    }
    assert!(vt3_dispatch::arms_calling(0x6f35_4240)
        .iter()
        .all(|&i| i != 28));

    // E-0213 `camstate::pause_hosts::HUB`＝0x40040065 宿主；其伪码直调全集 ⊆ 体 E8 census 靶。
    let hub = &SPECIAL_HOSTS[0];
    assert_eq!((HUB.va, hub.code), (hub.host, code::HUB));
    assert_eq!(targets::SPECIAL_HUB_HOST, HUB.va);
    for &c in HUB.calls {
        assert!(
            hub.calls.iter().any(|&(_, t)| t == c),
            "HUB.calls {c:#x} 不在体 E8 census 靶集"
        );
    }
    assert_eq!(
        vt3_dispatch::tail_target(vt3_dispatch::route(code::HUB)),
        Some(HUB.va)
    );
    assert_eq!(vt3_dispatch::special_host(code::HUB), Some(hub));

    // E-0335 `handler_stack::CGAMEUI_KEY_DISPATCH_ARM`＝0x40060064 宿主。
    assert_eq!(CGAMEUI_KEY_DISPATCH_ARM, SPECIAL_HOSTS[1].host);
    assert_eq!(targets::SPECIAL_KEY_HOST, CGAMEUI_KEY_DISPATCH_ARM);
    assert_eq!(
        vt3_dispatch::tail_target(vt3_dispatch::route(code::KEY_DISPATCH)),
        Some(CGAMEUI_KEY_DISPATCH_ARM)
    );

    // E-0279 `audio::strings` InGameChatWhat 站∈id1 体内 E8 census。
    let st = STATIC_STATIONS
        .iter()
        .find(|s| s.label == "InGameChatWhat")
        .expect("audio 静态站 InGameChatWhat");
    assert_eq!((st.site, st.host), (0x6f35_164b, ARMS[1].host));
    assert_eq!(
        vt3_dispatch::host_body(1)
            .unwrap()
            .calls
            .iter()
            .find(|&&(s, _)| s == st.site),
        Some(&(0x6f35_164b, 0x6f33_bc20))
    );
    assert!(pass_line(&w, "S2 id1 join：e0335 聊天 handler join").contains("E8 含 0x6f1c3330"));
    assert!(vt3_dispatch::host_body(1)
        .unwrap()
        .calls
        .iter()
        .any(|&(_, t)| t == 0x6f1c_3330));

    // 查表 accessor 全表回读。
    for a in ARMS.iter() {
        assert_eq!(vt3_dispatch::arm(u32::from(a.id)), Some(a));
        assert_eq!(vt3_dispatch::arm_of_host(a.host), Some(a));
    }
    for s in SPECIAL_HOSTS.iter() {
        assert_eq!(vt3_dispatch::special_host(s.code), Some(s));
    }
    assert!(vt3_dispatch::arms_calling(u32::MAX).is_empty());
    assert!(vt3_dispatch::arm_of_host(targets::DISPATCHER).is_none());
}

// ─────────────────────────
// §11 PASS 行 ↔ 登记锚（详情档／摘要行内地址对拍）
// ─────────────────────────

#[test]
fn pass_lines_carry_registry_anchors() {
    let w = lines_of("summaries/e246w-armhosts.txt");
    let v = lines_of("summaries/e246v-runaway.txt");
    let y = lines_of("summaries/e246y-frontline2.txt");
    assert!(pass_line(&v, "跳表 @0x6f351bec 33 项全值恒等")
        .contains(&format!("@{:#x} 33 项", targets::JUMP_TABLE)));
    assert!(pass_line(&v, "跳表＝33 臂起点集双射").contains("stride 9B"));
    assert!(
        pass_line(&w, "臂块 [0x6f3519ef,0x6f351b18) stride 9B").contains(&format!(
            "[{:#x},{:#x})",
            targets::ARM_BLOCK_FIRST,
            targets::DOMAIN_SEGMENT
        ))
    );
    assert!(pass_line(&w, "33 臂逐臂字节形+E9 靶全解").contains("33 靶全唯一"));
    assert!(pass_line(&w, "id0→0x6f351690").contains(&format!("{:#x}", ARMS[0].host)));
    assert!(pass_line(&w, "id28(0x1c)→0x6f351c70").contains(&format!("{:#x}", ARMS[28].host)));
    assert!(pass_line(&w, "id30(0x1e)→0x6f351980").contains(&format!("{:#x}", ARMS[30].host)));
    assert!(pass_line(&w, "E9→0x6f351980 恰 1 站").contains(&format!("{:#x}", ARMS[30].jmp_site())));
    assert!(pass_line(&w, "E8→0x6f351980 恰 0").contains("零直调进入"));
    assert!(pass_line(&w, "E9→0x6f351690 恰 1 站").contains(&format!("{:#x}", ARMS[0].jmp_site())));
    assert!(pass_line(&w, "真尾垫 12cc")
        .contains(&format!("[{:#x},{:#x})", ARMS[0].end, ARMS[30].host)));
    assert!(pass_line(&v, "分发体 P1 [0x6f3519c0,0x6f351bec) 0x22C/176 条").contains("0x22C/176"));
    assert!(pass_line(&v, "分发体直接 E8 callers 全零").contains("全零"));
    assert!(pass_line(&v, "tbl[28]（id 0x1c）").contains(&format!("{:#x}", ARMS[28].arm)));
    assert!(pass_line(&y, "E9 恰 1 站 0x6f351be7")
        .contains(&format!("{:#x}", SPECIAL_HOSTS[2].jmp_site)));
    // 30 体逐体 extent 行。
    for b in HOST_BODIES.iter() {
        let a = &ARMS[usize::from(b.id)];
        let l = pass_line(&w, &format!("S2 id{} {:#x} own-body extent", b.id, a.host));
        assert!(l.contains(&format!("[{:#x},{:#x})", a.host, a.end)), "{l}");
    }
    // 四体 extent 行。
    for s in SPECIAL_HOSTS.iter() {
        let kind = if matches!(s.code, code::HUB | code::KEY_DISPATCH) {
            "特支"
        } else {
            "域臂"
        };
        let l = pass_line(
            &w,
            &format!("S3 {kind}0x{:x} {:#x} own-body extent", s.code, s.host),
        );
        assert!(l.contains(&format!("[{:#x},{:#x})", s.host, s.end)), "{l}");
    }
    // 批 v 界检三档原文在档（「特支」两码落点＝转发门块，详消费注记）。
    let summary = v
        .iter()
        .find(|l| l.contains("cmp 界检 {0..0x20 跳表/0x10064·0x10065 特支/>0x10065 域臂}"))
        .expect("批 v 定谳行含界检三档原文");
    assert!(summary.contains("vt[3]"), "{summary}");
}
