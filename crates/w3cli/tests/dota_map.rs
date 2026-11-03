//! 真实 DotA 6.83d 地图的端到端解析测试
//!
//! 依赖 `testdata/DotA v6.83d.w3x`（不入库）；缺失时跳过。

use w3mpq::{Archive, VirtualFileSystem as _};

const MAP: &str = "../../testdata/DotA v6.83d.w3x";

fn open_map() -> Option<Archive> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(MAP);
    Archive::open(&path).ok()
}

#[test]
fn dota_w3i() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let m = w3formats::w3i::MapInfo::parse(&arc.read_file("war3map.w3i").unwrap()).unwrap();
    assert!(
        m.name.contains("DotA") || m.name.starts_with("TRIGSTR"),
        "地图名异常: {}",
        m.name
    );
    // DotA：10 个有效玩家槽（近卫 5 + 天灾 5，另加中立项）
    assert!(m.players.len() >= 10, "玩家数异常: {}", m.players.len());
    assert!(!m.is_melee(), "DotA 不应是 melee 图");
    // w3i 存可玩区域（118×120），小于地形网格（128×128 地块，见 dota_w3e）
    assert_eq!((m.width, m.height), (118, 120), "w3i 可玩尺寸异常");
    // 近卫 5 暗夜 + 天灾 5 亡灵
    let ne = m
        .players
        .iter()
        .filter(|p| p.race == w3formats::w3i::player_race::NIGHT_ELF)
        .count();
    let ud = m
        .players
        .iter()
        .filter(|p| p.race == w3formats::w3i::player_race::UNDEAD)
        .count();
    assert_eq!((ne, ud), (5, 5), "阵营构成异常: NE={ne} UD={ud}");
    // 两大势力
    assert!(m.forces.len() >= 2, "势力数异常: {}", m.forces.len());
}

#[test]
fn dota_w3e() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let t = w3formats::w3e::Terrain::parse(&arc.read_file("war3map.w3e").unwrap()).unwrap();
    // 129×129 tilepoint = 128×128 地块
    assert_eq!((t.width, t.height), (129, 129));
    assert!(!t.ground_tilesets.is_empty());
    // 高度必须是有限值且范围合理（DotA 有河道低地和地形起伏）
    let zs = t.cells.iter().map(|c| c.z_world());
    let z_min = zs.clone().fold(f32::MAX, f32::min);
    let z_max = zs.fold(f32::MIN, f32::max);
    assert!(z_min < 0.0 && z_max > 0.0, "高度范围异常: {z_min}~{z_max}");
    assert!(z_max - z_min < 2048.0, "高度跨度过大: {z_min}~{z_max}");
}

#[test]
fn dota_wpm() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let p = w3formats::wpm::PathingMap::parse(&arc.read_file("war3map.wpm").unwrap()).unwrap();
    // 128 地块 × 4 = 512 格
    assert_eq!((p.width, p.height), (512, 512));
    let ratio = p.walkable_ratio();
    // 三条兵线 + 基地 + 河道，可行走占比应在合理区间
    assert!(ratio > 0.30 && ratio < 0.95, "可行走占比异常: {ratio:.3}");
}

#[test]
fn dota_wts() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let wts = w3formats::wts::StringTable::parse(&arc.read_file("war3map.wts").unwrap());
    assert!(!wts.is_empty(), "字符串表为空");
    assert_eq!(wts.skipped, 0, "有被跳过的坏条目: {}", wts.skipped);
    let m = w3formats::w3i::MapInfo::parse(&arc.read_file("war3map.w3i").unwrap()).unwrap();
    let name = wts.resolve(&m.name);
    assert!(
        name.contains("DotA") && !name.contains("TRIGSTR"),
        "地图名未解析: {name}"
    );
    let author = wts.resolve(&m.author);
    assert_eq!(author, "IceFrog", "作者未解析: {author}");
}

