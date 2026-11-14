use super::*;

#[test]
fn pending_registry_is_explicit() {
    let items = pending_items();
    assert!(items.len() >= 8, "未决面清单不得为空壳");
    // 战斗规则与 war3map.j VM 必须在册（任务边界硬门）。
    assert!(items.iter().any(|i| i.what.contains("战斗规则")));
    assert!(items
        .iter()
        .any(|i| i.what.contains("war3map.j") && i.kind == PendingKind::Unsupported));
    // 世界推进=Pending（非 Unsupported：证据在库，headless 不可执行）。
    assert!(items
        .iter()
        .any(|i| i.what.contains("世界推进") && i.kind == PendingKind::Pending));
}

#[test]
fn default_policy_and_constants() {
    assert_eq!(
        LoadPolicy::default().base_files,
        &["war3map.w3i", "war3map.j", "war3map.w3e"]
    );
    assert!(DEFAULT_BASE_FILES.contains(&"war3map.w3i"));
    // 政策名必须在探查表域内。
    for n in DEFAULT_BASE_FILES {
        assert!(mapload::PROBE_NAMES.contains(n), "{n} 不在 PROBE_NAMES");
    }
}

#[test]
fn error_reasons_are_traceable() {
    let e = SessionError::MissingFile("war3map.j");
    assert!(e.reason().contains("war3map.j"));
    let e = SessionError::Format("war3map.w3e", MapFmtError::W3eVersionOutside { got: 12 });
    assert!(e.reason().contains("war3map.w3e"));
    let e = SessionError::MapNotFound(PathBuf::from("X:\\missing.w3m"));
    assert!(e.reason().contains("missing.w3m"));
}
