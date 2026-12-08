//! E-0336 增补（UANIM-EV6）消费验收（UANIM-W7 纯消费写码窗，2026-12-08；对局线——零 REA job、
//! 零 War3.exe 启动/attach、零运行期探针）。
//!
//! 权威面＝`docs/evidence/e0336.md`「增补（UANIM-EV6）」§(一)–(五)（落码契约 C-EV6-1..C-EV6-5）。
//! 验收输入/预期一律自两份确定性摘要机械解析（禁止手抄本实现输出）：
//! - `evidence/summaries/e0336e-uanim-ev6-static.txt`（18/18 断言，LF 归一 sha256 钉）；
//! - `evidence/summaries/e0336e-uanim-ev6-emu.txt`（10/10 断言，LF 归一 sha256 钉）。
//! 语料（`testdata/WarcraftIIIFrozenThrone`）缺席时字节门与真实 MPQ SLK 用例 skip-with-reason 早退。

#![allow(dead_code)]

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use war3::jass::slot_kind;
use war3::objdb::{EffectChain, StdBand, UnitObjDb};
use war3::pe::PeImage;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use war3::world_entities::EntityId;
use war3::world_runtime::unit_anim::creation_chain::{
    create_facing_6f1deef0, deg_to_rad_6f0527e0, normalize_facing_6f10c720, FacingState,
    HandleCandidate, HandleSlot, HandleTable6f2651d0, LgaRecordGate, CONST_DEG2RAD_VA,
    CONST_TWO_PI_VA, DEG2RAD_BITS, EVENT_HANDLE_DESTROY_0X80267, HANDLE_BASE, LGA_MAGIC,
    TWO_PI_BITS,
};
use war3::world_runtime::unit_anim::engine::{creation, SLOT_8C, SLOT_90};
use war3::world_runtime::unit_anim::init_slk::{UnitInitRecord, UnitInitTable, SLK_COLUMN_CHAINS};
use war3::world_runtime::unit_anim::media;
use war3::world_runtime::unit_anim::present::{AnimUnit, DirectBirthStandPending, UnitAnimHost};
use war3::world_runtime::unit_anim::switch::F280_BIT4_0X10;
use war3::world_runtime::unit_anim::{UnitAnim, UnitAnimGlobals, UnitMedia};
use war3::world_runtime::unit_attrs::UnitBirthStandPending;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const STATIC_SUMMARY: &str = "evidence/summaries/e0336e-uanim-ev6-static.txt";
const EMU_SUMMARY: &str = "evidence/summaries/e0336e-uanim-ev6-emu.txt";
/// EV6 静态摘要 LF 归一 sha256（49,562 B，e0336.md 增补 UANIM-EV6 登记值）。
const STATIC_SHA256_LF: &str = "50ff93f7808886a9923c940d5ce3d93d4b5b9bd9dd901843247148d59199ce6e";
/// EV6 真字节摘要 LF 归一 sha256（4,552 B，e0336.md 增补 UANIM-EV6 登记值）。
const EMU_SHA256_LF: &str = "90a3f6a1e9c492fdfeec76d113d035fbb2dacd8b1ce6af43be4d7e5c7432caa7";
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex_str(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex_str(&common::sha256(&lf))
}

static TEXTS: std::sync::OnceLock<BTreeMap<&'static str, String>> = std::sync::OnceLock::new();

fn read_summary(rel: &'static str) -> &'static str {
    &TEXTS.get_or_init(|| {
        [STATIC_SUMMARY, EMU_SUMMARY]
            .into_iter()
            .map(|r| {
                let bytes =
                    std::fs::read(repo_root().join(r)).unwrap_or_else(|e| panic!("read {r}: {e}"));
                let s = String::from_utf8(bytes).unwrap_or_else(|e| panic!("utf8 {r}: {e}"));
                (r, s.replace('\r', ""))
            })
            .collect()
    })[rel]
}

fn static_txt() -> &'static str {
    read_summary(STATIC_SUMMARY)
}

fn emu_txt() -> &'static str {
    read_summary(EMU_SUMMARY)
}

fn parse_hex_u32(tok: &str) -> u32 {
    let body = tok
        .trim()
        .trim_matches('\'')
        .strip_prefix("0x")
        .or_else(|| tok.trim().trim_matches('\'').strip_prefix("0X"))
        .unwrap_or(tok.trim().trim_matches('\''));
    u32::from_str_radix(body, 16).unwrap_or_else(|e| panic!("bad hex u32 `{tok}`: {e}"))
}

fn slot_h(v: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: v,
    }
}

fn slot_i(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn slot_r(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn slot_s(v: i32) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: v,
    }
}

fn e3_media() -> UnitMedia {
    // 严格复用 probe_e0336e_uanim_ev6_emu.py::sec_e3 的 7 条序列定义。
    let seqs = [
        ("birth", 0, 3300, true),
        ("death", 3300, 5900, true),
        ("decay flesh", 5900, 11000, true),
        ("dissipate", 11000, 13000, true),
        ("stand", 13000, 16000, false),
        ("walk", 16000, 21000, false),
        ("attack", 21000, 24000, true),
    ];
    UnitMedia {
        seqs: seqs
            .into_iter()
            .map(|(n, s, e, nl)| media::UnitSeqMeta::new(n, s, e, nl, 0.0))
            .collect(),
        global_durs: Vec::new(),
    }
}

/// 解析 Python 元组列表形的环状态：`[(0, 0, [0]), (0, 4, [4])]`。
fn parse_ring_tuples(s: &str) -> Vec<(u32, i32, Vec<usize>)> {
    let inner = s
        .trim()
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap_or_else(|| panic!("bad ring list: {s}"));
    if inner.trim().is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut rest = inner.trim();
    while !rest.is_empty() {
        let open = rest
            .find('(')
            .unwrap_or_else(|| panic!("missing '(' in {rest}"));
        let after_open = &rest[open + 1..];
        let close = after_open
            .find(')')
            .unwrap_or_else(|| panic!("missing ')' in {after_open}"));
        let body = &after_open[..close];
        let lb = body
            .find('[')
            .unwrap_or_else(|| panic!("missing '[' in {body}"));
        let rb = body
            .find(']')
            .unwrap_or_else(|| panic!("missing ']' in {body}"));
        let head_parts: Vec<&str> = body[..lb]
            .trim()
            .trim_end_matches(',')
            .split(',')
            .map(str::trim)
            .collect();
        assert_eq!(head_parts.len(), 2, "ring header parts: {body}");
        let flags: u32 = head_parts[0].parse().unwrap();
        let first_id: i32 = head_parts[1].parse().unwrap();
        let cand_body = body[lb + 1..rb].trim();
        let cands: Vec<usize> = if cand_body.is_empty() {
            Vec::new()
        } else {
            cand_body
                .split(',')
                .map(|c| c.trim().parse::<usize>().unwrap())
                .collect()
        };
        out.push((flags, first_id, cands));
        rest = after_open[close + 1..].trim_start_matches([',', ' ']);
    }
    out
}

