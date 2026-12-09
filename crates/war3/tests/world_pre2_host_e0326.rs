//! E-0326 增补二 消费验收：对局世界模型 PRE2 每实体宿主与已应用偏好
//! （PRE2-HOST-W 写码窗，2026-12-09；零 REA job、零 War3.exe 启动／attach）。
//!
//! 证据契约（`docs/evidence/e0326.md` 增补二 事实⑧–⑪＋写码窗接口表；交叉
//! E-0235/E-0272 刀二/E-0127/E-0175/E-0289/E-0326 增补一⑥⑦）：
//!
//! 1. **事实⑧**：管理器（doc+0x18）只读记录带；渲染对象自持 holder
//!    `+0xe4{cap,+4 count,+8 array}`，每调用新分配 ⇒ 同一 MDX 多实体共享模板而
//!    发射器状态（PRNG／发射累计器／粒子池）逐实体独立——h2 锁「共享模板＋互不渗漏」。
//! 2. **事实⑨**：holder 计数失配 → `FUN_6f135340` `min(旧,新)` 指针搬运（保留旧
//!    前缀），记录数 0 → 三清零空支（零发射器零绘制）——h4/h5 锁前缀保留与清空。
//! 3. **事实⑩**：帧更新走查器 case5（`0x6f77dc56`）＝PRE2 步进分支，dt 自
//!    `[ctx0+0x9c]+idx*0x8c+0x88` 带读出；**写站未闭（沿留⑥）**⇒ 生产帧不接线，
//!    本套件一律以**显式 dt 向量**检验（h7 生产帧零批／h8 显式步进到达像素）。
//! 4. **事实⑪ / 增补一⑥⑦**：密度三值分立——已应用档 `0→0.25f`/`1→0.50f`/
//!    `2→0.90f`/其余`→1.0f`，从未应用＝上电 `1.0f`——h6 锁四档位型与继承。
//!
//! 真档锚（`Q5_anchor_*`，`evidence/summaries/e0326w-pre2-host.txt`）：
//! `Units/Creeps/Archnathid/Archnathid.mdx`（War3x.mpq，200355B，1 PRE2 节 6 条
//! 记录）——h1 逐字段对拍（摘要**机械解析**，不手抄）。
//!
//! 语料缺席（`testdata/` 四 MPQ）或 WARP 缺席＝相关用例 skip-with-reason 早退。
//! 本套件**不**声明生产绘制闭环：PRE2 纹理精确施加站（沿留⑦）未闭，h7 只验
//! 宿主挂载与零批观察面，h8 只以显式合成模板＋显式相机验证帧内发射面。

use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use war3::entity_store::DooFamilyBands;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::objdb::{EffectChain, UnitObjDb};
use war3::render::frame3d::{
    Frame3d, ModelSlot, RenderFrame, TerrainLayer, WorldModelDraw, WorldModels,
};
use war3::render::frameui::DrawList;
use war3::render::game_frame::ModelFace;
use war3::render::model3d::{
    look_at_d3d_z_up, mat_mul, ndc_z_unit_range, perspective_e0295, Mat4, Model3dRenderer,
    ModelMesh, SceneCamera, TexturePayload,
};
use war3::render::particle2::{
    Particle2Desc, Particle2FilterMode, Particle2HeadOrTail, Particle2Segment,
};
use war3::render::particle2_host::{HostEntry, HostSyncAudit, Pre2Template, WorldParticleHosts};
use war3::render::wgpu;
use war3::render::world_scene::{WorldModelsGpu, WorldScene};
use war3::world_entities::EntityId;
use war3::world_entry::WorldEntryChain;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const SUMMARY: &str = "evidence/summaries/e0326w-pre2-host.txt";
/// 真档锚路径（摘要 `Q5_anchor_path` 同串；MPQ 名用反斜杠，`read_effective`
/// 不做分隔符归一）。
const ANCHOR_MDL: &str = "Units\\Creeps\\Archnathid\\Archnathid.mdx";
const ANCHOR_RECORDS: usize = 6;
/// 帧目标尺寸（离屏验证面；Rgba8Unorm，行距 256B 已对齐）。
const SHOT: u32 = 64;
const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.05,
    g: 0.07,
    b: 0.11,
    a: 1.0,
};

// ───────────────────────── 摘要装载与解析 ─────────────────────────

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn summary() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        let path = repo_root().join(SUMMARY);
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {SUMMARY}: {e}"));
        String::from_utf8(bytes).unwrap_or_else(|e| panic!("utf8 {SUMMARY}: {e}"))
    })
}

