//! `GameMain` 门控体 `0x27fb0` 的启动流程读取。
//!
//! 证据：E-0039（`0x27fb0..0x280d4` 共 73 条指令 292 字节、34 处直接 call、3 处 `ret`；
//! 三条出口 eax 分别为 0 / 0 / 1；单实例用**具名事件** `CreateEventA`；四道闸
//! 归档→版本→渲染→区域语言；主运行段 12 处 call 注册 `war3mapMap.blp/.tga` 与三个
//! 函数指针）。命令行开关的语义来自 Storm 序号族 472/474/476/479（同一份证据）。
//!
//! 边界：只读**结构**与**立即数落点**，不推断被调方的运行期行为；未覆盖的指令字节
//! 形态一律报错（与 E-0035 同一纪律：不跳字节、不猜长度）。

use crate::gamemain::{insn_len, text_span, thunk_symbol, CallSite, EntryError};
use crate::pe::{PeError, PeImage};

/// 门控体起点（E-0035 的 `0x27fb0`）。
pub const GATE_RVA: u32 = 0x27fb0;
/// 门控体字节数：`0x27fb0..0x280d4`，其后即 `CC` 填充。
pub const GATE_BYTES: usize = 0x124;
/// 门控体指令条数。
pub const GATE_INSTRUCTIONS: usize = 73;
/// 门控体内直接 `call` 的处数。
pub const GATE_CALLS: usize = 34;
/// 主运行段起点（初始化成功后的 12 步）。
pub const RUN_RVA: u32 = 0x28064;
/// 主运行段内的 `call` 处数。
pub const RUN_CALLS: usize = 12;
/// 单实例具名事件名（`CreateEventA` 的 `lpName`）。
pub const INSTANCE_EVENT: &str = "Warcraft III Game Application";
/// 启动成功时置位的事件名（`OpenEventA` → `SetEvent`）。
pub const OK_EVENT: &str = "WARCRAFT_III_OK";
/// 注册给 Storm 的应用标题。
pub const APP_TITLE: &str = "Warcraft III (build 52240)";
/// 注册给 Storm 的构建号（`0xcc10` = 52240）。
pub const APP_BUILD: u32 = 0xcc10;
/// 偏好装载选择器 `0x50`（E-0032 的 `Selector::All`）。
pub const PREF_SELECTOR_ALL: u8 = 0x50;
/// 主运行段注册的两张地图预览资源名。
pub const MAP_RESOURCES: [&str; 2] = ["war3mapMap.blp", "war3mapMap.tga"];
/// Storm 命令行选项表 VA（`.rdata`，9 项 × 16B）。
pub const CMDLINE_TABLE_VA: u32 = 0x6f95_2b30;
/// 选项表条目数（`Storm!476(9, table)` 的第一个实参）。
pub const CMDLINE_SLOTS: usize = 9;
/// 选项名按 index 排列。
pub const CMDLINE_NAMES: [&str; CMDLINE_SLOTS] = [
    "d3d",
    "opengl",
    "swtnl",
    "classic",
    "datadir",
    "loadfile",
    "gametype",
    "fullscreen",
    "window",
];

/// 单实例检测（`CreateEventA` + `ERROR_ALREADY_EXISTS`）。
pub const INSTANCE_CHECK_RVA: u32 = 0x155_890;
/// 真正占用事件名。
pub const INSTANCE_CREATE_RVA: u32 = 0x155_880;
/// `OpenEventA`(`WARCRAFT_III_OK`) → `SetEvent` → `CloseHandle`。
pub const OK_SIGNAL_RVA: u32 = 0x02b_490;
/// 致命退出：消息 + 退出码。
pub const FATAL_EXIT_RVA: u32 = 0x0277_c0;
/// 偏好单例（0x50 字节）。
pub const PREFS_STORE_RVA: u32 = 0x023e_00;
/// 偏好按选择器装载。
pub const PREFS_LOAD_RVA: u32 = 0x024b_f0;
/// 归档闸：Allow Local Files + `-datadir` + 开档表。
pub const CHECK_ARCHIVE_RVA: u32 = 0x020e_20;
/// 版本闸：`-classic` + `-loadfile`(`.w3g`) → ROC/TFT 标志。
pub const CHECK_VERSION_RVA: u32 = 0x0294_70;
/// 渲染闸：Gfx 三项注册表 + 命令行后端开关。
pub const CHECK_RENDER_RVA: u32 = 0x027e_20;
/// 末闸：`0x29ab0` + `GetSystemDefaultUILanguage` 中文三支。
pub const CHECK_LOCALE_RVA: u32 = 0x0272_a0;
/// 初始化前的 Storm 命令行表注册 + 解析。
pub const CMDLINE_SETUP_RVA: u32 = 0x0475_d0;
/// 取整数选项（`Storm!472` 的一行包装）。
pub const CMDLINE_INT_RVA: u32 = 0x0475_a0;
/// 取字符串选项（`Storm!474` 的一行包装）。
pub const CMDLINE_STR_RVA: u32 = 0x0475_b0;
/// 语言/回放段：`-gametype` 数值 + `-loadfile` 串。
pub const LOCALE_SETUP_RVA: u32 = 0x027d_d0;
/// 收尾：渲染初始化 + 偏好 `0x48`/`0x10..0x14`。
pub const RENDER_INIT_RVA: u32 = 0x028b_50;

