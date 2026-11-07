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

/// 装载屏（w3i 五字段首次消费，173 刀）：五字段实值 + 四象限装载屏模型
/// 全链路（MDX → geoset 顶点矩形 → TGA 解码）。TRIGSTR/文本渲染语义见
/// w3render::loading 与 w3cli::render::loading_screen。
#[test]
fn dota_loading_screen() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let m = w3formats::w3i::MapInfo::parse(&arc.read_file("war3map.w3i").unwrap()).unwrap();
    // 五字段实值锚（2026-11 实证；字段错位即红——v18 RoC 装载屏锚同款作用）
    assert_eq!(m.loading_screen_id, -1, "应为自定义装载屏");
    assert_eq!(m.loading_screen_path, "LoadingScreen.mdx");
    assert!(m.loading_screen_title.is_empty(), "DotA 不用标题");
    assert!(m.loading_screen_subtitle.is_empty(), "DotA 不用副标题");
    assert!(m.loading_screen_text.is_empty(), "DotA 不用装载文本");

    // 四象限模型：4 个 geoset 全屏 quad，各挂一张 TGA（type2 未压缩）
    let mdx = w3assets::mdx::Mdx::parse(&arc.read_file("LoadingScreen.mdx").unwrap()).unwrap();
    assert_eq!(mdx.geosets.len(), 4, "四象限 geoset 数");
    // 画布域实值锚：装载屏顶点不在 [0,1]²——4:3 域 x[0,0.8]×y[0,0.6]
    // （提取链按全局域归一到屏幕，见 w3cli::render::loading_images）
    let (mut gx0, mut gy0, mut gx1, mut gy1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for g in &mdx.geosets {
        for v in &g.vertices {
            gx0 = gx0.min(v[0]);
            gy0 = gy0.min(v[1]);
            gx1 = gx1.max(v[0]);
            gy1 = gy1.max(v[1]);
        }
    }
    assert!(
        (gx0 - 0.0).abs() < 1e-3 && (gx1 - 0.8).abs() < 1e-2,
        "x 域 [{gx0},{gx1}]"
    );
    assert!(
        (gy0 - 0.0).abs() < 1e-3 && (gy1 - 0.6).abs() < 1e-2,
        "y 域 [{gy0},{gy1}]"
    );
    let nx = |x: f32| (x - gx0) / (gx1 - gx0);
    let ny = |y: f32| (y - gy0) / (gy1 - gy0);
    let mut covered = 0.0f32;
    for g in &mdx.geosets {
        let mat = mdx
            .materials
            .get(g.material_id as usize)
            .expect("材质在表内");
        let layer = mat.layers.first().expect("装载屏单层材质");
        let tex = mdx
            .textures
            .get(layer.texture_id as usize)
            .expect("贴图在表内");
        assert!(
            !tex.is_replaceable() && !tex.path.is_empty(),
            "装载屏贴图走路径"
        );
        let raw = arc.read_file(&tex.path.replace('/', "\\")).unwrap();
        let img =
            w3formats::tga::parse(&raw).unwrap_or_else(|e| panic!("{} 解码失败: {e}", tex.path));
        assert_eq!(img.rgba.len(), img.width as usize * img.height as usize * 4);
        // 上半象限 512×512、下半 512×256（装载屏构图上厚下薄）
        assert_eq!(img.width, 512);
        assert!(
            img.height == 512 || img.height == 256,
            "{} 高度异常",
            tex.path
        );
        // 顶点范围 → 归一化屏幕矩形；贴图名与象限位置必须对应
        // （贴错象限 = 画面拼图错位，比面积断言更强的语义锚）
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for v in &g.vertices {
            x0 = x0.min(v[0]);
            y0 = y0.min(v[1]);
            x1 = x1.max(v[0]);
            y1 = y1.max(v[1]);
        }
        let (x0, y0, x1, y1) = (nx(x0), ny(y0), nx(x1), ny(y1));
        let top = y1 > 0.5;
        let left = x0 < 0.5;
        let expect = match (top, left) {
            (true, true) => "TL",
            (true, false) => "TR",
            (false, true) => "BL",
            (false, false) => "BR",
        };
        assert!(
            tex.path.contains(expect),
            "{} 贴在 {} 象限（rect [{x0:.2},{y0:.2}..{x1:.2},{y1:.2}]）",
            tex.path,
            expect
        );
        covered += (x1 - x0) * (y1 - y0);
    }
    assert!(
        (covered - 1.0).abs() < 0.05,
        "四象限应无交叠铺满全屏，实测覆盖 {covered}"
    );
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
    // 黄金锚点：体量与结构（变化 = 脚本版本或抽取路径回归）。
    // 2026-11-04 双副本回摆史：本机 testdata 的地图副本在两副之间反复
    // 换（3169637 B = ARCHITECTURE M4 记档原始体量 ↔ 3026043 B =
    // 89459b1 期间副本），96 刀起至少各回摆一次。testdata 整目录
    // gitignore、副本属磁盘事实——**锚改双值集合**：两副皆实证可跑通
    // 全套（下游结构/函数配平断言两副都过），第三种体量 = 真回归照红
    assert!(
        matches!(d.len(), 3026043 | 3169637),
        "脚本体量 {:?} 不在两副已知副本之列",
        d.len()
    );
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
    let Some(mut g) = load_bridged_game() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    g.call("config").expect("执行 config");
    g.call("main").expect("执行 main");

    // main 的 240 CreateUnit 全部曾落世界；脚本 RemoveUnit/KillUnit 的
    // 清理单位（~108，3.5 起真实出桥）后余预置量级（数量与装载序确定）
    let bridged = g.vm().sim_bridged_units();
    assert!(bridged >= 100, "预置单位量级异常: {bridged}");
    assert!(bridged <= 200, "预置单位量级异常: {bridged}");

    // 时间泵 60 游戏秒（1200 tick）全程无错（地形真数据下 `-terrain`
    // 扫描不溢出；真·周期出兵需模式选择指令族，后续刀）
    for i in 0..1200 {
        if let Err(e) = g.step() {
            panic!("泵第 {i} tick 意外错误: {e:?}");
        }
    }
    // 未选模式不应发生**批量**出兵。115 刀（uabi 出生入册）语义变化：
    // GetUnitAbilityLevel 对出生自带技能答真值（引擎同构）后，脚本的
    // 模式门/刷新逻辑对真册的查询走真分支——泵内有限追加 dummy 单位
    // （实测 +24，真引擎同构行为）；周期出兵（模式选择后的大批量）
    // 仍不应发生。护栏上限 100 = 批量级与刷新级的分界
    let after = g.vm().sim_bridged_units();
    assert!(
        after - bridged < 100,
        "未选模式不应批量出兵（预置 {bridged} → {after}）"
    );
}

