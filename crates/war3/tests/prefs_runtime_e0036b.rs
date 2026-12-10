//! E-0036 增补 b（PREF-SAVE-W，2026-12-10）：偏好全量保存入口 → RegistryStore sink 契约面。
//!
//! 权威面＝docs/evidence/e0032.md「注册表写侧 `FUN_6f025550`」（先读进程内缓存
//! `FUN_6f023ed0`/`FUN_6f023e60`，未命中物化默认值，再 `Ordinal_426/425` 落注册表；
//! 选择器哨兵 0x4f/0x50）＋ docs/evidence/e0036.md（79 项编入表）＋
//! docs/evidence/e0204.md 增补（Options OK 链触发面＋写侧哨兵 0x50 全量保存）。
//! 本套件补 store sink 层缺口（记录型 RegistryStore 内存替身）：
//! - Selector::All 全序转写：写次数＝79、id 升序、键＝表项 registry_key、
//!   整型/文本值＝覆盖或物化默认（实际保存入口收到的选择器展开面）；
//! - 保存侧零注册表读（写侧读的是缓存，不是 store）；
//! - 单项写入失败注入：按**当前接口契约**（写侧不消费写入返回值，仅选择器错误上浮）
//!   检查后续写入继续、总次数与调用序不变；失败后的重试/退出保存/自动保存行为
//!   无证据依据，本套件不作定义。
//!
//! 钉值机械引用：期望值＝ENTRY_DATA 证据表（逐键/值名/值类型/默认值；真档逐项一致由
//! prefs_runtime_e0036::entry_data_matches_game_dll_table 锁死）＋显式覆盖写集，
//! 不取自本实现输出。本套件零语料依赖、零 REA job、零 War3.exe、零真注册表副作用。

use std::collections::HashMap;

use war3::prefs::{
    RegistryStore, RuntimePreferences, Selector, ValueKind, ENTRY_COUNT, ENTRY_DATA,
};

/// 替身记录的调用（全序；键＝`"Warcraft III" + 子键`，值名＝表项名称，E-0032 形）。
#[derive(Debug, Clone, PartialEq, Eq)]
enum Call {
    ReadInt(String, String),
    ReadText(String, String),
    WriteInt(String, String, i32),
    WriteText(String, String, String),
}

/// 记录型内存替身：全序记录每次调用；`fail_write_index` 注入第 N 次（0 基）
/// 写调用失败——调用仍记录、快照不落值（模拟注册表写未落盘）。
#[derive(Default)]
struct RecordingStore {
    ints: HashMap<(String, String), i32>,
    texts: HashMap<(String, String), String>,
    calls: Vec<Call>,
    fail_write_index: Option<usize>,
}

impl RegistryStore for RecordingStore {
    fn read_int(&mut self, key: &str, value: &str) -> Option<i32> {
        self.calls
            .push(Call::ReadInt(key.to_string(), value.to_string()));
        self.ints
            .get(&(key.to_string(), value.to_string()))
            .copied()
    }

    fn read_text(&mut self, key: &str, value: &str) -> Option<String> {
        self.calls
            .push(Call::ReadText(key.to_string(), value.to_string()));
        self.texts
            .get(&(key.to_string(), value.to_string()))
            .cloned()
    }

    fn write_int(&mut self, key: &str, value: &str, data: i32) -> bool {
        let index = self.calls.len();
        self.calls
            .push(Call::WriteInt(key.to_string(), value.to_string(), data));
        if self.fail_write_index == Some(index) {
            return false;
        }
        self.ints.insert((key.to_string(), value.to_string()), data);
        true
    }

    fn write_text(&mut self, key: &str, value: &str, data: &str) -> bool {
        let index = self.calls.len();
        self.calls.push(Call::WriteText(
            key.to_string(),
            value.to_string(),
            data.to_string(),
        ));
        if self.fail_write_index == Some(index) {
            return false;
        }
        self.texts
            .insert((key.to_string(), value.to_string()), data.to_string());
        true
    }
}

/// 覆盖写集（菜单运行态预写形：整型 3 项＋文本 2 项；其余项保持未物化）。
const INT_OVERRIDES: [(u32, i32); 3] = [(0, 1280), (5, 42), (47, 6113)];
const TEXT_OVERRIDES: [(u32, &str); 2] = [(64, "soldier"), (70, "Maps\\(4)Cemetery.w3m")];

