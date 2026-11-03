//! 仅供集成测试的极简 MPQ 写入器
//!
//! 目的不是做通用写档器，而是给读取器提供自包含的往返测试语料
//! （表加密、扇区偏移表、zlib 扇区、单单元、文件加密、FIX_KEY 全部覆盖）。

use std::io::Write as _;
use w3mpq::crypt;

pub const SECTOR: usize = 4096;
pub const HASH_SIZE: usize = 32;

// 与 archive.rs 相同语义的标志位（测试里独立复算，交叉验证）
const EXISTS: u32 = 0x8000_0000;
const COMPRESS: u32 = 0x0000_0200;
const ENCRYPTED: u32 = 0x0001_0000;
const FIX_KEY: u32 = 0x0002_0000;
const SINGLE_UNIT: u32 = 0x0100_0000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// 扇区化、不压缩（无偏移表，连续存储）
    Stored,
    /// 扇区化 + zlib + 扇区偏移表
    Compressed,
    /// 单单元 + zlib
    SingleUnit,
    /// 单单元 + zlib + 整体加密
    EncryptedSingleUnit,
    /// 单单元 + zlib + 加密 + FIX_KEY
    FixKeyEncryptedSingleUnit,
    /// 保护图形态：哈希条目挂路径名，内容却用**裸文件名**的密钥做
    /// 扇区化加密（DotA 6.83d 的 scripts\war3map.j 实证形态）
    PathedBasenameKey,
}

struct Out {
    name: String,
    content: Vec<u8>,
    payload: Vec<u8>,
    flags: u32,
    file_pos: u32,
    /// payload 已在构建时完成加密（扇区化加密须分段处理，见 Mode::PathedBasenameKey）
    pre_encrypted: bool,
}

pub fn zlib(data: &[u8]) -> Vec<u8> {
    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(data).unwrap();
    enc.finish().unwrap()
}

/// 生成高度可压缩的伪随机内容（长游程字节）
pub fn sample(len: usize, seed: u64) -> Vec<u8> {
    let mut x = seed | 1;
    let mut v = Vec::with_capacity(len);
    while v.len() < len {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let byte = (x >> 33) as u8;
        for _ in 0..(40 + byte % 200) {
            v.push(byte);
            if v.len() == len {
                break;
            }
        }
    }
    v
}

