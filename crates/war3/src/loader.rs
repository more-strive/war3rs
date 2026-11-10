//! War3.exe → Game.dll 的动态装载链（E-0034）。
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