/// 以 `PASS <tag> ` 起首的摘要行（本摘要格式：`PASS tag k=v …`）。
fn pass_line(tag: &str) -> &'static str {
    let prefix = format!("PASS {tag} ");
    summary()
        .lines()
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("摘要缺行 {prefix:?}"))
}

/// `key=value` 取值（空格分隔 token 域）。
fn kv<'a>(line: &'a str, key: &str) -> &'a str {
    let pat = format!("{key}=");
    line.split_whitespace()
        .find_map(|t| t.strip_prefix(&pat))
        .unwrap_or_else(|| panic!("摘要行缺 {key}=：{line}"))
}

/// 浮点对拍（摘要为 6 位有效数字文本 ⇒ 相对 1e-5 容差）。
fn approx(got: f32, want: &str, ctx: &str) {
    let w: f64 = want
        .parse()
        .unwrap_or_else(|e| panic!("{ctx}: 摘要值 {want:?} 非数：{e}"));
    let g = got as f64;
    let tol = 1e-5 * w.abs().max(1.0);
    assert!(
        (g - w).abs() <= tol,
        "{ctx}: 实现 {got} ≠ 摘要 {want}（容差 {tol}）"
    );
}

fn u32_of(line: &str, key: &str, radix: u32) -> u32 {
    let raw = kv(line, key);
    u32::from_str_radix(raw, radix).unwrap_or_else(|e| panic!("{key}={raw}: {e}"))
}

// ───────────────────────── 语料／设备小工具 ─────────────────────────

fn corpus_ready() -> bool {
    let root = Path::new(INSTALL);
    ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"]
        .iter()
        .all(|f| root.join(f).is_file())
}

fn chain_reader(chain: &mut EffectChain) -> impl FnMut(&str) -> io::Result<Vec<u8>> + '_ {
    move |p: &str| {
        chain
            .read_effective(p.as_bytes())
            .map(|h| h.bytes)
            .ok_or_else(|| io::Error::other(format!("档内 miss: {p}")))
    }
}

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match war3::render::pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let info = adapter.get_info();
            assert_eq!(
                info.device_type,
                wgpu::DeviceType::Cpu,
                "无头验收要求软件适配器，枚举到 {info:?}"
            );
            let (device, queue) = war3::render::pollster::block_on(
                adapter.request_device(&wgpu::DeviceDescriptor::default()),
            )
            .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("skip-with-reason: WARP 适配器不可得（{e:?}）");
            None
        }
    }
}

