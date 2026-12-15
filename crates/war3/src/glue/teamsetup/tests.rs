use super::*;
use crate::glue::events::TEAM_SETUP_PAIRS;

/// 选项序→race 位码定谳表（3→8 为关键锚——选项 3=UNDEAD→位码 8；族名序＝
/// `PlayerSlot.fdf` `RacePopupMenuMenu` MenuItem 文件序，见 [`RACE_MENU_KEYS`]）。
#[test]
fn race_option_table() {
    assert_eq!(race_code_of_option(1), 1);
    assert_eq!(race_code_of_option(2), 2);
    assert_eq!(race_code_of_option(3), 8, "选项 3→位码 8（定谳锚）");
    assert_eq!(race_code_of_option(4), 4);
    assert_eq!(race_code_of_option(0), RACE_RANDOM);
    assert_eq!(race_code_of_option(5), RACE_RANDOM, "default→0x20");
}

/// 残障选项表+档归并。
#[test]
fn handicap_tables() {
    assert_eq!(handicap_of_option(1), 90);
    assert_eq!(handicap_of_option(5), 50);
    assert_eq!(handicap_of_option(9), 100, "default→100");
    assert_eq!(handicap_tier(100), 100);
    assert_eq!(handicap_tier(95), 90);
    assert_eq!(handicap_tier(85), 80);
    assert_eq!(handicap_tier(75), 70);
    assert_eq!(handicap_tier(60), 0, "else 档");
}

/// 种族 setter 写序与索引门（MENU-EV3 §T6.cd20 字节钉：先写 +0x188＝arg 原值
/// ＋(arg−1)&0xffffffbf≤0x1f 索引门；2026-12-06 M-MISC-W2 按证据改——旧
/// 「掩码后非位码拒绝」承载与写序钉相反）。
#[test]
fn race_setter_mask() {
    let mut d = SlotDomain::default();
    assert!(d.set_race(1), "写 1；门 (0)&~0x40=0≤0x1f");
    assert_eq!(d.race, 1);
    assert!(
        d.set_race(0x41),
        "写 0x41（0x40 扩展位保留）；门 (0x40)&~0x40=0"
    );
    assert_eq!(d.race, 0x41, "+0x188 写 arg 原值");
    assert!(d.set_race(3), "写 3（非位码照写）；门 2≤0x1f");
    assert_eq!(d.race, 3);
    assert!(d.set_race(0x20), "写 0x20；门 (0x1f)&~0x40=0x1f≤0x1f");
    assert!(
        !d.set_race(0x21),
        "门 (0x20)&~0x40=0x20>0x1f→越门（写已发生）"
    );
    assert_eq!(d.race, 0x21);
    assert!(!d.set_race(0), "门 (−1)&~0x40=0xffffffbf>0x1f");
}

/// 颜色 setter 12 界门（M6 正名：FUN_6f29c260=颜色 setter `cmp ecx,0xc`——
/// 旧「队伍 setter」＝E-0277② 标签错消费改）。
#[test]
fn team_cap_gate() {
    let mut d = SlotDomain::default();
    assert!(d.set_color(11));
    assert!(!d.set_color(12), "color<0xc 界门（12 拒绝）");
}

/// 下载进度特值分类（FUN_6f29c5d0；M6 正名——0xff/0xfe 取串、<0x64 百分比）。
#[test]
fn color_specials() {
    assert_eq!(classify_progress(0xff), ProgressValue::SpecialFf);
    assert_eq!(classify_progress(0xfe), ProgressValue::SpecialFe);
    assert_eq!(classify_progress(42), ProgressValue::Other(42));
}

/// 行带 9B 步长+重建门+线性查行。
#[test]
fn row_band_shapes() {
    let mut band = RowBand::new(4);
    assert!(band.rebuild_rows_if_needed(), "+0x16c≠count→重建");
    assert!(!band.rebuild_rows_if_needed(), "已对齐不再重建");
    assert_eq!(band.records.len(), 4);
    assert!(band.row_op(3).is_some());
    assert!(band.row_op(4).is_none());
    assert_eq!(band.linear_find(7, &[3, 5, 7, 9]), Some(2));
    assert_eq!(band.linear_find(8, &[3, 5, 7, 9]), None);
}

