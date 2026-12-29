//! NGS 9B 槽记录带与 REBUILD 模型验收套件（SLOTREBUILD-W·菜单台账 R428 消费落码窗；
//! 纯消费零新取证）。
//!
//! 证据面＝`docs/evidence/e0287.md` 增补 F（事实㉘–㉛·R401 SLOT-COLOR-EV）／增补 G
//! （事实㉜–㊱·R403 SLOT-LOAD-EV）／增补 O（事实 O2–O4·R420）／增补 R（定谳①–⑤·
//! R423）／增补 S（事实 S2/S5/S9·R424）／增补 T（事实 T1/T2·R425）／增补 U（事实
//! U2/U5·R426）＋`docs/evidence/e0321.md` 消费注记六（R397 队伍申请链定谳）／消费
//! 注记七（R401 派色体定谳）。验收向量＝`evidence/summaries/slotcolor-w3i-pnum.txt`
//! （三样本 fields_a[0]）。
//!
//! 期望值一律由证据式独立推导，不取实现输出。声明：钉值机械引用；消费窗零 REA job；
//! 全量未跑（多窗口令 2026-12-05）。语料门：DotA v6.83d 在 `testdata` 缺席即 skip，
//! 不伪造（LostTemple／Battleground 两样本不在本机 `testdata`＝skip 形保留）。
//!
//! - T1：校验不变式（`FUN_6f2834c0` 校验段·O2/R 定谳⑤）；
//! - T2：整带拷贝＋min(new,old) 保留（`FUN_6f286bd0` S9／`FUN_6f230010` S5）；
//! - T3：活跃玩家索引收集器（`FUN_6f282d40`·F 事实㉙）；
//! - T4：REBUILD 主链（`FUN_6f282b40`·R 定谳③＋缺省支常量）；
//! - T5：四 getter 域映射（F 事实㉚）；
//! - T6：首空闲色查找器（`FUN_6f281aa0`·F 事实㉛）；
//! - T7：`apply_team_change` 观战回玩家支（E-0321 消费注记七·替换「保留目标槽自有色」）；
//! - T8：真语料 DotA v6.83d 初始槽位（fields_a[0] 0 基＝色 0 域玩家号直写）。

use war3::glue::teamsetup::{
    apply_team_change, collect_active_player_indexes, color_getter, default_slot_record,
    find_first_free_color, handicap_getter, race_getter, reverse_table_from_slots, team_getter,
    validate_slot_records, write_reverse_table, GameSetupSlots, SlotBand, SlotPlayerState,
    SlotRecord9B, DEFAULT_BAND_BYTE, DEFAULT_BAND_DWORD, DEFAULT_BAND_WORD, NGS_BAND_BASE_OFF,
    NGS_BAND_COUNT_MIRROR_OFF, NGS_BAND_COUNT_OFF, NGS_CAPACITY_GATE, NGS_CAPACITY_OFF,
    NGS_FLAGS_OFF, NGS_OBJECT_SIZE, NGS_RELAY_TABLE_OFF, NGS_REVERSE_TABLE_OFF, NGS_SINGLETON_SLOT,
    NGS_VFTABLE, TEAM_OBSERVER_SENTINEL,
};
use war3::menuflow::maplist::SkirmishMapListState;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 测试记录构造 helper（全字段显式）。
fn rec(player_id: u8, slot_status: u8, is_computer: u8, color: u8, team: u8) -> SlotRecord9B {
    SlotRecord9B {
        player_id,
        download_percent: 0xff,
        slot_status,
        is_computer,
        team,
        color,
        race: if color == 0xc { 0x60 } else { 0x40 | 1 },
        ai_difficulty: 1,
        handicap: 100,
    }
}