/// 解析 `(0xfffe,[(0, 4, [4])])`。
fn parse_sw_and_ring(s: &str) -> (u16, Vec<(u32, i32, Vec<usize>)>) {
    let inner = s
        .trim()
        .strip_prefix('(')
        .and_then(|t| t.strip_suffix(')'))
        .unwrap_or_else(|| panic!("bad sw_ring: {s}"));
    let comma = inner
        .find(',')
        .unwrap_or_else(|| panic!("missing comma in {inner}"));
    let sw = parse_hex_u32(&inner[..comma]) as u16;
    let ring = parse_ring_tuples(&inner[comma + 1..]);
    (sw, ring)
}

/// 解析 `[(4, 0)]` 形的 `(seq_idx, arg3)` 列表。
fn parse_init_seq_pairs(s: &str) -> Vec<(usize, u32)> {
    let inner = s
        .trim()
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap_or_else(|| panic!("bad init_seq: {s}"));
    let mut out = Vec::new();
    let mut rest = inner.trim();
    while !rest.is_empty() {
        let open = rest.find('(').unwrap();
        let after = &rest[open + 1..];
        let close = after.find(')').unwrap();
        let parts: Vec<&str> = after[..close].split(',').map(str::trim).collect();
        assert_eq!(parts.len(), 2);
        out.push((parts[0].parse().unwrap(), parts[1].parse().unwrap()));
        rest = after[close + 1..].trim_start_matches([',', ' ']);
    }
    out
}

// ═══════════════════════════════════════════════════════════════════════
// 0. 摘要身份与断言计数三方交叉核
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn ev6_summary_identity_and_counts() {
    let s_raw = std::fs::read(repo_root().join(STATIC_SUMMARY)).expect("read static summary");
    let e_raw = std::fs::read(repo_root().join(EMU_SUMMARY)).expect("read emu summary");
    assert_eq!(
        sha256_lf(&s_raw),
        STATIC_SHA256_LF,
        "e0336e-uanim-ev6-static.txt LF 归一 sha256 失配"
    );
    assert_eq!(
        sha256_lf(&e_raw),
        EMU_SHA256_LF,
        "e0336e-uanim-ev6-emu.txt LF 归一 sha256 失配"
    );
    assert!(static_txt().contains(&format!("target: Game.dll sha256={GAME_DLL_SHA256}")));
    assert!(emu_txt().contains(&format!("target: Game.dll sha256={GAME_DLL_SHA256}")));

    let s_pass = static_txt()
        .lines()
        .filter(|l| l.starts_with("[PASS] "))
        .count();
    let e_pass = emu_txt()
        .lines()
        .filter(|l| l.starts_with("[PASS] "))
        .count();
    assert_eq!(s_pass, 18, "static 摘要 [PASS] 行计数");
    assert!(static_txt().lines().any(|l| l.trim() == "断言 18/18"));
    assert_eq!(e_pass, 10, "emu 摘要 [PASS] 行计数");
    assert!(emu_txt().lines().any(|l| l.trim() == "断言 10/10"));
}

// ═══════════════════════════════════════════════════════════════════════
// 1. C-EV6-1：ByName 接线、常量勘正（0x6f1defa0/0x6f1defd0）与门序前置
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn c_ev6_1_byname_registration_and_gate_order() {
    // 机械解析静态摘要面①四条 native 注册对。
    let mut reg_map: BTreeMap<String, u32> = BTreeMap::new();
    for line in static_txt().lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("native '") {
            let name_end = rest.find('\'').unwrap();
            let name = rest[..name_end].to_string();
            let pairs_pos = rest.find("reg_pairs=[(").unwrap();
            let first_pair = &rest[pairs_pos + "reg_pairs=[(".len()..];
            let close = first_pair.find(')').unwrap();
            let elems: Vec<&str> = first_pair[..close].split(',').map(str::trim).collect();
            assert_eq!(elems.len(), 2, "reg_pair format: {line}");
            let fn_va = parse_hex_u32(elems[1]);
            reg_map.insert(name, fn_va);
        }
    }
    assert_eq!(reg_map.len(), 4, "面①应解析出 4 条 CreateUnit* 注册对");
    assert_eq!(reg_map["CreateUnit"], creation::FN_CREATE_UNIT_ARM);
    assert_eq!(reg_map["CreateUnitAtLoc"], creation::FN_CREATE_UNIT_AT_LOC);
    assert_eq!(
        reg_map["CreateUnitAtLocByName"],
        creation::FN_CREATE_UNIT_AT_LOC_BY_NAME,
        "勘正 EV5 摘要 L594/607：0x6f1defa0 实为 CreateUnitAtLocByName"
    );
    assert_eq!(
        reg_map["CreateUnitByName"],
        creation::FN_CREATE_UNIT_BY_NAME,
        "勘正 EV5 摘要 L594/607：0x6f1defd0 实为 CreateUnitByName"
    );
    assert_ne!(
        creation::FN_CREATE_UNIT_AT_LOC_BY_NAME,
        creation::FN_CREATE_UNIT_BY_NAME
    );

    // 核对 F1-2 尾跳站址行。
    let f1_2 = static_txt()
        .lines()
        .find(|l| l.starts_with("[PASS] F1-2 "))
        .expect("F1-2 行");
    assert!(f1_2.contains(&format!("0x{:08x}", creation::BYNAME_TAIL_JUMP_AT_LOC)));
    assert!(f1_2.contains(&format!("0x{:08x}", creation::BYNAME_TAIL_JUMP_UNIT)));
    assert!(f1_2.contains(&format!("0x{:08x}", creation::FN_CREATE_UNIT_AT_LOC)));
    assert!(f1_2.contains(&format!("0x{:08x}", creation::FN_CREATE_UNIT_ARM)));

    // 运行期 TickExecCore 验证：ByName / AtLocByName 均接入同一 mark_creation_station(h)。
    let mut core = TickExecCore::new();
    core.set_literal_strings(&["footman".to_string(), "no_such_unit".to_string()]);
    core.typed_unit_name_register("footman", 0x6866_6f6f);
    let p0 = PLAYER_HANDLE_BASE;
    let loc = core
        .try_call("Location", &[slot_r(12.5), slot_r(-34.0)])
        .expect("Location")
        .value;

    // CreateUnitByName 正路径 → 登记 birth_stand_pending。
    let h1 = core
        .try_call(
            "CreateUnitByName",
            &[
                slot_h(p0),
                slot_s(0),
                slot_r(1.0),
                slot_r(2.0),
                slot_r(90.0),
            ],
        )
        .expect("CreateUnitByName")
        .value;
    assert_ne!(h1, 0);
    assert_eq!(
        core.unit_attrs().birth_stand_pending.get(&h1),
        Some(&UnitBirthStandPending::default()),
        "CreateUnitByName(0x6f1defd0) 成功应登记创建站"
    );
    core.unit_attrs_mut().take_birth_stand_pending();

    // CreateUnitAtLocByName 正路径 → 登记 birth_stand_pending。
    let h2 = core
        .try_call(
            "CreateUnitAtLocByName",
            &[slot_h(p0), slot_s(0), slot_h(loc), slot_r(45.0)],
        )
        .expect("CreateUnitAtLocByName")
        .value;
    assert_ne!(h2, 0);
    assert_ne!(h2, h1);
    assert_eq!(core.unit_position(h2), Some([12.5, -34.0]));
    assert_eq!(
        core.unit_attrs().birth_stand_pending.get(&h2),
        Some(&UnitBirthStandPending::default()),
        "CreateUnitAtLocByName(0x6f1defa0) 成功应登记创建站"
    );
    core.unit_attrs_mut().take_birth_stand_pending();

    // 门序验证：CreateUnitAtLocByName 的串→id 门先于 loc 门与 player 门。
    // 1) 非法串 id（越界触发 text_arg Err）＋非法 loc(0)：因先解串→id，返回 Err 而非被 loc 门提前吃成 Ok(0)。
    let err_before_loc = core.try_call(
        "CreateUnitAtLocByName",
        &[slot_h(0), slot_s(99), slot_h(0), slot_r(0.0)],
    );
    assert!(
        err_before_loc.is_err(),
        "AtLocByName 须在 loc 门之前执行串解析与 typed_unit_id 查表"
    );
    // 2) 未知单位名＋合法 loc / 非法 loc 均返 0 且零登记。
    for test_loc in [loc, 0] {
        let miss = core
            .try_call(
                "CreateUnitAtLocByName",
                &[slot_h(p0), slot_s(1), slot_h(test_loc), slot_r(0.0)],
            )
            .expect("AtLocByName unknown name")
            .value;
        assert_eq!(miss, 0, "FUN_6f1c2870 miss(-1) ⇒ 返 0");
    }
    // 3) 合法名＋非法 loc(0) ⇒ loc 门返 0，零登记。
    let bad_loc = core
        .try_call(
            "CreateUnitAtLocByName",
            &[slot_h(p0), slot_s(0), slot_h(0), slot_r(0.0)],
        )
        .expect("AtLocByName null loc")
        .value;
    assert_eq!(bad_loc, 0);
    // 4) 合法名＋合法 loc＋null 玩家(0) ⇒ player 门返 0，零登记。
    let bad_player_loc = core
        .try_call(
            "CreateUnitAtLocByName",
            &[slot_h(0), slot_s(0), slot_h(loc), slot_r(0.0)],
        )
        .expect("AtLocByName null player")
        .value;
    assert_eq!(bad_player_loc, 0);
    // 5) CreateUnitByName 未知名 / null 玩家 ⇒ 返 0，零登记。
    let bad_name = core
        .try_call(
            "CreateUnitByName",
            &[slot_h(p0), slot_s(1), slot_r(0.0), slot_r(0.0), slot_r(0.0)],
        )
        .expect("CreateUnitByName unknown name")
        .value;
    assert_eq!(bad_name, 0);
    let bad_player = core
        .try_call(
            "CreateUnitByName",
            &[slot_h(0), slot_s(0), slot_r(0.0), slot_r(0.0), slot_r(0.0)],
        )
        .expect("CreateUnitByName null player")
        .value;
    assert_eq!(bad_player, 0);
    assert!(
        core.unit_attrs().birth_stand_pending.is_empty(),
        "任一门拒路径零动画创建站登记"
    );
}

