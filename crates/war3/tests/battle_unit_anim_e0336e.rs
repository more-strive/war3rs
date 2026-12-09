//! E-0336 增补（UANIM-EV6）消费注记五沿留⑤接线验收（UNIT-ATTR-AEGM-W 纯消费写码窗，
//! 2026-12-09；对局台账 R209——零 REA job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 权威面＝`docs/evidence/e0336.md`「增补（UANIM-EV6）」§(二) C-EV6-2／§(五) C-EV6-5
//! ＋「消费注记五（UANIM-W7）」沿留⑤；证据契约 C-AS-1..7 见任务记录
//! `.zcode/plans/battle-unit-attr-aegm-w-20261209.md`。验收输入/预期一律自两份确定性
//! 摘要机械解析＋E4 真字节值（禁止手抄本实现输出）：
//! - `evidence/summaries/e0336e-uanim-ev6-static.txt`（18/18 断言，LF 归一 sha256 钉）；
//! - `evidence/summaries/e0336e-uanim-ev6-emu.txt`（10/10 断言，LF 归一 sha256 钉）。
//! 语料缺席时链级供给与真语料用例 skip-with-reason 早退。

#![allow(dead_code)]

mod common;

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::jass::slot_kind;
use war3::objdb::{EffectChain, StdBand, UnitObjDb};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use war3::world_entities::EntityId;
use war3::world_entry::WorldEntryChain;
use war3::world_runtime::unit_anim::engine::{SLOT_8C, SLOT_90};
use war3::world_runtime::unit_anim::init_slk::UnitInitTable;
use war3::world_runtime::unit_anim::media;
use war3::world_runtime::unit_anim::present::{AnimUnit, UnitAnimHost};
use war3::world_runtime::unit_anim::{UnitAnimGlobals, UnitMedia};
use war3::world_runtime::unit_attrs::{UnitAttrState, UnitBirthStandPending};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const STATIC_SUMMARY: &str = "evidence/summaries/e0336e-uanim-ev6-static.txt";
const EMU_SUMMARY: &str = "evidence/summaries/e0336e-uanim-ev6-emu.txt";
/// EV6 静态摘要 LF 归一 sha256（e0336.md 增补 UANIM-EV6 登记值）。
const STATIC_SHA256_LF: &str = "50ff93f7808886a9923c940d5ce3d93d4b5b9bd9dd901843247148d59199ce6e";
/// EV6 真字节摘要 LF 归一 sha256（e0336.md 增补 UANIM-EV6 登记值）。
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

