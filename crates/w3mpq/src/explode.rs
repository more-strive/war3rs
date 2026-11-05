//! PKWARE DCL（Data Compression Library）implode 解压——explode
//!
//! 84 张 RoC 官方图的 `war3map.wts` 扇区用 mask=0x08 压缩（ADR-0001 回访实测），
//! 本模块按 StormLib `pklib/explode.c`（Copyright Ladislav Zezula 2003）逐位等价
//! 移植：LSB-first 位流 + 长度/距离两张反射查表，无自定义树——DCL 的两张
//! 「Huffman 树」其实是引擎内建固定码表（与 PKZIP implode 的动态树不同）。
//!
//! 流格式：`[ctype][dsize_bits][位流...]`——ctype 0=BINARY（war3 实测唯一形态；
//! 1=ASCII 未实现记余量，真语料命中再补）；dsize_bits ∈ 4..=6 → 词典 1K/2K/4K。

use crate::error::{MpqError, Result};

/// 输出上限：正常 DCL 单元是一个 4 KiB 扇区；给单单元整文件留量到 4 MiB。
/// fuzz 变异体会构造重复巨串，无上限即内存炸弹（§no-panic 契约面）。
const MAX_OUT: usize = 4 << 20;

/// 距离槽位的码长（`GenDecodeTabs` 的步长 = `1 << 码长`；与 C 参考同为 4×16 布局）
const DIST_BITS: [u8; 0x40] = [
    0x02, 0x04, 0x04, 0x05, 0x05, 0x05, 0x05, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06,
    0x06, //
    0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07,
    0x07, //
    0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07,
    0x07, //
    0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08,
];

/// 距离槽位的首码（查表索引的起始位置；后写槽位覆盖先写）
const DIST_CODE: [u8; 0x40] = [
    0x03, 0x0D, 0x05, 0x19, 0x09, 0x11, 0x01, 0x3E, 0x1E, 0x2E, 0x0E, 0x36, 0x16, 0x26, 0x06, 0x3A,
    0x1A, 0x2A, 0x0A, 0x32, 0x12, 0x22, 0x42, 0x02, 0x7C, 0x3C, 0x5C, 0x1C, 0x6C, 0x2C, 0x4C, 0x0C,
    0x74, 0x34, 0x54, 0x14, 0x64, 0x24, 0x44, 0x04, 0x78, 0x38, 0x58, 0x18, 0x68, 0x28, 0x48, 0x08,
    0xF0, 0x70, 0xB0, 0x30, 0xD0, 0x50, 0x90, 0x10, 0xE0, 0x60, 0xA0, 0x20, 0xC0, 0x40, 0x80, 0x00,
];

/// 长度槽位的附加位宽（0 = 无附加位）
const EX_LEN_BITS: [u8; 0x10] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08,
];

/// 长度槽位的长度基值（实际匹配长 = 基值 + 附加位，+2 才是拷贝长）
const LEN_BASE: [u16; 0x10] = [
    0x0000, 0x0001, 0x0002, 0x0003, 0x0004, 0x0005, 0x0006, 0x0007, 0x0008, 0x000A, 0x000E, 0x0016,
    0x0026, 0x0046, 0x0086, 0x0106,
];

/// 长度槽位的码长
const LEN_BITS: [u8; 0x10] = [
    0x03, 0x02, 0x03, 0x03, 0x04, 0x04, 0x04, 0x05, 0x05, 0x05, 0x05, 0x06, 0x06, 0x06, 0x07, 0x07,
];

/// 长度槽位的首码
const LEN_CODE: [u8; 0x10] = [
    0x05, 0x03, 0x01, 0x06, 0x0A, 0x02, 0x0C, 0x14, 0x04, 0x18, 0x08, 0x30, 0x10, 0x20, 0x40, 0x00,
];

/// 由「首码 + 步长（1<<码长）」生成 256 项反射查表：8 位流前缀 → 槽位号。
/// 后写的槽位覆盖先写（C 版 `GenDecodeTabs` 同序）。
fn gen_decode_tabs(starts: &[u8], widths: &[u8]) -> [u8; 256] {
    let mut tabs = [0u8; 256];
    for (i, (&start, &width)) in starts.iter().zip(widths).enumerate() {
        let step = 1usize << width;
        let mut index = start as usize;
        while index < 0x100 {
            tabs[index] = i as u8;
            index += step;
        }
    }
    tabs
}

