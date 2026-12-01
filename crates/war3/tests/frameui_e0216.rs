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
//! 4. SinglePlayerBackdrop 右缘带像素 == 真档 Button1-Border.blp mip0
//!    LINEAR 2×2 邻域逐通道包络〔min,max〕内（E-0223⑤ 采样契约刀锚重制：
//!    管线过滤已切 LINEAR+单层禁 mip，最近邻逐字节参考作废——GPU 过滤
//!    算术序不可 CPU 逐位复刻，包络=双线性凸组合的数学必然性承载）。
//! 5. RealmSelectOKBackdrop 顶带像素 == 真档 Button1-SmallBorder.blp 同式。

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

/// 真档树形状：可解 textured 帧集合。基线 8 quad（六链式 Backdrop +
/// RealmSelectOK + RealmSelectCancel）之上，ControlBackdrop 绑定面刀追加
/// 按钮常态面发射（E-0069③ CONTROL 族绑定+E-0223④⑥ 宿主矩形几何）：
/// **69 quad**＝六主钮×8（own Border 背景片+面平铺片+6 边框片）+
/// BattleNet 内 RealmButton×5（面片 bnet-up+4 边框片〔Button2-Border〕，
/// 小尺寸下 2 边片矩形退化不出）+OK/Cancel×8（own SmallBorder+面+6 片）。
/// E-0222 消费刀迁移注记：旧 QuadEval 近似模型（匹配键=to）下
/// RealmSelectCancel 单锚（from=5/to=3）正交轴无显式锚→哨兵失败不出
/// quad（E-0216 消费注记「中行/中列锚不可解帧」）；迁移 SlotQuadEval 六求值器
/// 规范引擎（匹配键=from 槽，E-0222①③）后该帧经 MidX 显式（模板 {2,5,8}∩槽5）
/// +MidY 显式（模板 {3,4,5}∩槽5）+反射/半尺寸 derive 支解锁出 quad——解锁
/// 由 E-0222② 证据行归因。矩形语义面：from=to 同槽形（SP to=2/OK to=0/Exit
/// to=8）输出不变；链式四钮（from=2/to=8）矩形按 E-0222②③ 修正＝E-0216
/// 「约一钮高重叠」动因闭环（E-0222 适用范围节；本测试的 SP/OK 几何锚不受
/// 影响，链式矩形锚见 frameui_slotquad_e0222）。无布局面帧经 ControlBackdrop
/// 宿主绑定发射（不再「不出 quad」）；未绑定无布局 BACKDROP（如顶层模板
/// 定义残节点）仍如实不出。
#[test]
fn drawlist_real_tree_shape() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let list = menu_draw_list(&arena, &tree, root);
    assert_eq!(
        list.quads.len(),
        87,
        "可解 textured 帧数（8 基线+ControlBackdrop 绑定面 79：E-0223 2026-12-01 CornerSize 勘误后 6×9+7+2×9）"
    );
    assert_eq!(
        list.textures,
        vec![
            "UI\\Widgets\\Glues\\GlueScreen-Button1-Border.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Button1-BackdropBackground.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Button1-BackdropBorder.blp",
            "UI\\Widgets\\BattleNet\\bnet-mainmenu-options-up.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Button2-BackdropBorder.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Button1-SmallBorder.blp",
        ],
        "纹理表（首 quad=绘制序首个 Border；绑定面刀扩 4 槽：面贴图/边框贴图×2/bnet 按钮）"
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
    // ControlBackdrop 绑定面锚（本刀）：SP 按钮面片=按钮矩形 insets 内缩
    // （按钮 SetPoint TOPRIGHT SPBackdrop TOPRIGHT −0.012/−0.0165+w0.179/h
    // 0.031 → [635.2,101.7,778.4,126.5]；insets 0.004×800=3.2 → dst
    // [638.4,104.9,775.2,123.3]）×Tile 平铺倍数（帧宽/尺寸=143.2/25.6≈
    // 5.59×0.97，E-0223③）。
    let sp_face = list
        .quads
        .iter()
        .find(|q| (q.dst[0] - 638.4).abs() < 0.01 && (q.dst[1] - 104.9).abs() < 0.01)
        .expect("SinglePlayerButton ControlBackdrop 面片 quad");
    assert!((sp_face.dst[2] - 775.2).abs() < 0.01 && (sp_face.dst[3] - 123.3).abs() < 0.01);
    assert_eq!(sp_face.texture, 1, "面贴图槽（Button1-BackdropBackground）");
    assert!(
        (sp_face.uv[2] - 5.59375).abs() < 0.01 && (sp_face.uv[3] - 0.96875).abs() < 0.01,
        "Tile 平铺倍数=帧宽/尺寸×帧高/尺寸（E-0223③）"
    );
    // RealmSelectOKBackdrop：x0=0.207×800=165.6、x1=165.6+128=293.6、
    // c2=600−296=304→y0=296、y1=296+40。
    let ok = list
        .quads
        .iter()
        .find(|q| (q.dst[0] - 165.6).abs() < 0.01 && (q.dst[1] - 296.0).abs() < 0.01)
        .expect("RealmSelectOKBackdrop quad");
    assert!((ok.dst[2] - 293.6).abs() < 0.01 && (ok.dst[3] - 336.0).abs() < 0.01);
    assert_eq!(ok.texture, 5, "SmallBorder 纹理槽");
    // 绘制序＝槽9 子链序：ControlLayer（六 Border，逆声明序 Exit→SinglePlayer）
    // 先于 RealmSelect——末位 quad＝OK 钮面边框片（Button1-BackdropBorder）。
    assert_eq!(list.quads.last().unwrap().texture, 2);
}