/// T1：校验不变式（E-0342 K2/M）：count 非零且至少为带 +0x11，
/// 占位记录的玩家号与电脑旗恰一非零，人类 pid 唯一。
#[test]
fn t1_validate_invariants() {
    let human = SlotRecord9B::decode([1, 100, 2, 0, 0, 0, 0x60, 1, 100]);
    let computer = SlotRecord9B::decode([0, 100, 2, 1, 1, 1, 0x60, 1, 100]);
    let booty_bay = [human, computer];
    assert!(validate_slot_records(&booty_bay, 2));
    assert!(!validate_slot_records(&booty_bay, 3));
    assert!(
        validate_slot_records(&[human, computer, rec(0, 0, 0, 0x0c, 0x0c)], 2),
        "count 大于带 +0x11 时继续校验记录"
    );
    assert!(!validate_slot_records(&[], 0));
    // 占位双零拒（pid=0 ∧ comp=0＝恰一非零破坏）。
    let dual_zero = vec![rec(0, 2, 0, 0, 0)];
    assert!(
        !validate_slot_records(&dual_zero, 1),
        "占位 pid∧comp 双零拒"
    );
    // 占位双非零拒（pid≠0 ∧ comp≠0）。
    let dual_set = vec![rec(3, 2, 1, 0, 0)];
    assert!(
        !validate_slot_records(&dual_set, 1),
        "占位 pid∧comp 双非零拒"
    );
    // 非占位（Open/Closed）不触发恰一非零判。
    let open_rec = vec![rec(0, 0, 0, 0x0c, 0x0c), rec(0, 1, 0, 0x0c, 0x0c)];
    assert!(
        validate_slot_records(&open_rec, 2),
        "Open/Closed 记录不触发占位判"
    );
    // 占位玩家号查重。
    let dup = vec![rec(1, 2, 0, 0, 0), rec(1, 2, 0, 1, 0)];
    assert!(
        !validate_slot_records(&dup, 2),
        "占位玩家号重复拒（0x6f283520 判）"
    );
}

/// T2：整带拷贝＋min(new,old) 保留（`FUN_6f286bd0`＝S9 带首三字段全形；
/// `FUN_6f230010`＝S5 min(new,old) cmovb 保留拷贝）。
#[test]
fn t2_band_copy_and_min_preserve() {
    let old = SlotBand {
        count_mirror: 3,
        count: 3,
        records: vec![
            rec(1, 2, 0, 0, 0),
            rec(2, 2, 0, 1, 0),
            rec(0, 0, 0, 0x0c, 0x0c),
        ],
        field_c: 0x77,
    };
    // 整带拷贝（FUN_6f286bd0）：[带+0]=count（站 0x6f286bdd）→逐记录 9B 全拷贝→
    // [带+4]=count（站 0x6f286c31）。
    let mut dst = SlotBand::default();
    dst.copy_from_band(3, &old);
    assert_eq!(dst.count_mirror, 3, "[带+0]=count 镜像写");
    assert_eq!(dst.count, 3, "[带+4]=count 写");
    assert_eq!(
        dst.records, old.records,
        "逐记录 9B 全拷贝（movq 8B＋第 9B byte）"
    );
    // 带重建核（FUN_6f230010）：grow 时前 min(new,old) 条保留旧值。
    let mut grow = old.clone();
    grow.rebuild_preserving(5);
    assert_eq!(grow.records.len(), 5, "new_count×9 重分配");
    assert_eq!(grow.count_mirror, 5, "[带+0]=new_count 写站 0x6f23002c");
    assert_eq!(
        &grow.records[..3],
        &old.records[..3],
        "min(new,old)=3 条保留"
    );
    assert_eq!(
        grow.records[4],
        SlotRecord9B::decode([0; 9]),
        "grow 尾部新位零形"
    );
    // shrink 时前 min(new,old)=2 条保留。
    let mut shrink = old.clone();
    shrink.rebuild_preserving(2);
    assert_eq!(shrink.records.len(), 2);
    assert_eq!(
        &shrink.records[..2],
        &old.records[..2],
        "min(new,old)=2 条保留"
    );
    // 带全清（FUN_6f2822d0 带侧三字段·T2）。
    let mut band = old.clone();
    band.clear();
    assert_eq!(band.count_mirror, 0, "带首清零站 0x6f282b83");
    assert_eq!(band.count, 0, "count 清零站 0x6f282b8a");
    assert!(band.records.is_empty(), "base/count 记录释放");
}

