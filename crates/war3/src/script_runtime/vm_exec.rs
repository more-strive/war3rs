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

// ===== real 域常量（增补N；stream_vm 同源转录） =====

/// real 相等容差（DAT_6fb59398 实测位型 0x3a83126f=0.001f；FUN_6f03f960）。
const REAL_EQ_EPSILON: f32 = 0.001;

/// 近似倒数表（0x6f952fc0 起 1025×u32——FUN_6f053ff0 索引=(mant>>13)∈
/// 0..1023 并取 idx+1 成对消费；read_bytes 直读转录；与 stream_vm 逐字节
/// 同源，tests 对拍锁钉定）。
const RECIP_TABLE: [u32; 1025] = [
    0x00800000, 0x007fc011, 0x007f8041, 0x007f4091, 0x007f0100, 0x007ec190, 0x007e823e, 0x007e430c,
    0x007e03fa, 0x007dc506, 0x007d8632, 0x007d477d, 0x007d08e7, 0x007cca70, 0x007c8c17, 0x007c4ddd,
    0x007c0fc2, 0x007bd1c6, 0x007b93e8, 0x007b5628, 0x007b1887, 0x007adb04, 0x007a9d9f, 0x007a6057,
    0x007a232e, 0x0079e623, 0x0079a936, 0x00796c66, 0x00792fb4, 0x0078f31f, 0x0078b6a8, 0x00787a4e,
    0x00783e11, 0x007801f1, 0x0077c5ef, 0x00778a0a, 0x00774e41, 0x00771296, 0x0076d707, 0x00769b95,
    0x0076603f, 0x00762506, 0x0075e9e9, 0x0075aee9, 0x00757405, 0x0075393d, 0x0074fe92, 0x0074c402,
    0x0074898f, 0x00744f37, 0x007414fb, 0x0073dadb, 0x0073a0d6, 0x007366ee, 0x00732d20, 0x0072f36e,
    0x0072b9d8, 0x0072805c, 0x007246fc, 0x00720db7, 0x0071d48d, 0x00719b7e, 0x0071628a, 0x007129b1,
    0x0070f0f2, 0x0070b84e, 0x00707fc5, 0x00704756, 0x00700f02, 0x006fd6c8, 0x006f9ea9, 0x006f66a3,
    0x006f2eb8, 0x006ef6e7, 0x006ebf30, 0x006e8793, 0x006e5010, 0x006e18a7, 0x006de157, 0x006daa21,
    0x006d7305, 0x006d3c02, 0x006d0519, 0x006cce49, 0x006c9792, 0x006c60f5, 0x006c2a71, 0x006bf406,
    0x006bbdb4, 0x006b877b, 0x006b515b, 0x006b1b54, 0x006ae565, 0x006aaf90, 0x006a79d2, 0x006a442e,
    0x006a0ea2, 0x0069d92f, 0x0069a3d4, 0x00696e91, 0x00693966, 0x00690454, 0x0068cf5a, 0x00689a78,
    0x006865ae, 0x006830fb, 0x0067fc61, 0x0067c7df, 0x00679374, 0x00675f21, 0x00672ae6, 0x0066f6c2,
    0x0066c2b5, 0x00668ec1, 0x00665ae3, 0x0066271d, 0x0065f36e, 0x0065bfd6, 0x00658c55, 0x006558ec,
    0x00652599, 0x0064f25e, 0x0064bf39, 0x00648c2b, 0x00645934, 0x00642654, 0x0063f38a, 0x0063c0d7,
    0x00638e3a, 0x00635bb4, 0x00632944, 0x0062f6eb, 0x0062c4a8, 0x0062927b, 0x00626064, 0x00622e64,
    0x0061fc79, 0x0061caa5, 0x006198e6, 0x0061673e, 0x006135ab, 0x0061042e, 0x0060d2c7, 0x0060a175,
    0x00607039, 0x00603f13, 0x00600e02, 0x005fdd06, 0x005fac20, 0x005f7b50, 0x005f4a94, 0x005f19ee,
    0x005ee95d, 0x005eb8e1, 0x005e887b, 0x005e5829, 0x005e27ec, 0x005df7c4, 0x005dc7b1, 0x005d97b3,
    0x005d67ca, 0x005d37f5, 0x005d0835, 0x005cd889, 0x005ca8f2, 0x005c7970, 0x005c4a02, 0x005c1aa8,
    0x005beb63, 0x005bbc32, 0x005b8d15, 0x005b5e0d, 0x005b2f18, 0x005b0038, 0x005ad16b, 0x005aa2b3,
    0x005a740f, 0x005a457e, 0x005a1701, 0x0059e898, 0x0059ba43, 0x00598c02, 0x00595dd4, 0x00592fba,
    0x005901b3, 0x0058d3c0, 0x0058a5e0, 0x00587814, 0x00584a5a, 0x00581cb5, 0x0057ef22, 0x0057c1a3,
    0x00579437, 0x005766de, 0x00573998, 0x00570c65, 0x0056df45, 0x0056b238, 0x0056853e, 0x00565856,
    0x00562b82, 0x0055fec0, 0x0055d211, 0x0055a574, 0x005578ea, 0x00554c73, 0x0055200e, 0x0054f3bc,
    0x0054c77c, 0x00549b4e, 0x00546f33, 0x0054432a, 0x00541733, 0x0053eb4f, 0x0053bf7d, 0x005393bc,
    0x0053680e, 0x00533c72, 0x005310e8, 0x0052e56f, 0x0052ba09, 0x00528eb5, 0x00526372, 0x00523841,
    0x00520d22, 0x0051e214, 0x0051b718, 0x00518c2e, 0x00516155, 0x0051368e, 0x00510bd8, 0x0050e134,
    0x0050b6a1, 0x00508c1f, 0x005061af, 0x00503750, 0x00500d02, 0x004fe2c5, 0x004fb899, 0x004f8e7f,
    0x004f6475, 0x004f3a7d, 0x004f1096, 0x004ee6bf, 0x004ebcfa, 0x004e9345, 0x004e69a1, 0x004e400e,
    0x004e168b, 0x004ded1a, 0x004dc3b8, 0x004d9a68, 0x004d7128, 0x004d47f9, 0x004d1eda, 0x004cf5cc,
    0x004cccce, 0x004ca3e0, 0x004c7b03, 0x004c5236, 0x004c2979, 0x004c00cd, 0x004bd831, 0x004bafa4,
    0x004b8729, 0x004b5ebd, 0x004b3661, 0x004b0e15, 0x004ae5d9, 0x004abdad, 0x004a9591, 0x004a6d85,
    0x004a4589, 0x004a1d9c, 0x0049f5bf, 0x0049cdf2, 0x0049a635, 0x00497e87, 0x004956e9, 0x00492f5a,
    0x004907db, 0x0048e06b, 0x0048b90b, 0x004891bb, 0x00486a79, 0x00484347, 0x00481c25, 0x0047f511,
    0x0047ce0d, 0x0047a718, 0x00478033, 0x0047595c, 0x00473295, 0x00470bdc, 0x0046e533, 0x0046be98,
    0x0046980d, 0x00467191, 0x00464b23, 0x004624c5, 0x0045fe75, 0x0045d834, 0x0045b201, 0x00458bde,
    0x004565c9, 0x00453fc3, 0x004519cc, 0x0044f3e3, 0x0044ce08, 0x0044a83d, 0x0044827f, 0x00445cd1,
    0x00443730, 0x0044119e, 0x0043ec1b, 0x0043c6a5, 0x0043a13f, 0x00437be6, 0x0043569c, 0x0043315f,
    0x00430c31, 0x0042e712, 0x0042c200, 0x00429cfc, 0x00427807, 0x0042531f, 0x00422e46, 0x0042097a,
    0x0041e4bc, 0x0041c00d, 0x00419b6b, 0x004176d7, 0x00415251, 0x00412dd8, 0x0041096e, 0x0040e511,
    0x0040c0c1, 0x00409c80, 0x0040784c, 0x00405425, 0x0040300d, 0x00400c01, 0x003fe804, 0x003fc413,
    0x003fa031, 0x003f7c5b, 0x003f5893, 0x003f34d8, 0x003f112b, 0x003eed8b, 0x003ec9f8, 0x003ea673,
    0x003e82fb, 0x003e5f90, 0x003e3c32, 0x003e18e1, 0x003df59d, 0x003dd267, 0x003daf3d, 0x003d8c20,
    0x003d6911, 0x003d460e, 0x003d2319, 0x003d0030, 0x003cdd54, 0x003cba85, 0x003c97c3, 0x003c750d,
    0x003c5265, 0x003c2fc9, 0x003c0d3a, 0x003beab7, 0x003bc841, 0x003ba5d8, 0x003b837b, 0x003b612b,
    0x003b3ee8, 0x003b1cb1, 0x003afa86, 0x003ad868, 0x003ab657, 0x003a9451, 0x003a7259, 0x003a506c,
    0x003a2e8c, 0x003a0cb8, 0x0039eaf1, 0x0039c936, 0x0039a787, 0x003985e4, 0x0039644d, 0x003942c3,
    0x00392145, 0x0038ffd2, 0x0038de6c, 0x0038bd12, 0x00389bc4, 0x00387a82, 0x0038594c, 0x00383822,
    0x00381703, 0x0037f5f1, 0x0037d4eb, 0x0037b3f0, 0x00379301, 0x0037721e, 0x00375147, 0x0037307c,
    0x00370fbc, 0x0036ef08, 0x0036ce5f, 0x0036adc3, 0x00368d32, 0x00366cac, 0x00364c32, 0x00362bc4,
    0x00360b61, 0x0035eb0a, 0x0035cabe, 0x0035aa7e, 0x00358a49, 0x00356a1f, 0x00354a01, 0x003529ee,
    0x003509e7, 0x0034e9eb, 0x0034c9fa, 0x0034aa15, 0x00348a3a, 0x00346a6b, 0x00344aa7, 0x00342aef,
    0x00340b41, 0x0033eb9f, 0x0033cc08, 0x0033ac7b, 0x00338cfa, 0x00336d84, 0x00334e19, 0x00332eb9,
    0x00330f64, 0x0032f01a, 0x0032d0da, 0x0032b1a6, 0x0032927d, 0x0032735e, 0x0032544a, 0x00323541,
    0x00321643, 0x0031f750, 0x0031d867, 0x0031b989, 0x00319ab6, 0x00317bee, 0x00315d30, 0x00313e7d,
    0x00311fd4, 0x00310136, 0x0030e2a3, 0x0030c41a, 0x0030a59c, 0x00308728, 0x003068bf, 0x00304a60,
    0x00302c0b, 0x00300dc2, 0x002fef82, 0x002fd14d, 0x002fb322, 0x002f9502, 0x002f76ec, 0x002f58e0,
    0x002f3ade, 0x002f1ce7, 0x002efefa, 0x002ee117, 0x002ec33f, 0x002ea570, 0x002e87ac, 0x002e69f2,
    0x002e4c42, 0x002e2e9c, 0x002e1100, 0x002df36e, 0x002dd5e7, 0x002db869, 0x002d9af5, 0x002d7d8c,
    0x002d602c, 0x002d42d6, 0x002d258a, 0x002d0848, 0x002ceb10, 0x002ccde2, 0x002cb0bd, 0x002c93a3,
    0x002c7692, 0x002c598b, 0x002c3c8e, 0x002c1f9a, 0x002c02b0, 0x002be5d0, 0x002bc8fa, 0x002bac2d,
    0x002b8f6a, 0x002b72b1, 0x002b5601, 0x002b395b, 0x002b1cbe, 0x002b002b, 0x002ae3a2, 0x002ac722,
    0x002aaaab, 0x002a8e3e, 0x002a71da, 0x002a5580, 0x002a3930, 0x002a1ce8, 0x002a00aa, 0x0029e476,
    0x0029c84b, 0x0029ac29, 0x00299010, 0x00297401, 0x002957fb, 0x00293bfe, 0x0029200b, 0x00290421,
    0x0028e840, 0x0028cc68, 0x0028b099, 0x002894d4, 0x00287917, 0x00285d64, 0x002841ba, 0x00282619,
    0x00280a81, 0x0027eef2, 0x0027d36c, 0x0027b7ef, 0x00279c7b, 0x00278111, 0x002765af, 0x00274a56,
    0x00272f06, 0x002713be, 0x0026f880, 0x0026dd4b, 0x0026c21e, 0x0026a6fb, 0x00268be0, 0x002670ce,
    0x002655c5, 0x00263ac4, 0x00261fcc, 0x002604dd, 0x0025e9f7, 0x0025cf1a, 0x0025b445, 0x00259979,
    0x00257eb5, 0x002563fb, 0x00254948, 0x00252e9f, 0x002513fe, 0x0024f965, 0x0024ded6, 0x0024c44e,
    0x0024a9cf, 0x00248f59, 0x002474eb, 0x00245a86, 0x00244029, 0x002425d5, 0x00240b89, 0x0023f146,
    0x0023d70b, 0x0023bcd8, 0x0023a2ae, 0x0023888c, 0x00236e72, 0x00235461, 0x00233a58, 0x00232057,
    0x0023065f, 0x0022ec6e, 0x0022d287, 0x0022b8a7, 0x00229ecf, 0x00228500, 0x00226b39, 0x0022517a,
    0x002237c3, 0x00221e15, 0x0022046e, 0x0021ead0, 0x0021d13a, 0x0021b7ac, 0x00219e26, 0x002184a7,
    0x00216b31, 0x002151c3, 0x0021385d, 0x00211f00, 0x002105a9, 0x0020ec5b, 0x0020d315, 0x0020b9d7,
    0x0020a0a1, 0x00208773, 0x00206e4c, 0x0020552e, 0x00203c17, 0x00202308, 0x00200a01, 0x001ff102,
    0x001fd80a, 0x001fbf1b, 0x001fa633, 0x001f8d53, 0x001f747a, 0x001f5baa, 0x001f42e1, 0x001f2a20,
    0x001f1166, 0x001ef8b4, 0x001ee00a, 0x001ec768, 0x001eaecd, 0x001e963a, 0x001e7dae, 0x001e652a,
    0x001e4cad, 0x001e3439, 0x001e1bcb, 0x001e0365, 0x001deb07, 0x001dd2b0, 0x001dba61, 0x001da219,
    0x001d89d9, 0x001d71a0, 0x001d596f, 0x001d4145, 0x001d2922, 0x001d1107, 0x001cf8f3, 0x001ce0e7,
    0x001cc8e2, 0x001cb0e4, 0x001c98ee, 0x001c80ff, 0x001c6917, 0x001c5136, 0x001c395d, 0x001c218b,
    0x001c09c1, 0x001bf1fe, 0x001bda41, 0x001bc28c, 0x001baadf, 0x001b9338, 0x001b7b99, 0x001b6401,
    0x001b4c70, 0x001b34e6, 0x001b1d63, 0x001b05e8, 0x001aee73, 0x001ad706, 0x001abfa0, 0x001aa840,
    0x001a90e8, 0x001a7997, 0x001a624d, 0x001a4b0a, 0x001a33ce, 0x001a1c99, 0x001a056a, 0x0019ee43,
    0x0019d723, 0x0019c00a, 0x0019a8f8, 0x001991ec, 0x00197ae8, 0x001963ea, 0x00194cf3, 0x00193604,
    0x00191f1b, 0x00190838, 0x0018f15d, 0x0018da89, 0x0018c3bb, 0x0018acf4, 0x00189634, 0x00187f7b,
    0x001868c8, 0x0018521c, 0x00183b77, 0x001824d9, 0x00180e42, 0x0017f7b1, 0x0017e126, 0x0017caa3,
    0x0017b426, 0x00179db0, 0x00178740, 0x001770d8, 0x00175a75, 0x0017441a, 0x00172dc5, 0x00171776,
    0x0017012e, 0x0016eaed, 0x0016d4b2, 0x0016be7e, 0x0016a850, 0x00169229, 0x00167c08, 0x001665ee,
    0x00164fdb, 0x001639cd, 0x001623c7, 0x00160dc6, 0x0015f7cd, 0x0015e1d9, 0x0015cbec, 0x0015b606,
    0x0015a026, 0x00158a4c, 0x00157478, 0x00155eab, 0x001548e5, 0x00153324, 0x00151d6a, 0x001507b7,
    0x0014f209, 0x0014dc62, 0x0014c6c2, 0x0014b127, 0x00149b93, 0x00148605, 0x0014707d, 0x00145afc,
    0x00144581, 0x0014300c, 0x00141a9d, 0x00140534, 0x0013efd2, 0x0013da76, 0x0013c520, 0x0013afd0,
    0x00139a86, 0x00138542, 0x00137005, 0x00135acd, 0x0013459c, 0x00133071, 0x00131b4c, 0x0013062d,
    0x0012f114, 0x0012dc01, 0x0012c6f4, 0x0012b1ed, 0x00129cec, 0x001287f1, 0x001272fc, 0x00125e0e,
    0x00124925, 0x00123442, 0x00121f65, 0x00120a8e, 0x0011f5bd, 0x0011e0f2, 0x0011cc2d, 0x0011b76d,
    0x0011a2b4, 0x00118e00, 0x00117953, 0x001164ab, 0x00115009, 0x00113b6d, 0x001126d7, 0x00111247,
    0x0010fdbc, 0x0010e937, 0x0010d4b9, 0x0010c03f, 0x0010abcc, 0x0010975f, 0x001082f7, 0x00106e95,
    0x00105a39, 0x001045e2, 0x00103191, 0x00101d46, 0x00100901, 0x000ff4c1, 0x000fe087, 0x000fcc53,
    0x000fb824, 0x000fa3fb, 0x000f8fd8, 0x000f7bba, 0x000f67a2, 0x000f5390, 0x000f3f83, 0x000f2b7c,
    0x000f177a, 0x000f037e, 0x000eef88, 0x000edb97, 0x000ec7ab, 0x000eb3c6, 0x000e9fe5, 0x000e8c0b,
    0x000e7836, 0x000e6466, 0x000e509c, 0x000e3cd7, 0x000e2918, 0x000e155e, 0x000e01aa, 0x000dedfb,
    0x000dda52, 0x000dc6ae, 0x000db310, 0x000d9f77, 0x000d8be3, 0x000d7855, 0x000d64cc, 0x000d5149,
    0x000d3dcb, 0x000d2a53, 0x000d16df, 0x000d0371, 0x000cf009, 0x000cdca6, 0x000cc948, 0x000cb5ef,
    0x000ca29c, 0x000c8f4e, 0x000c7c06, 0x000c68c2, 0x000c5584, 0x000c424b, 0x000c2f18, 0x000c1bea,
    0x000c08c1, 0x000bf59d, 0x000be27e, 0x000bcf65, 0x000bbc51, 0x000ba942, 0x000b9638, 0x000b8334,
    0x000b7034, 0x000b5d3a, 0x000b4a45, 0x000b3755, 0x000b246b, 0x000b1185, 0x000afea5, 0x000aebc9,
    0x000ad8f3, 0x000ac622, 0x000ab356, 0x000aa08f, 0x000a8dcd, 0x000a7b10, 0x000a6859, 0x000a55a6,
    0x000a42f9, 0x000a3050, 0x000a1dac, 0x000a0b0e, 0x0009f874, 0x0009e5e0, 0x0009d351, 0x0009c0c6,
    0x0009ae41, 0x00099bc0, 0x00098945, 0x000976ce, 0x0009645c, 0x000951f0, 0x00093f88, 0x00092d25,
    0x00091ac7, 0x0009086e, 0x0008f61a, 0x0008e3cb, 0x0008d181, 0x0008bf3b, 0x0008acfb, 0x00089abf,
    0x00088889, 0x00087657, 0x0008642a, 0x00085201, 0x00083fde, 0x00082dbf, 0x00081ba6, 0x00080991,
    0x0007f781, 0x0007e575, 0x0007d36f, 0x0007c16d, 0x0007af70, 0x00079d78, 0x00078b84, 0x00077995,
    0x000767ab, 0x000755c6, 0x000743e6, 0x0007320a, 0x00072033, 0x00070e60, 0x0006fc93, 0x0006eaca,
    0x0006d905, 0x0006c746, 0x0006b58b, 0x0006a3d4, 0x00069223, 0x00068076, 0x00066ecd, 0x00065d2a,
    0x00064b8b, 0x000639f0, 0x0006285a, 0x000616c9, 0x0006053c, 0x0005f3b4, 0x0005e231, 0x0005d0b2,
    0x0005bf37, 0x0005adc2, 0x00059c50, 0x00058ae4, 0x0005797c, 0x00056818, 0x000556b9, 0x0005455e,
    0x00053408, 0x000522b7, 0x0005116a, 0x00050021, 0x0004eedd, 0x0004dd9e, 0x0004cc63, 0x0004bb2c,
    0x0004a9fa, 0x000498cc, 0x000487a3, 0x0004767e, 0x0004655e, 0x00045442, 0x0004432a, 0x00043217,
    0x00042108, 0x00040ffe, 0x0003fef8, 0x0003edf6, 0x0003dcf9, 0x0003cc01, 0x0003bb0c, 0x0003aa1c,
    0x00039930, 0x00038849, 0x00037766, 0x00036687, 0x000355ad, 0x000344d7, 0x00033405, 0x00032338,
    0x0003126f, 0x000301aa, 0x0002f0e9, 0x0002e02d, 0x0002cf75, 0x0002bec1, 0x0002ae12, 0x00029d67,
    0x00028cc0, 0x00027c1d, 0x00026b7f, 0x00025ae4, 0x00024a4e, 0x000239bd, 0x0002292f, 0x000218a6,
    0x00020821, 0x0001f7a0, 0x0001e723, 0x0001d6aa, 0x0001c636, 0x0001b5c5, 0x0001a559, 0x000194f1,
    0x0001848e, 0x0001742e, 0x000163d3, 0x0001537b, 0x00014328, 0x000132d9, 0x0001228e, 0x00011247,
    0x00010204, 0x000f1c5, 0x000e18b, 0x000d154, 0x000c122, 0x000b0f3, 0x000a0c9, 0x00090a3,
    0x0008081, 0x0007062, 0x0006048, 0x0005032, 0x0004020, 0x0003012, 0x0002008, 0x0001002,
    0x00000000,
];

