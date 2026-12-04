//! JASS 独立执行域（E-0211 J3/K/L/M/N/O/R/T/U/V + E-0231 事实G/J/K 消费，
//! 2026-11-16；纯消费零新取证）。
//!
//! **定位**：不接入主世界帧的 JASS 执行域——把「已编译指令流的确定性执行 +
//! 会话状态（栈/局部/全局/句柄/串堆）+ native 分派」收拢为一个**事务性**
//! 域对象，供后续集成窗口（world_entry/ScriptLane 侧）以窄接口消费。
//! 与 [`crate::script_runtime::tick_exec`]（GameTick 执行域）的分野：
//! 本域**无** GameTick 泵、无定时器四族、无触发器对象域、无族 fire/分发站
//! ——凡依赖世界帧的 native（timer/trigger 族）在本域一律结构化拒
//! （[`WHAT_WORLD_FRAME`]；锚=NATIVE_TABLE fn_va）。**无独立 JASS tick 执行
//! 站**（E-0231 事实K 四问之二定谳）在本域的承载形态即「不设泵」。
//!
//! **零 crate 依赖自包含**（沿 `compiler.rs`/`objdata.rs` 的 `#[path]` 双编译
//! 先例）：本文件暂未入 `script_runtime` 模块树（归属窗接线），opcode/槽型/
//! 退出码/锚常量自持同值；测试 `tests/jass_vm_exec_e0211.rs` 经 `#[path]`
//! 直挂本源+与 lib `stream_vm` **对拍锁**（同程序双侧同退出/同返回值/同全局
//! 单元——防双转录漂移）。
//!
//! **解释器臂=stream_vm 同源转录**（证据基=E-0211 增补J3/K/L/M/N/O/R 全在
//! 档；逐臂语义与 `script_runtime::stream_vm` 逐条对齐，锚同引）：操作数
//! `word0 = op<<24|a<<16|b<<8|c`、word1=立即数；槽 0=共享返回寄存器；
//! 帧栈（0x16 压/0x27 弹/0x08 形参栈距）；变量域=局部（帧内）优先全局
//! （Instance +0x285c 同位）；real 除=近似倒数表位保留（FUN_6f053ff0）；
//! real 相等=容差 0.001f；串拼接=字面量域优先+会话串堆 intern（增补R）。
//! 唯一有意不转录臂=0x17（引擎有臂语义未取证——stream_vm 同拒）。
//!
//! **native 注册面（体级已闭包子集，锚=NATIVE_TABLE fn_va 机械提取）**：
//! - `GetHandleId`＝恒等（E-0211 面2：FUN_6f1e27a0→FUN_6f1e6ec0
//!   `return param_1`——句柄值零转换）；
//! - **Convert\* 恒等族 44 名**＝块 0x6f1db6d0..0x6f1db9f0 连续体全
//!   `return param_1`（E-0211 增补T：字节形 `55 8B EC 8B 45 08 5D C3`
//!   ×0x10 对齐+44 伪码全等；sig 全 `(I)H*;`——枚举句柄值=实参整值）；
//! - `CreateGroup`＝池对象+注册句柄（增补U；产品=GROUP_HANDLE_BASE 起序）；
//! - **config/main 体面十一名**＝宿主单例/呈现域记录面（增补V 五体共域
//!   定谳：SetPlayers +0x44 dword 直写/SetTeams 重定尺寸计数/SetGame
//!   Placement +0x48 **byte**/SetMapName·Description 串 id setter/
//!   DefineStartLocation 记录表/Player 幂等槽表句柄〔PLAYER_HANDLE_BASE+
//!   index〕/GetCameraMargin 偏好×128.0/SetCameraBounds 8 输入记录/
//!   SetDayNightModels 光照域记录/SetMapMusic fadeRate 位型记录）。
//! - **结构化拒两类**：世界帧/触发器/单位红线具名条目（真锚）+ 表内其余
//!   名落通用拒（anchor=0——fn 位在 `crate::jass::NATIVE_TABLE`，本模块
//!   零依赖不携带全表）。
//!
//! **事务性（本域产品契约——引擎无回滚，此为独立域的隔离保证）**：
//! [`VmExecDomain::run_function`] 单函数一次运行=一个事务；仅解释器以
//! `EXIT_COMPLETED`（码 1）正常返回才提交，其余一切结果（[`VmError`]、
//! 码 6 未初始化读/码 7 除零/码 2 op 预算耗尽）**整体回滚**域状态（全局
//! 表/串堆/native 记录面/句柄序），无部分修改。
//!
//! **明确不实现**（红线沿守）：战斗、寻路、AI、单位移动、技能公式——
//! 相关 native（CreateUnit/IssueImmediateOrder 等）结构化拒
//! （[`WHAT_UNIT_REDLINE`]）；触发器/定时器族=世界帧域管辖不在此分派。

