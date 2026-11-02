//! war3map.wts —— 触发字符串表（`TRIGSTR_xxx` → 文本）
//!
//! 语法（与 w3x2lni frontend_wts 一致）：
//! `// 注释`；`STRING <编号>` 后跟 `{`，正文到独占一行的 `}` 为止；
//! 正文可含任意字符（含 `}` 行内出现）；同编号后者覆盖前者。
//! 解析容错：坏条目跳过并计数，不中断。

use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct StringTable {
    map: HashMap<u32, String>,
    /// 被跳过的坏条目数
    pub skipped: usize,
}

impl StringTable {
    pub fn parse(data: &[u8]) -> Self {
        let mut table = StringTable::default();
        let text = String::from_utf8_lossy(data);
        let text = text.strip_prefix('\u{FEFF}').unwrap_or(&text);

        let mut lines = text.lines().peekable();
        // 主循环：找 "STRING <id>"，再找 "{"，收正文到 "}"
        while let Some(line) = lines.next() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("STRING ") {
                let Some(id) = rest.trim().parse::<u32>().ok() else {
                    table.skipped += 1;
                    continue;
                };
                // 头与 { 之间允许注释行
                let mut found_brace = false;
                for l in lines.by_ref() {
                    if l.trim() == "{" {
                        found_brace = true;
                        break;
                    }
                    if !l.trim_start().starts_with("//") {
                        table.skipped += 1;
                        break;
                    }
                }
                if !found_brace {
                    table.skipped += 1;
                    continue;
                }
                // 正文：直到独占一行的 }
                let mut body: Vec<&str> = Vec::new();
                let mut closed = false;
                for l in lines.by_ref() {
                    if l.trim_end() == "}" {
                        closed = true;
                        break;
                    }
                    body.push(l);
                }
                if closed {
                    table.map.insert(id, body.join("\n"));
                } else {
                    table.skipped += 1;
                }
            }
        }
        table
    }

    pub fn get(&self, id: u32) -> Option<&str> {
        self.map.get(&id).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// 解析字符串中的所有 `TRIGSTR_<n>` 引用；缺项保留原样（与 w3x2lni 行为一致）
    pub fn resolve(&self, s: &str) -> String {
        if !s.contains("TRIGSTR_") {
            return s.to_string();
        }
        let mut out = String::with_capacity(s.len());
        let mut rest = s;
        while let Some(pos) = rest.find("TRIGSTR_") {
            out.push_str(&rest[..pos]);
            let after = &rest[pos + "TRIGSTR_".len()..];
            let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() {
                out.push_str("TRIGSTR_");
                rest = after;
            } else {
                match digits.parse::<u32>().ok().and_then(|id| self.get(id)) {
                    Some(text) => out.push_str(text),
                    None => {
                        out.push_str("TRIGSTR_");
                        out.push_str(&digits);
                    }
                }
                rest = &after[digits.len()..];
            }
        }
        out.push_str(rest);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> &'static str {
        "// 注释行\nSTRING 50000\n{\nDotA Allstars v6.83d\n}\n\nSTRING 50001\n// 条目头后的注释\n{\nSentinel\n}\r\nSTRING 50002\r\n{\r\nScourge\r\n}\r\n"
    }

    #[test]
    fn parse_and_resolve() {
        let t = StringTable::parse(sample().as_bytes());
        assert_eq!(t.len(), 3);
        assert_eq!(t.get(50000), Some("DotA Allstars v6.83d"));
        assert_eq!(t.get(50001), Some("Sentinel"));
        assert_eq!(t.get(50002), Some("Scourge")); // CRLF
        assert_eq!(t.resolve("TRIGSTR_50000"), "DotA Allstars v6.83d");
        assert_eq!(
            t.resolve("前 TRIGSTR_50001 后 TRIGSTR_50002"),
            "前 Sentinel 后 Scourge"
        );
        assert_eq!(t.resolve("TRIGSTR_99999"), "TRIGSTR_99999"); // 缺项保留
        assert_eq!(t.resolve("无引用"), "无引用");
        assert_eq!(t.resolve("TRIGSTR_"), "TRIGSTR_"); // 非法引用
    }

    #[test]
    fn multiline_body_kept_verbatim() {
        let src = "STRING 1\n{\nline1\nline2 // 注释也是正文\n}\n";
        let t = StringTable::parse(src.as_bytes());
        assert_eq!(t.get(1), Some("line1\nline2 // 注释也是正文"));
    }
}
