//! JASS 词法（1.26 方言，以官方 `Scripts\common.j` / `Blizzard.j` 语料为准）
//!
//! 方言要点：
//! - 注释只有行注释 `//`；字符串只转义 `\"` 与 `\\`（其余 `\x` 原样保留，宽松处理）；
//! - 整数支持十进制与十六进制（`$FF`、`0xFF` 两种写法）；实数必须带整数部分
//!   （`4.` 合法，`.5` 不是 JASS）；
//! - 四字符码 `'AHwe'`（1..=4 字符）是整数表达式，按大端打包进 u32；
//! - 关键字全小写；标识符大小写敏感（`Foo` 与 `foo` 是两个名字）。

use crate::Diagnostic;

/// 一个词元 + 行号（1 起）
#[derive(Debug, Clone, PartialEq)]
pub struct Spanned {
    pub tok: Tok,
    pub line: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    /// 整数字面量（十进制/十六进制；一元负号在表达式层）
    Int(u32),
    Real(f32),
    /// 已解转义的字符串
    Str(String),
    /// 四字符码 `'AHwe'`（原样保留字节）
    FourCC([u8; 4]),
    // —— 关键字 ——
    KwGlobals,
    KwEndGlobals,
    KwNative,
    KwConstant,
    KwFunction,
    KwEndFunction,
    KwTakes,
    KwReturns,
    KwNothing,
    KwLocal,
    KwSet,
    KwCall,
    KwIf,
    KwThen,
    KwElseIf,
    KwElse,
    KwEndIf,
    KwLoop,
    KwExitWhen,
    KwEndLoop,
    KwReturn,
    KwType,
    KwExtends,
    KwAnd,
    KwOr,
    KwNot,
    KwArray,
    KwTrue,
    KwFalse,
    KwNull,
    KwDebug,
    // —— 符号 ——
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Assign, // =
    Plus,
    Minus,
    Star,
    Slash,
    Eq,    // ==
    NotEq, // !=
    Lt,
    Le,
    Gt,
    Ge,
}

impl Tok {
    fn keyword(s: &str) -> Option<Tok> {
        Some(match s {
            "globals" => Tok::KwGlobals,
            "endglobals" => Tok::KwEndGlobals,
            "native" => Tok::KwNative,
            "constant" => Tok::KwConstant,
            "function" => Tok::KwFunction,
            "endfunction" => Tok::KwEndFunction,
            "takes" => Tok::KwTakes,
            "returns" => Tok::KwReturns,
            "nothing" => Tok::KwNothing,
            "local" => Tok::KwLocal,
            "set" => Tok::KwSet,
            "call" => Tok::KwCall,
            "if" => Tok::KwIf,
            "then" => Tok::KwThen,
            "elseif" => Tok::KwElseIf,
            "else" => Tok::KwElse,
            "endif" => Tok::KwEndIf,
            "loop" => Tok::KwLoop,
            "exitwhen" => Tok::KwExitWhen,
            "endloop" => Tok::KwEndLoop,
            "return" => Tok::KwReturn,
            "type" => Tok::KwType,
            "extends" => Tok::KwExtends,
            "and" => Tok::KwAnd,
            "or" => Tok::KwOr,
            "not" => Tok::KwNot,
            "array" => Tok::KwArray,
            "true" => Tok::KwTrue,
            "false" => Tok::KwFalse,
            "null" => Tok::KwNull,
            "debug" => Tok::KwDebug,
            _ => return None,
        })
    }
}

