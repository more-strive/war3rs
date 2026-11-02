//! JASS 类型检查——规则逐条对齐 pjass 默认行为（lep/pjass misc.c / grammar.y 摘录），
//! 外加 war3 编译期事实（递归禁令）。每条怪癖都注了出处。
//!
//! 单遍扫描：**先声明后使用**（native 先于函数定义；函数只能调用上文声明者）。
//! 因此调用图只可能有自环——"递归禁令" = 自调用检查，互递归在语言里写不出来。
//!
//! 类型宇宙（对应 pjass 的 g* 系列）：
//! - 六个原语：integer/real/boolean/string/code/handle；用户 `type X extends Y` 挂成子树
//! - null：可转成除 boolean 外的任何类型（pjass canconvertbuf）
//! - any：错误恢复型——未声明函数调用的结果类型，与一切兼容（防级联报错）

use std::collections::HashMap;

use crate::ast::*;
use crate::Diagnostic;

/// 检查一组编译单元（按引擎装载顺序：prelude 在前，主脚本在后）。
/// 返回全部语义诊断（源序）；空 = war3 可接受
pub fn check(units: &[Program]) -> Vec<Diagnostic> {
    let mut c = Checker::default();
    for u in units {
        for d in &u.decls {
            c.decl(d);
        }
    }
    c.errs
}

/// 类型 id。0..=8 内建/哨兵，16 起用户 type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Ty(u32);

const TY_INTEGER: Ty = Ty(0);
const TY_REAL: Ty = Ty(1);
const TY_BOOLEAN: Ty = Ty(2);
const TY_STRING: Ty = Ty(3);
const TY_CODE: Ty = Ty(4);
const TY_HANDLE: Ty = Ty(5);
const TY_NULL: Ty = Ty(6);
const TY_ANY: Ty = Ty(7);
/// 被污染型（pjass gNone）：出过错后静默放行，不级联
const TY_NONE: Ty = Ty(8);
const TY_FIRST_USER: u32 = 9;

struct TypeTable {
    /// 索引即类型 id；哨兵的父为 None
    parents: Vec<Option<Ty>>,
    /// 诊断消息用名字
    names: Vec<String>,
    index: HashMap<String, Ty>,
}

impl TypeTable {
    fn new() -> Self {
        let mut t = TypeTable {
            parents: Vec::new(),
            names: Vec::new(),
            index: HashMap::new(),
        };
        for name in ["integer", "real", "boolean", "string", "code", "handle"] {
            let id = Ty(t.parents.len() as u32);
            t.parents.push(None);
            t.names.push(name.into());
            t.index.insert(name.into(), id);
        }
        // 哨兵 null/any/none（不可被声明，不入 index）
        for name in ["null", "any", "none"] {
            t.parents.push(None);
            t.names.push(name.into());
        }
        debug_assert_eq!(t.parents.len(), TY_FIRST_USER as usize);
        t
    }

    fn declare(&mut self, name: &str, parent: Ty) -> Ty {
        let id = Ty(self.parents.len() as u32);
        self.parents.push(Some(parent));
        self.names.push(name.into());
        self.index.insert(name.into(), id);
        id
    }

    fn get(&self, name: &str) -> Option<Ty> {
        self.index.get(name).copied()
    }

    fn name(&self, t: Ty) -> &str {
        self.names
            .get(t.0 as usize)
            .map(String::as_str)
            .unwrap_or("?")
    }

    /// 沿 extends 链走到根（pjass getPrimitiveAncestor）
    fn primitive(&self, t: Ty) -> Ty {
        let mut cur = t;
        while let Some(p) = self.parents[cur.0 as usize] {
            cur = p;
        }
        cur
    }

    /// to 是否在 from 的祖先链上（pjass isDerivedFrom：子→父方向兼容）
    fn derived_from(&self, from: Ty, to: Ty) -> bool {
        let mut cur = Some(from);
        while let Some(c) = cur {
            if c == to {
                return true;
            }
            cur = self.parents[c.0 as usize];
        }
        false
    }
}