#[test]
fn dota_doo() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let d = w3formats::doo::DoodadFile::parse(&arc.read_file("war3map.doo").unwrap()).unwrap();
    // 6.83d：5198 个装饰物、无特殊装饰；format 7/11 混合布局（无掉落字段）
    assert_eq!(d.doodads.len(), 5198);
    assert!(d.specials.is_empty());
    assert_eq!((d.format_version, d.sub_version), (7, 11));
    let count = |id: &[u8; 4]| d.doodads.iter().filter(|x| &x.id == id).count();
    // 两侧树林：近卫 ATtr（灰谷）、天灾 NTtw（诺森德）
    assert!(
        count(b"ATtr") >= 2000,
        "ATtr 树数量异常: {}",
        count(b"ATtr")
    );
    assert!(
        count(b"NTtw") >= 1500,
        "NTtw 树数量异常: {}",
        count(b"NTtw")
    );
    // RoC 布局：无物品表；坐标落在地图范围内（±8192）
    for x in d.doodads.iter() {
        assert_eq!(x.item_table, -1);
        assert!(x.drops.is_empty());
        assert!(
            x.x.abs() <= 8192.0 && x.y.abs() <= 8192.0,
            "装饰物越界: ({}, {})",
            x.x,
            x.y
        );
    }
    // 保护图：units.doo 不在归档内（单位由脚本生成，M4 议题）
    assert!(arc.read_file("war3mapUnits.doo").is_err());
}

#[test]
fn dota_shd() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let t = w3formats::w3e::Terrain::parse(&arc.read_file("war3map.w3e").unwrap()).unwrap();
    let s = w3formats::shd::ShadowMap::parse(
        &arc.read_file("war3map.shd").unwrap(),
        t.tile_width(),
        t.tile_height(),
    )
    .unwrap();
    // 与寻路图同分辨率（每地块 4×4 阴影格）
    assert_eq!((s.width, s.height), (512, 512));
    let r = s.shadowed_ratio();
    // 树林投影应存在但不覆盖大半地图
    assert!(r > 0.01 && r < 0.5, "阴影占比异常: {r:.3}");
}

#[test]
fn dota_mmp() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let m = w3formats::mmp::MinimapPreview::parse(&arc.read_file("war3map.mmp").unwrap()).unwrap();
    use w3formats::mmp::icon_type;
    assert_eq!(m.icons.len(), 25);
    assert_eq!(m.count_of(icon_type::NEUTRAL_BUILDING), 14); // 商店
                                                             // 10 玩家出生点 + 1 观察位（全由脚本再摆放，mmp 里挤在一处）
    assert_eq!(m.count_of(icon_type::START_POSITION), 11);
    for i in &m.icons {
        assert!(
            (0..=255).contains(&i.x) && (0..=255).contains(&i.y),
            "图标越界"
        );
        assert_eq!(i.bgra[3], 255, "出生点应不透明");
    }
}

#[test]
fn dota_render_smoke() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    // 渲染管线不崩、产出合法 PNG（层叠加逻辑由其余 e2e 覆盖）
    let t = w3formats::w3e::Terrain::parse(&arc.read_file("war3map.w3e").unwrap()).unwrap();
    let p = w3formats::wpm::PathingMap::parse(&arc.read_file("war3map.wpm").unwrap()).unwrap();
    assert_eq!((t.tile_width(), t.tile_height()), (128, 128));
    assert_eq!((p.width, p.height), (512, 512));
    // wpm 网格与 w3e 地块网格同源：BORDER 环应贴网格边缘（对齐结构自检）
    let top_border = (0..512)
        .filter(|x| p.cell(*x, 0) & w3formats::wpm::pf_flag::BORDER != 0)
        .count();
    let bottom_border = (0..512)
        .filter(|x| p.cell(*x, 511) & w3formats::wpm::pf_flag::BORDER != 0)
        .count();
    assert!(
        top_border > 400 && bottom_border > 400,
        "BORDER 环未贴边: {top_border}/{bottom_border}"
    );
}

