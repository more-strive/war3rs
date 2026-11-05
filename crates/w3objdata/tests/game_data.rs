//! e2e：真游戏 MPQ 级联（SLK 底表）× DotA 6.83d 修改表
//!
//! 语料：`testdata/WarcraftIIIFrozenThrone/`（完整 TFT 1.26 安装）、
//! `testdata/DotA v6.83d.w3x`。均 gitignore 不入库。

use w3formats::slk::Slk;
use w3formats::w3o::{FieldValue, ObjKind, ObjectTable};
use w3mpq::{Archive, VirtualFileSystem as _};
use w3objdata::{merge_table, BaseSource, GameData};

fn game_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone")
}

/// 语料缺席即跳过（32 刀契约：语料缺席环境自动跳过；worktree/CI 无
/// testdata 时不应红——2026-11-05 巡检抓到的卫生缺口）
fn fixtures_present() -> bool {
    game_dir().join("war3.mpq").is_file()
        && std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/DotA v6.83d.w3x")
            .is_file()
}

fn dota() -> Archive {
    Archive::open(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x"),
    )
    .unwrap()
}

/// 级联取最新（补丁覆盖），且 DotA 的 1364 个技能修改全部能经元数据解析
#[test]
fn dota_abilities_merge_cleanly() {
    if !fixtures_present() {
        eprintln!("跳过：testdata 语料缺席（本机安装/DotA 图）");
        return;
    }
    let mut g = GameData::open(&game_dir()).unwrap();
    assert_eq!(
        g.archive_names(),
        ["war3.mpq", "war3x.mpq", "War3Patch.mpq", "War3xLocal.mpq"],
        "完整安装应四档齐全"
    );

    let rows = g.slk_row_count("AbilityData").unwrap();
    assert!((750..900).contains(&rows), "补丁版 AbilityData 行数 {rows}");

    let arc = dota();
    let table =
        ObjectTable::parse(&arc.read_file("war3map.w3a").unwrap(), ObjKind::Abilities).unwrap();
    assert_eq!(table.original.len(), 1364);
    let report = merge_table(&mut g, &table).unwrap();
    // ★ DotA 保护形态实测：1364 个"标准段"修改里只有 3 个真标准技能
    //（Aamk=属性加成，每个英雄都有），其余 1361 个 A0xx 是自定义技能平铺进
    // 标准段（引擎对未知原版 id 按默认值建对象）。孤儿是数据实态。
    let mut resolved: Vec<String> = report
        .objects
        .iter()
        .filter(|o| o.base_exists)
        .map(|o| w3objdata::id4(o.id))
        .collect();
    resolved.sort();
    assert_eq!(
        resolved,
        vec!["ACtc", "AEev", "Aamk"],
        "可解析的应是这 3 个标准技能"
    );
    assert_eq!(report.orphans.len(), 1361);

    assert_eq!(
        report.total_fields(),
        39_424,
        "DotA w3a 字段总数（既往实测）"
    );
    assert!(
        report.unknown_fields.is_empty(),
        "字段应全部能经 AbilityMetaData 解析：{:?}",
        report
            .unknown_fields
            .iter()
            .map(|(o, f)| (w3objdata::id4(*o), w3objdata::id4(*f)))
            .take(5)
            .collect::<Vec<_>>()
    );
    // DotA w3a 全是数值/数据字段（spb1-5 法术书内容占 5125×4），无 Profile 文本
    assert_eq!(report.slk_fields, 39_424);
    assert_eq!(report.non_slk_fields, 0);
}

/// 级联有效性：补丁版 AbilityData 比基础版 war3.mpq 的行多（后开覆盖）
#[test]
fn cascade_patch_overrides_base_archive() {
    if !fixtures_present() {
        eprintln!("跳过：testdata 语料缺席（本机安装/DotA 图）");
        return;
    }
    let mut g = GameData::open(&game_dir()).unwrap();
    let cascade_rows = g.slk_row_count("AbilityData").unwrap();

    let war3 = Archive::open(game_dir().join("war3.mpq")).unwrap();
    let base_slk = Slk::parse(&war3.read_file(r"Units\AbilityData.slk").unwrap()).unwrap();
    let base_rows = base_slk.by_key().len();

    assert!(
        cascade_rows > base_rows,
        "级联（{cascade_rows} 行）应多于单开 war3.mpq（{base_rows} 行）"
    );
}

/// 可破坏物（w3b）与装饰物（w3d）：修改的父本全部在各自底表中
#[test]
fn dota_destructables_and_doodads_resolve() {
    if !fixtures_present() {
        eprintln!("跳过：testdata 语料缺席（本机安装/DotA 图）");
        return;
    }
    let mut g = GameData::open(&game_dir()).unwrap();
    let arc = dota();

    let w3b = ObjectTable::parse(
        &arc.read_file("war3map.w3b").unwrap(),
        ObjKind::Destructables,
    )
    .unwrap();
    assert_eq!((w3b.original.len(), w3b.custom.len()), (2, 8));
    let r = merge_table(&mut g, &w3b).unwrap();
    assert!(r.orphans.is_empty(), "w3b 父本应在 DestructableData");
    // 自定义 B00B 族继承父本（LTlt/DTg3/YTpb/LOcg 等树类）
    assert!(r
        .objects
        .iter()
        .filter(|o| o.is_custom)
        .all(|o| o.base_exists));

    let w3d = ObjectTable::parse(&arc.read_file("war3map.w3d").unwrap(), ObjKind::Doodads).unwrap();
    assert_eq!((w3d.original.len(), w3d.custom.len()), (29, 4));
    let r = merge_table(&mut g, &w3d).unwrap();
    assert!(r.orphans.is_empty(), "w3d 父本应在 Doodads");
    // D00B 源自 ZPsh（doo 里 227 个实例，既往实测），跨文件自洽
    let d00b = r.find(*b"D00B").expect("D00B 应在合并结果中");
    assert_eq!(d00b.parent, *b"ZPsh");

    // 基值抽查：这批对象底表行真实存在，应有字段能解析出基值且类型一致
    let with_base = r
        .objects
        .iter()
        .flat_map(|o| o.fields.iter().map(move |f| (o, f)))
        .find(|(o, f)| o.base_exists && f.base_source == BaseSource::Slk && f.base.is_some())
        .expect("w3d 应有能解析到基值的字段");
    let (_, f) = with_base;
    assert!(matches!(
        (&f.base, &f.value),
        (Some(FieldValue::Int(_)), FieldValue::Int(_))
            | (Some(FieldValue::Unreal(_)), FieldValue::Unreal(_))
            | (Some(FieldValue::Str(_)), FieldValue::Str(_))
    ));
}

/// buff 侧底表与元数据可装载（DotA 无 w3h，仅验证装载链路）
#[test]
fn buff_tables_load() {
    if !fixtures_present() {
        eprintln!("跳过：testdata 语料缺席（本机安装/DotA 图）");
        return;
    }
    let mut g = GameData::open(&game_dir()).unwrap();
    let rows = g.slk_row_count("AbilityBuffData").unwrap();
    assert!(rows > 100, "AbilityBuffData 应有百余行，实际 {rows}");
    let meta = g.meta(ObjKind::Buffs).unwrap();
    assert!(!meta.rows.is_empty());
}
