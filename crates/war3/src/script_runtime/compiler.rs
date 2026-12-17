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
//! - 函数头 [`FN_STARTFUNC`]：`0x03,a=0`+symref；形参序（头后体前，
//!   [`FN_PARAM`]）：逐参 `0x08{a=型, b=栈距, imm=symref}`——b=该参之后
//!   形参数+2（首参 b=N+1/末参 b=2；增补L 收口 K⑤）；尾 [`FN_FUNCTION`]：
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
//! - **控制流（2026-11-14 增补K④ 逐段转录收口；raw
//!   `out-20261114073723-e0211k-c-codegen-xrj6.json` items 12/14/9/1/17）**：
//!   槽号=编译 ctx 计数器（`*param_1`）**单元级单调**（单 ctx 穿全 unit 代码
//!   生成；与形参记录共用 [`OP_MARK_SLOT`] 跳转槽表——K 摘要 §4 定谳）。
//!   - `if` [`FN_IF`]＝FUN_6f7e9920：〔cond@+0x20 求值→释 reg〕`s=ctr,ctr+=2`；
//!     `0x2a,a=condreg,imm=s`〔cond==0→else〕→ then 体 → `0x2b,imm=s+1` →
//!     `0x28,imm=s`〔else 位〕→ else 体 → `0x28,imm=s+1`〔end〕。then/else
//!     皆空也发跳转结构（守卫=两分支节点任一非零——语料形恒真）。
//!     `elseif`=else 位嵌套 [`NodeIf`]（ctor 6f7f3f20：+0x20 cond/+0x24
//!     then/+0x28 else 三参定谳）。
//!   - `loop` [`FN_LOOP`]＝FUN_6f7e9a50（**勘正 K 摘要「9bf0/91d0=loop」**：
//!   实为 NodeOr/NodeAnd——见下）：`s=ctr,ctr+=2`；**压 exit 槽 s+1**（
//!   FUN_6f7eb300=压栈体未读，三方算术互证=loop 压调用+尾 `param_1[4]-=1`
//!   弹深+exitwhen 读 `stack[depth-1]`）→ `0x28,imm=s`〔顶标〕→ 体 →
//!   `0x2b,imm=s`〔回跳〕→ `0x28,imm=s+1`〔出口〕→ 弹深。无限环+exitwhen
//!   唯一出口=JASS 语法形。
//!   - `exitwhen` [`FN_EXITWHEN`]＝FUN_6f7e9650：〔cond@+0x20 求值〕
//!     `0x29,a=condreg,imm=包围环 exit 槽`→释 reg。环外 exitwhen=引擎侧
//!     栈底读（UB 未取证）——产品面 [`CompileError::Parse`] 结构化拒绝。
//!   - `and`/`or` [`FN_AND`]/[`FN_OR`]＝FUN_6f7e91d0/9bf0（短路跳转形——
//!   非解释器 0x18/0x19 直臂）：〔左求值〕`s1=ctr++`；`0x2a|0x29,a=左reg,
//!   imm=s1`→释→〔右求值〕本节点 reg=右 reg；`s2=ctr++`；`0x2b,imm=s2`；
//!   `0x28,imm=s1`；`0x0c,a=reg,b=8,imm=0|1`〔false|true〕；`0x28,imm=s2`。
//!   左假/真时短路：右不求值，字面量直落结果 reg（ctor 6f7f3410/47f0：型=8）。
//!   优先级 or<and<一元（not/负）——`not a and b`=(not a) and b。
//!
//! **二元表达式（增补N K② 收口——[`FN_BINARY`]）**：比较/加减乘除模全
//! 支持（优先级 or<and<not<比较<加减<乘除模<一元负）；发射序=FUN_6f7e9300
//! （0x13 压左→右→0x14 弹新 reg→`{op,a=新,b=新,c=右}`），op=每类 vt+0x14
//! getter 常量（0x1a..0x1f 比较/0x20..0x24 算术——0x6f7eb0e0..1c0 恒返表）。
//!
//! **数组族（增补O 收口——FUN_6f7ea0e0/6f7e9e10 数组支+解释器 0x10/0x12
//! 臂+FUN_6f7ed050/6f7ec6e0 体）**：0x06 局部/0x07 全局数组声明（节点形
//! 与标量同——数组性=运行期惰性存储）；读=索引→`0x10{a,b=索引,c=型}`；
//! 写=索引压栈→值→`0x14` 弹新 reg→`0x12{a=索引, b=值}`。
//!
//! **明确不支持（结构化 [`CompileUnsupported`]，锚=证据位；界外函数整体不发射
//! ——回滚到函数头之前，与「不静默忽略」同源）**：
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

