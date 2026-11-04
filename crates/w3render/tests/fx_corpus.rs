//! R5 真语料验收：粒子（PRE2）/ 飘带（RIBB）/ 事件对象（EVTS）。
//!
//! 依赖 `testdata/WarcraftIIIFrozenThrone`（不入库）；缺失时跳过。
//! 断言选「可机器判定」的四条：
//! 1. 全量模型零解析失败（R5 三块新增了失败模式，不是 R0 扫过的免死金牌）
//! 2. 覆盖面数量级对得上全量探针（PRE2 >1100 / RIBB >100 / EVTS >900 模型）
//! 3. 发射器静态值域合法（textureId 全在 TEXS 册内——布局错的活证）
//! 4. 特效真的画得出来：粒子/飘带数 > 0、开关差分、同帧逐位确定

use std::path::Path;

use w3assets::mdx::Mdx;
use w3mpq::Archive;
use w3render::model::{render_static, ModelTexture, Options};

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

fn open(name: &str) -> Option<Archive> {
    Archive::open(Path::new(GAME).join(name)).ok()
}

/// 三档级联里的全部 .mdx
fn all_models(arcs: &[Archive]) -> Vec<(String, Vec<u8>)> {
    let mut names: Vec<String> = Vec::new();
    for arc in arcs {
        for n in arc.file_names() {
            let l = n.to_ascii_lowercase();
            if l.ends_with(".mdx") && !names.contains(&n) {
                names.push(n);
            }
        }
    }
    names.sort();
    names
        .iter()
        .filter_map(|n| {
            arcs.iter()
                .rev()
                .find_map(|a| a.read(n).ok())
                .map(|b| (n.clone(), b))
        })
        .collect()
}

#[test]
fn r5_parse_sweep_all_models() {
    let arcs: Vec<Archive> = ["war3.mpq", "War3x.mpq", "War3Patch.mpq"]
        .iter()
        .filter_map(|f| open(f))
        .collect();
    if arcs.is_empty() {
        eprintln!("跳过：无安装目录语料");
        return;
    }
    let models = all_models(&arcs);
    assert!(
        models.len() > 3000,
        "语料在，却只有 {} 个模型",
        models.len()
    );

    let (mut with_pre2, mut with_ribb, mut with_evts) = (0usize, 0usize, 0usize);
    let (mut emitters, mut ribbons, mut events) = (0usize, 0usize, 0usize);
    let mut tex_oob: Vec<String> = Vec::new();
    for (name, data) in &models {
        let mdx = Mdx::parse(data).unwrap_or_else(|e| panic!("{name} 解析失败：{e}"));
        if !mdx.particles.is_empty() {
            with_pre2 += 1;
            emitters += mdx.particles.len();
            for e in &mdx.particles {
                if e.texture_id < 0 || e.texture_id as usize >= mdx.textures.len() {
                    tex_oob.push(format!("{name}: {}", e.base.name));
                }
            }
        }
        if !mdx.ribbons.is_empty() {
            with_ribb += 1;
            ribbons += mdx.ribbons.len();
        }
        if !mdx.events.is_empty() {
            with_evts += 1;
            events += mdx.events.len();
        }
    }
    // 全量探针（2026-11-04）：PRE2 1145 / RIBB 153 / EVTS 973 模型，8354 对象
    assert!(with_pre2 > 1100, "带 PRE2 的模型只有 {with_pre2}");
    assert!(with_ribb > 100, "带 RIBB 的模型只有 {with_ribb}");
    assert!(with_evts > 900, "带 EVTS 的模型只有 {with_evts}");
    assert!(
        emitters > 3000 && ribbons > 100 && events > 3000,
        "对象量级异常"
    );
    assert!(
        tex_oob.is_empty(),
        "发射器 textureId 越界 {} 条（首：{}）",
        tex_oob.len(),
        tex_oob.first().unwrap_or(&String::new())
    );
}

/// 解模型贴图（与 model_corpus 同款；fx 走同一张 TEXS 表）
fn decode_textures(mdx: &Mdx, arcs: &[Archive]) -> Vec<Option<ModelTexture>> {
    let read =
        |path: &str| -> Option<Vec<u8>> { arcs.iter().rev().find_map(|a| a.read(path).ok()) };
    let mut out = Vec::with_capacity(mdx.textures.len());
    for t in &mdx.textures {
        let path = match t.replaceable_id {
            1 => Some("ReplaceableTextures\\TeamColor\\TeamColor00.blp".to_string()),
            2 => Some("Textures\\TeamGlow00.blp".to_string()),
            _ if t.path.is_empty() => None,
            _ => Some(t.path.clone()),
        };
        let img = path.and_then(|p| read(&p)).and_then(|raw| {
            let blp = w3formats::blp::Blp::parse(&raw).ok()?;
            let tex = blp.decode(0).ok()?;
            Some(ModelTexture::new(tex.width, tex.height, tex.rgba))
        });
        out.push(img);
    }
    out
}

