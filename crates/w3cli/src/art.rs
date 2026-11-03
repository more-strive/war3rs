//! 游戏资产抽取：MPQ 级联与单位图标解码。
//!
//! 级联按游戏加载序打开（后开者覆盖，与 w3objdata 同一套规则）；
//! [`open_cascade`] 供 [`crate::bake`]（地形贴图）与 [`crate::render`]（单位图标）共用。

use std::path::Path;
use w3mpq::{Archive, VirtualFileSystem as _};

/// 打开游戏 MPQ 级联（按游戏加载序，后开优先）。目录下一个 MPQ 都没有才算用法错误
pub(crate) fn open_cascade(game: &Path) -> Result<Vec<Archive>, Box<dyn std::error::Error>> {
    // Patch127 是民间整合包补档，官方序里没有；放最后（优先级最高）以防覆盖贴图
    const LOAD_ORDER: [&str; 5] = [
        "war3.mpq",
        "war3x.mpq",
        "War3Patch.mpq",
        "War3xLocal.mpq",
        "Patch127.mpq",
    ];
    let arcs: Vec<Archive> = LOAD_ORDER
        .iter()
        .filter_map(|n| Archive::open(game.join(n)).ok())
        .collect();
    if arcs.is_empty() {
        return Err(format!("{} 下找不到任何游戏 MPQ（war3.mpq 等）", game.display()).into());
    }
    Ok(arcs)
}

/// 一张单位美术：（类别, 阵营) → 解码好的贴图。渲染层只认这个成品
pub(crate) type UnitArt = (w3proto::EntityKind, u8, w3formats::blp::Texture);

/// 从游戏安装目录抽单位图标（`--art`）。
///
/// 归档按游戏加载序级联（后开者覆盖，与 w3objdata 同一套规则）。
/// 单张缺图只降级不报错——美术是增益不是门槛，`Renderer` 没挂图的
/// 类别自动回退色块。目录下一个 MPQ 都没有才算用法错误。
pub(crate) fn load_unit_art(game: &Path) -> Result<Vec<UnitArt>, Box<dyn std::error::Error>> {
    use w3formats::blp::Blp;
    use w3proto::EntityKind;
    // (类别, 阵营) → 图标。古树/小兵两队同图（阵营靠底衬分），
    // 英雄各持本族脸：西圣骑士、东恶魔猎手，一眼认出双方主将
    let want: [(EntityKind, u8, &str); 6] = [
        (
            EntityKind::Ancient,
            0,
            r"ReplaceableTextures\CommandButtons\BTNTreeOfEternity.blp",
        ),
        (
            EntityKind::Ancient,
            1,
            r"ReplaceableTextures\CommandButtons\BTNTreeOfEternity.blp",
        ),
        (
            EntityKind::Melee,
            0,
            r"ReplaceableTextures\CommandButtons\BTNFootman.blp",
        ),
        (
            EntityKind::Melee,
            1,
            r"ReplaceableTextures\CommandButtons\BTNFootman.blp",
        ),
        (
            EntityKind::Hero,
            0,
            r"ReplaceableTextures\CommandButtons\BTNHeroPaladin.blp",
        ),
        (
            EntityKind::Hero,
            1,
            r"ReplaceableTextures\CommandButtons\BTNHeroDemonHunter.blp",
        ),
    ];

    let arcs = open_cascade(game)?;

    let mut out = Vec::new();
    for (kind, team, path) in want {
        // 倒序找：级联里最后开的归档优先
        match arcs.iter().rev().find_map(|a| a.read_file(path).ok()) {
            Some(bytes) => {
                let tex = Blp::parse(&bytes)?.decode(0)?;
                println!(
                    "美术     : {kind:?} 队{team} ← {path}（{}×{}）",
                    tex.width, tex.height
                );
                out.push((kind, team, tex));
            }
            None => eprintln!("美术     : 缺 {path}，{kind:?} 队{team} 回退色块"),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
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

    /// DotA 6.83d 的 w3e 地块表（w3cli map terrain 实测）；与真图相关的测试共用
    const DOTA_TILESETS: [[u8; 4]; 9] = [
        *b"Cdrt", *b"Cdrd", *b"Cvin", *b"Cgrs", *b"Clvg", *b"Zvin", *b"Zbks", *b"Ndrd", *b"Arck",
    ];
}
