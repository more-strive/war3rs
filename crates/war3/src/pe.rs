//! PE 静态读取基建：PE32(i386) 头 + 段表 + 数据目录 + RVA→文件偏移换算。
//!
//! 证据：E-0001（War3.exe PE 面：i386，导入 14 DLL/497）、E-0010（Game.dll PE 面：
//! image base 0x6f000000，6 段）、E-0009（`.rdata` VA−image base ≠ 文件偏移，必须逐段换算）、
//! E-0033（导入目录 19 描述符 / Storm.dll 导出 Base=101·814 项·54 具名 / Game.dll 单导出
//! `GameMain` RVA 0x297d0）。
//!
//! 只实现已取证路径：`MZ`/`PE\0\0`、可选头 magic 0x10b、段表、数据目录 0/1（导出/导入）、
//! 文件映射内 RVA 读取、`FF 15/FF 25` 间接引用槽扫描。
//! 未取证面（重定位、资源目录、延迟导入、PE32+）不实现，遇即以错误返回，不猜。
//! 越界一律 `None`/错误，不做零填充——静态数据缺失必须显式暴露。

/// PE 头/段表解析失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeError {
    /// 文件短于 DOS/NT 头所需长度。
    Truncated,
    /// 首两字节不是 `MZ`。
    BadDosMagic,
    /// `e_lfanew` 处不是 `PE\0\0`。
    BadNtSignature,
    /// 机器类型不是 i386（0x14c）。
    UnsupportedMachine(u16),
    /// 可选头 magic 不是 PE32（0x10b）。
    UnsupportedOptionalMagic(u16),
    /// 段表越界。
    SectionTableOutOfRange,
    /// 数据目录越界（可选头短于目录表所需长度）。
    DataDirectoryOutOfRange,
    /// 导入/导出目录结构越界或自相矛盾。
    BadDirectory(&'static str),
}

/// 段表条目（仅保留换算所需字段；节名只作识别用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Section {
    name: [u8; 8],
    pub virtual_address: u32,
    pub virtual_size: u32,
    pub raw_pointer: u32,
    pub raw_size: u32,
}

impl Section {
    /// 节名（截断到首个 NUL；PE 节名上限 8 字节）。
    pub fn name(&self) -> &str {
        let end = self.name.iter().position(|&b| b == 0).unwrap_or(8);
        std::str::from_utf8(&self.name[..end]).unwrap_or("")
    }

    /// 该 RVA 是否落在本段虚拟地址范围（取虚拟大小与原始大小的较大者）。
    fn contains(&self, rva: u32) -> bool {
        let span = self.virtual_size.max(self.raw_size);
        rva >= self.virtual_address && rva < self.virtual_address.saturating_add(span)
    }

    /// 文件映射内偏移（未初始化尾部返回 `None`）。
    fn offset_of(&self, rva: u32) -> Option<u32> {
        let delta = rva - self.virtual_address;
        if delta < self.raw_size {
            Some(self.raw_pointer + delta)
        } else {
            None
        }
    }
}

/// 一个载入内存的 PE 映像（只读视图）。
pub struct PeImage<'a> {
    data: &'a [u8],
    image_base: u32,
    sections: Vec<Section>,
    /// 数据目录 16 项 `(rva, size)`；PE32 可选头偏移 96 起。
    dirs: [(u32, u32); 16],
}

