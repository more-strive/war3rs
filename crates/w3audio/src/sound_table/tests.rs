//! 声音表单测：合成 SLK 锁字段、事件分组、目录拼接与拒收形。

use super::*;

/// 最小 SLK（两行：一行全字段、一行只有文件列表）
fn slk_bytes() -> Vec<u8> {
    let text = concat!(
        "ID;PWXL;N;E\n",
        "B;X15;Y3;D0\n",
        "C;X1;Y1;K\"SoundName\"\n",
        "C;X2;K\"FileNames\"\n",
        "C;X3;K\"DirectoryBase\"\n",
        "C;X4;K\"Volume\"\n",
        "C;X5;K\"Pitch\"\n",
        "C;X6;K\"PitchVariance\"\n",
        "C;X7;K\"Priority\"\n",
        "C;X8;K\"Channel\"\n",
        "C;X9;K\"Flags\"\n",
        "C;X10;K\"MinDistance\"\n",
        "C;X11;K\"MaxDistance\"\n",
        "C;X12;K\"DistanceCutoff\"\n",
        "C;X13;K\"EAXFlags\"\n",
        "C;X14;K\"InBeta\"\n",
        "C;X15;K\"version\"\n",
        "C;X1;Y2;K\"FootmanWhat\"\n",
        "C;X2;K\"FootmanWhat1.wav,FootmanWhat2.wav\"\n",
        "C;X3;K\"Units\\Human\\Footman\\\"\n",
        "C;X4;K127\n",
        "C;X5;K1\n",
        "C;X6;K0.01\n",
        "C;X7;K1000\n",
        "C;X8;K1\n",
        "C;X9;K\"WANT3D,RANDOMPITCH\"\n",
        "C;X10;K3000\n",
        "C;X11;K10000\n",
        "C;X12;K100000\n",
        "C;X13;K\"HeroAcksEAX\"\n",
        "C;X14;K0\n",
        "C;X15;K0\n",
        "C;X1;Y3;K\"FrostWyrmPissed\"\n",
        "C;X2;K\"FrostwyrmPissed1.wav,FrostwyrmPissed5,wav\"\n",
        "C;X3;K\"Units\\Undead\\FrostWyrm\\\"\n",
        "E\n",
    );
    text.as_bytes().to_vec()
}

#[test]
fn parses_fields_and_flags() {
    let table = SoundTable::from_slk(&slk_bytes()).expect("解析");
    assert_eq!(table.len(), 2);
    let what = table.get("FootmanWhat").expect("FootmanWhat");
    assert_eq!(what.files.len(), 2);
    assert_eq!(what.directory_base, "Units\\Human\\Footman\\");
    assert_eq!(what.volume, 127);
    assert_eq!(what.pitch, 1.0);
    assert_eq!(what.pitch_variance, 0.01);
    assert_eq!(what.priority, 1000);
    assert_eq!(what.channel, 1);
    assert!(what.flags.contains(SoundFlags::WANT_3D));
    assert!(what.flags.contains(SoundFlags::RANDOM_PITCH));
    assert!(!what.flags.contains(SoundFlags::CHANNEL_FULL_PREEMPT));
    assert_eq!(what.flags_text, "WANT3D,RANDOMPITCH");
    assert_eq!(what.min_distance, 3000.0);
    assert_eq!(what.distance_cutoff, 100_000.0);
    assert_eq!(what.eax_flags.as_deref(), Some("HeroAcksEAX"));
    assert!(what.is_3d());
    // 第二行只给文件名/目录，数值列缺格走默认
    let pissed = table.get("FrostWyrmPissed").expect("FrostWyrmPissed");
    assert_eq!(pissed.volume, 127);
    assert_eq!(pissed.pitch, 1.0);
    assert!(pissed.flags.is_empty());
    assert!(pissed.eax_flags.is_none());
    assert_eq!(
        pissed.paths().next().as_deref(),
        Some("Units\\Undead\\FrostWyrm\\FrostwyrmPissed1.wav")
    );
    // 2 条 + 3 个 token（含笔误拆出来的 2 个）
    assert_eq!(table.total_files(), 5);
}

#[test]
fn splits_names_longest_suffix_first() {
    // YesAttack 必须先于 Yes：否则基名会被切成 `FootmanYes`、事件 `Attack`
    let (base, event) = split_name("FootmanYesAttack");
    assert_eq!((base, event), ("Footman", Some(SoundEvent::YesAttack)));
    let (base, event) = split_name("FootmanYes");
    assert_eq!((base, event), ("Footman", Some(SoundEvent::Yes)));
    // 不归属：整名当基名、事件 None
    assert_eq!(split_name("SheepRandomSounds"), ("SheepRandomSounds", None));
    // 纯后缀（基名为空）不认：不能把 `Yes` 切成空基名
    assert_eq!(split_name("Yes"), ("Yes", None));
}

