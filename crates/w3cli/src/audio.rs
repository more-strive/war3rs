//! 声音资产：WAV/MP3 结构走读与全量体检（轨道⑨ A0/A2——格式实证清点 +
//! 样本级解码验收，[AUDIO.md](../../docs/AUDIO.md) 同 mdx/blp scan 一族）。
//!
//! `scan` 把 MPQ 级联里每条 `.wav`/`.mp3` 都走一遍，直方图定案格式分布；
//! `--decode` 再逐条解全样本（时长/峰值/静音统计）；`info` 单条明细。
//! 失败点如实点名（不静默吞——格式误判靠它暴露）。

use std::collections::BTreeMap;
use std::path::Path;

use w3audio::{mp3, wav};
use w3mpq::Archive;

use crate::art::open_cascade;

/// 级联读取并**透出真实错误**（mdx 的 read_from_cascade 吞错只回 None——
/// 声音清点要按失败原因分类，见 AUDIO.md §4）。逆序逐档试：NotFound
/// 不覆盖实质性错误（否则最后试的 war3.mpq 会用「未找到」盖掉
/// war3x.mpq 的压缩缺口真相），全档 NotFound 才算幽灵条目。
fn read_with_error(arcs: &[Archive], name: &str) -> Result<Vec<u8>, String> {
    let mut not_found = "文件未找到（listfile 幽灵条目：有名无块）".to_string();
    let mut real: Option<String> = None;
    for a in arcs.iter().rev() {
        match a.read(name) {
            Ok(d) => return Ok(d),
            Err(e) => {
                if matches!(e, w3mpq::MpqError::NotFound(_)) {
                    continue;
                }
                real = Some(e.to_string());
            }
        }
    }
    Err(real.unwrap_or_else(|| std::mem::take(&mut not_found)))
}

/// 按 magic 分派（`.wav`/`.mp3` 扩展名只当提示，真身以字节为准）
enum Kind {
    Wav(Box<wav::Wav>),
    Mp3(Box<mp3::Mp3Info>),
    Raw(usize),
}

fn classify(data: &[u8]) -> Result<Kind, String> {
    if data.len() >= 12 && &data[0..4] == b"RIFF" {
        return wav::parse(data)
            .map(|w| Kind::Wav(Box::new(w)))
            .map_err(|e| e.to_string());
    }
    // ID3 头或裸帧同步都按 MP3 走；两者都不是 = 原样报字节
    let looks_mp3 = data.len() >= 4
        && (data[0] == b'I' && data[1] == b'D' && data[2] == b'3'
            || (data[0] == 0xFF && data[1] & 0xE0 == 0xE0));
    if looks_mp3 {
        return mp3::probe(data)
            .map(|m| Kind::Mp3(Box::new(m)))
            .map_err(|e| e.to_string());
    }
    Ok(Kind::Raw(data.len()))
}

fn describe(name: &str, kind: &Kind) -> String {
    match kind {
        Kind::Wav(w) => {
            let mut s = format!(
                "{}：WAV {} {}ch {}Hz {}bit block{}",
                name,
                wav::format_tag_name(w.format_tag),
                w.channels,
                w.sample_rate,
                w.bits_per_sample,
                w.block_align,
            );
            if let Some(extra) = &w.fmt_extra {
                s.push_str(&format!(" fmt+{}B", extra.len()));
            }
            if w.trailing > 0 {
                s.push_str(&format!(" trailing{}", w.trailing));
            }
            s
        }
        Kind::Mp3(m) => {
            let mode = m
                .channel_modes
                .iter()
                .max_by_key(|(_, c)| **c)
                .map(|(k, _)| *k)
                .unwrap_or("?");
            let sr = m
                .sample_rates
                .iter()
                .max_by_key(|(_, c)| **c)
                .map(|(k, _)| *k);
            format!(
                "{}：MP3 {}帧 {} {}{} trailing{}",
                name,
                m.frames,
                mode,
                sr.map(|s| format!("{s}Hz ")).unwrap_or_default(),
                m.versions.keys().copied().collect::<Vec<_>>().join("/"),
                m.trailing,
            )
        }
        Kind::Raw(len) => format!("{name}：非 WAV/MP3（{len} 字节）"),
    }
}

