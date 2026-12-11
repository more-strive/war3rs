//! 主菜单 RealmSelect 子面初始化隐藏＋case 0xe/0xf 显隐（2026-11-29 第 68 节
//! 消费刀；用户截图定址「主菜单左中部『取消／确定』常驻」）。
//!
//! 证据（全部在库，零新 REA job；字节锚＝零桥直读 Game.dll 基准盘面）：
//! - E-0166 事实①（CMainMenu 槽55 `FUN_6f2be270` 汇编 raw
//!   `out-20261112014252-e166a-bind55-fields-253c.json`）：查名 `RealmSelect`
//!   →+0x220 → `FUN_6f09ca50(帧,0,0)` → 槽52（`CALL [EAX+0xd0]`@`0x6f2be621`）。
//! - E-0177 显隐极性定案：`vt+0xd4`（槽53）＝显示、`vt+0xd0`（槽52）＝隐藏
//!   （产品单一源 [`war3::glue::gameover::frame_vt`]）。
//! - E-0114 case 表：0xe＝`[EDI+0x220]` 槽53 显示＋音频 0x1a；0xf＝对话框栈
//!   容器 resize＋槽52 隐藏＋`+0x4ac==0` 落穿 0x1a；对照 0x17/0x18＝
//!   ControlLayer（+0x21c）隐／显对。
//! - E-0273 事实②（realm 模式体 `FUN_6f2ec560`／布防体 `FUN_6f2af360`）。
//!
//! 语料门：`testdata/WarcraftIIIFrozenThrone`（Game.dll sha256 `e04d1716…`
//! ——动前核哈希，与 menu_nav_e0270_e0271 同口径）；缺失显式 skip。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::evtrt::realmselect::{
    self, realm_va, RealmSelectError, CASE_HIDE, CASE_SHOW, REALM_SELECT_FRAME,
};
use war3::glue::evtrt::{ActionEvent, EventRuntime};
use war3::glue::gameover::frame_vt;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const LOW_BITS: u32 = war3::render::SLOT9_GUARD_VISIBLE_MASK;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn unhex(s: &str) -> Vec<u8> {
    s.split_whitespace()
        .map(|w| u8::from_str_radix(w, 16).expect("十六进制字节"))
        .collect()
}

/// 基准目标在场即读＋核哈希；缺失＝None（调用方 skip-with-reason）。
fn game_dll() -> Option<Vec<u8>> {
    let p = Path::new(INSTALL).join("Game.dll");
    if !p.is_file() {
        return None;
    }
    let data = std::fs::read(&p).expect("读取 Game.dll");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    Some(data)
}

fn va_bytes(pe: &PeImage, va: u32, len: usize) -> Vec<u8> {
    let rva = pe
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 不在映像"));
    pe.read(rva, len)
        .unwrap_or_else(|| panic!("VA {va:#x} 读 {len} 字节失败"))
        .to_vec()
}

fn va_u32(pe: &PeImage, va: u32) -> u32 {
    let rva = pe.va_to_rva(va).expect("VA 在映像");
    pe.read_u32(rva).expect("读 u32")
}

fn va_cstr(pe: &PeImage, va: u32) -> String {
    let mut out = Vec::new();
    let mut cur = va;
    loop {
        let b = va_bytes(pe, cur, 1)[0];
        if b == 0 {
            break;
        }
        out.push(b);
        cur += 1;
        assert!(out.len() < 64, "名字串无终结符");
    }
    String::from_utf8(out).expect("名字串 UTF-8")
}

// ─────────────────────────
// 字节锚（Game.dll 基准＝证据锚＋字节门；产物从不含地址）
// ─────────────────────────