/// 缺地图/游戏目录 → None（调用方跳过）。泄漏式装载（测试专用）——
/// 'static 借住后 ScriptedGame 可自由返回
fn load_bridged_game() -> Option<w3bridge::ScriptedGame<'static>> {
    load_bridged_game_inner(false, false)
}

/// 学技真径门面（第二百零六刀）：加挂能力目录（learn_caps/施法/暴击
/// 画像装配——serve 生产链同款）。既有测试维持无 abilities 门面
/// （观测常数钉在旧装配上，重钉归机器对齐刀）
fn load_bridged_game_with_abilities() -> Option<w3bridge::ScriptedGame<'static>> {
    load_bridged_game_inner(true, false)
}

/// 购物真径门面（真人链第 4 条购买半边）：生产链同款装配——物品目录
/// （igol 价/属性表）+ S3 dummy↔物品字面量映射 + 能力目录（三围层
/// apply_attribute_bonuses 在目录定稿后，serve 链同序）。既有门面不动
/// （观测常数钉在旧装配上）
fn load_bridged_game_full() -> Option<w3bridge::ScriptedGame<'static>> {
    load_bridged_game_inner(true, true)
}

fn load_bridged_game_inner(
    abilities: bool,
    shopping: bool,
) -> Option<w3bridge::ScriptedGame<'static>> {
    let arc = open_map()?;
    let d = arc.read_file("scripts\\war3map.j").expect("抽取脚本");
    // S3 映射源（d 在前奏 parse 被 move 前留底）
    let script_text = String::from_utf8_lossy(&d).into_owned();
    let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    let war3 = w3mpq::Archive::open(game.join("war3.mpq")).ok()?;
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
    let units: &'static [w3jass::Program] = Box::leak(Box::new(unit));

    // 真图地形（w3e）：三件套的真值来源（锚点随链自检）
    let (map, _report) = w3map::Map::load(&arc).expect("整图装载");
    assert_eq!(
        (map.terrain.width, map.terrain.height),
        (129, 129),
        "地形网格锚点"
    );

    // 空世界（脚本驱动内容）+ backend + 地形在位
    let walk = map.walkable_grid();
    let arena = walk
        .clone()
        .map_or(w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]), |g| {
            w3sim::Arena::from_cells_with_origin(g.width, g.height, g.cells, g.left, g.bottom)
        });
    let world = w3sim::World::empty(arena);
    let mut vm = w3jassvm::Interp::with_fuel(4_000_000_000);
    vm.load(units);
    vm.init_globals().expect("全局初始化");
    let mut game_data = w3objdata::GameData::open(&game).expect("打开对象数据");
    // SLK 优化保护图（DotA 6.83d）：图内 Units\*.slk 影子覆盖——自定义
    // rawcode（e00E/兵线/野怪）的数值真值源；普通图无这些路径 = 零影响
    game_data.overlay_map(arc.clone());
    let data = game_data
        .unit_catalog(map.objects.units.as_ref())
        .expect("装载单位目录");
    let mut g = w3bridge::ScriptedGame::with_unit_data_and_layout(
        vm,
        world,
        Some(map.terrain),
        data,
        w3cli::serve::dota_player_layout(),
    );
    if let Some(w) = walk {
        g = g.with_pathing(w3bridge::PathGrid {
            width: w.width,
            height: w.height,
            cells: w.cells,
            left: w.left,
            bottom: w.bottom,
        });
    }
    // gameplay constants（3.5）：DotA 的 NeedHeroXP 门槛表 + HeroExpRange=0.0
    // （引擎邻近分摊惰性——XP 分发归脚本系统，引擎如实不掺和）
    if let Ok(misc_bytes) = arc.read_file("war3mapMisc.txt") {
        g.apply_misc(&w3objdata::MiscData::parse(&misc_bytes));
    }
    // 规范视点槽（ADR-0009）：DotA 泵槽 1（WO）——GetLocalPlayer 真值令
    // 宿主同步门与 gamecache Sync 链路点火
    g.set_local_player(1);
    w3cli::serve::configure_dota_slots(&mut g);
    let abils = abilities.then(|| {
        game_data
            .ability_catalog(map.objects.abilities.as_ref())
            .expect("装载能力目录")
    });
    if let Some(a) = &abils {
        // 学技真径（205）：learn_caps 目录行 + 世界画像装配（serve 链同款）
        g = g.with_abilities(a);
    }
    if shopping {
        // 购物真径（真人链第 4 条购买半边）：serve 生产链同款——物品
        // 目录（igol 价）+ 三围层（apply_attribute_bonuses 在能力目录
        // 定稿后）+ S3 图脚本 dummy↔物品字面量映射
        let mut items = game_data
            .item_catalog(map.objects.items.as_ref())
            .expect("装载物品目录");
        items.apply_attribute_bonuses(abils.as_ref().expect("购物门面需能力目录"));
        g = g
            .with_item_catalog(&items)
            .with_dummy_item_map(&w3objdata::parse_shop_item_map(&script_text));
    }
    Some(g)
}