// ═══════════════════════════════════════════════════════════════════════
// 2. C-EV6-2：FUN_6f630f20 全 5 站补全与 RestoreUnit 无尾站分流
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn c_ev6_2_five_wrapper_sites_and_restore_no_trailing_stand() {
    // 机械解析静态摘要面②：FUN_6f630f20 恰 5 E8 站 + FUN_6f65a140 恰 31 E8 站。
    let w_line = static_txt()
        .lines()
        .find(|l| l.trim().starts_with("FUN_6f630f20: E8=["))
        .expect("FUN_6f630f20 E8 行");
    let lb = w_line.find('[').unwrap();
    let rb = w_line.find(']').unwrap();
    let parsed_sites: Vec<u32> = w_line[lb + 1..rb].split(',').map(parse_hex_u32).collect();
    let prod_sites: Vec<u32> = creation::WRAPPER_6F630F20_SITES
        .iter()
        .map(|(va, _, _)| *va)
        .collect();
    assert_eq!(
        prod_sites, parsed_sites,
        "FUN_6f630f20 全 5 站表须与静态摘要 F2-1 逐址一致"
    );

    let b_line = static_txt()
        .lines()
        .find(|l| l.trim().starts_with("FUN_6f65a140: E8 计 "))
        .expect("FUN_6f65a140 计数行");
    assert!(b_line.contains(&format!(
        "E8 计 {}, E9 计 0, dw 计 0",
        creation::SHARED_CREATE_BODY_SITE_COUNT
    )));

    // 扫描 31 站明细行：核对 [01] RestoreUnit 无 post_anim、且唯二异形后继为 [10]/[22]。
    let mut row_count = 0usize;
    let mut non_wrapper_post_anim: Vec<(u32, u32)> = Vec::new();
    for line in static_txt().lines() {
        let t = line.trim();
        if t.starts_with('[') && t.contains("] site=0x") && t.contains("post_anim=[") {
            row_count += 1;
            let site_s = t
                .split("site=")
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap();
            let host_s = t
                .split("host=FUN_")
                .nth(1)
                .unwrap()
                .split('[')
                .next()
                .unwrap();
            let site_va = parse_hex_u32(site_s);
            let host_va = parse_hex_u32(host_s);
            let has_post = !t.contains("post_anim=[]");
            if row_count == 1 {
                assert_eq!(site_va, creation::RESTORE_UNIT_DIRECT_SITE);
                assert_eq!(host_va, creation::FN_RESTORE_UNIT_BUILD);
                assert!(!has_post, "RestoreUnit([01]) 直调共享体无尾站");
            } else if has_post && host_va != creation::FN_CREATE_WRAPPER {
                non_wrapper_post_anim.push((site_va, host_va));
            }
        }
    }
    assert_eq!(row_count, creation::SHARED_CREATE_BODY_SITE_COUNT);
    let expected_variants: Vec<(u32, u32)> = creation::SHARED_CREATE_BODY_VARIANT_POST_ANIM_SITES
        .iter()
        .map(|(s, h, _)| (*s, *h))
        .collect();
    assert_eq!(non_wrapper_post_anim, expected_variants);

    // 运行期 TickExecCore 验证：CreateBlightedGoldmine / PlaceRandomUnit 均入创建站，
    // RestoreUnit 绝不入 birth_stand_pending（不复用 create_station）。
    let mut core = TickExecCore::new();
    core.set_literal_strings(&[
        "footman".to_string(),
        "mission".to_string(),
        "key".to_string(),
        "cache.w3v".to_string(),
    ]);
    core.typed_unit_name_register("footman", 0x6866_6f6f);
    let p0 = PLAYER_HANDLE_BASE;

    // 1) CreateBlightedGoldmine：成功登记，null 玩家零登记。
    let gm_null = core
        .try_call(
            "CreateBlightedGoldmine",
            &[slot_h(0), slot_r(10.0), slot_r(20.0), slot_r(270.0)],
        )
        .expect("CreateBlightedGoldmine null player")
        .value;
    assert_eq!(gm_null, 0);
    assert!(core.unit_attrs().birth_stand_pending.is_empty());

    let gm = core
        .try_call(
            "CreateBlightedGoldmine",
            &[slot_h(p0), slot_r(10.0), slot_r(20.0), slot_r(270.0)],
        )
        .expect("CreateBlightedGoldmine")
        .value;
    assert_ne!(gm, 0);
    assert!(
        core.unit_attrs().birth_stand_pending.contains_key(&gm),
        "CreateBlightedGoldmine 经 FUN_6f630f20 须登记创建站"
    );
    core.unit_attrs_mut().take_birth_stand_pending();

    // 2) PlaceRandomUnit：成功登记，空池/null 玩家零登记。
    let pool = core
        .try_call("CreateUnitPool", &[])
        .expect("CreateUnitPool")
        .value;
    let empty_pr = core
        .try_call(
            "PlaceRandomUnit",
            &[
                slot_h(pool),
                slot_h(p0),
                slot_r(0.0),
                slot_r(0.0),
                slot_r(0.0),
            ],
        )
        .expect("PlaceRandomUnit empty")
        .value;
    assert_eq!(empty_pr, 0);
    assert!(core.unit_attrs().birth_stand_pending.is_empty());

    core.try_call(
        "UnitPoolAddUnitType",
        &[slot_h(pool), slot_i(0x6866_6f6f), slot_r(1.0)],
    )
    .expect("UnitPoolAddUnitType");
    let pr = core
        .try_call(
            "PlaceRandomUnit",
            &[
                slot_h(pool),
                slot_h(p0),
                slot_r(3.0),
                slot_r(4.0),
                slot_r(90.0),
            ],
        )
        .expect("PlaceRandomUnit")
        .value;
    assert_ne!(pr, 0);
    assert!(
        core.unit_attrs().birth_stand_pending.contains_key(&pr),
        "PlaceRandomUnit 经 FUN_6f222910@0x6f2229ef → FUN_6f630f20 须登记创建站"
    );
    core.unit_attrs_mut().take_birth_stand_pending();

    // 3) RestoreUnit：成功建单位，但绝不进入 birth_stand_pending（不复用 create_station）。
    let gc = core
        .try_call("InitGameCache", &[slot_s(3)])
        .expect("InitGameCache")
        .value;
    core.try_call("StoreUnit", &[slot_h(gc), slot_s(1), slot_s(2), slot_h(pr)])
        .expect("StoreUnit");
    let restored = core
        .try_call(
            "RestoreUnit",
            &[
                slot_h(gc),
                slot_s(1),
                slot_s(2),
                slot_h(p0),
                slot_r(50.0),
                slot_r(60.0),
                slot_r(90.0),
            ],
        )
        .expect("RestoreUnit")
        .value;
    assert_ne!(restored, 0);
    assert!(
        !core
            .unit_attrs()
            .birth_stand_pending
            .contains_key(&restored),
        "RestoreUnit 直调 FUN_6f65a140 无尾站，不得进入 create_station 登记表"
    );

    // 呈现侧验证：RestoreUnit 走无尾站 DirectBirthStandPending，不发射 (SLOT_8C, 4, 0, 0)。
    let md = Rc::new(e3_media());
    let mut host = UnitAnimHost::new();
    host.mark_direct_birth_stand(restored, DirectBirthStandPending::default());
    host.sync(
        &[AnimUnit {
            entity: EntityId::new(1),
            handle: restored,
            media: Some(md),
        }],
        0,
    );
    let inst = host.get_mut(restored).expect("restored attached");
    assert!(inst.birth_stand_applied);
    let calls: Vec<(u32, u32, u32, u32)> = inst
        .anim
        .take_slot_calls()
        .into_iter()
        .map(|c| (c.slot, c.tag, c.flag, c.mode))
        .collect();
    assert_eq!(
        calls,
        vec![
            (SLOT_8C, 0, 0, 0),
            (SLOT_90, 4, 0, 0),
            (SLOT_8C, 0, 0x200, 1),
            (SLOT_90, 4, 0, 1),
        ],
        "RestoreUnit 仅 S8.1/S8.2 ＋ 出生→站立两站，无尾站 (SLOT_8C,4,0,0)"
    );
}

