//! FDF lossless-value syntax tree. Properties and nested frames retain source order.
use crate::{FormatError, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub values: Vec<String>,
    pub children: Option<Vec<Entry>>,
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
}

pub mod layout;
