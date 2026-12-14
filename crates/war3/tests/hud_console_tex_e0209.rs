//! 控制台 Texture 语句面发射套件（CAM-CONSOLE 2026-12-12；CAM-EV3 ⑦ 语料
//! 定谳消费：ConsoleUI.fdf 9 面/ResourceBar.fdf 3 图标＝帧定义声明侧，
//! DecorateFileNames 裸名链〔E-0183①〕；零 REA job。语料门=sha16 直读，
//! 缺语料 panic 不静默绿）。

use std::path::Path;
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::mpq::{Archive, CryptTable};

mod common;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);
const CORPUS: &str = INSTALL;

/// 生效档直读（E-0130 序首中=War3Patch.mpq）＋sha16 身份钉。
fn read_effective(rel: &str, sha16: &str) -> Vec<u8> {
    let path = Path::new(INSTALL).join("War3Patch.mpq");
    let mut archive = Archive::open(&path).expect("War3Patch.mpq 开档");
    let crypt = CryptTable::new();
    let data = archive
        .read_file(&crypt, rel.as_bytes())
        .expect("{rel} 抽取失败");
    let got: String = common::sha256(&data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert!(got.starts_with(sha16), "{rel} sha16={got}");
    data
}

#[test]
fn corpus_console_fdf_sha_pins() {
    read_effective("UI\\FrameDef\\UI\\ConsoleUI.fdf", "76a3208eef2cbfa8");
    read_effective("UI\\FrameDef\\UI\\ResourceBar.fdf", "88a62703a9a8a023");
}

fn real_session() -> war3::game_session::GameSession {
    use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
    let path = Path::new(DOTA);
    assert!(path.exists(), "缺基准语料 DotA v6.83d.w3x");
    let policy = LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    match LoadSession::new(path, policy).run() {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    }
}

fn face_resolver(node: &war3::fdf::tree::Node) -> Option<String> {
    war3::render::backdrop_background(node)
        .or_else(|| war3::render::frameui::texture_face_file(node))
        .map(str::to_owned)
}

#[test]
fn consoleui_def_tree_has_nine_texture_faces_with_alpha_key() {
    let session = real_session();
    let rt = HudRuntime::bind(&session, HudAssetContext::new(CORPUS)).expect("绑定");
    let b = rt.binding("ConsoleUI").expect("ConsoleUI 绑定");
    let tree = b.tree.as_ref().expect("ConsoleUI 独立树");
    let tex_nodes: Vec<_> = tree
        .nodes()
        .iter()
        .filter(|n| {
            matches!(
                n.kind,
                war3::fdf::tree::NodeKind::Element(war3::fdf::ElementKind::Texture)
            )
        })
        .collect();
    assert_eq!(tex_nodes.len(), 9, "ConsoleUI.fdf Texture 元素数");
    let files: Vec<&str> = tex_nodes
        .iter()
        .filter_map(|n| war3::render::frameui::texture_face_file(n))
        .collect();
    assert_eq!(files.len(), 9, "File 三读器命中数：{files:?}");
    // 语料值面（ConsoleUI.fdf 生效档全文，CAM-EV3 ⑦；HUD-CONSOLEFIX R329 轴序勘正）：
    // 九面全 ALPHAKEY；顶带首面 FDF `TexCoord 0, 1, 0, 0.125`（[left, right, top, bottom]）
    // 按 E-0085 0x1da（4f→+0x48/+0x50/+0x44/+0x4c）＋E-0223 FUN_6f0c0ef0/6f0c0e60
    // 映射为 DrawQuad::uv `[u0, v0, u1, v1] = [0.0, 0.0, 1.0, 0.125]`。
    for n in &tex_nodes {
        assert_eq!(
            war3::render::frameui::texture_face_alpha_mode(n),
            1,
            "ALPHAKEY=1（{:?}）",
            war3::render::frameui::texture_face_file(n)
        );
    }
    let want_uvs: [[f32; 4]; 9] = [
        [0.0, 0.0, 1.0, 0.125],
        [0.0, 0.0, 0.33984375, 0.125],
        [0.79296875, 0.0, 1.0, 0.125],
        [0.0, 0.0, 1.0, 0.125],
        [0.0, 0.0, 1.0, 0.125],
        [0.0, 0.3125, 1.0, 1.0],
        [0.0, 0.4140625, 1.0, 1.0],
        [0.0, 0.3125, 1.0, 1.0],
        [0.0, 0.3125, 1.0, 1.0],
    ];
    for (i, (n, want)) in tex_nodes.iter().zip(&want_uvs).enumerate() {
        let got = war3::render::frameui::texture_face_texcoord(n).expect("TexCoord");
        assert_eq!(got, *want, "ConsoleUI face[{i}] DrawQuad::uv [u0,v0,u1,v1]");
        assert!(got[0] < got[2] && got[1] < got[3], "face[{i}] 非退化 UV");
    }
    let first = tex_nodes[0];
    assert_eq!(first.layout.width, Some(0.256));
    assert_eq!(first.layout.height, Some(0.032));
}

#[test]
fn consoleui_faces_emit_via_walk() {
    let session = real_session();
    let rt = HudRuntime::bind(&session, HudAssetContext::new(CORPUS)).expect("绑定");
    let b = rt.binding("ConsoleUI").expect("ConsoleUI 绑定");
    let tree = b.tree.as_ref().expect("ConsoleUI 独立树");
    let arena = rt.arena();
    // 诊断层：arena 子帧形状（Texture 面帧是否在链、def_node 回填与否）。
    let kids = arena.children(b.frame);
    let diag: Vec<String> = kids
        .iter()
        .map(|&k| {
            let body = arena.body(k);
            format!(
                "kind={:?} name={:?} def_node={:?}",
                body.fdf_kind, body.fdf_name, body.def_node
            )
        })
        .collect();
    assert!(
        kids.iter()
            .filter(|&k| arena.body(*k).fdf_kind.as_deref() == Some("Texture"))
            .count()
            >= 9,
        "Texture 面帧不在 arena 子链：{diag:?}"
    );
    let host = war3::fdf::layout::LayoutRect {
        c: [0.0, 0.0, 0.8, 0.6],
    };
    let list = war3::render::walk_screen(arena, tree, b.frame, host, 1.0, face_resolver);
    let names: Vec<&str> = list.textures.iter().map(|s| s.as_str()).collect();
    assert!(
        list.quads.len() >= 9,
        "ConsoleUI 走查 quad 数 {}<9——textures={names:?} 子链={diag:?}",
        list.quads.len()
    );
    // 九面 File 裸名（补 .blp 完成名）全在纹理表。
    for bare in [
        "ConsoleTexture01",
        "ConsoleTexture02",
        "ConsoleTexture03",
        "ConsoleTexture04",
    ] {
        let completed = format!("{bare}.blp");
        assert!(
            names.iter().any(|n| n.contains(bare)),
            "纹理表缺 {completed}：{names:?}"
        );
    }
    // ALPHAKEY 模式字节随表入列（首见写入；九面同键四贴图→四条目 mode=1）。
    for (i, m) in list.texture_modes.iter().enumerate() {
        let contains_console = list.textures[i].contains("ConsoleTexture");
        if contains_console {
            assert_eq!(*m, 1, "ALPHAKEY 模式（{}）", list.textures[i]);
        }
    }
}

#[test]
fn resourcebar_icons_emit_three_quads_via_walk() {
    let session = real_session();
    let rt = HudRuntime::bind(&session, HudAssetContext::new(CORPUS)).expect("绑定");
    let b = rt
        .binding("ResourceBarFrame")
        .expect("ResourceBarFrame 绑定");
    let tree = b.tree.as_ref().expect("ResourceBarFrame 独立树");
    let arena = rt.arena();
    let host = war3::fdf::layout::LayoutRect {
        c: [0.0, 0.0, 0.8, 0.6],
    };
    let list = war3::render::walk_screen(arena, tree, b.frame, host, 1.0, face_resolver);
    let names: Vec<&str> = list.textures.iter().map(|s| s.as_str()).collect();
    let icon_quads = list
        .quads
        .iter()
        .filter(|q| {
            list.textures
                .get(q.texture as usize)
                .map(|t| t.contains("Icon"))
                .unwrap_or(false)
        })
        .count();
    assert_eq!(
        icon_quads, 3,
        "三图标面（Gold/Lumber/Supply）quads={icon_quads} textures={names:?}"
    );
}

#[test]
fn first_frame_console_uv_alphakey_scale_and_resourcebar_topright_r327() {
    let session = real_session();
    let mut rt = HudRuntime::bind(&session, HudAssetContext::new(CORPUS)).expect("绑定");
    let (list, stats) = rt.first_frame();
    assert_eq!(stats.quads, 12, "首帧 9 ConsoleUI + 3 ResourceBar 图标");
    assert_eq!(
        list.texture_modes.len(),
        list.textures.len(),
        "merge_draw_list＋skins_resolved 须保持 texture_modes 与 textures 同长"
    );
    assert_eq!(
        list.texture_flags.len(),
        list.textures.len(),
        "texture_flags 须与 textures 同长"
    );
    // ConsoleTexture01..04（经 [Default] 解析为 HumanUITile01..04.blp）须全部保留 ALPHAKEY(1)。
    let mut console_tex_checked = 0usize;
    for (i, tex) in list.textures.iter().enumerate() {
        if tex.contains("UITile0") {
            assert_eq!(
                list.texture_modes[i], 1,
                "控制台纹理 {tex} 经 merge+remap 后须保留 ALPHAKEY=1"
            );
            console_tex_checked += 1;
        }
    }
    assert_eq!(console_tex_checked, 4, "ConsoleTexture01..04 全 4 张");

    let close4 = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.02);
    // 800×600 下 UiScale::from_host = (1000, 1000)：底带 4 片 [0,256]/[256,512]/[512,768]/[768,800]
    // 严丝合缝铺满全屏（无 20% 中间断口），且 UV 非退化。
    //
    // 发射序＝arena 子链序＝`AddChild FUN_6f098390` **LAYERNODE 头插**（fdf/cframe.rs 既有
    // 登记）⇒ FDF 声明序的**逆序**（首声明=顶带 01 面最后发射）。期望表按此序书写；
    // 同时以「集合相等」断言布局不依赖下标。
    let want_console_dst: [[f32; 4]; 9] = [
        [768.0, 424.0, 800.0, 600.0], // ⑨ 底带 04 BR(0,0)
        [512.0, 424.0, 768.0, 600.0], // ⑧ 底带 03 BR(-0.032,0)
        [256.0, 450.0, 512.0, 600.0], // ⑦ 底带 02 BL(0.256,0)
        [0.0, 424.0, 256.0, 600.0],   // ⑥ 底带 01 BL(0,0)
        [768.0, 0.0, 800.0, 32.0],    // ⑤ 顶带 04 TR(0,0)
        [512.0, 0.0, 768.0, 32.0],    // ④ 顶带 03 TR(-0.032,0)
        [459.0, 0.0, 512.0, 32.0],    // ③ 顶带 02 TR(-0.288,0)
        [256.0, 0.0, 343.0, 32.0],    // ② 顶带 02 TL(0.256,0)
        [0.0, 0.0, 256.0, 32.0],      // ① 顶带 01 TL(0,0)
    ];
    let mut got: Vec<[f32; 4]> = Vec::new();
    for (i, want) in want_console_dst.iter().enumerate() {
        let q = &list.quads[i];
        assert!(
            close4(q.dst, *want),
            "ConsoleUI quad[{i}] dst={:?} 期望 {want:?}",
            q.dst
        );
        assert!(
            q.uv[0] < q.uv[2] && q.uv[1] < q.uv[3],
            "ConsoleUI quad[{i}] uv={:?} 不可退化为单行/单列",
            q.uv
        );
        got.push(q.dst);
    }
    // 集合锚（不依赖发射下标）：九面恰为顶带五片＋底带四片。
    let mut sorted_got = got.clone();
    sorted_got.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut sorted_want = want_console_dst.to_vec();
    sorted_want.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(sorted_got.len(), sorted_want.len());
    for (g, w) in sorted_got.iter().zip(&sorted_want) {
        assert!(close4(*g, *w), "集合锚 dst={g:?} 期望 {w:?}");
    }
    // 无断口（不依赖发射下标）：底带四片 x 区间连续覆盖 [0,800]。
    let bottom_xs: Vec<(f32, f32)> = list.quads[..9]
        .iter()
        .filter(|q| (q.dst[3] - 600.0).abs() < 0.02)
        .map(|q| (q.dst[0], q.dst[2]))
        .collect();
    let mut xs = bottom_xs.clone();
    xs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    assert_eq!(
        xs,
        vec![(0.0, 256.0), (256.0, 512.0), (512.0, 768.0), (768.0, 800.0)],
        "底带四片须严丝合缝铺满全屏宽"
    );
    // 顶带五片同理覆盖 [0,800]×[0,32]。
    let mut top_xs: Vec<(f32, f32)> = list.quads[..9]
        .iter()
        .filter(|q| (q.dst[1] - 0.0).abs() < 0.02)
        .map(|q| (q.dst[0], q.dst[2]))
        .collect();
    top_xs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    assert_eq!(
        top_xs,
        vec![
            (0.0, 256.0),
            (256.0, 343.0),
            (459.0, 512.0),
            (512.0, 768.0),
            (768.0, 800.0)
        ]
    );
    // ResourceBarFrame 3 图标：E-0333 C-EV10-5 (0x6f34ac85) 右上角锚 2↔2，
    // 栏左缘 = 800 - 0.33828125*1000 = 461.71875；发射序同为头插逆序
    // （Supply、Lumber、Gold）。图标嵌在右顶带内、全部位于栏矩形里。
    let bar_left = 800.0 - 0.33828125 * 1000.0;
    let icon_side = 0.01640625 * 1000.0;
    let icon_y = 0.003125 * 1000.0;
    let want_icons: [[f32; 4]; 3] = [
        [
            bar_left + 0.17265625 * 1000.0,
            icon_y,
            bar_left + 0.17265625 * 1000.0 + icon_side,
            icon_y + icon_side,
        ],
        [
            bar_left + 0.0859375 * 1000.0,
            icon_y,
            bar_left + 0.0859375 * 1000.0 + icon_side,
            icon_y + icon_side,
        ],
        [bar_left, icon_y, bar_left + icon_side, icon_y + icon_side],
    ];
    for (i, want) in want_icons.iter().enumerate() {
        let q = &list.quads[9 + i];
        assert!(
            close4(q.dst, *want),
            "ResourceBar 图标[{i}] dst={:?} 期望 {want:?}（栏左缘 {bar_left}）",
            q.dst
        );
        assert!(
            q.dst[2] <= 800.02 && q.dst[0] >= bar_left - 0.02,
            "图标须在右上锚定的栏矩形内"
        );
    }

    // 宽屏 1280×720（UiScale = (1600, 1200)）：底带仍满宽无断口、资源栏仍右对齐
    // （区间断言，不依赖发射下标）。
    let mut rt_wide = HudRuntime::bind(
        &session,
        HudAssetContext::new(CORPUS).with_resolution(1280, 720),
    )
    .expect("宽屏绑定");
    let (wlist, _) = rt_wide.first_frame();
    let mut w_bottom: Vec<(f32, f32, f32)> = wlist.quads[..9]
        .iter()
        .filter(|q| (q.dst[3] - 720.0).abs() < 0.05)
        .map(|q| (q.dst[0], q.dst[2], q.dst[1]))
        .collect();
    w_bottom.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let wx = |v: f32| v * 1600.0;
    let wy = |v: f32| v * 1200.0;
    let want_w_bottom = [
        (wx(0.0), wx(0.256), 720.0 - wy(0.176)),
        (wx(0.256), wx(0.512), 720.0 - wy(0.15)),
        (wx(0.512), wx(0.768), 720.0 - wy(0.176)),
        (wx(0.768), wx(0.8), 720.0 - wy(0.176)),
    ];
    assert_eq!(w_bottom.len(), 4, "宽屏底带四片");
    for (g, w) in w_bottom.iter().zip(&want_w_bottom) {
        assert!(
            (g.0 - w.0).abs() < 0.05 && (g.1 - w.1).abs() < 0.05 && (g.2 - w.2).abs() < 0.05,
            "宽屏底带片 {g:?} 期望 {w:?}（f32 逐路径舍入容差）"
        );
    }
    let wide_bar_left = 1280.0 - 0.33828125 * 1600.0;
    for q in &wlist.quads[9..12] {
        assert!(
            (q.dst[0] - wide_bar_left).abs() < 500.0
                && q.dst[2] <= 1280.02
                && q.dst[2] > wide_bar_left,
            "宽屏资源栏图标须位于右上锚定栏矩形内：{:?}（栏左缘 {wide_bar_left}）",
            q.dst
        );
        assert!(
            q.dst[1] >= -0.02 && q.dst[1] < 10.0,
            "宽屏图标贴顶：{:?}",
            q.dst
        );
    }
    // 栏右缘＝屏右缘：最右图标的右缘 = bar_left + 0.17265625*1600 + 图标宽。
    let rightmost = wlist.quads[9..12]
        .iter()
        .map(|q| q.dst[2])
        .fold(0.0f32, f32::max);
    assert!(
        (rightmost - (wide_bar_left + 0.17265625 * 1600.0 + 0.01640625 * 1600.0)).abs() < 0.05,
        "宽屏最右图标右缘 {rightmost}"
    );
}
