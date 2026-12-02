//! MPQ 压缩扇区表截断/越界的错误面验收（E-0006/E-0007/E-0043/E-0237 读序的公共入口）。
//!
//! 全部输入为自造字节的最小合成归档，经 `Archive::open` 打开后走 `read_file`：
//! 1. 正常扇区表 → 读出与该扇区载荷逐字节相等的文件；
//! 2. `disk_size` 小于偏移表长度（`4*(n+1)`）→ 返回可诊断的 I/O 错误而非 panic；
//! 3. 物理文件在扇区数据中途截断 → 返回带上下文的 I/O 错误；
//! 4. 扇区偏移越出 `disk_size` → 返回错误。
//!
//! 合成布局：头 32B + hash 表 4 槽（64B）+ block 表 1 条（16B）+ 文件区（偏移 112）。
//! 双表按 Storm 同款 key 加密，文件按 `0x200` 标记分发族登记（扇区尺寸 0x200）。

use std::path::{Path, PathBuf};

use war3::mpq::{Archive, CryptTable, TableKey, MAGIC};

const HEADER_LEN: usize = 32;
const HASH_SIZE: usize = 4;
const HASH_POS: usize = HEADER_LEN;
const BLOCK_POS: usize = HASH_POS + HASH_SIZE * 16;
const DATA_POS: usize = BLOCK_POS + 16;

fn put_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// 测试侧加密器：与 `CryptTable::decrypt` 共用同一条 mask/key 演化，但 `ch` 用
/// **明文**（输入字）推进——这正是 Storm 写侧的更新口径，故 `decrypt(encrypt(p)) == p`。
///
/// 产品侧只落读侧 Decrypt（E-0006）；`CryptTable` 不暴露表体，这里按同一生成式
/// 重建 0x500 表仅供合成密文用。
struct Encryptor([u32; 0x500]);

impl Encryptor {
    fn new() -> Self {
        let mut table = [0u32; 0x500];
        let mut v: u32 = 0x100001;
        let next = |v: &mut u32| -> u32 {
            *v = (v.wrapping_mul(125).wrapping_add(3)) % 0x2aaaab;
            *v
        };
        for i in 0..0x100 {
            for row in 0..5 {
                let hi = next(&mut v);
                let lo = next(&mut v);
                table[row * 0x100 + i] = (hi << 16) | (lo & 0xffff);
            }
        }
        Self(table)
    }

    fn encrypt(&self, data: &mut [u8], key: u32) {
        let mut ch: u32 = 0xeeee_eeee;
        let mut key = key;
        for dword in data.chunks_exact_mut(4) {
            ch = ch.wrapping_add(self.0[0x400 + (key & 0xff) as usize]);
            let plain = u32::from_le_bytes(dword.try_into().unwrap());
            let cipher = plain ^ ch.wrapping_add(key);
            dword.copy_from_slice(&cipher.to_le_bytes());
            ch = ch.wrapping_mul(33).wrapping_add(3).wrapping_add(plain);
            key = (key >> 11) | (!key).wrapping_shl(21).wrapping_add(0x1111_1111);
        }
    }
}

/// 构造最小合成归档：`disk` 是文件区（偏移 112 起）的原始字节。
fn synth_archive(name: &[u8], real_size: u32, disk: &[u8]) -> Vec<u8> {
    let crypt = CryptTable::new();
    let total = DATA_POS + disk.len();
    let mut out = vec![0u8; total];

    out[0..4].copy_from_slice(&MAGIC);
    put_u32(&mut out, 4, HEADER_LEN as u32); // header_size
    put_u32(&mut out, 8, total as u32); // archive_size
    out[12..14].copy_from_slice(&0u16.to_le_bytes()); // format_version
    out[14..16].copy_from_slice(&0u16.to_le_bytes()); // block_size_shift=0 → 扇区 0x200
    put_u32(&mut out, 16, HASH_POS as u32);
    put_u32(&mut out, 20, BLOCK_POS as u32);
    put_u32(&mut out, 24, HASH_SIZE as u32);
    put_u32(&mut out, 28, 1);

    // hash 表：只占 find 的首探测槽，其余为空位。
    let enc = Encryptor::new();
    let mut hash = vec![0xffu8; HASH_SIZE * 16];
    for i in 0..HASH_SIZE {
        put_u32(&mut hash, i * 16, 0);
        put_u32(&mut hash, i * 16 + 4, 0);
        put_u32(&mut hash, i * 16 + 8, 0);
        put_u32(&mut hash, i * 16 + 12, 0xffff_ffff);
    }
    let slot = (crypt.hash_string(name, 0) as usize) & (HASH_SIZE - 1);
    put_u32(&mut hash, slot * 16, crypt.hash_string(name, 1));
    put_u32(&mut hash, slot * 16 + 4, crypt.hash_string(name, 2));
    put_u32(&mut hash, slot * 16 + 12, 0);
    let hash_plain = hash.clone();
    let hash_key = crypt.table_key(TableKey::Hash);
    enc.encrypt(&mut hash, hash_key);
    let mut round = hash.clone();
    crypt.decrypt(&mut round, hash_key);
    assert_eq!(round, hash_plain, "测试加密器与产品解密器不自洽");
    out[HASH_POS..HASH_POS + hash.len()].copy_from_slice(&hash);

    // block 表：存在位 + 0x200 标记分发族。
    let mut blk = [0u8; 16];
    put_u32(&mut blk, 0, DATA_POS as u32);
    put_u32(&mut blk, 4, disk.len() as u32);
    put_u32(&mut blk, 8, real_size);
    put_u32(&mut blk, 12, 0x8000_0000 | 0x0000_0200);
    enc.encrypt(&mut blk, crypt.table_key(TableKey::Block));
    out[BLOCK_POS..BLOCK_POS + 16].copy_from_slice(&blk);

    out[DATA_POS..].copy_from_slice(disk);
    out
}

