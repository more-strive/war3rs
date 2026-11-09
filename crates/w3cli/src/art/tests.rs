//! art 资产装载域的内联测试（§4.1「测试随模块走」外移件，332 input/tests.rs 先例——纯搬家零语义；块界锚定法提取：括号配平被JASS 原始字符串里的 `}` 骗过一次，改锚「下一顶级项/闭括号行」边界）。`use super::*` 锚父模块不变。

use super::*;
use w3proto::EntityKind;

/// 真档端到端：MPQ 级联 → BLP 解析 → JPEG 变体解码全通
/// （依赖 `testdata/WarcraftIIIFrozenThrone`，缺失时跳过）
#[test]
fn load_unit_art_from_real_install() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    if !dir.is_dir() {
        eprintln!("跳过：缺少 {}", dir.display());
        return;
    }
    let art = load_unit_art(&dir).unwrap();
    assert_eq!(art.len(), 6, "TFT 安装应集齐 6 张图标");
    for (kind, team, tex) in &art {
        assert_eq!(
            (tex.width, tex.height),
            (64, 64),
            "{kind:?} 队{team} 图标尺寸"
        );
        assert_eq!(tex.rgba.len(), 64 * 64 * 4);
        assert!(
            tex.rgba
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[..3] != [0, 0, 0]),
            "{kind:?} 队{team} 解出全黑贴图"
        );
    }
    let tex_of = |k: EntityKind, t: u8| {
        art.iter()
            .find(|(kind, team, _)| *kind == k && *team == t)
            .unwrap()
            .2
            .clone()
    };
    // 古树/小兵两队同图（阵营靠底衬分），英雄两队异脸
    assert_eq!(
        tex_of(EntityKind::Ancient, 0),
        tex_of(EntityKind::Ancient, 1)
    );
    assert_eq!(tex_of(EntityKind::Melee, 0), tex_of(EntityKind::Melee, 1));
    assert_ne!(tex_of(EntityKind::Hero, 0), tex_of(EntityKind::Hero, 1));
}

/// 一个 MPQ 都没有的目录是用法错误，不悄悄回退
#[test]
fn load_unit_art_rejects_dir_without_mpq() {
    let dir = std::env::temp_dir().join(format!("war3rs-art-empty-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let r = load_unit_art(&dir);
    std::fs::remove_dir(&dir).ok();
    assert!(r.is_err(), "无 MPQ 目录应报错");
}

/// 真档端到端：级联 → Terrain.slk → 地形 BLP → bake_with_art。
/// testdata 是完整安装（13 个 MPQ）：九地块全有图；
/// "有图铺图、缺图回退"的混合路径靠下面拒掉部分路径人工构造残缺来验证，
/// 不依赖 testdata 的胖瘦
#[test]
fn bake_terrain_art_from_real_install() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    if !dir.is_dir() {
        eprintln!("跳过：缺少 {}", dir.display());
        return;
    }
    let arcs = open_cascade(&dir).unwrap();
    let fetch = |p: &str| arcs.iter().rev().find_map(|a| a.read_file(p).ok());
    let art_full = w3render::TileArt::load(&DOTA_TILESETS, fetch);
    assert!(
        art_full.art_count() >= 2,
        "testdata 级联至少应有 Ruins 系贴图"
    );

    // 混合回退：拒掉 Ruins 路径 → Zbks/Zvin 缺图，其余照铺
    let art = w3render::TileArt::load(&DOTA_TILESETS, |p| {
        (!p.contains("Ruins")).then(|| fetch(p)).flatten()
    });
    assert!(!art.has(6), "被拒的 Zbks 应缺图");
    assert!(art.has(0), "未拒的 Cdrt 应有图");

    // 2×2 地块：西列 Cdrt（有图）、东列 Zbks（回退）
    use w3formats::w3e::TilePoint;
    let cells = (0..9)
        .map(|i| {
            let col = i % 3;
            TilePoint {
                ground_height: 0x2000,
                water_raw: 0,
                texture_flags: if col == 0 { 0 } else { 6 },
                variations: 0,
                layer_cliff: 0,
            }
        })
        .collect();
    let t = w3formats::w3e::Terrain {
        format_version: 11,
        base_tileset: b'C',
        custom_tileset: true,
        ground_tilesets: DOTA_TILESETS.to_vec(),
        cliff_tilesets: vec![],
        width: 3,
        height: 3,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells,
    };
    let opts = w3render::BakeOptions {
        px_per_tile: 8,
        shading: false,
    };
    let with_art = w3render::bake_with_art(&t, &art, opts);
    let plain = w3render::bake(&t, opts);
    // 16×16 图：西半 (px 0..8) = tile 0 有图，东半 (px 8..16) = tile 1 回退
    let west = with_art.pixel(3, 8);
    let east = with_art.pixel(12, 8);
    assert_ne!(west, plain.pixel(3, 8), "有图槽位应与程序配色不同 {west:?}");
    assert_eq!(east, plain.pixel(12, 8), "缺图槽位应与程序配色完全一致");
}

/// 4 分量 JPEG 地形贴图 = 原始 B/G/R/A 平面（无任何色彩变换，
/// 证据链见 `w3formats::blp` 的 `decode_jpeg` 注释）。三种历史错译的
/// 回归锚点，用 Felwood_Grass（本图 Cgrs 槽位的真文件，当初 31% 黑
/// 像素的主角）：墨量模型 → 近黑；YCCK 逆变换 → 品红；分量直拷 →
/// 伪单色。恒等语义下草地应绿色主导且三通道都有能量。
/// 注意别换成 Ruins_GrassDark 当锚——那个文件 R=B=0 是美术原始内容
/// （纯绿藤蔓 + 双峰 alpha 掩码），不是解码 bug
#[test]
fn four_component_terrain_blp_decodes_identity_bgra_planes() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    if !dir.is_dir() {
        eprintln!("跳过：缺少 {}", dir.display());
        return;
    }
    let arcs = open_cascade(&dir).unwrap();
    let bytes = arcs
        .iter()
        .rev()
        .find_map(|a| a.read_file(r"TerrainArt\Felwood\Felwood_Grass.blp").ok())
        .expect("完整安装应含 Felwood_Grass.blp");
    let tex = w3formats::blp::Blp::parse(&bytes)
        .unwrap()
        .decode(0)
        .unwrap();
    let (mut r, mut g, mut b) = (0u64, 0u64, 0u64);
    for px in tex.rgba.as_chunks::<4>().0 {
        r += px[0] as u64;
        g += px[1] as u64;
        b += px[2] as u64;
    }
    let n = (tex.width * tex.height) as u64;
    let (r, g, b) = (r / n, g / n, b / n);
    assert!(
        g > r && g > b,
        "草地应绿色主导，实测 R{r} G{g} B{b}（品红 = 旧 YCCK 错译）"
    );
    assert!(
        r > 5 && b > 5,
        "R/B 应有实质能量（伪单色 = 旧直拷错译），实测 R{r} B{b}"
    );
    assert!(
        g >= 25,
        "G 应为正常亮度（近黑 = 旧墨量模型错译），实测 G{g}"
    );
}

