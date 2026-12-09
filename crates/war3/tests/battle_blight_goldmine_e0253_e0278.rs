//! E-0253 §3 ＋ E-0278 面⑦ `CreateBlightedGoldmine` 双体创建消费验收（UNIT-CREATE-W 纯消费
//! 写码窗，2026-12-09；对局线——零 REA job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 权威面＝`docs/evidence/e0253.md` 消费注记四（证据契约 C-GM-1..8）。
//! 验收输入/预期一律自下列在库证据机械解析（禁止手抄本实现输出）：
//! - 体字节：`evidence/raw/out-20261118143247-e0278c-melee25c-60lq.json` 首条
//!   `read_bytes 0x6f1dd900`（288 B；E-0278 面⑦，evidence_id `ev_43e3db40…`；LF 归一 sha256 钉）；
//! - 站点／槽／类型：`evidence/summaries/e0336e-uanim-ev6-static.txt` 的 `[PASS] F2-2` 行
//!   （E-0336 增补 UANIM-EV6 面②；LF 归一 sha256 钉）；
//! - JASS 用法：`evidence/summaries/ev-p2-melee71-closure.txt` 的 `BlightGoldMineForPlayerBJ`
//!   函数体（E-0253 §1 闭包；LF 归一 sha256 钉）。
//! 模型来源＝在库 raw 字节（零替身）；消费窗零 REA job。语料（`testdata/WarcraftIIIFrozenThrone`）
//! 缺席时 Game.dll 同址字节门 skip-with-reason 早退。

#![allow(dead_code)]

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use war3::pe::PeImage;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{
    TickExecCore, BASE_CREATE_SITE, BASE_MINE_ID, BASE_MINE_SLOT, BODY_BYTES, CALL_SITES_6F1DD900,
    HAUNTED_CREATE_SITE, HAUNTED_MINE_ID, HIDE_BASE_SITE, PLAYER_HANDLE_BASE, RAW_WINDOW_BYTES,
    VT_SLOT_HIDE,
};
use war3::world_entities::ScriptUnitFacts;
use war3::world_runtime::ai::{FOURCC_GOLD_MINE, FOURCC_HAUNTED_GOLD_MINE};
use war3::world_runtime::harvest::PLAYER_NEUTRAL_PASSIVE;
use war3::world_runtime::unit_anim::engine::creation;
use war3::world_runtime::unit_attrs::predicates::is_unit_hidden;
use war3::world_runtime::unit_attrs::UnitBoundaryEvent;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const RAW_E0278C: &str = "evidence/raw/out-20261118143247-e0278c-melee25c-60lq.json";
/// E-0278c raw LF 归一 sha256（43,212 B；首条＝`read_bytes 0x6f1dd900 288`）。
const RAW_SHA256_LF: &str = "b22993ff2a39db33832e8b25f0c7990045ecd7813b4d770ee6bc46b30a1a0eec";
/// 该条 evidence_id（E-0278 面⑦体字节读窗）。
const RAW_EVIDENCE_ID: &str = "ev_43e3db4036c5d7a45255262b7a7d46c9604efabc41a25efe8f5b63d3ab8a0ca2";
const EV6_STATIC: &str = "evidence/summaries/e0336e-uanim-ev6-static.txt";
/// EV6 静态摘要 LF 归一 sha256（e0336.md 增补 UANIM-EV6 登记值）。
const EV6_SHA256_LF: &str = "50ff93f7808886a9923c940d5ce3d93d4b5b9bd9dd901843247148d59199ce6e";
const CLOSURE: &str = "evidence/summaries/ev-p2-melee71-closure.txt";
/// melee71 闭包摘要 LF 归一 sha256（e0253.md §0 登记值）。
const CLOSURE_SHA256_LF: &str = "ca8f97ff990b1024fe9bfd28fb161b58a0e6fe6d76e41b27ef340188a79b2039";
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// 体字节内跳转落点（相对 `FUN_6f1dd900`）：玩家门过、基座空返 0 块、闹鬼矿非空、能力记录非空。
const OFF_PLAYER_OK: usize = 0x18;
const OFF_RET_ZERO: usize = 0x70;
const OFF_HAUNTED_OK: usize = 0x78;
const OFF_LINK_TAKEN: usize = 0x99;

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

