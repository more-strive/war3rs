//! E-0319 游戏缓存/同步存储/哈希表＋存档句柄序列化首批契约 H1–H6 验收套件
//! （2026-12-02 G2-W 纯消费写码窗；零 REA job、零 War3.exe 启动/attach）。
//!
//! 覆盖：
//! - E0：四份在档证据 LF SHA-256 钉值、`PASS=90 FAIL=0`、`family CACHE=45 HANDLE=77 TOTAL=122`、
//!   122 名册与 `NATIVE_TABLE` 三方机械互证、5 共享型 tag=2..6 对拍；
//! - H1/H2：两表隔离、null 句柄全静默、`parentKey==0` 桶查找早退、`childKey` 极值；
//! - H3：C 节真字节终核序列四型分表、缺省、`HaveSaved*`/`RemoveSaved*`/`FlushChild`/`FlushParent`、串域；
//! - H4/H5（见子模块 `handles`）：B/F1/F2 真字节向量、67 型跨类型覆盖与销毁防悬空、5 共享型 5×5 tag 矩阵与共存；
//! - H6：D 节向量、`InitGameCache("")→0`、同名复用、五型分表、`StoreUnit` 门、`SyncStored*` 落库与 E-0210 子码、
//!   `SaveGameCache`/`ReloadGameCachesFromDisk` 交界具名拒；
//! - 122＋5（`HaveSaved*`）名 JASS 桥空参全覆盖。

mod common;

#[path = "cache_hashtable_e0319/handles.rs"]
mod handles;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use war3::jass::{slot_kind, NATIVE_TABLE};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::cache_hashtable::{
    CacheBoundaryEvent, Hashtable, ScalarKind, ScalarValue, SharedHandleKind, SyncPayload,
    SyncStoreKind,
};

pub(crate) const SHA_STATIC_SUMMARY: &str =
    "2585141f5f16639bfd68eee610e4d593c838439c2d597f840fc104066047c6a0";
pub(crate) const SHA_EMU_SUMMARY: &str =
    "8610d14e11a2de9402fd0ad7536bf2235666697d07eb0fc8985c3c11b1b77ed9";
pub(crate) const SHA_STATIC_PROBE: &str =
    "b3aa08978b605213d6521bdc4013630c0934688e920ef76adab1b4baa14ef6e2";
pub(crate) const SHA_EMU_PROBE: &str =
    "ea07e266b8464c6a61cdf446a17baa1e67c1e41c962e52b1177deb6a81da7379";

pub(crate) const HAVE_SAVED_FIVE: [&str; 5] = [
    "HaveSavedBoolean",
    "HaveSavedHandle",
    "HaveSavedInteger",
    "HaveSavedReal",
    "HaveSavedString",
];

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub(crate) fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn hex32(d: &[u8; 32]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex32(&common::sha256(&lf))
}

pub(crate) fn slot_i(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

pub(crate) fn slot_r(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

pub(crate) fn slot_b(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

pub(crate) fn slot_h(v: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: v,
    }
}

pub(crate) fn slot_s(v: i32) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: v,
    }
}

pub(crate) fn slot_null() -> Slot {
    Slot { kind: 0, value: 0 }
}

/// 机械解析 `e0319-cache-hashtable-static.txt` §1 的 `[CACHE]` 45 名与 `[HANDLE]` 77 名。
pub(crate) fn parse_static_roster() -> (Vec<String>, Vec<String>) {
    let raw = read_evidence("evidence/summaries/e0319-cache-hashtable-static.txt");
    let text = String::from_utf8(raw).expect("static summary utf-8");
    let mut cache = Vec::new();
    let mut handle = Vec::new();
    let mut mode: Option<&str> = None;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("## 2 ") {
            break;
        }
        if t.starts_with("[CACHE]") {
            mode = Some("CACHE");
            continue;
        }
        if t.starts_with("[HANDLE]") {
            mode = Some("HANDLE");
            continue;
        }
        if let Some(m) = mode {
            if line.starts_with("    ") && t.contains("0x6f") {
                if let Some(name) = t.split_whitespace().next() {
                    match m {
                        "CACHE" => cache.push(name.to_string()),
                        "HANDLE" => handle.push(name.to_string()),
                        _ => {}
                    }
                }
            }
        }
    }
    (cache, handle)
}

