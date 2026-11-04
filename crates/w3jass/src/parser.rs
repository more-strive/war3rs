//! JASS 语法（递归下降，对齐 pjass 的优先级表）
//!
//! 优先级（松 → 紧）：`or` < `and` < 比较 < 加减 < 乘除 < 一元（`not` / `-`）。
//! 括号分组官方语料里没有，但 pjass 接受，一并支持（宽松优先）。
//!
//! 出错策略：顶层声明之间做再同步（跳到下一个 type/native/function/globals），
//! 尽量多报、不中断整份文件的解析。
//!
//! 模块布局（§4.1 按职责拆分）：本文件装 `parse` 入口与**词法消费助手**
//! （peek/bump/expect/resync）；声明与语句在 [`parser::decl`]、表达式优先级
//! 爬升在 [`parser::expr`]（Parser 的三个 impl 块）；测试随模块。

use crate::ast::*;
use crate::lexer::{lex, Spanned, Tok};
use crate::Diagnostic;

mod decl;
mod expr;

#[cfg(test)]
mod tests;

pub fn parse(src: &str) -> Result<Program, Vec<Diagnostic>> {
    let toks = lex(src)?;
    let mut p = Parser {
        toks,
        pos: 0,
        errs: Vec::new(),
    };
    let mut decls = Vec::new();
    while !p.at_end() {
        match p.decl() {
            Ok(Some(d)) => decls.push(d),
            Ok(None) => {}
            Err(e) => {
                p.errs.push(e);
                p.resync();
            }
        }
    }
    if p.errs.is_empty() {
        Ok(Program { decls })
    } else {
        Err(p.errs)
    }
}

struct Parser {
    toks: Vec<Spanned>,
    pos: usize,
    errs: Vec<Diagnostic>,
}

type PResult<T> = Result<T, Diagnostic>;

fn err(line: u32, msg: impl Into<String>) -> Diagnostic {
    Diagnostic {
        line,
        msg: msg.into(),
    }
}

/// 该词元能否作为一个表达式的起点（裸 `return` 判定用）
fn starts_expr(t: &Tok) -> bool {
    matches!(
        t,
        Tok::Ident(_)
            | Tok::Int(_)
            | Tok::Real(_)
            | Tok::Str(_)
            | Tok::FourCC(_)
            | Tok::KwTrue
            | Tok::KwFalse
            | Tok::KwNull
            | Tok::KwNot
            | Tok::KwFunction
            | Tok::Minus
            | Tok::LParen
    )
}

impl Parser {
    fn peek(&self) -> Option<&Spanned> {
        self.toks.get(self.pos)
    }
    fn at_end(&self) -> bool {
        self.pos >= self.toks.len()
    }
    fn line(&self) -> u32 {
        self.peek().map_or(0, |s| s.line)
    }
    fn bump(&mut self) -> Option<Spanned> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }
    /// 当前是 ident 且值等于 s（大小写敏感）
    fn eat_kw(&mut self, kw: &Tok) -> bool {
        if self.peek().is_some_and(|s| &s.tok == kw) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, kw: &Tok, what: &str) -> PResult<()> {
        if self.eat_kw(kw) {
            Ok(())
        } else {
            Err(err(
                self.line(),
                format!("期望 {what}，实际 {}", self.describe()),
            ))
        }
    }
    fn expect_ident(&mut self, what: &str) -> PResult<(String, u32)> {
        match self.peek() {
            Some(Spanned {
                tok: Tok::Ident(name),
                line,
            }) => {
                let r = (name.clone(), *line);
                self.pos += 1;
                Ok(r)
            }
            _ => Err(err(
                self.line(),
                format!("期望标识符（{what}），实际 {}", self.describe()),
            )),
        }
    }
    fn describe(&self) -> String {
        match self.peek() {
            Some(s) => format!("{:?}", s.tok),
            None => "文件结尾".into(),
        }
    }

    /// 跳到下一个顶层锚点（type/native/function/globals），或文件结束
    fn resync(&mut self) {
        while let Some(s) = self.peek() {
            if matches!(
                s.tok,
                Tok::KwType | Tok::KwNative | Tok::KwFunction | Tok::KwGlobals | Tok::KwConstant
            ) {
                // `constant` 只有后随 native/function 才是顶层锚点；
                // 否则只是 globals 块里的修饰词
                if s.tok != Tok::KwConstant {
                    return;
                }
                if matches!(
                    self.toks.get(self.pos + 1).map(|t| &t.tok),
                    Some(Tok::KwNative) | Some(Tok::KwFunction)
                ) {
                    return;
                }
            }
            self.pos += 1;
        }
    }
}