#[test]
fn groups_events_by_base_and_flags_unclassified() {
    let slk = concat!(
        "ID;PWXL;N;E\n",
        "B;X3;Y5;D0\n",
        "C;X1;Y1;K\"SoundName\"\n",
        "C;X2;K\"FileNames\"\n",
        "C;X3;K\"DirectoryBase\"\n",
        "C;X1;Y2;K\"GhoulWhat\"\n",
        "C;X2;K\"GhoulWhat1.wav\"\n",
        "C;X1;Y3;K\"GhoulYesAttack\"\n",
        "C;X1;Y4;K\"SheepRandomSounds\"\n",
        "C;X1;Y5;K\"FootmanWhat\"\n",
        "E\n",
    );
    let table = SoundTable::from_slk(slk.as_bytes()).expect("解析");
    let ghoul = table.events("Ghoul");
    assert_eq!(
        ghoul
            .iter()
            .map(|(e, entry)| (*e, entry.name.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (SoundEvent::What, "GhoulWhat"),
            (SoundEvent::YesAttack, "GhoulYesAttack"),
        ]
    );
    assert!(table.events("Footman").len() == 1);
    assert!(table.events("Nobody").is_empty());
    assert!(table.get_event("Ghoul", SoundEvent::Pissed).is_none());
    let unclassified: Vec<&str> = table
        .unclassified()
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    assert_eq!(unclassified, vec!["SheepRandomSounds"]);
    let bases = table.bases();
    assert_eq!(bases.len(), 3);
    assert_eq!(
        bases["Ghoul"],
        vec![SoundEvent::What, SoundEvent::YesAttack]
    );
    assert!(bases["SheepRandomSounds"].is_empty());
}

#[test]
fn flags_text_maps_known_and_ignores_unknown() {
    let flags =
        SoundFlags::from_text("WANT3D, NODUPEUSERNAMES ,CHANNELFULLPREEMPT,RANDOMPITCH,FUTUREFLAG");
    assert_eq!(flags.bits(), 0b1111);
    assert!(flags.contains(SoundFlags::NO_DUPE_USER_NAMES));
    assert!(flags.contains(SoundFlags::CHANNEL_FULL_PREEMPT));
    assert!(SoundFlags::from_text("").is_empty());
    assert!(SoundFlags::from_text("_").is_empty());
}

#[test]
fn reports_malformed_file_tokens() {
    let table = SoundTable::from_slk(&slk_bytes()).expect("解析");
    let bad: Vec<&str> = table
        .get("FrostWyrmPissed")
        .expect("行在")
        .malformed_files()
        .collect();
    // 逗号当点 → 两个非文件名 token（真实语料同款笔误）
    assert_eq!(bad, vec!["FrostwyrmPissed5", "wav"]);
    assert!(
        table
            .get("FootmanWhat")
            .expect("行在")
            .malformed_files()
            .count()
            == 0
    );
}

#[test]
fn joins_directory_separator_defensively() {
    // 三种真实形态：带尾 \（多数）、不带尾 \（29 行）、带前导 \（1 行）
    let mut entry = SoundEntry {
        name: "HeroTinkerWhat".to_string(),
        files: vec!["HeroTinkerWhat1.wav".to_string()],
        directory_base: "Units\\Creeps\\HeroTinker\\".to_string(),
        volume: 127,
        pitch: 1.0,
        pitch_variance: 0.0,
        priority: 1000,
        channel: 1,
        flags: SoundFlags::WANT_3D,
        flags_text: "WANT3D".to_string(),
        min_distance: 3000.0,
        max_distance: 10000.0,
        distance_cutoff: 100_000.0,
        eax_flags: None,
        in_beta: 0,
        version: 0,
    };
    assert_eq!(
        entry.file_path("HeroTinkerWhat1.wav"),
        "Units\\Creeps\\HeroTinker\\HeroTinkerWhat1.wav"
    );
    entry.directory_base = "Units\\Creeps\\HeroTinker".to_string();
    assert_eq!(
        entry.file_path("HeroTinkerWhat1.wav"),
        "Units\\Creeps\\HeroTinker\\HeroTinkerWhat1.wav",
        "缺尾分隔符时必须补一个"
    );
    entry.directory_base = "\\Units\\Creeps\\HeroTinkerFactory".to_string();
    assert_eq!(
        entry.file_path("PocketFactoryWhat.wav"),
        "Units\\Creeps\\HeroTinkerFactory\\PocketFactoryWhat.wav",
        "前导分隔符必须剪掉（MPQ 路径不带前导 \\）"
    );
    entry.directory_base = String::new();
    assert_eq!(entry.file_path("Bare.wav"), "Bare.wav");
}

#[test]
fn missing_sound_name_column_is_rejected() {
    let slk = concat!(
        "ID;PWXL;N;E\n",
        "B;X2;Y2;D0\n",
        "C;X1;Y1;K\"name\"\n",
        "C;X2;K\"files\"\n",
        "C;X1;Y2;K\"AWhat\"\n",
        "E\n",
    );
    assert!(matches!(
        SoundTable::from_slk(slk.as_bytes()),
        Err(Error::MissingColumn {
            path: SLK_PATH,
            column: "SoundName"
        })
    ));
}

#[test]
fn bad_number_names_row_and_column() {
    let slk = concat!(
        "ID;PWXL;N;E\n",
        "B;X4;Y2;D0\n",
        "C;X1;Y1;K\"SoundName\"\n",
        "C;X2;K\"FileNames\"\n",
        "C;X3;K\"DirectoryBase\"\n",
        "C;X4;K\"Volume\"\n",
        "C;X1;Y2;K\"AWhat\"\n",
        "C;X4;K\"loud\"\n",
        "E\n",
    );
    match SoundTable::from_slk(slk.as_bytes()) {
        Err(Error::BadNumber {
            path,
            row,
            column,
            text,
        }) => {
            assert_eq!(
                (path, row.as_str(), column, text.as_str()),
                (SLK_PATH, "AWhat", "Volume", "loud")
            );
        }
        other => panic!("应为 BadNumber，实得 {other:?}"),
    }
}
