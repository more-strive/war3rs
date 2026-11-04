//! misc 域测试：合成解析（容错面）+ DotA 真语料锁

use super::MiscData;

/// 合成：两键齐取、未知键忽略、坏值跳过（None 走键缺席路径）
#[test]
fn parse_synthetic() {
    let m = MiscData::parse(
        b"[Misc]\nNeedHeroXP=100,300,600\nHeroExpRange=1200.0\nUnknownKey=1\nBad=x,y\n",
    );
    assert_eq!(m.hero_xp_needed.as_deref(), Some(&[100, 300, 600][..]));
    assert_eq!(m.hero_xp_range, Some(1200.0));
    // 坏值（非数值）整值丢弃，但键存在与否按行计——Bad 不产生任何槽
    let m2 = MiscData::parse(b"HeroExpRange=abc\n");
    assert_eq!(m2.hero_xp_range, None);
    // 空输入 = 全默认
    assert_eq!(MiscData::parse(b""), MiscData::default());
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
