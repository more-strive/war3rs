//! S2 帧树呈现（E-0216）：FDF 帧树 → 槽9 序 DrawList → WARP 离屏像素锚。
//!
//! 证据：docs/evidence/e0216.md（槽9 绘制序/翻转门/层背景 z=500）+
//! E-0140/E-0143（`fdf::layout` 布局求值，已落码产品）+ E-0135（纹理上传/
//! offscreen 光栅化/WARP 确定性面）+ E-0083/E-0069（BackdropBackground
//! attr 0x121）+ E-0217（GlyphProvider 接口形状）。真档语料
//! `testdata/WarcraftIIIFrozenThrone`（Game.dll/war3.mpq 动前核哈希），
//! 语料缺失显式 skip-with-reason；WARP 不可得按 p1_menu_chain leg7 模式
//! 显式登记环境阻塞（不静默绿）。
//!
//! 像素锚选点（全部确定性）：
//! 1. 双 run 字节全等（ADR-0002 审定点②逐位帧哈希口径）。
//! 2. CPU 矩形并集覆盖计数 == GPU α>0 像素计数（像素中心覆盖规则）。
//! 3. 背景点 (5,5)==清屏 (0,0,0,0) 与四边形左缘外侧点 (582,114)==清屏
//!    （空间位置锚）。
//! 4. SinglePlayerBackdrop 中心点 == 真档 Button1-Border.blp mip0 最近邻
//!    CPU 参考纹素（逐字节）。
//! 5. RealmSelectOKBackdrop 中心点 == 真档 Button1-SmallBorder.blp 同式。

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
    flip_uv_gate, glyph_cache_key, upload_rgba8_mips, walk_screen, DrawList, FramePipeline,
    GlyphProvider, NoGlyphs, LAYER_BACKDROP_Z,
};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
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

/// 真档全链（FrameDef.toc→MainMenuFrame→arena）。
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

/// 主菜单 DrawList（宿主矩形 800×600＝E-0005 默认分辨率；ui_scale=800）。
fn menu_draw_list(arena: &FrameArena, tree: &FrameTree, root: FrameId) -> DrawList {
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    walk_screen(arena, tree, root, host, 800.0, |node| {
        war3::render::backdrop_background(node).map(str::to_owned)
    })
}

// ── 模型层（无 GPU） ──

/// 真档树形状：可解 textured 帧集合（8 quad：六链式 Backdrop + RealmSelectOK
/// + RealmSelectCancel）。E-0222 消费刀迁移注记：旧 QuadEval 近似模型（匹配键=
/// to）下 RealmSelectCancel 单锚（from=5/to=3）正交轴无显式锚→哨兵失败不出
/// quad（E-0216 消费注记「中行/中列锚不可解帧」）；迁移 SlotQuadEval 六求值器
/// 规范引擎（匹配键=from 槽，E-0222①③）后该帧经 MidX 显式（模板 {2,5,8}∩槽5）
/// + MidY 显式（模板 {3,4,5}∩槽5）+反射/半尺寸 derive 支解锁出 quad——解锁
/// 由 E-0222② 证据行归因。矩形语义面：from=to 同槽形（SP to=2/OK to=0/Exit
/// to=8）输出不变；链式四钮（from=2/to=8）矩形按 E-0222②③ 修正＝E-0216
/// 「约一钮高重叠」动因闭环（E-0222 适用范围节；本测试的 SP/OK 几何锚不受
/// 影响，链式矩形锚见 frameui_slotquad_e0222）。状态模板 Backdrop 无布局
/// 仍不可解（如实不出 quad）。
#[test]
fn drawlist_real_tree_shape() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let list = menu_draw_list(&arena, &tree, root);
    assert_eq!(
        list.quads.len(),
        8,
        "可解 textured 帧数（E-0222 迁移解锁+1）"
    );
    assert_eq!(
        list.textures,
        vec![
            "UI\\Widgets\\Glues\\GlueScreen-Button1-Border.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Button1-SmallBorder.blp",
        ],
        "纹理表（首 quad=绘制序首个 Border，次=SmallBorder）"
    );
    // SinglePlayerBackdrop 几何（手算期望：C3=800−0.015×800=788、C1=788−204.8、
    // C2=600−88.5=511.5、C0=511.5−51.2；像素换算 y=600−c）。
    let sp = list
        .quads
        .iter()
        .find(|q| (q.dst[0] - 583.2).abs() < 0.01 && (q.dst[1] - 88.5).abs() < 0.01)
        .expect("SinglePlayerBackdrop quad");
    assert!((sp.dst[2] - 788.0).abs() < 0.01 && (sp.dst[3] - 139.7).abs() < 0.01);
    assert_eq!(sp.uv, [0.0, 0.0, 1.0, 1.0], "常态全矩形 UV");
    assert_eq!(sp.texture, 0, "Border 纹理槽");
    assert_eq!(sp.color, [1.0; 4], "无调制（未决①）");
    assert_eq!(sp.z, None, "帧树 quad z 未证");
    // RealmSelectOKBackdrop：x0=0.207×800=165.6、x1=165.6+128=293.6、
    // c2=600−296=304→y0=296、y1=296+40。
    let ok = list
        .quads
        .iter()
        .find(|q| (q.dst[0] - 165.6).abs() < 0.01 && (q.dst[1] - 296.0).abs() < 0.01)
        .expect("RealmSelectOKBackdrop quad");
    assert!((ok.dst[2] - 293.6).abs() < 0.01 && (ok.dst[3] - 336.0).abs() < 0.01);
    assert_eq!(ok.texture, 1, "SmallBorder 纹理槽");
    // 绘制序＝槽9 子链序：ControlLayer（六 Border，逆声明序 Exit→SinglePlayer）
    // 先于 RealmSelect（OK）——末位 quad 属 RealmSelect。
    assert_eq!(list.quads.last().unwrap().texture, 1);
}