/// HUD 图标探针端到端（美术链）：查表（aart/iico）→ 级联抽取 → BLP
/// 解码全通。纯游戏侧锚 AHbz（BTNBlizzard）；真图侧锚 DotA 的 SLK
/// 影子行 A0BF（PASBTNUnholyAura）与自定义物品（图内 ItemFunc 段表
/// + Imports 抽取）。依赖 testdata 安装与地图，缺失时跳过。
#[test]
fn hud_icon_probe_from_real_install() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    if !dir.is_dir() {
        eprintln!("跳过：缺少 {}", dir.display());
        return;
    }
    // 纯游戏侧：标准英雄技能图标可解，查无 4CC 如实 None
    let probe = hud_icon_probe(&dir, None).unwrap();
    let ahbz = i32::from_be_bytes(*b"AHbz");
    let tex = probe(ahbz, 1).expect("AHbz 应解出 BTNBlizzard");
    assert_eq!((tex.width, tex.height), (64, 64), "命令按钮恒 64×64");
    assert!(!tex.rgba.is_empty());
    assert!(
        probe(i32::from_be_bytes(*b"zzzz"), 1).is_none(),
        "查无 4CC 应 None"
    );

    let map =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !map.is_file() {
        eprintln!("跳过：缺少 {}", map.display());
        return;
    }
    // 真图侧：SLK 影子 + w3a + 图内归档全链
    let probe = hud_icon_probe(&dir, Some(&map)).unwrap();
    let a0bf = i32::from_be_bytes(*b"A0BF");
    let tex = probe(a0bf, 3).expect("A0BF（DotA 暴击被动）应解出图标");
    assert_eq!((tex.width, tex.height), (64, 64));
    // 自定义物品走图内 ItemFunc 段表 → Imports/标准路径抽取
    //（level 1 = 正常形——第二百零七刀约定后物品恒正常形，0 是禁用形）
    let i000 = i32::from_be_bytes(*b"I000");
    assert!(
        probe(i000, 1).is_some(),
        "DotA 自定义物品图标应解出（1020/1020 带图标，探针实证）"
    );
    // 等级回退链：levels=1 的技能被问 4 级仍解出（回退 1 级）
    assert!(
        probe(a0bf, 4).is_some(),
        "级内缺席应回退 1 级图（AbilityData::art 口径）"
    );
    // 单位面（S2 余量·货架行图标）：DotA 酒馆英雄经 uico → Profile
    // Art=（185/185 全量带图标，w3objdata corpus 锁）；禁用形键不查
    // 单位族——(E002, 0) 不该走 BTNRevenant（单位无禁用语义）
    let e002 = i32::from_be_bytes(*b"E002");
    let tex = probe(e002, 1).expect("E002（酒馆英雄）应解出 BTNRevenant");
    assert_eq!((tex.width, tex.height), (64, 64));
    assert!(
        probe(e002, 0).is_none(),
        "禁用形键不碰单位族（无 DISBTN 语义，如实 None）"
    );
}