// Explicit paths support both normal module loading and callers using #[path].
#[path = "compiler/expr.rs"]
mod expr;
#[path = "compiler/lexer.rs"]
mod lexer;
#[path = "compiler/stmt.rs"]
mod stmt;

use expr::Place;
use lexer::{lex, Tok};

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
/// `loop` 发射体（FUN_6f7e9a50——**勘正 K 摘要行 83「loop=9bf0/91d0/9a50」**：
/// 9bf0=NodeOr、91d0=NodeAnd〔短路跳转形〕，loop 专指 9a50）。
pub const FN_LOOP: u32 = 0x6f7e_9a50;
/// `exitwhen` 发射体（FUN_6f7e9650——跳转目标=ctx 环栈 `[depth-1]`）。
pub const FN_EXITWHEN: u32 = 0x6f7e_9650;
/// `and` 短路发射体（FUN_6f7e91d0=NodeAnd vt+8；跳转形非 0x18 直臂）。
pub const FN_AND: u32 = 0x6f7e_91d0;
/// `or` 短路发射体（FUN_6f7e9bf0=NodeOr vt+8；跳转形非 0x19 直臂）。
pub const FN_OR: u32 = 0x6f7e_9bf0;
/// 环出口槽压栈体（FUN_6f7eb300——体未读；三方算术互证=压 s+1〔loop 调用+
/// 尾弹深+exitwhen 读 stack[depth-1]〕，产品=编译器内环栈）。
pub const FN_LOOP_PUSH: u32 = 0x6f7e_b300;
/// 数组局部声明 op（经 [`FN_LOCAL`] 局部发射体变量节点 vt+0x14 取——
/// K 摘要 §4「0x05|0x06」；**勘正 K 摘要「DECL_ARRAY=FUN_6f7e9cc0」标签**：
/// 9cc0 vtable 直证=NodeParam vt+8=形参 0x08 发射体〔见 [`FN_PARAM`]〕；
/// 数组声明无独立发射体常量）。
pub const OP_DECL_ARRAY_LOCAL: u8 = 0x06;
/// 形参声明发射体（FUN_6f7e9cc0=NodeParam vt+8——vtable 0x6fa63ca4+8 直读
/// 定谳，**勘正 K 摘要 9300 标签**：9300 系 14 个 vtable 槽共享体、owner
/// 未定沿留）：`{0x08, a=型(this+0x10), b=栈距((this+0x2c)−(this+0x28=−1)
/// +1), imm=symref}`——b=该形参之后的形参数+2（含返回地址槽的栈顶起算
/// 1 基距；运行期不变式由解释器 0x08 臂+实参压栈序钉定）。
pub const FN_PARAM: u32 = 0x6f7e_9cc0;
/// `function F` 代码引用发射体（FUN_6f7e9130：alloc reg→`0x0f{a=reg,
/// b=节点+0x10 字节（记录位——装载/解释侧不消费，产品=0）, imm=symref}`；
/// 解释器 0x0f 臂装 {型:3, 值=FuncAddr 进入字}——触发器动作/条件实参面）。
pub const FN_CODEREF: u32 = 0x6f7e_9130;
/// 二元运算共享发射体（FUN_6f7e9300=14 个二元类 NodeCompare×6/NodeAdd·
/// Sub·Mul·Div·Mod 的 vt+8——vtable 区 0x6fa63d20..0x6fa63fa0 直读定谳，
/// **K② 收口**：发射序=左 codegen→`0x13,a=左reg`〔压〕→释左→右 codegen→
/// alloc 新 reg→`0x14,a=新reg`〔弹=左值〕→`{op=vt+0x14(), a=新, b=新,
/// c=右reg}`→释右；op 常量=每类 getter（0x6f7eb0e0..0x6f7eb1c0 恒返
/// `mov al, imm8`：0x1a==/0x1b!=/0x1c<=/0x1d>=/0x1e</0x1f>/0x20+/0x21−/
/// 0x22*/0x23//0x24%；一元 getter 0x25/0x26、and/or 直臂 0x18/0x19 在表
/// 但其发射体用跳转形）。
pub const FN_BINARY: u32 = 0x6f7e_9300;