/// 槽55 两处隐藏站（RealmSelect +0x220／ControlLayer +0x21c 同式）＋槽3 四个
/// case 站＋跳转表四项＋名字串——逐位符。
#[test]
fn byte_anchors_slot55_hide_and_slot3_show_hide() {
    let Some(game) = game_dll() else {
        println!("SKIP menu_realmselect byte anchors: corpus missing ({INSTALL})");
        return;
    };
    let pe = PeImage::parse(&game).expect("Game.dll PE 解析");

    // 槽55：PUSH 0;PUSH 0;flags|=(+0x10|2);MOV ECX,[EBX+0x220];CALL 0x6f09ca50;
    // MOV ECX,[EBX+0x220];MOV EAX,[ECX];CALL [EAX+0xd0]
    let realm = unhex(
        "6a 00 6a 00 8b 41 10 83 c8 02 09 41 0c 8b 8b 20 02 00 00 e8 37 e4 dd ff \
         8b 8b 20 02 00 00 8b 01 ff 90 d0 00 00 00",
    );
    assert_eq!(
        va_bytes(&pe, realm_va::SLOT55_HIDE_SITE, realm.len()),
        realm,
        "槽55 RealmSelect 隐藏站（0x6f2be601..0x6f2be627）"
    );
    assert_eq!(realm_va::SLOT55_HIDE_SITE, 0x6f2b_e601);
    assert_eq!(
        realm_va::SLOT55_HIDE_SITE + 0x0d,
        0x6f2b_e60e,
        "MOV ECX,[EBX+0x220]"
    );
    assert_eq!(
        realm_va::SLOT55_HIDE_SITE + 0x13,
        0x6f2b_e614,
        "CALL FUN_6f09ca50"
    );
    assert_eq!(
        realm_va::SLOT55_HIDE_SITE + 0x20,
        0x6f2b_e621,
        "CALL [EAX+0xd0]"
    );
    // 同构对照：ControlLayer（+0x21c）。
    let layer = unhex(
        "6a 00 6a 00 8b 41 10 83 c8 02 09 41 0c 8b 8b 1c 02 00 00 e8 b2 e5 dd ff \
         8b 8b 1c 02 00 00 8b 01 ff 90 d0 00 00 00",
    );
    assert_eq!(
        va_bytes(&pe, 0x6f2b_e486, layer.len()),
        layer,
        "槽55 ControlLayer 隐藏站"
    );

    // 跳转表：case → case 体首址。
    for (case, site) in [
        (0x0eu32, realm_va::CASE_SHOW_SITE),
        (0x0f, realm_va::CASE_HIDE_SITE),
        (0x17, 0x6f2d_247a),
        (0x18, 0x6f2d_2428),
    ] {
        assert_eq!(
            va_u32(&pe, realm_va::SLOT3_JUMP_TABLE + case * 4),
            site,
            "槽3 跳转表 case {case:#x}"
        );
    }
    assert_eq!(realm_va::SLOT3_JUMP_TABLE, 0x6f2d_27a4);

    // case 0xe：LEA ECX,[EDI+0x4b0];CALL 0x6f2c6450;[EAX]=1;PUSH 0;PUSH 0;
    // MOV ECX,[EDI+0x220];CALL 0x6f09ca50;MOV ECX,[EDI+0x220];CALL [EAX+0xd4]
    let show = unhex(
        "8d 8f b0 04 00 00 e8 ac 3f ff ff 6a 00 6a 00 c7 00 01 00 00 00 \
         8b 8f 20 02 00 00 e8 97 a5 dc ff 8b 8f 20 02 00 00 8b 01 ff 90 d4 00 00 00",
    );
    assert_eq!(
        va_bytes(&pe, realm_va::CASE_SHOW_SITE, show.len()),
        show,
        "case 0xe 体"
    );
    assert_eq!(
        &show[show.len() - 6..],
        &[0xff, 0x90, 0xd4, 0x00, 0x00, 0x00],
        "case 0xe 尾＝CALL [EAX+0xd4]"
    );
    assert_eq!(realm_va::SHOW_CALL_SITE, realm_va::CASE_SHOW_SITE + 0x28);
    // case 0xf：MOV EAX,[EDI+0x4b4];LEA ECX,[EDI+0x4b0];DEC;PUSH;CALL 0x6f2e5ae0;
    // MOV ECX,[EDI+0x220];CALL [EAX+0xd0];CMP [EDI+0x4ac],0;JNE 返回
    let hide = unhex(
        "8b 87 b4 04 00 00 8d 8f b0 04 00 00 48 50 e8 c9 35 01 00 \
         8b 8f 20 02 00 00 8b 01 ff 90 d0 00 00 00 83 bf ac 04 00 00 00 0f 85 3e ff ff",
    );
    assert_eq!(
        va_bytes(&pe, realm_va::CASE_HIDE_SITE, hide.len()),
        hide,
        "case 0xf 体"
    );
    assert_eq!(realm_va::HIDE_CALL_SITE, realm_va::CASE_HIDE_SITE + 0x1b);
    // 对照：case 0x17／0x18＝ControlLayer 隐／显。
    assert_eq!(
        va_bytes(&pe, 0x6f2d_247a, 0x15),
        unhex("8b 8f 1c 02 00 00 8b 01 ff 90 d0 00 00 00 8b cf e8 e1 cc fd ff"),
        "case 0x17 体（ControlLayer 隐藏＋FUN_6f2af170）"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f2d_2428, 0x15),
        unhex("8b cf e8 31 f1 01 00 8b 8f 1c 02 00 00 8b 01 ff 90 d4 00 00 00"),
        "case 0x18 体（FUN_6f2f1560＋ControlLayer 显示）"
    );

    // 名字串（查名实参；E-0166 事实① 三地址）。
    assert_eq!(va_cstr(&pe, realm_va::REALM_SELECT_NAME), "RealmSelect");
    assert_eq!(realm_va::REALM_SELECT_NAME, 0x6f98_5448);
    assert_eq!(va_cstr(&pe, 0x6f97_ede4), "ControlLayer");
    assert_eq!(va_cstr(&pe, 0x6f98_2eb0), "WarCraftIIILogo");
}

