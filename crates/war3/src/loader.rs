//! War3.exe → Game.dll 的动态装载链（E-0034）＋安装根定位器子模块（E-0218）。
//!
//! 证据：E-0034（War3.exe 装载桩 RVA `0x2280..0x23ea`，`ret 0x10`，唯一直接调用点
//! RVA `0x46d5`；桩内 `LoadLibraryA("Game.dll")` → `GetProcAddress(,"GameMain")` →
//! `call eax`，失败分支走 `MessageBoxA(NULL, <文案>, "Error", 0x10)`）；
//! 接口锚 `GameMain` 的导出侧见 E-0033（Game.dll 唯一导出，RVA `0x297d0`）。
//!
//! 本模块只做**静态结构读取**：把装载链从给定映像里读出来，供测试与后续实现对照。
//! 不做运行期行为推断（不判断 DllMain/初始化顺序，也不判断 `blizzard.ax` 分支的触发条件
//! 是否与指纹以外的状态有关——那部分只有调用形状证据）。
//!
//! 边界：`observe` 依赖「字符串 → `push imm32` → 紧邻 `FF 15`」这条**字节模式**链，
//! 与 E-0033 的槽引用归属同属启发式；一处不满足即返回错误，不降级猜测。

use crate::pe::{ImportName, PeError, PeImage};

/// 启动器映像（静态导入面见 E-0001）。
pub const LAUNCHER: &str = "War3.exe";
/// 引擎映像文件名（不在 War3.exe 的静态导入表里，只能动态装载）。
pub const GAME_MODULE: &str = "Game.dll";
/// 引擎入口符号（Game.dll 的唯一导出，E-0033）。
pub const GAME_ENTRY: &str = "GameMain";
/// 可选的中间模块（先于 Game.dll 尝试装载）。
pub const OPTIONAL_MODULE: &str = "blizzard.ax";
/// 可选模块的入口符号（取到即调用，取不到就跳过）。
pub const OPTIONAL_ENTRY: &str = "DllRegisterServer";
/// 失败对话框标题。
pub const ERROR_CAPTION: &str = "Error";
/// 失败对话框文案（顺序与桩内两处分支一致：先「打不开」后「已损坏」）。
pub const ERROR_MESSAGES: [&str; 2] = ["Couldn't open Game.dll.", "Game.dll is corrupt."];

/// 装载桩函数序 RVA。
pub const STUB_RVA: u32 = 0x2280;
/// 装载桩函数体结束 RVA（`ret 0x10` 之后）。
pub const STUB_END_RVA: u32 = 0x23ea;
/// 桩的唯一直接调用点（`E8 rel32`），位于以 `0x4469` 为序的函数体内。
pub const STUB_CALLER_RVA: u32 = 0x46d5;
/// 调用点之后 `mov [全局], eax` 的落点：`GameMain` 的返回值存这里。
pub const RESULT_SINK_RVA: u32 = 0x46c214;
/// 桩函数序字节（`push ebp; mov ebp,esp; sub esp,0x94`）。
pub const STUB_PROLOGUE: [u8; 8] = [0x55, 0x8b, 0xec, 0x81, 0xec, 0x94, 0x00, 0x00];

/// 一处失败对话框：文案字符串 RVA + 紧随其后的 `MessageBoxA` 调用点 RVA。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorSite {
    pub text_rva: u32,
    pub call_rva: u32,
}

/// 从映像里读出的装载链（全部为 RVA）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchChain {
    /// `"Game.dll"` 字符串 RVA。
    pub module_name_rva: u32,
    /// `"GameMain"` 字符串 RVA。
    pub entry_symbol_rva: u32,
    /// `call [LoadLibraryA]` 指令 RVA（实参为上面的模块名）。
    pub load_call_rva: u32,
    /// `call [GetProcAddress]` 指令 RVA（句柄为 LoadLibraryA 返回值，名字为入口符号）。
    pub getproc_call_rva: u32,
    /// `call eax`：直接调用取到的入口。
    pub invoke_rva: u32,
    /// 调用之后的 `call [FreeLibrary]`。
    pub free_call_rva: u32,
    /// 两处失败对话框（顺序同 [`ERROR_MESSAGES`]）。
    pub error_sites: Vec<ErrorSite>,
}