fn booty_map_file(tag: &str) -> PathBuf {
    let src = Path::new(INSTALL).join("war3.mpq");
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("pre2host_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

// ───────────────────────── 合成模板／向量 ─────────────────────────

fn identity() -> Mat4 {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

fn white_tex() -> TexturePayload {
    TexturePayload {
        width: 1,
        height: 1,
        rgba: vec![255, 255, 255, 255],
    }
}

fn segment() -> Particle2Segment {
    Particle2Segment::new(0.0, 0.5, 1, [255; 4], [255; 4], 1.0, 1.0, (0, 0), (0, 0))
}

/// 合成记录（`node_object_id`＝序号，供前缀身份核对；`rate` 决定发射量）。
fn desc(idx: usize, rate: f32) -> Particle2Desc {
    Particle2Desc {
        node_name: format!("P2{idx}"),
        node_object_id: idx as u32,
        pivot: [0.0; 3],
        speed: 10.0,
        variation: 0.0,
        latitude_deg: 0.0,
        gravity: 0.0,
        lifespan: 1.0,
        emission_rate: rate,
        width: 80.0,
        length: 80.0,
        filter_mode: Particle2FilterMode::Blend,
        rows: 1,
        cols: 1,
        head_or_tail: Particle2HeadOrTail::Head,
        tail_length: 0.0,
        mid_time: 0.5,
        segments: [segment(), segment()],
        texture_id: 0,
        texture_slot: Some(0),
        texture_wrap: 0,
        squirt: false,
        priority_plane: 0,
        unshaded: true,
        sort_far_z: false,
        line_emitter: false,
        unfogged: true,
        model_space: false,
        xy_quad: false,
        track_variation: None,
        track_latitude: None,
        track_emission_rate: None,
        track_gravity: None,
        track_length: None,
        track_speed: None,
        track_width: None,
        track_visibility: None,
    }
}

/// 合成共享模板（`rates[i]`＝第 i 条记录发射率；单张贴图载荷）。
fn template(rates: &[f32]) -> Pre2Template {
    Pre2Template {
        descs: rates.iter().enumerate().map(|(i, r)| desc(i, *r)).collect(),
        texture_paths: vec!["ReplaceableTextures\\Particles\\Particle.blp".into()],
        sequences: Vec::new(),
        global_durs: Vec::new(),
        textures: vec![white_tex()],
        tex_failed: Vec::new(),
    }
}

fn entry<'a>(
    entity: EntityId,
    model: usize,
    visible: bool,
    template: Option<&'a Pre2Template>,
) -> HostEntry<'a> {
    HostEntry {
        entity,
        model,
        renderer: 0,
        visible,
        placement: Some(identity()),
        template,
    }
}

fn sync(
    hosts: &mut WorldParticleHosts,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    proj: Mat4,
    entries: &[HostEntry<'_>],
) -> HostSyncAudit {
    hosts.sync(
        device,
        queue,
        wgpu::TextureFormat::Rgba8Unorm,
        proj,
        entries,
    )
}

/// 一帧离屏读回（世界模型层：渲染器＋清单＋粒子宿主）。
struct Shot {
    pixels: Vec<u8>,
    batches: usize,
    instances: u32,
}

#[allow(clippy::too_many_arguments)]
fn shot(
    f3d: &mut Frame3d,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view: &wgpu::TextureView,
    renderers: &mut [Model3dRenderer],
    draws: &[WorldModelDraw],
    view_proj: Mat4,
    particles: Option<&mut WorldParticleHosts>,
) -> Shot {
    let hud = DrawList::default();
    let frame = RenderFrame {
        terrain: TerrainLayer::None,
        model: ModelSlot::Absent,
        world_models: Some(WorldModels {
            renderers,
            draws,
            view_proj,
            anim_ms: None,
            particles,
        }),
        model_anim_ms: None,
        hud: &hud,
        hud_textures: &[],
        camera: None,
        splats: None,
    };
    let (encoder, outcome) = f3d
        .encode_frame(device, queue, view, frame, CLEAR)
        .expect("帧编码");
    let target = view.texture();
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("pre2host-readback"),
        size: (SHOT * SHOT * 4) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = encoder;
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(SHOT * 4),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: SHOT,
            height: SHOT,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(enc.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| ());
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("WARP poll");
    let data = slice.get_mapped_range().expect("读回映射");
    let pixels = data.to_vec();
    drop(data);
    readback.unmap();
    Shot {
        pixels,
        batches: outcome.world_particle_batches,
        instances: outcome.world_model_instances,
    }
}

fn make_target(device: &wgpu::Device) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("pre2host-target"),
        size: wgpu::Extent3d {
            width: SHOT,
            height: SHOT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
}

/// 非清屏像素数（相对基线帧逐像素比较）。
fn lit(base: &[u8], shot: &[u8]) -> usize {
    base.chunks_exact(4)
        .zip(shot.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count()
}

// ═══════════════════════════
// h1 真档六条 PRE2 字段
// ═══════════════════════════

#[test]
fn h1_anchor_archnathid_six_records_match_summary() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let mut chain = EffectChain::open(Path::new(INSTALL)).expect("生效链打开");
    let face = ModelFace::from_reader(chain_reader(&mut chain), ANCHOR_MDL).expect("锚模型装载");
    let tpl =
        Pre2Template::from_model(&face.model, chain_reader(&mut chain)).expect("锚有 PRE2 节");
    assert_eq!(tpl.record_count(), ANCHOR_RECORDS, "锚记录数");
    assert_eq!(
        face.model.particle_emitters2.len(),
        ANCHOR_RECORDS,
        "解析面节内记录数"
    );
    for (i, d) in tpl.descs.iter().enumerate() {
        let line = pass_line(&format!("Q5_anchor_rec{i}"));
        let ctx = |k: &str| format!("rec{i}.{k}");
        assert_eq!(d.node_name, kv(line, "name"), "{}", ctx("name"));
        assert_eq!(d.node_object_id, u32_of(line, "oid", 16), "{}", ctx("oid"));
        approx(d.speed, kv(line, "speed"), &ctx("speed"));
        approx(d.variation, kv(line, "var"), &ctx("var"));
        approx(d.latitude_deg, kv(line, "lat"), &ctx("lat"));
        approx(d.gravity, kv(line, "grav"), &ctx("grav"));
        approx(d.lifespan, kv(line, "life"), &ctx("life"));
        approx(d.emission_rate, kv(line, "rate"), &ctx("rate"));
        approx(d.width, kv(line, "w"), &ctx("w"));
        approx(d.length, kv(line, "l"), &ctx("l"));
        assert_eq!(
            d.filter_mode as u32,
            kv(line, "fm").parse::<u32>().expect("fm"),
            "{}",
            ctx("fm")
        );
        assert_eq!(d.rows, kv(line, "rows").parse::<u32>().expect("rows"));
        assert_eq!(d.cols, kv(line, "cols").parse::<u32>().expect("cols"));
        assert_eq!(
            d.head_or_tail as u32,
            kv(line, "ht").parse::<u32>().expect("ht"),
            "{}",
            ctx("ht")
        );
        approx(d.tail_length, kv(line, "tl"), &ctx("tl"));
        approx(d.mid_time, kv(line, "t"), &ctx("t"));
        // 节点旗标字节 → 六个 PRE2 旗位（E-0326 事实② 解码面）。
        let flags = u32_of(line, "flags", 16);
        assert_eq!(d.unshaded, flags & 0x0000_8000 != 0, "{}", ctx("flags.8k"));
        assert_eq!(
            d.sort_far_z,
            flags & 0x0001_0000 != 0,
            "{}",
            ctx("flags.1w")
        );
        assert_eq!(
            d.line_emitter,
            flags & 0x0002_0000 != 0,
            "{}",
            ctx("flags.2w")
        );
        assert_eq!(d.unfogged, flags & 0x0004_0000 != 0, "{}", ctx("flags.4w"));
        assert_eq!(
            d.model_space,
            flags & 0x0008_0000 != 0,
            "{}",
            ctx("flags.8w")
        );
        assert_eq!(d.xy_quad, flags & 0x0010_0000 != 0, "{}", ctx("flags.10w"));
    }
    // 摘要 `sq=[…]` 为**钳前**原始 cell 域：`rows×cols=1` 时 `>max_cells` 被
    // `clamp_uv` 归零（E-0322 C1 同源），故此处只锁钳后结局（0,0）不冒充原值。
    for d in &tpl.descs {
        assert_eq!((d.segments[0].head_start, d.segments[0].head_end), (0, 0));
    }
}

// ═══════════════════════════
// h2 双实体共享模板、状态互不渗漏
// ═══════════════════════════

#[test]
fn h2_two_entities_share_template_but_not_state() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let tpl = template(&[100.0, 200.0]);
    let a = EntityId::new(9001);
    let b = EntityId::new(9002);
    let mut hosts = WorldParticleHosts::new();
    let audit = sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[entry(a, 0, true, Some(&tpl)), entry(b, 0, true, Some(&tpl))],
    );
    assert_eq!((audit.created, audit.rebuilt, audit.cleared), (2, 0, 0));
    assert_eq!(hosts.host_count(), 2);
    assert_eq!(hosts.model_of(a), Some(0));
    assert_eq!(hosts.model_of(b), Some(0), "同模型下标＝共享只读模板");
    assert_eq!(hosts.emitter_count_of(a), Some(2));
    assert_eq!(hosts.emitter_count_of(b), Some(2));

    // 只推进 A：B 的池/累计器必须仍为零（holder 逐实体自持）。
    for _ in 0..3 {
        assert!(hosts.step_entity_placed(a, 0.1));
    }
    let alive_a = hosts.alive_of(a).expect("A 在场");
    assert_eq!(alive_a, 90, "A＝(10+20)×3 步");
    assert_eq!(hosts.alive_of(b), Some(0), "B 未被步进＝零粒子");
    assert_eq!(hosts.emitter_alive_of(b), Some(vec![0, 0]));
    let pos_a = hosts.positions_of(a).expect("A 位置");
    assert_eq!(pos_a.len(), alive_a);

    // 推进 B 同等步数：B 的 PRNG 盐（实体身份）与 A 不同 ⇒ 位置序列不相等。
    for _ in 0..3 {
        assert!(hosts.step_entity_placed(b, 0.1));
    }
    assert_eq!(hosts.alive_of(a), Some(alive_a), "B 步进不改 A 累计");
    assert_eq!(hosts.alive_of(b), Some(90));
    let pos_b = hosts.positions_of(b).expect("B 位置");
    assert_eq!(pos_b.len(), 90);
    assert_ne!(pos_a, pos_b, "同模板两实体 PRNG 独立（盐=实体身份）");
    assert_eq!(
        hosts.emitter_alive_of(a),
        Some(vec![30, 60]),
        "A 逐发射器池不被 B 影响"
    );
    assert_eq!(hosts.emitter_alive_of(b), Some(vec![30, 60]));
}

