//! FDF 词法（语料实证规则）。
//!
//! 证据锚：docs/EVIDENCE.md E-0010（66 档全量语料归纳，文法缺口 0）。词法规则
//! 为语料实证面：`//` 行注释与 `/* */` 块注释**引号感知**（值串含
//! `"http：//www.battle.net"`，E-0010 §过程修正；注释可含中文，GlobalStrings:82）；
//! 串内 `\x` 转义对原样保留；标识符 [A-Za-z_][A-Za-z0-9_]* 外加**非 ASCII 字母**
//! （语料实证：3 行 WEB_WARNING* 值含未转义内嵌引号，其后的中文尾巴在
//! E-0010 归纳中被按标识符吸收——本词法保持同口径，861 计数锚依赖之；
//! 原版词法器对非 ASCII 字节的行为未取证，E-0019 未决）；数字字面
//! [-]?[0-9][0-9A-Za-z.-]*（保留原文，不解释进制/浮点语义——逐 token 语义
//! 未取证，E-0019 未决）。
//! 注意：本词法**不是** Game.dll FUN_6f06d6d0 状态机词法器的逐态复刻
//! （转移表未提取，E-0014/0019 未决）；其契约等价性由 66 档语料全量解析锚定。

/// FDF token。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    /// "…" 串字面（保留内部转义对原文）。
    Str(String),
    /// 标识符/关键字。
    Ident(String),
    /// 数字字面（保留原文）。
    Num(String),
    LBrace,
    RBrace,
    Comma,
}

impl Token {
    /// 值形状名（统计/错误信息用；对应 E-0010 归纳的形状串）。
    pub fn shape(&self) -> &'static str {
        match self {
            Token::Str(_) => "STR",
            Token::Ident(_) => "ID",
            Token::Num(_) => "NUM",
            Token::LBrace => "{",
            Token::RBrace => "}",
            Token::Comma => ",",
        }
    }
}

/// 词法错误（带行号）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub line: usize,
    pub ch: char,
}

/// 去除 UTF-8 BOM（三个 Strings 文件带 BOM，E-0007 §二）。
pub fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || (!c.is_ascii() && c.is_alphabetic())
}

fn is_ident_cont(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || (!c.is_ascii() && c.is_alphanumeric())
}

/// 全文词法。注释剥离与串识别交织（引号感知）；返回带行号的 token 流。
pub fn tokenize(text: &str) -> Result<Vec<(Token, usize)>, LexError> {
    let s: Vec<char> = strip_bom(text).chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;
    while i < s.len() {
        let c = s[i];
        match c {
            '\n' => {
                line += 1;
                i += 1;
            }
            ' ' | '\t' | '\r' => i += 1,
            '"' => {
                let mut buf = String::new();
                i += 1;
                loop {
                    if i >= s.len() {
                        return Err(LexError { line, ch: '"' });
                    }
                    let d = s[i];
                    if d == '\\' && i + 1 < s.len() {
                        // 转义对原样保留（语料实证；语义解释未取证）
                        buf.push(d);
                        buf.push(s[i + 1]);
                        if s[i + 1] == '\n' {
                            line += 1;
                        }
                        i += 2;
                        continue;
                    }
                    if d == '"' {
                        i += 1;
                        break;
                    }
                    if d == '\n' {
                        line += 1;
                    }
                    buf.push(d);
                    i += 1;
                }
                out.push((Token::Str(buf), line));
            }
            '/' if i + 1 < s.len() && s[i + 1] == '/' => {
                while i < s.len() && s[i] != '\n' {
                    i += 1;
                }
            }
            '/' if i + 1 < s.len() && s[i + 1] == '*' => {
                i += 2;
                while i + 1 < s.len() && !(s[i] == '*' && s[i + 1] == '/') {
                    if s[i] == '\n' {
                        line += 1;
                    }
                    i += 1;
                }
                i += 2;
            }
            '{' => {
                out.push((Token::LBrace, line));
                i += 1;
            }
            '}' => {
                out.push((Token::RBrace, line));
                i += 1;
            }
            ',' => {
                out.push((Token::Comma, line));
                i += 1;
            }
            c if is_ident_start(c) => {
                let mut buf = String::new();
                while i < s.len() && is_ident_cont(s[i]) {
                    buf.push(s[i]);
                    i += 1;
                }
                out.push((Token::Ident(buf), line));
            }
            c if c.is_ascii_digit() || c == '-' => {
                let mut buf = String::new();
                buf.push(c);
                i += 1;
                while i < s.len() && (s[i].is_ascii_alphanumeric() || s[i] == '.' || s[i] == '-') {
                    buf.push(s[i]);
                    i += 1;
                }
                out.push((Token::Num(buf), line));
            }
            _ => {
                // 语料事实：zh-CN 本地化尾巴含非 ASCII 标点（如全角 ？，GlobalStrings
                // WEB_WARNING* 3 行）；E-0010 归纳将其按可忽略字符吸收（0 缺口）。
                // 非 ASCII 非字母数字 → 跳过；ASCII 未知字符仍报错（语料不存在）。
                if c.is_ascii() {
                    return Err(LexError { line, ch: c });
                }
                i += 1;
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E-0010 §过程修正：串内 `//` 不是注释（GlobalStrings.fdf 实文）。
    #[test]
    fn slash_in_string_is_not_comment() {
        let toks = tokenize("A \"http：//www.battle.net\", B").unwrap();
        assert_eq!(
            toks[1].0,
            Token::Str("http：//www.battle.net".to_string())
        );
        assert_eq!(toks[3].0, Token::Ident("B".to_string()));
    }

    #[test]
    fn comments_and_tokens() {
        let toks = tokenize("// 行注\r\nFrame \"DIALOG\" {\r\n Width 0.2,\r\n} /* 块注 */").unwrap();
        let shapes: Vec<&str> = toks.iter().map(|(t, _)| t.shape()).collect();
        assert_eq!(shapes, vec!["ID", "STR", "{", "ID", "NUM", ",", "}"]);
    }
}