/// `NodeCast` 代码生成体（FUN_6f7e9510，E-0211 增补K `e0211k-c-codegen`）：
/// 子表达式求值后原位发射 `0x17{a=reg}`；解释器 `case 0x17`（`e0211j-e-interp`）
/// 调 `FUN_6f053b90`（截断式 `i32→f32`）并将槽型置为 `5 (KIND_REAL)`。
pub const FN_CAST: u32 = 0x6f7e_9510;
/// Set 赋值矩阵检查尾（FUN_6f7ebc30，E-0211 增补K⑥ `e0211k6-c-chain`）：
/// `case 5|10`（`real`／`real array`）当右值型为 `4 (integer)` 时插转换节点。
pub const FN_SET_CHECK: u32 = 0x6f7e_bc30;
/// 截断式 `i32→f32` 原语（FUN_6f053b90，E-0211 `e0211s-op17` / E-0250 / E-0328）。
pub const FN_INT_TO_F32: u32 = 0x6f05_3b90;

// ===== opcode（jass::stream 契约同值；本模块自持以便 #[path] 双编译） =====
const OP_END: u8 = 0x01;
const OP_FUNCDEF: u8 = 0x03;
const OP_DECL_LOCAL: u8 = 0x05;
const OP_DECL_GLOBAL: u8 = 0x07;
const OP_DECL_PARAM: u8 = 0x08;
const OP_CODE_REF: u8 = 0x0f;
const OP_DECL_ARRAY: u8 = 0x06;
const OP_ARRAY_READ: u8 = 0x10;
const OP_ARRAY_WRITE: u8 = 0x12;
const OP_POP_ARG: u8 = 0x14;
const OP_EQ: u8 = 0x1a;
const OP_NE: u8 = 0x1b;
const OP_LE: u8 = 0x1c;
const OP_GE: u8 = 0x1d;
const OP_LT: u8 = 0x1e;
const OP_GT: u8 = 0x1f;
const OP_ADD: u8 = 0x20;
const OP_SUB: u8 = 0x21;
const OP_MUL: u8 = 0x22;
const OP_DIV: u8 = 0x23;
const OP_MOD: u8 = 0x24;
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
/// 0x28 跳转槽标记（装载遍把记录后 pc 写入跳转表；解释器无臂=空穿）。
const OP_MARK_SLOT: u8 = 0x28;
/// 0x29 条件跳转：a 槽值非 0→跳 imm 槽号。
const OP_JNZ: u8 = 0x29;
/// 0x2a 条件跳转：a 槽值==0→跳 imm 槽号。
const OP_JZ: u8 = 0x2a;
/// 0x2b 无条件跳转（case 0x02 同臂）。
const OP_JMP: u8 = 0x2b;

// ===== 槽型码（jass::stream::slot_kind 同值） =====
/// null 基型 id=2（E-0211 增补K⑥ §2 型 id 域全谱：2=null 待重铸哨兵、
/// 7=handle 族基 id——`KIND_HANDLE=2` 命名勘误候选归 E-0211 归属窗，本窗
/// 不动既有常量名，仅以 KIND_NULL 承载 null 发射域）。
pub const KIND_NULL: u8 = 2;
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

// ===== 发射基础设施 =====

