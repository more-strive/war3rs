//! MPQ 归档解析（P0 产品切片：E-0003 头 → E-0006 双表/定位/抽取）。
//!
//! 证据锚：docs/EVIDENCE.md E-0003（装载序）、E-0006（Storm.dll crypt 链与双表）。
//! 基准档：testdata/WarcraftIIIFrozenThrone/war3.mpq
//! sha256 0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c（451,831,950 B）。
//! 摘要 `evidence/summaries/e0006-mpq-war3-tables.txt`。

pub mod adpcm;
pub mod chain;
pub mod crypt;
pub mod explode;
pub mod huffman;
pub mod inflate;
pub mod lookup;

pub use crypt::{CryptTable, TableKey};

/// MPQ v0 头（UserData 之后/档首）：字段序为格式事实，不得增删重排。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderV0 {
    pub header_size: u32,
    pub archive_size: u32,
    pub format_version: u16,
    pub block_size_shift: u16,
    pub hash_table_pos: u32,
    pub block_table_pos: u32,
    pub hash_size: u32,
    pub block_count: u32,
}

/// 档首 magic："MPQ\x1a"。
pub const MAGIC: [u8; 4] = *b"MPQ\x1a";

/// 从档首字节解析 v0 头。buf 须 ≥ 32 字节；magic 不符返回 None。
pub fn parse_header_v0(buf: &[u8]) -> Option<HeaderV0> {
    if buf.len() < 32 || buf[..4] != MAGIC {
        return None;
    }
    let u16at = |o: usize| u16::from_le_bytes([buf[o], buf[o + 1]]);
    fn u32at(buf: &[u8], o: usize) -> Option<u32> {
        Some(u32::from_le_bytes(buf.get(o..o + 4)?.try_into().ok()?))
    }
    Some(HeaderV0 {
        header_size: u32at(buf, 4)?,
        archive_size: u32at(buf, 8)?,
        format_version: u16at(12),
        block_size_shift: u16at(14),
        hash_table_pos: u32at(buf, 16)?,
        block_table_pos: u32at(buf, 20)?,
        hash_size: u32at(buf, 24)?,
        block_count: u32at(buf, 28)?,
    })
}

/// hash 表条目（盘上 16B；FUN_15020940 逐字段实证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HashEntry {
    pub name1: u32,
    pub name2: u32,
    /// +8：低 16 位 locale，+10 平台字节（FUN_15020940 以 short/char 分取）。
    pub locale_platform: u32,
    /// +0xc：block 表索引；0xffffffff=空位、0xfffffffe=已删。
    pub block_index: u32,
}

/// block 表条目（盘上 16B；FUN_1501fbe0/FUN_15020080 字段语义实证，E-0006 §三）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockEntry {
    /// +0：档内相对偏移；flags&0xff00 压缩族时此处为扇区偏移表。
    pub offset: u32,
    /// +4：盘上总长（含扇区表）。
    pub disk_size: u32,
    /// +8：实长（读取上界；末扇区实长 = real & (sector-1)）。
    pub real_size: u32,
    /// +0xc：0x80000000 存在位；0xff00 压缩族（0x100 explode/0x200 标记分发）；
    /// 0x10000 扇区密钥加密；0x1ff00 补丁族掩码。
    pub flags: u32,
}

impl BlockEntry {
    /// FUN_1501f850：存在位（符号位）。
    pub fn exists(&self) -> bool {
        (self.flags & FLAG_EXISTS) != 0
    }

    /// FUN_1501fbe0：压缩族（0xff00）。
    pub fn compression(&self) -> u32 {
        self.flags & 0xff00
    }
}

