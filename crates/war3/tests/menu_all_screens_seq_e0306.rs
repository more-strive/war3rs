//! E-0306 增补二消费刀验收（2026-12-01 菜单写码窗 M12；先红后绿）。
//!
//! 权威契约＝`docs/evidence/e0306.md` 增补二（事实⑲–㉕＋全非联机屏角层序列编排消费契约 1–3）；
//! 机械向量＝`evidence/summaries/e0306c-screens-seq-emu.txt`（74/74 PASS，B2/B3/C3–C5/D2–D3/E4–E7/F1–F4）
//! 与 `evidence/parsers/probe_e0306c_screens_seq_emu.py` / `probe_e0306c_sections.py`。
//! 语料门：`testdata/WarcraftIIIFrozenThrone` 缺失＝skip-with-reason。

use war3::assetflow::AssetFlow;
use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::Definitions;
use war3::fdf::value::ValueFaces;
use war3::glue::screenmgr::GlueMgr;
use war3::menuflow::cornerseq::{
    CornerSeqOrchestrator, LayerCommand, LAYER_BACKGROUND, LAYER_CORNERS, LAYER_TOP_LEFT,
    LAYER_TOP_RIGHT,
};
use war3::model::MdlxModel;
use war3::mpq::chain::ArchiveChain;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::render::frameui::{
    backdrop_background, has_decorate_file_names, walk_screen_with_state_and_skin,
};
use war3::seqreq::{
    filter_by_weight_flag, match_candidates, rarity_to_weight, sequence_id_set, MediaSeqMeta,
    QueueEndOutcome, SequenceQueue, SpriteRng, SubmitOutcome, FLAG_ENQUEUE, FLAG_EXACT,
    FLAG_FORCE_LOOP_ENQUEUE, FLAG_MAX_WEIGHT, FLAG_MIN_WEIGHT, FLAG_REPLACE,
    RECORD_FLAG_COMPLETED_HOLD, SPRITE_RNG_SEED,
};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const RIGHT: &str = "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx";
const LEFT: &str = "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx";
const MAINMENU3D_ROC: &str = "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx";

fn load_model(archive: &str, path: &str) -> Option<MdlxModel> {
    let p = std::path::Path::new(INSTALL).join(archive);
    let Ok(mut arc) = Archive::open(&p) else {
        println!("SKIP menu_all_screens_seq_e0306: corpus missing ({INSTALL})");
        return None;
    };
    let crypt = CryptTable::new();
    let bytes = arc.read_file(&crypt, path.as_bytes()).expect("read");
    Some(war3::model::parse(&bytes).expect("parse"))
}

