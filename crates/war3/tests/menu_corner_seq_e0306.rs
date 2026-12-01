//! E-0306 增补节消费刀验收（2026-12-01 菜单写码窗 M9；先红后绿）。
//!
//! 契约＝`docs/evidence/e0306.md` 增补节「消费契约（定稿）」1–7＋事实②③⑧⑩⑭⑮；
//! 摘要读数＝`evidence/summaries/e0306b-wordtable-emu.txt` D4/D5/F1–F5；
//! z 向＝`docs/evidence/e0304.md` 增补六 事实㊳＋`e0233.md` 深度执行读数。
//! 语料门：`testdata/WarcraftIIIFrozenThrone` 缺失＝skip-with-reason。

mod common;

use war3::glue::seqreq::{
    match_candidates, sequence_id_set, MediaSeqMeta, QueueEndOutcome, SequenceQueue, SpriteRng,
    GLUE_WORD_TABLE, RECORD_FLAG_COMPLETED_HOLD,
};
use war3::menuflow::cornerseq::{sequence_id_sets, CornerLayerSeq, FrameAction, MM_SCREEN};
use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::{ndc_z_unit_range, ortho_e0233, ModelMesh};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const RIGHT: &str = "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx";
const LEFT: &str = "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx";

fn load(archive: &str, path: &str) -> Option<MdlxModel> {
    let p = std::path::Path::new(INSTALL).join(archive);
    let Ok(mut arc) = Archive::open(&p) else {
        println!("SKIP menu_corner_seq_e0306: corpus missing ({INSTALL})");
        return None;
    };
    let crypt = CryptTable::new();
    let bytes = arc.read_file(&crypt, path.as_bytes()).expect("read");
    Some(war3::model::parse(&bytes).expect("parse"))
}

/// T1 词表＝事实③ 26 词恰按登记序与 id。
#[test]
fn glue_word_table_is_e0306_fact3() {
    assert_eq!(GLUE_WORD_TABLE.len(), 26);
    let expect: [(&str, u32); 26] = [
        ("birth", 0),
        ("death", 1),
        ("stand", 2),
        ("morph", 3),
        ("alternate", 4),
        ("found", 5),
        ("mainmenu", 6),
        ("singleplayer", 7),
        ("singleplayerskirmish", 8),
        ("campaign", 9),
        ("multiplayer", 0xa),
        ("multiplayerpregamechat", 0xb),
        ("viewreplay", 0xc),
        ("battlenetchatroom", 0xd),
        ("battlenetcustom", 0xe),
        ("battlenetcustomcreate", 0xf),
        ("battlenetwelcome", 0x10),
        ("battlenetamm", 0x11),
        ("battlenetadvancedoptions", 0x12),
        ("battlenetchannel", 0x13),
        ("battlenetprofile", 0x14),
        ("battlenetteamchat", 0x15),
        ("battlenetuserlist", 0x16),
        ("options", 0x17),
        ("realmselection", 0x18),
        ("maincancelpanel", 0x19),
    ];
    for (i, (word, id)) in expect.iter().enumerate() {
        assert_eq!(GLUE_WORD_TABLE[i], (*word, *id), "词表第 {i} 项");
    }
}

/// T2 分词查找＝摘要 D4 表＋大小写不敏感（D5）＋事实⑲ B1 勘正 F1（无符号 32 位升序排序，首遇词表外词止环保留前缀）。
#[test]
fn sequence_id_set_matches_d4_table() {
    // 依据事实⑲ B1 勘正 F1（FUN_6f1a1f70 无符号升序排序）：原 M9 旧锚 [6,0]/[6,2]/[6,1] 改定为 [0,6]/[2,6]/[1,6]。
    let cases = [
        ("MainMenu Birth", &[0u32, 6u32][..]),
        ("MainMenu Stand", &[2, 6][..]),
        ("MainMenu Death", &[1, 6][..]),
        ("Stand Alternate", &[2, 4][..]),
        ("Death", &[1][..]),
        ("Birth", &[0][..]),
        ("Stand", &[2][..]),
        ("Options RealmSelection", &[23, 24][..]),
        ("Morph", &[3][..]),
        ("Found", &[5][..]),
    ];
    for (name, ids) in cases {
        assert_eq!(
            sequence_id_set(name).as_deref(),
            Some(ids),
            "D4+F1: {name:?}"
        );
    }
    // 大小写两形同值（D5：Storm#590/#509 大小写不敏感）。
    assert_eq!(
        sequence_id_set("MAINMENU BIRTH"),
        sequence_id_set("mainmenu birth")
    );
    assert_eq!(
        sequence_id_set("MAINMENU BIRTH").as_deref(),
        Some(&[0u32, 6u32][..])
    );
    // 首词即为词表外词 ⇒ 前缀空返 None；中间遇词表外词保留已解前缀（事实⑲ B1）。
    assert_eq!(sequence_id_set("MultiplayerSubmenu Birth"), None);
    assert_eq!(sequence_id_set(""), None);
}

