//! WAV 走读单测：合成语料锁字段、走读目录与拒收形。

use super::*;

/// 手造一份最小 WAV：16 比特单声道 PCM，data 为 `payload`
fn pcm_wav(channels: u16, rate: u32, bits: u16, payload: &[u8]) -> Vec<u8> {
    let block_align = channels * bits / 8;
    let byte_rate = rate * block_align as u32;
    let mut v = Vec::new();
    v.extend_from_slice(b"RIFF");
    let riff = 36 + payload.len() as u32;
    v.extend_from_slice(&riff.to_le_bytes());
    v.extend_from_slice(b"WAVE");
    v.extend_from_slice(b"fmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&channels.to_le_bytes());
    v.extend_from_slice(&rate.to_le_bytes());
    v.extend_from_slice(&byte_rate.to_le_bytes());
    v.extend_from_slice(&block_align.to_le_bytes());
    v.extend_from_slice(&bits.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    v.extend_from_slice(payload);
    v
}

#[test]
fn pcm_core_fields() {
    let data = pcm_wav(1, 22050, 16, &[0xAB; 64]);
    let w = parse(&data).unwrap();
    assert_eq!(w.format_tag, 1);
    assert_eq!(w.channels, 1);
    assert_eq!(w.sample_rate, 22050);
    assert_eq!(w.byte_rate, 22050 * 2);
    assert_eq!(w.block_align, 2);
    assert_eq!(w.bits_per_sample, 16);
    assert_eq!(w.data_len, 64);
    assert!(w.fmt_extra.is_none());
    assert_eq!(w.trailing, 0);
    assert_eq!(w.chunks.len(), 2); // fmt + data
}

#[test]
fn tag_name_covers_common_forms() {
    assert_eq!(format_tag_name(1), "PCM");
    assert_eq!(format_tag_name(2), "MS_ADPCM");
    assert_eq!(format_tag_name(0x11), "IMA_ADPCM");
    assert_eq!(format_tag_name(0xFFFE), "EXTENSIBLE");
    assert_eq!(format_tag_name(0x777), "0x0777");
}

#[test]
fn fmt_extra_kept_whole() {
    // tag 2（MS ADPCM）fmt 20 字节：核心 16 + cbSize 2 + 数据 2
    let mut data = pcm_wav(1, 22050, 4, &[0; 32]);
    // 重写 fmt：tag=2、bits=4、cbSize=2
    let f = 20; // fmt body 起始（RIFF12 + id4 + size4）
    data[f..f + 2].copy_from_slice(&2u16.to_le_bytes());
    data[f + 14..f + 16].copy_from_slice(&4u16.to_le_bytes());
    // fmt size 16→20：chunk 目录与 RIFF size 同步改
    data[16..20].copy_from_slice(&20u32.to_le_bytes());
    let new_riff = data.len() as u32 - 8 + 4;
    data[4..8].copy_from_slice(&new_riff.to_le_bytes());
    // fmt 尾补 4 字节（cbSize 区）
    let extra: [u8; 4] = [2, 0, 0xAB, 0xCD];
    data.splice(36..36, extra);
    let w = parse(&data).unwrap();
    assert_eq!(w.format_tag, 2);
    assert_eq!(w.fmt_extra.as_deref(), Some(&extra[..]));
}

#[test]
fn chunk_catalog_and_odd_pad() {
    // data 后挂一个 3 字节的奇数长度 chunk：目录可见、pad 被吃掉
    let mut data = pcm_wav(2, 44100, 16, &[1, 2, 3, 4]);
    data.extend_from_slice(b"LIST");
    data.extend_from_slice(&3u32.to_le_bytes());
    data.extend_from_slice(&[b'x', b'y', b'z', 0]); // 3 字节 + 1 pad
    let riff = data.len() as u32 - 8;
    data[4..8].copy_from_slice(&riff.to_le_bytes());
    let w = parse(&data).unwrap();
    let ids: Vec<String> = w.chunks.iter().map(|c| c.to_string()).collect();
    // fmt 的 id 自带尾随空格（"fmt "），data/LIST 不带
    assert_eq!(ids, vec!["fmt (16)", "data(4)", "LIST(3)"]);
}

#[test]
fn trailing_recorded() {
    // RIFF 声明长度之外的 5 字节尾巴如实记档
    let mut data = pcm_wav(1, 8000, 8, &[0; 16]);
    data.extend_from_slice(&[0xEE; 5]);
    let w = parse(&data).unwrap();
    assert_eq!(w.trailing, 5);
}

#[test]
fn rejects_broken_forms() {
    assert!(matches!(parse(b"RIFF"), Err(Error::TooShort(4))));
    let mut bad_magic = pcm_wav(1, 8000, 8, &[0; 8]);
    bad_magic[0..4].copy_from_slice(b"RIFX");
    assert!(matches!(parse(&bad_magic), Err(Error::NotRiff(_))));
    let mut no_wave = pcm_wav(1, 8000, 8, &[0; 8]);
    no_wave[8..12].copy_from_slice(b"AVI ");
    assert!(matches!(parse(&no_wave), Err(Error::NotWave(_))));
    // fmt 声明越界
    let mut fat_fmt = pcm_wav(1, 8000, 8, &[0; 8]);
    fat_fmt[16..20].copy_from_slice(&9999u32.to_le_bytes());
    assert!(matches!(parse(&fat_fmt), Err(Error::ChunkOverflow(..))));
    // 缺 data：只有 fmt
    let mut no_data = Vec::new();
    no_data.extend_from_slice(b"RIFF");
    no_data.extend_from_slice(&28u32.to_le_bytes());
    no_data.extend_from_slice(b"WAVE");
    no_data.extend_from_slice(b"fmt ");
    no_data.extend_from_slice(&16u32.to_le_bytes());
    no_data.extend_from_slice(&1u16.to_le_bytes());
    no_data.extend_from_slice(&1u16.to_le_bytes());
    no_data.extend_from_slice(&8000u32.to_le_bytes());
    no_data.extend_from_slice(&8000u32.to_le_bytes());
    no_data.extend_from_slice(&1u16.to_le_bytes());
    no_data.extend_from_slice(&8u16.to_le_bytes());
    assert!(matches!(parse(&no_data), Err(Error::MissingData)));
}

#[test]
fn adpcm_block_padding_after_data_is_tolerated() {
    // 战3 真语料形态：data 头声明原始样本数，其后跟着 ADPCM 整块对齐多出的
    // 几十字节（不是 chunk，是同一段音频的尾巴）。RIFF size 覆盖整个文件。
    let mut data = pcm_wav(1, 22050, 16, &[0x11; 64]);
    let padding = [0xFB, 0x77, 0xFF, 0x7F, 0x2B, 0x2B, 0x2B, 0x2B, 0xF3, 0x77]; // 10 字节
    data.extend_from_slice(&padding);
    let riff = data.len() as u32 - 8;
    data[4..8].copy_from_slice(&riff.to_le_bytes());

    let w = parse(&data).unwrap();
    assert_eq!(w.chunks.len(), 2, "填充不该被当成第三个 chunk");
    assert_eq!(w.data_len, 64, "data 声明长度是权威");
    assert_eq!(w.trailing, padding.len(), "填充如实记档，不静默吞");
}

#[test]
fn truncated_data_still_rejected() {
    // 松绑只针对「data 之后」。data 自身越界（截断档）仍必须硬拒。
    let mut data = pcm_wav(1, 8000, 8, &[0; 32]);
    data.truncate(44 + 16); // 声明 32，实际只给 16
    assert!(matches!(parse(&data), Err(Error::ChunkOverflow(..))));
}

#[test]
fn garbage_before_data_still_rejected() {
    // data 之前的越界 chunk（目录损坏）不能被「尾部容忍」放行
    let mut data = pcm_wav(1, 8000, 8, &[0; 8]);
    // 在 fmt 与 data 之间插一个声明 9999 字节的未知 chunk
    data.splice(36..36, *b"JUNK");
    data.splice(40..40, 9999u32.to_le_bytes());
    let riff = data.len() as u32 - 8;
    data[4..8].copy_from_slice(&riff.to_le_bytes());
    assert!(matches!(parse(&data), Err(Error::ChunkOverflow(..))));
}