/// T3：活跃玩家索引收集器（`FUN_6f282d40`·F 事实㉙：state∈{0,1} 压缩序·观察者
/// 追加支 state==5·容量门 [`NGS_CAPACITY_GATE`]=0xc）。
#[test]
fn t3_collect_active_indexes() {
    let states = [0u8, 1, 5, 2, 1, 3, 0, 1, 5, 4, 1, 0];
    let players: Vec<SlotPlayerState> = states
        .iter()
        .map(|&state| SlotPlayerState {
            state,
            ..SlotPlayerState::default()
        })
        .collect();
    // state∈{0,1} 压缩序（i 升幂）。
    let act = collect_active_player_indexes(&players, false);
    assert_eq!(act, vec![0, 1, 4, 6, 7, 10, 11], "state∈{{0,1}} 压缩序");
    // 观察者追加支（arg2 真→state==5 在活跃序之后）。
    let with_obs = collect_active_player_indexes(&players, true);
    assert_eq!(
        with_obs,
        vec![0, 1, 4, 6, 7, 10, 11, 2, 8],
        "观察者追加在压缩序之后"
    );
    // 容量门 12（站 0x6f282d81 cmp count,[CGameWar3+0x44]＝ctor 写 0xc）。
    let overflow: Vec<SlotPlayerState> = (0..16)
        .map(|_| SlotPlayerState {
            state: 1,
            ..SlotPlayerState::default()
        })
        .collect();
    assert_eq!(
        collect_active_player_indexes(&overflow, false).len(),
        NGS_CAPACITY_GATE as usize,
        "收集条数≤容量门 0xc"
    );
    // 中继表快照形状＝[槽序]→玩家索引。
    let mut gs = GameSetupSlots::new();
    gs.rebuild(&players, false, 12, false, false, false, 4, false);
    for (slot_idx, &player_idx) in act.iter().enumerate() {
        assert_eq!(
            gs.relay[slot_idx], player_idx as u32,
            "中继表 [槽{slot_idx}]→玩家{player_idx}（GS+0x44）"
        );
    }
}

