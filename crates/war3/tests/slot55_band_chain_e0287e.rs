//! E-0287 增补 E（MENU-EV20）Skirmish 槽带初值来源三链＝生产接线验收套件
//! （写码窗 PREFS-BAND-W，2026-12-12；菜单台账 R200）。
//!
//! 证据权威面＝`docs/evidence/e0287.md` 增补 E 事实⑳㉑㉒；本测试消费的摘要
//! `evidence/summaries/menu-ev20-slotband-census.txt`（探针
//! `evidence/parsers/probe_menu_ev20_slotband_census.py` 9/9 PASS、双跑同哈希
//! `bcf71e47…f28`）＋raw `evidence/raw/out-20261212001040-menu-ev20a-*.json`
//! （FUN_6f29d270 procedure_info/assembly/callers）＋
//! `out-20261212001507-menu-ev20b-*.json`（19 宿主体界＋Play 面全汇编）。
//!
//! 钉值机械引用／模型逐句转录：FUN_6f29d270 42B 体界与 [ECX+0x17c]/[ECX+0x180]
//! 门表、条目 `[ECX+EDX*8+0x4]`、SetText 单源 join（E-0166
//! TEXTFRAME_SET_TEXT）、唯一生产站 0x6f2c3399、Play 循环 0x6f2c3380..0x6f2c33a4、
//! 近战路门臂三锚（0x6f2bd879/0x6f2bd92b/0x6f2bd940）与站字节 `e8 70 d7 02 00`
//! →0x6f2eb0a0 转移算术、9B 重建链三站/带域/逐槽写方/尾段缺省——全部按摘要
//! C1–C8 行与事实节字面；期望值取自探针字面与 raw 钉值，绝不取自本实现输出。
//! 消费窗零 REA job、零 War3.exe、零运行期探针、零视觉判读。
//!
//! 沿留边界（不建模不评）：GS +0x17c/+0x180 行文本帧表构造方、臂序站前
//! SetText 实参域、CGameState 槽对象域（team/race/handicap）写方＝会话/联机
//! 面、`FUN_6f2d8500`（E-0338 沿留）原样。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::cframe::{targets as cftargets, FrameArena, FrameId};
use war3::fdf::slot55::loading_band_fill::{
    BandFillParams, BandLobby, SlotRecord, SlotTable, TeamTable, LOADING_TEAM_HEADER_HEIGHT,
};
use war3::fdf::slot55::loading_targets::{BAND_CTOR, GS_SLOT_GETTER, GS_SLOT_TABLE_OFF};
use war3::fdf::slot55::ready_route::PumpRecordHashRow;
use war3::game_session::loadchain::{
    metadata_preload, row_name_chain, TeamSetupRowNameBand, FN_ROW_NAME_DISPATCH,
    METADATA_FILL_HEAD_OFF, METADATA_RECORD_STRIDE, PANE_TEAM_SETUP_PTR_OFF, ROW_NAME_COUNT_OFF,
    ROW_NAME_ENTRY_STRIDE, ROW_NAME_FRAME_IN_ENTRY, ROW_NAME_PLAY_LOOP, ROW_NAME_PLAY_STATION,
    ROW_NAME_TABLE_OFF, RTTI_TAG_FORCE_DATA_VA, RTTI_TAG_PLAYER_DATA_VA, SLOT_SETUP_PLAY_STATION,
};
use war3::glue::builders::TEXTFRAME_SET_TEXT;
use war3::glue::loadingpump::{
    LoadingEvent, LoadingScreenRt, BAND_CTOR_CALL, BAND_GATE_READ, GAME_TYPE_FLAGS_SAVED_GAME,
    OBSERVER_REG_CALL,
};
use war3::glue::netglue::{
    SLOT_GS_LIVE_DEFAULT, SLOT_GS_LIVE_STRIDE, SLOT_GS_SAVE_V1_STRIDE, SLOT_GS_SAVE_V2_STRIDE,
    SLOT_SETUP_BAND_CAP_OFF, SLOT_SETUP_BAND_COUNT_OFF, SLOT_SETUP_BAND_TABLE_OFF,
    SLOT_SETUP_COND_GATE, SLOT_SETUP_COND_WRITE_VALUE, SLOT_SETUP_CONST_WRITES,
    SLOT_SETUP_FIELD_WRITERS, SLOT_SETUP_REBUILD, SLOT_SETUP_REBUILD_STATIONS, SLOT_SETUP_RTTI_TAG,
    SLOT_SETUP_TAIL_DEFAULT,
};

