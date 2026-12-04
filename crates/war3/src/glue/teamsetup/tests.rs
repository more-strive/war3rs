use super::*;
use crate::glue::events::TEAM_SETUP_PAIRS;

/// 选项序→race 位码定谳表（3→8 为关键锚——选项 3=Night Elf→位码 8）。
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

/// 种族 setter 掩码门（0x40 扩展位屏蔽；非位码拒绝）。
#[test]
fn race_setter_mask() {
    let mut d = SlotDomain::default();
    assert!(d.set_race(1));
    assert!(d.set_race(0x41), "0x41&mask=1 过门");
    assert_eq!(d.race, 1);
    assert!(!d.set_race(3), "3 非位码拒绝");
    assert!(!d.set_race(0x20), "0x20 掩码后=0x20 非 {{1,2,4,8}} 拒绝");
}

/// 队伍 12 上限门。
#[test]
fn team_cap_gate() {
    let mut d = SlotDomain::default();
    assert!(d.set_team(11));
    assert!(!d.set_team(12), "team<0xc 门（12 拒绝）");
}

/// 颜色特值分类。
#[test]
fn color_specials() {
    assert_eq!(classify_color(0xff), ColorValue::SpecialFf);
    assert_eq!(classify_color(0xfe), ColorValue::SpecialFe);
    assert_eq!(classify_color(42), ColorValue::Player(42));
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

/// TeamSetup case 表全覆盖（11 case）。
#[test]
fn teamsetup_case_table() {
    for c in 0..=0xb {
        assert!(teamsetup_case(c).is_some(), "case {c} 在表");
    }
    assert!(teamsetup_case(0xc).is_none());
    assert_eq!(teamsetup_case(6), Some(TeamSetupCase::SetTeam));
}
