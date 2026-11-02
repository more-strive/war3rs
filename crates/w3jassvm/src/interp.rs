//! AST 解释器（w3jassvm 第一形态；字节码是后续优化，接口不变）。
//!
//! 两条不可妥协的性质：
//! - **确定性**：handle 顺序分配、无哈希迭代参与执行——同一脚本同一结果，
//!   这是未来服务器跑地图脚本进锁步录像的前提；
//! - **有界性**：燃料预算封顶一切执行（每语句/每次调用各耗 1），对抗脚本
//!   的死循环只会得到 `OutOfFuel` 错误，不会挂住服务器。
//!
//! 语义对齐 1.26 运行时：int 32 位回绕、int 除零报错、数组越界（0..=8191）
//! 报错、**错型返回值零化**（return bug 修复语义——返回表达式不做编译期检查，
//! 见 w3jass 类型检查的分歧说明；运行时按函数签名零化，int→real 合法隐转除外）、
//! `debug` 语句不执行。输入假定已过类型检查（CLI 顺序保证）；解释器对
//! 绕过检查的输入只保证不 panic，一律防御性报错。

use std::collections::HashMap;

use w3jass::{BinOp, Decl, Expr, ExprKind, FuncDecl, GlobalDecl, Program, Stmt, UnOp};

use crate::natives::NativeTable;
use crate::value::{Kind, Value};

/// 数组下标上限（1.24+ 越界是运行时错误；下界 0）
pub const ARRAY_MAX_INDEX: i32 = 8191;

/// 默认燃料：官方语料初始化用几千，留五个数量级余量给真图脚本
pub const DEFAULT_FUEL: u64 = 50_000_000;

/// 执行错误（行号 0 = 无法定位，如入口查找失败）
#[derive(Debug, Clone, PartialEq)]
pub struct ExecError {
    pub line: u32,
    pub kind: ExecErrorKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExecErrorKind {
    OutOfFuel,
    UnknownFunction(String),
    UnknownVariable(String),
    /// 对数组整体取值/赋值（缺下标）
    BareArray(String),
    /// 下标越界（0..=8191）或非整数
    BadIndex(i64),
    DivByZero,
    /// exitwhen 逃出了所在函数（没有包住它的 loop）
    ExitOutsideLoop,
    /// 运行时类型不合（类型检查过的脚本到不了这里；防御性报错）
    BadValue(String),
}

impl std::fmt::Display for ExecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.kind {
            ExecErrorKind::OutOfFuel => write!(f, "燃料耗尽（死循环或超出预算）"),
            ExecErrorKind::UnknownFunction(n) => write!(f, "未声明函数 {n}"),
            ExecErrorKind::UnknownVariable(n) => write!(f, "未声明变量 {n}"),
            ExecErrorKind::BareArray(n) => write!(f, "数组 {n} 缺下标"),
            ExecErrorKind::BadIndex(i) => write!(f, "数组下标越界：{i}（合法 0..=8191）"),
            ExecErrorKind::DivByZero => write!(f, "整数除零"),
            ExecErrorKind::ExitOutsideLoop => write!(f, "exitwhen 逃出循环"),
            ExecErrorKind::BadValue(what) => write!(f, "运行时类型不合：{what}"),
        }
    }
}

/// 执行统计（观测面：CLI 打印、测试断言）
#[derive(Debug, Clone, Default)]
pub struct InterpStats {
    pub globals_init: usize,
    pub native_calls: u64,
    pub fuel_used: u64,
}

/// 数组槽：声明类型 + 稀疏元素（未写槽读出 = 类型零值）
struct ArraySlot {
    kind: Kind,
    elems: HashMap<i32, Value>,
}

/// 一个函数调用的局部环境（标量线性扫——JASS 局部个位数；数组罕见）
struct Frame {
    scalars: Vec<(String, Value)>,
    arrays: Vec<(String, ArraySlot)>,
}

impl Frame {
    fn new() -> Self {
        Self {
            scalars: Vec::new(),
            arrays: Vec::new(),
        }
    }
}

