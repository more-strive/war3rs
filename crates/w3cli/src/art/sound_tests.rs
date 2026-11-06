use super::sound_probe;
use w3render::sound::{AckEvent, SoundReq};
const HFOO: u32 = 0x6866_6F6F;

fn game_dir() -> Option<std::path::PathBuf> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    dir.is_dir().then_some(dir)
}

/// hfoo acknowledgement chain: unit binding, sound table, archive extraction, and PCM decode.
#[test]
fn footman_acks_resolve_and_decode() {
    let Some(dir) = game_dir() else {
        eprintln!("跳过：缺游戏安装目录");
        return;
    };
    let probe = sound_probe(&dir);
    for e in [
        AckEvent::What,
        AckEvent::Pissed,
        AckEvent::Yes,
        AckEvent::YesAttack,
        AckEvent::Ready,
    ] {
        let d = probe(&SoundReq::Ack {
            rawcode: HFOO,
            event: e,
        })
        .unwrap_or_else(|| panic!("hfoo {:?} 未解析出样本", e));
        assert_eq!(d.sample_rate, 22_050);
        assert_eq!(d.channels, 1);
        assert!(!d.samples.is_empty());
        assert!(d.volume > 0.9 && d.volume <= 1.0, "音量 {}", d.volume);
        let peak = d.samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(peak > 500, "{:?} 峰值 {}", e, peak);
    }
}

/// Unknown rawcode and repeated request exercise stable misses and cache hits.
#[test]
fn unknown_rawcode_degrades_and_cache_hits() {
    let Some(dir) = game_dir() else {
        eprintln!("跳过：缺游戏安装目录");
        return;
    };
    let probe = sound_probe(&dir);
    assert!(probe(&SoundReq::Ack {
        rawcode: 0x7A7A_7A7A,
        event: AckEvent::What
    })
    .is_none());
    let a = probe(&SoundReq::Ack {
        rawcode: HFOO,
        event: AckEvent::What,
    })
    .unwrap();
    let b = probe(&SoundReq::Ack {
        rawcode: HFOO,
        event: AckEvent::What,
    })
    .unwrap();
    assert_eq!(a.samples, b.samples);
    assert_eq!(a.sample_rate, b.sample_rate);
}

/// Death and hit sound chains use animation sounds and weapon/material lookup.
#[test]
fn combat_sounds_resolve() {
    let Some(dir) = game_dir() else {
        eprintln!("跳过：缺游戏安装目录");
        return;
    };
    let probe = sound_probe(&dir);
    let died = probe(&SoundReq::Died { rawcode: HFOO })
        .expect("hfoo 死亡声未解析（AnimSounds FootmanDeath 链）");
    assert_eq!(died.sample_rate, 22_050);
    let peak = died.samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
    assert!(peak > 500, "死亡声峰值 {peak}");
    let hit = probe(&SoundReq::Hit {
        attacker: HFOO,
        target: HFOO,
    })
    .expect("hfoo×hfoo 命中声未解析（武器音×材质链）");
    assert!(!hit.samples.is_empty());
}
