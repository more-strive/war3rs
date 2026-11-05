//! misc 域测试：合成解析（容错面）+ DotA 真语料锁

use super::MiscData;

/// 合成：两键齐取、未知键忽略、坏值跳过（None 走键缺席路径）
#[test]
fn parse_synthetic() {
    let m = MiscData::parse(
        b"[Misc]\nNeedHeroXP=100,300,600\nHeroExpRange=1200.0\nDefenseArmor=0.06\n\
          UnknownKey=1\nBad=x,y\n",
    );
    assert_eq!(m.hero_xp_needed.as_deref(), Some(&[100, 300, 600][..]));
    assert_eq!(m.hero_xp_range, Some(1200.0));
    assert_eq!(m.defense_armor, Some(0.06));
    // 坏值（非数值）整值丢弃，但键存在与否按行计——Bad 不产生任何槽
    let m2 = MiscData::parse(b"HeroExpRange=abc\n");
    assert_eq!(m2.hero_xp_range, None);
    // 空输入 = 全默认
    assert_eq!(MiscData::parse(b""), MiscData::default());
}

/// 三围加成键族（八键）：合成全键解析 + 坏值跳过
#[test]
fn parse_attribute_bonus_synthetic() {
    let m = MiscData::parse(
        b"[Misc]\nStrHitPointBonus=25.0\nStrRegenBonus=0.05\nAgiDefenseBase=0.0\n\
          AgiDefenseBonus=0.3\nAgiAttackSpeedBonus=0.02\nAgiMoveBonus=0.1\n\
          IntManaBonus=15.0\nIntRegenBonus=0.05\n",
    );
    assert_eq!(m.str_hit_point_bonus, Some(25.0));
    assert_eq!(m.str_regen_bonus, Some(0.05));
    assert_eq!(m.agi_defense_base, Some(0.0));
    assert_eq!(m.agi_defense_bonus, Some(0.3));
    assert_eq!(m.agi_attack_speed_bonus, Some(0.02));
    assert_eq!(m.agi_move_bonus, Some(0.1));
    assert_eq!(m.int_mana_bonus, Some(15.0));
    assert_eq!(m.int_regen_bonus, Some(0.05));
    // 坏值 = 键缺席
    let bad = MiscData::parse(b"StrHitPointBonus=zzz\nDefenseArmor=zzz\n");
    assert_eq!(bad.str_hit_point_bonus, None);
    assert_eq!(bad.defense_armor, None, "坏值 = 键缺席");
}

/// 1.27 安装底表锁：`Units\MiscData.txt` 的 DefenseArmor=0.06。
/// **语料陷阱（2026-11-04 实测）**：War3Patch.mpq 里这份文件是**稀疏覆盖**
/// （44 键 vs war3.mpq 92 键）——按「后开归档整文件命中」取首个会丢掉
/// 53 个键（含 DefenseArmor）。本测试按加载序合并键（引擎内部是键合并
/// 还是缺键走内置默认，本机不可区分，假设档）；资产缺席跳过
#[test]
fn game_misc_defense_armor_corpus() {
    use w3mpq::VirtualFileSystem as _;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    let mut kv = std::collections::BTreeMap::new();
    for name in ["war3.mpq", "War3x.mpq", "War3Patch.mpq", "War3xLocal.mpq"] {
        let path = dir.join(name);
        if !path.is_file() {
            continue;
        }
        let arc = w3mpq::Archive::open(&path).unwrap();
        if let Ok(bytes) = arc.read_file(r"Units\MiscData.txt") {
            for line in String::from_utf8_lossy(&bytes).lines() {
                let line = line.trim();
                if line.starts_with("//") {
                    continue;
                }
                if let Some((k, v)) = line.split_once('=') {
                    kv.insert(k.trim().to_string(), v.trim().to_string());
                }
            }
        }
    }
    if kv.is_empty() {
        eprintln!("跳过：缺少游戏资产 {}", dir.display());
        return;
    }
    let text: String = kv.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    let m = MiscData::parse(text.as_bytes());
    assert_eq!(m.defense_armor, Some(0.06), "1.27 底表护甲系数");
    assert_eq!(m.str_hit_point_bonus, Some(25.0), "1.27 原版每力量 25 HP");
    assert_eq!(m.int_mana_bonus, Some(15.0), "1.27 原版每智力 15 MP");
}

