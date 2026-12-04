// Lexer for JASS source files.

use super::{CompileError, KEYWORDS};

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Tok {
    Kw(&'static str, u16),
    Ident(String),
    Int(i32),
    Real(f32),
    /// 串字面量（解码后文本——RCString 转义集 \" \' \\ \b \f \n \r \t）。
    Str(String),
    /// 多字符运算符（`==`/`!=`/`<=`/`>=`）。
    Op2(&'static str),
    /// 单字符裸 token（引擎=字符值本身）。
    Op1(char),
}

pub(super) fn lex(src: &str, file: &str, out: &mut Vec<(Tok, usize)>) -> Result<(), CompileError> {
    let b = src.as_bytes();
    let mut i = 0usize;
    let mut line = 1usize;
    while i < b.len() {
        let c = b[i];
        match c {
            b' ' | b'\t' | b'\r' => {
                i += 1;
            }
            b'\n' => {
                line += 1;
                i += 1;
            }
            b'/' if i + 1 < b.len() && b[i + 1] == b'/' => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'A'..=b'Z' | b'a'..=b'z' => {
                let s = i;
                while i < b.len() && matches!(b[i], b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_')
                {
                    i += 1;
                }
                let word = &src[s..i];
                match KEYWORDS.iter().find(|(k, _)| *k == word) {
                    Some((k, code)) => out.push((Tok::Kw(k, *code), line)),
                    None => out.push((Tok::Ident(word.to_string()), line)),
                }
            }
            b'0' if i + 1 < b.len() && (b[i + 1] == b'x' || b[i + 1] == b'X') => {
                let s = i + 2;
                i = s;
                while i < b.len() && matches!(b[i], b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F') {
                    i += 1;
                }
                let v = i64::from_str_radix(&src[s..i], 16).map_err(|_| CompileError::Lex {
                    line,
                    what: format!("{file}: 十六进制字面量解析失败"),
                })?;
                out.push((Tok::Int(v as i32), line));
            }
            b'$' => {
                let s = i + 1;
                i = s;
                while i < b.len() && matches!(b[i], b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F') {
                    i += 1;
                }
                if s == i {
                    return Err(CompileError::Lex {
                        line,
                        what: format!("{file}: `$` 后无十六进制数字"),
                    });
                }
                let v = i64::from_str_radix(&src[s..i], 16).map_err(|_| CompileError::Lex {
                    line,
                    what: format!("{file}: `$` 十六进制字面量解析失败"),
                })?;
                out.push((Tok::Int(v as i32), line));
            }
            b'0'..=b'9' | b'.' => {
                // 八进制/real：数字与点混合（'.0'/'0.'/'0.0' 均为 real 形；
                // 纯 `0[0-7]*` 为八进制——DFA 类 0x2b/0x2e 形态）。
                let s = i;
                let mut has_dot = false;
                while i < b.len() && matches!(b[i], b'0'..=b'9' | b'.') {
                    if b[i] == b'.' {
                        if has_dot {
                            break;
                        }
                        has_dot = true;
                    }
                    i += 1;
                }
                let text = &src[s..i];
                if has_dot {
                    let v: f32 = text.parse().map_err(|_| CompileError::Lex {
                        line,
                        what: format!("{file}: real 字面量解析失败：{text}"),
                    })?;
                    out.push((Tok::Real(v), line));
                } else if text.starts_with('0') && text.len() > 1 {
                    let v = i64::from_str_radix(text, 8).map_err(|_| CompileError::Lex {
                        line,
                        what: format!("{file}: 八进制字面量解析失败：{text}"),
                    })?;
                    out.push((Tok::Int(v as i32), line));
                } else {
                    let v: i64 = text.parse().map_err(|_| CompileError::Lex {
                        line,
                        what: format!("{file}: 整数字面量溢出：{text}"),
                    })?;
                    out.push((Tok::Int(v as i32), line));
                }
            }
            b'\'' => {
                // 字符字面量（FUN_6f7fb5c0 体级转录）：`'X'`=符号扩展单字符；
                // `'ABCD'`=四字符打包〔首字符最高位字节；(int)(char) 符号
                // 扩展+i32 回绕累加〕；`'\…'` 转义〔串集+`\u`/`\U` 四位
                // 十六进制（A−F/a−f/0−9 三带解码）〕→ token 0x108（整型）。
                i += 1;
                if i >= b.len() {
                    return Err(CompileError::Lex {
                        line,
                        what: format!("{file}: 字符字面量未终结"),
                    });
                }
                if b[i] == b'\\' {
                    i += 1;
                    let Some(&e) = b.get(i) else {
                        return Err(CompileError::Lex {
                            line,
                            what: format!("{file}: 字符转义截断"),
                        });
                    };
                    if e == b'u' || e == b'U' {
                        // \u 四位十六进制（+3..+6 位；三带解码×16 累加）。
                        let mut v: i32 = 0;
                        for k in 1..=4 {
                            let Some(&h) = b.get(i + k) else {
                                return Err(CompileError::Lex {
                                    line,
                                    what: format!("{file}: \\u 转义位数不足"),
                                });
                            };
                            let d = match h {
                                b'A'..=b'F' => (h as i32) - 0x57,
                                b'a'..=b'f' => (h as i32) - 0x37,
                                b'0'..=b'9' => (h as i32) - 0x30,
                                _ => {
                                    return Err(CompileError::Lex {
                                        line,
                                        what: format!("{file}: \\u 非十六进制位"),
                                    })
                                }
                            };
                            v = v.wrapping_mul(0x10).wrapping_add(d);
                        }
                        i += 5;
                        out.push((Tok::Int(v), line));
                        continue;
                    }
                    let v = match e {
                        b'"' => 0x22,
                        b'\'' => 0x27,
                        b'\\' => 0x5c,
                        b'b' => 8,
                        b'f' => 0xc,
                        b'n' => 10,
                        b'r' => 0xd,
                        b't' => 9,
                        _ => 0,
                    };
                    // 收尾：消费闭合 `'`（转义单字符形）。
                    if b.get(i) == Some(&b'\'') {
                        i += 1;
                    }
                    out.push((Tok::Int(v), line));
                    continue;
                }
                let c1 = (b[i] as i8) as i32;
                if b.get(i + 1) == Some(&b'\'') {
                    i += 2;
                    out.push((Tok::Int(c1), line));
                    continue;
                }
                let mut v = c1;
                for k in 2..=4 {
                    let Some(&c) = b.get(i + k - 1) else {
                        return Err(CompileError::Lex {
                            line,
                            what: format!("{file}: 四字符字面量未终结"),
                        });
                    };
                    v = v.wrapping_mul(0x100).wrapping_add((c as i8) as i32);
                }
                i += 4;
                // 收尾：消费闭合 `'`。
                if b.get(i) == Some(&b'\'') {
                    i += 1;
                }
                out.push((Tok::Int(v), line));
            }
            b'"' => {
                i += 1;
                let mut val = String::new();
                loop {
                    if i >= b.len() {
                        return Err(CompileError::Lex {
                            line,
                            what: format!("{file}: 未终结串字面量"),
                        });
                    }
                    match b[i] {
                        b'"' => {
                            i += 1;
                            break;
                        }
                        b'\\' => {
                            if i + 1 >= b.len() {
                                return Err(CompileError::Lex {
                                    line,
                                    what: format!("{file}: 转义序列截断"),
                                });
                            }
                            let e = b[i + 1];
                            // RCString 转义集（FUN_6f7f4b00）；界外=default 臂原样。
                            let r = match e {
                                b'"' => '"',
                                b'\'' => '\'',
                                b'\\' => '\\',
                                b'b' => '\u{8}',
                                b'f' => '\u{c}',
                                b'n' => '\n',
                                b'r' => '\r',
                                b't' => '\t',
                                other => other as char,
                            };
                            val.push(r);
                            i += 2;
                        }
                        ch => {
                            val.push(ch as char);
                            i += 1;
                        }
                    }
                }
                out.push((Tok::Str(val), line));
            }
            b'=' | b'!' | b'<' | b'>' if i + 1 < b.len() && b[i + 1] == b'=' => {
                let op = match c {
                    b'=' => "==",
                    b'!' => "!=",
                    b'<' => "<=",
                    _ => ">=",
                };
                out.push((Tok::Op2(op), line));
                i += 2;
            }
            _ => {
                out.push((Tok::Op1(c as char), line));
                i += 1;
            }
        }
    }
    Ok(())
}