// ═══════════════════════════════════════════════════════════════════════
// 3. C-EV6-3：句柄注册深体 FUN_6f2651d0/6f2662e0/6f26c6a0（E1 四组对拍）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn c_ev6_3_handle_table_e1_vectors() {
    // 机械解析 E1 四组摘要读数。
    let gates_line = emu_txt()
        .lines()
        .find(|l| l.trim().starts_with("gates: "))
        .expect("E1 gates 行");
    let mut gates_exp = BTreeMap::new();
    for kv in gates_line
        .trim()
        .strip_prefix("gates: ")
        .unwrap()
        .split_whitespace()
    {
        let (k, v) = kv.split_once('=').unwrap();
        gates_exp.insert(k, parse_hex_u32(v));
    }

    let first_line = emu_txt()
        .lines()
        .find(|l| l.trim().starts_with("first: "))
        .expect("E1 first 行");
    let first_h = parse_hex_u32(
        first_line
            .split("h=")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap(),
    );
    let first_slot_s = first_line
        .split("slot=[")
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap();
    let first_slot_vals: Vec<u32> = first_slot_s.split(',').map(parse_hex_u32).collect();
    assert_eq!(first_slot_vals.len(), 3);
    let first_obj = first_slot_vals[1];

    let dup_line = emu_txt()
        .lines()
        .find(|l| l.trim().starts_with("dup(p2=1): "))
        .expect("E1 dup 行");
    let dup_h = parse_hex_u32(
        dup_line
            .split("h=")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap(),
    );
    let dup_ev_len: usize = dup_line
        .split("ev_len=")
        .nth(1)
        .unwrap()
        .trim()
        .parse()
        .unwrap();

    let reuse_line = emu_txt()
        .lines()
        .find(|l| l.trim().starts_with("reuse(p2=1): "))
        .expect("E1 reuse 行");
    let reuse_h = parse_hex_u32(
        reuse_line
            .split("h=")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap(),
    );
    let reuse_slot_s = reuse_line
        .split("slot5=[")
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap();
    let reuse_slot_vals: Vec<u32> = reuse_slot_s.split(',').map(parse_hex_u32).collect();
    let reuse_obj = reuse_slot_vals[1];
    let reuse_free_cnt: usize = reuse_line
        .split("free_cnt=")
        .nth(1)
        .unwrap()
        .trim()
        .parse()
        .unwrap();

    let mut tbl = HandleTable6f2651d0::new();
    // E1-1：四门拒（null / 无记录 / 非 'lga+' / +0x20!=0）。
    let r_null = tbl.register_unit(&HandleCandidate {
        obj_ptr: 0,
        tag_a: 1,
        obj_id: 0x10,
        lga_rec: Some(LgaRecordGate::live()),
    });
    let r_norec = tbl.register_unit(&HandleCandidate {
        obj_ptr: 0x1000_0800,
        tag_a: 1,
        obj_id: 0x11,
        lga_rec: None,
    });
    let r_badm = tbl.register_unit(&HandleCandidate {
        obj_ptr: 0x1000_0820,
        tag_a: 1,
        obj_id: 0x12,
        lga_rec: Some(LgaRecordGate {
            magic: 0x1234_5678,
            dead_flag_20: 0,
        }),
    });
    let r_dead = tbl.register_unit(&HandleCandidate {
        obj_ptr: 0x1000_0840,
        tag_a: 1,
        obj_id: 0x13,
        lga_rec: Some(LgaRecordGate {
            magic: LGA_MAGIC,
            dead_flag_20: 1,
        }),
    });
    assert_eq!(r_null, gates_exp["null"]);
    assert_eq!(r_norec, gates_exp["norec"]);
    assert_eq!(r_badm, gates_exp["badmagic"]);
    assert_eq!(r_dead, gates_exp["dead20"]);
    assert_eq!(tbl.slot_count(), 0);
    assert!(tbl.destroy_listeners().is_empty());

    // E1-2：首次注册（CreateUnit 形 param_2=0）。
    let o1 = HandleCandidate {
        obj_ptr: first_obj,
        tag_a: 2,
        obj_id: 0x101,
        lga_rec: Some(LgaRecordGate::live()),
    };
    let h1 = tbl.register_unit(&o1);
    assert_eq!(h1, first_h);
    assert_eq!(h1, HANDLE_BASE);
    assert_eq!(
        tbl.slot_of(h1),
        Some(HandleSlot {
            ref_count: first_slot_vals[0],
            obj_ptr: first_slot_vals[1],
            auto_destroy: first_slot_vals[2] != 0,
        })
    );
    assert_eq!(
        tbl.destroy_listeners(),
        &[(first_obj, EVENT_HANDLE_DESTROY_0X80267)]
    );

    // E1-3：同对象幂等重调（传 param_2=1 不增 ref、不覆 auto_destroy、不重挂监听）。
    let h1_dup = tbl.register_timer(&o1);
    assert_eq!(h1_dup, dup_h);
    assert_eq!(
        tbl.slot_of(h1_dup),
        Some(HandleSlot {
            ref_count: 1,
            obj_ptr: first_obj,
            auto_destroy: false,
        })
    );
    assert_eq!(tbl.destroy_listeners().len(), dup_ev_len);

    // E1-4：空闲栈 LIFO 复用（旧计数 99 先清 0 再 inc 得 1，[slot+8]=1 Timer 形）。
    tbl.seed_free_slot(reuse_h, 99);
    let o2 = HandleCandidate {
        obj_ptr: reuse_obj,
        tag_a: 2,
        obj_id: 0x202,
        lga_rec: Some(LgaRecordGate::live()),
    };
    let h2 = tbl.register_timer(&o2);
    assert_eq!(h2, reuse_h);
    assert_eq!(
        tbl.slot_of(h2),
        Some(HandleSlot {
            ref_count: reuse_slot_vals[0],
            obj_ptr: reuse_slot_vals[1],
            auto_destroy: reuse_slot_vals[2] != 0,
        })
    );
    assert_eq!(tbl.free_count(), reuse_free_cnt);

    // 释放递减 FUN_6f2662e0 → 回收 FUN_6f26c6a0：单位 auto_destroy=false 不调 vt+0x5c；Timer 调 vt+0x5c。
    assert!(tbl.release_dec(h1, true));
    assert!(
        tbl.vt5c_destroy_calls().is_empty(),
        "CreateUnit(auto_destroy=false) 回收不得调 vt+0x5c"
    );
    assert_eq!(tbl.free_count(), 1);
    assert!(tbl.release_dec(h2, true));
    assert_eq!(
        tbl.vt5c_destroy_calls(),
        &[reuse_obj],
        "CreateTimer(auto_destroy=true) 回收须调 obj->vt[+0x5c]()"
    );
    assert_eq!(tbl.free_count(), 2);
}

