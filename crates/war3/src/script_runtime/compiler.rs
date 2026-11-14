//! JASS 源→指令流最小编译器（E-0211 增补K 消费，2026-11-14）。
//!
//! **证据面（`evidence/summaries/e0211k-compilerchain.txt`；行为锚随项注记）**：
//! - **词法**＝scanner DFA 四表+关键字桶零桥 dump（J② 收口）：37 关键字全表带引擎
//!   token 码（`function`→0x11b 等）、标识符 `[A-Za-z][A-Za-z0-9_]*`（DFA default
//!   回落链实证下划线/数字续链）、字面量类（十进制/八进制/`$`hex/`0x`hex/real/
//!   串/字符）、`//` 行注释、`==`/`!=`/`<=`/`>=` 多字符运算符、单字符裸 token。
//! - **语法**＝LR 归约主环 FUN_6f7f9070 的 rule→节点构造器全映射（42 体批取）
//!   +真实语料形态；子集=函数定义（`takes nothing`）/globals/`type`/`native`
//!   声明/局部与全局标量/`set`/`call`/`return`/字面量/标识符读/调用表达式/
//!   一元负·非。
//! - **发射**＝逐节点 vt+8 代码生成体（发射器 callers 29 体 + FUN_6f7e96b0/
//!   97c0/9f70）：指令字 `op<<24|a<<16|b<<8|c`+立即数；寄存器=游标+位图分配器
//!   （FUN_6f7e99f0 形：取游标、标记、游标+1 越过在用）；调用表达式结果恒落
//!   **槽 0**（NodeCall 不分配寄存器——0x15/0x16 返回值→槽 0 与父节点 a=0
//!   写链闭合）；`<init>`（全局初始化合成函数）先行（NodeFile FUN_6f7e96b0
//!   发射序）；unit 尾 `0x01,0`（parse 环收尾）。
//!
//! **子集发射序全录**（体级证据 FUN_6f7eXXXX）：
//! - 函数头 [`FN_STARTFUNC`]：`0x03,a=0`+symref；尾 [`FN_FUNCTION`]：
//!   〔returns 类型时 `0x0c,a=0,b=0,imm=0` 默认返回值〕`0x27,0` `0x04,0`。
//! - 局部声明 [`FN_LOCAL`]：`0x05,a=型,imm=symref`〔初值：表达式→reg，
//!   `0x11,a=reg,imm=symref`〕；全局 [`FN_GLOBAL`] 同形 op=0x07。
//! - `set x = e` [`FN_SET`]：`e`→reg，`0x11,a=reg,imm=symref(x)`。
//! - 调用 [`FN_CALL`]：实参左序各 `e`→reg、`0x13,a=reg`；native（注册判定）
//!   `0x15,imm=symref`；JASS `0x16,imm=symref`〔argc>0 时 `0x0b,a=argc`〕。
//! - `return e` [`FN_RETURN`]：`e`→reg，`0x0d,a=0,b=reg`，`0x27,0`。
//! - 字面量 [`FN_INT`/`FN_REAL`/`FN_STRING`/`FN_BOOL`]：`0x0c,a=reg,b=型,
//!   imm=值|symref`；标识符读 [`FN_VAR`]：`0x0e,a=reg,b=型,imm=symref`。
//! - 一元负/非（`FUN_6f7ea080` 样板+解释器 0x25/0x26 臂——**模式级组合证据**）：
//!   `e`→reg，`0x25|0x26,a=reg`（原位）。
//! - `type X extends Y` [`FN_TYPEDECL`]：`0x09,imm=symref(X)` `0x0a,imm=symref(Y)`。
//!
//! **明确不支持（结构化 [`CompileUnsupported`]，锚=证据位；界外函数整体不发射
//! ——回滚到函数头之前，与「不静默忽略」同源）**：形参（记录发射体算术未全解
//! =FUN_6f7e9300）、数组族（0x06/0x08/0x10/0x12）、算术/比较/逻辑二元表达式
//! （NodeAdd 族 vt+8 桩未定位——eb240/eb280 callers 空=间接调用 xref 盲区在
//! 档）、if/loop/exitwhen（发射体已读未逐段转录）、`function` 引用表达式、
//! `debug` 前缀、globals 非子集初值。**编译器语义边界**：引擎编译失败=全单元
//! 产物 0；产品面=子集内函数照常发射+界外构造逐条 [`CompileUnsupported``]——
//! 非引擎失败语义的复刻。
//!
//! **word1 符号引用编码**（J3-①）：引擎=intern 序号（FUN_6f7e04a0=id 索引
//! 符号表）与 "main" 串指针（FUN_6f7e96b0）混用；产品=首次出现序 id+
//! [`CompileOutput::symbol_names`] 侧表（`jass::stream::load_stream` 的
//! resolver 契约同形解耦）。
//!
//! **寄存器游标重置点未取证**（构造器体无重置指令；单位级单调与 256 位图
//! 矛盾悬置）——产品按函数边界重置（真实函数临时数≪256 保守对齐）。

// ===== 发射体 VA 锚（docs 证据档对应） =====
pub const FN_EMIT: u32 = 0x6f7e_b1d0;
pub const FN_INT: u32 = 0x6f7e_99f0;
pub const FN_REAL: u32 = 0x6f7e_9d40;
pub const FN_STRING: u32 = 0x6f7e_9fe0;
pub const FN_BOOL: u32 = 0x6f7e_93f0;
pub const FN_VAR: u32 = 0x6f7e_a0e0;
pub const FN_LOCAL: u32 = 0x6f7e_9ad0;
pub const FN_GLOBAL: u32 = 0x6f7e_9560;
pub const FN_SET: u32 = 0x6f7e_9e10;
pub const FN_CALL: u32 = 0x6f7e_9450;
pub const FN_ARGLIST: u32 = 0x6f7e_92a0;
pub const FN_RETURN: u32 = 0x6f7e_9da0;
pub const FN_FUNCTION: u32 = 0x6f7e_9740;
pub const FN_STARTFUNC: u32 = 0x6f7e_9f70;
pub const FN_INIT: u32 = 0x6f7e_97c0;
pub const FN_TYPEDECL: u32 = 0x6f7e_9870;
pub const FN_UNARY: u32 = 0x6f7e_a080;
pub const FN_IF: u32 = 0x6f7e_9920;
pub const FN_LOOP: u32 = 0x6f7e_9bf0;
pub const FN_PARAM: u32 = 0x6f7e_9300;
/// 局部数组声明发射体（FUN_6f7e9cc0——`local T array n`/带尺寸记录）。
pub const FN_DECL_ARRAY: u32 = 0x6f7e_9cc0;

