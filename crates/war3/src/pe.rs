//! PE 静态读取基建：PE32(i386) 头 + 段表 + RVA→文件偏移换算。
//!
//! 证据：E-0001（War3.exe PE 面：i386，导入 14 DLL/497）、E-0010（Game.dll PE 面：
//! image base 0x6f000000，6 段）、E-0009（`.rdata` VA−image base ≠ 文件偏移，必须逐段换算）。
//!
//! 只实现已取证路径：`MZ`/`PE\0\0`、可选头 magic 0x10b、段表、文件映射内 RVA 读取。
//! 未取证面（导入表语义、重定位、资源目录、PE32+）不实现，遇即以错误返回，不猜。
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
        let nt = data.get(e_lfanew..e_lfanew + 24).ok_or(PeError::Truncated)?;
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

        Ok(Self {
            data,
            image_base,
            sections,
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
        self.sections.iter().find(|s| s.contains(rva))?.offset_of(rva)
    }

    /// 按 RVA 读 `len` 字节。
    pub fn read(&self, rva: u32, len: usize) -> Option<&'a [u8]> {
        let off = self.rva_to_offset(rva)? as usize;
        self.data.get(off..off.checked_add(len)?)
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
}

fn read_u16_at(data: &[u8], off: usize) -> Option<u16> {
    let b = data.get(off..off + 2)?;
    Some(u16::from_le_bytes(b.try_into().unwrap()))
}

fn read_u32_at(data: &[u8], off: usize) -> Option<u32> {
    let b = data.get(off..off + 4)?;
    Some(u32::from_le_bytes(b.try_into().unwrap()))
}
