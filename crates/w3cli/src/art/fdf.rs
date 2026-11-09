//! FDF resource loading from the effective MPQ cascade.
//!
//! Include files are expanded before the caller resolves templates. This keeps
//! archive precedence in the host layer while leaving syntax and inheritance
//! semantics in `w3formats`.

use std::collections::BTreeSet;

use w3formats::fdf::Entry;
use w3mpq::{Archive, VirtualFileSystem as _};

const MAX_INCLUDE_DEPTH: usize = 64;

/// Load one FDF and its `IncludeFile` dependencies from a cascade.
///
/// Archives are searched newest-first. Included entries precede the including
/// file, matching the source order expected by FDF template lookup. A repeated
/// include is ignored and a cycle/depth overflow is rejected.
pub(crate) fn load_with_includes(archives: &[Archive], path: &str) -> Result<Vec<Entry>, String> {
    let mut active = BTreeSet::new();
    let mut loaded = BTreeSet::new();
    let entries = load_file(archives, path, &mut active, &mut loaded, 0)?;
    Ok(w3formats::fdf::resolve_inheritance(&entries))
}

fn load_file(
    archives: &[Archive],
    path: &str,
    active: &mut BTreeSet<String>,
    loaded: &mut BTreeSet<String>,
    depth: usize,
) -> Result<Vec<Entry>, String> {
    let key = normalize(path);
    if depth > MAX_INCLUDE_DEPTH {
        return Err(format!(
            "FDF include depth exceeds {MAX_INCLUDE_DEPTH}: {path}"
        ));
    }
    if !active.insert(key.clone()) {
        return Err(format!("FDF include cycle at {path}"));
    }
    if !loaded.insert(key) {
        active.remove(&normalize(path));
        return Ok(Vec::new());
    }
    let bytes = archives
        .iter()
        .rev()
        .find_map(|archive| archive.read_file(path).ok())
        .ok_or_else(|| format!("FDF resource missing: {path}"))?;
    let text = String::from_utf8_lossy(&bytes);
    let parsed = w3formats::fdf::parse(&text).map_err(|error| format!("{path}: {error}"))?;
    let mut expanded = Vec::new();
    for entry in &parsed {
        if entry.values.first().map(String::as_str) != Some("IncludeFile") {
            continue;
        }
        let include = entry
            .values
            .get(1)
            .ok_or_else(|| format!("{path}: IncludeFile has no path"))?;
        expanded.extend(load_file(archives, include, active, loaded, depth + 1)?);
    }
    expanded.extend(
        parsed
            .into_iter()
            .filter(|entry| entry.values.first().map(String::as_str) != Some("IncludeFile")),
    );
    active.remove(&normalize(path));
    Ok(expanded)
}

fn normalize(path: &str) -> String {
    path.replace('/', "\\").to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::{load_with_includes, normalize};
    use w3formats::fdf::Entry;

    #[test]
    fn normalizes_archive_path_separators_and_case() {
        assert_eq!(
            normalize("UI/FrameDef/UI/ConsoleUI.fdf"),
            "ui\\framedef\\ui\\consoleui.fdf"
        );
    }

    #[test]
    fn loads_real_include_graph_and_resolves_templates() {
        let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/WarcraftIIIFrozenThrone");
        if !game.is_dir() {
            eprintln!("skip: Warcraft III installation is unavailable");
            return;
        }
        let archives = crate::art::open_cascade(&game).unwrap();
        let entries =
            load_with_includes(&archives, "UI\\FrameDef\\UI\\EscMenuMainPanel.fdf").unwrap();
        fn has_named_frame(entries: &[Entry], name: &str) -> bool {
            entries.iter().any(|entry| {
                (entry.values.first().map(String::as_str) == Some("Frame")
                    && entry.values.get(2).map(String::as_str) == Some(name))
                    || entry
                        .children
                        .as_deref()
                        .is_some_and(|children| has_named_frame(children, name))
            })
        }
        assert!(has_named_frame(&entries, "PauseButton"));
        assert!(has_named_frame(&entries, "EscMenuButtonBackdropTemplate"));
        fn find_named_frame<'a>(entries: &'a [Entry], name: &str) -> Option<&'a Entry> {
            entries.iter().find_map(|entry| {
                if entry.values.get(2).map(String::as_str) == Some(name) {
                    Some(entry)
                } else {
                    entry
                        .children
                        .as_deref()
                        .and_then(|children| find_named_frame(children, name))
                }
            })
        }
        let pause = find_named_frame(&entries, "PauseButton").unwrap();
        assert!(pause.values.iter().all(|value| value != "INHERITS"));
    }
}