/// T3 请求匹配（依据事实⑲⑳勘定：有序优先位图 `(mask,-extra)` 最大化＋主词必中＋同非高位词表过滤；移除 `SeqMatch::Ambiguous`）。
#[test]
fn request_matching_subset_rule() {
    let Some(model) = load("War3Patch.mpq", RIGHT) else {
        return;
    };
    let id_sets = sequence_id_sets(&model);
    assert_eq!(id_sets.len(), 62);
    // 依据事实⑲ B1 勘正 F1：媒体记录 ids 为无符号升序排序（原 M9 旧锚 [6,0]/[6,2] 更新为 [0,6]/[2,6]）。
    assert_eq!(id_sets[0].as_deref(), Some(&[1u32][..]), "Death");
    assert_eq!(
        id_sets[4].as_deref(),
        Some(&[0u32, 6u32][..]),
        "MainMenu Birth"
    );
    assert_eq!(
        id_sets[5].as_deref(),
        Some(&[2u32, 6u32][..]),
        "MainMenu Stand"
    );
    // 事实⑲ B2/E6 真字节读数：六请求全部单命中（含 {2,4}→[1]）。
    assert_eq!(match_candidates(&id_sets, &[6, 0], false), [4]);
    assert_eq!(match_candidates(&id_sets, &[6, 2], false), [5]);
    assert_eq!(match_candidates(&id_sets, &[2], false), [3]);
    assert_eq!(match_candidates(&id_sets, &[2, 4], false), [1]);
    assert_eq!(match_candidates(&id_sets, &[1], false), [0]);
    assert_eq!(match_candidates(&id_sets, &[0], false), [2]);
    // 依据事实⑲（请求序优先位图）：旧 M9 锚 `{24,0,2} => Ambiguous([7,8])` 已被推翻——
    // 请求序 [24, 0, 2] 中 0 的位权 (1<<1) 高于 2 (1<<0)，故单命中 [7] RealmSelection Birth（mask=0b110 > 0b101）。
    assert_eq!(match_candidates(&id_sets, &[24, 0, 2], false), [7]);
    // 依据事实⑲（超集/前缀回退）：旧 M9 锚 `[0x19] => NoMatch` 已被推翻——
    // 请求 [0x19] 对 [15,16,17] 均命中主词 0x19(mask=1, extra=1)，经 FUN_6f1818b0 以首项 [15](0,25) 剔除异词 [16]/[17]，单命中 [15]。
    assert_eq!(match_candidates(&id_sets, &[0x19], false), [15]);
    // 精确门 (exact=true) 下单独 [0x19] 无零 extra 精确项 ⇒ 零匹配；主词必中门下未知词 999 ⇒ 零匹配。
    assert!(match_candidates(&id_sets, &[0x19], true).is_empty());
    assert!(match_candidates(&id_sets, &[999], false).is_empty());
}

