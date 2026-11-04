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
//!
//! 模块布局（§4.1 按职责拆分）：本文件装检查入口与**声明/语句遍历层**
//! （Checker 主 impl）；类型宇宙在 [`types`]；表达式与调用推断在 [`expr`]；
//! 测试随模块（`tycheck/tests.rs`）。

use std::collections::HashMap;

use crate::ast::*;
use crate::Diagnostic;

mod expr;
mod types;

#[cfg(test)]
mod tests;

use types::*;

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

impl Checker {
    fn err(&mut self, line: u32, msg: impl Into<String>) {
        self.errs.push(Diagnostic {
            line,
            msg: msg.into(),
        });
    }

    /// 新名字不得与 函数/全局/类型 撞名（pjass checkfunctionheader）
    fn name_taken(&self, name: &str) -> bool {
        self.funcs.contains_key(name)
            || self.globals.contains_key(name)
            || self.types.get(name).is_some()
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
}