fn read_summary(rel: &'static str) -> String {
    let bytes = std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    String::from_utf8(bytes)
        .unwrap_or_else(|e| panic!("utf8 {rel}: {e}"))
        .replace('\r', "")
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

/// 严格复用 probe_e0336e_uanim_ev6_emu.py::sec_e3 的 7 条序列定义（E3 组 B 载体）。
fn e3_media() -> UnitMedia {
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

/// 机械解析 E4 行：`'hfoo'(hash=…): movetp=… walk=… run=… scaleBull=… spd=…`。
fn parse_e4(txt: &str, tag: &str) -> (u32, u32, u32, u32, u32) {
    let line = txt
        .lines()
        .find(|l| l.trim().starts_with(&format!("'{tag}'(")))
        .unwrap_or_else(|| panic!("E4 缺 '{tag}' 行"))
        .trim();
    let mut fields = std::collections::BTreeMap::new();
    for kv in line.split(':').nth(1).unwrap().split_whitespace() {
        let (k, v) = kv.split_once('=').unwrap();
        fields.insert(k, v);
    }
    (
        parse_hex_u32(fields["movetp"]),
        parse_hex_u32(fields["walk"]),
        parse_hex_u32(fields["run"]),
        fields["scaleBull"].parse::<u32>().unwrap(),
        parse_hex_u32(fields["spd"]),
    )
}

/// 合成 SLK 三带（hfoo/nmrl 行值与 E4 真字节同一真值源；`zzzz` 不入表＝miss 形）。
fn synth_table() -> UnitInitTable {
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
    UnitInitTable::from_bands(Some(&b_data), Some(&b_ui), Some(&b_bal))
}

/// `RestoreUnit` 全流登记（配方同 `battle_unit_anim_e0336d::c_ev6_2`：池抽体入缓存再还原）。
fn restore_unit_flow(core: &mut TickExecCore, p0: i32) -> i32 {
    let pool = core
        .try_call("CreateUnitPool", &[])
        .expect("CreateUnitPool")
        .value;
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
    core.unit_attrs_mut().take_birth_stand_pending();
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
    restored
}

// ═══════════════════════════════════════════════════════════════════════
// 0. 摘要身份钉
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn ev6e_summary_identity() {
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
    assert!(read_summary(STATIC_SUMMARY)
        .contains(&format!("target: Game.dll sha256={GAME_DLL_SHA256}")));
    assert!(
        read_summary(EMU_SUMMARY).contains(&format!("target: Game.dll sha256={GAME_DLL_SHA256}"))
    );
}

// ═══════════════════════════════════════════════════════════════════════
// 1. C-AS-1/C-AS-2：RestoreUnit 登记直调无尾站并行队列（不入包装队列）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn c_as_1_2_restore_unit_direct_queue() {
    let mut core = TickExecCore::new();
    core.set_literal_strings(&[
        "footman".to_string(),
        "mission".to_string(),
        "key".to_string(),
        "cache.w3v".to_string(),
    ]);
    core.typed_unit_name_register("footman", 0x6866_6f6f);
    let p0 = PLAYER_HANDLE_BASE;
    let restored = restore_unit_flow(&mut core, p0);

    // C-AS-2：绝不入包装队列；C-AS-1：恰入直调队列。
    assert!(
        !core
            .unit_attrs()
            .birth_stand_pending
            .contains_key(&restored),
        "RestoreUnit 直调 FUN_6f65a140 无尾站，不得进入 create_station 登记表"
    );
    assert!(
        core.unit_attrs()
            .direct_birth_stand_pending
            .contains_key(&restored),
        "RestoreUnit 须登记直调无尾站并行队列（消费注记五沿留⑤接线）"
    );
    // 缺表→缺省零载荷（C-AS-7 保守形）。
    assert_eq!(
        core.unit_attrs().direct_birth_stand_pending.get(&restored),
        Some(&UnitBirthStandPending::default())
    );
    // 取走即清（句柄升序）。
    let taken = core.unit_attrs_mut().take_direct_birth_stand_pending();
    assert_eq!(
        taken,
        vec![(restored, UnitBirthStandPending::default())],
        "take_direct_birth_stand_pending 取走即清"
    );
    assert!(core.unit_attrs().direct_birth_stand_pending.is_empty());
}

// ═══════════════════════════════════════════════════════════════════════
// 2. C-AS-3：宿主消费直调队列＝无尾站施加（E3-2：深 2、首帧 birth(0)）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn c_as_3_host_consumes_direct_queue_no_trailing_stand() {
    let mut core = TickExecCore::new();
    core.set_literal_strings(&[
        "footman".to_string(),
        "mission".to_string(),
        "key".to_string(),
        "cache.w3v".to_string(),
    ]);
    core.typed_unit_name_register("footman", 0x6866_6f6f);
    let p0 = PLAYER_HANDLE_BASE;
    let restored = restore_unit_flow(&mut core, p0);
    // RestoreUnit 已登记（restore_unit_flow 内取走的是包装队列）。

    let md = Rc::new(e3_media());
    let mut host = UnitAnimHost::new();

    // ① 未挂接：take_requests 暂存至 direct_birth_stand_deferred（零施加）。
    host.take_requests(core.unit_attrs_mut());
    assert!(host.get(restored).is_none(), "未挂接：不得施加");
    assert_eq!(host.counts.birth_stand_applied, 0);

    // ② 挂接站消费暂存：request_birth_stand(&media, true)（保持深 2、无尾站）。
    host.sync(
        &[AnimUnit {
            entity: EntityId::new(1),
            handle: restored,
            media: Some(md.clone()),
        }],
        0,
    );
    let inst = host.get_mut(restored).expect("restored attached");
    assert!(inst.birth_stand_applied, "暂存应在首次挂接消费");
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
        "直调路径仅 S8.1/S8.2＋出生→站立两站，无尾站 (SLOT_8C,4,0,0)＝E3-2 组 B"
    );
    assert!(!calls.contains(&(SLOT_8C, 4, 0, 0)), "严禁尾站 (4,0,0)");

    // ③ 首帧 draw 选 birth(0)（E3-2：init_seq=[(0, 0)]）。
    let mut g = UnitAnimGlobals::new();
    let inst = host.get_mut(restored).expect("restored");
    inst.anim.draw(&mut g, &inst.media, 0);
    assert_eq!(
        inst.anim.seq(),
        Some(0),
        "E3-2 直调无尾站组首帧须选 birth(0)"
    );

    // ④ 媒体缺席：取走即弃（birth_stand_dropped 计数）。
    let dropped_before = host.counts.birth_stand_dropped;
    core.unit_attrs_mut()
        .mark_direct_birth_stand_pending(restored + 1, UnitBirthStandPending::default());
    host.sync(
        &[AnimUnit {
            entity: EntityId::new(2),
            handle: restored + 1,
            media: None,
        }],
        0,
    );
    host.take_requests(core.unit_attrs_mut());
    assert_eq!(
        host.counts.birth_stand_dropped,
        dropped_before + 1,
        "媒体缺席单位的直调登记取走即弃"
    );
}

