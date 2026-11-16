//! E-0223 纹理面消费刀（线E-2）：颜色调制链/边框九宫发射/平铺倍数/默认白
//! 负断言——纯消费 docs/evidence/e0223.md（今日落库），零新取证。
//!
//! 证据：E-0223②（槽9 `FUN_6f0bf8f0` 调制链：宿主 alpha×自 alpha /0xFF→
//! +0x6C，非全不透明白→本地色指针、否则 NULL=默认白；直发轨恒 0xFFFFFFFF）+
//! E-0223③（`BackdropBackgroundSize`=边框片元宽高+平铺基准；`FUN_6f0a4cd0`
//! 背景倍数=帧宽/尺寸×帧高/尺寸、边条长轴跨度=宽/尺寸−2 钳 0）+E-0223④
//! （九宫双轨：位门序 背景→BR→TR→BL→TL→B→T→R→L；EdgeFile 8 等分条带表；
//! 分文件=象限/半条；边片 0.95×尺寸内缩）+E-0223⑤（flags 生产端
//! `0x11|平铺位 0xC`，寻址 CLAMP_TO_EDGE/REPEAT 同形）+E-0216（帧树遍历/
//! frame_alpha 在帧）+E-0085/E-0069（Backdrop 属性域/值文法）。
//!
//! 语料门（循 frameui_e0216 先例）：真档 Game.dll（哈希门）+war3.mpq；
//! 九宫发射段=真档 66 文件集（FrameDef.toc 63+StandardTemplates/EscMenu/
//! BattleNet）+合成帧（真档文法 INHERITS 真档模板 `StandardButtonBackdropTemplate`
//! ——属性字面全部来自真档模板，合成侧只补 Width/Height/SetPoint 布局）。
//! 语料缺失显式 skip-with-reason。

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
use war3::render::texture::{
    sampler_semantics, ui_sampler_descriptor, ui_texture_flags, FilterChoice, WrapChoice,
    UI_TEXTURE_FLAGS_BASE,
};
use war3::render::wgpu;
use war3::render::{
    backdrop_border_pieces, edge_file_band, modulated_white_color, walk_screen, BackdropFace,
    BorderPiece, BORDER_PIECE_ORDER,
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

/// 真档 66 文件路径集（=frameui_e0216 menu_chain 同集）+可选追加合成档名。
fn corpus_paths() -> Option<(Vec<String>, CryptTable, Archive)> {
    let Some(game) = read_corpus_or_skip("Game.dll", GAME_DLL_SHA256) else {
        return None;
    };
    if !Path::new(INSTALL).join("war3.mpq").exists() {
        println!("skip-with-reason：缺基准语料 war3.mpq（真档链锚不适用）");
        return None;
    }
    let _ = game;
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
    Some((paths, crypt, archive))
}

/// 真档文法（Dfa/ValueFaces，Game.dll 哈希门）。
fn grammar() -> Option<(Dfa, ValueFaces)> {
    let Some(game) = read_corpus_or_skip("Game.dll", GAME_DLL_SHA256) else {
        return None;
    };
    let pe = PeImage::parse(&game).expect("Game.dll PE 解析");
    Some((
        Dfa::from_pe(&pe).expect("DFA"),
        ValueFaces::from_pe(&pe).expect("ValueFaces"),
    ))
}

/// 真档全链（=frameui_e0216 menu_chain；MainMenuFrame→arena）。
fn menu_chain() -> Option<(FrameTree, FrameArena, FrameId)> {
    let Some((paths, crypt, mut archive)) = corpus_paths() else {
        return None;
    };
    let Some((dfa, faces)) = grammar() else {
        return None;
    };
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

/// 合成档名（corpus_paths 集合之外的追加路径，闭包内替换服务）。
const SYNTH_PATH: &str = "UI\\FrameDef\\synthetic-e0223.fdf";

/// 合成语料链：真档 66 文件+合成帧（INHERITS 真档模板+布局）→ arena。
/// `extra`＝合成档文本（根帧 TestScreen）。
fn synthetic_chain(extra: &str) -> Option<(FrameTree, FrameArena, FrameId)> {
    let Some((mut paths, crypt, mut archive)) = corpus_paths() else {
        return None;
    };
    let Some((dfa, faces)) = grammar() else {
        return None;
    };
    paths.push(SYNTH_PATH.to_owned());
    let defs = Definitions::load(paths, |p| {
        if p == SYNTH_PATH {
            Ok(extra.as_bytes().to_vec())
        } else {
            archive.read_file(&crypt, p.as_bytes())
        }
    })
    .expect("语料装载（真档集+合成档）");
    let compiler = defs.compiler().expect("编译器");
    let tree = compiler
        .build("TestScreen", &dfa, &faces)
        .expect("TestScreen 定义树");
    let def_root = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&def_root);
    Some((tree, arena, root))
}

fn host() -> LayoutRect {
    LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    }
}

