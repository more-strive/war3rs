//! FDF 解析器前端切换（E-0086 认领面）：以 [`super::dfa`]（原版 DFA 词法器转录，
//! E-0091）为 tokenizer，向 [`super::Parser`]（定义树解析器，E-0010/E-0023 文法）
//! 供给与 [`super::lexer`] 路径同形的 `Vec<(Token, usize)>` token 流。
//!
//! **与现行路径的关系：并存桥接，不删改既有路径。** [`super::parse`]（lexer 路径）
//! 保持原样；本模块提供 [`parse`]（DFA 路径），两者共用同一 Parser 与 Document。
//!
//! # 证据口径（E-0086/E-0091 在库，零桥）
//!
//! - **语料等价锚（验收硬锚）**：66 档全量经本前端 0 错；与 lexer 路径逐文件
//!   token 流全等（token+行号）——唯一差异面 = GlobalStrings.fdf 的
//!   WEB_WARNING_LADDER_MAC 行（E-0086 事实⑥登记面：串值内嵌引号使 DFA 提前
//!   收串、后续 30 字节 zh-CN 根态不可达成死点；lexer 路径按 E-0010 口径把
//!   尾巴吸收为标识符，DFA 路径按登记重构口径跳过死点），见
//!   `tests/fdf_frontend_e0086.rs`。
//! - **类 0/1/2 过滤面（E-0187 对账定案，2026-12-10）**：原版词法器
//!   `FUN_6f06d6d0` 的 `switch(uVar1 & 0x1ff)` 无 case 0/1/2，`default:` 复原
//!   预读字节、消费整段 span 后 `goto LAB_6f06d6f7` 重扫——**这些 span 不产出
//!   token**（E-0014 伪码在库；E-0086 事实⑤括号「default strtol→0x100 路径」
//!   是歧义表述，实为「default 分支」与「case 5/6/7 的 strtol→0x100」两件事）。
//!   本前端在桥边界丢弃这三类 span（[`NON_GRAMMAR_CLASSES`]），**行为与原版
//!   等价**：两侧都不向 Parser 产出 token；不是对「解析器层数值过滤」的复刻。
//!   E-0187 事实①登记的 `cmp 0x100/0x101` 六站经对账全部落在**字面量 token
//!   域**（ReadFloat 的 0x101/0x100 分支、TokenName 的 `<0x100` 短表边界、
//!   整型值读取体的 0x100 判定、容量分桶助手的尺寸参数），无一是空白/注释
//!   过滤；故 0x100/0x101 是**整型/浮点字面量 token**（E-0085/E-0100 互证，
//!   见 [`LITERAL_INT_TOKEN`]/[`LITERAL_FLOAT_TOKEN`]），**绝不可按编号丢弃**。
//! - **类 3 块注释**：opener span 消费不出 token（E-0086 事实⑤）；跳段体
//!   `FUN_6f06d610` 未取证（E-0086 适用范围外、E-0091 未决），本桥按其参数串
//!   `*/` 的终结符形态跳至 `*/` 之后（语料 20 处块注释全经此桥，等价锚定）；
//!   未闭合块注释消费至 EOF。**未证不猜**：跳段体内部行为（如注释内词法噪声
//!   是否被原版逐 token 产出）不在本桥断言范围。
//! - **死点**：无接受态字节按登记重构口径跳 1 字节（E-0086 事实⑥；原版虚表 +8
//!   未知字符回调语义未证，E-0091 未决②），66 档语料死点恰 30 处全在
//!   GlobalStrings.fdf。
//!
//! # 不含（沿留未决）
//!
//! - E-0086 未决④（E-0011「158 名」计名口径，与过滤面无涉，沿留）；
//! - 块注释跳段体 `FUN_6f06d610` 与未知字符回调语义；
//! - 起点表第二槽差异面（恒根态 0，反证口径）；
//! - 整型值读取体 `FUN_6f07fbd0`/`FUN_6f07fc10` 的下游消费面与容量助手
//!   `FUN_6f0783f0` 的归属（E-0187 对账新登记未决）。

use super::dfa::{classes, Dfa};
use super::lexer::Token;
use super::{Document, ParseError};
use std::collections::BTreeMap;

/// 非文法类（桥边界丢弃）：类 0 空白/换行串、类 1 行注释、类 2 BOM。
///
/// 原版对它们的处置是**词法器内不出 token**（default 分支重扫，E-0187 对账），
/// 桥边界丢弃与之行为等价；三者在 [`super::dfa::token_of_class`] 返 `None`。
pub const NON_GRAMMAR_CLASSES: [u32; 3] =
    [classes::WHITESPACE, classes::LINE_COMMENT, classes::BOM];