/// 存在位（FUN_1501f850）。
pub const FLAG_EXISTS: u32 = 0x8000_0000;
/// 0x0ff00 压缩族：`0x100` explode 直解、`0x200` 标记字节多法分发。
pub const FLAG_COMPRESSION: u32 = 0x0000_ff00;
/// 0x100 explode 直解族（E-0006）。
pub const FLAG_IMPLODE: u32 = 0x0000_0100;
/// 0x200 标记分发族（E-0006）。
pub const FLAG_COMPRESS: u32 = 0x0000_0200;
/// 扇区/单元密钥加密（E-0007）。
pub const FLAG_ENCRYPTED: u32 = 0x0001_0000;
/// 文件密钥调整（E-0007：表 key−1、扇区 key+序号、`((offset−archive_pos)+key)^real_size`）。
pub const FLAG_FIX_KEY: u32 = 0x0002_0000;
/// 单块单元：整文件**一条**压缩流，偏移处即 `{标记, 载荷}`，无扇区偏移表（E-0043）。
pub const FLAG_SINGLE_UNIT: u32 = 0x0100_0000;
/// 扇区 CRC：扇区偏移表尾部多一个 dword（全档 CRC），表长 4*(n+2)（E-0043）。
pub const FLAG_SECTOR_CRC: u32 = 0x0400_0000;

/// 压缩标记合法位（FUN_15015bf0：`marker & 0x34` 非零即拒）。
pub const MARKER_ILLEGAL_BITS: u8 = 0x34;
/// 分发表里出现过的全部标记位（`0x80|0x40|0x08|0x02|0x01`，E-0043 逐字节读表）。
pub const MARKER_ALL_BITS: u8 = 0xcb;
/// 各标记位的解码器入口 RVA（表项 `{mask, func}`，Storm.dll 基址 0x15000000）。
///
/// 五个槽的算法体已全部转录落码（E-0006/E-0025 zlib、explode；E-0237 huffman、adpcm），
/// 此表仍按事实保留：它就是分发表 `0x15042190..=0x150421b7` 的登记内容。
pub const MARKER_ENTRY_RVA: [(u8, u32); 5] = [
    (0x01, 0x1_4980),
    (0x02, 0x1_47d0),
    (0x08, 0x1_4700),
    (0x40, 0x1_4850),
    (0x80, 0x1_48d0),
];

/// 分发表在档内的**实际次序**（`0x15042190` 起：`0x40`/`0x80`/`0x01`/`0x02`/`0x08`）。
///
/// `FUN_15015bf0` 逐项逆序消费该表，故多法链的解码次序就是本常量的正序：
/// `0x41` → 先 Huffman（还原 ADPCM 流）再 ADPCM（还原 PCM）；`0x81` 同理换双通道。
/// 这是 E-0237 事实③在语料上的唯一观测结论（2863 名 MULTI_METHOD_CHAIN 全部只出现
/// `0x41`/`0x81` 两种双法组合）。
pub const CHAIN_ORDER: [u8; 5] = [0x08, 0x02, 0x01, 0x80, 0x40];

/// hash 表条目空位/已删哨兵（FUN_15020940）。
pub const HASH_ENTRY_FREE: u32 = 0xffff_ffff;
pub const HASH_ENTRY_DELETED: u32 = 0xffff_fffe;

/// 解密并解析 hash 表（FUN_15020af0：读 hash_size*16B，键 "(hash table)"@type3）。
///
/// buf 长度须为 16 的倍数；解密按 u32 就地进行。
pub fn parse_hash_table(buf: &mut [u8], crypt: &CryptTable) -> Vec<HashEntry> {
    let key = crypt.table_key(TableKey::Hash);
    crypt.decrypt(buf, key);
    buf.chunks_exact(16)
        .map(|c| HashEntry {
            name1: u32::from_le_bytes(c[0..4].try_into().unwrap()),
            name2: u32::from_le_bytes(c[4..8].try_into().unwrap()),
            locale_platform: u32::from_le_bytes(c[8..12].try_into().unwrap()),
            block_index: u32::from_le_bytes(c[12..16].try_into().unwrap()),
        })
        .collect()
}

/// 解密并解析 block 表（FUN_15020af0：读 block_count*16B，键 "(block table)"@type3）。
pub fn parse_block_table(buf: &mut [u8], crypt: &CryptTable) -> Vec<BlockEntry> {
    let key = crypt.table_key(TableKey::Block);
    crypt.decrypt(buf, key);
    buf.chunks_exact(16)
        .map(|c| BlockEntry {
            offset: u32::from_le_bytes(c[0..4].try_into().unwrap()),
            disk_size: u32::from_le_bytes(c[4..8].try_into().unwrap()),
            real_size: u32::from_le_bytes(c[8..12].try_into().unwrap()),
            flags: u32::from_le_bytes(c[12..16].try_into().unwrap()),
        })
        .collect()
}