// ===== opcode（jass::stream 契约同值；本模块自持以便 #[path] 双编译） =====
const OP_END: u8 = 0x01;
const OP_FUNCDEF: u8 = 0x03;
const OP_DECL_LOCAL: u8 = 0x05;
const OP_DECL_GLOBAL: u8 = 0x07;
const OP_POP_ARGS: u8 = 0x0b;
const OP_LITERAL: u8 = 0x0c;
const OP_COPY: u8 = 0x0d;
const OP_VAR_READ: u8 = 0x0e;
const OP_VAR_WRITE: u8 = 0x11;
const OP_PUSH_ARG: u8 = 0x13;
const OP_NATIVE_CALL: u8 = 0x15;
const OP_JASS_CALL: u8 = 0x16;
const OP_NEG: u8 = 0x25;
const OP_NOT: u8 = 0x26;
const OP_RETURN: u8 = 0x27;
const OP_FUNCEND: u8 = 0x04;
const OP_TYPE_NAME: u8 = 0x09;
const OP_TYPE_PARENT: u8 = 0x0a;

// ===== 槽型码（jass::stream::slot_kind 同值） =====
pub const KIND_CODE: u8 = 3;
pub const KIND_HANDLE: u8 = 2;
pub const KIND_INTEGER: u8 = 4;
pub const KIND_REAL: u8 = 5;
pub const KIND_STRING: u8 = 6;
pub const KIND_BOOLEAN: u8 = 8;

// ===== 关键字表（零桥 DFA 桶项全枚举，probe_e0211k_tables.py 断言集） =====
/// 关键字→引擎 token 码（FUN_6f7faff0 尾 switch 类码映射）。
pub const KEYWORDS: &[(&str, u16)] = &[
    ("and", 0x128),
    ("array", 0x10f),
    ("boolean", 0x101),
    ("call", 0x110),
    ("code", 0x105),
    ("constant", 0x111),
    ("debug", 0x112),
    ("else", 0x113),
    ("elseif", 0x114),
    ("endfunction", 0x115),
    ("endglobals", 0x116),
    ("endif", 0x117),
    ("endloop", 0x118),
    ("exitwhen", 0x119),
    ("extends", 0x11a),
    ("false", 0x10e),
    ("function", 0x11b),
    ("globals", 0x11c),
    ("handle", 0x107),
    ("if", 0x11d),
    ("integer", 0x102),
    ("local", 0x11e),
    ("loop", 0x11f),
    ("native", 0x120),
    ("not", 0x12f),
    ("nothing", 0x121),
    ("null", 0x106),
    ("or", 0x129),
    ("real", 0x104),
    ("return", 0x122),
    ("returns", 0x123),
    ("set", 0x124),
    ("string", 0x103),
    ("takes", 0x125),
    ("then", 0x126),
    ("true", 0x10d),
    ("type", 0x127),
];

/// `<init>` 合成函数名（jass::stream::INIT_FUNC_NAME 同串）。
pub const INIT_FUNC_NAME: &str = "<init>";

/// 一个编译输入源（引擎多源串行拼接进同一 token 流——FUN_6f7facc0 三源喂入）。
pub struct SourceFile<'a> {
    pub name: &'a str,
    pub text: &'a str,
}

/// 界外构造（证据未闭合——结构化拒绝，不静默忽略）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileUnsupported {
    pub line: usize,
    pub what: &'static str,
    /// 证据位锚（发射体/解释器 VA）。
    pub anchor: u32,
    pub detail: String,
}

/// 词法/语法失败（子集文法内的确定性错误）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileError {
    Lex { line: usize, what: String },
    Parse { line: usize, what: String },
}

/// 一个已发射函数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledFunc {
    pub name: String,
    pub line: usize,
    pub symref: u32,
    pub returns_value: bool,
}

/// 编译产物。
pub struct CompileOutput {
    /// 指令字流（装载遍 `jass::stream::load_stream` 直接消费）。
    pub words: Vec<u32>,
    /// symref id→名（首现序；resolver 供给面）。
    pub symbol_names: Vec<String>,
    /// 已发射函数（依出现序；`<init>` 若有在最前——NodeFile 发射序）。
    pub functions: Vec<CompiledFunc>,
    /// 界外构造清单。
    pub unsupported: Vec<CompileUnsupported>,
    /// 源内 native 声明数（引擎侧另有 NATIVE_TABLE 注册面）。
    pub native_decls: usize,
    /// 源内 type 声明数（0x09/0x0a 记录对发射）。
    pub type_decls: usize,
}

/// 编译选项。
pub struct CompileOptions<'a> {
    /// native 注册判定（引擎=符号 kind 9——NodeCall ctor `piVar1[1]==9`；
    /// 产品侧=NATIVE_TABLE 查询闭包）。
    pub is_native: &'a dyn Fn(&str) -> bool,
}

impl Default for CompileOptions<'_> {
    fn default() -> Self {
        CompileOptions {
            is_native: &|_| false,
        }
    }
}