fn render_named(
    arcs: &[Archive],
    name: &str,
    sequence: Option<&str>,
    time: f32,
    fx: bool,
) -> (w3render::Raster, w3render::model::Stats) {
    let data = arcs
        .iter()
        .rev()
        .find_map(|a| a.read(name).ok())
        .unwrap_or_else(|| panic!("读不到 {name}"));
    let mdx = Mdx::parse(&data).unwrap_or_else(|e| panic!("{name} 解析失败：{e}"));
    let textures = decode_textures(&mdx, arcs);
    let frame = sequence.map(|want| {
        let seq = mdx
            .sequence(want)
            .unwrap_or_else(|| panic!("{name} 没有序列 {want}"));
        seq.start as f32 + seq.duration_ms().max(1) as f32 * time.clamp(0.0, 1.0)
    });
    let opts = Options {
        width: 128,
        height: 128,
        frame,
        fx,
        ..Options::default()
    };
    render_static(&mdx, &textures, &opts)
}

#[test]
fn r5_particles_render_and_toggle_and_determinism() {
    let arcs: Vec<Archive> = ["war3.mpq", "War3x.mpq", "War3Patch.mpq"]
        .iter()
        .filter_map(|f| open(f))
        .collect();
    if arcs.is_empty() {
        eprintln!("跳过：无安装目录语料");
        return;
    }
    let name = "Abilities\\Spells\\Items\\AIam\\AIamTarget.mdx";
    // Birth 20% 处在发射器可见窗内（KP2V 33..833ms）
    let (a, sa) = render_named(&arcs, name, Some("Birth"), 0.3, true);
    assert!(sa.fx_particles > 0, "粒子一面都没画：{sa:?}");
    // 对照：关掉特效图必须不同
    let (b, sb) = render_named(&arcs, name, Some("Birth"), 0.3, false);
    assert_eq!(sb.fx_particles, 0);
    assert_ne!(a.rgba, b.rgba, "--no-fx 与开着特效的图完全相同，特效没画上");
    // 确定性：同帧两次采样逐位相同
    let (c, _) = render_named(&arcs, name, Some("Birth"), 0.3, true);
    assert_eq!(a.rgba, c.rgba, "特效采样不是纯函数");
}

#[test]
fn r5_ribbon_renders_on_attack_frame() {
    let arcs: Vec<Archive> = ["war3.mpq", "War3x.mpq", "War3Patch.mpq"]
        .iter()
        .filter_map(|f| open(f))
        .collect();
    if arcs.is_empty() {
        eprintln!("跳过：无安装目录语料");
        return;
    }
    let name = "Units\\Human\\HeroPaladin\\HeroPaladin.mdx";
    let (_, s) = render_named(&arcs, name, Some("Attack - 1"), 0.5, true);
    assert!(s.fx_ribbons > 0, "攻击帧一条飘带都没画：{s:?}");
    // 绑定姿势（无帧号）：飘带没有运动历史，应整体跳过且不 panic
    let (_, sb) = render_named(&arcs, name, None, 0.0, true);
    assert_eq!(sb.fx_ribbons, 0);
}

/// R5.1 尾粒子 + UV 集动画（真语料）：ArchnathidGreen 是双锚点（纯尾发射器
/// + start≠end 的 UV 动画发射器都在）。可见窗不确定就确定性扫描几个帧位，
/// 命中后锁「画得出、开关差分、逐位确定」三件
#[test]
fn r51_tail_and_uv_anim_emitters_draw() {
    let arcs: Vec<Archive> = ["war3.mpq", "War3x.mpq", "War3Patch.mpq"]
        .iter()
        .filter_map(|f| open(f))
        .collect();
    if arcs.is_empty() {
        eprintln!("跳过：无安装目录语料");
        return;
    }
    let name = r"Units\Creeps\ArchnathidGreen\ArchnathidGreen.mdx";
    let mut hit: Option<(String, f32, w3render::model::Stats)> = None;
    for seq in ["Stand", "Attack", "Walk", "Spell"] {
        for t in [0.1f32, 0.3, 0.5, 0.7, 0.9] {
            let (_, s) = render_named(&arcs, name, Some(seq), t, true);
            if s.fx_particles > 0 {
                hit = Some((seq.to_string(), t, s));
                break;
            }
        }
        if hit.is_some() {
            break;
        }
    }
    let Some((seq, t, s)) = hit else {
        panic!("四个序列 × 五个帧位一面特效都没画——尾粒子/UV 动画链路断了");
    };
    eprintln!("命中帧 {seq}@{t}：{:?} 面", s.fx_particles);
    let (a, sa) = render_named(&arcs, name, Some(&seq), t, true);
    let (b, sb) = render_named(&arcs, name, Some(&seq), t, false);
    assert_eq!(sa.fx_particles, s.fx_particles);
    assert_eq!(sb.fx_particles, 0);
    assert_ne!(a.rgba, b.rgba, "开关差分图相同——尾粒子没画上");
    let (c, _) = render_named(&arcs, name, Some(&seq), t, true);
    assert_eq!(a.rgba, c.rgba, "同帧两次采样不同——非确定");
}