// ═══════════════════════════════════════════════════════════════════════
// 4. C-EV6-3：软浮点朝向全链 0 ULP 对拍（E2-1 13 点＋E2-2 4 边界）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn c_ev6_3_facing_softfloat_0ulp_e2_vectors() {
    // 机械解析静态摘要中的 DEG2RAD / 2*PI 板载位型钉。
    let deg2rad_line = static_txt()
        .lines()
        .find(|l| l.trim().starts_with("const 0x6fb5943c(DEG2RAD)="))
        .expect("DEG2RAD 常量行");
    let parsed_deg2rad = parse_hex_u32(
        deg2rad_line
            .split('=')
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap(),
    );
    let twopi_line = static_txt()
        .lines()
        .find(|l| l.trim().starts_with("const 0x6fb5945c(2*PI)"))
        .expect("2*PI 常量行");
    let parsed_twopi = parse_hex_u32(
        twopi_line
            .split('=')
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap(),
    );
    assert_eq!(DEG2RAD_BITS, parsed_deg2rad);
    assert_eq!(TWO_PI_BITS, parsed_twopi);

    // 机械解析 E2-1 全部 13 点：deg=... (HEX) -> rad=HEX(...) -> norm[+0x8c]=HEX(...) exp=HEX match=True。
    let mut e2_1_count = 0usize;
    for line in emu_txt().lines() {
        let t = line.trim();
        if !t.starts_with("deg=") || !t.contains("norm[+0x8c]=") {
            continue;
        }
        e2_1_count += 1;
        let deg_hex = t.split('(').nth(1).unwrap().split(')').next().unwrap();
        let rad_hex = t.split("rad=").nth(1).unwrap().split('(').next().unwrap();
        let norm_hex = t
            .split("norm[+0x8c]=")
            .nth(1)
            .unwrap()
            .split('(')
            .next()
            .unwrap();
        let deg_bits = parse_hex_u32(deg_hex);
        let exp_rad = parse_hex_u32(rad_hex);
        let exp_norm = parse_hex_u32(norm_hex);

        let got_rad = deg_to_rad_6f0527e0(f32::from_bits(deg_bits)).to_bits();
        let got_norm = normalize_facing_6f10c720(f32::from_bits(got_rad)).to_bits();
        let got_full = create_facing_6f1deef0(f32::from_bits(deg_bits)).to_bits();
        assert_eq!(
            got_rad, exp_rad,
            "E2-1 deg_to_rad 0 ULP 失配（0x6f0527e0）：{t}"
        );
        assert_eq!(
            got_norm, exp_norm,
            "E2-1 normalize_facing 0 ULP 失配（0x6f10c720）：{t}"
        );
        assert_eq!(got_full, exp_norm, "E2-1 全链 0 ULP 失配：{t}");
    }
    assert_eq!(e2_1_count, 13, "E2-1 应机械解析全部 13 点");

    // 机械解析 E2-2 全部 4 个直调 FUN_6f10c720 特殊边界（-0.0 / NaN / +2pi / -2pi）。
    let mut e2_2_count = 0usize;
    for line in emu_txt().lines() {
        let t = line.trim();
        if !t.starts_with("direct FUN_6f10c720(") {
            continue;
        }
        e2_2_count += 1;
        let in_hex = t
            .split('(')
            .nth(1)
            .unwrap()
            .split(')')
            .next()
            .unwrap()
            .split('=')
            .nth(1)
            .unwrap();
        let exp_hex = t
            .split("[P+0x8c]=")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap();
        let in_bits = parse_hex_u32(in_hex);
        let exp_bits = parse_hex_u32(exp_hex);
        let got = normalize_facing_6f10c720(f32::from_bits(in_bits)).to_bits();
        assert_eq!(
            got, exp_bits,
            "E2-2 直调 FUN_6f10c720 特殊边界 0 ULP 失配：{t}"
        );
    }
    assert_eq!(e2_2_count, 4, "E2-2 应机械解析全部 4 边界");

    // FacingState：容器包装 FUN_6f03d5c0 → CPoPosCl::vt[+0x4c] → snap_visual 调 FUN_6f11d440。
    let mut fs = FacingState::default();
    let rad_neg90 = deg_to_rad_6f0527e0(-90.0);
    let l1 = fs.set_facing_6f03d5c0(rad_neg90, false);
    assert_eq!(l1.to_bits(), 0x4096_cbe4);
    assert!(fs.interp_linked, "snap_visual=false 应挂入插值链");
    assert_eq!(fs.visual_facing_c8.to_bits(), 0);

    let l2 = fs.set_facing_6f03d5c0(rad_neg90, true);
    assert_eq!(l2.to_bits(), 0x4096_cbe4);
    assert_eq!(fs.visual_facing_c8.to_bits(), 0x4096_cbe4);
    assert_eq!(fs.visual_interp_cc.to_bits(), 0);
    assert!(
        !fs.interp_linked,
        "snap_visual=true 调 FUN_6f11d440 即刻对齐并摘链"
    );
}

