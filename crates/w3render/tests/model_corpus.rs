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
        let painted = img
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| **p != bg)
            .count();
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

/// `Billboard`（`0x8`）必须在真模型上让面片转向镜头。
///
/// 战3 的特效面片（火焰、烟、法术光）都是**一块四边形**：不转向的话，相机
/// 转到侧面就只剩一条线——画面上"东西没了"，但不是丢几何，是朝向错了。
/// 判据用**投影面积随方位角的稳定度**（八个方位角里最小面积 / 最大面积）：
/// 正对镜头时是 1，侧看趋近 0；乘不乘取景缩放都不影响这个比值。
///
/// 只统计"4 顶点单四边形 + 只绑这一根骨骼"的样本：环、墙、交叉面片这类
/// 几何即使转了，包围盒面积也不该稳定，作为判据会误报。
#[test]
fn billboard_cards_face_the_camera() {
    let Ok(arc) = Archive::open(Path::new(GAME).join("war3.mpq")) else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    let mut names: Vec<String> = arc
        .file_names()
        .into_iter()
        .filter(|n| n.to_ascii_lowercase().ends_with(".mdx"))
        .collect();
    names.sort();

    // 80 个样本足够看出"整类行为"；按步长跨过整份文件表，避免样本全落在
    // 排在最前的 `Abilities\`（导弹/法术）而漏掉单位与装饰物
    const MAX_SAMPLES: usize = 80;
    let step = (names.len() / 1200).max(1);
    let mut rows: Vec<(String, f32, f32)> = Vec::new();
    for name in names.iter().step_by(step) {
        let Ok(bytes) = arc.read(name) else { continue };
        let Ok(mdx) = Mdx::parse(&bytes) else {
            continue;
        };
        for (ni, node) in mdx.nodes.iter().enumerate() {
            if node.flags & w3assets::mdx::node::flags::BILLBOARDED == 0 {
                continue;
            }
            for (gi, g) in mdx.geosets.iter().enumerate() {
                if g.vertices.len() != 4 || g.faces.len() != 6 || !bound_to_one_bone(g, ni) {
                    continue;
                }
                let off = card_stability(&mdx, g, false);
                let on = card_stability(&mdx, g, true);
                rows.push((format!("{name} g{gi} n{ni}"), off, on));
            }
        }
    }
    // 命中多于配额时等距抽稀，而不是"取前 80 个"——文件表是按名字排的，
    // 取前面会清一色是 `Abilities\` 里的导弹
    let stride = rows.len().div_ceil(MAX_SAMPLES).max(1);
    let rows: Vec<(String, f32, f32)> = rows.into_iter().step_by(stride).collect();

    assert!(rows.len() >= 40, "样本过少：{}", rows.len());
    let median = |ix: usize| {
        let mut v: Vec<f32> = rows
            .iter()
            .map(|r| if ix == 1 { r.1 } else { r.2 })
            .collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        v[v.len() / 2]
    };
    let (off, on) = (median(1), median(2));
    let worse = rows.iter().filter(|r| r.2 + 0.05 < r.1).count();

    assert!(
        off < 0.3,
        "关掉 billboard 时面片的中位稳定度是 {off:.2}（应接近 0，说明样本确实是平躺的面片）"
    );
    assert!(
        on > 0.9,
        "打开 billboard 后中位稳定度只有 {on:.2}——面片没真正转向镜头"
    );
    assert!(
        worse == 0,
        "{worse} 个面片开了 billboard 反而更不稳定：{:?}",
        rows.iter()
            .filter(|r| r.2 + 0.05 < r.1)
            .take(3)
            .collect::<Vec<_>>()
    );
}

/// 网格里有没有"只绑这一根骨骼"的矩阵组
fn bound_to_one_bone(g: &w3assets::mdx::Geoset, node_ix: usize) -> bool {
    let mut at = 0usize;
    for &cnt in &g.matrix_groups {
        if let Some(ixs) = g.matrix_indices.get(at..at + cnt as usize) {
            if ixs.len() == 1 && ixs[0] as usize == node_ix {
                return true;
            }
        }
        at += cnt as usize;
    }
    false
}

/// 与 `w3render::model` 的视图同一套约定（yaw 绕 Z，pitch 抬起）
// 测试脚手架用 cos/sin 造方位角；确定性禁令管的是模拟（ARCHITECTURE §5.5），不管这里
#[allow(clippy::disallowed_methods)]
fn view_camera(yaw_deg: f32) -> w3render::model::Camera {
    let yaw = yaw_deg.to_radians();
    let fwd = [-yaw.cos(), yaw.sin(), 0.0];
    let right = [yaw.sin(), yaw.cos(), 0.0];
    w3render::model::Camera {
        right,
        up: [0.0, 0.0, 1.0],
        fwd,
    }
}

