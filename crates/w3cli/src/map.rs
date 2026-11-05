//! `w3cli map` —— 地图段结构化 dump（整图装载清单与各段统计）。
//! 俯视图渲染在 [`crate::map_render`]（它是"出图"不是"dump"）。

use std::path::Path;
use w3mpq::{Archive, VirtualFileSystem as _};

/// 4CC id → 可显示字符串（多处 dump 共用）
pub(crate) fn cc(id: &[u8; 4]) -> String {
    String::from_utf8_lossy(id).into_owned()
}

/// map load：整图装载（w3map 聚合）+ 逐段清单
pub(crate) fn load(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    use w3map::SegmentState;
    let arc = Archive::open(path)?;
    let (map, report) = w3map::Map::load(&arc)?;

    let b = map.bounds();
    println!(
        "地图       : {}（作者：{}）",
        map.display_name(),
        map.display_author()
    );
    println!(
        "玩家/势力  : {} / {}",
        map.info.players.len(),
        map.info.forces.len()
    );
    println!(
        "地形       : {}×{} 地块，世界 [{:.0},{:.0}]~[{:.0},{:.0}]",
        map.terrain.tile_width(),
        map.terrain.tile_height(),
        b.left,
        b.bottom,
        b.right,
        b.top
    );
    if let Some(p) = &map.pathing {
        println!(
            "寻路       : {}×{} 格（可行走 {:.1}%）",
            p.width,
            p.height,
            p.walkable_ratio() * 100.0
        );
    }
    if let Some(d) = &map.doodads {
        println!("装饰物     : {} 个", d.doodads.len());
    }
    if let Some(u) = &map.units {
        println!("预置单位   : {} 个", u.units.len());
    }
    if let Some(m) = &map.minimap {
        println!("小地图     : {} 图标", m.icons.len());
    }
    if let Some(r) = &map.regions {
        println!("区域       : {} 个", r.regions.len());
    }
    let tables = [
        ("w3u", &map.objects.units),
        ("w3t", &map.objects.items),
        ("w3b", &map.objects.destructibles),
        ("w3d", &map.objects.doodads),
        ("w3a", &map.objects.abilities),
        ("w3h", &map.objects.buffs),
        ("w3q", &map.objects.upgrades),
    ];
    let present: Vec<String> = tables
        .iter()
        .filter_map(|(n, t)| {
            t.as_ref()
                .map(|t| format!("{n}({}+{})", t.original.len(), t.custom.len()))
        })
        .collect();
    if !present.is_empty() {
        println!("修改表     : {}（标准+自定义）", present.join(" "));
    }
    if !map.strings.is_empty() {
        println!("字符串表   : {} 条", map.strings.len());
    }

    println!();
    println!(
        "段清单     : {} 装载 / {} 缺席 / {} 损坏（共 {}）",
        report.loaded_count(),
        report.absent().len(),
        report.failures().len(),
        report.segments.len()
    );
    for (name, state) in &report.segments {
        match state {
            SegmentState::Loaded => println!("  ✓ {name}"),
            SegmentState::Absent => println!("  — {name}（缺席）"),
            SegmentState::Failed(why) => println!("  ✗ {name}：{why}"),
        }
    }
    Ok(())
}