// ═══════════════════════════════════════════════════════════════════════
// 5. C-EV6-4：首帧环可见态静态双组对拍（E3-1 经包装组 vs E3-2 无尾站组）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn c_ev6_4_first_frame_ring_visibility_e3_vectors() {
    let line_a = emu_txt()
        .lines()
        .find(|l| l.trim().starts_with("组A(经FUN_6f630f20): "))
        .expect("E3 组 A 行")
        .trim();
    let line_b = emu_txt()
        .lines()
        .find(|l| l.trim().starts_with("组B(直调FUN_6f65a140): "))
        .expect("E3 组 B 行")
        .trim();

    let s8_a = parse_sw_and_ring(
        line_a
            .split("S8=")
            .nth(1)
            .unwrap()
            .split(" -> ")
            .next()
            .unwrap(),
    );
    let bs_a = parse_sw_and_ring(
        line_a
            .split("birth_stand=")
            .nth(1)
            .unwrap()
            .split(" -> ")
            .next()
            .unwrap(),
    );
    let tr_a = parse_sw_and_ring(
        line_a
            .split("trailing(4,0,0)=")
            .nth(1)
            .unwrap()
            .split(" -> ")
            .next()
            .unwrap(),
    );
    let init_a = parse_init_seq_pairs(line_a.split("init_seq=").nth(1).unwrap());

    let bs_b = parse_sw_and_ring(
        line_b
            .split("birth_stand=")
            .nth(1)
            .unwrap()
            .split(" -> ")
            .next()
            .unwrap(),
    );
    let init_b = parse_init_seq_pairs(line_b.split("init_seq=").nth(1).unwrap());

    let snapshot = |a: &UnitAnim| -> (u16, Vec<(u32, i32, Vec<usize>)>) {
        (
            a.seq_word(),
            a.records()
                .iter()
                .map(|r| (r.flags, r.first_id, r.candidates.clone()))
                .collect(),
        )
    };

    let md = e3_media();
    let mut g = UnitAnimGlobals::new();

    // 组 A（单核对拍）：S8 → 出生站立 → 尾站 (4,0,0) → 首帧 draw 选中 stand(4)。
    let mut anim_a = UnitAnim::new(&md, 0);
    anim_a.build_sprite(&md);
    assert_eq!(snapshot(&anim_a), s8_a, "E3 组 A S8.1/S8.2 态");
    anim_a.request_birth_stand(&md, true);
    assert_eq!(snapshot(&anim_a), bs_a, "E3 组 A 出生→站立态");
    anim_a.slot_8c(&md, 4, 0, 0);
    assert_eq!(snapshot(&anim_a), tr_a, "E3 组 A 尾站截队深 1 态");
    anim_a.draw(&mut g, &md, 0);
    assert_eq!(
        anim_a.seq(),
        Some(init_a[0].0),
        "E3-1 经 FUN_6f630f20 路径首帧须选 stand(4)"
    );

    // 组 A（create_station 与 UnitAnimHost 端到端对拍）。
    let md_rc = Rc::new(e3_media());
    let mut host = UnitAnimHost::new();
    let mut attrs = war3::world_runtime::unit_attrs::UnitAttrState::default();
    attrs.mark_birth_stand_pending(100, UnitBirthStandPending::default());
    host.mark_direct_birth_stand(200, DirectBirthStandPending::default());
    host.sync(
        &[
            AnimUnit {
                entity: EntityId::new(1),
                handle: 100,
                media: Some(md_rc.clone()),
            },
            AnimUnit {
                entity: EntityId::new(2),
                handle: 200,
                media: Some(md_rc),
            },
        ],
        0,
    );
    host.take_requests(&mut attrs);

    assert_eq!(
        snapshot(&host.get(100).unwrap().anim),
        tr_a,
        "Host 经 birth_stand_pending (create_station) 终态须同 E3 组 A"
    );
    assert_eq!(
        snapshot(&host.get(200).unwrap().anim),
        bs_b,
        "Host 经 mark_direct_birth_stand (无尾站) 终态须同 E3 组 B"
    );

    host.advance(0);
    assert_eq!(
        host.get(100).unwrap().anim.seq(),
        Some(init_a[0].0),
        "Host 组 A 首帧选中 stand(4)"
    );
    assert_eq!(
        host.get(200).unwrap().anim.seq(),
        Some(init_b[0].0),
        "Host 组 B 首帧选中 birth(0)"
    );
}