fn preloaded_prefs() -> RuntimePreferences {
    let mut prefs = RuntimePreferences::new();
    for (id, value) in INT_OVERRIDES {
        assert!(prefs.write_int(id, value), "id={id} 整型覆盖写");
    }
    for (id, value) in TEXT_OVERRIDES {
        assert!(prefs.write_text(id, Some(value)), "id={id} 文本覆盖写");
    }
    prefs
}

/// 期望调用序列：id 0..=78 升序每项恰一写；值＝覆盖或物化默认
/// （E-0032 写侧：先读缓存，未命中即物化默认值再写——期望值机械取自 ENTRY_DATA）。
fn expected_calls() -> Vec<Call> {
    ENTRY_DATA
        .iter()
        .enumerate()
        .map(|(id, entry)| {
            let key = entry.registry_key();
            let name = entry.name.to_string();
            match entry.kind {
                ValueKind::Int => {
                    let hit = INT_OVERRIDES
                        .iter()
                        .find(|(oid, _)| *oid as usize == id)
                        .map(|(_, v)| *v);
                    Call::WriteInt(key, name, hit.unwrap_or(entry.default_int() as i32))
                }
                ValueKind::Text => {
                    let hit = TEXT_OVERRIDES
                        .iter()
                        .find(|(oid, _)| *oid as usize == id)
                        .map(|(_, v)| v.to_string());
                    let value = hit.unwrap_or_else(|| entry.default_text().to_string());
                    Call::WriteText(key, name, value)
                }
            }
        })
        .collect()
}

/// W1（Selector::All 全序转写）：实际保存入口 `save_to_registry(store, Selector::All)`
/// ＝79 次写、id 升序、键＝表项 registry_key、整型/文本值＝覆盖或物化默认
/// （哨兵 0x50 全量循环展开面；E-0032/E-0204 增补）。
#[test]
fn save_all_transcribes_every_entry_in_id_order() {
    let mut prefs = preloaded_prefs();
    let mut store = RecordingStore::default();

    prefs
        .save_to_registry(&mut store, Selector::All)
        .expect("Selector::All 全量保存返回 Ok");

    assert_eq!(
        store.calls.len(),
        ENTRY_COUNT,
        "写次数＝79（写侧哨兵 0x50 全量循环；E-0032 写侧 FUN_6f025550）"
    );
    assert!(
        store
            .calls
            .iter()
            .all(|c| matches!(c, Call::WriteInt(..) | Call::WriteText(..))),
        "保存侧零注册表读：替身只见写调用（E-0032 写侧先读的是进程内缓存）"
    );
    assert_eq!(
        store.calls,
        expected_calls(),
        "全序转写＝表序逐项（键/值名/整型与文本值；id 升序）"
    );

    // 未物化项的默认值随保存物化进缓存（E-0032/E-0005 读侧缺省语义）。
    assert_eq!(prefs.cached_int(1), Some(600), "resheight 默认物化");
    assert_eq!(prefs.cached_text(65), Some(""), "userlocal 默认物化");
}

/// W2（单项写入失败注入）：当前接口契约＝写侧不消费写入返回值
/// （docs/evidence/e0032.md「注册表写侧」；`prefs/runtime.rs::save_to_registry`
/// 契约注「原始写侧不消费写入返回值」）——失败后后续写全部继续、总写次数与
/// 调用序不变、仅选择器错误上浮。失败后的重试/退出保存/自动保存行为无证据
/// 依据，本测试不作定义。
#[test]
fn save_all_continues_after_single_write_failure() {
    let mut prefs = preloaded_prefs();
    let mut store = RecordingStore::default();
    // 注入点＝首个文本型写调用（机械取位，不钉死常量下标；E-0032 值类型 67/12）。
    let first_text = ENTRY_DATA
        .iter()
        .position(|e| e.kind == ValueKind::Text)
        .expect("表内必有字符串型项");
    store.fail_write_index = Some(first_text);

    let outcome = prefs.save_to_registry(&mut store, Selector::All);

    assert_eq!(
        outcome,
        Ok(()),
        "当前接口契约：写返回值不消费，仅选择器错误上浮（RuntimeError）"
    );
    assert_eq!(
        store.calls.len(),
        ENTRY_COUNT,
        "失败不中断：总写次数不变（不重试、不中止）"
    );
    assert_eq!(
        store.calls,
        expected_calls(),
        "失败后续写与无失败全序全等（键/值名/值逐项一致）"
    );
    assert!(
        matches!(&store.calls[first_text], Call::WriteText(_, name, _) if name == "ammstyles"),
        "注入点＝id50 ammstyles 文本写（首个字符串型项）"
    );
}
