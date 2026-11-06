//! anim_sound 单测：合成 SLK 双表锁结构 + 真语料锁（在场即验）。

use super::*;

/// 合成一对最小 SLK（AnimSounds 同族 15 列 + AnimLookups 3 列）
fn synth() -> (Vec<u8>, Vec<u8>) {
    let anim = b"ID;PWXL;N;E
C;X1;Y1;K\"SoundName\"
C;X2;K\"FileNames\"
C;X3;K\"DirectoryBase\"
C;X4;K\"Volume\"
C;X5;K\"Pitch\"
C;X6;K\"PitchVariance\"
C;X7;K\"Priority\"
C;X8;K\"Channel\"
C;X9;K\"Flags\"
C;X10;K\"MinDistance\"
C;X11;K\"MaxDistance\"
C;X12;K\"DistanceCutoff\"
C;X13;K\"EAXFlags\"
C;X14;K\"InBeta\"
C;X15;K\"version\"
C;Y2;X1;K\"FootmanDeath\"
C;X2;K\"FootmanDeath1.wav\"
C;X3;K\"Units\\\\Human\\\\Footman\\\\\"
C;X4;K127
C;Y3;X1;K\"BloodlustLaunch\"
C;X2;K\"Bloodlust1.wav\"
C;X4;K90
E
";
    let lookups = b"ID;PWXL;N;E
C;X1;Y1;K\"AnimSoundEvent\"
C;X2;K\"SoundLabel\"
C;X3;K\"InBeta\"
C;Y2;X1;K\"ABLO\"
C;X2;K\"Bloodlust\"
C;Y3;X1;K\"AAST\"
C;X2;K\"AncestralSpirit\"
E
";
    (anim.to_vec(), lookups.to_vec())
}

#[test]
fn synthetic_tables_parse_and_resolve() {
    let (a, l) = synth();
    let t = AnimSoundTable::from_slk(&a, &l).unwrap();
    assert_eq!(t.len(), 2);
    let death = t.death("Footman").unwrap();
    assert_eq!(death.files, ["FootmanDeath1.wav".to_string()]);
    assert_eq!(death.volume, 127);
    // 大小写不敏感（A3b 同款口径）
    assert!(t.death("footman").is_some());
    assert!(t.death("Knight").is_none());
    // 4CC 映射 + 弹道两形
    assert_eq!(t.label("ABLO"), Some("Bloodlust"));
    assert!(t.launch("Bloodlust").is_some());
    assert!(t.impact("Bloodlust").is_none());
}

/// 真语料锁：四档级联在场即验（缺席跳过）——§4.6 定案的锚点逐条钉住
#[test]
fn corpus_anchors() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    if !dir.is_dir() {
        eprintln!("跳过：缺游戏安装目录");
        return;
    }
    let read = |name: &str| -> Option<Vec<u8>> {
        use w3mpq::Archive;
        const ORDER: [&str; 4] = ["war3.mpq", "war3x.mpq", "War3Patch.mpq", "War3xLocal.mpq"];
        let arcs: Vec<Archive> = ORDER
            .iter()
            .filter_map(|n| Archive::open(dir.join(n)).ok())
            .collect();
        arcs.iter().rev().find_map(|a| a.read(name).ok())
    };
    // w3audio 不依赖 w3mpq——本测试从 dev 侧借（A3a/A3b 语料锁同款：集成
    // 面的表由 w3cli 抽，这里用 dev-dependency 直读仅为锁数据形态）
    let (Some(anim), Some(lookups)) = (read(SLK_PATH), read(LOOKUPS_SLK_PATH)) else {
        eprintln!("跳过：级联缺表");
        return;
    };
    let t = AnimSoundTable::from_slk(&anim, &lookups).unwrap();
    if std::env::var_os("A3D_DEBUG").is_some() {
        let slk = w3formats::slk::Slk::parse(&lookups).unwrap();
        eprintln!("headers: {:?}", slk.header());
        eprintln!(
            "first rows: {:?}",
            slk.by_key().iter().take(2).collect::<Vec<_>>()
        );
    }
    // 规模（§4.6：594 行 / 614 映射，容 ±10 防版本漂移误伤）
    assert!(t.len() > 580, "AnimSounds 行数 {}", t.len());
    assert!(t.lookups.len() > 600, "映射数 {}", t.lookups.len());
    // 死亡锚点：常规单位/英雄形/大小写
    assert!(t.death("Footman").is_some());
    assert!(t.death("HeroPaladin").is_some());
    assert!(t.death("Acolyte").is_some());
    // ack 类不在此表（A3a §4.4 互证）
    assert!(t.get("FootmanWhat").is_none());
    // 4CC 映射 → 基名裸行（Bloodlust 是 buff 系：声音就是裸行本体）；
    // Launch 属导弹系技能（StormBolt）
    assert_eq!(t.label("ABLO"), Some("Bloodlust"));
    assert!(t.get("Bloodlust").is_some());
    assert!(t.launch("StormBolt").is_some());
    // 出手声三形（§4.6 其他例实证的行键）
    assert!(t.attack_swing("AncientOfTheEarth").is_some()); // Attack1 形
    assert!(t.attack_swing("AncientProtector").is_some()); // MeleeAttack1 形
}