/// B1–B3：分词前缀止环＋无符号升序排序（勘正 F1）、10 条合成辨别向量、语料 6 请求与 `[24,2,4]→[8]` 回退。
#[test]
fn b2_b3_matching_kernel_and_10_synthetic_vectors() {
    // 勘正 F1：无符号 32 位升序排序（FUN_6f1a1f70）＋遇首个词表外词即止环保留已解前缀（FUN_6f18e410）。
    assert_eq!(
        sequence_id_set("MainMenu Birth").as_deref(),
        Some(&[0u32, 6][..])
    );
    assert_eq!(
        sequence_id_set("MainMenu Stand").as_deref(),
        Some(&[2u32, 6][..])
    );
    assert_eq!(
        sequence_id_set("Options RealmSelection").as_deref(),
        Some(&[23u32, 24][..])
    );
    assert_eq!(
        sequence_id_set("MainMenu UnknownWord Birth").as_deref(),
        Some(&[6u32][..])
    );
    assert_eq!(sequence_id_set("MultiplayerSubmenu Morph"), None);
    assert_eq!(sequence_id_set(""), None);

    // B3：10 条合成辨别向量（probe_e0306c_screens_seq_emu.py synth_cases × ref_match_ce0）。
    let cases: [(&str, &[&[u32]], &[u32], bool, &[usize]); 10] = [
        (
            "超集回退(反驳自身⊆请求)",
            &[&[0], &[0, 4, 6]],
            &[6, 0],
            false,
            &[1],
        ),
        ("exact=4 拒多余词", &[&[0], &[0, 4, 6]], &[6, 0], true, &[]),
        ("主词req[0]必中清零", &[&[0], &[2]], &[6, 0], false, &[]),
        (
            "请求序敏感(位权高优先)",
            &[&[4, 6], &[2, 6]],
            &[6, 2, 4],
            false,
            &[1],
        ),
        (
            "同mask少extra胜",
            &[&[2, 4, 6], &[2, 6]],
            &[6, 2],
            false,
            &[1],
        ),
        (
            "同分异词6f1818b0剔除",
            &[&[0, 6], &[1, 6], &[0, 6]],
            &[6],
            false,
            &[0, 2],
        ),
        (
            "同词多变体全保留",
            &[&[2], &[2, 4], &[2], &[2]],
            &[2],
            false,
            &[0, 2, 3],
        ),
        (
            "bit31修饰词免计extra",
            &[&[2], &[2, 0x8000_0001], &[2, 4]],
            &[2],
            false,
            &[0, 1],
        ),
        (
            "前缀回退(反驳请求⊆自身)",
            &[&[0], &[6]],
            &[6, 0],
            false,
            &[1],
        ),
        ("exact=4 拒前缀回退", &[&[0], &[6]], &[6, 0], true, &[]),
    ];
    for (name, seqs, req, exact, want) in cases {
        let id_sets: Vec<Option<Vec<u32>>> = seqs.iter().map(|s| Some(s.to_vec())).collect();
        let got = match_candidates(&id_sets, req, exact);
        assert_eq!(got, want, "B3 向量失败: {name}");
    }

    // B2：语料 TopRightPanel-Expansion 6 请求全部单命中（含 {2,4}→[1]）＋空 ids=[51,52]＋[24,2,4]→[8] 回退。
    let Some(right) = load_model("War3Patch.mpq", RIGHT) else {
        return;
    };
    let meta = MediaSeqMeta::from_model(&right);
    let id_sets: Vec<Option<Vec<u32>>> = meta.iter().map(|m| m.ids.clone()).collect();
    let empties: Vec<usize> = id_sets
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.is_none().then_some(i))
        .collect();
    assert_eq!(empties, [51, 52], "空 ids 序列仅 [51, 52]");

    for (req, want) in [
        (&[6u32, 0][..], 4usize),
        (&[6, 2][..], 5),
        (&[2][..], 3),
        (&[2, 4][..], 1),
        (&[23, 0][..], 56),
        (&[7, 0][..], 10),
        (&[24, 2, 4][..], 8),
    ] {
        assert_eq!(
            match_candidates(&id_sets, req, false),
            vec![want],
            "B2/回退请求 {req:?}"
        );
    }
    // exact=4 下 [24,2,4] 精确门拒回退。
    assert!(match_candidates(&id_sets, &[24, 2, 4], true).is_empty());
}