/// 一块面片在八个方位角下的投影面积稳定度（最小 / 最大）
fn card_stability(mdx: &Mdx, g: &w3assets::mdx::Geoset, billboard: bool) -> f32 {
    let mut lo = f32::INFINITY;
    let mut hi: f32 = 0.0;
    for yaw in [0.0f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
        let cam = view_camera(yaw);
        let pose = w3render::model::Pose::sample_with(mdx, 0.0, billboard.then_some(cam));
        let sk = w3render::model::skin(g, &pose);
        let mut a = [f32::INFINITY; 2];
        let mut b = [f32::NEG_INFINITY; 2];
        for p in &sk.positions {
            let sx = p[0] * cam.right[0] + p[1] * cam.right[1] + p[2] * cam.right[2];
            let sy = p[0] * cam.up[0] + p[1] * cam.up[1] + p[2] * cam.up[2];
            a[0] = a[0].min(sx);
            a[1] = a[1].min(sy);
            b[0] = b[0].max(sx);
            b[1] = b[1].max(sy);
        }
        let area = (b[0] - a[0]).max(0.0) * (b[1] - a[1]).max(0.0);
        lo = lo.min(area);
        hi = hi.max(area);
    }
    if hi <= 1e-9 {
        1.0
    } else {
        lo / hi
    }
}

/// 动作档 → 序列的解析率（R3.2）。
///
/// 这条断言要回答的是：「服务器只发四个动作码，真模型认不认账」。
/// 战3 的序列名是美术随手起的（`Spell` / `Spell Throw` / `Attack - 1` /
/// `Stand - 2`），回退链少一条就会有整族单位在某个动作上僵在原地。
///
/// 判据用**覆盖率**而不是逐模型清单：3 286 个模型里总有野怪少了某条序列，
/// 但"站着不动"必须是全体可解的——那是所有单位任何时刻的兜底。
#[test]
fn action_sequences_resolve_across_the_whole_corpus() {
    use w3render::scene::model::{pick_in, Act};

    let Ok(arc) = Archive::open(Path::new(GAME).join("war3.mpq")) else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    let extra = Archive::open(Path::new(GAME).join("War3x.mpq")).ok();

    // 单位模型散在两个归档里：RoC 的在 war3.mpq、TFT 的在 War3x.mpq
    let mut names: Vec<String> = arc.file_names();
    if let Some(x) = &extra {
        names.extend(x.file_names());
    }
    names.sort();
    names.dedup();

    let mut total = 0usize;
    let mut with_seqs = 0usize;
    let mut hit = [0usize; 4];
    // 解不出 Stand 的模型全名（下面按白名单锁死）
    let mut no_stand: Vec<String> = Vec::new();
    for name in &names {
        let l = name.to_ascii_lowercase();
        if !(l.starts_with("units\\") && l.ends_with(".mdx")) {
            continue;
        }
        // 头像模型只有 Portrait 序列，永不上战场——它们不进这条口径
        if l.contains("_portrait") {
            continue;
        }
        let bytes =
            read_any(&arc, extra.as_ref(), name).unwrap_or_else(|| panic!("读 {name} 失败"));
        let mdx = Mdx::parse(&bytes).unwrap_or_else(|e| panic!("{name} 解析失败：{e}"));
        total += 1;
        if mdx.sequences.is_empty() {
            continue;
        }
        with_seqs += 1;
        if pick_in(&mdx.sequences, Act::Stand).is_none() {
            no_stand.push(name.rsplit('\\').next().unwrap_or(name).to_string());
        }
        for (i, act) in [Act::Stand, Act::Walk, Act::Attack, Act::Cast]
            .into_iter()
            .enumerate()
        {
            if pick_in(&mdx.sequences, act).is_some() {
                hit[i] += 1;
            }
        }
    }
    // units\ 下 743 个模型里，去掉 326 个头像模型还剩 397 个上战场的
    assert!(
        with_seqs > 380,
        "语料只有 {with_seqs} 个带序列的模型，样本不足"
    );
    let pct = |n: usize| 100.0 * n as f64 / with_seqs as f64;
    eprintln!(
        "语料 {total} 个模型 / {with_seqs} 个带序列：Stand {:.1}% Walk {:.1}% Attack {:.1}% Cast {:.1}%",
        pct(hit[0]),
        pct(hit[1]),
        pct(hit[2]),
        pct(hit[3])
    );
    // 解不出 Stand 的只能是"永不站在战场上"的特型模型：召唤出生/爆炸特效、
    // 蝗虫群（只有 Walk/Death）。名单锁死——真有战斗单位丢了 Stand，这里会红
    no_stand.sort();
    assert_eq!(
        no_stand,
        [
            "AbominationExplosion.mdx",
            "InfernalBirth.mdx",
            "T_AbominationExplosion.mdx",
            "WispExplode.mdx",
            "locust.mdx",
        ],
        "站立的兜底能力变了：新增的这几个模型如果真是战斗单位，得补进回退链"
    );
    assert!(pct(hit[1]) > 98.0, "Walk 覆盖率只有 {:.1}%", pct(hit[1]));
    assert!(pct(hit[2]) > 98.0, "Attack 覆盖率只有 {:.1}%", pct(hit[2]));
    // Cast 靠"退到 Stand"兜底，所以它的覆盖率应当与 Stand 完全一致
    assert_eq!(hit[3], hit[0], "施法兜底断链");
}
