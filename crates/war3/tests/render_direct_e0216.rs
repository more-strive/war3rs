//! 2D UI DrawList 直接绘制路径验收（E-0216 呈现环工程面·纯消费刀）。
//!
//! 证据（全部既有，零新取证）：docs/evidence/e0216.md 事实①④（槽9 绘制序
//! =painter 序；合成编排 clear→内容→present）+E-0135（WARP 确定性面/
//! 纹理上传件，ADR-0002 §3+审定点②逐位口径）+E-0223⑤（flags→采样器分流）
//! +E-0224 事实③（6 索引模板角序）。消费对象：`render::gpu_ui`
//! （GpuUiRenderer 直绘路径）与 `render::frameui`（texture_runs 分段/
//! assemble_quad_geometry/bind_groups_for 抽取面）。
//!
//! 等价承诺（验收输入/预期）：
//! 1. **双路径逐位恒等**：同 DrawList/纹理/目标尺寸下，GpuUiRenderer 直绘
//!    （Rgba8Unorm 目标+read back）== FramePipeline::render_list_to_rgba8
//!    ——批量段合并（painter 序保持）与逐 quad 绘制在无混合/无深度下等价
//!    （RENDER-EV-95 事实①② 已证常态 2D UI `[+0x7c]&2==0` 置 `record[0]=0xf`
//!    强关 bit2 ⇒ `GL_ALWAYS`，与无深度缓冲 painter 序严格等价）。
//! 2. **clear→Load 叠加**：pass1 Clear 画前半+pass2 Load 画后半 == 单 pass
//!    Clear 画全部（shell「clear→内容钩子」结构的正确性承载）。
//! 3. **小批分段**：max_quads_per_batch=2 强制切段 == 缺省段（u16 域上限
//!    的分段正确性小值验证）。
//! 4. **Bgra8Unorm 分量交换**：直绘 Bgra8Unorm 目标 buffer 读回 == Rgba8
//!    Unorm 结果 R/B 交换（非 Rgba 格式适配形状锚）。
//! 4b. **sRGB 目标补偿**（菜单层合成契约刀）：直绘 Rgba8UnormSrgb 目标
//!    （写侧 encode 抵消变体）与非 sRGB 结果逐通道有界偏差 ≤1/255——原版
//!    固定管线无帧缓冲 gamma（E-0022/E-0106 状态面；gamma=显示 ramp
//!    E-0175 设备面）；WARP 实测写侧 encode 非标准逆式精确反函数（量化
//!    边界 ±1，见该测试注记），逐位全等不成立不冒充。
//! 5. **真档主菜单链双路径恒等**（语料在场时）：frameui_e0216 装配先例
//!    （FrameDef.toc→MainMenuFrame→布局→DrawList 8 quad+真档 BLP）双路径
//!    逐位全等+双 run 确定性；语料缺失显式 skip-with-reason，WARP 不可得
//!    显式环境阻塞登记（不静默绿）。
//! 6. **纹素恒等**（非空 DrawList 黑屏防回归锚）：已知载荷纹理 1:1 全覆盖
//!    quad 直绘 read back == 上传载荷逐字节——「quad 像素==textures 下标
//!    指向的纹素内容」钉到内容级（直绘==离屏恒等族共享 upload/装配/下标
//!    链，共享错位无法互检；本锚直接对已知数据）。宽高/行填充两支：
//!    64×32（行 256B 对齐直传）+7×5（行 28B→256B 重排）。
//! 7. **flags 缺省**：`texture_flags` 长度不足（外部手构列表合法态，
//!    `DrawList` 文档语义）＝全缺省 0x11（CLAMP_TO_EDGE）——空表==显式
//!    [0x11] 逐位全等；UV 越界面下与平铺轨 0x1D 可分辨（缺省不落 REPEAT）。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree};
use war3::fdf::value::ValueFaces;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::render::pollster;
use war3::render::wgpu;
use war3::render::{
    assemble_quad_geometry, texture_runs, upload_rgba8_mips, walk_screen, DrawList, DrawQuad,
    FramePipeline, GpuUiRenderer, MAX_QUADS_PER_BATCH,
};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// 直绘路径清屏色（与离屏路径 render_list_to_rgba8 的 (0,0,0,0) 同值——
/// 恒等对拍的公共起点；呈现环清屏契约=不透明黑 0xff000000〔E-0142⑦〕由
/// shell `CLEAR_COLOR` 承载，离屏透明底=α>0 覆盖度口径的验证面约定）。
const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write_hex_byte(&mut s, *b);
    }
    s
}

fn write_hex_byte(s: &mut String, b: u8) {
    s.push_str(&format!("{b:02x}"));
}

/// 语料门：基准目标在场即读+核哈希；缺失显式 skip-with-reason。
fn read_corpus_or_skip(path: &str, expect_sha: &str) -> Option<Vec<u8>> {
    let p = Path::new(INSTALL).join(path);
    if !p.exists() {
        println!("skip-with-reason：缺基准语料 {path}（真档链锚不适用）");
        return None;
    }
    let data = std::fs::read(&p).expect("读取失败");
    assert_eq!(hex(&sha256(&data)), expect_sha, "{path} 哈希与登记不符");
    Some(data)
}

// ── WARP 层（frameui_e0216 同款门） ──

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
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
                "无头验收要求软件适配器（ADR-0002 §3），枚举到 {info:?}"
            );
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            // SKIP_ENV 前缀=可 grep 标记：libtest 捕获输出，绿跑不可见——
            // 无适配器环境下本文件全部 WARP 测试空转绿（真路径未执行），
            // 验收须 --nocapture 或日志 grep 区分（2026-11-13 本机适配器
            // 恢复后 direct_output_nontrivial 暴露背景点断言缺陷即此因）。
            eprintln!("SKIP_ENV: render_direct WARP 测试空转绿——适配器不可得（{e:?}）");
            let msg = format!("{e:?}");
            assert!(!msg.is_empty(), "阻塞原因可观察");
            None
        }
    }
}

/// 目标纹理（RENDER_ATTACHMENT|COPY_SRC）。
fn make_target(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    w: u32,
    h: u32,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("render-direct-target"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

/// 目标 read back（Rgba8Unorm/Bgra8Unorm 同走 4B/像素行主序；去 256B 行填充）。
fn read_target(device: &wgpu::Device, queue: &wgpu::Queue, tex: &wgpu::Texture) -> Vec<u8> {
    let w = tex.size().width;
    let h = tex.size().height;
    let bytes_per_row = w * 4;
    let padded = bytes_per_row.next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("render-direct-readback"),
        size: (padded as u64) * h as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("render-direct-readback-enc"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("poll");
    let data = slice.get_mapped_range().expect("map");
    let mut out = Vec::with_capacity((bytes_per_row * h) as usize);
    for row in 0..h as usize {
        let start = row * padded as usize;
        out.extend_from_slice(&data[start..start + bytes_per_row as usize]);
    }
    drop(data);
    readback.unmap();
    out
}

/// 程序纹理（坐标哈希色，非资产——S1 合成向量惯例）。
fn program_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    w: u32,
    h: u32,
    seed: u8,
) -> wgpu::Texture {
    let mut payload = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            payload.push((x as u8).wrapping_mul(31).wrapping_add(seed));
            payload.push(
                (y as u8)
                    .wrapping_mul(17)
                    .wrapping_add(seed.wrapping_mul(3)),
            );
            payload.push(
                (x as u8)
                    .wrapping_add(y as u8)
                    .wrapping_mul(7)
                    .wrapping_add(seed),
            );
            payload.push(0xFF);
        }
    }
    upload_rgba8_mips(device, queue, w, h, &[(0, payload)])
}

