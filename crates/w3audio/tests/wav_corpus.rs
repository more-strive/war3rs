//! 真语料锁：四档 MPQ 里**每条 `.wav` 都要走读成功**。
//!
//! A0/A2 只做过一次性 `audio scan` 清点，没留下回归锁——A2 验收时语料被换，
//! 3 881 条 WAV 判「chunk 乱码」，没有一个测试能说话。本文件补上这道门：
//! 逐条 `Archive::read` + `wav::parse`，失败即点名（档名 + 路径 + 错误）。
//!
//! 依据 `testdata/WarcraftIIIFrozenThrone`（不入库）；缺失即跳过。
//!
//! 两条实测口径（2026-11-06，四档 3 882 条）：
//! - **尾部填充是常态，不是坏档**：`data` 头声明原始样本数，其后还跟着
//!   ADPCM 整块对齐多出的几十字节（**2 994 条**都有，共 386 032 字节，单条最长
//!   1 824）。这 2 994 正是 A2 记为「WAV 走读失败」的那批——不是解压坏了，是
//!   容器走读对尾巴过严。`data_len` 才是权威，尾巴只记 `trailing`、不拒收。
//! - **已知素材坏尾 1 例**：`war3.mpq` 的 `GhoulWarcry1.wav` 末扇区只有
//!   2 字节 ADPCM 流头（缺每声道初始样本），解不出任何样本——原版同样只能
//!   得到静音。留作点名白名单，不静默略过；数量超出即测试失败。

use std::path::Path;

use w3mpq::Archive;

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
const ARCHIVES: [&str; 4] = ["war3.mpq", "war3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"];

/// MPQ 读取层已知失败的条目（素材自带坏尾；见文件头）
const KNOWN_BAD: [&str; 1] = ["GhoulWarcry1.wav"];

#[test]
fn every_corpus_wav_parses() {
    if !Path::new(GAME).is_dir() {
        eprintln!("跳过：语料目录 {GAME} 不在场");
        return;
    }
    let (mut total, mut read_failed, mut parsed) = (0usize, Vec::new(), 0usize);
    let (mut with_tail, mut tail_bytes, mut max_tail) = (0usize, 0usize, 0usize);
    let mut parse_failed: Vec<String> = Vec::new();

    for arc_name in ARCHIVES {
        let path = format!("{GAME}/{arc_name}");
        if !Path::new(&path).is_file() {
            continue;
        }
        let arc = Archive::open(&path).unwrap_or_else(|e| panic!("{arc_name} 打不开: {e}"));
        for name in arc
            .file_names()
            .into_iter()
            .filter(|n| n.to_ascii_lowercase().ends_with(".wav"))
        {
            total += 1;
            match arc.read(&name) {
                Ok(data) => match w3audio::wav::parse(&data) {
                    Ok(w) => {
                        parsed += 1;
                        if w.trailing > 0 {
                            with_tail += 1;
                            tail_bytes += w.trailing;
                            max_tail = max_tail.max(w.trailing);
                        }
                        // data 区间必须落在文件内（解析器与解码器共用的前提）
                        assert!(
                            w.data_offset + w.data_len <= data.len(),
                            "{arc_name}!{name}: data 区间越界"
                        );
                    }
                    Err(e) => parse_failed.push(format!("{arc_name}!{name}: {e}")),
                },
                Err(e) => read_failed.push((name, e.to_string())),
            }
        }
    }

    // MPQ 读取层：只允许点名白名单里的素材坏尾
    let unexpected: Vec<&(String, String)> = read_failed
        .iter()
        .filter(|(n, _)| {
            let base = n.rsplit('\\').next().unwrap_or(n);
            !KNOWN_BAD.iter().any(|k| k.eq_ignore_ascii_case(base))
        })
        .collect();
    assert!(
        unexpected.is_empty(),
        "MPQ 读取失败 {} 条（白名单外 {} 条）：\n{}",
        read_failed.len(),
        unexpected.len(),
        unexpected
            .iter()
            .take(10)
            .map(|(n, e)| format!("  {n}: {e}"))
            .collect::<Vec<_>>()
            .join("\n")
    );

    eprintln!(
        "语料 wav {total} 条：走读干净 {parsed}，解析失败 {}，MPQ 失败 {}（白名单内 {}）；\
         带尾部填充 {with_tail} 条（共 {tail_bytes} 字节，单条最长 {max_tail}）",
        parse_failed.len(),
        read_failed.len(),
        read_failed.len() - unexpected.len()
    );

    assert!(
        total > 3800,
        "语料条数缩水：{total}（应为四档 3 882 条量级）"
    );
    assert!(
        parse_failed.is_empty(),
        "WAV 容器走读失败 {} 条（前 10）：\n{}",
        parse_failed.len(),
        parse_failed
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(parsed > 3800, "走读成功数缩水：{parsed}");
    // 尾部填充是战3 语料的常态：这条掉了说明「容忍」逻辑被收紧回硬拒
    assert!(
        with_tail > 2900,
        "带尾部填充的条数骤降：{with_tail}（容忍逻辑可能被改回硬拒）"
    );
}

/// 解码面同上锁：PCM(tag 1 / 16bit) 全量解一遍，样本数必须等于 `data_len/2`。
///
/// A2 验收只覆盖「走读干净子集」3 364 条；容器松绑后 PCM 全集才真正可达。
/// 这里同时验尾填充**没有被算进样本**（多算会立刻在样本数上暴露）。
#[test]
fn every_pcm_corpus_wav_decodes() {
    if !Path::new(GAME).is_dir() {
        eprintln!("跳过：语料目录 {GAME} 不在场");
        return;
    }
    let (mut decoded, mut skipped) = (0usize, 0usize);
    let mut failures: Vec<String> = Vec::new();
    let mut samples_total: u64 = 0;

    for arc_name in ARCHIVES {
        let path = format!("{GAME}/{arc_name}");
        if !Path::new(&path).is_file() {
            continue;
        }
        let arc = Archive::open(&path).unwrap_or_else(|e| panic!("{arc_name} 打不开: {e}"));
        for name in arc
            .file_names()
            .into_iter()
            .filter(|n| n.to_ascii_lowercase().ends_with(".wav"))
        {
            let Ok(data) = arc.read(&name) else {
                continue; // MPQ 层白名单项由上一条测试点名
            };
            let Ok(w) = w3audio::wav::parse(&data) else {
                continue;
            };
            if w.format_tag != 1 || w.bits_per_sample != 16 {
                skipped += 1;
                continue;
            }
            match w3audio::pcm::decode(&data) {
                Ok(p) => {
                    let want = w.data_len / 2;
                    if p.samples.len() != want {
                        failures.push(format!(
                            "{arc_name}!{name}: 样本 {} ≠ data_len/2 {want}",
                            p.samples.len()
                        ));
                    }
                    decoded += 1;
                    samples_total += p.samples.len() as u64;
                }
                Err(e) => failures.push(format!("{arc_name}!{name}: {e}")),
            }
        }
    }

    eprintln!(
        "PCM 解码 {decoded} 条（跳过非 PCM/非 16bit {skipped} 条），样本合计 {samples_total}；失败 {}",
        failures.len()
    );
    assert!(decoded > 3800, "PCM 解码条数缩水：{decoded}");
    assert!(
        failures.is_empty(),
        "PCM 解码失败 {} 条（前 10）：\n{}",
        failures.len(),
        failures
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