/// T4 队列语义（F2 旗 0 替换／旗 1 入队；事实㉑ D2 非循环 `0x1000000` 滞留标；记录 +4＝请求首 id）。
#[test]
fn queue_replace_enqueue_and_pop() {
    let Some(model) = load("War3Patch.mpq", RIGHT) else {
        return;
    };
    let meta = MediaSeqMeta::from_model(&model);
    let mut rng = SpriteRng::default();
    let mut q = SequenceQueue::new();
    // 旗 1 首发（对照 F2 读数形：入队直接成立）。
    q.submit(&[6, 2], 1, &meta, &mut rng);
    assert_eq!(q.depth(), 1);
    assert_eq!(q.resolve_active(&meta, &mut rng), Some(5));
    assert_eq!(q.records()[0].first_id, 6, "环记录 +4＝请求首 id");
    assert_eq!(q.records()[0].candidates, [5], "命中列表＝媒体序列号");
    // 旗 0 替换：栈深→1、队头=MainMenu Birth（F2 进场）。
    q.submit(&[6, 0], 0, &meta, &mut rng);
    assert_eq!(q.depth(), 1);
    assert_eq!(q.resolve_active(&meta, &mut rng), Some(4));
    // 旗 1 入队：栈深 2、队＝[Birth, Stand]（F2）。
    q.submit(&[6, 2], 1, &meta, &mut rng);
    assert_eq!(q.depth(), 2);
    assert_eq!(q.head(), Some(4));
    assert_eq!(q.records()[1].candidates, [5]);
    // 队头播完：推进到 Stand（F5/D2 队尾推进体）。
    assert_eq!(q.on_sequence_ended(&meta), QueueEndOutcome::Advanced);
    assert_eq!(q.resolve_active(&meta, &mut rng), Some(5));
    assert_eq!(q.depth(), 1);
    // 钳尾保持（事实㉑ D2）：非循环 depth<=1 播完不弹空，置 0x1000000 滞留标保持当前序列。
    assert_eq!(q.on_sequence_ended(&meta), QueueEndOutcome::CompletedHold);
    assert_eq!(q.head(), Some(5));
    assert_ne!(q.records()[0].flags & RECORD_FLAG_COMPLETED_HOLD, 0);
    // 零匹配：队列不变（E-0304 事实㊴：返回 0.0、不改序列）。
    q.submit(&[999], 0, &meta, &mut rng);
    assert_eq!(q.depth(), 1);
    assert_eq!(q.head(), Some(5));
}

/// T5＋T8 角层序列运行态（C5 装载请求→C4 屏 2 进场两连发→C3 播完推进；屏沿重进再发）。
#[test]
fn corner_layer_seq_load_entry_and_continuation() {
    let Some(model) = load("War3Patch.mpq", RIGHT) else {
        return;
    };
    // 语料锚：MainMenu Birth＝SEQS[4] [2500,3500]、MainMenu Stand＝SEQS[5]
    // [3667,4667]、裸 Stand＝SEQS[3] [2167,2333]，全非循环（事实⑭⑮）。
    assert_eq!(model.sequences[3].interval, (2167, 2333));
    assert_eq!(model.sequences[4].interval, (2500, 3500));
    assert_eq!(model.sequences[5].interval, (3667, 4667));
    for i in [3usize, 4, 5] {
        assert_eq!(model.sequences[i].non_looping, 1, "SEQS[{i}] nonLooping");
    }
    let mut cs = CornerLayerSeq::new("TopRight", sequence_id_sets(&model));
    // C5 装载请求 {2} 旗 0 ⇒ 命中裸 Stand（媒体序号 3）。
    assert_eq!(cs.current, Some(3));
    // 未进屏 2：保持装载态。
    assert_eq!(cs.frame_step(None, false), FrameAction::Keep);
    assert_eq!(cs.frame_step(Some(3), true), FrameAction::Keep);
    assert_eq!(cs.current, Some(3));
    // C4 首次进入屏 2：进场两连发 ⇒ 队头 MainMenu Birth（Switch(4)）。
    assert_eq!(
        cs.frame_step(Some(MM_SCREEN), false),
        FrameAction::Switch(4)
    );
    // 同屏驻留不再重发。
    assert_eq!(cs.frame_step(Some(MM_SCREEN), false), FrameAction::Keep);
    // 离屏不重发；其余屏不发屏词请求（范围＝只接屏 2）。
    assert_eq!(cs.frame_step(Some(3), false), FrameAction::Keep);
    // 再回屏 2：重发（CMainMenu 槽 30 每次进入都发——替换 Birth→入队 Stand）。
    assert_eq!(
        cs.frame_step(Some(MM_SCREEN), false),
        FrameAction::Switch(4)
    );
    // Birth 播完（非循环命界）⇒ 推进 MainMenu Stand（事实⑮ 接续）。
    assert_eq!(cs.frame_step(Some(MM_SCREEN), true), FrameAction::Switch(5));
    // Stand 播完 ⇒ 钳尾保持。
    assert_eq!(cs.frame_step(Some(MM_SCREEN), true), FrameAction::Keep);
    assert_eq!(cs.current, Some(5));
}