/// 程序 DrawList（纹理交替+同纹理连续+重叠 painter 序+调制色+部分 UV+
/// 屏外 quad——直绘路径消费面的确定性覆盖）。
fn program_draw_list() -> (DrawList, Vec<(u32, u32)>) {
    let dims = vec![(4, 4), (7, 5), (8, 8)];
    let quads = vec![
        // t0 连续两块（段合并面），第二块与第三块重叠（painter 序：后画覆盖）。
        DrawQuad {
            dst: [0.0, 0.0, 40.0, 40.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 0,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        },
        DrawQuad {
            dst: [10.0, 10.0, 50.0, 50.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 0,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        },
        // t1 单块（换绑分段面）+非白调制色+部分 UV 采样。
        DrawQuad {
            dst: [10.0, 10.0, 44.0, 41.0],
            uv: [0.25, 0.25, 0.75, 0.75],
            uv_corners: None,
            texture: 1,
            color: [0.5, 0.75, 1.0, 0.625],
            frame_alpha: 1.0,
            z: None,
        },
        // t0 回访（纹理交替不合并）。
        DrawQuad {
            dst: [30.0, 0.0, 60.0, 30.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 0,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        },
        // t2 连续三块（段合并+小批切段都会触发）。
        DrawQuad {
            dst: [20.0, 20.0, 52.0, 52.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 2,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        },
        DrawQuad {
            dst: [24.0, 24.0, 56.0, 56.0],
            uv: [0.0, 0.0, 0.5, 0.5],
            uv_corners: None,
            texture: 2,
            color: [0.8; 4],
            frame_alpha: 1.0,
            z: None,
        },
        DrawQuad {
            dst: [28.0, 28.0, 60.0, 60.0],
            uv: [0.5, 0.5, 1.0, 1.0],
            uv_corners: None,
            texture: 2,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        },
        // t1 屏外半出（NDC 裁剪面）。
        DrawQuad {
            dst: [48.0, 48.0, 90.0, 90.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 1,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        },
    ];
    (
        DrawList {
            quads,
            textures: vec![
                "prog://t0".to_owned(),
                "prog://t1".to_owned(),
                "prog://t2".to_owned(),
            ],
            texture_flags: vec![0x11, 0x11, 0x11],
            texture_modes: Vec::new(),
        },
        dims,
    )
}

fn program_textures(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    dims: &[(u32, u32)],
) -> Vec<wgpu::Texture> {
    dims.iter()
        .enumerate()
        .map(|(i, &(w, h))| program_texture(device, queue, w, h, i as u8 + 1))
        .collect()
}

// ── 模型层（无 GPU） ──

/// texture_runs 分段：同纹理连续合并/交替不合并/上限切段/painter 序保持。
#[test]
fn texture_runs_merge_and_split() {
    let q = |t: u32| DrawQuad {
        dst: [0.0; 4],
        uv: [0.0; 4],
        uv_corners: None,
        texture: t,
        color: [1.0; 4],
        frame_alpha: 1.0,
        z: None,
    };
    // 空。
    let empty = DrawList::default();
    assert!(texture_runs(&empty, MAX_QUADS_PER_BATCH).is_empty());
    // 交替不合并。
    let list = DrawList {
        quads: vec![q(0), q(0), q(1), q(0), q(2), q(2), q(2), q(1)],
        textures: vec!["a".into(), "b".into(), "c".into()],
        texture_flags: vec![0x11; 3],
        texture_modes: Vec::new(),
    };
    let runs = texture_runs(&list, MAX_QUADS_PER_BATCH);
    assert_eq!(
        runs,
        vec![
            war3::render::TextureRun {
                texture: 0,
                start: 0,
                count: 2
            },
            war3::render::TextureRun {
                texture: 1,
                start: 2,
                count: 1
            },
            war3::render::TextureRun {
                texture: 0,
                start: 3,
                count: 1
            },
            war3::render::TextureRun {
                texture: 2,
                start: 4,
                count: 3
            },
            war3::render::TextureRun {
                texture: 1,
                start: 7,
                count: 1
            },
        ],
        "同纹理连续段合并、交替处分段；start/count 覆盖全部 quad（序保持）"
    );
    let covered: u32 = runs.iter().map(|r| r.count).sum();
    assert_eq!(covered as usize, list.quads.len());
    // 上限切段：同纹理 5 连 + max=2 → [2,2,1] 三段。
    let list5 = DrawList {
        quads: vec![q(0); 5],
        textures: vec!["a".into()],
        texture_flags: vec![0x11],
        texture_modes: Vec::new(),
    };
    let runs = texture_runs(&list5, 2);
    assert_eq!(
        runs,
        vec![
            war3::render::TextureRun {
                texture: 0,
                start: 0,
                count: 2
            },
            war3::render::TextureRun {
                texture: 0,
                start: 2,
                count: 2
            },
            war3::render::TextureRun {
                texture: 0,
                start: 4,
                count: 1
            },
        ]
    );
    // max=0 防御取 1。
    let runs = texture_runs(&list5, 0);
    assert_eq!(runs.len(), 5);
}

/// assemble_quad_geometry：4 顶点+6 索引/quad、NDC 换算（顶行在上）、
/// 顶点色直存。
#[test]
fn assemble_geometry_shape() {
    let list = DrawList {
        quads: vec![DrawQuad {
            dst: [0.0, 0.0, 32.0, 16.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 0,
            color: [0.25, 0.5, 0.75, 1.0],
            frame_alpha: 1.0,
            z: None,
        }],
        textures: vec!["a".into()],
        texture_flags: vec![0x11],
        texture_modes: Vec::new(),
    };
    let (verts, indices) = assemble_quad_geometry(&list, 64.0, 32.0);
    assert_eq!(verts.len(), 4 * 8);
    assert_eq!(indices, vec![0, 1, 2, 0, 2, 3]);
    // 左上角 (0,0)→NDC(-1,+1)；角2 (32,16)＝半屏半高 → NDC(0,0)（中线）。
    assert_eq!(verts[0], -1.0);
    assert_eq!(verts[1], 1.0);
    assert_eq!(verts[2 * 8 + 0], 0.0); // 第 3 顶点（右下）x=中线
    assert_eq!(verts[2 * 8 + 1], 0.0); // y=中线
                                       // 顶点色直存（每顶点 8 float 的尾部 4 个）。
    assert_eq!(
        [verts[4], verts[5], verts[6], verts[7]],
        [0.25, 0.5, 0.75, 1.0]
    );
}

/// assemble_quad_geometry_into（复用承载面，资源生命周期刀B）：与返回值版
/// 逐字节同源（单点实现包装的等价锁）+二次复用（长→短）无陈旧尾巴
/// （clear 语义——scratch 复用的回归面）。
#[test]
fn assemble_into_reuse_matches_fresh() {
    let (list, _) = program_draw_list();
    let (fresh_v, fresh_i) = assemble_quad_geometry(&list, 64.0, 64.0);
    let mut v = Vec::new();
    let mut i = Vec::new();
    war3::render::assemble_quad_geometry_into(&list, 64.0, 64.0, &mut v, &mut i);
    assert_eq!(v, fresh_v, "复用版顶点与返回值版逐元素相等");
    assert_eq!(i, fresh_i, "复用版索引与返回值版逐元素相等");
    // 复用：先长（8 quad）后短（1 quad）——短输出==fresh（无残留尾巴）。
    let short = DrawList {
        quads: vec![list.quads[0]],
        textures: list.textures.clone(),
        texture_flags: list.texture_flags.clone(),
        texture_modes: Vec::new(),
    };
    war3::render::assemble_quad_geometry_into(&short, 64.0, 64.0, &mut v, &mut i);
    let (sv, si) = assemble_quad_geometry(&short, 64.0, 64.0);
    assert_eq!(v, sv, "二次复用（更短列表）无陈旧尾巴");
    assert_eq!(i, si);
    // 空：清空语义。
    war3::render::assemble_quad_geometry_into(&DrawList::default(), 64.0, 64.0, &mut v, &mut i);
    assert!(v.is_empty() && i.is_empty(), "空列表复用=空输出");
}

/// 刀C 模型面：texture_runs_into==texture_runs（复用承载同源）+
/// run_texture_indices 首见序去重（引用面子集——未引用表项不进下标集）。
#[test]
fn run_indices_dedup_first_seen() {
    let (list, _) = program_draw_list();
    let mut runs = Vec::new();
    war3::render::texture_runs_into(&list, MAX_QUADS_PER_BATCH, &mut runs);
    assert_eq!(
        runs,
        texture_runs(&list, MAX_QUADS_PER_BATCH),
        "复用版与返回值版同源"
    );
    // 纹理序 [0,0,1,0,2,2,2,1] → 首见序 [0,1,2]。
    assert_eq!(war3::render::run_texture_indices(&runs), vec![0, 1, 2]);
    // 复用版清空语义+子集引用（表 5 项，quads 只引 1/3）。
    let q = |t: u32| DrawQuad {
        dst: [0.0; 4],
        uv: [0.0; 4],
        uv_corners: None,
        texture: t,
        color: [1.0; 4],
        frame_alpha: 1.0,
        z: None,
    };
    let subset = DrawList {
        quads: vec![q(1), q(1), q(3), q(1)],
        textures: vec!["a".into(); 5],
        texture_flags: vec![0x11; 5],
        texture_modes: Vec::new(),
    };
    war3::render::texture_runs_into(&subset, MAX_QUADS_PER_BATCH, &mut runs);
    let mut idx = Vec::new();
    war3::render::run_texture_indices_into(&runs, &mut idx);
    assert_eq!(idx, vec![1, 3], "未引用表项（0/2/4）不进引用面");
    assert_eq!(
        idx,
        war3::render::run_texture_indices(&runs),
        "复用版与返回值版同源"
    );
    // 空 runs。
    assert!(war3::render::run_texture_indices(&[]).is_empty());
}

/// 刀C GPU 面：部分引用 DrawList（表 3 纹理，quads 只引 0/2——未引用项
/// 不建 bind group）直绘==离屏稠密建组逐位全等。
#[test]
fn direct_partial_texture_reference_equals_offscreen() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (full, dims) = program_draw_list();
    let textures = program_textures(&device, &queue, &dims);
    // 只保留引 t0/t2 的 quads（t1 未引用——表在场不建组）。
    let partial = DrawList {
        quads: full
            .quads
            .iter()
            .filter(|q| q.texture != 1)
            .cloned()
            .collect(),
        textures: full.textures.clone(),
        texture_flags: full.texture_flags.clone(),
        texture_modes: Vec::new(),
    };
    assert!(
        partial.quads.iter().all(|q| q.texture != 1),
        "前置：t1 确实未引用"
    );
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let offscreen = pipeline
        .render_list_to_rgba8(&device, &queue, &partial, &textures, 64, 64)
        .expect("offscreen");
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 64, 64);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("partial-ref-enc"),
    });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut encoder,
            &view,
            &partial,
            &textures,
            Some(CLEAR),
            MAX_QUADS_PER_BATCH,
        )
        .expect("partial direct");
    queue.submit(Some(encoder.finish()));
    let direct = read_target(&device, &queue, &target);
    assert_eq!(direct, offscreen, "部分引用惰性建组==稠密建组，逐位全等");
}

/// 刀D 错误面：quad 纹理下标越界——直绘（惰性建组路径）与离屏（稠密）
/// 同错误同值（首个越界 quad 的 painter 序下标）。
#[test]
fn direct_oob_texture_index_errors() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (full, dims) = program_draw_list();
    let textures = program_textures(&device, &queue, &dims);
    let mut bad = full.clone();
    bad.quads[2].texture = 99; // painter 序首个越界（其前 quads 合法）。
                               // 缓存关闭路径（刀C）与缓存开启路径（刀D）同错误面。
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 64, 64);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("oob-enc"),
    });
    let err = renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut encoder,
            &view,
            &bad,
            &textures,
            Some(CLEAR),
            MAX_QUADS_PER_BATCH,
        )
        .expect_err("直绘越界须报错");
    assert!(
        matches!(
            err,
            war3::render::FrameRenderError::TextureMissing { index: 99 }
        ),
        "直绘错误面：{err:?}"
    );
    renderer.set_texture_epoch(7);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("oob-enc-cached"),
    });
    let err = renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut encoder,
            &view,
            &bad,
            &textures,
            Some(CLEAR),
            MAX_QUADS_PER_BATCH,
        )
        .expect_err("缓存路径越界须报错（先检防 bind_cache 越界索引）");
    assert!(
        matches!(
            err,
            war3::render::FrameRenderError::TextureMissing { index: 99 }
        ),
        "缓存路径错误面：{err:?}"
    );
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let err = pipeline
        .render_list_to_rgba8(&device, &queue, &bad, &textures, 64, 64)
        .expect_err("离屏越界须报错");
    assert!(
        matches!(
            err,
            war3::render::FrameRenderError::TextureMissing { index: 99 }
        ),
        "离屏错误面：{err:?}"
    );
}