/// T4：REBUILD 主链（`FUN_6f282b40`·R423 定谳③＋F 事实㉙缺省支常量＋旗位三源；
/// 带＝活跃压缩序·位1 分立互斥分支）。
#[test]
fn t4_rebuild_main_chain() {
    let mut players = vec![SlotPlayerState::default(); 12];
    players[0] = SlotPlayerState {
        state: 1,
        color: 0,
        team: 0,
        race: 0x40 | 1,
        handicap_f: 1.0,
        is_computer: false,
    };
    players[1] = SlotPlayerState {
        state: 1,
        color: 1,
        team: 1,
        race: 0x40 | 2,
        handicap_f: 0.7,
        is_computer: false,
    };
    // 场景 A：位1 真（w3i 旗 0x20＝固定玩家设置）→活跃支。
    let mut gs = GameSetupSlots::new();
    assert!(
        gs.rebuild(&players, false, 12, true, true, false, 2, true),
        "重建执行"
    );
    assert_eq!(
        gs.band.count, 2,
        "count=活跃数（站 0x6f282ba3）·带＝活跃压缩序"
    );
    assert_eq!(gs.band.records.len(), 2, "FUN_6f230010 重建到活跃数条");
    assert_eq!(
        gs.band.count_mirror, 2,
        "[带+0]=count 镜像（站 0x6f23002c）"
    );
    assert_eq!(gs.capacity, 12, "cap←arg1（站 0x6f282bab）");
    assert_eq!(gs.flags, 0b011, "位0←w3i 旗 0x40·位1←w3i 旗 0x20");
    // 活跃槽五域（F 事实㉙ {+3,+4,+5,+6,+8}）＋占用语义 rec[2]=2（U-6 承载）。
    assert_eq!(gs.band.records[0].slot_status, 2);
    assert_eq!(gs.band.records[0].is_computer, 0, "+3 电脑旗");
    assert_eq!(gs.band.records[0].team, 0, "+4 队（min(槽数−1) 钳内）");
    assert_eq!(gs.band.records[0].color, 0, "+5 色＝+0x264（0 基玩家号）");
    assert_eq!(gs.band.records[0].race, 0x41, "+6 种族（锁位透传）");
    assert_eq!(gs.band.records[0].handicap, 100, "+8 残障（float×100）");
    assert_eq!(
        gs.band.records[1].handicap, 70,
        "0.7×100=70（FUN_6f281c20）"
    );
    // 反查表写（FUN_6f286d70＝[色]→槽序）。
    assert_eq!(gs.reverse[0], 0, "反查表[色0]=槽0");
    assert_eq!(gs.reverse[1], 1, "反查表[色1]=槽1");
    // 场景 B：位1 假→缺省记录，活跃槽的队伍和残障读取 getter。
    let mut gs_def = GameSetupSlots::new();
    assert!(gs_def.rebuild(&players, false, 12, true, false, false, 2, true));
    assert_eq!(gs_def.flags, 0b001, "仅位0");
    for (i, rec) in gs_def.band.records.iter().enumerate() {
        assert_eq!(
            *rec,
            SlotRecord9B {
                team: i as u8,
                handicap: [100, 70][i],
                ..default_slot_record()
            }
        );
    }
    assert_eq!(
        gs_def.band.records[0].player_id, 0,
        "缺省支 word 0xff00 rec[0]"
    );
    assert_eq!(
        gs_def.band.records[0].download_percent, 0xff,
        "缺省支 word 0xff00 rec[1]"
    );
    assert_eq!(
        gs_def.band.records[0].team, 0,
        "缺省支 rec[4] 取队伍 getter（0x6f282c5d..0x6f282c7d）"
    );
    assert_eq!(
        gs_def.band.records[0].color, 0x0c,
        "缺省支 dword 0x1600c0c rec[5]"
    );
    assert_eq!(
        gs_def.band.records[0].race, 0x60,
        "缺省支 dword 0x1600c0c rec[6]（随机+锁位）"
    );
    assert_eq!(
        gs_def.band.records[0].ai_difficulty, 1,
        "缺省支 dword 0x1600c0c rec[7]"
    );
    assert_eq!(
        gs_def.band.records[0].handicap, 0x64,
        "缺省支 byte 0x64 rec[8]"
    );
    // 缺省支三段常量锚（证据字面）。
    assert_eq!(DEFAULT_BAND_WORD, 0xff00);
    assert_eq!(DEFAULT_BAND_DWORD, 0x0160_0c0c);
    assert_eq!(DEFAULT_BAND_BYTE, 0x64);
    // 相等早退（站 0x6f282b65 cmp esi,[edi+0x1c]）＝零变化。
    assert!(
        !gs.rebuild(&players, false, 12, true, true, false, 2, true),
        "活跃数==count 相等早退"
    );
    // 清零支（esi==0：带首/count/base 三清站 0x6f282b83/8a/91）。
    let mut gs2 = GameSetupSlots::new();
    gs2.band = SlotBand {
        count_mirror: 4,
        count: 4,
        records: vec![default_slot_record(); 4],
        field_c: 0,
    };
    assert!(
        gs2.rebuild(&[], false, 12, false, false, false, 2, false),
        "清零支执行"
    );
    assert_eq!(gs2.band.count, 0, "esi==0 支 count=0");
    assert_eq!(gs2.band.count_mirror, 0, "esi==0 支带首清零");
    assert!(gs2.band.records.is_empty(), "esi==0 支记录释放");
    // 旗位位2 源（位2←arg2）。
    let mut gs3 = GameSetupSlots::new();
    gs3.rebuild(&players, false, 8, false, false, true, 2, true);
    assert_eq!(gs3.flags, 0b100, "位2←arg2");
    assert_eq!(gs3.capacity, 8, "cap←arg1 低字节");
    // REBUILD 置位域（站 0x6f282b56 [NGS+0x14]=1）。
    assert_eq!(gs.rebuild_gate, 1, "[NGS+0x14]=1 置位域");
    // 场景 D：非固定玩家分支尾臂经 FUN_6f283ca0 占槽 1。
    let mut gs4 = GameSetupSlots::new();
    gs4.game_type = 2;
    assert!(gs4.rebuild(&players, false, 12, false, false, false, 2, false));
    assert_eq!(gs4.band.records[1].slot_status, 2, "尾臂占槽 1（对局型 2）");
    assert_eq!(gs4.band.records[1].is_computer, 1, "尾臂电脑旗");
    assert_eq!(gs4.reverse[0], 1, "尾臂首空闲色写反查表");
    assert!(!gs4.occupy_default_local_slot(1, 0, true), "拒绝重复占位");
    assert!(!gs4.occupy_default_local_slot(0, 0, false), "人类槽需要非零 PID");
    let mut fixed = GameSetupSlots::new();
    fixed.game_type = 2;
    assert!(fixed.rebuild(&players, false, 12, true, true, false, 2, true));
    assert_eq!(fixed.band.records, gs.band.records, "固定分支不走占槽尾臂");
    // REBUILD 的缺省带保留输入上限 12，只有两条记录，未达到解包校验的条数。
    assert!(!gs_def.validate());
}