/// 整型字面量 token（`Ordinal_575`/strtol 路径；E-0086 事实⑤、E-0014 伪码
/// case 5/6/7）。消费互证：`FUN_6f07f8b0` ReadFloat 的 `0x100` 分支、
/// `FUN_6f07f910` RD_RAW 仅接受此值（E-0085/E-0100）。
pub const LITERAL_INT_TOKEN: u32 = 0x100;

/// 浮点字面量 token（`Ordinal_574` 路径；E-0014 伪码 case 8）。消费互证：
/// ReadFloat 的 `0x101` 分支按 float 直采（E-0085）。
pub const LITERAL_FLOAT_TOKEN: u32 = 0x101;

/// 数字字面量 token 对（**文法值，任何一层都不得按编号过滤**；E-0187 对账：
/// 六处 `cmp 0x100/0x101` 是字面量类型分派，不是空白/注释过滤）。
pub const NUMERIC_LITERAL_TOKENS: [u32; 2] = [LITERAL_INT_TOKEN, LITERAL_FLOAT_TOKEN];

/// 块注释跳段桥的终结符（E-0086 事实⑤：case 3 调 `FUN_6f06d610` 参数串 `*/`
/// 的终结符形态；跳段体未取证，桥行为语料锚定）。
pub const BLOCK_COMMENT_TERMINATOR: &[u8; 2] = b"*/";

/// 前端词法错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontendError {
    /// 行号（1 基，按 span 起点前换行计数）。
    pub line: usize,
    /// 错误种类。
    pub kind: FrontendErrorKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrontendErrorKind {
    /// 单字符类字节不在 FDF 文法标点集 `{ } ,` 内（词法类 0x1d..0x37 面）。
    UnexpectedByte(u8),
    /// 类 id 在 232-case 阶梯外（无 token 可映射）。
    ClassOutsideLadder(u32),
    /// 类 4 span 未成对引号（长度 < 2，串未闭合形态）。
    UnterminatedString,
    /// token 文本非 UTF-8。
    InvalidUtf8,
}

fn err(line: usize, kind: FrontendErrorKind) -> FrontendError {
    FrontendError { line, kind }
}

/// [`lex`] 出参：token 流 + 桥接面计数（类 0/1 过滤面与死点/块注释桥的语料锚）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontendLex {
    /// 与 lexer 路径同形的 token 流（token + 1 基行号）。
    pub tokens: Vec<(Token, usize)>,
    /// 桥边界丢弃 span 逐类计数（类 0/1/2；66 档语料锚 31079/624/3，
    /// E-0086 事实⑤）。丢弃＝原版词法器不出 token（E-0187 对账），非数值过滤。
    pub dropped_by_class: BTreeMap<u32, usize>,
    /// 死点字节数（跳 1 字节重构口径；66 档语料锚 30，E-0086 事实⑥）。
    pub dead_bytes: usize,
    /// 块注释 opener 消费数（类 3 span；66 档语料锚 20，E-0086 事实⑤）。
    pub block_comments: usize,
}