/// 刀D：跨帧 bind group 缓存 epoch 契约四面：
/// 1) 同 epoch 二帧（第二帧全命中）==离屏参照逐位全等；
/// 2) 换纹理表（同长）+换 epoch → 像素正确换新（失效正确性）；
/// 3) 同对象同 epoch 换 flags（键含 flags）→ UV 越界平铺采样面正确换轨；
/// 4) 表长变化（同 epoch）→ 硬前置守卫全清不越界。
#[test]
fn direct_bind_cache_epoch_contract() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (list, dims) = program_draw_list();
    let textures = program_textures(&device, &queue, &dims);
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let offscreen = pipeline
        .render_list_to_rgba8(&device, &queue, &list, &textures, 64, 64)
        .expect("offscreen");
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    assert_eq!(renderer.texture_epoch(), None, "缺省=缓存关闭");
    let render_direct =
        |renderer: &mut GpuUiRenderer, list: &DrawList, textures: &[wgpu::Texture]| -> Vec<u8> {
            let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 64, 64);
            let view = target.create_view(&wgpu::TextureViewDescriptor::default());
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("cache-enc"),
            });
            renderer
                .render_list_to_view(
                    &device,
                    &queue,
                    &mut encoder,
                    &view,
                    list,
                    textures,
                    Some(CLEAR),
                    MAX_QUADS_PER_BATCH,
                )
                .expect("cached render");
            queue.submit(Some(encoder.finish()));
            read_target(&device, &queue, &target)
        };
    // 1) 同 epoch 二帧：首帧填缓存、二帧全命中——两帧均==离屏。
    renderer.set_texture_epoch(1);
    let f1 = render_direct(&mut renderer, &list, &textures);
    let f2 = render_direct(&mut renderer, &list, &textures);
    assert_eq!(f1, offscreen, "缓存首帧==离屏（填缓存）");
    assert_eq!(f2, offscreen, "缓存二帧（全命中）==离屏，逐位全等");
    assert_eq!(renderer.texture_epoch(), Some(1));
    // 2) 换表（同长 3 项、不同 seed 对象）+换 epoch → 像素=新表离屏参照。
    //    （seed 段取 11..=13 与原表 1..=3 错开——真 WARP 首跑暴露本前置
    //    曾误用同 seed〔program_textures 按下标播种〕致两表同帧，缺陷在
    //    测试前置非实现，实跑修正。）
    let textures_v2: Vec<wgpu::Texture> = dims
        .iter()
        .enumerate()
        .map(|(i, &(w, h))| program_texture(&device, &queue, w, h, i as u8 + 11))
        .collect();
    let offscreen_v2 = pipeline
        .render_list_to_rgba8(&device, &queue, &list, &textures_v2, 64, 64)
        .expect("offscreen v2");
    assert_ne!(offscreen_v2, offscreen, "前置：新表像素确实不同");
    renderer.set_texture_epoch(2);
    let f3 = render_direct(&mut renderer, &list, &textures_v2);
    assert_eq!(f3, offscreen_v2, "换 epoch 失效后==新表离屏（失效正确性）");
    // 3) 同对象同 epoch 换 flags（0x11→平铺 0x1D）：UV 全 [0,1] 时两轨同帧
    //    （[0,1] 内 CLAMP==REPEAT），换 UV 越界面（[0,0,2,2]）则可观察
    //    分流——缓存须按 flags 键自动重建。
    let mut tiled = list.clone();
    tiled.texture_flags = vec![war3::render::UI_TEXTURE_FLAGS_BASE | 0xC; 3];
    for q in &mut tiled.quads {
        q.uv = [0.0, 0.0, 2.0, 2.0]; // 越界 UV：REPEAT 环绕 vs CLAMP 边缘延拓。
    }
    let offscreen_tiled = pipeline
        .render_list_to_rgba8(&device, &queue, &tiled, &textures_v2, 64, 64)
        .expect("offscreen tiled");
    // 同 epoch=2（不换）：缓存键含 flags——tiled 帧走新键重建路径。
    let f4 = render_direct(&mut renderer, &tiled, &textures_v2);
    assert_eq!(f4, offscreen_tiled, "flags 键重建：平铺轨==离屏平铺参照");
    // 钳制对照（同 UV 越界、flags 回 0x11、同 epoch 再切回）：可分辨性
    // 断言——REPEAT≠CLAMP 由 flags 键承载，非 UV 变量。
    let mut clamped = tiled.clone();
    clamped.texture_flags = vec![war3::render::UI_TEXTURE_FLAGS_BASE; 3];
    let offscreen_clamped = pipeline
        .render_list_to_rgba8(&device, &queue, &clamped, &textures_v2, 64, 64)
        .expect("offscreen clamped");
    let f4c = render_direct(&mut renderer, &clamped, &textures_v2);
    assert_eq!(f4c, offscreen_clamped, "flags 键切回钳制轨==离屏钳制参照");
    assert_ne!(
        f4, f4c,
        "同 UV 越界下 REPEAT≠CLAMP（flags 分流可观察，键切换非恒等）"
    );
    // 4) 表长变化同 epoch：守卫全清，渲染到更长表不越界不误用。
    let mut more = tiled.clone();
    more.textures.push("prog://extra".into());
    more.texture_flags.push(war3::render::UI_TEXTURE_FLAGS_BASE);
    let mut more_textures = textures_v2.clone();
    more_textures.push(program_texture(&device, &queue, 4, 4, 77));
    // quads 不引用新下标——表长守卫路径+引用面不变。
    let f5 = render_direct(&mut renderer, &more, &more_textures);
    assert_eq!(f5, f4, "表长变化（未引用新项）像素不变（守卫全清+引用面）");
    // 关闭缓存回刀C 路径仍等价。
    renderer.disable_texture_cache();
    assert_eq!(renderer.texture_epoch(), None);
    let f6 = render_direct(&mut renderer, &list, &textures);
    assert_eq!(f6, offscreen, "disable 后逐帧路径==离屏");
}

/// 刀E：surface 格式管线缓存回环——Rgba8→Bgra8→Rgba8：
/// 1) 回环后帧==全新 Rgba8 渲染器帧（缓存实例与新建实例行为等价）；
/// 2) 中途 Bgra8 帧（ensure_format 切换）==全新 Bgra8 渲染器帧；
/// 3) 格式切换时跨帧 bind 缓存失效正确（旧 BGL 条目不残留——切换后
///    帧==参照，bind 缓存重填）。
#[test]
fn direct_format_roundtrip_pipeline_cache() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (list, dims) = program_draw_list();
    let textures = program_textures(&device, &queue, &dims);
    let render_direct = |renderer: &mut GpuUiRenderer,
                         format: wgpu::TextureFormat,
                         list: &DrawList,
                         textures: &[wgpu::Texture]|
     -> Vec<u8> {
        let target = make_target(&device, format, 64, 64);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("fmt-rt-enc"),
        });
        renderer
            .render_list_to_view(
                &device,
                &queue,
                &mut encoder,
                &view,
                list,
                textures,
                Some(CLEAR),
                MAX_QUADS_PER_BATCH,
            )
            .expect("format roundtrip render");
        queue.submit(Some(encoder.finish()));
        read_target(&device, &queue, &target)
    };
    // 参照：两格式各用全新渲染器（无切换、无缓存）。
    let mut fresh_rgba = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let ref_rgba = render_direct(
        &mut fresh_rgba,
        wgpu::TextureFormat::Rgba8Unorm,
        &list,
        &textures,
    );
    let mut fresh_bgra = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Bgra8Unorm);
    let ref_bgra = render_direct(
        &mut fresh_bgra,
        wgpu::TextureFormat::Bgra8Unorm,
        &list,
        &textures,
    );
    assert_ne!(ref_rgba, ref_bgra, "前置：两格式字节序确实不同");
    // 回环渲染器：Rgba8 起步（开 bind 缓存）→Bgra8→Rgba8。
    let mut rt = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    rt.set_texture_epoch(1);
    let start = render_direct(&mut rt, wgpu::TextureFormat::Rgba8Unorm, &list, &textures);
    assert_eq!(start, ref_rgba, "起点帧==参照");
    rt.ensure_format(&device, &queue, wgpu::TextureFormat::Bgra8Unorm);
    assert_eq!(rt.format(), wgpu::TextureFormat::Bgra8Unorm);
    let mid = render_direct(&mut rt, wgpu::TextureFormat::Bgra8Unorm, &list, &textures);
    assert_eq!(
        mid, ref_bgra,
        "切换帧==全新 Bgra8 渲染器帧（bind 缓存已失效重填，旧 BGL 条目不残留）"
    );
    rt.ensure_format(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    assert_eq!(rt.format(), wgpu::TextureFormat::Rgba8Unorm);
    let back = render_direct(&mut rt, wgpu::TextureFormat::Rgba8Unorm, &list, &textures);
    assert_eq!(
        back, ref_rgba,
        "回环帧==全新 Rgba8 渲染器帧（缓存管线实例==新建实例行为等价）"
    );
    // 同格式重复 ensure_format＝零动作（幂等）。
    rt.ensure_format(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let again = render_direct(&mut rt, wgpu::TextureFormat::Rgba8Unorm, &list, &textures);
    assert_eq!(again, ref_rgba, "同格式 ensure_format 幂等");
}

// ── WARP 直绘层 ──

/// 双路径逐位恒等（程序 DrawList：直绘==离屏 render_list_to_rgba8）。
#[test]
fn direct_equals_offscreen_programmatic() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (list, dims) = program_draw_list();
    let textures = program_textures(&device, &queue, &dims);
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let offscreen = pipeline
        .render_list_to_rgba8(&device, &queue, &list, &textures, 64, 64)
        .expect("offscreen");
    // 直绘：Rgba8Unorm 目标 + read back。
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 64, 64);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("direct-enc"),
    });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut encoder,
            &view,
            &list,
            &textures,
            Some(CLEAR),
            MAX_QUADS_PER_BATCH,
        )
        .expect("direct");
    queue.submit(Some(encoder.finish()));
    let direct = read_target(&device, &queue, &target);
    assert_eq!(direct.len(), 64 * 64 * 4);
    assert_eq!(
        direct, offscreen,
        "双路径逐位全等（批量段合并 painter 序保持）"
    );
}