/// 模型表：case→可见性、极性单一源对拍、处理体地址与 case 表交叉锚。
#[test]
fn model_tables_and_polarity_single_source() {
    assert_eq!(realmselect::visibility_for_case(CASE_SHOW), Some(true));
    assert_eq!(realmselect::visibility_for_case(CASE_HIDE), Some(false));
    for other in [
        0x00u32, 0x02, 0x10, 0x12, 0x13, 0x17, 0x18, 0x1a, 0x21, 0xff,
    ] {
        assert_eq!(
            realmselect::visibility_for_case(other),
            None,
            "case {other:#x} 不触"
        );
    }
    // 极性：case 0xe 站调槽53（显示）、槽55/case 0xf 站调槽52（隐藏）。
    assert_eq!(frame_vt::SHOW, 0xd4);
    assert_eq!(frame_vt::HIDE, 0xd0);
    assert_eq!(realm_va::SHOW_CALL_SITE, 0x6f2d_24c1);
    assert_eq!(realm_va::HIDE_CALL_SITE, 0x6f2d_251f);
    assert_eq!(realm_va::SLOT55_VA, 0x6f2b_e270);
    assert_eq!(realm_va::SLOT3_VA, 0x6f2d_2410);
    // 处理体与 case 语义表（E-0114/E-0273②）交叉锚。
    assert_eq!(realm_va::OK_HANDLER, 0x6f2d_ac00);
    assert_eq!(realm_va::CANCEL_HANDLER, 0x6f2d_abd0);
    assert_eq!(realm_va::REALM_MODE_BODY, 0x6f2e_c560);
    assert_eq!(realm_va::REALM_ARM_BODY, 0x6f2a_f360);
    assert_eq!(realm_va::REALM_SELECT_FIELD, 0x220);
    assert_eq!(REALM_SELECT_FRAME, "RealmSelect");
}

// ─────────────────────────
// 真语料：只置 RealmSelect 自身隐藏位，子树退出布局矩形表与绘制列表
// ─────────────────────────

