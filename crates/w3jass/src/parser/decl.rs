//! 声明与语句解析（Parser 的第二个 impl 块）：type/native/function/globals
//! 顶层、签名、局部/全局声明、五种语句。词法消费助手在 [`super`]；
//! 表达式在 [`super::expr`]。

use crate::ast::*;
use crate::lexer::Tok;

use super::{err, starts_expr, PResult, Parser};

impl Parser {
    pub(super) fn decl(&mut self) -> PResult<Option<Decl>> {
        let line = self.line();
        match &self.peek().map(|s| s.tok.clone()) {
            Some(Tok::KwType) => {
                self.pos += 1;
                let (name, _) = self.expect_ident("type 名")?;
                self.expect(&Tok::KwExtends, "`type X extends Y`")?;
                let (extends, _) = self.expect_ident("父类型")?;
                Ok(Some(Decl::Type(TypeDecl {
                    name,
                    extends,
                    line,
                })))
            }
            Some(Tok::KwNative) | Some(Tok::KwConstant) => {
                let constant = self.eat_kw(&Tok::KwConstant);
                // `constant` 后随 native（官方 common.j）或 function（DotA 方言：
                // constant function AcidSpray_RawCode ...）。constant function 的
                // 修饰词仅作文档性——引擎按普通函数装载执行
                if constant && self.peek().is_some_and(|s| s.tok == Tok::KwFunction) {
                    self.pos += 1;
                    return self.function_body(line);
                }
                self.expect(&Tok::KwNative, "native 声明")?;
                let (name, _) = self.expect_ident("native 名")?;
                let sig = self.signature(name)?;
                Ok(Some(Decl::Native(NativeDecl {
                    constant,
                    sig,
                    line,
                })))
            }
            Some(Tok::KwFunction) => {
                self.pos += 1;
                self.function_body(line)
            }
            Some(Tok::KwGlobals) => {
                self.pos += 1;
                let mut items = Vec::new();
                loop {
                    match self.peek().map(|s| &s.tok) {
                        None => return Err(err(self.line(), "globals 块未闭合")),
                        Some(Tok::KwEndGlobals) => {
                            self.pos += 1;
                            break;
                        }
                        _ => items.push(self.global_decl()?),
                    }
                }
                Ok(Some(Decl::Globals(items)))
            }
            // 函数体结束后多写的 endfunction 等残留：报错并跳过
            _ => {
                let e = err(
                    self.line(),
                    format!("期望顶层声明，实际 {}", self.describe()),
                );
                self.pos += 1;
                Err(e)
            }
        }
    }

    /// function 声明（`function`/`constant function` 关键字已消费）
    fn function_body(&mut self, line: u32) -> PResult<Option<Decl>> {
        let (name, _) = self.expect_ident("function 名")?;
        let sig = self.signature(name)?;
        // 局部变量声明必须在语句之前（语言规定；语法层按出现的顺序收，
        // 交错顺序留给类型检查报）
        let mut locals = Vec::new();
        while self.peek().is_some_and(|s| s.tok == Tok::KwLocal) {
            locals.push(self.local_decl()?);
        }
        let mut body = Vec::new();
        loop {
            if self.peek().is_none() {
                return Err(err(self.line(), "function 未闭合（缺 endfunction）"));
            }
            if self.eat_kw(&Tok::KwEndFunction) {
                break;
            }
            body.push(self.stmt()?);
        }
        Ok(Some(Decl::Function(FuncDecl {
            sig,
            locals,
            body,
            line,
        })))
    }

    /// `takes PARAMS returns TYPE|nothing`（签名前半的名字已消费）
    fn signature(&mut self, name: String) -> PResult<Signature> {
        self.expect(&Tok::KwTakes, "`takes`")?;
        let mut params = Vec::new();
        if self.eat_kw(&Tok::KwNothing) {
            // takes nothing
        } else {
            loop {
                let (ty, _) = self.expect_ident("参数类型")?;
                // 参数名可省（官方全带名，宽松处理存量地图）
                let pname = match self.peek() {
                    Some(crate::lexer::Spanned {
                        tok: Tok::Ident(n), ..
                    }) => {
                        let n = n.clone();
                        self.pos += 1;
                        Some(n)
                    }
                    _ => None,
                };
                params.push(Param { ty, name: pname });
                if !self.eat_kw(&Tok::Comma) {
                    break;
                }
            }
        }
        self.expect(&Tok::KwReturns, "`returns`")?;
        let returns = if self.eat_kw(&Tok::KwNothing) {
            None
        } else {
            Some(self.expect_ident("返回类型")?.0)
        };
        Ok(Signature {
            name,
            params,
            returns,
        })
    }

    /// `local TYPE [array] NAME [= expr]`
    fn local_decl(&mut self) -> PResult<LocalDecl> {
        let line = self.line();
        self.expect(&Tok::KwLocal, "`local`")?;
        let (ty, _) = self.expect_ident("局部变量类型")?;
        let array = self.eat_kw(&Tok::KwArray);
        let (name, _) = self.expect_ident("局部变量名")?;
        let init = if self.eat_kw(&Tok::Assign) {
            Some(self.expr()?)
        } else {
            None
        };
        Ok(LocalDecl {
            ty,
            array,
            name,
            init,
            line,
        })
    }