use std::collections::BTreeMap;

// 显式路径：同时支持正常模块装载与经 `#[path]` 挂载本文件的调用方（沿 `compiler.rs` 先例）。
#[path = "vm_exec/host_state.rs"]
mod host_state;
#[path = "vm_exec/interpreter.rs"]
mod interpreter;
#[path = "vm_exec/natives.rs"]
mod natives;
#[path = "vm_exec/real_math.rs"]
mod real_math;

pub use host_state::*;
use interpreter::Vm;
pub use natives::*;
use real_math::*;
// ===== VA 锚（Game.dll 1.27；单一源=E-0211/E-0231 在档体） =====

/// 解释器主环 `FUN_6f7f1a20`（未转录臂 0x17 的拒锚；返回码域同源）。
pub const FN_INTERPRETER: u32 = 0x6f7f_1a20;

/// 引擎硬编码 op 预算（0x493e0；FUN_6f1e99f0/FUN_6f1ef710 调用值同源）。
pub const BOOT_OP_LIMIT: u32 = 300_000;

// ===== opcode（jass::stream 契约同值；本模块自持以便 #[path] 双编译） =====

const OP_END: u8 = 0x01;
const OP_JMP_CASE2: u8 = 0x02;
const OP_DECL_LOCAL: u8 = 0x05;
const OP_DECL_ARRAY: u8 = 0x06;
const OP_DECL_GLOBAL: u8 = 0x07;
const OP_DECL_PARAM: u8 = 0x08;
const OP_POP_ARGS: u8 = 0x0b;
const OP_LITERAL: u8 = 0x0c;
const OP_COPY: u8 = 0x0d;
const OP_VAR_READ: u8 = 0x0e;
const OP_CODE_REF: u8 = 0x0f;
const OP_ARRAY_READ: u8 = 0x10;
const OP_VAR_WRITE: u8 = 0x11;
const OP_ARRAY_WRITE: u8 = 0x12;
const OP_PUSH_ARG: u8 = 0x13;
const OP_POP_ARG: u8 = 0x14;
const OP_NATIVE_CALL: u8 = 0x15;
const OP_JASS_CALL: u8 = 0x16;
const OP_BOOL_AND: u8 = 0x18;
const OP_BOOL_OR: u8 = 0x19;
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
const OP_NEG: u8 = 0x25;
const OP_NOT: u8 = 0x26;
const OP_RETURN: u8 = 0x27;
const OP_JNZ: u8 = 0x29;
const OP_JZ: u8 = 0x2a;
const OP_JMP: u8 = 0x2b;

// ===== 槽型码（jass::stream::slot_kind 同值） =====

/// 槽型码族（值域=E-0211 J3 装载遍/解释器共用型字节）。
pub mod slot_kind {
    pub const HANDLE: u8 = 2;
    pub const CODE: u8 = 3;
    pub const INTEGER: u8 = 4;
    pub const REAL: u8 = 5;
    pub const STRING: u8 = 6;
    pub const BOOLEAN: u8 = 8;
}

// ===== 解释器返回码域（FUN_6f7f1a20/FUN_6f7f2940 实测同值） =====

/// 整次运行完成（边界帧 0x27；返回值=槽 0）。
pub const EXIT_COMPLETED: u32 = 1;
/// op 预算耗尽。
pub const EXIT_OP_LIMIT: u32 = 2;
/// 名查不中（run-by-name 面）。
pub const EXIT_FUNC_NOT_FOUND: u32 = 5;
/// 运行期错误（未初始化变量读=引擎节点 +0x18==0 面等）。
pub const EXIT_ERROR: u32 = 6;
/// 除零（0x23 整除/real 除数 0 判定先行）。
pub const EXIT_DIV_BY_ZERO: u32 = 7;

// ===== 句柄基（产品面身份分域；引擎句柄=对象指针位型，产品=不透明唯一） =====