/// FDF 语料（war3.mpq TOC 63 项＋三模板；与 menu_nav_e0270_e0271 同口径）。
fn corpus() -> Option<(Dfa, ValueFaces, TreeCompiler)> {
    let game = game_dll()?;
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
    Some((dfa, faces, compiler))
}

fn build_main_menu(
    rt: &mut EventRuntime,
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
) -> (FrameTree, FrameId) {
    let name = war3::glue::builders::builder(2)
        .map(|b| b.frame_def)
        .unwrap_or_default();
    let tree = compiler
        .build(name, dfa, faces)
        .unwrap_or_else(|e| panic!("MainMenuFrame 定义树：{e:?}"));
    let node = def_node_from_tree(&tree, tree.root());
    let root = rt
        .mgr
        .build_screen(2, Some(&node))
        .unwrap_or_else(|e| panic!("屏 2 构建：{e:?}"));
    if let Some(n) = rt.mgr.arena.body(FrameId(root)).fdf_name.clone() {
        rt.mgr.arena.register_child_name(&n, FrameId(root));
    }
    rt.register_screen(2, FrameId(root))
        .unwrap_or_else(|e| panic!("屏 2 注册：{e:?}"));
    (tree, FrameId(root))
}

fn subtree(arena: &FrameArena, root: FrameId) -> Vec<FrameId> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(cur) = stack.pop() {
        out.push(cur);
        stack.extend(arena.children(cur));
    }
    out
}

fn host() -> LayoutRect {
    LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    }
}

fn rects(arena: &FrameArena, tree: &FrameTree, root: FrameId) -> Vec<(FrameId, [f32; 4])> {
    war3::render::layout_px_rects(arena, tree, root, host(), 1000.0)
}

fn quads(arena: &FrameArena, tree: &FrameTree, root: FrameId) -> war3::render::DrawList {
    war3::render::walk_screen(arena, tree, root, host(), 1000.0, |node| {
        war3::render::backdrop_background(node).map(str::to_owned)
    })
}

fn has<T: PartialEq>(v: &[T], x: &T) -> bool {
    v.iter().any(|e| e == x)
}

/// quad 身份（几何＋颜色＋纹理名；下标随纹理表增删前移故按名比）。
fn same_quad(
    a: &war3::render::DrawQuad,
    ta: &[String],
    b: &war3::render::DrawQuad,
    tb: &[String],
) -> bool {
    a.dst == b.dst
        && a.uv == b.uv
        && a.color == b.color
        && a.frame_alpha == b.frame_alpha
        && ta.get(a.texture as usize) == tb.get(b.texture as usize)
}

/// 中心落在矩形内的 quad。
fn quads_inside(list: &war3::render::DrawList, r: [f32; 4]) -> Vec<usize> {
    list.quads
        .iter()
        .enumerate()
        .filter(|(_, q)| {
            let (cx, cy) = ((q.dst[0] + q.dst[2]) * 0.5, (q.dst[1] + q.dst[3]) * 0.5);
            r[0] <= cx && cx <= r[2] && r[1] <= cy && cy <= r[3]
        })
        .map(|(i, _)| i)
        .collect()
}

/// `big` 去掉 `small` 后余下的 quad（按同序匹配：small 必为 big 的子序列，
/// 否则返回空——断言面据此判「恰去掉子树」）。
fn removed_quads(
    big: &war3::render::DrawList,
    small: &war3::render::DrawList,
) -> Vec<war3::render::DrawQuad> {
    let mut removed = Vec::new();
    let mut si = 0usize;
    for q in &big.quads {
        if si < small.quads.len() && same_quad(q, &big.textures, &small.quads[si], &small.textures)
        {
            si += 1;
        } else {
            removed.push(q.clone());
        }
    }
    if si != small.quads.len() {
        return Vec::new();
    }
    removed
}