fn read_repo(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// 取在库 raw 首条 `read_bytes 0x6f1dd900` 的 `bytes_hex`（输入须为去空白紧凑形；机械切串，零 JSON 依赖）。
fn raw_body_hex(compact: &str) -> &str {
    let marker = concat!(
        "\"address\":\"0x6f1dd900\",\"requested_bytes\":288,",
        "\"returned_bytes\":288,\"bytes_hex\":\""
    );
    let at = compact
        .find(marker)
        .unwrap_or_else(|| panic!("raw 缺 read_bytes 0x6f1dd900 288 条目"));
    compact[at + marker.len()..].split('"').next().unwrap()
}

/// 解 hex 串（长度须为偶数）。
fn unhex(s: &str) -> Vec<u8> {
    assert!(s.len() % 2 == 0, "hex 长度须为偶数：{s}");
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex 字节"))
        .collect()
}

fn slot_h(v: i32) -> Slot {
    Slot {
        kind: war3::jass::slot_kind::HANDLE,
        value: v,
    }
}

fn slot_r(v: f32) -> Slot {
    Slot {
        kind: war3::jass::slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

// ═══════════════════════════════════════════════════════════════════════
// 1. 体字节身份＋E8 站表＋字节门（raw＝期望；盘上 Game.dll 同址比对）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn raw_body_bytes_and_call_sites() {
    let raw = read_repo(RAW_E0278C);
    assert_eq!(
        sha256_lf(&raw),
        RAW_SHA256_LF,
        "E-0278c raw LF 归一 sha256 钉"
    );
    let text = String::from_utf8(raw).expect("raw 为 UTF-8");
    // raw 为缩进排版 JSON——去 ASCII 空白得紧凑形后切串（hex 串与键名内无空白）。
    let compact: String = text.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    assert!(compact.contains(&format!("\"evidence_id\":\"{RAW_EVIDENCE_ID}\"")));
    assert!(compact
        .contains("\"tool\":\"read_bytes\",\"args\":{\"address\":\"0x6f1dd900\",\"length\":288}"));
    assert!(compact.contains(&format!("\"sha256\":\"{GAME_DLL_SHA256}\"")));

    let body = unhex(raw_body_hex(&compact));
    assert_eq!(body.len(), RAW_WINDOW_BYTES, "读窗 288 B");
    let body = &body[..];

    // 体界：0xb4 起 cc×12 至邻体 0x6f1dd9c0。
    assert_eq!(BODY_BYTES, 0xb4);
    assert!(body[BODY_BYTES..0xc0].iter().all(|&b| b == 0xcc));

    // E8 站：体内 0xE8 字节恰 9 处，逐处 rel32 解码＝站表（站址＝指令地址）。
    let base_va = creation::FN_CREATE_BLIGHTED_GOLDMINE;
    let mut sites = Vec::new();
    for i in 0..BODY_BYTES {
        if body[i] == 0xe8 {
            let rel = i32::from_le_bytes([body[i + 1], body[i + 2], body[i + 3], body[i + 4]]);
            // 目标＝下一指令地址（站址+5）＋rel32。
            let next = base_va as i64 + i as i64 + 5;
            sites.push((base_va + i as u32, (next + rel as i64) as u32));
        }
    }
    let table: Vec<(u32, u32)> = CALL_SITES_6F1DD900
        .iter()
        .map(|&(site, target, _)| (site, target))
        .collect();
    assert_eq!(
        sites, table,
        "体内 E8 站全表（E-0336 EV6 F2-1：站①/站② 均落 FUN_6f630f20）"
    );
    assert_eq!(sites.len(), 9);
    assert!(
        !body[..BODY_BYTES].contains(&0xe9),
        "体内零 E9 字节（全直调形）"
    );
    assert_eq!(sites[2].1, creation::FN_CREATE_WRAPPER);
    assert_eq!(sites[3].1, creation::FN_CREATE_WRAPPER);

    // 字节门（期望＝raw 字节逐段，站址＋偏移）。
    let gates: [(usize, &str, &str); 9] = [
        (0x08, "玩家解析门 call FUN_6f1d03d0", "e8c32affff"),
        (
            0x0d,
            "null ⇒ pop edi; mov esp,ebp; pop ebp; ret（EAX=0）",
            "8bf885ff75055f8be55dc3",
        ),
        (
            0x18,
            "rad = FUN_6f0527e0(&rad, [ebp+0x14], 0x6fb5943c)",
            "8b55148d4dfc56683c94b56fe8b74ee7ff",
        ),
        (
            0x29,
            "站① 基座：push &rad/[ebp+0x10]/[ebp+0xc]；'ngol'；ecx=0xf",
            "8d45fcba6c6f676e50ff7510b90f000000ff750ce8de354500",
        ),
        (
            0x42,
            "基座空 ⇒ je 返 0 块；vt[0x84] 隐藏",
            "8bf085f674288b068bceff9084000000",
        ),
        (
            0x52,
            "站② 闹鬼矿：ecx=byte [edi+0x30]；同三栈参；'ugol'",
            "0fb64f308d45fc50ff7510ba6c6f6775ff750ce8b6354500",
        ),
        (
            0x6a,
            "闹鬼矿空 ⇒ 落返 0 块；非空 jne +8",
            "8bf885ff75085e33c05f8be55dc3",
        ),
        (
            0x78,
            "能力键链：键(0,0,1,1)→查记录(ecx=闹鬼矿)→非 0 则挂接(ecx=记录, 基座)",
            "6a016a016a006a00e81baf2d00508bcfe8b31a290085c07408568bc8e8f7962e00",
        ),
        (
            0x99,
            "句柄：FUN_6f1c3200→FUN_6f2651d0(table, 闹鬼矿, 0)→ret",
            "8b0d3842be6fe85c58feff6a00578bc8e8227808005e5f8be55dc3",
        ),
    ];
    for (off, what, want) in gates {
        let got = hex_str(&body[off..off + want.len() / 2]);
        assert_eq!(got, want, "字节门 +{off:#x}（{what}）");
    }

    // 站址与操作数解码（相对体首）。
    assert_eq!(BASE_CREATE_SITE - base_va, 0x3d);
    assert_eq!(HAUNTED_CREATE_SITE - base_va, 0x65);
    assert_eq!(HIDE_BASE_SITE - base_va, 0x4c);
    let u32_at =
        |off: usize| u32::from_le_bytes([body[off], body[off + 1], body[off + 2], body[off + 3]]);
    // mov edx,'ngol' / mov edx,'ugol' / mov ecx,0xf。
    assert_eq!(u32_at(0x2d), BASE_MINE_ID as u32);
    assert_eq!(u32_at(0x5e), HAUNTED_MINE_ID as u32);
    assert_eq!(u32_at(0x36), BASE_MINE_SLOT as u32);
    // call [eax+0x84]（ff 90 84 00 00 00）。
    assert_eq!(body[0x4c], 0xff);
    assert_eq!(body[0x4d], 0x90);
    assert_eq!(u32_at(0x4e), VT_SLOT_HIDE);
    // 条件跳转落点。
    let jz = |off: usize, rel: i8| base_va as usize + off + 2 + rel as usize;
    assert_eq!(jz(0x11, 0x05), base_va as usize + OFF_PLAYER_OK);
    assert_eq!(jz(0x46, 0x28), base_va as usize + OFF_RET_ZERO);
    assert_eq!(jz(0x6e, 0x08), base_va as usize + OFF_HAUNTED_OK);
    assert_eq!(jz(0x8f, 0x08), base_va as usize + OFF_LINK_TAKEN);
    assert_eq!(base_va as usize + OFF_RET_ZERO, 0x6f1d_d970);
    assert_eq!(
        body[OFF_RET_ZERO], 0x5e,
        "返 0 块＝pop esi; xor eax,eax; pop edi; …; ret"
    );

    // 单源对拍：raw 操作数 ≡ 既有 fourCC／槽常量。
    assert_eq!(BASE_MINE_ID, FOURCC_GOLD_MINE as i32);
    assert_eq!(HAUNTED_MINE_ID, FOURCC_HAUNTED_GOLD_MINE as i32);
    assert_eq!(BASE_MINE_SLOT, PLAYER_NEUTRAL_PASSIVE);
    assert_eq!(BASE_MINE_SLOT, 0xf);

    // 盘上 Game.dll 同址字节 ≡ raw（语料缺席 skip-with-reason）。
    let dll_path = Path::new(INSTALL).join("Game.dll");
    let Ok(bytes) = std::fs::read(&dll_path) else {
        eprintln!(
            "SKIP_ENV: {} 缺席，跳过 Game.dll 同址字节门",
            dll_path.display()
        );
        return;
    };
    assert_eq!(hex_str(&common::sha256(&bytes)), GAME_DLL_SHA256);
    let pe = PeImage::parse(&bytes).expect("PeImage::parse");
    let rva = pe.va_to_rva(base_va).expect("va_to_rva");
    assert_eq!(pe.read(rva, 0xc0).expect("pe.read"), &body[..0xc0]);
}

// ═══════════════════════════════════════════════════════════════════════
// 2. 摘要钉：EV6 F2-2 行＋melee71 闭包 BlightGoldMineForPlayerBJ
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn summary_pins_f2_2_and_jass_usage() {
    let ev6 = read_repo(EV6_STATIC);
    assert_eq!(
        sha256_lf(&ev6),
        EV6_SHA256_LF,
        "EV6 静态摘要 LF 归一 sha256 钉"
    );
    let ev6 = String::from_utf8(ev6).expect("utf8").replace('\r', "");
    let f2_2 = ev6
        .lines()
        .find(|l| l.starts_with("[PASS] F2-2 "))
        .unwrap_or_else(|| panic!("缺 F2-2 行"));
    assert_eq!(
        f2_2,
        "[PASS] F2-2 CreateBlightedGoldmine(0x6f1dd900) 先建 'ngol'(0x6f1dd93d, slot=0xf)+vt[0x84]隐藏，\
         再建 'ugol'(0x6f1dd965, slot=player)——两体均经 FUN_6f630f20"
    );
    for (needle, site) in [
        ("'ngol'(0x", BASE_CREATE_SITE),
        ("'ugol'(0x", HAUNTED_CREATE_SITE),
    ] {
        let at = f2_2.find(needle).unwrap();
        let tok = &f2_2[at + needle.len()..];
        let end = tok.find(|c: char| !c.is_ascii_hexdigit()).unwrap();
        let va = u32::from_str_radix(&tok[..end], 16).unwrap();
        assert_eq!(va, site, "{needle}…");
    }
    // 站址与 E-0336 包装站表前两项同源。
    assert_eq!(creation::WRAPPER_6F630F20_SITES[0].0, BASE_CREATE_SITE);
    assert_eq!(creation::WRAPPER_6F630F20_SITES[1].0, HAUNTED_CREATE_SITE);
    assert!(ev6.lines().any(|l| l.contains(
        "FUN_6f630f20: E8=['0x6f1dd93d', '0x6f1dd965', '0x6f1ddaeb', '0x6f1def2e', '0x6f2229ef']"
    )));

    let closure = read_repo(CLOSURE);
    assert_eq!(
        sha256_lf(&closure),
        CLOSURE_SHA256_LF,
        "闭包摘要 LF 归一 sha256 钉"
    );
    let closure = String::from_utf8(closure).expect("utf8").replace('\r', "");
    let start = closure
        .find("== function BlightGoldMineForPlayerBJ ==")
        .unwrap();
    let end = closure[start..].find("== function main ==").unwrap() + start;
    let body = &closure[start..end];
    let comment = "// Create a Haunted Gold Mine to replace the Gold Mine.";
    let create = "set newMine = CreateBlightedGoldmine(whichPlayer, mineX, mineY, bj_UNIT_FACING)";
    let set_gold = "call SetResourceAmount(newMine, mineGold)";
    let at_comment = body.find(comment).expect("BJ 注释原文");
    let at_create = body.find(create).expect("BJ CreateBlightedGoldmine 行");
    let at_set = body.find(set_gold).expect("BJ SetResourceAmount 行");
    assert!(at_comment < at_create && at_create < at_set);
    assert!(body.contains("if GetUnitTypeId(goldMine) != 'ngol' then"));
}

// ═══════════════════════════════════════════════════════════════════════
// 3. 产品：null 玩家零单位零请求；有效玩家＝隐藏基座＋闹鬼矿（返回体）
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn product_dual_body_null_player_and_valid() {
    let mut core = TickExecCore::new();

    // C-GM-1：玩家解析失败 ⇒ 返 0、零单位零动画请求零落世界。
    let null = core
        .try_call(
            "CreateBlightedGoldmine",
            &[slot_h(0), slot_r(-128.0), slot_r(256.0), slot_r(270.0)],
        )
        .expect("CreateBlightedGoldmine 在档")
        .value;
    assert_eq!(null, 0);
    assert!(core.units().is_empty());
    assert_eq!(core.world_unit_count(), 0);
    assert_eq!(core.world_store().len(), 0);
    assert!(core.unit_attrs().birth_stand_pending.is_empty());
    assert!(core.unit_attrs().events.is_empty());

    // 有效玩家槽 3。
    const SLOT: i32 = 3;
    let h = core
        .try_call(
            "CreateBlightedGoldmine",
            &[
                slot_h(PLAYER_HANDLE_BASE + SLOT),
                slot_r(-128.0),
                slot_r(256.0),
                slot_r(270.0),
            ],
        )
        .expect("CreateBlightedGoldmine")
        .value;
    assert_ne!(h, 0);

    // 恰两体：返回行＝闹鬼矿，另一行＝基座。
    let units = core.units();
    assert_eq!(units.len(), 2);
    let haunted = units.get(&h).expect("返回句柄有单位行");
    let (&base, base_rec) = units.iter().find(|(&k, _)| k != h).expect("基座行");
    assert_eq!(haunted.unit_id, HAUNTED_MINE_ID, "返回体＝'ugol'（站②）");
    assert_eq!(
        haunted.owner, SLOT,
        "闹鬼矿持有者＝调用者槽 byte [player+0x30]"
    );
    assert_eq!((haunted.x, haunted.y, haunted.face), (-128.0, 256.0, 270.0));
    assert!(!haunted.removed);
    assert_eq!(base_rec.unit_id, BASE_MINE_ID, "基座＝'ngol'（站①）");
    assert_eq!(base_rec.owner, BASE_MINE_SLOT, "基座持有者＝槽 0xf");
    assert_eq!(
        (base_rec.x, base_rec.y, base_rec.face),
        (-128.0, 256.0, 270.0),
        "两体同一 (x, y, rad) 三栈参"
    );
    assert!(base < h, "创建序＝引擎序：先基座后闹鬼矿");

    // C-GM-4：基座隐藏（vt[0x84] 同槽单源）；闹鬼矿未隐藏。
    assert!(is_unit_hidden(&core.unit_attrs(), base));
    assert!(!is_unit_hidden(&core.unit_attrs(), h));
    assert!(
        core.unit_attrs().record(h).is_none(),
        "闹鬼矿无单位属性记录"
    );
    let hides = core
        .unit_attrs()
        .events
        .iter()
        .filter(|e| matches!(e, UnitBoundaryEvent::ShowUnit { unit, show: false } if *unit == base))
        .count();
    assert_eq!(hides, 1, "基座恰一次 vt[0x84] 隐藏事件");
    assert!(core
        .unit_attrs()
        .events
        .iter()
        .all(|e| !matches!(&e, UnitBoundaryEvent::ShowUnit { unit, .. } if *unit == h)));

    // C-GM-4/6：两体均经包装 ⇒ 均入创建站。
    let pending: BTreeSet<i32> = core
        .unit_attrs()
        .birth_stand_pending
        .keys()
        .copied()
        .collect();
    assert_eq!(pending, BTreeSet::from([base, h]));

    // C-GM-7：能力键链未证——只登记两体配对，不建能力记录。
    assert_eq!(haunted.haunted_mine_base, Some(base));
    assert_eq!(base_rec.haunted_mine_base, None);
    assert!(haunted.abilities.is_empty() && base_rec.abilities.is_empty());

    // C-GM-8：native 读回返回体类型。
    let type_id = core
        .try_call("GetUnitTypeId", &[slot_h(h)])
        .expect("GetUnitTypeId")
        .value;
    assert_eq!(type_id, HAUNTED_MINE_ID);

    // 落世界边：两体各一条 ScriptUnit 实体（放置事实五域原值）。
    assert_eq!(core.world_unit_count(), 2);
    assert_eq!(core.world_store().len(), 2);
    assert_eq!(core.world_store().by_object(b"ngol").len(), 1);
    assert_eq!(core.world_store().by_object(b"ugol").len(), 1);
    let haunted_eid = core.world_entity_of(h).expect("闹鬼矿实体锚");
    let base_eid = core.world_entity_of(base).expect("基座实体锚");
    let facts = |eid| {
        core.world_store()
            .entity(eid)
            .and_then(|inst| inst.script_unit_facts().copied())
    };
    assert_eq!(
        facts(haunted_eid),
        Some(ScriptUnitFacts {
            handle: h,
            owner: SLOT,
            x: -128.0,
            y: 256.0,
            face: 270.0,
        })
    );
    assert_eq!(
        facts(base_eid),
        Some(ScriptUnitFacts {
            handle: base,
            owner: BASE_MINE_SLOT,
            x: -128.0,
            y: 256.0,
            face: 270.0,
        })
    );
}
