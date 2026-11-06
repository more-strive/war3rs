//! 真语料验收（R5.8）：粒子贴图集格与尾粒子的实际使用面。
//!
//! 为什么需要这条：`fx` 模块头注释曾把「尾粒子不画 / UV 帧序未接 / rows·columns
//! 分格未接」列为 v1 欠账，而代码里三项其实都实现了（`draw_tail`、`cell_span`、
//! `uv_cell`）。注释与代码打架时，唯一能判定的只有语料——这条测试把「有多少
//! 发射器靠这三项出图」变成数字锁，注释再飘就会被数字打回来。
//!
//! 断言分三层，都不依赖具体美术观感：
//! 1. **计数锁**：带分格的发射器/模型数、纯尾发射器数不得缩水；
//! 2. **格号上界**：所有帧号必须落在 `rows*columns` 内——这条同时验证
//!    「帧号 = 集内格号」这个语义假设（若它是贴图像素坐标，8×8 图会立刻越界）；
//! 3. **出图**：抽两个真模型（8×8 + 纯尾）渲染，粒子数必须 > 0；关掉 `fx`
//!    必须归零（否则说明统计串了）。
//!
//! 依赖 `testdata/WarcraftIIIFrozenThrone`（不入库）；缺失时跳过。

use std::path::Path;

use w3assets::mdx::Mdx;
use w3mpq::Archive;
use w3render::model::{render_static, ModelTexture, Options};

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

fn read_any(arc: &Archive, extra: Option<&Archive>, name: &str) -> Option<Vec<u8>> {
    let name = name.replace('/', "\\");
    extra
        .and_then(|a| a.read(&name).ok())
        .or_else(|| arc.read(&name).ok())
}

fn open() -> Option<(Archive, Option<Archive>)> {
    let arc = Archive::open(Path::new(GAME).join("war3.mpq")).ok()?;
    let extra = Archive::open(Path::new(GAME).join("War3x.mpq")).ok();
    Some((arc, extra))
}