const SUMMARY_SHA256: &str = "bcf71e474147bb1a37c9366fbfe1b94eebed823e18be9a40b1d1c230db6a9f28";

/// 摘要活档对合（9/9 合计＋四行定谳钉值；sha256＝e0287.md 增补 E 登记值）。
#[test]
fn summary_identity() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/menu-ev20-slotband-census.txt");
    let raw = std::fs::read(&path).expect("读 MENU-EV20 摘要活档（git 管理档，应在仓库内）");
    assert_eq!(
        hex(&sha256(&raw)),
        SUMMARY_SHA256,
        "摘要双跑同哈希（e0287.md 增补 E 登记值）"
    );
    let text = String::from_utf8(raw).unwrap();
    assert!(text.contains("PASS=9 FAIL=0 SKIP=0"), "探针断言合计行");
    for needle in [
        "E8=['0x6f2bd92b']",
        "site bytes e870d70200→0x6f2eb0a0",
        "body=[0x6f29d270,0x6f29d29a)",
        "E8=['0x6f281441', '0x6f28186f', '0x6f2c32be']",
        "loop 0x6f2c3380..0x6f2c33a4",
    ] {
        assert!(text.contains(needle), "摘要钉值行缺 {needle}");
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// ①行名串链：FUN_6f29d270 分派壳钉值（体界/门表域/步长/条目内槽/SetText
/// 单源 join/唯一生产站/Play 循环区间/pane→GS 持域/RTTI 双标签 VA）。
#[test]
fn row_name_dispatch_shell_pins() {
    assert_eq!(FN_ROW_NAME_DISPATCH, 0x6f29_d270, "事实⑳ 分派壳 VA");
    assert_eq!((ROW_NAME_COUNT_OFF, ROW_NAME_TABLE_OFF), (0x17c, 0x180));
    assert_eq!(ROW_NAME_ENTRY_STRIDE, 8, "asm EDX*0x8");
    assert_eq!(ROW_NAME_FRAME_IN_ENTRY, 4, "asm [ECX+EDX*8+0x4]");
    assert_eq!(
        TEXTFRAME_SET_TEXT, 0x6f0a_a130,
        "CTextFrame::SetText（E-0166）"
    );
    assert_eq!(
        ROW_NAME_PLAY_STATION, 0x6f2c_3399,
        "唯一生产站∈FUN_6f2c3160"
    );
    assert_eq!(
        ROW_NAME_PLAY_LOOP,
        (0x6f2c_3380, 0x6f2c_33a5),
        "C7 循环区间"
    );
    assert_eq!(
        PANE_TEAM_SETUP_PTR_OFF,
        0x2e4,
        "asm MOV ECX,[EAX+0x2e4]；接收者勘正＝E-0287 增补 F 事实㉔（CTeamSetup 容器实例非 GS 单例）"
    );
    assert_eq!(
        (RTTI_TAG_FORCE_DATA_VA, RTTI_TAG_PLAYER_DATA_VA),
        (0x6fb8_9068, 0x6fb8_904c),
        "事实㉒ 双 RTTI 标签释放（out2=ForceData/out1=PlayerData）"
    );
    assert_eq!(SLOT_SETUP_PLAY_STATION, 0x6f2c_32be, "9B 链 Play 站（C4）");
}

/// ①行名串链：Play 面逐槽循环转录（count=out2[1]/表=out2[2]→
/// `FUN_6f29d270(i, rec_i+8)`；slot_fills 偏移单源＝`+8+i*0x6c`）。
#[test]
fn row_name_chain_play_loop() {
    let p = metadata_preload("Maps\\(4)Plains of Snow.w3x", 3);
    assert_eq!(METADATA_RECORD_STRIDE, 0x6c);
    assert_eq!(METADATA_FILL_HEAD_OFF, 8);
    let mut band = TeamSetupRowNameBand {
        count: 3,
        frames: vec![Some(0xa1), None, Some(0xa3)],
        dispatched: Vec::new(),
    };
    let force_names = [
        "人类联盟".to_string(),
        "兽族部落".to_string(),
        "不死军团".to_string(),
    ];
    let out = row_name_chain(&mut band, &force_names);
    assert_eq!(
        out,
        vec![
            (0, "人类联盟".to_string()),
            (1, "兽族部落".to_string()),
            (2, "不死军团".to_string()),
        ],
        "Play 循环站序＝ForceData 记录 +8 串逐行 SetText"
    );
    assert_eq!(band.dispatched.len(), 3);
    // 偏移单源 join：第 i 行文本源＝记录 +8+i*0x6c（metadata_preload 同式）。
    for (i, (idx, _)) in out.iter().enumerate() {
        assert_eq!(*idx as usize, i);
        assert_eq!(
            p.slot_fills[i].1,
            METADATA_FILL_HEAD_OFF + i as u32 * METADATA_RECORD_STRIDE
        );
    }
    // 门拒面：计数门（count==0）与无符号越界（JNC）。
    let mut empty = TeamSetupRowNameBand {
        count: 0,
        frames: vec![],
        dispatched: Vec::new(),
    };
    assert!(!empty.set_row_text(0, "x"), "count==0 门拒（asm TEST/JZ）");
    assert!(!band.set_row_text(3, "x"), "index==count 越界拒");
    assert!(!band.set_row_text(u32::MAX, "x"), "无符号比较不回绕放行");
    assert_eq!(band.dispatched.len(), 3, "门拒支零写（原版体静默）");
}

/// ②生产接线：近战路门臂三锚与站字节转移算术（站字节 `e8 70 d7 02 00`：
/// 0x6f2bd92b+5+0x0002d770＝FUN_6f2eb0a0；门读站/观察者注册站）。
#[test]
fn production_arm_station_pins() {
    assert_eq!(BAND_GATE_READ, 0x6f2b_d879, "门读站（[stat+0xa0]>>9）");
    assert_eq!(BAND_CTOR_CALL, 0x6f2b_d92b, "fill_band 唯一生产站（C1/C2）");
    assert_eq!(
        OBSERVER_REG_CALL, 0x6f2b_d940,
        "就绪观察者注册站（填装后序）"
    );
    assert_eq!(BAND_CTOR, 0x6f2e_b0a0, "数组带构造体＝生产站转移目标");
    // 站字节 e8 rel32：0x6f2bd930 + 0x2d770 = 0x6f2eb0a0（C2 site bytes）。
    assert_eq!(
        0x6f2b_d92bu32
            .checked_add(5)
            .unwrap()
            .checked_add(0x2d770)
            .unwrap(),
        BAND_CTOR,
        "站字节 e870d70200→0x6f2eb0a0"
    );
    // 门谓词：edi=~(flags>>9)&1≠0 ⟺ bit9==0（存档局位 0x200；先移位后取反
    // ——0x6f2bd879-88f 形）。
    let gate = |flags: u32| (!(flags >> 9)) & 1;
    assert_eq!(gate(0), 1);
    assert_eq!(gate(0x200), 0, "存档局位门拒");
    assert_eq!(gate(0x1ff), 1);
    assert_eq!(gate(0x201), 0, "bit9 置位即拒（0x200 位叠加不翻面）");
    assert_eq!(GAME_TYPE_FLAGS_SAVED_GAME, 0x200, "bit9 单值锚");
}

/// ②生产接线：装载屏运行时挂带全序（门拒形/生产形/事件序）。
#[test]
fn attach_band_filled_gated_flow() {
    let l10n = |_k: &str| -> Option<String> {
        Some("队伍%d".to_string()) // 生产面只需旗=0 无标题场景，键值不进断言
    };
    const ADV: fn(char) -> f32 = |_| 0.01;
    let params = BandFillParams {
        row_scale: 1.0,
        row_height_factor: 0.02,
        title_scale: 1.0,
        title_font_height: LOADING_TEAM_HEADER_HEIGHT,
    };
    let mut slots = SlotTable::empty();
    slots.set(0, SlotRecord::new(0).team(0));
    slots.set(1, SlotRecord::new(1).team(0));
    let lobby = BandLobby {
        teams: TeamTable::first_n(1, 1),
        slots,
        member_row0: war3::fdf::slot55::loading_row_content::MemberTable::default(),
        hash_row0: PumpRecordHashRow::uninitialized(true),
        ai_manager_present: false,
    };
    // 门拒形：存档局（bit9）→ None＋结构化事件，零带零填装。
    let mut rt = LoadingScreenRt::new(3.0);
    let (mut arena, c) = container();
    assert!(
        rt.attach_band_filled_gated(&mut arena, Some(c), &lobby, &params, &l10n, &ADV, 0x200)
            .is_none(),
        "门拒返 None"
    );
    assert!(rt.band.is_none(), "门拒不建带");
    assert!(!rt.ready_observer_armed, "门拒不注册观察者");
    assert_eq!(
        rt.log,
        vec![LoadingEvent::BandGateSavedGameSkipped {
            game_type_flags: 0x200
        }]
    );
    // 生产形：正常局（2 人 1 队）→fill_band 全序产出＋BandFilled 事件＋观察
    // 者置位（事实⑰：对局人数 2≠活跃队伍 1＝旗 1→TEAM_FORMAT 标题 1 行）。
    let mut rt = LoadingScreenRt::new(3.0);
    let (mut arena, c) = container();
    let report = rt
        .attach_band_filled_gated(&mut arena, Some(c), &lobby, &params, &l10n, &ADV, 0)
        .expect("正常局返 FillReport");
    assert_eq!(report.flag, true, "2 人 1 队＝旗 1");
    assert_eq!(report.rows.len(), 2, "两行普通趟");
    assert_eq!(report.titles.len(), 1, "旗 1→每队首行前 TEAM_FORMAT 标题");
    assert_eq!(report.titles[0].text, "队伍1", "Storm!#578 队号+1 格式化");
    assert!(rt.band.is_some(), "带已建");
    assert!(rt.ready_observer_armed, "观察者注册（填装后序站）");
    assert_eq!(
        rt.log,
        vec![LoadingEvent::BandFilled {
            flag: true,
            titles: 1,
            rows: 2
        }],
        "生产事件＝fill_band 产出记录"
    );
}

fn container() -> (FrameArena, FrameId) {
    let mut arena = FrameArena::new();
    let c = arena.frame_new(
        None,
        0,
        0,
        cftargets::CFRAME_VT_MAIN,
        cftargets::CFRAME_VT_SUB,
        None,
    );
    (arena, c)
}

/// ③9B 槽带记录链：重建体/带域/三站全谱/逐槽写方/条件写/尾段缺省（+6=0x60
/// vs 存档面 0x20）＋存档面归一 stride join（7/8→9）。
#[test]
fn slot_setup_rebuild_chain_pins() {
    assert_eq!(SLOT_SETUP_REBUILD, 0x6f28_2b40, "重建体 VA（事实㉒）");
    assert_eq!(
        (
            SLOT_SETUP_BAND_COUNT_OFF,
            SLOT_SETUP_BAND_CAP_OFF,
            SLOT_SETUP_BAND_TABLE_OFF
        ),
        (0x14, 0x1c, 0x20)
    );
    assert_eq!(
        SLOT_SETUP_RTTI_TAG, ".?AUSLOT_GAMESETUP_WAR3_0003_Net@@",
        "Ordinal_403 注销 tag 串"
    );
    assert_eq!(
        SLOT_SETUP_REBUILD_STATIONS,
        [0x6f28_1441, 0x6f28_186f, 0x6f2c_32be],
        "三站全谱（-loadfile/下载初始化/Play）"
    );
    assert_eq!(
        SLOT_SETUP_FIELD_WRITERS,
        [
            (3, 0x6f28_1ba0),
            (4, 0x6f28_1cc0),
            (5, 0x6f28_1b60),
            (6, 0x6f28_1c70),
            (8, 0x6f28_1c20)
        ]
    );
    assert_eq!(
        SLOT_SETUP_CONST_WRITES,
        [(0, 0x00), (1, 0xff), (2, 0x00), (7, 0x01)]
    );
    assert_eq!(SLOT_SETUP_COND_GATE, (3, 1), "rec+3==1 门");
    assert_eq!(SLOT_SETUP_COND_WRITE_VALUE, (8, 2), "门过→+8=2");
    assert_eq!(
        SLOT_SETUP_TAIL_DEFAULT,
        [0x00, 0xff, 0x00, 0x00, 0x0c, 0x0c, 0x60, 0x01, 100],
        "尾段缺省 {{0xff00,0x1600c0c,100}}（+6=0x60）"
    );
    // 重建面 vs 存档面唯一异字节＝+6（0x60 vs E-0109 存档面 0x20）。
    let diff: Vec<usize> = (0..9)
        .filter(|&i| SLOT_SETUP_TAIL_DEFAULT[i] != SLOT_GS_LIVE_DEFAULT[i])
        .collect();
    assert_eq!(diff, vec![6], "两面字节差恰一处");
    assert_eq!(SLOT_SETUP_TAIL_DEFAULT[6], 0x60);
    assert_eq!(SLOT_GS_LIVE_DEFAULT[6], 0x20);
    // 存档面归一 stride 族（FUN_6f22fb40：0001@7B→9B／0002@8B→9B）。
    assert_eq!(SLOT_GS_LIVE_STRIDE, 9);
    assert_eq!((SLOT_GS_SAVE_V1_STRIDE, SLOT_GS_SAVE_V2_STRIDE), (7, 8));
}

/// ③装载屏显示面读源：CGameState 槽表 getter/表偏移钉值＋槽记录域注记面
/// （+0x268∈{0,1}/+0x270/+0x278/+0x25c/+0x264——SlotRecord 字段承载）经
/// 生产入口驱动旗式三分量对合。
#[test]
fn display_face_read_source_and_flag_inputs() {
    assert_eq!(GS_SLOT_GETTER, 0x6f1c_3330, "槽记录 getter");
    assert_eq!(GS_SLOT_TABLE_OFF, 0x58, "[GS+0x58+i*4] 槽表基");
    let l10n = |_k: &str| -> Option<String> { Some("队伍%d".to_string()) };
    const ADV: fn(char) -> f32 = |_| 0.01;
    let params = BandFillParams {
        row_scale: 1.0,
        row_height_factor: 0.02,
        title_scale: 1.0,
        title_font_height: LOADING_TEAM_HEADER_HEIGHT,
    };
    let mk = |slots: SlotTable| BandLobby {
        teams: TeamTable::first_n(1, 1),
        slots,
        member_row0: war3::fdf::slot55::loading_row_content::MemberTable::default(),
        hash_row0: PumpRecordHashRow::uninitialized(true),
        ai_manager_present: false,
    };
    // +0x270 state==1 计对局人数：state=2 记录不计（事实⑰旗式对合）。
    let mut s = SlotTable::empty();
    s.set(0, SlotRecord::new(0).team(0));
    s.set(1, SlotRecord::new(1).team(0).state(2));
    let mut rt = LoadingScreenRt::new(3.0);
    let (mut arena, c) = container();
    let rep = rt
        .attach_band_filled_gated(&mut arena, Some(c), &mk(s), &params, &l10n, &ADV, 0)
        .expect("正常局");
    assert_eq!(rep.flag, false, "1 人 1 队（state=2 不计）＝旗 0");
    assert_eq!(rep.rows.len(), 2, "非活跃记录仍出行（清点面分档读域）");
    // 观察者对：+0x268 格≠0 两记录→旗 1（flag 输入面显式驱动）。
    let mut s = SlotTable::empty();
    s.set(0, SlotRecord::new(0).observer(true));
    s.set(1, SlotRecord::new(1).observer(true));
    let mut rt = LoadingScreenRt::new(3.0);
    let (mut arena, c) = container();
    let rep = rt
        .attach_band_filled_gated(&mut arena, Some(c), &mk(s), &params, &l10n, &ADV, 0)
        .expect("正常局");
    assert_eq!(rep.flag, true, "观察者 2>1＝旗 1");
    assert_eq!(rep.titles.len(), 1, "观察者趟标题（COLON_OBSERVERS）");
}
