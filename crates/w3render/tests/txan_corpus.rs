//! R5.6 真语料验收：TXAN（贴图动画）在安装目录里能解、能查、能画。
//!
//! 三条断言对应三件不同的事：
//! 1. **能解**：3320 个模型里带 TXAN 的每一个都解析成功，且每条动画至少有一条轨道
//!    （解析器把 `inclusiveSize` 读错会立刻在"条目尾部差 N 字节"上报出来）
//! 2. **能查**：材质层的 `texture_animation_id` 全部落在 TXAN 下标范围内
//! 3. **能画**：瀑布模型在两个时刻的贴图真的不一样——这是"水在流"的机器判据

use std::path::Path;

use w3assets::mdx::Mdx;
use w3mpq::Archive;
use w3render::model::{render_static, ModelTexture, Options};

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
/// 瀑布：DotA 里唯一带 TXAN 的装饰物模型（21 层），也是最好肉眼判断的一个
const WATERFALL: &str = "Doodads\\Terrain\\CliffDoodad\\Waterfall\\Waterfall.mdx";

fn read_any(arcs: &[Archive], name: &str) -> Option<Vec<u8>> {
    let name = name.replace('/', "\\");
    arcs.iter().rev().find_map(|a| a.read(&name).ok())
}

/// 贴图按可替换 ID 落到队色/辉光，其余按路径取（与 `model_corpus` 同口径）
fn textures_of(mdx: &Mdx, arcs: &[Archive]) -> Vec<Option<ModelTexture>> {
    mdx.textures
        .iter()
        .map(|t| {
            let path = match t.replaceable_id {
                1 => Some("ReplaceableTextures\\TeamColor\\TeamColor00.blp".to_string()),
                2 => Some("Textures\\TeamGlow00.blp".to_string()),
                _ if t.path.is_empty() => None,
                _ => Some(t.path.clone()),
            }?;
            let raw = read_any(arcs, &path)?;
            let blp = w3formats::blp::Blp::parse(&raw).ok()?;
            let tex = blp.decode(0).ok()?;
            Some(ModelTexture::new(tex.width, tex.height, tex.rgba))
        })
        .collect()
}

#[test]
fn txan_parses_and_resolves_across_the_install() {
    let dir = Path::new(GAME);
    let mut arcs = Vec::new();
    for f in ["war3.mpq", "War3x.mpq", "War3xLocal.mpq"] {
        if let Ok(a) = Archive::open(dir.join(f)) {
            arcs.push(a);
        }
    }
    if arcs.is_empty() {
        eprintln!("跳过：无安装目录语料");
        return;
    }
    let (mut scanned, mut with_txan, mut anims, mut cited) = (0usize, 0usize, 0usize, 0usize);
    for arc in &arcs {
        for name in arc
            .file_names()
            .into_iter()
            .filter(|n| n.to_ascii_lowercase().ends_with(".mdx"))
        {
            let Ok(bytes) = arc.read(&name) else { continue };
            scanned += 1;
            let mdx = Mdx::parse(&bytes).unwrap_or_else(|e| panic!("{name} 解析失败：{e}"));
            if mdx.texture_anims.is_empty() {
                continue;
            }
            with_txan += 1;
            anims += mdx.texture_anims.len();
            for a in &mdx.texture_anims {
                assert!(
                    !a.is_empty(),
                    "{name} 里有一条三条轨道全空的动画——多半是把条目边界读错了"
                );
            }
            for m in &mdx.materials {
                for l in &m.layers {
                    if l.texture_animation_id < 0 {
                        continue;
                    }
                    cited += 1;
                    assert!(
                        mdx.texture_anim(l.texture_animation_id).is_some(),
                        "{name} 的层引用了不存在的贴图动画 {}（共 {} 条）",
                        l.texture_animation_id,
                        mdx.texture_anims.len()
                    );
                }
            }
        }
    }
    eprintln!(
        "扫过 {scanned} 个模型：{with_txan} 个带 TXAN，共 {anims} 条动画，被层引用 {cited} 次"
    );
    // 2026-11-05 实测：3320 个模型里 68 个带 TXAN、144 条动画、155 次引用
    assert!(
        with_txan >= 60,
        "带 TXAN 的模型只有 {with_txan} 个，语料面不对"
    );
    assert!(
        cited >= 150,
        "层引用只有 {cited} 次，材质层与 TXAN 的下标对不上"
    );
}

#[test]
fn waterfall_texture_scrolls_between_two_frames() {
    let dir = Path::new(GAME);
    let mut arcs = Vec::new();
    for f in ["war3.mpq", "War3x.mpq", "War3xLocal.mpq"] {
        if let Ok(a) = Archive::open(dir.join(f)) {
            arcs.push(a);
        }
    }
    let Some(bytes) = read_any(&arcs, WATERFALL) else {
        eprintln!("跳过：缺瀑布模型");
        return;
    };
    let mdx = Mdx::parse(&bytes).unwrap();
    assert!(!mdx.texture_anims.is_empty(), "瀑布模型本该带 TXAN");
    let texs = textures_of(&mdx, &arcs);

    let seq = mdx.sequence("Stand").expect("瀑布没有 Stand 序列").clone();
    let render = |frame: f32| {
        let opts = Options {
            width: 256,
            height: 256,
            frame: Some(frame),
            ..Options::default()
        };
        render_static(&mdx, &texs, &opts)
    };
    let (a, sa) = render(seq.start as f32);
    let (b, sb) = render((seq.start as f32 + seq.end as f32) * 0.5);
    assert!(sa.layers_uv_animated > 0, "瀑布的层没吃上 TXAN：{sa:?}");
    assert!(sb.layers_uv_animated > 0);
    assert_ne!(
        a.rgba, b.rgba,
        "两个时刻逐像素相同——贴图动画没有真的动（瀑布会变成一张静态半透明布）"
    );

    // 同帧两次必须逐位相同（动画采样不许带非确定性）
    let (again, _) = render(seq.start as f32);
    assert_eq!(a.rgba, again.rgba);
}