    /// globals 块内一条：`[constant] TYPE [array] NAME [= expr]`
    fn global_decl(&mut self) -> PResult<GlobalDecl> {
        let line = self.line();
        let constant = self.eat_kw(&Tok::KwConstant);
        let (ty, _) = self.expect_ident("全局变量类型")?;
        let array = self.eat_kw(&Tok::KwArray);
        let (name, _) = self.expect_ident("全局变量名")?;
        let init = if self.eat_kw(&Tok::Assign) {
            Some(self.expr()?)
        } else {
            None
        };
        Ok(GlobalDecl {
            constant,
            ty,
            array,
            name,
            init,
            line,
        })
    }

    // ---- 语句 ----

    fn stmt(&mut self) -> PResult<Stmt> {
        let debug = self.eat_kw(&Tok::KwDebug);
        let line = self.line();
        let stmt = match self.peek().map(|s| s.tok.clone()) {
            Some(Tok::KwSet) => {
                self.pos += 1;
                let (name, _) = self.expect_ident("set 目标")?;
                let index = if self.eat_kw(&Tok::LBracket) {
                    let e = self.expr()?;
                    self.expect(&Tok::RBracket, "`]`")?;
                    Some(e)
                } else {
                    None
                };
                self.expect(&Tok::Assign, "`=`")?;
                let value = self.expr()?;
                Stmt::Set(SetStmt {
                    debug,
                    name,
                    index,
                    value,
                })
            }
            Some(Tok::KwCall) => {
                self.pos += 1;
                let (name, _) = self.expect_ident("call 目标")?;
                let args = self.paren_args()?;
                Stmt::Call(CallStmt { debug, name, args })
            }
            Some(Tok::KwIf) => self.if_stmt()?,
            Some(Tok::KwLoop) => {
                self.pos += 1;
                let mut body = Vec::new();
                loop {
                    match self.peek().map(|s| &s.tok) {
                        None => return Err(err(self.line(), "loop 未闭合（缺 endloop）")),
                        Some(Tok::KwEndLoop) => {
                            self.pos += 1;
                            break;
                        }
                        _ => body.push(self.stmt()?),
                    }
                }
                Stmt::Loop(body)
            }
            Some(Tok::KwExitWhen) => {
                self.pos += 1;
                Stmt::ExitWhen(self.expr()?)
            }
            Some(Tok::KwReturn) => {
                self.pos += 1;
                // `return` 后跟不能起表达式的词元 = 裸 return（返回 nothing）；
                // 官方语料有 `return //注释` 后接下一条语句的写法（demo.ai:152）
                let value = match self.peek() {
                    Some(s) if starts_expr(&s.tok) => Some(self.expr()?),
                    _ => None,
                };
                Stmt::Return { value, line }
            }
            _ => {
                return Err(err(line, format!("期望语句，实际 {}", self.describe())));
            }
        };
        Ok(stmt)
    }

    /// `if c then ... [elseif c then ...]* [else ...] endif`
    fn if_stmt(&mut self) -> PResult<Stmt> {
        self.expect(&Tok::KwIf, "`if`")?;
        let cond = self.expr()?;
        self.expect(&Tok::KwThen, "`then`")?;
        let then = self.stmts_until(&[Tok::KwElseIf, Tok::KwElse, Tok::KwEndIf])?;
        let mut else_ifs = Vec::new();
        let mut else_ = Vec::new();
        loop {
            if self.eat_kw(&Tok::KwElseIf) {
                let c = self.expr()?;
                self.expect(&Tok::KwThen, "`then`")?;
                let b = self.stmts_until(&[Tok::KwElseIf, Tok::KwElse, Tok::KwEndIf])?;
                else_ifs.push((c, b));
            } else if self.eat_kw(&Tok::KwElse) {
                else_ = self.stmts_until(&[Tok::KwEndIf])?;
                self.expect(&Tok::KwEndIf, "endif")?;
                break;
            } else if self.eat_kw(&Tok::KwEndIf) {
                break;
            } else {
                return Err(err(self.line(), "if 未闭合（期望 elseif/else/endif）"));
            }
        }
        Ok(Stmt::If(IfStmt {
            cond,
            then,
            else_ifs,
            else_,
        }))
    }

    fn stmts_until(&mut self, stops: &[Tok]) -> PResult<Vec<Stmt>> {
        let mut out = Vec::new();
        loop {
            match self.peek().map(|s| &s.tok) {
                None => {
                    return Err(err(
                        self.line(),
                        format!("块未闭合（期望 {:?} 之一）", stops.first()),
                    ))
                }
                Some(t) if stops.contains(t) => return Ok(out),
                _ => out.push(self.stmt()?),
            }
        }
    }

    /// `( expr, expr, ... )`——call 语句与函数调用表达式共用
    pub(super) fn paren_args(&mut self) -> PResult<Vec<Expr>> {
        self.expect(&Tok::LParen, "`(`")?;
        let mut args = Vec::new();
        if self.eat_kw(&Tok::RParen) {
            return Ok(args);
        }
        loop {
            args.push(self.expr()?);
            if self.eat_kw(&Tok::Comma) {
                continue;
            }
            self.expect(&Tok::RParen, "`)`")?;
            return Ok(args);
        }
    }
}