// ═══════════════════════════════════════════════════════════════════════
// 6. C-EV6-5：init 块真实 SLK 链取代零缺省（F5-1..F5-3 / E4-1 ＋ 真语料）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn c_ev6_5_init_block_slk_chain_e4_and_host_wiring() {
    // 1) 机械核对静态摘要 F5-1 五列完整字节链。
    for chain in SLK_COLUMN_CHAINS {
        let blk_str = match chain.block_off {
            Some(off) => format!("0x{off:x}"),
            None => "N/A".to_string(),
        };
        let unit_str = match chain.unit_off {
            Some(off) => format!("0x{off:x}"),
            None => "K5_gate".to_string(),
        };
        let expected = format!(
            "col='{}'(0x{:08x}) schema+0x{:x}(bind@0x{:08x},get=0x{:08x}) -> rec+0x{:x}(get=0x{:08x}) -> blk+{}(w@0x{:08x}) -> unit+{}",
            chain.col,
            chain.col_str_va,
            chain.schema_off,
            chain.bind_va,
            chain.schema_getter,
            chain.rec_off,
            chain.type_getter,
            blk_str,
            chain.write_va,
            unit_str
        );
        assert!(
            static_txt().contains(&expected),
            "F5-1 静态摘要缺列链行：{expected}"
        );
    }

    // 2) 机械解析 E4-1 三行（hfoo / nmrl / zzzz）。
    let parse_e4 = |tag: &str| -> (Option<u32>, u32, u32, u32, u32, u32) {
        let line = emu_txt()
            .lines()
            .find(|l| l.trim().starts_with(&format!("'{tag}'(")))
            .unwrap_or_else(|| panic!("E4 缺 '{tag}' 行"))
            .trim();
        let hash = if let Some(h) = line.split("hash=").nth(1) {
            Some(parse_hex_u32(h.split(')').next().unwrap()))
        } else {
            None
        };
        let mut fields = BTreeMap::new();
        for kv in line.split(':').nth(1).unwrap().split_whitespace() {
            let (k, v) = kv.split_once('=').unwrap();
            fields.insert(k, v);
        }
        (
            hash,
            parse_hex_u32(fields["movetp"]),
            parse_hex_u32(fields["walk"]),
            parse_hex_u32(fields["run"]),
            fields["scaleBull"].parse::<u32>().unwrap(),
            parse_hex_u32(fields["spd"]),
        )
    };
    let e4_hfoo = parse_e4("hfoo");
    let e4_nmrl = parse_e4("nmrl");
    let e4_zzzz = parse_e4("zzzz");

    let cc_hfoo = u32::from_be_bytes(*b"hfoo");
    let cc_nmrl = u32::from_be_bytes(*b"nmrl");
    let cc_zzzz = u32::from_be_bytes(*b"zzzz");

    // 4CC 哈希 FUN_6f17a710 对拍（复用 attack_tail_slots::hash_4cc）。
    assert_eq!(Some(UnitInitTable::fourcc_hash(cc_hfoo)), e4_hfoo.0);
    assert_eq!(Some(UnitInitTable::fourcc_hash(cc_nmrl)), e4_nmrl.0);

    // 从合成 SLK 带（与 UnitData/UnitUI/UnitBalance 同结构）构造 UnitInitTable。
    let unit_data_slk = b"ID;PWXL;N;E\r\n\
C;X1;Y1;K\"unitID\"\r\nC;X2;Y1;K\"movetp\"\r\n\
C;X1;Y2;K\"hfoo\"\r\nC;X2;Y2;K\"foot\"\r\n\
C;X1;Y3;K\"nmrl\"\r\nC;X2;Y3;K\"amph\"\r\n\
E\r\n";
    let unit_ui_slk = b"ID;PWXL;N;E\r\n\
C;X1;Y1;K\"unitUIID\"\r\nC;X2;Y1;K\"walk\"\r\nC;X3;Y1;K\"run\"\r\nC;X4;Y1;K\"scaleBull\"\r\n\
C;X1;Y2;K\"hfoo\"\r\nC;X2;Y2;K270\r\nC;X3;Y2;K270\r\nC;X4;Y2;K1\r\n\
C;X1;Y3;K\"nmrl\"\r\nC;X2;Y3;K200\r\nC;X3;Y3;K350\r\nC;X4;Y3;K0\r\n\
E\r\n";
    let unit_balance_slk = b"ID;PWXL;N;E\r\n\
C;X1;Y1;K\"unitBalanceID\"\r\nC;X2;Y1;K\"spd\"\r\n\
C;X1;Y2;K\"hfoo\"\r\nC;X2;Y2;K270\r\n\
C;X1;Y3;K\"nmrl\"\r\nC;X2;Y3;K270\r\n\
E\r\n";
    let b_data = StdBand::load("Units\\UnitData", 0, unit_data_slk).expect("UnitData SLK");
    let b_ui = StdBand::load("Units\\UnitUI", 0, unit_ui_slk).expect("UnitUI SLK");
    let b_bal = StdBand::load("Units\\UnitBalance", 0, unit_balance_slk).expect("UnitBalance SLK");
    let table = UnitInitTable::from_bands(Some(&b_data), Some(&b_ui), Some(&b_bal));

    for (cc, exp, label) in [
        (cc_hfoo, e4_hfoo, "hfoo"),
        (cc_nmrl, e4_nmrl, "nmrl"),
        (cc_zzzz, e4_zzzz, "zzzz(miss)"),
    ] {
        assert_eq!(table.movetp_6f65b3c0(cc), exp.1, "{label} movetp");
        assert_eq!(table.walk_6f680d40(cc).to_bits(), exp.2, "{label} walk");
        assert_eq!(table.run_6f6786e0(cc).to_bits(), exp.3, "{label} run");
        assert_eq!(table.scale_bull_6f679fd0(cc), exp.4, "{label} scaleBull");
        assert_eq!(table.spd_6f64d5f0(cc).to_bits(), exp.5, "{label} spd");
    }
    assert!(table.lookup(cc_hfoo).k5_arm_switch_gate());
    assert!(table.lookup(cc_nmrl).k5_arm_switch_gate());
    assert!(!table.lookup(cc_zzzz).k5_arm_switch_gate());

    // 端到端接线：TickExecCore + UnitAnimHost 绑定 SLK 类型表后，init 块自动填充真实 SLK 值而非缺省零。
    let mut core = TickExecCore::new();
    let p0 = PLAYER_HANDLE_BASE;
    let h_hfoo = core
        .try_call(
            "CreateUnit",
            &[
                slot_h(p0),
                slot_i(cc_hfoo as i32),
                slot_r(0.0),
                slot_r(0.0),
                slot_r(0.0),
            ],
        )
        .expect("CreateUnit hfoo")
        .value;
    let h_nmrl = core
        .try_call(
            "CreateUnit",
            &[
                slot_h(p0),
                slot_i(cc_nmrl as i32),
                slot_r(0.0),
                slot_r(0.0),
                slot_r(0.0),
            ],
        )
        .expect("CreateUnit nmrl")
        .value;
    // 也可从脚本侧直接用 SLK 表刷新待施加载荷。
    core.mark_creation_station_from_init_table(h_hfoo, &table);
    assert_eq!(
        core.unit_attrs().birth_stand_pending.get(&h_hfoo),
        Some(&table.birth_stand_pending_for(cc_hfoo))
    );

    let md = Rc::new(e3_media());
    let mut host = UnitAnimHost::new();
    host.set_init_table(table.clone());
    // h_nmrl 保持脚本侧默认零登记，由 Host 装配的 UnitInitTable 结合 register_unit_type 填真。
    host.register_unit_type(h_nmrl, cc_nmrl);
    // 另测无尾站直调路径（RestoreUnit）+ miss 类型 'zzzz'。
    host.mark_direct_birth_stand_for_type(901, cc_nmrl);
    host.mark_direct_birth_stand_for_type(902, cc_zzzz);
    host.sync(
        &[
            AnimUnit {
                entity: EntityId::new(1),
                handle: h_hfoo,
                media: Some(md.clone()),
            },
            AnimUnit {
                entity: EntityId::new(2),
                handle: h_nmrl,
                media: Some(md.clone()),
            },
            AnimUnit {
                entity: EntityId::new(3),
                handle: 901,
                media: Some(md.clone()),
            },
            AnimUnit {
                entity: EntityId::new(4),
                handle: 902,
                media: Some(md),
            },
        ],
        0,
    );
    host.take_requests(core.unit_attrs_mut());

    let s_hfoo = host.get(h_hfoo).unwrap().anim.side;
    assert_eq!(s_hfoo.f1fc, 0x01);
    assert_eq!(s_hfoo.f2f8.to_bits(), e4_hfoo.2);
    assert_eq!(s_hfoo.f2fc.to_bits(), e4_hfoo.3);
    assert_eq!(s_hfoo.f280 & F280_BIT4_0X10, F280_BIT4_0X10);

    let s_nmrl = host.get(h_nmrl).unwrap().anim.side;
    assert_eq!(s_nmrl.f1fc, 0x20);
    assert_eq!(s_nmrl.f2f8.to_bits(), e4_nmrl.2);
    assert_eq!(s_nmrl.f2fc.to_bits(), e4_nmrl.3);
    assert_eq!(s_nmrl.f280 & F280_BIT4_0X10, 0);

    let s_901 = host.get(901).unwrap().anim.side;
    assert_eq!(s_901.f1fc, 0x20);
    assert_eq!(s_901.f2f8.to_bits(), e4_nmrl.2);
    assert_eq!(s_901.f2fc.to_bits(), e4_nmrl.3);

    let s_902 = host.get(902).unwrap().anim.side;
    assert_eq!(s_902.f1fc, 0);
    assert_eq!(s_902.f2f8.to_bits(), 0);
    assert_eq!(s_902.f2fc.to_bits(), 0);
    assert_eq!(s_902.f280 & F280_BIT4_0X10, 0);

    // 真实语料库 UnitObjDb 验证（语料缺席则 skip-with-reason）。
    let install = Path::new(INSTALL);
    if !install.join("War3.mpq").exists() {
        eprintln!("SKIP_ENV: testdata MPQ 缺席，跳过真实 UnitObjDb SLK 核对");
        return;
    }
    let mut chain = EffectChain::open(install).expect("EffectChain::open");
    let db = UnitObjDb::load(&mut chain).expect("UnitObjDb::load");
    let real_table = UnitInitTable::from_objdb(&db);
    assert!(real_table.len() > 200, "真实 UnitObjDb 应解析数百单位行");
    let real_hfoo = real_table.lookup(cc_hfoo);
    assert_eq!(
        real_hfoo.movetp_1a8, 0x01,
        "真语料 hfoo movetp='foot'(0x01)"
    );
    assert!(real_hfoo.walk_21c > 0.0 && real_hfoo.run_220 > 0.0);
    assert!(real_hfoo.k5_arm_switch_gate(), "真语料 hfoo spd > 0");
    // 交叉核真实 UnitData.slk 中全部 movetp='amph' 行均映射为 0x20（E-0250 语料直方图 42 行）。
    let unit_data = db.band("UnitData").expect("UnitData band");
    let mut amph_count = 0usize;
    for k in unit_data.row_keys() {
        if k.len() != 4 {
            continue;
        }
        if unit_data
            .cell(k, b"movetp")
            .is_some_and(|c| c.value.as_ref() == b"amph")
        {
            let cc = u32::from_be_bytes([k[0], k[1], k[2], k[3]]);
            assert_eq!(
                real_table.movetp_6f65b3c0(cc),
                0x20,
                "真语料 amph 单位 {:?} 应映射 0x20",
                std::str::from_utf8(k)
            );
            amph_count += 1;
        }
    }
    assert!(amph_count > 0, "真语料 UnitData.slk 应含 amph 单位行");
    assert_eq!(
        real_table.lookup(cc_zzzz),
        UnitInitRecord::default(),
        "真语料未命中 'zzzz' 必须退全 0/0.0f"
    );
}

