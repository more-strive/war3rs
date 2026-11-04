//! 表达式解析（Parser 的第三个 impl 块）：优先级爬升链
//! `or < and < 比较 < 加减 < 乘除 < 一元`（对齐 pjass 优先级表），
//! 以及 primary（字面量/代码引用/括号/调用/数组取值/裸变量）。
//! 词法消费助手在 [`super`]；声明与语句在 [`super::decl`]。

use crate::ast::*;
use crate::lexer::{Spanned, Tok};

use super::{err, PResult, Parser};

impl Parser {
    pub(super) fn expr(&mut self) -> PResult<Expr> {
        self.or_expr()
    }

    fn or_expr(&mut self) -> PResult<Expr> {
        let mut lhs = self.and_expr()?;
        while self.eat_kw(&Tok::KwOr) {
            let rhs = self.and_expr()?;
            lhs = Expr {
                line: lhs.line,
                kind: ExprKind::Binary {
                    op: BinOp::Or,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
            };
        }
        Ok(lhs)
    }

    fn and_expr(&mut self) -> PResult<Expr> {
        let mut lhs = self.cmp_expr()?;
        while self.eat_kw(&Tok::KwAnd) {
            let rhs = self.cmp_expr()?;
            lhs = Expr {
                line: lhs.line,
                kind: ExprKind::Binary {
                    op: BinOp::And,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
            };
        }
        Ok(lhs)
    }

    fn cmp_expr(&mut self) -> PResult<Expr> {
        let mut lhs = self.add_expr()?;
        loop {
            let op = match self.peek().map(|s| &s.tok) {
                Some(Tok::Eq) => BinOp::Eq,
                Some(Tok::NotEq) => BinOp::NotEq,
                Some(Tok::Lt) => BinOp::Lt,
                Some(Tok::Le) => BinOp::Le,
                Some(Tok::Gt) => BinOp::Gt,
                Some(Tok::Ge) => BinOp::Ge,
                _ => return Ok(lhs),
            };
            self.pos += 1;
            let rhs = self.add_expr()?;
            lhs = Expr {
                line: lhs.line,
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
            };
        }
    }

    fn add_expr(&mut self) -> PResult<Expr> {
        let mut lhs = self.mul_expr()?;
        loop {
            let op = match self.peek().map(|s| &s.tok) {
                Some(Tok::Plus) => BinOp::Add,
                Some(Tok::Minus) => BinOp::Sub,
                _ => return Ok(lhs),
            };
            self.pos += 1;
            let rhs = self.mul_expr()?;
            lhs = Expr {
                line: lhs.line,
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
            };
        }
    }

    fn mul_expr(&mut self) -> PResult<Expr> {
        let mut lhs = self.unary_expr()?;
        loop {
            let op = match self.peek().map(|s| &s.tok) {
                Some(Tok::Star) => BinOp::Mul,
                Some(Tok::Slash) => BinOp::Div,
                _ => return Ok(lhs),
            };
            self.pos += 1;
            let rhs = self.unary_expr()?;
            lhs = Expr {
                line: lhs.line,
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
            };
        }
    }

    fn unary_expr(&mut self) -> PResult<Expr> {
        let line = self.line();
        if self.eat_kw(&Tok::KwNot) {
            let inner = self.unary_expr()?;
            return Ok(Expr {
                line,
                kind: ExprKind::Unary {
                    op: UnOp::Not,
                    expr: Box::new(inner),
                },
            });
        }
        if self.eat_kw(&Tok::Minus) {
            let inner = self.unary_expr()?;
            return Ok(Expr {
                line,
                kind: ExprKind::Unary {
                    op: UnOp::Neg,
                    expr: Box::new(inner),
                },
            });
        }
        self.primary()
    }

    fn primary(&mut self) -> PResult<Expr> {
        let line = self.line();
        let kind = match self.bump() {
            Some(Spanned {
                tok: Tok::Int(v), ..
            }) => ExprKind::Int(v),
            Some(Spanned {
                tok: Tok::Real(v), ..
            }) => ExprKind::Real(v),
            Some(Spanned {
                tok: Tok::Str(s), ..
            }) => ExprKind::Str(s),
            Some(Spanned {
                tok: Tok::FourCC(code),
                ..
            }) => ExprKind::FourCC(code),
            Some(Spanned {
                tok: Tok::KwTrue, ..
            }) => ExprKind::Bool(true),
            Some(Spanned {
                tok: Tok::KwFalse, ..
            }) => ExprKind::Bool(false),
            Some(Spanned {
                tok: Tok::KwNull, ..
            }) => ExprKind::Null,
            Some(Spanned {
                tok: Tok::KwFunction,
                ..
            }) => {
                // 代码引用：function NAME
                let (name, _) = self.expect_ident("function 后的函数名")?;
                ExprKind::CodeRef(name)
            }
            Some(Spanned {
                tok: Tok::LParen, ..
            }) => {
                let e = self.expr()?;
                self.expect(&Tok::RParen, "`)`")?;
                return Ok(e);
            }
            Some(Spanned {
                tok: Tok::Ident(name),
                ..
            }) => {
                // name(args) 调用 / name[i] 数组取值 / 裸变量
                return Ok(match self.peek().map(|s| &s.tok) {
                    Some(Tok::LParen) => {
                        let args = self.paren_args()?;
                        Expr {
                            line,
                            kind: ExprKind::Call { name, args },
                        }
                    }
                    Some(Tok::LBracket) => {
                        self.pos += 1;
                        let index = self.expr()?;
                        self.expect(&Tok::RBracket, "`]`")?;
                        Expr {
                            line,
                            kind: ExprKind::Index {
                                name,
                                index: Box::new(index),
                            },
                        }
                    }
                    _ => Expr {
                        line,
                        kind: ExprKind::Var(name),
                    },
                });
            }
            Some(s) => {
                return Err(err(line, format!("表达式起点不该是 {:?}", s.tok)));
            }
            None => return Err(err(line, "表达式提前结束")),
        };
        Ok(Expr { line, kind })
    }
}
