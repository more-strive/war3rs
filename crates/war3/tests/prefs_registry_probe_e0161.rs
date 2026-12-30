//! E-0161 面② FUN_6f023cc0 型0：注册表成功状态直读，不触缓存。
//! 期望来自 evidence/summaries/e0161-prefs-residue.txt 与 E-0032 表域；
//! 型1直通未决（E-0184⑤），显式拒绝。消费窗零新 REA job。

mod common;

use war3::prefs::{
    probe_registry_int, RegistryProbeError, RegistryStore, RuntimePreferences, ENTRY_DATA,
};

#[derive(Default)]
struct ProbeStore {
    result: Option<i32>,
    reads: Vec<(String, String)>,
}

impl RegistryStore for ProbeStore {
    fn read_int(&mut self, key: &str, value: &str) -> Option<i32> {
        self.reads.push((key.into(), value.into()));
        self.result
    }

    fn read_text(&mut self, _: &str, _: &str) -> Option<String> {
        panic!("FUN_6f023cc0 型1未决，不应读取字符串");
    }

    fn write_int(&mut self, _: &str, _: &str, _: i32) -> bool {
        panic!("FUN_6f023cc0 无写入站");
    }

    fn write_text(&mut self, _: &str, _: &str, _: &str) -> bool {
        panic!("FUN_6f023cc0 无写入站");
    }
}

#[test]
fn source_summary_is_pinned() {
    let text =
        include_str!("../../../evidence/summaries/e0161-prefs-residue.txt").replace("\r\n", "\n");
    let digest = common::sha256(text.as_bytes());
    let actual: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        actual,
        "700c3d955c1bd9b0394ccfb7b4fb9a88a71e8b30a3aa0e16f6d6fc833065a4ea"
    );
    assert!(text.contains("Ordinal_423(local_10c"));
    assert!(text.contains("返回值 = 包装序号 EAX 直通"));
    assert!(text.contains("不触缓存（无 FUN_6f025* 回存）"));
}

#[test]
fn probe_returns_read_success_and_observes_each_backend_change() {
    let mut store = ProbeStore::default();
    // 状态不是 DWORD 的真值：0、负数也表示后端成功读到值。
    for (result, expected) in [
        (None, false),
        (Some(0), true),
        (Some(-1), true),
        (None, false),
    ] {
        store.result = result;
        assert_eq!(probe_registry_int(&mut store, 0), Ok(expected));
    }
    assert_eq!(
        store.reads,
        vec![("Warcraft III\\Video".into(), "reswidth".into()); 4]
    );
}

#[test]
fn all_numeric_entries_use_table_routes_and_unsupported_inputs_do_no_io() {
    // E-0032 值类型分布：67 数值/12 字符串，六子键边界 0/23/38/64/66/72。
    const TEXT_IDS: [u32; 12] = [50, 51, 52, 64, 65, 66, 67, 68, 69, 70, 71, 73];
    let mut store = ProbeStore {
        result: Some(0),
        ..ProbeStore::default()
    };
    let mut count = 0;
    for id in 0..79 {
        let before = store.reads.len();
        if TEXT_IDS.contains(&id) {
            assert_eq!(
                probe_registry_int(&mut store, id),
                Err(RegistryProbeError::UnsupportedText(id))
            );
            assert_eq!(store.reads.len(), before);
        } else {
            assert_eq!(probe_registry_int(&mut store, id), Ok(true));
            let suffix = match id {
                0..=22 => "Video",
                23..=37 => "Sound",
                38..=63 => "Gameplay",
                64..=65 => "String",
                66..=71 => "Map",
                _ => "Misc",
            };
            assert_eq!(store.reads.len(), before + 1);
            assert_eq!(
                store.reads.last().unwrap(),
                &(
                    format!("Warcraft III\\{suffix}"),
                    ENTRY_DATA[id as usize].name.into()
                )
            );
            count += 1;
        }
    }
    assert_eq!(count, 67);
    for id in [79, 80, 81, u32::MAX] {
        assert_eq!(
            probe_registry_int(&mut store, id),
            Err(RegistryProbeError::InvalidId(id))
        );
        assert_eq!(store.reads.len(), 67);
    }
}

#[test]
fn probe_neither_reads_nor_materializes_runtime_caches() {
    let mut prefs = RuntimePreferences::new();
    assert!(prefs.write_int(0, 1920));
    // 两套缓存允许跨型写入（E-0032），旁路也不能改写另一套。
    assert!(prefs.write_text(0, Some("cached text")));
    let mut store = ProbeStore::default();
    assert_eq!(probe_registry_int(&mut store, 0), Ok(false));
    assert_eq!(prefs.cached_int(0), Some(1920));
    assert_eq!(prefs.cached_text(0), Some("cached text"));
    store.result = Some(800);
    assert_eq!(probe_registry_int(&mut store, 0), Ok(true));
    assert_eq!(prefs.cached_int(0), Some(1920));
    assert_eq!(probe_registry_int(&mut store, 1), Ok(true));
    assert_eq!(prefs.cached_int(1), None);
    assert_eq!(prefs.cached_text(1), None);
    assert_eq!(store.reads.len(), 3);
}