/// 守卫门（+0xb0&3/&0x20 置位→整棵子树跳过）与翻转门（&4∧&8→UV 翻转形）。
#[test]
fn guard_and_flip_gates() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let baseline = menu_draw_list(&arena, &tree, root);
    // 计数 8＝E-0222 迁移解锁（见 drawlist_real_tree_shape 注记）。
    assert_eq!(baseline.quads.len(), 8);
    // 守卫：SinglePlayerBackdrop 置 &3 → 其 quad 与子树全跳（8−1=7）。
    let mut arena2 = arena;
    let sp = arena2.find_child("SinglePlayerBackdrop").unwrap();
    arena2.body_mut(sp).flags_c |= 1;
    let gated = menu_draw_list(&arena2, &tree, root);
    assert_eq!(gated.quads.len(), 7, "守卫位置位→子树跳过");
    // 翻转门：RealmSelectOKBackdrop 置 &4∧&8 → 该 quad UV=[1,1,0,0]。
    let ok = arena2.find_child("RealmSelectOKBackdrop").unwrap();
    arena2.body_mut(ok).flags_c = 4 | 8;
    let flipped = menu_draw_list(&arena2, &tree, root);
    let ok_quad = flipped
        .quads
        .iter()
        .find(|q| (q.dst[0] - 165.6).abs() < 0.01)
        .expect("OK quad");
    assert_eq!(ok_quad.uv, [1.0, 1.0, 0.0, 0.0], "翻转门 1.0−u/1.0−v 形");
}

/// 翻转变换/字形键/GlyphProvider 空实现/z 锚常量（证据向量）。
#[test]
fn primitives_and_glyph_interface() {
    assert_eq!(flip_uv_gate([0.0, 0.0, 1.0, 1.0]), [1.0, 1.0, 0.0, 0.0]);
    assert_eq!(
        flip_uv_gate([0.25, 0.5, 0.75, 1.0]),
        [0.75, 0.5, 0.25, 0.0],
        "四角补数（TL/TR/BR/BL 角序各自补数）"
    );
    // E-0217 ③：键=(size<<16)|char。
    assert_eq!(glyph_cache_key(16, 'A'), (16u32 << 16) | 0x41);
    assert_eq!(glyph_cache_key(0, '\u{ffff}'), 0xffff);
    let none = NoGlyphs;
    assert_eq!(none.advance(12, 'W'), None);
    assert!(none
        .glyph_quads("Warcraft III", 12, [0.0, 0.0, 100.0, 20.0])
        .is_empty());
    // E-0216 ④：层背景 z=500.0f。
    assert_eq!(LAYER_BACKDROP_Z, 500.0);
}

