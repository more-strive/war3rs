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
use war3::script_runtime::stream_vm::{NativeBridge, Slot, RUNTIME_STRING_BASE};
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
    // 非字面量内容经 LoadStr 读回：字面量域未命中→入 core 串堆取
    // `RUNTIME_STRING_BASE` 起 id（12dc7972 2026-12-11 串堆迁 core，`string_result`
    // intern 臂闭「不在字面量串表」拒面；BRIDGE-FIX-W2 期望同步）。
    c.cache_hashtable_mut()
        .hashtable_mut(ht)
        .unwrap()
        .save_scalar(ScalarKind::Str, 1, 9, ScalarValue::Str("not_in_literals"));
    let v = c
        .try_call("LoadStr", &[slot_h(ht), slot_i(1), slot_i(9)])
        .unwrap()
        .value;
    assert_eq!(v, RUNTIME_STRING_BASE, "堆首 id（字面量未命中→堆 intern）");
    assert_eq!(
        c.strings.get(v),
        Some("not_in_literals"),
        "堆 id 可读回内容"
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

// ===== C26–C28/C30（E-0319 增补 Q8B-EV4 消费，2026-12-08 Q8B-W3 窗；R179 契约）=====

/// C26：容器与装载六件（EV4 §②；摘要 B2 段 58/58）。
#[test]
fn e0319_q8b_ev4_c26_container_and_loading() {
    use war3::world_runtime::cache_hashtable::container as ct;
    // 布局：容器 {+0x1c 桶数组,+0x24 mask=-1 哨兵}／record {+4 hash,+0x18 intern 名}。
    assert_eq!(ct::container_layout::BUCKETS, 0x1c);
    assert_eq!(ct::container_layout::MASK, 0x24);
    assert_eq!(ct::container_layout::MASK_UNBUILT, -1);
    assert_eq!(ct::container_layout::BUCKET_STRIDE, 12);
    assert_eq!(ct::container_layout::CHAIN_HEAD, 8);
    assert_eq!(ct::record_layout::HASH, 0x4);
    assert_eq!(ct::record_layout::INTERN_NAME, 0x18);
    // FUN_6f120694＝Storm!#590 串哈希导入桩（6B jmp [0x6f94e6c0]；Q8C「串 dup」勘误
    // 候选归归属窗，本模块按 EV4 定谳）；intern 族 507/509/释放 0xace。
    assert_eq!(ct::STORM_HASH_STUB_VA, 0x6f12_0694);
    assert_eq!(ct::STORM_HASH_IAT_SLOT, 0x6f94_e6c0);
    assert_eq!(ct::INTERN_STORM_507_VA, 0x6f12_0688);
    assert_eq!(ct::INTERN_RELEASE_VA, 0x6f12_05ce);
    assert_eq!(ct::STRING_COMPARE_STORM_509_VA, 0x6f12_0682);
    // find-by-name（FUN_6f222f30 268B/91 条 ret 4）门序：mask=-1 早退→hash&mask→
    // 桶 idx*12+8 链头→链 walk（hash∧串比对）。
    let buckets = vec![vec![(0xaau32, "camp".to_string())], Vec::new()];
    assert_eq!(
        ct::find_by_name_walk(-1, 0xaa, &buckets, |_| true),
        ct::FindByNameOutcome::TableNotBuilt
    );
    assert_eq!(
        ct::find_by_name_walk(1, 0xaa, &buckets, |n| n == "camp"),
        ct::FindByNameOutcome::Hit { node_hash: 0xaa }
    );
    assert_eq!(
        ct::find_by_name_walk(1, 0xaa, &buckets, |_| false),
        ct::FindByNameOutcome::Miss
    );
    // 计数装载毒化形（FUN_6f1fc580 234B/78 条）：count>0xffff0 毒化 [store+0x14]=
    // limit+1；越界门 pos>limit 早退。
    assert_eq!(ct::COUNT_POISON_THRESHOLD, 0xffff0);
    assert_eq!(
        ct::count_load_walk(0xffff1, 0, 0x400),
        ct::CountLoadOutcome::Poisoned {
            count: 0xffff1,
            poison_0x14: 0x401
        }
    );
    assert_eq!(
        ct::count_load_walk(2, 0x401, 0x400),
        ct::CountLoadOutcome::PosOverLimit {
            pos: 0x401,
            limit: 0x400
        }
    );
    assert_eq!(
        ct::count_load_walk(2, 0, 0x400),
        ct::CountLoadOutcome::Loaded { count: 2 }
    );
    // store 读 u32 出参形（FUN_6f04d490；E-0210 job-f 在档命中即引）。
    assert_eq!(ct::STORE_READ_U32_VA, 0x6f04_d490);
    // record 建+名 intern 决策（FUN_6f220b20 174B/58 条 ret 0x10）。
    assert_eq!(
        ct::record_create_intern(None, "n"),
        ct::RecordInternAction::InternNew
    );
    assert_eq!(
        ct::record_create_intern(Some("n"), "n"),
        ct::RecordInternAction::KeepIntern
    );
    assert_eq!(
        ct::record_create_intern(Some("o"), "n"),
        ct::RecordInternAction::ReplaceIntern
    );
    // 槽回收循环（FUN_6f22e5c0 67B/29 条零 call；slot {+0 node,+4 enc_next} 编码链）。
    assert_eq!(ct::slot_recycle_walk(3), 3);
    assert_eq!(ct::slot_layout::NODE, 0);
    assert_eq!(ct::slot_layout::ENC_NEXT, 4);
}

/// C27：容器类 vt 0x6f96ffbc 四槽＋FUN_6f21ae40 五站实参表（EV4 §③；摘要 B3 段）。
#[test]
fn e0319_q8b_ev4_c27_container_vt_and_clear() {
    use war3::world_runtime::cache_hashtable::container as ct;
    assert_eq!(ct::CONTAINER_VT, 0x6f96_ffbc);
    assert_eq!(ct::CONTAINER_VT_COL, 0x6fa7_62c4);
    assert_eq!(ct::SIBLING_VT, 0x6f96_ffd0);
    assert_eq!(ct::SIBLING_VT_COL, 0x6fa7_664c);
    let slots: [u32; 4] = ct::CONTAINER_VT_SLOTS.map(|(_, v)| v);
    assert_eq!(slots, [0x6f21_b460, 0x6f21_b860, 0x6f20_82a0, 0x6f20_fcd0]);
    // 五站实参表（EV4 §③；arg≠0 unlink 支＝FUN_6f2038c0/FUN_6f20fcd0 两站；
    // arg==0 委托支＝FUN_6f204aa0/FUN_6f20bca0/重载核三站）。
    let sites: Vec<(u32, u32)> = ct::CONTAINER_CLEAR_SITES
        .iter()
        .map(|(_, a, b)| (*a, *b))
        .collect();
    assert_eq!(
        sites,
        vec![
            (0x6f20_38f8, 1),
            (0x6f20_4ae7, 0),
            (0x6f20_bca2, 0),
            (0x6f20_fcd5, 1),
            (0x6f21_a4bb, 0),
        ]
    );
    assert_eq!(ct::UNLINK_ARM_HOSTS, ["FUN_6f2038c0", "FUN_6f20fcd0"]);
    assert_eq!(
        ct::DELEGATE_ARM_HOSTS,
        ["FUN_6f204aa0", "FUN_6f20bca0", "FUN_6f21a330"]
    );
    assert_eq!(ct::CONTAINER_RESET_HOSTS.len(), 2);
    // vt 槽0 委托＝FUN_6f21b460 纯虚面＋节点 vt slot0(0) 递归归还
    // （FUN_6f1205ce(node,0x6fb834b4,-2,0)）。
    assert_eq!(ct::POOL_RETURN_TAG, 0x6fb8_34b4);
    assert_eq!(ct::POOL_RETURN_IDX, -2);
    assert_eq!(ct::POOL_RETURN_FLAG, 0);
    assert_eq!(
        ct::container_clear_walk(1, 4),
        ct::ContainerClearOutcome::Unlinked { entries: 4 }
    );
    assert_eq!(
        ct::container_clear_walk(0, 4),
        ct::ContainerClearOutcome::Delegated { returned: 4 }
    );
}

/// C28：泵链被调六件（EV4 §④；E-0231 F3/H 对拍；摘要 B4 段）。
#[test]
fn e0319_q8b_ev4_c28_pump_callees() {
    use war3::world_runtime::cache_hashtable::turnsync as ts;
    // SaveComplete 事件域七字段（EV4 新录：事件名值/旧旗清前读入事件域）；键与
    // netsession::va::KEY_SAVE_COMPLETE 同源（turnsync 内测试已锁）。
    assert_eq!(ts::SAVE_COMPLETE_EVENT_FIELDS.len(), 7);
    assert_eq!(ts::SAVE_COMPLETE_EVENT_NAME_VA, 0x6f98_6ac4);
    assert_eq!(ts::FN_EVENT_DISPATCH, 0x6f30_ada0);
    // CTurnsSyncStore 构造序（FUN_6f3023c0 145B/43 条；双 vt 值新录）。
    assert_eq!(ts::FN_TURNS_SYNC_STORE_CTOR, 0x6f30_23c0);
    assert_eq!(ts::CTOR_STEPS.len(), 5);
    assert_eq!(ts::TURNS_SYNC_STORE_VT_INIT, 0x6f97_3210);
    assert_eq!(ts::TURNS_SYNC_STORE_VT_FINAL, 0x6f98_6848);
    assert_eq!(ts::FN_HEADER_PLACEHOLDER, 0x6f84_09a0);
    assert_eq!(ts::ctor_layout::ZERO_FIELDS, [0x4, 0x8, 0xc, 0x10]);
    assert_eq!(ts::ctor_layout::FIELD_14_INIT, -1);
    // 写 dword 薄转发（FUN_6f304920 14B/7 条；E-0219 增补二对拍）。
    assert_eq!(ts::FN_WRITE_DWORD_THIN, 0x6f30_4920);
    assert_eq!(ts::FN_WRITE_DWORD_PRIM, 0x6f04_e1d0);
    // 冲刷发送（FUN_6f840bd0 100B/41 条；EV4 定谳＝[this] vt+0x24 槽，勘误候选
    // E-0231「vt+0x44」归归属窗）。
    assert_eq!(ts::FN_FLUSH_SEND, 0x6f84_0bd0);
    assert_eq!(ts::FLUSH_READ_VT_SLOT, 0x24);
    assert_eq!(ts::FLUSH_HEADER_PLACEHOLDER, 5);
    assert_eq!(ts::flush_send_walk(5), ts::FlushSendOutcome::EmptyPayload);
    assert_eq!(
        ts::flush_send_walk(0x66),
        ts::FlushSendOutcome::PayloadAssert { payload: 0x61 },
        "载荷>0x60 断言 FUN_6f120622(0x57)=Ordinal_465"
    );
    assert_eq!(
        ts::flush_send_walk(0x65),
        ts::FlushSendOutcome::Sent { payload: 0x60 }
    );
    assert_eq!(ts::FLUSH_ASSERT_CODE, 0x57);
    assert_eq!(ts::FLUSH_SUBSYSTEM, 0xe);
    assert_eq!(ts::FN_FLUSH_TRANSMIT, 0x6f85_1e20);
    // 析构两段（FUN_6f3041c0 131B/46 条；两段 vt 值新录）。
    assert_eq!(ts::FN_DTOR_TWO_PHASE, 0x6f30_41c0);
    assert_eq!(ts::DTOR_PHASE1_VT, 0x6f97_3210);
    assert_eq!(ts::DTOR_PHASE1_CLEANUP_SLOT, 0x6f97_3214);
    assert_eq!(ts::DTOR_PHASE2_VT, 0x6f95_211c);
    assert_eq!(ts::DTOR_PHASE2_CLEANUP_SLOT, 0x6f95_2120);
    assert_eq!(ts::dtor_two_phase_walk(-1), (false, false));
    assert_eq!(ts::dtor_two_phase_walk(0), (true, true));
    // FUN_6f3130c0 站钉（E-0219 增补二 asm 全解在档命中即引）。
    assert_eq!(ts::FN_TURN_HASH_FOLD, 0x6f31_30c0);
}

/// C30：FUN_6f310f50 提供者 0x1f 回灌逐句（EV4 §⑥；摘要 B6 段；E-0231 对拍全符）。
#[test]
fn e0319_q8b_ev4_c30_provider_refill() {
    use war3::world_runtime::cache_hashtable::turnsync as ts;
    assert_eq!(ts::FN_PROVIDER_REFILL, 0x6f31_0f50);
    assert_eq!(ts::REFILL_UNIQUE_ENTRY_JMP, 0x6f31_24ba);
    assert_eq!(ts::FN_PROVIDER_PUMP_HOST, 0x6f31_2490);
    assert_eq!(ts::REFILL_RECORD_KIND, 0x1f);
    assert_eq!(ts::REFILL_MODE, 2);
    // 双预算门＋slot0 差别门＋游标门四向量。
    assert_eq!(
        ts::provider_refill_walk(false, 1, 0, 9, 4),
        ts::ProviderRefillOutcome::BudgetRemainder,
        "门①[rec+0x2ec]>0 早退"
    );
    assert_eq!(
        ts::provider_refill_walk(true, 0, 7, 9, 4),
        ts::ProviderRefillOutcome::SlotBudgetSet {
            slot0: true,
            value: 7
        },
        "门②槽预算≠0 早退"
    );
    assert_eq!(
        ts::provider_refill_walk(false, 0, 0, 4, 4),
        ts::ProviderRefillOutcome::CursorNotAdvanced {
            cursor: 4,
            baseline: 4
        },
        "门③游标<=基线早退"
    );
    assert_eq!(
        ts::provider_refill_walk(false, 0, 0, 0x1c, 0x10),
        ts::ProviderRefillOutcome::Refilled { delta: 0xc }
    );
    // slot 差别门偏移（sete→imul 0x3fc：slot0=0x13d0＝0xfd4+0x3fc）。
    assert_eq!(ts::refill_offsets::SLOT0_BUDGET, 0x13d0);
    assert_eq!(ts::refill_offsets::SLOT_BUDGET, 0xfd4);
    assert_eq!(ts::refill_offsets::SLOT_DIFF_IMUL, 0x3fc);
    assert_eq!(ts::refill_slot_budget_offset(true), 0x13d0);
    assert_eq!(ts::refill_slot_budget_offset(false), 0xfd4);
    // env 偏移与装链锚。
    assert_eq!(ts::refill_offsets::LOCAL_SLOT, 0x610);
    assert_eq!(ts::refill_offsets::SLOT_STRIDE, 0x304);
    assert_eq!(ts::refill_offsets::BUDGET_2EC, 0x2ec);
    assert_eq!(ts::refill_offsets::PROVIDER_SLOT, 0x1c78);
    assert_eq!(ts::refill_offsets::CURSOR_BASELINE, 0x2244);
    assert_eq!(ts::REFILL_RECORD_VT, 0x6f95_211c);
    assert_eq!(ts::FN_REFILL_RECORD_CTOR_A, 0x6f83_f8e0);
    assert_eq!(ts::FN_REFILL_RECORD_CTOR_B, 0x6f83_f2f0);
    assert_eq!(ts::FN_REFILL_RECORD_CLOSE, 0x6f83_f660);
    assert_eq!(ts::FN_REFILL_COPY, 0x6f77_1a66);
    assert_eq!(ts::NORMALIZE_SLOT_ARG_FIELD, 0x2dc);
    assert_eq!(ts::NORMALIZE_SLOT_OUT, 0x290);
    assert_eq!(ts::FN_LINK_RECORD, 0x6f30_ba60);
}

// ===== C31–C34/C37–C38（E-0319 增补 Q8B-EV5 消费，2026-12-08 Q8B-W4 窗；R189 契约）=====

const EV5_SUMMARY_REL: &str = "evidence/summaries/e0319q8e-ev5-static.txt";
const EV5_SUMMARY_SHA256: &str = "722f9c9e2e8a06231ad667113b71470cab8021b849a5c9b8aca693ad9861b3e6";

fn load_ev5_summary() -> String {
    let raw = read_evidence(EV5_SUMMARY_REL);
    assert_eq!(
        sha256_lf(&raw),
        EV5_SUMMARY_SHA256,
        "e0319q8e-ev5-static.txt LF SHA-256（R189 登记锚）"
    );
    let text = String::from_utf8(raw).expect("EV5 摘要 UTF-8");
    assert!(
        text.contains("== 自检：52/52 PASS，0 FAIL =="),
        "EV5 摘要 52/52 PASS 尾钉"
    );
    text
}

/// C31：SaveComplete 双表聚合门（FUN_6f30f040＋FUN_6f30c230 bit7 查表＋两触发源）与
/// `0x6f986ac4` = `.?AVCNetEventSaveComplete@@` vtable 订正（EV5 G1）。
#[test]
fn e0319_q8b_ev5_c31_savecomplete_aggregator_and_vtable() {
    use war3::world_runtime::cache_hashtable::turnsync as ts;
    let s = load_ev5_summary();

    // 机械核 G1 摘要锚（伪锚勘误、真体、查表体、包处理器、两站 E8、vtable RTTI）。
    for anchor in [
        "0x6f30f0c5 处 6B 指令字节=8b 9f cc 02 00 00（mov ebx, dword ptr [edi + 0x2cc]）",
        "[FUN_6f30f040] 0x6f30f040..0x6f30f117（215B，72 条）",
        "0x6f30f109: call 0x6f30b460",
        "E8 直调 2 站：0x6f251809(cc_start=0x6f251800) 0x6f310411(cc_start=0x6f310380)",
        "[FUN_6f30c230（成员表查项体）] 0x6f30c230..0x6f30c266（54B，23 条）",
        "[FUN_6f251800（SaveComplete 响应包处理器）] 0x6f251800..0x6f251814（20B，6 条）",
        "0x6f986ac4 RTTI=.?AVCNetEventSaveComplete@@ COL=0x6fa82e98 slots=['0x6f031fb0', '0x6f3068e0']",
    ] {
        assert!(s.contains(anchor), "EV5 G1 锚缺失：{anchor}");
    }

    assert_eq!(ts::FN_SAVECOMPLETE_AGGREGATOR, 0x6f30_f040);
    assert_eq!(ts::EV4_FALSE_ANCHOR_BASE_VA, 0x6f30_f0c5);
    assert_eq!(ts::EV4_FALSE_ANCHOR_6F30F0C8, 0x6f30_f0c8);
    assert_eq!(ts::FN_SAVECOMPLETE_STATION_CALL_SITE, 0x6f30_f109);
    assert_eq!(ts::FN_SAVECOMPLETE_LOOKUP, 0x6f30_c230);
    assert_eq!(ts::FN_SAVECOMPLETE_PACKET_HANDLER, 0x6f25_1800);
    assert_eq!(ts::FN_PLAYER_LEAVE_DISCONNECT, 0x6f31_0380);
    assert_eq!(
        ts::SAVECOMPLETE_TRIGGER_SITES,
        [
            ("FUN_6f251800", 0x6f25_1800, 0x6f25_1809),
            ("FUN_6f310380", 0x6f31_0380, 0x6f31_0411),
        ]
    );
    assert_eq!(ts::SAVECOMPLETE_VTABLE_VA, 0x6f98_6ac4);
    assert_eq!(ts::SAVECOMPLETE_VTABLE_COL, 0x6fa8_2e98);
    assert_eq!(ts::SAVECOMPLETE_VTABLE_RTTI, ".?AVCNetEventSaveComplete@@");
    assert_eq!(ts::SAVECOMPLETE_VTABLE_SLOTS, [0x6f03_1fb0, 0x6f30_68e0]);
    assert_eq!(ts::SAVE_COMPLETE_EVENT_NAME_VA, ts::SAVECOMPLETE_VTABLE_VA);

    // 成员表偏移与 slotrec 偏移自洽（&slotrec+0x290 + {0x2c,0x30,0x3c,0x40}）。
    use ts::save_aggregate_offsets as off;
    assert_eq!(
        off::MEMBER_TABLE_BASE + off::LOOKUP_LOW_COUNT,
        off::LOW_COUNT
    );
    assert_eq!(off::MEMBER_TABLE_BASE + off::LOOKUP_LOW_PTR, off::LOW_PTR);
    assert_eq!(
        off::MEMBER_TABLE_BASE + off::LOOKUP_HIGH_COUNT,
        off::HIGH_COUNT
    );
    assert_eq!(off::MEMBER_TABLE_BASE + off::LOOKUP_HIGH_PTR, off::HIGH_PTR);

    // bit7 查表边界（0x00/0x7f 低表；0x80/0xff 高表掩 0x7f；越界返 None）。
    assert_eq!(
        ts::savecomplete_bit7_lookup(0x00, 128, 128),
        Some(ts::Bit7Slot::Low(0))
    );
    assert_eq!(
        ts::savecomplete_bit7_lookup(0x7f, 128, 128),
        Some(ts::Bit7Slot::Low(127))
    );
    assert_eq!(
        ts::savecomplete_bit7_lookup(0x80, 128, 128),
        Some(ts::Bit7Slot::High(0))
    );
    assert_eq!(
        ts::savecomplete_bit7_lookup(0xff, 128, 128),
        Some(ts::Bit7Slot::High(127))
    );
    assert_eq!(ts::savecomplete_bit7_lookup(0x03, 3, 2), None);
    assert_eq!(ts::savecomplete_bit7_lookup(0x82, 3, 2), None);

    // 双表全员聚合全分支：空表触发 all_ok=1、全员 ok=1 → all_ok=1、掉线 ok=0 → all_ok=0、
    // 越界 member_id 仍跑遍历（若已全员回复则触发）。
    let mut empty_l: [Option<ts::SaveMemberEntry>; 0] = [];
    let mut empty_h: [Option<ts::SaveMemberEntry>; 0] = [];
    assert_eq!(
        ts::savecomplete_aggregate_step(true, 4, 8000, 0, 1, &mut empty_l, &mut empty_h),
        ts::AggregateOutcome::TriggeredSaveComplete { slot: 4, all_ok: 1 }
    );

    let mut low = [
        Some(ts::SaveMemberEntry::default()),
        None,
        Some(ts::SaveMemberEntry::default()),
    ];
    let mut high = [None, Some(ts::SaveMemberEntry::default())];
    assert_eq!(
        ts::savecomplete_packet_handle(true, 8000, 1, 0, 1, &mut low, &mut high),
        (1, ts::AggregateOutcome::WaitingMoreReplies)
    );
    assert_eq!(
        ts::savecomplete_packet_handle(true, 8000, 1, 2, 1, &mut low, &mut high),
        (1, ts::AggregateOutcome::WaitingMoreReplies)
    );
    assert_eq!(
        ts::savecomplete_packet_handle(true, 8000, 1, 0x81, 1, &mut low, &mut high),
        (
            1,
            ts::AggregateOutcome::TriggeredSaveComplete { slot: 1, all_ok: 1 }
        )
    );
    // 越界 member_id 不写条目但仍执行遍历，当前全员已回复故触发。
    assert_eq!(
        ts::savecomplete_aggregate_step(true, 1, 8000, 0x7f, 0, &mut low, &mut high),
        ts::AggregateOutcome::TriggeredSaveComplete { slot: 1, all_ok: 1 }
    );
    // PlayerLeave 触发源传 edx=0 覆写 high[1].ok_flag_44=0 → all_ok=0。
    let (mid, ok, sl) = ts::savecomplete_trigger_args(ts::SaveCompleteTriggerSource::PlayerLeave {
        slot: 1,
        member_id: 0x81,
    });
    assert_eq!((mid, ok, sl), (0x81, 0, 1));
    assert_eq!(
        ts::savecomplete_aggregate_step(true, sl, 8000, mid, ok, &mut low, &mut high),
        ts::AggregateOutcome::TriggeredSaveComplete { slot: 1, all_ok: 0 }
    );
}

/// C32＋C33：容器 RTTI、`slot2`/`slot1`、`FUN_6f219b90` 首建 4 桶、`FUN_6f21fca0` 压力衰减
/// 与链长 >13 自动倍增重哈希、`FUN_6f206b10` 版本门 `>= 0x1778`（EV5 G2/G3）。
#[test]
fn e0319_q8b_ev5_c32_c33_container_rtti_slots_and_rehash() {
    use war3::world_runtime::cache_hashtable::{campaign_store as cs, container as ct};
    let s = load_ev5_summary();

    for anchor in [
        "vt 0x6f96ffbc RTTI: .?AV?$TSHashTable@UCampaignDataReg@@VHASHKEY_STRIPACKED@@@@ COL=0x6fa762c4",
        "vt 0x6f96ffd0 RTTI: .?AVCGameCacheManager@@ COL=0x6fa7664c bases=[('.?AVCGameCacheManager@@', 0), ('.?AVCAgentWar3@@', 0), ('.?AVCAgent@@', 0), ('.?AVCObserver@@', 0), ('.?AVTRefCnt@@', 0)]",
        "vt 0x6f96fe8c RTTI: .?AUCampaignDataReg@@ COL=0x6fa76228 slots=['0x6f2092f0']",
        "vt 0x6f96fe78 RTTI: .?AV?$TSHashTable@UMissionDataReg@@VHASHKEY_STRIPACKED@@@@ COL=0x6fa761e0 slots=['0x6f21b5a0', '0x6f21bd80', '0x6f2083c0', '0x6f20fe50']",
        "[FUN_6f2082a0（vt slot2 scalar deleting dtor）] 0x6f2082a0..0x6f2082cb（43B，18 条）",
        "[FUN_6f21b860（vt slot1 NewNode）] 0x6f21b860..0x6f21b93d（221B，81 条）",
        "[FUN_6f1ff520（内嵌 TSHashTable<MissionDataReg> ctor）] 0x6f1ff520..0x6f1ff596（118B，30 条）",
        "[FUN_6f219b90（首建 4 桶初始化）] 0x6f219b90..0x6f219be5（85B，36 条）",
        "[FUN_6f21fca0（自动倍增重哈希门）] 0x6f21fca0..0x6f21fd29（137B，53 条）",
        "[FUN_6f21c880（MissionDataReg 版 InternalNew）] 0x6f21c880..0x6f21c91c（156B，64 条）",
        "[FUN_6f2f20e0（store 版本号 getter）] 0x6f2f20e0..0x6f2f20e7（7B，2 条）",
    ] {
        assert!(s.contains(anchor), "EV5 G2/G3 锚缺失：{anchor}");
    }

    // C32 RTTI 与 slot2/slot1 校验。
    assert_eq!(ct::CONTAINER_VT_SLOTS[1].1, ct::FN_CAMPAIGN_NEW_NODE);
    assert_eq!(ct::CONTAINER_VT_SLOTS[2].1, ct::FN_CONTAINER_SCALAR_DTOR);
    assert_eq!(ct::CAMPAIGN_DATA_REG_BASE_SIZE, 0x48);
    assert_eq!(ct::CAMPAIGN_DATA_REG_SLOT0, 0x6f20_92f0);
    assert_eq!(ct::MISSION_TABLE_LINK_OFFSET, 0x10);
    assert_eq!(
        ct::scalar_deleting_dtor_walk(true, 3).storm_free_called,
        true
    );
    assert_eq!(
        ct::scalar_deleting_dtor_walk(true, 2).storm_free_called,
        false
    );
    assert_eq!(
        ct::scalar_deleting_dtor_walk(false, 1).storm_free_called,
        false
    );

    let alloc = ct::campaign_new_node_alloc_params(0, 0x10);
    assert_eq!((alloc.total_bytes, alloc.effective_flags), (0x48, 0x18));
    let mut bucket = vec![101, 202];
    // 已有节点先 unlink 再头插。
    let init = ct::campaign_new_node_head_insert(true, 202, 0x1000_0000, &mut bucket).unwrap();
    assert_eq!(bucket, vec![202, 101]);
    assert_eq!(init.mission_count, 0);

    // C33 完整倍增阶梯：-1 -> 3(4桶) -> 7(8) -> ... -> 0x1fff(8192) 后止扩。
    let mut mask = -1i32;
    let mut pressure = 0u32;
    let first = ct::hash_internal_new_step(&mut mask, &mut pressure, 0xabcd, |_| 0);
    assert!(first.initialized_four_buckets);
    assert_eq!(mask, 3);
    let mut expected_buckets = 4u32;
    while (mask as u32) < ct::HASH_MAX_MASK {
        let step = ct::hash_internal_new_step(&mut mask, &mut pressure, 0xffff, |_| 14);
        expected_buckets *= 2;
        assert_eq!(
            step.rehash,
            ct::RehashCheckOutcome::Grew {
                new_bucket_count: expected_buckets,
                new_mask: expected_buckets - 1,
            }
        );
        assert_eq!(pressure, 0);
    }
    assert_eq!(expected_buckets, 8192);
    assert_eq!(mask as u32, 0x1fff);
    let capped = ct::hash_internal_new_step(&mut mask, &mut pressure, 0xffff, |_| 100);
    assert_eq!(capped.rehash, ct::RehashCheckOutcome::AtMaxCapacity);
    assert_eq!(mask as u32, 0x1fff);

    // C33 MissionDataReg 装载版本门 >= 0x1778（6008）。
    assert_eq!(cs::FN_STORE_GET_VERSION, 0x6f2f_20e0);
    assert_eq!(cs::STORE_VERSION_OFFSET, 0x238);
    assert_eq!(cs::MISSION_STRING_MIN_VERSION, 0x1778);
    assert!(!cs::mission_includes_string_table(0x1777));
    assert!(cs::mission_includes_string_table(0x1778));
    assert_eq!(
        cs::mission_deserialize_plan(0x1777).subtable_loaders.len(),
        4
    );
    assert_eq!(
        cs::mission_deserialize_plan(0x1778).subtable_loaders.len(),
        5
    );
}

/// C34：三层缓存布局（`CampaignDataReg` / `MissionDataReg` 五型独立子表，同步补闭 E-0319
/// 未决⑧）与 `FUN_6f1fbe80`/`FUN_6f1fd040` 新格式读写镜像（EV5 G4）。
#[test]
fn e0319_q8b_ev5_c34_three_tier_layout_and_new_format_mirror() {
    use war3::world_runtime::cache_hashtable::campaign_store as cs;
    let s = load_ev5_summary();

    for anchor in [
        "[FUN_6f214ff0（Mission 查找/建＝CampaignDataReg+0x44 递增值源）] 0x6f214ff0..0x6f21502b（59B，28 条）",
        "MissionDataReg vt 0x6f96fe70 RTTI=.?AUMissionDataReg@@ COL=0x6fa76144",
        "[FUN_6f201e80（MissionDataReg 0xf8B ctor，五型子表分立实证）] 0x6f201e80..0x6f201f0a（138B，26 条）",
        "[FUN_6f1fbe80（新格式装载体）] 0x6f1fbe80..0x6f1fbf8e（270B，86 条）",
        "[FUN_6f1fd040（新格式写侧镜像）] 0x6f1fd040..0x6f1fd106（198B，63 条）",
        "[FUN_6f0527b0（Real 4B 读包装）] 0x6f0527b0..0x6f0527d0（32B，18 条）",
    ] {
        assert!(s.contains(anchor), "EV5 G4 锚缺失：{anchor}");
    }

    // 机械核对五张子表行（+0x1c/+0x44 .. +0xcc/+0xf4：ctor/vt/RTTI/loader）与 MISSION_SUBTABLES 逐一相等。
    for (i, spec) in cs::MISSION_SUBTABLES.iter().enumerate() {
        assert_eq!(
            spec.table_offset,
            0x1c + (i as u32) * cs::mission_reg_layout::SUBTABLE_STRIDE
        );
        assert_eq!(
            spec.count_offset,
            spec.table_offset + cs::mission_reg_layout::COUNT_REL_OFFSET
        );
        let expected_line = format!(
            "+{:#x}/+{:#x}: ctor={:#x} vt={:#x} ({}) loader={:#x}",
            spec.table_offset,
            spec.count_offset,
            spec.ctor_va,
            spec.vt_va,
            spec.rtti,
            spec.loader_va
        );
        assert!(
            s.contains(&expected_line),
            "G4 五型子表行不匹配：{expected_line}"
        );
    }
    assert_eq!(
        0x1c + 5 * cs::mission_reg_layout::SUBTABLE_STRIDE,
        cs::mission_reg_layout::SIZE
    );
    assert_eq!(cs::campaign_reg_layout::SIZE, 0x48);
    assert_eq!(cs::campaign_reg_layout::MISSION_TABLE, 0x1c);
    assert_eq!(cs::campaign_reg_layout::MISSION_COUNT, 0x44);

    // FUN_6f214ff0 mission_count 递增语义。
    let mut mc = 0u32;
    assert!(!cs::mission_find_or_create_step(true, true, &mut mc));
    assert!(!cs::mission_find_or_create_step(false, false, &mut mc));
    assert!(cs::mission_find_or_create_step(false, true, &mut mc));
    assert_eq!(mc, 1);

    // FUN_6f1fbe80 头门序（先越界再毒化）＋16 位循环计数＋写侧上限 0xffff0＋镜像编解码往返。
    assert_eq!(
        cs::new_format_read_header_gate(0xffff1, 10, 9),
        cs::NewFormatReadGate::PosOverLimit { pos: 10, limit: 9 }
    );
    assert_eq!(
        cs::new_format_read_header_gate(0xffff1, 9, 9),
        cs::NewFormatReadGate::Poisoned {
            count: 0xffff1,
            poison_0x14: 10
        }
    );
    assert_eq!(
        cs::new_format_read_header_gate(0xffff, 4, 0x100),
        cs::NewFormatReadGate::Loop {
            count: 0xffff,
            u16_counter_wraps: false
        }
    );
    assert_eq!(
        cs::new_format_read_header_gate(0x10000, 4, 0x100),
        cs::NewFormatReadGate::Loop {
            count: 0x10000,
            u16_counter_wraps: true
        }
    );
    assert_eq!(cs::new_format_write_count_cap(0x10_0000), 0xffff0);

    let camps = vec![cs::CampaignWireEntry {
        name: "Campaigns.w3v".to_string(),
        mission_count_44: 1,
        missions: vec![cs::MissionWireEntry {
            name: "Mission01".to_string(),
            integers: vec![("k_i".into(), -42)],
            reals_bits: vec![("k_r".into(), (-0.0f32).to_bits())],
            booleans: vec![("k_b".into(), 1)],
            unit_count: 0,
            strings: vec![("k_s".into(), "Thrall".into())],
        }],
    }];
    let bytes = cs::encode_new_format_campaigns(&camps, 0x17ab).unwrap();
    let decoded = cs::decode_new_format_campaigns(&bytes, 0x17ab).unwrap();
    assert_eq!(decoded, camps);
    assert_eq!(
        decoded[0].missions[0].reals_bits[0].1, 0x8000_0000,
        "-0.0f 4B 位型保真"
    );
}

/// C37＋C38：`Net::CTurnsSyncStore` 三级 RTTI 继承链与 3×11 槽虚表（机械解析自 EV5 G7）＋
/// `slot4`/`slot7`＋`FUN_6f2522a0`/`6f2521a0`/`6f04de90` 内联初始化与两段无重释析构（EV5 G8）。
#[test]
fn e0319_q8b_ev5_c37_c38_turnsync_inheritance_and_dtor_closure() {
    use war3::world_runtime::cache_hashtable::turnsync as ts;
    let s = load_ev5_summary();

    // 机械解析 G7 三张 11 槽虚表 `slots(11)=[...]` 并逐槽对拍。
    let mut parsed_tables: Vec<[u32; 11]> = Vec::new();
    for line in s.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("slots(11)=[") {
            let inner = rest.trim_end_matches(']');
            let vals: Vec<u32> = inner
                .split(',')
                .map(|tok| {
                    let h = tok.trim().trim_matches('\'').strip_prefix("0x").unwrap();
                    u32::from_str_radix(h, 16).unwrap()
                })
                .collect();
            assert_eq!(vals.len(), 11);
            let arr: [u32; 11] = vals.try_into().unwrap();
            parsed_tables.push(arr);
        }
    }
    assert_eq!(parsed_tables.len(), 3, "G7 三级虚表恰 3 张");
    assert_eq!(parsed_tables[0], ts::TURNSYNC_FINAL_VT_SLOTS);
    assert_eq!(parsed_tables[1], ts::CDATASTORE_CACHE_VT_SLOTS);
    assert_eq!(parsed_tables[2], ts::CDATASTORE_VT_SLOTS);

    for anchor in [
        "vt=0x6f986848 COL=0x6fa81e34 TD=0x6fb8aa24 name=.?AVCTurnsSyncStore@Net@@",
        "vt=0x6f973210 COL=0x6fa7aebc TD=0x6fb86c94 name=.?AV?$CDataStoreCache@$0FLE@@@",
        "vt=0x6f95211c COL=0x6fa6b4d8 TD=0x6fb7a41c name=.?AVCDataStore@@",
        "CTurnsSyncStore 相对 CDataStoreCache<1460> 覆写槽=[(4, '0x6f2508c0', '0x6f306cd0'), (7, '0x6f036280', '0x6f311ee0')]",
        "槽表解析：[0x6f973210]=0x6f2522a0  [0x6f973214]=0x6f2521a0  [0x6f952120]=0x6f04de90",
        "0x6f952c38 = 'd:\\\\buildserver\\\\3\\\\work-git\\\\warcraft3-repository\\\\engine\\\\source\\\\base\\\\CDataStore.h'",
        "0x6f2522ae: mov dword ptr [eax], 0x5b4",
        "0x6f2521b6: push 0x10a",
        "0x6f04dea8: push 0x10a",
    ] {
        assert!(s.contains(anchor), "EV5 G7/G8 锚缺失：{anchor}");
    }

    // 三级链常量核对。
    assert_eq!(ts::TURNSYNC_VT_CHAIN[0].vt, ts::TURNS_SYNC_STORE_VT_FINAL);
    assert_eq!(ts::TURNSYNC_VT_CHAIN[1].vt, ts::TURNS_SYNC_STORE_VT_INIT);
    assert_eq!(ts::TURNSYNC_VT_CHAIN[2].vt, ts::DTOR_PHASE2_VT);
    assert_eq!(ts::TURNSYNC_VT_CHAIN[0].bases.len(), 3);
    assert_eq!(ts::TURNSYNC_VT_CHAIN[1].bases.len(), 2);
    assert_eq!(ts::TURNSYNC_VT_CHAIN[2].bases.len(), 1);
    assert_eq!(ts::TURNSYNC_FINAL_VT_SLOTS[0], ts::FN_INTERNAL_INITIALIZE);
    assert_eq!(
        ts::TURNSYNC_FINAL_VT_SLOTS[1],
        ts::FN_INTERNAL_DESTROY_CACHE
    );
    assert_eq!(ts::CDATASTORE_VT_SLOTS[1], ts::FN_INTERNAL_DESTROY_BASE);
    assert_eq!(ts::TURNSYNC_FINAL_VT_SLOTS[4], ts::FN_TURNSYNC_SCALAR_DTOR);
    assert_eq!(ts::TURNSYNC_FINAL_VT_SLOTS[7], ts::FN_TURNSYNC_RESET);
    assert_eq!(
        ts::TURNSYNC_FINAL_VT_SLOTS[9],
        ts::SLOT9_INHERITED_FROM_CDATASTORE
    );

    // slot7 Reset 双分枝：cap==-1 vs !=-1、pos==0 vs >0。
    let (mut buf, mut cap, mut sz, mut rpos) = (0x5000u32, 0x5b4i32, 12u32, 3i32);
    let r0 = ts::turns_sync_store_reset(&mut buf, 0, &mut cap, &mut sz, &mut rpos);
    assert!(!r0.cleared_minus1_cap && !r0.called_slot3_vt_0c);
    assert_eq!((buf, cap, sz, rpos), (0x5000, 0x5b4, 0, -1));

    // C38：内联初始化 → 两段析构 0 次释放；堆扩容态 → 段1 释一次、段2 见 cap==0 免二次释放并补清 pos。
    let mut st = ts::DataStoreBufferState {
        this_addr: 0x1000_0000,
        buf_04: 0,
        pos_08: 0,
        cap_0c: 0,
    };
    ts::internal_initialize(&mut st);
    assert_eq!(st.buf_04, 0x1000_0018);
    assert_eq!(st.cap_0c, 0x5b4);
    st.pos_08 = 64;
    let out_inline = ts::turns_sync_store_two_phase_dtor(&mut st);
    assert_eq!(
        out_inline,
        ts::TwoPhaseDtorOutcome {
            phase1_entered: true,
            phase1_freed: None,
            phase2_entered: true,
            phase2_freed: None,
            self_deleted: false,
        }
    );
    assert_eq!((st.buf_04, st.pos_08, st.cap_0c), (0, 0, 0));

    let mut st_heap = ts::DataStoreBufferState {
        this_addr: 0x1000_0000,
        buf_04: 0x4000_8000,
        pos_08: 2048,
        cap_0c: 4096,
    };
    let out_heap = ts::turns_sync_store_scalar_dtor(&mut st_heap, 1);
    assert_eq!(
        out_heap,
        ts::TwoPhaseDtorOutcome {
            phase1_entered: true,
            phase1_freed: Some(0x4000_8000),
            phase2_entered: true,
            phase2_freed: None,
            self_deleted: true,
        }
    );
    assert_eq!((st_heap.buf_04, st_heap.pos_08, st_heap.cap_0c), (0, 0, 0));
}