/// 禁用形探针链（第二百零七刀双层接线）：① DISBTN 真图优先（AHbz
/// 的 art=BTNBlizzard——1.27 安装级联 DISBTNBlizzard 实证在档）；
/// ② DISBTN miss 时正图**像素烘灰**（平均亮度 ≈ 正常形 ×0.35——
/// A0BF 图内自定义 BTN，无 DISBTN）——观感进贴图，render 侧 tint 退役
#[test]
fn disabled_form_probe_cascade() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    if !dir.is_dir() {
        eprintln!("跳过：缺少 {}", dir.display());
        return;
    }
    let map =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !map.is_file() {
        eprintln!("跳过：缺少 {}", map.display());
        return;
    }
    let probe = hud_icon_probe(&dir, Some(&map)).unwrap();
    let lum = |t: &w3formats::blp::Texture| {
        t.rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) as f64 / 3.0)
            .sum::<f64>()
            / t.rgba.len() as f64
            * 4.0
    };
    // ① DISBTN hit：AHbz 禁用形解出同规格（真图，非烘灰——亮度与
    // 正常形不是 0.35 关系）
    let ahbz = i32::from_be_bytes(*b"AHbz");
    let dis = probe(ahbz, 0).expect("DISBTN 真图应解出（1.27 实证在档）");
    assert_eq!((dis.width, dis.height), (64, 64));
    let norm = probe(ahbz, 1).expect("正常形在");
    let ratio_dis = lum(&dis) / lum(&norm);
    // ② 烘灰：A0BF（图内自定义 BTN，无 DISBTN）禁用形 = 正常形 ×0.35
    let a0bf = i32::from_be_bytes(*b"A0BF");
    let grey = probe(a0bf, 0).expect("miss 时烘灰正图");
    let norm2 = probe(a0bf, 1).expect("正常形在");
    let ratio_grey = lum(&grey) / lum(&norm2);
    assert!(
        (ratio_grey - 0.35).abs() < 0.01,
        "烘灰亮度比 ≈ 0.35（{ratio_grey:.4}）"
    );
    // DISBTN 是另一张图：亮度比显著偏离 0.35（语料锁——挂了即数据
    // 变化即红；DISBTN 与 BTN 平均亮度比恰 0.35 的概率可忽略）
    assert!(
        (ratio_dis - 0.35).abs() > 0.02,
        "DISBTN 非烘灰同图（比 {ratio_dis:.4}）"
    );
}

/// DISBTN 禁用态数据面：路径双替换纯函数 + 真档解码锁
///（真档半依赖 testdata 安装，缺失时跳过——纯函数半恒跑）
#[test]
fn disabled_icon_path_mapping_and_archive() {
    // 纯函数：目录 + 前缀双替换；前斜杠归一
    assert_eq!(
        disabled_icon_path(r"ReplaceableTextures\CommandButtons\BTNBlizzard.blp").as_deref(),
        Some(r"ReplaceableTextures\CommandButtonsDisabled\DISBTNBlizzard.blp")
    );
    assert_eq!(
        disabled_icon_path("ReplaceableTextures/CommandButtons/BTNHeroPaladin.blp").as_deref(),
        Some(r"ReplaceableTextures\CommandButtonsDisabled\DISBTNHeroPaladin.blp")
    );
    // 不匹配形态如实 None（调用方走灰化层）
    assert!(
        disabled_icon_path(r"ReplaceableTextures\PassiveButtons\PASBTNCleavingAttack.blp")
            .is_none(),
        "被动族（PassiveButtons）不走 DISBTN"
    );
    assert!(
        disabled_icon_path(r"war3mapImported\custom_icon.blp").is_none(),
        "无 CommandButtons\\BTN 形态 → None"
    );

    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    if !dir.is_dir() {
        eprintln!("跳过：缺少 {}", dir.display());
        return;
    }
    // 真档：DISBTN 文件在安装级联中存在且解码同规格（64×64）
    let arcs = open_cascade(&dir).unwrap();
    let p = disabled_icon_path(r"ReplaceableTextures\CommandButtons\BTNBlizzard.blp").unwrap();
    let raw = arcs
        .iter()
        .rev()
        .find_map(|a| a.read_file(&p).ok())
        .expect("DISBTNBlizzard 应在安装级联中（TFT 命令按钮全带禁用版）");
    let tex = w3formats::blp::Blp::parse(&raw)
        .ok()
        .and_then(|b| b.decode(0).ok())
        .expect("DISBTN 应按 BLP 正常解码");
    assert_eq!((tex.width, tex.height), (64, 64), "DISBTN 同 64×64 规格");
    assert!(!tex.rgba.is_empty());
}

/// DotA 6.83d 的 w3e 地块表（w3cli map terrain 实测）；与真图相关的测试共用
const DOTA_TILESETS: [[u8; 4]; 9] = [
    *b"Cdrt", *b"Cdrd", *b"Cvin", *b"Cgrs", *b"Clvg", *b"Zvin", *b"Zbks", *b"Ndrd", *b"Arck",
];
