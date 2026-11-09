//! FDF lossless-value syntax tree. Properties and nested frames retain source order.
use crate::{FormatError, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub values: Vec<String>,
    pub children: Option<Vec<Entry>>,
}

/// Resolve same-file `INHERITS "Template"` declarations for layout consumers.
/// The source tree remains lossless; this returns a merged clone. Template
/// properties are copied first and concrete properties override by key.
pub fn resolve_inheritance(entries: &[Entry]) -> Vec<Entry> {
    resolve_inheritance_with_templates(entries, &[])
}

/// Resolve inheritance using templates from preceding files in effective resource order.
/// Later template files override earlier definitions with the same frame name.
pub fn resolve_inheritance_with_templates(
    entries: &[Entry],
    template_files: &[&[Entry]],
) -> Vec<Entry> {
    use std::collections::BTreeMap;
    let mut templates = BTreeMap::new();
    fn collect(items: &[Entry], out: &mut BTreeMap<String, Entry>) {
        for e in items {
            let name = match e.values.first().map(String::as_str) {
                Some("Frame") if e.values.len() >= 3 => e.values.get(2),
                Some("String" | "Texture") => e.values.get(1),
                _ => None,
            };
            if let Some(name) = name {
                out.insert(name.clone(), e.clone());
            }
            if let Some(children) = &e.children {
                collect(children, out);
            }
        }
    }
    for file in template_files {
        collect(file, &mut templates);
    }
    collect(entries, &mut templates);
    fn merge(e: &Entry, templates: &BTreeMap<String, Entry>, depth: usize) -> Entry {
        if depth > 64 {
            return e.clone();
        }
        let Some(pos) = e.values.iter().position(|v| v == "INHERITS") else {
            return Entry {
                values: e.values.clone(),
                children: e
                    .children
                    .as_ref()
                    .map(|c| c.iter().map(|x| merge(x, templates, depth + 1)).collect()),
            };
        };
        let name_pos = if e.values.get(pos + 1).map(String::as_str) == Some("WITHCHILDREN") {
            pos + 2
        } else {
            pos + 1
        };
        let name = e.values.get(name_pos).cloned().unwrap_or_default();
        let base = templates.get(&name).map(|x| merge(x, templates, depth + 1));
        let values = e.values[..pos].to_vec();
        let mut children = base.and_then(|b| b.children).unwrap_or_default();
        for own in e.children.as_deref().unwrap_or(&[]) {
            let key = own.values.first().cloned().unwrap_or_default();
            children.retain(|old| old.values.first() != Some(&key));
            children.push(merge(own, templates, depth + 1));
        }
        Entry {
            values,
            children: Some(children),
        }
    }
    entries.iter().map(|e| merge(e, &templates, 0)).collect()
}