// ═══════════════════════════════════════════════════════════════════════
// 3. C-AS-4/C-AS-5：TickExecCore 直接持有表＋创建站载荷 SLK 真值填充
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn c_as_4_5_core_holds_init_table_and_fills_slk_truth() {
    let emu = read_summary(EMU_SUMMARY);
    let e4_hfoo = parse_e4(&emu, "hfoo");
    let e4_nmrl = parse_e4(&emu, "nmrl");
    let cc_hfoo = u32::from_be_bytes(*b"hfoo");
    let cc_nmrl = u32::from_be_bytes(*b"nmrl");

    let mut core = TickExecCore::new();
    core.set_literal_strings(&["footman".to_string(), "noir".to_string()]);
    core.typed_unit_name_register("footman", cc_hfoo as i32);
    core.typed_unit_name_register("noir", 0x7a7a_7a7a as i32); // 'zzzz'＝miss 形
    let p0 = PLAYER_HANDLE_BASE;

    // 表未安装→缺省零（EV6 前现状守恒，不回退既有契约）。
    assert!(core.unit_init_table().is_none());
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
        "表未安装＝缺省零载荷（现状保守形）"
    );
    core.unit_attrs_mut().take_birth_stand_pending();

    // 安装合成表（E4 同真值源）→ 创建站载荷按型别填 SLK 真值。
    core.install_unit_init_table(synth_table());
    assert!(core.unit_init_table().is_some(), "C-AS-4 只读视图");

    let h2 = core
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
        .expect("CreateUnitByName hfoo")
        .value;
    let pend = core
        .unit_attrs()
        .birth_stand_pending
        .get(&h2)
        .expect("创建站登记")
        .init;
    assert_eq!(pend.block_6c, e4_hfoo.0, "hfoo movetp（E4）");
    assert_eq!(pend.block_184.to_bits(), e4_hfoo.1, "hfoo walk（E4）");
    assert_eq!(pend.block_188.to_bits(), e4_hfoo.2, "hfoo run（E4）");
    assert_eq!(pend.bit4_set, e4_hfoo.3 != 0, "hfoo scaleBull（E4）");
    core.unit_attrs_mut().take_birth_stand_pending();

    let h3 = core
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
    let pend3 = core
        .unit_attrs()
        .birth_stand_pending
        .get(&h3)
        .expect("创建站登记")
        .init;
    assert_eq!(pend3.block_6c, e4_nmrl.0, "nmrl movetp（E4）");
    assert_eq!(pend3.block_184.to_bits(), e4_nmrl.1, "nmrl walk（E4）");
    assert_eq!(pend3.block_188.to_bits(), e4_nmrl.2, "nmrl run（E4）");
    assert_eq!(pend3.bit4_set, e4_nmrl.3 != 0, "nmrl scaleBull（E4）");
    core.unit_attrs_mut().take_birth_stand_pending();

    // 未命中类型表（'zzzz'）→ 全 0/0.0f（F5-3/E4-1）。
    let h4 = core
        .try_call(
            "CreateUnitByName",
            &[slot_h(p0), slot_s(1), slot_r(0.0), slot_r(0.0), slot_r(0.0)],
        )
        .expect("CreateUnitByName zzzz")
        .value;
    assert_ne!(h4, 0);
    assert_eq!(
        core.unit_attrs().birth_stand_pending.get(&h4),
        Some(&UnitBirthStandPending::default()),
        "F5-3：类型表 miss 退全 0/0.0f"
    );
}