/// 把源码切成词元流。任何词法错误都收集（字符串/字符码/数字各报各的行），
/// 其余文本继续扫描——语法层拿到的是"干净的尽可能多"的流
pub fn lex(src: &str) -> Result<Vec<Spanned>, Vec<Diagnostic>> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut errs = Vec::new();
    let mut i = 0usize;
    let mut line = 1u32;
    while i < b.len() {
        let c = b[i];
        match c {
            b'\n' => {
                line += 1;
                i += 1;
            }
            // 行注释：吃到行尾（注释里的一切都是字符）
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b' ' | b'\t' | b'\r' => i += 1,
            b'"' => {
                let (s, ni, e) = lex_string(b, i);
                if let Some(msg) = e {
                    errs.push(Diagnostic {
                        line,
                        msg: format!("字符串：{msg}"),
                    });
                }
                out.push(Spanned {
                    tok: Tok::Str(s),
                    line,
                });
                i = ni;
            }
            b'\'' => {
                match lex_fourcc(b, i) {
                    Ok((code, ni)) => {
                        out.push(Spanned {
                            tok: Tok::FourCC(code),
                            line,
                        });
                        i = ni;
                    }
                    Err(msg) => {
                        errs.push(Diagnostic { line, msg });
                        // 跳过这一段引号内容，避免雪崩
                        i += 1;
                        while i < b.len() && b[i] != b'\'' && b[i] != b'\n' {
                            i += 1;
                        }
                        i += 1;
                    }
                }
            }
            b'$' => match lex_hex(b, i + 1) {
                Some((v, ni)) => {
                    out.push(Spanned {
                        tok: Tok::Int(v),
                        line,
                    });
                    i = ni;
                }
                None => {
                    errs.push(Diagnostic {
                        line,
                        msg: "$ 后应是十六进制数字".into(),
                    });
                    i += 1;
                }
            },
            b'0'..=b'9' => {
                let (tok, ni) = lex_number(b, i);
                out.push(Spanned { tok, line });
                i = ni;
            }
            // 实数可省前导零：`.1` == 0.1（DotA war3map.j 实证，pjass 接受）。
            // 孤立的 `.` 仍按非法字符报（JASS 无成员访问语法）
            b'.' if b.get(i + 1).is_some_and(u8::is_ascii_digit) => {
                let (tok, ni) = lex_number(b, i);
                out.push(Spanned { tok, line });
                i = ni;
            }
            b'_' | b'A'..=b'Z' | b'a'..=b'z' => {
                let start = i;
                while i < b.len() && matches!(b[i], b'_' | b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9')
                {
                    i += 1;
                }
                let word = &src[start..i];
                out.push(Spanned {
                    tok: Tok::keyword(word).unwrap_or_else(|| Tok::Ident(word.to_string())),
                    line,
                });
            }
            _ => {
                // 符号（含双字符）
                let two = &b[i..(i + 2).min(b.len())];
                let tok = match two {
                    b"==" => Some(Tok::Eq),
                    b"!=" => Some(Tok::NotEq),
                    b"<=" => Some(Tok::Le),
                    b">=" => Some(Tok::Ge),
                    _ => None,
                };
                if let Some(tok) = tok {
                    out.push(Spanned { tok, line });
                    i += 2;
                    continue;
                }
                let tok = match c {
                    b'(' => Tok::LParen,
                    b')' => Tok::RParen,
                    b'[' => Tok::LBracket,
                    b']' => Tok::RBracket,
                    b',' => Tok::Comma,
                    b'=' => Tok::Assign,
                    b'+' => Tok::Plus,
                    b'-' => Tok::Minus,
                    b'*' => Tok::Star,
                    b'/' => Tok::Slash,
                    b'<' => Tok::Lt,
                    b'>' => Tok::Gt,
                    _ => {
                        errs.push(Diagnostic {
                            line,
                            msg: format!("无法识别的字符 {:?}", char::from(c)),
                        });
                        i += 1;
                        continue;
                    }
                };
                out.push(Spanned { tok, line });
                i += 1;
            }
        }
    }
    if errs.is_empty() {
        Ok(out)
    } else {
        Err(errs)
    }
}