/// Storm 序号：注册选项表（`(count, table)`，`ret 8`）。
pub const STORM_CMDLINE_REGISTER: u32 = 476;
/// Storm 序号：解析 `GetCommandLineA()` 填充选项表。
pub const STORM_CMDLINE_PARSE: u32 = 479;
/// Storm 序号：取整数选项。
pub const STORM_CMDLINE_INT: u32 = 472;
/// Storm 序号：取字符串选项（`(index, buf, cap)`）。
pub const STORM_CMDLINE_STR: u32 = 474;

/// 门控体内 34 处 `call` 的目标序（E-0039 摘要逐项核对过的**位置契约**）。
pub const EXPECTED_CALLS: [u32; GATE_CALLS] = [
    INSTANCE_CHECK_RVA,  // 0
    OK_SIGNAL_RVA,       // 1
    FATAL_EXIT_RVA,      // 2
    INSTANCE_CREATE_RVA, // 3
    0x0012_0652,         // 4  Storm 567
    0x0012_065e,         // 5  Storm 565
    0x0012_0670,         // 6  Storm 460
    0x0012_0658,         // 7  Storm 469
    0x0012_0664,         // 8  Storm 568
    0x0015_5010,         // 9
    0x0015_5830,         // 10 写全局 0x6fbdac04
    CMDLINE_SETUP_RVA,   // 11
    LOCALE_SETUP_RVA,    // 12
    PREFS_STORE_RVA,     // 13
    PREFS_LOAD_RVA,      // 14
    CHECK_ARCHIVE_RVA,   // 15
    CHECK_VERSION_RVA,   // 16
    CHECK_RENDER_RVA,    // 17
    0x0017_5d40,         // 18
    CHECK_LOCALE_RVA,    // 19
    FATAL_EXIT_RVA,      // 20
    0x0002_7660,         // 21 清理
    0x0004_f0d0,         // 22 主运行段
    0x0005_2b40,         // 23
    0x0004_8b20,         // 24
    0x0004_8da0,         // 25
    0x0004_9720,         // 26 war3mapMap.blp
    0x0004_9720,         // 27 war3mapMap.tga
    0x0005_7390,         // 28
    0x0005_7210,         // 29
    0x0005_7b70,         // 30
    0x0002_fbe0,         // 31
    OK_SIGNAL_RVA,       // 32
    RENDER_INIT_RVA,     // 33
];

/// 门控体的阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// 单实例门：检测 → 已在运行则置 OK 事件并退出 0。
    Gate,
    /// 注册命名：占用事件名 + Storm 应用名/构建号/回调 + CRT 初始化。
    Identify,
    /// 初始化与四道闸。
    Init,
    /// 四道闸失败后的清理出口。
    Fail,
    /// 主运行段（成功后 12 步）。
    Run,
}

/// 阶段按 RVA 划分（区间边界即 E-0039 摘要里的指令行）。
pub fn phase_of(rva: u32) -> Phase {
    match rva {
        r if r < 0x27fcd => Phase::Gate,
        r if r < 0x28013 => Phase::Identify,
        r if r < 0x28054 => Phase::Init,
        r if r < 0x28064 => Phase::Fail,
        _ => Phase::Run,
    }
}

/// 一处 `ret` 出口与它的 eax。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exit {
    /// `ret` 指令的 RVA。
    pub rva: u32,
    /// 出口前的 eax 常量（`xor eax,eax` → 0；`mov eax,imm32` → 该值；无从判定 → `None`）。
    pub code: Option<u32>,
}

/// 命令行选项表的一项。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CmdlineOption {
    /// 表里的 `index`（= `0x475a0/0x475b0` 的实参）。
    pub index: u32,
    /// 开关名（命令行写作 `-<name>`）。
    pub name: String,
    /// `flags & 0x20000 != 0`，即该项带一个值。
    pub takes_value: bool,
}