impl<'a> PeImage<'a> {
    /// 解析 DOS 头、NT 头与段表。
    pub fn parse(data: &'a [u8]) -> Result<Self, PeError> {
        if data.len() < 0x40 {
            return Err(PeError::Truncated);
        }
        if &data[0..2] != b"MZ" {
            return Err(PeError::BadDosMagic);
        }
        let e_lfanew = read_u32_at(data, 0x3c).ok_or(PeError::Truncated)? as usize;
        let nt = data
            .get(e_lfanew..e_lfanew + 24)
            .ok_or(PeError::Truncated)?;
        if &nt[0..4] != b"PE\0\0" {
            return Err(PeError::BadNtSignature);
        }
        let machine = u16::from_le_bytes([nt[4], nt[5]]);
        if machine != 0x14c {
            return Err(PeError::UnsupportedMachine(machine));
        }
        let section_count = u16::from_le_bytes([nt[6], nt[7]]) as usize;
        let optional_size = u16::from_le_bytes([nt[20], nt[21]]) as usize;

        let opt = e_lfanew + 24;
        let magic = read_u16_at(data, opt).ok_or(PeError::Truncated)?;
        if magic != 0x10b {
            return Err(PeError::UnsupportedOptionalMagic(magic));
        }
        let image_base = read_u32_at(data, opt + 28).ok_or(PeError::Truncated)?;

        let table = opt + optional_size;
        let end = table
            .checked_add(section_count * 40)
            .ok_or(PeError::SectionTableOutOfRange)?;
        let bytes = data
            .get(table..end)
            .ok_or(PeError::SectionTableOutOfRange)?;

        let mut sections = Vec::with_capacity(section_count);
        for chunk in bytes.chunks_exact(40) {
            let mut name = [0u8; 8];
            name.copy_from_slice(&chunk[0..8]);
            sections.push(Section {
                name,
                virtual_size: u32::from_le_bytes(chunk[8..12].try_into().unwrap()),
                virtual_address: u32::from_le_bytes(chunk[12..16].try_into().unwrap()),
                raw_size: u32::from_le_bytes(chunk[16..20].try_into().unwrap()),
                raw_pointer: u32::from_le_bytes(chunk[20..24].try_into().unwrap()),
            });
        }

        // PE32 数据目录：可选头 +96 起 16 项 `(rva, size)`。缺项按 0 处理（未提供该目录）。
        let mut dirs = [(0u32, 0u32); 16];
        for (i, slot) in dirs.iter_mut().enumerate() {
            let at = opt + 96 + i * 8;
            match (read_u32_at(data, at), read_u32_at(data, at + 4)) {
                (Some(rva), Some(size)) => *slot = (rva, size),
                _ => return Err(PeError::DataDirectoryOutOfRange),
            }
        }

        Ok(Self {
            data,
            image_base,
            sections,
            dirs,
        })
    }

    /// 映像装载基址（Game.dll = 0x6f000000，E-0005/E-0010）。
    pub fn image_base(&self) -> u32 {
        self.image_base
    }