/// 直绘结果非平凡（不是清屏/不是单色）——恒等断言的防退化门。
#[test]
fn direct_output_nontrivial() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (list, dims) = program_draw_list();
    let textures = program_textures(&device, &queue, &dims);
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 64, 64);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("direct-enc"),
    });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut encoder,
            &view,
            &list,
            &textures,
            Some(CLEAR),
            MAX_QUADS_PER_BATCH,
        )
        .expect("direct");
    queue.submit(Some(encoder.finish()));
    let frame = read_target(&device, &queue, &target);
    // 背景点=清屏（quad 并集外）。取 (0,63)（行 63 列 0）：末 quad
    // [48,48,90,90] 故意半出屏覆盖右下角（含 (63,63)），(0,63) 在全部
    // quad 的 x/y 覆盖带之外（其余 quad 纵向至多 60）——原断言取 (63,63)
    // 落在该半出屏 quad 内（实测值 [64,23,23,255]=t1 纹理 seed2 的
    // texel(2,1)=(2·31+2, 1·17+6)，坐标哈希公式精确吻合），系选点缺陷
    // 非渲染缺陷（双路径逐位恒等测试同套件内通过佐证）。
    let bg = &frame[((63 * 64 + 0) * 4) as usize..][..4];
    assert_eq!(bg, &[0, 0, 0, 0], "背景点=清屏色");
    // 覆盖点存在非清屏像素（≥2 色值——纹理色+调制面可观察）。
    let distinct: std::collections::HashSet<[u8; 4]> = frame
        .chunks_exact(4)
        .map(|c| [c[0], c[1], c[2], c[3]])
        .collect();
    assert!(
        distinct.len() >= 2,
        "覆盖像素非单色（distinct={}）",
        distinct.len()
    );
}

/// 非空 DrawList 纹素级恒等（黑屏链防回归锚，等价承诺 6）：已知内容纹理
/// 1:1 全覆盖 quad，直绘 read back **逐字节==上传载荷**——把「quad 像素==
/// `textures` 下标指向的纹素内容」钉到内容级（直绘==离屏恒等族共享
/// upload/装配/下标链，共享错位无法互检；本锚直接对已知数据）。两尺寸面：
/// 64×32（行 256B 对齐=直传支）+7×5（行 28B→256B 行填充重排支）。
#[test]
fn direct_texel_identity_known_texture() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    for &(w, h) in &[(64u32, 32u32), (7u32, 5u32)] {
        // 坐标哈希色（自建公式独立于 program_texture——内容已知是本锚前提）。
        let mut payload = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                payload.push((x as u8).wrapping_mul(29).wrapping_add(y as u8));
                payload.push((x as u8).wrapping_add(y as u8).wrapping_mul(13));
                payload.push((x as u8) ^ y as u8 ^ 0x5A);
                payload.push(0xFF);
            }
        }
        let texture = upload_rgba8_mips(&device, &queue, w, h, &[(0, payload.clone())]);
        let list = DrawList {
            quads: vec![DrawQuad {
                dst: [0.0, 0.0, w as f32, h as f32],
                uv: [0.0, 0.0, 1.0, 1.0],
                uv_corners: None,
                texture: 0,
                color: [1.0; 4],
                frame_alpha: 1.0,
                z: None,
            }],
            textures: vec!["identity://t".to_owned()],
            texture_flags: vec![war3::render::UI_TEXTURE_FLAGS_BASE],
            texture_modes: Vec::new(),
        };
        let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, w, h);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("identity-enc"),
        });
        renderer
            .render_list_to_view(
                &device,
                &queue,
                &mut encoder,
                &view,
                &list,
                std::slice::from_ref(&texture),
                Some(CLEAR),
                MAX_QUADS_PER_BATCH,
            )
            .expect("identity direct");
        queue.submit(Some(encoder.finish()));
        let frame = read_target(&device, &queue, &target);
        assert_eq!(
            frame, payload,
            "{w}×{h} 直绘纹素恒等：read back==上传载荷（下标内容/宽高/行填充）"
        );
    }
    // 下标→内容映射面：两纹理内容互异，左右两 quad 各引 0/1——左半==t0
    // 纹素、右半==t1 纹素（DrawQuad.texture 与 textures 下标错位即挂）。
    let texel0 = [0x11u8, 0x22, 0x33, 0xFF];
    let texel1 = [0xEEu8, 0xDD, 0xCC, 0xFF];
    let p0 = vec![texel0; 4 * 4].concat();
    let p1 = vec![texel1; 4 * 4].concat();
    let t0 = upload_rgba8_mips(&device, &queue, 4, 4, &[(0, p0)]);
    let t1 = upload_rgba8_mips(&device, &queue, 4, 4, &[(0, p1)]);
    let quad = |x0: f32, x1: f32, t: u32| DrawQuad {
        dst: [x0, 0.0, x1, 4.0],
        uv: [0.0, 0.0, 1.0, 1.0],
        uv_corners: None,
        texture: t,
        color: [1.0; 4],
        frame_alpha: 1.0,
        z: None,
    };
    let list = DrawList {
        quads: vec![quad(0.0, 4.0, 0), quad(4.0, 8.0, 1)],
        textures: vec!["idx://t0".to_owned(), "idx://t1".to_owned()],
        texture_flags: vec![war3::render::UI_TEXTURE_FLAGS_BASE; 2],
        texture_modes: Vec::new(),
    };
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 8, 4);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("identity-idx-enc"),
    });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut encoder,
            &view,
            &list,
            &[t0, t1],
            Some(CLEAR),
            MAX_QUADS_PER_BATCH,
        )
        .expect("identity idx direct");
    queue.submit(Some(encoder.finish()));
    let frame = read_target(&device, &queue, &target);
    for y in 0..4usize {
        for x in 0..8usize {
            let px = &frame[(y * 8 + x) * 4..][..4];
            let want = if x < 4 { texel0 } else { texel1 };
            assert_eq!(
                px, &want,
                "({x},{y}) 左半==t0 纹素/右半==t1 纹素（下标内容映射）"
            );
        }
    }
}

/// `texture_flags` 长度不足（外部手构列表合法态，`DrawList` 文档语义＝全
/// 缺省 0x11/CLAMP_TO_EDGE）——backend 建组三处 `.unwrap_or(
/// UI_TEXTURE_FLAGS_BASE)` 的像素级锁（等价承诺 7）：空 flags==显式 [0x11]
/// 逐位全等；UV 越界面 [0,0,2,2] 下与平铺轨 0x1D 可分辨（缺省不落 REPEAT）。
/// 缓存开启路径（刀D 键含 flags）同锁。
#[test]
fn direct_flags_default_when_short() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let texture = program_texture(&device, &queue, 4, 4, 5);
    let mk = |flags: Vec<u8>| DrawList {
        quads: vec![DrawQuad {
            dst: [0.0, 0.0, 8.0, 8.0],
            uv: [0.0, 0.0, 2.0, 2.0], // 越界 UV：REPEAT 环绕 vs CLAMP 边缘延拓可分辨。
            uv_corners: None,
            texture: 0,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        }],
        textures: vec!["flags://t".to_owned()],
        texture_flags: flags,
        texture_modes: Vec::new(),
    };
    let render = |renderer: &mut GpuUiRenderer, list: &DrawList| -> Vec<u8> {
        let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 8, 8);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("flags-default-enc"),
        });
        renderer
            .render_list_to_view(
                &device,
                &queue,
                &mut encoder,
                &view,
                list,
                std::slice::from_ref(&texture),
                Some(CLEAR),
                MAX_QUADS_PER_BATCH,
            )
            .expect("flags default render");
        queue.submit(Some(encoder.finish()));
        read_target(&device, &queue, &target)
    };
    // 逐帧路径（刀C）：空 flags==显式 0x11。
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let defaulted = render(&mut renderer, &mk(vec![]));
    let clamped = render(
        &mut renderer,
        &mk(vec![war3::render::UI_TEXTURE_FLAGS_BASE]),
    );
    assert_eq!(
        defaulted, clamped,
        "texture_flags 长度不足==显式 0x11（缺省 CLAMP_TO_EDGE）逐位全等"
    );
    // 可分辨性：同 UV 越界面平铺轨（0x1D）≠钳制轨（REPEAT 环绕 vs 边缘延拓）。
    let tiled = render(
        &mut renderer,
        &mk(vec![war3::render::UI_TEXTURE_FLAGS_BASE | 0xC]),
    );
    assert_ne!(clamped, tiled, "缺省不落平铺轨（CLAMP≠REPEAT 可观察）");
    // 缓存路径（刀D）同锁：同对象同 epoch，缺省 flags 键不漂移。
    let mut cached = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    cached.set_texture_epoch(3);
    let cached_default = render(&mut cached, &mk(vec![]));
    assert_eq!(cached_default, clamped, "缓存路径缺省==0x11 同帧");
}

/// clear→Load 叠加：pass1 Clear 画前半+pass2 Load 画后半 == 单 pass Clear
/// 画全部（shell「clear→内容」两 pass 结构承载；两次 submit 之间 write_buffer
/// 的队列序保证 pass1/pass2 各读各的顶点载荷）。
#[test]
fn direct_load_pass_stacking() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (list, dims) = program_draw_list();
    let textures = program_textures(&device, &queue, &dims);
    let split = 4;
    let first = DrawList {
        quads: list.quads[..split].to_vec(),
        textures: list.textures.clone(),
        texture_flags: list.texture_flags.clone(),
        texture_modes: Vec::new(),
    };
    let second = DrawList {
        quads: list.quads[split..].to_vec(),
        textures: list.textures.clone(),
        texture_flags: list.texture_flags.clone(),
        texture_modes: Vec::new(),
    };
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 64, 64);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    // pass1：Clear + 前半。
    let mut enc1 = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("load-enc1"),
    });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut enc1,
            &view,
            &first,
            &textures,
            Some(CLEAR),
            MAX_QUADS_PER_BATCH,
        )
        .expect("pass1");
    queue.submit(Some(enc1.finish()));
    // pass2：Load + 后半（write_buffer 在 submit(enc1) 后入队——时间线正确）。
    let mut enc2 = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("load-enc2"),
    });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut enc2,
            &view,
            &second,
            &textures,
            None,
            MAX_QUADS_PER_BATCH,
        )
        .expect("pass2");
    queue.submit(Some(enc2.finish()));
    let stacked = read_target(&device, &queue, &target);
    // 参照：单 pass Clear 画全部（离屏路径）。
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let single = pipeline
        .render_list_to_rgba8(&device, &queue, &list, &textures, 64, 64)
        .expect("single");
    assert_eq!(stacked, single, "clear→Load 叠加 == 单 pass 全量");
}

