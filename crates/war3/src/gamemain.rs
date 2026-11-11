//! `GameMain` 入口结构读取：签名、指令边界、调用序与导入桩归属。
//!
//! 证据：E-0035（Game.dll 唯一导出 `GameMain` = RVA 0x297d0，42 条指令 155 字节，
//! `ret 4` 单参数，13 处 call，返回恒 0；标签表 0x6fbdab98 与启动时刻 0x6fbdabe4
//! 都在 `.data` 的无文件后备尾部）。
//!
//! 边界：只做**结构**判定，不做反汇编渲染，也不推断被调方语义。
//! 未覆盖的指令字节形态一律返回错误（不猜、不跳字节），与 `evidence/parsers`
//! 里的取证解码器保持同一纪律。

use crate::pe::{ImportName, PeError, PeImage};

/// `GameMain` 的入口 RVA（E-0033：Game.dll 唯一非空导出）。
pub const GAMEMAIN_RVA: u32 = 0x297d0;
/// `GameMain` 的函数体字节数（E-0035：42 条指令，恰好覆盖到 `ret 4`）。
pub const GAMEMAIN_BYTES: usize = 155;
/// `GetTickCount()` 返回值落地的全局（`.data` 无后备尾部，加载时清零）。
pub const START_TICK_VA: u32 = 0x6fbd_abe4;
/// 8 槽标签表基址：`{tag: u32, handle: u32}`，stride 8。
pub const TAG_TABLE_VA: u32 = 0x6fbd_ab98;
/// 标签表槽数（`0x154630` 里的 `cmp eax, 8`）。
pub const TAG_SLOTS: u32 = 8;
/// `GameMain` 注册的 4CC 标签：`0x67616d65` 即 `"game"`（高字节在前）。
pub const GAME_TAG: u32 = 0x6761_6d65;

/// 一处直接 `call`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallSite {
    /// `call` 指令自身的 RVA。
    pub rva: u32,
    /// 目标 RVA。
    pub target: u32,
    /// 目标是否是多跳一层的导入桩（函数体首个指令为 `FF 25 <slot>`）。
    pub via_thunk: bool,
    /// 导入桩解析出的 `dll!符号`；`via_thunk` 为假时为 `None`。
    pub symbol: Option<String>,
}

/// `GameMain` 的结构读数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// 函数序前 8 字节（E-0035 记 `55 8b ec 81 ec 08 01 00`）。
    pub prologue: [u8; 8],
    /// `ret imm16` 的立即数 = 栈参数总字节数。
    pub param_bytes: u16,
    /// 走查覆盖的字节数（应等于 [`GAMEMAIN_BYTES`]）。
    pub encoded_len: usize,
    /// 走查到的指令条数（应等于 42）。
    pub instructions: usize,
    /// 13 处直接调用，按出现顺序。
    pub calls: Vec<CallSite>,
    /// 出口前是否有 `xor eax, eax`（E-0035：返回值恒 0）。
    pub returns_zero: bool,
    /// `ret` 之后紧邻是否为填充（`CC`），即函数是否到此为止。
    pub ends_at_padding: bool,
}

#[derive(Debug)]
pub enum EntryError {
    Pe(PeError),
    /// 映像里没有 `.text`。
    NoTextSection,
    /// 入口 RVA 不在 `.text` 覆盖范围内。
    EntryOutOfText,
    /// 遇到未覆盖的指令字节形态。
    UnknownOpcode {
        rva: u32,
        opcode: u8,
    },
    /// 走查 512 字节仍未遇到 `ret imm16`。
    Unterminated,
}

impl From<PeError> for EntryError {
    fn from(err: PeError) -> Self {
        Self::Pe(err)
    }
}

/// `.text` 的（起始 RVA, 内容）与所在节基址。
pub(crate) fn text_span<'a>(image: &PeImage<'a>) -> Result<(&'a [u8], u32), EntryError> {
    let section = image
        .sections()
        .iter()
        .find(|s| s.name() == ".text")
        .ok_or(EntryError::NoTextSection)?;
    let blob = image
        .read(section.virtual_address, section.raw_size as usize)
        .ok_or(EntryError::NoTextSection)?;
    Ok((blob, section.virtual_address))
}