// ═══════════════════════════
// h3 清单刷新/重排/可见性不串
// ═══════════════════════════

#[test]
fn h3_refresh_reorder_and_visibility_keep_identity() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let tpl = template(&[100.0]);
    let a = EntityId::new(9101);
    let b = EntityId::new(9102);
    let mut hosts = WorldParticleHosts::new();
    sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[entry(a, 0, true, Some(&tpl)), entry(b, 0, true, Some(&tpl))],
    );
    hosts.step_entity_placed(a, 0.1);
    let pos_a = hosts.positions_of(a).expect("A 位置");
    assert_eq!(pos_a.len(), 10);

    // 重排（清单顺序反转）：只更新归属，不重建、不丢状态。
    let audit = sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[entry(b, 0, true, Some(&tpl)), entry(a, 0, true, Some(&tpl))],
    );
    assert_eq!(
        (
            audit.created,
            audit.rebuilt,
            audit.cleared,
            audit.removed,
            audit.retained
        ),
        (0, 0, 0, 0, 2),
        "重排＝原样保留"
    );
    assert_eq!(hosts.positions_of(a), Some(pos_a.clone()), "重排不串状态");
    assert_eq!(hosts.alive_of(b), Some(0));

    // 可见性刷新：A 隐藏 ⇒ 不绘制（批数为 0）、状态保留。
    let audit = sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[
            entry(b, 0, true, Some(&tpl)),
            entry(a, 0, false, Some(&tpl)),
        ],
    );
    assert_eq!(audit.retained, 2);
    assert_eq!(hosts.visible_of(a), Some(false));
    assert_eq!(hosts.visible_of(b), Some(true));
    hosts.upload(&identity(), &[]);
    assert_eq!(hosts.batch_count(), 0, "唯一有粒子的宿主不可见＝零批");
    assert_eq!(hosts.positions_of(a), Some(pos_a.clone()), "隐藏不改状态");

    // 恢复可见 ⇒ 同状态重新出批。
    sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[entry(a, 0, true, Some(&tpl)), entry(b, 0, true, Some(&tpl))],
    );
    hosts.upload(&identity(), &[]);
    assert!(hosts.batch_count() > 0, "恢复可见后出批");
    assert_eq!(hosts.positions_of(a), Some(pos_a));
}