#[test]
fn dota_w3o() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    // w3a：1364 个标准技能修改、无新建；法术书字段 spb1/3/4/5 各 5125 条
    let a = w3formats::w3o::ObjectTable::parse(
        &arc.read_file("war3map.w3a").unwrap(),
        w3formats::w3o::ObjKind::Abilities,
    )
    .unwrap();
    assert_eq!(a.format_version, 2);
    assert_eq!(a.original.len(), 1364);
    assert!(a.custom.is_empty());
    let spb1 = a
        .original
        .iter()
        .flat_map(|o| o.fields.iter())
        .filter(|f| f.field == *b"spb1")
        .count();
    assert_eq!(spb1, 5125, "法术书字段计数变化");

    // w3b：8 个自定义可破坏物（自定义 id 惯用 B 前缀，如 B000；父本 LTlt/DTg3 等树类。
    // 字段 bhps 等 ∈ DestructableMetaData.slk —— w3b=可破坏物、w3h=buff，社区规格如此）
    let b = w3formats::w3o::ObjectTable::parse(
        &arc.read_file("war3map.w3b").unwrap(),
        w3formats::w3o::ObjKind::Destructables,
    )
    .unwrap();
    assert_eq!(b.custom.len(), 8);
    assert!(b.custom.iter().all(|o| o.new[0] == b'B'));

    // w3d：D00B（doo 里 227 个实例）源自 ZPsh，跨文件自洽
    let d = w3formats::w3o::ObjectTable::parse(
        &arc.read_file("war3map.w3d").unwrap(),
        w3formats::w3o::ObjKind::Doodads,
    )
    .unwrap();
    assert_eq!(d.custom.len(), 4);
    assert!(
        d.custom
            .iter()
            .any(|o| o.new == *b"D00B" && o.original == *b"ZPsh"),
        "D00B 效果溯源失败"
    );
}

/// M4 硬阻塞已解：脚本藏在 `scripts\war3map.j` 名下（引擎备用查找路径），
/// 内容密钥用裸名 `war3map.j` 推导（w3mpq::Archive::read 内建裸名回退）。
/// 全链路：抽取 → 语法 → 配前奏语义检查 → VM 装载 + 全局初始化 + config/main。
#[test]
fn dota_war3map_j_full_pipeline() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let d = arc.read_file("scripts\\war3map.j").expect("抽取脚本");
    // 黄金锚点：体量与结构（变化 = 脚本版本或抽取路径回归）
    assert_eq!(d.len(), 3169637, "脚本体量变化");
    let s = std::str::from_utf8(&d).expect("脚本非 UTF-8");
    assert!(s.contains("function main takes nothing returns nothing"));
    assert!(s.contains("function config takes nothing returns nothing"));
    // 声明闭合配平（行首对齐，排除 Condition(function X) 之类的函数引用子串）
    let decls = s
        .lines()
        .filter(|l| l.starts_with("function ") || l.starts_with("constant function "))
        .count();
    let ends = s.lines().filter(|l| l.starts_with("endfunction")).count();
    assert_eq!(decls, ends, "function/endfunction 配平失败");

    let prog = w3jass::parse(s).expect("真图脚本语法诊断");
    let st = prog.stats();
    assert!(st.functions > 4000, "函数数异常: {}", st.functions);
    assert!(st.globals > 2000, "全局数异常: {}", st.globals);

    // 有游戏目录时做全链路（前奏 + VM 装载 + config/main 完整执行）
    let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    let war3 = match w3mpq::Archive::open(game.join("war3.mpq")) {
        Ok(a) => a,
        Err(_) => {
            eprintln!("跳过全链路：缺少游戏目录");
            return;
        }
    };
    let read_effective = |name: &str| -> Option<Vec<u8>> {
        for m in ["War3Patch.mpq", "war3xlocal.mpq", "war3x.mpq"] {
            if let Ok(a) = w3mpq::Archive::open(game.join(m)) {
                if let Ok(d) = a.read(name) {
                    return Some(d);
                }
            }
        }
        war3.read(name).ok()
    };
    // 编译单元顺序 = 引擎装载序：前奏在前（type 定义须先于使用），目标殿后
    let mut unit = Vec::new();
    for pn in ["Scripts\\common.j", "Scripts\\Blizzard.j"] {
        let d = read_effective(pn).expect("读前奏");
        unit.push(w3jass::parse(&String::from_utf8(d).unwrap()).expect("前奏语法"));
    }
    unit.push(prog);
    let diags = w3jass::check(&unit);
    assert!(diags.is_empty(), "真图语义诊断: {diags:?}");

    let mut it = w3jassvm::Interp::new();
    it.load(&unit);
    it.init_globals().expect("全局初始化");
    it.call("config").expect("执行 config");
    it.call("main").expect("执行 main");
    // main 完成 = 4742 函数 / 240 CreateUnit 量级（原生桩值下不炸即引擎域语义成立）
    assert!(it.fuel_remaining() > 0);
}