// ═══════════════════════════════════════════════════════════════════════
// 4. C-AS-7：直调队列载荷 SLK 真值（装表后 RestoreUnit）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn c_as_7_restore_direct_payload_slk_truth() {
    let cc_hfoo = u32::from_be_bytes(*b"hfoo");
    let table = synth_table();
    let mut core = TickExecCore::new();
    core.set_literal_strings(&[
        "footman".to_string(),
        "mission".to_string(),
        "key".to_string(),
        "cache.w3v".to_string(),
    ]);
    core.typed_unit_name_register("footman", cc_hfoo as i32);
    let p0 = PLAYER_HANDLE_BASE;
    core.install_unit_init_table(table.clone());

    let restored = restore_unit_flow(&mut core, p0);
    assert_eq!(
        core.unit_attrs().direct_birth_stand_pending.get(&restored),
        Some(&table.birth_stand_pending_for(cc_hfoo)),
        "装表后直调载荷＝存编型别 SLK 真值（单源=UnitInitTable，E4 钉见 T3）"
    );
}

// ═══════════════════════════════════════════════════════════════════════
// 5. C-AS-6：链级供给＋车道自动绑定（Booty Bay 会话；语料缺席 skip-with-reason）
// ═══════════════════════════════════════════════════════════════════════

fn booty_map_file(tag: &str) -> PathBuf {
    let src = Path::new(INSTALL).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("unit_attr_aegm_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 极小程序（config+main 空函数）→ 车道 words（`install_script_lane` 载体）。
fn minimal_script_words() -> (Vec<u32>, Vec<String>) {
    let src = "function config takes nothing returns nothing\nendfunction\n\
               function main takes nothing returns nothing\nendfunction\n";
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[SourceFile {
            name: "war3map.j",
            text: src,
        }],
        &opts,
    )
    .expect("极小程序编译");
    (out.words, out.symbol_names)
}

#[test]
fn c_as_6_chain_supply_and_lane_autobind() {
    if !Path::new(INSTALL).join("war3.mpq").exists() {
        eprintln!("SKIP_ENV: testdata MPQ 缺席，跳过链级供给验证");
        return;
    }
    let tmp = booty_map_file("chain");
    let session = match game_session::LoadSession::new(&tmp, LoadPolicy::default()).run() {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    };
    let _ = std::fs::remove_file(&tmp);
    let mut chain = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);

    // 车道未装：链级供给落档，防御面零 panic。
    chain.install_unit_init_table(synth_table());
    assert!(chain.unit_init_table().is_some(), "链级读面");
    assert!(!chain.script_lane_installed());

    // 装车道（生产站序 assemble_prelude 先于 install_script_lane 的同形）→ 自动绑定。
    let (words, syms) = minimal_script_words();
    chain.install_script_lane(words, syms).expect("车道装载");
    assert!(
        chain
            .script_exec_mut()
            .expect("车道在场")
            .core
            .unit_init_table()
            .is_some(),
        "install_script_lane 须自动绑定链级 SLK 类型表"
    );

    // 车道重装（执行域重置）→ 链级供给不丢，自动绑定到新域。
    let (words2, syms2) = minimal_script_words();
    chain.install_script_lane(words2, syms2).expect("车道重装");
    assert!(
        chain
            .script_exec_mut()
            .expect("车道在场")
            .core
            .unit_init_table()
            .is_some(),
        "重装车道后链级 SLK 类型表供给不丢（ai_script_source 同形）"
    );
}

