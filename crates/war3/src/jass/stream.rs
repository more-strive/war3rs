//! JASS2 编译产物=指令字流契约与装载遍（E-0211 增补J3，2026-11-14）。
//!
//! **结构由内环证据定谳**（用户令「以内环证据决定结构」——不预设字节码 VM
//! 亦不预设无中间指令；面2 旧「非字节码 VM」结论就此勘误）：
//! - 发射器 [`FN_EMIT`]：逐 4 字节指令字追加（块链满 0x2800 字换 0xa000 字
//!   新块）；parse 环收尾恒 `emit(0x01000000); emit(0)`（[`OP_END`]）。
//! - 展平器 [`FN_FLATTEN`]：块链→连续 u32 数组=编译产物本体。
//! - 装载遍 [`FN_LOADER`]：Instance 构造期（param_2≠0）扫描指令流登记
//!   函数表/`<init>` 专用链/参数槽 pc 表。
//! - 解释器 [`FN_INTERPRETER`]（`script_runtime::stream_vm` 消费其自洽
//!   臂；本模块不实现执行）。
//!
//! 指令=8 字节双字：`word0 = op<<24 | a<<16 | b<<8 | c`（op/a/b/c 各一字节
//! 操作数）+ `word1 = 立即数`。word1 在 0x03 为符号引用（编码未决 J3-①，
//! 产品以 [`SymbolResolver`] 回调解耦）。
//!
//! **明确不实现**：JASS 源→指令流的编译（代码生成逐节点体未取证=J3-②，
//! LR 表族 J①② 仍为解锁前置）——本模块只承载产物格式契约与装载遍。

/// 指令字发射器（Compile.h:0x18d/0x55；块链 {count@+0, base@+4, link@+8}）。
pub const FN_EMIT: u32 = 0x6f7e_b1d0;
/// 块链展平器（Compile.h:0x98——产物=连续 u32 数组）。
pub const FN_FLATTEN: u32 = 0x6f7e_a520;
/// 指令流装载遍（Instance ctor param_2≠0 触发；读 **(instance+0x2858)）。
pub const FN_LOADER: u32 = 0x6f7e_dff0;
/// 逐字取指解释器（word[3]=opcode 分发；pc=instance+0x20；op 预算=+0x44）。
pub const FN_INTERPRETER: u32 = 0x6f7f_1a20;
/// 函数注册（装载遍 0x03 臂；名=="<init>" 特判入 InitFuncAddr 专用链）。
pub const FN_FUNC_REGISTER: u32 = 0x6f7e_c2d0;
/// run-by-name 引擎（名查不中返 5；run_init 置位先逐 `<init>`）。
pub const FN_RUN_BY_NAME: u32 = 0x6f7f_2940;

// ===== opcode 常量（装载遍与解释器臂级证据；全集见摘要 §4） =====

/// 0x01 流终止（装载遍 return；parse 环收尾发射对首字）。
pub const OP_END: u8 = 0x01;
/// 0x03 函数定义（word1=符号引用；后随参数/局部记录对直至 tag 0x04）。
pub const OP_FUNCDEF: u8 = 0x03;
/// 记录 tag：跳过（装载遍 do-while 直越）。
pub const RECORD_SKIP: u8 = 0x0c;
/// 记录 tag：参数槽（word1=槽号；记录后 pc 入跳转 pc 表）。
pub const RECORD_PARAM: u8 = 0x28;
/// 记录 tag：记录表终止。
pub const RECORD_END: u8 = 0x04;

/// `<init>` 合成函数名（全局初始化；FUN_6f7e97c0 interner+装载遍特判）。
pub const INIT_FUNC_NAME: &str = "<init>";
/// "config"（.rdata 0x6f96fbd8；装载核期 FUN_6f1e99f0 运行目标）。
pub const CONFIG_FUNC_NAME: &str = "config";
/// "main"（.rdata 0x6f96fbe0；世界启动期 FUN_6f1ef710 运行目标）。
pub const MAIN_FUNC_NAME: &str = "main";

