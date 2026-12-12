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
    // 语料值面（ConsoleUI.fdf 生效档全文，CAM-EV3 ⑦）：九面全 ALPHAKEY；
    // 顶带首面 TexCoord=(0,1,0,0.125) 宽 0.256 高 0.032。
    for n in &tex_nodes {
        assert_eq!(
            war3::render::frameui::texture_face_alpha_mode(n),
            1,
            "ALPHAKEY=1（{:?}）",
            war3::render::frameui::texture_face_file(n)
        );
    }
    let first = tex_nodes[0];
    assert_eq!(
        war3::render::frameui::texture_face_texcoord(first),
        Some([0.0, 1.0, 0.0, 0.125])
    );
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