/// T5：四 getter 域映射（F 事实㉚：色=+0x264·队=+0x278 min(槽数−1) 钳·种族=+0x25c
/// 锁位透传·残障=+0x29c float×常数→int）。
#[test]
fn t5_getter_domain_mapping() {
    let norm = SlotPlayerState {
        state: 1,
        color: 3,
        team: 9,
        race: 0x40 | 4,
        handicap_f: 0.7,
        is_computer: false,
    };
    let obs = SlotPlayerState {
        state: 5,
        color: 9,
        team: 7,
        race: 0x40 | 2,
        handicap_f: 0.5,
        is_computer: false,
    };
    // 色 getter（FUN_6f281b60）：中继≥0xc→0；槽对象 state==5→0xc；正常直读。
    assert_eq!(color_getter(0xc, &norm), 0, "中继值≥0xc→返 0");
    assert_eq!(color_getter(2, &obs), 0xc, "槽对象 state==5→0xc");
    assert_eq!(color_getter(2, &norm), 3, "槽对象 +0x264 直读");
    // 队 getter（FUN_6f281cc0→FUN_6f1c3390）：min(槽数−1) 钳；观察者支＝位0?0xc:0。
    assert_eq!(team_getter(&norm, true, 4), 3, "min(槽数−1) 钳（9→3）");
    assert_eq!(
        team_getter(&obs, true, 4),
        0xc,
        "观察者态∧位0→0xc（F 事实㉚字面）"
    );
    assert_eq!(team_getter(&obs, false, 4), 0, "观察者态∧位0假→0");
    // 种族 getter（FUN_6f281c70）：&0xBF｜bit6 回置＝锁位透传；观察者→0x20。
    assert_eq!(race_getter(&norm), 0x44, "锁位透传（0x44 保持）");
    assert_eq!(race_getter(&obs), 0x20, "观察者→0x20 随机");
    // 残障 getter（FUN_6f281c20）：float×100→int；观察者→100。
    assert_eq!(handicap_getter(&norm), 70, "0.7×100=70");
    assert_eq!(handicap_getter(&obs), 100, "==5→100");
}