/// 打开的 MPQ 归档：v0 头 + 已解密双表。
pub struct Archive {
    pub header: HeaderV0,
    pub hash_table: Vec<HashEntry>,
    pub block_table: Vec<BlockEntry>,
    /// "MPQ\x1a" 的档内偏移（FUN_15020af0 扫描结果；文件密钥调整用它）。
    /// 基准档形态（war3.mpq）恒 0；嵌套档（E-0212 地图容器）偏移语义见 [`Archive::open_at`]。
    archive_pos: u32,
    /// MPQ 头在宿主文件中的绝对偏移（E-0212 增补：HM3W 地图容器内嵌 MPQ@0x200，
    /// 六图一致）。block 表/扇区表偏移字段相对 MPQ 头，读取时统一加此基。
    base: u64,
    file: std::fs::File,
}

impl Archive {
    /// 打开归档：档首 v0 头 + 双表读取解密（FUN_15020af0 转录；档首即 magic 的
    /// 基准档路径——War3.mpq 无 UserData 前缀，E-0006 §四实测）。
    pub fn open(path: &std::path::Path) -> std::io::Result<Self> {
        Self::open_at(path, 0)
    }

    /// 在宿主文件 `base` 偏移处打开内嵌 MPQ（E-0212 事实C：HM3W 地图容器统一
    /// 内嵌 MPQ 头@0x200）。取证侧等价实现=切出 MPQ 起始按 0 基打开
    /// （probe_e0212_fmt.py），此处免复制直读。0x20000 密钥调整用 block 表
    /// offset 字段原值（相对 MPQ 头），与 base 无关——archive_pos 保持 0。
    pub fn open_at(path: &std::path::Path, base: u64) -> std::io::Result<Self> {
        use std::io::{Read, Seek, SeekFrom};
        let mut file = std::fs::File::open(path)?;
        let mut head = [0u8; 32];
        file.seek(SeekFrom::Start(base))?;
        file.read_exact(&mut head)?;
        let header =
            parse_header_v0(&head).ok_or_else(|| std::io::Error::other("MPQ magic/头解析失败"))?;
        let crypt = CryptTable::new();

        let mut hbuf = vec![0u8; header.hash_size as usize * 16];
        file.seek(SeekFrom::Start(base + header.hash_table_pos as u64))?;
        file.read_exact(&mut hbuf)?;
        let hash_table = parse_hash_table(&mut hbuf, &crypt);

        let mut bbuf = vec![0u8; header.block_count as usize * 16];
        file.seek(SeekFrom::Start(base + header.block_table_pos as u64))?;
        file.read_exact(&mut bbuf)?;
        let block_table = parse_block_table(&mut bbuf, &crypt);

        Ok(Self {
            header,
            hash_table,
            block_table,
            archive_pos: 0,
            base,
            file,
        })
    }

    /// 扇区尺寸（FUN_15020af0：0x200 << (shift&0x1f)）。
    pub fn sector_size(&self) -> u32 {
        0x200u32 << (self.header.block_size_shift & 0x1f)
    }

    /// 按名查找（FUN_15020940，locale/平台中性）。
    ///
    /// `idx = HashString(name,0) & (hash_size-1)` 线性探测；命中要求
    /// name1/name2 全等且非已删；空位终止。返回 (slot, block 序号)。
    pub fn find(&self, crypt: &CryptTable, name: &[u8]) -> Option<(usize, u32)> {
        let n0 = crypt.hash_string(name, 0);
        let n1 = crypt.hash_string(name, 1);
        let n2 = crypt.hash_string(name, 2);
        let mask = self.header.hash_size - 1;
        let start = (n0 & mask) as usize;
        let mut idx = start;
        loop {
            let e = self.hash_table[idx];
            if e.block_index == HASH_ENTRY_FREE {
                return None;
            }
            if e.name1 == n1 && e.name2 == n2 && e.block_index != HASH_ENTRY_DELETED {
                return Some((idx, e.block_index));
            }
            idx = (idx + 1) & mask as usize;
            if idx == start {
                return None;
            }
        }
    }