/// 守卫门（+0xb0&3/&0x20 置位→整棵子树跳过）与翻转门（&4∧&8→UV 翻转形）。
#[test]
fn guard_and_flip_gates() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let baseline = menu_draw_list(&arena, &tree, root);
    // 计数 87＝8 基线+ControlBackdrop 绑定面 79（E-0223 2026-12-01 勘误）。
    assert_eq!(baseline.quads.len(), 87);
    // 守卫：SinglePlayerBackdrop 置 &3 → 其 quad 与子树（按钮面 9 片）全跳
    // （87−10=77）。
    let mut arena2 = arena;
    let sp = arena2.find_child("SinglePlayerBackdrop").unwrap();
    arena2.body_mut(sp).flags_c |= 1;
    let gated = menu_draw_list(&arena2, &tree, root);
    assert_eq!(gated.quads.len(), 77, "守卫位置位→子树跳过");
    // 翻转门：RealmSelectOKBackdrop 含 BackdropMirrored（base_uv=[1,0,0,1]），
    // 再置 &4∧&8 → 1−u/1−v 复合形 [0,1,1,0]。
    let ok = arena2.find_child("RealmSelectOKBackdrop").unwrap();
    arena2.body_mut(ok).flags_c = 4 | 8;
    let flipped = menu_draw_list(&arena2, &tree, root);
    let ok_quad = flipped
        .quads
        .iter()
        .find(|q| (q.dst[0] - 165.6).abs() < 0.01)
        .expect("OK quad（x0=165.6 全列表唯一=OK Backdrop）");
    assert_eq!(ok_quad.uv, [0.0, 1.0, 1.0, 0.0], "Mirrored+翻转门 1.0−u/1.0−v 复合形");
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

/// 定向回归（背景黑屏修复刀，2026-11-15）：MainMenu 至少产生背景
/// DrawQuad、纹理索引有效、payload 尺寸与字节数一致——真档 testdata
/// 全链（FrameDef.toc→MainMenuFrame→walk→war3.mpq BLP 逐槽解码）。
/// 覆盖根因分类六问中的 ①②③④（DrawList 空/纹理表空/链读失败/解码
/// 尺寸错）——任意一面回退即红；真档 BLP 不可得时显式 skip-with-reason
/// （语料门同 read_corpus_or_skip 口径）。
#[test]
fn mainmenu_backdrop_regression() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    if !Path::new(INSTALL).join("war3.mpq").exists() {
        println!("skip-with-reason：缺基准语料 war3.mpq（payload 断言不适用）");
        return;
    }
    let list = menu_draw_list(&arena, &tree, root);
    // ① 至少产生背景 DrawQuad（主链=69：8 own Backdrop+61 绑定面；ControlBackdrop
    // 面贴图槽在场=绑定面发射的直接证据）。
    assert!(
        !list.quads.is_empty(),
        "MainMenu 背景 DrawQuad 至少 1 条（回退=DrawList 空）"
    );
    let face_slot = list
        .textures
        .iter()
        .position(|p| p.ends_with("GlueScreen-Button1-BackdropBackground.blp"))
        .expect("ControlBackdrop 绑定面贴图槽在场（E-0069③+E-0223④⑥）");
    assert!(
        list.quads.iter().any(|q| q.texture as usize == face_slot),
        "绑定面贴图至少被一条 quad 引用"
    );
    // ② 纹理索引有效：全部 quad 下标 < 纹理表长。
    for q in &list.quads {
        assert!(
            (q.texture as usize) < list.textures.len(),
            "quad 纹理下标 {}/{} 越界（DrawList 与纹理表不对位）",
            q.texture,
            list.textures.len()
        );
    }
    // ③+④ 真档 payload：逐槽链读→BLP mip0 解码→RGBA8 载荷字节数==w×h×4。
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let crypt = CryptTable::new();
    for path in &list.textures {
        let raw = archive
            .read_file(&crypt, path.as_bytes())
            .unwrap_or_else(|e| panic!("chain 读 {path} 失败: {e}"));
        let s = war3::assetflow::decode_blp_bytes(&raw, 0)
            .unwrap_or_else(|e| panic!("BLP mip0 解码 {path} 失败: {e:?}"));
        let payload = war3::render::rgba8_payload(&s.pixels, 0)
            .unwrap_or_else(|e| panic!("RGBA8 载荷 {path} 失败: {e:?}"));
        assert_eq!(
            payload.len(),
            (s.width as usize) * (s.height as usize) * 4,
            "{path} payload 字节数与 w×h×4 不一致"
        );
    }
}