// ═══════════════════════════
// h4 计数收缩/扩张保留前缀（FUN_6f135340）
// ═══════════════════════════

#[test]
fn h4_count_shrink_expand_preserves_prefix() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let tpl3 = template(&[100.0, 200.0, 300.0]);
    let tpl1 = template(&[100.0]);
    let e = EntityId::new(9201);
    let mut hosts = WorldParticleHosts::new();
    sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[entry(e, 0, true, Some(&tpl3))],
    );
    hosts.step_entity_placed(e, 0.1);
    let before = hosts.emitter_alive_of(e).expect("三发射器");
    assert_eq!(before, vec![10, 20, 30], "逐记录发射率生效");
    let pos_prefix = {
        let all = hosts.positions_of(e).expect("位置");
        all[..10].to_vec()
    };

    // 收缩 3→1：min(旧,新)=1，旧 [0] 状态（池/PRNG/累计器）原样搬运。
    let audit = sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[entry(e, 1, true, Some(&tpl1))],
    );
    assert_eq!(audit.rebuilt, 1, "换模＝按新模板重建");
    assert_eq!(hosts.model_of(e), Some(1));
    assert_eq!(hosts.emitter_count_of(e), Some(1));
    assert_eq!(hosts.emitter_alive_of(e), Some(vec![10]), "旧前缀保留");
    assert_eq!(
        hosts.positions_of(e).expect("位置")[..],
        pos_prefix[..],
        "前缀粒子位置逐位不变（非重建池）"
    );

    // 扩张 1→3：旧 [0] 仍保留，尾部新建（空池）。
    let audit = sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[entry(e, 2, true, Some(&tpl3))],
    );
    assert_eq!(audit.rebuilt, 1);
    assert_eq!(hosts.emitter_count_of(e), Some(3));
    assert_eq!(
        hosts.emitter_alive_of(e),
        Some(vec![10, 0, 0]),
        "前缀保留＋尾部新建（空池）"
    );
    assert_eq!(hosts.positions_of(e).expect("位置")[..], pos_prefix[..]);
}