/// 门控体的结构读数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Boot {
    /// 走查覆盖的字节数（应等于 [`GATE_BYTES`]）。
    pub encoded_len: usize,
    /// 走查到的指令条数（应等于 [`GATE_INSTRUCTIONS`]）。
    pub instructions: usize,
    /// 34 处直接调用，按出现顺序。
    pub calls: Vec<CallSite>,
    /// 与 [`Boot::calls`] 一一对应的阶段。
    pub phases: Vec<Phase>,
    /// 3 处出口。
    pub exits: Vec<Exit>,
    /// 单实例事件名。
    pub instance_event: String,
    /// 启动成功时置位的事件名。
    pub ok_event: String,
    /// 注册给 Storm 的应用标题。
    pub app_title: String,
    /// 注册给 Storm 的构建号。
    pub app_build: u32,
    /// 偏好装载选择器。
    pub pref_selector: u8,
    /// 主运行段注册的地图预览资源名。
    pub map_resources: Vec<String>,
    /// 主运行段交给回调表的函数指针（VA）。
    pub registered_code: Vec<u32>,
    /// 命令行选项表（9 项）。
    pub options: Vec<CmdlineOption>,
}

#[derive(Debug)]
pub enum BootError {
    Pe(PeError),
    /// 复用 E-0035 的走查错误（无 `.text` / 越界 / 未覆盖字节）。
    Walk(EntryError),
    /// 形状不符：指令条数 / 字节数 / 调用序与证据不符。
    Shape {
        what: &'static str,
        expected: u32,
        actual: u32,
    },
    /// 第 `index` 处 `call` 的目标与证据不符（位置契约被破坏）。
    CallOrder {
        index: usize,
        expected: u32,
        actual: u32,
    },
    /// 某个锚点（事件名 / 资源名 / 表项）读不出来。
    Missing(&'static str),
}

impl From<PeError> for BootError {
    fn from(err: PeError) -> Self {
        Self::Pe(err)
    }
}

impl From<EntryError> for BootError {
    fn from(err: EntryError) -> Self {
        Self::Walk(err)
    }
}

/// 立即数操作数及其承载方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImmRole {
    /// `push imm`
    Push,
    /// `mov <reg>, imm32`（`reg` 为 0..8 的编码）
    Mov(u8),
    /// `lea <reg>, [imm32]`
    Lea(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Immediate {
    pub rva: u32,
    pub role: ImmRole,
    pub value: u32,
}

/// 单条指令行：(RVA, 长度)。
type Line = (u32, usize);

/// 门控体（或任意函数）的线性走查：遇 `CC CC` 填充即停，未覆盖形态报错。
fn walk(blob: &[u8], base: u32, start: u32, limit: usize) -> Result<Vec<Line>, BootError> {
    let mut pos = start
        .checked_sub(base)
        .map(|v| v as usize)
        .filter(|off| *off < blob.len())
        .ok_or(BootError::Walk(EntryError::EntryOutOfText))?;
    let mut out = Vec::new();
    while pos + 1 < blob.len() && out.len() < limit {
        if blob[pos] == 0xcc && blob[pos + 1] == 0xcc {
            break;
        }
        let Some(len) = insn_len(blob, pos) else {
            return Err(BootError::Walk(EntryError::UnknownOpcode {
                rva: base + pos as u32,
                opcode: blob[pos],
            }));
        };
        out.push((base + pos as u32, len));
        pos += len;
    }
    Ok(out)
}

fn slice<'a>(blob: &'a [u8], base: u32, rva: u32, len: usize) -> &'a [u8] {
    let off = (rva - base) as usize;
    &blob[off..off + len]
}

/// 一条指令里承载的立即数（只认本函数实际出现的 `push` / `mov reg` / `lea reg`）。
fn immediate(blob: &[u8], base: u32, line: Line) -> Option<Immediate> {
    let (rva, len) = line;
    let b = slice(blob, base, rva, len);
    let mut i = 0usize;
    while i < b.len() && matches!(b[i], 0x66 | 0xf2 | 0xf3 | 0x64) {
        i += 1;
    }
    let op = *b.get(i)?;
    let role = match op {
        0x68 => ImmRole::Push,
        0x6a => ImmRole::Push,
        0xb8..=0xbf => ImmRole::Mov(op - 0xb8),
        0x8d if *b.get(i + 1)? == 0x05 => ImmRole::Lea((b[i + 1] >> 3) & 7),
        _ => return None,
    };
    let value = match op {
        0x6a => *b.get(i + 1)? as u32,
        0x8d => u32::from_le_bytes(b[i + 2..i + 6].try_into().ok()?),
        _ => u32::from_le_bytes(b[i + 1..i + 5].try_into().ok()?),
    };
    Some(Immediate { rva, role, value })
}