/// 控制流信号：Normal 继续；Exit 被 loop 消费；Return 传到函数边界
enum Flow {
    Normal,
    Exit,
    Return(Option<Value>),
}

/// JASS 解释器。`'a` 借住编译单元（AST 不复制，执行只读遍历）
pub struct Interp<'a> {
    funcs: HashMap<&'a str, &'a FuncDecl>,
    globals: HashMap<String, Value>,
    arrays: HashMap<String, ArraySlot>,
    /// 跨单元按装载顺序收集的全局声明（init_globals 消费）
    pending_globals: Vec<&'a GlobalDecl>,
    natives: NativeTable,
    /// 常规 handle 分配器（玩家柄除外，见 value::PLAYER_BASE）
    next_handle: u32,
    fuel: u64,
    stats: InterpStats,
}

impl Default for Interp<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Interp<'a> {
    pub fn new() -> Self {
        Self::with_fuel(DEFAULT_FUEL)
    }

    pub fn with_fuel(fuel: u64) -> Self {
        Self {
            funcs: HashMap::new(),
            globals: HashMap::new(),
            arrays: HashMap::new(),
            pending_globals: Vec::new(),
            natives: NativeTable::new(),
            next_handle: 0,
            fuel,
            stats: InterpStats::default(),
        }
    }

    /// 装载编译单元：注册 native 签名与函数表，按序收集全局声明。
    /// 同名先到先得（引擎装载顺序同理；重复定义类型检查层已拦）
    pub fn load(&mut self, units: &'a [Program]) {
        for unit in units {
            for decl in &unit.decls {
                match decl {
                    Decl::Native(n) => {
                        let ret = n
                            .sig
                            .returns
                            .as_deref()
                            .map_or(Kind::Nothing, Kind::from_ty);
                        self.natives.register(&n.sig.name, ret);
                    }
                    Decl::Function(f) => {
                        self.funcs.entry(f.sig.name.as_str()).or_insert(f);
                    }
                    Decl::Globals(g) => self.pending_globals.extend(g.iter()),
                    Decl::Type(_) => {}
                }
            }
        }
    }

    /// 引擎装载行为：按声明顺序求值全部全局（无初始化式 = 类型零值）
    pub fn init_globals(&mut self) -> Result<(), ExecError> {
        for g in std::mem::take(&mut self.pending_globals) {
            let kind = Kind::from_ty(&g.ty);
            if g.array {
                // 数组不允许初始化式（类型检查已拦），这里防御性忽略
                self.arrays.insert(
                    g.name.clone(),
                    ArraySlot {
                        kind,
                        elems: HashMap::new(),
                    },
                );
            } else {
                let v = match &g.init {
                    Some(e) => self.eval(e, &mut Frame::new())?,
                    None => kind.default(),
                };
                self.globals.insert(g.name.clone(), v);
            }
            self.stats.globals_init += 1;
        }
        Ok(())
    }

    /// 调用用户函数（引擎入口 config/main 都无参）
    pub fn call(&mut self, name: &str) -> Result<Value, ExecError> {
        match self.funcs.get(name) {
            Some(&f) => self.call_function(f, &[]),
            None => Err(ExecError {
                line: 0,
                kind: ExecErrorKind::UnknownFunction(name.to_string()),
            }),
        }
    }

    pub fn global(&self, name: &str) -> Option<&Value> {
        self.globals.get(name)
    }

    pub fn stats(&self) -> &InterpStats {
        &self.stats
    }

    pub fn fuel_remaining(&self) -> u64 {
        self.fuel
    }

    // ———— 观测快照（CLI/测试） ————

    /// 全局快照，按名排序（确定性测试：两次执行逐值比对）
    pub fn global_snapshot(&self) -> Vec<(String, Value)> {
        let mut v: Vec<_> = self
            .globals
            .iter()
            .map(|(k, val)| (k.clone(), val.clone()))
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    }

    /// native 调用 top 榜（脚本行为面的观测）
    pub fn top_natives(&self, n: usize) -> Vec<(String, u64)> {
        let mut v: Vec<_> = self
            .natives
            .counts
            .iter()
            .map(|(k, c)| (k.clone(), *c))
            .collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }

    fn burn(&mut self, line: u32) -> Result<(), ExecError> {
        if self.fuel == 0 {
            return Err(ExecError {
                line,
                kind: ExecErrorKind::OutOfFuel,
            });
        }
        self.fuel -= 1;
        self.stats.fuel_used += 1;
        Ok(())
    }

    fn call_function(&mut self, f: &'a FuncDecl, args: &[Value]) -> Result<Value, ExecError> {
        self.burn(f.line)?;
        let mut frame = Frame::new();
        for (p, v) in f.sig.params.iter().zip(args) {
            frame
                .scalars
                .push((p.name.clone().unwrap_or_default(), v.clone()));
        }
        // 局部按声明顺序入帧：初始化式可见先前的局部（类型检查已保证合法）
        for l in &f.locals {
            let kind = Kind::from_ty(&l.ty);
            if l.array {
                frame.arrays.push((
                    l.name.clone(),
                    ArraySlot {
                        kind,
                        elems: HashMap::new(),
                    },
                ));
            } else {
                let v = match &l.init {
                    Some(e) => self.eval(e, &mut frame)?,
                    None => kind.default(),
                };
                frame.scalars.push((l.name.clone(), v));
            }
        }
        let ret_kind = f
            .sig
            .returns
            .as_deref()
            .map_or(Kind::Nothing, Kind::from_ty);
        match self.exec_stmts(&f.body, &mut frame)? {
            Flow::Return(Some(v)) => Ok(zero_on_mismatch(ret_kind, v)),
            Flow::Return(None) | Flow::Normal => Ok(ret_kind.default()),
            Flow::Exit => Err(ExecError {
                line: f.line,
                kind: ExecErrorKind::ExitOutsideLoop,
            }),
        }
    }

    fn exec_stmts(&mut self, stmts: &'a [Stmt], frame: &mut Frame) -> Result<Flow, ExecError> {
        for s in stmts {
            match self.exec_stmt(s, frame)? {
                Flow::Normal => {}
                other => return Ok(other),
            }
        }
        Ok(Flow::Normal)
    }

    fn exec_stmt(&mut self, s: &'a Stmt, frame: &mut Frame) -> Result<Flow, ExecError> {
        match s {
            Stmt::Set(st) => {
                if st.debug {
                    return Ok(Flow::Normal); // debug 语句只在调试模式执行——照引擎不跑
                }
                let line = st.value.line;
                self.burn(line)?;
                let v = self.eval(&st.value, frame)?;
                match &st.index {
                    Some(ix) => {
                        let i = self.array_index(ix, frame)?;
                        self.write_array(&st.name, i, v, frame, line)?;
                    }
                    None => {
                        if frame.arrays.iter().any(|(n, _)| n == &st.name)
                            || self.arrays.contains_key(&st.name)
                        {
                            return Err(ExecError {
                                line,
                                kind: ExecErrorKind::BareArray(st.name.clone()),
                            });
                        }
                        if !self.set_scalar(&st.name, v, frame) {
                            return Err(ExecError {
                                line,
                                kind: ExecErrorKind::UnknownVariable(st.name.clone()),
                            });
                        }
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::Call(c) => {
                if c.debug {
                    return Ok(Flow::Normal);
                }
                let line = c.args.first().map_or(0, |e| e.line);
                self.burn(line)?;
                let args = self.eval_args(&c.args, frame)?;
                self.dispatch_call(&c.name, &args, line)?;
                Ok(Flow::Normal)
            }
            Stmt::If(i) => {
                if truthy(self.eval(&i.cond, frame)?, i.cond.line)? {
                    return self.exec_stmts(&i.then, frame);
                }
                for (c, body) in &i.else_ifs {
                    if truthy(self.eval(c, frame)?, c.line)? {
                        return self.exec_stmts(body, frame);
                    }
                }
                self.exec_stmts(&i.else_, frame)
            }
            Stmt::Loop(body) => loop {
                // 燃料在每条内层语句消耗；这里再补一刀，防空循环体 0 消耗死循环
                self.burn(stmts_line(body))?;
                match self.exec_stmts(body, frame)? {
                    Flow::Exit => return Ok(Flow::Normal),
                    Flow::Return(r) => return Ok(Flow::Return(r)),
                    Flow::Normal => {}
                }
            },
            Stmt::ExitWhen(cond) => {
                self.burn(cond.line)?;
                if truthy(self.eval(cond, frame)?, cond.line)? {
                    Ok(Flow::Exit)
                } else {
                    Ok(Flow::Normal)
                }
            }
            Stmt::Return { value, line } => {
                self.burn(*line)?;
                let v = match value {
                    Some(e) => Some(self.eval(e, frame)?),
                    None => None,
                };
                Ok(Flow::Return(v))
            }
        }
    }

    fn eval(&mut self, e: &'a Expr, frame: &mut Frame) -> Result<Value, ExecError> {
        match &e.kind {
            ExprKind::Int(i) => Ok(Value::Int(*i as i32)),
            ExprKind::Real(r) => Ok(Value::Real(*r)),
            ExprKind::Str(s) => Ok(Value::Str(s.as_str().into())),
            ExprKind::FourCC(b) => Ok(Value::Int(i32::from_be_bytes(*b))),
            ExprKind::Bool(b) => Ok(Value::Bool(*b)),
            ExprKind::Null => Ok(Value::Null),
            ExprKind::CodeRef(name) => Ok(Value::Code(name.as_str().into())),
            ExprKind::Var(name) => self.read_var(name, frame, e.line),
            ExprKind::Index { name, index } => {
                let i = self.array_index(index, frame)?;
                self.read_array(name, i, frame, e.line)
            }
            ExprKind::Call { name, args } => {
                let args = self.eval_args(args, frame)?;
                self.dispatch_call(name, &args, e.line)
            }
            ExprKind::Unary { op, expr } => {
                let v = self.eval(expr, frame)?;
                match (op, v) {
                    (UnOp::Neg, Value::Int(i)) => Ok(Value::Int(i.wrapping_neg())),
                    (UnOp::Neg, Value::Real(r)) => Ok(Value::Real(-r)),
                    (UnOp::Not, Value::Bool(b)) => Ok(Value::Bool(!b)),
                    (_, v) => Err(ExecError {
                        line: e.line,
                        kind: ExecErrorKind::BadValue(format!("一元运算作用于 {v:?}")),
                    }),
                }
            }
            ExprKind::Binary { op, lhs, rhs } => {
                // and/or 短路（引擎语义：假 and 右侧不求值）
                if *op == BinOp::And {
                    if !truthy(self.eval(lhs, frame)?, lhs.line)? {
                        return Ok(Value::Bool(false));
                    }
                    return Ok(Value::Bool(truthy(self.eval(rhs, frame)?, rhs.line)?));
                }
                if *op == BinOp::Or {
                    if truthy(self.eval(lhs, frame)?, lhs.line)? {
                        return Ok(Value::Bool(true));
                    }
                    return Ok(Value::Bool(truthy(self.eval(rhs, frame)?, rhs.line)?));
                }
                let l = self.eval(lhs, frame)?;
                let r = self.eval(rhs, frame)?;
                binop(*op, l, r, e.line)
            }
        }
    }

    fn eval_args(&mut self, args: &'a [Expr], frame: &mut Frame) -> Result<Vec<Value>, ExecError> {
        args.iter()
            .map(|a| self.eval(a, frame))
            .collect::<Result<Vec<_>, _>>()
    }

    fn dispatch_call(&mut self, name: &str, args: &[Value], line: u32) -> Result<Value, ExecError> {
        if let Some(&f) = self.funcs.get(name) {
            return self.call_function(f, args);
        }
        self.burn(line)?;
        self.stats.native_calls += 1;
        match self.natives.call(name, args, &mut self.next_handle) {
            Some(v) => Ok(v),
            None => Err(ExecError {
                line,
                kind: ExecErrorKind::UnknownFunction(name.to_string()),
            }),
        }
    }

    fn array_index(&mut self, ix: &'a Expr, frame: &mut Frame) -> Result<i32, ExecError> {
        match self.eval(ix, frame)? {
            Value::Int(i) if (0..=ARRAY_MAX_INDEX).contains(&i) => Ok(i),
            Value::Int(i) => Err(ExecError {
                line: ix.line,
                kind: ExecErrorKind::BadIndex(i as i64),
            }),
            _ => Err(ExecError {
                line: ix.line,
                kind: ExecErrorKind::BadValue("数组下标须为整数".to_string()),
            }),
        }
    }

    fn read_var(&self, name: &str, frame: &Frame, line: u32) -> Result<Value, ExecError> {
        for (n, v) in &frame.scalars {
            if n == name {
                return Ok(v.clone());
            }
        }
        if let Some(v) = self.globals.get(name) {
            return Ok(v.clone());
        }
        if frame.arrays.iter().any(|(n, _)| n == name) || self.arrays.contains_key(name) {
            return Err(ExecError {
                line,
                kind: ExecErrorKind::BareArray(name.to_string()),
            });
        }
        Err(ExecError {
            line,
            kind: ExecErrorKind::UnknownVariable(name.to_string()),
        })
    }

    fn read_array(&self, name: &str, i: i32, frame: &Frame, line: u32) -> Result<Value, ExecError> {
        for (n, slot) in &frame.arrays {
            if n == name {
                return Ok(slot
                    .elems
                    .get(&i)
                    .cloned()
                    .unwrap_or_else(|| slot.kind.default()));
            }
        }
        if let Some(slot) = self.arrays.get(name) {
            return Ok(slot
                .elems
                .get(&i)
                .cloned()
                .unwrap_or_else(|| slot.kind.default()));
        }
        Err(ExecError {
            line,
            kind: ExecErrorKind::UnknownVariable(format!("{name}[..]")),
        })
    }

    fn write_array(
        &mut self,
        name: &str,
        i: i32,
        v: Value,
        frame: &mut Frame,
        line: u32,
    ) -> Result<(), ExecError> {
        for (n, slot) in &mut frame.arrays {
            if n == name {
                slot.elems.insert(i, v);
                return Ok(());
            }
        }
        if let Some(slot) = self.arrays.get_mut(name) {
            slot.elems.insert(i, v);
            return Ok(());
        }
        Err(ExecError {
            line,
            kind: ExecErrorKind::UnknownVariable(format!("{name}[..]")),
        })
    }

    fn set_scalar(&mut self, name: &str, v: Value, frame: &mut Frame) -> bool {
        for (n, old) in &mut frame.scalars {
            if n == name {
                *old = v;
                return true;
            }
        }
        if let Some(old) = self.globals.get_mut(name) {
            *old = v;
            return true;
        }
        false
    }
}

// ———— 自由函数：不碰解释器状态的纯语义 ————

/// 1.24+ 错型返回零化（return bug 修复语义）：返回值类型与签名不符 →
/// 签名类型零值；唯一豁免 int→real（语言级合法隐转，真转值）
fn zero_on_mismatch(ret: Kind, v: Value) -> Value {
    if let Value::Int(i) = &v {
        if ret == Kind::Real {
            return Value::Real(*i as f32);
        }
    }
    let ok = matches!(
        (&v, ret),
        (Value::Int(_), Kind::Integer)
            | (Value::Real(_), Kind::Real)
            | (Value::Bool(_), Kind::Boolean)
            | (Value::Str(_), Kind::String)
            | (Value::Code(_), Kind::Code)
            | (Value::Handle(_), Kind::Handle)
            | (Value::Null, Kind::Handle)
    );
    if ok {
        v
    } else {
        ret.default()
    }
}

fn stmts_line(stmts: &[Stmt]) -> u32 {
    stmts.first().map_or(0, |s| match s {
        Stmt::Set(x) => x.value.line,
        Stmt::Call(c) => c.args.first().map_or(0, |e| e.line),
        Stmt::If(i) => i.cond.line,
        Stmt::Loop(b) => stmts_line(b),
        Stmt::ExitWhen(e) => e.line,
        Stmt::Return { line, .. } => *line,
    })
}

fn truthy(v: Value, line: u32) -> Result<bool, ExecError> {
    match v {
        Value::Bool(b) => Ok(b),
        _ => Err(ExecError {
            line,
            kind: ExecErrorKind::BadValue("条件须为布尔".to_string()),
        }),
    }
}

fn real_of(v: &Value) -> f32 {
    match v {
        Value::Real(r) => *r,
        Value::Int(i) => *i as f32,
        _ => 0.0,
    }
}

fn values_eq(l: &Value, r: &Value) -> bool {
    match (l, r) {
        (Value::Int(_), Value::Int(_))
        | (Value::Bool(_), Value::Bool(_))
        | (Value::Str(_), Value::Str(_))
        | (Value::Code(_), Value::Code(_))
        | (Value::Handle(_), Value::Handle(_)) => l == r,
        // 判空：null 只等于 null（常规分配器从 1 起，不存在 0 句柄）
        (Value::Null, Value::Null) => true,
        // 数值混合相等（int == real 在 JASS 合法）
        _ => {
            matches!(l, Value::Int(_) | Value::Real(_))
                && matches!(r, Value::Int(_) | Value::Real(_))
                && real_of(l) == real_of(r)
        }
    }
}

fn binop(op: BinOp, l: Value, r: Value, line: u32) -> Result<Value, ExecError> {
    let bad = |what: &str| ExecError {
        line,
        kind: ExecErrorKind::BadValue(what.to_string()),
    };
    match op {
        BinOp::Add => match (&l, &r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a.wrapping_add(*b))),
            (Value::Str(a), Value::Str(b)) => Ok(Value::Str(format!("{a}{b}").into())),
            _ if is_num(&l) && is_num(&r) => Ok(Value::Real(real_of(&l) + real_of(&r))),
            _ => Err(bad("加法要求两整数/两实数/两字符串")),
        },
        BinOp::Sub | BinOp::Mul => {
            if let (Value::Int(a), Value::Int(b)) = (&l, &r) {
                let v = if op == BinOp::Sub {
                    a.wrapping_sub(*b)
                } else {
                    a.wrapping_mul(*b)
                };
                Ok(Value::Int(v))
            } else if is_num(&l) && is_num(&r) {
                let v = if op == BinOp::Sub {
                    real_of(&l) - real_of(&r)
                } else {
                    real_of(&l) * real_of(&r)
                };
                Ok(Value::Real(v))
            } else {
                Err(bad("算术要求数值"))
            }
        }
        BinOp::Div => match (&l, &r) {
            (Value::Int(a), Value::Int(b)) => {
                if *b == 0 {
                    return Err(ExecError {
                        line,
                        kind: ExecErrorKind::DivByZero,
                    });
                }
                Ok(Value::Int(a.wrapping_div(*b)))
            }
            _ if is_num(&l) && is_num(&r) => Ok(Value::Real(real_of(&l) / real_of(&r))),
            _ => Err(bad("除法要求数值")),
        },
        BinOp::Eq => Ok(Value::Bool(values_eq(&l, &r))),
        BinOp::NotEq => Ok(Value::Bool(!values_eq(&l, &r))),
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            if !is_num(&l) || !is_num(&r) {
                return Err(bad("比较要求数值"));
            }
            let v = if let (Value::Int(a), Value::Int(b)) = (&l, &r) {
                match op {
                    BinOp::Lt => a < b,
                    BinOp::Le => a <= b,
                    BinOp::Gt => a > b,
                    _ => a >= b,
                }
            } else {
                let (a, b) = (real_of(&l), real_of(&r));
                match op {
                    BinOp::Lt => a < b,
                    BinOp::Le => a <= b,
                    BinOp::Gt => a > b,
                    _ => a >= b,
                }
            };
            Ok(Value::Bool(v))
        }
        // 短路已在 eval 处理；到这里说明操作数错型
        BinOp::And | BinOp::Or => Err(bad("and/or 要求布尔")),
    }
}

fn is_num(v: &Value) -> bool {
    matches!(v, Value::Int(_) | Value::Real(_))
}