/// C3–C5：权重变换 2^(-rarity)、全局 RNG 初态与连续 48 抽（三组×16）、flag&0x30 筛选、MainMenu3d `{2}` 双候选。
#[test]
fn c3_c5_weight_rng_48_draws_and_mainmenu3d() {
    // C1：rarity -> weight = 1.0f / (float)pow(2.0, rarity)
    assert_eq!(rarity_to_weight(0.0).to_bits(), 1.0_f32.to_bits());
    assert_eq!(rarity_to_weight(1.0).to_bits(), 0.5_f32.to_bits());
    assert_eq!(rarity_to_weight(2.0).to_bits(), 0.25_f32.to_bits());

    // C3：CRT 静态初始化 0x6f005600 种子 0x53705269('SpRi') → [0x53705269, 0x387c2070]
    let mut rng = SpriteRng::from_seed(SPRITE_RNG_SEED);
    assert_eq!(rng.state(), [0x5370_5269, 0x387c_2070]);

    // C4：真字节 FUN_6f1a2f40 连续 48 抽（三组×16，探针机械产出，不手抄）
    let expected: [(&str, [f32; 3], [usize; 16]); 3] = [
        (
            "equal_1.0",
            [1.0, 1.0, 1.0],
            [0, 0, 0, 2, 1, 2, 0, 0, 0, 1, 2, 1, 0, 2, 2, 0],
        ),
        (
            "rarity_0_1_2",
            [1.0, 0.5, 0.25],
            [2, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
        ),
        (
            "all_zero",
            [0.0, 0.0, 0.0],
            [2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2],
        ),
    ];
    for (lbl, ws, exp) in expected {
        let got: Vec<usize> = (0..16)
            .map(|_| rng.select_candidate(&[0, 1, 2], &ws).unwrap())
            .collect();
        assert_eq!(got, exp, "C4 48 抽分组 {lbl}");
    }

    // C2：FUN_6f1a2300 (flag & 0x30) 极端权重过滤
    let ws = [0.25_f32, 1.0, 0.5, 1.0, 0.25];
    let mut c_max = vec![0, 1, 2, 3, 4];
    filter_by_weight_flag(&mut c_max, &ws, FLAG_MAX_WEIGHT);
    assert!(c_max.iter().all(|&i| ws[i] == 1.0) && c_max.len() == 2);
    let mut c_min = vec![0, 1, 2, 3, 4];
    filter_by_weight_flag(&mut c_min, &ws, FLAG_MIN_WEIGHT);
    assert!(c_min.iter().all(|&i| ws[i] == 0.25) && c_min.len() == 2);

    // C5：真实语料 MainMenu3d.mdx 请求 {2}(stand) 返回双候选 [0, 1] 并由选序体抽取
    let Some(mm3d) = load_model("war3.mpq", MAINMENU3D_ROC) else {
        return;
    };
    let meta3d = MediaSeqMeta::from_model(&mm3d);
    let ids3d: Vec<Option<Vec<u32>>> = meta3d.iter().map(|m| m.ids.clone()).collect();
    let cands3d = match_candidates(&ids3d, &[2], false);
    assert_eq!(cands3d, [0, 1], "C5 MainMenu3d.mdx {{2}} 双候选 [0, 1]");
    let mut q = SequenceQueue::new();
    let mut rng3d = SpriteRng::default();
    let out = q.submit(&[2], FLAG_REPLACE, &meta3d, &mut rng3d);
    assert!(matches!(out, SubmitOutcome::Submitted { .. }));
    let picked = q.resolve_active(&meta3d, &mut rng3d).expect("双候选可抽取");
    assert!(picked == 0 || picked == 1);
}

/// D2/D3：非循环队列 0x1000000 滞留标与 flag=1 弹旧接管＋循环对照（flag=1 拒入 / flag=3 放行）。
#[test]
fn d2_d3_queue_completed_hold_and_looping_control() {
    let Some(right) = load_model("War3Patch.mpq", RIGHT) else {
        return;
    };
    let meta = MediaSeqMeta::from_model(&right);
    let mut rng = SpriteRng::default();
    let mut q = SequenceQueue::new();

    // D2：Birth(4) f0 + Stand(5) f1 → draw(4) → ended(2→1) → draw(5) → ended(depth=1, sw=5, flags=0x1000000)
    let out_b = q.submit(&[6, 0], FLAG_REPLACE, &meta, &mut rng);
    match out_b {
        SubmitOutcome::Submitted { duration_sec, .. } => {
            assert!((duration_sec - 1.0).abs() < 0.002, "首候选时长 1.000s");
        }
        other => panic!("expected Submitted, got {other:?}"),
    }
    q.submit(&[6, 2], FLAG_ENQUEUE, &meta, &mut rng);
    assert_eq!(q.depth(), 2);
    assert_eq!(q.resolve_active(&meta, &mut rng), Some(4));
    assert_eq!(q.records()[0].flags, 0);

    // Birth 播完：2→1、待初始化
    assert_eq!(q.on_sequence_ended(&meta), QueueEndOutcome::Advanced);
    assert_eq!(q.depth(), 1);
    assert_eq!(q.active_seq(), None);
    assert_eq!(q.resolve_active(&meta, &mut rng), Some(5));

    // Stand 播完：depth<=1 非循环不弹空，置 0x1000000 滞留标，active_seq 保持 5
    assert_eq!(q.on_sequence_ended(&meta), QueueEndOutcome::CompletedHold);
    assert_eq!(q.depth(), 1);
    assert_eq!(q.active_seq(), Some(5));
    assert_ne!(q.records()[0].flags & RECORD_FLAG_COMPLETED_HOLD, 0);
    // 重绘不变
    assert_eq!(q.resolve_active(&meta, &mut rng), Some(5));

    // flag=1 入队 {6,1}：见 0x1000000 滞留标自动弹旧切 Death(6)
    q.submit(&[6, 1], FLAG_ENQUEUE, &meta, &mut rng);
    assert_eq!(q.depth(), 1);
    assert_eq!(q.active_seq(), None);
    assert_eq!(q.records()[0].flags & RECORD_FLAG_COMPLETED_HOLD, 0);
    assert_eq!(q.resolve_active(&meta, &mut rng), Some(6));

    // D3：循环对照（SEQS[5] non_looping=false）
    let mut meta_loop = meta.clone();
    meta_loop[5].non_looping = false;
    let mut ql = SequenceQueue::new();
    ql.submit(&[6, 2], FLAG_REPLACE, &meta_loop, &mut rng);
    assert_eq!(ql.resolve_active(&meta_loop, &mut rng), Some(5));
    assert_eq!(
        ql.on_sequence_ended(&meta_loop),
        QueueEndOutcome::LoopReselect
    );
    assert_eq!(ql.depth(), 1);
    assert_eq!(ql.active_seq(), None);
    assert_eq!(ql.records()[0].flags & RECORD_FLAG_COMPLETED_HOLD, 0);
    // flag=1 入队被弹（depth 仍 1）
    ql.submit(&[6, 1], FLAG_ENQUEUE, &meta_loop, &mut rng);
    assert_eq!(ql.depth(), 1);
    assert_eq!(ql.records()[0].candidates, [5]);
    // flag=3 (FLAG_ENQUEUE | FLAG_FORCE_LOOP_ENQUEUE) 放行入队（depth=2）
    ql.submit(
        &[6, 1],
        FLAG_ENQUEUE | FLAG_FORCE_LOOP_ENQUEUE,
        &meta_loop,
        &mut rng,
    );
    assert_eq!(ql.depth(), 2);
    assert_eq!(ql.records()[1].candidates, [6]);
    // exact=4 零匹配不改队列、返 NoMatch
    assert_eq!(
        ql.submit(&[24, 2, 4], FLAG_REPLACE | FLAG_EXACT, &meta_loop, &mut rng),
        SubmitOutcome::NoMatch
    );
    assert_eq!(ql.depth(), 2);
}

/// E4–E7：全非联机 8 屏 33 条唯一请求两角层单命中＋8 屏状态机（含 Campaign 显隐、离开屏 2 层 2 `{6,1}`→`tag=0x19`→`SetScreen` 与切屏清门支）。
#[test]
fn e4_e7_all_8_non_online_screens_and_continuation_gate() {
    let (Some(left), Some(right)) = (
        load_model("War3x.mpq", LEFT),
        load_model("War3Patch.mpq", RIGHT),
    ) else {
        return;
    };
    let tl_meta = MediaSeqMeta::from_model(&left);
    let tr_meta = MediaSeqMeta::from_model(&right);
    let tl_ids: Vec<Option<Vec<u32>>> = tl_meta.iter().map(|m| m.ids.clone()).collect();
    let tr_ids: Vec<Option<Vec<u32>>> = tr_meta.iter().map(|m| m.ids.clone()).collect();

    // E6：全部 33 条唯一请求在两角层模型上单命中且同号同长
    let reqs_33: [(&str, &[u32], usize, &str, f32); 33] = [
        ("Load", &[2], 3, "Stand", 0.166),
        ("Camp_enter_death", &[1], 0, "Death", 0.667),
        ("Camp_enter_standalt", &[2, 4], 1, "Stand Alternate", 0.334),
        ("Camp_leave_birth", &[0], 2, "Birth", 0.667),
        ("MM_birth", &[6, 0], 4, "MainMenu Birth", 1.000),
        ("MM_stand", &[6, 2], 5, "MainMenu Stand", 1.000),
        ("MM_death", &[6, 1], 6, "MainMenu Death", 0.667),
        ("Realm_birth", &[24, 0], 7, "RealmSelection Birth", 1.000),
        ("Realm_stand", &[24, 2], 8, "RealmSelection Stand", 1.000),
        (
            "Realm_stand_alt(3-id回退)",
            &[24, 2, 4],
            8,
            "RealmSelection Stand",
            1.000,
        ),
        ("Realm_death", &[24, 1], 9, "RealmSelection Death", 0.667),
        ("Opt_birth", &[23, 0], 56, "Options Birth", 1.000),
        ("Opt_stand", &[23, 2], 57, "Options Stand", 1.000),
        ("Opt_death", &[23, 1], 58, "Options Death", 0.666),
        ("Opt_morph", &[23, 3], 59, "Options Morph", 1.000),
        (
            "Opt_stand_alt",
            &[23, 2, 4],
            60,
            "Options Stand Alternate",
            1.000,
        ),
        (
            "Opt_morph_alt",
            &[23, 3, 4],
            61,
            "Options Morph Alternate",
            0.667,
        ),
        ("SP_birth", &[7, 0], 10, "SinglePlayer Birth", 1.000),
        ("SP_stand", &[7, 2], 11, "SinglePlayer Stand", 1.000),
        ("SP_death", &[7, 1], 12, "SinglePlayer Death", 0.666),
        (
            "SP_birth_alt",
            &[7, 0, 4],
            13,
            "SinglePlayer Birth Alternate",
            1.000,
        ),
        (
            "SP_death_alt",
            &[7, 1, 4],
            14,
            "SinglePlayer Death Alternate",
            0.666,
        ),
        ("MCP_birth", &[25, 0], 15, "MainCancelPanel Birth", 1.000),
        ("MCP_stand", &[25, 2], 16, "MainCancelPanel Stand", 1.000),
        ("MCP_death", &[25, 1], 17, "MainCancelPanel Death", 0.667),
        (
            "Skirmish_birth",
            &[8, 0],
            18,
            "SinglePlayerSkirmish Birth",
            1.000,
        ),
        (
            "Skirmish_stand",
            &[8, 2],
            19,
            "SinglePlayerSkirmish Stand",
            1.000,
        ),
        (
            "Skirmish_death",
            &[8, 1],
            20,
            "SinglePlayerSkirmish Death",
            0.667,
        ),
        (
            "Skirmish_morph",
            &[8, 3],
            21,
            "SinglePlayerSkirmish Morph",
            1.000,
        ),
        (
            "Skirmish_morph_alt",
            &[8, 3, 4],
            22,
            "SinglePlayerSkirmish Morph Alternate",
            0.667,
        ),
        (
            "LS/VR/CC_birth",
            &[15, 0],
            43,
            "BattlenetCustomCreate Birth",
            1.000,
        ),
        (
            "LS/VR/CC_stand",
            &[15, 2],
            44,
            "BattlenetCustomCreate Stand",
            1.000,
        ),
        (
            "LS/VR/CC_death",
            &[15, 1],
            45,
            "BattlenetCustomCreate Death",
            0.666,
        ),
    ];
    for (label, ids, want_seq, want_name, want_dur) in reqs_33 {
        assert_eq!(
            match_candidates(&tl_ids, ids, false),
            [want_seq],
            "TL {label}"
        );
        assert_eq!(
            match_candidates(&tr_ids, ids, false),
            [want_seq],
            "TR {label}"
        );
        assert_eq!(left.sequences[want_seq].name, want_name);
        assert_eq!(right.sequences[want_seq].name, want_name);
        assert!(
            (tr_meta[want_seq].duration_sec - want_dur).abs() < 0.002,
            "{label} dur"
        );
    }

    // E3 层号常量校准：0=Background / 1=TopLeft / 2=TopRight / 4=TL+TR(序列) or 0..2(显隐)
    assert_eq!(LAYER_BACKGROUND, 0);
    assert_eq!(LAYER_TOP_LEFT, 1);
    assert_eq!(LAYER_TOP_RIGHT, 2);
    assert_eq!(LAYER_CORNERS, 4);

    // 构造 GlueMgr（最小 8 屏对象支持，验证接续门与切屏防过期清门）
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    let empty_def = war3::fdf::cframe::DefNode {
        fdf_kind: Some("FRAME".into()),
        tree_id: None,
        name: None,
        children: Vec::new(),
    };
    for s in [2u8, 3, 4, 5, 6, 7, 13, 14] {
        mgr.build_screen(s, Some(&empty_def)).expect("build screen");
    }

    let mut orch = CornerSeqOrchestrator::new(tl_meta, tr_meta);
    // 装载态：两角层 Stand[3]
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(3));
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(3));
    assert_eq!(orch.layer_visible(), [true, true, true]);

    // 1. 屏 2 MainMenu 入场 → RealmSel 开/关 → 离屏（E7：层 2 {6,1} cont=this tag=0x19 → SetScreen）
    mgr.set_screen(2, 0).expect("enter MM");
    let mm_obj = mgr.current_screen_obj.expect("MM obj");
    orch.enter_screen(&mut mgr, 2);
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(4));
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(4));
    assert_eq!(mgr.seq_continuation.cont_obj, Some(mm_obj));
    assert_eq!(mgr.seq_continuation.screen_id, 2);
    assert_eq!(mgr.seq_continuation.tag, 0x18);
    // 并列时长（1.000s == 1.000s）接续回调挂在先遍历的 TopLeft（事实⑯）
    assert_eq!(orch.continuation_layer(), Some(LAYER_TOP_LEFT));

    // MainMenu RealmSelection 子面板开/关（全走层 1 TopLeft；开 [24,2,4] 回退命中 [8]）
    let dur_rs_open = orch.set_main_menu_realm_select(true);
    assert!((dur_rs_open - 1.0).abs() < 0.002);
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(7));
    assert_eq!(orch.queue(LAYER_TOP_LEFT).records()[1].candidates, [8]);
    let dur_rs_close = orch.set_main_menu_realm_select(false);
    assert!((dur_rs_close - 0.667).abs() < 0.002);
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(9));

    // E7 端到端：MainMenu 离屏（按钮写 +0x250=4 → case 0x17 → 层 2 TopRight {6,1} cont=this tag=0x19）
    mgr.request_delayed_main_menu(4).expect("write +0x250=4");
    orch.leave_main_menu(&mut mgr, false);
    assert_eq!(
        orch.current_seq(LAYER_TOP_RIGHT),
        Some(6),
        "TopRight 命中 seq=6 MainMenu Death"
    );
    assert_eq!(
        orch.continuation_layer(),
        Some(LAYER_TOP_RIGHT),
        "回调挂 TopRight"
    );
    assert_eq!(mgr.seq_continuation.cont_obj, Some(mm_obj));
    assert_eq!(mgr.seq_continuation.screen_id, 2);
    assert_eq!(mgr.seq_continuation.tag, 0x19);
    // TopRight 播完 → 接续门通过 → 投递 case 0x19 → consume_delayed_main_menu → SetScreen(4)
    let fired = orch.on_layer_ended(&mut mgr, LAYER_TOP_RIGHT);
    assert_eq!(
        fired,
        Some((2, 0x19)),
        "E7 接续门通过投递 (screen=2, tag=0x19)"
    );
    assert_eq!(mgr.seq_continuation.cont_obj, None, "触发支清 +0x19c");
    assert_eq!(mgr.seq_continuation.tag, 0, "触发支清 +0x1a4");
    mgr.consume_delayed_main_menu()
        .expect("case 0x19 -> SetScreen(4)");
    assert_eq!(mgr.current, Some(4));

    // 防过期清门支：登记接续后先 SetScreen 切走再回到同屏号，原回调门判否不触发
    mgr.set_screen(2, 0).expect("re-enter MM");
    orch.enter_screen(&mut mgr, 2);
    assert!(mgr.seq_continuation.cont_obj.is_some());
    mgr.set_screen(3, 0)
        .expect("SetScreen(3) clears continuation");
    assert_eq!(mgr.seq_continuation.cont_obj, None);
    assert_eq!(mgr.seq_continuation.screen_id, 0x11);
    assert_eq!(
        orch.on_layer_ended(&mut mgr, LAYER_TOP_LEFT),
        None,
        "切屏后过期回调不触发"
    );

    // 2. 屏 3 Options：入场 + Tab 开关 + 退场（tab==3 vs tab!=3）
    orch.enter_screen(&mut mgr, 3);
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(56));
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(56));
    assert_eq!(mgr.seq_continuation.tag, 0x15);
    orch.set_options_tab_open(true);
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(59));
    assert_eq!(orch.queue(LAYER_TOP_LEFT).records()[1].candidates, [60]);
    orch.set_options_tab_open(false);
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(61));
    orch.leave_options(&mut mgr, Some(1));
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(61));
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(58));
    assert_eq!(orch.continuation_layer(), Some(LAYER_TOP_RIGHT));
    assert_eq!(mgr.seq_continuation.tag, 0x16);
    orch.leave_options(&mut mgr, Some(3));
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(58));
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(58));

    // 3. 屏 4 SinglePlayer：无档/有档入场 + 左档板 + 右形态 + 退场三支
    mgr.set_screen(4, 0).unwrap();
    orch.enter_single_player(&mut mgr, false);
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(7));
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(15));
    orch.enter_single_player(&mut mgr, true);
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(10));
    orch.set_sp_profile_panel(false);
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(9));
    orch.set_sp_right_panel(0x0e);
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(13));
    orch.leave_single_player_case(0x15);
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(17));
    orch.leave_single_player_case(0x16);
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(12));
    orch.leave_single_player_case(0x14);
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(14));

    // 4. 屏 5 Skirmish：入场 + 子面板 + 退场
    mgr.set_screen(5, 0).unwrap();
    orch.enter_screen(&mut mgr, 5);
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(18));
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(18));
    assert_eq!(mgr.seq_continuation.tag, 2);
    orch.set_skirmish_subpanel(true);
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(21));
    orch.set_skirmish_subpanel(false);
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(22));
    orch.leave_screen(&mut mgr, 5);
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(20));
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(20));
    assert_eq!(mgr.seq_continuation.tag, 3);

    // 5. 屏 7 Campaign：入场收角层 {1}→{2,4} + 进战役隐层 0 + Back 显层 4(全三层)＋{0} 升角层
    mgr.set_screen(7, 0).unwrap();
    orch.enter_screen(&mut mgr, 7);
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(0));
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(0));
    assert_eq!(orch.queue(LAYER_TOP_LEFT).records()[1].candidates, [1]);
    orch.campaign_enter_mission();
    assert_eq!(
        orch.layer_visible(),
        [false, true, true],
        "进战役隐层 0 Background"
    );
    orch.campaign_leave_back();
    assert_eq!(
        orch.layer_visible(),
        [true, true, true],
        "Back 显层 4=全三层 0..2"
    );
    assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(2));
    assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(2));

    // 6. 屏 6 CustomCampaign / 屏 13 ViewReplay / 屏 14 LoadSaved（复用 battlenetcustomcreate 15）
    for (scr, enter_tag, leave_tag) in [(6u8, 8u32, 9u32), (13, 9, 0xa), (14, 8, 9)] {
        mgr.set_screen(scr, 0).unwrap();
        orch.enter_screen(&mut mgr, scr);
        assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(43));
        assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(43));
        assert_eq!(mgr.seq_continuation.tag, enter_tag);
        orch.leave_screen(&mut mgr, scr);
        assert_eq!(orch.current_seq(LAYER_TOP_LEFT), Some(45));
        assert_eq!(orch.current_seq(LAYER_TOP_RIGHT), Some(45));
        assert_eq!(mgr.seq_continuation.tag, leave_tag);
    }

    // 校验显隐命令层 4=全三层语义
    orch.apply_show(LayerCommand::ShowLayer {
        layer: LAYER_CORNERS,
        visible: false,
    });
    assert_eq!(orch.layer_visible(), [false, false, false]);
    orch.apply_show(LayerCommand::ShowLayer {
        layer: LAYER_CORNERS,
        visible: true,
    });
    assert_eq!(orch.layer_visible(), [true, true, true]);
}