/// 字符串体：返回 (内容, 新下标, 错误)。跨行即未闭合，行号不因此前进
fn lex_string(b: &[u8], start: usize) -> (String, usize, Option<&'static str>) {
    let mut s = Vec::new();
    let mut i = start + 1; // 跳过开头引号
    loop {
        match b.get(i) {
            None | Some(b'\n') => {
                return (String::from_utf8_lossy(&s).into_owned(), i, Some("未闭合"));
            }
            Some(b'"') => {
                return (String::from_utf8_lossy(&s).into_owned(), i + 1, None);
            }
            Some(b'\\') => match b.get(i + 1) {
                Some(b'"') => {
                    s.push(b'"');
                    i += 2;
                }
                Some(b'\\') => {
                    s.push(b'\\');
                    i += 2;
                }
                Some(&other) => {
                    // JASS 只定义了 \" 与 \\；其余转义原样保留（宽松：报错会把
                    // 存量地图全部挡在门外，语料里确实有 \n 之类的写法）
                    s.push(b'\\');
                    s.push(other);
                    i += 2;
                }
                None => {
                    return (String::from_utf8_lossy(&s).into_owned(), i, Some("未闭合"));
                }
            },
            // 裸 \n 在第一臂已按"未闭合"返回，这里只剩普通字符
            Some(&c) => {
                s.push(c);
                i += 1;
            }
        }
    }
}

/// 四字符码：'ABCD'（1..=4 字符）。字符占高位、缺位在低位补 \0
/// （'AB' = 0x41420000），这里原样存 4 字节，值化留给表达式层
fn lex_fourcc(b: &[u8], start: usize) -> Result<([u8; 4], usize), String> {
    let mut chars = Vec::with_capacity(4);
    let mut i = start + 1;
    while let Some(&c) = b.get(i) {
        if c == b'\'' {
            if chars.is_empty() {
                return Err("空的字符码 ''".into());
            }
            let mut code = [0u8; 4];
            for (slot, &ch) in chars.iter().take(4).enumerate() {
                code[slot] = ch;
            }
            if chars.len() > 4 {
                return Err(format!("字符码最多 4 字符，实际 {}", chars.len()));
            }
            return Ok((code, i + 1));
        }
        if c == b'\n' {
            break;
        }
        chars.push(c);
        i += 1;
    }
    Err("字符码未闭合".into())
}

/// 十六进制（$FF / 0xFF 前缀已消费）
fn lex_hex(b: &[u8], start: usize) -> Option<(u32, usize)> {
    let mut i = start;
    let mut v: u32 = 0;
    while i < b.len() && b[i].is_ascii_hexdigit() {
        let d = (b[i] as char).to_digit(16).unwrap();
        v = v.checked_mul(16)?.checked_add(d)?;
        i += 1;
    }
    if i == start {
        None
    } else {
        Some((v, i))
    }
}

/// 数字：整数（可续 0x 十六进制）或实数（必须带整数部分）
fn lex_number(b: &[u8], start: usize) -> (Tok, usize) {
    // 0x 十六进制
    if b[start] == b'0' && b.get(start + 1) == Some(&b'x') {
        return match lex_hex(b, start + 2) {
            Some((v, ni)) => (Tok::Int(v), ni),
            None => (Tok::Int(0), start + 1),
        };
    }
    let mut i = start;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    // 实数：整数部分后跟 '.'（`4.` 合法）；或 start 直接落在 '.' 上
    // （`.5` 省前导零形态，整数部分循环自然吃 0 位后落入此分支）
    if b.get(i) == Some(&b'.') {
        let mut j = i + 1;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        let text = std::str::from_utf8(&b[start..j]).unwrap_or("0");
        let v: f32 = text.parse().unwrap_or(0.0);
        return (Tok::Real(v), j);
    }
    let text = std::str::from_utf8(&b[start..i]).unwrap_or("0");
    // u32 溢出按 pjass 的行为取低 32 位（语料里 0x80000000 之类存在）
    let v = text.parse::<u32>().unwrap_or_else(|_| {
        let big = text.parse::<u64>().unwrap_or(0);
        big as u32
    });
    (Tok::Int(v), i)
}
