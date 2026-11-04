//! 真语料验收（R1）：安装目录里的单位模型都要能出图，且图里真的有东西。
//!
//! 依赖 `testdata/WarcraftIIIFrozenThrone`（不入库）；缺失时跳过。
//! 断言刻意选「可机器判定」的三条：三角形数 > 0、画面非全背景、包围盒在画布内。
//! 「像不像原版」只能人眼看 PNG——所以这条测试守的是**不静默画空**，
//! 视觉比对留给 `w3cli mdx render` 生成的图（见 ART3D §4 R1）。

use std::path::Path;

use w3assets::mdx::Mdx;
use w3mpq::Archive;
use w3render::model::{render_static, ModelTexture, Options};

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
/// 抽多少个：覆盖人/兽/暗夜/不死/建筑/野怪就够了，全量 3286 个太慢
const SAMPLE: usize = 40;

#[test]
fn models_render_from_real_install() {
    let Ok(arc) = Archive::open(Path::new(GAME).join("war3.mpq")) else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    // 贴图也要读：War3x.mpq 里是 TFT 的单位皮肤
    let extra = Archive::open(Path::new(GAME).join("War3x.mpq")).ok();

    let names: Vec<String> = arc
        .file_names()
        .into_iter()
        .filter(|n| {
            let l = n.to_ascii_lowercase();
            l.starts_with("units\\") && l.ends_with(".mdx")
        })
        .collect();
    assert!(!names.is_empty(), "语料在，却一个单位模型都没列出来");
    let step = (names.len() / SAMPLE).max(1);

    let opts = Options {
        width: 128,
        height: 128,
        ..Options::default()
    };
    let mut rendered = 0;
    for name in names.iter().step_by(step) {
        let bytes = arc
            .read(name)
            .unwrap_or_else(|e| panic!("读 {name} 失败：{e}"));
        let mdx = Mdx::parse(&bytes).unwrap_or_else(|e| panic!("{name} 解析失败：{e}"));
        if mdx.geosets.is_empty() {
            continue;
        }

        // 贴图按可替换 ID 落到队色/辉光，其余按路径取；取不到的层渲染时跳过
        let mut textures = Vec::with_capacity(mdx.textures.len());
        for t in &mdx.textures {
            let path = match t.replaceable_id {
                1 => Some("ReplaceableTextures\\TeamColor\\TeamColor00.blp".to_string()),
                2 => Some("Textures\\TeamGlow00.blp".to_string()),
                _ if t.path.is_empty() => None,
                _ => Some(t.path.clone()),
            };
            let img = path.and_then(|p| {
                let raw = read_any(&arc, extra.as_ref(), &p)?;
                let blp = w3formats::blp::Blp::parse(&raw).ok()?;
                let tex = blp.decode(0).ok()?;
                Some(ModelTexture::new(tex.width, tex.height, tex.rgba))
            });
            textures.push(img);
        }

        let (img, stats) = render_static(&mdx, &textures, &opts);
        assert!(stats.triangles_drawn > 0, "{name} 一个三角形都没画");
        let bg = opts.background.to_array();
        let painted = img.rgba.chunks_exact(4).filter(|p| *p != bg).count();
        // 阈值放得很低是刻意的：有些模型（如 SammyCube）自带一张巨大的天气/云面片，
        // 取景被它撑开，本体在 128 px 画布上只剩几十像素——那是模型自带的怪东西，
        // 不是渲染错。这里只守"不是全空"。
        assert!(
            painted > 20,
            "{name} 只画了 {painted} 个像素，疑似几何或取景错"
        );
        if let Some((x0, y0, x1, y1)) = stats.bounds {
            assert!(x0 < x1 && y0 < y1, "{name} 包围盒退化：{x0}..{y1}");
            assert!(
                x1 <= opts.width && y1 <= opts.height,
                "{name} 超出画布：({x0},{y0})..({x1},{y1})"
            );
        }
        rendered += 1;
    }
    assert!(rendered >= SAMPLE / 2, "样本过少：{rendered}");
}

fn read_any(arc: &Archive, extra: Option<&Archive>, name: &str) -> Option<Vec<u8>> {
    let name = name.replace('/', "\\");
    extra
        .and_then(|a| a.read(&name).ok())
        .or_else(|| arc.read(&name).ok())
}

