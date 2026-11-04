//! 类型检查的表达式与调用推断层（Checker 的第二个 impl 块）：
//! pjass canconvertbuf / 调用元数与参型 / 表达式定型 / binop·比较·相等规则。
//! 声明与语句遍历在 [`super`]；类型表在 [`super::types`]。

use std::collections::HashMap;

use crate::ast::*;

use super::types::*;
use super::Checker;

impl Checker {
    /// pjass canconvertbuf：赋值/传参/条件语境的单向兼容
    pub(super) fn can_convert(&mut self, line: u32, from: Ty, to: Ty) {
        if matches!(from, TY_ANY | TY_NONE) || matches!(to, TY_ANY | TY_NONE) {
            return;
        }
        if self.types.derived_from(from, to) {
            return;
        }
        let (pf, pt) = (self.types.primitive(from), self.types.primitive(to));
        // null 可去任何地方——除 boolean 外（pjass 原文如此）
        if pf == TY_NULL && pt != TY_BOOLEAN {
            return;
        }
        if pf == TY_INTEGER && matches!(pt, TY_REAL | TY_INTEGER) {
            return;
        }
        if pf == pt && matches!(pf, TY_BOOLEAN | TY_STRING | TY_REAL | TY_INTEGER | TY_CODE) {
            return;
        }
        self.err(
            line,
            format!(
                "无法从 {} 转换到 {}",
                self.types.name(from),
                self.types.name(to)
            ),
        );
    }

    pub(super) fn resolve_type(&mut self, line: u32, name: &str) -> Ty {
        match self.types.get(name) {
            Some(t) => t,
            None => {
                self.err(line, format!("未知类型 {name}"));
                TY_ANY
            }
        }
    }

    /// 变量查名：局部 → 全局 → 函数名（给专门报错）→ 未声明。返回克隆防借用纠缠
    pub(super) fn lookup_var(
        &mut self,
        name: &str,
        locals: &HashMap<String, VarInfo>,
        line: u32,
    ) -> Option<VarInfo> {
        if let Some(v) = locals.get(name) {
            return Some(v.clone());
        }
        if let Some(v) = self.globals.get(name) {
            return Some(v.clone());
        }
        if self.funcs.contains_key(name) {
            self.err(line, format!("不能把函数 {name} 当变量用"));
            return None;
        }
        self.err(line, format!("未声明变量 {name}"));
        None
    }

    pub(super) fn check_call(
        &mut self,
        name: &str,
        args: &[Expr],
        line: u32,
        locals: &HashMap<String, VarInfo>,
    ) -> Option<Ty> {
        // 递归禁令：先声明后使用 ⇒ 调用图只可能有自环。pjass 只查局部
        // 声明处的自调用；war3 编译器全面禁递归，这里按 war3 收紧
        if Some(name) == self.cur_func.as_deref() {
            self.err(
                line,
                format!("递归调用 {name}（JASS 编译期禁止，ExecuteFunc 是唯一逃逸）"),
            );
        }
        let Some(sig) = self.funcs.get(name).cloned() else {
            self.err(line, format!("未声明函数 {name}"));
            for a in args {
                self.expr(a, locals);
            }
            return Some(TY_ANY);
        };
        let atys: Vec<Ty> = args.iter().map(|a| self.expr(a, locals)).collect();
        if atys.len() > sig.params.len() {
            self.err(
                line,
                format!(
                    "调用 {name} 参数过多（给了 {}，要 {}）",
                    atys.len(),
                    sig.params.len()
                ),
            );
        } else if atys.len() < sig.params.len() {
            self.err(
                line,
                format!(
                    "调用 {name} 参数不足（给了 {}，要 {}）",
                    atys.len(),
                    sig.params.len()
                ),
            );
        }
        for (got, want) in atys.iter().zip(sig.params.iter()) {
            self.can_convert(line, *got, *want);
        }
        sig.ret
    }

    // ---- 表达式 ----

