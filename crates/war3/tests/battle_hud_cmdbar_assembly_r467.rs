//! 命令卡装配骨架＋装配驱动链核验（可写刀①消费——E-0333 增补 CMD-BAR-EV2–7
//! 〔R423–R428 五环全钉〕；DOTA-CMDBAR-W R467，2026-12-17）。
//!
//! 证据契约（在库，零新取证——纯消费）：`docs/evidence/e0333.md` 增补
//! CMD-BAR-EV2–EV7 五节（探针 probe_e0333_cmdbar_ev{2..7}.py→摘要
//! e0333-cmdbar-ev{2..7}.txt 双跑同哈希）——装配驱动链五环（EV7 终段闭合
//! ＝R411 未决⑤）：ctor 12 键→总控分相位→P4 agent→sink 有序表→脏计数
//! →轮询消费。产品承载＝`game_hud/cmdbar_assembly.rs`（装配骨架 journal
//! ＋sink 表模型＋脏计数三原语＋轮询消费）；**纯核消费接线**＝重算臂消费
//! `cmdbar_bind`（R337/R340 绑定判据）/`cmdbar_icon`（图标装载链）——
//! R348 时代「纯核在 game_hud 零消费方」面就此翻面。
//!
//! 显式输入边界（沿留不猜）：总控相位内业逐段沿留（P1–P3/P5–P7 锚
//! journal）；四帧侧消费体体级沿留＝按钮内容写边显式输入；sink 条目 24B
//! 字段语义与比较器全形（串族键）沿留＝键序闭包显式输入。
//!
//! `--nocapture` 输出 `CMDBAR` 行。

mod common;

use war3::game_hud::cmdbar_assembly as ca;
use war3::game_hud::cmdbar_bind::{BindOutcome, BindRec};
use war3::game_hud::cmdbar_icon::{IconLoadInputs, SlotBind};