    /// 全部段表条目（文件顺序）。
    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// 按名取段（如 `.rdata`）。
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.name() == name)
    }

    /// 绝对 VA → RVA（仅映像内）。
    pub fn va_to_rva(&self, va: u32) -> Option<u32> {
        va.checked_sub(self.image_base)
    }

    /// RVA → 文件偏移（仅文件映射内；未初始化尾部返回 `None`）。
    pub fn rva_to_offset(&self, rva: u32) -> Option<u32> {
        self.sections
            .iter()
            .find(|s| s.contains(rva))?
            .offset_of(rva)
    }

    /// 按 RVA 读 `len` 字节。
    pub fn read(&self, rva: u32, len: usize) -> Option<&'a [u8]> {
        let off = self.rva_to_offset(rva)? as usize;
        self.data.get(off..off.checked_add(len)?)
    }

    /// 按 RVA 读 u16（小端）。
    pub fn read_u16(&self, rva: u32) -> Option<u16> {
        let b = self.read(rva, 2)?;
        Some(u16::from_le_bytes(b.try_into().unwrap()))
    }

    /// 按 RVA 读 u32（小端）。
    pub fn read_u32(&self, rva: u32) -> Option<u32> {
        let b = self.read(rva, 4)?;
        Some(u32::from_le_bytes(b.try_into().unwrap()))
    }

    /// 按 RVA 读 i32（小端）。
    pub fn read_i32(&self, rva: u32) -> Option<i32> {
        let b = self.read(rva, 4)?;
        Some(i32::from_le_bytes(b.try_into().unwrap()))
    }

    /// 按 RVA 读 NUL 结尾串（最长 `max` 字节；含非可打印 ASCII 或超长即 `None`）。
    pub fn cstr(&self, rva: u32, max: usize) -> Option<&'a str> {
        let window = self.read(rva, max)?;
        let end = window.iter().position(|&b| b == 0)?;
        let bytes = &window[..end];
        if !bytes.iter().all(|&b| (32..127).contains(&b)) {
            return None;
        }
        std::str::from_utf8(bytes).ok()
    }

    /// 数据目录第 `idx` 项 `(rva, size)`；越界或未提供返回 `(0, 0)`。
    pub fn data_dir(&self, idx: usize) -> (u32, u32) {
        self.dirs.get(idx).copied().unwrap_or((0, 0))
    }

    /// 导入目录（数据目录 1）：按描述符顺序，逐 DLL 列出符号。
    ///
    /// 名称一律经 `OriginalFirstThunk`（回退 `FirstThunk`）读取；序号导入取低 16 位
    /// （高位 0x80000000 是序号标志）。`dll` 名按 PE 规则大小写不敏感，原样返回。
    pub fn import_directory(&self) -> Result<Vec<ImportDescriptor<'a>>, PeError> {
        let (rva, _size) = self.data_dir(1);
        if rva == 0 {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for i in 0..MAX_IMPORT_DESCRIPTORS {
            let desc = rva
                .checked_add(20 * i as u32)
                .ok_or(PeError::BadDirectory("导入描述符偏移溢出"))?;
            let original_first_thunk = self
                .read_u32(desc)
                .ok_or(PeError::BadDirectory("导入描述符越界"))?;
            let name_rva = self
                .read_u32(desc + 12)
                .ok_or(PeError::BadDirectory("导入描述符越界"))?;
            let first_thunk = self
                .read_u32(desc + 16)
                .ok_or(PeError::BadDirectory("导入描述符越界"))?;
            if name_rva == 0 {
                return Ok(out);
            }
            let dll = self
                .cstr(name_rva, 260)
                .ok_or(PeError::BadDirectory("导入 DLL 名不可读"))?;
            let lookup = if original_first_thunk != 0 {
                original_first_thunk
            } else {
                first_thunk
            };
            let mut symbols = Vec::new();
            for j in 0..MAX_IMPORT_THUNKS {
                let at = lookup
                    .checked_add(4 * j as u32)
                    .ok_or(PeError::BadDirectory("导入 thunk 偏移溢出"))?;
                let v = self
                    .read_u32(at)
                    .ok_or(PeError::BadDirectory("导入 thunk 越界"))?;
                if v == 0 {
                    break;
                }
                let iat_rva = first_thunk
                    .checked_add(4 * j as u32)
                    .ok_or(PeError::BadDirectory("IAT 偏移溢出"))?;
                let name = if v & 0x8000_0000 != 0 {
                    ImportName::Ordinal((v & 0xffff) as u16)
                } else {
                    ImportName::Name(
                        self.cstr(v + 2, 512)
                            .ok_or(PeError::BadDirectory("导入符号名不可读"))?,
                    )
                };
                symbols.push(ImportSymbol { name, iat_rva });
            }
            out.push(ImportDescriptor { dll, symbols });
        }
        Err(PeError::BadDirectory("导入描述符表未见终止项"))
    }

    /// 导出目录（数据目录 0）：`base` 为序号起点，`symbols` 只含真实入口（rva ≠ 0）。
    ///
    /// 名称表按 `AddressOfNameOrdinals` 的索引与函数表对齐；索引越界的名称条目按
    /// 无主处理（不臆造归属，E-0033 记录该防御行为）。
    pub fn export_directory(&self) -> Result<Option<ExportDirectory<'a>>, PeError> {
        let (rva, _size) = self.data_dir(0);
        if rva == 0 {
            return Ok(None);
        }
        let base = self
            .read_u32(rva + 16)
            .ok_or(PeError::BadDirectory("导出目录头越界"))?;
        let function_count = self
            .read_u32(rva + 20)
            .ok_or(PeError::BadDirectory("导出目录头越界"))?;
        let name_count = self
            .read_u32(rva + 24)
            .ok_or(PeError::BadDirectory("导出目录头越界"))?;
        // 三个地址表字段都是绝对 RVA（不相对导出目录基址；E-0033 实测踩过的坑）。
        let address_of_functions = self
            .read_u32(rva + 28)
            .ok_or(PeError::BadDirectory("导出目录头越界"))?;
        let address_of_names = self
            .read_u32(rva + 32)
            .ok_or(PeError::BadDirectory("导出目录头越界"))?;
        let address_of_ordinals = self
            .read_u32(rva + 36)
            .ok_or(PeError::BadDirectory("导出目录头越界"))?;

        let mut names = std::collections::HashMap::<u32, &'a str>::new();
        for i in 0..name_count.min(MAX_EXPORT_NAMES) {
            let name_rva = self
                .read_u32(address_of_names + 4 * i)
                .ok_or(PeError::BadDirectory("导出名表越界"))?;
            let idx = self
                .read_u16(address_of_ordinals + 2 * i)
                .ok_or(PeError::BadDirectory("导出序号表越界"))? as u32;
            if idx >= function_count {
                continue;
            }
            if let Some(name) = self.cstr(name_rva, 512) {
                names.insert(base + idx, name);
            }
        }

        let mut symbols = Vec::new();
        for i in 0..function_count.min(MAX_EXPORT_FUNCTIONS) {
            let func_rva = self
                .read_u32(address_of_functions + 4 * i)
                .ok_or(PeError::BadDirectory("导出函数表越界"))?;
            if func_rva == 0 {
                continue;
            }
            let ordinal = base + i;
            symbols.push(ExportSymbol {
                ordinal,
                rva: func_rva,
                name: names.get(&ordinal).copied(),
            });
        }
        Ok(Some(ExportDirectory {
            base,
            function_count,
            name_count,
            symbols,
        }))
    }

    /// 扫 `.text` 中的 `FF 15 <abs32>`（call [addr]）与 `FF 25 <abs32>`（jmp [addr]），
    /// 只保留目标落在 `slots` 内的引用。返回按 RVA 升序。
    ///
    /// 这是**字节模式**扫描，不是反汇编：命中点不含指令边界信息，调用方需按自身
    /// 证据口径使用（E-0033 用它把 Storm.dll 导出与 ADVAPI32 `Reg*` 槽关联）。
    pub fn scan_iat_refs(&self, slots: &[u32]) -> Vec<SlotRef> {
        let Some(section) = self.section(".text") else {
            return Vec::new();
        };
        let Some(blob) = self.read(section.virtual_address, section.raw_size as usize) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, pair) in blob.windows(2).enumerate() {
            if pair[0] != 0xff || (pair[1] != 0x15 && pair[1] != 0x25) {
                continue;
            }
            let Some(bytes) = blob.get(i + 2..i + 6) else {
                break;
            };
            let target = u32::from_le_bytes(bytes.try_into().unwrap());
            if slots.contains(&target) {
                out.push(SlotRef {
                    rva: section.virtual_address + i as u32,
                    slot_va: target,
                    tail_jump: pair[1] == 0x25,
                });
            }
        }
        out
    }
}