/// ModRM(+SIB+disp) 的字节数，返回 (长度, mod, reg, rm)。
fn modrm_len(b: &[u8], i: usize) -> Option<(usize, u8, u8, u8)> {
    let m = *b.get(i)?;
    let (md, reg, rm) = (m >> 6, (m >> 3) & 7, m & 7);
    let mut n = 1usize;
    if md != 3 {
        if rm == 4 {
            let sib = *b.get(i + n)?;
            n += 1;
            if md == 0 && (sib & 7) == 5 {
                n += 4;
            }
        }
        if md == 0 && rm == 5 {
            n += 4;
        } else if md == 1 {
            n += 1;
        } else if md == 2 {
            n += 4;
        }
    }
    Some((n, md, reg, rm))
}

/// 单条指令的字节数。只覆盖本函数实际出现的形态；其余返回 `None`（调用方报错）。
pub(crate) fn insn_len(b: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    let mut opsize16 = false;
    loop {
        match *b.get(i)? {
            0x66 => {
                opsize16 = true;
                i += 1;
            }
            0xf2 | 0xf3 => i += 1,
            _ => break,
        }
    }
    let op = *b.get(i)?;
    let eat = |n: usize| Some(i + n - start);

    match op {
        0x50..=0x5f | 0x40..=0x4f | 0x90 | 0xcc | 0xc3 | 0x98..=0x9f => eat(1),
        0x68 => eat(5),
        0x6a | 0xb0..=0xb7 => eat(2),
        0xb8..=0xbf => eat(if opsize16 { 3 } else { 5 }),
        0xa1 | 0xa3 => eat(5),
        0xc2 => eat(3),
        0xeb | 0x70..=0x7f => eat(2),
        0xe8 | 0xe9 => eat(5),
        0x0f => {
            let op2 = *b.get(i + 1)?;
            match op2 {
                0x80..=0x8f => eat(6),
                0x40..=0x4f | 0xb6 | 0xb7 | 0xaf | 0x1f => {
                    let (n, _, _, _) = modrm_len(b, i + 2)?;
                    eat(2 + n)
                }
                0x05 | 0x0b | 0x31 | 0x34 => eat(2),
                _ => None,
            }
        }
        0xff => {
            let (n, _, _, _) = modrm_len(b, i + 1)?;
            eat(1 + n)
        }
        0x81 | 0x83 => {
            let (n, _, _, _) = modrm_len(b, i + 1)?;
            let imm = if op == 0x83 {
                1
            } else if opsize16 {
                2
            } else {
                4
            };
            eat(1 + n + imm)
        }
        0xc6 | 0xc7 => {
            let (n, _, reg, _) = modrm_len(b, i + 1)?;
            if reg != 0 {
                return None;
            }
            let imm = if op == 0xc6 {
                1
            } else if opsize16 {
                2
            } else {
                4
            };
            eat(1 + n + imm)
        }
        0xc1 | 0xd3 | 0xf7 => {
            let (n, _, reg, _) = modrm_len(b, i + 1)?;
            if op == 0xd3 {
                eat(1 + n)
            } else if op == 0xf7 && reg != 0 {
                eat(1 + n)
            } else if opsize16 {
                eat(1 + n + 2)
            } else {
                eat(1 + n + 1)
            }
        }
        0x8d | 0x8b | 0x89 | 0x8a | 0x88 | 0x85 | 0x84 | 0x3b | 0x39 | 0x2b | 0x29 | 0x03
        | 0x01 | 0x33 | 0x31 | 0x0b | 0x09 => {
            let (n, _, _, _) = modrm_len(b, i + 1)?;
            eat(1 + n)
        }
        _ => None,
    }
}