// ═══════════════════════════
// h5 记录数 0 = 显式空支（三清零）
// ═══════════════════════════

#[test]
fn h5_no_pre2_clears_host() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let tpl = template(&[100.0]);
    let e = EntityId::new(9301);
    let fresh = EntityId::new(9302);
    let mut hosts = WorldParticleHosts::new();
    sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[entry(e, 0, true, Some(&tpl))],
    );
    hosts.step_entity_placed(e, 0.1);
    assert!(hosts.alive_of(e).unwrap() > 0);

    // 换到无 PRE2 记录模型（template=None）⇒ holder 释放＋零发射器零绘制。
    let audit = sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[entry(e, 1, true, None)],
    );
    assert_eq!(audit.cleared, 1, "记录数 0 走清空支");
    assert_eq!(audit.created, 0);
    assert_eq!(hosts.host_count(), 0);
    assert_eq!(hosts.emitter_count_of(e), None);
    assert_eq!(hosts.alive_of(e), None);
    hosts.upload(&identity(), &[]);
    assert_eq!(hosts.batch_count(), 0, "零发射器零批");

    // 从未建过 holder 且无模板：不落默认发射器（不猜不垫）。
    let audit = sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[entry(e, 1, true, None), entry(fresh, 1, true, None)],
    );
    assert_eq!((audit.created, audit.cleared), (0, 0));
    assert_eq!(hosts.host_count(), 0);
}

// ═══════════════════════════
// h6 已应用四档 vs 从未应用
// ═══════════════════════════

#[test]
fn h6_applied_density_tiers_and_never_applied() {
    use war3::prefs::{particles_scale, ParticlesAppliedInput, PARTICLE_DENSITY_UNAPPLIED_INIT};
    let Some((device, queue)) = warp_device() else {
        return;
    };
    // 入口输入两态分立（命令行直进对局：禁止以持久偏好冒充应用事件）。
    assert_eq!(
        ParticlesAppliedInput::NeverApplied.density().to_bits(),
        PARTICLE_DENSITY_UNAPPLIED_INIT.to_bits()
    );
    assert_eq!(ParticlesAppliedInput::NeverApplied.pref(), None);
    assert_eq!(ParticlesAppliedInput::NeverApplied.label(), "never-applied");
    for (tier, bits) in [
        (0, 0x3e80_0000u32),
        (1, 0x3f00_0000),
        (2, 0x3f66_6666),
        (3, 0x3f80_0000),
        (-1, 0x3f80_0000),
    ] {
        let got = ParticlesAppliedInput::Applied(tier);
        assert_eq!(got.density().to_bits(), bits, "tier {tier}");
        assert_eq!(got.density().to_bits(), particles_scale(tier).to_bits());
        assert_eq!(got.pref(), Some(tier));
        assert_eq!(got.label(), "applied");
    }

    let tpl = template(&[100.0]);
    let e = EntityId::new(9401);
    let mut hosts = WorldParticleHosts::new();
    sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[entry(e, 0, true, Some(&tpl))],
    );
    assert_eq!(hosts.applied_pref(), None, "从未应用");
    assert_eq!(
        hosts.density_of(e).map(f32::to_bits),
        Some(PARTICLE_DENSITY_UNAPPLIED_INIT.to_bits()),
        "从未应用＝上电 1.0f"
    );
    for (tier, want) in [(0i32, 0x3e80_0000u32), (1, 0x3f00_0000), (2, 0x3f66_6666)] {
        assert_eq!(hosts.apply_particles_pref(tier), 1, "作用于全部宿主");
        assert_eq!(hosts.applied_pref(), Some(tier));
        assert_eq!(
            hosts.density_of(e).map(f32::to_bits),
            Some(want),
            "tier {tier}"
        );
    }
    // 新建宿主继承已应用档（跨实体一致；值延续，不重放应用事件）。
    let late = EntityId::new(9402);
    sync(
        &mut hosts,
        &device,
        &queue,
        identity(),
        &[
            entry(e, 0, true, Some(&tpl)),
            entry(late, 0, true, Some(&tpl)),
        ],
    );
    assert_eq!(
        hosts.density_of(late).map(f32::to_bits),
        Some(0x3f66_6666),
        "新宿主继承 tier2"
    );

    // 发射量对拍：0.25f 档＝1.0f 档的 1/4（rate=100、dt=0.1 ⇒ 10 vs 2）。
    let mut full = WorldParticleHosts::new();
    sync(
        &mut full,
        &device,
        &queue,
        identity(),
        &[entry(e, 0, true, Some(&tpl))],
    );
    full.step_entity_placed(e, 0.1);
    assert_eq!(full.alive_of(e), Some(10), "未应用档全量");
    let mut low = WorldParticleHosts::new();
    sync(
        &mut low,
        &device,
        &queue,
        identity(),
        &[entry(e, 0, true, Some(&tpl))],
    );
    low.apply_particles_pref(0);
    low.step_entity_placed(e, 0.1);
    assert_eq!(low.alive_of(e), Some(2), "0.25f 档 = floor(0.25×100×0.1)");
}

