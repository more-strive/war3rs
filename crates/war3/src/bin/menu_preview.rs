//! menu_preview——主菜单预览包游戏入口 bin（P4 里程碑 `package-milestone` 的
//! 游戏面；2026-11-12 用户拍板「新增 package-milestone」，PROJECT「里程碑打包」
//! 条款）。
//!
//! 本文件是工程装配入口，非行为证据产出（AGENTS：纯工程面不伪造行为证据）；
//! 装配序全部消费**已登记**证据与已落码产品面，不投新 REA job。
//!
//! 消费证据/产品面（E-ID 清单）：
//! - **E-0218**（installroot 定位→七件身份校验→四档开链；产品面
//!   `loader::installroot`，2c88cf7）：`--datadir` 缺省＝exe 目录（R1 已证缺省，
//!   `GetModuleFileNameA`→strrchr 截断）；`--registry`＝注册表注入分支（win32
//!   门，设计推断档）。失败面按 `fatal_code`（3/0x104）+`startupstrings_line`
//!   打结构化行退出。
//! - **E-0010**（FrameDef.toc 63 项）+**E-0140/E-0143**（fdf 布局求值）+
//!   **E-0216**（槽9 绘制序 `walk_screen`→DrawList→`FramePipeline`，d8cb673）+
//!   **E-0005**（宿主矩形 800×600 默认分辨率）——装配序照抄
//!   `tests/frameui_e0216.rs` 真档全链先例（FrameDef.toc→Definitions→
//!   compiler→MainMenuFrame→FrameArena→布局→DrawList）。
//! - **E-0135**（纹理上传/offscreen 光栅）+**E-0083/E-0069**（BackdropBackground
//!   attr 0x121）——BLP 贴图经 `assetflow::decode_blp_bytes` mip0。
//! - **E-0150**（FreeType 2 身份+装载序）+**E-0217**（GlyphCache/`layout_line`，
//!   ac03c93）+**E-0105**（FRIZQT__.TTF 真档双实现互证锚）——装配序照抄
//!   `tests/fontraster_e0217.rs` 先例。
//! - **E-0003/E-0044**（四档装载序/开档参形，经 installroot `ARCHIVE_OPEN_TABLE`）
//!   ——语料读取走 `ArchiveChain::open_file`/`read_file_rec`（链序＝覆盖序）。
//!
//! 证据空洞面（如实 TODO，不猜）：
//! - **字形发射面**：`GlyphProvider::glyph_quads` 的 quad UV/颜色装配（E-0217
//!   未决：FUN_6f0da870 中段）与 TEXT 帧→字体参数映射（E-0111 字段域）均未证
//!   ——本入口只装配 GlyphCache+`layout_line`（已证子集，含启动探针行），**不向
//!   DrawList 发射字形 quad**；接通归后续取证刀。
//! - **在窗呈现面**：`FramePipeline` 公共面＝offscreen+readback
//!   （`render_list_to_rgba8`），无「编码进外部 encoder/surface」入口——在窗
//!   呈现经本 bin 本地全屏 blit 管线（离屏渲出→整帧重传→blit 到 surface 视图）。
//!   blit 属工程胶水（QUAD_VERTICES 复用 S1 全屏直通形），非原版呈现语义声明。
//!
//! 输出面（控制台 GBK——打印行一律 ASCII）：
//! - 安装根/语料/字体启动行；`SUMMARY frames=… elapsed_ms=… budget_reached=…
//!   adapter=…`（仿 `examples/shell_window_run.rs`）。
//! - 失败：`INSTALL-ROOT-ERROR`/`BLOCKED` 结构化行+退出码 3（fatal_code 语义）；
//!   用法错误退出码 2。

use std::io;
use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::Definitions;
use war3::fdf::value::ValueFaces;
use war3::font::raster::{Align, FreetypeLibrary, GlyphCache};
#[cfg(feature = "win32")]
use war3::loader::installroot::open_install_root_with_registry;
use war3::loader::installroot::{
    hex_lower, open_install_root_default, InstallRootError, OpenedInstallRoot, Sha256,
};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;
use war3::prefs::RuntimePreferences;
use war3::render::wgpu;
use war3::render::{
    read_display_truth, run_with_mode_budget_and_content, upload_rgba8_mips, walk_screen,
    ContentHook, DrawList, FramePipeline, RunBudget, WindowMode, QUAD_INDICES, QUAD_VERTICES,
};