pub(crate) fn info(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let wts = match arc.read_file("war3map.wts") {
        Ok(data) => w3formats::wts::StringTable::parse(&data),
        Err(_) => w3formats::wts::StringTable::default(),
    };
    let m = w3formats::w3i::MapInfo::parse(&arc.read_file("war3map.w3i")?)?;
    let name = wts.resolve(&m.name);
    println!("地图名     : {name}");
    println!("作者       : {}", wts.resolve(&m.author));
    println!("推荐玩家   : {}", wts.resolve(&m.recommended_players));
    if !wts.is_empty() {
        println!("字符串表   : {} 条", wts.len());
    }
    println!("格式版本   : {}", m.format_version);
    println!("可玩尺寸   : {}×{} 地块", m.width, m.height);
    println!("主地块     : {}", m.main_ground as char);
    println!(
        "脚本类型   : {}",
        match m.script_type {
            Some(0) => "JASS",
            Some(1) => "Lua",
            _ => "-",
        }
    );
    println!("相机边界   : {:?}", m.camera_bounds);
    println!(
        "规则标志   : melee={} custom_force={} custom_tech={} custom_ability={}",
        m.is_melee(),
        m.flags & w3formats::w3i::w3i_flag::CUSTOM_FORCE != 0,
        m.flags & w3formats::w3i::w3i_flag::CUSTOM_TECHTREE != 0,
        m.flags & w3formats::w3i::w3i_flag::CUSTOM_ABILITY != 0,
    );
    println!(
        "装载屏     : {}{}",
        match m.loading_screen_id {
            -1 => "自定义".to_string(),
            n => format!("预置 #{n}"),
        },
        if m.loading_screen_id == -1 && m.loading_screen_path.is_empty() {
            "（路径为空）"
        } else {
            ""
        }
    );
    if m.loading_screen_id == -1 {
        println!("  模型路径 : {}", m.loading_screen_path);
    }
    println!("  标题     : {}", wts.resolve(&m.loading_screen_title));
    println!("  副标题   : {}", wts.resolve(&m.loading_screen_subtitle));
    println!(
        "  文本     : {}",
        summarize(&wts.resolve(&m.loading_screen_text))
    );
    println!("玩家 ({}):", m.players.len());
    for p in &m.players {
        println!(
            "  #{:<2} {:<8} {:<10} 出生=({}, {}) 名=\"{}\"",
            p.id,
            match p.kind {
                w3formats::w3i::player_type::HUMAN => "人",
                w3formats::w3i::player_type::COMPUTER => "电脑",
                w3formats::w3i::player_type::NEUTRAL => "中立",
                _ => "?",
            },
            match p.race {
                w3formats::w3i::player_race::HUMAN => "人族",
                w3formats::w3i::player_race::ORC => "兽族",
                w3formats::w3i::player_race::UNDEAD => "亡灵",
                w3formats::w3i::player_race::NIGHT_ELF => "暗夜",
                _ => "任意",
            },
            p.start_x,
            p.start_y,
            p.name
        );
    }
    println!("势力 ({}):", m.forces.len());
    for f in &m.forces {
        println!(
            "  \"{}\" 玩家掩码={:#06x} 同盟={}",
            wts.resolve(&f.name),
            f.players_bitmask,
            f.flags & w3formats::w3i::force_flag::ALLY != 0
        );
    }
    println!(
        "自定义表  : 升级 {} 科技 {} 随机单位组 {} 随机物品组 {}",
        m.upgrades.len(),
        m.techs.len(),
        m.random_groups.len(),
        m.random_items.len()
    );
    Ok(())
}

/// 装载屏文本常为整段 changelog，dump 面只展示首行截断。
fn summarize(s: &str) -> String {
    let first = s.lines().next().unwrap_or("");
    let mut out: String = first.chars().take(60).collect();
    if first.chars().count() > 60 || s.lines().count() > 1 {
        out.push('…');
    }
    out
}

pub(crate) fn terrain(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let t = w3formats::w3e::Terrain::parse(&arc.read_file("war3map.w3e")?)?;
    println!("格式版本   : {}", t.format_version);
    println!(
        "地块网格   : {}×{} 地块（tilepoint {}×{}）",
        t.tile_width(),
        t.tile_height(),
        t.width,
        t.height
    );
    println!("基础地块   : '{}'", t.base_tileset as char);
    println!(
        "地块表     : 自定义={} 地面 {} 个 {:?} / 悬崖 {} 个",
        t.custom_tileset,
        t.ground_tilesets.len(),
        t.ground_tilesets
            .iter()
            .map(|s| String::from_utf8_lossy(s))
            .collect::<Vec<_>>(),
        t.cliff_tilesets.len()
    );
    println!(
        "世界偏移   : left={} bottom={}",
        t.offset_left, t.offset_bottom
    );
    let mut z_min = f32::MAX;
    let mut z_max = f32::MIN;
    let (mut water, mut ramp, mut blight, mut boundary) = (0usize, 0usize, 0usize, 0usize);
    for c in &t.cells {
        z_min = z_min.min(c.z_world());
        z_max = z_max.max(c.z_world());
        water += c.is_water() as usize;
        ramp += c.is_ramp() as usize;
        blight += c.is_blight() as usize;
        boundary += c.is_boundary() as usize;
    }
    println!("高度范围   : {:.1} ~ {:.1}", z_min, z_max);
    println!(
        "标志统计   : 水={} 坡道={} 荒芜={} 边界={} / 共 {}",
        water,
        ramp,
        blight,
        boundary,
        t.cells.len()
    );
    Ok(())
}

pub(crate) fn pathing(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let p = w3formats::wpm::PathingMap::parse(&arc.read_file("war3map.wpm")?)?;
    let count = |f: u8| p.cells.iter().filter(|c| *c & f != 0).count();
    println!(
        "寻路网格   : {}×{}（每格 {} 单位）",
        p.width,
        p.height,
        w3formats::wpm::CELL_SIZE
    );
    println!("对应地块   : {}×{}", p.width / 4, p.height / 4);
    println!("可行走占比 : {:.1}%", p.walkable_ratio() * 100.0);
    println!(
        "标志统计   : 禁走={} 禁飞={} 禁建={} 荒芜={} 禁泳={} 边界={}",
        count(w3formats::wpm::pf_flag::CANT_WALK),
        count(w3formats::wpm::pf_flag::CANT_FLY),
        count(w3formats::wpm::pf_flag::CANT_BUILD),
        count(w3formats::wpm::pf_flag::BLIGHT),
        count(w3formats::wpm::pf_flag::CANT_SWIM),
        count(w3formats::wpm::pf_flag::BORDER),
    );
    Ok(())
}

