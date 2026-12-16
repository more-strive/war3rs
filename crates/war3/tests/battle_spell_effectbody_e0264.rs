//! 技能效果体续批消费（E-0264 增补十三⑦ 地形高度采样器＋E-0310 增补三 Q3 `AEbl` 行；
//! DOTA-SPECEFF3-W 写码窗，2026-12-17；纯消费，零 REA job）。
//!
//! 权威面＝`docs/evidence/e0264.md` 增补十三⑦（extent／序言／两处幻术字节钉／截断与
//! 地形高查取调用站／零间接存储／`×(1/32f)` 机械对拍）与 `docs/evidence/e0310.md` 增补三
//! Q3 表 `AEbl` 行（消费注记四登记「计算合法落点」勘正候选）。
//!
//! 验收向量（摘要路径＋LF 归一 sha256 钉＝`e0264.md` 增补十七登记值，装载即核）：
//! - `render-tail-ev-20261216.txt` 306/306 PASS。
//!
//! 模型来源＝探针源 `evidence/parsers/probe_render_tail_ev.py` ⑦/⑩ 两节。**钉值机械引用／
//! 模型逐句转录**：⑦ 节各 `check` 的站址／读长／十六进制串／调用目标自探针源解析；幻术
//! 5 向量＋underflow 自 ⑩ 节源码解析；已登记 extent `[0x6f634b40,0x6f634bc7)` 内字节自
//! Game.dll 直读对合（语料缺席 skip-with-reason）。期望值绝不取自本实现。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use war3::pe::PeImage;
use war3::world_runtime::motion_cluster::flush_div32;
use war3::world_runtime::spell::effect::terrain_sample::{
    sample_index, terrain_height_sample, terrain_sample_plan, TerrainSampleStep, CALL_SITES,
    E8_CALLER_COUNT, EXTENT_END, EXTENT_INSNS, EXTENT_PAD_CC, FN_SOFT_F32_TO_I32, FN_SOFT_SUB,
    FN_TERRAIN_HEIGHT_LOOKUP, FN_TERRAIN_HEIGHT_SAMPLE, LOOKUP_PREP_SITE, LOOKUP_STACK_ARG,
    MGR_MAP_BOTTOM_OFF, MGR_MAP_LEFT_OFF, MGR_SINGLETON_PTR, SCALE_SITES, TERRAIN_SAMPLE_STEPS,
};
use war3::world_runtime::spell::effect::REPRESENTATIVE_SPELLS;

const TAIL_SUMMARY: &str = "evidence/summaries/render-tail-ev-20261216.txt";
const TAIL_SUMMARY_SHA256: &str =
    "ddf2c6f28e6096faef7568148f8d36f44f5b26813ba9170ceac4e4b4f074ef76";
const TAIL_PROBE: &str = "evidence/parsers/probe_render_tail_ev.py";
const STATIC_SUMMARY: &str = "evidence/summaries/e0310-us1-us2-us4-static.txt";
const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
/// 基准身份（docs/EVIDENCE.md 基准身份表）。
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sha_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn load_lf(rel: &str) -> String {
    let bytes = std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    String::from_utf8(lf).unwrap_or_else(|e| panic!("utf8 {rel}: {e}"))
}

/// 装载并核 LF 归一 sha256 钉值（＝详情档登记值）。
fn load_pinned(rel: &str, pin: &str) -> String {
    let text = load_lf(rel);
    assert_eq!(
        sha_hex(&common::sha256(text.as_bytes())),
        pin,
        "{rel} sha256(LF) ≠ 登记值"
    );
    text
}

fn unhex(s: &str) -> Vec<u8> {
    assert!(s.len() % 2 == 0, "奇数十六进制位：{s:?}");
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).expect("十六进制位"))
        .collect()
}

/// `head` 起至 `next`（不含）的节。
fn section<'a>(text: &'a str, head: &str, next: &str) -> &'a str {
    let start = text.find(head).unwrap_or_else(|| panic!("缺节头 {head:?}"));
    let rest = &text[start..];
    let end = rest
        .find(next)
        .unwrap_or_else(|| panic!("缺后节头 {next:?}"));
    &rest[..end]
}

/// 探针 `check('<name>', …)` 整条语句的机械解析。
#[derive(Debug)]
struct Check {
    /// 单引号串（首项＝检查名本身）。
    quoted: Vec<String>,
    /// `0x` 十六进制串（引号串外，按出现序）。
    hexes: Vec<u32>,
    /// 十进制整数（引号串与十六进制外，按出现序）。
    decs: Vec<u32>,
}