/// 读取失败原因（一处不满足即报错，不降级）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// 映像缺少 `.text` 或该节不可读。
    NoText,
    /// 关键字符串缺失或出现多次（无法唯一定位）。
    String { what: &'static str, found: usize },
    /// 关键字符串的 `push imm32` 引用缺失或出现多次。
    PushRef { what: &'static str, found: usize },
    /// 窗口内找不到指向预期符号的间接调用。
    CallNotFound {
        after: u32,
        want: &'static str,
        window: usize,
    },
    /// 间接调用落在非预期符号上。
    UnexpectedSymbol {
        at: u32,
        want: &'static str,
        got: Option<String>,
    },
    /// 找不到间接调用入口（`push esi; call eax`）。
    NoInvoke { after: u32 },
    /// 窗口内字节模式出现次数不符（E-0037）。
    Pattern { what: &'static str, found: usize },
    /// 锚点字节形状不符（E-0037：某处指令字节与证据不符）。
    Shape { what: &'static str, at: u32 },
    /// 导入表解析失败。
    Pe(PeError),
}

impl From<PeError> for LoadError {
    fn from(e: PeError) -> Self {
        LoadError::Pe(e)
    }
}

fn text_span<'a>(image: &PeImage<'a>) -> Result<(&'a [u8], u32), LoadError> {
    let section = image.section(".text").ok_or(LoadError::NoText)?;
    let blob = image
        .read(section.virtual_address, section.raw_size as usize)
        .ok_or(LoadError::NoText)?;
    Ok((blob, section.virtual_address))
}

/// 找 NUL 结尾串的**起点** RVA（前一字节须为 0 或节首，排除作为长串子串的命中）。
fn find_cstr(image: &PeImage<'_>, needle: &str) -> Vec<u32> {
    let raw = needle.as_bytes();
    let mut out = Vec::new();
    for section in image.sections() {
        let Some(blob) = image.read(section.virtual_address, section.raw_size as usize) else {
            continue;
        };
        let mut i = 0;
        while i + raw.len() < blob.len() {
            if &blob[i..i + raw.len()] == raw && blob[i + raw.len()] == 0 {
                let at_start = i == 0 || blob[i - 1] == 0;
                if at_start {
                    out.push(section.virtual_address + i as u32);
                }
            }
            i += 1;
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// 找 `.text` 里 `push imm32`（`68 imm32`）指向 `va` 的指令 RVA。
fn find_push_refs(image: &PeImage<'_>, va: u32) -> Result<Vec<u32>, LoadError> {
    let (blob, base) = text_span(image)?;
    let needle = va.to_le_bytes();
    let mut out = Vec::new();
    for i in 0..blob.len().saturating_sub(4) {
        if blob[i] == 0x68 && blob[i + 1..i + 5] == needle {
            out.push(base + i as u32);
        }
    }
    Ok(out)
}

/// 把 IAT 槽 VA 解析成 `"DLL!name"`。
fn slot_symbol(image: &PeImage<'_>, slot_va: u32) -> Result<Option<String>, LoadError> {
    let base = image.image_base();
    for desc in image.import_directory()? {
        for sym in &desc.symbols {
            if base.wrapping_add(sym.iat_rva) != slot_va {
                continue;
            }
            let name = match &sym.name {
                ImportName::Name(n) => (*n).to_string(),
                ImportName::Ordinal(o) => format!("#{o}"),
            };
            return Ok(Some(format!("{}!{name}", desc.dll)));
        }
    }
    Ok(None)
}

fn exactly_one(found: Vec<u32>, what: &'static str, is_push: bool) -> Result<u32, LoadError> {
    match found.len() {
        1 => Ok(found[0]),
        n if is_push => Err(LoadError::PushRef { what, found: n }),
        n => Err(LoadError::String { what, found: n }),
    }
}

fn expect_symbol(
    image: &PeImage<'_>,
    at: u32,
    slot_va: u32,
    want: &'static str,
) -> Result<(), LoadError> {
    let got = slot_symbol(image, slot_va)?;
    let ok = got
        .as_deref()
        .map(|s| s.eq_ignore_ascii_case(want))
        .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err(LoadError::UnexpectedSymbol { at, want, got })
    }
}

/// 从 `after` 起在 `.text` 内找第一处 `push esi; call eax`（`56 FF D0`），限窗 `window` 字节。
fn find_invoke(image: &PeImage<'_>, after: u32, window: usize) -> Result<u32, LoadError> {
    let (blob, base) = text_span(image)?;
    let start = after.saturating_sub(base) as usize;
    let end = (start + window).min(blob.len().saturating_sub(2));
    for i in start..end {
        if blob[i] == 0x56 && blob[i + 1] == 0xff && blob[i + 2] == 0xd0 {
            return Ok(base + i as u32 + 1);
        }
    }
    Err(LoadError::NoInvoke { after })
}

/// 从 `after` 起在 `.text` 内找第一处指向 `want` 的 `FF 15 <slot>`，限窗 `window` 字节。
///
/// 用窗口而不是「紧邻」，因为 stdcall 实参自右向左压栈：`push 名字` 与 `call [槽]`
/// 之间可能还夹着 `push 句柄`（GetProcAddress）或 `push 父窗口/图标`（MessageBoxA）。
fn find_call_to(
    image: &PeImage<'_>,
    after: u32,
    want: &'static str,
    window: usize,
) -> Result<u32, LoadError> {
    let (blob, base) = text_span(image)?;
    let start = after.checked_sub(base).ok_or(LoadError::CallNotFound {
        after,
        want,
        window,
    })? as usize;
    let end = (start + window).min(blob.len().saturating_sub(6));
    for i in start..end {
        if blob[i] == 0xff && blob[i + 1] == 0x15 {
            let slot = u32::from_le_bytes(blob[i + 2..i + 6].try_into().unwrap());
            let hit = base + i as u32;
            if expect_symbol(image, hit, slot, want).is_ok() {
                return Ok(hit);
            }
        }
    }
    Err(LoadError::CallNotFound {
        after,
        want,
        window,
    })
}

/// 读出一张映像里的装载链。
///
/// 三步都以「字符串 → `push imm32` → 窗口内的 `FF 15 <预期槽>`」定位；
/// 任一环不唯一或落在非预期符号上即报错，不做降级猜测。
pub fn observe(image: &PeImage<'_>) -> Result<LaunchChain, LoadError> {
    let base = image.image_base();

    let module_name_rva = exactly_one(find_cstr(image, GAME_MODULE), GAME_MODULE, false)?;
    let entry_symbol_rva = exactly_one(find_cstr(image, GAME_ENTRY), GAME_ENTRY, false)?;

    let load_push = exactly_one(
        find_push_refs(image, base.wrapping_add(module_name_rva))?,
        GAME_MODULE,
        true,
    )?;
    let load_call_rva = find_call_to(image, load_push + 5, "KERNEL32.dll!LoadLibraryA", 16)?;

    let entry_push = exactly_one(
        find_push_refs(image, base.wrapping_add(entry_symbol_rva))?,
        GAME_ENTRY,
        true,
    )?;
    let getproc_call_rva = find_call_to(image, entry_push + 5, "KERNEL32.dll!GetProcAddress", 16)?;

    let invoke_rva = find_invoke(image, getproc_call_rva + 6, 64)?;
    let free_call_rva = find_call_to(image, invoke_rva + 1, "KERNEL32.dll!FreeLibrary", 32)?;

    let mut error_sites = Vec::new();
    for msg in ERROR_MESSAGES {
        let text_rva = exactly_one(find_cstr(image, msg), "错误文案", false)?;
        let push = exactly_one(
            find_push_refs(image, base.wrapping_add(text_rva))?,
            "错误文案",
            true,
        )?;
        let call_rva = find_call_to(image, push + 5, "USER32.dll!MessageBoxA", 24)?;
        error_sites.push(ErrorSite { text_rva, call_rva });
    }

    Ok(LaunchChain {
        module_name_rva,
        entry_symbol_rva,
        load_call_rva,
        getproc_call_rva,
        invoke_rva,
        free_call_rva,
        error_sites,
    })
}

/// 桩的直接调用点（`E8 rel32` 目标 == `target`）。
pub fn direct_callers(image: &PeImage<'_>, target: u32) -> Result<Vec<u32>, LoadError> {
    let (blob, base) = text_span(image)?;
    let mut out = Vec::new();
    for i in 0..blob.len().saturating_sub(5) {
        if blob[i] != 0xe8 {
            continue;
        }
        let rel = i32::from_le_bytes(blob[i + 1..i + 5].try_into().unwrap());
        let tgt = (base + i as u32).wrapping_add(5).wrapping_add(rel as u32);
        if tgt == target {
            out.push(base + i as u32);
        }
    }
    Ok(out)
}

/// 桩尾锚点：读 `STUB_END_RVA - 3` 处的 `ret imm16`，返回立即数（应为 0x10）。
///
/// 函数体上界由证据侧的长度精确解码确定（`evidence/parsers/parse_e0034_war3load.py`
/// 逐指令覆盖 `0x2280..0x23ea`、107 条、无对齐异常）；本函数只校验该锚点的字节形态，
/// 不做线性反汇编，也不据此推断边界。
pub fn stub_ret_imm(image: &PeImage<'_>, stub_end_rva: u32) -> Option<u16> {
    let bytes = image.read(stub_end_rva.checked_sub(3)?, 3)?;
    if bytes[0] != 0xc2 {
        return None;
    }
    Some(u16::from_le_bytes([bytes[1], bytes[2]]))
}

// ---------------------------------------------------------------------------
// 安装根定位器（E-0218 R1 定案 + P4_PACK_RESEARCH §3.4 L1–L4 消费面）
// ---------------------------------------------------------------------------

/// 定位安装根（exe 目录=已证缺省/注册表=设计推断注入分支）→ 七件身份校验
/// （流式 SHA-256 全等）→ 四档开链（key 0/1/3/8、flags 2/2/2/6，仅 key0 失败
/// 致命码 3；哈希不符=版本闸 0x104 面）。错误类型带原版致命码语义与
/// startupstrings 行号接口，不硬编码行级文案（P4 R5 未决）。
pub mod installroot;

// ---------------------------------------------------------------------------
// P0 资源装载基线总装（E-0003 归档闸 + E-0044/E-0172/E-0181 门链 + E-0218 定位序）
// ---------------------------------------------------------------------------

/// Allow Local Files 门 × `-datadir`/注册表/exe 目录定位序 × 四档开链 × 覆盖序
/// 审计（`FUN_6f020e20` 的产品装配面）。
pub mod baseline;

// ---------------------------------------------------------------------------
// 壳尾部与闸门记录源（E-0232）
// ---------------------------------------------------------------------------

/// CRT 退出门控 / blizzard.ax 降级支 / 初始化器表 / BN 装载宿主死码负证据 /
/// Game.dll 版本·语言闸记录源（`font\font.*` + `srand(0x150b)` 密钥流）。
pub mod shelltail;

// ---------------------------------------------------------------------------
// 安装根自注册（E-0037）
// ---------------------------------------------------------------------------

// 本段消费 E-0037（启动壳自注册安装根 `InstallPath`/`GamePath` 写入链，静态面）。
//
// 证据事实（`evidence/summaries/e0037-war3-installroot.txt` 完整反汇编）：
// 函数 `0x2150` 两分支——`0x30c0` 包装取 `GetModuleFileNameA(NULL, buf, 0x618)` 完整
// 模块路径 → `strcpy_s` 复制到目录缓冲 → 首字节为 0 即返不写 → `Storm!#570`
// （`ecx=buf`、`dl=0x5c`）找最后反斜杠，空返 0 → `mov byte [eax+1],0` 保留尾反斜杠
// 截断文件名 → 连续两次 `Storm!#425`（压栈序：数据指针、`0x4`、值名、键
// `"Warcraft III"`）：`InstallPath` ← 截断目录、`GamePath` ← 完整模块路径；两分支均以
// `__security_check_cookie` 形态收尾。写入先于 Game.dll 装载：唯一调用点 `0x22a2` 在
// E-0034 装载桩 `0x2280` 内、先于 `LoadLibraryA`@`0x2383`。
//
// 注册表口径（E-0032/E-0033 序号族交叉）：根 `Software\Blizzard Entertainment\` 归
// Storm（War3.exe 内 0 处、Storm.dll 内 1 处）。`#425` 按本函数调用形状记为「写串」；
// E-0033 侧 425 的写 DWORD 档与这里的张力**如实登记、不裁决**。
//
// 未证不实现（E-0037 未决①–④，沿留）：
// - Storm `#570` 仅序号导出，API 名未证（只证 `ecx=buf`/`dl=char`/返回指针）；
// - `#425` 第三实参 `0x4` 的类型/长度/标志语义未逐参证实；
// - Game.dll 缺省时如何回落读取安装根未证（E-0044/E-0039 未决⑥同指）；
// - `GetModuleFileNameA` 失败/截断与路径规范化未覆盖。
//
// 与 E-0034 同一纪律：本段只做**静态结构读取**，一处字节形状或符号归属不满足即报错，
// 不降级猜测；不做运行期行为推断。

/// 安装根自注册函数序 RVA（E-0037：栈帧 `0xc34`，25+24 条两分支，止于 `0x21fa` ret）。
pub const INSTALLROOT_RVA: u32 = 0x2150;
/// 函数体结束 RVA（`0x21fa` 处 `ret` 之后）。
pub const INSTALLROOT_END_RVA: u32 = 0x21fb;
/// 函数在装载桩内的唯一调用点（`0x22a2`，先于 `LoadLibraryA`@`0x2383`＝写入先于装载）。
pub const INSTALLROOT_CALL_SITE_RVA: u32 = 0x22a2;
/// 路径缓冲容量（`GetModuleFileNameA` 的 `nSize` 与 `strcpy_s` 的 size 同值）。
pub const PATH_BUFFER_SIZE: u32 = 0x618;
/// 目录分隔符（`Storm!#570` 的 `dl` 实参，ASCII 反斜杠）。
pub const DIR_SEPARATOR: u8 = 0x5c;
/// 写入的注册表值名（InstallPath ← 截断目录）。
pub const INSTALL_VALUE: &str = "InstallPath";
/// 写入的注册表值名（GamePath ← 完整模块路径）。
pub const GAME_VALUE: &str = "GamePath";
/// 写入的注册表键名（两次 `Storm!#425` 共用）。
pub const REG_KEY: &str = "Warcraft III";
/// 函数序字节（`push ebp; mov ebp,esp; sub esp,0xc34; mov eax,[cookie]; xor; 存 [ebp-4]`）。
pub const INSTALLROOT_PROLOGUE: [u8; 19] = [
    0x55, 0x8b, 0xec, // push ebp; mov ebp, esp
    0x81, 0xec, 0x34, 0x0c, 0x00, 0x00, // sub esp, 0xc34
    0xa1, 0xb8, 0x90, 0x46, 0x00, // mov eax, [0x4690b8]（__security_cookie）
    0x33, 0xc5, // xor eax, ebp
    0x89, 0x45, 0xfc, // mov [ebp-0x4], eax
];

/// 一处 `Storm!#425` 写入（压栈序：数据指针、`0x4`、值名、键）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallWrite {
    /// 值名（`push imm32`）指令 RVA。
    pub value_push_rva: u32,
    /// 数据缓冲的 `ebp` 位移（`lea eax,[ebp+disp]` 的 disp）。
    pub src_disp: i32,
    /// `call` Storm#425 桩（`E8 rel32`）的指令 RVA。
    pub call_rva: u32,
}

/// 从映像里读出的安装根自注册链（RVA／ebp 位移；`cookie_global_va` 为 VA）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallRootChain {
    /// `"InstallPath"` 值名串 RVA。
    pub install_value_rva: u32,
    /// `"GamePath"` 值名串 RVA。
    pub game_value_rva: u32,
    /// `"Warcraft III"` 键名串 RVA。
    pub key_name_rva: u32,
    /// `GetModuleFileNameA` 包装函数 RVA（`push edx; push ecx; push 0; call […]; ret`）。
    pub wrapper_rva: u32,
    /// 模块路径缓冲的 `ebp` 位移（`[ebp-0xc34]`，`GamePath` 数据源）。
    pub module_path_disp: i32,
    /// 目录缓冲的 `ebp` 位移（`[ebp-0x61c]`，`InstallPath` 数据源）。
    pub dir_disp: i32,
    /// `call <包装>`（取完整模块路径）指令 RVA。
    pub get_module_call_rva: u32,
    /// `call [strcpy_s]`（模块路径 → 目录缓冲）指令 RVA。
    pub strcpy_call_rva: u32,
    /// 空串早退检查（`cmp byte [ebp+dir],0`）RVA。
    pub empty_check_rva: u32,
    /// 空串/无反斜杠公共早退出口（`xor eax,eax`，返 0 不写）RVA。
    pub early_exit_rva: u32,
    /// 正常路径起点（`mov dl,0x5c`）RVA。
    pub normal_path_rva: u32,
    /// `call <Storm#570 桩>`（找尾反斜杠）指令 RVA。
    pub sep_find_call_rva: u32,
    /// Storm#570 桩（`FF 25` → IAT `Storm.dll!#570`）RVA。
    pub storm570_thunk_rva: u32,
    /// `mov byte [eax+1],0`（保尾反斜杠截文件名）RVA。
    pub truncate_rva: u32,
    /// 两次写入（先 `InstallPath` 后 `GamePath`）。
    pub writes: [InstallWrite; 2],
    /// Storm#425 桩（两次写入共用）RVA。
    pub storm425_thunk_rva: u32,
    /// cookie 检查调用目标 RVA（两分支同目标）。
    pub cookie_check_rva: u32,
    /// `__security_cookie` 全局 VA（序内 `mov eax,[imm32]` 承载）。
    pub cookie_global_va: u32,
}

/// 找 NUL 结尾串的出现处（**不**要求前一字节为 NUL——E-0037 的 `"GamePath"` 紧邻
/// 上一常量（前字节 0x40），不满足 [`find_cstr`] 的串起点约束）。
fn find_cstr_embedded(image: &PeImage<'_>, needle: &str) -> Vec<u32> {
    let raw = needle.as_bytes();
    let mut out = Vec::new();
    for section in image.sections() {
        let Some(blob) = image.read(section.virtual_address, section.raw_size as usize) else {
            continue;
        };
        let mut i = 0;
        while i + raw.len() < blob.len() {
            if &blob[i..i + raw.len()] == raw && blob[i + raw.len()] == 0 {
                out.push(section.virtual_address + i as u32);
            }
            i += 1;
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// `op imm32` 的 5 字节查找模式。
fn imm32_pat(op: u8, imm: u32) -> [u8; 5] {
    let mut out = [op, 0, 0, 0, 0];
    out[1..5].copy_from_slice(&imm.to_le_bytes());
    out
}

/// 在 `[start, end)` 窗内找字节模式的出现处（RVA）。
fn find_pattern(
    image: &PeImage<'_>,
    start: u32,
    end: u32,
    pat: &[u8],
) -> Result<Vec<u32>, LoadError> {
    let blob = image
        .read(start, end.saturating_sub(start) as usize)
        .ok_or(LoadError::Shape {
            what: "函数窗不可读",
            at: start,
        })?;
    let mut out = Vec::new();
    if !pat.is_empty() && pat.len() <= blob.len() {
        for i in 0..=blob.len() - pat.len() {
            if &blob[i..i + pat.len()] == pat {
                out.push(start + i as u32);
            }
        }
    }
    Ok(out)
}

/// 窗内模式须恰好一处。
fn exactly_one_pattern(found: Vec<u32>, what: &'static str) -> Result<u32, LoadError> {
    match found.len() {
        1 => Ok(found[0]),
        n => Err(LoadError::Pattern { what, found: n }),
    }
}

/// 锚点字节形状校验（一处不符即报错，不降级）。
fn expect_bytes(
    image: &PeImage<'_>,
    at: u32,
    want: &[u8],
    what: &'static str,
) -> Result<(), LoadError> {
    match image.read(at, want.len()) {
        Some(got) if got == want => Ok(()),
        _ => Err(LoadError::Shape { what, at }),
    }
}

/// 读 `lea/push` 里的 `ebp` 位移（disp32）。
fn read_disp32(image: &PeImage<'_>, at: u32) -> Result<i32, LoadError> {
    image.read_i32(at).ok_or(LoadError::Shape {
        what: "ebp 位移",
        at,
    })
}

/// `E8 rel32` 直接调用目标。
fn direct_call_target(image: &PeImage<'_>, at: u32) -> Result<u32, LoadError> {
    expect_bytes(image, at, &[0xe8], "call 指令")?;
    let rel = image.read_i32(at + 1).ok_or(LoadError::Shape {
        what: "call 位移",
        at,
    })?;
    Ok(at.wrapping_add(5).wrapping_add(rel as u32))
}

/// 自有跳板校验：`FF 25 <abs32>` → IAT 槽 → `want` 符号。
fn expect_thunk(image: &PeImage<'_>, at: u32, want: &'static str) -> Result<(), LoadError> {
    expect_bytes(image, at, &[0xff, 0x25], "跳板序")?;
    let slot = image.read_u32(at + 2).ok_or(LoadError::Shape {
        what: "跳板槽", at
    })?;
    expect_symbol(image, at, slot, want)
}

/// 窗内指向 `want` 符号的 `FF 15 <slot>`（须唯一）。
fn find_indirect_in_window(
    image: &PeImage<'_>,
    start: u32,
    end: u32,
    want: &'static str,
) -> Result<u32, LoadError> {
    let sites = find_pattern(image, start, end, &[0xff, 0x15])?;
    let mut hits = Vec::new();
    for at in sites {
        let Some(slot) = image.read_u32(at + 2) else {
            continue;
        };
        if let Some(sym) = slot_symbol(image, slot)? {
            if sym.eq_ignore_ascii_case(want) {
                hits.push(at);
            }
        }
    }
    exactly_one_pattern(hits, want)
}

/// 解析一处 `Storm!#425` 写入（值名 `push` 处展开完整压栈序），返回写入与桩 RVA。
///
/// 压栈序（自右向左）：键 → 值名 → `0x4` → 数据指针；即字节序
/// `lea eax,[ebp+disp]; push eax; push 0x4; push <值名>; push <键>; call <桩>`。
fn parse_write(
    image: &PeImage<'_>,
    push: u32,
    key_va: u32,
) -> Result<(InstallWrite, u32), LoadError> {
    let at9 = push.checked_sub(9).ok_or(LoadError::Shape {
        what: "写入压栈序越界",
        at: push,
    })?;
    expect_bytes(image, at9, &[0x8d, 0x85], "写入数据 lea")?;
    let src_disp = read_disp32(image, at9 + 2)?;
    expect_bytes(
        image,
        push - 3,
        &[0x50, 0x6a, 0x04],
        "写入压栈序（数据/0x4）",
    )?;
    expect_bytes(image, push + 5, &[0x68], "键 push")?;
    let got_key = image.read_u32(push + 6).ok_or(LoadError::Shape {
        what: "键名立即数",
        at: push + 5,
    })?;
    if got_key != key_va {
        return Err(LoadError::Shape {
            what: "键名不符",
            at: push + 5,
        });
    }
    let call_rva = push + 10;
    let thunk = direct_call_target(image, call_rva)?;
    Ok((
        InstallWrite {
            value_push_rva: push,
            src_disp,
            call_rva,
        },
        thunk,
    ))
}

/// 读出一张映像里的安装根自注册链（两分支静态结构）。
///
/// 锚定序：三串唯一 → 函数序/cookie → 取模块路径（`mov edx,0x618` + 包装体符号）→
/// `strcpy_s` 实参形状 → 空串早退（`cmp/jne`）→ 正常路径（`mov dl,0x5c` + Storm#570 桩 +
/// `test/je` → 公共早退出口）→ 截断 → 两次 `#425` 写入（压栈序/数据缓冲归属/同一桩/先
/// InstallPath 后 GamePath）→ 两分支 cookie 收尾同目标。任一环不唯一或落在非预期符号上
/// 即报错。
pub fn observe_installroot(image: &PeImage<'_>) -> Result<InstallRootChain, LoadError> {
    let base = image.image_base();

    // ---- 三串各唯一（NUL 结尾；"GamePath" 前字节是上一常量的 0x40，不能要求起点）
    let install_value_rva = exactly_one(
        find_cstr_embedded(image, INSTALL_VALUE),
        INSTALL_VALUE,
        false,
    )?;
    let game_value_rva = exactly_one(find_cstr_embedded(image, GAME_VALUE), GAME_VALUE, false)?;
    let key_name_rva = exactly_one(find_cstr_embedded(image, REG_KEY), REG_KEY, false)?;

    // ---- 函数序 + cookie 全局
    expect_bytes(
        image,
        INSTALLROOT_RVA,
        &INSTALLROOT_PROLOGUE,
        "安装根函数序",
    )?;
    let cookie_global_va = image
        .read_u32(INSTALLROOT_RVA + 10)
        .ok_or(LoadError::Shape {
            what: "cookie 全局",
            at: INSTALLROOT_RVA,
        })?;

    // ---- 取模块路径：`mov edx,0x618; lea ecx,[ebp+disp]; call <0x30c0 包装>`
    let get_module_mov_rva = exactly_one_pattern(
        find_pattern(
            image,
            INSTALLROOT_RVA,
            INSTALLROOT_END_RVA,
            &imm32_pat(0xba, PATH_BUFFER_SIZE),
        )?,
        "mov edx,容量",
    )?;
    expect_bytes(
        image,
        get_module_mov_rva + 5,
        &[0x8d, 0x8d],
        "模块路径 lea ecx",
    )?;
    let module_path_disp = read_disp32(image, get_module_mov_rva + 7)?;
    let get_module_call_rva = get_module_mov_rva + 11;
    let wrapper_rva = direct_call_target(image, get_module_call_rva)?;
    // 包装体：`push edx; push ecx; push 0; call [GetModuleFileNameA]; ret`
    //   → GetModuleFileNameA(NULL, ecx=模块路径缓冲, edx=0x618)，槽从体内读出再验符号。
    expect_bytes(
        image,
        wrapper_rva,
        &[0x52, 0x51, 0x6a, 0x00, 0xff, 0x15],
        "GetModuleFileNameA 包装体",
    )?;
    expect_bytes(image, wrapper_rva + 10, &[0xc3], "包装体收尾")?;
    let wrapper_slot = image.read_u32(wrapper_rva + 6).ok_or(LoadError::Shape {
        what: "包装体槽",
        at: wrapper_rva,
    })?;
    expect_symbol(
        image,
        wrapper_rva,
        wrapper_slot,
        "KERNEL32.dll!GetModuleFileNameA",
    )?;

    // ---- 复制到目录缓冲：strcpy_s(dest=[ebp+dir], 0x618, src=[ebp+module])
    let strcpy_call_rva = find_indirect_in_window(
        image,
        INSTALLROOT_RVA,
        INSTALLROOT_END_RVA,
        "MSVCR120.dll!strcpy_s",
    )?;
    let sc = strcpy_call_rva;
    expect_bytes(image, sc - 19, &[0x8d, 0x85], "strcpy 源 lea")?;
    let strcpy_src_disp = read_disp32(image, sc - 17)?;
    expect_bytes(image, sc - 13, &[0x50], "strcpy 源 push")?;
    expect_bytes(image, sc - 12, &[0x8d, 0x85], "strcpy 目的 lea")?;
    let dir_disp = read_disp32(image, sc - 10)?;
    expect_bytes(
        image,
        sc - 6,
        &imm32_pat(0x68, PATH_BUFFER_SIZE),
        "strcpy 容量 push",
    )?;
    expect_bytes(image, sc - 1, &[0x50], "strcpy 目的 push")?;
    if strcpy_src_disp != module_path_disp {
        return Err(LoadError::Shape {
            what: "strcpy 源应为模块路径缓冲",
            at: sc - 19,
        });
    }

    // ---- 空串早退：`cmp byte [ebp+dir],0; jne <正常路径>`
    let empty_check_rva = exactly_one_pattern(
        find_pattern(image, INSTALLROOT_RVA, INSTALLROOT_END_RVA, &[0x80, 0xbd])?,
        "空串检查 cmp",
    )?;
    if read_disp32(image, empty_check_rva + 2)? != dir_disp {
        return Err(LoadError::Shape {
            what: "空串检查应为目录缓冲",
            at: empty_check_rva,
        });
    }
    let cmp_imm = image.read(empty_check_rva + 6, 1).ok_or(LoadError::Shape {
        what: "空串检查立即数",
        at: empty_check_rva,
    })?[0];
    if cmp_imm != 0 {
        return Err(LoadError::Shape {
            what: "空串检查应比 0",
            at: empty_check_rva,
        });
    }
    let jne = image.read(empty_check_rva + 7, 2).ok_or(LoadError::Shape {
        what: "jne",
        at: empty_check_rva,
    })?;
    if jne[0] != 0x75 {
        return Err(LoadError::Shape {
            what: "jne",
            at: empty_check_rva + 7,
        });
    }
    let normal_path_rva = (empty_check_rva + 9).wrapping_add(jne[1] as i8 as i32 as u32);
    if !(INSTALLROOT_RVA..INSTALLROOT_END_RVA).contains(&normal_path_rva) {
        return Err(LoadError::Shape {
            what: "正常路径越界",
            at: normal_path_rva,
        });
    }

    // ---- 正常路径：`mov dl,0x5c; lea ecx,[ebp+dir]; call <Storm#570 桩>;
    //                    test eax,eax; je <公共早退>`
    expect_bytes(
        image,
        normal_path_rva,
        &[0xb2, DIR_SEPARATOR],
        "mov dl,分隔符",
    )?;
    expect_bytes(image, normal_path_rva + 2, &[0x8d, 0x8d], "扫描 lea ecx")?;
    if read_disp32(image, normal_path_rva + 4)? != dir_disp {
        return Err(LoadError::Shape {
            what: "扫描缓冲应为目录缓冲",
            at: normal_path_rva + 2,
        });
    }
    let sep_find_call_rva = normal_path_rva + 8;
    let storm570_thunk_rva = direct_call_target(image, sep_find_call_rva)?;
    expect_thunk(image, storm570_thunk_rva, "Storm.dll!#570")?;
    expect_bytes(image, normal_path_rva + 13, &[0x85, 0xc0], "test eax,eax")?;
    let je = image
        .read(normal_path_rva + 15, 2)
        .ok_or(LoadError::Shape {
            what: "je",
            at: normal_path_rva + 15,
        })?;
    if je[0] != 0x74 {
        return Err(LoadError::Shape {
            what: "je",
            at: normal_path_rva + 15,
        });
    }
    let early_exit_rva = (normal_path_rva + 17).wrapping_add(je[1] as i8 as i32 as u32);
    if !(INSTALLROOT_RVA..INSTALLROOT_END_RVA).contains(&early_exit_rva) {
        return Err(LoadError::Shape {
            what: "早退出口越界",
            at: early_exit_rva,
        });
    }
    expect_bytes(image, early_exit_rva, &[0x33, 0xc0], "早退 xor eax,eax")?;

    // ---- 截断：`mov byte [eax+1],0`（保尾反斜杠、去文件名），紧接首写的 lea。
    let truncate_rva = normal_path_rva + 17;
    expect_bytes(
        image,
        truncate_rva,
        &[0xc6, 0x40, 0x01, 0x00],
        "截断 mov byte [eax+1],0",
    )?;

    // ---- 两次写入：InstallPath（截断目录）→ GamePath（完整模块路径）
    let install_push = exactly_one(
        find_push_refs(image, base.wrapping_add(install_value_rva))?,
        INSTALL_VALUE,
        true,
    )?;
    let game_push = exactly_one(
        find_push_refs(image, base.wrapping_add(game_value_rva))?,
        GAME_VALUE,
        true,
    )?;
    // 键名压栈引用不做全局唯一：除本函数两处外 .text 还有他处使用（0x2a128，不属本链），
    // 只要求两处写入邻接的键 push 命中该串的全部压栈引用集合。
    let key_pushes = find_push_refs(image, base.wrapping_add(key_name_rva))?;
    let key_va = base.wrapping_add(key_name_rva);
    let (install_write, install_thunk) = parse_write(image, install_push, key_va)?;
    let (game_write, game_thunk) = parse_write(image, game_push, key_va)?;
    if install_thunk != game_thunk {
        return Err(LoadError::Shape {
            what: "两次写入不走同一 Storm#425 桩",
            at: game_write.call_rva,
        });
    }
    let storm425_thunk_rva = install_thunk;
    expect_thunk(image, storm425_thunk_rva, "Storm.dll!#425")?;
    if !key_pushes.contains(&(install_push + 5)) || !key_pushes.contains(&(game_push + 5)) {
        return Err(LoadError::Shape {
            what: "键 push 未命中串引用集",
            at: install_push + 5,
        });
    }
    if install_write.src_disp != dir_disp {
        return Err(LoadError::Shape {
            what: "InstallPath 应取目录缓冲",
            at: install_push - 9,
        });
    }
    if game_write.src_disp != module_path_disp {
        return Err(LoadError::Shape {
            what: "GamePath 应取模块路径缓冲",
            at: game_push - 9,
        });
    }
    if install_write.call_rva >= game_write.call_rva {
        return Err(LoadError::Shape {
            what: "写入序应先 InstallPath 后 GamePath",
            at: game_write.call_rva,
        });
    }
    if truncate_rva + 4 != install_push - 9 {
        return Err(LoadError::Shape {
            what: "截断应紧接首写数据 lea",
            at: truncate_rva,
        });
    }

    // ---- 两分支 cookie 收尾（`mov ecx,[ebp-4]; xor ecx,ebp; call <同一检查>; 收尾`）
    let cookie_tail = |at: u32| -> Result<u32, LoadError> {
        expect_bytes(image, at, &[0x8b, 0x4d, 0xfc], "cookie 装载")?;
        expect_bytes(image, at + 3, &[0x33, 0xcd], "cookie 异或")?;
        let target = direct_call_target(image, at + 5)?;
        expect_bytes(image, at + 10, &[0x8b, 0xe5, 0x5d, 0xc3], "函数收尾")?;
        Ok(target)
    };
    let cookie_a = cookie_tail(early_exit_rva + 2)?;
    let cookie_b = cookie_tail(INSTALLROOT_END_RVA - 14)?;
    if cookie_a != cookie_b {
        return Err(LoadError::Shape {
            what: "两分支 cookie 检查目标不同",
            at: cookie_b,
        });
    }

    Ok(InstallRootChain {
        install_value_rva,
        game_value_rva,
        key_name_rva,
        wrapper_rva,
        module_path_disp,
        dir_disp,
        get_module_call_rva,
        strcpy_call_rva,
        empty_check_rva,
        early_exit_rva,
        normal_path_rva,
        sep_find_call_rva,
        storm570_thunk_rva,
        truncate_rva,
        writes: [install_write, game_write],
        storm425_thunk_rva,
        cookie_check_rva: cookie_a,
        cookie_global_va,
    })
}
