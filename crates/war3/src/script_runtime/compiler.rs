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
            b'\'' => {
                // 字符字面量（FUN_6f7fb5c0 体级转录）：`'X'`=符号扩展单字符；
                // `'ABCD'`=四字符打包〔首字符最高位字节；(int)(char) 符号
                // 扩展+i32 回绕累加〕；`'\…'` 转义〔串集+`\u`/`\U` 四位
                // 十六进制（A−F/a−f/0−9 三带解码）〕→ token 0x108（整型）。
                i += 1;
                if i >= b.len() {
                    return Err(CompileError::Lex {
                        line,
                        what: format!("{file}: 字符字面量未终结"),
                    });
                }
                if b[i] == b'\\' {
                    i += 1;
                    let Some(&e) = b.get(i) else {
                        return Err(CompileError::Lex {
                            line,
                            what: format!("{file}: 字符转义截断"),
                        });
                    };
                    if e == b'u' || e == b'U' {
                        // \u 四位十六进制（+3..+6 位；三带解码×16 累加）。
                        let mut v: i32 = 0;
                        for k in 1..=4 {
                            let Some(&h) = b.get(i + k) else {
                                return Err(CompileError::Lex {
                                    line,
                                    what: format!("{file}: \\u 转义位数不足"),
                                });
                            };
                            let d = match h {
                                b'A'..=b'F' => (h as i32) - 0x57,
                                b'a'..=b'f' => (h as i32) - 0x37,
                                b'0'..=b'9' => (h as i32) - 0x30,
                                _ => {
                                    return Err(CompileError::Lex {
                                        line,
                                        what: format!("{file}: \\u 非十六进制位"),
                                    })
                                }
                            };
                            v = v.wrapping_mul(0x10).wrapping_add(d);
                        }
                        i += 5;
                        out.push((Tok::Int(v), line));
                        continue;
                    }
                    let v = match e {
                        b'"' => 0x22,
                        b'\'' => 0x27,
                        b'\\' => 0x5c,
                        b'b' => 8,
                        b'f' => 0xc,
                        b'n' => 10,
                        b'r' => 0xd,
                        b't' => 9,
                        _ => 0,
                    };
                    // 收尾：消费闭合 `'`（转义单字符形）。
                    if b.get(i) == Some(&b'\'') {
                        i += 1;
                    }
                    out.push((Tok::Int(v), line));
                    continue;
                }
                let c1 = (b[i] as i8) as i32;
                if b.get(i + 1) == Some(&b'\'') {
                    i += 2;
                    out.push((Tok::Int(c1), line));
                    continue;
                }
                let mut v = c1;
                for k in 2..=4 {
                    let Some(&c) = b.get(i + k - 1) else {
                        return Err(CompileError::Lex {
                            line,
                            what: format!("{file}: 四字符字面量未终结"),
                        });
                    };
                    v = v.wrapping_mul(0x100).wrapping_add((c as i8) as i32);
                }
                i += 4;
                // 收尾：消费闭合 `'`。
                if b.get(i) == Some(&b'\'') {
                    i += 1;
                }
                out.push((Tok::Int(v), line));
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

/// `FUN_6f053b90`＝截断式 `i32→f32` 位型转换（E-0211 `e0211s-op17` / E-0250
/// `softfloat::int_to_f32` / E-0328 `M-I2R` 同源转录；本模块为 `#[path]` 零
/// crate 依赖双编译，故自持同形实现）。向零截断、无 IEEE 偶舍入：
/// `0→0x0000_0000`；非零取 `|v|` 前导零 `nlz`、按 `nlz−8` 移位、`& 0x7fffff`
/// 截断、指数 `(0x9e−nlz)<<23 | sign`。
fn int_to_f32_bits(v: i32) -> u32 {
    if v == 0 {
        return 0;
    }
    let sign = (v as u32) & 0x8000_0000;
    let abs = v.wrapping_abs() as u32;
    let nlz = abs.leading_zeros() as i32;
    let shifted = if nlz < 8 {
        abs >> (8 - nlz)
    } else {
        abs << (nlz - 8)
    };
    let exp = (0x9e - nlz) as u32;
    (exp << 23) | (shifted & 0x007f_ffff) | sign
}

// ===== 发射基础设施 =====

/// 表达式求值结果落点：调用表达式=槽 0（NodeCall 不分配寄存器——0x15/0x16
/// 返回值→槽 0 与父节点 a=0 写链闭合），其余=分配的寄存器。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Reg(u8),
    Slot0,
}