/// `va` 处的可读 ASCII 串（要求前一字节是 NUL，避免切在串中间）。
fn cstr_at(image: &PeImage<'_>, va: u32) -> Option<String> {
    let rva = image.va_to_rva(va)?;
    let text = image.cstr(rva, 64)?;
    if text.is_empty() || !text.bytes().all(|b| (0x20..0x7f).contains(&b)) {
        return None;
    }
    Some(text.to_string())
}

/// 从 `call` 所在行往前找 `back` 条内的第一个立即数（实参常隔一条 `mov ecx, eax`）。
fn imm_back(
    blob: &[u8],
    base: u32,
    lines: &[Line],
    idx: usize,
    back: usize,
    want: impl Fn(&Immediate) -> bool,
) -> Option<Immediate> {
    let lo = idx.saturating_sub(back);
    (lo..idx)
        .rev()
        .filter_map(|i| immediate(blob, base, lines[i]))
        .find(|imm| want(imm))
}

/// 指令行下标（供「取 `call` 之前那条指令的立即数」用）。
fn line_index(lines: &[Line], rva: u32) -> Option<usize> {
    lines.iter().position(|(line_rva, _)| *line_rva == rva)
}

/// 找到某个 `call` 目标首次出现的下标。
fn call_index(calls: &[CallSite], target: u32) -> Option<usize> {
    calls.iter().position(|c| c.target == target)
}

