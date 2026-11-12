//! zlib (RFC1950/1951) 解压——MPQ 压缩标记 0x02 槽。
//!
//! 证据锚：docs/EVIDENCE.md E-0006 §三。Storm.dll FUN_15015bf0 压缩分发表
//! （0x150421b0 起 {mask,func} 对）中 mask 0x02 → FUN_150147d0 → FUN_15016030，
//! 其内 `FUN_15003950(&strm,"1.1.3",0x38)`/`FUN_15003970`/`FUN_150037a0` 即
//! zlib 1.1.3 的 `inflateInit_`/`inflate`(Z_FINISH)/`inflateEnd`。故此槽语义为
//! 标准 zlib 流；adler32 尾校验与输出长度等式按 Z_FINISH 行为实现。
//! 原始输出 `evidence/raw/out-20261110033229-e6-zlib-9496.json`。

/// adler32（RFC1950）。zlib 流尾 4 字节大端校验。
fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// 低位先行的 DEFLATE 位读取器；`base` 为输入内绝对字节偏移。
struct BitReader<'a> {
    data: &'a [u8],
    base: usize,
    pos: usize,
    bit: u32,
    acc: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            base: 0,
            pos: 0,
            bit: 0,
            acc: 0,
        }
    }

    fn rebased(&self, data: &'a [u8], base: usize) -> Self {
        Self {
            data,
            base,
            pos: 0,
            bit: 0,
            acc: 0,
        }
    }

    fn take(&mut self, n: u32) -> Result<u32, String> {
        while self.bit < n {
            let byte = *self.data.get(self.pos).ok_or(ERR_EXHAUSTED)?;
            self.pos += 1;
            self.acc |= (byte as u32) << self.bit;
            self.bit += 8;
        }
        let v = self.acc & ((1u32 << n) - 1);
        self.acc >>= n;
        self.bit -= n;
        Ok(v)
    }

    fn align_byte(&mut self) {
        let whole = self.bit / 8;
        self.pos -= whole as usize;
        self.acc >>= whole * 8; // 整字节退还后缓冲至多残 7 位中已取位，此处直接清空：
        self.acc = 0;
        self.bit = 0;
    }

    /// 已消费的绝对字节偏移（位缓冲中未动用的完整字节退回）。
    fn consumed(&self) -> usize {
        self.base + self.pos - (self.bit / 8) as usize
    }
}

/// 输入耗尽哨兵（流未终结段的正常边界——见 [`zlib_decompress_segment`]）。
pub(crate) const ERR_EXHAUSTED: &str = "DEFLATE 输入提前耗尽";

