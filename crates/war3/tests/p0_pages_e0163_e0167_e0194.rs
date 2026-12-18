//! P0 页面行为矩阵补齐班验收（写码窗，2026-11-14）：TeamColor/OptionsConfirm/
//! Options tab 三段序三刀与既有静态面、活档字节对合。
//!
//! 对合对象：`glue::cases`（SS_TEAM_COLOR 族/FN_SS_TEARDOWN/OPTIONS_MENU_CASES）、
//! `glue::vtables`（[21] CTeamColorMenu 行）、`glue::events`（[21] 注册对通道）、
//! `fdf::slot55`（SCORE_SCREEN_TABLE）、`dialog::assembly`（OptionsTimeoutValue
//! 名位）、`glue::gameover::event`（回发键族同源）、Game.dll 数据段字节锚
//! （皮肤登记表/八 dword/相邻 vtable COL/Confirm vtable 槽）。全部为已登记
//! 证据的交叉校验，不引入新取证。

mod common;

use war3::glue::cases;
use war3::glue::evtrt::{ActionEvent, EventRuntime};
use war3::glue::teamcolor;
use war3::glue::vtables;
use war3::pe::PeImage;

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const GAME_DLL_BASE: u32 = 0x6F00_0000;

fn corpus(name: &str) -> String {
    format!(
        "{}/../../testdata/WarcraftIIIFrozenThrone/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn game_dll() -> PeImage<'static> {
    let path = corpus("Game.dll");
    if !std::path::Path::new(&path).exists() {
        panic!("missing corpus Game.dll — 语料缺失=红不跳过");
    }
    let data = std::fs::read(&path).expect("corpus read failed");
    let digest = common::sha256(&data);
    let hexs: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hexs, GAME_DLL_SHA256, "Game.dll identity");
    let data: &'static [u8] = Box::leak(data.into_boxed_slice());
    PeImage::parse(data).expect("PE parse")
}

// ---------------------------------------------------------------------------
// ① TeamColor：跨模块单一事实源钉合（E-0163②③/E-0194①②/E-0195）
// ---------------------------------------------------------------------------

#[test]
fn teamcolor_cross_module_single_sources() {
    // vtable 行：[21] CTeamColorMenu 与 vtables 表同源；次表=CTeamColorItem。
    let row = vtables::screen_vtable(21).expect("vtables [21] CTeamColorMenu 行");
    assert_eq!(row.vtable_va, teamcolor::targets::VT_VA);
    assert_eq!(row.class, "CTeamColorMenu");
    assert!(vtables::embedded_for(21).any(|e| e.rtti.as_deref() == Some("CTeamColorItem")));

    // 开合链 case 体与 cases::FN_SS_TEARDOWN 单一事实源。
    assert_eq!(
        teamcolor::targets::PANEL_CASE_BODY_VA,
        cases::FN_SS_TEARDOWN
    );
    // 拆除族四内层与 cases 常量逐位一致（不复制语义，只钉同源）。
    assert_eq!(
        teamcolor::targets::PANEL_EMPTY_PRED_VA,
        cases::SS_TEARDOWN_EMPTY_PRED
    );
    assert_eq!(
        teamcolor::targets::PANEL_SWITCHER_VA,
        cases::SS_TEARDOWN_SWITCHER
    );
    assert_eq!(
        teamcolor::targets::PANEL_PLAYER_CLEAN_VA,
        cases::SS_TEARDOWN_PLAYER_CLEAN
    );
    assert_eq!(
        teamcolor::targets::PANEL_TEARDOWN_MAIN_VA,
        cases::SS_TEARDOWN_MAIN
    );
    assert_eq!(
        teamcolor::targets::PANEL_CURRENT_GLOBAL_VA,
        cases::TEAM_COLOR_CURRENT_VA
    );

    // SS 触发源（E-0194①）：槽55 装载表展开行四值对合。
    let hit = war3::fdf::slot55::SCORE_SCREEN_TABLE
        .rows
        .iter()
        .flat_map(|r| r.expand())
        .find(|r| r.name == cases::SS_TEAM_COLOR_BUTTON)
        .expect("slot55 缺 ScoreScreenTeamColorButton 行");
    assert_eq!(hit.event, Some(cases::SS_TEAM_COLOR_EVENT));
    assert_eq!(hit.field, Some(cases::SS_TEAM_COLOR_FIELD));
    assert_eq!(teamcolor::targets::PANEL_CASE_BODY_VA, 0x6f2e_f090);

    // [21] 注册面（E-0102：direct 事件 5 走 0x4009006b 通道——事件号 5 单
    // 注册对；e0163 互证节「5 注册对」系简写口径，以产品表为准）。
    let ev = war3::glue::events::screen_events(21).expect("events [21]");
    assert_eq!(ev.registrations.len(), 1);
    assert_eq!(ev.registrations[0].event, 5);
    assert_eq!(
        ev.registrations[0].channel.key(),
        war3::glue::events::KEY_TEAM_COLOR
    );
}

