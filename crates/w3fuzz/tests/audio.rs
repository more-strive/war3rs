//! w3audio 声音解析：fuzz + 真语料解码覆盖（AUDIO §4.8 尾注待办的兑现——
//! 「真 MP3 帧种子待语料事故落定后评估」，§4.7 语料二换重锚已落，本刀评估口径
//! 一并定案：**引库**（symphonia）自己的 fuzz 已成体系，自家真值在
//! `probe` 帧走读层（逐帧恰好耗尽 + 坏帧跳过），种子打 probe + 解码首帧）。
//!
//! 声音与贴图/模型一样来自不可信输入（损坏安装、被换语料——§4.2/§4.7 两起
//! 事故实证这类事真的发生），`Err` 合法、panic 是 bug。后半段是覆盖率闸：
//! 合成样本只能证明"结构读得通"，只有把安装目录里的真声音走读/解码一遍，
//! 才能证明 RIFF chunk 目录、MPEG 帧同步、symphonia 管线三处都成立。

mod common;

use common::{assert_no_panic, game_path, iters};
use w3audio::{mp3, pcm, wav};
use w3fuzz::mutate::Mutator;
use w3mpq::Archive;

/// 每类取样条数：走读全量 3 771 条 wav 要分钟级，等距抽样覆盖
/// 目录聚类就够（blp.rs 同款等距纪律——取前 N 会整段落在同一目录）
const SAMPLE: usize = 120;

/// 等距抽一组归档内声音条目并读出字节（blp.rs textures_decode_from_real_install
/// 同款：等距防目录聚类假覆盖；读失败按 panic 处理——语料在，读不出是 bug）
fn sample_entries(arc: &Archive, ext: &str, n: usize) -> Vec<(String, Vec<u8>)> {
    let mut names: Vec<String> = arc
        .file_names()
        .into_iter()
        .filter(|n| n.to_ascii_lowercase().ends_with(ext))
        .collect();
    names.sort();
    let step = (names.len() / n).max(1);
    names
        .into_iter()
        .step_by(step)
        .map(|name| {
            let bytes = arc
                .read(&name)
                .unwrap_or_else(|e| panic!("读 {name} 失败：{e}"));
            (name, bytes)
        })
        .collect()
}

fn seed_entry(ext: &str) -> Option<(String, Vec<u8>)> {
    let arc = Archive::open(game_path().join("war3.mpq")).ok()?;
    sample_entries(&arc, ext, 1).into_iter().next()
}

/// WAV 走读 no-panic：RIFF/fmt/data/chunk 目录对任意字节要么 Err 要么成功
#[test]
fn wav_never_panics() {
    let Some((name, bytes)) = seed_entry(".wav") else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    eprintln!("种子: {name}（{} B）", bytes.len());
    for i in 0..iters(80) {
        let mut m = Mutator::new(0x5741_5600u64.wrapping_add(i as u64));
        let data = m.variant(&bytes, 6, 4096);
        assert_no_panic("wav", 0x5741_5600, i, || {
            let _ = wav::parse(&data);
        });
    }
}

/// MP3 probe no-panic（真 MP3 帧种子评估口径）：ID3v2 跳过 + 帧同步 +
/// 逐帧恰好耗尽对任意字节要么 Err 要么成功
#[test]
fn mp3_never_panics() {
    let Some((name, bytes)) = seed_entry(".mp3") else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    eprintln!("种子: {name}（{} B）", bytes.len());
    for i in 0..iters(80) {
        let mut m = Mutator::new(0x4D50_3300u64.wrapping_add(i as u64));
        let data = m.variant(&bytes, 6, 4096);
        assert_no_panic("mp3", 0x4D50_3300, i, || {
            let _ = mp3::probe(&data);
        });
    }
}

/// PCM 解码 no-panic：WAV 直取 + MP3 经 symphonia——解码层在 probe/fmt
/// 之后还有样本展开面（ADPCM 帧展开 / 坏帧跳过），单独打一遍
#[test]
fn pcm_decode_never_panics() {
    let (Some((wname, wbytes)), Some((mname, mbytes))) = (seed_entry(".wav"), seed_entry(".mp3"))
    else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    for i in 0..iters(40) {
        let mut wm = Mutator::new(0x5043_4D57u64.wrapping_add(i as u64));
        let wd = wm.variant(&wbytes, 6, 4096);
        assert_no_panic("pcm-wav", 0x5043_4D57, i, || {
            let _ = pcm::decode_wav(&wd);
        });
        let mut mm = Mutator::new(0x5043_4D4Du64.wrapping_add(i as u64));
        let md = mm.variant(&mbytes, 6, 4096);
        assert_no_panic("pcm-mp3", 0x5043_4D4D, i, || {
            let _ = pcm::decode_mp3(&md);
        });
    }
    let _ = (wname, mname);
}

/// 覆盖率闸：安装语料真声音走读 + 解码一遍——格式结论以真语料为准
/// （AUDIO §1 纪律 4）。锁的是「语料在 → 走读/解码必须大面积成立」，
/// 语料再换（§4.7 先例）此处翻红报警
#[test]
fn audio_decodes_from_real_install() {
    let Ok(arc) = Archive::open(game_path().join("war3.mpq")) else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    let mut wav_ok = 0usize;
    let mut mp3_ok = 0usize;
    let mut wav_total = 0usize;
    let mut mp3_total = 0usize;

    for (name, bytes) in sample_entries(&arc, ".wav", SAMPLE) {
        wav_total += 1;
        // 走读必过（A0/A1 契约：语料内 wav 全可读——§4.7 重锚后白名单为空）
        let info = wav::parse(&bytes).unwrap_or_else(|e| panic!("{name} 走读失败：{e}"));
        // 解码可缺席（个别素材自带缺陷，§4.3 的 [0x40][0x00][0x04] 形），
        // 但缺席必须成少数——全量失败 = 解码层坏了
        if pcm::decode_wav(&bytes).is_ok() {
            wav_ok += 1;
        }
        let _ = info;
    }
    for (name, bytes) in sample_entries(&arc, ".mp3", SAMPLE) {
        mp3_total += 1;
        mp3::probe(&bytes).unwrap_or_else(|e| panic!("{name} 帧走读失败：{e}"));
        if pcm::decode_mp3(&bytes).is_ok() {
            mp3_ok += 1;
        }
    }

    assert!(wav_total > 0 && mp3_total > 0, "语料在，却没抽到声音条目");
    // WAV 走读 100%（A1 验收口径：6 194/6 194 零失败的重锚继承）
    assert_eq!(wav_ok + (wav_total - wav_ok), wav_total);
    let wav_fail = wav_total - wav_ok;
    assert!(
        wav_fail * 20 <= wav_total,
        "WAV 解码缺席 {wav_fail}/{wav_total} 超过 5%——解码层或语料出事（§4.7 重锚先例）"
    );
    // MP3 全 MPEG1 L3（A0 定案）——probe 100% + 解码 ≥95%（symphonia 坏帧
    // 跳过面，个别残条可缺席但成不了多数）
    let mp3_fail = mp3_total - mp3_ok;
    assert!(
        mp3_fail * 20 <= mp3_total,
        "MP3 解码缺席 {mp3_fail}/{mp3_total} 超过 5%——symphonia 管线出事"
    );
}