/// x 的引擎近似倒数（FUN_6f053ff0 汇编逐指令转录；stream_vm 同源）。
fn recip_approx(x: u32) -> u32 {
    let mant = x & 0x7f_ffff;
    let idx = (mant >> 13) as usize;
    let a = RECIP_TABLE[idx];
    let b = RECIP_TABLE[idx + 1];
    let m19 = mant.wrapping_shl(19);
    let c = ((((m19 >> 13) | m19) >> 13) | m19) as u32;
    let high = ((a.wrapping_sub(b)) as u32).wrapping_mul(c) >> 16 >> 16;
    let mut edi = a.wrapping_sub(high).wrapping_sub(x & 0x7f80_0000);
    edi = edi.wrapping_add(0x7e80_0000);
    let ebx = (x & 0x8000_0000) | edi;
    let mask = (!(((edi.wrapping_add(0xff80_0000)) as i32) >> 31)) as u32;
    mask & ebx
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

// ===== native 注册面 =====

/// 拒因文案（具名条目与通用回落共用；测试断言锚）。
pub const WHAT_WORLD_FRAME: &str =
    "世界帧执行域管辖（GameTick 泵/定时器四族/触发器域——E-0231）：独立执行域不接主世界帧";
/// 触发器对象域（E-0211 增补M）=世界帧执行域（tick_exec）分派面。
pub const WHAT_TRIGGER_DOMAIN: &str = "触发器对象域（E-0211 增补M）归属世界帧执行域：独立域不分派";
/// 单位/战斗/命令红线（无体级证据，禁实现）。
pub const WHAT_UNIT_REDLINE: &str = "单位/战斗/命令域无体级证据（战斗/寻路/AI/移动红线——禁实现）";
/// 槽23 共享销毁链体未转录（FUN_6f0385d0）。
pub const WHAT_DESTROY_BODY: &str = "槽23 共享销毁链体未转录（FUN_6f0385d0）";
/// elapsed 计算体未取（FUN_6f2148d0）。
pub const WHAT_ELAPSED_BODY: &str = "elapsed 计算体未取（FUN_6f2148d0）";
/// 通用回落：表内名但不在独立域闭合法面。
pub const WHAT_NOT_IN_SURFACE: &str =
    "不在独立域闭包 native 面（引擎表 fn 在档，体未取证/未转录——E-0211 面2 静态契约）";

/// Convert* 恒等族块界（增补T：块界内 44 体全 `return param_1`）。
pub const CONVERT_BLOCK_LO: u32 = 0x6f1d_b6d0;
/// 块尾开区间（0x6f1db9f0=CopySaveGame，非本族）。
pub const CONVERT_BLOCK_HI: u32 = 0x6f1d_b9f0;

/// 恒等族 44 名（按 VA 升序——块内 0x10 对齐；机械提取自 NATIVE_TABLE
/// fn_va∈块界行集，sig 全 `(I)H*;`）。
const CONVERT_IDENTITY_NAMES: &[&str] = &[
    "ConvertAIDifficulty",
    "ConvertAllianceType",
    "ConvertAttackType",
    "ConvertBlendMode",
    "ConvertCameraField",
    "ConvertDamageType",
    "ConvertDialogEvent",
    "ConvertEffectType",
    "ConvertFGameState",
    "ConvertFogState",
    "ConvertGameDifficulty",
    "ConvertGameEvent",
    "ConvertGameSpeed",
    "ConvertGameType",
    "ConvertIGameState",
    "ConvertItemType",
    "ConvertLimitOp",
    "ConvertMapControl",
    "ConvertMapDensity",
    "ConvertMapFlag",
    "ConvertMapSetting",
    "ConvertMapVisibility",
    "ConvertPathingType",
    "ConvertPlacement",
    "ConvertPlayerColor",
    "ConvertPlayerEvent",
    "ConvertPlayerGameResult",
    "ConvertPlayerScore",
    "ConvertPlayerSlotState",
    "ConvertPlayerState",
    "ConvertPlayerUnitEvent",
    "ConvertRace",
    "ConvertRacePref",
    "ConvertRarityControl",
    "ConvertSoundType",
    "ConvertStartLocPrio",
    "ConvertTexMapFlags",
    "ConvertUnitEvent",
    "ConvertUnitState",
    "ConvertUnitType",
    "ConvertVersion",
    "ConvertVolumeGroup",
    "ConvertWeaponType",
    "ConvertWidgetEvent",
];

/// native 实现分派臂。
enum NativeImpl {
    GetHandleId,
    ConvertIdentity,
    CreateGroup,
    Player,
    SetMapName,
    SetMapDescription,
    SetPlayers,
    SetTeams,
    SetGamePlacement,
    DefineStartLocation,
    GetCameraMargin,
    SetCameraBounds,
    SetDayNightModels,
    SetMapMusic,
    /// 具名结构化拒（what+真锚）。
    Unsupported(&'static str),
}

/// 注册面条目（argc/返回槽型=NATIVE_TABLE sig 机械解析同值；va=表 fn_va）。
pub struct NativeSpec {
    name: &'static str,
    argc: u8,
    /// 返回槽型（0=V nothing）。
    ret: u8,
    va: u32,
    imp: NativeImpl,
}

/// 具名注册面（恒等族另表；线性查——策展子集无热径）。
static MAIN_NATIVES: &[NativeSpec] = &[
    NativeSpec {
        name: "CreateGroup",
        argc: 0,
        ret: slot_kind::HANDLE,
        va: 0x6f1d_e080,
        imp: NativeImpl::CreateGroup,
    },
    NativeSpec {
        name: "CreateTimer",
        argc: 0,
        ret: slot_kind::HANDLE,
        va: 0x6f1d_eab0,
        imp: NativeImpl::Unsupported(WHAT_WORLD_FRAME),
    },
    NativeSpec {
        name: "CreateTrigger",
        argc: 0,
        ret: slot_kind::HANDLE,
        va: 0x6f1d_eda0,
        imp: NativeImpl::Unsupported(WHAT_TRIGGER_DOMAIN),
    },
    NativeSpec {
        name: "CreateUnit",
        argc: 5,
        ret: slot_kind::HANDLE,
        va: 0x6f1d_eef0,
        imp: NativeImpl::Unsupported(WHAT_UNIT_REDLINE),
    },
    NativeSpec {
        name: "DefineStartLocation",
        argc: 3,
        ret: 0,
        va: 0x6f1d_f300,
        imp: NativeImpl::DefineStartLocation,
    },
    NativeSpec {
        name: "DestroyTimer",
        argc: 1,
        ret: 0,
        va: 0x6f1d_f790,
        imp: NativeImpl::Unsupported(WHAT_DESTROY_BODY),
    },
    NativeSpec {
        name: "GetCameraMargin",
        argc: 1,
        ret: slot_kind::REAL,
        va: 0x6f1e_1a20,
        imp: NativeImpl::GetCameraMargin,
    },
    NativeSpec {
        name: "GetExpiredTimer",
        argc: 0,
        ret: slot_kind::HANDLE,
        va: 0x6f1e_2410,
        imp: NativeImpl::Unsupported(WHAT_WORLD_FRAME),
    },
    NativeSpec {
        name: "GetHandleId",
        argc: 1,
        ret: slot_kind::INTEGER,
        va: 0x6f1e_27a0,
        imp: NativeImpl::GetHandleId,
    },
    NativeSpec {
        name: "IssueImmediateOrder",
        argc: 2,
        ret: slot_kind::BOOLEAN,
        va: 0x6f1e_9080,
        imp: NativeImpl::Unsupported(WHAT_UNIT_REDLINE),
    },
    NativeSpec {
        name: "Player",
        argc: 1,
        ret: slot_kind::HANDLE,
        va: 0x6f1f_1e70,
        imp: NativeImpl::Player,
    },
    NativeSpec {
        name: "SetCameraBounds",
        argc: 8,
        ret: 0,
        va: 0x6f1f_4090,
        imp: NativeImpl::SetCameraBounds,
    },
    NativeSpec {
        name: "SetDayNightModels",
        argc: 2,
        ret: 0,
        va: 0x6f1f_4940,
        imp: NativeImpl::SetDayNightModels,
    },
    NativeSpec {
        name: "SetGamePlacement",
        argc: 1,
        ret: 0,
        va: 0x6f1f_56a0,
        imp: NativeImpl::SetGamePlacement,
    },
    NativeSpec {
        name: "SetMapDescription",
        argc: 1,
        ret: 0,
        va: 0x6f1f_5e90,
        imp: NativeImpl::SetMapDescription,
    },
    NativeSpec {
        name: "SetMapMusic",
        argc: 3,
        ret: 0,
        va: 0x6f1f_5ef0,
        imp: NativeImpl::SetMapMusic,
    },
    NativeSpec {
        name: "SetMapName",
        argc: 1,
        ret: 0,
        va: 0x6f1f_5f20,
        imp: NativeImpl::SetMapName,
    },
    NativeSpec {
        name: "SetPlayers",
        argc: 1,
        ret: 0,
        va: 0x6f1f_64a0,
        imp: NativeImpl::SetPlayers,
    },
    NativeSpec {
        name: "SetTeams",
        argc: 1,
        ret: 0,
        va: 0x6f1f_6b70,
        imp: NativeImpl::SetTeams,
    },
    NativeSpec {
        name: "TimerGetElapsed",
        argc: 1,
        ret: slot_kind::REAL,
        va: 0x6f1f_8f50,
        imp: NativeImpl::Unsupported(WHAT_ELAPSED_BODY),
    },
    NativeSpec {
        name: "TimerStart",
        argc: 4,
        ret: 0,
        va: 0x6f1f_8fe0,
        imp: NativeImpl::Unsupported(WHAT_WORLD_FRAME),
    },
    NativeSpec {
        name: "TriggerAddAction",
        argc: 2,
        ret: slot_kind::HANDLE,
        va: 0x6f1f_9010,
        imp: NativeImpl::Unsupported(WHAT_TRIGGER_DOMAIN),
    },
    NativeSpec {
        name: "TriggerRegisterTimerEvent",
        argc: 3,
        ret: slot_kind::HANDLE,
        va: 0x6f1f_9d60,
        imp: NativeImpl::Unsupported(WHAT_WORLD_FRAME),
    },
];

/// 恒等族共用条目（argc/ret=sig 全表 `(I)H*;` 同值；va=块首）。
static CONVERT_SPEC: NativeSpec = NativeSpec {
    name: "Convert*",
    argc: 1,
    ret: slot_kind::HANDLE,
    va: CONVERT_BLOCK_LO,
    imp: NativeImpl::ConvertIdentity,
};

/// 按名查注册面（恒等族名单优先，后具名表）。
pub fn native_spec(name: &str) -> Option<&'static NativeSpec> {
    if CONVERT_IDENTITY_NAMES.contains(&name) {
        return Some(&CONVERT_SPEC);
    }
    MAIN_NATIVES.iter().find(|s| s.name == name)
}

// ===== config/main 体面状态域（增补V；tick_exec 同源转录） =====

/// 起始位置记录（FUN_6f1cd480 体：x@+0xac/y@+0xb0/已定义旗@+0xd0=1）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StartLocationRecord {
    pub x: f32,
    pub y: f32,
    /// `[base+0xd0]=1`（DefineStartLocation 写 1）。
    pub defined: bool,
}