struct Parser<'a> {
    toks: Vec<(Tok, usize)>,
    real_params: std::collections::HashMap<String, Vec<bool>>,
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
    /// 跳转槽计数器（编译 ctx `*param_1`——**单元级单调**：单 ctx 穿全 unit
    /// 代码生成〔FUN_6f7e85f0→根 vt+8→全部子节点〕；与形参记录共用 0x28
    /// 槽表。寄存器游标按函数重置是无重置指令下的保守假设，槽计数器连该
    /// 假设都无必要——装载遍跳转表全流共享，全局唯一即安全）。
    jump_slots: u32,
    /// 环出口槽栈（引擎 ctx+0x1c 数组+ctx+0x10 深度；FUN_6f7eb300 压
    /// 〔体未读、三方算术互证〕/loop 尾 `param_1[4]-=1` 弹/exitwhen 读
    /// `stack[depth-1]`——编译期绑定内层环）。
    loop_exits: Vec<u32>,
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
        let mut real_params = std::collections::HashMap::new();
        for (i, head) in toks.windows(3).enumerate() {
            let [(Tok::Kw("function" | "native", _), _), (Tok::Ident(name), _), (Tok::Kw("takes", _), _)] =
                head
            else {
                continue;
            };
            let mut params = Vec::new();
            let mut pos = i + 3;
            while let Some([(ty, _), (Tok::Ident(_), _), (tail, _)]) = toks.get(pos..pos + 3) {
                params.push(matches!(ty, Tok::Kw("real", _)));
                if !matches!(tail, Tok::Op1(',')) {
                    if matches!(tail, Tok::Kw("returns", _)) && params.contains(&true) {
                        real_params.insert(name.clone(), params);
                    }
                    break;
                }
                pos += 3;
            }
        }
        let mut types = std::collections::HashMap::new();
        types.insert("integer".to_string(), KIND_INTEGER);
        types.insert("real".to_string(), KIND_REAL);
        types.insert("string".to_string(), KIND_STRING);
        types.insert("boolean".to_string(), KIND_BOOLEAN);
        types.insert("code".to_string(), KIND_CODE);
        types.insert("handle".to_string(), KIND_HANDLE);
        Parser {
            toks,
            real_params,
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
            jump_slots: 0,
            loop_exits: Vec::new(),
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
        let mut scanned = 0u32;
        while self.reg_used[next as usize] {
            next = next.wrapping_add(1);
            scanned += 1;
            if scanned >= 256 {
                // 256 位图全占：引擎侧耗尽面未取证（真实语料单函数活临时数远
                // 低于 256；DotA v6.83d 挂死=数组写弹回寄存器泄漏，已修）。不
                // 空转——按界外构造结构化拒绝（所在函数回滚，不静默补默认）。
                self.note_unsupported(
                    self.line(),
                    "寄存器位图耗尽",
                    FN_INT,
                    format!("reg={r}（FUN_6f7e99f0 形 256 位全占；引擎耗尽面未取证）"),
                );
                break;
            }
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
}

/// 全局声明（类型位已消费）：0x07 声明+可选 <init> 初值（FUN_6f7e9560 序）。
fn declare_global(p: &mut Parser<'_>, gline: usize, tyname: &str) -> Result<(), CompileError> {
    let is_array = matches!(p.peek(), Some(Tok::Kw("array", _)));
    if is_array {
        p.pos += 1;
    }
    let name = p.ident()?;
    if is_array {
        // `T array n`（增补O：op 固定 0x07——NodeGlobal「op 固定 0x07」，
        // 标量/数组同形；数组性=运行期惰性存储）。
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
        match p.parse_rhs_expr(Some(kind))? {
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
            // `constant function`：修饰符前缀，与上支 `constant native` 同形跳过
            // ——恒常性=编译期纯度检查，函数发射体与普通定义同形。引擎侧 LR
            // 规则锚未单独取（产品面语法）；语料锚=DotA v6.83d
            // `scripts\war3map.j` 80 处（首见第 29645 行，此前顶层落 `other`
            // =确定性 Parse 拒）。
            Some(Tok::Kw("constant", _)) if matches!(p.peek2(), Some(Tok::Kw("function", _))) => {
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
                // 形参表（FUN_6f7e9cc0 发射体——增补L 收口 K⑤）：先收集，
                // 头 0x03 后逐参 `0x08{a=型, b=栈距, imm=symref}`。
                let mut params: Vec<(u8, String)> = Vec::new();
                if !p.eat_kw("nothing") {
                    loop {
                        let tyname = p.type_name()?;
                        let pname = p.ident()?;
                        let Some(kind) = p.types.get(&tyname).copied() else {
                            return Err(CompileError::Parse {
                                line: fline,
                                what: format!("{}: 未知形参类型 {tyname}", p.file),
                            });
                        };
                        params.push((kind, pname));
                        if !p.eat_op1(',') {
                            break;
                        }
                    }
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
                // 形参声明序（NodeStartFunc：0x03 头后 +0x28 形参记录子，后体）。
                // b=该参之后的形参数+2（FUN_6f7e9cc0：首参 b=N+1、末参 b=2
                // ——含返回地址槽的栈顶 1 基距）；形参名入局部表供体读。
                let total = params.len();
                for (idx, (kind, pname)) in params.iter().enumerate() {
                    let b = (total - idx + 1) as u8;
                    let sym = p.symref(pname);
                    p.emit(OP_DECL_PARAM, *kind, b, 0, sym);
                    p.locals.insert(pname.clone(), *kind);
                }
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