/// 小批分段：max_quads_per_batch=2 强制切段 == 缺省段（分段 draw 区间正确性）。
#[test]
fn direct_small_batches_equivalence() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (list, dims) = program_draw_list();
    let textures = program_textures(&device, &queue, &dims);
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 64, 64);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("small-batch-enc"),
    });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut encoder,
            &view,
            &list,
            &textures,
            Some(CLEAR),
            2,
        )
        .expect("small batches");
    queue.submit(Some(encoder.finish()));
    let small = read_target(&device, &queue, &target);
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let full = pipeline
        .render_list_to_rgba8(&device, &queue, &list, &textures, 64, 64)
        .expect("full");
    assert_eq!(small, full, "小批分段绘制 == 逐 quad（painter 序保持）");
}

/// Bgra8Unorm 目标：buffer 读回 == Rgba8Unorm 结果的 R/B 分量交换（格式
/// 适配形状锚；wgpu 格式内存序 B,G,R,A）。
#[test]
fn direct_bgra8_swizzle() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (list, dims) = program_draw_list();
    let textures = program_textures(&device, &queue, &dims);
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let rgba_ref = pipeline
        .render_list_to_rgba8(&device, &queue, &list, &textures, 64, 64)
        .expect("rgba ref");
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Bgra8Unorm);
    let target = make_target(&device, wgpu::TextureFormat::Bgra8Unorm, 64, 64);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("bgra-enc"),
    });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut encoder,
            &view,
            &list,
            &textures,
            Some(CLEAR),
            MAX_QUADS_PER_BATCH,
        )
        .expect("bgra direct");
    queue.submit(Some(encoder.finish()));
    let bgra = read_target(&device, &queue, &target);
    // 格式重排在 WARP 下与 RGBA 逐像素满足 swap(0,2)。
    let swapped_ok = rgba_ref
        .chunks_exact(4)
        .zip(bgra.chunks_exact(4))
        .all(|(r, b)| r[0] == b[2] && r[1] == b[1] && r[2] == b[0] && r[3] == b[3]);
    assert!(swapped_ok, "Bgra8 直绘 == Rgba8 参照的 R/B 交换");
}

/// sRGB 目标补偿（等价承诺 4b，菜单层合成契约刀）：同一 DrawList 直绘到
/// Rgba8UnormSrgb 目标（管线走写侧 encode 抵消着色器变体）read back 与
/// Rgba8Unorm 结果**逐通道有界偏差 ≤1/255**。证据契约：原版固定管线 GL
/// （E-0022/E-0106 设备状态面）无帧缓冲 gamma 转换，gamma 消费在显示
/// ramp（E-0175 SetDeviceGammaRamp 设备面）——sRGB surface 的逐像素 encode
/// 属 wgpu 目标格式机械行为，须抵消以贴近非 sRGB 契约。补偿=shader 输出
/// 前 sRGB→线性逆传递（IEC 61966-2-1 标准分段式）；**WARP 实测**：写侧
/// encode 的硬件实现与标准逆式在 8-bit 量化边界存在 ±1/255 偏差（逐位
/// 全等首次断言红、逐像素差分定界——encode∘decode 数值上非精确互逆），
/// 无补偿时偏差可达 ~60/255（0.5→sRGB 0.735），补偿面为证据面更忠实
/// 承载；有界锚=确定性（双 run 同值）+披露边界，不冒充逐位。
#[test]
fn direct_srgb_target_matches_unorm() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (list, dims) = program_draw_list();
    let textures = program_textures(&device, &queue, &dims);
    // 参照：Rgba8Unorm 直绘。
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 64, 64);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("srgb-ref-enc"),
    });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut encoder,
            &view,
            &list,
            &textures,
            Some(CLEAR),
            MAX_QUADS_PER_BATCH,
        )
        .expect("unorm ref");
    queue.submit(Some(encoder.finish()));
    let unorm = read_target(&device, &queue, &target);
    // 同渲染器 ensure_format 换 sRGB 管线（surface 重配同机械路径）。
    renderer.ensure_format(&device, &queue, wgpu::TextureFormat::Rgba8UnormSrgb);
    assert_eq!(renderer.format(), wgpu::TextureFormat::Rgba8UnormSrgb);
    let srgb_target = make_target(&device, wgpu::TextureFormat::Rgba8UnormSrgb, 64, 64);
    let srgb_view = srgb_target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut enc2 = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("srgb-enc"),
    });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut enc2,
            &srgb_view,
            &list,
            &textures,
            Some(CLEAR),
            MAX_QUADS_PER_BATCH,
        )
        .expect("srgb direct");
    queue.submit(Some(enc2.finish()));
    let srgb = read_target(&device, &queue, &srgb_target);
    // 有界偏差锚：逐像素逐通道 |Δ| ≤ 1（alpha 恒等）；记录 max 供审计。
    let mut max_delta = 0i32;
    let mut alpha_mismatch = 0usize;
    for (l, r) in srgb.chunks_exact(4).zip(unorm.chunks_exact(4)) {
        for c in 0..3 {
            max_delta = max_delta.max((l[c] as i32 - r[c] as i32).abs());
        }
        if l[3] != r[3] {
            alpha_mismatch += 1;
        }
    }
    assert_eq!(alpha_mismatch, 0, "alpha 通道不经 encode，须恒等");
    assert!(
        max_delta <= 1,
        "sRGB 补偿偏差越界（max|Δ|={max_delta} >1/255）——WARP 写侧 encode \
         与标准逆式的量化边界差超出披露域"
    );
}

/// 空 DrawList：Clear 生效（整帧同色清屏）——与离屏路径空列表行为同形。
/// 颜色值不精确断言（f32 clear→unorm 的实现级舍入未消费，只断言全帧一致
/// +B 通道>G 通道>R 通道的序关系可观察）。
#[test]
fn direct_empty_list_clears() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 16, 16);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("empty-enc"),
    });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut encoder,
            &view,
            &DrawList::default(),
            &[],
            Some(wgpu::Color {
                r: 0.25,
                g: 0.5,
                b: 0.75,
                a: 1.0,
            }),
            MAX_QUADS_PER_BATCH,
        )
        .expect("empty");
    queue.submit(Some(encoder.finish()));
    let frame = read_target(&device, &queue, &target);
    let first = &frame[..4];
    assert!(frame.chunks_exact(4).all(|p| p == first), "空列表=纯清屏帧");
    assert_eq!(first[3], 255, "alpha=1.0 清屏");
    assert!(
        first[2] > first[1] && first[1] > first[0] && first[0] > 0,
        "通道序 0.25<0.5<0.75 可观察：{first:?}"
    );
}

/// 空 DrawList 短路（资源生命周期刀A）：quads 空时纹理表在场与否输出帧
/// 字节全等——bind group 属「创建未绑定」对象，跳过创建不改变像素
/// （刀A 契约的直接承载：短路分支在纹理表非空下走过）。
#[test]
fn direct_empty_list_texture_table_irrelevant() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (list, dims) = program_draw_list();
    let textures = program_textures(&device, &queue, &dims);
    let empty_with_table = DrawList {
        quads: vec![],
        textures: list.textures.clone(),
        texture_flags: list.texture_flags.clone(),
        texture_modes: Vec::new(),
    };
    let render = |list: &DrawList, textures: &[wgpu::Texture]| -> Vec<u8> {
        let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 32, 32);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("empty-table-enc"),
        });
        renderer
            .render_list_to_view(
                &device,
                &queue,
                &mut encoder,
                &view,
                list,
                textures,
                Some(CLEAR),
                MAX_QUADS_PER_BATCH,
            )
            .expect("empty render");
        queue.submit(Some(encoder.finish()));
        read_target(&device, &queue, &target)
    };
    let a = render(&empty_with_table, &textures);
    let b = render(&DrawList::default(), &[]);
    assert_eq!(
        a, b,
        "空列表：纹理表在场（短路不建 bind group）==缺席，字节全等"
    );
    // 且为纯清屏帧（背景点=清屏色）。
    assert!(a.chunks_exact(4).all(|p| p == &[0, 0, 0, 0]), "纯清屏");
}

/// 缓冲增长：超初始容量的 DrawList（>256 quad）触发重建并仍逐位恒等。
#[test]
fn direct_buffer_growth_large_list() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    // 300 quad 同纹理+递进错位（初始容量 256 之上；painter 序可观察）。
    let mut quads = Vec::new();
    for i in 0..300u32 {
        let x = (i % 30) as f32 * 2.0;
        let y = (i / 30) as f32 * 4.0;
        quads.push(DrawQuad {
            dst: [x, y, x + 4.0, y + 4.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 0,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        });
    }
    let list = DrawList {
        quads,
        textures: vec!["prog://growth".into()],
        texture_flags: vec![0x11],
        texture_modes: Vec::new(),
    };
    let textures = vec![program_texture(&device, &queue, 4, 4, 9)];
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 64, 64);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("growth-enc"),
    });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut encoder,
            &view,
            &list,
            &textures,
            Some(CLEAR),
            MAX_QUADS_PER_BATCH,
        )
        .expect("growth");
    queue.submit(Some(encoder.finish()));
    let direct = read_target(&device, &queue, &target);
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let offscreen = pipeline
        .render_list_to_rgba8(&device, &queue, &list, &textures, 64, 64)
        .expect("offscreen growth");
    assert_eq!(direct, offscreen, "缓冲增长后双路径仍逐位全等（300 quad）");
}

// ── 真档链（语料在场时） ──

/// 真档全链（frameui_e0216 装配先例：FrameDef.toc→MainMenuFrame→arena）。
fn menu_chain() -> Option<(FrameTree, FrameArena, FrameId)> {
    let Some(game) = read_corpus_or_skip("Game.dll", GAME_DLL_SHA256) else {
        return None;
    };
    if !Path::new(INSTALL).join("war3.mpq").exists() {
        println!("skip-with-reason：缺基准语料 war3.mpq（真档链锚不适用）");
        return None;
    }
    let pe = PeImage::parse(&game).expect("Game.dll PE 解析");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc");
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .expect("TOC UTF-8")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    assert_eq!(paths.len(), 63, "E-0010 TOC identity");
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("语料装载");
    let compiler = defs.compiler().expect("编译器");
    let tree = compiler
        .build("MainMenuFrame", &dfa, &faces)
        .expect("MainMenuFrame 定义树");
    let def_root = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&def_root);
    Some((tree, arena, root))
}