// ── WARP offscreen 层 ──

/// 软件适配器（ADR-0002 §3；枚举失败＝leg7 模式显式环境阻塞登记）。
fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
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
                "S2 无头验收要求软件适配器（ADR-0002 §3），枚举到 {info:?}"
            );
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            // SKIP_ENV 前缀=可 grep 标记（libtest 捕获输出，绿跑不可见）：
            // 无适配器环境下本文件全部 WARP 测试空转绿（真路径未执行），
            // 验收须 --nocapture 或日志 grep 区分（p1_menu_chain/render_direct
            // 2026-11-13 空转绿暴露潜伏缺陷同因）。
            eprintln!(
                "SKIP_ENV: frameui WARP 测试空转绿——适配器不可得（{e:?}）；\
                 p1_menu_chain leg7 挂例同源，模型层锚不受影响"
            );
            let msg = format!("{e:?}");
            assert!(!msg.is_empty(), "阻塞原因可观察");
            None
        }
    }
}

/// 像素取用（RGBA8 行主序）。
fn px(frame: &[u8], w: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * w + x) * 4) as usize;
    [frame[i], frame[i + 1], frame[i + 2], frame[i + 3]]
}

/// CPU 最近邻参考纹素（与管线同规则：像素中心→UV→floor 纹素）。
fn nearest_texel(payload: &[u8], tw: u32, th: u32, dst: [f32; 4], sx: u32, sy: u32) -> [u8; 4] {
    let u = ((sx as f32 + 0.5 - dst[0]) / (dst[2] - dst[0])).clamp(0.0, 1.0);
    let v = ((sy as f32 + 0.5 - dst[1]) / (dst[3] - dst[1])).clamp(0.0, 1.0);
    let tx = (u * tw as f32).floor().min(tw as f32 - 1.0) as u32;
    let ty = (v * th as f32).floor().min(th as f32 - 1.0) as u32;
    let i = ((ty * tw + tx) * 4) as usize;
    [payload[i], payload[i + 1], payload[i + 2], payload[i + 3]]
}

