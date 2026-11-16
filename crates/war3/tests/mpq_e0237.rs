//! E-0237 产品锚：0x01 Huffman / 0x40·0x80 ADPCM / 双法链端到端。
//!
//! 证据：docs/evidence/e0237.md（体级转录 + 全量语料验证）、
//! docs/EVIDENCE.md E-0182（三槽入口与表内容）、E-0130（2863 名 MULTI_METHOD_CHAIN 名单）。
//!
//! 四件事：
//! 1. `0x41` = Huffman→ADPCM 单通道链**逐字节可解**（全档 176444 B、WAV 头合法、扇区边界
//!    样本连续，FNV-1a64 钉内容）；
//! 2. `0x81` = Huffman→ADPCM 双通道链同样可解（216 扇区 / 881772 B，2.0 声道）；
//! 3. **全量**：E-0130 名单里 2863 名音频全部走 `read_file`，除 1 例语料自身缺陷扇区
//!    （`GhoulWarcry1.wav` 末扇区只有 2 字节头、缺通道初值）外全部成功且长度精确；
//! 4. 错误面：非法位/空标记/载荷截断/通道头缺失各自显式报错，不静默截短。

use std::collections::{BTreeMap, HashMap};
use std::fs;

use war3::mpq::{
    adpcm, decompress_marked, huffman, Archive, CryptTable, CHAIN_ORDER, MARKER_ALL_BITS,
    MARKER_ENTRY_RVA, MARKER_ILLEGAL_BITS,
};

const ARCHIVES: [&str; 4] = ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"];

/// 全量内容聚合：`crc32(zlib 参数)` 按名单行序把 2862 名 PCM 链式累加（E-0237 附件 A7）。
const FULL_CONTENT_CRC32: u32 = 0xfb26_5cc8;