/// Player native（增补V：同槽幂等=基+index 稳定句柄）。
pub const PLAYER_HANDLE_BASE: i32 = 0x3000_0000;
/// CreateGroup（增补U：池对象注册序）。
pub const GROUP_HANDLE_BASE: i32 = 0x6000_0000;

// ===== 值槽/变量单元/串堆（stream_vm 同源转录） =====

/// 值槽（引擎元素 {+0x18 已提交型,+0x1c 写侧型,+0x20 值}两相写提交后恒等
/// ——产品以〔型, 值〕二元承载；real 以 f32 位型承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub kind: u8,
    pub value: i32,
}

/// 变量单元（引擎节点 {+0x18 已提交型〔0=未初始化〕,+0x20 值/数组存储}）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarCell {
    /// 声明型（0x05/0x06/0x07 的 a 域）。
    pub kind: u8,
    pub value: i32,
    /// 引擎 +0x18==0 ⇒ 0x0e 读→返回码 6。
    pub initialized: bool,
    /// 数组存储（惰性：None=未分配〔读→0〕；首写生长；元素=无型 32 位值）。
    pub array: Option<Vec<i32>>,
}

/// 运行期串 id 基（字面量 symref 下标之上、i32 正域内；增补R）。
pub const RUNTIME_STRING_BASE: i32 = 0x7000_0000;

/// 运行期串堆（增补R：RCString intern 族产品面——内容寻址去重，同内容
/// 同 id；intern 表=字面量串表同体 ⇒ 拼接产物先查字面量域）。
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct StringHeap {
    entries: Vec<String>,
    index: std::collections::HashMap<String, i32>,
}

impl StringHeap {
    pub fn new() -> Self {
        Self::default()
    }

    /// 内容寻址 intern：同内容返同 id。
    pub fn intern(&mut self, s: &str) -> i32 {
        if let Some(&id) = self.index.get(s) {
            return id;
        }
        let id = RUNTIME_STRING_BASE + self.entries.len() as i32;
        self.entries.push(s.to_string());
        self.index.insert(s.to_string(), id);
        id
    }

    /// id→内容（仅运行期域；字面量域经 symref 侧表解析）。
    pub fn get(&self, id: i32) -> Option<&str> {
        if id < RUNTIME_STRING_BASE {
            return None;
        }
        self.entries
            .get((id - RUNTIME_STRING_BASE) as usize)
            .map(String::as_str)
    }

    fn iter_entries(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(String::as_str)
    }
}

// ===== 结构化失败面 =====

/// 执行错误（非引擎返回码的产品面失败；事务回滚触发面之一）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmError {
    /// 引擎有臂而本域未转录（0x17——语义未取证不伪造）。
    UnsupportedOp {
        op: u8,
        anchor: u32,
        what: &'static str,
    },
    /// symref 解析失败（装载侧 resolver 无该 id）。
    UnresolvedSymbol { op: u8, symref: u32 },
    /// native 结构化拒绝（证据边界/世界帧管辖/单位红线/不在闭合法面）。
    NativeUnsupported {
        name: String,
        what: &'static str,
        anchor: u32,
    },
    /// 0x16 被调名不在编译登记表。
    UnknownFunction { name: String },
    /// 跳转目标槽无 pc 表项。
    JumpTargetMissing { slot: u32 },
    /// 体内撞 0x01（装载遍终止字）。
    EndInStream { word: usize },
    /// pc 越出双字指令边界（流截断）。
    Truncated { word: usize },
}

/// 解释器退出（返回码域=FUN_6f7f1a20 实测）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VmExit {
    pub code: u32,
    /// 返回值（0x27 边界帧=槽 0 值）。
    pub return_value: Option<i32>,
    /// 已派发条数（op 预算对账面）。
    pub dispatched: u32,
}

/// 引擎解释器 switch 的 case 集（FUN_6f7f1a20 伪码全表；0x17 在集内但
/// 语义未取证=本域唯一未转录臂）。
pub const fn engine_has_arm(op: u8) -> bool {
    matches!(op, 0x02 | 0x05..=0x08 | 0x0b..=0x27 | 0x29..=0x2b)
}