/// PS case1 全序：同值无操作/异值双路。
#[test]
fn ps_race_select_paths() {
    let mut d = SlotDomain::default();
    d.set_race(1);
    assert_eq!(
        ps_race_select(&mut d, 1, TeamGate::Online),
        None,
        "==现值无操作"
    );
    assert_eq!(
        ps_race_select(&mut d, 3, TeamGate::Online),
        Some(DomainWrite::Online(0x6f28_6260)),
        "3→8 在线写"
    );
    assert_eq!(d.race, 8);
    assert_eq!(
        ps_race_select(&mut d, 4, TeamGate::Local),
        Some(DomainWrite::Local(0x6f28_6910))
    );
}

/// PS 槽55 装载序：在场门拦截/全序完成。
#[test]
fn ps_slot55_load_gate() {
    let mut st = PlayerSlotLoadState::default();
    let mut frames = [None; 10];
    assert!(!st.load(frames), "全缺席拦截");
    frames[0] = Some(0x1000);
    assert!(!st.load(frames), "九缺席拦截");
    for f in frames.iter_mut() {
        *f = Some(0x1000);
    }
    assert!(st.load(frames));
    assert_eq!(st.clear_passes, 12, "FUN_6f0be300(0x80)×12");
    assert!(st.flags_merged && st.events_registered && st.text_assembled);
}

/// 委托十对引用在库（events::TEAM_SETUP_PAIRS 零重录复核）。
#[test]
fn delegate_pairs_in_library() {
    assert_eq!(TEAM_SETUP_PAIRS.len(), 10);
    assert_eq!(TEAM_SETUP_PAIRS[3], (8, 3));
    assert_eq!(TEAM_SETUP_PAIRS[9], (4, 9));
}

/// TeamSetup case 表（MENU-EV3 §T2 跳表字节钉勘误定谳，2026-12-06
/// M-MISC-W2：case0xa 非臂、case0xb=LinearFindSelect、case3/4 归属按 raw
/// e277a 伪码；case6/case9 语义 M5/M6 字节复钉正名，2026-12-16
/// TEAMSETUP-BIND-W＝case6=SetColor（键 0xb=Color）/case9=SetProgress（键
/// 4=DistFileProgress）——旧「case6=SetTeam/case9=SetColor」＝E-0277②
/// 标签错消费改）。
#[test]
fn teamsetup_case_table() {
    for c in [0u32, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0xb] {
        assert!(teamsetup_case(c).is_some(), "case {c:#x} 在表");
    }
    assert!(
        teamsetup_case(0xa).is_none(),
        "case0xa 与越界同落出口 0x6f296c65＝非臂（§T2.jt 字节钉）"
    );
    assert!(teamsetup_case(0xc).is_none());
    assert_eq!(
        teamsetup_case(6),
        Some(TeamSetupCase::SetColor),
        "case6→FUN_6f2987c0→FUN_6f29c260 颜色 setter（M5/M6：NetGlue 键 0xb=Color）"
    );
    assert_eq!(
        teamsetup_case(9),
        Some(TeamSetupCase::SetProgress),
        "case9→FUN_6f296170→movzx [event+0x14]→FUN_6f29c5d0 下载进度 setter（M5/M6：键 4=DistFileProgress）"
    );
    // case3/4 归属勘误（raw e277a：FUN_6f298820=纯行操作、FUN_6f298840=
    // FUN_6f29d1c0+行操作；E-0277 事实② 归属互换＝勘误候选）。
    assert_eq!(
        teamsetup_case(3),
        Some(TeamSetupCase::RowOpAt10),
        "case3→FUN_6f298820＝同构行操作(+0x10)"
    );
    assert_eq!(
        teamsetup_case(4),
        Some(TeamSetupCase::Body14ThenRowOp),
        "case4→FUN_6f298840＝FUN_6f29d1c0(+0x14 队号 setter)+行操作(+0x10)"
    );
    assert_eq!(
        teamsetup_case(0xb),
        Some(TeamSetupCase::LinearFindSelect),
        "case0xb→FUN_6f296df0 线性查行"
    );
}