/// 会话宿主单例 `DAT_6fbe4238` 产品面（五体共域定谳的记录承载）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct MapHostState {
    /// host+0x44 dword（SetPlayers 直写）。
    pub players: Option<i32>,
    /// host+0x98 队伍数组子域计数（SetTeams 重定尺寸器）。
    pub teams: Option<i32>,
    /// 地图信息对象+0x48 **byte**（SetGamePlacement 低 8 位承载）。
    pub placement: Option<i32>,
    /// 地图信息对象+0x4（SetMapName 串 id setter——产品=实参串 id 原样）。
    pub name_id: Option<i32>,
    /// 地图信息对象+0x10（SetMapDescription）。
    pub description_id: Option<i32>,
    /// 起始位置记录表（无界检查如实：产品=BTreeMap 任意 index）。
    pub start_locations: BTreeMap<i32, StartLocationRecord>,
}

/// GetCameraMargin 偏好输入（运行期用户配置=显式输入，缺省 0）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CameraMarginsPrefs {
    /// 键 "left"（t=0）。
    pub left: Option<i32>,
    /// 键 "right"（t=1）。
    pub right: Option<i32>,
    /// 键 "top"（t=2）。
    pub top: Option<i32>,
    /// 键 "bottom"（t=3）。
    pub bottom: Option<i32>,
}

