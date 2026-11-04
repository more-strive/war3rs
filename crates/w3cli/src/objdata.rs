//! `w3cli objdata` —— 对象数据合并：游戏 SLK 底表 × 地图修改表。

use std::path::Path;
use w3mpq::{Archive, VirtualFileSystem as _};

pub(crate) fn run(
    game: &Path,
    map: &Path,
    kind: &str,
    ids: &[String],
    top: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    use w3formats::w3o::{FieldValue, ObjKind};
    use w3objdata::{id4, merge_table, BaseSource, GameData};

    let (kind, file) = match kind {
        "ability" => (ObjKind::Abilities, "war3map.w3a"),
        "unit" => (ObjKind::Units, "war3map.w3u"),
        "item" => (ObjKind::Items, "war3map.w3t"),
        "destructable" => (ObjKind::Destructables, "war3map.w3b"),
        "doodad" => (ObjKind::Doodads, "war3map.w3d"),
        "buff" => (ObjKind::Buffs, "war3map.w3h"),
        "upgrade" => (ObjKind::Upgrades, "war3map.w3q"),
        other => {
            return Err(format!(
                "未知类别 {other:?}（ability/unit/item/destructable/doodad/buff/upgrade）"
            )
            .into())
        }
    };

    let mut g = GameData::open(game)?;
    let arc = Archive::open(map)?;
    let table = w3formats::w3o::ObjectTable::parse(&arc.read_file(file)?, kind)?;
    // SLK 优化保护图：图内 Units\*.slk 影子覆盖（DotA 类图无 w3u 时，
    // 底表即图内表）；普通图不含这些路径 = 纯透传零影响
    g.overlay_map(arc);
    print!("级联     : {}", g.archive_names().join(" → "));

    let report = merge_table(&mut g, &table)?;
    let n_std = report.objects.iter().filter(|o| !o.is_custom).count();
    let n_custom = report.objects.len() - n_std;
    println!();
    println!("修改对象 : {n_std} 标准 + {n_custom} 自定义（{file}）");
    println!(
        "字段     : {} 条 = SLK {} + Profile {} + 未知 {}",
        report.total_fields(),
        report.slk_fields,
        report.non_slk_fields,
        report.unknown_fields.len()
    );
    println!(
        "孤儿     : {}（底表无行；DotA 平铺技能是常态，见 w3objdata 测试注）",
        report.orphans.len()
    );

    let fmt_v = |v: &FieldValue| match v {
        FieldValue::Int(i) => i.to_string(),
        FieldValue::Real(f) | FieldValue::Unreal(f) => format!("{f}"),
        FieldValue::Str(s) => format!("{s:?}"),
    };

    // 指定 id：逐字段全量打印
    for want in ids {
        let bytes: [u8; 4] = want.as_bytes().try_into().map_err(|_| "id 须 4 字符")?;
        let Some(o) = report.find(bytes) else {
            println!("（{want} 不在修改表中）");
            continue;
        };
        println!(
            "{}{}：{} 字段，底表{}",
            id4(o.id),
            if o.is_custom {
                format!("（父本 {}）", id4(o.parent))
            } else {
                String::new()
            },
            o.fields.len(),
            if o.base_exists { "有行" } else { "无行" }
        );
        for f in &o.fields {
            let base = f
                .base
                .as_ref()
                .map(fmt_v)
                .unwrap_or_else(|| match f.base_source {
                    BaseSource::Slk => "—".into(),
                    _ => "（非 SLK）".into(),
                });
            let lv = if f.level > 0 {
                format!("L{}", f.level)
            } else {
                String::new()
            };
            println!("  {}{lv}: {base} → {}", id4(f.field), fmt_v(&f.value));
        }
    }

    // 样例：前 top 个有基值差异的对象
    if ids.is_empty() {
        let mut shown = 0;
        for o in &report.objects {
            if shown >= top {
                break;
            }
            let diffs: Vec<_> = o
                .fields
                .iter()
                .filter(|f| {
                    f.base
                        .as_ref()
                        .map(|b| fmt_v(b) != fmt_v(&f.value))
                        .unwrap_or(false)
                })
                .collect();
            if diffs.is_empty() {
                continue;
            }
            shown += 1;
            println!(
                "  {}：{} 字段，改值 {} 条（底表{}）",
                id4(o.id),
                o.fields.len(),
                diffs.len(),
                if o.base_exists { "有行" } else { "无行" }
            );
            for f in diffs.iter().take(3) {
                let lv = if f.level > 0 {
                    format!("L{}", f.level)
                } else {
                    String::new()
                };
                println!(
                    "    {}{lv}: {} → {}",
                    id4(f.field),
                    fmt_v(f.base.as_ref().unwrap()),
                    fmt_v(&f.value)
                );
            }
        }
    }
    Ok(())
}