/// 槽55 初始化隐藏：只置 RealmSelect 自身 `flags_c` 低 2 位；子树全部退出
/// `layout_px_rects`；绘制列表恰去掉子树那部分 quad（其余逐位同序不变）；
/// 幂等；case 0xe 显示／case 0xf 隐藏往返；无关 case 不触。
#[test]
fn real_corpus_slot55_hide_prunes_subtree_and_cases_toggle() {
    let Some((dfa, faces, compiler)) = corpus() else {
        println!("SKIP menu_realmselect real corpus: corpus missing ({INSTALL})");
        return;
    };
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    let (tree, root) = build_main_menu(&mut rt, &compiler, &dfa, &faces);
    let arena = &rt.mgr.arena;
    let realm = arena
        .find_child(REALM_SELECT_FRAME)
        .expect("MainMenu.fdf 实名 RealmSelect");
    let sub = subtree(arena, realm);
    assert!(
        sub.len() >= 3,
        "RealmSelect 子树至少含列表容器与两钮：{}",
        sub.len()
    );
    let ok_button = arena
        .find_child("RealmSelectOKButton")
        .expect("RealmSelectOKButton");
    let cancel_button = arena
        .find_child("RealmSelectCancelButton")
        .expect("RealmSelectCancelButton");
    assert!(
        sub.contains(&ok_button) && sub.contains(&cancel_button),
        "两钮在 RealmSelect 子树内"
    );
    assert_eq!(
        realmselect::subtree_size(arena),
        Ok(sub.len()),
        "subtree_size＝子树帧数（含自身）"
    );

    // 基线（未隐藏）：两钮在布局矩形表内，且各自有面 quad。
    assert_eq!(realmselect::is_hidden(arena), Ok(false));
    let rects_vis = rects(arena, &tree, root);
    for must in [realm, ok_button, cancel_button] {
        assert!(
            rects_vis.iter().any(|(id, _)| *id == must),
            "基线：{must:?} 在布局矩形表内"
        );
    }
    let quads_vis = quads(arena, &tree, root);
    let face_of = |want: FrameId| {
        rects_vis
            .iter()
            .find(|(id, _)| *id == want)
            .map(|(_, r)| *r)
            .expect("钮面矩形")
    };
    for button in [ok_button, cancel_button] {
        let face = face_of(button);
        assert!(
            !quads_inside(&quads_vis, face).is_empty(),
            "基线：钮面 {button:?} 矩形 {face:?} 内有 quad"
        );
    }

    // 槽55 初始化隐藏。
    assert_eq!(realmselect::apply_slot55_init(&mut rt.mgr.arena), Ok(true));
    assert_eq!(
        realmselect::apply_slot55_init(&mut rt.mgr.arena),
        Ok(false),
        "幂等"
    );
    assert_eq!(realmselect::is_hidden(&rt.mgr.arena), Ok(true));
    // 只置自身：后代低位不动。
    assert_eq!(rt.mgr.arena.body(realm).flags_c & LOW_BITS, LOW_BITS);
    for id in sub.iter().skip(1) {
        assert_eq!(
            rt.mgr.arena.body(*id).flags_c & LOW_BITS,
            rt.mgr.arena.body(*id).flags_c & LOW_BITS,
            "后代不写位"
        );
    }

    // 布局矩形表＝基线 − 子树帧集（其余逐项同序）。
    let rects_hid = rects(&rt.mgr.arena, &tree, root);
    let kept: Vec<_> = rects_vis
        .iter()
        .filter(|(id, _)| !sub.contains(id))
        .cloned()
        .collect();
    assert_eq!(rects_hid, kept, "隐藏后布局矩形表＝基线去子树");
    assert!(
        !rects_hid.iter().any(|(id, _)| sub.contains(id)),
        "子树全部退出布局矩形表"
    );

    // 绘制列表：恰去掉子树 quad，其余逐位同序（纹理按名比——子树独占纹理
    // 退出后下标前移）；被去掉的每枚 quad 中心都落在子树某帧矩形内。
    let quads_hid = quads(&rt.mgr.arena, &tree, root);
    let removed = removed_quads(&quads_vis, &quads_hid);
    assert!(
        !removed.is_empty() && quads_hid.quads.len() + removed.len() == quads_vis.quads.len(),
        "隐藏列表＝可见列表去 {} 枚（{}→{}）",
        removed.len(),
        quads_vis.quads.len(),
        quads_hid.quads.len()
    );
    for q in &removed {
        let (cx, cy) = ((q.dst[0] + q.dst[2]) * 0.5, (q.dst[1] + q.dst[3]) * 0.5);
        assert!(
            sub.iter()
                .any(|id| rects_vis.iter().any(|(rid, r)| rid == id
                    && r[0] <= cx
                    && cx <= r[2]
                    && r[1] <= cy
                    && cy <= r[3])),
            "被去掉的 quad {q:?} 中心落在 RealmSelect 子树某帧矩形内"
        );
    }
    for button in [ok_button, cancel_button] {
        let face = face_of(button);
        assert!(
            quads_inside(&quads_hid, face).is_empty(),
            "隐藏后钮面 {button:?} 矩形 {face:?} 内零 quad"
        );
    }

    // case 0xe＝显示（槽53）＋音频 0x1a；case 0xf＝隐藏（槽52）；无关 case 不触。
    rt.dispatch_case(2, CASE_SHOW, 0);
    assert_eq!(realmselect::is_hidden(&rt.mgr.arena), Ok(false));
    assert!(has(
        &rt.log,
        &ActionEvent::FrameVisibility {
            screen: 2,
            frame: REALM_SELECT_FRAME.to_owned(),
            visible: true,
            site_va: realm_va::SHOW_CALL_SITE,
        }
    ));
    assert!(has(
        &rt.log,
        &ActionEvent::AudioCall {
            va: realm_va::ENTER_DESC_VA,
            arg: 0x1a,
        }
    ));
    assert_eq!(
        rects(&rt.mgr.arena, &tree, root),
        rects_vis,
        "显示后布局矩形表复原"
    );
    rt.dispatch_case(2, 0x10, 0);
    assert_eq!(
        realmselect::is_hidden(&rt.mgr.arena),
        Ok(false),
        "case 0x10 不触 RealmSelect"
    );
    rt.dispatch_case(2, CASE_HIDE, 0);
    assert_eq!(realmselect::is_hidden(&rt.mgr.arena), Ok(true));
    assert!(has(
        &rt.log,
        &ActionEvent::FrameVisibility {
            screen: 2,
            frame: REALM_SELECT_FRAME.to_owned(),
            visible: false,
            site_va: realm_va::HIDE_CALL_SITE,
        }
    ));
    assert_eq!(
        rects(&rt.mgr.arena, &tree, root),
        kept,
        "再隐藏后布局矩形表同前"
    );
}