fn bool_slot(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

fn zero_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

// ===== 执行帧 =====

/// 执行帧（JassFrame 产品面：实参栈+帧内局部表+边界旗标；增补L）。
pub struct Frame {
    /// 实参栈（0x13 压/0x0b 弹/0x16 返回地址槽压/0x27 弹）。
    pub arg_stack: Vec<Slot>,
    /// 帧内局部表（0x05/0x06/0x08 声明；0x0e/0x11 先此表后全局表）。
    pub locals: BTreeMap<String, VarCell>,
    /// 运行边界帧（0x27 于此帧=整次运行完成）。
    pub boundary: bool,
}

impl Frame {
    pub(super) fn boundary_frame() -> Frame {
        Frame {
            arg_stack: Vec::new(),
            locals: BTreeMap::new(),
            boundary: true,
        }
    }

    pub(super) fn call_frame() -> Frame {
        Frame {
            arg_stack: Vec::new(),
            locals: BTreeMap::new(),
            boundary: false,
        }
    }
}

// ===== 程序装配件（全借用形——所有权件归装配方持有） =====

/// 已编译 JASS 程序的最小描述（零 crate 依赖：指令字流+symref 侧表+装载遍
/// pc 表+函数表；由装配方自编译器产物+装载遍产物组装）。
pub struct VmProgram<'a> {
    pub words: &'a [u32],
    /// symref id→名（编译器 symbol_names 侧表）。
    pub symbol_names: &'a [String],
    /// 跳转 pc 表（槽号→字下标；装载遍 0x28 记录）。
    pub jump_table: &'a [Option<usize>],
    /// 函数表（依出现序；name=None=装载遍解析失败形）。
    pub funcs: &'a [VmFuncDef],
}

/// 函数表条目（jass::stream::FuncDef 的最小投影）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VmFuncDef {
    pub name: Option<String>,
    /// 体入口（字下标=0x03 头两字之后）。
    pub entry_word: usize,
}

// ===== 独立执行域 =====

/// 单函数一次运行的事务报告。
#[derive(Debug, Clone, PartialEq)]
pub struct RunReport {
    /// 解释器结果（Ok=引擎返回码域；Err=产品面结构化失败）。
    pub exit: Result<VmExit, VmError>,
    /// 是否已提交（仅 `EXIT_COMPLETED` 提交；否则域状态整体回滚）。
    pub committed: bool,
}

/// 按名运行结果（FUN_6f7f2940 名查不中→码 5 同语义）。
#[derive(Debug, Clone, PartialEq)]
pub enum RunOutcome {
    /// 名不在编译登记表（引擎返回码 5）。
    FuncNotFound {
        name: String,
    },
    Ran {
        report: RunReport,
    },
}

impl RunOutcome {
    /// FuncNotFound 对账引擎返回码（boot::RunOutcome 同形）。
    pub fn engine_exit_code(&self) -> Option<u32> {
        match self {
            RunOutcome::FuncNotFound { .. } => Some(EXIT_FUNC_NOT_FOUND),
            RunOutcome::Ran { .. } => None,
        }
    }
}

/// JASS 独立执行域：跨运行持久的会话状态（全局表=Instance +0x285c 同位/
/// 运行期串堆/native 记录面/句柄序）+事务性按名运行。
///
/// **窄接口（后续集成窗口消费面）**：[`VmExecDomain::new`] /
/// [`VmExecDomain::run_function`]（程序+函数名+op 预算→事务报告）/
/// [`VmExecDomain::global`]·[`VmExecDomain::string_text`]（读面）/
/// [`VmExecDomain::camera_margins_mut`]（显式输入注入口）/
/// [`VmExecDomain::state_fingerprint`]（确定性断言面）。
#[derive(Debug, Clone, PartialEq)]
pub struct VmExecDomain {
    globals: BTreeMap<String, VarCell>,
    strings: StringHeap,
    map_host: MapHostState,
    camera_margins: CameraMarginsPrefs,
    presentation: PresentationState,
    /// CGameUI 在场读数（SetDayNightModels 门；缺省 true——显式输入）。
    game_ui_alive: bool,
    next_group_handle: i32,
}

impl Default for VmExecDomain {
    fn default() -> Self {
        Self::new()
    }
}

impl VmExecDomain {
    pub fn new() -> Self {
        VmExecDomain {
            globals: BTreeMap::new(),
            strings: StringHeap::new(),
            map_host: MapHostState::default(),
            camera_margins: CameraMarginsPrefs::default(),
            presentation: PresentationState::default(),
            game_ui_alive: true,
            next_group_handle: GROUP_HANDLE_BASE,
        }
    }

    /// 全局变量读面（未初始化单元照原样透出——调用方按 `initialized` 判）。
    pub fn global(&self, name: &str) -> Option<&VarCell> {
        self.globals.get(name)
    }