/// Parses quoted strings, comments, comma-terminated properties and nested blocks.
/// This is a syntax layer: inheritance and anchor resolution belong to the UI host.
pub fn parse(source: &str) -> Result<Vec<Entry>> {
    let mut tokens = Vec::new();
    let mut chars = source.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        if c == '/' && chars.peek() == Some(&'/') {
            for c in chars.by_ref() {
                if c == '\n' {
                    break;
                }
            }
            continue;
        }
        if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut closed = false;
            while let Some(c) = chars.next() {
                if c == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    closed = true;
                    break;
                }
            }
            if !closed {
                return Err(FormatError::Invalid("unterminated FDF comment".into()));
            }
            continue;
        }
        if c == '"' {
            let mut value = String::new();
            let mut closed = false;
            while let Some(c) = chars.next() {
                if c == '"' {
                    closed = true;
                    break;
                }
                if c == '\\' && chars.peek() == Some(&'"') {
                    chars.next();
                    value.push('"');
                } else {
                    value.push(c);
                }
            }
            if !closed {
                return Err(FormatError::Invalid("unterminated FDF string".into()));
            }
            tokens.push((value, false));
        } else if "{},".contains(c) {
            tokens.push((c.to_string(), true));
        } else {
            let mut value = c.to_string();
            while chars
                .peek()
                .is_some_and(|c| !c.is_whitespace() && !"{},\"".contains(*c))
            {
                value.push(chars.next().unwrap());
            }
            tokens.push((value, false));
        }
    }
    fn block(
        tokens: &[(String, bool)],
        at: &mut usize,
        nested: bool,
        depth: usize,
    ) -> Result<Vec<Entry>> {
        if depth > 128 {
            return Err(FormatError::Invalid("FDF nesting limit".into()));
        }
        let mut entries = Vec::new();
        let mut values = Vec::new();
        while let Some((token, punctuation)) = tokens.get(*at) {
            *at += 1;
            match (token.as_str(), punctuation) {
                ("{", true) => {
                    if values.is_empty() {
                        return Err(FormatError::Invalid("unnamed FDF block".into()));
                    }
                    let children = block(tokens, at, true, depth + 1)?;
                    entries.push(Entry {
                        values: std::mem::take(&mut values),
                        children: Some(children),
                    });
                }
                (",", true) => {
                    // A comma separates both property arguments and declarations.
                    // Numeric/quoted values and anchor enums continue the current
                    // property; an identifier naming the next property ends it.
                    let continues = tokens.get(*at).is_some_and(|(next, punct)| {
                        if *punct || values.is_empty() {
                            return false;
                        }
                        // FDF properties with quoted arguments (SetPoint,
                        // NormalText, and friends) must keep the argument in
                        // the same entry. Without this, a quoted frame name
                        // after the comma is mistaken for the next property.
                        let key = values[0].as_str();
                        let quoted_args = match key {
                            "SetPoint" => values.len() < 6,
                            "NormalText" | "PushedText" | "DisabledText" | "HighlightText" => {
                                values.len() < 3
                            }
                            "File" | "Font" | "BackdropBackground" => values.len() < 2,
                            _ => false,
                        };
                        next.parse::<f32>().is_ok()
                            || quoted_args
                            || matches!(
                                next.as_str(),
                                "TOPLEFT"
                                    | "TOPRIGHT"
                                    | "BOTTOMLEFT"
                                    | "BOTTOMRIGHT"
                                    | "TOP"
                                    | "BOTTOM"
                                    | "LEFT"
                                    | "RIGHT"
                                    | "CENTER"
                            )
                    });
                    if continues {
                        continue;
                    }
                    if !values.is_empty() {
                        entries.push(Entry {
                            values: std::mem::take(&mut values),
                            children: None,
                        });
                    }
                }
                ("}", true) => {
                    if !nested {
                        return Err(FormatError::Invalid("unexpected FDF closing brace".into()));
                    }
                    if !values.is_empty() {
                        entries.push(Entry {
                            values,
                            children: None,
                        });
                    }
                    return Ok(entries);
                }
                _ => values.push(token.clone()),
            }
        }
        if nested {
            return Err(FormatError::Invalid("unclosed FDF block".into()));
        }
        if !values.is_empty() {
            entries.push(Entry {
                values,
                children: None,
            });
        }
        Ok(entries)
    }
    block(&tokens, &mut 0, false, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_frames_and_paths() {
        let tree = parse(r#"// header
Frame "BACKDROP" "Console" { Width 0.8, SetPoint BOTTOMLEFT, "Console", BOTTOMLEFT, 0, 0, BackdropBackground "UI\Human.blp", Frame "TEXT" "Name" { Text "a,b{}", } }"#).unwrap();
        assert_eq!(tree[0].values, ["Frame", "BACKDROP", "Console"]);
        let children = tree[0].children.as_ref().unwrap();
        assert!(children
            .iter()
            .any(|e| e.values.contains(&"UI\\Human.blp".into())));
        assert_eq!(
            children.last().unwrap().children.as_ref().unwrap()[0].values,
            ["Text", "a,b{}"]
        );
    }
    #[test]
    fn rejects_truncated_input() {
        for s in ["Frame {", "}", "\"unfinished", "/* unfinished"] {
            assert!(parse(s).is_err(), "{s}");
        }
    }

    #[test]
    fn quoted_set_point_arguments_stay_together() {
        let tree = parse(
            r#"Frame "SIMPLEFRAME" "Root" {
                SetPoint TOPLEFT, "Child", BOTTOMRIGHT, 0.01, -0.02,
                NormalText "Template", "KEY_MENU",
            }"#,
        )
        .unwrap();
        let children = tree[0].children.as_ref().unwrap();
        assert!(children.iter().any(|e| e.values
            == [
                "SetPoint",
                "TOPLEFT",
                "Child",
                "BOTTOMRIGHT",
                "0.01",
                "-0.02"
            ]));
        assert!(children
            .iter()
            .any(|e| e.values == ["NormalText", "Template", "KEY_MENU"]));
    }

    #[test]
    fn resolves_frame_template_properties() {
        let tree = parse(r#"Frame "SIMPLEFRAME" "Template" { Width 0.2, } Frame "SIMPLEFRAME" "Concrete" INHERITS "Template" { Height 0.1, }"#).unwrap();
        let resolved = resolve_inheritance(&tree);
        assert!(resolved[1]
            .children
            .as_ref()
            .unwrap()
            .iter()
            .any(|e| e.values == ["Width", "0.2"]));
        assert!(resolved[1]
            .children
            .as_ref()
            .unwrap()
            .iter()
            .any(|e| e.values == ["Height", "0.1"]));
    }

    #[test]
    fn resolves_with_children_inherits_marker() {
        let tree = parse(r#"Frame "SIMPLEFRAME" "Template" { Width 0.2, } Frame "SIMPLEFRAME" "Concrete" INHERITS WITHCHILDREN "Template" { Height 0.1, }"#).unwrap();
        let resolved = resolve_inheritance(&tree);
        assert!(resolved[1]
            .children
            .as_ref()
            .unwrap()
            .iter()
            .any(|e| e.values == ["Width", "0.2"]));
    }

    #[test]
    fn resolves_templates_from_effective_file_order() {
        let base = parse(r#"Frame "SIMPLEFRAME" "Shared" { Width 0.2, Height 0.1, }"#).unwrap();
        let patch = parse(r#"Frame "SIMPLEFRAME" "Shared" { Width 0.3, }"#).unwrap();
        let concrete =
            parse(r#"Frame "SIMPLEFRAME" "Concrete" INHERITS "Shared" { Height 0.4, }"#).unwrap();
        let resolved = resolve_inheritance_with_templates(&concrete, &[&base, &patch]);
        let children = resolved[0].children.as_ref().unwrap();
        assert!(children.iter().any(|e| e.values == ["Width", "0.3"]));
        assert!(children.iter().any(|e| e.values == ["Height", "0.4"]));
    }

    #[test]
    fn resolves_string_template_inheritance_across_files() {
        let base =
            parse(r#"String "TextBase" { Font "MasterFont",0.01, FontColor 1 1 1, }"#).unwrap();
        let concrete =
            parse(r#"String "TextDisabled" INHERITS "TextBase" { FontColor 0.4 0.4 0.4, }"#)
                .unwrap();
        let resolved = resolve_inheritance_with_templates(&concrete, &[&base]);
        let values = resolved[0].children.as_ref().unwrap();
        assert!(values
            .iter()
            .any(|e| e.values == ["Font", "MasterFont", "0.01"]));
        assert!(values
            .iter()
            .any(|e| e.values == ["FontColor", "0.4", "0.4", "0.4"]));
    }
}

pub mod layout;
pub mod toc;