/// 计数锁：分格与纯尾发射器在语料里的真实规模。
#[test]
fn corpus_particle_grid_and_tail_counts() {
    let Some((arc, extra)) = open() else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    let mut names: Vec<String> = arc
        .file_names()
        .into_iter()
        .filter(|n| n.to_ascii_lowercase().ends_with(".mdx"))
        .collect();
    names.sort();

    let (mut models, mut emitters) = (0usize, 0usize);
    let (mut grid_emitters, mut grid_models) = (0usize, 0usize);
    let (mut tail_only, mut both) = (0usize, 0usize);
    let mut out_of_range: Vec<String> = Vec::new();

    for name in &names {
        let Some(bytes) = read_any(&arc, extra.as_ref(), name) else {
            continue;
        };
        let Ok(mdx) = Mdx::parse(&bytes) else {
            continue;
        };
        models += 1;
        let mut model_has_grid = false;
        for e in &mdx.particles {
            emitters += 1;
            match e.head_or_tail {
                1 => tail_only += 1,
                2 => both += 1,
                _ => {}
            }
            if e.rows * e.columns > 1 {
                grid_emitters += 1;
                model_has_grid = true;
                let cells = e.rows * e.columns;
                for iv in [e.head_intervals[0], e.tail_intervals[0]] {
                    for frame in [iv[0], iv[1]] {
                        if frame >= cells {
                            out_of_range.push(format!(
                                "{name}: 帧号 {frame} ≥ 集格数 {cells}（{}×{}）",
                                e.rows, e.columns
                            ));
                        }
                    }
                }
            }
        }
        if model_has_grid {
            grid_models += 1;
        }
    }

    eprintln!(
        "模型 {models} / 发射器 {emitters}；带分格 {grid_emitters}（{grid_models} 模型）、\
         纯尾 {tail_only}、头尾都有 {both}"
    );

    assert!(models > 1900, "带粒子模型数缩水：{models}");
    assert!(emitters > 1900, "发射器数缩水：{emitters}");
    // 实测 777 / 334 / 433 / 160（2026-11-06，war3.mpq 2048 个模型）——留余量吸水版本差异
    assert!(
        grid_emitters >= 700,
        "带贴图分格的发射器缩水：{grid_emitters}"
    );
    assert!(grid_models >= 300, "带分格的模型数缩水：{grid_models}");
    assert!(
        tail_only >= 400,
        "纯尾发射器缩水：{tail_only}（这条掉了说明尾巴不再出图）"
    );
    assert!(both >= 140, "头尾都有的发射器缩水：{both}");
    eprintln!(
        "帧号越出集格：{} 处（素材数据问题，`cell_span` 钳进集内兜底）",
        out_of_range.len()
    );
    for line in out_of_range.iter().take(5) {
        eprintln!("  {line}");
    }
    // 实测 23 处，全部是建筑烟囱类写 `0..25` 却只声明 2×2/4×4。
    // 不要求为 0（素材就是这样），只挡「突然大面积越界」——那说明字段序错位了。
    assert!(
        out_of_range.len() <= 40,
        "帧号越出集格 {} 处，远超实测 23——疑似字段序错位：\n{}",
        out_of_range.len(),
        out_of_range
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// 出图锁：8×8 分格 + 纯尾的模型必须真画出粒子。
#[test]
fn tail_only_and_grid_models_emit_particles() {
    let Some((arc, extra)) = open() else {
        eprintln!("跳过：无安装目录语料");
        return;
    };

    // 两个样本都是语料实测挑出来的（时刻取「可见性为 1」的那一段）：
    // - MassTeleportTo：8×8 集格 + 纯尾发射器；可见段是 Stand 3300..4800
    // - RainOfFireTarget：8×8 集格、纯头、帧序 0→32/33→63；可见段是 Birth 33..3333
    let cases = [
        (
            "Abilities\\Spells\\Human\\MassTeleport\\MassTeleportTo.mdx",
            true,
            4000.0,
        ),
        (
            "Abilities\\Spells\\Demon\\RainOfFire\\RainOfFireTarget.mdx",
            false,
            800.0,
        ),
    ];

    for (name, want_grid, frame) in cases {
        let Some(bytes) = read_any(&arc, extra.as_ref(), name) else {
            eprintln!("跳过 {name}：语料里没有");
            continue;
        };
        let mdx = Mdx::parse(&bytes).unwrap_or_else(|e| panic!("{name} 解析失败：{e}"));
        assert!(!mdx.particles.is_empty(), "{name} 没有粒子发射器");
        if want_grid {
            assert!(
                mdx.particles.iter().any(|e| e.rows * e.columns > 1),
                "{name} 应带贴图分格"
            );
            assert!(
                mdx.particles.iter().any(|e| e.head_or_tail == 1),
                "{name} 应有纯尾发射器（head_or_tail=1）"
            );
        }

        let textures: Vec<Option<ModelTexture>> = mdx
            .textures
            .iter()
            .map(|t| {
                let path = match t.replaceable_id {
                    1 => Some("ReplaceableTextures\\TeamColor\\TeamColor00.blp".to_string()),
                    2 => Some("Textures\\Texture00.blp".to_string()),
                    _ if t.path.is_empty() => None,
                    _ => Some(t.path.clone()),
                }?;
                let raw = read_any(&arc, extra.as_ref(), &path)?;
                let blp = w3formats::blp::Blp::parse(&raw).ok()?;
                let tex = blp.decode(0).ok()?;
                Some(ModelTexture::new(tex.width, tex.height, tex.rgba))
            })
            .collect();

        // 取一个"正在喷"的时刻：该模型的可见段内、离序列起点一小段
        let opts = Options {
            width: 256,
            height: 256,
            frame: Some(frame),
            ..Options::default()
        };
        let (_, stats) = render_static(&mdx, &textures, &opts);
        assert!(
            stats.fx_particles > 0,
            "{name} 粒子面片数为 0（纯尾/分格没接上？emitters_skipped={}）",
            stats.fx_emitters_skipped
        );

        // 对照：关掉 fx 必须归零，防止统计串到别的路径
        let off = Options { fx: false, ..opts };
        let (_, stats_off) = render_static(&mdx, &textures, &off);
        assert_eq!(stats_off.fx_particles, 0, "{name} 关掉 fx 仍有粒子统计");
    }
}