// ===== 槽型码（解释器 switch 实测域） =====

/// 槽型码域（2=handle 域/3=code/4=integer/5=real/6=string/8=boolean；
/// 9/0xb/0xc=0x12 臂 native 类别域——J3-② 代码生成未取证，仅作锚）。
pub mod slot_kind {
    pub const HANDLE: u8 = 2;
    pub const CODE: u8 = 3;
    pub const INTEGER: u8 = 4;
    pub const REAL: u8 = 5;
    pub const STRING: u8 = 6;
    pub const BOOLEAN: u8 = 8;
}

// ===== 解释器返回码域（FUN_6f7f1a20/FUN_6f7f2940 实测） =====

/// 返回码：正常完成（0x27 臂；返回值=帧槽 0 值）。
pub const EXIT_COMPLETED: u32 = 1;
/// 返回码：op 预算耗尽（主环 while 计数 < instance+0x44）。
pub const EXIT_OP_LIMIT: u32 = 2;
/// 返回码：线程挂起（解释器 `0x15` 臂返回后读 `inst+0x34≠0`——`Sleep`
/// 两段写入序的第一段 `0x6f7e3b90` 置位；E-0330 增补二 §3.6／S7.4）。
/// 语义＝**保留下一条指令的 pc 与整个帧栈**，线程槽占用不减，由
/// `CAiThread::ScheduleTimer` 按 `[thread+0x28]` 重排唤醒。
pub const EXIT_SUSPEND: u32 = 3;
/// 返回码：同步等待（解释器 `0x15` 臂返回后读 `inst+0x3c≠0`——S7.4 第二旗标
/// 通道）。与 [`EXIT_SUSPEND`] 同保 pc 与帧栈，但**不按睡眠时长排程**。
pub const EXIT_SYNC_WAIT: u32 = 4;
/// 返回码：函数名未定义（FUN_6f7f2940 符号表查不中）。
pub const EXIT_FUNC_NOT_FOUND: u32 = 5;
/// 返回码：错误（0x0e 符号解析失败 / 0x13 exitwhen 检查失败臂）。
pub const EXIT_ERROR: u32 = 6;
/// 返回码：除零（0x23 臂：整除数 0 或浮除数==DAT_6fbb81d4(0.0f)）。
pub const EXIT_DIV_BY_ZERO: u32 = 7;

/// 发射块参数（满 0x2800 字触发扩容，新块 0xa000 字）。
pub const EMIT_BLOCK_THRESHOLD_WORDS: u32 = 0x2800;
/// 新块容量（字）。
pub const EMIT_BLOCK_CHUNK_WORDS: u32 = 0xa000;

/// 双字指令（word0=操作域，word1=立即数）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instr {
    pub op: u8,
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub imm: u32,
}

impl Instr {
    /// 从双字解码（解释器取指序：word0 先、word1 后；pc 前进 2 字）。
    pub fn decode(word0: u32, word1: u32) -> Instr {
        Instr {
            op: (word0 >> 24) as u8,
            a: ((word0 >> 16) & 0xff) as u8,
            b: ((word0 >> 8) & 0xff) as u8,
            c: (word0 & 0xff) as u8,
            imm: word1,
        }
    }
}

/// word1 符号引用→名（FUN_6f7e04a0 的产品侧解耦；编码未决 J3-①——
/// 引擎按 intern 表解析，此处由调用方提供映射）。
pub type SymbolResolver<'a> = dyn Fn(u32) -> Option<String> + 'a;

/// 一个装载完成的函数定义（0x03 臂产物）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FuncDef {
    /// 符号引用（word1 原值——J3-① 编码未决，保留原字）。
    pub symbol: u32,
    /// 解析出的名（FUN_6f7e04a0 同位；None=解析失败〔装载遍如实跳过〕）。
    pub name: Option<String>,
    /// 体入口（字下标=0x03 头两字之后；FUN_6f7ec2d0 第二参同位）。
    pub entry_word: usize,
    /// word0.b2 原样（FUN_6f7ec2d0 第三参=类型字节；语义未证如实承载）。
    pub type_byte: u8,
    /// 参数记录（槽号→记录后 pc 字下标；装载遍 tag 0x28 支）。
    pub params: Vec<(u32, usize)>,
    /// 是否 `<init>`（名比对特判；入 InitFuncAddr 专用链 +0x2880）。
    pub is_init: bool,
}