/// CRC-32（IEEE 802.3，反射多项式 0xedb88320、init/xorout 全 1）——与 `zlib.crc32` 同参，
/// 故探针的聚合值可与本测试逐位对拍（不引第三方哈希依赖）。
fn crc32(seed: u32, data: &[u8]) -> u32 {
    static TABLE: [u32; 256] = {
        let mut t = [0u32; 256];
        let mut i = 0;
        while i < 256 {
            let mut c = i as u32;
            let mut k = 0;
            while k < 8 {
                c = if c & 1 != 0 {
                    0xedb8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
                k += 1;
            }
            t[i] = c;
            i += 1;
        }
        t
    };
    let mut c = !seed;
    for &b in data {
        c = TABLE[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8);
    }
    !c
}

fn corpus(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone")
        .join(name)
}

fn open(name: &str) -> Archive {
    Archive::open(&corpus(name)).expect("打开基准档")
}

/// FNV-1a 64：解码内容锚（不引外部依赖，改动即变）。
fn fnv1a64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn u16_at(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}

fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

fn i16_at(d: &[u8], o: usize) -> i16 {
    u16_at(d, o) as i16
}

/// `0x41` 单通道链：war3.mpq 的 RainOfFireLoop1.wav（首扇区 zlib + 43 个 0x41）。
#[test]
fn mono_huffman_adpcm_chain_decodes() {
    let crypt = CryptTable::new();
    let mut a = open("war3.mpq");
    let wav = a
        .read_file(
            &crypt,
            br"Abilities\Spells\Demon\RainOfFire\RainOfFireLoop1.wav",
        )
        .expect("0x41 链可读");
    assert_eq!(wav.len(), 176444, "全档实长");
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(u32_at(&wav, 4), 176436, "RIFF 块长");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(u32_at(&wav, 16), 16, "fmt 块长");
    assert_eq!(u16_at(&wav, 20), 1, "PCM 格式码");
    assert_eq!(u16_at(&wav, 22), 1, "声道数 = 1（0x40 单通道 ADPCM）");
    assert_eq!(u32_at(&wav, 24), 22050, "采样率");
    assert_eq!(u16_at(&wav, 34), 16, "位深");
    assert_eq!(&wav[36..40], b"data");
    assert_eq!(u32_at(&wav, 40), 176400, "data 块长");

    // 扇区边界样本：每个 0x41 扇区自成一块，块首样本 = 该块 ADPCM 头的 16 位初值。
    // 若链序反了（ADPCM 先、Huffman 后）或等权插入次序错了，这三处必然崩。
    assert_eq!(i16_at(&wav, 44), -3043, "首个 PCM 样本");
    assert_eq!(i16_at(&wav, 4096), -5630, "第 1 个 0x41 块首");
    assert_eq!(i16_at(&wav, 8192), -494, "第 2 个 0x41 块首");
    assert_eq!(i16_at(&wav, 12288), 401, "第 3 个 0x41 块首");
    assert_eq!(i16_at(&wav, wav.len() - 2), -4326, "末样本");

    assert_eq!(
        fnv1a64(&wav),
        0x3d43_eb96_8380_f95a,
        "解码内容锚（E-0237 附件同名摘要 6217a9b6… 的等价校验）"
    );
}

/// `0x81` 双通道链：War3x.mpq 的 AllianceGlueScreen.wav（216 扇区，全 0x81）。
#[test]
fn stereo_huffman_adpcm_chain_decodes() {
    let crypt = CryptTable::new();
    let mut a = open("War3x.mpq");
    let wav = a
        .read_file(&crypt, br"Sound\Ambient\AllianceGlueScreen.wav")
        .expect("0x81 链可读");
    assert_eq!(wav.len(), 881772);
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(u16_at(&wav, 22), 2, "声道数 = 2（0x80 双通道 ADPCM）");
    assert_eq!(u32_at(&wav, 24), 22050);
    assert_eq!(u16_at(&wav, 34), 16);
    assert_eq!(u32_at(&wav, 40), 881728, "data 块长 = 全档 − 44");
    assert_eq!(fnv1a64(&wav), 0x3ff8_03dd_d805_9430);
}

/// 全量：E-0130 的 2863 名 MULTI_METHOD_CHAIN 逐个走产品 `read_file`。
///
/// 期望：2862 名成功且长度精确等于 block 表登记的 real_size；唯一失败是
/// `Units\Undead\Ghoul\GhoulWarcry1.wav`——其末扇区盘上只有 `40 00 04`（标记 + 2 字节头，
/// 缺 16 位通道初值），是归档自身的缺陷扇区，产品按「格式错误」显式报错（E-0237 事实⑤）。
#[test]
fn all_multi_method_audio_files_decode() {
    let listing = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/e0130-mpq-effective.txt");
    if !listing.is_file() || !corpus("war3.mpq").is_file() {
        eprintln!("跳过：缺语料或 E-0130 名单（{}）", listing.display());
        return;
    }
    // 按**名单行序**（= 档分组序）建工作队列：内容聚合要和探针同序累加才能逐位对拍。
    let mut rows: Vec<(String, Vec<u8>, u32)> = Vec::new();
    let mut per_arch: BTreeMap<String, usize> = BTreeMap::new();
    let text = fs::read_to_string(&listing).expect("读 E-0130 名单");
    for line in text.lines() {
        let f: Vec<&str> = line.split('|').collect();
        if f.len() < 6 || !f[5].contains("MULTI_METHOD_CHAIN") {
            continue;
        }
        let real: u32 = f[4].parse().expect("real_size");
        *per_arch.entry(f[1].to_string()).or_default() += 1;
        rows.push((f[1].to_string(), f[0].as_bytes().to_vec(), real));
    }
    assert_eq!(rows.len(), 2863, "E-0130 名单行数");
    // 名单只落在两档：War3Patch/War3xLocal 无 MULTI_METHOD_CHAIN（E-0130 附件逐档直方图）。
    for arch in per_arch.keys() {
        assert!(ARCHIVES.contains(&arch.as_str()), "{arch} 不在基准四档之内");
    }
    let got: Vec<(&str, usize)> = per_arch.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    assert_eq!(
        got,
        vec![("War3x.mpq", 171), ("war3.mpq", 2692)],
        "名单覆盖两档归档及其名额"
    );

    let crypt = CryptTable::new();
    let mut archs: HashMap<String, Archive> = HashMap::new();
    let mut ok = 0usize;
    let mut bytes = 0usize;
    let mut crc = 0u32;
    let mut failures: Vec<String> = Vec::new();
    for (arch, name, real) in &rows {
        let a = match archs.get_mut(arch) {
            Some(a) => a,
            None => archs.entry(arch.clone()).or_insert_with(|| open(arch)),
        };
        match a.read_file(&crypt, name) {
            Ok(data) => {
                assert_eq!(
                    data.len(),
                    *real as usize,
                    "{} 解出长度须等于 block 表 real_size",
                    String::from_utf8_lossy(name)
                );
                ok += 1;
                bytes += data.len();
                crc = crc32(crc, &data);
            }
            Err(e) => failures.push(format!("{}: {e}", String::from_utf8_lossy(name))),
        }
    }
    assert_eq!(ok, 2862, "成功名数（唯一失败见下）: {failures:?}");
    assert_eq!(failures.len(), 1, "失败名数");
    assert_eq!(
        crc, FULL_CONTENT_CRC32,
        "全量内容聚合 CRC32（与 E-0237 附件 A7 同值：跨实现逐位等价）"
    );
    assert!(
        failures[0].starts_with(r"Units\Undead\Ghoul\GhoulWarcry1.wav"),
        "唯一失败须是已知缺陷扇区文件，实际 {}",
        failures[0]
    );
    assert!(
        failures[0].contains("缺通道初值"),
        "失败原因须是缺通道初值（末扇区 `40 00 04`），实际 {}",
        failures[0]
    );
    // 已解字节 = 名单总字节 − 该缺陷档实长（65540）。
    assert_eq!(bytes, 265_272_294 - 65_540, "已解总字节");
}

/// 链序 = 分发表在档内的**登记序**取反。
///
/// 注意 `MARKER_ENTRY_RVA` 是按 mask 升序排的查找表（`0x01/0x02/0x08/0x40/0x80`），
/// 不是档内次序；档内次序（`0x15042190` 起 5 项）是 `0x40/0x80/0x01/0x02/0x08`。
#[test]
fn chain_order_is_reverse_of_dispatch_table() {
    assert_eq!(CHAIN_ORDER, [0x08, 0x02, 0x01, 0x80, 0x40]);
    // 档内登记序（E-0182 事实③ 逐项读出），与查找表同集合。
    const IN_FILE_ORDER: [u8; 5] = [0x40, 0x80, 0x01, 0x02, 0x08];
    let mut reversed: Vec<u8> = CHAIN_ORDER.to_vec();
    reversed.reverse();
    assert_eq!(reversed, IN_FILE_ORDER, "逆序消费 = 档内登记序的反向");
    let mut a = IN_FILE_ORDER.to_vec();
    let mut b: Vec<u8> = MARKER_ENTRY_RVA.iter().map(|(m, _)| *m).collect();
    a.sort_unstable();
    b.sort_unstable();
    assert_eq!(a, b, "两序同集合");
    assert_eq!(MARKER_ALL_BITS, 0xcb, "合法位集");
    assert_eq!(MARKER_ILLEGAL_BITS, 0x34, "残留位集");
    // 语料观测到的两种双法组合都在合法集内，且都含 0x01 + ADPCM 位。
    for m in [0x41u8, 0x81] {
        assert_eq!(m & MARKER_ILLEGAL_BITS, 0, "{m:#x} 无残留位");
        assert_eq!((m & MARKER_ALL_BITS).count_ones(), 2, "{m:#x} 双法");
    }
}

/// 错误面：非法位/空标记/载荷截断/通道头缺失，逐条显式报错。
#[test]
fn marker_and_payload_error_surface() {
    // 残留位（0x04/0x10/0x20）：FUN_15015bf0 的 jne 分支。
    for m in [0x04u8, 0x10, 0x20, 0x52, 0x72, 0x75] {
        let e = decompress_marked(m, &[0u8; 16], 64, 0x8000_0200).unwrap_err();
        assert!(e.to_string().contains("非法压缩标记"), "{m:#x}: {e}");
    }
    // 标记 0x00：没有任何方法位。
    let e = decompress_marked(0x00, &[0u8; 16], 64, 0x8000_0200).unwrap_err();
    assert!(e.to_string().contains("无任何方法位"), "{e}");
    // Huffman：空载荷读不出数据类型字节。
    let e = decompress_marked(0x01, &[], 64, 0x8000_0200).unwrap_err();
    assert!(e.to_string().contains("数据类型字节"), "{e}");
    // ADPCM：只有头、缺 16 位通道初值——正是语料里 GhoulWarcry1 末扇区 `40 00 04` 的形状。
    let e = decompress_marked(0x40, &[0x00, 0x04], 16, 0x8000_0200).unwrap_err();
    assert!(e.to_string().contains("缺通道初值"), "{e}");
    // 双通道缺第二个初值。
    let e = decompress_marked(0x80, &[0x00, 0x04, 0x00, 0x00], 16, 0x8000_0200).unwrap_err();
    assert!(e.to_string().contains("缺通道初值"), "{e}");
    // 错误串带级次/位/flag，便于定位多法链里哪一级炸：0x41 的空载荷在第 1 级（Huffman）就断。
    let e = decompress_marked(0x41, &[], 16, 0x8000_0200).unwrap_err();
    let msg = e.to_string();
    assert!(
        msg.contains("第 1/2 级") && msg.contains("0x1"),
        "级次定位应指到 Huffman 这一级: {msg}"
    );
}

/// 单法快路径仍是原语义：`0x02` 面对 zlib 流长度不等即报错（不静默截短）。
#[test]
fn zlib_stage_still_validates_length() {
    let e = decompress_marked(
        0x02,
        &[0x78, 0x9c, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01],
        4096,
        0,
    )
    .unwrap_err();
    assert!(
        e.to_string().contains("解压长度") || e.to_string().contains("zlib"),
        "{e}"
    );
}

/// 表锚：9 张分布表 + ADPCM 双表的存在性与关键值（防被顺手改掉）。
#[test]
fn algorithm_tables_are_pinned() {
    assert_eq!(huffman::DATA_TYPE_COUNT, 9);
    assert_eq!(huffman::SYM_EOF, 0x100);
    assert_eq!(huffman::SYM_NYT, 0x101);
    assert_eq!(adpcm::STEP_TABLE[18], 41, "Storm 变体：非标准 IMA 的 40");
    assert_eq!(adpcm::STEP_TABLE[88], 32767);
    assert_eq!(adpcm::INITIAL_STEP_INDEX, 0x2c);
    assert_eq!(adpcm::MAX_STEP_INDEX, 0x58);
    // 语料的存档器只用单/双通道两种包装。
    assert_eq!(adpcm::CHANNELS_MONO, 1);
    assert_eq!(adpcm::CHANNELS_STEREO, 2);
}