fn walk(arena: &FrameArena, tree: &FrameTree, root: FrameId) -> war3::render::DrawList {
    walk_screen(arena, tree, root, host(), 800.0, |node| {
        war3::render::backdrop_background(node).map(str::to_owned)
    })
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

fn near4(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter().zip(b).all(|(x, y)| near(*x, y))
}

// ── 模型层：调制链数值例（E-0223②） ──

/// 宿主 alpha×自 alpha→顶点色（字节域整除+NULL 白边界）。
#[test]
fn modulation_chain_numeric() {
    // 缺省路径：宿主/自全 0xFF → 合成 0xFF ≥0xFE → +0x70=NULL → 默认白。
    assert_eq!(modulated_white_color(1.0, 1.0, None), [1.0; 4]);
    // 模型未立值（face.value=0.0，SetAlpha ε 门下不可立 0）→ 宿主缺省 0xFF → 白。
    assert_eq!(modulated_white_color(0.0, 1.0, None), [1.0; 4]);
    // 0.5 → 字节 128 → 合成 128×255/255=128 → [1,1,1,128/255]。
    let c = modulated_white_color(0.5, 1.0, None);
    assert_eq!(c, [1.0, 1.0, 1.0, 128.0 / 255.0]);
    // NULL 白边界：合成 0xFE 仍走默认白（bVar<0xFE 才本地色指针）。
    assert_eq!(modulated_white_color(254.0 / 255.0, 1.0, None), [1.0; 4]);
    // 合成 0xFD → 本地色指针 [1,1,1,253/255]。
    let c = modulated_white_color(253.0 / 255.0, 1.0, None);
    assert_eq!(c, [1.0, 1.0, 1.0, 253.0 / 255.0]);
    // 双侧乘：128×128/255=64（整除）。
    let c = modulated_white_color(0.5, 0.5, None);
    assert_eq!(c, [1.0, 1.0, 1.0, 64.0 / 255.0]);
    // 本地色指针 RGB 覆写建模面：非白 RGB → 恒本地色（+0x70=&this+0x69）。
    let c = modulated_white_color(1.0, 1.0, Some([0.25, 0.5, 0.75]));
    assert_eq!(c, [0.25, 0.5, 0.75, 1.0]);
}

// ── 模型层：8 等分条带表+flags 生产端（E-0223④⑤） ──

#[test]
fn band_table_and_producer_flags() {
    // EdgeFile 8 等分条带表（FUN_6f0a4cd0 位门常量；角=上半区、边=下半区）。
    assert_eq!(edge_file_band(BorderPiece::BottomRight), [0.5, 0.625]);
    assert_eq!(edge_file_band(BorderPiece::TopRight), [0.625, 0.75]);
    assert_eq!(edge_file_band(BorderPiece::BottomLeft), [0.75, 0.875]);
    assert_eq!(edge_file_band(BorderPiece::TopLeft), [0.875, 1.0]);
    assert_eq!(edge_file_band(BorderPiece::Bottom), [0.0, 0.125]);
    assert_eq!(edge_file_band(BorderPiece::Top), [0.125, 0.25]);
    assert_eq!(edge_file_band(BorderPiece::Right), [0.25, 0.375]);
    assert_eq!(edge_file_band(BorderPiece::Left), [0.375, 0.5]);
    // 发射序＝位门 if 序（BR/TR/BL/TL → B/T/R/L）。
    assert_eq!(
        BORDER_PIECE_ORDER
            .iter()
            .copied()
            .map(|p| p.flag_name())
            .collect::<Vec<_>>(),
        ["BR", "UR", "BL", "UL", "B", "T", "R", "L"]
    );
    // flags 生产端（FUN_6f0c11e0：0x11 | 平铺位 0xC）。
    assert_eq!(ui_texture_flags(false), 0x11);
    assert_eq!(ui_texture_flags(true), 0x1D);
    assert_eq!(UI_TEXTURE_FLAGS_BASE, 0x11);
    // 寻址语义（E-0223⑤：缺省双轴 CLAMP=扩展活路径 CLAMP_TO_EDGE 承载、
    // 平铺位双轴 REPEAT——wgpu 同形映射）。
    let clamp = sampler_semantics(ui_texture_flags(false));
    assert!(matches!(clamp.wrap_s, WrapChoice::Clamp));
    assert!(matches!(clamp.wrap_t, WrapChoice::Clamp));
    let repeat = sampler_semantics(ui_texture_flags(true));
    assert!(matches!(repeat.wrap_s, WrapChoice::Repeat));
    assert!(matches!(repeat.wrap_t, WrapChoice::Repeat));
}

/// UI 采样器消费面（菜单层合成契约刀，E-0223⑤ 管线切换锚）：flags
/// `0x11|平铺位` → wgpu 采样器描述——过滤=`&3=1`→LINEAR（min LUT[1]=
/// 0x2601/mag LUT[1]）、`&0x10` 单层禁 mip→lod 钳 [0,0]（mip 链在场也只采
/// level 0）、寻址=平铺双轴 REPEAT/缺省双轴 CLAMP_TO_EDGE。与
/// [`sampler_semantics`] 语义层对表（过滤位/单层位一致），管线面（FramePipeline
/// 双采样器）单源消费本描述。
#[test]
fn ui_sampler_descriptor_contract() {
    for tile in [false, true] {
        let d = ui_sampler_descriptor(tile);
        assert_eq!(d.mag_filter, wgpu::FilterMode::Linear, "&3=1→mag LINEAR");
        assert_eq!(d.min_filter, wgpu::FilterMode::Linear, "&3=1→min LINEAR");
        assert_eq!(d.mipmap_filter, wgpu::MipmapFilterMode::Nearest);
        assert_eq!(
            (d.lod_min_clamp, d.lod_max_clamp),
            (0.0, 0.0),
            "&0x10 单层禁 mip：LOD 钳 [0,0]（mip 链在场只采 level 0）"
        );
        let expect_addr = if tile {
            wgpu::AddressMode::Repeat
        } else {
            wgpu::AddressMode::ClampToEdge
        };
        assert_eq!(d.address_mode_u, expect_addr);
        assert_eq!(d.address_mode_v, expect_addr);
        assert_eq!(d.address_mode_w, expect_addr);
        assert_eq!(d.compare, None);
        assert_eq!(d.anisotropy_clamp, 1);
        // 与语义层对表：flags 过滤位/单层位的一致性（生产端 flags 集封闭）。
        let sem = sampler_semantics(ui_texture_flags(tile));
        assert!(matches!(sem.min, FilterChoice::Linear));
        assert!(matches!(sem.mag, FilterChoice::Linear));
        assert!(sem.single_layer, "&0x10 在生产端 flags 恒置位");
    }
}

// ── 模型层：九宫几何+UV（E-0223④ 直发轨体转录） ──

/// 帧矩形 [40,80,244.8,182.4]（宽 204.8/高 102.4）、边厚 25.6（0.032×800）：
/// 角片 25.6²、边片长轴内缩 0.95×25.6=24.32、M=204.8/25.6−2=6、
/// M2=102.4/25.6−2=2。
#[test]
fn border_pieces_geometry_and_uv() {
    let frame = [40.0f32, 80.0, 244.8, 182.4];
    let pieces = backdrop_border_pieces(frame, 25.6, true, false);
    assert_eq!(pieces.len(), 8, "全八片（选择子全名）");
    let expect: [(BorderPiece, [f32; 4], [f32; 4]); 8] = [
        (
            BorderPiece::BottomRight,
            [219.2, 156.8, 244.8, 182.4],
            [0.0, 0.5, 1.0, 0.625],
        ),
        (
            BorderPiece::TopRight,
            [219.2, 80.0, 244.8, 105.6],
            [0.0, 0.625, 1.0, 0.75],
        ),
        (
            BorderPiece::BottomLeft,
            [40.0, 156.8, 65.6, 182.4],
            [0.0, 0.75, 1.0, 0.875],
        ),
        (
            BorderPiece::TopLeft,
            [40.0, 80.0, 65.6, 105.6],
            [0.0, 0.875, 1.0, 1.0],
        ),
        // 边族：带区在厚度轴（B/T=v、L/R=u）、repeat 倍数在长轴。
        (
            BorderPiece::Bottom,
            [64.32, 156.8, 220.48, 182.4],
            [0.0, 0.0, 6.0, 0.125],
        ),
        (
            BorderPiece::Top,
            [64.32, 80.0, 220.48, 105.6],
            [0.0, 0.125, 6.0, 0.25],
        ),
        (
            BorderPiece::Right,
            [219.2, 104.32, 244.8, 158.08],
            [0.25, 0.0, 0.375, 2.0],
        ),
        (
            BorderPiece::Left,
            [40.0, 104.32, 65.6, 158.08],
            [0.375, 0.0, 0.5, 2.0],
        ),
    ];
    for (spec, (piece, dst, uv)) in pieces.iter().zip(expect) {
        assert_eq!(spec.piece, piece, "发射序=位门 if 序");
        assert!(
            near4(spec.dst, dst),
            "{piece:?} dst {:?} != {dst:?}",
            spec.dst
        );
        assert!(near4(spec.uv, uv), "{piece:?} uv {:?} != {uv:?}", spec.uv);
    }
    // 分文件模式：角=象限族（ec==0 支常量）。
    let split = backdrop_border_pieces(frame, 25.6, false, false);
    let corners = [
        ([0.0f32, 0.0, 0.5, 0.5]), // BR
        ([0.5, 0.0, 1.0, 0.5]),    // TR
        ([0.0, 0.5, 0.5, 1.0]),    // BL
        ([0.5, 0.5, 1.0, 1.0]),    // TL
    ];
    for (spec, uv) in split.iter().take(4).zip(corners) {
        assert!(near4(spec.uv, uv), "分文件角象限 {:?}", spec.uv);
    }
    // 分文件边=全条 [0,1]；HalfSides → B/R 下半 [0,0.5]、T/L 上半 [0.5,1]。
    let full_b = split[4].uv;
    assert!(
        near4(full_b, [0.0, 0.0, 6.0, 1.0]),
        "分文件 B 全条 {full_b:?}"
    );
    let half = backdrop_border_pieces(frame, 25.6, false, true);
    assert!(near4(half[4].uv, [0.0, 0.0, 6.0, 0.5]), "HalfSides B 下半");
    assert!(near4(half[5].uv, [0.0, 0.5, 6.0, 1.0]), "HalfSides T 上半");
    assert!(near4(half[6].uv, [0.0, 0.0, 0.5, 2.0]), "HalfSides R 下半");
    assert!(near4(half[7].uv, [0.5, 0.0, 1.0, 2.0]), "HalfSides L 上半");
}

// ── 真档面：模板属性锚+ControlBackdrop 绑定面发射（MainMenu.fdf 语料） ──

/// 真档模板 `ButtonBackdropTemplate`（StandardTemplates.fdf 顶层
/// StandardButtonBackdropTemplate 经 INHERITS 链入树）承载九宫全属性面；
/// 模板无自身布局仍不经自有走查出 quad，但经 **ControlBackdrop 宿主绑定**
/// （E-0069③+E-0223④⑥ 绑定面刀）以宿主矩形发射：主链 69 quad＝8 基线+
/// 六主钮×7+RealmButton×5+OK/Cancel×7（每钮=面平铺片+边框片；RealmButton
/// 小尺寸 2 边片矩形退化不出）。
#[test]
fn real_template_face_and_no_emission() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    // 模板节点属性面（BackdropFace 直读真档字面）。
    let node = tree
        .named("ButtonBackdropTemplate")
        .next()
        .expect("真档模板节点在树");
    let face = BackdropFace::of(node);
    assert!(face.tile, "BackdropTileBackground 旗标");
    assert_eq!(face.background_size, Some(0.032), "E-0223③ 边厚定谳值");
    assert_eq!(face.background_insets, Some([0.004; 4]));
    assert_eq!(
        face.edge_file.as_deref(),
        Some("UI\\Widgets\\Glues\\GlueScreen-Button1-BackdropBorder.blp")
    );
    let expect_names: Vec<String> = ["UL", "UR", "BL", "BR", "T", "L", "B", "R"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(face.corner_flags, Some(expect_names), "CornerFlags 八名");
    // 主链 DrawList：69 quad（8 基线+绑定面 61）；flags 表=首见写入
    // （面贴图 tile=0x1D/边框贴图 repeat=0x1D/非平铺背景 0x11）。
    let list = walk(&arena, &tree, root);
    assert_eq!(
        list.quads.len(),
        69,
        "无布局模板经 ControlBackdrop 宿主绑定发射（自身走查仍不出）"
    );
    assert_eq!(
        list.texture_flags,
        vec![0x11, 0x1D, 0x1D, 0x11, 0x1D, 0x11],
        "flags 首见写入（绑定面 tile/repeat 位激活）"
    );
    // 默认白负断言：主链帧 face.value=0（未立值）→ 背景色走缺省白路径。
    for q in &list.quads {
        assert_eq!(
            q.color, [1.0; 4],
            "未立值 alpha → 默认白（E-0223② NULL 面）"
        );
    }
}

// ── 合成语料：真档模板 INHERITS+布局 → 九宫全发射（E-0223④） ──

/// TestNineSlice＝INHERITS 真档 StandardButtonBackdropTemplate（属性字面
/// 全部真档）+Width 0.256/Height 0.128/SetPoint TOPLEFT(0.05,−0.1) →
/// 帧矩形 [40,80,244.8,182.4]、边厚 25.6、Insets 3.2、M=6、M2=2。
const NINESLICE_FDF: &str = concat!(
    "Frame \"FRAME\" \"TestScreen\" {\n",
    "    Frame \"BACKDROP\" \"TestNineSlice\" INHERITS \"StandardButtonBackdropTemplate\" {\n",
    "        Width 0.256,\n",
    "        Height 0.128,\n",
    "        SetPoint TOPLEFT, \"TestScreen\", TOPLEFT, 0.05, -0.1,\n",
    "    }\n",
    "}\n",
);

#[test]
fn synthetic_nineslice_full_emission() {
    let Some((tree, arena, root)) = synthetic_chain(NINESLICE_FDF) else {
        return;
    };
    let list = walk(&arena, &tree, root);
    assert_eq!(list.quads.len(), 9, "背景 1+边框 8（E-0223④ 双轨直发面）");
    assert_eq!(
        list.textures,
        vec![
            "UI\\Widgets\\Glues\\GlueScreen-Button1-BackdropBackground.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Button1-BackdropBorder.blp",
        ],
        "纹理表（背景先、EdgeFile 后）"
    );
    // 平铺位：背景 Tile 旗标+边贴图 repeat 伸缩 → 生产端 flags 均带 0xC。
    assert_eq!(
        list.texture_flags,
        vec![ui_texture_flags(true), ui_texture_flags(true)]
    );
    // 背景片：Insets 3.2 内缩、Tile 倍数=帧全矩形/尺寸（204.8/25.6=8×
    // 102.4/25.6=4，E-0223③ FUN_6f0a4cd0 fStack 面）。
    let bg = &list.quads[0];
    assert!(
        near4(bg.dst, [43.2, 83.2, 241.6, 179.2]),
        "Insets 内缩 {:?}",
        bg.dst
    );
    assert!(
        near4(bg.uv, [0.0, 0.0, 8.0, 4.0]),
        "Tile 平铺倍数 {:?}",
        bg.uv
    );
    assert_eq!(bg.texture, 0);
    assert_eq!(bg.color, [1.0; 4], "未立值 alpha → 默认白");
    assert_eq!(bg.frame_alpha, 0.0, "frame_alpha 忠实记录");
    // 边框 8 片：几何/UV 表锚+恒白直发面（E-0223②(b)）。
    let expect: [[f32; 4]; 8] = [
        [219.2, 156.8, 244.8, 182.4],
        [219.2, 80.0, 244.8, 105.6],
        [40.0, 156.8, 65.6, 182.4],
        [40.0, 80.0, 65.6, 105.6],
        [64.32, 156.8, 220.48, 182.4],
        [64.32, 80.0, 220.48, 105.6],
        [219.2, 104.32, 244.8, 158.08],
        [40.0, 104.32, 65.6, 158.08],
    ];
    let expect_uv: [[f32; 4]; 8] = [
        [0.0, 0.5, 1.0, 0.625],
        [0.0, 0.625, 1.0, 0.75],
        [0.0, 0.75, 1.0, 0.875],
        [0.0, 0.875, 1.0, 1.0],
        [0.0, 0.0, 6.0, 0.125],
        [0.0, 0.125, 6.0, 0.25],
        [0.25, 0.0, 0.375, 2.0],
        [0.375, 0.0, 0.5, 2.0],
    ];
    for (i, q) in list.quads[1..].iter().enumerate() {
        assert!(
            near4(q.dst, expect[i]),
            "片{i} dst {:?} != {:?}",
            q.dst,
            expect[i]
        );
        assert!(
            near4(q.uv, expect_uv[i]),
            "片{i} uv {:?} != {:?}",
            q.uv,
            expect_uv[i]
        );
        assert_eq!(q.texture, 1, "EdgeFile 贴图槽");
        assert_eq!(q.color, [1.0; 4], "直发轨恒 0xFFFFFFFF");
    }
}

/// 调制链接通（真档链面）：SP 帧 face.value=0.5 → 背景色 128/255；
/// 同帧边框（若在）恒白——九宫帧差分：背景调制、边框不调制。
#[test]
fn modulation_via_frame_alpha() {
    let Some((tree, arena, root)) = menu_chain() else {
        return;
    };
    // 真档主链：SP face.value=0.5 → SP 背景四边形色 [1,1,1,128/255]
    //（宿主字节 128×自 255/255=128）；其余帧不受影响。
    let mut arena2 = arena;
    let sp = arena2.find_child("SinglePlayerBackdrop").unwrap();
    arena2.body_mut(sp).face.value = 0.5;
    let list = walk(&arena2, &tree, root);
    let sp_quad = list
        .quads
        .iter()
        .find(|q| near(q.dst[0], 583.2) && near(q.dst[1], 88.5))
        .expect("SP quad");
    let expect = 128.0f32 / 255.0;
    assert!(
        (sp_quad.color[3] - expect).abs() < 1e-6,
        "宿主 alpha×自 alpha → {:?}",
        sp_quad.color
    );
    assert_eq!(sp_quad.color[..3], [1.0; 3], "RGB 白（无覆写来源）");
    assert_eq!(sp_quad.frame_alpha, 0.5, "frame_alpha 记录面不变");
    let others: Vec<_> = list.quads.iter().filter(|q| q != &sp_quad).collect();
    assert!(others.iter().all(|q| q.color == [1.0; 4]), "他帧缺省白");

    // 九宫差分（合成语料）：同帧 alpha=0.5 → 背景调制、边框恒白。
    let Some((tree, arena, root)) = synthetic_chain(NINESLICE_FDF) else {
        return;
    };
    let mut arena3 = arena;
    let nine = arena3.find_child("TestNineSlice").unwrap();
    arena3.body_mut(nine).face.value = 0.5;
    let list = walk(&arena3, &tree, root);
    assert_eq!(list.quads.len(), 9);
    let expect = 128.0f32 / 255.0;
    assert!(
        (list.quads[0].color[3] - expect).abs() < 1e-6,
        "背景调制 {:?}",
        list.quads[0].color
    );
    for q in &list.quads[1..] {
        assert_eq!(q.color, [1.0; 4], "边框直发恒白（E-0223②(b)）");
    }
}

// ── 名字完成面（E-0223⑤ FUN_6f0c11e0 名缺 '.' 补 '.blp'） ──

/// TestBareName＝无 INHERITS 纯 BACKDROP+`BackdropBackground "GlueScreenBareName"`
/// （无点裸名）→入表完成形态=补 `.blp`（texture_index 名字完成端锚）。
const BARENAME_FDF: &str = concat!(
    "Frame \"FRAME\" \"TestScreen\" {
",
    "    Frame \"BACKDROP\" \"TestBareName\" {
",
    "        Width 0.256,
",
    "        Height 0.128,
",
    "        SetPoint TOPLEFT, \"TestScreen\", TOPLEFT, 0.05, -0.1,
",
    "        BackdropBackground \"GlueScreenBareName\",
",
    "    }
",
    "}
",
);

#[test]
fn synthetic_bare_name_completed_to_blp() {
    let Some((tree, arena, root)) = synthetic_chain(BARENAME_FDF) else {
        return;
    };
    let list = walk(&arena, &tree, root);
    assert!(!list.quads.is_empty(), "裸名背景片照常发射");
    assert_eq!(
        list.textures,
        vec!["GlueScreenBareName.blp"],
        "名缺 '.' 补 '.blp'（E-0223⑤ FUN_6f0c11e0 端锚）"
    );
}