/// 宿主分辨率（E-0005 默认分辨率，经 frameui_e0216 装配先例：host 800×600、
/// ui_scale=800）。
const HOST_W: u32 = 800;
const HOST_H: u32 = 600;

/// `Fonts\FRIZQT__.TTF` 真档锚（E-0105 双实现互证值；FRIZQT＝引擎硬编码回退
/// 字体，E-0096 终裁①）。
const FRIZQT_LEN: usize = 62_316;
const FRIZQT_SHA256: &str = "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c";

/// FrameDef 装载路径尾部三模板（frameui_e0216 先例：TOC 之外补载的模板档）。
const EXTRA_TEMPLATE_PATHS: [&str; 3] = [
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
];

const USAGE: &str = "\
menu-preview -- war3rs main-menu preview entry (milestone package, not final)

Usage: menu_preview [options]

Options:
  --frames <n>    presented-frame budget (default 120; 0 = unlimited)
  --ms <n>        run-time budget in milliseconds (default 10000; 0 = unlimited)
  --datadir <p>   install root directory (default: exe directory, E-0218 R1)
  --registry      enable registry InstallPath branch (needs win32 feature build)
  -h | --help     this help

Exit codes: 0 ok; 2 usage; 3 install-root fatal (code 3/0x104) or blocked
";

fn main() {
    std::process::exit(real_main());
}

// ---------------------------------------------------------------------------
// 参数面
// ---------------------------------------------------------------------------

struct Args {
    max_frames: Option<u64>,
    max_ms: Option<u64>,
    datadir: Option<String>,
    registry: bool,
}