/// `check('<name>'` 起至括号配平的整条语句（detail 实参里的重复站址照录）。
fn check_stmt(block: &str, name: &str) -> Check {
    let head = format!("check('{name}'");
    let start = block
        .find(&head)
        .unwrap_or_else(|| panic!("缺 check {name}"));
    let rest = &block[start..];
    let mut depth = 0usize;
    let mut end = rest.len();
    for (i, c) in rest.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    end = i + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    assert!(depth == 0, "check {name} 括号未配平：{rest}");
    let text = &rest[..end];

    // 引号串抽取，并把其跨度掩成空格后再扫数字记号。
    let chars: Vec<char> = text.chars().collect();
    let mut quoted = Vec::new();
    let mut masked = String::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\'' {
            let mut j = i + 1;
            let mut cur = String::new();
            while j < chars.len() && chars[j] != '\'' {
                cur.push(chars[j]);
                j += 1;
            }
            assert!(j < chars.len(), "check {name} 引号未闭合");
            quoted.push(cur);
            masked.push(' ');
            i = j + 1;
        } else {
            masked.push(chars[i]);
            i += 1;
        }
    }
    let m: Vec<char> = masked.chars().collect();
    let mut hexes = Vec::new();
    let mut decs = Vec::new();
    let mut i = 0;
    while i < m.len() {
        if m[i] == '0' && i + 1 < m.len() && m[i + 1] == 'x' {
            let mut j = i + 2;
            let mut n = String::new();
            while j < m.len() && m[j].is_ascii_hexdigit() {
                n.push(m[j]);
                j += 1;
            }
            hexes.push(u32::from_str_radix(&n, 16).expect("十六进制"));
            i = j;
        } else if m[i].is_ascii_digit() {
            let mut j = i;
            let mut n = String::new();
            while j < m.len() && m[j].is_ascii_digit() {
                n.push(m[j]);
                j += 1;
            }
            decs.push(n.parse().expect("十进制"));
            i = j;
        } else {
            i += 1;
        }
    }
    Check {
        quoted,
        hexes,
        decs,
    }
}

/// 幻术站自字节解码的两常数：`lea r,[v−sub]`（disp32）与 `add v,add`（imm32）；同时核
/// 上下文操作码（`xor`／`sar 31`／`not`／`and`）。
fn idiom_consts(hex: &[u8]) -> (u32, u32) {
    let lea = hex
        .windows(3)
        .position(|w| w[0] == 0x8d && (w[1] == 0x88 || w[1] == 0x91))
        .unwrap_or_else(|| panic!("缺 lea：{}", sha_hex(hex)));
    let disp = u32::from_le_bytes(hex[lea + 2..lea + 6].try_into().expect("disp32"));
    assert_eq!(hex[lea + 6], 0x33, "xor r,r");
    let imm = if hex[lea + 8] == 0x05 {
        u32::from_le_bytes(hex[lea + 9..lea + 13].try_into().expect("imm32"))
    } else {
        assert_eq!(
            (&hex[lea + 8], &hex[lea + 9]),
            (&0x81, &0xc1),
            "缺 add：{}",
            sha_hex(hex)
        );
        u32::from_le_bytes(hex[lea + 10..lea + 14].try_into().expect("imm32"))
    };
    // sar r,0x1f／not r／and r,r。
    let ops = sha_hex(&hex[lea + 8..]);
    assert!(
        ops.contains("c1f91f") || ops.contains("c1fa1f"),
        "sar 31：{ops}"
    );
    assert!(ops.contains("f7d1") || ops.contains("f7d2"), "not：{ops}");
    assert!(ops.contains("23c8") || ops.contains("23d1"), "and：{ops}");
    (disp.wrapping_neg(), imm)
}

/// 幻术两站指令语义的独立位级转录：`lea`→`xor`→`add`→`sar 31`→`not`→`and`。
fn idiom_ref(v: u32, sub: u32, add: u32) -> u32 {
    let t = v.wrapping_sub(sub);
    let c = t ^ v;
    let sar = ((c as i32) >> 31) as u32;
    (!sar) & v.wrapping_add(add)
}