/// 导入描述符上限（防御畸形表导致的无界循环）。
const MAX_IMPORT_DESCRIPTORS: usize = 1024;
/// 单个 DLL 的导入 thunk 上限。
const MAX_IMPORT_THUNKS: usize = 8192;
/// 导出名表上限。
const MAX_EXPORT_NAMES: u32 = 65536;
/// 导出函数表上限。
const MAX_EXPORT_FUNCTIONS: u32 = 65536;

/// 导入符号：按名或按序号，二者互斥（PE 规则，序号导入置 0x80000000 标志）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportName<'a> {
    Name(&'a str),
    Ordinal(u16),
}

/// 一个导入符号及其 IAT 槽位。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportSymbol<'a> {
    pub name: ImportName<'a>,
    /// 该符号在 IAT 中的 RVA（`FF 15/FF 25` 里的绝对 VA = `image_base + iat_rva`）。
    pub iat_rva: u32,
}

/// 一个导入描述符（一个提供方 DLL）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportDescriptor<'a> {
    pub dll: &'a str,
    pub symbols: Vec<ImportSymbol<'a>>,
}

/// 一个导出符号。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportSymbol<'a> {
    pub ordinal: u32,
    pub rva: u32,
    pub name: Option<&'a str>,
}

/// 导出目录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportDirectory<'a> {
    /// 序号起点（Storm.dll = 101）。
    pub base: u32,
    /// 函数表条目数（含 rva=0 空槽）。
    pub function_count: u32,
    /// 具名导出数。
    pub name_count: u32,
    /// 真实入口（rva ≠ 0），按序号升序。
    pub symbols: Vec<ExportSymbol<'a>>,
}

impl<'a> ExportDirectory<'a> {
    /// 按序号取导出。
    pub fn by_ordinal(&self, ordinal: u32) -> Option<&ExportSymbol<'a>> {
        self.symbols.iter().find(|s| s.ordinal == ordinal)
    }

    /// 按名取导出（名称大小写敏感，PE 语义）。
    pub fn by_name(&self, name: &str) -> Option<&ExportSymbol<'a>> {
        self.symbols.iter().find(|s| s.name == Some(name))
    }

    /// 真实入口数（函数表项数减去空槽）。
    pub fn exported_count(&self) -> usize {
        self.symbols.len()
    }

    /// 序号区间归属：返回 `rva` 所在函数区间的导出序号（取 ≤ rva 的最近导出起点）。
    pub fn owner_of_rva(&self, rva: u32) -> Option<u32> {
        self.symbols
            .iter()
            .filter(|s| s.rva <= rva)
            .max_by_key(|s| s.rva)
            .map(|s| s.ordinal)
    }
}

/// `FF 15/FF 25` 间接引用命中点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotRef {
    pub rva: u32,
    pub slot_va: u32,
    /// true = `jmp [slot]`（尾跳），false = `call [slot]`。
    pub tail_jump: bool,
}

fn read_u16_at(data: &[u8], off: usize) -> Option<u16> {
    let b = data.get(off..off + 2)?;
    Some(u16::from_le_bytes(b.try_into().unwrap()))
}

fn read_u32_at(data: &[u8], off: usize) -> Option<u32> {
    let b = data.get(off..off + 4)?;
    Some(u32::from_le_bytes(b.try_into().unwrap()))
}
