//! 地图串表 `war3map.wts` 解析与 `.w3i` `TRIGSTR_` 展开（E-0212 A11＋E-0321 增补 Q4）。
//!
//! 证据锚：
//! - `docs/evidence/e0212.md` 事实 A11（`FUN_6f6d7e70`）：`Ordinal_279` 装载 `<基名>.wts` →
//!   剥离 UTF-8 BOM (`0xEF 0xBB 0xBF`) → 状态机识别 `"//"` 注释行 / `"STRING"` + 数字键 /
//!   `'{'`..`'}'` 正文块 → `Ordinal_575` (`atoi`) 转整型键入表；
//! - `docs/evidence/e0211.md` 增补 V 未决①（`FUN_6f6d0fa0`/`FUN_6f6d0ca0`）：`TRIGSTR_`
//!   大小写敏感前缀 + `atoi` 后缀 → 查表（单源复用
//!   [`crate::world_runtime::quest_board::trigstr_index`]）；
//! - `docs/evidence/e0321.md` 增补（TEAMSETUP-EV）Q4（`FUN_6f76e060 → FUN_6f6d7e70 →
//!   FUN_6f6f0860 → FUN_6f6c9280`）：非 `TRIGSTR_` 原样保留；命中写回条目；miss 写空串
//!   `DAT_6f950d90`。

use std::collections::BTreeMap;

use crate::world_runtime::quest_board::trigstr_index;

/// `war3map.wts`（或 `war3campaign.wts`）串表容器（键＝`STRING <id>` 的 `i32` 编号）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WtsTable {
    entries: BTreeMap<i32, String>,
}

impl WtsTable {
    /// Move the already parsed map strings into the in-match quest/board domain.
    pub(crate) fn into_entries(self) -> BTreeMap<i32, String> {
        self.entries
    }

    /// 解析 `.wts` 原始字节流（`FUN_6f6d7e70`：UTF-8 BOM 剥离＋状态机解析）。
    pub fn parse(bytes: &[u8]) -> Self {
        let stripped = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
        let text = String::from_utf8_lossy(stripped);
        let mut entries = BTreeMap::new();

        #[derive(Clone, Copy, PartialEq, Eq)]
        enum State {
            SeekHeader,
            SeekOpenBrace(i32),
            InBody(i32),
        }

        let mut state = State::SeekHeader;
        let mut body = String::new();

        for raw_line in text.split('\n') {
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            match state {
                State::SeekHeader => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() || trimmed.starts_with("//") {
                        continue;
                    }
                    if let Some(rest) = trimmed.strip_prefix("STRING") {
                        let rest = rest.trim_start();
                        if rest.is_empty() {
                            continue;
                        }
                        // 支持同行 `STRING 50000` 或 `STRING 50000 {`
                        let (num_part, trailing) = match rest.find('{') {
                            Some(pos) => (&rest[..pos], Some(&rest[pos + 1..])),
                            None => (rest, None),
                        };
                        if let Some(id) = parse_wts_key(num_part.trim()) {
                            body.clear();
                            if let Some(after) = trailing {
                                if let Some(close_pos) = after.find('}') {
                                    entries.insert(id, after[..close_pos].to_string());
                                    state = State::SeekHeader;
                                } else {
                                    if !after.is_empty() {
                                        body.push_str(after);
                                    }
                                    state = State::InBody(id);
                                }
                            } else {
                                state = State::SeekOpenBrace(id);
                            }
                        }
                    }
                }
                State::SeekOpenBrace(id) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() || trimmed.starts_with("//") {
                        continue;
                    }
                    if let Some(after) = trimmed.strip_prefix('{') {
                        body.clear();
                        if let Some(close_pos) = after.find('}') {
                            entries.insert(id, after[..close_pos].to_string());
                            state = State::SeekHeader;
                        } else {
                            if !after.is_empty() {
                                body.push_str(after);
                            }
                            state = State::InBody(id);
                        }
                    } else {
                        // 非预期行回到寻头态
                        state = State::SeekHeader;
                    }
                }
                State::InBody(id) => {
                    if line.trim_start().starts_with('}') {
                        entries.insert(id, std::mem::take(&mut body));
                        state = State::SeekHeader;
                    } else {
                        if !body.is_empty() {
                            body.push('\n');
                        }
                        body.push_str(line);
                    }
                }
            }
        }

        Self { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, id: i32) -> Option<&str> {
        self.entries.get(&id).map(String::as_str)
    }

    /// `FUN_6f6c9280`＋`FUN_6f6d0ca0`：非 `TRIGSTR_` 原样返；命中前缀时查表，
    /// 命中返回条目文本，miss 返回 `""`（`DAT_6f950d90` 空串，E-0321 增补 Q4-E2/E3）。
    pub fn expand_in_place(&self, text: &str) -> String {
        match trigstr_index(text) {
            None => text.to_string(),
            Some(idx) => self.entries.get(&idx).cloned().unwrap_or_default(),
        }
    }
}

fn parse_wts_key(s: &str) -> Option<i32> {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    let mut neg = false;
    if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
        neg = bytes[i] == b'-';
        i += 1;
    }
    let start = i;
    let mut acc: i64 = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        acc = acc
            .saturating_mul(10)
            .saturating_add((bytes[i] - b'0') as i64);
        i += 1;
    }
    if i == start {
        return None;
    }
    let signed = if neg { -acc } else { acc };
    Some(signed.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_bom_comments_multiline_and_expand() {
        let raw = b"\xEF\xBB\xBF// header comment\r\nSTRING 50000\r\n{\r\nDotA v6.83d\r\n}\r\n\r\nSTRING 50001\r\n// map desc\r\n{\r\nLine 1\r\nLine 2\r\n}\r\n";
        let tbl = WtsTable::parse(raw);
        assert_eq!(tbl.len(), 2);
        assert_eq!(tbl.get(50000), Some("DotA v6.83d"));
        assert_eq!(tbl.get(50001), Some("Line 1\nLine 2"));
        assert_eq!(tbl.expand_in_place("TRIGSTR_50000"), "DotA v6.83d");
        assert_eq!(tbl.expand_in_place("TRIGSTR_99999"), "");
        assert_eq!(tbl.expand_in_place("PlainMap"), "PlainMap");
    }
}