// ═══════════════════════════════════════════════════════════════════════
// 7. Game.dll 关键字节门（机械解析静态摘要中的字节钉；语料缺席 skip-with-reason）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn ev6_game_dll_byte_gates() {
    let dll_path = Path::new(INSTALL).join("Game.dll");
    let Ok(bytes) = std::fs::read(&dll_path) else {
        eprintln!(
            "SKIP_ENV: {} 缺席，跳过 Game.dll 字节门",
            dll_path.display()
        );
        return;
    };
    assert_eq!(hex_str(&common::sha256(&bytes)), GAME_DLL_SHA256);
    let pe = PeImage::parse(&bytes).expect("PeImage::parse");
    let read_va = |va: u32, n: usize| -> String {
        let rva = pe.va_to_rva(va).expect("va_to_rva");
        hex_str(pe.read(rva, n).expect("pe.read"))
    };

    // F1-2 ByName 尾跳字节钉。
    let f1_2 = static_txt()
        .lines()
        .find(|l| l.starts_with("[PASS] F1-2 "))
        .unwrap();
    let b_atloc = f1_2
        .split("0x6f1defc4=[")
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap();
    let b_unit = f1_2
        .split("0x6f1deff4=[")
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap();
    assert_eq!(
        read_va(creation::BYNAME_TAIL_JUMP_AT_LOC, b_atloc.len() / 2),
        b_atloc
    );
    assert_eq!(
        read_va(creation::BYNAME_TAIL_JUMP_UNIT, b_unit.len() / 2),
        b_unit
    );

    // F3-2 板载 DEG2RAD / 2*PI 常量字节钉。
    let read_u32 = |va: u32| -> u32 {
        let rva = pe.va_to_rva(va).expect("va_to_rva");
        let b = pe.read(rva, 4).expect("pe.read");
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    };
    assert_eq!(read_u32(CONST_DEG2RAD_VA), DEG2RAD_BITS);
    assert_eq!(read_u32(CONST_TWO_PI_VA), TWO_PI_BITS);

    // F5-2 关键写站字节（fstp 写 [ebx+0x184]/[ebx+0x188] 推翻 R141 帧栈残留）。
    for prefix in [
        "0x6f65b0ad fstp [ebx+0x184] = ",
        "0x6f65b0bc fstp [ebx+0x188] = ",
        "0x6f65b00b mov  [ebx+0x6c]  = ",
        "0x6f64f18e fstp [ebx+0x21c] = ",
        "0x6f64f1a0 fstp [ebx+0x220] = ",
    ] {
        let line = static_txt()
            .lines()
            .find(|l| l.trim().starts_with(prefix))
            .unwrap_or_else(|| panic!("缺关键写站行：{prefix}"))
            .trim();
        let va = parse_hex_u32(line.split_whitespace().next().unwrap());
        let exp_hex = line
            .strip_prefix(prefix)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap();
        assert_eq!(
            read_va(va, exp_hex.len() / 2),
            exp_hex,
            "写站字节失配：{line}"
        );
    }
}