/// T6：首空闲色查找器（`FUN_6f281aa0`·F 事实㉛：扫反查表 0..11 首个 ==0xc 空哨·
/// 红 0 起扫）＋反查表写原语（`FUN_6f286d70`）＋快照派生（U-7）。
#[test]
fn t6_find_first_free_color() {
    let empty = [TEAM_OBSERVER_SENTINEL as u32; 12];
    assert_eq!(
        find_first_free_color(&empty),
        Some(0),
        "红 0 起扫（首空=0）"
    );
    let mut rt = [TEAM_OBSERVER_SENTINEL as u32; 12];
    rt[0] = 3;
    rt[1] = 5;
    assert_eq!(find_first_free_color(&rt), Some(2), "占用 {{0,1}}→首空=2");
    let full: [u32; 12] = core::array::from_fn(|i| i as u32);
    assert_eq!(
        find_first_free_color(&full),
        None,
        "全占用支（引擎未在档＝None）"
    );
    // 反查表写原语（FUN_6f286d70＝[基+color*4]=idx）＋色域界外不写。
    let mut w = [TEAM_OBSERVER_SENTINEL as u32; 12];
    write_reverse_table(&mut w, 5, 7);
    assert_eq!(w[5], 7);
    write_reverse_table(&mut w, 12, 9);
    assert_eq!(w[5], 7, "色域界外（12）不写");
    // 反查表快照派生（U-7）：活跃占用槽（status==2∧team≠0xc）登记·Open/观战不登记。
    let slots = vec![
        rec(1, 2, 0, 0, 0),
        rec(0, 0, 0, 1, 0),
        rec(2, 2, 0, 0xc, 0xc),
        rec(0, 2, 1, 3, 0),
    ];
    let derived = reverse_table_from_slots(&slots);
    assert_eq!(derived[0], 0, "槽0 占用非观战→登记");
    assert_eq!(derived[3], 3, "槽3 电脑占用→登记");
    assert_eq!(derived[1], 0xc, "Open 槽不登记");
    assert_eq!(derived[2], 0xc, "观战槽（team=0xc）不登记");
}

/// T7：`apply_team_change` 观战回玩家支（E-0321 消费注记七：引擎观战回玩家色＝
/// `FUN_6f281aa0` 首空闲色·替换旧承载「保留目标槽自有色」）＋非观战支零漂移。
#[test]
fn t7_apply_team_change_observer_return_color() {
    // 场景：槽0=玩家1（占用·色0）、槽1=Open（遗留色1）、槽2=玩家2 观战（team=0xc）。
    // 玩家2 观战回玩家（new_team=0）→目标=槽1→色＝首空闲色＝1（快照＝{色0 被
    // 槽0 占}；槽1 Open 不登记）。
    let mut slots = vec![
        rec(1, 2, 0, 0, 0),
        rec(0, 0, 0, 1, 0),
        rec(2, 2, 0, 0xc, 0xc),
        rec(0, 0, 0, 0x0c, 0x0c),
    ];
    assert!(apply_team_change(
        &mut slots,
        2,
        0,
        true,
        true,
        &[false, false, false, false]
    ));
    assert_eq!(slots[1].player_id, 2, "五字节随移（FUN_6f282ea0）");
    assert_eq!(slots[1].slot_status, 2);
    assert_eq!(
        slots[1].color, 1,
        "观战回玩家色＝首空闲色（FUN_6f281aa0·E-0321 消费注记七）"
    );
    assert_eq!(slots[2].slot_status, 0, "源槽复位 Open（dword 0xff00）");
    assert_eq!(slots[2].player_id, 0);
    assert_eq!(slots[2].download_percent, 0xff);
    assert_eq!(slots[2].ai_difficulty, 1, "源槽复位 rec[7]=1");
    // 转观战臂零漂移：目标槽写 color=0x0c/race=0x60/handicap=100（word 0x600c＋0x64）。
    let mut s2 = vec![rec(1, 2, 0, 0, 0), rec(0, 0, 0, 0x0c, 0x0c)];
    assert!(apply_team_change(
        &mut s2,
        0,
        0xc,
        true,
        true,
        &[false, false]
    ));
    assert_eq!(s2[1].color, 0x0c);
    assert_eq!(s2[1].race, 0x60);
    assert_eq!(s2[1].handicap, 100);
    // 非观战支零漂移：旗真 ⇒ color 不随移＝继承目标槽自有色。
    let mut s3 = vec![rec(1, 2, 0, 0, 0), rec(0, 0, 0, 3, 0)];
    assert!(apply_team_change(
        &mut s3,
        0,
        0,
        true,
        true,
        &[false, false]
    ));
    assert_eq!(
        s3[1].color, 3,
        "旗真 color 不随移＝目标槽自有色（非观战支）"
    );
    assert_eq!(s3[1].race, 0x40 | 1, "race 同不随移");
}