    /// 抽取整个文件（FUN_1501fbe0 + E-0007 文件密钥/扇区加密路径转录 + E-0043 单块单元）。
    ///
    /// 支持面（证据闭合）：非压缩直读；`0x200` 族扇区表 + 逐扇区 stored/标记分发
    /// （`0x02` zlib 1.1.3、`0x08` explode、`0x01` Huffman、`0x40`/`0x80` ADPCM 单/双通道，
    /// 以及 `0x41`/`0x81` 两种双法链——E-0006/E-0025/E-0237）；`0x01000000` 单块单元
    /// （整文件一条 `{标记, 载荷}`，E-0043 语料 58 例）；`0x04000000` 扇区 CRC
    /// （表体 4*(n+2)，偏移项仍是前 n+1 个）；0x10000 扇区密钥（表 key−1、扇区 key+序号，
    /// E-0007）；0x20000 密钥调整（(offset−archive_pos+key)^real_size）。
    ///
    /// 不支持面显式报错、不猜实现：`0x100` 整档 explode 直解（四档语料零样本）；
    /// 标记残留位 `0x34`（`0x04`/`0x10`/`0x20`，`FUN_15015bf0` 的 `jne` 分支）。
    pub fn read_file(&mut self, crypt: &CryptTable, name: &[u8]) -> std::io::Result<Vec<u8>> {
        use std::io::{Read, Seek, SeekFrom};
        let (_, bi) = self.find(crypt, name).ok_or_else(|| {
            std::io::Error::other(format!("文件未命中: {}", String::from_utf8_lossy(name)))
        })?;
        let block = self.block_table[bi as usize];
        if !block.exists() {
            return Err(std::io::Error::other("block 条目无存在位"));
        }
        let sector = self.sector_size() as usize;
        if block.compression() == 0 {
            // 非压缩：数据在 offset 处，长 real_size（FUN_15020830 直读路径）。
            let mut out = vec![0u8; block.real_size as usize];
            self.file
                .seek(SeekFrom::Start(self.base + block.offset as u64))?;
            self.file.read_exact(&mut out)?;
            return Ok(out);
        }
        // E-0007：文件密钥 = HashString(基名,3)；0x20000 位时 (offset−archive_pos+key)^real_size。
        // 单块单元与扇区族共用同一条密钥规则（E-0043：语料 58 例单块单元均未加密，
        // 解密与否由 0x10000 位决定，与密钥规则无关；两者分离，互不假设）。
        let mut key = crypt.hash_string(base_name(name), 3);
        if block.flags & FLAG_FIX_KEY != 0 {
            key = block
                .offset
                .wrapping_sub(self.archive_pos)
                .wrapping_add(key)
                ^ block.real_size;
        }
        if block.flags & FLAG_SINGLE_UNIT != 0 {
            return self.read_single_unit(&block, crypt, key);
        }
        if block.real_size == 0 {
            // 空档：语料 1 例（War3x.mpq 的 war3x.txt 占位，flag=0x80030200、disk=real=0）。
            // 无扇区表可读（n=0），直接回空，不按 n=0 去切表。
            return Ok(Vec::new());
        }
        if block.compression() & FLAG_COMPRESS == 0 {
            // 0x100：整文件一条 explode 流、无扇区表。E-0006 记了语义，但四档语料零样本
            // （E-0043 直方图），无真档可验，故显式报错而非按语义猜实现。
            return Err(std::io::Error::other(format!(
                "0x100 整档 explode 直解槽未实现（语料零样本，flag={:#x}）",
                block.flags
            )));
        }
        // 0x200 族：盘上布局 = 扇区偏移表 + 各扇区数据（FUN_1501fbe0）。
        let n = (block.real_size as usize + sector - 1) / sector; // FUN_15022d20 SFile.cpp:0x122e
        let mut raw = vec![0u8; block.disk_size as usize];
        self.file
            .seek(SeekFrom::Start(self.base + block.offset as u64))?;
        self.file.read_exact(&mut raw).map_err(|e| {
            std::io::Error::other(format!(
                "扇区数据读取失败（offset={:#x}，disk_size={}）：{e}",
                block.offset, block.disk_size
            ))
        })?;
        // E-0043：0x04000000（扇区 CRC）时扇区偏移表尾部多一个 dword（全档 CRC），
        // 表体为 4*(n+2) 字节；偏移项仍是前 n+1 个，故「按表取值」的读法不变。
        let tbl_len = 4 * (n + 1);
        // 扇区表须能完整落入 disk_size；盘上截断时显式报错，不让切片 panic，
        // 也不把表项当扇区数据继续读。
        if tbl_len > raw.len() {
            return Err(std::io::Error::other(format!(
                "扇区表截断：{n} 扇区需偏移表 {tbl_len} B，盘上仅 {} B（offset={:#x}，disk_size={}）",
                raw.len(),
                block.offset,
                block.disk_size
            )));
        }
        let table: Vec<u32> = {
            let region = &mut raw[..tbl_len];
            if block.flags & 0x1_0000 != 0 {
                crypt.decrypt(region, key.wrapping_sub(1)); // 表区整块 key−1
            }
            region
                .chunks_exact(4)
                .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
                .collect()
        };
        let mut out = Vec::with_capacity(block.real_size as usize);
        for k in 0..n {
            let start = table[k] as usize;
            let end = table[k + 1] as usize;
            if end <= start || end > raw.len() {
                return Err(std::io::Error::other("扇区表边界越界"));
            }
            let mut data = raw[start..end].to_vec();
            if block.flags & 0x1_0000 != 0 {
                crypt.decrypt(&mut data, key.wrapping_add(k as u32)); // 扇区 key+序号，长 &~3
            }
            let mut real = sector;
            if k == n - 1 {
                let tail = block.real_size as usize & (sector - 1);
                if tail != 0 {
                    real = tail;
                }
            }
            if data.len() == real {
                // 不可压缩扇区原样存储（FUN_15015bf0 等长 memcpy）。**此判先于看标记**，
                // 也是 E-0182 事实③「0x10/0x20 残留位张力」的裁决口径：语料里 69 例
                // 首字节为 0x52/0x72/0x75 的扇区全部命中本支（等长），标记字节只是音频
                // 数据的首字节，从未被当过标记（E-0237 事实④）。
                out.extend_from_slice(&data);
                continue;
            }
            let marker = *data
                .first()
                .ok_or_else(|| std::io::Error::other("空扇区"))?;
            let decoded =
                decompress_marked(marker, &data[1..], real, block.flags).map_err(|e| {
                    // 扇区序号进错误串：多扇区档定位到具体扇区，免得只看到「第 1/2 级」。
                    std::io::Error::other(format!("扇区 {k}/{n}（{}/{real} B）：{e}", data.len()))
                })?;
            out.extend_from_slice(&decoded);
        }
        if out.len() != block.real_size as usize {
            return Err(std::io::Error::other(format!(
                "抽取长度 {} ≠ 实长 {}",
                out.len(),
                block.real_size
            )));
        }
        Ok(out)
    }