/// 网格动画（GEOA）必须在真模型上真的改变"哪几块可见"。
///
/// 这条守的是 R2.5 的整个意义：战3 的血渍贴花、死亡换装、法阵淡入，全靠
/// 一个 geoset 在序列的某一段才出现。若 GEOA 没生效，这些块会常亮——画面
/// 看着"有东西"，但每一帧都一样，光靠肉眼看 PNG 很难发现。
///
/// 判据选"沿序列扫一遍，可见块数至少出现过两种取值"，与具体资产无关。
#[test]
fn geoset_animation_visibility_varies_over_time() {
    let Ok(arc) = Archive::open(Path::new(GAME).join("war3.mpq")) else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    let names: Vec<String> = arc
        .file_names()
        .into_iter()
        .filter(|n| {
            let l = n.to_ascii_lowercase();
            l.starts_with("units\\") && l.ends_with(".mdx")
        })
        .collect();
    let step = (names.len() / SAMPLE).max(1);

    let mut with_anim = 0usize;
    let mut varying = 0usize;
    let opts = Options {
        width: 64,
        height: 64,
        ..Options::default()
    };
    for name in names.iter().step_by(step) {
        let Ok(bytes) = arc.read(name) else { continue };
        let Ok(mdx) = Mdx::parse(&bytes) else {
            continue;
        };
        if mdx.geoset_anims.is_empty() || mdx.geosets.is_empty() {
            continue;
        }
        with_anim += 1;
        // 不带贴图渲染：这里只看"哪些块被算进画面"，与颜色无关
        let textures: Vec<Option<ModelTexture>> = vec![None; mdx.textures.len()];
        let mut seen = std::collections::BTreeSet::new();
        for seq in mdx.sequences.iter().take(4) {
            let span = seq.duration_ms().max(1) as f32;
            for t in [0.0, 0.5, 0.999] {
                let frame = seq.start as f32 + span * t;
                let o = Options {
                    frame: Some(frame),
                    ..opts.clone()
                };
                let (_, stats) = render_static(&mdx, &textures, &o);
                seen.insert(stats.geosets_hidden);
            }
        }
        if seen.len() > 1 {
            varying += 1;
        }
    }
    assert!(with_anim > 0, "样本里一个带网格动画的模型都没有，判据失效");
    // 阈值取 1/4 而不是全过：多数模型的 GEOA 只做"渐隐渐显"（alpha 0.3→1.0），
    // 不跨过"整块不画"的门槛，可见**块数**自然不变；只有"死亡换装"那类
    // 才会改变计数（实测 22 个里 7 个）。若 GEOA 完全没生效，这个数会是 0。
    assert!(
        varying * 4 >= with_anim,
        "带网格动画的 {with_anim} 个模型里只有 {varying} 个的可见块数随时间变——GEOA 大概率没生效"
    );
}

/// 骨骼姿势必须留在模型自身的尺度里，且在序列内可复现。
///
/// 这条守的是一个已经踩过的坑：Hermite 的切线若被误当成"每秒导数"再乘上
/// 毫秒帧间隔，位移会放大两个数量级——大法师的骨骼会飞到 (432, 0, 1306)，
/// 出图只剩几根针。单看 PNG 很难立刻判断"多大算大"，所以用包围盒缩放当尺子。
#[test]
fn poses_stay_within_model_scale() {
    let Ok(arc) = Archive::open(Path::new(GAME).join("war3.mpq")) else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    let names: Vec<String> = arc
        .file_names()
        .into_iter()
        .filter(|n| {
            let l = n.to_ascii_lowercase();
            l.starts_with("units\\") && l.ends_with(".mdx")
        })
        .collect();
    let step = (names.len() / SAMPLE).max(1);

    let mut checked = 0;
    for name in names.iter().step_by(step) {
        let Ok(bytes) = arc.read(name) else { continue };
        let Ok(mdx) = Mdx::parse(&bytes) else {
            continue;
        };
        if mdx.nodes.is_empty() {
            continue;
        }
        // 模型自带的尺度：所有网格顶点包围盒的对角线
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for g in &mdx.geosets {
            for v in &g.vertices {
                for k in 0..3 {
                    lo[k] = lo[k].min(v[k]);
                    hi[k] = hi[k].max(v[k]);
                }
            }
        }
        if lo[0] > hi[0] {
            continue;
        }
        let (dx, dy, dz) = (hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]);
        let diag = (dx * dx + dy * dy + dz * dz).sqrt().max(1.0);
        let limit = diag * 4.0 + 200.0;

        for seq in mdx.sequences.iter().take(2) {
            let span = seq.duration_ms().max(1) as f32;
            for t in [0.0, 0.5, 0.999] {
                let frame = seq.start as f32 + span * t;
                let pose = w3render::model::Pose::sample(&mdx, frame);
                for (i, m) in pose.world.iter().enumerate() {
                    let tr = [m[0][3], m[1][3], m[2][3]];
                    assert!(
                        tr.iter().all(|v| v.is_finite()),
                        "{name} 序列 {} 的骨骼 [{i}] 出现非有限值 {tr:?}",
                        seq.name
                    );
                    assert!(
                        tr.iter().all(|v| v.abs() <= limit),
                        "{name} 序列 {} 的骨骼 [{i}] 位移 {tr:?} 超出模型尺度（上限 {limit:.0}）",
                        seq.name
                    );
                }
                // 同一帧两次采样必须逐位相同（渲染不吃确定性义务，但不能抖）
                let again = w3render::model::Pose::sample(&mdx, frame);
                assert_eq!(pose, again, "{name} 同一帧两次采样不一致");
            }
        }
        checked += 1;
    }
    assert!(checked >= SAMPLE / 3, "样本过少：{checked}");
}
