//! 语句执行与表达式求值（从解释器壳拆出的执行核）。
//!
//! 帧与控制流信号也在这里——只有执行核碰它们。语义注记见父模块
//! （intp.rs 头注释）：1.26 运行时对齐、防御性报错不 panic。

use w3jass::{BinOp, Expr, ExprKind, Stmt, UnOp};

use super::{ArraySlot, Interp, ARRAY_MAX_INDEX};
use crate::value::{Kind, Value};
use crate::{ExecError, ExecErrorKind};

/// 一个函数调用的局部环境（标量线性扫——JASS 局部个位数；数组罕见）
pub(crate) struct Frame {
    pub(crate) scalars: Vec<(String, Value)>,
    pub(crate) arrays: Vec<(String, ArraySlot)>,
}

impl Frame {
    pub(crate) fn new() -> Self {
        Self {
            scalars: Vec::new(),
            arrays: Vec::new(),
        }
    }
}

/// 控制流信号：Normal 继续；Exit 被 loop 消费；Return 传到函数边界
pub(crate) enum Flow {
    Normal,
    Exit,
    Return(Option<Value>),
}

impl<'a> Interp<'a> {
    pub(crate) fn exec_stmts(
        &mut self,
        stmts: &'a [Stmt],
        frame: &mut Frame,
    ) -> Result<Flow, ExecError> {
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

    pub(crate) fn eval(&mut self, e: &'a Expr, frame: &mut Frame) -> Result<Value, ExecError> {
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
// （zero_on_mismatch 供解释器壳的函数边界调用，pub(crate)）

/// 1.24+ 错型返回零化（return bug 修复语义）：返回值类型与签名不符 →
/// 签名类型零值；唯一豁免 int→real（语言级合法隐转，真转值）
pub(crate) fn zero_on_mismatch(ret: Kind, v: Value) -> Value {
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