/// F1–F4：屏 7 CampaignMenu `CampaignDifficultyBackdrop` 经 `DecorateFileNames` 走 `war3skins.txt`
/// 命中 `editbox-background.blp` / `editbox-border.blp`，全部纹理在 MPQ 链可解码、零 miss。
#[test]
fn f1_f4_campaign_menu_decorate_file_names_zero_miss() {
    let root_dir = std::path::Path::new(INSTALL);
    let game_path = root_dir.join("Game.dll");
    if !game_path.is_file() {
        println!(
            "SKIP f1_f4_campaign_menu_decorate_file_names_zero_miss: corpus missing ({INSTALL})"
        );
        return;
    }
    let game_bytes = std::fs::read(&game_path).expect("Game.dll");
    let pe = PeImage::parse(&game_bytes).expect("PE");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");

    let mut chain = ArchiveChain::new();
    let _opened = war3::loader::installroot::open_install_root_default(
        &format!("{}\\", root_dir.display()),
        &mut chain,
    )
    .expect("open_install_root_default");

    let read_chain = |chain: &mut ArchiveChain, name: &str| -> Option<Vec<u8>> {
        let opened = chain.open_file(name.as_bytes(), 0, root_dir).ok()?;
        let fid = match opened {
            war3::mpq::chain::OpenedFile::ArchiveHit {
                filerec: Some(fid), ..
            } => fid,
            _ => return None,
        };
        let real = chain.files[fid].block.as_ref()?.entry.real_size as usize;
        let mut buf = vec![0u8; real];
        let mut done = 0;
        while done < real {
            let n = chain
                .read_file_rec(fid, done as u64, &mut buf[done..])
                .ok()?;
            if n == 0 {
                return None;
            }
            done += n;
        }
        Some(buf)
    };

    let toc = read_chain(&mut chain, "UI\\FrameDef\\FrameDef.toc").expect("FrameDef.toc");
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .unwrap()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    paths.extend([
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf".into(),
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf".into(),
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf".into(),
    ]);
    let defs = Definitions::load(paths, |p| {
        read_chain(&mut chain, p).ok_or_else(|| std::io::Error::other(format!("miss {p}")))
    })
    .expect("Definitions::load");
    let compiler = defs.compiler().expect("compiler");
    let tree = compiler
        .build("CampaignMenu", &dfa, &faces)
        .expect("CampaignMenu");

    // F1/F4：CampaignDifficultyBackdrop 声明了 DecorateFileNames
    let diff_node = tree
        .named("CampaignDifficultyBackdrop")
        .next()
        .expect("CampaignDifficultyBackdrop 存在");
    assert!(
        has_decorate_file_names(diff_node),
        "CampaignDifficultyBackdrop 必须声明 DecorateFileNames"
    );

    // 装载 War3Patch.mpq war3skins.txt
    let patch_mpq = root_dir.join("War3Patch.mpq");
    let mut patch_arc = Archive::open(&patch_mpq).expect("War3Patch.mpq");
    let crypt = CryptTable::new();
    let skins = patch_arc
        .read_file(&crypt, b"UI\\war3skins.txt")
        .expect("UI\\war3skins.txt");
    let mut flow = AssetFlow::open(&[patch_mpq]).expect("AssetFlow");
    flow.install_skins_content(&skins);

    let mut arena = FrameArena::default();
    let root = arena.frame_new(None, 0, 0, 0, 0, Some("CampaignMenu"));
    arena.register_child_name("CampaignMenu", root);
    let def_node = def_node_from_tree(&tree, tree.root());
    arena.attach_defs(root, &def_node);

    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let skin_fn = |key: &str| flow.resolve_hit(key).ok();
    let list = walk_screen_with_state_and_skin(
        &arena,
        &tree,
        root,
        host,
        1000.0,
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        Some(&skin_fn),
    );

    // 确认两张贴图被皮肤键准确展开，原字面 .blp 不再出现
    assert!(
        list.textures
            .iter()
            .any(|p| p == "UI\\Widgets\\EscMenu\\Human\\editbox-background.blp"),
        "应包含展开后的 editbox-background.blp，实得 {:?}",
        list.textures
    );
    assert!(
        list.textures
            .iter()
            .any(|p| p == "UI\\Widgets\\EscMenu\\Human\\editbox-border.blp"),
        "应包含展开后的 editbox-border.blp，实得 {:?}",
        list.textures
    );
    assert!(
        !list
            .textures
            .iter()
            .any(|p| p == "EscMenuEditBoxBackground.blp" || p == "EscMenuEditBoxBorder.blp"),
        "字面皮肤键不得直接补 .blp 进列表"
    );

    // 全部纹理在四档 MPQ 链内均可读且 BLP 解码成功（零 TEXTURE-LOADING-MISS）
    for tex in &list.textures {
        let raw = read_chain(&mut chain, tex).unwrap_or_else(|| panic!("纹理缺失: {tex}"));
        let surf = war3::assetflow::decode_blp_bytes(&raw, 0)
            .unwrap_or_else(|e| panic!("BLP 解码失败 {tex}: {e:?}"));
        assert!(surf.width > 0 && surf.height > 0);
    }

    // F3 负对照：未知皮肤键在 DecorateFileNames 节点上展开为空串（不补 .blp、不发 miss）
    let miss_fn = |_key: &str| -> Option<String> { None };
    let list_miss = walk_screen_with_state_and_skin(
        &arena,
        &tree,
        root,
        host,
        1000.0,
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        Some(&miss_fn),
    );
    assert!(
        !list_miss
            .textures
            .iter()
            .any(|p| p == "EscMenuEditBoxBackground.blp" || p == "EscMenuEditBoxBorder.blp"),
        "DecorateFileNames 皮肤键未命中应按 FUN_6f2b7040 清零首字节跳过，不落字面 .blp"
    );
}