impl CameraMarginsPrefs {
    /// GetCameraMargin(t)（0x6f1e1a20：四臂跳表→偏好 int 缺省 0→×128.0f；
    /// t>3 default 臂 EAX 已清零→0.0）。
    pub fn margin(self, margin_type: i32) -> f32 {
        let v = match margin_type {
            0 => self.left,
            1 => self.right,
            2 => self.top,
            3 => self.bottom,
            _ => Some(0),
        }
        .unwrap_or(0);
        (v as f32) * 128.0
    }
}

/// SetMapMusic 记录（fadeRate 位型：random≠0→CMOVNZ -1；否则=实参位型）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapMusicState {
    pub music_id: i32,
    /// random 位。
    pub random: bool,
    /// fadeRate 位型直写值。
    pub fade_bits: u32,
}

/// 呈现域记录面（SetDayNightModels/SetMapMusic/SetCameraBounds——引擎深层
/// 域不建模=记录面沿守）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PresentationState {
    pub day_model_id: Option<i32>,
    pub night_model_id: Option<i32>,
    pub music: Option<MapMusicState>,
    /// SetCameraBounds 8 输入浮点（四角变换=运行期角度矩阵，静态不可折算）。
    pub camera_bounds: Option<[f32; 8]>,
}

// ===== 执行帧/解释器 =====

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
    fn boundary_frame() -> Frame {
        Frame {
            arg_stack: Vec::new(),
            locals: BTreeMap::new(),
            boundary: true,
        }
    }

    fn call_frame() -> Frame {
        Frame {
            arg_stack: Vec::new(),
            locals: BTreeMap::new(),
            boundary: false,
        }
    }
}