pub(crate) fn objects(path: &Path, top: usize) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let doo = w3formats::doo::DoodadFile::parse(&arc.read_file("war3map.doo")?)?;
    println!(
        "== war3map.doo（装饰物 {} 个，特殊 {} 个）==",
        doo.doodads.len(),
        doo.specials.len()
    );
    let mut by_id: std::collections::BTreeMap<[u8; 4], usize> = Default::default();
    for d in &doo.doodads {
        *by_id.entry(d.id).or_default() += 1;
    }
    let mut rows: Vec<_> = by_id.into_iter().collect();
    rows.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    for (id, n) in rows.iter().take(top) {
        println!("  {:>6} × {n}", cc(id));
    }

    match arc.read_file("war3mapUnits.doo") {
        Ok(data) => {
            let units = w3formats::doo::UnitFile::parse(&data)?;
            println!("\n== war3mapUnits.doo（单位 {} 个）==", units.units.len());
            let mut by_owner: std::collections::BTreeMap<i32, usize> = Default::default();
            let mut by_id: std::collections::BTreeMap<[u8; 4], usize> = Default::default();
            let mut sloc = 0usize;
            for u in &units.units {
                *by_owner.entry(u.owner).or_default() += 1;
                if &u.id == b"sloc" {
                    sloc += 1;
                } else {
                    *by_id.entry(u.id).or_default() += 1;
                }
            }
            println!("出生点 sloc × {sloc}");
            println!("按所有者: {:?}", by_owner);
            println!("数量 Top {top}:");
            let mut rows: Vec<_> = by_id.into_iter().collect();
            rows.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            for (id, n) in rows.iter().take(top) {
                println!("  {} × {n}", cc(id));
            }
        }
        Err(_) => println!("\n== war3mapUnits.doo 不存在（保护图改名或单位全由脚本生成）=="),
    }
    Ok(())
}

pub(crate) fn shadow(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let t = w3formats::w3e::Terrain::parse(&arc.read_file("war3map.w3e")?)?;
    let s = w3formats::shd::ShadowMap::parse(
        &arc.read_file("war3map.shd")?,
        t.tile_width(),
        t.tile_height(),
    )?;
    println!(
        "阴影网格   : {}×{}（每地块 {}×{} 格）",
        s.width,
        s.height,
        w3formats::shd::SHADOWS_PER_TILE,
        w3formats::shd::SHADOWS_PER_TILE
    );
    println!("有阴影占比 : {:.1}%", s.shadowed_ratio() * 100.0);
    Ok(())
}

pub(crate) fn minimap(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let m = w3formats::mmp::MinimapPreview::parse(&arc.read_file("war3map.mmp")?)?;
    use w3formats::mmp::icon_type;
    println!("图标总数   : {}", m.icons.len());
    println!(
        "  金矿={} 中立建筑={} 出生点={} 营地={}",
        m.count_of(icon_type::GOLD_MINE),
        m.count_of(icon_type::NEUTRAL_BUILDING),
        m.count_of(icon_type::START_POSITION),
        m.count_of(icon_type::CAMP) + m.count_of(icon_type::CAMP2),
    );
    for i in &m.icons {
        if i.ty == icon_type::START_POSITION {
            println!(
                "  出生点 ({:3},{:3}) RGBA=({:3},{:3},{:3},{:3})",
                i.x, i.y, i.bgra[2], i.bgra[1], i.bgra[0], i.bgra[3]
            );
        }
    }
    Ok(())
}

pub(crate) fn objdata(
    path: &Path,
    file: &str,
    top: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let kind = w3formats::w3o::ObjKind::from_file_name(file)
        .ok_or_else(|| format!("无法识别修改表类型：{file}（须为 w3u/w3t/w3b/w3d/w3a/w3h/w3q）"))?;
    let t = w3formats::w3o::ObjectTable::parse(&arc.read_file(file)?, kind)?;
    println!("== {file}（{:?}，版本 {}）==", t.kind, t.format_version);
    println!(
        "标准对象修改 {} 个，自定义对象 {} 个",
        t.original.len(),
        t.custom.len()
    );
    // 字段总数与最常被改的字段
    use std::collections::BTreeMap;
    let mut by_field: BTreeMap<[u8; 4], usize> = BTreeMap::new();
    let mut total = 0usize;
    for o in t.original.iter().chain(t.custom.iter()) {
        total += o.fields.len();
        for f in &o.fields {
            *by_field.entry(f.field).or_default() += 1;
        }
    }
    println!("修改字段总计 {total} 条");
    let mut rows: Vec<_> = by_field.into_iter().collect();
    rows.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    if !rows.is_empty() {
        println!("最常改字段 Top {top}:");
        for (f, n) in rows.iter().take(top) {
            println!("  {} × {n}", cc(f));
        }
    }
    // 自定义对象样例（父本 → 新 ID）
    for o in t.custom.iter().take(top) {
        println!(
            "  {} -> {}（{} 个字段）",
            cc(&o.original),
            cc(&o.new),
            o.fields.len()
        );
    }
    Ok(())
}