#[derive(Clone)]
struct VarInfo {
    ty: Ty,
    is_array: bool,
    constant: bool,
}

#[derive(Clone)]
struct FuncSig {
    params: Vec<Ty>,
    /// None = returns nothing
    ret: Option<Ty>,
}

#[derive(Default)]
struct Checker {
    types: TypeTable,
    /// 函数与 native 共用名字空间（pjass functions 表）
    funcs: HashMap<String, FuncSig>,
    globals: HashMap<String, VarInfo>,
    /// 已见 function 定义（"native 不得出现在函数之后"用）
    saw_function: bool,
    /// 当前函数名（自调用 = 递归）
    cur_func: Option<String>,
    loop_depth: u32,
    errs: Vec<Diagnostic>,
}

impl Default for TypeTable {
    fn default() -> Self {
        Self::new()
    }
}

impl Checker {
    fn err(&mut self, line: u32, msg: impl Into<String>) {
        self.errs.push(Diagnostic {
            line,
            msg: msg.into(),
        });
    }

    /// pjass canconvertbuf：赋值/传参/条件语境的单向兼容
    fn can_convert(&mut self, line: u32, from: Ty, to: Ty) {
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

    /// 新名字不得与 函数/全局/类型 撞名（pjass checkfunctionheader）
    fn name_taken(&self, name: &str) -> bool {
        self.funcs.contains_key(name)
            || self.globals.contains_key(name)
            || self.types.get(name).is_some()
    }

    fn resolve_type(&mut self, line: u32, name: &str) -> Ty {
        match self.types.get(name) {
            Some(t) => t,
            None => {
                self.err(line, format!("未知类型 {name}"));
                TY_ANY
            }
        }
    }

    // ---- 顶层声明 ----

    fn decl(&mut self, d: &Decl) {
        match d {
            Decl::Type(t) => {
                if self.name_taken(&t.name) {
                    self.err(
                        t.line,
                        format!("{} 已被定义（类型/全局/函数共用名字空间）", t.name),
                    );
                }
                let parent = match self.types.get(&t.extends) {
                    Some(p) => p,
                    None => {
                        self.err(t.line, format!("未知类型 {}（extends 目标）", t.extends));
                        TY_HANDLE // 照常注册，压级联
                    }
                };
                self.types.declare(&t.name, parent);
            }
            Decl::Native(n) => {
                if self.saw_function {
                    self.err(n.line, "native 声明出现在函数定义之后");
                }
                let params = self.signature(&n.sig.params, n.line);
                let ret = self.ret_type(&n.sig.returns, n.line);
                self.funcs
                    .insert(n.sig.name.clone(), FuncSig { params, ret });
            }
            Decl::Globals(items) => {
                for g in items {
                    self.global_decl(g);
                }
            }
            Decl::Function(f) => {
                self.saw_function = true;
                if self.name_taken(&f.sig.name) {
                    self.err(
                        f.line,
                        format!("{} 已被定义（类型/全局/函数共用名字空间）", f.sig.name),
                    );
                }
                let params = self.signature(&f.sig.params, f.line);
                let ret = self.ret_type(&f.sig.returns, f.line);
                self.funcs.insert(
                    f.sig.name.clone(),
                    FuncSig {
                        params: params.clone(),
                        ret,
                    },
                );
                self.cur_func = Some(f.sig.name.clone());

                // 参数 + 局部同一作用域，逐条入表：初始化器只看得见更早的声明
                // （pjass 顺序求值；自引用在自身入表前 = 未声明）
                let mut locals: HashMap<String, VarInfo> = HashMap::new();
                for (p, ty) in f.sig.params.iter().zip(params.iter()) {
                    if let Some(name) = &p.name {
                        if locals
                            .insert(
                                name.clone(),
                                VarInfo {
                                    ty: *ty,
                                    is_array: false,
                                    constant: false,
                                },
                            )
                            .is_some()
                        {
                            self.err(f.line, format!("参数 {name} 重复定义"));
                        }
                    }
                }
                for l in &f.locals {
                    self.local_decl(l, &mut locals);
                }
                let returns = self.block(&f.body, &locals);
                if ret.is_some() && !returns {
                    self.err(
                        f.line,
                        format!("函数 {} 有返回值但存在不返回的路径", f.sig.name),
                    );
                }
                self.cur_func = None;
            }
        }
    }

    fn signature(&mut self, params: &[Param], line: u32) -> Vec<Ty> {
        params
            .iter()
            .map(|p| self.resolve_type(line, &p.ty))
            .collect()
    }

    fn ret_type(&mut self, returns: &Option<String>, line: u32) -> Option<Ty> {
        returns.as_ref().map(|r| self.resolve_type(line, r))
    }

    fn global_decl(&mut self, g: &GlobalDecl) {
        let ty = self.resolve_type(g.line, &g.ty);
        if self.globals.contains_key(&g.name) {
            self.err(g.line, format!("全局 {} 重复定义", g.name));
        }
        self.array_checks(g.line, g.array, ty, g.init.is_some());
        if let Some(e) = &g.init {
            self.expr(e, &HashMap::new());
        }
        self.globals.insert(
            g.name.clone(),
            VarInfo {
                ty,
                is_array: g.array,
                constant: g.constant,
            },
        );
    }

    fn local_decl(&mut self, l: &LocalDecl, locals: &mut HashMap<String, VarInfo>) {
        let ty = self.resolve_type(l.line, &l.ty);
        self.array_checks(l.line, l.array, ty, l.init.is_some());
        // 初始化器在自身入表**前**求值：只看见更早的参数/局部（pjass 顺序语义）
        if let Some(e) = &l.init {
            self.expr(e, locals);
        }
        if locals
            .insert(
                l.name.clone(),
                VarInfo {
                    ty,
                    is_array: l.array,
                    constant: false,
                },
            )
            .is_some()
        {
            self.err(l.line, format!("局部 {} 重复定义", l.name));
        }
    }

    /// 数组声明两条禁令（pjass 原文）：不能带初始化器、code 不能做数组
    fn array_checks(&mut self, line: u32, array: bool, ty: Ty, has_init: bool) {
        if array && has_init {
            self.err(line, "数组不能带初始化器");
        }
        if array && self.types.primitive(ty) == TY_CODE {
            self.err(line, "code 数组不被允许");
        }
    }

    // ---- 语句（返回值 = 该块是否"必然 return"，即 pjass 的 type tag）----

    fn block(&mut self, stmts: &[Stmt], locals: &HashMap<String, VarInfo>) -> bool {
        // 序列 tag = 各句 OR（pjass 不查死代码）
        let mut tag = false;
        for s in stmts {
            tag |= self.stmt(s, locals);
        }
        tag
    }

    fn stmt(&mut self, s: &Stmt, locals: &HashMap<String, VarInfo>) -> bool {
        match s {
            Stmt::Set(st) => {
                if let Some(v) = self.lookup_var(&st.name, locals, st.value.line) {
                    match (&st.index, v.is_array) {
                        (None, true) => {
                            self.err(st.value.line, format!("数组 {} 赋值缺索引", st.name))
                        }
                        (Some(_), false) => {
                            self.err(st.value.line, format!("{} 不是数组", st.name))
                        }
                        _ => {}
                    }
                    if let Some(idx) = &st.index {
                        let it = self.expr(idx, locals);
                        self.can_convert(idx.line, it, TY_INTEGER);
                    }
                    let vt = self.expr(&st.value, locals);
                    self.can_convert(st.value.line, vt, v.ty);
                    if v.constant {
                        self.err(st.value.line, format!("不能给常量 {} 赋值", st.name));
                    }
                } else {
                    // 变量未知已报过；只走子表达式，不再级联
                    if let Some(idx) = &st.index {
                        self.expr(idx, locals);
                    }
                    self.expr(&st.value, locals);
                }
                false
            }
            Stmt::Call(c) => {
                let line = c.args.first().map(|a| a.line).unwrap_or(0);
                self.check_call(&c.name, &c.args, line, locals);
                false
            }
            Stmt::If(i) => {
                let ct = self.expr(&i.cond, locals);
                self.can_convert(i.cond.line, ct, TY_BOOLEAN);
                // if/elseif/else 的 tag = 各分支 AND；缺 else = 必有穿透路径
                // （pjass elseseq 空为 gAny tag 0；elsifseq 空为 tag 1 中性）
                let mut tag = self.block(&i.then, locals);
                for (c, b) in &i.else_ifs {
                    let ct = self.expr(c, locals);
                    self.can_convert(c.line, ct, TY_BOOLEAN);
                    tag &= self.block(b, locals);
                }
                tag &= self.block(&i.else_, locals);
                tag
            }
            Stmt::Loop(body) => {
                self.loop_depth += 1;
                let tag = self.block(body, locals);
                self.loop_depth -= 1;
                tag // pjass 对 loop 只透传 tag（loop 未必终止）
            }
            Stmt::ExitWhen(c) => {
                let ct = self.expr(c, locals);
                self.can_convert(c.line, ct, TY_BOOLEAN);
                if self.loop_depth == 0 {
                    self.err(c.line, "exitwhen 不在 loop 内");
                }
                false
            }
            Stmt::Return { value, line } => {
                let ret = self.cur_ret();
                match (value, ret) {
                    // 返回**类型**不查——war3 编译器从不查（return bug 时代如此，
                    // 1.24+ 改为运行时零化而非拒绝）。铁证在自家语料里：
                    // Blizzard.j:5042 `return 128 / seconds`（real→integer）、
                    // Blizzard.j:5231 `return GetTriggerWidget()`
                    // （widget→destructable 向下转型）都随游戏发行、1.26 照常装载。
                    // pjass 默认会拒这两行（canconvertreturn），它比游戏严——
                    // 那是它的 lint 立场，不是 war3 的事实。
                    (Some(e), Some(_)) => {
                        self.expr(e, locals);
                    }
                    (Some(e), None) => {
                        self.expr(e, locals);
                        self.err(*line, "返回 nothing 的函数不能带返回值");
                    }
                    (None, Some(_)) => self.err(*line, "函数有返回值，不能裸 return"),
                    (None, None) => {}
                }
                true
            }
        }
    }

    /// 当前函数的返回类型（decl 时刚注册的那条）
    fn cur_ret(&self) -> Option<Ty> {
        self.cur_func
            .as_deref()
            .and_then(|n| self.funcs.get(n))
            .and_then(|f| f.ret)
    }

    /// 变量查名：局部 → 全局 → 函数名（给专门报错）→ 未声明。返回克隆防借用纠缠
    fn lookup_var(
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

    fn check_call(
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

    fn expr(&mut self, e: &Expr, locals: &HashMap<String, VarInfo>) -> Ty {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    fn diags(src: &str) -> Vec<Diagnostic> {
        check(&[parse(src).expect("语法应通过")])
    }

    fn clean(src: &str) {
        let d = diags(src);
        assert!(d.is_empty(), "应零诊断：{d:?}");
    }

    fn has(src: &str, needle: &str) {
        let d = diags(src);
        assert!(
            d.iter().any(|x| x.msg.contains(needle)),
            "应有诊断含 {needle:?}，实得 {d:?}"
        );
    }

    #[test]
    fn clean_basics() {
        clean(
            "native N takes integer i returns nothing\n\
               function F takes integer i returns integer\n\
               local real r = i\n\
               local string s = \"a\" + \"b\"\n\
               set r = i * 2\n\
               if i == 1 and not (r > 2.0) then\n\
               call N(i)\n\
               endif\n\
               return i\n\
               endfunction",
        );
        // call 丢弃返回值合法（语料实证：call CreateUnit(...) 遍地都是）
        clean(
            "native U takes nothing returns handle\n\
               function F takes nothing returns nothing\n\
               call U()\n\
               endfunction",
        );
        // null → handle / string
        clean(
            "function F takes nothing returns string\n\
               local string s = null\n\
               return null\n\
               endfunction",
        );
        // 类型链：unit → widget → handle
        clean(
            "type widget extends handle\n\
               type unit extends widget\n\
               native Get takes nothing returns unit\n\
               function F takes handle h returns nothing\n\
               set h = Get()\n\
               endfunction",
        );
        // 先声明后使用：顺序对了就干净
        clean(
            "function F takes nothing returns integer\n\
               return 1\n\
               endfunction\n\
               function G takes nothing returns integer\n\
               return F()\n\
               endfunction",
        );
    }

    #[test]
    fn conversions_pjass_parity() {
        // real → integer：赋值语境拒
        has(
            "function F takes integer i returns nothing\n\
             local real r = 1.0\n\
             set i = r\n\
             endfunction",
            "无法从",
        );
        // int → real：参数处收（隐式）
        clean(
            "native R takes real x returns nothing\n\
               function F takes nothing returns nothing\n\
               call R(1)\n\
               endfunction",
        );
        // 返回**类型**不查（war3 return bug 血统，1.24+ 运行时零化；
        // Blizzard.j:5042/5231 是随游戏发行的反例——pjass 默认拒，游戏不拒）
        clean(
            "function F takes nothing returns real\n\
               return 1\n\
               endfunction",
        );
        clean(
            "function F takes nothing returns integer\n\
               local real r = 1.0\n\
               return r\n\
               endfunction",
        );
        clean(
            "type widget extends handle\n\
               type destructable extends widget\n\
               native Get takes nothing returns widget\n\
               function F takes nothing returns destructable\n\
               return Get()\n\
               endfunction",
        );
        // 但结构错误仍拒：nothing 函数带值 / 值函数裸 return
        has(
            "function F takes nothing returns nothing\n\
             return 1\n\
             endfunction",
            "不能带返回值",
        );
        has(
            "function F takes nothing returns integer\n\
             return\n\
             endfunction",
            "裸 return",
        );
        // null → boolean 拒（赋值语境）
        has(
            "function F takes boolean b returns nothing\n\
             set b = null\n\
             endfunction",
            "无法从 null",
        );
        // null → integer 过（pjass 怪癖：war3 运行时会炸，检查器放行）
        clean(
            "function F takes integer i returns nothing\n\
               set i = null\n\
               endfunction",
        );
    }

    #[test]
    fn arity_and_undeclared() {
        has(
            "native N takes integer i returns nothing\n\
             function F takes nothing returns nothing\n\
             call N()\n\
             endfunction",
            "参数不足",
        );
        has(
            "native N takes integer i returns nothing\n\
             function F takes nothing returns nothing\n\
             call N(1, 2)\n\
             endfunction",
            "参数过多",
        );
        has(
            "function F takes nothing returns nothing\n\
             call Nope()\n\
             endfunction",
            "未声明函数",
        );
        has(
            "function F takes nothing returns nothing\n\
             set x = 1\n\
             endfunction",
            "未声明变量",
        );
        has(
            "function F takes nothing returns nothing\n\
             local integer i = j\n\
             endfunction",
            "未声明变量",
        );
        // 后声明不可见（先声明后使用）
        has(
            "function F takes nothing returns integer\n\
             return F2()\n\
             endfunction\n\
             function F2 takes nothing returns integer\n\
             return 1\n\
             endfunction",
            "未声明函数",
        );
    }

    #[test]
    fn recursion_banned() {
        has(
            "function F takes nothing returns nothing\n\
             call F()\n\
             endfunction",
            "递归",
        );
        // 局部初始化里的自调用同样算
        has(
            "function F takes nothing returns nothing\n\
             local integer i = F()\n\
             endfunction",
            "递归",
        );
    }

    #[test]
    fn missing_return_flow() {
        has(
            "function F takes nothing returns integer\n\
             endfunction",
            "不返回的路径",
        );
        // if 无 else：穿透路径存在 → 报
        has(
            "function F takes nothing returns integer\n\
             if true then\n\
             return 1\n\
             endif\n\
             endfunction",
            "不返回的路径",
        );
        // 穿透但有兜底 return → 净
        clean(
            "function F takes nothing returns integer\n\
               if true then\n\
               return 1\n\
               endif\n\
               return 2\n\
               endfunction",
        );
        // if/else 全返回 → 净
        clean(
            "function F takes nothing returns integer\n\
               if true then\n\
               return 1\n\
               else\n\
               return 2\n\
               endif\n\
               endfunction",
        );
        // returns nothing 不查 missing return
        clean(
            "function F takes nothing returns nothing\n\
               endfunction",
        );
    }

    #[test]
    fn statement_rules() {
        // 常量赋值拒
        has(
            "globals\n\
             constant integer C = 1\n\
             endglobals\n\
             function F takes nothing returns nothing\n\
             set C = 2\n\
             endfunction",
            "常量",
        );
        // 条件须 boolean
        has(
            "function F takes nothing returns nothing\n\
             if 1 then\n\
             endif\n\
             endfunction",
            "转换到 boolean",
        );
        // 数组元素赋值类型
        has(
            "function F takes nothing returns nothing\n\
             local integer array a\n\
             set a[0] = 1.5\n\
             endfunction",
            "无法从 real",
        );
        has(
            "function F takes nothing returns nothing\n\
             local integer i\n\
             set i[0] = 1\n\
             endfunction",
            "不是数组",
        );
        has(
            "globals\n\
             integer array g\n\
             endglobals\n\
             function F takes nothing returns nothing\n\
             set g = 1\n\
             endfunction",
            "缺索引",
        );
        // code 数组拒
        has(
            "function F takes nothing returns nothing\n\
             local code array c\n\
             endfunction",
            "code 数组",
        );
        // exitwhen 须在 loop 内
        has(
            "function F takes nothing returns nothing\n\
             exitwhen true\n\
             endfunction",
            "不在 loop",
        );
        // native 在函数之后
        has(
            "function F takes nothing returns nothing\n\
             endfunction\n\
             native N takes nothing returns nothing",
            "之后",
        );
        // 未知类型
        has(
            "function F takes mystuff m returns nothing\n\
             endfunction",
            "未知类型",
        );
        // 函数与全局撞名
        has(
            "globals\n\
             integer F\n\
             endglobals\n\
             function F takes nothing returns nothing\n\
             endfunction",
            "已被定义",
        );
        // 函数名当变量
        has(
            "function F takes nothing returns nothing\n\
             endfunction\n\
             function G takes nothing returns nothing\n\
             set F = 1\n\
             endfunction",
            "当变量",
        );
        // 比较大小只数值；字符串相等比较 OK
        has(
            "function F takes string a, string b returns boolean\n\
             return a > b\n\
             endfunction",
            "只适用",
        );
        clean(
            "function F takes string a, string b returns boolean\n\
               return a == b\n\
               endfunction",
        );
        // 数组初始化器拒
        has(
            "function F takes nothing returns nothing\n\
             local integer array a = 1\n\
             endfunction",
            "初始化器",
        );
    }

    #[test]
    fn operator_typing() {
        clean(
            "function F takes integer a, integer b returns integer\n\
               return a + b\n\
               endfunction",
        );
        clean(
            "function F takes integer a, real b returns real\n\
               return a + b\n\
               endfunction",
        );
        clean(
            "function F takes string a returns string\n\
               return a + \"x\"\n\
               endfunction",
        );
        has(
            "function F takes string a returns string\n\
             return a + 1\n\
             endfunction",
            "二元算术",
        );
        has(
            "function F takes integer a returns boolean\n\
             return a and true\n\
             endfunction",
            "转换到 boolean",
        );
        clean(
            "function F takes real r returns real\n\
               return -r\n\
               endfunction",
        );
    }

    #[test]
    fn prelude_units_order() {
        // 引擎装载顺序：prelude 的 native 对主脚本可见，反过来不可
        let prelude = parse("native N takes integer i returns nothing\n").unwrap();
        let main_ok =
            parse("function F takes nothing returns nothing\n    call N(1)\nendfunction\n")
                .unwrap();
        assert!(check(&[prelude.clone(), main_ok]).is_empty());
        let main_bad =
            parse("function F takes nothing returns nothing\n    call N(1)\nendfunction\n")
                .unwrap();
        assert!(!check(&[main_bad, prelude]).is_empty());
    }
}
