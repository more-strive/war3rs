//! R5.7 真语料验收：层旗标在真资产里**确实存在**，且**确实改变画面**。
//!
//! 两件事分开守：
//! 1. 全量 3286 个模型扫一遍，四位（Unshaded / Unfogged / NoDepthTest /
//!    NoDepthWrite）的层数下限锁死——解析退化会立刻红，不必等出图看一眼。
//! 2. 挑含 `Unshaded` 的模型，把该位就地清掉再渲一次：画面必须变暗。
//!    这条防的是「旗标解析对了但绘制路径没接」——那种情况统计全绿、画面没变。
//!
//! 依赖 `testdata/WarcraftIIIFrozenThrone`（不入库）；缺失时跳过。

use std::path::Path;

use w3assets::mdx::{material::layer_flags, Mdx};
use w3mpq::Archive;
use w3render::model::{render_static, ModelTexture, Options};

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

#[test]
fn layer_flags_exist_and_change_real_models() {
    let Ok(arc) = Archive::open(Path::new(GAME).join("war3.mpq")) else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    let extra = Archive::open(Path::new(GAME).join("War3x.mpq")).ok();

    let mut names: Vec<String> = arc
        .file_names()
        .into_iter()
        .filter(|n| n.to_ascii_lowercase().ends_with(".mdx"))
        .collect();
    if let Some(x) = &extra {
        names.extend(
            x.file_names()
                .into_iter()
                .filter(|n| n.to_ascii_lowercase().ends_with(".mdx")),
        );
    }
    names.sort();
    names.dedup();
    assert!(!names.is_empty(), "语料在，却一个模型都没列出来");

    let bits = [
        layer_flags::UNSHADED,
        layer_flags::UNFOGGED,
        layer_flags::NO_DEPTH_TEST,
        layer_flags::NO_DEPTH_WRITE,
    ];
    let mut layers = 0usize;
    let mut hits = [0usize; 4];
    let opts = Options {
        width: 96,
        height: 96,
        ..Options::default()
    };
    // 找第一个「含 Unshaded 且清位后确实变暗」的模型：贴图能否解出因模型而异，
    // 所以允许多试几个；一个都试不出来才是真故障
    let mut tried = 0usize;
    let mut brighter: Option<(String, f32, f32)> = None;

    for name in &names {
        let Some(bytes) = read_any(&arc, extra.as_ref(), name) else {
            continue;
        };
        let Ok(mdx) = Mdx::parse(&bytes) else {
            continue;
        };
        let mut has_unshaded = false;
        for mat in &mdx.materials {
            for layer in &mat.layers {
                layers += 1;
                for (i, bit) in bits.iter().enumerate() {
                    if layer.shading_flags & bit != 0 {
                        hits[i] += 1;
                        if *bit == layer_flags::UNSHADED {
                            has_unshaded = true;
                        }
                    }
                }
            }
        }
        if !has_unshaded || mdx.geosets.is_empty() || brighter.is_some() || tried >= 8 {
            continue;
        }
        tried += 1;
        let textures = load_textures(&arc, extra.as_ref(), &mdx);
        let (with, _) = render_static(&mdx, &textures, &opts);
        // 同一份字节再解析一次，只清 Unshaded 位——其余输入逐位相同
        let mut without = Mdx::parse(&bytes).expect("同一份字节第二次解析失败");
        for mat in &mut without.materials {
            for layer in &mut mat.layers {
                layer.shading_flags &= !layer_flags::UNSHADED;
            }
        }
        let (plain, _) = render_static(&without, &textures, &opts);
        let (a, b) = (mean_luma(&with), mean_luma(&plain));
        if a > b {
            brighter = Some((name.clone(), a, b));
        }
    }

    eprintln!(
        "语料 {} 个模型 / {layers} 层；Unshaded {}、Unfogged {}、NoDepthTest {}、NoDepthWrite {}",
        names.len(),
        hits[0],
        hits[1],
        hits[2],
        hits[3]
    );
    // 下限取本套语料（war3.mpq + War3x.mpq，两归档）的实测值，留约 2% 余量。
    // 2026-11-06 重锚（第二百三十刀）：现语料实测 7747 层，Unshaded 2765 /
    // Unfogged 810 / NoDepthTest 76 / NoDepthWrite 74。旧锚 7842/2799/811
    // 记自换装前快照——testdata 游戏目录 2026-11-05 21:42 整体换装
    // （WAR3.MPQ 全大写 633MB 档），182 刀门禁环境无 testdata（语料测
    // 静默跳过）故带红落库一整天无人见。四旗标比例与旧档一致=语料微差
    // 非解析回归（w3assets 自 182 零改动）
    assert!(layers >= 7600, "层数缩水：{layers}");
    assert!(hits[0] >= 2750, "Unshaded 层数缩水：{}", hits[0]);
    assert!(hits[1] >= 790, "Unfogged 层数缩水：{}", hits[1]);
    assert!(hits[2] >= 70, "NoDepthTest 层数缩水：{}", hits[2]);
    assert!(hits[3] >= 70, "NoDepthWrite 层数缩水：{}", hits[3]);

    let (name, with, plain) = brighter.expect("含 Unshaded 的模型一个都没变亮——绘制路径没接上");
    eprintln!("{name}：保留 Unshaded 平均亮度 {with:.2}，清位后 {plain:.2}");
}

fn mean_luma(r: &w3render::Raster) -> f32 {
    let mut sum = 0.0f64;
    let mut n = 0usize;
    for p in r.rgba.as_chunks::<4>().0 {
        sum += 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64;
        n += 1;
    }
    (sum / n as f64) as f32
}

/// 与 `model_corpus` 同一套贴图解析口径（可替换 ID → 队色/辉光）
fn load_textures(arc: &Archive, extra: Option<&Archive>, mdx: &Mdx) -> Vec<Option<ModelTexture>> {
    let mut out = Vec::with_capacity(mdx.textures.len());
    for t in &mdx.textures {
        let path = match t.replaceable_id {
            1 => Some("ReplaceableTextures\\TeamColor\\TeamColor00.blp".to_string()),
            2 => Some("Textures\\TeamGlow00.blp".to_string()),
            _ if t.path.is_empty() => None,
            _ => Some(t.path.clone()),
        };
        let img = path.and_then(|p| {
            let raw = read_any(arc, extra, &p)?;
            let blp = w3formats::blp::Blp::parse(&raw).ok()?;
            let tex = blp.decode(0).ok()?;
            Some(ModelTexture::new(tex.width, tex.height, tex.rgba))
        });
        out.push(img);
    }
    out
}

fn read_any(arc: &Archive, extra: Option<&Archive>, name: &str) -> Option<Vec<u8>> {
    let name = name.replace('/', "\\");
    extra
        .and_then(|a| a.read(&name).ok())
        .or_else(|| arc.read(&name).ok())
}