fn game_dll_or_skip() -> Option<Vec<u8>> {
    let path = Path::new(GAME_DLL);
    let Ok(bytes) = std::fs::read(path) else {
        eprintln!(
            "SKIP_ENV: {} 缺席，跳过 Game.dll 同址字节门",
            path.display()
        );
        return None;
    };
    assert_eq!(
        sha_hex(&common::sha256(&bytes)),
        GAME_DLL_SHA256,
        "Game.dll 基准身份"
    );
    Some(bytes)
}

// ═══════════════════════════════════════════════════════════════════════
// 1. 摘要钉：E-0264 增补十七登记（306/306）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn render_tail_summary_pin() {
    let text = load_pinned(TAIL_SUMMARY, TAIL_SUMMARY_SHA256);
    assert!(
        text.lines().any(|l| l.trim() == "PASS 306 / FAIL 0"),
        "缺 306/306 计数行"
    );
    assert!(text.lines().any(|l| l.trim() == "ALL CHECKS PASS"));
    assert!(
        text.lines().any(|l| l.contains(GAME_DLL_SHA256)),
        "摘要缺基准身份行"
    );
}

// ═══════════════════════════════════════════════════════════════════════
// 2. 探针 ⑦ 节钉值 ↔ 产品常量（探针源机械解析）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn probe_g_pins_match_product_consts() {
    let probe = load_lf(TAIL_PROBE);
    let g = section(&probe, "# ⑦ FUN_6f634b40", "# ⑧ FUN_6f570190");

    let c = check_stmt(g, "g_extent");
    assert_eq!(c.quoted[0], "g_extent");
    assert_eq!(c.hexes, [EXTENT_END], "extent 尾");
    let c = check_stmt(g, "g_count");
    assert_eq!(c.decs, [EXTENT_INSNS as u32], "指令数");
    let c = check_stmt(g, "g_size");
    assert_eq!(c.hexes, [FN_TERRAIN_HEIGHT_SAMPLE; 2]);
    assert_eq!(
        c.decs,
        [EXTENT_END - FN_TERRAIN_HEIGHT_SAMPLE],
        "extent 字节数"
    );
    let c = check_stmt(g, "g_pad");
    assert_eq!(c.decs, [EXTENT_PAD_CC as u32], "尾垫 cc 数");
    let c = check_stmt(g, "g_bare_ret");
    assert_eq!(c.hexes, [EXTENT_END - 1; 2], "ret 字节站＝extent 尾−1");
    assert_eq!(c.decs, [1, 1]);
    assert_eq!(c.quoted[1], "\\xc3", "bare ret＝c3");

    // 序言：`a1 <mgr 槽>` 与 `83 c0 6c`。
    let c = check_stmt(g, "g_prologue");
    assert_eq!(c.hexes, [FN_TERRAIN_HEIGHT_SAMPLE; 2]);
    assert_eq!(c.decs, [16, 16]);
    let prologue = unhex(&c.quoted[1]);
    assert_eq!(prologue.len(), 16);
    assert_eq!(prologue[4], 0xa1, "mov eax,[imm32]");
    assert_eq!(
        u32::from_le_bytes(prologue[5..9].try_into().expect("ptr32")),
        MGR_SINGLETON_PTR,
        "mgr 单例指针槽"
    );
    assert_eq!(
        &prologue[13..],
        &[0x83, 0xc0, MGR_MAP_LEFT_OFF as u8],
        "add eax,0x6c"
    );

    let c = check_stmt(g, "g_mgr_6c");
    assert_eq!(c.hexes, [0x6f634b4d; 2]);
    assert_eq!(c.decs, [3, 3]);
    assert_eq!(unhex(&c.quoted[1]), [0x83, 0xc0, MGR_MAP_LEFT_OFF as u8]);
    let c = check_stmt(g, "g_mgr_70");
    assert_eq!(c.hexes, [0x6f634b85; 2]);
    assert_eq!(unhex(&c.quoted[1]), [0x83, 0xc1, MGR_MAP_BOTTOM_OFF as u8]);

    // 两处幻术站：地址、读长、解码常数一致。
    let c = check_stmt(g, "g_idiom_x");
    assert_eq!(c.hexes, [SCALE_SITES[0]; 2]);
    assert_eq!(c.decs, [26, 26]);
    let (sub_x, add_x) = idiom_consts(&unhex(&c.quoted[1]));
    let c = check_stmt(g, "g_idiom_y");
    assert_eq!(c.hexes, [SCALE_SITES[1]; 2]);
    assert_eq!(c.decs, [30, 30]);
    let (sub_y, add_y) = idiom_consts(&unhex(&c.quoted[1]));
    assert_eq!((sub_x, add_x), (sub_y, add_y), "两站幻术同常数");

    // 截断两站与地形高查取站。
    let c = check_stmt(g, "g_f2i_calls");
    assert_eq!(
        c.hexes,
        [
            CALL_SITES[1],
            FN_SOFT_F32_TO_I32,
            CALL_SITES[3],
            FN_SOFT_F32_TO_I32,
            CALL_SITES[1],
            CALL_SITES[3]
        ]
    );
    let c = check_stmt(g, "g_height_call");
    assert_eq!(c.hexes, [LOOKUP_PREP_SITE; 2]);
    assert_eq!(c.decs, [11, 11]);
    let call = unhex(&c.quoted[1]);
    assert_eq!(call.len(), 11);
    assert_eq!(
        &call[..6],
        &[0x6a, LOOKUP_STACK_ARG as u8, 0x8b, 0xd0, 0x8b, 0xce],
        "push 0; mov edx,eax; mov ecx,esi"
    );
    assert_eq!(call[6], 0xe8);
    let rel = i32::from_le_bytes(call[7..11].try_into().expect("rel32"));
    assert_eq!(
        (CALL_SITES[4] as i64 + 5 + rel as i64) as u32,
        FN_TERRAIN_HEIGHT_LOOKUP,
        "call 地形高查取"
    );
    let c = check_stmt(g, "g_height_tgt");
    assert_eq!(
        c.hexes,
        [CALL_SITES[4], FN_TERRAIN_HEIGHT_LOOKUP, CALL_SITES[4]]
    );

    // 零间接存储：仅 [ebp-4] 两站。
    let c = check_stmt(g, "g_only_local_stores");
    assert_eq!(
        c.quoted[1..],
        ["dword ptr [ebp - 4], ecx", "dword ptr [ebp - 4], edx"]
    );

    // caller 谱：E8 恰 28；在库具名 caller 仅 worldrender 站 0x6f57026b
    // （`AEbl` 体 0x6f4abe80 不在已登记具名站内＝隶属注记级）。
    let c = check_stmt(g, "g_callers_28");
    assert_eq!(c.decs, [E8_CALLER_COUNT as u32]);
    let c = check_stmt(g, "g_caller_ours");
    assert_eq!(c.hexes, [0x6f57026b; 2]);
}