/// 模式选择 → 周期出兵 e2e（M4 验收"出兵"半边的闭环）。
///
/// 脚本链（行号见 d:/tmp/dota_war3map.j 抽取本）：main 起 0.01s 计时器
/// XY2（33435）为 WO 注册前缀 "-" 的 chat 触发 PF0；宿主注入 "-ap" →
/// XX2（33432）同步进 W82（32869）解析模式——字符串三件套
/// （StringLength/SubString/StringCase）把 "-ap" 归一化、逐段匹配后
/// 剥净残渣，AP 旗标经 PMI（3966）→ **ExecuteFunc**（33377 起）分派
/// WS2（33444）：即刻 CreateUnitAtLoc×10 英雄选择圈 + BL=150、
/// VU2（32820）TimerStart(OL, BL+1=151s)；IU2（27846）0.25s 轮询
/// TimerGetRemaining(OL)==0 → GameStart：ZG 30s 周期（27878）+ 即时
/// TriggerExecute → SPO（23226）经 Blizzard.j 的 CreateNUnitsAtLoc
/// 循环 CreateUnitAtLoc 出兵。
///
/// WO 解析（3748 RTI：首个 T3I 槽检查通过的玩家）在 GetPlayerSlotState
/// 桩下恒 false → 兜底 WO = **Player(1)**（实证探针：chat 扫 0..=11 唯
/// 命中槽 1）；逐槽注入桩免疫，宿主无须预判注册者。
#[test]
fn dota_mode_selection_creep_waves() {
    let Some(mut g) = load_bridged_game() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    g.call("config").expect("执行 config");
    g.call("main").expect("执行 main");
    let baseline = g.vm().sim_bridged_units();
    // 3.5 死亡同步起：main 期间脚本 RemoveUnit/KillUnit 的清理单位
    // （~108 个摆件/临时位）真实出桥——预置量级 = 240 创建 - 脚本清理
    assert!(
        (100..=200).contains(&baseline),
        "预置单位量级异常: {baseline}"
    );
    // 1 泵即过 0.01s（XY2 → PF0 注册）；2 泵保险。此间无兵
    for i in 0..2 {
        if let Err(e) = g.step() {
            panic!("泵第 {i} tick 意外错误: {e:?}");
        }
    }
    assert_eq!(g.vm().sim_bridged_units(), baseline, "注册段不应出兵");

    // 模式注入（逐槽桩免疫，见模块注释；实证唯一命中槽 1 = WO）
    for slot in 0..=11u8 {
        g.chat(slot, "-ap")
            .unwrap_or_else(|e| panic!("槽 {slot} 注入失败: {e:?}"));
    }
    // 模式解析同步起 WS2：10 个英雄选择圈即刻 CreateUnitAtLoc 落世界
    // （实证 263→273）——AtLoc 桥的真图实证
    let after_mode = g.vm().sim_bridged_units();
    let spawned_at_mode = g.units_spawned_total();
    assert!(
        after_mode > baseline,
        "模式入口应即刻落兵（选择圈）: {baseline} -> {after_mode}"
    );

    // 到 150 游戏秒：151.1s 倒计时未尽（OL 到期边界前 1s）。此间倒计时
    // 并非死寂——65/90/120s 单发计时器家族（RO2/R32/R52）照常造兵，与
    // 真实游戏一致。历史「bridged 273→307」增量实为「造后即删」dummy 的
    // 记账残留（3.5 死亡同步起清理如实清位），出生流量才是活跃的诚实信号；
    // 兵线相关的持久单位以 bridged 计入 GameStart 前基线
    for i in 0..3000 {
        if let Err(e) = g.step() {
            panic!("泵第 {i} tick 意外错误: {e:?}");
        }
    }
    let pre_gamestart = g.vm().sim_bridged_units();
    assert!(
        g.units_spawned_total() > spawned_at_mode,
        "倒计时期间应有中期计时器单位（出生流量不动）"
    );

    // 到 165 游戏秒：倒计时尽 → IU2 r==0 → GameStart → ZG 即时首波
    // （SPO 三路两营出兵，≥12 为一波的保守下限——边界两侧的增量
    // 归属首波，不受中期单位污染）
    for i in 0..300 {
        if let Err(e) = g.step() {
            panic!("泵第 {i} tick 意外错误: {e:?}");
        }
    }
    let wave1 = g.vm().sim_bridged_units();
    assert!(
        wave1 - pre_gamestart >= 12,
        "首波未出: {pre_gamestart} -> {wave1}"
    );

    // 再 35s（到 200s）：181s 第二波已过（ZG 30s 周期）
    for i in 0..700 {
        if let Err(e) = g.step() {
            panic!("泵第 {i} tick 意外错误: {e:?}");
        }
    }
    let wave2 = g.vm().sim_bridged_units();
    assert!(wave2 > wave1, "第二波未出: {wave1} -> {wave2}");

    // 再 30s（到 230s）：兵线验证（2.3b 真图 arena 的验收）——Issue* 指令
    // 落在真实边界内，兵开拔（位移>4 格）并向中线推进接触（交战事件）
    for i in 0..600 {
        if let Err(e) = g.step() {
            panic!("泵第 {i} tick 意外错误: {e:?}");
        }
    }
    let displaced = g.units_displaced_total();
    assert!(displaced > 0, "兵线未开拔：位移>4格单位 {displaced}");
    let combat = g.combat_events_total();
    assert!(combat > 0, "兵线未接触：交战事件 {combat}");
    // 3.5 死亡同步的验收信号：兵线互殴的阵亡真实回灌 VM（victim 翻死 +
    // 死亡触发器点火——DotA 死亡系统自此看得见世界击杀）
    let deaths = g.deaths_synced_total();
    assert!(deaths > 0, "兵线阵亡未同步回 VM: {deaths}");
}