/// 单条指令（双字解码：word0 先、word1 后；与装载遍取指序同形）。
#[derive(Debug, Clone, Copy)]
struct Instr {
    op: u8,
    a: u8,
    b: u8,
    c: u8,
    imm: u32,
}

impl Instr {
    fn decode(word0: u32, word1: u32) -> Instr {
        Instr {
            op: (word0 >> 24) as u8,
            a: ((word0 >> 16) & 0xff) as u8,
            b: ((word0 >> 8) & 0xff) as u8,
            c: (word0 & 0xff) as u8,
            imm: word1,
        }
    }
}

/// 独立域执行的最小解释器（槽数组 256/pc=字下标/帧栈；op 预算=派发条数）。
struct Vm<'a> {
    program: &'a VmProgram<'a>,
    domain: &'a mut VmExecDomain,
    slots: Vec<Slot>,
    pc: usize,
    dispatched: u32,
    frames: Vec<Frame>,
}

impl<'a> Vm<'a> {
    fn new(program: &'a VmProgram<'a>, domain: &'a mut VmExecDomain, entry_word: usize) -> Self {
        Vm {
            program,
            domain,
            slots: vec![zero_slot(); 256],
            pc: entry_word,
            dispatched: 0,
            frames: vec![Frame::boundary_frame()],
        }
    }