/// 装载遍结果（FUN_6f7edff0 产品面）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LoadedStream {
    /// 依出现序的函数定义（0x03 臂）。
    pub funcs: Vec<FuncDef>,
    /// `<init>` 专用链（依出现序；FUN_6f7ec2d0 特判）。
    pub init_funcs: Vec<usize>,
    /// 跳转 pc 表（槽号→字下标；记录 tag 0x28 写入、0x2b/2/0x29/0x2a 消费）。
    pub jump_table: Vec<Option<usize>>,
    /// 终止字下标（OP_END；None=流无终止字——引擎装载遍 0x01 前同形持续）。
    pub end_word: Option<usize>,
}

/// 装载遍失败（产品面结构化；引擎侧为无部分状态装载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamLoadError {
    /// 0x03 头后记录表无 tag 0x04 终止（流截断）。
    UnterminatedFuncDef { symbol: u32 },
}

fn grow_jump_table(table: &mut Vec<Option<usize>>, slot: u32) {
    let idx = slot as usize;
    if table.len() <= idx {
        table.resize(idx + 1, None);
    }
}

/// 执行装载遍（FUN_6f7edff0 转录；`symbols`=word1 符号解析回调）。
///
/// 遍历语义按体：非 0x03 指令一律前移 2 字；0x03 读头两字后逐记录对
/// （2 字步进）扫至 tag 0x04；tag 0x28 记录把「记录后 pc」写入参数槽
/// 对应的跳转表项（装载遍增长语义=产品 Vec resize 承载）。名=="<init>"
/// 特判入专用链。
pub fn load_stream(
    words: &[u32],
    symbols: &SymbolResolver<'_>,
) -> Result<LoadedStream, StreamLoadError> {
    let mut out = LoadedStream::default();
    let mut pc = 0usize;
    while pc < words.len() {
        let i = Instr::decode(words[pc], words.get(pc + 1).copied().unwrap_or(0));
        match i.op {
            OP_END => {
                out.end_word = Some(pc);
                return Ok(out);
            }
            OP_FUNCDEF => {
                let symbol = i.imm;
                let name = symbols(symbol);
                let is_init = name.as_deref() == Some(INIT_FUNC_NAME);
                let entry = pc + 2;
                let mut params = Vec::new();
                let mut r = entry;
                // 记录对：{tag=word0.b3, 值=word1}；0x0c 跳过、0x04 终止、
                // 0x28 参数槽（值=槽号；记录后 pc 入表）。
                loop {
                    let pair = words.get(r..r + 2).and_then(|p| {
                        let (a, b) = p.split_first()?;
                        b.first().map(|v| (*a, *v))
                    });
                    let Some((r0, r1)) = pair else {
                        return Err(StreamLoadError::UnterminatedFuncDef { symbol });
                    };
                    let tag = (r0 >> 24) as u8;
                    r += 2;
                    match tag {
                        RECORD_SKIP => continue,
                        RECORD_END => break,
                        RECORD_PARAM => {
                            grow_jump_table(&mut out.jump_table, r1);
                            out.jump_table[r1 as usize] = Some(r);
                            params.push((r1, r));
                        }
                        _ => {} // 其他 tag：装载遍无分支（如实前移）
                    }
                }
                if is_init {
                    out.init_funcs.push(out.funcs.len());
                }
                out.funcs.push(FuncDef {
                    symbol,
                    name,
                    entry_word: entry,
                    type_byte: i.b,
                    params,
                    is_init,
                });
                pc = r;
            }
            _ => pc += 2,
        }
    }
    Ok(out)
}