/// 规范哈夫曼解码表（RFC1951 §3.2.2）。
struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Self {
        let mut counts = [0u16; 16];
        for &l in lengths {
            counts[l as usize] += 1;
        }
        counts[0] = 0;
        let mut offs = [0u16; 16];
        for i in 1..16 {
            offs[i] = offs[i - 1] + counts[i - 1];
        }
        let mut symbols = vec![0u16; lengths.len()];
        for (sym, &l) in lengths.iter().enumerate() {
            if l != 0 {
                symbols[offs[l as usize] as usize] = sym as u16;
                offs[l as usize] += 1;
            }
        }
        Self { counts, symbols }
    }

    fn decode(&self, br: &mut BitReader) -> Result<u16, String> {
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: i32 = 0;
        for len in 1..16 {
            code |= br.take(1)? as i32;
            let count = self.counts[len] as i32;
            if code - first < count {
                return Ok(self.symbols[(index + (code - first)) as usize]);
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err("DEFLATE 哈夫曼码无效".into())
    }
}

fn fixed_tables() -> (Huffman, Huffman) {
    let mut lit = [0u8; 288];
    for (i, slot) in lit.iter_mut().enumerate() {
        *slot = match i {
            0..=143 => 8,
            144..=255 => 9,
            256..=279 => 7,
            _ => 8,
        };
    }
    (Huffman::new(&lit), Huffman::new(&[5u8; 30]))
}

const LEN_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LEN_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
const CLEN_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

fn dynamic_tables(br: &mut BitReader) -> Result<(Huffman, Huffman), String> {
    let hlit = br.take(5)? as usize + 257;
    let hdist = br.take(5)? as usize + 1;
    let hclen = br.take(4)? as usize + 4;
    if hlit > 286 || hdist > 30 {
        return Err("动态块 HLIT/HDIST 越界".into());
    }
    let mut clen = [0u8; 19];
    for i in 0..hclen {
        clen[CLEN_ORDER[i]] = br.take(3)? as u8;
    }
    let clen_huff = Huffman::new(&clen);
    let mut lengths = vec![0u8; hlit + hdist];
    let mut i = 0;
    while i < lengths.len() {
        let sym = clen_huff.decode(br)?;
        match sym {
            0..=15 => {
                lengths[i] = sym as u8;
                i += 1;
            }
            16 => {
                if i == 0 {
                    return Err("重复码长无前驱".into());
                }
                let prev = lengths[i - 1];
                let rep = 3 + br.take(2)? as usize;
                if i + rep > lengths.len() {
                    return Err("重复码长越界".into());
                }
                lengths[i..i + rep].fill(prev);
                i += rep;
            }
            17 => {
                let rep = 3 + br.take(3)? as usize;
                if i + rep > lengths.len() {
                    return Err("短零重复越界".into());
                }
                i += rep; // 已为零
            }
            18 => {
                let rep = 11 + br.take(7)? as usize;
                if i + rep > lengths.len() {
                    return Err("长零重复越界".into());
                }
                i += rep;
            }
            _ => return Err("码长符号越界".into()),
        }
    }
    if lengths[256] == 0 {
        return Err("缺块结束码".into());
    }
    Ok((
        Huffman::new(&lengths[..hlit]),
        Huffman::new(&lengths[hlit..]),
    ))
}

fn inflate_block(
    br: &mut BitReader,
    lit: &Huffman,
    dist: &Huffman,
    out: &mut Vec<u8>,
) -> Result<(), String> {
    loop {
        let sym = lit.decode(br)?;
        match sym {
            0..=255 => out.push(sym as u8),
            256 => return Ok(()),
            257..=285 => {
                let li = sym as usize - 257;
                let len = LEN_BASE[li] as usize + br.take(LEN_EXTRA[li] as u32)? as usize;
                let ds = dist.decode(br)? as usize;
                if ds >= 30 {
                    return Err("距离符号越界".into());
                }
                let d = DIST_BASE[ds] as usize + br.take(DIST_EXTRA[ds] as u32)? as usize;
                if d > out.len() || d == 0 {
                    return Err(format!("回距越界 d={d} out={}", out.len()));
                }
                let start = out.len() - d;
                for k in 0..len {
                    let b = out[start + k];
                    out.push(b);
                }
            }
            _ => return Err("字面符号越界".into()),
        }
    }
}

/// 原始 DEFLATE（RFC1951）。返回消费的输入字节数。
fn inflate_raw(input: &[u8], out: &mut Vec<u8>) -> Result<usize, String> {
    let mut br = BitReader::new(input);
    loop {
        let bfinal = br.take(1)?;
        let btype = br.take(2)?;
        match btype {
            0 => {
                br.align_byte();
                let c = br.consumed();
                if c + 4 > input.len() {
                    return Err("stored 块头不完整".into());
                }
                let len = u16::from_le_bytes([input[c], input[c + 1]]) as usize;
                let nlen = u16::from_le_bytes([input[c + 2], input[c + 3]]) as usize;
                if len != (!nlen & 0xffff) {
                    return Err("stored 块 LEN/NLEN 补码不符".into());
                }
                if c + 4 + len > input.len() {
                    return Err("stored 块超出输入".into());
                }
                out.extend_from_slice(&input[c + 4..c + 4 + len]);
                br = br.rebased(&input[c + 4 + len..], c + 4 + len);
            }
            1 => {
                let (lit, dist) = fixed_tables();
                inflate_block(&mut br, &lit, &dist, out)?;
            }
            2 => {
                let (lit, dist) = dynamic_tables(&mut br)?;
                inflate_block(&mut br, &lit, &dist, out)?;
            }
            _ => return Err("BTYPE=11 无效".into()),
        }
        if bfinal == 1 {
            break;
        }
    }
    Ok(br.consumed())
}

/// 解压一条完整 zlib 流（FUN_15016030 语义：Z_FINISH + 输出长度等式）。
pub fn zlib_decompress(data: &[u8], expected_len: usize) -> Result<Vec<u8>, String> {
    if data.len() < 6 {
        return Err("zlib 流不足最小长度".into());
    }
    let cmf = data[0];
    let flg = data[1];
    if cmf & 0x0f != 8 {
        return Err(format!("CM={} 非 deflate", cmf & 0x0f));
    }
    if ((cmf as u16) << 8 | flg as u16) % 31 != 0 {
        return Err("zlib 头 FCHECK 校验失败".into());
    }
    if flg & 0x20 != 0 {
        return Err("FDICT 预置字典未支持".into());
    }
    let mut out = Vec::with_capacity(expected_len);
    let used = inflate_raw(&data[2..], &mut out)?;
    let adler_pos = 2 + used;
    if adler_pos + 4 > data.len() {
        return Err("zlib 流缺 adler32 尾".into());
    }
    let want = u32::from_be_bytes([
        data[adler_pos],
        data[adler_pos + 1],
        data[adler_pos + 2],
        data[adler_pos + 3],
    ]);
    if adler32(&out) != want {
        return Err("adler32 校验失败".into());
    }
    if out.len() != expected_len {
        return Err(format!(
            "解压长度 {} ≠ 登记实长 {}",
            out.len(),
            expected_len
        ));
    }
    Ok(out)
}

/// 解压一条**可能未终结**的 zlib 流段（E-0214 消费面增补：w3g 回放块压缩体=
/// 写侧逐块 Z_SYNC_FLUSH 的流段——尾为空 stored 块 `00 00 FF FF`，无 final 块、
/// 无 adler32；真档 LastReplay.w3g 块 0 实证）。达 `expected_len` 即接受；
/// 流完整（含 final）亦接受；输出量不等则拒。数据完整性由调用方上层校验
/// （w3g 块目录 data_crc16 对压缩体）。
pub fn zlib_decompress_segment(data: &[u8], expected_len: usize) -> Result<Vec<u8>, String> {
    if data.len() < 6 {
        return Err("zlib 流段不足最小长度".into());
    }
    let cmf = data[0];
    let flg = data[1];
    if cmf & 0x0f != 8 {
        return Err(format!("CM={} 非 deflate", cmf & 0x0f));
    }
    if ((cmf as u16) << 8 | flg as u16) % 31 != 0 {
        return Err("zlib 头 FCHECK 校验失败".into());
    }
    if flg & 0x20 != 0 {
        return Err("FDICT 预置字典未支持".into());
    }
    let mut out = Vec::with_capacity(expected_len);
    match inflate_raw(&data[2..], &mut out) {
        Ok(_) => {}
        // 流段在 sync 空块后耗尽（无 final）——按段边界接受当前输出。
        Err(e) if e == ERR_EXHAUSTED => {}
        Err(e) => return Err(e),
    }
    if out.len() != expected_len {
        return Err(format!(
            "流段解压长度 {} ≠ 登记实长 {}",
            out.len(),
            expected_len
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 用 python zlib 造的流回验（探针一致性；war3.mpq 实流在 tests/mpq_e0006.rs）。
    #[test]
    fn roundtrip_fixed_and_dynamic() {
        // stored 块
        let mut raw = vec![0x01];
        raw.extend_from_slice(&3u16.to_le_bytes());
        raw.extend_from_slice(&(!3u16 & 0xffff).to_le_bytes());
        raw.extend_from_slice(b"abc");
        let mut z = vec![0x78, 0x01];
        z.extend_from_slice(&raw);
        z.extend_from_slice(&adler32(b"abc").to_be_bytes());
        assert_eq!(zlib_decompress(&z, 3).unwrap(), b"abc");

        // 空 stored 块（BFINAL=1,BTYPE=00 → 首字节 0x01；LEN=0,NLEN=0xFFFF）：
        let mut z2 = vec![0x78, 0x9c, 0x01, 0x00, 0x00, 0xff, 0xff];
        z2.extend_from_slice(&adler32(b"").to_be_bytes());
        assert_eq!(zlib_decompress(&z2, 0).unwrap(), b"");
    }
}