/// 真档主菜单链双路径恒等+双 run 确定性（E-0216 既有像素锚的直绘面复验）。
#[test]
fn real_tree_direct_equals_offscreen() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let list = walk_screen(&arena, &tree, root, host, 800.0, |node| {
        war3::render::backdrop_background(node).map(str::to_owned)
    });
    assert_eq!(
        list.quads.len(),
        87,
        "E-0222 迁移后 8 基线+ControlBackdrop 绑定面 79（E-0223 2026-12-01 勘误，frameui_e0216 同锚）"
    );
    // 真档贴图上传。
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let crypt = CryptTable::new();
    let mut textures = Vec::new();
    for path in &list.textures {
        let raw = archive
            .read_file(&crypt, path.as_bytes())
            .unwrap_or_else(|e| panic!("读 {path} 失败: {e}"));
        let surface = war3::assetflow::decode_blp_bytes(&raw, 0).expect("BLP mip0 解码");
        let payload = war3::render::rgba8_payload(&surface.pixels, 0).expect("上传载荷");
        textures.push(upload_rgba8_mips(
            &device,
            &queue,
            surface.width,
            surface.height,
            &[(0, payload)],
        ));
    }
    // 离屏参照。
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let offscreen = pipeline
        .render_list_to_rgba8(&device, &queue, &list, &textures, 800, 600)
        .expect("offscreen");
    // 直绘 ×2（双 run 确定性+恒等）。
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let mut render_direct = || {
        let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 800, 600);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("real-direct-enc"),
        });
        renderer
            .render_list_to_view(
                &device,
                &queue,
                &mut encoder,
                &view,
                &list,
                &textures,
                Some(CLEAR),
                MAX_QUADS_PER_BATCH,
            )
            .expect("direct");
        queue.submit(Some(encoder.finish()));
        read_target(&device, &queue, &target)
    };
    let a = render_direct();
    let b = render_direct();
    assert_eq!(a, b, "直绘双 run 逐位全等（WARP 确定性）");
    assert_eq!(a, offscreen, "真档链双路径逐位全等（8 quad 主菜单）");
}

/// **w46·UI alpha 混合消费锚（E-0223⑤ 语义×E-0234 表对档 2）**：
/// mode 2（BLEND）＝RGB `(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)` + α 通道覆盖
/// 累加 `(ONE, ONE_MINUS_SRC_ALPHA)`（UI-BLEND-A-FIX-W：目标 α＝覆盖度
/// `a_s+a_d(1−a_s)`，产品两段合成 RGB 等价充要条件——E-0223 注记六载体
/// 框架延伸；修前锚＝α 自混 `a²+d(1−a)` 的 191，随本刀重制退役）+
/// alpha test `GL_GREATER 4/255` discard；mode 0＝不透明（混合/α test
/// 双关）。α 因子定性精化（RENDER-EV-84a 事实⑤）：引擎真值＝glBlendFunc
/// 非 separate 的 α 自混形（静态闭合）——空底臂 α=128（覆盖累加）≠自混
/// 64＝两式判别锚。α 阶梯 4 texel（0 / 2〔≤ref 丢弃〕/ 128 / 255）×两底：
/// - 不透明底：α=0、α=2（≤4/255）→ discard → 底色逐字节保留；
/// - 不透明底 α=128 → RGB `src·a + dst·(1−a)`±2、**α=255**（0.502+1×0.498
///   ＝覆盖度 1，场景零渗漏）；
/// - **空底臂**（修前单式 α=64 的判别锚）：α=128 → RGB `src·a`±2、**α=128**
///   （覆盖度=自身；单式下 64≠128 唯一区分两式）；
/// - α=255 → src 直写；
/// - 同 list 直绘路径 == 离屏逐位（双管线两路径同选）。
#[test]
fn blend2_mode_semantics_e0223_e0234() {
    let Some((device, queue)) = warp_device() else {
        println!("SKIP_ENV：无 WARP 适配器（blend2 语义锚空转绿——真路径未执行）");
        return;
    };
    let pipe = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    // 底：全屏不透明 quad（mode 0），色 (10,20,220,255)。
    let bg_payload: Vec<u8> = [10u8, 20, 220, 255].to_vec();
    let bg_tex = upload_rgba8_mips(&device, &queue, 1, 1, &[(0, bg_payload.clone())]);
    // 前景：4×1 α 阶梯（RGB=(200,40,80)）mode 2。
    let fg_payload: Vec<u8> = vec![
        200, 40, 80, 0, // α=0 → discard
        200, 40, 80, 2, // α=2 ≤4/255 → discard（GL_GREATER 严格大于）
        200, 40, 80, 128, // α=128 → 半混
        200, 40, 80, 255, // α=255 → 直写
    ];
    let fg_tex = upload_rgba8_mips(&device, &queue, 4, 1, &[(0, fg_payload.clone())]);
    let quad = |dst: [f32; 4], tex: u32, uv: [f32; 4]| DrawQuad {
        dst,
        uv,
        uv_corners: None,
        texture: tex,
        color: [1.0; 4],
        frame_alpha: 1.0,
        z: None,
    };
    let list = DrawList {
        quads: vec![
            quad([0.0, 0.0, 4.0, 1.0], 0, [0.0, 0.0, 1.0, 1.0]),
            quad([0.0, 0.0, 4.0, 1.0], 1, [0.0, 0.0, 1.0, 1.0]),
        ],
        textures: vec!["bg".into(), "fg".into()],
        texture_flags: vec![0x11, 0x11],
        // mode 0=底（不透明）/mode 2=前景（BLEND 档 2）——E-0223⑤。
        texture_modes: vec![0, 2],
    };
    let px = pipe
        .render_list_to_rgba8(
            &device,
            &queue,
            &list,
            &[bg_tex.clone(), fg_tex.clone()],
            4,
            1,
        )
        .expect("blend render");
    let px_at = |x: usize| (px[x * 4], px[x * 4 + 1], px[x * 4 + 2], px[x * 4 + 3]);
    // col0/col1：discard → 底色逐字节（含 α=255）。
    assert_eq!(px_at(0), (10, 20, 220, 255), "α=0 → discard 保底");
    assert_eq!(px_at(1), (10, 20, 220, 255), "α=2≤4/255 → discard 保底");
    // col3：α=255 → src 直写。
    assert_eq!(px_at(3), (200, 40, 80, 255), "α=255 → src 直写");
    // col2：α=128 半混（f32 混合+UNORM 量化——±2 容差）。RGB=src·a+dst·
    // (1−a)（RGB 对不变）；α 通道=覆盖累加 `(ONE, ONE_MINUS_SRC_ALPHA)`：
    // a_s+a_d(1−a_s)=0.502+1×0.498=1.0 → 255（不透明底全盖＝场景零渗漏；
    // 修前单式自混 191=255af²+255(1−af) 随 UI-BLEND-A-FIX-W 锚重制退役）。
    let (r, g, b, a) = px_at(2);
    let af = 128.0f32 / 255.0;
    let exp = |s: u8, d: u8| (s as f32 * af + d as f32 * (1.0 - af)) as u8;
    assert!((r as i32 - exp(200, 10) as i32).abs() <= 2, "r={r}");
    assert!((g as i32 - exp(40, 20) as i32).abs() <= 2, "g={g}");
    assert!((b as i32 - exp(80, 220) as i32).abs() <= 2, "b={b}");
    let exp_a = (255.0 * af + 255.0 * (1.0 - af)) as u8;
    assert!(
        (a as i32 - exp_a as i32).abs() <= 2,
        "α 通道覆盖累加（不透明底全盖）a={a} exp={exp_a}"
    );
    // 空底臂：前景 quad 单独入透明目标——覆盖度判别锚。α=128 → RGB=src·a
    // （dst=0）、α=a_s=0.502→128；修前单式此处 α=64（255af²），128≠64 唯一
    // 区分覆盖累加与自混两式。
    let fg_list = DrawList {
        quads: vec![quad([0.0, 0.0, 4.0, 1.0], 0, [0.0, 0.0, 1.0, 1.0])],
        textures: vec!["fg".into()],
        texture_flags: vec![0x11],
        texture_modes: vec![2],
    };
    let px_empty = pipe
        .render_list_to_rgba8(&device, &queue, &fg_list, &[fg_tex.clone()], 4, 1)
        .expect("blend empty-bg render");
    let pe = |x: usize| {
        (
            px_empty[x * 4],
            px_empty[x * 4 + 1],
            px_empty[x * 4 + 2],
            px_empty[x * 4 + 3],
        )
    };
    assert_eq!(pe(0), (0, 0, 0, 0), "空底 α=0 → discard 保清屏");
    assert_eq!(pe(1), (0, 0, 0, 0), "空底 α=2 → discard 保清屏");
    {
        let (r, g, b, a) = pe(2);
        let exp_s = |s: u8| (s as f32 * af) as u8;
        assert!((r as i32 - exp_s(200) as i32).abs() <= 2, "空底 r={r}");
        assert!((g as i32 - exp_s(40) as i32).abs() <= 2, "空底 g={g}");
        assert!((b as i32 - exp_s(80) as i32).abs() <= 2, "空底 b={b}");
        let exp_cover = (255.0 * af) as u8;
        assert!(
            (a as i32 - exp_cover as i32).abs() <= 2,
            "空底 α=覆盖度自身（单式 64 的判别锚）a={a} exp={exp_cover}"
        );
    }
    assert_eq!(pe(3), (200, 40, 80, 255), "空底 α=255 → src 直写");
    // 双路径恒等：直绘（同 mode 选管）== 离屏逐位。
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 4, 1);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("blend2-eq-enc"),
    });
    let mut ui = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    ui.render_list_to_view(
        &device,
        &queue,
        &mut encoder,
        &target.create_view(&wgpu::TextureViewDescriptor::default()),
        &list,
        &[bg_tex, fg_tex],
        None,
        MAX_QUADS_PER_BATCH,
    )
    .expect("blend direct");
    queue.submit([encoder.finish()]);
    let direct = read_target(&device, &queue, &target);
    assert_eq!(direct, px, "blend2 双路径逐位恒等");
}