/// LSB-first 位流读取器（C 版 16 位滑动窗口的位游标等价形式）
struct BitReader<'a> {
    bytes: &'a [u8],
    /// 自 `bytes` 起的位偏移
    pos: usize,
}

impl<'a> BitReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    /// 窥探 `n`（≤16）位不推进；流尾不足的高位补零（C 版 16 位窗口的残留位语义）
    fn peek_bits(&self, n: u32) -> u16 {
        debug_assert!(n <= 16);
        let mut acc: u16 = 0;
        for i in 0..n as usize {
            let abs = self.pos + i;
            let bit = if abs / 8 < self.bytes.len() {
                (self.bytes[abs / 8] >> (abs % 8)) & 1
            } else {
                0
            };
            acc |= (bit as u16) << i;
        }
        acc
    }

    /// 推进 `n` 位；越界即流尽
    fn skip(&mut self, n: u32) -> Option<()> {
        if self.pos + n as usize > self.bytes.len() * 8 {
            None
        } else {
            self.pos += n as usize;
            Some(())
        }
    }

    /// 读 `n` 位返回小端值；流尽返回 `None`
    fn read_bits(&mut self, n: u32) -> Option<u16> {
        let v = self.peek_bits(n);
        self.skip(n)?;
        Some(v)
    }
}

/// 解码出的「字面量」：单字节 / 重复序列（拷贝长 2..=518）/ 流终止
enum Lit {
    Byte(u8),
    Rep(u16),
    Eof,
}

fn truncated() -> MpqError {
    MpqError::Corrupt("DCL 位流截断".into())
}

/// 解码下一个字面量。重复路径：flag=1 → 8 位前缀查长度槽 → 附加位；
/// 槽 15 + 附加 0xFF（值 0x305）即 EOF 标记。
fn decode_lit(r: &mut BitReader, len_tabs: &[u8; 256]) -> Result<Lit> {
    if r.read_bits(1).ok_or_else(truncated)? == 0 {
        let b = r.read_bits(8).ok_or_else(truncated)?;
        return Ok(Lit::Byte(b as u8));
    }
    // 8 位查表窗只窥探不消费——真正推进的是槽位码长（C 版 WasteBits 口径）
    let idx = r.peek_bits(8) as usize;
    let slot = len_tabs[idx] as usize;
    r.skip(u32::from(LEN_BITS[slot])).ok_or_else(truncated)?;
    let length_code = if EX_LEN_BITS[slot] != 0 {
        let extra = r
            .read_bits(u32::from(EX_LEN_BITS[slot]))
            .ok_or_else(truncated)?;
        LEN_BASE[slot] + extra
    } else {
        LEN_BASE[slot]
    };
    // C 版返回 length_code + 0x100：<0x100 是字节；0x100..0x304 是拷贝长 +0xFE；0x305 = EOF
    let value = length_code + 0x100;
    match value {
        0x305 => Ok(Lit::Eof),
        v if v > 0x305 => Err(MpqError::Corrupt("DCL 长度码越界".into())),
        _ => Ok(Lit::Rep(value - 0xFE)),
    }
}

/// 解码重复序列的回引距离（含 +1）；rep_len==2 走 2 位距离特例（上限 256）
fn decode_dist(
    r: &mut BitReader,
    dist_tabs: &[u8; 256],
    rep_len: u16,
    dsize_bits: u32,
) -> Result<usize> {
    let idx = r.peek_bits(8) as usize;
    let slot = dist_tabs[idx] as usize;
    r.skip(u32::from(DIST_BITS[slot])).ok_or_else(truncated)?;
    let dist = if rep_len == 2 {
        let low = r.read_bits(2).ok_or_else(truncated)? as usize;
        (slot << 2) | low
    } else {
        let low = r.read_bits(dsize_bits).ok_or_else(truncated)? as usize;
        (slot << dsize_bits as usize) | low
    };
    Ok(dist + 1)
}