// ═══════════════════════════
// h7 生产构建路径：宿主挂载＋帧零批（dt 未接线）
// ═══════════════════════════

#[test]
fn h7_scene_build_mounts_hosts_and_frame_batches_zero() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut chain = EffectChain::open(Path::new(INSTALL)).expect("生效链打开");
    let db = UnitObjDb::load(&mut chain).expect("单位库装载");
    let families = DooFamilyBands::load(&mut chain).expect("族带装载");
    let table = war3::render::entity_model_source::DestructableModelTable::from_band(
        families.destructable_band(),
    );
    let doodad_table =
        war3::render::entity_model_source::DoodadModelTable::from_band(families.doodad_band());
    let unit_table = war3::render::entity_model_source::UnitModelTable::from_band(
        db.unitui_band().expect("UnitUI 带"),
    );
    let tmp = booty_map_file("h7");
    let session =
        match war3::game_session::LoadSession::new(&tmp, war3::game_session::LoadPolicy::default())
            .run()
        {
            war3::game_session::StartOutcome::Started(s) => s,
            other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
        };
    let _ = std::fs::remove_file(&tmp);
    let mut entry_chain = WorldEntryChain::new(session, std::num::NonZeroUsize::new(2).unwrap(), 1);
    let prelude = entry_chain.assemble_prelude(&db, &families);
    let mut scene = WorldScene::from_prelude(
        prelude,
        &table,
        &doodad_table,
        &unit_table,
        None,
        chain_reader(&mut chain),
    );
    // 期望宿主集＝「实例→模型→共享模板」闭包（机械统计，不手抄）。
    let pre2_entities: Vec<EntityId> = scene
        .instances()
        .iter()
        .filter(|i| {
            i.model
                .is_some_and(|m| scene.models()[m].particles2.is_some())
        })
        .map(|i| i.entity)
        .collect();
    if pre2_entities.is_empty() {
        eprintln!("skip-with-reason: 语料场景无 PRE2 模型");
        return;
    }
    assert_eq!(
        scene.stats().models_with_pre2,
        scene
            .models()
            .iter()
            .filter(|m| m.particles2.is_some())
            .count(),
        "共享模板面计数＝场景统计"
    );
    // 只留一个可绘制实例（帧规模可控；宿主仍按实例全集对账）。目标须含至少
    // 一条连续发射记录（`squirt=false` ∧ `rate>0`——squirt 记录只在速率轨上升沿
    // 突发，无轨时永不发射，E-0322 事实③ 步进面）。
    let target = scene.instances().iter().find_map(|i| {
        let t = scene.models()[i.model?].particles2.as_ref()?;
        t.descs
            .iter()
            .any(|d| !d.squirt && d.emission_rate > 0.0)
            .then_some(i.entity)
    });
    let Some(target) = target else {
        eprintln!("skip-with-reason: 场景 PRE2 记录全为 squirt/零率，无连续发射面");
        return;
    };
    let others: Vec<EntityId> = scene
        .instances()
        .iter()
        .filter(|i| i.entity != target)
        .map(|i| i.entity)
        .collect();
    for id in others {
        assert!(scene.set_present(id, false));
    }

    let mut gpu = WorldModelsGpu::build(&device, &queue, wgpu::TextureFormat::Rgba8Unorm, &scene);
    assert_eq!(
        gpu.particles.host_count(),
        pre2_entities.len(),
        "每 PRE2 实例一具 holder（共享模板，状态按实体身份）"
    );
    assert_eq!(gpu.draws.len(), 1, "可见清单只剩目标实例");
    assert_eq!(gpu.particles.applied_pref(), None, "未施加任何偏好档");
    assert_eq!(
        gpu.particles.density_of(target).map(f32::to_bits),
        Some(1.0f32.to_bits()),
        "从未应用＝上电 1.0f"
    );

    let (tex, view) = make_target(&device);
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let base = shot(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut gpu.renderers,
        &gpu.draws,
        gpu.view_proj,
        Some(&mut gpu.particles),
    );
    assert_eq!(base.instances, 1);
    assert_eq!(
        base.batches, 0,
        "生产帧未接线 dt（沿留⑥）⇒ 零粒子批（观察面 world_particle_batches）"
    );

    // 显式 dt 向量（测试面）：真档记录带 KPEV 可见性轨，采样须序列上下文
    // （`SeqTime`＝沿留⑥ 未闭的生产时间源）；无序列钟时轨采样为 0 ⇒ 忠实零发射。
    // 本用例因此只锁「步进入口命中宿主 + 零批观察面」，连续发射/到达像素由 h8
    // 以无轨合成模板＋显式相机验证——不在此冒充真档生产闭环。
    for _ in 0..3 {
        assert!(
            gpu.particles.step_entity_placed(target, 0.1),
            "步进入口命中宿主"
        );
    }
    assert_eq!(
        gpu.particles.alive_of(target),
        Some(0),
        "KPEV 轨无序列钟 ⇒ 可见性采样 0 ⇒ 零发射（沿留⑥ 边界，不猜）"
    );
    gpu.upload_particles();
    let stepped = shot(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut gpu.renderers,
        &gpu.draws,
        gpu.view_proj,
        Some(&mut gpu.particles),
    );
    assert_eq!(stepped.instances, 1);
    assert_eq!(stepped.batches, 0, "零存活粒子 ⇒ 同 pass 零批");
    drop(tex);
}