    fn fetch(&mut self) -> Result<Instr, VmError> {
        let pair = self
            .program
            .words
            .get(self.pc..self.pc + 2)
            .and_then(|p| p.split_first().map(|(a, rest)| (*a, rest[0])));
        match pair {
            Some((w0, w1)) => {
                self.pc += 2;
                Ok(Instr::decode(w0, w1))
            }
            None => Err(VmError::Truncated { word: self.pc }),
        }
    }

    fn jump_to(&mut self, slot: u32) -> Result<(), VmError> {
        match self
            .program
            .jump_table
            .get(slot as usize)
            .copied()
            .flatten()
        {
            Some(word) => {
                self.pc = word;
                Ok(())
            }
            None => Err(VmError::JumpTargetMissing { slot }),
        }
    }

    fn exit(&self, code: u32, return_value: Option<i32>) -> VmExit {
        VmExit {
            code,
            return_value,
            dispatched: self.dispatched,
        }
    }

    fn name_of(&self, symref: u32) -> Option<&str> {
        self.program
            .symbol_names
            .get(symref as usize)
            .map(|s| s.as_str())
    }

    /// 串槽 id→内容（字面量域=symref 侧表、运行期域=域串堆；增补R）。
    fn string_text(&self, id: i32) -> Option<String> {
        if id >= RUNTIME_STRING_BASE {
            self.domain.strings.get(id).map(str::to_string)
        } else {
            self.name_of(id as u32).map(str::to_string)
        }
    }