/// T8：真语料 DotA v6.83d 初始槽位（evidence/summaries/slotcolor-w3i-pnum.txt：
/// fields_a[0]={1,2,3,4,5,7,8,9,10,11}＝0 域玩家号；色＝0 域玩家号直写·pnum−1
/// 否决）。LostTemple／Battleground 两样本不在本机 testdata＝skip 形保留。
#[test]
fn t8_corpus_dota_initial_slots() {
    let root = std::path::Path::new(CORPUS);
    if !root.join("War3xLocal.mpq").exists() {
        println!("SKIP: 语料根缺席 ({CORPUS})");
        return;
    }
    let ml = SkirmishMapListState::new_lm_create(root);
    let meta = ml
        .load_lobby_meta_for("Maps\\DotA v6.83d.w3x")
        .expect("DotA meta 解析失败");
    let expect: [u8; 10] = [1, 2, 3, 4, 5, 7, 8, 9, 10, 11];
    assert_eq!(meta.initial_slots.len(), 10, "DotA 10 玩家槽");
    for (i, s) in meta.initial_slots.iter().enumerate() {
        assert_eq!(
            s.color, expect[i],
            "槽{i} 色＝fields_a[0] 0 基玩家号直写（F 事实㉘㉙·pnum−1 否决）"
        );
        assert_eq!(s.handicap, 100, "残障初值 100＝缺省支 byte 0x64 对合");
        assert_eq!(s.player_id, 0, "player_id=0＝缺省支 rec[0] 对合");
    }
    // LostTemple/Battleground 样本缺席＝skip（不伪造）。
    println!("注：(4)LostTemple／(8)Battleground 样本不在本机 testdata＝skip 形保留");
}

/// 布局锚常量回归（E-0287 增补 G 事实㉜/R 定谳①/T1·字节级锚防漂移）。
#[test]
fn t9_layout_anchors() {
    assert_eq!(NGS_SINGLETON_SLOT, 0x6fbe_4fe0, "NGS 单例槽");
    assert_eq!(
        NGS_VFTABLE, 0x6f97_5558,
        "NGS vftable（RTTI CNetGlueGameSetup）"
    );
    assert_eq!(NGS_OBJECT_SIZE, 0xB4, "NGS 对象尺寸");
    assert_eq!(NGS_BAND_COUNT_MIRROR_OFF, 0x18, "带首 dword（count 镜像）");
    assert_eq!(NGS_BAND_COUNT_OFF, 0x1c, "count 域");
    assert_eq!(NGS_BAND_BASE_OFF, 0x20, "记录基址域");
    assert_eq!(NGS_FLAGS_OFF, 0x28, "旗 byte");
    assert_eq!(NGS_CAPACITY_OFF, 0x29, "容量 byte");
    assert_eq!(NGS_RELAY_TABLE_OFF, 0x44, "中继表基");
    assert_eq!(NGS_REVERSE_TABLE_OFF, 0x74, "反查表基");
    assert_eq!(NGS_CAPACITY_GATE, 0xc, "收集器容量门");
    assert_eq!(TEAM_OBSERVER_SENTINEL, 0x0c, "观战哨兵");
}