#[test]
fn teamcolor_data_anchors_in_game_dll() {
    // E-0163 事实③活档钉值：皮肤表 0x6f95cbc0 两记录对 + NULL 终止。
    let image = game_dll();
    let rva = |va: u32| va - GAME_DLL_BASE;
    let rd = |va: u32| image.read_u32(rva(va)).expect("read dword");
    assert_eq!(rd(0x6f95_cbc0), 0x6f95_cbd8, "记录 1 名指针→Hilighted");
    assert_eq!(rd(0x6f95_cbc4), teamcolor::SKIN_REGISTRY[0].1);
    assert_eq!(rd(0x6f95_cbc8), 0x6f95_cbe4, "记录 2 名指针→Disabled");
    assert_eq!(rd(0x6f95_cbcc), teamcolor::SKIN_REGISTRY[1].1);
    assert_eq!(rd(0x6f95_cbd0), 0, "NULL 名指针终止");
    // 名串本体 NUL 终止逐字节。
    for (va, name) in [(0x6f95_cbd8, "Hilighted"), (0x6f95_cbe4, "Disabled")] {
        let bytes = image.read(rva(va), name.len() + 1).expect("read name");
        assert_eq!(
            &bytes[..name.len()],
            name.as_bytes(),
            "名串 {name} @0x{va:x}"
        );
        assert_eq!(bytes[name.len()], 0, "NUL 终止");
    }
    // E-0163 沿留钉值：八 dword [1,2,2,5,8,6,7,8]（归属沿留原样）。
    for (i, v) in teamcolor::targets::EIGHT_DWORD_VALUES.iter().enumerate() {
        assert_eq!(rd(0x6f95_cba0 + i as u32 * 4), *v, "八 dword[{i}]");
    }
    // E-0195 事实②：0x6f95cbf0 首 dword=COL 回链 0x6fa6fe08（独立 vtable）。
    assert_eq!(rd(0x6f95_cbf0), teamcolor::targets::ADJACENT_COL_VA);
}

// ---------------------------------------------------------------------------
// ② OptionsConfirmDialog：vtable 槽活档锚+回发键族同源（E-0167③④⑤）
// ---------------------------------------------------------------------------

#[test]
fn confirm_dialog_vtable_slots_in_game_dll() {
    let image = game_dll();
    let rva = |va: u32| va - GAME_DLL_BASE;
    use war3::dialog::confirm;
    // vtable 槽3（12B 偏移）=FUN_6f296830；槽21（0x54 偏移）=FUN_6f2978b0。
    assert_eq!(
        image
            .read_u32(rva(confirm::targets::VT_VA + 3 * 4))
            .unwrap(),
        confirm::targets::SLOT3_VA
    );
    assert_eq!(
        image
            .read_u32(rva(confirm::targets::VT_VA + 21 * 4))
            .unwrap(),
        confirm::targets::SLOT21_VA
    );
    // 回发键族与 GOM 对话框域同源（{0x40120064,0x40120065}——E-0192 六带
    // 共消费面）。E-0246 批 h 勘正后：键↔确认/取消语义按消费对话框各自
    // 成立（本类=0x65 确认/0x64 取消；GOM=Continue 绑 0x64/Quit 绑 0x65·
    // E-0177 slot55 装配），跨域断言只锁键族成员同源，不锁语义同名
    // （gameover 侧标签归其域窗按 E-0177 证据自核）。
    assert_ne!(
        confirm::echo_key::CONFIRM,
        confirm::echo_key::CANCEL,
        "确认/取消键两值互异"
    );
    let family = [confirm::echo_key::CONFIRM, confirm::echo_key::CANCEL];
    assert!(
        family.contains(&war3::glue::gameover::event::CONFIRM_KEY),
        "GOM CONFIRM_KEY∈回发键族"
    );
    assert!(
        family.contains(&war3::glue::gameover::event::CANCEL_KEY),
        "GOM CANCEL_KEY∈回发键族"
    );
    assert_ne!(
        war3::glue::gameover::event::CONFIRM_KEY,
        war3::glue::gameover::event::CANCEL_KEY,
        "GOM 两侧键互异"
    );
    // CDialog 基类槽3=0x40120064/65 二分支族分发器（CFRAME_TO_CDELTA_DELTAS
    // 既有静态面同键域）。
    assert!(war3::dialog::CFRAME_TO_CDELTA_DELTAS.contains(&(3, 0x6f09_b470, 0x6f0a_c020)));
    // 倒计时文本帧名位在装配族名字带（OptionsTimeoutValue——glue COptionsMenu
    // 编译单元装配体；与 +0x194 文本更新的逐帧绑定未证，档内注记沿留）。
    assert!(war3::dialog::ASSEMBLY_SIBLING_NAME_SITES
        .iter()
        .any(|(_, _, name)| *name == "OptionsTimeoutValue"));
    // ESC 键码与 evtrt kbdnav 单一源同值（0x200）。
    assert_eq!(confirm::slot21_key::ESC, war3::glue::evtrt::ESC_KEY_CODE);
}