    /// 单块单元抽取（`0x01000000`；E-0043 直方图语料 **58 例**：war3.mpq 34 / War3x.mpq 24）。
    ///
    /// 盘上 = 偏移处**一条** `{标记, 载荷}`：`disk_size` 是压缩后长、`real_size` 是解开后长，
    /// **没有扇区偏移表**。此前本模块把它按扇区族读，把标记字节当成首个偏移项，
    /// 必然越界报错——这 58 个文件（`(PC)*.html`、`war3x.txt` 等）此前一律打不开。
    fn read_single_unit(
        &mut self,
        block: &BlockEntry,
        crypt: &CryptTable,
        key: u32,
    ) -> std::io::Result<Vec<u8>> {
        use std::io::{Read, Seek, SeekFrom};
        let mut data = vec![0u8; block.disk_size as usize];
        self.file
            .seek(SeekFrom::Start(self.base + block.offset as u64))?;
        self.file.read_exact(&mut data)?;
        if block.flags & FLAG_ENCRYPTED != 0 {
            crypt.decrypt(&mut data, key); // 单块单元无扇区序号，直接用文件键
        }
        let real = block.real_size as usize;
        if data.len() == real {
            return Ok(data); // 不可压缩单元：与实物等长，原样返回
        }
        let marker = *data
            .first()
            .ok_or_else(|| std::io::Error::other("空单元"))?;
        let out = decompress_marked(marker, &data[1..], real, block.flags)?;
        if out.len() != real {
            return Err(std::io::Error::other(format!(
                "单块单元解出长度 {} ≠ 实长 {real}",
                out.len()
            )));
        }
        Ok(out)
    }
}