    /// 会话宿主单例读面（config 体面写域）。
    pub fn map_host(&self) -> &MapHostState {
        &self.map_host
    }

    /// 呈现域读面（main 体面写域）。
    pub fn presentation(&self) -> &PresentationState {
        &self.presentation
    }

    /// GetCameraMargin 偏好输入写面（运行期用户配置的产品注入口）。
    pub fn camera_margins_mut(&mut self) -> &mut CameraMarginsPrefs {
        &mut self.camera_margins
    }

    /// 串 id→文本（字面量域=编译器 symref 侧表；运行期域=域串堆）。
    pub fn string_text(&self, symbols: &[String], id: i32) -> Option<String> {
        if id >= RUNTIME_STRING_BASE {
            self.strings.get(id).map(str::to_string)
        } else {
            symbols.get(id as usize).cloned()
        }
    }

    /// 域状态确定性指纹（同程序+同运行序 ⇒ 逐字节一致；回放/对拍断言面）。
    pub fn state_fingerprint(&self) -> Vec<u8> {
        use std::fmt::Write as _;
        let mut s = String::new();
        for (name, cell) in &self.globals {
            let _ = write!(
                s,
                "G\x1f{name}\x1f{}\x1f{}\x1f{}",
                cell.kind, cell.value, cell.initialized as u8
            );
            if let Some(arr) = &cell.array {
                let _ = write!(s, "\x1fA{}", arr.len());
                for v in arr {
                    let _ = write!(s, "\x1f{v}");
                }
            }
            s.push('\x1e');
        }
        for (i, text) in self.strings.iter_entries().enumerate() {
            let _ = write!(s, "S\x1f{i}\x1f{text}\x1e");
        }
        let h = &self.map_host;
        let _ = write!(
            s,
            "H\x1f{:?}\x1f{:?}\x1f{:?}\x1f{:?}\x1f{:?}",
            h.players, h.teams, h.placement, h.name_id, h.description_id
        );
        for (idx, rec) in &h.start_locations {
            let _ = write!(
                s,
                "\x1fL{idx}\x1f{}\x1f{}\x1f{}",
                rec.x.to_bits(),
                rec.y.to_bits(),
                rec.defined as u8
            );
        }
        s.push('\x1e');
        let p = &self.presentation;
        let _ = write!(
            s,
            "P\x1f{:?}\x1f{:?}\x1f{:?}",
            p.day_model_id, p.night_model_id, p.music
        );
        if let Some(bounds) = &p.camera_bounds {
            for bv in bounds {
                let _ = write!(s, "\x1f{:08x}", bv.to_bits());
            }
        }
        s.push('\x1e');
        let cm = &self.camera_margins;
        let _ = write!(
            s,
            "C\x1f{:?}\x1f{:?}\x1f{:?}\x1f{:?}",
            cm.left, cm.right, cm.top, cm.bottom
        );
        let _ = write!(
            s,
            "\x1eN\x1f{}\x1f{}",
            self.next_group_handle, self.game_ui_alive as u8
        );
        s.into_bytes()
    }

    /// 按名运行一个函数（**事务**：仅 `EXIT_COMPLETED` 提交；[`VmError`]、
    /// 码 6/7/2 一律整体回滚域状态——引擎无回滚，此为独立域的隔离契约）。
    ///
    /// 名查不中→[`RunOutcome::FuncNotFound`]（引擎码 5 同语义，域状态零
    /// 变化）。`<init>`/config/main 链式编排（run_init 旗标）不在本面——
    /// 归集成窗（boot 契约已在 lib 面）。
    pub fn run_function(
        &mut self,
        program: &VmProgram<'_>,
        name: &str,
        op_limit: u32,
    ) -> RunOutcome {
        let Some(entry) = program
            .funcs
            .iter()
            .find(|f| f.name.as_deref() == Some(name))
            .map(|f| f.entry_word)
        else {
            return RunOutcome::FuncNotFound {
                name: name.to_string(),
            };
        };
        let snapshot = self.clone();
        let exit = {
            let vm = Vm::new(program, self, entry);
            vm.run(op_limit)
        };
        let committed = matches!(&exit, Ok(e) if e.code == EXIT_COMPLETED);
        if !committed {
            *self = snapshot;
        }
        RunOutcome::Ran {
            report: RunReport { exit, committed },
        }
    }
}