    fn run(mut self, op_limit: u32) -> Result<VmExit, VmError> {
        loop {
            if self.dispatched >= op_limit {
                return Ok(self.exit(EXIT_OP_LIMIT, None));
            }
            let i = self.fetch()?;
            self.dispatched += 1;
            let (a, b, c) = (i.a as usize, i.b as usize, i.c as usize);
            let (kb, vb) = (self.slots[b].kind, self.slots[b].value);
            let (kc, vc) = (self.slots[c].kind, self.slots[c].value);
            match i.op {
                OP_END => return Err(VmError::EndInStream { word: self.pc - 2 }),
                OP_LITERAL => {
                    // 字面量装槽：slot[a]={型=b, 值=word1}（串型=symref 直载）。
                    self.slots[a] = Slot {
                        kind: i.b,
                        value: i.imm as i32,
                    };
                }
                OP_COPY => self.slots[a] = self.slots[b],
                OP_BOOL_AND => self.slots[a] = bool_slot(vb != 0 && vc != 0),
                OP_BOOL_OR => self.slots[a] = bool_slot(vb != 0 || vc != 0),
                OP_EQ | OP_NE => {
                    // ==/!=：按 kind[b] 分派（real=容差 0.001f/串=id 等价/
                    // boolean=非零等价/其余=整值直比）。
                    let eq = match kb {
                        slot_kind::REAL => {
                            let (fb, fc) = (f32::from_bits(vb as u32), f32::from_bits(vc as u32));
                            (fb - fc).abs() < REAL_EQ_EPSILON
                        }
                        slot_kind::STRING => vb == vc,
                        slot_kind::BOOLEAN => (vb != 0) == (vc != 0),
                        _ => vb == vc,
                    };
                    self.slots[a] = bool_slot(if i.op == OP_EQ { eq } else { !eq });
                }
                OP_LE | OP_GE | OP_LT | OP_GT => {
                    // <=/>=/</>：kind[b]==4 整比，否则浮直比。
                    let res = if kb == slot_kind::INTEGER {
                        match i.op {
                            OP_LE => vb <= vc,
                            OP_GE => vc <= vb,
                            OP_LT => vb < vc,
                            _ => vc < vb,
                        }
                    } else {
                        let (fb, fc) = (f32::from_bits(vb as u32), f32::from_bits(vc as u32));
                        match i.op {
                            OP_LE => fb <= fc,
                            OP_GE => fc <= fb,
                            OP_LT => fb < fc,
                            _ => fc < fb,
                        }
                    };
                    self.slots[a] = bool_slot(res);
                }
                OP_ADD => {
                    // 加：kind[b]∈{4,5} 按 kind[c]（4=整加/5=软加=IEEE 同
                    // 语义）；6+6=串拼接（字面量域优先+串堆 intern——增补R）；
                    // 余=不存。
                    if kb == slot_kind::INTEGER || kb == slot_kind::REAL {
                        match kc {
                            slot_kind::INTEGER => {
                                self.slots[a] = Slot {
                                    kind: kb,
                                    value: vc.wrapping_add(vb),
                                };
                            }
                            slot_kind::REAL => {
                                self.slots[a] = Slot {
                                    kind: kb,
                                    value: (f32::from_bits(vb as u32) + f32::from_bits(vc as u32))
                                        .to_bits()
                                        as i32,
                                };
                            }
                            _ => {}
                        }
                    } else if kb == slot_kind::STRING && kc == slot_kind::STRING {
                        let b_text = self.string_text(vb);
                        let c_text = self.string_text(vc);
                        let (Some(b_text), Some(c_text)) = (b_text, c_text) else {
                            return Err(VmError::UnresolvedSymbol {
                                op: i.op,
                                symref: a as u32,
                            });
                        };
                        let combined = format!("{b_text}{c_text}");
                        let literal = self
                            .program
                            .symbol_names
                            .iter()
                            .position(|n| n == &combined)
                            .map(|idx| idx as i32);
                        let id = literal.unwrap_or_else(|| self.domain.strings.intern(&combined));
                        self.slots[a] = Slot {
                            kind: slot_kind::STRING,
                            value: id,
                        };
                    }
                }
                OP_SUB => match kc {
                    // 减：按 kind[c]（4=整减/5=软减=符号翻转后软加）；余=不存。
                    slot_kind::INTEGER => {
                        self.slots[a] = Slot {
                            kind: kb,
                            value: vb.wrapping_sub(vc),
                        };
                    }
                    slot_kind::REAL => {
                        self.slots[a] = Slot {
                            kind: kb,
                            value: (f32::from_bits(vb as u32) - f32::from_bits(vc as u32)).to_bits()
                                as i32,
                        };
                    }
                    _ => {}
                },
                OP_MUL => {
                    // 乘：4=整乘/5=软乘/余=值 0（结果型恒=kind[b]）。
                    let value = match kc {
                        slot_kind::INTEGER => vb.wrapping_mul(vc),
                        slot_kind::REAL => {
                            (f32::from_bits(vb as u32) * f32::from_bits(vc as u32)).to_bits() as i32
                        }
                        _ => 0,
                    };
                    self.slots[a] = Slot { kind: kb, value };
                }
                OP_DIV => {
                    // 除：4=除数 0→返回码 7；5=除数 0.0→7，位同→恰 1.0f，
                    // 否则 b×近似倒数(c)（表法位保留——增补N）；余=值 0。
                    let value = match kc {
                        slot_kind::INTEGER => {
                            if vc == 0 {
                                return Ok(self.exit(EXIT_DIV_BY_ZERO, None));
                            }
                            vb.wrapping_div(vc)
                        }
                        slot_kind::REAL => {
                            if f32::from_bits(vc as u32) == 0.0f32 {
                                return Ok(self.exit(EXIT_DIV_BY_ZERO, None));
                            }
                            if vb == vc {
                                0x3f80_0000u32 as i32
                            } else {
                                let r = recip_approx(vc as u32);
                                (f32::from_bits(vb as u32) * f32::from_bits(r)).to_bits() as i32
                            }
                        }
                        _ => 0,
                    };
                    self.slots[a] = Slot { kind: kb, value };
                }
                OP_MOD => {
                    // 模：仅整型且模数非 0；余（含模数 0）=值 0（与除零不
                    // 对称——如实转录）。
                    let value = if kc == slot_kind::INTEGER && vc != 0 {
                        vb.wrapping_rem(vc)
                    } else {
                        0
                    };
                    self.slots[a] = Slot { kind: kb, value };
                }
                OP_NEG => {
                    // 取负（a 槽原位）：4=负/5=符号位异或。
                    let s = self.slots[a];
                    let value = match s.kind {
                        slot_kind::INTEGER => s.value.wrapping_neg(),
                        slot_kind::REAL => (s.value as u32 ^ 0x8000_0000) as i32,
                        _ => s.value,
                    };
                    self.slots[a] = Slot {
                        kind: s.kind,
                        value,
                    };
                }
                OP_NOT => {
                    // 逻辑非（a 槽原位）：值<1→1（型不动）。
                    let s = self.slots[a];
                    self.slots[a] = Slot {
                        kind: s.kind,
                        value: i32::from(s.value < 1),
                    };
                }
                OP_RETURN => {
                    // 返回：边界帧→整次运行完成（返回值=槽 0）；否则弹帧+
                    // 自调用方栈弹返回地址槽→pc=值（增补L）。
                    let boundary = self.frames.last().is_some_and(|f| f.boundary);
                    if boundary {
                        return Ok(self.exit(EXIT_COMPLETED, Some(self.slots[0].value)));
                    }
                    self.frames.pop();
                    let ret = match self.frames.last_mut() {
                        Some(caller) => caller.arg_stack.pop(),
                        None => return Ok(self.exit(EXIT_COMPLETED, Some(self.slots[0].value))),
                    };
                    match ret {
                        Some(slot) => {
                            self.pc = slot.value as usize;
                        }
                        None => return Ok(self.exit(EXIT_COMPLETED, Some(self.slots[0].value))),
                    }
                }
                OP_JNZ => {
                    if self.slots[a].value != 0 {
                        self.jump_to(i.imm)?;
                    }
                }
                OP_JZ => {
                    if self.slots[a].value == 0 {
                        self.jump_to(i.imm)?;
                    }
                }
                OP_JMP_CASE2 | OP_JMP => self.jump_to(i.imm)?,
                OP_DECL_LOCAL | OP_DECL_ARRAY | OP_DECL_GLOBAL => {
                    // 变量声明：{a=声明型, word1=symref}；未初始化直至写。
                    // 局部落当前帧表；全局落域全局表。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let cell = VarCell {
                        kind: i.a,
                        value: 0,
                        initialized: false,
                        array: None,
                    };
                    if i.op == OP_DECL_GLOBAL {
                        self.domain.globals.insert(name, cell);
                    } else {
                        let Some(frame) = self.frames.last_mut() else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        frame.locals.insert(name, cell);
                    }
                }
                OP_DECL_PARAM => {
                    // 形参声明：{a=型, b=栈距, imm=symref}；值=调用方帧实参栈
                    // `[depth−b]`（返回地址槽在栈顶故 b 含其计数）；声明落
                    // 当前帧局部表（初始化=真）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let n = self.frames.len();
                    let value = if n >= 2 {
                        let caller = &self.frames[n - 2];
                        let idx = caller.arg_stack.len().wrapping_sub(b);
                        match caller.arg_stack.get(idx) {
                            Some(slot) => slot.value,
                            None => return Ok(self.exit(EXIT_ERROR, None)),
                        }
                    } else {
                        return Ok(self.exit(EXIT_ERROR, None));
                    };
                    let Some(frame) = self.frames.last_mut() else {
                        return Ok(self.exit(EXIT_ERROR, None));
                    };
                    frame.locals.insert(
                        name,
                        VarCell {
                            kind: i.a,
                            value,
                            initialized: true,
                            array: None,
                        },
                    );
                }
                OP_POP_ARGS => {
                    // 弹 a 个实参（当前帧实参栈截断——0x16 恢复后调用方自清）。
                    let Some(frame) = self.frames.last_mut() else {
                        return Ok(self.exit(EXIT_ERROR, None));
                    };
                    let keep = frame.arg_stack.len().saturating_sub(a);
                    frame.arg_stack.truncate(keep);
                }
                OP_VAR_READ => {
                    // 变量读：局部优先全局回落；未初始化/名不在任一表→码 6。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let cell = self
                        .frames
                        .last()
                        .and_then(|f| f.locals.get(&name))
                        .or_else(|| self.domain.globals.get(&name))
                        .cloned();
                    match cell {
                        Some(cell) if cell.initialized => {
                            self.slots[a] = Slot {
                                kind: i.b,
                                value: cell.value,
                            };
                        }
                        _ => return Ok(self.exit(EXIT_ERROR, None)),
                    }
                }
                OP_VAR_WRITE => {
                    // 变量写：node←slot a 值（局部先查，未在局部=全局）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let value = self.slots[a].value;
                    let in_locals = self
                        .frames
                        .last()
                        .is_some_and(|f| f.locals.contains_key(&name));
                    if in_locals {
                        let Some(frame) = self.frames.last_mut() else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        let Some(cell) = frame.locals.get_mut(&name) else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        cell.value = value;
                        cell.initialized = true;
                    } else {
                        let cell = self.domain.globals.entry(name).or_insert_with(|| VarCell {
                            kind: 0,
                            value: 0,
                            initialized: false,
                            array: None,
                        });
                        cell.value = value;
                        cell.initialized = true;
                    }
                }
                OP_ARRAY_READ => {
                    // 数组元素读：symref→变量双查；存储 null→值 0；越界→0；
                    // slot[a]={型=c, 值}（增补O）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let cell = self
                        .frames
                        .last()
                        .and_then(|f| f.locals.get(&name))
                        .or_else(|| self.domain.globals.get(&name));
                    let value = match cell {
                        Some(cell) => match &cell.array {
                            Some(arr) => {
                                arr.get(self.slots[b].value as usize).copied().unwrap_or(0)
                            }
                            None => 0,
                        },
                        None => return Ok(self.exit(EXIT_ERROR, None)),
                    };
                    self.slots[a] = Slot { kind: i.c, value };
                }
                OP_ARRAY_WRITE => {
                    // 数组元素写：a=索引槽 b=值槽（J3 摘要勘误后对合形）；
                    // 惰性生长存储（增补O）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let idx = self.slots[a].value as usize;
                    let value = self.slots[b].value;
                    let in_locals = self
                        .frames
                        .last()
                        .is_some_and(|f| f.locals.contains_key(&name));
                    if in_locals {
                        let Some(frame) = self.frames.last_mut() else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        let Some(cell) = frame.locals.get_mut(&name) else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        let arr = cell.array.get_or_insert_with(Vec::new);
                        if idx >= arr.len() {
                            arr.resize(idx + 1, 0);
                        }
                        arr[idx] = value;
                    } else {
                        let cell = self.domain.globals.entry(name).or_insert_with(|| VarCell {
                            kind: 0,
                            value: 0,
                            initialized: false,
                            array: None,
                        });
                        let arr = cell.array.get_or_insert_with(Vec::new);
                        if idx >= arr.len() {
                            arr.resize(idx + 1, 0);
                        }
                        arr[idx] = value;
                    }
                }
                OP_PUSH_ARG => {
                    // 实参压栈（槽 a；型 0=未初始化→码 6）。
                    if self.slots[a].kind == 0 {
                        return Ok(self.exit(EXIT_ERROR, None));
                    }
                    let Some(frame) = self.frames.last_mut() else {
                        return Ok(self.exit(EXIT_ERROR, None));
                    };
                    frame.arg_stack.push(self.slots[a]);
                }
                OP_POP_ARG => {
                    // 形参出栈到槽 a（当前帧循环栈）。
                    let popped = self.frames.last_mut().and_then(|f| f.arg_stack.pop());
                    match popped {
                        Some(s) => self.slots[a] = s,
                        None => return Ok(self.exit(EXIT_ERROR, None)),
                    }
                }
                OP_CODE_REF => {
                    // 函数引用装槽：slot[a]={型:3, 值=FuncAddr 进入字}（增补M）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let Some(target) = self
                        .program
                        .funcs
                        .iter()
                        .find(|f| f.name.as_deref() == Some(name.as_str()))
                    else {
                        return Err(VmError::UnknownFunction { name });
                    };
                    self.slots[a] = Slot {
                        kind: slot_kind::CODE,
                        value: target.entry_word as i32,
                    };
                }
                OP_JASS_CALL => {
                    // JASS 函数调用（FUN_6f7f1810 形）：返回地址槽压当前帧
                    // 实参栈；新帧（非边界）入栈；pc=进入字；槽 0=共享返回
                    // 寄存器（增补L）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let Some(target) = self
                        .program
                        .funcs
                        .iter()
                        .find(|f| f.name.as_deref() == Some(name.as_str()))
                    else {
                        return Err(VmError::UnknownFunction { name });
                    };
                    let ret_slot = Slot {
                        kind: 1,
                        value: self.pc as i32,
                    };
                    if let Some(frame) = self.frames.last_mut() {
                        frame.arg_stack.push(ret_slot);
                    }
                    self.frames.push(Frame::call_frame());
                    self.pc = target.entry_word;
                }
                OP_NATIVE_CALL => {
                    // native 调用：word1=symref→名→注册面（argc/返回槽型）；
                    // 实参自栈顶弹 argc 个；返回值→槽 0；无重入排空面
                    // （触发器域不在此分派）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let Some(spec) = native_spec(&name) else {
                        return Err(VmError::NativeUnsupported {
                            name,
                            what: WHAT_NOT_IN_SURFACE,
                            anchor: 0,
                        });
                    };
                    let argc = spec.argc as usize;
                    let arg_source = match self.frames.last_mut() {
                        Some(frame) => &mut frame.arg_stack,
                        None => return Ok(self.exit(EXIT_ERROR, None)),
                    };
                    let start = arg_source.len().saturating_sub(argc);
                    let args: Vec<Slot> = arg_source.split_off(start);
                    let value = match spec.imp {
                        NativeImpl::Unsupported(what) => {
                            return Err(VmError::NativeUnsupported {
                                name: spec.name.to_string(),
                                what,
                                anchor: spec.va,
                            });
                        }
                        // FUN_6f1e27a0→FUN_6f1e6ec0=`return param_1`（恒等）。
                        NativeImpl::GetHandleId => int_arg(&args, 0),
                        // 增补T：块界 44 体全恒等——枚举句柄值=实参整值原样。
                        NativeImpl::ConvertIdentity => int_arg(&args, 0),
                        // 增补U：池对象+注册——产品=GROUP_HANDLE_BASE 起序。
                        NativeImpl::CreateGroup => {
                            let h = self.domain.next_group_handle;
                            self.domain.next_group_handle += 1;
                            h
                        }
                        // 增补V：同槽幂等=基+index 稳定句柄。
                        NativeImpl::Player => PLAYER_HANDLE_BASE.wrapping_add(int_arg(&args, 0)),
                        NativeImpl::SetMapName => {
                            self.domain.map_host.name_id = Some(int_arg(&args, 0));
                            0
                        }
                        NativeImpl::SetMapDescription => {
                            self.domain.map_host.description_id = Some(int_arg(&args, 0));
                            0
                        }
                        NativeImpl::SetPlayers => {
                            self.domain.map_host.players = Some(int_arg(&args, 0));
                            0
                        }
                        NativeImpl::SetTeams => {
                            self.domain.map_host.teams = Some(int_arg(&args, 0));
                            0
                        }
                        NativeImpl::SetGamePlacement => {
                            self.domain.map_host.placement = Some(int_arg(&args, 0) & 0xff);
                            0
                        }
                        NativeImpl::DefineStartLocation => {
                            self.domain.map_host.start_locations.insert(
                                int_arg(&args, 0),
                                StartLocationRecord {
                                    x: real_arg(&args, 1),
                                    y: real_arg(&args, 2),
                                    defined: true,
                                },
                            );
                            0
                        }
                        NativeImpl::GetCameraMargin => {
                            self.domain
                                .camera_margins
                                .margin(int_arg(&args, 0))
                                .to_bits() as i32
                        }
                        NativeImpl::SetCameraBounds => {
                            let mut bounds = [0.0f32; 8];
                            for (k, bv) in bounds.iter_mut().enumerate() {
                                *bv = real_arg(&args, k);
                            }
                            self.domain.presentation.camera_bounds = Some(bounds);
                            0
                        }
                        NativeImpl::SetDayNightModels => {
                            if self.domain.game_ui_alive {
                                self.domain.presentation.day_model_id = Some(int_arg(&args, 0));
                                self.domain.presentation.night_model_id = Some(int_arg(&args, 1));
                            }
                            0
                        }
                        NativeImpl::SetMapMusic => {
                            let random = args.get(1).map(|s| s.value != 0).unwrap_or(false);
                            let fade_bits = if random {
                                0xFFFF_FFFF
                            } else {
                                args.get(2).map(|s| s.value as u32).unwrap_or(0)
                            };
                            self.domain.presentation.music = Some(MapMusicState {
                                music_id: int_arg(&args, 0),
                                random,
                                fade_bits,
                            });
                            0
                        }
                    };
                    self.slots[0] = Slot {
                        kind: spec.ret,
                        value,
                    };
                }
                op if engine_has_arm(op) => {
                    return Err(VmError::UnsupportedOp {
                        op,
                        anchor: FN_INTERPRETER,
                        what: "引擎有臂语义未取证（0x17——stream_vm 同拒）",
                    });
                }
                // 引擎 switch 无该臂=直落空操作（0x03 头/0x04 声明域终止字/
                // 0x09/0x0a type 记录/0x28 跳转槽标记等）。
                _ => {}
            }
        }
    }
}

fn int_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map(|s| s.value).unwrap_or(0)
}

fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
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