// ===== 词法 =====

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Kw(&'static str, u16),
    Ident(String),
    Int(i32),
    Real(f32),
    /// 串字面量（解码后文本——RCString 转义集 \" \' \\ \b \f \n \r \t）。
    Str(String),
    /// 多字符运算符（`==`/`!=`/`<=`/`>=`）。
    Op2(&'static str),
    /// 单字符裸 token（引擎=字符值本身）。
    Op1(char),
}

fn lex(src: &str, file: &str, out: &mut Vec<(Tok, usize)>) -> Result<(), CompileError> {
    let b = src.as_bytes();
    let mut i = 0usize;
    let mut line = 1usize;
    while i < b.len() {
        let c = b[i];
        match c {
            b' ' | b'\t' | b'\r' => {
                i += 1;
            }
            b'\n' => {
                line += 1;
                i += 1;
            }
            b'/' if i + 1 < b.len() && b[i + 1] == b'/' => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'A'..=b'Z' | b'a'..=b'z' => {
                let s = i;
                while i < b.len() && matches!(b[i], b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_')
                {
                    i += 1;
                }
                let word = &src[s..i];
                match KEYWORDS.iter().find(|(k, _)| *k == word) {
                    Some((k, code)) => out.push((Tok::Kw(k, *code), line)),
                    None => out.push((Tok::Ident(word.to_string()), line)),
                }
            }
            b'0' if i + 1 < b.len() && (b[i + 1] == b'x' || b[i + 1] == b'X') => {
                let s = i + 2;
                i = s;
                while i < b.len() && matches!(b[i], b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F') {
                    i += 1;
                }
                let v = i64::from_str_radix(&src[s..i], 16).map_err(|_| CompileError::Lex {
                    line,
                    what: format!("{file}: 十六进制字面量解析失败"),
                })?;
                out.push((Tok::Int(v as i32), line));
            }
            b'$' => {
                let s = i + 1;
                i = s;
                while i < b.len() && matches!(b[i], b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F') {
                    i += 1;
                }
                if s == i {
                    return Err(CompileError::Lex {
                        line,
                        what: format!("{file}: `$` 后无十六进制数字"),
                    });
                }
                let v = i64::from_str_radix(&src[s..i], 16).map_err(|_| CompileError::Lex {
                    line,
                    what: format!("{file}: `$` 十六进制字面量解析失败"),
                })?;
                out.push((Tok::Int(v as i32), line));
            }
            b'0'..=b'9' | b'.' => {
                // 八进制/real：数字与点混合（'.0'/'0.'/'0.0' 均为 real 形；
                // 纯 `0[0-7]*` 为八进制——DFA 类 0x2b/0x2e 形态）。
                let s = i;
                let mut has_dot = false;
                while i < b.len() && matches!(b[i], b'0'..=b'9' | b'.') {
                    if b[i] == b'.' {
                        if has_dot {
                            break;
                        }
                        has_dot = true;
                    }
                    i += 1;
                }
                let text = &src[s..i];
                if has_dot {
                    let v: f32 = text.parse().map_err(|_| CompileError::Lex {
                        line,
                        what: format!("{file}: real 字面量解析失败：{text}"),
                    })?;
                    out.push((Tok::Real(v), line));
                } else if text.starts_with('0') && text.len() > 1 {
                    let v = i64::from_str_radix(text, 8).map_err(|_| CompileError::Lex {
                        line,
                        what: format!("{file}: 八进制字面量解析失败：{text}"),
                    })?;
                    out.push((Tok::Int(v as i32), line));
                } else {
                    let v: i64 = text.parse().map_err(|_| CompileError::Lex {
                        line,
                        what: format!("{file}: 整数字面量溢出：{text}"),
                    })?;
                    out.push((Tok::Int(v as i32), line));
                }
            }
            b'"' => {
                i += 1;
                let mut val = String::new();
                loop {
                    if i >= b.len() {
                        return Err(CompileError::Lex {
                            line,
                            what: format!("{file}: 未终结串字面量"),
                        });
                    }
                    match b[i] {
                        b'"' => {
                            i += 1;
                            break;
                        }
                        b'\\' => {
                            if i + 1 >= b.len() {
                                return Err(CompileError::Lex {
                                    line,
                                    what: format!("{file}: 转义序列截断"),
                                });
                            }
                            let e = b[i + 1];
                            // RCString 转义集（FUN_6f7f4b00）；界外=default 臂原样。
                            let r = match e {
                                b'"' => '"',
                                b'\'' => '\'',
                                b'\\' => '\\',
                                b'b' => '\u{8}',
                                b'f' => '\u{c}',
                                b'n' => '\n',
                                b'r' => '\r',
                                b't' => '\t',
                                other => other as char,
                            };
                            val.push(r);
                            i += 2;
                        }
                        ch => {
                            val.push(ch as char);
                            i += 1;
                        }
                    }
                }
                out.push((Tok::Str(val), line));
            }
            b'=' | b'!' | b'<' | b'>' if i + 1 < b.len() && b[i + 1] == b'=' => {
                let op = match c {
                    b'=' => "==",
                    b'!' => "!=",
                    b'<' => "<=",
                    _ => ">=",
                };
                out.push((Tok::Op2(op), line));
                i += 2;
            }
            _ => {
                out.push((Tok::Op1(c as char), line));
                i += 1;
            }
        }
    }
    Ok(())
}

// ===== 发射基础设施 =====

/// 表达式求值结果落点：调用表达式=槽 0（NodeCall 不分配寄存器——0x15/0x16
/// 返回值→槽 0 与父节点 a=0 写链闭合），其余=分配的寄存器。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Reg(u8),
    Slot0,
}

struct Parser<'a> {
    toks: Vec<(Tok, usize)>,
    pos: usize,
    file: &'a str,
    /// 发射字流（函数体直接落；`<init>` 体走旁路缓冲）。
    words: Vec<u32>,
    init_words: Vec<u32>,
    symbol_names: Vec<String>,
    interned: std::collections::HashMap<String, u32>,
    /// 寄存器游标+位图（FUN_6f7e99f0 形：取游标、标记、越过在用）。
    reg_cursor: u8,
    reg_used: [bool; 256],
    types: std::collections::HashMap<String, u8>,
    /// 全局变量名→（型, symref）。
    globals: std::collections::HashMap<String, (u8, u32)>,
    /// 当前函数局部变量名→型。
    locals: std::collections::HashMap<String, u8>,
    unsupported: Vec<CompileUnsupported>,
    /// 当前函数 doom 旗（函数体内任何界外记录→整函数回滚；globals 域记录
    /// 不回滚 <init>——全局各自独立，缺失常量运行期落返回码 6 诚实面）。
    fn_doomed: bool,
    functions: Vec<CompiledFunc>,
    native_decls: usize,
    type_decls: usize,
    init_globals: usize,
    opts: &'a CompileOptions<'a>,
}