fn parse_args() -> Result<Args, i32> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|a| a == "-h" || a == "--help") {
        print!("{USAGE}");
        return Err(0);
    }
    let mut args = Args {
        max_frames: Some(120),
        max_ms: Some(10_000),
        datadir: None,
        registry: false,
    };
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        let mut value = || -> Option<String> {
            i += 1;
            argv.get(i).cloned()
        };
        match a.as_str() {
            "--frames" => match value().and_then(|v| v.parse::<u64>().ok()) {
                Some(n) => args.max_frames = (n != 0).then_some(n),
                None => {
                    eprintln!("ARG-ERROR: --frames needs a non-negative integer\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--ms" => match value().and_then(|v| v.parse::<u64>().ok()) {
                Some(n) => args.max_ms = (n != 0).then_some(n),
                None => {
                    eprintln!("ARG-ERROR: --ms needs a non-negative integer\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--datadir" => match value() {
                Some(v) if !v.trim().is_empty() => args.datadir = Some(v),
                _ => {
                    eprintln!("ARG-ERROR: --datadir needs a non-empty path\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--registry" => args.registry = true,
            other => {
                eprintln!("ARG-ERROR: unknown argument {other:?}\n\n{USAGE}");
                return Err(2);
            }
        }
        i += 1;
    }
    Ok(args)
}

/// `--datadir` 目录 → gamedir 形（绝对+反斜杠+尾杠；E-0218 gamedir 形）。
/// 经 canonicalize 取绝对形后规范化分隔符；恒等经过 `locate_from_exe_path`
/// 的 strrchr 截断（输入已带尾杠＝截断恒等，见 installroot 模块注）。
fn normalize_gamedir(raw: &str) -> Result<String, String> {
    let path = Path::new(raw);
    if !path.is_dir() {
        return Err(format!("--datadir is not a directory: {raw}"));
    }
    let canon =
        std::fs::canonicalize(path).map_err(|e| format!("--datadir canonicalize({raw}): {e}"))?;
    let mut s = canon.to_string_lossy().into_owned();
    if !s.ends_with(war3::loader::installroot::DIR_SEP) {
        s.push(war3::loader::installroot::DIR_SEP);
    }
    Ok(s)
}

// ---------------------------------------------------------------------------
// 安装根（E-0218 消费）
// ---------------------------------------------------------------------------

fn print_install_root_error(e: &InstallRootError) {
    let code = match e.fatal_code() {
        Some(c) => format!("{c} (0x{c:x})"),
        None => "none".to_string(),
    };
    let line = e
        .startupstrings_line()
        .map(|n| n.to_string())
        .unwrap_or_else(|| "-".to_string());
    println!("INSTALL-ROOT-ERROR fatal_code={code} startupstrings_line={line} detail={e:?}");
}

fn report_opened(opened: &OpenedInstallRoot) {
    let chain_state: Vec<String> = opened
        .chain_ids
        .iter()
        .map(|id| match id {
            Some(n) => format!("node{n}"),
            None => "absent".to_string(),
        })
        .collect();
    println!(
        "INSTALL-ROOT ok base={} source={:?} chain=[{}]",
        opened.root.base(),
        opened.root.source(),
        chain_state.join(", ")
    );
}

// ---------------------------------------------------------------------------
// 四档链读取面（E-0003/E-0044 装载序；链序=覆盖序）
// ---------------------------------------------------------------------------

/// 经链读整文件（`open_file`→`read_file_rec` 全读；mpq_chain_e0110 同形）。
/// 本地盘分支（Allow Local Files 散文件，E-0093 运行态门默认关）不在本预览
/// 装配面——命中即报错不猜。
fn chain_read(chain: &mut ArchiveChain, gamedir: &Path, name: &str) -> io::Result<Vec<u8>> {
    let opened = chain.open_file(name.as_bytes(), 0, gamedir).map_err(|e| {
        io::Error::other(format!(
            "chain open_file({name}) last_error={}",
            e.last_error
        ))
    })?;
    let fid = match opened {
        OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        } => fid,
        other => {
            return Err(io::Error::other(format!(
                "chain open_file({name}) non-archive exit {other:?}"
            )))
        }
    };
    let real = chain.files[fid]
        .block
        .as_ref()
        .map(|b| b.entry.real_size as usize)
        .ok_or_else(|| io::Error::other(format!("chain filerec {name} without block")))?;
    let mut buf = vec![0u8; real];
    let mut done = 0usize;
    while done < buf.len() {
        let n = chain
            .read_file_rec(fid, done as u64, &mut buf[done..])
            .map_err(|e| {
                io::Error::other(format!(
                    "chain read_file_rec({name}) last_error={}",
                    e.last_error
                ))
            })?;
        if n == 0 {
            break;
        }
        done += n;
    }
    if done != buf.len() {
        return Err(io::Error::other(format!(
            "chain read {name}: short read {done}/{real}"
        )));
    }
    Ok(buf)
}

// ---------------------------------------------------------------------------
// 主菜单屏装配（照 tests/frameui_e0216.rs 真档全链装配序）
// ---------------------------------------------------------------------------

fn build_menu_screen(
    chain: &mut ArchiveChain,
    gamedir: &Path,
    game_dll: &[u8],
) -> Result<DrawList, String> {
    let pe = PeImage::parse(game_dll).map_err(|e| format!("PeImage::parse Game.dll: {e:?}"))?;
    let dfa = Dfa::from_pe(&pe).map_err(|e| format!("Dfa::from_pe: {e:?}"))?;
    let faces = ValueFaces::from_pe(&pe).map_err(|e| format!("ValueFaces::from_pe: {e:?}"))?;
    let toc = chain_read(chain, gamedir, "UI\\FrameDef\\FrameDef.toc")
        .map_err(|e| format!("FrameDef.toc: {e}"))?;
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .map_err(|e| format!("FrameDef.toc utf8: {e}"))?
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    // E-0010 TOC identity：63 项（语料已过七件哈希全等，此处登记不 assert）。
    println!("CORPUS framedef-toc entries={}", paths.len());
    paths.extend(EXTRA_TEMPLATE_PATHS.map(str::to_owned));
    let defs = Definitions::load(paths, |p| chain_read(chain, gamedir, p))
        .map_err(|e| format!("Definitions::load: {e:?}"))?;
    let compiler = defs
        .compiler()
        .map_err(|e| format!("Definitions::compiler: {e:?}"))?;
    let tree = compiler
        .build("MainMenuFrame", &dfa, &faces)
        .map_err(|e| format!("build(MainMenuFrame): {e:?}"))?;
    let def_root = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&def_root);
    // 宿主矩形＝E-0005 默认分辨率 800×600（frameui_e0216 先例同形）。
    let host = LayoutRect {
        c: [0.0, 0.0, HOST_H as f32, HOST_W as f32],
    };
    let list = walk_screen(&arena, &tree, root, host, HOST_W as f32, |node| {
        war3::render::backdrop_background(node).map(str::to_owned)
    });
    Ok(list)
}

// ---------------------------------------------------------------------------
// 字体装配（照 tests/fontraster_e0217.rs 先例；glyph 发射面 TODO 不猜）
// ---------------------------------------------------------------------------

/// 装配 FRIZQT FreeType 链并打启动探针行（`layout_line` 已证子集）。
///
/// TODO（E-0217 未决，接通归后续取证刀）：`GlyphProvider::glyph_quads` 的
/// quad UV/颜色装配（FUN_6f0da870 中段）与 TEXT 帧→字体参数映射（E-0111）
/// 未证——本入口不向 DrawList 发射字形 quad。
fn assemble_font(chain: &mut ArchiveChain, gamedir: &Path) -> Result<(), String> {
    let ttf = chain_read(chain, gamedir, "Fonts\\FRIZQT__.TTF")
        .map_err(|e| format!("Fonts\\FRIZQT__.TTF: {e}"))?;
    if ttf.len() != FRIZQT_LEN {
        return Err(format!(
            "FRIZQT__.TTF len {} != E-0105 anchor {FRIZQT_LEN}",
            ttf.len()
        ));
    }
    // 借 installroot 流式 Sha256（整缓冲喂入＝流式退化形）。
    let mut h = Sha256::new();
    h.update(&ttf);
    let got = hex_lower(&h.finalize());
    if got != FRIZQT_SHA256 {
        return Err(format!(
            "FRIZQT__.TTF sha256 {got} != E-0105 anchor {FRIZQT_SHA256}"
        ));
    }
    // 生命周期注记（fontraster_e0217 先例）：'static 仅表观——库存活期被装箱
    // 逃逸延长，与进程等宽。
    let lib = Box::leak(Box::new(
        FreetypeLibrary::init().map_err(|e| format!("FreetypeLibrary::init: {e}"))?,
    ));
    let face = lib
        .new_memory_face(ttf.to_vec())
        .map_err(|e| format!("new_memory_face: {e}"))?;
    let mut cache = GlyphCache::new(face);
    let probe = cache
        .layout_line("Warcraft III", 16, f32::INFINITY, Align::Left)
        .map_err(|e| format!("layout_line probe: {e}"))?;
    println!(
        "FONT ok face=FRIZQT__.TTF len={FRIZQT_LEN} sha256={got} upem={} probe=\"Warcraft III\"@16 width={:.3}",
        cache.face().metrics().units_per_em,
        probe.width
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// 在窗呈现钩子（S2 ContentHook 消费；E-0216 呈现环）
// ---------------------------------------------------------------------------

/// 全屏直通 blit WGSL（复用 S1 QUAD_VERTICES 形）。fs 内 alpha 置 1＝预览
/// 工程选择：离屏内容背景 α=0（E-0216 清屏 (0,0,0,0)），窗口 surface 合成面
/// 未取证——不冒充原版呈现语义。
const BLIT_SHADER: &str = r#"
struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
};

@vertex
fn vs(@location(0) pos: vec2f, @location(1) uv: vec2f) -> VsOut {
    var out: VsOut;
    out.pos = vec4f(pos, 0.0, 1.0);
    out.uv = uv;
    return out;
}

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    let c = textureSample(tex, samp, in.uv);
    return vec4f(c.rgb, 1.0);
}
"#;

/// 钩子图形态：首帧惰性初始化（device 在钩子面才可得）。
struct HookGfx {
    frame: FramePipeline,
    blp_textures: Vec<wgpu::Texture>,
    module: wgpu::ShaderModule,
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    /// 已建 blit 管线（surface 格式变化时按 `Texture::format()` 重建）。
    blit: Option<(wgpu::TextureFormat, wgpu::RenderPipeline)>,
}

impl HookGfx {
    fn init(device: &wgpu::Device, queue: &wgpu::Queue, payloads: &[(u32, u32, Vec<u8>)]) -> Self {
        // offscreen 面＝E-0216 产品面（render_list_to_rgba8 内部 Rgba8Unorm）。
        let frame = FramePipeline::new(device, queue, wgpu::TextureFormat::Rgba8Unorm);
        let blp_textures = payloads
            .iter()
            .map(|(w, h, p)| upload_rgba8_mips(device, queue, *w, *h, &[(0, p.clone())]))
            .collect();
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("menu-preview-blit-shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(BLIT_SHADER)),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("menu-preview-blit-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("menu-preview-blit-nearest"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let mut vbytes = Vec::with_capacity(QUAD_VERTICES.len() * 16);
        for vert in &QUAD_VERTICES {
            for f in vert {
                vbytes.extend_from_slice(&f.to_le_bytes());
            }
        }
        let ibytes: Vec<u8> = QUAD_INDICES.iter().flat_map(|i| i.to_le_bytes()).collect();
        let vbuf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("menu-preview-blit-vb"),
            size: vbytes.len() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ibuf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("menu-preview-blit-ib"),
            size: ibytes.len() as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&vbuf, 0, &vbytes);
        queue.write_buffer(&ibuf, 0, &ibytes);
        Self {
            frame,
            blp_textures,
            module,
            bgl,
            sampler,
            vbuf,
            ibuf,
            blit: None,
        }
    }

    fn blit_pipeline(
        &self,
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("menu-preview-blit-pl"),
            bind_group_layouts: &[Some(&self.bgl)],
            immediate_size: 0,
        });
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("menu-preview-blit-pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &self.module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 16,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &self.module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    /// 一帧：E-0216 offscreen 渲出 → 整帧重传 → 全屏 blit 到 surface 视图。
    fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        list: &DrawList,
    ) {
        let format = view.texture().format();
        if self.blit.as_ref().is_none_or(|(f, _)| *f != format) {
            let pipeline = self.blit_pipeline(device, format);
            self.blit = Some((format, pipeline));
        }
        let (_, pipeline) = self.blit.as_ref().expect("blit pipeline");
        let bytes = match self.frame.render_list_to_rgba8(
            device,
            queue,
            list,
            &self.blp_textures,
            HOST_W,
            HOST_H,
        ) {
            Ok(b) => b,
            Err(e) => {
                println!("BLOCKED stage=content kind=frameui-render detail={e:?}");
                std::process::exit(3);
            }
        };
        // 整帧重传（FramePipeline 公共面=offscreen+readback，无 encoder 注入口；
        // 预算帧数少，逐帧往返可接受——登记见模块头 TODO）。
        let frame_tex = upload_rgba8_mips(device, queue, HOST_W, HOST_H, &[(0, bytes)]);
        let frame_view = frame_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("menu-preview-blit-bg"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&frame_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("menu-preview-blit-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.set_vertex_buffer(0, self.vbuf.slice(..));
            pass.set_index_buffer(self.ibuf.slice(..), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..QUAD_INDICES.len() as u32, 0, 0..1);
        }
    }
}

// ---------------------------------------------------------------------------
// 主流程
// ---------------------------------------------------------------------------

fn real_main() -> i32 {
    let args = match parse_args() {
        Ok(a) => a,
        Err(code) => return code,
    };

    // 1. 安装根：定位→校验→四档开链（E-0218；失败=fatal_code 结构化行+码 3）。
    let (opened, mut chain) = match open_root_with_chain(&args) {
        Ok(pair) => pair,
        Err(e) => {
            print_install_root_error(&e);
            return 3;
        }
    };
    let gamedir = PathBuf::from(opened.root.base());

    // 2. 主菜单屏语料（Game.dll 磁档直读〔七件校验已过〕+FrameDef 链读）。
    let game_dll = std::fs::read(opened.root.join("Game.dll")).unwrap_or_else(|e| {
        println!("BLOCKED stage=corpus detail=Game.dll read: {e}");
        std::process::exit(3);
    });
    let draw_list = match build_menu_screen(&mut chain, &gamedir, &game_dll) {
        Ok(l) => l,
        Err(msg) => {
            println!("BLOCKED stage=corpus detail={msg}");
            return 3;
        }
    };
    println!(
        "MENU-SCREEN root=MainMenuFrame quads={} textures={}",
        draw_list.quads.len(),
        draw_list.textures.len()
    );

    // 3. BLP 贴图（E-0083/E-0069→E-0135 上传面；载荷预计算，上传归钩子首帧）。
    let mut payloads: Vec<(u32, u32, Vec<u8>)> = Vec::new();
    for path in &draw_list.textures {
        let raw = match chain_read(&mut chain, &gamedir, path) {
            Ok(d) => d,
            Err(e) => {
                println!("BLOCKED stage=corpus detail=read {path}: {e}");
                return 3;
            }
        };
        let surface = match war3::assetflow::decode_blp_bytes(&raw, 0) {
            Ok(s) => s,
            Err(e) => {
                println!("BLOCKED stage=corpus detail=decode {path}: {e:?}");
                return 3;
            }
        };
        let payload = match war3::render::rgba8_payload(&surface.pixels, 0) {
            Ok(p) => p,
            Err(e) => {
                println!("BLOCKED stage=corpus detail=payload {path}: {e:?}");
                return 3;
            }
        };
        println!(
            "TEXTURE ok path={path} {}x{} mip0 bytes={}",
            surface.width,
            surface.height,
            payload.len()
        );
        payloads.push((surface.width, surface.height, payload));
    }

    // 4. 字体装配（E-0150/E-0217/E-0105；glyph 发射面 TODO 见 assemble_font）。
    if let Err(msg) = assemble_font(&mut chain, &gamedir) {
        println!("BLOCKED stage=font detail={msg}");
        return 3;
    }

    // 5. 活壳运行（Windowed+预算+内容钩子；SUMMARY 仿 shell_window_run）。
    let mut prefs = RuntimePreferences::new();
    let truth = read_display_truth(&mut prefs);
    let budget = RunBudget {
        max_frames: args.max_frames,
        max_ms: args.max_ms,
    };
    let mut gfx: Option<HookGfx> = None;
    let hook_list = draw_list.clone();
    let hook: ContentHook = Box::new(move |device, queue, encoder, view, _w, _h| {
        let g = gfx.get_or_insert_with(|| HookGfx::init(device, queue, &payloads));
        g.draw(device, queue, encoder, view, &hook_list);
    });
    match run_with_mode_budget_and_content(WindowMode::Windowed, &truth, budget, Some(hook)) {
        Ok(s) => {
            let adapter = match &s.adapter {
                Some(a) => format!("{} ({:?}, {:?})", a.name, a.device_type, a.backend),
                None => "none".to_string(),
            };
            println!(
                "SUMMARY frames={} elapsed_ms={} budget_reached={} adapter={}",
                s.frames_presented, s.elapsed_ms, s.budget_reached, adapter
            );
            0
        }
        Err(e) => {
            println!("BLOCKED stage=window kind={e:?}");
            3
        }
    }
}

/// 定位→校验→四档开链（E-0218 运行时链），链随产物一并带回（语料读取复用
/// 同一次开档）。基路径：`--datadir` 显式给（gamedir 形）或 `current_exe`
/// （E-0218 R1 已证缺省）；`--registry` 经注入分支（win32 门，设计推断档）。
fn open_root_with_chain(
    args: &Args,
) -> Result<(OpenedInstallRoot, ArchiveChain), InstallRootError> {
    let exe_like = match &args.datadir {
        Some(raw) => normalize_gamedir(raw).unwrap_or_else(|msg| {
            eprintln!("ARG-ERROR: {msg}");
            std::process::exit(2);
        }),
        None => std::env::current_exe()
            .map_err(|_| InstallRootError::CurrentExeUnavailable)?
            .to_string_lossy()
            .into_owned(),
    };
    let mut chain = ArchiveChain::new();
    let opened = if args.registry {
        #[cfg(feature = "win32")]
        {
            let mut store = war3::prefs::win32_registry::Win32Registry::new();
            open_install_root_with_registry(&exe_like, &mut store, &mut chain)?
        }
        #[cfg(not(feature = "win32"))]
        {
            let _ = &exe_like;
            eprintln!(
                "ARG-ERROR: --registry requires a win32-feature build \
                 (rebuild with --features \"render fontraster win32\")"
            );
            std::process::exit(2);
        }
    } else {
        open_install_root_default(&exe_like, &mut chain)?
    };
    report_opened(&opened);
    Ok((opened, chain))
}