/// ALPHAKEY 档 1 语义锚（RENDER-EV-90-C；E-0234 表对档 1=(0x302,0x303)=
/// (SRC_ALPHA, ONE_MINUS_SRC_ALPHA)＝与档 2 同因子对〔BLEND_SRC/DST_E0234
/// 档 1 与档 2 全等〕＋alpha ref 表档 1=192）：
/// - discard 门（GL_GREATER 严格大于，`alpha_test_ref_e0234(1)` 单源字面
///   192×0.003921569）：α=0/128/192 全 discard 保底——α=128 判别锚（mode 2
///   同 α 半混，见 blend2_mode_semantics col2；192 阈值唯一区分 ALPHAKEY
///   与 BLEND）；α=192==ref → 严格大于不过检=discard（若误用档 2 阈值 4
///   则此格被画＝红）；
/// - α=255 → src 直写；
/// - 空底臂：α=255 → 覆盖 α=255（覆盖累加承载同 blend2），余格清屏；
/// - 同 list 直绘路径 == 离屏逐位（mode 1 直绘选管同源）。
#[test]
fn alphakey_mode_semantics_e0223_e0234() {
    let Some((device, queue)) = warp_device() else {
        println!("SKIP_ENV：无 WARP 适配器（alphakey 语义锚空转绿——真路径未执行）");
        return;
    };
    let pipe = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    // 底：全屏不透明 quad（mode 0），色 (10,20,220,255)。
    let bg_payload: Vec<u8> = [10u8, 20, 220, 255].to_vec();
    let bg_tex = upload_rgba8_mips(&device, &queue, 1, 1, &[(0, bg_payload.clone())]);
    // 前景：4×1 α 阶梯（RGB=(200,40,80)）mode 1。
    let fg_payload: Vec<u8> = vec![
        200, 40, 80, 0, // α=0 → discard
        200, 40, 80, 128, // α=128 ≤192/255 → discard（BLEND 判别臂）
        200, 40, 80, 192, // α=192==ref → GL_GREATER 严格大于不过检=discard
        200, 40, 80, 255, // α=255 → 直写
    ];
    let fg_tex = upload_rgba8_mips(&device, &queue, 4, 1, &[(0, fg_payload.clone())]);
    let quad = |dst: [f32; 4], tex: u32, uv: [f32; 4]| DrawQuad {
        dst,
        uv,
        uv_corners: None,
        texture: tex,
        color: [1.0; 4],
        frame_alpha: 1.0,
        z: None,
    };
    let list = DrawList {
        quads: vec![
            quad([0.0, 0.0, 4.0, 1.0], 0, [0.0, 0.0, 1.0, 1.0]),
            quad([0.0, 0.0, 4.0, 1.0], 1, [0.0, 0.0, 1.0, 1.0]),
        ],
        textures: vec!["bg".into(), "fg".into()],
        texture_flags: vec![0x11, 0x11],
        // mode 0=底（不透明）/mode 1=前景（ALPHAKEY 档 1）——E-0085⑤。
        texture_modes: vec![0, 1],
    };
    let px = pipe
        .render_list_to_rgba8(
            &device,
            &queue,
            &list,
            &[bg_tex.clone(), fg_tex.clone()],
            4,
            1,
        )
        .expect("alphakey render");
    let px_at = |x: usize| (px[x * 4], px[x * 4 + 1], px[x * 4 + 2], px[x * 4 + 3]);
    assert_eq!(px_at(0), (10, 20, 220, 255), "α=0 → discard 保底");
    assert_eq!(
        px_at(1),
        (10, 20, 220, 255),
        "α=128≤192/255 → discard 保底（BLEND 判别）"
    );
    assert_eq!(
        px_at(2),
        (10, 20, 220, 255),
        "α=192==ref → GL_GREATER 严格大于不过检"
    );
    assert_eq!(px_at(3), (200, 40, 80, 255), "α=255 → src 直写");
    // 空底臂：前景 quad 单独入透明目标——覆盖累加承载同 blend2。
    let fg_list = DrawList {
        quads: vec![quad([0.0, 0.0, 4.0, 1.0], 0, [0.0, 0.0, 1.0, 1.0])],
        textures: vec!["fg".into()],
        texture_flags: vec![0x11],
        texture_modes: vec![1],
    };
    let px_empty = pipe
        .render_list_to_rgba8(&device, &queue, &fg_list, &[fg_tex.clone()], 4, 1)
        .expect("alphakey empty-bg render");
    let pe = |x: usize| {
        (
            px_empty[x * 4],
            px_empty[x * 4 + 1],
            px_empty[x * 4 + 2],
            px_empty[x * 4 + 3],
        )
    };
    assert_eq!(pe(0), (0, 0, 0, 0), "空底 α=0 → discard 保清屏");
    assert_eq!(pe(1), (0, 0, 0, 0), "空底 α=128 → discard 保清屏");
    assert_eq!(pe(2), (0, 0, 0, 0), "空底 α=192 → discard 保清屏");
    assert_eq!(
        pe(3),
        (200, 40, 80, 255),
        "空底 α=255 → src 直写+覆盖 α=255"
    );
    // 双路径恒等：直绘（同 mode 选管）== 离屏逐位。
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 4, 1);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("alphakey-eq-enc"),
    });
    let mut ui = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    ui.render_list_to_view(
        &device,
        &queue,
        &mut encoder,
        &target.create_view(&wgpu::TextureViewDescriptor::default()),
        &list,
        &[bg_tex, fg_tex],
        None,
        MAX_QUADS_PER_BATCH,
    )
    .expect("alphakey direct");
    queue.submit([encoder.finish()]);
    let direct = read_target(&device, &queue, &target);
    assert_eq!(direct, px, "alphakey 双路径逐位恒等");
}

/// ADD 档 3 语义锚（RENDER-EV-90-C；E-0234 表对档 3=(0x302,1)=(SRC_ALPHA,
/// ONE)＝加色，引擎单段语义 F'=F+src·a；alpha ref 档 3=4）：
/// - 空底臂（透明清屏）：discard 门 α=0/2（ref 4＝shader 模块复用 blend2
///   断言）；α=128 → RGB=src·a 预乘贡献、**目标 α=0**（清屏透出＝(ZERO,
///   ONE) 承载锚——加色 quad 不贡献覆盖度；误用 (SrcAlpha, ONE) α 通道得
///   64、覆盖累加得 128，均红）；α=255 → RGB=src、α=0；
/// - 假场景臂（底 mode 0 色 S → mode 2 半混 α=128 → mode 3 α=255）：合成
///   序=引擎单段 F2=S(1−a1)+q1·a1+q2·1 逐项（跨模式交错序 RGB 逐项等价
///   推导锚）；α 通道=255（不透明底全盖）；
/// - 同 list 直绘路径 == 离屏逐位（mode 3 直绘选管同源）。
#[test]
fn add_mode_semantics_e0223_e0234() {
    let Some((device, queue)) = warp_device() else {
        println!("SKIP_ENV：无 WARP 适配器（add 语义锚空转绿——真路径未执行）");
        return;
    };
    let pipe = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    // 空底臂：4×1 α 阶梯（RGB=(200,40,80)）mode 3。
    let fg_payload: Vec<u8> = vec![
        200, 40, 80, 0, // α=0 → discard
        200, 40, 80, 2, // α=2 ≤4/255 → discard（ref 4 同档 2）
        200, 40, 80, 128, // α=128 → 预乘贡献+α 通道不动
        200, 40, 80, 255, // α=255 → src·1+α 通道不动
    ];
    let fg_tex = upload_rgba8_mips(&device, &queue, 4, 1, &[(0, fg_payload.clone())]);
    let quad = |dst: [f32; 4], tex: u32, uv: [f32; 4]| DrawQuad {
        dst,
        uv,
        uv_corners: None,
        texture: tex,
        color: [1.0; 4],
        frame_alpha: 1.0,
        z: None,
    };
    let add_list = DrawList {
        quads: vec![quad([0.0, 0.0, 4.0, 1.0], 0, [0.0, 0.0, 1.0, 1.0])],
        textures: vec!["fg".into()],
        texture_flags: vec![0x11],
        texture_modes: vec![3],
    };
    let px_empty = pipe
        .render_list_to_rgba8(&device, &queue, &add_list, &[fg_tex.clone()], 4, 1)
        .expect("add empty-bg render");
    let pe = |x: usize| {
        (
            px_empty[x * 4],
            px_empty[x * 4 + 1],
            px_empty[x * 4 + 2],
            px_empty[x * 4 + 3],
        )
    };
    assert_eq!(pe(0), (0, 0, 0, 0), "空底 α=0 → discard 保清屏");
    assert_eq!(pe(1), (0, 0, 0, 0), "空底 α=2≤4/255 → discard 保清屏");
    {
        let (r, g, b, a) = pe(2);
        let af = 128.0f32 / 255.0;
        let exp_s = |s: u8| (s as f32 * af) as u8;
        assert!((r as i32 - exp_s(200) as i32).abs() <= 2, "空底 r={r}");
        assert!((g as i32 - exp_s(40) as i32).abs() <= 2, "空底 g={g}");
        assert!((b as i32 - exp_s(80) as i32).abs() <= 2, "空底 b={b}");
        assert_eq!(
            a, 0,
            "空底 α 通道不动（(ZERO,ONE) 承载锚；误用其他式得 64/128）"
        );
    }
    {
        let (r, g, b, a) = pe(3);
        assert!((r as i32 - 200).abs() <= 2, "空底 r={r}");
        assert!((g as i32 - 40).abs() <= 2, "空底 g={g}");
        assert!((b as i32 - 80).abs() <= 2, "空底 b={b}");
        assert_eq!(a, 0, "空底 α=255 加色 → α 通道仍 0（清屏透出）");
    }
    // 假场景臂：底 mode 0（色 S）→ mode 2 半混（α=128）→ mode 3 加色
    // （α=255）。合成=引擎单段 F2=S(1−a1)+q1·a1+q2·1 逐项。
    let bg_payload: Vec<u8> = [10u8, 20, 220, 255].to_vec();
    let bg_tex = upload_rgba8_mips(&device, &queue, 1, 1, &[(0, bg_payload.clone())]);
    let mid_payload: Vec<u8> = [200u8, 40, 80, 128].to_vec();
    let mid_tex = upload_rgba8_mips(&device, &queue, 1, 1, &[(0, mid_payload.clone())]);
    let add_payload: Vec<u8> = [200u8, 40, 80, 255].to_vec();
    let add_tex = upload_rgba8_mips(&device, &queue, 1, 1, &[(0, add_payload.clone())]);
    let list = DrawList {
        quads: vec![
            quad([0.0, 0.0, 1.0, 1.0], 0, [0.0, 0.0, 1.0, 1.0]),
            quad([0.0, 0.0, 1.0, 1.0], 1, [0.0, 0.0, 1.0, 1.0]),
            quad([0.0, 0.0, 1.0, 1.0], 2, [0.0, 0.0, 1.0, 1.0]),
        ],
        textures: vec!["bg".into(), "mid".into(), "add".into()],
        texture_flags: vec![0x11, 0x11, 0x11],
        // mode 0=底（不透明）/1=mid（BLEND 半混）/2=加色（ADD）。
        texture_modes: vec![0, 2, 3],
    };
    let px = pipe
        .render_list_to_rgba8(
            &device,
            &queue,
            &list,
            &[bg_tex.clone(), mid_tex.clone(), add_tex.clone()],
            1,
            1,
        )
        .expect("add scene render");
    let (r, g, b, a) = (px[0], px[1], px[2], px[3]);
    let af = 128.0f32 / 255.0;
    // 引擎单段序：F=S；F1=q1·a1+S(1−a1)（mode 2）；F2=F1+q2·1（mode 3）。
    // f32 混合逐项求和（0–255 标度，255 钳制＝r 超 1.0 面），±2 量化容差。
    let exp = |terms: [f32; 3]| terms.iter().sum::<f32>().min(255.0) as u8;
    let er = exp([200.0 * af, 10.0 * (1.0 - af), 200.0]);
    let eg = exp([40.0 * af, 20.0 * (1.0 - af), 40.0]);
    let eb = exp([80.0 * af, 220.0 * (1.0 - af), 80.0]);
    assert!(
        (r as i32 - er as i32).abs() <= 2,
        "r={r} exp={er}（255 钳制面）"
    );
    assert!((g as i32 - eg as i32).abs() <= 2, "g={g} exp={eg}");
    assert!((b as i32 - eb as i32).abs() <= 2, "b={b} exp={eb}");
    assert_eq!(a, 255, "不透明底全盖（α 通道覆盖语义）");
    // 双路径恒等：直绘（同 mode 选管）== 离屏逐位。
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 1, 1);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("add-eq-enc"),
    });
    let mut ui = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    ui.render_list_to_view(
        &device,
        &queue,
        &mut encoder,
        &target.create_view(&wgpu::TextureViewDescriptor::default()),
        &list,
        &[bg_tex, mid_tex, add_tex],
        None,
        MAX_QUADS_PER_BATCH,
    )
    .expect("add direct");
    queue.submit([encoder.finish()]);
    let direct = read_target(&device, &queue, &target);
    assert_eq!(direct, px, "add 双路径逐位恒等");
}

