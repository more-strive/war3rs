//! JASS AST：只承载结构与行号，不做任何语义判断（类型检查是下一层）

/// 整个脚本文件的顶层声明序列
#[derive(Debug, Clone, Default)]
pub struct Program {
    pub decls: Vec<Decl>,
}

/// 顶层声明
#[derive(Debug, Clone)]
pub enum Decl {
    /// `type event extends handle`
    Type(TypeDecl),
    /// `native TriggerRegisterPlayerUnitEvent takes ... returns ...`
    Native(NativeDecl),
    /// `function InitGlobals takes nothing returns nothing ... endfunction`
    Function(FuncDecl),
    /// `globals ... endglobals`（一次声明块，内含多条全局变量）
    Globals(Vec<GlobalDecl>),
}

#[derive(Debug, Clone)]
pub struct TypeDecl {
    pub name: String,
    pub extends: String,
    pub line: u32,
}

/// 函数/原生声明共享的签名形状
#[derive(Debug, Clone)]
pub struct Signature {
    pub name: String,
    /// `takes` 参数表；`takes nothing` 为空
    pub params: Vec<Param>,
    /// `returns nothing` 为 None
    pub returns: Option<String>,
}

/// 参数：`TYPE [NAME]`（原生声明的参数名语法上可省）
#[derive(Debug, Clone)]
pub struct Param {
    pub ty: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone)]
pub struct NativeDecl {
    pub constant: bool,
    pub sig: Signature,
    pub line: u32,
}

#[derive(Debug, Clone)]
pub struct FuncDecl {
    pub sig: Signature,
    pub locals: Vec<LocalDecl>,
    pub body: Vec<Stmt>,
    pub line: u32,
}

#[derive(Debug, Clone)]
pub struct LocalDecl {
    pub ty: String,
    pub array: bool,
    pub name: String,
    pub init: Option<Expr>,
    pub line: u32,
}

/// globals 块内一条：`[constant] TYPE [array] NAME [= expr]`
#[derive(Debug, Clone)]
pub struct GlobalDecl {
    pub constant: bool,
    pub ty: String,
    pub array: bool,
    pub name: String,
    pub init: Option<Expr>,
    pub line: u32,
}

/// 语句。行号挂在每条自身；`debug set ...` / `debug call ...`
/// 只在调试构建执行，但语法层与普通语句同构
#[derive(Debug, Clone)]
pub enum Stmt {
    Set(SetStmt),
    Call(CallStmt),
    If(IfStmt),
    Loop(Vec<Stmt>),
    /// `exitwhen cond`（行号在条件里）
    ExitWhen(Expr),
    /// `return [expr]`
    Return {
        value: Option<Expr>,
        line: u32,
    },
}

#[derive(Debug, Clone)]
pub struct SetStmt {
    pub debug: bool,
    pub name: String,
    pub index: Option<Expr>,
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub struct CallStmt {
    pub debug: bool,
    pub name: String,
    pub args: Vec<Expr>,
}

#[derive(Debug, Clone)]
pub struct IfStmt {
    pub cond: Expr,
    pub then: Vec<Stmt>,
    /// `elseif cond then ...` 依序展开（else-if 链）
    pub else_ifs: Vec<(Expr, Vec<Stmt>)>,
    pub else_: Vec<Stmt>,
}

/// 表达式：行号在节点上，kind 决定形状
#[derive(Debug, Clone)]
pub struct Expr {
    pub line: u32,
    pub kind: ExprKind,
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    Int(u32),
    Real(f32),
    Str(String),
    /// `'AHwe'`（字节原样保留，值化 = 高位起逐字节拼 u32）
    FourCC([u8; 4]),
    Bool(bool),
    /// `null`
    Null,
    /// `function foo`——代码引用（回调注册用）
    CodeRef(String),
    /// 裸变量
    Var(String),
    /// `name[index]`
    Index {
        name: String,
        index: Box<Expr>,
    },
    /// `name(args...)`（数组取值/函数调用统一形状，类型检查再分）
    Call {
        name: String,
        args: Vec<Expr>,
    },
    /// `-expr` / `not expr`
    Unary {
        op: UnOp,
        expr: Box<Expr>,
    },
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

/// 语料规模统计（CLI 与验收测试共用：数字对不上 = 语法层退化）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stats {
    pub types: usize,
    pub natives: usize,
    pub functions: usize,
    pub globals: usize,
    pub locals: usize,
    pub stmts: usize,
}

impl Program {
    pub fn stats(&self) -> Stats {
        fn count_stmts(stmts: &[Stmt], out: &mut Stats) {
            for s in stmts {
                out.stmts += 1;
                match s {
                    Stmt::If(i) => {
                        count_stmts(&i.then, out);
                        for (_, b) in &i.else_ifs {
                            count_stmts(b, out);
                        }
                        count_stmts(&i.else_, out);
                    }
                    Stmt::Loop(b) => count_stmts(b, out),
                    _ => {}
                }
            }
        }
        let mut s = Stats::default();
        for d in &self.decls {
            match d {
                Decl::Type(_) => s.types += 1,
                Decl::Native(_) => s.natives += 1,
                Decl::Function(f) => {
                    s.functions += 1;
                    s.locals += f.locals.len();
                    count_stmts(&f.body, &mut s);
                }
                Decl::Globals(g) => s.globals += g.len(),
            }
        }
        s
    }
}