/// 摘要 sha 锚读 **HEAD blob 权威面**（盘面可能停留 skip-worktree 陈旧
/// 基＝BLOBFILE 提交不回写；先例 R461 探针「e0213 走 HEAD blob 权威面读」）。
fn sha256_hex(rel: &str) -> String {
    let repo = env!("CARGO_MANIFEST_DIR");
    let out = std::process::Command::new("git")
        .args(["show", &format!("HEAD:{rel}")])
        .current_dir(repo)
        .output()
        .expect("git show HEAD（隔离树须有基线提交）");
    assert!(
        out.status.success(),
        "git show HEAD:{rel} 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let digest = crate::common::sha256(&out.stdout);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// S0 摘要锚：EV5/EV6/EV7 三摘要双跑同哈希值（e0333.md 增补节登记值）。
#[test]
fn cmdbar_assembly_summary_anchors() {
    let pairs = [
        (
            "evidence/summaries/e0333-cmdbar-ev5.txt",
            "3cd316c6efe7be32edc7ec29be025d67cac5ca231315bd6e384e66cf7d9ae437",
        ),
        (
            "evidence/summaries/e0333-cmdbar-ev6.txt",
            "5ed9ae16cd7f7e3f515e4fb0a4b68a45c1b302b32edd7396e17ce213ed0fe7fe",
        ),
        (
            "evidence/summaries/e0333-cmdbar-ev7.txt",
            "edc0c5e4d809b2e704393042071fb3be3dc7cb1b9e7a32490f21b3296cce1cb6",
        ),
    ];
    for (path, want) in pairs {
        let got = sha256_hex(path);
        assert_eq!(got, want, "摘要 sha 锚 {path}");
        eprintln!("CMDBAR S0 {path} sha ok");
    }
}

/// S1 EV3 ctor 装配：12 键 3 行×4 列 journal（分配序/站址/循环形状钉值）。
#[test]
fn cmdbar_assembly_ctor_twelve_keys() {
    assert_eq!((ca::BAR_ROWS, ca::BAR_COLS, ca::BAR_SLOTS), (3, 4, 12));
    assert_eq!(ca::CMD_BAR_VT, 0x6f99_0030, "vt 基（EV2 复钉）");
    assert_eq!(ca::CTOR_VA, 0x6f37_fc80, "ctor 396B（EV3）");
    assert_eq!(ca::BTN_CTOR_VA, 0x6f37_fe10, "按钮 ctor（EV3）");
    assert_eq!(
        ca::BTN_ALLOC_STATION,
        0x6f37_fd83,
        "分配站（EV3 0x6f120628 调用站）"
    );
    assert_eq!(ca::PARENT_ATTACH_STATION, 0x6f37_fdc5, "挂父站（EV3）");
    let ops = ca::assemble_command_bar(false);
    // 形状：前导 8 行（基构造/vt/双子/网格/三锚）＋12 键×3 站＋尾门。
    assert_eq!(ops.len(), 8 + 12 * 3 + 1, "journal 长度");
    let allocs: Vec<_> = ops
        .iter()
        .filter_map(|o| match o {
            ca::AssembleOp::BtnAlloc { col, row } => Some((*col, *row)),
            _ => None,
        })
        .collect();
    // 外环 esi=列 0..4×内环 edi=行 0..3（EV3 循环界 cmp edi,3/cmp esi,4）。
    assert_eq!(allocs[0], (0, 0));
    assert_eq!(allocs[1], (0, 1));
    assert_eq!(allocs[2], (0, 2));
    assert_eq!(allocs[3], (1, 0), "外环列推进（内环行先耗尽）");
    assert_eq!(allocs[11], (3, 2));
    let attaches: Vec<_> = ops
        .iter()
        .filter_map(|o| match o {
            ca::AssembleOp::ParentAttach { row } => Some(*row),
            _ => None,
        })
        .collect();
    assert_eq!(
        attaches,
        [0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2],
        "挂父第三参=内环 edi 行号（EV3）"
    );
    assert!(
        matches!(
            ops.last(),
            Some(ca::AssembleOp::TailGate { proxy_taken: false })
        ),
        "尾门臂（proxy_taken 显式输入）"
    );
    eprintln!("CMDBAR S1 ctor journal ok ops={}", ops.len());
}

/// S2 EV5 相位骨架＋P4 agent 纪律＋EV4 触发时机。
#[test]
fn cmdbar_assembly_master_phases_and_p4() {
    assert_eq!(ca::MASTER_VA, 0x6f36_55d0, "总控（EV5 5252B/1403 条）");
    assert_eq!(
        (ca::P4_START, ca::P4_END),
        (0x6f36_616a, 0x6f36_6440),
        "P4 段界（EV5）"
    );
    assert_eq!(
        ca::P1_PLAYER_SLOT_STATION,
        0x6f36_5614,
        "P1 玩家槽站（EV5）"
    );
    assert_eq!(
        ca::P1_TERRAIN_SAMPLE_STATION,
        0x6f36_5a97,
        "P1 地形采样站（EV5·CAM-EV3 ⑤ join）"
    );
    let phases = ca::master_control_phases();
    let names: Vec<_> = phases.iter().map(|(p, _)| *p).collect();
    assert_eq!(
        names,
        [
            ca::MasterPhase::P1Head,
            ca::MasterPhase::P2Block,
            ca::MasterPhase::P3Block,
            ca::MasterPhase::P4UnitAbility,
            ca::MasterPhase::P5Panels,
            ca::MasterPhase::P6Arms,
            ca::MasterPhase::P7Tail,
        ],
        "七相位（EV5）"
    );
    let p4 = &phases[3].1;
    // P4 agent 纪律＝获取→sink 写→释放 ×3（EV5 引用计数形）。
    assert_eq!(p4.len(), 9);
    assert!(p4.iter().all(|op| matches!(
        op,
        ca::AgentOp::Acquire { .. } | ca::AgentOp::SinkWrite { .. } | ca::AgentOp::Release
    )));
    assert_eq!(
        ca::P4_SINK_STATIONS,
        [0x6f36_61d1, 0x6f36_6286],
        "sink 写站序"
    );
    assert_eq!(ca::P4_RELEASE_STATION, 0x6f36_6204, "release 站");
    // EV4 触发时机＝拾取/拖选路径按需（对局宿主 E8 callers 恰 10 站）。
    assert_eq!(ca::TRIGGER_CALLEES.len(), 10);
    assert!(ca::TRIGGER_CALLEES.contains(&0x6f36_ec40), "世界拾取");
    assert!(ca::TRIGGER_CALLEES.contains(&0x6f37_be80), "框选投影");
    eprintln!("CMDBAR S2 phases+p4+trigger ok");
}

/// S3 EV6 sink 有序表：容量保证/计数≤2 顺序插/计数>2 二分插/零 delta 早退。
#[test]
fn cmdbar_assembly_sink_state_table() {
    assert_eq!(ca::SINK_INSERT_VA, 0x6f36_3400, "插入体（EV6 139B）");
    assert_eq!(ca::SINK_CAPACITY_VA, 0x6f36_4ef0, "容量体（EV6）");
    assert_eq!(ca::SINK_COMPARE_VA, 0x6f36_4f80, "比较器（EV6·全形沿留）");
    assert_eq!(
        ca::SINK_GLOBAL_A,
        0x6fbe_64fc,
        "sink 全局 A（EV6 恰 10 站）"
    );
    assert_eq!(
        ca::SINK_GLOBAL_B,
        0x6fbe_64dc,
        "sink 全局 B（EV6 恰 12 站）"
    );
    let key = |a: &[u32; 6], b: &[u32; 6]| a[0] < b[0];
    let mut t = ca::SinkStateTable::default();
    assert_eq!(
        t.insert([7; 6], 0, &key),
        ca::SinkInsertOp::ZeroDeltaEarlyReturn,
        "零 delta 早退（ret 8）"
    );
    let e = |k: u32| [k, 0, 0, 0, 0, 0];
    // 容量保证与插入同调用完成（引擎形＝首插 GrowThenInsert）。
    assert!(
        matches!(
            &t.insert(e(9), 1, &key),
            ca::SinkInsertOp::GrowThenInsert { inner, .. }
                if matches!(inner.as_ref(), ca::SinkInsertOp::SequentialInsert { .. })
        ),
        "首插＝GrowThenInsert 内层 SequentialInsert（引擎形）"
    );
    // P4 写入形 delta=1（EV6 FUN_6f364ef0(0,1) 字面）＋容量最小保证
    // 承载＝每插 grow 包裹（扩容策略未取证沿留注记）。
    let grow_seq = |op: ca::SinkInsertOp, want: ca::SinkInsertOp, tag: &str| {
        assert!(
            matches!(
                &op,
                ca::SinkInsertOp::GrowThenInsert { inner, .. }
                    if inner.as_ref() == &want
            ),
            "{tag}"
        );
    };
    grow_seq(
        t.insert(e(5), 1, &key),
        ca::SinkInsertOp::SequentialInsert { index: 0 },
        "len=1 顺序插（count−1≤1 门）",
    );
    grow_seq(
        t.insert(e(6), 1, &key),
        ca::SinkInsertOp::SequentialInsert { index: 1 },
        "len=2 顺序插",
    );
    grow_seq(
        t.insert(e(1), 1, &key),
        ca::SinkInsertOp::BinaryInsert { index: 0 },
        "len=3 二分插（count−1>1 门）",
    );
    grow_seq(
        t.insert(e(7), 1, &key),
        ca::SinkInsertOp::BinaryInsert { index: 3 },
        "len=4 二分插",
    );
    grow_seq(
        t.insert(e(8), 1, &key),
        ca::SinkInsertOp::BinaryInsert { index: 4 },
        "len=5 二分插",
    );
    let keys: Vec<u32> = t.entries().iter().map(|x| x[0]).collect();
    assert_eq!(keys, [1, 5, 6, 7, 8, 9], "键序升序");
    eprintln!("CMDBAR S3 sink table ok count={}", t.count());
}

/// S4 EV7 脏计数三原语＋轮询消费端到端（R337/R340 纯核消费接线）。
#[test]
fn cmdbar_assembly_dirty_and_poll_consumes_pure_cores() {
    assert_eq!(
        (ca::DIRTY_INC_VA, ca::DIRTY_DEC_VA, ca::DIRTY_RAW_INC_VA),
        (0x6f35_9d40, 0x6f35_8930, 0x6f35_9bc0)
    );
    assert_eq!(
        (ca::IS_DIRTY_VA, ca::IS_DIRTY_WRAP_VA),
        (0x6f35_9fe0, 0x6f35_9ff0)
    );
    assert_eq!(ca::CGAMEUI_DIRTY_OFF, 0x288);
    assert_eq!(
        ca::CONSUMER_STATIONS,
        [0x6f4a_1380, 0x6f4a_f77b, 0x6f52_8d6a, 0x6f57_025d],
        "四消费站（EV7）"
    );
    let mut dirty = ca::PanelDirty::default();
    let mut bindings: [_; ca::BAR_SLOTS] = Default::default();
    let clean_inputs = ca::RebuildInputs {
        bind_rec: Default::default(),
        value_of: 5,
        accept_query: true,
        icon_path: [""; ca::BAR_SLOTS],
        icon_dir: "",
        icon_inputs: Default::default(),
    };
    let none = ca::poll_and_rebuild(&dirty, &mut bindings, &clean_inputs);
    assert!(none.is_empty(), "不脏→零重算（EV7 轮询门）");
    dirty.inc();
    let ops = ca::poll_and_rebuild(&dirty, &mut bindings, &clean_inputs);
    assert_eq!(ops.len(), ca::BAR_SLOTS, "脏→12 键重算");
    assert_eq!(dirty.count(), 1, "is_dirty 只读不清（消费后清零站未取证）");
    // 绑定臂两形：解绑形（None→Applied）与 'lga+' 收形（tag 门）。
    let mut dirty2 = ca::PanelDirty::default();
    dirty2.inc();
    let rec = BindRec::new(0x2b61_676c, 0, 3);
    let mut bind_inputs = clean_inputs.clone();
    bind_inputs.bind_rec[0] = Some(rec);
    let ops2 = ca::poll_and_rebuild(&dirty2, &mut bindings, &bind_inputs);
    assert_eq!(ops2[0].bind, BindOutcome::Applied, "空槽首绑＝Applied");
    // 图标臂两形：装载成 Bound / 全败 Skipped（cmdbar_icon::load_chain 消费）。
    let mut icon_inputs = bind_inputs.clone();
    icon_inputs.icon_inputs[1] = IconLoadInputs {
        normal_handle: Some(0x11),
        normal_fallback_handle: None,
        disabled_handle: Some(0x22),
        disabled_fallback_handle: None,
    };
    icon_inputs.icon_inputs[2] = IconLoadInputs {
        normal_handle: None,
        normal_fallback_handle: None,
        disabled_handle: None,
        disabled_fallback_handle: None,
    };
    let ops3 = ca::poll_and_rebuild(&dirty2, &mut bindings, &icon_inputs);
    assert_eq!(ops3[1].icon_normal, SlotBind::Bound(0x11), "装载成绑定");
    assert_eq!(ops3[2].icon_normal, SlotBind::Skipped, "两路全败跳槽");
    eprintln!("CMDBAR S4 dirty+poll+consumes ok");
}