/// 若 `rva` 处是 `FF 25 <slot>` 形态的导入桩，返回该桩指向的 `dll!符号`。
pub(crate) fn thunk_symbol(image: &PeImage<'_>, rva: u32) -> Result<Option<String>, EntryError> {
    let Some(head) = image.read(rva, 6) else {
        return Ok(None);
    };
    if head[0] != 0xff || head[1] != 0x25 {
        return Ok(None);
    }
    let slot_va = u32::from_le_bytes(head[2..6].try_into().unwrap());
    let Some(iat_rva) = slot_va.checked_sub(image.image_base()) else {
        return Ok(None);
    };
    for desc in image.import_directory()? {
        for symbol in &desc.symbols {
            if symbol.iat_rva != iat_rva {
                continue;
            }
            let name = match symbol.name {
                ImportName::Name(n) => n.to_string(),
                ImportName::Ordinal(o) => format!("#{o}"),
            };
            return Ok(Some(format!("{}!{name}", desc.dll)));
        }
    }
    Ok(None)
}

/// 从映像里读出 `GameMain` 的结构。
///
/// 走查严格线性：遇到未覆盖的字节形态即 `UnknownOpcode`（带上位置），
/// 不跳字节、不猜长度；遇到 `ret imm16` 收尾（与 E-0035 的「唯一出口」一致）。
pub fn observe(image: &PeImage<'_>) -> Result<Entry, EntryError> {
    let (blob, base) = text_span(image)?;
    let start = GAMEMAIN_RVA
        .checked_sub(base)
        .filter(|off| (*off as usize) < blob.len())
        .ok_or(EntryError::EntryOutOfText)? as usize;

    let prologue: [u8; 8] = blob
        .get(start..start + 8)
        .ok_or(EntryError::EntryOutOfText)?
        .try_into()
        .unwrap();

    let mut pos = start;
    let mut calls = Vec::new();
    let mut instructions = 0usize;
    let mut param_bytes = None;

    while pos < blob.len() && pos - start < 512 {
        if blob[pos] == 0xcc && blob.get(pos + 1) == Some(&0xcc) {
            break;
        }
        let rva = base + pos as u32;
        let Some(len) = insn_len(blob, pos) else {
            return Err(EntryError::UnknownOpcode {
                rva,
                opcode: blob[pos],
            });
        };
        match blob[pos] {
            0xe8 => {
                let rel = i32::from_le_bytes(blob[pos + 1..pos + 5].try_into().unwrap());
                let target = (rva as i64 + 5 + rel as i64) as u32;
                let symbol = thunk_symbol(image, target)?;
                calls.push(CallSite {
                    rva,
                    target,
                    via_thunk: symbol.is_some(),
                    symbol,
                });
            }
            0xc2 => {
                param_bytes = Some(u16::from_le_bytes(
                    blob[pos + 1..pos + 3].try_into().unwrap(),
                ));
                // `ret` 本身就是一条指令：先计数再收尾（与取证解码器口径一致）。
                instructions += 1;
                pos += len;
                break;
            }
            _ => {}
        }
        instructions += 1;
        pos += len;
    }

    let param_bytes = param_bytes.ok_or(EntryError::Unterminated)?;
    let encoded_len = pos - start;
    // 出口前 20 字节内必须出现 `33 C0`（xor eax,eax）：E-0035 的「返回值恒 0」。
    // 窗口取 20 是因为 eax 清零（0x2985c）与 `ret 4`（0x29868）之间还隔着
    // cookie 校验与寄存器恢复共 9 字节，取 12 会恰好切在清零之后。
    let tail = &blob[start + encoded_len - 20..start + encoded_len];
    let returns_zero = tail.windows(2).any(|w| w == [0x33, 0xc0]);
    let ends_at_padding = blob.get(pos) == Some(&0xcc) && blob.get(pos + 1) == Some(&0xcc);

    Ok(Entry {
        prologue,
        param_bytes,
        encoded_len,
        instructions,
        calls,
        returns_zero,
        ends_at_padding,
    })
}

/// 该 RVA 是否**有文件后备**。`.data` 的 `raw_size < virtual_size` 时，尾部是
/// 加载器零填充区（E-0035 的两个全局都在这里），静态读取必须返回 `false`。
pub fn has_file_backing(image: &PeImage<'_>, rva: u32) -> bool {
    image.rva_to_offset(rva).is_some()
}
