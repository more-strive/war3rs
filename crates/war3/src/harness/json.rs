//! harness 内置严格 JSON 值类型 + 解析/序列化（E-0107）。
//!
//! 依赖纪律：本 crate 不引第三方 JSON 库——serde_json 的
//! `impl PartialEq<Value> for usize` 等实现会在 feature 统一启用时污染
//! 全 workspace 测试目标的名字解析环境（E-0103 测试 `.sum()` 推理歧义实证，
//! 2026-11-11 本刀首跑发现），故按项目手写解析口径（同 mpq/fdf 先例）自给。
//!
//! 严格性：只接受 RFC 8259 子集——整数（i128 域、无前导零，拒浮点/指数）、字符串
//! （完整转义含 \uXXXX 四位十六进制与代理对）、bool、null、数组、对象（键 BTreeMap 定序）；
//! 尾随内容、超深嵌套（>64）、非法转义一律报错。序列化键序确定、转义最小集。

use std::collections::BTreeMap;

/// JSON 值（harness 严格子集；数字整数 i128）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Int(i128),
    Str(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

/// JSON 错误（偏移 + 原因）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub offset: usize,
    pub message: String,
}

impl core::fmt::Display for JsonError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "json error at byte {}: {}", self.offset, self.message)
    }
}

const MAX_DEPTH: usize = 64;

/// 解析整段文本（尾随非空白内容报错）。
pub fn parse(text: &str) -> Result<JsonValue, JsonError> {
    let mut p = Parser {
        bytes: text.as_bytes(),
        pos: 0,
    };
    p.skip_ws();
    let v = p.parse_value(0)?;
    p.skip_ws();
    if p.pos != p.bytes.len() {
        return Err(p.err("尾随内容"));
    }
    Ok(v)
}