/// 构建一个含给定文件的完整 MPQ v1 归档（附加 `(listfile)`）
pub fn build_archive(files: &[(String, Vec<u8>, Mode)]) -> Vec<u8> {
    // ---- 1. 每个文件的存储 payload 与标志 ----
    let mut outs: Vec<Out> = files
        .iter()
        .map(|(name, content, mode)| {
            let mut flags = EXISTS;
            let payload = match mode {
                Mode::Stored => content.clone(),
                Mode::Compressed => {
                    flags |= COMPRESS;
                    let n = content.len().div_ceil(SECTOR);
                    let mut offsets: Vec<u32> = Vec::with_capacity(n + 1);
                    let mut body: Vec<u8> = Vec::new();
                    for i in 0..n {
                        offsets.push(((n + 1) * 4 + body.len()) as u32);
                        let chunk = &content[i * SECTOR..((i + 1) * SECTOR).min(content.len())];
                        let mut p = vec![0x02u8];
                        p.extend_from_slice(&zlib(chunk));
                        assert!(p.len() < chunk.len(), "测试内容可压缩性不足（扇区 {i}）");
                        body.extend_from_slice(&p);
                    }
                    offsets.push(((n + 1) * 4 + body.len()) as u32);
                    let mut payload = Vec::with_capacity((n + 1) * 4 + body.len());
                    for o in &offsets {
                        payload.extend_from_slice(&o.to_le_bytes());
                    }
                    payload.extend_from_slice(&body);
                    payload
                }
                Mode::SingleUnit | Mode::EncryptedSingleUnit | Mode::FixKeyEncryptedSingleUnit => {
                    flags |= COMPRESS | SINGLE_UNIT;
                    if !matches!(mode, Mode::SingleUnit) {
                        flags |= ENCRYPTED;
                    }
                    if matches!(mode, Mode::FixKeyEncryptedSingleUnit) {
                        flags |= FIX_KEY;
                    }
                    let mut p = vec![0x02u8];
                    p.extend_from_slice(&zlib(content));
                    while p.len() % 4 != 0 {
                        p.push(0); // 加密按 u32 分组，补齐
                    }
                    p
                }
                Mode::PathedBasenameKey => {
                    // 复刻保护图：单扇区（内容 < SECTOR）+ zlib + 偏移表，
                    // 偏移表用 key-1、扇区用 key+0 分开加密；key 取自裸文件名
                    assert!(content.len() <= SECTOR, "该模式只构造单扇区形态");
                    flags |= COMPRESS | ENCRYPTED;
                    let mut sector = vec![0x02u8];
                    sector.extend_from_slice(&zlib(content));
                    while sector.len() % 4 != 0 {
                        sector.push(0);
                    }
                    assert!(sector.len() < content.len(), "测试内容可压缩性不足");
                    let base = name.rsplit(['\\', '/']).next().unwrap_or(name);
                    let key = crypt::hash_string(base, crypt::hash_type::FILE_KEY);
                    let mut table = Vec::with_capacity(8);
                    table.extend_from_slice(&8u32.to_le_bytes());
                    table.extend_from_slice(&((8 + sector.len()) as u32).to_le_bytes());
                    crypt::encrypt_block(&mut table, key.wrapping_sub(1));
                    crypt::encrypt_block(&mut sector, key);
                    let mut p = table;
                    p.extend_from_slice(&sector);
                    p
                }
            };
            Out {
                name: name.clone(),
                content: content.clone(),
                payload,
                flags,
                file_pos: 0,
                pre_encrypted: matches!(mode, Mode::PathedBasenameKey),
            }
        })
        .collect();

    // ---- 2. (listfile) ----
    let list = files
        .iter()
        .map(|(n, _, _)| n.clone())
        .collect::<Vec<_>>()
        .join("\r\n");
    let mut lp = vec![0x02u8];
    lp.extend_from_slice(&zlib(list.as_bytes()));
    while lp.len() % 4 != 0 {
        lp.push(0);
    }
    outs.push(Out {
        name: "(listfile)".into(),
        content: list.into_bytes(),
        payload: lp,
        flags: EXISTS | COMPRESS | SINGLE_UNIT,
        file_pos: 0,
        pre_encrypted: false,
    });

    // ---- 3. 布局：header(0x20) + 哈希表 + 块表 + 文件区 ----
    let n_blocks = outs.len();
    let file_region_start = 0x20 + HASH_SIZE * 16 + n_blocks * 16;
    let mut pos = file_region_start;
    for o in &mut outs {
        o.file_pos = pos as u32;
        pos += o.payload.len();
    }

    // ---- 4. 文件加密（FIX_KEY 依赖 file_pos，须在布局后；构建时已加密的跳过） ----
    for o in &mut outs {
        if o.pre_encrypted {
            continue;
        }
        if o.flags & ENCRYPTED != 0 {
            let mut key = crypt::hash_string(&o.name, crypt::hash_type::FILE_KEY);
            if o.flags & FIX_KEY != 0 {
                key = key.wrapping_add(o.file_pos) ^ o.content.len() as u32;
            }
            crypt::encrypt_block(&mut o.payload, key);
        }
    }

    // ---- 5. 哈希表 / 块表 ----
    let mut hash_table = vec![0xFFFF_FFFFu32; HASH_SIZE * 4];
    for (bi, o) in outs.iter().enumerate() {
        let mut slot = crypt::hash_string(&o.name, 0x000) as usize & (HASH_SIZE - 1);
        while hash_table[slot * 4 + 3] != 0xFFFF_FFFF {
            slot = (slot + 1) & (HASH_SIZE - 1);
        }
        hash_table[slot * 4] = crypt::hash_string(&o.name, 0x100);
        hash_table[slot * 4 + 1] = crypt::hash_string(&o.name, 0x200);
        hash_table[slot * 4 + 2] = 0;
        hash_table[slot * 4 + 3] = bi as u32;
    }
    let mut block_bytes = Vec::with_capacity(n_blocks * 16);
    for o in &outs {
        block_bytes.extend_from_slice(&o.file_pos.to_le_bytes());
        block_bytes.extend_from_slice(&(o.payload.len() as u32).to_le_bytes());
        block_bytes.extend_from_slice(&(o.content.len() as u32).to_le_bytes());
        block_bytes.extend_from_slice(&o.flags.to_le_bytes());
    }

    // ---- 6. 序列化（表加密后写出） ----
    let total = file_region_start + outs.iter().map(|o| o.payload.len()).sum::<usize>();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"MPQ\x1A");
    out.extend_from_slice(&0x20u32.to_le_bytes()); // header_size
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // v1
    out.extend_from_slice(&3u16.to_le_bytes()); // sector = 512 << 3
    out.extend_from_slice(&0x20u32.to_le_bytes()); // hash_pos
    out.extend_from_slice(&((0x20 + HASH_SIZE * 16) as u32).to_le_bytes()); // block_pos
    out.extend_from_slice(&(HASH_SIZE as u32).to_le_bytes());
    out.extend_from_slice(&(n_blocks as u32).to_le_bytes());

    let mut ht = Vec::with_capacity(hash_table.len() * 4);
    for v in &hash_table {
        ht.extend_from_slice(&v.to_le_bytes());
    }
    crypt::encrypt_block(&mut ht, crypt::hash_table_key());
    out.extend_from_slice(&ht);

    let mut bt = block_bytes;
    crypt::encrypt_block(&mut bt, crypt::block_table_key());
    out.extend_from_slice(&bt);

    for o in &outs {
        out.extend_from_slice(&o.payload);
    }
    assert_eq!(out.len(), total);
    out
}