/// DFA 前端词法（全文走查 + 桥接映射）。
///
/// 与 [`super::dfa::Dfa::tokenize`]（span 计数口径：类 0/1/2 span 在列、类 3 后
/// 注释体按普通 span 计噪声）不同，本函数是**面向 Parser 的桥**：非文法类丢弃
/// （原版同样不出 token）、块注释跳段桥、死点跳过、其余类按阶梯映射为 [`Token`]。
pub fn lex(dfa: &Dfa, data: &[u8]) -> Result<FrontendLex, FrontendError> {
    // 行索引：line(pos) = 1 + pos 前的 '\n' 数（与 lexer 路径行号同口径，
    // 66 档语料逐 token 行号全等锚定）。
    let newlines: Vec<usize> = data
        .iter()
        .enumerate()
        .filter(|&(_, &b)| b == b'\n')
        .map(|(i, _)| i)
        .collect();
    let line_of = |pos: usize| 1 + newlines.partition_point(|&n| n < pos);

    let mut tokens: Vec<(Token, usize)> = Vec::new();
    let mut dropped_by_class: BTreeMap<u32, usize> = BTreeMap::new();
    let mut dead_bytes = 0usize;
    let mut block_comments = 0usize;
    let mut pos = 0usize;
    while pos < data.len() {
        let Some(m) = dfa.walk(&data[pos..]) else {
            // 死点：登记重构口径跳 1 字节（E-0086 事实⑥）。
            dead_bytes += 1;
            pos += 1;
            continue;
        };
        let class = m.desc & super::dfa::CLASS_MASK;
        let start = pos;
        pos += m.len;
        match class {
            classes::BLOCK_COMMENT => {
                // 跳段桥：opener 后跳至 `*/` 之后（参数串终结符形态；未闭合至 EOF）。
                block_comments += 1;
                pos = match data[pos..]
                    .windows(2)
                    .position(|w| w == BLOCK_COMMENT_TERMINATOR)
                {
                    Some(k) => pos + k + 2,
                    None => data.len(),
                };
            }
            classes::WHITESPACE | classes::LINE_COMMENT | classes::BOM => {
                // 原版 default 分支消费 span 后重扫、不出 token（E-0187 对账）：
                // 此处丢弃即同效，**不按 token 编号判定**。
                *dropped_by_class.entry(class).or_default() += 1;
            }
            classes::STRING => {
                if m.len < 2 {
                    return Err(err(line_of(start), FrontendErrorKind::UnterminatedString));
                }
                let inner = &data[start + 1..start + m.len - 1];
                let s = str::from_utf8(inner)
                    .map_err(|_| err(line_of(start), FrontendErrorKind::InvalidUtf8))?;
                tokens.push((Token::Str(s.to_owned()), line_of(start)));
            }
            classes::INT_DEC | classes::INT_HEX | classes::INT_OCT | classes::FLOAT => {
                // 数字字面量（token 0x100/0x101）——文法值，任何一层都不过滤。
                let s = str::from_utf8(&data[start..pos])
                    .map_err(|_| err(line_of(start), FrontendErrorKind::InvalidUtf8))?;
                tokens.push((Token::Num(s.to_owned()), line_of(start)));
            }
            classes::IDENT | 9..=0x1C | 0x38..=0x10A => {
                // 标识符类 + 关键字类（9..0x1c、0x38..0x10a 阶梯域）→ 同形 Ident。
                let s = str::from_utf8(&data[start..pos])
                    .map_err(|_| err(line_of(start), FrontendErrorKind::InvalidUtf8))?;
                tokens.push((Token::Ident(s.to_owned()), line_of(start)));
            }
            0x1D..=0x37 => {
                // 单字符类：token = 字节自身（E-0086 阶梯）；FDF 文法标点仅 { } ,
                let t = match data[start] {
                    b'{' => Token::LBrace,
                    b'}' => Token::RBrace,
                    b',' => Token::Comma,
                    b => {
                        return Err(err(line_of(start), FrontendErrorKind::UnexpectedByte(b)));
                    }
                };
                tokens.push((t, line_of(start)));
            }
            other => {
                return Err(err(
                    line_of(start),
                    FrontendErrorKind::ClassOutsideLadder(other),
                ))
            }
        }
    }
    Ok(FrontendLex {
        tokens,
        dropped_by_class,
        dead_bytes,
        block_comments,
    })
}

/// DFA 前端解析（与 [`super::parse`]（lexer 路径）共用 [`super::Parser`] 与
/// [`Document`]；输入为原始字节，BOM 按类 2 span 丢弃）。
pub fn parse(dfa: &Dfa, data: &[u8]) -> Result<Document, ParseError> {
    let lexed = lex(dfa, data).map_err(|e| super::ParseError {
        line: e.line,
        message: format!("前端词法错误 {:?}", e.kind),
    })?;
    let mut parser = super::Parser {
        toks: lexed.tokens,
        pos: 0,
    };
    parser.parse_document()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 契约常量面（不需表装载；表驱动行为面由 tests/fdf_frontend_e0086.rs
    /// 以冻结 Game.dll 七表全量锚定）。
    #[test]
    fn contract_constants_match_e0187_reconciliation() {
        assert_eq!(
            NON_GRAMMAR_CLASSES,
            [classes::WHITESPACE, classes::LINE_COMMENT, classes::BOM]
        );
        assert_eq!(LITERAL_INT_TOKEN, 0x100);
        assert_eq!(LITERAL_FLOAT_TOKEN, 0x101);
        assert_eq!(NUMERIC_LITERAL_TOKENS, [0x100, 0x101]);
        assert_eq!(BLOCK_COMMENT_TERMINATOR, b"*/");
        // 非文法类不出 token（原版 default 分支重扫；E-0014 伪码/E-0187 对账）：
        // 若此处退回 Some(0x100)，「按 0x100 丢弃」就会与整数字面量撞域。
        for class in NON_GRAMMAR_CLASSES {
            assert_eq!(
                super::super::dfa::token_of_class(class, b' '),
                None,
                "类 {class} 不应产出 token（否则与 0x100 整型字面量撞域）"
            );
        }
        // 字面量 token 域由数值类独占（E-0085 ReadFloat／E-0100 RD_RAW 互证）。
        for class in [classes::INT_DEC, classes::INT_HEX, classes::INT_OCT] {
            assert_eq!(
                super::super::dfa::token_of_class(class, b'0'),
                Some(LITERAL_INT_TOKEN),
                "类 {class} 应产出整型字面量 token"
            );
        }
        assert_eq!(
            super::super::dfa::token_of_class(classes::FLOAT, b'.'),
            Some(LITERAL_FLOAT_TOKEN)
        );
    }
}