/// 构造带固定字面量串表的 `TickExecCore`。
pub(crate) fn core_with_strings(strs: &[&str]) -> TickExecCore {
    let mut c = TickExecCore::new();
    c.set_literal_strings(&strs.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    c
}

#[test]
fn e0_evidence_pins_and_roster_alignment() {
    let st = read_evidence("evidence/summaries/e0319-cache-hashtable-static.txt");
    assert_eq!(sha256_lf(&st), SHA_STATIC_SUMMARY, "static summary sha256");
    let st_s = String::from_utf8_lossy(&st);
    assert!(
        st_s.contains("e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"),
        "static Game.dll sha256"
    );
    assert!(
        st_s.contains("487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"),
        "static War3.exe sha256"
    );
    assert!(st_s.contains("family CACHE=45  HANDLE=77  TOTAL=122"));
    assert!(st_s.contains("122 名在 common.j 缺失声明: 0 []"));

    let em = read_evidence("evidence/summaries/e0319-cache-hashtable-emu.txt");
    assert_eq!(sha256_lf(&em), SHA_EMU_SUMMARY, "emu summary sha256");
    let em_s = String::from_utf8_lossy(&em);
    assert!(em_s.contains("PASS=90 FAIL=0"), "emu PASS=90 FAIL=0");

    assert_eq!(
        sha256_lf(&read_evidence(
            "evidence/parsers/probe_e0319_cache_hashtable_static.py"
        )),
        SHA_STATIC_PROBE,
        "static probe sha256"
    );
    assert_eq!(
        sha256_lf(&read_evidence(
            "evidence/parsers/probe_e0319_cache_hashtable_emu.py"
        )),
        SHA_EMU_PROBE,
        "emu probe sha256"
    );

    // 122 名册与 NATIVE_TABLE 逐名对齐。
    let (cache, handle) = parse_static_roster();
    assert_eq!(cache.len(), 45);
    assert_eq!(handle.len(), 77);
    let table: BTreeSet<&str> = NATIVE_TABLE.iter().map(|n| n.name).collect();
    for name in cache.iter().chain(handle.iter()) {
        assert!(
            table.contains(name.as_str()),
            "missing in NATIVE_TABLE: {name}"
        );
    }
    for name in HAVE_SAVED_FIVE {
        assert!(
            table.contains(name),
            "HaveSaved missing in NATIVE_TABLE: {name}"
        );
    }

    // emu §A2 实测 5 共享型 tag 逐一核对。
    let expected_tags = [
        ("SaveTextTagHandle", SharedHandleKind::TextTag, 2),
        ("SaveLightningHandle", SharedHandleKind::Lightning, 3),
        ("SaveImageHandle", SharedHandleKind::Image, 4),
        ("SaveUbersplatHandle", SharedHandleKind::Ubersplat, 5),
        ("SaveFogStateHandle", SharedHandleKind::FogState, 6),
    ];
    for (save_name, kind, tag) in expected_tags {
        assert_eq!(kind.tag(), tag);
        let needle = format!("tag={tag} log=('{save_name}', {tag},");
        assert!(em_s.contains(&needle), "emu A2 missing {needle}");
    }
}

#[test]
fn h1_h2_hashtable_isolation_null_and_parent_zero() {
    let mut c = core_with_strings(&["", "alpha", "beta"]);
    let ht1 = c.try_call("InitHashtable", &[]).unwrap().value;
    let ht2 = c.try_call("InitHashtable", &[]).unwrap().value;
    assert_ne!(ht1, 0);
    assert_ne!(ht2, 0);
    assert_ne!(ht1, ht2);

    // 两表隔离。
    c.try_call(
        "SaveInteger",
        &[slot_h(ht1), slot_i(10), slot_i(1), slot_i(111)],
    )
    .unwrap();
    c.try_call(
        "SaveInteger",
        &[slot_h(ht2), slot_i(10), slot_i(1), slot_i(222)],
    )
    .unwrap();
    assert_eq!(
        c.try_call("LoadInteger", &[slot_h(ht1), slot_i(10), slot_i(1)])
            .unwrap()
            .value,
        111
    );
    assert_eq!(
        c.try_call("LoadInteger", &[slot_h(ht2), slot_i(10), slot_i(1)])
            .unwrap()
            .value,
        222
    );

    // null 句柄整链静默。
    let nul = slot_h(0);
    c.try_call("SaveInteger", &[nul, slot_i(1), slot_i(2), slot_i(99)])
        .unwrap();
    c.try_call("SaveReal", &[nul, slot_i(1), slot_i(2), slot_r(3.5)])
        .unwrap();
    c.try_call("SaveBoolean", &[nul, slot_i(1), slot_i(2), slot_b(true)])
        .unwrap();
    assert_eq!(
        c.try_call("SaveStr", &[nul, slot_i(1), slot_i(2), slot_s(1)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("LoadInteger", &[nul, slot_i(1), slot_i(2)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("LoadReal", &[nul, slot_i(1), slot_i(2)])
            .unwrap()
            .value,
        0.0f32.to_bits() as i32
    );
    assert_eq!(
        c.try_call("LoadBoolean", &[nul, slot_i(1), slot_i(2)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("LoadStr", &[nul, slot_i(1), slot_i(2)]).unwrap(),
        slot_s(0)
    );
    for hname in HAVE_SAVED_FIVE {
        assert_eq!(
            c.try_call(hname, &[nul, slot_i(1), slot_i(2)])
                .unwrap()
                .value,
            0,
            "{hname} on null"
        );
    }

    // parentKey == 0 桶查找早退（6f215230）。
    c.try_call(
        "SaveInteger",
        &[slot_h(ht1), slot_i(0), slot_i(7), slot_i(55)],
    )
    .unwrap();
    assert_eq!(
        c.try_call("SaveStr", &[slot_h(ht1), slot_i(0), slot_i(7), slot_s(1)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("LoadInteger", &[slot_h(ht1), slot_i(0), slot_i(7)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("HaveSavedInteger", &[slot_h(ht1), slot_i(0), slot_i(7)])
            .unwrap()
            .value,
        0
    );

    // childKey 取 0 / 负 / i32 极值均正常。
    for ck in [0, -1, i32::MIN, i32::MAX] {
        let val = ck.wrapping_add(3);
        c.try_call(
            "SaveInteger",
            &[slot_h(ht1), slot_i(-42), slot_i(ck), slot_i(val)],
        )
        .unwrap();
        assert_eq!(
            c.try_call("LoadInteger", &[slot_h(ht1), slot_i(-42), slot_i(ck)])
                .unwrap()
                .value,
            val
        );
    }
}

#[test]
fn h3_scalar_four_tables_flushes_and_string_domain() {
    // 1. 重放 C 节真字节终核序列（四型互异）。
    let writers: Vec<u32> = ScalarKind::ALL
        .iter()
        .map(|k| k.final_writer_va())
        .collect();
    assert_eq!(
        writers,
        vec![0x6f22_c2b0, 0x6f22_c7c0, 0x6f22_cab0, 0x6f22_cd80]
    );
    let mut model = Hashtable::new(0x0AAA);
    assert!(model.save_scalar(
        ScalarKind::Boolean,
        0x0BBB,
        0x0BBB,
        ScalarValue::Boolean(true)
    ));
    assert!(model.save_scalar(
        ScalarKind::Integer,
        0x0BBB,
        0x0BBB,
        ScalarValue::Integer(0x1234)
    ));
    assert!(model.save_scalar(
        ScalarKind::Real,
        0x0BBB,
        0x0BBB,
        ScalarValue::Real(f32::from_bits(0x1234))
    ));
    assert!(model.save_scalar(ScalarKind::Str, 0x0BBB, 0x0BBB, ScalarValue::Str("s1234")));
    for k in ScalarKind::ALL {
        assert!(model.have_scalar(k, 0x0BBB, 0x0BBB));
    }

    // 2. 经 JASS 桥同 (parent, child) 写四标量互不串槽。
    let mut c = core_with_strings(&["", "hello", "world"]);
    let ht = c.try_call("InitHashtable", &[]).unwrap().value;
    let (p, ck) = (0x0BBB, 0x0BBB);

    // 缺省读数。
    assert_eq!(
        c.try_call("LoadBoolean", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("LoadInteger", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("LoadReal", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        0.0f32.to_bits() as i32
    );
    assert_eq!(
        c.try_call("LoadStr", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap(),
        slot_s(0)
    );

    c.try_call(
        "SaveBoolean",
        &[slot_h(ht), slot_i(p), slot_i(ck), slot_b(true)],
    )
    .unwrap();
    c.try_call(
        "SaveInteger",
        &[slot_h(ht), slot_i(p), slot_i(ck), slot_i(0x1234)],
    )
    .unwrap();
    c.try_call(
        "SaveReal",
        &[slot_h(ht), slot_i(p), slot_i(ck), slot_r(6.25)],
    )
    .unwrap();
    assert_eq!(
        c.try_call("SaveStr", &[slot_h(ht), slot_i(p), slot_i(ck), slot_s(1)])
            .unwrap()
            .value,
        1
    );

    assert_eq!(
        c.try_call("LoadBoolean", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        c.try_call("LoadInteger", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        0x1234
    );
    assert_eq!(
        f32::from_bits(
            c.try_call("LoadReal", &[slot_h(ht), slot_i(p), slot_i(ck)])
                .unwrap()
                .value as u32
        ),
        6.25
    );
    assert_eq!(
        c.try_call("LoadStr", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap(),
        slot_s(1)
    );

    // HaveSaved* 精确分表；句柄尚未写故 HaveSavedHandle=false。
    assert_eq!(
        c.try_call("HaveSavedBoolean", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        c.try_call("HaveSavedInteger", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        c.try_call("HaveSavedReal", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        c.try_call("HaveSavedString", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        c.try_call("HaveSavedHandle", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        0
    );

    // RemoveSavedInteger 只删 Integer 不伤其余三型。
    c.try_call("RemoveSavedInteger", &[slot_h(ht), slot_i(p), slot_i(ck)])
        .unwrap();
    assert_eq!(
        c.try_call("HaveSavedInteger", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("HaveSavedBoolean", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        c.try_call("HaveSavedReal", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        c.try_call("HaveSavedString", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        1
    );

    // FlushChildHashtable(ht, p) 清该 parent 全部子键（含句柄表），不伤 parent=200。
    let tm = c.try_call("CreateTimer", &[]).unwrap().value;
    c.try_call(
        "SaveTimerHandle",
        &[slot_h(ht), slot_i(p), slot_i(ck), slot_h(tm)],
    )
    .unwrap();
    assert_eq!(
        c.try_call("HaveSavedHandle", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        1
    );
    c.try_call(
        "SaveInteger",
        &[slot_h(ht), slot_i(200), slot_i(ck), slot_i(77)],
    )
    .unwrap();
    c.try_call(
        "SaveInteger",
        &[slot_h(ht), slot_i(200), slot_i(99), slot_i(88)],
    )
    .unwrap();
    c.try_call("FlushChildHashtable", &[slot_h(ht), slot_i(p)])
        .unwrap();
    assert_eq!(
        c.try_call("HaveSavedBoolean", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("HaveSavedHandle", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("HaveSavedString", &[slot_h(ht), slot_i(p), slot_i(ck)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("LoadInteger", &[slot_h(ht), slot_i(200), slot_i(ck)])
            .unwrap()
            .value,
        77
    );

    // FlushParentHashtable(ht, ck) 清所有 parent 下 childKey=ck，保留 childKey=99。
    c.try_call(
        "SaveInteger",
        &[slot_h(ht), slot_i(300), slot_i(ck), slot_i(66)],
    )
    .unwrap();
    c.try_call("FlushParentHashtable", &[slot_h(ht), slot_i(ck)])
        .unwrap();
    assert_eq!(
        c.try_call("HaveSavedInteger", &[slot_h(ht), slot_i(200), slot_i(ck)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("HaveSavedInteger", &[slot_h(ht), slot_i(300), slot_i(ck)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("LoadInteger", &[slot_h(ht), slot_i(200), slot_i(99)])
            .unwrap()
            .value,
        88
    );

    // 串域边界：null 串按空串写；运行期串 id（超出字面量表）结构化拒。
    assert_eq!(
        c.try_call("SaveStr", &[slot_h(ht), slot_i(1), slot_i(1), slot_null()])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        c.try_call("LoadStr", &[slot_h(ht), slot_i(1), slot_i(1)])
            .unwrap(),
        slot_s(0)
    );
    let err = c
        .try_call("SaveStr", &[slot_h(ht), slot_i(1), slot_i(2), slot_s(999)])
        .unwrap_err();
    assert!(err.what.contains("运行期串"), "unexpected err: {:?}", err);
    // 非字面量内容经 LoadStr 读回须结构化拒（串池 intern 通道未达桥）。
    c.cache_hashtable_mut()
        .hashtable_mut(ht)
        .unwrap()
        .save_scalar(ScalarKind::Str, 1, 9, ScalarValue::Str("not_in_literals"));
    let err2 = c
        .try_call("LoadStr", &[slot_h(ht), slot_i(1), slot_i(9)])
        .unwrap_err();
    assert!(
        err2.what.contains("字面量串表"),
        "unexpected err2: {:?}",
        err2
    );
}

#[test]
fn h6_gamecache_sync_and_boundary() {
    let mut c = core_with_strings(&[
        "", "camp.w3v", "mission1", "mission2", "key1", "key2", "val_str",
    ]);

    // InitGameCache("") -> null；同名复用。
    assert_eq!(c.try_call("InitGameCache", &[slot_s(0)]).unwrap().value, 0);
    assert_eq!(
        c.try_call("InitGameCache", &[slot_null()]).unwrap().value,
        0
    );
    let gc1 = c.try_call("InitGameCache", &[slot_s(1)]).unwrap().value;
    let gc2 = c.try_call("InitGameCache", &[slot_s(1)]).unwrap().value;
    assert_ne!(gc1, 0);
    assert_eq!(gc1, gc2, "same name reuses handle");

    // D 节真字节向量：StoreInteger(gc, "mission1", "key1", 42) + null 静默。
    c.try_call(
        "StoreInteger",
        &[slot_h(gc1), slot_s(2), slot_s(4), slot_i(42)],
    )
    .unwrap();
    c.try_call(
        "StoreInteger",
        &[slot_h(0), slot_s(2), slot_s(4), slot_i(99)],
    )
    .unwrap();
    assert_eq!(
        c.try_call("GetStoredInteger", &[slot_h(gc1), slot_s(2), slot_s(4)])
            .unwrap()
            .value,
        42
    );
    assert_eq!(
        c.try_call("GetStoredInteger", &[slot_h(0), slot_s(2), slot_s(4)])
            .unwrap()
            .value,
        0
    );

    // 五型分表同 (mission1, key1) 互不覆盖。
    c.try_call(
        "StoreBoolean",
        &[slot_h(gc1), slot_s(2), slot_s(4), slot_b(true)],
    )
    .unwrap();
    c.try_call(
        "StoreReal",
        &[slot_h(gc1), slot_s(2), slot_s(4), slot_r(2.5)],
    )
    .unwrap();
    assert_eq!(
        c.try_call(
            "StoreString",
            &[slot_h(gc1), slot_s(2), slot_s(4), slot_s(6)]
        )
        .unwrap()
        .value,
        1
    );
    let u = c
        .try_call(
            "CreateUnit",
            &[
                slot_h(war3::script_runtime::tick_exec::PLAYER_HANDLE_BASE),
                slot_i(u32::from_be_bytes(*b"hfoo") as i32),
                slot_r(0.0),
                slot_r(0.0),
                slot_r(0.0),
            ],
        )
        .unwrap()
        .value;
    assert_eq!(
        c.try_call("StoreUnit", &[slot_h(gc1), slot_s(2), slot_s(4), slot_h(u)])
            .unwrap()
            .value,
        1
    );
    // 死句柄 StoreUnit 被存活门拒（不覆盖已存）。
    assert_eq!(
        c.try_call(
            "StoreUnit",
            &[slot_h(gc1), slot_s(2), slot_s(5), slot_h(0x1234_5678)]
        )
        .unwrap()
        .value,
        0
    );
    assert_eq!(
        c.try_call("HaveStoredUnit", &[slot_h(gc1), slot_s(2), slot_s(5)])
            .unwrap()
            .value,
        0
    );
    // RemoveUnit 后 StoreUnit 亦被门拒。
    c.try_call("RemoveUnit", &[slot_h(u)]).unwrap();
    assert_eq!(
        c.try_call("StoreUnit", &[slot_h(gc1), slot_s(2), slot_s(5), slot_h(u)])
            .unwrap()
            .value,
        0
    );

    // 读回与 HaveStored*。
    assert_eq!(
        c.try_call("GetStoredBoolean", &[slot_h(gc1), slot_s(2), slot_s(4)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        c.try_call("GetStoredInteger", &[slot_h(gc1), slot_s(2), slot_s(4)])
            .unwrap()
            .value,
        42
    );
    assert_eq!(
        f32::from_bits(
            c.try_call("GetStoredReal", &[slot_h(gc1), slot_s(2), slot_s(4)])
                .unwrap()
                .value as u32
        ),
        2.5
    );
    assert_eq!(
        c.try_call("GetStoredString", &[slot_h(gc1), slot_s(2), slot_s(4)])
            .unwrap(),
        slot_s(6)
    );
    for h in [
        "HaveStoredBoolean",
        "HaveStoredInteger",
        "HaveStoredReal",
        "HaveStoredString",
        "HaveStoredUnit",
    ] {
        assert_eq!(
            c.try_call(h, &[slot_h(gc1), slot_s(2), slot_s(4)])
                .unwrap()
                .value,
            1,
            "{h}"
        );
    }

    // FlushStoredInteger 只清 Integer；FlushStoredMission 清 mission1 保留 mission2。
    c.try_call(
        "StoreInteger",
        &[slot_h(gc1), slot_s(3), slot_s(4), slot_i(7)],
    )
    .unwrap();
    c.try_call("FlushStoredInteger", &[slot_h(gc1), slot_s(2), slot_s(4)])
        .unwrap();
    assert_eq!(
        c.try_call("HaveStoredInteger", &[slot_h(gc1), slot_s(2), slot_s(4)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("HaveStoredString", &[slot_h(gc1), slot_s(2), slot_s(4)])
            .unwrap()
            .value,
        1
    );
    c.try_call("FlushStoredMission", &[slot_h(gc1), slot_s(2)])
        .unwrap();
    assert_eq!(
        c.try_call("HaveStoredString", &[slot_h(gc1), slot_s(2), slot_s(4)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("GetStoredInteger", &[slot_h(gc1), slot_s(3), slot_s(4)])
            .unwrap()
            .value,
        7
    );

    // SyncStored*（三参 (Hgamecache;SS)V）：先 Store 五型后 Sync，本地存量完好＋入 E-0210 Store 队；
    // 未存键 Sync 不污染本地表、走 E-0210 Clear 子码（0xa0070..0xa0074）。
    let u2 = c
        .try_call(
            "CreateUnit",
            &[
                slot_h(war3::script_runtime::tick_exec::PLAYER_HANDLE_BASE),
                slot_i(u32::from_be_bytes(*b"hfoo") as i32),
                slot_r(1.0),
                slot_r(2.0),
                slot_r(0.0),
            ],
        )
        .unwrap()
        .value;
    c.try_call(
        "StoreBoolean",
        &[slot_h(gc1), slot_s(2), slot_s(5), slot_b(true)],
    )
    .unwrap();
    c.try_call(
        "StoreInteger",
        &[slot_h(gc1), slot_s(2), slot_s(5), slot_i(99)],
    )
    .unwrap();
    c.try_call(
        "StoreReal",
        &[slot_h(gc1), slot_s(2), slot_s(5), slot_r(4.5)],
    )
    .unwrap();
    c.try_call(
        "StoreString",
        &[slot_h(gc1), slot_s(2), slot_s(5), slot_s(6)],
    )
    .unwrap();
    assert_eq!(
        c.try_call(
            "StoreUnit",
            &[slot_h(gc1), slot_s(2), slot_s(5), slot_h(u2)]
        )
        .unwrap()
        .value,
        1
    );
    // 即使此后单位移除，SyncStoredUnit 入口 call 表无 0x6f1d1550，仍读存量入队。
    c.try_call("RemoveUnit", &[slot_h(u2)]).unwrap();

    c.try_call("SyncStoredBoolean", &[slot_h(gc1), slot_s(2), slot_s(5)])
        .unwrap();
    c.try_call("SyncStoredInteger", &[slot_h(gc1), slot_s(2), slot_s(5)])
        .unwrap();
    c.try_call("SyncStoredReal", &[slot_h(gc1), slot_s(2), slot_s(5)])
        .unwrap();
    c.try_call("SyncStoredString", &[slot_h(gc1), slot_s(2), slot_s(5)])
        .unwrap();
    c.try_call("SyncStoredUnit", &[slot_h(gc1), slot_s(2), slot_s(5)])
        .unwrap();
    // 未存键 SyncStoredInteger：不污染本地表、走 Clear 子码 0xa0070。
    c.try_call("SyncStoredInteger", &[slot_h(gc1), slot_s(3), slot_s(5)])
        .unwrap();
    assert_eq!(
        c.try_call("HaveStoredInteger", &[slot_h(gc1), slot_s(3), slot_s(5)])
            .unwrap()
            .value,
        0
    );
    // 原已存值未被 Sync 覆写。
    assert_eq!(
        c.try_call("GetStoredInteger", &[slot_h(gc1), slot_s(2), slot_s(5)])
            .unwrap()
            .value,
        99
    );

    let outbox = c.cache_hashtable_mut().take_sync_outbox();
    assert_eq!(outbox.len(), 6);
    let got_subcodes: Vec<(SyncStoreKind, u32, bool)> = outbox
        .iter()
        .map(|r| (r.kind, r.subcode, r.had_stored))
        .collect();
    assert_eq!(
        got_subcodes,
        vec![
            (SyncStoreKind::Boolean, 0xA006D, true),
            (SyncStoreKind::Integer, 0xA006B, true),
            (SyncStoreKind::Real, 0xA006C, true),
            (SyncStoreKind::Str, 0xA006F, true),
            (SyncStoreKind::Unit, 0xA006E, true),
            (SyncStoreKind::Integer, 0xA0070, false),
        ]
    );
    assert_eq!(outbox[0].cache_name, "camp.w3v");
    assert_eq!(outbox[0].mission_key, "mission1");
    assert_eq!(outbox[0].key, "key2");
    assert_eq!(outbox[1].payload, SyncPayload::Integer(99));
    assert_eq!(outbox[3].payload, SyncPayload::Str("val_str".to_string()));
    assert_eq!(outbox[4].payload, SyncPayload::Unit(u2));

    // FlushGameCache 清空整张表。
    c.try_call("FlushGameCache", &[slot_h(gc1)]).unwrap();
    assert_eq!(
        c.try_call("HaveStoredInteger", &[slot_h(gc1), slot_s(3), slot_s(4)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("HaveStoredUnit", &[slot_h(gc1), slot_s(2), slot_s(5)])
            .unwrap()
            .value,
        0
    );

    // SaveGameCache / ReloadGameCachesFromDisk（E-0319 增补 JGAP-EV Q8 全体消费＋
    // Q8B-EV2 §④ 拒因全形注记升级）：解析过/门过（缺省会话＝单机非在局）→交界事件
    // ＋具名结构化拒（非 TableUnsupported）。SaveGameCache 缺省会话过核内两门（本会话
    // 非在局非联机）→拒因＝第三门 FUN_6f214220 起深体沿留（核内门 abort 面见
    // q8b_ev2_save_cache_kernel_front_gates）；Reload 拒因锚＝重载核 FUN_6f21a330。
    let e1 = c.try_call("SaveGameCache", &[slot_h(gc1)]).unwrap_err();
    assert!(!e1.what.contains("实现体未取证"));
    assert!(e1.what.contains("E-0319"));
    let e2 = c.try_call("ReloadGameCachesFromDisk", &[]).unwrap_err();
    assert!(!e2.what.contains("实现体未取证"));
    assert!(
        e2.what.contains("FUN_6f21a330"),
        "拒因锚＝重载核：{}",
        e2.what
    );
    let evs = c.cache_hashtable_mut().take_boundary_events();
    assert_eq!(
        evs,
        vec![
            CacheBoundaryEvent::SaveGameCache {
                cache_name: "camp.w3v".to_string()
            },
            CacheBoundaryEvent::ReloadGameCachesFromDisk,
        ]
    );
}

#[test]
fn all_122_plus_5_natives_armed_on_bridge() {
    let (cache, handle) = parse_static_roster();
    let mut names: Vec<String> = cache.into_iter().chain(handle).collect();
    names.extend(HAVE_SAVED_FIVE.iter().map(|s| s.to_string()));
    assert_eq!(names.len(), 127);

    let mut c = TickExecCore::new();
    let mut ok = 0usize;
    let mut rejected = BTreeMap::new();
    for name in &names {
        match c.try_call(name, &[]) {
            Ok(_) => ok += 1,
            Err(e) => {
                assert!(
                    !e.what.contains("实现体未取证") && !e.what.contains("仅 AI 块注册"),
                    "{name} fell through to TableUnsupported: {:?}",
                    e
                );
                rejected.insert(name.clone(), e.what);
            }
        }
    }
    assert_eq!(
        ok, 126,
        "126 Ok + 1 boundary reject（Q8B：SaveGameCache 空参＝解析 null→静默 false，E-0319 增补 JGAP-EV Q8 全体）；got rejected={:?}",
        rejected
    );
    let rej_keys: BTreeSet<&str> = rejected.keys().map(String::as_str).collect();
    assert_eq!(
        rej_keys,
        BTreeSet::from(["ReloadGameCachesFromDisk"]),
        "Reload 空参＝缺省会话（单机非录像）门过→重载核深体沿留拒"
    );
}

// ===== Q8B：存读档交界（E-0319 增补 JGAP-EV Q8 消费，2026-12-07 R148 窗）=====

/// §Q8「存读档交界」消费验收：门体/两全体 disasm 机械转录核＋七站 containment
/// （站址∈(入口, 次入口)，natives 表机械解析）＋门组合向量＋早退臂行为
/// （SaveGameCache 解析 null→false 零交界；Reload 门不过→false 零交界；门过→交界＋拒）。
/// 预期值全部机械解析自两在档摘要，不手抄。
#[test]
fn q8b_saveload_gate_stations_and_early_exits() {
    use war3::world_runtime::misc_ui_flow::flow_save::{disk_io_gate, DISK_IO_GATE_SITES};

    // 双锚：两在档摘要 blob（LF 归一）sha256。
    let q8 = read_evidence("evidence/summaries/jgap-ev-static.txt");
    assert_eq!(
        sha256_lf(&q8),
        "73eda1d1a9799fa5b0e411bfe6401a29635a258ac07ce0aaf4224a2a956e0439",
        "jgap-ev-static §Q8 摘要 sha256（R134 消费注记一同锚）"
    );
    let natives_raw = read_evidence("evidence/summaries/e0211-natives.txt");
    assert_eq!(
        sha256_lf(&natives_raw),
        "52d802dbab617bec11640ace534917a41c76f15cb20166c6c3841f82886e724c",
        "e0211-natives 表 sha256"
    );

    let q8s = String::from_utf8_lossy(&q8);
    // 门体 10 条全体逐行转录核（listing＝oracle；两门 test/jne 同目标→mov eax,1）。
    let gate_listing: Vec<String> = q8s
        .lines()
        .skip_while(|l| !l.contains("0x6f1da950: call 0x6f30e910"))
        .take(10)
        .map(|l| l.trim().to_string())
        .collect();
    assert_eq!(
        gate_listing,
        [
            "0x6f1da950: call 0x6f30e910",
            "0x6f1da955: test eax, eax",
            "0x6f1da957: jne 0x6f1da968",
            "0x6f1da959: call 0x6f30e9a0",
            "0x6f1da95e: test eax, eax",
            "0x6f1da960: jne 0x6f1da968",
            "0x6f1da962: mov eax, 1",
            "0x6f1da967: ret",
            "0x6f1da968: xor eax, eax",
            "0x6f1da96a: ret",
        ],
        "FUN_6f1da950 全体 10 条（E-0319 未决⑤定性勘正＝门体非存/读档本体）"
    );
    // 组合向量（转录自上列：任一门非零→0，双零→1）。
    assert_eq!(
        (
            disk_io_gate(false, false),
            disk_io_gate(true, false),
            disk_io_gate(false, true),
            disk_io_gate(true, true),
        ),
        (true, false, false, false),
        "disk_io_gate＝!(单机门∨录像门)"
    );

    // 七站清单行 → DISK_IO_GATE_SITES 站址逐一对拍。
    let station_line = q8s
        .lines()
        .find(|l| l.contains("E8 调用者 7 站"))
        .expect("§Q8 门共享面行");
    let mut stations = Vec::new();
    let mut rest = station_line;
    while let Some(p) = rest.find("'0x") {
        let tail = &rest[p + 1..];
        let end = tail.find('\'').expect("站址闭合引号");
        stations.push(tail[..end].to_string());
        rest = &tail[end + 1..];
    }
    assert_eq!(stations.len(), 7, "七站清单行恰 7 站");
    for (i, s) in stations.iter().enumerate() {
        assert_eq!(
            format!("{:#x}", DISK_IO_GATE_SITES[i].2),
            *s,
            "站 {s} 与 DISK_IO_GATE_SITES 第 {i} 项对拍"
        );
    }

    // 七站 containment：natives 表（Game.dll 引擎行块）机械解析，站址∈(入口, 次入口)。
    let nat = String::from_utf8_lossy(&natives_raw);
    let mut rows: Vec<(u32, &str)> = Vec::new();
    for line in nat.lines() {
        let mut it = line.trim_start().split_whitespace();
        if it.next().and_then(|v| v.parse::<u32>().ok()).is_none() {
            continue;
        }
        let reg = it.next();
        let name = it.next();
        let fn_va = it.next();
        let (Some(_reg), Some(name), Some(fn_va)) = (reg, name, fn_va) else {
            continue;
        };
        let Some(fn_va) = fn_va
            .strip_prefix("0x")
            .and_then(|v| u32::from_str_radix(v, 16).ok())
        else {
            continue;
        };
        if (0x6f10_0000..0x6f70_0000).contains(&fn_va) {
            rows.push((fn_va, name));
        }
    }
    rows.sort_unstable();
    assert!(rows.len() > 500, "引擎行块机械解析行数下界");
    for &(name, entry, station, _off) in DISK_IO_GATE_SITES.iter() {
        let idx = rows
            .binary_search_by_key(&entry, |r| r.0)
            .unwrap_or_else(|_| panic!("{name} 入口 {entry:#x} 应在表"));
        assert_eq!(rows[idx].1, name, "入口名对拍");
        let next = rows.get(idx + 1).map(|r| r.0).unwrap_or(u32::MAX);
        assert!(
            station > entry && station < next,
            "{name} 站 {station:#x} ∈ ({entry:#x}, {next:#x})"
        );
    }
    // SaveGameCache 0x6f1f3790 在表但零站（其体不经共享门——写档核头站自带门链
    // FUN_6f30e9a0/FUN_6f30e910＝Q8B-EV2 §④ CACHE_KERNEL_GATE_CHAIN）。
    let sc = rows
        .binary_search_by_key(&0x6f1f_3790, |r| r.0)
        .expect("SaveGameCache 入口应在表");
    assert_eq!(rows[sc].1, "SaveGameCache");
    assert!(!DISK_IO_GATE_SITES.iter().any(|s| s.0 == "SaveGameCache"));

    // reload／SaveGameCache 两全体关键行转录核（Q8 全体 listing）。
    for anchor in [
        "0x6f1f2c47: call 0x6f1da950",
        "0x6f1f2c4c: test eax, eax",
        "0x6f1f2c5c: jmp 0x6f226c50",
        "0x6f1f3796: call 0x6f1cf890",
        "0x6f1f379d: jne 0x6f1f37a1",
        "0x6f1f37af: jmp 0x6f2293b0",
    ] {
        assert!(q8s.contains(anchor), "全体关键行：{anchor}");
    }

    // 早退臂行为：SaveGameCache 解析 null→false 零交界（pop ebp; ret eax=0）。
    let mut c = TickExecCore::new();
    let ok0 = c
        .try_call("SaveGameCache", &[])
        .expect("解析 null 返 false");
    assert_eq!(ok0.value, 0);
    assert!(
        c.cache_hashtable_mut().take_boundary_events().is_empty(),
        "解析 null 零交界事件"
    );
    // Reload 门不过（multiplayer 承载 FUN_6f30e910≠0）→false、零交界。
    c.set_multiplayer(true);
    let ok1 = c
        .try_call("ReloadGameCachesFromDisk", &[])
        .expect("单机门不过返 false");
    assert_eq!(ok1.value, 0);
    assert!(
        c.cache_hashtable_mut().take_boundary_events().is_empty(),
        "单机门不过零交界事件"
    );
    // 录像门支（replay 承载 FUN_6f30e9a0≠0）同面。
    c.set_multiplayer(false);
    c.set_replay(true);
    let ok2 = c
        .try_call("ReloadGameCachesFromDisk", &[])
        .expect("录像门不过返 false");
    assert_eq!(ok2.value, 0);
    assert!(c.cache_hashtable_mut().take_boundary_events().is_empty());
    // 门过（缺省单机非录像）→交界事件＋具名拒（重载核 FUN_6f21a330(1) 深体沿留）。
    c.set_replay(false);
    let e = c.try_call("ReloadGameCachesFromDisk", &[]).unwrap_err();
    assert!(e.what.contains("FUN_6f21a330"), "拒因锚定重载核");
    assert_eq!(
        c.cache_hashtable_mut().take_boundary_events(),
        vec![CacheBoundaryEvent::ReloadGameCachesFromDisk]
    );
}

// ===== Q8B-EV2（E-0319 增补 Q8B-EV2 消费，2026-12-07 SAVELD-W2 窗）：写档核核内
// 门链臂升级＋EV2 摘要锚。=====

/// 写档核 `FUN_6f2293b0` 核内前两门（FUN_6f30e9a0 在局门／FUN_6f30e910 单机门——
/// 本名不经共享门 `FUN_6f1da950`）：在局/非单机任一→静默 false、**零交界事件**
/// （0x6f2293e9/0x6f2293f6 jne→xor eax,eax；翻面＝旧臂无论如何交界＋具名拒）；
/// 过两门（缺省单机非在局）→交界事件＋具名拒（第三门 FUN_6f214220 起深体＋容器
/// 映射域沿留）。关键行全部机械复读自 EV2 摘要 A6/A7 listing。
#[test]
fn q8b_ev2_save_cache_kernel_front_gates() {
    let ev2 = read_evidence("evidence/summaries/e0319q8b-ev2-static.txt");
    assert_eq!(
        sha256_lf(&ev2),
        "0dd3b7c4b8a1b160ff40a3008b1702609347f005a7e3f5878b0c0735dff27801",
        "EV2 摘要 LF sha256（e0319.md 增补 Q8B-EV2 登记锚）"
    );
    let s = String::from_utf8_lossy(&ev2);
    for anchor in [
        // 写档核门链（A7）：两门站＋第三门站。
        "0x6f2293e2: call 0x6f30e9a0",
        "0x6f2293ef: call 0x6f30e910",
        "0x6f2293fc: call 0x6f214220",
        // 惰建臂（A6 FUN_6f1c3170）：FUN_6f1c12d0 惰建＋建后零参重载核。
        "0x6f1c3188: call 0x6f1c12d0",
        "0x6f1c3191: call 0x6f21a330",
        // 解析梯 'lga+' tag 门（A6 FUN_6f1cf890）。
        "0x6f1cf914: cmp dword ptr [eax + 0xc], 0x2b61676c",
        // 重载核（A7 FUN_6f21a330）：头门＋0x1182 版本门＋旧格式支写档核重写＋ret 4。
        "0x6f21a360: call 0x6f30e9a0",
        "0x6f21a4c7: cmp dword ptr [ebp - 0x46c], 0x1182",
        "0x6f21a4d1: jae 0x6f21a500",
        "0x6f21a4f4: call 0x6f2293b0",
        "0x6f21a574: ret 4",
    ] {
        assert!(s.contains(anchor), "EV2 A6/A7 关键行：{anchor}");
    }

    let mut c = core_with_strings(&["", "camp.w3v"]);
    let gc = c.try_call("InitGameCache", &[slot_s(1)]).unwrap().value;
    assert_ne!(gc, 0);

    // 在局支（replay 承载 FUN_6f30e9a0=1）：核内门 abort→静默 false 零交界。
    c.set_replay(true);
    let ok = c
        .try_call("SaveGameCache", &[slot_h(gc)])
        .expect("核内在局门 abort 静默 false");
    assert_eq!(ok.value, 0, "abort 形＝xor eax,eax（0x6f229510）");
    assert!(
        c.cache_hashtable_mut().take_boundary_events().is_empty(),
        "核内门 abort 零交界事件"
    );
    // 非单机支（multiplayer 承载 FUN_6f30e910=1）同面。
    c.set_replay(false);
    c.set_multiplayer(true);
    let ok = c
        .try_call("SaveGameCache", &[slot_h(gc)])
        .expect("核内单机门 abort 静默 false");
    assert_eq!(ok.value, 0);
    assert!(c.cache_hashtable_mut().take_boundary_events().is_empty());
    // 过两门（缺省单机非在局）→交界事件＋具名拒（第三门起深体沿留，非 TableUnsupported）。
    c.set_multiplayer(false);
    let e = c.try_call("SaveGameCache", &[slot_h(gc)]).unwrap_err();
    assert!(
        e.what.contains("FUN_6f214220"),
        "拒因＝写档核第三门起深体沿留：{}",
        e.what
    );
    assert!(!e.what.contains("实现体未取证"));
    assert_eq!(
        c.cache_hashtable_mut().take_boundary_events(),
        vec![CacheBoundaryEvent::SaveGameCache {
            cache_name: "camp.w3v".to_string()
        }]
    );
}