/// M5 DoD 整局串联·bridge 线 v1：12 槽 + `-ap` + **30 分钟游戏时（36000
/// tick）长泵**。三重验收：
/// 1. **里程碑链单调推进**——每 5 分钟段兵线持续出生（spawned 严格增）、
///    首接触后交战累计、死亡同步/位移观测面非零；
/// 2. **长程确定性首证**——两次独立全流程的终位世界哈希逐位相同
///    （`world_hash` 观测缝，本刀落）；
/// 3. **终局可达性实测记档**——泵满 30 分钟读脚本终局态（世界 winner/
///    终局事件），为 DoD 收口刀定范围（英雄 AI 买装/推家不在此线）。
///
/// 墙钟实测（2026-11-04 首跑）：**27.3 min / 双程**（单程 13.6 min，
/// 后期泵速 ~44ms/tick——单位量增长所致）——超出默认套件预算（真语料
/// 3 min 先例），故 #[ignore]：显式跑 `cargo test -p w3cli --test dota_map
/// -- --ignored`；里程碑结论已随本刀记档板面。
#[test]
#[ignore = "DoD 长泵 27min——显式 --ignored 跑"]
fn dota_full_game_pump_v1() {
    fn run_full_game() -> (u64, u64, u64, u64, u64) {
        let Some(mut g) = load_bridged_game() else {
            panic!("长泵须在场语料（{MAP}）");
        };
        g.call("config").expect("config");
        g.call("main").expect("main");
        for i in 0..2 {
            if let Err(e) = g.step() {
                panic!("注册段泵 {i}: {e:?}");
            }
        }
        for slot in 0..=11u8 {
            g.chat(slot, "-ap")
                .unwrap_or_else(|e| panic!("槽 {slot} -ap 注入失败: {e:?}"));
        }
        let mut last_spawned = g.units_spawned_total();
        assert!(last_spawned > 0, "模式入口即刻落兵（选择圈）");
        for phase in 0..6 {
            for i in 0..6000 {
                if let Err(e) = g.step() {
                    panic!("第 {phase} 段泵 {i}: {e:?}");
                }
            }
            let spawned = g.units_spawned_total();
            assert!(
                spawned > last_spawned,
                "第 {phase} 段（{}s）兵线应持续出生: {spawned} <= {last_spawned}",
                (phase + 1) * 300
            );
            last_spawned = spawned;
        }
        (
            g.world_hash(),
            g.units_spawned_total(),
            g.combat_events_total(),
            g.deaths_synced_total(),
            g.units_displaced_total(),
        )
    }
    let a = run_full_game();
    let b = run_full_game();
    assert_eq!(a.0, b.0, "长程确定性：两次全流程终位世界哈希必须逐位相同");
    assert_eq!(a.1, b.1, "出生流量确定性");
    assert_eq!(a.2, b.2, "交战计数确定性");
    assert!(a.2 > 0, "30 分钟应有交战");
    assert!(a.3 > 0, "应有死亡同步");
    assert!(a.4 > 0, "应有位移观测");
}

#[path = "dota_map/cast.rs"]
mod cast;
#[path = "dota_map/endgame.rs"]
mod endgame;
#[path = "dota_map/inrange.rs"]
mod inrange;
#[path = "dota_map/learn.rs"]
mod learn;
#[path = "dota_map/realpush.rs"]
mod realpush;
#[path = "dota_map/shopping.rs"]
mod shopping;
#[path = "dota_map/soak.rs"]
mod soak;
#[path = "dota_map/tenhumans.rs"]
mod tenhumans;
#[path = "dota_map/winner.rs"]
mod winner;