impl JsonValue {
    /// 取对象字段。
    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            JsonValue::Object(m) => m.get(key),
            _ => None,
        }
    }

    /// 视为对象（非对象返回 None）。
    pub fn object(&self) -> Option<&BTreeMap<String, JsonValue>> {
        match self {
            JsonValue::Object(m) => Some(m),
            _ => None,
        }
    }

    /// 视为数组（非数组返回 None）。
    pub fn array(&self) -> Option<&[JsonValue]> {
        match self {
            JsonValue::Array(items) => Some(items),
            _ => None,
        }
    }

    /// 按 u64 取整数（负值/超域返回 None）。
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            JsonValue::Int(n) if *n >= 0 && *n <= u64::MAX as i128 => Some(*n as u64),
            _ => None,
        }
    }

    /// 按 i64 取整数（超域返回 None）。
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            JsonValue::Int(n) if *n >= i64::MIN as i128 && *n <= i64::MAX as i128 => {
                Some(*n as i64)
            }
            _ => None,
        }
    }

    /// 按 &str 取字符串。
    pub fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::Str(s) => Some(s),
            _ => None,
        }
    }

    /// 序列化（键序确定；无空白最小形式）。
    pub fn to_json_string(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            JsonValue::Null => out.push_str("null"),
            JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            JsonValue::Int(n) => out.push_str(&n.to_string()),
            JsonValue::Str(s) => write_escaped(s, out),
            JsonValue::Array(items) => {
                out.push('[');
                for (i, v) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    v.write(out);
                }
                out.push(']');
            }
            JsonValue::Object(map) => {
                out.push('{');
                for (i, (k, v)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_escaped(k, out);
                    out.push(':');
                    v.write(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_escaped(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn err(&self, message: impl Into<String>) -> JsonError {
        JsonError {
            offset: self.pos,
            message: message.into(),
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, b: u8) -> Result<(), JsonError> {
        if self.peek() == Some(b) {
            self.pos += 1;
            Ok(())
        } else {
            Err(self.err(format!("期望 {:#04x}", b)))
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        if depth > MAX_DEPTH {
            return Err(self.err("嵌套超深"));
        }
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(depth),
            Some(b'[') => self.parse_array(depth),
            Some(b'"') => Ok(JsonValue::Str(self.parse_string()?)),
            Some(b't') => self.parse_lit("true", JsonValue::Bool(true)),
            Some(b'f') => self.parse_lit("false", JsonValue::Bool(false)),
            Some(b'n') => self.parse_lit("null", JsonValue::Null),
            Some(c) if c == b'-' || c.is_ascii_digit() => self.parse_int(),
            _ => Err(self.err("非法值起始字节")),
        }
    }

    fn parse_lit(&mut self, lit: &str, v: JsonValue) -> Result<JsonValue, JsonError> {
        if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len();
            Ok(v)
        } else {
            Err(self.err(format!("非法字面量（期望 {lit}）")))
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        self.expect(b'{')?;
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonValue::Object(map));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            self.expect(b':')?;
            let value = self.parse_value(depth + 1)?;
            if map.insert(key, value).is_some() {
                return Err(self.err("重复对象键"));
            }
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonValue::Object(map));
                }
                _ => return Err(self.err("对象期望 , 或 }")),
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            let value = self.parse_value(depth + 1)?;
            items.push(value);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonValue::Array(items));
                }
                _ => return Err(self.err("数组期望 , 或 ]")),
            }
        }
    }

    /// 整数（可选负号；i128 域；无前导零（-0 合法）；拒浮点/指数——本 schema 只用整数）。
    fn parse_int(&mut self) -> Result<JsonValue, JsonError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        if self.peek() == Some(b'0')
            && matches!(self.bytes.get(self.pos + 1), Some(c) if c.is_ascii_digit())
        {
            return Err(self.err("整数前导零不受支持"));
        }
        let digits_start = self.pos;
        while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
            self.pos += 1;
        }
        if self.pos == digits_start {
            return Err(self.err("数字缺数字位"));
        }
        if matches!(self.peek(), Some(b'.' | b'e' | b'E')) {
            return Err(self.err("浮点/指数不受支持（harness 只用整数）"));
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| self.err("非 UTF-8 数字"))?;
        // JSON 整数语法直接落 i128 域；超域由 parse 失败报出。
        let n: i128 = text.parse().map_err(|_| self.err("整数超 i128 域"))?;
        Ok(JsonValue::Int(n))
    }

    fn parse_string(&mut self) -> Result<String, JsonError> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let c = self.peek().ok_or_else(|| self.err("字符串未闭合"))?;
            self.pos += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = self.peek().ok_or_else(|| self.err("转义未闭合"))?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.parse_hex4()?;
                            let ch = if (0xD800..0xDC00).contains(&hi) {
                                // 高代理：必须跟 \uXXXX 低代理。
                                if self.peek() != Some(b'\\') {
                                    return Err(self.err("代理对缺低半"));
                                }
                                self.pos += 1;
                                if self.peek() != Some(b'u') {
                                    return Err(self.err("代理对缺 \\u"));
                                }
                                self.pos += 1;
                                let lo = self.parse_hex4()?;
                                if !(0xDC00..0xE000).contains(&lo) {
                                    return Err(self.err("低代理越域"));
                                }
                                let cp =
                                    0x1_0000 + ((hi as u32 - 0xD800) << 10) + (lo as u32 - 0xDC00);
                                char::from_u32(cp).ok_or_else(|| self.err("非法码点"))?
                            } else if (0xDC00..0xE000).contains(&hi) {
                                return Err(self.err("孤立低代理"));
                            } else {
                                char::from_u32(hi as u32).ok_or_else(|| self.err("非法码点"))?
                            };
                            out.push(ch);
                        }
                        _ => return Err(self.err("非法转义字符")),
                    }
                }
                c if c < 0x20 => return Err(self.err("字符串内裸控制字符")),
                c if c < 0x80 => out.push(c as char),
                _ => {
                    // 多字节 UTF-8：从本字节（循环已前进口 1）按 UTF-8 整体解码。
                    let lead = self.pos - 1;
                    let rest = &self.bytes[lead..];
                    let s = std::str::from_utf8(rest).map_err(|_| self.err("非 UTF-8 内容"))?;
                    let ch = s.chars().next().ok_or_else(|| self.err("空内容"))?;
                    out.push(ch);
                    self.pos = lead + ch.len_utf8();
                }
            }
        }
    }

    /// 严格四位 ASCII 十六进制；拒绝符号与非十六进制字符。
    fn parse_hex4(&mut self) -> Result<u16, JsonError> {
        if self.pos + 4 > self.bytes.len() {
            return Err(self.err("\\uXXXX 截断"));
        }
        let raw = &self.bytes[self.pos..self.pos + 4];
        if !raw.iter().all(|b| b.is_ascii_hexdigit()) {
            return Err(self.err("\\uXXXX 只允许四位十六进制字符"));
        }
        let text = std::str::from_utf8(raw).map_err(|_| self.err("非 UTF-8 十六进制"))?;
        let v = u16::from_str_radix(text, 16).map_err(|_| self.err("非法十六进制"))?;
        self.pos += 4;
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bare_int(text: &str) -> Result<JsonValue, JsonError> {
        let mut p = Parser {
            bytes: text.as_bytes(),
            pos: 0,
        };
        p.parse_int()
    }

    fn bare_hex4(text: &str) -> Result<u16, JsonError> {
        let mut p = Parser {
            bytes: text.as_bytes(),
            pos: 0,
        };
        p.parse_hex4()
    }

    #[test]
    fn parses_object_with_numbers_and_strings() {
        let v = parse(r#"{"a": 1, "b": -3, "t": true, "n": null, "arr": [1,2,3]}"#).unwrap();
        assert_eq!(v.get("a").unwrap().as_u64(), Some(1));
        assert_eq!(v.get("b").unwrap().as_i64(), Some(-3));
        assert_eq!(v.get("t"), Some(&JsonValue::Bool(true)));
        assert_eq!(v.get("n"), Some(&JsonValue::Null));
        assert_eq!(v.get("arr").unwrap().as_u64(), None);
    }

    #[test]
    fn rejects_float_and_trailing() {
        assert!(parse("1.5").is_err());
        assert!(parse("1e3").is_err());
        assert!(parse("{} x").is_err());
        assert!(parse("").is_err());
    }

    #[test]
    fn roundtrip_with_escapes_and_cjk() {
        let v = JsonValue::Object(BTreeMap::from([
            ("名".into(), JsonValue::Str("值\"引\"\\反\n换行".into())),
            ("n".into(), JsonValue::Int(-12)),
        ]));
        let text = v.to_json_string();
        let back = parse(&text).unwrap();
        assert_eq!(v, back);
    }

    #[test]
    fn surrogate_pair_roundtrip() {
        let text = r#""😀""#; // U+1F600 = \uD83D\uDE00
        let v = parse(text).unwrap();
        assert_eq!(v, JsonValue::Str("😀".into()));
        let re = v.to_json_string();
        assert_eq!(re, "\"\u{1F600}\"");
    }

    #[test]
    fn duplicate_key_rejected() {
        assert!(parse(r#"{"a":1,"a":2}"#).is_err());
    }

    #[test]
    fn deterministic_key_order() {
        let v = JsonValue::Object(BTreeMap::from([
            ("b".into(), JsonValue::Int(1)),
            ("a".into(), JsonValue::Int(2)),
        ]));
        assert_eq!(v.to_json_string(), r#"{"a":2,"b":1}"#);
    }

    #[test]
    fn depth_limit_enforced() {
        let deep = "[".repeat(70) + &"]".repeat(70);
        assert!(parse(&deep).is_err());
        let ok = "[".repeat(60) + &"]".repeat(60);
        assert!(parse(&ok).is_ok());
    }

    #[test]
    fn parse_int_rejects_leading_zeros() {
        for bad in ["01", "-01", "00", "-00"] {
            assert!(bare_int(bad).is_err(), "bare_int({bad}) 必须拒绝前导零");
            assert!(parse(bad).is_err(), "parse({bad}) 必须拒绝前导零");
        }
        assert_eq!(bare_int("0"), Ok(JsonValue::Int(0)));
        assert_eq!(bare_int("-0"), Ok(JsonValue::Int(0)));
        assert_eq!(parse("0"), Ok(JsonValue::Int(0)));
        assert_eq!(parse("-0"), Ok(JsonValue::Int(0)));
    }

    #[test]
    fn parse_hex4_rejects_signed_and_nonhex() {
        assert_eq!(bare_hex4("4F60"), Ok(0x4F60));
        for bad in ["+123", "-123", "12g4", "0x41"] {
            assert!(
                bare_hex4(bad).is_err(),
                "bare_hex4({bad}) 只接受四位十六进制字符"
            );
            let text = format!("\"\\u{bad}\"");
            assert!(
                parse(&text).is_err(),
                "parse({text}) 必须拒绝带符号或非十六进制转义"
            );
        }
    }

    #[test]
    fn integer_subset_boundaries() {
        assert_eq!(parse(&i128::MAX.to_string()), Ok(JsonValue::Int(i128::MAX)));
        assert_eq!(parse(&i128::MIN.to_string()), Ok(JsonValue::Int(i128::MIN)));
        assert!(parse(&format!("{}0", i128::MAX)).is_err());
        assert!(parse(&format!("{}0", i128::MIN)).is_err());
        assert!(parse("1.0").is_err());
        assert!(parse("1e3").is_err());
    }

    #[test]
    fn unicode_escapes_chinese_and_surrogate_pair() {
        assert_eq!(
            parse(r#""\u4f60\u597d""#),
            Ok(JsonValue::Str("你好".into()))
        );
        assert_eq!(parse(r#""\uD83D\uDE00""#), Ok(JsonValue::Str("😀".into())));
        assert_eq!(parse(r#""\u00e9""#), Ok(JsonValue::Str("é".into())));
    }

    #[test]
    fn unicode_escapes_reject_illegal_forms() {
        assert!(parse(r#""\q""#).is_err());
        assert!(parse(r#""\u12""#).is_err());
        assert!(parse(r#""\uD83D""#).is_err());
        assert!(parse(r#""\uD83D\u0041""#).is_err());
        assert!(parse(r#""\uDE00""#).is_err());
    }
}