pub(crate) fn info(
    file: Option<&Path>,
    game: Option<&Path>,
    name: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let (label, data) = match (file, game, name) {
        (Some(f), _, _) => (f.display().to_string(), std::fs::read(f)?),
        (None, Some(g), Some(n)) => {
            let arcs = open_cascade(g)?;
            let data = read_with_error(&arcs, n).map_err(|e| format!("{n}: {e}"))?;
            (n.to_string(), data)
        }
        _ => return Err("需要 file，或 --game 与 --name 成对".into()),
    };
    let kind = classify(&data).map_err(|e| format!("{label}: {e}"))?;
    println!("{}", describe(&label, &kind));
    if let Kind::Wav(w) = &kind {
        let catalog: Vec<String> = w.chunks.iter().map(|c| c.to_string()).collect();
        println!("  chunk 目录：{}", catalog.join("  "));
    }
    Ok(())
}

fn top(entries: Vec<String>, n: usize) -> String {
    if entries.is_empty() {
        return "—".to_string();
    }
    entries.into_iter().take(n).collect::<Vec<_>>().join("  ")
}

pub(crate) fn scan(
    game: &Path,
    filter: &str,
    limit: usize,
    decode_samples: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let arcs = open_cascade(game)?;
    let needle = filter.to_ascii_lowercase();

    let mut names: BTreeMap<String, ()> = BTreeMap::new(); // BTreeSet 语义，键排序稳定
    for arc in &arcs {
        for name in arc.file_names() {
            let lower = name.to_ascii_lowercase();
            if (lower.ends_with(".wav") || lower.ends_with(".mp3")) && lower.starts_with(&needle) {
                names.insert(name, ());
            }
        }
    }
    let names: Vec<String> = names.into_keys().collect();
    let total = if limit == 0 {
        names.len()
    } else {
        names.len().min(limit)
    };

    println!(
        "扫描 {}（归档 {} 个，前缀 \"{}\"，上限 {}）",
        game.display(),
        arcs.len(),
        filter,
        if limit == 0 {
            "不限".to_string()
        } else {
            limit.to_string()
        }
    );
    println!("  命中 {} 条声音，解析 {} 条", names.len(), total);

    let (mut ok, mut wav_n, mut mp3_n) = (0usize, 0usize, 0usize);
    let mut fmt_tags: BTreeMap<String, usize> = BTreeMap::new();
    let mut shapes: BTreeMap<(u32, u16, u16), usize> = BTreeMap::new(); // (采样率,声道,位深)
    let mut versions: BTreeMap<String, usize> = BTreeMap::new();
    let mut layers: BTreeMap<String, usize> = BTreeMap::new();
    let mut mp3_shapes: BTreeMap<(u32, String), usize> = BTreeMap::new(); // (采样率,声道式)
    let mut bitrates: BTreeMap<u32, usize> = BTreeMap::new();
    let mut with_trailing: Vec<String> = Vec::new();
    let mut raw: Vec<String> = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    // A2 样本级解码统计（--decode）：走读成功之后再解全样本
    let (mut dec_ok, mut dec_silent, mut dec_secs) = (0u32, 0u32, 0f64);
    let mut dec_peaks: BTreeMap<&'static str, u32> = BTreeMap::new();
    let mut dec_failures: Vec<String> = Vec::new();
    let mut decode_one = |data: &[u8], is_wav: bool, name: &str| {
        let r = if is_wav {
            w3audio::pcm::decode_wav(data)
        } else {
            w3audio::pcm::decode_mp3(data)
        };
        match r {
            Ok(p) => {
                dec_ok += 1;
                dec_secs += p.duration_secs();
                if p.is_silent() {
                    dec_silent += 1;
                }
                let band = if p.peak() >= 10_000 {
                    "≥1万"
                } else if p.peak() >= 1_000 {
                    "1千–1万"
                } else {
                    "<1千"
                };
                *dec_peaks.entry(band).or_default() += 1;
            }
            Err(e) => dec_failures.push(format!("{name}: {e}")),
        }
    };

    for name in names.iter().take(total) {
        let data = match read_with_error(&arcs, name) {
            Ok(d) => d,
            Err(e) => {
                failures.push(format!("{name}: {e}"));
                continue;
            }
        };
        match classify(&data) {
            Ok(Kind::Wav(w)) => {
                ok += 1;
                wav_n += 1;
                *fmt_tags
                    .entry(wav::format_tag_name(w.format_tag))
                    .or_default() += 1;
                *shapes
                    .entry((w.sample_rate, w.channels, w.bits_per_sample))
                    .or_default() += 1;
                if w.trailing > 0 {
                    with_trailing.push(format!("{name}(+{})", w.trailing));
                }
                if decode_samples {
                    decode_one(&data, true, name);
                }
            }
            Ok(Kind::Mp3(m)) => {
                ok += 1;
                mp3_n += 1;
                for (k, c) in &m.versions {
                    *versions.entry(k.to_string()).or_default() += c;
                }
                for (k, c) in &m.layers {
                    *layers.entry(k.to_string()).or_default() += c;
                }
                // 直方图按「文件主导形」聚合（一文件内混分布极罕见，A0 不展开逐帧）
                let dom_mode = m
                    .channel_modes
                    .iter()
                    .max_by_key(|(_, c)| **c)
                    .map(|(k, _)| k.to_string())
                    .unwrap_or_default();
                let dom_sr = m
                    .sample_rates
                    .iter()
                    .max_by_key(|(_, c)| **c)
                    .map(|(k, _)| *k)
                    .unwrap_or(0);
                *mp3_shapes.entry((dom_sr, dom_mode)).or_default() += 1;
                for (k, c) in &m.bitrates {
                    *bitrates.entry(*k).or_default() += c;
                }
                if m.trailing > 0 {
                    with_trailing.push(format!("{name}(+{})", m.trailing));
                }
                if decode_samples {
                    decode_one(&data, false, name);
                }
            }
            Ok(Kind::Raw(_)) => raw.push(name.clone()),
            Err(e) => failures.push(format!("{name}: {e}")),
        }
    }

    println!("  解析成功 {}（WAV {} / MP3 {}）", ok, wav_n, mp3_n);
    println!(
        "  WAV fmt tag：{}",
        top(
            fmt_tags.iter().map(|(k, c)| format!("{k}×{c}")).collect(),
            8
        )
    );
    println!(
        "  WAV 形（Hz,ch,bits）：{}",
        top(
            shapes
                .iter()
                .map(|((sr, ch, b), c)| format!("{sr}/{ch}ch/{b}b×{c}"))
                .collect(),
            10
        )
    );
    println!(
        "  MP3 版本：{}",
        top(
            versions.iter().map(|(k, c)| format!("{k}×{c}")).collect(),
            4
        )
    );
    println!(
        "  MP3 层：{}",
        top(layers.iter().map(|(k, c)| format!("{k}×{c}")).collect(), 4)
    );
    println!(
        "  MP3 形（Hz,声道式）：{}",
        top(
            mp3_shapes
                .iter()
                .map(|((sr, m), c)| format!("{sr}/{m}×{c}"))
                .collect(),
            8
        )
    );
    println!(
        "  MP3 比特率：{}",
        top(
            bitrates.iter().map(|(k, c)| format!("{k}k×{c}")).collect(),
            10
        )
    );
    if decode_samples {
        println!(
            "  样本解码：成功 {} / 失败 {} / 静音 {}；时长合计 {:.1} 分",
            dec_ok,
            dec_failures.len(),
            dec_silent,
            dec_secs / 60.0
        );
        println!(
            "  峰值分布：{}",
            top(
                dec_peaks.iter().map(|(k, c)| format!("{k}×{c}")).collect(),
                3
            )
        );
        if !dec_failures.is_empty() {
            println!("  解码失败 {} 条：", dec_failures.len());
            for f in dec_failures.iter().take(8) {
                println!("    {f}");
            }
        }
    }
    if !raw.is_empty() {
        println!(
            "  非 WAV/MP3（扩展名误导）：{} 条 — {}",
            raw.len(),
            top(raw, 5)
        );
    }
    if !with_trailing.is_empty() {
        println!(
            "  尾部残余记档：{} 条 — {}",
            with_trailing.len(),
            top(with_trailing, 5)
        );
    }
    if failures.is_empty() {
        println!("  失败 0 条");
    } else {
        // 按原因聚合（A0 的验收口径是「失败 100% 定因」而不是零失败：
        // war3x.mpq 加密声音块的 0x41 扇区压缩是记档缺口，见 AUDIO.md §4）
        let mut by_reason: BTreeMap<String, usize> = BTreeMap::new();
        for f in &failures {
            let reason = if f.contains("不支持的压缩算法") {
                "未支持压缩算法（0x41/0x81 = Huffman+ADPCM，WAVE 专用，A1 刀）"
            } else if f.contains("文件未找到") {
                "listfile 幽灵条目（有名无块，暴雪删除残留）"
            } else if f.contains("越界") {
                "结构越界"
            } else {
                "其他"
            };
            *by_reason.entry(reason.to_string()).or_default() += 1;
        }
        println!("  失败 {} 条，按原因：", failures.len());
        for (reason, count) in &by_reason {
            println!("    {reason}：{count}");
        }
        for f in failures.iter().take(8) {
            println!("    例：{f}");
        }
    }
    Ok(())
}