    pub(super) fn expr(&mut self, e: &Expr, locals: &HashMap<String, VarInfo>) -> Ty {
        match &e.kind {
            ExprKind::Int(_) | ExprKind::FourCC(_) => TY_INTEGER,
            ExprKind::Real(_) => TY_REAL,
            ExprKind::Str(_) => TY_STRING,
            ExprKind::Bool(_) => TY_BOOLEAN,
            ExprKind::Null => TY_NULL,
            ExprKind::CodeRef(_) => TY_CODE,
            ExprKind::Var(name) => {
                let Some(v) = self.lookup_var(name, locals, e.line) else {
                    return TY_ANY;
                };
                if v.is_array {
                    self.err(e.line, format!("数组 {name} 取值缺索引"));
                }
                v.ty
            }
            ExprKind::Index { name, index } => {
                let v = self.lookup_var(name, locals, e.line);
                let it = self.expr(index, locals);
                self.can_convert(index.line, it, TY_INTEGER);
                match v {
                    Some(v) => {
                        if !v.is_array {
                            self.err(e.line, format!("{name} 不是数组"));
                        }
                        v.ty
                    }
                    None => TY_ANY,
                }
            }
            // 当表达式用的 nothing 函数 → TY_NONE（pjass 的 gNothing）
            ExprKind::Call { name, args } => self
                .check_call(name, args, e.line, locals)
                .unwrap_or(TY_NONE),
            ExprKind::Unary { op, expr } => {
                let t = self.expr(expr, locals);
                match op {
                    UnOp::Not => {
                        self.can_convert(expr.line, t, TY_BOOLEAN);
                        TY_BOOLEAN
                    }
                    UnOp::Neg => {
                        // pjass isnumeric：原语须 integer/real/any
                        match self.types.primitive(t) {
                            TY_INTEGER | TY_REAL | TY_ANY => t,
                            _ => {
                                self.err(e.line, "一元减号要求数值类型");
                                t
                            }
                        }
                    }
                }
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let a = self.expr(lhs, locals);
                let b = self.expr(rhs, locals);
                match op {
                    BinOp::And | BinOp::Or => {
                        self.can_convert(lhs.line, a, TY_BOOLEAN);
                        self.can_convert(rhs.line, b, TY_BOOLEAN);
                        TY_BOOLEAN
                    }
                    BinOp::Eq | BinOp::NotEq => {
                        self.check_eq(e.line, a, b);
                        TY_BOOLEAN
                    }
                    BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                        self.check_comparison(e.line, a, b);
                        TY_BOOLEAN
                    }
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => self.binop(e.line, a, b),
                }
            }
        }
    }

    /// pjass binop：int×int→int、string×string→string（拼串）、
    /// any 传染另一侧、数值混合→real；否则报错并按 real 继续
    fn binop(&mut self, line: u32, a: Ty, b: Ty) -> Ty {
        let (pa, pb) = (self.types.primitive(a), self.types.primitive(b));
        if pa == TY_INTEGER && pb == TY_INTEGER {
            return TY_INTEGER;
        }
        if pa == TY_STRING && pb == TY_STRING {
            return TY_STRING;
        }
        if a == TY_ANY {
            return b;
        }
        if b == TY_ANY {
            return a;
        }
        let numeric = |t: Ty| matches!(t, TY_INTEGER | TY_REAL);
        if !numeric(pa) || !numeric(pb) {
            self.err(
                line,
                "二元算术运算符类型不当（仅 int/real 算术与 string 拼接）",
            );
        }
        TY_REAL
    }

    /// pjass checkcomparison（< <= > >=）：两边原语须数值；两个 null 报错
    /// （单边 null + 数值放行——pjass 原文如此）
    fn check_comparison(&mut self, line: u32, a: Ty, b: Ty) {
        let (pa, pb) = (self.types.primitive(a), self.types.primitive(b));
        let bad = |t: Ty| matches!(t, TY_STRING | TY_HANDLE | TY_CODE | TY_BOOLEAN);
        if bad(pa) || bad(pb) {
            self.err(line, "比较大小只适用于 integer/real");
            return;
        }
        if pa == TY_NULL && pb == TY_NULL {
            self.err(line, "不能比较两个 null 的大小");
        }
    }

    /// pjass checkeqtest（== !=）：数值互比、任一侧 null、同原语类型之外报错
    fn check_eq(&mut self, line: u32, a: Ty, b: Ty) {
        let (pa, pb) = (self.types.primitive(a), self.types.primitive(b));
        let numeric = |t: Ty| matches!(t, TY_INTEGER | TY_REAL);
        if (numeric(pa) && numeric(pb)) || pa == TY_NULL || pb == TY_NULL || pa == pb {
            return;
        }
        self.err(line, "相等比较两边类型不同（数值互比除外）");
    }
}