// ═══════════════════════════
// h8 显式向量：帧内发射到达像素
// ═══════════════════════════

#[test]
fn h8_explicit_step_reaches_pixels() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let fmt = wgpu::TextureFormat::Rgba8Unorm;
    let cam = SceneCamera {
        eye: [0.0, -300.0, 200.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.78,
        near: 10.0,
        far: 5000.0,
    };
    let view = look_at_d3d_z_up(cam.eye, cam.at);
    let proj = ndc_z_unit_range(&perspective_e0295(cam.fov, 1.0, cam.near, cam.far));
    let view_proj = mat_mul(&proj, &view);

    // 空网格渲染器（零部件）——只为让世界模型 pass 成立（pass 内才有粒子发射段）。
    let mesh = ModelMesh::build(&war3::model::MdlxModel::default());
    let mut renderers = vec![Model3dRenderer::new(&device, &queue, fmt, &mesh, &cam, &[])];
    let draws = [WorldModelDraw {
        renderer: 0,
        world: identity(),
    }];

    let tpl = template(&[100.0]);
    let e = EntityId::new(9501);
    let mut hosts = WorldParticleHosts::new();
    sync(
        &mut hosts,
        &device,
        &queue,
        proj,
        &[entry(e, 0, true, Some(&tpl))],
    );

    let (tex, target) = make_target(&device);
    let mut f3d = Frame3d::new(&device, &queue, fmt);
    let blank = shot(
        &mut f3d,
        &device,
        &queue,
        &target,
        &mut renderers,
        &draws,
        view_proj,
        Some(&mut hosts),
    );
    assert_eq!(blank.batches, 0);
    assert_eq!(lit(&blank.pixels, &blank.pixels), 0);

    for _ in 0..2 {
        assert!(hosts.step_entity_placed(e, 0.1));
    }
    assert_eq!(hosts.alive_of(e), Some(20));
    hosts.upload(&view, &[]);
    let lit_frame = shot(
        &mut f3d,
        &device,
        &queue,
        &target,
        &mut renderers,
        &draws,
        view_proj,
        Some(&mut hosts),
    );
    assert!(lit_frame.batches > 0, "显式步进后同 pass 出批");
    assert!(
        lit(&blank.pixels, &lit_frame.pixels) > 0,
        "粒子到达像素（显式模板＋显式相机；非生产绘制闭环声明）"
    );
    drop(tex);
}