/// 解压一条 DCL implode 流（`[ctype][dsize_bits][位流]`，无扇区 mask 前缀——
/// mask 字节由 [`crate::decompress::decompress_masked`] 剥离后传入）。
///
/// `expected` 是期望输出字节数（扇区尺寸/文件尺寸）。流有两个合法出口：
/// 显式 EOF 标记（值 0x305），或**产出达到 expected 即封口**——真语料实证
/// 两种收尾都存在（129 张官方图 wts：126 张带 EOF，3 张在末位耗尽、
/// 依赖尺寸封口：TheDeathSheep/HumanX03Secret/OrcX01_03）。
pub fn explode(data: &[u8], expected: usize) -> Result<Vec<u8>> {
    if data.len() <= 4 {
        return Err(MpqError::Corrupt("DCL 流过短".into()));
    }
    if expected > MAX_OUT {
        return Err(MpqError::Corrupt(format!(
            "DCL 期望输出 {expected} 超过 {MAX_OUT} 上限"
        )));
    }
    let ctype = data[0];
    if ctype != 0 {
        return Err(MpqError::Corrupt(format!(
            "DCL ctype={ctype}（ASCII 模式）未实现：war3 语料全为 BINARY，记余量"
        )));
    }
    let dsize_bits = u32::from(data[1]);
    if !(4..=6).contains(&dsize_bits) {
        return Err(MpqError::Corrupt(format!(
            "DCL 词典位宽越界: {dsize_bits}（合法 4..=6）"
        )));
    }

    let len_tabs = gen_decode_tabs(&LEN_CODE, &LEN_BITS);
    let dist_tabs = gen_decode_tabs(&DIST_CODE, &DIST_BITS);
    let mut r = BitReader::new(&data[2..]);
    // 词典预填零（DCL 语义）：压缩流允许在输出起点之前回引，至多词典大小
    // （1 << (dsize_bits+6) = 1024/2048/4096）字节，读到的是零。真语料实证：
    // 30 张 TFT 战役图 wts 与 WarChasers 都在开局附近引用种子区；不引用的流
    // （82/84 张 RoC 图）行为不变。
    let dict = 1usize << (dsize_bits + 6);
    let mut out: Vec<u8> = vec![0u8; dict];
    let produced = |out: &Vec<u8>| out.len() - dict;
    loop {
        if produced(&out) >= expected {
            break;
        }
        match decode_lit(&mut r, &len_tabs)? {
            Lit::Byte(b) => out.push(b),
            Lit::Rep(len) => {
                let dist = decode_dist(&mut r, &dist_tabs, len, dsize_bits)?;
                if dist > out.len() {
                    return Err(MpqError::Corrupt(format!(
                        "DCL 回引越过输出起点: 距离 {dist} > 已产出 {}",
                        out.len()
                    )));
                }
                let src = out.len() - dist;
                // 逐字节前向拷贝：允许重叠（等长串自复制语义）
                for i in 0..len as usize {
                    let b = out[src + i];
                    out.push(b);
                }
            }
            Lit::Eof => break,
        }
    }
    // 拷贝可能末尾越界一格（单次 rep 跨过 expected）：按期望截齐
    out.truncate(dict + expected);
    Ok(out.split_off(dict))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试用 LSB-first 位流构造器
    struct BitWriter {
        bytes: Vec<u8>,
        pos: usize,
    }

    impl BitWriter {
        fn new() -> Self {
            Self {
                bytes: Vec::new(),
                pos: 0,
            }
        }
        fn push_bits(&mut self, value: u16, n: u32) {
            for i in 0..n as usize {
                let bit = (value >> i) & 1;
                while self.bytes.len() * 8 <= self.pos + i {
                    self.bytes.push(0);
                }
                if bit != 0 {
                    let byte = &mut self.bytes[(self.pos + i) / 8];
                    *byte |= 1 << ((self.pos + i) % 8);
                }
            }
            self.pos += n as usize;
        }
        /// 拼头部成完整 DCL 流
        fn stream(&self, ctype: u8, dsize_bits: u8) -> Vec<u8> {
            let mut v = vec![ctype, dsize_bits];
            v.extend_from_slice(&self.bytes);
            v
        }
    }

    /// 字面量字节：flag=0 + 8 位
    fn push_byte(w: &mut BitWriter, b: u8) {
        w.push_bits(0, 1);
        w.push_bits(b as u16, 8);
    }

    /// EOF 标记：flag=1 + 槽 15 前缀（7 位）+ 附加 8 位 0xFF。
    /// 注意前缀只消费 7 位——8 位查表窗的末位属于附加位域。
    fn push_eof(w: &mut BitWriter) {
        w.push_bits(1, 1);
        w.push_bits(0x00, LEN_BITS[15] as u32);
        w.push_bits(0xFF, 8);
    }

    /// 忠实编码一个重复序列：长度槽/距离槽从常量表反查码字。
    fn push_match(w: &mut BitWriter, copy_len: u16, distance: usize, dsize_bits: u32) {
        debug_assert!((2..=518).contains(&copy_len));
        let length_code = copy_len - 2;
        let mut slot = 0;
        for (i, (&base, &ex)) in LEN_BASE.iter().zip(EX_LEN_BITS.iter()).enumerate() {
            let span = if ex == 0 { 1 } else { 1u16 << ex };
            if length_code >= base && length_code - base < span {
                slot = i;
            }
        }
        w.push_bits(1, 1);
        w.push_bits(LEN_CODE[slot] as u16, LEN_BITS[slot] as u32);
        let ex = EX_LEN_BITS[slot];
        if ex != 0 {
            w.push_bits(length_code - LEN_BASE[slot], ex as u32);
        }
        let d = distance - 1;
        let (ds, extra_bits, extra) = if copy_len == 2 {
            ((d >> 2), 2, (d & 3) as u16)
        } else {
            (
                d >> dsize_bits,
                dsize_bits,
                (d & ((1usize << dsize_bits) - 1)) as u16,
            )
        };
        w.push_bits(DIST_CODE[ds] as u16, DIST_BITS[ds] as u32);
        w.push_bits(extra, extra_bits);
    }

    #[test]
    fn gen_tabs_reference_spots() {
        let len_tabs = gen_decode_tabs(&LEN_CODE, &LEN_BITS);
        // 槽 15：首码 0x00、步长 128 → 命中 0x00 与 0x80（EOF 前缀 + 附加首位形态）
        assert_eq!(len_tabs[0x00], 15);
        assert_eq!(len_tabs[0x80], 15);
        // 槽 0：首码 0x05、步长 8
        assert_eq!(len_tabs[0x05], 0);
        // 槽 1：首码 0x03、步长 4
        assert_eq!(len_tabs[0x03], 1);

        let dist_tabs = gen_decode_tabs(&DIST_CODE, &DIST_BITS);
        // 槽 0：首码 0x03、步长 4
        assert_eq!(dist_tabs[0x03], 0);
        // 槽 1：首码 0x0D、步长 16
        assert_eq!(dist_tabs[0x0D], 1);
        // 槽 63：首码 0x00、步长 256（仅命中一处）
        assert_eq!(dist_tabs[0x00], 63);
        // 未被更高槽位覆盖的中间值仍归槽 0（0x43 = 3 + 4×16）
        assert_eq!(dist_tabs[0x43], 0);
        // 槽 47：首码 0x08、码长 7（步长 128）→ 命中 0x08 与 0x88 两处——
        // 码长抄错成 8 时 0x88 会掉回默认槽 0（真语料 HumanX03Secret 扇区 1
        // 符号 818 实证打中过这处抄写陷阱）
        assert_eq!(dist_tabs[0x08], 47);
        assert_eq!(dist_tabs[0x88], 47);
        // 完备性：64 个距离槽、16 个长度槽全部至少命中一个索引
        let mut dist_seen = [false; 0x40];
        for &s in dist_tabs.iter() {
            dist_seen[s as usize] = true;
        }
        assert!(dist_seen.iter().all(|&b| b), "距离槽存在未覆盖槽位");
        let mut len_seen = [false; 0x10];
        for &s in len_tabs.iter() {
            len_seen[s as usize] = true;
        }
        assert!(len_seen.iter().all(|&b| b), "长度槽存在未覆盖槽位");
    }

    #[test]
    fn literal_only() {
        let mut w = BitWriter::new();
        push_byte(&mut w, b'A');
        push_eof(&mut w);
        let out = explode(&w.stream(0, 4), 4096).unwrap();
        assert_eq!(out, b"A");
    }

    #[test]
    fn literal_then_repeat_dist1() {
        let mut w = BitWriter::new();
        push_byte(&mut w, b'A');
        push_match(&mut w, 3, 1, 4);
        push_eof(&mut w);
        let out = explode(&w.stream(0, 4), 4096).unwrap();
        assert_eq!(out, b"AAAA");
    }

    #[test]
    fn repeat_len2_two_bit_distance() {
        let mut w = BitWriter::new();
        push_byte(&mut w, b'A');
        push_byte(&mut w, b'B');
        push_match(&mut w, 2, 1, 4);
        push_eof(&mut w);
        let out = explode(&w.stream(0, 4), 4096).unwrap();
        assert_eq!(out, b"ABBB");
    }

    #[test]
    fn overlapping_repeat_self_duplicates() {
        let mut w = BitWriter::new();
        push_byte(&mut w, b'x');
        push_byte(&mut w, b'y');
        // 回引 2 拷贝长 10：xy 自复制 → 12 字节
        push_match(&mut w, 10, 2, 4);
        push_eof(&mut w);
        let out = explode(&w.stream(0, 4), 4096).unwrap();
        assert_eq!(&out[..], b"xyxyxyxyxyxy");
    }

    #[test]
    fn max_copy_length_roundtrip() {
        // 最大拷贝长 518（槽 15 + 附加 0xFE，值 0x304——与 EOF 仅差 1）
        let mut w = BitWriter::new();
        push_byte(&mut w, b'z');
        push_match(&mut w, 518, 1, 6);
        push_eof(&mut w);
        let out = explode(&w.stream(0, 6), 4096).unwrap();
        assert_eq!(out.len(), 519);
        assert!(out.iter().all(|&b| b == b'z'));
    }

    #[test]
    fn zero_dictionary_reference_before_start() {
        // 词典预填零：开局前 dist=词典大小 的回引拷出零字节（30 张 TFT 战役图
        // wts 的真实形态——首个实际输出前就引用种子区）
        let mut w = BitWriter::new();
        push_byte(&mut w, b'A');
        push_match(&mut w, 3, 1024, 4);
        push_eof(&mut w);
        let out = explode(&w.stream(0, 4), 4096).unwrap();
        assert_eq!(out, b"A\0\0\0");
    }

    #[test]
    fn rejects_short_stream() {
        assert!(explode(&[0, 4, 0], 16).is_err());
        assert!(explode(&[], 16).is_err());
    }

    #[test]
    fn rejects_ascii_mode() {
        let mut w = BitWriter::new();
        push_byte(&mut w, b'A');
        push_eof(&mut w);
        let err = explode(&w.stream(1, 4), 4096).unwrap_err();
        assert!(err.to_string().contains("ASCII"));
    }

    #[test]
    fn rejects_bad_dict_bits() {
        let mut w = BitWriter::new();
        push_byte(&mut w, b'A');
        push_eof(&mut w);
        assert!(explode(&w.stream(0, 3), 4096).is_err());
        assert!(explode(&w.stream(0, 7), 4096).is_err());
    }

    #[test]
    fn rejects_truncated_mid_stream() {
        // 只给 flag 位，不给后续
        let data = [0u8, 4, 0x80];
        assert!(explode(&data, 4096).is_err());
    }

    #[test]
    fn max_distance_lands_on_zero_seed_edge() {
        // 最大回引恰为词典大小（dsize=6 → 4096）：落在零种子的最后一字节，
        // 合法——「回引越过输出起点」守卫只对表损坏的畸形流生效
        let mut w = BitWriter::new();
        push_byte(&mut w, b'A');
        push_match(&mut w, 3, 4096, 6);
        push_eof(&mut w);
        let out = explode(&w.stream(0, 6), 4096).unwrap();
        assert_eq!(out, b"A\0\0\0");
    }

    #[test]
    fn size_termination_without_eof_marker() {
        // Blizzard 扇区流可以没有 EOF 标记：期望尺寸是第二出口
        // （TheDeathSheep/HumanX03Secret/OrcX01_03 真语料形态）
        let mut w = BitWriter::new();
        push_byte(&mut w, b'A');
        push_match(&mut w, 3, 1, 4);
        // 故意不写 EOF——靠 expected=4 封口
        let out = explode(&w.stream(0, 4), 4).unwrap();
        assert_eq!(out, b"AAAA");
    }

    #[test]
    fn rep_overshoot_truncated_to_expected() {
        // 单次 rep 跨过 expected 一格：按期望截齐（写满即停的 C 写缓冲语义）
        let mut w = BitWriter::new();
        push_byte(&mut w, b'z');
        push_match(&mut w, 518, 1, 4);
        let out = explode(&w.stream(0, 4), 100).unwrap();
        assert_eq!(out.len(), 100);
        assert!(out.iter().all(|&b| b == b'z'));
    }

    #[test]
    fn output_cap_rejects_oversized_expectation() {
        // expected 即炸弹闸：坏块表声称巨型 file_size 时在入口拒绝
        let err = explode(&[0, 4, 0, 0, 0, 0], MAX_OUT + 1).unwrap_err();
        assert!(err.to_string().contains("上限"));
    }
}
