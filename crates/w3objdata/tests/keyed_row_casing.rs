//! 底表行键大小写安全锁（305 刀——resolve_base 大小写不敏感回退的
//! 语料边界）。
//!
//! 锁两件事：① 三张单位底表（unitUI/UnitData/UnitBalance）**无「仅
//! case 差」碰撞组**——这是精确命中优先语义的前提（真出现碰撞时
//! fallback 语义需要重新评估，锁在此处拦住）；② 怪癖族在册（
//! `Hpal`/`Hamg`/`Emoo`——若未来补丁归一行键 casing，此处先红提示
//! 更新口径）。跨源解行（小写 id → `Hpal` 行）的主守卫在
//! `unit_shadows.rs`（hpal 170 锚走 meta+resolve_base 统一机器）。
//!
//! ⚠ 305 收刀时 testdata 语料缺席（分发语料 10:47 被清、恢复通道
//! blocked）——本锁**从未跑绿不得随刀入库**（231 课：无语料静默
//! 跳过会让未验锁潜伏）。

use std::path::Path;

use w3formats::slk::Slk;
use w3mpq::Archive;
use w3objdata::GameData;

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

#[test]
fn row_key_casing_safety() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(GAME);
    if !dir.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let arc = Archive::open(dir.join("war3.mpq")).unwrap();
    for table in [
        r"Units\unitUI.slk",
        r"Units\UnitData.slk",
        r"Units\UnitBalance.slk",
    ] {
        let slk = Slk::parse(&arc.read(table).unwrap()).unwrap();
        let rows = slk.by_key();
        let mut lows: Vec<String> = rows.keys().map(|k| k.to_ascii_lowercase()).collect();
        lows.sort();
        let collisions: Vec<&[String]> = lows.windows(2).filter(|w| w[0] == w[1]).collect();
        assert!(
            collisions.is_empty(),
            "{table} 存在仅 case 差碰撞组（精确优先前提被破坏）: {collisions:?}"
        );
    }

    // 怪癖族在册（基表原始 casing；级联最新归档胜——patch 若归一这里先红）
    let mut game = GameData::open(&dir).unwrap();
    for unit in ["Hpal", "Hamg", "Emoo"] {
        let id: [u8; 4] = unit.as_bytes().try_into().unwrap();
        let shadow = game
            .unit_shadow(&id)
            .unwrap()
            .unwrap_or_else(|| panic!("{unit}（怪癖族）应有影参数——casing 回退失效？"));
        assert!(shadow.w > 0.0, "{unit} 影宽应非零");
    }
}