/// DotA 6.83d 真语料锁：24 值门槛曲线首尾 + HeroExpRange=0.0
/// （引擎邻近分摊惰性——XP 分发是脚本系统的职责）
#[test]
fn dota_misc_corpus() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !path.is_file() {
        eprintln!("跳过：缺少 {}", path.display());
        return;
    }
    use w3mpq::VirtualFileSystem as _;
    let arc = w3mpq::Archive::open(&path).unwrap();
    let bytes = arc.read_file("war3mapMisc.txt").unwrap();
    let m = MiscData::parse(&bytes);
    let need = m.hero_xp_needed.expect("DotA 必有 NeedHeroXP");
    assert_eq!(need.len(), 24, "2..=25 级 24 值");
    assert_eq!(&need[..3], &[200, 500, 900], "L2/L3/L4 门槛");
    assert_eq!(*need.last().unwrap(), 32400, "L25 门槛");
    assert_eq!(m.hero_xp_range, Some(0.0), "DotA 关引擎邻近分摊");
}

/// DotA 6.83d 三围加成键族语料锁（3.5 三围换算数据半边；探针 2026-11-04
/// 实测定案）：**DotA 特调 ≠ 原版缺省**（Str 19 vs 25 / Int 13 vs 15 /
/// 敏甲负底 -1.0）——覆盖层走真值的必要性实证。消费半边（bridge/sim
/// 派生属性）另刀；引擎底表 Units\Misc.txt 本机 MPQ 缺席，原版缺省归
/// 消费侧假设档
#[test]
fn dota_attribute_bonus_corpus() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !path.is_file() {
        eprintln!("跳过：缺少 {}", path.display());
        return;
    }
    use w3mpq::VirtualFileSystem as _;
    let arc = w3mpq::Archive::open(&path).unwrap();
    let bytes = arc.read_file("war3mapMisc.txt").unwrap();
    let m = MiscData::parse(&bytes);
    assert_eq!(m.str_hit_point_bonus, Some(19.0), "DotA 每力量 19 HP");
    assert_eq!(m.str_regen_bonus, Some(0.03));
    assert_eq!(m.agi_defense_base, Some(-1.0), "DotA 特有负护甲底");
    assert_eq!(m.agi_defense_bonus, Some(0.14));
    assert_eq!(m.agi_attack_speed_bonus, Some(0.01));
    assert_eq!(m.agi_move_bonus, Some(0.0), "DotA 关敏捷移速");
    assert_eq!(m.int_mana_bonus, Some(13.0), "DotA 每智力 13 MP");
    assert_eq!(m.int_regen_bonus, Some(0.04));
}

/// 昼夜三键语料锁（昼夜时钟刀）：底表两档一致 480/6/18——War3Patch 的
/// 44 键稀疏覆盖也带全三键（非 92→44 的丢失面），DotA 未覆盖走默认
#[test]
fn game_misc_day_cycle_corpus() {
    use w3mpq::VirtualFileSystem as _;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    let mut kv = std::collections::BTreeMap::new();
    for name in ["war3.mpq", "War3Patch.mpq"] {
        let path = dir.join(name);
        if !path.is_file() {
            continue;
        }
        let arc = w3mpq::Archive::open(&path).unwrap();
        if let Ok(bytes) = arc.read_file(r"Units\MiscData.txt") {
            for line in String::from_utf8_lossy(&bytes).lines() {
                if let Some((k, v)) = line.trim().split_once('=') {
                    kv.insert(k.trim().to_string(), v.trim().to_string());
                }
            }
        }
    }
    if kv.is_empty() {
        eprintln!("跳过：缺少游戏资产 {}", dir.display());
        return;
    }
    let misc = MiscData::parse(
        kv.iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("\n")
            .as_bytes(),
    );
    assert_eq!(
        misc.day_length,
        Some(480.0),
        "DayLength=480（底表两档一致）"
    );
    assert_eq!(misc.dawn, Some(6.0), "Dawn=6");
    assert_eq!(misc.dusk, Some(18.0), "Dusk=18");
    assert_eq!(
        misc.invis_speed,
        Some(0.4),
        "InvisSpeed=0.4（重隐窗口真值源）"
    );
}