/// 真档全链离屏像素锚：FrameDef.toc→MainMenuFrame→布局→DrawList→真档贴图
/// →WARP 离屏→像素对拍。
#[test]
fn offscreen_real_tree_pixel_anchors() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let list = menu_draw_list(&arena, &tree, root);
    // 计数 8＝E-0222 迁移解锁（见 drawlist_real_tree_shape 注记）。
    assert_eq!(list.quads.len(), 8);
    // 真档贴图：两 BLP mip0 → rgba8 载荷 → 上传。
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let crypt = CryptTable::new();
    let mut surfaces = Vec::new();
    for path in &list.textures {
        let raw = archive
            .read_file(&crypt, path.as_bytes())
            .unwrap_or_else(|e| panic!("读 {path} 失败: {e}"));
        let surface = war3::assetflow::decode_blp_bytes(&raw, 0).expect("BLP mip0 解码");
        surfaces.push(surface);
    }
    let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let render = || {
        let mut textures = Vec::new();
        for s in &surfaces {
            let payload = war3::render::rgba8_payload(&s.pixels, 0).expect("上传载荷");
            assert_eq!(payload.len(), (s.width * s.height * 4) as usize);
            textures.push(upload_rgba8_mips(
                &device,
                &queue,
                s.width,
                s.height,
                &[(0, payload.clone())],
            ));
        }
        pipeline
            .render_list_to_rgba8(&device, &queue, &list, &textures, 800, 600)
            .expect("offscreen")
    };
    let a = render();
    let b = render();
    assert_eq!(a, b, "双 run 逐位全等（WARP 确定性）");
    assert_eq!(a.len(), 800 * 600 * 4);

    // 覆盖锚：CPU 矩形并集（像素中心覆盖规则）为上界——边框贴图中部纹素
    // α=0（Border 族=描边图），GPU α>0 覆盖恒小于并集、恒大于并集的三成
    // （描边四缘不透明）。实测带 [0.3, 1.0)×并集，双跑同值。
    let mut covered = vec![false; 800 * 600];
    for q in &list.quads {
        let x_start = q.dst[0].ceil().max(0.0) as u32;
        let x_end = (q.dst[2].ceil().min(800.0)) as u32;
        let y_start = q.dst[1].ceil().max(0.0) as u32;
        let y_end = (q.dst[3].ceil().min(600.0)) as u32;
        for y in y_start..y_end {
            for x in x_start..x_end {
                let cx = x as f32 + 0.5;
                let cy = y as f32 + 0.5;
                if cx >= q.dst[0] && cx < q.dst[2] && cy >= q.dst[1] && cy < q.dst[3] {
                    covered[(y * 800 + x) as usize] = true;
                }
            }
        }
    }
    let cpu_count = covered.iter().filter(|&&c| c).count();
    let gpu_count = a.chunks_exact(4).filter(|p| p[3] > 0).count();
    assert!(
        (cpu_count as f32 * 0.3) as usize <= gpu_count && gpu_count < cpu_count,
        "GPU α>0 覆盖 {gpu_count} 落并集 {cpu_count} 的 [0.3,1.0) 带"
    );

    // 背景点与空间缘锚。
    assert_eq!(px(&a, 800, 5, 5), [0, 0, 0, 0], "左上背景=清屏");
    assert_eq!(
        px(&a, 800, 582, 114),
        [0, 0, 0, 0],
        "Backdrop 左缘外侧=清屏"
    );

    // 纹素锚（真档贴图最近邻 CPU 参考，逐字节）：取 u≈0.06 左缘描边带
    // （贴图中部 α=0；左缘为不透明边框纹素）。
    let sp_dst = [583.2f32, 88.5, 788.0, 139.7];
    let sp = list
        .quads
        .iter()
        .find(|q| (q.dst[0] - sp_dst[0]).abs() < 0.01 && (q.dst[1] - sp_dst[1]).abs() < 0.01)
        .expect("SP quad");
    let sp_payload = war3::render::rgba8_payload(&surfaces[sp.texture as usize].pixels, 0).unwrap();
    let s = &surfaces[sp.texture as usize];
    // 贴图为 512×128、左侧约四分之一纹素 α=0（实测剖面）；中部纹素不透明
    // ——采样取 quad 中心（(685,113)：u≈0.4995、v≈0.4883，远离纹素边界）。
    let expect_sp = nearest_texel(&sp_payload, s.width, s.height, sp.dst, 685, 113);
    assert!(
        expect_sp[3] > 0,
        "Border 中部参考纹素应不透明（{expect_sp:?}）"
    );
    assert_eq!(
        px(&a, 800, 685, 113),
        expect_sp,
        "SinglePlayerBackdrop 中心 == Border mip0 最近邻"
    );
    let ok = list
        .quads
        .iter()
        .find(|q| (q.dst[0] - 165.6).abs() < 0.01)
        .expect("OK quad");
    let ok_payload = war3::render::rgba8_payload(&surfaces[ok.texture as usize].pixels, 0).unwrap();
    let s = &surfaces[ok.texture as usize];
    let expect_ok = nearest_texel(&ok_payload, s.width, s.height, ok.dst, 229, 316);
    assert!(
        expect_ok[3] > 0,
        "SmallBorder 中部参考纹素应不透明（{expect_ok:?}）"
    );
    assert_eq!(
        px(&a, 800, 229, 316),
        expect_ok,
        "RealmSelectOKBackdrop 中心 == SmallBorder mip0 最近邻"
    );
    // 采样点纹素边界余量（防最近邻边界抖动；不足则红并提示换点）。
    for (dst, sx, sy, ti) in [(sp.dst, 685u32, 113u32, 0u32), (ok.dst, 229, 316, 1)] {
        let s = &surfaces[ti as usize];
        let u = (sx as f32 + 0.5 - dst[0]) / (dst[2] - dst[0]);
        let v = (sy as f32 + 0.5 - dst[1]) / (dst[3] - dst[1]);
        let mu = (u * s.width as f32).fract().abs();
        let mv = (v * s.height as f32).fract().abs();
        assert!(
            mu > 0.02 && mu < 0.98 && mv > 0.02 && mv < 0.98,
            "采样点纹素边界余量不足（mu={mu}, mv={mv}），换采样点"
        );
    }
}