impl<'a> Parser<'a> {
    fn new(toks: Vec<(Tok, usize)>, file: &'a str, opts: &'a CompileOptions<'a>) -> Self {
        let mut types = std::collections::HashMap::new();
        types.insert("integer".to_string(), KIND_INTEGER);
        types.insert("real".to_string(), KIND_REAL);
        types.insert("string".to_string(), KIND_STRING);
        types.insert("boolean".to_string(), KIND_BOOLEAN);
        types.insert("code".to_string(), KIND_CODE);
        types.insert("handle".to_string(), KIND_HANDLE);
        Parser {
            toks,
            pos: 0,
            file,
            words: Vec::new(),
            init_words: Vec::new(),
            symbol_names: Vec::new(),
            interned: std::collections::HashMap::new(),
            reg_cursor: 0,
            reg_used: [false; 256],
            types,
            globals: std::collections::HashMap::new(),
            locals: std::collections::HashMap::new(),
            unsupported: Vec::new(),
            fn_doomed: false,
            functions: Vec::new(),
            native_decls: 0,
            type_decls: 0,
            init_globals: 0,
            opts,
        }
    }

    // ---- token 面 ----
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos).map(|t| &t.0)
    }

    fn peek2(&self) -> Option<&Tok> {
        self.toks.get(self.pos + 1).map(|t| &t.0)
    }

    fn line(&self) -> usize {
        self.tops_line()
    }

    fn tops_line(&self) -> usize {
        self.toks
            .get(self.pos)
            .or(self.toks.last())
            .map(|t| t.1)
            .unwrap_or(0)
    }

    fn bump(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).map(|t| t.0.clone());
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn eat_kw(&mut self, kw: &str) -> bool {
        if matches!(self.peek(), Some(Tok::Kw(k, _)) if *k == kw) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect_kw(&mut self, kw: &str) -> Result<(), CompileError> {
        if self.eat_kw(kw) {
            Ok(())
        } else {
            Err(CompileError::Parse {
                line: self.line(),
                what: format!("{}: 期望 `{kw}`，见 {:?}", self.file, self.peek()),
            })
        }
    }

    fn ident(&mut self) -> Result<String, CompileError> {
        match self.peek().cloned() {
            Some(Tok::Ident(n)) => {
                self.pos += 1;
                Ok(n)
            }
            other => Err(CompileError::Parse {
                line: self.line(),
                what: format!("{}: 期望标识符，见 {:?}", self.file, other),
            }),
        }
    }

    /// 类型名：六基本型是**关键字**（DFA 类 0..6）——类型位并收关键字与
    /// 标识符（`type X extends Y` 的派生类型名）。
    fn type_name(&mut self) -> Result<String, CompileError> {
        match self.peek().cloned() {
            Some(Tok::Kw(k, _))
                if matches!(
                    k,
                    "integer" | "real" | "string" | "boolean" | "code" | "handle"
                ) =>
            {
                self.pos += 1;
                Ok(k.to_string())
            }
            Some(Tok::Ident(n)) => {
                self.pos += 1;
                Ok(n)
            }
            other => Err(CompileError::Parse {
                line: self.line(),
                what: format!("{}: 期望类型名，见 {:?}", self.file, other),
            }),
        }
    }

    fn eat_op1(&mut self, c: char) -> bool {
        if matches!(self.peek(), Some(Tok::Op1(o)) if *o == c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect_op1(&mut self, c: char) -> Result<(), CompileError> {
        if self.eat_op1(c) {
            Ok(())
        } else {
            Err(CompileError::Parse {
                line: self.line(),
                what: format!("{}: 期望 `{c}`，见 {:?}", self.file, self.peek()),
            })
        }
    }

    // ---- 发射面 ----
    fn symref(&mut self, name: &str) -> u32 {
        if let Some(id) = self.interned.get(name) {
            return *id;
        }
        let id = self.symbol_names.len() as u32;
        self.symbol_names.push(name.to_string());
        self.interned.insert(name.to_string(), id);
        id
    }

    fn emit(&mut self, op: u8, a: u8, b: u8, c: u8, imm: u32) {
        let w0 = ((op as u32) << 24) | ((a as u32) << 16) | ((b as u32) << 8) | c as u32;
        self.words.push(w0);
        self.words.push(imm);
    }

    fn init_emit(&mut self, op: u8, a: u8, b: u8, c: u8, imm: u32) {
        let w0 = ((op as u32) << 24) | ((a as u32) << 16) | ((b as u32) << 8) | c as u32;
        self.init_words.push(w0);
        self.init_words.push(imm);
    }

    fn alloc(&mut self) -> u8 {
        // 引擎形（FUN_6f7e99f0）：取当前游标、置位、游标+1 越过在用。
        let r = self.reg_cursor;
        self.reg_used[r as usize] = true;
        let mut next = r.wrapping_add(1);
        while self.reg_used[next as usize] {
            next = next.wrapping_add(1);
        }
        self.reg_cursor = next;
        r
    }

    fn free(&mut self, r: u8) {
        self.reg_used[r as usize] = false;
    }

    /// 函数边界重置（游标重置点未取证——按函数级保守对齐，见模块 doc）。
    fn reset_frame(&mut self) {
        self.reg_cursor = 0;
        self.reg_used = [false; 256];
    }

    fn note_unsupported(&mut self, line: usize, what: &'static str, anchor: u32, detail: String) {
        self.fn_doomed = true;
        self.unsupported.push(CompileUnsupported {
            line,
            what,
            anchor,
            detail,
        });
    }

    // ---- 表达式 ----
    /// Ok(Err(()))=界外表达式（调用方记录）；Err(CompileError)=确定性语法错。
    fn parse_expr(&mut self) -> Result<Result<Place, ()>, CompileError> {
        let line = self.line();
        match self.peek().cloned() {
            Some(Tok::Int(v)) => {
                self.pos += 1;
                let r = self.alloc();
                self.emit(OP_LITERAL, r, KIND_INTEGER, 0, v as u32);
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Real(v)) => {
                self.pos += 1;
                let r = self.alloc();
                self.emit(OP_LITERAL, r, KIND_REAL, 0, v.to_bits());
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Str(s)) => {
                self.pos += 1;
                let sym = self.symref(&s);
                let r = self.alloc();
                self.emit(OP_LITERAL, r, KIND_STRING, 0, sym);
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Kw("true", _)) | Some(Tok::Kw("false", _)) => {
                let v = matches!(self.peek(), Some(Tok::Kw("true", _)));
                self.pos += 1;
                let r = self.alloc();
                self.emit(OP_LITERAL, r, KIND_BOOLEAN, 0, u32::from(v));
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Kw("null", _)) => {
                self.pos += 1;
                let r = self.alloc();
                self.emit(OP_LITERAL, r, 0, 0, 0);
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Op1('-')) => {
                self.pos += 1;
                let place = self.parse_expr()?;
                match place {
                    Ok(Place::Reg(r)) => {
                        self.emit(OP_NEG, r, 0, 0, 0);
                        Ok(Ok(Place::Reg(r)))
                    }
                    Ok(Place::Slot0) => {
                        self.emit(OP_NEG, 0, 0, 0, 0);
                        Ok(Ok(Place::Slot0))
                    }
                    Err(()) => Ok(Err(())),
                }
            }
            Some(Tok::Kw("not", _)) => {
                self.pos += 1;
                let place = self.parse_expr()?;
                match place {
                    Ok(Place::Reg(r)) => {
                        self.emit(OP_NOT, r, 0, 0, 0);
                        Ok(Ok(Place::Reg(r)))
                    }
                    Ok(Place::Slot0) => {
                        self.emit(OP_NOT, 0, 0, 0, 0);
                        Ok(Ok(Place::Slot0))
                    }
                    Err(()) => Ok(Err(())),
                }
            }
            Some(Tok::Kw("function", _)) => {
                // `function F` 引用表达式——表达式臂未定谳（NodeCode/StartFunc 分工）。
                self.pos += 1;
                let line2 = self.line();
                let name = self.ident().unwrap_or_default();
                self.note_unsupported(
                    line2,
                    "function 引用表达式",
                    FN_STARTFUNC,
                    format!("`function {name}`"),
                );
                Ok(Err(()))
            }
            Some(Tok::Ident(name)) => {
                self.pos += 1;
                if matches!(self.peek(), Some(Tok::Op1('('))) {
                    self.pos += 1;
                    let (argc, _ok) = self.parse_args("调用实参表达式", FN_CALL, line)?;
                    let sym = self.symref(&name);
                    if (self.opts.is_native)(&name) {
                        self.emit(OP_NATIVE_CALL, 0, 0, 0, sym);
                        Ok(Ok(Place::Slot0))
                    } else {
                        self.emit(OP_JASS_CALL, 0, 0, 0, sym);
                        if argc != 0 {
                            self.emit(OP_POP_ARGS, argc, 0, 0, 0);
                        }
                        Ok(Ok(Place::Slot0))
                    }
                } else if matches!(self.peek(), Some(Tok::Op1('['))) {
                    // 数组元素读（0x10 发射在案但数组域模型未取证）——
                    // 界外：平衡消费下标域到 `]`。
                    self.pos += 1;
                    let mut depth = 1i32;
                    while let Some(t) = self.peek() {
                        match t {
                            Tok::Op1('[') => depth += 1,
                            Tok::Op1(']') => {
                                depth -= 1;
                                if depth == 0 {
                                    self.pos += 1;
                                    break;
                                }
                            }
                            _ => {}
                        }
                        self.pos += 1;
                    }
                    self.note_unsupported(line, "数组元素读", FN_VAR, format!("`{name}[…]`"));
                    Ok(Err(()))
                } else {
                    // 变量读：局部优先全局回落（0x0e 臂双查同序）。
                    let kind = self
                        .locals
                        .get(&name)
                        .copied()
                        .or_else(|| self.globals.get(&name).map(|(k, _)| *k));
                    let sym = self.symref(&name);
                    let r = self.alloc();
                    self.emit(OP_VAR_READ, r, kind.unwrap_or(0), 0, sym);
                    Ok(Ok(Place::Reg(r)))
                }
            }
            _ => {
                // 界外表达式形态（括号表达式/二元运算头等）：消费本 token；
                // 括号组平衡到 `)`；交调用方记录。
                if matches!(self.peek(), Some(Tok::Op1('('))) {
                    self.pos += 1;
                    let mut depth = 1i32;
                    while let Some(t) = self.peek() {
                        match t {
                            Tok::Op1('(') => depth += 1,
                            Tok::Op1(')') => {
                                depth -= 1;
                                if depth == 0 {
                                    self.pos += 1;
                                    break;
                                }
                            }
                            _ => {}
                        }
                        self.pos += 1;
                    }
                    return Ok(Err(()));
                }
                if self.bump().is_none() {
                    return Err(CompileError::Parse {
                        line,
                        what: format!("{}: 表达式意外终止", self.file),
                    });
                }
                Ok(Err(()))
            }
        }
    }

    /// 界外实参消费：到本调用层的 `)` 或 `,` 止（保守平衡括号）。
    fn skip_to_call_end(&mut self) {
        let mut depth = 0i32;
        while let Some(t) = self.peek() {
            match t {
                Tok::Op1('(') => depth += 1,
                Tok::Op1(')') => {
                    if depth == 0 {
                        return;
                    }
                    depth -= 1;
                }
                Tok::Op1(',') if depth == 0 => return,
                Tok::Kw("set", _)
                | Tok::Kw("call", _)
                | Tok::Kw("return", _)
                | Tok::Kw("endfunction", _) => return,
                _ => {}
            }
            self.pos += 1;
        }
    }

    /// 表达式成功求值后的二元运算尾（`a op b`=界外——NodeAdd 族 vt+8 桩
    /// 未定位）：消费运算符+右操作数到边界；返回 true=已消费（调用方记录
    /// CompileUnsupported 并回滚所在函数/语句）。
    fn consume_binary_tail(&mut self, stmt_scope: bool) -> bool {
        let is_bin = matches!(
            self.peek(),
            Some(Tok::Op1(c)) if matches!(c, '+' | '-' | '*' | '/' | '%' | '<' | '>' | '=' | '!' | '&' | '|')
        ) || matches!(self.peek(), Some(Tok::Op2(_)));
        if !is_bin {
            return false;
        }
        self.pos += 1;
        if stmt_scope {
            self.skip_statement();
        } else {
            self.skip_to_call_end();
        }
        true
    }

    /// 语句头/域尾止（函数体内跳过界外语句）。**遇任何关键字即停**——
    /// 结构字（array/boolean/then/else 等）同为下一构造的起点，停集不全
    /// 会把 globals 尾段整吞（`trigger array X` 实测坑）。
    fn skip_statement(&mut self) {
        if matches!(self.peek(), Some(Tok::Kw(..))) {
            return;
        }
        while let Some(t) = self.peek() {
            if matches!(t, Tok::Kw(..)) {
                return;
            }
            self.pos += 1;
        }
    }

    /// 实参表（含界外元素→false）。返回（argc, ok）。
    fn parse_args(
        &mut self,
        what: &'static str,
        anchor: u32,
        line: usize,
    ) -> Result<(u8, bool), CompileError> {
        // 已消费 `(`；解析到 `)`。
        let mut ok = true;
        let mut argc: u8 = 0;
        if !self.eat_op1(')') {
            loop {
                match self.parse_expr()? {
                    Ok(Place::Reg(r)) => {
                        self.emit(OP_PUSH_ARG, r, 0, 0, 0);
                        self.free(r);
                        if self.consume_binary_tail(false) {
                            ok = false;
                        }
                    }
                    Ok(Place::Slot0) => {
                        self.emit(OP_PUSH_ARG, 0, 0, 0, 0);
                        if self.consume_binary_tail(false) {
                            ok = false;
                        }
                    }
                    Err(()) => {
                        self.skip_to_call_end();
                        ok = false;
                    }
                }
                argc = argc.wrapping_add(1);
                if self.eat_op1(',') {
                    continue;
                }
                self.expect_op1(')')?;
                break;
            }
        }
        if !ok {
            self.note_unsupported(line, what, anchor, "实参含界外表达式".into());
        }
        Ok((argc, ok))
    }

    /// 函数体到 `endfunction`。返回体是否全子集（false=有界外——调用方回滚）。
    fn parse_body(&mut self) -> Result<bool, CompileError> {
        let mut supported = true;
        loop {
            let line = self.line();
            match self.peek().cloned() {
                Some(Tok::Kw("endfunction", _)) => {
                    self.pos += 1;
                    return Ok(supported);
                }
                None => {
                    return Err(CompileError::Parse {
                        line,
                        what: format!("{}: 函数体未终结", self.file),
                    })
                }
                Some(Tok::Kw("debug", _)) => {
                    self.pos += 1;
                    self.note_unsupported(
                        line,
                        "debug 语句前缀",
                        FN_EMIT,
                        "NodeDebug 未取证".into(),
                    );
                    self.skip_statement();
                    supported = false;
                }
                Some(Tok::Kw("local", _)) => {
                    self.pos += 1;
                    let tyname = self.type_name()?;
                    let is_array = if matches!(self.peek(), Some(Tok::Kw("array", _))) {
                        self.pos += 1;
                        true
                    } else {
                        false
                    };
                    let name = self.ident()?;
                    if is_array {
                        // `local T array n`——名毕即构造完整（无余量可跳）。
                        self.note_unsupported(
                            line,
                            "局部数组声明",
                            FN_DECL_ARRAY,
                            format!("`local {tyname} array {name}`"),
                        );
                        supported = false;
                        continue;
                    }
                    let Some(kind) = self.types.get(&tyname).copied() else {
                        return Err(CompileError::Parse {
                            line,
                            what: format!("{}: 未知局部类型 {tyname}", self.file),
                        });
                    };
                    let sym = self.symref(&name);
                    self.emit(OP_DECL_LOCAL, kind, 0, 0, sym);
                    self.locals.insert(name.clone(), kind);
                    if self.eat_op1('=') {
                        let ok;
                        match self.parse_expr()? {
                            Ok(Place::Reg(r)) => {
                                self.emit(OP_VAR_WRITE, r, 0, 0, sym);
                                self.free(r);
                                ok = !self.consume_binary_tail(true);
                            }
                            Ok(Place::Slot0) => {
                                self.emit(OP_VAR_WRITE, 0, 0, 0, sym);
                                ok = !self.consume_binary_tail(true);
                            }
                            Err(()) => {
                                self.skip_statement();
                                ok = false;
                            }
                        }
                        if !ok {
                            self.note_unsupported(
                                line,
                                "局部初值表达式",
                                FN_LOCAL,
                                format!("`local {tyname} {name} = …`"),
                            );
                            supported = false;
                        }
                    }
                }
                Some(Tok::Kw("set", _)) => {
                    self.pos += 1;
                    let name = self.ident()?;
                    if matches!(self.peek(), Some(Tok::Op1('['))) {
                        self.note_unsupported(
                            line,
                            "数组元素赋值",
                            FN_SET,
                            format!("`set {name}[…]`"),
                        );
                        self.skip_statement();
                        supported = false;
                        continue;
                    }
                    self.expect_op1('=')?;
                    let ok;
                    match self.parse_expr()? {
                        Ok(Place::Reg(r)) => {
                            let sym = self.symref(&name);
                            self.emit(OP_VAR_WRITE, r, 0, 0, sym);
                            self.free(r);
                            ok = !self.consume_binary_tail(true);
                        }
                        Ok(Place::Slot0) => {
                            let sym = self.symref(&name);
                            self.emit(OP_VAR_WRITE, 0, 0, 0, sym);
                            ok = !self.consume_binary_tail(true);
                        }
                        Err(()) => {
                            self.skip_statement();
                            ok = false;
                        }
                    }
                    if !ok {
                        self.note_unsupported(
                            line,
                            "set 右值表达式",
                            FN_SET,
                            format!("`set {name} = …`"),
                        );
                        supported = false;
                    }
                }
                Some(Tok::Kw("call", _)) => {
                    self.pos += 1;
                    let name = self.ident()?;
                    self.expect_op1('(')?;
                    let (argc, ok) = self.parse_args("call 实参表达式", FN_CALL, line)?;
                    let sym = self.symref(&name);
                    if (self.opts.is_native)(&name) {
                        self.emit(OP_NATIVE_CALL, 0, 0, 0, sym);
                    } else {
                        self.emit(OP_JASS_CALL, 0, 0, 0, sym);
                        if argc != 0 {
                            self.emit(OP_POP_ARGS, argc, 0, 0, 0);
                        }
                    }
                    supported &= ok;
                }
                Some(Tok::Kw("return", _)) => {
                    self.pos += 1;
                    if matches!(self.peek(), Some(Tok::Kw("endfunction", _)) | None) {
                        self.emit(OP_RETURN, 0, 0, 0, 0);
                        continue;
                    }
                    let ok;
                    match self.parse_expr()? {
                        Ok(Place::Reg(r)) => {
                            self.emit(OP_COPY, 0, r, 0, 0);
                            self.free(r);
                            self.emit(OP_RETURN, 0, 0, 0, 0);
                            ok = !self.consume_binary_tail(true);
                        }
                        Ok(Place::Slot0) => {
                            self.emit(OP_RETURN, 0, 0, 0, 0);
                            ok = !self.consume_binary_tail(true);
                        }
                        Err(()) => {
                            self.skip_statement();
                            ok = false;
                        }
                    }
                    if !ok {
                        self.note_unsupported(
                            line,
                            "return 表达式",
                            FN_RETURN,
                            "`return …`".into(),
                        );
                        supported = false;
                    }
                }
                Some(Tok::Kw("if", _)) => {
                    self.pos += 1;
                    self.note_unsupported(line, "if 语句", FN_IF, "发射体已读未逐段转录".into());
                    self.skip_statement();
                    supported = false;
                }
                Some(Tok::Kw("loop", _)) => {
                    self.pos += 1;
                    self.note_unsupported(
                        line,
                        "loop 语句",
                        FN_LOOP,
                        "发射体已读未逐段转录".into(),
                    );
                    self.skip_statement();
                    supported = false;
                }
                Some(Tok::Kw("exitwhen", _)) => {
                    self.pos += 1;
                    self.note_unsupported(
                        line,
                        "exitwhen 语句",
                        0x6f7e_9650,
                        "循环槽分配未转录".into(),
                    );
                    self.skip_statement();
                    supported = false;
                }
                Some(Tok::Kw(k, _)) => {
                    // 结构性关键字落语句位（then/else/elseif/endif 等——
                    // 界外控制流残余）：吞键+残余条件域到语句头（函数已
                    // doom，整函数回滚收口）。
                    self.pos += 1;
                    self.skip_statement();
                    self.note_unsupported(line, "控制流残余关键字", FN_IF, format!("`{k}`"));
                    supported = false;
                }
                other => {
                    return Err(CompileError::Parse {
                        line,
                        what: format!("{}: 期望语句，见 {:?}", self.file, other),
                    })
                }
            }
        }
    }
}

/// 全局声明（类型位已消费）：0x07 声明+可选 <init> 初值（FUN_6f7e9560 序）。
fn declare_global(p: &mut Parser<'_>, gline: usize, tyname: &str) -> Result<(), CompileError> {
    let is_array = matches!(p.peek(), Some(Tok::Kw("array", _)));
    if is_array {
        p.pos += 1;
    }
    let name = p.ident()?;
    if is_array {
        // `T array n`——名毕即构造完整（无余量可跳；skip 会吞进下一声明）。
        p.note_unsupported(
            gline,
            "全局数组声明",
            FN_DECL_ARRAY,
            format!("`{tyname} array {name}`"),
        );
        return Ok(());
    }
    let Some(kind) = p.types.get(tyname).copied() else {
        return Err(CompileError::Parse {
            line: gline,
            what: format!("{}: 未知全局类型 {tyname}", p.file),
        });
    };
    let sym = p.symref(&name);
    p.globals.insert(name.clone(), (kind, sym));
    p.init_emit(OP_DECL_GLOBAL, kind, 0, 0, sym);
    p.init_globals += 1;
    let init_before = p.init_words.len();
    if p.eat_op1('=') {
        // <init> 语境求值（局部表空；求值字并入 init 体）。
        p.reset_frame();
        let before = p.words.len();
        let ok;
        match p.parse_expr()? {
            Ok(Place::Reg(r)) => {
                p.init_words.extend(p.words.split_off(before));
                p.init_emit(OP_VAR_WRITE, r, 0, 0, sym);
                ok = !p.consume_binary_tail(true);
            }
            Ok(Place::Slot0) => {
                p.init_words.extend(p.words.split_off(before));
                p.init_emit(OP_VAR_WRITE, 0, 0, 0, sym);
                ok = !p.consume_binary_tail(true);
            }
            Err(()) => {
                p.skip_statement();
                ok = false;
            }
        }
        if !ok {
            p.words.truncate(before);
            p.init_words.truncate(init_before);
            p.note_unsupported(gline, "全局初值表达式", FN_GLOBAL, format!("`{name} = …`"));
        }
    }
    Ok(())
}

/// 编译多源单元（引擎三文件拼接序）。
pub fn compile_unit(
    sources: &[SourceFile<'_>],
    opts: &CompileOptions<'_>,
) -> Result<CompileOutput, CompileError> {
    let mut toks = Vec::new();
    for sf in sources {
        lex(sf.text, sf.name, &mut toks)?;
    }
    let first_file = sources.first().map(|s| s.name).unwrap_or("");
    let mut p = Parser::new(toks, first_file, opts);

    // 第一遍：type 声明收集（型表先行——声明/读依赖；发射仍按出现序在主遍）。
    {
        let mut i = 0usize;
        while let Some((t, _)) = p.toks.get(i) {
            if matches!(t, Tok::Kw("type", _)) {
                if let (
                    Some(Tok::Ident(name)),
                    Some((Tok::Kw("extends", _), _)),
                    Some(Tok::Ident(parent)),
                ) = (
                    p.toks.get(i + 1).map(|x| &x.0),
                    p.toks.get(i + 2),
                    p.toks.get(i + 3).map(|x| &x.0),
                ) {
                    let kind = p.types.get(parent).copied().unwrap_or(KIND_HANDLE);
                    p.types.insert(name.clone(), kind);
                }
            }
            i += 1;
        }
    }

    // 主遍：单元项（globals/type/native/function）。
    loop {
        let line = p.line();
        match p.peek().cloned() {
            None => break,
            Some(Tok::Kw("globals", _)) => {
                p.pos += 1;
                loop {
                    let gline = p.line();
                    match p.peek().cloned() {
                        None => {
                            return Err(CompileError::Parse {
                                line: gline,
                                what: format!("{}: globals 块未终结", p.file),
                            })
                        }
                        Some(Tok::Kw("endglobals", _)) => {
                            p.pos += 1;
                            break;
                        }
                        Some(Tok::Kw("constant", _))
                            if !matches!(p.peek2(), Some(Tok::Kw("native", _))) =>
                        {
                            p.pos += 1;
                        }
                        Some(Tok::Kw(ty, _))
                            if matches!(
                                ty,
                                "integer" | "real" | "string" | "boolean" | "code" | "handle"
                            ) =>
                        {
                            // 基本型关键字类型声明（globals integer x = …）。
                            let tyname = p.type_name()?;
                            declare_global(&mut p, gline, &tyname)?;
                            continue;
                        }
                        Some(Tok::Kw("native", _)) => {
                            // `globals` 内 native 声明（语料无此形）——按界外记。
                            p.note_unsupported(
                                gline,
                                "globals 块内 native",
                                FN_PARAM,
                                "形位未取证".into(),
                            );
                            p.pos += 1;
                            p.skip_statement();
                            continue;
                        }
                        Some(Tok::Kw("constant", _)) => {
                            // `constant native`——globals 内罕见形，跳过声明。
                            p.pos += 2;
                            p.skip_statement();
                            continue;
                        }
                        Some(Tok::Ident(_)) => {
                            let tyname = p.type_name()?;
                            declare_global(&mut p, gline, &tyname)?;
                        }
                        other => {
                            return Err(CompileError::Parse {
                                line: gline,
                                what: format!("{}: globals 块内期望声明，见 {:?}", p.file, other),
                            })
                        }
                    }
                }
            }
            Some(Tok::Kw("type", _)) => {
                p.pos += 1;
                let name = p.ident()?;
                p.expect_kw("extends")?;
                let parent = p.type_name()?;
                let kind = p.types.get(&parent).copied().unwrap_or(KIND_HANDLE);
                p.types.insert(name.clone(), kind);
                let s1 = p.symref(&name);
                let s2 = p.symref(&parent);
                p.emit(OP_TYPE_NAME, 0, 0, 0, s1);
                p.emit(OP_TYPE_PARENT, 0, 0, 0, s2);
                p.type_decls += 1;
            }
            Some(Tok::Kw("constant", _)) if matches!(p.peek2(), Some(Tok::Kw("native", _))) => {
                p.pos += 1;
            }
            Some(Tok::Kw("native", _)) => {
                p.pos += 1;
                let name = p.ident()?;
                p.native_decls += 1;
                // `takes` 子句：nothing 直过；形参表→界外记录+消费到 returns 尾。
                if !p.eat_kw("takes") {
                    return Err(CompileError::Parse {
                        line,
                        what: format!("{}: native 声明缺 takes", p.file),
                    });
                }
                if !p.eat_kw("nothing") {
                    p.note_unsupported(
                        line,
                        "native 形参声明",
                        FN_PARAM,
                        format!("native {name} takes …"),
                    );
                    // 消费至 returns 后一 token（返回类型）。
                    while let Some(t) = p.peek() {
                        if matches!(t, Tok::Kw("returns", _)) {
                            p.pos += 1;
                            p.bump();
                            break;
                        }
                        p.pos += 1;
                    }
                } else if p.eat_kw("returns") {
                    p.bump();
                }
            }
            Some(Tok::Kw("function", _)) => {
                p.pos += 1;
                let name = p.ident()?;
                let fline = p.line();
                if !p.expect_kw("takes").is_ok() {
                    return Err(CompileError::Parse {
                        line: fline,
                        what: format!("{}: function 声明缺 takes", p.file),
                    });
                }
                if !p.eat_kw("nothing") {
                    // 形参函数：整函数界外（记录+消费到 endfunction）。
                    p.note_unsupported(
                        fline,
                        "函数形参",
                        FN_PARAM,
                        format!("function {name} takes …"),
                    );
                    loop {
                        let hit_end = matches!(p.peek(), Some(Tok::Kw("endfunction", _)));
                        if p.peek().is_some() {
                            p.pos += 1;
                        }
                        if hit_end {
                            break;
                        }
                        if p.peek().is_none() {
                            break;
                        }
                    }
                    continue;
                }
                p.expect_kw("returns")?;
                let returns_value = if p.eat_kw("nothing") {
                    false
                } else {
                    let tyname = p.type_name()?;
                    if !p.types.contains_key(&tyname) {
                        return Err(CompileError::Parse {
                            line: fline,
                            what: format!("{}: 未知返回类型 {tyname}", p.file),
                        });
                    }
                    true
                };
                let sym = p.symref(&name);
                let rollback = p.words.len();
                p.locals.clear();
                p.reset_frame();
                p.fn_doomed = false;
                let symref = sym;
                p.emit(OP_FUNCDEF, 0, 0, 0, symref);
                let body_ok = p.parse_body()? && !p.fn_doomed;
                if returns_value {
                    // 默认返回值（kind 0 值 0→槽 0——FUN_6f7e9740 尾）。
                    p.emit(OP_LITERAL, 0, 0, 0, 0);
                }
                p.emit(OP_RETURN, 0, 0, 0, 0);
                p.emit(OP_FUNCEND, 0, 0, 0, 0);
                if body_ok {
                    p.functions.push(CompiledFunc {
                        name,
                        line: fline,
                        symref,
                        returns_value,
                    });
                } else {
                    // 界外函数：回滚整函数（头+体），仅留结构化记录。
                    p.words.truncate(rollback);
                    p.note_unsupported(
                        fline,
                        "函数体含界外构造",
                        FN_FUNCTION,
                        format!("function {name}"),
                    );
                }
            }
            other => {
                return Err(CompileError::Parse {
                    line,
                    what: format!("{}: 单元顶层期望声明，见 {:?}", p.file, other),
                })
            }
        }
    }

    // 组装：<init>（若有已发射全局）在前（NodeFile 序），后接函数流+type 记录，
    // unit 尾 `0x01,0`（parse 环收尾恒发射对）。
    let mut words = Vec::new();
    let mut functions = std::mem::take(&mut p.functions);
    if p.init_globals > 0 {
        let init_sym = p.symref(INIT_FUNC_NAME);
        words.push((OP_FUNCDEF as u32) << 24);
        words.push(init_sym);
        words.extend(p.init_words.drain(..));
        words.push((OP_RETURN as u32) << 24);
        words.push(0);
        words.push((OP_FUNCEND as u32) << 24);
        words.push(0);
        functions.insert(
            0,
            CompiledFunc {
                name: INIT_FUNC_NAME.to_string(),
                line: 0,
                symref: init_sym,
                returns_value: false,
            },
        );
    }
    words.extend(p.words.drain(..));
    words.push((OP_END as u32) << 24);
    words.push(0);

    Ok(CompileOutput {
        words,
        symbol_names: std::mem::take(&mut p.symbol_names),
        functions,
        unsupported: std::mem::take(&mut p.unsupported),
        native_decls: p.native_decls,
        type_decls: p.type_decls,
    })
}