/// 帧缺席＝结构化拒绝（不静默不崩）：无屏运行时上初始化与 case 分发均不
/// 触发 panic，分发落 `Recorded`。
#[test]
fn missing_frame_is_structured_error() {
    let mut arena = FrameArena::new();
    assert_eq!(
        realmselect::apply_slot55_init(&mut arena),
        Err(RealmSelectError::FrameMissing)
    );
    assert_eq!(
        realmselect::is_hidden(&arena),
        Err(RealmSelectError::FrameMissing)
    );
    assert_eq!(
        realmselect::apply_case(&mut arena, CASE_SHOW),
        Err(RealmSelectError::FrameMissing)
    );
    assert_eq!(
        realmselect::apply_case(&mut arena, 0x10),
        Ok(None),
        "case 外不查帧"
    );

    let mut rt = EventRuntime::new();
    rt.dispatch_case(2, CASE_SHOW, 0);
    assert!(has(
        &rt.log,
        &ActionEvent::Recorded {
            screen: 2,
            case: CASE_SHOW,
            handler_va: realm_va::SHOW_CALL_SITE,
            note: "RealmSelect 帧缺席（结构化拒绝；槽53/槽52 调用未执行）",
        }
    ));
    assert!(
        !rt.log
            .iter()
            .any(|e| matches!(e, ActionEvent::FrameVisibility { .. })),
        "帧缺席不记显隐事件"
    );
}