/// 标记字节 → 解码器入口 RVA（表项事实，非推断；表体 5 对见 E-0043）。
pub fn marker_entry_rva(marker: u8) -> Option<u32> {
    MARKER_ENTRY_RVA
        .iter()
        .find(|(m, _)| *m == marker)
        .map(|(_, r)| *r)
}

/// 标记字节分发（FUN_15015bf0，表 `0x15042190..=0x150421b7`，E-0043 逐字节读出）。
///
/// `payload` 为标记之后的载荷；`expect` 为扇区/单元的解压目标长度（`0x08` 由流自身定长）。
///
/// 五个槽的算法体均已转录（E-0006/E-0025 zlib、explode；E-0237 huffman、adpcm），多法链
/// 按 [`CHAIN_ORDER`]（分发表逆序）逐级应用——`0x41`=Huffman→ADPCM 在此语料上已验证到
/// 字节级（`RainOfFireLoop1.wav` 全程 176444B；2863 名全量见 E-0237 附件）。
///
/// 残留位 `0x34`（`0x04`/`0x10`/`0x20`）仍按 `FUN_15015bf0` 的 `jne` 拒绝：语料里
/// 出现过 `0x52`/`0x72`/`0x75` 三种「疑似残留位标记」，但 69 例**全部是等长存储扇区**
/// （`len == expect`，标记字节根本不参与判定，只是首字节恰好是这些值）——E-0237 事实④。
pub fn decompress_marked(
    marker: u8,
    payload: &[u8],
    expect: usize,
    flags: u32,
) -> std::io::Result<Vec<u8>> {
    if marker & MARKER_ILLEGAL_BITS != 0 {
        return Err(std::io::Error::other(format!(
            "非法压缩标记 {marker:#x}（0x34 三位为非法位，FUN_15015bf0 直接返回失败）"
        )));
    }
    let methods = (marker & MARKER_ALL_BITS).count_ones();
    if methods == 0 {
        return Err(std::io::Error::other(format!(
            "压缩标记 {marker:#x} 无任何方法位（合法集 {MARKER_ALL_BITS:#x}）"
        )));
    }
    let mut cur = payload.to_vec();
    let mut stage = 0u32;
    for bit in CHAIN_ORDER {
        if marker & bit == 0 {
            continue;
        }
        stage += 1;
        let decoded = match bit {
            0x01 => huffman::decompress(&cur, expect),
            0x02 => inflate::zlib_decompress(&cur, expect),
            0x08 => explode::explode(&cur),
            0x80 => adpcm::decompress(&cur, expect, adpcm::CHANNELS_STEREO),
            _ => adpcm::decompress(&cur, expect, adpcm::CHANNELS_MONO),
        };
        cur = decoded.map_err(|e| {
            std::io::Error::other(format!(
                "压缩标记 {marker:#x} 第 {stage}/{methods} 级（位 {bit:#x}）解码失败：{e}；\
                 flag={flags:#x}"
            ))
        })?;
    }
    Ok(cur)
}

/// 基名提取（FUN_15022d20 + FUN_1503a610 strrchr 语义，E-0007）：
/// 最后一个 ':' 之后、再最后一个 '\' 之后。
pub fn base_name(name: &[u8]) -> &[u8] {
    let mut p = name;
    if let Some(i) = p.iter().rposition(|&b| b == b':') {
        p = &p[i + 1..];
    }
    if let Some(i) = p.iter().rposition(|&b| b == b'\\') {
        p = &p[i + 1..];
    }
    p
}