/// 二元发射的右操作数层级（[`Parser::emit_binary`] 内部派发）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BinLevel {
    Add,
    Mul,
    Primary,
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
    /// 递归识别仅由整数字面量、一元 `-` 与纯括号分组构成的原子表达式；
    /// 仅匹配 `Tok::Int`，不触碰 `Tok::Real` / `null` / 标识符 / 调用。
    /// 负号按引擎 `NodeUMinus`（`0x25` 整型 `wrapping_neg`）先于 `FUN_6f053b90`
    /// 求值：故 `-0` 得 `0`（`+0.0f`）、`i32::MIN` 保持 `-2^31`。
    fn match_int_literal_atom(&self, pos: usize) -> Option<(i32, usize)> {
        match self.toks.get(pos).map(|t| &t.0)? {
            Tok::Int(v) => Some((*v, pos + 1)),
            Tok::Op1('-') => {
                let (v, next) = self.match_int_literal_atom(pos + 1)?;
                Some((v.wrapping_neg(), next))
            }
            Tok::Op1('(') => {
                let (v, next) = self.match_int_literal_atom(pos + 1)?;
                if matches!(self.toks.get(next).map(|t| &t.0), Some(Tok::Op1(')'))) {
                    Some((v, next + 1))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// 若 `self.pos` 处恰好为完整整数字面量表达式（其后不接二元运算符），返回
    /// `(整数值, 结束位置)`；否则返回 `None` 以原样走通用表达式解析（保护 `1 + 2`
    /// 等二元表达式左操作数不被单独改型）。
    fn try_match_int_literal_expr(&self) -> Option<(i32, usize)> {
        let (v, next) = self.match_int_literal_atom(self.pos)?;
        let continues = matches!(
            self.toks.get(next).map(|t| &t.0),
            Some(Tok::Kw("and" | "or", _))
                | Some(Tok::Op2(_))
                | Some(Tok::Op1(
                    '+' | '-' | '*' | '/' | '%' | '<' | '>' | '=' | '!' | '&' | '|'
                ))
        );
        if continues {
            None
        } else {
            Some((v, next))
        }
    }

    /// 赋值／初值右值求值（E-0211 增补K⑥ `FUN_6f7ebc30` `case 5|10`：`real` 与
    /// `real array` 接受 `integer` 并插入转换；原版经 `NodeCast` `FUN_6f7e9510`
    /// 发射 `0x17`→`FUN_6f053b90`，因共享 `stream_vm.rs` 尚未实现 `0x17`，本侧对
    /// 整数字面量在编译期按 `FUN_6f053b90` 逐位折叠为 `OP_LITERAL KIND_REAL`，
    /// 与原版运行期槽态 `{kind: 5, value: int_to_f32_bits(v)}` 等价且零改 VM）。
    fn parse_rhs_expr(
        &mut self,
        target_kind: Option<u8>,
    ) -> Result<Result<Place, ()>, CompileError> {
        if target_kind == Some(KIND_REAL) {
            if let Some((v, next_pos)) = self.try_match_int_literal_expr() {
                self.pos = next_pos;
                let r = self.alloc();
                self.emit(OP_LITERAL, r, KIND_REAL, 0, int_to_f32_bits(v));
                return Ok(Ok(Place::Reg(r)));
            }
        }
        self.parse_expr()
    }

    /// 表达式入口＝or 级（优先级 or < and < 一元〔not/负〕；比较/算术二元
    /// =K② 界外——语句位由 [`Self::consume_binary_tail`] 消费并记录）。
    /// Ok(Err(()))=界外表达式（调用方记录）；Err(CompileError)=确定性语法错。
    fn parse_expr(&mut self) -> Result<Result<Place, ()>, CompileError> {
        let mut acc = self.parse_and()?;
        while matches!(self.peek(), Some(Tok::Kw("or", _))) {
            self.pos += 1;
            acc = self.emit_shortcircuit(acc, false)?;
        }
        Ok(acc)
    }

    /// and 级（`a and b and c` 左结合——LR 左assoc 树形同构）。
    fn parse_and(&mut self) -> Result<Result<Place, ()>, CompileError> {
        let mut acc = self.parse_not()?;
        while matches!(self.peek(), Some(Tok::Kw("and", _))) {
            self.pos += 1;
            acc = self.emit_shortcircuit(acc, true)?;
        }
        Ok(acc)
    }

    /// 短路 and/or 发射（FUN_6f7e91d0〔and〕/FUN_6f7e9bf0〔or〕转录）。
    /// 调用点=已消费 `and`/`or`、左操作数已求值。发射序：
    /// 〔左已在调用方求值〕`s1=ctr++`；`0x2a|0x29,a=左reg,imm=s1`→释左→
    /// 〔右求值〕本节点 reg=右 reg；`s2=ctr++`；`0x2b,imm=s2`；`0x28,imm=s1`；
    /// `0x0c,a=reg,b=8,imm=0|1`；`0x28,imm=s2`。左假/真短路：右不求值、
    /// 字面量直落结果 reg。任一侧界外→Err（语句位统一记录；发射体回滚随
    /// 函数 doom）。
    fn emit_shortcircuit(
        &mut self,
        acc: Result<Place, ()>,
        is_and: bool,
    ) -> Result<Result<Place, ()>, CompileError> {
        let left_a = match acc {
            Ok(Place::Reg(r)) => Some(r),
            Ok(Place::Slot0) => Some(0),
            Err(()) => None,
        };
        // s1 分配在左求值后、跳转前（引擎序）。
        let s1 = self.jump_slots;
        self.jump_slots += 1;
        if let Some(a) = left_a {
            self.emit(if is_and { OP_JZ } else { OP_JNZ }, a, 0, 0, s1);
            if a != 0 {
                self.free(a);
            }
        }
        let right = self.parse_not()?;
        Ok(match (acc, right) {
            (Ok(_), Ok(rp)) => {
                // 本节点 reg=右 reg（引擎 `this->+0x1c = child24->+0x1c`）。
                let ra = match rp {
                    Place::Reg(r) => r,
                    Place::Slot0 => 0,
                };
                // s2 分配在右求值后（引擎序）。
                let s2 = self.jump_slots;
                self.jump_slots += 1;
                self.emit(OP_JMP, 0, 0, 0, s2);
                self.emit(OP_MARK_SLOT, 0, 0, 0, s1);
                // 短路侧字面量：and→false(0)/or→true(1)，型 8 落结果 reg。
                self.emit(OP_LITERAL, ra, KIND_BOOLEAN, 0, u32::from(!is_and));
                self.emit(OP_MARK_SLOT, 0, 0, 0, s2);
                Ok(rp)
            }
            _ => Err(()),
        })
    }

    /// not 级（优先级 or<and<**not**<比较<加减<乘除模<一元负——`not a == b`
    /// =not(a==b)；JASS 语法形）。发射=0x26 原位（a080 样板+getter 0x26）。
    fn parse_not(&mut self) -> Result<Result<Place, ()>, CompileError> {
        if matches!(self.peek(), Some(Tok::Kw("not", _))) {
            self.pos += 1;
            let place = self.parse_not()?;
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
        } else {
            self.parse_cmp()
        }
    }

    /// 比较级（==/!=/<=/>=/</>——全左结合；op 码=getter 常量表）。
    fn parse_cmp(&mut self) -> Result<Result<Place, ()>, CompileError> {
        let mut acc = self.parse_add()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Op2("==")) => OP_EQ,
                Some(Tok::Op2("!=")) => OP_NE,
                Some(Tok::Op2("<=")) => OP_LE,
                Some(Tok::Op2(">=")) => OP_GE,
                Some(Tok::Op1('<')) => OP_LT,
                Some(Tok::Op1('>')) => OP_GT,
                _ => break,
            };
            self.pos += 1;
            acc = self.emit_binary(acc, op, BinLevel::Add)?;
        }
        Ok(acc)
    }

    /// 加减级。
    fn parse_add(&mut self) -> Result<Result<Place, ()>, CompileError> {
        let mut acc = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Op1('+')) => OP_ADD,
                Some(Tok::Op1('-')) => OP_SUB,
                _ => break,
            };
            self.pos += 1;
            acc = self.emit_binary(acc, op, BinLevel::Mul)?;
        }
        Ok(acc)
    }

    /// 乘除模级。
    fn parse_mul(&mut self) -> Result<Result<Place, ()>, CompileError> {
        let mut acc = self.parse_primary()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Op1('*')) => OP_MUL,
                Some(Tok::Op1('/')) => OP_DIV,
                Some(Tok::Op1('%')) => OP_MOD,
                _ => break,
            };
            self.pos += 1;
            acc = self.emit_binary(acc, op, BinLevel::Primary)?;
        }
        Ok(acc)
    }

    /// 二元发射（FUN_6f7e9300 转录）。调用点=已消费运算符、左已求值。
    /// 发射序：`0x13,a=左reg`〔压〕→释左→〔右求值〕alloc 新 reg→
    /// `0x14,a=新reg`〔弹=左值〕→`{op, a=新, b=新, c=右reg}`→释右；
    /// 结果 reg=新 reg（父消费方释放）。任一侧界外→Err（0x13/0x14/发射
    /// 全跳过——函数 doom 回滚收口）。
    fn emit_binary(
        &mut self,
        left: Result<Place, ()>,
        op: u8,
        level: BinLevel,
    ) -> Result<Result<Place, ()>, CompileError> {
        let left_a = match left {
            Ok(Place::Reg(r)) => Some(r),
            Ok(Place::Slot0) => Some(0),
            Err(()) => None,
        };
        if let Some(a) = left_a {
            self.emit(OP_PUSH_ARG, a, 0, 0, 0);
            if a != 0 {
                self.free(a);
            }
        }
        let right = match level {
            BinLevel::Add => self.parse_add()?,
            BinLevel::Mul => self.parse_mul()?,
            BinLevel::Primary => self.parse_primary()?,
        };
        Ok(match (left, right) {
            (Ok(_), Ok(rp)) => {
                let new = self.alloc();
                self.emit(OP_POP_ARG, new, 0, 0, 0);
                let ra = match rp {
                    Place::Reg(r) => r,
                    Place::Slot0 => 0,
                };
                self.emit(op, new, new, ra, 0);
                if ra != 0 {
                    self.free(ra);
                }
                Ok(Place::Reg(new))
            }
            _ => Err(()),
        })
    }

    /// 一元/主表达式级（字面量/标识符/调用/一元负/`function` 引用）。
    fn parse_primary(&mut self) -> Result<Result<Place, ()>, CompileError> {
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
                // null 基型 id=2（E-0211 增补K⑥ §2/§5①：NodeNull 构造器基值
                // +0x10=2，发射器 FUN_6f7e9b80=0x0c,b=*(byte*)(+0x10)——引擎
                // 唯一「读节点型」发射体）。旧 b=0 → 槽型 0 → 0x13 压栈门
                // FUN_6f7f30c0 committed==0→码 6（Booty Bay main
                // ForceEnumPlayers(null) 实参停点根因）。有意偏差登记（K⑥ §7⑦）：
                // 引擎编译期在 call 语境注入形参 id（7/3/…），本侧恒发 2——
                // 门（2≠0 过）/编组（'H' 值 0 透传/'C' 不配对传 0）/0x1a 比较
                // 值等/0x11 重铸四消费路径逐条等价，非逐字节对等。
                self.emit(OP_LITERAL, r, KIND_NULL, 0, 0);
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Op1('-')) => {
                self.pos += 1;
                let place = self.parse_primary()?;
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
            Some(Tok::Kw("function", _)) => {
                // `function F` 代码引用表达式（增补M：发射体 FUN_6f7e9130
                // 转录——alloc reg；`0x0f{a=reg, b=节点+0x10 字节, imm=symref}`；
                // b=记录位〔装载遍/解释器 0x0f 臂均不消费——产品=0〕；
                // 解释器臂装 slot[a]={型:3, 值:FuncAddr 进入字}）。
                self.pos += 1;
                let name = self.ident()?;
                let sym = self.symref(&name);
                let r = self.alloc();
                self.emit(OP_CODE_REF, r, 0, 0, sym);
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Op1('(')) => {
                // 括号分组（LR 文法层——42 构造器表无括号节点=纯分组，
                // 内表达式按其节点序发射，引擎语义下 `(e)` ≡ `e`）。内表达式
                // 界外或括号内二元尾→平衡消费到 `)` 后界外返回。
                self.pos += 1;
                let inner = self.parse_expr()?;
                match inner {
                    Ok(place) if self.eat_op1(')') => Ok(Ok(place)),
                    _ => {
                        self.consume_to_close_paren();
                        Ok(Err(()))
                    }
                }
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
                    // 数组元素读（增补O——FUN_6f7ea0e0 数组支转录：索引子
                    // codegen→alloc 目的 reg→`0x10{a=目的, b=索引reg,
                    // c=声明型}, imm=symref`）。
                    self.pos += 1;
                    let idx = self.parse_expr()?;
                    if !self.eat_op1(']') {
                        self.note_unsupported(
                            line,
                            "数组元素读下标",
                            FN_VAR,
                            format!("`{name}[…]`"),
                        );
                        return Ok(Err(()));
                    }
                    let kind = self
                        .locals
                        .get(&name)
                        .copied()
                        .or_else(|| self.globals.get(&name).map(|(k, _)| *k))
                        .unwrap_or(0);
                    let sym = self.symref(&name);
                    match idx {
                        Ok(Place::Reg(ir)) => {
                            let dst = self.alloc();
                            self.emit(OP_ARRAY_READ, dst, ir, kind, sym);
                            if ir != 0 {
                                self.free(ir);
                            }
                            Ok(Ok(Place::Reg(dst)))
                        }
                        Ok(Place::Slot0) => {
                            let dst = self.alloc();
                            self.emit(OP_ARRAY_READ, dst, 0, kind, sym);
                            Ok(Ok(Place::Reg(dst)))
                        }
                        Err(()) => {
                            self.note_unsupported(
                                line,
                                "数组元素读下标",
                                FN_VAR,
                                format!("`{name}[…]`"),
                            );
                            Ok(Err(()))
                        }
                    }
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
                // 界外表达式形态（二元运算头等）：消费本 token；交调用方记录。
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

    /// 括号内界外残余消费：平衡到本层 `)`（含之）；EOF 容忍（调用方已
    /// 界外返回，语句级消费继续）。
    fn consume_to_close_paren(&mut self) {
        let mut depth = 0i32;
        while let Some(t) = self.peek() {
            match t {
                Tok::Op1('(') => depth += 1,
                Tok::Op1(')') => {
                    if depth == 0 {
                        self.pos += 1;
                        return;
                    }
                    depth -= 1;
                }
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

    /// 语句头/域尾止（函数体内跳过界外语句）。**遇关键字即停**——结构字
    /// （array/boolean/then/else 等）同为下一构造的起点，停集不全会把
    /// globals 尾段整吞（`trigger array X` 实测坑）；**表达式内运算关键字
    /// 例外**（true/false/null 值字面——`set a[i] = true` 尾部实测；and/or/
    /// not——`return f(…) == … and …` 比较尾消费实测：停在那里会留悬垂
    /// token，语句位再遇=确定性语法错假阳；五者均不能起语句，消费安全）。
    fn skip_statement(&mut self) {
        while let Some(t) = self.peek() {
            if matches!(
                t,
                Tok::Kw(k, _)
                    if !matches!(
                        *k,
                        "true" | "false" | "null" | "and" | "or" | "not"
                    )
            ) {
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
        let ok = self.parse_stmts(&["endfunction"])?;
        self.expect_kw("endfunction")?;
        Ok(ok)
    }

    /// 语句块到 `stops` 任一关键字（**不消费**——调用方按形态分派）。
    /// 返回块是否全子集（false=有界外）。
    fn parse_stmts(&mut self, stops: &[&str]) -> Result<bool, CompileError> {
        let mut supported = true;
        loop {
            let line = self.line();
            match self.peek().cloned() {
                None => {
                    return Err(CompileError::Parse {
                        line,
                        what: format!("{}: 语句块未终结（期望 {stops:?}）", self.file),
                    })
                }
                Some(Tok::Kw(k, _)) if stops.contains(&k) => return Ok(supported),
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
                        // `local T array n`（增补O：0x06 声明——NodeLocal 变量
                        // 节点 vt+0x14 取 op 0x06；数组性=运行期惰性存储，
                        // 节点形与标量同〔解释器 case 6/7 同臂〕）。
                        let Some(kind) = self.types.get(&tyname).copied() else {
                            return Err(CompileError::Parse {
                                line,
                                what: format!("{}: 未知局部类型 {tyname}", self.file),
                            });
                        };
                        let sym = self.symref(&name);
                        self.emit(OP_DECL_ARRAY, kind, 0, 0, sym);
                        self.locals.insert(name.clone(), kind);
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
                        // 初值 null 矩阵门（同 set 位——K⑥ §5②：local 声明
                        // 初值走同一 Set 检查面；integer/real/boolean←null=
                        // 引擎编译错 0x28）。
                        let rhs_null_lit = matches!(self.peek(), Some(Tok::Kw("null", _)));
                        let rhs_pos = self.pos;
                        let ok;
                        match self.parse_rhs_expr(Some(kind))? {
                            Ok(Place::Reg(r)) => {
                                if rhs_null_lit
                                    && self.pos == rhs_pos + 1
                                    && matches!(kind, KIND_INTEGER | KIND_REAL | KIND_BOOLEAN)
                                {
                                    return Err(CompileError::Parse {
                                        line,
                                        what: format!(
                                            "{}: local {tyname} {name} = null：Set 矩阵拒绝（声明型 {kind} 无 null 兼容——引擎编译错 0x28，E-0211 增补K⑥ §5②/FUN_6f7ebc30）",
                                            self.file
                                        ),
                                    });
                                }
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
                        // 数组元素赋值（增补O——FUN_6f7e9e10 数组支转录：
                        // 索引 codegen→`0x13,压`→释→值 codegen→alloc 新 reg
                        // →`0x14,弹=索引`→`0x12{a=新, b=值reg}, imm=symref`
                        // →释值）。
                        self.pos += 1;
                        let idx = self.parse_expr()?;
                        if !self.eat_op1(']') {
                            self.note_unsupported(
                                line,
                                "数组元素赋值下标",
                                FN_SET,
                                format!("`set {name}[…]`"),
                            );
                            self.skip_statement();
                            supported = false;
                            continue;
                        }
                        let idx_a = match idx {
                            Ok(Place::Reg(r)) => Some(r),
                            Ok(Place::Slot0) => Some(0),
                            Err(()) => None,
                        };
                        if let Some(ir) = idx_a {
                            self.emit(OP_PUSH_ARG, ir, 0, 0, 0);
                            if ir != 0 {
                                self.free(ir);
                            }
                        }
                        if !self.eat_op1('=') {
                            return Err(CompileError::Parse {
                                line,
                                what: format!(
                                    "{}: 数组赋值缺 `=`，见 {:?}",
                                    self.file,
                                    self.peek()
                                ),
                            });
                        }
                        let decl_kind = self
                            .locals
                            .get(&name)
                            .copied()
                            .or_else(|| self.globals.get(&name).map(|(k, _)| *k));
                        let ok;
                        match self.parse_rhs_expr(decl_kind)? {
                            Ok(Place::Reg(vr)) => {
                                let new = self.alloc();
                                self.emit(OP_POP_ARG, new, 0, 0, 0);
                                let sym = self.symref(&name);
                                self.emit(OP_ARRAY_WRITE, new, vr, 0, sym);
                                if vr != 0 {
                                    self.free(vr);
                                }
                                ok = !self.consume_binary_tail(true);
                            }
                            Ok(Place::Slot0) => {
                                let new = self.alloc();
                                self.emit(OP_POP_ARG, new, 0, 0, 0);
                                let sym = self.symref(&name);
                                self.emit(OP_ARRAY_WRITE, new, 0, 0, sym);
                                ok = !self.consume_binary_tail(true);
                            }
                            Err(()) => {
                                self.skip_statement();
                                ok = false;
                            }
                        }
                        if idx_a.is_none() || !ok {
                            self.note_unsupported(
                                line,
                                "数组元素赋值",
                                FN_SET,
                                format!("`set {name}[…]`"),
                            );
                            supported = false;
                        }
                        continue;
                    }
                    self.expect_op1('=')?;
                    // Set 矩阵门（E-0211 增补K⑥ §5②/u4 采 (a)=引擎同形）：
                    // RHS=孤 null 字面量 ∧ 声明型∈{integer(4)/real(5)/
                    // boolean(8)}→Set 检查体 FUN_6f7ebc30 矩阵拒绝（integer←
                    // 仅 4/real←{4,5}/boolean←仅 8——null 基型 2 非法=编译错
                    // 0x28〔体行为；表文案张力 K⑥ §7① 已登记归 E-0211 归属
                    // 窗〕）。code(3)/string(6)/handle 族（本侧=2，派生链经
                    // type 声明同值）←2 合法放行（§5② 合法集）。
                    let rhs_null_lit = matches!(self.peek(), Some(Tok::Kw("null", _)));
                    let rhs_pos = self.pos;
                    let decl_kind = self
                        .locals
                        .get(&name)
                        .copied()
                        .or_else(|| self.globals.get(&name).map(|(k, _)| *k));
                    let ok;
                    match self.parse_rhs_expr(decl_kind)? {
                        Ok(Place::Reg(r)) => {
                            if rhs_null_lit
                                && self.pos == rhs_pos + 1
                                && matches!(
                                    decl_kind,
                                    Some(KIND_INTEGER) | Some(KIND_REAL) | Some(KIND_BOOLEAN)
                                )
                            {
                                return Err(CompileError::Parse {
                                    line,
                                    what: format!(
                                        "{}: set {name} = null：Set 矩阵拒绝（声明型 {} 无 null 兼容——引擎编译错 0x28，E-0211 增补K⑥ §5②/FUN_6f7ebc30）",
                                        self.file,
                                        decl_kind.unwrap_or(0)
                                    ),
                                });
                            }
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
                    // 裸 return 判定=下一 token 非表达式头（嵌套块尾
                    // else/elseif/endif/endloop 均为裸——NodeReturn 旗标 1/2
                    // 的 parse 期区分）。
                    let expr_starter = matches!(
                        self.peek(),
                        Some(Tok::Ident(_))
                            | Some(Tok::Int(_))
                            | Some(Tok::Real(_))
                            | Some(Tok::Str(_))
                            | Some(Tok::Op1('-'))
                            | Some(Tok::Op1('('))
                            | Some(Tok::Kw("true", _))
                            | Some(Tok::Kw("false", _))
                            | Some(Tok::Kw("null", _))
                            | Some(Tok::Kw("not", _))
                            | Some(Tok::Kw("function", _))
                    );
                    if !expr_starter {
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
                    supported &= self.parse_if(line)?;
                }
                Some(Tok::Kw("loop", _)) => {
                    self.pos += 1;
                    // FUN_6f7e9a50：s=ctr,ctr+=2；压 exit 槽 s+1（FUN_6f7eb300）
                    // →顶标 `0x28,s`→体→回跳 `0x2b,s`→出口标 `0x28,s+1`→弹深。
                    let s = self.jump_slots;
                    self.jump_slots += 2;
                    self.loop_exits.push(s + 1);
                    self.emit(OP_MARK_SLOT, 0, 0, 0, s);
                    let ok = self.parse_stmts(&["endloop"])?;
                    self.expect_kw("endloop")?;
                    self.emit(OP_JMP, 0, 0, 0, s);
                    self.emit(OP_MARK_SLOT, 0, 0, 0, s + 1);
                    self.loop_exits.pop();
                    supported &= ok;
                }
                Some(Tok::Kw("exitwhen", _)) => {
                    self.pos += 1;
                    let cond = self.parse_expr()?;
                    let bin_tail = self.consume_binary_tail(true);
                    // FUN_6f7e9650：目标=环栈 `[depth-1]`（编译期绑定内层环；
                    // 栈底读取=引擎 UB 未取证——产品面结构化拒绝）。
                    let Some(&exit_slot) = self.loop_exits.last() else {
                        return Err(CompileError::Parse {
                            line,
                            what: format!(
                                "{}: exitwhen 无包围 loop（引擎侧环栈底读取未取证）",
                                self.file
                            ),
                        });
                    };
                    match cond {
                        Ok(Place::Reg(r)) => {
                            self.emit(OP_JNZ, r, 0, 0, exit_slot);
                            if r != 0 {
                                self.free(r);
                            }
                        }
                        Ok(Place::Slot0) => {
                            self.emit(OP_JNZ, 0, 0, 0, exit_slot);
                        }
                        Err(()) => supported = false,
                    }
                    if bin_tail {
                        self.note_unsupported(
                            line,
                            "exitwhen 条件表达式",
                            FN_EXITWHEN,
                            "二元运算界外（K② 发射桩未定位）".into(),
                        );
                        supported = false;
                    }
                }
                Some(Tok::Kw(k, _)) => {
                    // 结构性关键字落语句位（then/else/elseif/endif/endloop 残余
                    // ——if/loop 已消费其合法位，此处=确定性语法错）。
                    return Err(CompileError::Parse {
                        line,
                        what: format!("{}: 语句位意外关键字 `{k}`（期望 {stops:?}）", self.file),
                    });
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

    /// `if` 语句（FUN_6f7e9920 转录；`if`/`elseif` 关键字已由调用方消费——
    /// elseif=else 位嵌套同形〔引擎 else 子=NodeIf〕）。返回体是否全子集。
    fn parse_if(&mut self, if_line: usize) -> Result<bool, CompileError> {
        let mut supported = true;
        // 条件（or 级）+二元尾消费（K② 界外→语句边界）。
        let cond = self.parse_expr()?;
        let bin_tail = self.consume_binary_tail(true);
        self.expect_kw("then")?;
        let cond_a = match cond {
            Ok(Place::Reg(r)) => Some(r),
            Ok(Place::Slot0) => Some(0),
            Err(()) => None,
        };
        if bin_tail || cond_a.is_none() {
            supported = false;
        }
        // s=ctr,ctr+=2（引擎序：槽分配在跳转发射前）；cond==0→else 位。
        let s = self.jump_slots;
        self.jump_slots += 2;
        if let Some(a) = cond_a {
            self.emit(OP_JZ, a, 0, 0, s);
            if a != 0 {
                self.free(a);
            }
        }
        supported &= self.parse_stmts(&["elseif", "else", "endif"])?;
        if self.eat_kw("elseif") {
            // then 尾跳 end+else 位标（引擎序恒发）；else 位=嵌套 if。
            self.emit(OP_JMP, 0, 0, 0, s + 1);
            self.emit(OP_MARK_SLOT, 0, 0, 0, s);
            supported &= self.parse_if(self.line())?;
            self.emit(OP_MARK_SLOT, 0, 0, 0, s + 1);
        } else if self.eat_kw("else") {
            self.emit(OP_JMP, 0, 0, 0, s + 1);
            self.emit(OP_MARK_SLOT, 0, 0, 0, s);
            supported &= self.parse_stmts(&["endif"])?;
            self.expect_kw("endif")?;
            self.emit(OP_MARK_SLOT, 0, 0, 0, s + 1);
        } else {
            self.expect_kw("endif")?;
            // 无 else 支：引擎守卫=then||else 节点任一非零即发跳转结构——
            // 语料形（then 列表节点恒建）恒发；空 else 位=两相邻标。
            self.emit(OP_JMP, 0, 0, 0, s + 1);
            self.emit(OP_MARK_SLOT, 0, 0, 0, s);
            self.emit(OP_MARK_SLOT, 0, 0, 0, s + 1);
        }
        if bin_tail {
            self.note_unsupported(
                if_line,
                "if 条件表达式",
                FN_IF,
                "二元运算界外（K② 发射桩未定位）".into(),
            );
        }
        Ok(supported)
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