fn temp_path(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "war3rs_mpq_sector_{tag}_{}.bin",
        std::process::id()
    ))
}

fn open_synth(tag: &str, bytes: &[u8]) -> (PathBuf, Archive) {
    let path = temp_path(tag);
    std::fs::write(&path, bytes).expect("写合成归档");
    let arch = Archive::open(&path).expect("合成归档应可打开");
    (path, arch)
}

fn cleanup(path: &Path) {
    let _ = std::fs::remove_file(path);
}

#[test]
fn valid_sector_reads_exact_bytes() {
    let payload: Vec<u8> = (0u8..16).collect();
    let mut disk = vec![0u8; 8 + payload.len()];
    put_u32(&mut disk, 0, 8); // 表后即数据
    put_u32(&mut disk, 4, (8 + payload.len()) as u32);
    disk[8..].copy_from_slice(&payload);

    let name = b"Test\\ValidSector.bin";
    let bytes = synth_archive(name, payload.len() as u32, &disk);
    let (path, mut arch) = open_synth("valid", &bytes);
    let got = arch
        .read_file(&CryptTable::new(), name)
        .expect("有效扇区应读出");
    assert_eq!(got, payload, "读出字节须与扇区载荷逐字节一致");
    cleanup(&path);
}

#[test]
fn truncated_sector_table_returns_diagnosable_err() {
    // disk_size=4 < 4*(n+1)=8：偏移表放不下。修复前 raw[..8] 会 panic。
    let name = b"Test\\TruncTable.bin";
    let bytes = synth_archive(name, 16, &[0u8; 4]);
    let (path, mut arch) = open_synth("trunc_table", &bytes);
    let err = arch
        .read_file(&CryptTable::new(), name)
        .expect_err("截断扇区表须返回 Err");
    let msg = err.to_string();
    assert!(msg.contains("扇区表截断"), "错误须可诊断：{msg}");
    assert!(msg.contains("disk_size=4"), "错误须带盘上长度：{msg}");
    cleanup(&path);
}

#[test]
fn physically_truncated_file_returns_diagnosable_err() {
    // 表声明 disk_size=24，但文件在文件区只留 16B：read_exact 截断。
    let name = b"Test\\TruncFile.bin";
    let mut disk = vec![0u8; 8 + 16];
    put_u32(&mut disk, 0, 8);
    put_u32(&mut disk, 4, 24);
    let bytes = synth_archive(name, 16, &disk);
    let cut = bytes[..DATA_POS + 16].to_vec();
    let (path, mut arch) = open_synth("trunc_file", &cut);
    let err = arch
        .read_file(&CryptTable::new(), name)
        .expect_err("物理截断须返回 Err");
    let msg = err.to_string();
    assert!(msg.contains("扇区数据读取失败"), "错误须可诊断：{msg}");
    assert!(msg.contains("disk_size=24"), "错误须带盘上长度：{msg}");
    cleanup(&path);
}

#[test]
fn out_of_bounds_sector_offset_returns_err() {
    // 偏移表两项合法可读（8B），但第二项 1000 越出 disk_size=24。
    let name = b"Test\\OobSector.bin";
    let mut disk = vec![0u8; 24];
    put_u32(&mut disk, 0, 8);
    put_u32(&mut disk, 4, 1000);
    let bytes = synth_archive(name, 16, &disk);
    let (path, mut arch) = open_synth("oob", &bytes);
    let err = arch
        .read_file(&CryptTable::new(), name)
        .expect_err("越界扇区须返回 Err");
    assert!(
        err.to_string().contains("扇区表边界越界"),
        "错误须指明边界越界：{err}"
    );
    cleanup(&path);
}