// ═══════════════════════════════════════════════════════════════════════
// 6. 真语料：UnitInitTable::from_objdb → 创建站载荷真值（SKIP_ENV-able）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn real_objdb_init_table_fills_creation_station() {
    let install = Path::new(INSTALL);
    if !install.join("War3.mpq").exists() {
        eprintln!("SKIP_ENV: testdata MPQ 缺席，跳过真实 UnitObjDb SLK 核对");
        return;
    }
    let mut chain = EffectChain::open(install).expect("EffectChain::open");
    let db = UnitObjDb::load(&mut chain).expect("UnitObjDb::load");
    let table = UnitInitTable::from_objdb(&db);
    assert!(table.len() > 200, "真实 UnitObjDb 应解析数百单位行");

    let cc_hfoo = u32::from_be_bytes(*b"hfoo");
    let cc_zzzz = u32::from_be_bytes(*b"zzzz");
    let mut core = TickExecCore::new();
    core.install_unit_init_table(table);
    let p0 = PLAYER_HANDLE_BASE;
    let h = core
        .try_call(
            "CreateUnit",
            &[
                slot_h(p0),
                slot_i(cc_hfoo as i32),
                slot_r(0.0),
                slot_r(0.0),
                slot_r(90.0),
            ],
        )
        .expect("CreateUnit hfoo")
        .value;
    let pend = core
        .unit_attrs()
        .birth_stand_pending
        .get(&h)
        .expect("创建站登记")
        .init;
    assert_eq!(pend.block_6c, 0x01, "真语料 hfoo movetp='foot'(0x01)");
    assert!(
        pend.block_184 > 0.0 && pend.block_188 > 0.0,
        "真语料 walk/run > 0"
    );
    assert!(pend.bit4_set, "真语料 hfoo scaleBull≠0");
    core.unit_attrs_mut().take_birth_stand_pending();

    let hz = core
        .try_call(
            "CreateUnit",
            &[
                slot_h(p0),
                slot_i(cc_zzzz as i32),
                slot_r(0.0),
                slot_r(0.0),
                slot_r(0.0),
            ],
        )
        .expect("CreateUnit zzzz")
        .value;
    assert_eq!(
        core.unit_attrs().birth_stand_pending.get(&hz),
        Some(&UnitBirthStandPending::default()),
        "真语料未命中 'zzzz' 退全 0/0.0f（F5-3）"
    );
}

/// `UnitAttrState` 直调队列字段存在性引用（防 dead_code 误删；与 T2 断言面互证）。
#[test]
fn direct_queue_field_present() {
    let mut attrs = UnitAttrState::default();
    assert!(attrs.direct_birth_stand_pending.is_empty());
    attrs.mark_direct_birth_stand_pending(7, UnitBirthStandPending::default());
    assert_eq!(
        attrs.take_direct_birth_stand_pending(),
        vec![(7, UnitBirthStandPending::default())]
    );
}