/// T6 GEOA 可见集随活动序列切换（契约 6＋验收 (a) 的语料级机械核；产品
/// `GeosetAlphaTable`＝绘制门单一源；区间内采样＝E-0302 事实⑦ 现行核）。
#[test]
fn geoa_visible_set_follows_active_sequence() {
    let Some(right) = load("War3Patch.mpq", RIGHT) else {
        return;
    };
    let Some(left) = load("War3x.mpq", LEFT) else {
        return;
    };
    let rmesh = ModelMesh::build_menu(&right);
    let lmesh = ModelMesh::build_menu(&left);
    assert_eq!(rmesh.geoset_alpha.len(), 57);
    assert_eq!(lmesh.geoset_alpha.len(), 79);
    let vis = |t: &war3::render::GeosetAlphaTable, seq: usize, frame: i64| -> Vec<usize> {
        (0..t.len())
            .filter(|&p| t.visible(p, seq, frame, &[]))
            .collect()
    };
    // 验收 (a)：MainMenu Birth/Stand（帧内中点与钳尾）⇒ TopRight 17 件、
    // 含 G[02]–G[06]/G[08]（事实②）；TopLeft 7 件。
    let expect17 = [
        0usize, 1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13, 20, 21, 22, 23,
    ];
    for seq in [4usize, 5] {
        for frame in [0i64, 500, 1000] {
            assert_eq!(
                vis(&rmesh.geoset_alpha, seq, frame),
                expect17,
                "TopRight SEQS[{seq}] frame={frame}"
            );
            assert_eq!(
                vis(&lmesh.geoset_alpha, seq, frame),
                [0usize, 1, 2, 3, 4, 5, 6],
                "TopLeft SEQS[{seq}] frame={frame}"
            );
        }
    }
    // 裸 Stand（装载态）＝Death 同集（事实②）：TopRight 11 件、无面板件。
    let expect11 = [0usize, 1, 9, 10, 11, 12, 13, 20, 21, 22, 23];
    assert_eq!(vis(&rmesh.geoset_alpha, 3, 83), expect11);
    assert_eq!(vis(&lmesh.geoset_alpha, 3, 83), [0usize, 1, 2, 3, 4, 5, 6]);
}

/// T7 角层正交矩阵（契约 5＋E-0304 事实㊳ z 行＋e0233 深度执行读数）。
#[test]
fn corner_ortho_matches_contract5_and_fact33() {
    let m = ndc_z_unit_range(&ortho_e0233(0.0, 0.8, 0.0, 0.6, 500.0, -500.0));
    let clip = |m: &[f32; 16], p: [f32; 3]| -> [f32; 4] {
        let mut out = [0.0f32; 4];
        for i in 0..4 {
            out[i] = m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i];
        }
        out
    };
    // 验收 (b)：右缘条 G[01] 模型 x∈[0.785,0.800] ⇒ 屏宽 98.125–100%。
    for (x, pct) in [(0.785f32, 0.98125f32), (0.800, 1.0)] {
        let c = clip(&m, [x, 0.3, 498.0]);
        assert!(((c[0] / c[3] + 1.0) / 2.0 - pct).abs() < 1e-5, "x={x}");
    }
    // y 域：模型 y=0→NDC −1（屏底）、y=0.6→+1（屏顶）。
    let bot = clip(&m, [0.4, 0.0, 498.0]);
    let top = clip(&m, [0.4, 0.6, 498.0]);
    assert!((bot[1] / bot[3] - (-1.0)).abs() < 1e-6);
    assert!((top[1] / top[3] - 1.0).abs() < 1e-6);
    // z 行＝引擎帧站（事实㊳：NDC z=−z/500）；`ndc_z_unit_range` 已把可见区
    // 映满 wgpu 深度域 [0,1]，故深度读数＝clip z/w 直读（＝(NDC z+1)/2；
    // e0233 增补节执行读数：z=497.9/498.0/498.6 ⇒ 0.00210/0.00200/0.00140）。
    for (z, depth) in [(497.9f32, 0.0021f32), (498.0, 0.0020), (498.6, 0.0014)] {
        let c = clip(&m, [0.4, 0.3, z]);
        assert!(
            (c[2] / c[3] - depth).abs() < 1e-5,
            "z={z} depth={}",
            c[2] / c[3]
        );
    }
    // 模型 z 越大越近（深度越小）——事实㊳ z 向结论。
    let near = clip(&m, [0.4, 0.3, 498.6]);
    let far = clip(&m, [0.4, 0.3, 497.896]);
    assert!(near[2] / near[3] < far[2] / far[3]);
}