// ---------------------------------------------------------------------------
// ③ Options tab 三段切换序：evtrt 接线全链（E-0167①②）
// ---------------------------------------------------------------------------

#[test]
fn options_tab_sequence_wired_into_evtrt() {
    let mut rt = EventRuntime::new();
    // case0（GameplayButton）：既有 TabSwitched/AudioCall 之上驱动核心序。
    // e116b 体级精化：首入（无旧面板）=FUN_6f28c790(1) 直达显新段布防
    // （不发射淡出——旧「首入也淡出」承载作废）。
    rt.dispatch_case(3, 0x00, 0);
    assert!(rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::TabSwitched { tab: 0 })));
    assert!(matches!(
        rt.tab_seq.log.last(),
        Some(war3::glue::evtrt::OptionsTabEvent::EntryThunkArmed {
            id: 2,
            next_tag: 0x11
        })
    ));
    rt.options_tab_timer(0x11);
    assert_eq!(rt.tab_seq.current, Some(0));
    // case3 卸载态支（+0x1e4 置 0——cases 表 case0x0a 状态机启动位同字段域
    // 注记不同字段；本支=tab 核心 case3）。
    rt.tab_seq.unload();
    assert_eq!(rt.tab_seq.current, None);
    // case1/case2 同链（旧面板在场路=三段序 0xf→0x12→0x11；
    // wrapper 纯 thunk 实参与 PANEL_FIELDS 对齐）。
    for (case, field) in [(1u32, 1u8), (2, 2)] {
        rt.dispatch_case(3, case, 0);
        rt.options_tab_timer(0x0f);
        rt.options_tab_timer(0x12);
        rt.options_tab_timer(0x11);
        assert_eq!(rt.tab_seq.current, Some(field));
    }
    // cases 表三行注记勘正（E-0114 增补口径：tab 核心体已收口）；三行均指
    // 三段切换序，case0 前缀 OKButton 显示。
    for i in 0..=2u32 {
        let entry = cases::options_menu_case(i).unwrap();
        assert!(entry.summary.contains("三段切换序"), "case{i} 注记勘正");
        assert!(!entry.summary.contains("（tab 核心体未投）"));
    }
    assert!(cases::options_menu_case(0)
        .unwrap()
        .summary
        .contains("OKButton 显示"));
}

#[test]
fn options_panel_names_in_game_dll() {
    // 三子页面板名（slot55 汇编 MOV ECX 名 VA——名串在 Game.dll .rdata；
    // 帧声明本体在 OptionsMenu.fdf 帧树，E-0167 事实⑦）。
    let image = game_dll();
    for needle in ["GameplayPanel", "VideoPanel", "SoundPanel"] {
        let raw = needle.as_bytes();
        let mut hits = 0;
        for section in image.sections() {
            let Some(blob) = image.read(section.virtual_address, section.raw_size as usize) else {
                continue;
            };
            let mut i = 0;
            while i + raw.len() < blob.len() {
                if &blob[i..i + raw.len()] == raw && blob[i + raw.len()] == 0 {
                    hits += 1;
                }
                i += 1;
            }
        }
        assert!(hits >= 1, "literal {needle:?} present in Game.dll");
    }
}