/// 从映像里读出 `GameMain` 门控体的结构。
pub fn observe(image: &PeImage<'_>) -> Result<Boot, BootError> {
    let (blob, base) = text_span(image)?;
    let lines = walk(blob, base, GATE_RVA, 512)?;

    let instructions = lines.len();
    if instructions != GATE_INSTRUCTIONS {
        return Err(BootError::Shape {
            what: "指令条数",
            expected: GATE_INSTRUCTIONS as u32,
            actual: instructions as u32,
        });
    }
    let encoded_len = lines
        .last()
        .map(|(rva, len)| (rva + *len as u32 - GATE_RVA) as usize)
        .unwrap_or(0);
    if encoded_len != GATE_BYTES {
        return Err(BootError::Shape {
            what: "字节数",
            expected: GATE_BYTES as u32,
            actual: encoded_len as u32,
        });
    }

    // ---- 调用序（位置契约）
    let mut calls = Vec::with_capacity(GATE_CALLS);
    for (rva, len) in &lines {
        let b = slice(blob, base, *rva, *len);
        if b[0] != 0xe8 {
            continue;
        }
        let rel = i32::from_le_bytes(b[1..5].try_into().unwrap());
        let target = (*rva as i64 + 5 + rel as i64) as u32;
        let symbol = thunk_symbol(image, target)?;
        calls.push(CallSite {
            rva: *rva,
            target,
            via_thunk: symbol.is_some(),
            symbol,
        });
    }
    if calls.len() != GATE_CALLS {
        return Err(BootError::Shape {
            what: "call 处数",
            expected: GATE_CALLS as u32,
            actual: calls.len() as u32,
        });
    }
    for (idx, (call, expected)) in calls.iter().zip(EXPECTED_CALLS.iter()).enumerate() {
        if call.target != *expected {
            return Err(BootError::CallOrder {
                index: idx,
                expected: *expected,
                actual: call.target,
            });
        }
    }
    let phases = calls.iter().map(|c| phase_of(c.rva)).collect();

    // ---- 出口
    let mut exits = Vec::new();
    for (idx, (rva, len)) in lines.iter().enumerate() {
        let b = slice(blob, base, *rva, *len);
        if b[0] != 0xc3 && b[0] != 0xc2 {
            continue;
        }
        let mut code = None;
        for j in (idx.saturating_sub(8)..idx).rev() {
            let (prva, plen) = lines[j];
            let pb = slice(blob, base, prva, plen);
            if pb == [0x33, 0xc0] {
                code = Some(0);
                break;
            }
            if pb[0] == 0xb8 && plen == 5 {
                code = Some(u32::from_le_bytes(pb[1..5].try_into().unwrap()));
                break;
            }
        }
        exits.push(Exit { rva: *rva, code });
    }

    // ---- 单实例事件名（`mov ecx, imm32` 紧跟检测调用）
    let check_call =
        call_index(&calls, INSTANCE_CHECK_RVA).ok_or(BootError::Missing("单实例检测"))?;
    let check_idx =
        line_index(&lines, calls[check_call].rva).ok_or(BootError::Missing("单实例检测"))?;
    let instance_event = imm_back(blob, base, &lines, check_idx, 2, |imm| {
        imm.role == ImmRole::Mov(1)
    })
    .and_then(|imm| cstr_at(image, imm.value))
    .ok_or(BootError::Missing("单实例事件名"))?;

    // ---- 应用标题与构建号（`push imm32` 紧跟 Storm 565 / Storm 460）
    let title_push = lines
        .iter()
        .filter_map(|line| immediate(blob, base, *line))
        .find(|imm| {
            imm.role == ImmRole::Push
                && cstr_at(image, imm.value)
                    .map(|s| s.starts_with("Warcraft III (build "))
                    .unwrap_or(false)
        })
        .ok_or(BootError::Missing("应用标题"))?;
    let app_title = cstr_at(image, title_push.value).ok_or(BootError::Missing("应用标题"))?;
    let build_push = lines
        .iter()
        .filter_map(|line| immediate(blob, base, *line))
        .find(|imm| imm.role == ImmRole::Push && imm.value == APP_BUILD)
        .ok_or(BootError::Missing("构建号"))?;
    let app_build = build_push.value;

    // ---- 启动成功事件名（在 0x2b490 体内取第一个可读 `push imm32`）
    let ok_lines = walk(blob, base, OK_SIGNAL_RVA, 64)?;
    let ok_event = ok_lines
        .iter()
        .filter_map(|line| immediate(blob, base, *line))
        .filter(|imm| imm.role == ImmRole::Push)
        .find_map(|imm| cstr_at(image, imm.value))
        .ok_or(BootError::Missing("OK 事件名"))?;

    // ---- 偏好选择器（`push imm8` 紧跟装载调用）
    let load_call = call_index(&calls, PREFS_LOAD_RVA).ok_or(BootError::Missing("偏好装载"))?;
    let load_idx =
        line_index(&lines, calls[load_call].rva).ok_or(BootError::Missing("偏好装载"))?;
    let pref_selector = imm_back(blob, base, &lines, load_idx, 3, |imm| {
        imm.role == ImmRole::Push
    })
    .map(|imm| imm.value as u8)
    .ok_or(BootError::Missing("偏好选择器"))?;

    // ---- 主运行段：地图资源名 + 注册的函数指针
    let mut map_resources = Vec::new();
    let mut registered_code = Vec::new();
    for call in calls.iter() {
        if call.rva < RUN_RVA {
            continue;
        }
        if call.target == 0x0004_9720 {
            let at = line_index(&lines, call.rva).ok_or(BootError::Missing("地图资源名"))?;
            let name = imm_back(blob, base, &lines, at, 2, |imm| imm.role == ImmRole::Mov(1))
                .and_then(|imm| cstr_at(image, imm.value))
                .ok_or(BootError::Missing("地图资源名"))?;
            map_resources.push(name);
        }
    }
    for line in &lines {
        if line.0 < RUN_RVA {
            continue;
        }
        if let Some(imm) = immediate(blob, base, *line) {
            // 立即数是 VA；`.text` 覆盖 [base, base+len)（base 为节 RVA）。
            let Some(rva) = image.va_to_rva(imm.value) else {
                continue;
            };
            if rva >= base && rva - base < blob.len() as u32 {
                registered_code.push(imm.value);
            }
        }
    }

    // ---- 命令行选项表
    let options = read_options(image)?;

    Ok(Boot {
        encoded_len,
        instructions,
        calls,
        phases,
        exits,
        instance_event,
        ok_event,
        app_title,
        app_build,
        pref_selector,
        map_resources,
        registered_code,
        options,
    })
}

fn read_options(image: &PeImage<'_>) -> Result<Vec<CmdlineOption>, BootError> {
    let base_rva = image
        .va_to_rva(CMDLINE_TABLE_VA)
        .ok_or(BootError::Missing("命令行选项表"))?;
    let mut out = Vec::with_capacity(CMDLINE_SLOTS);
    for i in 0..CMDLINE_SLOTS {
        let at = base_rva + (i * 16) as u32;
        let flags = image
            .read_u32(at)
            .ok_or(BootError::Missing("命令行选项 flags"))?;
        let index = image
            .read_u32(at + 4)
            .ok_or(BootError::Missing("命令行选项 index"))?;
        let name_va = image
            .read_u32(at + 8)
            .ok_or(BootError::Missing("命令行选项 name"))?;
        let name = cstr_at(image, name_va).ok_or(BootError::Missing("命令行选项名"))?;
        out.push(CmdlineOption {
            index,
            name,
            takes_value: flags & 0x2_0000 != 0,
        });
    }
    Ok(out)
}