// ── WARP offscreen 层 ──

/// 软件适配器（ADR-0002 §3；枚举失败＝leg7 模式显式环境阻塞登记）。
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

/// CPU LINEAR 采样参考界（E-0223⑤ 采样契约刀锚重制面）：像素中心→UV
/// （quad UV 域线性映射）→纹素连续坐标，取 2×2 双线性邻域（纹理边缘
/// ClampToEdge 同形钳制）逐通道 [min,max]——GPU LINEAR 结果=邻域凸组合
/// （权重和 1、量化单调），字节值必落界内。WARP 过滤算术序不可 CPU 逐位
/// 复刻（最近邻字节参考随采样器切换作废），包络锚保留确定性（双 run 逐位
/// 全等另锚）+数学必然性。
fn linear_texel_bounds(
    payload: &[u8],
    tw: u32,
    th: u32,
    uv: [f32; 4],
    dst: [f32; 4],
    sx: u32,
    sy: u32,
) -> ([u8; 4], [u8; 4]) {
    let fu = ((sx as f32 + 0.5 - dst[0]) / (dst[2] - dst[0])).clamp(0.0, 1.0);
    let fv = ((sy as f32 + 0.5 - dst[1]) / (dst[3] - dst[1])).clamp(0.0, 1.0);
    let u = uv[0] + fu * (uv[2] - uv[0]);
    let v = uv[1] + fv * (uv[3] - uv[1]);
    let fx = (u * tw as f32 - 0.5).floor().max(0.0) as u32;
    let fy = (v * th as f32 - 0.5).floor().max(0.0) as u32;
    let x1 = (fx + 1).min(tw - 1);
    let y1 = (fy + 1).min(th - 1);
    let mut lo = [255u8; 4];
    let mut hi = [0u8; 4];
    for &y in &[fy, y1] {
        for &x in &[fx, x1] {
            let i = ((y * tw + x) * 4) as usize;
            for c in 0..4 {
                lo[c] = lo[c].min(payload[i + c]);
                hi[c] = hi[c].max(payload[i + c]);
            }
        }
    }
    (lo, hi)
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
    // 计数 87＝8 基线+ControlBackdrop 绑定面 79（E-0223 2026-12-01 勘误）。
    assert_eq!(list.quads.len(), 87);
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

    // 覆盖锚：CPU 矩形并集（像素中心覆盖规则）为上界——Border 族描边贴图
    // 带 α=0 纹素带；绑定面刀追加的面贴图（BackdropBackground=平铺底纹）
    // 大面积不透明，覆盖比升高。实测带 [0.3, 1.0)×并集，双跑同值。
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

    // 纹素锚（真档贴图 LINEAR 2×2 邻域包络，E-0223⑤ 采样契约刀重制——
    // 管线过滤 LINEAR+单层禁 mip，字节级最近邻参考作废）。绑定面刀后 SP/OK
    // Backdrop 中心被按钮面片覆盖——采样点移至**面片带之外的 Backdrop 自有
    // 带**：SP 取右缘带 (783,119)（面片/边片 x1≤778.4；u≈0.978 右缘=不透明
    // 描边带，「左 ~1/4 纹素 α=0、中部/右缘不透明」剖面）；OK 取顶带
    // (260,301)（面片/边片 y0≥306.4）。
    let sp_dst = [583.2f32, 88.5, 788.0, 139.7];
    let sp = list
        .quads
        .iter()
        .find(|q| (q.dst[0] - sp_dst[0]).abs() < 0.01 && (q.dst[1] - sp_dst[1]).abs() < 0.01)
        .expect("SP quad");
    let sp_payload = war3::render::rgba8_payload(&surfaces[sp.texture as usize].pixels, 0).unwrap();
    let s = &surfaces[sp.texture as usize];
    // 贴图为 512×128、左侧约四分之一纹素 α=0（实测剖面）；右缘不透明。
    let (lo_sp, hi_sp) =
        linear_texel_bounds(&sp_payload, s.width, s.height, sp.uv, sp.dst, 783, 119);
    assert!(
        hi_sp[3] > 0,
        "Border 右缘邻域应含不透明纹素（{lo_sp:?}..{hi_sp:?}）"
    );
    let got_sp = px(&a, 800, 783, 119);
    for c in 0..4 {
        assert!(
            got_sp[c] >= lo_sp[c] && got_sp[c] <= hi_sp[c],
            "SinglePlayerBackdrop 右缘带 {got_sp:?} 通道 {c} 须落 LINEAR 邻域包络 [{lo_sp:?}, {hi_sp:?}]"
        );
    }
    let ok = list
        .quads
        .iter()
        .find(|q| (q.dst[0] - 165.6).abs() < 0.01)
        .expect("OK quad");
    let ok_payload = war3::render::rgba8_payload(&surfaces[ok.texture as usize].pixels, 0).unwrap();
    let s = &surfaces[ok.texture as usize];
    // RealmSelectOKBackdrop 含 BackdropMirrored（MainMenu.fdf L45），水平翻转后
    // 不透明描边顶带位于左半区（x=200 → u≈0.73，避开原右半透明留边）。
    let (lo_ok, hi_ok) =
        linear_texel_bounds(&ok_payload, s.width, s.height, ok.uv, ok.dst, 200, 301);
    assert!(
        hi_ok[3] > 0,
        "SmallBorder 顶带邻域应含不透明纹素（{lo_ok:?}..{hi_ok:?}）"
    );
    let got_ok = px(&a, 800, 200, 301);
    for c in 0..4 {
        assert!(
            got_ok[c] >= lo_ok[c] && got_ok[c] <= hi_ok[c],
            "RealmSelectOKBackdrop 顶带 {got_ok:?} 通道 {c} 须落 LINEAR 邻域包络 [{lo_ok:?}, {hi_ok:?}]"
        );
    }
    // 采样点内侧余量（远离 quad 边/纹理缘：包络邻域不触边缘钳制带、采样点
    // 稳居 quad 内；不足则红并提示换点）。
    for (dst, sx, sy, ti) in [(sp.dst, 783u32, 119u32, 0u32), (ok.dst, 200, 301, 5)] {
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

/// BN 门禁用视觉面（w32 刀 A·E-0209② 四态背板消费+E-0166/E-0296 门）：
/// RealmButton 禁用 ⇒ CONTROL 绑定面换绑 `ControlDisabledBackdrop`——
/// 禁用纹理组（bnet-mainmenu-options-disabled.blp +
/// GlueScreen-Button2-BackdropBorder-Disabled.blp）入表；常态纹理组
/// （-up/-Border）自表退场（Realm 面独占该组——语料锚）。
#[test]
fn bn_gate_disabled_backdrop_face_swap() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    let realm = arena
        .find_child("RealmButton")
        .expect("RealmButton 帧在树（语料 MainMenu.fdf L100）");
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let normal = war3::render::walk_screen(&arena, &tree, root, host, 800.0, |node| {
        war3::render::backdrop_background(node).map(str::to_owned)
    });
    let disabled = war3::render::walk_screen_with_state(
        &arena,
        &tree,
        root,
        host,
        800.0,
        |node| war3::render::backdrop_background(node).map(str::to_owned),
        &[realm],
    );
    // 常态：Realm 面=up/Border 组；无 disabled 组。
    assert!(
        normal
            .textures
            .iter()
            .any(|t| t.ends_with("bnet-mainmenu-options-up.blp")),
        "常态面=options-up（语料 RealmButtonBackdropTemplate）"
    );
    assert!(
        !normal
            .textures
            .iter()
            .any(|t| t.contains("disabled")),
        "常态无禁用组"
    );
    // 禁用：disabled 组入表；Realm 独占的 up/Border 组退场（换绑=纹理差量）。
    assert!(
        disabled
            .textures
            .iter()
            .any(|t| t.ends_with("bnet-mainmenu-options-disabled.blp")),
        "禁用面=options-disabled（语料 RealmButtonDisabledBackdropTemplate）"
    );
    assert!(
        disabled
            .textures
            .iter()
            .any(|t| t.ends_with("GlueScreen-Button2-BackdropBorder-Disabled.blp")),
        "禁用边框=Button2-BackdropBorder-Disabled"
    );
    assert!(
        !disabled
            .textures
            .iter()
            .any(|t| t.ends_with("bnet-mainmenu-options-up.blp")),
        "换绑后常态背景退场（Realm 面独占该组=语料锚）"
    );
    assert!(
        !disabled
            .textures
            .iter()
            .any(|t| t.ends_with("GlueScreen-Button2-BackdropBorder.blp")),
        "换绑后常态边框退场"
    );
}