/// 常态 2D UI `GL_ALWAYS` z-不变性＋档 4/5 承载沿留机械锚（RENDER-EV-96-C；
/// 消费 E-0223 RENDER-EV-95 事实①② 与 RENDER-EV-90-C 承载边界，零行为改动）：
/// - **常态 2D UI z-不变性**：RENDER-EV-95 事实①② 闭式收口——`CSimpleTop` 槽11
///   `FUN_6f0b7e50` 装链 2 正交 `FUN_6f190000` `(-500,+500)`+列 2×−1 后，槽12
///   `FUN_6f0c0260` 发射 `z_engine=[CSimpleRegion+0x80]×(-500.0)` ⇒ `z_ndc=+[+0x80]`,
///   `z_depth=([+0x80]+1)/2`；按 `e0234:300` `eff=(1<<b)&~block&0x7f`，常态 2D UI
///   （`[+0x7c]&2==0`）保持 `record[0]=0xf`（强制关 bit2 ⇒ `eff_bit2=0` ⇒ `GL_ALWAYS`），
///   3D 世界血条（`[+0x7c]&2!=0`）清 bit2 得 `0xb`（`eff_bit2=1` ⇒ `GL_LEQUAL`）。
///   故常态 2D UI 与无深度缓冲 painter 序严格等价：无论 `DrawQuad.z` 携带近/远值
///   （`Some(-500.0)` / `Some(LAYER_BACKDROP_Z)`）还是 `None`，`assemble_quad_geometry`
///   输出逐位恒等，且 `FramePipeline`／`GpuUiRenderer` 恒由后发 quad 覆盖先发 quad。
/// - **档 4/5（MODULATE/MODULATE2X）承载边界**：两段合成 UI 层无场景底板＋语料
///   零声明，按 RENDER-EV-90-C 沿留走不透明臂——与 mode 0 逐位恒等。
#[test]
fn normal_2d_ui_z_invariant_and_modulate_fallback_e0223_ev95() {
    // 1. 静态闭式与 ~block 极性算术钉（RENDER-EV-95 事实①② / e0234:300）。
    let layer_z = war3::render::frameui::LAYER_BACKDROP_Z;
    assert_eq!(layer_z, 500.0, "链 1 层背景 z 锚＝500.0（E-0216 ④）");
    // 链 1 (0, +500): z_ndc = z/250 - 1, z_depth = z/500
    assert_eq!(layer_z / 250.0 - 1.0, 1.0, "链 1 z=500 → z_ndc=+1.0");
    assert_eq!(layer_z / 500.0, 1.0, "链 1 z=500 → z_depth=1.0");
    // 链 2 (-500, +500)+列 2×-1 配合 6f0c0260 z_engine = rec_z * (-500.0):
    // z_ndc = -z_engine/500 = +rec_z, z_depth = (rec_z + 1.0)/2.0
    for (rec_z, exp_ndc, exp_depth) in
        [(1.0f32, 1.0f32, 1.0f32), (0.0, 0.0, 0.5), (-1.0, -1.0, 0.0)]
    {
        let z_engine = rec_z * -500.0;
        let z_ndc = -z_engine / 500.0;
        let z_depth = (z_ndc + 1.0) / 2.0;
        assert_eq!(z_ndc, exp_ndc, "链 2+6f0c0260 rec_z={rec_z} → z_ndc");
        assert_eq!(z_depth, exp_depth, "链 2+6f0c0260 rec_z={rec_z} → z_depth");
    }
    let eff_bit2 = |block: u32| ((1u32 << 2) & !block & 0x7f) != 0;
    assert!(
        !eff_bit2(0x0f),
        "常态 2D UI record[0]=0xf → eff_bit2=0 → GL_ALWAYS（RENDER-EV-95 事实② 极性勘正）"
    );
    assert!(
        eff_bit2(0x0b),
        "3D 世界血条 record[0]=0xb → eff_bit2=1 → GL_LEQUAL（RENDER-EV-95 事实② 极性勘正）"
    );

    // 2. 产品几何装配 z-不变性（纯 CPU，无 WARP 亦必跑）：
    //    q0（先发）带近 z=-500.0、q1（后发）带远 z=+500.0，与全 None 逐位恒等。
    let make_quad = |tex: u32, z: Option<f32>| DrawQuad {
        dst: [0.0, 0.0, 2.0, 2.0],
        uv: [0.0, 0.0, 1.0, 1.0],
        uv_corners: None,
        texture: tex,
        color: [1.0; 4],
        frame_alpha: 1.0,
        z,
    };
    let list_none = DrawList {
        quads: vec![make_quad(0, None), make_quad(1, None)],
        textures: vec!["q0".into(), "q1".into()],
        texture_flags: vec![0x11, 0x11],
        texture_modes: vec![0, 0],
    };
    let list_z = DrawList {
        quads: vec![make_quad(0, Some(-500.0)), make_quad(1, Some(layer_z))],
        textures: vec!["q0".into(), "q1".into()],
        texture_flags: vec![0x11, 0x11],
        texture_modes: vec![0, 0],
    };
    let (v_none, i_none) = assemble_quad_geometry(&list_none, 2.0, 2.0);
    let (v_z, i_z) = assemble_quad_geometry(&list_z, 2.0, 2.0);
    assert_eq!(v_z, v_none, "常态 2D UI 顶点载荷对 DrawQuad.z 不变");
    assert_eq!(i_z, i_none, "常态 2D UI 索引载荷对 DrawQuad.z 不变");

    // 3. WARP 双路径像素验证：后发 q1（虽 z=500.0 更远）恒覆盖先发 q0（z=-500.0），
    //    且 mode 4/5 承载沿留与 mode 0 逐位恒等。
    let Some((device, queue)) = warp_device() else {
        println!("SKIP_ENV：无 WARP 适配器（EV-95 像素臂空转绿——CPU 几何与极性钉已执行）");
        return;
    };
    let pipe = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let t0 = upload_rgba8_mips(&device, &queue, 1, 1, &[(0, vec![20, 40, 200, 255])]);
    let t1 = upload_rgba8_mips(&device, &queue, 1, 1, &[(0, vec![210, 60, 30, 128])]);
    let px_none = pipe
        .render_list_to_rgba8(&device, &queue, &list_none, &[t0.clone(), t1.clone()], 2, 2)
        .expect("none render");
    let px_z = pipe
        .render_list_to_rgba8(&device, &queue, &list_z, &[t0.clone(), t1.clone()], 2, 2)
        .expect("z render");
    assert_eq!(
        px_z, px_none,
        "常态 2D UI GL_ALWAYS 等价：反序 DrawQuad.z 与 None 像素逐位恒等"
    );
    assert_eq!(
        &px_z[0..4],
        &[210, 60, 30, 128],
        "painter 序后发 q1（mode 0 不透明）直写覆盖先发 q0"
    );
    let target = make_target(&device, wgpu::TextureFormat::Rgba8Unorm, 2, 2);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("ev95-z-direct-enc"),
    });
    let mut ui = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    ui.render_list_to_view(
        &device,
        &queue,
        &mut encoder,
        &target.create_view(&wgpu::TextureViewDescriptor::default()),
        &list_z,
        &[t0.clone(), t1.clone()],
        Some(CLEAR),
        MAX_QUADS_PER_BATCH,
    )
    .expect("z direct");
    queue.submit([encoder.finish()]);
    let direct_z = read_target(&device, &queue, &target);
    assert_eq!(direct_z, px_z, "EV-95 z-不变性双路径逐位恒等");

    // mode 4 (MODULATE) / mode 5 (MODULATE2X) 架构沿留＝走不透明臂（与 mode 0 逐位恒等）。
    for mode in [4u8, 5u8] {
        let mut list_m = list_none.clone();
        list_m.texture_modes = vec![0, mode];
        let px_m = pipe
            .render_list_to_rgba8(&device, &queue, &list_m, &[t0.clone(), t1.clone()], 2, 2)
            .expect("modulate fallback render");
        assert_eq!(
            px_m, px_none,
            "AlphaMode {mode}（MODULATE/MODULATE2X 架构沿留）落不透明臂与 mode 0 逐位恒等"
        );
    }
}