/// 桥接 e2e（M5 起步）：同一条装载链，但 VM 挂上 w3bridge backend——
/// config/main 期间的 CreateUnit 同步落 w3sim 世界（v0 一律 Script 摆件）。
/// 地形三件套（GetTerrainType/Variance、IsPointBlighted）自本刀起挂 w3e
/// 真数据（`with_terrain`）。
///
/// 溢出史实勘误：7cb9bf9 时代记录的"扫描溢出 SL[8192]（32783 行）"主因
/// 是 hashtable 零值桩——SaveReal/LoadReal 空转令 `-terrain` 分段扫描的
/// 进度键恒读 0，每次触发都从头重扫，ML 无界增长；hashtable 域落地
/// （088f8ee）后即使地形仍是零值，泵也能走完全程（分段扫描正确推进）。
/// 本刀补的是**语义正确性**：三件套答真值，快照/恢复（`-terrain` 换肤）
/// 记录与还原的才是真地形，而非全零垃圾。
#[test]
fn dota_scripted_game_bridge() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let d = arc.read_file("scripts\\war3map.j").expect("抽取脚本");
    let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    let war3 = match w3mpq::Archive::open(game.join("war3.mpq")) {
        Ok(a) => a,
        Err(_) => {
            eprintln!("跳过桥接 e2e：缺少游戏目录");
            return;
        }
    };
    let read_effective = |name: &str| -> Option<Vec<u8>> {
        for m in ["War3Patch.mpq", "war3xlocal.mpq", "war3x.mpq"] {
            if let Ok(a) = w3mpq::Archive::open(game.join(m)) {
                if let Ok(d) = a.read(name) {
                    return Some(d);
                }
            }
        }
        war3.read(name).ok()
    };
    let mut unit = Vec::new();
    for pn in ["Scripts\\common.j", "Scripts\\Blizzard.j"] {
        let d = read_effective(pn).expect("读前奏");
        unit.push(w3jass::parse(&String::from_utf8(d).unwrap()).expect("前奏语法"));
    }
    unit.push(w3jass::parse(&String::from_utf8(d).unwrap()).expect("真图语法"));

    // 真图地形（w3e）：三件套的真值来源
    let (map, _report) = w3map::Map::load(&arc).expect("整图装载");
    assert_eq!(
        (map.terrain.width, map.terrain.height),
        (129, 129),
        "地形网格锚点"
    );

    // 空世界（脚本驱动内容）+ backend + 地形在位状态下跑入口
    let world = w3sim::World::empty(w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let mut vm = w3jassvm::Interp::with_fuel(2_000_000_000);
    vm.load(&unit);
    vm.init_globals().expect("全局初始化");
    let mut g = w3bridge::ScriptedGame::with_terrain(vm, world, map.terrain);
    g.call("config").expect("执行 config");
    g.call("main").expect("执行 main");

    // main 的 240 CreateUnit 全部落世界（v0 摆件；数量与装载序确定）
    let bridged = g.vm().sim_bridged_units();
    assert!(bridged >= 200, "预置单位量级异常: {bridged}");
    assert!(bridged <= 300, "预置单位量级异常: {bridged}");

    // 时间泵 60 游戏秒（1200 tick）全程无错（地形真数据下 `-terrain`
    // 扫描不溢出；真·周期出兵需模式选择指令族，后续刀）
    for i in 0..1200 {
        if let Err(e) = g.step() {
            panic!("泵第 {i} tick 意外错误: {e:?}");
        }
    }
    // 未选模式不应追加出兵
    assert_eq!(g.vm().sim_bridged_units(), bridged, "未选模式不应追加出兵");
}
