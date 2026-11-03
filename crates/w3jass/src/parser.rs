//! JASS 语法（递归下降，对齐 pjass 的优先级表）
//!
//! 优先级（松 → 紧）：`or` < `and` < 比较 < 加减 < 乘除 < 一元（`not` / `-`）。
//! 括号分组官方语料里没有，但 pjass 接受，一并支持（宽松优先）。
//!
//! 出错策略：顶层声明之间做再同步（跳到下一个 type/native/function/globals），
//! 尽量多报、不中断整份文件的解析。

use crate::ast::*;
use crate::lexer::{lex, Spanned, Tok};
use crate::Diagnostic;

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

    // ---- 顶层 ----

    fn decl(&mut self) -> PResult<Option<Decl>> {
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
                    Some(Spanned {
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
                self.expect(&Tok::KwEndIf, "`endif`")?;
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
    fn paren_args(&mut self) -> PResult<Vec<Expr>> {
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

    // ---- 表达式（优先级爬升） ----

    pub fn expr(&mut self) -> PResult<Expr> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_ok(src: &str) -> Program {
        parse(src).unwrap_or_else(|e| panic!("{e:?}"))
    }

    #[test]
    fn full_feature_smoke() {
        let p = parse_ok(
            r#"
type myhandle extends handle

constant native ConvertRace takes integer i returns race

globals
    integer g_top = $FF
    constant real PI = 3.14
    integer array g_buf
endglobals

function Sum takes integer n, integer acc returns integer
    local integer i = 0
    loop
        exitwhen i >= n
        set acc = acc + i
        set i = i + 1
    endloop
    return acc
endfunction

function UseAll takes nothing returns nothing
    local integer fourcc = 'AHwe'
    local real half = 4. - 3.5
    if fourcc == 0x41487765 and half > 0. then
        call BJDebugMsg("sum=" + I2S(Sum(3, 0)))
    elseif not (half < 0.) then
        debug call Print("nope")
    else
        set g_buf[0] = -1
    endif
endfunction
"#,
        );
        let s = p.stats();
        assert_eq!((s.types, s.natives, s.functions, s.globals), (1, 1, 2, 3));
        // 逐形态抽检
        match &p.decls[2] {
            Decl::Globals(g) => {
                assert!(g[0].init.is_some());
                assert!(g[1].constant);
                assert!(g[2].array);
            }
            _ => panic!("decls[2] 应是 globals"),
        }
        match &p.decls[3] {
            Decl::Function(f) => {
                assert_eq!(f.sig.params.len(), 2);
                assert!(f.body.iter().any(|s| matches!(s, Stmt::Loop(_))));
                assert_eq!(f.locals.len(), 1);
            }
            _ => panic!("decls[3] 应是 function"),
        }
        match &p.decls[4] {
            Decl::Function(f) => {
                // 局部变量在 body 之前收进 locals，body[0] 直接是 if
                assert_eq!(f.locals.len(), 2);
                match &f.body[0] {
                    Stmt::If(i) => {
                        assert_eq!(i.else_ifs.len(), 1);
                        assert!(!i.else_.is_empty());
                    }
                    s => panic!("body[0] 应是 if，实为 {s:?}"),
                }
            }
            _ => panic!("decls[4] 应是 function"),
        }
    }

    #[test]
    fn precedence_matches_pjass() {
        // or < and < cmp < add < mul < unary
        let p = parse_ok("function F takes nothing returns boolean\nreturn not 1 * 2 + 3 == 4 and 5 > 2 or false\nendfunction");
        match &p.decls[0] {
            Decl::Function(f) => match &f.body[0] {
                Stmt::Return {
                    value:
                        Some(Expr {
                            kind: ExprKind::Binary { op: BinOp::Or, .. },
                            ..
                        }),
                    ..
                } => {}
                other => panic!("顶层应为 or，实为 {other:?}"),
            },
            _ => panic!(),
        }
    }

    #[test]
    fn fourcc_and_hex_values() {
        let p = parse_ok("function F takes nothing returns integer\nreturn 'AB'\nendfunction");
        match &p.decls[0] {
            Decl::Function(f) => match &f.body[0] {
                Stmt::Return {
                    value:
                        Some(Expr {
                            kind: ExprKind::FourCC(code),
                            ..
                        }),
                    ..
                } => {
                    assert_eq!(code, &[b'A', b'B', 0, 0]);
                }
                other => panic!("{other:?}"),
            },
            _ => panic!(),
        }
    }

    #[test]
    fn syntax_errors_report_lines() {
        let e = parse("function F takes nothing returns nothing\n    set = 3\nendfunction")
            .unwrap_err();
        assert!(e.iter().any(|d| d.line == 2), "{e:?}");
        // 未闭合的 globals 报行号
        let e = parse("globals\n    integer x\n").unwrap_err();
        assert!(!e.is_empty());
    }

    #[test]
    fn bare_return_and_null() {
        // demo.ai:152 的真实写法：return 后行注释，下一行照常是语句
        let p = parse_ok(
            "function F takes nothing returns nothing\n    local integer i = null\nreturn //out of date\ncall Foo()\nendfunction",
        );
        match &p.decls[0] {
            Decl::Function(f) => {
                assert!(matches!(
                    &f.locals[0].init,
                    Some(Expr {
                        kind: ExprKind::Null,
                        ..
                    })
                ));
                assert!(matches!(&f.body[0], Stmt::Return { value: None, .. }));
                assert!(matches!(&f.body[1], Stmt::Call(_)));
            }
            _ => panic!(),
        }
    }

    #[test]
    fn takes_nothing_returns_nothing_roundtrip() {
        let p = parse_ok("native noop takes nothing returns nothing");
        match &p.decls[0] {
            Decl::Native(n) => {
                assert!(n.sig.params.is_empty());
                assert!(n.sig.returns.is_none());
                assert!(!n.constant);
            }
            _ => panic!(),
        }
    }
}