// ═══════════════════════════════════════════════════════════════════════
// 3. 幻术向量：探针 ⑩ 节源码解析 ↔ `flush_div32` 单源
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn idiom_vectors_from_probe_and_single_source() {
    let probe = load_lf(TAIL_PROBE);
    let g = section(&probe, "# ⑦ FUN_6f634b40", "# ⑧ FUN_6f570190");
    let (sub, add) = idiom_consts(&unhex(&check_stmt(g, "g_idiom_x").quoted[1]));

    let blk = section(&probe, "# ⑩ 机械对拍", "# ⑩ R116");
    // 已登记机械模型的常数＝指令解码常数。
    let model: String = blk
        .split_once("def _sanitize(x):")
        .expect("缺 _sanitize")
        .1
        .lines()
        .take(5)
        .collect::<Vec<_>>()
        .join("\n");
    let model = check_stmt(&format!("check('model', {})", model), "model");
    assert!(
        model.hexes.contains(&sub) && model.hexes.contains(&add),
        "_sanitize 常数 {:x?}",
        model.hexes
    );

    // 5 向量（源码元组逐对解析）。
    let list = blk
        .split_once("for _b, _exp in [")
        .expect("缺向量表")
        .1
        .split_once("]:")
        .expect("缺向量表尾")
        .0;
    let vectors: Vec<(u32, u32)> = list
        .split("),")
        .map(|t| {
            let c = check_stmt(&format!("check('v', [{}))", t), "v");
            (c.hexes[0], c.hexes[1])
        })
        .collect();
    assert_eq!(vectors.len(), 5, "E-0264 增补十三⑦ 机械对拍 5 向量");
    for (v, want) in vectors {
        assert_eq!(flush_div32(v), want, "幻术 {v:#010x} → {want:#010x}");
        assert_eq!(idiom_ref(v, sub, add), want, "指令语义独立转录 {v:#010x}");
    }
    // underflow 冲零。
    let c = check_stmt(blk, "idiom_underflow_zero");
    assert_eq!(c.hexes, [0x0080_0000; 2]);
    assert_eq!(c.decs, [0]);
    assert_eq!(flush_div32(0x0080_0000), 0);
    assert_eq!(idiom_ref(0x0080_0000, sub, add), 0);

    // 位型扫：单源 ≡ 指令语义独立转录（全指数域 × 正负 × 四尾数）。
    let mut checked = 0;
    for sign in [0u32, 0x8000_0000] {
        for exp in 0..=255u32 {
            for mant in [0u32, 1, 0x1234_56, 0x007f_ffff] {
                let v = sign | (exp << 23) | mant;
                assert_eq!(flush_div32(v), idiom_ref(v, sub, add), "{v:#010x}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 2048);
}

// ═══════════════════════════════════════════════════════════════════════
// 4. 盘上 Game.dll 已登记 extent 内字节 ↔ 探针钉与产品常量
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn game_dll_extent_matches_registered_pins() {
    let Some(bytes) = game_dll_or_skip() else {
        return;
    };
    let probe = load_lf(TAIL_PROBE);
    let g = section(&probe, "# ⑦ FUN_6f634b40", "# ⑧ FUN_6f570190");
    let pe = PeImage::parse(&bytes).expect("PeImage::parse");
    let rva = pe.va_to_rva(FN_TERRAIN_HEIGHT_SAMPLE).expect("va_to_rva");
    let len = (EXTENT_END - FN_TERRAIN_HEIGHT_SAMPLE) as usize;
    let body = pe.read(rva, len).expect("pe.read extent");
    assert_eq!(body.len(), len);
    assert_eq!(body[len - 1], 0xc3, "bare ret");
    let pad = pe
        .read(rva + len as u32, EXTENT_PAD_CC)
        .expect("pe.read pad");
    assert!(pad.iter().all(|&b| b == 0xcc), "尾垫 cc×9");

    // 探针字节钉 ≡ 盘上同址字节。
    for name in [
        "g_prologue",
        "g_mgr_6c",
        "g_mgr_70",
        "g_idiom_x",
        "g_idiom_y",
        "g_height_call",
    ] {
        let c = check_stmt(g, name);
        let va = c.hexes[0];
        let want = unhex(&c.quoted[1]);
        let off = (va - FN_TERRAIN_HEIGHT_SAMPLE) as usize;
        assert_eq!(&body[off..off + want.len()], &want[..], "{name} 盘上字节");
    }
    let c = check_stmt(g, "g_bare_ret");
    assert_eq!(body[(c.hexes[0] - FN_TERRAIN_HEIGHT_SAMPLE) as usize], 0xc3);

    // E8 调用站全集（extent 内 `e8` 字节）与五调用目标（地址序）。
    let sites: Vec<u32> = (0..body.len())
        .filter(|&i| body[i] == 0xe8)
        .map(|i| FN_TERRAIN_HEIGHT_SAMPLE + i as u32)
        .collect();
    assert_eq!(sites, CALL_SITES.to_vec(), "E8 调用站");
    let target_of = |site: u32| -> u32 {
        let off = (site - FN_TERRAIN_HEIGHT_SAMPLE) as usize + 1;
        let rel = i32::from_le_bytes(body[off..off + 4].try_into().expect("rel32"));
        (site as i64 + 5 + rel as i64) as u32
    };
    let targets: Vec<u32> = CALL_SITES.iter().map(|&s| target_of(s)).collect();
    assert_eq!(
        targets,
        [
            FN_SOFT_SUB,
            FN_SOFT_F32_TO_I32,
            FN_SOFT_SUB,
            FN_SOFT_F32_TO_I32,
            FN_TERRAIN_HEIGHT_LOOKUP
        ]
    );

    // 七站地址序（x 路三站 → y 路三站 → 查取）＝ [`TERRAIN_SAMPLE_STEPS`]。
    let mut stations: Vec<u32> = CALL_SITES.to_vec();
    stations.extend_from_slice(&SCALE_SITES);
    stations.sort_unstable();
    assert_eq!(
        stations,
        [0x6f634b56, 0x6f634b5b, 0x6f634b78, 0x6f634b8e, 0x6f634b93, 0x6f634bb1, 0x6f634bbc]
    );
    let kinds: Vec<TerrainSampleStep> = stations
        .iter()
        .enumerate()
        .map(|(i, &st)| {
            let y_path = i >= 3;
            if SCALE_SITES.contains(&st) {
                return if y_path {
                    TerrainSampleStep::ScaleY
                } else {
                    TerrainSampleStep::ScaleX
                };
            }
            match target_of(st) {
                FN_SOFT_SUB if y_path => TerrainSampleStep::SoftSubY,
                FN_SOFT_SUB => TerrainSampleStep::SoftSubX,
                FN_SOFT_F32_TO_I32 if y_path => TerrainSampleStep::TruncY,
                FN_SOFT_F32_TO_I32 => TerrainSampleStep::TruncX,
                FN_TERRAIN_HEIGHT_LOOKUP => TerrainSampleStep::Lookup,
                other => panic!("站 {other:#x} 非三被调体"),
            }
        })
        .collect();
    assert_eq!(kinds, TERRAIN_SAMPLE_STEPS.to_vec());
}

// ═══════════════════════════════════════════════════════════════════════
// 5. 场景（期望自登记语义手推；原点取 E-0250 增补 G Booty Bay 四角）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn sample_scenes_hand_derived() {
    // 原点 (0,0)：320/32=10、−64/32=−2；位型 10.0f/−2.0f。
    let p = terrain_sample_plan(0.0, 0.0, 320.0, -64.0);
    assert_eq!((p.int_x, p.int_y), (10, -2));
    assert_eq!(p.scaled_x_bits, 0x4120_0000);
    assert_eq!(p.scaled_y_bits, 0xc000_0000);
    // 格内向零截断（无 floor）：319.9f→9、31.9f→0。
    let p = terrain_sample_plan(0.0, 0.0, 319.9, 31.9);
    assert_eq!((p.int_x, p.int_y), (9, 0));
    // 地图外负向：−40/32=−1.25→−1（floor 会得 −2）；−1/32→−0.03125→0。
    let p = terrain_sample_plan(0.0, 0.0, -40.0, -1.0);
    assert_eq!((p.int_x, p.int_y), (-1, 0));
    // 与原点重合：软减得 0 → 位门冲零 → 0。
    let p = terrain_sample_plan(-12544.0, -6400.0, -12544.0, -6400.0);
    assert_eq!((p.rel_x_bits, p.rel_y_bits, p.int_x, p.int_y), (0, 0, 0, 0));
    // Booty Bay 左下角 (−12544,−6400) 为原点：24544/32=767、12256/32=383；
    // 24576/32=768、12288/32=384。
    assert_eq!(sample_index(-12544.0 + 24544.0, -12544.0), 767);
    assert_eq!(sample_index(-6400.0 + 12256.0, -6400.0), 383);
    assert_eq!(sample_index(12032.0, -12544.0), 768);
    assert_eq!(sample_index(5888.0, -6400.0), 384);
    // 下溢段（指数域 <6）冲零。
    assert_eq!(sample_index(2.0f32.powi(-122), 0.0), 0);
}

#[test]
fn sample_calls_lookup_with_int_pair_and_zero() {
    let mut seen = None;
    let h = terrain_height_sample(
        -12544.0,
        -6400.0,
        -12544.0 + 24544.0,
        -6400.0 + 12256.0,
        |ix, iy, arg| {
            seen = Some((ix, iy, arg));
            7.5
        },
    );
    assert_eq!(h, 7.5, "透传地形高查取返回值");
    assert_eq!(seen, Some((767, 383, LOOKUP_STACK_ARG as i32)));
}

// ═══════════════════════════════════════════════════════════════════════
// 6. `AEbl` 行隶属：E-0310 静态摘要原句（注记级）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn aebl_row_links_the_sampler_at_note_level() {
    let text = load_lf(STATIC_SUMMARY);
    let line = text
        .lines()
        .find(|l| l.contains("Q3.Rep.AEbl_CAbilityBlink"))
        .expect("缺 AEbl 行");
    assert!(line.contains("418=0x6f4abe80"), "AEbl vt+0x418 槽钉");
    assert!(
        line.contains("0x6f634b40"),
        "AEbl 行注记引 0x6f634b40（注记级：caller 清单未在库登记）"
    );
    let aebl = REPRESENTATIVE_SPELLS
        .iter()
        .find(|r| r.four_cc == "AEbl")
        .expect("代表表缺 AEbl");
    assert_eq!(aebl.dispatch_impl, 0x6f4a_be80);
    assert!(aebl.note.contains("0x6f634b40"));
}
